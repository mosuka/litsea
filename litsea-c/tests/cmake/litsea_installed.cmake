# What the CMake projects that compile against an installed litsea-c share
# (the C tests in ../c, and the check of an archive of a release in
# ../archive): the directory it is installed in, the language standards and
# the warnings, the libraries as imported targets, and the checks of the
# header alone.
#
# Before it is included: `project()` with the languages C and CXX, and the
# cache variable LITSEA_PREFIX.
#
# It defines:
#   LITSEA_PREFIX, LITSEA_PC        the directory, and its pkg-config file
#   litsea_shared, litsea_static    the libraries
#   LITSEA_STATIC_NEEDS              what a program links beside the static
#                                     library
#   header_c99, header_cxx, layout    the checks of the header (object files
#                                     that are compiled and not linked)

set(LITSEA_PREFIX "" CACHE PATH "The directory litsea-c is installed in (`cargo cinstall --prefix`, or an extracted archive)")

if(NOT LITSEA_PREFIX)
    message(FATAL_ERROR "Set LITSEA_PREFIX to the directory litsea-c is installed in.")
endif()
set(LITSEA_HEADER "${LITSEA_PREFIX}/include/litsea.h")
set(LITSEA_PC "${LITSEA_PREFIX}/lib/pkgconfig/litsea.pc")
foreach(file IN ITEMS "${LITSEA_HEADER}" "${LITSEA_PC}")
    if(NOT EXISTS "${file}")
        message(FATAL_ERROR "${file} does not exist: install litsea-c with `cargo cinstall --prefix ${LITSEA_PREFIX} --libdir lib`.")
    endif()
endforeach()

# The header is C99, and C++ reads it too.
set(CMAKE_C_STANDARD 99)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)
set(CMAKE_CXX_STANDARD 11)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

if(MSVC)
    # /utf-8: the sources have Japanese text in their string literals.
    add_compile_options(/W4 /WX /utf-8)
else()
    add_compile_options(-pedantic -Wall -Wextra -Werror)
endif()

# ── The installed libraries ─────────────────────────────────────────────────

if(WIN32)
    set(LITSEA_SHARED "${LITSEA_PREFIX}/bin/litsea.dll")
    set(LITSEA_IMPORT "${LITSEA_PREFIX}/lib/litsea.dll.lib")
    set(LITSEA_STATIC "${LITSEA_PREFIX}/lib/litsea.lib")
elseif(APPLE)
    set(LITSEA_SHARED "${LITSEA_PREFIX}/lib/liblitsea.dylib")
    set(LITSEA_STATIC "${LITSEA_PREFIX}/lib/liblitsea.a")
else()
    set(LITSEA_SHARED "${LITSEA_PREFIX}/lib/liblitsea.so")
    set(LITSEA_STATIC "${LITSEA_PREFIX}/lib/liblitsea.a")
endif()
foreach(file IN ITEMS "${LITSEA_SHARED}" "${LITSEA_STATIC}" ${LITSEA_IMPORT})
    if(NOT EXISTS "${file}")
        message(FATAL_ERROR "${file} does not exist: cargo cinstall did not install it under the expected name.")
    endif()
endforeach()

add_library(litsea_shared SHARED IMPORTED)
set_target_properties(litsea_shared PROPERTIES IMPORTED_LOCATION "${LITSEA_SHARED}")
if(WIN32)
    set_target_properties(litsea_shared PROPERTIES IMPORTED_IMPLIB "${LITSEA_IMPORT}")
endif()
target_include_directories(litsea_shared INTERFACE "${LITSEA_PREFIX}/include")

# What a program that links the static library needs beside it is the
# `Libs.private` of the pkg-config file, which cargo-c writes from what rustc
# reports. Read here, and not through pkg-config, which Windows lacks.
file(STRINGS "${LITSEA_PC}" pc_private REGEX "^Libs\\.private:")
if(NOT pc_private)
    message(FATAL_ERROR "${LITSEA_PC} has no Libs.private line.")
endif()
string(REGEX REPLACE "^Libs\\.private:[ \t]*" "" pc_private "${pc_private}")
separate_arguments(pc_private UNIX_COMMAND "${pc_private}")
set(LITSEA_STATIC_NEEDS "")
set(pending_framework FALSE)
foreach(token IN LISTS pc_private)
    if(pending_framework)
        list(APPEND LITSEA_STATIC_NEEDS "-framework ${token}")
        set(pending_framework FALSE)
    elseif(token STREQUAL "-framework")
        set(pending_framework TRUE)
    elseif(token MATCHES "^-l(.+)$")
        # A plain name: CMake turns it into `-l<name>` or `<name>.lib`.
        list(APPEND LITSEA_STATIC_NEEDS "${CMAKE_MATCH_1}")
    else()
        list(APPEND LITSEA_STATIC_NEEDS "${token}")
    endif()
endforeach()
message(STATUS "The static library needs: ${LITSEA_STATIC_NEEDS}")

add_library(litsea_static STATIC IMPORTED)
set_target_properties(litsea_static PROPERTIES IMPORTED_LOCATION "${LITSEA_STATIC}")
target_include_directories(litsea_static INTERFACE "${LITSEA_PREFIX}/include")
target_link_libraries(litsea_static INTERFACE ${LITSEA_STATIC_NEEDS})

# ── The header alone ────────────────────────────────────────────────────────

# Compiled and not linked: the header must stand as C99 and as C++ with the
# warnings above as errors.
add_library(header_c99 OBJECT "${CMAKE_CURRENT_LIST_DIR}/../c/header_c99.c")
target_include_directories(header_c99 PRIVATE "${LITSEA_PREFIX}/include")
add_library(header_cxx OBJECT "${CMAKE_CURRENT_LIST_DIR}/../c/header_cxx.cpp")
target_include_directories(header_cxx PRIVATE "${LITSEA_PREFIX}/include")

# The sizes and the offsets of the structs, as static assertions (C11).
add_library(layout OBJECT "${CMAKE_CURRENT_LIST_DIR}/../c/layout.c")
set_target_properties(layout PROPERTIES C_STANDARD 11)
target_include_directories(layout PRIVATE "${LITSEA_PREFIX}/include")
