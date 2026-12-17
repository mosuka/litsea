# The programs of litsea-c/examples, compiled with the warnings of the tests
# and linked against the shared and the static library, and run. The C tests
# (../c) and the check of an archive of a release (../archive) include it
# after litsea_installed.cmake.
#
# What a program prints is compared by a test of its own, because CTest does
# not look at the exit code of a test whose output it compares. Not on
# Windows, where CTest does not match Japanese text byte for byte.
#
# LITSEA_RUN is OFF for a target this machine cannot run: the programs are
# linked and not run.
option(LITSEA_RUN "Run the examples, and not only link them" ON)

get_filename_component(LITSEA_EXAMPLES "${CMAKE_CURRENT_LIST_DIR}/../../examples" ABSOLUTE)
get_filename_component(LITSEA_EXAMPLE_MODEL "${CMAKE_CURRENT_LIST_DIR}/../../../models/japanese_pos.model" ABSOLUTE)
get_filename_component(LITSEA_EXAMPLE_CORPUS "${CMAKE_CURRENT_LIST_DIR}/../corpora/corpus.txt" ABSOLUTE)

function(litsea_add_example variant name expected)
    set(target "example_${name}_${variant}")
    add_executable(${target} "${LITSEA_EXAMPLES}/${name}.c")
    target_link_libraries(${target} PRIVATE litsea_${variant})
    if(NOT LITSEA_RUN)
        return()
    endif()
    set(tests "example.${variant}.${name}")
    add_test(NAME "example.${variant}.${name}" COMMAND ${target} ${ARGN})
    if(NOT WIN32)
        add_test(NAME "example.${variant}.${name}.output" COMMAND ${target} ${ARGN})
        set_tests_properties("example.${variant}.${name}.output" PROPERTIES
            PASS_REGULAR_EXPRESSION "${expected}"
            DEPENDS "example.${variant}.${name}")
        list(APPEND tests "example.${variant}.${name}.output")
    endif()
    foreach(test IN LISTS tests)
        if(WIN32 AND variant STREQUAL "shared")
            set_tests_properties("${test}" PROPERTIES
                ENVIRONMENT_MODIFICATION "PATH=path_list_prepend:${LITSEA_PREFIX}/bin")
        endif()
    endforeach()
endfunction()

foreach(variant IN ITEMS shared static)
    set(output "${CMAKE_CURRENT_BINARY_DIR}/output/example_${variant}")
    file(MAKE_DIRECTORY "${output}")
    litsea_add_example(${variant} segment
        "0-6\tこれ\tPRON\n6-9\tは\tADP\n9-18\tテスト\tNOUN\n18-24\tです\tAUX\n24-27\t。\tPUNCT\n"
        japanese "${LITSEA_EXAMPLE_MODEL}" "これはテストです。")
    litsea_add_example(${variant} train
        "これ\nは\nテスト\nです\n。\n"
        "${LITSEA_EXAMPLE_CORPUS}" "${output}/features.txt" "${output}/trained.model")
endforeach()
