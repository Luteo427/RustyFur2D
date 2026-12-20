# Записи 1934001–1935000

[По модулям](README.md) · [Предыдущий том](symbols-1934.md) · [Следующий том](symbols-1936.md)

<a id="sym-1934001"></a>

## llvm::sys::path::reverse_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 89 · prototype

```
reverse_iterator & llvm::sys::path::reverse_iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934002"></a>

## llvm::sys::path::reverse_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 90 · prototype

```
reverse_iterator & llvm::sys::path::reverse_iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934003"></a>

## llvm::sys::path::reverse_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 91 · prototype

```
bool llvm::sys::path::reverse_iterator::operator ==(const reverse_iterator & RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934004"></a>

## llvm::sys::path::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 97 · prototype

```
const_iterator llvm::sys::path::begin(StringRef path)
```

Комментарий исходника

```
@brief Get begin iterator over \a path.
@param path Input path.
@returns Iterator initialized with the first component of \a path.
```

<a id="sym-1934005"></a>

## llvm::sys::path::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 102 · prototype

```
const_iterator llvm::sys::path::end(StringRef path)
```

Комментарий исходника

```
@brief Get end iterator over \a path.
@param path Input path.
@returns Iterator initialized to the end of \a path.
```

<a id="sym-1934006"></a>

## llvm::sys::path::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 107 · prototype

```
reverse_iterator llvm::sys::path::rbegin(StringRef path)
```

Комментарий исходника

```
@brief Get reverse begin iterator over \a path.
@param path Input path.
@returns Iterator initialized with the first reverse component of \a path.
```

<a id="sym-1934007"></a>

## llvm::sys::path::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 112 · prototype

```
reverse_iterator llvm::sys::path::rend(StringRef path)
```

Комментарий исходника

```
@brief Get reverse end iterator over \a path.
@param path Input path.
@returns Iterator initialized to the reverse end of \a path.
```

<a id="sym-1934008"></a>

## llvm::sys::path::remove_filename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 128 · prototype

```
void llvm::sys::path::remove_filename(SmallVectorImpl<char> & path)
```

Комментарий исходника

```
@brief Remove the last component from \a path unless it is the root dir.

@code
directory/filename.cpp => directory/
directory/             => directory
filename.cpp           => <empty>
/                      => /
@endcode

@param path A path that is modified to not have a file component.
```

<a id="sym-1934009"></a>

## llvm::sys::path::replace_extension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 142 · prototype

```
void llvm::sys::path::replace_extension(SmallVectorImpl<char> & path,const Twine & extension)
```

Комментарий исходника

```
@brief Replace the file extension of \a path with \a extension.

@code
./filename.cpp => ./filename.extension
./filename     => ./filename.extension
./             => ./.extension
@endcode

@param path A path that has its extension replaced with \a extension.
@param extension The extension to be added. It may be empty. It may also
optionally start with a '.', if it does not, one will be
prepended.
```

<a id="sym-1934010"></a>

## llvm::sys::path::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 154 · prototype

```
void llvm::sys::path::append(SmallVectorImpl<char> & path,const Twine & a,const Twine & b="",const Twine & c="",const Twine & d="")
```

Комментарий исходника

```
@brief Append to path.

@code
/foo  + bar/f => /foo/bar/f
/foo/ + bar/f => /foo/bar/f
foo   + bar/f => foo/bar/f
@endcode

@param path Set to \a path + \a component.
@param a The component to be appended to \a path.
```

<a id="sym-1934011"></a>

## llvm::sys::path::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 170 · prototype

```
void llvm::sys::path::append(SmallVectorImpl<char> & path,const_iterator begin,const_iterator end)
```

Комментарий исходника

```
@brief Append to path.

@code
/foo  + [bar,f] => /foo/bar/f
/foo/ + [bar,f] => /foo/bar/f
foo   + [bar,f] => foo/bar/f
@endcode

@param path Set to \a path + [\a begin, \a end).
@param begin Start of components to append.
@param end One past the end of components to append.
```

<a id="sym-1934012"></a>

## llvm::sys::path::native

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 183 · prototype

```
void llvm::sys::path::native(const Twine & path,SmallVectorImpl<char> & result)
```

Комментарий исходника

```
Convert path to the native form. This is used to give paths to users and
operating system calls in the platform's normal way. For example, on Windows
all '/' are converted to '\'.

@param path A path that is transformed to native format.
@param result Holds the result of the transformation.
```

<a id="sym-1934013"></a>

## llvm::sys::path::native

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 190 · prototype

```
void llvm::sys::path::native(SmallVectorImpl<char> & path)
```

Комментарий исходника

```
Convert path to the native form in place. This is used to give paths to
users and operating system calls in the platform's normal way. For example,
on Windows all '/' are converted to '\'.

@param path A path that is transformed to native format.
```

<a id="sym-1934014"></a>

## llvm::sys::path::root_name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 206 · prototype

```
StringRef llvm::sys::path::root_name(StringRef path)
```

Комментарий исходника

```
@brief Get root name.

@code
//net/hello => //net
c:/hello    => c: (on Windows, on other platforms nothing)
/hello      => <empty>
@endcode

@param path Input path.
@result The root name of \a path if it has one, otherwise "".
```

<a id="sym-1934015"></a>

## llvm::sys::path::root_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 219 · prototype

```
StringRef llvm::sys::path::root_directory(StringRef path)
```

Комментарий исходника

```
@brief Get root directory.

@code
/goo/hello => /
c:/hello   => /
d/file.txt => <empty>
@endcode

@param path Input path.
@result The root directory of \a path if it has one, otherwise
"".
```

<a id="sym-1934016"></a>

## llvm::sys::path::root_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 227 · prototype

```
StringRef llvm::sys::path::root_path(StringRef path)
```

Комментарий исходника

```
@brief Get root path.

Equivalent to root_name + root_directory.

@param path Input path.
@result The root path of \a path if it has one, otherwise "".
```

<a id="sym-1934017"></a>

## llvm::sys::path::relative_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 239 · prototype

```
StringRef llvm::sys::path::relative_path(StringRef path)
```

Комментарий исходника

```
@brief Get relative path.

@code
C:\hello\world => hello\world
foo/bar        => foo/bar
/foo/bar       => foo/bar
@endcode

@param path Input path.
@result The path starting after root_path if one exists, otherwise "".
```

<a id="sym-1934018"></a>

## llvm::sys::path::parent_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 251 · prototype

```
StringRef llvm::sys::path::parent_path(StringRef path)
```

Комментарий исходника

```
@brief Get parent path.

@code
/          => <empty>
/foo       => /
foo/../bar => foo/..
@endcode

@param path Input path.
@result The parent path of \a path if one exists, otherwise "".
```

<a id="sym-1934019"></a>

## llvm::sys::path::filename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 265 · prototype

```
StringRef llvm::sys::path::filename(StringRef path)
```

Комментарий исходника

```
@brief Get filename.

@code
/foo.txt    => foo.txt
.          => .
..         => ..
/          => /
@endcode

@param path Input path.
@result The filename part of \a path. This is defined as the last component
of \a path.
```

<a id="sym-1934020"></a>

## llvm::sys::path::stem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 283 · prototype

```
StringRef llvm::sys::path::stem(StringRef path)
```

Комментарий исходника

```
@brief Get stem.

If filename contains a dot but not solely one or two dots, result is the
substring of filename ending at (but not including) the last dot. Otherwise
it is filename.

@code
/foo/bar.txt => bar
/foo/bar     => bar
/foo/.txt    => <empty>
/foo/.       => .
/foo/..      => ..
@endcode

@param path Input path.
@result The stem of \a path.
```

<a id="sym-1934021"></a>

## llvm::sys::path::extension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 299 · prototype

```
StringRef llvm::sys::path::extension(StringRef path)
```

Комментарий исходника

```
@brief Get extension.

If filename contains a dot but not solely one or two dots, result is the
substring of filename starting at (and including) the last dot, and ending
at the end of \a path. Otherwise "".

@code
/foo/bar.txt => .txt
/foo/bar     => <empty>
/foo/.txt    => .txt
@endcode

@param path Input path.
@result The extension of \a path.
```

<a id="sym-1934022"></a>

## llvm::sys::path::is_separator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 305 · prototype

```
bool llvm::sys::path::is_separator(char value)
```

Комментарий исходника

```
@brief Check whether the given char is a path separator on the host OS.

@param value a character
@result true if \a value is a path separator character on the host OS
```

<a id="sym-1934023"></a>

## llvm::sys::path::get_separator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 310 · prototype

```
StringRef llvm::sys::path::get_separator()
```

Комментарий исходника

```
@brief Return the preferred separator for this platform.

@result StringRef of the preferred separator, null-terminated.
```

<a id="sym-1934024"></a>

## llvm::sys::path::system_temp_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 321 · prototype

```
void llvm::sys::path::system_temp_directory(bool erasedOnReboot,SmallVectorImpl<char> & result)
```

Комментарий исходника

```
@brief Get the typical temporary directory for the system, e.g.,
"/var/tmp" or "C:/TEMP"

@param erasedOnReboot Whether to favor a path that is erased on reboot
rather than one that potentially persists longer. This parameter will be
ignored if the user or system has set the typical environment variable
(e.g., TEMP on Windows, TMPDIR on *nix) to specify a temporary directory.

@param result Holds the resulting path name.
```

<a id="sym-1934025"></a>

## llvm::sys::path::home_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 327 · prototype

```
bool llvm::sys::path::home_directory(SmallVectorImpl<char> & result)
```

Комментарий исходника

```
@brief Get the user's home directory.

@param result Holds the resulting path name.
@result True if a home directory is set, false otherwise.
```

<a id="sym-1934026"></a>

## llvm::sys::path::has_root_name

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 335 · prototype

```
bool llvm::sys::path::has_root_name(const Twine & path)
```

Комментарий исходника

```
@brief Has root name?

root_name != ""

@param path Input path.
@result True if the path has a root name, false otherwise.
```

<a id="sym-1934027"></a>

## llvm::sys::path::has_root_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 343 · prototype

```
bool llvm::sys::path::has_root_directory(const Twine & path)
```

Комментарий исходника

```
@brief Has root directory?

root_directory != ""

@param path Input path.
@result True if the path has a root directory, false otherwise.
```

<a id="sym-1934028"></a>

## llvm::sys::path::has_root_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 351 · prototype

```
bool llvm::sys::path::has_root_path(const Twine & path)
```

Комментарий исходника

```
@brief Has root path?

root_path != ""

@param path Input path.
@result True if the path has a root path, false otherwise.
```

<a id="sym-1934029"></a>

## llvm::sys::path::has_relative_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 359 · prototype

```
bool llvm::sys::path::has_relative_path(const Twine & path)
```

Комментарий исходника

```
@brief Has relative path?

relative_path != ""

@param path Input path.
@result True if the path has a relative path, false otherwise.
```

<a id="sym-1934030"></a>

## llvm::sys::path::has_parent_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 367 · prototype

```
bool llvm::sys::path::has_parent_path(const Twine & path)
```

Комментарий исходника

```
@brief Has parent path?

parent_path != ""

@param path Input path.
@result True if the path has a parent path, false otherwise.
```

<a id="sym-1934031"></a>

## llvm::sys::path::has_filename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 375 · prototype

```
bool llvm::sys::path::has_filename(const Twine & path)
```

Комментарий исходника

```
@brief Has filename?

filename != ""

@param path Input path.
@result True if the path has a filename, false otherwise.
```

<a id="sym-1934032"></a>

## llvm::sys::path::has_stem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 383 · prototype

```
bool llvm::sys::path::has_stem(const Twine & path)
```

Комментарий исходника

```
@brief Has stem?

stem != ""

@param path Input path.
@result True if the path has a stem, false otherwise.
```

<a id="sym-1934033"></a>

## llvm::sys::path::has_extension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 391 · prototype

```
bool llvm::sys::path::has_extension(const Twine & path)
```

Комментарий исходника

```
@brief Has extension?

extension != ""

@param path Input path.
@result True if the path has a extension, false otherwise.
```

<a id="sym-1934034"></a>

## llvm::sys::path::is_absolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 397 · prototype

```
bool llvm::sys::path::is_absolute(const Twine & path)
```

Комментарий исходника

```
@brief Is path absolute?

@param path Input path.
@result True if the path is absolute, false if it is not.
```

<a id="sym-1934035"></a>

## llvm::sys::path::is_relative

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 403 · prototype

```
bool llvm::sys::path::is_relative(const Twine & path)
```

Комментарий исходника

```
@brief Is path relative?

@param path Input path.
@result True if the path is relative, false if it is not.
```

<a id="sym-1934036"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PointerLikeTypeTraits.h, строка 36 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(T * P)
```

AST · строки 36–36

```
36 Возвращает P
```

<a id="sym-1934037"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PointerLikeTypeTraits.h, строка 37 · function

```
T * llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 37–39

```
38 Возвращает static_cast<T*>(P)
```

<a id="sym-1934038"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PointerLikeTypeTraits.h, строка 56 · function

```
const void * llvm::PointerLikeTypeTraits::getAsVoidPointer(const T * P)
```

AST · строки 56–58

```
57 Возвращает NonConst::getAsVoidPointer(const_cast<T*>(P))
```

<a id="sym-1934039"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PointerLikeTypeTraits.h, строка 59 · function

```
const T * llvm::PointerLikeTypeTraits::getFromVoidPointer(const void * P)
```

AST · строки 59–61

```
60 Возвращает NonConst::getFromVoidPointer(const_cast<void*>(P))
```

<a id="sym-1934040"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PointerLikeTypeTraits.h, строка 69 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(uintptr_t P)
```

AST · строки 69–71

```
70 Возвращает reinterpret_cast<void*>(P)
```

<a id="sym-1934041"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PointerLikeTypeTraits.h, строка 72 · function

```
uintptr_t llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 72–74

```
73 Возвращает reinterpret_cast<uintptr_t>(P)
```

<a id="sym-1934042"></a>

## llvm::EnablePrettyStackTrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 24 · prototype

```
void llvm::EnablePrettyStackTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934043"></a>

## llvm::PrettyStackTraceEntry::PrettyStackTraceEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 33 · prototype

```
llvm::PrettyStackTraceEntry::PrettyStackTraceEntry(const PrettyStackTraceEntry &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934044"></a>

## llvm::PrettyStackTraceEntry::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 34 · prototype

```
void llvm::PrettyStackTraceEntry::operator =(const PrettyStackTraceEntry &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934045"></a>

## llvm::PrettyStackTraceEntry::PrettyStackTraceEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 36 · prototype

```
llvm::PrettyStackTraceEntry::PrettyStackTraceEntry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934046"></a>

## llvm::PrettyStackTraceEntry::~PrettyStackTraceEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 37 · prototype

```
llvm::PrettyStackTraceEntry::~PrettyStackTraceEntry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934047"></a>

## llvm::PrettyStackTraceEntry::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 40 · prototype

```
void llvm::PrettyStackTraceEntry::print(raw_ostream & OS) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934048"></a>

## llvm::PrettyStackTraceEntry::getNextEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 43 · function

```
const PrettyStackTraceEntry * llvm::PrettyStackTraceEntry::getNextEntry() const
```

AST · строки 43–43

```
43 Возвращает NextEntry
```

<a id="sym-1934049"></a>

## llvm::PrettyStackTraceString::PrettyStackTraceString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 52 · function

```
llvm::PrettyStackTraceString::PrettyStackTraceString(const char * str)
```

AST · строки 52–52

```
52 Инициализирует — : Str(str)
52 Пустое тело функции.
```

<a id="sym-1934050"></a>

## llvm::PrettyStackTraceString::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 53 · prototype

```
void llvm::PrettyStackTraceString::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934051"></a>

## llvm::PrettyStackTraceProgram::PrettyStackTraceProgram

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 62 · function

```
llvm::PrettyStackTraceProgram::PrettyStackTraceProgram(int argc,const char * const * argv)
```

AST · строки 62–65

```
63 Инициализирует — : ArgC(argc), ArgV(argv)
64 Вызывает EnablePrettyStackTrace()
```

<a id="sym-1934052"></a>

## llvm::PrettyStackTraceProgram::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/PrettyStackTrace.h, строка 66 · prototype

```
void llvm::PrettyStackTraceProgram::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934053"></a>

## llvm::sys::Process::getPageSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 46 · prototype

```
unsigned llvm::sys::Process::getPageSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934054"></a>

## llvm::sys::Process::GetMallocUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 53 · prototype

```
size_t llvm::sys::Process::GetMallocUsage()
```

Комментарий исходника

```
\brief Return process memory usage.
This static function will return the total amount of memory allocated
by the process. This only counts the memory allocated via the malloc,
calloc and realloc functions and includes any "free" holes in the
allocated space.
```

<a id="sym-1934055"></a>

## llvm::sys::Process::GetTimeUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 63 · prototype

```
void llvm::sys::Process::GetTimeUsage(TimeValue & elapsed,TimeValue & user_time,TimeValue & sys_time)
```

Комментарий исходника

```
This static function will set \p user_time to the amount of CPU time
spent in user (non-kernel) mode and \p sys_time to the amount of CPU
time spent in system (kernel) mode.  If the operating system does not
support collection of these metrics, a zero TimeValue will be for both
values.
\param elapsed Returns the TimeValue::now() giving current time
\param user_time Returns the current amount of user time for the process
\param sys_time Returns the current amount of system time for the process
```

<a id="sym-1934056"></a>

## llvm::sys::Process::PreventCoreFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 70 · prototype

```
void llvm::sys::Process::PreventCoreFiles()
```

Комментарий исходника

```
This function makes the necessary calls to the operating system to
prevent core files or any other kind of large memory dumps that can
occur when a program fails.
@brief Prevent core file generation.
```

<a id="sym-1934057"></a>

## llvm::sys::Process::GetEnv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 74 · prototype

```
Optional<std::string> llvm::sys::Process::GetEnv(StringRef name)
```

Комментарий исходника

```
This function returns the environment variable \arg name's value as a UTF-8
string. \arg Name is assumed to be in UTF-8 encoding too.
```

<a id="sym-1934058"></a>

## llvm::sys::Process::FindInEnvPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 80 · prototype

```
Optional<std::string> llvm::sys::Process::FindInEnvPath(const std::string & EnvName,const std::string & FileName)
```

Комментарий исходника

```
This function searches for an existing file in the list of directories
in a PATH like environment variable, and returns the first file found,
according to the order of the entries in the PATH like environment
variable.
```

<a id="sym-1934059"></a>

## llvm::sys::Process::GetArgumentVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 87 · prototype

```
std::error_code llvm::sys::Process::GetArgumentVector(SmallVectorImpl<const char * > & Args,ArrayRef<const char * > ArgsFromMain,SpecificBumpPtrAllocator<char> & ArgAllocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934060"></a>

## llvm::sys::Process::FixupStandardFileDescriptors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 95 · prototype

```
std::error_code llvm::sys::Process::FixupStandardFileDescriptors()
```

Комментарий исходника

```
This functions ensures that the standard file descriptors (input, output,
and error) are properly mapped to a file descriptor before we use any of
them.  This should only be called by standalone programs, library
components should not call this.
```

<a id="sym-1934061"></a>

## llvm::sys::Process::SafelyCloseFileDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 104 · prototype

```
std::error_code llvm::sys::Process::SafelyCloseFileDescriptor(int FD)
```

Комментарий исходника

```
This function safely closes a file descriptor.  It is not safe to retry
close(2) when it returns with errno equivalent to EINTR; this is because
*nixen cannot agree if the file descriptor is, in fact, closed when this
occurs.

N.B. Some operating systems, due to thread cancellation, cannot properly
guarantee that it will or will not be closed one way or the other!
```

<a id="sym-1934062"></a>

## llvm::sys::Process::StandardInIsUserInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 109 · prototype

```
bool llvm::sys::Process::StandardInIsUserInput()
```

Комментарий исходника

```
This function determines if the standard input is connected directly
to a user's input (keyboard probably), rather than coming from a file
or pipe.
```

<a id="sym-1934063"></a>

## llvm::sys::Process::StandardOutIsDisplayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 114 · prototype

```
bool llvm::sys::Process::StandardOutIsDisplayed()
```

Комментарий исходника

```
This function determines if the standard output is connected to a
"tty" or "console" window. That is, the output would be displayed to
the user rather than being put on a pipe or stored in a file.
```

<a id="sym-1934064"></a>

## llvm::sys::Process::StandardErrIsDisplayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 119 · prototype

```
bool llvm::sys::Process::StandardErrIsDisplayed()
```

Комментарий исходника

```
This function determines if the standard error is connected to a
"tty" or "console" window. That is, the output would be displayed to
the user rather than being put on a pipe or stored in a file.
```

<a id="sym-1934065"></a>

## llvm::sys::Process::FileDescriptorIsDisplayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 124 · prototype

```
bool llvm::sys::Process::FileDescriptorIsDisplayed(int fd)
```

Комментарий исходника

```
This function determines if the given file descriptor is connected to
a "tty" or "console" window. That is, the output would be displayed to
the user rather than being put on a pipe or stored in a file.
```

<a id="sym-1934066"></a>

## llvm::sys::Process::FileDescriptorHasColors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 128 · prototype

```
bool llvm::sys::Process::FileDescriptorHasColors(int fd)
```

Комментарий исходника

```
This function determines if the given file descriptor is displayd and
supports colors.
```

<a id="sym-1934067"></a>

## llvm::sys::Process::StandardOutColumns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 135 · prototype

```
unsigned llvm::sys::Process::StandardOutColumns()
```

Комментарий исходника

```
This function determines the number of columns in the window
if standard output is connected to a "tty" or "console"
window. If standard output is not connected to a tty or
console, or if the number of columns cannot be determined,
this routine returns zero.
```

<a id="sym-1934068"></a>

## llvm::sys::Process::StandardErrColumns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 142 · prototype

```
unsigned llvm::sys::Process::StandardErrColumns()
```

Комментарий исходника

```
This function determines the number of columns in the window
if standard error is connected to a "tty" or "console"
window. If standard error is not connected to a tty or
console, or if the number of columns cannot be determined,
this routine returns zero.
```

<a id="sym-1934069"></a>

## llvm::sys::Process::StandardOutHasColors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 147 · prototype

```
bool llvm::sys::Process::StandardOutHasColors()
```

Комментарий исходника

```
This function determines whether the terminal connected to standard
output supports colors. If standard output is not connected to a
terminal, this function returns false.
```

<a id="sym-1934070"></a>

## llvm::sys::Process::StandardErrHasColors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 152 · prototype

```
bool llvm::sys::Process::StandardErrHasColors()
```

Комментарий исходника

```
This function determines whether the terminal connected to standard
error supports colors. If standard error is not connected to a
terminal, this function returns false.
```

<a id="sym-1934071"></a>

## llvm::sys::Process::UseANSIEscapeCodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 158 · prototype

```
void llvm::sys::Process::UseANSIEscapeCodes(bool enable)
```

Комментарий исходника

```
Enables or disables whether ANSI escape sequences are used to output
colors. This only has an effect on Windows.
Note: Setting this option is not thread-safe and should only be done
during initialization.
```

<a id="sym-1934072"></a>

## llvm::sys::Process::ColorNeedsFlush

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 163 · prototype

```
bool llvm::sys::Process::ColorNeedsFlush()
```

Комментарий исходника

```
Whether changing colors requires the output to be flushed.
This is needed on systems that don't support escape sequences for
changing colors.
```

<a id="sym-1934073"></a>

## llvm::sys::Process::OutputColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 170 · prototype

```
const char * llvm::sys::Process::OutputColor(char c,bool bold,bool bg)
```

Комментарий исходника

```
This function returns the colorcode escape sequences.
If ColorNeedsFlush() is true then this function will change the colors
and return an empty escape sequence. In that case it is the
responsibility of the client to flush the output stream prior to
calling this function.
```

<a id="sym-1934074"></a>

## llvm::sys::Process::OutputBold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 173 · prototype

```
const char * llvm::sys::Process::OutputBold(bool bg)
```

Комментарий исходника

```
Same as OutputColor, but only enables the bold attribute.
```

<a id="sym-1934075"></a>

## llvm::sys::Process::OutputReverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 177 · prototype

```
const char * llvm::sys::Process::OutputReverse()
```

Комментарий исходника

```
This function returns the escape sequence to reverse forground and
background colors.
```

<a id="sym-1934076"></a>

## llvm::sys::Process::ResetColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 180 · prototype

```
const char * llvm::sys::Process::ResetColor()
```

Комментарий исходника

```
Resets the terminals colors, or returns an escape sequence to do so.
```

<a id="sym-1934077"></a>

## llvm::sys::Process::GetRandomNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Process.h, строка 184 · prototype

```
unsigned llvm::sys::Process::GetRandomNumber()
```

Комментарий исходника

```
Get the result of a process wide random number generator. The
generator will be automatically seeded in non-deterministic fashion.
```

<a id="sym-1934078"></a>

## llvm::sys::ProcessInfo::ProcessInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 55 · prototype

```
llvm::sys::ProcessInfo::ProcessInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934079"></a>

## llvm::sys::findProgramByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 72 · prototype

```
ErrorOr<std::string> llvm::sys::findProgramByName(StringRef Name,ArrayRef<StringRef> Paths=ArrayRef<StringRef> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1934080"></a>

## llvm::sys::ChangeStdinToBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 78 · prototype

```
std::error_code llvm::sys::ChangeStdinToBinary()
```

Комментарий исходника

```
These functions change the specified standard stream (stdin or stdout) to
binary mode. They return errc::success if the specified stream
was changed. Otherwise a platform dependent error is returned.
```

<a id="sym-1934081"></a>

## llvm::sys::ChangeStdoutToBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 79 · prototype

```
std::error_code llvm::sys::ChangeStdoutToBinary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934082"></a>

## llvm::sys::ExecuteAndWait

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 92 · prototype

```
int llvm::sys::ExecuteAndWait(StringRef Program,const char ** args,const char ** env=nullptr,const StringRef ** redirects=nullptr,unsigned secondsToWait=0,unsigned memoryLimit=0,std::string * ErrMsg=nullptr,bool * ExecutionFailed=nullptr)
```

Комментарий исходника

```
This function executes the program using the arguments provided.  The
invoked program will inherit the stdin, stdout, and stderr file
descriptors, the environment and other configuration settings of the
invoking program.
This function waits for the program to finish, so should be avoided in
library functions that aren't expected to block. Consider using
ExecuteNoWait() instead.
@returns an integer result code indicating the status of the program.
A zero or positive value indicates the result code of the program.
-1 indicates failure to execute
-2 indicates a crash during execution or timeout
```

<a id="sym-1934083"></a>

## llvm::sys::ExecuteNoWait

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 130 · prototype

```
ProcessInfo llvm::sys::ExecuteNoWait(StringRef Program,const char ** args,const char ** env=nullptr,const StringRef ** redirects=nullptr,unsigned memoryLimit=0,std::string * ErrMsg=nullptr,bool * ExecutionFailed=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934084"></a>

## llvm::sys::argumentsFitWithinSystemLimits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 136 · prototype

```
bool llvm::sys::argumentsFitWithinSystemLimits(ArrayRef<const char * > Args)
```

Комментарий исходника

```
Return true if the given arguments fit within system-specific
argument length limits.
```

<a id="sym-1934085"></a>

## llvm::sys::writeFileWithEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 169 · prototype

```
std::error_code llvm::sys::writeFileWithEncoding(StringRef FileName,StringRef Contents,WindowsEncodingMethod Encoding=WEM_UTF8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934086"></a>

## llvm::sys::Wait

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Program.h, строка 179 · prototype

```
ProcessInfo llvm::sys::Wait(const ProcessInfo & PI,unsigned SecondsToWait,bool WaitUntilTerminates,std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
This function waits for the process specified by \p PI to finish.
\returns A \see ProcessInfo struct with Pid set to:
\li The process id of the child process if the child process has changed
state.
\li 0 if the child process has not changed state.
\note Users of this function should always check the ReturnCode member of
the \see ProcessInfo returned from this function.
```

<a id="sym-1934087"></a>

## llvm::sys::RWMutexImpl::RWMutexImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 34 · prototype

```
llvm::sys::RWMutexImpl::RWMutexImpl()
```

Комментарий исходника

```
Initializes the lock but doesn't acquire it.
@brief Default Constructor.
```

<a id="sym-1934088"></a>

## llvm::sys::RWMutexImpl::~RWMutexImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 38 · prototype

```
llvm::sys::RWMutexImpl::~RWMutexImpl()
```

Комментарий исходника

```
Releases and removes the lock
@brief Destructor
```

<a id="sym-1934089"></a>

## llvm::sys::RWMutexImpl::reader_acquire

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 50 · prototype

```
bool llvm::sys::RWMutexImpl::reader_acquire()
```

Комментарий исходника

```
Attempts to unconditionally acquire the lock in reader mode. If the
lock is held by a writer, this method will wait until it can acquire
the lock.
@returns false if any kind of error occurs, true otherwise.
@brief Unconditionally acquire the lock in reader mode.
```

<a id="sym-1934090"></a>

## llvm::sys::RWMutexImpl::reader_release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 55 · prototype

```
bool llvm::sys::RWMutexImpl::reader_release()
```

Комментарий исходника

```
Attempts to release the lock in reader mode.
@returns false if any kind of error occurs, true otherwise.
@brief Unconditionally release the lock in reader mode.
```

<a id="sym-1934091"></a>

## llvm::sys::RWMutexImpl::writer_acquire

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 62 · prototype

```
bool llvm::sys::RWMutexImpl::writer_acquire()
```

Комментарий исходника

```
Attempts to unconditionally acquire the lock in reader mode. If the
lock is held by any readers, this method will wait until it can
acquire the lock.
@returns false if any kind of error occurs, true otherwise.
@brief Unconditionally acquire the lock in writer mode.
```

<a id="sym-1934092"></a>

## llvm::sys::RWMutexImpl::writer_release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 67 · prototype

```
bool llvm::sys::RWMutexImpl::writer_release()
```

Комментарий исходника

```
Attempts to release the lock in writer mode.
@returns false if any kind of error occurs, true otherwise.
@brief Unconditionally release the lock in write mode.
```

<a id="sym-1934093"></a>

## llvm::sys::RWMutexImpl::RWMutexImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 81 · prototype

```
llvm::sys::RWMutexImpl::RWMutexImpl(const RWMutexImpl & original)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934094"></a>

## llvm::sys::RWMutexImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 82 · prototype

```
void llvm::sys::RWMutexImpl::operator =(const RWMutexImpl &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934095"></a>

## llvm::sys::SmartRWMutex::SmartRWMutex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 94 · function

```
llvm::sys::SmartRWMutex::SmartRWMutex()
```

AST · строки 94–94

```
94 Инициализирует — : impl(), readers(0), writers(0)
94 Пустое тело функции.
```

<a id="sym-1934096"></a>

## llvm::sys::SmartRWMutex::lock_shared

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 96 · function

```
bool llvm::sys::SmartRWMutex::lock_shared()
```

AST · строки 96–104

```
97 Если (!mt_only || llvm_is_multithreaded())
98   Возвращает impl.reader_acquire()
102 Операция — ++readers
103 Возвращает true
```

<a id="sym-1934097"></a>

## llvm::sys::SmartRWMutex::unlock_shared

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 106 · function

```
bool llvm::sys::SmartRWMutex::unlock_shared()
```

AST · строки 106–115

```
107 Если (!mt_only || llvm_is_multithreaded())
108   Возвращает impl.reader_release()
112 Вызывает assert(readers > 0 && "Reader lock not acquired before release!")
113 Операция — --readers
114 Возвращает true
```

<a id="sym-1934098"></a>

## llvm::sys::SmartRWMutex::lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 117 · function

```
bool llvm::sys::SmartRWMutex::lock()
```

AST · строки 117–126

```
118 Если (!mt_only || llvm_is_multithreaded())
119   Возвращает impl.writer_acquire()
123 Вызывает assert(writers == 0 && "Writer lock already acquired!")
124 Операция — ++writers
125 Возвращает true
```

<a id="sym-1934099"></a>

## llvm::sys::SmartRWMutex::unlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 128 · function

```
bool llvm::sys::SmartRWMutex::unlock()
```

AST · строки 128–137

```
129 Если (!mt_only || llvm_is_multithreaded())
130   Возвращает impl.writer_release()
134 Вызывает assert(writers == 1 && "Writer lock not acquired before release!")
135 Операция — --writers
136 Возвращает true
```

<a id="sym-1934100"></a>

## llvm::sys::SmartRWMutex::SmartRWMutex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 140 · prototype

```
llvm::sys::SmartRWMutex::SmartRWMutex(const SmartRWMutex<mt_only> & original)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934101"></a>

## llvm::sys::SmartRWMutex::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 141 · prototype

```
void llvm::sys::SmartRWMutex::operator =(const SmartRWMutex<mt_only> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934102"></a>

## llvm::sys::SmartScopedReader::SmartScopedReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 150 · function

```
llvm::sys::SmartScopedReader::SmartScopedReader(SmartRWMutex<mt_only> & m)
```

AST · строки 150–152

```
150 Инициализирует — : mutex(m)
151 Вызывает mutex.lock_shared()
```

<a id="sym-1934103"></a>

## llvm::sys::SmartScopedReader::~SmartScopedReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 154 · function

```
llvm::sys::SmartScopedReader::~SmartScopedReader()
```

Передаёт управление mutex.unlock_shared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает mutex.unlock_shared()
```

<a id="sym-1934104"></a>

## llvm::sys::SmartScopedWriter::SmartScopedWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 165 · function

```
llvm::sys::SmartScopedWriter::SmartScopedWriter(SmartRWMutex<mt_only> & m)
```

AST · строки 165–167

```
165 Инициализирует — : mutex(m)
166 Вызывает mutex.lock()
```

<a id="sym-1934105"></a>

## llvm::sys::SmartScopedWriter::~SmartScopedWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RWMutex.h, строка 169 · function

```
llvm::sys::SmartScopedWriter::~SmartScopedWriter()
```

Передаёт управление mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–171

```
170 Вызывает mutex.unlock()
```

<a id="sym-1934106"></a>

## llvm::RandomNumberGenerator::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RandomNumberGenerator.h, строка 35 · prototype

```
uint_fast64_t llvm::RandomNumberGenerator::operator ()()
```

Комментарий исходника

```
Returns a random number in the range [0, Max).
```

<a id="sym-1934107"></a>

## llvm::RandomNumberGenerator::RandomNumberGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RandomNumberGenerator.h, строка 42 · prototype

```
llvm::RandomNumberGenerator::RandomNumberGenerator(StringRef Salt)
```

Комментарий исходника

```
Seeds and salts the underlying RNG engine.

This constructor should not be used directly. Instead use
Module::createRNG to create a new RNG salted with the Module ID.
```

<a id="sym-1934108"></a>

## llvm::RandomNumberGenerator::RandomNumberGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RandomNumberGenerator.h, строка 51 · prototype

```
llvm::RandomNumberGenerator::RandomNumberGenerator(const RandomNumberGenerator & other)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934109"></a>

## llvm::RandomNumberGenerator::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RandomNumberGenerator.h, строка 52 · prototype

```
RandomNumberGenerator & llvm::RandomNumberGenerator::operator =(const RandomNumberGenerator & other)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934110"></a>

## llvm::PrintRecyclerStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 29 · prototype

```
void llvm::PrintRecyclerStats(size_t Size,size_t Align,size_t FreeListSize)
```

Комментарий исходника

```
PrintRecyclingAllocatorStats - Helper for RecyclingAllocator for
printing statistics.
```

<a id="sym-1934111"></a>

## llvm::ilist_traits::getPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 41 · function

```
RecyclerStruct * llvm::ilist_traits::getPrev(const RecyclerStruct * t)
```

AST · строки 41–41

```
41 Возвращает t->Prev
```

<a id="sym-1934112"></a>

## llvm::ilist_traits::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 42 · function

```
RecyclerStruct * llvm::ilist_traits::getNext(const RecyclerStruct * t)
```

AST · строки 42–42

```
42 Возвращает t->Next
```

<a id="sym-1934113"></a>

## llvm::ilist_traits::setPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 43 · function

```
void llvm::ilist_traits::setPrev(RecyclerStruct * t,RecyclerStruct * p)
```

Выполняет присваивание t->Prev из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в t->Prev значение p
```

<a id="sym-1934114"></a>

## llvm::ilist_traits::setNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 44 · function

```
void llvm::ilist_traits::setNext(RecyclerStruct * t,RecyclerStruct * n)
```

Выполняет присваивание t->Next из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в t->Next значение n
```

<a id="sym-1934115"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 47 · function

```
RecyclerStruct * llvm::ilist_traits::createSentinel() const
```

Применяет унарный оператор & к Sentinel и возвращает результат.

AST · строки 47–49

```
48 Возвращает &Sentinel
```

<a id="sym-1934116"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 50 · function

```
void llvm::ilist_traits::destroySentinel(RecyclerStruct *)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1934117"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 52 · function

```
RecyclerStruct * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает createSentinel()
```

<a id="sym-1934118"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 53 · function

```
RecyclerStruct * llvm::ilist_traits::ensureHead(RecyclerStruct *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает createSentinel()
```

<a id="sym-1934119"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 54 · function

```
void llvm::ilist_traits::noteHead(RecyclerStruct *,RecyclerStruct *)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1934120"></a>

## llvm::ilist_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 56 · function

```
void llvm::ilist_traits::deleteNode(RecyclerStruct *)
```

Передаёт управление llvm_unreachable с аргументами "Recycler's ilist_traits shouldn't see a deleteNode call!". Сам вызов записан как отдельная инструкция.

AST · строки 56–58

```
57 Вызывает llvm_unreachable("Recycler's ilist_traits shouldn't see a deleteNode call!")
```

<a id="sym-1934121"></a>

## llvm::Recycler::~Recycler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 73 · function

```
llvm::Recycler::~Recycler()
```

AST · строки 73–78

```
77 Вызывает assert(FreeList.empty() && "Non-empty recycler deleted!")
```

<a id="sym-1934122"></a>

## llvm::Recycler::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 84 · function

```
void llvm::Recycler::clear(AllocatorType & Allocator)
```

AST · строки 84–89

```
85 Цикл с условием — while (!FreeList.empty())
86   Объявляет — T *t = reinterpret_cast<T *>(FreeList.remove(FreeList.begin()));
87   Вызывает Allocator.Deallocate(t)
```

<a id="sym-1934123"></a>

## llvm::Recycler::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 96 · function

```
void llvm::Recycler::clear(BumpPtrAllocator &)
```

Передаёт управление FreeList.clearAndLeakNodesUnsafely без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает FreeList.clearAndLeakNodesUnsafely()
```

<a id="sym-1934124"></a>

## llvm::Recycler::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 101 · function

```
SubClass * llvm::Recycler::Allocate(AllocatorType & Allocator)
```

AST · строки 101–109

```
102 Операция — static_assert(AlignOf<SubClass>::Alignment <= Align, "Recycler allocation alignment is less than object align!");
104 Операция — static_assert(sizeof(SubClass) <= Size, "Recycler allocation size is less than object size!");
106 Возвращает !FreeList.empty() ? reinterpret_cast<SubClass *>(FreeList.remove(FreeList.begin())) : static_cast<SubClass *>(Allocator.Allocate(Size, Align))
```

<a id="sym-1934125"></a>

## llvm::Recycler::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 112 · function

```
T * llvm::Recycler::Allocate(AllocatorType & Allocator)
```

AST · строки 112–114

```
113 Возвращает Allocate<T>(Allocator)
```

<a id="sym-1934126"></a>

## llvm::Recycler::Deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 117 · function

```
void llvm::Recycler::Deallocate(AllocatorType &,SubClass * Element)
```

AST · строки 117–119

```
118 Вызывает FreeList.push_front(reinterpret_cast<RecyclerStruct *>(Element))
```

<a id="sym-1934127"></a>

## llvm::Recycler::PrintStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Recycler.h, строка 121 · function

```
void llvm::Recycler::PrintStats()
```

AST · строки 121–123

```
122 Вызывает PrintRecyclerStats(Size, Align, FreeList.size())
```

<a id="sym-1934128"></a>

## llvm::RecyclingAllocator::~RecyclingAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 38 · function

```
llvm::RecyclingAllocator::~RecyclingAllocator()
```

Передаёт управление Base.clear с аргументами Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает Base.clear(Allocator)
```

<a id="sym-1934129"></a>

## llvm::RecyclingAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 44 · function

```
SubClass * llvm::RecyclingAllocator::Allocate()
```

AST · строки 44–44

```
44 Возвращает Base.template Allocate<SubClass>(Allocator)
```

<a id="sym-1934130"></a>

## llvm::RecyclingAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 46 · function

```
T * llvm::RecyclingAllocator::Allocate()
```

Возвращает результат Base.Allocate с аргументами Allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Base.Allocate(Allocator)
```

<a id="sym-1934131"></a>

## llvm::RecyclingAllocator::Deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 52 · function

```
void llvm::RecyclingAllocator::Deallocate(SubClass * E)
```

Возвращает результат Base.Deallocate с аргументами Allocator, E. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Base.Deallocate(Allocator, E)
```

<a id="sym-1934132"></a>

## llvm::RecyclingAllocator::PrintStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 54 · function

```
void llvm::RecyclingAllocator::PrintStats()
```

AST · строки 54–57

```
55 Вызывает Allocator.PrintStats()
56 Вызывает Base.PrintStats()
```

<a id="sym-1934133"></a>

## operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 63 · function

```
void * operator new(size_t size,llvm::RecyclingAllocator<AllocatorType,T,Size,Align> & Allocator)
```

AST · строки 63–68

```
66 Вызывает assert(size <= Size && "allocation size exceeded")
67 Возвращает Allocator.Allocate()
```

<a id="sym-1934134"></a>

## operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RecyclingAllocator.h, строка 71 · function

```
void operator delete(void * E,llvm::RecyclingAllocator<AllocatorType,T,Size,Align> & A)
```

Передаёт управление A.Deallocate с аргументами E. Сам вызов записан как отдельная инструкция.

AST · строки 71–75

```
74 Вызывает A.Deallocate(E)
```

<a id="sym-1934135"></a>

## llvm::Regex::Regex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 47 · prototype

```
llvm::Regex::Regex(StringRef Regex,unsigned Flags=NoFlags)
```

Комментарий исходника

```
Compiles the given regular expression \p Regex.
```

<a id="sym-1934136"></a>

## llvm::Regex::Regex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 48 · prototype

```
llvm::Regex::Regex(const Regex &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934137"></a>

## llvm::Regex::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 49 · function

```
Regex & llvm::Regex::operator =(Regex regex)
```

Границы Ctags · строки 49–53

```
50 Вызывает std::swap(preg, regex.preg)
51 Вызывает std::swap(error, regex.error)
52 Возвращает *this
```

<a id="sym-1934138"></a>

## llvm::Regex::Regex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 54 · function

```
llvm::Regex::Regex(Regex && regex)
```

AST · строки 54–58

```
55 Записывает в preg значение regex.preg
56 Записывает в error значение regex.error
57 Записывает в regex.preg значение nullptr
```

<a id="sym-1934139"></a>

## llvm::Regex::~Regex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 59 · prototype

```
llvm::Regex::~Regex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934140"></a>

## llvm::Regex::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 63 · prototype

```
bool llvm::Regex::isValid(std::string & Error)
```

Комментарий исходника

```
isValid - returns the error encountered during regex compilation, or
matching, if any.
```

<a id="sym-1934141"></a>

## llvm::Regex::getNumMatches

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 68 · prototype

```
unsigned llvm::Regex::getNumMatches() const
```

Комментарий исходника

```
getNumMatches - In a valid regex, return the number of parenthesized
matches it contains.  The number filled in by match will include this
many entries plus one for the whole regex (as element 0).
```

<a id="sym-1934142"></a>

## llvm::Regex::match

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 77 · prototype

```
bool llvm::Regex::match(StringRef String,SmallVectorImpl<StringRef> * Matches=nullptr)
```

Комментарий исходника

```
matches - Match the regex against a given \p String.

\param Matches - If given, on a successful match this will be filled in
with references to the matched group expressions (inside \p String),
the first group is always the entire pattern.

This returns true on a successful match.
```

<a id="sym-1934143"></a>

## llvm::Regex::sub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 89 · prototype

```
std::string llvm::Regex::sub(StringRef Repl,StringRef String,std::string * Error=nullptr)
```

Комментарий исходника

```
sub - Return the result of replacing the first match of the regex in
\p String with the \p Repl string. Backreferences like "\0" in the
replacement string are replaced with the appropriate match substring.

Note that the replacement string has backslash escaping performed on
it. Invalid backreferences are ignored (replaced by empty strings).

\param Error If non-null, any errors in the substitution (invalid
backreferences, trailing backslashes) will be recorded as a non-empty
string.
```

<a id="sym-1934144"></a>

## llvm::Regex::isLiteralERE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 94 · prototype

```
bool llvm::Regex::isLiteralERE(StringRef Str)
```

Комментарий исходника

```
\brief If this function returns true, ^Str$ is an extended regular
expression that matches Str and only Str.
```

<a id="sym-1934145"></a>

## llvm::Regex::escape

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Regex.h, строка 97 · prototype

```
std::string llvm::Regex::escape(StringRef String)
```

Комментарий исходника

```
\brief Turn String into a regex by escaping its special characters.
```

<a id="sym-1934146"></a>

## llvm::SimpleRegistryEntry::SimpleRegistryEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 31 · function

```
llvm::SimpleRegistryEntry::SimpleRegistryEntry(const char * N,const char * D,std::unique_ptr<T> (* C)())
```

AST · строки 31–33

```
32 Инициализирует — : Name(N), Desc(D), Ctor(C)
33 Пустое тело функции.
```

<a id="sym-1934147"></a>

## llvm::SimpleRegistryEntry::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 35 · function

```
const char * llvm::SimpleRegistryEntry::getName() const
```

AST · строки 35–35

```
35 Возвращает Name
```

<a id="sym-1934148"></a>

## llvm::SimpleRegistryEntry::getDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 36 · function

```
const char * llvm::SimpleRegistryEntry::getDesc() const
```

AST · строки 36–36

```
36 Возвращает Desc
```

<a id="sym-1934149"></a>

## llvm::SimpleRegistryEntry::instantiate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 37 · function

```
std::unique_ptr<T> llvm::SimpleRegistryEntry::instantiate() const
```

Возвращает результат Ctor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Ctor()
```

<a id="sym-1934150"></a>

## llvm::RegistryTraits::RegistryTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 45 · prototype

```
llvm::RegistryTraits::RegistryTraits()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934151"></a>

## llvm::RegistryTraits::nameof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 52 · function

```
const char * llvm::RegistryTraits::nameof(const entry & Entry)
```

Возвращает результат Entry.getName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Entry.getName()
```

<a id="sym-1934152"></a>

## llvm::RegistryTraits::descof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 53 · function

```
const char * llvm::RegistryTraits::descof(const entry & Entry)
```

Возвращает результат Entry.getDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Entry.getDesc()
```

<a id="sym-1934153"></a>

## llvm::Registry::Registry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 71 · prototype

```
llvm::Registry::Registry()
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934154"></a>

## llvm::Registry::Announce

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 73 · function

```
void llvm::Registry::Announce(const entry & E)
```

AST · строки 73–76

```
74 Цикл — for (listener *Cur = ListenerHead; Cur; Cur = Cur->Next)
75   Вызывает Cur->registered(E)
```

<a id="sym-1934155"></a>

## llvm::Registry::node::node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 94 · function

```
llvm::Registry::node::node(const entry & V)
```

AST · строки 94–102

```
94 Инициализирует — : Next(nullptr), Val(V)
95 Если (Tail)
96   Записывает в Tail->Next значение this
97 Иначе
98   Записывает в Head значение this
99 Записывает в Tail значение this
101 Вызывает Announce(V)
```

<a id="sym-1934156"></a>

## llvm::Registry::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 112 · function

```
llvm::Registry::iterator::iterator(const node * N)
```

AST · строки 112–112

```
112 Инициализирует — : Cur(N)
112 Пустое тело функции.
```

<a id="sym-1934157"></a>

## llvm::Registry::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 114 · function

```
bool llvm::Registry::iterator::operator ==(const iterator & That) const
```

Результат определяет оператор == для левого операнда Cur и правого операнда That.Cur.

AST · строки 114–114

```
114 Возвращает Cur == That.Cur
```

<a id="sym-1934158"></a>

## llvm::Registry::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 115 · function

```
bool llvm::Registry::iterator::operator !=(const iterator & That) const
```

Результат определяет оператор != для левого операнда Cur и правого операнда That.Cur.

AST · строки 115–115

```
115 Возвращает Cur != That.Cur
```

<a id="sym-1934159"></a>

## llvm::Registry::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 116 · function

```
iterator & llvm::Registry::iterator::operator ++()
```

Границы Ctags · строки 116–116

```
116 Записывает в Cur значение Cur->Next
116 Возвращает *this
```

<a id="sym-1934160"></a>

## llvm::Registry::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 117 · function

```
const entry & llvm::Registry::iterator::operator *() const
```

Границы Ctags · строки 117–117

```
117 Возвращает Cur->Val
```

<a id="sym-1934161"></a>

## llvm::Registry::iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 118 · function

```
const entry * llvm::Registry::iterator::operator ->() const
```

Применяет унарный оператор & к Cur->Val и возвращает результат.

AST · строки 118–118

```
118 Возвращает &Cur->Val
```

<a id="sym-1934162"></a>

## llvm::Registry::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 121 · function

```
iterator llvm::Registry::begin()
```

Возвращает результат iterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает iterator(Head)
```

<a id="sym-1934163"></a>

## llvm::Registry::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 122 · function

```
iterator llvm::Registry::end()
```

Возвращает результат iterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает iterator(nullptr)
```

<a id="sym-1934164"></a>

## llvm::Registry::entries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 124 · function

```
iterator_range<iterator> llvm::Registry::entries()
```

AST · строки 124–126

```
125 Возвращает iterator_range<iterator>(begin(), end())
```

<a id="sym-1934165"></a>

## llvm::Registry::listener::registered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 153 · prototype

```
void llvm::Registry::listener::registered(const entry &)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934166"></a>

## llvm::Registry::listener::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 157 · function

```
void llvm::Registry::listener::init()
```

AST · строки 157–160

```
158 Цикл — for (iterator I = begin(), E = end(); I != E; ++I)
159   Вызывает registered(*I)
```

<a id="sym-1934167"></a>

## llvm::Registry::listener::listener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 163 · function

```
llvm::Registry::listener::listener()
```

AST · строки 163–169

```
163 Инициализирует — : Prev(ListenerTail), Next(0)
164 Если (Prev)
165   Записывает в Prev->Next значение this
166 Иначе
167   Записывает в ListenerHead значение this
168 Записывает в ListenerTail значение this
```

<a id="sym-1934168"></a>

## llvm::Registry::listener::~listener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 171 · function

```
llvm::Registry::listener::~listener()
```

AST · строки 171–180

```
172 Если (Next)
173   Записывает в Next->Prev значение Prev
174 Иначе
175   Записывает в ListenerTail значение Prev
176 Если (Prev)
177   Записывает в Prev->Next значение Next
178 Иначе
179   Записывает в ListenerHead значение Next
```

<a id="sym-1934169"></a>

## llvm::Registry::Add::CtorFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 205 · function

```
std::unique_ptr<T> llvm::Registry::Add::CtorFn()
```

AST · строки 205–205

```
205 Возвращает make_unique<V>()
```

<a id="sym-1934170"></a>

## llvm::Registry::Add::Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Registry.h, строка 208 · function

```
llvm::Registry::Add::Add(const char * Name,const char * Desc)
```

AST · строки 208–209

```
209 Инициализирует — : Entry(Name, Desc, CtorFn), Node(Entry)
209 Пустое тело функции.
```

<a id="sym-1934171"></a>

## llvm::RegistryParser::registered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RegistryParser.h, строка 42 · function

```
void llvm::RegistryParser::registered(const entry & E)
```

AST · строки 42–44

```
43 Вызывает addLiteralOption(traits::nameof(E), &E, traits::descof(E))
```

<a id="sym-1934172"></a>

## llvm::RegistryParser::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/RegistryParser.h, строка 47 · function

```
void llvm::RegistryParser::initialize(cl::Option & O)
```

AST · строки 47–50

```
48 Вызывает listener::init()
49 Вызывает cl::parser<const typename U::entry*>::initialize(O)
```

<a id="sym-1934173"></a>

## llvm::SMLoc::SMLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 26 · function

```
llvm::SMLoc::SMLoc()
```

AST · строки 26–26

```
26 Инициализирует — : Ptr(nullptr)
26 Пустое тело функции.
```

<a id="sym-1934174"></a>

## llvm::SMLoc::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 28 · function

```
bool llvm::SMLoc::isValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 28–28

```
28 Возвращает Ptr != nullptr
```

<a id="sym-1934175"></a>

## llvm::SMLoc::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 30 · function

```
bool llvm::SMLoc::operator ==(const SMLoc & RHS) const
```

Результат определяет оператор == для левого операнда RHS.Ptr и правого операнда Ptr.

AST · строки 30–30

```
30 Возвращает RHS.Ptr == Ptr
```

<a id="sym-1934176"></a>

## llvm::SMLoc::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 31 · function

```
bool llvm::SMLoc::operator !=(const SMLoc & RHS) const
```

Результат определяет оператор != для левого операнда RHS.Ptr и правого операнда Ptr.

AST · строки 31–31

```
31 Возвращает RHS.Ptr != Ptr
```

<a id="sym-1934177"></a>

## llvm::SMLoc::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 33 · function

```
const char * llvm::SMLoc::getPointer() const
```

AST · строки 33–33

```
33 Возвращает Ptr
```

<a id="sym-1934178"></a>

## llvm::SMLoc::getFromPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 35 · function

```
SMLoc llvm::SMLoc::getFromPointer(const char * Ptr)
```

AST · строки 35–39

```
36 Объявляет — SMLoc L;
37 Записывает в L.Ptr значение Ptr
38 Возвращает L
```

<a id="sym-1934179"></a>

## llvm::SMRange::SMRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 51 · function

```
llvm::SMRange::SMRange()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1934180"></a>

## llvm::SMRange::SMRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 52 · function

```
llvm::SMRange::SMRange(SMLoc St,SMLoc En)
```

AST · строки 52–55

```
52 Инициализирует — : Start(St), End(En)
53 Вызывает assert(Start.isValid() == End.isValid() && "Start and end should either both be valid or both be invalid!")
```

<a id="sym-1934181"></a>

## llvm::SMRange::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SMLoc.h, строка 57 · function

```
bool llvm::SMRange::isValid() const
```

Возвращает результат Start.isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает Start.isValid()
```

<a id="sym-1934182"></a>

## llvm::SaveAndRestore::SaveAndRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SaveAndRestore.h, строка 23 · function

```
llvm::SaveAndRestore::SaveAndRestore(T & X)
```

AST · строки 23–23

```
23 Инициализирует — : X(X), OldValue(X)
23 Пустое тело функции.
```

<a id="sym-1934183"></a>

## llvm::SaveAndRestore::SaveAndRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SaveAndRestore.h, строка 24 · function

```
llvm::SaveAndRestore::SaveAndRestore(T & X,const T & NewValue)
```

AST · строки 24–26

```
24 Инициализирует — : X(X), OldValue(X)
25 Записывает в X значение NewValue
```

<a id="sym-1934184"></a>

## llvm::SaveAndRestore::~SaveAndRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SaveAndRestore.h, строка 27 · function

```
llvm::SaveAndRestore::~SaveAndRestore()
```

Выполняет присваивание X из OldValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в X значение OldValue
```

<a id="sym-1934185"></a>

## llvm::SaveAndRestore::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SaveAndRestore.h, строка 28 · function

```
T llvm::SaveAndRestore::get()
```

AST · строки 28–28

```
28 Возвращает OldValue
```

<a id="sym-1934186"></a>

## llvm::SaveOr::SaveOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SaveAndRestore.h, строка 39 · function

```
llvm::SaveOr::SaveOr(bool & X)
```

AST · строки 39–39

```
39 Инициализирует — : X(X), OldValue(X)
39 Записывает в X значение false
```

<a id="sym-1934187"></a>

## llvm::SaveOr::~SaveOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SaveAndRestore.h, строка 40 · function

```
llvm::SaveOr::~SaveOr()
```

AST · строки 40–40

```
40 Обновляет X операцией |= с OldValue
```

<a id="sym-1934188"></a>

## llvm::ScaledNumbers::getWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 43 · function

```
int llvm::ScaledNumbers::getWidth()
```

AST · строки 43–43

```
43 Возвращает sizeof(DigitsT) * 8
```

<a id="sym-1934189"></a>

## llvm::ScaledNumbers::getRounded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 53 · function

```
std::pair<DigitsT,int16_t> llvm::ScaledNumbers::getRounded(DigitsT Digits,int16_t Scale,bool ShouldRound)
```

AST · строки 53–62

```
55 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
57 Если (ShouldRound)
58   Если (!++Digits)
60     Возвращает std::make_pair(DigitsT(1) << (getWidth<DigitsT>() - 1), Scale + 1)
61 Возвращает std::make_pair(Digits, Scale)
```

<a id="sym-1934190"></a>

## llvm::ScaledNumbers::getRounded32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 65 · function

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::getRounded32(uint32_t Digits,int16_t Scale,bool ShouldRound)
```

Возвращает результат getRounded с аргументами Digits, Scale, ShouldRound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает getRounded(Digits, Scale, ShouldRound)
```

<a id="sym-1934191"></a>

## llvm::ScaledNumbers::getRounded64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 71 · function

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::getRounded64(uint64_t Digits,int16_t Scale,bool ShouldRound)
```

Возвращает результат getRounded с аргументами Digits, Scale, ShouldRound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает getRounded(Digits, Scale, ShouldRound)
```

<a id="sym-1934192"></a>

## llvm::ScaledNumbers::getAdjusted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 80 · function

```
std::pair<DigitsT,int16_t> llvm::ScaledNumbers::getAdjusted(uint64_t Digits,int16_t Scale=0)
```

AST · строки 80–92

```
82 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
84 Объявляет — const int Width = getWidth<DigitsT>();
85 Если (Width == 64 || Digits <= std::numeric_limits<DigitsT>::max())
86   Возвращает std::make_pair(Digits, Scale)
89 Объявляет — int Shift = 64 - Width - countLeadingZeros(Digits);
90 Возвращает getRounded<DigitsT>(Digits >> Shift, Scale + Shift, Digits & (UINT64_C(1) << (Shift - 1)))
```

<a id="sym-1934193"></a>

## llvm::ScaledNumbers::getAdjusted32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 95 · function

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::getAdjusted32(uint64_t Digits,int16_t Scale=0)
```

AST · строки 95–98

```
97 Возвращает getAdjusted<uint32_t>(Digits, Scale)
```

<a id="sym-1934194"></a>

## llvm::ScaledNumbers::getAdjusted64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 101 · function

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::getAdjusted64(uint64_t Digits,int16_t Scale=0)
```

AST · строки 101–104

```
103 Возвращает getAdjusted<uint64_t>(Digits, Scale)
```

<a id="sym-1934195"></a>

## llvm::ScaledNumbers::multiply64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 109 · prototype

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::multiply64(uint64_t LHS,uint64_t RHS)
```

Комментарий исходника

```
\brief Multiply two 64-bit integers to create a 64-bit scaled number.

Implemented with four 64-bit integer multiplies.
```

<a id="sym-1934196"></a>

## llvm::ScaledNumbers::getProduct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 115 · function

```
std::pair<DigitsT,int16_t> llvm::ScaledNumbers::getProduct(DigitsT LHS,DigitsT RHS)
```

AST · строки 115–122

```
116 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
118 Если (getWidth<DigitsT>() <= 32 || (LHS <= UINT32_MAX && RHS <= UINT32_MAX))
119   Возвращает getAdjusted<DigitsT>(uint64_t(LHS) * RHS)
121 Возвращает multiply64(LHS, RHS)
```

<a id="sym-1934197"></a>

## llvm::ScaledNumbers::getProduct32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 125 · function

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::getProduct32(uint32_t LHS,uint32_t RHS)
```

Возвращает результат getProduct с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает getProduct(LHS, RHS)
```

<a id="sym-1934198"></a>

## llvm::ScaledNumbers::getProduct64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 130 · function

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::getProduct64(uint64_t LHS,uint64_t RHS)
```

Возвращает результат getProduct с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает getProduct(LHS, RHS)
```

<a id="sym-1934199"></a>

## llvm::ScaledNumbers::divide64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 139 · prototype

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::divide64(uint64_t Dividend,uint64_t Divisor)
```

Комментарий исходника

```
\brief Divide two 64-bit integers to create a 64-bit scaled number.

Implemented with long division.

\pre \c Dividend and \c Divisor are non-zero.
```

<a id="sym-1934200"></a>

## llvm::ScaledNumbers::divide32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 146 · prototype

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::divide32(uint32_t Dividend,uint32_t Divisor)
```

Комментарий исходника

```
\brief Divide two 32-bit integers to create a 32-bit scaled number.

Implemented with one 64-bit integer divide/remainder pair.

\pre \c Dividend and \c Divisor are non-zero.
```

<a id="sym-1934201"></a>

## llvm::ScaledNumbers::getQuotient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 154 · function

```
std::pair<DigitsT,int16_t> llvm::ScaledNumbers::getQuotient(DigitsT Dividend,DigitsT Divisor)
```

AST · строки 154–168

```
155 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
156 Операция — static_assert(sizeof(DigitsT) == 4 || sizeof(DigitsT) == 8, "expected 32-bit or 64-bit digits");
160 Если (!Dividend)
161   Возвращает std::make_pair(0, 0)
162 Если (!Divisor)
163   Возвращает std::make_pair(std::numeric_limits<DigitsT>::max(), MaxScale)
165 Если (getWidth<DigitsT>() == 64)
166   Возвращает divide64(Dividend, Divisor)
167 Возвращает divide32(Dividend, Divisor)
```

<a id="sym-1934202"></a>

## llvm::ScaledNumbers::getQuotient32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 171 · function

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::getQuotient32(uint32_t Dividend,uint32_t Divisor)
```

Возвращает результат getQuotient с аргументами Dividend, Divisor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает getQuotient(Dividend, Divisor)
```

<a id="sym-1934203"></a>

## llvm::ScaledNumbers::getQuotient64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 177 · function

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::getQuotient64(uint64_t Dividend,uint64_t Divisor)
```

Возвращает результат getQuotient с аргументами Dividend, Divisor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает getQuotient(Dividend, Divisor)
```

<a id="sym-1934204"></a>

## llvm::ScaledNumbers::getLgImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 189 · function

```
std::pair<int32_t,int> llvm::ScaledNumbers::getLgImpl(DigitsT Digits,int16_t Scale)
```

AST · строки 189–207

```
190 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
192 Если (!Digits)
193   Возвращает std::make_pair(INT32_MIN, 0)
196 Объявляет — int32_t LocalFloor = sizeof(Digits) * 8 - countLeadingZeros(Digits) - 1;
199 Объявляет — int32_t Floor = Scale + LocalFloor;
200 Если (Digits == UINT64_C(1) << LocalFloor)
201   Возвращает std::make_pair(Floor, 0)
204 Вызывает assert(LocalFloor >= 1)
205 Объявляет — bool Round = Digits & UINT64_C(1) << (LocalFloor - 1);
206 Возвращает std::make_pair(Floor + Round, Round ? 1 : -1)
```

<a id="sym-1934205"></a>

## llvm::ScaledNumbers::getLg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 214 · function

```
int32_t llvm::ScaledNumbers::getLg(DigitsT Digits,int16_t Scale)
```

AST · строки 214–216

```
215 Возвращает getLgImpl(Digits, Scale).first
```

<a id="sym-1934206"></a>

## llvm::ScaledNumbers::getLgFloor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 223 · function

```
int32_t llvm::ScaledNumbers::getLgFloor(DigitsT Digits,int16_t Scale)
```

AST · строки 223–226

```
224 Объявляет — auto Lg = getLgImpl(Digits, Scale);
225 Возвращает Lg.first - (Lg.second > 0)
```

<a id="sym-1934207"></a>

## llvm::ScaledNumbers::getLgCeiling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 233 · function

```
int32_t llvm::ScaledNumbers::getLgCeiling(DigitsT Digits,int16_t Scale)
```

AST · строки 233–236

```
234 Объявляет — auto Lg = getLgImpl(Digits, Scale);
235 Возвращает Lg.first + (Lg.second < 0)
```

<a id="sym-1934208"></a>

## llvm::ScaledNumbers::compareImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 245 · prototype

```
int llvm::ScaledNumbers::compareImpl(uint64_t L,uint64_t R,int ScaleDiff)
```

Комментарий исходника

```
\brief Implementation for comparing scaled numbers.

Compare two 64-bit numbers with different scales.  Given that the scale of
\c L is higher than that of \c R by \c ScaleDiff, compare them.  Return -1,
1, and 0 for less than, greater than, and equal, respectively.

\pre 0 <= ScaleDiff < 64.
```

<a id="sym-1934209"></a>

## llvm::ScaledNumbers::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 252 · function

```
int llvm::ScaledNumbers::compare(DigitsT LDigits,int16_t LScale,DigitsT RDigits,int16_t RScale)
```

AST · строки 252–272

```
253 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
256 Если (!LDigits)
257   Возвращает RDigits ? -1 : 0
258 Если (!RDigits)
259   Возвращает 1
263 Объявляет — int32_t lgL = getLgFloor(LDigits, LScale), lgR = getLgFloor(RDigits, RScale);
264 Если (lgL != lgR)
265   Возвращает lgL < lgR ? -1 : 1
268 Если (LScale < RScale)
269   Возвращает compareImpl(LDigits, RDigits, RScale - LScale)
271 Возвращает -compareImpl(RDigits, LDigits, LScale - RScale)
```

<a id="sym-1934210"></a>

## llvm::ScaledNumbers::matchScales

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 287 · function

```
int16_t llvm::ScaledNumbers::matchScales(DigitsT & LDigits,int16_t & LScale,DigitsT & RDigits,int16_t & RScale)
```

AST · строки 287–325

```
289 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
291 Если (LScale < RScale)
293   Возвращает matchScales(RDigits, RScale, LDigits, LScale)
294 Если (!LDigits)
295   Возвращает RScale
296 Если (!RDigits || LScale == RScale)
297   Возвращает LScale
300 Объявляет — int32_t ScaleDiff = int32_t(LScale) - RScale;
301 Если (ScaleDiff >= 2 * getWidth<DigitsT>())
303   Записывает в RDigits значение 0
304   Возвращает LScale
308 Объявляет — int32_t ShiftL = std::min<int32_t>(countLeadingZeros(LDigits), ScaleDiff);
309 Вызывает assert(ShiftL < getWidth<DigitsT>() && "can't shift more than width")
311 Объявляет — int32_t ShiftR = ScaleDiff - ShiftL;
312 Если (ShiftR >= getWidth<DigitsT>())
314   Записывает в RDigits значение 0
315   Возвращает LScale
318 Обновляет LDigits операцией <<= с ShiftL
319 Обновляет RDigits операцией >>= с ShiftR
321 Обновляет LScale операцией -= с ShiftL
322 Обновляет RScale операцией += с ShiftR
323 Вызывает assert(LScale == RScale && "scales should match")
324 Возвращает LScale
```

<a id="sym-1934211"></a>

## llvm::ScaledNumbers::getSum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 333 · function

```
std::pair<DigitsT,int16_t> llvm::ScaledNumbers::getSum(DigitsT LDigits,int16_t LScale,DigitsT RDigits,int16_t RScale)
```

AST · строки 333–353

```
335 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
339 Вызывает assert(LScale < INT16_MAX && "scale too large")
340 Вызывает assert(RScale < INT16_MAX && "scale too large")
343 Объявляет — int16_t Scale = matchScales(LDigits, LScale, RDigits, RScale);
346 Объявляет — DigitsT Sum = LDigits + RDigits;
347 Если (Sum >= RDigits)
348   Возвращает std::make_pair(Sum, Scale)
351 Объявляет — DigitsT HighBit = DigitsT(1) << (getWidth<DigitsT>() - 1);
352 Возвращает std::make_pair(HighBit | Sum >> 1, Scale + 1)
```

<a id="sym-1934212"></a>

## llvm::ScaledNumbers::getSum32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 356 · function

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::getSum32(uint32_t LDigits,int16_t LScale,uint32_t RDigits,int16_t RScale)
```

Возвращает результат getSum с аргументами LDigits, LScale, RDigits, RScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает getSum(LDigits, LScale, RDigits, RScale)
```

<a id="sym-1934213"></a>

## llvm::ScaledNumbers::getSum64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 362 · function

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::getSum64(uint64_t LDigits,int16_t LScale,uint64_t RDigits,int16_t RScale)
```

Возвращает результат getSum с аргументами LDigits, LScale, RDigits, RScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает getSum(LDigits, LScale, RDigits, RScale)
```

<a id="sym-1934214"></a>

## llvm::ScaledNumbers::getDifference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 373 · function

```
std::pair<DigitsT,int16_t> llvm::ScaledNumbers::getDifference(DigitsT LDigits,int16_t LScale,DigitsT RDigits,int16_t RScale)
```

AST · строки 373–396

```
375 Операция — static_assert(!std::numeric_limits<DigitsT>::is_signed, "expected unsigned");
378 Объявляет — const DigitsT SavedRDigits = RDigits;
379 Объявляет — const int16_t SavedRScale = RScale;
380 Вызывает matchScales(LDigits, LScale, RDigits, RScale)
383 Если (LDigits <= RDigits)
384   Возвращает std::make_pair(0, 0)
385 Если (RDigits || !SavedRDigits)
386   Возвращает std::make_pair(LDigits - RDigits, LScale)
391 Объявляет — const auto RLgFloor = getLgFloor(SavedRDigits, SavedRScale);
392 Если (!compare(LDigits, LScale, DigitsT(1), RLgFloor + getWidth<DigitsT>()))
393   Возвращает std::make_pair(std::numeric_limits<DigitsT>::max(), RLgFloor)
395 Возвращает std::make_pair(LDigits, LScale)
```

<a id="sym-1934215"></a>

## llvm::ScaledNumbers::getDifference32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 399 · function

```
std::pair<uint32_t,int16_t> llvm::ScaledNumbers::getDifference32(uint32_t LDigits,int16_t LScale,uint32_t RDigits,int16_t RScale)
```

Возвращает результат getDifference с аргументами LDigits, LScale, RDigits, RScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–404

```
403 Возвращает getDifference(LDigits, LScale, RDigits, RScale)
```

<a id="sym-1934216"></a>

## llvm::ScaledNumbers::getDifference64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 407 · function

```
std::pair<uint64_t,int16_t> llvm::ScaledNumbers::getDifference64(uint64_t LDigits,int16_t LScale,uint64_t RDigits,int16_t RScale)
```

Возвращает результат getDifference с аргументами LDigits, LScale, RDigits, RScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–412

```
411 Возвращает getDifference(LDigits, LScale, RDigits, RScale)
```

<a id="sym-1934217"></a>

## llvm::ScaledNumberBase::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 424 · prototype

```
void llvm::ScaledNumberBase::dump(uint64_t D,int16_t E,int Width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934218"></a>

## llvm::ScaledNumberBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 425 · prototype

```
raw_ostream & llvm::ScaledNumberBase::print(raw_ostream & OS,uint64_t D,int16_t E,int Width,unsigned Precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934219"></a>

## llvm::ScaledNumberBase::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 427 · prototype

```
std::string llvm::ScaledNumberBase::toString(uint64_t D,int16_t E,int Width,unsigned Precision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934220"></a>

## llvm::ScaledNumberBase::countLeadingZeros32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 429 · function

```
int llvm::ScaledNumberBase::countLeadingZeros32(uint32_t N)
```

Возвращает результат countLeadingZeros с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–429

```
429 Возвращает countLeadingZeros(N)
```

<a id="sym-1934221"></a>

## llvm::ScaledNumberBase::countLeadingZeros64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 430 · function

```
int llvm::ScaledNumberBase::countLeadingZeros64(uint64_t N)
```

Возвращает результат countLeadingZeros с аргументами N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает countLeadingZeros(N)
```

<a id="sym-1934222"></a>

## llvm::ScaledNumberBase::getHalf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 431 · function

```
uint64_t llvm::ScaledNumberBase::getHalf(uint64_t N)
```

AST · строки 431–431

```
431 Возвращает (N >> 1) + (N & 1)
```

<a id="sym-1934223"></a>

## llvm::ScaledNumberBase::splitSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 433 · function

```
std::pair<uint64_t,bool> llvm::ScaledNumberBase::splitSigned(int64_t N)
```

AST · строки 433–438

```
434 Если (N >= 0)
435   Возвращает std::make_pair(N, false)
436 Объявляет — uint64_t Unsigned = N == INT64_MIN ? UINT64_C(1) << 63 : uint64_t(-N);
437 Возвращает std::make_pair(Unsigned, true)
```

<a id="sym-1934224"></a>

## llvm::ScaledNumberBase::joinSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 439 · function

```
int64_t llvm::ScaledNumberBase::joinSigned(uint64_t U,bool IsNeg)
```

AST · строки 439–443

```
440 Если (U > uint64_t(INT64_MAX))
441   Возвращает IsNeg ? INT64_MIN : INT64_MAX
442 Возвращает IsNeg ? -int64_t(U) : int64_t(U)
```

<a id="sym-1934225"></a>

## llvm::ScaledNumber::ScaledNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 511 · function

```
llvm::ScaledNumber::ScaledNumber()
```

AST · строки 511–511

```
511 Инициализирует — : Digits(0), Scale(0)
511 Пустое тело функции.
```

<a id="sym-1934226"></a>

## llvm::ScaledNumber::ScaledNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 513 · function

```
llvm::ScaledNumber::ScaledNumber(DigitsType Digits,int16_t Scale)
```

AST · строки 513–514

```
514 Инициализирует — : Digits(Digits), Scale(Scale)
514 Пустое тело функции.
```

<a id="sym-1934227"></a>

## llvm::ScaledNumber::ScaledNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 517 · function

```
llvm::ScaledNumber::ScaledNumber(const std::pair<DigitsT,int16_t> & X)
```

AST · строки 517–518

```
518 Инициализирует — : Digits(X.first), Scale(X.second)
518 Пустое тело функции.
```

<a id="sym-1934228"></a>

## llvm::ScaledNumber::getZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 521 · function

```
ScaledNumber llvm::ScaledNumber::getZero()
```

Возвращает результат ScaledNumber с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–521

```
521 Возвращает ScaledNumber(0, 0)
```

<a id="sym-1934229"></a>

## llvm::ScaledNumber::getOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 522 · function

```
ScaledNumber llvm::ScaledNumber::getOne()
```

Возвращает результат ScaledNumber с аргументами 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–522

```
522 Возвращает ScaledNumber(1, 0)
```

<a id="sym-1934230"></a>

## llvm::ScaledNumber::getLargest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 523 · function

```
ScaledNumber llvm::ScaledNumber::getLargest()
```

AST · строки 523–525

```
524 Возвращает ScaledNumber(DigitsLimits::max(), ScaledNumbers::MaxScale)
```

<a id="sym-1934231"></a>

## llvm::ScaledNumber::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 526 · function

```
ScaledNumber llvm::ScaledNumber::get(uint64_t N)
```

Возвращает результат adjustToWidth с аргументами N, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает adjustToWidth(N, 0)
```

<a id="sym-1934232"></a>

## llvm::ScaledNumber::getInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 527 · function

```
ScaledNumber llvm::ScaledNumber::getInverse(uint64_t N)
```

AST · строки 527–529

```
528 Возвращает get(N).invert()
```

<a id="sym-1934233"></a>

## llvm::ScaledNumber::getFraction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 530 · function

```
ScaledNumber llvm::ScaledNumber::getFraction(DigitsType N,DigitsType D)
```

Возвращает результат getQuotient с аргументами N, D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–532

```
531 Возвращает getQuotient(N, D)
```

<a id="sym-1934234"></a>

## llvm::ScaledNumber::getScale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 534 · function

```
int16_t llvm::ScaledNumber::getScale() const
```

AST · строки 534–534

```
534 Возвращает Scale
```

<a id="sym-1934235"></a>

## llvm::ScaledNumber::getDigits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 535 · function

```
DigitsType llvm::ScaledNumber::getDigits() const
```

AST · строки 535–535

```
535 Возвращает Digits
```

<a id="sym-1934236"></a>

## llvm::ScaledNumber::toInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 541 · prototype

```
IntT llvm::ScaledNumber::toInt() const
```

[Разбор связанной реализации](symbols-1935.md#sym-1934280)

Комментарий исходника

```
\brief Convert to the given integer type.

Convert to \c IntT using simple saturating arithmetic, truncating if
necessary.
```

<a id="sym-1934237"></a>

## llvm::ScaledNumber::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 543 · function

```
bool llvm::ScaledNumber::isZero() const
```

Возвращает результат применения оператора ! к Digits.

AST · строки 543–543

```
543 Возвращает !Digits
```

<a id="sym-1934238"></a>

## llvm::ScaledNumber::isLargest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 544 · function

```
bool llvm::ScaledNumber::isLargest() const
```

AST · строки 544–544

```
544 Возвращает *this == getLargest()
```

<a id="sym-1934239"></a>

## llvm::ScaledNumber::isOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 545 · function

```
bool llvm::ScaledNumber::isOne() const
```

AST · строки 545–549

```
546 Если (Scale > 0 || Scale <= -Width)
547   Возвращает false
548 Возвращает Digits == DigitsType(1) << -Scale
```

<a id="sym-1934240"></a>

## llvm::ScaledNumber::lg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 554 · function

```
int32_t llvm::ScaledNumber::lg() const
```

Возвращает результат ScaledNumbers::getLg с аргументами Digits, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–554

```
554 Возвращает ScaledNumbers::getLg(Digits, Scale)
```

<a id="sym-1934241"></a>

## llvm::ScaledNumber::lgFloor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 559 · function

```
int32_t llvm::ScaledNumber::lgFloor() const
```

Возвращает результат ScaledNumbers::getLgFloor с аргументами Digits, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает ScaledNumbers::getLgFloor(Digits, Scale)
```

<a id="sym-1934242"></a>

## llvm::ScaledNumber::lgCeiling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 564 · function

```
int32_t llvm::ScaledNumber::lgCeiling() const
```

Возвращает результат ScaledNumbers::getLgCeiling с аргументами Digits, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–566

```
565 Возвращает ScaledNumbers::getLgCeiling(Digits, Scale)
```

<a id="sym-1934243"></a>

## llvm::ScaledNumber::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 568 · function

```
bool llvm::ScaledNumber::operator ==(const ScaledNumber & X) const
```

AST · строки 568–568

```
568 Возвращает compare(X) == 0
```

<a id="sym-1934244"></a>

## llvm::ScaledNumber::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 569 · function

```
bool llvm::ScaledNumber::operator <(const ScaledNumber & X) const
```

AST · строки 569–569

```
569 Возвращает compare(X) < 0
```

<a id="sym-1934245"></a>

## llvm::ScaledNumber::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 570 · function

```
bool llvm::ScaledNumber::operator !=(const ScaledNumber & X) const
```

AST · строки 570–570

```
570 Возвращает compare(X) != 0
```

<a id="sym-1934246"></a>

## llvm::ScaledNumber::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 571 · function

```
bool llvm::ScaledNumber::operator >(const ScaledNumber & X) const
```

AST · строки 571–571

```
571 Возвращает compare(X) > 0
```

<a id="sym-1934247"></a>

## llvm::ScaledNumber::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 572 · function

```
bool llvm::ScaledNumber::operator <=(const ScaledNumber & X) const
```

AST · строки 572–572

```
572 Возвращает compare(X) <= 0
```

<a id="sym-1934248"></a>

## llvm::ScaledNumber::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 573 · function

```
bool llvm::ScaledNumber::operator >=(const ScaledNumber & X) const
```

AST · строки 573–573

```
573 Возвращает compare(X) >= 0
```

<a id="sym-1934249"></a>

## llvm::ScaledNumber::operator !

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 575 · function

```
bool llvm::ScaledNumber::operator !() const
```

Возвращает результат isZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–575

```
575 Возвращает isZero()
```

<a id="sym-1934250"></a>

## llvm::ScaledNumber::toString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 596 · function

```
std::string llvm::ScaledNumber::toString(unsigned Precision=DefaultPrecision)
```

Возвращает результат ScaledNumberBase::toString с аргументами Digits, Scale, Width, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–598

```
597 Возвращает ScaledNumberBase::toString(Digits, Scale, Width, Precision)
```

<a id="sym-1934251"></a>

## llvm::ScaledNumber::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 603 · function

```
raw_ostream & llvm::ScaledNumber::print(raw_ostream & OS,unsigned Precision=DefaultPrecision) const
```

Возвращает результат ScaledNumberBase::print с аргументами OS, Digits, Scale, Width, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 603–606

```
605 Возвращает ScaledNumberBase::print(OS, Digits, Scale, Width, Precision)
```

<a id="sym-1934252"></a>

## llvm::ScaledNumber::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 607 · function

```
void llvm::ScaledNumber::dump() const
```

Возвращает результат ScaledNumberBase::dump с аргументами Digits, Scale, Width. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–607

```
607 Возвращает ScaledNumberBase::dump(Digits, Scale, Width)
```

<a id="sym-1934253"></a>

## llvm::ScaledNumber::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 609 · function

```
ScaledNumber & llvm::ScaledNumber::operator +=(const ScaledNumber & X)
```

Границы Ctags · строки 609–616

```
610 Записывает в std::tie(Digits, Scale) значение ScaledNumbers::getSum(Digits, Scale, X.Digits, X.Scale)
613 Если (Scale > ScaledNumbers::MaxScale)
614   Записывает в *this значение getLargest()
615 Возвращает *this
```

<a id="sym-1934254"></a>

## llvm::ScaledNumber::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 617 · function

```
ScaledNumber & llvm::ScaledNumber::operator -=(const ScaledNumber & X)
```

Границы Ctags · строки 617–621

```
618 Записывает в std::tie(Digits, Scale) значение ScaledNumbers::getDifference(Digits, Scale, X.Digits, X.Scale)
620 Возвращает *this
```

<a id="sym-1934255"></a>

## llvm::ScaledNumber::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 622 · prototype

```
ScaledNumber & llvm::ScaledNumber::operator *=(const ScaledNumber & X)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934256"></a>

## llvm::ScaledNumber::operator /=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 623 · prototype

```
ScaledNumber & llvm::ScaledNumber::operator /=(const ScaledNumber & X)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934257"></a>

## llvm::ScaledNumber::operator <<=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 624 · function

```
ScaledNumber & llvm::ScaledNumber::operator <<=(int16_t Shift)
```

Границы Ctags · строки 624–627

```
625 Вызывает shiftLeft(Shift)
626 Возвращает *this
```

<a id="sym-1934258"></a>

## llvm::ScaledNumber::operator >>=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 628 · function

```
ScaledNumber & llvm::ScaledNumber::operator >>=(int16_t Shift)
```

Границы Ctags · строки 628–631

```
629 Вызывает shiftRight(Shift)
630 Возвращает *this
```

<a id="sym-1934259"></a>

## llvm::ScaledNumber::shiftLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 634 · prototype

```
void llvm::ScaledNumber::shiftLeft(int32_t Shift)
```

[Разбор связанной реализации](symbols-1935.md#sym-1934283)

<a id="sym-1934260"></a>

## llvm::ScaledNumber::shiftRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 635 · prototype

```
void llvm::ScaledNumber::shiftRight(int32_t Shift)
```

[Разбор связанной реализации](symbols-1935.md#sym-1934284)

<a id="sym-1934261"></a>

## llvm::ScaledNumber::matchScales

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 644 · function

```
ScaledNumber llvm::ScaledNumber::matchScales(ScaledNumber X)
```

AST · строки 644–647

```
645 Вызывает ScaledNumbers::matchScales(Digits, Scale, X.Digits, X.Scale)
646 Возвращает X
```

<a id="sym-1934262"></a>

## llvm::ScaledNumber::scale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 654 · prototype

```
uint64_t llvm::ScaledNumber::scale(uint64_t N) const
```

Комментарий исходника

```
\brief Scale a large number accurately.

Scale N (multiply it by this).  Uses full precision multiplication, even
if Width is smaller than 64, so information is not lost.
```

<a id="sym-1934263"></a>

## llvm::ScaledNumber::scaleByInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 655 · function

```
uint64_t llvm::ScaledNumber::scaleByInverse(uint64_t N) const
```

AST · строки 655–659

```
658 Возвращает inverse().scale(N)
```

<a id="sym-1934264"></a>

## llvm::ScaledNumber::scale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 660 · function

```
int64_t llvm::ScaledNumber::scale(int64_t N) const
```

AST · строки 660–663

```
661 Объявляет — std::pair<uint64_t, bool> Unsigned = splitSigned(N);
662 Возвращает joinSigned(scale(Unsigned.first), Unsigned.second)
```

<a id="sym-1934265"></a>

## llvm::ScaledNumber::scaleByInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 664 · function

```
int64_t llvm::ScaledNumber::scaleByInverse(int64_t N) const
```

AST · строки 664–667

```
665 Объявляет — std::pair<uint64_t, bool> Unsigned = splitSigned(N);
666 Возвращает joinSigned(scaleByInverse(Unsigned.first), Unsigned.second)
```

<a id="sym-1934266"></a>

## llvm::ScaledNumber::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 669 · function

```
int llvm::ScaledNumber::compare(const ScaledNumber & X) const
```

Возвращает результат ScaledNumbers::compare с аргументами Digits, Scale, X.Digits, X.Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–671

```
670 Возвращает ScaledNumbers::compare(Digits, Scale, X.Digits, X.Scale)
```

<a id="sym-1934267"></a>

## llvm::ScaledNumber::compareTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 672 · function

```
int llvm::ScaledNumber::compareTo(uint64_t N) const
```

AST · строки 672–674

```
673 Возвращает ScaledNumbers::compare<uint64_t>(Digits, Scale, N, 0)
```

<a id="sym-1934268"></a>

## llvm::ScaledNumber::compareTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 675 · function

```
int llvm::ScaledNumber::compareTo(int64_t N) const
```

AST · строки 675–675

```
675 Возвращает N < 0 ? 1 : compareTo(uint64_t(N))
```

<a id="sym-1934269"></a>

## llvm::ScaledNumber::invert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 677 · function

```
ScaledNumber & llvm::ScaledNumber::invert()
```

Границы Ctags · строки 677–677

```
677 Возвращает *this = ScaledNumber::get(1) / *this
```

<a id="sym-1934270"></a>

## llvm::ScaledNumber::inverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 678 · function

```
ScaledNumber llvm::ScaledNumber::inverse() const
```

AST · строки 678–678

```
678 Возвращает ScaledNumber(*this).invert()
```

<a id="sym-1934271"></a>

## llvm::ScaledNumber::getProduct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 681 · function

```
ScaledNumber llvm::ScaledNumber::getProduct(DigitsType LHS,DigitsType RHS)
```

Возвращает результат ScaledNumbers::getProduct с аргументами LHS, RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–683

```
682 Возвращает ScaledNumbers::getProduct(LHS, RHS)
```

<a id="sym-1934272"></a>

## llvm::ScaledNumber::getQuotient

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 684 · function

```
ScaledNumber llvm::ScaledNumber::getQuotient(DigitsType Dividend,DigitsType Divisor)
```

Возвращает результат ScaledNumbers::getQuotient с аргументами Dividend, Divisor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–686

```
685 Возвращает ScaledNumbers::getQuotient(Dividend, Divisor)
```

<a id="sym-1934273"></a>

## llvm::ScaledNumber::countLeadingZerosWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 688 · function

```
int llvm::ScaledNumber::countLeadingZerosWidth(DigitsType Digits)
```

AST · строки 688–694

```
689 Если (Width == 64)
690   Возвращает countLeadingZeros64(Digits)
691 Если (Width == 32)
692   Возвращает countLeadingZeros32(Digits)
693 Возвращает countLeadingZeros32(Digits) + Width - 32
```

<a id="sym-1934274"></a>

## llvm::ScaledNumber::adjustToWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 701 · function

```
ScaledNumber llvm::ScaledNumber::adjustToWidth(uint64_t N,int32_t Shift)
```

AST · строки 701–707

```
702 Вызывает assert(Shift >= ScaledNumbers::MinScale && "Shift should be close to 0")
703 Вызывает assert(Shift <= ScaledNumbers::MaxScale - 64 && "Shift should be close to 0")
705 Объявляет — auto Adjusted = ScaledNumbers::getAdjusted<DigitsT>(N, Shift);
706 Возвращает Adjusted
```

<a id="sym-1934275"></a>

## llvm::ScaledNumber::getRounded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 709 · function

```
ScaledNumber llvm::ScaledNumber::getRounded(ScaledNumber P,bool Round)
```

AST · строки 709–715

```
711 Если (P.isLargest())
712   Возвращает P
714 Возвращает ScaledNumbers::getRounded(P.Digits, P.Scale, Round)
```

<a id="sym-1934276"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 731 · function

```
llvm::operator <<(const ScaledNumber<DigitsT> & L,int16_t Shift)
```

AST · строки 731–734

```
733 Возвращает ScaledNumber<DigitsT>(L) <<= Shift
```

<a id="sym-1934277"></a>

## llvm::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 737 · function

```
ScaledNumber<DigitsT> llvm::operator >>(const ScaledNumber<DigitsT> & L,int16_t Shift)
```

AST · строки 737–740

```
739 Возвращает ScaledNumber<DigitsT>(L) >>= Shift
```

<a id="sym-1934278"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 743 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const ScaledNumber<DigitsT> & X)
```

Возвращает результат X.print с аргументами OS, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 743–745

```
744 Возвращает X.print(OS, 10)
```

<a id="sym-1934279"></a>

## llvm::ScaledNumber::scale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 771 · function

```
llvm::ScaledNumber::scale(uint64_t N) const
```

AST · строки 771–777

```
772 Если (Width == 64 || N <= DigitsLimits::max())
773   Возвращает (get(N) * *this).template toInt<uint64_t>()
776 Возвращает ScaledNumber<uint64_t>(Digits, Scale).scale(N)
```

<a id="sym-1934280"></a>

## llvm::ScaledNumber::toInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 781 · function

```
IntT llvm::ScaledNumber::toInt() const
```

AST · строки 781–798

```
782 Операция — typedef std::numeric_limits<IntT> Limits;
783 Если (*this < 1)
784   Возвращает 0
785 Если (*this >= Limits::max())
786   Возвращает Limits::max()
788 Объявляет — IntT N = Digits;
789 Если (Scale > 0)
790   Вызывает assert(size_t(Scale) < sizeof(IntT) * 8)
791   Возвращает N << Scale
793 Если (Scale < 0)
794   Вызывает assert(size_t(-Scale) < sizeof(IntT) * 8)
795   Возвращает N >> -Scale
797 Возвращает N
```

<a id="sym-1934281"></a>

## llvm::ScaledNumber::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 802 · function

```
ScaledNumber<DigitsT> & llvm::ScaledNumber::operator *=(const ScaledNumber & X)
```

AST · строки 802–816

```
803 Если (isZero())
804   Возвращает *this
805 Если (X.isZero())
806   Возвращает *this = X
809 Объявляет — int32_t Scales = int32_t(Scale) + int32_t(X.Scale);
812 Записывает в *this значение getProduct(Digits, X.Digits)
815 Возвращает *this <<= Scales
```

<a id="sym-1934282"></a>

## llvm::ScaledNumber::operator /=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 819 · function

```
ScaledNumber<DigitsT> & llvm::ScaledNumber::operator /=(const ScaledNumber & X)
```

AST · строки 819–833

```
820 Если (isZero())
821   Возвращает *this
822 Если (X.isZero())
823   Возвращает *this = getLargest()
826 Объявляет — int32_t Scales = int32_t(Scale) - int32_t(X.Scale);
829 Записывает в *this значение getQuotient(Digits, X.Digits)
832 Возвращает *this <<= Scales
```

<a id="sym-1934283"></a>

## llvm::ScaledNumber::shiftLeft

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 834 · function

```
void llvm::ScaledNumber::shiftLeft(int32_t Shift)
```

AST · строки 834–863

```
835 Если (!Shift || isZero())
836   Завершает вызов без значения
837 Вызывает assert(Shift != INT32_MIN)
838 Если (Shift < 0)
839   Вызывает shiftRight(-Shift)
840   Завершает вызов без значения
844 Объявляет — int32_t ScaleShift = std::min(Shift, ScaledNumbers::MaxScale - Scale);
845 Обновляет Scale операцией += с ScaleShift
846 Если (ScaleShift == Shift)
847   Завершает вызов без значения
850 Если (isLargest())
851   Завершает вызов без значения
854 Обновляет Shift операцией -= с ScaleShift
855 Если (Shift > countLeadingZerosWidth(Digits))
857   Записывает в *this значение getLargest()
858   Завершает вызов без значения
861 Обновляет Digits операцией <<= с Shift
862 Завершает вызов без значения
```

<a id="sym-1934284"></a>

## llvm::ScaledNumber::shiftRight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ScaledNumber.h, строка 865 · function

```
void llvm::ScaledNumber::shiftRight(int32_t Shift)
```

AST · строки 865–890

```
866 Если (!Shift || isZero())
867   Завершает вызов без значения
868 Вызывает assert(Shift != INT32_MIN)
869 Если (Shift < 0)
870   Вызывает shiftLeft(-Shift)
871   Завершает вызов без значения
875 Объявляет — int32_t ScaleShift = std::min(Shift, Scale - ScaledNumbers::MinScale);
876 Обновляет Scale операцией -= с ScaleShift
877 Если (ScaleShift == Shift)
878   Завершает вызов без значения
881 Обновляет Shift операцией -= с ScaleShift
882 Если (Shift >= Width)
884   Записывает в *this значение getZero()
885   Завершает вызов без значения
888 Обновляет Digits операцией >>= с Shift
889 Завершает вызов без значения
```

<a id="sym-1934285"></a>

## llvm::sys::RunInterruptHandlers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 29 · prototype

```
void llvm::sys::RunInterruptHandlers()
```

Комментарий исходника

```
This function runs all the registered interrupt handlers, including the
removal of files registered by RemoveFileOnSignal.
```

<a id="sym-1934286"></a>

## llvm::sys::RemoveFileOnSignal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 34 · prototype

```
bool llvm::sys::RemoveFileOnSignal(StringRef Filename,std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
This function registers signal handlers to ensure that if a signal gets
delivered that the named file is removed.
@brief Remove a file if a fatal signal occurs.
```

<a id="sym-1934287"></a>

## llvm::sys::DontRemoveFileOnSignal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 38 · prototype

```
void llvm::sys::DontRemoveFileOnSignal(StringRef Filename)
```

Комментарий исходника

```
This function removes a file from the list of files to be removed on
signal delivery.
```

<a id="sym-1934288"></a>

## llvm::sys::PrintStackTraceOnErrorSignal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 43 · prototype

```
void llvm::sys::PrintStackTraceOnErrorSignal(bool DisableCrashReporting=false)
```

Комментарий исходника

```
When an error signal (such as SIBABRT or SIGSEGV) is delivered to the
process, print a stack trace and then exit.
@brief Print a stack trace if a fatal signal occurs.
```

<a id="sym-1934289"></a>

## llvm::sys::DisableSystemDialogsOnCrash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 46 · prototype

```
void llvm::sys::DisableSystemDialogsOnCrash()
```

Комментарий исходника

```
Disable all system dialog boxes that appear when the process crashes.
```

<a id="sym-1934290"></a>

## llvm::sys::PrintStackTrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 49 · prototype

```
void llvm::sys::PrintStackTrace(raw_ostream & OS)
```

Комментарий исходника

```
\brief Print the stack trace using the given \c raw_ostream object.
```

<a id="sym-1934291"></a>

## llvm::sys::AddSignalHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 54 · prototype

```
void llvm::sys::AddSignalHandler(void (* FnPtr)(void *),void * Cookie)
```

Комментарий исходника

```
AddSignalHandler - Add a function to be called when an abort/kill signal
is delivered to the process.  The handler can have a cookie passed to it
to identify what instance of the handler it is.
```

<a id="sym-1934292"></a>

## llvm::sys::SetInterruptFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Signals.h, строка 65 · prototype

```
void llvm::sys::SetInterruptFunction(void (* IF)())
```

Комментарий исходника

```
This function registers a function to be called when the user "interrupts"
the program (typically by pressing ctrl-c).  When the user interrupts the
program, the specified interrupt function is called instead of the program
being killed, and the interrupt function automatically disabled.  Note
that interrupt functions are not allowed to call any non-reentrant
functions.  An null interrupt function pointer disables the current
installed function.  Note also that the handler may be executed on a
different thread on some platforms.
@brief Register a function to be called when ctrl-c is pressed.
```

<a id="sym-1934293"></a>

## llvm::SourceMgr::SrcBuffer::SrcBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 55 · function

```
llvm::SourceMgr::SrcBuffer::SrcBuffer()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1934294"></a>

## llvm::SourceMgr::SrcBuffer::SrcBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 57 · function

```
llvm::SourceMgr::SrcBuffer::SrcBuffer(SrcBuffer && O)
```

AST · строки 57–58

```
58 Инициализирует — : Buffer(std::move(O.Buffer)), IncludeLoc(O.IncludeLoc)
58 Пустое тело функции.
```

<a id="sym-1934295"></a>

## llvm::SourceMgr::isValidBufferID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 74 · function

```
bool llvm::SourceMgr::isValidBufferID(unsigned i) const
```

AST · строки 74–74

```
74 Возвращает i && i <= Buffers.size()
```

<a id="sym-1934296"></a>

## llvm::SourceMgr::SourceMgr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 76 · prototype

```
llvm::SourceMgr::SourceMgr(const SourceMgr &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934297"></a>

## llvm::SourceMgr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 77 · prototype

```
void llvm::SourceMgr::operator =(const SourceMgr &)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934298"></a>

## llvm::SourceMgr::SourceMgr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 79 · function

```
llvm::SourceMgr::SourceMgr()
```

AST · строки 79–80

```
80 Инициализирует — : LineNoCache(nullptr), DiagHandler(nullptr), DiagContext(nullptr)
80 Пустое тело функции.
```

<a id="sym-1934299"></a>

## llvm::SourceMgr::~SourceMgr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 81 · prototype

```
llvm::SourceMgr::~SourceMgr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934300"></a>

## llvm::SourceMgr::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 82 · prototype

```
void llvm::SourceMgr::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934301"></a>

## llvm::SourceMgr::setIncludeDirs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 84 · function

```
void llvm::SourceMgr::setIncludeDirs(const std::vector<std::string> & Dirs)
```

Выполняет присваивание IncludeDirectories из Dirs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–86

```
85 Записывает в IncludeDirectories значение Dirs
```

<a id="sym-1934302"></a>

## llvm::SourceMgr::setDiagHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 90 · function

```
void llvm::SourceMgr::setDiagHandler(DiagHandlerTy DH,void * Ctx=nullptr)
```

AST · строки 90–93

```
91 Записывает в DiagHandler значение DH
92 Записывает в DiagContext значение Ctx
```

<a id="sym-1934303"></a>

## llvm::SourceMgr::getDiagHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 95 · function

```
DiagHandlerTy llvm::SourceMgr::getDiagHandler() const
```

AST · строки 95–95

```
95 Возвращает DiagHandler
```

<a id="sym-1934304"></a>

## llvm::SourceMgr::getDiagContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 96 · function

```
void * llvm::SourceMgr::getDiagContext() const
```

AST · строки 96–96

```
96 Возвращает DiagContext
```

<a id="sym-1934305"></a>

## llvm::SourceMgr::getBufferInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 98 · function

```
const SrcBuffer & llvm::SourceMgr::getBufferInfo(unsigned i) const
```

Границы Ctags · строки 98–101

```
99 Вызывает assert(isValidBufferID(i))
100 Возвращает Buffers[i - 1]
```

<a id="sym-1934306"></a>

## llvm::SourceMgr::getMemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 103 · function

```
const MemoryBuffer * llvm::SourceMgr::getMemoryBuffer(unsigned i) const
```

AST · строки 103–106

```
104 Вызывает assert(isValidBufferID(i))
105 Возвращает Buffers[i - 1].Buffer.get()
```

<a id="sym-1934307"></a>

## llvm::SourceMgr::getNumBuffers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 108 · function

```
unsigned llvm::SourceMgr::getNumBuffers() const
```

Возвращает результат Buffers.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает Buffers.size()
```

<a id="sym-1934308"></a>

## llvm::SourceMgr::getMainFileID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 112 · function

```
unsigned llvm::SourceMgr::getMainFileID() const
```

AST · строки 112–115

```
113 Вызывает assert(getNumBuffers())
114 Возвращает 1
```

<a id="sym-1934309"></a>

## llvm::SourceMgr::getParentIncludeLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 117 · function

```
SMLoc llvm::SourceMgr::getParentIncludeLoc(unsigned i) const
```

AST · строки 117–120

```
118 Вызывает assert(isValidBufferID(i))
119 Возвращает Buffers[i - 1].IncludeLoc
```

<a id="sym-1934310"></a>

## llvm::SourceMgr::AddNewSourceBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 124 · function

```
unsigned llvm::SourceMgr::AddNewSourceBuffer(std::unique_ptr<MemoryBuffer> F,SMLoc IncludeLoc)
```

AST · строки 124–131

```
126 Объявляет — SrcBuffer NB;
127 Записывает в NB.Buffer значение std::move(F)
128 Записывает в NB.IncludeLoc значение IncludeLoc
129 Вызывает Buffers.push_back(std::move(NB))
130 Возвращает Buffers.size()
```

<a id="sym-1934311"></a>

## llvm::SourceMgr::AddIncludeFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 139 · prototype

```
unsigned llvm::SourceMgr::AddIncludeFile(const std::string & Filename,SMLoc IncludeLoc,std::string & IncludedFile)
```

Комментарий исходника

```
Search for a file with the specified name in the current directory or in
one of the IncludeDirs.

If no file is found, this returns 0, otherwise it returns the buffer ID
of the stacked file. The full path to the included file can be found in
\p IncludedFile.
```

<a id="sym-1934312"></a>

## llvm::SourceMgr::FindBufferContainingLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 145 · prototype

```
unsigned llvm::SourceMgr::FindBufferContainingLoc(SMLoc Loc) const
```

Комментарий исходника

```
Return the ID of the buffer containing the specified location.

0 is returned if the buffer is not found.
```

<a id="sym-1934313"></a>

## llvm::SourceMgr::FindLineNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 149 · function

```
unsigned llvm::SourceMgr::FindLineNumber(SMLoc Loc,unsigned BufferID=0) const
```

AST · строки 149–151

```
150 Возвращает getLineAndColumn(Loc, BufferID).first
```

<a id="sym-1934314"></a>

## llvm::SourceMgr::getLineAndColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 155 · prototype

```
std::pair<unsigned,unsigned> llvm::SourceMgr::getLineAndColumn(SMLoc Loc,unsigned BufferID=0) const
```

Комментарий исходника

```
Find the line and column number for the specified location in the
specified file. This is not a fast method.
```

<a id="sym-1934315"></a>

## llvm::SourceMgr::PrintMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 162 · prototype

```
void llvm::SourceMgr::PrintMessage(raw_ostream & OS,SMLoc Loc,DiagKind Kind,const Twine & Msg,ArrayRef<SMRange> Ranges=None,ArrayRef<SMFixIt> FixIts=None,bool ShowColors=true) const
```

Комментарий исходника

```
Emit a message about the specified location with the specified string.

\param ShowColors Display colored messages if output is a terminal and
the default error handler is used.
```

<a id="sym-1934316"></a>

## llvm::SourceMgr::PrintMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 169 · prototype

```
void llvm::SourceMgr::PrintMessage(SMLoc Loc,DiagKind Kind,const Twine & Msg,ArrayRef<SMRange> Ranges=None,ArrayRef<SMFixIt> FixIts=None,bool ShowColors=true) const
```

Комментарий исходника

```
Emits a diagnostic to llvm::errs().
```

<a id="sym-1934317"></a>

## llvm::SourceMgr::PrintMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 178 · prototype

```
void llvm::SourceMgr::PrintMessage(raw_ostream & OS,const SMDiagnostic & Diagnostic,bool ShowColors=true) const
```

Комментарий исходника

```
Emits a manually-constructed diagnostic to the given output stream.

\param ShowColors Display colored messages if output is a terminal and
the default error handler is used.
```

<a id="sym-1934318"></a>

## llvm::SourceMgr::GetMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 186 · prototype

```
SMDiagnostic llvm::SourceMgr::GetMessage(SMLoc Loc,DiagKind Kind,const Twine & Msg,ArrayRef<SMRange> Ranges=None,ArrayRef<SMFixIt> FixIts=None) const
```

Комментарий исходника

```
Return an SMDiagnostic at the specified location with the specified
string.

\param Msg If non-null, the kind of message (e.g., "error") which is
prefixed to the message.
```

<a id="sym-1934319"></a>

## llvm::SourceMgr::PrintIncludeStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 196 · prototype

```
void llvm::SourceMgr::PrintIncludeStack(SMLoc IncludeLoc,raw_ostream & OS) const
```

Комментарий исходника

```
Prints the names of included files and the line of the file they were
included from. A diagnostic handler can use this before printing its
custom formatted message.

\param IncludeLoc The location of the include.
\param OS the raw_ostream to print on.
```

<a id="sym-1934320"></a>

## llvm::SMFixIt::SMFixIt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 208 · function

```
llvm::SMFixIt::SMFixIt(SMLoc Loc,const Twine & Insertion)
```

AST · строки 208–211

```
209 Инициализирует — : Range(Loc, Loc), Text(Insertion.str())
210 Вызывает assert(Loc.isValid())
```

<a id="sym-1934321"></a>

## llvm::SMFixIt::SMFixIt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 214 · function

```
llvm::SMFixIt::SMFixIt(SMRange R,const Twine & Replacement)
```

AST · строки 214–217

```
215 Инициализирует — : Range(R), Text(Replacement.str())
216 Вызывает assert(R.isValid())
```

<a id="sym-1934322"></a>

## llvm::SMFixIt::getText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 219 · function

```
StringRef llvm::SMFixIt::getText() const
```

AST · строки 219–219

```
219 Возвращает Text
```

<a id="sym-1934323"></a>

## llvm::SMFixIt::getRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 220 · function

```
SMRange llvm::SMFixIt::getRange() const
```

AST · строки 220–220

```
220 Возвращает Range
```

<a id="sym-1934324"></a>

## llvm::SMFixIt::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 222 · function

```
bool llvm::SMFixIt::operator <(const SMFixIt & Other) const
```

AST · строки 222–228

```
223 Если (Range.Start.getPointer() != Other.Range.Start.getPointer())
224   Возвращает Range.Start.getPointer() < Other.Range.Start.getPointer()
225 Если (Range.End.getPointer() != Other.Range.End.getPointer())
226   Возвращает Range.End.getPointer() < Other.Range.End.getPointer()
227 Возвращает Text < Other.Text
```

<a id="sym-1934325"></a>

## llvm::SMDiagnostic::SMDiagnostic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 246 · function

```
llvm::SMDiagnostic::SMDiagnostic()
```

AST · строки 246–247

```
247 Инициализирует — : SM(nullptr), LineNo(0), ColumnNo(0), Kind(SourceMgr::DK_Error)
247 Пустое тело функции.
```

<a id="sym-1934326"></a>

## llvm::SMDiagnostic::SMDiagnostic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 249 · function

```
llvm::SMDiagnostic::SMDiagnostic(StringRef filename,SourceMgr::DiagKind Knd,StringRef Msg)
```

AST · строки 249–251

```
250 Инициализирует — : SM(nullptr), Filename(filename), LineNo(-1), ColumnNo(-1), Kind(Knd), Message(Msg)
251 Пустое тело функции.
```

<a id="sym-1934327"></a>

## llvm::SMDiagnostic::SMDiagnostic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 254 · prototype

```
llvm::SMDiagnostic::SMDiagnostic(const SourceMgr & sm,SMLoc L,StringRef FN,int Line,int Col,SourceMgr::DiagKind Kind,StringRef Msg,StringRef LineStr,ArrayRef<std::pair<unsigned,unsigned>> Ranges,ArrayRef<SMFixIt> FixIts=None)
```

Комментарий исходника

```
Diagnostic with a location.
```

<a id="sym-1934328"></a>

## llvm::SMDiagnostic::getSourceMgr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 260 · function

```
const SourceMgr * llvm::SMDiagnostic::getSourceMgr() const
```

AST · строки 260–260

```
260 Возвращает SM
```

<a id="sym-1934329"></a>

## llvm::SMDiagnostic::getLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 261 · function

```
SMLoc llvm::SMDiagnostic::getLoc() const
```

AST · строки 261–261

```
261 Возвращает Loc
```

<a id="sym-1934330"></a>

## llvm::SMDiagnostic::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 262 · function

```
StringRef llvm::SMDiagnostic::getFilename() const
```

AST · строки 262–262

```
262 Возвращает Filename
```

<a id="sym-1934331"></a>

## llvm::SMDiagnostic::getLineNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 263 · function

```
int llvm::SMDiagnostic::getLineNo() const
```

AST · строки 263–263

```
263 Возвращает LineNo
```

<a id="sym-1934332"></a>

## llvm::SMDiagnostic::getColumnNo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 264 · function

```
int llvm::SMDiagnostic::getColumnNo() const
```

AST · строки 264–264

```
264 Возвращает ColumnNo
```

<a id="sym-1934333"></a>

## llvm::SMDiagnostic::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 265 · function

```
SourceMgr::DiagKind llvm::SMDiagnostic::getKind() const
```

AST · строки 265–265

```
265 Возвращает Kind
```

<a id="sym-1934334"></a>

## llvm::SMDiagnostic::getMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 266 · function

```
StringRef llvm::SMDiagnostic::getMessage() const
```

AST · строки 266–266

```
266 Возвращает Message
```

<a id="sym-1934335"></a>

## llvm::SMDiagnostic::getLineContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 267 · function

```
StringRef llvm::SMDiagnostic::getLineContents() const
```

AST · строки 267–267

```
267 Возвращает LineContents
```

<a id="sym-1934336"></a>

## llvm::SMDiagnostic::getRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 268 · function

```
ArrayRef<std::pair<unsigned,unsigned>> llvm::SMDiagnostic::getRanges() const
```

AST · строки 268–270

```
269 Возвращает Ranges
```

<a id="sym-1934337"></a>

## llvm::SMDiagnostic::addFixIt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 272 · function

```
void llvm::SMDiagnostic::addFixIt(const SMFixIt & Hint)
```

Передаёт управление FixIts.push_back с аргументами Hint. Сам вызов записан как отдельная инструкция.

AST · строки 272–274

```
273 Вызывает FixIts.push_back(Hint)
```

<a id="sym-1934338"></a>

## llvm::SMDiagnostic::getFixIts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 276 · function

```
ArrayRef<SMFixIt> llvm::SMDiagnostic::getFixIts() const
```

AST · строки 276–278

```
277 Возвращает FixIts
```

<a id="sym-1934339"></a>

## llvm::SMDiagnostic::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SourceMgr.h, строка 280 · prototype

```
void llvm::SMDiagnostic::print(const char * ProgName,raw_ostream & S,bool ShowColors=true,bool ShowKindLabel=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934340"></a>

## llvm::SpecialCaseList::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 65 · prototype

```
std::unique_ptr<SpecialCaseList> llvm::SpecialCaseList::create(const std::vector<std::string> & Paths,std::string & Error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934341"></a>

## llvm::SpecialCaseList::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 68 · prototype

```
std::unique_ptr<SpecialCaseList> llvm::SpecialCaseList::create(const MemoryBuffer * MB,std::string & Error)
```

Комментарий исходника

```
Parses the special case list from a memory buffer. On failure, returns
0 and writes an error message to string.
```

<a id="sym-1934342"></a>

## llvm::SpecialCaseList::createOrDie

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 73 · prototype

```
std::unique_ptr<SpecialCaseList> llvm::SpecialCaseList::createOrDie(const std::vector<std::string> & Paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934343"></a>

## llvm::SpecialCaseList::~SpecialCaseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 75 · prototype

```
llvm::SpecialCaseList::~SpecialCaseList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934344"></a>

## llvm::SpecialCaseList::inSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 82 · prototype

```
bool llvm::SpecialCaseList::inSection(StringRef Section,StringRef Query,StringRef Category=StringRef ()) const
```

Комментарий исходника

```
Returns true, if special case list contains a line
\code
@Section:<E>=@Category
\endcode
and @Query satisfies a wildcard expression <E>.
```

<a id="sym-1934345"></a>

## llvm::SpecialCaseList::SpecialCaseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 86 · prototype

```
llvm::SpecialCaseList::SpecialCaseList(SpecialCaseList const &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934346"></a>

## llvm::SpecialCaseList::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 87 · prototype

```
SpecialCaseList & llvm::SpecialCaseList::operator =(SpecialCaseList const &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934347"></a>

## llvm::SpecialCaseList::SpecialCaseList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 94 · prototype

```
llvm::SpecialCaseList::SpecialCaseList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934348"></a>

## llvm::SpecialCaseList::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 96 · prototype

```
bool llvm::SpecialCaseList::parse(const MemoryBuffer * MB,std::string & Error)
```

Комментарий исходника

```
Parses just-constructed SpecialCaseList entries from a memory buffer.
```

<a id="sym-1934349"></a>

## llvm::SpecialCaseList::compile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SpecialCaseList.h, строка 98 · prototype

```
void llvm::SpecialCaseList::compile()
```

Комментарий исходника

```
compile() should be called once, after parsing all the memory buffers.
```

<a id="sym-1934350"></a>

## llvm::StreamingMemoryObject::StreamingMemoryObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 27 · prototype

```
llvm::StreamingMemoryObject::StreamingMemoryObject(std::unique_ptr<DataStreamer> Streamer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934351"></a>

## llvm::StreamingMemoryObject::getExtent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 28 · prototype

```
uint64_t llvm::StreamingMemoryObject::getExtent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934352"></a>

## llvm::StreamingMemoryObject::readBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 29 · prototype

```
uint64_t llvm::StreamingMemoryObject::readBytes(uint8_t * Buf,uint64_t Size,uint64_t Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934353"></a>

## llvm::StreamingMemoryObject::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 31 · function

```
const uint8_t * llvm::StreamingMemoryObject::getPointer(uint64_t address,uint64_t size) const
```

AST · строки 31–39

```
37 Вызывает report_fatal_error("getPointer in streaming memory objects not allowed")
38 Возвращает nullptr
```

<a id="sym-1934354"></a>

## llvm::StreamingMemoryObject::isValidAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 40 · prototype

```
bool llvm::StreamingMemoryObject::isValidAddress(uint64_t address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934355"></a>

## llvm::StreamingMemoryObject::dropLeadingBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 46 · prototype

```
bool llvm::StreamingMemoryObject::dropLeadingBytes(size_t s)
```

Комментарий исходника

```
Drop s bytes from the front of the stream, pushing the positions of the
remaining bytes down by s. This is used to skip past the bitcode header,
since we don't know a priori if it's present, and we can't put bytes
back into the stream once we've read them.
```

<a id="sym-1934356"></a>

## llvm::StreamingMemoryObject::setKnownObjectSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 51 · prototype

```
void llvm::StreamingMemoryObject::setKnownObjectSize(size_t size)
```

Комментарий исходника

```
If the data object size is known in advance, many of the operations can
be made more efficient, so this method should be called before reading
starts (although it can be called anytime).
```

<a id="sym-1934357"></a>

## llvm::StreamingMemoryObject::fetchToPos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 68 · function

```
bool llvm::StreamingMemoryObject::fetchToPos(size_t Pos) const
```

AST · строки 68–83

```
69 Цикл с условием — while (Pos >= BytesRead)
70   Если (EOFReached)
71     Возвращает false
72   Вызывает Bytes.resize(BytesRead + BytesSkipped + kChunkSize)
73   Объявляет — size_t bytes = Streamer->GetBytes(&Bytes[BytesRead + BytesSkipped], kChunkSize);
75   Обновляет BytesRead операцией += с bytes
76   Если (bytes == 0)
77     Если (ObjectSize == 0)
78       Записывает в ObjectSize значение BytesRead
79     Записывает в EOFReached значение true
82 Возвращает !ObjectSize || Pos < ObjectSize
```

<a id="sym-1934358"></a>

## llvm::StreamingMemoryObject::StreamingMemoryObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 85 · prototype

```
llvm::StreamingMemoryObject::StreamingMemoryObject(const StreamingMemoryObject &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934359"></a>

## llvm::StreamingMemoryObject::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 86 · prototype

```
void llvm::StreamingMemoryObject::operator =(const StreamingMemoryObject &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934360"></a>

## llvm::getNonStreamedMemoryObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StreamingMemoryObject.h, строка 89 · prototype

```
MemoryObject * llvm::getNonStreamedMemoryObject(const unsigned char * Start,const unsigned char * End)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934361"></a>

## llvm::StringPool::PooledString::PooledString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 50 · function

```
llvm::StringPool::PooledString::PooledString()
```

AST · строки 50–50

```
50 Инициализирует — : Pool(nullptr), Refcount(0)
50 Пустое тело функции.
```

<a id="sym-1934362"></a>

## llvm::StringPool::StringPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 60 · prototype

```
llvm::StringPool::StringPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934363"></a>

## llvm::StringPool::~StringPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 61 · prototype

```
llvm::StringPool::~StringPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934364"></a>

## llvm::StringPool::intern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 66 · prototype

```
PooledStringPtr llvm::StringPool::intern(StringRef Str)
```

Комментарий исходника

```
intern - Adds a string to the pool and returns a reference-counted
pointer to it. No additional memory is allocated if the string already
exists in the pool.
```

<a id="sym-1934365"></a>

## llvm::StringPool::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 70 · function

```
bool llvm::StringPool::empty() const
```

Возвращает результат InternTable.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает InternTable.empty()
```

<a id="sym-1934366"></a>

## llvm::PooledStringPtr::PooledStringPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 83 · function

```
llvm::PooledStringPtr::PooledStringPtr()
```

AST · строки 83–83

```
83 Инициализирует — : S(nullptr)
83 Пустое тело функции.
```

<a id="sym-1934367"></a>

## llvm::PooledStringPtr::PooledStringPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 85 · function

```
llvm::PooledStringPtr::PooledStringPtr(entry_t * E)
```

AST · строки 85–87

```
85 Инициализирует — : S(E)
86 Если (S)
86   Операция — ++S->getValue().Refcount
```

<a id="sym-1934368"></a>

## llvm::PooledStringPtr::PooledStringPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 89 · function

```
llvm::PooledStringPtr::PooledStringPtr(const PooledStringPtr & That)
```

AST · строки 89–91

```
89 Инициализирует — : S(That.S)
90 Если (S)
90   Операция — ++S->getValue().Refcount
```

<a id="sym-1934369"></a>

## llvm::PooledStringPtr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 93 · function

```
PooledStringPtr & llvm::PooledStringPtr::operator =(const PooledStringPtr & That)
```

Границы Ctags · строки 93–100

```
94 Если (S != That.S)
95   Вызывает clear()
96   Записывает в S значение That.S
97   Если (S)
97     Операция — ++S->getValue().Refcount
99 Возвращает *this
```

<a id="sym-1934370"></a>

## llvm::PooledStringPtr::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 102 · function

```
void llvm::PooledStringPtr::clear()
```

AST · строки 102–110

```
103 Если (!S)
104   Завершает вызов без значения
105 Если (--S->getValue().Refcount == 0)
106   Вызывает S->getValue().Pool->InternTable.remove(S)
107   Вызывает S->Destroy()
109 Записывает в S значение nullptr
```

<a id="sym-1934371"></a>

## llvm::PooledStringPtr::~PooledStringPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 112 · function

```
llvm::PooledStringPtr::~PooledStringPtr()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает clear()
```

<a id="sym-1934372"></a>

## llvm::PooledStringPtr::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 114 · function

```
const char * llvm::PooledStringPtr::begin() const
```

AST · строки 114–117

```
115 Вызывает assert(*this && "Attempt to dereference empty PooledStringPtr!")
116 Возвращает S->getKeyData()
```

<a id="sym-1934373"></a>

## llvm::PooledStringPtr::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 119 · function

```
const char * llvm::PooledStringPtr::end() const
```

AST · строки 119–122

```
120 Вызывает assert(*this && "Attempt to dereference empty PooledStringPtr!")
121 Возвращает S->getKeyData() + S->getKeyLength()
```

<a id="sym-1934374"></a>

## llvm::PooledStringPtr::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 124 · function

```
unsigned llvm::PooledStringPtr::size() const
```

AST · строки 124–127

```
125 Вызывает assert(*this && "Attempt to dereference empty PooledStringPtr!")
126 Возвращает S->getKeyLength()
```

<a id="sym-1934375"></a>

## llvm::PooledStringPtr::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 129 · function

```
const char * llvm::PooledStringPtr::operator *() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает begin()
```

<a id="sym-1934376"></a>

## llvm::PooledStringPtr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 130 · function

```
llvm::PooledStringPtr::operator bool() const
```

Результат определяет оператор != для левого операнда S и правого операнда nullptr.

Границы Ctags · строки 130–130

```
130 Возвращает S != nullptr
```

<a id="sym-1934377"></a>

## llvm::PooledStringPtr::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 132 · function

```
bool llvm::PooledStringPtr::operator ==(const PooledStringPtr & That) const
```

Результат определяет оператор == для левого операнда S и правого операнда That.S.

AST · строки 132–132

```
132 Возвращает S == That.S
```

<a id="sym-1934378"></a>

## llvm::PooledStringPtr::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringPool.h, строка 133 · function

```
bool llvm::PooledStringPtr::operator !=(const PooledStringPtr & That) const
```

Результат определяет оператор != для левого операнда S и правого операнда That.S.

AST · строки 133–133

```
133 Возвращает S != That.S
```

<a id="sym-1934379"></a>

## llvm::StringSaver::~StringSaver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 23 · function

```
llvm::StringSaver::~StringSaver()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1934380"></a>

## llvm::StringSaver::saveImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 24 · prototype

```
const char * llvm::StringSaver::saveImpl(StringRef S)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 29](symbols-1935.md#sym-1934383)

<a id="sym-1934381"></a>

## llvm::StringSaver::StringSaver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 27 · function

```
llvm::StringSaver::StringSaver(BumpPtrAllocator & Alloc)
```

AST · строки 27–27

```
27 Инициализирует — : Alloc(Alloc)
27 Пустое тело функции.
```

<a id="sym-1934382"></a>

## llvm::StringSaver::save

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 28 · function

```
const char * llvm::StringSaver::save(const char * S)
```

AST · строки 28–28

```
28 Возвращает save(StringRef(S))
```

<a id="sym-1934383"></a>

## llvm::StringSaver::save

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 29 · function

```
const char * llvm::StringSaver::save(StringRef S)
```

Возвращает результат saveImpl с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает saveImpl(S)
```

<a id="sym-1934384"></a>

## llvm::StringSaver::save

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 30 · function

```
const char * llvm::StringSaver::save(const Twine & S)
```

AST · строки 30–30

```
30 Возвращает save(StringRef(S.str()))
```

<a id="sym-1934385"></a>

## llvm::StringSaver::save

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 31 · function

```
const char * llvm::StringSaver::save(std::string & S)
```

AST · строки 31–31

```
31 Возвращает save(StringRef(S))
```

<a id="sym-1934386"></a>

## llvm::BumpPtrStringSaver::BumpPtrStringSaver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/StringSaver.h, строка 39 · function

```
llvm::BumpPtrStringSaver::BumpPtrStringSaver(BumpPtrAllocator & Alloc)
```

AST · строки 39–39

```
39 Инициализирует — : StringSaver(Alloc)
39 Пустое тело функции.
```

<a id="sym-1934387"></a>

## llvm::sys::SwapByteOrder_16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 28 · function

```
uint16_t llvm::sys::SwapByteOrder_16(uint16_t value)
```

AST · строки 28–38

```
29 Ветка препроцессора — #if defined(_MSC_VER) && !defined(_DEBUG)
32   Возвращает _byteswap_ushort(value)
33   Ветка препроцессора — #else
34     Объявляет — uint16_t Hi = value << 8;
35     Объявляет — uint16_t Lo = value >> 8;
36     Возвращает Hi | Lo
```

<a id="sym-1934388"></a>

## llvm::sys::SwapByteOrder_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 42 · function

```
uint32_t llvm::sys::SwapByteOrder_32(uint32_t value)
```

AST · строки 42–54

```
43 Ветка препроцессора — #if defined(__llvm__) || (LLVM_GNUC_PREREQ(4, 3, 0) && !defined(__ICC))
44   Возвращает __builtin_bswap32(value)
45   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(_DEBUG)
46     Возвращает _byteswap_ulong(value)
47     Ветка препроцессора — #else
48       Объявляет — uint32_t Byte0 = value & 0x000000FF;
49       Объявляет — uint32_t Byte1 = value & 0x0000FF00;
50       Объявляет — uint32_t Byte2 = value & 0x00FF0000;
51       Объявляет — uint32_t Byte3 = value & 0xFF000000;
52       Возвращает (Byte0 << 24) | (Byte1 << 8) | (Byte2 >> 8) | (Byte3 >> 24)
```

<a id="sym-1934389"></a>

## llvm::sys::SwapByteOrder_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 58 · function

```
uint64_t llvm::sys::SwapByteOrder_64(uint64_t value)
```

AST · строки 58–68

```
59 Ветка препроцессора — #if defined(__llvm__) || (LLVM_GNUC_PREREQ(4, 3, 0) && !defined(__ICC))
60   Возвращает __builtin_bswap64(value)
61   Ветка препроцессора — #elif defined(_MSC_VER) && !defined(_DEBUG)
62     Возвращает _byteswap_uint64(value)
63     Ветка препроцессора — #else
64       Объявляет — uint64_t Hi = SwapByteOrder_32(uint32_t(value));
65       Объявляет — uint32_t Lo = SwapByteOrder_32(uint32_t(value >> 32));
66       Возвращает (Hi << 32) | Lo
```

<a id="sym-1934390"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 70 · function

```
unsigned char llvm::sys::getSwappedBytes(unsigned char C)
```

AST · строки 70–70

```
70 Возвращает C
```

<a id="sym-1934391"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 71 · function

```
signed char llvm::sys::getSwappedBytes(signed char C)
```

AST · строки 71–71

```
71 Возвращает C
```

<a id="sym-1934392"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 72 · function

```
char llvm::sys::getSwappedBytes(char C)
```

AST · строки 72–72

```
72 Возвращает C
```

<a id="sym-1934393"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 74 · function

```
unsigned short llvm::sys::getSwappedBytes(unsigned short C)
```

Возвращает результат SwapByteOrder_16 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает SwapByteOrder_16(C)
```

<a id="sym-1934394"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 75 · function

```
signed short llvm::sys::getSwappedBytes(signed short C)
```

Возвращает результат SwapByteOrder_16 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает SwapByteOrder_16(C)
```

<a id="sym-1934395"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 77 · function

```
unsigned int llvm::sys::getSwappedBytes(unsigned int C)
```

Возвращает результат SwapByteOrder_32 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает SwapByteOrder_32(C)
```

<a id="sym-1934396"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 78 · function

```
signed int llvm::sys::getSwappedBytes(signed int C)
```

Возвращает результат SwapByteOrder_32 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает SwapByteOrder_32(C)
```

<a id="sym-1934397"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 81 · function

```
unsigned long llvm::sys::getSwappedBytes(unsigned long C)
```

Возвращает результат SwapByteOrder_32 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает SwapByteOrder_32(C)
```

<a id="sym-1934398"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 82 · function

```
signed long llvm::sys::getSwappedBytes(signed long C)
```

Возвращает результат SwapByteOrder_32 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает SwapByteOrder_32(C)
```

<a id="sym-1934399"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 84 · function

```
unsigned long llvm::sys::getSwappedBytes(unsigned long C)
```

Возвращает результат SwapByteOrder_64 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает SwapByteOrder_64(C)
```

<a id="sym-1934400"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 85 · function

```
signed long llvm::sys::getSwappedBytes(signed long C)
```

Возвращает результат SwapByteOrder_64 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает SwapByteOrder_64(C)
```

<a id="sym-1934401"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 90 · function

```
unsigned long long llvm::sys::getSwappedBytes(unsigned long long C)
```

Возвращает результат SwapByteOrder_64 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает SwapByteOrder_64(C)
```

<a id="sym-1934402"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 93 · function

```
signed long long llvm::sys::getSwappedBytes(signed long long C)
```

Возвращает результат SwapByteOrder_64 с аргументами C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–95

```
94 Возвращает SwapByteOrder_64(C)
```

<a id="sym-1934403"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 97 · function

```
float llvm::sys::getSwappedBytes(float C)
```

AST · строки 97–105

```
98 Объявляет — union { uint32_t i; float f; } in, out;
102 Записывает в in.f значение C
103 Записывает в out.i значение SwapByteOrder_32(in.i)
104 Возвращает out.f
```

<a id="sym-1934404"></a>

## llvm::sys::getSwappedBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 107 · function

```
double llvm::sys::getSwappedBytes(double C)
```

AST · строки 107–115

```
108 Объявляет — union { uint64_t i; double d; } in, out;
112 Записывает в in.d значение C
113 Записывает в out.i значение SwapByteOrder_64(in.i)
114 Возвращает out.d
```

<a id="sym-1934405"></a>

## llvm::sys::swapByteOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SwapByteOrder.h, строка 118 · function

```
void llvm::sys::swapByteOrder(T & Value)
```

AST · строки 118–120

```
119 Записывает в Value значение getSwappedBytes(Value)
```

<a id="sym-1934406"></a>

## llvm::CheckBitcodeOutputToConsole

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/SystemUtils.h, строка 25 · prototype

```
bool llvm::CheckBitcodeOutputToConsole(raw_ostream & stream_to_check,bool print_warning=true)
```

Комментарий исходника

```
Determine if the raw_ostream provided is connected to a terminal. If so,
generate a warning message to errs() advising against display of bitcode
and return true. Otherwise just return false.
@brief Check for output written to a console
```

<a id="sym-1934407"></a>

## llvm::ARMTargetParser::getFPUSynonym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 170 · prototype

```
StringRef llvm::ARMTargetParser::getFPUSynonym(StringRef FPU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934408"></a>

## llvm::ARMTargetParser::getArchSynonym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 171 · prototype

```
StringRef llvm::ARMTargetParser::getArchSynonym(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934409"></a>

## llvm::ARMTargetParser::getCanonicalArchName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 174 · prototype

```
StringRef llvm::ARMTargetParser::getCanonicalArchName(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934410"></a>

## llvm::ARMTargetParser::getFPUName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 177 · prototype

```
const char * llvm::ARMTargetParser::getFPUName(unsigned FPUKind)
```

Комментарий исходника

```
Information by ID
```

<a id="sym-1934411"></a>

## llvm::ARMTargetParser::getFPUVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 178 · prototype

```
unsigned llvm::ARMTargetParser::getFPUVersion(unsigned FPUKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934412"></a>

## llvm::ARMTargetParser::getFPUNeonSupportLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 179 · prototype

```
unsigned llvm::ARMTargetParser::getFPUNeonSupportLevel(unsigned FPUKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934413"></a>

## llvm::ARMTargetParser::getFPURestriction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 180 · prototype

```
unsigned llvm::ARMTargetParser::getFPURestriction(unsigned FPUKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934414"></a>

## llvm::ARMTargetParser::getFPUFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 182 · prototype

```
bool llvm::ARMTargetParser::getFPUFeatures(unsigned FPUKind,std::vector<const char * > & Features)
```

Комментарий исходника

```
FIXME: This should be moved to TargetTuple once it exists
```

<a id="sym-1934415"></a>

## llvm::ARMTargetParser::getArchName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 184 · prototype

```
const char * llvm::ARMTargetParser::getArchName(unsigned ArchKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934416"></a>

## llvm::ARMTargetParser::getArchAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 185 · prototype

```
unsigned llvm::ARMTargetParser::getArchAttr(unsigned ArchKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934417"></a>

## llvm::ARMTargetParser::getCPUAttr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 186 · prototype

```
const char * llvm::ARMTargetParser::getCPUAttr(unsigned ArchKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934418"></a>

## llvm::ARMTargetParser::getSubArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 187 · prototype

```
const char * llvm::ARMTargetParser::getSubArch(unsigned ArchKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934419"></a>

## llvm::ARMTargetParser::getArchExtName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 188 · prototype

```
const char * llvm::ARMTargetParser::getArchExtName(unsigned ArchExtKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934420"></a>

## llvm::ARMTargetParser::getDefaultCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 189 · prototype

```
const char * llvm::ARMTargetParser::getDefaultCPU(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934421"></a>

## llvm::ARMTargetParser::parseFPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 192 · prototype

```
unsigned llvm::ARMTargetParser::parseFPU(StringRef FPU)
```

Комментарий исходника

```
Parser
```

<a id="sym-1934422"></a>

## llvm::ARMTargetParser::parseArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 193 · prototype

```
unsigned llvm::ARMTargetParser::parseArch(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934423"></a>

## llvm::ARMTargetParser::parseArchExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 194 · prototype

```
unsigned llvm::ARMTargetParser::parseArchExt(StringRef ArchExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934424"></a>

## llvm::ARMTargetParser::parseCPUArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 195 · prototype

```
unsigned llvm::ARMTargetParser::parseCPUArch(StringRef CPU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934425"></a>

## llvm::ARMTargetParser::parseArchISA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 196 · prototype

```
unsigned llvm::ARMTargetParser::parseArchISA(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934426"></a>

## llvm::ARMTargetParser::parseArchEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 197 · prototype

```
unsigned llvm::ARMTargetParser::parseArchEndian(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934427"></a>

## llvm::ARMTargetParser::parseArchProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 198 · prototype

```
unsigned llvm::ARMTargetParser::parseArchProfile(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934428"></a>

## llvm::ARMTargetParser::parseArchVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetParser.h, строка 199 · prototype

```
unsigned llvm::ARMTargetParser::parseArchVersion(StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934429"></a>

## llvm::createNullStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 56 · prototype

```
MCStreamer * llvm::createNullStreamer(MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934430"></a>

## llvm::createAsmStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 57 · prototype

```
MCStreamer * llvm::createAsmStreamer(MCContext & Ctx,std::unique_ptr<formatted_raw_ostream> OS,bool isVerboseAsm,bool useDwarfDirectory,MCInstPrinter * InstPrint,MCCodeEmitter * CE,MCAsmBackend * TAB,bool ShowInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934431"></a>

## llvm::createELFStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 64 · prototype

```
MCStreamer * llvm::createELFStreamer(MCContext & Ctx,MCAsmBackend & TAB,raw_pwrite_stream & OS,MCCodeEmitter * CE,bool RelaxAll)
```

Комментарий исходника

```
Takes ownership of \p TAB and \p CE.
```

<a id="sym-1934432"></a>

## llvm::createMachOStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 67 · prototype

```
MCStreamer * llvm::createMachOStreamer(MCContext & Ctx,MCAsmBackend & TAB,raw_pwrite_stream & OS,MCCodeEmitter * CE,bool RelaxAll,bool DWARFMustBeAtTheEnd,bool LabelSections=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934433"></a>

## llvm::createMCRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 72 · prototype

```
MCRelocationInfo * llvm::createMCRelocationInfo(const Triple & TT,MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934434"></a>

## llvm::createMCSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 74 · prototype

```
MCSymbolizer * llvm::createMCSymbolizer(const Triple & TT,LLVMOpInfoCallback GetOpInfo,LLVMSymbolLookupCallback SymbolLookUp,void * DisInfo,MCContext * Ctx,std::unique_ptr<MCRelocationInfo> && RelInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934435"></a>

## llvm::Target::Target

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 253 · function

```
llvm::Target::Target()
```

AST · строки 253–257

```
254 Инициализирует — : COFFStreamerCtorFn(nullptr), MachOStreamerCtorFn(nullptr), ELFStreamerCtorFn(nullptr), NullTargetStreamerCtorFn(nullptr), AsmTargetStreamerCtorFn(nullptr), ObjectTargetStreamerCtorFn(nullptr), MCRelocationInfoCtorFn(nullptr), MCSymbolizerCtorFn(nullptr)
257 Пустое тело функции.
```

<a id="sym-1934436"></a>

## llvm::Target::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 263 · function

```
const Target * llvm::Target::getNext() const
```

AST · строки 263–263

```
263 Возвращает Next
```

<a id="sym-1934437"></a>

## llvm::Target::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 266 · function

```
const char * llvm::Target::getName() const
```

AST · строки 266–266

```
266 Возвращает Name
```

<a id="sym-1934438"></a>

## llvm::Target::getShortDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 269 · function

```
const char * llvm::Target::getShortDescription() const
```

AST · строки 269–269

```
269 Возвращает ShortDesc
```

<a id="sym-1934439"></a>

## llvm::Target::hasJIT

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 276 · function

```
bool llvm::Target::hasJIT() const
```

AST · строки 276–276

```
276 Возвращает HasJIT
```

<a id="sym-1934440"></a>

## llvm::Target::hasTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 279 · function

```
bool llvm::Target::hasTargetMachine() const
```

Результат определяет оператор != для левого операнда TargetMachineCtorFn и правого операнда nullptr.

AST · строки 279–279

```
279 Возвращает TargetMachineCtorFn != nullptr
```

<a id="sym-1934441"></a>

## llvm::Target::hasMCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 282 · function

```
bool llvm::Target::hasMCAsmBackend() const
```

Результат определяет оператор != для левого операнда MCAsmBackendCtorFn и правого операнда nullptr.

AST · строки 282–282

```
282 Возвращает MCAsmBackendCtorFn != nullptr
```

<a id="sym-1934442"></a>

## llvm::Target::createMCAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 295 · function

```
MCAsmInfo * llvm::Target::createMCAsmInfo(const MCRegisterInfo & MRI,StringRef TheTriple) const
```

AST · строки 295–300

```
297 Если (!MCAsmInfoCtorFn)
298   Возвращает nullptr
299 Возвращает MCAsmInfoCtorFn(MRI, Triple(TheTriple))
```

<a id="sym-1934443"></a>

## llvm::Target::createMCCodeGenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 304 · function

```
MCCodeGenInfo * llvm::Target::createMCCodeGenInfo(StringRef TT,Reloc::Model RM,CodeModel::Model CM,CodeGenOpt::Level OL) const
```

AST · строки 304–310

```
307 Если (!MCCodeGenInfoCtorFn)
308   Возвращает nullptr
309 Возвращает MCCodeGenInfoCtorFn(Triple(TT), RM, CM, OL)
```

<a id="sym-1934444"></a>

## llvm::Target::createMCInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 314 · function

```
MCInstrInfo * llvm::Target::createMCInstrInfo() const
```

AST · строки 314–318

```
315 Если (!MCInstrInfoCtorFn)
316   Возвращает nullptr
317 Возвращает MCInstrInfoCtorFn()
```

<a id="sym-1934445"></a>

## llvm::Target::createMCInstrAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 322 · function

```
MCInstrAnalysis * llvm::Target::createMCInstrAnalysis(const MCInstrInfo * Info) const
```

AST · строки 322–326

```
323 Если (!MCInstrAnalysisCtorFn)
324   Возвращает nullptr
325 Возвращает MCInstrAnalysisCtorFn(Info)
```

<a id="sym-1934446"></a>

## llvm::Target::createMCRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 330 · function

```
MCRegisterInfo * llvm::Target::createMCRegInfo(StringRef TT) const
```

AST · строки 330–334

```
331 Если (!MCRegInfoCtorFn)
332   Возвращает nullptr
333 Возвращает MCRegInfoCtorFn(Triple(TT))
```

<a id="sym-1934447"></a>

## llvm::Target::createMCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 345 · function

```
MCSubtargetInfo * llvm::Target::createMCSubtargetInfo(StringRef TheTriple,StringRef CPU,StringRef Features) const
```

AST · строки 345–350

```
347 Если (!MCSubtargetInfoCtorFn)
348   Возвращает nullptr
349 Возвращает MCSubtargetInfoCtorFn(Triple(TheTriple), CPU, Features)
```

<a id="sym-1934448"></a>

## llvm::Target::createTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 360 · function

```
TargetMachine * llvm::Target::createTargetMachine(StringRef TT,StringRef CPU,StringRef Features,const TargetOptions & Options,Reloc::Model RM=Reloc::Default,CodeModel::Model CM=CodeModel::Default,CodeGenOpt::Level OL=CodeGenOpt::Default) const
```

AST · строки 360–369

```
365 Если (!TargetMachineCtorFn)
366   Возвращает nullptr
367 Возвращает TargetMachineCtorFn(*this, Triple(TT), CPU, Features, Options, RM, CM, OL)
```

<a id="sym-1934449"></a>

## llvm::Target::createMCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 374 · function

```
MCAsmBackend * llvm::Target::createMCAsmBackend(const MCRegisterInfo & MRI,StringRef TheTriple,StringRef CPU) const
```

AST · строки 374–379

```
376 Если (!MCAsmBackendCtorFn)
377   Возвращает nullptr
378 Возвращает MCAsmBackendCtorFn(*this, MRI, Triple(TheTriple), CPU)
```

<a id="sym-1934450"></a>

## llvm::Target::createMCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 385 · function

```
MCTargetAsmParser * llvm::Target::createMCAsmParser(MCSubtargetInfo & STI,MCAsmParser & Parser,const MCInstrInfo & MII,const MCTargetOptions & Options) const
```

AST · строки 385–392

```
389 Если (!MCAsmParserCtorFn)
390   Возвращает nullptr
391 Возвращает MCAsmParserCtorFn(STI, Parser, MII, Options)
```

<a id="sym-1934451"></a>

## llvm::Target::createAsmPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 396 · function

```
AsmPrinter * llvm::Target::createAsmPrinter(TargetMachine & TM,std::unique_ptr<MCStreamer> && Streamer) const
```

AST · строки 396–401

```
398 Если (!AsmPrinterCtorFn)
399   Возвращает nullptr
400 Возвращает AsmPrinterCtorFn(TM, std::move(Streamer))
```

<a id="sym-1934452"></a>

## llvm::Target::createMCDisassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 403 · function

```
MCDisassembler * llvm::Target::createMCDisassembler(const MCSubtargetInfo & STI,MCContext & Ctx) const
```

AST · строки 403–408

```
405 Если (!MCDisassemblerCtorFn)
406   Возвращает nullptr
407 Возвращает MCDisassemblerCtorFn(*this, STI, Ctx)
```

<a id="sym-1934453"></a>

## llvm::Target::createMCInstPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 410 · function

```
MCInstPrinter * llvm::Target::createMCInstPrinter(const Triple & T,unsigned SyntaxVariant,const MCAsmInfo & MAI,const MCInstrInfo & MII,const MCRegisterInfo & MRI) const
```

AST · строки 410–417

```
414 Если (!MCInstPrinterCtorFn)
415   Возвращает nullptr
416 Возвращает MCInstPrinterCtorFn(T, SyntaxVariant, MAI, MII, MRI)
```

<a id="sym-1934454"></a>

## llvm::Target::createMCCodeEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 420 · function

```
MCCodeEmitter * llvm::Target::createMCCodeEmitter(const MCInstrInfo & II,const MCRegisterInfo & MRI,MCContext & Ctx) const
```

AST · строки 420–426

```
423 Если (!MCCodeEmitterCtorFn)
424   Возвращает nullptr
425 Возвращает MCCodeEmitterCtorFn(II, MRI, Ctx)
```

<a id="sym-1934455"></a>

## llvm::Target::createMCObjectStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 436 · function

```
MCStreamer * llvm::Target::createMCObjectStreamer(const Triple & T,MCContext & Ctx,MCAsmBackend & TAB,raw_pwrite_stream & OS,MCCodeEmitter * Emitter,const MCSubtargetInfo & STI,bool RelaxAll,bool DWARFMustBeAtTheEnd) const
```

AST · строки 436–467

```
441 Объявляет — MCStreamer *S;
442 Выбор ветви — switch (T.getObjectFormat())
443   Ветка default
444     Вызывает llvm_unreachable("Unknown object format")
445   Ветка Triple::COFF
446     Вызывает assert(T.isOSWindows() && "only Windows COFF is supported")
447     Записывает в S значение COFFStreamerCtorFn(Ctx, TAB, OS, Emitter, RelaxAll)
448     Выходит из ближайшего цикла или switch — break;
449   Ветка Triple::MachO
450     Если (MachOStreamerCtorFn)
451       Записывает в S значение MachOStreamerCtorFn(Ctx, TAB, OS, Emitter, RelaxAll, DWARFMustBeAtTheEnd)
453     Иначе
454       Записывает в S значение createMachOStreamer(Ctx, TAB, OS, Emitter, RelaxAll, DWARFMustBeAtTheEnd)
456     Выходит из ближайшего цикла или switch — break;
457   Ветка Triple::ELF
458     Если (ELFStreamerCtorFn)
459       Записывает в S значение ELFStreamerCtorFn(T, Ctx, TAB, OS, Emitter, RelaxAll)
460     Иначе
461       Записывает в S значение createELFStreamer(Ctx, TAB, OS, Emitter, RelaxAll)
462     Выходит из ближайшего цикла или switch — break;
464 Если (ObjectTargetStreamerCtorFn)
465   Вызывает ObjectTargetStreamerCtorFn(*S, STI)
466 Возвращает S
```

<a id="sym-1934456"></a>

## llvm::Target::createAsmStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 469 · function

```
MCStreamer * llvm::Target::createAsmStreamer(MCContext & Ctx,std::unique_ptr<formatted_raw_ostream> OS,bool IsVerboseAsm,bool UseDwarfDirectory,MCInstPrinter * InstPrint,MCCodeEmitter * CE,MCAsmBackend * TAB,bool ShowInst) const
```

AST · строки 469–480

```
474 Объявляет — formatted_raw_ostream &OSRef = *OS;
475 Объявляет — MCStreamer *S = llvm::createAsmStreamer(Ctx, std::move(OS), IsVerboseAsm, UseDwarfDirectory, InstPrint, CE, TAB, ShowInst);
478 Вызывает createAsmTargetStreamer(*S, OSRef, InstPrint, IsVerboseAsm)
479 Возвращает S
```

<a id="sym-1934457"></a>

## llvm::Target::createAsmTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 482 · function

```
MCTargetStreamer * llvm::Target::createAsmTargetStreamer(MCStreamer & S,formatted_raw_ostream & OS,MCInstPrinter * InstPrint,bool IsVerboseAsm) const
```

AST · строки 482–489

```
486 Если (AsmTargetStreamerCtorFn)
487   Возвращает AsmTargetStreamerCtorFn(S, OS, InstPrint, IsVerboseAsm)
488 Возвращает nullptr
```

<a id="sym-1934458"></a>

## llvm::Target::createNullStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 491 · function

```
MCStreamer * llvm::Target::createNullStreamer(MCContext & Ctx) const
```

AST · строки 491–495

```
492 Объявляет — MCStreamer *S = llvm::createNullStreamer(Ctx);
493 Вызывает createNullTargetStreamer(*S)
494 Возвращает S
```

<a id="sym-1934459"></a>

## llvm::Target::createNullTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 497 · function

```
MCTargetStreamer * llvm::Target::createNullTargetStreamer(MCStreamer & S) const
```

AST · строки 497–501

```
498 Если (NullTargetStreamerCtorFn)
499   Возвращает NullTargetStreamerCtorFn(S)
500 Возвращает nullptr
```

<a id="sym-1934460"></a>

## llvm::Target::createMCRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 507 · function

```
MCRelocationInfo * llvm::Target::createMCRelocationInfo(StringRef TT,MCContext & Ctx) const
```

AST · строки 507–512

```
508 Объявляет — MCRelocationInfoCtorTy Fn = MCRelocationInfoCtorFn ? MCRelocationInfoCtorFn : llvm::createMCRelocationInfo;
511 Возвращает Fn(Triple(TT), Ctx)
```

<a id="sym-1934461"></a>

## llvm::Target::createMCSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 527 · function

```
MCSymbolizer * llvm::Target::createMCSymbolizer(StringRef TT,LLVMOpInfoCallback GetOpInfo,LLVMSymbolLookupCallback SymbolLookUp,void * DisInfo,MCContext * Ctx,std::unique_ptr<MCRelocationInfo> && RelInfo) const
```

AST · строки 527–535

```
531 Объявляет — MCSymbolizerCtorTy Fn = MCSymbolizerCtorFn ? MCSymbolizerCtorFn : llvm::createMCSymbolizer;
533 Возвращает Fn(Triple(TT), GetOpInfo, SymbolLookUp, DisInfo, Ctx, std::move(RelInfo))
```

<a id="sym-1934462"></a>

## llvm::TargetRegistry::TargetRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 546 · prototype

```
llvm::TargetRegistry::TargetRegistry()
```

Явное объявление · строки 546–546

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934463"></a>

## llvm::TargetRegistry::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 550 · function

```
llvm::TargetRegistry::iterator::iterator(Target * T)
```

AST · строки 550–550

```
550 Инициализирует — : Current(T)
550 Пустое тело функции.
```

<a id="sym-1934464"></a>

## llvm::TargetRegistry::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 560 · function

```
llvm::TargetRegistry::iterator::iterator()
```

AST · строки 560–560

```
560 Инициализирует — : Current(nullptr)
560 Пустое тело функции.
```

<a id="sym-1934465"></a>

## llvm::TargetRegistry::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 562 · function

```
bool llvm::TargetRegistry::iterator::operator ==(const iterator & x) const
```

Результат определяет оператор == для левого операнда Current и правого операнда x.Current.

AST · строки 562–562

```
562 Возвращает Current == x.Current
```

<a id="sym-1934466"></a>

## llvm::TargetRegistry::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 563 · function

```
bool llvm::TargetRegistry::iterator::operator !=(const iterator & x) const
```

AST · строки 563–563

```
563 Возвращает !operator==(x)
```

<a id="sym-1934467"></a>

## llvm::TargetRegistry::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 566 · function

```
iterator & llvm::TargetRegistry::iterator::operator ++()
```

Границы Ctags · строки 566–570

```
567 Вызывает assert(Current && "Cannot increment end iterator!")
568 Записывает в Current значение Current->getNext()
569 Возвращает *this
```

<a id="sym-1934468"></a>

## llvm::TargetRegistry::iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 571 · function

```
iterator llvm::TargetRegistry::iterator::operator ++(int)
```

AST · строки 571–575

```
572 Объявляет — iterator tmp = *this;
573 Операция — ++*this
574 Возвращает tmp
```

<a id="sym-1934469"></a>

## llvm::TargetRegistry::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 577 · function

```
const Target & llvm::TargetRegistry::iterator::operator *() const
```

Границы Ctags · строки 577–580

```
578 Вызывает assert(Current && "Cannot dereference end iterator!")
579 Возвращает *Current
```

<a id="sym-1934470"></a>

## llvm::TargetRegistry::iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 582 · function

```
const Target * llvm::TargetRegistry::iterator::operator ->() const
```

AST с фрагментами · строки 582–582

```
582 Возвращает &operator*()
```

<a id="sym-1934471"></a>

## llvm::TargetRegistry::printRegisteredTargetsForVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 587 · prototype

```
void llvm::TargetRegistry::printRegisteredTargetsForVersion()
```

Комментарий исходника

```
printRegisteredTargetsForVersion - Print the registered targets
appropriately for inclusion in a tool's version output.
```

<a id="sym-1934472"></a>

## llvm::TargetRegistry::targets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 592 · prototype

```
iterator_range<iterator> llvm::TargetRegistry::targets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934473"></a>

## llvm::TargetRegistry::lookupTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 599 · prototype

```
const Target * llvm::TargetRegistry::lookupTarget(const std::string & Triple,std::string & Error)
```

Комментарий исходника

```
lookupTarget - Lookup a target based on a target triple.

\param Triple - The triple to use for finding a target.
\param Error - On failure, an error string describing why no target was
found.
```

<a id="sym-1934474"></a>

## llvm::TargetRegistry::lookupTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 613 · prototype

```
const Target * llvm::TargetRegistry::lookupTarget(const std::string & ArchName,Triple & TheTriple,std::string & Error)
```

Комментарий исходника

```
lookupTarget - Lookup a target based on an architecture name
and a target triple.  If the architecture name is non-empty,
then the lookup is done by architecture.  Otherwise, the target
triple is used.

\param ArchName - The architecture to use for finding a target.
\param TheTriple - The triple to use for finding a target.  The
triple is updated with canonical architecture name if a lookup
by architecture is done.
\param Error - On failure, an error string describing why no target was
found.
```

<a id="sym-1934475"></a>

## llvm::TargetRegistry::RegisterTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 634 · prototype

```
void llvm::TargetRegistry::RegisterTarget(Target & T,const char * Name,const char * ShortDesc,Target::ArchMatchFnTy ArchMatchFn,bool HasJIT=false)
```

Комментарий исходника

```
RegisterTarget - Register the given target. Attempts to register a
target which has already been registered will be ignored.

Clients are responsible for ensuring that registration doesn't occur
while another thread is attempting to access the registry. Typically
this is done by initializing all targets at program startup.

@param T - The target being registered.
@param Name - The target name. This should be a static string.
@param ShortDesc - A short target description. This should be a static
string.
@param ArchMatchFn - The arch match checking function for this target.
@param HasJIT - Whether the target supports JIT code
generation.
```

<a id="sym-1934476"></a>

## llvm::TargetRegistry::RegisterMCAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 647 · function

```
void llvm::TargetRegistry::RegisterMCAsmInfo(Target & T,Target::MCAsmInfoCtorFnTy Fn)
```

Выполняет присваивание T.MCAsmInfoCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 647–649

```
648 Записывает в T.MCAsmInfoCtorFn значение Fn
```

<a id="sym-1934477"></a>

## llvm::TargetRegistry::RegisterMCCodeGenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 660 · function

```
void llvm::TargetRegistry::RegisterMCCodeGenInfo(Target & T,Target::MCCodeGenInfoCtorFnTy Fn)
```

Выполняет присваивание T.MCCodeGenInfoCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–663

```
662 Записывает в T.MCCodeGenInfoCtorFn значение Fn
```

<a id="sym-1934478"></a>

## llvm::TargetRegistry::RegisterMCInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 674 · function

```
void llvm::TargetRegistry::RegisterMCInstrInfo(Target & T,Target::MCInstrInfoCtorFnTy Fn)
```

Выполняет присваивание T.MCInstrInfoCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 674–676

```
675 Записывает в T.MCInstrInfoCtorFn значение Fn
```

<a id="sym-1934479"></a>

## llvm::TargetRegistry::RegisterMCInstrAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 680 · function

```
void llvm::TargetRegistry::RegisterMCInstrAnalysis(Target & T,Target::MCInstrAnalysisCtorFnTy Fn)
```

Выполняет присваивание T.MCInstrAnalysisCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 680–683

```
682 Записывает в T.MCInstrAnalysisCtorFn значение Fn
```

<a id="sym-1934480"></a>

## llvm::TargetRegistry::RegisterMCRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 694 · function

```
void llvm::TargetRegistry::RegisterMCRegInfo(Target & T,Target::MCRegInfoCtorFnTy Fn)
```

Выполняет присваивание T.MCRegInfoCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 694–696

```
695 Записывает в T.MCRegInfoCtorFn значение Fn
```

<a id="sym-1934481"></a>

## llvm::TargetRegistry::RegisterMCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 707 · function

```
void llvm::TargetRegistry::RegisterMCSubtargetInfo(Target & T,Target::MCSubtargetInfoCtorFnTy Fn)
```

Выполняет присваивание T.MCSubtargetInfoCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 707–710

```
709 Записывает в T.MCSubtargetInfoCtorFn значение Fn
```

<a id="sym-1934482"></a>

## llvm::TargetRegistry::RegisterTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 721 · function

```
void llvm::TargetRegistry::RegisterTargetMachine(Target & T,Target::TargetMachineCtorTy Fn)
```

Выполняет присваивание T.TargetMachineCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 721–723

```
722 Записывает в T.TargetMachineCtorFn значение Fn
```

<a id="sym-1934483"></a>

## llvm::TargetRegistry::RegisterMCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 734 · function

```
void llvm::TargetRegistry::RegisterMCAsmBackend(Target & T,Target::MCAsmBackendCtorTy Fn)
```

Выполняет присваивание T.MCAsmBackendCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 734–736

```
735 Записывает в T.MCAsmBackendCtorFn значение Fn
```

<a id="sym-1934484"></a>

## llvm::TargetRegistry::RegisterMCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 747 · function

```
void llvm::TargetRegistry::RegisterMCAsmParser(Target & T,Target::MCAsmParserCtorTy Fn)
```

Выполняет присваивание T.MCAsmParserCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 747–749

```
748 Записывает в T.MCAsmParserCtorFn значение Fn
```

<a id="sym-1934485"></a>

## llvm::TargetRegistry::RegisterAsmPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 760 · function

```
void llvm::TargetRegistry::RegisterAsmPrinter(Target & T,Target::AsmPrinterCtorTy Fn)
```

Выполняет присваивание T.AsmPrinterCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 760–762

```
761 Записывает в T.AsmPrinterCtorFn значение Fn
```

<a id="sym-1934486"></a>

## llvm::TargetRegistry::RegisterMCDisassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 773 · function

```
void llvm::TargetRegistry::RegisterMCDisassembler(Target & T,Target::MCDisassemblerCtorTy Fn)
```

Выполняет присваивание T.MCDisassemblerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 773–776

```
775 Записывает в T.MCDisassemblerCtorFn значение Fn
```

<a id="sym-1934487"></a>

## llvm::TargetRegistry::RegisterMCInstPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 787 · function

```
void llvm::TargetRegistry::RegisterMCInstPrinter(Target & T,Target::MCInstPrinterCtorTy Fn)
```

Выполняет присваивание T.MCInstPrinterCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 787–789

```
788 Записывает в T.MCInstPrinterCtorFn значение Fn
```

<a id="sym-1934488"></a>

## llvm::TargetRegistry::RegisterMCCodeEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 800 · function

```
void llvm::TargetRegistry::RegisterMCCodeEmitter(Target & T,Target::MCCodeEmitterCtorTy Fn)
```

Выполняет присваивание T.MCCodeEmitterCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 800–802

```
801 Записывает в T.MCCodeEmitterCtorFn значение Fn
```

<a id="sym-1934489"></a>

## llvm::TargetRegistry::RegisterCOFFStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 804 · function

```
void llvm::TargetRegistry::RegisterCOFFStreamer(Target & T,Target::COFFStreamerCtorTy Fn)
```

Выполняет присваивание T.COFFStreamerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 804–806

```
805 Записывает в T.COFFStreamerCtorFn значение Fn
```

<a id="sym-1934490"></a>

## llvm::TargetRegistry::RegisterMachOStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 808 · function

```
void llvm::TargetRegistry::RegisterMachOStreamer(Target & T,Target::MachOStreamerCtorTy Fn)
```

Выполняет присваивание T.MachOStreamerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 808–810

```
809 Записывает в T.MachOStreamerCtorFn значение Fn
```

<a id="sym-1934491"></a>

## llvm::TargetRegistry::RegisterELFStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 812 · function

```
void llvm::TargetRegistry::RegisterELFStreamer(Target & T,Target::ELFStreamerCtorTy Fn)
```

Выполняет присваивание T.ELFStreamerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 812–814

```
813 Записывает в T.ELFStreamerCtorFn значение Fn
```

<a id="sym-1934492"></a>

## llvm::TargetRegistry::RegisterNullTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 816 · function

```
void llvm::TargetRegistry::RegisterNullTargetStreamer(Target & T,Target::NullTargetStreamerCtorTy Fn)
```

Выполняет присваивание T.NullTargetStreamerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 816–819

```
818 Записывает в T.NullTargetStreamerCtorFn значение Fn
```

<a id="sym-1934493"></a>

## llvm::TargetRegistry::RegisterAsmTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 821 · function

```
void llvm::TargetRegistry::RegisterAsmTargetStreamer(Target & T,Target::AsmTargetStreamerCtorTy Fn)
```

Выполняет присваивание T.AsmTargetStreamerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 821–824

```
823 Записывает в T.AsmTargetStreamerCtorFn значение Fn
```

<a id="sym-1934494"></a>

## llvm::TargetRegistry::RegisterObjectTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 827 · function

```
void llvm::TargetRegistry::RegisterObjectTargetStreamer(Target & T,Target::ObjectTargetStreamerCtorTy Fn)
```

Выполняет присваивание T.ObjectTargetStreamerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 827–830

```
829 Записывает в T.ObjectTargetStreamerCtorFn значение Fn
```

<a id="sym-1934495"></a>

## llvm::TargetRegistry::RegisterMCRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 841 · function

```
void llvm::TargetRegistry::RegisterMCRelocationInfo(Target & T,Target::MCRelocationInfoCtorTy Fn)
```

Выполняет присваивание T.MCRelocationInfoCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 841–844

```
843 Записывает в T.MCRelocationInfoCtorFn значение Fn
```

<a id="sym-1934496"></a>

## llvm::TargetRegistry::RegisterMCSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 855 · function

```
void llvm::TargetRegistry::RegisterMCSymbolizer(Target & T,Target::MCSymbolizerCtorTy Fn)
```

Выполняет присваивание T.MCSymbolizerCtorFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 855–857

```
856 Записывает в T.MCSymbolizerCtorFn значение Fn
```

<a id="sym-1934497"></a>

## llvm::RegisterTarget::RegisterTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 876 · function

```
llvm::RegisterTarget::RegisterTarget(Target & T,const char * Name,const char * Desc)
```

Передаёт управление TargetRegistry::RegisterTarget с аргументами T, Name, Desc, &getArchMatch, HasJIT. Сам вызов записан как отдельная инструкция.

AST · строки 876–878

```
877 Вызывает TargetRegistry::RegisterTarget(T, Name, Desc, &getArchMatch, HasJIT)
```

<a id="sym-1934498"></a>

## llvm::RegisterTarget::getArchMatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 880 · function

```
bool llvm::RegisterTarget::getArchMatch(Triple::ArchType Arch)
```

Результат определяет оператор == для левого операнда Arch и правого операнда TargetArchType.

AST · строки 880–882

```
881 Возвращает Arch == TargetArchType
```

<a id="sym-1934499"></a>

## llvm::RegisterMCAsmInfo::RegisterMCAsmInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 894 · function

```
llvm::RegisterMCAsmInfo::RegisterMCAsmInfo(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCAsmInfo с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 894–896

```
895 Вызывает TargetRegistry::RegisterMCAsmInfo(T, &Allocator)
```

<a id="sym-1934500"></a>

## llvm::RegisterMCAsmInfo::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 899 · function

```
MCAsmInfo * llvm::RegisterMCAsmInfo::Allocator(const MCRegisterInfo &,const Triple & TT)
```

AST · строки 899–902

```
901 Возвращает new MCAsmInfoImpl(TT)
```

<a id="sym-1934501"></a>

## llvm::RegisterMCAsmInfoFn::RegisterMCAsmInfoFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 914 · function

```
llvm::RegisterMCAsmInfoFn::RegisterMCAsmInfoFn(Target & T,Target::MCAsmInfoCtorFnTy Fn)
```

Передаёт управление TargetRegistry::RegisterMCAsmInfo с аргументами T, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 914–916

```
915 Вызывает TargetRegistry::RegisterMCAsmInfo(T, Fn)
```

<a id="sym-1934502"></a>

## llvm::RegisterMCCodeGenInfo::RegisterMCCodeGenInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 929 · function

```
llvm::RegisterMCCodeGenInfo::RegisterMCCodeGenInfo(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCCodeGenInfo с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 929–931

```
930 Вызывает TargetRegistry::RegisterMCCodeGenInfo(T, &Allocator)
```

<a id="sym-1934503"></a>

## llvm::RegisterMCCodeGenInfo::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 934 · function

```
MCCodeGenInfo * llvm::RegisterMCCodeGenInfo::Allocator(const Triple &,Reloc::Model,CodeModel::Model,CodeGenOpt::Level)
```

AST · строки 934–938

```
937 Возвращает new MCCodeGenInfoImpl()
```

<a id="sym-1934504"></a>

## llvm::RegisterMCCodeGenInfoFn::RegisterMCCodeGenInfoFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 950 · function

```
llvm::RegisterMCCodeGenInfoFn::RegisterMCCodeGenInfoFn(Target & T,Target::MCCodeGenInfoCtorFnTy Fn)
```

Передаёт управление TargetRegistry::RegisterMCCodeGenInfo с аргументами T, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 950–952

```
951 Вызывает TargetRegistry::RegisterMCCodeGenInfo(T, Fn)
```

<a id="sym-1934505"></a>

## llvm::RegisterMCInstrInfo::RegisterMCInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 964 · function

```
llvm::RegisterMCInstrInfo::RegisterMCInstrInfo(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCInstrInfo с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 964–966

```
965 Вызывает TargetRegistry::RegisterMCInstrInfo(T, &Allocator)
```

<a id="sym-1934506"></a>

## llvm::RegisterMCInstrInfo::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 969 · function

```
MCInstrInfo * llvm::RegisterMCInstrInfo::Allocator()
```

AST · строки 969–969

```
969 Возвращает new MCInstrInfoImpl()
```

<a id="sym-1934507"></a>

## llvm::RegisterMCInstrInfoFn::RegisterMCInstrInfoFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 981 · function

```
llvm::RegisterMCInstrInfoFn::RegisterMCInstrInfoFn(Target & T,Target::MCInstrInfoCtorFnTy Fn)
```

Передаёт управление TargetRegistry::RegisterMCInstrInfo с аргументами T, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 981–983

```
982 Вызывает TargetRegistry::RegisterMCInstrInfo(T, Fn)
```

<a id="sym-1934508"></a>

## llvm::RegisterMCInstrAnalysis::RegisterMCInstrAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 995 · function

```
llvm::RegisterMCInstrAnalysis::RegisterMCInstrAnalysis(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCInstrAnalysis с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 995–997

```
996 Вызывает TargetRegistry::RegisterMCInstrAnalysis(T, &Allocator)
```

<a id="sym-1934509"></a>

## llvm::RegisterMCInstrAnalysis::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1000 · function

```
MCInstrAnalysis * llvm::RegisterMCInstrAnalysis::Allocator(const MCInstrInfo * Info)
```

AST · строки 1000–1002

```
1001 Возвращает new MCInstrAnalysisImpl(Info)
```

<a id="sym-1934510"></a>

## llvm::RegisterMCInstrAnalysisFn::RegisterMCInstrAnalysisFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1014 · function

```
llvm::RegisterMCInstrAnalysisFn::RegisterMCInstrAnalysisFn(Target & T,Target::MCInstrAnalysisCtorFnTy Fn)
```

Передаёт управление TargetRegistry::RegisterMCInstrAnalysis с аргументами T, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 1014–1016

```
1015 Вызывает TargetRegistry::RegisterMCInstrAnalysis(T, Fn)
```

<a id="sym-1934511"></a>

## llvm::RegisterMCRegInfo::RegisterMCRegInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1028 · function

```
llvm::RegisterMCRegInfo::RegisterMCRegInfo(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCRegInfo с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1028–1030

```
1029 Вызывает TargetRegistry::RegisterMCRegInfo(T, &Allocator)
```

<a id="sym-1934512"></a>

## llvm::RegisterMCRegInfo::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1033 · function

```
MCRegisterInfo * llvm::RegisterMCRegInfo::Allocator(const Triple &)
```

AST · строки 1033–1035

```
1034 Возвращает new MCRegisterInfoImpl()
```

<a id="sym-1934513"></a>

## llvm::RegisterMCRegInfoFn::RegisterMCRegInfoFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1047 · function

```
llvm::RegisterMCRegInfoFn::RegisterMCRegInfoFn(Target & T,Target::MCRegInfoCtorFnTy Fn)
```

Передаёт управление TargetRegistry::RegisterMCRegInfo с аргументами T, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 1047–1049

```
1048 Вызывает TargetRegistry::RegisterMCRegInfo(T, Fn)
```

<a id="sym-1934514"></a>

## llvm::RegisterMCSubtargetInfo::RegisterMCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1061 · function

```
llvm::RegisterMCSubtargetInfo::RegisterMCSubtargetInfo(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCSubtargetInfo с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1061–1063

```
1062 Вызывает TargetRegistry::RegisterMCSubtargetInfo(T, &Allocator)
```

<a id="sym-1934515"></a>

## llvm::RegisterMCSubtargetInfo::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1066 · function

```
MCSubtargetInfo * llvm::RegisterMCSubtargetInfo::Allocator(const Triple &,StringRef,StringRef)
```

AST · строки 1066–1069

```
1068 Возвращает new MCSubtargetInfoImpl()
```

<a id="sym-1934516"></a>

## llvm::RegisterMCSubtargetInfoFn::RegisterMCSubtargetInfoFn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1081 · function

```
llvm::RegisterMCSubtargetInfoFn::RegisterMCSubtargetInfoFn(Target & T,Target::MCSubtargetInfoCtorFnTy Fn)
```

Передаёт управление TargetRegistry::RegisterMCSubtargetInfo с аргументами T, Fn. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1083

```
1082 Вызывает TargetRegistry::RegisterMCSubtargetInfo(T, Fn)
```

<a id="sym-1934517"></a>

## llvm::RegisterTargetMachine::RegisterTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1095 · function

```
llvm::RegisterTargetMachine::RegisterTargetMachine(Target & T)
```

Передаёт управление TargetRegistry::RegisterTargetMachine с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1095–1097

```
1096 Вызывает TargetRegistry::RegisterTargetMachine(T, &Allocator)
```

<a id="sym-1934518"></a>

## llvm::RegisterTargetMachine::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1100 · function

```
TargetMachine * llvm::RegisterTargetMachine::Allocator(const Target & T,const Triple & TT,StringRef CPU,StringRef FS,const TargetOptions & Options,Reloc::Model RM,CodeModel::Model CM,CodeGenOpt::Level OL)
```

AST · строки 1100–1105

```
1104 Возвращает new TargetMachineImpl(T, TT, CPU, FS, Options, RM, CM, OL)
```

<a id="sym-1934519"></a>

## llvm::RegisterMCAsmBackend::RegisterMCAsmBackend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1116 · function

```
llvm::RegisterMCAsmBackend::RegisterMCAsmBackend(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCAsmBackend с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1116–1118

```
1117 Вызывает TargetRegistry::RegisterMCAsmBackend(T, &Allocator)
```

<a id="sym-1934520"></a>

## llvm::RegisterMCAsmBackend::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1121 · function

```
MCAsmBackend * llvm::RegisterMCAsmBackend::Allocator(const Target & T,const MCRegisterInfo & MRI,const Triple & TheTriple,StringRef CPU)
```

AST · строки 1121–1124

```
1123 Возвращает new MCAsmBackendImpl(T, MRI, TheTriple, CPU)
```

<a id="sym-1934521"></a>

## llvm::RegisterMCAsmParser::RegisterMCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1136 · function

```
llvm::RegisterMCAsmParser::RegisterMCAsmParser(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCAsmParser с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1136–1138

```
1137 Вызывает TargetRegistry::RegisterMCAsmParser(T, &Allocator)
```

<a id="sym-1934522"></a>

## llvm::RegisterMCAsmParser::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1141 · function

```
MCTargetAsmParser * llvm::RegisterMCAsmParser::Allocator(MCSubtargetInfo & STI,MCAsmParser & P,const MCInstrInfo & MII,const MCTargetOptions & Options)
```

AST · строки 1141–1145

```
1144 Возвращает new MCAsmParserImpl(STI, P, MII, Options)
```

<a id="sym-1934523"></a>

## llvm::RegisterAsmPrinter::RegisterAsmPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1157 · function

```
llvm::RegisterAsmPrinter::RegisterAsmPrinter(Target & T)
```

Передаёт управление TargetRegistry::RegisterAsmPrinter с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1157–1159

```
1158 Вызывает TargetRegistry::RegisterAsmPrinter(T, &Allocator)
```

<a id="sym-1934524"></a>

## llvm::RegisterAsmPrinter::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1162 · function

```
AsmPrinter * llvm::RegisterAsmPrinter::Allocator(TargetMachine & TM,std::unique_ptr<MCStreamer> && Streamer)
```

AST · строки 1162–1165

```
1164 Возвращает new AsmPrinterImpl(TM, std::move(Streamer))
```

<a id="sym-1934525"></a>

## llvm::RegisterMCCodeEmitter::RegisterMCCodeEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1177 · function

```
llvm::RegisterMCCodeEmitter::RegisterMCCodeEmitter(Target & T)
```

Передаёт управление TargetRegistry::RegisterMCCodeEmitter с аргументами T, &Allocator. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1179

```
1178 Вызывает TargetRegistry::RegisterMCCodeEmitter(T, &Allocator)
```

<a id="sym-1934526"></a>

## llvm::RegisterMCCodeEmitter::Allocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetRegistry.h, строка 1182 · function

```
MCCodeEmitter * llvm::RegisterMCCodeEmitter::Allocator(const MCInstrInfo &,const MCRegisterInfo &,MCContext &)
```

AST · строки 1182–1186

```
1185 Возвращает new MCCodeEmitterImpl()
```

<a id="sym-1934527"></a>

## llvm::InitializeAllTargetInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 53 · function

```
void llvm::InitializeAllTargetInfos()
```

AST · строки 53–56

```
54 Операция — #define LLVM_TARGET(TargetName) LLVMInitialize##TargetName##TargetInfo();
55 Операция — #include "llvm/Config/Targets.def"
```

<a id="sym-1934528"></a>

## llvm::InitializeAllTargets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 63 · function

```
void llvm::InitializeAllTargets()
```

AST · строки 63–69

```
65 Вызывает InitializeAllTargetInfos()
67 Операция — #define LLVM_TARGET(TargetName) LLVMInitialize##TargetName##Target();
68 Операция — #include "llvm/Config/Targets.def"
```

<a id="sym-1934529"></a>

## llvm::InitializeAllTargetMCs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 76 · function

```
void llvm::InitializeAllTargetMCs()
```

AST · строки 76–79

```
77 Операция — #define LLVM_TARGET(TargetName) LLVMInitialize##TargetName##TargetMC();
78 Операция — #include "llvm/Config/Targets.def"
```

<a id="sym-1934530"></a>

## llvm::InitializeAllAsmPrinters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 86 · function

```
void llvm::InitializeAllAsmPrinters()
```

AST · строки 86–89

```
87 Операция — #define LLVM_ASM_PRINTER(TargetName) LLVMInitialize##TargetName##AsmPrinter();
88 Операция — #include "llvm/Config/AsmPrinters.def"
```

<a id="sym-1934531"></a>

## llvm::InitializeAllAsmParsers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 96 · function

```
void llvm::InitializeAllAsmParsers()
```

AST · строки 96–99

```
97 Операция — #define LLVM_ASM_PARSER(TargetName) LLVMInitialize##TargetName##AsmParser();
98 Операция — #include "llvm/Config/AsmParsers.def"
```

<a id="sym-1934532"></a>

## llvm::InitializeAllDisassemblers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 106 · function

```
void llvm::InitializeAllDisassemblers()
```

AST · строки 106–109

```
107 Операция — #define LLVM_DISASSEMBLER(TargetName) LLVMInitialize##TargetName##Disassembler();
108 Операция — #include "llvm/Config/Disassemblers.def"
```

<a id="sym-1934533"></a>

## llvm::InitializeNativeTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 116 · function

```
bool llvm::InitializeNativeTarget()
```

AST · строки 116–126

```
118 Ветка препроцессора — #ifdef LLVM_NATIVE_TARGET
119   Вызывает LLVM_NATIVE_TARGETINFO()
120   Вызывает LLVM_NATIVE_TARGET()
121   Вызывает LLVM_NATIVE_TARGETMC()
122   Возвращает false
123   Ветка препроцессора — #else
124     Возвращает true
```

<a id="sym-1934534"></a>

## llvm::InitializeNativeTargetAsmPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 130 · function

```
bool llvm::InitializeNativeTargetAsmPrinter()
```

AST · строки 130–138

```
132 Ветка препроцессора — #ifdef LLVM_NATIVE_ASMPRINTER
133   Вызывает LLVM_NATIVE_ASMPRINTER()
134   Возвращает false
135   Ветка препроцессора — #else
136     Возвращает true
```

<a id="sym-1934535"></a>

## llvm::InitializeNativeTargetAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 142 · function

```
bool llvm::InitializeNativeTargetAsmParser()
```

AST · строки 142–150

```
144 Ветка препроцессора — #ifdef LLVM_NATIVE_ASMPARSER
145   Вызывает LLVM_NATIVE_ASMPARSER()
146   Возвращает false
147   Ветка препроцессора — #else
148     Возвращает true
```

<a id="sym-1934536"></a>

## llvm::InitializeNativeTargetDisassembler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TargetSelect.h, строка 154 · function

```
bool llvm::InitializeNativeTargetDisassembler()
```

AST · строки 154–162

```
156 Ветка препроцессора — #ifdef LLVM_NATIVE_DISASSEMBLER
157   Вызывает LLVM_NATIVE_DISASSEMBLER()
158   Возвращает false
159   Ветка препроцессора — #else
160     Возвращает true
```

<a id="sym-1934537"></a>

## llvm::sys::ThreadLocalImpl::ThreadLocalImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 36 · prototype

```
llvm::sys::ThreadLocalImpl::ThreadLocalImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934538"></a>

## llvm::sys::ThreadLocalImpl::~ThreadLocalImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 37 · prototype

```
llvm::sys::ThreadLocalImpl::~ThreadLocalImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934539"></a>

## llvm::sys::ThreadLocalImpl::setInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 38 · prototype

```
void llvm::sys::ThreadLocalImpl::setInstance(const void * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934540"></a>

## llvm::sys::ThreadLocalImpl::getInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 39 · prototype

```
void * llvm::sys::ThreadLocalImpl::getInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934541"></a>

## llvm::sys::ThreadLocalImpl::removeInstance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 40 · prototype

```
void llvm::sys::ThreadLocalImpl::removeInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934542"></a>

## llvm::sys::ThreadLocal::ThreadLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 48 · function

```
llvm::sys::ThreadLocal::ThreadLocal()
```

AST · строки 48–48

```
48 Инициализирует — : ThreadLocalImpl()
48 Пустое тело функции.
```

<a id="sym-1934543"></a>

## llvm::sys::ThreadLocal::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 52 · function

```
T * llvm::sys::ThreadLocal::get()
```

AST · строки 52–52

```
52 Возвращает static_cast<T*>(getInstance())
```

<a id="sym-1934544"></a>

## llvm::sys::ThreadLocal::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 55 · function

```
void llvm::sys::ThreadLocal::set(T * d)
```

Передаёт управление setInstance с аргументами d. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает setInstance(d)
```

<a id="sym-1934545"></a>

## llvm::sys::ThreadLocal::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ThreadLocal.h, строка 58 · function

```
void llvm::sys::ThreadLocal::erase()
```

Передаёт управление removeInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает removeInstance()
```

<a id="sym-1934546"></a>

## llvm::llvm_is_multithreaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Threading.h, строка 21 · prototype

```
bool llvm::llvm_is_multithreaded()
```

Комментарий исходника

```
Returns true if LLVM is compiled with support for multi-threading, and
false otherwise.
```

<a id="sym-1934547"></a>

## llvm::llvm_execute_on_thread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Threading.h, строка 35 · prototype

```
void llvm::llvm_execute_on_thread(void (* UserFn)(void *),void * UserData,unsigned RequestedStackSize=0)
```

Комментарий исходника

```
llvm_execute_on_thread - Execute the given \p UserFn on a separate
thread, passing it the provided \p UserData and waits for thread
completion.

This function does not guarantee that the code will actually be executed
on a separate thread or honoring the requested stack size, but tries to do
so where system support is available.

\param UserFn - The callback to execute.
\param UserData - An argument to pass to the callback function.
\param RequestedStackSize - If non-zero, a requested size (in bytes) for
the thread stack.
```

<a id="sym-1934548"></a>

## llvm::timeTraceProfilerInitialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 24 · prototype

```
void llvm::timeTraceProfilerInitialize()
```

Комментарий исходника

```
Initialize the time trace profiler.
This sets up the global \p TimeTraceProfilerInstance
variable to be the profiler instance.
```

<a id="sym-1934549"></a>

## llvm::timeTraceProfilerCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 27 · prototype

```
void llvm::timeTraceProfilerCleanup()
```

Комментарий исходника

```
Cleanup the time trace profiler, if it was initialized.
```

<a id="sym-1934550"></a>

## llvm::timeTraceProfilerEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 30 · function

```
bool llvm::timeTraceProfilerEnabled()
```

Результат определяет оператор != для левого операнда TimeTraceProfilerInstance и правого операнда nullptr.

AST · строки 30–32

```
31 Возвращает TimeTraceProfilerInstance != nullptr
```

<a id="sym-1934551"></a>

## llvm::timeTraceProfilerWrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 37 · prototype

```
void llvm::timeTraceProfilerWrite(raw_ostream & OS)
```

Комментарий исходника

```
Write profiling data to output file.
Data produced is JSON, in Chrome "Trace Event" format, see
https://docs.google.com/document/d/1CvAClvFfyA5R-PhYUmn5OOQtYMH4h6I0nSsKchNAySU/preview
```

<a id="sym-1934552"></a>

## llvm::timeTraceProfilerBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 43 · prototype

```
void llvm::timeTraceProfilerBegin(StringRef Name,StringRef Detail)
```

Комментарий исходника

```
Manually begin a time section, with the given \p Name and \p Detail.
Profiler copies the string data, so the pointers can be given into
temporaries. Time sections can be hierarchical; every Begin must have a
matching End pair but they can nest.
```

<a id="sym-1934553"></a>

## llvm::timeTraceProfilerBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 44 · prototype

```
void llvm::timeTraceProfilerBegin(StringRef Name,llvm::function_ref<std::string ()> Detail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934554"></a>

## llvm::timeTraceProfilerEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 48 · prototype

```
void llvm::timeTraceProfilerEnd()
```

Комментарий исходника

```
Manually end the last time section.
```

<a id="sym-1934555"></a>

## llvm::TimeTraceScope::TimeTraceScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 55 · function

```
llvm::TimeTraceScope::TimeTraceScope(StringRef Name,StringRef Detail)
```

AST · строки 55–58

```
56 Если (TimeTraceProfilerInstance != nullptr)
57   Вызывает timeTraceProfilerBegin(Name, Detail)
```

<a id="sym-1934556"></a>

## llvm::TimeTraceScope::TimeTraceScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 59 · function

```
llvm::TimeTraceScope::TimeTraceScope(StringRef Name,llvm::function_ref<std::string ()> Detail)
```

AST · строки 59–62

```
60 Если (TimeTraceProfilerInstance != nullptr)
61   Вызывает timeTraceProfilerBegin(Name, Detail)
```

<a id="sym-1934557"></a>

## llvm::TimeTraceScope::~TimeTraceScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeProfiler.h, строка 63 · function

```
llvm::TimeTraceScope::~TimeTraceScope()
```

AST · строки 63–66

```
64 Если (TimeTraceProfilerInstance != nullptr)
65   Вызывает timeTraceProfilerEnd()
```

<a id="sym-1934558"></a>

## llvm::sys::TimeValue::MinTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 41 · function

```
TimeValue llvm::sys::TimeValue::MinTime()
```

AST · строки 41–43

```
42 Возвращает TimeValue ( INT64_MIN,0 )
```

<a id="sym-1934559"></a>

## llvm::sys::TimeValue::MaxTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 49 · function

```
TimeValue llvm::sys::TimeValue::MaxTime()
```

AST · строки 49–51

```
50 Возвращает TimeValue ( INT64_MAX,0 )
```

<a id="sym-1934560"></a>

## llvm::sys::TimeValue::ZeroTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 56 · function

```
TimeValue llvm::sys::TimeValue::ZeroTime()
```

AST · строки 56–58

```
57 Возвращает TimeValue ( 0,0 )
```

<a id="sym-1934561"></a>

## llvm::sys::TimeValue::PosixZeroTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 63 · function

```
TimeValue llvm::sys::TimeValue::PosixZeroTime()
```

AST · строки 63–65

```
64 Возвращает TimeValue ( PosixZeroTimeSeconds,0 )
```

<a id="sym-1934562"></a>

## llvm::sys::TimeValue::Win32ZeroTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 70 · function

```
TimeValue llvm::sys::TimeValue::Win32ZeroTime()
```

AST · строки 70–72

```
71 Возвращает TimeValue ( Win32ZeroTimeSeconds,0 )
```

<a id="sym-1934563"></a>

## llvm::sys::TimeValue::TimeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 95 · function

```
llvm::sys::TimeValue::TimeValue()
```

AST · строки 95–95

```
95 Инициализирует — : seconds_(0), nanos_(0)
95 Пустое тело функции.
```

<a id="sym-1934564"></a>

## llvm::sys::TimeValue::TimeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 100 · function

```
llvm::sys::TimeValue::TimeValue(SecondsType seconds,NanoSecondsType nanos=0)
```

AST · строки 100–101

```
101 Инициализирует — : seconds_( seconds ), nanos_( nanos )
101 Вызывает this->normalize()
```

<a id="sym-1934565"></a>

## llvm::sys::TimeValue::TimeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 106 · function

```
llvm::sys::TimeValue::TimeValue(double new_time)
```

AST · строки 106–113

```
107 Инициализирует — : seconds_( 0 ) , nanos_ ( 0 )
108 Объявляет — SecondsType integer_part = static_cast<SecondsType>( new_time );
109 Записывает в seconds_ значение integer_part
110 Записывает в nanos_ значение static_cast<NanoSecondsType>( (new_time - static_cast<double>(integer_part)) * NANOSECONDS_PER_SECOND )
112 Вызывает this->normalize()
```

<a id="sym-1934566"></a>

## llvm::sys::TimeValue::now

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 118 · prototype

```
TimeValue llvm::sys::TimeValue::now()
```

Комментарий исходника

```
This is a static constructor that returns a TimeValue that represents
the current time.
@brief Creates a TimeValue with the current time (UTC).
```

<a id="sym-1934567"></a>

## llvm::sys::TimeValue::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 127 · function

```
TimeValue & llvm::sys::TimeValue::operator +=(const TimeValue & that)
```

Границы Ctags · строки 127–132

```
128 Обновляет this->seconds_ операцией += с that.seconds_
129 Обновляет this->nanos_ операцией += с that.nanos_
130 Вызывает this->normalize()
131 Возвращает *this
```

<a id="sym-1934568"></a>

## llvm::sys::TimeValue::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 137 · function

```
TimeValue & llvm::sys::TimeValue::operator -=(const TimeValue & that)
```

Границы Ctags · строки 137–142

```
138 Обновляет this->seconds_ операцией -= с that.seconds_
139 Обновляет this->nanos_ операцией -= с that.nanos_
140 Вызывает this->normalize()
141 Возвращает *this
```

<a id="sym-1934569"></a>

## llvm::sys::TimeValue::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 147 · function

```
int llvm::sys::TimeValue::operator <(const TimeValue & that) const
```

AST · строки 147–147

```
147 Возвращает that > *this
```

<a id="sym-1934570"></a>

## llvm::sys::TimeValue::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 152 · function

```
int llvm::sys::TimeValue::operator >(const TimeValue & that) const
```

AST · строки 152–159

```
153 Если ( this->seconds_ > that.seconds_ )
154   Возвращает 1
155 Иначе
155   Если ( this->seconds_ == that.seconds_ )
156     Если ( this->nanos_ > that.nanos_ )
156       Возвращает 1
158 Возвращает 0
```

<a id="sym-1934571"></a>

## llvm::sys::TimeValue::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 164 · function

```
int llvm::sys::TimeValue::operator <=(const TimeValue & that) const
```

AST · строки 164–164

```
164 Возвращает that >= *this
```

<a id="sym-1934572"></a>

## llvm::sys::TimeValue::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 168 · function

```
int llvm::sys::TimeValue::operator >=(const TimeValue & that) const
```

AST · строки 168–175

```
169 Если ( this->seconds_ > that.seconds_ )
170   Возвращает 1
171 Иначе
171   Если ( this->seconds_ == that.seconds_ )
172     Если ( this->nanos_ >= that.nanos_ )
172       Возвращает 1
174 Возвращает 0
```

<a id="sym-1934573"></a>

## llvm::sys::TimeValue::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 179 · function

```
int llvm::sys::TimeValue::operator ==(const TimeValue & that) const
```

AST · строки 179–182

```
180 Возвращает (this->seconds_ == that.seconds_) && (this->nanos_ == that.nanos_)
```

<a id="sym-1934574"></a>

## llvm::sys::TimeValue::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 187 · function

```
int llvm::sys::TimeValue::operator !=(const TimeValue & that) const
```

AST · строки 187–187

```
187 Возвращает !(*this == that)
```

<a id="sym-1934575"></a>

## llvm::sys::TimeValue::seconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 207 · function

```
SecondsType llvm::sys::TimeValue::seconds() const
```

AST · строки 207–207

```
207 Возвращает seconds_
```

<a id="sym-1934576"></a>

## llvm::sys::TimeValue::nanoseconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 212 · function

```
NanoSecondsType llvm::sys::TimeValue::nanoseconds() const
```

AST · строки 212–212

```
212 Возвращает nanos_
```

<a id="sym-1934577"></a>

## llvm::sys::TimeValue::microseconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 217 · function

```
uint32_t llvm::sys::TimeValue::microseconds() const
```

AST · строки 217–219

```
218 Возвращает nanos_ / NANOSECONDS_PER_MICROSECOND
```

<a id="sym-1934578"></a>

## llvm::sys::TimeValue::milliseconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 224 · function

```
uint32_t llvm::sys::TimeValue::milliseconds() const
```

AST · строки 224–226

```
225 Возвращает nanos_ / NANOSECONDS_PER_MILLISECOND
```

<a id="sym-1934579"></a>

## llvm::sys::TimeValue::usec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 233 · function

```
uint64_t llvm::sys::TimeValue::usec() const
```

AST · строки 233–236

```
234 Возвращает seconds_ * MICROSECONDS_PER_SECOND + ( nanos_ / NANOSECONDS_PER_MICROSECOND )
```

<a id="sym-1934580"></a>

## llvm::sys::TimeValue::msec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 243 · function

```
uint64_t llvm::sys::TimeValue::msec() const
```

AST · строки 243–246

```
244 Возвращает seconds_ * MILLISECONDS_PER_SECOND + ( nanos_ / NANOSECONDS_PER_MILLISECOND )
```

<a id="sym-1934581"></a>

## llvm::sys::TimeValue::toEpochTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 250 · function

```
uint64_t llvm::sys::TimeValue::toEpochTime() const
```

AST · строки 250–252

```
251 Возвращает seconds_ - PosixZeroTimeSeconds
```

<a id="sym-1934582"></a>

## llvm::sys::TimeValue::toWin32Time

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 258 · function

```
uint64_t llvm::sys::TimeValue::toWin32Time() const
```

AST · строки 258–262

```
259 Объявляет — uint64_t result = (uint64_t)10000000 * (seconds_ - Win32ZeroTimeSeconds);
260 Обновляет result операцией += с nanos_ / NANOSECONDS_PER_WIN32_TICK
261 Возвращает result
```

<a id="sym-1934583"></a>

## llvm::sys::TimeValue::getTimespecTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 267 · function

```
void llvm::sys::TimeValue::getTimespecTime(uint64_t & seconds,uint32_t & nanos) const
```

AST · строки 267–270

```
268 Записывает в seconds значение seconds_ - PosixZeroTimeSeconds
269 Записывает в nanos значение nanos_
```

<a id="sym-1934584"></a>

## llvm::sys::TimeValue::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 275 · prototype

```
std::string llvm::sys::TimeValue::str() const
```

Комментарий исходника

```
Provides conversion of the TimeValue into a readable time & date.
@returns std::string containing the readable time value
@brief Convert time to a string.
```

<a id="sym-1934585"></a>

## llvm::sys::TimeValue::seconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 285 · function

```
void llvm::sys::TimeValue::seconds(SecondsType sec)
```

AST · строки 285–288

```
286 Записывает в this->seconds_ значение sec
287 Вызывает this->normalize()
```

<a id="sym-1934586"></a>

## llvm::sys::TimeValue::nanoseconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 296 · function

```
void llvm::sys::TimeValue::nanoseconds(NanoSecondsType nanos)
```

AST · строки 296–299

```
297 Записывает в this->nanos_ значение nanos
298 Вызывает this->normalize()
```

<a id="sym-1934587"></a>

## llvm::sys::TimeValue::microseconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 303 · function

```
void llvm::sys::TimeValue::microseconds(int32_t micros)
```

AST · строки 303–306

```
304 Записывает в this->nanos_ значение micros * NANOSECONDS_PER_MICROSECOND
305 Вызывает this->normalize()
```

<a id="sym-1934588"></a>

## llvm::sys::TimeValue::milliseconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 310 · function

```
void llvm::sys::TimeValue::milliseconds(int32_t millis)
```

AST · строки 310–313

```
311 Записывает в this->nanos_ значение millis * NANOSECONDS_PER_MILLISECOND
312 Вызывает this->normalize()
```

<a id="sym-1934589"></a>

## llvm::sys::TimeValue::usec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 316 · function

```
void llvm::sys::TimeValue::usec(int64_t microseconds)
```

AST · строки 316–321

```
317 Записывает в this->seconds_ значение microseconds / MICROSECONDS_PER_SECOND
318 Записывает в this->nanos_ значение NanoSecondsType(microseconds % MICROSECONDS_PER_SECOND) * NANOSECONDS_PER_MICROSECOND
320 Вызывает this->normalize()
```

<a id="sym-1934590"></a>

## llvm::sys::TimeValue::msec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 324 · function

```
void llvm::sys::TimeValue::msec(int64_t milliseconds)
```

AST · строки 324–329

```
325 Записывает в this->seconds_ значение milliseconds / MILLISECONDS_PER_SECOND
326 Записывает в this->nanos_ значение NanoSecondsType(milliseconds % MILLISECONDS_PER_SECOND) * NANOSECONDS_PER_MILLISECOND
328 Вызывает this->normalize()
```

<a id="sym-1934591"></a>

## llvm::sys::TimeValue::fromEpochTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 334 · function

```
void llvm::sys::TimeValue::fromEpochTime(SecondsType seconds)
```

AST · строки 334–338

```
335 Записывает в seconds_ значение seconds + PosixZeroTimeSeconds
336 Записывает в nanos_ значение 0
337 Вызывает this->normalize()
```

<a id="sym-1934592"></a>

## llvm::sys::TimeValue::fromWin32Time

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 343 · function

```
void llvm::sys::TimeValue::fromWin32Time(uint64_t win32Time)
```

AST · строки 343–346

```
344 Записывает в this->seconds_ значение win32Time / 10000000 + Win32ZeroTimeSeconds
345 Записывает в this->nanos_ значение NanoSecondsType(win32Time % 10000000) * 100
```

<a id="sym-1934593"></a>

## llvm::sys::TimeValue::normalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 355 · prototype

```
void llvm::sys::TimeValue::normalize()
```

Комментарий исходника

```
This causes the values to be represented so that the fractional
part is minimized, possibly incrementing the seconds part.
@brief Normalize to canonical form.
```

<a id="sym-1934594"></a>

## llvm::sys::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 371 · function

```
TimeValue llvm::sys::operator +(const TimeValue & tv1,const TimeValue & tv2)
```

AST · строки 371–375

```
372 Объявляет — TimeValue sum (tv1.seconds_ + tv2.seconds_, tv1.nanos_ + tv2.nanos_);
373 Вызывает sum.normalize ()
374 Возвращает sum
```

<a id="sym-1934595"></a>

## llvm::sys::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/TimeValue.h, строка 377 · function

```
TimeValue llvm::sys::operator -(const TimeValue & tv1,const TimeValue & tv2)
```

AST · строки 377–381

```
378 Объявляет — TimeValue difference (tv1.seconds_ - tv2.seconds_, tv1.nanos_ - tv2.nanos_ );
379 Вызывает difference.normalize ()
380 Возвращает difference
```

<a id="sym-1934596"></a>

## llvm::TimeRecord::TimeRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 32 · function

```
llvm::TimeRecord::TimeRecord()
```

AST · строки 32–32

```
32 Инициализирует — : WallTime(0), UserTime(0), SystemTime(0), MemUsed(0)
32 Пустое тело функции.
```

<a id="sym-1934597"></a>

## llvm::TimeRecord::getCurrentTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 38 · prototype

```
TimeRecord llvm::TimeRecord::getCurrentTime(bool Start=true)
```

Комментарий исходника

```
getCurrentTime - Get the current time and memory usage.  If Start is true
we get the memory usage before the time, otherwise we get time before
memory usage.  This matters if the time to get the memory usage is
significant and shouldn't be counted as part of a duration.
```

<a id="sym-1934598"></a>

## llvm::TimeRecord::getProcessTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 40 · function

```
double llvm::TimeRecord::getProcessTime() const
```

AST · строки 40–40

```
40 Возвращает UserTime+SystemTime
```

<a id="sym-1934599"></a>

## llvm::TimeRecord::getUserTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 41 · function

```
double llvm::TimeRecord::getUserTime() const
```

AST · строки 41–41

```
41 Возвращает UserTime
```

<a id="sym-1934600"></a>

## llvm::TimeRecord::getSystemTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 42 · function

```
double llvm::TimeRecord::getSystemTime() const
```

AST · строки 42–42

```
42 Возвращает SystemTime
```

<a id="sym-1934601"></a>

## llvm::TimeRecord::getWallTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 43 · function

```
double llvm::TimeRecord::getWallTime() const
```

AST · строки 43–43

```
43 Возвращает WallTime
```

<a id="sym-1934602"></a>

## llvm::TimeRecord::getMemUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 44 · function

```
ssize_t llvm::TimeRecord::getMemUsed() const
```

AST · строки 44–44

```
44 Возвращает MemUsed
```

<a id="sym-1934603"></a>

## llvm::TimeRecord::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 48 · function

```
bool llvm::TimeRecord::operator <(const TimeRecord & T) const
```

Результат определяет оператор < для левого операнда WallTime и правого операнда T.WallTime.

AST · строки 48–51

```
50 Возвращает WallTime < T.WallTime
```

<a id="sym-1934604"></a>

## llvm::TimeRecord::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 53 · function

```
void llvm::TimeRecord::operator +=(const TimeRecord & RHS)
```

AST · строки 53–58

```
54 Обновляет WallTime операцией += с RHS.WallTime
55 Обновляет UserTime операцией += с RHS.UserTime
56 Обновляет SystemTime операцией += с RHS.SystemTime
57 Обновляет MemUsed операцией += с RHS.MemUsed
```

<a id="sym-1934605"></a>

## llvm::TimeRecord::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 59 · function

```
void llvm::TimeRecord::operator -=(const TimeRecord & RHS)
```

AST · строки 59–64

```
60 Обновляет WallTime операцией -= с RHS.WallTime
61 Обновляет UserTime операцией -= с RHS.UserTime
62 Обновляет SystemTime операцией -= с RHS.SystemTime
63 Обновляет MemUsed операцией -= с RHS.MemUsed
```

<a id="sym-1934606"></a>

## llvm::TimeRecord::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 68 · prototype

```
void llvm::TimeRecord::print(const TimeRecord & Total,raw_ostream & OS) const
```

Комментарий исходника

```
print - Print the current timer to standard error, and reset the "Started"
flag.
```

<a id="sym-1934607"></a>

## llvm::Timer::Timer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 87 · function

```
llvm::Timer::Timer(StringRef N)
```

AST · строки 87–87

```
87 Инициализирует — : TG(nullptr)
87 Вызывает init(N)
```

<a id="sym-1934608"></a>

## llvm::Timer::Timer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 88 · function

```
llvm::Timer::Timer(StringRef N,TimerGroup & tg)
```

AST · строки 88–88

```
88 Инициализирует — : TG(nullptr)
88 Вызывает init(N, tg)
```

<a id="sym-1934609"></a>

## llvm::Timer::Timer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 89 · function

```
llvm::Timer::Timer(const Timer & RHS)
```

AST · строки 89–91

```
89 Инициализирует — : TG(nullptr)
90 Вызывает assert(!RHS.TG && "Can only copy uninitialized timers")
```

<a id="sym-1934610"></a>

## llvm::Timer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 92 · function

```
const Timer & llvm::Timer::operator =(const Timer & T)
```

Границы Ctags · строки 92–95

```
93 Вызывает assert(!TG && !T.TG && "Can only assign uninit timers")
94 Возвращает *this
```

<a id="sym-1934611"></a>

## llvm::Timer::~Timer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 96 · prototype

```
llvm::Timer::~Timer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934612"></a>

## llvm::Timer::Timer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 99 · function

```
llvm::Timer::Timer()
```

AST · строки 99–99

```
99 Инициализирует — : TG(nullptr)
99 Пустое тело функции.
```

<a id="sym-1934613"></a>

## llvm::Timer::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 100 · prototype

```
void llvm::Timer::init(StringRef N)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-1935.md#sym-1934607) · [строка 88](symbols-1935.md#sym-1934608)

<a id="sym-1934614"></a>

## llvm::Timer::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 101 · prototype

```
void llvm::Timer::init(StringRef N,TimerGroup & tg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-1935.md#sym-1934607) · [строка 88](symbols-1935.md#sym-1934608)

<a id="sym-1934615"></a>

## llvm::Timer::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 103 · function

```
const std::string & llvm::Timer::getName() const
```

Границы Ctags · строки 103–103

```
103 Возвращает Name
```

<a id="sym-1934616"></a>

## llvm::Timer::isInitialized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 104 · function

```
bool llvm::Timer::isInitialized() const
```

Результат определяет оператор != для левого операнда TG и правого операнда nullptr.

AST · строки 104–104

```
104 Возвращает TG != nullptr
```

<a id="sym-1934617"></a>

## llvm::Timer::startTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 110 · prototype

```
void llvm::Timer::startTimer()
```

Комментарий исходника

```
startTimer - Start the timer running.  Time between calls to
startTimer/stopTimer is counted by the Timer class.  Note that these calls
must be correctly paired.
```

<a id="sym-1934618"></a>

## llvm::Timer::stopTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 114 · prototype

```
void llvm::Timer::stopTimer()
```

Комментарий исходника

```
stopTimer - Stop the timer.
```

<a id="sym-1934619"></a>

## llvm::TimeRegion::TimeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 128 · prototype

```
llvm::TimeRegion::TimeRegion(const TimeRegion &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934620"></a>

## llvm::TimeRegion::TimeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 130 · function

```
llvm::TimeRegion::TimeRegion(Timer & t)
```

AST · строки 130–132

```
130 Инициализирует — : T(&t)
131 Вызывает T->startTimer()
```

<a id="sym-1934621"></a>

## llvm::TimeRegion::TimeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 133 · function

```
llvm::TimeRegion::TimeRegion(Timer * t)
```

AST · строки 133–135

```
133 Инициализирует — : T(t)
134 Если (T)
134   Вызывает T->startTimer()
```

<a id="sym-1934622"></a>

## llvm::TimeRegion::~TimeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 136 · function

```
llvm::TimeRegion::~TimeRegion()
```

AST · строки 136–138

```
137 Если (T)
137   Вызывает T->stopTimer()
```

<a id="sym-1934623"></a>

## llvm::NamedRegionTimer::NamedRegionTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 148 · prototype

```
llvm::NamedRegionTimer::NamedRegionTimer(StringRef Name,bool Enabled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934624"></a>

## llvm::NamedRegionTimer::NamedRegionTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 150 · prototype

```
llvm::NamedRegionTimer::NamedRegionTimer(StringRef Name,StringRef GroupName,bool Enabled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934625"></a>

## llvm::TimerGroup::TimerGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 166 · prototype

```
llvm::TimerGroup::TimerGroup(const TimerGroup & TG)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934626"></a>

## llvm::TimerGroup::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 167 · prototype

```
void llvm::TimerGroup::operator =(const TimerGroup & TG)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934627"></a>

## llvm::TimerGroup::TimerGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 169 · prototype

```
llvm::TimerGroup::TimerGroup(StringRef name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934628"></a>

## llvm::TimerGroup::~TimerGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 170 · prototype

```
llvm::TimerGroup::~TimerGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934629"></a>

## llvm::TimerGroup::setName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 172 · function

```
void llvm::TimerGroup::setName(StringRef name)
```

AST · строки 172–172

```
172 Вызывает Name.assign(name.begin(), name.end())
```

<a id="sym-1934630"></a>

## llvm::TimerGroup::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 175 · prototype

```
void llvm::TimerGroup::print(raw_ostream & OS)
```

Комментарий исходника

```
print - Print any started timers in this group and zero them.
```

<a id="sym-1934631"></a>

## llvm::TimerGroup::printAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 178 · prototype

```
void llvm::TimerGroup::printAll(raw_ostream & OS)
```

Комментарий исходника

```
printAll - This static method prints all timers and clears them all out.
```

<a id="sym-1934632"></a>

## llvm::TimerGroup::addTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 182 · prototype

```
void llvm::TimerGroup::addTimer(Timer & T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934633"></a>

## llvm::TimerGroup::removeTimer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 183 · prototype

```
void llvm::TimerGroup::removeTimer(Timer & T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934634"></a>

## llvm::TimerGroup::PrintQueuedTimers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Timer.h, строка 184 · prototype

```
void llvm::TimerGroup::PrintQueuedTimers(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934635"></a>

## llvm::tool_output_file::CleanupInstaller::CleanupInstaller

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ToolOutputFile.h, строка 38 · prototype

```
llvm::tool_output_file::CleanupInstaller::CleanupInstaller(StringRef ilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934636"></a>

## llvm::tool_output_file::CleanupInstaller::~CleanupInstaller

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ToolOutputFile.h, строка 39 · prototype

```
llvm::tool_output_file::CleanupInstaller::~CleanupInstaller()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934637"></a>

## llvm::tool_output_file::tool_output_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ToolOutputFile.h, строка 48 · prototype

```
llvm::tool_output_file::tool_output_file(StringRef Filename,std::error_code & EC,sys::fs::OpenFlags Flags)
```

Комментарий исходника

```
This constructor's arguments are passed to to raw_fd_ostream's
constructor.
```

<a id="sym-1934638"></a>

## llvm::tool_output_file::tool_output_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ToolOutputFile.h, строка 51 · prototype

```
llvm::tool_output_file::tool_output_file(StringRef Filename,int FD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934639"></a>

## llvm::tool_output_file::os

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ToolOutputFile.h, строка 54 · function

```
raw_fd_ostream & llvm::tool_output_file::os()
```

Границы Ctags · строки 54–54

```
54 Возвращает OS
```

<a id="sym-1934640"></a>

## llvm::tool_output_file::keep

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ToolOutputFile.h, строка 58 · function

```
void llvm::tool_output_file::keep()
```

Выполняет присваивание Installer.Keep из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в Installer.Keep значение true
```

<a id="sym-1934641"></a>

## llvm::sys::unicode::isPrintable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Unicode.h, строка 45 · prototype

```
bool llvm::sys::unicode::isPrintable(int UCS)
```

Комментарий исходника

```
Determines if a character is likely to be displayed correctly on the
terminal. Exact implementation would have to depend on the specific
terminal, so we define the semantic that should be suitable for generic case
of a terminal capable to output Unicode characters.

All characters from the Unicode code point range are considered printable
except for:
* C0 and C1 control character ranges;
* default ignorable code points as per 5.21 of
http://www.unicode.org/versions/Unicode6.2.0/UnicodeStandard-6.2.pdf
except for U+00AD SOFT HYPHEN, as it's actually displayed on most
terminals;
* format characters (category = Cf);
* surrogates (category = Cs);
* unassigned characters (category = Cn).
\return true if the character is considered printable.
```

<a id="sym-1934642"></a>

## llvm::sys::unicode::columnWidthUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Unicode.h, строка 61 · prototype

```
int llvm::sys::unicode::columnWidthUTF8(StringRef Text)
```

Комментарий исходника

```
Gets the number of positions the UTF8-encoded \p Text is likely to occupy
when output on a terminal ("character width"). This depends on the
implementation of the terminal, and there's no standard definition of
character width.

The implementation defines it in a way that is expected to be compatible
with a generic Unicode-capable terminal.

\return Character width:
* ErrorNonPrintableCharacter (-1) if \p Text contains non-printable
characters (as identified by isPrintable);
* 0 for each non-spacing and enclosing combining mark;
* 2 for each CJK character excluding halfwidth forms;
* 1 for each of the remaining characters.
```

<a id="sym-1934643"></a>

## llvm::sys::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UnicodeCharRanges.h, строка 32 · function

```
bool llvm::sys::operator <(uint32_t Value,UnicodeCharRange Range)
```

Результат определяет оператор < для левого операнда Value и правого операнда Range.Lower.

AST · строки 32–34

```
33 Возвращает Value < Range.Lower
```

<a id="sym-1934644"></a>

## llvm::sys::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UnicodeCharRanges.h, строка 35 · function

```
bool llvm::sys::operator <(UnicodeCharRange Range,uint32_t Value)
```

Результат определяет оператор < для левого операнда Range.Upper и правого операнда Value.

AST · строки 35–37

```
36 Возвращает Range.Upper < Value
```

<a id="sym-1934645"></a>

## llvm::sys::UnicodeCharSet::UnicodeCharSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UnicodeCharRanges.h, строка 54 · function

```
LLVM_CONSTEXPR llvm::sys::UnicodeCharSet::UnicodeCharSet(CharRanges Ranges)
```

Границы Ctags · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1934646"></a>

## llvm::sys::UnicodeCharSet::UnicodeCharSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UnicodeCharRanges.h, строка 56 · function

```
llvm::sys::UnicodeCharSet::UnicodeCharSet(CharRanges Ranges)
```

AST · строки 56–58

```
56 Инициализирует — : Ranges(Ranges)
57 Вызывает assert(rangesAreValid())
```

<a id="sym-1934647"></a>

## llvm::sys::UnicodeCharSet::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UnicodeCharRanges.h, строка 63 · function

```
bool llvm::sys::UnicodeCharSet::contains(uint32_t C) const
```

AST · строки 63–65

```
64 Возвращает std::binary_search(Ranges.begin(), Ranges.end(), C)
```

<a id="sym-1934648"></a>

## llvm::sys::UnicodeCharSet::rangesAreValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UnicodeCharRanges.h, строка 70 · function

```
bool llvm::sys::UnicodeCharSet::rangesAreValid() const
```

AST · строки 70–92

```
71 Объявляет — uint32_t Prev = 0;
72 Цикл — for (CharRanges::const_iterator I = Ranges.begin(), E = Ranges.end(); I != E; ++I)
74   Если (I != Ranges.begin() && Prev >= I->Lower)
75     Вызывает DEBUG(dbgs() << "Upper bound 0x")
76     Вызывает DEBUG(dbgs().write_hex(Prev))
77     Вызывает DEBUG(dbgs() << " should be less than succeeding lower bound 0x")
78     Вызывает DEBUG(dbgs().write_hex(I->Lower) << "\n")
79     Возвращает false
81   Если (I->Upper < I->Lower)
82     Вызывает DEBUG(dbgs() << "Upper bound 0x")
83     Вызывает DEBUG(dbgs().write_hex(I->Lower))
84     Вызывает DEBUG(dbgs() << " should not be less than lower bound 0x")
85     Вызывает DEBUG(dbgs().write_hex(I->Upper) << "\n")
86     Возвращает false
88   Записывает в Prev значение I->Upper
91 Возвращает true
```

<a id="sym-1934649"></a>

## llvm::unique_lock::unique_lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 32 · prototype

```
llvm::unique_lock::unique_lock(const unique_lock &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934650"></a>

## llvm::unique_lock::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 33 · prototype

```
void llvm::unique_lock::operator =(const unique_lock &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934651"></a>

## llvm::unique_lock::unique_lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 35 · function

```
llvm::unique_lock::unique_lock()
```

AST · строки 35–35

```
35 Инициализирует — : M(nullptr), locked(false)
35 Пустое тело функции.
```

<a id="sym-1934652"></a>

## llvm::unique_lock::unique_lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 36 · function

```
llvm::unique_lock::unique_lock(MutexT & m)
```

AST · строки 36–36

```
36 Инициализирует — : M(&m), locked(true)
36 Вызывает M->lock()
```

<a id="sym-1934653"></a>

## llvm::unique_lock::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 38 · function

```
void llvm::unique_lock::operator =(unique_lock && o)
```

AST · строки 38–45

```
39 Если (owns_lock())
40   Вызывает M->unlock()
41 Записывает в M значение o.M
42 Записывает в locked значение o.locked
43 Записывает в o.M значение nullptr
44 Записывает в o.locked значение false
```

<a id="sym-1934654"></a>

## llvm::unique_lock::~unique_lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 47 · function

```
llvm::unique_lock::~unique_lock()
```

AST · строки 47–47

```
47 Если (owns_lock())
47   Вызывает M->unlock()
```

<a id="sym-1934655"></a>

## llvm::unique_lock::lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 49 · function

```
void llvm::unique_lock::lock()
```

AST · строки 49–54

```
50 Вызывает assert(!locked && "mutex already locked!")
51 Вызывает assert(M && "no associated mutex!")
52 Вызывает M->lock()
53 Записывает в locked значение true
```

<a id="sym-1934656"></a>

## llvm::unique_lock::unlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 56 · function

```
void llvm::unique_lock::unlock()
```

AST · строки 56–61

```
57 Вызывает assert(locked && "unlocking a mutex that isn't locked!")
58 Вызывает assert(M && "no associated mutex!")
59 Вызывает M->unlock()
60 Записывает в locked значение false
```

<a id="sym-1934657"></a>

## llvm::unique_lock::owns_lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/UniqueLock.h, строка 63 · function

```
bool llvm::unique_lock::owns_lock()
```

AST · строки 63–63

```
63 Возвращает locked
```

<a id="sym-1934658"></a>

## AnnotateHappensAfter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Valgrind.h, строка 27 · prototype

```
void AnnotateHappensAfter(const char * file,int line,const volatile void * cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934659"></a>

## AnnotateHappensBefore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Valgrind.h, строка 28 · prototype

```
void AnnotateHappensBefore(const char * file,int line,const volatile void * cv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934660"></a>

## AnnotateIgnoreWritesBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Valgrind.h, строка 29 · prototype

```
void AnnotateIgnoreWritesBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934661"></a>

## AnnotateIgnoreWritesEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Valgrind.h, строка 30 · prototype

```
void AnnotateIgnoreWritesEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934662"></a>

## llvm::sys::RunningOnValgrind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Valgrind.h, строка 37 · prototype

```
bool llvm::sys::RunningOnValgrind()
```

Комментарий исходника

```
True if Valgrind is controlling this process.
```

<a id="sym-1934663"></a>

## llvm::sys::ValgrindDiscardTranslations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Valgrind.h, строка 41 · prototype

```
void llvm::sys::ValgrindDiscardTranslations(const void * Addr,size_t Len)
```

Комментарий исходника

```
Discard valgrind's translation of code in the range [Addr .. Addr + Len).
Otherwise valgrind may continue to execute the old version of the code.
```

<a id="sym-1934664"></a>

## llvm::sys::Watchdog::Watchdog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Watchdog.h, строка 28 · prototype

```
llvm::sys::Watchdog::Watchdog(unsigned int seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934665"></a>

## llvm::sys::Watchdog::~Watchdog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Watchdog.h, строка 29 · prototype

```
llvm::sys::Watchdog::~Watchdog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934666"></a>

## llvm::sys::Watchdog::Watchdog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Watchdog.h, строка 32 · prototype

```
llvm::sys::Watchdog::Watchdog(const Watchdog & other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1934667"></a>

## llvm::sys::Watchdog::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Watchdog.h, строка 33 · prototype

```
Watchdog & llvm::sys::Watchdog::operator =(const Watchdog & other)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1934668"></a>

## llvm::Win64EH::UnwindCode::getUnwindOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 48 · function

```
uint8_t llvm::Win64EH::UnwindCode::getUnwindOp() const
```

AST · строки 48–50

```
49 Возвращает u.UnwindOpAndOpInfo & 0x0F
```

<a id="sym-1934669"></a>

## llvm::Win64EH::UnwindCode::getOpInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 51 · function

```
uint8_t llvm::Win64EH::UnwindCode::getOpInfo() const
```

AST · строки 51–53

```
52 Возвращает (u.UnwindOpAndOpInfo >> 4) & 0x0F
```

<a id="sym-1934670"></a>

## llvm::Win64EH::UnwindInfo::getVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 83 · function

```
uint8_t llvm::Win64EH::UnwindInfo::getVersion() const
```

AST · строки 83–85

```
84 Возвращает VersionAndFlags & 0x07
```

<a id="sym-1934671"></a>

## llvm::Win64EH::UnwindInfo::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 86 · function

```
uint8_t llvm::Win64EH::UnwindInfo::getFlags() const
```

AST · строки 86–88

```
87 Возвращает (VersionAndFlags >> 3) & 0x1f
```

<a id="sym-1934672"></a>

## llvm::Win64EH::UnwindInfo::getFrameRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 89 · function

```
uint8_t llvm::Win64EH::UnwindInfo::getFrameRegister() const
```

AST · строки 89–91

```
90 Возвращает FrameRegisterAndOffset & 0x0f
```

<a id="sym-1934673"></a>

## llvm::Win64EH::UnwindInfo::getFrameOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 92 · function

```
uint8_t llvm::Win64EH::UnwindInfo::getFrameOffset() const
```

AST · строки 92–94

```
93 Возвращает (FrameRegisterAndOffset >> 4) & 0x0f
```

<a id="sym-1934674"></a>

## llvm::Win64EH::UnwindInfo::getLanguageSpecificData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 105 · function

```
void * llvm::Win64EH::UnwindInfo::getLanguageSpecificData()
```

AST · строки 105–107

```
106 Возвращает reinterpret_cast<void *>(&UnwindCodes[(NumCodes+1) & ~1])
```

<a id="sym-1934675"></a>

## llvm::Win64EH::UnwindInfo::getLanguageSpecificData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 110 · function

```
const void * llvm::Win64EH::UnwindInfo::getLanguageSpecificData() const
```

AST · строки 110–112

```
111 Возвращает reinterpret_cast<const void *>(&UnwindCodes[(NumCodes + 1) & ~1])
```

<a id="sym-1934676"></a>

## llvm::Win64EH::UnwindInfo::getLanguageSpecificHandlerOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 115 · function

```
uint32_t llvm::Win64EH::UnwindInfo::getLanguageSpecificHandlerOffset() const
```

AST · строки 115–118

```
116 Возвращает *reinterpret_cast<const support::ulittle32_t *>( getLanguageSpecificData())
```

<a id="sym-1934677"></a>

## llvm::Win64EH::UnwindInfo::setLanguageSpecificHandlerOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 121 · function

```
void llvm::Win64EH::UnwindInfo::setLanguageSpecificHandlerOffset(uint32_t offset)
```

AST · строки 121–124

```
122 Записывает в *reinterpret_cast<support::ulittle32_t *>(getLanguageSpecificData()) значение offset
```

<a id="sym-1934678"></a>

## llvm::Win64EH::UnwindInfo::getExceptionData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 127 · function

```
void * llvm::Win64EH::UnwindInfo::getExceptionData()
```

AST · строки 127–130

```
128 Возвращает reinterpret_cast<void *>(reinterpret_cast<uint32_t *>( getLanguageSpecificData())+1)
```

<a id="sym-1934679"></a>

## llvm::Win64EH::UnwindInfo::getChainedFunctionEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 133 · function

```
RuntimeFunction * llvm::Win64EH::UnwindInfo::getChainedFunctionEntry()
```

AST · строки 133–135

```
134 Возвращает reinterpret_cast<RuntimeFunction *>(getLanguageSpecificData())
```

<a id="sym-1934680"></a>

## llvm::Win64EH::UnwindInfo::getChainedFunctionEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Win64EH.h, строка 138 · function

```
const RuntimeFunction * llvm::Win64EH::UnwindInfo::getChainedFunctionEntry() const
```

AST · строки 138–140

```
139 Возвращает reinterpret_cast<const RuntimeFunction *>(getLanguageSpecificData())
```

<a id="sym-1934681"></a>

## llvm::mapWindowsError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/WindowsError.h, строка 16 · prototype

```
std::error_code llvm::mapWindowsError(unsigned EV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934682"></a>

## llvm::yaml::dumpTokens

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 64 · prototype

```
bool llvm::yaml::dumpTokens(StringRef Input,raw_ostream &)
```

Комментарий исходника

```
\brief Dump all the tokens in this stream to OS.
\returns true if there was an error, false otherwise.
```

<a id="sym-1934683"></a>

## llvm::yaml::scanTokens

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 69 · prototype

```
bool llvm::yaml::scanTokens(StringRef Input)
```

Комментарий исходника

```
\brief Scans all tokens in input without outputting anything. This is used
for benchmarking the tokenizer.
\returns true if there was an error, false otherwise.
```

<a id="sym-1934684"></a>

## llvm::yaml::escape

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 72 · prototype

```
std::string llvm::yaml::escape(StringRef Input)
```

Комментарий исходника

```
\brief Escape \a Input for a double quoted scalar.
```

<a id="sym-1934685"></a>

## llvm::yaml::Stream::Stream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 79 · prototype

```
llvm::yaml::Stream::Stream(StringRef Input,SourceMgr &,bool ShowColors=true)
```

Комментарий исходника

```
\brief This keeps a reference to the string referenced by \p Input.
```

<a id="sym-1934686"></a>

## llvm::yaml::Stream::Stream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 81 · prototype

```
llvm::yaml::Stream::Stream(MemoryBufferRef InputBuffer,SourceMgr &,bool ShowColors=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934687"></a>

## llvm::yaml::Stream::~Stream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 82 · prototype

```
llvm::yaml::Stream::~Stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934688"></a>

## llvm::yaml::Stream::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 84 · prototype

```
document_iterator llvm::yaml::Stream::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934689"></a>

## llvm::yaml::Stream::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 85 · prototype

```
document_iterator llvm::yaml::Stream::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934690"></a>

## llvm::yaml::Stream::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 86 · prototype

```
void llvm::yaml::Stream::skip()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-1935.md#sym-1934692)

<a id="sym-1934691"></a>

## llvm::yaml::Stream::failed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 87 · prototype

```
bool llvm::yaml::Stream::failed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934692"></a>

## llvm::yaml::Stream::validate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 88 · function

```
bool llvm::yaml::Stream::validate()
```

AST · строки 88–91

```
89 Вызывает skip()
90 Возвращает !failed()
```

<a id="sym-1934693"></a>

## llvm::yaml::Stream::printError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 93 · prototype

```
void llvm::yaml::Stream::printError(Node * N,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934694"></a>

## llvm::yaml::Node::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 104 · prototype

```
void llvm::yaml::Node::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934695"></a>

## llvm::yaml::Node::Node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 117 · prototype

```
llvm::yaml::Node::Node(unsigned int Type,std::unique_ptr<Document> &,StringRef Anchor,StringRef Tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934696"></a>

## llvm::yaml::Node::getAnchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 122 · function

```
StringRef llvm::yaml::Node::getAnchor() const
```

AST · строки 122–122

```
122 Возвращает Anchor
```

<a id="sym-1934697"></a>

## llvm::yaml::Node::getRawTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 126 · function

```
StringRef llvm::yaml::Node::getRawTag() const
```

AST · строки 126–126

```
126 Возвращает Tag
```

<a id="sym-1934698"></a>

## llvm::yaml::Node::getVerbatimTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 130 · prototype

```
std::string llvm::yaml::Node::getVerbatimTag() const
```

Комментарий исходника

```
\brief Get the verbatium tag for a given Node. This performs tag resoluton
and substitution.
```

<a id="sym-1934699"></a>

## llvm::yaml::Node::getSourceRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 132 · function

```
SMRange llvm::yaml::Node::getSourceRange() const
```

AST · строки 132–132

```
132 Возвращает SourceRange
```

<a id="sym-1934700"></a>

## llvm::yaml::Node::setSourceRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 133 · function

```
void llvm::yaml::Node::setSourceRange(SMRange SR)
```

Выполняет присваивание SourceRange из SR. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в SourceRange значение SR
```

<a id="sym-1934701"></a>

## llvm::yaml::Node::peekNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 136 · prototype

```
Token & llvm::yaml::Node::peekNext()
```

Комментарий исходника

```
These functions forward to Document and Scanner.
```

<a id="sym-1934702"></a>

## llvm::yaml::Node::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 137 · prototype

```
Token llvm::yaml::Node::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934703"></a>

## llvm::yaml::Node::parseBlockNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 138 · prototype

```
Node * llvm::yaml::Node::parseBlockNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934704"></a>

## llvm::yaml::Node::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 139 · prototype

```
BumpPtrAllocator & llvm::yaml::Node::getAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934705"></a>

## llvm::yaml::Node::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 140 · prototype

```
void llvm::yaml::Node::setError(const Twine & Message,Token & Location) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934706"></a>

## llvm::yaml::Node::failed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 141 · prototype

```
bool llvm::yaml::Node::failed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934707"></a>

## llvm::yaml::Node::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 143 · function

```
void llvm::yaml::Node::skip()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1934708"></a>

## llvm::yaml::Node::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 145 · function

```
unsigned int llvm::yaml::Node::getType() const
```

AST · строки 145–145

```
145 Возвращает TypeID
```

<a id="sym-1934709"></a>

## llvm::yaml::Node::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 147 · function

```
void * llvm::yaml::Node::operator new(size_t Size,BumpPtrAllocator & Alloc,size_t Alignment=16)
```

Возвращает результат Alloc.Allocate с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Alloc.Allocate(Size, Alignment)
```

<a id="sym-1934710"></a>

## llvm::yaml::Node::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 152 · function

```
void llvm::yaml::Node::operator delete(void * Ptr,BumpPtrAllocator & Alloc,size_t Size)
```

Передаёт управление Alloc.Deallocate с аргументами Ptr, Size. Сам вызов записан как отдельная инструкция.

AST · строки 152–154

```
153 Вызывает Alloc.Deallocate(Ptr, Size)
```

<a id="sym-1934711"></a>

## llvm::yaml::Node::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 160 · function

```
void llvm::yaml::Node::operator delete(void *)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1934712"></a>

## llvm::yaml::Node::~Node

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 162 · prototype

```
llvm::yaml::Node::~Node()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1934713"></a>

## llvm::yaml::NullNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 176 · prototype

```
void llvm::yaml::NullNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934714"></a>

## llvm::yaml::NullNode::NullNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 179 · function

```
llvm::yaml::NullNode::NullNode(std::unique_ptr<Document> & D)
```

AST · строки 179–180

```
180 Инициализирует — : Node(NK_Null, D, StringRef(), StringRef())
180 Пустое тело функции.
```

<a id="sym-1934715"></a>

## llvm::yaml::NullNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 182 · function

```
bool llvm::yaml::NullNode::classof(const Node * N)
```

AST · строки 182–182

```
182 Возвращает N->getType() == NK_Null
```

<a id="sym-1934716"></a>

## llvm::yaml::ScalarNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 191 · prototype

```
void llvm::yaml::ScalarNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934717"></a>

## llvm::yaml::ScalarNode::ScalarNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 194 · function

```
llvm::yaml::ScalarNode::ScalarNode(std::unique_ptr<Document> & D,StringRef Anchor,StringRef Tag,StringRef Val)
```

AST · строки 194–200

```
196 Инициализирует — : Node(NK_Scalar, D, Anchor, Tag), Value(Val)
197 Объявляет — SMLoc Start = SMLoc::getFromPointer(Val.begin());
198 Объявляет — SMLoc End = SMLoc::getFromPointer(Val.end());
199 Записывает в SourceRange значение SMRange(Start, End)
```

<a id="sym-1934718"></a>

## llvm::yaml::ScalarNode::getRawValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 205 · function

```
StringRef llvm::yaml::ScalarNode::getRawValue() const
```

AST · строки 205–205

```
205 Возвращает Value
```

<a id="sym-1934719"></a>

## llvm::yaml::ScalarNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 212 · prototype

```
StringRef llvm::yaml::ScalarNode::getValue(SmallVectorImpl<char> & Storage) const
```

Комментарий исходника

```
\brief Gets the value of this node as a StringRef.

\param Storage is used to store the content of the returned StringRef iff
it requires any modification from how it appeared in the source.
This happens with escaped characters and multi-line literals.
```

<a id="sym-1934720"></a>

## llvm::yaml::ScalarNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 214 · function

```
bool llvm::yaml::ScalarNode::classof(const Node * N)
```

AST · строки 214–216

```
215 Возвращает N->getType() == NK_Scalar
```

<a id="sym-1934721"></a>

## llvm::yaml::ScalarNode::unescapeDoubleQuoted

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 221 · prototype

```
StringRef llvm::yaml::ScalarNode::unescapeDoubleQuoted(StringRef UnquotedValue,StringRef::size_type Start,SmallVectorImpl<char> & Storage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934722"></a>

## llvm::yaml::BlockScalarNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 234 · prototype

```
void llvm::yaml::BlockScalarNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934723"></a>

## llvm::yaml::BlockScalarNode::BlockScalarNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 237 · function

```
llvm::yaml::BlockScalarNode::BlockScalarNode(std::unique_ptr<Document> & D,StringRef Anchor,StringRef Tag,StringRef Value,StringRef RawVal)
```

AST · строки 237–243

```
239 Инициализирует — : Node(NK_BlockScalar, D, Anchor, Tag), Value(Value)
240 Объявляет — SMLoc Start = SMLoc::getFromPointer(RawVal.begin());
241 Объявляет — SMLoc End = SMLoc::getFromPointer(RawVal.end());
242 Записывает в SourceRange значение SMRange(Start, End)
```

<a id="sym-1934724"></a>

## llvm::yaml::BlockScalarNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 246 · function

```
StringRef llvm::yaml::BlockScalarNode::getValue() const
```

AST · строки 246–246

```
246 Возвращает Value
```

<a id="sym-1934725"></a>

## llvm::yaml::BlockScalarNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 248 · function

```
bool llvm::yaml::BlockScalarNode::classof(const Node * N)
```

AST · строки 248–250

```
249 Возвращает N->getType() == NK_BlockScalar
```

<a id="sym-1934726"></a>

## llvm::yaml::KeyValueNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 264 · prototype

```
void llvm::yaml::KeyValueNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934727"></a>

## llvm::yaml::KeyValueNode::KeyValueNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 267 · function

```
llvm::yaml::KeyValueNode::KeyValueNode(std::unique_ptr<Document> & D)
```

AST · строки 267–269

```
268 Инициализирует — : Node(NK_KeyValue, D, StringRef(), StringRef()), Key(nullptr), Value(nullptr)
269 Пустое тело функции.
```

<a id="sym-1934728"></a>

## llvm::yaml::KeyValueNode::getKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 276 · prototype

```
Node * llvm::yaml::KeyValueNode::getKey()
```

Комментарий исходника

```
\brief Parse and return the key.

This may be called multiple times.

\returns The key, or nullptr if failed() == true.
```

<a id="sym-1934729"></a>

## llvm::yaml::KeyValueNode::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 283 · prototype

```
Node * llvm::yaml::KeyValueNode::getValue()
```

Комментарий исходника

```
\brief Parse and return the value.

This may be called multiple times.

\returns The value, or nullptr if failed() == true.
```

<a id="sym-1934730"></a>

## llvm::yaml::KeyValueNode::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 285 · function

```
void llvm::yaml::KeyValueNode::skip()
```

AST · строки 285–289

```
286 Вызывает getKey()->skip()
287 Если (Node *Val = getValue())
288   Вызывает Val->skip()
```

<a id="sym-1934731"></a>

## llvm::yaml::KeyValueNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 291 · function

```
bool llvm::yaml::KeyValueNode::classof(const Node * N)
```

AST · строки 291–293

```
292 Возвращает N->getType() == NK_KeyValue
```

<a id="sym-1934732"></a>

## llvm::yaml::basic_collection_iterator::basic_collection_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 314 · function

```
llvm::yaml::basic_collection_iterator::basic_collection_iterator()
```

AST · строки 314–314

```
314 Инициализирует — : Base(nullptr)
314 Пустое тело функции.
```

<a id="sym-1934733"></a>

## llvm::yaml::basic_collection_iterator::basic_collection_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 315 · function

```
llvm::yaml::basic_collection_iterator::basic_collection_iterator(BaseT * B)
```

AST · строки 315–315

```
315 Инициализирует — : Base(B)
315 Пустое тело функции.
```

<a id="sym-1934734"></a>

## llvm::yaml::basic_collection_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 317 · function

```
ValueT * llvm::yaml::basic_collection_iterator::operator ->() const
```

AST · строки 317–320

```
318 Вызывает assert(Base && Base->CurrentEntry && "Attempted to access end iterator!")
319 Возвращает Base->CurrentEntry
```

<a id="sym-1934735"></a>

## llvm::yaml::basic_collection_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 322 · function

```
ValueT & llvm::yaml::basic_collection_iterator::operator *() const
```

Границы Ctags · строки 322–326

```
323 Вызывает assert(Base && Base->CurrentEntry && "Attempted to dereference end iterator!")
325 Возвращает *Base->CurrentEntry
```

<a id="sym-1934736"></a>

## llvm::yaml::basic_collection_iterator::operator ValueT*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 328 · function

```
llvm::yaml::basic_collection_iterator::operator ValueT*() const
```

Границы Ctags · строки 328–331

```
329 Вызывает assert(Base && Base->CurrentEntry && "Attempted to access end iterator!")
330 Возвращает Base->CurrentEntry
```

<a id="sym-1934737"></a>

## llvm::yaml::basic_collection_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 333 · function

```
bool llvm::yaml::basic_collection_iterator::operator !=(const basic_collection_iterator & Other) const
```

AST · строки 333–338

```
334 Если (Base != Other.Base)
335   Возвращает true
336 Возвращает (Base && Other.Base) && Base->CurrentEntry != Other.Base->CurrentEntry
```

<a id="sym-1934738"></a>

## llvm::yaml::basic_collection_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 340 · function

```
basic_collection_iterator & llvm::yaml::basic_collection_iterator::operator ++()
```

Границы Ctags · строки 340–347

```
341 Вызывает assert(Base && "Attempted to advance iterator past end!")
342 Вызывает Base->increment()
344 Если (!Base->CurrentEntry)
345   Записывает в Base значение nullptr
346 Возвращает *this
```

<a id="sym-1934739"></a>

## llvm::yaml::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 355 · function

```
CollectionType::iterator llvm::yaml::begin(CollectionType & C)
```

AST · строки 355–361

```
356 Вызывает assert(C.IsAtBeginning && "You may only iterate over a collection once!")
357 Записывает в C.IsAtBeginning значение false
358 Объявляет — typename CollectionType::iterator ret(&C);
359 Операция — ++ret
360 Возвращает ret
```

<a id="sym-1934740"></a>

## llvm::yaml::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 363 · function

```
void llvm::yaml::skip(CollectionType & C)
```

AST · строки 363–370

```
365 Вызывает assert((C.IsAtBeginning || C.IsAtEnd) && "Cannot skip mid parse!")
366 Если (C.IsAtBeginning)
367   Цикл — for (typename CollectionType::iterator i = begin(C), e = C.end(); i != e; ++i)
369     Вызывает i->skip()
```

<a id="sym-1934741"></a>

## llvm::yaml::MappingNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 380 · prototype

```
void llvm::yaml::MappingNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934742"></a>

## llvm::yaml::MappingNode::MappingNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 389 · function

```
llvm::yaml::MappingNode::MappingNode(std::unique_ptr<Document> & D,StringRef Anchor,StringRef Tag,MappingType MT)
```

AST · строки 389–392

```
391 Инициализирует — : Node(NK_Mapping, D, Anchor, Tag), Type(MT), IsAtBeginning(true), IsAtEnd(false), CurrentEntry(nullptr)
392 Пустое тело функции.
```

<a id="sym-1934743"></a>

## llvm::yaml::MappingNode::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 399 · function

```
iterator llvm::yaml::MappingNode::begin()
```

Возвращает результат yaml::begin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает yaml::begin(*this)
```

<a id="sym-1934744"></a>

## llvm::yaml::MappingNode::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 401 · function

```
iterator llvm::yaml::MappingNode::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает iterator()
```

<a id="sym-1934745"></a>

## llvm::yaml::MappingNode::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 403 · function

```
void llvm::yaml::MappingNode::skip()
```

Передаёт управление yaml::skip с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 403–403

```
403 Вызывает yaml::skip(*this)
```

<a id="sym-1934746"></a>

## llvm::yaml::MappingNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 405 · function

```
bool llvm::yaml::MappingNode::classof(const Node * N)
```

AST · строки 405–407

```
406 Возвращает N->getType() == NK_Mapping
```

<a id="sym-1934747"></a>

## llvm::yaml::MappingNode::increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 415 · prototype

```
void llvm::yaml::MappingNode::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934748"></a>

## llvm::yaml::SequenceNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 427 · prototype

```
void llvm::yaml::SequenceNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934749"></a>

## llvm::yaml::SequenceNode::SequenceNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 443 · function

```
llvm::yaml::SequenceNode::SequenceNode(std::unique_ptr<Document> & D,StringRef Anchor,StringRef Tag,SequenceType ST)
```

AST · строки 443–448

```
445 Инициализирует — : Node(NK_Sequence, D, Anchor, Tag), SeqType(ST), IsAtBeginning(true), IsAtEnd(false), WasPreviousTokenFlowEntry(true), // Start with an imaginary ','. CurrentEntry(nullptr)
448 Пустое тело функции.
```

<a id="sym-1934750"></a>

## llvm::yaml::SequenceNode::increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 455 · prototype

```
void llvm::yaml::SequenceNode::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934751"></a>

## llvm::yaml::SequenceNode::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 457 · function

```
iterator llvm::yaml::SequenceNode::begin()
```

Возвращает результат yaml::begin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает yaml::begin(*this)
```

<a id="sym-1934752"></a>

## llvm::yaml::SequenceNode::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 459 · function

```
iterator llvm::yaml::SequenceNode::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает iterator()
```

<a id="sym-1934753"></a>

## llvm::yaml::SequenceNode::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 461 · function

```
void llvm::yaml::SequenceNode::skip()
```

Передаёт управление yaml::skip с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 461–461

```
461 Вызывает yaml::skip(*this)
```

<a id="sym-1934754"></a>

## llvm::yaml::SequenceNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 463 · function

```
bool llvm::yaml::SequenceNode::classof(const Node * N)
```

AST · строки 463–465

```
464 Возвращает N->getType() == NK_Sequence
```

<a id="sym-1934755"></a>

## llvm::yaml::AliasNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 480 · prototype

```
void llvm::yaml::AliasNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934756"></a>

## llvm::yaml::AliasNode::AliasNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 483 · function

```
llvm::yaml::AliasNode::AliasNode(std::unique_ptr<Document> & D,StringRef Val)
```

AST · строки 483–484

```
484 Инициализирует — : Node(NK_Alias, D, StringRef(), StringRef()), Name(Val)
484 Пустое тело функции.
```

<a id="sym-1934757"></a>

## llvm::yaml::AliasNode::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 486 · function

```
StringRef llvm::yaml::AliasNode::getName() const
```

AST · строки 486–486

```
486 Возвращает Name
```

<a id="sym-1934758"></a>

## llvm::yaml::AliasNode::getTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 487 · prototype

```
Node * llvm::yaml::AliasNode::getTarget()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934759"></a>

## llvm::yaml::AliasNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 489 · function

```
bool llvm::yaml::AliasNode::classof(const Node * N)
```

AST · строки 489–489

```
489 Возвращает N->getType() == NK_Alias
```

<a id="sym-1934760"></a>

## llvm::yaml::Document::parseBlockNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 500 · prototype

```
Node * llvm::yaml::Document::parseBlockNode()
```

Комментарий исходника

```
\brief Root for parsing a node. Returns a single node.
```

<a id="sym-1934761"></a>

## llvm::yaml::Document::Document

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 502 · prototype

```
llvm::yaml::Document::Document(Stream & ParentStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934762"></a>

## llvm::yaml::Document::skip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 506 · prototype

```
bool llvm::yaml::Document::skip()
```

Комментарий исходника

```
\brief Finish parsing the current document and return true if there are
more. Return false otherwise.
```

<a id="sym-1934763"></a>

## llvm::yaml::Document::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 509 · function

```
Node * llvm::yaml::Document::getRoot()
```

AST · строки 509–513

```
510 Если (Root)
511   Возвращает Root
512 Возвращает Root = parseBlockNode()
```

<a id="sym-1934764"></a>

## llvm::yaml::Document::getTagMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 515 · function

```
const std::map<StringRef,StringRef> & llvm::yaml::Document::getTagMap() const
```

Границы Ctags · строки 515–515

```
515 Возвращает TagMap
```

<a id="sym-1934765"></a>

## llvm::yaml::Document::peekNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 535 · prototype

```
Token & llvm::yaml::Document::peekNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934766"></a>

## llvm::yaml::Document::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 536 · prototype

```
Token llvm::yaml::Document::getNext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934767"></a>

## llvm::yaml::Document::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 537 · prototype

```
void llvm::yaml::Document::setError(const Twine & Message,Token & Location) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934768"></a>

## llvm::yaml::Document::failed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 538 · prototype

```
bool llvm::yaml::Document::failed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1934769"></a>

## llvm::yaml::Document::parseDirectives

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 541 · prototype

```
bool llvm::yaml::Document::parseDirectives()
```

Комментарий исходника

```
\brief Parse %BLAH directives and return true if any were encountered.
```

<a id="sym-1934770"></a>

## llvm::yaml::Document::parseYAMLDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 544 · prototype

```
void llvm::yaml::Document::parseYAMLDirective()
```

Комментарий исходника

```
\brief Parse %YAML
```

<a id="sym-1934771"></a>

## llvm::yaml::Document::parseTAGDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 547 · prototype

```
void llvm::yaml::Document::parseTAGDirective()
```

Комментарий исходника

```
\brief Parse %TAG
```

<a id="sym-1934772"></a>

## llvm::yaml::Document::expectToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 550 · prototype

```
bool llvm::yaml::Document::expectToken(int TK)
```

Комментарий исходника

```
\brief Consume the next token and error if it is not \a TK.
```

<a id="sym-1934773"></a>

## llvm::yaml::document_iterator::document_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 556 · function

```
llvm::yaml::document_iterator::document_iterator()
```

AST · строки 556–556

```
556 Инициализирует — : Doc(nullptr)
556 Пустое тело функции.
```

<a id="sym-1934774"></a>

## llvm::yaml::document_iterator::document_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 557 · function

```
llvm::yaml::document_iterator::document_iterator(std::unique_ptr<Document> & D)
```

AST · строки 557–557

```
557 Инициализирует — : Doc(&D)
557 Пустое тело функции.
```

<a id="sym-1934775"></a>

## llvm::yaml::document_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 559 · function

```
bool llvm::yaml::document_iterator::operator ==(const document_iterator & Other)
```

AST · строки 559–564

```
560 Если (isAtEnd() || Other.isAtEnd())
561   Возвращает isAtEnd() && Other.isAtEnd()
563 Возвращает Doc == Other.Doc
```

<a id="sym-1934776"></a>

## llvm::yaml::document_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 565 · function

```
bool llvm::yaml::document_iterator::operator !=(const document_iterator & Other)
```

AST · строки 565–565

```
565 Возвращает !(*this == Other)
```

<a id="sym-1934777"></a>

## llvm::yaml::document_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 567 · function

```
document_iterator llvm::yaml::document_iterator::operator ++()
```

AST · строки 567–576

```
568 Вызывает assert(Doc && "incrementing iterator past the end.")
569 Если (!(*Doc)->skip())
570   Вызывает Doc->reset(nullptr)
571 Иначе
572   Объявляет — Stream &S = (*Doc)->stream;
573   Вызывает Doc->reset(new Document(S))
575 Возвращает *this
```

<a id="sym-1934778"></a>

## llvm::yaml::document_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 578 · function

```
Document & llvm::yaml::document_iterator::operator *()
```

Границы Ctags · строки 578–578

```
578 Возвращает *Doc->get()
```

<a id="sym-1934779"></a>

## llvm::yaml::document_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 580 · function

```
std::unique_ptr<Document> & llvm::yaml::document_iterator::operator ->()
```

Границы Ctags · строки 580–580

```
580 Возвращает *Doc
```

<a id="sym-1934780"></a>

## llvm::yaml::document_iterator::isAtEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLParser.h, строка 583 · function

```
bool llvm::yaml::document_iterator::isAtEnd() const
```

AST · строки 583–583

```
583 Возвращает !Doc || !*Doc
```

<a id="sym-1934781"></a>

## llvm::yaml::has_ScalarEnumerationTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 206 · prototype

```
char llvm::yaml::has_ScalarEnumerationTraits::test(SameType<Signature_enumeration,& U::enumeration> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934782"></a>

## llvm::yaml::has_ScalarEnumerationTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 209 · prototype

```
double llvm::yaml::has_ScalarEnumerationTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934783"></a>

## llvm::yaml::has_ScalarBitSetTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 224 · prototype

```
char llvm::yaml::has_ScalarBitSetTraits::test(SameType<Signature_bitset,& U::bitset> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934784"></a>

## llvm::yaml::has_ScalarBitSetTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 227 · prototype

```
double llvm::yaml::has_ScalarBitSetTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934785"></a>

## llvm::yaml::has_ScalarTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 243 · prototype

```
char llvm::yaml::has_ScalarTraits::test(SameType<Signature_input,& U::input> *,SameType<Signature_output,& U::output> *,SameType<Signature_mustQuote,& U::mustQuote> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934786"></a>

## llvm::yaml::has_ScalarTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 248 · prototype

```
double llvm::yaml::has_ScalarTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934787"></a>

## llvm::yaml::has_BlockScalarTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 264 · prototype

```
char llvm::yaml::has_BlockScalarTraits::test(SameType<Signature_input,& U::input> *,SameType<Signature_output,& U::output> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934788"></a>

## llvm::yaml::has_BlockScalarTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 268 · prototype

```
double llvm::yaml::has_BlockScalarTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934789"></a>

## llvm::yaml::has_MappingTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 283 · prototype

```
char llvm::yaml::has_MappingTraits::test(SameType<Signature_mapping,& U::mapping> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934790"></a>

## llvm::yaml::has_MappingTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 286 · prototype

```
double llvm::yaml::has_MappingTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934791"></a>

## llvm::yaml::has_MappingValidateTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 299 · prototype

```
char llvm::yaml::has_MappingValidateTraits::test(SameType<Signature_validate,& U::validate> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934792"></a>

## llvm::yaml::has_MappingValidateTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 302 · prototype

```
double llvm::yaml::has_MappingValidateTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934793"></a>

## llvm::yaml::has_SequenceMethodTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 317 · prototype

```
char llvm::yaml::has_SequenceMethodTraits::test(SameType<Signature_size,& U::size> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934794"></a>

## llvm::yaml::has_SequenceMethodTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 320 · prototype

```
double llvm::yaml::has_SequenceMethodTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934795"></a>

## llvm::yaml::has_FlowTraits::f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 347 · prototype

```
char (&)[1] llvm::yaml::has_FlowTraits::f(SameType<bool Fallback::*,& C::flow> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934796"></a>

## llvm::yaml::has_FlowTraits::f

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 350 · prototype

```
char (&)[2] llvm::yaml::has_FlowTraits::f(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934797"></a>

## llvm::yaml::has_DocumentListTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 371 · prototype

```
char llvm::yaml::has_DocumentListTraits::test(SameType<Signature_size,& U::size> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934798"></a>

## llvm::yaml::has_DocumentListTraits::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 374 · prototype

```
double llvm::yaml::has_DocumentListTraits::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934799"></a>

## llvm::yaml::isNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 380 · function

```
bool llvm::yaml::isNumber(StringRef S)
```

AST · строки 380–407

```
381 Объявляет — static const char OctalChars[] = "01234567";
382 Если (S.startswith("0") && S.drop_front().find_first_not_of(OctalChars) == StringRef::npos)
384   Возвращает true
386 Если (S.startswith("0o") && S.drop_front(2).find_first_not_of(OctalChars) == StringRef::npos)
388   Возвращает true
390 Объявляет — static const char HexChars[] = "0123456789abcdefABCDEF";
391 Если (S.startswith("0x") && S.drop_front(2).find_first_not_of(HexChars) == StringRef::npos)
393   Возвращает true
395 Объявляет — static const char DecChars[] = "0123456789";
396 Если (S.find_first_not_of(DecChars) == StringRef::npos)
397   Возвращает true
399 Если (S.equals(".inf") || S.equals(".Inf") || S.equals(".INF"))
400   Возвращает true
402 Объявляет — Regex FloatMatcher("^(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?$");
403 Если (FloatMatcher.match(S))
404   Возвращает true
406 Возвращает false
```

<a id="sym-1934800"></a>

## llvm::yaml::isNumeric

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 409 · function

```
bool llvm::yaml::isNumeric(StringRef S)
```

AST · строки 409–420

```
410 Если ((S.front() == '-' || S.front() == '+') && isNumber(S.drop_front()))
411   Возвращает true
413 Если (isNumber(S))
414   Возвращает true
416 Если (S.equals(".nan") || S.equals(".NaN") || S.equals(".NAN"))
417   Возвращает true
419 Возвращает false
```

<a id="sym-1934801"></a>

## llvm::yaml::isNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 422 · function

```
bool llvm::yaml::isNull(StringRef S)
```

AST · строки 422–425

```
423 Возвращает S.equals("null") || S.equals("Null") || S.equals("NULL") || S.equals("~")
```

<a id="sym-1934802"></a>

## llvm::yaml::isBool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 427 · function

```
bool llvm::yaml::isBool(StringRef S)
```

AST · строки 427–430

```
428 Возвращает S.equals("true") || S.equals("True") || S.equals("TRUE") || S.equals("false") || S.equals("False") || S.equals("FALSE")
```

<a id="sym-1934803"></a>

## llvm::yaml::needsQuotes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 432 · function

```
bool llvm::yaml::needsQuotes(StringRef S)
```

AST · строки 432–454

```
433 Если (S.empty())
434   Возвращает true
435 Если (isspace(S.front()) || isspace(S.back()))
436   Возвращает true
437 Если (S.front() == ',')
438   Возвращает true
440 Объявляет — static const char ScalarSafeChars[] = "abcdefghijklmnopqrstuvwxyz" "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-/^., \t";
443 Если (S.find_first_not_of(ScalarSafeChars) != StringRef::npos)
444   Возвращает true
446 Если (isNull(S))
447   Возвращает true
448 Если (isBool(S))
449   Возвращает true
450 Если (isNumeric(S))
451   Возвращает true
453 Возвращает false
```

<a id="sym-1934804"></a>

## llvm::yaml::IO::IO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 480 · prototype

```
llvm::yaml::IO::IO(void * Ctxt=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934805"></a>

## llvm::yaml::IO::~IO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 481 · prototype

```
llvm::yaml::IO::~IO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934806"></a>

## llvm::yaml::IO::outputting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 483 · prototype

```
bool llvm::yaml::IO::outputting()
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934807"></a>

## llvm::yaml::IO::beginSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 485 · prototype

```
unsigned llvm::yaml::IO::beginSequence()
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934808"></a>

## llvm::yaml::IO::preflightElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 486 · prototype

```
bool llvm::yaml::IO::preflightElement(unsigned,void * &)
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934809"></a>

## llvm::yaml::IO::postflightElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 487 · prototype

```
void llvm::yaml::IO::postflightElement(void *)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934810"></a>

## llvm::yaml::IO::endSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 488 · prototype

```
void llvm::yaml::IO::endSequence()
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934811"></a>

## llvm::yaml::IO::canElideEmptySequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 489 · prototype

```
bool llvm::yaml::IO::canElideEmptySequence()
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934812"></a>

## llvm::yaml::IO::beginFlowSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 491 · prototype

```
unsigned llvm::yaml::IO::beginFlowSequence()
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934813"></a>

## llvm::yaml::IO::preflightFlowElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 492 · prototype

```
bool llvm::yaml::IO::preflightFlowElement(unsigned,void * &)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934814"></a>

## llvm::yaml::IO::postflightFlowElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 493 · prototype

```
void llvm::yaml::IO::postflightFlowElement(void *)
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934815"></a>

## llvm::yaml::IO::endFlowSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 494 · prototype

```
void llvm::yaml::IO::endFlowSequence()
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934816"></a>

## llvm::yaml::IO::mapTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 496 · prototype

```
bool llvm::yaml::IO::mapTag(StringRef Tag,bool Default=false)
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934817"></a>

## llvm::yaml::IO::beginMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 497 · prototype

```
void llvm::yaml::IO::beginMapping()
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934818"></a>

## llvm::yaml::IO::endMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 498 · prototype

```
void llvm::yaml::IO::endMapping()
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934819"></a>

## llvm::yaml::IO::preflightKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 499 · prototype

```
bool llvm::yaml::IO::preflightKey(const char *,bool,bool,bool &,void * &)
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934820"></a>

## llvm::yaml::IO::postflightKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 500 · prototype

```
void llvm::yaml::IO::postflightKey(void *)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934821"></a>

## llvm::yaml::IO::beginFlowMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 502 · prototype

```
void llvm::yaml::IO::beginFlowMapping()
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934822"></a>

## llvm::yaml::IO::endFlowMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 503 · prototype

```
void llvm::yaml::IO::endFlowMapping()
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934823"></a>

## llvm::yaml::IO::beginEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 505 · prototype

```
void llvm::yaml::IO::beginEnumScalar()
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934824"></a>

## llvm::yaml::IO::matchEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 506 · prototype

```
bool llvm::yaml::IO::matchEnumScalar(const char *,bool)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934825"></a>

## llvm::yaml::IO::matchEnumFallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 507 · prototype

```
bool llvm::yaml::IO::matchEnumFallback()
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934826"></a>

## llvm::yaml::IO::endEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 508 · prototype

```
void llvm::yaml::IO::endEnumScalar()
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934827"></a>

## llvm::yaml::IO::beginBitSetScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 510 · prototype

```
bool llvm::yaml::IO::beginBitSetScalar(bool &)
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934828"></a>

## llvm::yaml::IO::bitSetMatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 511 · prototype

```
bool llvm::yaml::IO::bitSetMatch(const char *,bool)
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934829"></a>

## llvm::yaml::IO::endBitSetScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 512 · prototype

```
void llvm::yaml::IO::endBitSetScalar()
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934830"></a>

## llvm::yaml::IO::scalarString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 514 · prototype

```
void llvm::yaml::IO::scalarString(StringRef &,bool)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934831"></a>

## llvm::yaml::IO::blockScalarString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 515 · prototype

```
void llvm::yaml::IO::blockScalarString(StringRef &)
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934832"></a>

## llvm::yaml::IO::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 517 · prototype

```
void llvm::yaml::IO::setError(const Twine &)
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1934833"></a>

## llvm::yaml::IO::enumCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 520 · function

```
void llvm::yaml::IO::enumCase(T & Val,const char * Str,const T ConstVal)
```

AST · строки 520–524

```
521 Если ( matchEnumScalar(Str, outputting() && Val == ConstVal) )
522   Записывает в Val значение ConstVal
```

<a id="sym-1934834"></a>

## llvm::yaml::IO::enumCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 528 · function

```
void llvm::yaml::IO::enumCase(T & Val,const char * Str,const uint32_t ConstVal)
```

AST · строки 528–532

```
529 Если ( matchEnumScalar(Str, outputting() && Val == static_cast<T>(ConstVal)) )
530   Записывает в Val значение ConstVal
```

<a id="sym-1934835"></a>

## llvm::yaml::IO::enumFallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 535 · function

```
void llvm::yaml::IO::enumFallback(T & Val)
```

AST · строки 535–542

```
536 Если ( matchEnumFallback() )
538   Объявляет — FBT Res = (uint64_t)Val;
539   Вызывает yamlize(*this, Res, true)
540   Записывает в Val значение (uint64_t)Res
```

<a id="sym-1934836"></a>

## llvm::yaml::IO::bitSetCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 545 · function

```
void llvm::yaml::IO::bitSetCase(T & Val,const char * Str,const T ConstVal)
```

AST · строки 545–549

```
546 Если ( bitSetMatch(Str, outputting() && (Val & ConstVal) == ConstVal) )
547   Записывает в Val значение Val | ConstVal
```

<a id="sym-1934837"></a>

## llvm::yaml::IO::bitSetCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 553 · function

```
void llvm::yaml::IO::bitSetCase(T & Val,const char * Str,const uint32_t ConstVal)
```

AST · строки 553–557

```
554 Если ( bitSetMatch(Str, outputting() && (Val & ConstVal) == ConstVal) )
555   Записывает в Val значение Val | ConstVal
```

<a id="sym-1934838"></a>

## llvm::yaml::IO::maskedBitSetCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 560 · function

```
void llvm::yaml::IO::maskedBitSetCase(T & Val,const char * Str,T ConstVal,T Mask)
```

AST · строки 560–563

```
561 Если (bitSetMatch(Str, outputting() && (Val & Mask) == ConstVal))
562   Записывает в Val значение Val | ConstVal
```

<a id="sym-1934839"></a>

## llvm::yaml::IO::maskedBitSetCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 566 · function

```
void llvm::yaml::IO::maskedBitSetCase(T & Val,const char * Str,uint32_t ConstVal,uint32_t Mask)
```

AST · строки 566–570

```
568 Если (bitSetMatch(Str, outputting() && (Val & Mask) == ConstVal))
569   Записывает в Val значение Val | ConstVal
```

<a id="sym-1934840"></a>

## llvm::yaml::IO::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 572 · prototype

```
void * llvm::yaml::IO::getContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934841"></a>

## llvm::yaml::IO::setContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 573 · prototype

```
void llvm::yaml::IO::setContext(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934842"></a>

## llvm::yaml::IO::mapRequired

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 576 · function

```
void llvm::yaml::IO::mapRequired(const char * Key,T & Val)
```

Передаёт управление this->processKey с аргументами Key, Val, true. Сам вызов записан как отдельная инструкция.

AST · строки 576–578

```
577 Вызывает this->processKey(Key, Val, true)
```

<a id="sym-1934843"></a>

## llvm::yaml::IO::mapOptional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 582 · function

```
std::enable_if<has_SequenceTraits<T>::value,void>::type llvm::yaml::IO::mapOptional(const char * Key,T & Val)
```

AST · строки 582–587

```
584 Если ( this->canElideEmptySequence() && !(Val.begin() != Val.end()) )
585   Завершает вызов без значения
586 Вызывает this->processKey(Key, Val, false)
```

<a id="sym-1934844"></a>

## llvm::yaml::IO::mapOptional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 590 · function

```
void llvm::yaml::IO::mapOptional(const char * Key,Optional<T> & Val)
```

AST · строки 590–592

```
591 Вызывает processKeyWithDefault(Key, Val, Optional<T>(), /*Required=*/false)
```

<a id="sym-1934845"></a>

## llvm::yaml::IO::mapOptional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 596 · function

```
std::enable_if<!has_SequenceTraits<T>::value,void>::type llvm::yaml::IO::mapOptional(const char * Key,T & Val)
```

Передаёт управление this->processKey с аргументами Key, Val, false. Сам вызов записан как отдельная инструкция.

AST · строки 596–598

```
597 Вызывает this->processKey(Key, Val, false)
```

<a id="sym-1934846"></a>

## llvm::yaml::IO::mapOptional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 601 · function

```
void llvm::yaml::IO::mapOptional(const char * Key,T & Val,const T & Default)
```

Передаёт управление this->processKeyWithDefault с аргументами Key, Val, Default, false. Сам вызов записан как отдельная инструкция.

AST · строки 601–603

```
602 Вызывает this->processKeyWithDefault(Key, Val, Default, false)
```

<a id="sym-1934847"></a>

## llvm::yaml::IO::processKeyWithDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 607 · function

```
void llvm::yaml::IO::processKeyWithDefault(const char * Key,Optional<T> & Val,const Optional<T> & DefaultValue,bool Required)
```

AST · строки 607–624

```
609 Вызывает assert(DefaultValue.hasValue() == false && "Optional<T> shouldn't have a value!")
611 Объявляет — void *SaveInfo;
612 Объявляет — bool UseDefault;
613 Объявляет — const bool sameAsDefault = outputting() && !Val.hasValue();
614 Если (!outputting() && !Val.hasValue())
615   Записывает в Val значение T()
616 Если (this->preflightKey(Key, Required, sameAsDefault, UseDefault, SaveInfo))
618   Вызывает yamlize(*this, Val.getValue(), Required)
619   Вызывает this->postflightKey(SaveInfo)
620 Иначе
621   Если (UseDefault)
622     Записывает в Val значение DefaultValue
```

<a id="sym-1934848"></a>

## llvm::yaml::IO::processKeyWithDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 627 · function

```
void llvm::yaml::IO::processKeyWithDefault(const char * Key,T & Val,const T & DefaultValue,bool Required)
```

AST · строки 627–641

```
629 Объявляет — void *SaveInfo;
630 Объявляет — bool UseDefault;
631 Объявляет — const bool sameAsDefault = outputting() && Val == DefaultValue;
632 Если ( this->preflightKey(Key, Required, sameAsDefault, UseDefault, SaveInfo) )
634   Вызывает yamlize(*this, Val, Required)
635   Вызывает this->postflightKey(SaveInfo)
637 Иначе
638   Если ( UseDefault )
639     Записывает в Val значение DefaultValue
```

<a id="sym-1934849"></a>

## llvm::yaml::IO::processKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 644 · function

```
void llvm::yaml::IO::processKey(const char * Key,T & Val,bool Required)
```

AST · строки 644–651

```
645 Объявляет — void *SaveInfo;
646 Объявляет — bool UseDefault;
647 Если ( this->preflightKey(Key, Required, false, UseDefault, SaveInfo) )
648   Вызывает yamlize(*this, Val, Required)
649   Вызывает this->postflightKey(SaveInfo)
```

<a id="sym-1934850"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 661 · function

```
std::enable_if<has_ScalarEnumerationTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Val,bool)
```

AST · строки 661–665

```
662 Вызывает io.beginEnumScalar()
663 Вызывает ScalarEnumerationTraits<T>::enumeration(io, Val)
664 Вызывает io.endEnumScalar()
```

<a id="sym-1934851"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 669 · function

```
std::enable_if<has_ScalarBitSetTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Val,bool)
```

AST · строки 669–677

```
670 Объявляет — bool DoClear;
671 Если ( io.beginBitSetScalar(DoClear) )
672   Если ( DoClear )
673     Записывает в Val значение static_cast<T>(0)
674   Вызывает ScalarBitSetTraits<T>::bitset(io, Val)
675   Вызывает io.endBitSetScalar()
```

<a id="sym-1934852"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 682 · function

```
std::enable_if<has_ScalarTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Val,bool)
```

AST · строки 682–698

```
683 Если ( io.outputting() )
684   Объявляет — std::string Storage;
685   Объявляет — llvm::raw_string_ostream Buffer(Storage);
686   Вызывает ScalarTraits<T>::output(Val, io.getContext(), Buffer)
687   Объявляет — StringRef Str = Buffer.str();
688   Вызывает io.scalarString(Str, ScalarTraits<T>::mustQuote(Str))
690 Иначе
691   Объявляет — StringRef Str;
692   Вызывает io.scalarString(Str, ScalarTraits<T>::mustQuote(Str))
693   Объявляет — StringRef Result = ScalarTraits<T>::input(Str, io.getContext(), Val);
694   Если ( !Result.empty() )
695     Вызывает io.setError(llvm::Twine(Result))
```

<a id="sym-1934853"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 702 · function

```
std::enable_if<has_BlockScalarTraits<T>::value,void>::type llvm::yaml::yamlize(IO & YamlIO,T & Val,bool)
```

AST · строки 702–717

```
703 Если (YamlIO.outputting())
704   Объявляет — std::string Storage;
705   Объявляет — llvm::raw_string_ostream Buffer(Storage);
706   Вызывает BlockScalarTraits<T>::output(Val, YamlIO.getContext(), Buffer)
707   Объявляет — StringRef Str = Buffer.str();
708   Вызывает YamlIO.blockScalarString(Str)
709 Иначе
710   Объявляет — StringRef Str;
711   Вызывает YamlIO.blockScalarString(Str)
712   Объявляет — StringRef Result = BlockScalarTraits<T>::input(Str, YamlIO.getContext(), Val);
714   Если (!Result.empty())
715     Вызывает YamlIO.setError(llvm::Twine(Result))
```

<a id="sym-1934854"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 721 · function

```
std::enable_if<validatedMappingTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Val,bool)
```

AST · строки 721–743

```
722 Если (has_FlowTraits<MappingTraits<T>>::value)
723   Вызывает io.beginFlowMapping()
724 Иначе
725   Вызывает io.beginMapping()
726 Если (io.outputting())
727   Объявляет — StringRef Err = MappingTraits<T>::validate(io, Val);
728   Если (!Err.empty())
729     Операция — llvm::errs() << Err << "\n"
730     Вызывает assert(Err.empty() && "invalid struct trying to be written as yaml")
733 Вызывает MappingTraits<T>::mapping(io, Val)
734 Если (!io.outputting())
735   Объявляет — StringRef Err = MappingTraits<T>::validate(io, Val);
736   Если (!Err.empty())
737     Вызывает io.setError(Err)
739 Если (has_FlowTraits<MappingTraits<T>>::value)
740   Вызывает io.endFlowMapping()
741 Иначе
742   Вызывает io.endMapping()
```

<a id="sym-1934855"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 747 · function

```
std::enable_if<unvalidatedMappingTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Val,bool)
```

AST · строки 747–757

```
748 Если (has_FlowTraits<MappingTraits<T>>::value)
749   Вызывает io.beginFlowMapping()
750   Вызывает MappingTraits<T>::mapping(io, Val)
751   Вызывает io.endFlowMapping()
752 Иначе
753   Вызывает io.beginMapping()
754   Вызывает MappingTraits<T>::mapping(io, Val)
755   Вызывает io.endMapping()
```

<a id="sym-1934856"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 761 · function

```
std::enable_if<missingTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Val,bool)
```

AST · строки 761–763

```
762 Объявляет — char missing_yaml_trait_for_type[sizeof(MissingTrait<T>)];
```

<a id="sym-1934857"></a>

## llvm::yaml::yamlize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 767 · function

```
std::enable_if<has_SequenceTraits<T>::value,void>::type llvm::yaml::yamlize(IO & io,T & Seq,bool)
```

AST · строки 767–792

```
768 Если ( has_FlowTraits< SequenceTraits<T> >::value )
769   Объявляет — unsigned incnt = io.beginFlowSequence();
770   Объявляет — unsigned count = io.outputting() ? SequenceTraits<T>::size(io, Seq) : incnt;
771   Цикл — for(unsigned i=0; i < count; ++i)
772     Объявляет — void *SaveInfo;
773     Если ( io.preflightFlowElement(i, SaveInfo) )
774       Вызывает yamlize(io, SequenceTraits<T>::element(io, Seq, i), true)
775       Вызывает io.postflightFlowElement(SaveInfo)
778   Вызывает io.endFlowSequence()
780 Иначе
781   Объявляет — unsigned incnt = io.beginSequence();
782   Объявляет — unsigned count = io.outputting() ? SequenceTraits<T>::size(io, Seq) : incnt;
783   Цикл — for(unsigned i=0; i < count; ++i)
784     Объявляет — void *SaveInfo;
785     Если ( io.preflightElement(i, SaveInfo) )
786       Вызывает yamlize(io, SequenceTraits<T>::element(io, Seq, i), true)
787       Вызывает io.postflightElement(SaveInfo)
790   Вызывает io.endSequence()
```

<a id="sym-1934858"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 797 · prototype

```
void llvm::yaml::ScalarTraits::output(const bool &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934859"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 798 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,bool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934860"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 799 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 799–799

```
799 Возвращает false
```

<a id="sym-1934861"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 804 · prototype

```
void llvm::yaml::ScalarTraits::output(const StringRef &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934862"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 805 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,StringRef &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934863"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 806 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef S)
```

Возвращает результат needsQuotes с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает needsQuotes(S)
```

<a id="sym-1934864"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 811 · prototype

```
void llvm::yaml::ScalarTraits::output(const std::string &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934865"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 812 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,std::string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934866"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 813 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef S)
```

Возвращает результат needsQuotes с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–813

```
813 Возвращает needsQuotes(S)
```

<a id="sym-1934867"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 818 · prototype

```
void llvm::yaml::ScalarTraits::output(const uint8_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934868"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 819 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,uint8_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934869"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 820 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 820–820

```
820 Возвращает false
```

<a id="sym-1934870"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 825 · prototype

```
void llvm::yaml::ScalarTraits::output(const uint16_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934871"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 826 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,uint16_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934872"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 827 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 827–827

```
827 Возвращает false
```

<a id="sym-1934873"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 832 · prototype

```
void llvm::yaml::ScalarTraits::output(const uint32_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934874"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 833 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,uint32_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934875"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 834 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 834–834

```
834 Возвращает false
```

<a id="sym-1934876"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 839 · prototype

```
void llvm::yaml::ScalarTraits::output(const uint64_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934877"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 840 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,uint64_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934878"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 841 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 841–841

```
841 Возвращает false
```

<a id="sym-1934879"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 846 · prototype

```
void llvm::yaml::ScalarTraits::output(const int8_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934880"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 847 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,int8_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934881"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 848 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 848–848

```
848 Возвращает false
```

<a id="sym-1934882"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 853 · prototype

```
void llvm::yaml::ScalarTraits::output(const int16_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934883"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 854 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,int16_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934884"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 855 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 855–855

```
855 Возвращает false
```

<a id="sym-1934885"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 860 · prototype

```
void llvm::yaml::ScalarTraits::output(const int32_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934886"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 861 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,int32_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934887"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 862 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 862–862

```
862 Возвращает false
```

<a id="sym-1934888"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 867 · prototype

```
void llvm::yaml::ScalarTraits::output(const int64_t &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934889"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 868 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,int64_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934890"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 869 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 869–869

```
869 Возвращает false
```

<a id="sym-1934891"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 874 · prototype

```
void llvm::yaml::ScalarTraits::output(const float &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934892"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 875 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,float &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934893"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 876 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 876–876

```
876 Возвращает false
```

<a id="sym-1934894"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 881 · prototype

```
void llvm::yaml::ScalarTraits::output(const double &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934895"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 882 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,double &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934896"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 883 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 883–883

```
883 Возвращает false
```

<a id="sym-1934897"></a>

## llvm::yaml::MappingNormalization::MappingNormalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 892 · function

```
llvm::yaml::MappingNormalization::MappingNormalization(IO & i_o,TFinal & Obj)
```

AST · строки 892–900

```
893 Инициализирует — : io(i_o), BufPtr(nullptr), Result(Obj)
894 Если ( io.outputting() )
895   Записывает в BufPtr значение new (&Buffer) TNorm(io, Obj)
897 Иначе
898   Записывает в BufPtr значение new (&Buffer) TNorm(io)
```

<a id="sym-1934898"></a>

## llvm::yaml::MappingNormalization::~MappingNormalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 902 · function

```
llvm::yaml::MappingNormalization::~MappingNormalization()
```

AST · строки 902–907

```
903 Если ( ! io.outputting() )
904   Записывает в Result значение BufPtr->denormalize(io)
906 Вызывает BufPtr->~TNorm()
```

<a id="sym-1934899"></a>

## llvm::yaml::MappingNormalization::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 909 · function

```
TNorm * llvm::yaml::MappingNormalization::operator ->()
```

AST · строки 909–909

```
909 Возвращает BufPtr
```

<a id="sym-1934900"></a>

## llvm::yaml::MappingNormalizationHeap::MappingNormalizationHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 926 · function

```
llvm::yaml::MappingNormalizationHeap::MappingNormalizationHeap(IO & i_o,TFinal & Obj)
```

AST · строки 926–934

```
927 Инициализирует — : io(i_o), BufPtr(NULL), Result(Obj)
928 Если ( io.outputting() )
929   Записывает в BufPtr значение new (&Buffer) TNorm(io, Obj)
931 Иначе
932   Записывает в BufPtr значение new TNorm(io)
```

<a id="sym-1934901"></a>

## llvm::yaml::MappingNormalizationHeap::~MappingNormalizationHeap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 936 · function

```
llvm::yaml::MappingNormalizationHeap::~MappingNormalizationHeap()
```

AST · строки 936–943

```
937 Если ( io.outputting() )
938   Вызывает BufPtr->~TNorm()
940 Иначе
941   Записывает в Result значение BufPtr->denormalize(io)
```

<a id="sym-1934902"></a>

## llvm::yaml::MappingNormalizationHeap::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 945 · function

```
TNorm * llvm::yaml::MappingNormalizationHeap::operator ->()
```

AST · строки 945–945

```
945 Возвращает BufPtr
```

<a id="sym-1934903"></a>

## llvm::yaml::Input::Input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 975 · prototype

```
llvm::yaml::Input::Input(StringRef InputContent,void * Ctxt=nullptr,SourceMgr::DiagHandlerTy DiagHandler=nullptr,void * DiagHandlerCtxt=nullptr)
```

Комментарий исходника

```
Construct a yaml Input object from a StringRef and optional
user-data. The DiagHandler can be specified to provide
alternative error reporting.
```

<a id="sym-1934904"></a>

## llvm::yaml::Input::error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 982 · prototype

```
std::error_code llvm::yaml::Input::error()
```

Комментарий исходника

```
Check if there was an syntax or semantic error during parsing.
```

<a id="sym-1934905"></a>

## llvm::yaml::Input::outputting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 985 · prototype

```
bool llvm::yaml::Input::outputting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934906"></a>

## llvm::yaml::Input::mapTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 986 · prototype

```
bool llvm::yaml::Input::mapTag(StringRef,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934907"></a>

## llvm::yaml::Input::beginMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 987 · prototype

```
void llvm::yaml::Input::beginMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934908"></a>

## llvm::yaml::Input::endMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 988 · prototype

```
void llvm::yaml::Input::endMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934909"></a>

## llvm::yaml::Input::preflightKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 989 · prototype

```
bool llvm::yaml::Input::preflightKey(const char *,bool,bool,bool &,void * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934910"></a>

## llvm::yaml::Input::postflightKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 990 · prototype

```
void llvm::yaml::Input::postflightKey(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934911"></a>

## llvm::yaml::Input::beginFlowMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 991 · prototype

```
void llvm::yaml::Input::beginFlowMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934912"></a>

## llvm::yaml::Input::endFlowMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 992 · prototype

```
void llvm::yaml::Input::endFlowMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934913"></a>

## llvm::yaml::Input::beginSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 993 · prototype

```
unsigned llvm::yaml::Input::beginSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934914"></a>

## llvm::yaml::Input::endSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 994 · prototype

```
void llvm::yaml::Input::endSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934915"></a>

## llvm::yaml::Input::preflightElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 995 · prototype

```
bool llvm::yaml::Input::preflightElement(unsigned index,void * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934916"></a>

## llvm::yaml::Input::postflightElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 996 · prototype

```
void llvm::yaml::Input::postflightElement(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934917"></a>

## llvm::yaml::Input::beginFlowSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 997 · prototype

```
unsigned llvm::yaml::Input::beginFlowSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934918"></a>

## llvm::yaml::Input::preflightFlowElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 998 · prototype

```
bool llvm::yaml::Input::preflightFlowElement(unsigned,void * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934919"></a>

## llvm::yaml::Input::postflightFlowElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 999 · prototype

```
void llvm::yaml::Input::postflightFlowElement(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934920"></a>

## llvm::yaml::Input::endFlowSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1000 · prototype

```
void llvm::yaml::Input::endFlowSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934921"></a>

## llvm::yaml::Input::beginEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1001 · prototype

```
void llvm::yaml::Input::beginEnumScalar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934922"></a>

## llvm::yaml::Input::matchEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1002 · prototype

```
bool llvm::yaml::Input::matchEnumScalar(const char *,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934923"></a>

## llvm::yaml::Input::matchEnumFallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1003 · prototype

```
bool llvm::yaml::Input::matchEnumFallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934924"></a>

## llvm::yaml::Input::endEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1004 · prototype

```
void llvm::yaml::Input::endEnumScalar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934925"></a>

## llvm::yaml::Input::beginBitSetScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1005 · prototype

```
bool llvm::yaml::Input::beginBitSetScalar(bool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934926"></a>

## llvm::yaml::Input::bitSetMatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1006 · prototype

```
bool llvm::yaml::Input::bitSetMatch(const char *,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934927"></a>

## llvm::yaml::Input::endBitSetScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1007 · prototype

```
void llvm::yaml::Input::endBitSetScalar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934928"></a>

## llvm::yaml::Input::scalarString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1008 · prototype

```
void llvm::yaml::Input::scalarString(StringRef &,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934929"></a>

## llvm::yaml::Input::blockScalarString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1009 · prototype

```
void llvm::yaml::Input::blockScalarString(StringRef &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934930"></a>

## llvm::yaml::Input::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1010 · prototype

```
void llvm::yaml::Input::setError(const Twine & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934931"></a>

## llvm::yaml::Input::canElideEmptySequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1011 · prototype

```
bool llvm::yaml::Input::canElideEmptySequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934932"></a>

## llvm::yaml::Input::HNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1014 · prototype

```
void llvm::yaml::Input::HNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934933"></a>

## llvm::yaml::Input::HNode::HNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1016 · function

```
llvm::yaml::Input::HNode::HNode(Node * n)
```

AST · строки 1016–1016

```
1016 Инициализирует — : _node(n)
1016 Пустое тело функции.
```

<a id="sym-1934934"></a>

## llvm::yaml::Input::HNode::~HNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1017 · function

```
llvm::yaml::Input::HNode::~HNode()
```

AST · строки 1017–1017

```
1017 Пустое тело функции.
```

<a id="sym-1934935"></a>

## llvm::yaml::Input::HNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1018 · function

```
bool llvm::yaml::Input::HNode::classof(const HNode *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1018–1018

```
1018 Возвращает true
```

<a id="sym-1934936"></a>

## llvm::yaml::Input::EmptyHNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1024 · prototype

```
void llvm::yaml::Input::EmptyHNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934937"></a>

## llvm::yaml::Input::EmptyHNode::EmptyHNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1026 · function

```
llvm::yaml::Input::EmptyHNode::EmptyHNode(Node * n)
```

AST · строки 1026–1026

```
1026 Инициализирует — : HNode(n)
1026 Пустое тело функции.
```

<a id="sym-1934938"></a>

## llvm::yaml::Input::EmptyHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1027 · function

```
bool llvm::yaml::Input::EmptyHNode::classof(const HNode * n)
```

Возвращает результат NullNode::classof с аргументами n->_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1029

```
1028 Возвращает NullNode::classof(n->_node)
```

<a id="sym-1934939"></a>

## llvm::yaml::Input::EmptyHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1030 · function

```
bool llvm::yaml::Input::EmptyHNode::classof(const EmptyHNode *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1030–1030

```
1030 Возвращает true
```

<a id="sym-1934940"></a>

## llvm::yaml::Input::ScalarHNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1034 · prototype

```
void llvm::yaml::Input::ScalarHNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934941"></a>

## llvm::yaml::Input::ScalarHNode::ScalarHNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1036 · function

```
llvm::yaml::Input::ScalarHNode::ScalarHNode(Node * n,StringRef s)
```

AST · строки 1036–1036

```
1036 Инициализирует — : HNode(n), _value(s)
1036 Пустое тело функции.
```

<a id="sym-1934942"></a>

## llvm::yaml::Input::ScalarHNode::value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1038 · function

```
StringRef llvm::yaml::Input::ScalarHNode::value() const
```

AST · строки 1038–1038

```
1038 Возвращает _value
```

<a id="sym-1934943"></a>

## llvm::yaml::Input::ScalarHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1040 · function

```
bool llvm::yaml::Input::ScalarHNode::classof(const HNode * n)
```

AST · строки 1040–1043

```
1041 Возвращает ScalarNode::classof(n->_node) || BlockScalarNode::classof(n->_node)
```

<a id="sym-1934944"></a>

## llvm::yaml::Input::ScalarHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1044 · function

```
bool llvm::yaml::Input::ScalarHNode::classof(const ScalarHNode *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1044–1044

```
1044 Возвращает true
```

<a id="sym-1934945"></a>

## llvm::yaml::Input::MapHNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1050 · prototype

```
void llvm::yaml::Input::MapHNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934946"></a>

## llvm::yaml::Input::MapHNode::MapHNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1053 · function

```
llvm::yaml::Input::MapHNode::MapHNode(Node * n)
```

AST · строки 1053–1053

```
1053 Инициализирует — : HNode(n)
1053 Пустое тело функции.
```

<a id="sym-1934947"></a>

## llvm::yaml::Input::MapHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1055 · function

```
bool llvm::yaml::Input::MapHNode::classof(const HNode * n)
```

Возвращает результат MappingNode::classof с аргументами n->_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1057

```
1056 Возвращает MappingNode::classof(n->_node)
```

<a id="sym-1934948"></a>

## llvm::yaml::Input::MapHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1058 · function

```
bool llvm::yaml::Input::MapHNode::classof(const MapHNode *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1058–1058

```
1058 Возвращает true
```

<a id="sym-1934949"></a>

## llvm::yaml::Input::MapHNode::isValidKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1062 · prototype

```
bool llvm::yaml::Input::MapHNode::isValidKey(StringRef key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934950"></a>

## llvm::yaml::Input::SequenceHNode::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1069 · prototype

```
void llvm::yaml::Input::SequenceHNode::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934951"></a>

## llvm::yaml::Input::SequenceHNode::SequenceHNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1072 · function

```
llvm::yaml::Input::SequenceHNode::SequenceHNode(Node * n)
```

AST · строки 1072–1072

```
1072 Инициализирует — : HNode(n)
1072 Пустое тело функции.
```

<a id="sym-1934952"></a>

## llvm::yaml::Input::SequenceHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1074 · function

```
bool llvm::yaml::Input::SequenceHNode::classof(const HNode * n)
```

Возвращает результат SequenceNode::classof с аргументами n->_node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1076

```
1075 Возвращает SequenceNode::classof(n->_node)
```

<a id="sym-1934953"></a>

## llvm::yaml::Input::SequenceHNode::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1077 · function

```
bool llvm::yaml::Input::SequenceHNode::classof(const SequenceHNode *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1077–1077

```
1077 Возвращает true
```

<a id="sym-1934954"></a>

## llvm::yaml::Input::createHNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1082 · prototype

```
std::unique_ptr<Input::HNode> llvm::yaml::Input::createHNodes(Node * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934955"></a>

## llvm::yaml::Input::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1083 · prototype

```
void llvm::yaml::Input::setError(HNode * hnode,const Twine & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934956"></a>

## llvm::yaml::Input::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1084 · prototype

```
void llvm::yaml::Input::setError(Node * node,const Twine & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934957"></a>

## llvm::yaml::Input::setCurrentDocument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1090 · prototype

```
bool llvm::yaml::Input::setCurrentDocument()
```

Комментарий исходника

```
These are only used by operator>>. They could be private
if those templated things could be made friends.
```

<a id="sym-1934958"></a>

## llvm::yaml::Input::nextDocument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1091 · prototype

```
bool llvm::yaml::Input::nextDocument()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934959"></a>

## llvm::yaml::Input::getCurrentNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1094 · prototype

```
const Node * llvm::yaml::Input::getCurrentNode() const
```

Комментарий исходника

```
Returns the current node that's being parsed by the YAML Parser.
```

<a id="sym-1934960"></a>

## llvm::yaml::Output::Output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1117 · prototype

```
llvm::yaml::Output::Output(llvm::raw_ostream &,void * Ctxt=nullptr,int WrapColumn=70)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934961"></a>

## llvm::yaml::Output::outputting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1120 · prototype

```
bool llvm::yaml::Output::outputting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934962"></a>

## llvm::yaml::Output::mapTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1121 · prototype

```
bool llvm::yaml::Output::mapTag(StringRef,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934963"></a>

## llvm::yaml::Output::beginMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1122 · prototype

```
void llvm::yaml::Output::beginMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934964"></a>

## llvm::yaml::Output::endMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1123 · prototype

```
void llvm::yaml::Output::endMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934965"></a>

## llvm::yaml::Output::preflightKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1124 · prototype

```
bool llvm::yaml::Output::preflightKey(const char * key,bool,bool,bool &,void * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934966"></a>

## llvm::yaml::Output::postflightKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1125 · prototype

```
void llvm::yaml::Output::postflightKey(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934967"></a>

## llvm::yaml::Output::beginFlowMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1126 · prototype

```
void llvm::yaml::Output::beginFlowMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934968"></a>

## llvm::yaml::Output::endFlowMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1127 · prototype

```
void llvm::yaml::Output::endFlowMapping()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934969"></a>

## llvm::yaml::Output::beginSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1128 · prototype

```
unsigned llvm::yaml::Output::beginSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934970"></a>

## llvm::yaml::Output::endSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1129 · prototype

```
void llvm::yaml::Output::endSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934971"></a>

## llvm::yaml::Output::preflightElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1130 · prototype

```
bool llvm::yaml::Output::preflightElement(unsigned,void * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934972"></a>

## llvm::yaml::Output::postflightElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1131 · prototype

```
void llvm::yaml::Output::postflightElement(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934973"></a>

## llvm::yaml::Output::beginFlowSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1132 · prototype

```
unsigned llvm::yaml::Output::beginFlowSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934974"></a>

## llvm::yaml::Output::preflightFlowElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1133 · prototype

```
bool llvm::yaml::Output::preflightFlowElement(unsigned,void * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934975"></a>

## llvm::yaml::Output::postflightFlowElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1134 · prototype

```
void llvm::yaml::Output::postflightFlowElement(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934976"></a>

## llvm::yaml::Output::endFlowSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1135 · prototype

```
void llvm::yaml::Output::endFlowSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934977"></a>

## llvm::yaml::Output::beginEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1136 · prototype

```
void llvm::yaml::Output::beginEnumScalar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934978"></a>

## llvm::yaml::Output::matchEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1137 · prototype

```
bool llvm::yaml::Output::matchEnumScalar(const char *,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934979"></a>

## llvm::yaml::Output::matchEnumFallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1138 · prototype

```
bool llvm::yaml::Output::matchEnumFallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934980"></a>

## llvm::yaml::Output::endEnumScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1139 · prototype

```
void llvm::yaml::Output::endEnumScalar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934981"></a>

## llvm::yaml::Output::beginBitSetScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1140 · prototype

```
bool llvm::yaml::Output::beginBitSetScalar(bool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934982"></a>

## llvm::yaml::Output::bitSetMatch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1141 · prototype

```
bool llvm::yaml::Output::bitSetMatch(const char *,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934983"></a>

## llvm::yaml::Output::endBitSetScalar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1142 · prototype

```
void llvm::yaml::Output::endBitSetScalar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934984"></a>

## llvm::yaml::Output::scalarString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1143 · prototype

```
void llvm::yaml::Output::scalarString(StringRef &,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934985"></a>

## llvm::yaml::Output::blockScalarString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1144 · prototype

```
void llvm::yaml::Output::blockScalarString(StringRef &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934986"></a>

## llvm::yaml::Output::setError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1145 · prototype

```
void llvm::yaml::Output::setError(const Twine & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934987"></a>

## llvm::yaml::Output::canElideEmptySequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1146 · prototype

```
bool llvm::yaml::Output::canElideEmptySequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934988"></a>

## llvm::yaml::Output::beginDocuments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1150 · prototype

```
void llvm::yaml::Output::beginDocuments()
```

Комментарий исходника

```
These are only used by operator<<. They could be private
if that templated operator could be made a friend.
```

<a id="sym-1934989"></a>

## llvm::yaml::Output::preflightDocument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1151 · prototype

```
bool llvm::yaml::Output::preflightDocument(unsigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934990"></a>

## llvm::yaml::Output::postflightDocument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1152 · prototype

```
void llvm::yaml::Output::postflightDocument()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934991"></a>

## llvm::yaml::Output::endDocuments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1153 · prototype

```
void llvm::yaml::Output::endDocuments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934992"></a>

## llvm::yaml::Output::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1156 · prototype

```
void llvm::yaml::Output::output(StringRef s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934993"></a>

## llvm::yaml::Output::outputUpToEndOfLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1157 · prototype

```
void llvm::yaml::Output::outputUpToEndOfLine(StringRef s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934994"></a>

## llvm::yaml::Output::newLineCheck

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1158 · prototype

```
void llvm::yaml::Output::newLineCheck()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934995"></a>

## llvm::yaml::Output::outputNewLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1159 · prototype

```
void llvm::yaml::Output::outputNewLine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1934996"></a>

## llvm::yaml::Output::paddedKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1160 · prototype

```
void llvm::yaml::Output::paddedKey(StringRef key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934997"></a>

## llvm::yaml::Output::flowKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1161 · prototype

```
void llvm::yaml::Output::flowKey(StringRef Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934998"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1223 · prototype

```
void llvm::yaml::ScalarTraits::output(const Hex8 &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1934999"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1224 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,Hex8 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935000"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1225 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1225–1225

```
1225 Возвращает false
```

