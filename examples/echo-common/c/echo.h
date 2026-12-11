/*
 * echo.h -- what the echo examples' C and C++ programs share: the text
 * each part of a configuration is echoed as, in YAML and in XML, and the
 * check that the echo matches the file. The C form of ../echo.rs, which
 * says what the echo holds and in what layout; every language's echo of
 * a file is the same, byte for byte.
 *
 * Each part is echoed at the left margin, as a piece the part that holds
 * it takes and indents. Every function here that echoes returns a string
 * of its own, from malloc, that the caller frees; where memory runs out,
 * the program says so and exits, since an example has nothing better to
 * do then.
 *
 * Nothing here keeps state between calls, so it may be used from several
 * threads at once, each with its own pieces.
 */

#ifndef ECHO_H
#define ECHO_H

#include <stddef.h>
#include <stdint.h>

#include "tcsmoc-c.h"

#ifdef __cplusplus
extern "C" {
#endif

/* The language a file is read and echoed in. */
typedef enum echo_format {
	ECHO_YAML, /* YAML, a .ytcs file */
	ECHO_XML   /* XML, a .xtcs file */
} echo_format;

/* A part echoed: what a callback makes, and hands on to the callback of
 * the part that holds it. */
typedef struct echo_piece {
	char *key;          /* a tcspecial entry's name, by which the
	                       file puts them in order; else NULL */
	char *text;         /* the echo, at the left margin */
	char *manufacturer; /* a hardware node's maker; else NULL */
	char *part;         /* a hardware node's part number; else NULL */
	char *datasheet;    /* the datasheet its part gives; else NULL */
} echo_piece;

/* A node, as a callback is given it: the parts of a tcs_yaml_node or a
 * tcs_xml_node that the echo writes. */
typedef struct echo_node_said {
	int section;              /* TCS_SECTION_GATEWAYS, _VEHICLE or
	                             _DEVICES */
	const char *name;         /* its name */
	const char *group;        /* its group, or NULL */
	const char *manufacturer; /* its maker, or NULL */
	const char *part;         /* its part number, or NULL */
	const char *datasheet;    /* its part's datasheet, or NULL */
	const tcs_pairs *attributes; /* its attributes */
	const tcs_listeds *listed;   /* its lists */
	const tcs_texts *world_out;  /* its world-out links */
	const tcs_texts *moc_out;    /* its moc-out links */
	const tcs_texts *world_in;   /* its world-in names */
	const tcs_texts *moc_in;     /* its moc-in names */
} echo_node_said;

/* The whole file, each part of it a piece already echoed. */
typedef struct echo_file_said {
	const char *xml_schema_namespace; /* xmlns:xsi, or NULL */
	const char *xml_schema_location;  /* the schema, or NULL */
	const char *description;          /* the description, or NULL */
	const tcs_handles *include;       /* each include's piece */
	const echo_piece *exports;        /* the exports' piece, or NULL */
	int has_tcspecial;                /* whether it has tcspecial */
	const tcs_handles *tcspecial;     /* each of its entries' pieces */
	const tcs_handles *device_groups; /* each group's piece */
	const tcs_handles *gateways;      /* each gateways type's piece */
	const tcs_handles *vehicle;       /* each vehicle type's piece */
	const tcs_handles *devices;       /* each devices type's piece */
	const tcs_handles *commands;      /* each command's piece */
	const echo_piece *editor;         /* the editor's piece, or NULL */
} echo_file_said;

/** Makes a piece of an echo.
 *
 * @param text  The echo, from malloc; the piece takes it.
 * @return      The piece, from malloc, its other members NULL. */
echo_piece *echo_piece_of(char *text);

/** Frees a piece and everything in it.
 *
 * @param piece  The piece, or NULL. */
void echo_piece_free(echo_piece *piece);

/** Echoes an entry of include.
 *
 * @param format      The language to echo in.
 * @param subdiagram  The subdiagram's name.
 * @param path        The file it is read from.
 * @return            The echo. */
char *echo_include(echo_format format, const char *subdiagram,
                   const char *path);

/** Echoes the exports section.
 *
 * @param format     The language to echo in.
 * @param world_in   The names under world-in.
 * @param world_out  Under world-out.
 * @param moc_in     Under moc-in.
 * @param moc_out    Under moc-out.
 * @return           The echo. */
char *echo_exports(echo_format format, const tcs_texts *world_in,
                   const tcs_texts *world_out, const tcs_texts *moc_in,
                   const tcs_texts *moc_out);

/** Echoes an entry of the tcspecial section.
 *
 * @param format   The language to echo in.
 * @param key      Its name.
 * @param value    Its value, or NULL where it holds a mapping.
 * @param mapping  The mapping's names and values, where value is NULL.
 * @return         The echo. */
char *echo_setting(echo_format format, const char *key, const char *value,
                   const tcs_pairs *mapping);

/** Echoes an entry of device_groups.
 *
 * @param format    The language to echo in.
 * @param name      The group's name.
 * @param interval  Its interval, as written.
 * @return          The echo. */
char *echo_group(echo_format format, const char *name,
                 const char *interval);

/** Echoes a node at the left margin; its maker and part are its type's
 * to write.
 *
 * @param format  The language to echo in.
 * @param said    What the node says.
 * @return        The echo. */
char *echo_node(echo_format format, const echo_node_said *said);

/** Echoes an entry of a node section: a type and its nodes, each run of
 * nodes under one maker and part written under them once.
 *
 * @param format     The language to echo in.
 * @param node_type  The type.
 * @param nodes      Each node's piece, in the order written.
 * @return           The echo. */
char *echo_typed(echo_format format, const char *node_type,
                 const tcs_handles *nodes);

/** Echoes an entry of commands.
 *
 * @param format  The language to echo in.
 * @param from    The gateway node the command arrives on.
 * @param sets    What it sets: node.attribute.
 * @return        The echo. */
char *echo_command(echo_format format, const char *from, const char *sets);

/** Echoes an entry of the editor's nodes.
 *
 * @param format  The language to echo in.
 * @param node    The node it is about.
 * @param x       Across.
 * @param y       Down.
 * @return        The echo. */
char *echo_placed(echo_format format, const char *node, int32_t x,
                  int32_t y);

/** Echoes an entry of the editor's set-aside.
 *
 * @param format   The language to echo in.
 * @param node     The node it is about.
 * @param concern  The concern set aside.
 * @return         The echo. */
char *echo_aside(echo_format format, const char *node, const char *concern);

/** Echoes the editor's tcs-cfge section.
 *
 * @param format     The language to echo in.
 * @param nodes      Each entry of nodes's piece.
 * @param set_aside  Each entry of set-aside's piece.
 * @return           The echo. */
char *echo_editor(echo_format format, const tcs_handles *nodes,
                  const tcs_handles *set_aside);

/** Echoes the whole file, each section in the order a configuration
 * lists them.
 *
 * @param format  The language to echo in.
 * @param said    Each part of the file, echoed.
 * @return        The echo. */
char *echo_file(echo_format format, const echo_file_said *said);

/** Runs an echo example: reads the file the command line names, echoes
 * it, writes the echo to standard output, and checks that it matches the
 * file.
 *
 * @param program  The program's name, for its messages.
 * @param argc     The command line's count, as main is given it.
 * @param argv     The command line.
 * @param echo     Echoes a file's text in its language: the echo, from
 *                 malloc, or NULL where the file is refused, with why
 *                 written to *why.
 * @return         0 where the echo matches the file, and 1 otherwise,
 *                 having said where they first differ or why the file
 *                 could not be echoed. */
int echo_main(const char *program, int argc, char **argv,
              char *(*echo)(echo_format format, const char *text,
                            const char **why));

#ifdef __cplusplus
}
#endif

#endif /* ECHO_H */
