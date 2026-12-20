# Записи 1932001–1933000

[По модулям](README.md) · [Предыдущий том](symbols-1932.md) · [Следующий том](symbols-1934.md)

<a id="sym-1932001"></a>

## llvm::object::SymbolicFile::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 148 · function

```
basic_symbol_iterator_range llvm::object::SymbolicFile::symbols() const
```

AST · строки 148–150

```
149 Возвращает basic_symbol_iterator_range(symbol_begin(), symbol_end())
```

<a id="sym-1932002"></a>

## llvm::object::SymbolicFile::createSymbolicFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 154 · prototype

```
ErrorOr<std::unique_ptr<SymbolicFile>> llvm::object::SymbolicFile::createSymbolicFile(MemoryBufferRef Object,sys::fs::file_magic Type,LLVMContext * Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932003"></a>

## llvm::object::SymbolicFile::createSymbolicFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 158 · function

```
ErrorOr<std::unique_ptr<SymbolicFile>> llvm::object::SymbolicFile::createSymbolicFile(MemoryBufferRef Object)
```

Возвращает результат createSymbolicFile с аргументами Object, sys::fs::file_magic::unknown, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает createSymbolicFile(Object, sys::fs::file_magic::unknown, nullptr)
```

<a id="sym-1932004"></a>

## llvm::object::SymbolicFile::createSymbolicFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 162 · prototype

```
ErrorOr<OwningBinary<SymbolicFile>> llvm::object::SymbolicFile::createSymbolicFile(StringRef ObjectPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932005"></a>

## llvm::object::SymbolicFile::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 164 · function

```
bool llvm::object::SymbolicFile::classof(const Binary * v)
```

Возвращает результат v->isSymbolic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–166

```
165 Возвращает v->isSymbolic()
```

<a id="sym-1932006"></a>

## llvm::object::BasicSymbolRef::BasicSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 169 · function

```
llvm::object::BasicSymbolRef::BasicSymbolRef(DataRefImpl SymbolP,const SymbolicFile * Owner)
```

AST · строки 169–171

```
171 Инициализирует — : SymbolPimpl(SymbolP), OwningObject(Owner)
171 Пустое тело функции.
```

<a id="sym-1932007"></a>

## llvm::object::BasicSymbolRef::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 173 · function

```
bool llvm::object::BasicSymbolRef::operator ==(const BasicSymbolRef & Other) const
```

Результат определяет оператор == для левого операнда SymbolPimpl и правого операнда Other.SymbolPimpl.

AST · строки 173–175

```
174 Возвращает SymbolPimpl == Other.SymbolPimpl
```

<a id="sym-1932008"></a>

## llvm::object::BasicSymbolRef::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 177 · function

```
bool llvm::object::BasicSymbolRef::operator <(const BasicSymbolRef & Other) const
```

Результат определяет оператор < для левого операнда SymbolPimpl и правого операнда Other.SymbolPimpl.

AST · строки 177–179

```
178 Возвращает SymbolPimpl < Other.SymbolPimpl
```

<a id="sym-1932009"></a>

## llvm::object::BasicSymbolRef::moveNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 181 · function

```
void llvm::object::BasicSymbolRef::moveNext()
```

Возвращает результат OwningObject->moveSymbolNext с аргументами SymbolPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает OwningObject->moveSymbolNext(SymbolPimpl)
```

<a id="sym-1932010"></a>

## llvm::object::BasicSymbolRef::printName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 185 · function

```
std::error_code llvm::object::BasicSymbolRef::printName(raw_ostream & OS) const
```

Возвращает результат OwningObject->printSymbolName с аргументами OS, SymbolPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает OwningObject->printSymbolName(OS, SymbolPimpl)
```

<a id="sym-1932011"></a>

## llvm::object::BasicSymbolRef::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 189 · function

```
uint32_t llvm::object::BasicSymbolRef::getFlags() const
```

Возвращает результат OwningObject->getSymbolFlags с аргументами SymbolPimpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает OwningObject->getSymbolFlags(SymbolPimpl)
```

<a id="sym-1932012"></a>

## llvm::object::BasicSymbolRef::getRawDataRefImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 193 · function

```
DataRefImpl llvm::object::BasicSymbolRef::getRawDataRefImpl() const
```

AST · строки 193–195

```
194 Возвращает SymbolPimpl
```

<a id="sym-1932013"></a>

## llvm::object::BasicSymbolRef::getObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/SymbolicFile.h, строка 197 · function

```
const SymbolicFile * llvm::object::BasicSymbolRef::getObject() const
```

AST · строки 197–199

```
198 Возвращает OwningObject
```

<a id="sym-1932014"></a>

## llvm::opt::Arg::Arg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 32 · prototype

```
llvm::opt::Arg::Arg(const Arg &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932015"></a>

## llvm::opt::Arg::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 33 · prototype

```
void llvm::opt::Arg::operator =(const Arg &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932016"></a>

## llvm::opt::Arg::Arg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 62 · prototype

```
llvm::opt::Arg::Arg(const Option Opt,StringRef Spelling,unsigned Index,const Arg * BaseArg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932017"></a>

## llvm::opt::Arg::Arg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 64 · prototype

```
llvm::opt::Arg::Arg(const Option Opt,StringRef Spelling,unsigned Index,const char * Value0,const Arg * BaseArg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932018"></a>

## llvm::opt::Arg::Arg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 66 · prototype

```
llvm::opt::Arg::Arg(const Option Opt,StringRef Spelling,unsigned Index,const char * Value0,const char * Value1,const Arg * BaseArg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932019"></a>

## llvm::opt::Arg::~Arg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 68 · prototype

```
llvm::opt::Arg::~Arg()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932020"></a>

## llvm::opt::Arg::getOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 70 · function

```
const Option & llvm::opt::Arg::getOption() const
```

Границы Ctags · строки 70–70

```
70 Возвращает Opt
```

<a id="sym-1932021"></a>

## llvm::opt::Arg::getSpelling

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 71 · function

```
StringRef llvm::opt::Arg::getSpelling() const
```

AST · строки 71–71

```
71 Возвращает Spelling
```

<a id="sym-1932022"></a>

## llvm::opt::Arg::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 72 · function

```
unsigned llvm::opt::Arg::getIndex() const
```

AST · строки 72–72

```
72 Возвращает Index
```

<a id="sym-1932023"></a>

## llvm::opt::Arg::getBaseArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 78 · function

```
const Arg & llvm::opt::Arg::getBaseArg() const
```

Границы Ctags · строки 78–80

```
79 Возвращает BaseArg ? *BaseArg : *this
```

<a id="sym-1932024"></a>

## llvm::opt::Arg::setBaseArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 81 · function

```
void llvm::opt::Arg::setBaseArg(const Arg * BaseArg)
```

Выполняет присваивание this->BaseArg из BaseArg. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–81

```
81 Записывает в this->BaseArg значение BaseArg
```

<a id="sym-1932025"></a>

## llvm::opt::Arg::getOwnsValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 83 · function

```
bool llvm::opt::Arg::getOwnsValues() const
```

AST · строки 83–83

```
83 Возвращает OwnsValues
```

<a id="sym-1932026"></a>

## llvm::opt::Arg::setOwnsValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 84 · function

```
void llvm::opt::Arg::setOwnsValues(bool Value) const
```

Выполняет присваивание OwnsValues из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в OwnsValues значение Value
```

<a id="sym-1932027"></a>

## llvm::opt::Arg::isClaimed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 86 · function

```
bool llvm::opt::Arg::isClaimed() const
```

AST · строки 86–86

```
86 Возвращает getBaseArg().Claimed
```

<a id="sym-1932028"></a>

## llvm::opt::Arg::claim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 89 · function

```
void llvm::opt::Arg::claim() const
```

AST · строки 89–89

```
89 Записывает в getBaseArg().Claimed значение true
```

<a id="sym-1932029"></a>

## llvm::opt::Arg::getNumValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 91 · function

```
unsigned llvm::opt::Arg::getNumValues() const
```

Возвращает результат Values.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает Values.size()
```

<a id="sym-1932030"></a>

## llvm::opt::Arg::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 92 · function

```
const char * llvm::opt::Arg::getValue(unsigned N=0) const
```

Возвращает результат индексирования Values значением N. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 92–94

```
93 Возвращает Values[N]
```

<a id="sym-1932031"></a>

## llvm::opt::Arg::getValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 96 · function

```
SmallVectorImpl<const char * > & llvm::opt::Arg::getValues()
```

Границы Ctags · строки 96–96

```
96 Возвращает Values
```

<a id="sym-1932032"></a>

## llvm::opt::Arg::getValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 97 · function

```
const SmallVectorImpl<const char * > & llvm::opt::Arg::getValues() const
```

Границы Ctags · строки 97–97

```
97 Возвращает Values
```

<a id="sym-1932033"></a>

## llvm::opt::Arg::containsValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 99 · function

```
bool llvm::opt::Arg::containsValue(StringRef Value) const
```

AST · строки 99–104

```
100 Цикл — for (unsigned i = 0, e = getNumValues(); i != e; ++i)
101   Если (Values[i] == Value)
102     Возвращает true
103 Возвращает false
```

<a id="sym-1932034"></a>

## llvm::opt::Arg::render

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 107 · prototype

```
void llvm::opt::Arg::render(const ArgList & Args,ArgStringList & Output) const
```

Комментарий исходника

```
\brief Append the argument onto the given array as strings.
```

<a id="sym-1932035"></a>

## llvm::opt::Arg::renderAsInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 114 · prototype

```
void llvm::opt::Arg::renderAsInput(const ArgList & Args,ArgStringList & Output) const
```

Комментарий исходника

```
\brief Append the argument, render as an input, onto the given
array as strings.

The distinction is that some options only render their values
when rendered as a input (e.g., Xlinker).
```

<a id="sym-1932036"></a>

## llvm::opt::Arg::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 116 · prototype

```
void llvm::opt::Arg::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932037"></a>

## llvm::opt::Arg::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Arg.h, строка 120 · prototype

```
std::string llvm::opt::Arg::getAsString(const ArgList & Args) const
```

Комментарий исходника

```
\brief Return a formatted version of the argument and
its values, for debugging and diagnostics.
```

<a id="sym-1932038"></a>

## llvm::opt::arg_iterator::SkipToNextArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 48 · prototype

```
void llvm::opt::arg_iterator::SkipToNextArg()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-1933.md#sym-1932039) · [строка 70](symbols-1933.md#sym-1932043)

<a id="sym-1932039"></a>

## llvm::opt::arg_iterator::arg_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 57 · function

```
llvm::opt::arg_iterator::arg_iterator(SmallVectorImpl<Arg * >::const_iterator it,const ArgList & Args,OptSpecifier Id0=0U,OptSpecifier Id1=0U,OptSpecifier Id2=0U)
```

AST · строки 57–62

```
60 Инициализирует — : Current(it), Args(Args), Id0(Id0), Id1(Id1), Id2(Id2)
61 Вызывает SkipToNextArg()
```

<a id="sym-1932040"></a>

## llvm::opt::arg_iterator::operator const Arg*

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 64 · function

```
llvm::opt::arg_iterator::operator const Arg*()
```

Границы Ctags · строки 64–64

```
64 Возвращает *Current
```

<a id="sym-1932041"></a>

## llvm::opt::arg_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 65 · function

```
reference llvm::opt::arg_iterator::operator *() const
```

AST · строки 65–65

```
65 Возвращает *Current
```

<a id="sym-1932042"></a>

## llvm::opt::arg_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 66 · function

```
pointer llvm::opt::arg_iterator::operator ->() const
```

AST · строки 66–66

```
66 Возвращает Current
```

<a id="sym-1932043"></a>

## llvm::opt::arg_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 68 · function

```
arg_iterator & llvm::opt::arg_iterator::operator ++()
```

Границы Ctags · строки 68–72

```
69 Операция — ++Current
70 Вызывает SkipToNextArg()
71 Возвращает *this
```

<a id="sym-1932044"></a>

## llvm::opt::arg_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 74 · function

```
arg_iterator llvm::opt::arg_iterator::operator ++(int)
```

AST · строки 74–78

```
75 Объявляет — arg_iterator tmp(*this);
76 Операция — ++(*this)
77 Возвращает tmp
```

<a id="sym-1932045"></a>

## llvm::opt::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 80 · function

```
bool llvm::opt::operator ==(arg_iterator LHS,arg_iterator RHS)
```

Результат определяет оператор == для левого операнда LHS.Current и правого операнда RHS.Current.

AST · строки 80–82

```
81 Возвращает LHS.Current == RHS.Current
```

<a id="sym-1932046"></a>

## llvm::opt::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 83 · function

```
bool llvm::opt::operator !=(arg_iterator LHS,arg_iterator RHS)
```

AST · строки 83–85

```
84 Возвращает !(LHS == RHS)
```

<a id="sym-1932047"></a>

## llvm::opt::ArgList::ArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 110 · prototype

```
llvm::opt::ArgList::ArgList()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932048"></a>

## llvm::opt::ArgList::ArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 116 · function

```
llvm::opt::ArgList::ArgList(ArgList && RHS)
```

AST · строки 116–116

```
116 Инициализирует — : Args(std::move(RHS.Args))
116 Вызывает RHS.Args.clear()
```

<a id="sym-1932049"></a>

## llvm::opt::ArgList::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 117 · function

```
ArgList & llvm::opt::ArgList::operator =(ArgList && RHS)
```

Границы Ctags · строки 117–121

```
118 Записывает в Args значение std::move(RHS.Args)
119 Вызывает RHS.Args.clear()
120 Возвращает *this
```

<a id="sym-1932050"></a>

## llvm::opt::ArgList::~ArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 123 · prototype

```
llvm::opt::ArgList::~ArgList()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932051"></a>

## llvm::opt::ArgList::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 131 · prototype

```
void llvm::opt::ArgList::append(Arg * A)
```

Комментарий исходника

```
append - Append \p A to the arg list.
```

<a id="sym-1932052"></a>

## llvm::opt::ArgList::getArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 133 · function

```
arglist_type & llvm::opt::ArgList::getArgs()
```

Границы Ctags · строки 133–133

```
133 Возвращает Args
```

<a id="sym-1932053"></a>

## llvm::opt::ArgList::getArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 134 · function

```
const arglist_type & llvm::opt::ArgList::getArgs() const
```

Границы Ctags · строки 134–134

```
134 Возвращает Args
```

<a id="sym-1932054"></a>

## llvm::opt::ArgList::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 136 · function

```
unsigned llvm::opt::ArgList::size() const
```

Возвращает результат Args.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает Args.size()
```

<a id="sym-1932055"></a>

## llvm::opt::ArgList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 142 · function

```
iterator llvm::opt::ArgList::begin()
```

Возвращает результат Args.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Args.begin()
```

<a id="sym-1932056"></a>

## llvm::opt::ArgList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 143 · function

```
iterator llvm::opt::ArgList::end()
```

Возвращает результат Args.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает Args.end()
```

<a id="sym-1932057"></a>

## llvm::opt::ArgList::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 145 · function

```
reverse_iterator llvm::opt::ArgList::rbegin()
```

Возвращает результат Args.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает Args.rbegin()
```

<a id="sym-1932058"></a>

## llvm::opt::ArgList::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 146 · function

```
reverse_iterator llvm::opt::ArgList::rend()
```

Возвращает результат Args.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает Args.rend()
```

<a id="sym-1932059"></a>

## llvm::opt::ArgList::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 148 · function

```
const_iterator llvm::opt::ArgList::begin() const
```

Возвращает результат Args.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает Args.begin()
```

<a id="sym-1932060"></a>

## llvm::opt::ArgList::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 149 · function

```
const_iterator llvm::opt::ArgList::end() const
```

Возвращает результат Args.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает Args.end()
```

<a id="sym-1932061"></a>

## llvm::opt::ArgList::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 151 · function

```
const_reverse_iterator llvm::opt::ArgList::rbegin() const
```

Возвращает результат Args.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает Args.rbegin()
```

<a id="sym-1932062"></a>

## llvm::opt::ArgList::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 152 · function

```
const_reverse_iterator llvm::opt::ArgList::rend() const
```

Возвращает результат Args.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает Args.rend()
```

<a id="sym-1932063"></a>

## llvm::opt::ArgList::filtered_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 154 · function

```
arg_iterator llvm::opt::ArgList::filtered_begin(OptSpecifier Id0=0U,OptSpecifier Id1=0U,OptSpecifier Id2=0U) const
```

AST · строки 154–157

```
156 Возвращает arg_iterator(Args.begin(), *this, Id0, Id1, Id2)
```

<a id="sym-1932064"></a>

## llvm::opt::ArgList::filtered_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 158 · function

```
arg_iterator llvm::opt::ArgList::filtered_end() const
```

AST · строки 158–160

```
159 Возвращает arg_iterator(Args.end(), *this)
```

<a id="sym-1932065"></a>

## llvm::opt::ArgList::filtered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 162 · function

```
iterator_range<arg_iterator> llvm::opt::ArgList::filtered(OptSpecifier Id0=0U,OptSpecifier Id1=0U,OptSpecifier Id2=0U) const
```

AST · строки 162–166

```
165 Возвращает make_range(filtered_begin(Id0, Id1, Id2), filtered_end())
```

<a id="sym-1932066"></a>

## llvm::opt::ArgList::eraseArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 173 · prototype

```
void llvm::opt::ArgList::eraseArg(OptSpecifier Id)
```

Комментарий исходника

```
eraseArg - Remove any option matching \p Id.
```

<a id="sym-1932067"></a>

## llvm::opt::ArgList::hasArgNoClaim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 182 · function

```
bool llvm::opt::ArgList::hasArgNoClaim(OptSpecifier Id) const
```

AST · строки 182–184

```
183 Возвращает getLastArgNoClaim(Id) != nullptr
```

<a id="sym-1932068"></a>

## llvm::opt::ArgList::hasArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 185 · function

```
bool llvm::opt::ArgList::hasArg(OptSpecifier Id) const
```

AST · строки 185–187

```
186 Возвращает getLastArg(Id) != nullptr
```

<a id="sym-1932069"></a>

## llvm::opt::ArgList::hasArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 188 · function

```
bool llvm::opt::ArgList::hasArg(OptSpecifier Id0,OptSpecifier Id1) const
```

AST · строки 188–190

```
189 Возвращает getLastArg(Id0, Id1) != nullptr
```

<a id="sym-1932070"></a>

## llvm::opt::ArgList::hasArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 191 · function

```
bool llvm::opt::ArgList::hasArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2) const
```

AST · строки 191–193

```
192 Возвращает getLastArg(Id0, Id1, Id2) != nullptr
```

<a id="sym-1932071"></a>

## llvm::opt::ArgList::getLastArgNoClaim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 198 · prototype

```
Arg * llvm::opt::ArgList::getLastArgNoClaim(OptSpecifier Id) const
```

Употребления имени в той же области · [строка 183](symbols-1933.md#sym-1932067)

Комментарий исходника

```
getLastArg - Return the last argument matching \p Id, or null.

\p Claim Whether the argument should be claimed, if it exists.
```

<a id="sym-1932072"></a>

## llvm::opt::ArgList::getLastArgNoClaim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 199 · prototype

```
Arg * llvm::opt::ArgList::getLastArgNoClaim(OptSpecifier Id0,OptSpecifier Id1) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1933.md#sym-1932067)

<a id="sym-1932073"></a>

## llvm::opt::ArgList::getLastArgNoClaim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 200 · prototype

```
Arg * llvm::opt::ArgList::getLastArgNoClaim(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1933.md#sym-1932067)

<a id="sym-1932074"></a>

## llvm::opt::ArgList::getLastArgNoClaim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 202 · prototype

```
Arg * llvm::opt::ArgList::getLastArgNoClaim(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2,OptSpecifier Id3) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1933.md#sym-1932067)

<a id="sym-1932075"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 204 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932076"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 205 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932077"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 206 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932078"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 207 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2,OptSpecifier Id3) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932079"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 209 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2,OptSpecifier Id3,OptSpecifier Id4) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932080"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 211 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2,OptSpecifier Id3,OptSpecifier Id4,OptSpecifier Id5) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932081"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 213 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2,OptSpecifier Id3,OptSpecifier Id4,OptSpecifier Id5,OptSpecifier Id6) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932082"></a>

## llvm::opt::ArgList::getLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 216 · prototype

```
Arg * llvm::opt::ArgList::getLastArg(OptSpecifier Id0,OptSpecifier Id1,OptSpecifier Id2,OptSpecifier Id3,OptSpecifier Id4,OptSpecifier Id5,OptSpecifier Id6,OptSpecifier Id7) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 186](symbols-1933.md#sym-1932068) · [строка 189](symbols-1933.md#sym-1932069) · [строка 192](symbols-1933.md#sym-1932070)

<a id="sym-1932083"></a>

## llvm::opt::ArgList::getArgString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 221 · prototype

```
const char * llvm::opt::ArgList::getArgString(unsigned Index) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932084"></a>

## llvm::opt::ArgList::getNumInputArgStrings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 226 · prototype

```
unsigned llvm::opt::ArgList::getNumInputArgStrings() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932085"></a>

## llvm::opt::ArgList::getLastArgValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 233 · prototype

```
StringRef llvm::opt::ArgList::getLastArgValue(OptSpecifier Id,StringRef Default="") const
```

Комментарий исходника

```
getLastArgValue - Return the value of the last argument, or a default.
```

<a id="sym-1932086"></a>

## llvm::opt::ArgList::getAllArgValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 238 · prototype

```
std::vector<std::string> llvm::opt::ArgList::getAllArgValues(OptSpecifier Id) const
```

Комментарий исходника

```
getAllArgValues - Get the values of all instances of the given argument
as strings.
```

<a id="sym-1932087"></a>

## llvm::opt::ArgList::hasFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 248 · prototype

```
bool llvm::opt::ArgList::hasFlag(OptSpecifier Pos,OptSpecifier Neg,bool Default=true) const
```

Комментарий исходника

```
hasFlag - Given an option \p Pos and its negative form \p Neg, return
true if the option is present, false if the negation is present, and
\p Default if neither option is given. If both the option and its
negation are present, the last one wins.
```

<a id="sym-1932088"></a>

## llvm::opt::ArgList::hasFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 254 · prototype

```
bool llvm::opt::ArgList::hasFlag(OptSpecifier Pos,OptSpecifier PosAlias,OptSpecifier Neg,bool Default=true) const
```

Комментарий исходника

```
hasFlag - Given an option \p Pos, an alias \p PosAlias and its negative
form \p Neg, return true if the option or its alias is present, false if
the negation is present, and \p Default if none of the options are
given. If multiple options are present, the last one wins.
```

<a id="sym-1932089"></a>

## llvm::opt::ArgList::AddLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 258 · prototype

```
void llvm::opt::ArgList::AddLastArg(ArgStringList & Output,OptSpecifier Id0) const
```

Комментарий исходника

```
AddLastArg - Render only the last argument match \p Id0, if present.
```

<a id="sym-1932090"></a>

## llvm::opt::ArgList::AddLastArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 259 · prototype

```
void llvm::opt::ArgList::AddLastArg(ArgStringList & Output,OptSpecifier Id0,OptSpecifier Id1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932091"></a>

## llvm::opt::ArgList::AddAllArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 263 · prototype

```
void llvm::opt::ArgList::AddAllArgs(ArgStringList & Output,OptSpecifier Id0,OptSpecifier Id1=0U,OptSpecifier Id2=0U) const
```

Комментарий исходника

```
AddAllArgs - Render all arguments matching the given ids.
```

<a id="sym-1932092"></a>

## llvm::opt::ArgList::AddAllArgValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 268 · prototype

```
void llvm::opt::ArgList::AddAllArgValues(ArgStringList & Output,OptSpecifier Id0,OptSpecifier Id1=0U,OptSpecifier Id2=0U) const
```

Комментарий исходника

```
AddAllArgValues - Render the argument values of all arguments
matching the given ids.
```

<a id="sym-1932093"></a>

## llvm::opt::ArgList::AddAllArgsTranslated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 277 · prototype

```
void llvm::opt::ArgList::AddAllArgsTranslated(ArgStringList & Output,OptSpecifier Id0,const char * Translation,bool Joined=false) const
```

Комментарий исходника

```
AddAllArgsTranslated - Render all the arguments matching the
given ids, but forced to separate args and using the provided
name instead of the first option value.

\param Joined - If true, render the argument as joined with
the option specifier.
```

<a id="sym-1932094"></a>

## llvm::opt::ArgList::ClaimAllArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 283 · prototype

```
void llvm::opt::ArgList::ClaimAllArgs(OptSpecifier Id0) const
```

Комментарий исходника

```
ClaimAllArgs - Claim all arguments which match the given
option id.
```

<a id="sym-1932095"></a>

## llvm::opt::ArgList::ClaimAllArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 287 · prototype

```
void llvm::opt::ArgList::ClaimAllArgs() const
```

Комментарий исходника

```
ClaimAllArgs - Claim all arguments.
```

<a id="sym-1932096"></a>

## llvm::opt::ArgList::MakeArgStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 295 · prototype

```
const char * llvm::opt::ArgList::MakeArgStringRef(StringRef Str) const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932097"></a>

## llvm::opt::ArgList::MakeArgString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 296 · function

```
const char * llvm::opt::ArgList::MakeArgString(const Twine & Str) const
```

AST · строки 296–299

```
297 Объявляет — SmallString<256> Buf;
298 Возвращает MakeArgStringRef(Str.toStringRef(Buf))
```

<a id="sym-1932098"></a>

## llvm::opt::ArgList::GetOrMakeJoinedArgString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 303 · prototype

```
const char * llvm::opt::ArgList::GetOrMakeJoinedArgString(unsigned Index,StringRef LHS,StringRef RHS) const
```

Комментарий исходника

```
\brief Create an arg string for (\p LHS + \p RHS), reusing the
string at \p Index if possible.
```

<a id="sym-1932099"></a>

## llvm::opt::InputArgList::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 329 · prototype

```
void llvm::opt::InputArgList::releaseMemory()
```

Комментарий исходника

```
Release allocated arguments.
```

<a id="sym-1932100"></a>

## llvm::opt::InputArgList::InputArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 332 · prototype

```
llvm::opt::InputArgList::InputArgList(const char * const * ArgBegin,const char * const * ArgEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932101"></a>

## llvm::opt::InputArgList::InputArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 333 · function

```
llvm::opt::InputArgList::InputArgList(InputArgList && RHS)
```

AST · строки 333–336

```
334 Инициализирует — : ArgList(std::move(RHS)), ArgStrings(std::move(RHS.ArgStrings)), SynthesizedStrings(std::move(RHS.SynthesizedStrings)), NumInputArgStrings(RHS.NumInputArgStrings)
336 Пустое тело функции.
```

<a id="sym-1932102"></a>

## llvm::opt::InputArgList::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 337 · function

```
InputArgList & llvm::opt::InputArgList::operator =(InputArgList && RHS)
```

Границы Ctags · строки 337–344

```
338 Вызывает releaseMemory()
339 Вызывает ArgList::operator=(std::move(RHS))
340 Записывает в ArgStrings значение std::move(RHS.ArgStrings)
341 Записывает в SynthesizedStrings значение std::move(RHS.SynthesizedStrings)
342 Записывает в NumInputArgStrings значение RHS.NumInputArgStrings
343 Возвращает *this
```

<a id="sym-1932103"></a>

## llvm::opt::InputArgList::~InputArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 345 · function

```
llvm::opt::InputArgList::~InputArgList()
```

Передаёт управление releaseMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–345

```
345 Вызывает releaseMemory()
```

<a id="sym-1932104"></a>

## llvm::opt::InputArgList::getArgString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 347 · function

```
const char * llvm::opt::InputArgList::getArgString(unsigned Index) const
```

Возвращает результат индексирования ArgStrings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ArgStrings.

AST · строки 347–349

```
348 Возвращает ArgStrings[Index]
```

<a id="sym-1932105"></a>

## llvm::opt::InputArgList::getNumInputArgStrings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 351 · function

```
unsigned llvm::opt::InputArgList::getNumInputArgStrings() const
```

AST · строки 351–353

```
352 Возвращает NumInputArgStrings
```

<a id="sym-1932106"></a>

## llvm::opt::InputArgList::MakeIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 360 · prototype

```
unsigned llvm::opt::InputArgList::MakeIndex(StringRef String0) const
```

Комментарий исходника

```
MakeIndex - Get an index for the given string(s).
```

<a id="sym-1932107"></a>

## llvm::opt::InputArgList::MakeIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 361 · prototype

```
unsigned llvm::opt::InputArgList::MakeIndex(StringRef String0,StringRef String1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932108"></a>

## llvm::opt::InputArgList::MakeArgStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 364 · prototype

```
const char * llvm::opt::InputArgList::MakeArgStringRef(StringRef Str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932109"></a>

## llvm::opt::DerivedArgList::DerivedArgList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 379 · prototype

```
llvm::opt::DerivedArgList::DerivedArgList(const InputArgList & BaseArgs)
```

Комментарий исходника

```
Construct a new derived arg list from \p BaseArgs.
```

<a id="sym-1932110"></a>

## llvm::opt::DerivedArgList::getArgString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 381 · function

```
const char * llvm::opt::DerivedArgList::getArgString(unsigned Index) const
```

Возвращает результат BaseArgs.getArgString с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–383

```
382 Возвращает BaseArgs.getArgString(Index)
```

<a id="sym-1932111"></a>

## llvm::opt::DerivedArgList::getNumInputArgStrings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 385 · function

```
unsigned llvm::opt::DerivedArgList::getNumInputArgStrings() const
```

Возвращает результат BaseArgs.getNumInputArgStrings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–387

```
386 Возвращает BaseArgs.getNumInputArgStrings()
```

<a id="sym-1932112"></a>

## llvm::opt::DerivedArgList::getBaseArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 389 · function

```
const InputArgList & llvm::opt::DerivedArgList::getBaseArgs() const
```

Границы Ctags · строки 389–391

```
390 Возвращает BaseArgs
```

<a id="sym-1932113"></a>

## llvm::opt::DerivedArgList::AddSynthesizedArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 398 · prototype

```
void llvm::opt::DerivedArgList::AddSynthesizedArg(Arg * A)
```

Комментарий исходника

```
AddSynthesizedArg - Add a argument to the list of synthesized arguments
(to be freed).
```

<a id="sym-1932114"></a>

## llvm::opt::DerivedArgList::MakeArgStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 401 · prototype

```
const char * llvm::opt::DerivedArgList::MakeArgStringRef(StringRef Str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932115"></a>

## llvm::opt::DerivedArgList::AddFlagArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 405 · function

```
void llvm::opt::DerivedArgList::AddFlagArg(const Arg * BaseArg,const Option Opt)
```

AST · строки 405–407

```
406 Вызывает append(MakeFlagArg(BaseArg, Opt))
```

<a id="sym-1932116"></a>

## llvm::opt::DerivedArgList::AddPositionalArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 412 · function

```
void llvm::opt::DerivedArgList::AddPositionalArg(const Arg * BaseArg,const Option Opt,StringRef Value)
```

AST · строки 412–415

```
414 Вызывает append(MakePositionalArg(BaseArg, Opt, Value))
```

<a id="sym-1932117"></a>

## llvm::opt::DerivedArgList::AddSeparateArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 421 · function

```
void llvm::opt::DerivedArgList::AddSeparateArg(const Arg * BaseArg,const Option Opt,StringRef Value)
```

AST · строки 421–424

```
423 Вызывает append(MakeSeparateArg(BaseArg, Opt, Value))
```

<a id="sym-1932118"></a>

## llvm::opt::DerivedArgList::AddJoinedArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 429 · function

```
void llvm::opt::DerivedArgList::AddJoinedArg(const Arg * BaseArg,const Option Opt,StringRef Value)
```

AST · строки 429–432

```
431 Вызывает append(MakeJoinedArg(BaseArg, Opt, Value))
```

<a id="sym-1932119"></a>

## llvm::opt::DerivedArgList::MakeFlagArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 436 · prototype

```
Arg * llvm::opt::DerivedArgList::MakeFlagArg(const Arg * BaseArg,const Option Opt) const
```

Комментарий исходника

```
MakeFlagArg - Construct a new FlagArg for the given option \p Id.
```

<a id="sym-1932120"></a>

## llvm::opt::DerivedArgList::MakePositionalArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 440 · prototype

```
Arg * llvm::opt::DerivedArgList::MakePositionalArg(const Arg * BaseArg,const Option Opt,StringRef Value) const
```

Комментарий исходника

```
MakePositionalArg - Construct a new Positional arg for the
given option \p Id, with the provided \p Value.
```

<a id="sym-1932121"></a>

## llvm::opt::DerivedArgList::MakeSeparateArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 445 · prototype

```
Arg * llvm::opt::DerivedArgList::MakeSeparateArg(const Arg * BaseArg,const Option Opt,StringRef Value) const
```

Комментарий исходника

```
MakeSeparateArg - Construct a new Positional arg for the
given option \p Id, with the provided \p Value.
```

<a id="sym-1932122"></a>

## llvm::opt::DerivedArgList::MakeJoinedArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/ArgList.h, строка 450 · prototype

```
Arg * llvm::opt::DerivedArgList::MakeJoinedArg(const Arg * BaseArg,const Option Opt,StringRef Value) const
```

Комментарий исходника

```
MakeJoinedArg - Construct a new Positional arg for the
given option \p Id, with the provided \p Value.
```

<a id="sym-1932123"></a>

## llvm::opt::OptSpecifier::OptSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 24 · prototype

```
llvm::opt::OptSpecifier::OptSpecifier(bool)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932124"></a>

## llvm::opt::OptSpecifier::OptSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 27 · function

```
llvm::opt::OptSpecifier::OptSpecifier()
```

AST · строки 27–27

```
27 Инициализирует — : ID(0)
27 Пустое тело функции.
```

<a id="sym-1932125"></a>

## llvm::opt::OptSpecifier::OptSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 28 · function

```
llvm::opt::OptSpecifier::OptSpecifier(unsigned ID)
```

AST · строки 28–28

```
28 Инициализирует — : ID(ID)
28 Пустое тело функции.
```

<a id="sym-1932126"></a>

## llvm::opt::OptSpecifier::OptSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 29 · prototype

```
llvm::opt::OptSpecifier::OptSpecifier(const Option * Opt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932127"></a>

## llvm::opt::OptSpecifier::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 31 · function

```
bool llvm::opt::OptSpecifier::isValid() const
```

Результат определяет оператор != для левого операнда ID и правого операнда 0.

AST · строки 31–31

```
31 Возвращает ID != 0
```

<a id="sym-1932128"></a>

## llvm::opt::OptSpecifier::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 33 · function

```
unsigned llvm::opt::OptSpecifier::getID() const
```

AST · строки 33–33

```
33 Возвращает ID
```

<a id="sym-1932129"></a>

## llvm::opt::OptSpecifier::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 35 · function

```
bool llvm::opt::OptSpecifier::operator ==(OptSpecifier Opt) const
```

AST · строки 35–35

```
35 Возвращает ID == Opt.getID()
```

<a id="sym-1932130"></a>

## llvm::opt::OptSpecifier::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptSpecifier.h, строка 36 · function

```
bool llvm::opt::OptSpecifier::operator !=(OptSpecifier Opt) const
```

AST · строки 36–36

```
36 Возвращает !(*this == Opt)
```

<a id="sym-1932131"></a>

## llvm::opt::OptTable::getInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 70 · function

```
const Info & llvm::opt::OptTable::getInfo(OptSpecifier Opt) const
```

Границы Ctags · строки 70–74

```
71 Объявляет — unsigned id = Opt.getID();
72 Вызывает assert(id > 0 && id - 1 < getNumOptions() && "Invalid Option ID.")
73 Возвращает OptionInfos[id - 1]
```

<a id="sym-1932132"></a>

## llvm::opt::OptTable::OptTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 77 · prototype

```
llvm::opt::OptTable::OptTable(const Info * OptionInfos,unsigned NumOptionInfos,bool IgnoreCase=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932133"></a>

## llvm::opt::OptTable::~OptTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 81 · prototype

```
llvm::opt::OptTable::~OptTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932134"></a>

## llvm::opt::OptTable::getNumOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 84 · function

```
unsigned llvm::opt::OptTable::getNumOptions() const
```

AST · строки 84–84

```
84 Возвращает NumOptionInfos
```

<a id="sym-1932135"></a>

## llvm::opt::OptTable::getOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 90 · prototype

```
const Option llvm::opt::OptTable::getOption(OptSpecifier Opt) const
```

Комментарий исходника

```
\brief Get the given Opt's Option instance, lazily creating it
if necessary.

\return The option, or null for the INVALID option id.
```

<a id="sym-1932136"></a>

## llvm::opt::OptTable::getOptionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 93 · function

```
const char * llvm::opt::OptTable::getOptionName(OptSpecifier id) const
```

AST · строки 93–95

```
94 Возвращает getInfo(id).Name
```

<a id="sym-1932137"></a>

## llvm::opt::OptTable::getOptionKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 98 · function

```
unsigned llvm::opt::OptTable::getOptionKind(OptSpecifier id) const
```

AST · строки 98–100

```
99 Возвращает getInfo(id).Kind
```

<a id="sym-1932138"></a>

## llvm::opt::OptTable::getOptionGroupID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 103 · function

```
unsigned llvm::opt::OptTable::getOptionGroupID(OptSpecifier id) const
```

AST · строки 103–105

```
104 Возвращает getInfo(id).GroupID
```

<a id="sym-1932139"></a>

## llvm::opt::OptTable::getOptionHelpText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 108 · function

```
const char * llvm::opt::OptTable::getOptionHelpText(OptSpecifier id) const
```

AST · строки 108–110

```
109 Возвращает getInfo(id).HelpText
```

<a id="sym-1932140"></a>

## llvm::opt::OptTable::getOptionMetaVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 114 · function

```
const char * llvm::opt::OptTable::getOptionMetaVar(OptSpecifier id) const
```

AST · строки 114–116

```
115 Возвращает getInfo(id).MetaVar
```

<a id="sym-1932141"></a>

## llvm::opt::OptTable::ParseOneArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 132 · prototype

```
Arg * llvm::opt::OptTable::ParseOneArg(const ArgList & Args,unsigned & Index,unsigned FlagsToInclude=0,unsigned FlagsToExclude=0) const
```

Комментарий исходника

```
\brief Parse a single argument; returning the new argument and
updating Index.

\param [in,out] Index - The current parsing position in the argument
string list; on return this will be the index of the next argument
string to parse.
\param [in] FlagsToInclude - Only parse options with any of these flags.
Zero is the default which includes all flags.
\param [in] FlagsToExclude - Don't parse options with this flag.  Zero
is the default and means exclude nothing.

\return The parsed argument, or 0 if the argument is missing values
(in which case Index still points at the conceptual next argument string
to parse).
```

<a id="sym-1932142"></a>

## llvm::opt::OptTable::findOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 136 · prototype

```
Option llvm::opt::OptTable::findOption(const char * normalizedName,unsigned FlagsToInclude=0,unsigned FlagsToExclude=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932143"></a>

## llvm::opt::OptTable::ParseArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 156 · prototype

```
InputArgList llvm::opt::OptTable::ParseArgs(ArrayRef<const char * > Args,unsigned & MissingArgIndex,unsigned & MissingArgCount,unsigned FlagsToInclude=0,unsigned FlagsToExclude=0) const
```

Комментарий исходника

```
\brief Parse an list of arguments into an InputArgList.

The resulting InputArgList will reference the strings in [\p ArgBegin,
\p ArgEnd), and their lifetime should extend past that of the returned
InputArgList.

The only error that can occur in this routine is if an argument is
missing values; in this case \p MissingArgCount will be non-zero.

\param MissingArgIndex - On error, the index of the option which could
not be parsed.
\param MissingArgCount - On error, the number of missing options.
\param FlagsToInclude - Only parse options with any of these flags.
Zero is the default which includes all flags.
\param FlagsToExclude - Don't parse options with this flag.  Zero
is the default and means exclude nothing.
\return An InputArgList; on error this will contain all the options
which could be parsed.
```

<a id="sym-1932144"></a>

## llvm::opt::OptTable::PrintHelp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 168 · prototype

```
void llvm::opt::OptTable::PrintHelp(raw_ostream & OS,const char * Name,const char * Title,const char * VersionInfo,unsigned FlagsToInclude,unsigned FlagsToExclude) const
```

Комментарий исходника

```
\brief Render the help text for an option table.

\param OS - The stream to write the help text to.
\param Name - The name to use in the usage line.
\param Title - The title to use in the usage line.
\param FlagsToInclude - If non-zero, only include options with any
of these flags set.
\param FlagsToExclude - Exclude options with any of these flags set.
```

<a id="sym-1932145"></a>

## llvm::opt::OptTable::PrintHelp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/OptTable.h, строка 172 · prototype

```
void llvm::opt::OptTable::PrintHelp(raw_ostream & OS,const char * Name,const char * Title,const char * VersionInfo="",bool ShowHidden=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932146"></a>

## llvm::opt::Option::Option

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 72 · prototype

```
llvm::opt::Option::Option(const OptTable::Info * Info,const OptTable * Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932147"></a>

## llvm::opt::Option::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 74 · function

```
bool llvm::opt::Option::isValid() const
```

Результат определяет оператор != для левого операнда Info и правого операнда nullptr.

AST · строки 74–76

```
75 Возвращает Info != nullptr
```

<a id="sym-1932148"></a>

## llvm::opt::Option::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 78 · function

```
unsigned llvm::opt::Option::getID() const
```

AST · строки 78–81

```
79 Вызывает assert(Info && "Must have a valid info!")
80 Возвращает Info->ID
```

<a id="sym-1932149"></a>

## llvm::opt::Option::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 83 · function

```
OptionClass llvm::opt::Option::getKind() const
```

AST · строки 83–86

```
84 Вызывает assert(Info && "Must have a valid info!")
85 Возвращает OptionClass(Info->Kind)
```

<a id="sym-1932150"></a>

## llvm::opt::Option::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 89 · function

```
StringRef llvm::opt::Option::getName() const
```

AST · строки 89–92

```
90 Вызывает assert(Info && "Must have a valid info!")
91 Возвращает Info->Name
```

<a id="sym-1932151"></a>

## llvm::opt::Option::getGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 94 · function

```
const Option llvm::opt::Option::getGroup() const
```

AST · строки 94–98

```
95 Вызывает assert(Info && "Must have a valid info!")
96 Вызывает assert(Owner && "Must have a valid owner!")
97 Возвращает Owner->getOption(Info->GroupID)
```

<a id="sym-1932152"></a>

## llvm::opt::Option::getAlias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 100 · function

```
const Option llvm::opt::Option::getAlias() const
```

AST · строки 100–104

```
101 Вызывает assert(Info && "Must have a valid info!")
102 Вызывает assert(Owner && "Must have a valid owner!")
103 Возвращает Owner->getOption(Info->AliasID)
```

<a id="sym-1932153"></a>

## llvm::opt::Option::getAliasArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 108 · function

```
const char * llvm::opt::Option::getAliasArgs() const
```

AST · строки 108–114

```
109 Вызывает assert(Info && "Must have a valid info!")
110 Вызывает assert((!Info->AliasArgs || Info->AliasArgs[0] != 0) && "AliasArgs should be either 0 or non-empty.")
113 Возвращает Info->AliasArgs
```

<a id="sym-1932154"></a>

## llvm::opt::Option::getPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 117 · function

```
StringRef llvm::opt::Option::getPrefix() const
```

AST · строки 117–120

```
118 Объявляет — const char *Prefix = *Info->Prefixes;
119 Возвращает Prefix ? Prefix : StringRef()
```

<a id="sym-1932155"></a>

## llvm::opt::Option::getPrefixedName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 123 · function

```
std::string llvm::opt::Option::getPrefixedName() const
```

AST · строки 123–127

```
124 Объявляет — std::string Ret = getPrefix();
125 Обновляет Ret операцией += с getName()
126 Возвращает Ret
```

<a id="sym-1932156"></a>

## llvm::opt::Option::getNumArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 129 · function

```
unsigned llvm::opt::Option::getNumArgs() const
```

AST · строки 129–129

```
129 Возвращает Info->Param
```

<a id="sym-1932157"></a>

## llvm::opt::Option::hasNoOptAsInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 131 · function

```
bool llvm::opt::Option::hasNoOptAsInput() const
```

AST · строки 131–131

```
131 Возвращает Info->Flags & RenderAsInput
```

<a id="sym-1932158"></a>

## llvm::opt::Option::getRenderStyle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 133 · function

```
RenderStyleKind llvm::opt::Option::getRenderStyle() const
```

AST · строки 133–156

```
134 Если (Info->Flags & RenderJoined)
135   Возвращает RenderJoinedStyle
136 Если (Info->Flags & RenderSeparate)
137   Возвращает RenderSeparateStyle
138 Выбор ветви — switch (getKind())
139   Ветка GroupClass
140   Ветка InputClass
141   Ветка UnknownClass
142     Возвращает RenderValuesStyle
143   Ветка JoinedClass
144   Ветка JoinedAndSeparateClass
145     Возвращает RenderJoinedStyle
146   Ветка CommaJoinedClass
147     Возвращает RenderCommaJoinedStyle
148   Ветка FlagClass
149   Ветка SeparateClass
150   Ветка MultiArgClass
151   Ветка JoinedOrSeparateClass
152   Ветка RemainingArgsClass
153     Возвращает RenderSeparateStyle
155 Вызывает llvm_unreachable("Unexpected kind!")
```

<a id="sym-1932159"></a>

## llvm::opt::Option::hasFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 159 · function

```
bool llvm::opt::Option::hasFlag(unsigned Val) const
```

AST · строки 159–161

```
160 Возвращает Info->Flags & Val
```

<a id="sym-1932160"></a>

## llvm::opt::Option::getUnaliasedOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 165 · function

```
const Option llvm::opt::Option::getUnaliasedOption() const
```

AST · строки 165–169

```
166 Объявляет — const Option Alias = getAlias();
167 Если (Alias.isValid())
167   Возвращает Alias.getUnaliasedOption()
168 Возвращает *this
```

<a id="sym-1932161"></a>

## llvm::opt::Option::getRenderName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 173 · function

```
StringRef llvm::opt::Option::getRenderName() const
```

AST · строки 173–175

```
174 Возвращает getUnaliasedOption().getName()
```

<a id="sym-1932162"></a>

## llvm::opt::Option::matches

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 183 · prototype

```
bool llvm::opt::Option::matches(OptSpecifier ID) const
```

Комментарий исходника

```
matches - Predicate for whether this option is part of the
given option (which may be a group).

Note that matches against options which are an alias should never be
done -- aliases do not participate in matching and so such a query will
always be false.
```

<a id="sym-1932163"></a>

## llvm::opt::Option::accept

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 196 · prototype

```
Arg * llvm::opt::Option::accept(const ArgList & Args,unsigned & Index,unsigned ArgSize) const
```

Комментарий исходника

```
accept - Potentially accept the current argument, returning a
new Arg instance, or 0 if the option does not accept this
argument (or the argument is missing values).

If the option accepts the current argument, accept() sets
Index to the position where argument parsing should resume
(even if the argument is missing values).

\param ArgSize The number of bytes taken up by the matched Option prefix
and name. This is used to determine where joined values
start.
```

<a id="sym-1932164"></a>

## llvm::opt::Option::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Option/Option.h, строка 198 · prototype

```
void llvm::opt::Option::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932165"></a>

## llvm::PassOptionsCompare::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 97 · function

```
bool llvm::PassOptionsCompare::operator ()(const PassOption & a,const PassOption & b)
```

Результат определяет оператор < для левого операнда a.first и правого операнда b.first.

AST · строки 97–99

```
98 Возвращает a.first < b.first
```

<a id="sym-1932166"></a>

## llvm::GetPassOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 101 · prototype

```
bool llvm::GetPassOption(PassOptions & O,llvm::StringRef name,llvm::StringRef * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932167"></a>

## llvm::GetPassOptionBool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 102 · prototype

```
bool llvm::GetPassOptionBool(PassOptions & O,llvm::StringRef name,bool * pValue,bool defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932168"></a>

## llvm::GetPassOptionUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 103 · prototype

```
bool llvm::GetPassOptionUnsigned(PassOptions & O,llvm::StringRef name,unsigned * pValue,unsigned defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932169"></a>

## llvm::GetPassOptionInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 104 · prototype

```
bool llvm::GetPassOptionInt(PassOptions & O,llvm::StringRef name,int * pValue,int defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932170"></a>

## llvm::GetPassOptionUInt32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 105 · prototype

```
bool llvm::GetPassOptionUInt32(PassOptions & O,llvm::StringRef name,uint32_t * pValue,uint32_t defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932171"></a>

## llvm::GetPassOptionUInt64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 106 · prototype

```
bool llvm::GetPassOptionUInt64(PassOptions & O,llvm::StringRef name,uint64_t * pValue,uint64_t defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932172"></a>

## llvm::GetPassOptionFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 107 · prototype

```
bool llvm::GetPassOptionFloat(PassOptions & O,llvm::StringRef name,float * pValue,float defaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932173"></a>

## llvm::Pass::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 119 · prototype

```
void llvm::Pass::operator =(const Pass &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932174"></a>

## llvm::Pass::Pass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 120 · prototype

```
llvm::Pass::Pass(const Pass &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932175"></a>

## llvm::Pass::Pass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 125 · function

```
llvm::Pass::Pass(PassKind K,char & pid)
```

AST · строки 125–126

```
126 Инициализирует — : Resolver(nullptr), PassID(&pid), Kind(K), OSOverride(nullptr)
126 Пустое тело функции.
```

<a id="sym-1932176"></a>

## llvm::Pass::~Pass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 127 · prototype

```
llvm::Pass::~Pass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932177"></a>

## llvm::Pass::setOSOverride

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 129 · function

```
void llvm::Pass::setOSOverride(raw_ostream * OS)
```

Выполняет присваивание OSOverride из OS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в OSOverride значение OS
```

<a id="sym-1932178"></a>

## llvm::Pass::applyOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 130 · function

```
void llvm::Pass::applyOptions(PassOptions O)
```

AST · строки 130–130

```
130 Завершает вызов без значения
```

<a id="sym-1932179"></a>

## llvm::Pass::dumpConfig

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 131 · prototype

```
void llvm::Pass::dumpConfig(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932180"></a>

## llvm::Pass::getPassKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 133 · function

```
PassKind llvm::Pass::getPassKind() const
```

AST · строки 133–133

```
133 Возвращает Kind
```

<a id="sym-1932181"></a>

## llvm::Pass::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 139 · prototype

```
StringRef llvm::Pass::getPassName() const
```

Комментарий исходника

```
getPassName - Return a nice clean name for a pass.  This usually
implemented in terms of the name that is registered by one of the
Registration templates, but can be overloaded directly.
```

<a id="sym-1932182"></a>

## llvm::Pass::getPassArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 140 · prototype

```
const char * llvm::Pass::getPassArgument() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932183"></a>

## llvm::Pass::getPassID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 143 · function

```
AnalysisID llvm::Pass::getPassID() const
```

AST · строки 143–145

```
144 Возвращает PassID
```

<a id="sym-1932184"></a>

## llvm::Pass::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 150 · function

```
bool llvm::Pass::doInitialization(Module &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-1932185"></a>

## llvm::Pass::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 155 · function

```
bool llvm::Pass::doFinalization(Module &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-1932186"></a>

## llvm::Pass::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 164 · prototype

```
void llvm::Pass::print(raw_ostream & O,const Module * M) const
```

Комментарий исходника

```
print - Print out the internal state of the pass.  This is called by
Analyze to print out the contents of an analysis.  Otherwise it is not
necessary to implement this method.  Beware that the module pointer MAY be
null.  This automatically forwards to a virtual function that does not
provide the Module* in case the analysis doesn't need it it can just be
ignored.
```

<a id="sym-1932187"></a>

## llvm::Pass::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 165 · prototype

```
void llvm::Pass::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932188"></a>

## llvm::Pass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 169 · prototype

```
Pass * llvm::Pass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932189"></a>

## llvm::Pass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 174 · function

```
void llvm::Pass::assignPassManager(PMStack &,PassManagerType)
```

AST · строки 174–175

```
175 Пустое тело функции.
```

<a id="sym-1932190"></a>

## llvm::Pass::preparePassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 177 · prototype

```
void llvm::Pass::preparePassManager(PMStack &)
```

Комментарий исходника

```
Check if available pass managers are suitable for this pass or not.
```

<a id="sym-1932191"></a>

## llvm::Pass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 180 · prototype

```
PassManagerType llvm::Pass::getPotentialPassManagerType() const
```

Комментарий исходника

```
Return what kind of Pass Manager can manage this pass.
```

<a id="sym-1932192"></a>

## llvm::Pass::setResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 183 · prototype

```
void llvm::Pass::setResolver(AnalysisResolver * AR)
```

Комментарий исходника

```
Access AnalysisResolver
```

<a id="sym-1932193"></a>

## llvm::Pass::getResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 184 · function

```
AnalysisResolver * llvm::Pass::getResolver() const
```

AST · строки 184–184

```
184 Возвращает Resolver
```

<a id="sym-1932194"></a>

## llvm::Pass::getAnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 191 · prototype

```
void llvm::Pass::getAnalysisUsage(AnalysisUsage &) const
```

Комментарий исходника

```
getAnalysisUsage - This function should be overriden by passes that need
analysis information to do their job.  If a pass specifies that it uses a
particular analysis result to this function, it can then use the
getAnalysis<AnalysisType>() function, below.
```

<a id="sym-1932195"></a>

## llvm::Pass::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 204 · prototype

```
void llvm::Pass::releaseMemory()
```

Комментарий исходника

```
releaseMemory() - This member can be implemented by a pass if it wants to
be able to release its memory when it is no longer needed.  The default
behavior of passes is to hold onto memory for the entire duration of their
lifetime (which is the entire compile time).  For pipelined passes, this
is not a big deal because that memory gets recycled every time the pass is
invoked on another program unit.  For IP passes, it is more important to
free memory when it is unused.

Optionally implement this function to release pass memory when it is no
longer used.
```

<a id="sym-1932196"></a>

## llvm::Pass::getAdjustedAnalysisPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 210 · prototype

```
void * llvm::Pass::getAdjustedAnalysisPointer(AnalysisID ID)
```

Комментарий исходника

```
getAdjustedAnalysisPointer - This method is used when a pass implements
an analysis interface through multiple inheritance.  If needed, it should
override this to adjust the this pointer as needed for the specified pass
info.
```

<a id="sym-1932197"></a>

## llvm::Pass::getAsImmutablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 211 · prototype

```
ImmutablePass * llvm::Pass::getAsImmutablePass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932198"></a>

## llvm::Pass::getAsPMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 212 · prototype

```
PMDataManager * llvm::Pass::getAsPMDataManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932199"></a>

## llvm::Pass::verifyAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 216 · prototype

```
void llvm::Pass::verifyAnalysis() const
```

Комментарий исходника

```
verifyAnalysis() - This member can be implemented by a analysis pass to
check state of analysis information.
```

<a id="sym-1932200"></a>

## llvm::Pass::dumpPassStructure

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 219 · prototype

```
void llvm::Pass::dumpPassStructure(unsigned Offset=0)
```

Комментарий исходника

```
dumpPassStructure - Implement the -debug-passes=PassStructure option
```

<a id="sym-1932201"></a>

## llvm::Pass::lookupPassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 223 · prototype

```
const PassInfo * llvm::Pass::lookupPassInfo(const void * TI)
```

Комментарий исходника

```
lookupPassInfo - Return the pass info object for the specified pass class,
or null if it is not known.
```

<a id="sym-1932202"></a>

## llvm::Pass::lookupPassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 227 · prototype

```
const PassInfo * llvm::Pass::lookupPassInfo(StringRef Arg)
```

Комментарий исходника

```
lookupPassInfo - Return the pass info object for the pass with the given
argument string, or null if it is not known.
```

<a id="sym-1932203"></a>

## llvm::Pass::createPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 231 · prototype

```
Pass * llvm::Pass::createPass(AnalysisID ID)
```

Комментарий исходника

```
createPass - Create a object for the specified pass class,
or null if it is not known.
```

<a id="sym-1932204"></a>

## llvm::Pass::getAnalysisIfAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 242 · prototype

```
AnalysisType * llvm::Pass::getAnalysisIfAvailable() const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932257)

Комментарий исходника

```
getAnalysisIfAvailable<AnalysisType>() - Subclasses use this function to
get analysis information that might be around, for example to update it.
This is different than getAnalysis in that it can fail (if the analysis
results haven't been computed), so should only be used if you can handle
the case when the analysis is not available.  This method is often used by
transformation APIs to update analysis results for a pass automatically as
the transform is performed.
```

<a id="sym-1932205"></a>

## llvm::Pass::mustPreserveAnalysisID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 250 · prototype

```
bool llvm::Pass::mustPreserveAnalysisID(char & AID) const
```

Комментарий исходника

```
mustPreserveAnalysisID - This method serves the same function as
getAnalysisIfAvailable, but works if you just have an AnalysisID.  This
obviously cannot give you a properly typed instance of the class if you
don't have the class name available (use getAnalysisIfAvailable if you
do), but it can tell you if you need to preserve the pass at least.
```

<a id="sym-1932206"></a>

## llvm::Pass::getAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 257 · prototype

```
AnalysisType & llvm::Pass::getAnalysis() const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932258)

Комментарий исходника

```
getAnalysis<AnalysisType>() - This function is used by subclasses to get
to the analysis information that they claim to use by overriding the
getAnalysisUsage function.
```

<a id="sym-1932207"></a>

## llvm::Pass::getAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 260 · prototype

```
AnalysisType & llvm::Pass::getAnalysis(Function & F)
```

[Разбор связанной реализации](symbols-1933.md#sym-1932260)

<a id="sym-1932208"></a>

## llvm::Pass::getAnalysisID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 263 · prototype

```
AnalysisType & llvm::Pass::getAnalysisID(AnalysisID PI) const
```

[Разбор связанной реализации](symbols-1933.md#sym-1932259)

<a id="sym-1932209"></a>

## llvm::Pass::getAnalysisID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 266 · prototype

```
AnalysisType & llvm::Pass::getAnalysisID(AnalysisID PI,Function & F)
```

[Разбор связанной реализации](symbols-1933.md#sym-1932261)

<a id="sym-1932210"></a>

## llvm::ModulePass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 278 · prototype

```
Pass * llvm::ModulePass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
createPrinterPass - Get a module printer pass.
```

<a id="sym-1932211"></a>

## llvm::ModulePass::runOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 283 · prototype

```
bool llvm::ModulePass::runOnModule(Module & M)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932212"></a>

## llvm::ModulePass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 285 · prototype

```
void llvm::ModulePass::assignPassManager(PMStack & PMS,PassManagerType T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932213"></a>

## llvm::ModulePass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 288 · prototype

```
PassManagerType llvm::ModulePass::getPotentialPassManagerType() const
```

Комментарий исходника

```
Return what kind of Pass Manager can manage this pass.
```

<a id="sym-1932214"></a>

## llvm::ModulePass::ModulePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 290 · function

```
llvm::ModulePass::ModulePass(char & pid)
```

AST · строки 290–290

```
290 Инициализирует — : Pass(PT_Module, pid)
290 Пустое тело функции.
```

<a id="sym-1932215"></a>

## llvm::ImmutablePass::initializePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 309 · prototype

```
void llvm::ImmutablePass::initializePass()
```

Комментарий исходника

```
initializePass - This method may be overriden by immutable passes to allow
them to perform various initialization actions they require.  This is
primarily because an ImmutablePass can "require" another ImmutablePass,
and if it does, the overloaded version of initializePass may get access to
these passes with getAnalysis<>.
```

<a id="sym-1932216"></a>

## llvm::ImmutablePass::getAsImmutablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 311 · function

```
ImmutablePass * llvm::ImmutablePass::getAsImmutablePass()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 311–311

```
311 Возвращает this
```

<a id="sym-1932217"></a>

## llvm::ImmutablePass::runOnModule

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 315 · function

```
bool llvm::ImmutablePass::runOnModule(Module &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–315

```
315 Возвращает false
```

<a id="sym-1932218"></a>

## llvm::ImmutablePass::ImmutablePass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 317 · function

```
llvm::ImmutablePass::ImmutablePass(char & pid)
```

AST · строки 317–318

```
318 Инициализирует — : ModulePass(pid)
318 Пустое тело функции.
```

<a id="sym-1932219"></a>

## llvm::FunctionPass::FunctionPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 335 · function

```
llvm::FunctionPass::FunctionPass(char & pid)
```

AST · строки 335–335

```
335 Инициализирует — : Pass(PT_Function, pid)
335 Пустое тело функции.
```

<a id="sym-1932220"></a>

## llvm::FunctionPass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 338 · prototype

```
Pass * llvm::FunctionPass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
createPrinterPass - Get a function printer pass.
```

<a id="sym-1932221"></a>

## llvm::FunctionPass::runOnFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 344 · prototype

```
bool llvm::FunctionPass::runOnFunction(Function & F)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932222"></a>

## llvm::FunctionPass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 346 · prototype

```
void llvm::FunctionPass::assignPassManager(PMStack & PMS,PassManagerType T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932223"></a>

## llvm::FunctionPass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 349 · prototype

```
PassManagerType llvm::FunctionPass::getPotentialPassManagerType() const
```

Комментарий исходника

```
Return what kind of Pass Manager can manage this pass.
```

<a id="sym-1932224"></a>

## llvm::FunctionPass::skipOptnoneFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 354 · prototype

```
bool llvm::FunctionPass::skipOptnoneFunction(const Function & F) const
```

Комментарий исходника

```
skipOptnoneFunction - This function has Attribute::OptimizeNone
and most transformation passes should skip it.
```

<a id="sym-1932225"></a>

## llvm::BasicBlockPass::BasicBlockPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 369 · function

```
llvm::BasicBlockPass::BasicBlockPass(char & pid)
```

AST · строки 369–369

```
369 Инициализирует — : Pass(PT_BasicBlock, pid)
369 Пустое тело функции.
```

<a id="sym-1932226"></a>

## llvm::BasicBlockPass::createPrinterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 372 · prototype

```
Pass * llvm::BasicBlockPass::createPrinterPass(raw_ostream & O,const std::string & Banner) const
```

Комментарий исходника

```
createPrinterPass - Get a basic block printer pass.
```

<a id="sym-1932227"></a>

## llvm::BasicBlockPass::doInitialization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 381 · prototype

```
bool llvm::BasicBlockPass::doInitialization(Function &)
```

Комментарий исходника

```
doInitialization - Virtual method overridden by BasicBlockPass subclasses
to do any necessary per-function initialization.
```

<a id="sym-1932228"></a>

## llvm::BasicBlockPass::runOnBasicBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 386 · prototype

```
bool llvm::BasicBlockPass::runOnBasicBlock(BasicBlock & BB)
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932229"></a>

## llvm::BasicBlockPass::doFinalization

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 391 · prototype

```
bool llvm::BasicBlockPass::doFinalization(Function &)
```

Комментарий исходника

```
doFinalization - Virtual method overriden by BasicBlockPass subclasses to
do any post processing needed after all passes have run.
```

<a id="sym-1932230"></a>

## llvm::BasicBlockPass::assignPassManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 393 · prototype

```
void llvm::BasicBlockPass::assignPassManager(PMStack & PMS,PassManagerType T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932231"></a>

## llvm::BasicBlockPass::getPotentialPassManagerType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 396 · prototype

```
PassManagerType llvm::BasicBlockPass::getPotentialPassManagerType() const
```

Комментарий исходника

```
Return what kind of Pass Manager can manage this pass.
```

<a id="sym-1932232"></a>

## llvm::BasicBlockPass::skipOptnoneFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Pass.h, строка 401 · prototype

```
bool llvm::BasicBlockPass::skipOptnoneFunction(const BasicBlock & BB) const
```

Комментарий исходника

```
skipOptnoneFunction - Containing function has Attribute::OptimizeNone
and most transformation passes should skip it.
```

<a id="sym-1932233"></a>

## llvm::AnalysisUsage::AnalysisUsage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 47 · function

```
llvm::AnalysisUsage::AnalysisUsage()
```

AST · строки 47–47

```
47 Инициализирует — : PreservesAll(false)
47 Пустое тело функции.
```

<a id="sym-1932234"></a>

## llvm::AnalysisUsage::addRequiredID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 51 · prototype

```
AnalysisUsage & llvm::AnalysisUsage::addRequiredID(const void * ID)
```

Употребления имени в той же области · [строка 55](symbols-1933.md#sym-1932236)

Комментарий исходника

```
@{
Add the specified ID to the required set of the usage info for a pass.
```

<a id="sym-1932235"></a>

## llvm::AnalysisUsage::addRequiredID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 52 · prototype

```
AnalysisUsage & llvm::AnalysisUsage::addRequiredID(char & ID)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1933.md#sym-1932236)

<a id="sym-1932236"></a>

## llvm::AnalysisUsage::addRequired

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 54 · function

```
AnalysisUsage & llvm::AnalysisUsage::addRequired()
```

Возвращает результат addRequiredID с аргументами PassClass::ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–56

```
55 Возвращает addRequiredID(PassClass::ID)
```

<a id="sym-1932237"></a>

## llvm::AnalysisUsage::addRequiredTransitiveID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 58 · prototype

```
AnalysisUsage & llvm::AnalysisUsage::addRequiredTransitiveID(char & ID)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-1933.md#sym-1932238)

<a id="sym-1932238"></a>

## llvm::AnalysisUsage::addRequiredTransitive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 60 · function

```
AnalysisUsage & llvm::AnalysisUsage::addRequiredTransitive()
```

Возвращает результат addRequiredTransitiveID с аргументами PassClass::ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–62

```
61 Возвращает addRequiredTransitiveID(PassClass::ID)
```

<a id="sym-1932239"></a>

## llvm::AnalysisUsage::addPreservedID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 67 · function

```
AnalysisUsage & llvm::AnalysisUsage::addPreservedID(const void * ID)
```

Границы Ctags · строки 67–70

```
68 Вызывает Preserved.push_back(ID)
69 Возвращает *this
```

<a id="sym-1932240"></a>

## llvm::AnalysisUsage::addPreservedID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 71 · function

```
AnalysisUsage & llvm::AnalysisUsage::addPreservedID(char & ID)
```

Границы Ctags · строки 71–74

```
72 Вызывает Preserved.push_back(&ID)
73 Возвращает *this
```

<a id="sym-1932241"></a>

## llvm::AnalysisUsage::addPreserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 79 · function

```
AnalysisUsage & llvm::AnalysisUsage::addPreserved()
```

Границы Ctags · строки 79–82

```
80 Вызывает Preserved.push_back(&PassClass::ID)
81 Возвращает *this
```

<a id="sym-1932242"></a>

## llvm::AnalysisUsage::addPreserved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 88 · prototype

```
AnalysisUsage & llvm::AnalysisUsage::addPreserved(StringRef Arg)
```

Комментарий исходника

```
Add the Pass with the specified argument string to the set of analyses
preserved by this pass. If no such Pass exists, do nothing. This can be
useful when a pass is trivially preserved, but may not be linked in. Be
careful about spelling!
```

<a id="sym-1932243"></a>

## llvm::AnalysisUsage::setPreservesAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 91 · function

```
void llvm::AnalysisUsage::setPreservesAll()
```

Выполняет присваивание PreservesAll из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в PreservesAll значение true
```

<a id="sym-1932244"></a>

## llvm::AnalysisUsage::getPreservesAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 94 · function

```
bool llvm::AnalysisUsage::getPreservesAll() const
```

AST · строки 94–94

```
94 Возвращает PreservesAll
```

<a id="sym-1932245"></a>

## llvm::AnalysisUsage::setPreservesCFG

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 104 · prototype

```
void llvm::AnalysisUsage::setPreservesCFG()
```

Комментарий исходника

```
This function should be called by the pass, iff they do not:

1. Add or remove basic blocks from the function
2. Modify terminator instructions in any way.

This function annotates the AnalysisUsage info object to say that analyses
that only depend on the CFG are preserved by this pass.
```

<a id="sym-1932246"></a>

## llvm::AnalysisUsage::getRequiredSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 106 · function

```
const VectorType & llvm::AnalysisUsage::getRequiredSet() const
```

Границы Ctags · строки 106–106

```
106 Возвращает Required
```

<a id="sym-1932247"></a>

## llvm::AnalysisUsage::getRequiredTransitiveSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 107 · function

```
const VectorType & llvm::AnalysisUsage::getRequiredTransitiveSet() const
```

Границы Ctags · строки 107–109

```
108 Возвращает RequiredTransitive
```

<a id="sym-1932248"></a>

## llvm::AnalysisUsage::getPreservedSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 110 · function

```
const VectorType & llvm::AnalysisUsage::getPreservedSet() const
```

Границы Ctags · строки 110–110

```
110 Возвращает Preserved
```

<a id="sym-1932249"></a>

## llvm::AnalysisResolver::AnalysisResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 121 · prototype

```
llvm::AnalysisResolver::AnalysisResolver()
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932250"></a>

## llvm::AnalysisResolver::AnalysisResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 124 · function

```
llvm::AnalysisResolver::AnalysisResolver(PMDataManager & P)
```

AST · строки 124–124

```
124 Инициализирует — : PM(P)
124 Пустое тело функции.
```

<a id="sym-1932251"></a>

## llvm::AnalysisResolver::getPMDataManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 126 · function

```
PMDataManager & llvm::AnalysisResolver::getPMDataManager()
```

Границы Ctags · строки 126–126

```
126 Возвращает PM
```

<a id="sym-1932252"></a>

## llvm::AnalysisResolver::findImplPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 129 · function

```
Pass * llvm::AnalysisResolver::findImplPass(AnalysisID PI)
```

AST · строки 129–138

```
130 Объявляет — Pass *ResultPass = nullptr;
131 Цикл — for (unsigned i = 0; i < AnalysisImpls.size() ; ++i)
132   Если (AnalysisImpls[i].first == PI)
133     Записывает в ResultPass значение AnalysisImpls[i].second
134     Выходит из ближайшего цикла или switch — break;
137 Возвращает ResultPass
```

<a id="sym-1932253"></a>

## llvm::AnalysisResolver::findImplPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 141 · prototype

```
Pass * llvm::AnalysisResolver::findImplPass(Pass * P,AnalysisID PI,Function & F)
```

Комментарий исходника

```
Find pass that is implementing PI. Initialize pass for Function F.
```

<a id="sym-1932254"></a>

## llvm::AnalysisResolver::addAnalysisImplsPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 143 · function

```
void llvm::AnalysisResolver::addAnalysisImplsPair(AnalysisID PI,Pass * P)
```

AST · строки 143–148

```
144 Если (findImplPass(PI) == P)
145   Завершает вызов без значения
146 Объявляет — std::pair<AnalysisID, Pass*> pir = std::make_pair(PI,P);
147 Вызывает AnalysisImpls.push_back(pir)
```

<a id="sym-1932255"></a>

## llvm::AnalysisResolver::clearAnalysisImpls

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 151 · function

```
void llvm::AnalysisResolver::clearAnalysisImpls()
```

Передаёт управление AnalysisImpls.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–153

```
152 Вызывает AnalysisImpls.clear()
```

<a id="sym-1932256"></a>

## llvm::AnalysisResolver::getAnalysisIfAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 156 · prototype

```
Pass * llvm::AnalysisResolver::getAnalysisIfAvailable(AnalysisID ID,bool Direction) const
```

Комментарий исходника

```
Return analysis result or null if it doesn't exist.
```

<a id="sym-1932257"></a>

## llvm::Pass::getAnalysisIfAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 176 · function

```
AnalysisType * llvm::Pass::getAnalysisIfAvailable() const
```

AST · строки 176–189

```
177 Вызывает assert(Resolver && "Pass not resident in a PassManager object!")
179 Объявляет — const void *PI = &AnalysisType::ID;
181 Объявляет — Pass *ResultPass = Resolver->getAnalysisIfAvailable(PI, true);
182 Если (!ResultPass)
182   Возвращает nullptr
188 Возвращает (AnalysisType*)ResultPass->getAdjustedAnalysisPointer(PI)
```

<a id="sym-1932258"></a>

## llvm::Pass::getAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 196 · function

```
AnalysisType & llvm::Pass::getAnalysis() const
```

Границы Ctags · строки 196–199

```
197 Вызывает assert(Resolver && "Pass has not been inserted into a PassManager object!")
198 Возвращает getAnalysisID<AnalysisType>(&AnalysisType::ID)
```

<a id="sym-1932259"></a>

## llvm::Pass::getAnalysisID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 202 · function

```
AnalysisType & llvm::Pass::getAnalysisID(AnalysisID PI) const
```

Границы Ctags · строки 202–218

```
203 Вызывает assert(PI && "getAnalysis for unregistered pass!")
204 Вызывает assert(Resolver&&"Pass has not been inserted into a PassManager object!")
208 Объявляет — Pass *ResultPass = Resolver->findImplPass(PI);
209 Вызывает assert (ResultPass && "getAnalysis*() called on an analysis that was not " "'required' by pass!")
217 Возвращает *(AnalysisType*)ResultPass->getAdjustedAnalysisPointer(PI)
```

<a id="sym-1932260"></a>

## llvm::Pass::getAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 225 · function

```
AnalysisType & llvm::Pass::getAnalysis(Function & F)
```

Границы Ctags · строки 225–229

```
226 Вызывает assert(Resolver &&"Pass has not been inserted into a PassManager object!")
228 Возвращает getAnalysisID<AnalysisType>(&AnalysisType::ID, F)
```

<a id="sym-1932261"></a>

## llvm::Pass::getAnalysisID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassAnalysisSupport.h, строка 232 · function

```
AnalysisType & llvm::Pass::getAnalysisID(AnalysisID PI,Function & F)
```

Границы Ctags · строки 232–246

```
233 Вызывает assert(PI && "getAnalysis for unregistered pass!")
234 Вызывает assert(Resolver && "Pass has not been inserted into a PassManager object!")
238 Объявляет — Pass *ResultPass = Resolver->findImplPass(this, PI, F);
239 Вызывает assert(ResultPass && "Unable to find requested analysis info")
245 Возвращает *(AnalysisType*)ResultPass->getAdjustedAnalysisPointer(PI)
```

<a id="sym-1932262"></a>

## llvm::PassInfo::PassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 50 · function

```
llvm::PassInfo::PassInfo(const char * name,const char * arg,const void * pi,NormalCtor_t normal,bool isCFGOnly,bool is_analysis,TargetMachineCtor_t machine=nullptr)
```

AST · строки 50–56

```
53 Инициализирует — : PassName(name), PassArgument(arg), PassID(pi), IsCFGOnlyPass(isCFGOnly), IsAnalysis(is_analysis), IsAnalysisGroup(false), NormalCtor(normal), TargetMachineCtor(machine)
56 Пустое тело функции.
```

<a id="sym-1932263"></a>

## llvm::PassInfo::PassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 60 · function

```
llvm::PassInfo::PassInfo(const char * name,const void * pi)
```

AST · строки 60–64

```
61 Инициализирует — : PassName(name), PassArgument(""), PassID(pi), IsCFGOnlyPass(false), IsAnalysis(false), IsAnalysisGroup(true), NormalCtor(nullptr), TargetMachineCtor(nullptr)
64 Пустое тело функции.
```

<a id="sym-1932264"></a>

## llvm::PassInfo::getPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 68 · function

```
StringRef llvm::PassInfo::getPassName() const
```

AST · строки 68–68

```
68 Возвращает PassName
```

<a id="sym-1932265"></a>

## llvm::PassInfo::getPassArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 74 · function

```
const char * llvm::PassInfo::getPassArgument() const
```

AST · строки 74–74

```
74 Возвращает PassArgument
```

<a id="sym-1932266"></a>

## llvm::PassInfo::getTypeInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 78 · function

```
const void * llvm::PassInfo::getTypeInfo() const
```

AST · строки 78–78

```
78 Возвращает PassID
```

<a id="sym-1932267"></a>

## llvm::PassInfo::isPassID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 81 · function

```
bool llvm::PassInfo::isPassID(const void * IDPtr) const
```

Результат определяет оператор == для левого операнда PassID и правого операнда IDPtr.

AST · строки 81–83

```
82 Возвращает PassID == IDPtr
```

<a id="sym-1932268"></a>

## llvm::PassInfo::isAnalysisGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 88 · function

```
bool llvm::PassInfo::isAnalysisGroup() const
```

AST · строки 88–88

```
88 Возвращает IsAnalysisGroup
```

<a id="sym-1932269"></a>

## llvm::PassInfo::isAnalysis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 89 · function

```
bool llvm::PassInfo::isAnalysis() const
```

AST · строки 89–89

```
89 Возвращает IsAnalysis
```

<a id="sym-1932270"></a>

## llvm::PassInfo::isCFGOnlyPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 93 · function

```
bool llvm::PassInfo::isCFGOnlyPass() const
```

AST · строки 93–93

```
93 Возвращает IsCFGOnlyPass
```

<a id="sym-1932271"></a>

## llvm::PassInfo::getNormalCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 99 · function

```
NormalCtor_t llvm::PassInfo::getNormalCtor() const
```

AST · строки 99–101

```
100 Возвращает NormalCtor
```

<a id="sym-1932272"></a>

## llvm::PassInfo::setNormalCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 102 · function

```
void llvm::PassInfo::setNormalCtor(NormalCtor_t Ctor)
```

Выполняет присваивание NormalCtor из Ctor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–104

```
103 Записывает в NormalCtor значение Ctor
```

<a id="sym-1932273"></a>

## llvm::PassInfo::getTargetMachineCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 111 · function

```
TargetMachineCtor_t llvm::PassInfo::getTargetMachineCtor() const
```

AST · строки 111–111

```
111 Возвращает TargetMachineCtor
```

<a id="sym-1932274"></a>

## llvm::PassInfo::setTargetMachineCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 112 · function

```
void llvm::PassInfo::setTargetMachineCtor(TargetMachineCtor_t Ctor)
```

Выполняет присваивание TargetMachineCtor из Ctor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–114

```
113 Записывает в TargetMachineCtor значение Ctor
```

<a id="sym-1932275"></a>

## llvm::PassInfo::createPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 117 · function

```
Pass * llvm::PassInfo::createPass() const
```

AST · строки 117–123

```
118 Вызывает assert((!isAnalysisGroup() || NormalCtor) && "No default implementation found for analysis group!")
120 Вызывает assert(NormalCtor && "Cannot call createPass on PassInfo without default ctor!")
122 Возвращает NormalCtor()
```

<a id="sym-1932276"></a>

## llvm::PassInfo::addInterfaceImplemented

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 129 · function

```
void llvm::PassInfo::addInterfaceImplemented(const PassInfo * ItfPI)
```

Передаёт управление ItfImpl.push_back с аргументами ItfPI. Сам вызов записан как отдельная инструкция.

AST · строки 129–131

```
130 Вызывает ItfImpl.push_back(ItfPI)
```

<a id="sym-1932277"></a>

## llvm::PassInfo::getInterfacesImplemented

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 136 · function

```
const std::vector<const PassInfo * > & llvm::PassInfo::getInterfacesImplemented() const
```

Границы Ctags · строки 136–138

```
137 Возвращает ItfImpl
```

<a id="sym-1932278"></a>

## llvm::PassInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 141 · prototype

```
void llvm::PassInfo::operator =(const PassInfo &)
```

Явное объявление · строки 141–141

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932279"></a>

## llvm::PassInfo::PassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassInfo.h, строка 142 · prototype

```
llvm::PassInfo::PassInfo(const PassInfo &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932280"></a>

## llvm::createFunctionPassPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassPrinters/PassPrinters.h, строка 32 · prototype

```
FunctionPass * llvm::createFunctionPassPrinter(const PassInfo * PI,raw_ostream & out,bool Quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932281"></a>

## llvm::createCallGraphPassPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassPrinters/PassPrinters.h, строка 35 · prototype

```
CallGraphSCCPass * llvm::createCallGraphPassPrinter(const PassInfo * PI,raw_ostream & out,bool Quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932282"></a>

## llvm::createModulePassPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassPrinters/PassPrinters.h, строка 38 · prototype

```
ModulePass * llvm::createModulePassPrinter(const PassInfo * PI,raw_ostream & out,bool Quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932283"></a>

## llvm::createLoopPassPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassPrinters/PassPrinters.h, строка 41 · prototype

```
LoopPass * llvm::createLoopPassPrinter(const PassInfo * PI,raw_ostream & out,bool Quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932284"></a>

## llvm::createRegionPassPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassPrinters/PassPrinters.h, строка 44 · prototype

```
RegionPass * llvm::createRegionPassPrinter(const PassInfo * PI,raw_ostream & out,bool Quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932285"></a>

## llvm::createBasicBlockPassPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassPrinters/PassPrinters.h, строка 47 · prototype

```
BasicBlockPass * llvm::createBasicBlockPassPrinter(const PassInfo * PI,raw_ostream & out,bool Quiet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932286"></a>

## llvm::PassRegistry::PassRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 58 · function

```
llvm::PassRegistry::PassRegistry()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1932287"></a>

## llvm::PassRegistry::~PassRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 59 · prototype

```
llvm::PassRegistry::~PassRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932288"></a>

## llvm::PassRegistry::getPassRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 64 · prototype

```
PassRegistry * llvm::PassRegistry::getPassRegistry()
```

Комментарий исходника

```
getPassRegistry - Access the global registry object, which is
automatically initialized at application launch and destroyed by
llvm_shutdown.
```

<a id="sym-1932289"></a>

## llvm::PassRegistry::getPassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 68 · prototype

```
const PassInfo * llvm::PassRegistry::getPassInfo(const void * TI) const
```

Комментарий исходника

```
getPassInfo - Look up a pass' corresponding PassInfo, indexed by the pass'
type identifier (&MyPass::ID).
```

<a id="sym-1932290"></a>

## llvm::PassRegistry::getPassInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 72 · prototype

```
const PassInfo * llvm::PassRegistry::getPassInfo(StringRef Arg) const
```

Комментарий исходника

```
getPassInfo - Look up a pass' corresponding PassInfo, indexed by the pass'
argument string.
```

<a id="sym-1932291"></a>

## llvm::PassRegistry::registerPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 76 · prototype

```
void llvm::PassRegistry::registerPass(const PassInfo & PI,bool ShouldFree=false)
```

Комментарий исходника

```
registerPass - Register a pass (by means of its PassInfo) with the
registry.  Required in order to use the pass with a PassManager.
```

<a id="sym-1932292"></a>

## llvm::PassRegistry::registerAnalysisGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 81 · prototype

```
void llvm::PassRegistry::registerAnalysisGroup(const void * InterfaceID,const void * PassID,PassInfo & Registeree,bool isDefault,bool ShouldFree=false)
```

Комментарий исходника

```
registerAnalysisGroup - Register an analysis group (or a pass implementing
an analysis group) with the registry.  Like registerPass, this is required
in order for a PassManager to be able to use this group/pass.
```

<a id="sym-1932293"></a>

## llvm::PassRegistry::enumerateWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 87 · prototype

```
void llvm::PassRegistry::enumerateWith(PassRegistrationListener * L)
```

Комментарий исходника

```
enumerateWith - Enumerate the registered passes, calling the provided
PassRegistrationListener's passEnumerate() callback on each of them.
```

<a id="sym-1932294"></a>

## llvm::PassRegistry::addRegistrationListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 91 · prototype

```
void llvm::PassRegistry::addRegistrationListener(PassRegistrationListener * L)
```

Комментарий исходника

```
addRegistrationListener - Register the given PassRegistrationListener
to receive passRegistered() callbacks whenever a new pass is registered.
```

<a id="sym-1932295"></a>

## llvm::PassRegistry::removeRegistrationListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassRegistry.h, строка 95 · prototype

```
void llvm::PassRegistry::removeRegistrationListener(PassRegistrationListener * L)
```

Комментарий исходника

```
removeRegistrationListener - Unregister a PassRegistrationListener so that
it no longer receives passRegistered() callbacks.
```

<a id="sym-1932296"></a>

## llvm::callDefaultCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 95 · function

```
Pass * llvm::callDefaultCtor()
```

AST · строки 95–95

```
95 Возвращает new PassName()
```

<a id="sym-1932297"></a>

## llvm::callTargetMachineCtor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 97 · function

```
Pass * llvm::callTargetMachineCtor(TargetMachine * TM)
```

AST · строки 97–99

```
98 Возвращает new PassName(TM)
```

<a id="sym-1932298"></a>

## llvm::RegisterPass::RegisterPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 122 · function

```
llvm::RegisterPass::RegisterPass(const char * PassArg,const char * Name,bool CFGOnly=false,bool is_analysis=false)
```

AST · строки 122–128

```
124 Инициализирует — : PassInfo(Name, PassArg, &passName::ID, PassInfo::NormalCtor_t(callDefaultCtor<passName>), CFGOnly, is_analysis)
127 Вызывает PassRegistry::getPassRegistry()->registerPass(*this)
```

<a id="sym-1932299"></a>

## llvm::RegisterAGBase::RegisterAGBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 153 · prototype

```
llvm::RegisterAGBase::RegisterAGBase(const char * Name,const void * InterfaceID,const void * PassID=nullptr,bool isDefault=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932300"></a>

## llvm::RegisterAnalysisGroup::RegisterAnalysisGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 161 · function

```
llvm::RegisterAnalysisGroup::RegisterAnalysisGroup(PassInfo & RPB)
```

AST · строки 161–165

```
162 Инициализирует — : RegisterAGBase(RPB.getPassName(), &Interface::ID, RPB.getTypeInfo(), Default)
164 Пустое тело функции.
```

<a id="sym-1932301"></a>

## llvm::RegisterAnalysisGroup::RegisterAnalysisGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 167 · function

```
llvm::RegisterAnalysisGroup::RegisterAnalysisGroup(const char * Name)
```

AST · строки 167–169

```
168 Инициализирует — : RegisterAGBase(Name, &Interface::ID)
168 Пустое тело функции.
```

<a id="sym-1932302"></a>

## llvm::PassRegistrationListener::PassRegistrationListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 228 · function

```
llvm::PassRegistrationListener::PassRegistrationListener()
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1932303"></a>

## llvm::PassRegistrationListener::~PassRegistrationListener

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 229 · function

```
llvm::PassRegistrationListener::~PassRegistrationListener()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1932304"></a>

## llvm::PassRegistrationListener::passRegistered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 234 · function

```
void llvm::PassRegistrationListener::passRegistered(const PassInfo *)
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-1932305"></a>

## llvm::PassRegistrationListener::enumeratePasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 239 · prototype

```
void llvm::PassRegistrationListener::enumeratePasses()
```

Комментарий исходника

```
enumeratePasses - Iterate over the registered passes, calling the
passEnumerate callback on each PassInfo object.
```

<a id="sym-1932306"></a>

## llvm::PassRegistrationListener::passEnumerate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/PassSupport.h, строка 244 · function

```
void llvm::PassRegistrationListener::passEnumerate(const PassInfo *)
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1932307"></a>

## llvm::PassBuilder::PassBuilder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 36 · function

```
llvm::PassBuilder::PassBuilder(TargetMachine * TM=nullptr)
```

AST · строки 36–36

```
36 Инициализирует — : TM(TM)
36 Пустое тело функции.
```

<a id="sym-1932308"></a>

## llvm::PassBuilder::registerModuleAnalyses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 43 · prototype

```
void llvm::PassBuilder::registerModuleAnalyses(ModuleAnalysisManager & MAM)
```

Комментарий исходника

```
\brief Registers all available module analysis passes.

This is an interface that can be used to populate a \c
ModuleAnalysisManager with all registered module analyses. Callers can
still manually register any additional analyses.
```

<a id="sym-1932309"></a>

## llvm::PassBuilder::registerCGSCCAnalyses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 50 · prototype

```
void llvm::PassBuilder::registerCGSCCAnalyses(CGSCCAnalysisManager & CGAM)
```

Комментарий исходника

```
\brief Registers all available CGSCC analysis passes.

This is an interface that can be used to populate a \c CGSCCAnalysisManager
with all registered CGSCC analyses. Callers can still manually register any
additional analyses.
```

<a id="sym-1932310"></a>

## llvm::PassBuilder::registerFunctionAnalyses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 57 · prototype

```
void llvm::PassBuilder::registerFunctionAnalyses(FunctionAnalysisManager & FAM)
```

Комментарий исходника

```
\brief Registers all available function analysis passes.

This is an interface that can be used to populate a \c
FunctionAnalysisManager with all registered function analyses. Callers can
still manually register any additional analyses.
```

<a id="sym-1932311"></a>

## llvm::PassBuilder::parsePassPipeline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 87 · prototype

```
bool llvm::PassBuilder::parsePassPipeline(ModulePassManager & MPM,StringRef PipelineText,bool VerifyEachPass=true,bool DebugLogging=false)
```

Комментарий исходника

```
\brief Parse a textual pass pipeline description into a \c ModulePassManager.

The format of the textual pass pipeline description looks something like:

module(function(instcombine,sroa),dce,cgscc(inliner,function(...)),...)

Pass managers have ()s describing the nest structure of passes. All passes
are comma separated. As a special shortcut, if the very first pass is not
a module pass (as a module pass manager is), this will automatically form
the shortest stack of pass managers that allow inserting that first pass.
So, assuming function passes 'fpassN', CGSCC passes 'cgpassN', and loop passes
'lpassN', all of these are valid:

fpass1,fpass2,fpass3
cgpass1,cgpass2,cgpass3
lpass1,lpass2,lpass3

And they are equivalent to the following (resp.):

module(function(fpass1,fpass2,fpass3))
module(cgscc(cgpass1,cgpass2,cgpass3))
module(function(loop(lpass1,lpass2,lpass3)))

This shortcut is especially useful for debugging and testing small pass
combinations. Note that these shortcuts don't introduce any other magic. If
the sequence of passes aren't all the exact same kind of pass, it will be
an error. You cannot mix different levels implicitly, you must explicitly
form a pass manager in which to nest passes.
```

<a id="sym-1932312"></a>

## llvm::PassBuilder::parseModulePassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 91 · prototype

```
bool llvm::PassBuilder::parseModulePassName(ModulePassManager & MPM,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932313"></a>

## llvm::PassBuilder::parseCGSCCPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 92 · prototype

```
bool llvm::PassBuilder::parseCGSCCPassName(CGSCCPassManager & CGPM,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932314"></a>

## llvm::PassBuilder::parseFunctionPassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 93 · prototype

```
bool llvm::PassBuilder::parseFunctionPassName(FunctionPassManager & FPM,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932315"></a>

## llvm::PassBuilder::parseFunctionPassPipeline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 94 · prototype

```
bool llvm::PassBuilder::parseFunctionPassPipeline(FunctionPassManager & FPM,StringRef & PipelineText,bool VerifyEachPass,bool DebugLogging)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932316"></a>

## llvm::PassBuilder::parseCGSCCPassPipeline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 97 · prototype

```
bool llvm::PassBuilder::parseCGSCCPassPipeline(CGSCCPassManager & CGPM,StringRef & PipelineText,bool VerifyEachPass,bool DebugLogging)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932317"></a>

## llvm::PassBuilder::parseModulePassPipeline

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Passes/PassBuilder.h, строка 99 · prototype

```
bool llvm::PassBuilder::parseModulePassPipeline(ModulePassManager & MPM,StringRef & PipelineText,bool VerifyEachPass,bool DebugLogging)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932318"></a>

## llvm::coverage::Counter::Counter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 53 · function

```
llvm::coverage::Counter::Counter(CounterKind Kind,unsigned ID)
```

AST · строки 53–53

```
53 Инициализирует — : Kind(Kind), ID(ID)
53 Пустое тело функции.
```

<a id="sym-1932319"></a>

## llvm::coverage::Counter::Counter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 56 · function

```
llvm::coverage::Counter::Counter()
```

AST · строки 56–56

```
56 Инициализирует — : Kind(Zero), ID(0)
56 Пустое тело функции.
```

<a id="sym-1932320"></a>

## llvm::coverage::Counter::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 58 · function

```
CounterKind llvm::coverage::Counter::getKind() const
```

AST · строки 58–58

```
58 Возвращает Kind
```

<a id="sym-1932321"></a>

## llvm::coverage::Counter::isZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 60 · function

```
bool llvm::coverage::Counter::isZero() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Zero.

AST · строки 60–60

```
60 Возвращает Kind == Zero
```

<a id="sym-1932322"></a>

## llvm::coverage::Counter::isExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 62 · function

```
bool llvm::coverage::Counter::isExpression() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Expression.

AST · строки 62–62

```
62 Возвращает Kind == Expression
```

<a id="sym-1932323"></a>

## llvm::coverage::Counter::getCounterID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 64 · function

```
unsigned llvm::coverage::Counter::getCounterID() const
```

AST · строки 64–64

```
64 Возвращает ID
```

<a id="sym-1932324"></a>

## llvm::coverage::Counter::getExpressionID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 66 · function

```
unsigned llvm::coverage::Counter::getExpressionID() const
```

AST · строки 66–66

```
66 Возвращает ID
```

<a id="sym-1932325"></a>

## llvm::coverage::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 68 · function

```
bool llvm::coverage::operator ==(const Counter & LHS,const Counter & RHS)
```

AST · строки 68–70

```
69 Возвращает LHS.Kind == RHS.Kind && LHS.ID == RHS.ID
```

<a id="sym-1932326"></a>

## llvm::coverage::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 72 · function

```
bool llvm::coverage::operator !=(const Counter & LHS,const Counter & RHS)
```

AST · строки 72–74

```
73 Возвращает !(LHS == RHS)
```

<a id="sym-1932327"></a>

## llvm::coverage::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 76 · function

```
bool llvm::coverage::operator <(const Counter & LHS,const Counter & RHS)
```

AST · строки 76–78

```
77 Возвращает std::tie(LHS.Kind, LHS.ID) < std::tie(RHS.Kind, RHS.ID)
```

<a id="sym-1932328"></a>

## llvm::coverage::Counter::getZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 81 · function

```
Counter llvm::coverage::Counter::getZero()
```

Возвращает результат Counter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Counter()
```

<a id="sym-1932329"></a>

## llvm::coverage::Counter::getCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 84 · function

```
Counter llvm::coverage::Counter::getCounter(unsigned CounterId)
```

Возвращает результат Counter с аргументами CounterValueReference, CounterId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает Counter(CounterValueReference, CounterId)
```

<a id="sym-1932330"></a>

## llvm::coverage::Counter::getExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 90 · function

```
Counter llvm::coverage::Counter::getExpression(unsigned ExpressionId)
```

Возвращает результат Counter с аргументами Expression, ExpressionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает Counter(Expression, ExpressionId)
```

<a id="sym-1932331"></a>

## llvm::coverage::CounterExpression::CounterExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 102 · function

```
llvm::coverage::CounterExpression::CounterExpression(ExprKind Kind,Counter LHS,Counter RHS)
```

AST · строки 102–103

```
103 Инициализирует — : Kind(Kind), LHS(LHS), RHS(RHS)
103 Пустое тело функции.
```

<a id="sym-1932332"></a>

## llvm::coverage::CounterExpressionBuilder::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 120 · prototype

```
Counter llvm::coverage::CounterExpressionBuilder::get(const CounterExpression & E)
```

Комментарий исходника

```
\brief Return the counter which corresponds to the given expression.

If the given expression is already stored in the builder, a counter
that references that expression is returned. Otherwise, the given
expression is added to the builder's collection of expressions.
```

<a id="sym-1932333"></a>

## llvm::coverage::CounterExpressionBuilder::extractTerms

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 127 · prototype

```
void llvm::coverage::CounterExpressionBuilder::extractTerms(Counter C,int Sign,SmallVectorImpl<std::pair<unsigned,int>> & Terms)
```

Комментарий исходника

```
\brief Gather the terms of the expression tree for processing.

This collects each addition and subtraction referenced by the counter into
a sequence that can be sorted and combined to build a simplified counter
expression.
```

<a id="sym-1932334"></a>

## llvm::coverage::CounterExpressionBuilder::simplify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 132 · prototype

```
Counter llvm::coverage::CounterExpressionBuilder::simplify(Counter ExpressionTree)
```

Комментарий исходника

```
\brief Simplifies the given expression tree
by getting rid of algebraically redundant operations.
```

<a id="sym-1932335"></a>

## llvm::coverage::CounterExpressionBuilder::getExpressions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 135 · function

```
ArrayRef<CounterExpression> llvm::coverage::CounterExpressionBuilder::getExpressions() const
```

AST · строки 135–135

```
135 Возвращает Expressions
```

<a id="sym-1932336"></a>

## llvm::coverage::CounterExpressionBuilder::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 139 · prototype

```
Counter llvm::coverage::CounterExpressionBuilder::add(Counter LHS,Counter RHS)
```

Комментарий исходника

```
\brief Return a counter that represents the expression
that adds LHS and RHS.
```

<a id="sym-1932337"></a>

## llvm::coverage::CounterExpressionBuilder::subtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 143 · prototype

```
Counter llvm::coverage::CounterExpressionBuilder::subtract(Counter LHS,Counter RHS)
```

Комментарий исходника

```
\brief Return a counter that represents the expression
that subtracts RHS from LHS.
```

<a id="sym-1932338"></a>

## llvm::coverage::CounterMappingRegion::CounterMappingRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 168 · function

```
llvm::coverage::CounterMappingRegion::CounterMappingRegion(Counter Count,unsigned FileID,unsigned ExpandedFileID,unsigned LineStart,unsigned ColumnStart,unsigned LineEnd,unsigned ColumnEnd,RegionKind Kind)
```

AST · строки 168–173

```
171 Инициализирует — : Count(Count), FileID(FileID), ExpandedFileID(ExpandedFileID), LineStart(LineStart), ColumnStart(ColumnStart), LineEnd(LineEnd), ColumnEnd(ColumnEnd), Kind(Kind)
173 Пустое тело функции.
```

<a id="sym-1932339"></a>

## llvm::coverage::CounterMappingRegion::makeRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 176 · function

```
CounterMappingRegion llvm::coverage::CounterMappingRegion::makeRegion(Counter Count,unsigned FileID,unsigned LineStart,unsigned ColumnStart,unsigned LineEnd,unsigned ColumnEnd)
```

Возвращает результат CounterMappingRegion с аргументами Count, FileID, 0, LineStart, ColumnStart, LineEnd, ColumnEnd, CodeRegion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–180

```
178 Возвращает CounterMappingRegion(Count, FileID, 0, LineStart, ColumnStart, LineEnd, ColumnEnd, CodeRegion)
```

<a id="sym-1932340"></a>

## llvm::coverage::CounterMappingRegion::makeExpansion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 183 · function

```
CounterMappingRegion llvm::coverage::CounterMappingRegion::makeExpansion(unsigned FileID,unsigned ExpandedFileID,unsigned LineStart,unsigned ColumnStart,unsigned LineEnd,unsigned ColumnEnd)
```

AST · строки 183–188

```
185 Возвращает CounterMappingRegion(Counter(), FileID, ExpandedFileID, LineStart, ColumnStart, LineEnd, ColumnEnd, ExpansionRegion)
```

<a id="sym-1932341"></a>

## llvm::coverage::CounterMappingRegion::makeSkipped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 191 · function

```
CounterMappingRegion llvm::coverage::CounterMappingRegion::makeSkipped(unsigned FileID,unsigned LineStart,unsigned ColumnStart,unsigned LineEnd,unsigned ColumnEnd)
```

AST · строки 191–195

```
193 Возвращает CounterMappingRegion(Counter(), FileID, 0, LineStart, ColumnStart, LineEnd, ColumnEnd, SkippedRegion)
```

<a id="sym-1932342"></a>

## llvm::coverage::CounterMappingRegion::startLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 198 · function

```
std::pair<unsigned,unsigned> llvm::coverage::CounterMappingRegion::startLoc() const
```

AST · строки 198–200

```
199 Возвращает std::pair<unsigned, unsigned>(LineStart, ColumnStart)
```

<a id="sym-1932343"></a>

## llvm::coverage::CounterMappingRegion::endLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 202 · function

```
std::pair<unsigned,unsigned> llvm::coverage::CounterMappingRegion::endLoc() const
```

AST · строки 202–204

```
203 Возвращает std::pair<unsigned, unsigned>(LineEnd, ColumnEnd)
```

<a id="sym-1932344"></a>

## llvm::coverage::CounterMappingRegion::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 206 · function

```
bool llvm::coverage::CounterMappingRegion::operator <(const CounterMappingRegion & Other) const
```

AST · строки 206–210

```
207 Если (FileID != Other.FileID)
208   Возвращает FileID < Other.FileID
209 Возвращает startLoc() < Other.startLoc()
```

<a id="sym-1932345"></a>

## llvm::coverage::CounterMappingRegion::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 212 · function

```
bool llvm::coverage::CounterMappingRegion::contains(const CounterMappingRegion & Other) const
```

AST · строки 212–220

```
213 Если (FileID != Other.FileID)
214   Возвращает false
215 Если (startLoc() > Other.startLoc())
216   Возвращает false
217 Если (endLoc() < Other.endLoc())
218   Возвращает false
219 Возвращает true
```

<a id="sym-1932346"></a>

## llvm::coverage::CountedRegion::CountedRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 227 · function

```
llvm::coverage::CountedRegion::CountedRegion(const CounterMappingRegion & R,uint64_t ExecutionCount)
```

AST · строки 227–228

```
228 Инициализирует — : CounterMappingRegion(R), ExecutionCount(ExecutionCount)
228 Пустое тело функции.
```

<a id="sym-1932347"></a>

## llvm::coverage::CounterMappingContext::CounterMappingContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 238 · function

```
llvm::coverage::CounterMappingContext::CounterMappingContext(ArrayRef<CounterExpression> Expressions,ArrayRef<uint64_t> CounterValues=ArrayRef<uint64_t> ())
```

AST · строки 238–240

```
240 Инициализирует — : Expressions(Expressions), CounterValues(CounterValues)
240 Пустое тело функции.
```

<a id="sym-1932348"></a>

## llvm::coverage::CounterMappingContext::setCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 242 · function

```
void llvm::coverage::CounterMappingContext::setCounts(ArrayRef<uint64_t> Counts)
```

Выполняет присваивание CounterValues из Counts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в CounterValues значение Counts
```

<a id="sym-1932349"></a>

## llvm::coverage::CounterMappingContext::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 244 · prototype

```
void llvm::coverage::CounterMappingContext::dump(const Counter & C,llvm::raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932350"></a>

## llvm::coverage::CounterMappingContext::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 245 · function

```
void llvm::coverage::CounterMappingContext::dump(const Counter & C) const
```

AST · строки 245–245

```
245 Вызывает dump(C, dbgs())
```

<a id="sym-1932351"></a>

## llvm::coverage::CounterMappingContext::evaluate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 249 · prototype

```
ErrorOr<int64_t> llvm::coverage::CounterMappingContext::evaluate(const Counter & C) const
```

Комментарий исходника

```
\brief Return the number of times that a region of code associated with
this counter was executed.
```

<a id="sym-1932352"></a>

## llvm::coverage::FunctionRecord::FunctionRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 263 · function

```
llvm::coverage::FunctionRecord::FunctionRecord(StringRef Name,ArrayRef<StringRef> Filenames)
```

AST · строки 263–264

```
264 Инициализирует — : Name(Name), Filenames(Filenames.begin(), Filenames.end())
264 Пустое тело функции.
```

<a id="sym-1932353"></a>

## llvm::coverage::FunctionRecord::pushRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 266 · function

```
void llvm::coverage::FunctionRecord::pushRegion(CounterMappingRegion Region,uint64_t Count)
```

AST · строки 266–270

```
267 Если (CountedRegions.empty())
268   Записывает в ExecutionCount значение Count
269 Вызывает CountedRegions.emplace_back(Region, Count)
```

<a id="sym-1932354"></a>

## llvm::coverage::FunctionRecordIterator::skipOtherFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 282 · prototype

```
void llvm::coverage::FunctionRecordIterator::skipOtherFiles()
```

Комментарий исходника

```
\brief Skip records whose primary file is not \c Filename.
```

<a id="sym-1932355"></a>

## llvm::coverage::FunctionRecordIterator::FunctionRecordIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 285 · function

```
llvm::coverage::FunctionRecordIterator::FunctionRecordIterator(ArrayRef<FunctionRecord> Records_,StringRef Filename="")
```

AST · строки 285–289

```
287 Инициализирует — : Records(Records_), Current(Records.begin()), Filename(Filename)
288 Вызывает skipOtherFiles()
```

<a id="sym-1932356"></a>

## llvm::coverage::FunctionRecordIterator::FunctionRecordIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 291 · function

```
llvm::coverage::FunctionRecordIterator::FunctionRecordIterator()
```

AST · строки 291–291

```
291 Инициализирует — : Current(Records.begin())
291 Пустое тело функции.
```

<a id="sym-1932357"></a>

## llvm::coverage::FunctionRecordIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 293 · function

```
bool llvm::coverage::FunctionRecordIterator::operator ==(const FunctionRecordIterator & RHS) const
```

AST · строки 293–295

```
294 Возвращает Current == RHS.Current && Filename == RHS.Filename
```

<a id="sym-1932358"></a>

## llvm::coverage::FunctionRecordIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 297 · function

```
const FunctionRecord & llvm::coverage::FunctionRecordIterator::operator *() const
```

Границы Ctags · строки 297–297

```
297 Возвращает *Current
```

<a id="sym-1932359"></a>

## llvm::coverage::FunctionRecordIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 299 · function

```
FunctionRecordIterator & llvm::coverage::FunctionRecordIterator::operator ++()
```

Границы Ctags · строки 299–304

```
300 Вызывает assert(Current != Records.end() && "incremented past end")
301 Операция — ++Current
302 Вызывает skipOtherFiles()
303 Возвращает *this
```

<a id="sym-1932360"></a>

## llvm::coverage::ExpansionRecord::ExpansionRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 320 · function

```
llvm::coverage::ExpansionRecord::ExpansionRecord(const CountedRegion & Region,const FunctionRecord & Function)
```

AST · строки 320–322

```
322 Инициализирует — : FileID(Region.ExpandedFileID), Region(Region), Function(Function)
322 Пустое тело функции.
```

<a id="sym-1932361"></a>

## llvm::coverage::CoverageSegment::CoverageSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 341 · function

```
llvm::coverage::CoverageSegment::CoverageSegment(unsigned Line,unsigned Col,bool IsRegionEntry)
```

AST · строки 341–343

```
342 Инициализирует — : Line(Line), Col(Col), Count(0), HasCount(false), IsRegionEntry(IsRegionEntry)
343 Пустое тело функции.
```

<a id="sym-1932362"></a>

## llvm::coverage::CoverageSegment::CoverageSegment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 345 · function

```
llvm::coverage::CoverageSegment::CoverageSegment(unsigned Line,unsigned Col,uint64_t Count,bool IsRegionEntry)
```

AST · строки 345–348

```
347 Инициализирует — : Line(Line), Col(Col), Count(Count), HasCount(true), IsRegionEntry(IsRegionEntry)
348 Пустое тело функции.
```

<a id="sym-1932363"></a>

## llvm::coverage::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 350 · function

```
bool llvm::coverage::operator ==(const CoverageSegment & L,const CoverageSegment & R)
```

AST · строки 350–353

```
351 Возвращает std::tie(L.Line, L.Col, L.Count, L.HasCount, L.IsRegionEntry) == std::tie(R.Line, R.Col, R.Count, R.HasCount, R.IsRegionEntry)
```

<a id="sym-1932364"></a>

## llvm::coverage::CoverageSegment::setCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 355 · function

```
void llvm::coverage::CoverageSegment::setCount(uint64_t NewCount)
```

AST · строки 355–358

```
356 Записывает в Count значение NewCount
357 Записывает в HasCount значение true
```

<a id="sym-1932365"></a>

## llvm::coverage::CoverageSegment::addCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 360 · function

```
void llvm::coverage::CoverageSegment::addCount(uint64_t NewCount)
```

Передаёт управление setCount с аргументами Count + NewCount. Сам вызов записан как отдельная инструкция.

AST · строки 360–360

```
360 Вызывает setCount(Count + NewCount)
```

<a id="sym-1932366"></a>

## llvm::coverage::CoverageData::CoverageData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 375 · function

```
llvm::coverage::CoverageData::CoverageData()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1932367"></a>

## llvm::coverage::CoverageData::CoverageData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 377 · function

```
llvm::coverage::CoverageData::CoverageData(StringRef Filename)
```

AST · строки 377–377

```
377 Инициализирует — : Filename(Filename)
377 Пустое тело функции.
```

<a id="sym-1932368"></a>

## llvm::coverage::CoverageData::CoverageData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 379 · function

```
llvm::coverage::CoverageData::CoverageData(CoverageData && RHS)
```

AST · строки 379–381

```
380 Инициализирует — : Filename(std::move(RHS.Filename)), Segments(std::move(RHS.Segments)), Expansions(std::move(RHS.Expansions))
381 Пустое тело функции.
```

<a id="sym-1932369"></a>

## llvm::coverage::CoverageData::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 384 · function

```
StringRef llvm::coverage::CoverageData::getFilename()
```

AST · строки 384–384

```
384 Возвращает Filename
```

<a id="sym-1932370"></a>

## llvm::coverage::CoverageData::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 386 · function

```
std::vector<CoverageSegment>::iterator llvm::coverage::CoverageData::begin()
```

Возвращает результат Segments.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает Segments.begin()
```

<a id="sym-1932371"></a>

## llvm::coverage::CoverageData::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 387 · function

```
std::vector<CoverageSegment>::iterator llvm::coverage::CoverageData::end()
```

Возвращает результат Segments.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает Segments.end()
```

<a id="sym-1932372"></a>

## llvm::coverage::CoverageData::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 388 · function

```
bool llvm::coverage::CoverageData::empty()
```

Возвращает результат Segments.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает Segments.empty()
```

<a id="sym-1932373"></a>

## llvm::coverage::CoverageData::getExpansions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 391 · function

```
std::vector<ExpansionRecord> llvm::coverage::CoverageData::getExpansions()
```

AST · строки 391–391

```
391 Возвращает Expansions
```

<a id="sym-1932374"></a>

## llvm::coverage::CoverageMapping::CoverageMapping

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 402 · function

```
llvm::coverage::CoverageMapping::CoverageMapping()
```

AST · строки 402–402

```
402 Инициализирует — : MismatchedFunctionCount(0)
402 Пустое тело функции.
```

<a id="sym-1932375"></a>

## llvm::coverage::CoverageMapping::load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 407 · prototype

```
ErrorOr<std::unique_ptr<CoverageMapping>> llvm::coverage::CoverageMapping::load(CoverageMappingReader & CoverageReader,IndexedInstrProfReader & ProfileReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932376"></a>

## llvm::coverage::CoverageMapping::load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 412 · prototype

```
ErrorOr<std::unique_ptr<CoverageMapping>> llvm::coverage::CoverageMapping::load(StringRef ObjectFilename,StringRef ProfileFilename,StringRef Arch=StringRef ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1932377"></a>

## llvm::coverage::CoverageMapping::getMismatchedCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 419 · function

```
unsigned llvm::coverage::CoverageMapping::getMismatchedCount()
```

AST · строки 419–419

```
419 Возвращает MismatchedFunctionCount
```

<a id="sym-1932378"></a>

## llvm::coverage::CoverageMapping::getUniqueSourceFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 422 · prototype

```
std::vector<StringRef> llvm::coverage::CoverageMapping::getUniqueSourceFiles() const
```

Комментарий исходника

```
\brief Returns the list of files that are covered.
```

<a id="sym-1932379"></a>

## llvm::coverage::CoverageMapping::getCoverageForFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 429 · prototype

```
CoverageData llvm::coverage::CoverageMapping::getCoverageForFile(StringRef Filename)
```

Комментарий исходника

```
\brief Get the coverage for a particular file.

The given filename must be the name as recorded in the coverage
information. That is, only names returned from getUniqueSourceFiles will
yield a result.
```

<a id="sym-1932380"></a>

## llvm::coverage::CoverageMapping::getCoveredFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 432 · function

```
iterator_range<FunctionRecordIterator> llvm::coverage::CoverageMapping::getCoveredFunctions() const
```

AST · строки 432–435

```
433 Возвращает make_range(FunctionRecordIterator(Functions), FunctionRecordIterator())
```

<a id="sym-1932381"></a>

## llvm::coverage::CoverageMapping::getCoveredFunctions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 439 · function

```
iterator_range<FunctionRecordIterator> llvm::coverage::CoverageMapping::getCoveredFunctions(StringRef Filename) const
```

AST · строки 439–442

```
440 Возвращает make_range(FunctionRecordIterator(Functions, Filename), FunctionRecordIterator())
```

<a id="sym-1932382"></a>

## llvm::coverage::CoverageMapping::getInstantiations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 448 · prototype

```
std::vector<const FunctionRecord * > llvm::coverage::CoverageMapping::getInstantiations(StringRef Filename)
```

Комментарий исходника

```
\brief Get the list of function instantiations in the file.

Fucntions that are instantiated more than once, such as C++ template
specializations, have distinct coverage records for each instantiation.
```

<a id="sym-1932383"></a>

## llvm::coverage::CoverageMapping::getCoverageForFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 451 · prototype

```
CoverageData llvm::coverage::CoverageMapping::getCoverageForFunction(const FunctionRecord & Function)
```

Комментарий исходника

```
\brief Get the coverage for a particular function.
```

<a id="sym-1932384"></a>

## llvm::coverage::CoverageMapping::getCoverageForExpansion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 454 · prototype

```
CoverageData llvm::coverage::CoverageMapping::getCoverageForExpansion(const ExpansionRecord & Expansion)
```

Комментарий исходника

```
\brief Get the coverage for an expansion within a coverage set.
```

<a id="sym-1932385"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 461 · function

```
coverage::CounterExpression llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 461–466

```
462 Объявляет — using namespace coverage;
463 Возвращает CounterExpression(CounterExpression::ExprKind::Subtract, Counter::getCounter(~0U), Counter::getCounter(~0U))
```

<a id="sym-1932386"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 468 · function

```
coverage::CounterExpression llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 468–473

```
469 Объявляет — using namespace coverage;
470 Возвращает CounterExpression(CounterExpression::ExprKind::Add, Counter::getCounter(~0U), Counter::getCounter(~0U))
```

<a id="sym-1932387"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 475 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const coverage::CounterExpression & V)
```

AST · строки 475–479

```
476 Возвращает static_cast<unsigned>( hash_combine(V.Kind, V.LHS.getKind(), V.LHS.getCounterID(), V.RHS.getKind(), V.RHS.getCounterID()))
```

<a id="sym-1932388"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 481 · function

```
bool llvm::DenseMapInfo::isEqual(const coverage::CounterExpression & LHS,const coverage::CounterExpression & RHS)
```

AST · строки 481–484

```
483 Возвращает LHS.Kind == RHS.Kind && LHS.LHS == RHS.LHS && LHS.RHS == RHS.RHS
```

<a id="sym-1932389"></a>

## llvm::coveragemap_category

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 487 · prototype

```
const std::error_category & llvm::coveragemap_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932390"></a>

## llvm::make_error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMapping.h, строка 498 · function

```
std::error_code llvm::make_error_code(coveragemap_error E)
```

AST · строки 498–500

```
499 Возвращает std::error_code(static_cast<int>(E), coveragemap_category())
```

<a id="sym-1932391"></a>

## llvm::coverage::CoverageMappingIterator::increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 47 · prototype

```
void llvm::coverage::CoverageMappingIterator::increment()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1933.md#sym-1932393) · [строка 62](symbols-1933.md#sym-1932394)

<a id="sym-1932392"></a>

## llvm::coverage::CoverageMappingIterator::CoverageMappingIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 56 · function

```
llvm::coverage::CoverageMappingIterator::CoverageMappingIterator()
```

AST · строки 56–56

```
56 Инициализирует — : Reader(nullptr)
56 Пустое тело функции.
```

<a id="sym-1932393"></a>

## llvm::coverage::CoverageMappingIterator::CoverageMappingIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 57 · function

```
llvm::coverage::CoverageMappingIterator::CoverageMappingIterator(CoverageMappingReader * Reader)
```

AST · строки 57–59

```
57 Инициализирует — : Reader(Reader)
58 Вызывает increment()
```

<a id="sym-1932394"></a>

## llvm::coverage::CoverageMappingIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 61 · function

```
CoverageMappingIterator & llvm::coverage::CoverageMappingIterator::operator ++()
```

Границы Ctags · строки 61–64

```
62 Вызывает increment()
63 Возвращает *this
```

<a id="sym-1932395"></a>

## llvm::coverage::CoverageMappingIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 65 · function

```
bool llvm::coverage::CoverageMappingIterator::operator ==(const CoverageMappingIterator & RHS)
```

Результат определяет оператор == для левого операнда Reader и правого операнда RHS.Reader.

AST · строки 65–67

```
66 Возвращает Reader == RHS.Reader
```

<a id="sym-1932396"></a>

## llvm::coverage::CoverageMappingIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 68 · function

```
bool llvm::coverage::CoverageMappingIterator::operator !=(const CoverageMappingIterator & RHS)
```

Результат определяет оператор != для левого операнда Reader и правого операнда RHS.Reader.

AST · строки 68–70

```
69 Возвращает Reader != RHS.Reader
```

<a id="sym-1932397"></a>

## llvm::coverage::CoverageMappingIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 71 · function

```
CoverageMappingRecord & llvm::coverage::CoverageMappingIterator::operator *()
```

Границы Ctags · строки 71–71

```
71 Возвращает Record
```

<a id="sym-1932398"></a>

## llvm::coverage::CoverageMappingIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 72 · function

```
CoverageMappingRecord * llvm::coverage::CoverageMappingIterator::operator ->()
```

Применяет унарный оператор & к Record и возвращает результат.

AST · строки 72–72

```
72 Возвращает &Record
```

<a id="sym-1932399"></a>

## llvm::coverage::CoverageMappingReader::readNextRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 77 · prototype

```
std::error_code llvm::coverage::CoverageMappingReader::readNextRecord(CoverageMappingRecord & Record)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932400"></a>

## llvm::coverage::CoverageMappingReader::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 78 · function

```
CoverageMappingIterator llvm::coverage::CoverageMappingReader::begin()
```

Возвращает результат CoverageMappingIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает CoverageMappingIterator(this)
```

<a id="sym-1932401"></a>

## llvm::coverage::CoverageMappingReader::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 79 · function

```
CoverageMappingIterator llvm::coverage::CoverageMappingReader::end()
```

Возвращает результат CoverageMappingIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает CoverageMappingIterator()
```

<a id="sym-1932402"></a>

## llvm::coverage::CoverageMappingReader::~CoverageMappingReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 80 · function

```
llvm::coverage::CoverageMappingReader::~CoverageMappingReader()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1932403"></a>

## llvm::coverage::RawCoverageReader::RawCoverageReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 88 · function

```
llvm::coverage::RawCoverageReader::RawCoverageReader(StringRef Data)
```

AST · строки 88–88

```
88 Инициализирует — : Data(Data)
88 Пустое тело функции.
```

<a id="sym-1932404"></a>

## llvm::coverage::RawCoverageReader::readULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 90 · prototype

```
std::error_code llvm::coverage::RawCoverageReader::readULEB128(uint64_t & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932405"></a>

## llvm::coverage::RawCoverageReader::readIntMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 91 · prototype

```
std::error_code llvm::coverage::RawCoverageReader::readIntMax(uint64_t & Result,uint64_t MaxPlus1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932406"></a>

## llvm::coverage::RawCoverageReader::readSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 92 · prototype

```
std::error_code llvm::coverage::RawCoverageReader::readSize(uint64_t & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932407"></a>

## llvm::coverage::RawCoverageReader::readString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 93 · prototype

```
std::error_code llvm::coverage::RawCoverageReader::readString(StringRef & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932408"></a>

## llvm::coverage::RawCoverageFilenamesReader::RawCoverageFilenamesReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 100 · prototype

```
llvm::coverage::RawCoverageFilenamesReader::RawCoverageFilenamesReader(const RawCoverageFilenamesReader &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932409"></a>

## llvm::coverage::RawCoverageFilenamesReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 102 · prototype

```
RawCoverageFilenamesReader & llvm::coverage::RawCoverageFilenamesReader::operator =(const RawCoverageFilenamesReader &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932410"></a>

## llvm::coverage::RawCoverageFilenamesReader::RawCoverageFilenamesReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 105 · function

```
llvm::coverage::RawCoverageFilenamesReader::RawCoverageFilenamesReader(StringRef Data,std::vector<StringRef> & Filenames)
```

AST · строки 105–106

```
106 Инициализирует — : RawCoverageReader(Data), Filenames(Filenames)
106 Пустое тело функции.
```

<a id="sym-1932411"></a>

## llvm::coverage::RawCoverageFilenamesReader::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 108 · prototype

```
std::error_code llvm::coverage::RawCoverageFilenamesReader::read()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932412"></a>

## llvm::coverage::RawCoverageMappingReader::RawCoverageMappingReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 118 · prototype

```
llvm::coverage::RawCoverageMappingReader::RawCoverageMappingReader(const RawCoverageMappingReader &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932413"></a>

## llvm::coverage::RawCoverageMappingReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 120 · prototype

```
RawCoverageMappingReader & llvm::coverage::RawCoverageMappingReader::operator =(const RawCoverageMappingReader &)
```

Явное объявление · строки 120–120

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932414"></a>

## llvm::coverage::RawCoverageMappingReader::RawCoverageMappingReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 123 · function

```
llvm::coverage::RawCoverageMappingReader::RawCoverageMappingReader(StringRef MappingData,ArrayRef<StringRef> TranslationUnitFilenames,std::vector<StringRef> & Filenames,std::vector<CounterExpression> & Expressions,std::vector<CounterMappingRegion> & MappingRegions)
```

AST · строки 123–131

```
128 Инициализирует — : RawCoverageReader(MappingData), TranslationUnitFilenames(TranslationUnitFilenames), Filenames(Filenames), Expressions(Expressions), MappingRegions(MappingRegions)
131 Пустое тело функции.
```

<a id="sym-1932415"></a>

## llvm::coverage::RawCoverageMappingReader::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 133 · prototype

```
std::error_code llvm::coverage::RawCoverageMappingReader::read()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932416"></a>

## llvm::coverage::RawCoverageMappingReader::decodeCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 136 · prototype

```
std::error_code llvm::coverage::RawCoverageMappingReader::decodeCounter(unsigned Value,Counter & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932417"></a>

## llvm::coverage::RawCoverageMappingReader::readCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 137 · prototype

```
std::error_code llvm::coverage::RawCoverageMappingReader::readCounter(Counter & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932418"></a>

## llvm::coverage::RawCoverageMappingReader::readMappingRegionsSubArray

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 139 · prototype

```
std::error_code llvm::coverage::RawCoverageMappingReader::readMappingRegionsSubArray(std::vector<CounterMappingRegion> & MappingRegions,unsigned InferredFileID,size_t NumFileIDs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932419"></a>

## llvm::coverage::BinaryCoverageReader::ProfileMappingRecord::ProfileMappingRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 155 · function

```
llvm::coverage::BinaryCoverageReader::ProfileMappingRecord::ProfileMappingRecord(CoverageMappingVersion Version,StringRef FunctionName,uint64_t FunctionHash,StringRef CoverageMapping,size_t FilenamesBegin,size_t FilenamesSize)
```

AST · строки 155–160

```
158 Инициализирует — : Version(Version), FunctionName(FunctionName), FunctionHash(FunctionHash), CoverageMapping(CoverageMapping), FilenamesBegin(FilenamesBegin), FilenamesSize(FilenamesSize)
160 Пустое тело функции.
```

<a id="sym-1932420"></a>

## llvm::coverage::BinaryCoverageReader::BinaryCoverageReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 171 · prototype

```
llvm::coverage::BinaryCoverageReader::BinaryCoverageReader(const BinaryCoverageReader &)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932421"></a>

## llvm::coverage::BinaryCoverageReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 172 · prototype

```
BinaryCoverageReader & llvm::coverage::BinaryCoverageReader::operator =(const BinaryCoverageReader &)
```

Явное объявление · строки 172–172

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932422"></a>

## llvm::coverage::BinaryCoverageReader::BinaryCoverageReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 174 · function

```
llvm::coverage::BinaryCoverageReader::BinaryCoverageReader()
```

AST · строки 174–174

```
174 Инициализирует — : CurrentRecord(0)
174 Пустое тело функции.
```

<a id="sym-1932423"></a>

## llvm::coverage::BinaryCoverageReader::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 178 · prototype

```
ErrorOr<std::unique_ptr<BinaryCoverageReader>> llvm::coverage::BinaryCoverageReader::create(std::unique_ptr<MemoryBuffer> & ObjectBuffer,StringRef Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932424"></a>

## llvm::coverage::BinaryCoverageReader::readNextRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingReader.h, строка 181 · prototype

```
std::error_code llvm::coverage::BinaryCoverageReader::readNextRecord(CoverageMappingRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932425"></a>

## llvm::coverage::CoverageFilenamesSectionWriter::CoverageFilenamesSectionWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingWriter.h, строка 32 · function

```
llvm::coverage::CoverageFilenamesSectionWriter::CoverageFilenamesSectionWriter(ArrayRef<StringRef> Filenames)
```

AST · строки 32–33

```
33 Инициализирует — : Filenames(Filenames)
33 Пустое тело функции.
```

<a id="sym-1932426"></a>

## llvm::coverage::CoverageFilenamesSectionWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingWriter.h, строка 36 · prototype

```
void llvm::coverage::CoverageFilenamesSectionWriter::write(raw_ostream & OS)
```

Комментарий исходника

```
\brief Write encoded filenames to the given output stream.
```

<a id="sym-1932427"></a>

## llvm::coverage::CoverageMappingWriter::CoverageMappingWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingWriter.h, строка 46 · function

```
llvm::coverage::CoverageMappingWriter::CoverageMappingWriter(ArrayRef<unsigned> VirtualFileMapping,ArrayRef<CounterExpression> Expressions,MutableArrayRef<CounterMappingRegion> MappingRegions)
```

AST · строки 46–50

```
49 Инициализирует — : VirtualFileMapping(VirtualFileMapping), Expressions(Expressions), MappingRegions(MappingRegions)
50 Пустое тело функции.
```

<a id="sym-1932428"></a>

## llvm::coverage::CoverageMappingWriter::CoverageMappingWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingWriter.h, строка 52 · function

```
llvm::coverage::CoverageMappingWriter::CoverageMappingWriter(ArrayRef<CounterExpression> Expressions,MutableArrayRef<CounterMappingRegion> MappingRegions)
```

AST · строки 52–54

```
54 Инициализирует — : Expressions(Expressions), MappingRegions(MappingRegions)
54 Пустое тело функции.
```

<a id="sym-1932429"></a>

## llvm::coverage::CoverageMappingWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/CoverageMappingWriter.h, строка 57 · prototype

```
void llvm::coverage::CoverageMappingWriter::write(raw_ostream & OS)
```

Комментарий исходника

```
\brief Write encoded coverage mapping data to the given output stream.
```

<a id="sym-1932430"></a>

## llvm::instrprof_category

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProf.h, строка 25 · prototype

```
const std::error_category & llvm::instrprof_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932431"></a>

## llvm::make_error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProf.h, строка 43 · function

```
std::error_code llvm::make_error_code(instrprof_error E)
```

AST · строки 43–45

```
44 Возвращает std::error_code(static_cast<int>(E), instrprof_category())
```

<a id="sym-1932432"></a>

## llvm::InstrProfRecord::InstrProfRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProf.h, строка 49 · function

```
llvm::InstrProfRecord::InstrProfRecord()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1932433"></a>

## llvm::InstrProfRecord::InstrProfRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProf.h, строка 50 · function

```
llvm::InstrProfRecord::InstrProfRecord(StringRef Name,uint64_t Hash,std::vector<uint64_t> Counts)
```

AST · строки 50–51

```
51 Инициализирует — : Name(Name), Hash(Hash), Counts(std::move(Counts))
51 Пустое тело функции.
```

<a id="sym-1932434"></a>

## llvm::InstrProfIterator::Increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 37 · prototype

```
void llvm::InstrProfIterator::Increment()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 46](symbols-1933.md#sym-1932436) · [строка 48](symbols-1933.md#sym-1932437)

<a id="sym-1932435"></a>

## llvm::InstrProfIterator::InstrProfIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 45 · function

```
llvm::InstrProfIterator::InstrProfIterator()
```

AST · строки 45–45

```
45 Инициализирует — : Reader(nullptr)
45 Пустое тело функции.
```

<a id="sym-1932436"></a>

## llvm::InstrProfIterator::InstrProfIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 46 · function

```
llvm::InstrProfIterator::InstrProfIterator(InstrProfReader * Reader)
```

AST · строки 46–46

```
46 Инициализирует — : Reader(Reader)
46 Вызывает Increment()
```

<a id="sym-1932437"></a>

## llvm::InstrProfIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 48 · function

```
InstrProfIterator & llvm::InstrProfIterator::operator ++()
```

Границы Ctags · строки 48–48

```
48 Вызывает Increment()
48 Возвращает *this
```

<a id="sym-1932438"></a>

## llvm::InstrProfIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 49 · function

```
bool llvm::InstrProfIterator::operator ==(const InstrProfIterator & RHS)
```

Результат определяет оператор == для левого операнда Reader и правого операнда RHS.Reader.

AST · строки 49–49

```
49 Возвращает Reader == RHS.Reader
```

<a id="sym-1932439"></a>

## llvm::InstrProfIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 50 · function

```
bool llvm::InstrProfIterator::operator !=(const InstrProfIterator & RHS)
```

Результат определяет оператор != для левого операнда Reader и правого операнда RHS.Reader.

AST · строки 50–50

```
50 Возвращает Reader != RHS.Reader
```

<a id="sym-1932440"></a>

## llvm::InstrProfIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 51 · function

```
InstrProfRecord & llvm::InstrProfIterator::operator *()
```

Границы Ctags · строки 51–51

```
51 Возвращает Record
```

<a id="sym-1932441"></a>

## llvm::InstrProfIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 52 · function

```
InstrProfRecord * llvm::InstrProfIterator::operator ->()
```

Применяет унарный оператор & к Record и возвращает результат.

AST · строки 52–52

```
52 Возвращает &Record
```

<a id="sym-1932442"></a>

## llvm::InstrProfReader::InstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 61 · function

```
llvm::InstrProfReader::InstrProfReader()
```

AST · строки 61–61

```
61 Инициализирует — : LastError(instrprof_error::success)
61 Пустое тело функции.
```

<a id="sym-1932443"></a>

## llvm::InstrProfReader::~InstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 62 · function

```
llvm::InstrProfReader::~InstrProfReader()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1932444"></a>

## llvm::InstrProfReader::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 65 · prototype

```
std::error_code llvm::InstrProfReader::readHeader()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932445"></a>

## llvm::InstrProfReader::readNextRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 67 · prototype

```
std::error_code llvm::InstrProfReader::readNextRecord(InstrProfRecord & Record)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932446"></a>

## llvm::InstrProfReader::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 69 · function

```
InstrProfIterator llvm::InstrProfReader::begin()
```

Возвращает результат InstrProfIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает InstrProfIterator(this)
```

<a id="sym-1932447"></a>

## llvm::InstrProfReader::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 70 · function

```
InstrProfIterator llvm::InstrProfReader::end()
```

Возвращает результат InstrProfIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает InstrProfIterator()
```

<a id="sym-1932448"></a>

## llvm::InstrProfReader::error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 74 · function

```
std::error_code llvm::InstrProfReader::error(std::error_code EC)
```

AST · строки 74–77

```
75 Записывает в LastError значение EC
76 Возвращает EC
```

<a id="sym-1932449"></a>

## llvm::InstrProfReader::success

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 80 · function

```
std::error_code llvm::InstrProfReader::success()
```

Возвращает результат error с аргументами instrprof_error::success. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает error(instrprof_error::success)
```

<a id="sym-1932450"></a>

## llvm::InstrProfReader::isEOF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 84 · function

```
bool llvm::InstrProfReader::isEOF()
```

Результат определяет оператор == для левого операнда LastError и правого операнда instrprof_error::eof.

AST · строки 84–84

```
84 Возвращает LastError == instrprof_error::eof
```

<a id="sym-1932451"></a>

## llvm::InstrProfReader::hasError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 86 · function

```
bool llvm::InstrProfReader::hasError()
```

AST · строки 86–86

```
86 Возвращает LastError && !isEOF()
```

<a id="sym-1932452"></a>

## llvm::InstrProfReader::getError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 88 · function

```
std::error_code llvm::InstrProfReader::getError()
```

AST · строки 88–88

```
88 Возвращает LastError
```

<a id="sym-1932453"></a>

## llvm::InstrProfReader::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 92 · prototype

```
ErrorOr<std::unique_ptr<InstrProfReader>> llvm::InstrProfReader::create(std::string Path)
```

Комментарий исходника

```
Factory method to create an appropriately typed reader for the given
instrprof file.
```

<a id="sym-1932454"></a>

## llvm::InstrProfReader::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 95 · prototype

```
ErrorOr<std::unique_ptr<InstrProfReader>> llvm::InstrProfReader::create(std::unique_ptr<MemoryBuffer> Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932455"></a>

## llvm::TextInstrProfReader::TextInstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 113 · prototype

```
llvm::TextInstrProfReader::TextInstrProfReader(const TextInstrProfReader &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932456"></a>

## llvm::TextInstrProfReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 114 · prototype

```
TextInstrProfReader & llvm::TextInstrProfReader::operator =(const TextInstrProfReader &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932457"></a>

## llvm::TextInstrProfReader::TextInstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 116 · function

```
llvm::TextInstrProfReader::TextInstrProfReader(std::unique_ptr<MemoryBuffer> DataBuffer_)
```

AST · строки 116–117

```
117 Инициализирует — : DataBuffer(std::move(DataBuffer_)), Line(*DataBuffer, true, '#')
117 Пустое тело функции.
```

<a id="sym-1932458"></a>

## llvm::TextInstrProfReader::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 120 · function

```
std::error_code llvm::TextInstrProfReader::readHeader()
```

Возвращает результат success без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает success()
```

<a id="sym-1932459"></a>

## llvm::TextInstrProfReader::readNextRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 122 · prototype

```
std::error_code llvm::TextInstrProfReader::readNextRecord(InstrProfRecord & Record)
```

Комментарий исходника

```
Read a single record.
```

<a id="sym-1932460"></a>

## llvm::RawInstrProfReader::RawInstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 163 · prototype

```
llvm::RawInstrProfReader::RawInstrProfReader(const RawInstrProfReader &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932461"></a>

## llvm::RawInstrProfReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 164 · prototype

```
RawInstrProfReader & llvm::RawInstrProfReader::operator =(const RawInstrProfReader &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932462"></a>

## llvm::RawInstrProfReader::RawInstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 166 · function

```
llvm::RawInstrProfReader::RawInstrProfReader(std::unique_ptr<MemoryBuffer> DataBuffer)
```

AST · строки 166–167

```
167 Инициализирует — : DataBuffer(std::move(DataBuffer))
167 Пустое тело функции.
```

<a id="sym-1932463"></a>

## llvm::RawInstrProfReader::hasFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 169 · prototype

```
bool llvm::RawInstrProfReader::hasFormat(const MemoryBuffer & DataBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932464"></a>

## llvm::RawInstrProfReader::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 170 · prototype

```
std::error_code llvm::RawInstrProfReader::readHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932465"></a>

## llvm::RawInstrProfReader::readNextRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 171 · prototype

```
std::error_code llvm::RawInstrProfReader::readNextRecord(InstrProfRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932466"></a>

## llvm::RawInstrProfReader::readNextHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 174 · prototype

```
std::error_code llvm::RawInstrProfReader::readNextHeader(const char * CurrentPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932467"></a>

## llvm::RawInstrProfReader::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 175 · prototype

```
std::error_code llvm::RawInstrProfReader::readHeader(const RawHeader & Header)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932468"></a>

## llvm::RawInstrProfReader::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 177 · function

```
IntT llvm::RawInstrProfReader::swap(IntT Int) const
```

AST · строки 177–179

```
178 Возвращает ShouldSwapBytes ? sys::getSwappedBytes(Int) : Int
```

<a id="sym-1932469"></a>

## llvm::RawInstrProfReader::getCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 180 · function

```
const uint64_t * llvm::RawInstrProfReader::getCounter(IntPtrT CounterPtr) const
```

AST · строки 180–183

```
181 Объявляет — ptrdiff_t Offset = (swap(CounterPtr) - CountersDelta) / sizeof(uint64_t);
182 Возвращает CountersStart + Offset
```

<a id="sym-1932470"></a>

## llvm::RawInstrProfReader::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 184 · function

```
const char * llvm::RawInstrProfReader::getName(IntPtrT NamePtr) const
```

AST · строки 184–187

```
185 Объявляет — ptrdiff_t Offset = (swap(NamePtr) - NamesDelta) / sizeof(char);
186 Возвращает NamesStart + Offset
```

<a id="sym-1932471"></a>

## llvm::InstrProfLookupTrait::InstrProfLookupTrait

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 205 · function

```
llvm::InstrProfLookupTrait::InstrProfLookupTrait(IndexedInstrProf::HashT HashType,unsigned FormatVersion)
```

AST · строки 205–206

```
206 Инициализирует — : HashType(HashType), FormatVersion(FormatVersion)
206 Пустое тело функции.
```

<a id="sym-1932472"></a>

## llvm::InstrProfLookupTrait::EqualKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 215 · function

```
bool llvm::InstrProfLookupTrait::EqualKey(StringRef A,StringRef B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 215–215

```
215 Возвращает A == B
```

<a id="sym-1932473"></a>

## llvm::InstrProfLookupTrait::GetInternalKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 216 · function

```
StringRef llvm::InstrProfLookupTrait::GetInternalKey(StringRef K)
```

AST · строки 216–216

```
216 Возвращает K
```

<a id="sym-1932474"></a>

## llvm::InstrProfLookupTrait::ComputeHash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 218 · prototype

```
hash_value_type llvm::InstrProfLookupTrait::ComputeHash(StringRef K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932475"></a>

## llvm::InstrProfLookupTrait::ReadKeyDataLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 221 · function

```
std::pair<offset_type,offset_type> llvm::InstrProfLookupTrait::ReadKeyDataLength(const unsigned char * & D)
```

AST · строки 221–226

```
222 Объявляет — using namespace support;
223 Объявляет — offset_type KeyLen = endian::readNext<offset_type, little, unaligned>(D);
224 Объявляет — offset_type DataLen = endian::readNext<offset_type, little, unaligned>(D);
225 Возвращает std::make_pair(KeyLen, DataLen)
```

<a id="sym-1932476"></a>

## llvm::InstrProfLookupTrait::ReadKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 228 · function

```
StringRef llvm::InstrProfLookupTrait::ReadKey(const unsigned char * D,offset_type N)
```

AST · строки 228–230

```
229 Возвращает StringRef((const char *)D, N)
```

<a id="sym-1932477"></a>

## llvm::InstrProfLookupTrait::ReadData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 232 · prototype

```
data_type llvm::InstrProfLookupTrait::ReadData(StringRef K,const unsigned char * D,offset_type N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932478"></a>

## llvm::IndexedInstrProfReader::IndexedInstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 252 · prototype

```
llvm::IndexedInstrProfReader::IndexedInstrProfReader(const IndexedInstrProfReader &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932479"></a>

## llvm::IndexedInstrProfReader::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 253 · prototype

```
IndexedInstrProfReader & llvm::IndexedInstrProfReader::operator =(const IndexedInstrProfReader &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932480"></a>

## llvm::IndexedInstrProfReader::IndexedInstrProfReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 255 · function

```
llvm::IndexedInstrProfReader::IndexedInstrProfReader(std::unique_ptr<MemoryBuffer> DataBuffer)
```

AST · строки 255–256

```
256 Инициализирует — : DataBuffer(std::move(DataBuffer)), Index(nullptr)
256 Пустое тело функции.
```

<a id="sym-1932481"></a>

## llvm::IndexedInstrProfReader::hasFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 259 · prototype

```
bool llvm::IndexedInstrProfReader::hasFormat(const MemoryBuffer & DataBuffer)
```

Комментарий исходника

```
Return true if the given buffer is in an indexed instrprof format.
```

<a id="sym-1932482"></a>

## llvm::IndexedInstrProfReader::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 262 · prototype

```
std::error_code llvm::IndexedInstrProfReader::readHeader()
```

Комментарий исходника

```
Read the file header.
```

<a id="sym-1932483"></a>

## llvm::IndexedInstrProfReader::readNextRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 264 · prototype

```
std::error_code llvm::IndexedInstrProfReader::readNextRecord(InstrProfRecord & Record)
```

Комментарий исходника

```
Read a single record.
```

<a id="sym-1932484"></a>

## llvm::IndexedInstrProfReader::getFunctionCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 267 · prototype

```
std::error_code llvm::IndexedInstrProfReader::getFunctionCounts(StringRef FuncName,uint64_t FuncHash,std::vector<uint64_t> & Counts)
```

Комментарий исходника

```
Fill Counts with the profile data for the given function name.
```

<a id="sym-1932485"></a>

## llvm::IndexedInstrProfReader::getMaximumFunctionCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 270 · function

```
uint64_t llvm::IndexedInstrProfReader::getMaximumFunctionCount()
```

AST · строки 270–270

```
270 Возвращает MaxFunctionCount
```

<a id="sym-1932486"></a>

## llvm::IndexedInstrProfReader::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 274 · prototype

```
ErrorOr<std::unique_ptr<IndexedInstrProfReader>> llvm::IndexedInstrProfReader::create(std::string Path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932487"></a>

## llvm::IndexedInstrProfReader::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfReader.h, строка 277 · prototype

```
ErrorOr<std::unique_ptr<IndexedInstrProfReader>> llvm::IndexedInstrProfReader::create(std::unique_ptr<MemoryBuffer> Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932488"></a>

## llvm::InstrProfWriter::InstrProfWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfWriter.h, строка 37 · function

```
llvm::InstrProfWriter::InstrProfWriter()
```

AST · строки 37–37

```
37 Инициализирует — : MaxFunctionCount(0)
37 Пустое тело функции.
```

<a id="sym-1932489"></a>

## llvm::InstrProfWriter::addFunctionCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfWriter.h, строка 42 · prototype

```
std::error_code llvm::InstrProfWriter::addFunctionCounts(StringRef FunctionName,uint64_t FunctionHash,ArrayRef<uint64_t> Counters)
```

Комментарий исходника

```
Add function counts for the given function. If there are already counts
for this function and the hash and number of counts match, each counter is
summed.
```

<a id="sym-1932490"></a>

## llvm::InstrProfWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfWriter.h, строка 46 · prototype

```
void llvm::InstrProfWriter::write(raw_fd_ostream & OS)
```

Комментарий исходника

```
Write the profile to \c OS
```

<a id="sym-1932491"></a>

## llvm::InstrProfWriter::writeBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfWriter.h, строка 48 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::InstrProfWriter::writeBuffer()
```

Комментарий исходника

```
Write the profile, returning the raw data. For testing.
```

<a id="sym-1932492"></a>

## llvm::InstrProfWriter::writeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/InstrProfWriter.h, строка 51 · prototype

```
std::pair<uint64_t,uint64_t> llvm::InstrProfWriter::writeImpl(raw_ostream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932493"></a>

## llvm::sampleprof_category

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 26 · prototype

```
const std::error_category & llvm::sampleprof_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932494"></a>

## llvm::make_error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 38 · function

```
std::error_code llvm::make_error_code(sampleprof_error E)
```

AST · строки 38–40

```
39 Возвращает std::error_code(static_cast<int>(E), sampleprof_category())
```

<a id="sym-1932495"></a>

## llvm::sampleprof::SPMagic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 53 · function

```
uint64_t llvm::sampleprof::SPMagic()
```

AST · строки 53–58

```
54 Возвращает uint64_t('S') << (64 - 8) | uint64_t('P') << (64 - 16) | uint64_t('R') << (64 - 24) | uint64_t('O') << (64 - 32) | uint64_t('F') << (64 - 40) | uint64_t('4') << (64 - 48) | uint64_t('2') << (64 - 56) | uint64_t(0xff)
```

<a id="sym-1932496"></a>

## llvm::sampleprof::SPVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 60 · function

```
uint64_t llvm::sampleprof::SPVersion()
```

AST · строки 60–60

```
60 Возвращает 100
```

<a id="sym-1932497"></a>

## llvm::sampleprof::LineLocation::LineLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 72 · function

```
llvm::sampleprof::LineLocation::LineLocation(int L,unsigned D)
```

AST · строки 72–72

```
72 Инициализирует — : LineOffset(L), Discriminator(D)
72 Пустое тело функции.
```

<a id="sym-1932498"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 82 · function

```
sampleprof::LineLocation llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 82–85

```
83 Возвращает sampleprof::LineLocation(OffsetInfo::getEmptyKey(), DiscriminatorInfo::getEmptyKey())
```

<a id="sym-1932499"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 86 · function

```
sampleprof::LineLocation llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 86–89

```
87 Возвращает sampleprof::LineLocation(OffsetInfo::getTombstoneKey(), DiscriminatorInfo::getTombstoneKey())
```

<a id="sym-1932500"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 90 · function

```
unsigned llvm::DenseMapInfo::getHashValue(sampleprof::LineLocation Val)
```

AST · строки 90–93

```
91 Возвращает DenseMapInfo<std::pair<int, unsigned>>::getHashValue( std::pair<int, unsigned>(Val.LineOffset, Val.Discriminator))
```

<a id="sym-1932501"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 94 · function

```
bool llvm::DenseMapInfo::isEqual(sampleprof::LineLocation LHS,sampleprof::LineLocation RHS)
```

AST · строки 94–98

```
96 Возвращает LHS.LineOffset == RHS.LineOffset && LHS.Discriminator == RHS.Discriminator
```

<a id="sym-1932502"></a>

## llvm::sampleprof::SampleRecord::SampleRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 117 · function

```
llvm::sampleprof::SampleRecord::SampleRecord()
```

AST · строки 117–117

```
117 Инициализирует — : NumSamples(0), CallTargets()
117 Пустое тело функции.
```

<a id="sym-1932503"></a>

## llvm::sampleprof::SampleRecord::addSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 123 · function

```
void llvm::sampleprof::SampleRecord::addSamples(unsigned S)
```

AST · строки 123–128

```
124 Если (NumSamples <= std::numeric_limits<unsigned>::max() - S)
125   Обновляет NumSamples операцией += с S
126 Иначе
127   Записывает в NumSamples значение std::numeric_limits<unsigned>::max()
```

<a id="sym-1932504"></a>

## llvm::sampleprof::SampleRecord::addCalledTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 134 · function

```
void llvm::sampleprof::SampleRecord::addCalledTarget(StringRef F,unsigned S)
```

AST · строки 134–140

```
135 Объявляет — unsigned &TargetSamples = CallTargets[F];
136 Если (TargetSamples <= std::numeric_limits<unsigned>::max() - S)
137   Обновляет TargetSamples операцией += с S
138 Иначе
139   Записывает в TargetSamples значение std::numeric_limits<unsigned>::max()
```

<a id="sym-1932505"></a>

## llvm::sampleprof::SampleRecord::hasCalls

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 143 · function

```
bool llvm::sampleprof::SampleRecord::hasCalls() const
```

AST · строки 143–143

```
143 Возвращает CallTargets.size() > 0
```

<a id="sym-1932506"></a>

## llvm::sampleprof::SampleRecord::getSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 145 · function

```
unsigned llvm::sampleprof::SampleRecord::getSamples() const
```

AST · строки 145–145

```
145 Возвращает NumSamples
```

<a id="sym-1932507"></a>

## llvm::sampleprof::SampleRecord::getCallTargets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 146 · function

```
const CallTargetMap & llvm::sampleprof::SampleRecord::getCallTargets() const
```

Границы Ctags · строки 146–146

```
146 Возвращает CallTargets
```

<a id="sym-1932508"></a>

## llvm::sampleprof::SampleRecord::merge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 149 · function

```
void llvm::sampleprof::SampleRecord::merge(const SampleRecord & Other)
```

AST · строки 149–153

```
150 Вызывает addSamples(Other.getSamples())
151 Перебор — for (const auto &I : Other.getCallTargets())
152   Вызывает addCalledTarget(I.first(), I.second)
```

<a id="sym-1932509"></a>

## llvm::sampleprof::FunctionSamples::FunctionSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 169 · function

```
llvm::sampleprof::FunctionSamples::FunctionSamples()
```

AST · строки 169–169

```
169 Инициализирует — : TotalSamples(0), TotalHeadSamples(0)
169 Пустое тело функции.
```

<a id="sym-1932510"></a>

## llvm::sampleprof::FunctionSamples::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 170 · prototype

```
void llvm::sampleprof::FunctionSamples::print(raw_ostream & OS=dbgs ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1932511"></a>

## llvm::sampleprof::FunctionSamples::addTotalSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 171 · function

```
void llvm::sampleprof::FunctionSamples::addTotalSamples(unsigned Num)
```

AST · строки 171–171

```
171 Обновляет TotalSamples операцией += с Num
```

<a id="sym-1932512"></a>

## llvm::sampleprof::FunctionSamples::addHeadSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 172 · function

```
void llvm::sampleprof::FunctionSamples::addHeadSamples(unsigned Num)
```

AST · строки 172–172

```
172 Обновляет TotalHeadSamples операцией += с Num
```

<a id="sym-1932513"></a>

## llvm::sampleprof::FunctionSamples::addBodySamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 173 · function

```
void llvm::sampleprof::FunctionSamples::addBodySamples(int LineOffset,unsigned Discriminator,unsigned Num)
```

AST · строки 173–182

```
174 Вызывает assert(LineOffset >= 0)
179 Если (Num == 0)
180   Записывает в Num значение 1
181 Вызывает BodySamples[LineLocation(LineOffset, Discriminator)].addSamples(Num)
```

<a id="sym-1932514"></a>

## llvm::sampleprof::FunctionSamples::addCalledTargetSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 183 · function

```
void llvm::sampleprof::FunctionSamples::addCalledTargetSamples(int LineOffset,unsigned Discriminator,std::string FName,unsigned Num)
```

AST · строки 183–188

```
185 Вызывает assert(LineOffset >= 0)
186 Вызывает BodySamples[LineLocation(LineOffset, Discriminator)].addCalledTarget(FName, Num)
```

<a id="sym-1932515"></a>

## llvm::sampleprof::FunctionSamples::sampleRecordAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 192 · function

```
SampleRecord & llvm::sampleprof::FunctionSamples::sampleRecordAt(const LineLocation & Loc)
```

Возвращает результат индексирования BodySamples значением Loc. Проверка допустимости индекса внутри оператора [] зависит от типа BodySamples.

Границы Ctags · строки 192–194

```
193 Возвращает BodySamples[Loc]
```

<a id="sym-1932516"></a>

## llvm::sampleprof::FunctionSamples::samplesAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 198 · function

```
unsigned llvm::sampleprof::FunctionSamples::samplesAt(int LineOffset,unsigned Discriminator)
```

AST · строки 198–200

```
199 Возвращает sampleRecordAt(LineLocation(LineOffset, Discriminator)).getSamples()
```

<a id="sym-1932517"></a>

## llvm::sampleprof::FunctionSamples::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 202 · function

```
bool llvm::sampleprof::FunctionSamples::empty() const
```

Возвращает результат BodySamples.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает BodySamples.empty()
```

<a id="sym-1932518"></a>

## llvm::sampleprof::FunctionSamples::getTotalSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 205 · function

```
unsigned llvm::sampleprof::FunctionSamples::getTotalSamples() const
```

AST · строки 205–205

```
205 Возвращает TotalSamples
```

<a id="sym-1932519"></a>

## llvm::sampleprof::FunctionSamples::getHeadSamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 209 · function

```
unsigned llvm::sampleprof::FunctionSamples::getHeadSamples() const
```

AST · строки 209–209

```
209 Возвращает TotalHeadSamples
```

<a id="sym-1932520"></a>

## llvm::sampleprof::FunctionSamples::getBodySamples

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 212 · function

```
const BodySampleMap & llvm::sampleprof::FunctionSamples::getBodySamples() const
```

Границы Ctags · строки 212–212

```
212 Возвращает BodySamples
```

<a id="sym-1932521"></a>

## llvm::sampleprof::FunctionSamples::merge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProf.h, строка 215 · function

```
void llvm::sampleprof::FunctionSamples::merge(const FunctionSamples & Other)
```

AST · строки 215–223

```
216 Вызывает addTotalSamples(Other.getTotalSamples())
217 Вызывает addHeadSamples(Other.getHeadSamples())
218 Перебор — for (const auto &I : Other.getBodySamples())
219   Объявляет — const LineLocation &Loc = I.first;
220   Объявляет — const SampleRecord &Rec = I.second;
221   Вызывает sampleRecordAt(Loc).merge(Rec)
```

<a id="sym-1932522"></a>

## llvm::sampleprof::SampleProfileReader::SampleProfileReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 63 · function

```
llvm::sampleprof::SampleProfileReader::SampleProfileReader(std::unique_ptr<MemoryBuffer> B,LLVMContext & C)
```

AST · строки 63–64

```
64 Инициализирует — : Profiles(0), Ctx(C), Buffer(std::move(B))
64 Пустое тело функции.
```

<a id="sym-1932523"></a>

## llvm::sampleprof::SampleProfileReader::~SampleProfileReader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 66 · function

```
llvm::sampleprof::SampleProfileReader::~SampleProfileReader()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1932524"></a>

## llvm::sampleprof::SampleProfileReader::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 69 · prototype

```
std::error_code llvm::sampleprof::SampleProfileReader::readHeader()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932525"></a>

## llvm::sampleprof::SampleProfileReader::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 72 · prototype

```
std::error_code llvm::sampleprof::SampleProfileReader::read()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932526"></a>

## llvm::sampleprof::SampleProfileReader::dumpFunctionProfile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 75 · prototype

```
void llvm::sampleprof::SampleProfileReader::dumpFunctionProfile(StringRef FName,raw_ostream & OS=dbgs ())
```

Комментарий исходника

```
\brief Print the profile for \p FName on stream \p OS.
```

<a id="sym-1932527"></a>

## llvm::sampleprof::SampleProfileReader::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 78 · prototype

```
void llvm::sampleprof::SampleProfileReader::dump(raw_ostream & OS=dbgs ())
```

Комментарий исходника

```
\brief Print all the profiles on stream \p OS.
```

<a id="sym-1932528"></a>

## llvm::sampleprof::SampleProfileReader::getSamplesFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 81 · function

```
FunctionSamples * llvm::sampleprof::SampleProfileReader::getSamplesFor(const Function & F)
```

AST · строки 81–83

```
82 Возвращает &Profiles[F.getName()]
```

<a id="sym-1932529"></a>

## llvm::sampleprof::SampleProfileReader::getProfiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 86 · function

```
StringMap<FunctionSamples> & llvm::sampleprof::SampleProfileReader::getProfiles()
```

Границы Ctags · строки 86–86

```
86 Возвращает Profiles
```

<a id="sym-1932530"></a>

## llvm::sampleprof::SampleProfileReader::reportParseError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 89 · function

```
void llvm::sampleprof::SampleProfileReader::reportParseError(int64_t LineNumber,Twine Msg) const
```

AST · строки 89–92

```
90 Вызывает Ctx.diagnose(DiagnosticInfoSampleProfile(Buffer->getBufferIdentifier(), LineNumber, Msg))
```

<a id="sym-1932531"></a>

## llvm::sampleprof::SampleProfileReader::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 96 · prototype

```
ErrorOr<std::unique_ptr<SampleProfileReader>> llvm::sampleprof::SampleProfileReader::create(StringRef Filename,LLVMContext & C)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932532"></a>

## llvm::sampleprof::SampleProfileReaderText::SampleProfileReaderText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 115 · function

```
llvm::sampleprof::SampleProfileReaderText::SampleProfileReaderText(std::unique_ptr<MemoryBuffer> B,LLVMContext & C)
```

AST · строки 115–116

```
116 Инициализирует — : SampleProfileReader(std::move(B), C)
116 Пустое тело функции.
```

<a id="sym-1932533"></a>

## llvm::sampleprof::SampleProfileReaderText::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 119 · function

```
std::error_code llvm::sampleprof::SampleProfileReaderText::readHeader()
```

AST · строки 119–119

```
119 Возвращает sampleprof_error::success
```

<a id="sym-1932534"></a>

## llvm::sampleprof::SampleProfileReaderText::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 122 · prototype

```
std::error_code llvm::sampleprof::SampleProfileReaderText::read()
```

Комментарий исходника

```
\brief Read sample profiles from the associated file.
```

<a id="sym-1932535"></a>

## llvm::sampleprof::SampleProfileReaderBinary::SampleProfileReaderBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 127 · function

```
llvm::sampleprof::SampleProfileReaderBinary::SampleProfileReaderBinary(std::unique_ptr<MemoryBuffer> B,LLVMContext & C)
```

AST · строки 127–128

```
128 Инициализирует — : SampleProfileReader(std::move(B), C), Data(nullptr), End(nullptr)
128 Пустое тело функции.
```

<a id="sym-1932536"></a>

## llvm::sampleprof::SampleProfileReaderBinary::readHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 131 · prototype

```
std::error_code llvm::sampleprof::SampleProfileReaderBinary::readHeader()
```

Комментарий исходника

```
\brief Read and validate the file header.
```

<a id="sym-1932537"></a>

## llvm::sampleprof::SampleProfileReaderBinary::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 134 · prototype

```
std::error_code llvm::sampleprof::SampleProfileReaderBinary::read()
```

Комментарий исходника

```
\brief Read sample profiles from the associated file.
```

<a id="sym-1932538"></a>

## llvm::sampleprof::SampleProfileReaderBinary::hasFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 137 · prototype

```
bool llvm::sampleprof::SampleProfileReaderBinary::hasFormat(const MemoryBuffer & Buffer)
```

Комментарий исходника

```
\brief Return true if \p Buffer is in the format supported by this class.
```

<a id="sym-1932539"></a>

## llvm::sampleprof::SampleProfileReaderBinary::readNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 146 · prototype

```
ErrorOr<T> llvm::sampleprof::SampleProfileReaderBinary::readNumber()
```

Комментарий исходника

```
\brief Read a numeric value of type T from the profile.

If an error occurs during decoding, a diagnostic message is emitted and
EC is set.

\returns the read value.
```

<a id="sym-1932540"></a>

## llvm::sampleprof::SampleProfileReaderBinary::readString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 154 · prototype

```
ErrorOr<StringRef> llvm::sampleprof::SampleProfileReaderBinary::readString()
```

Комментарий исходника

```
\brief Read a string from the profile.

If an error occurs during decoding, a diagnostic message is emitted and
EC is set.

\returns the read value.
```

<a id="sym-1932541"></a>

## llvm::sampleprof::SampleProfileReaderBinary::at_eof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfReader.h, строка 157 · function

```
bool llvm::sampleprof::SampleProfileReaderBinary::at_eof() const
```

Результат определяет оператор >= для левого операнда Data и правого операнда End.

AST · строки 157–157

```
157 Возвращает Data >= End
```

<a id="sym-1932542"></a>

## llvm::sampleprof::SampleProfileWriter::SampleProfileWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 33 · function

```
llvm::sampleprof::SampleProfileWriter::SampleProfileWriter(StringRef Filename,std::error_code & EC,sys::fs::OpenFlags Flags)
```

AST · строки 33–35

```
35 Инициализирует — : OS(Filename, EC, Flags)
35 Пустое тело функции.
```

<a id="sym-1932543"></a>

## llvm::sampleprof::SampleProfileWriter::~SampleProfileWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 36 · function

```
llvm::sampleprof::SampleProfileWriter::~SampleProfileWriter()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1932544"></a>

## llvm::sampleprof::SampleProfileWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 41 · prototype

```
bool llvm::sampleprof::SampleProfileWriter::write(StringRef FName,const FunctionSamples & S)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932545"></a>

## llvm::sampleprof::SampleProfileWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 44 · function

```
bool llvm::sampleprof::SampleProfileWriter::write(const Function & F,const FunctionSamples & S)
```

AST · строки 44–46

```
45 Возвращает write(F.getName(), S)
```

<a id="sym-1932546"></a>

## llvm::sampleprof::SampleProfileWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 51 · function

```
bool llvm::sampleprof::SampleProfileWriter::write(const Module & M,StringMap<FunctionSamples> & P)
```

AST · строки 51–58

```
52 Перебор — for (const auto &F : M)
53   Объявляет — StringRef Name = F.getName();
54   Если (!write(Name, P[Name]))
55     Возвращает false
57 Возвращает true
```

<a id="sym-1932547"></a>

## llvm::sampleprof::SampleProfileWriter::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 63 · function

```
bool llvm::sampleprof::SampleProfileWriter::write(StringMap<FunctionSamples> & ProfileMap)
```

AST · строки 63–71

```
64 Перебор — for (auto &I : ProfileMap)
65   Объявляет — StringRef FName = I.first();
66   Объявляет — FunctionSamples &Profile = I.second;
67   Если (!write(FName, Profile))
68     Возвращает false
70 Возвращает true
```

<a id="sym-1932548"></a>

## llvm::sampleprof::SampleProfileWriter::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 76 · prototype

```
ErrorOr<std::unique_ptr<SampleProfileWriter>> llvm::sampleprof::SampleProfileWriter::create(StringRef Filename,SampleProfileFormat Format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932549"></a>

## llvm::sampleprof::SampleProfileWriterText::SampleProfileWriterText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 86 · function

```
llvm::sampleprof::SampleProfileWriterText::SampleProfileWriterText(StringRef F,std::error_code & EC)
```

AST · строки 86–87

```
87 Инициализирует — : SampleProfileWriter(F, EC, sys::fs::F_Text)
87 Пустое тело функции.
```

<a id="sym-1932550"></a>

## llvm::sampleprof::SampleProfileWriterText::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 89 · prototype

```
bool llvm::sampleprof::SampleProfileWriterText::write(StringRef FName,const FunctionSamples & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932551"></a>

## llvm::sampleprof::SampleProfileWriterText::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 90 · function

```
bool llvm::sampleprof::SampleProfileWriterText::write(const Module & M,StringMap<FunctionSamples> & P)
```

Возвращает результат SampleProfileWriter::write с аргументами M, P. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает SampleProfileWriter::write(M, P)
```

<a id="sym-1932552"></a>

## llvm::sampleprof::SampleProfileWriterBinary::SampleProfileWriterBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 98 · prototype

```
llvm::sampleprof::SampleProfileWriterBinary::SampleProfileWriterBinary(StringRef F,std::error_code & EC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932553"></a>

## llvm::sampleprof::SampleProfileWriterBinary::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 100 · prototype

```
bool llvm::sampleprof::SampleProfileWriterBinary::write(StringRef F,const FunctionSamples & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932554"></a>

## llvm::sampleprof::SampleProfileWriterBinary::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ProfileData/SampleProfWriter.h, строка 101 · function

```
bool llvm::sampleprof::SampleProfileWriterBinary::write(const Module & M,StringMap<FunctionSamples> & P)
```

Возвращает результат SampleProfileWriter::write с аргументами M, P. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает SampleProfileWriter::write(M, P)
```

<a id="sym-1932555"></a>

## llvm::ARMBuildAttrs::AttrTypeAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMBuildAttributes.h, строка 84 · prototype

```
StringRef llvm::ARMBuildAttrs::AttrTypeAsString(unsigned Attr,bool HasTagPrefix=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932556"></a>

## llvm::ARMBuildAttrs::AttrTypeAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMBuildAttributes.h, строка 85 · prototype

```
StringRef llvm::ARMBuildAttrs::AttrTypeAsString(AttrType Attr,bool HasTagPrefix=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932557"></a>

## llvm::ARMBuildAttrs::AttrTypeFromString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMBuildAttributes.h, строка 86 · prototype

```
int llvm::ARMBuildAttrs::AttrTypeFromString(StringRef Tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932558"></a>

## llvm::ARM::WinEH::RuntimeFunction::RuntimeFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 106 · function

```
llvm::ARM::WinEH::RuntimeFunction::RuntimeFunction(const support::ulittle32_t * Data)
```

AST · строки 106–107

```
107 Инициализирует — : BeginAddress(Data[0]), UnwindData(Data[1])
107 Пустое тело функции.
```

<a id="sym-1932559"></a>

## llvm::ARM::WinEH::RuntimeFunction::RuntimeFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 109 · function

```
llvm::ARM::WinEH::RuntimeFunction::RuntimeFunction(const support::ulittle32_t BeginAddress,const support::ulittle32_t UnwindData)
```

AST · строки 109–111

```
111 Инициализирует — : BeginAddress(BeginAddress), UnwindData(UnwindData)
111 Пустое тело функции.
```

<a id="sym-1932560"></a>

## llvm::ARM::WinEH::RuntimeFunction::Flag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 113 · function

```
RuntimeFunctionFlag llvm::ARM::WinEH::RuntimeFunction::Flag() const
```

Возвращает результат RuntimeFunctionFlag с аргументами UnwindData & 0x3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает RuntimeFunctionFlag(UnwindData & 0x3)
```

<a id="sym-1932561"></a>

## llvm::ARM::WinEH::RuntimeFunction::ExceptionInformationRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 117 · function

```
uint32_t llvm::ARM::WinEH::RuntimeFunction::ExceptionInformationRVA() const
```

AST · строки 117–121

```
118 Вызывает assert(Flag() == RuntimeFunctionFlag::RFF_Unpacked && "unpacked form required for this operation")
120 Возвращает (UnwindData & ~0x3)
```

<a id="sym-1932562"></a>

## llvm::ARM::WinEH::RuntimeFunction::PackedUnwindData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 123 · function

```
uint32_t llvm::ARM::WinEH::RuntimeFunction::PackedUnwindData() const
```

AST · строки 123–128

```
124 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
127 Возвращает (UnwindData & ~0x3)
```

<a id="sym-1932563"></a>

## llvm::ARM::WinEH::RuntimeFunction::FunctionLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 129 · function

```
uint32_t llvm::ARM::WinEH::RuntimeFunction::FunctionLength() const
```

AST · строки 129–134

```
130 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
133 Возвращает (((UnwindData & 0x00001ffc) >> 2) << 1)
```

<a id="sym-1932564"></a>

## llvm::ARM::WinEH::RuntimeFunction::Ret

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 135 · function

```
ReturnType llvm::ARM::WinEH::RuntimeFunction::Ret() const
```

AST · строки 135–141

```
136 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
139 Вызывает assert(((UnwindData & 0x00006000) || L()) && "L must be set to 1")
140 Возвращает ReturnType((UnwindData & 0x00006000) >> 13)
```

<a id="sym-1932565"></a>

## llvm::ARM::WinEH::RuntimeFunction::H

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 142 · function

```
bool llvm::ARM::WinEH::RuntimeFunction::H() const
```

AST · строки 142–147

```
143 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
146 Возвращает ((UnwindData & 0x00008000) >> 15)
```

<a id="sym-1932566"></a>

## llvm::ARM::WinEH::RuntimeFunction::Reg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 148 · function

```
uint8_t llvm::ARM::WinEH::RuntimeFunction::Reg() const
```

AST · строки 148–153

```
149 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
152 Возвращает ((UnwindData & 0x00070000) >> 16)
```

<a id="sym-1932567"></a>

## llvm::ARM::WinEH::RuntimeFunction::R

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 154 · function

```
bool llvm::ARM::WinEH::RuntimeFunction::R() const
```

AST · строки 154–159

```
155 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
158 Возвращает ((UnwindData & 0x00080000) >> 19)
```

<a id="sym-1932568"></a>

## llvm::ARM::WinEH::RuntimeFunction::L

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 160 · function

```
bool llvm::ARM::WinEH::RuntimeFunction::L() const
```

AST · строки 160–165

```
161 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
164 Возвращает ((UnwindData & 0x00100000) >> 20)
```

<a id="sym-1932569"></a>

## llvm::ARM::WinEH::RuntimeFunction::C

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 166 · function

```
bool llvm::ARM::WinEH::RuntimeFunction::C() const
```

AST · строки 166–175

```
167 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
170 Вызывает assert(((~UnwindData & 0x00200000) || L()) && "L flag must be set, chaining requires r11 and LR")
172 Вызывает assert(((~UnwindData & 0x00200000) || (Reg() < 7) || R()) && "r11 must not be included in Reg; C implies r11")
174 Возвращает ((UnwindData & 0x00200000) >> 21)
```

<a id="sym-1932570"></a>

## llvm::ARM::WinEH::RuntimeFunction::StackAdjust

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 176 · function

```
uint16_t llvm::ARM::WinEH::RuntimeFunction::StackAdjust() const
```

AST · строки 176–181

```
177 Вызывает assert((Flag() == RuntimeFunctionFlag::RFF_Packed || Flag() == RuntimeFunctionFlag::RFF_PackedFragment) && "packed form required for this operation")
180 Возвращает ((UnwindData & 0xffc00000) >> 22)
```

<a id="sym-1932571"></a>

## llvm::ARM::WinEH::PrologueFolding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 186 · function

```
bool llvm::ARM::WinEH::PrologueFolding(const RuntimeFunction & RF)
```

AST · строки 186–188

```
187 Возвращает RF.StackAdjust() >= 0x3f4 && (RF.StackAdjust() & 0x4)
```

<a id="sym-1932572"></a>

## llvm::ARM::WinEH::EpilogueFolding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 191 · function

```
bool llvm::ARM::WinEH::EpilogueFolding(const RuntimeFunction & RF)
```

AST · строки 191–193

```
192 Возвращает RF.StackAdjust() >= 0x3f4 && (RF.StackAdjust() & 0x8)
```

<a id="sym-1932573"></a>

## llvm::ARM::WinEH::StackAdjustment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 197 · function

```
uint16_t llvm::ARM::WinEH::StackAdjustment(const RuntimeFunction & RF)
```

AST · строки 197–202

```
198 Объявляет — uint16_t Adjustment = RF.StackAdjust();
199 Если (Adjustment >= 0x3f4)
200   Возвращает (Adjustment & 0x3) ? ((Adjustment & 0x3) << 2) - 1 : 0
201 Возвращает Adjustment
```

<a id="sym-1932574"></a>

## llvm::ARM::WinEH::SavedRegisterMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 206 · prototype

```
std::pair<uint16_t,uint32_t> llvm::ARM::WinEH::SavedRegisterMask(const RuntimeFunction & RF)
```

Комментарий исходника

```
SavedRegisterMask - Utility function to calculate the set of saved general
purpose (r0-r15) and VFP (d0-d31) registers.
```

<a id="sym-1932575"></a>

## llvm::ARM::WinEH::EpilogueScope::EpilogueScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 295 · function

```
llvm::ARM::WinEH::EpilogueScope::EpilogueScope(const support::ulittle32_t Data)
```

AST · строки 295–295

```
295 Инициализирует — : ES(Data)
295 Пустое тело функции.
```

<a id="sym-1932576"></a>

## llvm::ARM::WinEH::EpilogueScope::EpilogueStartOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 296 · function

```
uint32_t llvm::ARM::WinEH::EpilogueScope::EpilogueStartOffset() const
```

AST · строки 296–298

```
297 Возвращает (ES & 0x0003ffff)
```

<a id="sym-1932577"></a>

## llvm::ARM::WinEH::EpilogueScope::Res

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 299 · function

```
uint8_t llvm::ARM::WinEH::EpilogueScope::Res() const
```

AST · строки 299–301

```
300 Возвращает ((ES & 0x000c0000) >> 18)
```

<a id="sym-1932578"></a>

## llvm::ARM::WinEH::EpilogueScope::Condition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 302 · function

```
uint8_t llvm::ARM::WinEH::EpilogueScope::Condition() const
```

AST · строки 302–304

```
303 Возвращает ((ES & 0x00f00000) >> 20)
```

<a id="sym-1932579"></a>

## llvm::ARM::WinEH::EpilogueScope::EpilogueStartIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 305 · function

```
uint8_t llvm::ARM::WinEH::EpilogueScope::EpilogueStartIndex() const
```

AST · строки 305–307

```
306 Возвращает ((ES & 0xff000000) >> 24)
```

<a id="sym-1932580"></a>

## llvm::ARM::WinEH::HeaderWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 311 · prototype

```
size_t llvm::ARM::WinEH::HeaderWords(const ExceptionDataRecord & XR)
```

[Разбор связанной реализации](symbols-1933.md#sym-1932593)

<a id="sym-1932581"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::ExceptionDataRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 316 · function

```
llvm::ARM::WinEH::ExceptionDataRecord::ExceptionDataRecord(const support::ulittle32_t * Data)
```

AST · строки 316–316

```
316 Инициализирует — : Data(Data)
316 Пустое тело функции.
```

<a id="sym-1932582"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::FunctionLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 318 · function

```
uint32_t llvm::ARM::WinEH::ExceptionDataRecord::FunctionLength() const
```

AST · строки 318–320

```
319 Возвращает (Data[0] & 0x0003ffff)
```

<a id="sym-1932583"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::Vers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 322 · function

```
uint8_t llvm::ARM::WinEH::ExceptionDataRecord::Vers() const
```

AST · строки 322–324

```
323 Возвращает (Data[0] & 0x000C0000) >> 18
```

<a id="sym-1932584"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::X

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 326 · function

```
bool llvm::ARM::WinEH::ExceptionDataRecord::X() const
```

AST · строки 326–328

```
327 Возвращает ((Data[0] & 0x00100000) >> 20)
```

<a id="sym-1932585"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::E

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 330 · function

```
bool llvm::ARM::WinEH::ExceptionDataRecord::E() const
```

AST · строки 330–332

```
331 Возвращает ((Data[0] & 0x00200000) >> 21)
```

<a id="sym-1932586"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::F

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 334 · function

```
bool llvm::ARM::WinEH::ExceptionDataRecord::F() const
```

AST · строки 334–336

```
335 Возвращает ((Data[0] & 0x00400000) >> 22)
```

<a id="sym-1932587"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::EpilogueCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 338 · function

```
uint8_t llvm::ARM::WinEH::ExceptionDataRecord::EpilogueCount() const
```

AST · строки 338–342

```
339 Если (HeaderWords(*this) == 1)
340   Возвращает (Data[0] & 0x0f800000) >> 23
341 Возвращает Data[1] & 0x0000ffff
```

<a id="sym-1932588"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::CodeWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 344 · function

```
uint8_t llvm::ARM::WinEH::ExceptionDataRecord::CodeWords() const
```

AST · строки 344–348

```
345 Если (HeaderWords(*this) == 1)
346   Возвращает (Data[0] & 0xf0000000) >> 28
347 Возвращает (Data[1] & 0x00ff0000) >> 16
```

<a id="sym-1932589"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::EpilogueScopes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 350 · function

```
ArrayRef<support::ulittle32_t> llvm::ARM::WinEH::ExceptionDataRecord::EpilogueScopes() const
```

AST · строки 350–354

```
351 Вызывает assert(E() == 0 && "epilogue scopes are only present when the E bit is 0")
352 Объявляет — size_t Offset = HeaderWords(*this);
353 Возвращает makeArrayRef(&Data[Offset], EpilogueCount())
```

<a id="sym-1932590"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::UnwindByteCode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 356 · function

```
ArrayRef<uint8_t> llvm::ARM::WinEH::ExceptionDataRecord::UnwindByteCode() const
```

AST · строки 356–362

```
357 Объявляет — const size_t Offset = HeaderWords(*this) + (E() ? 0 : EpilogueCount());
359 Объявляет — const uint8_t *ByteCode = reinterpret_cast<const uint8_t *>(&Data[Offset]);
361 Возвращает makeArrayRef(ByteCode, CodeWords() * sizeof(uint32_t))
```

<a id="sym-1932591"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::ExceptionHandlerRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 364 · function

```
uint32_t llvm::ARM::WinEH::ExceptionDataRecord::ExceptionHandlerRVA() const
```

AST · строки 364–367

```
365 Вызывает assert(X() && "Exception Handler RVA is only valid if the X bit is set")
366 Возвращает Data[HeaderWords(*this) + EpilogueCount() + CodeWords()]
```

<a id="sym-1932592"></a>

## llvm::ARM::WinEH::ExceptionDataRecord::ExceptionHandlerParameter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 369 · function

```
uint32_t llvm::ARM::WinEH::ExceptionDataRecord::ExceptionHandlerParameter() const
```

AST · строки 369–372

```
370 Вызывает assert(X() && "Exception Handler RVA is only valid if the X bit is set")
371 Возвращает Data[HeaderWords(*this) + EpilogueCount() + CodeWords() + 1]
```

<a id="sym-1932593"></a>

## llvm::ARM::WinEH::HeaderWords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ARMWinEH.h, строка 375 · function

```
size_t llvm::ARM::WinEH::HeaderWords(const ExceptionDataRecord & XR)
```

AST · строки 375–377

```
376 Возвращает (XR.Data[0] & 0xff800000) ? 1 : 2
```

<a id="sym-1932594"></a>

## llvm::AlignmentCalcImpl::AlignmentCalcImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/AlignOf.h, строка 35 · function

```
llvm::AlignmentCalcImpl::AlignmentCalcImpl()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1932595"></a>

## llvm::alignOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/AlignOf.h, строка 79 · function

```
unsigned llvm::alignOf()
```

AST · строки 79–79

```
79 Возвращает AlignOf<T>::Alignment
```

<a id="sym-1932596"></a>

## llvm::detail::AlignerImpl::AlignerImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/AlignOf.h, строка 199 · prototype

```
llvm::detail::AlignerImpl::AlignerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932597"></a>

## llvm::AllocatorBase::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 46 · function

```
void * llvm::AllocatorBase::Allocate(size_t Size,size_t Alignment)
```

AST с фрагментами · строки 46–56

```
47 Ветка препроцессора — #ifdef __clang__
48   Операция — static_assert(static_cast<void *(AllocatorBase::*)(size_t, size_t)>( &AllocatorBase::Allocate) != static_cast<void *(DerivedT::*)(size_t, size_t)>( &DerivedT::Allocate), "Class derives from AllocatorBase without implementing the " "core Allocate(size_t, size_t) overload!");
55 Возвращает static_cast<DerivedT *>(this)->Allocate(Size, Alignment)
```

<a id="sym-1932598"></a>

## llvm::AllocatorBase::Deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 60 · function

```
void llvm::AllocatorBase::Deallocate(const void * Ptr,size_t Size)
```

AST с фрагментами · строки 60–70

```
61 Ветка препроцессора — #ifdef __clang__
62   Операция — static_assert(static_cast<void (AllocatorBase::*)(const void *, size_t)>( &AllocatorBase::Deallocate) != static_cast<void (DerivedT::*)(const void *, size_t)>( &DerivedT::Deallocate), "Class derives from AllocatorBase without implementing the " "core Deallocate(void *) overload!");
69 Возвращает static_cast<DerivedT *>(this)->Deallocate(Ptr, Size)
```

<a id="sym-1932599"></a>

## llvm::AllocatorBase::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 76 · function

```
T * llvm::AllocatorBase::Allocate(size_t Num=1)
```

AST · строки 76–78

```
77 Возвращает static_cast<T *>(Allocate(Num * sizeof(T), AlignOf<T>::Alignment))
```

<a id="sym-1932600"></a>

## llvm::AllocatorBase::Deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 84 · function

```
std::enable_if<!std::is_same<typename std::remove_cv<T>::type,void>::value,void>::type llvm::AllocatorBase::Deallocate(T * Ptr,size_t Num=1)
```

AST · строки 84–86

```
85 Вызывает Deallocate(static_cast<const void *>(Ptr), Num * sizeof(T))
```

<a id="sym-1932601"></a>

## llvm::MallocAllocator::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 91 · function

```
void llvm::MallocAllocator::Reset()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1932602"></a>

## llvm::MallocAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 93 · function

```
LLVM_ATTRIBUTE_RETURNS_NONNULL void * llvm::MallocAllocator::Allocate(size_t Size,size_t)
```

AST · строки 93–96

```
95 Возвращает ::operator new(Size)
```

<a id="sym-1932603"></a>

## llvm::MallocAllocator::Deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 101 · function

```
void llvm::MallocAllocator::Deallocate(const void * Ptr,size_t)
```

AST · строки 101–103

```
102 Вызывает ::operator delete(const_cast<void*>(Ptr))
```

<a id="sym-1932604"></a>

## llvm::MallocAllocator::PrintStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 108 · function

```
void llvm::MallocAllocator::PrintStats() const
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1932605"></a>

## llvm::detail::printBumpPtrAllocatorStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 115 · prototype

```
void llvm::detail::printBumpPtrAllocatorStats(unsigned NumSlabs,size_t BytesAllocated,size_t TotalMemory)
```

Комментарий исходника

```
We call out to an external function to actually print the message as the
printing code uses Allocator.h in its implementation.
```

<a id="sym-1932606"></a>

## llvm::BumpPtrAllocatorImpl::BumpPtrAllocatorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 144 · function

```
llvm::BumpPtrAllocatorImpl::BumpPtrAllocatorImpl()
```

AST · строки 144–145

```
145 Инициализирует — : CurPtr(nullptr), End(nullptr), BytesAllocated(0), Allocator()
145 Пустое тело функции.
```

<a id="sym-1932607"></a>

## llvm::BumpPtrAllocatorImpl::BumpPtrAllocatorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 147 · function

```
llvm::BumpPtrAllocatorImpl::BumpPtrAllocatorImpl(T && Allocator)
```

AST · строки 147–149

```
148 Инициализирует — : CurPtr(nullptr), End(nullptr), BytesAllocated(0), Allocator(std::forward<T &&>(Allocator))
149 Пустое тело функции.
```

<a id="sym-1932608"></a>

## llvm::BumpPtrAllocatorImpl::BumpPtrAllocatorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 153 · function

```
llvm::BumpPtrAllocatorImpl::BumpPtrAllocatorImpl(BumpPtrAllocatorImpl && Old)
```

AST · строки 153–162

```
154 Инициализирует — : CurPtr(Old.CurPtr), End(Old.End), Slabs(std::move(Old.Slabs)), CustomSizedSlabs(std::move(Old.CustomSizedSlabs)), BytesAllocated(Old.BytesAllocated), Allocator(std::move(Old.Allocator))
158 Записывает в Old.CurPtr значение Old.End = nullptr
159 Записывает в Old.BytesAllocated значение 0
160 Вызывает Old.Slabs.clear()
161 Вызывает Old.CustomSizedSlabs.clear()
```

<a id="sym-1932609"></a>

## llvm::BumpPtrAllocatorImpl::~BumpPtrAllocatorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 164 · function

```
llvm::BumpPtrAllocatorImpl::~BumpPtrAllocatorImpl()
```

AST · строки 164–167

```
165 Вызывает DeallocateSlabs(Slabs.begin(), Slabs.end())
166 Вызывает DeallocateCustomSizedSlabs()
```

<a id="sym-1932610"></a>

## llvm::BumpPtrAllocatorImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 169 · function

```
BumpPtrAllocatorImpl & llvm::BumpPtrAllocatorImpl::operator =(BumpPtrAllocatorImpl && RHS)
```

Границы Ctags · строки 169–185

```
170 Вызывает DeallocateSlabs(Slabs.begin(), Slabs.end())
171 Вызывает DeallocateCustomSizedSlabs()
173 Записывает в CurPtr значение RHS.CurPtr
174 Записывает в End значение RHS.End
175 Записывает в BytesAllocated значение RHS.BytesAllocated
176 Записывает в Slabs значение std::move(RHS.Slabs)
177 Записывает в CustomSizedSlabs значение std::move(RHS.CustomSizedSlabs)
178 Записывает в Allocator значение std::move(RHS.Allocator)
180 Записывает в RHS.CurPtr значение RHS.End = nullptr
181 Записывает в RHS.BytesAllocated значение 0
182 Вызывает RHS.Slabs.clear()
183 Вызывает RHS.CustomSizedSlabs.clear()
184 Возвращает *this
```

<a id="sym-1932611"></a>

## llvm::BumpPtrAllocatorImpl::Reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 189 · function

```
void llvm::BumpPtrAllocatorImpl::Reset()
```

AST · строки 189–204

```
190 Вызывает DeallocateCustomSizedSlabs()
191 Вызывает CustomSizedSlabs.clear()
193 Если (Slabs.empty())
194   Завершает вызов без значения
197 Записывает в BytesAllocated значение 0
198 Записывает в CurPtr значение (char *)Slabs.front()
199 Записывает в End значение CurPtr + SlabSize
202 Вызывает DeallocateSlabs(std::next(Slabs.begin()), Slabs.end())
203 Вызывает Slabs.erase(std::next(Slabs.begin()), Slabs.end())
```

<a id="sym-1932612"></a>

## llvm::BumpPtrAllocatorImpl::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 208 · function

```
LLVM_ATTRIBUTE_RETURNS_NONNULL LLVM_ATTRIBUTE_RETURNS_NOALIAS void * llvm::BumpPtrAllocatorImpl::Allocate(size_t Size,size_t Alignment)
```

AST · строки 208–250

```
209 Вызывает assert(Alignment > 0 && "0-byte alignnment is not allowed. Use 1 instead.")
212 Обновляет BytesAllocated операцией += с Size
214 Объявляет — size_t Adjustment = alignmentAdjustment(CurPtr, Alignment);
215 Вызывает assert(Adjustment + Size >= Size && "Adjustment + Size must not overflow")
218 Если (Adjustment + Size <= size_t(End - CurPtr))
219   Объявляет — char *AlignedPtr = CurPtr + Adjustment;
220   Записывает в CurPtr значение AlignedPtr + Size
224   Вызывает __msan_allocated_memory(AlignedPtr, Size)
225   Возвращает AlignedPtr
229 Объявляет — size_t PaddedSize = Size + Alignment - 1;
230 Если (PaddedSize > SizeThreshold)
231   Объявляет — void *NewSlab = Allocator.Allocate(PaddedSize, 0);
232   Вызывает CustomSizedSlabs.push_back(std::make_pair(NewSlab, PaddedSize))
234   Объявляет — uintptr_t AlignedAddr = alignAddr(NewSlab, Alignment);
235   Вызывает assert(AlignedAddr + Size <= (uintptr_t)NewSlab + PaddedSize)
236   Объявляет — char *AlignedPtr = (char*)AlignedAddr;
237   Вызывает __msan_allocated_memory(AlignedPtr, Size)
238   Возвращает AlignedPtr
242 Вызывает StartNewSlab()
243 Объявляет — uintptr_t AlignedAddr = alignAddr(CurPtr, Alignment);
244 Вызывает assert(AlignedAddr + Size <= (uintptr_t)End && "Unable to allocate memory!")
246 Объявляет — char *AlignedPtr = (char*)AlignedAddr;
247 Записывает в CurPtr значение AlignedPtr + Size
248 Вызывает __msan_allocated_memory(AlignedPtr, Size)
249 Возвращает AlignedPtr
```

<a id="sym-1932613"></a>

## llvm::BumpPtrAllocatorImpl::Deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 255 · function

```
void llvm::BumpPtrAllocatorImpl::Deallocate(const void *,size_t)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1932614"></a>

## llvm::BumpPtrAllocatorImpl::GetNumSlabs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 260 · function

```
size_t llvm::BumpPtrAllocatorImpl::GetNumSlabs() const
```

AST · строки 260–260

```
260 Возвращает Slabs.size() + CustomSizedSlabs.size()
```

<a id="sym-1932615"></a>

## llvm::BumpPtrAllocatorImpl::getTotalMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 262 · function

```
size_t llvm::BumpPtrAllocatorImpl::getTotalMemory() const
```

AST · строки 262–269

```
263 Объявляет — size_t TotalMemory = 0;
264 Цикл — for (auto I = Slabs.begin(), E = Slabs.end(); I != E; ++I)
265   Обновляет TotalMemory операцией += с computeSlabSize(std::distance(Slabs.begin(), I))
266 Перебор — for (auto &PtrAndSize : CustomSizedSlabs)
267   Обновляет TotalMemory операцией += с PtrAndSize.second
268 Возвращает TotalMemory
```

<a id="sym-1932616"></a>

## llvm::BumpPtrAllocatorImpl::PrintStats

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 271 · function

```
void llvm::BumpPtrAllocatorImpl::PrintStats() const
```

AST · строки 271–274

```
272 Вызывает detail::printBumpPtrAllocatorStats(Slabs.size(), BytesAllocated, getTotalMemory())
```

<a id="sym-1932617"></a>

## llvm::BumpPtrAllocatorImpl::computeSlabSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 299 · function

```
size_t llvm::BumpPtrAllocatorImpl::computeSlabSize(unsigned SlabIdx)
```

AST · строки 299–305

```
304 Возвращает SlabSize * ((size_t)1 << std::min<size_t>(30, SlabIdx / 128))
```

<a id="sym-1932618"></a>

## llvm::BumpPtrAllocatorImpl::StartNewSlab

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 309 · function

```
void llvm::BumpPtrAllocatorImpl::StartNewSlab()
```

AST · строки 309–317

```
310 Объявляет — size_t AllocatedSlabSize = computeSlabSize(Slabs.size());
312 Вызывает Slabs.reserve(Slabs.size() + 1)
313 Объявляет — void *NewSlab = Allocator.Allocate(AllocatedSlabSize, 0);
314 Вызывает Slabs.push_back(NewSlab)
315 Записывает в CurPtr значение (char *)(NewSlab)
316 Записывает в End значение ((char *)NewSlab) + AllocatedSlabSize
```

<a id="sym-1932619"></a>

## llvm::BumpPtrAllocatorImpl::DeallocateSlabs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 320 · function

```
void llvm::BumpPtrAllocatorImpl::DeallocateSlabs(SmallVectorImpl<void * >::iterator I,SmallVectorImpl<void * >::iterator E)
```

AST · строки 320–327

```
322 Цикл — for (; I != E; ++I)
323   Объявляет — size_t AllocatedSlabSize = computeSlabSize(std::distance(Slabs.begin(), I));
325   Вызывает Allocator.Deallocate(*I, AllocatedSlabSize)
```

<a id="sym-1932620"></a>

## llvm::BumpPtrAllocatorImpl::DeallocateCustomSizedSlabs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 330 · function

```
void llvm::BumpPtrAllocatorImpl::DeallocateCustomSizedSlabs()
```

AST · строки 330–336

```
331 Перебор — for (auto &PtrAndSize : CustomSizedSlabs)
332   Объявляет — void *Ptr = PtrAndSize.first;
333   Объявляет — size_t Size = PtrAndSize.second;
334   Вызывает Allocator.Deallocate(Ptr, Size)
```

<a id="sym-1932621"></a>

## llvm::SpecificBumpPtrAllocator::SpecificBumpPtrAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 354 · function

```
llvm::SpecificBumpPtrAllocator::SpecificBumpPtrAllocator()
```

AST · строки 354–354

```
354 Инициализирует — : Allocator()
354 Пустое тело функции.
```

<a id="sym-1932622"></a>

## llvm::SpecificBumpPtrAllocator::SpecificBumpPtrAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 355 · function

```
llvm::SpecificBumpPtrAllocator::SpecificBumpPtrAllocator(SpecificBumpPtrAllocator && Old)
```

AST · строки 355–356

```
356 Инициализирует — : Allocator(std::move(Old.Allocator))
356 Пустое тело функции.
```

<a id="sym-1932623"></a>

## llvm::SpecificBumpPtrAllocator::~SpecificBumpPtrAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 357 · function

```
llvm::SpecificBumpPtrAllocator::~SpecificBumpPtrAllocator()
```

Передаёт управление DestroyAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 357–357

```
357 Вызывает DestroyAll()
```

<a id="sym-1932624"></a>

## llvm::SpecificBumpPtrAllocator::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 359 · function

```
SpecificBumpPtrAllocator & llvm::SpecificBumpPtrAllocator::operator =(SpecificBumpPtrAllocator && RHS)
```

Границы Ctags · строки 359–362

```
360 Записывает в Allocator значение std::move(RHS.Allocator)
361 Возвращает *this
```

<a id="sym-1932625"></a>

## llvm::SpecificBumpPtrAllocator::DestroyAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 367 · function

```
void llvm::SpecificBumpPtrAllocator::DestroyAll()
```

AST · строки 367–392

```
368 Объявляет — auto DestroyElements = [](char *Begin, char *End) { assert(Begin == (char*)alignAddr(Begin, alignOf<T>())); for (char *Ptr = Begin; Ptr + sizeof(T) <= End; Ptr += sizeof(T)) reinterpret_cast<T *>(Ptr)->~T(); };
374 Цикл — for (auto I = Allocator.Slabs.begin(), E = Allocator.Slabs.end(); I != E; ++I)
376   Объявляет — size_t AllocatedSlabSize = BumpPtrAllocator::computeSlabSize( std::distance(Allocator.Slabs.begin(), I));
378   Объявляет — char *Begin = (char*)alignAddr(*I, alignOf<T>());
379   Объявляет — char *End = *I == Allocator.Slabs.back() ? Allocator.CurPtr : (char *)*I + AllocatedSlabSize;
382   Вызывает DestroyElements(Begin, End)
385 Перебор — for (auto &PtrAndSize : Allocator.CustomSizedSlabs)
386   Объявляет — void *Ptr = PtrAndSize.first;
387   Объявляет — size_t Size = PtrAndSize.second;
388   Вызывает DestroyElements((char*)alignAddr(Ptr, alignOf<T>()), (char *)Ptr + Size)
391 Вызывает Allocator.Reset()
```

<a id="sym-1932626"></a>

## llvm::SpecificBumpPtrAllocator::DestroyAll::__anonf95388b30102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 368 · function

```
llvm::SpecificBumpPtrAllocator::DestroyAll::__anonf95388b30102(char *Begin, char *End)
```

Лямбда AST · строки 368–372

```
368 Захват лямбды — []
369 Вызывает assert(Begin == (char*)alignAddr(Begin, alignOf<T>()))
370 Цикл — for (char *Ptr = Begin; Ptr + sizeof(T) <= End; Ptr += sizeof(T))
371   Вызывает reinterpret_cast<T *>(Ptr)->~T()
```

<a id="sym-1932627"></a>

## llvm::SpecificBumpPtrAllocator::Allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 395 · function

```
T * llvm::SpecificBumpPtrAllocator::Allocate(size_t num=1)
```

AST · строки 395–395

```
395 Возвращает Allocator.Allocate<T>(num)
```

<a id="sym-1932628"></a>

## operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 407 · function

```
void * operator new(size_t Size,llvm::BumpPtrAllocatorImpl<AllocatorT,SlabSize,SizeThreshold> & Allocator)
```

AST · строки 407–421

```
410 Операция — struct S { char c; union { double D; long double LD; long long L; void *P; } x; }
419 Возвращает Allocator.Allocate( Size, std::min((size_t)llvm::NextPowerOf2(Size), offsetof(S, x)))
```

<a id="sym-1932629"></a>

## operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Allocator.h, строка 424 · function

```
void operator delete(void *,llvm::BumpPtrAllocatorImpl<AllocatorT,SlabSize,SizeThreshold> &)
```

AST · строки 424–426

```
425 Пустое тело функции.
```

<a id="sym-1932630"></a>

## llvm::ArrayRecycler::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 45 · function

```
T * llvm::ArrayRecycler::pop(unsigned Idx)
```

AST · строки 45–53

```
46 Если (Idx >= Bucket.size())
47   Возвращает nullptr
48 Объявляет — FreeList *Entry = Bucket[Idx];
49 Если (!Entry)
50   Возвращает nullptr
51 Записывает в Bucket[Idx] значение Entry->Next
52 Возвращает reinterpret_cast<T*>(Entry)
```

<a id="sym-1932631"></a>

## llvm::ArrayRecycler::push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 56 · function

```
void llvm::ArrayRecycler::push(unsigned Idx,T * Ptr)
```

AST · строки 56–63

```
57 Вызывает assert(Ptr && "Cannot recycle NULL pointer")
58 Объявляет — FreeList *Entry = reinterpret_cast<FreeList*>(Ptr);
59 Если (Idx >= Bucket.size())
60   Вызывает Bucket.resize(size_t(Idx) + 1)
61 Записывает в Entry->Next значение Bucket[Idx]
62 Записывает в Bucket[Idx] значение Entry
```

<a id="sym-1932632"></a>

## llvm::ArrayRecycler::Capacity::Capacity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 72 · function

```
llvm::ArrayRecycler::Capacity::Capacity(uint8_t idx)
```

AST · строки 72–72

```
72 Инициализирует — : Index(idx)
72 Пустое тело функции.
```

<a id="sym-1932633"></a>

## llvm::ArrayRecycler::Capacity::Capacity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 75 · function

```
llvm::ArrayRecycler::Capacity::Capacity()
```

AST · строки 75–75

```
75 Инициализирует — : Index(0)
75 Пустое тело функции.
```

<a id="sym-1932634"></a>

## llvm::ArrayRecycler::Capacity::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 78 · function

```
Capacity llvm::ArrayRecycler::Capacity::get(size_t N)
```

AST · строки 78–80

```
79 Возвращает Capacity(N ? Log2_64_Ceil(N) : 0)
```

<a id="sym-1932635"></a>

## llvm::ArrayRecycler::Capacity::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 83 · function

```
size_t llvm::ArrayRecycler::Capacity::getSize() const
```

AST · строки 83–83

```
83 Возвращает size_t(1u) << Index
```

<a id="sym-1932636"></a>

## llvm::ArrayRecycler::Capacity::getBucket

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 86 · function

```
unsigned llvm::ArrayRecycler::Capacity::getBucket() const
```

AST · строки 86–86

```
86 Возвращает Index
```

<a id="sym-1932637"></a>

## llvm::ArrayRecycler::Capacity::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 91 · function

```
Capacity llvm::ArrayRecycler::Capacity::getNext() const
```

Возвращает результат Capacity с аргументами Index + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает Capacity(Index + 1)
```

<a id="sym-1932638"></a>

## llvm::ArrayRecycler::~ArrayRecycler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 94 · function

```
llvm::ArrayRecycler::~ArrayRecycler()
```

AST · строки 94–98

```
97 Вызывает assert(Bucket.empty() && "Non-empty ArrayRecycler deleted!")
```

<a id="sym-1932639"></a>

## llvm::ArrayRecycler::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 103 · function

```
void llvm::ArrayRecycler::clear(AllocatorType & Allocator)
```

AST · строки 103–107

```
104 Цикл — for (; !Bucket.empty(); Bucket.pop_back())
105   Цикл с условием — while (T *Ptr = pop(Bucket.size() - 1))
106     Вызывает Allocator.Deallocate(Ptr)
```

<a id="sym-1932640"></a>

## llvm::ArrayRecycler::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 114 · function

```
void llvm::ArrayRecycler::clear(BumpPtrAllocator &)
```

Передаёт управление Bucket.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–116

```
115 Вызывает Bucket.clear()
```

<a id="sym-1932641"></a>

## llvm::ArrayRecycler::allocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 124 · function

```
T * llvm::ArrayRecycler::allocate(Capacity Cap,AllocatorType & Allocator)
```

AST · строки 124–130

```
126 Если (T *Ptr = pop(Cap.getBucket()))
127   Возвращает Ptr
129 Возвращает static_cast<T*>(Allocator.Allocate(sizeof(T)*Cap.getSize(), Align))
```

<a id="sym-1932642"></a>

## llvm::ArrayRecycler::deallocate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ArrayRecycler.h, строка 136 · function

```
void llvm::ArrayRecycler::deallocate(Capacity Cap,T * Ptr)
```

AST · строки 136–138

```
137 Вызывает push(Cap.getBucket(), Ptr)
```

<a id="sym-1932643"></a>

## llvm::sys::MemoryFence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 21 · prototype

```
void llvm::sys::MemoryFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932644"></a>

## llvm::sys::CompareAndSwap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 28 · prototype

```
cas_flag llvm::sys::CompareAndSwap(volatile cas_flag * ptr,cas_flag new_value,cas_flag old_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932645"></a>

## llvm::sys::AtomicIncrement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 31 · prototype

```
cas_flag llvm::sys::AtomicIncrement(volatile cas_flag * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932646"></a>

## llvm::sys::AtomicDecrement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 32 · prototype

```
cas_flag llvm::sys::AtomicDecrement(volatile cas_flag * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932647"></a>

## llvm::sys::AtomicAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 33 · prototype

```
cas_flag llvm::sys::AtomicAdd(volatile cas_flag * ptr,cas_flag val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932648"></a>

## llvm::sys::AtomicMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 34 · prototype

```
cas_flag llvm::sys::AtomicMul(volatile cas_flag * ptr,cas_flag val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932649"></a>

## llvm::sys::AtomicDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Atomic.h, строка 35 · prototype

```
cas_flag llvm::sys::AtomicDiv(volatile cas_flag * ptr,cas_flag val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932650"></a>

## llvm::BlockFrequency::BlockFrequency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 29 · function

```
llvm::BlockFrequency::BlockFrequency(uint64_t Freq=0)
```

AST · строки 29–29

```
29 Инициализирует — : Frequency(Freq)
29 Пустое тело функции.
```

<a id="sym-1932651"></a>

## llvm::BlockFrequency::getMaxFrequency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 32 · function

```
uint64_t llvm::BlockFrequency::getMaxFrequency()
```

AST · строки 32–32

```
32 Возвращает -1ULL
```

<a id="sym-1932652"></a>

## llvm::BlockFrequency::getFrequency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 36 · function

```
uint64_t llvm::BlockFrequency::getFrequency() const
```

AST · строки 36–36

```
36 Возвращает Frequency
```

<a id="sym-1932653"></a>

## llvm::BlockFrequency::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 40 · prototype

```
BlockFrequency & llvm::BlockFrequency::operator *=(const BranchProbability & Prob)
```

Комментарий исходника

```
\brief Multiplies with a branch probability. The computation will never
overflow.
```

<a id="sym-1932654"></a>

## llvm::BlockFrequency::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 41 · prototype

```
const BlockFrequency llvm::BlockFrequency::operator *(const BranchProbability & Prob) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932655"></a>

## llvm::BlockFrequency::operator /=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 45 · prototype

```
BlockFrequency & llvm::BlockFrequency::operator /=(const BranchProbability & Prob)
```

Комментарий исходника

```
\brief Divide by a non-zero branch probability using saturating
arithmetic.
```

<a id="sym-1932656"></a>

## llvm::BlockFrequency::operator /

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 46 · prototype

```
BlockFrequency llvm::BlockFrequency::operator /(const BranchProbability & Prob) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932657"></a>

## llvm::BlockFrequency::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 49 · prototype

```
BlockFrequency & llvm::BlockFrequency::operator +=(const BlockFrequency & Freq)
```

Комментарий исходника

```
\brief Adds another block frequency using saturating arithmetic.
```

<a id="sym-1932658"></a>

## llvm::BlockFrequency::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 50 · prototype

```
const BlockFrequency llvm::BlockFrequency::operator +(const BlockFrequency & Freq) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932659"></a>

## llvm::BlockFrequency::operator >>=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 53 · prototype

```
BlockFrequency & llvm::BlockFrequency::operator >>=(const unsigned count)
```

Комментарий исходника

```
\brief Shift block frequency to the right by count digits saturating to 1.
```

<a id="sym-1932660"></a>

## llvm::BlockFrequency::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 55 · function

```
bool llvm::BlockFrequency::operator <(const BlockFrequency & RHS) const
```

Результат определяет оператор < для левого операнда Frequency и правого операнда RHS.Frequency.

AST · строки 55–57

```
56 Возвращает Frequency < RHS.Frequency
```

<a id="sym-1932661"></a>

## llvm::BlockFrequency::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 59 · function

```
bool llvm::BlockFrequency::operator <=(const BlockFrequency & RHS) const
```

Результат определяет оператор <= для левого операнда Frequency и правого операнда RHS.Frequency.

AST · строки 59–61

```
60 Возвращает Frequency <= RHS.Frequency
```

<a id="sym-1932662"></a>

## llvm::BlockFrequency::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 63 · function

```
bool llvm::BlockFrequency::operator >(const BlockFrequency & RHS) const
```

Результат определяет оператор > для левого операнда Frequency и правого операнда RHS.Frequency.

AST · строки 63–65

```
64 Возвращает Frequency > RHS.Frequency
```

<a id="sym-1932663"></a>

## llvm::BlockFrequency::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BlockFrequency.h, строка 67 · function

```
bool llvm::BlockFrequency::operator >=(const BlockFrequency & RHS) const
```

Результат определяет оператор >= для левого операнда Frequency и правого операнда RHS.Frequency.

AST · строки 67–69

```
68 Возвращает Frequency >= RHS.Frequency
```

<a id="sym-1932664"></a>

## llvm::BranchProbability::BranchProbability

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 33 · function

```
llvm::BranchProbability::BranchProbability(uint32_t n,uint32_t d)
```

AST · строки 33–36

```
33 Инициализирует — : N(n), D(d)
34 Вызывает assert(d > 0 && "Denominator cannot be 0!")
35 Вызывает assert(n <= d && "Probability cannot be bigger than 1!")
```

<a id="sym-1932665"></a>

## llvm::BranchProbability::getZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 38 · function

```
BranchProbability llvm::BranchProbability::getZero()
```

Возвращает результат BranchProbability с аргументами 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает BranchProbability(0, 1)
```

<a id="sym-1932666"></a>

## llvm::BranchProbability::getOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 39 · function

```
BranchProbability llvm::BranchProbability::getOne()
```

Возвращает результат BranchProbability с аргументами 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает BranchProbability(1, 1)
```

<a id="sym-1932667"></a>

## llvm::BranchProbability::getNumerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 41 · function

```
uint32_t llvm::BranchProbability::getNumerator() const
```

AST · строки 41–41

```
41 Возвращает N
```

<a id="sym-1932668"></a>

## llvm::BranchProbability::getDenominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 42 · function

```
uint32_t llvm::BranchProbability::getDenominator() const
```

AST · строки 42–42

```
42 Возвращает D
```

<a id="sym-1932669"></a>

## llvm::BranchProbability::getCompl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 45 · function

```
BranchProbability llvm::BranchProbability::getCompl() const
```

Возвращает результат BranchProbability с аргументами D - N, D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает BranchProbability(D - N, D)
```

<a id="sym-1932670"></a>

## llvm::BranchProbability::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 49 · prototype

```
raw_ostream & llvm::BranchProbability::print(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932671"></a>

## llvm::BranchProbability::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 51 · prototype

```
void llvm::BranchProbability::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932672"></a>

## llvm::BranchProbability::scale

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 59 · prototype

```
uint64_t llvm::BranchProbability::scale(uint64_t Num) const
```

Комментарий исходника

```
\brief Scale a large integer.

Scales \c Num.  Guarantees full precision.  Returns the floor of the
result.

\return \c Num times \c this.
```

<a id="sym-1932673"></a>

## llvm::BranchProbability::scaleByInverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 67 · prototype

```
uint64_t llvm::BranchProbability::scaleByInverse(uint64_t Num) const
```

Комментарий исходника

```
\brief Scale a large integer by the inverse.

Scales \c Num by the inverse of \c this.  Guarantees full precision.
Returns the floor of the result.

\return \c Num divided by \c this.
```

<a id="sym-1932674"></a>

## llvm::BranchProbability::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 69 · function

```
bool llvm::BranchProbability::operator ==(BranchProbability RHS) const
```

AST · строки 69–71

```
70 Возвращает (uint64_t)N * RHS.D == (uint64_t)D * RHS.N
```

<a id="sym-1932675"></a>

## llvm::BranchProbability::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 72 · function

```
bool llvm::BranchProbability::operator !=(BranchProbability RHS) const
```

AST · строки 72–74

```
73 Возвращает !(*this == RHS)
```

<a id="sym-1932676"></a>

## llvm::BranchProbability::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 75 · function

```
bool llvm::BranchProbability::operator <(BranchProbability RHS) const
```

AST · строки 75–77

```
76 Возвращает (uint64_t)N * RHS.D < (uint64_t)D * RHS.N
```

<a id="sym-1932677"></a>

## llvm::BranchProbability::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 78 · function

```
bool llvm::BranchProbability::operator >(BranchProbability RHS) const
```

AST · строки 78–78

```
78 Возвращает RHS < *this
```

<a id="sym-1932678"></a>

## llvm::BranchProbability::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 79 · function

```
bool llvm::BranchProbability::operator <=(BranchProbability RHS) const
```

AST · строки 79–79

```
79 Возвращает !(RHS < *this)
```

<a id="sym-1932679"></a>

## llvm::BranchProbability::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 80 · function

```
bool llvm::BranchProbability::operator >=(BranchProbability RHS) const
```

AST · строки 80–80

```
80 Возвращает !(*this < RHS)
```

<a id="sym-1932680"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/BranchProbability.h, строка 83 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const BranchProbability & Prob)
```

Возвращает результат Prob.print с аргументами OS. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–85

```
84 Возвращает Prob.print(OS)
```

<a id="sym-1932681"></a>

## llvm::COFF::ImportLookupTableEntry32::isOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 432 · function

```
bool llvm::COFF::ImportLookupTableEntry32::isOrdinal() const
```

AST · строки 432–432

```
432 Возвращает data & 0x80000000
```

<a id="sym-1932682"></a>

## llvm::COFF::ImportLookupTableEntry32::getOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 435 · function

```
uint16_t llvm::COFF::ImportLookupTableEntry32::getOrdinal() const
```

AST · строки 435–438

```
436 Вызывает assert(isOrdinal() && "ILT entry is not an ordinal!")
437 Возвращает data & 0xFFFF
```

<a id="sym-1932683"></a>

## llvm::COFF::ImportLookupTableEntry32::setOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 441 · function

```
void llvm::COFF::ImportLookupTableEntry32::setOrdinal(uint16_t o)
```

AST · строки 441–444

```
442 Записывает в data значение o
443 Обновляет data операцией |= с 0x80000000
```

<a id="sym-1932684"></a>

## llvm::COFF::ImportLookupTableEntry32::getHintNameRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 447 · function

```
uint32_t llvm::COFF::ImportLookupTableEntry32::getHintNameRVA() const
```

AST · строки 447–450

```
448 Вызывает assert(!isOrdinal() && "ILT entry is not a Hint/Name RVA!")
449 Возвращает data
```

<a id="sym-1932685"></a>

## llvm::COFF::ImportLookupTableEntry32::setHintNameRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 453 · function

```
void llvm::COFF::ImportLookupTableEntry32::setHintNameRVA(uint32_t rva)
```

Выполняет присваивание data из rva. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–453

```
453 Записывает в data значение rva
```

<a id="sym-1932686"></a>

## llvm::COFF::ImportHeader::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 648 · function

```
ImportType llvm::COFF::ImportHeader::getType() const
```

AST · строки 648–650

```
649 Возвращает static_cast<ImportType>(TypeInfo & 0x3)
```

<a id="sym-1932687"></a>

## llvm::COFF::ImportHeader::getNameType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 652 · function

```
ImportNameType llvm::COFF::ImportHeader::getNameType() const
```

AST · строки 652–654

```
653 Возвращает static_cast<ImportNameType>((TypeInfo & 0x1C) >> 3)
```

<a id="sym-1932688"></a>

## llvm::COFF::isReservedSectionNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COFF.h, строка 670 · function

```
bool llvm::COFF::isReservedSectionNumber(int32_t SectionNumber)
```

Результат определяет оператор <= для левого операнда SectionNumber и правого операнда 0.

AST · строки 670–672

```
671 Возвращает SectionNumber <= 0
```

<a id="sym-1932689"></a>

## llvm::sys::InitializeCOMRAII::InitializeCOMRAII

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COM.h, строка 25 · prototype

```
llvm::sys::InitializeCOMRAII::InitializeCOMRAII(COMThreadingMode Threading,bool SpeedOverMemory=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932690"></a>

## llvm::sys::InitializeCOMRAII::~InitializeCOMRAII

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COM.h, строка 27 · prototype

```
llvm::sys::InitializeCOMRAII::~InitializeCOMRAII()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932691"></a>

## llvm::sys::InitializeCOMRAII::InitializeCOMRAII

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COM.h, строка 30 · prototype

```
llvm::sys::InitializeCOMRAII::InitializeCOMRAII(const InitializeCOMRAII &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932692"></a>

## llvm::sys::InitializeCOMRAII::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/COM.h, строка 31 · prototype

```
void llvm::sys::InitializeCOMRAII::operator =(const InitializeCOMRAII &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932693"></a>

## llvm::capacity_in_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Capacity.h, строка 23 · function

```
size_t llvm::capacity_in_bytes(const T & x)
```

AST · строки 23–27

```
26 Возвращает x.capacity() * sizeof(typename T::value_type)
```

<a id="sym-1932694"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 37 · function

```
SimpleType & llvm::simplify_type::getSimplifiedValue(From & Val)
```

Границы Ctags · строки 37–37

```
37 Возвращает Val
```

<a id="sym-1932695"></a>

## llvm::simplify_type::getSimplifiedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 46 · function

```
RetType llvm::simplify_type::getSimplifiedValue(const From & Val)
```

AST · строки 46–48

```
47 Возвращает simplify_type<From>::getSimplifiedValue(const_cast<From&>(Val))
```

<a id="sym-1932696"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 56 · function

```
bool llvm::isa_impl::doit(const From & Val)
```

Возвращает результат To::classof с аргументами &Val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает To::classof(&Val)
```

<a id="sym-1932697"></a>

## llvm::isa_impl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 65 · function

```
bool llvm::isa_impl::doit(const From &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-1932698"></a>

## llvm::isa_impl_cl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 69 · function

```
bool llvm::isa_impl_cl::doit(const From & Val)
```

AST · строки 69–71

```
70 Возвращает isa_impl<To, From>::doit(Val)
```

<a id="sym-1932699"></a>

## llvm::isa_impl_cl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 75 · function

```
bool llvm::isa_impl_cl::doit(const From & Val)
```

AST · строки 75–77

```
76 Возвращает isa_impl<To, From>::doit(Val)
```

<a id="sym-1932700"></a>

## llvm::isa_impl_cl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 81 · function

```
bool llvm::isa_impl_cl::doit(const From * Val)
```

AST · строки 81–84

```
82 Вызывает assert(Val && "isa<> used on a null pointer")
83 Возвращает isa_impl<To, From>::doit(*Val)
```

<a id="sym-1932701"></a>

## llvm::isa_impl_cl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 88 · function

```
bool llvm::isa_impl_cl::doit(const From * Val)
```

AST · строки 88–91

```
89 Вызывает assert(Val && "isa<> used on a null pointer")
90 Возвращает isa_impl<To, From>::doit(*Val)
```

<a id="sym-1932702"></a>

## llvm::isa_impl_cl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 95 · function

```
bool llvm::isa_impl_cl::doit(const From * Val)
```

AST · строки 95–98

```
96 Вызывает assert(Val && "isa<> used on a null pointer")
97 Возвращает isa_impl<To, From>::doit(*Val)
```

<a id="sym-1932703"></a>

## llvm::isa_impl_cl::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 102 · function

```
bool llvm::isa_impl_cl::doit(const From * Val)
```

AST · строки 102–105

```
103 Вызывает assert(Val && "isa<> used on a null pointer")
104 Возвращает isa_impl<To, From>::doit(*Val)
```

<a id="sym-1932704"></a>

## llvm::isa_impl_wrap::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 112 · function

```
bool llvm::isa_impl_wrap::doit(const From & Val)
```

AST · строки 112–116

```
113 Возвращает isa_impl_wrap<To, SimpleFrom, typename simplify_type<SimpleFrom>::SimpleType>::doit( simplify_type<const From>::getSimplifiedValue(Val))
```

<a id="sym-1932705"></a>

## llvm::isa_impl_wrap::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 122 · function

```
bool llvm::isa_impl_wrap::doit(const FromTy & Val)
```

AST · строки 122–124

```
123 Возвращает isa_impl_cl<To,FromTy>::doit(Val)
```

<a id="sym-1932706"></a>

## llvm::isa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 133 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT bool llvm::isa(const Y & Val)
```

AST · строки 133–136

```
134 Возвращает isa_impl_wrap<X, const Y, typename simplify_type<const Y>::SimpleType>::doit(Val)
```

<a id="sym-1932707"></a>

## llvm::cast_convert_val::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 193 · function

```
cast_retty<To,From>::ret_type llvm::cast_convert_val::doit(From & Val)
```

AST · строки 193–197

```
194 Возвращает cast_convert_val<To, SimpleFrom, typename simplify_type<SimpleFrom>::SimpleType>::doit( simplify_type<From>::getSimplifiedValue(Val))
```

<a id="sym-1932708"></a>

## llvm::cast_convert_val::doit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 202 · function

```
cast_retty<To,FromTy>::ret_type llvm::cast_convert_val::doit(const FromTy & Val)
```

AST · строки 202–206

```
203 Объявляет — typename cast_retty<To, FromTy>::ret_type Res2 = (typename cast_retty<To, FromTy>::ret_type)const_cast<FromTy&>(Val);
205 Возвращает Res2
```

<a id="sym-1932709"></a>

## llvm::cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 224 · function

```
std::enable_if<!is_simple_type<Y>::value,typename cast_retty<X,const Y>::ret_type>::type llvm::cast(const Y & Val)
```

AST · строки 224–228

```
225 Вызывает llvm_cast_assert(X, Val)
226 Возвращает cast_convert_val< X, const Y, typename simplify_type<const Y>::SimpleType>::doit(Val)
```

<a id="sym-1932710"></a>

## llvm::cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 231 · function

```
cast_retty<X,Y>::ret_type llvm::cast(Y & Val)
```

AST · строки 231–235

```
232 Вызывает llvm_cast_assert(X, Val)
233 Возвращает cast_convert_val<X, Y, typename simplify_type<Y>::SimpleType>::doit(Val)
```

<a id="sym-1932711"></a>

## llvm::cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 238 · function

```
cast_retty<X,Y * >::ret_type llvm::cast(Y * Val)
```

AST · строки 238–242

```
239 Вызывает llvm_cast_assert(X, Val)
240 Возвращает cast_convert_val<X, Y*, typename simplify_type<Y*>::SimpleType>::doit(Val)
```

<a id="sym-1932712"></a>

## llvm::cast_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 250 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename std::enable_if<!is_simple_type<Y>::value,typename cast_retty<X,const Y>::ret_type>::type llvm::cast_or_null(const Y & Val)
```

AST · строки 250–255

```
251 Если (!Val)
252   Возвращает nullptr
253 Вызывает llvm_cast_assert(X, Val)
254 Возвращает cast<X>(Val)
```

<a id="sym-1932713"></a>

## llvm::cast_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 260 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename std::enable_if<!is_simple_type<Y>::value,typename cast_retty<X,Y>::ret_type>::type llvm::cast_or_null(Y & Val)
```

AST · строки 260–265

```
261 Если (!Val)
262   Возвращает nullptr
263 Вызывает llvm_cast_assert(X, Val)
264 Возвращает cast<X>(Val)
```

<a id="sym-1932714"></a>

## llvm::cast_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 269 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename cast_retty<X,Y * >::ret_type llvm::cast_or_null(Y * Val)
```

AST · строки 269–273

```
270 Если (!Val)
270   Возвращает nullptr
271 Вызывает llvm_cast_assert(X, Val)
272 Возвращает cast<X>(Val)
```

<a id="sym-1932715"></a>

## llvm::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 287 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename std::enable_if<!is_simple_type<Y>::value,typename cast_retty<X,const Y>::ret_type>::type llvm::dyn_cast(const Y & Val)
```

AST · строки 287–289

```
288 Возвращает isa<X>(Val) ? cast<X>(Val) : nullptr
```

<a id="sym-1932716"></a>

## llvm::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 293 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename cast_retty<X,Y>::ret_type llvm::dyn_cast(Y & Val)
```

AST · строки 293–295

```
294 Возвращает isa<X>(Val) ? cast<X>(Val) : nullptr
```

<a id="sym-1932717"></a>

## llvm::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 299 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename cast_retty<X,Y * >::ret_type llvm::dyn_cast(Y * Val)
```

AST · строки 299–301

```
300 Возвращает isa<X>(Val) ? cast<X>(Val) : nullptr
```

<a id="sym-1932718"></a>

## llvm::dyn_cast_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 309 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename std::enable_if<!is_simple_type<Y>::value,typename cast_retty<X,const Y>::ret_type>::type llvm::dyn_cast_or_null(const Y & Val)
```

AST · строки 309–311

```
310 Возвращает (Val && isa<X>(Val)) ? cast<X>(Val) : nullptr
```

<a id="sym-1932719"></a>

## llvm::dyn_cast_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 316 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename std::enable_if<!is_simple_type<Y>::value,typename cast_retty<X,Y>::ret_type>::type llvm::dyn_cast_or_null(Y & Val)
```

AST · строки 316–318

```
317 Возвращает (Val && isa<X>(Val)) ? cast<X>(Val) : nullptr
```

<a id="sym-1932720"></a>

## llvm::dyn_cast_or_null

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Casting.h, строка 322 · function

```
LLVM_ATTRIBUTE_UNUSED_RESULT typename cast_retty<X,Y * >::ret_type llvm::dyn_cast_or_null(Y * Val)
```

AST · строки 322–324

```
323 Возвращает (Val && isa<X>(Val)) ? cast<X>(Val) : nullptr
```

<a id="sym-1932721"></a>

## llvm::unwrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CodeGen.h, строка 58 · function

```
CodeModel::Model llvm::unwrap(LLVMCodeModel Model)
```

AST · строки 58–74

```
59 Выбор ветви — switch (Model)
60   Ветка LLVMCodeModelDefault
61     Возвращает CodeModel::Default
62   Ветка LLVMCodeModelJITDefault
63     Возвращает CodeModel::JITDefault
64   Ветка LLVMCodeModelSmall
65     Возвращает CodeModel::Small
66   Ветка LLVMCodeModelKernel
67     Возвращает CodeModel::Kernel
68   Ветка LLVMCodeModelMedium
69     Возвращает CodeModel::Medium
70   Ветка LLVMCodeModelLarge
71     Возвращает CodeModel::Large
73 Возвращает CodeModel::Default
```

<a id="sym-1932722"></a>

## llvm::wrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CodeGen.h, строка 76 · function

```
LLVMCodeModel llvm::wrap(CodeModel::Model Model)
```

AST · строки 76–92

```
77 Выбор ветви — switch (Model)
78   Ветка CodeModel::Default
79     Возвращает LLVMCodeModelDefault
80   Ветка CodeModel::JITDefault
81     Возвращает LLVMCodeModelJITDefault
82   Ветка CodeModel::Small
83     Возвращает LLVMCodeModelSmall
84   Ветка CodeModel::Kernel
85     Возвращает LLVMCodeModelKernel
86   Ветка CodeModel::Medium
87     Возвращает LLVMCodeModelMedium
88   Ветка CodeModel::Large
89     Возвращает LLVMCodeModelLarge
91 Вызывает llvm_unreachable("Bad CodeModel!")
```

<a id="sym-1932723"></a>

## llvm::cl::ParseCommandLineOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 47 · prototype

```
void llvm::cl::ParseCommandLineOptions(int argc,const char * const * argv,const char * Overview=nullptr)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
ParseCommandLineOptions - Command line option processing entry point.
```

<a id="sym-1932724"></a>

## llvm::cl::ParseEnvironmentOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 54 · prototype

```
void llvm::cl::ParseEnvironmentOptions(const char * progName,const char * envvar,const char * Overview=nullptr)
```

Комментарий исходника

```
===----------------------------------------------------------------------===//
ParseEnvironmentOptions - Environment variable option processing alternate
entry point.
```

<a id="sym-1932725"></a>

## llvm::cl::SetVersionPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 62 · prototype

```
void llvm::cl::SetVersionPrinter(void (* func)())
```

Комментарий исходника

```
===---------------------------------------------------------------------===//
SetVersionPrinter - Override the default (LLVM specific) version printer
used to print out the version when --version is given
on the command line. This allows other systems using the
CommandLine utilities to print their own version string.
```

<a id="sym-1932726"></a>

## llvm::cl::AddExtraVersionPrinter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 71 · prototype

```
void llvm::cl::AddExtraVersionPrinter(void (* func)())
```

Комментарий исходника

```
===---------------------------------------------------------------------===//
AddExtraVersionPrinter - Add an extra printer to use in addition to the
default one. This can be called multiple times,
and each time it adds a new function to the list
which will be called after the basic LLVM version
printing is complete. Each can then add additional
information specific to the tool.
```

<a id="sym-1932727"></a>

## llvm::cl::PrintOptionValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 77 · prototype

```
void llvm::cl::PrintOptionValues()
```

Комментарий исходника

```
PrintOptionValues - Print option values.
With -print-options print the difference between option values and defaults.
With -print-all-options print all option values.
(Currently not perfect, but best-effort.)
```

<a id="sym-1932728"></a>

## llvm::cl::AddLiteralOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 89 · prototype

```
void llvm::cl::AddLiteralOption(Option & O,const char * Name)
```

Комментарий исходника

```
\brief Adds a new option for parsing and provides the option it refers to.

\param O pointer to the option
\param Name the string name for the option to handle during parsing

Literal options are used by some parsers to register special option values.
This is how the PassNameParser registers pass names for opt.
```

<a id="sym-1932729"></a>

## llvm::cl::OptionCategory::registerCategory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 159 · prototype

```
void llvm::cl::OptionCategory::registerCategory()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1933.md#sym-1932730)

<a id="sym-1932730"></a>

## llvm::cl::OptionCategory::OptionCategory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 162 · function

```
llvm::cl::OptionCategory::OptionCategory(const char * const Name,const char * const Description=nullptr)
```

AST · строки 162–166

```
164 Инициализирует — : Name(Name), Description(Description)
165 Вызывает registerCategory()
```

<a id="sym-1932731"></a>

## llvm::cl::OptionCategory::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 167 · function

```
const char * llvm::cl::OptionCategory::getName() const
```

AST · строки 167–167

```
167 Возвращает Name
```

<a id="sym-1932732"></a>

## llvm::cl::OptionCategory::getDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 168 · function

```
const char * llvm::cl::OptionCategory::getDescription() const
```

AST · строки 168–168

```
168 Возвращает Description
```

<a id="sym-1932733"></a>

## llvm::cl::Option::handleOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 185 · prototype

```
bool llvm::cl::Option::handleOccurrence(unsigned pos,StringRef ArgName,StringRef Arg)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932734"></a>

## llvm::cl::Option::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 188 · function

```
enum:ValueExpected llvm::cl::Option::getValueExpectedFlagDefault() const
```

AST · строки 188–190

```
189 Возвращает ValueOptional
```

<a id="sym-1932735"></a>

## llvm::cl::Option::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 193 · prototype

```
void llvm::cl::Option::anchor()
```

Комментарий исходника

```
Out of line virtual function to provide home for the class.
```

<a id="sym-1932736"></a>

## llvm::cl::Option::getNumOccurrencesFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 215 · function

```
enum:NumOccurrencesFlag llvm::cl::Option::getNumOccurrencesFlag() const
```

AST · строки 215–217

```
216 Возвращает (enum NumOccurrencesFlag)Occurrences
```

<a id="sym-1932737"></a>

## llvm::cl::Option::getValueExpectedFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 218 · function

```
enum:ValueExpected llvm::cl::Option::getValueExpectedFlag() const
```

AST · строки 218–220

```
219 Возвращает Value ? ((enum ValueExpected)Value) : getValueExpectedFlagDefault()
```

<a id="sym-1932738"></a>

## llvm::cl::Option::getOptionHiddenFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 221 · function

```
enum:OptionHidden llvm::cl::Option::getOptionHiddenFlag() const
```

AST · строки 221–223

```
222 Возвращает (enum OptionHidden)HiddenFlag
```

<a id="sym-1932739"></a>

## llvm::cl::Option::getFormattingFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 224 · function

```
enum:FormattingFlags llvm::cl::Option::getFormattingFlag() const
```

AST · строки 224–226

```
225 Возвращает (enum FormattingFlags)Formatting
```

<a id="sym-1932740"></a>

## llvm::cl::Option::getMiscFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 227 · function

```
unsigned llvm::cl::Option::getMiscFlags() const
```

AST · строки 227–227

```
227 Возвращает Misc
```

<a id="sym-1932741"></a>

## llvm::cl::Option::getPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 228 · function

```
unsigned llvm::cl::Option::getPosition() const
```

AST · строки 228–228

```
228 Возвращает Position
```

<a id="sym-1932742"></a>

## llvm::cl::Option::getNumAdditionalVals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 229 · function

```
unsigned llvm::cl::Option::getNumAdditionalVals() const
```

AST · строки 229–229

```
229 Возвращает AdditionalVals
```

<a id="sym-1932743"></a>

## llvm::cl::Option::hasArgStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 232 · function

```
bool llvm::cl::Option::hasArgStr() const
```

AST · строки 232–232

```
232 Возвращает ArgStr[0] != 0
```

<a id="sym-1932744"></a>

## llvm::cl::Option::setArgStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 237 · prototype

```
void llvm::cl::Option::setArgStr(const char * S)
```

Комментарий исходника

```
-------------------------------------------------------------------------===
Accessor functions set by OptionModifiers
```

<a id="sym-1932745"></a>

## llvm::cl::Option::setDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 238 · function

```
void llvm::cl::Option::setDescription(const char * S)
```

Выполняет присваивание HelpStr из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–238

```
238 Записывает в HelpStr значение S
```

<a id="sym-1932746"></a>

## llvm::cl::Option::setValueStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 239 · function

```
void llvm::cl::Option::setValueStr(const char * S)
```

Выполняет присваивание ValueStr из S. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–239

```
239 Записывает в ValueStr значение S
```

<a id="sym-1932747"></a>

## llvm::cl::Option::setNumOccurrencesFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 240 · function

```
void llvm::cl::Option::setNumOccurrencesFlag(enum NumOccurrencesFlag Val)
```

Выполняет присваивание Occurrences из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–240

```
240 Записывает в Occurrences значение Val
```

<a id="sym-1932748"></a>

## llvm::cl::Option::setValueExpectedFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 241 · function

```
void llvm::cl::Option::setValueExpectedFlag(enum ValueExpected Val)
```

Выполняет присваивание Value из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–241

```
241 Записывает в Value значение Val
```

<a id="sym-1932749"></a>

## llvm::cl::Option::setHiddenFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 242 · function

```
void llvm::cl::Option::setHiddenFlag(enum OptionHidden Val)
```

Выполняет присваивание HiddenFlag из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в HiddenFlag значение Val
```

<a id="sym-1932750"></a>

## llvm::cl::Option::setFormattingFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 243 · function

```
void llvm::cl::Option::setFormattingFlag(enum FormattingFlags V)
```

Выполняет присваивание Formatting из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–243

```
243 Записывает в Formatting значение V
```

<a id="sym-1932751"></a>

## llvm::cl::Option::setMiscFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 244 · function

```
void llvm::cl::Option::setMiscFlag(enum MiscFlags M)
```

AST · строки 244–244

```
244 Обновляет Misc операцией |= с M
```

<a id="sym-1932752"></a>

## llvm::cl::Option::setPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 245 · function

```
void llvm::cl::Option::setPosition(unsigned pos)
```

Выполняет присваивание Position из pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в Position значение pos
```

<a id="sym-1932753"></a>

## llvm::cl::Option::setCategory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 246 · function

```
void llvm::cl::Option::setCategory(OptionCategory & C)
```

AST · строки 246–246

```
246 Записывает в Category значение &C
```

<a id="sym-1932754"></a>

## llvm::cl::Option::Option

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 249 · function

```
llvm::cl::Option::Option(enum NumOccurrencesFlag OccurrencesFlag,enum OptionHidden Hidden)
```

AST · строки 249–254

```
251 Инициализирует — : NumOccurrences(0), Occurrences(OccurrencesFlag), Value(0), HiddenFlag(Hidden), Formatting(NormalFormatting), Misc(0), Position(0), AdditionalVals(0), ArgStr(""), HelpStr(""), ValueStr(""), Category(GeneralCategory), FullyInitialized(false)
254 Пустое тело функции.
```

<a id="sym-1932755"></a>

## llvm::cl::Option::setNumAdditionalVals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 256 · function

```
void llvm::cl::Option::setNumAdditionalVals(unsigned n)
```

Выполняет присваивание AdditionalVals из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–256

```
256 Записывает в AdditionalVals значение n
```

<a id="sym-1932756"></a>

## llvm::cl::Option::addArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 261 · prototype

```
void llvm::cl::Option::addArgument()
```

Комментарий исходника

```
addArgument - Register this argument with the commandline system.
```

<a id="sym-1932757"></a>

## llvm::cl::Option::removeArgument

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 267 · prototype

```
void llvm::cl::Option::removeArgument()
```

Комментарий исходника

```
Unregisters this option from the CommandLine system.

This option must have been the last option registered.
For testing purposes only.
```

<a id="sym-1932758"></a>

## llvm::cl::Option::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 270 · prototype

```
size_t llvm::cl::Option::getOptionWidth() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932759"></a>

## llvm::cl::Option::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 275 · prototype

```
void llvm::cl::Option::printOptionInfo(size_t GlobalWidth) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932760"></a>

## llvm::cl::Option::printOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 277 · prototype

```
void llvm::cl::Option::printOptionValue(size_t GlobalWidth,bool Force) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932761"></a>

## llvm::cl::Option::getExtraOptionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 279 · function

```
void llvm::cl::Option::getExtraOptionNames(SmallVectorImpl<const char * > &)
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1932762"></a>

## llvm::cl::Option::addOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 283 · prototype

```
bool llvm::cl::Option::addOccurrence(unsigned pos,StringRef ArgName,StringRef Value,bool MultiArg=false)
```

Комментарий исходника

```
addOccurrence - Wrapper around handleOccurrence that enforces Flags.
```

<a id="sym-1932763"></a>

## llvm::cl::Option::error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 287 · prototype

```
bool llvm::cl::Option::error(const Twine & Message,StringRef ArgName=StringRef ())
```

Комментарий исходника

```
Prints option name followed by message.  Always returns true.
```

<a id="sym-1932764"></a>

## llvm::cl::Option::getNumOccurrences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 290 · function

```
int llvm::cl::Option::getNumOccurrences() const
```

AST · строки 290–290

```
290 Возвращает NumOccurrences
```

<a id="sym-1932765"></a>

## llvm::cl::Option::~Option

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 291 · function

```
llvm::cl::Option::~Option()
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1932766"></a>

## llvm::cl::desc::desc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 302 · function

```
llvm::cl::desc::desc(const char * Str)
```

AST · строки 302–302

```
302 Инициализирует — : Desc(Str)
302 Пустое тело функции.
```

<a id="sym-1932767"></a>

## llvm::cl::desc::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 303 · function

```
void llvm::cl::desc::apply(Option & O) const
```

Передаёт управление O.setDescription с аргументами Desc. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает O.setDescription(Desc)
```

<a id="sym-1932768"></a>

## llvm::cl::value_desc::value_desc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 310 · function

```
llvm::cl::value_desc::value_desc(const char * Str)
```

AST · строки 310–310

```
310 Инициализирует — : Desc(Str)
310 Пустое тело функции.
```

<a id="sym-1932769"></a>

## llvm::cl::value_desc::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 311 · function

```
void llvm::cl::value_desc::apply(Option & O) const
```

Передаёт управление O.setValueStr с аргументами Desc. Сам вызов записан как отдельная инструкция.

AST · строки 311–311

```
311 Вызывает O.setValueStr(Desc)
```

<a id="sym-1932770"></a>

## llvm::cl::initializer::initializer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 320 · function

```
llvm::cl::initializer::initializer(const Ty & Val)
```

AST · строки 320–320

```
320 Инициализирует — : Init(Val)
320 Пустое тело функции.
```

<a id="sym-1932771"></a>

## llvm::cl::initializer::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 322 · function

```
void llvm::cl::initializer::apply(Opt & O) const
```

Передаёт управление O.setInitialValue с аргументами Init. Сам вызов записан как отдельная инструкция.

AST · строки 322–322

```
322 Вызывает O.setInitialValue(Init)
```

<a id="sym-1932772"></a>

## llvm::cl::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 325 · function

```
initializer<Ty> llvm::cl::init(const Ty & Val)
```

AST · строки 325–327

```
326 Возвращает initializer<Ty>(Val)
```

<a id="sym-1932773"></a>

## llvm::cl::LocationClass::LocationClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 335 · function

```
llvm::cl::LocationClass::LocationClass(Ty & L)
```

AST · строки 335–335

```
335 Инициализирует — : Loc(L)
335 Пустое тело функции.
```

<a id="sym-1932774"></a>

## llvm::cl::LocationClass::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 337 · function

```
void llvm::cl::LocationClass::apply(Opt & O) const
```

Передаёт управление O.setLocation с аргументами O, Loc. Сам вызов записан как отдельная инструкция.

AST · строки 337–337

```
337 Вызывает O.setLocation(O, Loc)
```

<a id="sym-1932775"></a>

## llvm::cl::location

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 340 · function

```
LocationClass<Ty> llvm::cl::location(Ty & L)
```

AST · строки 340–342

```
341 Возвращает LocationClass<Ty>(L)
```

<a id="sym-1932776"></a>

## llvm::cl::cat::cat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 348 · function

```
llvm::cl::cat::cat(OptionCategory & c)
```

AST · строки 348–348

```
348 Инициализирует — : Category(c)
348 Пустое тело функции.
```

<a id="sym-1932777"></a>

## llvm::cl::cat::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 350 · function

```
void llvm::cl::cat::apply(Opt & O) const
```

Передаёт управление O.setCategory с аргументами Category. Сам вызов записан как отдельная инструкция.

AST · строки 350–350

```
350 Вызывает O.setCategory(Category)
```

<a id="sym-1932778"></a>

## llvm::cl::GenericOptionValue::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 358 · prototype

```
bool llvm::cl::GenericOptionValue::compare(const GenericOptionValue & V) const
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932779"></a>

## llvm::cl::GenericOptionValue::~GenericOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 361 · prototype

```
llvm::cl::GenericOptionValue::~GenericOptionValue()
```

Явное объявление · строки 361–361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932780"></a>

## llvm::cl::GenericOptionValue::GenericOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 362 · prototype

```
llvm::cl::GenericOptionValue::GenericOptionValue()
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932781"></a>

## llvm::cl::GenericOptionValue::GenericOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 363 · prototype

```
llvm::cl::GenericOptionValue::GenericOptionValue(const GenericOptionValue &)
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932782"></a>

## llvm::cl::GenericOptionValue::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 364 · prototype

```
GenericOptionValue & llvm::cl::GenericOptionValue::operator =(const GenericOptionValue &)
```

Явное объявление · строки 364–364

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1932783"></a>

## llvm::cl::GenericOptionValue::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 367 · prototype

```
void llvm::cl::GenericOptionValue::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932784"></a>

## llvm::cl::OptionValueBase::hasValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 379 · function

```
bool llvm::cl::OptionValueBase::hasValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 379–379

```
379 Возвращает false
```

<a id="sym-1932785"></a>

## llvm::cl::OptionValueBase::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 381 · function

```
const DataType & llvm::cl::OptionValueBase::getValue() const
```

Передаёт управление llvm_unreachable с аргументами "no default value". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 381–381

```
381 Вызывает llvm_unreachable("no default value")
```

<a id="sym-1932786"></a>

## llvm::cl::OptionValueBase::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 384 · function

```
void llvm::cl::OptionValueBase::setValue(const DT &)
```

AST · строки 384–384

```
384 Пустое тело функции.
```

<a id="sym-1932787"></a>

## llvm::cl::OptionValueBase::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 386 · function

```
bool llvm::cl::OptionValueBase::compare(const DataType &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–386

```
386 Возвращает false
```

<a id="sym-1932788"></a>

## llvm::cl::OptionValueBase::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 388 · function

```
bool llvm::cl::OptionValueBase::compare(const GenericOptionValue &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 388–390

```
389 Возвращает false
```

<a id="sym-1932789"></a>

## llvm::cl::OptionValueBase::~OptionValueBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 393 · prototype

```
llvm::cl::OptionValueBase::~OptionValueBase()
```

Явное объявление · строки 393–393

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932790"></a>

## llvm::cl::OptionValueCopy::~OptionValueCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 402 · prototype

```
llvm::cl::OptionValueCopy::~OptionValueCopy()
```

Явное объявление · строки 402–402

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932791"></a>

## llvm::cl::OptionValueCopy::OptionValueCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 403 · prototype

```
llvm::cl::OptionValueCopy::OptionValueCopy(const OptionValueCopy &)
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932792"></a>

## llvm::cl::OptionValueCopy::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 404 · prototype

```
OptionValueCopy & llvm::cl::OptionValueCopy::operator =(const OptionValueCopy &)
```

Явное объявление · строки 404–404

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1932793"></a>

## llvm::cl::OptionValueCopy::OptionValueCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 407 · function

```
llvm::cl::OptionValueCopy::OptionValueCopy()
```

AST · строки 407–407

```
407 Инициализирует — : Valid(false)
407 Пустое тело функции.
```

<a id="sym-1932794"></a>

## llvm::cl::OptionValueCopy::hasValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 409 · function

```
bool llvm::cl::OptionValueCopy::hasValue() const
```

AST · строки 409–409

```
409 Возвращает Valid
```

<a id="sym-1932795"></a>

## llvm::cl::OptionValueCopy::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 411 · function

```
const DataType & llvm::cl::OptionValueCopy::getValue() const
```

Границы Ctags · строки 411–414

```
412 Вызывает assert(Valid && "invalid option value")
413 Возвращает Value
```

<a id="sym-1932796"></a>

## llvm::cl::OptionValueCopy::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 416 · function

```
void llvm::cl::OptionValueCopy::setValue(const DataType & V)
```

AST · строки 416–419

```
417 Записывает в Valid значение true
418 Записывает в Value значение V
```

<a id="sym-1932797"></a>

## llvm::cl::OptionValueCopy::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 421 · function

```
bool llvm::cl::OptionValueCopy::compare(const DataType & V) const
```

AST · строки 421–421

```
421 Возвращает Valid && (Value != V)
```

<a id="sym-1932798"></a>

## llvm::cl::OptionValueCopy::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 423 · function

```
bool llvm::cl::OptionValueCopy::compare(const GenericOptionValue & V) const
```

AST · строки 423–429

```
424 Объявляет — const OptionValueCopy<DataType> &VC = static_cast<const OptionValueCopy<DataType> &>(V);
426 Если (!VC.hasValue())
427   Возвращает false
428 Возвращает compare(VC.getValue())
```

<a id="sym-1932799"></a>

## llvm::cl::OptionValueBase::~OptionValueBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 438 · prototype

```
llvm::cl::OptionValueBase::~OptionValueBase()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932800"></a>

## llvm::cl::OptionValueBase::OptionValueBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 439 · prototype

```
llvm::cl::OptionValueBase::OptionValueBase()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932801"></a>

## llvm::cl::OptionValueBase::OptionValueBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 440 · prototype

```
llvm::cl::OptionValueBase::OptionValueBase(const OptionValueBase &)
```

Явное объявление · строки 440–440

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932802"></a>

## llvm::cl::OptionValueBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 441 · prototype

```
OptionValueBase & llvm::cl::OptionValueBase::operator =(const OptionValueBase &)
```

Явное объявление · строки 441–441

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1932803"></a>

## llvm::cl::OptionValue::OptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 448 · prototype

```
llvm::cl::OptionValue::OptionValue()
```

Явное объявление · строки 448–448

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932804"></a>

## llvm::cl::OptionValue::OptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 450 · function

```
llvm::cl::OptionValue::OptionValue(const DataType & V)
```

Передаёт управление this->setValue с аргументами V. Сам вызов записан как отдельная инструкция.

AST · строки 450–450

```
450 Вызывает this->setValue(V)
```

<a id="sym-1932805"></a>

## llvm::cl::OptionValue::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 452 · function

```
OptionValue<DataType> & llvm::cl::OptionValue::operator =(const DT & V)
```

Границы Ctags · строки 452–455

```
453 Вызывает this->setValue(V)
454 Возвращает *this
```

<a id="sym-1932806"></a>

## llvm::cl::OptionValue::OptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 465 · function

```
llvm::cl::OptionValue::OptionValue()
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-1932807"></a>

## llvm::cl::OptionValue::OptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 467 · function

```
llvm::cl::OptionValue::OptionValue(const cl::boolOrDefault & V)
```

Передаёт управление this->setValue с аргументами V. Сам вызов записан как отдельная инструкция.

AST · строки 467–467

```
467 Вызывает this->setValue(V)
```

<a id="sym-1932808"></a>

## llvm::cl::OptionValue::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 468 · function

```
OptionValue<cl::boolOrDefault> & llvm::cl::OptionValue::operator =(const cl::boolOrDefault & V)
```

Границы Ctags · строки 468–471

```
469 Вызывает setValue(V)
470 Возвращает *this
```

<a id="sym-1932809"></a>

## llvm::cl::OptionValue::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 474 · prototype

```
void llvm::cl::OptionValue::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932810"></a>

## llvm::cl::OptionValue::OptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 481 · function

```
llvm::cl::OptionValue::OptionValue()
```

AST · строки 481–481

```
481 Пустое тело функции.
```

<a id="sym-1932811"></a>

## llvm::cl::OptionValue::OptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 483 · function

```
llvm::cl::OptionValue::OptionValue(const std::string & V)
```

Передаёт управление this->setValue с аргументами V. Сам вызов записан как отдельная инструкция.

AST · строки 483–483

```
483 Вызывает this->setValue(V)
```

<a id="sym-1932812"></a>

## llvm::cl::OptionValue::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 484 · function

```
OptionValue<std::string> & llvm::cl::OptionValue::operator =(const std::string & V)
```

Границы Ctags · строки 484–487

```
485 Вызывает setValue(V)
486 Возвращает *this
```

<a id="sym-1932813"></a>

## llvm::cl::OptionValue::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 490 · prototype

```
void llvm::cl::OptionValue::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1932814"></a>

## llvm::cl::ValuesClass::processValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 510 · prototype

```
void llvm::cl::ValuesClass::processValues(va_list Vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1932815"></a>

## llvm::cl::ValuesClass::ValuesClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 513 · function

```
llvm::cl::ValuesClass::ValuesClass(const char * EnumName,DataType Val,const char * Desc,va_list ValueArgs)
```

AST с фрагментами · строки 513–525

```
516 Вызывает Values.push_back(std::make_pair(EnumName, std::make_pair(Val, Desc)))
519 Цикл с условием — while (const char *enumName = va_arg(ValueArgs, const char *))
520   Объявляет — DataType EnumVal = static_cast<DataType>(va_arg(ValueArgs, int));
521   Объявляет — const char *EnumDesc = va_arg(ValueArgs, const char *);
522   Вызывает Values.push_back(std::make_pair(enumName, // Add value to value map std::make_pair(EnumVal, EnumDesc)))
```

<a id="sym-1932816"></a>

## llvm::cl::ValuesClass::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 527 · function

```
void llvm::cl::ValuesClass::apply(Opt & O) const
```

AST · строки 527–531

```
528 Цикл — for (size_t i = 0, e = Values.size(); i != e; ++i)
529   Вызывает O.getParser().addLiteralOption(Values[i].first, Values[i].second.first, Values[i].second.second)
```

<a id="sym-1932817"></a>

## llvm::cl::values

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 536 · function

```
ValuesClass<DataType> LLVM_END_WITH_NULL llvm::cl::values(const char * Arg,DataType Val,const char * Desc,...)
```

AST · строки 536–542

```
537 Объявляет — va_list ValueArgs;
538 Вызывает va_start(ValueArgs, Desc)
539 Объявляет — ValuesClass<DataType> Vals(Arg, Val, Desc, ValueArgs);
540 Вызывает va_end(ValueArgs)
541 Возвращает Vals
```

<a id="sym-1932818"></a>

## llvm::cl::generic_parser_base::GenericOptionInfo::GenericOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 560 · function

```
llvm::cl::generic_parser_base::GenericOptionInfo::GenericOptionInfo(const char * name,const char * helpStr)
```

AST · строки 560–561

```
561 Инициализирует — : Name(name), HelpStr(helpStr)
561 Пустое тело функции.
```

<a id="sym-1932819"></a>

## llvm::cl::generic_parser_base::generic_parser_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 567 · function

```
llvm::cl::generic_parser_base::generic_parser_base(Option & O)
```

AST · строки 567–567

```
567 Инициализирует — : Owner(O)
567 Пустое тело функции.
```

<a id="sym-1932820"></a>

## llvm::cl::generic_parser_base::~generic_parser_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 569 · function

```
llvm::cl::generic_parser_base::~generic_parser_base()
```

AST · строки 569–569

```
569 Пустое тело функции.
```

<a id="sym-1932821"></a>

## llvm::cl::generic_parser_base::getNumOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 574 · prototype

```
unsigned llvm::cl::generic_parser_base::getNumOptions() const
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932822"></a>

## llvm::cl::generic_parser_base::getOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 577 · prototype

```
const char * llvm::cl::generic_parser_base::getOption(unsigned N) const
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932823"></a>

## llvm::cl::generic_parser_base::getDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 580 · prototype

```
const char * llvm::cl::generic_parser_base::getDescription(unsigned N) const
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932824"></a>

## llvm::cl::generic_parser_base::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 583 · prototype

```
size_t llvm::cl::generic_parser_base::getOptionWidth(const Option & O) const
```

Комментарий исходника

```
Return the width of the option tag for printing...
```

<a id="sym-1932825"></a>

## llvm::cl::generic_parser_base::getOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 585 · prototype

```
const GenericOptionValue & llvm::cl::generic_parser_base::getOptionValue(unsigned N) const
```

Явное объявление · строки 585–585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1932826"></a>

## llvm::cl::generic_parser_base::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 590 · prototype

```
void llvm::cl::generic_parser_base::printOptionInfo(const Option & O,size_t GlobalWidth) const
```

Комментарий исходника

```
printOptionInfo - Print out information about this option.  The
to-be-maintained width is specified.
```

<a id="sym-1932827"></a>

## llvm::cl::generic_parser_base::printGenericOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 592 · prototype

```
void llvm::cl::generic_parser_base::printGenericOptionDiff(const Option & O,const GenericOptionValue & V,const GenericOptionValue & Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 604](symbols-1933.md#sym-1932828)

<a id="sym-1932828"></a>

## llvm::cl::generic_parser_base::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 601 · function

```
void llvm::cl::generic_parser_base::printOptionDiff(const Option & O,const AnyOptionValue & V,const AnyOptionValue & Default,size_t GlobalWidth) const
```

Передаёт управление printGenericOptionDiff с аргументами O, V, Default, GlobalWidth. Сам вызов записан как отдельная инструкция.

AST · строки 601–605

```
604 Вызывает printGenericOptionDiff(O, V, Default, GlobalWidth)
```

<a id="sym-1932829"></a>

## llvm::cl::generic_parser_base::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 607 · function

```
void llvm::cl::generic_parser_base::initialize()
```

AST · строки 607–607

```
607 Пустое тело функции.
```

<a id="sym-1932830"></a>

## llvm::cl::generic_parser_base::getExtraOptionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 609 · function

```
void llvm::cl::generic_parser_base::getExtraOptionNames(SmallVectorImpl<const char * > & OptionNames)
```

AST · строки 609–616

```
613 Если (!Owner.hasArgStr())
614   Цикл — for (unsigned i = 0, e = getNumOptions(); i != e; ++i)
615     Вызывает OptionNames.push_back(getOption(i))
```

<a id="sym-1932831"></a>

## llvm::cl::generic_parser_base::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 618 · function

```
enum:ValueExpected llvm::cl::generic_parser_base::getValueExpectedFlagDefault() const
```

AST · строки 618–634

```
630 Если (Owner.hasArgStr())
631   Возвращает ValueRequired
632 Иначе
633   Возвращает ValueDisallowed
```

<a id="sym-1932832"></a>

## llvm::cl::generic_parser_base::findOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 639 · prototype

```
unsigned llvm::cl::generic_parser_base::findOption(const char * Name)
```

Комментарий исходника

```
findOption - Return the option number corresponding to the specified
argument string.  If the option is not found, getNumOptions() is returned.
```

<a id="sym-1932833"></a>

## llvm::cl::parser::OptionInfo::OptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 655 · function

```
llvm::cl::parser::OptionInfo::OptionInfo(const char * name,DataType v,const char * helpStr)
```

AST · строки 655–656

```
656 Инициализирует — : GenericOptionInfo(name, helpStr), V(v)
656 Пустое тело функции.
```

<a id="sym-1932834"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 662 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 662–662

```
662 Инициализирует — : generic_parser_base(O)
662 Пустое тело функции.
```

<a id="sym-1932835"></a>

## llvm::cl::parser::getNumOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 666 · function

```
unsigned llvm::cl::parser::getNumOptions() const
```

AST · строки 666–666

```
666 Возвращает unsigned(Values.size())
```

<a id="sym-1932836"></a>

## llvm::cl::parser::getOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 667 · function

```
const char * llvm::cl::parser::getOption(unsigned N) const
```

AST · строки 667–667

```
667 Возвращает Values[N].Name
```

<a id="sym-1932837"></a>

## llvm::cl::parser::getDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 668 · function

```
const char * llvm::cl::parser::getDescription(unsigned N) const
```

AST · строки 668–670

```
669 Возвращает Values[N].HelpStr
```

<a id="sym-1932838"></a>

## llvm::cl::parser::getOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 673 · function

```
const GenericOptionValue & llvm::cl::parser::getOptionValue(unsigned N) const
```

Границы Ctags · строки 673–675

```
674 Возвращает Values[N].V
```

<a id="sym-1932839"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 678 · function

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,DataType & V)
```

AST · строки 678–692

```
679 Объявляет — StringRef ArgVal;
680 Если (Owner.hasArgStr())
681   Записывает в ArgVal значение Arg
682 Иначе
683   Записывает в ArgVal значение ArgName
685 Цикл — for (size_t i = 0, e = Values.size(); i != e; ++i)
686   Если (Values[i].Name == ArgVal)
687     Записывает в V значение Values[i].V.getValue()
688     Возвращает false
691 Возвращает O.error("Cannot find option named '" + ArgVal + "'!")
```

<a id="sym-1932840"></a>

## llvm::cl::parser::addLiteralOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 697 · function

```
void llvm::cl::parser::addLiteralOption(const char * Name,const DT & V,const char * HelpStr)
```

AST · строки 697–702

```
698 Вызывает assert(findOption(Name) == Values.size() && "Option already exists!")
699 Объявляет — OptionInfo X(Name, static_cast<DataType>(V), HelpStr);
700 Вызывает Values.push_back(X)
701 Вызывает AddLiteralOption(Owner, Name)
```

<a id="sym-1932841"></a>

## llvm::cl::parser::removeLiteralOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 706 · function

```
void llvm::cl::parser::removeLiteralOption(const char * Name)
```

AST · строки 706–710

```
707 Объявляет — unsigned N = findOption(Name);
708 Вызывает assert(N != Values.size() && "Option not found!")
709 Вызывает Values.erase(Values.begin() + N)
```

<a id="sym-1932842"></a>

## llvm::cl::basic_parser_impl::basic_parser_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 718 · function

```
llvm::cl::basic_parser_impl::basic_parser_impl(Option & O)
```

AST · строки 718–718

```
718 Пустое тело функции.
```

<a id="sym-1932843"></a>

## llvm::cl::basic_parser_impl::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 721 · function

```
enum:ValueExpected llvm::cl::basic_parser_impl::getValueExpectedFlagDefault() const
```

AST · строки 721–723

```
722 Возвращает ValueRequired
```

<a id="sym-1932844"></a>

## llvm::cl::basic_parser_impl::getExtraOptionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 725 · function

```
void llvm::cl::basic_parser_impl::getExtraOptionNames(SmallVectorImpl<const char * > &)
```

AST · строки 725–725

```
725 Пустое тело функции.
```

<a id="sym-1932845"></a>

## llvm::cl::basic_parser_impl::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 727 · function

```
void llvm::cl::basic_parser_impl::initialize()
```

AST · строки 727–727

```
727 Пустое тело функции.
```

<a id="sym-1932846"></a>

## llvm::cl::basic_parser_impl::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 730 · prototype

```
size_t llvm::cl::basic_parser_impl::getOptionWidth(const Option & O) const
```

Комментарий исходника

```
Return the width of the option tag for printing...
```

<a id="sym-1932847"></a>

## llvm::cl::basic_parser_impl::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 735 · prototype

```
void llvm::cl::basic_parser_impl::printOptionInfo(const Option & O,size_t GlobalWidth) const
```

Комментарий исходника

```
printOptionInfo - Print out information about this option.  The
to-be-maintained width is specified.
```

<a id="sym-1932848"></a>

## llvm::cl::basic_parser_impl::printOptionNoValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 739 · prototype

```
void llvm::cl::basic_parser_impl::printOptionNoValue(const Option & O,size_t GlobalWidth) const
```

Комментарий исходника

```
printOptionNoValue - Print a placeholder for options that don't yet support
printOptionDiff().
```

<a id="sym-1932849"></a>

## llvm::cl::basic_parser_impl::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 742 · function

```
const char * llvm::cl::basic_parser_impl::getValueName() const
```

AST · строки 742–742

```
742 Возвращает "value"
```

<a id="sym-1932850"></a>

## llvm::cl::basic_parser_impl::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 745 · prototype

```
void llvm::cl::basic_parser_impl::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932851"></a>

## llvm::cl::basic_parser_impl::~basic_parser_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 748 · prototype

```
llvm::cl::basic_parser_impl::~basic_parser_impl()
```

Явное объявление · строки 748–748

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1932852"></a>

## llvm::cl::basic_parser_impl::printOptionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 750 · prototype

```
void llvm::cl::basic_parser_impl::printOptionName(const Option & O,size_t GlobalWidth) const
```

Комментарий исходника

```
A helper for basic_parser::printOptionDiff.
```

<a id="sym-1932853"></a>

## llvm::cl::basic_parser::basic_parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 758 · function

```
llvm::cl::basic_parser::basic_parser(Option & O)
```

AST · строки 758–758

```
758 Инициализирует — : basic_parser_impl(O)
758 Пустое тело функции.
```

<a id="sym-1932854"></a>

## llvm::cl::basic_parser::~basic_parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 764 · function

```
llvm::cl::basic_parser::~basic_parser()
```

AST · строки 764–764

```
764 Пустое тело функции.
```

<a id="sym-1932855"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 772 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 772–772

```
772 Инициализирует — : basic_parser(O)
772 Пустое тело функции.
```

<a id="sym-1932856"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 775 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,bool & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932857"></a>

## llvm::cl::parser::initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 777 · function

```
void llvm::cl::parser::initialize()
```

AST · строки 777–777

```
777 Пустое тело функции.
```

<a id="sym-1932858"></a>

## llvm::cl::parser::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 779 · function

```
enum:ValueExpected llvm::cl::parser::getValueExpectedFlagDefault() const
```

AST · строки 779–781

```
780 Возвращает ValueOptional
```

<a id="sym-1932859"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 784 · function

```
const char * llvm::cl::parser::getValueName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 784–784

```
784 Возвращает nullptr
```

<a id="sym-1932860"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 786 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,bool V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932861"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 790 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932862"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 800 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 800–800

```
800 Инициализирует — : basic_parser(O)
800 Пустое тело функции.
```

<a id="sym-1932863"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 803 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,boolOrDefault & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932864"></a>

## llvm::cl::parser::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 805 · function

```
enum:ValueExpected llvm::cl::parser::getValueExpectedFlagDefault() const
```

AST · строки 805–807

```
806 Возвращает ValueOptional
```

<a id="sym-1932865"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 810 · function

```
const char * llvm::cl::parser::getValueName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 810–810

```
810 Возвращает nullptr
```

<a id="sym-1932866"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 812 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,boolOrDefault V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932867"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 816 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932868"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 826 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 826–826

```
826 Инициализирует — : basic_parser(O)
826 Пустое тело функции.
```

<a id="sym-1932869"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 829 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,int & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932870"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 832 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 832–832

```
832 Возвращает "int"
```

<a id="sym-1932871"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 834 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,int V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932872"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 838 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932873"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 848 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 848–848

```
848 Инициализирует — : basic_parser(O)
848 Пустое тело функции.
```

<a id="sym-1932874"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 851 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,unsigned & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932875"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 854 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 854–854

```
854 Возвращает "uint"
```

<a id="sym-1932876"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 856 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,unsigned V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932877"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 860 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932878"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 872 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 872–872

```
872 Инициализирует — : basic_parser(O)
872 Пустое тело функции.
```

<a id="sym-1932879"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 875 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,unsigned long long & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932880"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 879 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 879–879

```
879 Возвращает "uint"
```

<a id="sym-1932881"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 881 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,unsigned long long V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932882"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 885 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932883"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 895 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 895–895

```
895 Инициализирует — : basic_parser(O)
895 Пустое тело функции.
```

<a id="sym-1932884"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 898 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,double & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932885"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 901 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 901–901

```
901 Возвращает "number"
```

<a id="sym-1932886"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 903 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,double V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932887"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 907 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932888"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 917 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 917–917

```
917 Инициализирует — : basic_parser(O)
917 Пустое тело функции.
```

<a id="sym-1932889"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 920 · prototype

```
bool llvm::cl::parser::parse(Option & O,StringRef ArgName,StringRef Arg,float & Val)
```

Комментарий исходника

```
parse - Return true on error.
```

<a id="sym-1932890"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 923 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 923–923

```
923 Возвращает "number"
```

<a id="sym-1932891"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 925 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,float V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932892"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 929 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932893"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 939 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 939–939

```
939 Инициализирует — : basic_parser(O)
939 Пустое тело функции.
```

<a id="sym-1932894"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 942 · function

```
bool llvm::cl::parser::parse(Option &,StringRef,StringRef Arg,std::string & Value)
```

AST · строки 942–945

```
943 Записывает в Value значение Arg.str()
944 Возвращает false
```

<a id="sym-1932895"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 948 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 948–948

```
948 Возвращает "string"
```

<a id="sym-1932896"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 950 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,StringRef V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932897"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 954 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932898"></a>

## llvm::cl::parser::parser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 964 · function

```
llvm::cl::parser::parser(Option & O)
```

AST · строки 964–964

```
964 Инициализирует — : basic_parser(O)
964 Пустое тело функции.
```

<a id="sym-1932899"></a>

## llvm::cl::parser::parse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 967 · function

```
bool llvm::cl::parser::parse(Option &,StringRef,StringRef Arg,char & Value)
```

AST · строки 967–970

```
968 Записывает в Value значение Arg[0]
969 Возвращает false
```

<a id="sym-1932900"></a>

## llvm::cl::parser::getValueName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 973 · function

```
const char * llvm::cl::parser::getValueName() const
```

AST · строки 973–973

```
973 Возвращает "char"
```

<a id="sym-1932901"></a>

## llvm::cl::parser::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 975 · prototype

```
void llvm::cl::parser::printOptionDiff(const Option & O,char V,OptVal Default,size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1932902"></a>

## llvm::cl::parser::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 979 · prototype

```
void llvm::cl::parser::anchor()
```

Комментарий исходника

```
An out-of-line virtual method to provide a 'home' for this class.
```

<a id="sym-1932903"></a>

## llvm::cl::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 992 · function

```
void llvm::cl::printOptionDiff(const Option & O,const generic_parser_base & P,const DT & V,const OptionValue<DT> & Default,size_t GlobalWidth)
```

AST · строки 992–996

```
994 Объявляет — OptionValue<DT> OV = V;
995 Вызывает P.printOptionDiff(O, OV, Default, GlobalWidth)
```

<a id="sym-1932904"></a>

## llvm::cl::OptionDiffPrinter::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1001 · function

```
void llvm::cl::OptionDiffPrinter::print(const Option & O,const parser<ParserDT> & P,const ValDT &,const OptionValue<ValDT> &,size_t GlobalWidth)
```

Передаёт управление P.printOptionNoValue с аргументами O, GlobalWidth. Сам вызов записан как отдельная инструкция.

AST · строки 1001–1004

```
1003 Вызывает P.printOptionNoValue(O, GlobalWidth)
```

<a id="sym-1932905"></a>

## llvm::cl::OptionDiffPrinter::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1010 · function

```
void llvm::cl::OptionDiffPrinter::print(const Option & O,const parser<DT> & P,const DT & V,const OptionValue<DT> & Default,size_t GlobalWidth)
```

Передаёт управление P.printOptionDiff с аргументами O, V, Default, GlobalWidth. Сам вызов записан как отдельная инструкция.

AST · строки 1010–1013

```
1012 Вызывает P.printOptionDiff(O, V, Default, GlobalWidth)
```

<a id="sym-1932906"></a>

## llvm::cl::printOptionDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1019 · function

```
void llvm::cl::printOptionDiff(const Option & O,const basic_parser<typename ParserClass::parser_data_type> & P,const ValDT & V,const OptionValue<ValDT> & Default,size_t GlobalWidth)
```

AST · строки 1019–1027

```
1024 Объявляет — OptionDiffPrinter<typename ParserClass::parser_data_type, ValDT> printer;
1025 Вызывает printer.print(O, static_cast<const ParserClass &>(P), V, Default, GlobalWidth)
```

<a id="sym-1932907"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1036 · function

```
void llvm::cl::applicator::opt(const Mod & M,Opt & O)
```

Передаёт управление M.apply с аргументами O. Сам вызов записан как отдельная инструкция.

AST · строки 1036–1036

```
1036 Вызывает M.apply(O)
```

<a id="sym-1932908"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1041 · function

```
void llvm::cl::applicator::opt(const char * Str,Opt & O)
```

Передаёт управление O.setArgStr с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 1041–1043

```
1042 Вызывает O.setArgStr(Str)
```

<a id="sym-1932909"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1046 · function

```
void llvm::cl::applicator::opt(const char * Str,Opt & O)
```

Передаёт управление O.setArgStr с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 1046–1048

```
1047 Вызывает O.setArgStr(Str)
```

<a id="sym-1932910"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1051 · function

```
void llvm::cl::applicator::opt(const char * Str,Opt & O)
```

Передаёт управление O.setArgStr с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 1051–1053

```
1052 Вызывает O.setArgStr(Str)
```

<a id="sym-1932911"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1057 · function

```
void llvm::cl::applicator::opt(NumOccurrencesFlag N,Option & O)
```

Передаёт управление O.setNumOccurrencesFlag с аргументами N. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1059

```
1058 Вызывает O.setNumOccurrencesFlag(N)
```

<a id="sym-1932912"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1062 · function

```
void llvm::cl::applicator::opt(ValueExpected VE,Option & O)
```

Передаёт управление O.setValueExpectedFlag с аргументами VE. Сам вызов записан как отдельная инструкция.

AST · строки 1062–1062

```
1062 Вызывает O.setValueExpectedFlag(VE)
```

<a id="sym-1932913"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1065 · function

```
void llvm::cl::applicator::opt(OptionHidden OH,Option & O)
```

Передаёт управление O.setHiddenFlag с аргументами OH. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1065

```
1065 Вызывает O.setHiddenFlag(OH)
```

<a id="sym-1932914"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1068 · function

```
void llvm::cl::applicator::opt(FormattingFlags FF,Option & O)
```

Передаёт управление O.setFormattingFlag с аргументами FF. Сам вызов записан как отдельная инструкция.

AST · строки 1068–1068

```
1068 Вызывает O.setFormattingFlag(FF)
```

<a id="sym-1932915"></a>

## llvm::cl::applicator::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1071 · function

```
void llvm::cl::applicator::opt(MiscFlags MF,Option & O)
```

Передаёт управление O.setMiscFlag с аргументами MF. Сам вызов записан как отдельная инструкция.

AST · строки 1071–1071

```
1071 Вызывает O.setMiscFlag(MF)
```

<a id="sym-1932916"></a>

## llvm::cl::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1076 · function

```
void llvm::cl::apply(Opt * O,const Mod & M,const Mods &...Ms)
```

AST · строки 1076–1079

```
1077 Вызывает applicator<Mod>::opt(M, *O)
1078 Вызывает apply(O, Ms...)
```

<a id="sym-1932917"></a>

## llvm::cl::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1081 · function

```
void llvm::cl::apply(Opt * O,const Mod & M)
```

AST · строки 1081–1083

```
1082 Вызывает applicator<Mod>::opt(M, *O)
```

<a id="sym-1932918"></a>

## llvm::cl::opt_storage::check_location

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1097 · function

```
void llvm::cl::opt_storage::check_location() const
```

AST · строки 1097–1101

```
1098 Вызывает assert(Location && "cl::location(...) not specified for a command " "line option with external storage, " "or cl::init specified before cl::location()!!")
```

<a id="sym-1932919"></a>

## llvm::cl::opt_storage::opt_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1104 · function

```
llvm::cl::opt_storage::opt_storage()
```

AST · строки 1104–1104

```
1104 Инициализирует — : Location(nullptr)
1104 Пустое тело функции.
```

<a id="sym-1932920"></a>

## llvm::cl::opt_storage::setLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1106 · function

```
bool llvm::cl::opt_storage::setLocation(Option & O,DataType & L)
```

AST · строки 1106–1112

```
1107 Если (Location)
1108   Возвращает O.error("cl::location(x) specified more than once!")
1109 Записывает в Location значение &L
1110 Записывает в Default значение L
1111 Возвращает false
```

<a id="sym-1932921"></a>

## llvm::cl::opt_storage::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1114 · function

```
void llvm::cl::opt_storage::setValue(const T & V,bool initial=false)
```

AST · строки 1114–1119

```
1115 Вызывает check_location()
1116 Записывает в *Location значение V
1117 Если (initial)
1118   Записывает в Default значение V
```

<a id="sym-1932922"></a>

## llvm::cl::opt_storage::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1121 · function

```
DataType & llvm::cl::opt_storage::getValue()
```

Границы Ctags · строки 1121–1124

```
1122 Вызывает check_location()
1123 Возвращает *Location
```

<a id="sym-1932923"></a>

## llvm::cl::opt_storage::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1125 · function

```
const DataType & llvm::cl::opt_storage::getValue() const
```

Границы Ctags · строки 1125–1128

```
1126 Вызывает check_location()
1127 Возвращает *Location
```

<a id="sym-1932924"></a>

## llvm::cl::opt_storage::operator DataType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1130 · function

```
llvm::cl::opt_storage::operator DataType() const
```

Возвращает результат this->getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1130–1130

```
1130 Возвращает this->getValue()
```

<a id="sym-1932925"></a>

## llvm::cl::opt_storage::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1132 · function

```
const OptionValue<DataType> & llvm::cl::opt_storage::getDefault() const
```

Границы Ctags · строки 1132–1132

```
1132 Возвращает Default
```

<a id="sym-1932926"></a>

## llvm::cl::opt_storage::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1144 · function

```
void llvm::cl::opt_storage::setValue(const T & V,bool initial=false)
```

AST · строки 1144–1148

```
1145 Вызывает DataType::operator=(V)
1146 Если (initial)
1147   Записывает в Default значение V
```

<a id="sym-1932927"></a>

## llvm::cl::opt_storage::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1150 · function

```
DataType & llvm::cl::opt_storage::getValue()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1150–1150

```
1150 Возвращает *this
```

<a id="sym-1932928"></a>

## llvm::cl::opt_storage::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1151 · function

```
const DataType & llvm::cl::opt_storage::getValue() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1151–1151

```
1151 Возвращает *this
```

<a id="sym-1932929"></a>

## llvm::cl::opt_storage::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1153 · function

```
const OptionValue<DataType> & llvm::cl::opt_storage::getDefault() const
```

Границы Ctags · строки 1153–1153

```
1153 Возвращает Default
```

<a id="sym-1932930"></a>

## llvm::cl::opt_storage::opt_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1167 · function

```
llvm::cl::opt_storage::opt_storage()
```

AST · строки 1167–1167

```
1167 Инициализирует — : Value(DataType()), Default(DataType())
1167 Пустое тело функции.
```

<a id="sym-1932931"></a>

## llvm::cl::opt_storage::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1169 · function

```
void llvm::cl::opt_storage::setValue(const T & V,bool initial=false)
```

AST · строки 1169–1173

```
1170 Записывает в Value значение V
1171 Если (initial)
1172   Записывает в Default значение V
```

<a id="sym-1932932"></a>

## llvm::cl::opt_storage::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1174 · function

```
DataType & llvm::cl::opt_storage::getValue()
```

Границы Ctags · строки 1174–1174

```
1174 Возвращает Value
```

<a id="sym-1932933"></a>

## llvm::cl::opt_storage::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1175 · function

```
DataType llvm::cl::opt_storage::getValue() const
```

AST · строки 1175–1175

```
1175 Возвращает Value
```

<a id="sym-1932934"></a>

## llvm::cl::opt_storage::getDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1177 · function

```
const OptionValue<DataType> & llvm::cl::opt_storage::getDefault() const
```

Границы Ctags · строки 1177–1177

```
1177 Возвращает Default
```

<a id="sym-1932935"></a>

## llvm::cl::opt_storage::operator DataType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1179 · function

```
llvm::cl::opt_storage::operator DataType() const
```

Возвращает результат getValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1179–1179

```
1179 Возвращает getValue()
```

<a id="sym-1932936"></a>

## llvm::cl::opt_storage::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1182 · function

```
DataType llvm::cl::opt_storage::operator ->() const
```

AST · строки 1182–1182

```
1182 Возвращает Value
```

<a id="sym-1932937"></a>

## llvm::cl::opt::handleOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1195 · function

```
bool llvm::cl::opt::handleOccurrence(unsigned pos,StringRef ArgName,StringRef Arg)
```

AST с фрагментами · строки 1195–1204

```
1197 Объявляет — typename ParserClass::parser_data_type Val = typename ParserClass::parser_data_type();
1199 Если (Parser.parse(*this, ArgName, Arg, Val))
1200   Возвращает true
1201 Вызывает this->setValue(Val)
1202 Вызывает this->setPosition(pos)
1203 Возвращает false
```

<a id="sym-1932938"></a>

## llvm::cl::opt::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1206 · function

```
enum:ValueExpected llvm::cl::opt::getValueExpectedFlagDefault() const
```

Возвращает результат Parser.getValueExpectedFlagDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1208

```
1207 Возвращает Parser.getValueExpectedFlagDefault()
```

<a id="sym-1932939"></a>

## llvm::cl::opt::getExtraOptionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1210 · function

```
void llvm::cl::opt::getExtraOptionNames(SmallVectorImpl<const char * > & OptionNames)
```

Возвращает результат Parser.getExtraOptionNames с аргументами OptionNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1212

```
1211 Возвращает Parser.getExtraOptionNames(OptionNames)
```

<a id="sym-1932940"></a>

## llvm::cl::opt::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1215 · function

```
size_t llvm::cl::opt::getOptionWidth() const
```

Возвращает результат Parser.getOptionWidth с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1217

```
1216 Возвращает Parser.getOptionWidth(*this)
```

<a id="sym-1932941"></a>

## llvm::cl::opt::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1218 · function

```
void llvm::cl::opt::printOptionInfo(size_t GlobalWidth) const
```

Передаёт управление Parser.printOptionInfo с аргументами *this, GlobalWidth. Сам вызов записан как отдельная инструкция.

AST · строки 1218–1220

```
1219 Вызывает Parser.printOptionInfo(*this, GlobalWidth)
```

<a id="sym-1932942"></a>

## llvm::cl::opt::printOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1222 · function

```
void llvm::cl::opt::printOptionValue(size_t GlobalWidth,bool Force) const
```

AST · строки 1222–1227

```
1223 Если (Force || this->getDefault().compare(this->getValue()))
1224   Вызывает cl::printOptionDiff<ParserClass>(*this, Parser, this->getValue(), this->getDefault(), GlobalWidth)
```

<a id="sym-1932943"></a>

## llvm::cl::opt::done

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1229 · function

```
void llvm::cl::opt::done()
```

AST · строки 1229–1232

```
1230 Вызывает addArgument()
1231 Вызывает Parser.initialize()
```

<a id="sym-1932944"></a>

## llvm::cl::opt::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1235 · prototype

```
llvm::cl::opt::opt(const opt &)
```

Явное объявление · строки 1235–1235

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932945"></a>

## llvm::cl::opt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1236 · prototype

```
opt & llvm::cl::opt::operator =(const opt &)
```

Явное объявление · строки 1236–1236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932946"></a>

## llvm::cl::opt::setInitialValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1240 · function

```
void llvm::cl::opt::setInitialValue(const DataType & V)
```

Передаёт управление this->setValue с аргументами V, true. Сам вызов записан как отдельная инструкция.

AST · строки 1240–1240

```
1240 Вызывает this->setValue(V, true)
```

<a id="sym-1932947"></a>

## llvm::cl::opt::getParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1242 · function

```
ParserClass & llvm::cl::opt::getParser()
```

Границы Ctags · строки 1242–1242

```
1242 Возвращает Parser
```

<a id="sym-1932948"></a>

## llvm::cl::opt::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1244 · function

```
DataType & llvm::cl::opt::operator =(const T & Val)
```

Границы Ctags · строки 1244–1247

```
1245 Вызывает this->setValue(Val)
1246 Возвращает this->getValue()
```

<a id="sym-1932949"></a>

## llvm::cl::opt::opt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1250 · function

```
llvm::cl::opt::opt(const Mods &...Ms)
```

AST · строки 1250–1254

```
1251 Инициализирует — : Option(Optional, NotHidden), Parser(*this)
1252 Вызывает apply(this, Ms...)
1253 Вызывает done()
```

<a id="sym-1932950"></a>

## llvm::cl::list_storage::list_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1274 · function

```
llvm::cl::list_storage::list_storage()
```

AST · строки 1274–1274

```
1274 Инициализирует — : Location(0)
1274 Пустое тело функции.
```

<a id="sym-1932951"></a>

## llvm::cl::list_storage::setLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1276 · function

```
bool llvm::cl::list_storage::setLocation(Option & O,StorageClass & L)
```

AST · строки 1276–1281

```
1277 Если (Location)
1278   Возвращает O.error("cl::location(x) specified more than once!")
1279 Записывает в Location значение &L
1280 Возвращает false
```

<a id="sym-1932952"></a>

## llvm::cl::list_storage::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1283 · function

```
void llvm::cl::list_storage::addValue(const T & V)
```

AST · строки 1283–1287

```
1284 Вызывает assert(Location != 0 && "cl::location(...) not specified for a command " "line option with external storage!")
1286 Вызывает Location->push_back(V)
```

<a id="sym-1932953"></a>

## llvm::cl::list_storage::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1304 · function

```
iterator llvm::cl::list_storage::begin()
```

Возвращает результат Storage.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1304

```
1304 Возвращает Storage.begin()
```

<a id="sym-1932954"></a>

## llvm::cl::list_storage::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1305 · function

```
iterator llvm::cl::list_storage::end()
```

Возвращает результат Storage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1305–1305

```
1305 Возвращает Storage.end()
```

<a id="sym-1932955"></a>

## llvm::cl::list_storage::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1308 · function

```
const_iterator llvm::cl::list_storage::begin() const
```

Возвращает результат Storage.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1308–1308

```
1308 Возвращает Storage.begin()
```

<a id="sym-1932956"></a>

## llvm::cl::list_storage::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1309 · function

```
const_iterator llvm::cl::list_storage::end() const
```

Возвращает результат Storage.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1309

```
1309 Возвращает Storage.end()
```

<a id="sym-1932957"></a>

## llvm::cl::list_storage::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1312 · function

```
size_type llvm::cl::list_storage::size() const
```

Возвращает результат Storage.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1312–1312

```
1312 Возвращает Storage.size()
```

<a id="sym-1932958"></a>

## llvm::cl::list_storage::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1314 · function

```
bool llvm::cl::list_storage::empty() const
```

Возвращает результат Storage.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1314

```
1314 Возвращает Storage.empty()
```

<a id="sym-1932959"></a>

## llvm::cl::list_storage::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1316 · function

```
void llvm::cl::list_storage::push_back(const DataType & value)
```

Передаёт управление Storage.push_back с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1316–1316

```
1316 Вызывает Storage.push_back(value)
```

<a id="sym-1932960"></a>

## llvm::cl::list_storage::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1317 · function

```
void llvm::cl::list_storage::push_back(DataType && value)
```

Передаёт управление Storage.push_back с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1317–1317

```
1317 Вызывает Storage.push_back(value)
```

<a id="sym-1932961"></a>

## llvm::cl::list_storage::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1321 · function

```
reference llvm::cl::list_storage::operator [](size_type pos)
```

Возвращает результат индексирования Storage значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

AST · строки 1321–1321

```
1321 Возвращает Storage[pos]
```

<a id="sym-1932962"></a>

## llvm::cl::list_storage::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1322 · function

```
const_reference llvm::cl::list_storage::operator [](size_type pos) const
```

Возвращает результат индексирования Storage значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа Storage.

AST · строки 1322–1322

```
1322 Возвращает Storage[pos]
```

<a id="sym-1932963"></a>

## llvm::cl::list_storage::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1324 · function

```
iterator llvm::cl::list_storage::erase(const_iterator pos)
```

Возвращает результат Storage.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1324

```
1324 Возвращает Storage.erase(pos)
```

<a id="sym-1932964"></a>

## llvm::cl::list_storage::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1325 · function

```
iterator llvm::cl::list_storage::erase(const_iterator first,const_iterator last)
```

Возвращает результат Storage.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1325–1327

```
1326 Возвращает Storage.erase(first, last)
```

<a id="sym-1932965"></a>

## llvm::cl::list_storage::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1329 · function

```
iterator llvm::cl::list_storage::erase(iterator pos)
```

Возвращает результат Storage.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1329–1329

```
1329 Возвращает Storage.erase(pos)
```

<a id="sym-1932966"></a>

## llvm::cl::list_storage::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1330 · function

```
iterator llvm::cl::list_storage::erase(iterator first,iterator last)
```

Возвращает результат Storage.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1330–1332

```
1331 Возвращает Storage.erase(first, last)
```

<a id="sym-1932967"></a>

## llvm::cl::list_storage::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1334 · function

```
iterator llvm::cl::list_storage::insert(const_iterator pos,const DataType & value)
```

Возвращает результат Storage.insert с аргументами pos, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1334–1336

```
1335 Возвращает Storage.insert(pos, value)
```

<a id="sym-1932968"></a>

## llvm::cl::list_storage::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1337 · function

```
iterator llvm::cl::list_storage::insert(const_iterator pos,DataType && value)
```

Возвращает результат Storage.insert с аргументами pos, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1339

```
1338 Возвращает Storage.insert(pos, value)
```

<a id="sym-1932969"></a>

## llvm::cl::list_storage::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1341 · function

```
iterator llvm::cl::list_storage::insert(iterator pos,const DataType & value)
```

Возвращает результат Storage.insert с аргументами pos, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1343

```
1342 Возвращает Storage.insert(pos, value)
```

<a id="sym-1932970"></a>

## llvm::cl::list_storage::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1344 · function

```
iterator llvm::cl::list_storage::insert(iterator pos,DataType && value)
```

Возвращает результат Storage.insert с аргументами pos, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1344–1346

```
1345 Возвращает Storage.insert(pos, value)
```

<a id="sym-1932971"></a>

## llvm::cl::list_storage::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1348 · function

```
reference llvm::cl::list_storage::front()
```

Возвращает результат Storage.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1348

```
1348 Возвращает Storage.front()
```

<a id="sym-1932972"></a>

## llvm::cl::list_storage::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1349 · function

```
const_reference llvm::cl::list_storage::front() const
```

Возвращает результат Storage.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1349–1349

```
1349 Возвращает Storage.front()
```

<a id="sym-1932973"></a>

## llvm::cl::list_storage::operator std::vector<DataType>&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1351 · function

```
llvm::cl::list_storage::operator std::vector<DataType>&()
```

Границы Ctags · строки 1351–1351

```
1351 Возвращает Storage
```

<a id="sym-1932974"></a>

## llvm::cl::list_storage::operator ArrayRef<DataType>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1352 · function

```
llvm::cl::list_storage::operator ArrayRef<DataType>()
```

Границы Ctags · строки 1352–1352

```
1352 Возвращает Storage
```

<a id="sym-1932975"></a>

## llvm::cl::list_storage::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1353 · function

```
std::vector<DataType> * llvm::cl::list_storage::operator &()
```

Применяет унарный оператор & к Storage и возвращает результат.

AST · строки 1353–1353

```
1353 Возвращает &Storage
```

<a id="sym-1932976"></a>

## llvm::cl::list_storage::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1354 · function

```
const std::vector<DataType> * llvm::cl::list_storage::operator &() const
```

Применяет унарный оператор & к Storage и возвращает результат.

AST · строки 1354–1354

```
1354 Возвращает &Storage
```

<a id="sym-1932977"></a>

## llvm::cl::list_storage::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1356 · function

```
void llvm::cl::list_storage::addValue(const T & V)
```

Передаёт управление Storage.push_back с аргументами V. Сам вызов записан как отдельная инструкция.

AST · строки 1356–1356

```
1356 Вызывает Storage.push_back(V)
```

<a id="sym-1932978"></a>

## llvm::cl::list::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1368 · function

```
enum:ValueExpected llvm::cl::list::getValueExpectedFlagDefault() const
```

Возвращает результат Parser.getValueExpectedFlagDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1370

```
1369 Возвращает Parser.getValueExpectedFlagDefault()
```

<a id="sym-1932979"></a>

## llvm::cl::list::getExtraOptionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1372 · function

```
void llvm::cl::list::getExtraOptionNames(SmallVectorImpl<const char * > & OptionNames)
```

Возвращает результат Parser.getExtraOptionNames с аргументами OptionNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1372–1374

```
1373 Возвращает Parser.getExtraOptionNames(OptionNames)
```

<a id="sym-1932980"></a>

## llvm::cl::list::handleOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1376 · function

```
bool llvm::cl::list::handleOccurrence(unsigned pos,StringRef ArgName,StringRef Arg)
```

AST с фрагментами · строки 1376–1386

```
1378 Объявляет — typename ParserClass::parser_data_type Val = typename ParserClass::parser_data_type();
1380 Если (Parser.parse(*this, ArgName, Arg, Val))
1381   Возвращает true
1382 Вызывает list_storage<DataType, StorageClass>::addValue(Val)
1383 Вызывает setPosition(pos)
1384 Вызывает Positions.push_back(pos)
1385 Возвращает false
```

<a id="sym-1932981"></a>

## llvm::cl::list::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1389 · function

```
size_t llvm::cl::list::getOptionWidth() const
```

Возвращает результат Parser.getOptionWidth с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1389–1391

```
1390 Возвращает Parser.getOptionWidth(*this)
```

<a id="sym-1932982"></a>

## llvm::cl::list::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1392 · function

```
void llvm::cl::list::printOptionInfo(size_t GlobalWidth) const
```

Передаёт управление Parser.printOptionInfo с аргументами *this, GlobalWidth. Сам вызов записан как отдельная инструкция.

AST · строки 1392–1394

```
1393 Вызывает Parser.printOptionInfo(*this, GlobalWidth)
```

<a id="sym-1932983"></a>

## llvm::cl::list::printOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1397 · function

```
void llvm::cl::list::printOptionValue(size_t,bool) const
```

AST · строки 1397–1398

```
1397 Пустое тело функции.
```

<a id="sym-1932984"></a>

## llvm::cl::list::done

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1400 · function

```
void llvm::cl::list::done()
```

AST · строки 1400–1403

```
1401 Вызывает addArgument()
1402 Вызывает Parser.initialize()
```

<a id="sym-1932985"></a>

## llvm::cl::list::list

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1406 · prototype

```
llvm::cl::list::list(const list &)
```

Явное объявление · строки 1406–1406

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1932986"></a>

## llvm::cl::list::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1407 · prototype

```
list & llvm::cl::list::operator =(const list &)
```

Явное объявление · строки 1407–1407

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1932987"></a>

## llvm::cl::list::getParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1410 · function

```
ParserClass & llvm::cl::list::getParser()
```

Границы Ctags · строки 1410–1410

```
1410 Возвращает Parser
```

<a id="sym-1932988"></a>

## llvm::cl::list::getPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1412 · function

```
unsigned llvm::cl::list::getPosition(unsigned optnum) const
```

AST · строки 1412–1415

```
1413 Вызывает assert(optnum < this->size() && "Invalid option index")
1414 Возвращает Positions[optnum]
```

<a id="sym-1932989"></a>

## llvm::cl::list::setNumAdditionalVals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1417 · function

```
void llvm::cl::list::setNumAdditionalVals(unsigned n)
```

Передаёт управление Option::setNumAdditionalVals с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1417–1417

```
1417 Вызывает Option::setNumAdditionalVals(n)
```

<a id="sym-1932990"></a>

## llvm::cl::list::list

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1420 · function

```
llvm::cl::list::list(const Mods &...Ms)
```

AST · строки 1420–1424

```
1421 Инициализирует — : Option(ZeroOrMore, NotHidden), Parser(*this)
1422 Вызывает apply(this, Ms...)
1423 Вызывает done()
```

<a id="sym-1932991"></a>

## llvm::cl::multi_val::multi_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1430 · function

```
llvm::cl::multi_val::multi_val(unsigned N)
```

AST · строки 1430–1430

```
1430 Инициализирует — : AdditionalVals(N)
1430 Пустое тело функции.
```

<a id="sym-1932992"></a>

## llvm::cl::multi_val::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1433 · function

```
void llvm::cl::multi_val::apply(list<D,S,P> & L) const
```

Передаёт управление L.setNumAdditionalVals с аргументами AdditionalVals. Сам вызов записан как отдельная инструкция.

AST · строки 1433–1435

```
1434 Вызывает L.setNumAdditionalVals(AdditionalVals)
```

<a id="sym-1932993"></a>

## llvm::cl::bits_storage::Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1448 · function

```
unsigned llvm::cl::bits_storage::Bit(const T & V)
```

AST · строки 1448–1453

```
1449 Объявляет — unsigned BitPos = reinterpret_cast<unsigned>(V);
1450 Вызывает assert(BitPos < sizeof(unsigned) * CHAR_BIT && "enum exceeds width of bit vector!")
1452 Возвращает 1 << BitPos
```

<a id="sym-1932994"></a>

## llvm::cl::bits_storage::bits_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1456 · function

```
llvm::cl::bits_storage::bits_storage()
```

AST · строки 1456–1456

```
1456 Инициализирует — : Location(nullptr)
1456 Пустое тело функции.
```

<a id="sym-1932995"></a>

## llvm::cl::bits_storage::setLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1458 · function

```
bool llvm::cl::bits_storage::setLocation(Option & O,unsigned & L)
```

AST · строки 1458–1463

```
1459 Если (Location)
1460   Возвращает O.error("cl::location(x) specified more than once!")
1461 Записывает в Location значение &L
1462 Возвращает false
```

<a id="sym-1932996"></a>

## llvm::cl::bits_storage::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1465 · function

```
void llvm::cl::bits_storage::addValue(const T & V)
```

AST · строки 1465–1469

```
1466 Вызывает assert(Location != 0 && "cl::location(...) not specified for a command " "line option with external storage!")
1468 Обновляет *Location операцией |= с Bit(V)
```

<a id="sym-1932997"></a>

## llvm::cl::bits_storage::getBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1471 · function

```
unsigned llvm::cl::bits_storage::getBits()
```

AST · строки 1471–1471

```
1471 Возвращает *Location
```

<a id="sym-1932998"></a>

## llvm::cl::bits_storage::isSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1473 · function

```
bool llvm::cl::bits_storage::isSet(const T & V)
```

AST · строки 1473–1475

```
1474 Возвращает (*Location & Bit(V)) != 0
```

<a id="sym-1932999"></a>

## llvm::cl::bits_storage::Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1484 · function

```
unsigned llvm::cl::bits_storage::Bit(const T & V)
```

AST · строки 1484–1489

```
1485 Объявляет — unsigned BitPos = (unsigned)V;
1486 Вызывает assert(BitPos < sizeof(unsigned) * CHAR_BIT && "enum exceeds width of bit vector!")
1488 Возвращает 1 << BitPos
```

<a id="sym-1933000"></a>

## llvm::cl::bits_storage::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1492 · function

```
void llvm::cl::bits_storage::addValue(const T & V)
```

AST · строки 1492–1492

```
1492 Обновляет Bits операцией |= с Bit(V)
```

