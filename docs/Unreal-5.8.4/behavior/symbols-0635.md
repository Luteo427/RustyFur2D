# Записи 634001–635000

[По модулям](README.md) · [Предыдущий том](symbols-0634.md) · [Следующий том](symbols-0636.md)

<a id="sym-634001"></a>

## sqlite3_randomness

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3058 · prototype

```
SQLITE_API void sqlite3_randomness(int N,void * P)
```

Комментарий исходника

```
* CAPI3REF: Pseudo-Random Number Generator
*
* SQLite contains a high-quality pseudo-random number generator (PRNG) used to
* select random [ROWID | ROWIDs] when inserting new records into a table that
* already uses the largest possible [ROWID].  The PRNG is also used for
* the built-in random() and randomblob() SQL functions.  This interface allows
* applications to access the same PRNG for other purposes.
*
* ^A call to this routine stores N bytes of randomness into buffer P.
* ^The P parameter can be a NULL pointer.
*
* ^If this routine has not been previously called or if the previous
* call had N less than one or a NULL pointer for P, then the PRNG is
* seeded using randomness obtained from the xRandomness method of
* the default [sqlite3_vfs] object.
* ^If the previous call to this routine had an N of 1 or more and a
* non-NULL P then the pseudo-randomness is generated
* internally and without recourse to the [sqlite3_vfs] xRandomness
* method.
```

<a id="sym-634002"></a>

## sqlite3_set_authorizer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3149 · prototype

```
SQLITE_API int sqlite3_set_authorizer(sqlite3 *,int (* xAuth)(void *,int,const char *,const char *,const char *,const char *),void * pUserData)
```

Комментарий исходника

```
* CAPI3REF: Compile-Time Authorization Callbacks
* METHOD: sqlite3
* KEYWORDS: {authorizer callback}
*
* ^This routine registers an authorizer callback with a particular
* [database connection], supplied in the first argument.
* ^The authorizer callback is invoked as SQL statements are being compiled
* by [sqlite3_prepare()] or its variants [sqlite3_prepare_v2()],
* [sqlite3_prepare_v3()], [sqlite3_prepare16()], [sqlite3_prepare16_v2()],
* and [sqlite3_prepare16_v3()].  ^At various
* points during the compilation process, as logic is being created
* to perform various actions, the authorizer callback is invoked to
* see if those actions are allowed.  ^The authorizer callback should
* return [SQLITE_OK] to allow the action, [SQLITE_IGNORE] to disallow the
* specific action but allow the SQL statement to continue to be
* compiled, or [SQLITE_DENY] to cause the entire SQL statement to be
* rejected with an error.  ^If the authorizer callback returns
* any value other than [SQLITE_IGNORE], [SQLITE_OK], or [SQLITE_DENY]
* then the [sqlite3_prepare_v2()] or equivalent call that triggered
* the authorizer will fail with an error message.
*
* When the callback returns [SQLITE_OK], that means the operation
* requested is ok.  ^When the callback returns [SQLITE_DENY], the
* [sqlite3_prepare_v2()] or equivalent call that triggered the
* authorizer will fail with an error message explaining that
* access is denied.
*
* ^The first parameter to the authorizer callback is a copy of the third
* parameter to the sqlite3_set_authorizer() interface. ^The second parameter
* to the callback is an integer [SQLITE_COPY | action code] that specifies
* the particular action to be authorized. ^The third through sixth parameters
* to the callback are either NULL pointers or zero-terminated strings
* that contain additional details about the action to be authorized.
* Applications must always be prepared to encounter a NULL pointer in any
* of the third through the sixth parameters of the authorization callback.
*
* ^If the action code is [SQLITE_READ]
* and the callback returns [SQLITE_IGNORE] then the
* [prepared statement] statement is constructed to substitute
* a NULL value in place of the table column that would have
* been read if [SQLITE_OK] had been returned.  The [SQLITE_IGNORE]
* return can be used to deny an untrusted user access to individual
* columns of a table.
* ^When a table is referenced by a [SELECT] but no column values are
* extracted from that table (for example in a query like
* "SELECT count(*) FROM tab") then the [SQLITE_READ] authorizer callback
* is invoked once for that table with a column name that is an empty string.
* ^If the action code is [SQLITE_DELETE] and the callback returns
* [SQLITE_IGNORE] then the [DELETE] operation proceeds but the
* [truncate optimization] is disabled and all rows are deleted individually.
*
* An authorizer is used when [sqlite3_prepare | preparing]
* SQL statements from an untrusted source, to ensure that the SQL statements
* do not try to access data they are not allowed to see, or that they do not
* try to execute malicious statements that damage the database.  For
* example, an application may allow a user to enter arbitrary
* SQL queries for evaluation by a database.  But the application does
* not want the user to be able to make arbitrary changes to the
* database.  An authorizer could then be put in place while the
* user-entered SQL is being [sqlite3_prepare | prepared] that
* disallows everything except [SELECT] statements.
*
* Applications that need to process SQL from untrusted sources
* might also consider lowering resource limits using [sqlite3_limit()]
* and limiting database size using the [max_page_count] [PRAGMA]
* in addition to using an authorizer.
*
* ^(Only a single authorizer can be in place on a database connection
* at a time.  Each call to sqlite3_set_authorizer overrides the
* previous call.)^  ^Disable the authorizer by installing a NULL callback.
* The authorizer is disabled by default.
*
* The authorizer callback must not do anything that will modify
* the database connection that invoked the authorizer callback.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^When [sqlite3_prepare_v2()] is used to prepare a statement, the
* statement might be re-prepared during [sqlite3_step()] due to a
* schema change.  Hence, the application should ensure that the
* correct authorizer callback remains in place during the [sqlite3_step()].
*
* ^Note that the authorizer callback is invoked only during
* [sqlite3_prepare()] or its variants.  Authorization is not
* performed during statement evaluation in [sqlite3_step()], unless
* as stated in the previous paragraph, sqlite3_step() invokes
* sqlite3_prepare_v2() to reprepare a statement after a schema change.
```

<a id="sym-634003"></a>

## sqlite3_trace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3257 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_trace(sqlite3 *,void (* xTrace)(void *,const char *),void *)
```

Комментарий исходника

```
* CAPI3REF: Tracing And Profiling Functions
* METHOD: sqlite3
*
* These routines are deprecated. Use the [sqlite3_trace_v2()] interface
* instead of the routines described here.
*
* These routines register callback functions that can be used for
* tracing and profiling the execution of SQL statements.
*
* ^The callback function registered by sqlite3_trace() is invoked at
* various times when an SQL statement is being run by [sqlite3_step()].
* ^The sqlite3_trace() callback is invoked with a UTF-8 rendering of the
* SQL statement text as the statement first begins executing.
* ^(Additional sqlite3_trace() callbacks might occur
* as each triggered subprogram is entered.  The callbacks for triggers
* contain a UTF-8 SQL comment that identifies the trigger.)^
*
* The [SQLITE_TRACE_SIZE_LIMIT] compile-time option can be used to limit
* the length of [bound parameter] expansion in the output of sqlite3_trace().
*
* ^The callback function registered by sqlite3_profile() is invoked
* as each SQL statement finishes.  ^The profile callback contains
* the original statement text and an estimate of wall-clock time
* of how long that statement took to run.  ^The profile callback
* time is in units of nanoseconds, however the current implementation
* is only capable of millisecond resolution so the six least significant
* digits in the time are meaningless.  Future versions of SQLite
* might provide greater resolution on the profiler callback.  Invoking
* either [sqlite3_trace()] or [sqlite3_trace_v2()] will cancel the
* profile callback.
```

<a id="sym-634004"></a>

## sqlite3_profile

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3259 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_profile(sqlite3 *,void (* xProfile)(void *,const char *,sqlite3_uint64),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634005"></a>

## sqlite3_trace_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3348 · prototype

```
SQLITE_API int sqlite3_trace_v2(sqlite3 *,unsigned uMask,int (* xCallback)(unsigned,void *,void *,void *),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: SQL Trace Hook
* METHOD: sqlite3
*
* ^The sqlite3_trace_v2(D,M,X,P) interface registers a trace callback
* function X against [database connection] D, using property mask M
* and context pointer P.  ^If the X callback is
* NULL or if the M mask is zero, then tracing is disabled.  The
* M argument should be the bitwise OR-ed combination of
* zero or more [SQLITE_TRACE] constants.
*
* ^Each call to either sqlite3_trace() or sqlite3_trace_v2() overrides
* (cancels) any prior calls to sqlite3_trace() or sqlite3_trace_v2().
*
* ^The X callback is invoked whenever any of the events identified by
* mask M occur.  ^The integer return value from the callback is currently
* ignored, though this may change in future releases.  Callback
* implementations should return zero to ensure future compatibility.
*
* ^A trace callback is invoked with four arguments: callback(T,C,P,X).
* ^The T argument is one of the [SQLITE_TRACE]
* constants to indicate why the callback was invoked.
* ^The C argument is a copy of the context pointer.
* The P and X arguments are pointers whose meanings depend on T.
*
* The sqlite3_trace_v2() interface is intended to replace the legacy
* interfaces [sqlite3_trace()] and [sqlite3_profile()], both of which
* are deprecated.
```

<a id="sym-634006"></a>

## sqlite3_progress_handler

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3387 · prototype

```
SQLITE_API void sqlite3_progress_handler(sqlite3 *,int,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Query Progress Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_progress_handler(D,N,X,P) interface causes the callback
* function X to be invoked periodically during long running calls to
* [sqlite3_exec()], [sqlite3_step()] and [sqlite3_get_table()] for
* database connection D.  An example use for this
* interface is to keep a GUI updated during a large query.
*
* ^The parameter P is passed through as the only parameter to the
* callback function X.  ^The parameter N is the approximate number of
* [virtual machine instructions] that are evaluated between successive
* invocations of the callback X.  ^If N is less than one then the progress
* handler is disabled.
*
* ^Only a single progress handler may be defined at one time per
* [database connection]; setting a new progress handler cancels the
* old one.  ^Setting parameter X to NULL disables the progress handler.
* ^The progress handler is also disabled by setting N to a value less
* than 1.
*
* ^If the progress callback returns non-zero, the operation is
* interrupted.  This feature can be used to implement a
* "Cancel" button on a GUI progress dialog box.
*
* The progress handler callback must not do anything that will modify
* the database connection that invoked the progress handler.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
```

<a id="sym-634007"></a>

## sqlite3_open

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3662 · prototype

```
SQLITE_API int sqlite3_open(const char * filename,sqlite3 ** ppDb)
```

Комментарий исходника

```
**
** [[OPEN_NOFOLLOW]] ^(<dt>[SQLITE_OPEN_NOFOLLOW]</dt>
** <dd>The database filename is not allowed to contain a symbolic link</dd>
** </dl>)^
**
** If the 3rd parameter to sqlite3_open_v2() is not one of the
** required combinations shown above optionally combined with other
** [SQLITE_OPEN_READONLY | SQLITE_OPEN_* bits]
** then the behavior is undefined.  Historic versions of SQLite
** have silently ignored surplus bits in the flags parameter to
** sqlite3_open_v2(), however that behavior might not be carried through
** into future versions of SQLite and so applications should not rely
** upon it.  Note in particular that the SQLITE_OPEN_EXCLUSIVE flag is a no-op
** for sqlite3_open_v2().  The SQLITE_OPEN_EXCLUSIVE does *not* cause
** the open to fail if the database already exists.  The SQLITE_OPEN_EXCLUSIVE
** flag is intended for use by the [sqlite3_vfs|VFS interface] only, and not
** by sqlite3_open_v2().
**
** ^The fourth parameter to sqlite3_open_v2() is the name of the
** [sqlite3_vfs] object that defines the operating system interface that
** the new database connection should use.  ^If the fourth parameter is
** a NULL pointer then the default [sqlite3_vfs] object is used.
**
** ^If the filename is ":memory:", then a private, temporary in-memory database
** is created for the connection.  ^This in-memory database will vanish when
** the database connection is closed.  Future versions of SQLite might
** make use of additional special filenames that begin with the ":" character.
** It is recommended that when a database filename actually does begin with
** a ":" character you should prefix the filename with a pathname such as
** "./" to avoid ambiguity.
**
** ^If the filename is an empty string, then a private, temporary
** on-disk database will be created.  ^This private database will be
** automatically deleted as soon as the database connection is closed.
**
** [[URI filenames in sqlite3_open()]] <h3>URI Filenames</h3>
**
** ^If [URI filename] interpretation is enabled, and the filename argument
** begins with "file:", then the filename is interpreted as a URI. ^URI
** filename interpretation is enabled if the [SQLITE_OPEN_URI] flag is
** set in the third argument to sqlite3_open_v2(), or if it has
** been enabled globally using the [SQLITE_CONFIG_URI] option with the
** [sqlite3_config()] method or by the [SQLITE_USE_URI] compile-time option.
** URI filename interpretation is turned off
** by default, but future releases of SQLite might enable URI filename
** interpretation by default.  See "[URI filenames]" for additional
** information.
**
** URI filenames are parsed according to RFC 3986. ^If the URI contains an
** authority, then it must be either an empty string or the string
** "localhost". ^If the authority is not an empty string or "localhost", an
** error is returned to the caller. ^The fragment component of a URI, if
** present, is ignored.
**
** ^SQLite uses the path component of the URI as the name of the disk file
** which contains the database. ^If the path begins with a '/' character,
** then it is interpreted as an absolute path. ^If the path does not begin
** with a '/' (meaning that the authority section is omitted from the URI)
** then the path is interpreted as a relative path.
** ^(On windows, the first component of an absolute path
** is a drive specification (e.g. "C:").)^
**
** [[core URI query parameters]]
** The query component of a URI may contain parameters that are interpreted
** either by SQLite itself, or by a [VFS | custom VFS implementation].
** SQLite and its built-in [VFSes] interpret the
** following query parameters:
**
** <ul>
**   <li> <b>vfs</b>: ^The "vfs" parameter may be used to specify the name of
**     a VFS object that provides the operating system interface that should
**     be used to access the database file on disk. ^If this option is set to
**     an empty string the default VFS object is used. ^Specifying an unknown
**     VFS is an error. ^If sqlite3_open_v2() is used and the vfs option is
**     present, then the VFS specified by the option takes precedence over
**     the value passed as the fourth parameter to sqlite3_open_v2().
**
**   <li> <b>mode</b>: ^(The mode parameter may be set to either "ro", "rw",
**     "rwc", or "memory". Attempting to set it to any other value is
**     an error)^.
**     ^If "ro" is specified, then the database is opened for read-only
**     access, just as if the [SQLITE_OPEN_READONLY] flag had been set in the
**     third argument to sqlite3_open_v2(). ^If the mode option is set to
**     "rw", then the database is opened for read-write (but not create)
**     access, as if SQLITE_OPEN_READWRITE (but not SQLITE_OPEN_CREATE) had
**     been set. ^Value "rwc" is equivalent to setting both
**     SQLITE_OPEN_READWRITE and SQLITE_OPEN_CREATE.  ^If the mode option is
**     set to "memory" then a pure [in-memory database] that never reads
**     or writes from disk is used. ^It is an error to specify a value for
**     the mode parameter that is less restrictive than that specified by
**     the flags passed in the third parameter to sqlite3_open_v2().
**
**   <li> <b>cache</b>: ^The cache parameter may be set to either "shared" or
**     "private". ^Setting it to "shared" is equivalent to setting the
**     SQLITE_OPEN_SHAREDCACHE bit in the flags argument passed to
**     sqlite3_open_v2(). ^Setting the cache parameter to "private" is
**     equivalent to setting the SQLITE_OPEN_PRIVATECACHE bit.
**     ^If sqlite3_open_v2() is used and the "cache" parameter is present in
**     a URI filename, its value overrides any behavior requested by setting
**     SQLITE_OPEN_PRIVATECACHE or SQLITE_OPEN_SHAREDCACHE flag.
**
**  <li> <b>psow</b>: ^The psow parameter indicates whether or not the
**     [powersafe overwrite] property does or does not apply to the
**     storage media on which the database file resides.
**
**  <li> <b>nolock</b>: ^The nolock parameter is a boolean query parameter
**     which if set disables file locking in rollback journal modes.  This
**     is useful for accessing a database on a filesystem that does not
**     support locking.  Caution:  Database corruption might result if two
**     or more processes write to the same database and any one of those
**     processes uses nolock=1.
**
**  <li> <b>immutable</b>: ^The immutable parameter is a boolean query
**     parameter that indicates that the database file is stored on
**     read-only media.  ^When immutable is set, SQLite assumes that the
**     database file cannot be changed, even by a process with higher
**     privilege, and so the database is opened read-only and all locking
**     and change detection is disabled.  Caution: Setting the immutable
**     property on a database file that does in fact change can result
**     in incorrect query results and/or [SQLITE_CORRUPT] errors.
**     See also: [SQLITE_IOCAP_IMMUTABLE].
**
** </ul>
**
** ^Specifying an unknown parameter in the query component of a URI is not an
** error.  Future versions of SQLite might understand additional query
** parameters.  See "[query parameters with special meaning to SQLite]" for
** additional information.
**
** [[URI filename examples]] <h3>URI filename examples</h3>
**
** <table border="1" align=center cellpadding=5>
** <tr><th> URI filenames <th> Results
** <tr><td> file:data.db <td>
**          Open the file "data.db" in the current directory.
** <tr><td> file:/home/fred/data.db<br>
**          file:///home/fred/data.db <br>
**          file://localhost/home/fred/data.db <br> <td>
**          Open the database file "/home/fred/data.db".
** <tr><td> file://darkstar/home/fred/data.db <td>
**          An error. "darkstar" is not a recognized authority.
** <tr><td style="white-space:nowrap">
**          file:///C:/Documents%20and%20Settings/fred/Desktop/data.db
**     <td> Windows only: Open the file "data.db" on fred's desktop on drive
**          C:. Note that the %20 escaping in this example is not strictly
**          necessary - space characters can be used literally
**          in URI filenames.
** <tr><td> file:data.db?mode=ro&cache=private <td>
**          Open file "data.db" in the current directory for read-only access.
**          Regardless of whether or not shared-cache mode is enabled by
**          default, use a private cache.
** <tr><td> file:/home/fred/data.db?vfs=unix-dotfile <td>
**          Open file "/home/fred/data.db". Use the special VFS "unix-dotfile"
**          that uses dot-files in place of posix advisory locking.
** <tr><td> file:data.db?mode=readonly <td>
**          An error. "readonly" is not a valid option for the "mode" parameter.
**          Use "ro" instead:  "file:data.db?mode=ro".
** </table>
**
** ^URI hexadecimal escape sequences (%HH) are supported within the path and
** query components of a URI. A hexadecimal escape sequence consists of a
** percent sign - "%" - followed by exactly two hexadecimal digits
** specifying an octet value. ^Before the path or query components of a
** URI filename are interpreted, they are encoded using UTF-8 and all
** hexadecimal escape sequences replaced by a single byte containing the
** corresponding octet. If this process generates an invalid UTF-8 encoding,
** the results are undefined.
**
** <b>Note to Windows users:</b>  The encoding used for the filename argument
** of sqlite3_open() and sqlite3_open_v2() must be UTF-8, not whatever
** codepage is currently defined.  Filenames containing international
** characters must be converted to UTF-8 prior to passing them into
** sqlite3_open() or sqlite3_open_v2().
**
** <b>Note to Windows Runtime users:</b>  The temporary directory must be set
** prior to calling sqlite3_open() or sqlite3_open_v2().  Otherwise, various
** features that require the use of temporary files may fail.
**
** See also: [sqlite3_temp_directory]
*/
```

<a id="sym-634008"></a>

## sqlite3_open16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3666 · prototype

```
SQLITE_API int sqlite3_open16(const void * filename,sqlite3 ** ppDb)
```

Реализация для этой записи пока не установлена.

<a id="sym-634009"></a>

## sqlite3_open_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3670 · prototype

```
SQLITE_API int sqlite3_open_v2(const char * filename,sqlite3 ** ppDb,int flags,const char * zVfs)
```

Реализация для этой записи пока не установлена.

<a id="sym-634010"></a>

## sqlite3_uri_parameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3743 · prototype

```
SQLITE_API const char * sqlite3_uri_parameter(sqlite3_filename z,const char * zParam)
```

Комментарий исходника

```
* CAPI3REF: Obtain Values For URI Parameters
*
* These are utility routines, useful to [VFS|custom VFS implementations],
* that check if a database file was a URI that contained a specific query
* parameter, and if so obtains the value of that query parameter.
*
* The first parameter to these interfaces (hereafter referred to
* as F) must be one of:
* <ul>
* <li> A database filename pointer created by the SQLite core and
* passed into the xOpen() method of a VFS implemention, or
* <li> A filename obtained from [sqlite3_db_filename()], or
* <li> A new filename constructed using [sqlite3_create_filename()].
* </ul>
* If the F parameter is not one of the above, then the behavior is
* undefined and probably undesirable.  Older versions of SQLite were
* more tolerant of invalid F parameters than newer versions.
*
* If F is a suitable filename (as described in the previous paragraph)
* and if P is the name of the query parameter, then
* sqlite3_uri_parameter(F,P) returns the value of the P
* parameter if it exists or a NULL pointer if P does not appear as a
* query parameter on F.  If P is a query parameter of F and it
* has no explicit value, then sqlite3_uri_parameter(F,P) returns
* a pointer to an empty string.
*
* The sqlite3_uri_boolean(F,P,B) routine assumes that P is a boolean
* parameter and returns true (1) or false (0) according to the value
* of P.  The sqlite3_uri_boolean(F,P,B) routine returns true (1) if the
* value of query parameter P is one of "yes", "true", or "on" in any
* case or if the value begins with a non-zero number.  The
* sqlite3_uri_boolean(F,P,B) routines returns false (0) if the value of
* query parameter P is one of "no", "false", or "off" in any case or
* if the value begins with a numeric zero.  If P is not a query
* parameter on F or if the value of P does not match any of the
* above, then sqlite3_uri_boolean(F,P,B) returns (B!=0).
*
* The sqlite3_uri_int64(F,P,D) routine converts the value of P into a
* 64-bit signed integer and returns that integer, or D if P does not
* exist.  If the value of P is something other than an integer, then
* zero is returned.
*
* The sqlite3_uri_key(F,N) returns a pointer to the name (not
* the value) of the N-th query parameter for filename F, or a NULL
* pointer if N is less than zero or greater than the number of query
* parameters minus 1.  The N value is zero-based so N should be 0 to obtain
* the name of the first query parameter, 1 for the second parameter, and
* so forth.
*
* If F is a NULL pointer, then sqlite3_uri_parameter(F,P) returns NULL and
* sqlite3_uri_boolean(F,P,B) returns B.  If F is not a NULL pointer and
* is not a database file pathname pointer that the SQLite core passed
* into the xOpen VFS method, then the behavior of this routine is undefined
* and probably undesirable.
*
* Beginning with SQLite [version 3.31.0] ([dateof:3.31.0]) the input F
* parameter can also be the name of a rollback journal file or WAL file
* in addition to the main database file.  Prior to version 3.31.0, these
* routines would only work if F was the name of the main database file.
* When the F parameter is the name of the rollback journal or WAL file,
* it has access to all the same query parameters as were found on the
* main database file.
*
* See the [URI filename] documentation for additional information.
```

<a id="sym-634011"></a>

## sqlite3_uri_boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3744 · prototype

```
SQLITE_API int sqlite3_uri_boolean(sqlite3_filename z,const char * zParam,int bDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-634012"></a>

## sqlite3_uri_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3745 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_uri_int64(sqlite3_filename,const char *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634013"></a>

## sqlite3_uri_key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3746 · prototype

```
SQLITE_API const char * sqlite3_uri_key(sqlite3_filename z,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634014"></a>

## sqlite3_filename_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3775 · prototype

```
SQLITE_API const char * sqlite3_filename_database(sqlite3_filename)
```

Комментарий исходника

```
* CAPI3REF:  Translate filenames
*
* These routines are available to [VFS|custom VFS implementations] for
* translating filenames between the main database file, the journal file,
* and the WAL file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, then sqlite3_filename_database(F)
* returns the name of the corresponding database file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, or if F is a database filename
* obtained from [sqlite3_db_filename()], then sqlite3_filename_journal(F)
* returns the name of the corresponding rollback journal file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* that was passed by the SQLite core into the VFS, or if F is a database
* filename obtained from [sqlite3_db_filename()], then
* sqlite3_filename_wal(F) returns the name of the corresponding
* WAL file.
*
* In all of the above, if F is not the name of a database, journal or WAL
* filename passed into the VFS from the SQLite core and F is not the
* return value from [sqlite3_db_filename()], then the result is
* undefined and is likely a memory access violation.
```

<a id="sym-634015"></a>

## sqlite3_filename_journal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3776 · prototype

```
SQLITE_API const char * sqlite3_filename_journal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-634016"></a>

## sqlite3_filename_wal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3777 · prototype

```
SQLITE_API const char * sqlite3_filename_wal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-634017"></a>

## sqlite3_database_file_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3796 · prototype

```
SQLITE_API sqlite3_file * sqlite3_database_file_object(const char *)
```

Комментарий исходника

```
* CAPI3REF:  Database File Corresponding To A Journal
*
* ^If X is the name of a rollback or WAL-mode journal file that is
* passed into the xOpen method of [sqlite3_vfs], then
* sqlite3_database_file_object(X) returns a pointer to the [sqlite3_file]
* object that represents the main database file.
*
* This routine is intended for use in custom [VFS] implementations
* only.  It is not a general-purpose interface.
* The argument sqlite3_file_object(X) must be a filename pointer that
* has been passed into [sqlite3_vfs].xOpen method where the
* flags parameter to xOpen contains one of the bits
* [SQLITE_OPEN_MAIN_JOURNAL] or [SQLITE_OPEN_WAL].  Any other use
* of this routine results in undefined and probably undesirable
* behavior.
```

<a id="sym-634018"></a>

## sqlite3_create_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3843 · prototype

```
SQLITE_API sqlite3_filename sqlite3_create_filename(const char * zDatabase,const char * zJournal,const char * zWal,int nParam,const char ** azParam)
```

Комментарий исходника

```
* CAPI3REF: Create and Destroy VFS Filenames
*
* These interfces are provided for use by [VFS shim] implementations and
* are not useful outside of that context.
*
* The sqlite3_create_filename(D,J,W,N,P) allocates memory to hold a version of
* database filename D with corresponding journal file J and WAL file W and
* with N URI parameters key/values pairs in the array P.  The result from
* sqlite3_create_filename(D,J,W,N,P) is a pointer to a database filename that
* is safe to pass to routines like:
* <ul>
* <li> [sqlite3_uri_parameter()],
* <li> [sqlite3_uri_boolean()],
* <li> [sqlite3_uri_int64()],
* <li> [sqlite3_uri_key()],
* <li> [sqlite3_filename_database()],
* <li> [sqlite3_filename_journal()], or
* <li> [sqlite3_filename_wal()].
* </ul>
* If a memory allocation error occurs, sqlite3_create_filename() might
* return a NULL pointer.  The memory obtained from sqlite3_create_filename(X)
* must be released by a corresponding call to sqlite3_free_filename(Y).
*
* The P parameter in sqlite3_create_filename(D,J,W,N,P) should be an array
* of 2*N pointers to strings.  Each pair of pointers in this array corresponds
* to a key and value for a query parameter.  The P parameter may be a NULL
* pointer if N is zero.  None of the 2*N pointers in the P array may be
* NULL pointers and key pointers should not be empty strings.
* None of the D, J, or W parameters to sqlite3_create_filename(D,J,W,N,P) may
* be NULL pointers, though they can be empty strings.
*
* The sqlite3_free_filename(Y) routine releases a memory allocation
* previously obtained from sqlite3_create_filename().  Invoking
* sqlite3_free_filename(Y) where Y is a NULL pointer is a harmless no-op.
*
* If the Y parameter to sqlite3_free_filename(Y) is anything other
* than a NULL pointer or a pointer previously acquired from
* sqlite3_create_filename(), then bad things such as heap
* corruption or segfaults may occur. The value Y should not be
* used again after sqlite3_free_filename(Y) has been called.  This means
* that if the [sqlite3_vfs.xOpen()] method of a VFS has been called using Y,
* then the corresponding [sqlite3_module.xClose() method should also be
* invoked prior to calling sqlite3_free_filename(Y).
```

<a id="sym-634019"></a>

## sqlite3_free_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3850 · prototype

```
SQLITE_API void sqlite3_free_filename(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-634020"></a>

## sqlite3_errcode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3912 · prototype

```
SQLITE_API int sqlite3_errcode(sqlite3 * db)
```

Комментарий исходника

```
* CAPI3REF: Error Codes And Messages
* METHOD: sqlite3
*
* ^If the most recent sqlite3_* API call associated with
* [database connection] D failed, then the sqlite3_errcode(D) interface
* returns the numeric [result code] or [extended result code] for that
* API call.
* ^The sqlite3_extended_errcode()
* interface is the same except that it always returns the
* [extended result code] even when extended result codes are
* disabled.
*
* The values returned by sqlite3_errcode() and/or
* sqlite3_extended_errcode() might change with each API call.
* Except, there are some interfaces that are guaranteed to never
* change the value of the error code.  The error-code preserving
* interfaces include the following:
*
* <ul>
* <li> sqlite3_errcode()
* <li> sqlite3_extended_errcode()
* <li> sqlite3_errmsg()
* <li> sqlite3_errmsg16()
* <li> sqlite3_error_offset()
* </ul>
*
* ^The sqlite3_errmsg() and sqlite3_errmsg16() return English-language
* text that describes the error, as either UTF-8 or UTF-16 respectively.
* ^(Memory to hold the error message string is managed internally.
* The application does not need to worry about freeing the result.
* However, the error string might be overwritten or deallocated by
* subsequent calls to other SQLite interface functions.)^
*
* ^The sqlite3_errstr() interface returns the English-language text
* that describes the [result code], as UTF-8.
* ^(Memory to hold the error message string is managed internally
* and must not be freed by the application)^.
*
* ^If the most recent error references a specific token in the input
* SQL, the sqlite3_error_offset() interface returns the byte offset
* of the start of that token.  ^The byte offset returned by
* sqlite3_error_offset() assumes that the input SQL is UTF8.
* ^If the most recent error does not reference a specific token in the input
* SQL, then the sqlite3_error_offset() function returns -1.
*
* When the serialized [threading mode] is in use, it might be the
* case that a second error occurs on a separate thread in between
* the time of the first error and the call to these interfaces.
* When that happens, the second error will be reported since these
* interfaces always report the most recent result.  To avoid
* this, each thread can obtain exclusive use of the [database connection] D
* by invoking [sqlite3_mutex_enter]([sqlite3_db_mutex](D)) before beginning
* to use D and invoking [sqlite3_mutex_leave]([sqlite3_db_mutex](D)) after
* all calls to the interfaces listed here are completed.
*
* If an interface fails with SQLITE_MISUSE, that means the interface
* was invoked incorrectly by the application.  In that case, the
* error code and message may or may not be set.
```

<a id="sym-634021"></a>

## sqlite3_extended_errcode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3913 · prototype

```
SQLITE_API int sqlite3_extended_errcode(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-634022"></a>

## sqlite3_errmsg

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3914 · prototype

```
SQLITE_API const char * sqlite3_errmsg(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634023"></a>

## sqlite3_errmsg16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3915 · prototype

```
SQLITE_API const void * sqlite3_errmsg16(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634024"></a>

## sqlite3_errstr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3916 · prototype

```
SQLITE_API const char * sqlite3_errstr(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634025"></a>

## sqlite3_error_offset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3917 · prototype

```
SQLITE_API int sqlite3_error_offset(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-634026"></a>

## sqlite3_limit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3985 · prototype

```
SQLITE_API int sqlite3_limit(sqlite3 *,int id,int newVal)
```

Комментарий исходника

```
* CAPI3REF: Run-time Limits
* METHOD: sqlite3
*
* ^(This interface allows the size of various constructs to be limited
* on a connection by connection basis.  The first parameter is the
* [database connection] whose limit is to be set or queried.  The
* second parameter is one of the [limit categories] that define a
* class of constructs to be size limited.  The third parameter is the
* new limit for that construct.)^
*
* ^If the new limit is a negative number, the limit is unchanged.
* ^(For each limit category SQLITE_LIMIT_<i>NAME</i> there is a
* [limits | hard upper bound]
* set at compile-time by a C preprocessor macro called
* [limits | SQLITE_MAX_<i>NAME</i>].
* (The "_LIMIT_" in the name is changed to "_MAX_".))^
* ^Attempts to increase a limit above its hard upper bound are
* silently truncated to the hard upper bound.
*
* ^Regardless of whether or not the limit was changed, the
* [sqlite3_limit()] interface returns the prior value of the limit.
* ^Hence, to find the current value of a limit without changing it,
* simply invoke this interface with the third parameter set to -1.
*
* Run-time limits are intended for use in applications that manage
* both their own internal database and also databases that are controlled
* by untrusted external sources.  An example application might be a
* web browser that has its own databases for storing history and
* separate databases controlled by JavaScript applications downloaded
* off the Internet.  The internal databases can be given the
* large, default limits.  Databases managed by external sources can
* be given much smaller limits designed to prevent a denial of service
* attack.  Developers might also want to use the [sqlite3_set_authorizer()]
* interface to further control untrusted SQL.  The size of the database
* created by an untrusted script can be contained using the
* [max_page_count] [PRAGMA].
*
* New run-time limit categories may be added in future releases.
```

<a id="sym-634027"></a>

## sqlite3_prepare

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4195 · prototype

```
SQLITE_API int sqlite3_prepare(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Комментарий исходника

```
* CAPI3REF: Compiling An SQL Statement
* KEYWORDS: {SQL statement compiler}
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_stmt
*
* To execute an SQL statement, it must first be compiled into a byte-code
* program using one of these routines.  Or, in other words, these routines
* are constructors for the [prepared statement] object.
*
* The preferred routine to use is [sqlite3_prepare_v2()].  The
* [sqlite3_prepare()] interface is legacy and should be avoided.
* [sqlite3_prepare_v3()] has an extra "prepFlags" option that is used
* for special purposes.
*
* The use of the UTF-8 interfaces is preferred, as SQLite currently
* does all parsing using UTF-8.  The UTF-16 interfaces are provided
* as a convenience.  The UTF-16 interfaces work by converting the
* input text into UTF-8, then invoking the corresponding UTF-8 interface.
*
* The first argument, "db", is a [database connection] obtained from a
* prior successful call to [sqlite3_open()], [sqlite3_open_v2()] or
* [sqlite3_open16()].  The database connection must not have been closed.
*
* The second argument, "zSql", is the statement to be compiled, encoded
* as either UTF-8 or UTF-16.  The sqlite3_prepare(), sqlite3_prepare_v2(),
* and sqlite3_prepare_v3()
* interfaces use UTF-8, and sqlite3_prepare16(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() use UTF-16.
*
* ^If the nByte argument is negative, then zSql is read up to the
* first zero terminator. ^If nByte is positive, then it is the
* number of bytes read from zSql.  ^If nByte is zero, then no prepared
* statement is generated.
* If the caller knows that the supplied string is nul-terminated, then
* there is a small performance advantage to passing an nByte parameter that
* is the number of bytes in the input string <i>including</i>
* the nul-terminator.
*
* ^If pzTail is not NULL then *pzTail is made to point to the first byte
* past the end of the first SQL statement in zSql.  These routines only
* compile the first statement in zSql, so *pzTail is left pointing to
* what remains uncompiled.
*
* ^*ppStmt is left pointing to a compiled [prepared statement] that can be
* executed using [sqlite3_step()].  ^If there is an error, *ppStmt is set
* to NULL.  ^If the input text contains no SQL (if the input is an empty
* string or a comment) then *ppStmt is set to NULL.
* The calling procedure is responsible for deleting the compiled
* SQL statement using [sqlite3_finalize()] after it has finished with it.
* ppStmt may not be NULL.
*
* ^On success, the sqlite3_prepare() family of routines return [SQLITE_OK];
* otherwise an [error code] is returned.
*
* The sqlite3_prepare_v2(), sqlite3_prepare_v3(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() interfaces are recommended for all new programs.
* The older interfaces (sqlite3_prepare() and sqlite3_prepare16())
* are retained for backwards compatibility, but their use is discouraged.
* ^In the "vX" interfaces, the prepared statement
* that is returned (the [sqlite3_stmt] object) contains a copy of the
* original SQL text. This causes the [sqlite3_step()] interface to
* behave differently in three ways:
*
* <ol>
* <li>
* ^If the database schema changes, instead of returning [SQLITE_SCHEMA] as it
* always used to do, [sqlite3_step()] will automatically recompile the SQL
* statement and try to run it again. As many as [SQLITE_MAX_SCHEMA_RETRY]
* retries will occur before sqlite3_step() gives up and returns an error.
* </li>
*
* <li>
* ^When an error occurs, [sqlite3_step()] will return one of the detailed
* [error codes] or [extended error codes].  ^The legacy behavior was that
* [sqlite3_step()] would only return a generic [SQLITE_ERROR] result code
* and the application would have to make a second call to [sqlite3_reset()]
* in order to find the underlying cause of the problem. With the "v2" prepare
* interfaces, the underlying reason for the error is returned immediately.
* </li>
*
* <li>
* ^If the specific value bound to a [parameter | host parameter] in the
* WHERE clause might influence the choice of query plan for a statement,
* then the statement will be automatically recompiled, as if there had been
* a schema change, on the first [sqlite3_step()] call following any change
* to the [sqlite3_bind_text | bindings] of that [parameter].
* ^The specific value of a WHERE-clause [parameter] might influence the
* choice of query plan if the parameter is the left-hand side of a [LIKE]
* or [GLOB] operator or if the parameter is compared to an indexed column
* and the [SQLITE_ENABLE_STAT4] compile-time option is enabled.
* </li>
* </ol>
*
* <p>^sqlite3_prepare_v3() differs from sqlite3_prepare_v2() only in having
* the extra prepFlags parameter, which is a bit array consisting of zero or
* more of the [SQLITE_PREPARE_PERSISTENT|SQLITE_PREPARE_*] flags.  ^The
* sqlite3_prepare_v2() interface works exactly the same as
* sqlite3_prepare_v3() with a zero prepFlags parameter.
```

<a id="sym-634028"></a>

## sqlite3_prepare_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4202 · prototype

```
SQLITE_API int sqlite3_prepare_v2(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634029"></a>

## sqlite3_prepare_v3

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4209 · prototype

```
SQLITE_API int sqlite3_prepare_v3(sqlite3 * db,const char * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634030"></a>

## sqlite3_prepare16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4217 · prototype

```
SQLITE_API int sqlite3_prepare16(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634031"></a>

## sqlite3_prepare16_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4224 · prototype

```
SQLITE_API int sqlite3_prepare16_v2(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634032"></a>

## sqlite3_prepare16_v3

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4231 · prototype

```
SQLITE_API int sqlite3_prepare16_v3(sqlite3 * db,const void * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634033"></a>

## sqlite3_sql

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4281 · prototype

```
SQLITE_API const char * sqlite3_sql(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Retrieving Statement SQL
* METHOD: sqlite3_stmt
*
* ^The sqlite3_sql(P) interface returns a pointer to a copy of the UTF-8
* SQL text used to create [prepared statement] P if P was
* created by [sqlite3_prepare_v2()], [sqlite3_prepare_v3()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
* ^The sqlite3_expanded_sql(P) interface returns a pointer to a UTF-8
* string containing the SQL text of prepared statement P with
* [bound parameters] expanded.
* ^The sqlite3_normalized_sql(P) interface returns a pointer to a UTF-8
* string containing the normalized SQL text of prepared statement P.  The
* semantics used to normalize a SQL statement are unspecified and subject
* to change.  At a minimum, literal values will be replaced with suitable
* placeholders.
*
* ^(For example, if a prepared statement is created using the SQL
* text "SELECT $abc,:xyz" and if parameter $abc is bound to integer 2345
* and parameter :xyz is unbound, then sqlite3_sql() will return
* the original string, "SELECT $abc,:xyz" but sqlite3_expanded_sql()
* will return "SELECT 2345,NULL".)^
*
* ^The sqlite3_expanded_sql() interface returns NULL if insufficient memory
* is available to hold the result, or if the result would exceed the
* the maximum string length determined by the [SQLITE_LIMIT_LENGTH].
*
* ^The [SQLITE_TRACE_SIZE_LIMIT] compile-time option limits the size of
* bound parameter expansions.  ^The [SQLITE_OMIT_TRACE] compile-time
* option causes sqlite3_expanded_sql() to always return NULL.
*
* ^The strings returned by sqlite3_sql(P) and sqlite3_normalized_sql(P)
* are managed by SQLite and are automatically freed when the prepared
* statement is finalized.
* ^The string returned by sqlite3_expanded_sql(P), on the other hand,
* is obtained from [sqlite3_malloc()] and must be freed by the application
* by passing it to [sqlite3_free()].
*
* ^The sqlite3_normalized_sql() interface is only available if
* the [SQLITE_ENABLE_NORMALIZE] compile-time option is defined.
```

<a id="sym-634034"></a>

## sqlite3_expanded_sql

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4282 · prototype

```
SQLITE_API char * sqlite3_expanded_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-634035"></a>

## sqlite3_normalized_sql

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4284 · prototype

```
SQLITE_API const char * sqlite3_normalized_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-634036"></a>

## sqlite3_stmt_readonly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4334 · prototype

```
SQLITE_API int sqlite3_stmt_readonly(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Writes The Database
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_readonly(X) interface returns true (non-zero) if
* and only if the [prepared statement] X makes no direct changes to
* the content of the database file.
*
* Note that [application-defined SQL functions] or
* [virtual tables] might change the database indirectly as a side effect.
* ^(For example, if an application defines a function "eval()" that
* calls [sqlite3_exec()], then the following SQL statement would
* change the database file through side-effects:
*
* <blockquote><pre>
*    SELECT eval('DELETE FROM t1') FROM t2;
* </pre></blockquote>
*
* But because the [SELECT] statement does not change the database file
* directly, sqlite3_stmt_readonly() would still return true.)^
*
* ^Transaction control statements such as [BEGIN], [COMMIT], [ROLLBACK],
* [SAVEPOINT], and [RELEASE] cause sqlite3_stmt_readonly() to return true,
* since the statements themselves do not actually modify the database but
* rather they control the timing of when other statements modify the
* database.  ^The [ATTACH] and [DETACH] statements also cause
* sqlite3_stmt_readonly() to return true since, while those statements
* change the configuration of a database connection, they do not make
* changes to the content of the database files on disk.
* ^The sqlite3_stmt_readonly() interface returns true for [BEGIN] since
* [BEGIN] merely sets internal flags, but the [BEGIN|BEGIN IMMEDIATE] and
* [BEGIN|BEGIN EXCLUSIVE] commands do touch the database and so
* sqlite3_stmt_readonly() returns false for those commands.
*
* ^This routine returns false if there is any possibility that the
* statement might change the database file.  ^A false return does
* not guarantee that the statement will change the database file.
* ^For example, an UPDATE statement might have a WHERE clause that
* makes it a no-op, but the sqlite3_stmt_readonly() result would still
* be false.  ^Similarly, a CREATE TABLE IF NOT EXISTS statement is a
* read-only no-op if the table already exists, but
* sqlite3_stmt_readonly() still returns false for such a statement.
*
* ^If prepared statement X is an [EXPLAIN] or [EXPLAIN QUERY PLAN]
* statement, then sqlite3_stmt_readonly(X) returns the same value as
* if the EXPLAIN or EXPLAIN QUERY PLAN prefix were omitted.
```

<a id="sym-634037"></a>

## sqlite3_stmt_isexplain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4346 · prototype

```
SQLITE_API int sqlite3_stmt_isexplain(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Query The EXPLAIN Setting For A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_isexplain(S) interface returns 1 if the
* prepared statement S is an EXPLAIN statement, or 2 if the
* statement S is an EXPLAIN QUERY PLAN.
* ^The sqlite3_stmt_isexplain(S) interface returns 0 if S is
* an ordinary statement or a NULL pointer.
```

<a id="sym-634038"></a>

## sqlite3_stmt_busy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4367 · prototype

```
SQLITE_API int sqlite3_stmt_busy(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Determine If A Prepared Statement Has Been Reset
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_busy(S) interface returns true (non-zero) if the
* [prepared statement] S has been stepped at least once using
* [sqlite3_step(S)] but has neither run to completion (returned
* [SQLITE_DONE] from [sqlite3_step(S)]) nor
* been reset using [sqlite3_reset(S)].  ^The sqlite3_stmt_busy(S)
* interface returns false if S is a NULL pointer.  If S is not a
* NULL pointer and is not a pointer to a valid [prepared statement]
* object, then the behavior is undefined and probably undesirable.
*
* This interface can be used in combination [sqlite3_next_stmt()]
* to locate all prepared statements associated with a database
* connection that are in need of being reset.  This can be used,
* for example, in diagnostic routines to search for prepared
* statements that are holding a transaction open.
```

<a id="sym-634039"></a>

## sqlite3_bind_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4567 · prototype

```
SQLITE_API int sqlite3_bind_blob(sqlite3_stmt *,int,const void *,int n,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Binding Values To Prepared Statements
* KEYWORDS: {host parameter} {host parameters} {host parameter name}
* KEYWORDS: {SQL parameter} {SQL parameters} {parameter binding}
* METHOD: sqlite3_stmt
*
* ^(In the SQL statement text input to [sqlite3_prepare_v2()] and its variants,
* literals may be replaced by a [parameter] that matches one of following
* templates:
*
* <ul>
* <li>  ?
* <li>  ?NNN
* <li>  :VVV
* <li>  @VVV
* <li>  $VVV
* </ul>
*
* In the templates above, NNN represents an integer literal,
* and VVV represents an alphanumeric identifier.)^  ^The values of these
* parameters (also called "host parameter names" or "SQL parameters")
* can be set using the sqlite3_bind_*() routines defined here.
*
* ^The first argument to the sqlite3_bind_*() routines is always
* a pointer to the [sqlite3_stmt] object returned from
* [sqlite3_prepare_v2()] or its variants.
*
* ^The second argument is the index of the SQL parameter to be set.
* ^The leftmost SQL parameter has an index of 1.  ^When the same named
* SQL parameter is used more than once, second and subsequent
* occurrences have the same index as the first occurrence.
* ^The index for named parameters can be looked up using the
* [sqlite3_bind_parameter_index()] API if desired.  ^The index
* for "?NNN" parameters is the value of NNN.
* ^The NNN value must be between 1 and the [sqlite3_limit()]
* parameter [SQLITE_LIMIT_VARIABLE_NUMBER] (default value: 32766).
*
* ^The third argument is the value to bind to the parameter.
* ^If the third parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* or sqlite3_bind_blob() is a NULL pointer then the fourth parameter
* is ignored and the end result is the same as sqlite3_bind_null().
* ^If the third parameter to sqlite3_bind_text() is not NULL, then
* it should be a pointer to well-formed UTF8 text.
* ^If the third parameter to sqlite3_bind_text16() is not NULL, then
* it should be a pointer to well-formed UTF16 text.
* ^If the third parameter to sqlite3_bind_text64() is not NULL, then
* it should be a pointer to a well-formed unicode string that is
* either UTF8 if the sixth parameter is SQLITE_UTF8, or UTF16
* otherwise.
*
* [[byte-order determination rules]] ^The byte-order of
* UTF16 input text is determined by the byte-order mark (BOM, U+FEFF)
* found in first character, which is removed, or in the absence of a BOM
* the byte order is the native byte order of the host
* machine for sqlite3_bind_text16() or the byte order specified in
* the 6th parameter for sqlite3_bind_text64().)^
* ^If UTF16 input text contains invalid unicode
* characters, then SQLite might change those invalid characters
* into the unicode replacement character: U+FFFD.
*
* ^(In those routines that have a fourth argument, its value is the
* number of bytes in the parameter.  To be clear: the value is the
* number of <u>bytes</u> in the value, not the number of characters.)^
* ^If the fourth parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* is negative, then the length of the string is
* the number of bytes up to the first zero terminator.
* If the fourth parameter to sqlite3_bind_blob() is negative, then
* the behavior is undefined.
* If a non-negative fourth parameter is provided to sqlite3_bind_text()
* or sqlite3_bind_text16() or sqlite3_bind_text64() then
* that parameter must be the byte offset
* where the NUL terminator would occur assuming the string were NUL
* terminated.  If any NUL characters occurs at byte offsets less than
* the value of the fourth parameter then the resulting string value will
* contain embedded NULs.  The result of expressions involving strings
* with embedded NULs is undefined.
*
* ^The fifth argument to the BLOB and string binding interfaces controls
* or indicates the lifetime of the object referenced by the third parameter.
* These three options exist:
* ^ (1) A destructor to dispose of the BLOB or string after SQLite has finished
* with it may be passed. ^It is called to dispose of the BLOB or string even
* if the call to the bind API fails, except the destructor is not called if
* the third parameter is a NULL pointer or the fourth parameter is negative.
* ^ (2) The special constant, [SQLITE_STATIC], may be passsed to indicate that
* the application remains responsible for disposing of the object. ^In this
* case, the object and the provided pointer to it must remain valid until
* either the prepared statement is finalized or the same SQL parameter is
* bound to something else, whichever occurs sooner.
* ^ (3) The constant, [SQLITE_TRANSIENT], may be passed to indicate that the
* object is to be copied prior to the return from sqlite3_bind_*(). ^The
* object and pointer to it must remain valid until then. ^SQLite will then
* manage the lifetime of its private copy.
*
* ^The sixth argument to sqlite3_bind_text64() must be one of
* [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE]
* to specify the encoding of the text in the third parameter.  If
* the sixth argument to sqlite3_bind_text64() is not one of the
* allowed values shown above, or if the text encoding is different
* from the encoding specified by the sixth parameter, then the behavior
* is undefined.
*
* ^The sqlite3_bind_zeroblob() routine binds a BLOB of length N that
* is filled with zeroes.  ^A zeroblob uses a fixed amount of memory
* (just an integer to hold its size) while it is being processed.
* Zeroblobs are intended to serve as placeholders for BLOBs whose
* content is later written using
* [sqlite3_blob_open | incremental BLOB I/O] routines.
* ^A negative value for the zeroblob results in a zero-length BLOB.
*
* ^The sqlite3_bind_pointer(S,I,P,T,D) routine causes the I-th parameter in
* [prepared statement] S to have an SQL value of NULL, but to also be
* associated with the pointer P of type T.  ^D is either a NULL pointer or
* a pointer to a destructor function for P. ^SQLite will invoke the
* destructor D with a single argument of P when it is finished using
* P.  The T parameter should be a static string, preferably a string
* literal. The sqlite3_bind_pointer() routine is part of the
* [pointer passing interface] added for SQLite 3.20.0.
*
* ^If any of the sqlite3_bind_*() routines are called with a NULL pointer
* for the [prepared statement] or with a prepared statement for which
* [sqlite3_step()] has been called more recently than [sqlite3_reset()],
* then the call will return [SQLITE_MISUSE].  If any sqlite3_bind_()
* routine is passed a [prepared statement] that has been finalized, the
* result is undefined and probably harmful.
*
* ^Bindings are not cleared by the [sqlite3_reset()] routine.
* ^Unbound parameters are interpreted as NULL.
*
* ^The sqlite3_bind_* routines return [SQLITE_OK] on success or an
* [error code] if anything goes wrong.
* ^[SQLITE_TOOBIG] might be returned if the size of a string or BLOB
* exceeds limits imposed by [sqlite3_limit]([SQLITE_LIMIT_LENGTH]) or
* [SQLITE_MAX_LENGTH].
* ^[SQLITE_RANGE] is returned if the parameter
* index is out of range.  ^[SQLITE_NOMEM] is returned if malloc() fails.
*
* See also: [sqlite3_bind_parameter_count()],
* [sqlite3_bind_parameter_name()], and [sqlite3_bind_parameter_index()].
```

<a id="sym-634040"></a>

## sqlite3_bind_blob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4568 · prototype

```
SQLITE_API int sqlite3_bind_blob64(sqlite3_stmt *,int,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634041"></a>

## sqlite3_bind_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4570 · prototype

```
SQLITE_API int sqlite3_bind_double(sqlite3_stmt *,int,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-634042"></a>

## sqlite3_bind_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4571 · prototype

```
SQLITE_API int sqlite3_bind_int(sqlite3_stmt *,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634043"></a>

## sqlite3_bind_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4572 · prototype

```
SQLITE_API int sqlite3_bind_int64(sqlite3_stmt *,int,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634044"></a>

## sqlite3_bind_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4573 · prototype

```
SQLITE_API int sqlite3_bind_null(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634045"></a>

## sqlite3_bind_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4574 · prototype

```
SQLITE_API int sqlite3_bind_text(sqlite3_stmt *,int,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634046"></a>

## sqlite3_bind_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4575 · prototype

```
SQLITE_API int sqlite3_bind_text16(sqlite3_stmt *,int,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634047"></a>

## sqlite3_bind_text64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4576 · prototype

```
SQLITE_API int sqlite3_bind_text64(sqlite3_stmt *,int,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-634048"></a>

## sqlite3_bind_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4578 · prototype

```
SQLITE_API int sqlite3_bind_value(sqlite3_stmt *,int,const sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634049"></a>

## sqlite3_bind_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4579 · prototype

```
SQLITE_API int sqlite3_bind_pointer(sqlite3_stmt *,int,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634050"></a>

## sqlite3_bind_zeroblob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4580 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob(sqlite3_stmt *,int,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-634051"></a>

## sqlite3_bind_zeroblob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4581 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob64(sqlite3_stmt *,int,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634052"></a>

## sqlite3_bind_parameter_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4602 · prototype

```
SQLITE_API int sqlite3_bind_parameter_count(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Number Of SQL Parameters
* METHOD: sqlite3_stmt
*
* ^This routine can be used to find the number of [SQL parameters]
* in a [prepared statement].  SQL parameters are tokens of the
* form "?", "?NNN", ":AAA", "$AAA", or "@AAA" that serve as
* placeholders for values that are [sqlite3_bind_blob | bound]
* to the parameters at a later time.
*
* ^(This routine actually returns the index of the largest (rightmost)
* parameter. For all forms except ?NNN, this will correspond to the
* number of unique parameters.  If parameters of the ?NNN form are used,
* there may be gaps in the list.)^
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_name()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-634053"></a>

## sqlite3_bind_parameter_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4630 · prototype

```
SQLITE_API const char * sqlite3_bind_parameter_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Name Of A Host Parameter
* METHOD: sqlite3_stmt
*
* ^The sqlite3_bind_parameter_name(P,N) interface returns
* the name of the N-th [SQL parameter] in the [prepared statement] P.
* ^(SQL parameters of the form "?NNN" or ":AAA" or "@AAA" or "$AAA"
* have a name which is the string "?NNN" or ":AAA" or "@AAA" or "$AAA"
* respectively.
* In other words, the initial ":" or "$" or "@" or "?"
* is included as part of the name.)^
* ^Parameters of the form "?" without a following integer have no name
* and are referred to as "nameless" or "anonymous parameters".
*
* ^The first host parameter has an index of 1, not 0.
*
* ^If the value N is out of range or if the N-th parameter is
* nameless, then NULL is returned.  ^The returned string is
* always in UTF-8 encoding even if the named parameter was
* originally specified as UTF-16 in [sqlite3_prepare16()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-634054"></a>

## sqlite3_bind_parameter_index

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4648 · prototype

```
SQLITE_API int sqlite3_bind_parameter_index(sqlite3_stmt *,const char * zName)
```

Комментарий исходника

```
* CAPI3REF: Index Of A Parameter With A Given Name
* METHOD: sqlite3_stmt
*
* ^Return the index of an SQL parameter given its name.  ^The
* index value returned is suitable for use as the second
* parameter to [sqlite3_bind_blob|sqlite3_bind()].  ^A zero
* is returned if no matching parameter is found.  ^The parameter
* name must be given in UTF-8 even if the original statement
* was prepared from UTF-16 text using [sqlite3_prepare16_v2()] or
* [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_name()].
```

<a id="sym-634055"></a>

## sqlite3_clear_bindings

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4658 · prototype

```
SQLITE_API int sqlite3_clear_bindings(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Reset All Bindings On A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^Contrary to the intuition of many, [sqlite3_reset()] does not reset
* the [sqlite3_bind_blob | bindings] on a [prepared statement].
* ^Use this routine to reset all host parameters to NULL.
```

<a id="sym-634056"></a>

## sqlite3_column_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4674 · prototype

```
SQLITE_API int sqlite3_column_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number Of Columns In A Result Set
* METHOD: sqlite3_stmt
*
* ^Return the number of columns in the result set returned by the
* [prepared statement]. ^If this routine returns 0, that means the
* [prepared statement] returns no data (for example an [UPDATE]).
* ^However, just because this routine returns a positive number does not
* mean that one or more rows of data will be returned.  ^A SELECT statement
* will always have a positive sqlite3_column_count() but depending on the
* WHERE clause constraints and the table content, it might return no rows.
*
* See also: [sqlite3_data_count()]
```

<a id="sym-634057"></a>

## sqlite3_column_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4703 · prototype

```
SQLITE_API const char * sqlite3_column_name(sqlite3_stmt *,int N)
```

Комментарий исходника

```
* CAPI3REF: Column Names In A Result Set
* METHOD: sqlite3_stmt
*
* ^These routines return the name assigned to a particular column
* in the result set of a [SELECT] statement.  ^The sqlite3_column_name()
* interface returns a pointer to a zero-terminated UTF-8 string
* and sqlite3_column_name16() returns a pointer to a zero-terminated
* UTF-16 string.  ^The first parameter is the [prepared statement]
* that implements the [SELECT] statement. ^The second parameter is the
* column number.  ^The leftmost column is number 0.
*
* ^The returned string pointer is valid until either the [prepared statement]
* is destroyed by [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the next call to
* sqlite3_column_name() or sqlite3_column_name16() on the same column.
*
* ^If sqlite3_malloc() fails during the processing of either routine
* (for example during a conversion from UTF-8 to UTF-16) then a
* NULL pointer is returned.
*
* ^The name of a result column is the value of the "AS" clause for
* that column, if there is an AS clause.  If there is no AS clause
* then the name of the column is unspecified and may change from
* one release of SQLite to the next.
```

<a id="sym-634058"></a>

## sqlite3_column_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4704 · prototype

```
SQLITE_API const void * sqlite3_column_name16(sqlite3_stmt *,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634059"></a>

## sqlite3_column_database_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4748 · prototype

```
SQLITE_API const char * sqlite3_column_database_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Source Of Data In A Query Result
* METHOD: sqlite3_stmt
*
* ^These routines provide a means to determine the database, table, and
* table column that is the origin of a particular result column in
* [SELECT] statement.
* ^The name of the database or table or column can be returned as
* either a UTF-8 or UTF-16 string.  ^The _database_ routines return
* the database name, the _table_ routines return the table name, and
* the origin_ routines return the column name.
* ^The returned string is valid until the [prepared statement] is destroyed
* using [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the same information is requested
* again in a different encoding.
*
* ^The names returned are the original un-aliased names of the
* database, table, and column.
*
* ^The first argument to these interfaces is a [prepared statement].
* ^These functions return information about the Nth result column returned by
* the statement, where N is the second function argument.
* ^The left-most column is column 0 for these routines.
*
* ^If the Nth column returned by the statement is an expression or
* subquery and is not a column value, then all of these functions return
* NULL.  ^These routines might also return NULL if a memory allocation error
* occurs.  ^Otherwise, they return the name of the attached database, table,
* or column that query result column was extracted from.
*
* ^As with all other SQLite APIs, those whose names end with "16" return
* UTF-16 encoded strings and the other functions return UTF-8.
*
* ^These APIs are only available if the library was compiled with the
* [SQLITE_ENABLE_COLUMN_METADATA] C-preprocessor symbol.
*
* If two or more threads call one or more
* [sqlite3_column_database_name | column metadata interfaces]
* for the same [prepared statement] and result column
* at the same time then the results are undefined.
```

<a id="sym-634060"></a>

## sqlite3_column_database_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4749 · prototype

```
SQLITE_API const void * sqlite3_column_database_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634061"></a>

## sqlite3_column_table_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4750 · prototype

```
SQLITE_API const char * sqlite3_column_table_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634062"></a>

## sqlite3_column_table_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4751 · prototype

```
SQLITE_API const void * sqlite3_column_table_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634063"></a>

## sqlite3_column_origin_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4752 · prototype

```
SQLITE_API const char * sqlite3_column_origin_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634064"></a>

## sqlite3_column_origin_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4753 · prototype

```
SQLITE_API const void * sqlite3_column_origin_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634065"></a>

## sqlite3_column_decltype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4785 · prototype

```
SQLITE_API const char * sqlite3_column_decltype(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Declared Datatype Of A Query Result
* METHOD: sqlite3_stmt
*
* ^(The first parameter is a [prepared statement].
* If this statement is a [SELECT] statement and the Nth column of the
* returned result set of that [SELECT] is a table column (not an
* expression or subquery) then the declared type of the table
* column is returned.)^  ^If the Nth column of the result set is an
* expression or subquery, then a NULL pointer is returned.
* ^The returned string is always UTF-8 encoded.
*
* ^(For example, given the database schema:
*
* CREATE TABLE t1(c1 VARIANT);
*
* and the following statement to be compiled:
*
* SELECT c1 + 1, c1 FROM t1;
*
* this routine would return the string "VARIANT" for the second result
* column (i==1), and a NULL pointer for the first result column (i==0).)^
*
* ^SQLite uses dynamic run-time typing.  ^So just because a column
* is declared to contain a particular type does not mean that the
* data stored in that column is of the declared type.  SQLite is
* strongly typed, but the typing is dynamic not static.  ^Type
* is associated with individual values, not with the containers
* used to hold those values.
```

<a id="sym-634066"></a>

## sqlite3_column_decltype16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4786 · prototype

```
SQLITE_API const void * sqlite3_column_decltype16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634067"></a>

## sqlite3_step

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4870 · prototype

```
SQLITE_API int sqlite3_step(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Evaluate An SQL Statement
* METHOD: sqlite3_stmt
*
* After a [prepared statement] has been prepared using any of
* [sqlite3_prepare_v2()], [sqlite3_prepare_v3()], [sqlite3_prepare16_v2()],
* or [sqlite3_prepare16_v3()] or one of the legacy
* interfaces [sqlite3_prepare()] or [sqlite3_prepare16()], this function
* must be called one or more times to evaluate the statement.
*
* The details of the behavior of the sqlite3_step() interface depend
* on whether the statement was prepared using the newer "vX" interfaces
* [sqlite3_prepare_v3()], [sqlite3_prepare_v2()], [sqlite3_prepare16_v3()],
* [sqlite3_prepare16_v2()] or the older legacy
* interfaces [sqlite3_prepare()] and [sqlite3_prepare16()].  The use of the
* new "vX" interface is recommended for new applications but the legacy
* interface will continue to be supported.
*
* ^In the legacy interface, the return value will be either [SQLITE_BUSY],
* [SQLITE_DONE], [SQLITE_ROW], [SQLITE_ERROR], or [SQLITE_MISUSE].
* ^With the "v2" interface, any of the other [result codes] or
* [extended result codes] might be returned as well.
*
* ^[SQLITE_BUSY] means that the database engine was unable to acquire the
* database locks it needs to do its job.  ^If the statement is a [COMMIT]
* or occurs outside of an explicit transaction, then you can retry the
* statement.  If the statement is not a [COMMIT] and occurs within an
* explicit transaction then you should rollback the transaction before
* continuing.
*
* ^[SQLITE_DONE] means that the statement has finished executing
* successfully.  sqlite3_step() should not be called again on this virtual
* machine without first calling [sqlite3_reset()] to reset the virtual
* machine back to its initial state.
*
* ^If the SQL statement being executed returns any data, then [SQLITE_ROW]
* is returned each time a new row of data is ready for processing by the
* caller. The values may be accessed using the [column access functions].
* sqlite3_step() is called again to retrieve the next row of data.
*
* ^[SQLITE_ERROR] means that a run-time error (such as a constraint
* violation) has occurred.  sqlite3_step() should not be called again on
* the VM. More information may be found by calling [sqlite3_errmsg()].
* ^With the legacy interface, a more specific error code (for example,
* [SQLITE_INTERRUPT], [SQLITE_SCHEMA], [SQLITE_CORRUPT], and so forth)
* can be obtained by calling [sqlite3_reset()] on the
* [prepared statement].  ^In the "v2" interface,
* the more specific error code is returned directly by sqlite3_step().
*
* [SQLITE_MISUSE] means that the this routine was called inappropriately.
* Perhaps it was called on a [prepared statement] that has
* already been [sqlite3_finalize | finalized] or on one that had
* previously returned [SQLITE_ERROR] or [SQLITE_DONE].  Or it could
* be the case that the same database connection is being used by two or
* more threads at the same moment in time.
*
* For all versions of SQLite up to and including 3.6.23.1, a call to
* [sqlite3_reset()] was required after sqlite3_step() returned anything
* other than [SQLITE_ROW] before any subsequent invocation of
* sqlite3_step().  Failure to reset the prepared statement using
* [sqlite3_reset()] would result in an [SQLITE_MISUSE] return from
* sqlite3_step().  But after [version 3.6.23.1] ([dateof:3.6.23.1],
* sqlite3_step() began
* calling [sqlite3_reset()] automatically in this circumstance rather
* than returning [SQLITE_MISUSE].  This is not considered a compatibility
* break because any application that ever receives an SQLITE_MISUSE error
* is broken by definition.  The [SQLITE_OMIT_AUTORESET] compile-time option
* can be used to restore the legacy behavior.
*
* <b>Goofy Interface Alert:</b> In the legacy interface, the sqlite3_step()
* API always returns a generic error code, [SQLITE_ERROR], following any
* error other than [SQLITE_BUSY] and [SQLITE_MISUSE].  You must call
* [sqlite3_reset()] or [sqlite3_finalize()] in order to find one of the
* specific [error codes] that better describes the error.
* We admit that this is a goofy design.  The problem has been fixed
* with the "v2" interface.  If you prepare all of your SQL statements
* using [sqlite3_prepare_v3()] or [sqlite3_prepare_v2()]
* or [sqlite3_prepare16_v2()] or [sqlite3_prepare16_v3()] instead
* of the legacy [sqlite3_prepare()] and [sqlite3_prepare16()] interfaces,
* then the more specific [error codes] are returned directly
* by sqlite3_step().  The use of the "vX" interfaces is recommended.
```

<a id="sym-634068"></a>

## sqlite3_data_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 4891 · prototype

```
SQLITE_API int sqlite3_data_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number of columns in a result set
* METHOD: sqlite3_stmt
*
* ^The sqlite3_data_count(P) interface returns the number of columns in the
* current row of the result set of [prepared statement] P.
* ^If prepared statement P does not have results ready to return
* (via calls to the [sqlite3_column_int | sqlite3_column()] family of
* interfaces) then sqlite3_data_count(P) returns 0.
* ^The sqlite3_data_count(P) routine also returns 0 if P is a NULL pointer.
* ^The sqlite3_data_count(P) routine returns 0 if the previous call to
* [sqlite3_step](P) returned [SQLITE_DONE].  ^The sqlite3_data_count(P)
* will return non-zero if previous call to [sqlite3_step](P) returned
* [SQLITE_ROW], except in the case of the [PRAGMA incremental_vacuum]
* where it always returns zero since each step of that multi-step
* pragma returns 0 columns of data.
*
* See also: [sqlite3_column_count()]
```

<a id="sym-634069"></a>

## sqlite3_column_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5138 · prototype

```
SQLITE_API const void * sqlite3_column_blob(sqlite3_stmt *,int iCol)
```

Комментарий исходника

```
** ^The number of columns in the result can be determined using
** [sqlite3_column_count()].
**
** If the SQL statement does not currently point to a valid row, or if the
** column index is out of range, the result is undefined.
** These routines may only be called when the most recent call to
** [sqlite3_step()] has returned [SQLITE_ROW] and neither
** [sqlite3_reset()] nor [sqlite3_finalize()] have been called subsequently.
** If any of these routines are called after [sqlite3_reset()] or
** [sqlite3_finalize()] or after [sqlite3_step()] has returned
** something other than [SQLITE_ROW], the results are undefined.
** If [sqlite3_step()] or [sqlite3_reset()] or [sqlite3_finalize()]
** are called from a different thread while any of these routines
** are pending, then the results are undefined.
**
** The first six interfaces (_blob, _double, _int, _int64, _text, and _text16)
** each return the value of a result column in a specific data format.  If
** the result column is not initially in the requested format (for example,
** if the query returns an integer but the sqlite3_column_text() interface
** is used to extract the value) then an automatic type conversion is performed.
**
** ^The sqlite3_column_type() routine returns the
** [SQLITE_INTEGER | datatype code] for the initial data type
** of the result column.  ^The returned value is one of [SQLITE_INTEGER],
** [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].
** The return value of sqlite3_column_type() can be used to decide which
** of the first six interface should be used to extract the column value.
** The value returned by sqlite3_column_type() is only meaningful if no
** automatic type conversions have occurred for the value in question.
** After a type conversion, the result of calling sqlite3_column_type()
** is undefined, though harmless.  Future
** versions of SQLite may change the behavior of sqlite3_column_type()
** following a type conversion.
**
** If the result is a BLOB or a TEXT string, then the sqlite3_column_bytes()
** or sqlite3_column_bytes16() interfaces can be used to determine the size
** of that BLOB or string.
**
** ^If the result is a BLOB or UTF-8 string then the sqlite3_column_bytes()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-16 string, then sqlite3_column_bytes() converts
** the string to UTF-8 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes() uses
** [sqlite3_snprintf()] to convert that value to a UTF-8 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes() returns zero.
**
** ^If the result is a BLOB or UTF-16 string then the sqlite3_column_bytes16()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-8 string, then sqlite3_column_bytes16() converts
** the string to UTF-16 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes16() uses
** [sqlite3_snprintf()] to convert that value to a UTF-16 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes16() returns zero.
**
** ^The values returned by [sqlite3_column_bytes()] and
** [sqlite3_column_bytes16()] do not include the zero terminators at the end
** of the string.  ^For clarity: the values returned by
** [sqlite3_column_bytes()] and [sqlite3_column_bytes16()] are the number of
** bytes in the string, not the number of characters.
**
** ^Strings returned by sqlite3_column_text() and sqlite3_column_text16(),
** even empty strings, are always zero-terminated.  ^The return
** value from sqlite3_column_blob() for a zero-length BLOB is a NULL pointer.
**
** ^Strings returned by sqlite3_column_text16() always have the endianness
** which is native to the platform, regardless of the text encoding set
** for the database.
**
** <b>Warning:</b> ^The object returned by [sqlite3_column_value()] is an
** [unprotected sqlite3_value] object.  In a multithreaded environment,
** an unprotected sqlite3_value object may only be used safely with
** [sqlite3_bind_value()] and [sqlite3_result_value()].
** If the [unprotected sqlite3_value] object returned by
** [sqlite3_column_value()] is used in any other way, including calls
** to routines like [sqlite3_value_int()], [sqlite3_value_text()],
** or [sqlite3_value_bytes()], the behavior is not threadsafe.
** Hence, the sqlite3_column_value() interface
** is normally only useful within the implementation of
** [application-defined SQL functions] or [virtual tables], not within
** top-level application code.
**
** These routines may attempt to convert the datatype of the result.
** ^For example, if the internal representation is FLOAT and a text result
** is requested, [sqlite3_snprintf()] is used internally to perform the
** conversion automatically.  ^(The following table details the conversions
** that are applied:
**
** <blockquote>
** <table border="1">
** <tr><th> Internal<br>Type <th> Requested<br>Type <th>  Conversion
**
** <tr><td>  NULL    <td> INTEGER   <td> Result is 0
** <tr><td>  NULL    <td>  FLOAT    <td> Result is 0.0
** <tr><td>  NULL    <td>   TEXT    <td> Result is a NULL pointer
** <tr><td>  NULL    <td>   BLOB    <td> Result is a NULL pointer
** <tr><td> INTEGER  <td>  FLOAT    <td> Convert from integer to float
** <tr><td> INTEGER  <td>   TEXT    <td> ASCII rendering of the integer
** <tr><td> INTEGER  <td>   BLOB    <td> Same as INTEGER->TEXT
** <tr><td>  FLOAT   <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  FLOAT   <td>   TEXT    <td> ASCII rendering of the float
** <tr><td>  FLOAT   <td>   BLOB    <td> [CAST] to BLOB
** <tr><td>  TEXT    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  TEXT    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  TEXT    <td>   BLOB    <td> No change
** <tr><td>  BLOB    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  BLOB    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  BLOB    <td>   TEXT    <td> [CAST] to TEXT, ensure zero terminator
** </table>
** </blockquote>)^
**
** Note that when type conversions occur, pointers returned by prior
** calls to sqlite3_column_blob(), sqlite3_column_text(), and/or
** sqlite3_column_text16() may be invalidated.
** Type conversions and pointer invalidations might occur
** in the following cases:
**
** <ul>
** <li> The initial content is a BLOB and sqlite3_column_text() or
**      sqlite3_column_text16() is called.  A zero-terminator might
**      need to be added to the string.</li>
** <li> The initial content is UTF-8 text and sqlite3_column_bytes16() or
**      sqlite3_column_text16() is called.  The content must be converted
**      to UTF-16.</li>
** <li> The initial content is UTF-16 text and sqlite3_column_bytes() or
**      sqlite3_column_text() is called.  The content must be converted
**      to UTF-8.</li>
** </ul>
**
** ^Conversions between UTF-16be and UTF-16le are always done in place and do
** not invalidate a prior pointer, though of course the content of the buffer
** that the prior pointer references will have been modified.  Other kinds
** of conversion are done in place when it is possible, but sometimes they
** are not possible and in those cases prior pointers are invalidated.
**
** The safest policy is to invoke these routines
** in one of the following ways:
**
** <ul>
**  <li>sqlite3_column_text() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_blob() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_text16() followed by sqlite3_column_bytes16()</li>
** </ul>
**
** In other words, you should call sqlite3_column_text(),
** sqlite3_column_blob(), or sqlite3_column_text16() first to force the result
** into the desired format, then invoke sqlite3_column_bytes() or
** sqlite3_column_bytes16() to find the size of the result.  Do not mix calls
** to sqlite3_column_text() or sqlite3_column_blob() with calls to
** sqlite3_column_bytes16(), and do not mix calls to sqlite3_column_text16()
** with calls to sqlite3_column_bytes().
**
** ^The pointers returned are valid until a type conversion occurs as
** described above, or until [sqlite3_step()] or [sqlite3_reset()] or
** [sqlite3_finalize()] is called.  ^The memory space used to hold strings
** and BLOBs is freed automatically.  Do not pass the pointers returned
** from [sqlite3_column_blob()], [sqlite3_column_text()], etc. into
** [sqlite3_free()].
**
** As long as the input parameters are correct, these routines will only
** fail if an out-of-memory error occurs during a format conversion.
** Only the following subset of interfaces are subject to out-of-memory
** errors:
**
** <ul>
** <li> sqlite3_column_blob()
** <li> sqlite3_column_text()
** <li> sqlite3_column_text16()
** <li> sqlite3_column_bytes()
** <li> sqlite3_column_bytes16()
** </ul>
**
** If an out-of-memory error occurs, then the return value from these
** routines is the same as if the column had contained an SQL NULL value.
** Valid SQL NULL returns can be distinguished from out-of-memory errors
** by invoking the [sqlite3_errcode()] immediately after the suspect
** return value is obtained and before any
** other SQLite interface is called on the same [database connection].
*/
```

<a id="sym-634070"></a>

## sqlite3_column_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5139 · prototype

```
SQLITE_API double sqlite3_column_double(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634071"></a>

## sqlite3_column_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5140 · prototype

```
SQLITE_API int sqlite3_column_int(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634072"></a>

## sqlite3_column_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5141 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_column_int64(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634073"></a>

## sqlite3_column_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5142 · prototype

```
SQLITE_API const unsigned char * sqlite3_column_text(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634074"></a>

## sqlite3_column_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5143 · prototype

```
SQLITE_API const void * sqlite3_column_text16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634075"></a>

## sqlite3_column_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5144 · prototype

```
SQLITE_API sqlite3_value * sqlite3_column_value(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634076"></a>

## sqlite3_column_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5145 · prototype

```
SQLITE_API int sqlite3_column_bytes(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634077"></a>

## sqlite3_column_bytes16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5146 · prototype

```
SQLITE_API int sqlite3_column_bytes16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634078"></a>

## sqlite3_column_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5147 · prototype

```
SQLITE_API int sqlite3_column_type(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634079"></a>

## sqlite3_finalize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5175 · prototype

```
SQLITE_API int sqlite3_finalize(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Destroy A Prepared Statement Object
* DESTRUCTOR: sqlite3_stmt
*
* ^The sqlite3_finalize() function is called to delete a [prepared statement].
* ^If the most recent evaluation of the statement encountered no errors
* or if the statement is never been evaluated, then sqlite3_finalize() returns
* SQLITE_OK.  ^If the most recent evaluation of statement S failed, then
* sqlite3_finalize(S) returns the appropriate [error code] or
* [extended error code].
*
* ^The sqlite3_finalize(S) routine can be called at any point during
* the life cycle of [prepared statement] S:
* before statement S is ever evaluated, after
* one or more calls to [sqlite3_reset()], or after any call
* to [sqlite3_step()] regardless of whether or not the statement has
* completed execution.
*
* ^Invoking sqlite3_finalize() on a NULL pointer is a harmless no-op.
*
* The application must finalize every [prepared statement] in order to avoid
* resource leaks.  It is a grievous error for the application to try to use
* a prepared statement after it has been finalized.  Any use of a prepared
* statement after it has been finalized can result in undefined and
* undesirable behavior such as segfaults and heap corruption.
```

<a id="sym-634080"></a>

## sqlite3_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5202 · prototype

```
SQLITE_API int sqlite3_reset(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Reset A Prepared Statement Object
* METHOD: sqlite3_stmt
*
* The sqlite3_reset() function is called to reset a [prepared statement]
* object back to its initial state, ready to be re-executed.
* ^Any SQL statement variables that had values bound to them using
* the [sqlite3_bind_blob | sqlite3_bind_*() API] retain their values.
* Use [sqlite3_clear_bindings()] to reset the bindings.
*
* ^The [sqlite3_reset(S)] interface resets the [prepared statement] S
* back to the beginning of its program.
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S returned [SQLITE_ROW] or [SQLITE_DONE],
* or if [sqlite3_step(S)] has never before been called on S,
* then [sqlite3_reset(S)] returns [SQLITE_OK].
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S indicated an error, then
* [sqlite3_reset(S)] returns an appropriate [error code].
*
* ^The [sqlite3_reset(S)] interface does not change the values
* of any [sqlite3_bind_blob|bindings] on the [prepared statement] S.
```

<a id="sym-634081"></a>

## sqlite3_create_function

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5327 · prototype

```
SQLITE_API int sqlite3_create_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Комментарий исходника

```
* CAPI3REF: Create Or Redefine SQL Functions
* KEYWORDS: {function creation routines}
* METHOD: sqlite3
*
* ^These functions (collectively known as "function creation routines")
* are used to add SQL functions or aggregates or to redefine the behavior
* of existing SQL functions or aggregates. The only differences between
* the three "sqlite3_create_function*" routines are the text encoding
* expected for the second parameter (the name of the function being
* created) and the presence or absence of a destructor callback for
* the application data pointer. Function sqlite3_create_window_function()
* is similar, but allows the user to supply the extra callback functions
* needed by [aggregate window functions].
*
* ^The first parameter is the [database connection] to which the SQL
* function is to be added.  ^If an application uses more than one database
* connection then application-defined SQL functions must be added
* to each database connection separately.
*
* ^The second parameter is the name of the SQL function to be created or
* redefined.  ^The length of the name is limited to 255 bytes in a UTF-8
* representation, exclusive of the zero-terminator.  ^Note that the name
* length limit is in UTF-8 bytes, not characters nor UTF-16 bytes.
* ^Any attempt to create a function with a longer name
* will result in [SQLITE_MISUSE] being returned.
*
* ^The third parameter (nArg)
* is the number of arguments that the SQL function or
* aggregate takes. ^If this parameter is -1, then the SQL function or
* aggregate may take any number of arguments between 0 and the limit
* set by [sqlite3_limit]([SQLITE_LIMIT_FUNCTION_ARG]).  If the third
* parameter is less than -1 or greater than 127 then the behavior is
* undefined.
*
* ^The fourth parameter, eTextRep, specifies what
* [SQLITE_UTF8 | text encoding] this SQL function prefers for
* its parameters.  The application should set this parameter to
* [SQLITE_UTF16LE] if the function implementation invokes
* [sqlite3_value_text16le()] on an input, or [SQLITE_UTF16BE] if the
* implementation invokes [sqlite3_value_text16be()] on an input, or
* [SQLITE_UTF16] if [sqlite3_value_text16()] is used, or [SQLITE_UTF8]
* otherwise.  ^The same SQL function may be registered multiple times using
* different preferred text encodings, with different implementations for
* each encoding.
* ^When multiple implementations of the same function are available, SQLite
* will pick the one that involves the least amount of data conversion.
*
* ^The fourth parameter may optionally be ORed with [SQLITE_DETERMINISTIC]
* to signal that the function will always return the same result given
* the same inputs within a single SQL statement.  Most SQL functions are
* deterministic.  The built-in [random()] SQL function is an example of a
* function that is not deterministic.  The SQLite query planner is able to
* perform additional optimizations on deterministic functions, so use
* of the [SQLITE_DETERMINISTIC] flag is recommended where possible.
*
* ^The fourth parameter may also optionally include the [SQLITE_DIRECTONLY]
* flag, which if present prevents the function from being invoked from
* within VIEWs, TRIGGERs, CHECK constraints, generated column expressions,
* index expressions, or the WHERE clause of partial indexes.
*
* For best security, the [SQLITE_DIRECTONLY] flag is recommended for
* all application-defined SQL functions that do not need to be
* used inside of triggers, view, CHECK constraints, or other elements of
* the database schema.  This flags is especially recommended for SQL
* functions that have side effects or reveal internal application state.
* Without this flag, an attacker might be able to modify the schema of
* a database file to include invocations of the function with parameters
* chosen by the attacker, which the application will then execute when
* the database file is opened and read.
*
* ^(The fifth parameter is an arbitrary pointer.  The implementation of the
* function can gain access to this pointer using [sqlite3_user_data()].)^
*
* ^The sixth, seventh and eighth parameters passed to the three
* "sqlite3_create_function*" functions, xFunc, xStep and xFinal, are
* pointers to C-language functions that implement the SQL function or
* aggregate. ^A scalar SQL function requires an implementation of the xFunc
* callback only; NULL pointers must be passed as the xStep and xFinal
* parameters. ^An aggregate SQL function requires an implementation of xStep
* and xFinal and NULL pointer must be passed for xFunc. ^To delete an existing
* SQL function or aggregate, pass NULL pointers for all three function
* callbacks.
*
* ^The sixth, seventh, eighth and ninth parameters (xStep, xFinal, xValue
* and xInverse) passed to sqlite3_create_window_function are pointers to
* C-language callbacks that implement the new function. xStep and xFinal
* must both be non-NULL. xValue and xInverse may either both be NULL, in
* which case a regular aggregate function is created, or must both be
* non-NULL, in which case the new function may be used as either an aggregate
* or aggregate window function. More details regarding the implementation
* of aggregate window functions are
* [user-defined window functions|available here].
*
* ^(If the final parameter to sqlite3_create_function_v2() or
* sqlite3_create_window_function() is not NULL, then it is destructor for
* the application data pointer. The destructor is invoked when the function
* is deleted, either by being overloaded or when the database connection
* closes.)^ ^The destructor is also invoked if the call to
* sqlite3_create_function_v2() fails.  ^When the destructor callback is
* invoked, it is passed a single argument which is a copy of the application
* data pointer which was the fifth parameter to sqlite3_create_function_v2().
*
* ^It is permitted to register multiple implementations of the same
* functions with the same name but with either differing numbers of
* arguments or differing preferred text encodings.  ^SQLite will use
* the implementation that most closely matches the way in which the
* SQL function is used.  ^A function implementation with a non-negative
* nArg parameter is a better match than a function implementation with
* a negative nArg.  ^A function where the preferred text encoding
* matches the database encoding is a better
* match than a function where the encoding is different.
* ^A function where the encoding difference is between UTF16le and UTF16be
* is a closer match than a function where the encoding difference is
* between UTF8 and UTF16.
*
* ^Built-in functions may be overloaded by new application-defined functions.
*
* ^An application-defined function is permitted to call other
* SQLite interfaces.  However, such calls must not
* close the database connection nor finalize or reset the prepared
* statement in which the function is running.
```

<a id="sym-634082"></a>

## sqlite3_create_function16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5337 · prototype

```
SQLITE_API int sqlite3_create_function16(sqlite3 * db,const void * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634083"></a>

## sqlite3_create_function_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5347 · prototype

```
SQLITE_API int sqlite3_create_function_v2(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634084"></a>

## sqlite3_create_window_function

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5358 · prototype

```
SQLITE_API int sqlite3_create_window_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xValue)(sqlite3_context *),void (* xInverse)(sqlite3_context *,int,sqlite3_value **),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634085"></a>

## sqlite3_aggregate_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5465 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_aggregate_count(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634086"></a>

## sqlite3_expired

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5466 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_expired(sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634087"></a>

## sqlite3_transfer_bindings

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5467 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_transfer_bindings(sqlite3_stmt *,sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634088"></a>

## sqlite3_global_recover

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5468 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_global_recover(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634089"></a>

## sqlite3_thread_cleanup

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5469 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_thread_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634090"></a>

## sqlite3_memory_alarm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5470 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_memory_alarm(void (*)(void *,sqlite3_int64,int),void *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634091"></a>

## sqlite3_value_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5612 · prototype

```
SQLITE_API const void * sqlite3_value_blob(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Obtaining SQL Values
* METHOD: sqlite3_value
*
* <b>Summary:</b>
* <blockquote><table border=0 cellpadding=0 cellspacing=0>
* <tr><td><b>sqlite3_value_blob</b><td>&rarr;<td>BLOB value
* <tr><td><b>sqlite3_value_double</b><td>&rarr;<td>REAL value
* <tr><td><b>sqlite3_value_int</b><td>&rarr;<td>32-bit INTEGER value
* <tr><td><b>sqlite3_value_int64</b><td>&rarr;<td>64-bit INTEGER value
* <tr><td><b>sqlite3_value_pointer</b><td>&rarr;<td>Pointer value
* <tr><td><b>sqlite3_value_text</b><td>&rarr;<td>UTF-8 TEXT value
* <tr><td><b>sqlite3_value_text16</b><td>&rarr;<td>UTF-16 TEXT value in
* the native byteorder
* <tr><td><b>sqlite3_value_text16be</b><td>&rarr;<td>UTF-16be TEXT value
* <tr><td><b>sqlite3_value_text16le</b><td>&rarr;<td>UTF-16le TEXT value
* <tr><td>&nbsp;<td>&nbsp;<td>&nbsp;
* <tr><td><b>sqlite3_value_bytes</b><td>&rarr;<td>Size of a BLOB
* or a UTF-8 TEXT in bytes
* <tr><td><b>sqlite3_value_bytes16&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Size of UTF-16
* TEXT in bytes
* <tr><td><b>sqlite3_value_type</b><td>&rarr;<td>Default
* datatype of the value
* <tr><td><b>sqlite3_value_numeric_type&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Best numeric datatype of the value
* <tr><td><b>sqlite3_value_nochange&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if the column is unchanged in an UPDATE
* against a virtual table.
* <tr><td><b>sqlite3_value_frombind&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if value originated from a [bound parameter]
* </table></blockquote>
*
* <b>Details:</b>
*
* These routines extract type, size, and content information from
* [protected sqlite3_value] objects.  Protected sqlite3_value objects
* are used to pass parameter information into the functions that
* implement [application-defined SQL functions] and [virtual tables].
*
* These routines work only with [protected sqlite3_value] objects.
* Any attempt to use these routines on an [unprotected sqlite3_value]
* is not threadsafe.
*
* ^These routines work just like the corresponding [column access functions]
* except that these routines take a single [protected sqlite3_value] object
* pointer instead of a [sqlite3_stmt*] pointer and an integer column number.
*
* ^The sqlite3_value_text16() interface extracts a UTF-16 string
* in the native byte-order of the host machine.  ^The
* sqlite3_value_text16be() and sqlite3_value_text16le() interfaces
* extract UTF-16 strings as big-endian and little-endian respectively.
*
* ^If [sqlite3_value] object V was initialized
* using [sqlite3_bind_pointer(S,I,P,X,D)] or [sqlite3_result_pointer(C,P,X,D)]
* and if X and Y are strings that compare equal according to strcmp(X,Y),
* then sqlite3_value_pointer(V,Y) will return the pointer P.  ^Otherwise,
* sqlite3_value_pointer(V,Y) returns a NULL. The sqlite3_bind_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* ^(The sqlite3_value_type(V) interface returns the
* [SQLITE_INTEGER | datatype code] for the initial datatype of the
* [sqlite3_value] object V. The returned value is one of [SQLITE_INTEGER],
* [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].)^
* Other interfaces might change the datatype for an sqlite3_value object.
* For example, if the datatype is initially SQLITE_INTEGER and
* sqlite3_value_text(V) is called to extract a text value for that
* integer, then subsequent calls to sqlite3_value_type(V) might return
* SQLITE_TEXT.  Whether or not a persistent internal datatype conversion
* occurs is undefined and may change from one release of SQLite to the next.
*
* ^(The sqlite3_value_numeric_type() interface attempts to apply
* numeric affinity to the value.  This means that an attempt is
* made to convert the value to an integer or floating point.  If
* such a conversion is possible without loss of information (in other
* words, if the value is a string that looks like a number)
* then the conversion is performed.  Otherwise no conversion occurs.
* The [SQLITE_INTEGER | datatype] after conversion is returned.)^
*
* ^(The sqlite3_value_encoding(X) interface returns one of [SQLITE_UTF8],
* [SQLITE_UTF16BE], or [SQLITE_UTF16LE] according to the current encoding
* of the value X, assuming that X has type TEXT.)^  If sqlite3_value_type(X)
* returns something other than SQLITE_TEXT, then the return value from
* sqlite3_value_encoding(X) is meaningless.  ^Calls to
* sqlite3_value_text(X), sqlite3_value_text16(X), sqlite3_value_text16be(X),
* sqlite3_value_text16le(X), sqlite3_value_bytes(X), or
* sqlite3_value_bytes16(X) might change the encoding of the value X and
* thus change the return from subsequent calls to sqlite3_value_encoding(X).
*
* ^Within the [xUpdate] method of a [virtual table], the
* sqlite3_value_nochange(X) interface returns true if and only if
* the column corresponding to X is unchanged by the UPDATE operation
* that the xUpdate method call was invoked to implement and if
* and the prior [xColumn] method call that was invoked to extracted
* the value for that column returned without setting a result (probably
* because it queried [sqlite3_vtab_nochange()] and found that the column
* was unchanging).  ^Within an [xUpdate] method, any value for which
* sqlite3_value_nochange(X) is true will in all other respects appear
* to be a NULL value.  If sqlite3_value_nochange(X) is invoked anywhere other
* than within an [xUpdate] method call for an UPDATE statement, then
* the return value is arbitrary and meaningless.
*
* ^The sqlite3_value_frombind(X) interface returns non-zero if the
* value X originated from one of the [sqlite3_bind_int|sqlite3_bind()]
* interfaces.  ^If X comes from an SQL literal value, or a table column,
* or an expression, then sqlite3_value_frombind(X) returns zero.
*
* Please pay particular attention to the fact that the pointer returned
* from [sqlite3_value_blob()], [sqlite3_value_text()], or
* [sqlite3_value_text16()] can be invalidated by a subsequent call to
* [sqlite3_value_bytes()], [sqlite3_value_bytes16()], [sqlite3_value_text()],
* or [sqlite3_value_text16()].
*
* These routines must be called from the same thread as
* the SQL function that supplied the [sqlite3_value*] parameters.
*
* As long as the input parameter is correct, these routines can only
* fail if an out-of-memory error occurs during a format conversion.
* Only the following subset of interfaces are subject to out-of-memory
* errors:
*
* <ul>
* <li> sqlite3_value_blob()
* <li> sqlite3_value_text()
* <li> sqlite3_value_text16()
* <li> sqlite3_value_text16le()
* <li> sqlite3_value_text16be()
* <li> sqlite3_value_bytes()
* <li> sqlite3_value_bytes16()
* </ul>
*
* If an out-of-memory error occurs, then the return value from these
* routines is the same as if the column had contained an SQL NULL value.
* Valid SQL NULL returns can be distinguished from out-of-memory errors
* by invoking the [sqlite3_errcode()] immediately after the suspect
* return value is obtained and before any
* other SQLite interface is called on the same [database connection].
```

<a id="sym-634092"></a>

## sqlite3_value_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5613 · prototype

```
SQLITE_API double sqlite3_value_double(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634093"></a>

## sqlite3_value_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5614 · prototype

```
SQLITE_API int sqlite3_value_int(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634094"></a>

## sqlite3_value_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5615 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_value_int64(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634095"></a>

## sqlite3_value_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5616 · prototype

```
SQLITE_API void * sqlite3_value_pointer(sqlite3_value *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634096"></a>

## sqlite3_value_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5617 · prototype

```
SQLITE_API const unsigned char * sqlite3_value_text(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634097"></a>

## sqlite3_value_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5618 · prototype

```
SQLITE_API const void * sqlite3_value_text16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634098"></a>

## sqlite3_value_text16le

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5619 · prototype

```
SQLITE_API const void * sqlite3_value_text16le(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634099"></a>

## sqlite3_value_text16be

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5620 · prototype

```
SQLITE_API const void * sqlite3_value_text16be(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634100"></a>

## sqlite3_value_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5621 · prototype

```
SQLITE_API int sqlite3_value_bytes(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634101"></a>

## sqlite3_value_bytes16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5622 · prototype

```
SQLITE_API int sqlite3_value_bytes16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634102"></a>

## sqlite3_value_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5623 · prototype

```
SQLITE_API int sqlite3_value_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634103"></a>

## sqlite3_value_numeric_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5624 · prototype

```
SQLITE_API int sqlite3_value_numeric_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634104"></a>

## sqlite3_value_nochange

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5625 · prototype

```
SQLITE_API int sqlite3_value_nochange(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634105"></a>

## sqlite3_value_frombind

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5626 · prototype

```
SQLITE_API int sqlite3_value_frombind(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634106"></a>

## sqlite3_value_encoding

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5627 · prototype

```
SQLITE_API int sqlite3_value_encoding(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634107"></a>

## sqlite3_value_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5639 · prototype

```
SQLITE_API unsigned int sqlite3_value_subtype(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Finding The Subtype Of SQL Values
* METHOD: sqlite3_value
*
* The sqlite3_value_subtype(V) function returns the subtype for
* an [application-defined SQL function] argument V.  The subtype
* information can be used to pass a limited amount of context from
* one SQL function to another.  Use the [sqlite3_result_subtype()]
* routine to set the subtype for the return value of an SQL function.
```

<a id="sym-634108"></a>

## sqlite3_value_dup

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5656 · prototype

```
SQLITE_API sqlite3_value * sqlite3_value_dup(const sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Copy And Free SQL Values
* METHOD: sqlite3_value
*
* ^The sqlite3_value_dup(V) interface makes a copy of the [sqlite3_value]
* object D and returns a pointer to that copy.  ^The [sqlite3_value] returned
* is a [protected sqlite3_value] object even if the input is not.
* ^The sqlite3_value_dup(V) interface returns NULL if V is NULL or if a
* memory allocation fails. ^If V is a [pointer value], then the result
* of sqlite3_value_dup(V) is a NULL value.
*
* ^The sqlite3_value_free(V) interface frees an [sqlite3_value] object
* previously obtained from [sqlite3_value_dup()].  ^If V is a NULL pointer
* then sqlite3_value_free(V) is a harmless no-op.
```

<a id="sym-634109"></a>

## sqlite3_value_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5657 · prototype

```
SQLITE_API void sqlite3_value_free(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634110"></a>

## sqlite3_aggregate_context

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5702 · prototype

```
SQLITE_API void * sqlite3_aggregate_context(sqlite3_context *,int nBytes)
```

Комментарий исходника

```
* CAPI3REF: Obtain Aggregate Function Context
* METHOD: sqlite3_context
*
* Implementations of aggregate SQL functions use this
* routine to allocate memory for storing their state.
*
* ^The first time the sqlite3_aggregate_context(C,N) routine is called
* for a particular aggregate function, SQLite allocates
* N bytes of memory, zeroes out that memory, and returns a pointer
* to the new memory. ^On second and subsequent calls to
* sqlite3_aggregate_context() for the same aggregate function instance,
* the same buffer is returned.  Sqlite3_aggregate_context() is normally
* called once for each invocation of the xStep callback and then one
* last time when the xFinal callback is invoked.  ^(When no rows match
* an aggregate query, the xStep() callback of the aggregate function
* implementation is never called and xFinal() is called exactly once.
* In those cases, sqlite3_aggregate_context() might be called for the
* first time from within xFinal().)^
*
* ^The sqlite3_aggregate_context(C,N) routine returns a NULL pointer
* when first called if N is less than or equal to zero or if a memory
* allocation error occurs.
*
* ^(The amount of space allocated by sqlite3_aggregate_context(C,N) is
* determined by the N parameter on first successful call.  Changing the
* value of N in any subsequent call to sqlite3_aggregate_context() within
* the same aggregate function instance will not resize the memory
* allocation.)^  Within the xFinal callback, it is customary to set
* N=0 in calls to sqlite3_aggregate_context(C,N) so that no
* pointless memory allocations occur.
*
* ^SQLite automatically frees the memory allocated by
* sqlite3_aggregate_context() when the aggregate query concludes.
*
* The first parameter must be a copy of the
* [sqlite3_context | SQL function context] that is the first parameter
* to the xStep or xFinal callback routine that implements the aggregate
* function.
*
* This routine must be called from the same thread in which
* the aggregate SQL function is running.
```

<a id="sym-634111"></a>

## sqlite3_user_data

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5717 · prototype

```
SQLITE_API void * sqlite3_user_data(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: User Data For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_user_data() interface returns a copy of
* the pointer that was the pUserData parameter (the 5th parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
*
* This routine must be called from the same thread in which
* the application-defined function is running.
```

<a id="sym-634112"></a>

## sqlite3_context_db_handle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5729 · prototype

```
SQLITE_API sqlite3 * sqlite3_context_db_handle(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Database Connection For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_context_db_handle() interface returns a copy of
* the pointer to the [database connection] (the 1st parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
```

<a id="sym-634113"></a>

## sqlite3_get_auxdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5788 · prototype

```
SQLITE_API void * sqlite3_get_auxdata(sqlite3_context *,int N)
```

Комментарий исходника

```
* CAPI3REF: Function Auxiliary Data
* METHOD: sqlite3_context
*
* These functions may be used by (non-aggregate) SQL functions to
* associate metadata with argument values. If the same value is passed to
* multiple invocations of the same SQL function during query execution, under
* some circumstances the associated metadata may be preserved.  An example
* of where this might be useful is in a regular-expression matching
* function. The compiled version of the regular expression can be stored as
* metadata associated with the pattern string.
* Then as long as the pattern string remains the same,
* the compiled regular expression can be reused on multiple
* invocations of the same function.
*
* ^The sqlite3_get_auxdata(C,N) interface returns a pointer to the metadata
* associated by the sqlite3_set_auxdata(C,N,P,X) function with the Nth argument
* value to the application-defined function.  ^N is zero for the left-most
* function argument.  ^If there is no metadata
* associated with the function argument, the sqlite3_get_auxdata(C,N) interface
* returns a NULL pointer.
*
* ^The sqlite3_set_auxdata(C,N,P,X) interface saves P as metadata for the N-th
* argument of the application-defined function.  ^Subsequent
* calls to sqlite3_get_auxdata(C,N) return P from the most recent
* sqlite3_set_auxdata(C,N,P,X) call if the metadata is still valid or
* NULL if the metadata has been discarded.
* ^After each call to sqlite3_set_auxdata(C,N,P,X) where X is not NULL,
* SQLite will invoke the destructor function X with parameter P exactly
* once, when the metadata is discarded.
* SQLite is free to discard the metadata at any time, including: <ul>
* <li> ^(when the corresponding function parameter changes)^, or
* <li> ^(when [sqlite3_reset()] or [sqlite3_finalize()] is called for the
*      SQL statement)^, or
* <li> ^(when sqlite3_set_auxdata() is invoked again on the same
*       parameter)^, or
* <li> ^(during the original sqlite3_set_auxdata() call when a memory
*      allocation error occurs.)^ </ul>
*
* Note the last bullet in particular.  The destructor X in
* sqlite3_set_auxdata(C,N,P,X) might be called immediately, before the
* sqlite3_set_auxdata() interface even returns.  Hence sqlite3_set_auxdata()
* should be called near the end of the function implementation and the
* function implementation should not make any use of P after
* sqlite3_set_auxdata() has been called.
*
* ^(In practice, metadata is preserved between function calls for
* function parameters that are compile-time constants, including literal
* values and [parameters] and expressions composed from the same.)^
*
* The value of the N parameter to these interfaces should be non-negative.
* Future enhancements may make use of negative N values to define new
* kinds of function caching behavior.
*
* These routines must be called from the same thread in which
* the SQL function is running.
```

<a id="sym-634114"></a>

## sqlite3_set_auxdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5789 · prototype

```
SQLITE_API void sqlite3_set_auxdata(sqlite3_context *,int N,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634115"></a>

## sqlite3_result_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5957 · prototype

```
SQLITE_API void sqlite3_result_blob(sqlite3_context *,const void *,int,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Setting The Result Of An SQL Function
* METHOD: sqlite3_context
*
* These routines are used by the xFunc or xFinal callbacks that
* implement SQL functions and aggregates.  See
* [sqlite3_create_function()] and [sqlite3_create_function16()]
* for additional information.
*
* These functions work very much like the [parameter binding] family of
* functions used to bind values to host parameters in prepared statements.
* Refer to the [SQL parameter] documentation for additional information.
*
* ^The sqlite3_result_blob() interface sets the result from
* an application-defined function to be the BLOB whose content is pointed
* to by the second parameter and which is N bytes long where N is the
* third parameter.
*
* ^The sqlite3_result_zeroblob(C,N) and sqlite3_result_zeroblob64(C,N)
* interfaces set the result of the application-defined function to be
* a BLOB containing all zero bytes and N bytes in size.
*
* ^The sqlite3_result_double() interface sets the result from
* an application-defined function to be a floating point value specified
* by its 2nd argument.
*
* ^The sqlite3_result_error() and sqlite3_result_error16() functions
* cause the implemented SQL function to throw an exception.
* ^SQLite uses the string pointed to by the
* 2nd parameter of sqlite3_result_error() or sqlite3_result_error16()
* as the text of an error message.  ^SQLite interprets the error
* message string from sqlite3_result_error() as UTF-8. ^SQLite
* interprets the string from sqlite3_result_error16() as UTF-16 using
* the same [byte-order determination rules] as [sqlite3_bind_text16()].
* ^If the third parameter to sqlite3_result_error()
* or sqlite3_result_error16() is negative then SQLite takes as the error
* message all text up through the first zero character.
* ^If the third parameter to sqlite3_result_error() or
* sqlite3_result_error16() is non-negative then SQLite takes that many
* bytes (not characters) from the 2nd parameter as the error message.
* ^The sqlite3_result_error() and sqlite3_result_error16()
* routines make a private copy of the error message text before
* they return.  Hence, the calling function can deallocate or
* modify the text after they return without harm.
* ^The sqlite3_result_error_code() function changes the error code
* returned by SQLite as a result of an error in a function.  ^By default,
* the error code is SQLITE_ERROR.  ^A subsequent call to sqlite3_result_error()
* or sqlite3_result_error16() resets the error code to SQLITE_ERROR.
*
* ^The sqlite3_result_error_toobig() interface causes SQLite to throw an
* error indicating that a string or BLOB is too long to represent.
*
* ^The sqlite3_result_error_nomem() interface causes SQLite to throw an
* error indicating that a memory allocation failed.
*
* ^The sqlite3_result_int() interface sets the return value
* of the application-defined function to be the 32-bit signed integer
* value given in the 2nd argument.
* ^The sqlite3_result_int64() interface sets the return value
* of the application-defined function to be the 64-bit signed integer
* value given in the 2nd argument.
*
* ^The sqlite3_result_null() interface sets the return value
* of the application-defined function to be NULL.
*
* ^The sqlite3_result_text(), sqlite3_result_text16(),
* sqlite3_result_text16le(), and sqlite3_result_text16be() interfaces
* set the return value of the application-defined function to be
* a text string which is represented as UTF-8, UTF-16 native byte order,
* UTF-16 little endian, or UTF-16 big endian, respectively.
* ^The sqlite3_result_text64() interface sets the return value of an
* application-defined function to be a text string in an encoding
* specified by the fifth (and last) parameter, which must be one
* of [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE].
* ^SQLite takes the text result from the application from
* the 2nd parameter of the sqlite3_result_text* interfaces.
* ^If the 3rd parameter to any of the sqlite3_result_text* interfaces
* other than sqlite3_result_text64() is negative, then SQLite computes
* the string length itself by searching the 2nd parameter for the first
* zero character.
* ^If the 3rd parameter to the sqlite3_result_text* interfaces
* is non-negative, then as many bytes (not characters) of the text
* pointed to by the 2nd parameter are taken as the application-defined
* function result.  If the 3rd parameter is non-negative, then it
* must be the byte offset into the string where the NUL terminator would
* appear if the string where NUL terminated.  If any NUL characters occur
* in the string at a byte offset that is less than the value of the 3rd
* parameter, then the resulting string will contain embedded NULs and the
* result of expressions operating on strings with embedded NULs is undefined.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is a non-NULL pointer, then SQLite calls that
* function as the destructor on the text or BLOB result when it has
* finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces or to
* sqlite3_result_blob is the special constant SQLITE_STATIC, then SQLite
* assumes that the text or BLOB result is in constant space and does not
* copy the content of the parameter nor call a destructor on the content
* when it has finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is the special constant SQLITE_TRANSIENT
* then SQLite makes a copy of the result into space obtained
* from [sqlite3_malloc()] before it returns.
*
* ^For the sqlite3_result_text16(), sqlite3_result_text16le(), and
* sqlite3_result_text16be() routines, and for sqlite3_result_text64()
* when the encoding is not UTF8, if the input UTF16 begins with a
* byte-order mark (BOM, U+FEFF) then the BOM is removed from the
* string and the rest of the string is interpreted according to the
* byte-order specified by the BOM.  ^The byte-order specified by
* the BOM at the beginning of the text overrides the byte-order
* specified by the interface procedure.  ^So, for example, if
* sqlite3_result_text16le() is invoked with text that begins
* with bytes 0xfe, 0xff (a big-endian byte-order mark) then the
* first two bytes of input are skipped and the remaining input
* is interpreted as UTF16BE text.
*
* ^For UTF16 input text to the sqlite3_result_text16(),
* sqlite3_result_text16be(), sqlite3_result_text16le(), and
* sqlite3_result_text64() routines, if the text contains invalid
* UTF16 characters, the invalid characters might be converted
* into the unicode replacement character, U+FFFD.
*
* ^The sqlite3_result_value() interface sets the result of
* the application-defined function to be a copy of the
* [unprotected sqlite3_value] object specified by the 2nd parameter.  ^The
* sqlite3_result_value() interface makes a copy of the [sqlite3_value]
* so that the [sqlite3_value] specified in the parameter may change or
* be deallocated after sqlite3_result_value() returns without harm.
* ^A [protected sqlite3_value] object may always be used where an
* [unprotected sqlite3_value] object is required, so either
* kind of [sqlite3_value] object can be used with this interface.
*
* ^The sqlite3_result_pointer(C,P,T,D) interface sets the result to an
* SQL NULL value, just like [sqlite3_result_null(C)], except that it
* also associates the host-language pointer P or type T with that
* NULL value such that the pointer can be retrieved within an
* [application-defined SQL function] using [sqlite3_value_pointer()].
* ^If the D parameter is not NULL, then it is a pointer to a destructor
* for the P parameter.  ^SQLite invokes D with P as its only argument
* when SQLite is finished with P.  The T parameter should be a static
* string and preferably a string literal. The sqlite3_result_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* If these routines are called from within the different thread
* than the one containing the application-defined function that received
* the [sqlite3_context] pointer, the results are undefined.
```

<a id="sym-634116"></a>

## sqlite3_result_blob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5958 · prototype

```
SQLITE_API void sqlite3_result_blob64(sqlite3_context *,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634117"></a>

## sqlite3_result_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5960 · prototype

```
SQLITE_API void sqlite3_result_double(sqlite3_context *,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-634118"></a>

## sqlite3_result_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5961 · prototype

```
SQLITE_API void sqlite3_result_error(sqlite3_context *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634119"></a>

## sqlite3_result_error16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5962 · prototype

```
SQLITE_API void sqlite3_result_error16(sqlite3_context *,const void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634120"></a>

## sqlite3_result_error_toobig

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5963 · prototype

```
SQLITE_API void sqlite3_result_error_toobig(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634121"></a>

## sqlite3_result_error_nomem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5964 · prototype

```
SQLITE_API void sqlite3_result_error_nomem(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634122"></a>

## sqlite3_result_error_code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5965 · prototype

```
SQLITE_API void sqlite3_result_error_code(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634123"></a>

## sqlite3_result_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5966 · prototype

```
SQLITE_API void sqlite3_result_int(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634124"></a>

## sqlite3_result_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5967 · prototype

```
SQLITE_API void sqlite3_result_int64(sqlite3_context *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634125"></a>

## sqlite3_result_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5968 · prototype

```
SQLITE_API void sqlite3_result_null(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634126"></a>

## sqlite3_result_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5969 · prototype

```
SQLITE_API void sqlite3_result_text(sqlite3_context *,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634127"></a>

## sqlite3_result_text64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5970 · prototype

```
SQLITE_API void sqlite3_result_text64(sqlite3_context *,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-634128"></a>

## sqlite3_result_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5972 · prototype

```
SQLITE_API void sqlite3_result_text16(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634129"></a>

## sqlite3_result_text16le

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5973 · prototype

```
SQLITE_API void sqlite3_result_text16le(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634130"></a>

## sqlite3_result_text16be

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5974 · prototype

```
SQLITE_API void sqlite3_result_text16be(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634131"></a>

## sqlite3_result_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5975 · prototype

```
SQLITE_API void sqlite3_result_value(sqlite3_context *,sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634132"></a>

## sqlite3_result_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5976 · prototype

```
SQLITE_API void sqlite3_result_pointer(sqlite3_context *,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634133"></a>

## sqlite3_result_zeroblob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5977 · prototype

```
SQLITE_API void sqlite3_result_zeroblob(sqlite3_context *,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-634134"></a>

## sqlite3_result_zeroblob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5978 · prototype

```
SQLITE_API int sqlite3_result_zeroblob64(sqlite3_context *,sqlite3_uint64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-634135"></a>

## sqlite3_result_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 5993 · prototype

```
SQLITE_API void sqlite3_result_subtype(sqlite3_context *,unsigned int)
```

Комментарий исходника

```
* CAPI3REF: Setting The Subtype Of An SQL Function
* METHOD: sqlite3_context
*
* The sqlite3_result_subtype(C,T) function causes the subtype of
* the result from the [application-defined SQL function] with
* [sqlite3_context] C to be the value T.  Only the lower 8 bits
* of the subtype T are preserved in current versions of SQLite;
* higher order bits are discarded.
* The number of subtype bytes preserved by SQLite might increase
* in future releases of SQLite.
```

<a id="sym-634136"></a>

## sqlite3_create_collation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6076 · prototype

```
SQLITE_API int sqlite3_create_collation(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Комментарий исходника

```
* CAPI3REF: Define New Collating Sequences
* METHOD: sqlite3
*
* ^These functions add, remove, or modify a [collation] associated
* with the [database connection] specified as the first argument.
*
* ^The name of the collation is a UTF-8 string
* for sqlite3_create_collation() and sqlite3_create_collation_v2()
* and a UTF-16 string in native byte order for sqlite3_create_collation16().
* ^Collation names that compare equal according to [sqlite3_strnicmp()] are
* considered to be the same name.
*
* ^(The third argument (eTextRep) must be one of the constants:
* <ul>
* <li> [SQLITE_UTF8],
* <li> [SQLITE_UTF16LE],
* <li> [SQLITE_UTF16BE],
* <li> [SQLITE_UTF16], or
* <li> [SQLITE_UTF16_ALIGNED].
* </ul>)^
* ^The eTextRep argument determines the encoding of strings passed
* to the collating function callback, xCompare.
* ^The [SQLITE_UTF16] and [SQLITE_UTF16_ALIGNED] values for eTextRep
* force strings to be UTF16 with native byte order.
* ^The [SQLITE_UTF16_ALIGNED] value for eTextRep forces strings to begin
* on an even byte address.
*
* ^The fourth argument, pArg, is an application data pointer that is passed
* through as the first argument to the collating function callback.
*
* ^The fifth argument, xCompare, is a pointer to the collating function.
* ^Multiple collating functions can be registered using the same name but
* with different eTextRep parameters and SQLite will use whichever
* function requires the least amount of data transformation.
* ^If the xCompare argument is NULL then the collating function is
* deleted.  ^When all collating functions having the same name are deleted,
* that collation is no longer usable.
*
* ^The collating function callback is invoked with a copy of the pArg
* application data pointer and with two strings in the encoding specified
* by the eTextRep argument.  The two integer parameters to the collating
* function callback are the length of the two strings, in bytes. The collating
* function must return an integer that is negative, zero, or positive
* if the first string is less than, equal to, or greater than the second,
* respectively.  A collating function must always return the same answer
* given the same inputs.  If two or more collating functions are registered
* to the same collation name (using different eTextRep values) then all
* must give an equivalent answer when invoked with equivalent strings.
* The collating function must obey the following properties for all
* strings A, B, and C:
*
* <ol>
* <li> If A==B then B==A.
* <li> If A==B and B==C then A==C.
* <li> If A&lt;B THEN B&gt;A.
* <li> If A&lt;B and B&lt;C then A&lt;C.
* </ol>
*
* If a collating function fails any of the above constraints and that
* collating function is registered and used, then the behavior of SQLite
* is undefined.
*
* ^The sqlite3_create_collation_v2() works like sqlite3_create_collation()
* with the addition that the xDestroy callback is invoked on pArg when
* the collating function is deleted.
* ^Collating functions are deleted when they are overridden by later
* calls to the collation creation functions or when the
* [database connection] is closed using [sqlite3_close()].
*
* ^The xDestroy callback is <u>not</u> called if the
* sqlite3_create_collation_v2() function fails.  Applications that invoke
* sqlite3_create_collation_v2() with a non-NULL xDestroy argument should
* check the return code and dispose of the application data pointer
* themselves rather than expecting SQLite to deal with it for them.
* This is different from every other SQLite interface.  The inconsistency
* is unfortunate but cannot be changed without breaking backwards
* compatibility.
*
* See also:  [sqlite3_collation_needed()] and [sqlite3_collation_needed16()].
```

<a id="sym-634137"></a>

## sqlite3_create_collation_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6083 · prototype

```
SQLITE_API int sqlite3_create_collation_v2(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634138"></a>

## sqlite3_create_collation16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6091 · prototype

```
SQLITE_API int sqlite3_create_collation16(sqlite3 *,const void * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634139"></a>

## sqlite3_collation_needed

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6126 · prototype

```
SQLITE_API int sqlite3_collation_needed(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const char *))
```

Комментарий исходника

```
* CAPI3REF: Collation Needed Callbacks
* METHOD: sqlite3
*
* ^To avoid having to register all collation sequences before a database
* can be used, a single callback function may be registered with the
* [database connection] to be invoked whenever an undefined collation
* sequence is required.
*
* ^If the function is registered using the sqlite3_collation_needed() API,
* then it is passed the names of undefined collation sequences as strings
* encoded in UTF-8. ^If sqlite3_collation_needed16() is used,
* the names are passed as UTF-16 in machine native byte order.
* ^A call to either function replaces the existing collation-needed callback.
*
* ^(When the callback is invoked, the first argument passed is a copy
* of the second argument to sqlite3_collation_needed() or
* sqlite3_collation_needed16().  The second argument is the database
* connection.  The third argument is one of [SQLITE_UTF8], [SQLITE_UTF16BE],
* or [SQLITE_UTF16LE], indicating the most desirable form of the collation
* sequence function required.  The fourth parameter is the name of the
* required collation sequence.)^
*
* The callback function should register the desired collation using
* [sqlite3_create_collation()], [sqlite3_create_collation16()], or
* [sqlite3_create_collation_v2()].
```

<a id="sym-634140"></a>

## sqlite3_collation_needed16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6131 · prototype

```
SQLITE_API int sqlite3_collation_needed16(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634141"></a>

## sqlite3_activate_cerod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6142 · prototype

```
SQLITE_API void sqlite3_activate_cerod(const char * zPassPhrase)
```

Комментарий исходника

```
* Specify the activation key for a CEROD database.  Unless
* activated, none of the CEROD routines will work.
```

<a id="sym-634142"></a>

## sqlite3_sleep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6164 · prototype

```
SQLITE_API int sqlite3_sleep(int)
```

Комментарий исходника

```
* CAPI3REF: Suspend Execution For A Short Time
*
* The sqlite3_sleep() function causes the current thread to suspend execution
* for at least a number of milliseconds specified in its parameter.
*
* If the operating system does not support sleep requests with
* millisecond time resolution, then the time will be rounded up to
* the nearest second. The number of milliseconds of sleep actually
* requested from the operating system is returned.
*
* ^SQLite implements this interface by calling the xSleep()
* method of the default [sqlite3_vfs] object.  If the xSleep() method
* of the default VFS is not implemented correctly, or not implemented at
* all, then the behavior of sqlite3_sleep() may deviate from the description
* in the previous paragraphs.
```

<a id="sym-634143"></a>

## sqlite3_win32_set_directory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6280 · prototype

```
SQLITE_API int sqlite3_win32_set_directory(unsigned long type,void * zValue)
```

Комментарий исходника

```
* CAPI3REF: Win32 Specific Interface
*
* These interfaces are available only on Windows.  The
* [sqlite3_win32_set_directory] interface is used to set the value associated
* with the [sqlite3_temp_directory] or [sqlite3_data_directory] variable, to
* zValue, depending on the value of the type parameter.  The zValue parameter
* should be NULL to cause the previous value to be freed via [sqlite3_free];
* a non-NULL value will be copied into memory obtained from [sqlite3_malloc]
* prior to being used.  The [sqlite3_win32_set_directory] interface returns
* [SQLITE_OK] to indicate success, [SQLITE_ERROR] if the type is unsupported,
* or [SQLITE_NOMEM] if memory could not be allocated.  The value of the
* [sqlite3_data_directory] variable is intended to act as a replacement for
* the current directory on the sub-platforms of Win32 where that concept is
* not present, e.g. WinRT and UWP.  The [sqlite3_win32_set_directory8] and
* [sqlite3_win32_set_directory16] interfaces behave exactly the same as the
* sqlite3_win32_set_directory interface except the string parameter must be
* UTF-8 or UTF-16, respectively.
```

<a id="sym-634144"></a>

## sqlite3_win32_set_directory8

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6284 · prototype

```
SQLITE_API int sqlite3_win32_set_directory8(unsigned long type,const char * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-634145"></a>

## sqlite3_win32_set_directory16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6285 · prototype

```
SQLITE_API int sqlite3_win32_set_directory16(unsigned long type,const void * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-634146"></a>

## sqlite3_get_autocommit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6318 · prototype

```
SQLITE_API int sqlite3_get_autocommit(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Test For Auto-Commit Mode
* KEYWORDS: {autocommit mode}
* METHOD: sqlite3
*
* ^The sqlite3_get_autocommit() interface returns non-zero or
* zero if the given database connection is or is not in autocommit mode,
* respectively.  ^Autocommit mode is on by default.
* ^Autocommit mode is disabled by a [BEGIN] statement.
* ^Autocommit mode is re-enabled by a [COMMIT] or [ROLLBACK].
*
* If certain kinds of errors occur on a statement within a multi-statement
* transaction (errors including [SQLITE_FULL], [SQLITE_IOERR],
* [SQLITE_NOMEM], [SQLITE_BUSY], and [SQLITE_INTERRUPT]) then the
* transaction might be rolled back automatically.  The only way to
* find out whether SQLite automatically rolled back the transaction after
* an error is to use this function.
*
* If another thread changes the autocommit status of the database
* connection while this routine is running, then the return value
* is undefined.
```

<a id="sym-634147"></a>

## sqlite3_db_handle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6331 · prototype

```
SQLITE_API sqlite3 * sqlite3_db_handle(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Find The Database Handle Of A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_db_handle interface returns the [database connection] handle
* to which a [prepared statement] belongs.  ^The [database connection]
* returned by sqlite3_db_handle is the same [database connection]
* that was the first argument
* to the [sqlite3_prepare_v2()] call (or its variants) that was used to
* create the statement in the first place.
```

<a id="sym-634148"></a>

## sqlite3_db_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6353 · prototype

```
SQLITE_API const char * sqlite3_db_name(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Return The Schema Name For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_name(D,N) interface returns a pointer to the schema name
* for the N-th database on database connection D, or a NULL pointer of N is
* out of range.  An N value of 0 means the main database file.  An N of 1 is
* the "temp" schema.  Larger values of N correspond to various ATTACH-ed
* databases.
*
* Space to hold the string that is returned by sqlite3_db_name() is managed
* by SQLite itself.  The string might be deallocated by any operation that
* changes the schema, including [ATTACH] or [DETACH] or calls to
* [sqlite3_serialize()] or [sqlite3_deserialize()], even operations that
* occur on a different thread.  Applications that need to
* remember the string long-term should make their own copy.  Applications that
* are accessing the same database connection simultaneously on multiple
* threads should mutex-protect calls to this API and should make their own
* private copy of the result prior to releasing the mutex.
```

<a id="sym-634149"></a>

## sqlite3_db_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6385 · prototype

```
SQLITE_API sqlite3_filename sqlite3_db_filename(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Return The Filename For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_filename(D,N) interface returns a pointer to the filename
* associated with database N of connection D.
* ^If there is no attached database N on the database
* connection D, or if database N is a temporary or in-memory database, then
* this function will return either a NULL pointer or an empty string.
*
* ^The string value returned by this routine is owned and managed by
* the database connection.  ^The value will be valid until the database N
* is [DETACH]-ed or until the database connection closes.
*
* ^The filename returned by this function is the output of the
* xFullPathname method of the [VFS].  ^In other words, the filename
* will be an absolute pathname, even if the filename used
* to open the database originally was a URI or relative pathname.
*
* If the filename pointer returned by this routine is not NULL, then it
* can be used as the filename input parameter to these routines:
* <ul>
* <li> [sqlite3_uri_parameter()]
* <li> [sqlite3_uri_boolean()]
* <li> [sqlite3_uri_int64()]
* <li> [sqlite3_filename_database()]
* <li> [sqlite3_filename_journal()]
* <li> [sqlite3_filename_wal()]
* </ul>
```

<a id="sym-634150"></a>

## sqlite3_db_readonly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6395 · prototype

```
SQLITE_API int sqlite3_db_readonly(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Determine if a database is read-only
* METHOD: sqlite3
*
* ^The sqlite3_db_readonly(D,N) interface returns 1 if the database N
* of connection D is read-only, 0 if it is read/write, or -1 if N is not
* the name of a database on connection D.
```

<a id="sym-634151"></a>

## sqlite3_txn_state

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6413 · prototype

```
SQLITE_API int sqlite3_txn_state(sqlite3 *,const char * zSchema)
```

Комментарий исходника

```
* CAPI3REF: Determine the transaction state of a database
* METHOD: sqlite3
*
* ^The sqlite3_txn_state(D,S) interface returns the current
* [transaction state] of schema S in database connection D.  ^If S is NULL,
* then the highest transaction state of any schema on database connection D
* is returned.  Transaction states are (in order of lowest to highest):
* <ol>
* <li value="0"> SQLITE_TXN_NONE
* <li value="1"> SQLITE_TXN_READ
* <li value="2"> SQLITE_TXN_WRITE
* </ol>
* ^If the S argument to sqlite3_txn_state(D,S) is not the name of
* a valid schema, then -1 is returned.
```

<a id="sym-634152"></a>

## sqlite3_next_stmt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6462 · prototype

```
SQLITE_API sqlite3_stmt * sqlite3_next_stmt(sqlite3 * pDb,sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Find the next prepared statement
* METHOD: sqlite3
*
* ^This interface returns a pointer to the next [prepared statement] after
* pStmt associated with the [database connection] pDb.  ^If pStmt is NULL
* then this interface returns a pointer to the first prepared statement
* associated with the database connection pDb.  ^If no prepared statement
* satisfies the conditions of this routine, it returns NULL.
*
* The [database connection] pointer D in a call to
* [sqlite3_next_stmt(D,S)] must refer to an open database
* connection and in particular must not be a NULL pointer.
```

<a id="sym-634153"></a>

## sqlite3_commit_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6511 · prototype

```
SQLITE_API void * sqlite3_commit_hook(sqlite3 *,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Commit And Rollback Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_commit_hook() interface registers a callback
* function to be invoked whenever a transaction is [COMMIT | committed].
* ^Any callback set by a previous call to sqlite3_commit_hook()
* for the same database connection is overridden.
* ^The sqlite3_rollback_hook() interface registers a callback
* function to be invoked whenever a transaction is [ROLLBACK | rolled back].
* ^Any callback set by a previous call to sqlite3_rollback_hook()
* for the same database connection is overridden.
* ^The pArg argument is passed through to the callback.
* ^If the callback on a commit hook function returns non-zero,
* then the commit is converted into a rollback.
*
* ^The sqlite3_commit_hook(D,C,P) and sqlite3_rollback_hook(D,C,P) functions
* return the P argument from the previous call of the same function
* on the same [database connection] D, or NULL for
* the first call for each function on D.
*
* The commit and rollback hook callbacks are not reentrant.
* The callback implementation must not do anything that will modify
* the database connection that invoked the callback.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the commit
* or rollback hook in the first place.
* Note that running any other SQL statements, including SELECT statements,
* or merely calling [sqlite3_prepare_v2()] and [sqlite3_step()] will modify
* the database connections for the meaning of "modify" in this paragraph.
*
* ^Registering a NULL function disables the callback.
*
* ^When the commit hook callback routine returns zero, the [COMMIT]
* operation is allowed to continue normally.  ^If the commit hook
* returns non-zero, then the [COMMIT] is converted into a [ROLLBACK].
* ^The rollback hook is invoked on a rollback that results from a commit
* hook returning non-zero, just as it would be with any other rollback.
*
* ^For the purposes of this API, a transaction is said to have been
* rolled back if an explicit "ROLLBACK" statement is executed, or
* an error or constraint causes an implicit rollback to occur.
* ^The rollback callback is not invoked if a transaction is
* automatically rolled back because the database connection is closed.
*
* See also the [sqlite3_update_hook()] interface.
```

<a id="sym-634154"></a>

## sqlite3_rollback_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6512 · prototype

```
SQLITE_API void * sqlite3_rollback_hook(sqlite3 *,void (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634155"></a>

## sqlite3_autovacuum_pages

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6572 · prototype

```
SQLITE_API int sqlite3_autovacuum_pages(sqlite3 * db,unsigned int (*)(void *,const char *,unsigned int,unsigned int,unsigned int),void *,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Autovacuum Compaction Amount Callback
* METHOD: sqlite3
*
* ^The sqlite3_autovacuum_pages(D,C,P,X) interface registers a callback
* function C that is invoked prior to each autovacuum of the database
* file.  ^The callback is passed a copy of the generic data pointer (P),
* the schema-name of the attached database that is being autovacuumed,
* the size of the database file in pages, the number of free pages,
* and the number of bytes per page, respectively.  The callback should
* return the number of free pages that should be removed by the
* autovacuum.  ^If the callback returns zero, then no autovacuum happens.
* ^If the value returned is greater than or equal to the number of
* free pages, then a complete autovacuum happens.
*
* <p>^If there are multiple ATTACH-ed database files that are being
* modified as part of a transaction commit, then the autovacuum pages
* callback is invoked separately for each file.
*
* <p><b>The callback is not reentrant.</b> The callback function should
* not attempt to invoke any other SQLite interface.  If it does, bad
* things may happen, including segmentation faults and corrupt database
* files.  The callback function should be a simple function that
* does some arithmetic on its input parameters and returns a result.
*
* ^The X parameter to sqlite3_autovacuum_pages(D,C,P,X) is an optional
* destructor for the P parameter.  ^If X is not NULL, then X(P) is
* invoked whenever the database connection closes or when the callback
* is overwritten by another invocation of sqlite3_autovacuum_pages().
*
* <p>^There is only one autovacuum pages callback per database connection.
* ^Each call to the sqlite3_autovacuum_pages() interface overrides all
* previous invocations for that database connection.  ^If the callback
* argument (C) to sqlite3_autovacuum_pages(D,C,P,X) is a NULL pointer,
* then the autovacuum steps callback is cancelled.  The return value
* from sqlite3_autovacuum_pages() is normally SQLITE_OK, but might
* be some other error code if something goes wrong.  The current
* implementation will only return SQLITE_OK or SQLITE_MISUSE, but other
* return codes might be added in future releases.
*
* <p>If no autovacuum pages callback is specified (the usual case) or
* a NULL pointer is provided for the callback,
* then the default behavior is to vacuum all free pages.  So, in other
* words, the default behavior is the same as if the callback function
* were something like this:
*
* <blockquote><pre>
* &nbsp;   unsigned int demonstration_autovac_pages_callback(
* &nbsp;     void *pClientData,
* &nbsp;     const char *zSchema,
* &nbsp;     unsigned int nDbPage,
* &nbsp;     unsigned int nFreePage,
* &nbsp;     unsigned int nBytePerPage
* &nbsp;   ){
* &nbsp;     return nFreePage;
* &nbsp;   }
* </pre></blockquote>
```

<a id="sym-634156"></a>

## sqlite3_update_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6629 · prototype

```
SQLITE_API void * sqlite3_update_hook(sqlite3 *,void (*)(void *,int,char const *,char const *,sqlite3_int64),void *)
```

Комментарий исходника

```
* CAPI3REF: Data Change Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_update_hook() interface registers a callback function
* with the [database connection] identified by the first argument
* to be invoked whenever a row is updated, inserted or deleted in
* a [rowid table].
* ^Any callback set by a previous call to this function
* for the same database connection is overridden.
*
* ^The second argument is a pointer to the function to invoke when a
* row is updated, inserted or deleted in a rowid table.
* ^The first argument to the callback is a copy of the third argument
* to sqlite3_update_hook().
* ^The second callback argument is one of [SQLITE_INSERT], [SQLITE_DELETE],
* or [SQLITE_UPDATE], depending on the operation that caused the callback
* to be invoked.
* ^The third and fourth arguments to the callback contain pointers to the
* database and table name containing the affected row.
* ^The final callback parameter is the [rowid] of the row.
* ^In the case of an update, this is the [rowid] after the update takes place.
*
* ^(The update hook is not invoked when internal system tables are
* modified (i.e. sqlite_sequence).)^
* ^The update hook is not invoked when [WITHOUT ROWID] tables are modified.
*
* ^In the current implementation, the update hook
* is not invoked when conflicting rows are deleted because of an
* [ON CONFLICT | ON CONFLICT REPLACE] clause.  ^Nor is the update hook
* invoked when rows are deleted using the [truncate optimization].
* The exceptions defined in this paragraph might change in a future
* release of SQLite.
*
* The update hook implementation must not do anything that will modify
* the database connection that invoked the update hook.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the update hook.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^The sqlite3_update_hook(D,C,P) function
* returns the P argument from the previous call
* on the same [database connection] D, or NULL for
* the first call on D.
*
* See also the [sqlite3_commit_hook()], [sqlite3_rollback_hook()],
* and [sqlite3_preupdate_hook()] interfaces.
```

<a id="sym-634157"></a>

## sqlite3_enable_shared_cache

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6679 · prototype

```
SQLITE_API int sqlite3_enable_shared_cache(int)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Shared Pager Cache
*
* ^(This routine enables or disables the sharing of the database cache
* and schema data structures between [database connection | connections]
* to the same database. Sharing is enabled if the argument is true
* and disabled if the argument is false.)^
*
* This interface is omitted if SQLite is compiled with
* [-DSQLITE_OMIT_SHARED_CACHE].  The [-DSQLITE_OMIT_SHARED_CACHE]
* compile-time option is recommended because the
* [use of shared cache mode is discouraged].
*
* ^Cache sharing is enabled and disabled for an entire process.
* This is a change as of SQLite [version 3.5.0] ([dateof:3.5.0]).
* In prior versions of SQLite,
* sharing was enabled or disabled for each thread separately.
*
* ^(The cache sharing mode set by this interface effects all subsequent
* calls to [sqlite3_open()], [sqlite3_open_v2()], and [sqlite3_open16()].
* Existing database connections continue to use the sharing mode
* that was in effect at the time they were opened.)^
*
* ^(This routine returns [SQLITE_OK] if shared cache was enabled or disabled
* successfully.  An [error code] is returned otherwise.)^
*
* ^Shared cache is disabled by default. It is recommended that it stay
* that way.  In other words, do not use this routine.  This interface
* continues to be provided for historical compatibility, but its use is
* discouraged.  Any use of shared cache is discouraged.  If shared cache
* must be used, it is recommended that shared cache only be enabled for
* individual database connections using the [sqlite3_open_v2()] interface
* with the [SQLITE_OPEN_SHAREDCACHE] flag.
*
* Note: This method is disabled on MacOS X 10.7 and iOS version 5.0
* and will always return SQLITE_MISUSE. On those systems,
* shared cache mode should be enabled per-database connection via
* [sqlite3_open_v2()] with [SQLITE_OPEN_SHAREDCACHE].
*
* This interface is threadsafe on processors where writing a
* 32-bit integer is atomic.
*
* See Also:  [SQLite Shared-Cache Mode]
```

<a id="sym-634158"></a>

## sqlite3_release_memory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6695 · prototype

```
SQLITE_API int sqlite3_release_memory(int)
```

Комментарий исходника

```
* CAPI3REF: Attempt To Free Heap Memory
*
* ^The sqlite3_release_memory() interface attempts to free N bytes
* of heap memory by deallocating non-essential memory allocations
* held by the database library.   Memory used to cache database
* pages to improve performance is an example of non-essential memory.
* ^sqlite3_release_memory() returns the number of bytes actually freed,
* which might be more or less than the amount requested.
* ^The sqlite3_release_memory() routine is a no-op returning zero
* if SQLite is not compiled with [SQLITE_ENABLE_MEMORY_MANAGEMENT].
*
* See also: [sqlite3_db_release_memory()]
```

<a id="sym-634159"></a>

## sqlite3_db_release_memory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6709 · prototype

```
SQLITE_API int sqlite3_db_release_memory(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Free Memory Used By A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_release_memory(D) interface attempts to free as much heap
* memory as possible from database connection D. Unlike the
* [sqlite3_release_memory()] interface, this interface is in effect even
* when the [SQLITE_ENABLE_MEMORY_MANAGEMENT] compile-time option is
* omitted.
*
* See also: [sqlite3_release_memory()]
```

<a id="sym-634160"></a>

## sqlite3_soft_heap_limit64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6775 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_soft_heap_limit64(sqlite3_int64 N)
```

Комментарий исходника

```
* CAPI3REF: Impose A Limit On Heap Size
*
* These interfaces impose limits on the amount of heap memory that will be
* by all database connections within a single process.
*
* ^The sqlite3_soft_heap_limit64() interface sets and/or queries the
* soft limit on the amount of heap memory that may be allocated by SQLite.
* ^SQLite strives to keep heap memory utilization below the soft heap
* limit by reducing the number of pages held in the page cache
* as heap memory usages approaches the limit.
* ^The soft heap limit is "soft" because even though SQLite strives to stay
* below the limit, it will exceed the limit rather than generate
* an [SQLITE_NOMEM] error.  In other words, the soft heap limit
* is advisory only.
*
* ^The sqlite3_hard_heap_limit64(N) interface sets a hard upper bound of
* N bytes on the amount of memory that will be allocated.  ^The
* sqlite3_hard_heap_limit64(N) interface is similar to
* sqlite3_soft_heap_limit64(N) except that memory allocations will fail
* when the hard heap limit is reached.
*
* ^The return value from both sqlite3_soft_heap_limit64() and
* sqlite3_hard_heap_limit64() is the size of
* the heap limit prior to the call, or negative in the case of an
* error.  ^If the argument N is negative
* then no change is made to the heap limit.  Hence, the current
* size of heap limits can be determined by invoking
* sqlite3_soft_heap_limit64(-1) or sqlite3_hard_heap_limit(-1).
*
* ^Setting the heap limits to zero disables the heap limiter mechanism.
*
* ^The soft heap limit may not be greater than the hard heap limit.
* ^If the hard heap limit is enabled and if sqlite3_soft_heap_limit(N)
* is invoked with a value of N that is greater than the hard heap limit,
* the soft heap limit is set to the value of the hard heap limit.
* ^The soft heap limit is automatically enabled whenever the hard heap
* limit is enabled. ^When sqlite3_hard_heap_limit64(N) is invoked and
* the soft heap limit is outside the range of 1..N, then the soft heap
* limit is set to N.  ^Invoking sqlite3_soft_heap_limit64(0) when the
* hard heap limit is enabled makes the soft heap limit equal to the
* hard heap limit.
*
* The memory allocation limits can also be adjusted using
* [PRAGMA soft_heap_limit] and [PRAGMA hard_heap_limit].
*
* ^(The heap limits are not enforced in the current implementation
* if one or more of following conditions are true:
*
* <ul>
* <li> The limit value is set to zero.
* <li> Memory accounting is disabled using a combination of the
*      [sqlite3_config]([SQLITE_CONFIG_MEMSTATUS],...) start-time option and
*      the [SQLITE_DEFAULT_MEMSTATUS] compile-time option.
* <li> An alternative page cache implementation is specified using
*      [sqlite3_config]([SQLITE_CONFIG_PCACHE2],...).
* <li> The page cache allocates from its own memory pool supplied
*      by [sqlite3_config]([SQLITE_CONFIG_PAGECACHE],...) rather than
*      from the heap.
* </ul>)^
*
* The circumstances under which SQLite will enforce the heap limits may
* changes in future releases of SQLite.
```

<a id="sym-634161"></a>

## sqlite3_hard_heap_limit64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6776 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_hard_heap_limit64(sqlite3_int64 N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634162"></a>

## sqlite3_soft_heap_limit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6787 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_soft_heap_limit(int N)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Soft Heap Limit Interface
* DEPRECATED
*
* This is a deprecated version of the [sqlite3_soft_heap_limit64()]
* interface.  This routine is provided for historical compatibility
* only.  All new applications should use the
* [sqlite3_soft_heap_limit64()] interface rather than this one.
```

<a id="sym-634163"></a>

## sqlite3_table_column_metadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6859 · prototype

```
SQLITE_API int sqlite3_table_column_metadata(sqlite3 * db,const char * zDbName,const char * zTableName,const char * zColumnName,char const ** pzDataType,char const ** pzCollSeq,int * pNotNull,int * pPrimaryKey,int * pAutoinc)
```

Комментарий исходника

```
* CAPI3REF: Extract Metadata About A Column Of A Table
* METHOD: sqlite3
*
* ^(The sqlite3_table_column_metadata(X,D,T,C,....) routine returns
* information about column C of table T in database D
* on [database connection] X.)^  ^The sqlite3_table_column_metadata()
* interface returns SQLITE_OK and fills in the non-NULL pointers in
* the final five arguments with appropriate values if the specified
* column exists.  ^The sqlite3_table_column_metadata() interface returns
* SQLITE_ERROR if the specified column does not exist.
* ^If the column-name parameter to sqlite3_table_column_metadata() is a
* NULL pointer, then this routine simply checks for the existence of the
* table and returns SQLITE_OK if the table exists and SQLITE_ERROR if it
* does not.  If the table name parameter T in a call to
* sqlite3_table_column_metadata(X,D,T,C,...) is NULL then the result is
* undefined behavior.
*
* ^The column is identified by the second, third and fourth parameters to
* this function. ^(The second parameter is either the name of the database
* (i.e. "main", "temp", or an attached database) containing the specified
* table or NULL.)^ ^If it is NULL, then all attached databases are searched
* for the table using the same algorithm used by the database engine to
* resolve unqualified table references.
*
* ^The third and fourth parameters to this function are the table and column
* name of the desired column, respectively.
*
* ^Metadata is returned by writing to the memory locations passed as the 5th
* and subsequent parameters to this function. ^Any of these arguments may be
* NULL, in which case the corresponding element of metadata is omitted.
*
* ^(<blockquote>
* <table border="1">
* <tr><th> Parameter <th> Output<br>Type <th>  Description
*
* <tr><td> 5th <td> const char* <td> Data type
* <tr><td> 6th <td> const char* <td> Name of default collation sequence
* <tr><td> 7th <td> int         <td> True if column has a NOT NULL constraint
* <tr><td> 8th <td> int         <td> True if column is part of the PRIMARY KEY
* <tr><td> 9th <td> int         <td> True if column is [AUTOINCREMENT]
* </table>
* </blockquote>)^
*
* ^The memory pointed to by the character pointers returned for the
* declaration type and collation sequence is valid until the next
* call to any SQLite API function.
*
* ^If the specified table is actually a view, an [error code] is returned.
*
* ^If the specified column is "rowid", "oid" or "_rowid_" and the table
* is not a [WITHOUT ROWID] table and an
* [INTEGER PRIMARY KEY] column has been explicitly declared, then the output
* parameters are set for the explicitly declared column. ^(If there is no
* [INTEGER PRIMARY KEY] column, then the outputs
* for the [rowid] are set as follows:
*
* <pre>
*     data type: "INTEGER"
*     collation sequence: "BINARY"
*     not null: 0
*     primary key: 1
*     auto increment: 0
* </pre>)^
*
* ^This function causes all database schemas to be read from disk and
* parsed, if that has not already been done, and returns an error if
* any errors are encountered while loading the schema.
```

<a id="sym-634164"></a>

## sqlite3_load_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6915 · prototype

```
SQLITE_API int sqlite3_load_extension(sqlite3 * db,const char * zFile,const char * zProc,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load An Extension
* METHOD: sqlite3
*
* ^This interface loads an SQLite extension library from the named file.
*
* ^The sqlite3_load_extension() interface attempts to load an
* [SQLite extension] library contained in the file zFile.  If
* the file cannot be loaded directly, attempts are made to load
* with various operating-system specific extensions added.
* So for example, if "samplelib" cannot be loaded, then names like
* "samplelib.so" or "samplelib.dylib" or "samplelib.dll" might
* be tried also.
*
* ^The entry point is zProc.
* ^(zProc may be 0, in which case SQLite will try to come up with an
* entry point name on its own.  It first tries "sqlite3_extension_init".
* If that does not work, it constructs a name "sqlite3_X_init" where the
* X is consists of the lower-case equivalent of all ASCII alphabetic
* characters in the filename from the last "/" to the first following
* "." and omitting any initial "lib".)^
* ^The sqlite3_load_extension() interface returns
* [SQLITE_OK] on success and [SQLITE_ERROR] if something goes wrong.
* ^If an error occurs and pzErrMsg is not 0, then the
* [sqlite3_load_extension()] interface shall attempt to
* fill *pzErrMsg with error message text stored in memory
* obtained from [sqlite3_malloc()]. The calling function
* should free this memory by calling [sqlite3_free()].
*
* ^Extension loading must be enabled using
* [sqlite3_enable_load_extension()] or
* [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],1,NULL)
* prior to calling this API,
* otherwise an error will be returned.
*
* <b>Security warning:</b> It is recommended that the
* [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method be used to enable only this
* interface.  The use of the [sqlite3_enable_load_extension()] interface
* should be avoided.  This will keep the SQL function [load_extension()]
* disabled and prevent SQL injections from giving attackers
* access to extension loading capabilities.
*
* See also the [load_extension() SQL function].
```

<a id="sym-634165"></a>

## sqlite3_enable_load_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6947 · prototype

```
SQLITE_API int sqlite3_enable_load_extension(sqlite3 * db,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extension Loading
* METHOD: sqlite3
*
* ^So as not to open security holes in older applications that are
* unprepared to deal with [extension loading], and as a means of disabling
* [extension loading] while evaluating user-entered SQL, the following API
* is provided to turn the [sqlite3_load_extension()] mechanism on and off.
*
* ^Extension loading is off by default.
* ^Call the sqlite3_enable_load_extension() routine with onoff==1
* to turn extension loading on and call it with onoff==0 to turn
* it back off again.
*
* ^This interface enables or disables both the C-API
* [sqlite3_load_extension()] and the SQL function [load_extension()].
* ^(Use [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],..)
* to enable or disable only the C-API.)^
*
* <b>Security warning:</b> It is recommended that extension loading
* be enabled using the [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method
* rather than this interface, so the [load_extension()] SQL function
* remains disabled. This will prevent SQL injections from giving attackers
* access to extension loading capabilities.
```

<a id="sym-634166"></a>

## sqlite3_auto_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6985 · prototype

```
SQLITE_API int sqlite3_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Automatically Load Statically Linked Extensions
*
* ^This interface causes the xEntryPoint() function to be invoked for
* each new [database connection] that is created.  The idea here is that
* xEntryPoint() is the entry point for a statically linked [SQLite extension]
* that is to be automatically loaded into all new database connections.
*
* ^(Even though the function prototype shows that xEntryPoint() takes
* no arguments and returns void, SQLite invokes xEntryPoint() with three
* arguments and expects an integer result as if the signature of the
* entry point where as follows:
*
* <blockquote><pre>
* &nbsp;  int xEntryPoint(
* &nbsp;    sqlite3 *db,
* &nbsp;    const char **pzErrMsg,
* &nbsp;    const struct sqlite3_api_routines *pThunk
* &nbsp;  );
* </pre></blockquote>)^
*
* If the xEntryPoint routine encounters an error, it should make *pzErrMsg
* point to an appropriate error message (obtained from [sqlite3_mprintf()])
* and return an appropriate [error code].  ^SQLite ensures that *pzErrMsg
* is NULL before calling the xEntryPoint().  ^SQLite will invoke
* [sqlite3_free()] on *pzErrMsg after xEntryPoint() returns.  ^If any
* xEntryPoint() returns an error, the [sqlite3_open()], [sqlite3_open16()],
* or [sqlite3_open_v2()] call that provoked the xEntryPoint() will fail.
*
* ^Calling sqlite3_auto_extension(X) with an entry point X that is already
* on the list of automatic extensions is a harmless no-op. ^No entry point
* will be called more than once for each database connection that is opened.
*
* See also: [sqlite3_reset_auto_extension()]
* and [sqlite3_cancel_auto_extension()]
```

<a id="sym-634167"></a>

## sqlite3_cancel_auto_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 6997 · prototype

```
SQLITE_API int sqlite3_cancel_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Cancel Automatic Extension Loading
*
* ^The [sqlite3_cancel_auto_extension(X)] interface unregisters the
* initialization routine X that was registered using a prior call to
* [sqlite3_auto_extension(X)].  ^The [sqlite3_cancel_auto_extension(X)]
* routine returns 1 if initialization routine X was successfully
* unregistered and it returns 0 if X was not on the list of initialization
* routines.
```

<a id="sym-634168"></a>

## sqlite3_reset_auto_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7005 · prototype

```
SQLITE_API void sqlite3_reset_auto_extension(void)
```

Комментарий исходника

```
* CAPI3REF: Reset Automatic Extension Loading
*
* ^This interface disables all automatic extensions previously
* registered using [sqlite3_auto_extension()].
```

<a id="sym-634169"></a>

## sqlite3_create_module

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7309 · prototype

```
SQLITE_API int sqlite3_create_module(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData)
```

Комментарий исходника

```
* CAPI3REF: Register A Virtual Table Implementation
* METHOD: sqlite3
*
* ^These routines are used to register a new [virtual table module] name.
* ^Module names must be registered before
* creating a new [virtual table] using the module and before using a
* preexisting [virtual table] for the module.
*
* ^The module name is registered on the [database connection] specified
* by the first parameter.  ^The name of the module is given by the
* second parameter.  ^The third parameter is a pointer to
* the implementation of the [virtual table module].   ^The fourth
* parameter is an arbitrary client data pointer that is passed through
* into the [xCreate] and [xConnect] methods of the virtual table module
* when a new virtual table is be being created or reinitialized.
*
* ^The sqlite3_create_module_v2() interface has a fifth parameter which
* is a pointer to a destructor for the pClientData.  ^SQLite will
* invoke the destructor function (if it is not NULL) when SQLite
* no longer needs the pClientData pointer.  ^The destructor will also
* be invoked if the call to sqlite3_create_module_v2() fails.
* ^The sqlite3_create_module()
* interface is equivalent to sqlite3_create_module_v2() with a NULL
* destructor.
*
* ^If the third parameter (the pointer to the sqlite3_module object) is
* NULL then no new module is created and any existing modules with the
* same name are dropped.
*
* See also: [sqlite3_drop_modules()]
```

<a id="sym-634170"></a>

## sqlite3_create_module_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7315 · prototype

```
SQLITE_API int sqlite3_create_module_v2(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData,void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634171"></a>

## sqlite3_drop_modules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7335 · prototype

```
SQLITE_API int sqlite3_drop_modules(sqlite3 * db,const char ** azKeep)
```

Комментарий исходника

```
* CAPI3REF: Remove Unnecessary Virtual Table Implementations
* METHOD: sqlite3
*
* ^The sqlite3_drop_modules(D,L) interface removes all virtual
* table modules from database connection D except those named on list L.
* The L parameter must be either NULL or a pointer to an array of pointers
* to strings where the array is terminated by a single NULL pointer.
* ^If the L parameter is NULL, then all virtual table modules are removed.
*
* See also: [sqlite3_create_module()]
```

<a id="sym-634172"></a>

## sqlite3_declare_vtab

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7395 · prototype

```
SQLITE_API int sqlite3_declare_vtab(sqlite3 *,const char * zSQL)
```

Комментарий исходника

```
* CAPI3REF: Declare The Schema Of A Virtual Table
*
* ^The [xCreate] and [xConnect] methods of a
* [virtual table module] call this interface
* to declare the format (the names and datatypes of the columns) of
* the virtual tables they implement.
```

<a id="sym-634173"></a>

## sqlite3_overload_function

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7414 · prototype

```
SQLITE_API int sqlite3_overload_function(sqlite3 *,const char * zFuncName,int nArg)
```

Комментарий исходника

```
* CAPI3REF: Overload A Function For A Virtual Table
* METHOD: sqlite3
*
* ^(Virtual tables can provide alternative implementations of functions
* using the [xFindFunction] method of the [virtual table module].
* But global versions of those functions
* must exist in order to be overloaded.)^
*
* ^(This API makes sure a global version of a function with a particular
* name and number of parameters exists.  If no such function exists
* before this API is called, a new function is created.)^  ^The implementation
* of the new function always causes an exception to be thrown.  So
* the new function is not good for anything by itself.  Its only
* purpose is to be a placeholder function that can be overloaded
* by a [virtual table].
```

<a id="sym-634174"></a>

## sqlite3_blob_open

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7523 · prototype

```
SQLITE_API int sqlite3_blob_open(sqlite3 *,const char * zDb,const char * zTable,const char * zColumn,sqlite3_int64 iRow,int flags,sqlite3_blob ** ppBlob)
```

Комментарий исходника

```
* CAPI3REF: Open A BLOB For Incremental I/O
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_blob
*
* ^(This interfaces opens a [BLOB handle | handle] to the BLOB located
* in row iRow, column zColumn, table zTable in database zDb;
* in other words, the same BLOB that would be selected by:
*
* <pre>
*     SELECT zColumn FROM zDb.zTable WHERE [rowid] = iRow;
* </pre>)^
*
* ^(Parameter zDb is not the filename that contains the database, but
* rather the symbolic name of the database. For attached databases, this is
* the name that appears after the AS keyword in the [ATTACH] statement.
* For the main database file, the database name is "main". For TEMP
* tables, the database name is "temp".)^
*
* ^If the flags parameter is non-zero, then the BLOB is opened for read
* and write access. ^If the flags parameter is zero, the BLOB is opened for
* read-only access.
*
* ^(On success, [SQLITE_OK] is returned and the new [BLOB handle] is stored
* in *ppBlob. Otherwise an [error code] is returned and, unless the error
* code is SQLITE_MISUSE, *ppBlob is set to NULL.)^ ^This means that, provided
* the API is not misused, it is always safe to call [sqlite3_blob_close()]
* on *ppBlob after this function it returns.
*
* This function fails with SQLITE_ERROR if any of the following are true:
* <ul>
*   <li> ^(Database zDb does not exist)^,
*   <li> ^(Table zTable does not exist within database zDb)^,
*   <li> ^(Table zTable is a WITHOUT ROWID table)^,
*   <li> ^(Column zColumn does not exist)^,
*   <li> ^(Row iRow is not present in the table)^,
*   <li> ^(The specified column of row iRow contains a value that is not
*         a TEXT or BLOB value)^,
*   <li> ^(Column zColumn is part of an index, PRIMARY KEY or UNIQUE
*         constraint and the blob is being opened for read/write access)^,
*   <li> ^([foreign key constraints | Foreign key constraints] are enabled,
*         column zColumn is part of a [child key] definition and the blob is
*         being opened for read/write access)^.
* </ul>
*
* ^Unless it returns SQLITE_MISUSE, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* A BLOB referenced by sqlite3_blob_open() may be read using the
* [sqlite3_blob_read()] interface and modified by using
* [sqlite3_blob_write()].  The [BLOB handle] can be moved to a
* different row of the same table using the [sqlite3_blob_reopen()]
* interface.  However, the column, table, or database of a [BLOB handle]
* cannot be changed after the [BLOB handle] is opened.
*
* ^(If the row that a BLOB handle points to is modified by an
* [UPDATE], [DELETE], or by [ON CONFLICT] side-effects
* then the BLOB handle is marked as "expired".
* This is true if any column of the row is changed, even a column
* other than the one the BLOB handle is open on.)^
* ^Calls to [sqlite3_blob_read()] and [sqlite3_blob_write()] for
* an expired BLOB handle fail with a return code of [SQLITE_ABORT].
* ^(Changes written into a BLOB prior to the BLOB expiring are not
* rolled back by the expiration of the BLOB.  Such changes will eventually
* commit if the transaction continues to completion.)^
*
* ^Use the [sqlite3_blob_bytes()] interface to determine the size of
* the opened blob.  ^The size of a blob may not be changed by this
* interface.  Use the [UPDATE] SQL command to change the size of a
* blob.
*
* ^The [sqlite3_bind_zeroblob()] and [sqlite3_result_zeroblob()] interfaces
* and the built-in [zeroblob] SQL function may be used to create a
* zero-filled blob to read or write using the incremental-blob interface.
*
* To avoid a resource leak, every open [BLOB handle] should eventually
* be released by a call to [sqlite3_blob_close()].
*
* See also: [sqlite3_blob_close()],
* [sqlite3_blob_reopen()], [sqlite3_blob_read()],
* [sqlite3_blob_bytes()], [sqlite3_blob_write()].
```

<a id="sym-634175"></a>

## sqlite3_blob_reopen

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7556 · prototype

```
SQLITE_API int sqlite3_blob_reopen(sqlite3_blob *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Move a BLOB Handle to a New Row
* METHOD: sqlite3_blob
*
* ^This function is used to move an existing [BLOB handle] so that it points
* to a different row of the same database table. ^The new row is identified
* by the rowid value passed as the second argument. Only the row can be
* changed. ^The database, table and column on which the blob handle is open
* remain the same. Moving an existing [BLOB handle] to a new row is
* faster than closing the existing handle and opening a new one.
*
* ^(The new row must meet the same criteria as for [sqlite3_blob_open()] -
* it must exist and there must be either a blob or text value stored in
* the nominated column.)^ ^If the new row is not present in the table, or if
* it does not contain a blob or text value, or if another error occurs, an
* SQLite error code is returned and the blob handle is considered aborted.
* ^All subsequent calls to [sqlite3_blob_read()], [sqlite3_blob_write()] or
* [sqlite3_blob_reopen()] on an aborted blob handle immediately return
* SQLITE_ABORT. ^Calling [sqlite3_blob_bytes()] on an aborted blob handle
* always returns zero.
*
* ^This function sets the database handle error code and message.
```

<a id="sym-634176"></a>

## sqlite3_blob_close

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7579 · prototype

```
SQLITE_API int sqlite3_blob_close(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Close A BLOB Handle
* DESTRUCTOR: sqlite3_blob
*
* ^This function closes an open [BLOB handle]. ^(The BLOB handle is closed
* unconditionally.  Even if this routine returns an error code, the
* handle is still closed.)^
*
* ^If the blob handle being closed was opened for read-write access, and if
* the database is in auto-commit mode and there are no other open read-write
* blob handles or active write statements, the current transaction is
* committed. ^If an error occurs while committing the transaction, an error
* code is returned and the transaction rolled back.
*
* Calling this function with an argument that is not a NULL pointer or an
* open blob handle results in undefined behaviour. ^Calling this routine
* with a null pointer (such as would be returned by a failed call to
* [sqlite3_blob_open()]) is a harmless no-op. ^Otherwise, if this function
* is passed a valid open blob handle, the values returned by the
* sqlite3_errcode() and sqlite3_errmsg() functions are set before returning.
```

<a id="sym-634177"></a>

## sqlite3_blob_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7595 · prototype

```
SQLITE_API int sqlite3_blob_bytes(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Return The Size Of An Open BLOB
* METHOD: sqlite3_blob
*
* ^Returns the size in bytes of the BLOB accessible via the
* successfully opened [BLOB handle] in its only argument.  ^The
* incremental blob I/O routines can only read or overwriting existing
* blob content; they cannot change the size of a blob.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
```

<a id="sym-634178"></a>

## sqlite3_blob_read

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7624 · prototype

```
SQLITE_API int sqlite3_blob_read(sqlite3_blob *,void * Z,int N,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Read Data From A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to read data from an open [BLOB handle] into a
* caller-supplied buffer. N bytes of data are copied into buffer Z
* from the open BLOB, starting at offset iOffset.)^
*
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is read.  ^If N or iOffset is
* less than zero, [SQLITE_ERROR] is returned and no data is read.
* ^The size of the blob (and hence the maximum value of N+iOffset)
* can be determined using the [sqlite3_blob_bytes()] interface.
*
* ^An attempt to read from an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].
*
* ^(On success, sqlite3_blob_read() returns SQLITE_OK.
* Otherwise, an [error code] or an [extended error code] is returned.)^
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_write()].
```

<a id="sym-634179"></a>

## sqlite3_blob_write

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7666 · prototype

```
SQLITE_API int sqlite3_blob_write(sqlite3_blob *,const void * z,int n,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Write Data Into A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to write data into an open [BLOB handle] from a
* caller-supplied buffer. N bytes of data are copied from the buffer Z
* into the open BLOB, starting at offset iOffset.)^
*
* ^(On success, sqlite3_blob_write() returns SQLITE_OK.
* Otherwise, an  [error code] or an [extended error code] is returned.)^
* ^Unless SQLITE_MISUSE is returned, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* ^If the [BLOB handle] passed as the first argument was not opened for
* writing (the flags parameter to [sqlite3_blob_open()] was zero),
* this function returns [SQLITE_READONLY].
*
* This function may only modify the contents of the BLOB; it is
* not possible to increase the size of a BLOB using this API.
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is written. The size of the
* BLOB (and hence the maximum value of N+iOffset) can be determined
* using the [sqlite3_blob_bytes()] interface. ^If N or iOffset are less
* than zero [SQLITE_ERROR] is returned and no data is written.
*
* ^An attempt to write to an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].  ^Writes to the BLOB that occurred
* before the [BLOB handle] expired are not rolled back by the
* expiration of the handle, though of course those changes might
* have been overwritten by the statement that expired the BLOB handle
* or by other independent statements.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_read()].
```

<a id="sym-634180"></a>

## sqlite3_vfs_find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7697 · prototype

```
SQLITE_API sqlite3_vfs * sqlite3_vfs_find(const char * zVfsName)
```

Комментарий исходника

```
* CAPI3REF: Virtual File System Objects
*
* A virtual filesystem (VFS) is an [sqlite3_vfs] object
* that SQLite uses to interact
* with the underlying operating system.  Most SQLite builds come with a
* single default VFS that is appropriate for the host computer.
* New VFSes can be registered and existing VFSes can be unregistered.
* The following interfaces are provided.
*
* ^The sqlite3_vfs_find() interface returns a pointer to a VFS given its name.
* ^Names are case sensitive.
* ^Names are zero-terminated UTF-8 strings.
* ^If there is no match, a NULL pointer is returned.
* ^If zVfsName is NULL then the default VFS is returned.
*
* ^New VFSes are registered with sqlite3_vfs_register().
* ^Each new VFS becomes the default VFS if the makeDflt flag is set.
* ^The same VFS can be registered multiple times without injury.
* ^To make an existing VFS into the default VFS, register it again
* with the makeDflt flag set.  If two different VFSes with the
* same name are registered, the behavior is undefined.  If a
* VFS is registered with a name that is NULL or an empty string,
* then the behavior is undefined.
*
* ^Unregister a VFS with the sqlite3_vfs_unregister() interface.
* ^(If the default VFS is unregistered, another VFS is chosen as
* the default.  The choice for the new VFS is arbitrary.)^
```

<a id="sym-634181"></a>

## sqlite3_vfs_register

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7698 · prototype

```
SQLITE_API int sqlite3_vfs_register(sqlite3_vfs *,int makeDflt)
```

Реализация для этой записи пока не установлена.

<a id="sym-634182"></a>

## sqlite3_vfs_unregister

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7699 · prototype

```
SQLITE_API int sqlite3_vfs_unregister(sqlite3_vfs *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634183"></a>

## sqlite3_mutex_alloc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7815 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_mutex_alloc(int)
```

[Одноимённые определения макроса](macros.md#macro-2351)

Комментарий исходника

```
* CAPI3REF: Mutexes
*
* The SQLite core uses these routines for thread
* synchronization. Though they are intended for internal
* use by SQLite, code that links against SQLite is
* permitted to use any of these routines.
*
* The SQLite source code contains multiple implementations
* of these mutex routines.  An appropriate implementation
* is selected automatically at compile-time.  The following
* implementations are available in the SQLite core:
*
* <ul>
* <li>   SQLITE_MUTEX_PTHREADS
* <li>   SQLITE_MUTEX_W32
* <li>   SQLITE_MUTEX_NOOP
* </ul>
*
* The SQLITE_MUTEX_NOOP implementation is a set of routines
* that does no real locking and is appropriate for use in
* a single-threaded application.  The SQLITE_MUTEX_PTHREADS and
* SQLITE_MUTEX_W32 implementations are appropriate for use on Unix
* and Windows.
*
* If SQLite is compiled with the SQLITE_MUTEX_APPDEF preprocessor
* macro defined (with "-DSQLITE_MUTEX_APPDEF=1"), then no mutex
* implementation is included with the library. In this case the
* application must supply a custom mutex implementation using the
* [SQLITE_CONFIG_MUTEX] option of the sqlite3_config() function
* before calling sqlite3_initialize() or any other public sqlite3_
* function that calls sqlite3_initialize().
*
* ^The sqlite3_mutex_alloc() routine allocates a new
* mutex and returns a pointer to it. ^The sqlite3_mutex_alloc()
* routine returns NULL if it is unable to allocate the requested
* mutex.  The argument to sqlite3_mutex_alloc() must one of these
* integer constants:
*
* <ul>
* <li>  SQLITE_MUTEX_FAST
* <li>  SQLITE_MUTEX_RECURSIVE
* <li>  SQLITE_MUTEX_STATIC_MAIN
* <li>  SQLITE_MUTEX_STATIC_MEM
* <li>  SQLITE_MUTEX_STATIC_OPEN
* <li>  SQLITE_MUTEX_STATIC_PRNG
* <li>  SQLITE_MUTEX_STATIC_LRU
* <li>  SQLITE_MUTEX_STATIC_PMEM
* <li>  SQLITE_MUTEX_STATIC_APP1
* <li>  SQLITE_MUTEX_STATIC_APP2
* <li>  SQLITE_MUTEX_STATIC_APP3
* <li>  SQLITE_MUTEX_STATIC_VFS1
* <li>  SQLITE_MUTEX_STATIC_VFS2
* <li>  SQLITE_MUTEX_STATIC_VFS3
* </ul>
*
* ^The first two constants (SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE)
* cause sqlite3_mutex_alloc() to create
* a new mutex.  ^The new mutex is recursive when SQLITE_MUTEX_RECURSIVE
* is used but not necessarily so when SQLITE_MUTEX_FAST is used.
* The mutex implementation does not need to make a distinction
* between SQLITE_MUTEX_RECURSIVE and SQLITE_MUTEX_FAST if it does
* not want to.  SQLite will only request a recursive mutex in
* cases where it really needs one.  If a faster non-recursive mutex
* implementation is available on the host platform, the mutex subsystem
* might return such a mutex in response to SQLITE_MUTEX_FAST.
*
* ^The other allowed parameters to sqlite3_mutex_alloc() (anything other
* than SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE) each return
* a pointer to a static preexisting mutex.  ^Nine static mutexes are
* used by the current version of SQLite.  Future versions of SQLite
* may add additional static mutexes.  Static mutexes are for internal
* use by SQLite only.  Applications that use SQLite mutexes should
* use only the dynamic mutexes returned by SQLITE_MUTEX_FAST or
* SQLITE_MUTEX_RECURSIVE.
*
* ^Note that if one of the dynamic mutex parameters (SQLITE_MUTEX_FAST
* or SQLITE_MUTEX_RECURSIVE) is used then sqlite3_mutex_alloc()
* returns a different mutex on every call.  ^For the static
* mutex types, the same mutex is returned on every call that has
* the same type number.
*
* ^The sqlite3_mutex_free() routine deallocates a previously
* allocated dynamic mutex.  Attempting to deallocate a static
* mutex results in undefined behavior.
*
* ^The sqlite3_mutex_enter() and sqlite3_mutex_try() routines attempt
* to enter a mutex.  ^If another thread is already within the mutex,
* sqlite3_mutex_enter() will block and sqlite3_mutex_try() will return
* SQLITE_BUSY.  ^The sqlite3_mutex_try() interface returns [SQLITE_OK]
* upon successful entry.  ^(Mutexes created using
* SQLITE_MUTEX_RECURSIVE can be entered multiple times by the same thread.
* In such cases, the
* mutex must be exited an equal number of times before another thread
* can enter.)^  If the same thread tries to enter any mutex other
* than an SQLITE_MUTEX_RECURSIVE more than once, the behavior is undefined.
*
* ^(Some systems (for example, Windows 95) do not support the operation
* implemented by sqlite3_mutex_try().  On those systems, sqlite3_mutex_try()
* will always return SQLITE_BUSY. The SQLite core only ever uses
* sqlite3_mutex_try() as an optimization so this is acceptable
* behavior.)^
*
* ^The sqlite3_mutex_leave() routine exits a mutex that was
* previously entered by the same thread.   The behavior
* is undefined if the mutex is not currently entered by the
* calling thread or is not currently allocated.
*
* ^If the argument to sqlite3_mutex_enter(), sqlite3_mutex_try(), or
* sqlite3_mutex_leave() is a NULL pointer, then all three routines
* behave as no-ops.
*
* See also: [sqlite3_mutex_held()] and [sqlite3_mutex_notheld()].
```

<a id="sym-634184"></a>

## sqlite3_mutex_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7816 · prototype

```
SQLITE_API void sqlite3_mutex_free(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2353)

<a id="sym-634185"></a>

## sqlite3_mutex_enter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7817 · prototype

```
SQLITE_API void sqlite3_mutex_enter(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2352)

<a id="sym-634186"></a>

## sqlite3_mutex_try

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7818 · prototype

```
SQLITE_API int sqlite3_mutex_try(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2357)

<a id="sym-634187"></a>

## sqlite3_mutex_leave

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7819 · prototype

```
SQLITE_API void sqlite3_mutex_leave(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2355)

<a id="sym-634188"></a>

## sqlite3_mutex_held

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7929 · prototype

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2354)

<a id="sym-634189"></a>

## sqlite3_mutex_notheld

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7930 · prototype

```
SQLITE_API int sqlite3_mutex_notheld(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2356)

<a id="sym-634190"></a>

## sqlite3_db_mutex

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 7974 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_db_mutex(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Retrieve the mutex for a database connection
* METHOD: sqlite3
*
* ^This interface returns a pointer the [sqlite3_mutex] object that
* serializes access to the [database connection] given in the argument
* when the [threading mode] is Serialized.
* ^If the [threading mode] is Single-thread or Multi-thread then this
* routine returns a NULL pointer.
```

<a id="sym-634191"></a>

## sqlite3_file_control

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8017 · prototype

```
SQLITE_API int sqlite3_file_control(sqlite3 *,const char * zDbName,int op,void *)
```

Комментарий исходника

```
* CAPI3REF: Low-Level Control Of Database Files
* METHOD: sqlite3
* KEYWORDS: {file control}
*
* ^The [sqlite3_file_control()] interface makes a direct call to the
* xFileControl method for the [sqlite3_io_methods] object associated
* with a particular database identified by the second argument. ^The
* name of the database is "main" for the main database or "temp" for the
* TEMP database, or the name that appears after the AS keyword for
* databases that are added using the [ATTACH] SQL command.
* ^A NULL pointer can be used in place of "main" to refer to the
* main database file.
* ^The third and fourth parameters to this routine
* are passed directly through to the second and third parameters of
* the xFileControl method.  ^The return value of the xFileControl
* method becomes the return value of this routine.
*
* A few opcodes for [sqlite3_file_control()] are handled directly
* by the SQLite core and never invoke the
* sqlite3_io_methods.xFileControl method.
* ^The [SQLITE_FCNTL_FILE_POINTER] value for the op parameter causes
* a pointer to the underlying [sqlite3_file] object to be written into
* the space pointed to by the 4th parameter.  The
* [SQLITE_FCNTL_JOURNAL_POINTER] works similarly except that it returns
* the [sqlite3_file] object associated with the journal file instead of
* the main database.  The [SQLITE_FCNTL_VFS_POINTER] opcode returns
* a pointer to the underlying [sqlite3_vfs] object for the file.
* The [SQLITE_FCNTL_DATA_VERSION] returns the data version counter
* from the pager.
*
* ^If the second parameter (zDbName) does not match the name of any
* open database file, then SQLITE_ERROR is returned.  ^This error
* code is not remembered and will not be recalled by [sqlite3_errcode()]
* or [sqlite3_errmsg()].  The underlying xFileControl method might
* also return SQLITE_ERROR.  There is no way to distinguish between
* an incorrect zDbName and an SQLITE_ERROR return from the underlying
* xFileControl method.
*
* See also: [file control opcodes]
```

<a id="sym-634192"></a>

## sqlite3_test_control

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8036 · prototype

```
SQLITE_API int sqlite3_test_control(int op,...)
```

Комментарий исходника

```
* CAPI3REF: Testing Interface
*
* ^The sqlite3_test_control() interface is used to read out internal
* state of SQLite and to inject faults into SQLite for testing
* purposes.  ^The first parameter is an operation code that determines
* the number, meaning, and operation of all subsequent parameters.
*
* This interface is not for use by applications.  It exists solely
* for verifying the correct operation of the SQLite library.  Depending
* on how the SQLite library is compiled, this interface might not exist.
*
* The details of the operation codes, their meanings, the parameters
* they take, and what they do are all subject to change without notice.
* Unlike most of the SQLite API, this function is not guaranteed to
* operate consistently from one release to the next.
```

<a id="sym-634193"></a>

## sqlite3_keyword_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8130 · prototype

```
SQLITE_API int sqlite3_keyword_count(void)
```

Комментарий исходника

```
* CAPI3REF: SQL Keyword Checking
*
* These routines provide access to the set of SQL language keywords
* recognized by SQLite.  Applications can uses these routines to determine
* whether or not a specific identifier needs to be escaped (for example,
* by enclosing in double-quotes) so as not to confuse the parser.
*
* The sqlite3_keyword_count() interface returns the number of distinct
* keywords understood by SQLite.
*
* The sqlite3_keyword_name(N,Z,L) interface finds the N-th keyword and
* makes *Z point to that keyword expressed as UTF8 and writes the number
* of bytes in the keyword into *L.  The string that *Z points to is not
* zero-terminated.  The sqlite3_keyword_name(N,Z,L) routine returns
* SQLITE_OK if N is within bounds and SQLITE_ERROR if not. If either Z
* or L are NULL or invalid pointers then calls to
* sqlite3_keyword_name(N,Z,L) result in undefined behavior.
*
* The sqlite3_keyword_check(Z,L) interface checks to see whether or not
* the L-byte UTF8 identifier that Z points to is a keyword, returning non-zero
* if it is and zero if not.
*
* The parser used by SQLite is forgiving.  It is often possible to use
* a keyword as an identifier as long as such use does not result in a
* parsing ambiguity.  For example, the statement
* "CREATE TABLE BEGIN(REPLACE,PRAGMA,END);" is accepted by SQLite, and
* creates a new table named "BEGIN" with three columns named
* "REPLACE", "PRAGMA", and "END".  Nevertheless, best practice is to avoid
* using keywords as identifiers.  Common techniques used to avoid keyword
* name collisions include:
* <ul>
* <li> Put all identifier names inside double-quotes.  This is the official
*      SQL way to escape identifier names.
* <li> Put identifier names inside &#91;...&#93;.  This is not standard SQL,
*      but it is what SQL Server does and so lots of programmers use this
*      technique.
* <li> Begin every identifier with the letter "Z" as no SQL keywords start
*      with "Z".
* <li> Include a digit somewhere in every identifier name.
* </ul>
*
* Note that the number of keywords understood by SQLite can depend on
* compile-time options.  For example, "VACUUM" is not a keyword if
* SQLite is compiled with the [-DSQLITE_OMIT_VACUUM] option.  Also,
* new keywords may be added to future releases of SQLite.
```

<a id="sym-634194"></a>

## sqlite3_keyword_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8131 · prototype

```
SQLITE_API int sqlite3_keyword_name(int,const char **,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634195"></a>

## sqlite3_keyword_check

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8132 · prototype

```
SQLITE_API int sqlite3_keyword_check(const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634196"></a>

## sqlite3_str_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8177 · prototype

```
SQLITE_API sqlite3_str * sqlite3_str_new(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Create A New Dynamic String Object
* CONSTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_new(D)] interface allocates and initializes
* a new [sqlite3_str] object.  To avoid memory leaks, the object returned by
* [sqlite3_str_new()] must be freed by a subsequent call to
* [sqlite3_str_finish(X)].
*
* ^The [sqlite3_str_new(D)] interface always returns a pointer to a
* valid [sqlite3_str] object, though in the event of an out-of-memory
* error the returned object might be a special singleton that will
* silently reject new text, always return SQLITE_NOMEM from
* [sqlite3_str_errcode()], always return 0 for
* [sqlite3_str_length()], and always return NULL from
* [sqlite3_str_finish(X)].  It is always safe to use the value
* returned by [sqlite3_str_new(D)] as the sqlite3_str parameter
* to any of the other [sqlite3_str] methods.
*
* The D parameter to [sqlite3_str_new(D)] may be NULL.  If the
* D parameter in [sqlite3_str_new(D)] is not NULL, then the maximum
* length of the string contained in the [sqlite3_str] object will be
* the value set for [sqlite3_limit](D,[SQLITE_LIMIT_LENGTH]) instead
* of [SQLITE_MAX_LENGTH].
```

<a id="sym-634197"></a>

## sqlite3_str_finish

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8192 · prototype

```
SQLITE_API char * sqlite3_str_finish(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Dynamic String
* DESTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_finish(X)] interface destroys the sqlite3_str object X
* and returns a pointer to a memory buffer obtained from [sqlite3_malloc64()]
* that contains the constructed string.  The calling application should
* pass the returned value to [sqlite3_free()] to avoid a memory leak.
* ^The [sqlite3_str_finish(X)] interface may return a NULL pointer if any
* errors were encountered during construction of the string.  ^The
* [sqlite3_str_finish(X)] interface will also return a NULL pointer if the
* string in [sqlite3_str] object X is zero bytes long.
```

<a id="sym-634198"></a>

## sqlite3_str_appendf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8226 · prototype

```
SQLITE_API void sqlite3_str_appendf(sqlite3_str *,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Add Content To A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces add content to an sqlite3_str object previously obtained
* from [sqlite3_str_new()].
*
* ^The [sqlite3_str_appendf(X,F,...)] and
* [sqlite3_str_vappendf(X,F,V)] interfaces uses the [built-in printf]
* functionality of SQLite to append formatted text onto the end of
* [sqlite3_str] object X.
*
* ^The [sqlite3_str_append(X,S,N)] method appends exactly N bytes from string S
* onto the end of the [sqlite3_str] object X.  N must be non-negative.
* S must contain at least N non-zero bytes of content.  To append a
* zero-terminated string in its entirety, use the [sqlite3_str_appendall()]
* method instead.
*
* ^The [sqlite3_str_appendall(X,S)] method appends the complete content of
* zero-terminated string S onto the end of [sqlite3_str] object X.
*
* ^The [sqlite3_str_appendchar(X,N,C)] method appends N copies of the
* single-byte character C onto the end of [sqlite3_str] object X.
* ^This method can be used, for example, to add whitespace indentation.
*
* ^The [sqlite3_str_reset(X)] method resets the string under construction
* inside [sqlite3_str] object X back to zero bytes in length.
*
* These methods do not return a result code.  ^If an error occurs, that fact
* is recorded in the [sqlite3_str] object and can be recovered by a
* subsequent call to [sqlite3_str_errcode(X)].
```

<a id="sym-634199"></a>

## sqlite3_str_vappendf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8227 · prototype

```
SQLITE_API void sqlite3_str_vappendf(sqlite3_str *,const char * zFormat,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-634200"></a>

## sqlite3_str_append

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8228 · prototype

```
SQLITE_API void sqlite3_str_append(sqlite3_str *,const char * zIn,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634201"></a>

## sqlite3_str_appendall

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8229 · prototype

```
SQLITE_API void sqlite3_str_appendall(sqlite3_str *,const char * zIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-634202"></a>

## sqlite3_str_appendchar

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8230 · prototype

```
SQLITE_API void sqlite3_str_appendchar(sqlite3_str *,int N,char C)
```

Реализация для этой записи пока не установлена.

<a id="sym-634203"></a>

## sqlite3_str_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8231 · prototype

```
SQLITE_API void sqlite3_str_reset(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634204"></a>

## sqlite3_str_errcode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8262 · prototype

```
SQLITE_API int sqlite3_str_errcode(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Status Of A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces return the current status of an [sqlite3_str] object.
*
* ^If any prior errors have occurred while constructing the dynamic string
* in sqlite3_str X, then the [sqlite3_str_errcode(X)] method will return
* an appropriate error code.  ^The [sqlite3_str_errcode(X)] method returns
* [SQLITE_NOMEM] following any out-of-memory error, or
* [SQLITE_TOOBIG] if the size of the dynamic string exceeds
* [SQLITE_MAX_LENGTH], or [SQLITE_OK] if there have been no errors.
*
* ^The [sqlite3_str_length(X)] method returns the current length, in bytes,
* of the dynamic string under construction in [sqlite3_str] object X.
* ^The length returned by [sqlite3_str_length(X)] does not include the
* zero-termination byte.
*
* ^The [sqlite3_str_value(X)] method returns a pointer to the current
* content of the dynamic string under construction in X.  The value
* returned by [sqlite3_str_value(X)] is managed by the sqlite3_str object X
* and might be freed or altered by any subsequent method on the same
* [sqlite3_str] object.  Applications must not used the pointer returned
* [sqlite3_str_value(X)] after any subsequent method call on the same
* object.  ^Applications may change the content of the string returned
* by [sqlite3_str_value(X)] as long as they do not write into any bytes
* outside the range of 0 to [sqlite3_str_length(X)] and do not read or
* write any byte after any subsequent sqlite3_str method call.
```

<a id="sym-634205"></a>

## sqlite3_str_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8263 · prototype

```
SQLITE_API int sqlite3_str_length(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634206"></a>

## sqlite3_str_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8264 · prototype

```
SQLITE_API char * sqlite3_str_value(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634207"></a>

## sqlite3_status

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8292 · prototype

```
SQLITE_API int sqlite3_status(int op,int * pCurrent,int * pHighwater,int resetFlag)
```

Комментарий исходника

```
* CAPI3REF: SQLite Runtime Status
*
* ^These interfaces are used to retrieve runtime status information
* about the performance of SQLite, and optionally to reset various
* highwater marks.  ^The first argument is an integer code for
* the specific parameter to measure.  ^(Recognized integer codes
* are of the form [status parameters | SQLITE_STATUS_...].)^
* ^The current value of the parameter is returned into *pCurrent.
* ^The highest recorded value is returned in *pHighwater.  ^If the
* resetFlag is true, then the highest record value is reset after
* *pHighwater is written.  ^(Some parameters do not record the highest
* value.  For those parameters
* nothing is written into *pHighwater and the resetFlag is ignored.)^
* ^(Other parameters record only the highwater mark and not the current
* value.  For these latter parameters nothing is written into *pCurrent.)^
*
* ^The sqlite3_status() and sqlite3_status64() routines return
* SQLITE_OK on success and a non-zero [error code] on failure.
*
* If either the current value or the highwater mark is too large to
* be represented by a 32-bit integer, then the values returned by
* sqlite3_status() are undefined.
*
* See also: [sqlite3_db_status()]
```

<a id="sym-634208"></a>

## sqlite3_status64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8293 · prototype

```
SQLITE_API int sqlite3_status64(int op,sqlite3_int64 * pCurrent,sqlite3_int64 * pHighwater,int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-634209"></a>

## sqlite3_db_status

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8402 · prototype

```
SQLITE_API int sqlite3_db_status(sqlite3 *,int op,int * pCur,int * pHiwtr,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Database Connection Status
* METHOD: sqlite3
*
* ^This interface is used to retrieve runtime status information
* about a single [database connection].  ^The first argument is the
* database connection object to be interrogated.  ^The second argument
* is an integer constant, taken from the set of
* [SQLITE_DBSTATUS options], that
* determines the parameter to interrogate.  The set of
* [SQLITE_DBSTATUS options] is likely
* to grow in future releases of SQLite.
*
* ^The current value of the requested parameter is written into *pCur
* and the highest instantaneous value is written into *pHiwtr.  ^If
* the resetFlg is true, then the highest instantaneous value is
* reset back down to the current value.
*
* ^The sqlite3_db_status() routine returns SQLITE_OK on success and a
* non-zero [error code] on failure.
*
* See also: [sqlite3_status()] and [sqlite3_stmt_status()].
```

<a id="sym-634210"></a>

## sqlite3_stmt_status

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 8555 · prototype

```
SQLITE_API int sqlite3_stmt_status(sqlite3_stmt *,int op,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Status
* METHOD: sqlite3_stmt
*
* ^(Each prepared statement maintains various
* [SQLITE_STMTSTATUS counters] that measure the number
* of times it has performed specific operations.)^  These counters can
* be used to monitor the performance characteristics of the prepared
* statements.  For example, if the number of table steps greatly exceeds
* the number of table searches or result rows, that would tend to indicate
* that the prepared statement is using a full table scan rather than
* an index.
*
* ^(This interface is used to retrieve and reset counter values from
* a [prepared statement].  The first argument is the prepared statement
* object to be interrogated.  The second argument
* is an integer code for a specific [SQLITE_STMTSTATUS counter]
* to be interrogated.)^
* ^The current value of the requested counter is returned.
* ^If the resetFlg is true, then the counter is reset to zero after this
* interface call returns.
*
* See also: [sqlite3_status()] and [sqlite3_db_status()].
```

<a id="sym-634211"></a>

## sqlite3_backup_init

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9057 · prototype

```
SQLITE_API sqlite3_backup * sqlite3_backup_init(sqlite3 * pDest,const char * zDestName,sqlite3 * pSource,const char * zSourceName)
```

Комментарий исходника

```
**
** See Also: [Using the SQLite Online Backup API]
**
** ^SQLite holds a write transaction open on the destination database file
** for the duration of the backup operation.
** ^The source database is read-locked only while it is being read;
** it is not locked continuously for the entire backup operation.
** ^Thus, the backup may be performed on a live source database without
** preventing other database connections from
** reading or writing to the source database while the backup is underway.
**
** ^(To perform a backup operation:
**   <ol>
**     <li><b>sqlite3_backup_init()</b> is called once to initialize the
**         backup,
**     <li><b>sqlite3_backup_step()</b> is called one or more times to transfer
**         the data between the two databases, and finally
**     <li><b>sqlite3_backup_finish()</b> is called to release all resources
**         associated with the backup operation.
**   </ol>)^
** There should be exactly one call to sqlite3_backup_finish() for each
** successful call to sqlite3_backup_init().
**
** [[sqlite3_backup_init()]] <b>sqlite3_backup_init()</b>
**
** ^The D and N arguments to sqlite3_backup_init(D,N,S,M) are the
** [database connection] associated with the destination database
** and the database name, respectively.
** ^The database name is "main" for the main database, "temp" for the
** temporary database, or the name specified after the AS keyword in
** an [ATTACH] statement for an attached database.
** ^The S and M arguments passed to
** sqlite3_backup_init(D,N,S,M) identify the [database connection]
** and database name of the source database, respectively.
** ^The source and destination [database connections] (parameters S and D)
** must be different or else sqlite3_backup_init(D,N,S,M) will fail with
** an error.
**
** ^A call to sqlite3_backup_init() will fail, returning NULL, if
** there is already a read or read-write transaction open on the
** destination database.
**
** ^If an error occurs within sqlite3_backup_init(D,N,S,M), then NULL is
** returned and an error code and error message are stored in the
** destination [database connection] D.
** ^The error code and message for the failed call to sqlite3_backup_init()
** can be retrieved using the [sqlite3_errcode()], [sqlite3_errmsg()], and/or
** [sqlite3_errmsg16()] functions.
** ^A successful call to sqlite3_backup_init() returns a pointer to an
** [sqlite3_backup] object.
** ^The [sqlite3_backup] object may be used with the sqlite3_backup_step() and
** sqlite3_backup_finish() functions to perform the specified backup
** operation.
**
** [[sqlite3_backup_step()]] <b>sqlite3_backup_step()</b>
**
** ^Function sqlite3_backup_step(B,N) will copy up to N pages between
** the source and destination databases specified by [sqlite3_backup] object B.
** ^If N is negative, all remaining source pages are copied.
** ^If sqlite3_backup_step(B,N) successfully copies N pages and there
** are still more pages to be copied, then the function returns [SQLITE_OK].
** ^If sqlite3_backup_step(B,N) successfully finishes copying all pages
** from source to destination, then it returns [SQLITE_DONE].
** ^If an error occurs while running sqlite3_backup_step(B,N),
** then an [error code] is returned. ^As well as [SQLITE_OK] and
** [SQLITE_DONE], a call to sqlite3_backup_step() may return [SQLITE_READONLY],
** [SQLITE_NOMEM], [SQLITE_BUSY], [SQLITE_LOCKED], or an
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX] extended error code.
**
** ^(The sqlite3_backup_step() might return [SQLITE_READONLY] if
** <ol>
** <li> the destination database was opened read-only, or
** <li> the destination database is using write-ahead-log journaling
** and the destination and source page sizes differ, or
** <li> the destination database is an in-memory database and the
** destination and source page sizes differ.
** </ol>)^
**
** ^If sqlite3_backup_step() cannot obtain a required file-system lock, then
** the [sqlite3_busy_handler | busy-handler function]
** is invoked (if one is specified). ^If the
** busy-handler returns non-zero before the lock is available, then
** [SQLITE_BUSY] is returned to the caller. ^In this case the call to
** sqlite3_backup_step() can be retried later. ^If the source
** [database connection]
** is being used to write to the source database when sqlite3_backup_step()
** is called, then [SQLITE_LOCKED] is returned immediately. ^Again, in this
** case the call to sqlite3_backup_step() can be retried later on. ^(If
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX], [SQLITE_NOMEM], or
** [SQLITE_READONLY] is returned, then
** there is no point in retrying the call to sqlite3_backup_step(). These
** errors are considered fatal.)^  The application must accept
** that the backup operation has failed and pass the backup operation handle
** to the sqlite3_backup_finish() to release associated resources.
**
** ^The first call to sqlite3_backup_step() obtains an exclusive lock
** on the destination file. ^The exclusive lock is not released until either
** sqlite3_backup_finish() is called or the backup operation is complete
** and sqlite3_backup_step() returns [SQLITE_DONE].  ^Every call to
** sqlite3_backup_step() obtains a [shared lock] on the source database that
** lasts for the duration of the sqlite3_backup_step() call.
** ^Because the source database is not locked between calls to
** sqlite3_backup_step(), the source database may be modified mid-way
** through the backup process.  ^If the source database is modified by an
** external process or via a database connection other than the one being
** used by the backup operation, then the backup will be automatically
** restarted by the next call to sqlite3_backup_step(). ^If the source
** database is modified by the using the same database connection as is used
** by the backup operation, then the backup database is automatically
** updated at the same time.
**
** [[sqlite3_backup_finish()]] <b>sqlite3_backup_finish()</b>
**
** When sqlite3_backup_step() has returned [SQLITE_DONE], or when the
** application wishes to abandon the backup operation, the application
** should destroy the [sqlite3_backup] by passing it to sqlite3_backup_finish().
** ^The sqlite3_backup_finish() interfaces releases all
** resources associated with the [sqlite3_backup] object.
** ^If sqlite3_backup_step() has not yet returned [SQLITE_DONE], then any
** active write-transaction on the destination database is rolled back.
** The [sqlite3_backup] object is invalid
** and may not be used following a call to sqlite3_backup_finish().
**
** ^The value returned by sqlite3_backup_finish is [SQLITE_OK] if no
** sqlite3_backup_step() errors occurred, regardless or whether or not
** sqlite3_backup_step() completed.
** ^If an out-of-memory condition or IO error occurred during any prior
** sqlite3_backup_step() call on the same [sqlite3_backup] object, then
** sqlite3_backup_finish() returns the corresponding [error code].
**
** ^A return of [SQLITE_BUSY] or [SQLITE_LOCKED] from sqlite3_backup_step()
** is not a permanent error and does not affect the return value of
** sqlite3_backup_finish().
**
** [[sqlite3_backup_remaining()]] [[sqlite3_backup_pagecount()]]
** <b>sqlite3_backup_remaining() and sqlite3_backup_pagecount()</b>
**
** ^The sqlite3_backup_remaining() routine returns the number of pages still
** to be backed up at the conclusion of the most recent sqlite3_backup_step().
** ^The sqlite3_backup_pagecount() routine returns the total number of pages
** in the source database at the conclusion of the most recent
** sqlite3_backup_step().
** ^(The values returned by these functions are only updated by
** sqlite3_backup_step(). If the source database is modified in a way that
** changes the size of the source database or the number of pages remaining,
** those changes are not reflected in the output of sqlite3_backup_pagecount()
** and sqlite3_backup_remaining() until after the next
** sqlite3_backup_step().)^
**
** <b>Concurrent Usage of Database Handles</b>
**
** ^The source [database connection] may be used by the application for other
** purposes while a backup operation is underway or being initialized.
** ^If SQLite is compiled and configured to support threadsafe database
** connections, then the source database connection may be used concurrently
** from within other threads.
**
** However, the application must guarantee that the destination
** [database connection] is not passed to any other API (by any thread) after
** sqlite3_backup_init() is called and before the corresponding call to
** sqlite3_backup_finish().  SQLite does not currently check to see
** if the application incorrectly accesses the destination [database connection]
** and so no error code is reported, but the operations may malfunction
** nevertheless.  Use of the destination database connection while a
** backup is in progress might also cause a mutex deadlock.
**
** If running in [shared cache mode], the application must
** guarantee that the shared cache used by the destination database
** is not accessed while the backup is running. In practice this means
** that the application must guarantee that the disk file being
** backed up to is not accessed by any connection within the process,
** not just the specific connection that was passed to sqlite3_backup_init().
**
** The [sqlite3_backup] object itself is partially threadsafe. Multiple
** threads may safely make multiple concurrent calls to sqlite3_backup_step().
** However, the sqlite3_backup_remaining() and sqlite3_backup_pagecount()
** APIs are not strictly speaking threadsafe. If they are invoked at the
** same time as another thread is invoking sqlite3_backup_step() it is
** possible that they return invalid values.
*/
```

<a id="sym-634212"></a>

## sqlite3_backup_step

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9063 · prototype

```
SQLITE_API int sqlite3_backup_step(sqlite3_backup * p,int nPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-634213"></a>

## sqlite3_backup_finish

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9064 · prototype

```
SQLITE_API int sqlite3_backup_finish(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-634214"></a>

## sqlite3_backup_remaining

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9065 · prototype

```
SQLITE_API int sqlite3_backup_remaining(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-634215"></a>

## sqlite3_backup_pagecount

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9066 · prototype

```
SQLITE_API int sqlite3_backup_pagecount(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-634216"></a>

## sqlite3_unlock_notify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9183 · prototype

```
SQLITE_API int sqlite3_unlock_notify(sqlite3 * pBlocked,void (* xNotify)(void ** apArg,int nArg),void * pNotifyArg)
```

Комментарий исходника

```
* CAPI3REF: Unlock Notification
* METHOD: sqlite3
*
* ^When running in shared-cache mode, a database operation may fail with
* an [SQLITE_LOCKED] error if the required locks on the shared-cache or
* individual tables within the shared-cache cannot be obtained. See
* [SQLite Shared-Cache Mode] for a description of shared-cache locking.
* ^This API may be used to register a callback that SQLite will invoke
* when the connection currently holding the required lock relinquishes it.
* ^This API is only available if the library was compiled with the
* [SQLITE_ENABLE_UNLOCK_NOTIFY] C-preprocessor symbol defined.
*
* See Also: [Using the SQLite Unlock Notification Feature].
*
* ^Shared-cache locks are released when a database connection concludes
* its current transaction, either by committing it or rolling it back.
*
* ^When a connection (known as the blocked connection) fails to obtain a
* shared-cache lock and SQLITE_LOCKED is returned to the caller, the
* identity of the database connection (the blocking connection) that
* has locked the required resource is stored internally. ^After an
* application receives an SQLITE_LOCKED error, it may call the
* sqlite3_unlock_notify() method with the blocked connection handle as
* the first argument to register for a callback that will be invoked
* when the blocking connections current transaction is concluded. ^The
* callback is invoked from within the [sqlite3_step] or [sqlite3_close]
* call that concludes the blocking connection's transaction.
*
* ^(If sqlite3_unlock_notify() is called in a multi-threaded application,
* there is a chance that the blocking connection will have already
* concluded its transaction by the time sqlite3_unlock_notify() is invoked.
* If this happens, then the specified callback is invoked immediately,
* from within the call to sqlite3_unlock_notify().)^
*
* ^If the blocked connection is attempting to obtain a write-lock on a
* shared-cache table, and more than one other connection currently holds
* a read-lock on the same table, then SQLite arbitrarily selects one of
* the other connections to use as the blocking connection.
*
* ^(There may be at most one unlock-notify callback registered by a
* blocked connection. If sqlite3_unlock_notify() is called when the
* blocked connection already has a registered unlock-notify callback,
* then the new callback replaces the old.)^ ^If sqlite3_unlock_notify() is
* called with a NULL pointer as its second argument, then any existing
* unlock-notify callback is canceled. ^The blocked connections
* unlock-notify callback may also be canceled by closing the blocked
* connection using [sqlite3_close()].
*
* The unlock-notify callback is not reentrant. If an application invokes
* any sqlite3_xxx API functions from within an unlock-notify callback, a
* crash or deadlock may be the result.
*
* ^Unless deadlock is detected (see below), sqlite3_unlock_notify() always
* returns SQLITE_OK.
*
* <b>Callback Invocation Details</b>
*
* When an unlock-notify callback is registered, the application provides a
* single void* pointer that is passed to the callback when it is invoked.
* However, the signature of the callback function allows SQLite to pass
* it an array of void* context pointers. The first argument passed to
* an unlock-notify callback is a pointer to an array of void* pointers,
* and the second is the number of entries in the array.
*
* When a blocking connection's transaction is concluded, there may be
* more than one blocked connection that has registered for an unlock-notify
* callback. ^If two or more such blocked connections have specified the
* same callback function, then instead of invoking the callback function
* multiple times, it is invoked once with the set of void* context pointers
* specified by the blocked connections bundled together into an array.
* This gives the application an opportunity to prioritize any actions
* related to the set of unblocked database connections.
*
* <b>Deadlock Detection</b>
*
* Assuming that after registering for an unlock-notify callback a
* database waits for the callback to be issued before taking any further
* action (a reasonable assumption), then using this API may cause the
* application to deadlock. For example, if connection X is waiting for
* connection Y's transaction to be concluded, and similarly connection
* Y is waiting on connection X's transaction, then neither connection
* will proceed and the system may remain deadlocked indefinitely.
*
* To avoid this scenario, the sqlite3_unlock_notify() performs deadlock
* detection. ^If a given call to sqlite3_unlock_notify() would put the
* system in a deadlocked state, then SQLITE_LOCKED is returned and no
* unlock-notify callback is registered. The system is said to be in
* a deadlocked state if connection A has registered for an unlock-notify
* callback on the conclusion of connection B's transaction, and connection
* B has itself registered for an unlock-notify callback when connection
* A's transaction is concluded. ^Indirect deadlock is also detected, so
* the system is also considered to be deadlocked if connection B has
* registered for an unlock-notify callback on the conclusion of connection
* C's transaction, where connection C is waiting on connection A. ^Any
* number of levels of indirection are allowed.
*
* <b>The "DROP TABLE" Exception</b>
*
* When a call to [sqlite3_step()] returns SQLITE_LOCKED, it is almost
* always appropriate to call sqlite3_unlock_notify(). There is however,
* one exception. When executing a "DROP TABLE" or "DROP INDEX" statement,
* SQLite checks if there are any currently executing SELECT statements
* that belong to the same connection. If there are, SQLITE_LOCKED is
* returned. In this case there is no "blocking connection", so invoking
* sqlite3_unlock_notify() results in the unlock-notify callback being
* invoked immediately. If the application then re-attempts the "DROP TABLE"
* or "DROP INDEX" query, an infinite loop might be the result.
*
* One way around this problem is to check the extended error code returned
* by an sqlite3_step() call. ^(If there is a blocking connection, then the
* extended error code is set to SQLITE_LOCKED_SHAREDCACHE. Otherwise, in
* the special "DROP TABLE/INDEX" case, the extended error code is just
* SQLITE_LOCKED.)^
```

<a id="sym-634217"></a>

## sqlite3_stricmp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9198 · prototype

```
SQLITE_API int sqlite3_stricmp(const char *,const char *)
```

Комментарий исходника

```
* CAPI3REF: String Comparison
*
* ^The [sqlite3_stricmp()] and [sqlite3_strnicmp()] APIs allow applications
* and extensions to compare the contents of two buffers containing UTF-8
* strings in a case-independent fashion, using the same definition of "case
* independence" that SQLite uses internally when comparing identifiers.
```

<a id="sym-634218"></a>

## sqlite3_strnicmp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9199 · prototype

```
SQLITE_API int sqlite3_strnicmp(const char *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634219"></a>

## sqlite3_strglob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9216 · prototype

```
SQLITE_API int sqlite3_strglob(const char * zGlob,const char * zStr)
```

Комментарий исходника

```
* CAPI3REF: String Globbing

* ^The [sqlite3_strglob(P,X)] interface returns zero if and only if
* string X matches the [GLOB] pattern P.
* ^The definition of [GLOB] pattern matching used in
* [sqlite3_strglob(P,X)] is the same as for the "X GLOB P" operator in the
* SQL dialect understood by SQLite.  ^The [sqlite3_strglob(P,X)] function
* is case sensitive.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strlike()].
```

<a id="sym-634220"></a>

## sqlite3_strlike

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9239 · prototype

```
SQLITE_API int sqlite3_strlike(const char * zGlob,const char * zStr,unsigned int cEsc)
```

Комментарий исходника

```
* CAPI3REF: String LIKE Matching

* ^The [sqlite3_strlike(P,X,E)] interface returns zero if and only if
* string X matches the [LIKE] pattern P with escape character E.
* ^The definition of [LIKE] pattern matching used in
* [sqlite3_strlike(P,X,E)] is the same as for the "X LIKE P ESCAPE E"
* operator in the SQL dialect understood by SQLite.  ^For "X LIKE P" without
* the ESCAPE clause, set the E parameter of [sqlite3_strlike(P,X,E)] to 0.
* ^As with the LIKE operator, the [sqlite3_strlike(P,X,E)] function is case
* insensitive - equivalent upper and lower case ASCII characters match
* one another.
*
* ^The [sqlite3_strlike(P,X,E)] function matches Unicode characters, though
* only ASCII characters are case folded.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strglob()].
```

<a id="sym-634221"></a>

## sqlite3_log

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9262 · prototype

```
SQLITE_API void sqlite3_log(int iErrCode,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Error Logging Interface
*
* ^The [sqlite3_log()] interface writes a message into the [error log]
* established by the [SQLITE_CONFIG_LOG] option to [sqlite3_config()].
* ^If logging is enabled, the zFormat string and subsequent arguments are
* used with [sqlite3_snprintf()] to generate the final output string.
*
* The sqlite3_log() interface is intended for use by extensions such as
* virtual tables, collating functions, and SQL functions.  While there is
* nothing to prevent an application from calling sqlite3_log(), doing so
* is considered bad form.
*
* The zFormat string must not be NULL.
*
* To avoid deadlocks and other threading problems, the sqlite3_log() routine
* will not use dynamically allocated memory.  The log message is stored in
* a fixed-length buffer on the stack.  If the log message is longer than
* a few hundred characters, it will be truncated to the length of the
* buffer.
```

<a id="sym-634222"></a>

## sqlite3_wal_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9299 · prototype

```
SQLITE_API void * sqlite3_wal_hook(sqlite3 *,int (*)(void *,sqlite3 *,const char *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Write-Ahead Log Commit Hook
* METHOD: sqlite3
*
* ^The [sqlite3_wal_hook()] function is used to register a callback that
* is invoked each time data is committed to a database in wal mode.
*
* ^(The callback is invoked by SQLite after the commit has taken place and
* the associated write-lock on the database released)^, so the implementation
* may read, write or [checkpoint] the database as required.
*
* ^The first parameter passed to the callback function when it is invoked
* is a copy of the third parameter passed to sqlite3_wal_hook() when
* registering the callback. ^The second is a copy of the database handle.
* ^The third parameter is the name of the database that was written to -
* either "main" or the name of an [ATTACH]-ed database. ^The fourth parameter
* is the number of pages currently in the write-ahead log file,
* including those that were just committed.
*
* The callback function should normally return [SQLITE_OK].  ^If an error
* code is returned, that error will propagate back up through the
* SQLite code base to cause the statement that provoked the callback
* to report an error, though the commit will have still occurred. If the
* callback returns [SQLITE_ROW] or [SQLITE_DONE], or if it returns a value
* that does not correspond to any valid SQLite error code, the results
* are undefined.
*
* A single database handle may have at most a single write-ahead log callback
* registered at one time. ^Calling [sqlite3_wal_hook()] replaces any
* previously registered write-ahead log callback. ^The return value is
* a copy of the third parameter from the previous call, if any, or 0.
* ^Note that the [sqlite3_wal_autocheckpoint()] interface and the
* [wal_autocheckpoint pragma] both invoke [sqlite3_wal_hook()] and will
* overwrite any prior [sqlite3_wal_hook()] settings.
```

<a id="sym-634223"></a>

## sqlite3_wal_autocheckpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9334 · prototype

```
SQLITE_API int sqlite3_wal_autocheckpoint(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Configure an auto-checkpoint
* METHOD: sqlite3
*
* ^The [sqlite3_wal_autocheckpoint(D,N)] is a wrapper around
* [sqlite3_wal_hook()] that causes any database on [database connection] D
* to automatically [checkpoint]
* after committing a transaction if there are N or
* more frames in the [write-ahead log] file.  ^Passing zero or
* a negative value as the nFrame parameter disables automatic
* checkpoints entirely.
*
* ^The callback registered by this function replaces any existing callback
* registered using [sqlite3_wal_hook()].  ^Likewise, registering a callback
* using [sqlite3_wal_hook()] disables the automatic checkpoint mechanism
* configured by this function.
*
* ^The [wal_autocheckpoint pragma] can be used to invoke this interface
* from SQL.
*
* ^Checkpoints initiated by this mechanism are
* [sqlite3_wal_checkpoint_v2|PASSIVE].
*
* ^Every new [database connection] defaults to having the auto-checkpoint
* enabled with a threshold of 1000 or [SQLITE_DEFAULT_WAL_AUTOCHECKPOINT]
* pages.  The use of this interface
* is only necessary if the default setting is found to be suboptimal
* for a particular application.
```

<a id="sym-634224"></a>

## sqlite3_wal_checkpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9356 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint(D,X) is equivalent to
* [sqlite3_wal_checkpoint_v2](D,X,[SQLITE_CHECKPOINT_PASSIVE],0,0).)^
*
* In brief, sqlite3_wal_checkpoint(D,X) causes the content in the
* [write-ahead log] for database X on [database connection] D to be
* transferred into the database file and for the write-ahead log to
* be reset.  See the [checkpointing] documentation for addition
* information.
*
* This interface used to be the only way to cause a checkpoint to
* occur.  But then the newer and more powerful [sqlite3_wal_checkpoint_v2()]
* interface was added.  This interface is retained for backwards
* compatibility and as a convenience for applications that need to manually
* start a callback but which do not need the full power (and corresponding
* complication) of [sqlite3_wal_checkpoint_v2()].
```

<a id="sym-634225"></a>

## sqlite3_wal_checkpoint_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9450 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint_v2(sqlite3 * db,const char * zDb,int eMode,int * pnLog,int * pnCkpt)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint_v2(D,X,M,L,C) interface runs a checkpoint
* operation on database X of [database connection] D in mode M.  Status
* information is written back into integers pointed to by L and C.)^
* ^(The M parameter must be a valid [checkpoint mode]:)^
*
* <dl>
* <dt>SQLITE_CHECKPOINT_PASSIVE<dd>
*   ^Checkpoint as many frames as possible without waiting for any database
*   readers or writers to finish, then sync the database file if all frames
*   in the log were checkpointed. ^The [busy-handler callback]
*   is never invoked in the SQLITE_CHECKPOINT_PASSIVE mode.
*   ^On the other hand, passive mode might leave the checkpoint unfinished
*   if there are concurrent readers or writers.
*
* <dt>SQLITE_CHECKPOINT_FULL<dd>
*   ^This mode blocks (it invokes the
*   [sqlite3_busy_handler|busy-handler callback]) until there is no
*   database writer and all readers are reading from the most recent database
*   snapshot. ^It then checkpoints all frames in the log file and syncs the
*   database file. ^This mode blocks new database writers while it is pending,
*   but new database readers are allowed to continue unimpeded.
*
* <dt>SQLITE_CHECKPOINT_RESTART<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_FULL with the addition
*   that after checkpointing the log file it blocks (calls the
*   [busy-handler callback])
*   until all readers are reading from the database file only. ^This ensures
*   that the next writer will restart the log file from the beginning.
*   ^Like SQLITE_CHECKPOINT_FULL, this mode blocks new
*   database writer attempts while it is pending, but does not impede readers.
*
* <dt>SQLITE_CHECKPOINT_TRUNCATE<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_RESTART with the
*   addition that it also truncates the log file to zero bytes just prior
*   to a successful return.
* </dl>
*
* ^If pnLog is not NULL, then *pnLog is set to the total number of frames in
* the log file or to -1 if the checkpoint could not run because
* of an error or because the database is not in [WAL mode]. ^If pnCkpt is not
* NULL,then *pnCkpt is set to the total number of checkpointed frames in the
* log file (including any that were already checkpointed before the function
* was called) or to -1 if the checkpoint could not run due to an error or
* because the database is not in WAL mode. ^Note that upon successful
* completion of an SQLITE_CHECKPOINT_TRUNCATE, the log file will have been
* truncated to zero bytes and so both *pnLog and *pnCkpt will be set to zero.
*
* ^All calls obtain an exclusive "checkpoint" lock on the database file. ^If
* any other process is running a checkpoint operation at the same time, the
* lock cannot be obtained and SQLITE_BUSY is returned. ^Even if there is a
* busy-handler configured, it will not be invoked in this case.
*
* ^The SQLITE_CHECKPOINT_FULL, RESTART and TRUNCATE modes also obtain the
* exclusive "writer" lock on the database file. ^If the writer lock cannot be
* obtained immediately, and a busy-handler is configured, it is invoked and
* the writer lock retried until either the busy-handler returns 0 or the lock
* is successfully obtained. ^The busy-handler is also invoked while waiting for
* database readers as described above. ^If the busy-handler returns 0 before
* the writer lock is obtained or while waiting for database readers, the
* checkpoint operation proceeds from that point in the same way as
* SQLITE_CHECKPOINT_PASSIVE - checkpointing as many frames as possible
* without blocking any further. ^SQLITE_BUSY is returned in this case.
*
* ^If parameter zDb is NULL or points to a zero length string, then the
* specified operation is attempted on all WAL databases [attached] to
* [database connection] db.  In this case the
* values written to output parameters *pnLog and *pnCkpt are undefined. ^If
* an SQLITE_BUSY error is encountered when processing one or more of the
* attached WAL databases, the operation is still attempted on any remaining
* attached databases and SQLITE_BUSY is returned at the end. ^If any other
* error occurs while processing an attached database, processing is abandoned
* and the error code is returned to the caller immediately. ^If no error
* (SQLITE_BUSY or otherwise) is encountered while processing the attached
* databases, SQLITE_OK is returned.
*
* ^If database zDb is the name of an attached database that is not in WAL
* mode, SQLITE_OK is returned and both *pnLog and *pnCkpt set to -1. ^If
* zDb is not NULL (or a zero length string) and is not the name of any
* attached database, SQLITE_ERROR is returned to the caller.
*
* ^Unless it returns SQLITE_MISUSE,
* the sqlite3_wal_checkpoint_v2() interface
* sets the error information that is queried by
* [sqlite3_errcode()] and [sqlite3_errmsg()].
*
* ^The [PRAGMA wal_checkpoint] command can be used to invoke this interface
* from SQL.
```

<a id="sym-634226"></a>

## sqlite3_vtab_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9490 · prototype

```
SQLITE_API int sqlite3_vtab_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Virtual Table Interface Configuration
*
* This function may be called by either the [xConnect] or [xCreate] method
* of a [virtual table] implementation to configure
* various facets of the virtual table interface.
*
* If this interface is invoked outside the context of an xConnect or
* xCreate virtual table method then the behavior is undefined.
*
* In the call sqlite3_vtab_config(D,C,...) the D parameter is the
* [database connection] in which the virtual table is being created and
* which is passed in as the first argument to the [xConnect] or [xCreate]
* method that is invoking sqlite3_vtab_config().  The C parameter is one
* of the [virtual table configuration options].  The presence and meaning
* of parameters after C depend on which [virtual table configuration option]
* is used.
```

<a id="sym-634227"></a>

## sqlite3_vtab_on_conflict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9568 · prototype

```
SQLITE_API int sqlite3_vtab_on_conflict(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Determine The Virtual Table Conflict Policy
*
* This function may only be called from within a call to the [xUpdate] method
* of a [virtual table] implementation for an INSERT or UPDATE operation. ^The
* value returned is one of [SQLITE_ROLLBACK], [SQLITE_IGNORE], [SQLITE_FAIL],
* [SQLITE_ABORT], or [SQLITE_REPLACE], according to the [ON CONFLICT] mode
* of the SQL statement that triggered the call to the [xUpdate] method of the
* [virtual table].
```

<a id="sym-634228"></a>

## sqlite3_vtab_nochange

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9594 · prototype

```
SQLITE_API int sqlite3_vtab_nochange(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Determine If Virtual Table Column Access Is For UPDATE
*
* If the sqlite3_vtab_nochange(X) routine is called within the [xColumn]
* method of a [virtual table], then it might return true if the
* column is being fetched as part of an UPDATE operation during which the
* column value will not change.  The virtual table implementation can use
* this hint as permission to substitute a return value that is less
* expensive to compute and that the corresponding
* [xUpdate] method understands as a "no-change" value.
*
* If the [xColumn] method calls sqlite3_vtab_nochange() and finds that
* the column is not changed by the UPDATE statement, then the xColumn
* method can optionally return without setting a result, without calling
* any of the [sqlite3_result_int|sqlite3_result_xxxxx() interfaces].
* In that case, [sqlite3_value_nochange(X)] will return true for the
* same column in the [xUpdate] method.
*
* The sqlite3_vtab_nochange() routine is an optimization.  Virtual table
* implementations should continue to give a correct answer even if the
* sqlite3_vtab_nochange() interface were to always return false.  In the
* current implementation, the sqlite3_vtab_nochange() interface does always
* returns false for the enhanced [UPDATE FROM] statement.
```

<a id="sym-634229"></a>

## sqlite3_vtab_collation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9629 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL const char * sqlite3_vtab_collation(sqlite3_index_info *,int)
```

Комментарий исходника

```
* CAPI3REF: Determine The Collation For a Virtual Table Constraint
* METHOD: sqlite3_index_info
*
* This function may only be called from within a call to the [xBestIndex]
* method of a [virtual table].  This function returns a pointer to a string
* that is the name of the appropriate collation sequence to use for text
* comparisons on the constraint identified by its arguments.
*
* The first argument must be the pointer to the [sqlite3_index_info] object
* that is the first parameter to the xBestIndex() method. The second argument
* must be an index into the aConstraint[] array belonging to the
* sqlite3_index_info structure passed to xBestIndex.
*
* Important:
* The first parameter must be the same pointer that is passed into the
* xBestMethod() method.  The first parameter may not be a pointer to a
* different [sqlite3_index_info] object, even an exact copy.
*
* The return value is computed as follows:
*
* <ol>
* <li><p> If the constraint comes from a WHERE clause expression that contains
*         a [COLLATE operator], then the name of the collation specified by
*         that COLLATE operator is returned.
* <li><p> If there is no COLLATE operator, but the column that is the subject
*         of the constraint specifies an alternative collating sequence via
*         a [COLLATE clause] on the column definition within the CREATE TABLE
*         statement that was passed into [sqlite3_declare_vtab()], then the
*         name of that alternative collating sequence is returned.
* <li><p> Otherwise, "BINARY" is returned.
* </ol>
```

<a id="sym-634230"></a>

## sqlite3_vtab_distinct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9702 · prototype

```
SQLITE_API int sqlite3_vtab_distinct(sqlite3_index_info *)
```

Комментарий исходника

```
* CAPI3REF: Determine if a virtual table query is DISTINCT
* METHOD: sqlite3_index_info
*
* This API may only be used from within an [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this
* interface from outside of xBestIndex() is undefined and probably harmful.
*
* ^The sqlite3_vtab_distinct() interface returns an integer between 0 and
* 3.  The integer returned by sqlite3_vtab_distinct()
* gives the virtual table additional information about how the query
* planner wants the output to be ordered. As long as the virtual table
* can meet the ordering requirements of the query planner, it may set
* the "orderByConsumed" flag.
*
* <ol><li value="0"><p>
* ^If the sqlite3_vtab_distinct() interface returns 0, that means
* that the query planner needs the virtual table to return all rows in the
* sort order defined by the "nOrderBy" and "aOrderBy" fields of the
* [sqlite3_index_info] object.  This is the default expectation.  If the
* virtual table outputs all rows in sorted order, then it is always safe for
* the xBestIndex method to set the "orderByConsumed" flag, regardless of
* the return value from sqlite3_vtab_distinct().
* <li value="1"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 1, that means
* that the query planner does not need the rows to be returned in sorted order
* as long as all rows with the same values in all columns identified by the
* "aOrderBy" field are adjacent.)^  This mode is used when the query planner
* is doing a GROUP BY.
* <li value="2"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 2, that means
* that the query planner does not need the rows returned in any particular
* order, as long as rows with the same values in all "aOrderBy" columns
* are adjacent.)^  ^(Furthermore, only a single row for each particular
* combination of values in the columns identified by the "aOrderBy" field
* needs to be returned.)^  ^It is always ok for two or more rows with the same
* values in all "aOrderBy" columns to be returned, as long as all such rows
* are adjacent.  ^The virtual table may, if it chooses, omit extra rows
* that have the same value for all columns identified by "aOrderBy".
* ^However omitting the extra rows is optional.
* This mode is used for a DISTINCT query.
* <li value="3"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 3, that means
* that the query planner needs only distinct rows but it does need the
* rows to be sorted.)^ ^The virtual table implementation is free to omit
* rows that are identical in all aOrderBy columns, if it wants to, but
* it is not required to omit any rows.  This mode is used for queries
* that have both DISTINCT and ORDER BY clauses.
* </ol>
*
* ^For the purposes of comparing virtual table output values to see if the
* values are same value for sorting purposes, two NULL values are considered
* to be the same.  In other words, the comparison operator is "IS"
* (or "IS NOT DISTINCT FROM") and not "==".
*
* If a virtual table implementation is unable to meet the requirements
* specified above, then it must not set the "orderByConsumed" flag in the
* [sqlite3_index_info] object or an incorrect answer may result.
*
* ^A virtual table implementation is always free to return rows in any order
* it wants, as long as the "orderByConsumed" flag is not set.  ^When the
* the "orderByConsumed" flag is unset, the query planner will add extra
* [bytecode] to ensure that the final results returned by the SQL query are
* ordered correctly.  The use of the "orderByConsumed" flag and the
* sqlite3_vtab_distinct() interface is merely an optimization.  ^Careful
* use of the sqlite3_vtab_distinct() interface and the "orderByConsumed"
* flag might help queries against a virtual table to run faster.  Being
* overly aggressive and setting the "orderByConsumed" flag when it is not
* valid to do so, on the other hand, might cause SQLite to return incorrect
* results.
```

<a id="sym-634231"></a>

## sqlite3_vtab_in

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9775 · prototype

```
SQLITE_API int sqlite3_vtab_in(sqlite3_index_info *,int iCons,int bHandle)
```

Комментарий исходника

```
* CAPI3REF: Identify and handle IN constraints in xBestIndex
*
* This interface may only be used from within an
* [xBestIndex|xBestIndex() method] of a [virtual table] implementation.
* The result of invoking this interface from any other context is
* undefined and probably harmful.
*
* ^(A constraint on a virtual table of the form
* "[IN operator|column IN (...)]" is
* communicated to the xBestIndex method as a
* [SQLITE_INDEX_CONSTRAINT_EQ] constraint.)^  If xBestIndex wants to use
* this constraint, it must set the corresponding
* aConstraintUsage[].argvIndex to a postive integer.  ^(Then, under
* the usual mode of handling IN operators, SQLite generates [bytecode]
* that invokes the [xFilter|xFilter() method] once for each value
* on the right-hand side of the IN operator.)^  Thus the virtual table
* only sees a single value from the right-hand side of the IN operator
* at a time.
*
* In some cases, however, it would be advantageous for the virtual
* table to see all values on the right-hand of the IN operator all at
* once.  The sqlite3_vtab_in() interfaces facilitates this in two ways:
*
* <ol>
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,-1) will return true (non-zero)
*   if and only if the [sqlite3_index_info|P->aConstraint][N] constraint
*   is an [IN operator] that can be processed all at once.  ^In other words,
*   sqlite3_vtab_in() with -1 in the third argument is a mechanism
*   by which the virtual table can ask SQLite if all-at-once processing
*   of the IN operator is even possible.
*
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,F) with F==1 or F==0 indicates
*   to SQLite that the virtual table does or does not want to process
*   the IN operator all-at-once, respectively.  ^Thus when the third
*   parameter (F) is non-negative, this interface is the mechanism by
*   which the virtual table tells SQLite how it wants to process the
*   IN operator.
* </ol>
*
* ^The sqlite3_vtab_in(P,N,F) interface can be invoked multiple times
* within the same xBestIndex method call.  ^For any given P,N pair,
* the return value from sqlite3_vtab_in(P,N,F) will always be the same
* within the same xBestIndex call.  ^If the interface returns true
* (non-zero), that means that the constraint is an IN operator
* that can be processed all-at-once.  ^If the constraint is not an IN
* operator or cannot be processed all-at-once, then the interface returns
* false.
*
* ^(All-at-once processing of the IN operator is selected if both of the
* following conditions are met:
*
* <ol>
* <li><p> The P->aConstraintUsage[N].argvIndex value is set to a positive
* integer.  This is how the virtual table tells SQLite that it wants to
* use the N-th constraint.
*
* <li><p> The last call to sqlite3_vtab_in(P,N,F) for which F was
* non-negative had F>=1.
* </ol>)^
*
* ^If either or both of the conditions above are false, then SQLite uses
* the traditional one-at-a-time processing strategy for the IN constraint.
* ^If both conditions are true, then the argvIndex-th parameter to the
* xFilter method will be an [sqlite3_value] that appears to be NULL,
* but which can be passed to [sqlite3_vtab_in_first()] and
* [sqlite3_vtab_in_next()] to find all values on the right-hand side
* of the IN constraint.
```

<a id="sym-634232"></a>

## sqlite3_vtab_in_first

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9823 · prototype

```
SQLITE_API int sqlite3_vtab_in_first(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Find all elements on the right-hand side of an IN constraint.
*
* These interfaces are only useful from within the
* [xFilter|xFilter() method] of a [virtual table] implementation.
* The result of invoking these interfaces from any other context
* is undefined and probably harmful.
*
* The X parameter in a call to sqlite3_vtab_in_first(X,P) or
* sqlite3_vtab_in_next(X,P) must be one of the parameters to the
* xFilter method which invokes these routines, and specifically
* a parameter that was previously selected for all-at-once IN constraint
* processing use the [sqlite3_vtab_in()] interface in the
* [xBestIndex|xBestIndex method].  ^(If the X parameter is not
* an xFilter argument that was selected for all-at-once IN constraint
* processing, then these routines return [SQLITE_MISUSE])^ or perhaps
* exhibit some other undefined or harmful behavior.
*
* ^(Use these routines to access all values on the right-hand side
* of the IN constraint using code like the following:
*
* <blockquote><pre>
* &nbsp;  for(rc=sqlite3_vtab_in_first(pList, &pVal);
* &nbsp;      rc==SQLITE_OK && pVal
* &nbsp;      rc=sqlite3_vtab_in_next(pList, &pVal)
* &nbsp;  ){
* &nbsp;    // do something with pVal
* &nbsp;  }
* &nbsp;  if( rc!=SQLITE_OK ){
* &nbsp;    // an error has occurred
* &nbsp;  }
* </pre></blockquote>)^
*
* ^On success, the sqlite3_vtab_in_first(X,P) and sqlite3_vtab_in_next(X,P)
* routines return SQLITE_OK and set *P to point to the first or next value
* on the RHS of the IN constraint.  ^If there are no more values on the
* right hand side of the IN constraint, then *P is set to NULL and these
* routines return [SQLITE_DONE].  ^The return value might be
* some other value, such as SQLITE_NOMEM, in the event of a malfunction.
*
* The *ppOut values returned by these routines are only valid until the
* next call to either of these routines or until the end of the xFilter
* method from which these routines were called.  If the virtual table
* implementation needs to retain the *ppOut values for longer, it must make
* copies.  The *ppOut values are [protected sqlite3_value|protected].
```

<a id="sym-634233"></a>

## sqlite3_vtab_in_next

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9824 · prototype

```
SQLITE_API int sqlite3_vtab_in_next(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634234"></a>

## sqlite3_vtab_rhs_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9866 · prototype

```
SQLITE_API int sqlite3_vtab_rhs_value(sqlite3_index_info *,int,sqlite3_value ** ppVal)
```

Комментарий исходника

```
* CAPI3REF: Constraint values in xBestIndex()
* METHOD: sqlite3_index_info
*
* This API may only be used from within the [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this interface
* from outside of an xBestIndex method are undefined and probably harmful.
*
* ^When the sqlite3_vtab_rhs_value(P,J,V) interface is invoked from within
* the [xBestIndex] method of a [virtual table] implementation, with P being
* a copy of the [sqlite3_index_info] object pointer passed into xBestIndex and
* J being a 0-based index into P->aConstraint[], then this routine
* attempts to set *V to the value of the right-hand operand of
* that constraint if the right-hand operand is known.  ^If the
* right-hand operand is not known, then *V is set to a NULL pointer.
* ^The sqlite3_vtab_rhs_value(P,J,V) interface returns SQLITE_OK if
* and only if *V is set to a value.  ^The sqlite3_vtab_rhs_value(P,J,V)
* inteface returns SQLITE_NOTFOUND if the right-hand side of the J-th
* constraint is not available.  ^The sqlite3_vtab_rhs_value() interface
* can return an result code other than SQLITE_OK or SQLITE_NOTFOUND if
* something goes wrong.
*
* The sqlite3_vtab_rhs_value() interface is usually only successful if
* the right-hand operand of a constraint is a literal value in the original
* SQL statement.  If the right-hand operand is an expression or a reference
* to some other column or a [host parameter], then sqlite3_vtab_rhs_value()
* will probably return [SQLITE_NOTFOUND].
*
* ^(Some constraints, such as [SQLITE_INDEX_CONSTRAINT_ISNULL] and
* [SQLITE_INDEX_CONSTRAINT_ISNOTNULL], have no right-hand operand.  For such
* constraints, sqlite3_vtab_rhs_value() always returns SQLITE_NOTFOUND.)^
*
* ^The [sqlite3_value] object returned in *V is a protected sqlite3_value
* and remains valid for the duration of the xBestIndex method call.
* ^When xBestIndex returns, the sqlite3_value object returned by
* sqlite3_vtab_rhs_value() is automatically deallocated.
*
* The "_rhs_" in the name of this routine is an abbreviation for
* "Right-Hand Side".
```

<a id="sym-634235"></a>

## sqlite3_stmt_scanstatus

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9971 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,void * pOut)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Scan Status
* METHOD: sqlite3_stmt
*
* This interface returns information about the predicted and measured
* performance for pStmt.  Advanced applications can use this
* interface to compare the predicted and the measured performance and
* issue warnings and/or rerun [ANALYZE] if discrepancies are found.
*
* Since this interface is expected to be rarely used, it is only
* available if SQLite is compiled using the [SQLITE_ENABLE_STMT_SCANSTATUS]
* compile-time option.
*
* The "iScanStatusOp" parameter determines which status information to return.
* The "iScanStatusOp" must be one of the [scanstatus options] or the behavior
* of this interface is undefined.
* ^The requested measurement is written into a variable pointed to by
* the "pOut" parameter.
* Parameter "idx" identifies the specific loop to retrieve statistics for.
* Loops are numbered starting from zero. ^If idx is out of range - less than
* zero or greater than or equal to the total number of loops used to implement
* the statement - a non-zero value is returned and the variable that pOut
* points to is unchanged.
*
* ^Statistics might not be available for all loops in all statements. ^In cases
* where there exist loops with no available statistics, this function behaves
* as if the loop did not exist - it returns non-zero and leave the variable
* that pOut points to unchanged.
*
* See also: [sqlite3_stmt_scanstatus_reset()]
```

<a id="sym-634236"></a>

## sqlite3_stmt_scanstatus_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 9987 · prototype

```
SQLITE_API void sqlite3_stmt_scanstatus_reset(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Zero Scan-Status Counters
* METHOD: sqlite3_stmt
*
* ^Zero all [sqlite3_stmt_scanstatus()] related event counters.
*
* This API is only available if the library is built with pre-processor
* symbol [SQLITE_ENABLE_STMT_SCANSTATUS] defined.
```

<a id="sym-634237"></a>

## sqlite3_db_cacheflush

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10020 · prototype

```
SQLITE_API int sqlite3_db_cacheflush(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Flush caches to disk mid-transaction
* METHOD: sqlite3
*
* ^If a write-transaction is open on [database connection] D when the
* [sqlite3_db_cacheflush(D)] interface invoked, any dirty
* pages in the pager-cache that are not currently in use are written out
* to disk. A dirty page may be in use if a database cursor created by an
* active SQL statement is reading from it, or if it is page 1 of a database
* file (page 1 is always "in use").  ^The [sqlite3_db_cacheflush(D)]
* interface flushes caches for all schemas - "main", "temp", and
* any [attached] databases.
*
* ^If this function needs to obtain extra database locks before dirty pages
* can be flushed to disk, it does so. ^If those locks cannot be obtained
* immediately and there is a busy-handler callback configured, it is invoked
* in the usual manner. ^If the required lock still cannot be obtained, then
* the database is skipped and an attempt made to flush any dirty pages
* belonging to the next (if any) database. ^If any databases are skipped
* because locks cannot be obtained, but no other error occurs, this
* function returns SQLITE_BUSY.
*
* ^If any other error occurs while flushing dirty pages to disk (for
* example an IO error or out-of-memory condition), then processing is
* abandoned and an SQLite [error code] is returned to the caller immediately.
*
* ^Otherwise, if no error occurs, [sqlite3_db_cacheflush()] returns SQLITE_OK.
*
* ^This function does not set the database handle error code or message
* returned by the [sqlite3_errcode()] and [sqlite3_errmsg()] functions.
```

<a id="sym-634238"></a>

## sqlite3_preupdate_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10115 · prototype

```
SQLITE_API void * sqlite3_preupdate_hook(sqlite3 * db,void (* xPreUpdate)(void * pCtx,sqlite3 * db,int op,char const * zDb,char const * zName,sqlite3_int64 iKey1,sqlite3_int64 iKey2),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634239"></a>

## sqlite3_preupdate_old

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10128 · prototype

```
SQLITE_API int sqlite3_preupdate_old(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-634240"></a>

## sqlite3_preupdate_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10129 · prototype

```
SQLITE_API int sqlite3_preupdate_count(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634241"></a>

## sqlite3_preupdate_depth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10130 · prototype

```
SQLITE_API int sqlite3_preupdate_depth(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634242"></a>

## sqlite3_preupdate_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10131 · prototype

```
SQLITE_API int sqlite3_preupdate_new(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-634243"></a>

## sqlite3_preupdate_blobwrite

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10132 · prototype

```
SQLITE_API int sqlite3_preupdate_blobwrite(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634244"></a>

## sqlite3_system_errno

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10146 · prototype

```
SQLITE_API int sqlite3_system_errno(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Low-level system error code
* METHOD: sqlite3
*
* ^Attempt to return the underlying operating system error code or error
* number that caused the most recent I/O error or failure to open a file.
* The return value is OS-dependent.  For example, on unix systems, after
* [sqlite3_open_v2()] returns [SQLITE_CANTOPEN], this interface could be
* called to get back the underlying "errno" that caused the problem, such
* as ENOSPC, EAUTH, EISDIR, and so forth.
```

<a id="sym-634245"></a>

## sqlite3_snapshot_get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10215 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_get(sqlite3 * db,const char * zSchema,sqlite3_snapshot ** ppSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Record A Database Snapshot
* CONSTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_get(D,S,P)] interface attempts to make a
* new [sqlite3_snapshot] object that records the current state of
* schema S in database connection D.  ^On success, the
* [sqlite3_snapshot_get(D,S,P)] interface writes a pointer to the newly
* created [sqlite3_snapshot] object into *P and returns SQLITE_OK.
* If there is not already a read-transaction open on schema S when
* this function is called, one is opened automatically.
*
* The following must be true for this function to succeed. If any of
* the following statements are false when sqlite3_snapshot_get() is
* called, SQLITE_ERROR is returned. The final value of *P is undefined
* in this case.
*
* <ul>
*   <li> The database handle must not be in [autocommit mode].
*
*   <li> Schema S of [database connection] D must be a [WAL mode] database.
*
*   <li> There must not be a write transaction open on schema S of database
*        connection D.
*
*   <li> One or more transactions must have been written to the current wal
*        file since it was created on disk (by any connection). This means
*        that a snapshot cannot be taken on a wal mode database with no wal
*        file immediately after it is first opened. At least one transaction
*        must be written to it first.
* </ul>
*
* This function may also return SQLITE_NOMEM.  If it is called with the
* database handle in autocommit mode but fails for some other reason,
* whether or not a read transaction is opened on schema S is undefined.
*
* The [sqlite3_snapshot] object returned from a successful call to
* [sqlite3_snapshot_get()] must be freed using [sqlite3_snapshot_free()]
* to avoid a memory leak.
*
* The [sqlite3_snapshot_get()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-634246"></a>

## sqlite3_snapshot_open

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10264 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_open(sqlite3 * db,const char * zSchema,sqlite3_snapshot * pSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Start a read transaction on an historical snapshot
* METHOD: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_open(D,S,P)] interface either starts a new read
* transaction or upgrades an existing one for schema S of
* [database connection] D such that the read transaction refers to
* historical [snapshot] P, rather than the most recent change to the
* database. ^The [sqlite3_snapshot_open()] interface returns SQLITE_OK
* on success or an appropriate [error code] if it fails.
*
* ^In order to succeed, the database connection must not be in
* [autocommit mode] when [sqlite3_snapshot_open(D,S,P)] is called. If there
* is already a read transaction open on schema S, then the database handle
* must have no active statements (SELECT statements that have been passed
* to sqlite3_step() but not sqlite3_reset() or sqlite3_finalize()).
* SQLITE_ERROR is returned if either of these conditions is violated, or
* if schema S does not exist, or if the snapshot object is invalid.
*
* ^A call to sqlite3_snapshot_open() will fail to open if the specified
* snapshot has been overwritten by a [checkpoint]. In this case
* SQLITE_ERROR_SNAPSHOT is returned.
*
* If there is already a read transaction open when this function is
* invoked, then the same read transaction remains open (on the same
* database snapshot) if SQLITE_ERROR, SQLITE_BUSY or SQLITE_ERROR_SNAPSHOT
* is returned. If another error code - for example SQLITE_PROTOCOL or an
* SQLITE_IOERR error code - is returned, then the final state of the
* read transaction is undefined. If SQLITE_OK is returned, then the
* read transaction is now open on database snapshot P.
*
* ^(A call to [sqlite3_snapshot_open(D,S,P)] will fail if the
* database connection D does not know that the database file for
* schema S is in [WAL mode].  A database connection might not know
* that the database file is in [WAL mode] if there has been no prior
* I/O on that database connection, or if the database entered [WAL mode]
* after the most recent I/O on the database connection.)^
* (Hint: Run "[PRAGMA application_id]" against a newly opened
* database connection in order to make it ready to use snapshots.)
*
* The [sqlite3_snapshot_open()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-634247"></a>

## sqlite3_snapshot_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10281 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL void sqlite3_snapshot_free(sqlite3_snapshot *)
```

Комментарий исходника

```
* CAPI3REF: Destroy a snapshot
* DESTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_free(P)] interface destroys [sqlite3_snapshot] P.
* The application must eventually free every [sqlite3_snapshot] object
* using this routine to avoid a memory leak.
*
* The [sqlite3_snapshot_free()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-634248"></a>

## sqlite3_snapshot_cmp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10308 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_cmp(sqlite3_snapshot * p1,sqlite3_snapshot * p2)
```

Комментарий исходника

```
* CAPI3REF: Compare the ages of two snapshot handles.
* METHOD: sqlite3_snapshot
*
* The sqlite3_snapshot_cmp(P1, P2) interface is used to compare the ages
* of two valid snapshot handles.
*
* If the two snapshot handles are not associated with the same database
* file, the result of the comparison is undefined.
*
* Additionally, the result of the comparison is only valid if both of the
* snapshot handles were obtained by calling sqlite3_snapshot_get() since the
* last time the wal file was deleted. The wal file is deleted when the
* database is changed back to rollback mode or when the number of database
* clients drops to zero. If either snapshot handle was obtained before the
* wal file was last deleted, the value returned by this function
* is undefined.
*
* Otherwise, this API returns a negative value if P1 refers to an older
* snapshot than P2, zero if the two handles refer to the same database
* snapshot, and a positive value if P1 is a newer snapshot than P2.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-634249"></a>

## sqlite3_snapshot_recover

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10336 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_recover(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Recover snapshots from a wal file
* METHOD: sqlite3_snapshot
*
* If a [WAL file] remains on disk after all database connections close
* (either through the use of the [SQLITE_FCNTL_PERSIST_WAL] [file control]
* or because the last process to have the database opened exited without
* calling [sqlite3_close()]) and a new connection is subsequently opened
* on that database and [WAL file], the [sqlite3_snapshot_open()] interface
* will only be able to open the last transaction added to the WAL file
* even though the WAL file contains other valid transactions.
*
* This function attempts to scan the WAL file associated with database zDb
* of database handle db and make all valid snapshots available to
* sqlite3_snapshot_open(). It is an error if there is already a read
* transaction open on the database, or if the database is not a WAL mode
* database.
*
* SQLITE_OK is returned if successful, or an SQLite error code otherwise.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-634250"></a>

## sqlite3_serialize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10374 · prototype

```
SQLITE_API unsigned char * sqlite3_serialize(sqlite3 * db,const char * zSchema,sqlite3_int64 * piSize,unsigned int mFlags)
```

Комментарий исходника

```
* CAPI3REF: Serialize a database
*
* The sqlite3_serialize(D,S,P,F) interface returns a pointer to memory
* that is a serialization of the S database on [database connection] D.
* If P is not a NULL pointer, then the size of the database in bytes
* is written into *P.
*
* For an ordinary on-disk database file, the serialization is just a
* copy of the disk file.  For an in-memory database or a "TEMP" database,
* the serialization is the same sequence of bytes which would be written
* to disk if that database where backed up to disk.
*
* The usual case is that sqlite3_serialize() copies the serialization of
* the database into memory obtained from [sqlite3_malloc64()] and returns
* a pointer to that memory.  The caller is responsible for freeing the
* returned value to avoid a memory leak.  However, if the F argument
* contains the SQLITE_SERIALIZE_NOCOPY bit, then no memory allocations
* are made, and the sqlite3_serialize() function will return a pointer
* to the contiguous memory representation of the database that SQLite
* is currently using for that database, or NULL if the no such contiguous
* memory representation of the database exists.  A contiguous memory
* representation of the database will usually only exist if there has
* been a prior call to [sqlite3_deserialize(D,S,...)] with the same
* values of D and S.
* The size of the database is written into *P even if the
* SQLITE_SERIALIZE_NOCOPY bit is set but no contiguous copy
* of the database exists.
*
* A call to sqlite3_serialize(D,S,P,F) might return NULL even if the
* SQLITE_SERIALIZE_NOCOPY bit is omitted from argument F if a memory
* allocation error occurs.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-634251"></a>

## sqlite3_deserialize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10430 · prototype

```
SQLITE_API int sqlite3_deserialize(sqlite3 * db,const char * zSchema,unsigned char * pData,sqlite3_int64 szDb,sqlite3_int64 szBuf,unsigned mFlags)
```

Комментарий исходника

```
* CAPI3REF: Deserialize a database
*
* The sqlite3_deserialize(D,S,P,N,M,F) interface causes the
* [database connection] D to disconnect from database S and then
* reopen S as an in-memory database based on the serialization contained
* in P.  The serialized database P is N bytes in size.  M is the size of
* the buffer P, which might be larger than N.  If M is larger than N, and
* the SQLITE_DESERIALIZE_READONLY bit is not set in F, then SQLite is
* permitted to add content to the in-memory database as long as the total
* size does not exceed M bytes.
*
* If the SQLITE_DESERIALIZE_FREEONCLOSE bit is set in F, then SQLite will
* invoke sqlite3_free() on the serialization buffer when the database
* connection closes.  If the SQLITE_DESERIALIZE_RESIZEABLE bit is set, then
* SQLite will try to increase the buffer size using sqlite3_realloc64()
* if writes on the database cause it to grow larger than M bytes.
*
* The sqlite3_deserialize() interface will fail with SQLITE_BUSY if the
* database is currently in a read transaction or is involved in a backup
* operation.
*
* It is not possible to deserialized into the TEMP database.  If the
* S argument to sqlite3_deserialize(D,S,P,N,M,F) is "temp" then the
* function returns SQLITE_ERROR.
*
* If sqlite3_deserialize(D,S,P,N,M,F) fails for any reason and if the
* SQLITE_DESERIALIZE_FREEONCLOSE bit is set in argument F, then
* [sqlite3_free()] is invoked on argument P prior to returning.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-634252"></a>

## sqlite3_rtree_geometry_callback

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10517 · prototype

```
SQLITE_API int sqlite3_rtree_geometry_callback(sqlite3 * db,const char * zGeom,int (* xGeom)(sqlite3_rtree_geometry *,int,sqlite3_rtree_dbl *,int *),void * pContext)
```

Комментарий исходника

```
* Register a geometry callback named zGeom that can be used as part of an
* R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zGeom(... params ...)
```

<a id="sym-634253"></a>

## sqlite3_rtree_query_callback

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10543 · prototype

```
SQLITE_API int sqlite3_rtree_query_callback(sqlite3 * db,const char * zQueryFunc,int (* xQueryFunc)(sqlite3_rtree_query_info *),void * pContext,void (* xDestructor)(void *))
```

Комментарий исходника

```
* Register a 2nd-generation geometry callback named zScore that can be
* used as part of an R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zQueryFunc(... params ...)
```

<a id="sym-634254"></a>

## sqlite3session_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10656 · prototype

```
SQLITE_API int sqlite3session_create(sqlite3 * db,const char * zDb,sqlite3_session ** ppSession)
```

Комментарий исходника

```
* CAPI3REF: Create A New Session Object
* CONSTRUCTOR: sqlite3_session
*
* Create a new session object attached to database handle db. If successful,
* a pointer to the new object is written to *ppSession and SQLITE_OK is
* returned. If an error occurs, *ppSession is set to NULL and an SQLite
* error code (e.g. SQLITE_NOMEM) is returned.
*
* It is possible to create multiple session objects attached to a single
* database handle.
*
* Session objects created using this function should be deleted using the
* [sqlite3session_delete()] function before the database handle that they
* are attached to is itself closed. If the database handle is closed before
* the session object is deleted, then the results of calling any session
* module function, including [sqlite3session_delete()] on the session object
* are undefined.
*
* Because the session module uses the [sqlite3_preupdate_hook()] API, it
* is not possible for an application to register a pre-update hook on a
* database handle that has one or more session objects attached. Nor is
* it possible to create a session object attached to a database handle for
* which a pre-update hook is already defined. The results of attempting
* either of these things are undefined.
*
* The session object will be used to create changesets for tables in
* database zDb, where zDb is either "main", or "temp", or the name of an
* attached database. It is not an error if database zDb is not attached
* to the database when the session object is created.
```

<a id="sym-634255"></a>

## sqlite3session_delete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10675 · prototype

```
SQLITE_API void sqlite3session_delete(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Delete A Session Object
* DESTRUCTOR: sqlite3_session
*
* Delete a session object previously allocated using
* [sqlite3session_create()]. Once a session object has been deleted, the
* results of attempting to use pSession with any other session module
* function are undefined.
*
* Session objects must be deleted before the database handle to which they
* are attached is closed. Refer to the documentation for
* [sqlite3session_create()] for details.
```

<a id="sym-634256"></a>

## sqlite3session_object_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10704 · prototype

```
SQLITE_API int sqlite3session_object_config(sqlite3_session *,int op,void * pArg)
```

Комментарий исходника

```
* CAPIREF: Conigure a Session Object
* METHOD: sqlite3_session
*
* This method is used to configure a session object after it has been
* created. At present the only valid value for the second parameter is
* [SQLITE_SESSION_OBJCONFIG_SIZE].
*
* Arguments for sqlite3session_object_config()
*
* The following values may passed as the the 4th parameter to
* sqlite3session_object_config().
*
* <dt>SQLITE_SESSION_OBJCONFIG_SIZE <dd>
*   This option is used to set, clear or query the flag that enables
*   the [sqlite3session_changeset_size()] API. Because it imposes some
*   computational overhead, this API is disabled by default. Argument
*   pArg must point to a value of type (int). If the value is initially
*   0, then the sqlite3session_changeset_size() API is disabled. If it
*   is greater than 0, then the same API is enabled. Or, if the initial
*   value is less than zero, no change is made. In all cases the (int)
*   variable is set to 1 if the sqlite3session_changeset_size() API is
*   enabled following the current call, or 0 otherwise.
*
*   It is an error (SQLITE_MISUSE) to attempt to modify this setting after
*   the first table has been attached to the session object.
```

<a id="sym-634257"></a>

## sqlite3session_enable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10728 · prototype

```
SQLITE_API int sqlite3session_enable(sqlite3_session * pSession,int bEnable)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable A Session Object
* METHOD: sqlite3_session
*
* Enable or disable the recording of changes by a session object. When
* enabled, a session object records changes made to the database. When
* disabled - it does not. A newly created session object is enabled.
* Refer to the documentation for [sqlite3session_changeset()] for further
* details regarding how enabling and disabling a session object affects
* the eventual changesets.
*
* Passing zero to this function disables the session. Passing a value
* greater than zero enables it. Passing a value less than zero is a
* no-op, and may be used to query the current state of the session.
*
* The return value indicates the final state of the session object: 0 if
* the session is disabled, or 1 if it is enabled.
```

<a id="sym-634258"></a>

## sqlite3session_indirect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10758 · prototype

```
SQLITE_API int sqlite3session_indirect(sqlite3_session * pSession,int bIndirect)
```

Комментарий исходника

```
* CAPI3REF: Set Or Clear the Indirect Change Flag
* METHOD: sqlite3_session
*
* Each change recorded by a session object is marked as either direct or
* indirect. A change is marked as indirect if either:
*
* <ul>
*   <li> The session object "indirect" flag is set when the change is
*        made, or
*   <li> The change is made by an SQL trigger or foreign key action
*        instead of directly as a result of a users SQL statement.
* </ul>
*
* If a single row is affected by more than one operation within a session,
* then the change is considered indirect if all operations meet the criteria
* for an indirect change above, or direct otherwise.
*
* This function is used to set, clear or query the session object indirect
* flag.  If the second argument passed to this function is zero, then the
* indirect flag is cleared. If it is greater than zero, the indirect flag
* is set. Passing a value less than zero does not modify the current value
* of the indirect flag, and may be used to query the current state of the
* indirect flag for the specified session object.
*
* The return value indicates the final state of the indirect flag: 0 if
* it is clear, or 1 if it is set.
```

<a id="sym-634259"></a>

## sqlite3session_attach

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10818 · prototype

```
SQLITE_API int sqlite3session_attach(sqlite3_session * pSession,const char * zTab)
```

Комментарий исходника

```
* CAPI3REF: Attach A Table To A Session Object
* METHOD: sqlite3_session
*
* If argument zTab is not NULL, then it is the name of a table to attach
* to the session object passed as the first argument. All subsequent changes
* made to the table while the session object is enabled will be recorded. See
* documentation for [sqlite3session_changeset()] for further details.
*
* Or, if argument zTab is NULL, then changes are recorded for all tables
* in the database. If additional tables are added to the database (by
* executing "CREATE TABLE" statements) after this call is made, changes for
* the new tables are also recorded.
*
* Changes can only be recorded for tables that have a PRIMARY KEY explicitly
* defined as part of their CREATE TABLE statement. It does not matter if the
* PRIMARY KEY is an "INTEGER PRIMARY KEY" (rowid alias) or not. The PRIMARY
* KEY may consist of a single column, or may be a composite key.
*
* It is not an error if the named table does not exist in the database. Nor
* is it an error if the named table does not have a PRIMARY KEY. However,
* no changes will be recorded in either of these scenarios.
*
* Changes are not recorded for individual rows that have NULL values stored
* in one or more of their PRIMARY KEY columns.
*
* SQLITE_OK is returned if the call completes without error. Or, if an error
* occurs, an SQLite error code (e.g. SQLITE_NOMEM) is returned.
*
* <h3>Special sqlite_stat1 Handling</h3>
*
* As of SQLite version 3.22.0, the "sqlite_stat1" table is an exception to
* some of the rules above. In SQLite, the schema of sqlite_stat1 is:
*  <pre>
*  &nbsp;     CREATE TABLE sqlite_stat1(tbl,idx,stat)
*  </pre>
*
* Even though sqlite_stat1 does not have a PRIMARY KEY, changes are
* recorded for it as if the PRIMARY KEY is (tbl,idx). Additionally, changes
* are recorded for rows for which (idx IS NULL) is true. However, for such
* rows a zero-length blob (SQL value X'') is stored in the changeset or
* patchset instead of a NULL value. This allows such changesets to be
* manipulated by legacy implementations of sqlite3changeset_invert(),
* concat() and similar.
*
* The sqlite3changeset_apply() function automatically converts the
* zero-length blob back to a NULL value when updating the sqlite_stat1
* table. However, if the application calls sqlite3changeset_new(),
* sqlite3changeset_old() or sqlite3changeset_conflict on a changeset
* iterator directly (including on a changeset iterator passed to a
* conflict-handler callback) then the X'' value is returned. The application
* must translate X'' to NULL itself if required.
*
* Legacy (older than 3.22.0) versions of the sessions module cannot capture
* changes made to the sqlite_stat1 table. Legacy versions of the
* sqlite3changeset_apply() function silently ignore any modifications to the
* sqlite_stat1 table that are part of a changeset or patchset.
```

<a id="sym-634260"></a>

## sqlite3session_table_filter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10833 · prototype

```
SQLITE_API void sqlite3session_table_filter(sqlite3_session * pSession,int (* xFilter)(void * pCtx,const char * zTab),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Set a table filter on a Session Object.
* METHOD: sqlite3_session
*
* The second argument (xFilter) is the "filter callback". For changes to rows
* in tables that are not attached to the Session object, the filter is called
* to determine whether changes to the table's rows should be tracked or not.
* If xFilter returns 0, changes are not tracked. Note that once a table is
* attached, xFilter will not be called again.
```

<a id="sym-634261"></a>

## sqlite3session_changeset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10947 · prototype

```
SQLITE_API int sqlite3session_changeset(sqlite3_session * pSession,int * pnChangeset,void ** ppChangeset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Changeset From A Session Object
* METHOD: sqlite3_session
*
* Obtain a changeset containing changes to the tables attached to the
* session object passed as the first argument. If successful,
* set *ppChangeset to point to a buffer containing the changeset
* and *pnChangeset to the size of the changeset in bytes before returning
* SQLITE_OK. If an error occurs, set both *ppChangeset and *pnChangeset to
* zero and return an SQLite error code.
*
* A changeset consists of zero or more INSERT, UPDATE and/or DELETE changes,
* each representing a change to a single row of an attached table. An INSERT
* change contains the values of each field of a new database row. A DELETE
* contains the original values of each field of a deleted database row. An
* UPDATE change contains the original values of each field of an updated
* database row along with the updated values for each updated non-primary-key
* column. It is not possible for an UPDATE change to represent a change that
* modifies the values of primary key columns. If such a change is made, it
* is represented in a changeset as a DELETE followed by an INSERT.
*
* Changes are not recorded for rows that have NULL values stored in one or
* more of their PRIMARY KEY columns. If such a row is inserted or deleted,
* no corresponding change is present in the changesets returned by this
* function. If an existing row with one or more NULL values stored in
* PRIMARY KEY columns is updated so that all PRIMARY KEY columns are non-NULL,
* only an INSERT is appears in the changeset. Similarly, if an existing row
* with non-NULL PRIMARY KEY values is updated so that one or more of its
* PRIMARY KEY columns are set to NULL, the resulting changeset contains a
* DELETE change only.
*
* The contents of a changeset may be traversed using an iterator created
* using the [sqlite3changeset_start()] API. A changeset may be applied to
* a database with a compatible schema using the [sqlite3changeset_apply()]
* API.
*
* Within a changeset generated by this function, all changes related to a
* single table are grouped together. In other words, when iterating through
* a changeset or when applying a changeset to a database, all changes related
* to a single table are processed before moving on to the next table. Tables
* are sorted in the same order in which they were attached (or auto-attached)
* to the sqlite3_session object. The order in which the changes related to
* a single table are stored is undefined.
*
* Following a successful call to this function, it is the responsibility of
* the caller to eventually free the buffer that *ppChangeset points to using
* [sqlite3_free()].
*
* <h3>Changeset Generation</h3>
*
* Once a table has been attached to a session object, the session object
* records the primary key values of all new rows inserted into the table.
* It also records the original primary key and other column values of any
* deleted or updated rows. For each unique primary key value, data is only
* recorded once - the first time a row with said primary key is inserted,
* updated or deleted in the lifetime of the session.
*
* There is one exception to the previous paragraph: when a row is inserted,
* updated or deleted, if one or more of its primary key columns contain a
* NULL value, no record of the change is made.
*
* The session object therefore accumulates two types of records - those
* that consist of primary key values only (created when the user inserts
* a new record) and those that consist of the primary key values and the
* original values of other table columns (created when the users deletes
* or updates a record).
*
* When this function is called, the requested changeset is created using
* both the accumulated records and the current contents of the database
* file. Specifically:
*
* <ul>
*   <li> For each record generated by an insert, the database is queried
*        for a row with a matching primary key. If one is found, an INSERT
*        change is added to the changeset. If no such row is found, no change
*        is added to the changeset.
*
*   <li> For each record generated by an update or delete, the database is
*        queried for a row with a matching primary key. If such a row is
*        found and one or more of the non-primary key fields have been
*        modified from their original values, an UPDATE change is added to
*        the changeset. Or, if no such row is found in the table, a DELETE
*        change is added to the changeset. If there is a row with a matching
*        primary key in the database, but all fields contain their original
*        values, no change is added to the changeset.
* </ul>
*
* This means, amongst other things, that if a row is inserted and then later
* deleted while a session object is active, neither the insert nor the delete
* will be present in the changeset. Or if a row is deleted and then later a
* row with the same primary key values inserted while a session object is
* active, the resulting changeset will contain an UPDATE change instead of
* a DELETE and an INSERT.
*
* When a session object is disabled (see the [sqlite3session_enable()] API),
* it does not accumulate records when rows are inserted, updated or deleted.
* This may appear to have some counter-intuitive effects if a single row
* is written to more than once during a session. For example, if a row
* is inserted while a session object is enabled, then later deleted while
* the same session object is disabled, no INSERT record will appear in the
* changeset, even though the delete took place while the session was disabled.
* Or, if one field of a row is updated while a session is disabled, and
* another field of the same row is updated while the session is enabled, the
* resulting changeset will contain an UPDATE change that updates both fields.
```

<a id="sym-634262"></a>

## sqlite3session_changeset_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 10967 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_changeset_size(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Return An Upper-limit For The Size Of The Changeset
* METHOD: sqlite3_session
*
* By default, this function always returns 0. For it to return
* a useful result, the sqlite3_session object must have been configured
* to enable this API using sqlite3session_object_config() with the
* SQLITE_SESSION_OBJCONFIG_SIZE verb.
*
* When enabled, this function returns an upper limit, in bytes, for the size
* of the changeset that might be produced if sqlite3session_changeset() were
* called. The final changeset size might be equal to or smaller than the
* size in bytes returned by this function.
```

<a id="sym-634263"></a>

## sqlite3session_diff

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11026 · prototype

```
SQLITE_API int sqlite3session_diff(sqlite3_session * pSession,const char * zFromDb,const char * zTbl,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load The Difference Between Tables Into A Session
* METHOD: sqlite3_session
*
* If it is not already attached to the session object passed as the first
* argument, this function attaches table zTbl in the same manner as the
* [sqlite3session_attach()] function. If zTbl does not exist, or if it
* does not have a primary key, this function is a no-op (but does not return
* an error).
*
* Argument zFromDb must be the name of a database ("main", "temp" etc.)
* attached to the same database handle as the session object that contains
* a table compatible with the table attached to the session by this function.
* A table is considered compatible if it:
*
* <ul>
*   <li> Has the same name,
*   <li> Has the same set of columns declared in the same order, and
*   <li> Has the same PRIMARY KEY definition.
* </ul>
*
* If the tables are not compatible, SQLITE_SCHEMA is returned. If the tables
* are compatible but do not have any PRIMARY KEY columns, it is not an error
* but no changes are added to the session object. As with other session
* APIs, tables without PRIMARY KEYs are simply ignored.
*
* This function adds a set of changes to the session object that could be
* used to update the table in database zFrom (call this the "from-table")
* so that its content is the same as the table attached to the session
* object (call this the "to-table"). Specifically:
*
* <ul>
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, an INSERT record is added to the session object.
*
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, a DELETE record is added to the session object.
*
*   <li> For each row (primary key) that exists in both tables, but features
*     different non-PK values in each, an UPDATE record is added to the
*     session.
* </ul>
*
* To clarify, if this function is called and then a changeset constructed
* using [sqlite3session_changeset()], then after applying that changeset to
* database zFrom the contents of the two compatible tables would be
* identical.
*
* It an error if database zFrom does not exist or does not contain the
* required compatible table.
*
* If the operation is successful, SQLITE_OK is returned. Otherwise, an SQLite
* error code. In this case, if argument pzErrMsg is not NULL, *pzErrMsg
* may be set to point to a buffer containing an English language error
* message. It is the responsibility of the caller to free this buffer using
* sqlite3_free().
```

<a id="sym-634264"></a>

## sqlite3session_patchset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11063 · prototype

```
SQLITE_API int sqlite3session_patchset(sqlite3_session * pSession,int * pnPatchset,void ** ppPatchset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Patchset From A Session Object
* METHOD: sqlite3_session
*
* The differences between a patchset and a changeset are that:
*
* <ul>
*   <li> DELETE records consist of the primary key fields only. The
*        original values of other fields are omitted.
*   <li> The original values of any modified fields are omitted from
*        UPDATE records.
* </ul>
*
* A patchset blob may be used with up to date versions of all
* sqlite3changeset_xxx API functions except for sqlite3changeset_invert(),
* which returns SQLITE_CORRUPT if it is passed a patchset. Similarly,
* attempting to use a patchset blob with old versions of the
* sqlite3changeset_xxx APIs also provokes an SQLITE_CORRUPT error.
*
* Because the non-primary key "old.*" fields are omitted, no
* SQLITE_CHANGESET_DATA conflicts can be detected or reported if a patchset
* is passed to the sqlite3changeset_apply() API. Other conflict types work
* in the same way as for changesets.
*
* Changes within a patchset are ordered in the same way as for changesets
* generated by the sqlite3session_changeset() function (i.e. all changes for
* a single table are grouped together, tables appear in the order in which
* they were attached to the session object).
```

<a id="sym-634265"></a>

## sqlite3session_isempty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11084 · prototype

```
SQLITE_API int sqlite3session_isempty(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Test if a changeset has recorded any changes.
*
* Return non-zero if no changes to attached tables have been recorded by
* the session object passed as the first argument. Otherwise, if one or
* more changes have been recorded, return zero.
*
* Even if this function returns zero, it is possible that calling
* [sqlite3session_changeset()] on the session handle may still return a
* changeset that contains no changes. This can happen when a row in
* an attached table is modified and then later on the original values
* are restored. However, if this function returns non-zero, then it is
* guaranteed that a call to sqlite3session_changeset() will return a
* changeset containing zero changes.
```

<a id="sym-634266"></a>

## sqlite3session_memory_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11092 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_memory_used(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Query for the amount of heap memory used by a session object.
*
* This API returns the total amount of heap memory in bytes currently
* used by the session object passed as the only argument.
```

<a id="sym-634267"></a>

## sqlite3changeset_start

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11135 · prototype

```
SQLITE_API int sqlite3changeset_start(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset)
```

Комментарий исходника

```
* CAPI3REF: Create An Iterator To Traverse A Changeset
* CONSTRUCTOR: sqlite3_changeset_iter
*
* Create an iterator used to iterate through the contents of a changeset.
* If successful, *pp is set to point to the iterator handle and SQLITE_OK
* is returned. Otherwise, if an error occurs, *pp is set to zero and an
* SQLite error code is returned.
*
* The following functions can be used to advance and query a changeset
* iterator created by this function:
*
* <ul>
*   <li> [sqlite3changeset_next()]
*   <li> [sqlite3changeset_op()]
*   <li> [sqlite3changeset_new()]
*   <li> [sqlite3changeset_old()]
* </ul>
*
* It is the responsibility of the caller to eventually destroy the iterator
* by passing it to [sqlite3changeset_finalize()]. The buffer containing the
* changeset (pChangeset) must remain valid until after the iterator is
* destroyed.
*
* Assuming the changeset blob was created by one of the
* [sqlite3session_changeset()], [sqlite3changeset_concat()] or
* [sqlite3changeset_invert()] functions, all changes within the changeset
* that apply to a single table are grouped together. This means that when
* an application iterates through a changeset using an iterator created by
* this function, all changes that relate to a single table are visited
* consecutively. There is no chance that the iterator will visit a change
* the applies to table X, then one for table Y, and then later on visit
* another change for table X.
*
* The behavior of sqlite3changeset_start_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETSTART_INVERT | supported flags] as the 4th parameter.
*
* Note that the sqlite3changeset_start_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-634268"></a>

## sqlite3changeset_start_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11140 · prototype

```
SQLITE_API int sqlite3changeset_start_v2(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634269"></a>

## sqlite3changeset_next

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11184 · prototype

```
SQLITE_API int sqlite3changeset_next(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Advance A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function may only be used with iterators created by the function
* [sqlite3changeset_start()]. If it is called on an iterator passed to
* a conflict-handler callback by [sqlite3changeset_apply()], SQLITE_MISUSE
* is returned and the call has no effect.
*
* Immediately after an iterator is created by sqlite3changeset_start(), it
* does not point to any change in the changeset. Assuming the changeset
* is not empty, the first call to this function advances the iterator to
* point to the first change in the changeset. Each subsequent call advances
* the iterator to point to the next change in the changeset (if any). If
* no error occurs and the iterator points to a valid change after a call
* to sqlite3changeset_next() has advanced it, SQLITE_ROW is returned.
* Otherwise, if all changes in the changeset have already been visited,
* SQLITE_DONE is returned.
*
* If an error occurs, an SQLite error code is returned. Possible error
* codes include SQLITE_CORRUPT (if the changeset buffer is corrupt) or
* SQLITE_NOMEM.
```

<a id="sym-634270"></a>

## sqlite3changeset_op

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11218 · prototype

```
SQLITE_API int sqlite3changeset_op(sqlite3_changeset_iter * pIter,const char ** pzTab,int * pnCol,int * pOp,int * pbIndirect)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Current Operation From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned [SQLITE_ROW]. If this
* is not the case, this function returns [SQLITE_MISUSE].
*
* Arguments pOp, pnCol and pzTab may not be NULL. Upon return, three
* outputs are set through these pointers:
*
* *pOp is set to one of [SQLITE_INSERT], [SQLITE_DELETE] or [SQLITE_UPDATE],
* depending on the type of change that the iterator currently points to;
*
* *pnCol is set to the number of columns in the table affected by the change; and
*
* *pzTab is set to point to a nul-terminated utf-8 encoded string containing
* the name of the table affected by the current change. The buffer remains
* valid until either sqlite3changeset_next() is called on the iterator
* or until the conflict-handler function returns.
*
* If pbIndirect is not NULL, then *pbIndirect is set to true (1) if the change
* is an indirect change, or false (0) otherwise. See the documentation for
* [sqlite3session_indirect()] for a description of direct and indirect
* changes.
*
* If no error occurs, SQLITE_OK is returned. If an error does occur, an
* SQLite error code is returned. The values of the output variables may not
* be trusted in this case.
```

<a id="sym-634271"></a>

## sqlite3changeset_pk

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11252 · prototype

```
SQLITE_API int sqlite3changeset_pk(sqlite3_changeset_iter * pIter,unsigned char ** pabPK,int * pnCol)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Primary Key Definition Of A Table
* METHOD: sqlite3_changeset_iter
*
* For each modified table, a changeset includes the following:
*
* <ul>
*   <li> The number of columns in the table, and
*   <li> Which of those columns make up the tables PRIMARY KEY.
* </ul>
*
* This function is used to find which columns comprise the PRIMARY KEY of
* the table modified by the change that iterator pIter currently points to.
* If successful, *pabPK is set to point to an array of nCol entries, where
* nCol is the number of columns in the table. Elements of *pabPK are set to
* 0x01 if the corresponding column is part of the tables primary key, or
* 0x00 if it is not.
*
* If argument pnCol is not NULL, then *pnCol is set to the number of columns
* in the table.
*
* If this function is called when the iterator does not point to a valid
* entry, SQLITE_MISUSE is returned and the output variables zeroed. Otherwise,
* SQLITE_OK is returned and the output variables populated as described
* above.
```

<a id="sym-634272"></a>

## sqlite3changeset_old

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11283 · prototype

```
SQLITE_API int sqlite3changeset_old(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain old.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_DELETE] or [SQLITE_UPDATE]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* original row values stored as part of the UPDATE or DELETE change and
* returns SQLITE_OK. The name of the function comes from the fact that this
* is similar to the "old.*" columns available to update or delete triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-634273"></a>

## sqlite3changeset_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11317 · prototype

```
SQLITE_API int sqlite3changeset_new(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain new.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_UPDATE] or [SQLITE_INSERT]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* new row values stored as part of the UPDATE or INSERT change and
* returns SQLITE_OK. If the change is an UPDATE and does not include
* a new value for the requested column, *ppValue is set to NULL and
* SQLITE_OK returned. The name of the function comes from the fact that
* this is similar to the "new.*" columns available to update or delete
* triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-634274"></a>

## sqlite3changeset_conflict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11345 · prototype

```
SQLITE_API int sqlite3changeset_conflict(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain Conflicting Row Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function should only be used with iterator objects passed to a
* conflict-handler callback by [sqlite3changeset_apply()] with either
* [SQLITE_CHANGESET_DATA] or [SQLITE_CHANGESET_CONFLICT]. If this function
* is called on any other iterator, [SQLITE_MISUSE] is returned and *ppValue
* is set to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the
* "conflicting row" associated with the current conflict-handler callback
* and returns SQLITE_OK.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-634275"></a>

## sqlite3changeset_fk_conflicts

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11362 · prototype

```
SQLITE_API int sqlite3changeset_fk_conflicts(sqlite3_changeset_iter * pIter,int * pnOut)
```

Комментарий исходника

```
* CAPI3REF: Determine The Number Of Foreign Key Constraint Violations
* METHOD: sqlite3_changeset_iter
*
* This function may only be called with an iterator passed to an
* SQLITE_CHANGESET_FOREIGN_KEY conflict handler callback. In this case
* it sets the output variable to the total number of known foreign key
* violations in the destination database and returns SQLITE_OK.
*
* In all other cases this function returns SQLITE_MISUSE.
```

<a id="sym-634276"></a>

## sqlite3changeset_finalize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11398 · prototype

```
SQLITE_API int sqlite3changeset_finalize(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function is used to finalize an iterator allocated with
* [sqlite3changeset_start()].
*
* This function should only be called on iterators created using the
* [sqlite3changeset_start()] function. If an application calls this
* function with an iterator passed to a conflict-handler by
* [sqlite3changeset_apply()], [SQLITE_MISUSE] is immediately returned and the
* call has no effect.
*
* If an error was encountered within a call to an sqlite3changeset_xxx()
* function (for example an [SQLITE_CORRUPT] in [sqlite3changeset_next()] or an
* [SQLITE_NOMEM] in [sqlite3changeset_new()]) then an error code corresponding
* to that error is returned by this function. Otherwise, SQLITE_OK is
* returned. This is to allow the following pattern (pseudo-code):
*
* <pre>
*   sqlite3changeset_start();
*   while( SQLITE_ROW==sqlite3changeset_next() ){
*     // Do something with change.
*   }
*   rc = sqlite3changeset_finalize();
*   if( rc!=SQLITE_OK ){
*     // An error has occurred
*   }
* </pre>
```

<a id="sym-634277"></a>

## sqlite3changeset_invert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11428 · prototype

```
SQLITE_API int sqlite3changeset_invert(int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Invert A Changeset
*
* This function is used to "invert" a changeset object. Applying an inverted
* changeset to a database reverses the effects of applying the uninverted
* changeset. Specifically:
*
* <ul>
*   <li> Each DELETE change is changed to an INSERT, and
*   <li> Each INSERT change is changed to a DELETE, and
*   <li> For each UPDATE change, the old.* and new.* values are exchanged.
* </ul>
*
* This function does not change the order in which changes appear within
* the changeset. It merely reverses the sense of each individual change.
*
* If successful, a pointer to a buffer containing the inverted changeset
* is stored in *ppOut, the size of the same buffer is stored in *pnOut, and
* SQLITE_OK is returned. If an error occurs, both *pnOut and *ppOut are
* zeroed and an SQLite error code returned.
*
* It is the responsibility of the caller to eventually call sqlite3_free()
* on the *ppOut pointer to free the buffer allocation following a successful
* call to this function.
*
* WARNING/TODO: This function currently assumes that the input is a valid
* changeset. If it is not, the results are undefined.
```

<a id="sym-634278"></a>

## sqlite3changeset_concat

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11459 · prototype

```
SQLITE_API int sqlite3changeset_concat(int nA,void * pA,int nB,void * pB,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Concatenate Two Changeset Objects
*
* This function is used to concatenate two changesets, A and B, into a
* single changeset. The result is a changeset equivalent to applying
* changeset A followed by changeset B.
*
* This function combines the two input changesets using an
* sqlite3_changegroup object. Calling it produces similar results as the
* following code fragment:
*
* <pre>
*   sqlite3_changegroup *pGrp;
*   rc = sqlite3_changegroup_new(&pGrp);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nA, pA);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nB, pB);
*   if( rc==SQLITE_OK ){
*     rc = sqlite3changegroup_output(pGrp, pnOut, ppOut);
*   }else{
*     *ppOut = 0;
*     *pnOut = 0;
*   }
* </pre>
*
* Refer to the sqlite3_changegroup documentation below for details.
```

<a id="sym-634279"></a>

## sqlite3changegroup_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11513 · prototype

```
SQLITE_API int sqlite3changegroup_new(sqlite3_changegroup ** pp)
```

Комментарий исходника

```
* CAPI3REF: Create A New Changegroup Object
* CONSTRUCTOR: sqlite3_changegroup
*
* An sqlite3_changegroup object is used to combine two or more changesets
* (or patchsets) into a single changeset (or patchset). A single changegroup
* object may combine changesets or patchsets, but not both. The output is
* always in the same format as the input.
*
* If successful, this function returns SQLITE_OK and populates (*pp) with
* a pointer to a new sqlite3_changegroup object before returning. The caller
* should eventually free the returned object using a call to
* sqlite3changegroup_delete(). If an error occurs, an SQLite error code
* (i.e. SQLITE_NOMEM) is returned and *pp is set to NULL.
*
* The usual usage pattern for an sqlite3_changegroup object is as follows:
*
* <ul>
*   <li> It is created using a call to sqlite3changegroup_new().
*
*   <li> Zero or more changesets (or patchsets) are added to the object
*        by calling sqlite3changegroup_add().
*
*   <li> The result of combining all input changesets together is obtained
*        by the application via a call to sqlite3changegroup_output().
*
*   <li> The object is deleted using a call to sqlite3changegroup_delete().
* </ul>
*
* Any number of calls to add() and output() may be made between the calls to
* new() and delete(), and in any order.
*
* As well as the regular sqlite3changegroup_add() and
* sqlite3changegroup_output() functions, also available are the streaming
* versions sqlite3changegroup_add_strm() and sqlite3changegroup_output_strm().
```

<a id="sym-634280"></a>

## sqlite3changegroup_add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11591 · prototype

```
SQLITE_API int sqlite3changegroup_add(sqlite3_changegroup *,int nData,void * pData)
```

Комментарий исходника

```
* CAPI3REF: Add A Changeset To A Changegroup
* METHOD: sqlite3_changegroup
*
* Add all changes within the changeset (or patchset) in buffer pData (size
* nData bytes) to the changegroup.
*
* If the buffer contains a patchset, then all prior calls to this function
* on the same changegroup object must also have specified patchsets. Or, if
* the buffer contains a changeset, so must have the earlier calls to this
* function. Otherwise, SQLITE_ERROR is returned and no changes are added
* to the changegroup.
*
* Rows within the changeset and changegroup are identified by the values in
* their PRIMARY KEY columns. A change in the changeset is considered to
* apply to the same row as a change already present in the changegroup if
* the two rows have the same primary key.
*
* Changes to rows that do not already appear in the changegroup are
* simply copied into it. Or, if both the new changeset and the changegroup
* contain changes that apply to a single row, the final contents of the
* changegroup depends on the type of each change, as follows:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th style="white-space:pre">Existing Change  </th>
*       <th style="white-space:pre">New Change       </th>
*       <th>Output Change
*   <tr><td>INSERT <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>INSERT <td>UPDATE <td>
*       The INSERT change remains in the changegroup. The values in the
*       INSERT change are modified as if the row was inserted by the
*       existing change and then updated according to the new change.
*   <tr><td>INSERT <td>DELETE <td>
*       The existing INSERT is removed from the changegroup. The DELETE is
*       not added.
*   <tr><td>UPDATE <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>UPDATE <td>UPDATE <td>
*       The existing UPDATE remains within the changegroup. It is amended
*       so that the accompanying values are as if the row was updated once
*       by the existing change and then again by the new change.
*   <tr><td>UPDATE <td>DELETE <td>
*       The existing UPDATE is replaced by the new DELETE within the
*       changegroup.
*   <tr><td>DELETE <td>INSERT <td>
*       If one or more of the column values in the row inserted by the
*       new change differ from those in the row deleted by the existing
*       change, the existing DELETE is replaced by an UPDATE within the
*       changegroup. Otherwise, if the inserted row is exactly the same
*       as the deleted row, the existing DELETE is simply discarded.
*   <tr><td>DELETE <td>UPDATE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>DELETE <td>DELETE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
* </table>
*
* If the new changeset contains changes to a table that is already present
* in the changegroup, then the number of columns and the position of the
* primary key columns for the table must be consistent. If this is not the
* case, this function fails with SQLITE_SCHEMA. If the input changeset
* appears to be corrupt and the corruption is detected, SQLITE_CORRUPT is
* returned. Or, if an out-of-memory condition occurs during processing, this
* function returns SQLITE_NOMEM. In all cases, if an error occurs the state
* of the final contents of the changegroup is undefined.
*
* If no error occurs, SQLITE_OK is returned.
```

<a id="sym-634281"></a>

## sqlite3changegroup_output

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11618 · prototype

```
SQLITE_API int sqlite3changegroup_output(sqlite3_changegroup *,int * pnData,void ** ppData)
```

Комментарий исходника

```
* CAPI3REF: Obtain A Composite Changeset From A Changegroup
* METHOD: sqlite3_changegroup
*
* Obtain a buffer containing a changeset (or patchset) representing the
* current contents of the changegroup. If the inputs to the changegroup
* were themselves changesets, the output is a changeset. Or, if the
* inputs were patchsets, the output is also a patchset.
*
* As with the output of the sqlite3session_changeset() and
* sqlite3session_patchset() functions, all changes related to a single
* table are grouped together in the output of this function. Tables appear
* in the same order as for the very first changeset added to the changegroup.
* If the second or subsequent changesets added to the changegroup contain
* changes for tables that do not appear in the first changeset, they are
* appended onto the end of the output changeset, again in the order in
* which they are first encountered.
*
* If an error occurs, an SQLite error code is returned and the output
* variables (*pnData) and (*ppData) are set to 0. Otherwise, SQLITE_OK
* is returned and the output variables are set to the size of and a
* pointer to the output buffer, respectively. In this case it is the
* responsibility of the caller to eventually free the buffer using a
* call to sqlite3_free().
```

<a id="sym-634282"></a>

## sqlite3changegroup_delete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11628 · prototype

```
SQLITE_API void sqlite3changegroup_delete(sqlite3_changegroup *)
```

Комментарий исходника

```
* CAPI3REF: Delete A Changegroup Object
* DESTRUCTOR: sqlite3_changegroup
```

<a id="sym-634283"></a>

## sqlite3changeset_apply

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11788 · prototype

```
SQLITE_API int sqlite3changeset_apply(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Apply A Changeset To A Database
*
* Apply a changeset or patchset to a database. These functions attempt to
* update the "main" database attached to handle db with the changes found in
* the changeset passed via the second and third arguments.
*
* The fourth argument (xFilter) passed to these functions is the "filter
* callback". If it is not NULL, then for each table affected by at least one
* change in the changeset, the filter callback is invoked with
* the table name as the second argument, and a copy of the context pointer
* passed as the sixth argument as the first. If the "filter callback"
* returns zero, then no attempt is made to apply any changes to the table.
* Otherwise, if the return value is non-zero or the xFilter argument to
* is NULL, all changes related to the table are attempted.
*
* For each table that is not excluded by the filter callback, this function
* tests that the target database contains a compatible table. A table is
* considered compatible if all of the following are true:
*
* <ul>
*   <li> The table has the same name as the name recorded in the
*        changeset, and
*   <li> The table has at least as many columns as recorded in the
*        changeset, and
*   <li> The table has primary key columns in the same position as
*        recorded in the changeset.
* </ul>
*
* If there is no compatible table, it is not an error, but none of the
* changes associated with the table are applied. A warning message is issued
* via the sqlite3_log() mechanism with the error code SQLITE_SCHEMA. At most
* one such warning is issued for each table in the changeset.
*
* For each change for which there is a compatible table, an attempt is made
* to modify the table contents according to the UPDATE, INSERT or DELETE
* change. If a change cannot be applied cleanly, the conflict handler
* function passed as the fifth argument to sqlite3changeset_apply() may be
* invoked. A description of exactly when the conflict handler is invoked for
* each type of change is below.
*
* Unlike the xFilter argument, xConflict may not be passed NULL. The results
* of passing anything other than a valid function pointer as the xConflict
* argument are undefined.
*
* Each time the conflict handler function is invoked, it must return one
* of [SQLITE_CHANGESET_OMIT], [SQLITE_CHANGESET_ABORT] or
* [SQLITE_CHANGESET_REPLACE]. SQLITE_CHANGESET_REPLACE may only be returned
* if the second argument passed to the conflict handler is either
* SQLITE_CHANGESET_DATA or SQLITE_CHANGESET_CONFLICT. If the conflict-handler
* returns an illegal value, any changes already made are rolled back and
* the call to sqlite3changeset_apply() returns SQLITE_MISUSE. Different
* actions are taken by sqlite3changeset_apply() depending on the value
* returned by each invocation of the conflict-handler function. Refer to
* the documentation for the three
* [SQLITE_CHANGESET_OMIT|available return values] for details.
*
* <dl>
* <dt>DELETE Changes<dd>
*   For each DELETE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all non-primary key columns also match the values stored in
*   the changeset the row is deleted from the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the non-primary key fields contains a value different from the original
*   row value stored in the changeset, the conflict-handler function is
*   invoked with [SQLITE_CHANGESET_DATA] as the second argument. If the
*   database table has more columns than are recorded in the changeset,
*   only the values of those non-primary key fields are compared against
*   the current database contents - any trailing database table columns
*   are ignored.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the DELETE operation is attempted, but SQLite returns SQLITE_CONSTRAINT
*   (which can only happen if a foreign key constraint is violated), the
*   conflict-handler function is invoked with [SQLITE_CHANGESET_CONSTRAINT]
*   passed as the second argument. This includes the case where the DELETE
*   operation is attempted because an earlier call to the conflict handler
*   function returned [SQLITE_CHANGESET_REPLACE].
*
* <dt>INSERT Changes<dd>
*   For each INSERT change, an attempt is made to insert the new row into
*   the database. If the changeset row contains fewer fields than the
*   database table, the trailing fields are populated with their default
*   values.
*
*   If the attempt to insert the row fails because the database already
*   contains a row with the same primary key values, the conflict handler
*   function is invoked with the second argument set to
*   [SQLITE_CHANGESET_CONFLICT].
*
*   If the attempt to insert the row fails because of some other constraint
*   violation (e.g. NOT NULL or UNIQUE), the conflict handler function is
*   invoked with the second argument set to [SQLITE_CHANGESET_CONSTRAINT].
*   This includes the case where the INSERT operation is re-attempted because
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
*
* <dt>UPDATE Changes<dd>
*   For each UPDATE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all modified non-primary key columns also match the values
*   stored in the changeset the row is updated within the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the modified non-primary key fields contains a value different from an
*   original row value stored in the changeset, the conflict-handler function
*   is invoked with [SQLITE_CHANGESET_DATA] as the second argument. Since
*   UPDATE changes only contain values for non-primary key fields that are
*   to be modified, only those fields need to match the original values to
*   avoid the SQLITE_CHANGESET_DATA conflict-handler callback.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the UPDATE operation is attempted, but SQLite returns
*   SQLITE_CONSTRAINT, the conflict-handler function is invoked with
*   [SQLITE_CHANGESET_CONSTRAINT] passed as the second argument.
*   This includes the case where the UPDATE operation is attempted after
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
* </dl>
*
* It is safe to execute SQL statements, including those that write to the
* table that the callback related to, from within the xConflict callback.
* This can be used to further customize the application's conflict
* resolution strategy.
*
* All changes made by these functions are enclosed in a savepoint transaction.
* If any other error (aside from a constraint failure when attempting to
* write to the target database) occurs, then the savepoint transaction is
* rolled back, restoring the target database to its original state, and an
* SQLite error code returned.
*
* If the output parameters (ppRebase) and (pnRebase) are non-NULL and
* the input is a changeset (not a patchset), then sqlite3changeset_apply_v2()
* may set (*ppRebase) to point to a "rebase" that may be used with the
* sqlite3_rebaser APIs buffer before returning. In this case (*pnRebase)
* is set to the size of the buffer in bytes. It is the responsibility of the
* caller to eventually free any such buffer using sqlite3_free(). The buffer
* is only allocated and populated if one or more conflicts were encountered
* while applying the patchset. See comments surrounding the sqlite3_rebaser
* APIs for further details.
*
* The behavior of sqlite3changeset_apply_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETAPPLY_NOSAVEPOINT | supported flags] as the 9th parameter.
*
* Note that the sqlite3changeset_apply_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-634284"></a>

## sqlite3changeset_apply_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 11803 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634285"></a>

## sqlite3rebaser_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12050 · prototype

```
SQLITE_API int sqlite3rebaser_create(sqlite3_rebaser ** ppNew)
```

Комментарий исходника

```
* CAPI3REF: Create a changeset rebaser object.
* EXPERIMENTAL
*
* Allocate a new changeset rebaser object. If successful, set (*ppNew) to
* point to the new object and return SQLITE_OK. Otherwise, if an error
* occurs, return an SQLite error code (e.g. SQLITE_NOMEM) and set (*ppNew)
* to NULL.
```

<a id="sym-634286"></a>

## sqlite3rebaser_configure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12061 · prototype

```
SQLITE_API int sqlite3rebaser_configure(sqlite3_rebaser *,int nRebase,const void * pRebase)
```

Комментарий исходника

```
* CAPI3REF: Configure a changeset rebaser object.
* EXPERIMENTAL
*
* Configure the changeset rebaser object to rebase changesets according
* to the conflict resolutions described by buffer pRebase (size nRebase
* bytes), which must have been obtained from a previous call to
* sqlite3changeset_apply_v2().
```

<a id="sym-634287"></a>

## sqlite3rebaser_rebase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12080 · prototype

```
SQLITE_API int sqlite3rebaser_rebase(sqlite3_rebaser *,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Rebase a changeset
* EXPERIMENTAL
*
* Argument pIn must point to a buffer containing a changeset nIn bytes
* in size. This function allocates and populates a buffer with a copy
* of the changeset rebased according to the configuration of the
* rebaser object passed as the first argument. If successful, (*ppOut)
* is set to point to the new buffer containing the rebased changeset and
* (*pnOut) to its size in bytes and SQLITE_OK returned. It is the
* responsibility of the caller to eventually free the new buffer using
* sqlite3_free(). Otherwise, if an error occurs, (*ppOut) and (*pnOut)
* are set to zero and an SQLite error code returned.
```

<a id="sym-634288"></a>

## sqlite3rebaser_delete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12094 · prototype

```
SQLITE_API void sqlite3rebaser_delete(sqlite3_rebaser * p)
```

Комментарий исходника

```
* CAPI3REF: Delete a changeset rebaser object.
* EXPERIMENTAL
*
* Delete the changeset rebaser object and all associated resources. There
* should be one call to this function for each successful invocation
* of sqlite3rebaser_create().
```

<a id="sym-634289"></a>

## sqlite3changeset_apply_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12186 · prototype

```
SQLITE_API int sqlite3changeset_apply_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Streaming Versions of API functions.
*
* The six streaming API xxx_strm() functions serve similar purposes to the
* corresponding non-streaming API functions:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th>Streaming function<th>Non-streaming equivalent</th>
*   <tr><td>sqlite3changeset_apply_strm<td>[sqlite3changeset_apply]
*   <tr><td>sqlite3changeset_apply_strm_v2<td>[sqlite3changeset_apply_v2]
*   <tr><td>sqlite3changeset_concat_strm<td>[sqlite3changeset_concat]
*   <tr><td>sqlite3changeset_invert_strm<td>[sqlite3changeset_invert]
*   <tr><td>sqlite3changeset_start_strm<td>[sqlite3changeset_start]
*   <tr><td>sqlite3session_changeset_strm<td>[sqlite3session_changeset]
*   <tr><td>sqlite3session_patchset_strm<td>[sqlite3session_patchset]
* </table>
*
* Non-streaming functions that accept changesets (or patchsets) as input
* require that the entire changeset be stored in a single buffer in memory.
* Similarly, those that return a changeset or patchset do so by returning
* a pointer to a single large buffer allocated using sqlite3_malloc().
* Normally this is convenient. However, if an application running in a
* low-memory environment is required to handle very large changesets, the
* large contiguous memory allocations required can become onerous.
*
* In order to avoid this problem, instead of a single large buffer, input
* is passed to a streaming API functions by way of a callback function that
* the sessions module invokes to incrementally request input data as it is
* required. In all cases, a pair of API function parameters such as
*
*  <pre>
*  &nbsp;     int nChangeset,
*  &nbsp;     void *pChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xInput)(void *pIn, void *pData, int *pnData),
*  &nbsp;     void *pIn,
*  </pre>
*
* Each time the xInput callback is invoked by the sessions module, the first
* argument passed is a copy of the supplied pIn context pointer. The second
* argument, pData, points to a buffer (*pnData) bytes in size. Assuming no
* error occurs the xInput method should copy up to (*pnData) bytes of data
* into the buffer and set (*pnData) to the actual number of bytes copied
* before returning SQLITE_OK. If the input is completely exhausted, (*pnData)
* should be set to zero to indicate this. Or, if an error occurs, an SQLite
* error code should be returned. In all cases, if an xInput callback returns
* an error, all processing is abandoned and the streaming API function
* returns a copy of the error code to the caller.
*
* In the case of sqlite3changeset_start_strm(), the xInput callback may be
* invoked by the sessions module at any point during the lifetime of the
* iterator. If such an xInput callback returns an error, the iterator enters
* an error state, whereby all subsequent calls to iterator functions
* immediately fail with the same error code as returned by xInput.
*
* Similarly, streaming API functions that return changesets (or patchsets)
* return them in chunks by way of a callback function instead of via a
* pointer to a single large buffer. In this case, a pair of parameters such
* as:
*
*  <pre>
*  &nbsp;     int *pnChangeset,
*  &nbsp;     void **ppChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xOutput)(void *pOut, const void *pData, int nData),
*  &nbsp;     void *pOut
*  </pre>
*
* The xOutput callback is invoked zero or more times to return data to
* the application. The first parameter passed to each call is a copy of the
* pOut pointer supplied by the application. The second parameter, pData,
* points to a buffer nData bytes in size containing the chunk of output
* data being returned. If the xOutput callback successfully processes the
* supplied data, it should return SQLITE_OK to indicate success. Otherwise,
* it should return some other SQLite error code. In this case processing
* is immediately abandoned and the streaming API function returns a copy
* of the xOutput error code to the application.
*
* The sessions module never invokes an xOutput callback with the third
* parameter set to a value less than or equal to zero. Other than this,
* no guarantees are made as to the size of the chunks of data returned.
```

<a id="sym-634290"></a>

## sqlite3changeset_apply_v2_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12201 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634291"></a>

## sqlite3changeset_concat_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12218 · prototype

```
SQLITE_API int sqlite3changeset_concat_strm(int (* xInputA)(void * pIn,void * pData,int * pnData),void * pInA,int (* xInputB)(void * pIn,void * pData,int * pnData),void * pInB,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634292"></a>

## sqlite3changeset_invert_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12226 · prototype

```
SQLITE_API int sqlite3changeset_invert_strm(int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634293"></a>

## sqlite3changeset_start_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12232 · prototype

```
SQLITE_API int sqlite3changeset_start_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-634294"></a>

## sqlite3changeset_start_v2_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12237 · prototype

```
SQLITE_API int sqlite3changeset_start_v2_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634295"></a>

## sqlite3session_changeset_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12243 · prototype

```
SQLITE_API int sqlite3session_changeset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634296"></a>

## sqlite3session_patchset_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12248 · prototype

```
SQLITE_API int sqlite3session_patchset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634297"></a>

## sqlite3changegroup_add_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12253 · prototype

```
SQLITE_API int sqlite3changegroup_add_strm(sqlite3_changegroup *,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-634298"></a>

## sqlite3changegroup_output_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12257 · prototype

```
SQLITE_API int sqlite3changegroup_output_strm(sqlite3_changegroup *,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634299"></a>

## sqlite3rebaser_rebase_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12261 · prototype

```
SQLITE_API int sqlite3rebaser_rebase_strm(sqlite3_rebaser * pRebaser,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634300"></a>

## sqlite3session_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 12302 · prototype

```
SQLITE_API int sqlite3session_config(int op,void * pArg)
```

Комментарий исходника

```
* CAPI3REF: Configure global parameters
*
* The sqlite3session_config() interface is used to make global configuration
* changes to the sessions module in order to tune it to the specific needs
* of the application.
*
* The sqlite3session_config() interface is not threadsafe. If it is invoked
* while any other thread is inside any other sessions method then the
* results are undefined. Furthermore, if it is invoked after any sessions
* related objects have been created, the results are also undefined.
*
* The first argument to the sqlite3session_config() function must be one
* of the SQLITE_SESSION_CONFIG_XXX constants defined below. The
* interpretation of the (void*) value passed as the second parameter and
* the effect of calling this function depends on the value of the first
* parameter.
*
* <dl>
* <dt>SQLITE_SESSION_CONFIG_STRMSIZE<dd>
*    By default, the sessions module streaming interfaces attempt to input
*    and output data in approximately 1 KiB chunks. This operand may be used
*    to set and query the value of this configuration setting. The pointer
*    passed as the second argument must point to a value of type (int).
*    If this value is greater than 0, it is used as the new streaming data
*    chunk size for both input and output. Before returning, the (int) value
*    pointed to by pArg is set to the final value of the streaming interface
*    chunk size.
* </dl>
*
* This function returns SQLITE_OK if successful, or an SQLite error code
* otherwise.
```

<a id="sym-634301"></a>

## sqlite3_libversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 187 · prototype

```
SQLITE_API const char * sqlite3_libversion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634302"></a>

## sqlite3_sourceid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 188 · prototype

```
SQLITE_API const char * sqlite3_sourceid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634303"></a>

## sqlite3_libversion_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 189 · prototype

```
SQLITE_API int sqlite3_libversion_number(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634304"></a>

## sqlite3_compileoption_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 214 · prototype

```
SQLITE_API int sqlite3_compileoption_used(const char * zOptName)
```

[Одноимённые определения макроса](macros.md#macro-2350)

<a id="sym-634305"></a>

## sqlite3_compileoption_get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 215 · prototype

```
SQLITE_API const char * sqlite3_compileoption_get(int N)
```

[Одноимённые определения макроса](macros.md#macro-2349)

<a id="sym-634306"></a>

## sqlite3_threadsafe

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 257 · prototype

```
SQLITE_API int sqlite3_threadsafe(void)
```

Комментарий исходника

```
* CAPI3REF: Test To See If The Library Is Threadsafe
*
* ^The sqlite3_threadsafe() function returns zero if and only if
* SQLite was compiled with mutexing code omitted due to the
* [SQLITE_THREADSAFE] compile-time option being set to 0.
*
* SQLite can be compiled with or without mutexes.  When
* the [SQLITE_THREADSAFE] C preprocessor macro is 1 or 2, mutexes
* are enabled and SQLite is threadsafe.  When the
* [SQLITE_THREADSAFE] macro is 0,
* the mutexes are omitted.  Without the mutexes, it is not safe
* to use SQLite concurrently from more than one thread.
*
* Enabling mutexes incurs a measurable performance penalty.
* So if speed is of utmost importance, it makes sense to disable
* the mutexes.  But for maximum safety, mutexes should be enabled.
* ^The default behavior is for mutexes to be enabled.
*
* This interface can be used by an application to make sure that the
* version of SQLite that it is linking against was compiled with
* the desired setting of the [SQLITE_THREADSAFE] macro.
*
* This interface only reports on the compile-time mutex setting
* of the [SQLITE_THREADSAFE] flag.  If SQLite is compiled with
* SQLITE_THREADSAFE=1 or =2 then mutexes are enabled by default but
* can be fully or partially disabled using a call to [sqlite3_config()]
* with the verbs [SQLITE_CONFIG_SINGLETHREAD], [SQLITE_CONFIG_MULTITHREAD],
* or [SQLITE_CONFIG_SERIALIZED].  ^(The return value of the
* sqlite3_threadsafe() function shows only the compile-time setting of
* thread safety, not any run-time changes to that setting made by
* sqlite3_config(). In other words, the return value from sqlite3_threadsafe()
* is unchanged by calls to sqlite3_config().)^
*
* See the [threading mode] documentation for additional information.
```

<a id="sym-634307"></a>

## sqlite3_close

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 354 · prototype

```
SQLITE_API int sqlite3_close(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Closing A Database Connection
* DESTRUCTOR: sqlite3
*
* ^The sqlite3_close() and sqlite3_close_v2() routines are destructors
* for the [sqlite3] object.
* ^Calls to sqlite3_close() and sqlite3_close_v2() return [SQLITE_OK] if
* the [sqlite3] object is successfully destroyed and all associated
* resources are deallocated.
*
* Ideally, applications should [sqlite3_finalize | finalize] all
* [prepared statements], [sqlite3_blob_close | close] all [BLOB handles], and
* [sqlite3_backup_finish | finish] all [sqlite3_backup] objects associated
* with the [sqlite3] object prior to attempting to close the object.
* ^If the database connection is associated with unfinalized prepared
* statements, BLOB handlers, and/or unfinished sqlite3_backup objects then
* sqlite3_close() will leave the database connection open and return
* [SQLITE_BUSY]. ^If sqlite3_close_v2() is called with unfinalized prepared
* statements, unclosed BLOB handlers, and/or unfinished sqlite3_backups,
* it returns [SQLITE_OK] regardless, but instead of deallocating the database
* connection immediately, it marks the database connection as an unusable
* "zombie" and makes arrangements to automatically deallocate the database
* connection after all prepared statements are finalized, all BLOB handles
* are closed, and all backups have finished. The sqlite3_close_v2() interface
* is intended for use with host languages that are garbage collected, and
* where the order in which destructors are called is arbitrary.
*
* ^If an [sqlite3] object is destroyed while a transaction is open,
* the transaction is automatically rolled back.
*
* The C parameter to [sqlite3_close(C)] and [sqlite3_close_v2(C)]
* must be either a NULL
* pointer or an [sqlite3] object pointer obtained
* from [sqlite3_open()], [sqlite3_open16()], or
* [sqlite3_open_v2()], and not previously closed.
* ^Calling sqlite3_close() or sqlite3_close_v2() with a NULL pointer
* argument is a harmless no-op.
```

<a id="sym-634308"></a>

## sqlite3_close_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 355 · prototype

```
SQLITE_API int sqlite3_close_v2(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634309"></a>

## sqlite3_exec

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 426 · prototype

```
SQLITE_API int sqlite3_exec(sqlite3 *,const char * sql,int (* callback)(void *,int,char **,char **),void *,char ** errmsg)
```

Комментарий исходника

```
* CAPI3REF: One-Step Query Execution Interface
* METHOD: sqlite3
*
* The sqlite3_exec() interface is a convenience wrapper around
* [sqlite3_prepare_v2()], [sqlite3_step()], and [sqlite3_finalize()],
* that allows an application to run multiple statements of SQL
* without having to use a lot of C code.
*
* ^The sqlite3_exec() interface runs zero or more UTF-8 encoded,
* semicolon-separate SQL statements passed into its 2nd argument,
* in the context of the [database connection] passed in as its 1st
* argument.  ^If the callback function of the 3rd argument to
* sqlite3_exec() is not NULL, then it is invoked for each result row
* coming out of the evaluated SQL statements.  ^The 4th argument to
* sqlite3_exec() is relayed through to the 1st argument of each
* callback invocation.  ^If the callback pointer to sqlite3_exec()
* is NULL, then no callback is ever invoked and result rows are
* ignored.
*
* ^If an error occurs while evaluating the SQL statements passed into
* sqlite3_exec(), then execution of the current statement stops and
* subsequent statements are skipped.  ^If the 5th parameter to sqlite3_exec()
* is not NULL then any error message is written into memory obtained
* from [sqlite3_malloc()] and passed back through the 5th parameter.
* To avoid memory leaks, the application should invoke [sqlite3_free()]
* on error message strings returned through the 5th parameter of
* sqlite3_exec() after the error message string is no longer needed.
* ^If the 5th parameter to sqlite3_exec() is not NULL and no errors
* occur, then sqlite3_exec() sets the pointer in its 5th parameter to
* NULL before returning.
*
* ^If an sqlite3_exec() callback returns non-zero, the sqlite3_exec()
* routine returns SQLITE_ABORT without invoking the callback again and
* without running any subsequent SQL statements.
*
* ^The 2nd argument to the sqlite3_exec() callback function is the
* number of columns in the result.  ^The 3rd argument to the sqlite3_exec()
* callback is an array of pointers to strings obtained as if from
* [sqlite3_column_text()], one for each column.  ^If an element of a
* result row is NULL then the corresponding string pointer for the
* sqlite3_exec() callback is a NULL pointer.  ^The 4th argument to the
* sqlite3_exec() callback is an array of pointers to strings where each
* entry represents the name of corresponding result column as obtained
* from [sqlite3_column_name()].
*
* ^If the 2nd parameter to sqlite3_exec() is a NULL pointer, a pointer
* to an empty string, or a pointer that contains only whitespace and/or
* SQL comments, then no SQL statements are evaluated and the database
* is not changed.
*
* Restrictions:
*
* <ul>
* <li> The application must ensure that the 1st parameter to sqlite3_exec()
*      is a valid and open [database connection].
* <li> The application must not close the [database connection] specified by
*      the 1st parameter to sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not modify the SQL statement text passed into
*      the 2nd parameter of sqlite3_exec() while sqlite3_exec() is running.
* </ul>
```

<a id="sym-634310"></a>

## sqlite3_initialize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 1641 · prototype

```
SQLITE_API int sqlite3_initialize(void)
```

Комментарий исходника

```
* CAPI3REF: Initialize The SQLite Library
*
* ^The sqlite3_initialize() routine initializes the
* SQLite library.  ^The sqlite3_shutdown() routine
* deallocates any resources that were allocated by sqlite3_initialize().
* These routines are designed to aid in process initialization and
* shutdown on embedded systems.  Workstation applications using
* SQLite normally do not need to invoke either of these routines.
*
* A call to sqlite3_initialize() is an "effective" call if it is
* the first time sqlite3_initialize() is invoked during the lifetime of
* the process, or if it is the first time sqlite3_initialize() is invoked
* following a call to sqlite3_shutdown().  ^(Only an effective call
* of sqlite3_initialize() does any initialization.  All other calls
* are harmless no-ops.)^
*
* A call to sqlite3_shutdown() is an "effective" call if it is the first
* call to sqlite3_shutdown() since the last sqlite3_initialize().  ^(Only
* an effective call to sqlite3_shutdown() does any deinitialization.
* All other valid calls to sqlite3_shutdown() are harmless no-ops.)^
*
* The sqlite3_initialize() interface is threadsafe, but sqlite3_shutdown()
* is not.  The sqlite3_shutdown() interface must only be called from a
* single thread.  All open [database connections] must be closed and all
* other SQLite resources must be deallocated prior to invoking
* sqlite3_shutdown().
*
* Among other things, ^sqlite3_initialize() will invoke
* sqlite3_os_init().  Similarly, ^sqlite3_shutdown()
* will invoke sqlite3_os_end().
*
* ^The sqlite3_initialize() routine returns [SQLITE_OK] on success.
* ^If for some reason, sqlite3_initialize() is unable to initialize
* the library (perhaps it is unable to allocate a needed resource such
* as a mutex) it returns an [error code] other than [SQLITE_OK].
*
* ^The sqlite3_initialize() routine is called internally by many other
* SQLite interfaces so that an application usually does not need to
* invoke sqlite3_initialize() directly.  For example, [sqlite3_open()]
* calls sqlite3_initialize() so the SQLite library will be automatically
* initialized when [sqlite3_open()] is called if it has not be initialized
* already.  ^However, if SQLite is compiled with the [SQLITE_OMIT_AUTOINIT]
* compile-time option, then the automatic calls to sqlite3_initialize()
* are omitted and the application must call sqlite3_initialize() directly
* prior to using any other SQLite interface.  For maximum portability,
* it is recommended that applications always invoke sqlite3_initialize()
* directly prior to using any other SQLite interface.  Future releases
* of SQLite may require this.  In other words, the behavior exhibited
* when SQLite is compiled with [SQLITE_OMIT_AUTOINIT] might become the
* default behavior in some future release of SQLite.
*
* The sqlite3_os_init() routine does operating-system specific
* initialization of the SQLite library.  The sqlite3_os_end()
* routine undoes the effect of sqlite3_os_init().  Typical tasks
* performed by these routines include allocation or deallocation
* of static resources, initialization of global variables,
* setting up a default [sqlite3_vfs] module, or setting up
* a default configuration using [sqlite3_config()].
*
* The application should never invoke either sqlite3_os_init()
* or sqlite3_os_end() directly.  The application should only invoke
* sqlite3_initialize() and sqlite3_shutdown().  The sqlite3_os_init()
* interface is called automatically by sqlite3_initialize() and
* sqlite3_os_end() is called by sqlite3_shutdown().  Appropriate
* implementations for sqlite3_os_init() and sqlite3_os_end()
* are built into SQLite when it is compiled for Unix, Windows, or OS/2.
* When [custom builds | built for other platforms]
* (using the [SQLITE_OS_OTHER=1] compile-time
* option) the application must supply a suitable implementation for
* sqlite3_os_init() and sqlite3_os_end().  An application-supplied
* implementation of sqlite3_os_init() or sqlite3_os_end()
* must return [SQLITE_OK] on success and some other [error code] upon
* failure.
```

<a id="sym-634311"></a>

## sqlite3_shutdown

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 1642 · prototype

```
SQLITE_API int sqlite3_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634312"></a>

## sqlite3_os_init

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 1643 · prototype

```
SQLITE_API int sqlite3_os_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634313"></a>

## sqlite3_os_end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 1644 · prototype

```
SQLITE_API int sqlite3_os_end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634314"></a>

## sqlite3_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 1677 · prototype

```
SQLITE_API int sqlite3_config(int,...)
```

Комментарий исходника

```
* CAPI3REF: Configuring The SQLite Library
*
* The sqlite3_config() interface is used to make global configuration
* changes to SQLite in order to tune SQLite to the specific needs of
* the application.  The default configuration is recommended for most
* applications and so this routine is usually not necessary.  It is
* provided to support rare applications with unusual needs.
*
* <b>The sqlite3_config() interface is not threadsafe. The application
* must ensure that no other SQLite interfaces are invoked by other
* threads while sqlite3_config() is running.</b>
*
* The sqlite3_config() interface
* may only be invoked prior to library initialization using
* [sqlite3_initialize()] or after shutdown by [sqlite3_shutdown()].
* ^If sqlite3_config() is called after [sqlite3_initialize()] and before
* [sqlite3_shutdown()] then it will return SQLITE_MISUSE.
* Note, however, that ^sqlite3_config() can be called as part of the
* implementation of an application-defined [sqlite3_os_init()].
*
* The first argument to sqlite3_config() is an integer
* [configuration option] that determines
* what property of SQLite is to be configured.  Subsequent arguments
* vary depending on the [configuration option]
* in the first argument.
*
* ^When a configuration option is set, sqlite3_config() returns [SQLITE_OK].
* ^If the option is unknown or SQLite is unable to set the option
* then this routine returns a non-zero [error code].
```

<a id="sym-634315"></a>

## sqlite3_db_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 1696 · prototype

```
SQLITE_API int sqlite3_db_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Configure database connections
* METHOD: sqlite3
*
* The sqlite3_db_config() interface is used to make configuration
* changes to a [database connection].  The interface is similar to
* [sqlite3_config()] except that the changes apply to a single
* [database connection] (specified in the first argument).
*
* The second argument to sqlite3_db_config(D,V,...)  is the
* [SQLITE_DBCONFIG_LOOKASIDE | configuration verb] - an integer code
* that indicates what aspect of the [database connection] is being configured.
* Subsequent arguments vary depending on the configuration verb.
*
* ^Calls to sqlite3_db_config() return SQLITE_OK if and only if
* the call is considered successful.
```

<a id="sym-634316"></a>

## sqlite3_extended_result_codes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2466 · prototype

```
SQLITE_API int sqlite3_extended_result_codes(sqlite3 *,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extended Result Codes
* METHOD: sqlite3
*
* ^The sqlite3_extended_result_codes() routine enables or disables the
* [extended result codes] feature of SQLite. ^The extended result
* codes are disabled by default for historical compatibility.
```

<a id="sym-634317"></a>

## sqlite3_last_insert_rowid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2528 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_last_insert_rowid(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Last Insert Rowid
* METHOD: sqlite3
*
* ^Each entry in most SQLite tables (except for [WITHOUT ROWID] tables)
* has a unique 64-bit signed
* integer key called the [ROWID | "rowid"]. ^The rowid is always available
* as an undeclared column named ROWID, OID, or _ROWID_ as long as those
* names are not also used by explicitly declared columns. ^If
* the table has a column of type [INTEGER PRIMARY KEY] then that column
* is another alias for the rowid.
*
* ^The sqlite3_last_insert_rowid(D) interface usually returns the [rowid] of
* the most recent successful [INSERT] into a rowid table or [virtual table]
* on database connection D. ^Inserts into [WITHOUT ROWID] tables are not
* recorded. ^If no successful [INSERT]s into rowid tables have ever occurred
* on the database connection D, then sqlite3_last_insert_rowid(D) returns
* zero.
*
* As well as being set automatically as rows are inserted into database
* tables, the value returned by this function may be set explicitly by
* [sqlite3_set_last_insert_rowid()]
*
* Some virtual table implementations may INSERT rows into rowid tables as
* part of committing a transaction (e.g. to flush data accumulated in memory
* to disk). In this case subsequent calls to this function return the rowid
* associated with these internal INSERT operations, which leads to
* unintuitive results. Virtual table implementations that do write to rowid
* tables in this way can avoid this problem by restoring the original
* rowid value using [sqlite3_set_last_insert_rowid()] before returning
* control to the user.
*
* ^(If an [INSERT] occurs within a trigger then this routine will
* return the [rowid] of the inserted row as long as the trigger is
* running. Once the trigger program ends, the value returned
* by this routine reverts to what it was before the trigger was fired.)^
*
* ^An [INSERT] that fails due to a constraint violation is not a
* successful [INSERT] and does not change the value returned by this
* routine.  ^Thus INSERT OR FAIL, INSERT OR IGNORE, INSERT OR ROLLBACK,
* and INSERT OR ABORT make no changes to the return value of this
* routine when their insertion fails.  ^(When INSERT OR REPLACE
* encounters a constraint violation, it does not fail.  The
* INSERT continues to completion after deleting rows that caused
* the constraint problem so INSERT OR REPLACE will always change
* the return value of this interface.)^
*
* ^For the purposes of this routine, an [INSERT] is considered to
* be successful even if it is subsequently rolled back.
*
* This function is accessible to SQL statements via the
* [last_insert_rowid() SQL function].
*
* If a separate thread performs a new [INSERT] on the same
* database connection while the [sqlite3_last_insert_rowid()]
* function is running and thus changes the last insert [rowid],
* then the value returned by [sqlite3_last_insert_rowid()] is
* unpredictable and might not equal either the old or the new
* last insert [rowid].
```

<a id="sym-634318"></a>

## sqlite3_set_last_insert_rowid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2538 · prototype

```
SQLITE_API void sqlite3_set_last_insert_rowid(sqlite3 *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Set the Last Insert Rowid value.
* METHOD: sqlite3
*
* The sqlite3_set_last_insert_rowid(D, R) method allows the application to
* set the value returned by calling sqlite3_last_insert_rowid(D) to R
* without inserting a row into the database.
```

<a id="sym-634319"></a>

## sqlite3_changes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2599 · prototype

```
SQLITE_API int sqlite3_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Count The Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the number of rows modified, inserted or
* deleted by the most recently completed INSERT, UPDATE or DELETE
* statement on the database connection specified by the only parameter.
* The two functions are identical except for the type of the return value
* and that if the number of rows modified by the most recent INSERT, UPDATE
* or DELETE is greater than the maximum value supported by type "int", then
* the return value of sqlite3_changes() is undefined. ^Executing any other
* type of SQL statement does not modify the value returned by these functions.
*
* ^Only changes made directly by the INSERT, UPDATE or DELETE statement are
* considered - auxiliary changes caused by [CREATE TRIGGER | triggers],
* [foreign key actions] or [REPLACE] constraint resolution are not counted.
*
* Changes to a view that are intercepted by
* [INSTEAD OF trigger | INSTEAD OF triggers] are not counted. ^The value
* returned by sqlite3_changes() immediately after an INSERT, UPDATE or
* DELETE statement run on a view is always zero. Only changes made to real
* tables are counted.
*
* Things are more complicated if the sqlite3_changes() function is
* executed while a trigger program is running. This may happen if the
* program uses the [changes() SQL function], or if some other callback
* function invokes sqlite3_changes() directly. Essentially:
*
* <ul>
*   <li> ^(Before entering a trigger program the value returned by
*        sqlite3_changes() function is saved. After the trigger program
*        has finished, the original value is restored.)^
*
*   <li> ^(Within a trigger program each INSERT, UPDATE and DELETE
*        statement sets the value returned by sqlite3_changes()
*        upon completion as normal. Of course, this value will not include
*        any changes performed by sub-triggers, as the sqlite3_changes()
*        value will be saved and restored after each sub-trigger has run.)^
* </ul>
*
* ^This means that if the changes() SQL function (or similar) is used
* by the first INSERT, UPDATE or DELETE statement within a trigger, it
* returns the value as set when the calling statement began executing.
* ^If it is used by the second or subsequent such statement within a trigger
* program, the value returned reflects the number of rows modified by the
* previous INSERT, UPDATE or DELETE statement within the same trigger.
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_changes()] is running then the value returned
* is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_total_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* </ul>
```

<a id="sym-634320"></a>

## sqlite3_changes64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2600 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_changes64(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634321"></a>

## sqlite3_total_changes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2641 · prototype

```
SQLITE_API int sqlite3_total_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Total Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the total number of rows inserted, modified or
* deleted by all [INSERT], [UPDATE] or [DELETE] statements completed
* since the database connection was opened, including those executed as
* part of trigger programs. The two functions are identical except for the
* type of the return value and that if the number of rows modified by the
* connection exceeds the maximum value supported by type "int", then
* the return value of sqlite3_total_changes() is undefined. ^Executing
* any other type of SQL statement does not affect the value returned by
* sqlite3_total_changes().
*
* ^Changes made as part of [foreign key actions] are included in the
* count, but those made as part of REPLACE constraint resolution are
* not. ^Changes to a view that are intercepted by INSTEAD OF triggers
* are not counted.
*
* The [sqlite3_total_changes(D)] interface only reports the number
* of rows that changed due to SQL statement run against database
* connection D.  Any changes by other database connections are ignored.
* To detect changes against a database file from other database
* connections use the [PRAGMA data_version] command or the
* [SQLITE_FCNTL_DATA_VERSION] [file control].
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_total_changes()] is running then the value
* returned is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* <li> the [SQLITE_FCNTL_DATA_VERSION] [file control]
* </ul>
```

<a id="sym-634322"></a>

## sqlite3_total_changes64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2642 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_total_changes64(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634323"></a>

## sqlite3_interrupt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2679 · prototype

```
SQLITE_API void sqlite3_interrupt(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Interrupt A Long-Running Query
* METHOD: sqlite3
*
* ^This function causes any pending database operation to abort and
* return at its earliest opportunity. This routine is typically
* called in response to a user action such as pressing "Cancel"
* or Ctrl-C where the user wants a long query operation to halt
* immediately.
*
* ^It is safe to call this routine from a thread different from the
* thread that is currently running the database operation.  But it
* is not safe to call this routine with a [database connection] that
* is closed or might close before sqlite3_interrupt() returns.
*
* ^If an SQL operation is very nearly finished at the time when
* sqlite3_interrupt() is called, then it might not have an opportunity
* to be interrupted and might continue to completion.
*
* ^An SQL operation that is interrupted will return [SQLITE_INTERRUPT].
* ^If the interrupted SQL operation is an INSERT, UPDATE, or DELETE
* that is inside an explicit transaction, then the entire transaction
* will be rolled back automatically.
*
* ^The sqlite3_interrupt(D) call is in effect until all currently running
* SQL statements on [database connection] D complete.  ^Any new SQL statements
* that are started after the sqlite3_interrupt() call and before the
* running statement count reaches zero are interrupted as if they had been
* running prior to the sqlite3_interrupt() call.  ^New SQL statements
* that are started after the running statement count reaches zero are
* not effected by the sqlite3_interrupt().
* ^A call to sqlite3_interrupt(D) that occurs when there are no running
* SQL statements is a no-op and has no effect on SQL statements
* that are started after the sqlite3_interrupt() call returns.
```

<a id="sym-634324"></a>

## sqlite3_complete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2714 · prototype

```
SQLITE_API int sqlite3_complete(const char * sql)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Is Complete
*
* These routines are useful during command-line input to determine if the
* currently entered text seems to form a complete SQL statement or
* if additional input is needed before sending the text into
* SQLite for parsing.  ^These routines return 1 if the input string
* appears to be a complete SQL statement.  ^A statement is judged to be
* complete if it ends with a semicolon token and is not a prefix of a
* well-formed CREATE TRIGGER statement.  ^Semicolons that are embedded within
* string literals or quoted identifier names or comments are not
* independent tokens (they are part of the token in which they are
* embedded) and thus do not count as a statement terminator.  ^Whitespace
* and comments that follow the final semicolon are ignored.
*
* ^These routines return 0 if the statement is incomplete.  ^If a
* memory allocation fails, then SQLITE_NOMEM is returned.
*
* ^These routines do not parse the SQL statements thus
* will not detect syntactically incorrect SQL.
*
* ^(If SQLite has not been initialized using [sqlite3_initialize()] prior
* to invoking sqlite3_complete16() then sqlite3_initialize() is invoked
* automatically by sqlite3_complete16().  If that initialization fails,
* then the return value from sqlite3_complete16() will be non-zero
* regardless of whether or not the input SQL is complete.)^
*
* The input to [sqlite3_complete()] must be a zero-terminated
* UTF-8 string.
*
* The input to [sqlite3_complete16()] must be a zero-terminated
* UTF-16 string in native byte order.
```

<a id="sym-634325"></a>

## sqlite3_complete16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2715 · prototype

```
SQLITE_API int sqlite3_complete16(const void * sql)
```

Реализация для этой записи пока не установлена.

<a id="sym-634326"></a>

## sqlite3_busy_handler

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2776 · prototype

```
SQLITE_API int sqlite3_busy_handler(sqlite3 *,int (*)(void *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Register A Callback To Handle SQLITE_BUSY Errors
* KEYWORDS: {busy-handler callback} {busy handler}
* METHOD: sqlite3
*
* ^The sqlite3_busy_handler(D,X,P) routine sets a callback function X
* that might be invoked with argument P whenever
* an attempt is made to access a database table associated with
* [database connection] D when another thread
* or process has the table locked.
* The sqlite3_busy_handler() interface is used to implement
* [sqlite3_busy_timeout()] and [PRAGMA busy_timeout].
*
* ^If the busy callback is NULL, then [SQLITE_BUSY]
* is returned immediately upon encountering the lock.  ^If the busy callback
* is not NULL, then the callback might be invoked with two arguments.
*
* ^The first argument to the busy handler is a copy of the void* pointer which
* is the third argument to sqlite3_busy_handler().  ^The second argument to
* the busy handler callback is the number of times that the busy handler has
* been invoked previously for the same locking event.  ^If the
* busy callback returns 0, then no additional attempts are made to
* access the database and [SQLITE_BUSY] is returned
* to the application.
* ^If the callback returns non-zero, then another attempt
* is made to access the database and the cycle repeats.
*
* The presence of a busy handler does not guarantee that it will be invoked
* when there is lock contention. ^If SQLite determines that invoking the busy
* handler could result in a deadlock, it will go ahead and return [SQLITE_BUSY]
* to the application instead of invoking the
* busy handler.
* Consider a scenario where one process is holding a read lock that
* it is trying to promote to a reserved lock and
* a second process is holding a reserved lock that it is trying
* to promote to an exclusive lock.  The first process cannot proceed
* because it is blocked by the second and the second process cannot
* proceed because it is blocked by the first.  If both processes
* invoke the busy handlers, neither will make any progress.  Therefore,
* SQLite returns [SQLITE_BUSY] for the first process, hoping that this
* will induce the first process to release its read lock and allow
* the second process to proceed.
*
* ^The default busy callback is NULL.
*
* ^(There can only be a single busy handler defined for each
* [database connection].  Setting a new busy handler clears any
* previously set handler.)^  ^Note that calling [sqlite3_busy_timeout()]
* or evaluating [PRAGMA busy_timeout=N] will change the
* busy handler and thus clear any previously set busy handler.
*
* The busy callback should not take any actions which modify the
* database connection that invoked the busy handler.  In other words,
* the busy handler is not reentrant.  Any such actions
* result in undefined behavior.
*
* A busy handler must not close the database connection
* or [prepared statement] that invoked the busy handler.
```

<a id="sym-634327"></a>

## sqlite3_busy_timeout

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2799 · prototype

```
SQLITE_API int sqlite3_busy_timeout(sqlite3 *,int ms)
```

Комментарий исходника

```
* CAPI3REF: Set A Busy Timeout
* METHOD: sqlite3
*
* ^This routine sets a [sqlite3_busy_handler | busy handler] that sleeps
* for a specified amount of time when a table is locked.  ^The handler
* will sleep multiple times until at least "ms" milliseconds of sleeping
* have accumulated.  ^After at least "ms" milliseconds of sleeping,
* the handler returns 0 which causes [sqlite3_step()] to return
* [SQLITE_BUSY].
*
* ^Calling this routine with an argument less than or equal to zero
* turns off all busy handlers.
*
* ^(There can only be a single busy handler for a particular
* [database connection] at any given moment.  If another busy handler
* was defined  (using [sqlite3_busy_handler()]) prior to calling
* this routine, that other busy handler is cleared.)^
*
* See also:  [PRAGMA busy_timeout]
```

<a id="sym-634328"></a>

## sqlite3_get_table

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2874 · prototype

```
SQLITE_API int sqlite3_get_table(sqlite3 * db,const char * zSql,char *** pazResult,int * pnRow,int * pnColumn,char ** pzErrmsg)
```

Комментарий исходника

```
* CAPI3REF: Convenience Routines For Running Queries
* METHOD: sqlite3
*
* This is a legacy interface that is preserved for backwards compatibility.
* Use of this interface is not recommended.
*
* Definition: A <b>result table</b> is memory data structure created by the
* [sqlite3_get_table()] interface.  A result table records the
* complete query results from one or more queries.
*
* The table conceptually has a number of rows and columns.  But
* these numbers are not part of the result table itself.  These
* numbers are obtained separately.  Let N be the number of rows
* and M be the number of columns.
*
* A result table is an array of pointers to zero-terminated UTF-8 strings.
* There are (N+1)*M elements in the array.  The first M pointers point
* to zero-terminated strings that  contain the names of the columns.
* The remaining entries all point to query results.  NULL values result
* in NULL pointers.  All other values are in their UTF-8 zero-terminated
* string representation as returned by [sqlite3_column_text()].
*
* A result table might consist of one or more memory allocations.
* It is not safe to pass a result table directly to [sqlite3_free()].
* A result table should be deallocated using [sqlite3_free_table()].
*
* ^(As an example of the result table format, suppose a query result
* is as follows:
*
* <blockquote><pre>
*        Name        | Age
*        -----------------------
*        Alice       | 43
*        Bob         | 28
*        Cindy       | 21
* </pre></blockquote>
*
* There are two columns (M==2) and three rows (N==3).  Thus the
* result table has 8 entries.  Suppose the result table is stored
* in an array named azResult.  Then azResult holds this content:
*
* <blockquote><pre>
*        azResult&#91;0] = "Name";
*        azResult&#91;1] = "Age";
*        azResult&#91;2] = "Alice";
*        azResult&#91;3] = "43";
*        azResult&#91;4] = "Bob";
*        azResult&#91;5] = "28";
*        azResult&#91;6] = "Cindy";
*        azResult&#91;7] = "21";
* </pre></blockquote>)^
*
* ^The sqlite3_get_table() function evaluates one or more
* semicolon-separated SQL statements in the zero-terminated UTF-8
* string of its 2nd parameter and returns a result table to the
* pointer given in its 3rd parameter.
*
* After the application has finished with the result from sqlite3_get_table(),
* it must pass the result table pointer to sqlite3_free_table() in order to
* release the memory that was malloced.  Because of the way the
* [sqlite3_malloc()] happens within sqlite3_get_table(), the calling
* function must not try to call [sqlite3_free()] directly.  Only
* [sqlite3_free_table()] is able to release the memory properly and safely.
*
* The sqlite3_get_table() interface is implemented as a wrapper around
* [sqlite3_exec()].  The sqlite3_get_table() routine does not have access
* to any internal data structures of SQLite.  It uses only the public
* interface defined here.  As a consequence, errors that occur in the
* wrapper layer outside of the internal [sqlite3_exec()] call are not
* reflected in subsequent calls to [sqlite3_errcode()] or
* [sqlite3_errmsg()].
```

<a id="sym-634329"></a>

## sqlite3_free_table

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2882 · prototype

```
SQLITE_API void sqlite3_free_table(char ** result)
```

Реализация для этой записи пока не установлена.

<a id="sym-634330"></a>

## sqlite3_mprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2924 · prototype

```
SQLITE_API char * sqlite3_mprintf(const char *,...)
```

Комментарий исходника

```
* CAPI3REF: Formatted String Printing Functions
*
* These routines are work-alikes of the "printf()" family of functions
* from the standard C library.
* These routines understand most of the common formatting options from
* the standard library printf()
* plus some additional non-standard formats ([%q], [%Q], [%w], and [%z]).
* See the [built-in printf()] documentation for details.
*
* ^The sqlite3_mprintf() and sqlite3_vmprintf() routines write their
* results into memory obtained from [sqlite3_malloc64()].
* The strings returned by these two routines should be
* released by [sqlite3_free()].  ^Both routines return a
* NULL pointer if [sqlite3_malloc64()] is unable to allocate enough
* memory to hold the resulting string.
*
* ^(The sqlite3_snprintf() routine is similar to "snprintf()" from
* the standard C library.  The result is written into the
* buffer supplied as the second parameter whose size is given by
* the first parameter. Note that the order of the
* first two parameters is reversed from snprintf().)^  This is an
* historical accident that cannot be fixed without breaking
* backwards compatibility.  ^(Note also that sqlite3_snprintf()
* returns a pointer to its buffer instead of the number of
* characters actually written into the buffer.)^  We admit that
* the number of characters written would be a more useful return
* value but we cannot change the implementation of sqlite3_snprintf()
* now without breaking compatibility.
*
* ^As long as the buffer size is greater than zero, sqlite3_snprintf()
* guarantees that the buffer is always zero-terminated.  ^The first
* parameter "n" is the total size of the buffer, including space for
* the zero terminator.  So the longest string that can be completely
* written will be n-1 characters.
*
* ^The sqlite3_vsnprintf() routine is a varargs version of sqlite3_snprintf().
*
* See also:  [built-in printf()], [printf() SQL function]
```

<a id="sym-634331"></a>

## sqlite3_vmprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2925 · prototype

```
SQLITE_API char * sqlite3_vmprintf(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-634332"></a>

## sqlite3_snprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2926 · prototype

```
SQLITE_API char * sqlite3_snprintf(int,char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-634333"></a>

## sqlite3_vsnprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 2927 · prototype

```
SQLITE_API char * sqlite3_vsnprintf(int,char *,const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-634334"></a>

## sqlite3_malloc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3004 · prototype

```
SQLITE_API void * sqlite3_malloc(int)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocation Subsystem
*
* The SQLite core uses these three routines for all of its own
* internal memory allocation needs. "Core" in the previous sentence
* does not include operating-system specific [VFS] implementation.  The
* Windows VFS uses native malloc() and free() for some operations.
*
* ^The sqlite3_malloc() routine returns a pointer to a block
* of memory at least N bytes in length, where N is the parameter.
* ^If sqlite3_malloc() is unable to obtain sufficient free
* memory, it returns a NULL pointer.  ^If the parameter N to
* sqlite3_malloc() is zero or negative then sqlite3_malloc() returns
* a NULL pointer.
*
* ^The sqlite3_malloc64(N) routine works just like
* sqlite3_malloc(N) except that N is an unsigned 64-bit integer instead
* of a signed 32-bit integer.
*
* ^Calling sqlite3_free() with a pointer previously returned
* by sqlite3_malloc() or sqlite3_realloc() releases that memory so
* that it might be reused.  ^The sqlite3_free() routine is
* a no-op if is called with a NULL pointer.  Passing a NULL pointer
* to sqlite3_free() is harmless.  After being freed, memory
* should neither be read nor written.  Even reading previously freed
* memory might result in a segmentation fault or other severe error.
* Memory corruption, a segmentation fault, or other severe error
* might result if sqlite3_free() is called with a non-NULL pointer that
* was not obtained from sqlite3_malloc() or sqlite3_realloc().
*
* ^The sqlite3_realloc(X,N) interface attempts to resize a
* prior memory allocation X to be at least N bytes.
* ^If the X parameter to sqlite3_realloc(X,N)
* is a NULL pointer then its behavior is identical to calling
* sqlite3_malloc(N).
* ^If the N parameter to sqlite3_realloc(X,N) is zero or
* negative then the behavior is exactly the same as calling
* sqlite3_free(X).
* ^sqlite3_realloc(X,N) returns a pointer to a memory allocation
* of at least N bytes in size or NULL if insufficient memory is available.
* ^If M is the size of the prior allocation, then min(N,M) bytes
* of the prior allocation are copied into the beginning of buffer returned
* by sqlite3_realloc(X,N) and the prior allocation is freed.
* ^If sqlite3_realloc(X,N) returns NULL and N is positive, then the
* prior allocation is not freed.
*
* ^The sqlite3_realloc64(X,N) interfaces works the same as
* sqlite3_realloc(X,N) except that N is a 64-bit unsigned integer instead
* of a 32-bit signed integer.
*
* ^If X is a memory allocation previously obtained from sqlite3_malloc(),
* sqlite3_malloc64(), sqlite3_realloc(), or sqlite3_realloc64(), then
* sqlite3_msize(X) returns the size of that memory allocation in bytes.
* ^The value returned by sqlite3_msize(X) might be larger than the number
* of bytes requested when X was allocated.  ^If X is a NULL pointer then
* sqlite3_msize(X) returns zero.  If X points to something that is not
* the beginning of memory allocation, or if it points to a formerly
* valid memory allocation that has now been freed, then the behavior
* of sqlite3_msize(X) is undefined and possibly harmful.
*
* ^The memory returned by sqlite3_malloc(), sqlite3_realloc(),
* sqlite3_malloc64(), and sqlite3_realloc64()
* is always aligned to at least an 8 byte boundary, or to a
* 4 byte boundary if the [SQLITE_4_BYTE_ALIGNED_MALLOC] compile-time
* option is used.
*
* The pointer arguments to [sqlite3_free()] and [sqlite3_realloc()]
* must be either NULL or else pointers obtained from a prior
* invocation of [sqlite3_malloc()] or [sqlite3_realloc()] that have
* not yet been released.
*
* The application must not read or write any part of
* a block of memory after it has been released using
* [sqlite3_free()] or [sqlite3_realloc()].
```

<a id="sym-634335"></a>

## sqlite3_malloc64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3005 · prototype

```
SQLITE_API void * sqlite3_malloc64(sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634336"></a>

## sqlite3_realloc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3006 · prototype

```
SQLITE_API void * sqlite3_realloc(void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634337"></a>

## sqlite3_realloc64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3007 · prototype

```
SQLITE_API void * sqlite3_realloc64(void *,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634338"></a>

## sqlite3_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3008 · prototype

```
SQLITE_API void sqlite3_free(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634339"></a>

## sqlite3_msize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3009 · prototype

```
SQLITE_API sqlite3_uint64 sqlite3_msize(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634340"></a>

## sqlite3_memory_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3034 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_used(void)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocator Statistics
*
* SQLite provides these two interfaces for reporting on the status
* of the [sqlite3_malloc()], [sqlite3_free()], and [sqlite3_realloc()]
* routines, which form the built-in memory allocation subsystem.
*
* ^The [sqlite3_memory_used()] routine returns the number of bytes
* of memory currently outstanding (malloced but not freed).
* ^The [sqlite3_memory_highwater()] routine returns the maximum
* value of [sqlite3_memory_used()] since the high-water mark
* was last reset.  ^The values returned by [sqlite3_memory_used()] and
* [sqlite3_memory_highwater()] include any overhead
* added by SQLite in its implementation of [sqlite3_malloc()],
* but not overhead added by the any underlying system library
* routines that [sqlite3_malloc()] may call.
*
* ^The memory high-water mark is reset to the current value of
* [sqlite3_memory_used()] if and only if the parameter to
* [sqlite3_memory_highwater()] is true.  ^The value returned
* by [sqlite3_memory_highwater(1)] is the high-water mark
* prior to the reset.
```

<a id="sym-634341"></a>

## sqlite3_memory_highwater

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3035 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_highwater(int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-634342"></a>

## sqlite3_randomness

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3058 · prototype

```
SQLITE_API void sqlite3_randomness(int N,void * P)
```

Комментарий исходника

```
* CAPI3REF: Pseudo-Random Number Generator
*
* SQLite contains a high-quality pseudo-random number generator (PRNG) used to
* select random [ROWID | ROWIDs] when inserting new records into a table that
* already uses the largest possible [ROWID].  The PRNG is also used for
* the built-in random() and randomblob() SQL functions.  This interface allows
* applications to access the same PRNG for other purposes.
*
* ^A call to this routine stores N bytes of randomness into buffer P.
* ^The P parameter can be a NULL pointer.
*
* ^If this routine has not been previously called or if the previous
* call had N less than one or a NULL pointer for P, then the PRNG is
* seeded using randomness obtained from the xRandomness method of
* the default [sqlite3_vfs] object.
* ^If the previous call to this routine had an N of 1 or more and a
* non-NULL P then the pseudo-randomness is generated
* internally and without recourse to the [sqlite3_vfs] xRandomness
* method.
```

<a id="sym-634343"></a>

## sqlite3_set_authorizer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3149 · prototype

```
SQLITE_API int sqlite3_set_authorizer(sqlite3 *,int (* xAuth)(void *,int,const char *,const char *,const char *,const char *),void * pUserData)
```

Комментарий исходника

```
* CAPI3REF: Compile-Time Authorization Callbacks
* METHOD: sqlite3
* KEYWORDS: {authorizer callback}
*
* ^This routine registers an authorizer callback with a particular
* [database connection], supplied in the first argument.
* ^The authorizer callback is invoked as SQL statements are being compiled
* by [sqlite3_prepare()] or its variants [sqlite3_prepare_v2()],
* [sqlite3_prepare_v3()], [sqlite3_prepare16()], [sqlite3_prepare16_v2()],
* and [sqlite3_prepare16_v3()].  ^At various
* points during the compilation process, as logic is being created
* to perform various actions, the authorizer callback is invoked to
* see if those actions are allowed.  ^The authorizer callback should
* return [SQLITE_OK] to allow the action, [SQLITE_IGNORE] to disallow the
* specific action but allow the SQL statement to continue to be
* compiled, or [SQLITE_DENY] to cause the entire SQL statement to be
* rejected with an error.  ^If the authorizer callback returns
* any value other than [SQLITE_IGNORE], [SQLITE_OK], or [SQLITE_DENY]
* then the [sqlite3_prepare_v2()] or equivalent call that triggered
* the authorizer will fail with an error message.
*
* When the callback returns [SQLITE_OK], that means the operation
* requested is ok.  ^When the callback returns [SQLITE_DENY], the
* [sqlite3_prepare_v2()] or equivalent call that triggered the
* authorizer will fail with an error message explaining that
* access is denied.
*
* ^The first parameter to the authorizer callback is a copy of the third
* parameter to the sqlite3_set_authorizer() interface. ^The second parameter
* to the callback is an integer [SQLITE_COPY | action code] that specifies
* the particular action to be authorized. ^The third through sixth parameters
* to the callback are either NULL pointers or zero-terminated strings
* that contain additional details about the action to be authorized.
* Applications must always be prepared to encounter a NULL pointer in any
* of the third through the sixth parameters of the authorization callback.
*
* ^If the action code is [SQLITE_READ]
* and the callback returns [SQLITE_IGNORE] then the
* [prepared statement] statement is constructed to substitute
* a NULL value in place of the table column that would have
* been read if [SQLITE_OK] had been returned.  The [SQLITE_IGNORE]
* return can be used to deny an untrusted user access to individual
* columns of a table.
* ^When a table is referenced by a [SELECT] but no column values are
* extracted from that table (for example in a query like
* "SELECT count(*) FROM tab") then the [SQLITE_READ] authorizer callback
* is invoked once for that table with a column name that is an empty string.
* ^If the action code is [SQLITE_DELETE] and the callback returns
* [SQLITE_IGNORE] then the [DELETE] operation proceeds but the
* [truncate optimization] is disabled and all rows are deleted individually.
*
* An authorizer is used when [sqlite3_prepare | preparing]
* SQL statements from an untrusted source, to ensure that the SQL statements
* do not try to access data they are not allowed to see, or that they do not
* try to execute malicious statements that damage the database.  For
* example, an application may allow a user to enter arbitrary
* SQL queries for evaluation by a database.  But the application does
* not want the user to be able to make arbitrary changes to the
* database.  An authorizer could then be put in place while the
* user-entered SQL is being [sqlite3_prepare | prepared] that
* disallows everything except [SELECT] statements.
*
* Applications that need to process SQL from untrusted sources
* might also consider lowering resource limits using [sqlite3_limit()]
* and limiting database size using the [max_page_count] [PRAGMA]
* in addition to using an authorizer.
*
* ^(Only a single authorizer can be in place on a database connection
* at a time.  Each call to sqlite3_set_authorizer overrides the
* previous call.)^  ^Disable the authorizer by installing a NULL callback.
* The authorizer is disabled by default.
*
* The authorizer callback must not do anything that will modify
* the database connection that invoked the authorizer callback.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^When [sqlite3_prepare_v2()] is used to prepare a statement, the
* statement might be re-prepared during [sqlite3_step()] due to a
* schema change.  Hence, the application should ensure that the
* correct authorizer callback remains in place during the [sqlite3_step()].
*
* ^Note that the authorizer callback is invoked only during
* [sqlite3_prepare()] or its variants.  Authorization is not
* performed during statement evaluation in [sqlite3_step()], unless
* as stated in the previous paragraph, sqlite3_step() invokes
* sqlite3_prepare_v2() to reprepare a statement after a schema change.
```

<a id="sym-634344"></a>

## sqlite3_trace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3257 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_trace(sqlite3 *,void (* xTrace)(void *,const char *),void *)
```

Комментарий исходника

```
* CAPI3REF: Tracing And Profiling Functions
* METHOD: sqlite3
*
* These routines are deprecated. Use the [sqlite3_trace_v2()] interface
* instead of the routines described here.
*
* These routines register callback functions that can be used for
* tracing and profiling the execution of SQL statements.
*
* ^The callback function registered by sqlite3_trace() is invoked at
* various times when an SQL statement is being run by [sqlite3_step()].
* ^The sqlite3_trace() callback is invoked with a UTF-8 rendering of the
* SQL statement text as the statement first begins executing.
* ^(Additional sqlite3_trace() callbacks might occur
* as each triggered subprogram is entered.  The callbacks for triggers
* contain a UTF-8 SQL comment that identifies the trigger.)^
*
* The [SQLITE_TRACE_SIZE_LIMIT] compile-time option can be used to limit
* the length of [bound parameter] expansion in the output of sqlite3_trace().
*
* ^The callback function registered by sqlite3_profile() is invoked
* as each SQL statement finishes.  ^The profile callback contains
* the original statement text and an estimate of wall-clock time
* of how long that statement took to run.  ^The profile callback
* time is in units of nanoseconds, however the current implementation
* is only capable of millisecond resolution so the six least significant
* digits in the time are meaningless.  Future versions of SQLite
* might provide greater resolution on the profiler callback.  Invoking
* either [sqlite3_trace()] or [sqlite3_trace_v2()] will cancel the
* profile callback.
```

<a id="sym-634345"></a>

## sqlite3_profile

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3259 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_profile(sqlite3 *,void (* xProfile)(void *,const char *,sqlite3_uint64),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634346"></a>

## sqlite3_trace_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3348 · prototype

```
SQLITE_API int sqlite3_trace_v2(sqlite3 *,unsigned uMask,int (* xCallback)(unsigned,void *,void *,void *),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: SQL Trace Hook
* METHOD: sqlite3
*
* ^The sqlite3_trace_v2(D,M,X,P) interface registers a trace callback
* function X against [database connection] D, using property mask M
* and context pointer P.  ^If the X callback is
* NULL or if the M mask is zero, then tracing is disabled.  The
* M argument should be the bitwise OR-ed combination of
* zero or more [SQLITE_TRACE] constants.
*
* ^Each call to either sqlite3_trace() or sqlite3_trace_v2() overrides
* (cancels) any prior calls to sqlite3_trace() or sqlite3_trace_v2().
*
* ^The X callback is invoked whenever any of the events identified by
* mask M occur.  ^The integer return value from the callback is currently
* ignored, though this may change in future releases.  Callback
* implementations should return zero to ensure future compatibility.
*
* ^A trace callback is invoked with four arguments: callback(T,C,P,X).
* ^The T argument is one of the [SQLITE_TRACE]
* constants to indicate why the callback was invoked.
* ^The C argument is a copy of the context pointer.
* The P and X arguments are pointers whose meanings depend on T.
*
* The sqlite3_trace_v2() interface is intended to replace the legacy
* interfaces [sqlite3_trace()] and [sqlite3_profile()], both of which
* are deprecated.
```

<a id="sym-634347"></a>

## sqlite3_progress_handler

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3387 · prototype

```
SQLITE_API void sqlite3_progress_handler(sqlite3 *,int,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Query Progress Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_progress_handler(D,N,X,P) interface causes the callback
* function X to be invoked periodically during long running calls to
* [sqlite3_exec()], [sqlite3_step()] and [sqlite3_get_table()] for
* database connection D.  An example use for this
* interface is to keep a GUI updated during a large query.
*
* ^The parameter P is passed through as the only parameter to the
* callback function X.  ^The parameter N is the approximate number of
* [virtual machine instructions] that are evaluated between successive
* invocations of the callback X.  ^If N is less than one then the progress
* handler is disabled.
*
* ^Only a single progress handler may be defined at one time per
* [database connection]; setting a new progress handler cancels the
* old one.  ^Setting parameter X to NULL disables the progress handler.
* ^The progress handler is also disabled by setting N to a value less
* than 1.
*
* ^If the progress callback returns non-zero, the operation is
* interrupted.  This feature can be used to implement a
* "Cancel" button on a GUI progress dialog box.
*
* The progress handler callback must not do anything that will modify
* the database connection that invoked the progress handler.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
```

<a id="sym-634348"></a>

## sqlite3_open

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3662 · prototype

```
SQLITE_API int sqlite3_open(const char * filename,sqlite3 ** ppDb)
```

Комментарий исходника

```
**
** [[OPEN_NOFOLLOW]] ^(<dt>[SQLITE_OPEN_NOFOLLOW]</dt>
** <dd>The database filename is not allowed to contain a symbolic link</dd>
** </dl>)^
**
** If the 3rd parameter to sqlite3_open_v2() is not one of the
** required combinations shown above optionally combined with other
** [SQLITE_OPEN_READONLY | SQLITE_OPEN_* bits]
** then the behavior is undefined.  Historic versions of SQLite
** have silently ignored surplus bits in the flags parameter to
** sqlite3_open_v2(), however that behavior might not be carried through
** into future versions of SQLite and so applications should not rely
** upon it.  Note in particular that the SQLITE_OPEN_EXCLUSIVE flag is a no-op
** for sqlite3_open_v2().  The SQLITE_OPEN_EXCLUSIVE does *not* cause
** the open to fail if the database already exists.  The SQLITE_OPEN_EXCLUSIVE
** flag is intended for use by the [sqlite3_vfs|VFS interface] only, and not
** by sqlite3_open_v2().
**
** ^The fourth parameter to sqlite3_open_v2() is the name of the
** [sqlite3_vfs] object that defines the operating system interface that
** the new database connection should use.  ^If the fourth parameter is
** a NULL pointer then the default [sqlite3_vfs] object is used.
**
** ^If the filename is ":memory:", then a private, temporary in-memory database
** is created for the connection.  ^This in-memory database will vanish when
** the database connection is closed.  Future versions of SQLite might
** make use of additional special filenames that begin with the ":" character.
** It is recommended that when a database filename actually does begin with
** a ":" character you should prefix the filename with a pathname such as
** "./" to avoid ambiguity.
**
** ^If the filename is an empty string, then a private, temporary
** on-disk database will be created.  ^This private database will be
** automatically deleted as soon as the database connection is closed.
**
** [[URI filenames in sqlite3_open()]] <h3>URI Filenames</h3>
**
** ^If [URI filename] interpretation is enabled, and the filename argument
** begins with "file:", then the filename is interpreted as a URI. ^URI
** filename interpretation is enabled if the [SQLITE_OPEN_URI] flag is
** set in the third argument to sqlite3_open_v2(), or if it has
** been enabled globally using the [SQLITE_CONFIG_URI] option with the
** [sqlite3_config()] method or by the [SQLITE_USE_URI] compile-time option.
** URI filename interpretation is turned off
** by default, but future releases of SQLite might enable URI filename
** interpretation by default.  See "[URI filenames]" for additional
** information.
**
** URI filenames are parsed according to RFC 3986. ^If the URI contains an
** authority, then it must be either an empty string or the string
** "localhost". ^If the authority is not an empty string or "localhost", an
** error is returned to the caller. ^The fragment component of a URI, if
** present, is ignored.
**
** ^SQLite uses the path component of the URI as the name of the disk file
** which contains the database. ^If the path begins with a '/' character,
** then it is interpreted as an absolute path. ^If the path does not begin
** with a '/' (meaning that the authority section is omitted from the URI)
** then the path is interpreted as a relative path.
** ^(On windows, the first component of an absolute path
** is a drive specification (e.g. "C:").)^
**
** [[core URI query parameters]]
** The query component of a URI may contain parameters that are interpreted
** either by SQLite itself, or by a [VFS | custom VFS implementation].
** SQLite and its built-in [VFSes] interpret the
** following query parameters:
**
** <ul>
**   <li> <b>vfs</b>: ^The "vfs" parameter may be used to specify the name of
**     a VFS object that provides the operating system interface that should
**     be used to access the database file on disk. ^If this option is set to
**     an empty string the default VFS object is used. ^Specifying an unknown
**     VFS is an error. ^If sqlite3_open_v2() is used and the vfs option is
**     present, then the VFS specified by the option takes precedence over
**     the value passed as the fourth parameter to sqlite3_open_v2().
**
**   <li> <b>mode</b>: ^(The mode parameter may be set to either "ro", "rw",
**     "rwc", or "memory". Attempting to set it to any other value is
**     an error)^.
**     ^If "ro" is specified, then the database is opened for read-only
**     access, just as if the [SQLITE_OPEN_READONLY] flag had been set in the
**     third argument to sqlite3_open_v2(). ^If the mode option is set to
**     "rw", then the database is opened for read-write (but not create)
**     access, as if SQLITE_OPEN_READWRITE (but not SQLITE_OPEN_CREATE) had
**     been set. ^Value "rwc" is equivalent to setting both
**     SQLITE_OPEN_READWRITE and SQLITE_OPEN_CREATE.  ^If the mode option is
**     set to "memory" then a pure [in-memory database] that never reads
**     or writes from disk is used. ^It is an error to specify a value for
**     the mode parameter that is less restrictive than that specified by
**     the flags passed in the third parameter to sqlite3_open_v2().
**
**   <li> <b>cache</b>: ^The cache parameter may be set to either "shared" or
**     "private". ^Setting it to "shared" is equivalent to setting the
**     SQLITE_OPEN_SHAREDCACHE bit in the flags argument passed to
**     sqlite3_open_v2(). ^Setting the cache parameter to "private" is
**     equivalent to setting the SQLITE_OPEN_PRIVATECACHE bit.
**     ^If sqlite3_open_v2() is used and the "cache" parameter is present in
**     a URI filename, its value overrides any behavior requested by setting
**     SQLITE_OPEN_PRIVATECACHE or SQLITE_OPEN_SHAREDCACHE flag.
**
**  <li> <b>psow</b>: ^The psow parameter indicates whether or not the
**     [powersafe overwrite] property does or does not apply to the
**     storage media on which the database file resides.
**
**  <li> <b>nolock</b>: ^The nolock parameter is a boolean query parameter
**     which if set disables file locking in rollback journal modes.  This
**     is useful for accessing a database on a filesystem that does not
**     support locking.  Caution:  Database corruption might result if two
**     or more processes write to the same database and any one of those
**     processes uses nolock=1.
**
**  <li> <b>immutable</b>: ^The immutable parameter is a boolean query
**     parameter that indicates that the database file is stored on
**     read-only media.  ^When immutable is set, SQLite assumes that the
**     database file cannot be changed, even by a process with higher
**     privilege, and so the database is opened read-only and all locking
**     and change detection is disabled.  Caution: Setting the immutable
**     property on a database file that does in fact change can result
**     in incorrect query results and/or [SQLITE_CORRUPT] errors.
**     See also: [SQLITE_IOCAP_IMMUTABLE].
**
** </ul>
**
** ^Specifying an unknown parameter in the query component of a URI is not an
** error.  Future versions of SQLite might understand additional query
** parameters.  See "[query parameters with special meaning to SQLite]" for
** additional information.
**
** [[URI filename examples]] <h3>URI filename examples</h3>
**
** <table border="1" align=center cellpadding=5>
** <tr><th> URI filenames <th> Results
** <tr><td> file:data.db <td>
**          Open the file "data.db" in the current directory.
** <tr><td> file:/home/fred/data.db<br>
**          file:///home/fred/data.db <br>
**          file://localhost/home/fred/data.db <br> <td>
**          Open the database file "/home/fred/data.db".
** <tr><td> file://darkstar/home/fred/data.db <td>
**          An error. "darkstar" is not a recognized authority.
** <tr><td style="white-space:nowrap">
**          file:///C:/Documents%20and%20Settings/fred/Desktop/data.db
**     <td> Windows only: Open the file "data.db" on fred's desktop on drive
**          C:. Note that the %20 escaping in this example is not strictly
**          necessary - space characters can be used literally
**          in URI filenames.
** <tr><td> file:data.db?mode=ro&cache=private <td>
**          Open file "data.db" in the current directory for read-only access.
**          Regardless of whether or not shared-cache mode is enabled by
**          default, use a private cache.
** <tr><td> file:/home/fred/data.db?vfs=unix-dotfile <td>
**          Open file "/home/fred/data.db". Use the special VFS "unix-dotfile"
**          that uses dot-files in place of posix advisory locking.
** <tr><td> file:data.db?mode=readonly <td>
**          An error. "readonly" is not a valid option for the "mode" parameter.
**          Use "ro" instead:  "file:data.db?mode=ro".
** </table>
**
** ^URI hexadecimal escape sequences (%HH) are supported within the path and
** query components of a URI. A hexadecimal escape sequence consists of a
** percent sign - "%" - followed by exactly two hexadecimal digits
** specifying an octet value. ^Before the path or query components of a
** URI filename are interpreted, they are encoded using UTF-8 and all
** hexadecimal escape sequences replaced by a single byte containing the
** corresponding octet. If this process generates an invalid UTF-8 encoding,
** the results are undefined.
**
** <b>Note to Windows users:</b>  The encoding used for the filename argument
** of sqlite3_open() and sqlite3_open_v2() must be UTF-8, not whatever
** codepage is currently defined.  Filenames containing international
** characters must be converted to UTF-8 prior to passing them into
** sqlite3_open() or sqlite3_open_v2().
**
** <b>Note to Windows Runtime users:</b>  The temporary directory must be set
** prior to calling sqlite3_open() or sqlite3_open_v2().  Otherwise, various
** features that require the use of temporary files may fail.
**
** See also: [sqlite3_temp_directory]
*/
```

<a id="sym-634349"></a>

## sqlite3_open16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3666 · prototype

```
SQLITE_API int sqlite3_open16(const void * filename,sqlite3 ** ppDb)
```

Реализация для этой записи пока не установлена.

<a id="sym-634350"></a>

## sqlite3_open_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3670 · prototype

```
SQLITE_API int sqlite3_open_v2(const char * filename,sqlite3 ** ppDb,int flags,const char * zVfs)
```

Реализация для этой записи пока не установлена.

<a id="sym-634351"></a>

## sqlite3_uri_parameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3743 · prototype

```
SQLITE_API const char * sqlite3_uri_parameter(sqlite3_filename z,const char * zParam)
```

Комментарий исходника

```
* CAPI3REF: Obtain Values For URI Parameters
*
* These are utility routines, useful to [VFS|custom VFS implementations],
* that check if a database file was a URI that contained a specific query
* parameter, and if so obtains the value of that query parameter.
*
* The first parameter to these interfaces (hereafter referred to
* as F) must be one of:
* <ul>
* <li> A database filename pointer created by the SQLite core and
* passed into the xOpen() method of a VFS implemention, or
* <li> A filename obtained from [sqlite3_db_filename()], or
* <li> A new filename constructed using [sqlite3_create_filename()].
* </ul>
* If the F parameter is not one of the above, then the behavior is
* undefined and probably undesirable.  Older versions of SQLite were
* more tolerant of invalid F parameters than newer versions.
*
* If F is a suitable filename (as described in the previous paragraph)
* and if P is the name of the query parameter, then
* sqlite3_uri_parameter(F,P) returns the value of the P
* parameter if it exists or a NULL pointer if P does not appear as a
* query parameter on F.  If P is a query parameter of F and it
* has no explicit value, then sqlite3_uri_parameter(F,P) returns
* a pointer to an empty string.
*
* The sqlite3_uri_boolean(F,P,B) routine assumes that P is a boolean
* parameter and returns true (1) or false (0) according to the value
* of P.  The sqlite3_uri_boolean(F,P,B) routine returns true (1) if the
* value of query parameter P is one of "yes", "true", or "on" in any
* case or if the value begins with a non-zero number.  The
* sqlite3_uri_boolean(F,P,B) routines returns false (0) if the value of
* query parameter P is one of "no", "false", or "off" in any case or
* if the value begins with a numeric zero.  If P is not a query
* parameter on F or if the value of P does not match any of the
* above, then sqlite3_uri_boolean(F,P,B) returns (B!=0).
*
* The sqlite3_uri_int64(F,P,D) routine converts the value of P into a
* 64-bit signed integer and returns that integer, or D if P does not
* exist.  If the value of P is something other than an integer, then
* zero is returned.
*
* The sqlite3_uri_key(F,N) returns a pointer to the name (not
* the value) of the N-th query parameter for filename F, or a NULL
* pointer if N is less than zero or greater than the number of query
* parameters minus 1.  The N value is zero-based so N should be 0 to obtain
* the name of the first query parameter, 1 for the second parameter, and
* so forth.
*
* If F is a NULL pointer, then sqlite3_uri_parameter(F,P) returns NULL and
* sqlite3_uri_boolean(F,P,B) returns B.  If F is not a NULL pointer and
* is not a database file pathname pointer that the SQLite core passed
* into the xOpen VFS method, then the behavior of this routine is undefined
* and probably undesirable.
*
* Beginning with SQLite [version 3.31.0] ([dateof:3.31.0]) the input F
* parameter can also be the name of a rollback journal file or WAL file
* in addition to the main database file.  Prior to version 3.31.0, these
* routines would only work if F was the name of the main database file.
* When the F parameter is the name of the rollback journal or WAL file,
* it has access to all the same query parameters as were found on the
* main database file.
*
* See the [URI filename] documentation for additional information.
```

<a id="sym-634352"></a>

## sqlite3_uri_boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3744 · prototype

```
SQLITE_API int sqlite3_uri_boolean(sqlite3_filename z,const char * zParam,int bDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-634353"></a>

## sqlite3_uri_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3745 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_uri_int64(sqlite3_filename,const char *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634354"></a>

## sqlite3_uri_key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3746 · prototype

```
SQLITE_API const char * sqlite3_uri_key(sqlite3_filename z,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634355"></a>

## sqlite3_filename_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3775 · prototype

```
SQLITE_API const char * sqlite3_filename_database(sqlite3_filename)
```

Комментарий исходника

```
* CAPI3REF:  Translate filenames
*
* These routines are available to [VFS|custom VFS implementations] for
* translating filenames between the main database file, the journal file,
* and the WAL file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, then sqlite3_filename_database(F)
* returns the name of the corresponding database file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, or if F is a database filename
* obtained from [sqlite3_db_filename()], then sqlite3_filename_journal(F)
* returns the name of the corresponding rollback journal file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* that was passed by the SQLite core into the VFS, or if F is a database
* filename obtained from [sqlite3_db_filename()], then
* sqlite3_filename_wal(F) returns the name of the corresponding
* WAL file.
*
* In all of the above, if F is not the name of a database, journal or WAL
* filename passed into the VFS from the SQLite core and F is not the
* return value from [sqlite3_db_filename()], then the result is
* undefined and is likely a memory access violation.
```

<a id="sym-634356"></a>

## sqlite3_filename_journal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3776 · prototype

```
SQLITE_API const char * sqlite3_filename_journal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-634357"></a>

## sqlite3_filename_wal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3777 · prototype

```
SQLITE_API const char * sqlite3_filename_wal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-634358"></a>

## sqlite3_database_file_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3796 · prototype

```
SQLITE_API sqlite3_file * sqlite3_database_file_object(const char *)
```

Комментарий исходника

```
* CAPI3REF:  Database File Corresponding To A Journal
*
* ^If X is the name of a rollback or WAL-mode journal file that is
* passed into the xOpen method of [sqlite3_vfs], then
* sqlite3_database_file_object(X) returns a pointer to the [sqlite3_file]
* object that represents the main database file.
*
* This routine is intended for use in custom [VFS] implementations
* only.  It is not a general-purpose interface.
* The argument sqlite3_file_object(X) must be a filename pointer that
* has been passed into [sqlite3_vfs].xOpen method where the
* flags parameter to xOpen contains one of the bits
* [SQLITE_OPEN_MAIN_JOURNAL] or [SQLITE_OPEN_WAL].  Any other use
* of this routine results in undefined and probably undesirable
* behavior.
```

<a id="sym-634359"></a>

## sqlite3_create_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3843 · prototype

```
SQLITE_API sqlite3_filename sqlite3_create_filename(const char * zDatabase,const char * zJournal,const char * zWal,int nParam,const char ** azParam)
```

Комментарий исходника

```
* CAPI3REF: Create and Destroy VFS Filenames
*
* These interfces are provided for use by [VFS shim] implementations and
* are not useful outside of that context.
*
* The sqlite3_create_filename(D,J,W,N,P) allocates memory to hold a version of
* database filename D with corresponding journal file J and WAL file W and
* with N URI parameters key/values pairs in the array P.  The result from
* sqlite3_create_filename(D,J,W,N,P) is a pointer to a database filename that
* is safe to pass to routines like:
* <ul>
* <li> [sqlite3_uri_parameter()],
* <li> [sqlite3_uri_boolean()],
* <li> [sqlite3_uri_int64()],
* <li> [sqlite3_uri_key()],
* <li> [sqlite3_filename_database()],
* <li> [sqlite3_filename_journal()], or
* <li> [sqlite3_filename_wal()].
* </ul>
* If a memory allocation error occurs, sqlite3_create_filename() might
* return a NULL pointer.  The memory obtained from sqlite3_create_filename(X)
* must be released by a corresponding call to sqlite3_free_filename(Y).
*
* The P parameter in sqlite3_create_filename(D,J,W,N,P) should be an array
* of 2*N pointers to strings.  Each pair of pointers in this array corresponds
* to a key and value for a query parameter.  The P parameter may be a NULL
* pointer if N is zero.  None of the 2*N pointers in the P array may be
* NULL pointers and key pointers should not be empty strings.
* None of the D, J, or W parameters to sqlite3_create_filename(D,J,W,N,P) may
* be NULL pointers, though they can be empty strings.
*
* The sqlite3_free_filename(Y) routine releases a memory allocation
* previously obtained from sqlite3_create_filename().  Invoking
* sqlite3_free_filename(Y) where Y is a NULL pointer is a harmless no-op.
*
* If the Y parameter to sqlite3_free_filename(Y) is anything other
* than a NULL pointer or a pointer previously acquired from
* sqlite3_create_filename(), then bad things such as heap
* corruption or segfaults may occur. The value Y should not be
* used again after sqlite3_free_filename(Y) has been called.  This means
* that if the [sqlite3_vfs.xOpen()] method of a VFS has been called using Y,
* then the corresponding [sqlite3_module.xClose() method should also be
* invoked prior to calling sqlite3_free_filename(Y).
```

<a id="sym-634360"></a>

## sqlite3_free_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3850 · prototype

```
SQLITE_API void sqlite3_free_filename(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-634361"></a>

## sqlite3_errcode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3912 · prototype

```
SQLITE_API int sqlite3_errcode(sqlite3 * db)
```

Комментарий исходника

```
* CAPI3REF: Error Codes And Messages
* METHOD: sqlite3
*
* ^If the most recent sqlite3_* API call associated with
* [database connection] D failed, then the sqlite3_errcode(D) interface
* returns the numeric [result code] or [extended result code] for that
* API call.
* ^The sqlite3_extended_errcode()
* interface is the same except that it always returns the
* [extended result code] even when extended result codes are
* disabled.
*
* The values returned by sqlite3_errcode() and/or
* sqlite3_extended_errcode() might change with each API call.
* Except, there are some interfaces that are guaranteed to never
* change the value of the error code.  The error-code preserving
* interfaces include the following:
*
* <ul>
* <li> sqlite3_errcode()
* <li> sqlite3_extended_errcode()
* <li> sqlite3_errmsg()
* <li> sqlite3_errmsg16()
* <li> sqlite3_error_offset()
* </ul>
*
* ^The sqlite3_errmsg() and sqlite3_errmsg16() return English-language
* text that describes the error, as either UTF-8 or UTF-16 respectively.
* ^(Memory to hold the error message string is managed internally.
* The application does not need to worry about freeing the result.
* However, the error string might be overwritten or deallocated by
* subsequent calls to other SQLite interface functions.)^
*
* ^The sqlite3_errstr() interface returns the English-language text
* that describes the [result code], as UTF-8.
* ^(Memory to hold the error message string is managed internally
* and must not be freed by the application)^.
*
* ^If the most recent error references a specific token in the input
* SQL, the sqlite3_error_offset() interface returns the byte offset
* of the start of that token.  ^The byte offset returned by
* sqlite3_error_offset() assumes that the input SQL is UTF8.
* ^If the most recent error does not reference a specific token in the input
* SQL, then the sqlite3_error_offset() function returns -1.
*
* When the serialized [threading mode] is in use, it might be the
* case that a second error occurs on a separate thread in between
* the time of the first error and the call to these interfaces.
* When that happens, the second error will be reported since these
* interfaces always report the most recent result.  To avoid
* this, each thread can obtain exclusive use of the [database connection] D
* by invoking [sqlite3_mutex_enter]([sqlite3_db_mutex](D)) before beginning
* to use D and invoking [sqlite3_mutex_leave]([sqlite3_db_mutex](D)) after
* all calls to the interfaces listed here are completed.
*
* If an interface fails with SQLITE_MISUSE, that means the interface
* was invoked incorrectly by the application.  In that case, the
* error code and message may or may not be set.
```

<a id="sym-634362"></a>

## sqlite3_extended_errcode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3913 · prototype

```
SQLITE_API int sqlite3_extended_errcode(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-634363"></a>

## sqlite3_errmsg

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3914 · prototype

```
SQLITE_API const char * sqlite3_errmsg(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634364"></a>

## sqlite3_errmsg16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3915 · prototype

```
SQLITE_API const void * sqlite3_errmsg16(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634365"></a>

## sqlite3_errstr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3916 · prototype

```
SQLITE_API const char * sqlite3_errstr(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634366"></a>

## sqlite3_error_offset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3917 · prototype

```
SQLITE_API int sqlite3_error_offset(sqlite3 * db)
```

Реализация для этой записи пока не установлена.

<a id="sym-634367"></a>

## sqlite3_limit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 3985 · prototype

```
SQLITE_API int sqlite3_limit(sqlite3 *,int id,int newVal)
```

Комментарий исходника

```
* CAPI3REF: Run-time Limits
* METHOD: sqlite3
*
* ^(This interface allows the size of various constructs to be limited
* on a connection by connection basis.  The first parameter is the
* [database connection] whose limit is to be set or queried.  The
* second parameter is one of the [limit categories] that define a
* class of constructs to be size limited.  The third parameter is the
* new limit for that construct.)^
*
* ^If the new limit is a negative number, the limit is unchanged.
* ^(For each limit category SQLITE_LIMIT_<i>NAME</i> there is a
* [limits | hard upper bound]
* set at compile-time by a C preprocessor macro called
* [limits | SQLITE_MAX_<i>NAME</i>].
* (The "_LIMIT_" in the name is changed to "_MAX_".))^
* ^Attempts to increase a limit above its hard upper bound are
* silently truncated to the hard upper bound.
*
* ^Regardless of whether or not the limit was changed, the
* [sqlite3_limit()] interface returns the prior value of the limit.
* ^Hence, to find the current value of a limit without changing it,
* simply invoke this interface with the third parameter set to -1.
*
* Run-time limits are intended for use in applications that manage
* both their own internal database and also databases that are controlled
* by untrusted external sources.  An example application might be a
* web browser that has its own databases for storing history and
* separate databases controlled by JavaScript applications downloaded
* off the Internet.  The internal databases can be given the
* large, default limits.  Databases managed by external sources can
* be given much smaller limits designed to prevent a denial of service
* attack.  Developers might also want to use the [sqlite3_set_authorizer()]
* interface to further control untrusted SQL.  The size of the database
* created by an untrusted script can be contained using the
* [max_page_count] [PRAGMA].
*
* New run-time limit categories may be added in future releases.
```

<a id="sym-634368"></a>

## sqlite3_prepare

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4195 · prototype

```
SQLITE_API int sqlite3_prepare(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Комментарий исходника

```
* CAPI3REF: Compiling An SQL Statement
* KEYWORDS: {SQL statement compiler}
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_stmt
*
* To execute an SQL statement, it must first be compiled into a byte-code
* program using one of these routines.  Or, in other words, these routines
* are constructors for the [prepared statement] object.
*
* The preferred routine to use is [sqlite3_prepare_v2()].  The
* [sqlite3_prepare()] interface is legacy and should be avoided.
* [sqlite3_prepare_v3()] has an extra "prepFlags" option that is used
* for special purposes.
*
* The use of the UTF-8 interfaces is preferred, as SQLite currently
* does all parsing using UTF-8.  The UTF-16 interfaces are provided
* as a convenience.  The UTF-16 interfaces work by converting the
* input text into UTF-8, then invoking the corresponding UTF-8 interface.
*
* The first argument, "db", is a [database connection] obtained from a
* prior successful call to [sqlite3_open()], [sqlite3_open_v2()] or
* [sqlite3_open16()].  The database connection must not have been closed.
*
* The second argument, "zSql", is the statement to be compiled, encoded
* as either UTF-8 or UTF-16.  The sqlite3_prepare(), sqlite3_prepare_v2(),
* and sqlite3_prepare_v3()
* interfaces use UTF-8, and sqlite3_prepare16(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() use UTF-16.
*
* ^If the nByte argument is negative, then zSql is read up to the
* first zero terminator. ^If nByte is positive, then it is the
* number of bytes read from zSql.  ^If nByte is zero, then no prepared
* statement is generated.
* If the caller knows that the supplied string is nul-terminated, then
* there is a small performance advantage to passing an nByte parameter that
* is the number of bytes in the input string <i>including</i>
* the nul-terminator.
*
* ^If pzTail is not NULL then *pzTail is made to point to the first byte
* past the end of the first SQL statement in zSql.  These routines only
* compile the first statement in zSql, so *pzTail is left pointing to
* what remains uncompiled.
*
* ^*ppStmt is left pointing to a compiled [prepared statement] that can be
* executed using [sqlite3_step()].  ^If there is an error, *ppStmt is set
* to NULL.  ^If the input text contains no SQL (if the input is an empty
* string or a comment) then *ppStmt is set to NULL.
* The calling procedure is responsible for deleting the compiled
* SQL statement using [sqlite3_finalize()] after it has finished with it.
* ppStmt may not be NULL.
*
* ^On success, the sqlite3_prepare() family of routines return [SQLITE_OK];
* otherwise an [error code] is returned.
*
* The sqlite3_prepare_v2(), sqlite3_prepare_v3(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() interfaces are recommended for all new programs.
* The older interfaces (sqlite3_prepare() and sqlite3_prepare16())
* are retained for backwards compatibility, but their use is discouraged.
* ^In the "vX" interfaces, the prepared statement
* that is returned (the [sqlite3_stmt] object) contains a copy of the
* original SQL text. This causes the [sqlite3_step()] interface to
* behave differently in three ways:
*
* <ol>
* <li>
* ^If the database schema changes, instead of returning [SQLITE_SCHEMA] as it
* always used to do, [sqlite3_step()] will automatically recompile the SQL
* statement and try to run it again. As many as [SQLITE_MAX_SCHEMA_RETRY]
* retries will occur before sqlite3_step() gives up and returns an error.
* </li>
*
* <li>
* ^When an error occurs, [sqlite3_step()] will return one of the detailed
* [error codes] or [extended error codes].  ^The legacy behavior was that
* [sqlite3_step()] would only return a generic [SQLITE_ERROR] result code
* and the application would have to make a second call to [sqlite3_reset()]
* in order to find the underlying cause of the problem. With the "v2" prepare
* interfaces, the underlying reason for the error is returned immediately.
* </li>
*
* <li>
* ^If the specific value bound to a [parameter | host parameter] in the
* WHERE clause might influence the choice of query plan for a statement,
* then the statement will be automatically recompiled, as if there had been
* a schema change, on the first [sqlite3_step()] call following any change
* to the [sqlite3_bind_text | bindings] of that [parameter].
* ^The specific value of a WHERE-clause [parameter] might influence the
* choice of query plan if the parameter is the left-hand side of a [LIKE]
* or [GLOB] operator or if the parameter is compared to an indexed column
* and the [SQLITE_ENABLE_STAT4] compile-time option is enabled.
* </li>
* </ol>
*
* <p>^sqlite3_prepare_v3() differs from sqlite3_prepare_v2() only in having
* the extra prepFlags parameter, which is a bit array consisting of zero or
* more of the [SQLITE_PREPARE_PERSISTENT|SQLITE_PREPARE_*] flags.  ^The
* sqlite3_prepare_v2() interface works exactly the same as
* sqlite3_prepare_v3() with a zero prepFlags parameter.
```

<a id="sym-634369"></a>

## sqlite3_prepare_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4202 · prototype

```
SQLITE_API int sqlite3_prepare_v2(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634370"></a>

## sqlite3_prepare_v3

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4209 · prototype

```
SQLITE_API int sqlite3_prepare_v3(sqlite3 * db,const char * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634371"></a>

## sqlite3_prepare16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4217 · prototype

```
SQLITE_API int sqlite3_prepare16(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634372"></a>

## sqlite3_prepare16_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4224 · prototype

```
SQLITE_API int sqlite3_prepare16_v2(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634373"></a>

## sqlite3_prepare16_v3

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4231 · prototype

```
SQLITE_API int sqlite3_prepare16_v3(sqlite3 * db,const void * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

Реализация для этой записи пока не установлена.

<a id="sym-634374"></a>

## sqlite3_sql

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4281 · prototype

```
SQLITE_API const char * sqlite3_sql(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Retrieving Statement SQL
* METHOD: sqlite3_stmt
*
* ^The sqlite3_sql(P) interface returns a pointer to a copy of the UTF-8
* SQL text used to create [prepared statement] P if P was
* created by [sqlite3_prepare_v2()], [sqlite3_prepare_v3()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
* ^The sqlite3_expanded_sql(P) interface returns a pointer to a UTF-8
* string containing the SQL text of prepared statement P with
* [bound parameters] expanded.
* ^The sqlite3_normalized_sql(P) interface returns a pointer to a UTF-8
* string containing the normalized SQL text of prepared statement P.  The
* semantics used to normalize a SQL statement are unspecified and subject
* to change.  At a minimum, literal values will be replaced with suitable
* placeholders.
*
* ^(For example, if a prepared statement is created using the SQL
* text "SELECT $abc,:xyz" and if parameter $abc is bound to integer 2345
* and parameter :xyz is unbound, then sqlite3_sql() will return
* the original string, "SELECT $abc,:xyz" but sqlite3_expanded_sql()
* will return "SELECT 2345,NULL".)^
*
* ^The sqlite3_expanded_sql() interface returns NULL if insufficient memory
* is available to hold the result, or if the result would exceed the
* the maximum string length determined by the [SQLITE_LIMIT_LENGTH].
*
* ^The [SQLITE_TRACE_SIZE_LIMIT] compile-time option limits the size of
* bound parameter expansions.  ^The [SQLITE_OMIT_TRACE] compile-time
* option causes sqlite3_expanded_sql() to always return NULL.
*
* ^The strings returned by sqlite3_sql(P) and sqlite3_normalized_sql(P)
* are managed by SQLite and are automatically freed when the prepared
* statement is finalized.
* ^The string returned by sqlite3_expanded_sql(P), on the other hand,
* is obtained from [sqlite3_malloc()] and must be freed by the application
* by passing it to [sqlite3_free()].
*
* ^The sqlite3_normalized_sql() interface is only available if
* the [SQLITE_ENABLE_NORMALIZE] compile-time option is defined.
```

<a id="sym-634375"></a>

## sqlite3_expanded_sql

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4282 · prototype

```
SQLITE_API char * sqlite3_expanded_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-634376"></a>

## sqlite3_normalized_sql

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4284 · prototype

```
SQLITE_API const char * sqlite3_normalized_sql(sqlite3_stmt * pStmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-634377"></a>

## sqlite3_stmt_readonly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4334 · prototype

```
SQLITE_API int sqlite3_stmt_readonly(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Writes The Database
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_readonly(X) interface returns true (non-zero) if
* and only if the [prepared statement] X makes no direct changes to
* the content of the database file.
*
* Note that [application-defined SQL functions] or
* [virtual tables] might change the database indirectly as a side effect.
* ^(For example, if an application defines a function "eval()" that
* calls [sqlite3_exec()], then the following SQL statement would
* change the database file through side-effects:
*
* <blockquote><pre>
*    SELECT eval('DELETE FROM t1') FROM t2;
* </pre></blockquote>
*
* But because the [SELECT] statement does not change the database file
* directly, sqlite3_stmt_readonly() would still return true.)^
*
* ^Transaction control statements such as [BEGIN], [COMMIT], [ROLLBACK],
* [SAVEPOINT], and [RELEASE] cause sqlite3_stmt_readonly() to return true,
* since the statements themselves do not actually modify the database but
* rather they control the timing of when other statements modify the
* database.  ^The [ATTACH] and [DETACH] statements also cause
* sqlite3_stmt_readonly() to return true since, while those statements
* change the configuration of a database connection, they do not make
* changes to the content of the database files on disk.
* ^The sqlite3_stmt_readonly() interface returns true for [BEGIN] since
* [BEGIN] merely sets internal flags, but the [BEGIN|BEGIN IMMEDIATE] and
* [BEGIN|BEGIN EXCLUSIVE] commands do touch the database and so
* sqlite3_stmt_readonly() returns false for those commands.
*
* ^This routine returns false if there is any possibility that the
* statement might change the database file.  ^A false return does
* not guarantee that the statement will change the database file.
* ^For example, an UPDATE statement might have a WHERE clause that
* makes it a no-op, but the sqlite3_stmt_readonly() result would still
* be false.  ^Similarly, a CREATE TABLE IF NOT EXISTS statement is a
* read-only no-op if the table already exists, but
* sqlite3_stmt_readonly() still returns false for such a statement.
*
* ^If prepared statement X is an [EXPLAIN] or [EXPLAIN QUERY PLAN]
* statement, then sqlite3_stmt_readonly(X) returns the same value as
* if the EXPLAIN or EXPLAIN QUERY PLAN prefix were omitted.
```

<a id="sym-634378"></a>

## sqlite3_stmt_isexplain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4346 · prototype

```
SQLITE_API int sqlite3_stmt_isexplain(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Query The EXPLAIN Setting For A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_isexplain(S) interface returns 1 if the
* prepared statement S is an EXPLAIN statement, or 2 if the
* statement S is an EXPLAIN QUERY PLAN.
* ^The sqlite3_stmt_isexplain(S) interface returns 0 if S is
* an ordinary statement or a NULL pointer.
```

<a id="sym-634379"></a>

## sqlite3_stmt_busy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4367 · prototype

```
SQLITE_API int sqlite3_stmt_busy(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Determine If A Prepared Statement Has Been Reset
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_busy(S) interface returns true (non-zero) if the
* [prepared statement] S has been stepped at least once using
* [sqlite3_step(S)] but has neither run to completion (returned
* [SQLITE_DONE] from [sqlite3_step(S)]) nor
* been reset using [sqlite3_reset(S)].  ^The sqlite3_stmt_busy(S)
* interface returns false if S is a NULL pointer.  If S is not a
* NULL pointer and is not a pointer to a valid [prepared statement]
* object, then the behavior is undefined and probably undesirable.
*
* This interface can be used in combination [sqlite3_next_stmt()]
* to locate all prepared statements associated with a database
* connection that are in need of being reset.  This can be used,
* for example, in diagnostic routines to search for prepared
* statements that are holding a transaction open.
```

<a id="sym-634380"></a>

## sqlite3_bind_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4567 · prototype

```
SQLITE_API int sqlite3_bind_blob(sqlite3_stmt *,int,const void *,int n,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Binding Values To Prepared Statements
* KEYWORDS: {host parameter} {host parameters} {host parameter name}
* KEYWORDS: {SQL parameter} {SQL parameters} {parameter binding}
* METHOD: sqlite3_stmt
*
* ^(In the SQL statement text input to [sqlite3_prepare_v2()] and its variants,
* literals may be replaced by a [parameter] that matches one of following
* templates:
*
* <ul>
* <li>  ?
* <li>  ?NNN
* <li>  :VVV
* <li>  @VVV
* <li>  $VVV
* </ul>
*
* In the templates above, NNN represents an integer literal,
* and VVV represents an alphanumeric identifier.)^  ^The values of these
* parameters (also called "host parameter names" or "SQL parameters")
* can be set using the sqlite3_bind_*() routines defined here.
*
* ^The first argument to the sqlite3_bind_*() routines is always
* a pointer to the [sqlite3_stmt] object returned from
* [sqlite3_prepare_v2()] or its variants.
*
* ^The second argument is the index of the SQL parameter to be set.
* ^The leftmost SQL parameter has an index of 1.  ^When the same named
* SQL parameter is used more than once, second and subsequent
* occurrences have the same index as the first occurrence.
* ^The index for named parameters can be looked up using the
* [sqlite3_bind_parameter_index()] API if desired.  ^The index
* for "?NNN" parameters is the value of NNN.
* ^The NNN value must be between 1 and the [sqlite3_limit()]
* parameter [SQLITE_LIMIT_VARIABLE_NUMBER] (default value: 32766).
*
* ^The third argument is the value to bind to the parameter.
* ^If the third parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* or sqlite3_bind_blob() is a NULL pointer then the fourth parameter
* is ignored and the end result is the same as sqlite3_bind_null().
* ^If the third parameter to sqlite3_bind_text() is not NULL, then
* it should be a pointer to well-formed UTF8 text.
* ^If the third parameter to sqlite3_bind_text16() is not NULL, then
* it should be a pointer to well-formed UTF16 text.
* ^If the third parameter to sqlite3_bind_text64() is not NULL, then
* it should be a pointer to a well-formed unicode string that is
* either UTF8 if the sixth parameter is SQLITE_UTF8, or UTF16
* otherwise.
*
* [[byte-order determination rules]] ^The byte-order of
* UTF16 input text is determined by the byte-order mark (BOM, U+FEFF)
* found in first character, which is removed, or in the absence of a BOM
* the byte order is the native byte order of the host
* machine for sqlite3_bind_text16() or the byte order specified in
* the 6th parameter for sqlite3_bind_text64().)^
* ^If UTF16 input text contains invalid unicode
* characters, then SQLite might change those invalid characters
* into the unicode replacement character: U+FFFD.
*
* ^(In those routines that have a fourth argument, its value is the
* number of bytes in the parameter.  To be clear: the value is the
* number of <u>bytes</u> in the value, not the number of characters.)^
* ^If the fourth parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* is negative, then the length of the string is
* the number of bytes up to the first zero terminator.
* If the fourth parameter to sqlite3_bind_blob() is negative, then
* the behavior is undefined.
* If a non-negative fourth parameter is provided to sqlite3_bind_text()
* or sqlite3_bind_text16() or sqlite3_bind_text64() then
* that parameter must be the byte offset
* where the NUL terminator would occur assuming the string were NUL
* terminated.  If any NUL characters occurs at byte offsets less than
* the value of the fourth parameter then the resulting string value will
* contain embedded NULs.  The result of expressions involving strings
* with embedded NULs is undefined.
*
* ^The fifth argument to the BLOB and string binding interfaces controls
* or indicates the lifetime of the object referenced by the third parameter.
* These three options exist:
* ^ (1) A destructor to dispose of the BLOB or string after SQLite has finished
* with it may be passed. ^It is called to dispose of the BLOB or string even
* if the call to the bind API fails, except the destructor is not called if
* the third parameter is a NULL pointer or the fourth parameter is negative.
* ^ (2) The special constant, [SQLITE_STATIC], may be passsed to indicate that
* the application remains responsible for disposing of the object. ^In this
* case, the object and the provided pointer to it must remain valid until
* either the prepared statement is finalized or the same SQL parameter is
* bound to something else, whichever occurs sooner.
* ^ (3) The constant, [SQLITE_TRANSIENT], may be passed to indicate that the
* object is to be copied prior to the return from sqlite3_bind_*(). ^The
* object and pointer to it must remain valid until then. ^SQLite will then
* manage the lifetime of its private copy.
*
* ^The sixth argument to sqlite3_bind_text64() must be one of
* [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE]
* to specify the encoding of the text in the third parameter.  If
* the sixth argument to sqlite3_bind_text64() is not one of the
* allowed values shown above, or if the text encoding is different
* from the encoding specified by the sixth parameter, then the behavior
* is undefined.
*
* ^The sqlite3_bind_zeroblob() routine binds a BLOB of length N that
* is filled with zeroes.  ^A zeroblob uses a fixed amount of memory
* (just an integer to hold its size) while it is being processed.
* Zeroblobs are intended to serve as placeholders for BLOBs whose
* content is later written using
* [sqlite3_blob_open | incremental BLOB I/O] routines.
* ^A negative value for the zeroblob results in a zero-length BLOB.
*
* ^The sqlite3_bind_pointer(S,I,P,T,D) routine causes the I-th parameter in
* [prepared statement] S to have an SQL value of NULL, but to also be
* associated with the pointer P of type T.  ^D is either a NULL pointer or
* a pointer to a destructor function for P. ^SQLite will invoke the
* destructor D with a single argument of P when it is finished using
* P.  The T parameter should be a static string, preferably a string
* literal. The sqlite3_bind_pointer() routine is part of the
* [pointer passing interface] added for SQLite 3.20.0.
*
* ^If any of the sqlite3_bind_*() routines are called with a NULL pointer
* for the [prepared statement] or with a prepared statement for which
* [sqlite3_step()] has been called more recently than [sqlite3_reset()],
* then the call will return [SQLITE_MISUSE].  If any sqlite3_bind_()
* routine is passed a [prepared statement] that has been finalized, the
* result is undefined and probably harmful.
*
* ^Bindings are not cleared by the [sqlite3_reset()] routine.
* ^Unbound parameters are interpreted as NULL.
*
* ^The sqlite3_bind_* routines return [SQLITE_OK] on success or an
* [error code] if anything goes wrong.
* ^[SQLITE_TOOBIG] might be returned if the size of a string or BLOB
* exceeds limits imposed by [sqlite3_limit]([SQLITE_LIMIT_LENGTH]) or
* [SQLITE_MAX_LENGTH].
* ^[SQLITE_RANGE] is returned if the parameter
* index is out of range.  ^[SQLITE_NOMEM] is returned if malloc() fails.
*
* See also: [sqlite3_bind_parameter_count()],
* [sqlite3_bind_parameter_name()], and [sqlite3_bind_parameter_index()].
```

<a id="sym-634381"></a>

## sqlite3_bind_blob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4568 · prototype

```
SQLITE_API int sqlite3_bind_blob64(sqlite3_stmt *,int,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634382"></a>

## sqlite3_bind_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4570 · prototype

```
SQLITE_API int sqlite3_bind_double(sqlite3_stmt *,int,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-634383"></a>

## sqlite3_bind_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4571 · prototype

```
SQLITE_API int sqlite3_bind_int(sqlite3_stmt *,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634384"></a>

## sqlite3_bind_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4572 · prototype

```
SQLITE_API int sqlite3_bind_int64(sqlite3_stmt *,int,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634385"></a>

## sqlite3_bind_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4573 · prototype

```
SQLITE_API int sqlite3_bind_null(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634386"></a>

## sqlite3_bind_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4574 · prototype

```
SQLITE_API int sqlite3_bind_text(sqlite3_stmt *,int,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634387"></a>

## sqlite3_bind_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4575 · prototype

```
SQLITE_API int sqlite3_bind_text16(sqlite3_stmt *,int,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634388"></a>

## sqlite3_bind_text64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4576 · prototype

```
SQLITE_API int sqlite3_bind_text64(sqlite3_stmt *,int,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-634389"></a>

## sqlite3_bind_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4578 · prototype

```
SQLITE_API int sqlite3_bind_value(sqlite3_stmt *,int,const sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634390"></a>

## sqlite3_bind_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4579 · prototype

```
SQLITE_API int sqlite3_bind_pointer(sqlite3_stmt *,int,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634391"></a>

## sqlite3_bind_zeroblob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4580 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob(sqlite3_stmt *,int,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-634392"></a>

## sqlite3_bind_zeroblob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4581 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob64(sqlite3_stmt *,int,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634393"></a>

## sqlite3_bind_parameter_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4602 · prototype

```
SQLITE_API int sqlite3_bind_parameter_count(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Number Of SQL Parameters
* METHOD: sqlite3_stmt
*
* ^This routine can be used to find the number of [SQL parameters]
* in a [prepared statement].  SQL parameters are tokens of the
* form "?", "?NNN", ":AAA", "$AAA", or "@AAA" that serve as
* placeholders for values that are [sqlite3_bind_blob | bound]
* to the parameters at a later time.
*
* ^(This routine actually returns the index of the largest (rightmost)
* parameter. For all forms except ?NNN, this will correspond to the
* number of unique parameters.  If parameters of the ?NNN form are used,
* there may be gaps in the list.)^
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_name()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-634394"></a>

## sqlite3_bind_parameter_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4630 · prototype

```
SQLITE_API const char * sqlite3_bind_parameter_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Name Of A Host Parameter
* METHOD: sqlite3_stmt
*
* ^The sqlite3_bind_parameter_name(P,N) interface returns
* the name of the N-th [SQL parameter] in the [prepared statement] P.
* ^(SQL parameters of the form "?NNN" or ":AAA" or "@AAA" or "$AAA"
* have a name which is the string "?NNN" or ":AAA" or "@AAA" or "$AAA"
* respectively.
* In other words, the initial ":" or "$" or "@" or "?"
* is included as part of the name.)^
* ^Parameters of the form "?" without a following integer have no name
* and are referred to as "nameless" or "anonymous parameters".
*
* ^The first host parameter has an index of 1, not 0.
*
* ^If the value N is out of range or if the N-th parameter is
* nameless, then NULL is returned.  ^The returned string is
* always in UTF-8 encoding even if the named parameter was
* originally specified as UTF-16 in [sqlite3_prepare16()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-634395"></a>

## sqlite3_bind_parameter_index

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4648 · prototype

```
SQLITE_API int sqlite3_bind_parameter_index(sqlite3_stmt *,const char * zName)
```

Комментарий исходника

```
* CAPI3REF: Index Of A Parameter With A Given Name
* METHOD: sqlite3_stmt
*
* ^Return the index of an SQL parameter given its name.  ^The
* index value returned is suitable for use as the second
* parameter to [sqlite3_bind_blob|sqlite3_bind()].  ^A zero
* is returned if no matching parameter is found.  ^The parameter
* name must be given in UTF-8 even if the original statement
* was prepared from UTF-16 text using [sqlite3_prepare16_v2()] or
* [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_name()].
```

<a id="sym-634396"></a>

## sqlite3_clear_bindings

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4658 · prototype

```
SQLITE_API int sqlite3_clear_bindings(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Reset All Bindings On A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^Contrary to the intuition of many, [sqlite3_reset()] does not reset
* the [sqlite3_bind_blob | bindings] on a [prepared statement].
* ^Use this routine to reset all host parameters to NULL.
```

<a id="sym-634397"></a>

## sqlite3_column_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4674 · prototype

```
SQLITE_API int sqlite3_column_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number Of Columns In A Result Set
* METHOD: sqlite3_stmt
*
* ^Return the number of columns in the result set returned by the
* [prepared statement]. ^If this routine returns 0, that means the
* [prepared statement] returns no data (for example an [UPDATE]).
* ^However, just because this routine returns a positive number does not
* mean that one or more rows of data will be returned.  ^A SELECT statement
* will always have a positive sqlite3_column_count() but depending on the
* WHERE clause constraints and the table content, it might return no rows.
*
* See also: [sqlite3_data_count()]
```

<a id="sym-634398"></a>

## sqlite3_column_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4703 · prototype

```
SQLITE_API const char * sqlite3_column_name(sqlite3_stmt *,int N)
```

Комментарий исходника

```
* CAPI3REF: Column Names In A Result Set
* METHOD: sqlite3_stmt
*
* ^These routines return the name assigned to a particular column
* in the result set of a [SELECT] statement.  ^The sqlite3_column_name()
* interface returns a pointer to a zero-terminated UTF-8 string
* and sqlite3_column_name16() returns a pointer to a zero-terminated
* UTF-16 string.  ^The first parameter is the [prepared statement]
* that implements the [SELECT] statement. ^The second parameter is the
* column number.  ^The leftmost column is number 0.
*
* ^The returned string pointer is valid until either the [prepared statement]
* is destroyed by [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the next call to
* sqlite3_column_name() or sqlite3_column_name16() on the same column.
*
* ^If sqlite3_malloc() fails during the processing of either routine
* (for example during a conversion from UTF-8 to UTF-16) then a
* NULL pointer is returned.
*
* ^The name of a result column is the value of the "AS" clause for
* that column, if there is an AS clause.  If there is no AS clause
* then the name of the column is unspecified and may change from
* one release of SQLite to the next.
```

<a id="sym-634399"></a>

## sqlite3_column_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4704 · prototype

```
SQLITE_API const void * sqlite3_column_name16(sqlite3_stmt *,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634400"></a>

## sqlite3_column_database_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4748 · prototype

```
SQLITE_API const char * sqlite3_column_database_name(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Source Of Data In A Query Result
* METHOD: sqlite3_stmt
*
* ^These routines provide a means to determine the database, table, and
* table column that is the origin of a particular result column in
* [SELECT] statement.
* ^The name of the database or table or column can be returned as
* either a UTF-8 or UTF-16 string.  ^The _database_ routines return
* the database name, the _table_ routines return the table name, and
* the origin_ routines return the column name.
* ^The returned string is valid until the [prepared statement] is destroyed
* using [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the same information is requested
* again in a different encoding.
*
* ^The names returned are the original un-aliased names of the
* database, table, and column.
*
* ^The first argument to these interfaces is a [prepared statement].
* ^These functions return information about the Nth result column returned by
* the statement, where N is the second function argument.
* ^The left-most column is column 0 for these routines.
*
* ^If the Nth column returned by the statement is an expression or
* subquery and is not a column value, then all of these functions return
* NULL.  ^These routines might also return NULL if a memory allocation error
* occurs.  ^Otherwise, they return the name of the attached database, table,
* or column that query result column was extracted from.
*
* ^As with all other SQLite APIs, those whose names end with "16" return
* UTF-16 encoded strings and the other functions return UTF-8.
*
* ^These APIs are only available if the library was compiled with the
* [SQLITE_ENABLE_COLUMN_METADATA] C-preprocessor symbol.
*
* If two or more threads call one or more
* [sqlite3_column_database_name | column metadata interfaces]
* for the same [prepared statement] and result column
* at the same time then the results are undefined.
```

<a id="sym-634401"></a>

## sqlite3_column_database_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4749 · prototype

```
SQLITE_API const void * sqlite3_column_database_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634402"></a>

## sqlite3_column_table_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4750 · prototype

```
SQLITE_API const char * sqlite3_column_table_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634403"></a>

## sqlite3_column_table_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4751 · prototype

```
SQLITE_API const void * sqlite3_column_table_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634404"></a>

## sqlite3_column_origin_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4752 · prototype

```
SQLITE_API const char * sqlite3_column_origin_name(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634405"></a>

## sqlite3_column_origin_name16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4753 · prototype

```
SQLITE_API const void * sqlite3_column_origin_name16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634406"></a>

## sqlite3_column_decltype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4785 · prototype

```
SQLITE_API const char * sqlite3_column_decltype(sqlite3_stmt *,int)
```

Комментарий исходника

```
* CAPI3REF: Declared Datatype Of A Query Result
* METHOD: sqlite3_stmt
*
* ^(The first parameter is a [prepared statement].
* If this statement is a [SELECT] statement and the Nth column of the
* returned result set of that [SELECT] is a table column (not an
* expression or subquery) then the declared type of the table
* column is returned.)^  ^If the Nth column of the result set is an
* expression or subquery, then a NULL pointer is returned.
* ^The returned string is always UTF-8 encoded.
*
* ^(For example, given the database schema:
*
* CREATE TABLE t1(c1 VARIANT);
*
* and the following statement to be compiled:
*
* SELECT c1 + 1, c1 FROM t1;
*
* this routine would return the string "VARIANT" for the second result
* column (i==1), and a NULL pointer for the first result column (i==0).)^
*
* ^SQLite uses dynamic run-time typing.  ^So just because a column
* is declared to contain a particular type does not mean that the
* data stored in that column is of the declared type.  SQLite is
* strongly typed, but the typing is dynamic not static.  ^Type
* is associated with individual values, not with the containers
* used to hold those values.
```

<a id="sym-634407"></a>

## sqlite3_column_decltype16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4786 · prototype

```
SQLITE_API const void * sqlite3_column_decltype16(sqlite3_stmt *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634408"></a>

## sqlite3_step

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4870 · prototype

```
SQLITE_API int sqlite3_step(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Evaluate An SQL Statement
* METHOD: sqlite3_stmt
*
* After a [prepared statement] has been prepared using any of
* [sqlite3_prepare_v2()], [sqlite3_prepare_v3()], [sqlite3_prepare16_v2()],
* or [sqlite3_prepare16_v3()] or one of the legacy
* interfaces [sqlite3_prepare()] or [sqlite3_prepare16()], this function
* must be called one or more times to evaluate the statement.
*
* The details of the behavior of the sqlite3_step() interface depend
* on whether the statement was prepared using the newer "vX" interfaces
* [sqlite3_prepare_v3()], [sqlite3_prepare_v2()], [sqlite3_prepare16_v3()],
* [sqlite3_prepare16_v2()] or the older legacy
* interfaces [sqlite3_prepare()] and [sqlite3_prepare16()].  The use of the
* new "vX" interface is recommended for new applications but the legacy
* interface will continue to be supported.
*
* ^In the legacy interface, the return value will be either [SQLITE_BUSY],
* [SQLITE_DONE], [SQLITE_ROW], [SQLITE_ERROR], or [SQLITE_MISUSE].
* ^With the "v2" interface, any of the other [result codes] or
* [extended result codes] might be returned as well.
*
* ^[SQLITE_BUSY] means that the database engine was unable to acquire the
* database locks it needs to do its job.  ^If the statement is a [COMMIT]
* or occurs outside of an explicit transaction, then you can retry the
* statement.  If the statement is not a [COMMIT] and occurs within an
* explicit transaction then you should rollback the transaction before
* continuing.
*
* ^[SQLITE_DONE] means that the statement has finished executing
* successfully.  sqlite3_step() should not be called again on this virtual
* machine without first calling [sqlite3_reset()] to reset the virtual
* machine back to its initial state.
*
* ^If the SQL statement being executed returns any data, then [SQLITE_ROW]
* is returned each time a new row of data is ready for processing by the
* caller. The values may be accessed using the [column access functions].
* sqlite3_step() is called again to retrieve the next row of data.
*
* ^[SQLITE_ERROR] means that a run-time error (such as a constraint
* violation) has occurred.  sqlite3_step() should not be called again on
* the VM. More information may be found by calling [sqlite3_errmsg()].
* ^With the legacy interface, a more specific error code (for example,
* [SQLITE_INTERRUPT], [SQLITE_SCHEMA], [SQLITE_CORRUPT], and so forth)
* can be obtained by calling [sqlite3_reset()] on the
* [prepared statement].  ^In the "v2" interface,
* the more specific error code is returned directly by sqlite3_step().
*
* [SQLITE_MISUSE] means that the this routine was called inappropriately.
* Perhaps it was called on a [prepared statement] that has
* already been [sqlite3_finalize | finalized] or on one that had
* previously returned [SQLITE_ERROR] or [SQLITE_DONE].  Or it could
* be the case that the same database connection is being used by two or
* more threads at the same moment in time.
*
* For all versions of SQLite up to and including 3.6.23.1, a call to
* [sqlite3_reset()] was required after sqlite3_step() returned anything
* other than [SQLITE_ROW] before any subsequent invocation of
* sqlite3_step().  Failure to reset the prepared statement using
* [sqlite3_reset()] would result in an [SQLITE_MISUSE] return from
* sqlite3_step().  But after [version 3.6.23.1] ([dateof:3.6.23.1],
* sqlite3_step() began
* calling [sqlite3_reset()] automatically in this circumstance rather
* than returning [SQLITE_MISUSE].  This is not considered a compatibility
* break because any application that ever receives an SQLITE_MISUSE error
* is broken by definition.  The [SQLITE_OMIT_AUTORESET] compile-time option
* can be used to restore the legacy behavior.
*
* <b>Goofy Interface Alert:</b> In the legacy interface, the sqlite3_step()
* API always returns a generic error code, [SQLITE_ERROR], following any
* error other than [SQLITE_BUSY] and [SQLITE_MISUSE].  You must call
* [sqlite3_reset()] or [sqlite3_finalize()] in order to find one of the
* specific [error codes] that better describes the error.
* We admit that this is a goofy design.  The problem has been fixed
* with the "v2" interface.  If you prepare all of your SQL statements
* using [sqlite3_prepare_v3()] or [sqlite3_prepare_v2()]
* or [sqlite3_prepare16_v2()] or [sqlite3_prepare16_v3()] instead
* of the legacy [sqlite3_prepare()] and [sqlite3_prepare16()] interfaces,
* then the more specific [error codes] are returned directly
* by sqlite3_step().  The use of the "vX" interfaces is recommended.
```

<a id="sym-634409"></a>

## sqlite3_data_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 4891 · prototype

```
SQLITE_API int sqlite3_data_count(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Number of columns in a result set
* METHOD: sqlite3_stmt
*
* ^The sqlite3_data_count(P) interface returns the number of columns in the
* current row of the result set of [prepared statement] P.
* ^If prepared statement P does not have results ready to return
* (via calls to the [sqlite3_column_int | sqlite3_column()] family of
* interfaces) then sqlite3_data_count(P) returns 0.
* ^The sqlite3_data_count(P) routine also returns 0 if P is a NULL pointer.
* ^The sqlite3_data_count(P) routine returns 0 if the previous call to
* [sqlite3_step](P) returned [SQLITE_DONE].  ^The sqlite3_data_count(P)
* will return non-zero if previous call to [sqlite3_step](P) returned
* [SQLITE_ROW], except in the case of the [PRAGMA incremental_vacuum]
* where it always returns zero since each step of that multi-step
* pragma returns 0 columns of data.
*
* See also: [sqlite3_column_count()]
```

<a id="sym-634410"></a>

## sqlite3_column_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5138 · prototype

```
SQLITE_API const void * sqlite3_column_blob(sqlite3_stmt *,int iCol)
```

Комментарий исходника

```
** ^The number of columns in the result can be determined using
** [sqlite3_column_count()].
**
** If the SQL statement does not currently point to a valid row, or if the
** column index is out of range, the result is undefined.
** These routines may only be called when the most recent call to
** [sqlite3_step()] has returned [SQLITE_ROW] and neither
** [sqlite3_reset()] nor [sqlite3_finalize()] have been called subsequently.
** If any of these routines are called after [sqlite3_reset()] or
** [sqlite3_finalize()] or after [sqlite3_step()] has returned
** something other than [SQLITE_ROW], the results are undefined.
** If [sqlite3_step()] or [sqlite3_reset()] or [sqlite3_finalize()]
** are called from a different thread while any of these routines
** are pending, then the results are undefined.
**
** The first six interfaces (_blob, _double, _int, _int64, _text, and _text16)
** each return the value of a result column in a specific data format.  If
** the result column is not initially in the requested format (for example,
** if the query returns an integer but the sqlite3_column_text() interface
** is used to extract the value) then an automatic type conversion is performed.
**
** ^The sqlite3_column_type() routine returns the
** [SQLITE_INTEGER | datatype code] for the initial data type
** of the result column.  ^The returned value is one of [SQLITE_INTEGER],
** [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].
** The return value of sqlite3_column_type() can be used to decide which
** of the first six interface should be used to extract the column value.
** The value returned by sqlite3_column_type() is only meaningful if no
** automatic type conversions have occurred for the value in question.
** After a type conversion, the result of calling sqlite3_column_type()
** is undefined, though harmless.  Future
** versions of SQLite may change the behavior of sqlite3_column_type()
** following a type conversion.
**
** If the result is a BLOB or a TEXT string, then the sqlite3_column_bytes()
** or sqlite3_column_bytes16() interfaces can be used to determine the size
** of that BLOB or string.
**
** ^If the result is a BLOB or UTF-8 string then the sqlite3_column_bytes()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-16 string, then sqlite3_column_bytes() converts
** the string to UTF-8 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes() uses
** [sqlite3_snprintf()] to convert that value to a UTF-8 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes() returns zero.
**
** ^If the result is a BLOB or UTF-16 string then the sqlite3_column_bytes16()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-8 string, then sqlite3_column_bytes16() converts
** the string to UTF-16 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes16() uses
** [sqlite3_snprintf()] to convert that value to a UTF-16 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes16() returns zero.
**
** ^The values returned by [sqlite3_column_bytes()] and
** [sqlite3_column_bytes16()] do not include the zero terminators at the end
** of the string.  ^For clarity: the values returned by
** [sqlite3_column_bytes()] and [sqlite3_column_bytes16()] are the number of
** bytes in the string, not the number of characters.
**
** ^Strings returned by sqlite3_column_text() and sqlite3_column_text16(),
** even empty strings, are always zero-terminated.  ^The return
** value from sqlite3_column_blob() for a zero-length BLOB is a NULL pointer.
**
** ^Strings returned by sqlite3_column_text16() always have the endianness
** which is native to the platform, regardless of the text encoding set
** for the database.
**
** <b>Warning:</b> ^The object returned by [sqlite3_column_value()] is an
** [unprotected sqlite3_value] object.  In a multithreaded environment,
** an unprotected sqlite3_value object may only be used safely with
** [sqlite3_bind_value()] and [sqlite3_result_value()].
** If the [unprotected sqlite3_value] object returned by
** [sqlite3_column_value()] is used in any other way, including calls
** to routines like [sqlite3_value_int()], [sqlite3_value_text()],
** or [sqlite3_value_bytes()], the behavior is not threadsafe.
** Hence, the sqlite3_column_value() interface
** is normally only useful within the implementation of
** [application-defined SQL functions] or [virtual tables], not within
** top-level application code.
**
** These routines may attempt to convert the datatype of the result.
** ^For example, if the internal representation is FLOAT and a text result
** is requested, [sqlite3_snprintf()] is used internally to perform the
** conversion automatically.  ^(The following table details the conversions
** that are applied:
**
** <blockquote>
** <table border="1">
** <tr><th> Internal<br>Type <th> Requested<br>Type <th>  Conversion
**
** <tr><td>  NULL    <td> INTEGER   <td> Result is 0
** <tr><td>  NULL    <td>  FLOAT    <td> Result is 0.0
** <tr><td>  NULL    <td>   TEXT    <td> Result is a NULL pointer
** <tr><td>  NULL    <td>   BLOB    <td> Result is a NULL pointer
** <tr><td> INTEGER  <td>  FLOAT    <td> Convert from integer to float
** <tr><td> INTEGER  <td>   TEXT    <td> ASCII rendering of the integer
** <tr><td> INTEGER  <td>   BLOB    <td> Same as INTEGER->TEXT
** <tr><td>  FLOAT   <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  FLOAT   <td>   TEXT    <td> ASCII rendering of the float
** <tr><td>  FLOAT   <td>   BLOB    <td> [CAST] to BLOB
** <tr><td>  TEXT    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  TEXT    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  TEXT    <td>   BLOB    <td> No change
** <tr><td>  BLOB    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  BLOB    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  BLOB    <td>   TEXT    <td> [CAST] to TEXT, ensure zero terminator
** </table>
** </blockquote>)^
**
** Note that when type conversions occur, pointers returned by prior
** calls to sqlite3_column_blob(), sqlite3_column_text(), and/or
** sqlite3_column_text16() may be invalidated.
** Type conversions and pointer invalidations might occur
** in the following cases:
**
** <ul>
** <li> The initial content is a BLOB and sqlite3_column_text() or
**      sqlite3_column_text16() is called.  A zero-terminator might
**      need to be added to the string.</li>
** <li> The initial content is UTF-8 text and sqlite3_column_bytes16() or
**      sqlite3_column_text16() is called.  The content must be converted
**      to UTF-16.</li>
** <li> The initial content is UTF-16 text and sqlite3_column_bytes() or
**      sqlite3_column_text() is called.  The content must be converted
**      to UTF-8.</li>
** </ul>
**
** ^Conversions between UTF-16be and UTF-16le are always done in place and do
** not invalidate a prior pointer, though of course the content of the buffer
** that the prior pointer references will have been modified.  Other kinds
** of conversion are done in place when it is possible, but sometimes they
** are not possible and in those cases prior pointers are invalidated.
**
** The safest policy is to invoke these routines
** in one of the following ways:
**
** <ul>
**  <li>sqlite3_column_text() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_blob() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_text16() followed by sqlite3_column_bytes16()</li>
** </ul>
**
** In other words, you should call sqlite3_column_text(),
** sqlite3_column_blob(), or sqlite3_column_text16() first to force the result
** into the desired format, then invoke sqlite3_column_bytes() or
** sqlite3_column_bytes16() to find the size of the result.  Do not mix calls
** to sqlite3_column_text() or sqlite3_column_blob() with calls to
** sqlite3_column_bytes16(), and do not mix calls to sqlite3_column_text16()
** with calls to sqlite3_column_bytes().
**
** ^The pointers returned are valid until a type conversion occurs as
** described above, or until [sqlite3_step()] or [sqlite3_reset()] or
** [sqlite3_finalize()] is called.  ^The memory space used to hold strings
** and BLOBs is freed automatically.  Do not pass the pointers returned
** from [sqlite3_column_blob()], [sqlite3_column_text()], etc. into
** [sqlite3_free()].
**
** As long as the input parameters are correct, these routines will only
** fail if an out-of-memory error occurs during a format conversion.
** Only the following subset of interfaces are subject to out-of-memory
** errors:
**
** <ul>
** <li> sqlite3_column_blob()
** <li> sqlite3_column_text()
** <li> sqlite3_column_text16()
** <li> sqlite3_column_bytes()
** <li> sqlite3_column_bytes16()
** </ul>
**
** If an out-of-memory error occurs, then the return value from these
** routines is the same as if the column had contained an SQL NULL value.
** Valid SQL NULL returns can be distinguished from out-of-memory errors
** by invoking the [sqlite3_errcode()] immediately after the suspect
** return value is obtained and before any
** other SQLite interface is called on the same [database connection].
*/
```

<a id="sym-634411"></a>

## sqlite3_column_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5139 · prototype

```
SQLITE_API double sqlite3_column_double(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634412"></a>

## sqlite3_column_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5140 · prototype

```
SQLITE_API int sqlite3_column_int(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634413"></a>

## sqlite3_column_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5141 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_column_int64(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634414"></a>

## sqlite3_column_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5142 · prototype

```
SQLITE_API const unsigned char * sqlite3_column_text(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634415"></a>

## sqlite3_column_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5143 · prototype

```
SQLITE_API const void * sqlite3_column_text16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634416"></a>

## sqlite3_column_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5144 · prototype

```
SQLITE_API sqlite3_value * sqlite3_column_value(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634417"></a>

## sqlite3_column_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5145 · prototype

```
SQLITE_API int sqlite3_column_bytes(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634418"></a>

## sqlite3_column_bytes16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5146 · prototype

```
SQLITE_API int sqlite3_column_bytes16(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634419"></a>

## sqlite3_column_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5147 · prototype

```
SQLITE_API int sqlite3_column_type(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

<a id="sym-634420"></a>

## sqlite3_finalize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5175 · prototype

```
SQLITE_API int sqlite3_finalize(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Destroy A Prepared Statement Object
* DESTRUCTOR: sqlite3_stmt
*
* ^The sqlite3_finalize() function is called to delete a [prepared statement].
* ^If the most recent evaluation of the statement encountered no errors
* or if the statement is never been evaluated, then sqlite3_finalize() returns
* SQLITE_OK.  ^If the most recent evaluation of statement S failed, then
* sqlite3_finalize(S) returns the appropriate [error code] or
* [extended error code].
*
* ^The sqlite3_finalize(S) routine can be called at any point during
* the life cycle of [prepared statement] S:
* before statement S is ever evaluated, after
* one or more calls to [sqlite3_reset()], or after any call
* to [sqlite3_step()] regardless of whether or not the statement has
* completed execution.
*
* ^Invoking sqlite3_finalize() on a NULL pointer is a harmless no-op.
*
* The application must finalize every [prepared statement] in order to avoid
* resource leaks.  It is a grievous error for the application to try to use
* a prepared statement after it has been finalized.  Any use of a prepared
* statement after it has been finalized can result in undefined and
* undesirable behavior such as segfaults and heap corruption.
```

<a id="sym-634421"></a>

## sqlite3_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5202 · prototype

```
SQLITE_API int sqlite3_reset(sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Reset A Prepared Statement Object
* METHOD: sqlite3_stmt
*
* The sqlite3_reset() function is called to reset a [prepared statement]
* object back to its initial state, ready to be re-executed.
* ^Any SQL statement variables that had values bound to them using
* the [sqlite3_bind_blob | sqlite3_bind_*() API] retain their values.
* Use [sqlite3_clear_bindings()] to reset the bindings.
*
* ^The [sqlite3_reset(S)] interface resets the [prepared statement] S
* back to the beginning of its program.
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S returned [SQLITE_ROW] or [SQLITE_DONE],
* or if [sqlite3_step(S)] has never before been called on S,
* then [sqlite3_reset(S)] returns [SQLITE_OK].
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S indicated an error, then
* [sqlite3_reset(S)] returns an appropriate [error code].
*
* ^The [sqlite3_reset(S)] interface does not change the values
* of any [sqlite3_bind_blob|bindings] on the [prepared statement] S.
```

<a id="sym-634422"></a>

## sqlite3_create_function

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5327 · prototype

```
SQLITE_API int sqlite3_create_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Комментарий исходника

```
* CAPI3REF: Create Or Redefine SQL Functions
* KEYWORDS: {function creation routines}
* METHOD: sqlite3
*
* ^These functions (collectively known as "function creation routines")
* are used to add SQL functions or aggregates or to redefine the behavior
* of existing SQL functions or aggregates. The only differences between
* the three "sqlite3_create_function*" routines are the text encoding
* expected for the second parameter (the name of the function being
* created) and the presence or absence of a destructor callback for
* the application data pointer. Function sqlite3_create_window_function()
* is similar, but allows the user to supply the extra callback functions
* needed by [aggregate window functions].
*
* ^The first parameter is the [database connection] to which the SQL
* function is to be added.  ^If an application uses more than one database
* connection then application-defined SQL functions must be added
* to each database connection separately.
*
* ^The second parameter is the name of the SQL function to be created or
* redefined.  ^The length of the name is limited to 255 bytes in a UTF-8
* representation, exclusive of the zero-terminator.  ^Note that the name
* length limit is in UTF-8 bytes, not characters nor UTF-16 bytes.
* ^Any attempt to create a function with a longer name
* will result in [SQLITE_MISUSE] being returned.
*
* ^The third parameter (nArg)
* is the number of arguments that the SQL function or
* aggregate takes. ^If this parameter is -1, then the SQL function or
* aggregate may take any number of arguments between 0 and the limit
* set by [sqlite3_limit]([SQLITE_LIMIT_FUNCTION_ARG]).  If the third
* parameter is less than -1 or greater than 127 then the behavior is
* undefined.
*
* ^The fourth parameter, eTextRep, specifies what
* [SQLITE_UTF8 | text encoding] this SQL function prefers for
* its parameters.  The application should set this parameter to
* [SQLITE_UTF16LE] if the function implementation invokes
* [sqlite3_value_text16le()] on an input, or [SQLITE_UTF16BE] if the
* implementation invokes [sqlite3_value_text16be()] on an input, or
* [SQLITE_UTF16] if [sqlite3_value_text16()] is used, or [SQLITE_UTF8]
* otherwise.  ^The same SQL function may be registered multiple times using
* different preferred text encodings, with different implementations for
* each encoding.
* ^When multiple implementations of the same function are available, SQLite
* will pick the one that involves the least amount of data conversion.
*
* ^The fourth parameter may optionally be ORed with [SQLITE_DETERMINISTIC]
* to signal that the function will always return the same result given
* the same inputs within a single SQL statement.  Most SQL functions are
* deterministic.  The built-in [random()] SQL function is an example of a
* function that is not deterministic.  The SQLite query planner is able to
* perform additional optimizations on deterministic functions, so use
* of the [SQLITE_DETERMINISTIC] flag is recommended where possible.
*
* ^The fourth parameter may also optionally include the [SQLITE_DIRECTONLY]
* flag, which if present prevents the function from being invoked from
* within VIEWs, TRIGGERs, CHECK constraints, generated column expressions,
* index expressions, or the WHERE clause of partial indexes.
*
* For best security, the [SQLITE_DIRECTONLY] flag is recommended for
* all application-defined SQL functions that do not need to be
* used inside of triggers, view, CHECK constraints, or other elements of
* the database schema.  This flags is especially recommended for SQL
* functions that have side effects or reveal internal application state.
* Without this flag, an attacker might be able to modify the schema of
* a database file to include invocations of the function with parameters
* chosen by the attacker, which the application will then execute when
* the database file is opened and read.
*
* ^(The fifth parameter is an arbitrary pointer.  The implementation of the
* function can gain access to this pointer using [sqlite3_user_data()].)^
*
* ^The sixth, seventh and eighth parameters passed to the three
* "sqlite3_create_function*" functions, xFunc, xStep and xFinal, are
* pointers to C-language functions that implement the SQL function or
* aggregate. ^A scalar SQL function requires an implementation of the xFunc
* callback only; NULL pointers must be passed as the xStep and xFinal
* parameters. ^An aggregate SQL function requires an implementation of xStep
* and xFinal and NULL pointer must be passed for xFunc. ^To delete an existing
* SQL function or aggregate, pass NULL pointers for all three function
* callbacks.
*
* ^The sixth, seventh, eighth and ninth parameters (xStep, xFinal, xValue
* and xInverse) passed to sqlite3_create_window_function are pointers to
* C-language callbacks that implement the new function. xStep and xFinal
* must both be non-NULL. xValue and xInverse may either both be NULL, in
* which case a regular aggregate function is created, or must both be
* non-NULL, in which case the new function may be used as either an aggregate
* or aggregate window function. More details regarding the implementation
* of aggregate window functions are
* [user-defined window functions|available here].
*
* ^(If the final parameter to sqlite3_create_function_v2() or
* sqlite3_create_window_function() is not NULL, then it is destructor for
* the application data pointer. The destructor is invoked when the function
* is deleted, either by being overloaded or when the database connection
* closes.)^ ^The destructor is also invoked if the call to
* sqlite3_create_function_v2() fails.  ^When the destructor callback is
* invoked, it is passed a single argument which is a copy of the application
* data pointer which was the fifth parameter to sqlite3_create_function_v2().
*
* ^It is permitted to register multiple implementations of the same
* functions with the same name but with either differing numbers of
* arguments or differing preferred text encodings.  ^SQLite will use
* the implementation that most closely matches the way in which the
* SQL function is used.  ^A function implementation with a non-negative
* nArg parameter is a better match than a function implementation with
* a negative nArg.  ^A function where the preferred text encoding
* matches the database encoding is a better
* match than a function where the encoding is different.
* ^A function where the encoding difference is between UTF16le and UTF16be
* is a closer match than a function where the encoding difference is
* between UTF8 and UTF16.
*
* ^Built-in functions may be overloaded by new application-defined functions.
*
* ^An application-defined function is permitted to call other
* SQLite interfaces.  However, such calls must not
* close the database connection nor finalize or reset the prepared
* statement in which the function is running.
```

<a id="sym-634423"></a>

## sqlite3_create_function16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5337 · prototype

```
SQLITE_API int sqlite3_create_function16(sqlite3 * db,const void * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634424"></a>

## sqlite3_create_function_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5347 · prototype

```
SQLITE_API int sqlite3_create_function_v2(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634425"></a>

## sqlite3_create_window_function

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5358 · prototype

```
SQLITE_API int sqlite3_create_window_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xValue)(sqlite3_context *),void (* xInverse)(sqlite3_context *,int,sqlite3_value **),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634426"></a>

## sqlite3_aggregate_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5465 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_aggregate_count(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634427"></a>

## sqlite3_expired

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5466 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_expired(sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634428"></a>

## sqlite3_transfer_bindings

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5467 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_transfer_bindings(sqlite3_stmt *,sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634429"></a>

## sqlite3_global_recover

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5468 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_global_recover(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634430"></a>

## sqlite3_thread_cleanup

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5469 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_thread_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-634431"></a>

## sqlite3_memory_alarm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5470 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_memory_alarm(void (*)(void *,sqlite3_int64,int),void *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634432"></a>

## sqlite3_value_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5612 · prototype

```
SQLITE_API const void * sqlite3_value_blob(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Obtaining SQL Values
* METHOD: sqlite3_value
*
* <b>Summary:</b>
* <blockquote><table border=0 cellpadding=0 cellspacing=0>
* <tr><td><b>sqlite3_value_blob</b><td>&rarr;<td>BLOB value
* <tr><td><b>sqlite3_value_double</b><td>&rarr;<td>REAL value
* <tr><td><b>sqlite3_value_int</b><td>&rarr;<td>32-bit INTEGER value
* <tr><td><b>sqlite3_value_int64</b><td>&rarr;<td>64-bit INTEGER value
* <tr><td><b>sqlite3_value_pointer</b><td>&rarr;<td>Pointer value
* <tr><td><b>sqlite3_value_text</b><td>&rarr;<td>UTF-8 TEXT value
* <tr><td><b>sqlite3_value_text16</b><td>&rarr;<td>UTF-16 TEXT value in
* the native byteorder
* <tr><td><b>sqlite3_value_text16be</b><td>&rarr;<td>UTF-16be TEXT value
* <tr><td><b>sqlite3_value_text16le</b><td>&rarr;<td>UTF-16le TEXT value
* <tr><td>&nbsp;<td>&nbsp;<td>&nbsp;
* <tr><td><b>sqlite3_value_bytes</b><td>&rarr;<td>Size of a BLOB
* or a UTF-8 TEXT in bytes
* <tr><td><b>sqlite3_value_bytes16&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Size of UTF-16
* TEXT in bytes
* <tr><td><b>sqlite3_value_type</b><td>&rarr;<td>Default
* datatype of the value
* <tr><td><b>sqlite3_value_numeric_type&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Best numeric datatype of the value
* <tr><td><b>sqlite3_value_nochange&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if the column is unchanged in an UPDATE
* against a virtual table.
* <tr><td><b>sqlite3_value_frombind&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if value originated from a [bound parameter]
* </table></blockquote>
*
* <b>Details:</b>
*
* These routines extract type, size, and content information from
* [protected sqlite3_value] objects.  Protected sqlite3_value objects
* are used to pass parameter information into the functions that
* implement [application-defined SQL functions] and [virtual tables].
*
* These routines work only with [protected sqlite3_value] objects.
* Any attempt to use these routines on an [unprotected sqlite3_value]
* is not threadsafe.
*
* ^These routines work just like the corresponding [column access functions]
* except that these routines take a single [protected sqlite3_value] object
* pointer instead of a [sqlite3_stmt*] pointer and an integer column number.
*
* ^The sqlite3_value_text16() interface extracts a UTF-16 string
* in the native byte-order of the host machine.  ^The
* sqlite3_value_text16be() and sqlite3_value_text16le() interfaces
* extract UTF-16 strings as big-endian and little-endian respectively.
*
* ^If [sqlite3_value] object V was initialized
* using [sqlite3_bind_pointer(S,I,P,X,D)] or [sqlite3_result_pointer(C,P,X,D)]
* and if X and Y are strings that compare equal according to strcmp(X,Y),
* then sqlite3_value_pointer(V,Y) will return the pointer P.  ^Otherwise,
* sqlite3_value_pointer(V,Y) returns a NULL. The sqlite3_bind_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* ^(The sqlite3_value_type(V) interface returns the
* [SQLITE_INTEGER | datatype code] for the initial datatype of the
* [sqlite3_value] object V. The returned value is one of [SQLITE_INTEGER],
* [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].)^
* Other interfaces might change the datatype for an sqlite3_value object.
* For example, if the datatype is initially SQLITE_INTEGER and
* sqlite3_value_text(V) is called to extract a text value for that
* integer, then subsequent calls to sqlite3_value_type(V) might return
* SQLITE_TEXT.  Whether or not a persistent internal datatype conversion
* occurs is undefined and may change from one release of SQLite to the next.
*
* ^(The sqlite3_value_numeric_type() interface attempts to apply
* numeric affinity to the value.  This means that an attempt is
* made to convert the value to an integer or floating point.  If
* such a conversion is possible without loss of information (in other
* words, if the value is a string that looks like a number)
* then the conversion is performed.  Otherwise no conversion occurs.
* The [SQLITE_INTEGER | datatype] after conversion is returned.)^
*
* ^(The sqlite3_value_encoding(X) interface returns one of [SQLITE_UTF8],
* [SQLITE_UTF16BE], or [SQLITE_UTF16LE] according to the current encoding
* of the value X, assuming that X has type TEXT.)^  If sqlite3_value_type(X)
* returns something other than SQLITE_TEXT, then the return value from
* sqlite3_value_encoding(X) is meaningless.  ^Calls to
* sqlite3_value_text(X), sqlite3_value_text16(X), sqlite3_value_text16be(X),
* sqlite3_value_text16le(X), sqlite3_value_bytes(X), or
* sqlite3_value_bytes16(X) might change the encoding of the value X and
* thus change the return from subsequent calls to sqlite3_value_encoding(X).
*
* ^Within the [xUpdate] method of a [virtual table], the
* sqlite3_value_nochange(X) interface returns true if and only if
* the column corresponding to X is unchanged by the UPDATE operation
* that the xUpdate method call was invoked to implement and if
* and the prior [xColumn] method call that was invoked to extracted
* the value for that column returned without setting a result (probably
* because it queried [sqlite3_vtab_nochange()] and found that the column
* was unchanging).  ^Within an [xUpdate] method, any value for which
* sqlite3_value_nochange(X) is true will in all other respects appear
* to be a NULL value.  If sqlite3_value_nochange(X) is invoked anywhere other
* than within an [xUpdate] method call for an UPDATE statement, then
* the return value is arbitrary and meaningless.
*
* ^The sqlite3_value_frombind(X) interface returns non-zero if the
* value X originated from one of the [sqlite3_bind_int|sqlite3_bind()]
* interfaces.  ^If X comes from an SQL literal value, or a table column,
* or an expression, then sqlite3_value_frombind(X) returns zero.
*
* Please pay particular attention to the fact that the pointer returned
* from [sqlite3_value_blob()], [sqlite3_value_text()], or
* [sqlite3_value_text16()] can be invalidated by a subsequent call to
* [sqlite3_value_bytes()], [sqlite3_value_bytes16()], [sqlite3_value_text()],
* or [sqlite3_value_text16()].
*
* These routines must be called from the same thread as
* the SQL function that supplied the [sqlite3_value*] parameters.
*
* As long as the input parameter is correct, these routines can only
* fail if an out-of-memory error occurs during a format conversion.
* Only the following subset of interfaces are subject to out-of-memory
* errors:
*
* <ul>
* <li> sqlite3_value_blob()
* <li> sqlite3_value_text()
* <li> sqlite3_value_text16()
* <li> sqlite3_value_text16le()
* <li> sqlite3_value_text16be()
* <li> sqlite3_value_bytes()
* <li> sqlite3_value_bytes16()
* </ul>
*
* If an out-of-memory error occurs, then the return value from these
* routines is the same as if the column had contained an SQL NULL value.
* Valid SQL NULL returns can be distinguished from out-of-memory errors
* by invoking the [sqlite3_errcode()] immediately after the suspect
* return value is obtained and before any
* other SQLite interface is called on the same [database connection].
```

<a id="sym-634433"></a>

## sqlite3_value_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5613 · prototype

```
SQLITE_API double sqlite3_value_double(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634434"></a>

## sqlite3_value_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5614 · prototype

```
SQLITE_API int sqlite3_value_int(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634435"></a>

## sqlite3_value_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5615 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_value_int64(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634436"></a>

## sqlite3_value_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5616 · prototype

```
SQLITE_API void * sqlite3_value_pointer(sqlite3_value *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634437"></a>

## sqlite3_value_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5617 · prototype

```
SQLITE_API const unsigned char * sqlite3_value_text(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634438"></a>

## sqlite3_value_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5618 · prototype

```
SQLITE_API const void * sqlite3_value_text16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634439"></a>

## sqlite3_value_text16le

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5619 · prototype

```
SQLITE_API const void * sqlite3_value_text16le(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634440"></a>

## sqlite3_value_text16be

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5620 · prototype

```
SQLITE_API const void * sqlite3_value_text16be(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634441"></a>

## sqlite3_value_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5621 · prototype

```
SQLITE_API int sqlite3_value_bytes(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634442"></a>

## sqlite3_value_bytes16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5622 · prototype

```
SQLITE_API int sqlite3_value_bytes16(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634443"></a>

## sqlite3_value_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5623 · prototype

```
SQLITE_API int sqlite3_value_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634444"></a>

## sqlite3_value_numeric_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5624 · prototype

```
SQLITE_API int sqlite3_value_numeric_type(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634445"></a>

## sqlite3_value_nochange

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5625 · prototype

```
SQLITE_API int sqlite3_value_nochange(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634446"></a>

## sqlite3_value_frombind

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5626 · prototype

```
SQLITE_API int sqlite3_value_frombind(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634447"></a>

## sqlite3_value_encoding

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5627 · prototype

```
SQLITE_API int sqlite3_value_encoding(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634448"></a>

## sqlite3_value_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5639 · prototype

```
SQLITE_API unsigned int sqlite3_value_subtype(sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Finding The Subtype Of SQL Values
* METHOD: sqlite3_value
*
* The sqlite3_value_subtype(V) function returns the subtype for
* an [application-defined SQL function] argument V.  The subtype
* information can be used to pass a limited amount of context from
* one SQL function to another.  Use the [sqlite3_result_subtype()]
* routine to set the subtype for the return value of an SQL function.
```

<a id="sym-634449"></a>

## sqlite3_value_dup

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5656 · prototype

```
SQLITE_API sqlite3_value * sqlite3_value_dup(const sqlite3_value *)
```

Комментарий исходника

```
* CAPI3REF: Copy And Free SQL Values
* METHOD: sqlite3_value
*
* ^The sqlite3_value_dup(V) interface makes a copy of the [sqlite3_value]
* object D and returns a pointer to that copy.  ^The [sqlite3_value] returned
* is a [protected sqlite3_value] object even if the input is not.
* ^The sqlite3_value_dup(V) interface returns NULL if V is NULL or if a
* memory allocation fails. ^If V is a [pointer value], then the result
* of sqlite3_value_dup(V) is a NULL value.
*
* ^The sqlite3_value_free(V) interface frees an [sqlite3_value] object
* previously obtained from [sqlite3_value_dup()].  ^If V is a NULL pointer
* then sqlite3_value_free(V) is a harmless no-op.
```

<a id="sym-634450"></a>

## sqlite3_value_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5657 · prototype

```
SQLITE_API void sqlite3_value_free(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634451"></a>

## sqlite3_aggregate_context

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5702 · prototype

```
SQLITE_API void * sqlite3_aggregate_context(sqlite3_context *,int nBytes)
```

Комментарий исходника

```
* CAPI3REF: Obtain Aggregate Function Context
* METHOD: sqlite3_context
*
* Implementations of aggregate SQL functions use this
* routine to allocate memory for storing their state.
*
* ^The first time the sqlite3_aggregate_context(C,N) routine is called
* for a particular aggregate function, SQLite allocates
* N bytes of memory, zeroes out that memory, and returns a pointer
* to the new memory. ^On second and subsequent calls to
* sqlite3_aggregate_context() for the same aggregate function instance,
* the same buffer is returned.  Sqlite3_aggregate_context() is normally
* called once for each invocation of the xStep callback and then one
* last time when the xFinal callback is invoked.  ^(When no rows match
* an aggregate query, the xStep() callback of the aggregate function
* implementation is never called and xFinal() is called exactly once.
* In those cases, sqlite3_aggregate_context() might be called for the
* first time from within xFinal().)^
*
* ^The sqlite3_aggregate_context(C,N) routine returns a NULL pointer
* when first called if N is less than or equal to zero or if a memory
* allocation error occurs.
*
* ^(The amount of space allocated by sqlite3_aggregate_context(C,N) is
* determined by the N parameter on first successful call.  Changing the
* value of N in any subsequent call to sqlite3_aggregate_context() within
* the same aggregate function instance will not resize the memory
* allocation.)^  Within the xFinal callback, it is customary to set
* N=0 in calls to sqlite3_aggregate_context(C,N) so that no
* pointless memory allocations occur.
*
* ^SQLite automatically frees the memory allocated by
* sqlite3_aggregate_context() when the aggregate query concludes.
*
* The first parameter must be a copy of the
* [sqlite3_context | SQL function context] that is the first parameter
* to the xStep or xFinal callback routine that implements the aggregate
* function.
*
* This routine must be called from the same thread in which
* the aggregate SQL function is running.
```

<a id="sym-634452"></a>

## sqlite3_user_data

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5717 · prototype

```
SQLITE_API void * sqlite3_user_data(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: User Data For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_user_data() interface returns a copy of
* the pointer that was the pUserData parameter (the 5th parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
*
* This routine must be called from the same thread in which
* the application-defined function is running.
```

<a id="sym-634453"></a>

## sqlite3_context_db_handle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5729 · prototype

```
SQLITE_API sqlite3 * sqlite3_context_db_handle(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Database Connection For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_context_db_handle() interface returns a copy of
* the pointer to the [database connection] (the 1st parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
```

<a id="sym-634454"></a>

## sqlite3_get_auxdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5788 · prototype

```
SQLITE_API void * sqlite3_get_auxdata(sqlite3_context *,int N)
```

Комментарий исходника

```
* CAPI3REF: Function Auxiliary Data
* METHOD: sqlite3_context
*
* These functions may be used by (non-aggregate) SQL functions to
* associate metadata with argument values. If the same value is passed to
* multiple invocations of the same SQL function during query execution, under
* some circumstances the associated metadata may be preserved.  An example
* of where this might be useful is in a regular-expression matching
* function. The compiled version of the regular expression can be stored as
* metadata associated with the pattern string.
* Then as long as the pattern string remains the same,
* the compiled regular expression can be reused on multiple
* invocations of the same function.
*
* ^The sqlite3_get_auxdata(C,N) interface returns a pointer to the metadata
* associated by the sqlite3_set_auxdata(C,N,P,X) function with the Nth argument
* value to the application-defined function.  ^N is zero for the left-most
* function argument.  ^If there is no metadata
* associated with the function argument, the sqlite3_get_auxdata(C,N) interface
* returns a NULL pointer.
*
* ^The sqlite3_set_auxdata(C,N,P,X) interface saves P as metadata for the N-th
* argument of the application-defined function.  ^Subsequent
* calls to sqlite3_get_auxdata(C,N) return P from the most recent
* sqlite3_set_auxdata(C,N,P,X) call if the metadata is still valid or
* NULL if the metadata has been discarded.
* ^After each call to sqlite3_set_auxdata(C,N,P,X) where X is not NULL,
* SQLite will invoke the destructor function X with parameter P exactly
* once, when the metadata is discarded.
* SQLite is free to discard the metadata at any time, including: <ul>
* <li> ^(when the corresponding function parameter changes)^, or
* <li> ^(when [sqlite3_reset()] or [sqlite3_finalize()] is called for the
*      SQL statement)^, or
* <li> ^(when sqlite3_set_auxdata() is invoked again on the same
*       parameter)^, or
* <li> ^(during the original sqlite3_set_auxdata() call when a memory
*      allocation error occurs.)^ </ul>
*
* Note the last bullet in particular.  The destructor X in
* sqlite3_set_auxdata(C,N,P,X) might be called immediately, before the
* sqlite3_set_auxdata() interface even returns.  Hence sqlite3_set_auxdata()
* should be called near the end of the function implementation and the
* function implementation should not make any use of P after
* sqlite3_set_auxdata() has been called.
*
* ^(In practice, metadata is preserved between function calls for
* function parameters that are compile-time constants, including literal
* values and [parameters] and expressions composed from the same.)^
*
* The value of the N parameter to these interfaces should be non-negative.
* Future enhancements may make use of negative N values to define new
* kinds of function caching behavior.
*
* These routines must be called from the same thread in which
* the SQL function is running.
```

<a id="sym-634455"></a>

## sqlite3_set_auxdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5789 · prototype

```
SQLITE_API void sqlite3_set_auxdata(sqlite3_context *,int N,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634456"></a>

## sqlite3_result_blob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5957 · prototype

```
SQLITE_API void sqlite3_result_blob(sqlite3_context *,const void *,int,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Setting The Result Of An SQL Function
* METHOD: sqlite3_context
*
* These routines are used by the xFunc or xFinal callbacks that
* implement SQL functions and aggregates.  See
* [sqlite3_create_function()] and [sqlite3_create_function16()]
* for additional information.
*
* These functions work very much like the [parameter binding] family of
* functions used to bind values to host parameters in prepared statements.
* Refer to the [SQL parameter] documentation for additional information.
*
* ^The sqlite3_result_blob() interface sets the result from
* an application-defined function to be the BLOB whose content is pointed
* to by the second parameter and which is N bytes long where N is the
* third parameter.
*
* ^The sqlite3_result_zeroblob(C,N) and sqlite3_result_zeroblob64(C,N)
* interfaces set the result of the application-defined function to be
* a BLOB containing all zero bytes and N bytes in size.
*
* ^The sqlite3_result_double() interface sets the result from
* an application-defined function to be a floating point value specified
* by its 2nd argument.
*
* ^The sqlite3_result_error() and sqlite3_result_error16() functions
* cause the implemented SQL function to throw an exception.
* ^SQLite uses the string pointed to by the
* 2nd parameter of sqlite3_result_error() or sqlite3_result_error16()
* as the text of an error message.  ^SQLite interprets the error
* message string from sqlite3_result_error() as UTF-8. ^SQLite
* interprets the string from sqlite3_result_error16() as UTF-16 using
* the same [byte-order determination rules] as [sqlite3_bind_text16()].
* ^If the third parameter to sqlite3_result_error()
* or sqlite3_result_error16() is negative then SQLite takes as the error
* message all text up through the first zero character.
* ^If the third parameter to sqlite3_result_error() or
* sqlite3_result_error16() is non-negative then SQLite takes that many
* bytes (not characters) from the 2nd parameter as the error message.
* ^The sqlite3_result_error() and sqlite3_result_error16()
* routines make a private copy of the error message text before
* they return.  Hence, the calling function can deallocate or
* modify the text after they return without harm.
* ^The sqlite3_result_error_code() function changes the error code
* returned by SQLite as a result of an error in a function.  ^By default,
* the error code is SQLITE_ERROR.  ^A subsequent call to sqlite3_result_error()
* or sqlite3_result_error16() resets the error code to SQLITE_ERROR.
*
* ^The sqlite3_result_error_toobig() interface causes SQLite to throw an
* error indicating that a string or BLOB is too long to represent.
*
* ^The sqlite3_result_error_nomem() interface causes SQLite to throw an
* error indicating that a memory allocation failed.
*
* ^The sqlite3_result_int() interface sets the return value
* of the application-defined function to be the 32-bit signed integer
* value given in the 2nd argument.
* ^The sqlite3_result_int64() interface sets the return value
* of the application-defined function to be the 64-bit signed integer
* value given in the 2nd argument.
*
* ^The sqlite3_result_null() interface sets the return value
* of the application-defined function to be NULL.
*
* ^The sqlite3_result_text(), sqlite3_result_text16(),
* sqlite3_result_text16le(), and sqlite3_result_text16be() interfaces
* set the return value of the application-defined function to be
* a text string which is represented as UTF-8, UTF-16 native byte order,
* UTF-16 little endian, or UTF-16 big endian, respectively.
* ^The sqlite3_result_text64() interface sets the return value of an
* application-defined function to be a text string in an encoding
* specified by the fifth (and last) parameter, which must be one
* of [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE].
* ^SQLite takes the text result from the application from
* the 2nd parameter of the sqlite3_result_text* interfaces.
* ^If the 3rd parameter to any of the sqlite3_result_text* interfaces
* other than sqlite3_result_text64() is negative, then SQLite computes
* the string length itself by searching the 2nd parameter for the first
* zero character.
* ^If the 3rd parameter to the sqlite3_result_text* interfaces
* is non-negative, then as many bytes (not characters) of the text
* pointed to by the 2nd parameter are taken as the application-defined
* function result.  If the 3rd parameter is non-negative, then it
* must be the byte offset into the string where the NUL terminator would
* appear if the string where NUL terminated.  If any NUL characters occur
* in the string at a byte offset that is less than the value of the 3rd
* parameter, then the resulting string will contain embedded NULs and the
* result of expressions operating on strings with embedded NULs is undefined.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is a non-NULL pointer, then SQLite calls that
* function as the destructor on the text or BLOB result when it has
* finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces or to
* sqlite3_result_blob is the special constant SQLITE_STATIC, then SQLite
* assumes that the text or BLOB result is in constant space and does not
* copy the content of the parameter nor call a destructor on the content
* when it has finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is the special constant SQLITE_TRANSIENT
* then SQLite makes a copy of the result into space obtained
* from [sqlite3_malloc()] before it returns.
*
* ^For the sqlite3_result_text16(), sqlite3_result_text16le(), and
* sqlite3_result_text16be() routines, and for sqlite3_result_text64()
* when the encoding is not UTF8, if the input UTF16 begins with a
* byte-order mark (BOM, U+FEFF) then the BOM is removed from the
* string and the rest of the string is interpreted according to the
* byte-order specified by the BOM.  ^The byte-order specified by
* the BOM at the beginning of the text overrides the byte-order
* specified by the interface procedure.  ^So, for example, if
* sqlite3_result_text16le() is invoked with text that begins
* with bytes 0xfe, 0xff (a big-endian byte-order mark) then the
* first two bytes of input are skipped and the remaining input
* is interpreted as UTF16BE text.
*
* ^For UTF16 input text to the sqlite3_result_text16(),
* sqlite3_result_text16be(), sqlite3_result_text16le(), and
* sqlite3_result_text64() routines, if the text contains invalid
* UTF16 characters, the invalid characters might be converted
* into the unicode replacement character, U+FFFD.
*
* ^The sqlite3_result_value() interface sets the result of
* the application-defined function to be a copy of the
* [unprotected sqlite3_value] object specified by the 2nd parameter.  ^The
* sqlite3_result_value() interface makes a copy of the [sqlite3_value]
* so that the [sqlite3_value] specified in the parameter may change or
* be deallocated after sqlite3_result_value() returns without harm.
* ^A [protected sqlite3_value] object may always be used where an
* [unprotected sqlite3_value] object is required, so either
* kind of [sqlite3_value] object can be used with this interface.
*
* ^The sqlite3_result_pointer(C,P,T,D) interface sets the result to an
* SQL NULL value, just like [sqlite3_result_null(C)], except that it
* also associates the host-language pointer P or type T with that
* NULL value such that the pointer can be retrieved within an
* [application-defined SQL function] using [sqlite3_value_pointer()].
* ^If the D parameter is not NULL, then it is a pointer to a destructor
* for the P parameter.  ^SQLite invokes D with P as its only argument
* when SQLite is finished with P.  The T parameter should be a static
* string and preferably a string literal. The sqlite3_result_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* If these routines are called from within the different thread
* than the one containing the application-defined function that received
* the [sqlite3_context] pointer, the results are undefined.
```

<a id="sym-634457"></a>

## sqlite3_result_blob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5958 · prototype

```
SQLITE_API void sqlite3_result_blob64(sqlite3_context *,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634458"></a>

## sqlite3_result_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5960 · prototype

```
SQLITE_API void sqlite3_result_double(sqlite3_context *,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-634459"></a>

## sqlite3_result_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5961 · prototype

```
SQLITE_API void sqlite3_result_error(sqlite3_context *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634460"></a>

## sqlite3_result_error16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5962 · prototype

```
SQLITE_API void sqlite3_result_error16(sqlite3_context *,const void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634461"></a>

## sqlite3_result_error_toobig

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5963 · prototype

```
SQLITE_API void sqlite3_result_error_toobig(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634462"></a>

## sqlite3_result_error_nomem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5964 · prototype

```
SQLITE_API void sqlite3_result_error_nomem(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634463"></a>

## sqlite3_result_error_code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5965 · prototype

```
SQLITE_API void sqlite3_result_error_code(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634464"></a>

## sqlite3_result_int

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5966 · prototype

```
SQLITE_API void sqlite3_result_int(sqlite3_context *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634465"></a>

## sqlite3_result_int64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5967 · prototype

```
SQLITE_API void sqlite3_result_int64(sqlite3_context *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-634466"></a>

## sqlite3_result_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5968 · prototype

```
SQLITE_API void sqlite3_result_null(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634467"></a>

## sqlite3_result_text

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5969 · prototype

```
SQLITE_API void sqlite3_result_text(sqlite3_context *,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634468"></a>

## sqlite3_result_text64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5970 · prototype

```
SQLITE_API void sqlite3_result_text64(sqlite3_context *,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-634469"></a>

## sqlite3_result_text16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5972 · prototype

```
SQLITE_API void sqlite3_result_text16(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634470"></a>

## sqlite3_result_text16le

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5973 · prototype

```
SQLITE_API void sqlite3_result_text16le(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634471"></a>

## sqlite3_result_text16be

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5974 · prototype

```
SQLITE_API void sqlite3_result_text16be(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634472"></a>

## sqlite3_result_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5975 · prototype

```
SQLITE_API void sqlite3_result_value(sqlite3_context *,sqlite3_value *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634473"></a>

## sqlite3_result_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5976 · prototype

```
SQLITE_API void sqlite3_result_pointer(sqlite3_context *,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634474"></a>

## sqlite3_result_zeroblob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5977 · prototype

```
SQLITE_API void sqlite3_result_zeroblob(sqlite3_context *,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-634475"></a>

## sqlite3_result_zeroblob64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5978 · prototype

```
SQLITE_API int sqlite3_result_zeroblob64(sqlite3_context *,sqlite3_uint64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-634476"></a>

## sqlite3_result_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 5993 · prototype

```
SQLITE_API void sqlite3_result_subtype(sqlite3_context *,unsigned int)
```

Комментарий исходника

```
* CAPI3REF: Setting The Subtype Of An SQL Function
* METHOD: sqlite3_context
*
* The sqlite3_result_subtype(C,T) function causes the subtype of
* the result from the [application-defined SQL function] with
* [sqlite3_context] C to be the value T.  Only the lower 8 bits
* of the subtype T are preserved in current versions of SQLite;
* higher order bits are discarded.
* The number of subtype bytes preserved by SQLite might increase
* in future releases of SQLite.
```

<a id="sym-634477"></a>

## sqlite3_create_collation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6076 · prototype

```
SQLITE_API int sqlite3_create_collation(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Комментарий исходника

```
* CAPI3REF: Define New Collating Sequences
* METHOD: sqlite3
*
* ^These functions add, remove, or modify a [collation] associated
* with the [database connection] specified as the first argument.
*
* ^The name of the collation is a UTF-8 string
* for sqlite3_create_collation() and sqlite3_create_collation_v2()
* and a UTF-16 string in native byte order for sqlite3_create_collation16().
* ^Collation names that compare equal according to [sqlite3_strnicmp()] are
* considered to be the same name.
*
* ^(The third argument (eTextRep) must be one of the constants:
* <ul>
* <li> [SQLITE_UTF8],
* <li> [SQLITE_UTF16LE],
* <li> [SQLITE_UTF16BE],
* <li> [SQLITE_UTF16], or
* <li> [SQLITE_UTF16_ALIGNED].
* </ul>)^
* ^The eTextRep argument determines the encoding of strings passed
* to the collating function callback, xCompare.
* ^The [SQLITE_UTF16] and [SQLITE_UTF16_ALIGNED] values for eTextRep
* force strings to be UTF16 with native byte order.
* ^The [SQLITE_UTF16_ALIGNED] value for eTextRep forces strings to begin
* on an even byte address.
*
* ^The fourth argument, pArg, is an application data pointer that is passed
* through as the first argument to the collating function callback.
*
* ^The fifth argument, xCompare, is a pointer to the collating function.
* ^Multiple collating functions can be registered using the same name but
* with different eTextRep parameters and SQLite will use whichever
* function requires the least amount of data transformation.
* ^If the xCompare argument is NULL then the collating function is
* deleted.  ^When all collating functions having the same name are deleted,
* that collation is no longer usable.
*
* ^The collating function callback is invoked with a copy of the pArg
* application data pointer and with two strings in the encoding specified
* by the eTextRep argument.  The two integer parameters to the collating
* function callback are the length of the two strings, in bytes. The collating
* function must return an integer that is negative, zero, or positive
* if the first string is less than, equal to, or greater than the second,
* respectively.  A collating function must always return the same answer
* given the same inputs.  If two or more collating functions are registered
* to the same collation name (using different eTextRep values) then all
* must give an equivalent answer when invoked with equivalent strings.
* The collating function must obey the following properties for all
* strings A, B, and C:
*
* <ol>
* <li> If A==B then B==A.
* <li> If A==B and B==C then A==C.
* <li> If A&lt;B THEN B&gt;A.
* <li> If A&lt;B and B&lt;C then A&lt;C.
* </ol>
*
* If a collating function fails any of the above constraints and that
* collating function is registered and used, then the behavior of SQLite
* is undefined.
*
* ^The sqlite3_create_collation_v2() works like sqlite3_create_collation()
* with the addition that the xDestroy callback is invoked on pArg when
* the collating function is deleted.
* ^Collating functions are deleted when they are overridden by later
* calls to the collation creation functions or when the
* [database connection] is closed using [sqlite3_close()].
*
* ^The xDestroy callback is <u>not</u> called if the
* sqlite3_create_collation_v2() function fails.  Applications that invoke
* sqlite3_create_collation_v2() with a non-NULL xDestroy argument should
* check the return code and dispose of the application data pointer
* themselves rather than expecting SQLite to deal with it for them.
* This is different from every other SQLite interface.  The inconsistency
* is unfortunate but cannot be changed without breaking backwards
* compatibility.
*
* See also:  [sqlite3_collation_needed()] and [sqlite3_collation_needed16()].
```

<a id="sym-634478"></a>

## sqlite3_create_collation_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6083 · prototype

```
SQLITE_API int sqlite3_create_collation_v2(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634479"></a>

## sqlite3_create_collation16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6091 · prototype

```
SQLITE_API int sqlite3_create_collation16(sqlite3 *,const void * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634480"></a>

## sqlite3_collation_needed

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6126 · prototype

```
SQLITE_API int sqlite3_collation_needed(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const char *))
```

Комментарий исходника

```
* CAPI3REF: Collation Needed Callbacks
* METHOD: sqlite3
*
* ^To avoid having to register all collation sequences before a database
* can be used, a single callback function may be registered with the
* [database connection] to be invoked whenever an undefined collation
* sequence is required.
*
* ^If the function is registered using the sqlite3_collation_needed() API,
* then it is passed the names of undefined collation sequences as strings
* encoded in UTF-8. ^If sqlite3_collation_needed16() is used,
* the names are passed as UTF-16 in machine native byte order.
* ^A call to either function replaces the existing collation-needed callback.
*
* ^(When the callback is invoked, the first argument passed is a copy
* of the second argument to sqlite3_collation_needed() or
* sqlite3_collation_needed16().  The second argument is the database
* connection.  The third argument is one of [SQLITE_UTF8], [SQLITE_UTF16BE],
* or [SQLITE_UTF16LE], indicating the most desirable form of the collation
* sequence function required.  The fourth parameter is the name of the
* required collation sequence.)^
*
* The callback function should register the desired collation using
* [sqlite3_create_collation()], [sqlite3_create_collation16()], or
* [sqlite3_create_collation_v2()].
```

<a id="sym-634481"></a>

## sqlite3_collation_needed16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6131 · prototype

```
SQLITE_API int sqlite3_collation_needed16(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634482"></a>

## sqlite3_activate_cerod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6142 · prototype

```
SQLITE_API void sqlite3_activate_cerod(const char * zPassPhrase)
```

Комментарий исходника

```
* Specify the activation key for a CEROD database.  Unless
* activated, none of the CEROD routines will work.
```

<a id="sym-634483"></a>

## sqlite3_sleep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6164 · prototype

```
SQLITE_API int sqlite3_sleep(int)
```

Комментарий исходника

```
* CAPI3REF: Suspend Execution For A Short Time
*
* The sqlite3_sleep() function causes the current thread to suspend execution
* for at least a number of milliseconds specified in its parameter.
*
* If the operating system does not support sleep requests with
* millisecond time resolution, then the time will be rounded up to
* the nearest second. The number of milliseconds of sleep actually
* requested from the operating system is returned.
*
* ^SQLite implements this interface by calling the xSleep()
* method of the default [sqlite3_vfs] object.  If the xSleep() method
* of the default VFS is not implemented correctly, or not implemented at
* all, then the behavior of sqlite3_sleep() may deviate from the description
* in the previous paragraphs.
```

<a id="sym-634484"></a>

## sqlite3_win32_set_directory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6280 · prototype

```
SQLITE_API int sqlite3_win32_set_directory(unsigned long type,void * zValue)
```

Комментарий исходника

```
* CAPI3REF: Win32 Specific Interface
*
* These interfaces are available only on Windows.  The
* [sqlite3_win32_set_directory] interface is used to set the value associated
* with the [sqlite3_temp_directory] or [sqlite3_data_directory] variable, to
* zValue, depending on the value of the type parameter.  The zValue parameter
* should be NULL to cause the previous value to be freed via [sqlite3_free];
* a non-NULL value will be copied into memory obtained from [sqlite3_malloc]
* prior to being used.  The [sqlite3_win32_set_directory] interface returns
* [SQLITE_OK] to indicate success, [SQLITE_ERROR] if the type is unsupported,
* or [SQLITE_NOMEM] if memory could not be allocated.  The value of the
* [sqlite3_data_directory] variable is intended to act as a replacement for
* the current directory on the sub-platforms of Win32 where that concept is
* not present, e.g. WinRT and UWP.  The [sqlite3_win32_set_directory8] and
* [sqlite3_win32_set_directory16] interfaces behave exactly the same as the
* sqlite3_win32_set_directory interface except the string parameter must be
* UTF-8 or UTF-16, respectively.
```

<a id="sym-634485"></a>

## sqlite3_win32_set_directory8

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6284 · prototype

```
SQLITE_API int sqlite3_win32_set_directory8(unsigned long type,const char * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-634486"></a>

## sqlite3_win32_set_directory16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6285 · prototype

```
SQLITE_API int sqlite3_win32_set_directory16(unsigned long type,const void * zValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-634487"></a>

## sqlite3_get_autocommit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6318 · prototype

```
SQLITE_API int sqlite3_get_autocommit(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Test For Auto-Commit Mode
* KEYWORDS: {autocommit mode}
* METHOD: sqlite3
*
* ^The sqlite3_get_autocommit() interface returns non-zero or
* zero if the given database connection is or is not in autocommit mode,
* respectively.  ^Autocommit mode is on by default.
* ^Autocommit mode is disabled by a [BEGIN] statement.
* ^Autocommit mode is re-enabled by a [COMMIT] or [ROLLBACK].
*
* If certain kinds of errors occur on a statement within a multi-statement
* transaction (errors including [SQLITE_FULL], [SQLITE_IOERR],
* [SQLITE_NOMEM], [SQLITE_BUSY], and [SQLITE_INTERRUPT]) then the
* transaction might be rolled back automatically.  The only way to
* find out whether SQLite automatically rolled back the transaction after
* an error is to use this function.
*
* If another thread changes the autocommit status of the database
* connection while this routine is running, then the return value
* is undefined.
```

<a id="sym-634488"></a>

## sqlite3_db_handle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6331 · prototype

```
SQLITE_API sqlite3 * sqlite3_db_handle(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Find The Database Handle Of A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_db_handle interface returns the [database connection] handle
* to which a [prepared statement] belongs.  ^The [database connection]
* returned by sqlite3_db_handle is the same [database connection]
* that was the first argument
* to the [sqlite3_prepare_v2()] call (or its variants) that was used to
* create the statement in the first place.
```

<a id="sym-634489"></a>

## sqlite3_db_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6353 · prototype

```
SQLITE_API const char * sqlite3_db_name(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Return The Schema Name For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_name(D,N) interface returns a pointer to the schema name
* for the N-th database on database connection D, or a NULL pointer of N is
* out of range.  An N value of 0 means the main database file.  An N of 1 is
* the "temp" schema.  Larger values of N correspond to various ATTACH-ed
* databases.
*
* Space to hold the string that is returned by sqlite3_db_name() is managed
* by SQLite itself.  The string might be deallocated by any operation that
* changes the schema, including [ATTACH] or [DETACH] or calls to
* [sqlite3_serialize()] or [sqlite3_deserialize()], even operations that
* occur on a different thread.  Applications that need to
* remember the string long-term should make their own copy.  Applications that
* are accessing the same database connection simultaneously on multiple
* threads should mutex-protect calls to this API and should make their own
* private copy of the result prior to releasing the mutex.
```

<a id="sym-634490"></a>

## sqlite3_db_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6385 · prototype

```
SQLITE_API sqlite3_filename sqlite3_db_filename(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Return The Filename For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_filename(D,N) interface returns a pointer to the filename
* associated with database N of connection D.
* ^If there is no attached database N on the database
* connection D, or if database N is a temporary or in-memory database, then
* this function will return either a NULL pointer or an empty string.
*
* ^The string value returned by this routine is owned and managed by
* the database connection.  ^The value will be valid until the database N
* is [DETACH]-ed or until the database connection closes.
*
* ^The filename returned by this function is the output of the
* xFullPathname method of the [VFS].  ^In other words, the filename
* will be an absolute pathname, even if the filename used
* to open the database originally was a URI or relative pathname.
*
* If the filename pointer returned by this routine is not NULL, then it
* can be used as the filename input parameter to these routines:
* <ul>
* <li> [sqlite3_uri_parameter()]
* <li> [sqlite3_uri_boolean()]
* <li> [sqlite3_uri_int64()]
* <li> [sqlite3_filename_database()]
* <li> [sqlite3_filename_journal()]
* <li> [sqlite3_filename_wal()]
* </ul>
```

<a id="sym-634491"></a>

## sqlite3_db_readonly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6395 · prototype

```
SQLITE_API int sqlite3_db_readonly(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Determine if a database is read-only
* METHOD: sqlite3
*
* ^The sqlite3_db_readonly(D,N) interface returns 1 if the database N
* of connection D is read-only, 0 if it is read/write, or -1 if N is not
* the name of a database on connection D.
```

<a id="sym-634492"></a>

## sqlite3_txn_state

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6413 · prototype

```
SQLITE_API int sqlite3_txn_state(sqlite3 *,const char * zSchema)
```

Комментарий исходника

```
* CAPI3REF: Determine the transaction state of a database
* METHOD: sqlite3
*
* ^The sqlite3_txn_state(D,S) interface returns the current
* [transaction state] of schema S in database connection D.  ^If S is NULL,
* then the highest transaction state of any schema on database connection D
* is returned.  Transaction states are (in order of lowest to highest):
* <ol>
* <li value="0"> SQLITE_TXN_NONE
* <li value="1"> SQLITE_TXN_READ
* <li value="2"> SQLITE_TXN_WRITE
* </ol>
* ^If the S argument to sqlite3_txn_state(D,S) is not the name of
* a valid schema, then -1 is returned.
```

<a id="sym-634493"></a>

## sqlite3_next_stmt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6462 · prototype

```
SQLITE_API sqlite3_stmt * sqlite3_next_stmt(sqlite3 * pDb,sqlite3_stmt * pStmt)
```

Комментарий исходника

```
* CAPI3REF: Find the next prepared statement
* METHOD: sqlite3
*
* ^This interface returns a pointer to the next [prepared statement] after
* pStmt associated with the [database connection] pDb.  ^If pStmt is NULL
* then this interface returns a pointer to the first prepared statement
* associated with the database connection pDb.  ^If no prepared statement
* satisfies the conditions of this routine, it returns NULL.
*
* The [database connection] pointer D in a call to
* [sqlite3_next_stmt(D,S)] must refer to an open database
* connection and in particular must not be a NULL pointer.
```

<a id="sym-634494"></a>

## sqlite3_commit_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6511 · prototype

```
SQLITE_API void * sqlite3_commit_hook(sqlite3 *,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Commit And Rollback Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_commit_hook() interface registers a callback
* function to be invoked whenever a transaction is [COMMIT | committed].
* ^Any callback set by a previous call to sqlite3_commit_hook()
* for the same database connection is overridden.
* ^The sqlite3_rollback_hook() interface registers a callback
* function to be invoked whenever a transaction is [ROLLBACK | rolled back].
* ^Any callback set by a previous call to sqlite3_rollback_hook()
* for the same database connection is overridden.
* ^The pArg argument is passed through to the callback.
* ^If the callback on a commit hook function returns non-zero,
* then the commit is converted into a rollback.
*
* ^The sqlite3_commit_hook(D,C,P) and sqlite3_rollback_hook(D,C,P) functions
* return the P argument from the previous call of the same function
* on the same [database connection] D, or NULL for
* the first call for each function on D.
*
* The commit and rollback hook callbacks are not reentrant.
* The callback implementation must not do anything that will modify
* the database connection that invoked the callback.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the commit
* or rollback hook in the first place.
* Note that running any other SQL statements, including SELECT statements,
* or merely calling [sqlite3_prepare_v2()] and [sqlite3_step()] will modify
* the database connections for the meaning of "modify" in this paragraph.
*
* ^Registering a NULL function disables the callback.
*
* ^When the commit hook callback routine returns zero, the [COMMIT]
* operation is allowed to continue normally.  ^If the commit hook
* returns non-zero, then the [COMMIT] is converted into a [ROLLBACK].
* ^The rollback hook is invoked on a rollback that results from a commit
* hook returning non-zero, just as it would be with any other rollback.
*
* ^For the purposes of this API, a transaction is said to have been
* rolled back if an explicit "ROLLBACK" statement is executed, or
* an error or constraint causes an implicit rollback to occur.
* ^The rollback callback is not invoked if a transaction is
* automatically rolled back because the database connection is closed.
*
* See also the [sqlite3_update_hook()] interface.
```

<a id="sym-634495"></a>

## sqlite3_rollback_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6512 · prototype

```
SQLITE_API void * sqlite3_rollback_hook(sqlite3 *,void (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634496"></a>

## sqlite3_autovacuum_pages

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6572 · prototype

```
SQLITE_API int sqlite3_autovacuum_pages(sqlite3 * db,unsigned int (*)(void *,const char *,unsigned int,unsigned int,unsigned int),void *,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Autovacuum Compaction Amount Callback
* METHOD: sqlite3
*
* ^The sqlite3_autovacuum_pages(D,C,P,X) interface registers a callback
* function C that is invoked prior to each autovacuum of the database
* file.  ^The callback is passed a copy of the generic data pointer (P),
* the schema-name of the attached database that is being autovacuumed,
* the size of the database file in pages, the number of free pages,
* and the number of bytes per page, respectively.  The callback should
* return the number of free pages that should be removed by the
* autovacuum.  ^If the callback returns zero, then no autovacuum happens.
* ^If the value returned is greater than or equal to the number of
* free pages, then a complete autovacuum happens.
*
* <p>^If there are multiple ATTACH-ed database files that are being
* modified as part of a transaction commit, then the autovacuum pages
* callback is invoked separately for each file.
*
* <p><b>The callback is not reentrant.</b> The callback function should
* not attempt to invoke any other SQLite interface.  If it does, bad
* things may happen, including segmentation faults and corrupt database
* files.  The callback function should be a simple function that
* does some arithmetic on its input parameters and returns a result.
*
* ^The X parameter to sqlite3_autovacuum_pages(D,C,P,X) is an optional
* destructor for the P parameter.  ^If X is not NULL, then X(P) is
* invoked whenever the database connection closes or when the callback
* is overwritten by another invocation of sqlite3_autovacuum_pages().
*
* <p>^There is only one autovacuum pages callback per database connection.
* ^Each call to the sqlite3_autovacuum_pages() interface overrides all
* previous invocations for that database connection.  ^If the callback
* argument (C) to sqlite3_autovacuum_pages(D,C,P,X) is a NULL pointer,
* then the autovacuum steps callback is cancelled.  The return value
* from sqlite3_autovacuum_pages() is normally SQLITE_OK, but might
* be some other error code if something goes wrong.  The current
* implementation will only return SQLITE_OK or SQLITE_MISUSE, but other
* return codes might be added in future releases.
*
* <p>If no autovacuum pages callback is specified (the usual case) or
* a NULL pointer is provided for the callback,
* then the default behavior is to vacuum all free pages.  So, in other
* words, the default behavior is the same as if the callback function
* were something like this:
*
* <blockquote><pre>
* &nbsp;   unsigned int demonstration_autovac_pages_callback(
* &nbsp;     void *pClientData,
* &nbsp;     const char *zSchema,
* &nbsp;     unsigned int nDbPage,
* &nbsp;     unsigned int nFreePage,
* &nbsp;     unsigned int nBytePerPage
* &nbsp;   ){
* &nbsp;     return nFreePage;
* &nbsp;   }
* </pre></blockquote>
```

<a id="sym-634497"></a>

## sqlite3_update_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6629 · prototype

```
SQLITE_API void * sqlite3_update_hook(sqlite3 *,void (*)(void *,int,char const *,char const *,sqlite3_int64),void *)
```

Комментарий исходника

```
* CAPI3REF: Data Change Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_update_hook() interface registers a callback function
* with the [database connection] identified by the first argument
* to be invoked whenever a row is updated, inserted or deleted in
* a [rowid table].
* ^Any callback set by a previous call to this function
* for the same database connection is overridden.
*
* ^The second argument is a pointer to the function to invoke when a
* row is updated, inserted or deleted in a rowid table.
* ^The first argument to the callback is a copy of the third argument
* to sqlite3_update_hook().
* ^The second callback argument is one of [SQLITE_INSERT], [SQLITE_DELETE],
* or [SQLITE_UPDATE], depending on the operation that caused the callback
* to be invoked.
* ^The third and fourth arguments to the callback contain pointers to the
* database and table name containing the affected row.
* ^The final callback parameter is the [rowid] of the row.
* ^In the case of an update, this is the [rowid] after the update takes place.
*
* ^(The update hook is not invoked when internal system tables are
* modified (i.e. sqlite_sequence).)^
* ^The update hook is not invoked when [WITHOUT ROWID] tables are modified.
*
* ^In the current implementation, the update hook
* is not invoked when conflicting rows are deleted because of an
* [ON CONFLICT | ON CONFLICT REPLACE] clause.  ^Nor is the update hook
* invoked when rows are deleted using the [truncate optimization].
* The exceptions defined in this paragraph might change in a future
* release of SQLite.
*
* The update hook implementation must not do anything that will modify
* the database connection that invoked the update hook.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the update hook.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^The sqlite3_update_hook(D,C,P) function
* returns the P argument from the previous call
* on the same [database connection] D, or NULL for
* the first call on D.
*
* See also the [sqlite3_commit_hook()], [sqlite3_rollback_hook()],
* and [sqlite3_preupdate_hook()] interfaces.
```

<a id="sym-634498"></a>

## sqlite3_enable_shared_cache

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6679 · prototype

```
SQLITE_API int sqlite3_enable_shared_cache(int)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Shared Pager Cache
*
* ^(This routine enables or disables the sharing of the database cache
* and schema data structures between [database connection | connections]
* to the same database. Sharing is enabled if the argument is true
* and disabled if the argument is false.)^
*
* This interface is omitted if SQLite is compiled with
* [-DSQLITE_OMIT_SHARED_CACHE].  The [-DSQLITE_OMIT_SHARED_CACHE]
* compile-time option is recommended because the
* [use of shared cache mode is discouraged].
*
* ^Cache sharing is enabled and disabled for an entire process.
* This is a change as of SQLite [version 3.5.0] ([dateof:3.5.0]).
* In prior versions of SQLite,
* sharing was enabled or disabled for each thread separately.
*
* ^(The cache sharing mode set by this interface effects all subsequent
* calls to [sqlite3_open()], [sqlite3_open_v2()], and [sqlite3_open16()].
* Existing database connections continue to use the sharing mode
* that was in effect at the time they were opened.)^
*
* ^(This routine returns [SQLITE_OK] if shared cache was enabled or disabled
* successfully.  An [error code] is returned otherwise.)^
*
* ^Shared cache is disabled by default. It is recommended that it stay
* that way.  In other words, do not use this routine.  This interface
* continues to be provided for historical compatibility, but its use is
* discouraged.  Any use of shared cache is discouraged.  If shared cache
* must be used, it is recommended that shared cache only be enabled for
* individual database connections using the [sqlite3_open_v2()] interface
* with the [SQLITE_OPEN_SHAREDCACHE] flag.
*
* Note: This method is disabled on MacOS X 10.7 and iOS version 5.0
* and will always return SQLITE_MISUSE. On those systems,
* shared cache mode should be enabled per-database connection via
* [sqlite3_open_v2()] with [SQLITE_OPEN_SHAREDCACHE].
*
* This interface is threadsafe on processors where writing a
* 32-bit integer is atomic.
*
* See Also:  [SQLite Shared-Cache Mode]
```

<a id="sym-634499"></a>

## sqlite3_release_memory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6695 · prototype

```
SQLITE_API int sqlite3_release_memory(int)
```

Комментарий исходника

```
* CAPI3REF: Attempt To Free Heap Memory
*
* ^The sqlite3_release_memory() interface attempts to free N bytes
* of heap memory by deallocating non-essential memory allocations
* held by the database library.   Memory used to cache database
* pages to improve performance is an example of non-essential memory.
* ^sqlite3_release_memory() returns the number of bytes actually freed,
* which might be more or less than the amount requested.
* ^The sqlite3_release_memory() routine is a no-op returning zero
* if SQLite is not compiled with [SQLITE_ENABLE_MEMORY_MANAGEMENT].
*
* See also: [sqlite3_db_release_memory()]
```

<a id="sym-634500"></a>

## sqlite3_db_release_memory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6709 · prototype

```
SQLITE_API int sqlite3_db_release_memory(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Free Memory Used By A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_release_memory(D) interface attempts to free as much heap
* memory as possible from database connection D. Unlike the
* [sqlite3_release_memory()] interface, this interface is in effect even
* when the [SQLITE_ENABLE_MEMORY_MANAGEMENT] compile-time option is
* omitted.
*
* See also: [sqlite3_release_memory()]
```

<a id="sym-634501"></a>

## sqlite3_soft_heap_limit64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6775 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_soft_heap_limit64(sqlite3_int64 N)
```

Комментарий исходника

```
* CAPI3REF: Impose A Limit On Heap Size
*
* These interfaces impose limits on the amount of heap memory that will be
* by all database connections within a single process.
*
* ^The sqlite3_soft_heap_limit64() interface sets and/or queries the
* soft limit on the amount of heap memory that may be allocated by SQLite.
* ^SQLite strives to keep heap memory utilization below the soft heap
* limit by reducing the number of pages held in the page cache
* as heap memory usages approaches the limit.
* ^The soft heap limit is "soft" because even though SQLite strives to stay
* below the limit, it will exceed the limit rather than generate
* an [SQLITE_NOMEM] error.  In other words, the soft heap limit
* is advisory only.
*
* ^The sqlite3_hard_heap_limit64(N) interface sets a hard upper bound of
* N bytes on the amount of memory that will be allocated.  ^The
* sqlite3_hard_heap_limit64(N) interface is similar to
* sqlite3_soft_heap_limit64(N) except that memory allocations will fail
* when the hard heap limit is reached.
*
* ^The return value from both sqlite3_soft_heap_limit64() and
* sqlite3_hard_heap_limit64() is the size of
* the heap limit prior to the call, or negative in the case of an
* error.  ^If the argument N is negative
* then no change is made to the heap limit.  Hence, the current
* size of heap limits can be determined by invoking
* sqlite3_soft_heap_limit64(-1) or sqlite3_hard_heap_limit(-1).
*
* ^Setting the heap limits to zero disables the heap limiter mechanism.
*
* ^The soft heap limit may not be greater than the hard heap limit.
* ^If the hard heap limit is enabled and if sqlite3_soft_heap_limit(N)
* is invoked with a value of N that is greater than the hard heap limit,
* the soft heap limit is set to the value of the hard heap limit.
* ^The soft heap limit is automatically enabled whenever the hard heap
* limit is enabled. ^When sqlite3_hard_heap_limit64(N) is invoked and
* the soft heap limit is outside the range of 1..N, then the soft heap
* limit is set to N.  ^Invoking sqlite3_soft_heap_limit64(0) when the
* hard heap limit is enabled makes the soft heap limit equal to the
* hard heap limit.
*
* The memory allocation limits can also be adjusted using
* [PRAGMA soft_heap_limit] and [PRAGMA hard_heap_limit].
*
* ^(The heap limits are not enforced in the current implementation
* if one or more of following conditions are true:
*
* <ul>
* <li> The limit value is set to zero.
* <li> Memory accounting is disabled using a combination of the
*      [sqlite3_config]([SQLITE_CONFIG_MEMSTATUS],...) start-time option and
*      the [SQLITE_DEFAULT_MEMSTATUS] compile-time option.
* <li> An alternative page cache implementation is specified using
*      [sqlite3_config]([SQLITE_CONFIG_PCACHE2],...).
* <li> The page cache allocates from its own memory pool supplied
*      by [sqlite3_config]([SQLITE_CONFIG_PAGECACHE],...) rather than
*      from the heap.
* </ul>)^
*
* The circumstances under which SQLite will enforce the heap limits may
* changes in future releases of SQLite.
```

<a id="sym-634502"></a>

## sqlite3_hard_heap_limit64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6776 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_hard_heap_limit64(sqlite3_int64 N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634503"></a>

## sqlite3_soft_heap_limit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6787 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_soft_heap_limit(int N)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Soft Heap Limit Interface
* DEPRECATED
*
* This is a deprecated version of the [sqlite3_soft_heap_limit64()]
* interface.  This routine is provided for historical compatibility
* only.  All new applications should use the
* [sqlite3_soft_heap_limit64()] interface rather than this one.
```

<a id="sym-634504"></a>

## sqlite3_table_column_metadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6859 · prototype

```
SQLITE_API int sqlite3_table_column_metadata(sqlite3 * db,const char * zDbName,const char * zTableName,const char * zColumnName,char const ** pzDataType,char const ** pzCollSeq,int * pNotNull,int * pPrimaryKey,int * pAutoinc)
```

Комментарий исходника

```
* CAPI3REF: Extract Metadata About A Column Of A Table
* METHOD: sqlite3
*
* ^(The sqlite3_table_column_metadata(X,D,T,C,....) routine returns
* information about column C of table T in database D
* on [database connection] X.)^  ^The sqlite3_table_column_metadata()
* interface returns SQLITE_OK and fills in the non-NULL pointers in
* the final five arguments with appropriate values if the specified
* column exists.  ^The sqlite3_table_column_metadata() interface returns
* SQLITE_ERROR if the specified column does not exist.
* ^If the column-name parameter to sqlite3_table_column_metadata() is a
* NULL pointer, then this routine simply checks for the existence of the
* table and returns SQLITE_OK if the table exists and SQLITE_ERROR if it
* does not.  If the table name parameter T in a call to
* sqlite3_table_column_metadata(X,D,T,C,...) is NULL then the result is
* undefined behavior.
*
* ^The column is identified by the second, third and fourth parameters to
* this function. ^(The second parameter is either the name of the database
* (i.e. "main", "temp", or an attached database) containing the specified
* table or NULL.)^ ^If it is NULL, then all attached databases are searched
* for the table using the same algorithm used by the database engine to
* resolve unqualified table references.
*
* ^The third and fourth parameters to this function are the table and column
* name of the desired column, respectively.
*
* ^Metadata is returned by writing to the memory locations passed as the 5th
* and subsequent parameters to this function. ^Any of these arguments may be
* NULL, in which case the corresponding element of metadata is omitted.
*
* ^(<blockquote>
* <table border="1">
* <tr><th> Parameter <th> Output<br>Type <th>  Description
*
* <tr><td> 5th <td> const char* <td> Data type
* <tr><td> 6th <td> const char* <td> Name of default collation sequence
* <tr><td> 7th <td> int         <td> True if column has a NOT NULL constraint
* <tr><td> 8th <td> int         <td> True if column is part of the PRIMARY KEY
* <tr><td> 9th <td> int         <td> True if column is [AUTOINCREMENT]
* </table>
* </blockquote>)^
*
* ^The memory pointed to by the character pointers returned for the
* declaration type and collation sequence is valid until the next
* call to any SQLite API function.
*
* ^If the specified table is actually a view, an [error code] is returned.
*
* ^If the specified column is "rowid", "oid" or "_rowid_" and the table
* is not a [WITHOUT ROWID] table and an
* [INTEGER PRIMARY KEY] column has been explicitly declared, then the output
* parameters are set for the explicitly declared column. ^(If there is no
* [INTEGER PRIMARY KEY] column, then the outputs
* for the [rowid] are set as follows:
*
* <pre>
*     data type: "INTEGER"
*     collation sequence: "BINARY"
*     not null: 0
*     primary key: 1
*     auto increment: 0
* </pre>)^
*
* ^This function causes all database schemas to be read from disk and
* parsed, if that has not already been done, and returns an error if
* any errors are encountered while loading the schema.
```

<a id="sym-634505"></a>

## sqlite3_load_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6915 · prototype

```
SQLITE_API int sqlite3_load_extension(sqlite3 * db,const char * zFile,const char * zProc,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load An Extension
* METHOD: sqlite3
*
* ^This interface loads an SQLite extension library from the named file.
*
* ^The sqlite3_load_extension() interface attempts to load an
* [SQLite extension] library contained in the file zFile.  If
* the file cannot be loaded directly, attempts are made to load
* with various operating-system specific extensions added.
* So for example, if "samplelib" cannot be loaded, then names like
* "samplelib.so" or "samplelib.dylib" or "samplelib.dll" might
* be tried also.
*
* ^The entry point is zProc.
* ^(zProc may be 0, in which case SQLite will try to come up with an
* entry point name on its own.  It first tries "sqlite3_extension_init".
* If that does not work, it constructs a name "sqlite3_X_init" where the
* X is consists of the lower-case equivalent of all ASCII alphabetic
* characters in the filename from the last "/" to the first following
* "." and omitting any initial "lib".)^
* ^The sqlite3_load_extension() interface returns
* [SQLITE_OK] on success and [SQLITE_ERROR] if something goes wrong.
* ^If an error occurs and pzErrMsg is not 0, then the
* [sqlite3_load_extension()] interface shall attempt to
* fill *pzErrMsg with error message text stored in memory
* obtained from [sqlite3_malloc()]. The calling function
* should free this memory by calling [sqlite3_free()].
*
* ^Extension loading must be enabled using
* [sqlite3_enable_load_extension()] or
* [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],1,NULL)
* prior to calling this API,
* otherwise an error will be returned.
*
* <b>Security warning:</b> It is recommended that the
* [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method be used to enable only this
* interface.  The use of the [sqlite3_enable_load_extension()] interface
* should be avoided.  This will keep the SQL function [load_extension()]
* disabled and prevent SQL injections from giving attackers
* access to extension loading capabilities.
*
* See also the [load_extension() SQL function].
```

<a id="sym-634506"></a>

## sqlite3_enable_load_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6947 · prototype

```
SQLITE_API int sqlite3_enable_load_extension(sqlite3 * db,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extension Loading
* METHOD: sqlite3
*
* ^So as not to open security holes in older applications that are
* unprepared to deal with [extension loading], and as a means of disabling
* [extension loading] while evaluating user-entered SQL, the following API
* is provided to turn the [sqlite3_load_extension()] mechanism on and off.
*
* ^Extension loading is off by default.
* ^Call the sqlite3_enable_load_extension() routine with onoff==1
* to turn extension loading on and call it with onoff==0 to turn
* it back off again.
*
* ^This interface enables or disables both the C-API
* [sqlite3_load_extension()] and the SQL function [load_extension()].
* ^(Use [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],..)
* to enable or disable only the C-API.)^
*
* <b>Security warning:</b> It is recommended that extension loading
* be enabled using the [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method
* rather than this interface, so the [load_extension()] SQL function
* remains disabled. This will prevent SQL injections from giving attackers
* access to extension loading capabilities.
```

<a id="sym-634507"></a>

## sqlite3_auto_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6985 · prototype

```
SQLITE_API int sqlite3_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Automatically Load Statically Linked Extensions
*
* ^This interface causes the xEntryPoint() function to be invoked for
* each new [database connection] that is created.  The idea here is that
* xEntryPoint() is the entry point for a statically linked [SQLite extension]
* that is to be automatically loaded into all new database connections.
*
* ^(Even though the function prototype shows that xEntryPoint() takes
* no arguments and returns void, SQLite invokes xEntryPoint() with three
* arguments and expects an integer result as if the signature of the
* entry point where as follows:
*
* <blockquote><pre>
* &nbsp;  int xEntryPoint(
* &nbsp;    sqlite3 *db,
* &nbsp;    const char **pzErrMsg,
* &nbsp;    const struct sqlite3_api_routines *pThunk
* &nbsp;  );
* </pre></blockquote>)^
*
* If the xEntryPoint routine encounters an error, it should make *pzErrMsg
* point to an appropriate error message (obtained from [sqlite3_mprintf()])
* and return an appropriate [error code].  ^SQLite ensures that *pzErrMsg
* is NULL before calling the xEntryPoint().  ^SQLite will invoke
* [sqlite3_free()] on *pzErrMsg after xEntryPoint() returns.  ^If any
* xEntryPoint() returns an error, the [sqlite3_open()], [sqlite3_open16()],
* or [sqlite3_open_v2()] call that provoked the xEntryPoint() will fail.
*
* ^Calling sqlite3_auto_extension(X) with an entry point X that is already
* on the list of automatic extensions is a harmless no-op. ^No entry point
* will be called more than once for each database connection that is opened.
*
* See also: [sqlite3_reset_auto_extension()]
* and [sqlite3_cancel_auto_extension()]
```

<a id="sym-634508"></a>

## sqlite3_cancel_auto_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 6997 · prototype

```
SQLITE_API int sqlite3_cancel_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Cancel Automatic Extension Loading
*
* ^The [sqlite3_cancel_auto_extension(X)] interface unregisters the
* initialization routine X that was registered using a prior call to
* [sqlite3_auto_extension(X)].  ^The [sqlite3_cancel_auto_extension(X)]
* routine returns 1 if initialization routine X was successfully
* unregistered and it returns 0 if X was not on the list of initialization
* routines.
```

<a id="sym-634509"></a>

## sqlite3_reset_auto_extension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7005 · prototype

```
SQLITE_API void sqlite3_reset_auto_extension(void)
```

Комментарий исходника

```
* CAPI3REF: Reset Automatic Extension Loading
*
* ^This interface disables all automatic extensions previously
* registered using [sqlite3_auto_extension()].
```

<a id="sym-634510"></a>

## sqlite3_create_module

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7309 · prototype

```
SQLITE_API int sqlite3_create_module(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData)
```

Комментарий исходника

```
* CAPI3REF: Register A Virtual Table Implementation
* METHOD: sqlite3
*
* ^These routines are used to register a new [virtual table module] name.
* ^Module names must be registered before
* creating a new [virtual table] using the module and before using a
* preexisting [virtual table] for the module.
*
* ^The module name is registered on the [database connection] specified
* by the first parameter.  ^The name of the module is given by the
* second parameter.  ^The third parameter is a pointer to
* the implementation of the [virtual table module].   ^The fourth
* parameter is an arbitrary client data pointer that is passed through
* into the [xCreate] and [xConnect] methods of the virtual table module
* when a new virtual table is be being created or reinitialized.
*
* ^The sqlite3_create_module_v2() interface has a fifth parameter which
* is a pointer to a destructor for the pClientData.  ^SQLite will
* invoke the destructor function (if it is not NULL) when SQLite
* no longer needs the pClientData pointer.  ^The destructor will also
* be invoked if the call to sqlite3_create_module_v2() fails.
* ^The sqlite3_create_module()
* interface is equivalent to sqlite3_create_module_v2() with a NULL
* destructor.
*
* ^If the third parameter (the pointer to the sqlite3_module object) is
* NULL then no new module is created and any existing modules with the
* same name are dropped.
*
* See also: [sqlite3_drop_modules()]
```

<a id="sym-634511"></a>

## sqlite3_create_module_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7315 · prototype

```
SQLITE_API int sqlite3_create_module_v2(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData,void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-634512"></a>

## sqlite3_drop_modules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7335 · prototype

```
SQLITE_API int sqlite3_drop_modules(sqlite3 * db,const char ** azKeep)
```

Комментарий исходника

```
* CAPI3REF: Remove Unnecessary Virtual Table Implementations
* METHOD: sqlite3
*
* ^The sqlite3_drop_modules(D,L) interface removes all virtual
* table modules from database connection D except those named on list L.
* The L parameter must be either NULL or a pointer to an array of pointers
* to strings where the array is terminated by a single NULL pointer.
* ^If the L parameter is NULL, then all virtual table modules are removed.
*
* See also: [sqlite3_create_module()]
```

<a id="sym-634513"></a>

## sqlite3_declare_vtab

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7395 · prototype

```
SQLITE_API int sqlite3_declare_vtab(sqlite3 *,const char * zSQL)
```

Комментарий исходника

```
* CAPI3REF: Declare The Schema Of A Virtual Table
*
* ^The [xCreate] and [xConnect] methods of a
* [virtual table module] call this interface
* to declare the format (the names and datatypes of the columns) of
* the virtual tables they implement.
```

<a id="sym-634514"></a>

## sqlite3_overload_function

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7414 · prototype

```
SQLITE_API int sqlite3_overload_function(sqlite3 *,const char * zFuncName,int nArg)
```

Комментарий исходника

```
* CAPI3REF: Overload A Function For A Virtual Table
* METHOD: sqlite3
*
* ^(Virtual tables can provide alternative implementations of functions
* using the [xFindFunction] method of the [virtual table module].
* But global versions of those functions
* must exist in order to be overloaded.)^
*
* ^(This API makes sure a global version of a function with a particular
* name and number of parameters exists.  If no such function exists
* before this API is called, a new function is created.)^  ^The implementation
* of the new function always causes an exception to be thrown.  So
* the new function is not good for anything by itself.  Its only
* purpose is to be a placeholder function that can be overloaded
* by a [virtual table].
```

<a id="sym-634515"></a>

## sqlite3_blob_open

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7523 · prototype

```
SQLITE_API int sqlite3_blob_open(sqlite3 *,const char * zDb,const char * zTable,const char * zColumn,sqlite3_int64 iRow,int flags,sqlite3_blob ** ppBlob)
```

Комментарий исходника

```
* CAPI3REF: Open A BLOB For Incremental I/O
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_blob
*
* ^(This interfaces opens a [BLOB handle | handle] to the BLOB located
* in row iRow, column zColumn, table zTable in database zDb;
* in other words, the same BLOB that would be selected by:
*
* <pre>
*     SELECT zColumn FROM zDb.zTable WHERE [rowid] = iRow;
* </pre>)^
*
* ^(Parameter zDb is not the filename that contains the database, but
* rather the symbolic name of the database. For attached databases, this is
* the name that appears after the AS keyword in the [ATTACH] statement.
* For the main database file, the database name is "main". For TEMP
* tables, the database name is "temp".)^
*
* ^If the flags parameter is non-zero, then the BLOB is opened for read
* and write access. ^If the flags parameter is zero, the BLOB is opened for
* read-only access.
*
* ^(On success, [SQLITE_OK] is returned and the new [BLOB handle] is stored
* in *ppBlob. Otherwise an [error code] is returned and, unless the error
* code is SQLITE_MISUSE, *ppBlob is set to NULL.)^ ^This means that, provided
* the API is not misused, it is always safe to call [sqlite3_blob_close()]
* on *ppBlob after this function it returns.
*
* This function fails with SQLITE_ERROR if any of the following are true:
* <ul>
*   <li> ^(Database zDb does not exist)^,
*   <li> ^(Table zTable does not exist within database zDb)^,
*   <li> ^(Table zTable is a WITHOUT ROWID table)^,
*   <li> ^(Column zColumn does not exist)^,
*   <li> ^(Row iRow is not present in the table)^,
*   <li> ^(The specified column of row iRow contains a value that is not
*         a TEXT or BLOB value)^,
*   <li> ^(Column zColumn is part of an index, PRIMARY KEY or UNIQUE
*         constraint and the blob is being opened for read/write access)^,
*   <li> ^([foreign key constraints | Foreign key constraints] are enabled,
*         column zColumn is part of a [child key] definition and the blob is
*         being opened for read/write access)^.
* </ul>
*
* ^Unless it returns SQLITE_MISUSE, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* A BLOB referenced by sqlite3_blob_open() may be read using the
* [sqlite3_blob_read()] interface and modified by using
* [sqlite3_blob_write()].  The [BLOB handle] can be moved to a
* different row of the same table using the [sqlite3_blob_reopen()]
* interface.  However, the column, table, or database of a [BLOB handle]
* cannot be changed after the [BLOB handle] is opened.
*
* ^(If the row that a BLOB handle points to is modified by an
* [UPDATE], [DELETE], or by [ON CONFLICT] side-effects
* then the BLOB handle is marked as "expired".
* This is true if any column of the row is changed, even a column
* other than the one the BLOB handle is open on.)^
* ^Calls to [sqlite3_blob_read()] and [sqlite3_blob_write()] for
* an expired BLOB handle fail with a return code of [SQLITE_ABORT].
* ^(Changes written into a BLOB prior to the BLOB expiring are not
* rolled back by the expiration of the BLOB.  Such changes will eventually
* commit if the transaction continues to completion.)^
*
* ^Use the [sqlite3_blob_bytes()] interface to determine the size of
* the opened blob.  ^The size of a blob may not be changed by this
* interface.  Use the [UPDATE] SQL command to change the size of a
* blob.
*
* ^The [sqlite3_bind_zeroblob()] and [sqlite3_result_zeroblob()] interfaces
* and the built-in [zeroblob] SQL function may be used to create a
* zero-filled blob to read or write using the incremental-blob interface.
*
* To avoid a resource leak, every open [BLOB handle] should eventually
* be released by a call to [sqlite3_blob_close()].
*
* See also: [sqlite3_blob_close()],
* [sqlite3_blob_reopen()], [sqlite3_blob_read()],
* [sqlite3_blob_bytes()], [sqlite3_blob_write()].
```

<a id="sym-634516"></a>

## sqlite3_blob_reopen

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7556 · prototype

```
SQLITE_API int sqlite3_blob_reopen(sqlite3_blob *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Move a BLOB Handle to a New Row
* METHOD: sqlite3_blob
*
* ^This function is used to move an existing [BLOB handle] so that it points
* to a different row of the same database table. ^The new row is identified
* by the rowid value passed as the second argument. Only the row can be
* changed. ^The database, table and column on which the blob handle is open
* remain the same. Moving an existing [BLOB handle] to a new row is
* faster than closing the existing handle and opening a new one.
*
* ^(The new row must meet the same criteria as for [sqlite3_blob_open()] -
* it must exist and there must be either a blob or text value stored in
* the nominated column.)^ ^If the new row is not present in the table, or if
* it does not contain a blob or text value, or if another error occurs, an
* SQLite error code is returned and the blob handle is considered aborted.
* ^All subsequent calls to [sqlite3_blob_read()], [sqlite3_blob_write()] or
* [sqlite3_blob_reopen()] on an aborted blob handle immediately return
* SQLITE_ABORT. ^Calling [sqlite3_blob_bytes()] on an aborted blob handle
* always returns zero.
*
* ^This function sets the database handle error code and message.
```

<a id="sym-634517"></a>

## sqlite3_blob_close

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7579 · prototype

```
SQLITE_API int sqlite3_blob_close(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Close A BLOB Handle
* DESTRUCTOR: sqlite3_blob
*
* ^This function closes an open [BLOB handle]. ^(The BLOB handle is closed
* unconditionally.  Even if this routine returns an error code, the
* handle is still closed.)^
*
* ^If the blob handle being closed was opened for read-write access, and if
* the database is in auto-commit mode and there are no other open read-write
* blob handles or active write statements, the current transaction is
* committed. ^If an error occurs while committing the transaction, an error
* code is returned and the transaction rolled back.
*
* Calling this function with an argument that is not a NULL pointer or an
* open blob handle results in undefined behaviour. ^Calling this routine
* with a null pointer (such as would be returned by a failed call to
* [sqlite3_blob_open()]) is a harmless no-op. ^Otherwise, if this function
* is passed a valid open blob handle, the values returned by the
* sqlite3_errcode() and sqlite3_errmsg() functions are set before returning.
```

<a id="sym-634518"></a>

## sqlite3_blob_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7595 · prototype

```
SQLITE_API int sqlite3_blob_bytes(sqlite3_blob *)
```

Комментарий исходника

```
* CAPI3REF: Return The Size Of An Open BLOB
* METHOD: sqlite3_blob
*
* ^Returns the size in bytes of the BLOB accessible via the
* successfully opened [BLOB handle] in its only argument.  ^The
* incremental blob I/O routines can only read or overwriting existing
* blob content; they cannot change the size of a blob.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
```

<a id="sym-634519"></a>

## sqlite3_blob_read

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7624 · prototype

```
SQLITE_API int sqlite3_blob_read(sqlite3_blob *,void * Z,int N,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Read Data From A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to read data from an open [BLOB handle] into a
* caller-supplied buffer. N bytes of data are copied into buffer Z
* from the open BLOB, starting at offset iOffset.)^
*
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is read.  ^If N or iOffset is
* less than zero, [SQLITE_ERROR] is returned and no data is read.
* ^The size of the blob (and hence the maximum value of N+iOffset)
* can be determined using the [sqlite3_blob_bytes()] interface.
*
* ^An attempt to read from an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].
*
* ^(On success, sqlite3_blob_read() returns SQLITE_OK.
* Otherwise, an [error code] or an [extended error code] is returned.)^
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_write()].
```

<a id="sym-634520"></a>

## sqlite3_blob_write

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7666 · prototype

```
SQLITE_API int sqlite3_blob_write(sqlite3_blob *,const void * z,int n,int iOffset)
```

Комментарий исходника

```
* CAPI3REF: Write Data Into A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to write data into an open [BLOB handle] from a
* caller-supplied buffer. N bytes of data are copied from the buffer Z
* into the open BLOB, starting at offset iOffset.)^
*
* ^(On success, sqlite3_blob_write() returns SQLITE_OK.
* Otherwise, an  [error code] or an [extended error code] is returned.)^
* ^Unless SQLITE_MISUSE is returned, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* ^If the [BLOB handle] passed as the first argument was not opened for
* writing (the flags parameter to [sqlite3_blob_open()] was zero),
* this function returns [SQLITE_READONLY].
*
* This function may only modify the contents of the BLOB; it is
* not possible to increase the size of a BLOB using this API.
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is written. The size of the
* BLOB (and hence the maximum value of N+iOffset) can be determined
* using the [sqlite3_blob_bytes()] interface. ^If N or iOffset are less
* than zero [SQLITE_ERROR] is returned and no data is written.
*
* ^An attempt to write to an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].  ^Writes to the BLOB that occurred
* before the [BLOB handle] expired are not rolled back by the
* expiration of the handle, though of course those changes might
* have been overwritten by the statement that expired the BLOB handle
* or by other independent statements.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_read()].
```

<a id="sym-634521"></a>

## sqlite3_vfs_find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7697 · prototype

```
SQLITE_API sqlite3_vfs * sqlite3_vfs_find(const char * zVfsName)
```

Комментарий исходника

```
* CAPI3REF: Virtual File System Objects
*
* A virtual filesystem (VFS) is an [sqlite3_vfs] object
* that SQLite uses to interact
* with the underlying operating system.  Most SQLite builds come with a
* single default VFS that is appropriate for the host computer.
* New VFSes can be registered and existing VFSes can be unregistered.
* The following interfaces are provided.
*
* ^The sqlite3_vfs_find() interface returns a pointer to a VFS given its name.
* ^Names are case sensitive.
* ^Names are zero-terminated UTF-8 strings.
* ^If there is no match, a NULL pointer is returned.
* ^If zVfsName is NULL then the default VFS is returned.
*
* ^New VFSes are registered with sqlite3_vfs_register().
* ^Each new VFS becomes the default VFS if the makeDflt flag is set.
* ^The same VFS can be registered multiple times without injury.
* ^To make an existing VFS into the default VFS, register it again
* with the makeDflt flag set.  If two different VFSes with the
* same name are registered, the behavior is undefined.  If a
* VFS is registered with a name that is NULL or an empty string,
* then the behavior is undefined.
*
* ^Unregister a VFS with the sqlite3_vfs_unregister() interface.
* ^(If the default VFS is unregistered, another VFS is chosen as
* the default.  The choice for the new VFS is arbitrary.)^
```

<a id="sym-634522"></a>

## sqlite3_vfs_register

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7698 · prototype

```
SQLITE_API int sqlite3_vfs_register(sqlite3_vfs *,int makeDflt)
```

Реализация для этой записи пока не установлена.

<a id="sym-634523"></a>

## sqlite3_vfs_unregister

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7699 · prototype

```
SQLITE_API int sqlite3_vfs_unregister(sqlite3_vfs *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634524"></a>

## sqlite3_mutex_alloc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7815 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_mutex_alloc(int)
```

[Одноимённые определения макроса](macros.md#macro-2351)

Комментарий исходника

```
* CAPI3REF: Mutexes
*
* The SQLite core uses these routines for thread
* synchronization. Though they are intended for internal
* use by SQLite, code that links against SQLite is
* permitted to use any of these routines.
*
* The SQLite source code contains multiple implementations
* of these mutex routines.  An appropriate implementation
* is selected automatically at compile-time.  The following
* implementations are available in the SQLite core:
*
* <ul>
* <li>   SQLITE_MUTEX_PTHREADS
* <li>   SQLITE_MUTEX_W32
* <li>   SQLITE_MUTEX_NOOP
* </ul>
*
* The SQLITE_MUTEX_NOOP implementation is a set of routines
* that does no real locking and is appropriate for use in
* a single-threaded application.  The SQLITE_MUTEX_PTHREADS and
* SQLITE_MUTEX_W32 implementations are appropriate for use on Unix
* and Windows.
*
* If SQLite is compiled with the SQLITE_MUTEX_APPDEF preprocessor
* macro defined (with "-DSQLITE_MUTEX_APPDEF=1"), then no mutex
* implementation is included with the library. In this case the
* application must supply a custom mutex implementation using the
* [SQLITE_CONFIG_MUTEX] option of the sqlite3_config() function
* before calling sqlite3_initialize() or any other public sqlite3_
* function that calls sqlite3_initialize().
*
* ^The sqlite3_mutex_alloc() routine allocates a new
* mutex and returns a pointer to it. ^The sqlite3_mutex_alloc()
* routine returns NULL if it is unable to allocate the requested
* mutex.  The argument to sqlite3_mutex_alloc() must one of these
* integer constants:
*
* <ul>
* <li>  SQLITE_MUTEX_FAST
* <li>  SQLITE_MUTEX_RECURSIVE
* <li>  SQLITE_MUTEX_STATIC_MAIN
* <li>  SQLITE_MUTEX_STATIC_MEM
* <li>  SQLITE_MUTEX_STATIC_OPEN
* <li>  SQLITE_MUTEX_STATIC_PRNG
* <li>  SQLITE_MUTEX_STATIC_LRU
* <li>  SQLITE_MUTEX_STATIC_PMEM
* <li>  SQLITE_MUTEX_STATIC_APP1
* <li>  SQLITE_MUTEX_STATIC_APP2
* <li>  SQLITE_MUTEX_STATIC_APP3
* <li>  SQLITE_MUTEX_STATIC_VFS1
* <li>  SQLITE_MUTEX_STATIC_VFS2
* <li>  SQLITE_MUTEX_STATIC_VFS3
* </ul>
*
* ^The first two constants (SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE)
* cause sqlite3_mutex_alloc() to create
* a new mutex.  ^The new mutex is recursive when SQLITE_MUTEX_RECURSIVE
* is used but not necessarily so when SQLITE_MUTEX_FAST is used.
* The mutex implementation does not need to make a distinction
* between SQLITE_MUTEX_RECURSIVE and SQLITE_MUTEX_FAST if it does
* not want to.  SQLite will only request a recursive mutex in
* cases where it really needs one.  If a faster non-recursive mutex
* implementation is available on the host platform, the mutex subsystem
* might return such a mutex in response to SQLITE_MUTEX_FAST.
*
* ^The other allowed parameters to sqlite3_mutex_alloc() (anything other
* than SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE) each return
* a pointer to a static preexisting mutex.  ^Nine static mutexes are
* used by the current version of SQLite.  Future versions of SQLite
* may add additional static mutexes.  Static mutexes are for internal
* use by SQLite only.  Applications that use SQLite mutexes should
* use only the dynamic mutexes returned by SQLITE_MUTEX_FAST or
* SQLITE_MUTEX_RECURSIVE.
*
* ^Note that if one of the dynamic mutex parameters (SQLITE_MUTEX_FAST
* or SQLITE_MUTEX_RECURSIVE) is used then sqlite3_mutex_alloc()
* returns a different mutex on every call.  ^For the static
* mutex types, the same mutex is returned on every call that has
* the same type number.
*
* ^The sqlite3_mutex_free() routine deallocates a previously
* allocated dynamic mutex.  Attempting to deallocate a static
* mutex results in undefined behavior.
*
* ^The sqlite3_mutex_enter() and sqlite3_mutex_try() routines attempt
* to enter a mutex.  ^If another thread is already within the mutex,
* sqlite3_mutex_enter() will block and sqlite3_mutex_try() will return
* SQLITE_BUSY.  ^The sqlite3_mutex_try() interface returns [SQLITE_OK]
* upon successful entry.  ^(Mutexes created using
* SQLITE_MUTEX_RECURSIVE can be entered multiple times by the same thread.
* In such cases, the
* mutex must be exited an equal number of times before another thread
* can enter.)^  If the same thread tries to enter any mutex other
* than an SQLITE_MUTEX_RECURSIVE more than once, the behavior is undefined.
*
* ^(Some systems (for example, Windows 95) do not support the operation
* implemented by sqlite3_mutex_try().  On those systems, sqlite3_mutex_try()
* will always return SQLITE_BUSY. The SQLite core only ever uses
* sqlite3_mutex_try() as an optimization so this is acceptable
* behavior.)^
*
* ^The sqlite3_mutex_leave() routine exits a mutex that was
* previously entered by the same thread.   The behavior
* is undefined if the mutex is not currently entered by the
* calling thread or is not currently allocated.
*
* ^If the argument to sqlite3_mutex_enter(), sqlite3_mutex_try(), or
* sqlite3_mutex_leave() is a NULL pointer, then all three routines
* behave as no-ops.
*
* See also: [sqlite3_mutex_held()] and [sqlite3_mutex_notheld()].
```

<a id="sym-634525"></a>

## sqlite3_mutex_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7816 · prototype

```
SQLITE_API void sqlite3_mutex_free(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2353)

<a id="sym-634526"></a>

## sqlite3_mutex_enter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7817 · prototype

```
SQLITE_API void sqlite3_mutex_enter(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2352)

<a id="sym-634527"></a>

## sqlite3_mutex_try

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7818 · prototype

```
SQLITE_API int sqlite3_mutex_try(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2357)

<a id="sym-634528"></a>

## sqlite3_mutex_leave

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7819 · prototype

```
SQLITE_API void sqlite3_mutex_leave(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2355)

<a id="sym-634529"></a>

## sqlite3_mutex_held

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7929 · prototype

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2354)

<a id="sym-634530"></a>

## sqlite3_mutex_notheld

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7930 · prototype

```
SQLITE_API int sqlite3_mutex_notheld(sqlite3_mutex *)
```

[Одноимённые определения макроса](macros.md#macro-2356)

<a id="sym-634531"></a>

## sqlite3_db_mutex

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 7974 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_db_mutex(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Retrieve the mutex for a database connection
* METHOD: sqlite3
*
* ^This interface returns a pointer the [sqlite3_mutex] object that
* serializes access to the [database connection] given in the argument
* when the [threading mode] is Serialized.
* ^If the [threading mode] is Single-thread or Multi-thread then this
* routine returns a NULL pointer.
```

<a id="sym-634532"></a>

## sqlite3_file_control

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8017 · prototype

```
SQLITE_API int sqlite3_file_control(sqlite3 *,const char * zDbName,int op,void *)
```

Комментарий исходника

```
* CAPI3REF: Low-Level Control Of Database Files
* METHOD: sqlite3
* KEYWORDS: {file control}
*
* ^The [sqlite3_file_control()] interface makes a direct call to the
* xFileControl method for the [sqlite3_io_methods] object associated
* with a particular database identified by the second argument. ^The
* name of the database is "main" for the main database or "temp" for the
* TEMP database, or the name that appears after the AS keyword for
* databases that are added using the [ATTACH] SQL command.
* ^A NULL pointer can be used in place of "main" to refer to the
* main database file.
* ^The third and fourth parameters to this routine
* are passed directly through to the second and third parameters of
* the xFileControl method.  ^The return value of the xFileControl
* method becomes the return value of this routine.
*
* A few opcodes for [sqlite3_file_control()] are handled directly
* by the SQLite core and never invoke the
* sqlite3_io_methods.xFileControl method.
* ^The [SQLITE_FCNTL_FILE_POINTER] value for the op parameter causes
* a pointer to the underlying [sqlite3_file] object to be written into
* the space pointed to by the 4th parameter.  The
* [SQLITE_FCNTL_JOURNAL_POINTER] works similarly except that it returns
* the [sqlite3_file] object associated with the journal file instead of
* the main database.  The [SQLITE_FCNTL_VFS_POINTER] opcode returns
* a pointer to the underlying [sqlite3_vfs] object for the file.
* The [SQLITE_FCNTL_DATA_VERSION] returns the data version counter
* from the pager.
*
* ^If the second parameter (zDbName) does not match the name of any
* open database file, then SQLITE_ERROR is returned.  ^This error
* code is not remembered and will not be recalled by [sqlite3_errcode()]
* or [sqlite3_errmsg()].  The underlying xFileControl method might
* also return SQLITE_ERROR.  There is no way to distinguish between
* an incorrect zDbName and an SQLITE_ERROR return from the underlying
* xFileControl method.
*
* See also: [file control opcodes]
```

<a id="sym-634533"></a>

## sqlite3_test_control

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8036 · prototype

```
SQLITE_API int sqlite3_test_control(int op,...)
```

Комментарий исходника

```
* CAPI3REF: Testing Interface
*
* ^The sqlite3_test_control() interface is used to read out internal
* state of SQLite and to inject faults into SQLite for testing
* purposes.  ^The first parameter is an operation code that determines
* the number, meaning, and operation of all subsequent parameters.
*
* This interface is not for use by applications.  It exists solely
* for verifying the correct operation of the SQLite library.  Depending
* on how the SQLite library is compiled, this interface might not exist.
*
* The details of the operation codes, their meanings, the parameters
* they take, and what they do are all subject to change without notice.
* Unlike most of the SQLite API, this function is not guaranteed to
* operate consistently from one release to the next.
```

<a id="sym-634534"></a>

## sqlite3_keyword_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8130 · prototype

```
SQLITE_API int sqlite3_keyword_count(void)
```

Комментарий исходника

```
* CAPI3REF: SQL Keyword Checking
*
* These routines provide access to the set of SQL language keywords
* recognized by SQLite.  Applications can uses these routines to determine
* whether or not a specific identifier needs to be escaped (for example,
* by enclosing in double-quotes) so as not to confuse the parser.
*
* The sqlite3_keyword_count() interface returns the number of distinct
* keywords understood by SQLite.
*
* The sqlite3_keyword_name(N,Z,L) interface finds the N-th keyword and
* makes *Z point to that keyword expressed as UTF8 and writes the number
* of bytes in the keyword into *L.  The string that *Z points to is not
* zero-terminated.  The sqlite3_keyword_name(N,Z,L) routine returns
* SQLITE_OK if N is within bounds and SQLITE_ERROR if not. If either Z
* or L are NULL or invalid pointers then calls to
* sqlite3_keyword_name(N,Z,L) result in undefined behavior.
*
* The sqlite3_keyword_check(Z,L) interface checks to see whether or not
* the L-byte UTF8 identifier that Z points to is a keyword, returning non-zero
* if it is and zero if not.
*
* The parser used by SQLite is forgiving.  It is often possible to use
* a keyword as an identifier as long as such use does not result in a
* parsing ambiguity.  For example, the statement
* "CREATE TABLE BEGIN(REPLACE,PRAGMA,END);" is accepted by SQLite, and
* creates a new table named "BEGIN" with three columns named
* "REPLACE", "PRAGMA", and "END".  Nevertheless, best practice is to avoid
* using keywords as identifiers.  Common techniques used to avoid keyword
* name collisions include:
* <ul>
* <li> Put all identifier names inside double-quotes.  This is the official
*      SQL way to escape identifier names.
* <li> Put identifier names inside &#91;...&#93;.  This is not standard SQL,
*      but it is what SQL Server does and so lots of programmers use this
*      technique.
* <li> Begin every identifier with the letter "Z" as no SQL keywords start
*      with "Z".
* <li> Include a digit somewhere in every identifier name.
* </ul>
*
* Note that the number of keywords understood by SQLite can depend on
* compile-time options.  For example, "VACUUM" is not a keyword if
* SQLite is compiled with the [-DSQLITE_OMIT_VACUUM] option.  Also,
* new keywords may be added to future releases of SQLite.
```

<a id="sym-634535"></a>

## sqlite3_keyword_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8131 · prototype

```
SQLITE_API int sqlite3_keyword_name(int,const char **,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634536"></a>

## sqlite3_keyword_check

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8132 · prototype

```
SQLITE_API int sqlite3_keyword_check(const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634537"></a>

## sqlite3_str_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8177 · prototype

```
SQLITE_API sqlite3_str * sqlite3_str_new(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Create A New Dynamic String Object
* CONSTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_new(D)] interface allocates and initializes
* a new [sqlite3_str] object.  To avoid memory leaks, the object returned by
* [sqlite3_str_new()] must be freed by a subsequent call to
* [sqlite3_str_finish(X)].
*
* ^The [sqlite3_str_new(D)] interface always returns a pointer to a
* valid [sqlite3_str] object, though in the event of an out-of-memory
* error the returned object might be a special singleton that will
* silently reject new text, always return SQLITE_NOMEM from
* [sqlite3_str_errcode()], always return 0 for
* [sqlite3_str_length()], and always return NULL from
* [sqlite3_str_finish(X)].  It is always safe to use the value
* returned by [sqlite3_str_new(D)] as the sqlite3_str parameter
* to any of the other [sqlite3_str] methods.
*
* The D parameter to [sqlite3_str_new(D)] may be NULL.  If the
* D parameter in [sqlite3_str_new(D)] is not NULL, then the maximum
* length of the string contained in the [sqlite3_str] object will be
* the value set for [sqlite3_limit](D,[SQLITE_LIMIT_LENGTH]) instead
* of [SQLITE_MAX_LENGTH].
```

<a id="sym-634538"></a>

## sqlite3_str_finish

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8192 · prototype

```
SQLITE_API char * sqlite3_str_finish(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Dynamic String
* DESTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_finish(X)] interface destroys the sqlite3_str object X
* and returns a pointer to a memory buffer obtained from [sqlite3_malloc64()]
* that contains the constructed string.  The calling application should
* pass the returned value to [sqlite3_free()] to avoid a memory leak.
* ^The [sqlite3_str_finish(X)] interface may return a NULL pointer if any
* errors were encountered during construction of the string.  ^The
* [sqlite3_str_finish(X)] interface will also return a NULL pointer if the
* string in [sqlite3_str] object X is zero bytes long.
```

<a id="sym-634539"></a>

## sqlite3_str_appendf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8226 · prototype

```
SQLITE_API void sqlite3_str_appendf(sqlite3_str *,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Add Content To A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces add content to an sqlite3_str object previously obtained
* from [sqlite3_str_new()].
*
* ^The [sqlite3_str_appendf(X,F,...)] and
* [sqlite3_str_vappendf(X,F,V)] interfaces uses the [built-in printf]
* functionality of SQLite to append formatted text onto the end of
* [sqlite3_str] object X.
*
* ^The [sqlite3_str_append(X,S,N)] method appends exactly N bytes from string S
* onto the end of the [sqlite3_str] object X.  N must be non-negative.
* S must contain at least N non-zero bytes of content.  To append a
* zero-terminated string in its entirety, use the [sqlite3_str_appendall()]
* method instead.
*
* ^The [sqlite3_str_appendall(X,S)] method appends the complete content of
* zero-terminated string S onto the end of [sqlite3_str] object X.
*
* ^The [sqlite3_str_appendchar(X,N,C)] method appends N copies of the
* single-byte character C onto the end of [sqlite3_str] object X.
* ^This method can be used, for example, to add whitespace indentation.
*
* ^The [sqlite3_str_reset(X)] method resets the string under construction
* inside [sqlite3_str] object X back to zero bytes in length.
*
* These methods do not return a result code.  ^If an error occurs, that fact
* is recorded in the [sqlite3_str] object and can be recovered by a
* subsequent call to [sqlite3_str_errcode(X)].
```

<a id="sym-634540"></a>

## sqlite3_str_vappendf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8227 · prototype

```
SQLITE_API void sqlite3_str_vappendf(sqlite3_str *,const char * zFormat,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-634541"></a>

## sqlite3_str_append

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8228 · prototype

```
SQLITE_API void sqlite3_str_append(sqlite3_str *,const char * zIn,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-634542"></a>

## sqlite3_str_appendall

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8229 · prototype

```
SQLITE_API void sqlite3_str_appendall(sqlite3_str *,const char * zIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-634543"></a>

## sqlite3_str_appendchar

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8230 · prototype

```
SQLITE_API void sqlite3_str_appendchar(sqlite3_str *,int N,char C)
```

Реализация для этой записи пока не установлена.

<a id="sym-634544"></a>

## sqlite3_str_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8231 · prototype

```
SQLITE_API void sqlite3_str_reset(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634545"></a>

## sqlite3_str_errcode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8262 · prototype

```
SQLITE_API int sqlite3_str_errcode(sqlite3_str *)
```

Комментарий исходника

```
* CAPI3REF: Status Of A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces return the current status of an [sqlite3_str] object.
*
* ^If any prior errors have occurred while constructing the dynamic string
* in sqlite3_str X, then the [sqlite3_str_errcode(X)] method will return
* an appropriate error code.  ^The [sqlite3_str_errcode(X)] method returns
* [SQLITE_NOMEM] following any out-of-memory error, or
* [SQLITE_TOOBIG] if the size of the dynamic string exceeds
* [SQLITE_MAX_LENGTH], or [SQLITE_OK] if there have been no errors.
*
* ^The [sqlite3_str_length(X)] method returns the current length, in bytes,
* of the dynamic string under construction in [sqlite3_str] object X.
* ^The length returned by [sqlite3_str_length(X)] does not include the
* zero-termination byte.
*
* ^The [sqlite3_str_value(X)] method returns a pointer to the current
* content of the dynamic string under construction in X.  The value
* returned by [sqlite3_str_value(X)] is managed by the sqlite3_str object X
* and might be freed or altered by any subsequent method on the same
* [sqlite3_str] object.  Applications must not used the pointer returned
* [sqlite3_str_value(X)] after any subsequent method call on the same
* object.  ^Applications may change the content of the string returned
* by [sqlite3_str_value(X)] as long as they do not write into any bytes
* outside the range of 0 to [sqlite3_str_length(X)] and do not read or
* write any byte after any subsequent sqlite3_str method call.
```

<a id="sym-634546"></a>

## sqlite3_str_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8263 · prototype

```
SQLITE_API int sqlite3_str_length(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634547"></a>

## sqlite3_str_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8264 · prototype

```
SQLITE_API char * sqlite3_str_value(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634548"></a>

## sqlite3_status

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8292 · prototype

```
SQLITE_API int sqlite3_status(int op,int * pCurrent,int * pHighwater,int resetFlag)
```

Комментарий исходника

```
* CAPI3REF: SQLite Runtime Status
*
* ^These interfaces are used to retrieve runtime status information
* about the performance of SQLite, and optionally to reset various
* highwater marks.  ^The first argument is an integer code for
* the specific parameter to measure.  ^(Recognized integer codes
* are of the form [status parameters | SQLITE_STATUS_...].)^
* ^The current value of the parameter is returned into *pCurrent.
* ^The highest recorded value is returned in *pHighwater.  ^If the
* resetFlag is true, then the highest record value is reset after
* *pHighwater is written.  ^(Some parameters do not record the highest
* value.  For those parameters
* nothing is written into *pHighwater and the resetFlag is ignored.)^
* ^(Other parameters record only the highwater mark and not the current
* value.  For these latter parameters nothing is written into *pCurrent.)^
*
* ^The sqlite3_status() and sqlite3_status64() routines return
* SQLITE_OK on success and a non-zero [error code] on failure.
*
* If either the current value or the highwater mark is too large to
* be represented by a 32-bit integer, then the values returned by
* sqlite3_status() are undefined.
*
* See also: [sqlite3_db_status()]
```

<a id="sym-634549"></a>

## sqlite3_status64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8293 · prototype

```
SQLITE_API int sqlite3_status64(int op,sqlite3_int64 * pCurrent,sqlite3_int64 * pHighwater,int resetFlag)
```

Реализация для этой записи пока не установлена.

<a id="sym-634550"></a>

## sqlite3_db_status

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8402 · prototype

```
SQLITE_API int sqlite3_db_status(sqlite3 *,int op,int * pCur,int * pHiwtr,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Database Connection Status
* METHOD: sqlite3
*
* ^This interface is used to retrieve runtime status information
* about a single [database connection].  ^The first argument is the
* database connection object to be interrogated.  ^The second argument
* is an integer constant, taken from the set of
* [SQLITE_DBSTATUS options], that
* determines the parameter to interrogate.  The set of
* [SQLITE_DBSTATUS options] is likely
* to grow in future releases of SQLite.
*
* ^The current value of the requested parameter is written into *pCur
* and the highest instantaneous value is written into *pHiwtr.  ^If
* the resetFlg is true, then the highest instantaneous value is
* reset back down to the current value.
*
* ^The sqlite3_db_status() routine returns SQLITE_OK on success and a
* non-zero [error code] on failure.
*
* See also: [sqlite3_status()] and [sqlite3_stmt_status()].
```

<a id="sym-634551"></a>

## sqlite3_stmt_status

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 8555 · prototype

```
SQLITE_API int sqlite3_stmt_status(sqlite3_stmt *,int op,int resetFlg)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Status
* METHOD: sqlite3_stmt
*
* ^(Each prepared statement maintains various
* [SQLITE_STMTSTATUS counters] that measure the number
* of times it has performed specific operations.)^  These counters can
* be used to monitor the performance characteristics of the prepared
* statements.  For example, if the number of table steps greatly exceeds
* the number of table searches or result rows, that would tend to indicate
* that the prepared statement is using a full table scan rather than
* an index.
*
* ^(This interface is used to retrieve and reset counter values from
* a [prepared statement].  The first argument is the prepared statement
* object to be interrogated.  The second argument
* is an integer code for a specific [SQLITE_STMTSTATUS counter]
* to be interrogated.)^
* ^The current value of the requested counter is returned.
* ^If the resetFlg is true, then the counter is reset to zero after this
* interface call returns.
*
* See also: [sqlite3_status()] and [sqlite3_db_status()].
```

<a id="sym-634552"></a>

## sqlite3_backup_init

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9057 · prototype

```
SQLITE_API sqlite3_backup * sqlite3_backup_init(sqlite3 * pDest,const char * zDestName,sqlite3 * pSource,const char * zSourceName)
```

Комментарий исходника

```
**
** See Also: [Using the SQLite Online Backup API]
**
** ^SQLite holds a write transaction open on the destination database file
** for the duration of the backup operation.
** ^The source database is read-locked only while it is being read;
** it is not locked continuously for the entire backup operation.
** ^Thus, the backup may be performed on a live source database without
** preventing other database connections from
** reading or writing to the source database while the backup is underway.
**
** ^(To perform a backup operation:
**   <ol>
**     <li><b>sqlite3_backup_init()</b> is called once to initialize the
**         backup,
**     <li><b>sqlite3_backup_step()</b> is called one or more times to transfer
**         the data between the two databases, and finally
**     <li><b>sqlite3_backup_finish()</b> is called to release all resources
**         associated with the backup operation.
**   </ol>)^
** There should be exactly one call to sqlite3_backup_finish() for each
** successful call to sqlite3_backup_init().
**
** [[sqlite3_backup_init()]] <b>sqlite3_backup_init()</b>
**
** ^The D and N arguments to sqlite3_backup_init(D,N,S,M) are the
** [database connection] associated with the destination database
** and the database name, respectively.
** ^The database name is "main" for the main database, "temp" for the
** temporary database, or the name specified after the AS keyword in
** an [ATTACH] statement for an attached database.
** ^The S and M arguments passed to
** sqlite3_backup_init(D,N,S,M) identify the [database connection]
** and database name of the source database, respectively.
** ^The source and destination [database connections] (parameters S and D)
** must be different or else sqlite3_backup_init(D,N,S,M) will fail with
** an error.
**
** ^A call to sqlite3_backup_init() will fail, returning NULL, if
** there is already a read or read-write transaction open on the
** destination database.
**
** ^If an error occurs within sqlite3_backup_init(D,N,S,M), then NULL is
** returned and an error code and error message are stored in the
** destination [database connection] D.
** ^The error code and message for the failed call to sqlite3_backup_init()
** can be retrieved using the [sqlite3_errcode()], [sqlite3_errmsg()], and/or
** [sqlite3_errmsg16()] functions.
** ^A successful call to sqlite3_backup_init() returns a pointer to an
** [sqlite3_backup] object.
** ^The [sqlite3_backup] object may be used with the sqlite3_backup_step() and
** sqlite3_backup_finish() functions to perform the specified backup
** operation.
**
** [[sqlite3_backup_step()]] <b>sqlite3_backup_step()</b>
**
** ^Function sqlite3_backup_step(B,N) will copy up to N pages between
** the source and destination databases specified by [sqlite3_backup] object B.
** ^If N is negative, all remaining source pages are copied.
** ^If sqlite3_backup_step(B,N) successfully copies N pages and there
** are still more pages to be copied, then the function returns [SQLITE_OK].
** ^If sqlite3_backup_step(B,N) successfully finishes copying all pages
** from source to destination, then it returns [SQLITE_DONE].
** ^If an error occurs while running sqlite3_backup_step(B,N),
** then an [error code] is returned. ^As well as [SQLITE_OK] and
** [SQLITE_DONE], a call to sqlite3_backup_step() may return [SQLITE_READONLY],
** [SQLITE_NOMEM], [SQLITE_BUSY], [SQLITE_LOCKED], or an
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX] extended error code.
**
** ^(The sqlite3_backup_step() might return [SQLITE_READONLY] if
** <ol>
** <li> the destination database was opened read-only, or
** <li> the destination database is using write-ahead-log journaling
** and the destination and source page sizes differ, or
** <li> the destination database is an in-memory database and the
** destination and source page sizes differ.
** </ol>)^
**
** ^If sqlite3_backup_step() cannot obtain a required file-system lock, then
** the [sqlite3_busy_handler | busy-handler function]
** is invoked (if one is specified). ^If the
** busy-handler returns non-zero before the lock is available, then
** [SQLITE_BUSY] is returned to the caller. ^In this case the call to
** sqlite3_backup_step() can be retried later. ^If the source
** [database connection]
** is being used to write to the source database when sqlite3_backup_step()
** is called, then [SQLITE_LOCKED] is returned immediately. ^Again, in this
** case the call to sqlite3_backup_step() can be retried later on. ^(If
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX], [SQLITE_NOMEM], or
** [SQLITE_READONLY] is returned, then
** there is no point in retrying the call to sqlite3_backup_step(). These
** errors are considered fatal.)^  The application must accept
** that the backup operation has failed and pass the backup operation handle
** to the sqlite3_backup_finish() to release associated resources.
**
** ^The first call to sqlite3_backup_step() obtains an exclusive lock
** on the destination file. ^The exclusive lock is not released until either
** sqlite3_backup_finish() is called or the backup operation is complete
** and sqlite3_backup_step() returns [SQLITE_DONE].  ^Every call to
** sqlite3_backup_step() obtains a [shared lock] on the source database that
** lasts for the duration of the sqlite3_backup_step() call.
** ^Because the source database is not locked between calls to
** sqlite3_backup_step(), the source database may be modified mid-way
** through the backup process.  ^If the source database is modified by an
** external process or via a database connection other than the one being
** used by the backup operation, then the backup will be automatically
** restarted by the next call to sqlite3_backup_step(). ^If the source
** database is modified by the using the same database connection as is used
** by the backup operation, then the backup database is automatically
** updated at the same time.
**
** [[sqlite3_backup_finish()]] <b>sqlite3_backup_finish()</b>
**
** When sqlite3_backup_step() has returned [SQLITE_DONE], or when the
** application wishes to abandon the backup operation, the application
** should destroy the [sqlite3_backup] by passing it to sqlite3_backup_finish().
** ^The sqlite3_backup_finish() interfaces releases all
** resources associated with the [sqlite3_backup] object.
** ^If sqlite3_backup_step() has not yet returned [SQLITE_DONE], then any
** active write-transaction on the destination database is rolled back.
** The [sqlite3_backup] object is invalid
** and may not be used following a call to sqlite3_backup_finish().
**
** ^The value returned by sqlite3_backup_finish is [SQLITE_OK] if no
** sqlite3_backup_step() errors occurred, regardless or whether or not
** sqlite3_backup_step() completed.
** ^If an out-of-memory condition or IO error occurred during any prior
** sqlite3_backup_step() call on the same [sqlite3_backup] object, then
** sqlite3_backup_finish() returns the corresponding [error code].
**
** ^A return of [SQLITE_BUSY] or [SQLITE_LOCKED] from sqlite3_backup_step()
** is not a permanent error and does not affect the return value of
** sqlite3_backup_finish().
**
** [[sqlite3_backup_remaining()]] [[sqlite3_backup_pagecount()]]
** <b>sqlite3_backup_remaining() and sqlite3_backup_pagecount()</b>
**
** ^The sqlite3_backup_remaining() routine returns the number of pages still
** to be backed up at the conclusion of the most recent sqlite3_backup_step().
** ^The sqlite3_backup_pagecount() routine returns the total number of pages
** in the source database at the conclusion of the most recent
** sqlite3_backup_step().
** ^(The values returned by these functions are only updated by
** sqlite3_backup_step(). If the source database is modified in a way that
** changes the size of the source database or the number of pages remaining,
** those changes are not reflected in the output of sqlite3_backup_pagecount()
** and sqlite3_backup_remaining() until after the next
** sqlite3_backup_step().)^
**
** <b>Concurrent Usage of Database Handles</b>
**
** ^The source [database connection] may be used by the application for other
** purposes while a backup operation is underway or being initialized.
** ^If SQLite is compiled and configured to support threadsafe database
** connections, then the source database connection may be used concurrently
** from within other threads.
**
** However, the application must guarantee that the destination
** [database connection] is not passed to any other API (by any thread) after
** sqlite3_backup_init() is called and before the corresponding call to
** sqlite3_backup_finish().  SQLite does not currently check to see
** if the application incorrectly accesses the destination [database connection]
** and so no error code is reported, but the operations may malfunction
** nevertheless.  Use of the destination database connection while a
** backup is in progress might also cause a mutex deadlock.
**
** If running in [shared cache mode], the application must
** guarantee that the shared cache used by the destination database
** is not accessed while the backup is running. In practice this means
** that the application must guarantee that the disk file being
** backed up to is not accessed by any connection within the process,
** not just the specific connection that was passed to sqlite3_backup_init().
**
** The [sqlite3_backup] object itself is partially threadsafe. Multiple
** threads may safely make multiple concurrent calls to sqlite3_backup_step().
** However, the sqlite3_backup_remaining() and sqlite3_backup_pagecount()
** APIs are not strictly speaking threadsafe. If they are invoked at the
** same time as another thread is invoking sqlite3_backup_step() it is
** possible that they return invalid values.
*/
```

<a id="sym-634553"></a>

## sqlite3_backup_step

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9063 · prototype

```
SQLITE_API int sqlite3_backup_step(sqlite3_backup * p,int nPage)
```

Реализация для этой записи пока не установлена.

<a id="sym-634554"></a>

## sqlite3_backup_finish

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9064 · prototype

```
SQLITE_API int sqlite3_backup_finish(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-634555"></a>

## sqlite3_backup_remaining

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9065 · prototype

```
SQLITE_API int sqlite3_backup_remaining(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-634556"></a>

## sqlite3_backup_pagecount

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9066 · prototype

```
SQLITE_API int sqlite3_backup_pagecount(sqlite3_backup * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-634557"></a>

## sqlite3_unlock_notify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9183 · prototype

```
SQLITE_API int sqlite3_unlock_notify(sqlite3 * pBlocked,void (* xNotify)(void ** apArg,int nArg),void * pNotifyArg)
```

Комментарий исходника

```
* CAPI3REF: Unlock Notification
* METHOD: sqlite3
*
* ^When running in shared-cache mode, a database operation may fail with
* an [SQLITE_LOCKED] error if the required locks on the shared-cache or
* individual tables within the shared-cache cannot be obtained. See
* [SQLite Shared-Cache Mode] for a description of shared-cache locking.
* ^This API may be used to register a callback that SQLite will invoke
* when the connection currently holding the required lock relinquishes it.
* ^This API is only available if the library was compiled with the
* [SQLITE_ENABLE_UNLOCK_NOTIFY] C-preprocessor symbol defined.
*
* See Also: [Using the SQLite Unlock Notification Feature].
*
* ^Shared-cache locks are released when a database connection concludes
* its current transaction, either by committing it or rolling it back.
*
* ^When a connection (known as the blocked connection) fails to obtain a
* shared-cache lock and SQLITE_LOCKED is returned to the caller, the
* identity of the database connection (the blocking connection) that
* has locked the required resource is stored internally. ^After an
* application receives an SQLITE_LOCKED error, it may call the
* sqlite3_unlock_notify() method with the blocked connection handle as
* the first argument to register for a callback that will be invoked
* when the blocking connections current transaction is concluded. ^The
* callback is invoked from within the [sqlite3_step] or [sqlite3_close]
* call that concludes the blocking connection's transaction.
*
* ^(If sqlite3_unlock_notify() is called in a multi-threaded application,
* there is a chance that the blocking connection will have already
* concluded its transaction by the time sqlite3_unlock_notify() is invoked.
* If this happens, then the specified callback is invoked immediately,
* from within the call to sqlite3_unlock_notify().)^
*
* ^If the blocked connection is attempting to obtain a write-lock on a
* shared-cache table, and more than one other connection currently holds
* a read-lock on the same table, then SQLite arbitrarily selects one of
* the other connections to use as the blocking connection.
*
* ^(There may be at most one unlock-notify callback registered by a
* blocked connection. If sqlite3_unlock_notify() is called when the
* blocked connection already has a registered unlock-notify callback,
* then the new callback replaces the old.)^ ^If sqlite3_unlock_notify() is
* called with a NULL pointer as its second argument, then any existing
* unlock-notify callback is canceled. ^The blocked connections
* unlock-notify callback may also be canceled by closing the blocked
* connection using [sqlite3_close()].
*
* The unlock-notify callback is not reentrant. If an application invokes
* any sqlite3_xxx API functions from within an unlock-notify callback, a
* crash or deadlock may be the result.
*
* ^Unless deadlock is detected (see below), sqlite3_unlock_notify() always
* returns SQLITE_OK.
*
* <b>Callback Invocation Details</b>
*
* When an unlock-notify callback is registered, the application provides a
* single void* pointer that is passed to the callback when it is invoked.
* However, the signature of the callback function allows SQLite to pass
* it an array of void* context pointers. The first argument passed to
* an unlock-notify callback is a pointer to an array of void* pointers,
* and the second is the number of entries in the array.
*
* When a blocking connection's transaction is concluded, there may be
* more than one blocked connection that has registered for an unlock-notify
* callback. ^If two or more such blocked connections have specified the
* same callback function, then instead of invoking the callback function
* multiple times, it is invoked once with the set of void* context pointers
* specified by the blocked connections bundled together into an array.
* This gives the application an opportunity to prioritize any actions
* related to the set of unblocked database connections.
*
* <b>Deadlock Detection</b>
*
* Assuming that after registering for an unlock-notify callback a
* database waits for the callback to be issued before taking any further
* action (a reasonable assumption), then using this API may cause the
* application to deadlock. For example, if connection X is waiting for
* connection Y's transaction to be concluded, and similarly connection
* Y is waiting on connection X's transaction, then neither connection
* will proceed and the system may remain deadlocked indefinitely.
*
* To avoid this scenario, the sqlite3_unlock_notify() performs deadlock
* detection. ^If a given call to sqlite3_unlock_notify() would put the
* system in a deadlocked state, then SQLITE_LOCKED is returned and no
* unlock-notify callback is registered. The system is said to be in
* a deadlocked state if connection A has registered for an unlock-notify
* callback on the conclusion of connection B's transaction, and connection
* B has itself registered for an unlock-notify callback when connection
* A's transaction is concluded. ^Indirect deadlock is also detected, so
* the system is also considered to be deadlocked if connection B has
* registered for an unlock-notify callback on the conclusion of connection
* C's transaction, where connection C is waiting on connection A. ^Any
* number of levels of indirection are allowed.
*
* <b>The "DROP TABLE" Exception</b>
*
* When a call to [sqlite3_step()] returns SQLITE_LOCKED, it is almost
* always appropriate to call sqlite3_unlock_notify(). There is however,
* one exception. When executing a "DROP TABLE" or "DROP INDEX" statement,
* SQLite checks if there are any currently executing SELECT statements
* that belong to the same connection. If there are, SQLITE_LOCKED is
* returned. In this case there is no "blocking connection", so invoking
* sqlite3_unlock_notify() results in the unlock-notify callback being
* invoked immediately. If the application then re-attempts the "DROP TABLE"
* or "DROP INDEX" query, an infinite loop might be the result.
*
* One way around this problem is to check the extended error code returned
* by an sqlite3_step() call. ^(If there is a blocking connection, then the
* extended error code is set to SQLITE_LOCKED_SHAREDCACHE. Otherwise, in
* the special "DROP TABLE/INDEX" case, the extended error code is just
* SQLITE_LOCKED.)^
```

<a id="sym-634558"></a>

## sqlite3_stricmp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9198 · prototype

```
SQLITE_API int sqlite3_stricmp(const char *,const char *)
```

Комментарий исходника

```
* CAPI3REF: String Comparison
*
* ^The [sqlite3_stricmp()] and [sqlite3_strnicmp()] APIs allow applications
* and extensions to compare the contents of two buffers containing UTF-8
* strings in a case-independent fashion, using the same definition of "case
* independence" that SQLite uses internally when comparing identifiers.
```

<a id="sym-634559"></a>

## sqlite3_strnicmp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9199 · prototype

```
SQLITE_API int sqlite3_strnicmp(const char *,const char *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-634560"></a>

## sqlite3_strglob

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9216 · prototype

```
SQLITE_API int sqlite3_strglob(const char * zGlob,const char * zStr)
```

Комментарий исходника

```
* CAPI3REF: String Globbing

* ^The [sqlite3_strglob(P,X)] interface returns zero if and only if
* string X matches the [GLOB] pattern P.
* ^The definition of [GLOB] pattern matching used in
* [sqlite3_strglob(P,X)] is the same as for the "X GLOB P" operator in the
* SQL dialect understood by SQLite.  ^The [sqlite3_strglob(P,X)] function
* is case sensitive.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strlike()].
```

<a id="sym-634561"></a>

## sqlite3_strlike

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9239 · prototype

```
SQLITE_API int sqlite3_strlike(const char * zGlob,const char * zStr,unsigned int cEsc)
```

Комментарий исходника

```
* CAPI3REF: String LIKE Matching

* ^The [sqlite3_strlike(P,X,E)] interface returns zero if and only if
* string X matches the [LIKE] pattern P with escape character E.
* ^The definition of [LIKE] pattern matching used in
* [sqlite3_strlike(P,X,E)] is the same as for the "X LIKE P ESCAPE E"
* operator in the SQL dialect understood by SQLite.  ^For "X LIKE P" without
* the ESCAPE clause, set the E parameter of [sqlite3_strlike(P,X,E)] to 0.
* ^As with the LIKE operator, the [sqlite3_strlike(P,X,E)] function is case
* insensitive - equivalent upper and lower case ASCII characters match
* one another.
*
* ^The [sqlite3_strlike(P,X,E)] function matches Unicode characters, though
* only ASCII characters are case folded.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strglob()].
```

<a id="sym-634562"></a>

## sqlite3_log

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9262 · prototype

```
SQLITE_API void sqlite3_log(int iErrCode,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Error Logging Interface
*
* ^The [sqlite3_log()] interface writes a message into the [error log]
* established by the [SQLITE_CONFIG_LOG] option to [sqlite3_config()].
* ^If logging is enabled, the zFormat string and subsequent arguments are
* used with [sqlite3_snprintf()] to generate the final output string.
*
* The sqlite3_log() interface is intended for use by extensions such as
* virtual tables, collating functions, and SQL functions.  While there is
* nothing to prevent an application from calling sqlite3_log(), doing so
* is considered bad form.
*
* The zFormat string must not be NULL.
*
* To avoid deadlocks and other threading problems, the sqlite3_log() routine
* will not use dynamically allocated memory.  The log message is stored in
* a fixed-length buffer on the stack.  If the log message is longer than
* a few hundred characters, it will be truncated to the length of the
* buffer.
```

<a id="sym-634563"></a>

## sqlite3_wal_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9299 · prototype

```
SQLITE_API void * sqlite3_wal_hook(sqlite3 *,int (*)(void *,sqlite3 *,const char *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Write-Ahead Log Commit Hook
* METHOD: sqlite3
*
* ^The [sqlite3_wal_hook()] function is used to register a callback that
* is invoked each time data is committed to a database in wal mode.
*
* ^(The callback is invoked by SQLite after the commit has taken place and
* the associated write-lock on the database released)^, so the implementation
* may read, write or [checkpoint] the database as required.
*
* ^The first parameter passed to the callback function when it is invoked
* is a copy of the third parameter passed to sqlite3_wal_hook() when
* registering the callback. ^The second is a copy of the database handle.
* ^The third parameter is the name of the database that was written to -
* either "main" or the name of an [ATTACH]-ed database. ^The fourth parameter
* is the number of pages currently in the write-ahead log file,
* including those that were just committed.
*
* The callback function should normally return [SQLITE_OK].  ^If an error
* code is returned, that error will propagate back up through the
* SQLite code base to cause the statement that provoked the callback
* to report an error, though the commit will have still occurred. If the
* callback returns [SQLITE_ROW] or [SQLITE_DONE], or if it returns a value
* that does not correspond to any valid SQLite error code, the results
* are undefined.
*
* A single database handle may have at most a single write-ahead log callback
* registered at one time. ^Calling [sqlite3_wal_hook()] replaces any
* previously registered write-ahead log callback. ^The return value is
* a copy of the third parameter from the previous call, if any, or 0.
* ^Note that the [sqlite3_wal_autocheckpoint()] interface and the
* [wal_autocheckpoint pragma] both invoke [sqlite3_wal_hook()] and will
* overwrite any prior [sqlite3_wal_hook()] settings.
```

<a id="sym-634564"></a>

## sqlite3_wal_autocheckpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9334 · prototype

```
SQLITE_API int sqlite3_wal_autocheckpoint(sqlite3 * db,int N)
```

Комментарий исходника

```
* CAPI3REF: Configure an auto-checkpoint
* METHOD: sqlite3
*
* ^The [sqlite3_wal_autocheckpoint(D,N)] is a wrapper around
* [sqlite3_wal_hook()] that causes any database on [database connection] D
* to automatically [checkpoint]
* after committing a transaction if there are N or
* more frames in the [write-ahead log] file.  ^Passing zero or
* a negative value as the nFrame parameter disables automatic
* checkpoints entirely.
*
* ^The callback registered by this function replaces any existing callback
* registered using [sqlite3_wal_hook()].  ^Likewise, registering a callback
* using [sqlite3_wal_hook()] disables the automatic checkpoint mechanism
* configured by this function.
*
* ^The [wal_autocheckpoint pragma] can be used to invoke this interface
* from SQL.
*
* ^Checkpoints initiated by this mechanism are
* [sqlite3_wal_checkpoint_v2|PASSIVE].
*
* ^Every new [database connection] defaults to having the auto-checkpoint
* enabled with a threshold of 1000 or [SQLITE_DEFAULT_WAL_AUTOCHECKPOINT]
* pages.  The use of this interface
* is only necessary if the default setting is found to be suboptimal
* for a particular application.
```

<a id="sym-634565"></a>

## sqlite3_wal_checkpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9356 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint(D,X) is equivalent to
* [sqlite3_wal_checkpoint_v2](D,X,[SQLITE_CHECKPOINT_PASSIVE],0,0).)^
*
* In brief, sqlite3_wal_checkpoint(D,X) causes the content in the
* [write-ahead log] for database X on [database connection] D to be
* transferred into the database file and for the write-ahead log to
* be reset.  See the [checkpointing] documentation for addition
* information.
*
* This interface used to be the only way to cause a checkpoint to
* occur.  But then the newer and more powerful [sqlite3_wal_checkpoint_v2()]
* interface was added.  This interface is retained for backwards
* compatibility and as a convenience for applications that need to manually
* start a callback but which do not need the full power (and corresponding
* complication) of [sqlite3_wal_checkpoint_v2()].
```

<a id="sym-634566"></a>

## sqlite3_wal_checkpoint_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9450 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint_v2(sqlite3 * db,const char * zDb,int eMode,int * pnLog,int * pnCkpt)
```

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint_v2(D,X,M,L,C) interface runs a checkpoint
* operation on database X of [database connection] D in mode M.  Status
* information is written back into integers pointed to by L and C.)^
* ^(The M parameter must be a valid [checkpoint mode]:)^
*
* <dl>
* <dt>SQLITE_CHECKPOINT_PASSIVE<dd>
*   ^Checkpoint as many frames as possible without waiting for any database
*   readers or writers to finish, then sync the database file if all frames
*   in the log were checkpointed. ^The [busy-handler callback]
*   is never invoked in the SQLITE_CHECKPOINT_PASSIVE mode.
*   ^On the other hand, passive mode might leave the checkpoint unfinished
*   if there are concurrent readers or writers.
*
* <dt>SQLITE_CHECKPOINT_FULL<dd>
*   ^This mode blocks (it invokes the
*   [sqlite3_busy_handler|busy-handler callback]) until there is no
*   database writer and all readers are reading from the most recent database
*   snapshot. ^It then checkpoints all frames in the log file and syncs the
*   database file. ^This mode blocks new database writers while it is pending,
*   but new database readers are allowed to continue unimpeded.
*
* <dt>SQLITE_CHECKPOINT_RESTART<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_FULL with the addition
*   that after checkpointing the log file it blocks (calls the
*   [busy-handler callback])
*   until all readers are reading from the database file only. ^This ensures
*   that the next writer will restart the log file from the beginning.
*   ^Like SQLITE_CHECKPOINT_FULL, this mode blocks new
*   database writer attempts while it is pending, but does not impede readers.
*
* <dt>SQLITE_CHECKPOINT_TRUNCATE<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_RESTART with the
*   addition that it also truncates the log file to zero bytes just prior
*   to a successful return.
* </dl>
*
* ^If pnLog is not NULL, then *pnLog is set to the total number of frames in
* the log file or to -1 if the checkpoint could not run because
* of an error or because the database is not in [WAL mode]. ^If pnCkpt is not
* NULL,then *pnCkpt is set to the total number of checkpointed frames in the
* log file (including any that were already checkpointed before the function
* was called) or to -1 if the checkpoint could not run due to an error or
* because the database is not in WAL mode. ^Note that upon successful
* completion of an SQLITE_CHECKPOINT_TRUNCATE, the log file will have been
* truncated to zero bytes and so both *pnLog and *pnCkpt will be set to zero.
*
* ^All calls obtain an exclusive "checkpoint" lock on the database file. ^If
* any other process is running a checkpoint operation at the same time, the
* lock cannot be obtained and SQLITE_BUSY is returned. ^Even if there is a
* busy-handler configured, it will not be invoked in this case.
*
* ^The SQLITE_CHECKPOINT_FULL, RESTART and TRUNCATE modes also obtain the
* exclusive "writer" lock on the database file. ^If the writer lock cannot be
* obtained immediately, and a busy-handler is configured, it is invoked and
* the writer lock retried until either the busy-handler returns 0 or the lock
* is successfully obtained. ^The busy-handler is also invoked while waiting for
* database readers as described above. ^If the busy-handler returns 0 before
* the writer lock is obtained or while waiting for database readers, the
* checkpoint operation proceeds from that point in the same way as
* SQLITE_CHECKPOINT_PASSIVE - checkpointing as many frames as possible
* without blocking any further. ^SQLITE_BUSY is returned in this case.
*
* ^If parameter zDb is NULL or points to a zero length string, then the
* specified operation is attempted on all WAL databases [attached] to
* [database connection] db.  In this case the
* values written to output parameters *pnLog and *pnCkpt are undefined. ^If
* an SQLITE_BUSY error is encountered when processing one or more of the
* attached WAL databases, the operation is still attempted on any remaining
* attached databases and SQLITE_BUSY is returned at the end. ^If any other
* error occurs while processing an attached database, processing is abandoned
* and the error code is returned to the caller immediately. ^If no error
* (SQLITE_BUSY or otherwise) is encountered while processing the attached
* databases, SQLITE_OK is returned.
*
* ^If database zDb is the name of an attached database that is not in WAL
* mode, SQLITE_OK is returned and both *pnLog and *pnCkpt set to -1. ^If
* zDb is not NULL (or a zero length string) and is not the name of any
* attached database, SQLITE_ERROR is returned to the caller.
*
* ^Unless it returns SQLITE_MISUSE,
* the sqlite3_wal_checkpoint_v2() interface
* sets the error information that is queried by
* [sqlite3_errcode()] and [sqlite3_errmsg()].
*
* ^The [PRAGMA wal_checkpoint] command can be used to invoke this interface
* from SQL.
```

<a id="sym-634567"></a>

## sqlite3_vtab_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9490 · prototype

```
SQLITE_API int sqlite3_vtab_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Virtual Table Interface Configuration
*
* This function may be called by either the [xConnect] or [xCreate] method
* of a [virtual table] implementation to configure
* various facets of the virtual table interface.
*
* If this interface is invoked outside the context of an xConnect or
* xCreate virtual table method then the behavior is undefined.
*
* In the call sqlite3_vtab_config(D,C,...) the D parameter is the
* [database connection] in which the virtual table is being created and
* which is passed in as the first argument to the [xConnect] or [xCreate]
* method that is invoking sqlite3_vtab_config().  The C parameter is one
* of the [virtual table configuration options].  The presence and meaning
* of parameters after C depend on which [virtual table configuration option]
* is used.
```

<a id="sym-634568"></a>

## sqlite3_vtab_on_conflict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9568 · prototype

```
SQLITE_API int sqlite3_vtab_on_conflict(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Determine The Virtual Table Conflict Policy
*
* This function may only be called from within a call to the [xUpdate] method
* of a [virtual table] implementation for an INSERT or UPDATE operation. ^The
* value returned is one of [SQLITE_ROLLBACK], [SQLITE_IGNORE], [SQLITE_FAIL],
* [SQLITE_ABORT], or [SQLITE_REPLACE], according to the [ON CONFLICT] mode
* of the SQL statement that triggered the call to the [xUpdate] method of the
* [virtual table].
```

<a id="sym-634569"></a>

## sqlite3_vtab_nochange

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9594 · prototype

```
SQLITE_API int sqlite3_vtab_nochange(sqlite3_context *)
```

Комментарий исходника

```
* CAPI3REF: Determine If Virtual Table Column Access Is For UPDATE
*
* If the sqlite3_vtab_nochange(X) routine is called within the [xColumn]
* method of a [virtual table], then it might return true if the
* column is being fetched as part of an UPDATE operation during which the
* column value will not change.  The virtual table implementation can use
* this hint as permission to substitute a return value that is less
* expensive to compute and that the corresponding
* [xUpdate] method understands as a "no-change" value.
*
* If the [xColumn] method calls sqlite3_vtab_nochange() and finds that
* the column is not changed by the UPDATE statement, then the xColumn
* method can optionally return without setting a result, without calling
* any of the [sqlite3_result_int|sqlite3_result_xxxxx() interfaces].
* In that case, [sqlite3_value_nochange(X)] will return true for the
* same column in the [xUpdate] method.
*
* The sqlite3_vtab_nochange() routine is an optimization.  Virtual table
* implementations should continue to give a correct answer even if the
* sqlite3_vtab_nochange() interface were to always return false.  In the
* current implementation, the sqlite3_vtab_nochange() interface does always
* returns false for the enhanced [UPDATE FROM] statement.
```

<a id="sym-634570"></a>

## sqlite3_vtab_collation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9629 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL const char * sqlite3_vtab_collation(sqlite3_index_info *,int)
```

Комментарий исходника

```
* CAPI3REF: Determine The Collation For a Virtual Table Constraint
* METHOD: sqlite3_index_info
*
* This function may only be called from within a call to the [xBestIndex]
* method of a [virtual table].  This function returns a pointer to a string
* that is the name of the appropriate collation sequence to use for text
* comparisons on the constraint identified by its arguments.
*
* The first argument must be the pointer to the [sqlite3_index_info] object
* that is the first parameter to the xBestIndex() method. The second argument
* must be an index into the aConstraint[] array belonging to the
* sqlite3_index_info structure passed to xBestIndex.
*
* Important:
* The first parameter must be the same pointer that is passed into the
* xBestMethod() method.  The first parameter may not be a pointer to a
* different [sqlite3_index_info] object, even an exact copy.
*
* The return value is computed as follows:
*
* <ol>
* <li><p> If the constraint comes from a WHERE clause expression that contains
*         a [COLLATE operator], then the name of the collation specified by
*         that COLLATE operator is returned.
* <li><p> If there is no COLLATE operator, but the column that is the subject
*         of the constraint specifies an alternative collating sequence via
*         a [COLLATE clause] on the column definition within the CREATE TABLE
*         statement that was passed into [sqlite3_declare_vtab()], then the
*         name of that alternative collating sequence is returned.
* <li><p> Otherwise, "BINARY" is returned.
* </ol>
```

<a id="sym-634571"></a>

## sqlite3_vtab_distinct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9702 · prototype

```
SQLITE_API int sqlite3_vtab_distinct(sqlite3_index_info *)
```

Комментарий исходника

```
* CAPI3REF: Determine if a virtual table query is DISTINCT
* METHOD: sqlite3_index_info
*
* This API may only be used from within an [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this
* interface from outside of xBestIndex() is undefined and probably harmful.
*
* ^The sqlite3_vtab_distinct() interface returns an integer between 0 and
* 3.  The integer returned by sqlite3_vtab_distinct()
* gives the virtual table additional information about how the query
* planner wants the output to be ordered. As long as the virtual table
* can meet the ordering requirements of the query planner, it may set
* the "orderByConsumed" flag.
*
* <ol><li value="0"><p>
* ^If the sqlite3_vtab_distinct() interface returns 0, that means
* that the query planner needs the virtual table to return all rows in the
* sort order defined by the "nOrderBy" and "aOrderBy" fields of the
* [sqlite3_index_info] object.  This is the default expectation.  If the
* virtual table outputs all rows in sorted order, then it is always safe for
* the xBestIndex method to set the "orderByConsumed" flag, regardless of
* the return value from sqlite3_vtab_distinct().
* <li value="1"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 1, that means
* that the query planner does not need the rows to be returned in sorted order
* as long as all rows with the same values in all columns identified by the
* "aOrderBy" field are adjacent.)^  This mode is used when the query planner
* is doing a GROUP BY.
* <li value="2"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 2, that means
* that the query planner does not need the rows returned in any particular
* order, as long as rows with the same values in all "aOrderBy" columns
* are adjacent.)^  ^(Furthermore, only a single row for each particular
* combination of values in the columns identified by the "aOrderBy" field
* needs to be returned.)^  ^It is always ok for two or more rows with the same
* values in all "aOrderBy" columns to be returned, as long as all such rows
* are adjacent.  ^The virtual table may, if it chooses, omit extra rows
* that have the same value for all columns identified by "aOrderBy".
* ^However omitting the extra rows is optional.
* This mode is used for a DISTINCT query.
* <li value="3"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 3, that means
* that the query planner needs only distinct rows but it does need the
* rows to be sorted.)^ ^The virtual table implementation is free to omit
* rows that are identical in all aOrderBy columns, if it wants to, but
* it is not required to omit any rows.  This mode is used for queries
* that have both DISTINCT and ORDER BY clauses.
* </ol>
*
* ^For the purposes of comparing virtual table output values to see if the
* values are same value for sorting purposes, two NULL values are considered
* to be the same.  In other words, the comparison operator is "IS"
* (or "IS NOT DISTINCT FROM") and not "==".
*
* If a virtual table implementation is unable to meet the requirements
* specified above, then it must not set the "orderByConsumed" flag in the
* [sqlite3_index_info] object or an incorrect answer may result.
*
* ^A virtual table implementation is always free to return rows in any order
* it wants, as long as the "orderByConsumed" flag is not set.  ^When the
* the "orderByConsumed" flag is unset, the query planner will add extra
* [bytecode] to ensure that the final results returned by the SQL query are
* ordered correctly.  The use of the "orderByConsumed" flag and the
* sqlite3_vtab_distinct() interface is merely an optimization.  ^Careful
* use of the sqlite3_vtab_distinct() interface and the "orderByConsumed"
* flag might help queries against a virtual table to run faster.  Being
* overly aggressive and setting the "orderByConsumed" flag when it is not
* valid to do so, on the other hand, might cause SQLite to return incorrect
* results.
```

<a id="sym-634572"></a>

## sqlite3_vtab_in

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9775 · prototype

```
SQLITE_API int sqlite3_vtab_in(sqlite3_index_info *,int iCons,int bHandle)
```

Комментарий исходника

```
* CAPI3REF: Identify and handle IN constraints in xBestIndex
*
* This interface may only be used from within an
* [xBestIndex|xBestIndex() method] of a [virtual table] implementation.
* The result of invoking this interface from any other context is
* undefined and probably harmful.
*
* ^(A constraint on a virtual table of the form
* "[IN operator|column IN (...)]" is
* communicated to the xBestIndex method as a
* [SQLITE_INDEX_CONSTRAINT_EQ] constraint.)^  If xBestIndex wants to use
* this constraint, it must set the corresponding
* aConstraintUsage[].argvIndex to a postive integer.  ^(Then, under
* the usual mode of handling IN operators, SQLite generates [bytecode]
* that invokes the [xFilter|xFilter() method] once for each value
* on the right-hand side of the IN operator.)^  Thus the virtual table
* only sees a single value from the right-hand side of the IN operator
* at a time.
*
* In some cases, however, it would be advantageous for the virtual
* table to see all values on the right-hand of the IN operator all at
* once.  The sqlite3_vtab_in() interfaces facilitates this in two ways:
*
* <ol>
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,-1) will return true (non-zero)
*   if and only if the [sqlite3_index_info|P->aConstraint][N] constraint
*   is an [IN operator] that can be processed all at once.  ^In other words,
*   sqlite3_vtab_in() with -1 in the third argument is a mechanism
*   by which the virtual table can ask SQLite if all-at-once processing
*   of the IN operator is even possible.
*
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,F) with F==1 or F==0 indicates
*   to SQLite that the virtual table does or does not want to process
*   the IN operator all-at-once, respectively.  ^Thus when the third
*   parameter (F) is non-negative, this interface is the mechanism by
*   which the virtual table tells SQLite how it wants to process the
*   IN operator.
* </ol>
*
* ^The sqlite3_vtab_in(P,N,F) interface can be invoked multiple times
* within the same xBestIndex method call.  ^For any given P,N pair,
* the return value from sqlite3_vtab_in(P,N,F) will always be the same
* within the same xBestIndex call.  ^If the interface returns true
* (non-zero), that means that the constraint is an IN operator
* that can be processed all-at-once.  ^If the constraint is not an IN
* operator or cannot be processed all-at-once, then the interface returns
* false.
*
* ^(All-at-once processing of the IN operator is selected if both of the
* following conditions are met:
*
* <ol>
* <li><p> The P->aConstraintUsage[N].argvIndex value is set to a positive
* integer.  This is how the virtual table tells SQLite that it wants to
* use the N-th constraint.
*
* <li><p> The last call to sqlite3_vtab_in(P,N,F) for which F was
* non-negative had F>=1.
* </ol>)^
*
* ^If either or both of the conditions above are false, then SQLite uses
* the traditional one-at-a-time processing strategy for the IN constraint.
* ^If both conditions are true, then the argvIndex-th parameter to the
* xFilter method will be an [sqlite3_value] that appears to be NULL,
* but which can be passed to [sqlite3_vtab_in_first()] and
* [sqlite3_vtab_in_next()] to find all values on the right-hand side
* of the IN constraint.
```

<a id="sym-634573"></a>

## sqlite3_vtab_in_first

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9823 · prototype

```
SQLITE_API int sqlite3_vtab_in_first(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Find all elements on the right-hand side of an IN constraint.
*
* These interfaces are only useful from within the
* [xFilter|xFilter() method] of a [virtual table] implementation.
* The result of invoking these interfaces from any other context
* is undefined and probably harmful.
*
* The X parameter in a call to sqlite3_vtab_in_first(X,P) or
* sqlite3_vtab_in_next(X,P) must be one of the parameters to the
* xFilter method which invokes these routines, and specifically
* a parameter that was previously selected for all-at-once IN constraint
* processing use the [sqlite3_vtab_in()] interface in the
* [xBestIndex|xBestIndex method].  ^(If the X parameter is not
* an xFilter argument that was selected for all-at-once IN constraint
* processing, then these routines return [SQLITE_MISUSE])^ or perhaps
* exhibit some other undefined or harmful behavior.
*
* ^(Use these routines to access all values on the right-hand side
* of the IN constraint using code like the following:
*
* <blockquote><pre>
* &nbsp;  for(rc=sqlite3_vtab_in_first(pList, &pVal);
* &nbsp;      rc==SQLITE_OK && pVal
* &nbsp;      rc=sqlite3_vtab_in_next(pList, &pVal)
* &nbsp;  ){
* &nbsp;    // do something with pVal
* &nbsp;  }
* &nbsp;  if( rc!=SQLITE_OK ){
* &nbsp;    // an error has occurred
* &nbsp;  }
* </pre></blockquote>)^
*
* ^On success, the sqlite3_vtab_in_first(X,P) and sqlite3_vtab_in_next(X,P)
* routines return SQLITE_OK and set *P to point to the first or next value
* on the RHS of the IN constraint.  ^If there are no more values on the
* right hand side of the IN constraint, then *P is set to NULL and these
* routines return [SQLITE_DONE].  ^The return value might be
* some other value, such as SQLITE_NOMEM, in the event of a malfunction.
*
* The *ppOut values returned by these routines are only valid until the
* next call to either of these routines or until the end of the xFilter
* method from which these routines were called.  If the virtual table
* implementation needs to retain the *ppOut values for longer, it must make
* copies.  The *ppOut values are [protected sqlite3_value|protected].
```

<a id="sym-634574"></a>

## sqlite3_vtab_in_next

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9824 · prototype

```
SQLITE_API int sqlite3_vtab_in_next(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634575"></a>

## sqlite3_vtab_rhs_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9866 · prototype

```
SQLITE_API int sqlite3_vtab_rhs_value(sqlite3_index_info *,int,sqlite3_value ** ppVal)
```

Комментарий исходника

```
* CAPI3REF: Constraint values in xBestIndex()
* METHOD: sqlite3_index_info
*
* This API may only be used from within the [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this interface
* from outside of an xBestIndex method are undefined and probably harmful.
*
* ^When the sqlite3_vtab_rhs_value(P,J,V) interface is invoked from within
* the [xBestIndex] method of a [virtual table] implementation, with P being
* a copy of the [sqlite3_index_info] object pointer passed into xBestIndex and
* J being a 0-based index into P->aConstraint[], then this routine
* attempts to set *V to the value of the right-hand operand of
* that constraint if the right-hand operand is known.  ^If the
* right-hand operand is not known, then *V is set to a NULL pointer.
* ^The sqlite3_vtab_rhs_value(P,J,V) interface returns SQLITE_OK if
* and only if *V is set to a value.  ^The sqlite3_vtab_rhs_value(P,J,V)
* inteface returns SQLITE_NOTFOUND if the right-hand side of the J-th
* constraint is not available.  ^The sqlite3_vtab_rhs_value() interface
* can return an result code other than SQLITE_OK or SQLITE_NOTFOUND if
* something goes wrong.
*
* The sqlite3_vtab_rhs_value() interface is usually only successful if
* the right-hand operand of a constraint is a literal value in the original
* SQL statement.  If the right-hand operand is an expression or a reference
* to some other column or a [host parameter], then sqlite3_vtab_rhs_value()
* will probably return [SQLITE_NOTFOUND].
*
* ^(Some constraints, such as [SQLITE_INDEX_CONSTRAINT_ISNULL] and
* [SQLITE_INDEX_CONSTRAINT_ISNOTNULL], have no right-hand operand.  For such
* constraints, sqlite3_vtab_rhs_value() always returns SQLITE_NOTFOUND.)^
*
* ^The [sqlite3_value] object returned in *V is a protected sqlite3_value
* and remains valid for the duration of the xBestIndex method call.
* ^When xBestIndex returns, the sqlite3_value object returned by
* sqlite3_vtab_rhs_value() is automatically deallocated.
*
* The "_rhs_" in the name of this routine is an abbreviation for
* "Right-Hand Side".
```

<a id="sym-634576"></a>

## sqlite3_stmt_scanstatus

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9971 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,void * pOut)
```

Комментарий исходника

```
* CAPI3REF: Prepared Statement Scan Status
* METHOD: sqlite3_stmt
*
* This interface returns information about the predicted and measured
* performance for pStmt.  Advanced applications can use this
* interface to compare the predicted and the measured performance and
* issue warnings and/or rerun [ANALYZE] if discrepancies are found.
*
* Since this interface is expected to be rarely used, it is only
* available if SQLite is compiled using the [SQLITE_ENABLE_STMT_SCANSTATUS]
* compile-time option.
*
* The "iScanStatusOp" parameter determines which status information to return.
* The "iScanStatusOp" must be one of the [scanstatus options] or the behavior
* of this interface is undefined.
* ^The requested measurement is written into a variable pointed to by
* the "pOut" parameter.
* Parameter "idx" identifies the specific loop to retrieve statistics for.
* Loops are numbered starting from zero. ^If idx is out of range - less than
* zero or greater than or equal to the total number of loops used to implement
* the statement - a non-zero value is returned and the variable that pOut
* points to is unchanged.
*
* ^Statistics might not be available for all loops in all statements. ^In cases
* where there exist loops with no available statistics, this function behaves
* as if the loop did not exist - it returns non-zero and leave the variable
* that pOut points to unchanged.
*
* See also: [sqlite3_stmt_scanstatus_reset()]
```

<a id="sym-634577"></a>

## sqlite3_stmt_scanstatus_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 9987 · prototype

```
SQLITE_API void sqlite3_stmt_scanstatus_reset(sqlite3_stmt *)
```

Комментарий исходника

```
* CAPI3REF: Zero Scan-Status Counters
* METHOD: sqlite3_stmt
*
* ^Zero all [sqlite3_stmt_scanstatus()] related event counters.
*
* This API is only available if the library is built with pre-processor
* symbol [SQLITE_ENABLE_STMT_SCANSTATUS] defined.
```

<a id="sym-634578"></a>

## sqlite3_db_cacheflush

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10020 · prototype

```
SQLITE_API int sqlite3_db_cacheflush(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Flush caches to disk mid-transaction
* METHOD: sqlite3
*
* ^If a write-transaction is open on [database connection] D when the
* [sqlite3_db_cacheflush(D)] interface invoked, any dirty
* pages in the pager-cache that are not currently in use are written out
* to disk. A dirty page may be in use if a database cursor created by an
* active SQL statement is reading from it, or if it is page 1 of a database
* file (page 1 is always "in use").  ^The [sqlite3_db_cacheflush(D)]
* interface flushes caches for all schemas - "main", "temp", and
* any [attached] databases.
*
* ^If this function needs to obtain extra database locks before dirty pages
* can be flushed to disk, it does so. ^If those locks cannot be obtained
* immediately and there is a busy-handler callback configured, it is invoked
* in the usual manner. ^If the required lock still cannot be obtained, then
* the database is skipped and an attempt made to flush any dirty pages
* belonging to the next (if any) database. ^If any databases are skipped
* because locks cannot be obtained, but no other error occurs, this
* function returns SQLITE_BUSY.
*
* ^If any other error occurs while flushing dirty pages to disk (for
* example an IO error or out-of-memory condition), then processing is
* abandoned and an SQLite [error code] is returned to the caller immediately.
*
* ^Otherwise, if no error occurs, [sqlite3_db_cacheflush()] returns SQLITE_OK.
*
* ^This function does not set the database handle error code or message
* returned by the [sqlite3_errcode()] and [sqlite3_errmsg()] functions.
```

<a id="sym-634579"></a>

## sqlite3_preupdate_hook

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10115 · prototype

```
SQLITE_API void * sqlite3_preupdate_hook(sqlite3 * db,void (* xPreUpdate)(void * pCtx,sqlite3 * db,int op,char const * zDb,char const * zName,sqlite3_int64 iKey1,sqlite3_int64 iKey2),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634580"></a>

## sqlite3_preupdate_old

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10128 · prototype

```
SQLITE_API int sqlite3_preupdate_old(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-634581"></a>

## sqlite3_preupdate_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10129 · prototype

```
SQLITE_API int sqlite3_preupdate_count(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634582"></a>

## sqlite3_preupdate_depth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10130 · prototype

```
SQLITE_API int sqlite3_preupdate_depth(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634583"></a>

## sqlite3_preupdate_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10131 · prototype

```
SQLITE_API int sqlite3_preupdate_new(sqlite3 *,int,sqlite3_value **)
```

Реализация для этой записи пока не установлена.

<a id="sym-634584"></a>

## sqlite3_preupdate_blobwrite

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10132 · prototype

```
SQLITE_API int sqlite3_preupdate_blobwrite(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-634585"></a>

## sqlite3_system_errno

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10146 · prototype

```
SQLITE_API int sqlite3_system_errno(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Low-level system error code
* METHOD: sqlite3
*
* ^Attempt to return the underlying operating system error code or error
* number that caused the most recent I/O error or failure to open a file.
* The return value is OS-dependent.  For example, on unix systems, after
* [sqlite3_open_v2()] returns [SQLITE_CANTOPEN], this interface could be
* called to get back the underlying "errno" that caused the problem, such
* as ENOSPC, EAUTH, EISDIR, and so forth.
```

<a id="sym-634586"></a>

## sqlite3_snapshot_get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10215 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_get(sqlite3 * db,const char * zSchema,sqlite3_snapshot ** ppSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Record A Database Snapshot
* CONSTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_get(D,S,P)] interface attempts to make a
* new [sqlite3_snapshot] object that records the current state of
* schema S in database connection D.  ^On success, the
* [sqlite3_snapshot_get(D,S,P)] interface writes a pointer to the newly
* created [sqlite3_snapshot] object into *P and returns SQLITE_OK.
* If there is not already a read-transaction open on schema S when
* this function is called, one is opened automatically.
*
* The following must be true for this function to succeed. If any of
* the following statements are false when sqlite3_snapshot_get() is
* called, SQLITE_ERROR is returned. The final value of *P is undefined
* in this case.
*
* <ul>
*   <li> The database handle must not be in [autocommit mode].
*
*   <li> Schema S of [database connection] D must be a [WAL mode] database.
*
*   <li> There must not be a write transaction open on schema S of database
*        connection D.
*
*   <li> One or more transactions must have been written to the current wal
*        file since it was created on disk (by any connection). This means
*        that a snapshot cannot be taken on a wal mode database with no wal
*        file immediately after it is first opened. At least one transaction
*        must be written to it first.
* </ul>
*
* This function may also return SQLITE_NOMEM.  If it is called with the
* database handle in autocommit mode but fails for some other reason,
* whether or not a read transaction is opened on schema S is undefined.
*
* The [sqlite3_snapshot] object returned from a successful call to
* [sqlite3_snapshot_get()] must be freed using [sqlite3_snapshot_free()]
* to avoid a memory leak.
*
* The [sqlite3_snapshot_get()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-634587"></a>

## sqlite3_snapshot_open

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10264 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_open(sqlite3 * db,const char * zSchema,sqlite3_snapshot * pSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Start a read transaction on an historical snapshot
* METHOD: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_open(D,S,P)] interface either starts a new read
* transaction or upgrades an existing one for schema S of
* [database connection] D such that the read transaction refers to
* historical [snapshot] P, rather than the most recent change to the
* database. ^The [sqlite3_snapshot_open()] interface returns SQLITE_OK
* on success or an appropriate [error code] if it fails.
*
* ^In order to succeed, the database connection must not be in
* [autocommit mode] when [sqlite3_snapshot_open(D,S,P)] is called. If there
* is already a read transaction open on schema S, then the database handle
* must have no active statements (SELECT statements that have been passed
* to sqlite3_step() but not sqlite3_reset() or sqlite3_finalize()).
* SQLITE_ERROR is returned if either of these conditions is violated, or
* if schema S does not exist, or if the snapshot object is invalid.
*
* ^A call to sqlite3_snapshot_open() will fail to open if the specified
* snapshot has been overwritten by a [checkpoint]. In this case
* SQLITE_ERROR_SNAPSHOT is returned.
*
* If there is already a read transaction open when this function is
* invoked, then the same read transaction remains open (on the same
* database snapshot) if SQLITE_ERROR, SQLITE_BUSY or SQLITE_ERROR_SNAPSHOT
* is returned. If another error code - for example SQLITE_PROTOCOL or an
* SQLITE_IOERR error code - is returned, then the final state of the
* read transaction is undefined. If SQLITE_OK is returned, then the
* read transaction is now open on database snapshot P.
*
* ^(A call to [sqlite3_snapshot_open(D,S,P)] will fail if the
* database connection D does not know that the database file for
* schema S is in [WAL mode].  A database connection might not know
* that the database file is in [WAL mode] if there has been no prior
* I/O on that database connection, or if the database entered [WAL mode]
* after the most recent I/O on the database connection.)^
* (Hint: Run "[PRAGMA application_id]" against a newly opened
* database connection in order to make it ready to use snapshots.)
*
* The [sqlite3_snapshot_open()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-634588"></a>

## sqlite3_snapshot_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10281 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL void sqlite3_snapshot_free(sqlite3_snapshot *)
```

Комментарий исходника

```
* CAPI3REF: Destroy a snapshot
* DESTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_free(P)] interface destroys [sqlite3_snapshot] P.
* The application must eventually free every [sqlite3_snapshot] object
* using this routine to avoid a memory leak.
*
* The [sqlite3_snapshot_free()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-634589"></a>

## sqlite3_snapshot_cmp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10308 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_cmp(sqlite3_snapshot * p1,sqlite3_snapshot * p2)
```

Комментарий исходника

```
* CAPI3REF: Compare the ages of two snapshot handles.
* METHOD: sqlite3_snapshot
*
* The sqlite3_snapshot_cmp(P1, P2) interface is used to compare the ages
* of two valid snapshot handles.
*
* If the two snapshot handles are not associated with the same database
* file, the result of the comparison is undefined.
*
* Additionally, the result of the comparison is only valid if both of the
* snapshot handles were obtained by calling sqlite3_snapshot_get() since the
* last time the wal file was deleted. The wal file is deleted when the
* database is changed back to rollback mode or when the number of database
* clients drops to zero. If either snapshot handle was obtained before the
* wal file was last deleted, the value returned by this function
* is undefined.
*
* Otherwise, this API returns a negative value if P1 refers to an older
* snapshot than P2, zero if the two handles refer to the same database
* snapshot, and a positive value if P1 is a newer snapshot than P2.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-634590"></a>

## sqlite3_snapshot_recover

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10336 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_recover(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Recover snapshots from a wal file
* METHOD: sqlite3_snapshot
*
* If a [WAL file] remains on disk after all database connections close
* (either through the use of the [SQLITE_FCNTL_PERSIST_WAL] [file control]
* or because the last process to have the database opened exited without
* calling [sqlite3_close()]) and a new connection is subsequently opened
* on that database and [WAL file], the [sqlite3_snapshot_open()] interface
* will only be able to open the last transaction added to the WAL file
* even though the WAL file contains other valid transactions.
*
* This function attempts to scan the WAL file associated with database zDb
* of database handle db and make all valid snapshots available to
* sqlite3_snapshot_open(). It is an error if there is already a read
* transaction open on the database, or if the database is not a WAL mode
* database.
*
* SQLITE_OK is returned if successful, or an SQLite error code otherwise.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-634591"></a>

## sqlite3_serialize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10374 · prototype

```
SQLITE_API unsigned char * sqlite3_serialize(sqlite3 * db,const char * zSchema,sqlite3_int64 * piSize,unsigned int mFlags)
```

Комментарий исходника

```
* CAPI3REF: Serialize a database
*
* The sqlite3_serialize(D,S,P,F) interface returns a pointer to memory
* that is a serialization of the S database on [database connection] D.
* If P is not a NULL pointer, then the size of the database in bytes
* is written into *P.
*
* For an ordinary on-disk database file, the serialization is just a
* copy of the disk file.  For an in-memory database or a "TEMP" database,
* the serialization is the same sequence of bytes which would be written
* to disk if that database where backed up to disk.
*
* The usual case is that sqlite3_serialize() copies the serialization of
* the database into memory obtained from [sqlite3_malloc64()] and returns
* a pointer to that memory.  The caller is responsible for freeing the
* returned value to avoid a memory leak.  However, if the F argument
* contains the SQLITE_SERIALIZE_NOCOPY bit, then no memory allocations
* are made, and the sqlite3_serialize() function will return a pointer
* to the contiguous memory representation of the database that SQLite
* is currently using for that database, or NULL if the no such contiguous
* memory representation of the database exists.  A contiguous memory
* representation of the database will usually only exist if there has
* been a prior call to [sqlite3_deserialize(D,S,...)] with the same
* values of D and S.
* The size of the database is written into *P even if the
* SQLITE_SERIALIZE_NOCOPY bit is set but no contiguous copy
* of the database exists.
*
* A call to sqlite3_serialize(D,S,P,F) might return NULL even if the
* SQLITE_SERIALIZE_NOCOPY bit is omitted from argument F if a memory
* allocation error occurs.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-634592"></a>

## sqlite3_deserialize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10430 · prototype

```
SQLITE_API int sqlite3_deserialize(sqlite3 * db,const char * zSchema,unsigned char * pData,sqlite3_int64 szDb,sqlite3_int64 szBuf,unsigned mFlags)
```

Комментарий исходника

```
* CAPI3REF: Deserialize a database
*
* The sqlite3_deserialize(D,S,P,N,M,F) interface causes the
* [database connection] D to disconnect from database S and then
* reopen S as an in-memory database based on the serialization contained
* in P.  The serialized database P is N bytes in size.  M is the size of
* the buffer P, which might be larger than N.  If M is larger than N, and
* the SQLITE_DESERIALIZE_READONLY bit is not set in F, then SQLite is
* permitted to add content to the in-memory database as long as the total
* size does not exceed M bytes.
*
* If the SQLITE_DESERIALIZE_FREEONCLOSE bit is set in F, then SQLite will
* invoke sqlite3_free() on the serialization buffer when the database
* connection closes.  If the SQLITE_DESERIALIZE_RESIZEABLE bit is set, then
* SQLite will try to increase the buffer size using sqlite3_realloc64()
* if writes on the database cause it to grow larger than M bytes.
*
* The sqlite3_deserialize() interface will fail with SQLITE_BUSY if the
* database is currently in a read transaction or is involved in a backup
* operation.
*
* It is not possible to deserialized into the TEMP database.  If the
* S argument to sqlite3_deserialize(D,S,P,N,M,F) is "temp" then the
* function returns SQLITE_ERROR.
*
* If sqlite3_deserialize(D,S,P,N,M,F) fails for any reason and if the
* SQLITE_DESERIALIZE_FREEONCLOSE bit is set in argument F, then
* [sqlite3_free()] is invoked on argument P prior to returning.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-634593"></a>

## sqlite3_rtree_geometry_callback

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10517 · prototype

```
SQLITE_API int sqlite3_rtree_geometry_callback(sqlite3 * db,const char * zGeom,int (* xGeom)(sqlite3_rtree_geometry *,int,sqlite3_rtree_dbl *,int *),void * pContext)
```

Комментарий исходника

```
* Register a geometry callback named zGeom that can be used as part of an
* R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zGeom(... params ...)
```

<a id="sym-634594"></a>

## sqlite3_rtree_query_callback

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10543 · prototype

```
SQLITE_API int sqlite3_rtree_query_callback(sqlite3 * db,const char * zQueryFunc,int (* xQueryFunc)(sqlite3_rtree_query_info *),void * pContext,void (* xDestructor)(void *))
```

Комментарий исходника

```
* Register a 2nd-generation geometry callback named zScore that can be
* used as part of an R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zQueryFunc(... params ...)
```

<a id="sym-634595"></a>

## sqlite3session_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10656 · prototype

```
SQLITE_API int sqlite3session_create(sqlite3 * db,const char * zDb,sqlite3_session ** ppSession)
```

Комментарий исходника

```
* CAPI3REF: Create A New Session Object
* CONSTRUCTOR: sqlite3_session
*
* Create a new session object attached to database handle db. If successful,
* a pointer to the new object is written to *ppSession and SQLITE_OK is
* returned. If an error occurs, *ppSession is set to NULL and an SQLite
* error code (e.g. SQLITE_NOMEM) is returned.
*
* It is possible to create multiple session objects attached to a single
* database handle.
*
* Session objects created using this function should be deleted using the
* [sqlite3session_delete()] function before the database handle that they
* are attached to is itself closed. If the database handle is closed before
* the session object is deleted, then the results of calling any session
* module function, including [sqlite3session_delete()] on the session object
* are undefined.
*
* Because the session module uses the [sqlite3_preupdate_hook()] API, it
* is not possible for an application to register a pre-update hook on a
* database handle that has one or more session objects attached. Nor is
* it possible to create a session object attached to a database handle for
* which a pre-update hook is already defined. The results of attempting
* either of these things are undefined.
*
* The session object will be used to create changesets for tables in
* database zDb, where zDb is either "main", or "temp", or the name of an
* attached database. It is not an error if database zDb is not attached
* to the database when the session object is created.
```

<a id="sym-634596"></a>

## sqlite3session_delete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10675 · prototype

```
SQLITE_API void sqlite3session_delete(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Delete A Session Object
* DESTRUCTOR: sqlite3_session
*
* Delete a session object previously allocated using
* [sqlite3session_create()]. Once a session object has been deleted, the
* results of attempting to use pSession with any other session module
* function are undefined.
*
* Session objects must be deleted before the database handle to which they
* are attached is closed. Refer to the documentation for
* [sqlite3session_create()] for details.
```

<a id="sym-634597"></a>

## sqlite3session_object_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10704 · prototype

```
SQLITE_API int sqlite3session_object_config(sqlite3_session *,int op,void * pArg)
```

Комментарий исходника

```
* CAPIREF: Conigure a Session Object
* METHOD: sqlite3_session
*
* This method is used to configure a session object after it has been
* created. At present the only valid value for the second parameter is
* [SQLITE_SESSION_OBJCONFIG_SIZE].
*
* Arguments for sqlite3session_object_config()
*
* The following values may passed as the the 4th parameter to
* sqlite3session_object_config().
*
* <dt>SQLITE_SESSION_OBJCONFIG_SIZE <dd>
*   This option is used to set, clear or query the flag that enables
*   the [sqlite3session_changeset_size()] API. Because it imposes some
*   computational overhead, this API is disabled by default. Argument
*   pArg must point to a value of type (int). If the value is initially
*   0, then the sqlite3session_changeset_size() API is disabled. If it
*   is greater than 0, then the same API is enabled. Or, if the initial
*   value is less than zero, no change is made. In all cases the (int)
*   variable is set to 1 if the sqlite3session_changeset_size() API is
*   enabled following the current call, or 0 otherwise.
*
*   It is an error (SQLITE_MISUSE) to attempt to modify this setting after
*   the first table has been attached to the session object.
```

<a id="sym-634598"></a>

## sqlite3session_enable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10728 · prototype

```
SQLITE_API int sqlite3session_enable(sqlite3_session * pSession,int bEnable)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable A Session Object
* METHOD: sqlite3_session
*
* Enable or disable the recording of changes by a session object. When
* enabled, a session object records changes made to the database. When
* disabled - it does not. A newly created session object is enabled.
* Refer to the documentation for [sqlite3session_changeset()] for further
* details regarding how enabling and disabling a session object affects
* the eventual changesets.
*
* Passing zero to this function disables the session. Passing a value
* greater than zero enables it. Passing a value less than zero is a
* no-op, and may be used to query the current state of the session.
*
* The return value indicates the final state of the session object: 0 if
* the session is disabled, or 1 if it is enabled.
```

<a id="sym-634599"></a>

## sqlite3session_indirect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10758 · prototype

```
SQLITE_API int sqlite3session_indirect(sqlite3_session * pSession,int bIndirect)
```

Комментарий исходника

```
* CAPI3REF: Set Or Clear the Indirect Change Flag
* METHOD: sqlite3_session
*
* Each change recorded by a session object is marked as either direct or
* indirect. A change is marked as indirect if either:
*
* <ul>
*   <li> The session object "indirect" flag is set when the change is
*        made, or
*   <li> The change is made by an SQL trigger or foreign key action
*        instead of directly as a result of a users SQL statement.
* </ul>
*
* If a single row is affected by more than one operation within a session,
* then the change is considered indirect if all operations meet the criteria
* for an indirect change above, or direct otherwise.
*
* This function is used to set, clear or query the session object indirect
* flag.  If the second argument passed to this function is zero, then the
* indirect flag is cleared. If it is greater than zero, the indirect flag
* is set. Passing a value less than zero does not modify the current value
* of the indirect flag, and may be used to query the current state of the
* indirect flag for the specified session object.
*
* The return value indicates the final state of the indirect flag: 0 if
* it is clear, or 1 if it is set.
```

<a id="sym-634600"></a>

## sqlite3session_attach

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10818 · prototype

```
SQLITE_API int sqlite3session_attach(sqlite3_session * pSession,const char * zTab)
```

Комментарий исходника

```
* CAPI3REF: Attach A Table To A Session Object
* METHOD: sqlite3_session
*
* If argument zTab is not NULL, then it is the name of a table to attach
* to the session object passed as the first argument. All subsequent changes
* made to the table while the session object is enabled will be recorded. See
* documentation for [sqlite3session_changeset()] for further details.
*
* Or, if argument zTab is NULL, then changes are recorded for all tables
* in the database. If additional tables are added to the database (by
* executing "CREATE TABLE" statements) after this call is made, changes for
* the new tables are also recorded.
*
* Changes can only be recorded for tables that have a PRIMARY KEY explicitly
* defined as part of their CREATE TABLE statement. It does not matter if the
* PRIMARY KEY is an "INTEGER PRIMARY KEY" (rowid alias) or not. The PRIMARY
* KEY may consist of a single column, or may be a composite key.
*
* It is not an error if the named table does not exist in the database. Nor
* is it an error if the named table does not have a PRIMARY KEY. However,
* no changes will be recorded in either of these scenarios.
*
* Changes are not recorded for individual rows that have NULL values stored
* in one or more of their PRIMARY KEY columns.
*
* SQLITE_OK is returned if the call completes without error. Or, if an error
* occurs, an SQLite error code (e.g. SQLITE_NOMEM) is returned.
*
* <h3>Special sqlite_stat1 Handling</h3>
*
* As of SQLite version 3.22.0, the "sqlite_stat1" table is an exception to
* some of the rules above. In SQLite, the schema of sqlite_stat1 is:
*  <pre>
*  &nbsp;     CREATE TABLE sqlite_stat1(tbl,idx,stat)
*  </pre>
*
* Even though sqlite_stat1 does not have a PRIMARY KEY, changes are
* recorded for it as if the PRIMARY KEY is (tbl,idx). Additionally, changes
* are recorded for rows for which (idx IS NULL) is true. However, for such
* rows a zero-length blob (SQL value X'') is stored in the changeset or
* patchset instead of a NULL value. This allows such changesets to be
* manipulated by legacy implementations of sqlite3changeset_invert(),
* concat() and similar.
*
* The sqlite3changeset_apply() function automatically converts the
* zero-length blob back to a NULL value when updating the sqlite_stat1
* table. However, if the application calls sqlite3changeset_new(),
* sqlite3changeset_old() or sqlite3changeset_conflict on a changeset
* iterator directly (including on a changeset iterator passed to a
* conflict-handler callback) then the X'' value is returned. The application
* must translate X'' to NULL itself if required.
*
* Legacy (older than 3.22.0) versions of the sessions module cannot capture
* changes made to the sqlite_stat1 table. Legacy versions of the
* sqlite3changeset_apply() function silently ignore any modifications to the
* sqlite_stat1 table that are part of a changeset or patchset.
```

<a id="sym-634601"></a>

## sqlite3session_table_filter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10833 · prototype

```
SQLITE_API void sqlite3session_table_filter(sqlite3_session * pSession,int (* xFilter)(void * pCtx,const char * zTab),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Set a table filter on a Session Object.
* METHOD: sqlite3_session
*
* The second argument (xFilter) is the "filter callback". For changes to rows
* in tables that are not attached to the Session object, the filter is called
* to determine whether changes to the table's rows should be tracked or not.
* If xFilter returns 0, changes are not tracked. Note that once a table is
* attached, xFilter will not be called again.
```

<a id="sym-634602"></a>

## sqlite3session_changeset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10947 · prototype

```
SQLITE_API int sqlite3session_changeset(sqlite3_session * pSession,int * pnChangeset,void ** ppChangeset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Changeset From A Session Object
* METHOD: sqlite3_session
*
* Obtain a changeset containing changes to the tables attached to the
* session object passed as the first argument. If successful,
* set *ppChangeset to point to a buffer containing the changeset
* and *pnChangeset to the size of the changeset in bytes before returning
* SQLITE_OK. If an error occurs, set both *ppChangeset and *pnChangeset to
* zero and return an SQLite error code.
*
* A changeset consists of zero or more INSERT, UPDATE and/or DELETE changes,
* each representing a change to a single row of an attached table. An INSERT
* change contains the values of each field of a new database row. A DELETE
* contains the original values of each field of a deleted database row. An
* UPDATE change contains the original values of each field of an updated
* database row along with the updated values for each updated non-primary-key
* column. It is not possible for an UPDATE change to represent a change that
* modifies the values of primary key columns. If such a change is made, it
* is represented in a changeset as a DELETE followed by an INSERT.
*
* Changes are not recorded for rows that have NULL values stored in one or
* more of their PRIMARY KEY columns. If such a row is inserted or deleted,
* no corresponding change is present in the changesets returned by this
* function. If an existing row with one or more NULL values stored in
* PRIMARY KEY columns is updated so that all PRIMARY KEY columns are non-NULL,
* only an INSERT is appears in the changeset. Similarly, if an existing row
* with non-NULL PRIMARY KEY values is updated so that one or more of its
* PRIMARY KEY columns are set to NULL, the resulting changeset contains a
* DELETE change only.
*
* The contents of a changeset may be traversed using an iterator created
* using the [sqlite3changeset_start()] API. A changeset may be applied to
* a database with a compatible schema using the [sqlite3changeset_apply()]
* API.
*
* Within a changeset generated by this function, all changes related to a
* single table are grouped together. In other words, when iterating through
* a changeset or when applying a changeset to a database, all changes related
* to a single table are processed before moving on to the next table. Tables
* are sorted in the same order in which they were attached (or auto-attached)
* to the sqlite3_session object. The order in which the changes related to
* a single table are stored is undefined.
*
* Following a successful call to this function, it is the responsibility of
* the caller to eventually free the buffer that *ppChangeset points to using
* [sqlite3_free()].
*
* <h3>Changeset Generation</h3>
*
* Once a table has been attached to a session object, the session object
* records the primary key values of all new rows inserted into the table.
* It also records the original primary key and other column values of any
* deleted or updated rows. For each unique primary key value, data is only
* recorded once - the first time a row with said primary key is inserted,
* updated or deleted in the lifetime of the session.
*
* There is one exception to the previous paragraph: when a row is inserted,
* updated or deleted, if one or more of its primary key columns contain a
* NULL value, no record of the change is made.
*
* The session object therefore accumulates two types of records - those
* that consist of primary key values only (created when the user inserts
* a new record) and those that consist of the primary key values and the
* original values of other table columns (created when the users deletes
* or updates a record).
*
* When this function is called, the requested changeset is created using
* both the accumulated records and the current contents of the database
* file. Specifically:
*
* <ul>
*   <li> For each record generated by an insert, the database is queried
*        for a row with a matching primary key. If one is found, an INSERT
*        change is added to the changeset. If no such row is found, no change
*        is added to the changeset.
*
*   <li> For each record generated by an update or delete, the database is
*        queried for a row with a matching primary key. If such a row is
*        found and one or more of the non-primary key fields have been
*        modified from their original values, an UPDATE change is added to
*        the changeset. Or, if no such row is found in the table, a DELETE
*        change is added to the changeset. If there is a row with a matching
*        primary key in the database, but all fields contain their original
*        values, no change is added to the changeset.
* </ul>
*
* This means, amongst other things, that if a row is inserted and then later
* deleted while a session object is active, neither the insert nor the delete
* will be present in the changeset. Or if a row is deleted and then later a
* row with the same primary key values inserted while a session object is
* active, the resulting changeset will contain an UPDATE change instead of
* a DELETE and an INSERT.
*
* When a session object is disabled (see the [sqlite3session_enable()] API),
* it does not accumulate records when rows are inserted, updated or deleted.
* This may appear to have some counter-intuitive effects if a single row
* is written to more than once during a session. For example, if a row
* is inserted while a session object is enabled, then later deleted while
* the same session object is disabled, no INSERT record will appear in the
* changeset, even though the delete took place while the session was disabled.
* Or, if one field of a row is updated while a session is disabled, and
* another field of the same row is updated while the session is enabled, the
* resulting changeset will contain an UPDATE change that updates both fields.
```

<a id="sym-634603"></a>

## sqlite3session_changeset_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 10967 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_changeset_size(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Return An Upper-limit For The Size Of The Changeset
* METHOD: sqlite3_session
*
* By default, this function always returns 0. For it to return
* a useful result, the sqlite3_session object must have been configured
* to enable this API using sqlite3session_object_config() with the
* SQLITE_SESSION_OBJCONFIG_SIZE verb.
*
* When enabled, this function returns an upper limit, in bytes, for the size
* of the changeset that might be produced if sqlite3session_changeset() were
* called. The final changeset size might be equal to or smaller than the
* size in bytes returned by this function.
```

<a id="sym-634604"></a>

## sqlite3session_diff

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11026 · prototype

```
SQLITE_API int sqlite3session_diff(sqlite3_session * pSession,const char * zFromDb,const char * zTbl,char ** pzErrMsg)
```

Комментарий исходника

```
* CAPI3REF: Load The Difference Between Tables Into A Session
* METHOD: sqlite3_session
*
* If it is not already attached to the session object passed as the first
* argument, this function attaches table zTbl in the same manner as the
* [sqlite3session_attach()] function. If zTbl does not exist, or if it
* does not have a primary key, this function is a no-op (but does not return
* an error).
*
* Argument zFromDb must be the name of a database ("main", "temp" etc.)
* attached to the same database handle as the session object that contains
* a table compatible with the table attached to the session by this function.
* A table is considered compatible if it:
*
* <ul>
*   <li> Has the same name,
*   <li> Has the same set of columns declared in the same order, and
*   <li> Has the same PRIMARY KEY definition.
* </ul>
*
* If the tables are not compatible, SQLITE_SCHEMA is returned. If the tables
* are compatible but do not have any PRIMARY KEY columns, it is not an error
* but no changes are added to the session object. As with other session
* APIs, tables without PRIMARY KEYs are simply ignored.
*
* This function adds a set of changes to the session object that could be
* used to update the table in database zFrom (call this the "from-table")
* so that its content is the same as the table attached to the session
* object (call this the "to-table"). Specifically:
*
* <ul>
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, an INSERT record is added to the session object.
*
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, a DELETE record is added to the session object.
*
*   <li> For each row (primary key) that exists in both tables, but features
*     different non-PK values in each, an UPDATE record is added to the
*     session.
* </ul>
*
* To clarify, if this function is called and then a changeset constructed
* using [sqlite3session_changeset()], then after applying that changeset to
* database zFrom the contents of the two compatible tables would be
* identical.
*
* It an error if database zFrom does not exist or does not contain the
* required compatible table.
*
* If the operation is successful, SQLITE_OK is returned. Otherwise, an SQLite
* error code. In this case, if argument pzErrMsg is not NULL, *pzErrMsg
* may be set to point to a buffer containing an English language error
* message. It is the responsibility of the caller to free this buffer using
* sqlite3_free().
```

<a id="sym-634605"></a>

## sqlite3session_patchset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11063 · prototype

```
SQLITE_API int sqlite3session_patchset(sqlite3_session * pSession,int * pnPatchset,void ** ppPatchset)
```

Комментарий исходника

```
* CAPI3REF: Generate A Patchset From A Session Object
* METHOD: sqlite3_session
*
* The differences between a patchset and a changeset are that:
*
* <ul>
*   <li> DELETE records consist of the primary key fields only. The
*        original values of other fields are omitted.
*   <li> The original values of any modified fields are omitted from
*        UPDATE records.
* </ul>
*
* A patchset blob may be used with up to date versions of all
* sqlite3changeset_xxx API functions except for sqlite3changeset_invert(),
* which returns SQLITE_CORRUPT if it is passed a patchset. Similarly,
* attempting to use a patchset blob with old versions of the
* sqlite3changeset_xxx APIs also provokes an SQLITE_CORRUPT error.
*
* Because the non-primary key "old.*" fields are omitted, no
* SQLITE_CHANGESET_DATA conflicts can be detected or reported if a patchset
* is passed to the sqlite3changeset_apply() API. Other conflict types work
* in the same way as for changesets.
*
* Changes within a patchset are ordered in the same way as for changesets
* generated by the sqlite3session_changeset() function (i.e. all changes for
* a single table are grouped together, tables appear in the order in which
* they were attached to the session object).
```

<a id="sym-634606"></a>

## sqlite3session_isempty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11084 · prototype

```
SQLITE_API int sqlite3session_isempty(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Test if a changeset has recorded any changes.
*
* Return non-zero if no changes to attached tables have been recorded by
* the session object passed as the first argument. Otherwise, if one or
* more changes have been recorded, return zero.
*
* Even if this function returns zero, it is possible that calling
* [sqlite3session_changeset()] on the session handle may still return a
* changeset that contains no changes. This can happen when a row in
* an attached table is modified and then later on the original values
* are restored. However, if this function returns non-zero, then it is
* guaranteed that a call to sqlite3session_changeset() will return a
* changeset containing zero changes.
```

<a id="sym-634607"></a>

## sqlite3session_memory_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11092 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_memory_used(sqlite3_session * pSession)
```

Комментарий исходника

```
* CAPI3REF: Query for the amount of heap memory used by a session object.
*
* This API returns the total amount of heap memory in bytes currently
* used by the session object passed as the only argument.
```

<a id="sym-634608"></a>

## sqlite3changeset_start

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11135 · prototype

```
SQLITE_API int sqlite3changeset_start(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset)
```

Комментарий исходника

```
* CAPI3REF: Create An Iterator To Traverse A Changeset
* CONSTRUCTOR: sqlite3_changeset_iter
*
* Create an iterator used to iterate through the contents of a changeset.
* If successful, *pp is set to point to the iterator handle and SQLITE_OK
* is returned. Otherwise, if an error occurs, *pp is set to zero and an
* SQLite error code is returned.
*
* The following functions can be used to advance and query a changeset
* iterator created by this function:
*
* <ul>
*   <li> [sqlite3changeset_next()]
*   <li> [sqlite3changeset_op()]
*   <li> [sqlite3changeset_new()]
*   <li> [sqlite3changeset_old()]
* </ul>
*
* It is the responsibility of the caller to eventually destroy the iterator
* by passing it to [sqlite3changeset_finalize()]. The buffer containing the
* changeset (pChangeset) must remain valid until after the iterator is
* destroyed.
*
* Assuming the changeset blob was created by one of the
* [sqlite3session_changeset()], [sqlite3changeset_concat()] or
* [sqlite3changeset_invert()] functions, all changes within the changeset
* that apply to a single table are grouped together. This means that when
* an application iterates through a changeset using an iterator created by
* this function, all changes that relate to a single table are visited
* consecutively. There is no chance that the iterator will visit a change
* the applies to table X, then one for table Y, and then later on visit
* another change for table X.
*
* The behavior of sqlite3changeset_start_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETSTART_INVERT | supported flags] as the 4th parameter.
*
* Note that the sqlite3changeset_start_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-634609"></a>

## sqlite3changeset_start_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11140 · prototype

```
SQLITE_API int sqlite3changeset_start_v2(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634610"></a>

## sqlite3changeset_next

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11184 · prototype

```
SQLITE_API int sqlite3changeset_next(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Advance A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function may only be used with iterators created by the function
* [sqlite3changeset_start()]. If it is called on an iterator passed to
* a conflict-handler callback by [sqlite3changeset_apply()], SQLITE_MISUSE
* is returned and the call has no effect.
*
* Immediately after an iterator is created by sqlite3changeset_start(), it
* does not point to any change in the changeset. Assuming the changeset
* is not empty, the first call to this function advances the iterator to
* point to the first change in the changeset. Each subsequent call advances
* the iterator to point to the next change in the changeset (if any). If
* no error occurs and the iterator points to a valid change after a call
* to sqlite3changeset_next() has advanced it, SQLITE_ROW is returned.
* Otherwise, if all changes in the changeset have already been visited,
* SQLITE_DONE is returned.
*
* If an error occurs, an SQLite error code is returned. Possible error
* codes include SQLITE_CORRUPT (if the changeset buffer is corrupt) or
* SQLITE_NOMEM.
```

<a id="sym-634611"></a>

## sqlite3changeset_op

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11218 · prototype

```
SQLITE_API int sqlite3changeset_op(sqlite3_changeset_iter * pIter,const char ** pzTab,int * pnCol,int * pOp,int * pbIndirect)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Current Operation From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned [SQLITE_ROW]. If this
* is not the case, this function returns [SQLITE_MISUSE].
*
* Arguments pOp, pnCol and pzTab may not be NULL. Upon return, three
* outputs are set through these pointers:
*
* *pOp is set to one of [SQLITE_INSERT], [SQLITE_DELETE] or [SQLITE_UPDATE],
* depending on the type of change that the iterator currently points to;
*
* *pnCol is set to the number of columns in the table affected by the change; and
*
* *pzTab is set to point to a nul-terminated utf-8 encoded string containing
* the name of the table affected by the current change. The buffer remains
* valid until either sqlite3changeset_next() is called on the iterator
* or until the conflict-handler function returns.
*
* If pbIndirect is not NULL, then *pbIndirect is set to true (1) if the change
* is an indirect change, or false (0) otherwise. See the documentation for
* [sqlite3session_indirect()] for a description of direct and indirect
* changes.
*
* If no error occurs, SQLITE_OK is returned. If an error does occur, an
* SQLite error code is returned. The values of the output variables may not
* be trusted in this case.
```

<a id="sym-634612"></a>

## sqlite3changeset_pk

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11252 · prototype

```
SQLITE_API int sqlite3changeset_pk(sqlite3_changeset_iter * pIter,unsigned char ** pabPK,int * pnCol)
```

Комментарий исходника

```
* CAPI3REF: Obtain The Primary Key Definition Of A Table
* METHOD: sqlite3_changeset_iter
*
* For each modified table, a changeset includes the following:
*
* <ul>
*   <li> The number of columns in the table, and
*   <li> Which of those columns make up the tables PRIMARY KEY.
* </ul>
*
* This function is used to find which columns comprise the PRIMARY KEY of
* the table modified by the change that iterator pIter currently points to.
* If successful, *pabPK is set to point to an array of nCol entries, where
* nCol is the number of columns in the table. Elements of *pabPK are set to
* 0x01 if the corresponding column is part of the tables primary key, or
* 0x00 if it is not.
*
* If argument pnCol is not NULL, then *pnCol is set to the number of columns
* in the table.
*
* If this function is called when the iterator does not point to a valid
* entry, SQLITE_MISUSE is returned and the output variables zeroed. Otherwise,
* SQLITE_OK is returned and the output variables populated as described
* above.
```

<a id="sym-634613"></a>

## sqlite3changeset_old

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11283 · prototype

```
SQLITE_API int sqlite3changeset_old(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain old.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_DELETE] or [SQLITE_UPDATE]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* original row values stored as part of the UPDATE or DELETE change and
* returns SQLITE_OK. The name of the function comes from the fact that this
* is similar to the "old.*" columns available to update or delete triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-634614"></a>

## sqlite3changeset_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11317 · prototype

```
SQLITE_API int sqlite3changeset_new(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain new.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_UPDATE] or [SQLITE_INSERT]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* new row values stored as part of the UPDATE or INSERT change and
* returns SQLITE_OK. If the change is an UPDATE and does not include
* a new value for the requested column, *ppValue is set to NULL and
* SQLITE_OK returned. The name of the function comes from the fact that
* this is similar to the "new.*" columns available to update or delete
* triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-634615"></a>

## sqlite3changeset_conflict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11345 · prototype

```
SQLITE_API int sqlite3changeset_conflict(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

Комментарий исходника

```
* CAPI3REF: Obtain Conflicting Row Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function should only be used with iterator objects passed to a
* conflict-handler callback by [sqlite3changeset_apply()] with either
* [SQLITE_CHANGESET_DATA] or [SQLITE_CHANGESET_CONFLICT]. If this function
* is called on any other iterator, [SQLITE_MISUSE] is returned and *ppValue
* is set to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the
* "conflicting row" associated with the current conflict-handler callback
* and returns SQLITE_OK.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-634616"></a>

## sqlite3changeset_fk_conflicts

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11362 · prototype

```
SQLITE_API int sqlite3changeset_fk_conflicts(sqlite3_changeset_iter * pIter,int * pnOut)
```

Комментарий исходника

```
* CAPI3REF: Determine The Number Of Foreign Key Constraint Violations
* METHOD: sqlite3_changeset_iter
*
* This function may only be called with an iterator passed to an
* SQLITE_CHANGESET_FOREIGN_KEY conflict handler callback. In this case
* it sets the output variable to the total number of known foreign key
* violations in the destination database and returns SQLITE_OK.
*
* In all other cases this function returns SQLITE_MISUSE.
```

<a id="sym-634617"></a>

## sqlite3changeset_finalize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11398 · prototype

```
SQLITE_API int sqlite3changeset_finalize(sqlite3_changeset_iter * pIter)
```

Комментарий исходника

```
* CAPI3REF: Finalize A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function is used to finalize an iterator allocated with
* [sqlite3changeset_start()].
*
* This function should only be called on iterators created using the
* [sqlite3changeset_start()] function. If an application calls this
* function with an iterator passed to a conflict-handler by
* [sqlite3changeset_apply()], [SQLITE_MISUSE] is immediately returned and the
* call has no effect.
*
* If an error was encountered within a call to an sqlite3changeset_xxx()
* function (for example an [SQLITE_CORRUPT] in [sqlite3changeset_next()] or an
* [SQLITE_NOMEM] in [sqlite3changeset_new()]) then an error code corresponding
* to that error is returned by this function. Otherwise, SQLITE_OK is
* returned. This is to allow the following pattern (pseudo-code):
*
* <pre>
*   sqlite3changeset_start();
*   while( SQLITE_ROW==sqlite3changeset_next() ){
*     // Do something with change.
*   }
*   rc = sqlite3changeset_finalize();
*   if( rc!=SQLITE_OK ){
*     // An error has occurred
*   }
* </pre>
```

<a id="sym-634618"></a>

## sqlite3changeset_invert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11428 · prototype

```
SQLITE_API int sqlite3changeset_invert(int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Invert A Changeset
*
* This function is used to "invert" a changeset object. Applying an inverted
* changeset to a database reverses the effects of applying the uninverted
* changeset. Specifically:
*
* <ul>
*   <li> Each DELETE change is changed to an INSERT, and
*   <li> Each INSERT change is changed to a DELETE, and
*   <li> For each UPDATE change, the old.* and new.* values are exchanged.
* </ul>
*
* This function does not change the order in which changes appear within
* the changeset. It merely reverses the sense of each individual change.
*
* If successful, a pointer to a buffer containing the inverted changeset
* is stored in *ppOut, the size of the same buffer is stored in *pnOut, and
* SQLITE_OK is returned. If an error occurs, both *pnOut and *ppOut are
* zeroed and an SQLite error code returned.
*
* It is the responsibility of the caller to eventually call sqlite3_free()
* on the *ppOut pointer to free the buffer allocation following a successful
* call to this function.
*
* WARNING/TODO: This function currently assumes that the input is a valid
* changeset. If it is not, the results are undefined.
```

<a id="sym-634619"></a>

## sqlite3changeset_concat

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11459 · prototype

```
SQLITE_API int sqlite3changeset_concat(int nA,void * pA,int nB,void * pB,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Concatenate Two Changeset Objects
*
* This function is used to concatenate two changesets, A and B, into a
* single changeset. The result is a changeset equivalent to applying
* changeset A followed by changeset B.
*
* This function combines the two input changesets using an
* sqlite3_changegroup object. Calling it produces similar results as the
* following code fragment:
*
* <pre>
*   sqlite3_changegroup *pGrp;
*   rc = sqlite3_changegroup_new(&pGrp);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nA, pA);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nB, pB);
*   if( rc==SQLITE_OK ){
*     rc = sqlite3changegroup_output(pGrp, pnOut, ppOut);
*   }else{
*     *ppOut = 0;
*     *pnOut = 0;
*   }
* </pre>
*
* Refer to the sqlite3_changegroup documentation below for details.
```

<a id="sym-634620"></a>

## sqlite3changegroup_new

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11513 · prototype

```
SQLITE_API int sqlite3changegroup_new(sqlite3_changegroup ** pp)
```

Комментарий исходника

```
* CAPI3REF: Create A New Changegroup Object
* CONSTRUCTOR: sqlite3_changegroup
*
* An sqlite3_changegroup object is used to combine two or more changesets
* (or patchsets) into a single changeset (or patchset). A single changegroup
* object may combine changesets or patchsets, but not both. The output is
* always in the same format as the input.
*
* If successful, this function returns SQLITE_OK and populates (*pp) with
* a pointer to a new sqlite3_changegroup object before returning. The caller
* should eventually free the returned object using a call to
* sqlite3changegroup_delete(). If an error occurs, an SQLite error code
* (i.e. SQLITE_NOMEM) is returned and *pp is set to NULL.
*
* The usual usage pattern for an sqlite3_changegroup object is as follows:
*
* <ul>
*   <li> It is created using a call to sqlite3changegroup_new().
*
*   <li> Zero or more changesets (or patchsets) are added to the object
*        by calling sqlite3changegroup_add().
*
*   <li> The result of combining all input changesets together is obtained
*        by the application via a call to sqlite3changegroup_output().
*
*   <li> The object is deleted using a call to sqlite3changegroup_delete().
* </ul>
*
* Any number of calls to add() and output() may be made between the calls to
* new() and delete(), and in any order.
*
* As well as the regular sqlite3changegroup_add() and
* sqlite3changegroup_output() functions, also available are the streaming
* versions sqlite3changegroup_add_strm() and sqlite3changegroup_output_strm().
```

<a id="sym-634621"></a>

## sqlite3changegroup_add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11591 · prototype

```
SQLITE_API int sqlite3changegroup_add(sqlite3_changegroup *,int nData,void * pData)
```

Комментарий исходника

```
* CAPI3REF: Add A Changeset To A Changegroup
* METHOD: sqlite3_changegroup
*
* Add all changes within the changeset (or patchset) in buffer pData (size
* nData bytes) to the changegroup.
*
* If the buffer contains a patchset, then all prior calls to this function
* on the same changegroup object must also have specified patchsets. Or, if
* the buffer contains a changeset, so must have the earlier calls to this
* function. Otherwise, SQLITE_ERROR is returned and no changes are added
* to the changegroup.
*
* Rows within the changeset and changegroup are identified by the values in
* their PRIMARY KEY columns. A change in the changeset is considered to
* apply to the same row as a change already present in the changegroup if
* the two rows have the same primary key.
*
* Changes to rows that do not already appear in the changegroup are
* simply copied into it. Or, if both the new changeset and the changegroup
* contain changes that apply to a single row, the final contents of the
* changegroup depends on the type of each change, as follows:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th style="white-space:pre">Existing Change  </th>
*       <th style="white-space:pre">New Change       </th>
*       <th>Output Change
*   <tr><td>INSERT <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>INSERT <td>UPDATE <td>
*       The INSERT change remains in the changegroup. The values in the
*       INSERT change are modified as if the row was inserted by the
*       existing change and then updated according to the new change.
*   <tr><td>INSERT <td>DELETE <td>
*       The existing INSERT is removed from the changegroup. The DELETE is
*       not added.
*   <tr><td>UPDATE <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>UPDATE <td>UPDATE <td>
*       The existing UPDATE remains within the changegroup. It is amended
*       so that the accompanying values are as if the row was updated once
*       by the existing change and then again by the new change.
*   <tr><td>UPDATE <td>DELETE <td>
*       The existing UPDATE is replaced by the new DELETE within the
*       changegroup.
*   <tr><td>DELETE <td>INSERT <td>
*       If one or more of the column values in the row inserted by the
*       new change differ from those in the row deleted by the existing
*       change, the existing DELETE is replaced by an UPDATE within the
*       changegroup. Otherwise, if the inserted row is exactly the same
*       as the deleted row, the existing DELETE is simply discarded.
*   <tr><td>DELETE <td>UPDATE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>DELETE <td>DELETE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
* </table>
*
* If the new changeset contains changes to a table that is already present
* in the changegroup, then the number of columns and the position of the
* primary key columns for the table must be consistent. If this is not the
* case, this function fails with SQLITE_SCHEMA. If the input changeset
* appears to be corrupt and the corruption is detected, SQLITE_CORRUPT is
* returned. Or, if an out-of-memory condition occurs during processing, this
* function returns SQLITE_NOMEM. In all cases, if an error occurs the state
* of the final contents of the changegroup is undefined.
*
* If no error occurs, SQLITE_OK is returned.
```

<a id="sym-634622"></a>

## sqlite3changegroup_output

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11618 · prototype

```
SQLITE_API int sqlite3changegroup_output(sqlite3_changegroup *,int * pnData,void ** ppData)
```

Комментарий исходника

```
* CAPI3REF: Obtain A Composite Changeset From A Changegroup
* METHOD: sqlite3_changegroup
*
* Obtain a buffer containing a changeset (or patchset) representing the
* current contents of the changegroup. If the inputs to the changegroup
* were themselves changesets, the output is a changeset. Or, if the
* inputs were patchsets, the output is also a patchset.
*
* As with the output of the sqlite3session_changeset() and
* sqlite3session_patchset() functions, all changes related to a single
* table are grouped together in the output of this function. Tables appear
* in the same order as for the very first changeset added to the changegroup.
* If the second or subsequent changesets added to the changegroup contain
* changes for tables that do not appear in the first changeset, they are
* appended onto the end of the output changeset, again in the order in
* which they are first encountered.
*
* If an error occurs, an SQLite error code is returned and the output
* variables (*pnData) and (*ppData) are set to 0. Otherwise, SQLITE_OK
* is returned and the output variables are set to the size of and a
* pointer to the output buffer, respectively. In this case it is the
* responsibility of the caller to eventually free the buffer using a
* call to sqlite3_free().
```

<a id="sym-634623"></a>

## sqlite3changegroup_delete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11628 · prototype

```
SQLITE_API void sqlite3changegroup_delete(sqlite3_changegroup *)
```

Комментарий исходника

```
* CAPI3REF: Delete A Changegroup Object
* DESTRUCTOR: sqlite3_changegroup
```

<a id="sym-634624"></a>

## sqlite3changeset_apply

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11788 · prototype

```
SQLITE_API int sqlite3changeset_apply(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Apply A Changeset To A Database
*
* Apply a changeset or patchset to a database. These functions attempt to
* update the "main" database attached to handle db with the changes found in
* the changeset passed via the second and third arguments.
*
* The fourth argument (xFilter) passed to these functions is the "filter
* callback". If it is not NULL, then for each table affected by at least one
* change in the changeset, the filter callback is invoked with
* the table name as the second argument, and a copy of the context pointer
* passed as the sixth argument as the first. If the "filter callback"
* returns zero, then no attempt is made to apply any changes to the table.
* Otherwise, if the return value is non-zero or the xFilter argument to
* is NULL, all changes related to the table are attempted.
*
* For each table that is not excluded by the filter callback, this function
* tests that the target database contains a compatible table. A table is
* considered compatible if all of the following are true:
*
* <ul>
*   <li> The table has the same name as the name recorded in the
*        changeset, and
*   <li> The table has at least as many columns as recorded in the
*        changeset, and
*   <li> The table has primary key columns in the same position as
*        recorded in the changeset.
* </ul>
*
* If there is no compatible table, it is not an error, but none of the
* changes associated with the table are applied. A warning message is issued
* via the sqlite3_log() mechanism with the error code SQLITE_SCHEMA. At most
* one such warning is issued for each table in the changeset.
*
* For each change for which there is a compatible table, an attempt is made
* to modify the table contents according to the UPDATE, INSERT or DELETE
* change. If a change cannot be applied cleanly, the conflict handler
* function passed as the fifth argument to sqlite3changeset_apply() may be
* invoked. A description of exactly when the conflict handler is invoked for
* each type of change is below.
*
* Unlike the xFilter argument, xConflict may not be passed NULL. The results
* of passing anything other than a valid function pointer as the xConflict
* argument are undefined.
*
* Each time the conflict handler function is invoked, it must return one
* of [SQLITE_CHANGESET_OMIT], [SQLITE_CHANGESET_ABORT] or
* [SQLITE_CHANGESET_REPLACE]. SQLITE_CHANGESET_REPLACE may only be returned
* if the second argument passed to the conflict handler is either
* SQLITE_CHANGESET_DATA or SQLITE_CHANGESET_CONFLICT. If the conflict-handler
* returns an illegal value, any changes already made are rolled back and
* the call to sqlite3changeset_apply() returns SQLITE_MISUSE. Different
* actions are taken by sqlite3changeset_apply() depending on the value
* returned by each invocation of the conflict-handler function. Refer to
* the documentation for the three
* [SQLITE_CHANGESET_OMIT|available return values] for details.
*
* <dl>
* <dt>DELETE Changes<dd>
*   For each DELETE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all non-primary key columns also match the values stored in
*   the changeset the row is deleted from the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the non-primary key fields contains a value different from the original
*   row value stored in the changeset, the conflict-handler function is
*   invoked with [SQLITE_CHANGESET_DATA] as the second argument. If the
*   database table has more columns than are recorded in the changeset,
*   only the values of those non-primary key fields are compared against
*   the current database contents - any trailing database table columns
*   are ignored.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the DELETE operation is attempted, but SQLite returns SQLITE_CONSTRAINT
*   (which can only happen if a foreign key constraint is violated), the
*   conflict-handler function is invoked with [SQLITE_CHANGESET_CONSTRAINT]
*   passed as the second argument. This includes the case where the DELETE
*   operation is attempted because an earlier call to the conflict handler
*   function returned [SQLITE_CHANGESET_REPLACE].
*
* <dt>INSERT Changes<dd>
*   For each INSERT change, an attempt is made to insert the new row into
*   the database. If the changeset row contains fewer fields than the
*   database table, the trailing fields are populated with their default
*   values.
*
*   If the attempt to insert the row fails because the database already
*   contains a row with the same primary key values, the conflict handler
*   function is invoked with the second argument set to
*   [SQLITE_CHANGESET_CONFLICT].
*
*   If the attempt to insert the row fails because of some other constraint
*   violation (e.g. NOT NULL or UNIQUE), the conflict handler function is
*   invoked with the second argument set to [SQLITE_CHANGESET_CONSTRAINT].
*   This includes the case where the INSERT operation is re-attempted because
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
*
* <dt>UPDATE Changes<dd>
*   For each UPDATE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all modified non-primary key columns also match the values
*   stored in the changeset the row is updated within the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the modified non-primary key fields contains a value different from an
*   original row value stored in the changeset, the conflict-handler function
*   is invoked with [SQLITE_CHANGESET_DATA] as the second argument. Since
*   UPDATE changes only contain values for non-primary key fields that are
*   to be modified, only those fields need to match the original values to
*   avoid the SQLITE_CHANGESET_DATA conflict-handler callback.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the UPDATE operation is attempted, but SQLite returns
*   SQLITE_CONSTRAINT, the conflict-handler function is invoked with
*   [SQLITE_CHANGESET_CONSTRAINT] passed as the second argument.
*   This includes the case where the UPDATE operation is attempted after
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
* </dl>
*
* It is safe to execute SQL statements, including those that write to the
* table that the callback related to, from within the xConflict callback.
* This can be used to further customize the application's conflict
* resolution strategy.
*
* All changes made by these functions are enclosed in a savepoint transaction.
* If any other error (aside from a constraint failure when attempting to
* write to the target database) occurs, then the savepoint transaction is
* rolled back, restoring the target database to its original state, and an
* SQLite error code returned.
*
* If the output parameters (ppRebase) and (pnRebase) are non-NULL and
* the input is a changeset (not a patchset), then sqlite3changeset_apply_v2()
* may set (*ppRebase) to point to a "rebase" that may be used with the
* sqlite3_rebaser APIs buffer before returning. In this case (*pnRebase)
* is set to the size of the buffer in bytes. It is the responsibility of the
* caller to eventually free any such buffer using sqlite3_free(). The buffer
* is only allocated and populated if one or more conflicts were encountered
* while applying the patchset. See comments surrounding the sqlite3_rebaser
* APIs for further details.
*
* The behavior of sqlite3changeset_apply_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETAPPLY_NOSAVEPOINT | supported flags] as the 9th parameter.
*
* Note that the sqlite3changeset_apply_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-634625"></a>

## sqlite3changeset_apply_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 11803 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634626"></a>

## sqlite3rebaser_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12050 · prototype

```
SQLITE_API int sqlite3rebaser_create(sqlite3_rebaser ** ppNew)
```

Комментарий исходника

```
* CAPI3REF: Create a changeset rebaser object.
* EXPERIMENTAL
*
* Allocate a new changeset rebaser object. If successful, set (*ppNew) to
* point to the new object and return SQLITE_OK. Otherwise, if an error
* occurs, return an SQLite error code (e.g. SQLITE_NOMEM) and set (*ppNew)
* to NULL.
```

<a id="sym-634627"></a>

## sqlite3rebaser_configure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12061 · prototype

```
SQLITE_API int sqlite3rebaser_configure(sqlite3_rebaser *,int nRebase,const void * pRebase)
```

Комментарий исходника

```
* CAPI3REF: Configure a changeset rebaser object.
* EXPERIMENTAL
*
* Configure the changeset rebaser object to rebase changesets according
* to the conflict resolutions described by buffer pRebase (size nRebase
* bytes), which must have been obtained from a previous call to
* sqlite3changeset_apply_v2().
```

<a id="sym-634628"></a>

## sqlite3rebaser_rebase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12080 · prototype

```
SQLITE_API int sqlite3rebaser_rebase(sqlite3_rebaser *,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Rebase a changeset
* EXPERIMENTAL
*
* Argument pIn must point to a buffer containing a changeset nIn bytes
* in size. This function allocates and populates a buffer with a copy
* of the changeset rebased according to the configuration of the
* rebaser object passed as the first argument. If successful, (*ppOut)
* is set to point to the new buffer containing the rebased changeset and
* (*pnOut) to its size in bytes and SQLITE_OK returned. It is the
* responsibility of the caller to eventually free the new buffer using
* sqlite3_free(). Otherwise, if an error occurs, (*ppOut) and (*pnOut)
* are set to zero and an SQLite error code returned.
```

<a id="sym-634629"></a>

## sqlite3rebaser_delete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12094 · prototype

```
SQLITE_API void sqlite3rebaser_delete(sqlite3_rebaser * p)
```

Комментарий исходника

```
* CAPI3REF: Delete a changeset rebaser object.
* EXPERIMENTAL
*
* Delete the changeset rebaser object and all associated resources. There
* should be one call to this function for each successful invocation
* of sqlite3rebaser_create().
```

<a id="sym-634630"></a>

## sqlite3changeset_apply_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12186 · prototype

```
SQLITE_API int sqlite3changeset_apply_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Streaming Versions of API functions.
*
* The six streaming API xxx_strm() functions serve similar purposes to the
* corresponding non-streaming API functions:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th>Streaming function<th>Non-streaming equivalent</th>
*   <tr><td>sqlite3changeset_apply_strm<td>[sqlite3changeset_apply]
*   <tr><td>sqlite3changeset_apply_strm_v2<td>[sqlite3changeset_apply_v2]
*   <tr><td>sqlite3changeset_concat_strm<td>[sqlite3changeset_concat]
*   <tr><td>sqlite3changeset_invert_strm<td>[sqlite3changeset_invert]
*   <tr><td>sqlite3changeset_start_strm<td>[sqlite3changeset_start]
*   <tr><td>sqlite3session_changeset_strm<td>[sqlite3session_changeset]
*   <tr><td>sqlite3session_patchset_strm<td>[sqlite3session_patchset]
* </table>
*
* Non-streaming functions that accept changesets (or patchsets) as input
* require that the entire changeset be stored in a single buffer in memory.
* Similarly, those that return a changeset or patchset do so by returning
* a pointer to a single large buffer allocated using sqlite3_malloc().
* Normally this is convenient. However, if an application running in a
* low-memory environment is required to handle very large changesets, the
* large contiguous memory allocations required can become onerous.
*
* In order to avoid this problem, instead of a single large buffer, input
* is passed to a streaming API functions by way of a callback function that
* the sessions module invokes to incrementally request input data as it is
* required. In all cases, a pair of API function parameters such as
*
*  <pre>
*  &nbsp;     int nChangeset,
*  &nbsp;     void *pChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xInput)(void *pIn, void *pData, int *pnData),
*  &nbsp;     void *pIn,
*  </pre>
*
* Each time the xInput callback is invoked by the sessions module, the first
* argument passed is a copy of the supplied pIn context pointer. The second
* argument, pData, points to a buffer (*pnData) bytes in size. Assuming no
* error occurs the xInput method should copy up to (*pnData) bytes of data
* into the buffer and set (*pnData) to the actual number of bytes copied
* before returning SQLITE_OK. If the input is completely exhausted, (*pnData)
* should be set to zero to indicate this. Or, if an error occurs, an SQLite
* error code should be returned. In all cases, if an xInput callback returns
* an error, all processing is abandoned and the streaming API function
* returns a copy of the error code to the caller.
*
* In the case of sqlite3changeset_start_strm(), the xInput callback may be
* invoked by the sessions module at any point during the lifetime of the
* iterator. If such an xInput callback returns an error, the iterator enters
* an error state, whereby all subsequent calls to iterator functions
* immediately fail with the same error code as returned by xInput.
*
* Similarly, streaming API functions that return changesets (or patchsets)
* return them in chunks by way of a callback function instead of via a
* pointer to a single large buffer. In this case, a pair of parameters such
* as:
*
*  <pre>
*  &nbsp;     int *pnChangeset,
*  &nbsp;     void **ppChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xOutput)(void *pOut, const void *pData, int nData),
*  &nbsp;     void *pOut
*  </pre>
*
* The xOutput callback is invoked zero or more times to return data to
* the application. The first parameter passed to each call is a copy of the
* pOut pointer supplied by the application. The second parameter, pData,
* points to a buffer nData bytes in size containing the chunk of output
* data being returned. If the xOutput callback successfully processes the
* supplied data, it should return SQLITE_OK to indicate success. Otherwise,
* it should return some other SQLite error code. In this case processing
* is immediately abandoned and the streaming API function returns a copy
* of the xOutput error code to the application.
*
* The sessions module never invokes an xOutput callback with the third
* parameter set to a value less than or equal to zero. Other than this,
* no guarantees are made as to the size of the chunks of data returned.
```

<a id="sym-634631"></a>

## sqlite3changeset_apply_v2_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12201 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634632"></a>

## sqlite3changeset_concat_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12218 · prototype

```
SQLITE_API int sqlite3changeset_concat_strm(int (* xInputA)(void * pIn,void * pData,int * pnData),void * pInA,int (* xInputB)(void * pIn,void * pData,int * pnData),void * pInB,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634633"></a>

## sqlite3changeset_invert_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12226 · prototype

```
SQLITE_API int sqlite3changeset_invert_strm(int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634634"></a>

## sqlite3changeset_start_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12232 · prototype

```
SQLITE_API int sqlite3changeset_start_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-634635"></a>

## sqlite3changeset_start_v2_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12237 · prototype

```
SQLITE_API int sqlite3changeset_start_v2_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-634636"></a>

## sqlite3session_changeset_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12243 · prototype

```
SQLITE_API int sqlite3session_changeset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634637"></a>

## sqlite3session_patchset_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12248 · prototype

```
SQLITE_API int sqlite3session_patchset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634638"></a>

## sqlite3changegroup_add_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12253 · prototype

```
SQLITE_API int sqlite3changegroup_add_strm(sqlite3_changegroup *,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-634639"></a>

## sqlite3changegroup_output_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12257 · prototype

```
SQLITE_API int sqlite3changegroup_output_strm(sqlite3_changegroup *,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634640"></a>

## sqlite3rebaser_rebase_strm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12261 · prototype

```
SQLITE_API int sqlite3rebaser_rebase_strm(sqlite3_rebaser * pRebaser,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-634641"></a>

## sqlite3session_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-windows/include/sqlite3.h, строка 12302 · prototype

```
SQLITE_API int sqlite3session_config(int op,void * pArg)
```

Комментарий исходника

```
* CAPI3REF: Configure global parameters
*
* The sqlite3session_config() interface is used to make global configuration
* changes to the sessions module in order to tune it to the specific needs
* of the application.
*
* The sqlite3session_config() interface is not threadsafe. If it is invoked
* while any other thread is inside any other sessions method then the
* results are undefined. Furthermore, if it is invoked after any sessions
* related objects have been created, the results are also undefined.
*
* The first argument to the sqlite3session_config() function must be one
* of the SQLITE_SESSION_CONFIG_XXX constants defined below. The
* interpretation of the (void*) value passed as the second parameter and
* the effect of calling this function depends on the value of the first
* parameter.
*
* <dl>
* <dt>SQLITE_SESSION_CONFIG_STRMSIZE<dd>
*    By default, the sessions module streaming interfaces attempt to input
*    and output data in approximately 1 KiB chunks. This operand may be used
*    to set and query the value of this configuration setting. The pointer
*    passed as the second argument must point to a value of type (int).
*    If this value is greater than 0, it is used as the new streaming data
*    chunk size for both input and output. Before returning, the (int) value
*    pointed to by pArg is set to the final value of the streaming interface
*    chunk size.
* </dl>
*
* This function returns SQLITE_OK if successful, or an SQLite error code
* otherwise.
```

<a id="sym-634642"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-634643"></a>

## UGeometryCache::PreSave

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 28 · prototype

```
UE_API void UGeometryCache::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0636.md#sym-635039)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-634644"></a>

## UGeometryCache::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 29 · prototype

```
UE_API void UGeometryCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0636.md#sym-635040)

<a id="sym-634645"></a>

## UGeometryCache::PostInitProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 30 · prototype

```
UE_API void UGeometryCache::PostInitProperties()
```

[Разбор связанной реализации](symbols-0636.md#sym-635038)

<a id="sym-634646"></a>

## UGeometryCache::GetDesc

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 31 · prototype

```
UE_API FString UGeometryCache::GetDesc()
```

[Разбор связанной реализации](symbols-0636.md#sym-635042)

<a id="sym-634647"></a>

## UGeometryCache::GetAssetRegistryTags

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 32 · prototype

```
UE_API void UGeometryCache::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635044)

<a id="sym-634648"></a>

## UGeometryCache::GetAssetRegistryTags

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 34 · prototype

```
UE_API void UGeometryCache::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635043)

<a id="sym-634649"></a>

## UGeometryCache::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 35 · prototype

```
UE_API void UGeometryCache::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635045)

<a id="sym-634650"></a>

## UGeometryCache::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 37 · prototype

```
UE_API void UGeometryCache::BeginDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635046)

<a id="sym-634651"></a>

## UGeometryCache::IsReadyForFinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 38 · prototype

```
UE_API bool UGeometryCache::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635048)

<a id="sym-634652"></a>

## UGeometryCache::PreEditChange

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 40 · prototype

```
UE_API void UGeometryCache::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0636.md#sym-635049)

<a id="sym-634653"></a>

## UGeometryCache::AddTrack

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 50 · prototype

```
UE_API void UGeometryCache::AddTrack(UGeometryCacheTrack * Track)
```

[Разбор связанной реализации](symbols-0636.md#sym-635050)

Комментарий исходника

```
AddTrack

@param Track - GeometryCacheTrack instance that is a part of the GeometryCacheAsset
@return void
```

<a id="sym-634654"></a>

## UGeometryCache::ClearForReimporting

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 53 · prototype

```
UE_API void UGeometryCache::ClearForReimporting()
```

[Разбор связанной реализации](symbols-0636.md#sym-635047)

Комментарий исходника

```
Clears all stored data so the reimporting step can fill the instance again
```

<a id="sym-634655"></a>

## UGeometryCache::SetFrameStartEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 75 · prototype

```
UE_API void UGeometryCache::SetFrameStartEnd(int32 InStartFrame,int32 InEndFrame)
```

[Разбор связанной реализации](symbols-0636.md#sym-635051)

Комментарий исходника

```
Set the start and end frames for the GeometryCache
```

<a id="sym-634656"></a>

## UGeometryCache::GetStartFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 78 · prototype

```
UE_API int32 UGeometryCache::GetStartFrame() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635052)

Комментарий исходника

```
Get the start frame
```

<a id="sym-634657"></a>

## UGeometryCache::GetEndFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 81 · prototype

```
UE_API int32 UGeometryCache::GetEndFrame() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635053)

Комментарий исходника

```
Get the end frame
```

<a id="sym-634658"></a>

## UGeometryCache::CalculateDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 84 · prototype

```
UE_API float UGeometryCache::CalculateDuration() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635054)

Комментарий исходника

```
Calculate it's duration
```

<a id="sym-634659"></a>

## UGeometryCache::GetFrameAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 87 · prototype

```
UE_API int32 UGeometryCache::GetFrameAtTime(const float Time) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635055)

Комментарий исходника

```
Get the Frame at the Specified Time
```

<a id="sym-634660"></a>

## UGeometryCache::GetMeshDataAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 90 · prototype

```
UE_API void UGeometryCache::GetMeshDataAtTime(float Time,TArray<FGeometryCacheMeshData> & OutMeshData) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635056)

Комментарий исходника

```
Get the mesh data at the specified time
```

<a id="sym-634661"></a>

## UGeometryCache::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 93 · prototype

```
UE_API FString UGeometryCache::GetHash() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635057)

Комментарий исходника

```
Get the hash of the meshes data of the GeometryCache
```

<a id="sym-634662"></a>

## UGeometryCache::AddAssetUserData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 101 · prototype

```
UE_API void UGeometryCache::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635059)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-634663"></a>

## UGeometryCache::RemoveUserDataOfClass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 102 · prototype

```
UE_API void UGeometryCache::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0636.md#sym-635061)

<a id="sym-634664"></a>

## UGeometryCache::GetAssetUserDataOfClass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 103 · prototype

```
UE_API UAssetUserData * UGeometryCache::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-0636.md#sym-635060)

<a id="sym-634665"></a>

## UGeometryCache::GetAssetUserDataArray

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 104 · prototype

```
UE_API const TArray<UAssetUserData * > * UGeometryCache::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635062)

<a id="sym-634666"></a>

## UGeometryCache::DECLARE_DELEGATE_OneParam

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCache.h, строка 107 · prototype

```
UGeometryCache::DECLARE_DELEGATE_OneParam(FOnPreSave,UGeometryCache *)
```

Явное объявление · строки 107–107

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreSave,UGeometryCache *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-634667"></a>

## AGeometryCacheActor::GetReferencedContentObjects

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheActor.h, строка 20 · prototype

```
UE_API bool AGeometryCacheActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635065)

<a id="sym-634668"></a>

## AGeometryCacheActor::GetGeometryCacheComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheActor.h, строка 29 · prototype

```
UE_API UGeometryCacheComponent * AGeometryCacheActor::GetGeometryCacheComponent() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635064)

Комментарий исходника

```
Returns GeometryCacheComponent subobject *
```

<a id="sym-634669"></a>

## FStreamedGeometryCacheChunk::FStreamedGeometryCacheChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 24 · prototype

```
FStreamedGeometryCacheChunk::FStreamedGeometryCacheChunk()
```

[Разбор связанной реализации](symbols-0636.md#sym-635066)

<a id="sym-634670"></a>

## FStreamedGeometryCacheChunk::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 41 · prototype

```
void FStreamedGeometryCacheChunk::Serialize(FArchive & Ar,UObject * Owner,int32 ChunkIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635067)

Комментарий исходника

```
Serialization.
```

<a id="sym-634671"></a>

## FStreamedGeometryCacheChunk::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 43 · prototype

```
void FStreamedGeometryCacheChunk::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635068)

<a id="sym-634672"></a>

## FGeometryCacheCodecDecodeArguments::FGeometryCacheCodecDecodeArguments

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 51 · function

```
FGeometryCacheCodecDecodeArguments::FGeometryCacheCodecDecodeArguments(FGeometryCacheTrackStreamableRenderResource & SetTrack,TArray<FStreamedGeometryCacheChunk> & SetChunks,uint32 SetFrameIdentifier,FGeometryCacheMeshData & SetOutMeshData)
```

AST · строки 51–60

```
52 Инициализирует — : Track(SetTrack), Chunks(SetChunks), FrameIdentifier(SetFrameIdentifier), OutMeshData(SetOutMeshData)
58 Вызывает checkf(static_cast<float>(FrameIdentifier) >= Chunks[0].FirstFrame, TEXT("Requested frame not in the range of the provided chunks, or chunks are not properly ordered"))
59 Вызывает checkf(static_cast<float>(FrameIdentifier) <= Chunks.Last().LastFrame, TEXT("Requested frame not in the range of the provided chunks, or chunks are not properly ordered"))
```

<a id="sym-634673"></a>

## FGeometryCacheCodecRenderStateBase::FGeometryCacheCodecRenderStateBase

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 78 · function

```
FGeometryCacheCodecRenderStateBase::FGeometryCacheCodecRenderStateBase(const TArray<int32> & SetTopologyRanges)
```

AST · строки 78–81

```
78 Инициализирует — : TopologyRanges(SetTopologyRanges)
80 Вызывает check(IsInGameThread())
```

<a id="sym-634674"></a>

## FGeometryCacheCodecRenderStateBase::~FGeometryCacheCodecRenderStateBase

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 86 · function

```
FGeometryCacheCodecRenderStateBase::~FGeometryCacheCodecRenderStateBase()
```

AST · строки 86–86

```
86 Вызывает check(IsInRenderingThread())
```

<a id="sym-634675"></a>

## FGeometryCacheCodecRenderStateBase::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 91 · function

```
void FGeometryCacheCodecRenderStateBase::InitRHI(FRHICommandListBase &)
```

Границы Ctags · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-634676"></a>

## FGeometryCacheCodecRenderStateBase::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 93 · function

```
bool FGeometryCacheCodecRenderStateBase::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-634677"></a>

## FGeometryCacheCodecRenderStateBase::IsTopologyCompatible

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 95 · prototype

```
bool FGeometryCacheCodecRenderStateBase::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

[Разбор связанной реализации](symbols-0636.md#sym-635073)

<a id="sym-634678"></a>

## FGeometryCacheCodecEncodeArguments::FGeometryCacheCodecEncodeArguments

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 103 · function

```
FGeometryCacheCodecEncodeArguments::FGeometryCacheCodecEncodeArguments(const FGeometryCacheMeshData & SetMeshData,float SetSampleTime,bool bSetSameTopologyAsPrevious)
```

AST · строки 103–107

```
104 Инициализирует — : MeshData(SetMeshData), SampleTime(SetSampleTime), bSameTopologyAsPrevious(bSetSameTopologyAsPrevious)
107 Пустое тело функции.
```

<a id="sym-634679"></a>

## UGeometryCacheCodecBase::~UGeometryCacheCodecBase

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 121 · prototype

```
UGeometryCacheCodecBase::~UGeometryCacheCodecBase()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-634680"></a>

## UGeometryCacheCodecBase::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 123 · function

```
bool UGeometryCacheCodecBase::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-634681"></a>

## UGeometryCacheCodecBase::DecodeBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 124 · function

```
bool UGeometryCacheCodecBase::DecodeBuffer(const uint8 * Buffer,uint32 BufferSize,FGeometryCacheMeshData & OutMeshData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-634682"></a>

## UGeometryCacheCodecBase::CreateRenderState

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 127 · function

```
FGeometryCacheCodecRenderStateBase * UGeometryCacheCodecBase::CreateRenderState()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 127–127

```
127 Возвращает nullptr
```

<a id="sym-634683"></a>

## UGeometryCacheCodecBase::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 131 · prototype

```
UE_API void UGeometryCacheCodecBase::BeginCoding(TArray<FStreamedGeometryCacheChunk> & AppendChunksTo)
```

[Разбор связанной реализации](symbols-0636.md#sym-635070)

<a id="sym-634684"></a>

## UGeometryCacheCodecBase::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 132 · function

```
void UGeometryCacheCodecBase::EndCoding()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-634685"></a>

## UGeometryCacheCodecBase::CodeFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 133 · prototype

```
UE_API void UGeometryCacheCodecBase::CodeFrame(const FGeometryCacheCodecEncodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635071)

<a id="sym-634686"></a>

## UGeometryCacheCodecBase::GetEncoderFrameNumer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 134 · function

```
int32 UGeometryCacheCodecBase::GetEncoderFrameNumer()
```

AST · строки 134–134

```
134 Возвращает EncoderBaseData.FrameId
```

<a id="sym-634687"></a>

## UGeometryCacheCodecBase::IsSameTopology

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 137 · prototype

```
UE_API bool UGeometryCacheCodecBase::IsSameTopology(const TArray<int32> & TopologyRanges,int32 FrameA,int32 FrameB)
```

[Разбор связанной реализации](symbols-0636.md#sym-635072)

<a id="sym-634688"></a>

## UGeometryCacheCodecBase::IsSameTopology

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecBase.h, строка 138 · function

```
bool UGeometryCacheCodecBase::IsSameTopology(int32 FrameA,int32 FrameB)
```

Возвращает результат IsSameTopology с аргументами TopologyRanges, FrameA, FrameB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает IsSameTopology(TopologyRanges, FrameA, FrameB)
```

<a id="sym-634689"></a>

## FGeometryCacheCodecRenderStateRaw::FGeometryCacheCodecRenderStateRaw

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 14 · function

```
FGeometryCacheCodecRenderStateRaw::FGeometryCacheCodecRenderStateRaw(const TArray<int32> & SetTopologyRanges)
```

AST · строки 14–14

```
14 Инициализирует — : FGeometryCacheCodecRenderStateBase(SetTopologyRanges)
14 Пустое тело функции.
```

<a id="sym-634690"></a>

## FGeometryCacheCodecRenderStateRaw::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 15 · prototype

```
bool FGeometryCacheCodecRenderStateRaw::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635080)

<a id="sym-634691"></a>

## UGeometryCacheCodecRaw::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 23 · prototype

```
UE_API bool UGeometryCacheCodecRaw::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635076)

<a id="sym-634692"></a>

## UGeometryCacheCodecRaw::CreateRenderState

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 24 · prototype

```
UE_API FGeometryCacheCodecRenderStateBase * UGeometryCacheCodecRaw::CreateRenderState()
```

[Разбор связанной реализации](symbols-0636.md#sym-635075)

<a id="sym-634693"></a>

## UGeometryCacheCodecRaw::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 27 · prototype

```
UE_API void UGeometryCacheCodecRaw::BeginCoding(TArray<FStreamedGeometryCacheChunk> & AppendChunksTo)
```

[Разбор связанной реализации](symbols-0636.md#sym-635077)

<a id="sym-634694"></a>

## UGeometryCacheCodecRaw::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 28 · prototype

```
UE_API void UGeometryCacheCodecRaw::EndCoding()
```

[Разбор связанной реализации](symbols-0636.md#sym-635078)

<a id="sym-634695"></a>

## UGeometryCacheCodecRaw::CodeFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecRaw.h, строка 29 · prototype

```
UE_API void UGeometryCacheCodecRaw::CodeFrame(const FGeometryCacheCodecEncodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635079)

<a id="sym-634696"></a>

## FGeometryCacheCodecRenderStateV1::FGeometryCacheCodecRenderStateV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 16 · prototype

```
FGeometryCacheCodecRenderStateV1::FGeometryCacheCodecRenderStateV1(const TArray<int32> & SetTopologyRanges)
```

[Разбор связанной реализации](symbols-0636.md#sym-635090)

<a id="sym-634697"></a>

## FGeometryCacheCodecRenderStateV1::~FGeometryCacheCodecRenderStateV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 17 · prototype

```
FGeometryCacheCodecRenderStateV1::~FGeometryCacheCodecRenderStateV1()
```

[Разбор связанной реализации](symbols-0636.md#sym-635091)

<a id="sym-634698"></a>

## FGeometryCacheCodecRenderStateV1::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 19 · prototype

```
bool FGeometryCacheCodecRenderStateV1::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635092)

<a id="sym-634699"></a>

## UGeometryCacheCodecV1::~UGeometryCacheCodecV1

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 27 · prototype

```
UE_API UGeometryCacheCodecV1::~UGeometryCacheCodecV1()
```

[Разбор связанной реализации](symbols-0636.md#sym-635084)

<a id="sym-634700"></a>

## UGeometryCacheCodecV1::DecodeSingleFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 29 · prototype

```
UE_API bool UGeometryCacheCodecV1::DecodeSingleFrame(FGeometryCacheCodecDecodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635085)

<a id="sym-634701"></a>

## UGeometryCacheCodecV1::DecodeBuffer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 30 · prototype

```
UE_API bool UGeometryCacheCodecV1::DecodeBuffer(const uint8 * Buffer,uint32 BufferSize,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635086)

<a id="sym-634702"></a>

## UGeometryCacheCodecV1::CreateRenderState

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 31 · prototype

```
UE_API FGeometryCacheCodecRenderStateBase * UGeometryCacheCodecV1::CreateRenderState()
```

[Разбор связанной реализации](symbols-0636.md#sym-635082)

<a id="sym-634703"></a>

## UGeometryCacheCodecV1::InitializeEncoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 34 · prototype

```
UE_API void UGeometryCacheCodecV1::InitializeEncoder(float InVertexQuantizationPrecision,int32 InUVQuantizationBitRange)
```

[Разбор связанной реализации](symbols-0636.md#sym-635083)

<a id="sym-634704"></a>

## UGeometryCacheCodecV1::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 35 · prototype

```
UE_API void UGeometryCacheCodecV1::BeginCoding(TArray<FStreamedGeometryCacheChunk> & AppendChunksTo)
```

[Разбор связанной реализации](symbols-0636.md#sym-635087)

<a id="sym-634705"></a>

## UGeometryCacheCodecV1::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 36 · prototype

```
UE_API void UGeometryCacheCodecV1::EndCoding()
```

[Разбор связанной реализации](symbols-0636.md#sym-635088)

<a id="sym-634706"></a>

## UGeometryCacheCodecV1::CodeFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheCodecV1.h, строка 37 · prototype

```
UE_API void UGeometryCacheCodecV1::CodeFrame(const FGeometryCacheCodecEncodeArguments & Args)
```

[Разбор связанной реализации](symbols-0636.md#sym-635089)

<a id="sym-634707"></a>

## FTrackRenderData::FTrackRenderData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 20 · function

```
GENERATED_USTRUCT_BODY () FTrackRenderData::FTrackRenderData()
```

AST · строки 20–20

```
20 Инициализирует — : Matrix(FMatrix::Identity), BoundingBox(EForceInit::ForceInitToZero), MatrixSampleIndex(INDEX_NONE), BoundsSampleIndex(INDEX_NONE)
20 Пустое тело функции.
```

<a id="sym-634708"></a>

## UGeometryCacheComponent::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 45 · prototype

```
UE_API void UGeometryCacheComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635094)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-634709"></a>

## UGeometryCacheComponent::FinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 46 · prototype

```
UE_API void UGeometryCacheComponent::FinishDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635095)

<a id="sym-634710"></a>

## UGeometryCacheComponent::PostLoad

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 47 · prototype

```
UE_API void UGeometryCacheComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0636.md#sym-635096)

<a id="sym-634711"></a>

## UGeometryCacheComponent::PreEditUndo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 49 · prototype

```
UE_API void UGeometryCacheComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-0636.md#sym-635160)

<a id="sym-634712"></a>

## UGeometryCacheComponent::PostEditUndo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 50 · prototype

```
UE_API void UGeometryCacheComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0636.md#sym-635161)

<a id="sym-634713"></a>

## UGeometryCacheComponent::PostEditChangeProperty

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 51 · prototype

```
UE_API void UGeometryCacheComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635114)

<a id="sym-634714"></a>

## UGeometryCacheComponent::OnRegister

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 56 · prototype

```
UE_API void UGeometryCacheComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0636.md#sym-635097)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-634715"></a>

## UGeometryCacheComponent::OnUnregister

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 57 · prototype

```
UE_API void UGeometryCacheComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0636.md#sym-635103)

<a id="sym-634716"></a>

## UGeometryCacheComponent::TickComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 58 · prototype

```
UE_API void UGeometryCacheComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0636.md#sym-635104)

<a id="sym-634717"></a>

## UGeometryCacheComponent::CalcBounds

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 62 · prototype

```
UE_API FBoxSphereBounds UGeometryCacheComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635110)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-634718"></a>

## UGeometryCacheComponent::UpdateLocalBounds

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 64 · prototype

```
UE_API void UGeometryCacheComponent::UpdateLocalBounds()
```

[Разбор связанной реализации](symbols-0636.md#sym-635111)

Комментарий исходника

```
Update LocalBounds member from the local box of each section
```

<a id="sym-634719"></a>

## UGeometryCacheComponent::CreateSceneProxy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 68 · prototype

```
UE_API FPrimitiveSceneProxy * UGeometryCacheComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635113)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-634720"></a>

## UGeometryCacheComponent::CollectPSOPrecacheData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 69 · prototype

```
UE_API void UGeometryCacheComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0636.md#sym-635112)

<a id="sym-634721"></a>

## UGeometryCacheComponent::GetNumMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 73 · prototype

```
UE_API int32 UGeometryCacheComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635115)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-634722"></a>

## UGeometryCacheComponent::GetMaterial

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 74 · prototype

```
UE_API UMaterialInterface * UGeometryCacheComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635116)

<a id="sym-634723"></a>

## UGeometryCacheComponent::GetMaterialIndex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 75 · prototype

```
UE_API int32 UGeometryCacheComponent::GetMaterialIndex(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635117)

<a id="sym-634724"></a>

## UGeometryCacheComponent::GetMaterialSlotNames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 76 · prototype

```
UE_API TArray<FName> UGeometryCacheComponent::GetMaterialSlotNames() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635118)

<a id="sym-634725"></a>

## UGeometryCacheComponent::IsMaterialSlotNameValid

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 77 · prototype

```
UE_API bool UGeometryCacheComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635119)

<a id="sym-634726"></a>

## UGeometryCacheComponent::OnObjectReimported

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 85 · prototype

```
UE_API void UGeometryCacheComponent::OnObjectReimported(UGeometryCache * ImportedGeometryCache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635122)

Комментарий исходника

```
OnObjectReimported, Callback function to refresh section data and update scene proxy.

@param ImportedGeometryCache
```

<a id="sym-634727"></a>

## UGeometryCacheComponent::Play

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 90 · prototype

```
UE_API void UGeometryCacheComponent::Play()
```

[Разбор связанной реализации](symbols-0636.md#sym-635123)

Комментарий исходника

```
Start playback of GeometryCache
```

<a id="sym-634728"></a>

## UGeometryCacheComponent::PlayFromStart

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 94 · prototype

```
UE_API void UGeometryCacheComponent::PlayFromStart()
```

[Разбор связанной реализации](symbols-0636.md#sym-635124)

Комментарий исходника

```
Start playback of GeometryCache from the start
```

<a id="sym-634729"></a>

## UGeometryCacheComponent::PlayReversed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 98 · prototype

```
UE_API void UGeometryCacheComponent::PlayReversed()
```

[Разбор связанной реализации](symbols-0636.md#sym-635148)

Комментарий исходника

```
Start playback of GeometryCache in reverse
```

<a id="sym-634730"></a>

## UGeometryCacheComponent::PlayReversedFromEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 102 · prototype

```
UE_API void UGeometryCacheComponent::PlayReversedFromEnd()
```

[Разбор связанной реализации](symbols-0636.md#sym-635147)

Комментарий исходника

```
Start playback of GeometryCache from the end and play in reverse
```

<a id="sym-634731"></a>

## UGeometryCacheComponent::Pause

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 106 · prototype

```
UE_API void UGeometryCacheComponent::Pause()
```

[Разбор связанной реализации](symbols-0636.md#sym-635125)

Комментарий исходника

```
Pause playback of GeometryCache
```

<a id="sym-634732"></a>

## UGeometryCacheComponent::Stop

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 110 · prototype

```
UE_API void UGeometryCacheComponent::Stop()
```

[Разбор связанной реализации](symbols-0636.md#sym-635126)

Комментарий исходника

```
Stop playback of GeometryCache
```

<a id="sym-634733"></a>

## UGeometryCacheComponent::IsPlaying

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 114 · prototype

```
UE_API bool UGeometryCacheComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635127)

Комментарий исходника

```
Get whether this GeometryCache is playing or not.
```

<a id="sym-634734"></a>

## UGeometryCacheComponent::IsPlayingReversed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 118 · prototype

```
UE_API bool UGeometryCacheComponent::IsPlayingReversed() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635134)

Комментарий исходника

```
Get whether this GeometryCache is playing in reverse or not.
```

<a id="sym-634735"></a>

## UGeometryCacheComponent::IsLooping

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 122 · prototype

```
UE_API bool UGeometryCacheComponent::IsLooping() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635128)

Комментарий исходника

```
Get whether this GeometryCache is looping or not.
```

<a id="sym-634736"></a>

## UGeometryCacheComponent::SetLooping

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 126 · prototype

```
UE_API void UGeometryCacheComponent::SetLooping(const bool bNewLooping)
```

[Разбор связанной реализации](symbols-0636.md#sym-635129)

Комментарий исходника

```
Set whether this GeometryCache is looping or not.
```

<a id="sym-634737"></a>

## UGeometryCacheComponent::IsInterpolatingFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 130 · prototype

```
UE_API bool UGeometryCacheComponent::IsInterpolatingFrames() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635130)

Комментарий исходника

```
Get whether this GeometryCache is interpolating frames.
```

<a id="sym-634738"></a>

## UGeometryCacheComponent::SetInterpolateFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 134 · prototype

```
UE_API void UGeometryCacheComponent::SetInterpolateFrames(const bool bNewInterpolating)
```

[Разбор связанной реализации](symbols-0636.md#sym-635131)

Комментарий исходника

```
Set whether this GeometryCache is interpolating frames.
```

<a id="sym-634739"></a>

## UGeometryCacheComponent::IsExtrapolatingFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 138 · prototype

```
UE_API bool UGeometryCacheComponent::IsExtrapolatingFrames() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635132)

Комментарий исходника

```
Get whether this GeometryCache is extrapolating frames.
```

<a id="sym-634740"></a>

## UGeometryCacheComponent::SetExtrapolateFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 142 · prototype

```
UE_API void UGeometryCacheComponent::SetExtrapolateFrames(const bool bNewExtrapolating)
```

[Разбор связанной реализации](symbols-0636.md#sym-635133)

Комментарий исходника

```
Set whether this GeometryCache is extrapolating frames.
```

<a id="sym-634741"></a>

## UGeometryCacheComponent::GetPlaybackSpeed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 146 · prototype

```
UE_API float UGeometryCacheComponent::GetPlaybackSpeed() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635135)

Комментарий исходника

```
Get current playback speed for GeometryCache.
```

<a id="sym-634742"></a>

## UGeometryCacheComponent::SetPlaybackSpeed

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 150 · prototype

```
UE_API void UGeometryCacheComponent::SetPlaybackSpeed(const float NewPlaybackSpeed)
```

[Разбор связанной реализации](symbols-0636.md#sym-635136)

Комментарий исходника

```
Set new playback speed for GeometryCache.
```

<a id="sym-634743"></a>

## UGeometryCacheComponent::GetMotionVectorScale

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 154 · prototype

```
UE_API float UGeometryCacheComponent::GetMotionVectorScale() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635137)

Комментарий исходника

```
Get the motion vector scale.
```

<a id="sym-634744"></a>

## UGeometryCacheComponent::SetMotionVectorScale

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 158 · prototype

```
UE_API void UGeometryCacheComponent::SetMotionVectorScale(const float NewMotionVectorScale)
```

[Разбор связанной реализации](symbols-0636.md#sym-635138)

Комментарий исходника

```
Set new motion vector scale.
```

<a id="sym-634745"></a>

## UGeometryCacheComponent::SetGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 162 · prototype

```
UE_API bool UGeometryCacheComponent::SetGeometryCache(UGeometryCache * NewGeomCache)
```

[Разбор связанной реализации](symbols-0636.md#sym-635139)

Комментарий исходника

```
Change the Geometry Cache used by this instance.
```

<a id="sym-634746"></a>

## UGeometryCacheComponent::GetGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 167 · prototype

```
UE_API UGeometryCache * UGeometryCacheComponent::GetGeometryCache() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635140)

Комментарий исходника

```
Getter for Geometry cache instance referred by the component
Note: This getter is not exposed to blueprints as you can use the readonly Uproperty for that
```

<a id="sym-634747"></a>

## UGeometryCacheComponent::GetStartTimeOffset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 171 · prototype

```
UE_API float UGeometryCacheComponent::GetStartTimeOffset() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635141)

Комментарий исходника

```
Get current start time offset for GeometryCache.
```

<a id="sym-634748"></a>

## UGeometryCacheComponent::SetStartTimeOffset

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 175 · prototype

```
UE_API void UGeometryCacheComponent::SetStartTimeOffset(const float NewStartTimeOffset)
```

[Разбор связанной реализации](symbols-0636.md#sym-635142)

Комментарий исходника

```
Set current start time offset for GeometryCache.
```

<a id="sym-634749"></a>

## UGeometryCacheComponent::GetAnimationTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 179 · prototype

```
UE_API float UGeometryCacheComponent::GetAnimationTime() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635143)

Комментарий исходника

```
Get the current animation time for GeometryCache. Includes the influence of elapsed time and SetStartTimeOffset
```

<a id="sym-634750"></a>

## UGeometryCacheComponent::GetElapsedTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 183 · prototype

```
UE_API float UGeometryCacheComponent::GetElapsedTime() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635144)

Комментарий исходника

```
Get the current elapsed time for GeometryCache. Doesn't include the influence of StartTimeOffset
```

<a id="sym-634751"></a>

## UGeometryCacheComponent::GetPlaybackDirection

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 187 · prototype

```
UE_API float UGeometryCacheComponent::GetPlaybackDirection() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635145)

Комментарий исходника

```
Get the playback direction for GeometryCache.
```

<a id="sym-634752"></a>

## UGeometryCacheComponent::GetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 195 · prototype

```
UE_API float UGeometryCacheComponent::GetDuration() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635146)

Комментарий исходника

```
Get the duration of the playback
```

<a id="sym-634753"></a>

## UGeometryCacheComponent::GetNumberOfFrames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 199 · prototype

```
UE_API int32 UGeometryCacheComponent::GetNumberOfFrames() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635154)

Комментарий исходника

```
Get the number of frames
```

<a id="sym-634754"></a>

## UGeometryCacheComponent::GetNumberOfTracks

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 203 · prototype

```
UE_API int32 UGeometryCacheComponent::GetNumberOfTracks() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635155)

Комментарий исходника

```
Get the number of tracks
```

<a id="sym-634755"></a>

## UGeometryCacheComponent::SetOverrideWireframeColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 207 · prototype

```
UE_API void UGeometryCacheComponent::SetOverrideWireframeColor(bool bOverride)
```

[Разбор связанной реализации](symbols-0636.md#sym-635156)

Комментарий исходника

```
Override wireframe color?
```

<a id="sym-634756"></a>

## UGeometryCacheComponent::GetOverrideWireframeColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 211 · prototype

```
UE_API bool UGeometryCacheComponent::GetOverrideWireframeColor() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635157)

Комментарий исходника

```
Check whether we are overriding the wireframe color or not.
```

<a id="sym-634757"></a>

## UGeometryCacheComponent::SetWireframeOverrideColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 215 · prototype

```
UE_API void UGeometryCacheComponent::SetWireframeOverrideColor(const FLinearColor Color)
```

[Разбор связанной реализации](symbols-0636.md#sym-635158)

Комментарий исходника

```
Set the color, used when overriding the wireframe color is enabled.
```

<a id="sym-634758"></a>

## UGeometryCacheComponent::GetWireframeOverrideColor

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 219 · prototype

```
UE_API FLinearColor UGeometryCacheComponent::GetWireframeOverrideColor() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635159)

Комментарий исходника

```
Get the wireframe override color, used when overriding the wireframe color is enabled.
```

<a id="sym-634759"></a>

## UGeometryCacheComponent::GetFrameAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 223 · prototype

```
UE_API int32 UGeometryCacheComponent::GetFrameAtTime(const float Time) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635151)

Комментарий исходника

```
Helper to get the frame of the ABC asset at time provided
```

<a id="sym-634760"></a>

## UGeometryCacheComponent::GetTimeAtFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 226 · prototype

```
UE_API float UGeometryCacheComponent::GetTimeAtFrame(const int32 Frame) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635152)

Комментарий исходника

```
Helper to get the time at this frame
```

<a id="sym-634761"></a>

## UGeometryCacheComponent::SetCurrentTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 229 · prototype

```
UE_API void UGeometryCacheComponent::SetCurrentTime(const float Time)
```

[Разбор связанной реализации](symbols-0636.md#sym-635153)

Комментарий исходника

```
Helper to make the animation jump to this time
```

<a id="sym-634762"></a>

## UGeometryCacheComponent::SetManualTick

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 233 · prototype

```
UE_API void UGeometryCacheComponent::SetManualTick(bool bInManualTick)
```

[Разбор связанной реализации](symbols-0636.md#sym-635106)

Комментарий исходника

```
Functions to override the default TickComponent
```

<a id="sym-634763"></a>

## UGeometryCacheComponent::GetManualTick

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 234 · prototype

```
UE_API bool UGeometryCacheComponent::GetManualTick() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635107)

<a id="sym-634764"></a>

## UGeometryCacheComponent::ResetAnimationTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 236 · prototype

```
UE_API void UGeometryCacheComponent::ResetAnimationTime()
```

[Разбор связанной реализации](symbols-0636.md#sym-635108)

<a id="sym-634765"></a>

## UGeometryCacheComponent::TickAtThisTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 239 · prototype

```
UE_API void UGeometryCacheComponent::TickAtThisTime(const float Time,bool bInIsRunning,bool bInBackwards,bool bInIsLooping)
```

[Разбор связанной реализации](symbols-0636.md#sym-635109)

<a id="sym-634766"></a>

## UGeometryCacheComponent::StepForward

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 243 · prototype

```
UE_API void UGeometryCacheComponent::StepForward()
```

[Разбор связанной реализации](symbols-0636.md#sym-635162)

Комментарий исходника

```
Animation Helpers for Transport Controls
```

<a id="sym-634767"></a>

## UGeometryCacheComponent::ForwardEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 245 · prototype

```
UE_API void UGeometryCacheComponent::ForwardEnd()
```

[Разбор связанной реализации](symbols-0636.md#sym-635163)

<a id="sym-634768"></a>

## UGeometryCacheComponent::StepBackward

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 247 · prototype

```
UE_API void UGeometryCacheComponent::StepBackward()
```

[Разбор связанной реализации](symbols-0636.md#sym-635164)

<a id="sym-634769"></a>

## UGeometryCacheComponent::BackwardEnd

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 249 · prototype

```
UE_API void UGeometryCacheComponent::BackwardEnd()
```

[Разбор связанной реализации](symbols-0636.md#sym-635165)

<a id="sym-634770"></a>

## UGeometryCacheComponent::ToggleLooping

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 251 · prototype

```
UE_API void UGeometryCacheComponent::ToggleLooping()
```

[Разбор связанной реализации](symbols-0636.md#sym-635166)

<a id="sym-634771"></a>

## UGeometryCacheComponent::GetTrackNames

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 253 · prototype

```
UE_API TArray<FString> UGeometryCacheComponent::GetTrackNames() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635167)

<a id="sym-634772"></a>

## UGeometryCacheComponent::InvalidateTrackSampleIndices

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 260 · prototype

```
UE_API void UGeometryCacheComponent::InvalidateTrackSampleIndices()
```

[Разбор связанной реализации](symbols-0636.md#sym-635149)

Комментарий исходника

```
Invalidate both the Matrix and Mesh sample indices
```

<a id="sym-634773"></a>

## UGeometryCacheComponent::ReleaseResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 265 · prototype

```
UE_API void UGeometryCacheComponent::ReleaseResources()
```

[Разбор связанной реализации](symbols-0636.md#sym-635150)

Комментарий исходника

```
ReleaseResources, clears and removes data stored/copied from GeometryCache instance
```

<a id="sym-634774"></a>

## UGeometryCacheComponent::UpdateTrackSection

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 272 · prototype

```
UE_API bool UGeometryCacheComponent::UpdateTrackSection(int32 TrackIndex,float Time)
```

[Разбор связанной реализации](symbols-0636.md#sym-635121)

Комментарий исходника

```
Updates the game thread state of a track section

@param TrackIndex - Index of the track we want to update
```

<a id="sym-634775"></a>

## UGeometryCacheComponent::CreateTrackSection

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 279 · prototype

```
UE_API void UGeometryCacheComponent::CreateTrackSection(int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635120)

Комментарий исходника

```
CreateTrackSection, Create/replace a track section.

@param TrackIndex - Index of the track to create (corresponds to an index on the geometry cache)
```

<a id="sym-634776"></a>

## UGeometryCacheComponent::SetupTrackData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 285 · prototype

```
UE_API void UGeometryCacheComponent::SetupTrackData()
```

[Разбор связанной реализации](symbols-0636.md#sym-635102)

Комментарий исходника

```
SetupTrackData
Call CreateTrackSection for all tracks in the GeometryCache assigned to this object.
```

<a id="sym-634777"></a>

## UGeometryCacheComponent::ClearTrackData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 291 · prototype

```
UE_API void UGeometryCacheComponent::ClearTrackData()
```

[Разбор связанной реализации](symbols-0636.md#sym-635098)

Комментарий исходника

```
ClearTrackData
Clean up data that was required for playback of geometry cache tracks
```

<a id="sym-634778"></a>

## UGeometryCacheComponent::JumpAnimationToTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 296 · prototype

```
UE_API void UGeometryCacheComponent::JumpAnimationToTime(float Time,bool bInIsRunning,bool bInBackwards,bool bInIsLooping)
```

[Разбор связанной реализации](symbols-0636.md#sym-635099)

Комментарий исходника

```
Jumps animation to time specified.
```

<a id="sym-634779"></a>

## UGeometryCacheComponent::StepAnimationFrame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheComponent.h, строка 301 · prototype

```
UE_API void UGeometryCacheComponent::StepAnimationFrame(bool bInBackwards)
```

[Разбор связанной реализации](symbols-0636.md#sym-635101)

Комментарий исходника

```
Helper method to tick animation by one frame in PlayDirection
```

<a id="sym-634780"></a>

## FGeometryCacheMeshBatchInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 14 · prototype

```
FGeometryCacheMeshBatchInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-634781"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 23 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCacheMeshBatchInfo & Mesh)
```

Границы Ctags · строки 23–31

```
25 Операция — Ar << Mesh.StartIndex
26 Операция — Ar << Mesh.NumTriangles
27 Операция — Ar << Mesh.MaterialIndex
29 Вызывает check(Mesh.NumTriangles > 0)
30 Возвращает Ar
```

<a id="sym-634782"></a>

## FGeometryCacheVertexInfo::GENERATED_USTRUCT_BODY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 38 · prototype

```
FGeometryCacheVertexInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-634783"></a>

## FGeometryCacheVertexInfo::FGeometryCacheVertexInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 52 · function

```
FGeometryCacheVertexInfo::FGeometryCacheVertexInfo()
```

AST · строки 52–63

```
54 Записывает в bHasTangentX значение false
55 Записывает в bHasTangentZ значение false
56 Записывает в bHasUV0 значение false
57 Записывает в bHasColor0 значение false
58 Записывает в bHasMotionVectors значение false
59 Записывает в bHasImportedVertexNumbers значение false
60 Записывает в bConstantUV0 значение false
61 Записывает в bConstantColor0 значение false
62 Записывает в bConstantIndices значение false
```

<a id="sym-634784"></a>

## FGeometryCacheVertexInfo::FGeometryCacheVertexInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 65 · function

```
FGeometryCacheVertexInfo::FGeometryCacheVertexInfo(bool bSetTangentX,bool bSetTangentZ,bool bSetUV0,bool bSetColor0,bool bSetMotionVectors0)
```

AST · строки 65–76

```
71 Инициализирует — : bHasTangentX(bSetTangentX), bHasTangentZ(bSetTangentZ), bHasUV0(bSetUV0), bHasColor0(bSetColor0), bHasMotionVectors(bSetMotionVectors0)
76 Пустое тело функции.
```

<a id="sym-634785"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 78 · function

```
FArchive & operator <<(FArchive & Ar,FGeometryCacheVertexInfo & Mesh)
```

Границы Ctags · строки 78–92

```
80 Операция — Ar << Mesh.bHasTangentX
81 Операция — Ar << Mesh.bHasTangentZ
82 Операция — Ar << Mesh.bHasUV0
83 Операция — Ar << Mesh.bHasColor0
84 Операция — Ar << Mesh.bHasMotionVectors
85 Операция — Ar << Mesh.bHasImportedVertexNumbers
87 Операция — Ar << Mesh.bConstantUV0
88 Операция — Ar << Mesh.bConstantColor0
89 Операция — Ar << Mesh.bConstantIndices
91 Возвращает Ar
```

<a id="sym-634786"></a>

## FGeometryCacheMeshData::FGeometryCacheMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 101 · function

```
GENERATED_USTRUCT_BODY () FGeometryCacheMeshData::FGeometryCacheMeshData()
```

AST · строки 101–104

```
102 Инициализирует — : BoundingBox(EForceInit::ForceInitToZero) , Hash(0)
104 Пустое тело функции.
```

<a id="sym-634787"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 134 · function

```
FArchive & operator <<(FArchive & Ar,const FGeometryCacheMeshData & Mesh)
```

Границы Ctags · строки 134–138

```
136 Вызывает check(Ar.IsSaving())
137 Возвращает (Ar << const_cast<FGeometryCacheMeshData&>(Mesh))
```

<a id="sym-634788"></a>

## FGeometryCacheMeshData::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 140 · function

```
void FGeometryCacheMeshData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 140–164

```
143 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(Positions.Num() * sizeof(FVector3f))
144 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TextureCoordinates.Num() * sizeof(FVector2f))
145 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TangentsX.Num() * sizeof(FPackedNormal))
146 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TangentsZ.Num() * sizeof(FPackedNormal))
147 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(Colors.Num() * sizeof(FColor))
149 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MotionVectors.Num() * sizeof(FVector3f))
150 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(BatchesInfo.Num() * sizeof(FGeometryCacheMeshBatchInfo))
152 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(Positions))
153 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(TextureCoordinates))
154 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(TangentsX))
155 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(TangentsZ))
156 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(Colors))
158 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(BatchesInfo))
159 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(BoundingBox))
160 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(Indices.Num() * sizeof(uint32))
161 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(ImportedVertexNumbers.Num() * sizeof(uint32))
162 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(Indices))
163 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(sizeof(VertexInfo))
```

<a id="sym-634789"></a>

## FGeometryCacheMeshData::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheMeshData.h, строка 167 · prototype

```
UE_API uint64 FGeometryCacheMeshData::GetHash() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635200)

Комментарий исходника

```
Return a hash of the content of the GeometryCacheMeshData
```

<a id="sym-634790"></a>

## IGeometryCacheStreamingManager::IGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 15 · function

```
IGeometryCacheStreamingManager::IGeometryCacheStreamingManager()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-634791"></a>

## IGeometryCacheStreamingManager::~IGeometryCacheStreamingManager

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 18 · prototype

```
IGeometryCacheStreamingManager::~IGeometryCacheStreamingManager()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-634792"></a>

## IGeometryCacheStreamingManager::Get

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 21 · prototype

```
struct:IGeometryCacheStreamingManager & IGeometryCacheStreamingManager::Get()
```

[Разбор связанной реализации](symbols-0636.md#sym-635318)

Комментарий исходника

```
Getter of the singleton
```

<a id="sym-634793"></a>

## IGeometryCacheStreamingManager::AddGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 24 · prototype

```
void IGeometryCacheStreamingManager::AddGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634794"></a>

## IGeometryCacheStreamingManager::RemoveGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 27 · prototype

```
void IGeometryCacheStreamingManager::RemoveGeometryCache(UGeometryCacheTrackStreamable * Cache)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634795"></a>

## IGeometryCacheStreamingManager::IsManagedGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 30 · prototype

```
bool IGeometryCacheStreamingManager::IsManagedGeometryCache(const UGeometryCacheTrackStreamable * Cache) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634796"></a>

## IGeometryCacheStreamingManager::IsStreamingInProgress

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 33 · prototype

```
bool IGeometryCacheStreamingManager::IsStreamingInProgress(const UGeometryCacheTrackStreamable * Cache)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634797"></a>

## IGeometryCacheStreamingManager::CanCreateSoundSource

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 35 · prototype

```
bool IGeometryCacheStreamingManager::CanCreateSoundSource(const FWaveInstance * WaveInstance) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634798"></a>

## IGeometryCacheStreamingManager::AddStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 38 · prototype

```
void IGeometryCacheStreamingManager::AddStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634799"></a>

## IGeometryCacheStreamingManager::RemoveStreamingComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 41 · prototype

```
void IGeometryCacheStreamingManager::RemoveStreamingComponent(UGeometryCacheComponent * CacheComponent)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634800"></a>

## IGeometryCacheStreamingManager::IsManagedComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 44 · prototype

```
bool IGeometryCacheStreamingManager::IsManagedComponent(const UGeometryCacheComponent * CacheComponent) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634801"></a>

## IGeometryCacheStreamingManager::GetLoadedChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheStreamingManagerBase.h, строка 53 · prototype

```
const uint8 * IGeometryCacheStreamingManager::GetLoadedChunk(const UGeometryCacheTrackStreamable * Track,uint32 ChunkIndex,uint32 * OutChunkSize=NULL) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634802"></a>

## UGeometryCacheTrack::~UGeometryCacheTrack

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 21 · prototype

```
UE_API UGeometryCacheTrack::~UGeometryCacheTrack()
```

[Разбор связанной реализации](symbols-0636.md#sym-635343)

<a id="sym-634803"></a>

## UGeometryCacheTrack::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 24 · prototype

```
UE_API void UGeometryCacheTrack::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0636.md#sym-635344)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-634804"></a>

## UGeometryCacheTrack::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 25 · prototype

```
UE_API void UGeometryCacheTrack::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635351)

<a id="sym-634805"></a>

## UGeometryCacheTrack::UpdateMatrixData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 37 · prototype

```
UE_API const bool UGeometryCacheTrack::UpdateMatrixData(const float Time,const bool bLooping,int32 & InOutMatrixSampleIndex,FMatrix & OutWorldMatrix)
```

[Разбор связанной реализации](symbols-0636.md#sym-635341)

Комментарий исходника

```
UpdateMatrixData

@param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation should be played on a loop
@param InOutMatrixSampleIndex - Hold the MatrixSampleIndex and will be updated if changed according to the Elapsed Time
@param OutWorldMatrix - Will hold the new WorldMatrix if the SampleIndex changed
@return const bool
```

<a id="sym-634806"></a>

## UGeometryCacheTrack::UpdateBoundsData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 50 · prototype

```
UE_API const bool UGeometryCacheTrack::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

[Разбор связанной реализации](symbols-0636.md#sym-635342)

Комментарий исходника

```
UpdateBoundsData

Note: Bounds may be sampled at a different rate than the matrixes above so they have separate sample indexes to cache.

@param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation should be played on a loop
@param InOutBoundsSampleIndex - Hold the BoundsSampleIndex and will be updated if changed according to the Elapsed Time
@param OutBounds - Will hold the new bounding box if the SampleIndex changed
@return const bool
```

<a id="sym-634807"></a>

## UGeometryCacheTrack::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 61 · prototype

```
UE_API const bool UGeometryCacheTrack::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635340)

Комментарий исходника

```
UpdateMeshData

* @param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation should be played on a loop
@param InOutMeshSampleIndex - Hold the MeshSampleIndex and will be updated if changed according to the Elapsed Time
@param OutVertices - Will hold the new VertexData if the SampleIndex changed
@return const bool
```

<a id="sym-634808"></a>

## UGeometryCacheTrack::SetMatrixSamples

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 70 · prototype

```
UE_API void UGeometryCacheTrack::SetMatrixSamples(const TArray<FMatrix> & Matrices,const TArray<float> & SampleTimes)
```

[Разбор связанной реализации](symbols-0636.md#sym-635345)

Комментарий исходника

```
SetMatrixSamples, Set the Matrix animation Samples 

@param Matrices - Array of Matrices
@param SampleTimes - Array of SampleTimes
@return void
```

<a id="sym-634809"></a>

## UGeometryCacheTrack::AddMatrixSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 79 · prototype

```
UE_API void UGeometryCacheTrack::AddMatrixSample(const FMatrix & Matrix,const float SampleTime)
```

[Разбор связанной реализации](symbols-0636.md#sym-635346)

Комментарий исходника

```
AddMatrixSample, Adds a single matrix animation sample (recalculates duration according to SampleTime)

@param Matrix
@param SampleTime - Time for this sample
@return void
```

<a id="sym-634810"></a>

## UGeometryCacheTrack::SetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 87 · prototype

```
UE_API void UGeometryCacheTrack::SetDuration(float NewDuration)
```

[Разбор связанной реализации](symbols-0636.md#sym-635347)

Комментарий исходника

```
Set the duration property.

@param NewDuration - Duration to set
@return void
```

<a id="sym-634811"></a>

## UGeometryCacheTrack::GetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 94 · prototype

```
UE_API float UGeometryCacheTrack::GetDuration()
```

[Разбор связанной реализации](symbols-0636.md#sym-635348)

Комментарий исходника

```
Get the value of the duration property.

@return The value of the Duration property
```

<a id="sym-634812"></a>

## UGeometryCacheTrack::GetMaxSampleTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 102 · prototype

```
UE_API const float UGeometryCacheTrack::GetMaxSampleTime() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635349)

Комментарий исходника

```
GetMaxSampleTime, returns the time for the last sample
Not the same as the animation length since it might not start at time 0

@return const float
```

<a id="sym-634813"></a>

## UGeometryCacheTrack::GetNumMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 109 · function

```
const uint32 UGeometryCacheTrack::GetNumMaterials() const
```

AST · строки 109–109

```
109 Возвращает NumMaterials
```

<a id="sym-634814"></a>

## UGeometryCacheTrack::GetSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 117 · prototype

```
UE_API const FGeometryCacheTrackSampleInfo & UGeometryCacheTrack::GetSampleInfo(float Time,const bool bLooping)
```

[Разбор связанной реализации](symbols-0636.md#sym-635352)

Комментарий исходника

```
Get the info for the sample displayed at the given time.

@param Time - (Elapsed)Time to check against
@param bLooping - Whether or not the animation is being played in a loop
```

<a id="sym-634815"></a>

## UGeometryCacheTrack::GetMeshDataAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 126 · function

```
bool UGeometryCacheTrack::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-634816"></a>

## UGeometryCacheTrack::GetMeshDataAtSampleIndex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 135 · function

```
bool UGeometryCacheTrack::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-634817"></a>

## UGeometryCacheTrack::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 138 · function

```
uint64 UGeometryCacheTrack::GetHash() const
```

AST · строки 138–138

```
138 Возвращает 0
```

<a id="sym-634818"></a>

## UGeometryCacheTrack::UpdateTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 141 · function

```
void UGeometryCacheTrack::UpdateTime(float Time,bool bLooping)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-634819"></a>

## UGeometryCacheTrack::FindSampleIndexFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 163 · prototype

```
UE_API const uint32 UGeometryCacheTrack::FindSampleIndexFromTime(const TArray<float> & SampleTimes,const float Time,const bool bLooping)
```

[Разбор связанной реализации](symbols-0636.md#sym-635350)

Комментарий исходника

```
FindSampleIndexFromTime uses binary search to find the closest index to Time inside Samples

@param SampleTimes - Array of Sample times used for the search
@param Time - Time for which the closest index has to be found
@param bLooping - Whether or not we should fmod Time according to the last entry in SampleTimes
@return const uint32
```

<a id="sym-634820"></a>

## FGeometryCacheTrackSampleInfo::FGeometryCacheTrackSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 183 · function

```
FGeometryCacheTrackSampleInfo::FGeometryCacheTrackSampleInfo()
```

AST · строки 183–183

```
183 Инициализирует — : SampleTime(0.0f), BoundingBox(EForceInit::ForceInit), NumVertices(0), NumIndices(0)
183 Пустое тело функции.
```

<a id="sym-634821"></a>

## FGeometryCacheTrackSampleInfo::FGeometryCacheTrackSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 185 · function

```
FGeometryCacheTrackSampleInfo::FGeometryCacheTrackSampleInfo(float SetSampleTime,FBox SetBoundingBox,int32 SetNumVertices,int32 SetNumIndices)
```

AST · строки 185–186

```
185 Инициализирует — : SampleTime(SetSampleTime), BoundingBox(SetBoundingBox), NumVertices(SetNumVertices), NumIndices(SetNumIndices)
186 Пустое тело функции.
```

<a id="sym-634822"></a>

## FVisibilitySample::FVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 196 · prototype

```
FVisibilitySample::FVisibilitySample()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-634823"></a>

## FVisibilitySample::FVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrack.h, строка 198 · function

```
FVisibilitySample::FVisibilitySample(bool bVisible)
```

AST · строки 198–200

```
199 Инициализирует — : bVisibilityState(bVisible)
200 Пустое тело функции.
```

<a id="sym-634824"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::~UDEPRECATED_GeometryCacheTrack_FlipbookAnimation

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackFlipbookAnimation.h, строка 16 · prototype

```
UE_API UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::~UDEPRECATED_GeometryCacheTrack_FlipbookAnimation()
```

[Разбор связанной реализации](symbols-0636.md#sym-635354)

<a id="sym-634825"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackFlipbookAnimation.h, строка 19 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635355)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-634826"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackFlipbookAnimation.h, строка 20 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::BeginDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635359)

<a id="sym-634827"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackFlipbookAnimation.h, строка 24 · prototype

```
UE_API const bool UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635356)

Комментарий исходника

```
~ Begin UGeometryCacheTrack Interface.
```

<a id="sym-634828"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetMaxSampleTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackFlipbookAnimation.h, строка 25 · prototype

```
UE_API const float UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::GetMaxSampleTime() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635357)

<a id="sym-634829"></a>

## UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackFlipbookAnimation.h, строка 36 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_FlipbookAnimation::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime)
```

[Разбор связанной реализации](symbols-0636.md#sym-635358)

Комментарий исходника

```
Add a GeometryCacheMeshData sample to the Track

@param MeshData - Holds the mesh data for the specific sample
@param SampleTime - SampleTime for the specific sample being added
@return void
```

<a id="sym-634830"></a>

## FGeometryCacheTrackStreamableRenderResource::FGeometryCacheTrackStreamableRenderResource

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 31 · prototype

```
FGeometryCacheTrackStreamableRenderResource::FGeometryCacheTrackStreamableRenderResource()
```

[Разбор связанной реализации](symbols-0636.md#sym-635389)

<a id="sym-634831"></a>

## FGeometryCacheTrackStreamableRenderResource::InitGame

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 32 · prototype

```
void FGeometryCacheTrackStreamableRenderResource::InitGame(UGeometryCacheTrackStreamable * Track)
```

[Разбор связанной реализации](symbols-0636.md#sym-635390)

<a id="sym-634832"></a>

## FGeometryCacheTrackStreamableRenderResource::InitRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 33 · prototype

```
void FGeometryCacheTrackStreamableRenderResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0636.md#sym-635391)

<a id="sym-634833"></a>

## FGeometryCacheTrackStreamableRenderResource::ReleaseRHI

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 34 · prototype

```
void FGeometryCacheTrackStreamableRenderResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0636.md#sym-635392)

<a id="sym-634834"></a>

## FGeometryCacheTrackStreamableRenderResource::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 36 · prototype

```
bool FGeometryCacheTrackStreamableRenderResource::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635393)

<a id="sym-634835"></a>

## FGeometryCacheTrackStreamableRenderResource::DecodeMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 44 · prototype

```
bool FGeometryCacheTrackStreamableRenderResource::DecodeMeshData(int32 SampleIndexToDecode,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635394)

Комментарий исходника

```
Decode a single frame of mesh data.
@param SampleIndexToDecode - Index of the frame to decode. Some codecs may have inter-frame dependencies. All complexity related to 
							is handled by the codec but decoding subsequent frames may be more efficient than decoding random frames.
@param OutMeshData - The decoded mesh is stored in this object.
```

<a id="sym-634836"></a>

## FGeometryCacheTrackStreamableRenderResource::IsTopologyCompatible

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 46 · prototype

```
bool FGeometryCacheTrackStreamableRenderResource::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

[Разбор связанной реализации](symbols-0636.md#sym-635395)

<a id="sym-634837"></a>

## FGeometryCacheTrackStreamableRenderResource::GetTrack

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 58 · function

```
UGeometryCacheTrackStreamable * FGeometryCacheTrackStreamableRenderResource::GetTrack()
```

AST · строки 58–61

```
60 Возвращает Track
```

<a id="sym-634838"></a>

## FGeometryCacheTrackStreamableRenderResource::GetCodec

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 63 · function

```
FGeometryCacheCodecRenderStateBase * FGeometryCacheTrackStreamableRenderResource::GetCodec()
```

AST · строки 63–66

```
65 Возвращает Codec
```

<a id="sym-634839"></a>

## FGeometryCacheTrackStreamableSampleInfo::FGeometryCacheTrackStreamableSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 79 · function

```
FGeometryCacheTrackStreamableSampleInfo::FGeometryCacheTrackStreamableSampleInfo()
```

AST · строки 79–79

```
79 Инициализирует — : FGeometryCacheTrackSampleInfo()
79 Пустое тело функции.
```

<a id="sym-634840"></a>

## FGeometryCacheTrackStreamableSampleInfo::FGeometryCacheTrackStreamableSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 81 · function

```
FGeometryCacheTrackStreamableSampleInfo::FGeometryCacheTrackStreamableSampleInfo(float SetSampleTime,FBox SetBoundingBox,int32 SetNumVertices,int32 SetNumIndices)
```

AST · строки 81–82

```
81 Инициализирует — : FGeometryCacheTrackSampleInfo(SetSampleTime, SetBoundingBox, SetNumVertices, SetNumIndices)
82 Пустое тело функции.
```

<a id="sym-634841"></a>

## UGeometryCacheTrackStreamable::~UGeometryCacheTrackStreamable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 99 · prototype

```
UE_API UGeometryCacheTrackStreamable::~UGeometryCacheTrackStreamable()
```

[Разбор связанной реализации](symbols-0636.md#sym-635362)

<a id="sym-634842"></a>

## UGeometryCacheTrackStreamable::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 102 · prototype

```
UE_API void UGeometryCacheTrackStreamable::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635363)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-634843"></a>

## UGeometryCacheTrackStreamable::Serialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 103 · prototype

```
UE_API void UGeometryCacheTrackStreamable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0636.md#sym-635364)

<a id="sym-634844"></a>

## UGeometryCacheTrackStreamable::BeginDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 104 · prototype

```
UE_API void UGeometryCacheTrackStreamable::BeginDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635374)

<a id="sym-634845"></a>

## UGeometryCacheTrackStreamable::IsReadyForFinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 105 · prototype

```
UE_API bool UGeometryCacheTrackStreamable::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635375)

<a id="sym-634846"></a>

## UGeometryCacheTrackStreamable::FinishDestroy

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 106 · prototype

```
UE_API void UGeometryCacheTrackStreamable::FinishDestroy()
```

[Разбор связанной реализации](symbols-0636.md#sym-635376)

<a id="sym-634847"></a>

## UGeometryCacheTrackStreamable::PostLoad

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 107 · prototype

```
UE_API void UGeometryCacheTrackStreamable::PostLoad()
```

[Разбор связанной реализации](symbols-0636.md#sym-635377)

<a id="sym-634848"></a>

## UGeometryCacheTrackStreamable::PostInitProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 108 · prototype

```
UE_API void UGeometryCacheTrackStreamable::PostInitProperties()
```

[Разбор связанной реализации](symbols-0636.md#sym-635378)

<a id="sym-634849"></a>

## UGeometryCacheTrackStreamable::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 112 · prototype

```
UE_API const bool UGeometryCacheTrackStreamable::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635365)

Комментарий исходника

```
~ Begin UGeometryCacheTrack Interface.
```

<a id="sym-634850"></a>

## UGeometryCacheTrackStreamable::UpdateBoundsData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 113 · prototype

```
UE_API const bool UGeometryCacheTrackStreamable::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

[Разбор связанной реализации](symbols-0636.md#sym-635366)

<a id="sym-634851"></a>

## UGeometryCacheTrackStreamable::GetMaxSampleTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 114 · prototype

```
UE_API const float UGeometryCacheTrackStreamable::GetMaxSampleTime() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635367)

<a id="sym-634852"></a>

## UGeometryCacheTrackStreamable::SetDuration

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 115 · prototype

```
UE_API void UGeometryCacheTrackStreamable::SetDuration(float NewDuration)
```

[Разбор связанной реализации](symbols-0636.md#sym-635372)

<a id="sym-634853"></a>

## UGeometryCacheTrackStreamable::GetSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 116 · prototype

```
UE_API const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackStreamable::GetSampleInfo(float Time,const bool bLooping)
```

[Разбор связанной реализации](symbols-0636.md#sym-635383)

<a id="sym-634854"></a>

## UGeometryCacheTrackStreamable::GetMeshDataAtTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 117 · prototype

```
UE_API bool UGeometryCacheTrackStreamable::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635385)

<a id="sym-634855"></a>

## UGeometryCacheTrackStreamable::GetMeshDataAtSampleIndex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 118 · prototype

```
UE_API bool UGeometryCacheTrackStreamable::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635386)

<a id="sym-634856"></a>

## UGeometryCacheTrackStreamable::GetHash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 119 · prototype

```
UE_API uint64 UGeometryCacheTrackStreamable::GetHash() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635387)

<a id="sym-634857"></a>

## UGeometryCacheTrackStreamable::BeginCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 127 · prototype

```
UE_API void UGeometryCacheTrackStreamable::BeginCoding(UGeometryCacheCodecBase * SetCodec,bool bForceSingleOptimization,bool bCalculateAndStoreMotionVectors,bool bOptimizeIndexBuffers)
```

[Разбор связанной реализации](symbols-0636.md#sym-635368)

Комментарий исходника

```
Begin coding and set the codec to use for this track.
The passed in codec object is assumed to be exclusive to this track.
```

<a id="sym-634858"></a>

## UGeometryCacheTrackStreamable::AddMeshSample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 136 · prototype

```
UE_API void UGeometryCacheTrackStreamable::AddMeshSample(const FGeometryCacheMeshData & MeshData,const float SampleTime,bool bSameTopologyAsPrevious)
```

[Разбор связанной реализации](symbols-0636.md#sym-635370)

Комментарий исходника

```
Add a GeometryCacheMeshData sample to the Track

@param MeshData - Holds the mesh data for the specific sample
@param SampleTime - SampleTime for the specific sample being added
@return void
```

<a id="sym-634859"></a>

## UGeometryCacheTrackStreamable::AddVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 138 · prototype

```
UE_API void UGeometryCacheTrackStreamable::AddVisibilitySample(const bool bVisible,const float SampleTime)
```

[Разбор связанной реализации](symbols-0636.md#sym-635371)

<a id="sym-634860"></a>

## UGeometryCacheTrackStreamable::EndCoding

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 143 · prototype

```
UE_API bool UGeometryCacheTrackStreamable::EndCoding()
```

[Разбор связанной реализации](symbols-0636.md#sym-635369)

Комментарий исходника

```
Finish up coding. Return true if the track has samples
```

<a id="sym-634861"></a>

## UGeometryCacheTrackStreamable::GetChunksForTimeRange

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 158 · prototype

```
UE_API void UGeometryCacheTrackStreamable::GetChunksForTimeRange(float StartTime,float EndTime,bool Looping,TArray<int32> & OutChunkIndexes)
```

[Разбор связанной реализации](symbols-0636.md#sym-635379)

Комментарий исходника

```
Get the CunksIds that need to be loaded to display any frames falling within the given time range.
@param StartTime Beginning of the range to return chunks for
@param EndTime End of the range to return chunks for
@param Looping If the animation playback is looping and thus the interval needs to wrap around based on this track's Duration
@param OutChunkIndexes This list will be filled with the needed ChunkIds
```

<a id="sym-634862"></a>

## UGeometryCacheTrackStreamable::GetChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 160 · function

```
const FStreamedGeometryCacheChunk & UGeometryCacheTrackStreamable::GetChunk(int32 ChunkID) const
```

Возвращает результат индексирования Chunks значением ChunkID. Проверка допустимости индекса внутри оператора [] зависит от типа Chunks.

Границы Ctags · строки 160–163

```
162 Возвращает Chunks[ChunkID]
```

<a id="sym-634863"></a>

## UGeometryCacheTrackStreamable::GetChunk

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 165 · function

```
FStreamedGeometryCacheChunk & UGeometryCacheTrackStreamable::GetChunk(int32 ChunkID)
```

Возвращает результат индексирования Chunks значением ChunkID. Проверка допустимости индекса внутри оператора [] зависит от типа Chunks.

Границы Ctags · строки 165–168

```
167 Возвращает Chunks[ChunkID]
```

<a id="sym-634864"></a>

## UGeometryCacheTrackStreamable::GetRenderResource

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 170 · function

```
FGeometryCacheTrackStreamableRenderResource * UGeometryCacheTrackStreamable::GetRenderResource()
```

Применяет унарный оператор & к RenderResource и возвращает результат.

AST · строки 170–174

```
173 Возвращает &RenderResource
```

<a id="sym-634865"></a>

## UGeometryCacheTrackStreamable::FindSampleIndexFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 185 · prototype

```
UE_API const uint32 UGeometryCacheTrackStreamable::FindSampleIndexFromTime(const float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635381)

Комментарий исходника

```
FindSampleIndexFromTime uses binary search to find the closest index to Time inside Samples

@param Time - Time for which the closest index has to be found
@param bLooping - Whether or not we should fmod Time according to the last entry in SampleTimes
@return const uint32
```

<a id="sym-634866"></a>

## UGeometryCacheTrackStreamable::FindSampleIndexesFromTime

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 195 · prototype

```
UE_API void UGeometryCacheTrackStreamable::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InterpolationFactor)
```

[Разбор связанной реализации](symbols-0636.md#sym-635380)

Комментарий исходника

```
Find the two frames closest to the given time.
InterpolationFactor gives the position of the requested time slot between the two returned frames.
0.0 => We are very close to OutFrameIndex
1.0 => We are very close to OutNextFrameIndex
If bIsPlayingBackwards it will return exactly the same indexes but in the reversed order. The
InterpolationFactor will also be updated accordingly
```

<a id="sym-634867"></a>

## UGeometryCacheTrackStreamable::GetSampleInfo

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 200 · prototype

```
UE_API const FGeometryCacheTrackStreamableSampleInfo & UGeometryCacheTrackStreamable::GetSampleInfo(int32 SampleID) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635382)

Комментарий исходника

```
Get the info for the sample with the given ID.
```

<a id="sym-634868"></a>

## UGeometryCacheTrackStreamable::GetVisibilitySample

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 202 · prototype

```
UE_API const FVisibilitySample & UGeometryCacheTrackStreamable::GetVisibilitySample(float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635384)

<a id="sym-634869"></a>

## UGeometryCacheTrackStreamable::TriggerSerializationCrash

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 206 · prototype

```
UE_API void UGeometryCacheTrackStreamable::TriggerSerializationCrash()
```

[Разбор связанной реализации](symbols-0636.md#sym-635360)

<a id="sym-634870"></a>

## UGeometryCacheTrackStreamable::ReleaseRenderResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 210 · prototype

```
UE_API void UGeometryCacheTrackStreamable::ReleaseRenderResources()
```

[Разбор связанной реализации](symbols-0636.md#sym-635373)

<a id="sym-634871"></a>

## UGeometryCacheTrackStreamable::InitializeRenderResources

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackStreamable.h, строка 211 · prototype

```
UE_API void UGeometryCacheTrackStreamable::InitializeRenderResources()
```

[Разбор связанной реализации](symbols-0636.md#sym-635388)

<a id="sym-634872"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackTransformAnimation.h, строка 18 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_TransformAnimation::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635399)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-634873"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackTransformAnimation.h, строка 22 · prototype

```
UE_API const bool UDEPRECATED_GeometryCacheTrack_TransformAnimation::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635400)

Комментарий исходника

```
~ Begin UGeometryCacheTrack Interface.
```

<a id="sym-634874"></a>

## UDEPRECATED_GeometryCacheTrack_TransformAnimation::SetMesh

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackTransformAnimation.h, строка 31 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_TransformAnimation::SetMesh(const FGeometryCacheMeshData & NewMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635401)

Комментарий исходника

```
Sets/updates the MeshData for this track

@param NewMeshData - GeometryCacheMeshData instance later used as the rendered mesh
```

<a id="sym-634875"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::GetResourceSizeEx

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackTransformGroupAnimation.h, строка 18 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0636.md#sym-635403)

Комментарий исходника

```
Begin UObject interface.
```

<a id="sym-634876"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::UpdateMeshData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackTransformGroupAnimation.h, строка 22 · prototype

```
UE_API const bool UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635404)

Комментарий исходника

```
Begin UGeometryCacheTrack interface.
```

<a id="sym-634877"></a>

## UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::SetMesh

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/GeometryCacheTrackTransformGroupAnimation.h, строка 31 · prototype

```
UE_API void UDEPRECATED_GeometryCacheTrack_TransformGroupAnimation::SetMesh(const FGeometryCacheMeshData & NewMeshData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635405)

Комментарий исходника

```
Sets/updates the MeshData for this track

@param NewMeshData - GeometryCacheMeshData instance later used as the rendered mesh
```

<a id="sym-634878"></a>

## ICodecDecoder::~ICodecDecoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/ICodecDecoder.h, строка 14 · prototype

```
ICodecDecoder::~ICodecDecoder()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-634879"></a>

## ICodecDecoder::DecodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/ICodecDecoder.h, строка 22 · prototype

```
bool ICodecDecoder::DecodeFrameData(FBufferReader & Reader,FGeometryCacheMeshData & OutMeshData)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634880"></a>

## ICodecEncoder::~ICodecEncoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/ICodecEncoder.h, строка 14 · prototype

```
ICodecEncoder::~ICodecEncoder()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-634881"></a>

## ICodecEncoder::EncodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/ICodecEncoder.h, строка 22 · prototype

```
bool ICodecEncoder::EncodeFrameData(FMemoryWriter & Writer,const FGeometryCacheCodecEncodeArguments & Args)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-634882"></a>

## FNiagaraGeometryCacheMICOverride::GENERATED_USTRUCT_BODY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 20 · prototype

```
FNiagaraGeometryCacheMICOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-634883"></a>

## FNiagaraGeometryCacheReference::FNiagaraGeometryCacheReference

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 34 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraGeometryCacheReference::FNiagaraGeometryCacheReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-634884"></a>

## FNiagaraGeometryCacheReference::ResolveMaterial

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 36 · prototype

```
UMaterialInterface * FNiagaraGeometryCacheReference::ResolveMaterial(UGeometryCache * ResolvedCache,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635447)

<a id="sym-634885"></a>

## UNiagaraGeometryCacheRendererProperties::UNiagaraGeometryCacheRendererProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 60 · prototype

```
UNiagaraGeometryCacheRendererProperties::UNiagaraGeometryCacheRendererProperties()
```

[Разбор связанной реализации](symbols-0636.md#sym-635448)

<a id="sym-634886"></a>

## UNiagaraGeometryCacheRendererProperties::PostLoad

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 63 · prototype

```
void UNiagaraGeometryCacheRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0636.md#sym-635449)

Комментарий исходника

```
UObject Interface
```

<a id="sym-634887"></a>

## UNiagaraGeometryCacheRendererProperties::PostInitProperties

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 64 · prototype

```
void UNiagaraGeometryCacheRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0636.md#sym-635453)

<a id="sym-634888"></a>

## UNiagaraGeometryCacheRendererProperties::PostEditChangeProperty

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 66 · prototype

```
void UNiagaraGeometryCacheRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0636.md#sym-635454)

<a id="sym-634889"></a>

## UNiagaraGeometryCacheRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 70 · prototype

```
void UNiagaraGeometryCacheRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0636.md#sym-635455)

<a id="sym-634890"></a>

## UNiagaraGeometryCacheRendererProperties::CreateEmitterRenderer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 73 · prototype

```
FNiagaraRenderer * UNiagaraGeometryCacheRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0636.md#sym-635456)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-634891"></a>

## UNiagaraGeometryCacheRendererProperties::CreateBoundsCalculator

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 74 · function

```
class:FNiagaraBoundsCalculator * UNiagaraGeometryCacheRendererProperties::CreateBoundsCalculator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–74

```
74 Возвращает nullptr
```

<a id="sym-634892"></a>

## UNiagaraGeometryCacheRendererProperties::IsSimTargetSupported

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 75 · function

```
bool UNiagaraGeometryCacheRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

Результат определяет оператор == для левого операнда InSimTarget и правого операнда ENiagaraSimTarget::CPUSim.

AST · строки 75–75

```
75 Возвращает InSimTarget == ENiagaraSimTarget::CPUSim
```

<a id="sym-634893"></a>

## UNiagaraGeometryCacheRendererProperties::GetUsedMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 76 · prototype

```
void UNiagaraGeometryCacheRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635457)

<a id="sym-634894"></a>

## UNiagaraGeometryCacheRendererProperties::GetUsedMeshes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 77 · prototype

```
void UNiagaraGeometryCacheRendererProperties::GetUsedMeshes(const FNiagaraEmitterInstance * InEmitter,TArray<UObject * > & OutMeshes) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635458)

<a id="sym-634895"></a>

## UNiagaraGeometryCacheRendererProperties::UpdateSourceModeDerivates

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 78 · prototype

```
void UNiagaraGeometryCacheRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0636.md#sym-635459)

<a id="sym-634896"></a>

## UNiagaraGeometryCacheRendererProperties::GetCurrentSourceMode

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 79 · function

```
ENiagaraRendererSourceDataMode UNiagaraGeometryCacheRendererProperties::GetCurrentSourceMode() const
```

AST · строки 79–79

```
79 Возвращает SourceMode
```

<a id="sym-634897"></a>

## UNiagaraGeometryCacheRendererProperties::PopulateRequiredBindings

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 80 · prototype

```
bool UNiagaraGeometryCacheRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

[Разбор связанной реализации](symbols-0636.md#sym-635460)

<a id="sym-634898"></a>

## UNiagaraGeometryCacheRendererProperties::NeedsMIDsForMaterials

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 81 · function

```
bool UNiagaraGeometryCacheRendererProperties::NeedsMIDsForMaterials() const
```

Возвращает результат MaterialParameters.HasAnyBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает MaterialParameters.HasAnyBindings()
```

<a id="sym-634899"></a>

## UNiagaraGeometryCacheRendererProperties::CacheFromCompiledData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 82 · prototype

```
void UNiagaraGeometryCacheRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0636.md#sym-635461)

<a id="sym-634900"></a>

## UNiagaraGeometryCacheRendererProperties::GetRendererWidgets

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 85 · prototype

```
void UNiagaraGeometryCacheRendererProperties::GetRendererWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635463)

<a id="sym-634901"></a>

## UNiagaraGeometryCacheRendererProperties::GetStackIcon

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 86 · prototype

```
const FSlateBrush * UNiagaraGeometryCacheRendererProperties::GetStackIcon() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635462)

<a id="sym-634902"></a>

## UNiagaraGeometryCacheRendererProperties::GetRendererTooltipWidgets

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 87 · prototype

```
void UNiagaraGeometryCacheRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635464)

<a id="sym-634903"></a>

## UNiagaraGeometryCacheRendererProperties::GetOptionalAttributes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 88 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraGeometryCacheRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0636.md#sym-635465)

<a id="sym-634904"></a>

## UNiagaraGeometryCacheRendererProperties::GetRendererFeedback

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 89 · prototype

```
void UNiagaraGeometryCacheRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0636.md#sym-635466)

<a id="sym-634905"></a>

## UNiagaraGeometryCacheRendererProperties::GetBoundAttributes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 90 · prototype

```
TArray<FNiagaraVariable> UNiagaraGeometryCacheRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0636.md#sym-635467)

<a id="sym-634906"></a>

## UNiagaraGeometryCacheRendererProperties::RenameVariable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 91 · prototype

```
void UNiagaraGeometryCacheRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0636.md#sym-635468)

<a id="sym-634907"></a>

## UNiagaraGeometryCacheRendererProperties::RemoveVariable

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 92 · prototype

```
void UNiagaraGeometryCacheRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0636.md#sym-635469)

<a id="sym-634908"></a>

## UNiagaraGeometryCacheRendererProperties::UpdateMICs

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 95 · prototype

```
void UNiagaraGeometryCacheRendererProperties::UpdateMICs()
```

[Разбор связанной реализации](symbols-0636.md#sym-635470)

<a id="sym-634909"></a>

## UNiagaraGeometryCacheRendererProperties::ResolveGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 97 · prototype

```
UGeometryCache * UNiagaraGeometryCacheRendererProperties::ResolveGeometryCache(const FNiagaraGeometryCacheReference & Entry,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0636.md#sym-635471)

<a id="sym-634910"></a>

## UNiagaraGeometryCacheRendererProperties::NeedsSystemPostTick

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 173 · function

```
bool UNiagaraGeometryCacheRendererProperties::NeedsSystemPostTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–173

```
173 Возвращает true
```

<a id="sym-634911"></a>

## UNiagaraGeometryCacheRendererProperties::NeedsSystemCompletion

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 174 · function

```
bool UNiagaraGeometryCacheRendererProperties::NeedsSystemCompletion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-634912"></a>

## UNiagaraGeometryCacheRendererProperties::InitBindings

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 177 · prototype

```
void UNiagaraGeometryCacheRendererProperties::InitBindings()
```

[Разбор связанной реализации](symbols-0636.md#sym-635451)

<a id="sym-634913"></a>

## UNiagaraGeometryCacheRendererProperties::InitDefaultAttributes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraGeometryCacheRendererProperties.h, строка 184 · prototype

```
void UNiagaraGeometryCacheRendererProperties::InitDefaultAttributes()
```

[Разбор связанной реализации](symbols-0636.md#sym-635452)

<a id="sym-634914"></a>

## FNiagaraRendererGeometryCache::FNiagaraRendererGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 22 · prototype

```
FNiagaraRendererGeometryCache::FNiagaraRendererGeometryCache(ERHIFeatureLevel::Type FeatureLevel,const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0636.md#sym-635472)

<a id="sym-634915"></a>

## FNiagaraRendererGeometryCache::~FNiagaraRendererGeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 23 · prototype

```
FNiagaraRendererGeometryCache::~FNiagaraRendererGeometryCache()
```

[Разбор связанной реализации](symbols-0636.md#sym-635473)

<a id="sym-634916"></a>

## FNiagaraRendererGeometryCache::Initialize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 26 · prototype

```
void FNiagaraRendererGeometryCache::Initialize(const UNiagaraRendererProperties * InProps,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0636.md#sym-635474)

Комментарий исходника

```
FNiagaraRenderer interface
```

<a id="sym-634917"></a>

## FNiagaraRendererGeometryCache::DestroyRenderState_Concurrent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 27 · prototype

```
void FNiagaraRendererGeometryCache::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0636.md#sym-635476)

<a id="sym-634918"></a>

## FNiagaraRendererGeometryCache::PostSystemTick_GameThread

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 28 · prototype

```
void FNiagaraRendererGeometryCache::PostSystemTick_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0636.md#sym-635480)

<a id="sym-634919"></a>

## FNiagaraRendererGeometryCache::OnSystemComplete_GameThread

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 29 · prototype

```
void FNiagaraRendererGeometryCache::OnSystemComplete_GameThread(const UNiagaraRendererProperties * InProperties,const FNiagaraEmitterInstance * Emitter)
```

[Разбор связанной реализации](symbols-0636.md#sym-635482)

<a id="sym-634920"></a>

## FNiagaraRendererGeometryCache::CreateOrGetPooledComponent

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 41 · prototype

```
UGeometryCacheComponent * FNiagaraRendererGeometryCache::CreateOrGetPooledComponent(const UNiagaraGeometryCacheRendererProperties * Properties,USceneComponent * AttachComponent,const FNiagaraEmitterInstance * Emitter,TOptional<int32> DefaultCacheIndex,uint32 ParticleIndex,int32 ParticleID,int32 & InOutPoolIndex)
```

[Разбор связанной реализации](symbols-0636.md#sym-635479)

<a id="sym-634921"></a>

## FNiagaraRendererGeometryCache::ResetComponentPool

Plugins/Runtime/GeometryCache/Source/GeometryCache/Classes/NiagaraRendererGeometryCache.h, строка 51 · prototype

```
void FNiagaraRendererGeometryCache::ResetComponentPool(bool bResetOwner)
```

[Разбор связанной реализации](symbols-0636.md#sym-635483)

<a id="sym-634922"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogGeoCaStreamingCodecV1)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-634923"></a>

## FExperimentTimer::FExperimentTimer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 70 · function

```
FExperimentTimer::FExperimentTimer()
```

AST · строки 70–73

```
72 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-634924"></a>

## FExperimentTimer::Get

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 75 · function

```
double FExperimentTimer::Get()
```

AST · строки 75–78

```
77 Возвращает (FPlatformTime::Seconds() - StartTime) * 1000.0
```

<a id="sym-634925"></a>

## FQuantizer::FQuantizer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 89 · function

```
FQuantizer::FQuantizer(float Precision)
```

AST · строки 89–94

```
91 Записывает в BinSize значение Precision
92 Записывает в HalfBinSize значение BinSize / 2.0f
93 Записывает в OneOverBinSize значение 1.0f / BinSize
```

<a id="sym-634926"></a>

## FQuantizer::FQuantizer

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 98 · function

```
FQuantizer::FQuantizer(float Range,int32 NumBits)
```

AST · строки 98–104

```
100 Объявляет — int32 BinCount = (int)FMath::Pow(2.0f, NumBits);
101 Записывает в BinSize значение Range / static_cast<float>(BinCount)
102 Записывает в HalfBinSize значение Range / static_cast<float>(BinCount) / 2.0f
103 Записывает в OneOverBinSize значение static_cast<float>(BinCount) / Range
```

<a id="sym-634927"></a>

## FQuantizer::QuantizeFloat

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 107 · function

```
int32 FQuantizer::QuantizeFloat(float Value)
```

AST · строки 107–113

```
110 Объявляет — int32 Negative = (int)(Value >= 0.0f) * 2 - 1;
111 Объявляет — int32 IntValue = static_cast<int32>((FMath::Abs(Value) + HalfBinSize) * OneOverBinSize);
112 Возвращает IntValue * Negative
```

<a id="sym-634928"></a>

## FQuantizer::DequantizeFloat

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 117 · function

```
float FQuantizer::DequantizeFloat(int32 Value)
```

AST · строки 117–120

```
119 Возвращает (float)Value * BinSize
```

<a id="sym-634929"></a>

## FQuantizerVector2::FQuantizerVector2

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 133 · function

```
FQuantizerVector2::FQuantizerVector2(float Precision)
```

AST · строки 133–135

```
133 Инициализирует — : QuantizerX(Precision), QuantizerY(Precision)
134 Пустое тело функции.
```

<a id="sym-634930"></a>

## FQuantizerVector2::FQuantizerVector2

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 139 · function

```
FQuantizerVector2::FQuantizerVector2(const FVector2f & Range,int32 Bits)
```

AST · строки 139–141

```
139 Инициализирует — : QuantizerX(Range.GetMax(), Bits), QuantizerY(Range.GetMax(), Bits)
140 Пустое тело функции.
```

<a id="sym-634931"></a>

## FQuantizerVector2::Quantize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 145 · function

```
FIntVector FQuantizerVector2::Quantize(const FVector2f & Value)
```

AST · строки 145–148

```
147 Возвращает FIntVector(QuantizerX.QuantizeFloat(Value.X), QuantizerY.QuantizeFloat(Value.Y), 0)
```

<a id="sym-634932"></a>

## FQuantizerVector2::Dequantize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 152 · function

```
FVector2f FQuantizerVector2::Dequantize(const FIntVector & Value)
```

AST · строки 152–155

```
154 Возвращает FVector2f(QuantizerX.DequantizeFloat(Value.X), QuantizerY.DequantizeFloat(Value.Y))
```

<a id="sym-634933"></a>

## FQuantizerVector3::FQuantizerVector3

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 167 · function

```
FQuantizerVector3::FQuantizerVector3(float Precision)
```

AST · строки 167–169

```
167 Инициализирует — : Quantizer(Precision)
168 Пустое тело функции.
```

<a id="sym-634934"></a>

## FQuantizerVector3::FQuantizerVector3

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 173 · function

```
FQuantizerVector3::FQuantizerVector3(const FVector3f & Range,int32 Bits)
```

AST · строки 173–175

```
173 Инициализирует — : Quantizer(Range.GetMax(), Bits)
174 Пустое тело функции.
```

<a id="sym-634935"></a>

## FQuantizerVector3::Quantize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 179 · function

```
FIntVector FQuantizerVector3::Quantize(const FVector3f & Value)
```

AST · строки 179–182

```
181 Возвращает FIntVector(Quantizer.QuantizeFloat(Value.X), Quantizer.QuantizeFloat(Value.Y), Quantizer.QuantizeFloat(Value.Z))
```

<a id="sym-634936"></a>

## FQuantizerVector3::Dequantize

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 186 · function

```
FVector3f FQuantizerVector3::Dequantize(const FIntVector & Value)
```

AST · строки 186–189

```
188 Возвращает FVector3f(Quantizer.DequantizeFloat(Value.X), Quantizer.DequantizeFloat(Value.Y), Quantizer.DequantizeFloat(Value.Z))
```

<a id="sym-634937"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 196 · function

```
FArchive & operator <<(FArchive & Ar,const TArray<FGeometryCacheMeshBatchInfo> & BatchesInfo)
```

Границы Ctags · строки 196–209

```
198 Вызывает check(Ar.IsSaving())
199 Объявляет — int32 Num = BatchesInfo.Num();
200 Операция — Ar << Num
202 Цикл — for (int32 Index = 0; Index < Num; ++Index)
204   Объявляет — FGeometryCacheMeshBatchInfo NonConstCopy = BatchesInfo[Index];
205   Операция — Ar << NonConstCopy
208 Возвращает Ar
```

<a id="sym-634938"></a>

## operator <<

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 212 · function

```
FArchive & operator <<(FArchive & Ar,const FBox3f & Box)
```

Границы Ctags · строки 212–218

```
214 Вызывает check(Ar.IsSaving())
215 Объявляет — FBox3f NonConstBox = Box;
216 Операция — Ar << NonConstBox
217 Возвращает Ar
```

<a id="sym-634939"></a>

## FCodecV1Encoder::FCodecV1Encoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 221 · function

```
FCodecV1Encoder::FCodecV1Encoder()
```

AST · строки 221–226

```
221 Инициализирует — : Config(FCodecV1EncoderConfig::DefaultConfig())
223 Записывает в EncodingContext значение { 0 }
225 Вызывает SetupTables()
```

<a id="sym-634940"></a>

## FCodecV1Encoder::FCodecV1Encoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 228 · function

```
FCodecV1Encoder::FCodecV1Encoder(const FCodecV1EncoderConfig & EncoderConfig)
```

AST · строки 228–233

```
228 Инициализирует — : Config(EncoderConfig)
230 Записывает в EncodingContext значение { 0 }
232 Вызывает SetupTables()
```

<a id="sym-634941"></a>

## FCodecV1Encoder::EncodeIndexStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 235 · function

```
void FCodecV1Encoder::EncodeIndexStream(const uint32 * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

AST · строки 235–262

```
237 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
239 Объявляет — FRingBuffer<uint32, IndexStreamCodingHistorySize> LastReconstructed(IndexStreamCodingHistorySize);
241 Объявляет — uint8* RawElementData = (uint8*)Stream;
243 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffsetBytes)
246   Объявляет — uint32 Value = *(uint32*)RawElementData;
248   Объявляет — uint32 Prediction = LastReconstructed[0];
249   Объявляет — int32 Residual = Value - Prediction;
252   Вызывает WriteInt32(EncodingContext.ResidualIndicesTable, Residual)
255   Объявляет — uint32 Reconstructed = Prediction + Residual;
256   Вызывает LastReconstructed.Push(Reconstructed)
260 Объявляет — float Quality = 0.0f;
261 Записывает в Stats значение FStreamEncodingStatistics(ByteCounter.Read(), ElementCount * sizeof(uint32), Quality)
```

<a id="sym-634942"></a>

## FCodecV1Encoder::EncodePositionStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 264 · function

```
void FCodecV1Encoder::EncodePositionStream(const FVector3f * VertexStream,uint64 VertexElementOffset,uint32 VertexElementCount,FStreamEncodingStatistics & Stats)
```

AST · строки 264–323

```
266 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
269 Объявляет — const float QuantizationPrecision = Config.VertexQuantizationPrecision;
270 Объявляет — FQuantizerVector3 Quantizer(QuantizationPrecision);
273 Объявляет — const FBox3f& BoundingBox = EncodingContext.MeshData->BoundingBox;
274 Объявляет — FIntVector QuantizedBoxMin = Quantizer.Quantize(BoundingBox.Min);
275 Объявляет — FIntVector QuantizedBoxMax = Quantizer.Quantize(BoundingBox.Max);
276 Объявляет — FIntVector QuantizedBoxCenter = (QuantizedBoxMax + QuantizedBoxMin) / 2;
277 Объявляет — FIntVector QuantizedTranslationToCenter = QuantizedBoxCenter;
280 Объявляет — FVertexStreamHeader Header;
281 Записывает в Header.QuantizationPrecision значение QuantizationPrecision
282 Записывает в Header.Translation значение QuantizedTranslationToCenter
283 Вызывает WriteBytes((void*)&Header, sizeof(Header))
285 Объявляет — FIntVector Prediction(0, 0, 0);
287 Объявляет — FQualityMetric QualityMetric;
289 Объявляет — const uint8* RawElementDataVertices = (const uint8*)VertexStream;
292 Цикл — for (uint32 ElementIdx = 0; ElementIdx < VertexElementCount; ++ElementIdx)
295   Объявляет — FVector3f VertexValue = *(FVector3f*)RawElementDataVertices;
296   Обновляет RawElementDataVertices операцией += с VertexElementOffset
299   Объявляет — FIntVector Encoded = Quantizer.Quantize(VertexValue);
302   Объявляет — FIntVector EncodedCentered = Encoded - QuantizedTranslationToCenter;
305   Объявляет — FIntVector Residual = EncodedCentered - Prediction;
308   Вызывает WriteInt32(EncodingContext.ResidualVertexPosTable, Residual.X)
309   Вызывает WriteInt32(EncodingContext.ResidualVertexPosTable, Residual.Y)
310   Вызывает WriteInt32(EncodingContext.ResidualVertexPosTable, Residual.Z)
313   Объявляет — FIntVector Reconstructed = Prediction + Residual;
316   Объявляет — FVector3f DequantReconstructed = Quantizer.Dequantize(Reconstructed);
317   Вызывает QualityMetric.Register(VertexValue, DequantReconstructed)
318   Записывает в Prediction значение Reconstructed
322 Записывает в Stats значение FStreamEncodingStatistics(ByteCounter.Read(), VertexElementCount * sizeof(FVector3f), QualityMetric.ReadMSE())
```

<a id="sym-634943"></a>

## FCodecV1Encoder::EncodeColorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 325 · function

```
void FCodecV1Encoder::EncodeColorStream(const FColor * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

AST · строки 325–365

```
327 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
329 Объявляет — FRingBuffer<FIntVector4, ColorStreamCodingHistorySize> ReconstructedHistory(ColorStreamCodingHistorySize, FIntVector4(128, 128, 128, 255));
331 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
334 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffsetBytes)
337   Объявляет — FColor& ColorValue = *(FColor*)RawElementData;
338   Объявляет — FIntVector4 Value(ColorValue.R, ColorValue.G, ColorValue.B, ColorValue.A);
340   Объявляет — FIntVector4 Prediction = ReconstructedHistory[0];
341   Объявляет — FIntVector4 Residual = FCodecV1SharedTools::SubtractVector4(Value, Prediction);
344   Объявляет — bool bEqual = (Residual == FIntVector4(0, 0, 0, 0));
345   Объявляет — int32 SkipBit = bEqual ? 1 : 0;
346   Вызывает WriteBits(SkipBit, 1)
348   Если (!bEqual)
351     Вызывает WriteInt32(EncodingContext.ResidualColorTable, Residual.X)
352     Вызывает WriteInt32(EncodingContext.ResidualColorTable, Residual.Y)
353     Вызывает WriteInt32(EncodingContext.ResidualColorTable, Residual.Z)
354     Вызывает WriteInt32(EncodingContext.ResidualColorTable, Residual.W)
358   Объявляет — FIntVector4 Reconstructed = FCodecV1SharedTools::SumVector4(Prediction, Residual);
359   Вызывает ReconstructedHistory.Push(Reconstructed)
363 Объявляет — float Quality = 0.0f;
364 Записывает в Stats значение FStreamEncodingStatistics(ByteCounter.Read(), ElementCount * sizeof(FColor), Quality)
```

<a id="sym-634944"></a>

## FCodecV1Encoder::EncodeNormalStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 367 · function

```
void FCodecV1Encoder::EncodeNormalStream(const FPackedNormal * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FHuffmanEncodeTable & Table,FStreamEncodingStatistics & Stats)
```

AST · строки 367–401

```
369 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
371 Объявляет — uint8 x = 128, y = 128, z = 128, w = 128;
373 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
376 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffsetBytes)
379   Объявляет — FPackedNormal& NormalValue = *(FPackedNormal*)RawElementData;
381   Объявляет — int8 dx = static_cast<int8>(NormalValue.Vector.X - x);
382   Объявляет — int8 dy = static_cast<int8>(NormalValue.Vector.Y - y);
383   Объявляет — int8 dz = static_cast<int8>(NormalValue.Vector.Z - z);
384   Объявляет — int8 dw = static_cast<int8>(NormalValue.Vector.W - w);
387   Вызывает WriteSymbol(Table, (uint8)dx)
388   Вызывает WriteSymbol(Table, (uint8)dy)
389   Вызывает WriteSymbol(Table, (uint8)dz)
390   Вызывает WriteSymbol(Table, (uint8)dw)
392   Записывает в x значение NormalValue.Vector.X
393   Записывает в y значение NormalValue.Vector.Y
394   Записывает в z значение NormalValue.Vector.Z
395   Записывает в w значение NormalValue.Vector.W
399 Объявляет — float Quality = 0.0f;
400 Записывает в Stats значение FStreamEncodingStatistics(ByteCounter.Read(), ElementCount * sizeof(FPackedNormal), Quality)
```

<a id="sym-634945"></a>

## FCodecV1Encoder::EncodeUVStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 403 · function

```
void FCodecV1Encoder::EncodeUVStream(const FVector2f * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

AST · строки 403–451

```
405 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
410 Объявляет — const int32 BitRange = Config.UVQuantizationBitRange;
411 Объявляет — FVector2f Range(1.0f, 1.0f);
412 Объявляет — FQuantizerVector2 Quantizer(Range, BitRange);
415 Объявляет — FUVStreamHeader Header;
416 Записывает в Header.QuantizationBits значение BitRange
417 Записывает в Header.Range значение Range
418 Вызывает WriteBytes((void*)&Header, sizeof(Header))
420 Объявляет — FRingBuffer<FIntVector, UVStreamCodingHistorySize> ReconstructedHistory(UVStreamCodingHistorySize, FIntVector(0, 0, 0));
421 Объявляет — FQualityMetric2D QualityMetric;
423 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
426 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffsetBytes)
429   Объявляет — FVector2f& UVValue = *(FVector2f*)RawElementData;
431   Объявляет — FIntVector Encoded = Quantizer.Quantize(UVValue);
433   Объявляет — FIntVector Prediction = ReconstructedHistory[0];
434   Объявляет — FIntVector Residual = Encoded - Prediction;
437   Вызывает WriteInt32(EncodingContext.ResidualUVTable, Residual.X)
438   Вызывает WriteInt32(EncodingContext.ResidualUVTable, Residual.Y)
441   Объявляет — FIntVector Reconstructed = Prediction + Residual;
442   Вызывает ReconstructedHistory.Push(Reconstructed)
445   Объявляет — FVector2f DequantReconstructed = Quantizer.Dequantize(Reconstructed);
446   Вызывает QualityMetric.Register(UVValue, DequantReconstructed)
450 Записывает в Stats значение FStreamEncodingStatistics(ByteCounter.Read(), ElementCount * sizeof(FVector2f), QualityMetric.ReadMSE())
```

<a id="sym-634946"></a>

## FCodecV1Encoder::EncodeMotionVectorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 453 · function

```
void FCodecV1Encoder::EncodeMotionVectorStream(const FVector3f * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

AST · строки 453–497

```
455 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
457 Объявляет — float QuantizationPrecision = Config.VertexQuantizationPrecision;
458 Объявляет — FQuantizerVector3 Quantizer(Config.VertexQuantizationPrecision);
461 Объявляет — FMotionVectorStreamHeader Header;
462 Записывает в Header.QuantizationPrecision значение QuantizationPrecision
463 Вызывает WriteBytes((void*)&Header, sizeof(Header))
465 Объявляет — FRingBuffer<FIntVector, MotionVectorStreamCodingHistorySize> ReconstructedHistory(MotionVectorStreamCodingHistorySize, FIntVector(0, 0, 0));
466 Объявляет — FQualityMetric QualityMetric;
468 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
471 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffsetBytes)
474   Объявляет — FVector3f& MVValue = *(FVector3f*)RawElementData;
476   Объявляет — FIntVector Encoded = Quantizer.Quantize(MVValue);
478   Объявляет — FIntVector Prediction = ReconstructedHistory[0];
479   Объявляет — FIntVector Residual = Encoded - Prediction;
482   Вызывает WriteInt32(EncodingContext.ResidualMotionVectorTable, Residual.X)
483   Вызывает WriteInt32(EncodingContext.ResidualMotionVectorTable, Residual.Y)
484   Вызывает WriteInt32(EncodingContext.ResidualMotionVectorTable, Residual.Z)
487   Объявляет — FIntVector Reconstructed = Prediction + Residual;
488   Вызывает ReconstructedHistory.Push(Reconstructed)
491   Объявляет — FVector3f DequantReconstructed = Quantizer.Dequantize(Reconstructed);
492   Вызывает QualityMetric.Register(MVValue, DequantReconstructed)
496 Записывает в Stats значение FStreamEncodingStatistics(ByteCounter.Read(), ElementCount * sizeof(FVector2f), QualityMetric.ReadMSE())
```

<a id="sym-634947"></a>

## FCodecV1Encoder::WriteCodedStreamDescription

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 498 · function

```
void FCodecV1Encoder::WriteCodedStreamDescription()
```

AST · строки 498–512

```
500 Объявляет — const FGeometryCacheVertexInfo& VertexInfo = EncodingContext.MeshData->VertexInfo;
502 Вызывает WriteBits(VertexInfo.bHasTangentX ? 1 : 0, 1)
503 Вызывает WriteBits(VertexInfo.bHasTangentZ ? 1 : 0, 1)
504 Вызывает WriteBits(VertexInfo.bHasUV0 ? 1 : 0, 1)
505 Вызывает WriteBits(VertexInfo.bHasColor0 ? 1 : 0, 1)
506 Вызывает WriteBits(VertexInfo.bHasMotionVectors ? 1 : 0, 1)
507 Вызывает WriteBits(VertexInfo.bHasImportedVertexNumbers ? 1 : 0, 1)
509 Вызывает WriteBits(VertexInfo.bConstantUV0 ? 1 : 0, 1)
510 Вызывает WriteBits(VertexInfo.bConstantColor0 ? 1 : 0, 1)
511 Вызывает WriteBits(VertexInfo.bConstantIndices ? 1 : 0, 1)
```

<a id="sym-634948"></a>

## FCodecV1Encoder::EncodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 514 · function

```
bool FCodecV1Encoder::EncodeFrameData(FMemoryWriter & Writer,const FGeometryCacheCodecEncodeArguments & Args)
```

AST · строки 514–559

```
528 Объявляет — const FGeometryCacheMeshData& MeshData = Args.MeshData;
530 Объявляет — FExperimentTimer CodingTime;
533 Объявляет — bool bPerformPrepass = true;
534 Если (bPerformPrepass)
537   Объявляет — bool bSuccess = EncodeFrameData(Writer, MeshData, /*bPrePass=*/true);
538   Если (!bSuccess)
540     Возвращает false
545 Объявляет — bool bSuccess = EncodeFrameData(Writer, MeshData, /*bPrePass=*/false);
546 Если (!bSuccess)
548   Возвращает false
552 Записывает в Statistics.DurationMs значение static_cast<float>(CodingTime.Get())
553 Записывает в Statistics.All.Quality значение 0.0f
554 Записывает в Statistics.NumVertices значение MeshData.Positions.Num()
555 Вызывает UE_LOGF(LogGeoCaStreamingCodecV1, Log, "Compressed %u vertices, %u bytes to %u bytes in %.2f milliseconds (%.2f ratio), quantizer precision: %.2f units.", Statistics.NumVertices, Statistics.All.RawNumBytes, Statistics.All.CodedNumBytes, Statistics.DurationMs, Statistics.All.CompressionRatio, Config.VertexQuantizationPrecision)
558 Возвращает true
```

<a id="sym-634949"></a>

## FCodecV1Encoder::EncodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 561 · function

```
bool FCodecV1Encoder::EncodeFrameData(FMemoryWriter & Writer,const FGeometryCacheMeshData & MeshData,bool bPrepass)
```

AST · строки 561–694

```
563 Объявляет — FHuffmanBitStreamWriter BitWriter;
565 Записывает в EncodingContext.MeshData значение &MeshData
566 Записывает в EncodingContext.Writer значение &BitWriter
567 Записывает в EncodingContext.bPrepass значение bPrepass
569 Вызывает SetPrepass(bPrepass)
571 Если (!bPrepass)
574   Вызывает WriteCodedStreamDescription()
577   Вызывает WriteTables()
580 Объявляет — const TArray<FVector3f>& Positions = MeshData.Positions;
581 Объявляет — const TArray<FVector2f>& TextureCoordinates = MeshData.TextureCoordinates;
582 Объявляет — const TArray<FPackedNormal>& TangentsX = MeshData.TangentsX;
583 Объявляет — const TArray<FPackedNormal>& TangentsZ = MeshData.TangentsZ;
584 Объявляет — const TArray<FColor>& Colors = MeshData.Colors;
585 Объявляет — const TArray<uint32>& ImportedVertexNumbers = MeshData.ImportedVertexNumbers;
587 Объявляет — const TArray<uint32>& Indices = MeshData.Indices;
588 Объявляет — const TArray<FVector3f>& MotionVectors = MeshData.MotionVectors;
590 Объявляет — const FGeometryCacheVertexInfo& VertexInfo = MeshData.VertexInfo;
596 Объявляет — uint32 MaxIndex = 0;
597 Цикл — for (int32 i = 0; i < Indices.Num(); ++i)
599   Объявляет — bool bIsInOrder = Indices[i] <= MaxIndex + 1;
600   Вызывает checkf(bIsInOrder, TEXT("Vertices are not referenced in index buffer in order. Please make sure the preprocessor has processed the mesh such that vertexes are referenced in-order, i.e. if a previously unreferenced vertex is referenced by the index list it's id will always be the next unreferenced id instead of some random unused id."))
601   Записывает в MaxIndex значение FMath::Max(Indices[i], MaxIndex)
605 Вызывает checkf(!VertexInfo.bHasMotionVectors || MotionVectors.Num() > 0, TEXT("No motion vectors while VertexInfo states otherwise"))
607 Объявляет — FBitstreamWriterByteCounter TotalByteCounter(EncodingContext.Writer);
609 Объявляет — const uint32 NumIndices = MeshData.Indices.Num();
610 Объявляет — const uint32 NumVertices = MeshData.Positions.Num();
612 Объявляет — const uint32 NumChunks = FMath::Max((NumIndices + MAX_CHUNK_INDICES - 1) / MAX_CHUNK_INDICES, (NumVertices + MAX_CHUNK_VERTICES - 1) / MAX_CHUNK_VERTICES);
613 Объявляет — TArray<uint32> ChunkOffsets;
614 Вызывает ChunkOffsets.AddUninitialized(NumChunks)
617 Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < NumChunks; ChunkIndex++)
619   Объявляет — uint32 IndexOffset = ChunkIndex * (NumIndices / NumChunks);
620   Объявляет — uint32 VertexOffset = ChunkIndex * (NumVertices / NumChunks);
621   Объявляет — uint32 NumChunkIndices = (ChunkIndex == NumChunks - 1) ? (NumIndices - IndexOffset) : (NumIndices / NumChunks);
622   Объявляет — uint32 NumChunkVertices = (ChunkIndex == NumChunks - 1) ? (NumVertices - VertexOffset) : (NumVertices / NumChunks);
624   Вызывает EncodingContext.Writer->Align()
625   Записывает в ChunkOffsets[ChunkIndex] значение EncodingContext.Writer->GetNumBytes()
627   Если (NumChunkIndices > 0 && !VertexInfo.bConstantIndices)
629     Вызывает EncodeIndexStream(&Indices[IndexOffset], Indices.GetTypeSize(), NumChunkIndices, Statistics.Indices)
632   Если (NumChunkVertices > 0)
634     Вызывает EncodePositionStream(&Positions[VertexOffset], Positions.GetTypeSize(), NumChunkVertices, Statistics.Vertices)
636     Если (VertexInfo.bHasImportedVertexNumbers)
638       Вызывает EncodeIndexStream(&ImportedVertexNumbers[VertexOffset], ImportedVertexNumbers.GetTypeSize(), NumChunkVertices, Statistics.ImportedVertexNumbers)
641     Если (VertexInfo.bHasColor0)
643       Вызывает EncodeColorStream(&Colors[VertexOffset], Colors.GetTypeSize(), NumChunkVertices, Statistics.Colors)
645     Если (VertexInfo.bHasTangentX)
647       Вызывает EncodeNormalStream(&TangentsX[VertexOffset], TangentsX.GetTypeSize(), NumChunkVertices, EncodingContext.ResidualNormalTangentXTable, Statistics.TangentX)
649     Если (VertexInfo.bHasTangentZ)
651       Вызывает EncodeNormalStream(&TangentsZ[VertexOffset], TangentsZ.GetTypeSize(), NumChunkVertices, EncodingContext.ResidualNormalTangentZTable, Statistics.TangentY)
653     Если (VertexInfo.bHasUV0)
655       Вызывает EncodeUVStream(&TextureCoordinates[VertexOffset], TextureCoordinates.GetTypeSize(), NumChunkVertices, Statistics.TexCoords)
657     Если (VertexInfo.bHasMotionVectors)
659       Вызывает EncodeMotionVectorStream(&MotionVectors[VertexOffset], MotionVectors.GetTypeSize(), NumChunkVertices, Statistics.MotionVectors)
664 Вызывает BitWriter.Close()
666 Если (!bPrepass)
669   Объявляет — FCodedFrameHeader Header = { 0 };
670   Записывает в Header.Magic значение V3_MAGIC
671   Записывает в Header.VertexCount значение (uint32)Positions.Num()
672   Записывает в Header.IndexCount значение (uint32)Indices.Num()
673   Объявляет — uint32 PayloadSize = BitWriter.GetNumBytes();
674   Записывает в Header.PayloadSize значение PayloadSize
675   Вызывает Writer.Serialize(&Header, sizeof(Header))
676   Операция — Writer << MeshData.BatchesInfo
677   Операция — Writer << MeshData.BoundingBox
678   Операция — Writer << ChunkOffsets
679   Вызывает Writer.Serialize((void*)BitWriter.GetBytes().GetData(), PayloadSize)
683 Объявляет — const uint32 TotalRawSize = sizeof(uint32) * Indices.Num() // Indices + sizeof(uint32) * ImportedVertexNumbers.Num() // Imported vertex numbers + sizeof(FVector3f) * Positions.Num() // Vertices + sizeof(FColor) * Colors.Num() // Colors + sizeof(FPackedNormal) * TangentsX.Num() // TangentX + sizeof(FPackedNormal) * TangentsZ.Num() // TangentY + sizeof(FVector2f) * TextureCoordinates.Num();
691 Записывает в Statistics.All значение FStreamEncodingStatistics(TotalByteCounter.Read() + sizeof(FCodedFrameHeader), TotalRawSize, 0.0f)
693 Возвращает true
```

<a id="sym-634950"></a>

## FCodecV1Encoder::WriteBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 697 · function

```
void FCodecV1Encoder::WriteBytes(const void * Data,int64 NumBytes)
```

AST · строки 697–711

```
699 Если (EncodingContext.bPrepass)
701   Завершает вызов без значения
704 Объявляет — const uint8* ByteData = (const uint8*)Data;
706 Цикл — for (int64 ByteIndex = 0; ByteIndex < NumBytes; ++ByteIndex)
708   Объявляет — uint32 ByteValue = *ByteData++;
709   Вызывает EncodingContext.Writer->Write(ByteValue, 8)
```

<a id="sym-634951"></a>

## FCodecV1Encoder::WriteInt32

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 714 · function

```
void FCodecV1Encoder::WriteInt32(FHuffmanEncodeTable & ValueTable,int32 Value)
```

AST · строки 714–754

```
725 Если (Value >= -2 && Value <= 1)
729   Вызывает WriteSymbol(ValueTable, Value + 2)
731 Иначе
734   Если (Value >= 0)
737     Объявляет — int32 NumRawBits = HighestSetBit(Value);
738     Объявляет — int32 Packed = 2 + NumRawBits * 2;
739     Вызывает WriteSymbol(ValueTable, Packed)
740     Объявляет — int32 RawBits = Value - (1 << NumRawBits);
741     Вызывает WriteBits(RawBits, NumRawBits)
743   Иначе
746     Объявляет — int32 NumRawBits = HighestSetBit(~Value);
747     Объявляет — int32 Packed = 3 + NumRawBits * 2;
748     Вызывает WriteSymbol(ValueTable, Packed)
749     Объявляет — int32 RawBits = Value & ~(0xFFFFFFFFu << NumRawBits);
750     Вызывает WriteBits(RawBits, NumRawBits)
```

<a id="sym-634952"></a>

## FCodecV1Encoder::SetupTables

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 756 · function

```
void FCodecV1Encoder::SetupTables()
```

AST · строки 756–769

```
760 Вызывает EncodingContext.ResidualIndicesTable.Initialize(HuffmanTableInt32SymbolCount)
761 Вызывает EncodingContext.ResidualVertexPosTable.Initialize(HuffmanTableInt32SymbolCount)
762 Вызывает EncodingContext.ResidualImportedVertexNumbersTable.Initialize(HuffmanTableInt32SymbolCount)
763 Вызывает EncodingContext.ResidualColorTable.Initialize(HuffmanTableInt32SymbolCount)
764 Вызывает EncodingContext.ResidualNormalTangentXTable.Initialize(HuffmanTableInt8SymbolCount)
765 Вызывает EncodingContext.ResidualNormalTangentZTable.Initialize(HuffmanTableInt8SymbolCount)
766 Вызывает EncodingContext.ResidualUVTable.Initialize(HuffmanTableInt32SymbolCount)
767 Вызывает EncodingContext.ResidualMotionVectorTable.Initialize(HuffmanTableInt32SymbolCount)
```

<a id="sym-634953"></a>

## FCodecV1Encoder::SetPrepass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 771 · function

```
void FCodecV1Encoder::SetPrepass(bool bPrepass)
```

AST · строки 771–810

```
773 Объявляет — const FGeometryCacheVertexInfo& VertexInfo = EncodingContext.MeshData->VertexInfo;
777 Если (!VertexInfo.bConstantIndices)
779   Вызывает EncodingContext.ResidualIndicesTable.SetPrepass(bPrepass)
782 Вызывает EncodingContext.ResidualVertexPosTable.SetPrepass(bPrepass)
784 Если (VertexInfo.bHasImportedVertexNumbers)
786   Вызывает EncodingContext.ResidualImportedVertexNumbersTable.SetPrepass(bPrepass)
788 Если (VertexInfo.bHasColor0)
790   Вызывает EncodingContext.ResidualColorTable.SetPrepass(bPrepass)
792 Если (VertexInfo.bHasTangentX)
794   Вызывает EncodingContext.ResidualNormalTangentXTable.SetPrepass(bPrepass)
796 Если (VertexInfo.bHasTangentZ)
798   Вызывает EncodingContext.ResidualNormalTangentZTable.SetPrepass(bPrepass)
800 Если (VertexInfo.bHasUV0)
802   Вызывает EncodingContext.ResidualUVTable.SetPrepass(bPrepass)
804 Если (VertexInfo.bHasMotionVectors)
806   Вызывает EncodingContext.ResidualMotionVectorTable.SetPrepass(bPrepass)
```

<a id="sym-634954"></a>

## FCodecV1Encoder::WriteTables

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 812 · function

```
void FCodecV1Encoder::WriteTables()
```

AST · строки 812–854

```
816 Объявляет — FBitstreamWriterByteCounter ByteCounter(EncodingContext.Writer);
817 Объявляет — FHuffmanBitStreamWriter& Writer = *EncodingContext.Writer;
818 Объявляет — const FGeometryCacheVertexInfo& VertexInfo = EncodingContext.MeshData->VertexInfo;
820 Если (!VertexInfo.bConstantIndices)
822   Вызывает EncodingContext.ResidualIndicesTable.Serialize(Writer)
825 Вызывает EncodingContext.ResidualVertexPosTable.Serialize(Writer)
827 Если (VertexInfo.bHasImportedVertexNumbers)
829   Вызывает EncodingContext.ResidualImportedVertexNumbersTable.Serialize(Writer)
831 Если (VertexInfo.bHasColor0)
833   Вызывает EncodingContext.ResidualColorTable.Serialize(Writer)
835 Если (VertexInfo.bHasTangentX)
837   Вызывает EncodingContext.ResidualNormalTangentXTable.Serialize(Writer)
839 Если (VertexInfo.bHasTangentZ)
841   Вызывает EncodingContext.ResidualNormalTangentZTable.Serialize(Writer)
843 Если (VertexInfo.bHasUV0)
845   Вызывает EncodingContext.ResidualUVTable.Serialize(Writer)
847 Если (VertexInfo.bHasMotionVectors)
849   Вызывает EncodingContext.ResidualMotionVectorTable.Serialize(Writer)
853 Записывает в Statistics.HuffmanTablesNumBytes значение ByteCounter.Read()
```

<a id="sym-634955"></a>

## FCodecV1Decoder::DecodeIndexStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 858 · function

```
void FCodecV1Decoder::DecodeIndexStream(FHuffmanBitStreamReader & Reader,uint32 * Stream,uint64 ElementOffset,uint32 ElementCount)
```

AST · строки 858–872

```
860 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
862 Объявляет — uint32 Value = 0;
863 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffset)
866   Объявляет — int32 DecodedResidual = ReadInt32(Reader, DecodingContext.ResidualIndicesTable);
867   Обновляет Value операцией += с DecodedResidual
870   Записывает в *(uint32*)RawElementData значение Value
```

<a id="sym-634956"></a>

## FCodecV1Decoder::DecodeMotionVectorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 874 · function

```
void FCodecV1Decoder::DecodeMotionVectorStream(FHuffmanBitStreamReader & Reader,FVector3f * Stream,uint64 ElementOffset,uint32 ElementCount)
```

AST · строки 874–897

```
877 Объявляет — FMotionVectorStreamHeader Header;
878 Вызывает ReadBytes(Reader, (void*)&Header, sizeof(Header))
880 Объявляет — FQuantizerVector3 Quantizer(Header.QuantizationPrecision);
882 Объявляет — FIntVector QuantizedValue(0, 0, 0);
884 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
886 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffset) // Walk MVs
889   Объявляет — FIntVector DecodedResidual;
890   Записывает в DecodedResidual.X значение ReadInt32(Reader, DecodingContext.ResidualMotionVectorTable)
891   Записывает в DecodedResidual.Y значение ReadInt32(Reader, DecodingContext.ResidualMotionVectorTable)
892   Записывает в DecodedResidual.Z значение ReadInt32(Reader, DecodingContext.ResidualMotionVectorTable)
894   Обновляет QuantizedValue операцией += с DecodedResidual
895   Записывает в *(FVector3f*)RawElementData значение Quantizer.Dequantize(QuantizedValue)
```

<a id="sym-634957"></a>

## FCodecV1Decoder::DecodeUVStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 899 · function

```
void FCodecV1Decoder::DecodeUVStream(FHuffmanBitStreamReader & Reader,FVector2f * Stream,uint64 ElementOffset,uint32 ElementCount)
```

AST · строки 899–921

```
902 Объявляет — FUVStreamHeader Header;
903 Вызывает ReadBytes(Reader, (void*)&Header, sizeof(Header))
905 Объявляет — FQuantizerVector2 Quantizer(Header.Range, Header.QuantizationBits);
907 Объявляет — FIntVector QuantizedValue(0, 0, 0);
909 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
911 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffset) // Walk UVs
914   Объявляет — FIntVector DecodedResidual;
915   Записывает в DecodedResidual.X значение ReadInt32(Reader, DecodingContext.ResidualUVTable)
916   Записывает в DecodedResidual.Y значение ReadInt32(Reader, DecodingContext.ResidualUVTable)
918   Обновляет QuantizedValue операцией += с DecodedResidual
919   Записывает в *(FVector2f*)RawElementData значение Quantizer.Dequantize(QuantizedValue)
```

<a id="sym-634958"></a>

## FCodecV1Decoder::DecodeNormalStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 923 · function

```
void FCodecV1Decoder::DecodeNormalStream(FHuffmanBitStreamReader & Reader,FPackedNormal * Stream,uint64 ElementOffset,uint32 ElementCount,FHuffmanDecodeTable & Table)
```

AST · строки 923–946

```
925 Объявляет — uint8 x = 128, y = 128, z = 128, w = 128;
927 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
929 Вызывает check(HUFFMAN_MAX_CODE_LENGTH * 4 <= MINIMUM_BITS_AFTER_REFILL)
931 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffset) // Walk normals
934   Вызывает Reader.Refill()
935   Обновляет x операцией += с static_cast<uint8>(Table.DecodeNoRefill(Reader))
936   Обновляет y операцией += с static_cast<uint8>(Table.DecodeNoRefill(Reader))
937   Обновляет z операцией += с static_cast<uint8>(Table.DecodeNoRefill(Reader))
938   Обновляет w операцией += с static_cast<uint8>(Table.DecodeNoRefill(Reader))
940   Объявляет — FPackedNormal* Value = (FPackedNormal*)RawElementData;
941   Записывает в Value->Vector.X значение x
942   Записывает в Value->Vector.Y значение y
943   Записывает в Value->Vector.Z значение z
944   Записывает в Value->Vector.W значение w
```

<a id="sym-634959"></a>

## FCodecV1Decoder::DecodeColorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 948 · function

```
void FCodecV1Decoder::DecodeColorStream(FHuffmanBitStreamReader & Reader,FColor * Stream,uint64 ElementOffset,uint32 ElementCount)
```

AST · строки 948–978

```
950 Объявляет — FIntVector4 QuantizedValue(128, 128, 128, 255);
952 Объявляет — const uint8* RawElementData = (const uint8*)Stream;
954 Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementCount; ++ElementIdx, RawElementData += ElementOffset)
956   Объявляет — FIntVector4 DecodedResidual(0, 0, 0, 0);
958   Объявляет — int32 SkipBit = ReadBits(Reader, 1);
960   Если (SkipBit != 1)
963     Объявляет — int32 DecodedResidualR = ReadInt32(Reader, DecodingContext.ResidualColorTable);
964     Объявляет — int32 DecodedResidualG = ReadInt32(Reader, DecodingContext.ResidualColorTable);
965     Объявляет — int32 DecodedResidualB = ReadInt32(Reader, DecodingContext.ResidualColorTable);
966     Объявляет — int32 DecodedResidualA = ReadInt32(Reader, DecodingContext.ResidualColorTable);
968     Записывает в DecodedResidual значение FIntVector4(DecodedResidualR, DecodedResidualG, DecodedResidualB, DecodedResidualA)
969     Записывает в QuantizedValue значение FCodecV1SharedTools::SumVector4(QuantizedValue, DecodedResidual)
972   Объявляет — FColor* Value = (FColor*)RawElementData;
973   Записывает в Value->R значение static_cast<uint8>(QuantizedValue.X)
974   Записывает в Value->G значение static_cast<uint8>(QuantizedValue.Y)
975   Записывает в Value->B значение static_cast<uint8>(QuantizedValue.Z)
976   Записывает в Value->A значение static_cast<uint8>(QuantizedValue.W)
```

<a id="sym-634960"></a>

## FCodecV1Decoder::DecodePositionStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 980 · function

```
void FCodecV1Decoder::DecodePositionStream(FHuffmanBitStreamReader & Reader,FVector3f * VertexStream,uint64 VertexElementOffset,uint32 VertexElementCount)
```

AST · строки 980–1008

```
983 Объявляет — FVertexStreamHeader Header;
984 Вызывает ReadBytes(Reader, (void*)&Header, sizeof(Header))
986 Объявляет — FQuantizerVector3 Quantizer(Header.QuantizationPrecision);
988 Объявляет — uint32 DecodedVertexCount = 0;
990 Объявляет — const uint8* RawElementDataVertices = (const uint8*)VertexStream;
992 Объявляет — FIntVector QuantizedValue(0, 0, 0);
995 Цикл — for (uint32 ElementIdx = 0; ElementIdx < VertexElementCount; ++ElementIdx)
998   Объявляет — const FIntVector DecodedResidual = { ReadInt32(Reader, DecodingContext.ResidualVertexPosTable), ReadInt32(Reader, DecodingContext.ResidualVertexPosTable), ReadInt32(Reader, DecodingContext.ResidualVertexPosTable) };
999   Операция — DecodedVertexCount++
1001   Обновляет QuantizedValue операцией += с DecodedResidual
1004   Объявляет — FVector3f* Value = (FVector3f*)RawElementDataVertices;
1005   Записывает в *Value значение Quantizer.Dequantize(QuantizedValue + Header.Translation)
1006   Обновляет RawElementDataVertices операцией += с VertexElementOffset
```

<a id="sym-634961"></a>

## FCodecV1Decoder::SetupAndReadTables

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1010 · function

```
void FCodecV1Decoder::SetupAndReadTables(FHuffmanBitStreamReader & Reader)
```

AST · строки 1010–1048

```
1013 Объявляет — const FGeometryCacheVertexInfo& VertexInfo = DecodingContext.MeshData->VertexInfo;
1015 Если (!VertexInfo.bConstantIndices)
1017   Вызывает DecodingContext.ResidualIndicesTable.Initialize(Reader)
1020 Вызывает DecodingContext.ResidualVertexPosTable.Initialize(Reader)
1022 Если (VertexInfo.bHasImportedVertexNumbers)
1024   Вызывает DecodingContext.ResidualImportedVertexNumbersTable.Initialize(Reader)
1026 Если (VertexInfo.bHasColor0)
1028   Вызывает DecodingContext.ResidualColorTable.Initialize(Reader)
1030 Если (VertexInfo.bHasTangentX)
1032   Вызывает DecodingContext.ResidualNormalTangentXTable.Initialize(Reader)
1034 Если (VertexInfo.bHasTangentZ)
1036   Вызывает DecodingContext.ResidualNormalTangentZTable.Initialize(Reader)
1038 Если (VertexInfo.bHasUV0)
1040   Вызывает DecodingContext.ResidualUVTable.Initialize(Reader)
1042 Если (VertexInfo.bHasMotionVectors)
1044   Вызывает DecodingContext.ResidualMotionVectorTable.Initialize(Reader)
```

<a id="sym-634962"></a>

## FCodecV1Decoder::ReadCodedStreamDescription

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1050 · function

```
void FCodecV1Decoder::ReadCodedStreamDescription(FHuffmanBitStreamReader & Reader,uint32 Version)
```

AST · строки 1050–1068

```
1052 Объявляет — FGeometryCacheVertexInfo& VertexInfo = DecodingContext.MeshData->VertexInfo;
1054 Записывает в VertexInfo значение FGeometryCacheVertexInfo()
1055 Записывает в VertexInfo.bHasTangentX значение (ReadBits(Reader, 1) == 1)
1056 Записывает в VertexInfo.bHasTangentZ значение (ReadBits(Reader, 1) == 1)
1057 Записывает в VertexInfo.bHasUV0 значение (ReadBits(Reader, 1) == 1)
1058 Записывает в VertexInfo.bHasColor0 значение (ReadBits(Reader, 1) == 1)
1059 Записывает в VertexInfo.bHasMotionVectors значение (ReadBits(Reader, 1) == 1)
1060 Если (Version >= V3_MAGIC)
1062   Записывает в VertexInfo.bHasImportedVertexNumbers значение (ReadBits(Reader, 1) == 1)
1065 Записывает в VertexInfo.bConstantUV0 значение (ReadBits(Reader, 1) == 1)
1066 Записывает в VertexInfo.bConstantColor0 значение (ReadBits(Reader, 1) == 1)
1067 Записывает в VertexInfo.bConstantIndices значение (ReadBits(Reader, 1) == 1)
```

<a id="sym-634963"></a>

## FCodecV1Decoder::InitLUT

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1071 · function

```
void FCodecV1Decoder::InitLUT()
```

AST · строки 1071–1081

```
1074 Цикл — for (int32 NumRawBits = 1; NumRawBits <= 30; NumRawBits++)
1076   Цикл — for (int32 Sign = 0; Sign <= 1; Sign++)
1078     Записывает в CachedHighBitsLUT[2 + Sign + NumRawBits * 2] значение int32(uint32(Sign ? -2 : 1) << NumRawBits)
```

<a id="sym-634964"></a>

## FCodecV1Decoder::DecodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1095 · function

```
bool FCodecV1Decoder::DecodeFrameData(FBufferReader & Reader,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 1095–1295

```
1097 Объявляет — FExperimentTimer DecodingTime;
1100 Объявляет — FCodedFrameHeader Header;
1101 Вызывает Reader.Serialize(&Header, sizeof(Header))
1103 Если (Header.Magic != V1_MAGIC && Header.Magic != V2_MAGIC && Header.Magic != V3_MAGIC)
1105   Вызывает UE_LOGF(LogGeoCaStreamingCodecV1, Error, "Incompatible bitstream found")
1106   Возвращает false
1110 Операция — Reader << OutMeshData.BatchesInfo
1111 Операция — Reader << OutMeshData.BoundingBox
1113 Объявляет — const uint32 NumIndices = Header.IndexCount;
1114 Объявляет — const uint32 NumVertices = Header.VertexCount;
1116 Объявляет — uint32 NumChunks;
1117 Объявляет — TArray<uint32, TInlineAllocator<8>> ChunkOffsets;
1119 Объявляет — bool IsChunked;
1120 Если (Header.Magic == V1_MAGIC)
1123   Записывает в IsChunked значение false
1124   Записывает в NumChunks значение 1
1126 Иначе
1128   Вызывает check(Header.Magic == V2_MAGIC || Header.Magic == V3_MAGIC)
1129   Записывает в IsChunked значение true
1130   Операция — Reader << ChunkOffsets
1131   Записывает в NumChunks значение ChunkOffsets.Num()
1134 Записывает в DecodingContext значение { 0 }
1135 Записывает в DecodingContext.MeshData значение &OutMeshData
1138 Объявляет — TArray<uint8>& Bytes = OutMeshData.TempBytes;
1139 Вызывает Bytes.SetNumUninitialized(Header.PayloadSize + 16, EAllowShrinking::No)
1140 Вызывает Reader.Serialize(Bytes.GetData(), Header.PayloadSize)
1141 Объявляет — FHuffmanBitStreamReader BitReader(Bytes.GetData(), Bytes.Num());
1144 Вызывает ReadCodedStreamDescription(BitReader, Header.Magic)
1148 Вызывает SCOPE_CYCLE_COUNTER(STAT_SetupAndReadTables)
1149 Вызывает SetupAndReadTables(BitReader)
1154 Если (!OutMeshData.VertexInfo.bConstantIndices)
1156   Вызывает OutMeshData.Indices.SetNumUninitialized(Header.IndexCount, EAllowShrinking::No)
1159 Вызывает OutMeshData.Positions.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1161 Вызывает OutMeshData.ImportedVertexNumbers.Reset(Header.VertexCount)
1162 Если (OutMeshData.VertexInfo.bHasImportedVertexNumbers)
1164   Вызывает OutMeshData.ImportedVertexNumbers.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1167 Если (OutMeshData.VertexInfo.bHasColor0)
1169   Вызывает OutMeshData.Colors.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1171 Иначе
1173   Вызывает OutMeshData.Colors.SetNumZeroed(Header.VertexCount, EAllowShrinking::No)
1176 Если (OutMeshData.VertexInfo.bHasTangentX)
1178   Вызывает OutMeshData.TangentsX.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1180 Иначе
1182   Вызывает OutMeshData.TangentsX.SetNumZeroed(Header.VertexCount, EAllowShrinking::No)
1185 Если (OutMeshData.VertexInfo.bHasTangentZ)
1187   Вызывает OutMeshData.TangentsZ.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1189 Иначе
1191   Вызывает OutMeshData.TangentsZ.SetNumZeroed(Header.VertexCount, EAllowShrinking::No)
1194 Если (OutMeshData.VertexInfo.bHasUV0)
1196   Вызывает OutMeshData.TextureCoordinates.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1198 Иначе
1200   Вызывает OutMeshData.TextureCoordinates.SetNumZeroed(Header.VertexCount, EAllowShrinking::No)
1203 Если (OutMeshData.VertexInfo.bHasMotionVectors)
1205   Вызывает OutMeshData.MotionVectors.SetNumUninitialized(Header.VertexCount, EAllowShrinking::No)
1207 Иначе
1209   Вызывает OutMeshData.MotionVectors.SetNumZeroed(Header.VertexCount, EAllowShrinking::No)
1215 Вызывает ParallelFor(NumChunks, [this, NumChunks, NumIndices, NumVertices, IsChunked, &Bytes, &BitReader, &ChunkOffsets, &OutMeshData](int32 ChunkIndex) { SCOPE_CYCLE_COUNTER(STAT_CodecV1Decoder); uint32 IndexOffset = 0; uint32 VertexOffset = 0; uint32 NumChunkIndices = NumIndices; uint32 NumChunkVertices = NumVertices; uint32 ChunkOffset = 0; if (IsChunked) { IndexOffset = (uint32)ChunkIndex * (NumIndices / NumChunks); VertexOffset = (uint32)ChunkIndex * (NumVertices / NumChunks); NumChunkIndices = (ChunkIndex + 1 == NumChunks) ? (NumIndices - IndexOffset) : (NumIndices / NumChunks); NumChunkVertices = (ChunkIndex + 1 == NumChunks) ? (NumVertices - VertexOffset) : (NumVertices / NumChunks); ChunkOffset = ChunkOffsets[ChunkIndex]; } FHuffmanBitStreamReader ReaderObj(Bytes.GetData() + ChunkOffset, Bytes.Num() - ChunkOffset); FHuffmanBitStreamReader& ChunkReader = IsChunked ? ReaderObj : BitReader; if (NumChunkIndices > 0 && !OutMeshData.VertexInfo.bConstantIndices) { SCOPE_CYCLE_COUNTER(STAT_DecodeIndexStream); DecodeIndexStream(ChunkReader, &OutMeshData.Indices[IndexOffset], OutMeshData.Indices.GetTypeSize(), NumChunkIndices); } if (NumChunkVertices > 0) { { SCOPE_CYCLE_COUNTER(STAT_DecodePositionStream); DecodePositionStream(ChunkReader, &OutMeshData.Positions[VertexOffset], OutMeshData.Positions.GetTypeSize(), NumChunkVertices); } if (OutMeshData.VertexInfo.bHasImportedVertexNumbers) { SCOPE_CYCLE_COUNTER(STAT_DecodeImportedVertexNumbersStream); DecodeIndexStream(ChunkReader, &OutMeshData.ImportedVertexNumbers[VertexOffset], OutMeshData.ImportedVertexNumbers.GetTypeSize(), NumChunkVertices); } if (OutMeshData.VertexInfo.bHasColor0) { SCOPE_CYCLE_COUNTER(STAT_DecodeColorStream); DecodeColorStream(ChunkReader, &OutMeshData.Colors[VertexOffset], OutMeshData.Colors.GetTypeSize(), NumChunkVertices); } if (OutMeshData.VertexInfo.bHasTangentX) { SCOPE_CYCLE_COUNTER(STAT_DecodeTangentXStream); DecodeNormalStream(ChunkReader, &OutMeshData.TangentsX[VertexOffset], OutMeshData.TangentsX.GetTypeSize(), NumChunkVertices, DecodingContext.ResidualNormalTangentXTable); } if (OutMeshData.VertexInfo.bHasTangentZ) { SCOPE_CYCLE_COUNTER(STAT_DecodeTangentZStream); DecodeNormalStream(ChunkReader, &OutMeshData.TangentsZ[VertexOffset], OutMeshData.TangentsZ.GetTypeSize(), NumChunkVertices, DecodingContext.ResidualNormalTangentZTable); } if (OutMeshData.VertexInfo.bHasUV0) { SCOPE_CYCLE_COUNTER(STAT_DecodeUVStream); DecodeUVStream(ChunkReader, &OutMeshData.TextureCoordinates[VertexOffset], OutMeshData.TextureCoordinates.GetTypeSize(), NumChunkVertices); } if (OutMeshData.VertexInfo.bHasMotionVectors) { SCOPE_CYCLE_COUNTER(STAT_DecodeMotionVectorStream); DecodeMotionVectorStream(ChunkReader, &OutMeshData.MotionVectors[VertexOffset], OutMeshData.MotionVectors.GetTypeSize(), NumChunkVertices); } } })
1288 Если (CVarCodecDebug.GetValueOnAnyThread() == 1)
1290   Объявляет — const float TimeFloat = static_cast<float>(DecodingTime.Get());
1291   Вызывает UE_LOGF(LogGeoCaStreamingCodecV1, Log, "Decoded frame with %i vertices in %.2f milliseconds.", NumVertices, TimeFloat)
1294 Возвращает true
```

<a id="sym-634965"></a>

## FCodecV1Decoder::DecodeFrameData::__anon8b68b7a70102

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1216 · function

```
FCodecV1Decoder::DecodeFrameData::__anon8b68b7a70102(int32 ChunkIndex)
```

Лямбда AST · строки 1216–1286

```
1215 Захват лямбды — [this, NumChunks, NumIndices, NumVertices, IsChunked, &Bytes, &BitReader, &ChunkOffsets, &OutMeshData]
1217 Вызывает SCOPE_CYCLE_COUNTER(STAT_CodecV1Decoder)
1219 Объявляет — uint32 IndexOffset = 0;
1220 Объявляет — uint32 VertexOffset = 0;
1221 Объявляет — uint32 NumChunkIndices = NumIndices;
1222 Объявляет — uint32 NumChunkVertices = NumVertices;
1224 Объявляет — uint32 ChunkOffset = 0;
1225 Если (IsChunked)
1227   Записывает в IndexOffset значение (uint32)ChunkIndex * (NumIndices / NumChunks)
1228   Записывает в VertexOffset значение (uint32)ChunkIndex * (NumVertices / NumChunks)
1229   Записывает в NumChunkIndices значение (ChunkIndex + 1 == NumChunks) ? (NumIndices - IndexOffset) : (NumIndices / NumChunks)
1230   Записывает в NumChunkVertices значение (ChunkIndex + 1 == NumChunks) ? (NumVertices - VertexOffset) : (NumVertices / NumChunks)
1231   Записывает в ChunkOffset значение ChunkOffsets[ChunkIndex]
1234 Объявляет — FHuffmanBitStreamReader ReaderObj(Bytes.GetData() + ChunkOffset, Bytes.Num() - ChunkOffset);
1235 Объявляет — FHuffmanBitStreamReader& ChunkReader = IsChunked ? ReaderObj : BitReader;
1237 Если (NumChunkIndices > 0 && !OutMeshData.VertexInfo.bConstantIndices)
1239   Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeIndexStream)
1240   Вызывает DecodeIndexStream(ChunkReader, &OutMeshData.Indices[IndexOffset], OutMeshData.Indices.GetTypeSize(), NumChunkIndices)
1243 Если (NumChunkVertices > 0)
1246   Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodePositionStream)
1247   Вызывает DecodePositionStream(ChunkReader, &OutMeshData.Positions[VertexOffset], OutMeshData.Positions.GetTypeSize(), NumChunkVertices)
1250   Если (OutMeshData.VertexInfo.bHasImportedVertexNumbers)
1252     Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeImportedVertexNumbersStream)
1253     Вызывает DecodeIndexStream(ChunkReader, &OutMeshData.ImportedVertexNumbers[VertexOffset], OutMeshData.ImportedVertexNumbers.GetTypeSize(), NumChunkVertices)
1256   Если (OutMeshData.VertexInfo.bHasColor0)
1258     Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeColorStream)
1259     Вызывает DecodeColorStream(ChunkReader, &OutMeshData.Colors[VertexOffset], OutMeshData.Colors.GetTypeSize(), NumChunkVertices)
1262   Если (OutMeshData.VertexInfo.bHasTangentX)
1264     Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeTangentXStream)
1265     Вызывает DecodeNormalStream(ChunkReader, &OutMeshData.TangentsX[VertexOffset], OutMeshData.TangentsX.GetTypeSize(), NumChunkVertices, DecodingContext.ResidualNormalTangentXTable)
1268   Если (OutMeshData.VertexInfo.bHasTangentZ)
1270     Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeTangentZStream)
1271     Вызывает DecodeNormalStream(ChunkReader, &OutMeshData.TangentsZ[VertexOffset], OutMeshData.TangentsZ.GetTypeSize(), NumChunkVertices, DecodingContext.ResidualNormalTangentZTable)
1274   Если (OutMeshData.VertexInfo.bHasUV0)
1276     Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeUVStream)
1277     Вызывает DecodeUVStream(ChunkReader, &OutMeshData.TextureCoordinates[VertexOffset], OutMeshData.TextureCoordinates.GetTypeSize(), NumChunkVertices)
1280   Если (OutMeshData.VertexInfo.bHasMotionVectors)
1282     Вызывает SCOPE_CYCLE_COUNTER(STAT_DecodeMotionVectorStream)
1283     Вызывает DecodeMotionVectorStream(ChunkReader, &OutMeshData.MotionVectors[VertexOffset], OutMeshData.MotionVectors.GetTypeSize(), NumChunkVertices)
```

<a id="sym-634966"></a>

## FCodecV1Decoder::ReadBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1297 · function

```
void FCodecV1Decoder::ReadBytes(FHuffmanBitStreamReader & Reader,void * Data,uint32 NumBytes)
```

AST · строки 1297–1306

```
1299 Объявляет — uint8* ByteData = (uint8*)Data;
1301 Цикл — for (int64 ByteIndex = 0; ByteIndex < NumBytes; ++ByteIndex)
1303   Объявляет — const uint32 ByteValue = Reader.Read(8);
1304   Записывает в *ByteData++ значение ByteValue & 255
```

<a id="sym-634967"></a>

## FCodecV1Decoder::ReadInt32

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.cpp, строка 1308 · function

```
int32 FCodecV1Decoder::ReadInt32(FHuffmanBitStreamReader & Reader,FHuffmanDecodeTable & ValueTable)
```

AST · строки 1308–1323

```
1311 Объявляет — const int32 Packed = ReadSymbol(Reader, ValueTable);
1312 Если (Packed < 4)
1315   Возвращает Packed - 2
1317 Иначе
1320   Объявляет — int32 NumRawBits = (Packed - 2) >> 1;
1321   Возвращает ReadBitsNoRefill(Reader, NumRawBits) + CachedHighBitsLUT[Packed]
```

<a id="sym-634968"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeoCaStreamingCodecV1,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-634969"></a>

## FQualityMetric2D::FQualityMetric2D

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 19 · function

```
FQualityMetric2D::FQualityMetric2D()
```

AST · строки 19–21

```
19 Инициализирует — : SumSquaredX(0.0), SumSquaredY(0.0), Num(0)
20 Пустое тело функции.
```

<a id="sym-634970"></a>

## FQualityMetric2D::Register

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 23 · function

```
void FQualityMetric2D::Register(const FVector2f & Coded,const FVector2f & Original)
```

AST · строки 23–28

```
25 Обновляет SumSquaredX операцией += с (Original.X - Coded.X)*(Original.X - Coded.X)
26 Обновляет SumSquaredY операцией += с (Original.Y - Coded.Y)*(Original.Y - Coded.Y)
27 Операция — Num++
```

<a id="sym-634971"></a>

## FQualityMetric2D::ReadMSE

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 31 · function

```
float FQualityMetric2D::ReadMSE()
```

AST · строки 31–35

```
33 Объявляет — FVector2f MSE(static_cast<float>(SumSquaredX / static_cast<double>(Num)), static_cast<float>(SumSquaredY / static_cast<double>(Num)));
34 Возвращает (MSE.X + MSE.Y) / 2.0f
```

<a id="sym-634972"></a>

## FQualityMetric::FQualityMetric

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 48 · function

```
FQualityMetric::FQualityMetric()
```

AST · строки 48–50

```
48 Инициализирует — : SumSquaredX(0.0), SumSquaredY(0.0), SumSquaredZ(0.0), Num(0)
49 Пустое тело функции.
```

<a id="sym-634973"></a>

## FQualityMetric::Register

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 52 · function

```
void FQualityMetric::Register(const FVector3f & Coded,const FVector3f & Original)
```

AST · строки 52–58

```
54 Обновляет SumSquaredX операцией += с (Original.X - Coded.X)*(Original.X - Coded.X)
55 Обновляет SumSquaredY операцией += с (Original.Y - Coded.Y)*(Original.Y - Coded.Y)
56 Обновляет SumSquaredZ операцией += с (Original.Z - Coded.Z)*(Original.Z - Coded.Z)
57 Операция — Num++
```

<a id="sym-634974"></a>

## FQualityMetric::ReadMSE

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 61 · function

```
float FQualityMetric::ReadMSE()
```

AST · строки 61–65

```
63 Объявляет — FVector3f MSE(static_cast<float>(SumSquaredX / static_cast<double>(Num)), static_cast<float>(SumSquaredY / static_cast<double>(Num)), static_cast<float>(SumSquaredZ / static_cast<double>(Num)));
64 Возвращает (MSE.X + MSE.Y + MSE.Z) / 3.0f
```

<a id="sym-634975"></a>

## FCodecV1EncoderConfig::DefaultConfig

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 108 · function

```
FCodecV1EncoderConfig FCodecV1EncoderConfig::DefaultConfig()
```

AST · строки 108–114

```
110 Объявляет — FCodecV1EncoderConfig Config;
111 Записывает в Config.UVQuantizationBitRange значение 10
112 Записывает в Config.VertexQuantizationPrecision значение 0.01f
113 Возвращает Config
```

<a id="sym-634976"></a>

## FCodecV1SharedTools::SumVector4

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 153 · function

```
FIntVector4 FCodecV1SharedTools::SumVector4(const FIntVector4 & First,const FIntVector4 & Second)
```

Возвращает результат FIntVector4 с аргументами First.X + Second.X, First.Y + Second.Y, First.Z + Second.Z, First.W + Second.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FIntVector4(First.X + Second.X, First.Y + Second.Y, First.Z + Second.Z, First.W + Second.W)
```

<a id="sym-634977"></a>

## FCodecV1SharedTools::SubtractVector4

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 159 · function

```
FIntVector4 FCodecV1SharedTools::SubtractVector4(const FIntVector4 & First,const FIntVector4 & Second)
```

Возвращает результат FIntVector4 с аргументами First.X - Second.X, First.Y - Second.Y, First.Z - Second.Z, First.W - Second.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FIntVector4(First.X - Second.X, First.Y - Second.Y, First.Z - Second.Z, First.W - Second.W)
```

<a id="sym-634978"></a>

## FStreamEncodingStatistics::FStreamEncodingStatistics

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 173 · function

```
FStreamEncodingStatistics::FStreamEncodingStatistics()
```

AST · строки 173–173

```
173 Инициализирует — : CodedNumBytes(0), RawNumBytes(0), CompressionRatio(0.0f), Quality(0.0f)
173 Пустое тело функции.
```

<a id="sym-634979"></a>

## FStreamEncodingStatistics::FStreamEncodingStatistics

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 175 · function

```
FStreamEncodingStatistics::FStreamEncodingStatistics(uint32 SetCodedNumBytes,uint32 SetRawNumBytes,float SetQuality)
```

AST · строки 175–178

```
175 Инициализирует — : CodedNumBytes(SetCodedNumBytes), RawNumBytes(SetRawNumBytes), Quality(SetQuality)
177 Записывает в CompressionRatio значение static_cast<float>(RawNumBytes) / static_cast<float>(CodedNumBytes)
```

<a id="sym-634980"></a>

## FCodecV1Encoder::FCodecV1Encoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 185 · prototype

```
FCodecV1Encoder::FCodecV1Encoder()
```

[Разбор связанной реализации](symbols-0635.md#sym-634939)

<a id="sym-634981"></a>

## FCodecV1Encoder::FCodecV1Encoder

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 186 · prototype

```
FCodecV1Encoder::FCodecV1Encoder(const FCodecV1EncoderConfig & Config)
```

[Разбор связанной реализации](symbols-0635.md#sym-634940)

<a id="sym-634982"></a>

## FCodecV1Encoder::EncodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 194 · prototype

```
bool FCodecV1Encoder::EncodeFrameData(FMemoryWriter & Writer,const FGeometryCacheCodecEncodeArguments & Args)
```

[Разбор связанной реализации](symbols-0635.md#sym-634948)

Комментарий исходника

```
Encode a frame and write the bitstream

@param Writer - Writer for the output bit stream
@param Args - Encoding arguments
```

<a id="sym-634983"></a>

## FCodecV1Encoder::EncodeFrameData

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 198 · prototype

```
bool FCodecV1Encoder::EncodeFrameData(FMemoryWriter & Writer,const FGeometryCacheMeshData & MeshData,bool bPrepass)
```

[Разбор связанной реализации](symbols-0635.md#sym-634949)

Комментарий исходника

```
Encode a single frame in or not in prepass mode and write to the bitstream
```

<a id="sym-634984"></a>

## FCodecV1Encoder::EncodeIndexStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 201 · prototype

```
void FCodecV1Encoder::EncodeIndexStream(const uint32 * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

[Разбор связанной реализации](symbols-0635.md#sym-634941)

Комментарий исходника

```
Encode a buffer with vertex indices
```

<a id="sym-634985"></a>

## FCodecV1Encoder::EncodePositionStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 203 · prototype

```
void FCodecV1Encoder::EncodePositionStream(const FVector3f * VertexStream,uint64 VertexElementOffset,uint32 VertexElementCount,FStreamEncodingStatistics & Stats)
```

[Разбор связанной реализации](symbols-0635.md#sym-634942)

Комментарий исходника

```
Encode a buffer with vertex positions
```

<a id="sym-634986"></a>

## FCodecV1Encoder::EncodeColorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 205 · prototype

```
void FCodecV1Encoder::EncodeColorStream(const FColor * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

[Разбор связанной реализации](symbols-0635.md#sym-634943)

Комментарий исходника

```
Encode a buffer with vertex colors
```

<a id="sym-634987"></a>

## FCodecV1Encoder::EncodeNormalStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 207 · prototype

```
void FCodecV1Encoder::EncodeNormalStream(const FPackedNormal * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FHuffmanEncodeTable & Table,FStreamEncodingStatistics & Stats)
```

[Разбор связанной реализации](symbols-0635.md#sym-634944)

Комментарий исходника

```
Encode a buffer with vertex normals
```

<a id="sym-634988"></a>

## FCodecV1Encoder::EncodeUVStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 209 · prototype

```
void FCodecV1Encoder::EncodeUVStream(const FVector2f * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

[Разбор связанной реализации](symbols-0635.md#sym-634945)

Комментарий исходника

```
Encode a buffer with vertex texture coordinates
```

<a id="sym-634989"></a>

## FCodecV1Encoder::EncodeMotionVectorStream

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 211 · prototype

```
void FCodecV1Encoder::EncodeMotionVectorStream(const FVector3f * Stream,uint64 ElementOffsetBytes,uint32 ElementCount,FStreamEncodingStatistics & Stats)
```

[Разбор связанной реализации](symbols-0635.md#sym-634946)

Комментарий исходника

```
Encode a buffer with vertex motion vectors
```

<a id="sym-634990"></a>

## FCodecV1Encoder::FindModeAndPredictVertex

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 214 · prototype

```
FIntVector FCodecV1Encoder::FindModeAndPredictVertex(const FIntVector & ValueToCode,uint32 CornerIndex,uint32 PreviousTriangleRotationOffsets[3],FRingBuffer<FIntVector,VertexStreamCodingVertexHistorySize> & ReconstructedVertexHistory,uint32 & ChosenMode)
```

Комментарий исходника

```
Find the best prediction mode for a vertex position and predict according to that mode
```

<a id="sym-634991"></a>

## FCodecV1Encoder::SetupTables

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 217 · prototype

```
void FCodecV1Encoder::SetupTables()
```

[Разбор связанной реализации](symbols-0635.md#sym-634952)

Комментарий исходника

```
Setup and write the Huffman coding tables
```

<a id="sym-634992"></a>

## FCodecV1Encoder::WriteTables

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 218 · prototype

```
void FCodecV1Encoder::WriteTables()
```

[Разбор связанной реализации](symbols-0635.md#sym-634954)

<a id="sym-634993"></a>

## FCodecV1Encoder::SetPrepass

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 221 · prototype

```
void FCodecV1Encoder::SetPrepass(bool bPrepass)
```

[Разбор связанной реализации](symbols-0635.md#sym-634953)

Комментарий исходника

```
Set the prepass mode to Huffman tables and any other internal state
```

<a id="sym-634994"></a>

## FCodecV1Encoder::WriteBytes

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 224 · prototype

```
void FCodecV1Encoder::WriteBytes(const void * Data,int64 Num)
```

[Разбор связанной реализации](symbols-0635.md#sym-634950)

Комментарий исходника

```
Write a given number of bytes to the bit stream using the Huffman bit writer
```

<a id="sym-634995"></a>

## FCodecV1Encoder::WriteInt32

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 227 · prototype

```
void FCodecV1Encoder::WriteInt32(FHuffmanEncodeTable & ValueTable,int32 Value)
```

[Разбор связанной реализации](symbols-0635.md#sym-634951)

Комментарий исходника

```
Write a 32-bit signed value from the bit stream using a Huffman coder
```

<a id="sym-634996"></a>

## FCodecV1Encoder::WriteBits

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 230 · function

```
void FCodecV1Encoder::WriteBits(int32 Data,uint32 NumBits)
```

AST · строки 230–238

```
232 Если (EncodingContext.bPrepass)
234   Завершает вызов без значения
237 Вызывает EncodingContext.Writer->Write(Data, NumBits)
```

<a id="sym-634997"></a>

## FCodecV1Encoder::WriteSymbol

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 241 · function

```
void FCodecV1Encoder::WriteSymbol(FHuffmanEncodeTable & table,int32 symbol)
```

Передаёт управление table.Encode с аргументами *EncodingContext.Writer, symbol. Сам вызов записан как отдельная инструкция.

AST · строки 241–245

```
244 Вызывает table.Encode(*EncodingContext.Writer, symbol)
```

<a id="sym-634998"></a>

## FCodecV1Encoder::HighestSetBit

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 248 · function

```
int32 FCodecV1Encoder::HighestSetBit(uint32 Value)
```

AST · строки 248–252

```
250 Вызывает check(Value != 0)
251 Возвращает FPlatformMath::FloorLog2(Value)
```

<a id="sym-634999"></a>

## FCodecV1Encoder::WriteCodedStreamDescription

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 255 · prototype

```
void FCodecV1Encoder::WriteCodedStreamDescription()
```

[Разбор связанной реализации](symbols-0635.md#sym-634947)

Комментарий исходника

```
Write which streams are coded in the bit stream
```

<a id="sym-635000"></a>

## FCodecV1Encoder::FEncoderStatistics::FEncoderStatistics

Plugins/Runtime/GeometryCache/Source/GeometryCache/Private/CodecV1.h, строка 266 · function

```
FCodecV1Encoder::FEncoderStatistics::FEncoderStatistics()
```

AST · строки 266–266

```
266 Инициализирует — : NumVertices(0), DurationMs(0.0f), HuffmanTablesNumBytes(0)
266 Пустое тело функции.
```

