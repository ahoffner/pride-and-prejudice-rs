/*
 * peak_rss.c -- report the peak resident set size of a command, in KiB.
 *
 * Usage: peak_rss CMD [ARGS...]     (CMD's stdout is sent to /dev/null)
 *
 * Why not measure from Python? On Linux a child's ru_maxrss starts from the
 * RSS of the process that forked it, so a 15 MiB interpreter would report
 * every 1 MiB program as a 15 MiB program. This helper is small, so the
 * floor it imposes is small. Built by tools/bench.sh.
 */
#define _DEFAULT_SOURCE
#include <fcntl.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

int main(int argc, char **argv)
{
    struct rusage ru;
    int status;
    pid_t pid;

    if (argc < 2) {
        fputs("usage: peak_rss CMD [ARGS...]\n", stderr);
        return 2;
    }
    pid = fork();
    if (pid < 0) {
        perror("fork");
        return 2;
    }
    if (pid == 0) {
        int null = open("/dev/null", O_WRONLY);
        if (null >= 0)
            dup2(null, STDOUT_FILENO);
        execvp(argv[1], argv + 1);
        perror("execvp");
        _exit(127);
    }
    if (wait4(pid, &status, 0, &ru) < 0) {
        perror("wait4");
        return 2;
    }
    if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) {
        fprintf(stderr, "peak_rss: %s did not exit cleanly\n", argv[1]);
        return 1;
    }
    printf("%ld\n", ru.ru_maxrss);
    return 0;
}
