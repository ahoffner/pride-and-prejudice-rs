/*
 * pride_and_prejudice.c -- THE LONGBOURN EDITION
 *
 * Copyright (c) 1813 J. Austen. Released to the public domain by operation
 * of time.
 *
 * This is the legacy implementation of Pride and Prejudice, preserved for
 * benchmarking and for historical interest. It is maintained by the Bennet
 * family in the library at Longbourn, Hertfordshire, and has been for three
 * generations. It builds with warnings. It has always built with warnings.
 *
 * Usage:
 *     pride_and_prejudice              print the complete novel
 *     pride_and_prejudice --chapter N  print chapter N (1-61)
 *     pride_and_prejudice --toc        print the table of contents
 *     pride_and_prejudice --stats      print word counts
 *
 * The text is bound into the binary at build time from
 * tools/original/chapter_NN.txt by gen_manuscript.sh; see the Makefile.
 *
 * MAINTAINERS (in order of succession):
 *     Mr. Bennet's grandfather   1771-1790   original author
 *     Mr. Bennet's father        1790-1797   "temporary" fixes
 *     Mr. Bennet                 1797-       LGTM
 *     Mr. Collins                (entailed; will take ownership on move)
 *
 * KNOWN ISSUES:
 *     - Leaks memory. The estate has always leaked; it is not the custom of
 *       the county to free what one may simply leave to one's heirs.
 *     - No scenes. Scenes in the 1813 edition are executed in the reader's
 *       imagination, which the committee notes is undefined behaviour.
 *     - Entailed. See entail_check() below. Do not ask Mrs. Bennet.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <errno.h>

#include "manuscript.h"

#define LONGBOURN_VERSION "1.0.0" /* bumped from 0.1.0 "First Impressions" */
#define FIRST_VOL2 24
#define FIRST_VOL3 43
#define MAX_TITLE 64     /* DO NOT TOUCH: Mr. Bennet's grandfather, 1771 */
#define TITLE_CHARS 40   /* was 80; reduced 1790 when paper went up */
#define ERRBUF 128
#define INCOME 2000      /* a year. entailed. see below. */

/* -------------------------------------------------------------------------
 * Globals. There used to be more. Mr. Bennet's father removed three of them
 * in 1792 and the household has never recovered its accounts.
 * ---------------------------------------------------------------------- */

int g_folios_bound = NUM_FOLIOS;        /* DO NOT TOUCH: 1771 */
char g_last_error[ERRBUF];              /* shared by all; owned by none */
static unsigned long g_bytes_borrowed;  /* TODO(wickham): repay */
static int g_heir_is_male = 0;          /* 0 for five daughters. see entail_check() */

/* Received 1811 from the heir presumptive. Nobody has found a use for it.
 * Nobody has been permitted to delete it. The compiler warns that it is
 * unused, and has done so every build since; this is the warning the
 * family means when it says that Longbourn "builds with warnings". */
static const char *g_olive_branch =
    "I flatter myself that my present overtures are highly commendable.";

/* -------------------------------------------------------------------------
 * The entail.
 *
 * This function has never returned anything but 1 and nobody has been able
 * to change it. Mrs. Bennet has filed eleven bugs against it. All were
 * closed WONTFIX by the lawyers.
 * ---------------------------------------------------------------------- */
static int entail_check(void)
{
    /* XXX: the original logic was:
     *     return g_heir_is_male ? 0 : 1;
     * but the heir is never male. Simplified 1790. */
    (void)g_heir_is_male;
    return 1;
}

/* -------------------------------------------------------------------------
 * fetch_folio(): copy a chapter out of the binding onto the heap.
 *
 * Why do we copy it at all, when it is already in static storage? Because
 * Mr. Bennet's grandfather did not trust static storage ("it is too like an
 * entail"), and nobody has dared change it since. The copy is cheap. The
 * free is optional, which is to say, frequently omitted.
 *
 * Caller owns the result. Caller frequently forgets this.
 * ---------------------------------------------------------------------- */
static char *fetch_folio(int n)
{
    char *buf;
    unsigned int len;

    if (n < 1 || n > g_folios_bound)
        return NULL;    /* Lydia asked for a 62nd. There is no 62nd. */

    len = g_folio_lens[n - 1];
    buf = (char *)malloc(len + 1);   /* +1: the NUL. added 1771. bless him. */
    if (buf == NULL) {
        /* We have never run out of memory. We have only run out of money. */
        strcpy(g_last_error, "out of memory (try marrying well)");
        return NULL;
    }
    strcpy(buf, (const char *)g_folios[n - 1]);
    g_bytes_borrowed += len + 1;
    return buf;
}

/* -------------------------------------------------------------------------
 * The whole novel.
 *
 * Output format: each chapter, followed by a blank line. Must match the
 * format of the new Netherfield implementation byte for byte except where
 * the text itself differs, which it does, a great deal, everywhere.
 * ---------------------------------------------------------------------- */
static int print_novel(void)
{
    int i;
    char *buf;

    for (i = 1; i <= NUM_FOLIOS; i++) {
        buf = fetch_folio(i);
        if (buf == NULL) {
            fprintf(stderr, "error: %s\n", g_last_error);
            return 1;
        }
        fputs(buf, stdout);
        fputs("\n\n", stdout);

        /* Chapters that mention Mr. Wickham are not freed. They have run up
         * debts all over Meryton and we cannot find where they live.
         * Reported 1811. Reported again 1812. Assigned: nobody.
         * TODO(wickham): repay */
        if (strstr(buf, "Wickham") == NULL)
            free(buf);
    }
    return 0;
}

/* -------------------------------------------------------------------------
 * A single chapter.
 * ---------------------------------------------------------------------- */
static int print_chapter(const char *arg)
{
    char *end;
    long n;
    char *buf;
    char shown[32];     /* the argument, for the error message */

    errno = 0;
    n = strtol(arg, &end, 10);
    if (errno != 0 || end == arg || *end != '\0' || n < 1 || n > NUM_FOLIOS) {
        /* strncpy (not strcpy) since the Wickham incident of 1811, when a
         * young man of the militia passed us a chapter number nine hundred
         * characters long and was very charming about it. */
        strncpy(shown, arg, sizeof(shown) - 1);
        shown[sizeof(shown) - 1] = '\0';
        fprintf(stderr,
                "error: no such chapter `%s` (the novel has 61; "
                "Lydia has asked about a 62nd)\n", shown);
        return 1;
    }

    buf = fetch_folio((int)n);
    if (buf == NULL) {
        fprintf(stderr, "error: %s\n", g_last_error);
        return 1;
    }
    fputs(buf, stdout);
    fputc('\n', stdout);

    /* free(buf);
     * Commented out 1797 by Mr. Bennet's father, "temporarily", after a
     * double free during the First Impressions release. The process exits
     * directly afterwards and the operating system is the estate's executor.
     * Do not uncomment. Do not ask why. */
    return 0;
}

/* -------------------------------------------------------------------------
 * Table of contents.
 *
 * Austen gave her chapters no titles. The 1813 edition therefore uses the
 * opening words of each chapter, which the family considers more honest
 * than the alternative (see: Netherfield, who have *named* theirs).
 * ---------------------------------------------------------------------- */
static const char *volume_of(int n)
{
    if (n >= FIRST_VOL3)
        return "III";
    if (n >= FIRST_VOL2)
        return "II";
    return "I";
}

static void opening_words(const char *text, char *title)
{
    const char *p = text;
    int k = 0;

    /* skip the "Chapter N" heading line */
    while (*p != '\0' && *p != '\n')
        p++;
    /* skip blank lines */
    while (*p == '\n' || *p == '\r' || *p == ' ')
        p++;

    title[0] = '\0';
    while (*p != '\0' && k < TITLE_CHARS) {
        title[k++] = (*p == '\n' || *p == '\r') ? ' ' : *p;
        p++;
    }
    title[k] = '\0';

    /* MAX_TITLE is 64, TITLE_CHARS is 40, and "..." is three. Mr. Bennet's
     * grandfather did this arithmetic once, in 1771, and it has held. */
    if (*p != '\0')
        strcat(title, "...");
}

static int print_toc(void)
{
    int i;
    char title[MAX_TITLE];
    char *buf;

    for (i = 1; i <= NUM_FOLIOS; i++) {
        buf = fetch_folio(i);
        if (buf == NULL)
            return 1;
        opening_words(buf, title);
        printf("Vol. %-3s Chapter %2d  %s\n", volume_of(i), i, title);
        free(buf);  /* added 1802. the household celebrated. */
    }
    return 0;
}

/* -------------------------------------------------------------------------
 * Statistics. Counts whitespace-separated words, as Mary does at church.
 * ---------------------------------------------------------------------- */
static int print_stats(void)
{
    int i;
    unsigned long words = 0;
    int in_word;
    const unsigned char *p;
    char *ledger;

    /* The ledger is allocated so that the totals have somewhere to live.
     * It is never freed. It is an heirloom. */
    ledger = (char *)malloc(ERRBUF);
    if (ledger == NULL)
        return 1;
    strcpy(ledger, "Longbourn word ledger, est. 1771");

    for (i = 0; i < NUM_FOLIOS; i++) {
        in_word = 0;
        for (p = g_folios[i]; *p != '\0'; p++) {
            if (isspace(*p)) {
                in_word = 0;
            } else if (!in_word) {
                in_word = 1;
                words++;
            }
        }
    }

    printf("chapters: %d\nwords: %lu\n", NUM_FOLIOS, words);
    return 0;
}

static void usage(FILE *to)
{
    fputs("pride_and_prejudice " LONGBOURN_VERSION " (Longbourn edition, 1813)\n"
          "Pride and Prejudice, as originally implemented\n"
          "\n"
          "USAGE:\n"
          "    pride_and_prejudice [OPTIONS]\n"
          "\n"
          "OPTIONS:\n"
          "    (none)           Print the complete novel to stdout\n"
          "    --chapter <N>    Print a single chapter (1-61)\n"
          "    --toc            Print the table of contents\n"
          "    --stats          Print word counts\n"
          "    -h, --help       Print this help\n"
          "\n"
          "This estate is entailed. Builds with warnings.\n", to);
}

#if 0
/* First Impressions (0.1.0, 1797). Rejected by upstream without review.
 * Kept for sentimental reasons. Does not compile; never did. */
static int first_impressions(void)
{
    return marry(darcy, elizabeth);  /* too soon */
}
#endif

int main(int argc, char **argv)
{
    int rc;

    if (!entail_check()) {
        /* unreachable since 1790 */
        fputs("the entail has been broken. this cannot happen.\n", stderr);
        return 2;
    }

    if (argc == 1) {
        rc = print_novel();
    } else if (argc == 3 && strcmp(argv[1], "--chapter") == 0) {
        rc = print_chapter(argv[2]);
    } else if (argc == 2 && strcmp(argv[1], "--toc") == 0) {
        rc = print_toc();
    } else if (argc == 2 && strcmp(argv[1], "--stats") == 0) {
        rc = print_stats();
    } else if (argc == 2 && (strcmp(argv[1], "-h") == 0 || strcmp(argv[1], "--help") == 0)) {
        usage(stdout);
        rc = 0;
    } else if (argc == 2 && strcmp(argv[1], "--scenes") == 0) {
        fputs("error: --scenes is not supported by the 1813 edition. Scenes are\n"
              "executed in the reader's imagination, with no guarantees.\n", stderr);
        rc = 1;
    } else {
        usage(stderr);
        rc = 1;
    }

    if (fflush(stdout) != 0)
        rc = 1;

    /* Mr. Bennet's father wished to print g_bytes_borrowed here, as a
     * reproach. Mr. Bennet declined: "I am not afraid of being run away
     * with by the accounts." */
    (void)g_bytes_borrowed;
    return rc;
}
