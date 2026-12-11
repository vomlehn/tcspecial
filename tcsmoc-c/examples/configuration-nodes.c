/*
 * configuration-nodes.c -- a configuration read through callbacks.
 *
 * Reads a configuration, YAML or XML by its extension, through a handler of
 * its own: each node's callback makes a record of the node, each type's
 * gathers its nodes' records into a list, and the file's prints every list
 * and frees it. So it shows how a handle made by one callback is handed to
 * the next, and the drop callback frees what the reading never handed on.
 *
 * Usage: configuration-nodes FILE [REFUSED]
 *
 * With REFUSED, the node of that name is refused, and the reading stops
 * there. Either way it ends by saying how many records and lists it made
 * and how many it freed, which are the same: nothing it made is lost.
 *
 * Built as C with gcc and as C++ with g++ by tests/c_and_cpp.rs.
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "tcsmoc-c.h"

/* What a handle is: the first member of each, so that drop knows which. */
enum kind {
	NODE, /* a struct node */
	LIST  /* a struct list */
};

/* A node's record. */
struct node {
	enum kind kind; /* NODE */
	char name[64];  /* its name */
	char type[128]; /* its type, and its maker and part if a device */
	int section;    /* its section, a TCS_SECTION_ number */
	size_t line;    /* its element's line, in XML; 0 in YAML */
};

/* A type's nodes' records. */
struct list {
	enum kind kind;      /* LIST */
	size_t count;        /* how many */
	struct node **nodes; /* each record, now the list's */
};

/* What every callback is given: what to refuse, and the counts. */
struct context {
	const char *refused; /* the name of the node to refuse, or NULL */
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
 * buffer: "i2c ti/ina226", or "compute" for a type that is not hardware.
 * Cut short where it is too long.
 *
 * @param to     The buffer.
 * @param size   Its size.
 * @param type   The type.
 * @param maker  The maker, or NULL for a type that is not hardware.
 * @param part   The part number, or NULL likewise. */
static void typed(char *to, size_t size, const char *type, const char *maker,
                  const char *part)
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
			release(c, list->nodes[i]);
		free(list->nodes);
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

/** Makes a node's record, or refuses the node.
 *
 * @param c          The context.
 * @param section    Its section.
 * @param node_type  Its type.
 * @param maker      Its maker, or NULL for a type that is not hardware.
 * @param part       Its part number, or NULL likewise.
 * @param name       Its name.
 * @param line       Its line, or 0.
 * @param made       Where the record goes.
 * @return           0, or -1 where it is the node to refuse. */
static int node(struct context *c, int section, const char *node_type,
                const char *maker, const char *part, const char *name,
                size_t line, void **made)
{
	struct node *n;

	if (c->refused != NULL && strcmp(c->refused, name) == 0) {
		tcs_handler_refuse("this node is the one refused");
		return -1;
	}
	n = (struct node *)malloc(sizeof *n);
	if (n == NULL) {
		tcs_handler_refuse("out of memory");
		return -1;
	}
	n->kind = NODE;
	copy(n->name, sizeof n->name, name);
	typed(n->type, sizeof n->type, node_type, maker, part);
	n->section = section;
	n->line = line;
	c->made++;
	*made = n;
	return 0;
}

/** Gathers a type's nodes' records into a list, which takes them.
 *
 * @param c      The context.
 * @param nodes  The records' handles, now this callback's.
 * @param made   Where the list goes.
 * @return       0, or -1 where there is no memory. */
static int gather(struct context *c, const tcs_handles *nodes, void **made)
{
	struct list *list = (struct list *)malloc(sizeof *list);
	size_t i;

	if (list != NULL)
		list->nodes = (struct node **)malloc((nodes->count + 1) *
		                                     sizeof *list->nodes);
	if (list == NULL || list->nodes == NULL) {
		free(list);
		for (i = 0; i < nodes->count; i++)
			release(c, nodes->items[i]);
		tcs_handler_refuse("out of memory");
		return -1;
	}
	list->kind = LIST;
	list->count = nodes->count;
	for (i = 0; i < nodes->count; i++)
		list->nodes[i] = (struct node *)nodes->items[i];
	c->made++;
	*made = list;
	return 0;
}

/** Prints each list of a section, and frees it.
 *
 * @param c      The context.
 * @param types  The section's lists, now this callback's. */
static void print(struct context *c, const tcs_handles *types)
{
	static const char *const sections[] = {"gateways", "vehicle",
	                                       "devices"};
	size_t i, j;

	for (i = 0; i < types->count; i++) {
		struct list *list = (struct list *)types->items[i];
		for (j = 0; j < list->count; j++) {
			const struct node *n = list->nodes[j];
			printf("node %s %s %s", sections[n->section], n->type,
			       n->name);
			if (n->line != 0)
				printf(" line %zu", n->line);
			printf("\n");
		}
		release(c, list);
	}
}

/* ---- YAML ---- */

/** The YAML handler's callback for a node: makes its record.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where it is refused. */
static int yaml_node(void *context, const tcs_yaml_node *parts, void **made)
{
	return node((struct context *)context, parts->section, parts->node_type,
	            parts->manufacturer, parts->part, parts->name, 0, made);
}

/** The YAML handler's callback for a type: gathers its nodes' records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where there is no memory. */
static int yaml_typed(void *context, const tcs_yaml_typed *parts, void **made)
{
	return gather((struct context *)context, &parts->nodes, made);
}

/** The YAML handler's callback for the file: prints every node, and frees
 * the records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0. */
static int yaml_file(void *context, const tcs_yaml_file *parts, void **made)
{
	struct context *c = (struct context *)context;

	print(c, &parts->gateways);
	print(c, &parts->vehicle);
	print(c, &parts->devices);
	*made = NULL;
	return 0;
}

/* ---- XML ---- */

/** The XML handler's callback for a node: makes its record.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where it is refused. */
static int xml_node(void *context, const tcs_xml_node *parts, void **made)
{
	return node((struct context *)context, parts->section, parts->node_type,
	            parts->manufacturer, parts->part, parts->name,
	            parts->at.line, made);
}

/** The XML handler's callback for a type: gathers its nodes' records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0, or -1 where there is no memory. */
static int xml_typed(void *context, const tcs_xml_typed *parts, void **made)
{
	return gather((struct context *)context, &parts->nodes, made);
}

/** The XML handler's callback for the file: prints every node, and frees
 * the records.
 *
 * @param context  The context.
 * @param parts    The parts.
 * @param made     Where what it makes goes.
 * @return         0. */
static int xml_file(void *context, const tcs_xml_file *parts, void **made)
{
	struct context *c = (struct context *)context;

	print(c, &parts->gateways);
	print(c, &parts->vehicle);
	print(c, &parts->devices);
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

/** Reads the configuration named on the command line through the
 * handler, and says what it made and freed.
 *
 * @param argc  How many words the command line has.
 * @param argv  The words: the program, the file and the node to refuse.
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
	if (dot != NULL && strcmp(dot, ".xtcs") == 0) {
		tcs_xml_handler h;
		memset(&h, 0, sizeof h);
		h.node = xml_node;
		h.typed = xml_typed;
		h.file = xml_file;
		h.drop = drop;
		read = tcs_xml_parse(text, &h, &c, &file);
	} else {
		tcs_yaml_handler h;
		memset(&h, 0, sizeof h);
		h.node = yaml_node;
		h.typed = yaml_typed;
		h.file = yaml_file;
		h.drop = drop;
		read = tcs_yaml_parse(text, &h, &c, &file);
	}
	free(text);
	if (read != 0)
		printf("refused: %s\n", tcs_last_error());
	printf("made %zu freed %zu\n", c.made, c.freed);
	return 0;
}
