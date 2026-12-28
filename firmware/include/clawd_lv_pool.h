#pragma once

// LVGL's object pool (LV_MEM_POOL_ALLOC, this fork): in PSRAM where the board
// has any, leaving the internal RAM to WiFi (cloud.h); else on the heap.
#include <esp32-hal-psram.h>
#include <stdlib.h>

static inline void* clawd_lv_pool(size_t size) {
    void* p = ps_malloc(size);
    return p ? p : malloc(size);
}
