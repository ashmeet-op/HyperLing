#include <jni.h>
#include <android/native_activity.h>
#include "game-activity/GameActivity.h"

extern "C" {
JNIEXPORT jlong JNICALL Java_com_google_androidgamesdk_GameActivity_initializeNativeCode(
    JNIEnv *env, jobject thiz,
    jstring internalDataPath, jstring externalDataPath, jstring apkPath,
    jobject assetManager, jbyteArray savedState, jobject configuration
) {
    return (jlong)1;
}
}
