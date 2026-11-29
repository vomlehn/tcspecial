/*
 * simulator-payloads.c -- a simulator file read through callbacks.
 *
 * Reads a simulator file, YAML or XML by its extension, through a handler
 * of its own: each simulated payload's callback makes a record of it, and
 * each physical component's another, each type's gathers its records into
 * a list, and the file's prints every list and frees it, as
 * configuration-nodes.c does for a configuration's nodes.
 *
 * Usage: simulator-payloads FILE [REFUSED]
 *
 * With REFUSED, the payload or component of that name is refused, and the
 * reading stops there. Either way it ends by saying how many records and
 * lists it made and how many it freed, which are the same.
 *
 * Built as C with gcc and as C++ with g++ by tests/c_and_cpp.rs.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "tcsmoc-c.h"

/* What a handle is: the first member of each, so that drop knows which. */
enum kind {
	RECORD, /* a struct record */
	LIST    /* a struct list */
};

/* A payload's or a component's record. */
struct record {
	enum kind kind;    /* RECORD */
	const char *what;  /* "payload" or "component"; static */
	char name[64];     /* its name */
	char type[128];    /* its type, and its maker and part if a device */
	size_t line;       /* its element's line, in XML; 0 in YAML */
};

/* A type's records. */
struct list {
	enum kind kind;          /* LIST */
	size_t count;            /* how many */
	struct record **records; /* each record, now the list's */
};

/* What every callback is given: what to refuse, and the counts. */
struct context {
	const char *refused; /* the name to refuse, or NULL */
	size_t made;         /* records and lists made */
	size_t freed;        /* records and lists freed */
};

/** Copies a string into a fixed buffer, cut short where it is too long.
 *
 * @param to    The buffer.
 * @param size  Its size.
 * @param from  The string. */
static void copy(char *to, size_t size, const char *from)
{
	strncpy(to, from, size - 1);
	to[size - 1] = '\0';
}

/** Writes a type, and the maker and part a device is under, into a fixed
 * buffer: "i2c ti/ina226", or "compute" for a type that is not a device.
 * Cut short where it is too long.
 *
 * @param to     The buffer.
 * @param size   Its size.
 * @param type   The type.
 * @param maker  The maker, or NULL for a type that is not a device.
 * @param part   The part number, or NULL likewise. */
static void typed(char *to, size_t size, const char *type,
                  const char *maker, const char *part)
{
	if (maker != NULL && part != NULL)
		snprintf(to, size, "%s %s/%s", type, maker, part);
	else
		snprintf(to, size, "%s", type);
}

/** Frees a handle of either kind, and counts it.
 *
 * @param c     The context.
 * @param made  The handle, or NULL. */
static void release(struct context *c, void *made)
{
	enum kind *kind = (enum kind *)made;
	size_t i;

	if (made == NULL)
		return;
	if (*kind == LIST) {
		struct list *list = (struct list *)made;
		for (i = 0; i < list->count; i++)
			release(c, list->records[i]);
		free(list->records);
	}
	free(made);
	c->freed++;
}

/** The handler's drop: frees a handle the reading never handed on.
 *
 * @param context  The context.
 * @param made     The handle. */
static void drop(void *context, void *made)
{
	release((struct context *)context, made);
}

/** Makes a record, or refuses the thing.
 *
 * @param c      The context.
 * @param what   "payload" or "component".
 * @param type   Its type.
 * @param maker  Its maker, or NULL for a type that is not a device.
 * @param part   Its part number, or NULL likewise.
 * @param name   Its name.
 * @param line   Its line, or 0.
 * @param made   Where the record goes.
 * @return       0, or -1 where it is the one to refuse. */
static int record(struct context *c, const char *what, const char *type,
                  const char *maker, const char *part, const char *name,
                  size_t line, void **made)
{
	struct record *r;

	if (c->refused != NULL && strcmp(c->refused, name) == 0) {
		tcs_handler_refuse("this is the one refused");
		return -1;
	}
	r = (struct record *)malloc(sizeof *r);
	if (r == NULL) {
		tcs_handler_refuse("out of memory");
		return -1;
	}
	r->kind = RECORD;
	r->what = what;
	copy(r->name, sizeof r->name, name);
	typed(r->type, sizeof r->type, type, maker, part);
	r->line = line;
	c->made++;
	*made = r;
	return 0;
}

/** Gathers a type's records into a list, which takes them.
 *
 * @param c        The context.
 * @param records  The records' handles, now this callback's.
 * @param made     Where the list goes.
 * @return         0, or -1 where there is no memory. */
static int gather(struct context *c, const tcs_handles *records, void **made)
{
	struct list *list = (struct list *)malloc(sizeof *list);
	size_t i;

	if (list != NULL)
		list->records = (struct record **)malloc(
			(records->count + 1) * sizeof *list->records);
	if (list == NULL || list->records == NULL) {
		free(list);
		for (i = 0; i < records->count; i++)
			release(c, records->items[i]);
		tcs_handler_refuse("out of memory");
		return -1;
	}
	list->kind = LIST;
	list->count = records->count;
	for (i = 0; i < records->count; i++)
		list->records[i] = (struct record *)records->items[i];
	c->made++;
	*made = list;
	return 0;
}

/** Prints each list, and frees it.
 *
 * @param c      The context.
 * @param lists  The lists, now this callback's. */
static void print(struct context *c, const tcs_handles *lists)
{
	size_t i, j;

	for (i = 0; i < lists->count; i++) {
		struct list *list = (struct list *)lists->items[i];
		for (j = 0; j < list->count; j++) {
			const struct record *r = list->records[j];
			printf("%s %s %s", r->what, r->type, r->name);
			if (r->line != 0)
				printf(" line %zu", r->line);
			printf("\n");
		}
		release(c, list);
	}
}

/* ---- YAML ---- */

/** The YAML handler's callback for a simulated payload: makes its record.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where it is refused. */
static int yaml_payload(void *context, const tcs_sim_yaml_payload *parts,
                        void **made)
{
	return record((struct context *)context, "payload",
	              parts->payload_type, parts->manufacturer, parts->part,
	              parts->name, 0, made);
}

/** The YAML handler's callback for a payload type: gathers its records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where there is no memory. */
static int yaml_payload_type(void *context,
                             const tcs_sim_yaml_payload_type *parts,
                             void **made)
{
	return gather((struct context *)context, &parts->payloads, made);
}

/** The YAML handler's callback for a physical component: makes its
 * record.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where it is refused. */
static int yaml_component(void *context, const tcs_sim_yaml_component *parts,
                          void **made)
{
	return record((struct context *)context, "component",
	              parts->component_type, NULL, NULL, parts->name, 0, made);
}

/** The YAML handler's callback for a component type: gathers its records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where there is no memory. */
static int yaml_component_type(void *context,
                               const tcs_sim_yaml_component_type *parts,
                               void **made)
{
	return gather((struct context *)context, &parts->components, made);
}

/** The YAML handler's callback for the world: prints its components, and
 * frees the records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0. */
static int yaml_world(void *context, const tcs_sim_yaml_world *parts,
                      void **made)
{
	print((struct context *)context, &parts->components);
	*made = NULL;
	return 0;
}

/** The YAML handler's callback for the file: prints every payload, and
 * frees the records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0. */
static int yaml_file(void *context, const tcs_sim_yaml_file *parts,
                     void **made)
{
	print((struct context *)context, &parts->payloads);
	*made = NULL;
	return 0;
}

/* ---- XML ---- */

/** The XML handler's callback for a simulated payload: makes its record.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where it is refused. */
static int xml_payload(void *context, const tcs_sim_xml_payload *parts,
                       void **made)
{
	return record((struct context *)context, "payload",
	              parts->payload_type, parts->manufacturer, parts->part,
	              parts->name, parts->at.line, made);
}

/** The XML handler's callback for a <type>: gathers its records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where there is no memory. */
static int xml_payload_type(void *context,
                            const tcs_sim_xml_payload_type *parts,
                            void **made)
{
	return gather((struct context *)context, &parts->payloads, made);
}

/** The XML handler's callback for the file: prints every payload, and
 * frees the records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0. */
static int xml_file(void *context, const tcs_sim_xml_file *parts,
                    void **made)
{
	print((struct context *)context, &parts->payloads);
	*made = NULL;
	return 0;
}

/** Reads a whole file into memory.
 *
 * @param path  The file.
 * @return      Its text, NUL-terminated, to be freed; NULL where it cannot
 *              be read. */
static char *slurp(const char *path)
{
	FILE *f = fopen(path, "rb");
	char *text;
	long size;

	if (f == NULL)
		return NULL;
	if (fseek(f, 0, SEEK_END) != 0 || (size = ftell(f)) < 0 ||
	    fseek(f, 0, SEEK_SET) != 0) {
		fclose(f);
		return NULL;
	}
	text = (char *)malloc((size_t)size + 1);
	if (text != NULL && fread(text, 1, (size_t)size, f) != (size_t)size) {
		free(text);
		text = NULL;
	}
	if (text != NULL)
		text[size] = '\0';
	fclose(f);
	return text;
}

/** Reads the simulator file named on the command line through the
 * handler, and says what it made and freed.
 *
 * @param argc  How many words the command line has.
 * @param argv  The words: the program, the file and the name to refuse.
 * @return      0, or 1 or 2 where the file or the command line is wrong. */
int main(int argc, char **argv)
{
	struct context c;
	void *file = NULL;
	const char *dot;
	char *text;
	int read;

	if (argc < 2 || argc > 3) {
		fprintf(stderr, "usage: %s FILE [REFUSED]\n", argv[0]);
		return 2;
	}
	text = slurp(argv[1]);
	if (text == NULL) {
		perror(argv[1]);
		return 1;
	}
	c.refused = argc == 3 ? argv[2] : NULL;
	c.made = 0;
	c.freed = 0;
	dot = strrchr(argv[1], '.');
	if (dot != NULL && strcmp(dot, ".xml") == 0) {
		tcs_sim_xml_handler h;
		memset(&h, 0, sizeof h);
		h.payload = xml_payload;
		h.payload_type = xml_payload_type;
		h.file = xml_file;
		h.drop = drop;
		read = tcs_sim_xml_parse(text, &h, &c, &file);
	} else {
		tcs_sim_yaml_handler h;
		memset(&h, 0, sizeof h);
		h.payload = yaml_payload;
		h.payload_type = yaml_payload_type;
		h.component = yaml_component;
		h.component_type = yaml_component_type;
		h.world = yaml_world;
		h.file = yaml_file;
		h.drop = drop;
		read = tcs_sim_yaml_parse(text, &h, &c, &file);
	}
	free(text);
	if (read != 0)
		printf("refused: %s\n", tcs_last_error());
	printf("made %zu freed %zu\n", c.made, c.freed);
	return 0;
}
