#ifndef ANDROID_NATIVE_APP_GLUE_H
#define ANDROID_NATIVE_APP_GLUE_H
#include <android/native_activity.h>
#include <android/configuration.h>
#include <android/rect.h>
#include <android/native_window.h>
struct android_app {
    void* userData;
    void (*onAppCmd)(struct android_app* app, int32_t cmd);
    int32_t (*onInputEvent)(struct android_app* app, AInputEvent* event);
    ANativeActivity* activity;
    AConfiguration* config;
    void* savedState;
    size_t savedStateSize;
    int destroyRequested;
    int running;
    int initialized;
    int windowWaiting;
    int contentRectChanged;
    ANativeWindow* window;
    ARect contentRect;
    int activityState;
};
#endif
