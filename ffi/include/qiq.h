#ifndef QIQ_H
#define QIQ_H

#include <stdint.h>

#define QIQ_ABI_VERSION 1u

typedef enum qiq_status_code {
    QIQ_STATUS_OK = 0,
    QIQ_STATUS_INVALID_ARGUMENT = 1,
    QIQ_STATUS_INTERNAL_ERROR = 2
} qiq_status_code;

uint32_t qiq_abi_version(void);

#endif

