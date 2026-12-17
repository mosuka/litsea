# The check of an archive of litsea-c of a release, extracted to
# LITSEA_PREFIX: what a user does with it. The header is compiled alone, and
# the examples are compiled, linked against each library of the archive, and
# run.
#
# scripts/check_litsea_c_archive.sh extracts an archive and runs this project:
#
#     cmake -S litsea-c/tests/archive -B <build> -DLITSEA_PREFIX=<directory> -DCMAKE_BUILD_TYPE=Release
#     cmake --build <build> --config Release
#     ctest --test-dir <build> -C Release --output-on-failure
cmake_minimum_required(VERSION 3.22)
project(litsea_c_archive LANGUAGES C CXX)

enable_testing()

include(../cmake/litsea_installed.cmake)
include(../cmake/litsea_examples.cmake)
