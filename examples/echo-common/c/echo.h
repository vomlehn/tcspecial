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
#include <stdlib.h>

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

/** Copies a string into memory of its own, from malloc.
 *
 * @param s  The string, or NULL.
 * @return   The copy, or NULL for NULL. */
char *echo_copied(const char *s);

/** Makes a piece of an echo.
 *
 * @param text  The echo, from malloc; the piece takes it.
 * @return      The piece, from malloc, its other members NULL. */
echo_piece *echo_piece_of(char *text);

/** Frees a piece and everything in it.
 *
 * @param piece  The piece, or NULL. */
void echo_piece_free(echo_piece *piece);

/** Frees every piece a set of handles holds, though not the handles.
 *
 * @param handles  The pieces. */
void echo_pieces_free(const tcs_handles *handles);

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

/** Echoes a node as a piece that keeps its maker, part and datasheet,
 * by which echo_typed writes each run of nodes under one part once.
 *
 * @param format  The language to echo in.
 * @param said    What the node says.
 * @return        The piece. */
echo_piece *echo_node_piece(echo_format format, const echo_node_said *said);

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
 * @param echo     Echoes a file's text in its language, given context
 *                 too: the echo, from malloc, or NULL where the file is
 *                 refused, with why written to *why.
 * @param context  What echo is given.
 * @return         0 where the echo matches the file, and 1 otherwise,
 *                 having said where they first differ or why the file
 *                 could not be echoed. */
int echo_main(const char *program, int argc, char **argv,
              char *(*echo)(echo_format format, const char *text,
                            void *context, const char **why),
              void *context);

#ifdef __cplusplus
}
#endif

#ifdef __cplusplus

/*
 * For the C++ programs, which read through tcs::config: the C++ values it
 * gives, seen as the C the echo code above takes, and pieces that free
 * themselves.
 */

#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

namespace echo {

/* Frees a piece, for std::unique_ptr. */
struct PieceFree {
	/** Frees the piece.
	 *
	 * @param piece  The piece. */
	void operator()(echo_piece *piece) const { echo_piece_free(piece); }
};

/* A piece that frees itself. */
using Piece = std::unique_ptr<echo_piece, PieceFree>;

/** Takes an echo from malloc as a std::string.
 *
 * @param s  The echo; freed.
 * @return   It. */
inline std::string taken(char *s)
{
	std::string out(s);
	std::free(s);
	return out;
}

/** Makes a piece of an echo.
 *
 * @param s  The echo, from malloc; the piece takes it.
 * @return   The piece. */
inline Piece piece(char *s) { return Piece(echo_piece_of(s)); }

/* Strings seen as a tcs_texts. */
class Texts {
public:
	/* A copy would point at the original's storage. */
	Texts(const Texts &) = delete;
	/** Moves the view, whose storage stays where it is. */
	Texts(Texts &&) noexcept = default;

	/** Sees strings as C sees them.
	 *
	 * @param texts  The strings, which must outlive this. */
	explicit Texts(const std::vector<std::string> &texts)
	{
		for (const std::string &text : texts)
			items_.push_back(text.c_str());
		shown_ = tcs_texts{items_.data(), items_.size()};
	}

	/** Gives what this sees, as C sees it.
	 *
	 * @return  The strings, as C sees them. */
	const tcs_texts *get() const { return &shown_; }

private:
	std::vector<const char *> items_; /* each string */
	tcs_texts shown_;                 /* items_, as C sees them */
};

/* Names and values seen as a tcs_pairs. */
class Pairs {
public:
	/* A copy would point at the original's storage. */
	Pairs(const Pairs &) = delete;
	/** Moves the view, whose storage stays where it is. */
	Pairs(Pairs &&) noexcept = default;

	/** Sees names and values as C sees them.
	 *
	 * @param pairs  The names and values, which must outlive this. */
	explicit Pairs(const std::vector<tcs::config::Pair> &pairs)
	{
		for (const tcs::config::Pair &pair : pairs)
			items_.push_back(tcs_pair{pair.first.c_str(),
			                          pair.second.c_str()});
		shown_ = tcs_pairs{items_.data(), items_.size()};
	}

	/** Gives what this sees, as C sees it.
	 *
	 * @return  The names and values, as C sees them. */
	const tcs_pairs *get() const { return &shown_; }

private:
	std::vector<tcs_pair> items_; /* each name and value */
	tcs_pairs shown_;             /* items_, as C sees them */
};

/* Listed attributes seen as a tcs_listeds. */
class Listeds {
public:
	/* A copy would point at the original's storage. */
	Listeds(const Listeds &) = delete;
	/** Moves the view, whose storage stays where it is. */
	Listeds(Listeds &&) noexcept = default;

	/** Sees listed attributes as C sees them.
	 *
	 * @param listed  The attributes, which must outlive this. */
	explicit Listeds(const std::vector<tcs::config::Listed> &listed)
	{
		for (const tcs::config::Listed &each : listed)
			values_.emplace_back(each.second);
		for (std::size_t i = 0; i < listed.size(); i++)
			items_.push_back(tcs_listed{listed[i].first.c_str(),
			                            *values_[i].get()});
		shown_ = tcs_listeds{items_.data(), items_.size()};
	}

	/** Gives what this sees, as C sees it.
	 *
	 * @return  The attributes, as C sees them. */
	const tcs_listeds *get() const { return &shown_; }

private:
	std::vector<Texts> values_;     /* each attribute's values */
	std::vector<tcs_listed> items_; /* each attribute */
	tcs_listeds shown_;             /* items_, as C sees them */
};

/* Pieces seen as a tcs_handles, as the echo code takes a list of parts'
 * pieces. */
class Pieces {
public:
	/* A copy would point at the original's storage. */
	Pieces(const Pieces &) = delete;
	/** Moves the view, whose storage stays where it is. */
	Pieces(Pieces &&) noexcept = default;

	/** Sees pieces as C sees them.
	 *
	 * @param pieces  The pieces, which must outlive this. */
	explicit Pieces(const std::vector<Piece> &pieces)
	{
		for (const Piece &piece : pieces)
			items_.push_back(piece.get());
		shown_ = tcs_handles{items_.data(), items_.size()};
	}

	/** Gives what this sees, as C sees it.
	 *
	 * @return  The pieces, as C sees them. */
	const tcs_handles *get() const { return &shown_; }

private:
	std::vector<void *> items_; /* each piece */
	tcs_handles shown_;         /* items_, as C sees them */
};

/** Gives a string that may be absent as C does.
 *
 * @param s  The string, or nothing.
 * @return   It, or NULL. */
inline const char *maybe(const std::optional<std::string> &s)
{
	return s ? s->c_str() : nullptr;
}

/** Gives a piece that may be absent as C does.
 *
 * @param piece  The piece, or nothing.
 * @return       It, or NULL. */
inline const echo_piece *maybe(const std::optional<Piece> &piece)
{
	return piece ? piece->get() : nullptr;
}

/** Echoes a node as its piece, as echo_node_piece.
 *
 * @param format  The language to echo in.
 * @param node    The node.
 * @return        Its piece. */
inline Piece node_piece(echo_format format, const tcs::config::Node &node)
{
	Pairs attributes(node.attributes);
	Listeds listed(node.listed);
	Texts world_out(node.world_out), moc_out(node.moc_out);
	Texts world_in(node.world_in), moc_in(node.moc_in);
	echo_node_said said;
	said.section = static_cast<int>(node.section);
	said.name = node.name.c_str();
	said.group = maybe(node.group);
	said.manufacturer = maybe(node.manufacturer);
	said.part = maybe(node.part);
	said.datasheet = maybe(node.datasheet);
	said.attributes = attributes.get();
	said.listed = listed.get();
	said.world_out = world_out.get();
	said.moc_out = moc_out.get();
	said.world_in = world_in.get();
	said.moc_in = moc_in.get();
	return Piece(echo_node_piece(format, &said));
}

/** Echoes an entry of the tcspecial section as its piece, which keeps its
 * name to put the entries in order by.
 *
 * @param format   The language to echo in.
 * @param setting  The entry.
 * @return         Its piece. */
inline Piece setting_piece(echo_format format,
                           const tcs::config::Setting &setting)
{
	Pairs mapping(setting.mapping);
	Piece out = piece(echo_setting(format, setting.key.c_str(),
	                               maybe(setting.value), mapping.get()));
	out->key = echo_copied(setting.key.c_str());
	return out;
}

/** Echoes the exports as their piece.
 *
 * @param format   The language to echo in.
 * @param exports  The exports.
 * @return         Their piece. */
inline Piece exports_piece(echo_format format,
                           const tcs::config::Exports &exports)
{
	Texts world_in(exports.world_in), world_out(exports.world_out);
	Texts moc_in(exports.moc_in), moc_out(exports.moc_out);
	return piece(echo_exports(format, world_in.get(), world_out.get(),
	                          moc_in.get(), moc_out.get()));
}

/* Each section of a file, as pieces, for echo_file. */
struct FilePieces {
	std::optional<std::string> xml_schema_namespace; /* xmlns:xsi */
	std::optional<std::string> xml_schema_location;  /* the schema */
	std::optional<std::string> description;          /* the description */
	std::vector<Piece> include;          /* each include's piece */
	std::optional<Piece> exports;        /* the exports' piece */
	std::optional<std::vector<Piece>> tcspecial; /* each entry's piece,
	                                                where it has the
	                                                section */
	std::vector<Piece> device_groups;    /* each group's piece */
	std::vector<Piece> gateways;         /* each type's piece */
	std::vector<Piece> vehicle;          /* each type's piece */
	std::vector<Piece> devices;          /* each type's piece */
	std::vector<Piece> commands;         /* each command's piece */
	std::optional<Piece> editor;         /* the editor's piece */
};

/** Echoes a whole file from its sections' pieces, as echo_file.
 *
 * @param format  The language to echo in.
 * @param file    The pieces.
 * @return        The echo. */
inline std::string file_echo(echo_format format, const FilePieces &file)
{
	static const std::vector<Piece> none;
	Pieces include(file.include);
	Pieces tcspecial(file.tcspecial ? *file.tcspecial : none);
	Pieces groups(file.device_groups), commands(file.commands);
	Pieces gateways(file.gateways), vehicle(file.vehicle);
	Pieces devices(file.devices);
	echo_file_said said;
	said.xml_schema_namespace = maybe(file.xml_schema_namespace);
	said.xml_schema_location = maybe(file.xml_schema_location);
	said.description = maybe(file.description);
	said.include = include.get();
	said.exports = maybe(file.exports);
	said.has_tcspecial = file.tcspecial.has_value();
	said.tcspecial = tcspecial.get();
	said.device_groups = groups.get();
	said.gateways = gateways.get();
	said.vehicle = vehicle.get();
	said.devices = devices.get();
	said.commands = commands.get();
	said.editor = maybe(file.editor);
	return taken(echo_file(format, &said));
}

} /* namespace echo */

#endif /* __cplusplus */

#endif /* ECHO_H */
