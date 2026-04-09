#include "../include/qiq.h"

#include <assert.h>

int main(void) {
    assert(qiq_abi_version() == QIQ_ABI_VERSION);
    return 0;
}

