# The C tests of litsea-c. They are compiled against what `cargo cinstall`
# installed (the header, the shared library, the static library and the
# pkg-config file), under the names a user gets, and each test runs once with
# the shared library and once with the static one.
#
# scripts/test_litsea_c.sh installs the library and runs this project:
#
#     cmake -S litsea-c/tests/c -B <build> -DLITSEA_PREFIX=<prefix> -DCMAKE_BUILD_TYPE=Release
#     cmake --build <build> --config Release
#     ctest --test-dir <build> -C Release --output-on-failure
cmake_minimum_required(VERSION 3.22)
project(litsea_c_tests LANGUAGES C CXX)

option(LITSEA_SANITIZE "Compile the tests with AddressSanitizer and UndefinedBehaviorSanitizer" OFF)

get_filename_component(LITSEA_TEST_MODELS "${CMAKE_CURRENT_SOURCE_DIR}/../../../models" ABSOLUTE)
get_filename_component(LITSEA_TEST_DATA "${CMAKE_CURRENT_SOURCE_DIR}/../corpora" ABSOLUTE)

# test_threads.c and test_training.c start threads (pthread, or the threads of
# Windows).
find_package(Threads REQUIRED)

enable_testing()

if(LITSEA_SANITIZE)
    if(MSVC)
        message(FATAL_ERROR "LITSEA_SANITIZE is for GCC and Clang.")
    endif()
    add_compile_options(-fsanitize=address,undefined -fno-omit-frame-pointer -g)
    add_link_options(-fsanitize=address,undefined)
endif()

# The directory litsea-c is installed in (LITSEA_PREFIX), the standards and the
# warnings, the libraries (litsea_shared, litsea_static) and the checks of the
# header alone, which the check of an archive of a release shares.
include(../cmake/litsea_installed.cmake)

# Sets what every test needs to run: the DLL on Windows, and the options of the
# sanitizers.
function(litsea_test_environment test variant)
    if(WIN32 AND variant STREQUAL "shared")
        # Windows finds a DLL through PATH.
        set_tests_properties("${test}" PROPERTIES
            ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LITSEA_PREFIX}/bin")
    endif()
    if(LITSEA_SANITIZE)
        set_tests_properties("${test}" PROPERTIES
            ENVIRONMENT "ASAN_OPTIONS=detect_leaks=1;UBSAN_OPTIONS=halt_on_error=1")
    endif()
endfunction()

# Adds the test `<variant>.<name>` for the shared and for the static library,
# from the source `test_<name>.c`.
function(litsea_add_test name)
    foreach(variant IN ITEMS shared static)
        set(target "${name}_${variant}")
        add_executable(${target} "test_${name}.c")
        target_link_libraries(${target} PRIVATE litsea_${variant} Threads::Threads)
        # What a test writes goes into a directory of its own, so that the two
        # variants of a test do not write the same files.
        set(output "${CMAKE_CURRENT_BINARY_DIR}/output/${target}")
        file(MAKE_DIRECTORY "${output}")
        target_compile_definitions(${target} PRIVATE
            "LITSEA_TEST_MODELS=\"${LITSEA_TEST_MODELS}\""
            "LITSEA_TEST_DATA=\"${LITSEA_TEST_DATA}\""
            "LITSEA_TEST_OUTPUT=\"${output}\"")
        add_test(NAME "${variant}.${name}" COMMAND ${target})
        # A training that is not cancelled would not end.
        set_tests_properties("${variant}.${name}" PROPERTIES TIMEOUT 300)
        litsea_test_environment("${variant}.${name}" ${variant})
    endforeach()
endfunction()

litsea_add_test(basics)
litsea_add_test(segment)
litsea_add_test(training)
litsea_add_test(threads)

# The examples, which the documentation quotes, with each library.
include(../cmake/litsea_examples.cmake)
