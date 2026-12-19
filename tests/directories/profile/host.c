// Test-only Linux libc bridge. The private test ABI uses signed 64-bit words.
// DIR tokens never leave the fixture binding. No traversal or buffering policy.
#define _GNU_SOURCE
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

typedef int64_t word;
typedef struct { DIR *dir; struct dirent *current; } Stream;
static word live;
static word reason(void) {
    switch (errno) {
    case ENOENT: return 3;
    case EEXIST: return 4;
    case EACCES: case EPERM: case EROFS: return 5;
    case ENOTDIR: return 6;
    case ELOOP: return 7;
    case EBUSY: return 8;
    case EOVERFLOW: return 10;
    case ENOSYS: case EOPNOTSUPP: return 12;
    case EINVAL: case ENAMETOOLONG: return 1;
    default: return 13;
    }
}
static word kind(mode_t m) {
    return S_ISREG(m) ? 1 : S_ISDIR(m) ? 2 : S_ISLNK(m) ? 3 : 4;
}
// A trailing slash on a non-root can force a final symlink lookup.
static int ambiguous(const char *s) {
    size_t n = strlen(s);
    return n && s[n-1] == '/' && strspn(s, "/") != n;
}
word dir_create(const char *s) { return mkdir(s, 0700) ? reason() : 0; }
static struct stat observed;
word dir_inspect(const char *s) {
    if (ambiguous(s)) return -1;
    if (lstat(s, &observed)) return -reason();
    return kind(observed.st_mode);
}
word dir_size(void) { return observed.st_size; }
static word acquire(int parent, const char *name) {
    int fd = openat(parent, name, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
    if (fd < 0) return -reason();
    DIR *dir = fdopendir(fd);
    if (!dir) { word why = reason(); close(fd); return -why; }
    Stream *s = calloc(1, sizeof *s);
    if (!s) { closedir(dir); return -13; }
    s->dir = dir;
    ++live;
    return (word)(intptr_t)s;
}
word dir_open(const char *s) { return ambiguous(s) ? -1 : acquire(AT_FDCWD, s); }
word dir_child(Stream *s) { return acquire(dirfd(s->dir), s->current->d_name); }
word dir_next(Stream *s) {
    errno = 0;
    s->current = readdir(s->dir);
    if (!s->current) return errno ? -reason() : 0;
    return (word)strlen(s->current->d_name);
}
word dir_byte(Stream *s, word i) { return (unsigned char)s->current->d_name[i]; }
word dir_kind(Stream *s) {
    struct stat st;
    if (fstatat(dirfd(s->dir), s->current->d_name, &st, AT_SYMLINK_NOFOLLOW)) return -reason();
    return kind(st.st_mode);
}
word dir_close(Stream *s) {
    word why = closedir(s->dir) ? reason() : 0;
    free(s);
    --live;
    return why;
}
word dir_live(void) { return live; }
word dir_swap(void) {
    if (renameat(AT_FDCWD, "swap/src", AT_FDCWD, "moved")) return reason();
    return symlink("../outside", "swap/src") ? reason() : 0;
}
// One unlinkat AT_REMOVEDIR, which never follows a final link and never
// recurses. A nonempty directory is host reason 16. ENOTDIR on a final link
// is diagnosed afterwards as LinkRefused. A pending injected errno replaces
// the system call once, leaving the entry untouched.
static int injected;
word dir_remove_fault(word e) { injected = (int)e; return 0; }
word dir_remove(const char *s) {
    struct stat st;
    if (injected) { errno = injected; injected = 0; }
    else if (!unlinkat(AT_FDCWD, s, AT_REMOVEDIR)) return 0;
    int e = errno;
    if (e == ENOTEMPTY || e == EEXIST) return 16;
    if (e == ENOTDIR && !fstatat(AT_FDCWD, s, &st, AT_SYMLINK_NOFOLLOW) && S_ISLNK(st.st_mode)) return 7;
    errno = e;
    return reason();
}
