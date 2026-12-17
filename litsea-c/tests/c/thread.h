/* Threads, for the C tests: pthread, or the threads of Windows. */

#ifndef LITSEA_TESTS_THREAD_H
#define LITSEA_TESTS_THREAD_H

#ifdef _WIN32
#include <windows.h>
typedef HANDLE Thread;
#define THREAD_RETURN DWORD WINAPI
#define THREAD_RESULT(code) ((DWORD)(code))
typedef DWORD(WINAPI *ThreadFunction)(void *);
static int thread_start(Thread *thread, ThreadFunction function, void *argument) {
    *thread = CreateThread(NULL, 0, function, argument, 0, NULL);
    return *thread == NULL;
}
static int thread_join(Thread thread) {
    DWORD code = 1;
    if (WaitForSingleObject(thread, INFINITE) != WAIT_OBJECT_0 || !GetExitCodeThread(thread, &code)) {
        code = 1;
    }
    CloseHandle(thread);
    return (int)code;
}
#else
#include <pthread.h>
typedef pthread_t Thread;
static int thread_failed;
#define THREAD_RETURN void *
#define THREAD_RESULT(code) ((code) != 0 ? (void *)&thread_failed : NULL)
typedef void *(*ThreadFunction)(void *);
static int thread_start(Thread *thread, ThreadFunction function, void *argument) {
    return pthread_create(thread, NULL, function, argument);
}
static int thread_join(Thread thread) {
    void *result = NULL;
    if (pthread_join(thread, &result) != 0) {
        return 1;
    }
    return result != NULL;
}
#endif

#endif /* LITSEA_TESTS_THREAD_H */
