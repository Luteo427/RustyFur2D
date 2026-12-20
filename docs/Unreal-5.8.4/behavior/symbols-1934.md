# Записи 1933001–1934000

[По модулям](README.md) · [Предыдущий том](symbols-1933.md) · [Следующий том](symbols-1935.md)

<a id="sym-1933001"></a>

## llvm::cl::bits_storage::getBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1494 · function

```
unsigned llvm::cl::bits_storage::getBits()
```

AST · строки 1494–1494

```
1494 Возвращает Bits
```

<a id="sym-1933002"></a>

## llvm::cl::bits_storage::isSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1496 · function

```
bool llvm::cl::bits_storage::isSet(const T & V)
```

AST · строки 1496–1496

```
1496 Возвращает (Bits & Bit(V)) != 0
```

<a id="sym-1933003"></a>

## llvm::cl::bits::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1508 · function

```
enum:ValueExpected llvm::cl::bits::getValueExpectedFlagDefault() const
```

Возвращает результат Parser.getValueExpectedFlagDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1510

```
1509 Возвращает Parser.getValueExpectedFlagDefault()
```

<a id="sym-1933004"></a>

## llvm::cl::bits::getExtraOptionNames

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1512 · function

```
void llvm::cl::bits::getExtraOptionNames(SmallVectorImpl<const char * > & OptionNames)
```

Возвращает результат Parser.getExtraOptionNames с аргументами OptionNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1512–1514

```
1513 Возвращает Parser.getExtraOptionNames(OptionNames)
```

<a id="sym-1933005"></a>

## llvm::cl::bits::handleOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1516 · function

```
bool llvm::cl::bits::handleOccurrence(unsigned pos,StringRef ArgName,StringRef Arg)
```

AST с фрагментами · строки 1516–1526

```
1518 Объявляет — typename ParserClass::parser_data_type Val = typename ParserClass::parser_data_type();
1520 Если (Parser.parse(*this, ArgName, Arg, Val))
1521   Возвращает true
1522 Вызывает this->addValue(Val)
1523 Вызывает setPosition(pos)
1524 Вызывает Positions.push_back(pos)
1525 Возвращает false
```

<a id="sym-1933006"></a>

## llvm::cl::bits::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1529 · function

```
size_t llvm::cl::bits::getOptionWidth() const
```

Возвращает результат Parser.getOptionWidth с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1531

```
1530 Возвращает Parser.getOptionWidth(*this)
```

<a id="sym-1933007"></a>

## llvm::cl::bits::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1532 · function

```
void llvm::cl::bits::printOptionInfo(size_t GlobalWidth) const
```

Передаёт управление Parser.printOptionInfo с аргументами *this, GlobalWidth. Сам вызов записан как отдельная инструкция.

AST · строки 1532–1534

```
1533 Вызывает Parser.printOptionInfo(*this, GlobalWidth)
```

<a id="sym-1933008"></a>

## llvm::cl::bits::printOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1537 · function

```
void llvm::cl::bits::printOptionValue(size_t,bool) const
```

AST · строки 1537–1538

```
1537 Пустое тело функции.
```

<a id="sym-1933009"></a>

## llvm::cl::bits::done

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1540 · function

```
void llvm::cl::bits::done()
```

AST · строки 1540–1543

```
1541 Вызывает addArgument()
1542 Вызывает Parser.initialize()
```

<a id="sym-1933010"></a>

## llvm::cl::bits::bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1546 · prototype

```
llvm::cl::bits::bits(const bits &)
```

Явное объявление · строки 1546–1546

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933011"></a>

## llvm::cl::bits::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1547 · prototype

```
bits & llvm::cl::bits::operator =(const bits &)
```

Явное объявление · строки 1547–1547

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933012"></a>

## llvm::cl::bits::getParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1550 · function

```
ParserClass & llvm::cl::bits::getParser()
```

Границы Ctags · строки 1550–1550

```
1550 Возвращает Parser
```

<a id="sym-1933013"></a>

## llvm::cl::bits::getPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1552 · function

```
unsigned llvm::cl::bits::getPosition(unsigned optnum) const
```

AST · строки 1552–1555

```
1553 Вызывает assert(optnum < this->size() && "Invalid option index")
1554 Возвращает Positions[optnum]
```

<a id="sym-1933014"></a>

## llvm::cl::bits::bits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1558 · function

```
llvm::cl::bits::bits(const Mods &...Ms)
```

AST · строки 1558–1562

```
1559 Инициализирует — : Option(ZeroOrMore, NotHidden), Parser(*this)
1560 Вызывает apply(this, Ms...)
1561 Вызывает done()
```

<a id="sym-1933015"></a>

## llvm::cl::alias::handleOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1571 · function

```
bool llvm::cl::alias::handleOccurrence(unsigned pos,StringRef,StringRef Arg)
```

Возвращает результат AliasFor->handleOccurrence с аргументами pos, AliasFor->ArgStr, Arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1571–1574

```
1573 Возвращает AliasFor->handleOccurrence(pos, AliasFor->ArgStr, Arg)
```

<a id="sym-1933016"></a>

## llvm::cl::alias::addOccurrence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1575 · function

```
bool llvm::cl::alias::addOccurrence(unsigned pos,StringRef,StringRef Value,bool MultiArg=false)
```

Возвращает результат AliasFor->addOccurrence с аргументами pos, AliasFor->ArgStr, Value, MultiArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1575–1578

```
1577 Возвращает AliasFor->addOccurrence(pos, AliasFor->ArgStr, Value, MultiArg)
```

<a id="sym-1933017"></a>

## llvm::cl::alias::getOptionWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1580 · prototype

```
size_t llvm::cl::alias::getOptionWidth() const
```

Комментарий исходника

```
Handle printing stuff...
```

<a id="sym-1933018"></a>

## llvm::cl::alias::printOptionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1581 · prototype

```
void llvm::cl::alias::printOptionInfo(size_t GlobalWidth) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933019"></a>

## llvm::cl::alias::printOptionValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1584 · function

```
void llvm::cl::alias::printOptionValue(size_t,bool) const
```

AST · строки 1584–1585

```
1584 Пустое тело функции.
```

<a id="sym-1933020"></a>

## llvm::cl::alias::getValueExpectedFlagDefault

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1587 · function

```
ValueExpected llvm::cl::alias::getValueExpectedFlagDefault() const
```

Возвращает результат AliasFor->getValueExpectedFlag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1587–1589

```
1588 Возвращает AliasFor->getValueExpectedFlag()
```

<a id="sym-1933021"></a>

## llvm::cl::alias::done

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1591 · function

```
void llvm::cl::alias::done()
```

AST · строки 1591–1597

```
1592 Если (!hasArgStr())
1593   Вызывает error("cl::alias must have argument name specified!")
1594 Если (!AliasFor)
1595   Вызывает error("cl::alias must have an cl::aliasopt(option) specified!")
1596 Вызывает addArgument()
```

<a id="sym-1933022"></a>

## llvm::cl::alias::alias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1600 · prototype

```
llvm::cl::alias::alias(const alias &)
```

Явное объявление · строки 1600–1600

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933023"></a>

## llvm::cl::alias::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1601 · prototype

```
alias & llvm::cl::alias::operator =(const alias &)
```

Явное объявление · строки 1601–1601

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933024"></a>

## llvm::cl::alias::setAliasFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1604 · function

```
void llvm::cl::alias::setAliasFor(Option & O)
```

AST · строки 1604–1608

```
1605 Если (AliasFor)
1606   Вызывает error("cl::alias must only have one cl::aliasopt(...) specified!")
1607 Записывает в AliasFor значение &O
```

<a id="sym-1933025"></a>

## llvm::cl::alias::alias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1611 · function

```
llvm::cl::alias::alias(const Mods &...Ms)
```

AST · строки 1611–1615

```
1612 Инициализирует — : Option(Optional, Hidden), AliasFor(nullptr)
1613 Вызывает apply(this, Ms...)
1614 Вызывает done()
```

<a id="sym-1933026"></a>

## llvm::cl::aliasopt::aliasopt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1621 · function

```
llvm::cl::aliasopt::aliasopt(Option & O)
```

AST · строки 1621–1621

```
1621 Инициализирует — : Opt(O)
1621 Пустое тело функции.
```

<a id="sym-1933027"></a>

## llvm::cl::aliasopt::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1622 · function

```
void llvm::cl::aliasopt::apply(alias & A) const
```

Передаёт управление A.setAliasFor с аргументами Opt. Сам вызов записан как отдельная инструкция.

AST · строки 1622–1622

```
1622 Вызывает A.setAliasFor(Opt)
```

<a id="sym-1933028"></a>

## llvm::cl::extrahelp::extrahelp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1631 · prototype

```
llvm::cl::extrahelp::extrahelp(const char * help)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933029"></a>

## llvm::cl::PrintVersionMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1634 · prototype

```
void llvm::cl::PrintVersionMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933030"></a>

## llvm::cl::PrintHelpMessage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1643 · prototype

```
void llvm::cl::PrintHelpMessage(bool Hidden=false,bool Categorized=false)
```

Комментарий исходника

```
This function just prints the help message, exactly the same way as if the
-help or -help-hidden option had been given on the command line.

NOTE: THIS FUNCTION TERMINATES THE PROGRAM!

\param Hidden if true will print hidden options
\param Categorized if true print options in categories
```

<a id="sym-1933031"></a>

## llvm::cl::getRegisteredOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1676 · prototype

```
StringMap<Option * > & llvm::cl::getRegisteredOptions()
```

Комментарий исходника

```
\brief Use this to get a StringMap to all registered named options
(e.g. -help). Note \p Map Should be an empty StringMap.

\return A reference to the StringMap used by the cl APIs to parse options.

Access to unnamed arguments (i.e. positional) are not provided because
it is expected that the client already has access to these.

Typical usage:
\code
main(int argc,char* argv[]) {
StringMap<llvm::cl::Option*> &opts = llvm::cl::getRegisteredOptions();
assert(opts.count("help") == 1)
opts["help"]->setDescription("Show alphabetical help information")
// More code
llvm::cl::ParseCommandLineOptions(argc,argv);
//More code
}
\endcode

This interface is useful for modifying options in libraries that are out of
the control of the client. The options should be modified before calling
llvm::cl::ParseCommandLineOptions().

Hopefully this API can be depricated soon. Any situation where options need
to be modified by tools or libraries should be handled by sane APIs rather
than just handing around a global list.
```

<a id="sym-1933032"></a>

## llvm::cl::TokenizeGNUCommandLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1694 · prototype

```
void llvm::cl::TokenizeGNUCommandLine(StringRef Source,StringSaver & Saver,SmallVectorImpl<const char * > & NewArgv,bool MarkEOLs=false)
```

Комментарий исходника

```
\brief Tokenizes a command line that can contain escapes and quotes.

The quoting rules match those used by GCC and other tools that use
libiberty's buildargv() or expandargv() utilities, and do not match bash.
They differ from buildargv() on treatment of backslashes that do not escape
a special character to make it possible to accept most Windows file paths.

\param [in] Source The string to be split on whitespace with quotes.
\param [in] Saver Delegates back to the caller for saving parsed strings.
\param [in] MarkEOLs true if tokenizing a response file and you want end of
lines and end of the response file to be marked with a nullptr string.
\param [out] NewArgv All parsed strings are appended to NewArgv.
```

<a id="sym-1933033"></a>

## llvm::cl::TokenizeWindowsCommandLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1709 · prototype

```
void llvm::cl::TokenizeWindowsCommandLine(StringRef Source,StringSaver & Saver,SmallVectorImpl<const char * > & NewArgv,bool MarkEOLs=false)
```

Комментарий исходника

```
\brief Tokenizes a Windows command line which may contain quotes and escaped
quotes.

See MSDN docs for CommandLineToArgvW for information on the quoting rules.
http://msdn.microsoft.com/en-us/library/windows/desktop/17w5ykft(v=vs.85).aspx

\param [in] Source The string to be split on whitespace with quotes.
\param [in] Saver Delegates back to the caller for saving parsed strings.
\param [in] MarkEOLs true if tokenizing a response file and you want end of
lines and end of the response file to be marked with a nullptr string.
\param [out] NewArgv All parsed strings are appended to NewArgv.
```

<a id="sym-1933034"></a>

## llvm::cl::ExpandResponseFiles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1733 · prototype

```
bool llvm::cl::ExpandResponseFiles(StringSaver & Saver,TokenizerCallback Tokenizer,SmallVectorImpl<const char * > & Argv,bool MarkEOLs=false)
```

Комментарий исходника

```
\brief Expand response files on a command line recursively using the given
StringSaver and tokenization strategy.  Argv should contain the command line
before expansion and will be modified in place. If requested, Argv will
also be populated with nullptrs indicating where each response file line
ends, which is useful for the "/link" argument that needs to consume all
remaining arguments only until the next end of line, when in a response
file.

\param [in] Saver Delegates back to the caller for saving parsed strings.
\param [in] Tokenizer Tokenization strategy. Typically Unix or Windows.
\param [in,out] Argv Command line into which to expand response files.
\param [in] MarkEOLs Mark end of lines and the end of the response file
with nullptrs in the Argv vector.
\return true if all @files were expanded successfully or there were none.
```

<a id="sym-1933035"></a>

## llvm::cl::HideUnrelatedOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1744 · prototype

```
void llvm::cl::HideUnrelatedOptions(cl::OptionCategory & Category)
```

Комментарий исходника

```
\brief Mark all options not part of this category as cl::ReallyHidden.

\param Category the category of options to keep displaying

Some tools (like clang-format) like to be able to hide all options that are
not specific to the tool. This function allows a tool to specify a single
option category to display in the -help output.
```

<a id="sym-1933036"></a>

## llvm::cl::HideUnrelatedOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CommandLine.h, строка 1753 · prototype

```
void llvm::cl::HideUnrelatedOptions(ArrayRef<const cl::OptionCategory * > Categories)
```

Комментарий исходника

```
\brief Mark all options not part of the categories as cl::ReallyHidden.

\param Categories the categories of options to keep displaying.

Some tools (like clang-format) like to be able to hide all options that are
not specific to the tool. This function allows a tool to specify a single
option category to display in the -help output.
```

<a id="sym-1933037"></a>

## llvm::zlib::isAvailable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Compression.h, строка 41 · prototype

```
bool llvm::zlib::isAvailable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933038"></a>

## llvm::zlib::compress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Compression.h, строка 43 · prototype

```
Status llvm::zlib::compress(StringRef InputBuffer,SmallVectorImpl<char> & CompressedBuffer,CompressionLevel Level=DefaultCompression)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933039"></a>

## llvm::zlib::uncompress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Compression.h, строка 46 · prototype

```
Status llvm::zlib::uncompress(StringRef InputBuffer,SmallVectorImpl<char> & UncompressedBuffer,size_t UncompressedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933040"></a>

## llvm::zlib::crc32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Compression.h, строка 50 · prototype

```
uint32_t llvm::zlib::crc32(StringRef Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933041"></a>

## ConvertUTF8toUTF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 135 · prototype

```
ConversionResult ConvertUTF8toUTF16(const UTF8 ** sourceStart,const UTF8 * sourceEnd,UTF16 ** targetStart,UTF16 * targetEnd,ConversionFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933042"></a>

## ConvertUTF8toUTF32Partial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 143 · prototype

```
ConversionResult ConvertUTF8toUTF32Partial(const UTF8 ** sourceStart,const UTF8 * sourceEnd,UTF32 ** targetStart,UTF32 * targetEnd,ConversionFlags flags)
```

Комментарий исходника

```
Convert a partial UTF8 sequence to UTF32.  If the sequence ends in an
incomplete code unit sequence, returns \c sourceExhausted.
```

<a id="sym-1933043"></a>

## ConvertUTF8toUTF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 151 · prototype

```
ConversionResult ConvertUTF8toUTF32(const UTF8 ** sourceStart,const UTF8 * sourceEnd,UTF32 ** targetStart,UTF32 * targetEnd,ConversionFlags flags)
```

Комментарий исходника

```
Convert a partial UTF8 sequence to UTF32.  If the sequence ends in an
incomplete code unit sequence, returns \c sourceIllegal.
```

<a id="sym-1933044"></a>

## ConvertUTF16toUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 155 · prototype

```
ConversionResult ConvertUTF16toUTF8(const UTF16 ** sourceStart,const UTF16 * sourceEnd,UTF8 ** targetStart,UTF8 * targetEnd,ConversionFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933045"></a>

## ConvertUTF32toUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 159 · prototype

```
ConversionResult ConvertUTF32toUTF8(const UTF32 ** sourceStart,const UTF32 * sourceEnd,UTF8 ** targetStart,UTF8 * targetEnd,ConversionFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933046"></a>

## ConvertUTF16toUTF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 163 · prototype

```
ConversionResult ConvertUTF16toUTF32(const UTF16 ** sourceStart,const UTF16 * sourceEnd,UTF32 ** targetStart,UTF32 * targetEnd,ConversionFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933047"></a>

## ConvertUTF32toUTF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 167 · prototype

```
ConversionResult ConvertUTF32toUTF16(const UTF32 ** sourceStart,const UTF32 * sourceEnd,UTF16 ** targetStart,UTF16 * targetEnd,ConversionFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933048"></a>

## isLegalUTF8Sequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 171 · prototype

```
Boolean isLegalUTF8Sequence(const UTF8 * source,const UTF8 * sourceEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933049"></a>

## isLegalUTF8String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 173 · prototype

```
Boolean isLegalUTF8String(const UTF8 ** source,const UTF8 * sourceEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933050"></a>

## getNumBytesForUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 175 · prototype

```
unsigned getNumBytesForUTF8(UTF8 firstByte)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933051"></a>

## llvm::ConvertUTF8toWide

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 198 · prototype

```
bool llvm::ConvertUTF8toWide(unsigned WideCharWidth,llvm::StringRef Source,char * & ResultPtr,const UTF8 * & ErrorPtr)
```

Комментарий исходника

```
Convert an UTF8 StringRef to UTF8, UTF16, or UTF32 depending on
WideCharWidth. The converted data is written to ResultPtr, which needs to
point to at least WideCharWidth * (Source.Size() + 1) bytes. On success,
ResultPtr will point one after the end of the copied string. On failure,
ResultPtr will not be changed, and ErrorPtr will be set to the location of
the first character which could not be converted.
\return true on success.
```

<a id="sym-1933052"></a>

## llvm::ConvertCodePointToUTF8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 211 · prototype

```
bool llvm::ConvertCodePointToUTF8(unsigned Source,char * & ResultPtr)
```

Комментарий исходника

```
Convert an Unicode code point to UTF8 sequence.

\param Source a Unicode code point.
\param [in,out] ResultPtr pointer to the output buffer, needs to be at least
\c UNI_MAX_UTF8_BYTES_PER_CODE_POINT bytes.  On success \c ResultPtr is
updated one past end of the converted sequence.

\returns true on success.
```

<a id="sym-1933053"></a>

## llvm::convertUTF8Sequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 228 · function

```
ConversionResult llvm::convertUTF8Sequence(const UTF8 ** source,const UTF8 * sourceEnd,UTF32 * target,ConversionFlags flags)
```

AST · строки 228–238

```
232 Если (*source == sourceEnd)
233   Возвращает sourceExhausted
234 Объявляет — unsigned size = getNumBytesForUTF8(**source);
235 Если ((ptrdiff_t)size > sourceEnd - *source)
236   Возвращает sourceExhausted
237 Возвращает ConvertUTF8toUTF32(source, *source + size, &target, target + 1, flags)
```

<a id="sym-1933054"></a>

## llvm::hasUTF16ByteOrderMark

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 244 · prototype

```
bool llvm::hasUTF16ByteOrderMark(ArrayRef<char> SrcBytes)
```

Комментарий исходника

```
Returns true if a blob of text starts with a UTF-16 big or little endian byte
order mark.
```

<a id="sym-1933055"></a>

## llvm::convertUTF16ToUTF8String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 253 · prototype

```
bool llvm::convertUTF16ToUTF8String(ArrayRef<char> SrcBytes,std::string & Out)
```

Комментарий исходника

```
Converts a stream of raw bytes assumed to be UTF16 into a UTF8 std::string.

\param [in] SrcBytes A buffer of what is assumed to be UTF-16 encoded text.
\param [out] Out Converted UTF-8 is stored here on success.
\returns true on success
```

<a id="sym-1933056"></a>

## llvm::convertUTF8ToUTF16String

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ConvertUTF.h, строка 260 · prototype

```
bool llvm::convertUTF8ToUTF16String(StringRef SrcUTF8,SmallVectorImpl<UTF16> & DstUTF16)
```

Комментарий исходника

```
Converts a UTF-8 string into a UTF-16 string with native endianness.

\returns true on success
```

<a id="sym-1933057"></a>

## llvm::CrashRecoveryContext::CrashRecoveryContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 49 · function

```
llvm::CrashRecoveryContext::CrashRecoveryContext()
```

AST · строки 49–49

```
49 Инициализирует — : Impl(nullptr), head(nullptr)
49 Пустое тело функции.
```

<a id="sym-1933058"></a>

## llvm::CrashRecoveryContext::~CrashRecoveryContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 50 · prototype

```
llvm::CrashRecoveryContext::~CrashRecoveryContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933059"></a>

## llvm::CrashRecoveryContext::registerCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 52 · prototype

```
void llvm::CrashRecoveryContext::registerCleanup(CrashRecoveryContextCleanup * cleanup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933060"></a>

## llvm::CrashRecoveryContext::unregisterCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 53 · prototype

```
void llvm::CrashRecoveryContext::unregisterCleanup(CrashRecoveryContextCleanup * cleanup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933061"></a>

## llvm::CrashRecoveryContext::Enable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 56 · prototype

```
void llvm::CrashRecoveryContext::Enable()
```

Комментарий исходника

```
\brief Enable crash recovery.
```

<a id="sym-1933062"></a>

## llvm::CrashRecoveryContext::Disable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 59 · prototype

```
void llvm::CrashRecoveryContext::Disable()
```

Комментарий исходника

```
\brief Disable crash recovery.
```

<a id="sym-1933063"></a>

## llvm::CrashRecoveryContext::GetCurrent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 63 · prototype

```
CrashRecoveryContext * llvm::CrashRecoveryContext::GetCurrent()
```

Комментарий исходника

```
\brief Return the active context, if the code is currently executing in a
thread which is in a protected context.
```

<a id="sym-1933064"></a>

## llvm::CrashRecoveryContext::isRecoveringFromCrash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 67 · prototype

```
bool llvm::CrashRecoveryContext::isRecoveringFromCrash()
```

Комментарий исходника

```
\brief Return true if the current thread is recovering from a
crash.
```

<a id="sym-1933065"></a>

## llvm::CrashRecoveryContext::RunSafely

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 77 · prototype

```
bool llvm::CrashRecoveryContext::RunSafely(function_ref<void ()> Fn)
```

Комментарий исходника

```
\brief Execute the provide callback function (with the given arguments) in
a protected context.

\return True if the function completed successfully, and false if the
function crashed (or HandleCrash was called explicitly). Clients should
make as little assumptions as possible about the program state when
RunSafely has returned false. Clients can use getBacktrace() to retrieve
the backtrace of the crash on failures.
```

<a id="sym-1933066"></a>

## llvm::CrashRecoveryContext::RunSafely

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 78 · function

```
bool llvm::CrashRecoveryContext::RunSafely(void (* Fn)(void *),void * UserData)
```

AST · строки 78–80

```
79 Возвращает RunSafely([&]() { Fn(UserData); })
```

<a id="sym-1933067"></a>

## llvm::CrashRecoveryContext::RunSafely::__anon0ad5f8f70102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 79 · function

```
llvm::CrashRecoveryContext::RunSafely::__anon0ad5f8f70102()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [&]
79 Вызывает Fn(UserData)
```

<a id="sym-1933068"></a>

## llvm::CrashRecoveryContext::RunSafelyOnThread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 90 · prototype

```
bool llvm::CrashRecoveryContext::RunSafelyOnThread(function_ref<void ()>,unsigned RequestedStackSize=0)
```

Комментарий исходника

```
\brief Execute the provide callback function (with the given arguments) in
a protected context which is run in another thread (optionally with a
requested stack size).

See RunSafely() and llvm_execute_on_thread().

On Darwin, if PRIO_DARWIN_BG is set on the calling thread, it will be
propagated to the new thread as well.
```

<a id="sym-1933069"></a>

## llvm::CrashRecoveryContext::RunSafelyOnThread

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 91 · function

```
bool llvm::CrashRecoveryContext::RunSafelyOnThread(void (* Fn)(void *),void * UserData,unsigned RequestedStackSize=0)
```

AST · строки 91–94

```
93 Возвращает RunSafelyOnThread([&]() { Fn(UserData); }, RequestedStackSize)
```

<a id="sym-1933070"></a>

## llvm::CrashRecoveryContext::RunSafelyOnThread::__anon0ad5f8f70202

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 93 · function

```
llvm::CrashRecoveryContext::RunSafelyOnThread::__anon0ad5f8f70202()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [&]
93 Вызывает Fn(UserData)
```

<a id="sym-1933071"></a>

## llvm::CrashRecoveryContext::HandleCrash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 98 · prototype

```
void llvm::CrashRecoveryContext::HandleCrash()
```

Комментарий исходника

```
\brief Explicitly trigger a crash recovery in the current process, and
return failure from RunSafely(). This function does not return.
```

<a id="sym-1933072"></a>

## llvm::CrashRecoveryContext::getBacktrace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 105 · prototype

```
const std::string & llvm::CrashRecoveryContext::getBacktrace() const
```

Комментарий исходника

```
\brief Return a string containing the backtrace where the crash was
detected; or empty if the backtrace wasn't recovered.

This function is only valid when a crash has been detected (i.e.,
RunSafely() has returned false.
```

<a id="sym-1933073"></a>

## llvm::CrashRecoveryContextCleanup::CrashRecoveryContextCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 111 · function

```
llvm::CrashRecoveryContextCleanup::CrashRecoveryContextCleanup(CrashRecoveryContext * context)
```

AST · строки 111–112

```
112 Инициализирует — : context(context), cleanupFired(false)
112 Пустое тело функции.
```

<a id="sym-1933074"></a>

## llvm::CrashRecoveryContextCleanup::~CrashRecoveryContextCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 116 · prototype

```
llvm::CrashRecoveryContextCleanup::~CrashRecoveryContextCleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933075"></a>

## llvm::CrashRecoveryContextCleanup::recoverResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 117 · prototype

```
void llvm::CrashRecoveryContextCleanup::recoverResources()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933076"></a>

## llvm::CrashRecoveryContextCleanup::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 119 · function

```
CrashRecoveryContext * llvm::CrashRecoveryContextCleanup::getContext() const
```

AST · строки 119–121

```
120 Возвращает context
```

<a id="sym-1933077"></a>

## llvm::CrashRecoveryContextCleanupBase::CrashRecoveryContextCleanupBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 132 · function

```
llvm::CrashRecoveryContextCleanupBase::CrashRecoveryContextCleanupBase(CrashRecoveryContext * context,T * resource)
```

AST · строки 132–133

```
133 Инициализирует — : CrashRecoveryContextCleanup(context), resource(resource)
133 Пустое тело функции.
```

<a id="sym-1933078"></a>

## llvm::CrashRecoveryContextCleanupBase::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 135 · function

```
DERIVED * llvm::CrashRecoveryContextCleanupBase::create(T * x)
```

AST · строки 135–141

```
136 Если (x)
137   Если (CrashRecoveryContext *context = CrashRecoveryContext::GetCurrent())
138     Возвращает new DERIVED(context, x)
140 Возвращает 0
```

<a id="sym-1933079"></a>

## llvm::CrashRecoveryContextDestructorCleanup::CrashRecoveryContextDestructorCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 148 · function

```
llvm::CrashRecoveryContextDestructorCleanup::CrashRecoveryContextDestructorCleanup(CrashRecoveryContext * context,T * resource)
```

AST · строки 148–151

```
150 Инициализирует — : CrashRecoveryContextCleanupBase< CrashRecoveryContextDestructorCleanup<T>, T>(context, resource)
151 Пустое тело функции.
```

<a id="sym-1933080"></a>

## llvm::CrashRecoveryContextDestructorCleanup::recoverResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 153 · function

```
void llvm::CrashRecoveryContextDestructorCleanup::recoverResources()
```

AST · строки 153–155

```
154 Вызывает this->resource->~T()
```

<a id="sym-1933081"></a>

## llvm::CrashRecoveryContextDeleteCleanup::CrashRecoveryContextDeleteCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 162 · function

```
llvm::CrashRecoveryContextDeleteCleanup::CrashRecoveryContextDeleteCleanup(CrashRecoveryContext * context,T * resource)
```

AST · строки 162–164

```
163 Инициализирует — : CrashRecoveryContextCleanupBase< CrashRecoveryContextDeleteCleanup<T>, T>(context, resource)
164 Пустое тело функции.
```

<a id="sym-1933082"></a>

## llvm::CrashRecoveryContextDeleteCleanup::recoverResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 166 · function

```
void llvm::CrashRecoveryContextDeleteCleanup::recoverResources()
```

AST · строки 166–166

```
166 Операция — delete this->resource
```

<a id="sym-1933083"></a>

## llvm::CrashRecoveryContextReleaseRefCleanup::CrashRecoveryContextReleaseRefCleanup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 174 · function

```
llvm::CrashRecoveryContextReleaseRefCleanup::CrashRecoveryContextReleaseRefCleanup(CrashRecoveryContext * context,T * resource)
```

AST · строки 174–177

```
176 Инициализирует — : CrashRecoveryContextCleanupBase<CrashRecoveryContextReleaseRefCleanup<T>, T>(context, resource)
177 Пустое тело функции.
```

<a id="sym-1933084"></a>

## llvm::CrashRecoveryContextReleaseRefCleanup::recoverResources

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 179 · function

```
void llvm::CrashRecoveryContextReleaseRefCleanup::recoverResources()
```

Передаёт управление this->resource->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает this->resource->Release()
```

<a id="sym-1933085"></a>

## llvm::CrashRecoveryContextCleanupRegistrar::CrashRecoveryContextCleanupRegistrar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 186 · function

```
llvm::CrashRecoveryContextCleanupRegistrar::CrashRecoveryContextCleanupRegistrar(T * x)
```

AST · строки 186–190

```
187 Инициализирует — : cleanup(Cleanup::create(x))
188 Если (cleanup)
189   Вызывает cleanup->getContext()->registerCleanup(cleanup)
```

<a id="sym-1933086"></a>

## llvm::CrashRecoveryContextCleanupRegistrar::~CrashRecoveryContextCleanupRegistrar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 192 · function

```
llvm::CrashRecoveryContextCleanupRegistrar::~CrashRecoveryContextCleanupRegistrar()
```

Передаёт управление unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–194

```
193 Вызывает unregister()
```

<a id="sym-1933087"></a>

## llvm::CrashRecoveryContextCleanupRegistrar::unregister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/CrashRecoveryContext.h, строка 196 · function

```
void llvm::CrashRecoveryContextCleanupRegistrar::unregister()
```

AST · строки 196–200

```
197 Если (cleanup && !cleanup->cleanupFired)
198   Вызывает cleanup->getContext()->unregisterCleanup(cleanup)
199 Записывает в cleanup значение 0
```

<a id="sym-1933088"></a>

## llvm::DefaultDOTGraphTraits::isSimple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 34 · function

```
bool llvm::DefaultDOTGraphTraits::isSimple()
```

AST · строки 34–36

```
35 Возвращает IsSimple
```

<a id="sym-1933089"></a>

## llvm::DefaultDOTGraphTraits::DefaultDOTGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 39 · function

```
llvm::DefaultDOTGraphTraits::DefaultDOTGraphTraits(bool simple=false)
```

AST · строки 39–39

```
39 Инициализирует — : IsSimple (simple)
39 Пустое тело функции.
```

<a id="sym-1933090"></a>

## llvm::DefaultDOTGraphTraits::getGraphName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 45 · function

```
std::string llvm::DefaultDOTGraphTraits::getGraphName(const GraphType &)
```

AST · строки 45–45

```
45 Возвращает ""
```

<a id="sym-1933091"></a>

## llvm::DefaultDOTGraphTraits::getGraphProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 51 · function

```
std::string llvm::DefaultDOTGraphTraits::getGraphProperties(const GraphType &)
```

AST · строки 51–53

```
52 Возвращает ""
```

<a id="sym-1933092"></a>

## llvm::DefaultDOTGraphTraits::renderGraphFromBottomUp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 58 · function

```
bool llvm::DefaultDOTGraphTraits::renderGraphFromBottomUp()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–60

```
59 Возвращает false
```

<a id="sym-1933093"></a>

## llvm::DefaultDOTGraphTraits::isNodeHidden

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 64 · function

```
bool llvm::DefaultDOTGraphTraits::isNodeHidden(const void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–66

```
65 Возвращает false
```

<a id="sym-1933094"></a>

## llvm::DefaultDOTGraphTraits::getNodeLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 71 · function

```
std::string llvm::DefaultDOTGraphTraits::getNodeLabel(const void *,const GraphType &)
```

AST · строки 71–73

```
72 Возвращает ""
```

<a id="sym-1933095"></a>

## llvm::DefaultDOTGraphTraits::hasNodeAddressLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 78 · function

```
bool llvm::DefaultDOTGraphTraits::hasNodeAddressLabel(const void *,const GraphType &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–80

```
79 Возвращает false
```

<a id="sym-1933096"></a>

## llvm::DefaultDOTGraphTraits::getNodeDescription

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 83 · function

```
std::string llvm::DefaultDOTGraphTraits::getNodeDescription(const void *,const GraphType &)
```

AST · строки 83–85

```
84 Возвращает ""
```

<a id="sym-1933097"></a>

## llvm::DefaultDOTGraphTraits::getNodeAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 90 · function

```
std::string llvm::DefaultDOTGraphTraits::getNodeAttributes(const void *,const GraphType &)
```

AST · строки 90–93

```
92 Возвращает ""
```

<a id="sym-1933098"></a>

## llvm::DefaultDOTGraphTraits::getEdgeAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 98 · function

```
std::string llvm::DefaultDOTGraphTraits::getEdgeAttributes(const void *,EdgeIter,const GraphType &)
```

AST · строки 98–101

```
100 Возвращает ""
```

<a id="sym-1933099"></a>

## llvm::DefaultDOTGraphTraits::getEdgeSourceLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 106 · function

```
std::string llvm::DefaultDOTGraphTraits::getEdgeSourceLabel(const void *,EdgeIter)
```

AST · строки 106–108

```
107 Возвращает ""
```

<a id="sym-1933100"></a>

## llvm::DefaultDOTGraphTraits::edgeTargetsEdgeSource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 114 · function

```
bool llvm::DefaultDOTGraphTraits::edgeTargetsEdgeSource(const void *,EdgeIter)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–116

```
115 Возвращает false
```

<a id="sym-1933101"></a>

## llvm::DefaultDOTGraphTraits::getEdgeTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 122 · function

```
EdgeIter llvm::DefaultDOTGraphTraits::getEdgeTarget(const void *,EdgeIter I)
```

AST · строки 122–124

```
123 Возвращает I
```

<a id="sym-1933102"></a>

## llvm::DefaultDOTGraphTraits::hasEdgeDestLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 128 · function

```
bool llvm::DefaultDOTGraphTraits::hasEdgeDestLabels()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–130

```
129 Возвращает false
```

<a id="sym-1933103"></a>

## llvm::DefaultDOTGraphTraits::numEdgeDestLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 134 · function

```
unsigned llvm::DefaultDOTGraphTraits::numEdgeDestLabels(const void *)
```

AST · строки 134–136

```
135 Возвращает 0
```

<a id="sym-1933104"></a>

## llvm::DefaultDOTGraphTraits::getEdgeDestLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 140 · function

```
std::string llvm::DefaultDOTGraphTraits::getEdgeDestLabel(const void *,unsigned)
```

AST · строки 140–142

```
141 Возвращает ""
```

<a id="sym-1933105"></a>

## llvm::DefaultDOTGraphTraits::addCustomGraphFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 151 · function

```
void llvm::DefaultDOTGraphTraits::addCustomGraphFeatures(const GraphType &,GraphWriter &)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1933106"></a>

## llvm::DOTGraphTraits::DOTGraphTraits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DOTGraphTraits.h, строка 161 · function

```
llvm::DOTGraphTraits::DOTGraphTraits(bool simple=false)
```

AST · строки 161–161

```
161 Инициализирует — : DefaultDOTGraphTraits (simple)
161 Пустое тело функции.
```

<a id="sym-1933107"></a>

## llvm::DataExtractor::DataExtractor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 27 · function

```
llvm::DataExtractor::DataExtractor(StringRef Data,bool IsLittleEndian,uint8_t AddressSize)
```

AST · строки 27–28

```
28 Инициализирует — : Data(Data), IsLittleEndian(IsLittleEndian), AddressSize(AddressSize)
28 Пустое тело функции.
```

<a id="sym-1933108"></a>

## llvm::DataExtractor::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 31 · function

```
StringRef llvm::DataExtractor::getData() const
```

AST · строки 31–31

```
31 Возвращает Data
```

<a id="sym-1933109"></a>

## llvm::DataExtractor::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 33 · function

```
bool llvm::DataExtractor::isLittleEndian() const
```

AST · строки 33–33

```
33 Возвращает IsLittleEndian
```

<a id="sym-1933110"></a>

## llvm::DataExtractor::getAddressSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 35 · function

```
uint8_t llvm::DataExtractor::getAddressSize() const
```

AST · строки 35–35

```
35 Возвращает AddressSize
```

<a id="sym-1933111"></a>

## llvm::DataExtractor::setAddressSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 37 · function

```
void llvm::DataExtractor::setAddressSize(uint8_t Size)
```

Выполняет присваивание AddressSize из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в AddressSize значение Size
```

<a id="sym-1933112"></a>

## llvm::DataExtractor::getCStr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 59 · prototype

```
const char * llvm::DataExtractor::getCStr(uint32_t * offset_ptr) const
```

Комментарий исходника

```
Extract a C string from \a *offset_ptr.

Returns a pointer to a C String from the data at the offset
pointed to by \a offset_ptr. A variable length NULL terminated C
string will be extracted and the \a offset_ptr will be
updated with the offset of the byte that follows the NULL
terminator byte.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
A pointer to the C string value in the data. If the offset
pointed to by \a offset_ptr is out of bounds, or if the
offset plus the length of the C string is out of bounds,
NULL will be returned.
```

<a id="sym-1933113"></a>

## llvm::DataExtractor::getUnsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 85 · prototype

```
uint64_t llvm::DataExtractor::getUnsigned(uint32_t * offset_ptr,uint32_t byte_size) const
```

Комментарий исходника

```
Extract an unsigned integer of size \a byte_size from \a
*offset_ptr.

Extract a single unsigned integer value and update the offset
pointed to by \a offset_ptr. The size of the extracted integer
is specified by the \a byte_size argument. \a byte_size should
have a value greater than or equal to one and less than or equal
to eight since the return value is 64 bits wide. Any
\a byte_size values less than 1 or greater than 8 will result in
nothing being extracted, and zero being returned.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@param[in] byte_size
The size in byte of the integer to extract.

@return
The unsigned integer value that was extracted, or zero on
failure.
```

<a id="sym-1933114"></a>

## llvm::DataExtractor::getSigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 110 · prototype

```
int64_t llvm::DataExtractor::getSigned(uint32_t * offset_ptr,uint32_t size) const
```

Комментарий исходника

```
Extract an signed integer of size \a byte_size from \a *offset_ptr.

Extract a single signed integer value (sign extending if required)
and update the offset pointed to by \a offset_ptr. The size of
the extracted integer is specified by the \a byte_size argument.
\a byte_size should have a value greater than or equal to one
and less than or equal to eight since the return value is 64
bits wide. Any \a byte_size values less than 1 or greater than
8 will result in nothing being extracted, and zero being returned.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@param[in] size
The size in bytes of the integer to extract.

@return
The sign extended signed integer value that was extracted,
or zero on failure.
```

<a id="sym-1933115"></a>

## llvm::DataExtractor::getAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 129 · function

```
uint64_t llvm::DataExtractor::getAddress(uint32_t * offset_ptr) const
```

Возвращает результат getUnsigned с аргументами offset_ptr, AddressSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает getUnsigned(offset_ptr, AddressSize)
```

<a id="sym-1933116"></a>

## llvm::DataExtractor::getU8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 147 · prototype

```
uint8_t llvm::DataExtractor::getU8(uint32_t * offset_ptr) const
```

Комментарий исходника

```
Extract a uint8_t value from \a *offset_ptr.

Extract a single uint8_t from the binary data at the offset
pointed to by \a offset_ptr, and advance the offset on success.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
The extracted uint8_t value.
```

<a id="sym-1933117"></a>

## llvm::DataExtractor::getU8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 172 · prototype

```
uint8_t * llvm::DataExtractor::getU8(uint32_t * offset_ptr,uint8_t * dst,uint32_t count) const
```

Комментарий исходника

```
Extract \a count uint8_t values from \a *offset_ptr.

Extract \a count uint8_t values from the binary data at the
offset pointed to by \a offset_ptr, and advance the offset on
success. The extracted values are copied into \a dst.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@param[out] dst
A buffer to copy \a count uint8_t values into. \a dst must
be large enough to hold all requested data.

@param[in] count
The number of uint8_t values to extract.

@return
\a dst if all values were properly extracted and copied,
NULL otherise.
```

<a id="sym-1933118"></a>

## llvm::DataExtractor::getU16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 190 · prototype

```
uint16_t llvm::DataExtractor::getU16(uint32_t * offset_ptr) const
```

Комментарий исходника

```
------------------------------------------------------------------
Extract a uint16_t value from \a *offset_ptr.

Extract a single uint16_t from the binary data at the offset
pointed to by \a offset_ptr, and update the offset on success.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
The extracted uint16_t value.
------------------------------------------------------------------
```

<a id="sym-1933119"></a>

## llvm::DataExtractor::getU16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 215 · prototype

```
uint16_t * llvm::DataExtractor::getU16(uint32_t * offset_ptr,uint16_t * dst,uint32_t count) const
```

Комментарий исходника

```
Extract \a count uint16_t values from \a *offset_ptr.

Extract \a count uint16_t values from the binary data at the
offset pointed to by \a offset_ptr, and advance the offset on
success. The extracted values are copied into \a dst.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@param[out] dst
A buffer to copy \a count uint16_t values into. \a dst must
be large enough to hold all requested data.

@param[in] count
The number of uint16_t values to extract.

@return
\a dst if all values were properly extracted and copied,
NULL otherise.
```

<a id="sym-1933120"></a>

## llvm::DataExtractor::getU32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 231 · prototype

```
uint32_t llvm::DataExtractor::getU32(uint32_t * offset_ptr) const
```

Комментарий исходника

```
Extract a uint32_t value from \a *offset_ptr.

Extract a single uint32_t from the binary data at the offset
pointed to by \a offset_ptr, and update the offset on success.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
The extracted uint32_t value.
```

<a id="sym-1933121"></a>

## llvm::DataExtractor::getU32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 256 · prototype

```
uint32_t * llvm::DataExtractor::getU32(uint32_t * offset_ptr,uint32_t * dst,uint32_t count) const
```

Комментарий исходника

```
Extract \a count uint32_t values from \a *offset_ptr.

Extract \a count uint32_t values from the binary data at the
offset pointed to by \a offset_ptr, and advance the offset on
success. The extracted values are copied into \a dst.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@param[out] dst
A buffer to copy \a count uint32_t values into. \a dst must
be large enough to hold all requested data.

@param[in] count
The number of uint32_t values to extract.

@return
\a dst if all values were properly extracted and copied,
NULL otherise.
```

<a id="sym-1933122"></a>

## llvm::DataExtractor::getU64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 272 · prototype

```
uint64_t llvm::DataExtractor::getU64(uint32_t * offset_ptr) const
```

Комментарий исходника

```
Extract a uint64_t value from \a *offset_ptr.

Extract a single uint64_t from the binary data at the offset
pointed to by \a offset_ptr, and update the offset on success.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
The extracted uint64_t value.
```

<a id="sym-1933123"></a>

## llvm::DataExtractor::getU64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 297 · prototype

```
uint64_t * llvm::DataExtractor::getU64(uint32_t * offset_ptr,uint64_t * dst,uint32_t count) const
```

Комментарий исходника

```
Extract \a count uint64_t values from \a *offset_ptr.

Extract \a count uint64_t values from the binary data at the
offset pointed to by \a offset_ptr, and advance the offset on
success. The extracted values are copied into \a dst.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@param[out] dst
A buffer to copy \a count uint64_t values into. \a dst must
be large enough to hold all requested data.

@param[in] count
The number of uint64_t values to extract.

@return
\a dst if all values were properly extracted and copied,
NULL otherise.
```

<a id="sym-1933124"></a>

## llvm::DataExtractor::getSLEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 315 · prototype

```
int64_t llvm::DataExtractor::getSLEB128(uint32_t * offset_ptr) const
```

Комментарий исходника

```
Extract a signed LEB128 value from \a *offset_ptr.

Extracts an signed LEB128 number from this object's data
starting at the offset pointed to by \a offset_ptr. The offset
pointed to by \a offset_ptr will be updated with the offset of
the byte following the last extracted byte.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
The extracted signed integer value.
```

<a id="sym-1933125"></a>

## llvm::DataExtractor::getULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 333 · prototype

```
uint64_t llvm::DataExtractor::getULEB128(uint32_t * offset_ptr) const
```

Комментарий исходника

```
Extract a unsigned LEB128 value from \a *offset_ptr.

Extracts an unsigned LEB128 number from this object's data
starting at the offset pointed to by \a offset_ptr. The offset
pointed to by \a offset_ptr will be updated with the offset of
the byte following the last extracted byte.

@param[in,out] offset_ptr
A pointer to an offset within the data that will be advanced
by the appropriate number of bytes if the value is extracted
correctly. If the offset is out of bounds or there are not
enough bytes to extract this value, the offset will be left
unmodified.

@return
The extracted unsigned integer value.
```

<a id="sym-1933126"></a>

## llvm::DataExtractor::isValidOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 340 · function

```
bool llvm::DataExtractor::isValidOffset(uint32_t offset) const
```

AST · строки 340–340

```
340 Возвращает Data.size() > offset
```

<a id="sym-1933127"></a>

## llvm::DataExtractor::isValidOffsetForDataOfSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 347 · function

```
bool llvm::DataExtractor::isValidOffsetForDataOfSize(uint32_t offset,uint32_t length) const
```

AST · строки 347–349

```
348 Возвращает offset + length >= offset && isValidOffset(offset + length - 1)
```

<a id="sym-1933128"></a>

## llvm::DataExtractor::isValidOffsetForAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataExtractor.h, строка 358 · function

```
bool llvm::DataExtractor::isValidOffsetForAddress(uint32_t offset) const
```

Возвращает результат isValidOffsetForDataOfSize с аргументами offset, AddressSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–360

```
359 Возвращает isValidOffsetForDataOfSize(offset, AddressSize)
```

<a id="sym-1933129"></a>

## llvm::DataStreamer::GetBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataStream.h, строка 29 · prototype

```
size_t llvm::DataStreamer::GetBytes(unsigned char * buf,size_t len)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933130"></a>

## llvm::DataStreamer::~DataStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataStream.h, строка 31 · prototype

```
llvm::DataStreamer::~DataStreamer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933131"></a>

## llvm::getDataFileStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DataStream.h, строка 34 · prototype

```
std::unique_ptr<DataStreamer> llvm::getDataFileStreamer(const std::string & Filename,std::string * Err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933132"></a>

## llvm::isCurrentDebugType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Debug.h, строка 45 · prototype

```
bool llvm::isCurrentDebugType(const char * Type)
```

[Одноимённые определения макроса](macros.md#macro-2312)

Комментарий исходника

```
isCurrentDebugType - Return true if the specified string is the debug type
specified on the command line, or if none was specified on the command line
with the -debug-only=X option.
```

<a id="sym-1933133"></a>

## llvm::setCurrentDebugType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Debug.h, строка 51 · prototype

```
void llvm::setCurrentDebugType(const char * Type)
```

[Одноимённые определения макроса](macros.md#macro-2341)

Комментарий исходника

```
setCurrentDebugType - Set the current debug type, as if the -debug-only=X
option were specified.  Note that DebugFlag also needs to be set to true for
debug output to be produced.
```

<a id="sym-1933134"></a>

## llvm::dbgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Debug.h, строка 91 · prototype

```
raw_ostream & llvm::dbgs()
```

Комментарий исходника

```
dbgs() - This returns a reference to a raw_ostream for debugging
messages.  If debugging is disabled it returns errs().  Use it
like: dbgs() << "foo" << "bar";
```

<a id="sym-1933135"></a>

## llvm::dwarf::isType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 64 · function

```
bool llvm::dwarf::isType(Tag T)
```

AST · строки 64–90

```
65 Выбор ветви — switch (T)
66   Ветка DW_TAG_array_type
67   Ветка DW_TAG_class_type
68   Ветка DW_TAG_interface_type
69   Ветка DW_TAG_enumeration_type
70   Ветка DW_TAG_pointer_type
71   Ветка DW_TAG_reference_type
72   Ветка DW_TAG_rvalue_reference_type
73   Ветка DW_TAG_string_type
74   Ветка DW_TAG_structure_type
75   Ветка DW_TAG_subroutine_type
76   Ветка DW_TAG_union_type
77   Ветка DW_TAG_ptr_to_member_type
78   Ветка DW_TAG_set_type
79   Ветка DW_TAG_subrange_type
80   Ветка DW_TAG_base_type
81   Ветка DW_TAG_const_type
82   Ветка DW_TAG_file_type
83   Ветка DW_TAG_packed_type
84   Ветка DW_TAG_volatile_type
85   Ветка DW_TAG_typedef
86     Возвращает true
87   Ветка default
88     Возвращает false
```

<a id="sym-1933136"></a>

## llvm::dwarf::TagString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 565 · prototype

```
const char * llvm::dwarf::TagString(unsigned Tag)
```

Комментарий исходника

```
\defgroup DwarfConstantsDumping Dwarf constants dumping functions

All these functions map their argument's value back to the
corresponding enumerator name or return nullptr if the value isn't
known.

@{
```

<a id="sym-1933137"></a>

## llvm::dwarf::ChildrenString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 566 · prototype

```
const char * llvm::dwarf::ChildrenString(unsigned Children)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933138"></a>

## llvm::dwarf::AttributeString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 567 · prototype

```
const char * llvm::dwarf::AttributeString(unsigned Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933139"></a>

## llvm::dwarf::FormEncodingString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 568 · prototype

```
const char * llvm::dwarf::FormEncodingString(unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933140"></a>

## llvm::dwarf::OperationEncodingString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 569 · prototype

```
const char * llvm::dwarf::OperationEncodingString(unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933141"></a>

## llvm::dwarf::AttributeEncodingString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 570 · prototype

```
const char * llvm::dwarf::AttributeEncodingString(unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933142"></a>

## llvm::dwarf::DecimalSignString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 571 · prototype

```
const char * llvm::dwarf::DecimalSignString(unsigned Sign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933143"></a>

## llvm::dwarf::EndianityString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 572 · prototype

```
const char * llvm::dwarf::EndianityString(unsigned Endian)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933144"></a>

## llvm::dwarf::AccessibilityString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 573 · prototype

```
const char * llvm::dwarf::AccessibilityString(unsigned Access)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933145"></a>

## llvm::dwarf::VisibilityString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 574 · prototype

```
const char * llvm::dwarf::VisibilityString(unsigned Visibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933146"></a>

## llvm::dwarf::VirtualityString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 575 · prototype

```
const char * llvm::dwarf::VirtualityString(unsigned Virtuality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933147"></a>

## llvm::dwarf::LanguageString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 576 · prototype

```
const char * llvm::dwarf::LanguageString(unsigned Language)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933148"></a>

## llvm::dwarf::CaseString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 577 · prototype

```
const char * llvm::dwarf::CaseString(unsigned Case)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933149"></a>

## llvm::dwarf::ConventionString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 578 · prototype

```
const char * llvm::dwarf::ConventionString(unsigned Convention)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933150"></a>

## llvm::dwarf::InlineCodeString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 579 · prototype

```
const char * llvm::dwarf::InlineCodeString(unsigned Code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933151"></a>

## llvm::dwarf::ArrayOrderString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 580 · prototype

```
const char * llvm::dwarf::ArrayOrderString(unsigned Order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933152"></a>

## llvm::dwarf::DiscriminantString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 581 · prototype

```
const char * llvm::dwarf::DiscriminantString(unsigned Discriminant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933153"></a>

## llvm::dwarf::LNStandardString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 582 · prototype

```
const char * llvm::dwarf::LNStandardString(unsigned Standard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933154"></a>

## llvm::dwarf::LNExtendedString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 583 · prototype

```
const char * llvm::dwarf::LNExtendedString(unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933155"></a>

## llvm::dwarf::MacinfoString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 584 · prototype

```
const char * llvm::dwarf::MacinfoString(unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933156"></a>

## llvm::dwarf::CallFrameString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 585 · prototype

```
const char * llvm::dwarf::CallFrameString(unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933157"></a>

## llvm::dwarf::ApplePropertyString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 586 · prototype

```
const char * llvm::dwarf::ApplePropertyString(unsigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933158"></a>

## llvm::dwarf::AtomTypeString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 587 · prototype

```
const char * llvm::dwarf::AtomTypeString(unsigned Atom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933159"></a>

## llvm::dwarf::GDBIndexEntryKindString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 588 · prototype

```
const char * llvm::dwarf::GDBIndexEntryKindString(GDBIndexEntryKind Kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933160"></a>

## llvm::dwarf::GDBIndexEntryLinkageString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 589 · prototype

```
const char * llvm::dwarf::GDBIndexEntryLinkageString(GDBIndexEntryLinkage Linkage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933161"></a>

## llvm::dwarf::getTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 601 · prototype

```
unsigned llvm::dwarf::getTag(StringRef TagString)
```

Комментарий исходника

```
\defgroup DwarfConstantsParsing Dwarf constants parsing functions

These functions map their strings back to the corresponding enumeration
value or return 0 if there is none, except for these exceptions:

\li \a getTag() returns \a DW_TAG_invalid on invalid input.
\li \a getVirtuality() returns \a DW_VIRTUALITY_invalid on invalid input.

@{
```

<a id="sym-1933162"></a>

## llvm::dwarf::getOperationEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 602 · prototype

```
unsigned llvm::dwarf::getOperationEncoding(StringRef OperationEncodingString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933163"></a>

## llvm::dwarf::getVirtuality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 603 · prototype

```
unsigned llvm::dwarf::getVirtuality(StringRef VirtualityString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933164"></a>

## llvm::dwarf::getLanguage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 604 · prototype

```
unsigned llvm::dwarf::getLanguage(StringRef LanguageString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933165"></a>

## llvm::dwarf::getAttributeEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 605 · prototype

```
unsigned llvm::dwarf::getAttributeEncoding(StringRef EncodingString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933166"></a>

## llvm::dwarf::AttributeValueString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 610 · prototype

```
const char * llvm::dwarf::AttributeValueString(uint16_t Attr,unsigned Val)
```

Комментарий исходника

```
\brief Returns the symbolic string representing Val when used as a value
for attribute Attr.
```

<a id="sym-1933167"></a>

## llvm::dwarf::PubIndexEntryDescriptor::PubIndexEntryDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 625 · function

```
llvm::dwarf::PubIndexEntryDescriptor::PubIndexEntryDescriptor(GDBIndexEntryKind Kind,GDBIndexEntryLinkage Linkage)
```

AST · строки 625–626

```
626 Инициализирует — : Kind(Kind), Linkage(Linkage)
626 Пустое тело функции.
```

<a id="sym-1933168"></a>

## llvm::dwarf::PubIndexEntryDescriptor::PubIndexEntryDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 627 · function

```
llvm::dwarf::PubIndexEntryDescriptor::PubIndexEntryDescriptor(GDBIndexEntryKind Kind)
```

AST · строки 627–628

```
628 Инициализирует — : Kind(Kind), Linkage(GIEL_EXTERNAL)
628 Пустое тело функции.
```

<a id="sym-1933169"></a>

## llvm::dwarf::PubIndexEntryDescriptor::PubIndexEntryDescriptor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 629 · function

```
llvm::dwarf::PubIndexEntryDescriptor::PubIndexEntryDescriptor(uint8_t Value)
```

AST · строки 629–633

```
630 Инициализирует — : Kind(static_cast<GDBIndexEntryKind>((Value & KIND_MASK) >> KIND_OFFSET)), Linkage(static_cast<GDBIndexEntryLinkage>((Value & LINKAGE_MASK) >> LINKAGE_OFFSET))
633 Пустое тело функции.
```

<a id="sym-1933170"></a>

## llvm::dwarf::PubIndexEntryDescriptor::toBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Dwarf.h, строка 634 · function

```
uint8_t llvm::dwarf::PubIndexEntryDescriptor::toBits()
```

AST · строки 634–634

```
634 Возвращает Kind << KIND_OFFSET | Linkage << LINKAGE_OFFSET
```

<a id="sym-1933171"></a>

## llvm::sys::DynamicLibrary::DynamicLibrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 47 · function

```
llvm::sys::DynamicLibrary::DynamicLibrary(void * data=& Invalid)
```

AST · строки 47–47

```
47 Инициализирует — : Data(data)
47 Пустое тело функции.
```

<a id="sym-1933172"></a>

## llvm::sys::DynamicLibrary::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 50 · function

```
bool llvm::sys::DynamicLibrary::isValid() const
```

AST · строки 50–50

```
50 Возвращает Data != &Invalid
```

<a id="sym-1933173"></a>

## llvm::sys::DynamicLibrary::getAddressOfSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 58 · prototype

```
void * llvm::sys::DynamicLibrary::getAddressOfSymbol(const char * symbolName)
```

Комментарий исходника

```
Searches through the library for the symbol \p symbolName. If it is
found, the address of that symbol is returned. If not, NULL is returned.
Note that NULL will also be returned if the library failed to load.
Use isValid() to distinguish these cases if it is important.
Note that this will \e not search symbols explicitly registered by
AddSymbol().
```

<a id="sym-1933174"></a>

## llvm::sys::DynamicLibrary::getPermanentLibrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 68 · prototype

```
DynamicLibrary llvm::sys::DynamicLibrary::getPermanentLibrary(const char * filename,std::string * errMsg=nullptr)
```

Комментарий исходника

```
This function permanently loads the dynamic library at the given path.
The library will only be unloaded when the program terminates.
This returns a valid DynamicLibrary instance on success and an invalid
instance on failure (see isValid()). \p *errMsg will only be modified
if the library fails to load.

It is safe to call this function multiple times for the same library.
@brief Open a dynamic library permanently.
```

<a id="sym-1933175"></a>

## llvm::sys::DynamicLibrary::LoadLibraryPermanently

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 76 · function

```
bool llvm::sys::DynamicLibrary::LoadLibraryPermanently(const char * Filename,std::string * ErrMsg=nullptr)
```

AST · строки 76–79

```
78 Возвращает !getPermanentLibrary(Filename, ErrMsg).isValid()
```

<a id="sym-1933176"></a>

## llvm::sys::DynamicLibrary::SearchForAddressOfSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 88 · prototype

```
void * llvm::sys::DynamicLibrary::SearchForAddressOfSymbol(const char * symbolName)
```

Комментарий исходника

```
This function will search through all previously loaded dynamic
libraries for the symbol \p symbolName. If it is found, the address of
that symbol is returned. If not, null is returned. Note that this will
search permanently loaded libraries (getPermanentLibrary()) as well
as explicitly registered symbols (AddSymbol()).
@throws std::string on error.
@brief Search through libraries for address of a symbol
```

<a id="sym-1933177"></a>

## llvm::sys::DynamicLibrary::SearchForAddressOfSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 91 · function

```
void * llvm::sys::DynamicLibrary::SearchForAddressOfSymbol(const std::string & symbolName)
```

AST · строки 91–93

```
92 Возвращает SearchForAddressOfSymbol(symbolName.c_str())
```

<a id="sym-1933178"></a>

## llvm::sys::DynamicLibrary::AddSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/DynamicLibrary.h, строка 99 · prototype

```
void llvm::sys::DynamicLibrary::AddSymbol(StringRef symbolName,void * symbolValue)
```

Комментарий исходника

```
This functions permanently adds the symbol \p symbolName with the
value \p symbolValue.  These symbols are searched before any
libraries.
@brief Add searchable symbol/value pair.
```

<a id="sym-1933179"></a>

## llvm::ELF::Elf32_Ehdr::checkMagic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 78 · function

```
bool llvm::ELF::Elf32_Ehdr::checkMagic() const
```

AST · строки 78–80

```
79 Возвращает (memcmp(e_ident, ElfMagic, strlen(ElfMagic))) == 0
```

<a id="sym-1933180"></a>

## llvm::ELF::Elf32_Ehdr::getFileClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 81 · function

```
unsigned char llvm::ELF::Elf32_Ehdr::getFileClass() const
```

Возвращает результат индексирования e_ident значением EI_CLASS. Проверка допустимости индекса внутри оператора [] зависит от типа e_ident.

AST · строки 81–81

```
81 Возвращает e_ident[EI_CLASS]
```

<a id="sym-1933181"></a>

## llvm::ELF::Elf32_Ehdr::getDataEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 82 · function

```
unsigned char llvm::ELF::Elf32_Ehdr::getDataEncoding() const
```

Возвращает результат индексирования e_ident значением EI_DATA. Проверка допустимости индекса внутри оператора [] зависит от типа e_ident.

AST · строки 82–82

```
82 Возвращает e_ident[EI_DATA]
```

<a id="sym-1933182"></a>

## llvm::ELF::Elf64_Ehdr::checkMagic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 102 · function

```
bool llvm::ELF::Elf64_Ehdr::checkMagic() const
```

AST · строки 102–104

```
103 Возвращает (memcmp(e_ident, ElfMagic, strlen(ElfMagic))) == 0
```

<a id="sym-1933183"></a>

## llvm::ELF::Elf64_Ehdr::getFileClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 105 · function

```
unsigned char llvm::ELF::Elf64_Ehdr::getFileClass() const
```

Возвращает результат индексирования e_ident значением EI_CLASS. Проверка допустимости индекса внутри оператора [] зависит от типа e_ident.

AST · строки 105–105

```
105 Возвращает e_ident[EI_CLASS]
```

<a id="sym-1933184"></a>

## llvm::ELF::Elf64_Ehdr::getDataEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 106 · function

```
unsigned char llvm::ELF::Elf64_Ehdr::getDataEncoding() const
```

Возвращает результат индексирования e_ident значением EI_DATA. Проверка допустимости индекса внутри оператора [] зависит от типа e_ident.

AST · строки 106–106

```
106 Возвращает e_ident[EI_DATA]
```

<a id="sym-1933185"></a>

## llvm::ELF::decodePPC64LocalEntryOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 388 · function

```
int64_t llvm::ELF::decodePPC64LocalEntryOffset(unsigned Other)
```

AST · строки 388–391

```
389 Объявляет — unsigned Val = (Other & STO_PPC64_LOCAL_MASK) >> STO_PPC64_LOCAL_BIT;
390 Возвращает ((1 << Val) >> 2) << 2
```

<a id="sym-1933186"></a>

## llvm::ELF::encodePPC64LocalEntryOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 393 · function

```
unsigned llvm::ELF::encodePPC64LocalEntryOffset(int64_t Offset)
```

AST · строки 393–402

```
394 Объявляет — unsigned Val = (Offset >= 4 * 4 ? (Offset >= 8 * 4 ? (Offset >= 16 * 4 ? 6 : 5) : 4) : (Offset >= 2 * 4 ? 3 : (Offset >= 1 * 4 ? 2 : 0)));
401 Возвращает Val << STO_PPC64_LOCAL_BIT
```

<a id="sym-1933187"></a>

## llvm::ELF::Elf32_Sym::getBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 771 · function

```
unsigned char llvm::ELF::Elf32_Sym::getBinding() const
```

AST · строки 771–771

```
771 Возвращает st_info >> 4
```

<a id="sym-1933188"></a>

## llvm::ELF::Elf32_Sym::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 772 · function

```
unsigned char llvm::ELF::Elf32_Sym::getType() const
```

AST · строки 772–772

```
772 Возвращает st_info & 0x0f
```

<a id="sym-1933189"></a>

## llvm::ELF::Elf32_Sym::setBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 773 · function

```
void llvm::ELF::Elf32_Sym::setBinding(unsigned char b)
```

AST · строки 773–773

```
773 Вызывает setBindingAndType(b, getType())
```

<a id="sym-1933190"></a>

## llvm::ELF::Elf32_Sym::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 774 · function

```
void llvm::ELF::Elf32_Sym::setType(unsigned char t)
```

AST · строки 774–774

```
774 Вызывает setBindingAndType(getBinding(), t)
```

<a id="sym-1933191"></a>

## llvm::ELF::Elf32_Sym::setBindingAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 775 · function

```
void llvm::ELF::Elf32_Sym::setBindingAndType(unsigned char b,unsigned char t)
```

AST · строки 775–777

```
776 Записывает в st_info значение (b << 4) + (t & 0x0f)
```

<a id="sym-1933192"></a>

## llvm::ELF::Elf64_Sym::getBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 791 · function

```
unsigned char llvm::ELF::Elf64_Sym::getBinding() const
```

AST · строки 791–791

```
791 Возвращает st_info >> 4
```

<a id="sym-1933193"></a>

## llvm::ELF::Elf64_Sym::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 792 · function

```
unsigned char llvm::ELF::Elf64_Sym::getType() const
```

AST · строки 792–792

```
792 Возвращает st_info & 0x0f
```

<a id="sym-1933194"></a>

## llvm::ELF::Elf64_Sym::setBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 793 · function

```
void llvm::ELF::Elf64_Sym::setBinding(unsigned char b)
```

AST · строки 793–793

```
793 Вызывает setBindingAndType(b, getType())
```

<a id="sym-1933195"></a>

## llvm::ELF::Elf64_Sym::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 794 · function

```
void llvm::ELF::Elf64_Sym::setType(unsigned char t)
```

AST · строки 794–794

```
794 Вызывает setBindingAndType(getBinding(), t)
```

<a id="sym-1933196"></a>

## llvm::ELF::Elf64_Sym::setBindingAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 795 · function

```
void llvm::ELF::Elf64_Sym::setBindingAndType(unsigned char b,unsigned char t)
```

AST · строки 795–797

```
796 Записывает в st_info значение (b << 4) + (t & 0x0f)
```

<a id="sym-1933197"></a>

## llvm::ELF::Elf32_Rel::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 861 · function

```
Elf32_Word llvm::ELF::Elf32_Rel::getSymbol() const
```

AST · строки 861–861

```
861 Возвращает (r_info >> 8)
```

<a id="sym-1933198"></a>

## llvm::ELF::Elf32_Rel::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 862 · function

```
unsigned char llvm::ELF::Elf32_Rel::getType() const
```

AST · строки 862–862

```
862 Возвращает (unsigned char) (r_info & 0x0ff)
```

<a id="sym-1933199"></a>

## llvm::ELF::Elf32_Rel::setSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 863 · function

```
void llvm::ELF::Elf32_Rel::setSymbol(Elf32_Word s)
```

AST · строки 863–863

```
863 Вызывает setSymbolAndType(s, getType())
```

<a id="sym-1933200"></a>

## llvm::ELF::Elf32_Rel::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 864 · function

```
void llvm::ELF::Elf32_Rel::setType(unsigned char t)
```

AST · строки 864–864

```
864 Вызывает setSymbolAndType(getSymbol(), t)
```

<a id="sym-1933201"></a>

## llvm::ELF::Elf32_Rel::setSymbolAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 865 · function

```
void llvm::ELF::Elf32_Rel::setSymbolAndType(Elf32_Word s,unsigned char t)
```

AST · строки 865–867

```
866 Записывает в r_info значение (s << 8) + t
```

<a id="sym-1933202"></a>

## llvm::ELF::Elf32_Rela::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 878 · function

```
Elf32_Word llvm::ELF::Elf32_Rela::getSymbol() const
```

AST · строки 878–878

```
878 Возвращает (r_info >> 8)
```

<a id="sym-1933203"></a>

## llvm::ELF::Elf32_Rela::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 879 · function

```
unsigned char llvm::ELF::Elf32_Rela::getType() const
```

AST · строки 879–879

```
879 Возвращает (unsigned char) (r_info & 0x0ff)
```

<a id="sym-1933204"></a>

## llvm::ELF::Elf32_Rela::setSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 880 · function

```
void llvm::ELF::Elf32_Rela::setSymbol(Elf32_Word s)
```

AST · строки 880–880

```
880 Вызывает setSymbolAndType(s, getType())
```

<a id="sym-1933205"></a>

## llvm::ELF::Elf32_Rela::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 881 · function

```
void llvm::ELF::Elf32_Rela::setType(unsigned char t)
```

AST · строки 881–881

```
881 Вызывает setSymbolAndType(getSymbol(), t)
```

<a id="sym-1933206"></a>

## llvm::ELF::Elf32_Rela::setSymbolAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 882 · function

```
void llvm::ELF::Elf32_Rela::setSymbolAndType(Elf32_Word s,unsigned char t)
```

AST · строки 882–884

```
883 Записывает в r_info значение (s << 8) + t
```

<a id="sym-1933207"></a>

## llvm::ELF::Elf64_Rel::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 894 · function

```
Elf64_Word llvm::ELF::Elf64_Rel::getSymbol() const
```

AST · строки 894–894

```
894 Возвращает (r_info >> 32)
```

<a id="sym-1933208"></a>

## llvm::ELF::Elf64_Rel::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 895 · function

```
Elf64_Word llvm::ELF::Elf64_Rel::getType() const
```

AST · строки 895–897

```
896 Возвращает (Elf64_Word) (r_info & 0xffffffffL)
```

<a id="sym-1933209"></a>

## llvm::ELF::Elf64_Rel::setSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 898 · function

```
void llvm::ELF::Elf64_Rel::setSymbol(Elf64_Word s)
```

AST · строки 898–898

```
898 Вызывает setSymbolAndType(s, getType())
```

<a id="sym-1933210"></a>

## llvm::ELF::Elf64_Rel::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 899 · function

```
void llvm::ELF::Elf64_Rel::setType(Elf64_Word t)
```

AST · строки 899–899

```
899 Вызывает setSymbolAndType(getSymbol(), t)
```

<a id="sym-1933211"></a>

## llvm::ELF::Elf64_Rel::setSymbolAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 900 · function

```
void llvm::ELF::Elf64_Rel::setSymbolAndType(Elf64_Word s,Elf64_Word t)
```

AST · строки 900–902

```
901 Записывает в r_info значение ((Elf64_Xword)s << 32) + (t&0xffffffffL)
```

<a id="sym-1933212"></a>

## llvm::ELF::Elf64_Rela::getSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 913 · function

```
Elf64_Word llvm::ELF::Elf64_Rela::getSymbol() const
```

AST · строки 913–913

```
913 Возвращает (r_info >> 32)
```

<a id="sym-1933213"></a>

## llvm::ELF::Elf64_Rela::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 914 · function

```
Elf64_Word llvm::ELF::Elf64_Rela::getType() const
```

AST · строки 914–916

```
915 Возвращает (Elf64_Word) (r_info & 0xffffffffL)
```

<a id="sym-1933214"></a>

## llvm::ELF::Elf64_Rela::setSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 917 · function

```
void llvm::ELF::Elf64_Rela::setSymbol(Elf64_Word s)
```

AST · строки 917–917

```
917 Вызывает setSymbolAndType(s, getType())
```

<a id="sym-1933215"></a>

## llvm::ELF::Elf64_Rela::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 918 · function

```
void llvm::ELF::Elf64_Rela::setType(Elf64_Word t)
```

AST · строки 918–918

```
918 Вызывает setSymbolAndType(getSymbol(), t)
```

<a id="sym-1933216"></a>

## llvm::ELF::Elf64_Rela::setSymbolAndType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ELF.h, строка 919 · function

```
void llvm::ELF::Elf64_Rela::setSymbolAndType(Elf64_Word s,Elf64_Word t)
```

AST · строки 919–921

```
920 Записывает в r_info значение ((Elf64_Xword)s << 32) + (t&0xffffffffL)
```

<a id="sym-1933217"></a>

## llvm::support::endian::byte_swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 42 · function

```
value_type llvm::support::endian::byte_swap(value_type value)
```

AST · строки 42–46

```
43 Если (endian != native && sys::IsBigEndianHost != (endian == big))
44   Вызывает sys::swapByteOrder(value)
45 Возвращает value
```

<a id="sym-1933218"></a>

## llvm::support::endian::read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 52 · function

```
value_type llvm::support::endian::read(const void * memory)
```

AST · строки 52–60

```
53 Объявляет — value_type ret;
55 Вызывает memcpy(&ret, LLVM_ASSUME_ALIGNED(memory, (detail::PickAlignment<value_type, alignment>::value)), sizeof(value_type))
59 Возвращает byte_swap<value_type, endian>(ret)
```

<a id="sym-1933219"></a>

## llvm::support::endian::readNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 66 · function

```
value_type llvm::support::endian::readNext(const CharT * & memory)
```

AST · строки 66–70

```
67 Объявляет — value_type ret = read<value_type, endian, alignment>(memory);
68 Обновляет memory операцией += с sizeof(value_type)
69 Возвращает ret
```

<a id="sym-1933220"></a>

## llvm::support::endian::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 76 · function

```
void llvm::support::endian::write(void * memory,value_type value)
```

AST · строки 76–82

```
77 Записывает в value значение byte_swap<value_type, endian>(value)
78 Вызывает memcpy(LLVM_ASSUME_ALIGNED(memory, (detail::PickAlignment<value_type, alignment>::value)), &value, sizeof(value_type))
```

<a id="sym-1933221"></a>

## llvm::support::detail::packed_endian_specific_integral::operator value_type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 90 · function

```
llvm::support::detail::packed_endian_specific_integral::operator value_type() const
```

Границы Ctags · строки 90–93

```
91 Возвращает endian::read<value_type, endian, alignment>( (const void*)Value.buffer)
```

<a id="sym-1933222"></a>

## llvm::support::detail::packed_endian_specific_integral::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 95 · function

```
void llvm::support::detail::packed_endian_specific_integral::operator =(value_type newValue)
```

AST · строки 95–98

```
96 Вызывает endian::write<value_type, endian, alignment>( (void*)Value.buffer, newValue)
```

<a id="sym-1933223"></a>

## llvm::support::detail::packed_endian_specific_integral::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 100 · function

```
packed_endian_specific_integral & llvm::support::detail::packed_endian_specific_integral::operator +=(value_type newValue)
```

Границы Ctags · строки 100–103

```
101 Записывает в *this значение *this + newValue
102 Возвращает *this
```

<a id="sym-1933224"></a>

## llvm::support::detail::packed_endian_specific_integral::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 105 · function

```
packed_endian_specific_integral & llvm::support::detail::packed_endian_specific_integral::operator -=(value_type newValue)
```

Границы Ctags · строки 105–108

```
106 Записывает в *this значение *this - newValue
107 Возвращает *this
```

<a id="sym-1933225"></a>

## llvm::support::detail::packed_endian_specific_integral::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 110 · function

```
packed_endian_specific_integral & llvm::support::detail::packed_endian_specific_integral::operator |=(value_type newValue)
```

Границы Ctags · строки 110–113

```
111 Записывает в *this значение *this | newValue
112 Возвращает *this
```

<a id="sym-1933226"></a>

## llvm::support::detail::packed_endian_specific_integral::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 115 · function

```
packed_endian_specific_integral & llvm::support::detail::packed_endian_specific_integral::operator &=(value_type newValue)
```

Границы Ctags · строки 115–118

```
116 Записывает в *this значение *this & newValue
117 Возвращает *this
```

<a id="sym-1933227"></a>

## llvm::support::detail::packed_endian_specific_integral::ref::ref

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 126 · function

```
llvm::support::detail::packed_endian_specific_integral::ref::ref(void * Ptr)
```

AST · строки 126–126

```
126 Инициализирует — : Ptr(Ptr)
126 Пустое тело функции.
```

<a id="sym-1933228"></a>

## llvm::support::detail::packed_endian_specific_integral::ref::operator value_type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 128 · function

```
llvm::support::detail::packed_endian_specific_integral::ref::operator value_type() const
```

Границы Ctags · строки 128–130

```
129 Возвращает endian::read<value_type, endian, alignment>(Ptr)
```

<a id="sym-1933229"></a>

## llvm::support::detail::packed_endian_specific_integral::ref::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 132 · function

```
void llvm::support::detail::packed_endian_specific_integral::ref::operator =(value_type NewValue)
```

AST · строки 132–134

```
133 Вызывает endian::write<value_type, endian, alignment>(Ptr, NewValue)
```

<a id="sym-1933230"></a>

## llvm::support::endian::read16le

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 214 · function

```
uint16_t llvm::support::endian::read16le(const void * p)
```

AST · строки 214–214

```
214 Возвращает *(const ulittle16_t *)p
```

<a id="sym-1933231"></a>

## llvm::support::endian::read32le

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 215 · function

```
uint32_t llvm::support::endian::read32le(const void * p)
```

AST · строки 215–215

```
215 Возвращает *(const ulittle32_t *)p
```

<a id="sym-1933232"></a>

## llvm::support::endian::read64le

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 216 · function

```
uint64_t llvm::support::endian::read64le(const void * p)
```

AST · строки 216–216

```
216 Возвращает *(const ulittle64_t *)p
```

<a id="sym-1933233"></a>

## llvm::support::endian::read16be

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 217 · function

```
uint16_t llvm::support::endian::read16be(const void * p)
```

AST · строки 217–217

```
217 Возвращает *(const ubig16_t *)p
```

<a id="sym-1933234"></a>

## llvm::support::endian::read32be

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 218 · function

```
uint32_t llvm::support::endian::read32be(const void * p)
```

AST · строки 218–218

```
218 Возвращает *(const ubig32_t *)p
```

<a id="sym-1933235"></a>

## llvm::support::endian::read64be

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 219 · function

```
uint64_t llvm::support::endian::read64be(const void * p)
```

AST · строки 219–219

```
219 Возвращает *(const ubig64_t *)p
```

<a id="sym-1933236"></a>

## llvm::support::endian::write16le

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 221 · function

```
void llvm::support::endian::write16le(void * p,uint16_t v)
```

AST · строки 221–221

```
221 Записывает в *(ulittle16_t *)p значение v
```

<a id="sym-1933237"></a>

## llvm::support::endian::write32le

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 222 · function

```
void llvm::support::endian::write32le(void * p,uint32_t v)
```

AST · строки 222–222

```
222 Записывает в *(ulittle32_t *)p значение v
```

<a id="sym-1933238"></a>

## llvm::support::endian::write64le

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 223 · function

```
void llvm::support::endian::write64le(void * p,uint64_t v)
```

AST · строки 223–223

```
223 Записывает в *(ulittle64_t *)p значение v
```

<a id="sym-1933239"></a>

## llvm::support::endian::write16be

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 224 · function

```
void llvm::support::endian::write16be(void * p,uint16_t v)
```

AST · строки 224–224

```
224 Записывает в *(ubig16_t *)p значение v
```

<a id="sym-1933240"></a>

## llvm::support::endian::write32be

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 225 · function

```
void llvm::support::endian::write32be(void * p,uint32_t v)
```

AST · строки 225–225

```
225 Записывает в *(ubig32_t *)p значение v
```

<a id="sym-1933241"></a>

## llvm::support::endian::write64be

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Endian.h, строка 226 · function

```
void llvm::support::endian::write64be(void * p,uint64_t v)
```

AST · строки 226–226

```
226 Записывает в *(ubig64_t *)p значение v
```

<a id="sym-1933242"></a>

## llvm::support::endian::Writer::Writer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/EndianStream.h, строка 28 · function

```
llvm::support::endian::Writer::Writer(raw_ostream & OS)
```

AST · строки 28–28

```
28 Инициализирует — : OS(OS)
28 Пустое тело функции.
```

<a id="sym-1933243"></a>

## llvm::support::endian::Writer::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/EndianStream.h, строка 29 · function

```
void llvm::support::endian::Writer::write(value_type Val)
```

AST · строки 29–32

```
30 Записывает в Val значение byte_swap<value_type, endian>(Val)
31 Вызывает OS.write((const char *)&Val, sizeof(value_type))
```

<a id="sym-1933244"></a>

## llvm::support::endian::Writer::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/EndianStream.h, строка 37 · function

```
void llvm::support::endian::Writer::write(float Val)
```

Границы Ctags · строки 37–39

```
38 Вызывает write(FloatToBits(Val))
```

<a id="sym-1933245"></a>

## llvm::support::endian::Writer::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/EndianStream.h, строка 43 · function

```
void llvm::support::endian::Writer::write(double Val)
```

Границы Ctags · строки 43–45

```
44 Вызывает write(DoubleToBits(Val))
```

<a id="sym-1933246"></a>

## llvm::support::endian::Writer::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/EndianStream.h, строка 49 · function

```
void llvm::support::endian::Writer::write(float Val)
```

Границы Ctags · строки 49–51

```
50 Вызывает write(FloatToBits(Val))
```

<a id="sym-1933247"></a>

## llvm::support::endian::Writer::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/EndianStream.h, строка 55 · function

```
void llvm::support::endian::Writer::write(double Val)
```

Границы Ctags · строки 55–57

```
56 Вызывает write(DoubleToBits(Val))
```

<a id="sym-1933248"></a>

## llvm::make_error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Errc.h, строка 78 · function

```
std::error_code llvm::make_error_code(errc E)
```

AST · строки 78–80

```
79 Возвращает std::error_code(static_cast<int>(E), std::generic_category())
```

<a id="sym-1933249"></a>

## llvm::sys::StrError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Errno.h, строка 26 · prototype

```
std::string llvm::sys::StrError()
```

Комментарий исходника

```
Returns a string representation of the errno value, using whatever
thread-safe variant of strerror() is available.  Be sure to call this
immediately after the function that set errno, or errno may have been
overwritten by an intervening call.
```

<a id="sym-1933250"></a>

## llvm::sys::StrError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Errno.h, строка 29 · prototype

```
std::string llvm::sys::StrError(int errnum)
```

Комментарий исходника

```
Like the no-argument version above, but uses \p errnum instead of errno.
```

<a id="sym-1933251"></a>

## llvm::install_fatal_error_handler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 47 · prototype

```
void llvm::install_fatal_error_handler(fatal_error_handler_t handler,void * user_data=nullptr)
```

Комментарий исходника

```
install_fatal_error_handler - Installs a new error handler to be used
whenever a serious (non-recoverable) error is encountered by LLVM.

If no error handler is installed the default is to print the error message
to stderr, and call exit(1).  If an error handler is installed then it is
the handler's responsibility to log the message, it will no longer be
printed to stderr.  If the error handler returns, then exit(1) will be
called.

It is dangerous to naively use an error handler which throws an exception.
Even though some applications desire to gracefully recover from arbitrary
faults, blindly throwing exceptions through unfamiliar code isn't a way to
achieve this.

\param user_data - An argument which will be passed to the install error
handler.
```

<a id="sym-1933252"></a>

## llvm::remove_fatal_error_handler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 51 · prototype

```
void llvm::remove_fatal_error_handler()
```

Комментарий исходника

```
Restores default error handling behaviour.
```

<a id="sym-1933253"></a>

## llvm::ScopedFatalErrorHandler::ScopedFatalErrorHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 57 · function

```
llvm::ScopedFatalErrorHandler::ScopedFatalErrorHandler(fatal_error_handler_t handler,void * user_data=nullptr)
```

Передаёт управление install_fatal_error_handler с аргументами handler, user_data. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает install_fatal_error_handler(handler, user_data)
```

<a id="sym-1933254"></a>

## llvm::ScopedFatalErrorHandler::~ScopedFatalErrorHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 62 · function

```
llvm::ScopedFatalErrorHandler::~ScopedFatalErrorHandler()
```

Передаёт управление remove_fatal_error_handler без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает remove_fatal_error_handler()
```

<a id="sym-1933255"></a>

## llvm::report_fatal_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 73 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::report_fatal_error(const char * reason,bool gen_crash_diag=true)
```

Комментарий исходника

```
Reports a serious error, calling any installed error handler. These
functions are intended to be used for error conditions which are outside
the control of the compiler (I/O errors, invalid user input, etc.)

If no error handler is installed the default is to print the message to
standard error, followed by a newline.
After the error handler is called this function will call exit(1), it
does not return.
```

<a id="sym-1933256"></a>

## llvm::report_fatal_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 75 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::report_fatal_error(const std::string & reason,bool gen_crash_diag=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933257"></a>

## llvm::report_fatal_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 77 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::report_fatal_error(StringRef reason,bool gen_crash_diag=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933258"></a>

## llvm::report_fatal_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 79 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::report_fatal_error(const Twine & reason,bool gen_crash_diag=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933259"></a>

## llvm::llvm_unreachable_internal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 86 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::llvm_unreachable_internal(const char * msg=nullptr,const char * file=nullptr,unsigned line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933260"></a>

## llvm::llvm_cast_assert_internal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorHandling.h, строка 90 · prototype

```
void llvm::llvm_cast_assert_internal(const char * func)
```

Комментарий исходника

```
HLSL Change - throw special exception for cast mismatch
```

<a id="sym-1933261"></a>

## llvm::moveIfMoveConstructible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 29 · function

```
std::enable_if<std::is_constructible<T,V>::value,typename std::remove_reference<V>::type>::type && llvm::moveIfMoveConstructible(V & Val)
```

Возвращает результат std::move с аргументами Val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает std::move(Val)
```

<a id="sym-1933262"></a>

## llvm::moveIfMoveConstructible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 36 · function

```
std::enable_if<!std::is_constructible<T,V>::value,typename std::remove_reference<V>::type>::type & llvm::moveIfMoveConstructible(V & Val)
```

AST · строки 36–38

```
37 Возвращает Val
```

<a id="sym-1933263"></a>

## llvm::ReferenceStorage::ReferenceStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 46 · function

```
llvm::ReferenceStorage::ReferenceStorage(T & Ref)
```

AST · строки 46–46

```
46 Инициализирует — : Storage(&Ref)
46 Пустое тело функции.
```

<a id="sym-1933264"></a>

## llvm::ReferenceStorage::operator T&

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 48 · function

```
llvm::ReferenceStorage::operator T&() const
```

Границы Ctags · строки 48–48

```
48 Возвращает *Storage
```

<a id="sym-1933265"></a>

## llvm::ReferenceStorage::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 49 · function

```
T & llvm::ReferenceStorage::get() const
```

Границы Ctags · строки 49–49

```
49 Возвращает *Storage
```

<a id="sym-1933266"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 97 · function

```
llvm::ErrorOr::ErrorOr(E ErrorCode,typename std::enable_if<std::is_error_code_enum<E>::value||std::is_error_condition_enum<E>::value,void * >::type=0)
```

AST · строки 97–103

```
101 Инициализирует — : HasError(true)
102 Операция — new (getErrorStorage()) std::error_code(make_error_code(ErrorCode))
```

<a id="sym-1933267"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 105 · function

```
llvm::ErrorOr::ErrorOr(std::error_code EC)
```

AST · строки 105–107

```
105 Инициализирует — : HasError(true)
106 Операция — new (getErrorStorage()) std::error_code(EC)
```

<a id="sym-1933268"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 109 · function

```
llvm::ErrorOr::ErrorOr(T Val)
```

AST · строки 109–111

```
109 Инициализирует — : HasError(false)
110 Операция — new (getStorage()) storage_type(moveIfMoveConstructible<storage_type>(Val))
```

<a id="sym-1933269"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 113 · function

```
llvm::ErrorOr::ErrorOr(const ErrorOr & Other)
```

Передаёт управление copyConstruct с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 113–115

```
114 Вызывает copyConstruct(Other)
```

<a id="sym-1933270"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 118 · function

```
llvm::ErrorOr::ErrorOr(const ErrorOr<OtherT> & Other,typename std::enable_if<std::is_convertible<OtherT,T>::value>::type * =nullptr)
```

Передаёт управление copyConstruct с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 118–123

```
122 Вызывает copyConstruct(Other)
```

<a id="sym-1933271"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 126 · function

```
llvm::ErrorOr::ErrorOr(const ErrorOr<OtherT> & Other,typename std::enable_if<!std::is_convertible<OtherT,const T &>::value>::type * =nullptr)
```

Передаёт управление copyConstruct с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 126–131

```
130 Вызывает copyConstruct(Other)
```

<a id="sym-1933272"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 133 · function

```
llvm::ErrorOr::ErrorOr(ErrorOr && Other)
```

AST · строки 133–135

```
134 Вызывает moveConstruct(std::move(Other))
```

<a id="sym-1933273"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 138 · function

```
llvm::ErrorOr::ErrorOr(ErrorOr<OtherT> && Other,typename std::enable_if<std::is_convertible<OtherT,T>::value>::type * =nullptr)
```

AST · строки 138–143

```
142 Вызывает moveConstruct(std::move(Other))
```

<a id="sym-1933274"></a>

## llvm::ErrorOr::ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 148 · function

```
llvm::ErrorOr::ErrorOr(ErrorOr<OtherT> && Other,typename std::enable_if<!std::is_convertible<OtherT,T>::value>::type * =nullptr)
```

AST · строки 148–153

```
152 Вызывает moveConstruct(std::move(Other))
```

<a id="sym-1933275"></a>

## llvm::ErrorOr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 155 · function

```
ErrorOr & llvm::ErrorOr::operator =(const ErrorOr & Other)
```

Границы Ctags · строки 155–158

```
156 Вызывает copyAssign(Other)
157 Возвращает *this
```

<a id="sym-1933276"></a>

## llvm::ErrorOr::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 160 · function

```
ErrorOr & llvm::ErrorOr::operator =(ErrorOr && Other)
```

Границы Ctags · строки 160–163

```
161 Вызывает moveAssign(std::move(Other))
162 Возвращает *this
```

<a id="sym-1933277"></a>

## llvm::ErrorOr::~ErrorOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 165 · function

```
llvm::ErrorOr::~ErrorOr()
```

AST · строки 165–168

```
166 Если (!HasError)
167   Вызывает getStorage()->~storage_type()
```

<a id="sym-1933278"></a>

## llvm::ErrorOr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 171 · function

```
llvm::ErrorOr::operator bool() const
```

Возвращает результат применения оператора ! к HasError.

Границы Ctags · строки 171–173

```
172 Возвращает !HasError
```

<a id="sym-1933279"></a>

## llvm::ErrorOr::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 175 · function

```
reference llvm::ErrorOr::get()
```

AST · строки 175–175

```
175 Возвращает *getStorage()
```

<a id="sym-1933280"></a>

## llvm::ErrorOr::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 176 · function

```
const_reference llvm::ErrorOr::get() const
```

AST · строки 176–176

```
176 Возвращает const_cast<ErrorOr<T> *>(this)->get()
```

<a id="sym-1933281"></a>

## llvm::ErrorOr::getError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 178 · function

```
std::error_code llvm::ErrorOr::getError() const
```

AST · строки 178–180

```
179 Возвращает HasError ? *getErrorStorage() : std::error_code()
```

<a id="sym-1933282"></a>

## llvm::ErrorOr::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 182 · function

```
pointer llvm::ErrorOr::operator ->()
```

AST · строки 182–184

```
183 Возвращает toPointer(getStorage())
```

<a id="sym-1933283"></a>

## llvm::ErrorOr::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 186 · function

```
reference llvm::ErrorOr::operator *()
```

AST · строки 186–188

```
187 Возвращает *getStorage()
```

<a id="sym-1933284"></a>

## llvm::ErrorOr::copyConstruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 192 · function

```
void llvm::ErrorOr::copyConstruct(const ErrorOr<OtherT> & Other)
```

AST · строки 192–202

```
193 Если (!Other.HasError)
195   Записывает в HasError значение false
196   Операция — new (getStorage()) storage_type(*Other.getStorage())
197 Иначе
199   Записывает в HasError значение true
200   Операция — new (getErrorStorage()) std::error_code(Other.getError())
```

<a id="sym-1933285"></a>

## llvm::ErrorOr::compareThisIfSameType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 205 · function

```
bool llvm::ErrorOr::compareThisIfSameType(const T1 & a,const T1 & b)
```

AST · строки 205–207

```
206 Возвращает &a == &b
```

<a id="sym-1933286"></a>

## llvm::ErrorOr::compareThisIfSameType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 210 · function

```
bool llvm::ErrorOr::compareThisIfSameType(const T1 & a,const T2 & b)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 210–212

```
211 Возвращает false
```

<a id="sym-1933287"></a>

## llvm::ErrorOr::copyAssign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 215 · function

```
void llvm::ErrorOr::copyAssign(const ErrorOr<OtherT> & Other)
```

AST · строки 215–221

```
216 Если (compareThisIfSameType(*this, Other))
217   Завершает вызов без значения
219 Вызывает this->~ErrorOr()
220 Операция — new (this) ErrorOr(Other)
```

<a id="sym-1933288"></a>

## llvm::ErrorOr::moveConstruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 224 · function

```
void llvm::ErrorOr::moveConstruct(ErrorOr<OtherT> && Other)
```

AST · строки 224–234

```
225 Если (!Other.HasError)
227   Записывает в HasError значение false
228   Операция — new (getStorage()) storage_type(std::move(*Other.getStorage()))
229 Иначе
231   Записывает в HasError значение true
232   Операция — new (getErrorStorage()) std::error_code(Other.getError())
```

<a id="sym-1933289"></a>

## llvm::ErrorOr::moveAssign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 237 · function

```
void llvm::ErrorOr::moveAssign(ErrorOr<OtherT> && Other)
```

AST · строки 237–243

```
238 Если (compareThisIfSameType(*this, Other))
239   Завершает вызов без значения
241 Вызывает this->~ErrorOr()
242 Операция — new (this) ErrorOr(std::move(Other))
```

<a id="sym-1933290"></a>

## llvm::ErrorOr::toPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 245 · function

```
pointer llvm::ErrorOr::toPointer(pointer Val)
```

AST · строки 245–247

```
246 Возвращает Val
```

<a id="sym-1933291"></a>

## llvm::ErrorOr::toPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 249 · function

```
pointer llvm::ErrorOr::toPointer(wrap * Val)
```

AST · строки 249–251

```
250 Возвращает &Val->get()
```

<a id="sym-1933292"></a>

## llvm::ErrorOr::getStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 253 · function

```
storage_type * llvm::ErrorOr::getStorage()
```

AST · строки 253–256

```
254 Вызывает assert(!HasError && "Cannot get value when an error exists!")
255 Возвращает reinterpret_cast<storage_type*>(TStorage.buffer)
```

<a id="sym-1933293"></a>

## llvm::ErrorOr::getStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 258 · function

```
const storage_type * llvm::ErrorOr::getStorage() const
```

AST · строки 258–261

```
259 Вызывает assert(!HasError && "Cannot get value when an error exists!")
260 Возвращает reinterpret_cast<const storage_type*>(TStorage.buffer)
```

<a id="sym-1933294"></a>

## llvm::ErrorOr::getErrorStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 263 · function

```
std::error_code * llvm::ErrorOr::getErrorStorage()
```

AST · строки 263–266

```
264 Вызывает assert(HasError && "Cannot get error when a value exists!")
265 Возвращает reinterpret_cast<std::error_code *>(ErrorStorage.buffer)
```

<a id="sym-1933295"></a>

## llvm::ErrorOr::getErrorStorage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 268 · function

```
const std::error_code * llvm::ErrorOr::getErrorStorage() const
```

AST · строки 268–270

```
269 Возвращает const_cast<ErrorOr<T> *>(this)->getErrorStorage()
```

<a id="sym-1933296"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ErrorOr.h, строка 284 · function

```
std::enable_if<std::is_error_code_enum<E>::value||std::is_error_condition_enum<E>::value,bool>::type llvm::operator ==(const ErrorOr<T> & Err,E Code)
```

AST · строки 284–286

```
285 Возвращает Err.getError() == Code
```

<a id="sym-1933297"></a>

## llvm::FileOutputBuffer::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 40 · prototype

```
std::error_code llvm::FileOutputBuffer::create(StringRef FilePath,size_t Size,std::unique_ptr<FileOutputBuffer> & Result,unsigned Flags=0)
```

Комментарий исходника

```
Factory method to create an OutputBuffer object which manages a read/write
buffer of the specified size. When committed, the buffer will be written
to the file at the specified path.
```

<a id="sym-1933298"></a>

## llvm::FileOutputBuffer::getBufferStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 45 · function

```
uint8_t * llvm::FileOutputBuffer::getBufferStart()
```

AST · строки 45–47

```
46 Возвращает (uint8_t*)Region->data()
```

<a id="sym-1933299"></a>

## llvm::FileOutputBuffer::getBufferEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 50 · function

```
uint8_t * llvm::FileOutputBuffer::getBufferEnd()
```

AST · строки 50–52

```
51 Возвращает (uint8_t*)Region->data() + Region->size()
```

<a id="sym-1933300"></a>

## llvm::FileOutputBuffer::getBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 55 · function

```
size_t llvm::FileOutputBuffer::getBufferSize() const
```

Возвращает результат Region->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает Region->size()
```

<a id="sym-1933301"></a>

## llvm::FileOutputBuffer::getPath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 60 · function

```
StringRef llvm::FileOutputBuffer::getPath() const
```

AST · строки 60–62

```
61 Возвращает FinalPath
```

<a id="sym-1933302"></a>

## llvm::FileOutputBuffer::commit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 69 · prototype

```
std::error_code llvm::FileOutputBuffer::commit()
```

Комментарий исходника

```
Flushes the content of the buffer to its file and deallocates the
buffer.  If commit() is not called before this object's destructor
is called, the file is deleted in the destructor. The optional parameter
is used if it turns out you want the file size to be smaller than
initially requested.
```

<a id="sym-1933303"></a>

## llvm::FileOutputBuffer::~FileOutputBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 74 · prototype

```
llvm::FileOutputBuffer::~FileOutputBuffer()
```

Комментарий исходника

```
If this object was previously committed, the destructor just deletes
this object.  If this object was not committed, the destructor
deallocates the buffer and the target file is never written.
```

<a id="sym-1933304"></a>

## llvm::FileOutputBuffer::FileOutputBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 77 · prototype

```
llvm::FileOutputBuffer::FileOutputBuffer(const FileOutputBuffer &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933305"></a>

## llvm::FileOutputBuffer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 78 · prototype

```
FileOutputBuffer & llvm::FileOutputBuffer::operator =(const FileOutputBuffer &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933306"></a>

## llvm::FileOutputBuffer::FileOutputBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileOutputBuffer.h, строка 80 · prototype

```
llvm::FileOutputBuffer::FileOutputBuffer(std::unique_ptr<llvm::sys::fs::mapped_file_region> R,StringRef Path,StringRef TempPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933307"></a>

## llvm::sys::fs::GetFileSystemTlsStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 57 · prototype

```
std::error_code llvm::sys::fs::GetFileSystemTlsStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933308"></a>

## llvm::sys::fs::SetupPerThreadFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 59 · prototype

```
std::error_code llvm::sys::fs::SetupPerThreadFileSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933309"></a>

## llvm::sys::fs::CleanupPerThreadFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 60 · prototype

```
void llvm::sys::fs::CleanupPerThreadFileSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933310"></a>

## llvm::sys::fs::AutoCleanupPerThreadFileSystem::~AutoCleanupPerThreadFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 61 · function

```
llvm::sys::fs::AutoCleanupPerThreadFileSystem::~AutoCleanupPerThreadFileSystem()
```

Передаёт управление CleanupPerThreadFileSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает CleanupPerThreadFileSystem()
```

<a id="sym-1933311"></a>

## llvm::sys::fs::GetCurrentThreadFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 65 · prototype

```
MSFileSystemRef llvm::sys::fs::GetCurrentThreadFileSystem()
```

Комментарий исходника

```
<summary>Gets a reference to the file system installed for the current thread (possibly NULL).</summary>
<remarks>In practice, consumers of the library should always install a file system.</remarks>
```

<a id="sym-1933312"></a>

## llvm::sys::fs::SetCurrentThreadFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 70 · prototype

```
std::error_code llvm::sys::fs::SetCurrentThreadFileSystem(MSFileSystemRef value)
```

Комментарий исходника

```
<summary>
Sets the specified file system reference for the current thread.
</summary>
```

<a id="sym-1933313"></a>

## llvm::sys::fs::msf_read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 72 · prototype

```
int llvm::sys::fs::msf_read(int fd,void * buffer,unsigned int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933314"></a>

## llvm::sys::fs::msf_write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 73 · prototype

```
int llvm::sys::fs::msf_write(int fd,const void * buffer,unsigned int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933315"></a>

## llvm::sys::fs::msf_close

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 74 · prototype

```
int llvm::sys::fs::msf_close(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933316"></a>

## llvm::sys::fs::msf_setmode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 75 · prototype

```
int llvm::sys::fs::msf_setmode(int fd,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933317"></a>

## llvm::sys::fs::msf_lseek

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 76 · prototype

```
long llvm::sys::fs::msf_lseek(int fd,long offset,int origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933318"></a>

## llvm::sys::fs::AutoPerThreadSystem::AutoPerThreadSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 84 · function

```
llvm::sys::fs::AutoPerThreadSystem::AutoPerThreadSystem(::llvm::sys::fs::MSFileSystem * value)
```

AST · строки 84–88

```
85 Инициализирует — : m_pOrigValue(::llvm::sys::fs::GetCurrentThreadFileSystem())
86 Вызывает SetCurrentThreadFileSystem(nullptr)
87 Записывает в ec значение ::llvm::sys::fs::SetCurrentThreadFileSystem(value)
```

<a id="sym-1933319"></a>

## llvm::sys::fs::AutoPerThreadSystem::~AutoPerThreadSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 90 · function

```
llvm::sys::fs::AutoPerThreadSystem::~AutoPerThreadSystem()
```

AST · строки 90–98

```
92 Если (m_pOrigValue)
93   Вызывает ::llvm::sys::fs::SetCurrentThreadFileSystem(nullptr)
94   Вызывает ::llvm::sys::fs::SetCurrentThreadFileSystem(m_pOrigValue)
95 Иначе
95   Если (!ec)
96     Вызывает ::llvm::sys::fs::SetCurrentThreadFileSystem(nullptr)
```

<a id="sym-1933320"></a>

## llvm::sys::fs::AutoPerThreadSystem::error_code

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 100 · function

```
const std::error_code & llvm::sys::fs::AutoPerThreadSystem::error_code() const
```

Границы Ctags · строки 100–100

```
100 Возвращает ec
```

<a id="sym-1933321"></a>

## llvm::sys::fs::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 151 · function

```
perms llvm::sys::fs::operator |(perms l,perms r)
```

AST · строки 151–154

```
152 Возвращает static_cast<perms>( static_cast<unsigned short>(l) | static_cast<unsigned short>(r))
```

<a id="sym-1933322"></a>

## llvm::sys::fs::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 155 · function

```
perms llvm::sys::fs::operator &(perms l,perms r)
```

AST · строки 155–158

```
156 Возвращает static_cast<perms>( static_cast<unsigned short>(l) & static_cast<unsigned short>(r))
```

<a id="sym-1933323"></a>

## llvm::sys::fs::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 159 · function

```
perms & llvm::sys::fs::operator |=(perms & l,perms r)
```

Границы Ctags · строки 159–162

```
160 Записывает в l значение l | r
161 Возвращает l
```

<a id="sym-1933324"></a>

## llvm::sys::fs::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 163 · function

```
perms & llvm::sys::fs::operator &=(perms & l,perms r)
```

Границы Ctags · строки 163–166

```
164 Записывает в l значение l & r
165 Возвращает l
```

<a id="sym-1933325"></a>

## llvm::sys::fs::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 167 · function

```
perms llvm::sys::fs::operator ~(perms x)
```

AST · строки 167–169

```
168 Возвращает static_cast<perms>(~static_cast<unsigned short>(x))
```

<a id="sym-1933326"></a>

## llvm::sys::fs::UniqueID::UniqueID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 176 · prototype

```
llvm::sys::fs::UniqueID::UniqueID()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1933327"></a>

## llvm::sys::fs::UniqueID::UniqueID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 177 · function

```
llvm::sys::fs::UniqueID::UniqueID(uint64_t Device,uint64_t File)
```

AST · строки 177–177

```
177 Инициализирует — : Device(Device), File(File)
177 Пустое тело функции.
```

<a id="sym-1933328"></a>

## llvm::sys::fs::UniqueID::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 178 · function

```
bool llvm::sys::fs::UniqueID::operator ==(const UniqueID & Other) const
```

AST · строки 178–180

```
179 Возвращает Device == Other.Device && File == Other.File
```

<a id="sym-1933329"></a>

## llvm::sys::fs::UniqueID::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 181 · function

```
bool llvm::sys::fs::UniqueID::operator !=(const UniqueID & Other) const
```

AST · строки 181–181

```
181 Возвращает !(*this == Other)
```

<a id="sym-1933330"></a>

## llvm::sys::fs::UniqueID::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 182 · function

```
bool llvm::sys::fs::UniqueID::operator <(const UniqueID & Other) const
```

AST · строки 182–184

```
183 Возвращает std::tie(Device, File) < std::tie(Other.Device, Other.File)
```

<a id="sym-1933331"></a>

## llvm::sys::fs::UniqueID::getDevice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 185 · function

```
uint64_t llvm::sys::fs::UniqueID::getDevice() const
```

AST · строки 185–185

```
185 Возвращает Device
```

<a id="sym-1933332"></a>

## llvm::sys::fs::UniqueID::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 186 · function

```
uint64_t llvm::sys::fs::UniqueID::getFile() const
```

AST · строки 186–186

```
186 Возвращает File
```

<a id="sym-1933333"></a>

## llvm::sys::fs::file_status::file_status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 214 · function

```
llvm::sys::fs::file_status::file_status()
```

AST · строки 214–216

```
214 Инициализирует — : fs_st_dev(0), fs_st_ino(0), fs_st_mtime(0), fs_st_uid(0), fs_st_gid(0), fs_st_size(0), Type(file_type::status_error), Perms(perms_not_known)
216 Пустое тело функции.
```

<a id="sym-1933334"></a>

## llvm::sys::fs::file_status::file_status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 218 · function

```
llvm::sys::fs::file_status::file_status(file_type Type)
```

AST · строки 218–220

```
218 Инициализирует — : fs_st_dev(0), fs_st_ino(0), fs_st_mtime(0), fs_st_uid(0), fs_st_gid(0), fs_st_size(0), Type(Type), Perms(perms_not_known)
220 Пустое тело функции.
```

<a id="sym-1933335"></a>

## llvm::sys::fs::file_status::file_status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 222 · function

```
llvm::sys::fs::file_status::file_status(file_type Type,perms Perms,dev_t Dev,ino_t Ino,time_t MTime,uid_t UID,gid_t GID,off_t Size)
```

AST · строки 222–225

```
224 Инициализирует — : fs_st_dev(Dev), fs_st_ino(Ino), fs_st_mtime(MTime), fs_st_uid(UID), fs_st_gid(GID), fs_st_size(Size), Type(Type), Perms(Perms)
225 Пустое тело функции.
```

<a id="sym-1933336"></a>

## llvm::sys::fs::file_status::type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 249 · function

```
file_type llvm::sys::fs::file_status::type() const
```

AST · строки 249–249

```
249 Возвращает Type
```

<a id="sym-1933337"></a>

## llvm::sys::fs::file_status::permissions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 250 · function

```
perms llvm::sys::fs::file_status::permissions() const
```

AST · строки 250–250

```
250 Возвращает Perms
```

<a id="sym-1933338"></a>

## llvm::sys::fs::file_status::getLastModificationTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 251 · prototype

```
TimeValue llvm::sys::fs::file_status::getLastModificationTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933339"></a>

## llvm::sys::fs::file_status::getUniqueID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 252 · prototype

```
UniqueID llvm::sys::fs::file_status::getUniqueID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933340"></a>

## llvm::sys::fs::file_status::getUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 255 · function

```
uint32_t llvm::sys::fs::file_status::getUser() const
```

AST · строки 255–255

```
255 Возвращает fs_st_uid
```

<a id="sym-1933341"></a>

## llvm::sys::fs::file_status::getGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 256 · function

```
uint32_t llvm::sys::fs::file_status::getGroup() const
```

AST · строки 256–256

```
256 Возвращает fs_st_gid
```

<a id="sym-1933342"></a>

## llvm::sys::fs::file_status::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 257 · function

```
uint64_t llvm::sys::fs::file_status::getSize() const
```

AST · строки 257–257

```
257 Возвращает fs_st_size
```

<a id="sym-1933343"></a>

## llvm::sys::fs::file_status::getUser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 259 · function

```
uint32_t llvm::sys::fs::file_status::getUser() const
```

AST · строки 259–261

```
260 Возвращает 9999
```

<a id="sym-1933344"></a>

## llvm::sys::fs::file_status::getGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 262 · function

```
uint32_t llvm::sys::fs::file_status::getGroup() const
```

AST · строки 262–264

```
263 Возвращает 9999
```

<a id="sym-1933345"></a>

## llvm::sys::fs::file_status::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 265 · function

```
uint64_t llvm::sys::fs::file_status::getSize() const
```

AST · строки 265–267

```
266 Возвращает (uint64_t(FileSizeHigh) << 32) + FileSizeLow
```

<a id="sym-1933346"></a>

## llvm::sys::fs::file_status::type

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 271 · function

```
void llvm::sys::fs::file_status::type(file_type v)
```

Выполняет присваивание Type из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–271

```
271 Записывает в Type значение v
```

<a id="sym-1933347"></a>

## llvm::sys::fs::file_status::permissions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 272 · function

```
void llvm::sys::fs::file_status::permissions(perms p)
```

Выполняет присваивание Perms из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–272

```
272 Записывает в Perms значение p
```

<a id="sym-1933348"></a>

## llvm::sys::fs::file_magic::is_object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 305 · function

```
bool llvm::sys::fs::file_magic::is_object() const
```

AST · строки 305–307

```
306 Возвращает V == unknown ? false : true
```

<a id="sym-1933349"></a>

## llvm::sys::fs::file_magic::file_magic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 309 · function

```
llvm::sys::fs::file_magic::file_magic()
```

AST · строки 309–309

```
309 Инициализирует — : V(unknown)
309 Пустое тело функции.
```

<a id="sym-1933350"></a>

## llvm::sys::fs::file_magic::file_magic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 310 · function

```
llvm::sys::fs::file_magic::file_magic(Impl V)
```

AST · строки 310–310

```
310 Инициализирует — : V(V)
310 Пустое тело функции.
```

<a id="sym-1933351"></a>

## llvm::sys::fs::file_magic::operator Impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 311 · function

```
llvm::sys::fs::file_magic::operator Impl() const
```

Границы Ctags · строки 311–311

```
311 Возвращает V
```

<a id="sym-1933352"></a>

## llvm::sys::fs::make_absolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 332 · prototype

```
std::error_code llvm::sys::fs::make_absolute(SmallVectorImpl<char> & path)
```

Комментарий исходника

```
@brief Make \a path an absolute path.

Makes \a path absolute using the current directory if it is not already. An
empty \a path will result in the current directory.

/absolute/path   => /absolute/path
relative/../path => <current-directory>/relative/../path

@param path A path that is modified to be an absolute path.
@returns errc::success if \a path has been made absolute, otherwise a
platform-specific error_code.
```

<a id="sym-1933353"></a>

## llvm::sys::fs::create_directories

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 340 · prototype

```
std::error_code llvm::sys::fs::create_directories(const Twine & path,bool IgnoreExisting=true)
```

Комментарий исходника

```
@brief Create all the non-existent directories in path.

@param path Directories to create.
@returns errc::success if is_directory(path), otherwise a platform
specific error_code. If IgnoreExisting is false, also returns
error if the directory already existed.
```

<a id="sym-1933354"></a>

## llvm::sys::fs::create_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 349 · prototype

```
std::error_code llvm::sys::fs::create_directory(const Twine & path,bool IgnoreExisting=true)
```

Комментарий исходника

```
@brief Create the directory in path.

@param path Directory to create.
@returns errc::success if is_directory(path), otherwise a platform
specific error_code. If IgnoreExisting is false, also returns
error if the directory already existed.
```

<a id="sym-1933355"></a>

## llvm::sys::fs::create_link

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 362 · prototype

```
std::error_code llvm::sys::fs::create_link(const Twine & to,const Twine & from)
```

Комментарий исходника

```
@brief Create a link from \a from to \a to.

The link may be a soft or a hard link, depending on the platform. The caller
may not assume which one. Currently on windows it creates a hard link since
soft links require extra privileges. On unix, it creates a soft link since
hard links don't work on SMB file systems.

@param to The path to hard link to.
@param from The path to hard link from. This is created.
@returns errc::success if the link was created, otherwise a platform
specific error_code.
```

<a id="sym-1933356"></a>

## llvm::sys::fs::current_path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 369 · prototype

```
std::error_code llvm::sys::fs::current_path(SmallVectorImpl<char> & result)
```

Комментарий исходника

```
@brief Get the current path.

@param result Holds the current path on return.
@returns errc::success if the current path has been stored in result,
otherwise a platform-specific error_code.
```

<a id="sym-1933357"></a>

## llvm::sys::fs::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 377 · prototype

```
std::error_code llvm::sys::fs::remove(const Twine & path,bool IgnoreNonExisting=true)
```

Комментарий исходника

```
@brief Remove path. Equivalent to POSIX remove().

@param path Input path.
@returns errc::success if path has been removed or didn't exist, otherwise a
platform-specific error code. If IgnoreNonExisting is false, also
returns error if the file didn't exist.
```

<a id="sym-1933358"></a>

## llvm::sys::fs::rename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 383 · prototype

```
std::error_code llvm::sys::fs::rename(const Twine & from,const Twine & to)
```

Комментарий исходника

```
@brief Rename \a from to \a to. Files are renamed as if by POSIX rename().

@param from The path to rename from.
@param to The path to rename to. This is created.
```

<a id="sym-1933359"></a>

## llvm::sys::fs::copy_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 389 · prototype

```
std::error_code llvm::sys::fs::copy_file(const Twine & From,const Twine & To)
```

Комментарий исходника

```
@brief Copy the contents of \a From to \a To.

@param From The path to copy from.
@param To The path to copy to. This is created.
```

<a id="sym-1933360"></a>

## llvm::sys::fs::resize_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 397 · prototype

```
std::error_code llvm::sys::fs::resize_file(int FD,uint64_t Size)
```

Комментарий исходника

```
@brief Resize path to size. File is resized as if by POSIX truncate().

@param FD Input file descriptor.
@param Size Size to resize to.
@returns errc::success if \a path has been resized to \a size, otherwise a
platform-specific error_code.
```

<a id="sym-1933361"></a>

## llvm::sys::fs::exists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 408 · prototype

```
bool llvm::sys::fs::exists(file_status status)
```

Комментарий исходника

```
@brief Does file exist?

@param status A file_status previously returned from stat.
@returns True if the file represented by status exists, false if it does
not.
```

<a id="sym-1933362"></a>

## llvm::sys::fs::access

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 417 · prototype

```
std::error_code llvm::sys::fs::access(const Twine & Path,AccessMode Mode)
```

Комментарий исходника

```
@brief Can the file be accessed?

@param Path Input path.
@returns errc::success if the path can be accessed, otherwise a
platform-specific error_code.
```

<a id="sym-1933363"></a>

## llvm::sys::fs::exists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 423 · function

```
bool llvm::sys::fs::exists(const Twine & Path)
```

AST · строки 423–425

```
424 Возвращает !access(Path, AccessMode::Exist)
```

<a id="sym-1933364"></a>

## llvm::sys::fs::can_execute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 431 · function

```
bool llvm::sys::fs::can_execute(const Twine & Path)
```

AST · строки 431–433

```
432 Возвращает !access(Path, AccessMode::Execute)
```

<a id="sym-1933365"></a>

## llvm::sys::fs::can_write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 439 · function

```
bool llvm::sys::fs::can_write(const Twine & Path)
```

AST · строки 439–441

```
440 Возвращает !access(Path, AccessMode::Write)
```

<a id="sym-1933366"></a>

## llvm::sys::fs::equivalent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 452 · prototype

```
bool llvm::sys::fs::equivalent(file_status A,file_status B)
```

Комментарий исходника

```
@brief Do file_status's represent the same thing?

@param A Input file_status.
@param B Input file_status.

assert(status_known(A) || status_known(B));

@returns True if A and B both represent the same file system entity, false
otherwise.
```

<a id="sym-1933367"></a>

## llvm::sys::fs::equivalent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 464 · prototype

```
std::error_code llvm::sys::fs::equivalent(const Twine & A,const Twine & B,bool & result)
```

Комментарий исходника

```
@brief Do paths represent the same thing?

assert(status_known(A) || status_known(B));

@param A Input path A.
@param B Input path B.
@param result Set to true if stat(A) and stat(B) have the same device and
inode (or equivalent).
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933368"></a>

## llvm::sys::fs::equivalent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 468 · function

```
bool llvm::sys::fs::equivalent(const Twine & A,const Twine & B)
```

AST · строки 468–471

```
469 Объявляет — bool result;
470 Возвращает !equivalent(A, B, result) && result
```

<a id="sym-1933369"></a>

## llvm::sys::fs::is_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 477 · prototype

```
bool llvm::sys::fs::is_directory(file_status status)
```

Комментарий исходника

```
@brief Does status represent a directory?

@param status A file_status previously returned from status.
@returns status.type() == file_type::directory_file.
```

<a id="sym-1933370"></a>

## llvm::sys::fs::is_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 486 · prototype

```
std::error_code llvm::sys::fs::is_directory(const Twine & path,bool & result)
```

Комментарий исходника

```
@brief Is path a directory?

@param path Input path.
@param result Set to true if \a path is a directory, false if it is not.
Undefined otherwise.
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933371"></a>

## llvm::sys::fs::is_directory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 490 · function

```
bool llvm::sys::fs::is_directory(const Twine & Path)
```

AST · строки 490–493

```
491 Объявляет — bool Result;
492 Возвращает !is_directory(Path, Result) && Result
```

<a id="sym-1933372"></a>

## llvm::sys::fs::is_regular_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 499 · prototype

```
bool llvm::sys::fs::is_regular_file(file_status status)
```

Комментарий исходника

```
@brief Does status represent a regular file?

@param status A file_status previously returned from status.
@returns status_known(status) && status.type() == file_type::regular_file.
```

<a id="sym-1933373"></a>

## llvm::sys::fs::is_regular_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 508 · prototype

```
std::error_code llvm::sys::fs::is_regular_file(const Twine & path,bool & result)
```

Комментарий исходника

```
@brief Is path a regular file?

@param path Input path.
@param result Set to true if \a path is a regular file, false if it is not.
Undefined otherwise.
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933374"></a>

## llvm::sys::fs::is_regular_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 512 · function

```
bool llvm::sys::fs::is_regular_file(const Twine & Path)
```

AST · строки 512–517

```
513 Объявляет — bool Result;
514 Если (is_regular_file(Path, Result))
515   Возвращает false
516 Возвращает Result
```

<a id="sym-1933375"></a>

## llvm::sys::fs::is_other

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 524 · prototype

```
bool llvm::sys::fs::is_other(file_status status)
```

Комментарий исходника

```
@brief Does this status represent something that exists but is not a
directory, regular file, or symlink?

@param status A file_status previously returned from status.
@returns exists(s) && !is_regular_file(s) && !is_directory(s)
```

<a id="sym-1933376"></a>

## llvm::sys::fs::is_other

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 534 · prototype

```
std::error_code llvm::sys::fs::is_other(const Twine & path,bool & result)
```

Комментарий исходника

```
@brief Is path something that exists but is not a directory,
regular file, or symlink?

@param path Input path.
@param result Set to true if \a path exists, but is not a directory, regular
file, or a symlink, false if it does not. Undefined otherwise.
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933377"></a>

## llvm::sys::fs::status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 542 · prototype

```
std::error_code llvm::sys::fs::status(const Twine & path,file_status & result)
```

Комментарий исходника

```
@brief Get file status as if by POSIX stat().

@param path Input path.
@param result Set to the file status.
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933378"></a>

## llvm::sys::fs::status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 545 · prototype

```
std::error_code llvm::sys::fs::status(int FD,file_status & Result)
```

Комментарий исходника

```
@brief A version for when a file descriptor is already available.
```

<a id="sym-1933379"></a>

## llvm::sys::fs::file_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 553 · function

```
std::error_code llvm::sys::fs::file_size(const Twine & Path,uint64_t & Result)
```

AST · строки 553–560

```
554 Объявляет — file_status Status;
555 Объявляет — std::error_code EC = status(Path, Status);
556 Если (EC)
557   Возвращает EC
558 Записывает в Result значение Status.getSize()
559 Возвращает std::error_code()
```

<a id="sym-1933380"></a>

## llvm::sys::fs::setLastModificationAndAccessTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 567 · prototype

```
std::error_code llvm::sys::fs::setLastModificationAndAccessTime(int FD,TimeValue Time)
```

Комментарий исходника

```
@brief Set the file modification and access time.

@returns errc::success if the file times were successfully set, otherwise a
platform-specific error_code or errc::function_not_supported on
platforms where the functionality isn't available.
```

<a id="sym-1933381"></a>

## llvm::sys::fs::status_known

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 573 · prototype

```
bool llvm::sys::fs::status_known(file_status s)
```

Комментарий исходника

```
@brief Is status available?

@param s Input file status.
@returns True if status() != status_error.
```

<a id="sym-1933382"></a>

## llvm::sys::fs::status_known

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 581 · prototype

```
std::error_code llvm::sys::fs::status_known(const Twine & path,bool & result)
```

Комментарий исходника

```
@brief Is status available?

@param path Input path.
@param result Set to true if status() != status_error.
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933383"></a>

## llvm::sys::fs::createUniqueFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 604 · prototype

```
std::error_code llvm::sys::fs::createUniqueFile(const Twine & Model,int & ResultFD,SmallVectorImpl<char> & ResultPath,unsigned Mode=all_read|all_write)
```

Комментарий исходника

```
@brief Create a uniquely named file.

Generates a unique path suitable for a temporary file and then opens it as a
file. The name is based on \a model with '%' replaced by a random char in
[0-9a-f]. If \a model is not an absolute path, a suitable temporary
directory will be prepended.

Example: clang-%%-%%-%%-%%-%%.s => clang-a0-b1-c2-d3-e4.s

This is an atomic operation. Either the file is created and opened, or the
file system is left untouched.

The intendend use is for files that are to be kept, possibly after
renaming them. For example, when running 'clang -c foo.o', the file can
be first created as foo-abc123.o and then renamed.

@param Model Name to base unique path off of.
@param ResultFD Set to the opened file's file descriptor.
@param ResultPath Set to the opened file's absolute path.
@returns errc::success if Result{FD,Path} have been successfully set,
otherwise a platform-specific error_code.
```

<a id="sym-1933384"></a>

## llvm::sys::fs::createUniqueFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 609 · prototype

```
std::error_code llvm::sys::fs::createUniqueFile(const Twine & Model,SmallVectorImpl<char> & ResultPath)
```

Комментарий исходника

```
@brief Simpler version for clients that don't want an open file.
```

<a id="sym-1933385"></a>

## llvm::sys::fs::createTemporaryFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 620 · prototype

```
std::error_code llvm::sys::fs::createTemporaryFile(const Twine & Prefix,StringRef Suffix,int & ResultFD,SmallVectorImpl<char> & ResultPath)
```

Комментарий исходника

```
@brief Create a file in the system temporary directory.

The filename is of the form prefix-random_chars.suffix. Since the directory
is not know to the caller, Prefix and Suffix cannot have path separators.
The files are created with mode 0600.

This should be used for things like a temporary .s that is removed after
running the assembler.
```

<a id="sym-1933386"></a>

## llvm::sys::fs::createTemporaryFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 625 · prototype

```
std::error_code llvm::sys::fs::createTemporaryFile(const Twine & Prefix,StringRef Suffix,SmallVectorImpl<char> & ResultPath)
```

Комментарий исходника

```
@brief Simpler version for clients that don't want an open file.
```

<a id="sym-1933387"></a>

## llvm::sys::fs::createUniqueDirectory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 628 · prototype

```
std::error_code llvm::sys::fs::createUniqueDirectory(const Twine & Prefix,SmallVectorImpl<char> & ResultPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933388"></a>

## llvm::sys::fs::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 651 · function

```
OpenFlags llvm::sys::fs::operator |(OpenFlags A,OpenFlags B)
```

AST · строки 651–653

```
652 Возвращает OpenFlags(unsigned(A) | unsigned(B))
```

<a id="sym-1933389"></a>

## llvm::sys::fs::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 655 · function

```
OpenFlags & llvm::sys::fs::operator |=(OpenFlags & A,OpenFlags B)
```

Границы Ctags · строки 655–658

```
656 Записывает в A значение A | B
657 Возвращает A
```

<a id="sym-1933390"></a>

## llvm::sys::fs::openFileForWrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 660 · prototype

```
std::error_code llvm::sys::fs::openFileForWrite(const Twine & Name,int & ResultFD,OpenFlags Flags,unsigned Mode=0666)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933391"></a>

## llvm::sys::fs::openFileForRead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 663 · prototype

```
std::error_code llvm::sys::fs::openFileForRead(const Twine & Name,int & ResultFD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933392"></a>

## llvm::sys::fs::identify_magic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 666 · prototype

```
file_magic llvm::sys::fs::identify_magic(StringRef magic)
```

Комментарий исходника

```
@brief Identify the type of a binary file based on how magical it is.
```

<a id="sym-1933393"></a>

## llvm::sys::fs::identify_magic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 674 · prototype

```
std::error_code llvm::sys::fs::identify_magic(const Twine & path,file_magic & result)
```

Комментарий исходника

```
@brief Get and identify \a path's type based on its content.

@param path Input path.
@param result Set to the type of file, or file_magic::unknown.
@returns errc::success if result has been successfully set, otherwise a
platform-specific error_code.
```

<a id="sym-1933394"></a>

## llvm::sys::fs::getUniqueID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 676 · prototype

```
std::error_code llvm::sys::fs::getUniqueID(const Twine Path,UniqueID & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933395"></a>

## llvm::sys::fs::mapped_file_region::mapped_file_region

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 681 · prototype

```
llvm::sys::fs::mapped_file_region::mapped_file_region()
```

Явное объявление · строки 681–681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933396"></a>

## llvm::sys::fs::mapped_file_region::mapped_file_region

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 682 · prototype

```
llvm::sys::fs::mapped_file_region::mapped_file_region(mapped_file_region &)
```

Явное объявление · строки 682–682

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933397"></a>

## llvm::sys::fs::mapped_file_region::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 683 · prototype

```
mapped_file_region & llvm::sys::fs::mapped_file_region::operator =(mapped_file_region &)
```

Явное объявление · строки 683–683

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933398"></a>

## llvm::sys::fs::mapped_file_region::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 697 · prototype

```
std::error_code llvm::sys::fs::mapped_file_region::init(int FD,uint64_t Offset,mapmode Mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933399"></a>

## llvm::sys::fs::mapped_file_region::mapped_file_region

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 703 · prototype

```
llvm::sys::fs::mapped_file_region::mapped_file_region(int fd,mapmode mode,uint64_t length,uint64_t offset,std::error_code & ec)
```

Комментарий исходника

```
\param fd An open file descriptor to map. mapped_file_region takes
ownership if closefd is true. It must have been opended in the correct
mode.
```

<a id="sym-1933400"></a>

## llvm::sys::fs::mapped_file_region::~mapped_file_region

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 706 · prototype

```
llvm::sys::fs::mapped_file_region::~mapped_file_region()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933401"></a>

## llvm::sys::fs::mapped_file_region::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 708 · prototype

```
uint64_t llvm::sys::fs::mapped_file_region::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933402"></a>

## llvm::sys::fs::mapped_file_region::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 709 · prototype

```
char * llvm::sys::fs::mapped_file_region::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933403"></a>

## llvm::sys::fs::mapped_file_region::const_data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 713 · prototype

```
const char * llvm::sys::fs::mapped_file_region::const_data() const
```

Комментарий исходника

```
Get a const view of the data. Modifying this memory has undefined
behavior.
```

<a id="sym-1933404"></a>

## llvm::sys::fs::mapped_file_region::alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 716 · prototype

```
int llvm::sys::fs::mapped_file_region::alignment()
```

Комментарий исходника

```
\returns The minimum alignment offset must be.
```

<a id="sym-1933405"></a>

## llvm::sys::fs::getMainExecutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 722 · prototype

```
std::string llvm::sys::fs::getMainExecutable(const char * argv0,void * MainExecAddr)
```

Комментарий исходника

```
Return the path to the main executable, given the value of argv[0] from
program startup and the address of main itself. In extremis, this function
may fail and return an empty path.
```

<a id="sym-1933406"></a>

## llvm::sys::fs::directory_entry::directory_entry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 736 · function

```
llvm::sys::fs::directory_entry::directory_entry(const Twine & path,file_status st=file_status ())
```

AST · строки 736–738

```
737 Инициализирует — : Path(path.str()) , Status(st)
738 Пустое тело функции.
```

<a id="sym-1933407"></a>

## llvm::sys::fs::directory_entry::directory_entry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 740 · function

```
llvm::sys::fs::directory_entry::directory_entry()
```

AST · строки 740–740

```
740 Пустое тело функции.
```

<a id="sym-1933408"></a>

## llvm::sys::fs::directory_entry::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 742 · function

```
void llvm::sys::fs::directory_entry::assign(const Twine & path,file_status st=file_status ())
```

AST · строки 742–745

```
743 Записывает в Path значение path.str()
744 Записывает в Status значение st
```

<a id="sym-1933409"></a>

## llvm::sys::fs::directory_entry::replace_filename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 747 · prototype

```
void llvm::sys::fs::directory_entry::replace_filename(const Twine & filename,file_status st=file_status ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1933410"></a>

## llvm::sys::fs::directory_entry::path

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 749 · function

```
const std::string & llvm::sys::fs::directory_entry::path() const
```

Границы Ctags · строки 749–749

```
749 Возвращает Path
```

<a id="sym-1933411"></a>

## llvm::sys::fs::directory_entry::status

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 750 · prototype

```
std::error_code llvm::sys::fs::directory_entry::status(file_status & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933412"></a>

## llvm::sys::fs::directory_entry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 752 · function

```
bool llvm::sys::fs::directory_entry::operator ==(const directory_entry & rhs) const
```

Результат определяет оператор == для левого операнда Path и правого операнда rhs.Path.

AST · строки 752–752

```
752 Возвращает Path == rhs.Path
```

<a id="sym-1933413"></a>

## llvm::sys::fs::directory_entry::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 753 · function

```
bool llvm::sys::fs::directory_entry::operator !=(const directory_entry & rhs) const
```

AST · строки 753–753

```
753 Возвращает !(*this == rhs)
```

<a id="sym-1933414"></a>

## llvm::sys::fs::directory_entry::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 754 · prototype

```
bool llvm::sys::fs::directory_entry::operator <(const directory_entry & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933415"></a>

## llvm::sys::fs::directory_entry::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 755 · prototype

```
bool llvm::sys::fs::directory_entry::operator <=(const directory_entry & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933416"></a>

## llvm::sys::fs::directory_entry::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 756 · prototype

```
bool llvm::sys::fs::directory_entry::operator >(const directory_entry & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933417"></a>

## llvm::sys::fs::directory_entry::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 757 · prototype

```
bool llvm::sys::fs::directory_entry::operator >=(const directory_entry & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933418"></a>

## llvm::sys::fs::detail::directory_iterator_construct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 763 · prototype

```
std::error_code llvm::sys::fs::detail::directory_iterator_construct(DirIterState &,StringRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933419"></a>

## llvm::sys::fs::detail::directory_iterator_increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 764 · prototype

```
std::error_code llvm::sys::fs::detail::directory_iterator_increment(DirIterState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933420"></a>

## llvm::sys::fs::detail::directory_iterator_destruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 765 · prototype

```
std::error_code llvm::sys::fs::detail::directory_iterator_destruct(DirIterState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933421"></a>

## llvm::sys::fs::detail::DirIterState::DirIterState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 770 · function

```
llvm::sys::fs::detail::DirIterState::DirIterState()
```

AST · строки 770–771

```
771 Инициализирует — : IterationHandle(0)
771 Пустое тело функции.
```

<a id="sym-1933422"></a>

## llvm::sys::fs::detail::DirIterState::~DirIterState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 773 · function

```
llvm::sys::fs::detail::DirIterState::~DirIterState()
```

Передаёт управление directory_iterator_destruct с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 773–775

```
774 Вызывает directory_iterator_destruct(*this)
```

<a id="sym-1933423"></a>

## llvm::sys::fs::directory_iterator::directory_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 789 · function

```
llvm::sys::fs::directory_iterator::directory_iterator(const Twine & path,std::error_code & ec)
```

AST · строки 789–794

```
790 Записывает в State значение new detail::DirIterState
791 Объявляет — SmallString<128> path_storage;
792 Записывает в ec значение detail::directory_iterator_construct(*State, path.toStringRef(path_storage))
```

<a id="sym-1933424"></a>

## llvm::sys::fs::directory_iterator::directory_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 796 · function

```
llvm::sys::fs::directory_iterator::directory_iterator(const directory_entry & de,std::error_code & ec)
```

AST · строки 796–799

```
797 Записывает в State значение new detail::DirIterState
798 Записывает в ec значение detail::directory_iterator_construct(*State, de.path())
```

<a id="sym-1933425"></a>

## llvm::sys::fs::directory_iterator::directory_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 802 · function

```
llvm::sys::fs::directory_iterator::directory_iterator()
```

AST · строки 802–802

```
802 Инициализирует — : State(nullptr)
802 Пустое тело функции.
```

<a id="sym-1933426"></a>

## llvm::sys::fs::directory_iterator::increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 805 · function

```
directory_iterator & llvm::sys::fs::directory_iterator::increment(std::error_code & ec)
```

Границы Ctags · строки 805–808

```
806 Записывает в ec значение directory_iterator_increment(*State)
807 Возвращает *this
```

<a id="sym-1933427"></a>

## llvm::sys::fs::directory_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 810 · function

```
const directory_entry & llvm::sys::fs::directory_iterator::operator *() const
```

Границы Ctags · строки 810–810

```
810 Возвращает State->CurrentEntry
```

<a id="sym-1933428"></a>

## llvm::sys::fs::directory_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 811 · function

```
const directory_entry * llvm::sys::fs::directory_iterator::operator ->() const
```

Применяет унарный оператор & к State->CurrentEntry и возвращает результат.

AST · строки 811–811

```
811 Возвращает &State->CurrentEntry
```

<a id="sym-1933429"></a>

## llvm::sys::fs::directory_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 813 · function

```
bool llvm::sys::fs::directory_iterator::operator ==(const directory_iterator & RHS) const
```

AST · строки 813–821

```
814 Если (State == RHS.State)
815   Возвращает true
816 Если (!RHS.State)
817   Возвращает State->CurrentEntry == directory_entry()
818 Если (!State)
819   Возвращает RHS.State->CurrentEntry == directory_entry()
820 Возвращает State->CurrentEntry == RHS.State->CurrentEntry
```

<a id="sym-1933430"></a>

## llvm::sys::fs::directory_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 823 · function

```
bool llvm::sys::fs::directory_iterator::operator !=(const directory_iterator & RHS) const
```

AST · строки 823–825

```
824 Возвращает !(*this == RHS)
```

<a id="sym-1933431"></a>

## llvm::sys::fs::detail::RecDirIterState::RecDirIterState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 834 · function

```
llvm::sys::fs::detail::RecDirIterState::RecDirIterState()
```

AST · строки 834–836

```
835 Инициализирует — : Level(0) , HasNoPushRequest(false)
836 Пустое тело функции.
```

<a id="sym-1933432"></a>

## llvm::sys::fs::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 850 · function

```
llvm::sys::fs::recursive_directory_iterator::recursive_directory_iterator()
```

AST · строки 850–850

```
850 Пустое тело функции.
```

<a id="sym-1933433"></a>

## llvm::sys::fs::recursive_directory_iterator::recursive_directory_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 851 · function

```
llvm::sys::fs::recursive_directory_iterator::recursive_directory_iterator(const Twine & path,std::error_code & ec)
```

AST · строки 851–856

```
852 Инициализирует — : State(new detail::RecDirIterState)
853 Вызывает State->Stack.push(directory_iterator(path, ec))
854 Если (State->Stack.top() == directory_iterator())
855   Вызывает State.reset()
```

<a id="sym-1933434"></a>

## llvm::sys::fs::recursive_directory_iterator::increment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 858 · function

```
recursive_directory_iterator & llvm::sys::fs::recursive_directory_iterator::increment(std::error_code & ec)
```

Границы Ctags · строки 858–888

```
859 Объявляет — const directory_iterator end_itr;
861 Если (State->HasNoPushRequest)
862   Записывает в State->HasNoPushRequest значение false
863 Иначе
864   Объявляет — file_status st;
865   Если ((ec = State->Stack.top()->status(st)))
865     Возвращает *this
866   Если (is_directory(st))
867     Вызывает State->Stack.push(directory_iterator(*State->Stack.top(), ec))
868     Если (ec)
868       Возвращает *this
869     Если (State->Stack.top() != end_itr)
870       Операция — ++State->Level
871       Возвращает *this
873     Вызывает State->Stack.pop()
877 Цикл с условием — while (!State->Stack.empty() && State->Stack.top().increment(ec) == end_itr)
879   Вызывает State->Stack.pop()
880   Операция — --State->Level
884 Если (State->Stack.empty())
885   Вызывает State.reset()
887 Возвращает *this
```

<a id="sym-1933435"></a>

## llvm::sys::fs::recursive_directory_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 890 · function

```
const directory_entry & llvm::sys::fs::recursive_directory_iterator::operator *() const
```

Границы Ctags · строки 890–890

```
890 Возвращает *State->Stack.top()
```

<a id="sym-1933436"></a>

## llvm::sys::fs::recursive_directory_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 891 · function

```
const directory_entry * llvm::sys::fs::recursive_directory_iterator::operator ->() const
```

AST · строки 891–891

```
891 Возвращает &*State->Stack.top()
```

<a id="sym-1933437"></a>

## llvm::sys::fs::recursive_directory_iterator::level

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 895 · function

```
int llvm::sys::fs::recursive_directory_iterator::level() const
```

AST · строки 895–895

```
895 Возвращает State->Level
```

<a id="sym-1933438"></a>

## llvm::sys::fs::recursive_directory_iterator::no_push_request

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 898 · function

```
bool llvm::sys::fs::recursive_directory_iterator::no_push_request() const
```

AST · строки 898–898

```
898 Возвращает State->HasNoPushRequest
```

<a id="sym-1933439"></a>

## llvm::sys::fs::recursive_directory_iterator::pop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 902 · function

```
void llvm::sys::fs::recursive_directory_iterator::pop()
```

AST · строки 902–919

```
903 Вызывает assert(State && "Cannot pop an end iterator!")
904 Вызывает assert(State->Level > 0 && "Cannot pop an iterator with level < 1")
906 Объявляет — const directory_iterator end_itr;
907 Объявляет — std::error_code ec;
908 Тело цикла — do
909   Если (ec)
910     Вызывает report_fatal_error("Error incrementing directory iterator.")
911   Вызывает State->Stack.pop()
912   Операция — --State->Level
908 Условие продолжения — (!State->Stack.empty() && State->Stack.top().increment(ec) == end_itr)
917 Если (State->Stack.empty())
918   Вызывает State.reset()
```

<a id="sym-1933440"></a>

## llvm::sys::fs::recursive_directory_iterator::no_push

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 922 · function

```
void llvm::sys::fs::recursive_directory_iterator::no_push()
```

Выполняет присваивание State->HasNoPushRequest из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 922–922

```
922 Записывает в State->HasNoPushRequest значение true
```

<a id="sym-1933441"></a>

## llvm::sys::fs::recursive_directory_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 924 · function

```
bool llvm::sys::fs::recursive_directory_iterator::operator ==(const recursive_directory_iterator & RHS) const
```

Результат определяет оператор == для левого операнда State и правого операнда RHS.State.

AST · строки 924–926

```
925 Возвращает State == RHS.State
```

<a id="sym-1933442"></a>

## llvm::sys::fs::recursive_directory_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileSystem.h, строка 928 · function

```
bool llvm::sys::fs::recursive_directory_iterator::operator !=(const recursive_directory_iterator & RHS) const
```

AST · строки 928–930

```
929 Возвращает !(*this == RHS)
```

<a id="sym-1933443"></a>

## llvm::DiffFilesWithTolerance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileUtilities.h, строка 30 · prototype

```
int llvm::DiffFilesWithTolerance(StringRef FileA,StringRef FileB,double AbsTol,double RelTol,std::string * Error=nullptr)
```

Комментарий исходника

```
DiffFilesWithTolerance - Compare the two files specified, returning 0 if
the files match, 1 if they are different, and 2 if there is a file error.
This function allows you to specify an absolute and relative FP error that
is allowed to exist.  If you specify a string to fill in for the error
option, it will set the string to an error message if an error occurs, or
if the files are different.
```

<a id="sym-1933444"></a>

## llvm::FileRemover::FileRemover

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileUtilities.h, строка 44 · function

```
llvm::FileRemover::FileRemover()
```

AST · строки 44–44

```
44 Инициализирует — : DeleteIt(false)
44 Пустое тело функции.
```

<a id="sym-1933445"></a>

## llvm::FileRemover::FileRemover

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileUtilities.h, строка 46 · function

```
llvm::FileRemover::FileRemover(const Twine & filename,bool deleteIt=true)
```

AST · строки 46–49

```
47 Инициализирует — : DeleteIt(deleteIt)
48 Вызывает filename.toVector(Filename)
```

<a id="sym-1933446"></a>

## llvm::FileRemover::~FileRemover

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileUtilities.h, строка 51 · function

```
llvm::FileRemover::~FileRemover()
```

AST · строки 51–56

```
52 Если (DeleteIt)
54   Вызывает sys::fs::remove(Filename)
```

<a id="sym-1933447"></a>

## llvm::FileRemover::setFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileUtilities.h, строка 61 · function

```
void llvm::FileRemover::setFile(const Twine & filename,bool deleteIt=true)
```

AST · строки 61–70

```
62 Если (DeleteIt)
64   Вызывает sys::fs::remove(Filename)
67 Вызывает Filename.clear()
68 Вызывает filename.toVector(Filename)
69 Записывает в DeleteIt значение deleteIt
```

<a id="sym-1933448"></a>

## llvm::FileRemover::releaseFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FileUtilities.h, строка 74 · function

```
void llvm::FileRemover::releaseFile()
```

Выполняет присваивание DeleteIt из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в DeleteIt значение false
```

<a id="sym-1933449"></a>

## llvm::format_object_base::~format_object_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 41 · prototype

```
llvm::format_object_base::~format_object_base()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1933450"></a>

## llvm::format_object_base::format_object_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 42 · prototype

```
llvm::format_object_base::format_object_base(const format_object_base &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1933451"></a>

## llvm::format_object_base::home

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 43 · prototype

```
void llvm::format_object_base::home()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933452"></a>

## llvm::format_object_base::snprint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 46 · prototype

```
int llvm::format_object_base::snprint(char * Buffer,unsigned BufferSize) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933453"></a>

## llvm::format_object_base::format_object_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 49 · function

```
llvm::format_object_base::format_object_base(const char * fmt)
```

AST · строки 49–49

```
49 Инициализирует — : Fmt(fmt)
49 Пустое тело функции.
```

<a id="sym-1933454"></a>

## llvm::format_object_base::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 54 · function

```
unsigned llvm::format_object_base::print(char * Buffer,unsigned BufferSize) const
```

AST с фрагментами · строки 54–71

```
55 Вызывает assert(BufferSize && "Invalid buffer size!")
58 Объявляет — int N = snprint(Buffer, BufferSize);
61 Если (N < 0)
62   Возвращает BufferSize * 2
66 Если (unsigned(N) >= BufferSize)
67   Возвращает N + 1
70 Возвращает N
```

<a id="sym-1933455"></a>

## llvm::format_object::snprint_tuple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 84 · function

```
int llvm::format_object::snprint_tuple(char * Buffer,unsigned BufferSize,index_sequence<Is...>) const
```

AST · строки 84–94

```
86 Ветка препроцессора — #ifdef _MSC_VER
90   Возвращает _snprintf_s(Buffer, BufferSize, _TRUNCATE, Fmt, std::get<Is>(Vals)...)
91   Ветка препроцессора — #else
92     Возвращает snprintf(Buffer, BufferSize, Fmt, std::get<Is>(Vals)...)
```

<a id="sym-1933456"></a>

## llvm::format_object::format_object

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 97 · function

```
llvm::format_object::format_object(const char * fmt,const Ts &...vals)
```

AST · строки 97–98

```
98 Инициализирует — : format_object_base(fmt), Vals(vals...)
98 Пустое тело функции.
```

<a id="sym-1933457"></a>

## llvm::format_object::snprint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 100 · function

```
int llvm::format_object::snprint(char * Buffer,unsigned BufferSize) const
```

AST · строки 100–102

```
101 Возвращает snprint_tuple(Buffer, BufferSize, index_sequence_for<Ts...>())
```

<a id="sym-1933458"></a>

## llvm::format

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 115 · function

```
format_object<Ts...> llvm::format(const char * Fmt,const Ts &...Vals)
```

AST · строки 115–117

```
116 Возвращает format_object<Ts...>(Fmt, Vals...)
```

<a id="sym-1933459"></a>

## llvm::FormattedString::FormattedString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 126 · function

```
llvm::FormattedString::FormattedString(StringRef S,unsigned W,bool R)
```

AST · строки 126–127

```
127 Инициализирует — : Str(S), Width(W), RightJustify(R)
127 Пустое тело функции.
```

<a id="sym-1933460"></a>

## llvm::left_justify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 133 · function

```
FormattedString llvm::left_justify(StringRef Str,unsigned Width)
```

Возвращает результат FormattedString с аргументами Str, Width, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает FormattedString(Str, Width, false)
```

<a id="sym-1933461"></a>

## llvm::right_justify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 140 · function

```
FormattedString llvm::right_justify(StringRef Str,unsigned Width)
```

Возвращает результат FormattedString с аргументами Str, Width, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–142

```
141 Возвращает FormattedString(Str, Width, true)
```

<a id="sym-1933462"></a>

## llvm::FormattedNumber::FormattedNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 154 · function

```
llvm::FormattedNumber::FormattedNumber(uint64_t HV,int64_t DV,unsigned W,bool H,bool U,bool Prefix)
```

AST · строки 154–157

```
156 Инициализирует — : HexValue(HV), DecValue(DV), Width(W), Hex(H), Upper(U), HexPrefix(Prefix)
157 Пустое тело функции.
```

<a id="sym-1933463"></a>

## llvm::format_hex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 166 · function

```
FormattedNumber llvm::format_hex(uint64_t N,unsigned Width,bool Upper=false)
```

AST · строки 166–170

```
168 Вызывает assert(Width <= 18 && "hex width must be <= 18")
169 Возвращает FormattedNumber(N, 0, Width, true, Upper, true)
```

<a id="sym-1933464"></a>

## llvm::format_hex_no_prefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 179 · function

```
FormattedNumber llvm::format_hex_no_prefix(uint64_t N,unsigned Width,bool Upper=false)
```

AST · строки 179–183

```
181 Вызывает assert(Width <= 18 && "hex width must be <= 18")
182 Возвращает FormattedNumber(N, 0, Width, true, Upper, false)
```

<a id="sym-1933465"></a>

## llvm::format_decimal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Format.h, строка 191 · function

```
FormattedNumber llvm::format_decimal(int64_t N,unsigned Width)
```

Возвращает результат FormattedNumber с аргументами 0, N, Width, false, false, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–193

```
192 Возвращает FormattedNumber(0, N, Width, false, false, false)
```

<a id="sym-1933466"></a>

## llvm::formatted_raw_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 44 · prototype

```
void llvm::formatted_raw_ostream::write_impl(const char * Ptr,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933467"></a>

## llvm::formatted_raw_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 48 · function

```
uint64_t llvm::formatted_raw_ostream::current_pos() const
```

Возвращает результат TheStream->tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–53

```
52 Возвращает TheStream->tell()
```

<a id="sym-1933468"></a>

## llvm::formatted_raw_ostream::ComputePosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 58 · prototype

```
void llvm::formatted_raw_ostream::ComputePosition(const char * Ptr,size_t size)
```

Комментарий исходника

```
ComputePosition - Examine the given output buffer and figure out the new
position after output.
```

<a id="sym-1933469"></a>

## llvm::formatted_raw_ostream::setStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 60 · function

```
void llvm::formatted_raw_ostream::setStream(raw_ostream & Stream)
```

AST · строки 60–76

```
61 Вызывает releaseStream()
63 Записывает в TheStream значение &Stream
69 Если (size_t BufferSize = TheStream->GetBufferSize())
70   Вызывает SetBufferSize(BufferSize)
71 Иначе
72   Вызывает SetUnbuffered()
73 Вызывает TheStream->SetUnbuffered()
75 Записывает в Scanned значение nullptr
```

<a id="sym-1933470"></a>

## llvm::formatted_raw_ostream::formatted_raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 89 · function

```
llvm::formatted_raw_ostream::formatted_raw_ostream(raw_ostream & Stream)
```

AST · строки 89–92

```
90 Инициализирует — : TheStream(nullptr), Position(0, 0)
91 Вызывает setStream(Stream)
```

<a id="sym-1933471"></a>

## llvm::formatted_raw_ostream::formatted_raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 93 · function

```
llvm::formatted_raw_ostream::formatted_raw_ostream()
```

AST · строки 93–95

```
93 Инициализирует — : TheStream(nullptr), Position(0, 0)
94 Записывает в Scanned значение nullptr
```

<a id="sym-1933472"></a>

## llvm::formatted_raw_ostream::~formatted_raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 97 · function

```
llvm::formatted_raw_ostream::~formatted_raw_ostream()
```

AST · строки 97–100

```
98 Вызывает flush()
99 Вызывает releaseStream()
```

<a id="sym-1933473"></a>

## llvm::formatted_raw_ostream::PadToColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 107 · prototype

```
formatted_raw_ostream & llvm::formatted_raw_ostream::PadToColumn(unsigned NewCol)
```

Комментарий исходника

```
PadToColumn - Align the output to some column number.  If the current
column is already equal to or more than NewCol, PadToColumn inserts one
space.

\param NewCol - The column to move to.
```

<a id="sym-1933474"></a>

## llvm::formatted_raw_ostream::getColumn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 110 · function

```
unsigned llvm::formatted_raw_ostream::getColumn()
```

AST · строки 110–110

```
110 Возвращает Position.first
```

<a id="sym-1933475"></a>

## llvm::formatted_raw_ostream::getLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 113 · function

```
unsigned llvm::formatted_raw_ostream::getLine()
```

AST · строки 113–113

```
113 Возвращает Position.second
```

<a id="sym-1933476"></a>

## llvm::formatted_raw_ostream::resetColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 115 · function

```
raw_ostream & llvm::formatted_raw_ostream::resetColor()
```

Границы Ctags · строки 115–118

```
116 Вызывает TheStream->resetColor()
117 Возвращает *this
```

<a id="sym-1933477"></a>

## llvm::formatted_raw_ostream::reverseColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 120 · function

```
raw_ostream & llvm::formatted_raw_ostream::reverseColor()
```

Границы Ctags · строки 120–123

```
121 Вызывает TheStream->reverseColor()
122 Возвращает *this
```

<a id="sym-1933478"></a>

## llvm::formatted_raw_ostream::changeColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 125 · function

```
raw_ostream & llvm::formatted_raw_ostream::changeColor(enum Colors Color,bool Bold,bool BG)
```

Границы Ctags · строки 125–128

```
126 Вызывает TheStream->changeColor(Color, Bold, BG)
127 Возвращает *this
```

<a id="sym-1933479"></a>

## llvm::formatted_raw_ostream::is_displayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 130 · function

```
bool llvm::formatted_raw_ostream::is_displayed() const
```

Возвращает результат TheStream->is_displayed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает TheStream->is_displayed()
```

<a id="sym-1933480"></a>

## llvm::formatted_raw_ostream::releaseStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 135 · function

```
void llvm::formatted_raw_ostream::releaseStream()
```

AST · строки 135–144

```
138 Если (!TheStream)
139   Завершает вызов без значения
140 Если (size_t BufferSize = GetBufferSize())
141   Вызывает TheStream->SetBufferSize(BufferSize)
142 Иначе
143   Вызывает TheStream->SetUnbuffered()
```

<a id="sym-1933481"></a>

## llvm::fouts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 149 · prototype

```
formatted_raw_ostream & llvm::fouts()
```

Комментарий исходника

```
fouts() - This returns a reference to a formatted_raw_ostream for
standard output.  Use it like: fouts() << "foo" << "bar";
```

<a id="sym-1933482"></a>

## llvm::ferrs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 153 · prototype

```
formatted_raw_ostream & llvm::ferrs()
```

Комментарий исходника

```
ferrs() - This returns a reference to a formatted_raw_ostream for
standard error.  Use it like: ferrs() << "foo" << "bar";
```

<a id="sym-1933483"></a>

## llvm::fdbgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/FormattedStream.h, строка 157 · prototype

```
formatted_raw_ostream & llvm::fdbgs()
```

Комментарий исходника

```
fdbgs() - This returns a reference to a formatted_raw_ostream for
debug output.  Use it like: fdbgs() << "foo" << "bar";
```

<a id="sym-1933484"></a>

## llvm::GCOVOptions::GCOVOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 38 · function

```
llvm::GCOVOptions::GCOVOptions(bool A,bool B,bool C,bool F,bool P,bool U,bool L,bool N)
```

AST · строки 38–40

```
39 Инициализирует — : AllBlocks(A), BranchInfo(B), BranchCount(C), FuncCoverage(F), PreservePaths(P), UncondBranch(U), LongFileNames(L), NoOutput(N)
40 Пустое тело функции.
```

<a id="sym-1933485"></a>

## llvm::GCOVBuffer::GCOVBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 56 · function

```
llvm::GCOVBuffer::GCOVBuffer(MemoryBuffer * B)
```

AST · строки 56–56

```
56 Инициализирует — : Buffer(B), Cursor(0)
56 Пустое тело функции.
```

<a id="sym-1933486"></a>

## llvm::GCOVBuffer::readGCNOFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 59 · function

```
bool llvm::GCOVBuffer::readGCNOFormat()
```

AST · строки 59–67

```
60 Объявляет — StringRef File = Buffer->getBuffer().slice(0, 4);
61 Если (File != "oncg")
62   Операция — errs() << "Unexpected file type: " << File << ".\n"
63   Возвращает false
65 Записывает в Cursor значение 4
66 Возвращает true
```

<a id="sym-1933487"></a>

## llvm::GCOVBuffer::readGCDAFormat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 70 · function

```
bool llvm::GCOVBuffer::readGCDAFormat()
```

AST · строки 70–78

```
71 Объявляет — StringRef File = Buffer->getBuffer().slice(0, 4);
72 Если (File != "adcg")
73   Операция — errs() << "Unexpected file type: " << File << ".\n"
74   Возвращает false
76 Записывает в Cursor значение 4
77 Возвращает true
```

<a id="sym-1933488"></a>

## llvm::GCOVBuffer::readGCOVVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 81 · function

```
bool llvm::GCOVBuffer::readGCOVVersion(GCOV::GCOVVersion & Version)
```

AST · строки 81–95

```
82 Объявляет — StringRef VersionStr = Buffer->getBuffer().slice(Cursor, Cursor + 4);
83 Если (VersionStr == "*204")
84   Обновляет Cursor операцией += с 4
85   Записывает в Version значение GCOV::V402
86   Возвращает true
88 Если (VersionStr == "*404")
89   Обновляет Cursor операцией += с 4
90   Записывает в Version значение GCOV::V404
91   Возвращает true
93 Операция — errs() << "Unexpected version: " << VersionStr << ".\n"
94 Возвращает false
```

<a id="sym-1933489"></a>

## llvm::GCOVBuffer::readFunctionTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 99 · function

```
bool llvm::GCOVBuffer::readFunctionTag()
```

AST · строки 99–107

```
100 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
101 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\0' || Tag[3] != '\1')
103   Возвращает false
105 Обновляет Cursor операцией += с 4
106 Возвращает true
```

<a id="sym-1933490"></a>

## llvm::GCOVBuffer::readBlockTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 111 · function

```
bool llvm::GCOVBuffer::readBlockTag()
```

AST · строки 111–119

```
112 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
113 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\x41' || Tag[3] != '\x01')
115   Возвращает false
117 Обновляет Cursor операцией += с 4
118 Возвращает true
```

<a id="sym-1933491"></a>

## llvm::GCOVBuffer::readEdgeTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 123 · function

```
bool llvm::GCOVBuffer::readEdgeTag()
```

AST · строки 123–131

```
124 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
125 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\x43' || Tag[3] != '\x01')
127   Возвращает false
129 Обновляет Cursor операцией += с 4
130 Возвращает true
```

<a id="sym-1933492"></a>

## llvm::GCOVBuffer::readLineTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 135 · function

```
bool llvm::GCOVBuffer::readLineTag()
```

AST · строки 135–143

```
136 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
137 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\x45' || Tag[3] != '\x01')
139   Возвращает false
141 Обновляет Cursor операцией += с 4
142 Возвращает true
```

<a id="sym-1933493"></a>

## llvm::GCOVBuffer::readArcTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 147 · function

```
bool llvm::GCOVBuffer::readArcTag()
```

AST · строки 147–155

```
148 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
149 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\xa1' || Tag[3] != '\1')
151   Возвращает false
153 Обновляет Cursor операцией += с 4
154 Возвращает true
```

<a id="sym-1933494"></a>

## llvm::GCOVBuffer::readObjectTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 159 · function

```
bool llvm::GCOVBuffer::readObjectTag()
```

AST · строки 159–167

```
160 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
161 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\0' || Tag[3] != '\xa1')
163   Возвращает false
165 Обновляет Cursor операцией += с 4
166 Возвращает true
```

<a id="sym-1933495"></a>

## llvm::GCOVBuffer::readProgramTag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 171 · function

```
bool llvm::GCOVBuffer::readProgramTag()
```

AST · строки 171–179

```
172 Объявляет — StringRef Tag = Buffer->getBuffer().slice(Cursor, Cursor + 4);
173 Если (Tag.empty() || Tag[0] != '\0' || Tag[1] != '\0' || Tag[2] != '\0' || Tag[3] != '\xa3')
175   Возвращает false
177 Обновляет Cursor операцией += с 4
178 Возвращает true
```

<a id="sym-1933496"></a>

## llvm::GCOVBuffer::readInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 181 · function

```
bool llvm::GCOVBuffer::readInt(uint32_t & Val)
```

AST · строки 181–190

```
182 Если (Buffer->getBuffer().size() < Cursor + 4)
183   Операция — errs() << "Unexpected end of memory buffer: " << Cursor + 4 << ".\n"
184   Возвращает false
186 Объявляет — StringRef Str = Buffer->getBuffer().slice(Cursor, Cursor + 4);
187 Обновляет Cursor операцией += с 4
188 Записывает в Val значение *(const uint32_t *)(Str.data())
189 Возвращает true
```

<a id="sym-1933497"></a>

## llvm::GCOVBuffer::readInt64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 192 · function

```
bool llvm::GCOVBuffer::readInt64(uint64_t & Val)
```

AST · строки 192–198

```
193 Объявляет — uint32_t Lo, Hi;
194 Если (!readInt(Lo) || !readInt(Hi))
195   Возвращает false
196 Записывает в Val значение ((uint64_t)Hi << 32) | Lo
197 Возвращает true
```

<a id="sym-1933498"></a>

## llvm::GCOVBuffer::readString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 200 · function

```
bool llvm::GCOVBuffer::readString(StringRef & Str)
```

AST · строки 200–215

```
201 Объявляет — uint32_t Len = 0;
204 Цикл с условием — while (Len == 0)
205   Если (!readInt(Len))
206     Возвращает false
207 Обновляет Len операцией *= с 4
208 Если (Buffer->getBuffer().size() < Cursor + Len)
209   Операция — errs() << "Unexpected end of memory buffer: " << Cursor + Len << ".\n"
210   Возвращает false
212 Записывает в Str значение Buffer->getBuffer().slice(Cursor, Cursor + Len).split('\0').first
213 Обновляет Cursor операцией += с Len
214 Возвращает true
```

<a id="sym-1933499"></a>

## llvm::GCOVBuffer::getCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 217 · function

```
uint64_t llvm::GCOVBuffer::getCursor() const
```

AST · строки 217–217

```
217 Возвращает Cursor
```

<a id="sym-1933500"></a>

## llvm::GCOVBuffer::advanceCursor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 218 · function

```
void llvm::GCOVBuffer::advanceCursor(uint32_t n)
```

AST · строки 218–218

```
218 Обновляет Cursor операцией += с n * 4
```

<a id="sym-1933501"></a>

## llvm::GCOVFile::GCOVFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 229 · function

```
llvm::GCOVFile::GCOVFile()
```

AST · строки 229–231

```
230 Инициализирует — : GCNOInitialized(false), Checksum(0), Functions(), RunCount(0), ProgramCount(0)
231 Пустое тело функции.
```

<a id="sym-1933502"></a>

## llvm::GCOVFile::readGCNO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 232 · prototype

```
bool llvm::GCOVFile::readGCNO(GCOVBuffer & Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933503"></a>

## llvm::GCOVFile::readGCDA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 233 · prototype

```
bool llvm::GCOVFile::readGCDA(GCOVBuffer & Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933504"></a>

## llvm::GCOVFile::getChecksum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 234 · function

```
uint32_t llvm::GCOVFile::getChecksum() const
```

AST · строки 234–234

```
234 Возвращает Checksum
```

<a id="sym-1933505"></a>

## llvm::GCOVFile::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 235 · prototype

```
void llvm::GCOVFile::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933506"></a>

## llvm::GCOVFile::collectLineCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 236 · prototype

```
void llvm::GCOVFile::collectLineCounts(FileInfo & FI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933507"></a>

## llvm::GCOVEdge::GCOVEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 249 · function

```
llvm::GCOVEdge::GCOVEdge(GCOVBlock & S,GCOVBlock & D)
```

AST · строки 249–249

```
249 Инициализирует — : Src(S), Dst(D), Count(0)
249 Пустое тело функции.
```

<a id="sym-1933508"></a>

## llvm::GCOVFunction::GCOVFunction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 262 · function

```
llvm::GCOVFunction::GCOVFunction(GCOVFile & P)
```

AST · строки 262–262

```
262 Инициализирует — : Parent(P), Ident(0), LineNumber(0)
262 Пустое тело функции.
```

<a id="sym-1933509"></a>

## llvm::GCOVFunction::readGCNO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 263 · prototype

```
bool llvm::GCOVFunction::readGCNO(GCOVBuffer & Buffer,GCOV::GCOVVersion Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933510"></a>

## llvm::GCOVFunction::readGCDA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 264 · prototype

```
bool llvm::GCOVFunction::readGCDA(GCOVBuffer & Buffer,GCOV::GCOVVersion Version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933511"></a>

## llvm::GCOVFunction::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 265 · function

```
StringRef llvm::GCOVFunction::getName() const
```

AST · строки 265–265

```
265 Возвращает Name
```

<a id="sym-1933512"></a>

## llvm::GCOVFunction::getFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 266 · function

```
StringRef llvm::GCOVFunction::getFilename() const
```

AST · строки 266–266

```
266 Возвращает Filename
```

<a id="sym-1933513"></a>

## llvm::GCOVFunction::getNumBlocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 267 · function

```
size_t llvm::GCOVFunction::getNumBlocks() const
```

Возвращает результат Blocks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает Blocks.size()
```

<a id="sym-1933514"></a>

## llvm::GCOVFunction::getEntryCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 268 · prototype

```
uint64_t llvm::GCOVFunction::getEntryCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933515"></a>

## llvm::GCOVFunction::getExitCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 269 · prototype

```
uint64_t llvm::GCOVFunction::getExitCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933516"></a>

## llvm::GCOVFunction::block_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 271 · function

```
BlockIterator llvm::GCOVFunction::block_begin() const
```

Возвращает результат Blocks.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает Blocks.begin()
```

<a id="sym-1933517"></a>

## llvm::GCOVFunction::block_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 272 · function

```
BlockIterator llvm::GCOVFunction::block_end() const
```

Возвращает результат Blocks.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает Blocks.end()
```

<a id="sym-1933518"></a>

## llvm::GCOVFunction::blocks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 273 · function

```
iterator_range<BlockIterator> llvm::GCOVFunction::blocks() const
```

AST · строки 273–275

```
274 Возвращает make_range(block_begin(), block_end())
```

<a id="sym-1933519"></a>

## llvm::GCOVFunction::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 277 · prototype

```
void llvm::GCOVFunction::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933520"></a>

## llvm::GCOVFunction::collectLineCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 278 · prototype

```
void llvm::GCOVFunction::collectLineCounts(FileInfo & FI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933521"></a>

## llvm::GCOVBlock::EdgeWeight::EdgeWeight

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 294 · function

```
llvm::GCOVBlock::EdgeWeight::EdgeWeight(GCOVBlock * D)
```

AST · строки 294–294

```
294 Инициализирует — : Dst(D), Count(0)
294 Пустое тело функции.
```

<a id="sym-1933522"></a>

## llvm::GCOVBlock::SortDstEdgesFunctor::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 301 · function

```
bool llvm::GCOVBlock::SortDstEdgesFunctor::operator ()(const GCOVEdge * E1,const GCOVEdge * E2)
```

Результат определяет оператор < для левого операнда E1->Dst.Number и правого операнда E2->Dst.Number.

AST · строки 301–303

```
302 Возвращает E1->Dst.Number < E2->Dst.Number
```

<a id="sym-1933523"></a>

## llvm::GCOVBlock::GCOVBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 309 · function

```
llvm::GCOVBlock::GCOVBlock(GCOVFunction & P,uint32_t N)
```

AST · строки 309–311

```
310 Инициализирует — : Parent(P), Number(N), Counter(0), DstEdgesAreSorted(true), SrcEdges(), DstEdges(), Lines()
311 Пустое тело функции.
```

<a id="sym-1933524"></a>

## llvm::GCOVBlock::~GCOVBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 312 · prototype

```
llvm::GCOVBlock::~GCOVBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933525"></a>

## llvm::GCOVBlock::getParent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 313 · function

```
const GCOVFunction & llvm::GCOVBlock::getParent() const
```

Границы Ctags · строки 313–313

```
313 Возвращает Parent
```

<a id="sym-1933526"></a>

## llvm::GCOVBlock::addLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 314 · function

```
void llvm::GCOVBlock::addLine(uint32_t N)
```

Передаёт управление Lines.push_back с аргументами N. Сам вызов записан как отдельная инструкция.

AST · строки 314–314

```
314 Вызывает Lines.push_back(N)
```

<a id="sym-1933527"></a>

## llvm::GCOVBlock::getLastLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 315 · function

```
uint32_t llvm::GCOVBlock::getLastLine() const
```

Возвращает результат Lines.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает Lines.back()
```

<a id="sym-1933528"></a>

## llvm::GCOVBlock::addCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 316 · prototype

```
void llvm::GCOVBlock::addCount(size_t DstEdgeNo,uint64_t N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933529"></a>

## llvm::GCOVBlock::getCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 317 · function

```
uint64_t llvm::GCOVBlock::getCount() const
```

AST · строки 317–317

```
317 Возвращает Counter
```

<a id="sym-1933530"></a>

## llvm::GCOVBlock::addSrcEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 319 · function

```
void llvm::GCOVBlock::addSrcEdge(GCOVEdge * Edge)
```

AST · строки 319–322

```
320 Вызывает assert(&Edge->Dst == this)
321 Вызывает SrcEdges.push_back(Edge)
```

<a id="sym-1933531"></a>

## llvm::GCOVBlock::addDstEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 323 · function

```
void llvm::GCOVBlock::addDstEdge(GCOVEdge * Edge)
```

AST · строки 323–329

```
324 Вызывает assert(&Edge->Src == this)
326 Если (DstEdges.size() && DstEdges.back()->Dst.Number > Edge->Dst.Number)
327   Записывает в DstEdgesAreSorted значение false
328 Вызывает DstEdges.push_back(Edge)
```

<a id="sym-1933532"></a>

## llvm::GCOVBlock::getNumSrcEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 330 · function

```
size_t llvm::GCOVBlock::getNumSrcEdges() const
```

Возвращает результат SrcEdges.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает SrcEdges.size()
```

<a id="sym-1933533"></a>

## llvm::GCOVBlock::getNumDstEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 331 · function

```
size_t llvm::GCOVBlock::getNumDstEdges() const
```

Возвращает результат DstEdges.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает DstEdges.size()
```

<a id="sym-1933534"></a>

## llvm::GCOVBlock::sortDstEdges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 332 · prototype

```
void llvm::GCOVBlock::sortDstEdges()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933535"></a>

## llvm::GCOVBlock::src_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 334 · function

```
EdgeIterator llvm::GCOVBlock::src_begin() const
```

Возвращает результат SrcEdges.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает SrcEdges.begin()
```

<a id="sym-1933536"></a>

## llvm::GCOVBlock::src_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 335 · function

```
EdgeIterator llvm::GCOVBlock::src_end() const
```

Возвращает результат SrcEdges.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает SrcEdges.end()
```

<a id="sym-1933537"></a>

## llvm::GCOVBlock::srcs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 336 · function

```
iterator_range<EdgeIterator> llvm::GCOVBlock::srcs() const
```

AST · строки 336–338

```
337 Возвращает make_range(src_begin(), src_end())
```

<a id="sym-1933538"></a>

## llvm::GCOVBlock::dst_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 340 · function

```
EdgeIterator llvm::GCOVBlock::dst_begin() const
```

Возвращает результат DstEdges.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает DstEdges.begin()
```

<a id="sym-1933539"></a>

## llvm::GCOVBlock::dst_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 341 · function

```
EdgeIterator llvm::GCOVBlock::dst_end() const
```

Возвращает результат DstEdges.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает DstEdges.end()
```

<a id="sym-1933540"></a>

## llvm::GCOVBlock::dsts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 342 · function

```
iterator_range<EdgeIterator> llvm::GCOVBlock::dsts() const
```

AST · строки 342–344

```
343 Возвращает make_range(dst_begin(), dst_end())
```

<a id="sym-1933541"></a>

## llvm::GCOVBlock::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 346 · prototype

```
void llvm::GCOVBlock::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933542"></a>

## llvm::GCOVBlock::collectLineCounts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 347 · prototype

```
void llvm::GCOVBlock::collectLineCounts(FileInfo & FI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933543"></a>

## llvm::FileInfo::LineData::LineData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 371 · function

```
llvm::FileInfo::LineData::LineData()
```

AST · строки 371–371

```
371 Инициализирует — : LastLine(0)
371 Пустое тело функции.
```

<a id="sym-1933544"></a>

## llvm::FileInfo::GCOVCoverage::GCOVCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 378 · function

```
llvm::FileInfo::GCOVCoverage::GCOVCoverage(StringRef Name)
```

AST · строки 378–380

```
379 Инициализирует — : Name(Name), LogicalLines(0), LinesExec(0), Branches(0), BranchesExec(0), BranchesTaken(0)
380 Пустое тело функции.
```

<a id="sym-1933545"></a>

## llvm::FileInfo::FileInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 393 · function

```
llvm::FileInfo::FileInfo(const GCOVOptions & Options)
```

AST · строки 393–394

```
394 Инициализирует — : Options(Options), LineInfo(), RunCount(0), ProgramCount(0)
394 Пустое тело функции.
```

<a id="sym-1933546"></a>

## llvm::FileInfo::addBlockLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 396 · function

```
void llvm::FileInfo::addBlockLine(StringRef Filename,uint32_t Line,const GCOVBlock * Block)
```

AST · строки 396–400

```
397 Если (Line > LineInfo[Filename].LastLine)
398   Записывает в LineInfo[Filename].LastLine значение Line
399 Вызывает LineInfo[Filename].Blocks[Line - 1].push_back(Block)
```

<a id="sym-1933547"></a>

## llvm::FileInfo::addFunctionLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 401 · function

```
void llvm::FileInfo::addFunctionLine(StringRef Filename,uint32_t Line,const GCOVFunction * Function)
```

AST · строки 401–406

```
403 Если (Line > LineInfo[Filename].LastLine)
404   Записывает в LineInfo[Filename].LastLine значение Line
405 Вызывает LineInfo[Filename].Functions[Line - 1].push_back(Function)
```

<a id="sym-1933548"></a>

## llvm::FileInfo::setRunCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 407 · function

```
void llvm::FileInfo::setRunCount(uint32_t Runs)
```

Выполняет присваивание RunCount из Runs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–407

```
407 Записывает в RunCount значение Runs
```

<a id="sym-1933549"></a>

## llvm::FileInfo::setProgramCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 408 · function

```
void llvm::FileInfo::setProgramCount(uint32_t Programs)
```

Выполняет присваивание ProgramCount из Programs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–408

```
408 Записывает в ProgramCount значение Programs
```

<a id="sym-1933550"></a>

## llvm::FileInfo::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 409 · prototype

```
void llvm::FileInfo::print(raw_ostream & OS,StringRef MainFilename,StringRef GCNOFile,StringRef GCDAFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933551"></a>

## llvm::FileInfo::getCoveragePath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 413 · prototype

```
std::string llvm::FileInfo::getCoveragePath(StringRef Filename,StringRef MainFilename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933552"></a>

## llvm::FileInfo::openCoveragePath

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 414 · prototype

```
std::unique_ptr<raw_ostream> llvm::FileInfo::openCoveragePath(StringRef CoveragePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933553"></a>

## llvm::FileInfo::printFunctionSummary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 415 · prototype

```
void llvm::FileInfo::printFunctionSummary(raw_ostream & OS,const FunctionVector & Funcs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933554"></a>

## llvm::FileInfo::printBlockInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 416 · prototype

```
void llvm::FileInfo::printBlockInfo(raw_ostream & OS,const GCOVBlock & Block,uint32_t LineIndex,uint32_t & BlockNo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933555"></a>

## llvm::FileInfo::printBranchInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 418 · prototype

```
void llvm::FileInfo::printBranchInfo(raw_ostream & OS,const GCOVBlock & Block,GCOVCoverage & Coverage,uint32_t & EdgeNo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933556"></a>

## llvm::FileInfo::printUncondBranchInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 420 · prototype

```
void llvm::FileInfo::printUncondBranchInfo(raw_ostream & OS,uint32_t & EdgeNo,uint64_t Count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933557"></a>

## llvm::FileInfo::printCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 423 · prototype

```
void llvm::FileInfo::printCoverage(raw_ostream & OS,const GCOVCoverage & Coverage) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933558"></a>

## llvm::FileInfo::printFuncCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 424 · prototype

```
void llvm::FileInfo::printFuncCoverage(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933559"></a>

## llvm::FileInfo::printFileCoverage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GCOV.h, строка 425 · prototype

```
void llvm::FileInfo::printFileCoverage(raw_ostream & OS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933560"></a>

## llvm::DominatorBase::DominatorBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 39 · function

```
llvm::DominatorBase::DominatorBase(bool isPostDom)
```

AST · строки 39–40

```
40 Инициализирует — : Roots(), IsPostDominators(isPostDom)
40 Пустое тело функции.
```

<a id="sym-1933561"></a>

## llvm::DominatorBase::DominatorBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 41 · function

```
llvm::DominatorBase::DominatorBase(DominatorBase && Arg)
```

AST · строки 41–45

```
42 Инициализирует — : Roots(std::move(Arg.Roots)), IsPostDominators(std::move(Arg.IsPostDominators))
44 Вызывает Arg.Roots.clear()
```

<a id="sym-1933562"></a>

## llvm::DominatorBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 46 · function

```
DominatorBase & llvm::DominatorBase::operator =(DominatorBase && RHS)
```

Границы Ctags · строки 46–51

```
47 Записывает в Roots значение std::move(RHS.Roots)
48 Записывает в IsPostDominators значение std::move(RHS.IsPostDominators)
49 Вызывает RHS.Roots.clear()
50 Возвращает *this
```

<a id="sym-1933563"></a>

## llvm::DominatorBase::getRoots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 58 · function

```
const std::vector<NodeT * > & llvm::DominatorBase::getRoots() const
```

Границы Ctags · строки 58–58

```
58 Возвращает Roots
```

<a id="sym-1933564"></a>

## llvm::DominatorBase::isPostDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 62 · function

```
bool llvm::DominatorBase::isPostDominator() const
```

AST · строки 62–62

```
62 Возвращает IsPostDominators
```

<a id="sym-1933565"></a>

## llvm::DomTreeNodeBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 83 · function

```
iterator llvm::DomTreeNodeBase::begin()
```

Возвращает результат Children.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает Children.begin()
```

<a id="sym-1933566"></a>

## llvm::DomTreeNodeBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 84 · function

```
iterator llvm::DomTreeNodeBase::end()
```

Возвращает результат Children.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает Children.end()
```

<a id="sym-1933567"></a>

## llvm::DomTreeNodeBase::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 85 · function

```
const_iterator llvm::DomTreeNodeBase::begin() const
```

Возвращает результат Children.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает Children.begin()
```

<a id="sym-1933568"></a>

## llvm::DomTreeNodeBase::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 86 · function

```
const_iterator llvm::DomTreeNodeBase::end() const
```

Возвращает результат Children.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает Children.end()
```

<a id="sym-1933569"></a>

## llvm::DomTreeNodeBase::getBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 88 · function

```
NodeT * llvm::DomTreeNodeBase::getBlock() const
```

AST · строки 88–88

```
88 Возвращает TheBB
```

<a id="sym-1933570"></a>

## llvm::DomTreeNodeBase::getIDom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 89 · function

```
DomTreeNodeBase<NodeT> * llvm::DomTreeNodeBase::getIDom() const
```

AST · строки 89–89

```
89 Возвращает IDom
```

<a id="sym-1933571"></a>

## llvm::DomTreeNodeBase::getChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 90 · function

```
const std::vector<DomTreeNodeBase<NodeT> * > & llvm::DomTreeNodeBase::getChildren() const
```

Границы Ctags · строки 90–92

```
91 Возвращает Children
```

<a id="sym-1933572"></a>

## llvm::DomTreeNodeBase::DomTreeNodeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 94 · function

```
llvm::DomTreeNodeBase::DomTreeNodeBase(NodeT * BB,DomTreeNodeBase<NodeT> * iDom)
```

AST · строки 94–95

```
95 Инициализирует — : TheBB(BB), IDom(iDom), DFSNumIn(-1), DFSNumOut(-1)
95 Пустое тело функции.
```

<a id="sym-1933573"></a>

## llvm::DomTreeNodeBase::addChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 98 · function

```
std::unique_ptr<DomTreeNodeBase<NodeT>> llvm::DomTreeNodeBase::addChild(std::unique_ptr<DomTreeNodeBase<NodeT>> C)
```

AST · строки 98–101

```
99 Вызывает Children.push_back(C.get())
100 Возвращает C
```

<a id="sym-1933574"></a>

## llvm::DomTreeNodeBase::getNumChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 103 · function

```
size_t llvm::DomTreeNodeBase::getNumChildren() const
```

Возвращает результат Children.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает Children.size()
```

<a id="sym-1933575"></a>

## llvm::DomTreeNodeBase::clearAllChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 105 · function

```
void llvm::DomTreeNodeBase::clearAllChildren()
```

Передаёт управление Children.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает Children.clear()
```

<a id="sym-1933576"></a>

## llvm::DomTreeNodeBase::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 107 · function

```
bool llvm::DomTreeNodeBase::compare(const DomTreeNodeBase<NodeT> * Other) const
```

AST · строки 107–123

```
108 Если (getNumChildren() != Other->getNumChildren())
109   Возвращает true
111 Объявляет — SmallPtrSet<const NodeT *, 4> OtherChildren;
112 Цикл — for (const_iterator I = Other->begin(), E = Other->end(); I != E; ++I)
113   Объявляет — const NodeT *Nd = (*I)->getBlock();
114   Вызывает OtherChildren.insert(Nd)
117 Цикл — for (const_iterator I = begin(), E = end(); I != E; ++I)
118   Объявляет — const NodeT *N = (*I)->getBlock();
119   Если (OtherChildren.count(N) == 0)
120     Возвращает true
122 Возвращает false
```

<a id="sym-1933577"></a>

## llvm::DomTreeNodeBase::setIDom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 125 · function

```
void llvm::DomTreeNodeBase::setIDom(DomTreeNodeBase<NodeT> * NewIDom)
```

AST · строки 125–139

```
126 Вызывает assert(IDom && "No immediate dominator?")
127 Если (IDom != NewIDom)
128   Объявляет — typename std::vector<DomTreeNodeBase<NodeT> *>::iterator I = std::find(IDom->Children.begin(), IDom->Children.end(), this);
130   Вызывает assert(I != IDom->Children.end() && "Not in immediate dominator children set!")
133   Вызывает IDom->Children.erase(I)
136   Записывает в IDom значение NewIDom
137   Вызывает IDom->Children.push_back(this)
```

<a id="sym-1933578"></a>

## llvm::DomTreeNodeBase::getDFSNumIn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 143 · function

```
unsigned llvm::DomTreeNodeBase::getDFSNumIn() const
```

AST · строки 143–143

```
143 Возвращает DFSNumIn
```

<a id="sym-1933579"></a>

## llvm::DomTreeNodeBase::getDFSNumOut

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 144 · function

```
unsigned llvm::DomTreeNodeBase::getDFSNumOut() const
```

AST · строки 144–144

```
144 Возвращает DFSNumOut
```

<a id="sym-1933580"></a>

## llvm::DomTreeNodeBase::DominatedBy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 149 · function

```
bool llvm::DomTreeNodeBase::DominatedBy(const DomTreeNodeBase<NodeT> * other) const
```

AST · строки 149–152

```
150 Возвращает this->DFSNumIn >= other->DFSNumIn && this->DFSNumOut <= other->DFSNumOut
```

<a id="sym-1933581"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 156 · function

```
raw_ostream & llvm::operator <<(raw_ostream & o,const DomTreeNodeBase<NodeT> * Node)
```

Границы Ctags · строки 156–165

```
157 Если (Node->getBlock())
158   Вызывает Node->getBlock()->printAsOperand(o, false)
159 Иначе
160   Операция — o << " <<exit node>>"
162 Операция — o << " {" << Node->getDFSNumIn() << "," << Node->getDFSNumOut() << "}"
164 Возвращает o << "\n"
```

<a id="sym-1933582"></a>

## llvm::PrintDomTree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 168 · function

```
void llvm::PrintDomTree(const DomTreeNodeBase<NodeT> * N,raw_ostream & o,unsigned Lev)
```

AST · строки 168–175

```
170 Операция — o.indent(2 * Lev) << "[" << Lev << "] " << N
171 Цикл — for (typename DomTreeNodeBase<NodeT>::const_iterator I = N->begin(), E = N->end(); I != E; ++I)
174   Вызывает PrintDomTree<NodeT>(*I, o, Lev + 1)
```

<a id="sym-1933583"></a>

## llvm::Calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 179 · prototype

```
void llvm::Calculate(DominatorTreeBase<typename GraphTraits<N>::NodeType> & DT,FuncT & F)
```

Комментарий исходника

```
The calculate routine is provided in a separate header but referenced here.
```

<a id="sym-1933584"></a>

## llvm::DominatorTreeBase::DominatorTreeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 187 · prototype

```
llvm::DominatorTreeBase::DominatorTreeBase(const DominatorTreeBase &)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933585"></a>

## llvm::DominatorTreeBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 188 · prototype

```
DominatorTreeBase & llvm::DominatorTreeBase::operator =(const DominatorTreeBase &)
```

Явное объявление · строки 188–188

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933586"></a>

## llvm::DominatorTreeBase::dominatedBySlowTreeWalk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 190 · function

```
bool llvm::DominatorTreeBase::dominatedBySlowTreeWalk(const DomTreeNodeBase<NodeT> * A,const DomTreeNodeBase<NodeT> * B) const
```

AST · строки 190–200

```
192 Вызывает assert(A != B)
193 Вызывает assert(isReachableFromEntry(B))
194 Вызывает assert(isReachableFromEntry(A))
196 Объявляет — const DomTreeNodeBase<NodeT> *IDom;
197 Цикл с условием — while ((IDom = B->getIDom()) != nullptr && IDom != A && IDom != B)
198   Записывает в B значение IDom
199 Возвращает IDom != nullptr
```

<a id="sym-1933587"></a>

## llvm::DominatorTreeBase::wipe

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 206 · function

```
void llvm::DominatorTreeBase::wipe()
```

AST · строки 206–212

```
207 Вызывает DomTreeNodes.clear()
208 Вызывает IDoms.clear()
209 Вызывает Vertex.clear()
210 Вызывает Info.clear()
211 Записывает в RootNode значение nullptr
```

<a id="sym-1933588"></a>

## llvm::DominatorTreeBase::InfoRec::InfoRec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 229 · function

```
llvm::DominatorTreeBase::InfoRec::InfoRec()
```

AST · строки 229–229

```
229 Инициализирует — : DFSNum(0), Parent(0), Semi(0), Label(nullptr)
229 Пустое тело функции.
```

<a id="sym-1933589"></a>

## llvm::DominatorTreeBase::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 240 · function

```
void llvm::DominatorTreeBase::reset()
```

AST · строки 240–248

```
241 Вызывает DomTreeNodes.clear()
242 Вызывает IDoms.clear()
243 Вызывает this->Roots.clear()
244 Вызывает Vertex.clear()
245 Записывает в RootNode значение nullptr
246 Записывает в DFSInfoValid значение false
247 Записывает в SlowQueries значение 0
```

<a id="sym-1933590"></a>

## llvm::DominatorTreeBase::Split

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 253 · function

```
void llvm::DominatorTreeBase::Split(DominatorTreeBase<typename GraphT::NodeType> & DT,typename GraphT::NodeType * NewBB)
```

AST · строки 253–313

```
255 Вызывает assert(std::distance(GraphT::child_begin(NewBB), GraphT::child_end(NewBB)) == 1 && "NewBB should have a single successor!")
258 Объявляет — typename GraphT::NodeType *NewBBSucc = *GraphT::child_begin(NewBB);
260 Объявляет — std::vector<typename GraphT::NodeType *> PredBlocks;
261 Операция — typedef GraphTraits<Inverse<N>> InvTraits;
262 Цикл — for (typename InvTraits::ChildIteratorType PI = InvTraits::child_begin(NewBB), PE = InvTraits::child_end(NewBB); PI != PE; ++PI)
266   Вызывает PredBlocks.push_back(*PI)
268 Вызывает assert(!PredBlocks.empty() && "No predblocks?")
270 Объявляет — bool NewBBDominatesNewBBSucc = true;
271 Цикл — for (typename InvTraits::ChildIteratorType PI = InvTraits::child_begin(NewBBSucc), E = InvTraits::child_end(NewBBSucc); PI != E; ++PI)
275   Объявляет — typename InvTraits::NodeType *ND = *PI;
276   Если (ND != NewBB && !DT.dominates(NewBBSucc, ND) && DT.isReachableFromEntry(ND))
278     Записывает в NewBBDominatesNewBBSucc значение false
279     Выходит из ближайшего цикла или switch — break;
285 Объявляет — NodeT *NewBBIDom = nullptr;
286 Объявляет — unsigned i = 0;
287 Цикл — for (i = 0; i < PredBlocks.size(); ++i)
288   Если (DT.isReachableFromEntry(PredBlocks[i]))
289     Записывает в NewBBIDom значение PredBlocks[i]
290     Выходит из ближайшего цикла или switch — break;
296 Если (!NewBBIDom)
297   Завершает вызов без значения
299 Цикл — for (i = i + 1; i < PredBlocks.size(); ++i)
300   Если (DT.isReachableFromEntry(PredBlocks[i]))
301     Записывает в NewBBIDom значение DT.findNearestCommonDominator(NewBBIDom, PredBlocks[i])
305 Объявляет — DomTreeNodeBase<NodeT> *NewBBNode = DT.addNewBlock(NewBB, NewBBIDom);
309 Если (NewBBDominatesNewBBSucc)
310   Объявляет — DomTreeNodeBase<NodeT> *NewBBSuccNode = DT.getNode(NewBBSucc);
311   Вызывает DT.changeImmediateDominator(NewBBSuccNode, NewBBNode)
```

<a id="sym-1933591"></a>

## llvm::DominatorTreeBase::DominatorTreeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 316 · function

```
llvm::DominatorTreeBase::DominatorTreeBase(bool isPostDom)
```

AST · строки 316–317

```
317 Инициализирует — : DominatorBase<NodeT>(isPostDom), DFSInfoValid(false), SlowQueries(0)
317 Пустое тело функции.
```

<a id="sym-1933592"></a>

## llvm::DominatorTreeBase::DominatorTreeBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 319 · function

```
llvm::DominatorTreeBase::DominatorTreeBase(DominatorTreeBase && Arg)
```

AST · строки 319–328

```
320 Инициализирует — : DominatorBase<NodeT>( std::move(static_cast<DominatorBase<NodeT> &>(Arg))), DomTreeNodes(std::move(Arg.DomTreeNodes)), RootNode(std::move(Arg.RootNode)), DFSInfoValid(std::move(Arg.DFSInfoValid)), SlowQueries(std::move(Arg.SlowQueries)), IDoms(std::move(Arg.IDoms)), Vertex(std::move(Arg.Vertex)), Info(std::move(Arg.Info))
327 Вызывает Arg.wipe()
```

<a id="sym-1933593"></a>

## llvm::DominatorTreeBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 329 · function

```
DominatorTreeBase & llvm::DominatorTreeBase::operator =(DominatorTreeBase && RHS)
```

Границы Ctags · строки 329–341

```
330 Вызывает DominatorBase<NodeT>::operator=( std::move(static_cast<DominatorBase<NodeT> &>(RHS)))
332 Записывает в DomTreeNodes значение std::move(RHS.DomTreeNodes)
333 Записывает в RootNode значение std::move(RHS.RootNode)
334 Записывает в DFSInfoValid значение std::move(RHS.DFSInfoValid)
335 Записывает в SlowQueries значение std::move(RHS.SlowQueries)
336 Записывает в IDoms значение std::move(RHS.IDoms)
337 Записывает в Vertex значение std::move(RHS.Vertex)
338 Записывает в Info значение std::move(RHS.Info)
339 Вызывает RHS.wipe()
340 Возвращает *this
```

<a id="sym-1933594"></a>

## llvm::DominatorTreeBase::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 345 · function

```
bool llvm::DominatorTreeBase::compare(const DominatorTreeBase & Other) const
```

AST · строки 345–369

```
347 Объявляет — const DomTreeNodeMapType &OtherDomTreeNodes = Other.DomTreeNodes;
348 Если (DomTreeNodes.size() != OtherDomTreeNodes.size())
349   Возвращает true
351 Цикл — for (typename DomTreeNodeMapType::const_iterator I = this->DomTreeNodes.begin(), E = this->DomTreeNodes.end(); I != E; ++I)
355   Объявляет — NodeT *BB = I->first;
356   Объявляет — typename DomTreeNodeMapType::const_iterator OI = OtherDomTreeNodes.find(BB);
358   Если (OI == OtherDomTreeNodes.end())
359     Возвращает true
361   Объявляет — DomTreeNodeBase<NodeT> &MyNd = *I->second;
362   Объявляет — DomTreeNodeBase<NodeT> &OtherNd = *OI->second;
364   Если (MyNd.compare(&OtherNd))
365     Возвращает true
368 Возвращает false
```

<a id="sym-1933595"></a>

## llvm::DominatorTreeBase::releaseMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 371 · function

```
void llvm::DominatorTreeBase::releaseMemory()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–371

```
371 Вызывает reset()
```

<a id="sym-1933596"></a>

## llvm::DominatorTreeBase::getNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 376 · function

```
DomTreeNodeBase<NodeT> * llvm::DominatorTreeBase::getNode(NodeT * BB) const
```

AST · строки 376–381

```
377 Объявляет — auto I = DomTreeNodes.find(BB);
378 Если (I != DomTreeNodes.end())
379   Возвращает I->second.get()
380 Возвращает nullptr
```

<a id="sym-1933597"></a>

## llvm::DominatorTreeBase::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 383 · function

```
DomTreeNodeBase<NodeT> * llvm::DominatorTreeBase::operator [](NodeT * BB) const
```

Возвращает результат getNode с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает getNode(BB)
```

<a id="sym-1933598"></a>

## llvm::DominatorTreeBase::getRootNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 392 · function

```
DomTreeNodeBase<NodeT> * llvm::DominatorTreeBase::getRootNode()
```

AST · строки 392–392

```
392 Возвращает RootNode
```

<a id="sym-1933599"></a>

## llvm::DominatorTreeBase::getRootNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 393 · function

```
const DomTreeNodeBase<NodeT> * llvm::DominatorTreeBase::getRootNode() const
```

AST · строки 393–393

```
393 Возвращает RootNode
```

<a id="sym-1933600"></a>

## llvm::DominatorTreeBase::getDescendants

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 396 · function

```
void llvm::DominatorTreeBase::getDescendants(NodeT * R,SmallVectorImpl<NodeT * > & Result) const
```

AST · строки 396–409

```
397 Вызывает Result.clear()
398 Объявляет — const DomTreeNodeBase<NodeT> *RN = getNode(R);
399 Если (!RN)
400   Завершает вызов без значения
401 Объявляет — SmallVector<const DomTreeNodeBase<NodeT> *, 8> WL;
402 Вызывает WL.push_back(RN)
404 Цикл с условием — while (!WL.empty())
405   Объявляет — const DomTreeNodeBase<NodeT> *N = WL.pop_back_val();
406   Вызывает Result.push_back(N->getBlock())
407   Вызывает WL.append(N->begin(), N->end())
```

<a id="sym-1933601"></a>

## llvm::DominatorTreeBase::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 414 · function

```
bool llvm::DominatorTreeBase::properlyDominates(const DomTreeNodeBase<NodeT> * A,const DomTreeNodeBase<NodeT> * B) const
```

AST · строки 414–421

```
416 Если (!A || !B)
417   Возвращает false
418 Если (A == B)
419   Возвращает false
420 Возвращает dominates(A, B)
```

<a id="sym-1933602"></a>

## llvm::DominatorTreeBase::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 423 · prototype

```
bool llvm::DominatorTreeBase::properlyDominates(const NodeT * A,const NodeT * B) const
```

[Разбор связанной реализации](symbols-1934.md#sym-1933622)

<a id="sym-1933603"></a>

## llvm::DominatorTreeBase::isReachableFromEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 427 · function

```
bool llvm::DominatorTreeBase::isReachableFromEntry(const NodeT * A) const
```

AST · строки 427–431

```
428 Вызывает assert(!this->isPostDominator() && "This is not implemented for post dominators")
430 Возвращает isReachableFromEntry(getNode(const_cast<NodeT *>(A)))
```

<a id="sym-1933604"></a>

## llvm::DominatorTreeBase::isReachableFromEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 433 · function

```
bool llvm::DominatorTreeBase::isReachableFromEntry(const DomTreeNodeBase<NodeT> * A) const
```

AST · строки 433–433

```
433 Возвращает A
```

<a id="sym-1933605"></a>

## llvm::DominatorTreeBase::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 438 · function

```
bool llvm::DominatorTreeBase::dominates(const DomTreeNodeBase<NodeT> * A,const DomTreeNodeBase<NodeT> * B) const
```

AST · строки 438–472

```
441 Если (B == A)
442   Возвращает true
445 Если (!isReachableFromEntry(B))
446   Возвращает true
449 Если (!isReachableFromEntry(A))
450   Возвращает false
454 Ветка препроцессора — #ifdef XDEBUG
455   Вызывает assert((!DFSInfoValid || (dominatedBySlowTreeWalk(A, B) == B->DominatedBy(A))) && "Tree walk disagrees with dfs numbers!")
460 Если (DFSInfoValid)
461   Возвращает B->DominatedBy(A)
465 Операция — SlowQueries++
466 Если (SlowQueries > 32)
467   Вызывает updateDFSNumbers()
468   Возвращает B->DominatedBy(A)
471 Возвращает dominatedBySlowTreeWalk(A, B)
```

<a id="sym-1933606"></a>

## llvm::DominatorTreeBase::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 474 · prototype

```
bool llvm::DominatorTreeBase::dominates(const NodeT * A,const NodeT * B) const
```

[Разбор связанной реализации](symbols-1934.md#sym-1933621)

<a id="sym-1933607"></a>

## llvm::DominatorTreeBase::getRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 476 · function

```
NodeT * llvm::DominatorTreeBase::getRoot() const
```

AST · строки 476–479

```
477 Вызывает assert(this->Roots.size() == 1 && "Should always have entry node!")
478 Возвращает this->Roots[0]
```

<a id="sym-1933608"></a>

## llvm::DominatorTreeBase::findNearestCommonDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 483 · function

```
NodeT * llvm::DominatorTreeBase::findNearestCommonDominator(NodeT * A,NodeT * B)
```

AST · строки 483–540

```
484 Вызывает assert(A->getParent() == B->getParent() && "Two blocks are not in same function")
489 Если (!this->isPostDominator())
490   Объявляет — NodeT &Entry = A->getParent()->front();
491   Если (A == &Entry || B == &Entry)
492     Возвращает &Entry
496 Если (dominates(B, A))
497   Возвращает B
500 Если (dominates(A, B))
501   Возвращает A
503 Объявляет — DomTreeNodeBase<NodeT> *NodeA = getNode(A);
504 Объявляет — DomTreeNodeBase<NodeT> *NodeB = getNode(B);
511 Если (DFSInfoValid)
512   Объявляет — DomTreeNodeBase<NodeT> *IDomA = NodeA->getIDom();
513   Цикл с условием — while (IDomA)
514     Если (NodeB->DominatedBy(IDomA))
515       Возвращает IDomA->getBlock()
516     Записывает в IDomA значение IDomA->getIDom()
518   Возвращает nullptr
522 Объявляет — SmallPtrSet<DomTreeNodeBase<NodeT> *, 16> NodeADoms;
523 Вызывает NodeADoms.insert(NodeA)
524 Объявляет — DomTreeNodeBase<NodeT> *IDomA = NodeA->getIDom();
525 Цикл с условием — while (IDomA)
526   Вызывает NodeADoms.insert(IDomA)
527   Записывает в IDomA значение IDomA->getIDom()
531 Объявляет — DomTreeNodeBase<NodeT> *IDomB = NodeB->getIDom();
532 Цикл с условием — while (IDomB)
533   Если (NodeADoms.count(IDomB) != 0)
534     Возвращает IDomB->getBlock()
536   Записывает в IDomB значение IDomB->getIDom()
539 Возвращает nullptr
```

<a id="sym-1933609"></a>

## llvm::DominatorTreeBase::findNearestCommonDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 542 · function

```
const NodeT * llvm::DominatorTreeBase::findNearestCommonDominator(const NodeT * A,const NodeT * B)
```

AST · строки 542–547

```
545 Возвращает findNearestCommonDominator(const_cast<NodeT *>(A), const_cast<NodeT *>(B))
```

<a id="sym-1933610"></a>

## llvm::DominatorTreeBase::addNewBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 556 · function

```
DomTreeNodeBase<NodeT> * llvm::DominatorTreeBase::addNewBlock(NodeT * BB,NodeT * DomBB)
```

AST · строки 556–563

```
557 Вызывает assert(getNode(BB) == nullptr && "Block already in dominator tree!")
558 Объявляет — DomTreeNodeBase<NodeT> *IDomNode = getNode(DomBB);
559 Вызывает assert(IDomNode && "Not immediate dominator specified for block!")
560 Записывает в DFSInfoValid значение false
561 Возвращает (DomTreeNodes[BB] = IDomNode->addChild( llvm::make_unique<DomTreeNodeBase<NodeT>>(BB, IDomNode))).get()
```

<a id="sym-1933611"></a>

## llvm::DominatorTreeBase::changeImmediateDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 568 · function

```
void llvm::DominatorTreeBase::changeImmediateDominator(DomTreeNodeBase<NodeT> * N,DomTreeNodeBase<NodeT> * NewIDom)
```

AST · строки 568–573

```
570 Вызывает assert(N && NewIDom && "Cannot change null node pointers!")
571 Записывает в DFSInfoValid значение false
572 Вызывает N->setIDom(NewIDom)
```

<a id="sym-1933612"></a>

## llvm::DominatorTreeBase::changeImmediateDominator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 575 · function

```
void llvm::DominatorTreeBase::changeImmediateDominator(NodeT * BB,NodeT * NewBB)
```

AST · строки 575–577

```
576 Вызывает changeImmediateDominator(getNode(BB), getNode(NewBB))
```

<a id="sym-1933613"></a>

## llvm::DominatorTreeBase::eraseNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 582 · function

```
void llvm::DominatorTreeBase::eraseNode(NodeT * BB)
```

AST · строки 582–599

```
583 Объявляет — DomTreeNodeBase<NodeT> *Node = getNode(BB);
584 Вызывает assert(Node && "Removing node that isn't in dominator tree.")
585 Вызывает assert(Node->getChildren().empty() && "Node is not a leaf node.")
588 Объявляет — DomTreeNodeBase<NodeT> *IDom = Node->getIDom();
589 Если (IDom)
590   Объявляет — typename std::vector<DomTreeNodeBase<NodeT> *>::iterator I = std::find(IDom->Children.begin(), IDom->Children.end(), Node);
592   Вызывает assert(I != IDom->Children.end() && "Not in immediate dominator children set!")
595   Вызывает IDom->Children.erase(I)
598 Вызывает DomTreeNodes.erase(BB)
```

<a id="sym-1933614"></a>

## llvm::DominatorTreeBase::splitBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 603 · function

```
void llvm::DominatorTreeBase::splitBlock(NodeT * NewBB)
```

AST · строки 603–609

```
604 Если (this->IsPostDominators)
605   Вызывает this->Split<Inverse<NodeT *>, GraphTraits<Inverse<NodeT *>>>(*this, NewBB)
607 Иначе
608   Вызывает this->Split<NodeT *, GraphTraits<NodeT *>>(*this, NewBB)
```

<a id="sym-1933615"></a>

## llvm::DominatorTreeBase::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 613 · function

```
void llvm::DominatorTreeBase::print(raw_ostream & o) const
```

AST · строки 613–626

```
614 Операция — o << "=============================--------------------------------\n"
615 Если (this->isPostDominator())
616   Операция — o << "Inorder PostDominator Tree: "
617 Иначе
618   Операция — o << "Inorder Dominator Tree: "
619 Если (!this->DFSInfoValid)
620   Операция — o << "DFSNumbers invalid: " << SlowQueries << " slow queries."
621 Операция — o << "\n"
624 Если (getRootNode())
625   Вызывает PrintDomTree<NodeT>(getRootNode(), o, 1)
```

<a id="sym-1933616"></a>

## llvm::DominatorTreeBase::getNodeForBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 643 · function

```
DomTreeNodeBase<NodeT> * llvm::DominatorTreeBase::getNodeForBlock(NodeT * BB)
```

AST · строки 643–658

```
644 Если (DomTreeNodeBase<NodeT> *Node = getNode(BB))
645   Возвращает Node
649 Объявляет — NodeT *IDom = getIDom(BB);
651 Вызывает assert(IDom || this->DomTreeNodes[nullptr])
652 Объявляет — DomTreeNodeBase<NodeT> *IDomNode = getNodeForBlock(IDom);
656 Возвращает (this->DomTreeNodes[BB] = IDomNode->addChild( llvm::make_unique<DomTreeNodeBase<NodeT>>(BB, IDomNode))).get()
```

<a id="sym-1933617"></a>

## llvm::DominatorTreeBase::getIDom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 660 · function

```
NodeT * llvm::DominatorTreeBase::getIDom(NodeT * BB) const
```

Возвращает результат IDoms.lookup с аргументами BB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–660

```
660 Возвращает IDoms.lookup(BB)
```

<a id="sym-1933618"></a>

## llvm::DominatorTreeBase::addRoot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 662 · function

```
void llvm::DominatorTreeBase::addRoot(NodeT * BB)
```

Передаёт управление this->Roots.push_back с аргументами BB. Сам вызов записан как отдельная инструкция.

AST · строки 662–662

```
662 Вызывает this->Roots.push_back(BB)
```

<a id="sym-1933619"></a>

## llvm::DominatorTreeBase::updateDFSNumbers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 667 · function

```
void llvm::DominatorTreeBase::updateDFSNumbers() const
```

AST · строки 667–714

```
669 Если (DFSInfoValid)
670   Записывает в SlowQueries значение 0
671   Завершает вызов без значения
674 Объявляет — unsigned DFSNum = 0;
676 Объявляет — SmallVector<std::pair<const DomTreeNodeBase<NodeT> *, typename DomTreeNodeBase<NodeT>::const_iterator>, 32> WorkStack;
680 Объявляет — const DomTreeNodeBase<NodeT> *ThisRoot = getRootNode();
682 Если (!ThisRoot)
683   Завершает вызов без значения
689 Вызывает WorkStack.push_back(std::make_pair(ThisRoot, ThisRoot->begin()))
690 Записывает в ThisRoot->DFSNumIn значение DFSNum++
692 Цикл с условием — while (!WorkStack.empty())
693   Объявляет — const DomTreeNodeBase<NodeT> *Node = WorkStack.back().first;
694   Объявляет — typename DomTreeNodeBase<NodeT>::const_iterator ChildIt = WorkStack.back().second;
699   Если (ChildIt == Node->end())
700     Записывает в Node->DFSNumOut значение DFSNum++
701     Вызывает WorkStack.pop_back()
702   Иначе
704     Объявляет — const DomTreeNodeBase<NodeT> *Child = *ChildIt;
705     Операция — ++WorkStack.back().second
707     Вызывает WorkStack.push_back(std::make_pair(Child, Child->begin()))
708     Записывает в Child->DFSNumIn значение DFSNum++
712 Записывает в SlowQueries значение 0
713 Записывает в DFSInfoValid значение true
```

<a id="sym-1933620"></a>

## llvm::DominatorTreeBase::recalculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 717 · function

```
void llvm::DominatorTreeBase::recalculate(FT & F)
```

AST · строки 717–746

```
718 Операция — typedef GraphTraits<FT *> TraitsTy;
719 Вызывает reset()
720 Вызывает this->Vertex.push_back(nullptr)
722 Если (!this->IsPostDominators)
724   Объявляет — NodeT *entry = TraitsTy::getEntryNode(&F);
725   Вызывает this->Roots.push_back(entry)
726   Записывает в this->IDoms[entry] значение nullptr
727   Записывает в this->DomTreeNodes[entry] значение nullptr
729   Вызывает Calculate<FT, NodeT *>(*this, F)
730 Иначе
732   Цикл — for (typename TraitsTy::nodes_iterator I = TraitsTy::nodes_begin(&F), E = TraitsTy::nodes_end(&F); I != E; ++I)
735     Если (TraitsTy::child_begin(I) == TraitsTy::child_end(I))
736       Вызывает addRoot(I)
740     Записывает в this->IDoms[I] значение nullptr
741     Записывает в this->DomTreeNodes[I] значение nullptr
744   Вызывает Calculate<FT, Inverse<NodeT *>>(*this, F)
```

<a id="sym-1933621"></a>

## llvm::DominatorTreeBase::dominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 752 · function

```
bool llvm::DominatorTreeBase::dominates(const NodeT * A,const NodeT * B) const
```

AST · строки 752–761

```
753 Если (A == B)
754   Возвращает true
759 Возвращает dominates(getNode(const_cast<NodeT *>(A)), getNode(const_cast<NodeT *>(B)))
```

<a id="sym-1933622"></a>

## llvm::DominatorTreeBase::properlyDominates

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTree.h, строка 763 · function

```
bool llvm::DominatorTreeBase::properlyDominates(const NodeT * A,const NodeT * B) const
```

AST · строки 763–773

```
765 Если (A == B)
766   Возвращает false
771 Возвращает dominates(getNode(const_cast<NodeT *>(A)), getNode(const_cast<NodeT *>(B)))
```

<a id="sym-1933623"></a>

## llvm::DFSPass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTreeConstruction.h, строка 34 · function

```
unsigned llvm::DFSPass(DominatorTreeBase<typename GraphT::NodeType> & DT,typename GraphT::NodeType * V,unsigned N)
```

AST · строки 34–104

```
39 Ветка препроцессора — #if 0
40   Объявляет — InfoRec &VInfo = DT.Info[DT.Roots[i]];
41   Записывает в VInfo.DFSNum значение VInfo.Semi = ++N
42   Записывает в VInfo.Label значение V
44   Вызывает Vertex.push_back(V)
46   Цикл — for (succ_iterator SI = succ_begin(V), E = succ_end(V); SI != E; ++SI)
47     Объявляет — InfoRec &SuccVInfo = DT.Info[*SI];
48     Если (SuccVInfo.Semi == 0)
49       Записывает в SuccVInfo.Parent значение V
50       Записывает в N значение DTDFSPass(DT, *SI, N)
53   Ветка препроцессора — #else
54     Объявляет — bool IsChildOfArtificialExit = (N != 0);
56     Объявляет — SmallVector<std::pair<typename GraphT::NodeType*, typename GraphT::ChildIteratorType>, 32> Worklist;
58     Вызывает Worklist.push_back(std::make_pair(V, GraphT::child_begin(V)))
59     Цикл с условием — while (!Worklist.empty())
60       Объявляет — typename GraphT::NodeType* BB = Worklist.back().first;
61       Объявляет — typename GraphT::ChildIteratorType NextSucc = Worklist.back().second;
63       Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &BBInfo = DT.Info[BB];
67       Если (NextSucc == GraphT::child_begin(BB))
68         Записывает в BBInfo.DFSNum значение BBInfo.Semi = ++N
69         Записывает в BBInfo.Label значение BB
71         Вызывает DT.Vertex.push_back(BB)
73         Если (IsChildOfArtificialExit)
74           Записывает в BBInfo.Parent значение 1
76         Записывает в IsChildOfArtificialExit значение false
81       Объявляет — unsigned BBDFSNum = BBInfo.DFSNum;
84       Если (NextSucc == GraphT::child_end(BB))
85         Вызывает Worklist.pop_back()
86         Переходит к следующей итерации — continue;
90       Операция — ++Worklist.back().second
93       Объявляет — typename GraphT::NodeType* Succ = *NextSucc;
95       Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &SuccVInfo = DT.Info[Succ];
97       Если (SuccVInfo.Semi == 0)
98         Записывает в SuccVInfo.Parent значение BBDFSNum
99         Вызывает Worklist.push_back(std::make_pair(Succ, GraphT::child_begin(Succ)))
103 Возвращает N
```

<a id="sym-1933624"></a>

## llvm::Eval

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTreeConstruction.h, строка 108 · function

```
GraphT::NodeType * llvm::Eval(DominatorTreeBase<typename GraphT::NodeType> & DT,typename GraphT::NodeType * VIn,unsigned LastLinked)
```

AST · строки 108–148

```
110 Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &VInInfo = DT.Info[VIn];
112 Если (VInInfo.DFSNum < LastLinked)
113   Возвращает VIn
115 Объявляет — SmallVector<typename GraphT::NodeType*, 32> Work;
116 Объявляет — SmallPtrSet<typename GraphT::NodeType*, 32> Visited;
118 Если (VInInfo.Parent >= LastLinked)
119   Вызывает Work.push_back(VIn)
121 Цикл с условием — while (!Work.empty())
122   Объявляет — typename GraphT::NodeType* V = Work.back();
123   Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &VInfo = DT.Info[V];
125   Объявляет — typename GraphT::NodeType* VAncestor = DT.Vertex[VInfo.Parent];
128   Если (Visited.insert(VAncestor).second && VInfo.Parent >= LastLinked)
129     Вызывает Work.push_back(VAncestor)
130     Переходит к следующей итерации — continue;
132   Вызывает Work.pop_back()
135   Если (VInfo.Parent < LastLinked)
136     Переходит к следующей итерации — continue;
138   Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &VAInfo = DT.Info[VAncestor];
140   Объявляет — typename GraphT::NodeType* VAncestorLabel = VAInfo.Label;
141   Объявляет — typename GraphT::NodeType* VLabel = VInfo.Label;
142   Если (DT.Info[VAncestorLabel].Semi < DT.Info[VLabel].Semi)
143     Записывает в VInfo.Label значение VAncestorLabel
144   Записывает в VInfo.Parent значение VAInfo.Parent
147 Возвращает VInInfo.Label
```

<a id="sym-1933625"></a>

## llvm::Calculate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GenericDomTreeConstruction.h, строка 151 · function

```
void llvm::Calculate(DominatorTreeBase<typename GraphTraits<NodeT>::NodeType> & DT,FuncT & F)
```

AST · строки 151–289

```
153 Операция — typedef GraphTraits<NodeT> GraphT;
155 Объявляет — unsigned N = 0;
156 Объявляет — bool MultipleRoots = (DT.Roots.size() > 1);
157 Если (MultipleRoots)
158   Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &BBInfo = DT.Info[nullptr];
160   Записывает в BBInfo.DFSNum значение BBInfo.Semi = ++N
161   Записывает в BBInfo.Label значение nullptr
163   Вызывает DT.Vertex.push_back(nullptr)
168 Цикл — for (unsigned i = 0, e = static_cast<unsigned>(DT.Roots.size()); i != e; ++i)
170   Записывает в N значение DFSPass<GraphT>(DT, DT.Roots[i], N)
174 Обновляет MultipleRoots операцией |= с (DT.isPostDominator() && N != GraphTraits<FuncT*>::size(&F))
186 Объявляет — SmallVector<unsigned, 32> Buckets;
187 Вызывает Buckets.resize(N + 1)
188 Цикл — for (unsigned i = 1; i <= N; ++i)
189   Записывает в Buckets[i] значение i
191 Цикл — for (unsigned i = N; i >= 2; --i)
192   Объявляет — typename GraphT::NodeType* W = DT.Vertex[i];
193   Объявляет — typename DominatorTreeBase<typename GraphT::NodeType>::InfoRec &WInfo = DT.Info[W];
197   Цикл — for (unsigned j = i; Buckets[j] != i; j = Buckets[j])
198     Объявляет — typename GraphT::NodeType* V = DT.Vertex[Buckets[j]];
199     Объявляет — typename GraphT::NodeType* U = Eval<GraphT>(DT, V, i + 1);
200     Записывает в DT.IDoms[V] значение DT.Info[U].Semi < i ? U : W
206   Записывает в WInfo.Semi значение WInfo.Parent
207   Операция — typedef GraphTraits<Inverse<NodeT> > InvTraits;
208   Цикл — for (typename InvTraits::ChildIteratorType CI = InvTraits::child_begin(W), E = InvTraits::child_end(W); CI != E; ++CI)
211     Объявляет — typename InvTraits::NodeType *N = *CI;
212     Если (DT.Info.count(N))
213       Объявляет — unsigned SemiU = DT.Info[Eval<GraphT>(DT, N, i + 1)].Semi;
214       Если (SemiU < WInfo.Semi)
215         Записывает в WInfo.Semi значение SemiU
222   Если (WInfo.Semi == WInfo.Parent)
223     Записывает в DT.IDoms[W] значение DT.Vertex[WInfo.Parent]
224   Иначе
225     Записывает в Buckets[i] значение Buckets[WInfo.Semi]
226     Записывает в Buckets[WInfo.Semi] значение i
230 Если (N >= 1)
231   Объявляет — typename GraphT::NodeType* Root = DT.Vertex[1];
232   Цикл — for (unsigned j = 1; Buckets[j] != 1; j = Buckets[j])
233     Объявляет — typename GraphT::NodeType* V = DT.Vertex[Buckets[j]];
234     Записывает в DT.IDoms[V] значение Root
239 Цикл — for (unsigned i = 2; i <= N; ++i)
240   Объявляет — typename GraphT::NodeType* W = DT.Vertex[i];
241   Объявляет — typename GraphT::NodeType*& WIDom = DT.IDoms[W];
242   Если (WIDom != DT.Vertex[DT.Info[W].Semi])
243     Записывает в WIDom значение DT.IDoms[WIDom]
246 Если (DT.Roots.empty())
246   Завершает вызов без значения
252 Объявляет — typename GraphT::NodeType* Root = !MultipleRoots ? DT.Roots[0] : nullptr;
254 Записывает в DT.RootNode значение (DT.DomTreeNodes[Root] = llvm::make_unique<DomTreeNodeBase<typename GraphT::NodeType>>( Root, nullptr)).get()
260 Цикл — for (unsigned i = 2; i <= N; ++i)
261   Объявляет — typename GraphT::NodeType* W = DT.Vertex[i];
264   Если (DT.DomTreeNodes[W])
265     Переходит к следующей итерации — continue;
267   Объявляет — typename GraphT::NodeType* ImmDom = DT.getIDom(W);
269   Вызывает assert(ImmDom || DT.DomTreeNodes[nullptr])
272   Объявляет — DomTreeNodeBase<typename GraphT::NodeType> *IDomNode = DT.getNodeForBlock(ImmDom);
277   Записывает в DT.DomTreeNodes[W] значение IDomNode->addChild( llvm::make_unique<DomTreeNodeBase<typename GraphT::NodeType>>( W, IDomNode))
283 Вызывает DT.IDoms.clear()
284 Вызывает DT.Info.clear()
285 Вызывает DT.Vertex.clear()
286 Вызывает DT.Vertex.shrink_to_fit()
288 Вызывает DT.updateDFSNumbers()
```

<a id="sym-1933626"></a>

## llvm::DOT::EscapeString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 35 · prototype

```
std::string llvm::DOT::EscapeString(const std::string & Label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933627"></a>

## llvm::DOT::getColorString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 39 · prototype

```
StringRef llvm::DOT::getColorString(unsigned NodeNumber)
```

Комментарий исходника

```
\brief Get a color string for this node number. Simply round-robin selects
from a reasonable number of colors.
```

<a id="sym-1933628"></a>

## llvm::DisplayGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 52 · prototype

```
bool llvm::DisplayGraph(StringRef Filename,bool wait=true,GraphProgram::Name program=GraphProgram::DOT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 356](symbols-1934.md#sym-1933648)

<a id="sym-1933629"></a>

## llvm::GraphWriter::getEdgeSourceLabels

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 69 · function

```
bool llvm::GraphWriter::getEdgeSourceLabels(raw_ostream & O,NodeType * Node)
```

AST · строки 69–92

```
70 Объявляет — child_iterator EI = GTraits::child_begin(Node);
71 Объявляет — child_iterator EE = GTraits::child_end(Node);
72 Объявляет — bool hasEdgeSourceLabels = false;
74 Цикл — for (unsigned i = 0; EI != EE && i != 64; ++EI, ++i)
75   Объявляет — std::string label = DTraits.getEdgeSourceLabel(Node, EI);
77   Если (label.empty())
78     Переходит к следующей итерации — continue;
80   Записывает в hasEdgeSourceLabels значение true
82   Если (i)
83     Операция — O << "|"
85   Операция — O << "<s" << i << ">" << DOT::EscapeString(label)
88 Если (EI != EE && hasEdgeSourceLabels)
89   Операция — O << "|<s64>truncated..."
91 Возвращает hasEdgeSourceLabels
```

<a id="sym-1933630"></a>

## llvm::GraphWriter::GraphWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 95 · function

```
llvm::GraphWriter::GraphWriter(raw_ostream & o,const GraphType & g,bool SN)
```

AST · строки 95–97

```
95 Инициализирует — : O(o), G(g)
96 Записывает в DTraits значение DOTTraits(SN)
```

<a id="sym-1933631"></a>

## llvm::GraphWriter::writeGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 99 · function

```
void llvm::GraphWriter::writeGraph(const std::string & Title="")
```

AST · строки 99–111

```
101 Вызывает writeHeader(Title)
104 Вызывает writeNodes()
107 Вызывает DOTGraphTraits<GraphType>::addCustomGraphFeatures(G, *this)
110 Вызывает writeFooter()
```

<a id="sym-1933632"></a>

## llvm::GraphWriter::writeHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 113 · function

```
void llvm::GraphWriter::writeHeader(const std::string & Title)
```

AST · строки 113–132

```
114 Объявляет — std::string GraphName = DTraits.getGraphName(G);
116 Если (!Title.empty())
117   Операция — O << "digraph \"" << DOT::EscapeString(Title) << "\" {\n"
118 Иначе
118   Если (!GraphName.empty())
119     Операция — O << "digraph \"" << DOT::EscapeString(GraphName) << "\" {\n"
120   Иначе
121     Операция — O << "digraph unnamed {\n"
123 Если (DTraits.renderGraphFromBottomUp())
124   Операция — O << "\trankdir=\"BT\";\n"
126 Если (!Title.empty())
127   Операция — O << "\tlabel=\"" << DOT::EscapeString(Title) << "\";\n"
128 Иначе
128   Если (!GraphName.empty())
129     Операция — O << "\tlabel=\"" << DOT::EscapeString(GraphName) << "\";\n"
130 Операция — O << DTraits.getGraphProperties(G)
131 Операция — O << "\n"
```

<a id="sym-1933633"></a>

## llvm::GraphWriter::writeFooter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 134 · function

```
void llvm::GraphWriter::writeFooter()
```

AST · строки 134–137

```
136 Операция — O << "}\n"
```

<a id="sym-1933634"></a>

## llvm::GraphWriter::writeNodes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 139 · function

```
void llvm::GraphWriter::writeNodes()
```

AST · строки 139–145

```
141 Цикл — for (node_iterator I = GTraits::nodes_begin(G), E = GTraits::nodes_end(G); I != E; ++I)
143   Если (!isNodeHidden(*I))
144     Вызывает writeNode(*I)
```

<a id="sym-1933635"></a>

## llvm::GraphWriter::isNodeHidden

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 147 · function

```
bool llvm::GraphWriter::isNodeHidden(NodeType & Node)
```

Возвращает результат isNodeHidden с аргументами &Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–149

```
148 Возвращает isNodeHidden(&Node)
```

<a id="sym-1933636"></a>

## llvm::GraphWriter::isNodeHidden

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 151 · function

```
bool llvm::GraphWriter::isNodeHidden(NodeType * const * Node)
```

Возвращает результат isNodeHidden с аргументами *Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–153

```
152 Возвращает isNodeHidden(*Node)
```

<a id="sym-1933637"></a>

## llvm::GraphWriter::isNodeHidden

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 155 · function

```
bool llvm::GraphWriter::isNodeHidden(NodeType * Node)
```

Возвращает результат DTraits.isNodeHidden с аргументами Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
156 Возвращает DTraits.isNodeHidden(Node)
```

<a id="sym-1933638"></a>

## llvm::GraphWriter::writeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 159 · function

```
void llvm::GraphWriter::writeNode(NodeType & Node)
```

Передаёт управление writeNode с аргументами &Node. Сам вызов записан как отдельная инструкция.

AST · строки 159–161

```
160 Вызывает writeNode(&Node)
```

<a id="sym-1933639"></a>

## llvm::GraphWriter::writeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 163 · function

```
void llvm::GraphWriter::writeNode(NodeType * const * Node)
```

Передаёт управление writeNode с аргументами *Node. Сам вызов записан как отдельная инструкция.

AST · строки 163–165

```
164 Вызывает writeNode(*Node)
```

<a id="sym-1933640"></a>

## llvm::GraphWriter::writeNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 167 · function

```
void llvm::GraphWriter::writeNode(NodeType * Node)
```

AST · строки 167–236

```
168 Объявляет — std::string NodeAttributes = DTraits.getNodeAttributes(Node, G);
170 Операция — O << "\tNode" << static_cast<const void*>(Node) << " [shape=record,"
171 Если (!NodeAttributes.empty())
171   Операция — O << NodeAttributes << ","
172 Операция — O << "label=\"{"
174 Если (!DTraits.renderGraphFromBottomUp())
175   Операция — O << DOT::EscapeString(DTraits.getNodeLabel(Node, G))
178   Если (DTraits.hasNodeAddressLabel(Node, G))
179     Операция — O << "|" << static_cast<const void*>(Node)
181   Объявляет — std::string NodeDesc = DTraits.getNodeDescription(Node, G);
182   Если (!NodeDesc.empty())
183     Операция — O << "|" << DOT::EscapeString(NodeDesc)
186 Объявляет — std::string edgeSourceLabels;
187 Объявляет — raw_string_ostream EdgeSourceLabels(edgeSourceLabels);
188 Объявляет — bool hasEdgeSourceLabels = getEdgeSourceLabels(EdgeSourceLabels, Node);
190 Если (hasEdgeSourceLabels)
191   Если (!DTraits.renderGraphFromBottomUp())
191     Операция — O << "|"
193   Операция — O << "{" << EdgeSourceLabels.str() << "}"
195   Если (DTraits.renderGraphFromBottomUp())
195     Операция — O << "|"
198 Если (DTraits.renderGraphFromBottomUp())
199   Операция — O << DOT::EscapeString(DTraits.getNodeLabel(Node, G))
202   Если (DTraits.hasNodeAddressLabel(Node, G))
203     Операция — O << "|" << static_cast<const void*>(Node)
205   Объявляет — std::string NodeDesc = DTraits.getNodeDescription(Node, G);
206   Если (!NodeDesc.empty())
207     Операция — O << "|" << DOT::EscapeString(NodeDesc)
210 Если (DTraits.hasEdgeDestLabels())
211   Операция — O << "|{"
213   Объявляет — unsigned i = 0, e = DTraits.numEdgeDestLabels(Node);
214   Цикл — for (; i != e && i != 64; ++i)
215     Если (i)
215       Операция — O << "|"
216     Операция — O << "<d" << i << ">" << DOT::EscapeString(DTraits.getEdgeDestLabel(Node, i))
220   Если (i != e)
221     Операция — O << "|<d64>truncated..."
222   Операция — O << "}"
225 Операция — O << "}\"];\n"
228 Объявляет — child_iterator EI = GTraits::child_begin(Node);
229 Объявляет — child_iterator EE = GTraits::child_end(Node);
230 Цикл — for (unsigned i = 0; EI != EE && i != 64; ++EI, ++i)
231   Если (!DTraits.isNodeHidden(*EI))
232     Вызывает writeEdge(Node, i, EI)
233 Цикл — for (; EI != EE; ++EI)
234   Если (!DTraits.isNodeHidden(*EI))
235     Вызывает writeEdge(Node, 64, EI)
```

<a id="sym-1933641"></a>

## llvm::GraphWriter::writeEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 238 · function

```
void llvm::GraphWriter::writeEdge(NodeType * Node,unsigned edgeidx,child_iterator EI)
```

AST · строки 238–257

```
239 Если (NodeType *TargetNode = *EI)
240   Объявляет — int DestPort = -1;
241   Если (DTraits.edgeTargetsEdgeSource(Node, EI))
242     Объявляет — child_iterator TargetIt = DTraits.getEdgeTarget(Node, EI);
245     Объявляет — unsigned Offset = (unsigned)std::distance(GTraits::child_begin(TargetNode), TargetIt);
247     Записывает в DestPort значение static_cast<int>(Offset)
250   Если (DTraits.getEdgeSourceLabel(Node, EI).empty())
251     Записывает в edgeidx значение -1
253   Вызывает emitEdge(static_cast<const void*>(Node), edgeidx, static_cast<const void*>(TargetNode), DestPort, DTraits.getEdgeAttributes(Node, EI, G))
```

<a id="sym-1933642"></a>

## llvm::GraphWriter::emitSimpleNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 260 · function

```
void llvm::GraphWriter::emitSimpleNode(const void * ID,const std::string & Attr,const std::string & Label,unsigned NumEdgeSources=0,const std::vector<std::string> * EdgeSourceLabels=nullptr)
```

AST · строки 260–280

```
263 Операция — O << "\tNode" << ID << "[ "
264 Если (!Attr.empty())
265   Операция — O << Attr << ","
266 Операция — O << " label =\""
267 Если (NumEdgeSources)
267   Операция — O << "{"
268 Операция — O << DOT::EscapeString(Label)
269 Если (NumEdgeSources)
270   Операция — O << "|{"
272   Цикл — for (unsigned i = 0; i != NumEdgeSources; ++i)
273     Если (i)
273       Операция — O << "|"
274     Операция — O << "<s" << i << ">"
275     Если (EdgeSourceLabels)
275       Операция — O << DOT::EscapeString((*EdgeSourceLabels)[i])
277   Операция — O << "}}"
279 Операция — O << "\"];\n"
```

<a id="sym-1933643"></a>

## llvm::GraphWriter::emitEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 283 · function

```
void llvm::GraphWriter::emitEdge(const void * SrcNodeID,int SrcNodePort,const void * DestNodeID,int DestNodePort,const std::string & Attrs)
```

AST · строки 283–299

```
286 Если (SrcNodePort > 64)
286   Завершает вызов без значения
287 Если (DestNodePort > 64)
287   Записывает в DestNodePort значение 64
289 Операция — O << "\tNode" << SrcNodeID
290 Если (SrcNodePort >= 0)
291   Операция — O << ":s" << SrcNodePort
292 Операция — O << " -> Node" << DestNodeID
293 Если (DestNodePort >= 0 && DTraits.hasEdgeDestLabels())
294   Операция — O << ":d" << DestNodePort
296 Если (!Attrs.empty())
297   Операция — O << "[" << Attrs << "]"
298 Операция — O << ";\n"
```

<a id="sym-1933644"></a>

## llvm::GraphWriter::getOStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 303 · function

```
raw_ostream & llvm::GraphWriter::getOStream()
```

Границы Ctags · строки 303–305

```
304 Возвращает O
```

<a id="sym-1933645"></a>

## llvm::WriteGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 309 · function

```
raw_ostream & llvm::WriteGraph(raw_ostream & O,const GraphType & G,bool ShortNames=false,const Twine & Title="")
```

Границы Ctags · строки 309–319

```
313 Объявляет — GraphWriter<GraphType> W(O, G, ShortNames);
316 Вызывает W.writeGraph(Title.str())
318 Возвращает O
```

<a id="sym-1933646"></a>

## llvm::createGraphFilename

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 321 · prototype

```
std::string llvm::createGraphFilename(const Twine & Name,int & FD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933647"></a>

## llvm::WriteGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 324 · function

```
std::string llvm::WriteGraph(const GraphType & G,const Twine & Name,bool ShortNames=false,const Twine & Title="")
```

AST · строки 324–342

```
326 Объявляет — int FD;
328 Объявляет — std::string N = Name.str();
329 Записывает в N значение N.substr(0, std::min<std::size_t>(N.size(), 140))
330 Объявляет — std::string Filename = createGraphFilename(N, FD);
331 Объявляет — raw_fd_ostream O(FD, /*shouldClose=*/ true);
333 Если (FD == -1)
334   Операция — errs() << "error opening file '" << Filename << "' for writing!\n"
335   Возвращает ""
338 Вызывает llvm::WriteGraph(O, G, ShortNames, Title)
339 Операция — errs() << " done. \n"
341 Возвращает Filename
```

<a id="sym-1933648"></a>

## llvm::ViewGraph

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/GraphWriter.h, строка 348 · function

```
void llvm::ViewGraph(const GraphType & G,const Twine & Name,bool ShortNames=false,const Twine & Title="",GraphProgram::Name Program=GraphProgram::DOT)
```

AST · строки 348–357

```
351 Объявляет — std::string Filename = llvm::WriteGraph(G, Name, ShortNames, Title);
353 Если (Filename.empty())
354   Завершает вызов без значения
356 Вызывает DisplayGraph(Filename, false, Program)
```

<a id="sym-1933649"></a>

## llvm::sys::getDefaultTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Host.h, строка 50 · prototype

```
const char * llvm::sys::getDefaultTargetTriple()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933650"></a>

## llvm::sys::getDefaultTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Host.h, строка 52 · prototype

```
std::string llvm::sys::getDefaultTargetTriple()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933651"></a>

## llvm::sys::getProcessTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Host.h, строка 57 · prototype

```
std::string llvm::sys::getProcessTriple()
```

Комментарий исходника

```
getProcessTriple() - Return an appropriate target triple for generating
code to be loaded into the current process, e.g. when using the JIT.
```

<a id="sym-1933652"></a>

## llvm::sys::getHostCPUName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Host.h, строка 64 · prototype

```
StringRef llvm::sys::getHostCPUName()
```

Комментарий исходника

```
getHostCPUName - Get the LLVM name for the host CPU. The particular format
of the name is target dependent, and suitable for passing as -mcpu to the
target which matches the host.

\return - The host CPU name, or empty if the CPU could not be determined.
```

<a id="sym-1933653"></a>

## llvm::sys::getHostCPUFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Host.h, строка 76 · prototype

```
bool llvm::sys::getHostCPUFeatures(StringMap<bool> & Features)
```

Комментарий исходника

```
getHostCPUFeatures - Get the LLVM names for the host CPU features.
The particular format of the names are target dependent, and suitable for
passing as -mattr to the target which matches the host.

\param Features - A string mapping feature names to either
true (if enabled) or false (if disabled). This routine makes no guarantees
about exactly which features may appear in this map, except that they are
all valid LLVM feature names.

\return - True on success.
```

<a id="sym-1933654"></a>

## llvm::encodeSLEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 23 · function

```
void llvm::encodeSLEB128(int64_t Value,raw_ostream & OS)
```

AST · строки 23–35

```
24 Объявляет — bool More;
25 Тело цикла — do
26   Объявляет — uint8_t Byte = Value & 0x7f;
28   Обновляет Value операцией >>= с 7
29   Записывает в More значение !((((Value == 0 ) && ((Byte & 0x40) == 0)) || ((Value == -1) && ((Byte & 0x40) != 0))))
31   Если (More)
32     Обновляет Byte операцией |= с 0x80
33   Операция — OS << char(Byte)
25 Условие продолжения — (More)
```

<a id="sym-1933655"></a>

## llvm::encodeULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 38 · function

```
void llvm::encodeULEB128(uint64_t Value,raw_ostream & OS,unsigned Padding=0)
```

AST · строки 38–54

```
40 Тело цикла — do
41   Объявляет — uint8_t Byte = Value & 0x7f;
42   Обновляет Value операцией >>= с 7
43   Если (Value != 0 || Padding != 0)
44     Обновляет Byte операцией |= с 0x80
45   Операция — OS << char(Byte)
40 Условие продолжения — (Value != 0)
49 Если (Padding != 0)
50   Цикл — for (; Padding != 1; --Padding)
51     Операция — OS << '\x80'
52   Операция — OS << '\x00'
```

<a id="sym-1933656"></a>

## llvm::encodeULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 58 · function

```
unsigned llvm::encodeULEB128(uint64_t Value,uint8_t * p,unsigned Padding=0)
```

AST · строки 58–76

```
60 Объявляет — uint8_t *orig_p = p;
61 Тело цикла — do
62   Объявляет — uint8_t Byte = Value & 0x7f;
63   Обновляет Value операцией >>= с 7
64   Если (Value != 0 || Padding != 0)
65     Обновляет Byte операцией |= с 0x80
66   Записывает в *p++ значение Byte
61 Условие продолжения — (Value != 0)
70 Если (Padding != 0)
71   Цикл — for (; Padding != 1; --Padding)
72     Записывает в *p++ значение '\x80'
73   Записывает в *p++ значение '\x00'
75 Возвращает (unsigned)(p - orig_p)
```

<a id="sym-1933657"></a>

## llvm::decodeULEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 80 · function

```
uint64_t llvm::decodeULEB128(const uint8_t * p,unsigned * n=nullptr)
```

AST · строки 80–91

```
81 Объявляет — const uint8_t *orig_p = p;
82 Объявляет — uint64_t Value = 0;
83 Объявляет — unsigned Shift = 0;
84 Тело цикла — do
85   Обновляет Value операцией += с uint64_t(*p & 0x7f) << Shift
86   Обновляет Shift операцией += с 7
84 Условие продолжения — (*p++ >= 128)
88 Если (n)
89   Записывает в *n значение (unsigned)(p - orig_p)
90 Возвращает Value
```

<a id="sym-1933658"></a>

## llvm::decodeSLEB128

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 94 · function

```
int64_t llvm::decodeSLEB128(const uint8_t * p,unsigned * n=nullptr)
```

AST · строки 94–110

```
95 Объявляет — const uint8_t *orig_p = p;
96 Объявляет — int64_t Value = 0;
97 Объявляет — unsigned Shift = 0;
98 Объявляет — uint8_t Byte;
99 Тело цикла — do
100   Записывает в Byte значение *p++
101   Обновляет Value операцией |= с (((uint64_t)(Byte & 0x7f)) << Shift)
102   Обновляет Shift операцией += с 7
99 Условие продолжения — (Byte >= 128)
105 Если (Byte & 0x40)
106   Обновляет Value операцией |= с (-1ULL) << Shift
107 Если (n)
108   Записывает в *n значение (unsigned)(p - orig_p)
109 Возвращает Value
```

<a id="sym-1933659"></a>

## llvm::getULEB128Size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 114 · prototype

```
unsigned llvm::getULEB128Size(uint64_t Value)
```

Комментарий исходника

```
Utility function to get the size of the ULEB128-encoded value.
```

<a id="sym-1933660"></a>

## llvm::getSLEB128Size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LEB128.h, строка 117 · prototype

```
unsigned llvm::getSLEB128Size(int64_t Value)
```

Комментарий исходника

```
Utility function to get the size of the SLEB128-encoded value.
```

<a id="sym-1933661"></a>

## llvm::line_iterator::line_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 48 · function

```
llvm::line_iterator::line_iterator()
```

AST · строки 48–48

```
48 Инициализирует — : Buffer(nullptr)
48 Пустое тело функции.
```

<a id="sym-1933662"></a>

## llvm::line_iterator::line_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 51 · prototype

```
llvm::line_iterator::line_iterator(const MemoryBuffer & Buffer,bool SkipBlanks=true,char CommentMarker='\0')
```

Комментарий исходника

```
\brief Construct a new iterator around some memory buffer.
```

<a id="sym-1933663"></a>

## llvm::line_iterator::is_at_eof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 55 · function

```
bool llvm::line_iterator::is_at_eof() const
```

Возвращает результат применения оператора ! к Buffer.

AST · строки 55–55

```
55 Возвращает !Buffer
```

<a id="sym-1933664"></a>

## llvm::line_iterator::is_at_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 58 · function

```
bool llvm::line_iterator::is_at_end() const
```

Возвращает результат is_at_eof без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает is_at_eof()
```

<a id="sym-1933665"></a>

## llvm::line_iterator::line_number

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 61 · function

```
int64_t llvm::line_iterator::line_number() const
```

AST · строки 61–61

```
61 Возвращает LineNumber
```

<a id="sym-1933666"></a>

## llvm::line_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 64 · function

```
line_iterator & llvm::line_iterator::operator ++()
```

Границы Ctags · строки 64–67

```
65 Вызывает advance()
66 Возвращает *this
```

<a id="sym-1933667"></a>

## llvm::line_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 68 · function

```
line_iterator llvm::line_iterator::operator ++(int)
```

AST · строки 68–72

```
69 Объявляет — line_iterator tmp(*this);
70 Вызывает advance()
71 Возвращает tmp
```

<a id="sym-1933668"></a>

## llvm::line_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 75 · function

```
StringRef llvm::line_iterator::operator *() const
```

AST · строки 75–75

```
75 Возвращает CurrentLine
```

<a id="sym-1933669"></a>

## llvm::line_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 76 · function

```
const StringRef * llvm::line_iterator::operator ->() const
```

Применяет унарный оператор & к CurrentLine и возвращает результат.

AST · строки 76–76

```
76 Возвращает &CurrentLine
```

<a id="sym-1933670"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 78 · function

```
bool llvm::operator ==(const line_iterator & LHS,const line_iterator & RHS)
```

AST · строки 78–81

```
79 Возвращает LHS.Buffer == RHS.Buffer && LHS.CurrentLine.begin() == RHS.CurrentLine.begin()
```

<a id="sym-1933671"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 83 · function

```
bool llvm::operator !=(const line_iterator & LHS,const line_iterator & RHS)
```

AST · строки 83–85

```
84 Возвращает !(LHS == RHS)
```

<a id="sym-1933672"></a>

## llvm::line_iterator::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LineIterator.h, строка 89 · prototype

```
void llvm::line_iterator::advance()
```

Комментарий исходника

```
\brief Advance the iterator to the next line.
```

<a id="sym-1933673"></a>

## llvm::sys::locale::columnWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Locale.h, строка 11 · prototype

```
int llvm::sys::locale::columnWidth(StringRef s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933674"></a>

## llvm::sys::locale::isPrint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Locale.h, строка 12 · prototype

```
bool llvm::sys::locale::isPrint(int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933675"></a>

## llvm::LockFileManager::LockFileManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 60 · prototype

```
llvm::LockFileManager::LockFileManager(const LockFileManager &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933676"></a>

## llvm::LockFileManager::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 61 · prototype

```
LockFileManager & llvm::LockFileManager::operator =(const LockFileManager &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933677"></a>

## llvm::LockFileManager::readLockFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 64 · prototype

```
Optional<std::pair<std::string,int>> llvm::LockFileManager::readLockFile(StringRef LockFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933678"></a>

## llvm::LockFileManager::processStillExecuting

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 66 · prototype

```
bool llvm::LockFileManager::processStillExecuting(StringRef Hostname,int PID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933679"></a>

## llvm::LockFileManager::LockFileManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 70 · prototype

```
llvm::LockFileManager::LockFileManager(StringRef FileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933680"></a>

## llvm::LockFileManager::~LockFileManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 71 · prototype

```
llvm::LockFileManager::~LockFileManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933681"></a>

## llvm::LockFileManager::getState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 74 · prototype

```
LockFileState llvm::LockFileManager::getState() const
```

Комментарий исходника

```
\brief Determine the state of the lock file.
```

<a id="sym-1933682"></a>

## llvm::LockFileManager::operator LockFileState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 76 · function

```
llvm::LockFileManager::operator LockFileState() const
```

Возвращает результат getState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–76

```
76 Возвращает getState()
```

<a id="sym-1933683"></a>

## llvm::LockFileManager::waitForUnlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 79 · prototype

```
WaitForUnlockResult llvm::LockFileManager::waitForUnlock()
```

Комментарий исходника

```
\brief For a shared lock, wait until the owner releases the lock.
```

<a id="sym-1933684"></a>

## llvm::LockFileManager::unsafeRemoveLockFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/LockFileManager.h, строка 83 · prototype

```
std::error_code llvm::LockFileManager::unsafeRemoveLockFile()
```

Комментарий исходника

```
\brief Remove the lock file.  This may delete a different lock file than
the one previously read if there is a race.
```

<a id="sym-1933685"></a>

## llvm::MD5::MD5

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MD5.h, строка 49 · prototype

```
llvm::MD5::MD5()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933686"></a>

## llvm::MD5::update

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MD5.h, строка 52 · prototype

```
void llvm::MD5::update(ArrayRef<uint8_t> Data)
```

Комментарий исходника

```
\brief Updates the hash for the byte stream provided.
```

<a id="sym-1933687"></a>

## llvm::MD5::update

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MD5.h, строка 55 · prototype

```
void llvm::MD5::update(StringRef Str)
```

Комментарий исходника

```
\brief Updates the hash for the StringRef provided.
```

<a id="sym-1933688"></a>

## llvm::MD5::final

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MD5.h, строка 58 · prototype

```
void llvm::MD5::final(MD5Result & Result)
```

Комментарий исходника

```
\brief Finishes off the hash and puts the result in result.
```

<a id="sym-1933689"></a>

## llvm::MD5::stringifyResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MD5.h, строка 62 · prototype

```
void llvm::MD5::stringifyResult(MD5Result & Result,SmallString<32> & Str)
```

Комментарий исходника

```
\brief Translates the bytes in \p Res to a hex string that is
deposited into \p Str. The result will be of length 32.
```

<a id="sym-1933690"></a>

## llvm::MD5::body

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MD5.h, строка 65 · prototype

```
const uint8_t * llvm::MD5::body(ArrayRef<uint8_t> Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933691"></a>

## llvm::sys::fs::MSFileSystem::~MSFileSystem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 25 · function

```
llvm::sys::fs::MSFileSystem::~MSFileSystem()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1933692"></a>

## llvm::sys::fs::MSFileSystem::FindNextFileW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 26 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::FindNextFileW(HANDLE hFindFile,LPWIN32_FIND_DATAW lpFindFileData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933693"></a>

## llvm::sys::fs::MSFileSystem::FindFirstFileW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 28 · prototype

```
HANDLE llvm::sys::fs::MSFileSystem::FindFirstFileW(LPCWSTR lpFileName,LPWIN32_FIND_DATAW lpFindFileData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933694"></a>

## llvm::sys::fs::MSFileSystem::FindClose

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 30 · prototype

```
void llvm::sys::fs::MSFileSystem::FindClose(HANDLE findHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933695"></a>

## llvm::sys::fs::MSFileSystem::CreateFileW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 31 · prototype

```
HANDLE llvm::sys::fs::MSFileSystem::CreateFileW(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,DWORD dwCreationDisposition,DWORD dwFlagsAndAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933696"></a>

## llvm::sys::fs::MSFileSystem::SetFileTime

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 34 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::SetFileTime(HANDLE hFile,const FILETIME * lpCreationTime,const FILETIME * lpLastAccessTime,const FILETIME * lpLastWriteTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933697"></a>

## llvm::sys::fs::MSFileSystem::GetFileInformationByHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 37 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::GetFileInformationByHandle(HANDLE hFile,LPBY_HANDLE_FILE_INFORMATION lpFileInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933698"></a>

## llvm::sys::fs::MSFileSystem::GetFileType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 39 · prototype

```
DWORD llvm::sys::fs::MSFileSystem::GetFileType(HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933699"></a>

## llvm::sys::fs::MSFileSystem::CreateHardLinkW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 40 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::CreateHardLinkW(LPCWSTR lpFileName,LPCWSTR lpExistingFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933700"></a>

## llvm::sys::fs::MSFileSystem::MoveFileExW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 42 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::MoveFileExW(LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933701"></a>

## llvm::sys::fs::MSFileSystem::GetFileAttributesW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 44 · prototype

```
DWORD llvm::sys::fs::MSFileSystem::GetFileAttributesW(LPCWSTR lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933702"></a>

## llvm::sys::fs::MSFileSystem::CloseHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 45 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::CloseHandle(HANDLE hObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933703"></a>

## llvm::sys::fs::MSFileSystem::DeleteFileW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 46 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::DeleteFileW(LPCWSTR lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933704"></a>

## llvm::sys::fs::MSFileSystem::RemoveDirectoryW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 47 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::RemoveDirectoryW(LPCWSTR lpFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933705"></a>

## llvm::sys::fs::MSFileSystem::CreateDirectoryW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 48 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::CreateDirectoryW(LPCWSTR lpPathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933706"></a>

## llvm::sys::fs::MSFileSystem::GetCurrentDirectoryW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 49 · prototype

```
DWORD llvm::sys::fs::MSFileSystem::GetCurrentDirectoryW(DWORD nBufferLength,LPWSTR lpBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933707"></a>

## llvm::sys::fs::MSFileSystem::GetMainModuleFileNameW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 51 · prototype

```
DWORD llvm::sys::fs::MSFileSystem::GetMainModuleFileNameW(LPWSTR lpFilename,DWORD nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933708"></a>

## llvm::sys::fs::MSFileSystem::GetTempPathW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 53 · prototype

```
DWORD llvm::sys::fs::MSFileSystem::GetTempPathW(DWORD nBufferLength,LPWSTR lpBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933709"></a>

## llvm::sys::fs::MSFileSystem::CreateSymbolicLinkW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 54 · prototype

```
BOOLEAN llvm::sys::fs::MSFileSystem::CreateSymbolicLinkW(LPCWSTR lpSymlinkFileName,LPCWSTR lpTargetFileName,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933710"></a>

## llvm::sys::fs::MSFileSystem::SupportsCreateSymbolicLink

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 57 · prototype

```
bool llvm::sys::fs::MSFileSystem::SupportsCreateSymbolicLink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933711"></a>

## llvm::sys::fs::MSFileSystem::ReadFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 58 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::ReadFile(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPDWORD lpNumberOfBytesRead)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933712"></a>

## llvm::sys::fs::MSFileSystem::CreateFileMappingW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 61 · prototype

```
HANDLE llvm::sys::fs::MSFileSystem::CreateFileMappingW(HANDLE hFile,DWORD flProtect,DWORD dwMaximumSizeHigh,DWORD dwMaximumSizeLow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933713"></a>

## llvm::sys::fs::MSFileSystem::MapViewOfFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 64 · prototype

```
LPVOID llvm::sys::fs::MSFileSystem::MapViewOfFile(HANDLE hFileMappingObject,DWORD dwDesiredAccess,DWORD dwFileOffsetHigh,DWORD dwFileOffsetLow,SIZE_T dwNumberOfBytesToMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933714"></a>

## llvm::sys::fs::MSFileSystem::UnmapViewOfFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 67 · prototype

```
BOOL llvm::sys::fs::MSFileSystem::UnmapViewOfFile(LPCVOID lpBaseAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933715"></a>

## llvm::sys::fs::MSFileSystem::FileDescriptorIsDisplayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 70 · prototype

```
bool llvm::sys::fs::MSFileSystem::FileDescriptorIsDisplayed(int fd)
```

Комментарий исходника

```
Console APIs.
```

<a id="sym-1933716"></a>

## llvm::sys::fs::MSFileSystem::GetColumnCount

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 71 · prototype

```
unsigned llvm::sys::fs::MSFileSystem::GetColumnCount(DWORD nStdHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933717"></a>

## llvm::sys::fs::MSFileSystem::GetConsoleOutputTextAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 72 · prototype

```
unsigned llvm::sys::fs::MSFileSystem::GetConsoleOutputTextAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933718"></a>

## llvm::sys::fs::MSFileSystem::SetConsoleOutputTextAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 73 · prototype

```
void llvm::sys::fs::MSFileSystem::SetConsoleOutputTextAttributes(unsigned)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933719"></a>

## llvm::sys::fs::MSFileSystem::ResetConsoleOutputTextAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 74 · prototype

```
void llvm::sys::fs::MSFileSystem::ResetConsoleOutputTextAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933720"></a>

## llvm::sys::fs::MSFileSystem::open_osfhandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 77 · prototype

```
int llvm::sys::fs::MSFileSystem::open_osfhandle(intptr_t osfhandle,int flags)
```

Комментарий исходника

```
CRT APIs.
```

<a id="sym-1933721"></a>

## llvm::sys::fs::MSFileSystem::get_osfhandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 78 · prototype

```
intptr_t llvm::sys::fs::MSFileSystem::get_osfhandle(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933722"></a>

## llvm::sys::fs::MSFileSystem::close

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 79 · prototype

```
int llvm::sys::fs::MSFileSystem::close(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933723"></a>

## llvm::sys::fs::MSFileSystem::lseek

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 80 · prototype

```
long llvm::sys::fs::MSFileSystem::lseek(int fd,long offset,int origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933724"></a>

## llvm::sys::fs::MSFileSystem::setmode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 81 · prototype

```
int llvm::sys::fs::MSFileSystem::setmode(int fd,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933725"></a>

## llvm::sys::fs::MSFileSystem::resize_file

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 82 · prototype

```
errno_t llvm::sys::fs::MSFileSystem::resize_file(LPCWSTR path,uint64_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933726"></a>

## llvm::sys::fs::MSFileSystem::Read

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 83 · prototype

```
int llvm::sys::fs::MSFileSystem::Read(int fd,void * buffer,unsigned int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933727"></a>

## llvm::sys::fs::MSFileSystem::Write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 84 · prototype

```
int llvm::sys::fs::MSFileSystem::Write(int fd,const void * buffer,unsigned int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933728"></a>

## llvm::sys::fs::MSFileSystem::Open

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 88 · prototype

```
int llvm::sys::fs::MSFileSystem::Open(const char * lpFileName,int flags,mode_t mode=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933729"></a>

## llvm::sys::fs::MSFileSystem::Stat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 90 · prototype

```
int llvm::sys::fs::MSFileSystem::Stat(const char * lpFileName,struct stat * Status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933730"></a>

## llvm::sys::fs::MSFileSystem::Fstat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 91 · prototype

```
int llvm::sys::fs::MSFileSystem::Fstat(int FD,struct stat * Status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933731"></a>

## CreateMSFileSystemForDisk

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 103 · prototype

```
HRESULT CreateMSFileSystemForDisk(::llvm::sys::fs::MSFileSystem ** pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933732"></a>

## CreateMSFileSystemForIface

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MSFileSystem.h, строка 109 · prototype

```
HRESULT CreateMSFileSystemForIface(IUnknown * pService,::llvm::sys::fs::MSFileSystem ** pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933733"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1001 · function

```
void llvm::MachO::swapStruct(mach_header & mh)
```

AST · строки 1001–1009

```
1002 Вызывает sys::swapByteOrder(mh.magic)
1003 Вызывает sys::swapByteOrder(mh.cputype)
1004 Вызывает sys::swapByteOrder(mh.cpusubtype)
1005 Вызывает sys::swapByteOrder(mh.filetype)
1006 Вызывает sys::swapByteOrder(mh.ncmds)
1007 Вызывает sys::swapByteOrder(mh.sizeofcmds)
1008 Вызывает sys::swapByteOrder(mh.flags)
```

<a id="sym-1933734"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1011 · function

```
void llvm::MachO::swapStruct(mach_header_64 & H)
```

AST · строки 1011–1020

```
1012 Вызывает sys::swapByteOrder(H.magic)
1013 Вызывает sys::swapByteOrder(H.cputype)
1014 Вызывает sys::swapByteOrder(H.cpusubtype)
1015 Вызывает sys::swapByteOrder(H.filetype)
1016 Вызывает sys::swapByteOrder(H.ncmds)
1017 Вызывает sys::swapByteOrder(H.sizeofcmds)
1018 Вызывает sys::swapByteOrder(H.flags)
1019 Вызывает sys::swapByteOrder(H.reserved)
```

<a id="sym-1933735"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1022 · function

```
void llvm::MachO::swapStruct(load_command & lc)
```

AST · строки 1022–1025

```
1023 Вызывает sys::swapByteOrder(lc.cmd)
1024 Вызывает sys::swapByteOrder(lc.cmdsize)
```

<a id="sym-1933736"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1027 · function

```
void llvm::MachO::swapStruct(symtab_command & lc)
```

AST · строки 1027–1034

```
1028 Вызывает sys::swapByteOrder(lc.cmd)
1029 Вызывает sys::swapByteOrder(lc.cmdsize)
1030 Вызывает sys::swapByteOrder(lc.symoff)
1031 Вызывает sys::swapByteOrder(lc.nsyms)
1032 Вызывает sys::swapByteOrder(lc.stroff)
1033 Вызывает sys::swapByteOrder(lc.strsize)
```

<a id="sym-1933737"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1036 · function

```
void llvm::MachO::swapStruct(segment_command_64 & seg)
```

AST · строки 1036–1047

```
1037 Вызывает sys::swapByteOrder(seg.cmd)
1038 Вызывает sys::swapByteOrder(seg.cmdsize)
1039 Вызывает sys::swapByteOrder(seg.vmaddr)
1040 Вызывает sys::swapByteOrder(seg.vmsize)
1041 Вызывает sys::swapByteOrder(seg.fileoff)
1042 Вызывает sys::swapByteOrder(seg.filesize)
1043 Вызывает sys::swapByteOrder(seg.maxprot)
1044 Вызывает sys::swapByteOrder(seg.initprot)
1045 Вызывает sys::swapByteOrder(seg.nsects)
1046 Вызывает sys::swapByteOrder(seg.flags)
```

<a id="sym-1933738"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1049 · function

```
void llvm::MachO::swapStruct(segment_command & seg)
```

AST · строки 1049–1060

```
1050 Вызывает sys::swapByteOrder(seg.cmd)
1051 Вызывает sys::swapByteOrder(seg.cmdsize)
1052 Вызывает sys::swapByteOrder(seg.vmaddr)
1053 Вызывает sys::swapByteOrder(seg.vmsize)
1054 Вызывает sys::swapByteOrder(seg.fileoff)
1055 Вызывает sys::swapByteOrder(seg.filesize)
1056 Вызывает sys::swapByteOrder(seg.maxprot)
1057 Вызывает sys::swapByteOrder(seg.initprot)
1058 Вызывает sys::swapByteOrder(seg.nsects)
1059 Вызывает sys::swapByteOrder(seg.flags)
```

<a id="sym-1933739"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1062 · function

```
void llvm::MachO::swapStruct(section_64 & sect)
```

AST · строки 1062–1072

```
1063 Вызывает sys::swapByteOrder(sect.addr)
1064 Вызывает sys::swapByteOrder(sect.size)
1065 Вызывает sys::swapByteOrder(sect.offset)
1066 Вызывает sys::swapByteOrder(sect.align)
1067 Вызывает sys::swapByteOrder(sect.reloff)
1068 Вызывает sys::swapByteOrder(sect.nreloc)
1069 Вызывает sys::swapByteOrder(sect.flags)
1070 Вызывает sys::swapByteOrder(sect.reserved1)
1071 Вызывает sys::swapByteOrder(sect.reserved2)
```

<a id="sym-1933740"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1074 · function

```
void llvm::MachO::swapStruct(section & sect)
```

AST · строки 1074–1084

```
1075 Вызывает sys::swapByteOrder(sect.addr)
1076 Вызывает sys::swapByteOrder(sect.size)
1077 Вызывает sys::swapByteOrder(sect.offset)
1078 Вызывает sys::swapByteOrder(sect.align)
1079 Вызывает sys::swapByteOrder(sect.reloff)
1080 Вызывает sys::swapByteOrder(sect.nreloc)
1081 Вызывает sys::swapByteOrder(sect.flags)
1082 Вызывает sys::swapByteOrder(sect.reserved1)
1083 Вызывает sys::swapByteOrder(sect.reserved2)
```

<a id="sym-1933741"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1086 · function

```
void llvm::MachO::swapStruct(dyld_info_command & info)
```

AST · строки 1086–1099

```
1087 Вызывает sys::swapByteOrder(info.cmd)
1088 Вызывает sys::swapByteOrder(info.cmdsize)
1089 Вызывает sys::swapByteOrder(info.rebase_off)
1090 Вызывает sys::swapByteOrder(info.rebase_size)
1091 Вызывает sys::swapByteOrder(info.bind_off)
1092 Вызывает sys::swapByteOrder(info.bind_size)
1093 Вызывает sys::swapByteOrder(info.weak_bind_off)
1094 Вызывает sys::swapByteOrder(info.weak_bind_size)
1095 Вызывает sys::swapByteOrder(info.lazy_bind_off)
1096 Вызывает sys::swapByteOrder(info.lazy_bind_size)
1097 Вызывает sys::swapByteOrder(info.export_off)
1098 Вызывает sys::swapByteOrder(info.export_size)
```

<a id="sym-1933742"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1101 · function

```
void llvm::MachO::swapStruct(dylib_command & d)
```

AST · строки 1101–1108

```
1102 Вызывает sys::swapByteOrder(d.cmd)
1103 Вызывает sys::swapByteOrder(d.cmdsize)
1104 Вызывает sys::swapByteOrder(d.dylib.name)
1105 Вызывает sys::swapByteOrder(d.dylib.timestamp)
1106 Вызывает sys::swapByteOrder(d.dylib.current_version)
1107 Вызывает sys::swapByteOrder(d.dylib.compatibility_version)
```

<a id="sym-1933743"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1110 · function

```
void llvm::MachO::swapStruct(sub_framework_command & s)
```

AST · строки 1110–1114

```
1111 Вызывает sys::swapByteOrder(s.cmd)
1112 Вызывает sys::swapByteOrder(s.cmdsize)
1113 Вызывает sys::swapByteOrder(s.umbrella)
```

<a id="sym-1933744"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1116 · function

```
void llvm::MachO::swapStruct(sub_umbrella_command & s)
```

AST · строки 1116–1120

```
1117 Вызывает sys::swapByteOrder(s.cmd)
1118 Вызывает sys::swapByteOrder(s.cmdsize)
1119 Вызывает sys::swapByteOrder(s.sub_umbrella)
```

<a id="sym-1933745"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1122 · function

```
void llvm::MachO::swapStruct(sub_library_command & s)
```

AST · строки 1122–1126

```
1123 Вызывает sys::swapByteOrder(s.cmd)
1124 Вызывает sys::swapByteOrder(s.cmdsize)
1125 Вызывает sys::swapByteOrder(s.sub_library)
```

<a id="sym-1933746"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1128 · function

```
void llvm::MachO::swapStruct(sub_client_command & s)
```

AST · строки 1128–1132

```
1129 Вызывает sys::swapByteOrder(s.cmd)
1130 Вызывает sys::swapByteOrder(s.cmdsize)
1131 Вызывает sys::swapByteOrder(s.client)
```

<a id="sym-1933747"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1134 · function

```
void llvm::MachO::swapStruct(routines_command & r)
```

AST · строки 1134–1145

```
1135 Вызывает sys::swapByteOrder(r.cmd)
1136 Вызывает sys::swapByteOrder(r.cmdsize)
1137 Вызывает sys::swapByteOrder(r.init_address)
1138 Вызывает sys::swapByteOrder(r.init_module)
1139 Вызывает sys::swapByteOrder(r.reserved1)
1140 Вызывает sys::swapByteOrder(r.reserved2)
1141 Вызывает sys::swapByteOrder(r.reserved3)
1142 Вызывает sys::swapByteOrder(r.reserved4)
1143 Вызывает sys::swapByteOrder(r.reserved5)
1144 Вызывает sys::swapByteOrder(r.reserved6)
```

<a id="sym-1933748"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1147 · function

```
void llvm::MachO::swapStruct(routines_command_64 & r)
```

AST · строки 1147–1158

```
1148 Вызывает sys::swapByteOrder(r.cmd)
1149 Вызывает sys::swapByteOrder(r.cmdsize)
1150 Вызывает sys::swapByteOrder(r.init_address)
1151 Вызывает sys::swapByteOrder(r.init_module)
1152 Вызывает sys::swapByteOrder(r.reserved1)
1153 Вызывает sys::swapByteOrder(r.reserved2)
1154 Вызывает sys::swapByteOrder(r.reserved3)
1155 Вызывает sys::swapByteOrder(r.reserved4)
1156 Вызывает sys::swapByteOrder(r.reserved5)
1157 Вызывает sys::swapByteOrder(r.reserved6)
```

<a id="sym-1933749"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1160 · function

```
void llvm::MachO::swapStruct(thread_command & t)
```

AST · строки 1160–1163

```
1161 Вызывает sys::swapByteOrder(t.cmd)
1162 Вызывает sys::swapByteOrder(t.cmdsize)
```

<a id="sym-1933750"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1165 · function

```
void llvm::MachO::swapStruct(dylinker_command & d)
```

AST · строки 1165–1169

```
1166 Вызывает sys::swapByteOrder(d.cmd)
1167 Вызывает sys::swapByteOrder(d.cmdsize)
1168 Вызывает sys::swapByteOrder(d.name)
```

<a id="sym-1933751"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1171 · function

```
void llvm::MachO::swapStruct(uuid_command & u)
```

AST · строки 1171–1174

```
1172 Вызывает sys::swapByteOrder(u.cmd)
1173 Вызывает sys::swapByteOrder(u.cmdsize)
```

<a id="sym-1933752"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1176 · function

```
void llvm::MachO::swapStruct(rpath_command & r)
```

AST · строки 1176–1180

```
1177 Вызывает sys::swapByteOrder(r.cmd)
1178 Вызывает sys::swapByteOrder(r.cmdsize)
1179 Вызывает sys::swapByteOrder(r.path)
```

<a id="sym-1933753"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1182 · function

```
void llvm::MachO::swapStruct(source_version_command & s)
```

AST · строки 1182–1186

```
1183 Вызывает sys::swapByteOrder(s.cmd)
1184 Вызывает sys::swapByteOrder(s.cmdsize)
1185 Вызывает sys::swapByteOrder(s.version)
```

<a id="sym-1933754"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1188 · function

```
void llvm::MachO::swapStruct(entry_point_command & e)
```

AST · строки 1188–1193

```
1189 Вызывает sys::swapByteOrder(e.cmd)
1190 Вызывает sys::swapByteOrder(e.cmdsize)
1191 Вызывает sys::swapByteOrder(e.entryoff)
1192 Вызывает sys::swapByteOrder(e.stacksize)
```

<a id="sym-1933755"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1195 · function

```
void llvm::MachO::swapStruct(encryption_info_command & e)
```

AST · строки 1195–1201

```
1196 Вызывает sys::swapByteOrder(e.cmd)
1197 Вызывает sys::swapByteOrder(e.cmdsize)
1198 Вызывает sys::swapByteOrder(e.cryptoff)
1199 Вызывает sys::swapByteOrder(e.cryptsize)
1200 Вызывает sys::swapByteOrder(e.cryptid)
```

<a id="sym-1933756"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1203 · function

```
void llvm::MachO::swapStruct(encryption_info_command_64 & e)
```

AST · строки 1203–1210

```
1204 Вызывает sys::swapByteOrder(e.cmd)
1205 Вызывает sys::swapByteOrder(e.cmdsize)
1206 Вызывает sys::swapByteOrder(e.cryptoff)
1207 Вызывает sys::swapByteOrder(e.cryptsize)
1208 Вызывает sys::swapByteOrder(e.cryptid)
1209 Вызывает sys::swapByteOrder(e.pad)
```

<a id="sym-1933757"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1212 · function

```
void llvm::MachO::swapStruct(dysymtab_command & dst)
```

AST · строки 1212–1233

```
1213 Вызывает sys::swapByteOrder(dst.cmd)
1214 Вызывает sys::swapByteOrder(dst.cmdsize)
1215 Вызывает sys::swapByteOrder(dst.ilocalsym)
1216 Вызывает sys::swapByteOrder(dst.nlocalsym)
1217 Вызывает sys::swapByteOrder(dst.iextdefsym)
1218 Вызывает sys::swapByteOrder(dst.nextdefsym)
1219 Вызывает sys::swapByteOrder(dst.iundefsym)
1220 Вызывает sys::swapByteOrder(dst.nundefsym)
1221 Вызывает sys::swapByteOrder(dst.tocoff)
1222 Вызывает sys::swapByteOrder(dst.ntoc)
1223 Вызывает sys::swapByteOrder(dst.modtaboff)
1224 Вызывает sys::swapByteOrder(dst.nmodtab)
1225 Вызывает sys::swapByteOrder(dst.extrefsymoff)
1226 Вызывает sys::swapByteOrder(dst.nextrefsyms)
1227 Вызывает sys::swapByteOrder(dst.indirectsymoff)
1228 Вызывает sys::swapByteOrder(dst.nindirectsyms)
1229 Вызывает sys::swapByteOrder(dst.extreloff)
1230 Вызывает sys::swapByteOrder(dst.nextrel)
1231 Вызывает sys::swapByteOrder(dst.locreloff)
1232 Вызывает sys::swapByteOrder(dst.nlocrel)
```

<a id="sym-1933758"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1235 · function

```
void llvm::MachO::swapStruct(any_relocation_info & reloc)
```

AST · строки 1235–1238

```
1236 Вызывает sys::swapByteOrder(reloc.r_word0)
1237 Вызывает sys::swapByteOrder(reloc.r_word1)
```

<a id="sym-1933759"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1240 · function

```
void llvm::MachO::swapStruct(nlist_base & S)
```

AST · строки 1240–1243

```
1241 Вызывает sys::swapByteOrder(S.n_strx)
1242 Вызывает sys::swapByteOrder(S.n_desc)
```

<a id="sym-1933760"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1245 · function

```
void llvm::MachO::swapStruct(nlist & sym)
```

AST · строки 1245–1249

```
1246 Вызывает sys::swapByteOrder(sym.n_strx)
1247 Вызывает sys::swapByteOrder(sym.n_desc)
1248 Вызывает sys::swapByteOrder(sym.n_value)
```

<a id="sym-1933761"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1251 · function

```
void llvm::MachO::swapStruct(nlist_64 & sym)
```

AST · строки 1251–1255

```
1252 Вызывает sys::swapByteOrder(sym.n_strx)
1253 Вызывает sys::swapByteOrder(sym.n_desc)
1254 Вызывает sys::swapByteOrder(sym.n_value)
```

<a id="sym-1933762"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1257 · function

```
void llvm::MachO::swapStruct(linkedit_data_command & C)
```

AST · строки 1257–1262

```
1258 Вызывает sys::swapByteOrder(C.cmd)
1259 Вызывает sys::swapByteOrder(C.cmdsize)
1260 Вызывает sys::swapByteOrder(C.dataoff)
1261 Вызывает sys::swapByteOrder(C.datasize)
```

<a id="sym-1933763"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1264 · function

```
void llvm::MachO::swapStruct(linker_option_command & C)
```

AST · строки 1264–1268

```
1265 Вызывает sys::swapByteOrder(C.cmd)
1266 Вызывает sys::swapByteOrder(C.cmdsize)
1267 Вызывает sys::swapByteOrder(C.count)
```

<a id="sym-1933764"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1270 · function

```
void llvm::MachO::swapStruct(version_min_command & C)
```

AST · строки 1270–1275

```
1271 Вызывает sys::swapByteOrder(C.cmd)
1272 Вызывает sys::swapByteOrder(C.cmdsize)
1273 Вызывает sys::swapByteOrder(C.version)
1274 Вызывает sys::swapByteOrder(C.sdk)
```

<a id="sym-1933765"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1277 · function

```
void llvm::MachO::swapStruct(data_in_code_entry & C)
```

AST · строки 1277–1281

```
1278 Вызывает sys::swapByteOrder(C.offset)
1279 Вызывает sys::swapByteOrder(C.length)
1280 Вызывает sys::swapByteOrder(C.kind)
```

<a id="sym-1933766"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1283 · function

```
void llvm::MachO::swapStruct(uint32_t & C)
```

Передаёт управление sys::swapByteOrder с аргументами C. Сам вызов записан как отдельная инструкция.

AST · строки 1283–1285

```
1284 Вызывает sys::swapByteOrder(C)
```

<a id="sym-1933767"></a>

## llvm::MachO::GET_LIBRARY_ORDINAL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1289 · function

```
uint16_t llvm::MachO::GET_LIBRARY_ORDINAL(uint16_t n_desc)
```

AST · строки 1289–1291

```
1290 Возвращает (((n_desc) >> 8u) & 0xffu)
```

<a id="sym-1933768"></a>

## llvm::MachO::SET_LIBRARY_ORDINAL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1293 · function

```
void llvm::MachO::SET_LIBRARY_ORDINAL(uint16_t & n_desc,uint8_t ordinal)
```

AST · строки 1293–1295

```
1294 Записывает в n_desc значение (((n_desc) & 0x00ff) | (((ordinal) & 0xff) << 8))
```

<a id="sym-1933769"></a>

## llvm::MachO::GET_COMM_ALIGN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1297 · function

```
uint8_t llvm::MachO::GET_COMM_ALIGN(uint16_t n_desc)
```

AST · строки 1297–1299

```
1298 Возвращает (n_desc >> 8u) & 0x0fu
```

<a id="sym-1933770"></a>

## llvm::MachO::SET_COMM_ALIGN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1301 · function

```
void llvm::MachO::SET_COMM_ALIGN(uint16_t & n_desc,uint8_t align)
```

AST · строки 1301–1303

```
1302 Записывает в n_desc значение ((n_desc & 0xf0ffu) | ((align & 0x0fu) << 8u))
```

<a id="sym-1933771"></a>

## llvm::MachO::CPU_SUBTYPE_INTEL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1365 · function

```
int llvm::MachO::CPU_SUBTYPE_INTEL(int Family,int Model)
```

AST · строки 1365–1367

```
1366 Возвращает Family | (Model << 4)
```

<a id="sym-1933772"></a>

## llvm::MachO::CPU_SUBTYPE_INTEL_FAMILY

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1368 · function

```
int llvm::MachO::CPU_SUBTYPE_INTEL_FAMILY(CPUSubTypeX86 ST)
```

AST · строки 1368–1370

```
1369 Возвращает ((int)ST) & 0x0f
```

<a id="sym-1933773"></a>

## llvm::MachO::CPU_SUBTYPE_INTEL_MODEL

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1371 · function

```
int llvm::MachO::CPU_SUBTYPE_INTEL_MODEL(CPUSubTypeX86 ST)
```

AST · строки 1371–1373

```
1372 Возвращает ((int)ST) >> 4
```

<a id="sym-1933774"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1551 · function

```
void llvm::MachO::swapStruct(x86_thread_state64_t & x)
```

AST · строки 1551–1573

```
1552 Вызывает sys::swapByteOrder(x.rax)
1553 Вызывает sys::swapByteOrder(x.rbx)
1554 Вызывает sys::swapByteOrder(x.rcx)
1555 Вызывает sys::swapByteOrder(x.rdx)
1556 Вызывает sys::swapByteOrder(x.rdi)
1557 Вызывает sys::swapByteOrder(x.rsi)
1558 Вызывает sys::swapByteOrder(x.rbp)
1559 Вызывает sys::swapByteOrder(x.rsp)
1560 Вызывает sys::swapByteOrder(x.r8)
1561 Вызывает sys::swapByteOrder(x.r9)
1562 Вызывает sys::swapByteOrder(x.r10)
1563 Вызывает sys::swapByteOrder(x.r11)
1564 Вызывает sys::swapByteOrder(x.r12)
1565 Вызывает sys::swapByteOrder(x.r13)
1566 Вызывает sys::swapByteOrder(x.r14)
1567 Вызывает sys::swapByteOrder(x.r15)
1568 Вызывает sys::swapByteOrder(x.rip)
1569 Вызывает sys::swapByteOrder(x.rflags)
1570 Вызывает sys::swapByteOrder(x.cs)
1571 Вызывает sys::swapByteOrder(x.fs)
1572 Вызывает sys::swapByteOrder(x.gs)
```

<a id="sym-1933775"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1575 · function

```
void llvm::MachO::swapStruct(x86_float_state64_t & x)
```

AST · строки 1575–1590

```
1576 Вызывает sys::swapByteOrder(x.fpu_reserved[0])
1577 Вызывает sys::swapByteOrder(x.fpu_reserved[1])
1580 Вызывает sys::swapByteOrder(x.fpu_fop)
1581 Вызывает sys::swapByteOrder(x.fpu_ip)
1582 Вызывает sys::swapByteOrder(x.fpu_cs)
1583 Вызывает sys::swapByteOrder(x.fpu_rsrv2)
1584 Вызывает sys::swapByteOrder(x.fpu_dp)
1585 Вызывает sys::swapByteOrder(x.fpu_ds)
1586 Вызывает sys::swapByteOrder(x.fpu_rsrv3)
1587 Вызывает sys::swapByteOrder(x.fpu_mxcsr)
1588 Вызывает sys::swapByteOrder(x.fpu_mxcsrmask)
1589 Вызывает sys::swapByteOrder(x.fpu_reserved1)
```

<a id="sym-1933776"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1592 · function

```
void llvm::MachO::swapStruct(x86_exception_state64_t & x)
```

AST · строки 1592–1597

```
1593 Вызывает sys::swapByteOrder(x.trapno)
1594 Вызывает sys::swapByteOrder(x.cpu)
1595 Вызывает sys::swapByteOrder(x.err)
1596 Вызывает sys::swapByteOrder(x.faultvaddr)
```

<a id="sym-1933777"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1625 · function

```
void llvm::MachO::swapStruct(x86_state_hdr_t & x)
```

AST · строки 1625–1628

```
1626 Вызывает sys::swapByteOrder(x.flavor)
1627 Вызывает sys::swapByteOrder(x.count)
```

<a id="sym-1933778"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1645 · function

```
void llvm::MachO::swapStruct(x86_thread_state_t & x)
```

AST · строки 1645–1649

```
1646 Вызывает swapStruct(x.tsh)
1647 Если (x.tsh.flavor == x86_THREAD_STATE64)
1648   Вызывает swapStruct(x.uts.ts64)
```

<a id="sym-1933779"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1651 · function

```
void llvm::MachO::swapStruct(x86_float_state_t & x)
```

AST · строки 1651–1655

```
1652 Вызывает swapStruct(x.fsh)
1653 Если (x.fsh.flavor == x86_FLOAT_STATE64)
1654   Вызывает swapStruct(x.ufs.fs64)
```

<a id="sym-1933780"></a>

## llvm::MachO::swapStruct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MachO.h, строка 1657 · function

```
void llvm::MachO::swapStruct(x86_exception_state_t & x)
```

AST · строки 1657–1661

```
1658 Вызывает swapStruct(x.esh)
1659 Если (x.esh.flavor == x86_EXCEPTION_STATE64)
1660   Вызывает swapStruct(x.ues.es64)
```

<a id="sym-1933781"></a>

## llvm::object_creator::call

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 37 · function

```
void * llvm::object_creator::call()
```

AST · строки 37–37

```
37 Возвращает new C()
```

<a id="sym-1933782"></a>

## llvm::object_deleter::call

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 43 · function

```
void llvm::object_deleter::call(void * Ptr)
```

AST · строки 43–43

```
43 Операция — delete (T *)Ptr
```

<a id="sym-1933783"></a>

## llvm::object_deleter::call

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 46 · function

```
void llvm::object_deleter::call(void * Ptr)
```

AST с фрагментами · строки 46–46

```
46 Операция — delete[](T *)Ptr
```

<a id="sym-1933784"></a>

## llvm::ManagedStaticBase::RegisterManagedStatic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 77 · prototype

```
void llvm::ManagedStaticBase::RegisterManagedStatic(void * (* creator)(),void (* deleter)(void *)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933785"></a>

## llvm::ManagedStaticBase::ManagedStaticBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 81 · prototype

```
llvm::ManagedStaticBase::ManagedStaticBase()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1933786"></a>

## llvm::ManagedStaticBase::isConstructed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 85 · function

```
bool llvm::ManagedStaticBase::isConstructed() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 85–85

```
85 Возвращает Ptr != nullptr
```

<a id="sym-1933787"></a>

## llvm::ManagedStaticBase::destroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 87 · prototype

```
void llvm::ManagedStaticBase::destroy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933788"></a>

## llvm::ManagedStatic::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 100 · function

```
C & llvm::ManagedStatic::operator *()
```

Границы Ctags · строки 100–106

```
101 Объявляет — void *Tmp = Ptr.load(std::memory_order_acquire);
102 Если (!Tmp)
103   Вызывает RegisterManagedStatic(Creator::call, Deleter::call)
105 Возвращает *static_cast<C *>(Ptr.load(std::memory_order_relaxed))
```

<a id="sym-1933789"></a>

## llvm::ManagedStatic::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 108 · function

```
C * llvm::ManagedStatic::operator ->()
```

AST · строки 108–108

```
108 Возвращает &**this
```

<a id="sym-1933790"></a>

## llvm::ManagedStatic::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 110 · function

```
const C & llvm::ManagedStatic::operator *() const
```

Границы Ctags · строки 110–116

```
111 Объявляет — void *Tmp = Ptr.load(std::memory_order_acquire);
112 Если (!Tmp)
113   Вызывает RegisterManagedStatic(Creator::call, Deleter::call)
115 Возвращает *static_cast<C *>(Ptr.load(std::memory_order_relaxed))
```

<a id="sym-1933791"></a>

## llvm::ManagedStatic::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 118 · function

```
const C * llvm::ManagedStatic::operator ->() const
```

AST · строки 118–118

```
118 Возвращает &**this
```

<a id="sym-1933792"></a>

## llvm::ManagedStatic::claim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 122 · function

```
C * llvm::ManagedStatic::claim()
```

AST · строки 122–124

```
123 Возвращает static_cast<C *>(Ptr.exchange(nullptr))
```

<a id="sym-1933793"></a>

## llvm::llvm_shutdown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 128 · prototype

```
void llvm::llvm_shutdown()
```

Комментарий исходника

```
llvm_shutdown - Deallocate and destroy all ManagedStatic variables.
```

<a id="sym-1933794"></a>

## llvm::llvm_shutdown_obj::llvm_shutdown_obj

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 133 · prototype

```
llvm::llvm_shutdown_obj::llvm_shutdown_obj()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1933795"></a>

## llvm::llvm_shutdown_obj::~llvm_shutdown_obj

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/ManagedStatic.h, строка 134 · function

```
llvm::llvm_shutdown_obj::~llvm_shutdown_obj()
```

Передаёт управление llvm_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает llvm_shutdown()
```

<a id="sym-1933796"></a>

## llvm::detail::TrailingZerosCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 45 · function

```
std::size_t llvm::detail::TrailingZerosCounter::count(T Val,ZeroBehavior)
```

AST · строки 45–64

```
46 Если (!Val)
47   Возвращает std::numeric_limits<T>::digits
48 Если (Val & 0x1)
49   Возвращает 0
52 Объявляет — std::size_t ZeroBits = 0;
53 Объявляет — T Shift = std::numeric_limits<T>::digits >> 1;
54 Объявляет — T Mask = std::numeric_limits<T>::max() >> Shift;
55 Цикл с условием — while (Shift)
56   Если ((Val & Mask) == 0)
57     Обновляет Val операцией >>= с Shift
58     Обновляет ZeroBits операцией |= с Shift
60   Обновляет Shift операцией >>= с 1
61   Обновляет Mask операцией >>= с Shift
63 Возвращает ZeroBits
```

<a id="sym-1933797"></a>

## llvm::detail::TrailingZerosCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 69 · function

```
std::size_t llvm::detail::TrailingZerosCounter::count(T Val,ZeroBehavior ZB)
```

AST · строки 69–80

```
70 Если (ZB != ZB_Undefined && Val == 0)
71   Возвращает 32
73 Ветка препроцессора — #if __has_builtin(__builtin_ctz) || LLVM_GNUC_PREREQ(4, 0, 0)
74   Возвращает __builtin_ctz(Val)
75   Ветка препроцессора — #elif _MSC_VER
76     Объявляет — unsigned long Index;
77     Вызывает _BitScanForward(&Index, Val)
78     Возвращает Index
```

<a id="sym-1933798"></a>

## llvm::detail::TrailingZerosCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 85 · function

```
std::size_t llvm::detail::TrailingZerosCounter::count(T Val,ZeroBehavior ZB)
```

AST · строки 85–96

```
86 Если (ZB != ZB_Undefined && Val == 0)
87   Возвращает 64
89 Ветка препроцессора — #if __has_builtin(__builtin_ctzll) || LLVM_GNUC_PREREQ(4, 0, 0)
90   Возвращает __builtin_ctzll(Val)
91   Ветка препроцессора — #elif _MSC_VER
92     Объявляет — unsigned long Index;
93     Вызывает _BitScanForward64(&Index, Val)
94     Возвращает Index
```

<a id="sym-1933799"></a>

## llvm::countTrailingZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 110 · function

```
std::size_t llvm::countTrailingZeros(T Val,ZeroBehavior ZB=ZB_Width)
```

AST · строки 110–115

```
111 Операция — static_assert(std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed, "Only unsigned integral types are allowed.");
114 Возвращает detail::TrailingZerosCounter<T, sizeof(T)>::count(Val, ZB)
```

<a id="sym-1933800"></a>

## llvm::detail::LeadingZerosCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 119 · function

```
std::size_t llvm::detail::LeadingZerosCounter::count(T Val,ZeroBehavior)
```

AST · строки 119–133

```
120 Если (!Val)
121   Возвращает std::numeric_limits<T>::digits
124 Объявляет — std::size_t ZeroBits = 0;
125 Цикл — for (T Shift = std::numeric_limits<T>::digits >> 1; Shift; Shift >>= 1)
126   Объявляет — T Tmp = Val >> Shift;
127   Если (Tmp)
128     Записывает в Val значение Tmp
129   Иначе
130     Обновляет ZeroBits операцией |= с Shift
132 Возвращает ZeroBits
```

<a id="sym-1933801"></a>

## llvm::detail::LeadingZerosCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 138 · function

```
std::size_t llvm::detail::LeadingZerosCounter::count(T Val,ZeroBehavior ZB)
```

AST · строки 138–149

```
139 Если (ZB != ZB_Undefined && Val == 0)
140   Возвращает 32
142 Ветка препроцессора — #if __has_builtin(__builtin_clz) || LLVM_GNUC_PREREQ(4, 0, 0)
143   Возвращает __builtin_clz(Val)
144   Ветка препроцессора — #elif _MSC_VER
145     Объявляет — unsigned long Index;
146     Вызывает _BitScanReverse(&Index, Val)
147     Возвращает Index ^ 31
```

<a id="sym-1933802"></a>

## llvm::detail::LeadingZerosCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 154 · function

```
std::size_t llvm::detail::LeadingZerosCounter::count(T Val,ZeroBehavior ZB)
```

AST · строки 154–165

```
155 Если (ZB != ZB_Undefined && Val == 0)
156   Возвращает 64
158 Ветка препроцессора — #if __has_builtin(__builtin_clzll) || LLVM_GNUC_PREREQ(4, 0, 0)
159   Возвращает __builtin_clzll(Val)
160   Ветка препроцессора — #elif _MSC_VER
161     Объявляет — unsigned long Index;
162     Вызывает _BitScanReverse64(&Index, Val)
163     Возвращает Index ^ 63
```

<a id="sym-1933803"></a>

## llvm::countLeadingZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 179 · function

```
std::size_t llvm::countLeadingZeros(T Val,ZeroBehavior ZB=ZB_Width)
```

AST · строки 179–184

```
180 Операция — static_assert(std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed, "Only unsigned integral types are allowed.");
183 Возвращает detail::LeadingZerosCounter<T, sizeof(T)>::count(Val, ZB)
```

<a id="sym-1933804"></a>

## llvm::findFirstSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 193 · function

```
T llvm::findFirstSet(T Val,ZeroBehavior ZB=ZB_Max)
```

AST · строки 193–198

```
194 Если (ZB == ZB_Max && Val == 0)
195   Возвращает std::numeric_limits<T>::max()
197 Возвращает countTrailingZeros(Val, ZB_Undefined)
```

<a id="sym-1933805"></a>

## llvm::findLastSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 207 · function

```
T llvm::findLastSet(T Val,ZeroBehavior ZB=ZB_Max)
```

AST · строки 207–215

```
208 Если (ZB == ZB_Max && Val == 0)
209   Возвращает std::numeric_limits<T>::max()
213 Возвращает countLeadingZeros(Val, ZB_Undefined) ^ (std::numeric_limits<T>::digits - 1)
```

<a id="sym-1933806"></a>

## llvm::reverseBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 232 · function

```
T llvm::reverseBits(T Val)
```

AST · строки 232–240

```
233 Объявляет — unsigned char in[sizeof(Val)];
234 Объявляет — unsigned char out[sizeof(Val)];
235 Вызывает std::memcpy(in, &Val, sizeof(Val))
236 Цикл — for (unsigned i = 0; i < sizeof(Val); ++i)
237   Записывает в out[(sizeof(Val) - i) - 1] значение BitReverseTable256[in[i]]
238 Вызывает std::memcpy(&Val, out, sizeof(Val))
239 Возвращает Val
```

<a id="sym-1933807"></a>

## llvm::Hi_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 247 · function

```
uint32_t llvm::Hi_32(uint64_t Value)
```

AST · строки 247–249

```
248 Возвращает static_cast<uint32_t>(Value >> 32)
```

<a id="sym-1933808"></a>

## llvm::Lo_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 252 · function

```
uint32_t llvm::Lo_32(uint64_t Value)
```

AST · строки 252–254

```
253 Возвращает static_cast<uint32_t>(Value)
```

<a id="sym-1933809"></a>

## llvm::Make_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 258 · function

```
uint64_t llvm::Make_64(uint32_t High,uint32_t Low)
```

AST · строки 258–260

```
259 Возвращает ((uint64_t)High << 32) | (uint64_t)Low
```

<a id="sym-1933810"></a>

## llvm::isInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 264 · function

```
bool llvm::isInt(int64_t x)
```

AST · строки 264–266

```
265 Возвращает N >= 64 || (-(INT64_C(1)<<(N-1)) <= x && x < (INT64_C(1)<<(N-1)))
```

<a id="sym-1933811"></a>

## llvm::isInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 269 · function

```
bool llvm::isInt(int64_t x)
```

AST · строки 269–271

```
270 Возвращает static_cast<int8_t>(x) == x
```

<a id="sym-1933812"></a>

## llvm::isInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 273 · function

```
bool llvm::isInt(int64_t x)
```

AST · строки 273–275

```
274 Возвращает static_cast<int16_t>(x) == x
```

<a id="sym-1933813"></a>

## llvm::isInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 277 · function

```
bool llvm::isInt(int64_t x)
```

AST · строки 277–279

```
278 Возвращает static_cast<int32_t>(x) == x
```

<a id="sym-1933814"></a>

## llvm::isShiftedInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 284 · function

```
bool llvm::isShiftedInt(int64_t x)
```

AST · строки 284–286

```
285 Возвращает isInt<N+S>(x) && (x % (1<<S) == 0)
```

<a id="sym-1933815"></a>

## llvm::isUInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 290 · function

```
bool llvm::isUInt(uint64_t x)
```

AST · строки 290–292

```
291 Возвращает N >= 64 || x < (UINT64_C(1)<<(N))
```

<a id="sym-1933816"></a>

## llvm::isUInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 295 · function

```
bool llvm::isUInt(uint64_t x)
```

AST · строки 295–297

```
296 Возвращает static_cast<uint8_t>(x) == x
```

<a id="sym-1933817"></a>

## llvm::isUInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 299 · function

```
bool llvm::isUInt(uint64_t x)
```

AST · строки 299–301

```
300 Возвращает static_cast<uint16_t>(x) == x
```

<a id="sym-1933818"></a>

## llvm::isUInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 303 · function

```
bool llvm::isUInt(uint64_t x)
```

AST · строки 303–305

```
304 Возвращает static_cast<uint32_t>(x) == x
```

<a id="sym-1933819"></a>

## llvm::isShiftedUInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 310 · function

```
bool llvm::isShiftedUInt(uint64_t x)
```

AST · строки 310–312

```
311 Возвращает isUInt<N+S>(x) && (x % (1<<S) == 0)
```

<a id="sym-1933820"></a>

## llvm::isUIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 316 · function

```
bool llvm::isUIntN(unsigned N,uint64_t x)
```

AST · строки 316–318

```
317 Возвращает x == (x & (~0ULL >> (64 - N)))
```

<a id="sym-1933821"></a>

## llvm::isIntN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 322 · function

```
bool llvm::isIntN(unsigned N,int64_t x)
```

AST · строки 322–324

```
323 Возвращает N >= 64 || (-(INT64_C(1)<<(N-1)) <= x && x < (INT64_C(1)<<(N-1)))
```

<a id="sym-1933822"></a>

## llvm::isMask_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 329 · function

```
bool llvm::isMask_32(uint32_t Value)
```

AST · строки 329–331

```
330 Возвращает Value && ((Value + 1) & Value) == 0
```

<a id="sym-1933823"></a>

## llvm::isMask_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 336 · function

```
bool llvm::isMask_64(uint64_t Value)
```

AST · строки 336–338

```
337 Возвращает Value && ((Value + 1) & Value) == 0
```

<a id="sym-1933824"></a>

## llvm::isShiftedMask_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 343 · function

```
bool llvm::isShiftedMask_32(uint32_t Value)
```

AST · строки 343–345

```
344 Возвращает Value && isMask_32((Value - 1) | Value)
```

<a id="sym-1933825"></a>

## llvm::isShiftedMask_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 349 · function

```
bool llvm::isShiftedMask_64(uint64_t Value)
```

AST · строки 349–351

```
350 Возвращает Value && isMask_64((Value - 1) | Value)
```

<a id="sym-1933826"></a>

## llvm::isPowerOf2_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 355 · function

```
bool llvm::isPowerOf2_32(uint32_t Value)
```

AST · строки 355–357

```
356 Возвращает Value && !(Value & (Value - 1))
```

<a id="sym-1933827"></a>

## llvm::isPowerOf2_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 361 · function

```
bool llvm::isPowerOf2_64(uint64_t Value)
```

AST · строки 361–363

```
362 Возвращает Value && !(Value & (Value - int64_t(1L)))
```

<a id="sym-1933828"></a>

## llvm::ByteSwap_16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 367 · function

```
uint16_t llvm::ByteSwap_16(uint16_t Value)
```

Возвращает результат sys::SwapByteOrder_16 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–369

```
368 Возвращает sys::SwapByteOrder_16(Value)
```

<a id="sym-1933829"></a>

## llvm::ByteSwap_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 373 · function

```
uint32_t llvm::ByteSwap_32(uint32_t Value)
```

Возвращает результат sys::SwapByteOrder_32 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–375

```
374 Возвращает sys::SwapByteOrder_32(Value)
```

<a id="sym-1933830"></a>

## llvm::ByteSwap_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 379 · function

```
uint64_t llvm::ByteSwap_64(uint64_t Value)
```

Возвращает результат sys::SwapByteOrder_64 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–381

```
380 Возвращает sys::SwapByteOrder_64(Value)
```

<a id="sym-1933831"></a>

## llvm::countLeadingOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 392 · function

```
std::size_t llvm::countLeadingOnes(T Value,ZeroBehavior ZB=ZB_Width)
```

AST · строки 392–397

```
393 Операция — static_assert(std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed, "Only unsigned integral types are allowed.");
396 Возвращает countLeadingZeros(~Value, ZB)
```

<a id="sym-1933832"></a>

## llvm::countTrailingOnes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 408 · function

```
std::size_t llvm::countTrailingOnes(T Value,ZeroBehavior ZB=ZB_Width)
```

AST · строки 408–413

```
409 Операция — static_assert(std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed, "Only unsigned integral types are allowed.");
412 Возвращает countTrailingZeros(~Value, ZB)
```

<a id="sym-1933833"></a>

## llvm::detail::PopulationCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 417 · function

```
unsigned llvm::detail::PopulationCounter::count(T Value)
```

AST · строки 417–428

```
419 Операция — static_assert(SizeOfT <= 4, "Not implemented!");
420 Ветка препроцессора — #if __GNUC__ >= 4
421   Возвращает __builtin_popcount(Value)
422   Ветка препроцессора — #else
423     Объявляет — uint32_t v = Value;
424     Записывает в v значение v - ((v >> 1) & 0x55555555)
425     Записывает в v значение (v & 0x33333333) + ((v >> 2) & 0x33333333)
426     Возвращает ((v + (v >> 4) & 0xF0F0F0F) * 0x1010101) >> 24
```

<a id="sym-1933834"></a>

## llvm::detail::PopulationCounter::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 432 · function

```
unsigned llvm::detail::PopulationCounter::count(T Value)
```

AST · строки 432–442

```
433 Ветка препроцессора — #if __GNUC__ >= 4
434   Возвращает __builtin_popcountll(Value)
435   Ветка препроцессора — #else
436     Объявляет — uint64_t v = Value;
437     Записывает в v значение v - ((v >> 1) & 0x5555555555555555ULL)
438     Записывает в v значение (v & 0x3333333333333333ULL) + ((v >> 2) & 0x3333333333333333ULL)
439     Записывает в v значение (v + (v >> 4)) & 0x0F0F0F0F0F0F0F0FULL
440     Возвращает unsigned((uint64_t)(v * 0x0101010101010101ULL) >> 56)
```

<a id="sym-1933835"></a>

## llvm::countPopulation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 450 · function

```
unsigned llvm::countPopulation(T Value)
```

AST · строки 450–455

```
451 Операция — static_assert(std::numeric_limits<T>::is_integer && !std::numeric_limits<T>::is_signed, "Only unsigned integral types are allowed.");
454 Возвращает detail::PopulationCounter<T, sizeof(T)>::count(Value)
```

<a id="sym-1933836"></a>

## llvm::Log2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 458 · function

```
double __cdecl llvm::Log2(double Value)
```

AST · строки 458–464

```
459 Ветка препроцессора — #if defined(__ANDROID_API__) && __ANDROID_API__ < 18
460   Возвращает __builtin_log(Value) / __builtin_log(2.0)
461   Ветка препроцессора — #else
462     Возвращает log2(Value)
```

<a id="sym-1933837"></a>

## llvm::Log2_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 469 · function

```
unsigned llvm::Log2_32(uint32_t Value)
```

AST · строки 469–471

```
470 Возвращает 31 - (unsigned)countLeadingZeros(Value)
```

<a id="sym-1933838"></a>

## llvm::Log2_64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 475 · function

```
unsigned llvm::Log2_64(uint64_t Value)
```

AST · строки 475–477

```
476 Возвращает 63 - (unsigned)countLeadingZeros(Value)
```

<a id="sym-1933839"></a>

## llvm::Log2_32_Ceil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 482 · function

```
unsigned llvm::Log2_32_Ceil(uint32_t Value)
```

AST · строки 482–484

```
483 Возвращает 32 - (unsigned)countLeadingZeros(Value - 1)
```

<a id="sym-1933840"></a>

## llvm::Log2_64_Ceil

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 488 · function

```
unsigned llvm::Log2_64_Ceil(uint64_t Value)
```

AST · строки 488–490

```
489 Возвращает 64 - (unsigned)countLeadingZeros(Value - 1)
```

<a id="sym-1933841"></a>

## llvm::GreatestCommonDivisor64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 494 · function

```
uint64_t llvm::GreatestCommonDivisor64(uint64_t A,uint64_t B)
```

AST · строки 494–501

```
495 Цикл с условием — while (B)
496   Объявляет — uint64_t T = B;
497   Записывает в B значение A % B
498   Записывает в A значение T
500 Возвращает A
```

<a id="sym-1933842"></a>

## llvm::BitsToDouble

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 505 · function

```
double llvm::BitsToDouble(uint64_t Bits)
```

AST · строки 505–512

```
506 Объявляет — union { uint64_t L; double D; } T;
510 Записывает в T.L значение Bits
511 Возвращает T.D
```

<a id="sym-1933843"></a>

## llvm::BitsToFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 516 · function

```
float llvm::BitsToFloat(uint32_t Bits)
```

AST · строки 516–523

```
517 Объявляет — union { uint32_t I; float F; } T;
521 Записывает в T.I значение Bits
522 Возвращает T.F
```

<a id="sym-1933844"></a>

## llvm::DoubleToBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 529 · function

```
uint64_t llvm::DoubleToBits(double Double)
```

AST · строки 529–536

```
530 Объявляет — union { uint64_t L; double D; } T;
534 Записывает в T.D значение Double
535 Возвращает T.L
```

<a id="sym-1933845"></a>

## llvm::FloatToBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 542 · function

```
uint32_t llvm::FloatToBits(float Float)
```

AST · строки 542–549

```
543 Объявляет — union { uint32_t I; float F; } T;
547 Записывает в T.F значение Float
548 Возвращает T.I
```

<a id="sym-1933846"></a>

## llvm::MinAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 553 · function

```
uint64_t llvm::MinAlign(uint64_t A,uint64_t B)
```

AST · строки 553–560

```
559 Возвращает (A | B) & (1 + ~(A | B))
```

<a id="sym-1933847"></a>

## llvm::alignAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 566 · function

```
uintptr_t llvm::alignAddr(const void * Addr,size_t Alignment)
```

AST · строки 566–573

```
567 Вызывает assert(Alignment && isPowerOf2_64((uint64_t)Alignment) && "Alignment is not a power of two!")
570 Вызывает assert((uintptr_t)Addr + Alignment - 1 >= (uintptr_t)Addr)
572 Возвращает (((uintptr_t)Addr + Alignment - 1) & ~(uintptr_t)(Alignment - 1))
```

<a id="sym-1933848"></a>

## llvm::alignmentAdjustment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 577 · function

```
size_t llvm::alignmentAdjustment(const void * Ptr,size_t Alignment)
```

AST · строки 577–579

```
578 Возвращает alignAddr(Ptr, Alignment) - (uintptr_t)Ptr
```

<a id="sym-1933849"></a>

## llvm::NextPowerOf2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 583 · function

```
uint64_t llvm::NextPowerOf2(uint64_t A)
```

AST · строки 583–591

```
584 Обновляет A операцией |= с (A >> 1)
585 Обновляет A операцией |= с (A >> 2)
586 Обновляет A операцией |= с (A >> 4)
587 Обновляет A операцией |= с (A >> 8)
588 Обновляет A операцией |= с (A >> 16)
589 Обновляет A операцией |= с (A >> 32)
590 Возвращает A + 1
```

<a id="sym-1933850"></a>

## llvm::PowerOf2Floor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 595 · function

```
uint64_t llvm::PowerOf2Floor(uint64_t A)
```

AST · строки 595–598

```
596 Если (!A)
596   Возвращает 0
597 Возвращает 1ull << (63 - countLeadingZeros(A, ZB_Undefined))
```

<a id="sym-1933851"></a>

## llvm::RoundUpToAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 610 · function

```
uint64_t llvm::RoundUpToAlignment(uint64_t Value,uint64_t Align)
```

AST · строки 610–612

```
611 Возвращает (Value + Align - 1) / Align * Align
```

<a id="sym-1933852"></a>

## llvm::OffsetToAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 617 · function

```
uint64_t llvm::OffsetToAlignment(uint64_t Value,uint64_t Align)
```

AST · строки 617–619

```
618 Возвращает RoundUpToAlignment(Value, Align) - Value
```

<a id="sym-1933853"></a>

## llvm::SignExtend32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 623 · function

```
int32_t llvm::SignExtend32(uint32_t x)
```

AST · строки 623–625

```
624 Возвращает int32_t(x << (32 - B)) >> (32 - B)
```

<a id="sym-1933854"></a>

## llvm::SignExtend32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 629 · function

```
int32_t llvm::SignExtend32(uint32_t X,unsigned B)
```

AST · строки 629–631

```
630 Возвращает int32_t(X << (32 - B)) >> (32 - B)
```

<a id="sym-1933855"></a>

## llvm::SignExtend64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 635 · function

```
int64_t llvm::SignExtend64(uint64_t x)
```

AST · строки 635–637

```
636 Возвращает int64_t(x << (64 - B)) >> (64 - B)
```

<a id="sym-1933856"></a>

## llvm::SignExtend64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MathExtras.h, строка 641 · function

```
int64_t llvm::SignExtend64(uint64_t X,unsigned B)
```

AST · строки 641–643

```
642 Возвращает int64_t(X << (64 - B)) >> (64 - B)
```

<a id="sym-1933857"></a>

## llvm::sys::MemoryBlock::MemoryBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 31 · function

```
llvm::sys::MemoryBlock::MemoryBlock()
```

AST · строки 31–31

```
31 Инициализирует — : Address(nullptr), Size(0)
31 Пустое тело функции.
```

<a id="sym-1933858"></a>

## llvm::sys::MemoryBlock::MemoryBlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 32 · function

```
llvm::sys::MemoryBlock::MemoryBlock(void * addr,size_t size)
```

AST · строки 32–32

```
32 Инициализирует — : Address(addr), Size(size)
32 Пустое тело функции.
```

<a id="sym-1933859"></a>

## llvm::sys::MemoryBlock::base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 33 · function

```
void * llvm::sys::MemoryBlock::base() const
```

AST · строки 33–33

```
33 Возвращает Address
```

<a id="sym-1933860"></a>

## llvm::sys::MemoryBlock::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 34 · function

```
size_t llvm::sys::MemoryBlock::size() const
```

AST · строки 34–34

```
34 Возвращает Size
```

<a id="sym-1933861"></a>

## llvm::sys::Memory::allocateMappedMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 77 · prototype

```
MemoryBlock llvm::sys::Memory::allocateMappedMemory(size_t NumBytes,const MemoryBlock * const NearBlock,unsigned Flags,std::error_code & EC)
```

Комментарий исходника

```
This method allocates a block of memory that is suitable for loading
dynamically generated code (e.g. JIT). An attempt to allocate
\p NumBytes bytes of virtual memory is made.
\p NearBlock may point to an existing allocation in which case
an attempt is made to allocate more memory near the existing block.
The actual allocated address is not guaranteed to be near the requested
address.
\p Flags is used to set the initial protection flags for the block
of the memory.
\p EC [out] returns an object describing any error that occurs.

This method may allocate more than the number of bytes requested.  The
actual number of bytes allocated is indicated in the returned
MemoryBlock.

The start of the allocated block must be aligned with the
system allocation granularity (64K on Windows, page size on Linux).
If the address following \p NearBlock is not so aligned, it will be
rounded up to the next allocation granularity boundary.

\r a non-null MemoryBlock if the function was successful,
otherwise a null MemoryBlock is with \p EC describing the error.

@brief Allocate mapped memory.
```

<a id="sym-1933862"></a>

## llvm::sys::Memory::releaseMappedMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 91 · prototype

```
std::error_code llvm::sys::Memory::releaseMappedMemory(MemoryBlock & Block)
```

Комментарий исходника

```
This method releases a block of memory that was allocated with the
allocateMappedMemory method. It should not be used to release any
memory block allocated any other way.
\p Block describes the memory to be released.

\r error_success if the function was successful, or an error_code
describing the failure if an error occurred.

@brief Release mapped memory.
```

<a id="sym-1933863"></a>

## llvm::sys::Memory::protectMappedMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 108 · prototype

```
std::error_code llvm::sys::Memory::protectMappedMemory(const MemoryBlock & Block,unsigned Flags)
```

Комментарий исходника

```
This method sets the protection flags for a block of memory to the
state specified by /p Flags.  The behavior is not specified if the
memory was not allocated using the allocateMappedMemory method.
\p Block describes the memory block to be protected.
\p Flags specifies the new protection state to be assigned to the block.
\p ErrMsg [out] returns a string describing any error that occurred.

If \p Flags is MF_WRITE, the actual behavior varies
with the operating system (i.e. MF_READ | MF_WRITE on Windows) and the
target architecture (i.e. MF_WRITE -> MF_READ | MF_WRITE on i386).

\r error_success if the function was successful, or an error_code
describing the failure if an error occurred.

@brief Set memory protection state.
```

<a id="sym-1933864"></a>

## llvm::sys::Memory::AllocateRWX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 121 · prototype

```
MemoryBlock llvm::sys::Memory::AllocateRWX(size_t NumBytes,const MemoryBlock * NearBlock,std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
This method allocates a block of Read/Write/Execute memory that is
suitable for executing dynamically generated code (e.g. JIT). An
attempt to allocate \p NumBytes bytes of virtual memory is made.
\p NearBlock may point to an existing allocation in which case
an attempt is made to allocate more memory near the existing block.

On success, this returns a non-null memory block, otherwise it returns
a null memory block and fills in *ErrMsg.

@brief Allocate Read/Write/Execute memory.
```

<a id="sym-1933865"></a>

## llvm::sys::Memory::ReleaseRWX

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 132 · prototype

```
bool llvm::sys::Memory::ReleaseRWX(MemoryBlock & block,std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
This method releases a block of Read/Write/Execute memory that was
allocated with the AllocateRWX method. It should not be used to
release any memory block allocated any other way.

On success, this returns false, otherwise it returns true and fills
in *ErrMsg.
@brief Release Read/Write/Execute memory.
```

<a id="sym-1933866"></a>

## llvm::sys::Memory::InvalidateInstructionCache

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 138 · prototype

```
void llvm::sys::Memory::InvalidateInstructionCache(const void * Addr,size_t Len)
```

Комментарий исходника

```
InvalidateInstructionCache - Before the JIT can run a block of code
that has been emitted it must invalidate the instruction cache on some
platforms.
```

<a id="sym-1933867"></a>

## llvm::sys::Memory::setExecutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 143 · prototype

```
bool llvm::sys::Memory::setExecutable(MemoryBlock & M,std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
setExecutable - Before the JIT can run a block of code, it has to be
given read and executable privilege. Return true if it is already r-x
or the system is able to change its previlege.
```

<a id="sym-1933868"></a>

## llvm::sys::Memory::setWritable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 148 · prototype

```
bool llvm::sys::Memory::setWritable(MemoryBlock & M,std::string * ErrMsg=nullptr)
```

Комментарий исходника

```
setWritable - When adding to a block of code, the JIT may need
to mark a block of code as RW since the protections are on page
boundaries, and the JIT internal allocations are not page aligned.
```

<a id="sym-1933869"></a>

## llvm::sys::Memory::setRangeExecutable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 152 · prototype

```
bool llvm::sys::Memory::setRangeExecutable(const void * Addr,size_t Size)
```

Комментарий исходника

```
setRangeExecutable - Mark the page containing a range of addresses
as executable.
```

<a id="sym-1933870"></a>

## llvm::sys::Memory::setRangeWritable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Memory.h, строка 156 · prototype

```
bool llvm::sys::Memory::setRangeWritable(const void * Addr,size_t Size)
```

Комментарий исходника

```
setRangeWritable - Mark the page containing a range of addresses
as writable.
```

<a id="sym-1933871"></a>

## llvm::MemoryBuffer::MemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 41 · prototype

```
llvm::MemoryBuffer::MemoryBuffer(const MemoryBuffer &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933872"></a>

## llvm::MemoryBuffer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 42 · prototype

```
MemoryBuffer & llvm::MemoryBuffer::operator =(const MemoryBuffer &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933873"></a>

## llvm::MemoryBuffer::MemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 44 · function

```
llvm::MemoryBuffer::MemoryBuffer()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1933874"></a>

## llvm::MemoryBuffer::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 45 · prototype

```
void llvm::MemoryBuffer::init(const char * BufStart,const char * BufEnd,bool RequiresNullTerminator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933875"></a>

## llvm::MemoryBuffer::~MemoryBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 48 · prototype

```
llvm::MemoryBuffer::~MemoryBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933876"></a>

## llvm::MemoryBuffer::getBufferStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 50 · function

```
const char * llvm::MemoryBuffer::getBufferStart() const
```

AST · строки 50–50

```
50 Возвращает BufferStart
```

<a id="sym-1933877"></a>

## llvm::MemoryBuffer::getBufferEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 51 · function

```
const char * llvm::MemoryBuffer::getBufferEnd() const
```

AST · строки 51–51

```
51 Возвращает BufferEnd
```

<a id="sym-1933878"></a>

## llvm::MemoryBuffer::getBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 52 · function

```
size_t llvm::MemoryBuffer::getBufferSize() const
```

AST · строки 52–52

```
52 Возвращает BufferEnd-BufferStart
```

<a id="sym-1933879"></a>

## llvm::MemoryBuffer::getBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 54 · function

```
StringRef llvm::MemoryBuffer::getBuffer() const
```

AST · строки 54–56

```
55 Возвращает StringRef(BufferStart, getBufferSize())
```

<a id="sym-1933880"></a>

## llvm::MemoryBuffer::getBufferIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 60 · function

```
const char * llvm::MemoryBuffer::getBufferIdentifier() const
```

AST · строки 60–62

```
61 Возвращает "Unknown buffer"
```

<a id="sym-1933881"></a>

## llvm::MemoryBuffer::getFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 73 · prototype

```
ErrorOr<std::unique_ptr<MemoryBuffer>> llvm::MemoryBuffer::getFile(const Twine & Filename,int64_t FileSize=-1,bool RequiresNullTerminator=true,bool IsVolatileSize=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933882"></a>

## llvm::MemoryBuffer::getOpenFileSlice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 80 · prototype

```
ErrorOr<std::unique_ptr<MemoryBuffer>> llvm::MemoryBuffer::getOpenFileSlice(int FD,const Twine & Filename,uint64_t MapSize,int64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933883"></a>

## llvm::MemoryBuffer::getOpenFile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 90 · prototype

```
ErrorOr<std::unique_ptr<MemoryBuffer>> llvm::MemoryBuffer::getOpenFile(int FD,const Twine & Filename,uint64_t FileSize,bool RequiresNullTerminator=true,bool IsVolatileSize=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933884"></a>

## llvm::MemoryBuffer::getMemBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 96 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::MemoryBuffer::getMemBuffer(StringRef InputData,StringRef BufferName="",bool RequiresNullTerminator=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933885"></a>

## llvm::MemoryBuffer::getMemBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 100 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::MemoryBuffer::getMemBuffer(MemoryBufferRef Ref,bool RequiresNullTerminator=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933886"></a>

## llvm::MemoryBuffer::getMemBufferCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 105 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::MemoryBuffer::getMemBufferCopy(StringRef InputData,const Twine & BufferName="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1933887"></a>

## llvm::MemoryBuffer::getNewMemBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 111 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::MemoryBuffer::getNewMemBuffer(size_t Size,StringRef BufferName="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1933888"></a>

## llvm::MemoryBuffer::getNewUninitMemBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 117 · prototype

```
std::unique_ptr<MemoryBuffer> llvm::MemoryBuffer::getNewUninitMemBuffer(size_t Size,const Twine & BufferName="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1933889"></a>

## llvm::MemoryBuffer::getSTDIN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 120 · prototype

```
ErrorOr<std::unique_ptr<MemoryBuffer>> llvm::MemoryBuffer::getSTDIN()
```

Комментарий исходника

```
Read all of stdin into a file buffer, and return it.
```

<a id="sym-1933890"></a>

## llvm::MemoryBuffer::getFileOrSTDIN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 125 · prototype

```
ErrorOr<std::unique_ptr<MemoryBuffer>> llvm::MemoryBuffer::getFileOrSTDIN(const Twine & Filename,int64_t FileSize=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933891"></a>

## llvm::MemoryBuffer::getFileSlice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 129 · prototype

```
ErrorOr<std::unique_ptr<MemoryBuffer>> llvm::MemoryBuffer::getFileSlice(const Twine & Filename,uint64_t MapSize,uint64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933892"></a>

## llvm::MemoryBuffer::getBufferKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 143 · prototype

```
BufferKind llvm::MemoryBuffer::getBufferKind() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933893"></a>

## llvm::MemoryBuffer::getMemBufferRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 145 · prototype

```
MemoryBufferRef llvm::MemoryBuffer::getMemBufferRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933894"></a>

## llvm::MemoryBufferRef::MemoryBufferRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 153 · function

```
llvm::MemoryBufferRef::MemoryBufferRef()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1933895"></a>

## llvm::MemoryBufferRef::MemoryBufferRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 154 · function

```
llvm::MemoryBufferRef::MemoryBufferRef(StringRef Buffer,StringRef Identifier)
```

AST · строки 154–155

```
155 Инициализирует — : Buffer(Buffer), Identifier(Identifier)
155 Пустое тело функции.
```

<a id="sym-1933896"></a>

## llvm::MemoryBufferRef::getBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 157 · function

```
StringRef llvm::MemoryBufferRef::getBuffer() const
```

AST · строки 157–157

```
157 Возвращает Buffer
```

<a id="sym-1933897"></a>

## llvm::MemoryBufferRef::getBufferIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 159 · function

```
StringRef llvm::MemoryBufferRef::getBufferIdentifier() const
```

AST · строки 159–159

```
159 Возвращает Identifier
```

<a id="sym-1933898"></a>

## llvm::MemoryBufferRef::getBufferStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 161 · function

```
const char * llvm::MemoryBufferRef::getBufferStart() const
```

Возвращает результат Buffer.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает Buffer.begin()
```

<a id="sym-1933899"></a>

## llvm::MemoryBufferRef::getBufferEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 162 · function

```
const char * llvm::MemoryBufferRef::getBufferEnd() const
```

Возвращает результат Buffer.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает Buffer.end()
```

<a id="sym-1933900"></a>

## llvm::MemoryBufferRef::getBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryBuffer.h, строка 163 · function

```
size_t llvm::MemoryBufferRef::getBufferSize() const
```

Возвращает результат Buffer.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает Buffer.size()
```

<a id="sym-1933901"></a>

## llvm::MemoryObject::~MemoryObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryObject.h, строка 30 · prototype

```
llvm::MemoryObject::~MemoryObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933902"></a>

## llvm::MemoryObject::getExtent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryObject.h, строка 36 · prototype

```
uint64_t llvm::MemoryObject::getExtent() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933903"></a>

## llvm::MemoryObject::readBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryObject.h, строка 47 · prototype

```
uint64_t llvm::MemoryObject::readBytes(uint8_t * Buf,uint64_t Size,uint64_t Address) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933904"></a>

## llvm::MemoryObject::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryObject.h, строка 56 · prototype

```
const uint8_t * llvm::MemoryObject::getPointer(uint64_t address,uint64_t size) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933905"></a>

## llvm::MemoryObject::isValidAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MemoryObject.h, строка 63 · prototype

```
bool llvm::MemoryObject::isValidAddress(uint64_t address) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1933906"></a>

## llvm::sys::MutexImpl::MutexImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 37 · prototype

```
llvm::sys::MutexImpl::MutexImpl(bool recursive=true)
```

Комментарий исходника

```
Initializes the lock but doesn't acquire it. if \p recursive is set
to false, the lock will not be recursive which makes it cheaper but
also more likely to deadlock (same thread can't acquire more than
once).
@brief Default Constructor.
```

<a id="sym-1933907"></a>

## llvm::sys::MutexImpl::~MutexImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 41 · prototype

```
llvm::sys::MutexImpl::~MutexImpl()
```

Комментарий исходника

```
Releases and removes the lock
@brief Destructor
```

<a id="sym-1933908"></a>

## llvm::sys::MutexImpl::acquire

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 52 · prototype

```
bool llvm::sys::MutexImpl::acquire()
```

Комментарий исходника

```
Attempts to unconditionally acquire the lock. If the lock is held by
another thread, this method will wait until it can acquire the lock.
@returns false if any kind of error occurs, true otherwise.
@brief Unconditionally acquire the lock.
```

<a id="sym-1933909"></a>

## llvm::sys::MutexImpl::release

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 59 · prototype

```
bool llvm::sys::MutexImpl::release()
```

Комментарий исходника

```
Attempts to release the lock. If the lock is held by the current
thread, the lock is released allowing other threads to acquire the
lock.
@returns false if any kind of error occurs, true otherwise.
@brief Unconditionally release the lock.
```

<a id="sym-1933910"></a>

## llvm::sys::MutexImpl::tryacquire

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 67 · prototype

```
bool llvm::sys::MutexImpl::tryacquire()
```

Комментарий исходника

```
Attempts to acquire the lock without blocking. If the lock is not
available, this function returns false quickly (without blocking). If
the lock is available, it is acquired.
@returns false if any kind of error occurs or the lock is not
available, true otherwise.
@brief Try to acquire the lock.
```

<a id="sym-1933911"></a>

## llvm::sys::MutexImpl::MutexImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 85 · prototype

```
llvm::sys::MutexImpl::MutexImpl(const MutexImpl &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933912"></a>

## llvm::sys::MutexImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 86 · prototype

```
void llvm::sys::MutexImpl::operator =(const MutexImpl &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933913"></a>

## llvm::sys::SmartMutex::SmartMutex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 100 · function

```
llvm::sys::SmartMutex::SmartMutex(bool rec=true)
```

AST · строки 100–101

```
100 Инициализирует — : impl(rec), acquired(0), recursive(rec)
101 Пустое тело функции.
```

<a id="sym-1933914"></a>

## llvm::sys::SmartMutex::lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 103 · function

```
bool llvm::sys::SmartMutex::lock()
```

AST · строки 103–114

```
104 Если (!mt_only || llvm_is_multithreaded())
105   Возвращает impl.acquire()
106 Иначе
110   Вызывает assert((recursive || acquired == 0) && "Lock already acquired!!")
111   Операция — ++acquired
112   Возвращает true
```

<a id="sym-1933915"></a>

## llvm::sys::SmartMutex::unlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 116 · function

```
bool llvm::sys::SmartMutex::unlock()
```

AST · строки 116–128

```
117 Если (!mt_only || llvm_is_multithreaded())
118   Возвращает impl.release()
119 Иначе
123   Вызывает assert(((recursive && acquired) || (acquired == 1)) && "Lock not acquired before release!")
125   Операция — --acquired
126   Возвращает true
```

<a id="sym-1933916"></a>

## llvm::sys::SmartMutex::try_lock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 130 · function

```
bool llvm::sys::SmartMutex::try_lock()
```

AST · строки 130–134

```
131 Если (!mt_only || llvm_is_multithreaded())
132   Возвращает impl.tryacquire()
133 Иначе
133   Возвращает true
```

<a id="sym-1933917"></a>

## llvm::sys::SmartMutex::SmartMutex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 137 · prototype

```
llvm::sys::SmartMutex::SmartMutex(const SmartMutex<mt_only> & original)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933918"></a>

## llvm::sys::SmartMutex::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 138 · prototype

```
void llvm::sys::SmartMutex::operator =(const SmartMutex<mt_only> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933919"></a>

## llvm::sys::SmartScopedLock::SmartScopedLock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 149 · function

```
llvm::sys::SmartScopedLock::SmartScopedLock(SmartMutex<mt_only> & m)
```

AST · строки 149–151

```
149 Инициализирует — : mtx(m)
150 Вызывает mtx.lock()
```

<a id="sym-1933920"></a>

## llvm::sys::SmartScopedLock::~SmartScopedLock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Mutex.h, строка 153 · function

```
llvm::sys::SmartScopedLock::~SmartScopedLock()
```

Передаёт управление mtx.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–155

```
154 Вызывает mtx.unlock()
```

<a id="sym-1933921"></a>

## llvm::MutexGuard::MutexGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MutexGuard.h, строка 29 · prototype

```
llvm::MutexGuard::MutexGuard(const MutexGuard &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1933922"></a>

## llvm::MutexGuard::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MutexGuard.h, строка 30 · prototype

```
void llvm::MutexGuard::operator =(const MutexGuard &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1933923"></a>

## llvm::MutexGuard::MutexGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MutexGuard.h, строка 32 · function

```
llvm::MutexGuard::MutexGuard(sys::Mutex & m)
```

AST · строки 32–32

```
32 Инициализирует — : M(m)
32 Вызывает M.lock()
```

<a id="sym-1933924"></a>

## llvm::MutexGuard::~MutexGuard

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MutexGuard.h, строка 33 · function

```
llvm::MutexGuard::~MutexGuard()
```

Передаёт управление M.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает M.unlock()
```

<a id="sym-1933925"></a>

## llvm::MutexGuard::holds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/MutexGuard.h, строка 37 · function

```
bool llvm::MutexGuard::holds(const sys::Mutex & lock) const
```

AST · строки 37–37

```
37 Возвращает &M == &lock
```

<a id="sym-1933926"></a>

## llvm::OnDiskChainedHashTableGenerator::Item::Item

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 67 · function

```
llvm::OnDiskChainedHashTableGenerator::Item::Item(typename Info::key_type_ref Key,typename Info::data_type_ref Data,Info & InfoObj)
```

AST · строки 67–69

```
69 Инициализирует — : Key(Key), Data(Data), Next(nullptr), Hash(InfoObj.ComputeHash(Key))
69 Пустое тело функции.
```

<a id="sym-1933927"></a>

## llvm::OnDiskChainedHashTableGenerator::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 88 · function

```
void llvm::OnDiskChainedHashTableGenerator::insert(Bucket * Buckets,size_t Size,Item * E)
```

AST · строки 88–93

```
89 Объявляет — Bucket &B = Buckets[E->Hash & (Size - 1)];
90 Записывает в E->Next значение B.Head
91 Операция — ++B.Length
92 Записывает в B.Head значение E
```

<a id="sym-1933928"></a>

## llvm::OnDiskChainedHashTableGenerator::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 96 · function

```
void llvm::OnDiskChainedHashTableGenerator::resize(size_t NewSize)
```

AST · строки 96–113

```
98 Объявляет — Bucket* NewBuckets = new Bucket[NewSize];
99 Вызывает std::memset(NewBuckets, 0, NewSize * sizeof(Bucket))
102 Цикл — for (size_t I = 0; I < NumBuckets; ++I)
103   Цикл — for (Item *E = Buckets[I].Head; E;)
104     Объявляет — Item *N = E->Next;
105     Записывает в E->Next значение nullptr
106     Вызывает insert(NewBuckets, NewSize, E)
107     Записывает в E значение N
110 Операция — delete[] Buckets
111 Записывает в NumBuckets значение NewSize
112 Записывает в Buckets значение NewBuckets
```

<a id="sym-1933929"></a>

## llvm::OnDiskChainedHashTableGenerator::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 117 · function

```
void llvm::OnDiskChainedHashTableGenerator::insert(typename Info::key_type_ref Key,typename Info::data_type_ref Data)
```

AST · строки 117–121

```
119 Объявляет — Info InfoObj;
120 Вызывает insert(Key, Data, InfoObj)
```

<a id="sym-1933930"></a>

## llvm::OnDiskChainedHashTableGenerator::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 126 · function

```
void llvm::OnDiskChainedHashTableGenerator::insert(typename Info::key_type_ref Key,typename Info::data_type_ref Data,Info & InfoObj)
```

AST · строки 126–133

```
129 Операция — ++NumEntries
130 Если (4 * NumEntries >= 3 * NumBuckets)
131   Вызывает resize(NumBuckets * 2)
132 Вызывает insert(Buckets, NumBuckets, new (BA.Allocate()) Item(Key, Data, InfoObj))
```

<a id="sym-1933931"></a>

## llvm::OnDiskChainedHashTableGenerator::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 136 · function

```
offset_type llvm::OnDiskChainedHashTableGenerator::Emit(raw_ostream & Out)
```

AST · строки 136–139

```
137 Объявляет — Info InfoObj;
138 Возвращает Emit(Out, InfoObj)
```

<a id="sym-1933932"></a>

## llvm::OnDiskChainedHashTableGenerator::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 144 · function

```
offset_type llvm::OnDiskChainedHashTableGenerator::Emit(raw_ostream & Out,Info & InfoObj)
```

AST · строки 144–186

```
145 Объявляет — using namespace llvm::support;
146 Объявляет — endian::Writer<little> LE(Out);
149 Цикл — for (offset_type I = 0; I < NumBuckets; ++I)
150   Объявляет — Bucket &B = Buckets[I];
151   Если (!B.Head)
152     Переходит к следующей итерации — continue;
155   Записывает в B.Off значение Out.tell()
156   Вызывает assert(B.Off && "Cannot write a bucket at offset 0. Please add padding.")
159   Вызывает LE.write<uint16_t>(B.Length)
160   Вызывает assert(B.Length != 0 && "Bucket has a head but zero length?")
163   Цикл — for (Item *I = B.Head; I; I = I->Next)
164     Вызывает LE.write<typename Info::hash_value_type>(I->Hash)
165     Объявляет — const std::pair<offset_type, offset_type> &Len = InfoObj.EmitKeyDataLength(Out, I->Key, I->Data);
167     Вызывает InfoObj.EmitKey(Out, I->Key, Len.first)
168     Вызывает InfoObj.EmitData(Out, I->Key, I->Data, Len.second)
173 Объявляет — offset_type TableOff = Out.tell();
174 Объявляет — uint64_t N = llvm::OffsetToAlignment(TableOff, alignOf<offset_type>());
175 Обновляет TableOff операцией += с N
176 Цикл с условием — while (N--)
177   Вызывает LE.write<uint8_t>(0)
180 Вызывает LE.write<offset_type>(NumBuckets)
181 Вызывает LE.write<offset_type>(NumEntries)
182 Цикл — for (offset_type I = 0; I < NumBuckets; ++I)
183   Вызывает LE.write<offset_type>(Buckets[I].Off)
185 Возвращает TableOff
```

<a id="sym-1933933"></a>

## llvm::OnDiskChainedHashTableGenerator::OnDiskChainedHashTableGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 188 · function

```
llvm::OnDiskChainedHashTableGenerator::OnDiskChainedHashTableGenerator()
```

AST · строки 188–197

```
189 Записывает в NumEntries значение 0
190 Записывает в NumBuckets значение 64
194 Записывает в Buckets значение new Bucket[NumBuckets]
195 Вызывает std::memset(Buckets, 0, NumBuckets * sizeof(Bucket))
```

<a id="sym-1933934"></a>

## llvm::OnDiskChainedHashTableGenerator::~OnDiskChainedHashTableGenerator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 199 · function

```
llvm::OnDiskChainedHashTableGenerator::~OnDiskChainedHashTableGenerator()
```

AST · строки 199–199

```
199 Операция — delete[] Buckets
```

<a id="sym-1933935"></a>

## llvm::OnDiskChainedHashTable::OnDiskChainedHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 254 · function

```
llvm::OnDiskChainedHashTable::OnDiskChainedHashTable(offset_type NumBuckets,offset_type NumEntries,const unsigned char * Buckets,const unsigned char * Base,const Info & InfoObj=Info ())
```

AST · строки 254–262

```
258 Инициализирует — : NumBuckets(NumBuckets), NumEntries(NumEntries), Buckets(Buckets), Base(Base), InfoObj(InfoObj)
260 Вызывает assert((reinterpret_cast<uintptr_t>(Buckets) & 0x3) == 0 && "'buckets' must have a 4-byte alignment")
```

<a id="sym-1933936"></a>

## llvm::OnDiskChainedHashTable::getNumBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 264 · function

```
offset_type llvm::OnDiskChainedHashTable::getNumBuckets() const
```

AST · строки 264–264

```
264 Возвращает NumBuckets
```

<a id="sym-1933937"></a>

## llvm::OnDiskChainedHashTable::getNumEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 265 · function

```
offset_type llvm::OnDiskChainedHashTable::getNumEntries() const
```

AST · строки 265–265

```
265 Возвращает NumEntries
```

<a id="sym-1933938"></a>

## llvm::OnDiskChainedHashTable::getBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 266 · function

```
const unsigned char * llvm::OnDiskChainedHashTable::getBase() const
```

AST · строки 266–266

```
266 Возвращает Base
```

<a id="sym-1933939"></a>

## llvm::OnDiskChainedHashTable::getBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 267 · function

```
const unsigned char * llvm::OnDiskChainedHashTable::getBuckets() const
```

AST · строки 267–267

```
267 Возвращает Buckets
```

<a id="sym-1933940"></a>

## llvm::OnDiskChainedHashTable::isEmpty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 269 · function

```
bool llvm::OnDiskChainedHashTable::isEmpty() const
```

Результат определяет оператор == для левого операнда NumEntries и правого операнда 0.

AST · строки 269–269

```
269 Возвращает NumEntries == 0
```

<a id="sym-1933941"></a>

## llvm::OnDiskChainedHashTable::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 278 · function

```
llvm::OnDiskChainedHashTable::iterator::iterator()
```

AST · строки 278–278

```
278 Инициализирует — : Data(nullptr), Len(0)
278 Пустое тело функции.
```

<a id="sym-1933942"></a>

## llvm::OnDiskChainedHashTable::iterator::iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 279 · function

```
llvm::OnDiskChainedHashTable::iterator::iterator(const internal_key_type K,const unsigned char * D,offset_type L,Info * InfoObj)
```

AST · строки 279–281

```
281 Инициализирует — : Key(K), Data(D), Len(L), InfoObj(InfoObj)
281 Пустое тело функции.
```

<a id="sym-1933943"></a>

## llvm::OnDiskChainedHashTable::iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 283 · function

```
data_type llvm::OnDiskChainedHashTable::iterator::operator *() const
```

Возвращает результат InfoObj->ReadData с аргументами Key, Data, Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает InfoObj->ReadData(Key, Data, Len)
```

<a id="sym-1933944"></a>

## llvm::OnDiskChainedHashTable::iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 284 · function

```
bool llvm::OnDiskChainedHashTable::iterator::operator ==(const iterator & X) const
```

Результат определяет оператор == для левого операнда X.Data и правого операнда Data.

AST · строки 284–284

```
284 Возвращает X.Data == Data
```

<a id="sym-1933945"></a>

## llvm::OnDiskChainedHashTable::iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 285 · function

```
bool llvm::OnDiskChainedHashTable::iterator::operator !=(const iterator & X) const
```

Результат определяет оператор != для левого операнда X.Data и правого операнда Data.

AST · строки 285–285

```
285 Возвращает X.Data != Data
```

<a id="sym-1933946"></a>

## llvm::OnDiskChainedHashTable::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 289 · function

```
iterator llvm::OnDiskChainedHashTable::find(const external_key_type & EKey,Info * InfoPtr=nullptr)
```

AST · строки 289–293

```
290 Объявляет — const internal_key_type &IKey = InfoObj.GetInternalKey(EKey);
291 Объявляет — hash_value_type KeyHash = InfoObj.ComputeHash(IKey);
292 Возвращает find_hashed(IKey, KeyHash, InfoPtr)
```

<a id="sym-1933947"></a>

## llvm::OnDiskChainedHashTable::find_hashed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 296 · function

```
iterator llvm::OnDiskChainedHashTable::find_hashed(const internal_key_type & IKey,hash_value_type KeyHash,Info * InfoPtr=nullptr)
```

AST · строки 296–347

```
298 Объявляет — using namespace llvm::support;
300 Если (!InfoPtr)
301   Записывает в InfoPtr значение &InfoObj
304 Объявляет — offset_type Idx = KeyHash & (NumBuckets - 1);
305 Объявляет — const unsigned char *Bucket = Buckets + sizeof(offset_type) * Idx;
307 Объявляет — offset_type Offset = endian::readNext<offset_type, little, aligned>(Bucket);
308 Если (Offset == 0)
309   Возвращает iterator()
310 Объявляет — const unsigned char *Items = Base + Offset;
314 Объявляет — unsigned Len = endian::readNext<uint16_t, little, unaligned>(Items);
316 Цикл — for (unsigned i = 0; i < Len; ++i)
318   Объявляет — hash_value_type ItemHash = endian::readNext<hash_value_type, little, unaligned>(Items);
322   Объявляет — const std::pair<offset_type, offset_type> &L = Info::ReadKeyDataLength(Items);
324   Объявляет — offset_type ItemLen = L.first + L.second;
327   Если (ItemHash != KeyHash)
328     Обновляет Items операцией += с ItemLen
329     Переходит к следующей итерации — continue;
333   Объявляет — const internal_key_type &X = InfoPtr->ReadKey((const unsigned char *const)Items, L.first);
337   Если (!InfoPtr->EqualKey(X, IKey))
338     Обновляет Items операцией += с ItemLen
339     Переходит к следующей итерации — continue;
343   Возвращает iterator(X, Items + L.first, L.second, InfoPtr)
346 Возвращает iterator()
```

<a id="sym-1933948"></a>

## llvm::OnDiskChainedHashTable::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 349 · function

```
iterator llvm::OnDiskChainedHashTable::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает iterator()
```

<a id="sym-1933949"></a>

## llvm::OnDiskChainedHashTable::getInfoObj

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 351 · function

```
Info & llvm::OnDiskChainedHashTable::getInfoObj()
```

Границы Ctags · строки 351–351

```
351 Возвращает InfoObj
```

<a id="sym-1933950"></a>

## llvm::OnDiskChainedHashTable::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 362 · function

```
OnDiskChainedHashTable * llvm::OnDiskChainedHashTable::Create(const unsigned char * Buckets,const unsigned char * const Base,const Info & InfoObj=Info ())
```

AST · строки 362–376

```
365 Объявляет — using namespace llvm::support;
366 Вызывает assert(Buckets > Base)
367 Вызывает assert((reinterpret_cast<uintptr_t>(Buckets) & 0x3) == 0 && "buckets should be 4-byte aligned.")
370 Объявляет — offset_type NumBuckets = endian::readNext<offset_type, little, aligned>(Buckets);
372 Объявляет — offset_type NumEntries = endian::readNext<offset_type, little, aligned>(Buckets);
374 Возвращает new OnDiskChainedHashTable<Info>(NumBuckets, NumEntries, Buckets, Base, InfoObj)
```

<a id="sym-1933951"></a>

## llvm::OnDiskIterableChainedHashTable::OnDiskIterableChainedHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 394 · function

```
llvm::OnDiskIterableChainedHashTable::OnDiskIterableChainedHashTable(offset_type NumBuckets,offset_type NumEntries,const unsigned char * Buckets,const unsigned char * Payload,const unsigned char * Base,const Info & InfoObj=Info ())
```

AST · строки 394–400

```
399 Инициализирует — : base_type(NumBuckets, NumEntries, Buckets, Base, InfoObj), Payload(Payload)
400 Пустое тело функции.
```

<a id="sym-1933952"></a>

## llvm::OnDiskIterableChainedHashTable::key_iterator::key_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 412 · function

```
llvm::OnDiskIterableChainedHashTable::key_iterator::key_iterator(const unsigned char * const Ptr,offset_type NumEntries,Info * InfoObj)
```

AST · строки 412–415

```
414 Инициализирует — : Ptr(Ptr), NumItemsInBucketLeft(0), NumEntriesLeft(NumEntries), InfoObj(InfoObj)
415 Пустое тело функции.
```

<a id="sym-1933953"></a>

## llvm::OnDiskIterableChainedHashTable::key_iterator::key_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 416 · function

```
llvm::OnDiskIterableChainedHashTable::key_iterator::key_iterator()
```

AST · строки 416–418

```
417 Инициализирует — : Ptr(nullptr), NumItemsInBucketLeft(0), NumEntriesLeft(0), InfoObj(0)
418 Пустое тело функции.
```

<a id="sym-1933954"></a>

## llvm::OnDiskIterableChainedHashTable::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 420 · function

```
bool llvm::OnDiskIterableChainedHashTable::operator ==(const key_iterator & X,const key_iterator & Y)
```

Результат определяет оператор == для левого операнда X.NumEntriesLeft и правого операнда Y.NumEntriesLeft.

AST · строки 420–422

```
421 Возвращает X.NumEntriesLeft == Y.NumEntriesLeft
```

<a id="sym-1933955"></a>

## llvm::OnDiskIterableChainedHashTable::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 423 · function

```
bool llvm::OnDiskIterableChainedHashTable::operator !=(const key_iterator & X,const key_iterator & Y)
```

Результат определяет оператор != для левого операнда X.NumEntriesLeft и правого операнда Y.NumEntriesLeft.

AST · строки 423–425

```
424 Возвращает X.NumEntriesLeft != Y.NumEntriesLeft
```

<a id="sym-1933956"></a>

## llvm::OnDiskIterableChainedHashTable::key_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 427 · function

```
key_iterator & llvm::OnDiskIterableChainedHashTable::key_iterator::operator ++()
```

Границы Ctags · строки 427–445

```
428 Объявляет — using namespace llvm::support;
429 Если (!NumItemsInBucketLeft)
432   Записывает в NumItemsInBucketLeft значение endian::readNext<uint16_t, little, unaligned>(Ptr)
435 Обновляет Ptr операцией += с sizeof(hash_value_type)
437 Объявляет — const std::pair<offset_type, offset_type> &L = Info::ReadKeyDataLength(Ptr);
439 Обновляет Ptr операцией += с L.first + L.second
440 Вызывает assert(NumItemsInBucketLeft)
441 Операция — --NumItemsInBucketLeft
442 Вызывает assert(NumEntriesLeft)
443 Операция — --NumEntriesLeft
444 Возвращает *this
```

<a id="sym-1933957"></a>

## llvm::OnDiskIterableChainedHashTable::key_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 446 · function

```
key_iterator llvm::OnDiskIterableChainedHashTable::key_iterator::operator ++(int)
```

AST · строки 446–448

```
447 Объявляет — key_iterator tmp = *this;
447 Операция — ++*this
447 Возвращает tmp
```

<a id="sym-1933958"></a>

## llvm::OnDiskIterableChainedHashTable::key_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 450 · function

```
value_type llvm::OnDiskIterableChainedHashTable::key_iterator::operator *() const
```

AST · строки 450–463

```
451 Объявляет — const unsigned char *LocalPtr = Ptr;
452 Если (!NumItemsInBucketLeft)
453   Обновляет LocalPtr операцией += с 2
454 Обновляет LocalPtr операцией += с sizeof(hash_value_type)
457 Объявляет — const std::pair<offset_type, offset_type> &L = Info::ReadKeyDataLength(LocalPtr);
461 Объявляет — const internal_key_type &Key = InfoObj->ReadKey(LocalPtr, L.first);
462 Возвращает InfoObj->GetExternalKey(Key)
```

<a id="sym-1933959"></a>

## llvm::OnDiskIterableChainedHashTable::key_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 466 · function

```
key_iterator llvm::OnDiskIterableChainedHashTable::key_begin()
```

AST · строки 466–468

```
467 Возвращает key_iterator(Payload, this->getNumEntries(), &this->getInfoObj())
```

<a id="sym-1933960"></a>

## llvm::OnDiskIterableChainedHashTable::key_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 469 · function

```
key_iterator llvm::OnDiskIterableChainedHashTable::key_end()
```

Возвращает результат key_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–469

```
469 Возвращает key_iterator()
```

<a id="sym-1933961"></a>

## llvm::OnDiskIterableChainedHashTable::keys

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 471 · function

```
iterator_range<key_iterator> llvm::OnDiskIterableChainedHashTable::keys()
```

AST · строки 471–473

```
472 Возвращает make_range(key_begin(), key_end())
```

<a id="sym-1933962"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::data_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 485 · function

```
llvm::OnDiskIterableChainedHashTable::data_iterator::data_iterator(const unsigned char * const Ptr,offset_type NumEntries,Info * InfoObj)
```

AST · строки 485–488

```
487 Инициализирует — : Ptr(Ptr), NumItemsInBucketLeft(0), NumEntriesLeft(NumEntries), InfoObj(InfoObj)
488 Пустое тело функции.
```

<a id="sym-1933963"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::data_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 489 · function

```
llvm::OnDiskIterableChainedHashTable::data_iterator::data_iterator()
```

AST · строки 489–491

```
490 Инициализирует — : Ptr(nullptr), NumItemsInBucketLeft(0), NumEntriesLeft(0), InfoObj(nullptr)
491 Пустое тело функции.
```

<a id="sym-1933964"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 493 · function

```
bool llvm::OnDiskIterableChainedHashTable::data_iterator::operator ==(const data_iterator & X) const
```

Результат определяет оператор == для левого операнда X.NumEntriesLeft и правого операнда NumEntriesLeft.

AST · строки 493–495

```
494 Возвращает X.NumEntriesLeft == NumEntriesLeft
```

<a id="sym-1933965"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 496 · function

```
bool llvm::OnDiskIterableChainedHashTable::data_iterator::operator !=(const data_iterator & X) const
```

Результат определяет оператор != для левого операнда X.NumEntriesLeft и правого операнда NumEntriesLeft.

AST · строки 496–498

```
497 Возвращает X.NumEntriesLeft != NumEntriesLeft
```

<a id="sym-1933966"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 500 · function

```
data_iterator & llvm::OnDiskIterableChainedHashTable::data_iterator::operator ++()
```

Границы Ctags · строки 500–518

```
501 Объявляет — using namespace llvm::support;
502 Если (!NumItemsInBucketLeft)
505   Записывает в NumItemsInBucketLeft значение endian::readNext<uint16_t, little, unaligned>(Ptr)
508 Обновляет Ptr операцией += с sizeof(hash_value_type)
510 Объявляет — const std::pair<offset_type, offset_type> &L = Info::ReadKeyDataLength(Ptr);
512 Обновляет Ptr операцией += с L.first + L.second
513 Вызывает assert(NumItemsInBucketLeft)
514 Операция — --NumItemsInBucketLeft
515 Вызывает assert(NumEntriesLeft)
516 Операция — --NumEntriesLeft
517 Возвращает *this
```

<a id="sym-1933967"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 519 · function

```
data_iterator llvm::OnDiskIterableChainedHashTable::data_iterator::operator ++(int)
```

AST · строки 519–521

```
520 Объявляет — data_iterator tmp = *this;
520 Операция — ++*this
520 Возвращает tmp
```

<a id="sym-1933968"></a>

## llvm::OnDiskIterableChainedHashTable::data_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 523 · function

```
value_type llvm::OnDiskIterableChainedHashTable::data_iterator::operator *() const
```

AST · строки 523–536

```
524 Объявляет — const unsigned char *LocalPtr = Ptr;
525 Если (!NumItemsInBucketLeft)
526   Обновляет LocalPtr операцией += с 2
527 Обновляет LocalPtr операцией += с sizeof(hash_value_type)
530 Объявляет — const std::pair<offset_type, offset_type> &L = Info::ReadKeyDataLength(LocalPtr);
534 Объявляет — const internal_key_type &Key = InfoObj->ReadKey(LocalPtr, L.first);
535 Возвращает InfoObj->ReadData(Key, LocalPtr + L.first, L.second)
```

<a id="sym-1933969"></a>

## llvm::OnDiskIterableChainedHashTable::data_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 539 · function

```
data_iterator llvm::OnDiskIterableChainedHashTable::data_begin()
```

AST · строки 539–541

```
540 Возвращает data_iterator(Payload, this->getNumEntries(), &this->getInfoObj())
```

<a id="sym-1933970"></a>

## llvm::OnDiskIterableChainedHashTable::data_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 542 · function

```
data_iterator llvm::OnDiskIterableChainedHashTable::data_end()
```

Возвращает результат data_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–542

```
542 Возвращает data_iterator()
```

<a id="sym-1933971"></a>

## llvm::OnDiskIterableChainedHashTable::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 544 · function

```
iterator_range<data_iterator> llvm::OnDiskIterableChainedHashTable::data()
```

AST · строки 544–546

```
545 Возвращает make_range(data_begin(), data_end())
```

<a id="sym-1933972"></a>

## llvm::OnDiskIterableChainedHashTable::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OnDiskHashTable.h, строка 562 · function

```
OnDiskIterableChainedHashTable * llvm::OnDiskIterableChainedHashTable::Create(const unsigned char * Buckets,const unsigned char * const Payload,const unsigned char * const Base,const Info & InfoObj=Info ())
```

AST · строки 562–575

```
564 Объявляет — using namespace llvm::support;
565 Вызывает assert(Buckets > Base)
566 Вызывает assert((reinterpret_cast<uintptr_t>(Buckets) & 0x3) == 0 && "buckets should be 4-byte aligned.")
569 Объявляет — offset_type NumBuckets = endian::readNext<offset_type, little, aligned>(Buckets);
571 Объявляет — offset_type NumEntries = endian::readNext<offset_type, little, aligned>(Buckets);
573 Возвращает new OnDiskIterableChainedHashTable<Info>( NumBuckets, NumEntries, Buckets, Payload, Base, InfoObj)
```

<a id="sym-1933973"></a>

## llvm::OptionRegistry::addOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Options.h, строка 76 · prototype

```
void llvm::OptionRegistry::addOption(void * Key,cl::Option * O)
```

Комментарий исходника

```
\brief Adds a cl::Option to the registry.

\param Key unique key for option
\param O option to map to \p Key

Allocated cl::Options are owened by the OptionRegistry and are deallocated
on destruction or removal
```

<a id="sym-1933974"></a>

## llvm::OptionRegistry::~OptionRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Options.h, строка 79 · prototype

```
llvm::OptionRegistry::~OptionRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933975"></a>

## llvm::OptionRegistry::OptionRegistry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Options.h, строка 80 · function

```
llvm::OptionRegistry::OptionRegistry()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1933976"></a>

## llvm::OptionRegistry::instance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Options.h, строка 83 · prototype

```
OptionRegistry & llvm::OptionRegistry::instance()
```

Комментарий исходника

```
\brief Returns a reference to the singleton instance.
```

<a id="sym-1933977"></a>

## llvm::OptionRegistry::registerOption

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Options.h, строка 96 · function

```
void llvm::OptionRegistry::registerOption(const char * ArgStr,const char * Desc,const ValT & InitValue)
```

AST · строки 96–101

```
98 Объявляет — cl::opt<ValT> *Option = new cl::opt<ValT>(ArgStr, cl::desc(Desc), cl::Hidden, cl::init(InitValue));
100 Вызывает instance().addOption(&detail::OptionKey<ValT, Base, Mem>::ID, Option)
```

<a id="sym-1933978"></a>

## llvm::OptionRegistry::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Options.h, строка 111 · function

```
ValT llvm::OptionRegistry::get() const
```

AST · строки 111–115

```
112 Объявляет — auto It = Options.find(&detail::OptionKey<ValT, Base, Mem>::ID);
113 Вызывает assert(It != Options.end() && "Option not in OptionRegistry")
114 Возвращает *(cl::opt<ValT> *)It->second
```

<a id="sym-1933979"></a>

## llvm::OutputBuffer::OutputBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 31 · function

```
llvm::OutputBuffer::OutputBuffer(std::vector<unsigned char> & Out,bool is64bit,bool le)
```

AST · строки 31–33

```
33 Инициализирует — : Output(Out), is64Bit(is64bit), isLittleEndian(le)
33 Пустое тело функции.
```

<a id="sym-1933980"></a>

## llvm::OutputBuffer::align

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 37 · function

```
void llvm::OutputBuffer::align(unsigned Boundary)
```

AST · строки 37–47

```
38 Вызывает assert(Boundary && (Boundary & (Boundary - 1)) == 0 && "Must align to 2^k boundary")
40 Объявляет — size_t Size = Output.size();
42 Если (Size & (Boundary - 1))
44   Объявляет — size_t Pad = Boundary - (Size & (Boundary - 1));
45   Вызывает Output.resize(Size + Pad)
```

<a id="sym-1933981"></a>

## llvm::OutputBuffer::outbyte

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 52 · function

```
void llvm::OutputBuffer::outbyte(unsigned char X)
```

Передаёт управление Output.push_back с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает Output.push_back(X)
```

<a id="sym-1933982"></a>

## llvm::OutputBuffer::outhalf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 55 · function

```
void llvm::OutputBuffer::outhalf(unsigned short X)
```

AST · строки 55–63

```
56 Если (isLittleEndian)
57   Вызывает Output.push_back(X & 255)
58   Вызывает Output.push_back(X >> 8)
59 Иначе
60   Вызывает Output.push_back(X >> 8)
61   Вызывает Output.push_back(X & 255)
```

<a id="sym-1933983"></a>

## llvm::OutputBuffer::outword

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 64 · function

```
void llvm::OutputBuffer::outword(unsigned X)
```

AST · строки 64–76

```
65 Если (isLittleEndian)
66   Вызывает Output.push_back((X >> 0) & 255)
67   Вызывает Output.push_back((X >> 8) & 255)
68   Вызывает Output.push_back((X >> 16) & 255)
69   Вызывает Output.push_back((X >> 24) & 255)
70 Иначе
71   Вызывает Output.push_back((X >> 24) & 255)
72   Вызывает Output.push_back((X >> 16) & 255)
73   Вызывает Output.push_back((X >> 8) & 255)
74   Вызывает Output.push_back((X >> 0) & 255)
```

<a id="sym-1933984"></a>

## llvm::OutputBuffer::outxword

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 77 · function

```
void llvm::OutputBuffer::outxword(uint64_t X)
```

AST · строки 77–97

```
78 Если (isLittleEndian)
79   Вызывает Output.push_back(unsigned(X >> 0) & 255)
80   Вызывает Output.push_back(unsigned(X >> 8) & 255)
81   Вызывает Output.push_back(unsigned(X >> 16) & 255)
82   Вызывает Output.push_back(unsigned(X >> 24) & 255)
83   Вызывает Output.push_back(unsigned(X >> 32) & 255)
84   Вызывает Output.push_back(unsigned(X >> 40) & 255)
85   Вызывает Output.push_back(unsigned(X >> 48) & 255)
86   Вызывает Output.push_back(unsigned(X >> 56) & 255)
87 Иначе
88   Вызывает Output.push_back(unsigned(X >> 56) & 255)
89   Вызывает Output.push_back(unsigned(X >> 48) & 255)
90   Вызывает Output.push_back(unsigned(X >> 40) & 255)
91   Вызывает Output.push_back(unsigned(X >> 32) & 255)
92   Вызывает Output.push_back(unsigned(X >> 24) & 255)
93   Вызывает Output.push_back(unsigned(X >> 16) & 255)
94   Вызывает Output.push_back(unsigned(X >> 8) & 255)
95   Вызывает Output.push_back(unsigned(X >> 0) & 255)
```

<a id="sym-1933985"></a>

## llvm::OutputBuffer::outaddr32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 98 · function

```
void llvm::OutputBuffer::outaddr32(unsigned X)
```

Передаёт управление outword с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает outword(X)
```

<a id="sym-1933986"></a>

## llvm::OutputBuffer::outaddr64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 101 · function

```
void llvm::OutputBuffer::outaddr64(uint64_t X)
```

Передаёт управление outxword с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает outxword(X)
```

<a id="sym-1933987"></a>

## llvm::OutputBuffer::outaddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 104 · function

```
void llvm::OutputBuffer::outaddr(uint64_t X)
```

AST · строки 104–109

```
105 Если (!is64Bit)
106   Вызывает outword((unsigned)X)
107 Иначе
108   Вызывает outxword(X)
```

<a id="sym-1933988"></a>

## llvm::OutputBuffer::outstring

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 110 · function

```
void llvm::OutputBuffer::outstring(const std::string & S,unsigned Length)
```

AST · строки 110–121

```
111 Объявляет — unsigned len_to_copy = static_cast<unsigned>(S.length()) < Length ? static_cast<unsigned>(S.length()) : Length;
113 Объявляет — unsigned len_to_fill = static_cast<unsigned>(S.length()) < Length ? Length - static_cast<unsigned>(S.length()) : 0;
116 Цикл — for (unsigned i = 0; i < len_to_copy; ++i)
117   Вызывает outbyte(S[i])
119 Цикл — for (unsigned i = 0; i < len_to_fill; ++i)
120   Вызывает outbyte(0)
```

<a id="sym-1933989"></a>

## llvm::OutputBuffer::fixhalf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 126 · function

```
void llvm::OutputBuffer::fixhalf(unsigned short X,unsigned Offset)
```

AST · строки 126–130

```
127 Объявляет — unsigned char *P = &Output[Offset];
128 Записывает в P[0] значение (X >> (isLittleEndian ? 0 : 8)) & 255
129 Записывает в P[1] значение (X >> (isLittleEndian ? 8 : 0)) & 255
```

<a id="sym-1933990"></a>

## llvm::OutputBuffer::fixword

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 131 · function

```
void llvm::OutputBuffer::fixword(unsigned X,unsigned Offset)
```

AST · строки 131–137

```
132 Объявляет — unsigned char *P = &Output[Offset];
133 Записывает в P[0] значение (X >> (isLittleEndian ? 0 : 24)) & 255
134 Записывает в P[1] значение (X >> (isLittleEndian ? 8 : 16)) & 255
135 Записывает в P[2] значение (X >> (isLittleEndian ? 16 : 8)) & 255
136 Записывает в P[3] значение (X >> (isLittleEndian ? 24 : 0)) & 255
```

<a id="sym-1933991"></a>

## llvm::OutputBuffer::fixxword

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 138 · function

```
void llvm::OutputBuffer::fixxword(uint64_t X,unsigned Offset)
```

AST · строки 138–148

```
139 Объявляет — unsigned char *P = &Output[Offset];
140 Записывает в P[0] значение (X >> (isLittleEndian ? 0 : 56)) & 255
141 Записывает в P[1] значение (X >> (isLittleEndian ? 8 : 48)) & 255
142 Записывает в P[2] значение (X >> (isLittleEndian ? 16 : 40)) & 255
143 Записывает в P[3] значение (X >> (isLittleEndian ? 24 : 32)) & 255
144 Записывает в P[4] значение (X >> (isLittleEndian ? 32 : 24)) & 255
145 Записывает в P[5] значение (X >> (isLittleEndian ? 40 : 16)) & 255
146 Записывает в P[6] значение (X >> (isLittleEndian ? 48 : 8)) & 255
147 Записывает в P[7] значение (X >> (isLittleEndian ? 56 : 0)) & 255
```

<a id="sym-1933992"></a>

## llvm::OutputBuffer::fixaddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 149 · function

```
void llvm::OutputBuffer::fixaddr(uint64_t X,unsigned Offset)
```

AST · строки 149–154

```
150 Если (!is64Bit)
151   Вызывает fixword((unsigned)X, Offset)
152 Иначе
153   Вызывает fixxword(X, Offset)
```

<a id="sym-1933993"></a>

## llvm::OutputBuffer::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 156 · function

```
unsigned char & llvm::OutputBuffer::operator [](unsigned Index)
```

Возвращает результат индексирования Output значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Output.

Границы Ctags · строки 156–158

```
157 Возвращает Output[Index]
```

<a id="sym-1933994"></a>

## llvm::OutputBuffer::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/OutputBuffer.h, строка 159 · function

```
const unsigned char & llvm::OutputBuffer::operator [](unsigned Index) const
```

Возвращает результат индексирования Output значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Output.

Границы Ctags · строки 159–161

```
160 Возвращает Output[Index]
```

<a id="sym-1933995"></a>

## llvm::sys::path::const_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 63 · function

```
reference llvm::sys::path::const_iterator::operator *() const
```

AST · строки 63–63

```
63 Возвращает Component
```

<a id="sym-1933996"></a>

## llvm::sys::path::const_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 64 · prototype

```
const_iterator & llvm::sys::path::const_iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-1933997"></a>

## llvm::sys::path::const_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 65 · prototype

```
const_iterator & llvm::sys::path::const_iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1933998"></a>

## llvm::sys::path::const_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 66 · prototype

```
bool llvm::sys::path::const_iterator::operator ==(const const_iterator & RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1933999"></a>

## llvm::sys::path::const_iterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 69 · prototype

```
ptrdiff_t llvm::sys::path::const_iterator::operator -(const const_iterator & RHS) const
```

Комментарий исходника

```
@brief Difference in bytes between this and RHS.
```

<a id="sym-1934000"></a>

## llvm::sys::path::reverse_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/Path.h, строка 88 · function

```
reference llvm::sys::path::reverse_iterator::operator *() const
```

AST · строки 88–88

```
88 Возвращает Component
```

