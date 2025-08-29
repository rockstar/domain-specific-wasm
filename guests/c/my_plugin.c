#include "plugin.h"

void exports_plugin_initialize() {
    plugin_string_t message;
    plugin_string_set(&message, "Plugin initialized");

    rustforge_plugin_host_print(&message);
}

void exports_plugin_destroy() {
    plugin_string_t message;
    plugin_string_set(&message, "Plugin destroyed");

    rustforge_plugin_host_print(&message);
}