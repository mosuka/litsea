// The header alone, as C++: it must compile with the warnings of the tests as
// errors, and declare its functions as C functions.

#include "litsea.h"

extern const unsigned int litsea_header_cxx_abi;
const unsigned int litsea_header_cxx_abi = LITSEA_ABI_VERSION;

// Taking the address needs the declaration, and no definition.
extern uint32_t (*const litsea_header_cxx_function)(void);
uint32_t (*const litsea_header_cxx_function)(void) = &litsea_abi_version;
