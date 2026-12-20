# Записи 1837001–1838000

[По модулям](README.md) · [Предыдущий том](symbols-1837.md) · [Следующий том](symbols-1839.md)

<a id="sym-1837001"></a>

## Variant::Variant

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 42 · function

```
Variant::Variant(ElementPtr parent,const string & name)
```

AST · строки 42–45

```
42 Инициализирует — : InterfaceElement(parent, CATEGORY, name)
44 Пустое тело функции.
```

<a id="sym-1837002"></a>

## Variant::~Variant

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 46 · function

```
Variant::~Variant()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1837003"></a>

## VariantSet::VariantSet

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 57 · function

```
VariantSet::VariantSet(ElementPtr parent,const string & name)
```

AST · строки 57–60

```
57 Инициализирует — : Element(parent, CATEGORY, name)
59 Пустое тело функции.
```

<a id="sym-1837004"></a>

## VariantSet::~VariantSet

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 61 · function

```
VariantSet::~VariantSet()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1837005"></a>

## VariantSet::addVariant

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 71 · function

```
VariantPtr VariantSet::addVariant(const string & name=EMPTY_STRING)
```

AST · строки 71–74

```
73 Возвращает addChild<Variant>(name)
```

<a id="sym-1837006"></a>

## VariantSet::getVariant

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 77 · function

```
VariantPtr VariantSet::getVariant(const string & name) const
```

AST · строки 77–80

```
79 Возвращает getChildOfType<Variant>(name)
```

<a id="sym-1837007"></a>

## VariantSet::getVariants

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 83 · function

```
vector<VariantPtr> VariantSet::getVariants() const
```

AST · строки 83–86

```
85 Возвращает getChildrenOfType<Variant>()
```

<a id="sym-1837008"></a>

## VariantSet::removeVariant

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 89 · function

```
void VariantSet::removeVariant(const string & name)
```

AST · строки 89–92

```
91 Вызывает removeChildOfType<Variant>(name)
```

<a id="sym-1837009"></a>

## VariantAssign::VariantAssign

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 107 · function

```
VariantAssign::VariantAssign(ElementPtr parent,const string & name)
```

AST · строки 107–110

```
107 Инициализирует — : Element(parent, CATEGORY, name)
109 Пустое тело функции.
```

<a id="sym-1837010"></a>

## VariantAssign::~VariantAssign

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 111 · function

```
VariantAssign::~VariantAssign()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1837011"></a>

## VariantAssign::setVariantSetString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 117 · function

```
void VariantAssign::setVariantSetString(const string & variantSet)
```

Передаёт управление setAttribute с аргументами VARIANT_SET_ATTRIBUTE, variantSet. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает setAttribute(VARIANT_SET_ATTRIBUTE, variantSet)
```

<a id="sym-1837012"></a>

## VariantAssign::hasVariantSetString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 123 · function

```
bool VariantAssign::hasVariantSetString() const
```

Возвращает результат hasAttribute с аргументами VARIANT_SET_ATTRIBUTE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает hasAttribute(VARIANT_SET_ATTRIBUTE)
```

<a id="sym-1837013"></a>

## VariantAssign::getVariantSetString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 129 · function

```
const string & VariantAssign::getVariantSetString() const
```

Возвращает результат getAttribute с аргументами VARIANT_SET_ATTRIBUTE. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–132

```
131 Возвращает getAttribute(VARIANT_SET_ATTRIBUTE)
```

<a id="sym-1837014"></a>

## VariantAssign::setVariantString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 139 · function

```
void VariantAssign::setVariantString(const string & variant)
```

Передаёт управление setAttribute с аргументами VARIANT_ATTRIBUTE, variant. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает setAttribute(VARIANT_ATTRIBUTE, variant)
```

<a id="sym-1837015"></a>

## VariantAssign::hasVariantString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 145 · function

```
bool VariantAssign::hasVariantString() const
```

Возвращает результат hasAttribute с аргументами VARIANT_ATTRIBUTE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает hasAttribute(VARIANT_ATTRIBUTE)
```

<a id="sym-1837016"></a>

## VariantAssign::getVariantString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXCore/Variant.h, строка 151 · function

```
const string & VariantAssign::getVariantString() const
```

Возвращает результат getAttribute с аргументами VARIANT_ATTRIBUTE. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–154

```
153 Возвращает getAttribute(VARIANT_ATTRIBUTE)
```

<a id="sym-1837017"></a>

## getEnviron

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Environ.h, строка 19 · prototype

```
MATERIALX_NAMESPACE_BEGIN MX_FORMAT_API string getEnviron(const string & name)
```

Комментарий исходника

```
Return the value of an environment variable by name
```

<a id="sym-1837018"></a>

## setEnviron

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Environ.h, строка 22 · prototype

```
MX_FORMAT_API bool setEnviron(const string & name,const string & value)
```

Комментарий исходника

```
Set an environment variable to a specified value
```

<a id="sym-1837019"></a>

## removeEnviron

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Environ.h, строка 25 · prototype

```
MX_FORMAT_API bool removeEnviron(const string & name)
```

Комментарий исходника

```
Remove an environment variable by name
```

<a id="sym-1837020"></a>

## FilePath::FilePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 48 · function

```
FilePath::FilePath()
```

AST · строки 48–51

```
48 Инициализирует — : _type(TypeRelative)
50 Пустое тело функции.
```

<a id="sym-1837021"></a>

## FilePath::~FilePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 52 · prototype

```
FilePath::~FilePath()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837022"></a>

## FilePath::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 54 · function

```
bool FilePath::operator ==(const FilePath & rhs) const
```

AST · строки 54–58

```
56 Возвращает _vec == rhs._vec && _type == rhs._type
```

<a id="sym-1837023"></a>

## FilePath::operator !=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 59 · function

```
bool FilePath::operator !=(const FilePath & rhs) const
```

AST · строки 59–62

```
61 Возвращает !(*this == rhs)
```

<a id="sym-1837024"></a>

## FilePath::FilePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 68 · function

```
FilePath::FilePath(const string & str)
```

Передаёт управление assign с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает assign(str)
```

<a id="sym-1837025"></a>

## FilePath::FilePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 74 · function

```
FilePath::FilePath(const char * str)
```

AST · строки 74–77

```
76 Вызывает assign(str ? string(str) : EMPTY_STRING)
```

<a id="sym-1837026"></a>

## FilePath::operator string

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 80 · function

```
FilePath::operator string() const
```

Возвращает результат asString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает asString()
```

<a id="sym-1837027"></a>

## FilePath::assign

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 86 · prototype

```
void FilePath::assign(const string & str)
```

Комментарий исходника

```
Assign a path from a standard string.
```

<a id="sym-1837028"></a>

## FilePath::asString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 89 · prototype

```
string FilePath::asString(Format format=FormatNative) const
```

Комментарий исходника

```
Return this path as a standard string with the given format.
```

<a id="sym-1837029"></a>

## FilePath::isEmpty

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 92 · function

```
bool FilePath::isEmpty() const
```

Возвращает результат _vec.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает _vec.empty()
```

<a id="sym-1837030"></a>

## FilePath::isAbsolute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 98 · function

```
bool FilePath::isAbsolute() const
```

Результат определяет оператор != для левого операнда _type и правого операнда TypeRelative.

AST · строки 98–101

```
100 Возвращает _type != TypeRelative
```

<a id="sym-1837031"></a>

## FilePath::getBaseName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 105 · function

```
const string & FilePath::getBaseName() const
```

Границы Ctags · строки 105–112

```
107 Если (isEmpty())
109   Возвращает EMPTY_STRING
111 Возвращает _vec[_vec.size() - 1]
```

<a id="sym-1837032"></a>

## FilePath::getParentPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 116 · function

```
FilePath FilePath::getParentPath() const
```

AST · строки 116–124

```
118 Объявляет — FilePath parent(*this);
119 Если (!parent.isEmpty())
121   Вызывает parent._vec.pop_back()
123 Возвращает parent
```

<a id="sym-1837033"></a>

## FilePath::getExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 127 · function

```
string FilePath::getExtension() const
```

AST · строки 127–132

```
129 Объявляет — const string& baseName = getBaseName();
130 Объявляет — size_t i = baseName.rfind('.');
131 Возвращает i != string::npos ? baseName.substr(i + 1) : EMPTY_STRING
```

<a id="sym-1837034"></a>

## FilePath::addExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 135 · function

```
void FilePath::addExtension(const string & ext)
```

AST · строки 135–138

```
137 Вызывает assign(asString() + "." + ext)
```

<a id="sym-1837035"></a>

## FilePath::removeExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 141 · function

```
void FilePath::removeExtension()
```

AST · строки 141–152

```
143 Если (!isEmpty())
145   Объявляет — string& baseName = _vec[_vec.size() - 1];
146   Объявляет — size_t i = baseName.rfind('.');
147   Если (i != string::npos)
149     Вызывает baseName.resize(i)
```

<a id="sym-1837036"></a>

## FilePath::operator /

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 156 · prototype

```
FilePath FilePath::operator /(const FilePath & rhs) const
```

Комментарий исходника

```
Concatenate two paths with a directory separator, returning the
combined path.
```

<a id="sym-1837037"></a>

## FilePath::size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 159 · function

```
size_t FilePath::size() const
```

Возвращает результат _vec.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает _vec.size()
```

<a id="sym-1837038"></a>

## FilePath::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 165 · function

```
string FilePath::operator [](size_t index)
```

Возвращает результат индексирования _vec значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _vec.

AST · строки 165–168

```
167 Возвращает _vec[index]
```

<a id="sym-1837039"></a>

## FilePath::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 171 · function

```
const string & FilePath::operator [](size_t index) const
```

Возвращает результат индексирования _vec значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _vec.

Границы Ctags · строки 171–174

```
173 Возвращает _vec[index]
```

<a id="sym-1837040"></a>

## FilePath::getNormalized

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 178 · prototype

```
FilePath FilePath::getNormalized() const
```

Комментарий исходника

```
Return a normalized version of the given path, collapsing current path and
parent path references so that 'a/./b' and 'c/../d/../a/b' become 'a/b'.
```

<a id="sym-1837041"></a>

## FilePath::exists

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 185 · prototype

```
bool FilePath::exists() const
```

Комментарий исходника

```
Return true if the given path exists on the file system.
```

<a id="sym-1837042"></a>

## FilePath::isDirectory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 188 · prototype

```
bool FilePath::isDirectory() const
```

Комментарий исходника

```
Return true if the given path is a directory on the file system.
```

<a id="sym-1837043"></a>

## FilePath::getFilesInDirectory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 191 · prototype

```
FilePathVec FilePath::getFilesInDirectory(const string & extension) const
```

Комментарий исходника

```
Return a vector of all files in the given directory with the given extension.
```

<a id="sym-1837044"></a>

## FilePath::getSubDirectories

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 194 · prototype

```
FilePathVec FilePath::getSubDirectories() const
```

Комментарий исходника

```
Return a vector of all directories at or beneath the given path.
```

<a id="sym-1837045"></a>

## FilePath::createDirectory

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 197 · prototype

```
void FilePath::createDirectory() const
```

Комментарий исходника

```
Create a directory on the file system at the given path.
```

<a id="sym-1837046"></a>

## FilePath::setCurrentPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 200 · prototype

```
bool FilePath::setCurrentPath()
```

Комментарий исходника

```
Set the current working directory of the file system.
```

<a id="sym-1837047"></a>

## FilePath::getCurrentPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 205 · prototype

```
FilePath FilePath::getCurrentPath()
```

Комментарий исходника

```
Return the current working directory of the file system.
```

<a id="sym-1837048"></a>

## FilePath::getModulePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 208 · prototype

```
FilePath FilePath::getModulePath()
```

Комментарий исходника

```
Return the directory containing the executable module.
```

<a id="sym-1837049"></a>

## FileSearchPath::FileSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 225 · prototype

```
FileSearchPath::FileSearchPath()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837050"></a>

## FileSearchPath::FileSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 232 · function

```
FileSearchPath::FileSearchPath(const string & searchPath,const string & sep=PATH_LIST_SEPARATOR)
```

AST · строки 232–241

```
234 Перебор — for (const string& path : splitString(searchPath, sep))
236   Если (!path.empty())
238     Вызывает append(FilePath(path))
```

<a id="sym-1837051"></a>

## FileSearchPath::asString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 244 · function

```
string FileSearchPath::asString(const string & sep=PATH_LIST_SEPARATOR) const
```

AST · строки 244–256

```
246 Объявляет — string str;
247 Цикл — for (size_t i = 0; i < _paths.size(); i++)
249   Обновляет str операцией += с _paths[i]
250   Если (i + 1 < _paths.size())
252     Обновляет str операцией += с sep
255 Возвращает str
```

<a id="sym-1837052"></a>

## FileSearchPath::append

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 259 · function

```
void FileSearchPath::append(const FilePath & path)
```

Передаёт управление _paths.push_back с аргументами path. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает _paths.push_back(path)
```

<a id="sym-1837053"></a>

## FileSearchPath::append

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 265 · function

```
void FileSearchPath::append(const FileSearchPath & searchPath)
```

AST · строки 265–271

```
267 Перебор — for (const FilePath& path : searchPath)
269   Вызывает _paths.push_back(path)
```

<a id="sym-1837054"></a>

## FileSearchPath::prepend

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 274 · function

```
void FileSearchPath::prepend(const FilePath & path)
```

AST · строки 274–277

```
276 Вызывает _paths.insert(_paths.begin(), path)
```

<a id="sym-1837055"></a>

## FileSearchPath::clear

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 280 · function

```
void FileSearchPath::clear()
```

Передаёт управление _paths.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает _paths.clear()
```

<a id="sym-1837056"></a>

## FileSearchPath::size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 286 · function

```
size_t FileSearchPath::size() const
```

Возвращает результат _paths.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает _paths.size()
```

<a id="sym-1837057"></a>

## FileSearchPath::isEmpty

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 292 · function

```
bool FileSearchPath::isEmpty() const
```

Возвращает результат _paths.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает _paths.empty()
```

<a id="sym-1837058"></a>

## FileSearchPath::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 298 · function

```
FilePath & FileSearchPath::operator [](size_t index)
```

Возвращает результат индексирования _paths значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _paths.

Границы Ctags · строки 298–301

```
300 Возвращает _paths[index]
```

<a id="sym-1837059"></a>

## FileSearchPath::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 304 · function

```
const FilePath & FileSearchPath::operator [](size_t index) const
```

Возвращает результат индексирования _paths значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _paths.

Границы Ctags · строки 304–307

```
306 Возвращает _paths[index]
```

<a id="sym-1837060"></a>

## FileSearchPath::find

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 313 · function

```
FilePath FileSearchPath::find(const FilePath & filename) const
```

AST · строки 313–331

```
315 Если (_paths.empty() || filename.isEmpty())
317   Возвращает filename
319 Если (!filename.isAbsolute())
321   Перебор — for (const FilePath& path : _paths)
323     Объявляет — FilePath combined = path / filename;
324     Если (combined.exists())
326       Возвращает combined
330 Возвращает filename
```

<a id="sym-1837061"></a>

## FileSearchPath::begin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 336 · function

```
Iterator FileSearchPath::begin()
```

Возвращает результат _paths.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает _paths.begin()
```

<a id="sym-1837062"></a>

## FileSearchPath::begin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 337 · function

```
ConstIterator FileSearchPath::begin() const
```

Возвращает результат _paths.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает _paths.begin()
```

<a id="sym-1837063"></a>

## FileSearchPath::end

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 339 · function

```
Iterator FileSearchPath::end()
```

Возвращает результат _paths.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает _paths.end()
```

<a id="sym-1837064"></a>

## FileSearchPath::end

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 340 · function

```
ConstIterator FileSearchPath::end() const
```

Возвращает результат _paths.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает _paths.end()
```

<a id="sym-1837065"></a>

## getEnvironmentPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/File.h, строка 349 · prototype

```
MX_FORMAT_API FileSearchPath getEnvironmentPath(const string & sep=PATH_LIST_SEPARATOR)
```

Комментарий исходника

```
Return a FileSearchPath object from search path environment variable.
```

<a id="sym-1837066"></a>

## readFile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 24 · prototype

```
MATERIALX_NAMESPACE_BEGIN MX_FORMAT_API string readFile(const FilePath & file)
```

Комментарий исходника

```
Read the given file and return a string containing its contents; if the read is not
successful, then the empty string is returned.
```

<a id="sym-1837067"></a>

## getSubdirectories

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 27 · prototype

```
MX_FORMAT_API void getSubdirectories(const FilePathVec & rootDirectories,const FileSearchPath & searchPath,FilePathVec & subDirectories)
```

Комментарий исходника

```
Get all subdirectories for a given set of directories and search paths
```

<a id="sym-1837068"></a>

## loadDocuments

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 30 · prototype

```
MX_FORMAT_API void loadDocuments(const FilePath & rootPath,const FileSearchPath & searchPath,const StringSet & skipFiles,const StringSet & includeFiles,vector<DocumentPtr> & documents,StringVec & documentsPaths,const XmlReadOptions * readOptions=nullptr,StringVec * errors=nullptr)
```

Комментарий исходника

```
Scans for all documents under a root path and returns documents which can be loaded
```

<a id="sym-1837069"></a>

## loadLibrary

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 40 · prototype

```
MX_FORMAT_API void loadLibrary(const FilePath & file,DocumentPtr doc,const FileSearchPath & searchPath=FileSearchPath (),const XmlReadOptions * readOptions=nullptr)
```

Комментарий исходника

```
Load a given MaterialX library into a document
```

<a id="sym-1837070"></a>

## loadLibraries

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 47 · prototype

```
MX_FORMAT_API StringSet loadLibraries(const FilePathVec & libraryFolders,const FileSearchPath & searchPath,DocumentPtr doc,const StringSet & excludeFiles=StringSet (),const XmlReadOptions * readOptions=nullptr)
```

Комментарий исходника

```
Load all MaterialX files within the given library folders into a document,
using the given search path to locate the folders on the file system.
```

<a id="sym-1837071"></a>

## flattenFilenames

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 58 · prototype

```
MX_FORMAT_API void flattenFilenames(DocumentPtr doc,const FileSearchPath & searchPath=FileSearchPath (),StringResolverPtr customResolver=nullptr)
```

Комментарий исходника

```
Flatten all filenames in the given document, applying string resolvers at the
scope of each element and removing all fileprefix attributes.
@param doc The document to modify.
@param searchPath An optional search path for relative to absolute path conversion.
@param customResolver An optional custom resolver to apply.
```

<a id="sym-1837072"></a>

## getSourceSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 61 · prototype

```
MX_FORMAT_API FileSearchPath getSourceSearchPath(ConstDocumentPtr doc)
```

Комментарий исходника

```
Return a file search path containing the parent folder of each source URI in the given document.
```

<a id="sym-1837073"></a>

## getDefaultDataSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/Util.h, строка 66 · prototype

```
MX_FORMAT_API FileSearchPath getDefaultDataSearchPath()
```

Комментарий исходника

```
Return a file search path to the default data library folder.
The module path and all parent paths are examined to until either there is
no parent or the library folder is found.
```

<a id="sym-1837074"></a>

## XmlReadOptions::XmlReadOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 37 · prototype

```
XmlReadOptions::XmlReadOptions()
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается XmlReadOptions(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837075"></a>

## XmlReadOptions::~XmlReadOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 38 · prototype

```
XmlReadOptions::~XmlReadOptions()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837076"></a>

## XmlWriteOptions::XmlWriteOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 66 · prototype

```
XmlWriteOptions::XmlWriteOptions()
```

Вхождение вызова · строки 66–66

```
66 В теле другой функции вызывается XmlWriteOptions(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837077"></a>

## XmlWriteOptions::~XmlWriteOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 67 · prototype

```
XmlWriteOptions::~XmlWriteOptions()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837078"></a>

## readFromXmlBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 108 · prototype

```
MX_FORMAT_API void readFromXmlBuffer(DocumentPtr doc,const char * buffer,FileSearchPath searchPath=FileSearchPath (),const XmlReadOptions * readOptions=nullptr)
```

Комментарий исходника

```
Read a Document as XML from the given character buffer.
@param doc The Document into which data is read.
@param buffer The character buffer from which data is read.
@param searchPath An optional sequence of file paths that will be applied
in order when searching for the given file and its includes.  This
argument can be supplied either as a FileSearchPath, or as a standard
string with paths separated by the PATH_SEPARATOR character.
@param readOptions An optional pointer to an XmlReadOptions object.
If provided, then the given options will affect the behavior of the
read function.  Defaults to a null pointer.
@throws ExceptionParseError if the document cannot be parsed.
```

<a id="sym-1837079"></a>

## readFromXmlStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 121 · prototype

```
MX_FORMAT_API void readFromXmlStream(DocumentPtr doc,std::istream & stream,FileSearchPath searchPath=FileSearchPath (),const XmlReadOptions * readOptions=nullptr)
```

Комментарий исходника

```
Read a Document as XML from the given input stream.
@param doc The Document into which data is read.
@param stream The input stream from which data is read.
@param searchPath An optional sequence of file paths that will be applied
in order when searching for the given file and its includes.  This
argument can be supplied either as a FileSearchPath, or as a standard
string with paths separated by the PATH_SEPARATOR character.
@param readOptions An optional pointer to an XmlReadOptions object.
If provided, then the given options will affect the behavior of the
read function.  Defaults to a null pointer.
@throws ExceptionParseError if the document cannot be parsed.
```

<a id="sym-1837080"></a>

## readFromXmlFile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 136 · prototype

```
MX_FORMAT_API void readFromXmlFile(DocumentPtr doc,FilePath filename,FileSearchPath searchPath=FileSearchPath (),const XmlReadOptions * readOptions=nullptr)
```

Комментарий исходника

```
Read a Document as XML from the given filename.
@param doc The Document into which data is read.
@param filename The filename from which data is read.  This argument can
be supplied either as a FilePath or a standard string.
@param searchPath An optional sequence of file paths that will be applied
in order when searching for the given file and its includes.  This
argument can be supplied either as a FileSearchPath, or as a standard
string with paths separated by the PATH_SEPARATOR character.
@param readOptions An optional pointer to an XmlReadOptions object.
If provided, then the given options will affect the behavior of the read
function.  Defaults to a null pointer.
@throws ExceptionParseError if the document cannot be parsed.
@throws ExceptionFileMissing if the file cannot be opened.
```

<a id="sym-1837081"></a>

## readFromXmlString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 152 · prototype

```
MX_FORMAT_API void readFromXmlString(DocumentPtr doc,const string & str,const FileSearchPath & searchPath=FileSearchPath (),const XmlReadOptions * readOptions=nullptr)
```

Комментарий исходника

```
Read a Document as XML from the given string.
@param doc The Document into which data is read.
@param str The string from which data is read.
@param searchPath An optional sequence of file paths that will be applied
in order when searching for the given file and its includes.  This
argument can be supplied either as a FileSearchPath, or as a standard
string with paths separated by the PATH_SEPARATOR character.
@param readOptions An optional pointer to an XmlReadOptions object.
If provided, then the given options will affect the behavior of the
read function.  Defaults to a null pointer.
@throws ExceptionParseError if the document cannot be parsed.
```

<a id="sym-1837082"></a>

## writeToXmlStream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 164 · prototype

```
MX_FORMAT_API void writeToXmlStream(DocumentPtr doc,std::ostream & stream,const XmlWriteOptions * writeOptions=nullptr)
```

Комментарий исходника

```
Write a Document as XML to the given output stream.
@param doc The Document to be written.
@param stream The output stream to which data is written
@param writeOptions An optional pointer to an XmlWriteOptions object.
If provided, then the given options will affect the behavior of the
write function.  Defaults to a null pointer.
```

<a id="sym-1837083"></a>

## writeToXmlFile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 173 · prototype

```
MX_FORMAT_API void writeToXmlFile(DocumentPtr doc,const FilePath & filename,const XmlWriteOptions * writeOptions=nullptr)
```

Комментарий исходника

```
Write a Document as XML to the given filename.
@param doc The Document to be written.
@param filename The filename to which data is written.  This argument can
be supplied either as a FilePath or a standard string.
@param writeOptions An optional pointer to an XmlWriteOptions object.
If provided, then the given options will affect the behavior of the
write function.  Defaults to a null pointer.
```

<a id="sym-1837084"></a>

## writeToXmlString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 181 · prototype

```
MX_FORMAT_API string writeToXmlString(DocumentPtr doc,const XmlWriteOptions * writeOptions=nullptr)
```

Комментарий исходника

```
Write a Document as XML to a new string, returned by value.
@param doc The Document to be written.
@param writeOptions An optional pointer to an XmlWriteOptions object.
If provided, then the given options will affect the behavior of the
write function.  Defaults to a null pointer.
@return The output string, returned by value
```

<a id="sym-1837085"></a>

## prependXInclude

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXFormat/XmlIo.h, строка 191 · prototype

```
MX_FORMAT_API void prependXInclude(DocumentPtr doc,const FilePath & filename)
```

Комментарий исходника

```
Add an XInclude reference to the top of a Document, creating a generic
element to hold the reference filename.
@param doc The Document to be modified.
@param filename The filename of the XInclude reference to be added.
```

<a id="sym-1837086"></a>

## EsslShaderGenerator::EsslShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 24 · prototype

```
EsslShaderGenerator::EsslShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837087"></a>

## EsslShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 31 · function

```
ShaderGeneratorPtr EsslShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 31–34

```
33 Возвращает std::make_shared<EsslShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837088"></a>

## EsslShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 37 · function

```
const string & EsslShaderGenerator::getTarget() const
```

Границы Ctags · строки 37–37

```
37 Возвращает TARGET
```

<a id="sym-1837089"></a>

## EsslShaderGenerator::getVersion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 40 · function

```
const string & EsslShaderGenerator::getVersion() const
```

Границы Ctags · строки 40–40

```
40 Возвращает VERSION
```

<a id="sym-1837090"></a>

## EsslShaderGenerator::getVertexDataPrefix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 42 · prototype

```
string EsslShaderGenerator::getVertexDataPrefix(const VariableBlock & vertexData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837091"></a>

## EsslShaderGenerator::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 49 · prototype

```
void EsslShaderGenerator::emitDirectives(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837092"></a>

## EsslShaderGenerator::emitUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 50 · prototype

```
void EsslShaderGenerator::emitUniforms(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837093"></a>

## EsslShaderGenerator::emitInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 51 · prototype

```
void EsslShaderGenerator::emitInputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837094"></a>

## EsslShaderGenerator::emitOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 52 · prototype

```
void EsslShaderGenerator::emitOutputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837095"></a>

## EsslShaderGenerator::getResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslShaderGenerator.h, строка 53 · prototype

```
HwResourceBindingContextPtr EsslShaderGenerator::getResourceBindingContext(GenContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837096"></a>

## EsslSyntax::EsslSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslSyntax.h, строка 20 · prototype

```
EsslSyntax::EsslSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается EsslSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837097"></a>

## EsslSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/EsslSyntax.h, строка 22 · function

```
SyntaxPtr EsslSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 22–22

```
22 Возвращает std::make_shared<EsslSyntax>(typeSystem)
```

<a id="sym-1837098"></a>

## GlslResourceBindingContext::GlslResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 26 · prototype

```
GlslResourceBindingContext::GlslResourceBindingContext(size_t uniformBindingLocation,size_t samplerBindingLocation)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается GlslResourceBindingContext(size_t uniformBindingLocation, size_t samplerBindingLocation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837099"></a>

## GlslResourceBindingContext::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 28 · function

```
GlslResourceBindingContextPtr GlslResourceBindingContext::create(size_t uniformBindingLocation=0,size_t samplerBindingLocation=0)
```

AST · строки 28–33

```
31 Возвращает std::make_shared<GlslResourceBindingContext>( uniformBindingLocation, samplerBindingLocation)
```

<a id="sym-1837100"></a>

## GlslResourceBindingContext::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 36 · prototype

```
void GlslResourceBindingContext::initialize()
```

Комментарий исходника

```
Initialize the context before generation starts.
```

<a id="sym-1837101"></a>

## GlslResourceBindingContext::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 39 · prototype

```
void GlslResourceBindingContext::emitDirectives(GenContext & context,ShaderStage & stage)
```

Комментарий исходника

```
Emit directives for stage
```

<a id="sym-1837102"></a>

## GlslResourceBindingContext::emitResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 42 · prototype

```
void GlslResourceBindingContext::emitResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage)
```

Комментарий исходника

```
Emit uniforms with binding information
```

<a id="sym-1837103"></a>

## GlslResourceBindingContext::emitStructuredResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 45 · prototype

```
void GlslResourceBindingContext::emitStructuredResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage,const std::string & structInstanceName,const std::string & arraySuffix)
```

Комментарий исходника

```
Emit structured uniforms with binding information and align members where possible
```

<a id="sym-1837104"></a>

## GlslResourceBindingContext::enableSeparateBindingLocations

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslResourceBindingContext.h, строка 50 · function

```
void GlslResourceBindingContext::enableSeparateBindingLocations(bool separateBindingLocation)
```

Выполняет присваивание _separateBindingLocation из separateBindingLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в _separateBindingLocation значение separateBindingLocation
```

<a id="sym-1837105"></a>

## GlslShaderGenerator::GlslShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 26 · prototype

```
GlslShaderGenerator::GlslShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837106"></a>

## GlslShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 33 · function

```
ShaderGeneratorPtr GlslShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 33–36

```
35 Возвращает std::make_shared<GlslShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837107"></a>

## GlslShaderGenerator::generate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 40 · prototype

```
ShaderPtr GlslShaderGenerator::generate(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Generate a shader starting from the given element, translating
the element and all dependencies upstream into shader code.
```

<a id="sym-1837108"></a>

## GlslShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 43 · function

```
const string & GlslShaderGenerator::getTarget() const
```

Границы Ctags · строки 43–43

```
43 Возвращает TARGET
```

<a id="sym-1837109"></a>

## GlslShaderGenerator::getVersion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 46 · function

```
const string & GlslShaderGenerator::getVersion() const
```

Границы Ctags · строки 46–46

```
46 Возвращает VERSION
```

<a id="sym-1837110"></a>

## GlslShaderGenerator::emitVariableDeclaration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 49 · prototype

```
void GlslShaderGenerator::emitVariableDeclaration(const ShaderPort * variable,const string & qualifier,GenContext & context,ShaderStage & stage,bool assignValue=true) const
```

Комментарий исходника

```
Emit a shader variable.
```

<a id="sym-1837111"></a>

## GlslShaderGenerator::getImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 54 · prototype

```
ShaderNodeImplPtr GlslShaderGenerator::getImplementation(const NodeDef & nodedef,GenContext & context) const
```

Комментарий исходника

```
Return a registered shader node implementation given an implementation element.
The element must be an Implementation or a NodeGraph acting as implementation.
```

<a id="sym-1837112"></a>

## GlslShaderGenerator::getVertexDataPrefix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 57 · prototype

```
string GlslShaderGenerator::getVertexDataPrefix(const VariableBlock & vertexData) const
```

Комментарий исходника

```
Determine the prefix of vertex data variables.
```

<a id="sym-1837113"></a>

## GlslShaderGenerator::emitVertexStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 67 · prototype

```
void GlslShaderGenerator::emitVertexStage(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837114"></a>

## GlslShaderGenerator::emitPixelStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 68 · prototype

```
void GlslShaderGenerator::emitPixelStage(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837115"></a>

## GlslShaderGenerator::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 70 · prototype

```
void GlslShaderGenerator::emitDirectives(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837116"></a>

## GlslShaderGenerator::emitConstants

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 71 · prototype

```
void GlslShaderGenerator::emitConstants(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837117"></a>

## GlslShaderGenerator::emitUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 72 · prototype

```
void GlslShaderGenerator::emitUniforms(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837118"></a>

## GlslShaderGenerator::emitLightData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 73 · prototype

```
void GlslShaderGenerator::emitLightData(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837119"></a>

## GlslShaderGenerator::emitInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 74 · prototype

```
void GlslShaderGenerator::emitInputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837120"></a>

## GlslShaderGenerator::emitOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 75 · prototype

```
void GlslShaderGenerator::emitOutputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837121"></a>

## GlslShaderGenerator::getResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 77 · prototype

```
HwResourceBindingContextPtr GlslShaderGenerator::getResourceBindingContext(GenContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837122"></a>

## GlslShaderGenerator::requiresLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 82 · prototype

```
bool GlslShaderGenerator::requiresLighting(const ShaderGraph & graph) const
```

Комментарий исходника

```
Logic to indicate whether code to support direct lighting should be emitted.
By default if the graph is classified as a shader, or BSDF node then lighting is assumed to be required.
Derived classes can override this logic.
```

<a id="sym-1837123"></a>

## GlslShaderGenerator::emitSpecularEnvironment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 85 · prototype

```
void GlslShaderGenerator::emitSpecularEnvironment(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit specular environment lookup code
```

<a id="sym-1837124"></a>

## GlslShaderGenerator::emitTransmissionRender

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 88 · prototype

```
void GlslShaderGenerator::emitTransmissionRender(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit transmission rendering code
```

<a id="sym-1837125"></a>

## GlslShaderGenerator::emitLightFunctionDefinitions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 91 · prototype

```
void GlslShaderGenerator::emitLightFunctionDefinitions(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit function definitions for lighting code
```

<a id="sym-1837126"></a>

## GlslShaderGenerator::toVec4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 93 · prototype

```
void GlslShaderGenerator::toVec4(TypeDesc type,string & variable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837127"></a>

## GlslShaderGenerator::toVec4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslShaderGenerator.h, строка 94 · function

```
void GlslShaderGenerator::toVec4(const TypeDesc * type,string & variable)
```

Передаёт управление toVec4 с аргументами *type, variable. Сам вызов записан как отдельная инструкция.

AST · строки 94–94

```
94 Вызывает toVec4(*type, variable)
```

<a id="sym-1837128"></a>

## GlslSyntax::GlslSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 22 · prototype

```
GlslSyntax::GlslSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается GlslSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837129"></a>

## GlslSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 24 · function

```
SyntaxPtr GlslSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 24–24

```
24 Возвращает std::make_shared<GlslSyntax>(typeSystem)
```

<a id="sym-1837130"></a>

## GlslSyntax::getInputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 26 · function

```
const string & GlslSyntax::getInputQualifier() const
```

Границы Ctags · строки 26–26

```
26 Возвращает INPUT_QUALIFIER
```

<a id="sym-1837131"></a>

## GlslSyntax::getOutputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 27 · function

```
const string & GlslSyntax::getOutputQualifier() const
```

Границы Ctags · строки 27–27

```
27 Возвращает OUTPUT_QUALIFIER
```

<a id="sym-1837132"></a>

## GlslSyntax::getConstantQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 28 · function

```
const string & GlslSyntax::getConstantQualifier() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CONSTANT_QUALIFIER
```

<a id="sym-1837133"></a>

## GlslSyntax::getUniformQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 29 · function

```
const string & GlslSyntax::getUniformQualifier() const
```

Границы Ctags · строки 29–29

```
29 Возвращает UNIFORM_QUALIFIER
```

<a id="sym-1837134"></a>

## GlslSyntax::getSourceFileExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 30 · function

```
const string & GlslSyntax::getSourceFileExtension() const
```

Границы Ctags · строки 30–30

```
30 Возвращает SOURCE_FILE_EXTENSION
```

<a id="sym-1837135"></a>

## GlslSyntax::typeSupported

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 32 · prototype

```
bool GlslSyntax::typeSupported(const TypeDesc * type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837136"></a>

## GlslSyntax::remapEnumeration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 36 · prototype

```
bool GlslSyntax::remapEnumeration(const string & value,TypeDesc type,const string & enumNames,std::pair<TypeDesc,ValuePtr> & result) const
```

Комментарий исходника

```
Given an input specification attempt to remap this to an enumeration which is accepted by
the shader generator. The enumeration may be converted to a different type than the input.
```

<a id="sym-1837137"></a>

## GlslSyntax::createStructSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 38 · prototype

```
StructTypeSyntaxPtr GlslSyntax::createStructSyntax(const string & structTypeName,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias,const string & typeDefinition) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837138"></a>

## GlslStructTypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/GlslSyntax.h, строка 60 · prototype

```
string GlslStructTypeSyntax::getValue(const Value & value,bool uniform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837139"></a>

## LightCompoundNodeGlsl::LightCompoundNodeGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightCompoundNodeGlsl.h, строка 23 · prototype

```
LightCompoundNodeGlsl::LightCompoundNodeGlsl()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается LightCompoundNodeGlsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837140"></a>

## LightCompoundNodeGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightCompoundNodeGlsl.h, строка 25 · prototype

```
ShaderNodeImplPtr LightCompoundNodeGlsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837141"></a>

## LightCompoundNodeGlsl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightCompoundNodeGlsl.h, строка 27 · prototype

```
void LightCompoundNodeGlsl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837142"></a>

## LightCompoundNodeGlsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightCompoundNodeGlsl.h, строка 29 · prototype

```
void LightCompoundNodeGlsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837143"></a>

## LightCompoundNodeGlsl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightCompoundNodeGlsl.h, строка 31 · prototype

```
void LightCompoundNodeGlsl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837144"></a>

## LightCompoundNodeGlsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightCompoundNodeGlsl.h, строка 33 · prototype

```
void LightCompoundNodeGlsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837145"></a>

## LightNodeGlsl::LightNodeGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightNodeGlsl.h, строка 17 · prototype

```
LightNodeGlsl::LightNodeGlsl()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается LightNodeGlsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837146"></a>

## LightNodeGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightNodeGlsl.h, строка 19 · prototype

```
ShaderNodeImplPtr LightNodeGlsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837147"></a>

## LightNodeGlsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightNodeGlsl.h, строка 21 · prototype

```
void LightNodeGlsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837148"></a>

## LightNodeGlsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightNodeGlsl.h, строка 23 · prototype

```
void LightNodeGlsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837149"></a>

## LightSamplerNodeGlsl::LightSamplerNodeGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightSamplerNodeGlsl.h, строка 17 · prototype

```
LightSamplerNodeGlsl::LightSamplerNodeGlsl()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается LightSamplerNodeGlsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837150"></a>

## LightSamplerNodeGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightSamplerNodeGlsl.h, строка 19 · prototype

```
ShaderNodeImplPtr LightSamplerNodeGlsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837151"></a>

## LightSamplerNodeGlsl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightSamplerNodeGlsl.h, строка 21 · prototype

```
void LightSamplerNodeGlsl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837152"></a>

## LightShaderNodeGlsl::LightShaderNodeGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightShaderNodeGlsl.h, строка 19 · prototype

```
LightShaderNodeGlsl::LightShaderNodeGlsl()
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается LightShaderNodeGlsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837153"></a>

## LightShaderNodeGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightShaderNodeGlsl.h, строка 21 · prototype

```
ShaderNodeImplPtr LightShaderNodeGlsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837154"></a>

## LightShaderNodeGlsl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightShaderNodeGlsl.h, строка 23 · prototype

```
void LightShaderNodeGlsl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837155"></a>

## LightShaderNodeGlsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightShaderNodeGlsl.h, строка 25 · prototype

```
void LightShaderNodeGlsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837156"></a>

## LightShaderNodeGlsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/LightShaderNodeGlsl.h, строка 27 · prototype

```
void LightShaderNodeGlsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837157"></a>

## NumLightsNodeGlsl::NumLightsNodeGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/NumLightsNodeGlsl.h, строка 17 · prototype

```
NumLightsNodeGlsl::NumLightsNodeGlsl()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается NumLightsNodeGlsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837158"></a>

## NumLightsNodeGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/NumLightsNodeGlsl.h, строка 19 · prototype

```
ShaderNodeImplPtr NumLightsNodeGlsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837159"></a>

## NumLightsNodeGlsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/NumLightsNodeGlsl.h, строка 21 · prototype

```
void NumLightsNodeGlsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837160"></a>

## NumLightsNodeGlsl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/NumLightsNodeGlsl.h, строка 23 · prototype

```
void NumLightsNodeGlsl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837161"></a>

## SurfaceNodeGlsl::SurfaceNodeGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/SurfaceNodeGlsl.h, строка 18 · prototype

```
SurfaceNodeGlsl::SurfaceNodeGlsl()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается SurfaceNodeGlsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837162"></a>

## SurfaceNodeGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/SurfaceNodeGlsl.h, строка 20 · prototype

```
ShaderNodeImplPtr SurfaceNodeGlsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837163"></a>

## SurfaceNodeGlsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/SurfaceNodeGlsl.h, строка 22 · prototype

```
void SurfaceNodeGlsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837164"></a>

## SurfaceNodeGlsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/SurfaceNodeGlsl.h, строка 24 · prototype

```
void SurfaceNodeGlsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837165"></a>

## SurfaceNodeGlsl::emitLightLoop

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/Nodes/SurfaceNodeGlsl.h, строка 26 · prototype

```
void SurfaceNodeGlsl::emitLightLoop(const ShaderNode & node,GenContext & context,ShaderStage & stage,const string & outColor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837166"></a>

## VkResourceBindingContext::VkResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkResourceBindingContext.h, строка 26 · prototype

```
VkResourceBindingContext::VkResourceBindingContext(size_t uniformBindingLocation)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается VkResourceBindingContext(size_t uniformBindingLocation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837167"></a>

## VkResourceBindingContext::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkResourceBindingContext.h, строка 28 · function

```
VkResourceBindingContextPtr VkResourceBindingContext::create(size_t uniformBindingLocation=0)
```

AST · строки 28–31

```
30 Возвращает std::make_shared<VkResourceBindingContext>(uniformBindingLocation)
```

<a id="sym-1837168"></a>

## VkResourceBindingContext::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkResourceBindingContext.h, строка 34 · prototype

```
void VkResourceBindingContext::initialize()
```

Комментарий исходника

```
Initialize the context before generation starts.
```

<a id="sym-1837169"></a>

## VkResourceBindingContext::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkResourceBindingContext.h, строка 37 · prototype

```
void VkResourceBindingContext::emitDirectives(GenContext & context,ShaderStage & stage)
```

Комментарий исходника

```
Emit directives for stage
```

<a id="sym-1837170"></a>

## VkResourceBindingContext::emitResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkResourceBindingContext.h, строка 40 · prototype

```
void VkResourceBindingContext::emitResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage)
```

Комментарий исходника

```
Emit uniforms with binding information
```

<a id="sym-1837171"></a>

## VkResourceBindingContext::emitStructuredResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkResourceBindingContext.h, строка 43 · prototype

```
void VkResourceBindingContext::emitStructuredResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage,const std::string & structInstanceName,const std::string & arraySuffix)
```

Комментарий исходника

```
Emit structured uniforms with binding information and align members where possible
```

<a id="sym-1837172"></a>

## VkShaderGenerator::VkShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 25 · prototype

```
VkShaderGenerator::VkShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837173"></a>

## VkShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 32 · function

```
ShaderGeneratorPtr VkShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 32–35

```
34 Возвращает std::make_shared<VkShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837174"></a>

## VkShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 38 · function

```
const string & VkShaderGenerator::getTarget() const
```

Границы Ctags · строки 38–38

```
38 Возвращает TARGET
```

<a id="sym-1837175"></a>

## VkShaderGenerator::getVersion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 41 · function

```
const string & VkShaderGenerator::getVersion() const
```

Границы Ctags · строки 41–41

```
41 Возвращает VERSION
```

<a id="sym-1837176"></a>

## VkShaderGenerator::getVertexDataPrefix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 43 · prototype

```
string VkShaderGenerator::getVertexDataPrefix(const VariableBlock & vertexData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837177"></a>

## VkShaderGenerator::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 50 · prototype

```
void VkShaderGenerator::emitDirectives(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit directives for stage
```

<a id="sym-1837178"></a>

## VkShaderGenerator::emitInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 52 · prototype

```
void VkShaderGenerator::emitInputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837179"></a>

## VkShaderGenerator::emitOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 54 · prototype

```
void VkShaderGenerator::emitOutputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837180"></a>

## VkShaderGenerator::getResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkShaderGenerator.h, строка 57 · prototype

```
HwResourceBindingContextPtr VkShaderGenerator::getResourceBindingContext(GenContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837181"></a>

## VkSyntax::VkSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkSyntax.h, строка 20 · prototype

```
VkSyntax::VkSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается VkSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837182"></a>

## VkSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkSyntax.h, строка 22 · function

```
SyntaxPtr VkSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 22–22

```
22 Возвращает std::make_shared<VkSyntax>(typeSystem)
```

<a id="sym-1837183"></a>

## VkSyntax::getInputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/VkSyntax.h, строка 24 · function

```
const string & VkSyntax::getInputQualifier() const
```

Границы Ctags · строки 24–24

```
24 Возвращает INPUT_QUALIFIER
```

<a id="sym-1837184"></a>

## WgslResourceBindingContext::WgslResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslResourceBindingContext.h, строка 26 · prototype

```
WgslResourceBindingContext::WgslResourceBindingContext(size_t uniformBindingLocation)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается WgslResourceBindingContext(size_t uniformBindingLocation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837185"></a>

## WgslResourceBindingContext::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslResourceBindingContext.h, строка 28 · function

```
WgslResourceBindingContextPtr WgslResourceBindingContext::create(size_t uniformBindingLocation=0)
```

AST · строки 28–31

```
30 Возвращает std::make_shared<WgslResourceBindingContext>(uniformBindingLocation)
```

<a id="sym-1837186"></a>

## WgslResourceBindingContext::emitResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslResourceBindingContext.h, строка 34 · prototype

```
void WgslResourceBindingContext::emitResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage)
```

Комментарий исходника

```
Emit uniforms with binding information
```

<a id="sym-1837187"></a>

## WgslShaderGenerator::WgslShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslShaderGenerator.h, строка 26 · prototype

```
WgslShaderGenerator::WgslShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837188"></a>

## WgslShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslShaderGenerator.h, строка 33 · function

```
ShaderGeneratorPtr WgslShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 33–36

```
35 Возвращает std::make_shared<WgslShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837189"></a>

## WgslShaderGenerator::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslShaderGenerator.h, строка 38 · prototype

```
void WgslShaderGenerator::emitDirectives(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837190"></a>

## WgslShaderGenerator::getLightDataTypevarString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslShaderGenerator.h, строка 40 · function

```
const string & WgslShaderGenerator::getLightDataTypevarString() const
```

Границы Ctags · строки 40–40

```
40 Возвращает LIGHTDATA_TYPEVAR_STRING
```

<a id="sym-1837191"></a>

## WgslShaderGenerator::emitFunctionDefinitionParameter

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslShaderGenerator.h, строка 42 · prototype

```
void WgslShaderGenerator::emitFunctionDefinitionParameter(const ShaderPort * shaderPort,bool isOutput,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837192"></a>

## WgslShaderGenerator::emitInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslShaderGenerator.h, строка 44 · prototype

```
void WgslShaderGenerator::emitInput(const ShaderInput * input,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837193"></a>

## WgslSyntax::WgslSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslSyntax.h, строка 20 · prototype

```
WgslSyntax::WgslSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается WgslSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837194"></a>

## WgslSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenGlsl/WgslSyntax.h, строка 22 · function

```
SyntaxPtr WgslSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 22–22

```
22 Возвращает std::make_shared<WgslSyntax>(typeSystem)
```

<a id="sym-1837195"></a>

## GenMdlOptions::GenMdlOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 34 · function

```
GenMdlOptions::GenMdlOptions()
```

AST · строки 34–35

```
34 Инициализирует — : targetVersion(MdlVersion::MDL_LATEST)
35 Пустое тело функции.
```

<a id="sym-1837196"></a>

## MdlShaderGenerator::MdlShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 58 · prototype

```
MdlShaderGenerator::MdlShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837197"></a>

## MdlShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 65 · function

```
ShaderGeneratorPtr MdlShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 65–68

```
67 Возвращает std::make_shared<MdlShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837198"></a>

## MdlShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 71 · function

```
const string & MdlShaderGenerator::getTarget() const
```

Границы Ctags · строки 71–71

```
71 Возвращает TARGET
```

<a id="sym-1837199"></a>

## MdlShaderGenerator::generate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 75 · prototype

```
ShaderPtr MdlShaderGenerator::generate(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Generate a shader starting from the given element, translating
the element and all dependencies upstream into shader code.
```

<a id="sym-1837200"></a>

## MdlShaderGenerator::getImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 79 · prototype

```
ShaderNodeImplPtr MdlShaderGenerator::getImplementation(const NodeDef & nodedef,GenContext & context) const
```

Комментарий исходника

```
Return a registered shader node implementation given an implementation element.
The element must be an Implementation or a NodeGraph acting as implementation.
```

<a id="sym-1837201"></a>

## MdlShaderGenerator::getUpstreamResult

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 82 · prototype

```
string MdlShaderGenerator::getUpstreamResult(const ShaderInput * input,GenContext & context) const
```

Комментарий исходника

```
Return the result of an upstream connection or value for an input.
```

<a id="sym-1837202"></a>

## MdlShaderGenerator::getMdlVersion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 92 · prototype

```
GenMdlOptions::MdlVersion MdlShaderGenerator::getMdlVersion(GenContext & context) const
```

Комментарий исходника

```
Get the selected MDL target language version number from the context option.
If not set, the latest version supported by GenMdl is returned.
```

<a id="sym-1837203"></a>

## MdlShaderGenerator::emitMdlVersionNumber

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 95 · prototype

```
void MdlShaderGenerator::emitMdlVersionNumber(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add the MDL file header containing the version number of the generated module.
```

<a id="sym-1837204"></a>

## MdlShaderGenerator::emitMdlVersionFilenameSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 98 · prototype

```
void MdlShaderGenerator::emitMdlVersionFilenameSuffix(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add the version number suffix appended to MDL modules that use versions.
```

<a id="sym-1837205"></a>

## MdlShaderGenerator::getMdlVersionFilenameSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 101 · prototype

```
const string & MdlShaderGenerator::getMdlVersionFilenameSuffix(GenContext & context) const
```

Комментарий исходника

```
Get the version number suffix appended to MDL modules that use versions.
```

<a id="sym-1837206"></a>

## MdlShaderGenerator::emitTypeDefinitions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 104 · prototype

```
void MdlShaderGenerator::emitTypeDefinitions(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit type definitions for all data types that need them.
```

<a id="sym-1837207"></a>

## MdlShaderGenerator::createShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 108 · prototype

```
ShaderPtr MdlShaderGenerator::createShader(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Create and initialize a new MDL shader for shader generation.
```

<a id="sym-1837208"></a>

## MdlShaderGenerator::emitShaderInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlShaderGenerator.h, строка 111 · prototype

```
void MdlShaderGenerator::emitShaderInputs(const VariableBlock & inputs,ShaderStage & stage) const
```

Комментарий исходника

```
Emit a block of shader inputs.
```

<a id="sym-1837209"></a>

## MdlSyntax::MdlSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 28 · prototype

```
MdlSyntax::MdlSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается MdlSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837210"></a>

## MdlSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 30 · function

```
SyntaxPtr MdlSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 30–30

```
30 Возвращает std::make_shared<MdlSyntax>(typeSystem)
```

<a id="sym-1837211"></a>

## MdlSyntax::createStructSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 32 · prototype

```
StructTypeSyntaxPtr MdlSyntax::createStructSyntax(const string & structTypeName,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias,const string & typeDefinition) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837212"></a>

## MdlSyntax::getConstantQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 36 · function

```
const string & MdlSyntax::getConstantQualifier() const
```

Границы Ctags · строки 36–36

```
36 Возвращает CONST_QUALIFIER
```

<a id="sym-1837213"></a>

## MdlSyntax::getUniformQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 37 · function

```
const string & MdlSyntax::getUniformQualifier() const
```

Границы Ctags · строки 37–37

```
37 Возвращает UNIFORM_QUALIFIER
```

<a id="sym-1837214"></a>

## MdlSyntax::getSourceFileExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 38 · function

```
const string & MdlSyntax::getSourceFileExtension() const
```

Границы Ctags · строки 38–38

```
38 Возвращает SOURCE_FILE_EXTENSION
```

<a id="sym-1837215"></a>

## MdlSyntax::getArrayTypeSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 41 · prototype

```
string MdlSyntax::getArrayTypeSuffix(TypeDesc type,const Value & value) const
```

Комментарий исходника

```
Override to return array type suffix.
```

<a id="sym-1837216"></a>

## MdlSyntax::getArrayVariableSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 44 · function

```
string MdlSyntax::getArrayVariableSuffix(TypeDesc,const Value &) const
```

AST · строки 44–44

```
44 Возвращает EMPTY_STRING
```

<a id="sym-1837217"></a>

## MdlSyntax::getEnumeratedType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 64 · prototype

```
TypeDesc MdlSyntax::getEnumeratedType(const string & value) const
```

Комментарий исходника

```
Get an type description for an enumeration based on member value
```

<a id="sym-1837218"></a>

## MdlSyntax::remapEnumeration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 68 · prototype

```
bool MdlSyntax::remapEnumeration(const string & value,TypeDesc type,const string & enumNames,std::pair<TypeDesc,ValuePtr> & result) const
```

Комментарий исходника

```
Given an input specification attempt to remap this to an enumeration which is accepted by
the shader generator. The enumeration may be converted to a different type than the input.
```

<a id="sym-1837219"></a>

## MdlSyntax::makeValidName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 71 · prototype

```
void MdlSyntax::makeValidName(string & name) const
```

Комментарий исходника

```
Modify the given name string to remove any invalid characters or tokens.
```

<a id="sym-1837220"></a>

## MdlSyntax::modifyPortName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 74 · prototype

```
string MdlSyntax::modifyPortName(const string & word) const
```

Комментарий исходника

```
To avoid collisions with reserved names in MDL, input and output names are prefixed.
```

<a id="sym-1837221"></a>

## MdlSyntax::replaceSourceCodeMarkers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 78 · prototype

```
string MdlSyntax::replaceSourceCodeMarkers(const string & nodeName,const string & soureCode,std::function<string (const string &)> lambda) const
```

Комментарий исходника

```
Replaces all markers in a source code string indicated by {{...}}.
The replacement is defined by a callback function.
```

<a id="sym-1837222"></a>

## MdlSyntax::getMdlVersionSuffixMarker

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 81 · prototype

```
const string & MdlSyntax::getMdlVersionSuffixMarker() const
```

Комментарий исходника

```
Get the MDL language versing marker: {{MDL_VERSION_SUFFIX}}.
```

<a id="sym-1837223"></a>

## MdlStructTypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/MdlSyntax.h, строка 91 · prototype

```
string MdlStructTypeSyntax::getValue(const Value & value,bool uniform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837224"></a>

## ClosureCompoundNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureCompoundNodeMdl.h, строка 18 · prototype

```
ShaderNodeImplPtr ClosureCompoundNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837225"></a>

## ClosureCompoundNodeMdl::addClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureCompoundNodeMdl.h, строка 20 · prototype

```
void ClosureCompoundNodeMdl::addClassification(ShaderNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837226"></a>

## ClosureCompoundNodeMdl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureCompoundNodeMdl.h, строка 21 · prototype

```
void ClosureCompoundNodeMdl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837227"></a>

## ClosureCompoundNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureCompoundNodeMdl.h, строка 22 · prototype

```
void ClosureCompoundNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837228"></a>

## StringConstantsMdl::StringConstantsMdl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 20 · prototype

```
StringConstantsMdl::StringConstantsMdl()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1837229"></a>

## ClosureLayerNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 36 · prototype

```
ShaderNodeImplPtr ClosureLayerNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837230"></a>

## ClosureLayerNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 38 · prototype

```
void ClosureLayerNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837231"></a>

## LayerableNodeMdl::~LayerableNodeMdl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 50 · prototype

```
LayerableNodeMdl::~LayerableNodeMdl()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837232"></a>

## LayerableNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 51 · prototype

```
ShaderNodeImplPtr LayerableNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837233"></a>

## LayerableNodeMdl::addInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 53 · prototype

```
void LayerableNodeMdl::addInputs(ShaderNode & node,GenContext &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837234"></a>

## LayerableNodeMdl::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ClosureLayerNodeMdl.h, строка 54 · prototype

```
bool LayerableNodeMdl::isEditable(const ShaderInput & input) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837235"></a>

## GenUserDataString::GenUserDataString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 19 · function

```
GenUserDataString::GenUserDataString(const std::string & value)
```

AST · строки 19–19

```
19 Инициализирует — : _value(value)
19 Пустое тело функции.
```

<a id="sym-1837236"></a>

## GenUserDataString::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 20 · function

```
const string & GenUserDataString::getValue() const
```

Границы Ctags · строки 20–20

```
20 Возвращает _value
```

<a id="sym-1837237"></a>

## CompoundNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 33 · prototype

```
ShaderNodeImplPtr CompoundNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837238"></a>

## CompoundNodeMdl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 35 · prototype

```
void CompoundNodeMdl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837239"></a>

## CompoundNodeMdl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 36 · prototype

```
void CompoundNodeMdl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837240"></a>

## CompoundNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 37 · prototype

```
void CompoundNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837241"></a>

## CompoundNodeMdl::isReturnStruct

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 39 · function

```
bool CompoundNodeMdl::isReturnStruct() const
```

AST · строки 39–39

```
39 Возвращает !_returnStruct.empty()
```

<a id="sym-1837242"></a>

## CompoundNodeMdl::unrollReturnStructMembers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 40 · function

```
bool CompoundNodeMdl::unrollReturnStructMembers() const
```

AST · строки 40–40

```
40 Возвращает _unrollReturnStructMembers
```

<a id="sym-1837243"></a>

## CompoundNodeMdl::emitFunctionSignature

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CompoundNodeMdl.h, строка 43 · prototype

```
void CompoundNodeMdl::emitFunctionSignature(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837244"></a>

## ConvolutionNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 20 · prototype

```
void ConvolutionNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837245"></a>

## ConvolutionNode::ConvolutionNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 24 · prototype

```
ConvolutionNode::ConvolutionNode()
```

Комментарий исходника

```
Constructor
```

<a id="sym-1837246"></a>

## ConvolutionNode::acceptsInputType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 27 · prototype

```
bool ConvolutionNode::acceptsInputType(TypeDesc type) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837247"></a>

## ConvolutionNode::acceptsInputType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 28 · function

```
bool ConvolutionNode::acceptsInputType(const TypeDesc * type) const
```

Возвращает результат acceptsInputType с аргументами *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает acceptsInputType(*type)
```

<a id="sym-1837248"></a>

## ConvolutionNode::computeSampleOffsetStrings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 32 · prototype

```
void ConvolutionNode::computeSampleOffsetStrings(const string & sampleSizeName,const string & offsetTypeString,unsigned int filterWidth,StringVec & offsetStrings) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837249"></a>

## ConvolutionNode::getSamplingInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 37 · prototype

```
const ShaderInput * ConvolutionNode::getSamplingInput(const ShaderNode & node) const
```

Комментарий исходника

```
Get input which is used for sampling. If there is none
then a null pointer is returned.
```

<a id="sym-1837250"></a>

## ConvolutionNode::emitInputSamplesUV

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ConvolutionNode.h, строка 41 · prototype

```
void ConvolutionNode::emitInputSamplesUV(const ShaderNode & node,unsigned int sampleCount,unsigned int filterWidth,float filterSize,float filterOffset,const string & sampleSizeFunctionUV,GenContext & context,ShaderStage & stage,StringVec & sampleStrings) const
```

Комментарий исходника

```
Generate upstream / input sampling code in uv space and cache the output variable names which
will hold the sample values after execution.
```

<a id="sym-1837251"></a>

## CustomCodeNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 20 · prototype

```
ShaderNodeImplPtr CustomCodeNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837252"></a>

## CustomCodeNodeMdl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 21 · prototype

```
void CustomCodeNodeMdl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837253"></a>

## CustomCodeNodeMdl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 22 · prototype

```
void CustomCodeNodeMdl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837254"></a>

## CustomCodeNodeMdl::getQualifiedModuleName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 26 · prototype

```
const string & CustomCodeNodeMdl::getQualifiedModuleName() const
```

Комментарий исходника

```
Get the MDL qualified name of the externally references user module.
It's used for import statements and functions calls in the generated target code.
```

<a id="sym-1837255"></a>

## CustomCodeNodeMdl::modifyPortName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 31 · prototype

```
string CustomCodeNodeMdl::modifyPortName(const string & name,const MdlSyntax & syntax) const
```

Комментарий исходника

```
To avoid collisions with reserved names in MDL, input and output names are prefixed.
In the `sourcecode` case all inputs and outputs are prefixed so authors don't need knowledge about reserved words in MDL.
In the `file` and `function` case, only reserved names are prefixed to support existing MDL implementations without changes.
```

<a id="sym-1837256"></a>

## CustomCodeNodeMdl::initializeForInlineSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 35 · prototype

```
void CustomCodeNodeMdl::initializeForInlineSourceCode(const InterfaceElement & element,GenContext & context)
```

Комментарий исходника

```
Initialize function for nodes that use the inline `sourcecode` attribute.
```

<a id="sym-1837257"></a>

## CustomCodeNodeMdl::initializeForExternalSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 38 · prototype

```
void CustomCodeNodeMdl::initializeForExternalSourceCode(const InterfaceElement & element,GenContext & context)
```

Комментарий исходника

```
Initialize function for nodes that use the `file` and `function` attribute.
```

<a id="sym-1837258"></a>

## CustomCodeNodeMdl::initializeFunctionCallTemplateString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 41 · prototype

```
void CustomCodeNodeMdl::initializeFunctionCallTemplateString(const MdlSyntax & syntax,const NodeDef & node)
```

Комментарий исходника

```
Computes the function call string with replacement markers use by base class.
```

<a id="sym-1837259"></a>

## CustomCodeNodeMdl::initializeOutputDefaults

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/CustomNodeMdl.h, строка 44 · prototype

```
void CustomCodeNodeMdl::initializeOutputDefaults(const MdlSyntax & syntax,const NodeDef & node)
```

Комментарий исходника

```
Keep track of the default values needed for the inline `sourcecode` case.
```

<a id="sym-1837260"></a>

## HeightToNormalNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/HeightToNormalNodeMdl.h, строка 19 · prototype

```
ShaderNodeImplPtr HeightToNormalNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837261"></a>

## HeightToNormalNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/HeightToNormalNodeMdl.h, строка 21 · prototype

```
void HeightToNormalNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837262"></a>

## HeightToNormalNodeMdl::acceptsInputType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/HeightToNormalNodeMdl.h, строка 25 · prototype

```
bool HeightToNormalNodeMdl::acceptsInputType(TypeDesc type) const
```

Комментарий исходника

```
Return if given type is an acceptable input
```

<a id="sym-1837263"></a>

## HeightToNormalNodeMdl::computeSampleOffsetStrings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/HeightToNormalNodeMdl.h, строка 28 · prototype

```
void HeightToNormalNodeMdl::computeSampleOffsetStrings(const string & sampleSizeName,const string & offsetTypeString,unsigned int filterWidth,StringVec & offsetStrings) const
```

Комментарий исходника

```
Compute offset strings for sampling
```

<a id="sym-1837264"></a>

## ImageNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ImageNodeMdl.h, строка 23 · prototype

```
ShaderNodeImplPtr ImageNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837265"></a>

## ImageNodeMdl::addInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ImageNodeMdl.h, строка 25 · prototype

```
void ImageNodeMdl::addInputs(ShaderNode & node,GenContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837266"></a>

## ImageNodeMdl::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ImageNodeMdl.h, строка 27 · prototype

```
bool ImageNodeMdl::isEditable(const ShaderInput & input) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837267"></a>

## ImageNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/ImageNodeMdl.h, строка 29 · prototype

```
void ImageNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837268"></a>

## MaterialNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/MaterialNodeMdl.h, строка 19 · prototype

```
ShaderNodeImplPtr MaterialNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837269"></a>

## MaterialNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/MaterialNodeMdl.h, строка 21 · prototype

```
void MaterialNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837270"></a>

## SourceCodeNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SourceCodeNodeMdl.h, строка 21 · prototype

```
ShaderNodeImplPtr SourceCodeNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837271"></a>

## SourceCodeNodeMdl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SourceCodeNodeMdl.h, строка 23 · prototype

```
void SourceCodeNodeMdl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837272"></a>

## SourceCodeNodeMdl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SourceCodeNodeMdl.h, строка 24 · prototype

```
void SourceCodeNodeMdl::emitFunctionDefinition(const ShaderNode &,GenContext &,ShaderStage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837273"></a>

## SourceCodeNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SourceCodeNodeMdl.h, строка 25 · prototype

```
void SourceCodeNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837274"></a>

## SourceCodeNodeMdl::resolveSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SourceCodeNodeMdl.h, строка 28 · prototype

```
void SourceCodeNodeMdl::resolveSourceCode(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837275"></a>

## SurfaceNodeMdl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SurfaceNodeMdl.h, строка 19 · prototype

```
ShaderNodeImplPtr SurfaceNodeMdl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837276"></a>

## SurfaceNodeMdl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMdl/Nodes/SurfaceNodeMdl.h, строка 21 · prototype

```
void SurfaceNodeMdl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837277"></a>

## MslResourceBindingContext::MslResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 26 · prototype

```
MslResourceBindingContext::MslResourceBindingContext(size_t uniformBindingLocation,size_t samplerBindingLocation)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается MslResourceBindingContext(size_t uniformBindingLocation, size_t samplerBindingLocation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837278"></a>

## MslResourceBindingContext::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 28 · function

```
MslResourceBindingContextPtr MslResourceBindingContext::create(size_t uniformBindingLocation=0,size_t samplerBindingLocation=0)
```

AST · строки 28–33

```
31 Возвращает std::make_shared<MslResourceBindingContext>( uniformBindingLocation, samplerBindingLocation)
```

<a id="sym-1837279"></a>

## MslResourceBindingContext::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 36 · prototype

```
void MslResourceBindingContext::initialize()
```

Комментарий исходника

```
Initialize the context before generation starts.
```

<a id="sym-1837280"></a>

## MslResourceBindingContext::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 39 · prototype

```
void MslResourceBindingContext::emitDirectives(GenContext & context,ShaderStage & stage)
```

Комментарий исходника

```
Emit directives for stage
```

<a id="sym-1837281"></a>

## MslResourceBindingContext::emitResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 42 · prototype

```
void MslResourceBindingContext::emitResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage)
```

Комментарий исходника

```
Emit uniforms with binding information
```

<a id="sym-1837282"></a>

## MslResourceBindingContext::emitStructuredResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 45 · prototype

```
void MslResourceBindingContext::emitStructuredResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage,const std::string & structInstanceName,const std::string & arraySuffix)
```

Комментарий исходника

```
Emit structured uniforms with binding information and align members where possible
```

<a id="sym-1837283"></a>

## MslResourceBindingContext::enableSeparateBindingLocations

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslResourceBindingContext.h, строка 50 · function

```
void MslResourceBindingContext::enableSeparateBindingLocations(bool separateBindingLocation)
```

Выполняет присваивание _separateBindingLocation из separateBindingLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в _separateBindingLocation значение separateBindingLocation
```

<a id="sym-1837284"></a>

## MslShaderGenerator::MslShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 29 · prototype

```
MslShaderGenerator::MslShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837285"></a>

## MslShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 36 · function

```
ShaderGeneratorPtr MslShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 36–39

```
38 Возвращает std::make_shared<MslShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837286"></a>

## MslShaderGenerator::generate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 43 · prototype

```
ShaderPtr MslShaderGenerator::generate(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Generate a shader starting from the given element, translating
the element and all dependencies upstream into shader code.
```

<a id="sym-1837287"></a>

## MslShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 46 · function

```
const string & MslShaderGenerator::getTarget() const
```

Границы Ctags · строки 46–46

```
46 Возвращает TARGET
```

<a id="sym-1837288"></a>

## MslShaderGenerator::getVersion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 49 · function

```
const string & MslShaderGenerator::getVersion() const
```

Границы Ctags · строки 49–49

```
49 Возвращает VERSION
```

<a id="sym-1837289"></a>

## MslShaderGenerator::emitVariableDeclaration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 52 · prototype

```
void MslShaderGenerator::emitVariableDeclaration(const ShaderPort * variable,const string & qualifier,GenContext & context,ShaderStage & stage,bool assignValue=true) const
```

Комментарий исходника

```
Emit a shader variable.
```

<a id="sym-1837290"></a>

## MslShaderGenerator::getImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 57 · prototype

```
ShaderNodeImplPtr MslShaderGenerator::getImplementation(const NodeDef & nodedef,GenContext & context) const
```

Комментарий исходника

```
Return a registered shader node implementation given an implementation element.
The element must be an Implementation or a NodeGraph acting as implementation.
```

<a id="sym-1837291"></a>

## MslShaderGenerator::getVertexDataPrefix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 60 · prototype

```
string MslShaderGenerator::getVertexDataPrefix(const VariableBlock & vertexData) const
```

Комментарий исходника

```
Determine the prefix of vertex data variables.
```

<a id="sym-1837292"></a>

## MslShaderGenerator::emitVertexStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 70 · prototype

```
void MslShaderGenerator::emitVertexStage(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837293"></a>

## MslShaderGenerator::emitPixelStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 71 · prototype

```
void MslShaderGenerator::emitPixelStage(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837294"></a>

## MslShaderGenerator::emitMetalTextureClass

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 73 · prototype

```
void MslShaderGenerator::emitMetalTextureClass(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837295"></a>

## MslShaderGenerator::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 74 · prototype

```
void MslShaderGenerator::emitDirectives(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837296"></a>

## MslShaderGenerator::emitConstants

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 75 · prototype

```
void MslShaderGenerator::emitConstants(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837297"></a>

## MslShaderGenerator::emitLightData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 76 · prototype

```
void MslShaderGenerator::emitLightData(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837298"></a>

## MslShaderGenerator::emitInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 77 · prototype

```
void MslShaderGenerator::emitInputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837299"></a>

## MslShaderGenerator::emitOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 78 · prototype

```
void MslShaderGenerator::emitOutputs(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837300"></a>

## MslShaderGenerator::emitMathMatrixScalarMathOperators

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 80 · prototype

```
void MslShaderGenerator::emitMathMatrixScalarMathOperators(GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837301"></a>

## MslShaderGenerator::MetalizeGeneratedShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 81 · prototype

```
void MslShaderGenerator::MetalizeGeneratedShader(ShaderStage & shaderStage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837302"></a>

## MslShaderGenerator::emitConstantBufferDeclarations

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 83 · prototype

```
void MslShaderGenerator::emitConstantBufferDeclarations(GenContext & context,HwResourceBindingContextPtr resourceBindingCtx,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837303"></a>

## MslShaderGenerator::emitGlobalVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 96 · prototype

```
void MslShaderGenerator::emitGlobalVariables(GenContext & context,ShaderStage & stage,EmitGlobalScopeContext situation,bool isVertexShader,bool needsLightData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837304"></a>

## MslShaderGenerator::emitInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 101 · prototype

```
void MslShaderGenerator::emitInputs(GenContext & context,ShaderStage & stage,const VariableBlock & inputs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837305"></a>

## MslShaderGenerator::getResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 104 · prototype

```
HwResourceBindingContextPtr MslShaderGenerator::getResourceBindingContext(GenContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837306"></a>

## MslShaderGenerator::requiresLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 109 · prototype

```
bool MslShaderGenerator::requiresLighting(const ShaderGraph & graph) const
```

Комментарий исходника

```
Logic to indicate whether code to support direct lighting should be emitted.
By default if the graph is classified as a shader, or BSDF node then lighting is assumed to be required.
Derived classes can override this logic.
```

<a id="sym-1837307"></a>

## MslShaderGenerator::emitSpecularEnvironment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 112 · prototype

```
void MslShaderGenerator::emitSpecularEnvironment(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit specular environment lookup code
```

<a id="sym-1837308"></a>

## MslShaderGenerator::emitTransmissionRender

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 115 · prototype

```
void MslShaderGenerator::emitTransmissionRender(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit transmission rendering code
```

<a id="sym-1837309"></a>

## MslShaderGenerator::emitLightFunctionDefinitions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 118 · prototype

```
void MslShaderGenerator::emitLightFunctionDefinitions(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit function definitions for lighting code
```

<a id="sym-1837310"></a>

## MslShaderGenerator::toVec4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 120 · prototype

```
void MslShaderGenerator::toVec4(TypeDesc type,string & variable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837311"></a>

## MslShaderGenerator::toVec4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslShaderGenerator.h, строка 121 · function

```
void MslShaderGenerator::toVec4(const TypeDesc * type,string & variable)
```

Передаёт управление toVec4 с аргументами *type, variable. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает toVec4(*type, variable)
```

<a id="sym-1837312"></a>

## MslSyntax::MslSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 22 · prototype

```
MslSyntax::MslSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается MslSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837313"></a>

## MslSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 24 · function

```
SyntaxPtr MslSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 24–24

```
24 Возвращает std::make_shared<MslSyntax>(typeSystem)
```

<a id="sym-1837314"></a>

## MslSyntax::getInputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 26 · function

```
const string & MslSyntax::getInputQualifier() const
```

Границы Ctags · строки 26–26

```
26 Возвращает INPUT_QUALIFIER
```

<a id="sym-1837315"></a>

## MslSyntax::getOutputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 27 · function

```
const string & MslSyntax::getOutputQualifier() const
```

Границы Ctags · строки 27–27

```
27 Возвращает OUTPUT_QUALIFIER
```

<a id="sym-1837316"></a>

## MslSyntax::getConstantQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 28 · function

```
const string & MslSyntax::getConstantQualifier() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CONSTANT_QUALIFIER
```

<a id="sym-1837317"></a>

## MslSyntax::getUniformQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 29 · function

```
const string & MslSyntax::getUniformQualifier() const
```

Границы Ctags · строки 29–29

```
29 Возвращает UNIFORM_QUALIFIER
```

<a id="sym-1837318"></a>

## MslSyntax::getSourceFileExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 30 · function

```
const string & MslSyntax::getSourceFileExtension() const
```

Границы Ctags · строки 30–30

```
30 Возвращает SOURCE_FILE_EXTENSION
```

<a id="sym-1837319"></a>

## MslSyntax::getStructKeyword

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 31 · function

```
const string & MslSyntax::getStructKeyword() const
```

Границы Ctags · строки 31–31

```
31 Возвращает STRUCT_KEYWORD
```

<a id="sym-1837320"></a>

## MslSyntax::getOutputTypeName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 33 · prototype

```
string MslSyntax::getOutputTypeName(TypeDesc type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837321"></a>

## MslSyntax::typeSupported

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 35 · prototype

```
bool MslSyntax::typeSupported(const TypeDesc * type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837322"></a>

## MslSyntax::remapEnumeration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/MslSyntax.h, строка 39 · prototype

```
bool MslSyntax::remapEnumeration(const string & value,TypeDesc type,const string & enumNames,std::pair<TypeDesc,ValuePtr> & result) const
```

Комментарий исходника

```
Given an input specification attempt to remap this to an enumeration which is accepted by
the shader generator. The enumeration may be converted to a different type than the input.
```

<a id="sym-1837323"></a>

## LightCompoundNodeMsl::LightCompoundNodeMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightCompoundNodeMsl.h, строка 23 · prototype

```
LightCompoundNodeMsl::LightCompoundNodeMsl()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается LightCompoundNodeMsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837324"></a>

## LightCompoundNodeMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightCompoundNodeMsl.h, строка 25 · prototype

```
ShaderNodeImplPtr LightCompoundNodeMsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837325"></a>

## LightCompoundNodeMsl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightCompoundNodeMsl.h, строка 27 · prototype

```
void LightCompoundNodeMsl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837326"></a>

## LightCompoundNodeMsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightCompoundNodeMsl.h, строка 29 · prototype

```
void LightCompoundNodeMsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837327"></a>

## LightCompoundNodeMsl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightCompoundNodeMsl.h, строка 31 · prototype

```
void LightCompoundNodeMsl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837328"></a>

## LightCompoundNodeMsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightCompoundNodeMsl.h, строка 33 · prototype

```
void LightCompoundNodeMsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837329"></a>

## LightNodeMsl::LightNodeMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightNodeMsl.h, строка 17 · prototype

```
LightNodeMsl::LightNodeMsl()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается LightNodeMsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837330"></a>

## LightNodeMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightNodeMsl.h, строка 19 · prototype

```
ShaderNodeImplPtr LightNodeMsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837331"></a>

## LightNodeMsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightNodeMsl.h, строка 21 · prototype

```
void LightNodeMsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837332"></a>

## LightNodeMsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightNodeMsl.h, строка 23 · prototype

```
void LightNodeMsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837333"></a>

## LightSamplerNodeMsl::LightSamplerNodeMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightSamplerNodeMsl.h, строка 17 · prototype

```
LightSamplerNodeMsl::LightSamplerNodeMsl()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается LightSamplerNodeMsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837334"></a>

## LightSamplerNodeMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightSamplerNodeMsl.h, строка 19 · prototype

```
ShaderNodeImplPtr LightSamplerNodeMsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837335"></a>

## LightSamplerNodeMsl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightSamplerNodeMsl.h, строка 21 · prototype

```
void LightSamplerNodeMsl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837336"></a>

## LightShaderNodeMsl::LightShaderNodeMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightShaderNodeMsl.h, строка 19 · prototype

```
LightShaderNodeMsl::LightShaderNodeMsl()
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается LightShaderNodeMsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837337"></a>

## LightShaderNodeMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightShaderNodeMsl.h, строка 21 · prototype

```
ShaderNodeImplPtr LightShaderNodeMsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837338"></a>

## LightShaderNodeMsl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightShaderNodeMsl.h, строка 23 · prototype

```
void LightShaderNodeMsl::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837339"></a>

## LightShaderNodeMsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightShaderNodeMsl.h, строка 25 · prototype

```
void LightShaderNodeMsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837340"></a>

## LightShaderNodeMsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/LightShaderNodeMsl.h, строка 27 · prototype

```
void LightShaderNodeMsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837341"></a>

## NumLightsNodeMsl::NumLightsNodeMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/NumLightsNodeMsl.h, строка 17 · prototype

```
NumLightsNodeMsl::NumLightsNodeMsl()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается NumLightsNodeMsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837342"></a>

## NumLightsNodeMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/NumLightsNodeMsl.h, строка 19 · prototype

```
ShaderNodeImplPtr NumLightsNodeMsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837343"></a>

## NumLightsNodeMsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/NumLightsNodeMsl.h, строка 21 · prototype

```
void NumLightsNodeMsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837344"></a>

## NumLightsNodeMsl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/NumLightsNodeMsl.h, строка 23 · prototype

```
void NumLightsNodeMsl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837345"></a>

## SurfaceNodeMsl::SurfaceNodeMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/SurfaceNodeMsl.h, строка 18 · prototype

```
SurfaceNodeMsl::SurfaceNodeMsl()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается SurfaceNodeMsl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837346"></a>

## SurfaceNodeMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/SurfaceNodeMsl.h, строка 20 · prototype

```
ShaderNodeImplPtr SurfaceNodeMsl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837347"></a>

## SurfaceNodeMsl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/SurfaceNodeMsl.h, строка 22 · prototype

```
void SurfaceNodeMsl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837348"></a>

## SurfaceNodeMsl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/SurfaceNodeMsl.h, строка 24 · prototype

```
void SurfaceNodeMsl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837349"></a>

## SurfaceNodeMsl::emitLightLoop

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenMsl/Nodes/SurfaceNodeMsl.h, строка 26 · prototype

```
void SurfaceNodeMsl::emitLightLoop(const ShaderNode & node,GenContext & context,ShaderStage & stage,const string & outColor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837350"></a>

## OslShaderGenerator::OslShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 27 · prototype

```
OslShaderGenerator::OslShaderGenerator(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837351"></a>

## OslShaderGenerator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 34 · function

```
ShaderGeneratorPtr OslShaderGenerator::create(TypeSystemPtr typeSystem=nullptr)
```

AST · строки 34–37

```
36 Возвращает std::make_shared<OslShaderGenerator>(typeSystem ? typeSystem : TypeSystem::create())
```

<a id="sym-1837352"></a>

## OslShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 40 · function

```
const string & OslShaderGenerator::getTarget() const
```

Границы Ctags · строки 40–40

```
40 Возвращает TARGET
```

<a id="sym-1837353"></a>

## OslShaderGenerator::generate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 44 · prototype

```
ShaderPtr OslShaderGenerator::generate(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Generate a shader starting from the given element, translating
the element and all dependencies upstream into shader code.
```

<a id="sym-1837354"></a>

## OslShaderGenerator::emitAllDependentFunctionCalls

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 47 · prototype

```
void OslShaderGenerator::emitAllDependentFunctionCalls(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add all function calls for a node, and all upstream nodes.
```

<a id="sym-1837355"></a>

## OslShaderGenerator::registerShaderMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 53 · prototype

```
void OslShaderGenerator::registerShaderMetadata(const DocumentPtr & doc,GenContext & context) const
```

Комментарий исходника

```
Register metadata that should be exported to the generated shaders.
```

<a id="sym-1837356"></a>

## OslShaderGenerator::createShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 57 · prototype

```
ShaderPtr OslShaderGenerator::createShader(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Create and initialize a new OSL shader for shader generation.
```

<a id="sym-1837357"></a>

## OslShaderGenerator::emitLibraryIncludes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 60 · prototype

```
void OslShaderGenerator::emitLibraryIncludes(ShaderStage & stage,GenContext & context) const
```

Комментарий исходника

```
Emit include headers needed by the generated shader code.
```

<a id="sym-1837358"></a>

## OslShaderGenerator::emitShaderInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 63 · prototype

```
void OslShaderGenerator::emitShaderInputs(const VariableBlock & inputs,ShaderStage & stage) const
```

Комментарий исходника

```
Emit a block of shader inputs.
```

<a id="sym-1837359"></a>

## OslShaderGenerator::emitShaderOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 66 · prototype

```
void OslShaderGenerator::emitShaderOutputs(const VariableBlock & inputs,ShaderStage & stage) const
```

Комментарий исходника

```
Emit a block of shader outputs.
```

<a id="sym-1837360"></a>

## OslShaderGenerator::emitMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslShaderGenerator.h, строка 69 · prototype

```
void OslShaderGenerator::emitMetadata(const ShaderPort * port,ShaderStage & stage) const
```

Комментарий исходника

```
Emit metadata for a shader parameter.
```

<a id="sym-1837361"></a>

## OslSyntax::OslSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslSyntax.h, строка 23 · prototype

```
OslSyntax::OslSyntax(TypeSystemPtr typeSystem)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается OslSyntax(TypeSystemPtr typeSystem). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837362"></a>

## OslSyntax::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslSyntax.h, строка 25 · function

```
SyntaxPtr OslSyntax::create(TypeSystemPtr typeSystem)
```

AST · строки 25–25

```
25 Возвращает std::make_shared<OslSyntax>(typeSystem)
```

<a id="sym-1837363"></a>

## OslSyntax::getOutputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslSyntax.h, строка 27 · prototype

```
const string & OslSyntax::getOutputQualifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837364"></a>

## OslSyntax::getConstantQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslSyntax.h, строка 28 · function

```
const string & OslSyntax::getConstantQualifier() const
```

Границы Ctags · строки 28–28

```
28 Возвращает EMPTY_STRING
```

<a id="sym-1837365"></a>

## OslSyntax::getSourceFileExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenOsl/OslSyntax.h, строка 29 · function

```
const string & OslSyntax::getSourceFileExtension() const
```

Границы Ctags · строки 29–29

```
29 Возвращает SOURCE_FILE_EXTENSION
```

<a id="sym-1837366"></a>

## ColorSpaceTransform::ColorSpaceTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 31 · prototype

```
ColorSpaceTransform::ColorSpaceTransform(const string & ss,const string & ts,TypeDesc t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837367"></a>

## ColorSpaceTransform::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 38 · function

```
bool ColorSpaceTransform::operator ==(const ColorSpaceTransform & other) const
```

AST · строки 38–43

```
40 Возвращает sourceSpace == other.sourceSpace && targetSpace == other.targetSpace && type == other.type
```

<a id="sym-1837368"></a>

## ColorManagementSystem::~ColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 51 · function

```
ColorManagementSystem::~ColorManagementSystem()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1837369"></a>

## ColorManagementSystem::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 54 · prototype

```
const string & ColorManagementSystem::getName() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837370"></a>

## ColorManagementSystem::loadLibrary

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 58 · prototype

```
void ColorManagementSystem::loadLibrary(DocumentPtr document)
```

Комментарий исходника

```
Load a library of implementations from the provided document,
replacing any previously loaded content.
```

<a id="sym-1837371"></a>

## ColorManagementSystem::supportsTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 61 · prototype

```
bool ColorManagementSystem::supportsTransform(const ColorSpaceTransform & transform) const
```

Комментарий исходника

```
Returns whether this color management system supports a provided transform
```

<a id="sym-1837372"></a>

## ColorManagementSystem::createNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 64 · prototype

```
ShaderNodePtr ColorManagementSystem::createNode(const ShaderGraph * parent,const ColorSpaceTransform & transform,const string & name,GenContext & context) const
```

Комментарий исходника

```
Create a node to use to perform the given color space transformation.
```

<a id="sym-1837373"></a>

## ColorManagementSystem::hasImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 68 · function

```
bool ColorManagementSystem::hasImplementation(const string &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1837374"></a>

## ColorManagementSystem::createImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 71 · function

```
ShaderNodeImplPtr ColorManagementSystem::createImplementation(const string &) const
```

AST · строки 71–71

```
71 Возвращает {}
```

<a id="sym-1837375"></a>

## ColorManagementSystem::ColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 75 · prototype

```
ColorManagementSystem::ColorManagementSystem()
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837376"></a>

## ColorManagementSystem::getNodeDef

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ColorManagementSystem.h, строка 78 · prototype

```
NodeDefPtr ColorManagementSystem::getNodeDef(const ColorSpaceTransform & transform) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837377"></a>

## DefaultColorManagementSystem::~DefaultColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/DefaultColorManagementSystem.h, строка 24 · function

```
DefaultColorManagementSystem::~DefaultColorManagementSystem()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1837378"></a>

## DefaultColorManagementSystem::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/DefaultColorManagementSystem.h, строка 27 · prototype

```
DefaultColorManagementSystemPtr DefaultColorManagementSystem::create(const string & target)
```

Комментарий исходника

```
Create a new DefaultColorManagementSystem
```

<a id="sym-1837379"></a>

## DefaultColorManagementSystem::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/DefaultColorManagementSystem.h, строка 30 · prototype

```
const string & DefaultColorManagementSystem::getName() const
```

Комментарий исходника

```
Return the DefaultColorManagementSystem name
```

<a id="sym-1837380"></a>

## DefaultColorManagementSystem::getNodeDef

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/DefaultColorManagementSystem.h, строка 34 · prototype

```
NodeDefPtr DefaultColorManagementSystem::getNodeDef(const ColorSpaceTransform & transform) const
```

Комментарий исходника

```
Returns a nodedef for a given transform
```

<a id="sym-1837381"></a>

## DefaultColorManagementSystem::DefaultColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/DefaultColorManagementSystem.h, строка 37 · prototype

```
DefaultColorManagementSystem::DefaultColorManagementSystem(const string & target)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837382"></a>

## Factory::registerClass

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Factory.h, строка 27 · function

```
void Factory::registerClass(const string & typeName,CreatorFunction f)
```

AST · строки 27–30

```
29 Записывает в _creatorMap[typeName] значение f
```

<a id="sym-1837383"></a>

## Factory::classRegistered

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Factory.h, строка 33 · function

```
bool Factory::classRegistered(const string & typeName) const
```

AST · строки 33–36

```
35 Возвращает _creatorMap.find(typeName) != _creatorMap.end()
```

<a id="sym-1837384"></a>

## Factory::unregisterClass

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Factory.h, строка 39 · function

```
void Factory::unregisterClass(const string & typeName)
```

AST · строки 39–46

```
41 Объявляет — auto it = _creatorMap.find(typeName);
42 Если (it != _creatorMap.end())
44   Вызывает _creatorMap.erase(it)
```

<a id="sym-1837385"></a>

## Factory::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Factory.h, строка 50 · function

```
Ptr Factory::create(const string & typeName) const
```

AST · строки 50–54

```
52 Объявляет — auto it = _creatorMap.find(typeName);
53 Возвращает (it != _creatorMap.end() ? it->second() : nullptr)
```

<a id="sym-1837386"></a>

## GenContext::GenContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 33 · prototype

```
GenContext::GenContext(ShaderGeneratorPtr sg)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837387"></a>

## GenContext::getShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 36 · function

```
ShaderGenerator & GenContext::getShaderGenerator()
```

Границы Ctags · строки 36–39

```
38 Возвращает *_sg
```

<a id="sym-1837388"></a>

## GenContext::getOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 42 · function

```
GenOptions & GenContext::getOptions()
```

Границы Ctags · строки 42–45

```
44 Возвращает _options
```

<a id="sym-1837389"></a>

## GenContext::getOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 48 · function

```
const GenOptions & GenContext::getOptions() const
```

Границы Ctags · строки 48–51

```
50 Возвращает _options
```

<a id="sym-1837390"></a>

## GenContext::getTypeDesc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 54 · function

```
TypeDesc GenContext::getTypeDesc(const string & name) const
```

AST · строки 54–57

```
56 Возвращает _sg->getTypeSystem()->getType(name)
```

<a id="sym-1837391"></a>

## GenContext::registerSourceCodeSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 61 · function

```
void GenContext::registerSourceCodeSearchPath(const FilePath & path)
```

Передаёт управление _sourceCodeSearchPath.append с аргументами path. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает _sourceCodeSearchPath.append(path)
```

<a id="sym-1837392"></a>

## GenContext::registerSourceCodeSearchPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 68 · function

```
void GenContext::registerSourceCodeSearchPath(const FileSearchPath & path)
```

Передаёт управление _sourceCodeSearchPath.append с аргументами path. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает _sourceCodeSearchPath.append(path)
```

<a id="sym-1837393"></a>

## GenContext::resolveSourceFile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 75 · function

```
FilePath GenContext::resolveSourceFile(const FilePath & filename,const FilePath & localPath) const
```

AST · строки 75–83

```
77 Объявляет — FileSearchPath searchPath = _sourceCodeSearchPath;
78 Если (!localPath.isEmpty())
80   Вызывает searchPath.prepend(localPath)
82 Возвращает searchPath.find(filename).getNormalized()
```

<a id="sym-1837394"></a>

## GenContext::addReservedWords

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 87 · function

```
void GenContext::addReservedWords(const StringSet & names)
```

AST · строки 87–90

```
89 Вызывает _reservedWords.insert(names.begin(), names.end())
```

<a id="sym-1837395"></a>

## GenContext::getReservedWords

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 94 · function

```
const StringSet & GenContext::getReservedWords() const
```

Границы Ctags · строки 94–97

```
96 Возвращает _reservedWords
```

<a id="sym-1837396"></a>

## GenContext::addNodeImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 100 · prototype

```
void GenContext::addNodeImplementation(const string & name,ShaderNodeImplPtr impl)
```

Комментарий исходника

```
Cache a shader node implementation.
```

<a id="sym-1837397"></a>

## GenContext::findNodeImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 104 · prototype

```
ShaderNodeImplPtr GenContext::findNodeImplementation(const string & name) const
```

Комментарий исходника

```
Find and return a cached shader node implementation,
or return nullptr if no implementation is found.
```

<a id="sym-1837398"></a>

## GenContext::getNodeImplementationNames

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 107 · prototype

```
void GenContext::getNodeImplementationNames(StringSet & names)
```

Комментарий исходника

```
Get the names of all cached node implementations.
```

<a id="sym-1837399"></a>

## GenContext::clearNodeImplementations

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 110 · prototype

```
void GenContext::clearNodeImplementations()
```

Комментарий исходника

```
Clear all cached shader node implementation.
```

<a id="sym-1837400"></a>

## GenContext::pushParentNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 113 · function

```
void GenContext::pushParentNode(ConstNodePtr node)
```

Передаёт управление _parentNodes.push_back с аргументами node. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает _parentNodes.push_back(node)
```

<a id="sym-1837401"></a>

## GenContext::popParentNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 119 · function

```
void GenContext::popParentNode()
```

Передаёт управление _parentNodes.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает _parentNodes.pop_back()
```

<a id="sym-1837402"></a>

## GenContext::getParentNodes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 125 · function

```
const vector<ConstNodePtr> & GenContext::getParentNodes()
```

Границы Ctags · строки 125–128

```
127 Возвращает _parentNodes
```

<a id="sym-1837403"></a>

## GenContext::pushUserData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 132 · function

```
void GenContext::pushUserData(const string & name,GenUserDataPtr data)
```

AST · строки 132–143

```
134 Объявляет — auto it = _userData.find(name);
135 Если (it != _userData.end())
137   Вызывает it->second.push_back(data)
139 Иначе
141   Записывает в _userData[name] значение { data }
```

<a id="sym-1837404"></a>

## GenContext::popUserData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 146 · function

```
void GenContext::popUserData(const string & name)
```

AST · строки 146–153

```
148 Объявляет — auto it = _userData.find(name);
149 Если (it != _userData.end())
151   Вызывает it->second.pop_back()
```

<a id="sym-1837405"></a>

## GenContext::clearUserData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 156 · prototype

```
void GenContext::clearUserData()
```

Комментарий исходника

```
Clear all user data from the context.
```

<a id="sym-1837406"></a>

## GenContext::getUserData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 161 · function

```
std::shared_ptr<T> GenContext::getUserData(const string & name)
```

AST · строки 161–165

```
163 Объявляет — auto it = _userData.find(name);
164 Возвращает it != _userData.end() && !it->second.empty() ? it->second.back()->asA<T>() : nullptr
```

<a id="sym-1837407"></a>

## GenContext::addInputSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 170 · prototype

```
void GenContext::addInputSuffix(const ShaderInput * input,const string & suffix)
```

Комментарий исходника

```
Add an input suffix to be used for the input in this context.
@param input Node input
@param suffix Suffix string
```

<a id="sym-1837408"></a>

## GenContext::removeInputSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 174 · prototype

```
void GenContext::removeInputSuffix(const ShaderInput * input)
```

Комментарий исходника

```
Remove an input suffix to be used for the input in this context.
@param input Node input
```

<a id="sym-1837409"></a>

## GenContext::getInputSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 179 · prototype

```
void GenContext::getInputSuffix(const ShaderInput * input,string & suffix) const
```

Комментарий исходника

```
Get an input suffix to be used for the input in this context.
@param input Node input
@param suffix Suffix string returned. Is empty if not found.
```

<a id="sym-1837410"></a>

## GenContext::addOutputSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 184 · prototype

```
void GenContext::addOutputSuffix(const ShaderOutput * output,const string & suffix)
```

Комментарий исходника

```
Add an output suffix to be used for the output in this context.
@param output Node output
@param suffix Suffix string
```

<a id="sym-1837411"></a>

## GenContext::removeOutputSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 188 · prototype

```
void GenContext::removeOutputSuffix(const ShaderOutput * output)
```

Комментарий исходника

```
Remove an output suffix to be used for the output in this context.
@param output Node output
```

<a id="sym-1837412"></a>

## GenContext::getOutputSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 193 · prototype

```
void GenContext::getOutputSuffix(const ShaderOutput * output,string & suffix) const
```

Комментарий исходника

```
Get an output suffix to be used for the output in this context.
@param output Node output
@param suffix Suffix string returned. Is empty if not found.
```

<a id="sym-1837413"></a>

## GenContext::setApplicationVariableHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 196 · function

```
void GenContext::setApplicationVariableHandler(ApplicationVariableHandler handler)
```

Выполняет присваивание _applicationVariableHandler из handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–199

```
198 Записывает в _applicationVariableHandler значение handler
```

<a id="sym-1837414"></a>

## GenContext::getApplicationVariableHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 202 · function

```
ApplicationVariableHandler GenContext::getApplicationVariableHandler() const
```

AST · строки 202–205

```
204 Возвращает _applicationVariableHandler
```

<a id="sym-1837415"></a>

## GenContext::GenContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 208 · prototype

```
GenContext::GenContext()
```

Явное объявление · строки 208–208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1837416"></a>

## ScopedSetVariableName::ScopedSetVariableName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 230 · prototype

```
ScopedSetVariableName::ScopedSetVariableName(const string & name,ShaderPort * port)
```

Комментарий исходника

```
Constructor for setting a new variable name for a port.
```

<a id="sym-1837417"></a>

## ScopedSetVariableName::~ScopedSetVariableName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenContext.h, строка 233 · prototype

```
ScopedSetVariableName::~ScopedSetVariableName()
```

Комментарий исходника

```
Destructor restoring the original variable name.
```

<a id="sym-1837418"></a>

## GenOptions::GenOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenOptions.h, строка 78 · function

```
GenOptions::GenOptions()
```

AST · строки 78–98

```
78 Инициализирует — : shaderInterfaceType(SHADER_INTERFACE_COMPLETE), fileTextureVerticalFlip(false), addUpstreamDependencies(true), libraryPrefix("libraries"), emitColorTransforms(true), hwTransparency(false), hwSpecularEnvironmentMethod(SPECULAR_ENVIRONMENT_FIS), hwDirectionalAlbedoMethod(DIRECTIONAL_ALBEDO_ANALYTIC), hwTransmissionRenderMethod(TRANSMISSION_REFRACTION), hwSrgbEncodeOutput(false), hwWriteDepthMoments(false), hwShadowMap(false), hwAmbientOcclusion(false), hwMaxActiveLightSources(3), hwNormalizeUdimTexCoords(false), hwWriteAlbedoTable(false), hwWriteEnvPrefilter(false), hwImplicitBitangents(true)
97 Пустое тело функции.
```

<a id="sym-1837419"></a>

## GenOptions::~GenOptions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenOptions.h, строка 99 · function

```
GenOptions::~GenOptions()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1837420"></a>

## GenUserData::~GenUserData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenUserData.h, строка 29 · function

```
GenUserData::~GenUserData()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1837421"></a>

## GenUserData::getSelf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenUserData.h, строка 32 · function

```
GenUserDataPtr GenUserData::getSelf()
```

Возвращает результат shared_from_this без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает shared_from_this()
```

<a id="sym-1837422"></a>

## GenUserData::getSelf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenUserData.h, строка 38 · function

```
ConstGenUserDataPtr GenUserData::getSelf() const
```

Возвращает результат shared_from_this без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает shared_from_this()
```

<a id="sym-1837423"></a>

## GenUserData::asA

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenUserData.h, строка 44 · function

```
shared_ptr<T> GenUserData::asA()
```

AST · строки 44–47

```
46 Возвращает std::dynamic_pointer_cast<T>(getSelf())
```

<a id="sym-1837424"></a>

## GenUserData::asA

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenUserData.h, строка 50 · function

```
shared_ptr<const T> GenUserData::asA() const
```

AST · строки 50–53

```
52 Возвращает std::dynamic_pointer_cast<const T>(getSelf())
```

<a id="sym-1837425"></a>

## GenUserData::GenUserData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/GenUserData.h, строка 56 · function

```
GenUserData::GenUserData()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1837426"></a>

## HwLightShaders::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 272 · function

```
HwLightShadersPtr HwLightShaders::create()
```

AST · строки 272–275

```
274 Возвращает std::make_shared<HwLightShaders>()
```

<a id="sym-1837427"></a>

## HwLightShaders::bind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 278 · function

```
void HwLightShaders::bind(unsigned int type,ShaderNodePtr shader)
```

AST · строки 278–281

```
280 Записывает в _shaders[type] значение shader
```

<a id="sym-1837428"></a>

## HwLightShaders::unbind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 284 · function

```
void HwLightShaders::unbind(unsigned int type)
```

Передаёт управление _shaders.erase с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает _shaders.erase(type)
```

<a id="sym-1837429"></a>

## HwLightShaders::clear

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 290 · function

```
void HwLightShaders::clear()
```

Передаёт управление _shaders.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает _shaders.clear()
```

<a id="sym-1837430"></a>

## HwLightShaders::get

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 297 · function

```
const ShaderNode * HwLightShaders::get(unsigned int type) const
```

AST · строки 297–301

```
299 Объявляет — auto it = _shaders.find(type);
300 Возвращает it != _shaders.end() ? it->second.get() : nullptr
```

<a id="sym-1837431"></a>

## HwLightShaders::get

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 304 · function

```
const std::unordered_map<unsigned int,ShaderNodePtr> & HwLightShaders::get() const
```

Границы Ctags · строки 304–307

```
306 Возвращает _shaders
```

<a id="sym-1837432"></a>

## HwShaderGenerator::addStageLightingUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 319 · prototype

```
void HwShaderGenerator::addStageLightingUniforms(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit code for active light count definitions and uniforms
```

<a id="sym-1837433"></a>

## HwShaderGenerator::nodeNeedsClosureData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 322 · prototype

```
bool HwShaderGenerator::nodeNeedsClosureData(const ShaderNode & node) const
```

Комментарий исходника

```
Return true if the node needs the ClosureData struct added
```

<a id="sym-1837434"></a>

## HwShaderGenerator::bindLightShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 328 · prototype

```
void HwShaderGenerator::bindLightShader(const NodeDef & nodeDef,unsigned int lightTypeId,GenContext & context)
```

Комментарий исходника

```
Bind a light shader to a light type id, for usage in surface shaders created
by the generator. The lightTypeId should be a unique identifier for the light
type (node definition) and the same id should be used when setting light parameters on a
generated surface shader.
```

<a id="sym-1837435"></a>

## HwShaderGenerator::unbindLightShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 331 · prototype

```
void HwShaderGenerator::unbindLightShader(unsigned int lightTypeId,GenContext & context)
```

Комментарий исходника

```
Unbind a light shader previously bound to the given light type id.
```

<a id="sym-1837436"></a>

## HwShaderGenerator::unbindLightShaders

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 334 · prototype

```
void HwShaderGenerator::unbindLightShaders(GenContext & context)
```

Комментарий исходника

```
Unbind all light shaders previously bound.
```

<a id="sym-1837437"></a>

## HwShaderGenerator::getVertexDataPrefix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 337 · prototype

```
string HwShaderGenerator::getVertexDataPrefix(const VariableBlock & vertexData) const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837438"></a>

## HwShaderGenerator::HwShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 355 · prototype

```
HwShaderGenerator::HwShaderGenerator(TypeSystemPtr typeSystem,SyntaxPtr syntax)
```

Вхождение вызова · строки 355–355

```
355 В теле другой функции вызывается HwShaderGenerator(TypeSystemPtr typeSystem, SyntaxPtr syntax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837439"></a>

## HwShaderGenerator::createShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 358 · prototype

```
ShaderPtr HwShaderGenerator::createShader(const string & name,ElementPtr element,GenContext & context) const
```

Комментарий исходника

```
Create and initialize a new HW shader for shader generation.
```

<a id="sym-1837440"></a>

## HwImplementation::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 366 · prototype

```
bool HwImplementation::isEditable(const ShaderInput & input) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837441"></a>

## HwImplementation::HwImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 369 · function

```
HwImplementation::HwImplementation()
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-1837442"></a>

## HwResourceBindingContext::~HwResourceBindingContext

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 391 · function

```
HwResourceBindingContext::~HwResourceBindingContext()
```

AST · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-1837443"></a>

## HwResourceBindingContext::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 394 · prototype

```
void HwResourceBindingContext::initialize()
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837444"></a>

## HwResourceBindingContext::emitDirectives

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 397 · prototype

```
void HwResourceBindingContext::emitDirectives(GenContext & context,ShaderStage & stage)
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837445"></a>

## HwResourceBindingContext::emitResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 400 · prototype

```
void HwResourceBindingContext::emitResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837446"></a>

## HwResourceBindingContext::emitStructuredResourceBindings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/HwShaderGenerator.h, строка 403 · prototype

```
void HwResourceBindingContext::emitStructuredResourceBindings(GenContext & context,const VariableBlock & uniforms,ShaderStage & stage,const std::string & structInstanceName,const std::string & arraySuffix=EMPTY_STRING)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837447"></a>

## CompoundNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 20 · prototype

```
ShaderNodeImplPtr CompoundNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837448"></a>

## CompoundNode::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 22 · prototype

```
void CompoundNode::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837449"></a>

## CompoundNode::addClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 24 · prototype

```
void CompoundNode::addClassification(ShaderNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837450"></a>

## CompoundNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 26 · prototype

```
void CompoundNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837451"></a>

## CompoundNode::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 28 · prototype

```
void CompoundNode::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837452"></a>

## CompoundNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 30 · prototype

```
void CompoundNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837453"></a>

## CompoundNode::getGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/CompoundNode.h, строка 32 · function

```
ShaderGraph * CompoundNode::getGraph() const
```

Возвращает результат _rootGraph.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает _rootGraph.get()
```

<a id="sym-1837454"></a>

## HwBitangentNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwBitangentNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwBitangentNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837455"></a>

## HwBitangentNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwBitangentNode.h, строка 19 · prototype

```
void HwBitangentNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837456"></a>

## HwBitangentNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwBitangentNode.h, строка 21 · prototype

```
void HwBitangentNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837457"></a>

## HwFrameNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwFrameNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwFrameNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837458"></a>

## HwFrameNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwFrameNode.h, строка 19 · prototype

```
void HwFrameNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837459"></a>

## HwFrameNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwFrameNode.h, строка 21 · prototype

```
void HwFrameNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837460"></a>

## HwGeomColorNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomColorNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwGeomColorNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837461"></a>

## HwGeomColorNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomColorNode.h, строка 19 · prototype

```
void HwGeomColorNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837462"></a>

## HwGeomColorNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomColorNode.h, строка 21 · prototype

```
void HwGeomColorNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837463"></a>

## HwGeomPropValueNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwGeomPropValueNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837464"></a>

## HwGeomPropValueNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 19 · prototype

```
void HwGeomPropValueNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837465"></a>

## HwGeomPropValueNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 21 · prototype

```
void HwGeomPropValueNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837466"></a>

## HwGeomPropValueNode::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 23 · function

```
bool HwGeomPropValueNode::isEditable(const ShaderInput &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1837467"></a>

## HwGeomPropValueNodeAsUniform::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 30 · prototype

```
ShaderNodeImplPtr HwGeomPropValueNodeAsUniform::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837468"></a>

## HwGeomPropValueNodeAsUniform::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 32 · prototype

```
void HwGeomPropValueNodeAsUniform::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837469"></a>

## HwGeomPropValueNodeAsUniform::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwGeomPropValueNode.h, строка 34 · prototype

```
void HwGeomPropValueNodeAsUniform::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837470"></a>

## HwImageNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwImageNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwImageNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837471"></a>

## HwImageNode::addInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwImageNode.h, строка 19 · prototype

```
void HwImageNode::addInputs(ShaderNode & node,GenContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837472"></a>

## HwImageNode::setValues

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwImageNode.h, строка 20 · prototype

```
void HwImageNode::setValues(const Node & node,ShaderNode & shaderNode,GenContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837473"></a>

## HwNormalNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwNormalNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwNormalNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837474"></a>

## HwNormalNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwNormalNode.h, строка 19 · prototype

```
void HwNormalNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837475"></a>

## HwNormalNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwNormalNode.h, строка 21 · prototype

```
void HwNormalNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837476"></a>

## HwPositionNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwPositionNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwPositionNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837477"></a>

## HwPositionNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwPositionNode.h, строка 19 · prototype

```
void HwPositionNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837478"></a>

## HwPositionNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwPositionNode.h, строка 21 · prototype

```
void HwPositionNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837479"></a>

## HwTangentNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTangentNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwTangentNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837480"></a>

## HwTangentNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTangentNode.h, строка 19 · prototype

```
void HwTangentNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837481"></a>

## HwTangentNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTangentNode.h, строка 21 · prototype

```
void HwTangentNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837482"></a>

## HwTexCoordNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTexCoordNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwTexCoordNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837483"></a>

## HwTexCoordNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTexCoordNode.h, строка 19 · prototype

```
void HwTexCoordNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837484"></a>

## HwTexCoordNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTexCoordNode.h, строка 21 · prototype

```
void HwTexCoordNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837485"></a>

## HwTexCoordNode::getIndex

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTexCoordNode.h, строка 24 · prototype

```
string HwTexCoordNode::getIndex(const ShaderNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837486"></a>

## HwTimeNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTimeNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwTimeNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837487"></a>

## HwTimeNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTimeNode.h, строка 19 · prototype

```
void HwTimeNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837488"></a>

## HwTimeNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTimeNode.h, строка 21 · prototype

```
void HwTimeNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837489"></a>

## HwTransformNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 17 · prototype

```
void HwTransformNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837490"></a>

## HwTransformNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 18 · prototype

```
void HwTransformNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837491"></a>

## HwTransformNode::getMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 21 · prototype

```
const string & HwTransformNode::getMatrix(const string & fromSpace,const string & toSpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837492"></a>

## HwTransformNode::getModelToWorldMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 22 · prototype

```
const string & HwTransformNode::getModelToWorldMatrix() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837493"></a>

## HwTransformNode::getWorldToModelMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 23 · prototype

```
const string & HwTransformNode::getWorldToModelMatrix() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837494"></a>

## HwTransformNode::getHomogeneousCoordinate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 24 · prototype

```
string HwTransformNode::getHomogeneousCoordinate() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837495"></a>

## HwTransformNode::shouldNormalize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 25 · function

```
bool HwTransformNode::shouldNormalize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1837496"></a>

## HwTransformNode::getFromSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 27 · prototype

```
string HwTransformNode::getFromSpace(const ShaderNode &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837497"></a>

## HwTransformNode::getToSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 28 · prototype

```
string HwTransformNode::getToSpace(const ShaderNode &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837498"></a>

## HwTransformVectorNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 41 · prototype

```
ShaderNodeImplPtr HwTransformVectorNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837499"></a>

## HwTransformVectorNode::getModelToWorldMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 44 · function

```
const string & HwTransformVectorNode::getModelToWorldMatrix() const
```

Границы Ctags · строки 44–44

```
44 Возвращает HW::T_WORLD_MATRIX
```

<a id="sym-1837500"></a>

## HwTransformVectorNode::getWorldToModelMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 45 · function

```
const string & HwTransformVectorNode::getWorldToModelMatrix() const
```

Границы Ctags · строки 45–45

```
45 Возвращает HW::T_WORLD_INVERSE_MATRIX
```

<a id="sym-1837501"></a>

## HwTransformVectorNode::getHomogeneousCoordinate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 46 · function

```
string HwTransformVectorNode::getHomogeneousCoordinate() const
```

AST · строки 46–46

```
46 Возвращает "0.0"
```

<a id="sym-1837502"></a>

## HwTransformPointNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 53 · prototype

```
ShaderNodeImplPtr HwTransformPointNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837503"></a>

## HwTransformPointNode::getHomogeneousCoordinate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 56 · function

```
string HwTransformPointNode::getHomogeneousCoordinate() const
```

AST · строки 56–56

```
56 Возвращает "1.0"
```

<a id="sym-1837504"></a>

## HwTransformNormalNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 63 · prototype

```
ShaderNodeImplPtr HwTransformNormalNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837505"></a>

## HwTransformNormalNode::getModelToWorldMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 66 · function

```
const string & HwTransformNormalNode::getModelToWorldMatrix() const
```

Границы Ctags · строки 66–66

```
66 Возвращает HW::T_WORLD_INVERSE_TRANSPOSE_MATRIX
```

<a id="sym-1837506"></a>

## HwTransformNormalNode::getWorldToModelMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 67 · function

```
const string & HwTransformNormalNode::getWorldToModelMatrix() const
```

Границы Ctags · строки 67–67

```
67 Возвращает HW::T_WORLD_TRANSPOSE_MATRIX
```

<a id="sym-1837507"></a>

## HwTransformNormalNode::getHomogeneousCoordinate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 68 · function

```
string HwTransformNormalNode::getHomogeneousCoordinate() const
```

AST · строки 68–68

```
68 Возвращает "0.0"
```

<a id="sym-1837508"></a>

## HwTransformNormalNode::shouldNormalize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwTransformNode.h, строка 69 · function

```
bool HwTransformNormalNode::shouldNormalize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-1837509"></a>

## HwViewDirectionNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwViewDirectionNode.h, строка 17 · prototype

```
ShaderNodeImplPtr HwViewDirectionNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837510"></a>

## HwViewDirectionNode::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwViewDirectionNode.h, строка 19 · prototype

```
void HwViewDirectionNode::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837511"></a>

## HwViewDirectionNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/HwViewDirectionNode.h, строка 21 · prototype

```
void HwViewDirectionNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837512"></a>

## MaterialNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/MaterialNode.h, строка 19 · prototype

```
ShaderNodeImplPtr MaterialNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837513"></a>

## MaterialNode::addClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/MaterialNode.h, строка 21 · prototype

```
void MaterialNode::addClassification(ShaderNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837514"></a>

## MaterialNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/MaterialNode.h, строка 22 · prototype

```
void MaterialNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837515"></a>

## OcioNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/OcioNode.h, строка 28 · prototype

```
ShaderNodeImplPtr OcioNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837516"></a>

## OcioNode::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/OcioNode.h, строка 30 · prototype

```
void OcioNode::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837517"></a>

## OcioNode::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/OcioNode.h, строка 32 · prototype

```
void OcioNode::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837518"></a>

## OcioNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/OcioNode.h, строка 35 · prototype

```
void OcioNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837519"></a>

## OcioNode::getFunctionName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/OcioNode.h, строка 39 · prototype

```
string OcioNode::getFunctionName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837520"></a>

## SourceCodeNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/SourceCodeNode.h, строка 22 · prototype

```
ShaderNodeImplPtr SourceCodeNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837521"></a>

## SourceCodeNode::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/SourceCodeNode.h, строка 24 · prototype

```
void SourceCodeNode::initialize(const InterfaceElement & element,GenContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837522"></a>

## SourceCodeNode::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/SourceCodeNode.h, строка 25 · prototype

```
void SourceCodeNode::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837523"></a>

## SourceCodeNode::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/SourceCodeNode.h, строка 26 · prototype

```
void SourceCodeNode::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837524"></a>

## SourceCodeNode::resolveSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Nodes/SourceCodeNode.h, строка 30 · prototype

```
void SourceCodeNode::resolveSourceCode(const InterfaceElement & element,GenContext & context)
```

Комментарий исходника

```
Resolve the source file and read the source code during the initialization of the node.
```

<a id="sym-1837525"></a>

## OcioColorManagementSystem::~OcioColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 33 · prototype

```
OcioColorManagementSystem::~OcioColorManagementSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837526"></a>

## OcioColorManagementSystem::createFromEnv

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 36 · prototype

```
OcioColorManagementSystemPtr OcioColorManagementSystem::createFromEnv(string target)
```

Комментарий исходника

```
Create a new OcioColorManagementSystem using using the OCIO environment variable.
```

<a id="sym-1837527"></a>

## OcioColorManagementSystem::createFromFile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 39 · prototype

```
OcioColorManagementSystemPtr OcioColorManagementSystem::createFromFile(const string & filename,string target)
```

Комментарий исходника

```
Create a new OcioColorManagementSystem using a specific OCIO config file.
```

<a id="sym-1837528"></a>

## OcioColorManagementSystem::createFromBuiltinConfig

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 42 · prototype

```
OcioColorManagementSystemPtr OcioColorManagementSystem::createFromBuiltinConfig(const string & configName,string target)
```

Комментарий исходника

```
Create a new OcioColorManagementSystem using an OCIO built-in config.
```

<a id="sym-1837529"></a>

## OcioColorManagementSystem::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 45 · prototype

```
const string & OcioColorManagementSystem::getName() const
```

Комментарий исходника

```
Return the OcioColorManagementSystem name
```

<a id="sym-1837530"></a>

## OcioColorManagementSystem::hasImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 48 · prototype

```
bool OcioColorManagementSystem::hasImplementation(const string & implName) const
```

Комментарий исходника

```
Can the CMS create a shader node implementation for one of its registered CMS transforms
```

<a id="sym-1837531"></a>

## OcioColorManagementSystem::createImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 51 · prototype

```
ShaderNodeImplPtr OcioColorManagementSystem::createImplementation(const string & implName) const
```

Комментарий исходника

```
Create an OCIO node
```

<a id="sym-1837532"></a>

## OcioColorManagementSystem::getGpuProcessorCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 54 · prototype

```
string OcioColorManagementSystem::getGpuProcessorCode(const string & implName,const string & functionName) const
```

Комментарий исходника

```
Returns shader text for an implementation
```

<a id="sym-1837533"></a>

## OcioColorManagementSystem::getNodeDef

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 64 · prototype

```
NodeDefPtr OcioColorManagementSystem::getNodeDef(const ColorSpaceTransform & transform) const
```

Комментарий исходника

```
Returns a nodedef for a given transform
```

<a id="sym-1837534"></a>

## OcioColorManagementSystem::getSupportedColorSpaceName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 68 · prototype

```
const char * OcioColorManagementSystem::getSupportedColorSpaceName(const char * colorSpace) const
```

Комментарий исходника

```
Looks for a valid color space name, either in the current config, or using built-in
color spaces to find an equivalent one.
```

<a id="sym-1837535"></a>

## OcioColorManagementSystem::OcioColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/OcioColorManagementSystem.h, строка 71 · prototype

```
OcioColorManagementSystem::OcioColorManagementSystem(OcioColorManagementSystemImpl *)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837536"></a>

## Shader::Shader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 36 · prototype

```
Shader::Shader(const string & name,ShaderGraphPtr graph)
```

Комментарий исходника

```
Constructor
```

<a id="sym-1837537"></a>

## Shader::~Shader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 39 · function

```
Shader::~Shader()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1837538"></a>

## Shader::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 42 · function

```
const string & Shader::getName() const
```

Границы Ctags · строки 42–42

```
42 Возвращает _name
```

<a id="sym-1837539"></a>

## Shader::numStages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 45 · function

```
size_t Shader::numStages() const
```

Возвращает результат _stages.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает _stages.size()
```

<a id="sym-1837540"></a>

## Shader::getStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 48 · prototype

```
ShaderStage & Shader::getStage(size_t index)
```

Комментарий исходника

```
Return a stage by index.
```

<a id="sym-1837541"></a>

## Shader::getStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 51 · prototype

```
const ShaderStage & Shader::getStage(size_t index) const
```

Комментарий исходника

```
Return a stage by index.
```

<a id="sym-1837542"></a>

## Shader::hasStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 54 · prototype

```
bool Shader::hasStage(const string & name)
```

Комментарий исходника

```
Return if stage exists.
```

<a id="sym-1837543"></a>

## Shader::getStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 57 · prototype

```
ShaderStage & Shader::getStage(const string & name)
```

Комментарий исходника

```
Return a stage by name.
```

<a id="sym-1837544"></a>

## Shader::getStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 60 · prototype

```
const ShaderStage & Shader::getStage(const string & name) const
```

Комментарий исходника

```
Return a stage by name.
```

<a id="sym-1837545"></a>

## Shader::hasAttribute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 63 · function

```
bool Shader::hasAttribute(const string & attrib) const
```

AST · строки 63–66

```
65 Возвращает _attributeMap.count(attrib) != 0
```

<a id="sym-1837546"></a>

## Shader::getAttribute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 70 · function

```
ValuePtr Shader::getAttribute(const string & attrib) const
```

AST · строки 70–74

```
72 Объявляет — auto it = _attributeMap.find(attrib);
73 Возвращает it != _attributeMap.end() ? it->second : nullptr
```

<a id="sym-1837547"></a>

## Shader::setAttribute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 77 · function

```
void Shader::setAttribute(const string & attrib,ValuePtr value)
```

AST · строки 77–80

```
79 Записывает в _attributeMap[attrib] значение value
```

<a id="sym-1837548"></a>

## Shader::setAttribute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 83 · function

```
void Shader::setAttribute(const string & attrib)
```

AST · строки 83–86

```
85 Записывает в _attributeMap[attrib] значение Value::createValue<bool>(true)
```

<a id="sym-1837549"></a>

## Shader::getGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 89 · function

```
const ShaderGraph & Shader::getGraph() const
```

Границы Ctags · строки 89–89

```
89 Возвращает *_graph
```

<a id="sym-1837550"></a>

## Shader::getGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 92 · function

```
ShaderGraph & Shader::getGraph()
```

Границы Ctags · строки 92–92

```
92 Возвращает *_graph
```

<a id="sym-1837551"></a>

## Shader::hasClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 95 · function

```
bool Shader::hasClassification(unsigned int c) const
```

Возвращает результат _graph->hasClassification с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает _graph->hasClassification(c)
```

<a id="sym-1837552"></a>

## Shader::setSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 98 · function

```
void Shader::setSourceCode(const string & code,const string & stage=Stage::PIXEL)
```

AST · строки 98–98

```
98 Вызывает getStage(stage).setSourceCode(code)
```

<a id="sym-1837553"></a>

## Shader::getSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 101 · function

```
const string & Shader::getSourceCode(const string & stage=Stage::PIXEL) const
```

Границы Ctags · строки 101–101

```
101 Возвращает getStage(stage).getSourceCode()
```

<a id="sym-1837554"></a>

## Shader::createStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Shader.h, строка 105 · prototype

```
ShaderStagePtr Shader::createStage(const string & name,ConstSyntaxPtr syntax)
```

Комментарий исходника

```
Create a new stage in the shader.
```

<a id="sym-1837555"></a>

## ShaderGenerator::~ShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 34 · function

```
ShaderGenerator::~ShaderGenerator()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1837556"></a>

## ShaderGenerator::getTarget

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 37 · function

```
const string & ShaderGenerator::getTarget() const
```

Границы Ctags · строки 37–40

```
39 Возвращает EMPTY_STRING
```

<a id="sym-1837557"></a>

## ShaderGenerator::generate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 44 · function

```
ShaderPtr ShaderGenerator::generate(const string &,ElementPtr,GenContext &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–47

```
46 Возвращает nullptr
```

<a id="sym-1837558"></a>

## ShaderGenerator::emitScopeBegin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 50 · prototype

```
void ShaderGenerator::emitScopeBegin(ShaderStage & stage,Syntax::Punctuation punc=Syntax::CURLY_BRACKETS) const
```

Комментарий исходника

```
Start a new scope using the given bracket type.
```

<a id="sym-1837559"></a>

## ShaderGenerator::emitScopeEnd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 53 · prototype

```
void ShaderGenerator::emitScopeEnd(ShaderStage & stage,bool semicolon=false,bool newline=true) const
```

Комментарий исходника

```
End the current scope.
```

<a id="sym-1837560"></a>

## ShaderGenerator::emitLineBegin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 56 · prototype

```
void ShaderGenerator::emitLineBegin(ShaderStage & stage) const
```

Комментарий исходника

```
Start a new line.
```

<a id="sym-1837561"></a>

## ShaderGenerator::emitLineEnd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 59 · prototype

```
void ShaderGenerator::emitLineEnd(ShaderStage & stage,bool semicolon=true) const
```

Комментарий исходника

```
End the current line.
```

<a id="sym-1837562"></a>

## ShaderGenerator::emitLineBreak

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 62 · prototype

```
void ShaderGenerator::emitLineBreak(ShaderStage & stage) const
```

Комментарий исходника

```
Add a line break.
```

<a id="sym-1837563"></a>

## ShaderGenerator::emitString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 65 · prototype

```
void ShaderGenerator::emitString(const string & str,ShaderStage & stage) const
```

Комментарий исходника

```
Add a string.
```

<a id="sym-1837564"></a>

## ShaderGenerator::emitLine

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 68 · prototype

```
void ShaderGenerator::emitLine(const string & str,ShaderStage & stage,bool semicolon=true) const
```

Комментарий исходника

```
Add a single line of code, optionally appending a semicolon.
```

<a id="sym-1837565"></a>

## ShaderGenerator::emitComment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 71 · prototype

```
void ShaderGenerator::emitComment(const string & str,ShaderStage & stage) const
```

Комментарий исходника

```
Add a single line code comment.
```

<a id="sym-1837566"></a>

## ShaderGenerator::emitBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 74 · prototype

```
void ShaderGenerator::emitBlock(const string & str,const FilePath & sourceFilename,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add a block of code.
```

<a id="sym-1837567"></a>

## ShaderGenerator::emitLibraryInclude

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 79 · prototype

```
void ShaderGenerator::emitLibraryInclude(const FilePath & filename,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add the contents of a standard library include file if not already present.
The library file prefix of the given context, if any, will be prepended
to the given filename.
```

<a id="sym-1837568"></a>

## ShaderGenerator::emitValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 83 · function

```
void ShaderGenerator::emitValue(const T & value,ShaderStage & stage) const
```

AST · строки 83–86

```
85 Вызывает stage.addValue<T>(value)
```

<a id="sym-1837569"></a>

## ShaderGenerator::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 89 · prototype

```
void ShaderGenerator::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add the function definition for a single node.
```

<a id="sym-1837570"></a>

## ShaderGenerator::emitFunctionDefinitionParameter

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 92 · prototype

```
void ShaderGenerator::emitFunctionDefinitionParameter(const ShaderPort * shaderPort,bool isOutput,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit the connected variable name for an input and output in a function definition (Used by CompoundNode)
```

<a id="sym-1837571"></a>

## ShaderGenerator::emitFunctionDefinitions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 95 · prototype

```
void ShaderGenerator::emitFunctionDefinitions(const ShaderGraph & graph,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add all function definitions for a graph.
```

<a id="sym-1837572"></a>

## ShaderGenerator::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 98 · prototype

```
void ShaderGenerator::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Add the function call for a single node.
```

<a id="sym-1837573"></a>

## ShaderGenerator::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 99 · prototype

```
void ShaderGenerator::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage,bool checkScope) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837574"></a>

## ShaderGenerator::emitFunctionCalls

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 103 · prototype

```
void ShaderGenerator::emitFunctionCalls(const ShaderGraph & graph,GenContext & context,ShaderStage & stage,uint32_t classification=0u) const
```

Комментарий исходника

```
Add all function calls for a graph. If a classification mask is given only functions for
nodes matching this classification will be emitted.
```

<a id="sym-1837575"></a>

## ShaderGenerator::emitDependentFunctionCalls

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 108 · prototype

```
void ShaderGenerator::emitDependentFunctionCalls(const ShaderNode & node,GenContext & context,ShaderStage & stage,uint32_t classification=0u) const
```

Комментарий исходника

```
Add function calls for nodes connected directly upstream from the given node.
If a classification mask is given only functions for nodes matching this classification
will be emitted.
```

<a id="sym-1837576"></a>

## ShaderGenerator::emitFunctionBodyBegin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 111 · prototype

```
void ShaderGenerator::emitFunctionBodyBegin(const ShaderNode & node,GenContext & context,ShaderStage & stage,Syntax::Punctuation punc=Syntax::CURLY_BRACKETS) const
```

Комментарий исходника

```
Emit code for starting a new function body.
```

<a id="sym-1837577"></a>

## ShaderGenerator::emitFunctionBodyEnd

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 114 · prototype

```
void ShaderGenerator::emitFunctionBodyEnd(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit code for ending a function body.
```

<a id="sym-1837578"></a>

## ShaderGenerator::emitTypeDefinitions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 117 · prototype

```
void ShaderGenerator::emitTypeDefinitions(GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit type definitions for all data types that needs it.
```

<a id="sym-1837579"></a>

## ShaderGenerator::emitInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 121 · prototype

```
void ShaderGenerator::emitInput(const ShaderInput * input,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit the connected variable name for an input,
or constant value if the port is not connected
```

<a id="sym-1837580"></a>

## ShaderGenerator::emitOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 125 · prototype

```
void ShaderGenerator::emitOutput(const ShaderOutput * output,bool includeType,bool assignValue,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit the output variable name for an output, optionally including it's type
and default value assignment.
```

<a id="sym-1837581"></a>

## ShaderGenerator::emitVariableDeclarations

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 134 · prototype

```
void ShaderGenerator::emitVariableDeclarations(const VariableBlock & block,const string & qualifier,const string & separator,GenContext & context,ShaderStage & stage,bool assignValue=true) const
```

Комментарий исходника

```
Emit definitions for all shader variables in a block.
@param block Block to emit.
@param qualifier Optional qualifier to add before the variable declaration.
@param separator Separator to use between the declarations.
@param context Context for generation.
@param stage The stage to emit code into.
@param assignValue If true the variables are initialized with their value.
```

<a id="sym-1837582"></a>

## ShaderGenerator::emitVariableDeclaration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 143 · prototype

```
void ShaderGenerator::emitVariableDeclaration(const ShaderPort * variable,const string & qualifier,GenContext & context,ShaderStage & stage,bool assignValue=true) const
```

Комментарий исходника

```
Emit definition of a single shader variable.
@param variable Shader port representing the variable.
@param qualifier Optional qualifier to add before the variable declaration.
@param context Context for generation.
@param stage The stage to emit code into.
@param assignValue If true the variable is initialized with its value.
```

<a id="sym-1837583"></a>

## ShaderGenerator::nodeNeedsClosureData

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 147 · function

```
bool ShaderGenerator::nodeNeedsClosureData(const ShaderNode &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–147

```
147 Возвращает false
```

<a id="sym-1837584"></a>

## ShaderGenerator::getUpstreamResult

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 150 · prototype

```
string ShaderGenerator::getUpstreamResult(const ShaderInput * input,GenContext & context) const
```

Комментарий исходника

```
Return the result of an upstream connection or value for an input.
```

<a id="sym-1837585"></a>

## ShaderGenerator::getSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 153 · function

```
const Syntax & ShaderGenerator::getSyntax() const
```

Границы Ctags · строки 153–153

```
153 Возвращает *_syntax
```

<a id="sym-1837586"></a>

## ShaderGenerator::registerImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 156 · prototype

```
void ShaderGenerator::registerImplementation(const string & name,CreatorFunction<ShaderNodeImpl> creator)
```

Комментарий исходника

```
Register a shader node implementation for a given implementation element name
```

<a id="sym-1837587"></a>

## ShaderGenerator::registerImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 159 · prototype

```
void ShaderGenerator::registerImplementation(const StringVec & nameVec,CreatorFunction<ShaderNodeImpl> creator)
```

Комментарий исходника

```
Register a shader node implementation for a given set of implementation element names
```

<a id="sym-1837588"></a>

## ShaderGenerator::implementationRegistered

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 162 · prototype

```
bool ShaderGenerator::implementationRegistered(const string & name) const
```

Комментарий исходника

```
Determine if a shader node implementation has been registered for a given implementation element name
```

<a id="sym-1837589"></a>

## ShaderGenerator::getImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 165 · prototype

```
ShaderNodeImplPtr ShaderGenerator::getImplementation(const NodeDef & nodedef,GenContext & context) const
```

Комментарий исходника

```
Return a registered shader node implementation for the given nodedef.
```

<a id="sym-1837590"></a>

## ShaderGenerator::setColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 168 · function

```
void ShaderGenerator::setColorManagementSystem(ColorManagementSystemPtr colorManagementSystem)
```

Выполняет присваивание _colorManagementSystem из colorManagementSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в _colorManagementSystem значение colorManagementSystem
```

<a id="sym-1837591"></a>

## ShaderGenerator::getColorManagementSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 174 · function

```
ColorManagementSystemPtr ShaderGenerator::getColorManagementSystem() const
```

AST · строки 174–177

```
176 Возвращает _colorManagementSystem
```

<a id="sym-1837592"></a>

## ShaderGenerator::setUnitSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 180 · function

```
void ShaderGenerator::setUnitSystem(UnitSystemPtr unitSystem)
```

Выполняет присваивание _unitSystem из unitSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в _unitSystem значение unitSystem
```

<a id="sym-1837593"></a>

## ShaderGenerator::getUnitSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 186 · function

```
UnitSystemPtr ShaderGenerator::getUnitSystem() const
```

AST · строки 186–189

```
188 Возвращает _unitSystem
```

<a id="sym-1837594"></a>

## ShaderGenerator::getTypeSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 192 · function

```
TypeSystemPtr ShaderGenerator::getTypeSystem() const
```

AST · строки 192–195

```
194 Возвращает _typeSystem
```

<a id="sym-1837595"></a>

## ShaderGenerator::getTokenSubstitutions

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 198 · function

```
const StringMap & ShaderGenerator::getTokenSubstitutions() const
```

Границы Ctags · строки 198–201

```
200 Возвращает _tokenSubstitutions
```

<a id="sym-1837596"></a>

## ShaderGenerator::registerTypeDefs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 204 · prototype

```
void ShaderGenerator::registerTypeDefs(const DocumentPtr & doc)
```

Комментарий исходника

```
Register type definitions from the document.
```

<a id="sym-1837597"></a>

## ShaderGenerator::registerShaderMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 215 · prototype

```
void ShaderGenerator::registerShaderMetadata(const DocumentPtr & doc,GenContext & context) const
```

Комментарий исходника

```
Register metadata that should be exported to the generated shaders.
Supported metadata includes standard UI attributes like "uiname", "uifolder",
"uimin", "uimax", etc.
But it is also extendable by defining custom attributes using AttributeDefs.
Any AttributeDef in the given document with exportable="true" will be
exported as shader metadata when found on nodes during shader generation.
Derived shader generators may override this method to change the registration.
Applications must explicitly call this method before shader generation to enable
export of metadata.
```

<a id="sym-1837598"></a>

## ShaderGenerator::getLightDataTypevarString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 218 · function

```
const string & ShaderGenerator::getLightDataTypevarString() const
```

Границы Ctags · строки 218–218

```
218 Возвращает LIGHTDATA_TYPEVAR_STRING
```

<a id="sym-1837599"></a>

## ShaderGenerator::ShaderGenerator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 222 · prototype

```
ShaderGenerator::ShaderGenerator(TypeSystemPtr typeSystem,SyntaxPtr syntax)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837600"></a>

## ShaderGenerator::createStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 225 · prototype

```
ShaderStagePtr ShaderGenerator::createStage(const string & name,Shader & shader) const
```

Комментарий исходника

```
Create a new stage in a shader.
```

<a id="sym-1837601"></a>

## ShaderGenerator::setFunctionName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 228 · function

```
void ShaderGenerator::setFunctionName(const string & functionName,ShaderStage & stage) const
```

Передаёт управление stage.setFunctionName с аргументами functionName. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает stage.setFunctionName(functionName)
```

<a id="sym-1837602"></a>

## ShaderGenerator::replaceTokens

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 234 · prototype

```
void ShaderGenerator::replaceTokens(const StringMap & substitutions,ShaderStage & stage) const
```

Комментарий исходника

```
Replace tokens with identifiers according to the given substitutions map.
```

<a id="sym-1837603"></a>

## ShaderGenerator::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGenerator.h, строка 238 · prototype

```
void ShaderGenerator::createVariables(ShaderGraphPtr graph,GenContext & context,Shader & shader) const
```

Комментарий исходника

```
Create shader variables (e.g. uniforms, inputs and outputs) for
nodes that require input data from the application.
```

<a id="sym-1837604"></a>

## ShaderGraph::ShaderGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 47 · prototype

```
ShaderGraph::ShaderGraph(const ShaderGraph * parent,const string & name,ConstDocumentPtr document,const StringSet & reservedWords)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837605"></a>

## ShaderGraph::~ShaderGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 50 · function

```
ShaderGraph::~ShaderGraph()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1837606"></a>

## ShaderGraph::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 54 · prototype

```
ShaderGraphPtr ShaderGraph::create(const ShaderGraph * parent,const string & name,ElementPtr element,GenContext & context)
```

Комментарий исходника

```
Create a new shader graph from an element.
Supported elements are outputs and shader nodes.
```

<a id="sym-1837607"></a>

## ShaderGraph::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 58 · prototype

```
ShaderGraphPtr ShaderGraph::create(const ShaderGraph * parent,const NodeGraph & nodeGraph,GenContext & context)
```

Комментарий исходника

```
Create a new shader graph from a nodegraph.
```

<a id="sym-1837608"></a>

## ShaderGraph::isAGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 62 · function

```
bool ShaderGraph::isAGraph() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1837609"></a>

## ShaderGraph::getNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 65 · prototype

```
ShaderNode * ShaderGraph::getNode(const string & name)
```

Комментарий исходника

```
Get an internal node by name
```

<a id="sym-1837610"></a>

## ShaderGraph::getNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 68 · prototype

```
const ShaderNode * ShaderGraph::getNode(const string & name) const
```

Комментарий исходника

```
Get an internal node by name
```

<a id="sym-1837611"></a>

## ShaderGraph::getNodes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 71 · function

```
const vector<ShaderNode * > & ShaderGraph::getNodes() const
```

Границы Ctags · строки 71–71

```
71 Возвращает _nodeOrder
```

<a id="sym-1837612"></a>

## ShaderGraph::numInputSockets

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 74 · function

```
size_t ShaderGraph::numInputSockets() const
```

Возвращает результат numOutputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает numOutputs()
```

<a id="sym-1837613"></a>

## ShaderGraph::numOutputSockets

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 77 · function

```
size_t ShaderGraph::numOutputSockets() const
```

Возвращает результат numInputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает numInputs()
```

<a id="sym-1837614"></a>

## ShaderGraph::getInputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 80 · function

```
ShaderGraphInputSocket * ShaderGraph::getInputSocket(size_t index)
```

Возвращает результат getOutput с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает getOutput(index)
```

<a id="sym-1837615"></a>

## ShaderGraph::getOutputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 81 · function

```
ShaderGraphOutputSocket * ShaderGraph::getOutputSocket(size_t index=0)
```

Возвращает результат getInput с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает getInput(index)
```

<a id="sym-1837616"></a>

## ShaderGraph::getInputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 82 · function

```
const ShaderGraphInputSocket * ShaderGraph::getInputSocket(size_t index) const
```

Возвращает результат getOutput с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает getOutput(index)
```

<a id="sym-1837617"></a>

## ShaderGraph::getOutputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 83 · function

```
const ShaderGraphOutputSocket * ShaderGraph::getOutputSocket(size_t index=0) const
```

Возвращает результат getInput с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает getInput(index)
```

<a id="sym-1837618"></a>

## ShaderGraph::getInputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 86 · function

```
ShaderGraphInputSocket * ShaderGraph::getInputSocket(const string & name)
```

Возвращает результат getOutput с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает getOutput(name)
```

<a id="sym-1837619"></a>

## ShaderGraph::getOutputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 87 · function

```
ShaderGraphOutputSocket * ShaderGraph::getOutputSocket(const string & name)
```

Возвращает результат getInput с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает getInput(name)
```

<a id="sym-1837620"></a>

## ShaderGraph::getInputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 88 · function

```
const ShaderGraphInputSocket * ShaderGraph::getInputSocket(const string & name) const
```

Возвращает результат getOutput с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает getOutput(name)
```

<a id="sym-1837621"></a>

## ShaderGraph::getOutputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 89 · function

```
const ShaderGraphOutputSocket * ShaderGraph::getOutputSocket(const string & name) const
```

Возвращает результат getInput с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает getInput(name)
```

<a id="sym-1837622"></a>

## ShaderGraph::getInputSockets

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 92 · function

```
const vector<ShaderGraphInputSocket * > & ShaderGraph::getInputSockets() const
```

Границы Ctags · строки 92–92

```
92 Возвращает _outputOrder
```

<a id="sym-1837623"></a>

## ShaderGraph::getOutputSockets

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 93 · function

```
const vector<ShaderGraphOutputSocket * > & ShaderGraph::getOutputSockets() const
```

Границы Ctags · строки 93–93

```
93 Возвращает _inputOrder
```

<a id="sym-1837624"></a>

## ShaderGraph::applyInputTransforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 96 · prototype

```
void ShaderGraph::applyInputTransforms(ConstNodePtr node,ShaderNodePtr shaderNode,GenContext & context)
```

Комментарий исходника

```
Apply color and unit transforms to each input of a node.
```

<a id="sym-1837625"></a>

## ShaderGraph::createNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 99 · prototype

```
ShaderNode * ShaderGraph::createNode(ConstNodePtr node,GenContext & context)
```

Комментарий исходника

```
Create a new node in the graph
```

<a id="sym-1837626"></a>

## ShaderGraph::addInputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 102 · prototype

```
ShaderGraphInputSocket * ShaderGraph::addInputSocket(const string & name,TypeDesc type)
```

Комментарий исходника

```
Add input sockets
```

<a id="sym-1837627"></a>

## ShaderGraph::addInputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 103 · function

```
ShaderGraphInputSocket * ShaderGraph::addInputSocket(const string & name,const TypeDesc * type)
```

Возвращает результат addInputSocket с аргументами name, *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает addInputSocket(name, *type)
```

<a id="sym-1837628"></a>

## ShaderGraph::addOutputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 106 · prototype

```
ShaderGraphOutputSocket * ShaderGraph::addOutputSocket(const string & name,TypeDesc type)
```

Комментарий исходника

```
Add output sockets
```

<a id="sym-1837629"></a>

## ShaderGraph::addOutputSocket

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 107 · function

```
ShaderGraphOutputSocket * ShaderGraph::addOutputSocket(const string & name,const TypeDesc * type)
```

Возвращает результат addOutputSocket с аргументами name, *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает addOutputSocket(name, *type)
```

<a id="sym-1837630"></a>

## ShaderGraph::addDefaultGeomNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 110 · prototype

```
void ShaderGraph::addDefaultGeomNode(ShaderInput * input,const GeomPropDef & geomprop,GenContext & context)
```

Комментарий исходника

```
Add a default geometric node and connect to the given input.
```

<a id="sym-1837631"></a>

## ShaderGraph::topologicalSort

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 113 · prototype

```
void ShaderGraph::topologicalSort()
```

Комментарий исходника

```
Sort the nodes in topological order.
```

<a id="sym-1837632"></a>

## ShaderGraph::traverseUpstream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 116 · prototype

```
ShaderGraphEdgeIterator ShaderGraph::traverseUpstream(ShaderOutput * output)
```

Комментарий исходника

```
Return an iterator for traversal upstream from the given output
```

<a id="sym-1837633"></a>

## ShaderGraph::getIdentifierMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 119 · function

```
IdentifierMap & ShaderGraph::getIdentifierMap()
```

Границы Ctags · строки 119–119

```
119 Возвращает _identifiers
```

<a id="sym-1837634"></a>

## ShaderGraph::createConnectedNodes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 127 · prototype

```
void ShaderGraph::createConnectedNodes(const ElementPtr & downstreamElement,const ElementPtr & upstreamElement,ElementPtr connectingElement,GenContext & context)
```

Комментарий исходника

```
Create node connections corresponding to the connection between a pair of elements.
@param downstreamElement Element representing the node to connect to.
@param upstreamElement Element representing the node to connect from
@param connectingElement If non-null, specifies the element on on the downstream node to connect to.
@param context Context for generation.
```

<a id="sym-1837635"></a>

## ShaderGraph::addNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 133 · prototype

```
void ShaderGraph::addNode(ShaderNodePtr node)
```

Комментарий исходника

```
Add a node to the graph
```

<a id="sym-1837636"></a>

## ShaderGraph::addInputSockets

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 136 · prototype

```
void ShaderGraph::addInputSockets(const InterfaceElement & elem,GenContext & context)
```

Комментарий исходника

```
Add input sockets from an interface element (nodedef, nodegraph or node)
```

<a id="sym-1837637"></a>

## ShaderGraph::addOutputSockets

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 139 · prototype

```
void ShaderGraph::addOutputSockets(const InterfaceElement & elem,GenContext & context)
```

Комментарий исходника

```
Add output sockets from an interface element (nodedef, nodegraph or node)
```

<a id="sym-1837638"></a>

## ShaderGraph::addUpstreamDependencies

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 144 · prototype

```
void ShaderGraph::addUpstreamDependencies(const Element & root,GenContext & context)
```

Комментарий исходника

```
Traverse from the given root element and add all dependencies upstream.
The traversal is done in the context of a material, if given, to include
bind input elements in the traversal.
```

<a id="sym-1837639"></a>

## ShaderGraph::addColorTransformNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 147 · prototype

```
void ShaderGraph::addColorTransformNode(ShaderInput * input,const ColorSpaceTransform & transform,GenContext & context)
```

Комментарий исходника

```
Add a color transform node and connect to the given input.
```

<a id="sym-1837640"></a>

## ShaderGraph::addColorTransformNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 150 · prototype

```
void ShaderGraph::addColorTransformNode(ShaderOutput * output,const ColorSpaceTransform & transform,GenContext & context)
```

Комментарий исходника

```
Add a color transform node and connect to the given output.
```

<a id="sym-1837641"></a>

## ShaderGraph::addUnitTransformNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 153 · prototype

```
void ShaderGraph::addUnitTransformNode(ShaderInput * input,const UnitTransform & transform,GenContext & context)
```

Комментарий исходника

```
Add a unit transform node and connect to the given input.
```

<a id="sym-1837642"></a>

## ShaderGraph::addUnitTransformNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 156 · prototype

```
void ShaderGraph::addUnitTransformNode(ShaderOutput * output,const UnitTransform & transform,GenContext & context)
```

Комментарий исходника

```
Add a unit transform node and connect to the given output.
```

<a id="sym-1837643"></a>

## ShaderGraph::finalize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 159 · prototype

```
void ShaderGraph::finalize(GenContext & context)
```

Комментарий исходника

```
Perform all post-build operations on the graph.
```

<a id="sym-1837644"></a>

## ShaderGraph::optimize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 162 · prototype

```
void ShaderGraph::optimize()
```

Комментарий исходника

```
Optimize the graph, removing redundant paths.
```

<a id="sym-1837645"></a>

## ShaderGraph::bypass

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 167 · prototype

```
void ShaderGraph::bypass(ShaderNode * node,size_t inputIndex,size_t outputIndex=0)
```

Комментарий исходника

```
Bypass a node for a particular input and output,
effectively connecting the input's upstream connection
with the output's downstream connections.
```

<a id="sym-1837646"></a>

## ShaderGraph::setVariableNames

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 172 · prototype

```
void ShaderGraph::setVariableNames(GenContext & context)
```

Комментарий исходника

```
For inputs and outputs in the graph set the variable names to be used
in generated code. Making sure variable names are valid and unique
to avoid name conflicts during shader generation.
```

<a id="sym-1837647"></a>

## ShaderGraph::populateColorTransformMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 176 · prototype

```
void ShaderGraph::populateColorTransformMap(ColorManagementSystemPtr colorManagementSystem,ShaderPort * shaderPort,const string & sourceColorSpace,const string & targetColorSpace,bool asInput)
```

Комментарий исходника

```
Populate the color transform map for the given shader port, if the provided combination of
source and target color spaces are supported for its data type.
```

<a id="sym-1837648"></a>

## ShaderGraph::populateUnitTransformMap

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 181 · prototype

```
void ShaderGraph::populateUnitTransformMap(UnitSystemPtr unitSystem,ShaderPort * shaderPort,ValueElementPtr element,const string & targetUnitSpace,bool asInput)
```

Комментарий исходника

```
Populates the appropriate unit transform map if the provided input/parameter or output
has a unit attribute and is of the supported type
```

<a id="sym-1837649"></a>

## ShaderGraph::disconnect

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 184 · prototype

```
void ShaderGraph::disconnect(ShaderNode * node) const
```

Комментарий исходника

```
Break all connections on a node
```

<a id="sym-1837650"></a>

## ShaderGraphEdge::ShaderGraphEdge

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 207 · function

```
ShaderGraphEdge::ShaderGraphEdge(ShaderOutput * up,ShaderInput * down)
```

AST · строки 207–211

```
207 Инициализирует — : upstream(up), downstream(down)
210 Пустое тело функции.
```

<a id="sym-1837651"></a>

## ShaderGraphEdge::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 213 · function

```
bool ShaderGraphEdge::operator ==(const ShaderGraphEdge & rhs) const
```

AST · строки 213–216

```
215 Возвращает upstream == rhs.upstream && downstream == rhs.downstream
```

<a id="sym-1837652"></a>

## ShaderGraphEdge::operator !=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 218 · function

```
bool ShaderGraphEdge::operator !=(const ShaderGraphEdge & rhs) const
```

AST · строки 218–221

```
220 Возвращает !(*this == rhs)
```

<a id="sym-1837653"></a>

## ShaderGraphEdge::operator <

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 223 · function

```
bool ShaderGraphEdge::operator <(const ShaderGraphEdge & rhs) const
```

AST · строки 223–226

```
225 Возвращает std::tie(upstream, downstream) < std::tie(rhs.upstream, rhs.downstream)
```

<a id="sym-1837654"></a>

## ShaderGraphEdgeIterator::ShaderGraphEdgeIterator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 237 · prototype

```
ShaderGraphEdgeIterator::ShaderGraphEdgeIterator(ShaderOutput * output)
```

Вхождение вызова · строки 237–237

```
237 В теле другой функции вызывается ShaderGraphEdgeIterator(ShaderOutput* output). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837655"></a>

## ShaderGraphEdgeIterator::~ShaderGraphEdgeIterator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 238 · prototype

```
ShaderGraphEdgeIterator::~ShaderGraphEdgeIterator()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837656"></a>

## ShaderGraphEdgeIterator::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 240 · function

```
bool ShaderGraphEdgeIterator::operator ==(const ShaderGraphEdgeIterator & rhs) const
```

AST · строки 240–245

```
242 Возвращает _upstream == rhs._upstream && _downstream == rhs._downstream && _stack == rhs._stack
```

<a id="sym-1837657"></a>

## ShaderGraphEdgeIterator::operator !=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 246 · function

```
bool ShaderGraphEdgeIterator::operator !=(const ShaderGraphEdgeIterator & rhs) const
```

AST · строки 246–249

```
248 Возвращает !(*this == rhs)
```

<a id="sym-1837658"></a>

## ShaderGraphEdgeIterator::operator *

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 252 · function

```
ShaderGraphEdge ShaderGraphEdgeIterator::operator *() const
```

Возвращает результат ShaderGraphEdge с аргументами _upstream, _downstream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает ShaderGraphEdge(_upstream, _downstream)
```

<a id="sym-1837659"></a>

## ShaderGraphEdgeIterator::operator ++

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 259 · prototype

```
ShaderGraphEdgeIterator & ShaderGraphEdgeIterator::operator ++()
```

Комментарий исходника

```
Iterate to the next edge in the traversal.
@throws ExceptionFoundCycle if a cycle is encountered.
```

<a id="sym-1837660"></a>

## ShaderGraphEdgeIterator::begin

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 262 · function

```
ShaderGraphEdgeIterator & ShaderGraphEdgeIterator::begin()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 262–265

```
264 Возвращает *this
```

<a id="sym-1837661"></a>

## ShaderGraphEdgeIterator::end

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 268 · prototype

```
const ShaderGraphEdgeIterator & ShaderGraphEdgeIterator::end()
```

Комментарий исходника

```
Return the end iterator.
```

<a id="sym-1837662"></a>

## ShaderGraphEdgeIterator::extendPathUpstream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 271 · prototype

```
void ShaderGraphEdgeIterator::extendPathUpstream(ShaderOutput * upstream,ShaderInput * downstream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837663"></a>

## ShaderGraphEdgeIterator::returnPathDownstream

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 272 · prototype

```
void ShaderGraphEdgeIterator::returnPathDownstream(ShaderOutput * upstream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837664"></a>

## ShaderGraphEdgeIterator::skipOrMarkAsVisited

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderGraph.h, строка 273 · prototype

```
bool ShaderGraphEdgeIterator::skipOrMarkAsVisited(ShaderGraphEdge)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837665"></a>

## ShaderMetadata::ShaderMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 45 · function

```
ShaderMetadata::ShaderMetadata(const string & n,TypeDesc t,ValuePtr v=nullptr)
```

AST · строки 45–50

```
45 Инициализирует — : name(n), type(t), value(v)
49 Пустое тело функции.
```

<a id="sym-1837666"></a>

## ShaderMetadataRegistry::addMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 66 · function

```
void ShaderMetadataRegistry::addMetadata(const string & name,TypeDesc type,ValuePtr value=nullptr)
```

AST · строки 66–73

```
68 Если (_entryIndex.count(name) == 0)
70   Записывает в _entryIndex[name] значение _entries.size()
71   Вызывает _entries.emplace_back(name, type, value)
```

<a id="sym-1837667"></a>

## ShaderMetadataRegistry::findMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 77 · function

```
const ShaderMetadata * ShaderMetadataRegistry::findMetadata(const string & name) const
```

AST · строки 77–81

```
79 Объявляет — auto it = _entryIndex.find(name);
80 Возвращает it != _entryIndex.end() ? &_entries[it->second] : nullptr
```

<a id="sym-1837668"></a>

## ShaderMetadataRegistry::findMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 85 · function

```
ShaderMetadata * ShaderMetadataRegistry::findMetadata(const string & name)
```

AST · строки 85–89

```
87 Объявляет — auto it = _entryIndex.find(name);
88 Возвращает it != _entryIndex.end() ? &_entries[it->second] : nullptr
```

<a id="sym-1837669"></a>

## ShaderMetadataRegistry::getAllMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 92 · function

```
const ShaderMetadataVec & ShaderMetadataRegistry::getAllMetadata() const
```

Границы Ctags · строки 92–95

```
94 Возвращает _entries
```

<a id="sym-1837670"></a>

## ShaderMetadataRegistry::clear

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 98 · function

```
void ShaderMetadataRegistry::clear()
```

AST · строки 98–102

```
100 Вызывает _entryIndex.clear()
101 Вызывает _entries.clear()
```

<a id="sym-1837671"></a>

## ShaderPort::ShaderPort

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 126 · prototype

```
ShaderPort::ShaderPort(ShaderNode * node,TypeDesc type,const string & name,ValuePtr value=nullptr)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837672"></a>

## ShaderPort::getSelf

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 129 · function

```
ShaderPortPtr ShaderPort::getSelf()
```

Возвращает результат shared_from_this без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает shared_from_this()
```

<a id="sym-1837673"></a>

## ShaderPort::getNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 135 · function

```
ShaderNode * ShaderPort::getNode()
```

AST · строки 135–135

```
135 Возвращает _node
```

<a id="sym-1837674"></a>

## ShaderPort::getNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 138 · function

```
const ShaderNode * ShaderPort::getNode() const
```

AST · строки 138–138

```
138 Возвращает _node
```

<a id="sym-1837675"></a>

## ShaderPort::setType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 141 · function

```
void ShaderPort::setType(TypeDesc type)
```

Выполняет присваивание _type из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в _type значение type
```

<a id="sym-1837676"></a>

## ShaderPort::getType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 144 · function

```
TypeDesc ShaderPort::getType() const
```

AST · строки 144–144

```
144 Возвращает _type
```

<a id="sym-1837677"></a>

## ShaderPort::setName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 147 · function

```
void ShaderPort::setName(const string & name)
```

Выполняет присваивание _name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в _name значение name
```

<a id="sym-1837678"></a>

## ShaderPort::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 150 · function

```
const string & ShaderPort::getName() const
```

Границы Ctags · строки 150–150

```
150 Возвращает _name
```

<a id="sym-1837679"></a>

## ShaderPort::getFullName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 153 · prototype

```
string ShaderPort::getFullName() const
```

Комментарий исходника

```
Return the name of this port.
```

<a id="sym-1837680"></a>

## ShaderPort::setVariable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 156 · function

```
void ShaderPort::setVariable(const string & name)
```

Выполняет присваивание _variable из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в _variable значение name
```

<a id="sym-1837681"></a>

## ShaderPort::getVariable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 159 · function

```
const string & ShaderPort::getVariable() const
```

Границы Ctags · строки 159–159

```
159 Возвращает _variable
```

<a id="sym-1837682"></a>

## ShaderPort::setSemantic

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 162 · function

```
void ShaderPort::setSemantic(const string & semantic)
```

Выполняет присваивание _semantic из semantic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в _semantic значение semantic
```

<a id="sym-1837683"></a>

## ShaderPort::getSemantic

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 165 · function

```
const string & ShaderPort::getSemantic() const
```

Границы Ctags · строки 165–165

```
165 Возвращает _semantic
```

<a id="sym-1837684"></a>

## ShaderPort::setValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 168 · function

```
void ShaderPort::setValue(ValuePtr value)
```

Выполняет присваивание _value из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–168

```
168 Записывает в _value значение value
```

<a id="sym-1837685"></a>

## ShaderPort::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 171 · function

```
ValuePtr ShaderPort::getValue() const
```

AST · строки 171–171

```
171 Возвращает _value
```

<a id="sym-1837686"></a>

## ShaderPort::getValueString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 174 · prototype

```
string ShaderPort::getValueString() const
```

Комментарий исходника

```
Return the value set on this port as a string, or an empty string if there is no value.
```

<a id="sym-1837687"></a>

## ShaderPort::setColorSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 177 · function

```
void ShaderPort::setColorSpace(const string & colorspace)
```

Выполняет присваивание _colorspace из colorspace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в _colorspace значение colorspace
```

<a id="sym-1837688"></a>

## ShaderPort::getColorSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 180 · function

```
const string & ShaderPort::getColorSpace() const
```

Границы Ctags · строки 180–180

```
180 Возвращает _colorspace
```

<a id="sym-1837689"></a>

## ShaderPort::setUnit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 183 · function

```
void ShaderPort::setUnit(const string & unit)
```

Выполняет присваивание _unit из unit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–183

```
183 Записывает в _unit значение unit
```

<a id="sym-1837690"></a>

## ShaderPort::getUnit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 186 · function

```
const string & ShaderPort::getUnit() const
```

Границы Ctags · строки 186–186

```
186 Возвращает _unit
```

<a id="sym-1837691"></a>

## ShaderPort::setGeomProp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 190 · function

```
void ShaderPort::setGeomProp(const string & geomprop)
```

Выполняет присваивание _geomprop из geomprop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в _geomprop значение geomprop
```

<a id="sym-1837692"></a>

## ShaderPort::getGeomProp

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 193 · function

```
const string & ShaderPort::getGeomProp() const
```

Границы Ctags · строки 193–193

```
193 Возвращает _geomprop
```

<a id="sym-1837693"></a>

## ShaderPort::setPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 196 · function

```
void ShaderPort::setPath(const string & path)
```

Выполняет присваивание _path из path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в _path значение path
```

<a id="sym-1837694"></a>

## ShaderPort::getPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 199 · function

```
const string & ShaderPort::getPath() const
```

Границы Ctags · строки 199–199

```
199 Возвращает _path
```

<a id="sym-1837695"></a>

## ShaderPort::setFlags

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 202 · function

```
void ShaderPort::setFlags(uint32_t flags)
```

Выполняет присваивание _flags из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в _flags значение flags
```

<a id="sym-1837696"></a>

## ShaderPort::getFlags

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 205 · function

```
uint32_t ShaderPort::getFlags() const
```

AST · строки 205–205

```
205 Возвращает _flags
```

<a id="sym-1837697"></a>

## ShaderPort::setFlag

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 208 · function

```
void ShaderPort::setFlag(uint32_t flag,bool value)
```

AST · строки 208–211

```
210 Записывает в _flags значение value ? (_flags | flag) : (_flags & ~flag)
```

<a id="sym-1837698"></a>

## ShaderPort::getFlag

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 214 · function

```
bool ShaderPort::getFlag(uint32_t flag) const
```

AST · строки 214–217

```
216 Возвращает ((_flags & flag) != 0)
```

<a id="sym-1837699"></a>

## ShaderPort::setUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 220 · function

```
void ShaderPort::setUniform()
```

AST · строки 220–220

```
220 Обновляет _flags операцией |= с ShaderPortFlag::UNIFORM
```

<a id="sym-1837700"></a>

## ShaderPort::isUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 223 · function

```
bool ShaderPort::isUniform() const
```

AST · строки 223–223

```
223 Возвращает (_flags & ShaderPortFlag::UNIFORM) != 0
```

<a id="sym-1837701"></a>

## ShaderPort::setEmitted

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 226 · function

```
void ShaderPort::setEmitted()
```

AST · строки 226–226

```
226 Обновляет _flags операцией |= с ShaderPortFlag::EMITTED
```

<a id="sym-1837702"></a>

## ShaderPort::isEmitted

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 229 · function

```
bool ShaderPort::isEmitted() const
```

AST · строки 229–229

```
229 Возвращает (_flags & ShaderPortFlag::EMITTED) != 0
```

<a id="sym-1837703"></a>

## ShaderPort::setBindInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 232 · function

```
void ShaderPort::setBindInput()
```

AST · строки 232–232

```
232 Обновляет _flags операцией |= с ShaderPortFlag::BIND_INPUT
```

<a id="sym-1837704"></a>

## ShaderPort::isBindInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 235 · function

```
bool ShaderPort::isBindInput() const
```

AST · строки 235–235

```
235 Возвращает (_flags & ShaderPortFlag::BIND_INPUT) != 0
```

<a id="sym-1837705"></a>

## ShaderPort::setMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 238 · function

```
void ShaderPort::setMetadata(ShaderMetadataVecPtr metadata)
```

Выполняет присваивание _metadata из metadata. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–238

```
238 Записывает в _metadata значение metadata
```

<a id="sym-1837706"></a>

## ShaderPort::getMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 241 · function

```
ShaderMetadataVecPtr ShaderPort::getMetadata()
```

AST · строки 241–241

```
241 Возвращает _metadata
```

<a id="sym-1837707"></a>

## ShaderPort::getMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 244 · function

```
const ShaderMetadataVecPtr & ShaderPort::getMetadata() const
```

Границы Ctags · строки 244–244

```
244 Возвращает _metadata
```

<a id="sym-1837708"></a>

## ShaderInput::ShaderInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 266 · prototype

```
ShaderInput::ShaderInput(ShaderNode * node,TypeDesc type,const string & name)
```

Вхождение вызова · строки 266–266

```
266 В теле другой функции вызывается ShaderInput(ShaderNode* node, TypeDesc type, const string& name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837709"></a>

## ShaderInput::getConnection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 270 · function

```
ShaderOutput * ShaderInput::getConnection()
```

AST · строки 270–270

```
270 Возвращает _connection
```

<a id="sym-1837710"></a>

## ShaderInput::getConnection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 274 · function

```
const ShaderOutput * ShaderInput::getConnection() const
```

AST · строки 274–274

```
274 Возвращает _connection
```

<a id="sym-1837711"></a>

## ShaderInput::makeConnection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 277 · prototype

```
void ShaderInput::makeConnection(ShaderOutput * src)
```

Комментарий исходника

```
Make a connection from the given source output to this input.
```

<a id="sym-1837712"></a>

## ShaderInput::breakConnection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 280 · prototype

```
void ShaderInput::breakConnection()
```

Комментарий исходника

```
Break the connection to this input.
```

<a id="sym-1837713"></a>

## ShaderInput::getConnectedSibling

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 284 · prototype

```
ShaderNode * ShaderInput::getConnectedSibling() const
```

Комментарий исходника

```
Return the sibling node connected upstream,
or nullptr if there is no sibling upstream.
```

<a id="sym-1837714"></a>

## ShaderOutput::ShaderOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 297 · prototype

```
ShaderOutput::ShaderOutput(ShaderNode * node,TypeDesc type,const string & name)
```

Вхождение вызова · строки 297–297

```
297 В теле другой функции вызывается ShaderOutput(ShaderNode* node, TypeDesc type, const string& name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837715"></a>

## ShaderOutput::getConnections

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 301 · function

```
const ShaderInputVec & ShaderOutput::getConnections() const
```

Границы Ctags · строки 301–301

```
301 Возвращает _connections
```

<a id="sym-1837716"></a>

## ShaderOutput::makeConnection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 304 · prototype

```
void ShaderOutput::makeConnection(ShaderInput * dst)
```

Комментарий исходника

```
Make a connection from this output to the given input
```

<a id="sym-1837717"></a>

## ShaderOutput::breakConnection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 307 · prototype

```
void ShaderOutput::breakConnection(ShaderInput * dst)
```

Комментарий исходника

```
Break a connection from this output to the given input
```

<a id="sym-1837718"></a>

## ShaderOutput::breakConnections

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 310 · prototype

```
void ShaderOutput::breakConnections()
```

Комментарий исходника

```
Break all connections from this output
```

<a id="sym-1837719"></a>

## ShaderNode::~ShaderNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 322 · function

```
ShaderNode::~ShaderNode()
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-1837720"></a>

## ShaderNode::ShaderNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 375 · prototype

```
ShaderNode::ShaderNode(const ShaderGraph * parent,const string & name)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837721"></a>

## ShaderNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 378 · prototype

```
ShaderNodePtr ShaderNode::create(const ShaderGraph * parent,const string & name,const NodeDef & nodeDef,GenContext & context)
```

Комментарий исходника

```
Create a new node from a nodedef.
```

<a id="sym-1837722"></a>

## ShaderNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 382 · prototype

```
ShaderNodePtr ShaderNode::create(const ShaderGraph * parent,const string & name,ShaderNodeImplPtr impl,unsigned int classification=Classification::TEXTURE)
```

Комментарий исходника

```
Create a new node from a node implementation.
```

<a id="sym-1837723"></a>

## ShaderNode::isAGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 386 · function

```
bool ShaderNode::isAGraph() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–386

```
386 Возвращает false
```

<a id="sym-1837724"></a>

## ShaderNode::getParent

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 391 · function

```
const ShaderGraph * ShaderNode::getParent() const
```

AST · строки 391–394

```
393 Возвращает _parent
```

<a id="sym-1837725"></a>

## ShaderNode::setClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 398 · function

```
void ShaderNode::setClassification(uint32_t c)
```

Выполняет присваивание _classification из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 398–401

```
400 Записывает в _classification значение c
```

<a id="sym-1837726"></a>

## ShaderNode::getClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 404 · function

```
uint32_t ShaderNode::getClassification() const
```

AST · строки 404–407

```
406 Возвращает _classification
```

<a id="sym-1837727"></a>

## ShaderNode::addClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 410 · function

```
void ShaderNode::addClassification(uint32_t c)
```

AST · строки 410–413

```
412 Обновляет _classification операцией |= с c
```

<a id="sym-1837728"></a>

## ShaderNode::hasClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 416 · function

```
bool ShaderNode::hasClassification(uint32_t c) const
```

AST · строки 416–419

```
418 Возвращает (_classification & c) == c
```

<a id="sym-1837729"></a>

## ShaderNode::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 422 · function

```
const string & ShaderNode::getName() const
```

Границы Ctags · строки 422–425

```
424 Возвращает _name
```

<a id="sym-1837730"></a>

## ShaderNode::getImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 428 · function

```
const ShaderNodeImpl & ShaderNode::getImplementation() const
```

Границы Ctags · строки 428–431

```
430 Возвращает *_impl
```

<a id="sym-1837731"></a>

## ShaderNode::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 435 · prototype

```
void ShaderNode::initialize(const Node & node,const NodeDef & nodeDef,GenContext & context)
```

Комментарий исходника

```
Initialize this shader node with all required data
from the given node and nodedef.
```

<a id="sym-1837732"></a>

## ShaderNode::addInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 438 · prototype

```
ShaderInput * ShaderNode::addInput(const string & name,TypeDesc type)
```

Комментарий исходника

```
Add inputs/outputs
```

<a id="sym-1837733"></a>

## ShaderNode::addOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 439 · prototype

```
ShaderOutput * ShaderNode::addOutput(const string & name,TypeDesc type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837734"></a>

## ShaderNode::numInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 442 · function

```
size_t ShaderNode::numInputs() const
```

Возвращает результат _inputOrder.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–442

```
442 Возвращает _inputOrder.size()
```

<a id="sym-1837735"></a>

## ShaderNode::numOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 443 · function

```
size_t ShaderNode::numOutputs() const
```

Возвращает результат _outputOrder.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает _outputOrder.size()
```

<a id="sym-1837736"></a>

## ShaderNode::getInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 446 · function

```
ShaderInput * ShaderNode::getInput(size_t index)
```

Возвращает результат индексирования _inputOrder значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _inputOrder.

AST · строки 446–446

```
446 Возвращает _inputOrder[index]
```

<a id="sym-1837737"></a>

## ShaderNode::getOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 447 · function

```
ShaderOutput * ShaderNode::getOutput(size_t index=0)
```

Возвращает результат индексирования _outputOrder значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _outputOrder.

AST · строки 447–447

```
447 Возвращает _outputOrder[index]
```

<a id="sym-1837738"></a>

## ShaderNode::getInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 448 · function

```
const ShaderInput * ShaderNode::getInput(size_t index) const
```

Возвращает результат индексирования _inputOrder значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _inputOrder.

AST · строки 448–448

```
448 Возвращает _inputOrder[index]
```

<a id="sym-1837739"></a>

## ShaderNode::getOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 449 · function

```
const ShaderOutput * ShaderNode::getOutput(size_t index=0) const
```

Возвращает результат индексирования _outputOrder значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _outputOrder.

AST · строки 449–449

```
449 Возвращает _outputOrder[index]
```

<a id="sym-1837740"></a>

## ShaderNode::getInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 452 · prototype

```
ShaderInput * ShaderNode::getInput(const string & name)
```

Комментарий исходника

```
Get inputs/outputs by name
```

<a id="sym-1837741"></a>

## ShaderNode::getOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 453 · prototype

```
ShaderOutput * ShaderNode::getOutput(const string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837742"></a>

## ShaderNode::getInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 454 · prototype

```
const ShaderInput * ShaderNode::getInput(const string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837743"></a>

## ShaderNode::getOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 455 · prototype

```
const ShaderOutput * ShaderNode::getOutput(const string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837744"></a>

## ShaderNode::getInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 458 · function

```
const vector<ShaderInput * > & ShaderNode::getInputs() const
```

Границы Ctags · строки 458–458

```
458 Возвращает _inputOrder
```

<a id="sym-1837745"></a>

## ShaderNode::getOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 459 · function

```
const vector<ShaderOutput * > & ShaderNode::getOutputs() const
```

Границы Ctags · строки 459–459

```
459 Возвращает _outputOrder
```

<a id="sym-1837746"></a>

## ShaderNode::setMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 462 · function

```
void ShaderNode::setMetadata(ShaderMetadataVecPtr metadata)
```

Выполняет присваивание _metadata из metadata. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 462–462

```
462 Записывает в _metadata значение metadata
```

<a id="sym-1837747"></a>

## ShaderNode::getMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 465 · function

```
ShaderMetadataVecPtr ShaderNode::getMetadata()
```

AST · строки 465–465

```
465 Возвращает _metadata
```

<a id="sym-1837748"></a>

## ShaderNode::getMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 468 · function

```
const ShaderMetadataVecPtr & ShaderNode::getMetadata() const
```

Границы Ctags · строки 468–468

```
468 Возвращает _metadata
```

<a id="sym-1837749"></a>

## ShaderNode::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 473 · function

```
bool ShaderNode::isEditable(const ShaderInput & input) const
```

AST · строки 473–476

```
475 Возвращает (!_impl || _impl->isEditable(input))
```

<a id="sym-1837750"></a>

## ShaderNode::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 481 · function

```
bool ShaderNode::isEditable(const ShaderGraphInputSocket & input) const
```

AST · строки 481–484

```
483 Возвращает (!_impl || _impl->isEditable(input))
```

<a id="sym-1837751"></a>

## ShaderNode::createMetadata

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNode.h, строка 488 · prototype

```
void ShaderNode::createMetadata(const NodeDef & nodeDef,GenContext & context)
```

Комментарий исходника

```
Create metadata from the nodedef according to registered metadata.
```

<a id="sym-1837752"></a>

## ShaderNodeImpl::~ShaderNodeImpl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 34 · function

```
ShaderNodeImpl::~ShaderNodeImpl()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1837753"></a>

## ShaderNodeImpl::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 39 · prototype

```
void ShaderNodeImpl::initialize(const InterfaceElement & element,GenContext & context)
```

Комментарий исходника

```
Initialize with the given implementation element.
Initialization must set the name and hash for the implementation,
as well as any other data needed to emit code for the node.
```

<a id="sym-1837754"></a>

## ShaderNodeImpl::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 42 · function

```
const string & ShaderNodeImpl::getName() const
```

Границы Ctags · строки 42–45

```
44 Возвращает _name
```

<a id="sym-1837755"></a>

## ShaderNodeImpl::getHash

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 51 · function

```
size_t ShaderNodeImpl::getHash() const
```

AST · строки 51–54

```
53 Возвращает _hash
```

<a id="sym-1837756"></a>

## ShaderNodeImpl::addInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 57 · prototype

```
void ShaderNodeImpl::addInputs(ShaderNode & node,GenContext & context) const
```

Комментарий исходника

```
Add additional inputs on a node.
```

<a id="sym-1837757"></a>

## ShaderNodeImpl::setValues

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 60 · prototype

```
void ShaderNodeImpl::setValues(const Node & node,ShaderNode & shaderNode,GenContext & context) const
```

Комментарий исходника

```
Set values for additional inputs on a node.
```

<a id="sym-1837758"></a>

## ShaderNodeImpl::addClassification

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 63 · prototype

```
void ShaderNodeImpl::addClassification(ShaderNode & node) const
```

Комментарий исходника

```
Add additional classifications on a node.
```

<a id="sym-1837759"></a>

## ShaderNodeImpl::createVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 67 · prototype

```
void ShaderNodeImpl::createVariables(const ShaderNode & node,GenContext & context,Shader & shader) const
```

Комментарий исходника

```
Create shader variables needed for the implementation of this node (e.g. uniforms, inputs and outputs).
Used if the node requires input data from the application.
```

<a id="sym-1837760"></a>

## ShaderNodeImpl::emitFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 70 · prototype

```
void ShaderNodeImpl::emitFunctionDefinition(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit function definition for the given node instance.
```

<a id="sym-1837761"></a>

## ShaderNodeImpl::emitFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 73 · prototype

```
void ShaderNodeImpl::emitFunctionCall(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit the function call or inline source code for given node instance in the given context.
```

<a id="sym-1837762"></a>

## ShaderNodeImpl::emitOutputVariables

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 76 · prototype

```
void ShaderNodeImpl::emitOutputVariables(const ShaderNode & node,GenContext & context,ShaderStage & stage) const
```

Комментарий исходника

```
Emit declaration and initialization of output variables to use in a function call.
```

<a id="sym-1837763"></a>

## ShaderNodeImpl::getGraph

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 80 · prototype

```
ShaderGraph * ShaderNodeImpl::getGraph() const
```

Комментарий исходника

```
Return a pointer to the graph if this implementation is using a graph,
or returns nullptr otherwise.
```

<a id="sym-1837764"></a>

## ShaderNodeImpl::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 86 · function

```
bool ShaderNodeImpl::isEditable(const ShaderInput &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-1837765"></a>

## ShaderNodeImpl::isEditable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 95 · function

```
bool ShaderNodeImpl::isEditable(const ShaderGraphInputSocket &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1837766"></a>

## ShaderNodeImpl::ShaderNodeImpl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 102 · prototype

```
ShaderNodeImpl::ShaderNodeImpl()
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837767"></a>

## ShaderNodeImpl::nodeOutputIsClosure

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 107 · prototype

```
bool ShaderNodeImpl::nodeOutputIsClosure(const ShaderNode & node) const
```

Комментарий исходника

```
Returns true if the first output of the node is a closure
This is used by SourceCodeNode and CompoundNode to generate
the appropriate shader code.
```

<a id="sym-1837768"></a>

## NopNode::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderNodeImpl.h, строка 118 · prototype

```
ShaderNodeImplPtr NopNode::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1837769"></a>

## VariableBlock::VariableBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 65 · function

```
VariableBlock::VariableBlock(const string & name,const string & instance)
```

AST · строки 65–69

```
65 Инициализирует — : _name(name), _instance(instance)
68 Пустое тело функции.
```

<a id="sym-1837770"></a>

## VariableBlock::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 72 · function

```
const string & VariableBlock::getName() const
```

Границы Ctags · строки 72–72

```
72 Возвращает _name
```

<a id="sym-1837771"></a>

## VariableBlock::setName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 75 · function

```
void VariableBlock::setName(const string & name)
```

Выполняет присваивание _name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в _name значение name
```

<a id="sym-1837772"></a>

## VariableBlock::getInstance

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 78 · function

```
const string & VariableBlock::getInstance() const
```

Границы Ctags · строки 78–78

```
78 Возвращает _instance
```

<a id="sym-1837773"></a>

## VariableBlock::setInstance

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 81 · function

```
void VariableBlock::setInstance(const string & instance)
```

Выполняет присваивание _instance из instance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в _instance значение instance
```

<a id="sym-1837774"></a>

## VariableBlock::empty

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 84 · function

```
bool VariableBlock::empty() const
```

Возвращает результат _variableOrder.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает _variableOrder.empty()
```

<a id="sym-1837775"></a>

## VariableBlock::size

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 87 · function

```
size_t VariableBlock::size() const
```

Возвращает результат _variableOrder.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает _variableOrder.size()
```

<a id="sym-1837776"></a>

## VariableBlock::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 90 · function

```
ShaderPort * VariableBlock::operator [](size_t index)
```

Возвращает результат индексирования _variableOrder значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _variableOrder.

AST · строки 90–90

```
90 Возвращает _variableOrder[index]
```

<a id="sym-1837777"></a>

## VariableBlock::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 93 · function

```
const ShaderPort * VariableBlock::operator [](size_t index) const
```

Возвращает результат индексирования _variableOrder значением index. Проверка допустимости индекса внутри оператора [] зависит от типа _variableOrder.

AST · строки 93–93

```
93 Возвращает _variableOrder[index]
```

<a id="sym-1837778"></a>

## VariableBlock::getVariableOrder

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 96 · function

```
const vector<ShaderPort * > & VariableBlock::getVariableOrder() const
```

Границы Ctags · строки 96–96

```
96 Возвращает _variableOrder
```

<a id="sym-1837779"></a>

## VariableBlock::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 100 · prototype

```
ShaderPort * VariableBlock::operator [](const string & name)
```

Комментарий исходника

```
Return a variable by name. Throws exception if
no variable is found by the given name.
```

<a id="sym-1837780"></a>

## VariableBlock::operator []

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 104 · prototype

```
const ShaderPort * VariableBlock::operator [](const string & name) const
```

Комментарий исходника

```
Return a variable by name. Throws exception if
no variable is found by the given name.
```

<a id="sym-1837781"></a>

## VariableBlock::find

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 108 · prototype

```
ShaderPort * VariableBlock::find(const string & name)
```

Комментарий исходника

```
Return a variable by name. Returns nullptr if
no variable is found by the given name.
```

<a id="sym-1837782"></a>

## VariableBlock::find

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 112 · prototype

```
const ShaderPort * VariableBlock::find(const string & name) const
```

Комментарий исходника

```
Return a variable by name. Returns nullptr if
no variable is found by the given name.
```

<a id="sym-1837783"></a>

## VariableBlock::find

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 115 · prototype

```
ShaderPort * VariableBlock::find(const ShaderPortPredicate & predicate)
```

Комментарий исходника

```
Find a port based on a predicate
```

<a id="sym-1837784"></a>

## VariableBlock::add

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 125 · prototype

```
ShaderPort * VariableBlock::add(TypeDesc type,const string & name,ValuePtr value=nullptr,bool shouldWiden=false)
```

Комментарий исходника

```
Add a new shader port to this block.
@param type The desired shader port type
@param name The shader port name
@param value The value to attach to the shader port
@param shouldWiden When false, an exception is thrown if the type of the existing port with
the same name does not match the requested type. When true, the types can mismatch, and the
type of any existing port is widened to match the requested type when necessary.
@return A new shader port, or a pre-existing shader port with the same name.
```

<a id="sym-1837785"></a>

## VariableBlock::add

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 128 · prototype

```
void VariableBlock::add(ShaderPortPtr port)
```

Комментарий исходника

```
Add an existing shader port to this block.
```

<a id="sym-1837786"></a>

## ShaderStage::Scope::Scope

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 148 · function

```
ShaderStage::Scope::Scope(Syntax::Punctuation p)
```

AST · строки 148–149

```
148 Инициализирует — : punctuation(p)
149 Пустое тело функции.
```

<a id="sym-1837787"></a>

## ShaderStage::ShaderStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 154 · prototype

```
ShaderStage::ShaderStage(const string & name,ConstSyntaxPtr syntax)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1837788"></a>

## ShaderStage::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 157 · function

```
const string & ShaderStage::getName() const
```

Границы Ctags · строки 157–157

```
157 Возвращает _name
```

<a id="sym-1837789"></a>

## ShaderStage::getFunctionName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 160 · function

```
const string & ShaderStage::getFunctionName() const
```

Границы Ctags · строки 160–160

```
160 Возвращает _functionName
```

<a id="sym-1837790"></a>

## ShaderStage::setSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 163 · function

```
void ShaderStage::setSourceCode(const string & code)
```

Выполняет присваивание _code из code. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–163

```
163 Записывает в _code значение code
```

<a id="sym-1837791"></a>

## ShaderStage::getSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 166 · function

```
const string & ShaderStage::getSourceCode() const
```

Границы Ctags · строки 166–166

```
166 Возвращает _code
```

<a id="sym-1837792"></a>

## ShaderStage::createUniformBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 169 · prototype

```
VariableBlockPtr ShaderStage::createUniformBlock(const string & name,const string & instance=EMPTY_STRING)
```

Комментарий исходника

```
Create a new uniform variable block.
```

<a id="sym-1837793"></a>

## ShaderStage::createInputBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 172 · prototype

```
VariableBlockPtr ShaderStage::createInputBlock(const string & name,const string & instance=EMPTY_STRING)
```

Комментарий исходника

```
Create a new input variable block.
```

<a id="sym-1837794"></a>

## ShaderStage::createOutputBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 175 · prototype

```
VariableBlockPtr ShaderStage::createOutputBlock(const string & name,const string & instance=EMPTY_STRING)
```

Комментарий исходника

```
Create a new output variable block.
```

<a id="sym-1837795"></a>

## ShaderStage::getUniformBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 178 · prototype

```
VariableBlock & ShaderStage::getUniformBlock(const string & name)
```

Комментарий исходника

```
Return the uniform variable block with given name.
```

<a id="sym-1837796"></a>

## ShaderStage::getUniformBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 181 · prototype

```
const VariableBlock & ShaderStage::getUniformBlock(const string & name) const
```

Комментарий исходника

```
Return the uniform variable block with given name.
```

<a id="sym-1837797"></a>

## ShaderStage::getInputBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 184 · prototype

```
VariableBlock & ShaderStage::getInputBlock(const string & name)
```

Комментарий исходника

```
Return the input variable block with given name.
```

<a id="sym-1837798"></a>

## ShaderStage::getInputBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 187 · prototype

```
const VariableBlock & ShaderStage::getInputBlock(const string & name) const
```

Комментарий исходника

```
Return the input variable block with given name.
```

<a id="sym-1837799"></a>

## ShaderStage::getOutputBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 190 · prototype

```
VariableBlock & ShaderStage::getOutputBlock(const string & name)
```

Комментарий исходника

```
Return the output variable block with given name.
```

<a id="sym-1837800"></a>

## ShaderStage::getOutputBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 193 · prototype

```
const VariableBlock & ShaderStage::getOutputBlock(const string & name) const
```

Комментарий исходника

```
Return the output variable block with given name.
```

<a id="sym-1837801"></a>

## ShaderStage::getConstantBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 196 · prototype

```
VariableBlock & ShaderStage::getConstantBlock()
```

Комментарий исходника

```
Return the constant variable block.
```

<a id="sym-1837802"></a>

## ShaderStage::getConstantBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 199 · prototype

```
const VariableBlock & ShaderStage::getConstantBlock() const
```

Комментарий исходника

```
Return the constant variable block.
```

<a id="sym-1837803"></a>

## ShaderStage::getUniformBlocks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 202 · function

```
const VariableBlockMap & ShaderStage::getUniformBlocks() const
```

Границы Ctags · строки 202–205

```
204 Возвращает _uniforms
```

<a id="sym-1837804"></a>

## ShaderStage::getInputBlocks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 208 · function

```
const VariableBlockMap & ShaderStage::getInputBlocks() const
```

Границы Ctags · строки 208–211

```
210 Возвращает _inputs
```

<a id="sym-1837805"></a>

## ShaderStage::getOutputBlocks

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 214 · function

```
const VariableBlockMap & ShaderStage::getOutputBlocks() const
```

Границы Ctags · строки 214–217

```
216 Возвращает _outputs
```

<a id="sym-1837806"></a>

## ShaderStage::getIncludes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 220 · function

```
const StringSet & ShaderStage::getIncludes() const
```

Границы Ctags · строки 220–223

```
222 Возвращает _includes
```

<a id="sym-1837807"></a>

## ShaderStage::getSourceDependencies

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 226 · function

```
const StringSet & ShaderStage::getSourceDependencies() const
```

Границы Ctags · строки 226–229

```
228 Возвращает _sourceDependencies
```

<a id="sym-1837808"></a>

## ShaderStage::beginScope

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 232 · prototype

```
void ShaderStage::beginScope(Syntax::Punctuation punc=Syntax::CURLY_BRACKETS)
```

Комментарий исходника

```
Start a new scope using the given bracket type.
```

<a id="sym-1837809"></a>

## ShaderStage::endScope

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 235 · prototype

```
void ShaderStage::endScope(bool semicolon=false,bool newline=true)
```

Комментарий исходника

```
End the current scope.
```

<a id="sym-1837810"></a>

## ShaderStage::beginLine

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 238 · prototype

```
void ShaderStage::beginLine()
```

Комментарий исходника

```
Start a new line.
```

<a id="sym-1837811"></a>

## ShaderStage::endLine

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 241 · prototype

```
void ShaderStage::endLine(bool semicolon=true)
```

Комментарий исходника

```
End the current line.
```

<a id="sym-1837812"></a>

## ShaderStage::newLine

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 244 · prototype

```
void ShaderStage::newLine()
```

Комментарий исходника

```
Add a newline character.
```

<a id="sym-1837813"></a>

## ShaderStage::addString

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 247 · prototype

```
void ShaderStage::addString(const string & str)
```

Комментарий исходника

```
Add a string.
```

<a id="sym-1837814"></a>

## ShaderStage::addLine

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 250 · prototype

```
void ShaderStage::addLine(const string & str,bool semicolon=true)
```

Комментарий исходника

```
Add a single line of code, optionally appending a semicolon.
```

<a id="sym-1837815"></a>

## ShaderStage::addComment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 253 · prototype

```
void ShaderStage::addComment(const string & str)
```

Комментарий исходника

```
Add a single line code comment.
```

<a id="sym-1837816"></a>

## ShaderStage::addBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 256 · prototype

```
void ShaderStage::addBlock(const string & str,const FilePath & sourceFilename,GenContext & context)
```

Комментарий исходника

```
Add a block of code.
```

<a id="sym-1837817"></a>

## ShaderStage::addInclude

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 259 · prototype

```
void ShaderStage::addInclude(const FilePath & includeFilename,const FilePath & sourceFilename,GenContext & context)
```

Комментарий исходника

```
Add the contents of an include file if not already present.
```

<a id="sym-1837818"></a>

## ShaderStage::hasSourceDependency

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 262 · prototype

```
bool ShaderStage::hasSourceDependency(const FilePath & file)
```

Комментарий исходника

```
Return true if this stage depends on the given source file.
```

<a id="sym-1837819"></a>

## ShaderStage::addSourceDependency

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 265 · prototype

```
void ShaderStage::addSourceDependency(const FilePath & file)
```

Комментарий исходника

```
Mark the given source file as a dependency of this stage.
```

<a id="sym-1837820"></a>

## ShaderStage::addValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 269 · function

```
void ShaderStage::addValue(const T & value)
```

AST · строки 269–274

```
271 Объявляет — StringStream str;
272 Операция — str << value
273 Обновляет _code операцией += с str.str()
```

<a id="sym-1837821"></a>

## ShaderStage::addFunctionDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 277 · prototype

```
void ShaderStage::addFunctionDefinition(const ShaderNode & node,GenContext & context)
```

Комментарий исходника

```
Add the function definition for a node's implementation.
```

<a id="sym-1837822"></a>

## ShaderStage::addFunctionCall

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 283 · prototype

```
void ShaderStage::addFunctionCall(const ShaderNode & node,GenContext & context,bool emitCode=true)
```

Комментарий исходника

```
Add the function call for the given node.
This will register the function as being called in the current scope, and code for the
function call will be added to the stage. If emitCode is set to false the code for the
function call will be omitted.
```

<a id="sym-1837823"></a>

## ShaderStage::isEmitted

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 286 · prototype

```
bool ShaderStage::isEmitted(const ShaderNode & node,GenContext & context) const
```

Комментарий исходника

```
Return true if the function for the given node has been emitted in the current scope.
```

<a id="sym-1837824"></a>

## ShaderStage::setFunctionName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 289 · function

```
void ShaderStage::setFunctionName(const string & functionName)
```

Выполняет присваивание _functionName из functionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–292

```
291 Записывает в _functionName значение functionName
```

<a id="sym-1837825"></a>

## addStageUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 341 · function

```
ShaderPort * addStageUniform(const string & block,TypeDesc type,const string & name,ShaderStage & stage)
```

AST · строки 341–348

```
346 Объявляет — VariableBlock& uniforms = stage.getUniformBlock(block);
347 Возвращает uniforms.add(type, name)
```

<a id="sym-1837826"></a>

## addStageUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 349 · function

```
ShaderPort * addStageUniform(const string & block,const TypeDesc * type,const string & name,ShaderStage & stage)
```

Возвращает результат addStageUniform с аргументами block, *type, name, stage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–355

```
354 Возвращает addStageUniform(block, *type, name, stage)
```

<a id="sym-1837827"></a>

## addStageInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 358 · function

```
ShaderPort * addStageInput(const string & block,TypeDesc type,const string & name,ShaderStage & stage,bool shouldWiden=false)
```

AST · строки 358–366

```
364 Объявляет — VariableBlock& inputs = stage.getInputBlock(block);
365 Возвращает inputs.add(type, name, {}, shouldWiden)
```

<a id="sym-1837828"></a>

## addStageInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 367 · function

```
ShaderPort * addStageInput(const string & block,const TypeDesc * type,const string & name,ShaderStage & stage,bool shouldWiden=false)
```

Возвращает результат addStageInput с аргументами block, *type, name, stage, shouldWiden. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–374

```
373 Возвращает addStageInput(block, *type, name, stage, shouldWiden)
```

<a id="sym-1837829"></a>

## addStageOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 377 · function

```
ShaderPort * addStageOutput(const string & block,TypeDesc type,const string & name,ShaderStage & stage,bool shouldWiden=false)
```

AST · строки 377–385

```
383 Объявляет — VariableBlock& outputs = stage.getOutputBlock(block);
384 Возвращает outputs.add(type, name, {}, shouldWiden)
```

<a id="sym-1837830"></a>

## addStageOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 386 · function

```
ShaderPort * addStageOutput(const string & block,const TypeDesc * type,const string & name,ShaderStage & stage,bool shouldWiden=false)
```

Возвращает результат addStageOutput с аргументами block, *type, name, stage, shouldWiden. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–393

```
392 Возвращает addStageOutput(block, *type, name, stage, shouldWiden)
```

<a id="sym-1837831"></a>

## addStageConnectorBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 396 · function

```
void addStageConnectorBlock(const string & block,const string & instance,ShaderStage & from,ShaderStage & to)
```

AST · строки 396–403

```
401 Вызывает from.createOutputBlock(block, instance)
402 Вызывает to.createInputBlock(block, instance)
```

<a id="sym-1837832"></a>

## addStageConnector

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 406 · function

```
void addStageConnector(const string & block,TypeDesc type,const string & name,ShaderStage & from,ShaderStage & to,bool shouldWiden=false)
```

AST · строки 406–415

```
413 Вызывает addStageOutput(block, type, name, from, shouldWiden)
414 Вызывает addStageInput(block, type, name, to, shouldWiden)
```

<a id="sym-1837833"></a>

## addStageConnector

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderStage.h, строка 416 · function

```
void addStageConnector(const string & block,const TypeDesc * type,const string & name,ShaderStage & from,ShaderStage & to,bool shouldWiden=false)
```

Передаёт управление addStageConnector с аргументами block, *type, name, from, to, shouldWiden. Сам вызов записан как отдельная инструкция.

AST · строки 416–424

```
423 Вызывает addStageConnector(block, *type, name, from, to, shouldWiden)
```

<a id="sym-1837834"></a>

## ShaderTranslator::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderTranslator.h, строка 24 · function

```
ShaderTranslatorPtr ShaderTranslator::create()
```

AST · строки 24–27

```
26 Возвращает ShaderTranslatorPtr(new ShaderTranslator())
```

<a id="sym-1837835"></a>

## ShaderTranslator::translateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderTranslator.h, строка 30 · prototype

```
void ShaderTranslator::translateShader(NodePtr shader,const string & destCategory)
```

Комментарий исходника

```
Translate a shader node to the destination shading model.
```

<a id="sym-1837836"></a>

## ShaderTranslator::translateAllMaterials

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderTranslator.h, строка 34 · prototype

```
void ShaderTranslator::translateAllMaterials(DocumentPtr doc,const string & destShader)
```

Комментарий исходника

```
Translate each material in the input document to the destination
shading model.
```

<a id="sym-1837837"></a>

## ShaderTranslator::ShaderTranslator

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderTranslator.h, строка 37 · prototype

```
ShaderTranslator::ShaderTranslator()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837838"></a>

## ShaderTranslator::connectTranslationInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderTranslator.h, строка 40 · prototype

```
void ShaderTranslator::connectTranslationInputs(NodePtr shader,NodeDefPtr translationNodeDef)
```

Комментарий исходника

```
Connect translation node inputs from the original shader
```

<a id="sym-1837839"></a>

## ShaderTranslator::connectTranslationOutputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/ShaderTranslator.h, строка 43 · prototype

```
void ShaderTranslator::connectTranslationOutputs(NodePtr shader)
```

Комментарий исходника

```
Connect translation node outputs to finalize shader translation
```

<a id="sym-1837840"></a>

## Syntax::~Syntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 56 · function

```
Syntax::~Syntax()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1837841"></a>

## Syntax::registerTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 60 · prototype

```
void Syntax::registerTypeSyntax(TypeDesc type,TypeSyntaxPtr syntax)
```

Комментарий исходника

```
Register syntax handling for a data type.
Required to be set for all supported data types.
```

<a id="sym-1837842"></a>

## Syntax::registerTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 61 · function

```
void Syntax::registerTypeSyntax(const TypeDesc * type,TypeSyntaxPtr syntax)
```

Передаёт управление registerTypeSyntax с аргументами *type, syntax. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает registerTypeSyntax(*type, syntax)
```

<a id="sym-1837843"></a>

## Syntax::registerReservedWords

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 66 · prototype

```
void Syntax::registerReservedWords(const StringSet & names)
```

Комментарий исходника

```
Register names that are reserved words not to be used by a code generator when naming
variables and functions. Keywords, types, built-in functions etc. should be
added to this set. Multiple calls will add to the internal set of names.
```

<a id="sym-1837844"></a>

## Syntax::registerInvalidTokens

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 71 · prototype

```
void Syntax::registerInvalidTokens(const StringMap & tokens)
```

Комментарий исходника

```
Register a set string replacements for disallowed tokens
for a code generator when naming variables and functions.
Multiple calls will add to the internal set of tokens.
```

<a id="sym-1837845"></a>

## Syntax::getReservedWords

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 74 · function

```
const StringSet & Syntax::getReservedWords() const
```

Границы Ctags · строки 74–74

```
74 Возвращает _reservedWords
```

<a id="sym-1837846"></a>

## Syntax::getInvalidTokens

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 77 · function

```
const StringMap & Syntax::getInvalidTokens() const
```

Границы Ctags · строки 77–77

```
77 Возвращает _invalidTokens
```

<a id="sym-1837847"></a>

## Syntax::getTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 81 · prototype

```
const TypeSyntax & Syntax::getTypeSyntax(TypeDesc type) const
```

Комментарий исходника

```
Returns the type syntax object for a named type.
Throws an exception if a type syntax is not defined for the given type.
```

<a id="sym-1837848"></a>

## Syntax::getTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 82 · function

```
const TypeSyntax & Syntax::getTypeSyntax(const TypeDesc * type) const
```

Возвращает результат getTypeSyntax с аргументами *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает getTypeSyntax(*type)
```

<a id="sym-1837849"></a>

## Syntax::getTypeSyntaxes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 85 · function

```
const vector<TypeSyntaxPtr> & Syntax::getTypeSyntaxes() const
```

Границы Ctags · строки 85–85

```
85 Возвращает _typeSyntaxes
```

<a id="sym-1837850"></a>

## Syntax::getType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 88 · function

```
TypeDesc Syntax::getType(const string & name) const
```

Возвращает результат _typeSystem->getType с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает _typeSystem->getType(name)
```

<a id="sym-1837851"></a>

## Syntax::getTypeName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 91 · prototype

```
const string & Syntax::getTypeName(TypeDesc type) const
```

Комментарий исходника

```
Returns the name syntax of the given type
```

<a id="sym-1837852"></a>

## Syntax::getTypeName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 92 · function

```
const string & Syntax::getTypeName(const TypeDesc * type) const
```

Возвращает результат getTypeName с аргументами *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–92

```
92 Возвращает getTypeName(*type)
```

<a id="sym-1837853"></a>

## Syntax::getOutputTypeName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 95 · prototype

```
string Syntax::getOutputTypeName(TypeDesc type) const
```

Комментарий исходника

```
Returns the type name in an output context
```

<a id="sym-1837854"></a>

## Syntax::getOutputTypeName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 96 · function

```
string Syntax::getOutputTypeName(const TypeDesc * type) const
```

Возвращает результат getOutputTypeName с аргументами *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает getOutputTypeName(*type)
```

<a id="sym-1837855"></a>

## Syntax::getTypeAlias

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 100 · prototype

```
const string & Syntax::getTypeAlias(TypeDesc type) const
```

Комментарий исходника

```
Returns a type alias for the given data type.
If not used returns an empty string.
```

<a id="sym-1837856"></a>

## Syntax::getTypeAlias

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 101 · function

```
const string & Syntax::getTypeAlias(const TypeDesc * type) const
```

Возвращает результат getTypeAlias с аргументами *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает getTypeAlias(*type)
```

<a id="sym-1837857"></a>

## Syntax::getTypeDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 105 · prototype

```
const string & Syntax::getTypeDefinition(TypeDesc type) const
```

Комментарий исходника

```
Returns a custom type definition if needed for the given data type.
If not used returns an empty string.
```

<a id="sym-1837858"></a>

## Syntax::getTypeDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 106 · function

```
const string & Syntax::getTypeDefinition(const TypeDesc * type) const
```

Возвращает результат getTypeDefinition с аргументами *type. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–106

```
106 Возвращает getTypeDefinition(*type)
```

<a id="sym-1837859"></a>

## Syntax::getDefaultValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 109 · prototype

```
const string & Syntax::getDefaultValue(TypeDesc type,bool uniform=false) const
```

Комментарий исходника

```
Returns the default value string for the given type
```

<a id="sym-1837860"></a>

## Syntax::getDefaultValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 110 · function

```
const string & Syntax::getDefaultValue(const TypeDesc * type,bool uniform=false) const
```

Возвращает результат getDefaultValue с аргументами *type, uniform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–110

```
110 Возвращает getDefaultValue(*type, uniform)
```

<a id="sym-1837861"></a>

## Syntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 113 · prototype

```
string Syntax::getValue(TypeDesc type,const Value & value,bool uniform=false) const
```

Комментарий исходника

```
Returns the value string for a given type and value object
```

<a id="sym-1837862"></a>

## Syntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 114 · function

```
string Syntax::getValue(const TypeDesc * type,const Value & value,bool uniform=false) const
```

Возвращает результат getValue с аргументами *type, value, uniform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает getValue(*type, value, uniform)
```

<a id="sym-1837863"></a>

## Syntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 117 · prototype

```
string Syntax::getValue(const ShaderPort * port,bool uniform=false) const
```

Комментарий исходника

```
Returns the value string for a given shader port object
```

<a id="sym-1837864"></a>

## Syntax::getInputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 122 · function

```
const string & Syntax::getInputQualifier() const
```

Границы Ctags · строки 122–122

```
122 Возвращает EMPTY_STRING
```

<a id="sym-1837865"></a>

## Syntax::getOutputQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 127 · function

```
const string & Syntax::getOutputQualifier() const
```

Границы Ctags · строки 127–127

```
127 Возвращает EMPTY_STRING
```

<a id="sym-1837866"></a>

## Syntax::getConstantQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 131 · prototype

```
const string & Syntax::getConstantQualifier() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837867"></a>

## Syntax::getUniformQualifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 136 · function

```
const string & Syntax::getUniformQualifier() const
```

Границы Ctags · строки 136–136

```
136 Возвращает EMPTY_STRING
```

<a id="sym-1837868"></a>

## Syntax::getNewline

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 139 · function

```
const string & Syntax::getNewline() const
```

Границы Ctags · строки 139–139

```
139 Возвращает NEWLINE
```

<a id="sym-1837869"></a>

## Syntax::getIndentation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 142 · function

```
const string & Syntax::getIndentation() const
```

Границы Ctags · строки 142–142

```
142 Возвращает INDENTATION
```

<a id="sym-1837870"></a>

## Syntax::getStringQuote

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 145 · function

```
const string & Syntax::getStringQuote() const
```

Границы Ctags · строки 145–145

```
145 Возвращает STRING_QUOTE
```

<a id="sym-1837871"></a>

## Syntax::getIncludeStatement

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 148 · function

```
const string & Syntax::getIncludeStatement() const
```

Границы Ctags · строки 148–148

```
148 Возвращает INCLUDE_STATEMENT
```

<a id="sym-1837872"></a>

## Syntax::getSingleLineComment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 151 · function

```
const string & Syntax::getSingleLineComment() const
```

Границы Ctags · строки 151–151

```
151 Возвращает SINGLE_LINE_COMMENT
```

<a id="sym-1837873"></a>

## Syntax::getBeginMultiLineComment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 154 · function

```
const string & Syntax::getBeginMultiLineComment() const
```

Границы Ctags · строки 154–154

```
154 Возвращает BEGIN_MULTI_LINE_COMMENT
```

<a id="sym-1837874"></a>

## Syntax::getEndMultiLineComment

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 157 · function

```
const string & Syntax::getEndMultiLineComment() const
```

Границы Ctags · строки 157–157

```
157 Возвращает END_MULTI_LINE_COMMENT
```

<a id="sym-1837875"></a>

## Syntax::getSourceFileExtension

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 160 · prototype

```
const string & Syntax::getSourceFileExtension() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837876"></a>

## Syntax::getArrayTypeSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 163 · function

```
string Syntax::getArrayTypeSuffix(TypeDesc,const Value &) const
```

AST · строки 163–163

```
163 Возвращает EMPTY_STRING
```

<a id="sym-1837877"></a>

## Syntax::getArrayTypeSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 164 · function

```
string Syntax::getArrayTypeSuffix(const TypeDesc * type,const Value & value) const
```

Возвращает результат getArrayTypeSuffix с аргументами *type, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает getArrayTypeSuffix(*type, value)
```

<a id="sym-1837878"></a>

## Syntax::getArrayVariableSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 167 · prototype

```
string Syntax::getArrayVariableSuffix(TypeDesc type,const Value & value) const
```

Комментарий исходника

```
Return the array suffix to use for declaring an array variable.
```

<a id="sym-1837879"></a>

## Syntax::getArrayVariableSuffix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 168 · function

```
string Syntax::getArrayVariableSuffix(const TypeDesc * type,const Value & value) const
```

Возвращает результат getArrayVariableSuffix с аргументами *type, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает getArrayVariableSuffix(*type, value)
```

<a id="sym-1837880"></a>

## Syntax::typeSupported

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 172 · prototype

```
bool Syntax::typeSupported(const TypeDesc * type) const
```

Комментарий исходника

```
Query if given type is supported in the syntax.
By default all types are assumed to be supported.
```

<a id="sym-1837881"></a>

## Syntax::makeValidName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 175 · prototype

```
void Syntax::makeValidName(string & name) const
```

Комментарий исходника

```
Modify the given name string to remove any invalid characters or tokens.
```

<a id="sym-1837882"></a>

## Syntax::makeIdentifier

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 179 · prototype

```
void Syntax::makeIdentifier(string & name,IdentifierMap & identifiers) const
```

Комментарий исходника

```
Make sure the given name is a unique identifier,
updating it if needed to make it unique.
```

<a id="sym-1837883"></a>

## Syntax::getVariableName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 186 · prototype

```
string Syntax::getVariableName(const string & name,TypeDesc type,IdentifierMap & identifiers) const
```

Комментарий исходника

```
Create a unique identifier for the given variable name and type.
The method is used for naming variables (inputs and outputs) in generated code.
Derived classes can override this method to have a custom naming strategy.
Default implementation adds a number suffix, or increases an existing number suffix,
on the name string if there is a name collision.
```

<a id="sym-1837884"></a>

## Syntax::getVariableName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 187 · function

```
string Syntax::getVariableName(const string & name,const TypeDesc * type,IdentifierMap & identifiers) const
```

Возвращает результат getVariableName с аргументами name, *type, identifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает getVariableName(name, *type, identifiers)
```

<a id="sym-1837885"></a>

## Syntax::remapEnumeration

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 196 · prototype

```
bool Syntax::remapEnumeration(const string & value,TypeDesc type,const string & enumNames,std::pair<TypeDesc,ValuePtr> & result) const
```

Комментарий исходника

```
Given an input specification attempt to remap this to an enumeration which is accepted by
the shader generator. The enumeration may be converted to a different type than the input.
@param value The value string to remap.
@param type The type of the value to remap,
@param enumNames Type enumeration names
@param result Enumeration type and value (returned).
@return Return true if the remapping was successful.
```

<a id="sym-1837886"></a>

## Syntax::createStructSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 200 · prototype

```
StructTypeSyntaxPtr Syntax::createStructSyntax(const string & structTypeName,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias,const string & typeDefinition) const
```

Комментарий исходника

```
Create and return a type syntax for a struct type.
```

<a id="sym-1837887"></a>

## Syntax::Syntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 211 · prototype

```
Syntax::Syntax(TypeSystemPtr typeSystem)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837888"></a>

## TypeSyntax::~TypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 235 · function

```
TypeSyntax::~TypeSyntax()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1837889"></a>

## TypeSyntax::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 238 · function

```
const string & TypeSyntax::getName() const
```

Границы Ctags · строки 238–238

```
238 Возвращает _name
```

<a id="sym-1837890"></a>

## TypeSyntax::getTypeAlias

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 241 · function

```
const string & TypeSyntax::getTypeAlias() const
```

Границы Ctags · строки 241–241

```
241 Возвращает _typeAlias
```

<a id="sym-1837891"></a>

## TypeSyntax::getTypeDefinition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 244 · function

```
const string & TypeSyntax::getTypeDefinition() const
```

Границы Ctags · строки 244–244

```
244 Возвращает _typeDefinition
```

<a id="sym-1837892"></a>

## TypeSyntax::getDefaultValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 247 · function

```
const string & TypeSyntax::getDefaultValue(bool uniform) const
```

Выбирает возвращаемое выражение по условию uniform. При истинном условии вычисляется _uniformDefaultValue, при ложном — _defaultValue.

Границы Ctags · строки 247–247

```
247 Возвращает uniform ? _uniformDefaultValue : _defaultValue
```

<a id="sym-1837893"></a>

## TypeSyntax::getMembers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 251 · function

```
const StringVec & TypeSyntax::getMembers() const
```

Границы Ctags · строки 251–251

```
251 Возвращает _members
```

<a id="sym-1837894"></a>

## TypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 255 · prototype

```
string TypeSyntax::getValue(const ShaderPort * port,bool uniform) const
```

Комментарий исходника

```
Returns a value formatted according to this type syntax.
The value is constructed from the given shader port object.
```

<a id="sym-1837895"></a>

## TypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 259 · prototype

```
string TypeSyntax::getValue(const Value & value,bool uniform) const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1837896"></a>

## TypeSyntax::TypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 263 · prototype

```
TypeSyntax::TypeSyntax(const Syntax * parent,const string & name,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias,const string & typeDefinition,const StringVec & members)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837897"></a>

## ScalarTypeSyntax::ScalarTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 281 · prototype

```
ScalarTypeSyntax::ScalarTypeSyntax(const Syntax * parent,const string & name,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias=EMPTY_STRING,const string & typeDefinition=EMPTY_STRING)
```

Вхождение вызова · строки 281–282

```
281 В теле другой функции вызывается ScalarTypeSyntax(const Syntax* parent, const string& name, const string& defaultValue, const string& uniformDefaultValue, const string& typeAlias = EMPTY_STRING, const string& typeDefinition = EMPTY_STRING). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837898"></a>

## ScalarTypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 284 · prototype

```
string ScalarTypeSyntax::getValue(const Value & value,bool uniform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837899"></a>

## StringTypeSyntax::StringTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 291 · prototype

```
StringTypeSyntax::StringTypeSyntax(const Syntax * parent,const string & name,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias=EMPTY_STRING,const string & typeDefinition=EMPTY_STRING)
```

Вхождение вызова · строки 291–292

```
291 В теле другой функции вызывается StringTypeSyntax(const Syntax* parent, const string& name, const string& defaultValue, const string& uniformDefaultValue, const string& typeAlias = EMPTY_STRING, const string& typeDefinition = EMPTY_STRING). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837900"></a>

## StringTypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 294 · prototype

```
string StringTypeSyntax::getValue(const Value & value,bool uniform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837901"></a>

## AggregateTypeSyntax::AggregateTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 301 · prototype

```
AggregateTypeSyntax::AggregateTypeSyntax(const Syntax * parent,const string & name,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias=EMPTY_STRING,const string & typeDefinition=EMPTY_STRING,const StringVec & members=EMPTY_MEMBERS)
```

Вхождение вызова · строки 301–303

```
301 В теле другой функции вызывается AggregateTypeSyntax(const Syntax* parent, const string& name, const string& defaultValue, const string& uniformDefaultValue, const string& typeAlias = EMPTY_STRING, const string& typeDefinition = EMPTY_STRING, const StringVec& members = EMPTY_MEMBERS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837902"></a>

## AggregateTypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 305 · prototype

```
string AggregateTypeSyntax::getValue(const Value & value,bool uniform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837903"></a>

## StructTypeSyntax::StructTypeSyntax

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 312 · prototype

```
StructTypeSyntax::StructTypeSyntax(const Syntax * parent,const string & name,const string & defaultValue,const string & uniformDefaultValue,const string & typeAlias=EMPTY_STRING,const string & typeDefinition=EMPTY_STRING,const StringVec & members=EMPTY_MEMBERS)
```

Вхождение вызова · строки 312–314

```
312 В теле другой функции вызывается StructTypeSyntax(const Syntax* parent, const string& name, const string& defaultValue, const string& uniformDefaultValue, const string& typeAlias = EMPTY_STRING, const string& typeDefinition = EMPTY_STRING, const StringVec& members = EMPTY_MEMBERS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1837904"></a>

## StructTypeSyntax::getValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Syntax.h, строка 316 · prototype

```
string StructTypeSyntax::getValue(const Value & value,bool uniform) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1837905"></a>

## TypeDesc::DataBlock::DataBlock

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 71 · function

```
TypeDesc::DataBlock::DataBlock(const string & name,const StructMemberDescVecPtr members=nullptr)
```

AST · строки 71–71

```
71 Инициализирует — : _name(name), _members(members)
71 Пустое тело функции.
```

<a id="sym-1837906"></a>

## TypeDesc::DataBlock::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 73 · function

```
const string & TypeDesc::DataBlock::getName() const
```

Границы Ctags · строки 73–73

```
73 Возвращает _name
```

<a id="sym-1837907"></a>

## TypeDesc::DataBlock::getStructMembers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 74 · function

```
StructMemberDescVecPtr TypeDesc::DataBlock::getStructMembers() const
```

AST · строки 74–74

```
74 Возвращает _members
```

<a id="sym-1837908"></a>

## TypeDesc::TypeDesc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 84 · function

```
TypeDesc::TypeDesc()
```

AST · строки 84–91

```
84 Инициализирует — : _id(constexpr_hash("none")), _basetype(BASETYPE_NONE), _semantic(SEMANTIC_NONE), _size(0), _data(nullptr)
90 Пустое тело функции.
```

<a id="sym-1837909"></a>

## TypeDesc::TypeDesc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 94 · function

```
TypeDesc::TypeDesc(std::string_view name,uint8_t basetype,uint8_t semantic,uint16_t size,const DataBlock * data)
```

AST · строки 94–101

```
94 Инициализирует — : _id(constexpr_hash(name)), // Note: We only store the hash to keep the class size minimal. _basetype(basetype), _semantic(semantic), _size(size), _data(data)
100 Пустое тело функции.
```

<a id="sym-1837910"></a>

## TypeDesc::typeId

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 105 · function

```
uint32_t TypeDesc::typeId() const
```

AST · строки 105–105

```
105 Возвращает _id
```

<a id="sym-1837911"></a>

## TypeDesc::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 108 · prototype

```
const string & TypeDesc::getName() const
```

Комментарий исходника

```
Return the name of the type.
```

<a id="sym-1837912"></a>

## TypeDesc::getBaseType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 111 · function

```
unsigned char TypeDesc::getBaseType() const
```

AST · строки 111–111

```
111 Возвращает _basetype
```

<a id="sym-1837913"></a>

## TypeDesc::getSemantic

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 114 · function

```
unsigned char TypeDesc::getSemantic() const
```

AST · строки 114–114

```
114 Возвращает _semantic
```

<a id="sym-1837914"></a>

## TypeDesc::getSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 120 · function

```
size_t TypeDesc::getSize() const
```

AST · строки 120–120

```
120 Возвращает _size
```

<a id="sym-1837915"></a>

## TypeDesc::isScalar

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 123 · function

```
bool TypeDesc::isScalar() const
```

Результат определяет оператор == для левого операнда _size и правого операнда 1.

AST · строки 123–123

```
123 Возвращает _size == 1
```

<a id="sym-1837916"></a>

## TypeDesc::isAggregate

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 126 · function

```
bool TypeDesc::isAggregate() const
```

Результат определяет оператор > для левого операнда _size и правого операнда 1.

AST · строки 126–126

```
126 Возвращает _size > 1
```

<a id="sym-1837917"></a>

## TypeDesc::isArray

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 129 · function

```
bool TypeDesc::isArray() const
```

Результат определяет оператор == для левого операнда _size и правого операнда 0.

AST · строки 129–129

```
129 Возвращает _size == 0
```

<a id="sym-1837918"></a>

## TypeDesc::isFloat2

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 132 · function

```
bool TypeDesc::isFloat2() const
```

AST · строки 132–132

```
132 Возвращает _size == 2 && (_semantic == SEMANTIC_COLOR || _semantic == SEMANTIC_VECTOR)
```

<a id="sym-1837919"></a>

## TypeDesc::isFloat3

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 135 · function

```
bool TypeDesc::isFloat3() const
```

AST · строки 135–135

```
135 Возвращает _size == 3 && (_semantic == SEMANTIC_COLOR || _semantic == SEMANTIC_VECTOR)
```

<a id="sym-1837920"></a>

## TypeDesc::isFloat4

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 138 · function

```
bool TypeDesc::isFloat4() const
```

AST · строки 138–138

```
138 Возвращает _size == 4 && (_semantic == SEMANTIC_COLOR || _semantic == SEMANTIC_VECTOR)
```

<a id="sym-1837921"></a>

## TypeDesc::isClosure

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 141 · function

```
bool TypeDesc::isClosure() const
```

AST · строки 141–141

```
141 Возвращает (_semantic == SEMANTIC_CLOSURE || _semantic == SEMANTIC_SHADER || _semantic == SEMANTIC_MATERIAL)
```

<a id="sym-1837922"></a>

## TypeDesc::isStruct

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 144 · function

```
bool TypeDesc::isStruct() const
```

Результат определяет оператор == для левого операнда _basetype и правого операнда BASETYPE_STRUCT.

AST · строки 144–144

```
144 Возвращает _basetype == BASETYPE_STRUCT
```

<a id="sym-1837923"></a>

## TypeDesc::getStructMembers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 148 · prototype

```
StructMemberDescVecPtr TypeDesc::getStructMembers() const
```

Комментарий исходника

```
Return a pointer to the struct member description.
Will return nullptr if this is not a struct type.
```

<a id="sym-1837924"></a>

## TypeDesc::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 151 · function

```
bool TypeDesc::operator ==(TypeDesc rhs) const
```

Результат определяет оператор == для левого операнда _id и правого операнда rhs._id.

AST · строки 151–154

```
153 Возвращает _id == rhs._id
```

<a id="sym-1837925"></a>

## TypeDesc::operator !=

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 157 · function

```
bool TypeDesc::operator !=(TypeDesc rhs) const
```

Результат определяет оператор != для левого операнда _id и правого операнда rhs._id.

AST · строки 157–160

```
159 Возвращает _id != rhs._id
```

<a id="sym-1837926"></a>

## TypeDesc::operator <

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 163 · function

```
bool TypeDesc::operator <(TypeDesc rhs) const
```

Результат определяет оператор < для левого операнда _id и правого операнда rhs._id.

AST · строки 163–166

```
165 Возвращает _id < rhs._id
```

<a id="sym-1837927"></a>

## TypeDesc::Hasher::operator ()

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 171 · function

```
size_t TypeDesc::Hasher::operator ()(const TypeDesc & t) const
```

AST · строки 171–174

```
173 Возвращает t._id
```

<a id="sym-1837928"></a>

## TypeDesc::createValueFromStrings

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 180 · prototype

```
ValuePtr TypeDesc::createValueFromStrings(const string & value) const
```

Комментарий исходника

```
Create a Value from a string for a given typeDesc
```

<a id="sym-1837929"></a>

## TypeDesc::constexpr_hash

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 185 · function

```
uint32_t TypeDesc::constexpr_hash(std::string_view str,uint32_t n=0,uint32_t h=2166136261)
```

AST · строки 185–188

```
187 Возвращает n == uint32_t(str.size()) ? h : constexpr_hash(str, n + 1, (h * 16777619) ^ (str[n]))
```

<a id="sym-1837930"></a>

## StructMemberDesc::StructMemberDesc

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 202 · function

```
StructMemberDesc::StructMemberDesc(TypeDesc type,const string & name,const string & defaultValueStr)
```

AST · строки 202–207

```
202 Инициализирует — : _type(type), _name(name), _defaultValueStr(defaultValueStr)
206 Пустое тело функции.
```

<a id="sym-1837931"></a>

## StructMemberDesc::getType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 209 · function

```
TypeDesc StructMemberDesc::getType() const
```

AST · строки 209–209

```
209 Возвращает _type
```

<a id="sym-1837932"></a>

## StructMemberDesc::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 210 · function

```
const string & StructMemberDesc::getName() const
```

Границы Ctags · строки 210–210

```
210 Возвращает _name
```

<a id="sym-1837933"></a>

## StructMemberDesc::getDefaultValueStr

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 211 · function

```
const string & StructMemberDesc::getDefaultValueStr() const
```

Границы Ctags · строки 211–211

```
211 Возвращает _defaultValueStr
```

<a id="sym-1837934"></a>

## TypeSystem::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 227 · prototype

```
TypeSystemPtr TypeSystem::create()
```

Комментарий исходника

```
Create a new type system.
```

<a id="sym-1837935"></a>

## TypeSystem::registerType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 230 · prototype

```
void TypeSystem::registerType(TypeDesc type)
```

Комментарий исходника

```
Register an existing type decription.
```

<a id="sym-1837936"></a>

## TypeSystem::registerType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 233 · prototype

```
void TypeSystem::registerType(const string & name,uint8_t basetype,uint8_t semantic,uint16_t size,StructMemberDescVecPtr members=nullptr)
```

Комментарий исходника

```
Create and register a new type description.
```

<a id="sym-1837937"></a>

## TypeSystem::getType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 237 · prototype

```
TypeDesc TypeSystem::getType(const string & name) const
```

Комментарий исходника

```
Return a type description by name.
If no type is found Type::NONE is returned.
```

<a id="sym-1837938"></a>

## TypeSystem::getTypes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 240 · function

```
const TypeDescVec & TypeSystem::getTypes() const
```

Границы Ctags · строки 240–243

```
242 Возвращает _types
```

<a id="sym-1837939"></a>

## TypeSystem::TypeSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/TypeDesc.h, строка 247 · prototype

```
TypeSystem::TypeSystem()
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837940"></a>

## UnitTransform::UnitTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 32 · prototype

```
UnitTransform::UnitTransform(const string & ss,const string & ts,TypeDesc t,const string & unittype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1837941"></a>

## UnitTransform::operator ==

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 40 · function

```
bool UnitTransform::operator ==(const UnitTransform & rhs) const
```

AST · строки 40–46

```
42 Возвращает sourceUnit == rhs.sourceUnit && targetUnit == rhs.targetUnit && type == rhs.type && unitType == rhs.unitType
```

<a id="sym-1837942"></a>

## UnitSystem::~UnitSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 54 · function

```
UnitSystem::~UnitSystem()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1837943"></a>

## UnitSystem::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 57 · prototype

```
UnitSystemPtr UnitSystem::create(const string & target)
```

Комментарий исходника

```
Create a new UnitSystem
```

<a id="sym-1837944"></a>

## UnitSystem::getName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 60 · function

```
const string & UnitSystem::getName() const
```

Границы Ctags · строки 60–63

```
62 Возвращает UnitSystem::UNITSYSTEM_NAME
```

<a id="sym-1837945"></a>

## UnitSystem::setUnitConverterRegistry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 66 · prototype

```
void UnitSystem::setUnitConverterRegistry(UnitConverterRegistryPtr registry)
```

Комментарий исходника

```
Assign unit converter registry replacing any previous assignment
```

<a id="sym-1837946"></a>

## UnitSystem::getUnitConverterRegistry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 69 · prototype

```
UnitConverterRegistryPtr UnitSystem::getUnitConverterRegistry() const
```

Комментарий исходника

```
Returns the currently assigned unit converter registry
```

<a id="sym-1837947"></a>

## UnitSystem::loadLibrary

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 72 · prototype

```
void UnitSystem::loadLibrary(DocumentPtr document)
```

Комментарий исходника

```
assign document with unit implementations replacing any previously loaded content.
```

<a id="sym-1837948"></a>

## UnitSystem::supportsTransform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 75 · prototype

```
bool UnitSystem::supportsTransform(const UnitTransform & transform) const
```

Комментарий исходника

```
Returns whether this unit system supports a provided transform
```

<a id="sym-1837949"></a>

## UnitSystem::createNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 78 · prototype

```
ShaderNodePtr UnitSystem::createNode(ShaderGraph * parent,const UnitTransform & transform,const string & name,GenContext & context) const
```

Комментарий исходника

```
Create a node to use to perform the given unit space transformation.
```

<a id="sym-1837950"></a>

## UnitSystem::getNodeDef

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 82 · prototype

```
NodeDefPtr UnitSystem::getNodeDef(const UnitTransform & transform) const
```

Комментарий исходника

```
Returns a nodedef for a given transform
```

<a id="sym-1837951"></a>

## UnitSystem::UnitSystem

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/UnitSystem.h, строка 88 · prototype

```
UnitSystem::UnitSystem(const string & target)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1837952"></a>

## isTransparentSurface

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 40 · prototype

```
MX_GENSHADER_API bool isTransparentSurface(ElementPtr element,const string & target=EMPTY_STRING)
```

Комментарий исходника

```
Returns true if the given element is a surface shader with the potential
of being transparent. This can be used by HW shader generators to determine
if a shader will require transparency handling.

Note: This function will check some common cases for how a surface
shader can be transparent. It is not covering all possible cases for
how transparency can be done and target applications might need to do
additional checks to track transparency correctly. For example, custom
surface shader nodes implemented in source code will not be tracked by this
function and transparency for such nodes must be tracked separately by the
target application.
```

<a id="sym-1837953"></a>

## mapValueToColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 46 · prototype

```
MX_GENSHADER_API void mapValueToColor(ConstValuePtr value,Color4 & color)
```

Комментарий исходника

```
Maps a value to a four channel color if it is of the appropriate type.
Supported types include float, Vector2, Vector3, Vector4,
and Color4. If not mapping is possible the color value is
set to opaque black.
```

<a id="sym-1837954"></a>

## requiresImplementation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 49 · prototype

```
MX_GENSHADER_API bool requiresImplementation(ConstNodeDefPtr nodeDef)
```

Комментарий исходника

```
Return whether a nodedef requires an implementation
```

<a id="sym-1837955"></a>

## elementRequiresShading

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 52 · prototype

```
MX_GENSHADER_API bool elementRequiresShading(ConstTypedElementPtr element)
```

Комментарий исходника

```
Determine if a given element requires shading / lighting for rendering
```

<a id="sym-1837956"></a>

## findRenderableMaterialNodes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 57 · prototype

```
MX_GENSHADER_API vector<TypedElementPtr> findRenderableMaterialNodes(ConstDocumentPtr doc)
```

Комментарий исходника

```
Find all renderable material nodes in the given document.
@param doc Document to examine
@return A vector of renderable material nodes.
```

<a id="sym-1837957"></a>

## findRenderableElements

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 63 · prototype

```
MX_GENSHADER_API vector<TypedElementPtr> findRenderableElements(ConstDocumentPtr doc)
```

Комментарий исходника

```
Find all renderable elements in the given document, including material nodes if present,
or graph outputs of renderable types if no material nodes are found.
@param doc Document to examine
@return A vector of renderable elements
```

<a id="sym-1837958"></a>

## getNodeDefInput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 67 · prototype

```
MX_GENSHADER_API InputPtr getNodeDefInput(InputPtr nodeInput,const string & target)
```

Комментарий исходника

```
Given a node input, return the corresponding input within its matching nodedef.
The optional target string can be used to guide the selection of nodedef declarations.
```

<a id="sym-1837959"></a>

## tokenSubstitution

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 73 · prototype

```
MX_GENSHADER_API void tokenSubstitution(const StringMap & substitutions,string & source)
```

Комментарий исходника

```
Perform token substitutions on the given source string, using the given substitution map.
Tokens are required to start with '$' and can only consist of alphanumeric characters.
The full token name, including '$' and all following alphanumeric character, will be replaced
by the corresponding string in the substitution map, if the token exists in the map.
```

<a id="sym-1837960"></a>

## getUdimCoordinates

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 77 · prototype

```
MX_GENSHADER_API vector<Vector2> getUdimCoordinates(const StringVec & udimIdentifiers)
```

Комментарий исходника

```
Compute the UDIM coordinates for a set of UDIM identifiers
@return List of UDIM coordinates
```

<a id="sym-1837961"></a>

## getUdimScaleAndOffset

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 81 · prototype

```
MX_GENSHADER_API void getUdimScaleAndOffset(const vector<Vector2> & udimCoordinates,Vector2 & scaleUV,Vector2 & offsetUV)
```

Комментарий исходника

```
Get the UV scale and offset to transform uv coordinates from UDIM uv space to
0..1 space.
```

<a id="sym-1837962"></a>

## connectsToWorldSpaceNode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 87 · prototype

```
MX_GENSHADER_API NodePtr connectsToWorldSpaceNode(OutputPtr output)
```

Комментарий исходника

```
Determine whether the given output is directly connected to a node that
generates world-space coordinates (e.g. the "normalmap" node).
@param output Output to check
@return Return the node if found.
```

<a id="sym-1837963"></a>

## hasElementAttributes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 93 · prototype

```
MX_GENSHADER_API bool hasElementAttributes(OutputPtr output,const StringVec & attributes)
```

Комментарий исходника

```
Returns true if there is are any value elements with a given set of attributes either on the
starting node or any graph upsstream of that node.
@param output Starting node
@param attributes Attributes to test for
```

<a id="sym-1837964"></a>

## findRenderableMaterialNodes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 99 · prototype

```
MX_GENSHADER_API void findRenderableMaterialNodes(ConstDocumentPtr doc,vector<TypedElementPtr> & elements,bool,std::unordered_set<ElementPtr> &)
```

Комментарий исходника

```

These are deprecated wrappers for older versions of the function interfaces in this module.
Clients using these interfaces should update them to the latest API.
```

<a id="sym-1837965"></a>

## findRenderableElements

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXGenShader/Util.h, строка 100 · prototype

```
MX_GENSHADER_API void findRenderableElements(ConstDocumentPtr doc,vector<TypedElementPtr> & elements,bool includeReferencedGraphs=false)
```

Комментарий исходника

```

These are deprecated wrappers for older versions of the function interfaces in this module.
Clients using these interfaces should update them to the latest API.
```

<a id="sym-1837966"></a>

## Camera::Camera

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 22 · function

```
Camera::Camera()
```

AST · строки 22–31

```
22 Инициализирует — : _worldMatrix(Matrix44::IDENTITY), _viewMatrix(Matrix44::IDENTITY), _projectionMatrix(Matrix44::IDENTITY), _arcballActive(false), _arcballQuat(Quaternion::IDENTITY), _arcballDelta(Quaternion::IDENTITY), _arcballSpeed(2.0f)
30 Пустое тело функции.
```

<a id="sym-1837967"></a>

## Camera::~Camera

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 32 · prototype

```
Camera::~Camera()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1837968"></a>

## Camera::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 35 · function

```
CameraPtr Camera::create()
```

AST · строки 35–35

```
35 Возвращает std::make_shared<Camera>()
```

<a id="sym-1837969"></a>

## Camera::setWorldMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 41 · function

```
void Camera::setWorldMatrix(const Matrix44 & mat)
```

Выполняет присваивание _worldMatrix из mat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в _worldMatrix значение mat
```

<a id="sym-1837970"></a>

## Camera::getWorldMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 47 · function

```
const Matrix44 & Camera::getWorldMatrix() const
```

Границы Ctags · строки 47–50

```
49 Возвращает _worldMatrix
```

<a id="sym-1837971"></a>

## Camera::setViewMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 53 · function

```
void Camera::setViewMatrix(const Matrix44 & mat)
```

Выполняет присваивание _viewMatrix из mat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в _viewMatrix значение mat
```

<a id="sym-1837972"></a>

## Camera::getViewMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 59 · function

```
const Matrix44 & Camera::getViewMatrix() const
```

Границы Ctags · строки 59–62

```
61 Возвращает _viewMatrix
```

<a id="sym-1837973"></a>

## Camera::setProjectionMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 65 · function

```
void Camera::setProjectionMatrix(const Matrix44 & mat)
```

Выполняет присваивание _projectionMatrix из mat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в _projectionMatrix значение mat
```

<a id="sym-1837974"></a>

## Camera::getProjectionMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 71 · function

```
const Matrix44 & Camera::getProjectionMatrix() const
```

Границы Ctags · строки 71–74

```
73 Возвращает _projectionMatrix
```

<a id="sym-1837975"></a>

## Camera::getWorldViewProjMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 77 · function

```
Matrix44 Camera::getWorldViewProjMatrix() const
```

AST · строки 77–80

```
79 Возвращает _worldMatrix * _viewMatrix * _projectionMatrix
```

<a id="sym-1837976"></a>

## Camera::getViewPosition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 83 · function

```
Vector3 Camera::getViewPosition() const
```

AST · строки 83–87

```
85 Объявляет — Matrix44 invView = _viewMatrix.getInverse();
86 Возвращает Vector3(invView[3][0], invView[3][1], invView[3][2])
```

<a id="sym-1837977"></a>

## Camera::getViewDirection

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 90 · function

```
Vector3 Camera::getViewDirection() const
```

AST · строки 90–94

```
92 Объявляет — Matrix44 invView = _viewMatrix.getInverse();
93 Возвращает Vector3(invView[2][0], invView[2][1], invView[2][2])
```

<a id="sym-1837978"></a>

## Camera::setViewportSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 101 · function

```
void Camera::setViewportSize(const Vector2 & size)
```

Выполняет присваивание _viewportSize из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в _viewportSize значение size
```

<a id="sym-1837979"></a>

## Camera::getViewportSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 107 · function

```
const Vector2 & Camera::getViewportSize() const
```

Границы Ctags · строки 107–110

```
109 Возвращает _viewportSize
```

<a id="sym-1837980"></a>

## Camera::projectToViewport

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 113 · function

```
Vector3 Camera::projectToViewport(Vector3 v)
```

AST · строки 113–120

```
115 Записывает в v значение transformPointPerspective(getWorldViewProjMatrix(), v)
116 Записывает в v значение v * 0.5f + Vector3(0.5f)
117 Обновляет v[0] операцией *= с _viewportSize[0]
118 Обновляет v[1] операцией *= с _viewportSize[1]
119 Возвращает v
```

<a id="sym-1837981"></a>

## Camera::unprojectFromViewport

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 123 · function

```
Vector3 Camera::unprojectFromViewport(Vector3 v)
```

AST · строки 123–130

```
125 Обновляет v[0] операцией /= с _viewportSize[0]
126 Обновляет v[1] операцией /= с _viewportSize[1]
127 Записывает в v значение v * 2.0f - Vector3(1.0f)
128 Записывает в v значение transformPointPerspective(getWorldViewProjMatrix().getInverse(), v)
129 Возвращает v
```

<a id="sym-1837982"></a>

## Camera::arcballButtonEvent

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 137 · prototype

```
void Camera::arcballButtonEvent(const Vector2 & pos,bool pressed)
```

Комментарий исходника

```
Indicates a button state change, with pos being the instantaneous location of the mouse.
```

<a id="sym-1837983"></a>

## Camera::applyArcballMotion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 140 · prototype

```
bool Camera::applyArcballMotion(const Vector2 & pos)
```

Комментарий исходника

```
Apply mouse motion to the arcball state.
```

<a id="sym-1837984"></a>

## Camera::arcballMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 143 · function

```
Matrix44 Camera::arcballMatrix() const
```

AST · строки 143–146

```
145 Возвращает (_arcballDelta * _arcballQuat).toMatrix()
```

<a id="sym-1837985"></a>

## Camera::createViewMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 153 · prototype

```
Matrix44 Camera::createViewMatrix(const Vector3 & eye,const Vector3 & target,const Vector3 & up)
```

Комментарий исходника

```
Create a view matrix given an eye position, a target position and an up vector.
```

<a id="sym-1837986"></a>

## Camera::createPerspectiveMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 158 · prototype

```
Matrix44 Camera::createPerspectiveMatrix(float left,float right,float bottom,float top,float nearP,float farP)
```

Комментарий исходника

```
Create a perspective projection matrix given a set of clip planes with [-1,1] projected Z.
```

<a id="sym-1837987"></a>

## Camera::createOrthographicMatrix

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 163 · prototype

```
Matrix44 Camera::createOrthographicMatrix(float left,float right,float bottom,float top,float nearP,float farP)
```

Комментарий исходника

```
Create an orthographic projection matrix given a set of clip planes with [-1,1] projected Z.
```

<a id="sym-1837988"></a>

## Camera::createPerspectiveMatrixZP

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 168 · prototype

```
Matrix44 Camera::createPerspectiveMatrixZP(float left,float right,float bottom,float top,float nearP,float farP)
```

Комментарий исходника

```
Create a perspective projection matrix given a set of clip planes with [0,1] projected Z.
```

<a id="sym-1837989"></a>

## Camera::createOrthographicMatrixZP

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 173 · prototype

```
Matrix44 Camera::createOrthographicMatrixZP(float left,float right,float bottom,float top,float nearP,float farP)
```

Комментарий исходника

```
Create an orthographic projection matrix given a set of clip planes with [0,1] projected Z.
```

<a id="sym-1837990"></a>

## Camera::transformPointPerspective

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/Camera.h, строка 179 · function

```
Vector3 Camera::transformPointPerspective(const Matrix44 & m,const Vector3 & v)
```

AST · строки 179–183

```
181 Объявляет — Vector4 res = m.multiply(Vector4(v[0], v[1], v[2], 1.0f));
182 Возвращает Vector3(res[0], res[1], res[2]) / res[3]
```

<a id="sym-1837991"></a>

## CgltfLoader::CgltfLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/CgltfLoader.h, строка 24 · function

```
CgltfLoader::CgltfLoader()
```

AST · строки 24–28

```
24 Инициализирует — : _debugLevel(0)
27 Записывает в _extensions значение { "glb", "GLB", "gltf", "GLTF" }
```

<a id="sym-1837992"></a>

## CgltfLoader::~CgltfLoader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/CgltfLoader.h, строка 29 · function

```
CgltfLoader::~CgltfLoader()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1837993"></a>

## CgltfLoader::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/CgltfLoader.h, строка 32 · function

```
CgltfLoaderPtr CgltfLoader::create()
```

AST · строки 32–32

```
32 Возвращает std::make_shared<CgltfLoader>()
```

<a id="sym-1837994"></a>

## CgltfLoader::load

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/CgltfLoader.h, строка 35 · prototype

```
bool CgltfLoader::load(const FilePath & filePath,MeshList & meshList,bool texcoordVerticalFlip=false)
```

Комментарий исходника

```
Load geometry from file path
```

<a id="sym-1837995"></a>

## cgltf_parse

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 808 · prototype

```
cgltf_result cgltf_parse(const cgltf_options * options,const void * data,cgltf_size size,cgltf_data ** out_data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838019)

<a id="sym-1837996"></a>

## cgltf_parse_file

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 814 · prototype

```
cgltf_result cgltf_parse_file(const cgltf_options * options,const char * path,cgltf_data ** out_data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838020)

<a id="sym-1837997"></a>

## cgltf_load_buffers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 819 · prototype

```
cgltf_result cgltf_load_buffers(const cgltf_options * options,cgltf_data * data,const char * gltf_path)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838027)

<a id="sym-1837998"></a>

## cgltf_load_buffer_base64

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 824 · prototype

```
cgltf_result cgltf_load_buffer_base64(const cgltf_options * options,cgltf_size size,const char * base64,void ** out_data)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838023)

<a id="sym-1837999"></a>

## cgltf_decode_string

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 826 · prototype

```
cgltf_size cgltf_decode_string(char * string)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838025)

<a id="sym-1838000"></a>

## cgltf_decode_uri

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRender/External/Cgltf/cgltf.h, строка 827 · prototype

```
cgltf_size cgltf_decode_uri(char * uri)
```

[Разбор связанной реализации](symbols-1839.md#sym-1838026)

