# Записи 1930001–1931000

[По модулям](README.md) · [Предыдущий том](symbols-1930.md) · [Следующий том](symbols-1932.md)

<a id="sym-1930001"></a>

## llvm::MCObjectStreamer::ChangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 99 · prototype

```
void llvm::MCObjectStreamer::ChangeSection(MCSection * Section,const MCExpr * Subsection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930002"></a>

## llvm::MCObjectStreamer::EmitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 100 · prototype

```
void llvm::MCObjectStreamer::EmitInstruction(const MCInst & Inst,const MCSubtargetInfo & STI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930003"></a>

## llvm::MCObjectStreamer::EmitInstToFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 104 · prototype

```
void llvm::MCObjectStreamer::EmitInstToFragment(const MCInst & Inst,const MCSubtargetInfo &)
```

Комментарий исходника

```
\brief Emit an instruction to a special fragment, because this instruction
can change its size during relaxation.
```

<a id="sym-1930004"></a>

## llvm::MCObjectStreamer::EmitBundleAlignMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 106 · prototype

```
void llvm::MCObjectStreamer::EmitBundleAlignMode(unsigned AlignPow2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930005"></a>

## llvm::MCObjectStreamer::EmitBundleLock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 107 · prototype

```
void llvm::MCObjectStreamer::EmitBundleLock(bool AlignToEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930006"></a>

## llvm::MCObjectStreamer::EmitBundleUnlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 108 · prototype

```
void llvm::MCObjectStreamer::EmitBundleUnlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930007"></a>

## llvm::MCObjectStreamer::EmitBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 109 · prototype

```
void llvm::MCObjectStreamer::EmitBytes(StringRef Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930008"></a>

## llvm::MCObjectStreamer::EmitValueToAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 110 · prototype

```
void llvm::MCObjectStreamer::EmitValueToAlignment(unsigned ByteAlignment,int64_t Value=0,unsigned ValueSize=1,unsigned MaxBytesToEmit=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930009"></a>

## llvm::MCObjectStreamer::EmitCodeAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 113 · prototype

```
void llvm::MCObjectStreamer::EmitCodeAlignment(unsigned ByteAlignment,unsigned MaxBytesToEmit=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930010"></a>

## llvm::MCObjectStreamer::EmitValueToOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 115 · prototype

```
bool llvm::MCObjectStreamer::EmitValueToOffset(const MCExpr * Offset,unsigned char Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930011"></a>

## llvm::MCObjectStreamer::EmitDwarfLocDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 116 · prototype

```
void llvm::MCObjectStreamer::EmitDwarfLocDirective(unsigned FileNo,unsigned Line,unsigned Column,unsigned Flags,unsigned Isa,unsigned Discriminator,StringRef FileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930012"></a>

## llvm::MCObjectStreamer::EmitDwarfAdvanceLineAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 120 · prototype

```
void llvm::MCObjectStreamer::EmitDwarfAdvanceLineAddr(int64_t LineDelta,const MCSymbol * LastLabel,const MCSymbol * Label,unsigned PointerSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930013"></a>

## llvm::MCObjectStreamer::EmitDwarfAdvanceFrameAddr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 123 · prototype

```
void llvm::MCObjectStreamer::EmitDwarfAdvanceFrameAddr(const MCSymbol * LastLabel,const MCSymbol * Label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930014"></a>

## llvm::MCObjectStreamer::EmitGPRel32Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 125 · prototype

```
void llvm::MCObjectStreamer::EmitGPRel32Value(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930015"></a>

## llvm::MCObjectStreamer::EmitGPRel64Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 126 · prototype

```
void llvm::MCObjectStreamer::EmitGPRel64Value(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930016"></a>

## llvm::MCObjectStreamer::EmitFill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 127 · prototype

```
void llvm::MCObjectStreamer::EmitFill(uint64_t NumBytes,uint8_t FillValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930017"></a>

## llvm::MCObjectStreamer::EmitZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 128 · prototype

```
void llvm::MCObjectStreamer::EmitZeros(uint64_t NumBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930018"></a>

## llvm::MCObjectStreamer::FinishImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 129 · prototype

```
void llvm::MCObjectStreamer::FinishImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930019"></a>

## llvm::MCObjectStreamer::emitAbsoluteSymbolDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 138 · prototype

```
void llvm::MCObjectStreamer::emitAbsoluteSymbolDiff(const MCSymbol * Hi,const MCSymbol * Lo,unsigned Size)
```

Комментарий исходника

```
Emit the absolute difference between two symbols if possible.

Emit the absolute difference between \c Hi and \c Lo, as long as we can
compute it.  Currently, that requires that both symbols are in the same
data fragment.  Otherwise, do nothing and return \c false.

\pre Offset of \c Hi is greater than the offset \c Lo.
```

<a id="sym-1930020"></a>

## llvm::MCObjectStreamer::mayHaveInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectStreamer.h, строка 141 · prototype

```
bool llvm::MCObjectStreamer::mayHaveInstructions(MCSection & Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930021"></a>

## llvm::MCObjectWriter::MCObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 40 · prototype

```
llvm::MCObjectWriter::MCObjectWriter(const MCObjectWriter &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930022"></a>

## llvm::MCObjectWriter::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 41 · prototype

```
void llvm::MCObjectWriter::operator =(const MCObjectWriter &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930023"></a>

## llvm::MCObjectWriter::MCObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 49 · function

```
llvm::MCObjectWriter::MCObjectWriter(raw_pwrite_stream & OS,bool IsLittleEndian)
```

AST · строки 49–50

```
50 Инициализирует — : OS(OS), IsLittleEndian(IsLittleEndian)
50 Пустое тело функции.
```

<a id="sym-1930024"></a>

## llvm::MCObjectWriter::~MCObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 53 · prototype

```
llvm::MCObjectWriter::~MCObjectWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930025"></a>

## llvm::MCObjectWriter::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 56 · function

```
void llvm::MCObjectWriter::reset()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1930026"></a>

## llvm::MCObjectWriter::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 58 · function

```
bool llvm::MCObjectWriter::isLittleEndian() const
```

AST · строки 58–58

```
58 Возвращает IsLittleEndian
```

<a id="sym-1930027"></a>

## llvm::MCObjectWriter::getStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 60 · function

```
raw_ostream & llvm::MCObjectWriter::getStream()
```

Границы Ctags · строки 60–60

```
60 Возвращает OS
```

<a id="sym-1930028"></a>

## llvm::MCObjectWriter::executePostLayoutBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 70 · prototype

```
void llvm::MCObjectWriter::executePostLayoutBinding(MCAssembler & Asm,const MCAsmLayout & Layout)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930029"></a>

## llvm::MCObjectWriter::recordRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 79 · prototype

```
void llvm::MCObjectWriter::recordRelocation(MCAssembler & Asm,const MCAsmLayout & Layout,const MCFragment * Fragment,const MCFixup & Fixup,MCValue Target,bool & IsPCRel,uint64_t & FixedValue)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930030"></a>

## llvm::MCObjectWriter::isSymbolRefDifferenceFullyResolved

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 89 · prototype

```
bool llvm::MCObjectWriter::isSymbolRefDifferenceFullyResolved(const MCAssembler & Asm,const MCSymbolRefExpr * A,const MCSymbolRefExpr * B,bool InSet) const
```

Комментарий исходника

```
Check whether the difference (A - B) between two symbol references is
fully resolved.

Clients are not required to answer precisely and may conservatively return
false, even when a difference is fully resolved.
```

<a id="sym-1930031"></a>

## llvm::MCObjectWriter::isSymbolRefDifferenceFullyResolvedImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 94 · prototype

```
bool llvm::MCObjectWriter::isSymbolRefDifferenceFullyResolvedImpl(const MCAssembler & Asm,const MCSymbol & SymA,const MCFragment & FB,bool InSet,bool IsPCRel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930032"></a>

## llvm::MCObjectWriter::isWeak

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 103 · prototype

```
bool llvm::MCObjectWriter::isWeak(const MCSymbol & Sym) const
```

Комментарий исходника

```
True if this symbol (which is a variable) is weak. This is not
just STB_WEAK, but more generally whether or not we can evaluate
past it.
```

<a id="sym-1930033"></a>

## llvm::MCObjectWriter::writeObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 110 · prototype

```
void llvm::MCObjectWriter::writeObject(MCAssembler & Asm,const MCAsmLayout & Layout)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930034"></a>

## llvm::MCObjectWriter::write8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 116 · function

```
void llvm::MCObjectWriter::write8(uint8_t Value)
```

AST · строки 116–116

```
116 Операция — OS << char(Value)
```

<a id="sym-1930035"></a>

## llvm::MCObjectWriter::writeLE16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 118 · function

```
void llvm::MCObjectWriter::writeLE16(uint16_t Value)
```

AST · строки 118–120

```
119 Вызывает support::endian::Writer<support::little>(OS).write(Value)
```

<a id="sym-1930036"></a>

## llvm::MCObjectWriter::writeLE32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 122 · function

```
void llvm::MCObjectWriter::writeLE32(uint32_t Value)
```

AST · строки 122–124

```
123 Вызывает support::endian::Writer<support::little>(OS).write(Value)
```

<a id="sym-1930037"></a>

## llvm::MCObjectWriter::writeLE64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 126 · function

```
void llvm::MCObjectWriter::writeLE64(uint64_t Value)
```

AST · строки 126–128

```
127 Вызывает support::endian::Writer<support::little>(OS).write(Value)
```

<a id="sym-1930038"></a>

## llvm::MCObjectWriter::writeBE16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 130 · function

```
void llvm::MCObjectWriter::writeBE16(uint16_t Value)
```

AST · строки 130–132

```
131 Вызывает support::endian::Writer<support::big>(OS).write(Value)
```

<a id="sym-1930039"></a>

## llvm::MCObjectWriter::writeBE32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 134 · function

```
void llvm::MCObjectWriter::writeBE32(uint32_t Value)
```

AST · строки 134–136

```
135 Вызывает support::endian::Writer<support::big>(OS).write(Value)
```

<a id="sym-1930040"></a>

## llvm::MCObjectWriter::writeBE64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 138 · function

```
void llvm::MCObjectWriter::writeBE64(uint64_t Value)
```

AST · строки 138–140

```
139 Вызывает support::endian::Writer<support::big>(OS).write(Value)
```

<a id="sym-1930041"></a>

## llvm::MCObjectWriter::write16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 142 · function

```
void llvm::MCObjectWriter::write16(uint16_t Value)
```

AST · строки 142–147

```
143 Если (IsLittleEndian)
144   Вызывает writeLE16(Value)
145 Иначе
146   Вызывает writeBE16(Value)
```

<a id="sym-1930042"></a>

## llvm::MCObjectWriter::write32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 149 · function

```
void llvm::MCObjectWriter::write32(uint32_t Value)
```

AST · строки 149–154

```
150 Если (IsLittleEndian)
151   Вызывает writeLE32(Value)
152 Иначе
153   Вызывает writeBE32(Value)
```

<a id="sym-1930043"></a>

## llvm::MCObjectWriter::write64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 156 · function

```
void llvm::MCObjectWriter::write64(uint64_t Value)
```

AST · строки 156–161

```
157 Если (IsLittleEndian)
158   Вызывает writeLE64(Value)
159 Иначе
160   Вызывает writeBE64(Value)
```

<a id="sym-1930044"></a>

## llvm::MCObjectWriter::WriteZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 163 · function

```
void llvm::MCObjectWriter::WriteZeros(unsigned N)
```

AST · строки 163–170

```
164 Объявляет — const char Zeros[16] = {0};
166 Цикл — for (unsigned i = 0, e = N / 16; i != e; ++i)
167   Операция — OS << StringRef(Zeros, 16)
169 Операция — OS << StringRef(Zeros, N % 16)
```

<a id="sym-1930045"></a>

## llvm::MCObjectWriter::writeBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 172 · function

```
void llvm::MCObjectWriter::writeBytes(const SmallVectorImpl<char> & ByteVec,unsigned ZeroFillSize=0)
```

AST · строки 172–175

```
174 Вызывает writeBytes(StringRef(ByteVec.data(), ByteVec.size()), ZeroFillSize)
```

<a id="sym-1930046"></a>

## llvm::MCObjectWriter::writeBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCObjectWriter.h, строка 177 · function

```
void llvm::MCObjectWriter::writeBytes(StringRef Str,unsigned ZeroFillSize=0)
```

AST · строки 177–186

```
180 Вызывает assert( (ZeroFillSize == 0 || Str.size() <= ZeroFillSize) && "data size greater than fill size, unexpected large write will occur")
183 Операция — OS << Str
184 Если (ZeroFillSize)
185   Вызывает WriteZeros(ZeroFillSize - Str.size())
```

<a id="sym-1930047"></a>

## llvm::AsmCond::AsmCond

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmCond.h, строка 35 · function

```
llvm::AsmCond::AsmCond()
```

AST · строки 35–35

```
35 Инициализирует — : TheCond(NoCond), CondMet(false), Ignore(false)
35 Пустое тело функции.
```

<a id="sym-1930048"></a>

## llvm::AsmLexer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 34 · prototype

```
void llvm::AsmLexer::operator =(const AsmLexer &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930049"></a>

## llvm::AsmLexer::AsmLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 35 · prototype

```
llvm::AsmLexer::AsmLexer(const AsmLexer &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930050"></a>

## llvm::AsmLexer::LexToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 39 · prototype

```
AsmToken llvm::AsmLexer::LexToken()
```

Комментарий исходника

```
LexToken - Read the next token and return its code.
```

<a id="sym-1930051"></a>

## llvm::AsmLexer::AsmLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 42 · prototype

```
llvm::AsmLexer::AsmLexer(const MCAsmInfo & MAI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930052"></a>

## llvm::AsmLexer::setBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 45 · prototype

```
void llvm::AsmLexer::setBuffer(StringRef Buf,const char * ptr=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930053"></a>

## llvm::AsmLexer::LexUntilEndOfStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 47 · prototype

```
StringRef llvm::AsmLexer::LexUntilEndOfStatement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930054"></a>

## llvm::AsmLexer::LexUntilEndOfLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 48 · prototype

```
StringRef llvm::AsmLexer::LexUntilEndOfLine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930055"></a>

## llvm::AsmLexer::peekTok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 50 · prototype

```
const AsmToken llvm::AsmLexer::peekTok(bool ShouldSkipSpace=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930056"></a>

## llvm::AsmLexer::isAtStartOfComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 52 · prototype

```
bool llvm::AsmLexer::isAtStartOfComment(const char * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930057"></a>

## llvm::AsmLexer::isAtStatementSeparator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 53 · prototype

```
bool llvm::AsmLexer::isAtStatementSeparator(const char * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930058"></a>

## llvm::AsmLexer::getMAI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 55 · function

```
const MCAsmInfo & llvm::AsmLexer::getMAI() const
```

Границы Ctags · строки 55–55

```
55 Возвращает MAI
```

<a id="sym-1930059"></a>

## llvm::AsmLexer::getNextChar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 58 · prototype

```
int llvm::AsmLexer::getNextChar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930060"></a>

## llvm::AsmLexer::ReturnError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 59 · prototype

```
AsmToken llvm::AsmLexer::ReturnError(const char * Loc,const std::string & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930061"></a>

## llvm::AsmLexer::LexIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 61 · prototype

```
AsmToken llvm::AsmLexer::LexIdentifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930062"></a>

## llvm::AsmLexer::LexSlash

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 62 · prototype

```
AsmToken llvm::AsmLexer::LexSlash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930063"></a>

## llvm::AsmLexer::LexLineComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 63 · prototype

```
AsmToken llvm::AsmLexer::LexLineComment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930064"></a>

## llvm::AsmLexer::LexDigit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 64 · prototype

```
AsmToken llvm::AsmLexer::LexDigit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930065"></a>

## llvm::AsmLexer::LexSingleQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 65 · prototype

```
AsmToken llvm::AsmLexer::LexSingleQuote()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930066"></a>

## llvm::AsmLexer::LexQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 66 · prototype

```
AsmToken llvm::AsmLexer::LexQuote()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930067"></a>

## llvm::AsmLexer::LexFloatLiteral

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 67 · prototype

```
AsmToken llvm::AsmLexer::LexFloatLiteral()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930068"></a>

## llvm::AsmLexer::LexHexFloatLiteral

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/AsmLexer.h, строка 68 · prototype

```
AsmToken llvm::AsmLexer::LexHexFloatLiteral(bool NoIntDigits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930069"></a>

## llvm::AsmToken::AsmToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 65 · function

```
llvm::AsmToken::AsmToken()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1930070"></a>

## llvm::AsmToken::AsmToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 66 · function

```
llvm::AsmToken::AsmToken(TokenKind Kind,StringRef Str,APInt IntVal)
```

AST · строки 66–67

```
67 Инициализирует — : Kind(Kind), Str(Str), IntVal(IntVal)
67 Пустое тело функции.
```

<a id="sym-1930071"></a>

## llvm::AsmToken::AsmToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 68 · function

```
llvm::AsmToken::AsmToken(TokenKind Kind,StringRef Str,int64_t IntVal=0)
```

AST · строки 68–69

```
69 Инициализирует — : Kind(Kind), Str(Str), IntVal(64, IntVal, true)
69 Пустое тело функции.
```

<a id="sym-1930072"></a>

## llvm::AsmToken::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 71 · function

```
TokenKind llvm::AsmToken::getKind() const
```

AST · строки 71–71

```
71 Возвращает Kind
```

<a id="sym-1930073"></a>

## llvm::AsmToken::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 72 · function

```
bool llvm::AsmToken::is(TokenKind K) const
```

Результат определяет оператор == для левого операнда Kind и правого операнда K.

AST · строки 72–72

```
72 Возвращает Kind == K
```

<a id="sym-1930074"></a>

## llvm::AsmToken::isNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 73 · function

```
bool llvm::AsmToken::isNot(TokenKind K) const
```

Результат определяет оператор != для левого операнда Kind и правого операнда K.

AST · строки 73–73

```
73 Возвращает Kind != K
```

<a id="sym-1930075"></a>

## llvm::AsmToken::getLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 75 · prototype

```
SMLoc llvm::AsmToken::getLoc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930076"></a>

## llvm::AsmToken::getEndLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 76 · prototype

```
SMLoc llvm::AsmToken::getEndLoc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930077"></a>

## llvm::AsmToken::getLocRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 77 · prototype

```
SMRange llvm::AsmToken::getLocRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930078"></a>

## llvm::AsmToken::getStringContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 80 · function

```
StringRef llvm::AsmToken::getStringContents() const
```

AST · строки 80–83

```
81 Вызывает assert(Kind == String && "This token isn't a string!")
82 Возвращает Str.slice(1, Str.size() - 1)
```

<a id="sym-1930079"></a>

## llvm::AsmToken::getIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 89 · function

```
StringRef llvm::AsmToken::getIdentifier() const
```

AST · строки 89–93

```
90 Если (Kind == Identifier)
91   Возвращает getString()
92 Возвращает getStringContents()
```

<a id="sym-1930080"></a>

## llvm::AsmToken::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 100 · function

```
StringRef llvm::AsmToken::getString() const
```

AST · строки 100–100

```
100 Возвращает Str
```

<a id="sym-1930081"></a>

## llvm::AsmToken::getIntVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 105 · function

```
int64_t llvm::AsmToken::getIntVal() const
```

AST · строки 105–108

```
106 Вызывает assert(Kind == Integer && "This token isn't an integer!")
107 Возвращает IntVal.getZExtValue()
```

<a id="sym-1930082"></a>

## llvm::AsmToken::getAPIntVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 110 · function

```
APInt llvm::AsmToken::getAPIntVal() const
```

AST · строки 110–114

```
111 Вызывает assert((Kind == Integer || Kind == BigNum) && "This token isn't an integer!")
113 Возвращает IntVal
```

<a id="sym-1930083"></a>

## llvm::MCAsmLexer::MCAsmLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 127 · prototype

```
llvm::MCAsmLexer::MCAsmLexer(const MCAsmLexer &)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930084"></a>

## llvm::MCAsmLexer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 128 · prototype

```
void llvm::MCAsmLexer::operator =(const MCAsmLexer &)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930085"></a>

## llvm::MCAsmLexer::MCAsmLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 134 · prototype

```
llvm::MCAsmLexer::MCAsmLexer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930086"></a>

## llvm::MCAsmLexer::LexToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 136 · prototype

```
AsmToken llvm::MCAsmLexer::LexToken()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930087"></a>

## llvm::MCAsmLexer::SetError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 138 · function

```
void llvm::MCAsmLexer::SetError(const SMLoc & errLoc,const std::string & err)
```

AST · строки 138–141

```
139 Записывает в ErrLoc значение errLoc
140 Записывает в Err значение err
```

<a id="sym-1930088"></a>

## llvm::MCAsmLexer::~MCAsmLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 144 · prototype

```
llvm::MCAsmLexer::~MCAsmLexer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930089"></a>

## llvm::MCAsmLexer::Lex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 150 · function

```
const AsmToken & llvm::MCAsmLexer::Lex()
```

Границы Ctags · строки 150–152

```
151 Возвращает CurTok = LexToken()
```

<a id="sym-1930090"></a>

## llvm::MCAsmLexer::LexUntilEndOfStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 154 · prototype

```
StringRef llvm::MCAsmLexer::LexUntilEndOfStatement()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930091"></a>

## llvm::MCAsmLexer::getLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 157 · prototype

```
SMLoc llvm::MCAsmLexer::getLoc() const
```

Комментарий исходника

```
Get the current source location.
```

<a id="sym-1930092"></a>

## llvm::MCAsmLexer::getTok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 160 · function

```
const AsmToken & llvm::MCAsmLexer::getTok() const
```

Границы Ctags · строки 160–162

```
161 Возвращает CurTok
```

<a id="sym-1930093"></a>

## llvm::MCAsmLexer::peekTok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 165 · prototype

```
const AsmToken llvm::MCAsmLexer::peekTok(bool ShouldSkipSpace=true)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930094"></a>

## llvm::MCAsmLexer::getErrLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 168 · function

```
const SMLoc & llvm::MCAsmLexer::getErrLoc()
```

Границы Ctags · строки 168–170

```
169 Возвращает ErrLoc
```

<a id="sym-1930095"></a>

## llvm::MCAsmLexer::getErr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 173 · function

```
const std::string & llvm::MCAsmLexer::getErr()
```

Границы Ctags · строки 173–175

```
174 Возвращает Err
```

<a id="sym-1930096"></a>

## llvm::MCAsmLexer::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 178 · function

```
AsmToken::TokenKind llvm::MCAsmLexer::getKind() const
```

Возвращает результат CurTok.getKind без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает CurTok.getKind()
```

<a id="sym-1930097"></a>

## llvm::MCAsmLexer::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 181 · function

```
bool llvm::MCAsmLexer::is(AsmToken::TokenKind K) const
```

Возвращает результат CurTok.is с аргументами K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает CurTok.is(K)
```

<a id="sym-1930098"></a>

## llvm::MCAsmLexer::isNot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 184 · function

```
bool llvm::MCAsmLexer::isNot(AsmToken::TokenKind K) const
```

Возвращает результат CurTok.isNot с аргументами K. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает CurTok.isNot(K)
```

<a id="sym-1930099"></a>

## llvm::MCAsmLexer::setSkipSpace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 187 · function

```
void llvm::MCAsmLexer::setSkipSpace(bool val)
```

Выполняет присваивание SkipSpace из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–187

```
187 Записывает в SkipSpace значение val
```

<a id="sym-1930100"></a>

## llvm::MCAsmLexer::getAllowAtInIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 189 · function

```
bool llvm::MCAsmLexer::getAllowAtInIdentifier()
```

AST · строки 189–189

```
189 Возвращает AllowAtInIdentifier
```

<a id="sym-1930101"></a>

## llvm::MCAsmLexer::setAllowAtInIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmLexer.h, строка 190 · function

```
void llvm::MCAsmLexer::setAllowAtInIdentifier(bool v)
```

Выполняет присваивание AllowAtInIdentifier из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в AllowAtInIdentifier значение v
```

<a id="sym-1930102"></a>

## llvm::InlineAsmIdentifierInfo::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 39 · function

```
void llvm::InlineAsmIdentifierInfo::clear()
```

AST · строки 39–45

```
40 Записывает в OpDecl значение nullptr
41 Записывает в IsVarDecl значение false
42 Записывает в Length значение 1
43 Записывает в Size значение 0
44 Записывает в Type значение 0
```

<a id="sym-1930103"></a>

## llvm::MCAsmParserSemaCallback::~MCAsmParserSemaCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 51 · prototype

```
llvm::MCAsmParserSemaCallback::~MCAsmParserSemaCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930104"></a>

## llvm::MCAsmParserSemaCallback::LookupInlineAsmIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 52 · prototype

```
void * llvm::MCAsmParserSemaCallback::LookupInlineAsmIdentifier(StringRef & LineBuf,InlineAsmIdentifierInfo & Info,bool IsUnevaluatedContext)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930105"></a>

## llvm::MCAsmParserSemaCallback::LookupInlineAsmLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 55 · prototype

```
StringRef llvm::MCAsmParserSemaCallback::LookupInlineAsmLabel(StringRef Identifier,SourceMgr & SM,SMLoc Location,bool Create)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930106"></a>

## llvm::MCAsmParserSemaCallback::LookupInlineAsmField

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 58 · prototype

```
bool llvm::MCAsmParserSemaCallback::LookupInlineAsmField(StringRef Base,StringRef Member,unsigned & Offset)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930107"></a>

## llvm::MCAsmParser::MCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 71 · prototype

```
llvm::MCAsmParser::MCAsmParser(const MCAsmParser &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930108"></a>

## llvm::MCAsmParser::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 72 · prototype

```
void llvm::MCAsmParser::operator =(const MCAsmParser &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930109"></a>

## llvm::MCAsmParser::MCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 79 · prototype

```
llvm::MCAsmParser::MCAsmParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930110"></a>

## llvm::MCAsmParser::~MCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 82 · prototype

```
llvm::MCAsmParser::~MCAsmParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930111"></a>

## llvm::MCAsmParser::addDirectiveHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 84 · prototype

```
void llvm::MCAsmParser::addDirectiveHandler(StringRef Directive,ExtensionDirectiveHandler Handler)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930112"></a>

## llvm::MCAsmParser::addAliasForDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 87 · prototype

```
void llvm::MCAsmParser::addAliasForDirective(StringRef Directive,StringRef Alias)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930113"></a>

## llvm::MCAsmParser::getSourceManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 89 · prototype

```
SourceMgr & llvm::MCAsmParser::getSourceManager()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930114"></a>

## llvm::MCAsmParser::getLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 91 · prototype

```
MCAsmLexer & llvm::MCAsmParser::getLexer()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930115"></a>

## llvm::MCAsmParser::getLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 92 · function

```
const MCAsmLexer & llvm::MCAsmParser::getLexer() const
```

Границы Ctags · строки 92–94

```
93 Возвращает const_cast<MCAsmParser*>(this)->getLexer()
```

<a id="sym-1930116"></a>

## llvm::MCAsmParser::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 96 · prototype

```
MCContext & llvm::MCAsmParser::getContext()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930117"></a>

## llvm::MCAsmParser::getStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 99 · prototype

```
MCStreamer & llvm::MCAsmParser::getStreamer()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930118"></a>

## llvm::MCAsmParser::getTargetParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 101 · function

```
MCTargetAsmParser & llvm::MCAsmParser::getTargetParser() const
```

Границы Ctags · строки 101–101

```
101 Возвращает *TargetParser
```

<a id="sym-1930119"></a>

## llvm::MCAsmParser::setTargetParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 102 · prototype

```
void llvm::MCAsmParser::setTargetParser(MCTargetAsmParser & P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930120"></a>

## llvm::MCAsmParser::getAssemblerDialect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 104 · function

```
unsigned llvm::MCAsmParser::getAssemblerDialect()
```

AST · строки 104–104

```
104 Возвращает 0
```

<a id="sym-1930121"></a>

## llvm::MCAsmParser::setAssemblerDialect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 105 · function

```
void llvm::MCAsmParser::setAssemblerDialect(unsigned i)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1930122"></a>

## llvm::MCAsmParser::getShowParsedOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 107 · function

```
bool llvm::MCAsmParser::getShowParsedOperands() const
```

AST · строки 107–107

```
107 Возвращает ShowParsedOperands
```

<a id="sym-1930123"></a>

## llvm::MCAsmParser::setShowParsedOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 108 · function

```
void llvm::MCAsmParser::setShowParsedOperands(bool Value)
```

Выполняет присваивание ShowParsedOperands из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в ShowParsedOperands значение Value
```

<a id="sym-1930124"></a>

## llvm::MCAsmParser::Run

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 111 · prototype

```
bool llvm::MCAsmParser::Run(bool NoInitialTextSection,bool NoFinalize=false)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930125"></a>

## llvm::MCAsmParser::setParsingInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 113 · prototype

```
void llvm::MCAsmParser::setParsingInlineAsm(bool V)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930126"></a>

## llvm::MCAsmParser::isParsingInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 114 · prototype

```
bool llvm::MCAsmParser::isParsingInlineAsm()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930127"></a>

## llvm::MCAsmParser::parseMSInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 117 · prototype

```
bool llvm::MCAsmParser::parseMSInlineAsm(void * AsmLoc,std::string & AsmString,unsigned & NumOutputs,unsigned & NumInputs,SmallVectorImpl<std::pair<void *,bool>> & OpDecls,SmallVectorImpl<std::string> & Constraints,SmallVectorImpl<std::string> & Clobbers,const MCInstrInfo * MII,const MCInstPrinter * IP,MCAsmParserSemaCallback & SI)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930128"></a>

## llvm::MCAsmParser::Note

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 125 · prototype

```
void llvm::MCAsmParser::Note(SMLoc L,const Twine & Msg,ArrayRef<SMRange> Ranges=None)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930129"></a>

## llvm::MCAsmParser::Warning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 131 · prototype

```
bool llvm::MCAsmParser::Warning(SMLoc L,const Twine & Msg,ArrayRef<SMRange> Ranges=None)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930130"></a>

## llvm::MCAsmParser::Error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 138 · prototype

```
bool llvm::MCAsmParser::Error(SMLoc L,const Twine & Msg,ArrayRef<SMRange> Ranges=None)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930131"></a>

## llvm::MCAsmParser::Lex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 143 · prototype

```
const AsmToken & llvm::MCAsmParser::Lex()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930132"></a>

## llvm::MCAsmParser::getTok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 146 · prototype

```
const AsmToken & llvm::MCAsmParser::getTok() const
```

Комментарий исходника

```
\brief Get the current AsmToken from the stream.
```

<a id="sym-1930133"></a>

## llvm::MCAsmParser::TokError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 149 · prototype

```
bool llvm::MCAsmParser::TokError(const Twine & Msg,ArrayRef<SMRange> Ranges=None)
```

Комментарий исходника

```
\brief Report an error at the current lexer location.
```

<a id="sym-1930134"></a>

## llvm::MCAsmParser::parseIdentifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 153 · prototype

```
bool llvm::MCAsmParser::parseIdentifier(StringRef & Res)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930135"></a>

## llvm::MCAsmParser::parseStringToEndOfStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 158 · prototype

```
StringRef llvm::MCAsmParser::parseStringToEndOfStatement()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930136"></a>

## llvm::MCAsmParser::parseEscapedString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 162 · prototype

```
bool llvm::MCAsmParser::parseEscapedString(std::string & Data)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930137"></a>

## llvm::MCAsmParser::eatToEndOfStatement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 165 · prototype

```
void llvm::MCAsmParser::eatToEndOfStatement()
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930138"></a>

## llvm::MCAsmParser::parseExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 172 · prototype

```
bool llvm::MCAsmParser::parseExpression(const MCExpr * & Res,SMLoc & EndLoc)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930139"></a>

## llvm::MCAsmParser::parseExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 173 · prototype

```
bool llvm::MCAsmParser::parseExpression(const MCExpr * & Res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930140"></a>

## llvm::MCAsmParser::parsePrimaryExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 180 · prototype

```
bool llvm::MCAsmParser::parsePrimaryExpr(const MCExpr * & Res,SMLoc & EndLoc)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930141"></a>

## llvm::MCAsmParser::parseParenExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 188 · prototype

```
bool llvm::MCAsmParser::parseParenExpression(const MCExpr * & Res,SMLoc & EndLoc)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930142"></a>

## llvm::MCAsmParser::parseAbsoluteExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 195 · prototype

```
bool llvm::MCAsmParser::parseAbsoluteExpression(int64_t & Res)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930143"></a>

## llvm::MCAsmParser::checkForValidSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 199 · prototype

```
void llvm::MCAsmParser::checkForValidSection()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930144"></a>

## llvm::MCAsmParser::parseParenExprOfDepth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 209 · prototype

```
bool llvm::MCAsmParser::parseParenExprOfDepth(unsigned ParenDepth,const MCExpr * & Res,SMLoc & EndLoc)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930145"></a>

## llvm::createMCAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParser.h, строка 214 · prototype

```
MCAsmParser * llvm::createMCAsmParser(SourceMgr &,MCContext &,MCStreamer &,const MCAsmInfo &)
```

Комментарий исходника

```
\brief Create an MCAsmParser instance.
```

<a id="sym-1930146"></a>

## llvm::MCAsmParserExtension::MCAsmParserExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 24 · prototype

```
llvm::MCAsmParserExtension::MCAsmParserExtension(const MCAsmParserExtension &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930147"></a>

## llvm::MCAsmParserExtension::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 25 · prototype

```
void llvm::MCAsmParserExtension::operator =(const MCAsmParserExtension &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930148"></a>

## llvm::MCAsmParserExtension::MCAsmParserExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 30 · prototype

```
llvm::MCAsmParserExtension::MCAsmParserExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930149"></a>

## llvm::MCAsmParserExtension::HandleDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 34 · function

```
bool llvm::MCAsmParserExtension::HandleDirective(MCAsmParserExtension * Target,StringRef Directive,SMLoc DirectiveLoc)
```

AST с фрагментами · строки 34–39

```
37 Объявляет — T *Obj = static_cast<T*>(Target);
38 Возвращает (Obj->*Handler)(Directive, DirectiveLoc)
```

<a id="sym-1930150"></a>

## llvm::MCAsmParserExtension::~MCAsmParserExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 44 · prototype

```
llvm::MCAsmParserExtension::~MCAsmParserExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930151"></a>

## llvm::MCAsmParserExtension::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 49 · prototype

```
void llvm::MCAsmParserExtension::Initialize(MCAsmParser & Parser)
```

Комментарий исходника

```
\brief Initialize the extension for parsing using the given \p Parser.
The extension should use the AsmParser interfaces to register its
parsing routines.
```

<a id="sym-1930152"></a>

## llvm::MCAsmParserExtension::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 54 · function

```
MCContext & llvm::MCAsmParserExtension::getContext()
```

Границы Ctags · строки 54–54

```
54 Возвращает getParser().getContext()
```

<a id="sym-1930153"></a>

## llvm::MCAsmParserExtension::getLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 56 · function

```
MCAsmLexer & llvm::MCAsmParserExtension::getLexer()
```

Границы Ctags · строки 56–56

```
56 Возвращает getParser().getLexer()
```

<a id="sym-1930154"></a>

## llvm::MCAsmParserExtension::getLexer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 57 · function

```
const MCAsmLexer & llvm::MCAsmParserExtension::getLexer() const
```

Границы Ctags · строки 57–59

```
58 Возвращает const_cast<MCAsmParserExtension *>(this)->getLexer()
```

<a id="sym-1930155"></a>

## llvm::MCAsmParserExtension::getParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 61 · function

```
MCAsmParser & llvm::MCAsmParserExtension::getParser()
```

Границы Ctags · строки 61–61

```
61 Возвращает *Parser
```

<a id="sym-1930156"></a>

## llvm::MCAsmParserExtension::getParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 62 · function

```
const MCAsmParser & llvm::MCAsmParserExtension::getParser() const
```

Границы Ctags · строки 62–64

```
63 Возвращает const_cast<MCAsmParserExtension*>(this)->getParser()
```

<a id="sym-1930157"></a>

## llvm::MCAsmParserExtension::getSourceManager

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 66 · function

```
SourceMgr & llvm::MCAsmParserExtension::getSourceManager()
```

Границы Ctags · строки 66–66

```
66 Возвращает getParser().getSourceManager()
```

<a id="sym-1930158"></a>

## llvm::MCAsmParserExtension::getStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 67 · function

```
MCStreamer & llvm::MCAsmParserExtension::getStreamer()
```

Границы Ctags · строки 67–67

```
67 Возвращает getParser().getStreamer()
```

<a id="sym-1930159"></a>

## llvm::MCAsmParserExtension::Warning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 68 · function

```
bool llvm::MCAsmParserExtension::Warning(SMLoc L,const Twine & Msg)
```

AST · строки 68–70

```
69 Возвращает getParser().Warning(L, Msg)
```

<a id="sym-1930160"></a>

## llvm::MCAsmParserExtension::Error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 71 · function

```
bool llvm::MCAsmParserExtension::Error(SMLoc L,const Twine & Msg)
```

AST · строки 71–73

```
72 Возвращает getParser().Error(L, Msg)
```

<a id="sym-1930161"></a>

## llvm::MCAsmParserExtension::TokError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 74 · function

```
bool llvm::MCAsmParserExtension::TokError(const Twine & Msg)
```

AST · строки 74–76

```
75 Возвращает getParser().TokError(Msg)
```

<a id="sym-1930162"></a>

## llvm::MCAsmParserExtension::Lex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 78 · function

```
const AsmToken & llvm::MCAsmParserExtension::Lex()
```

Границы Ctags · строки 78–78

```
78 Возвращает getParser().Lex()
```

<a id="sym-1930163"></a>

## llvm::MCAsmParserExtension::getTok

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 80 · function

```
const AsmToken & llvm::MCAsmParserExtension::getTok()
```

Границы Ctags · строки 80–80

```
80 Возвращает getParser().getTok()
```

<a id="sym-1930164"></a>

## llvm::MCAsmParserExtension::HasBracketExpressions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserExtension.h, строка 82 · function

```
bool llvm::MCAsmParserExtension::HasBracketExpressions() const
```

AST · строки 82–82

```
82 Возвращает BracketExpressionsSupported
```

<a id="sym-1930165"></a>

## llvm::MCParserUtils::parseAssignmentExpression

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCAsmParserUtils.h, строка 26 · prototype

```
bool llvm::MCParserUtils::parseAssignmentExpression(StringRef Name,bool allow_redef,MCAsmParser & Parser,MCSymbol * & Symbol,const MCExpr * & Value)
```

Комментарий исходника

```
Parse a value expression and return whether it can be assigned to a symbol
with the given name.

On success, returns false and sets the Symbol and Value output parameters.
```

<a id="sym-1930166"></a>

## llvm::MCParsedAsmOperand::MCParsedAsmOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 33 · function

```
llvm::MCParsedAsmOperand::MCParsedAsmOperand()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1930167"></a>

## llvm::MCParsedAsmOperand::~MCParsedAsmOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 34 · function

```
llvm::MCParsedAsmOperand::~MCParsedAsmOperand()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1930168"></a>

## llvm::MCParsedAsmOperand::setConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 36 · function

```
void llvm::MCParsedAsmOperand::setConstraint(StringRef C)
```

AST · строки 36–36

```
36 Записывает в Constraint значение C.str()
```

<a id="sym-1930169"></a>

## llvm::MCParsedAsmOperand::getConstraint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 37 · function

```
StringRef llvm::MCParsedAsmOperand::getConstraint()
```

AST · строки 37–37

```
37 Возвращает Constraint
```

<a id="sym-1930170"></a>

## llvm::MCParsedAsmOperand::setMCOperandNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 39 · function

```
void llvm::MCParsedAsmOperand::setMCOperandNum(unsigned OpNum)
```

Выполняет присваивание MCOperandNum из OpNum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в MCOperandNum значение OpNum
```

<a id="sym-1930171"></a>

## llvm::MCParsedAsmOperand::getMCOperandNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 40 · function

```
unsigned llvm::MCParsedAsmOperand::getMCOperandNum()
```

AST · строки 40–40

```
40 Возвращает MCOperandNum
```

<a id="sym-1930172"></a>

## llvm::MCParsedAsmOperand::getSymName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 42 · function

```
StringRef llvm::MCParsedAsmOperand::getSymName()
```

Возвращает результат StringRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает StringRef()
```

<a id="sym-1930173"></a>

## llvm::MCParsedAsmOperand::getOpDecl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 43 · function

```
void * llvm::MCParsedAsmOperand::getOpDecl()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 43–43

```
43 Возвращает nullptr
```

<a id="sym-1930174"></a>

## llvm::MCParsedAsmOperand::isToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 46 · prototype

```
bool llvm::MCParsedAsmOperand::isToken() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930175"></a>

## llvm::MCParsedAsmOperand::isImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 48 · prototype

```
bool llvm::MCParsedAsmOperand::isImm() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930176"></a>

## llvm::MCParsedAsmOperand::isReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 50 · prototype

```
bool llvm::MCParsedAsmOperand::isReg() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930177"></a>

## llvm::MCParsedAsmOperand::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 51 · prototype

```
unsigned llvm::MCParsedAsmOperand::getReg() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930178"></a>

## llvm::MCParsedAsmOperand::isMem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 54 · prototype

```
bool llvm::MCParsedAsmOperand::isMem() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930179"></a>

## llvm::MCParsedAsmOperand::getStartLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 57 · prototype

```
SMLoc llvm::MCParsedAsmOperand::getStartLoc() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930180"></a>

## llvm::MCParsedAsmOperand::getEndLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 59 · prototype

```
SMLoc llvm::MCParsedAsmOperand::getEndLoc() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930181"></a>

## llvm::MCParsedAsmOperand::needAddressOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 63 · function

```
bool llvm::MCParsedAsmOperand::needAddressOf() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1930182"></a>

## llvm::MCParsedAsmOperand::isOffsetOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 68 · function

```
bool llvm::MCParsedAsmOperand::isOffsetOf() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1930183"></a>

## llvm::MCParsedAsmOperand::getOffsetOfLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 71 · function

```
SMLoc llvm::MCParsedAsmOperand::getOffsetOfLoc() const
```

Возвращает результат SMLoc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает SMLoc()
```

<a id="sym-1930184"></a>

## llvm::MCParsedAsmOperand::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 74 · prototype

```
void llvm::MCParsedAsmOperand::print(raw_ostream & OS) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930185"></a>

## llvm::MCParsedAsmOperand::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 76 · prototype

```
void llvm::MCParsedAsmOperand::dump() const
```

Комментарий исходника

```
dump - Print to the debug stream.
```

<a id="sym-1930186"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCParser/MCParsedAsmOperand.h, строка 82 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MCParsedAsmOperand & MO)
```

Границы Ctags · строки 82–85

```
83 Вызывает MO.print(OS)
84 Возвращает OS
```

<a id="sym-1930187"></a>

## llvm::MCRegisterClass::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 47 · function

```
unsigned llvm::MCRegisterClass::getID() const
```

AST · строки 47–47

```
47 Возвращает ID
```

<a id="sym-1930188"></a>

## llvm::MCRegisterClass::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 51 · function

```
iterator llvm::MCRegisterClass::begin() const
```

AST · строки 51–51

```
51 Возвращает RegsBegin
```

<a id="sym-1930189"></a>

## llvm::MCRegisterClass::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 52 · function

```
iterator llvm::MCRegisterClass::end() const
```

AST · строки 52–52

```
52 Возвращает RegsBegin + RegsSize
```

<a id="sym-1930190"></a>

## llvm::MCRegisterClass::getNumRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 56 · function

```
unsigned llvm::MCRegisterClass::getNumRegs() const
```

AST · строки 56–56

```
56 Возвращает RegsSize
```

<a id="sym-1930191"></a>

## llvm::MCRegisterClass::getRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 60 · function

```
unsigned llvm::MCRegisterClass::getRegister(unsigned i) const
```

AST · строки 60–63

```
61 Вызывает assert(i < getNumRegs() && "Register number out of range!")
62 Возвращает RegsBegin[i]
```

<a id="sym-1930192"></a>

## llvm::MCRegisterClass::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 67 · function

```
bool llvm::MCRegisterClass::contains(unsigned Reg) const
```

AST · строки 67–73

```
68 Объявляет — unsigned InByte = Reg % 8;
69 Объявляет — unsigned Byte = Reg / 8;
70 Если (Byte >= RegSetSize)
71   Возвращает false
72 Возвращает (RegSet[Byte] & (1 << InByte)) != 0
```

<a id="sym-1930193"></a>

## llvm::MCRegisterClass::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 76 · function

```
bool llvm::MCRegisterClass::contains(unsigned Reg1,unsigned Reg2) const
```

AST · строки 76–78

```
77 Возвращает contains(Reg1) && contains(Reg2)
```

<a id="sym-1930194"></a>

## llvm::MCRegisterClass::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 82 · function

```
unsigned llvm::MCRegisterClass::getSize() const
```

AST · строки 82–82

```
82 Возвращает RegSize
```

<a id="sym-1930195"></a>

## llvm::MCRegisterClass::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 86 · function

```
unsigned llvm::MCRegisterClass::getAlignment() const
```

AST · строки 86–86

```
86 Возвращает Alignment
```

<a id="sym-1930196"></a>

## llvm::MCRegisterClass::getCopyCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 91 · function

```
int llvm::MCRegisterClass::getCopyCost() const
```

AST · строки 91–91

```
91 Возвращает CopyCost
```

<a id="sym-1930197"></a>

## llvm::MCRegisterClass::isAllocatable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 95 · function

```
bool llvm::MCRegisterClass::isAllocatable() const
```

AST · строки 95–95

```
95 Возвращает Allocatable
```

<a id="sym-1930198"></a>

## llvm::MCRegisterInfo::DwarfLLVMRegPair::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 145 · function

```
bool llvm::MCRegisterInfo::DwarfLLVMRegPair::operator <(DwarfLLVMRegPair RHS) const
```

Результат определяет оператор < для левого операнда FromReg и правого операнда RHS.FromReg.

AST · строки 145–145

```
145 Возвращает FromReg < RHS.FromReg
```

<a id="sym-1930199"></a>

## llvm::MCRegisterInfo::DiffListIterator::DiffListIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 197 · function

```
llvm::MCRegisterInfo::DiffListIterator::DiffListIterator()
```

AST · строки 197–197

```
197 Инициализирует — : Val(0), List(nullptr)
197 Пустое тело функции.
```

<a id="sym-1930200"></a>

## llvm::MCRegisterInfo::DiffListIterator::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 202 · function

```
void llvm::MCRegisterInfo::DiffListIterator::init(MCPhysReg InitVal,const MCPhysReg * DiffList)
```

AST · строки 202–205

```
203 Записывает в Val значение InitVal
204 Записывает в List значение DiffList
```

<a id="sym-1930201"></a>

## llvm::MCRegisterInfo::DiffListIterator::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 210 · function

```
unsigned llvm::MCRegisterInfo::DiffListIterator::advance()
```

AST · строки 210–215

```
211 Вызывает assert(isValid() && "Cannot move off the end of the list.")
212 Объявляет — MCPhysReg D = *List++;
213 Обновляет Val операцией += с D
214 Возвращает D
```

<a id="sym-1930202"></a>

## llvm::MCRegisterInfo::DiffListIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 220 · function

```
bool llvm::MCRegisterInfo::DiffListIterator::isValid() const
```

AST · строки 220–220

```
220 Возвращает List
```

<a id="sym-1930203"></a>

## llvm::MCRegisterInfo::DiffListIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 223 · function

```
unsigned llvm::MCRegisterInfo::DiffListIterator::operator *() const
```

AST · строки 223–223

```
223 Возвращает Val
```

<a id="sym-1930204"></a>

## llvm::MCRegisterInfo::DiffListIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 226 · function

```
void llvm::MCRegisterInfo::DiffListIterator::operator ++()
```

AST · строки 226–230

```
228 Если (!advance())
229   Записывает в List значение nullptr
```

<a id="sym-1930205"></a>

## llvm::MCRegisterInfo::InitMCRegisterInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 244 · function

```
void llvm::MCRegisterInfo::InitMCRegisterInfo(const MCRegisterDesc * D,unsigned NR,unsigned RA,unsigned PC,const MCRegisterClass * C,unsigned NC,const MCPhysReg (* RURoots)[2],unsigned NRU,const MCPhysReg * DL,const unsigned * RUMS,const char * Strings,const char * ClassStrings,const uint16_t * SubIndices,unsigned NumIndices,const SubRegCoveredBits * SubIdxRanges,const uint16_t * RET)
```

AST · строки 244–273

```
257 Записывает в Desc значение D
258 Записывает в NumRegs значение NR
259 Записывает в RAReg значение RA
260 Записывает в PCReg значение PC
261 Записывает в Classes значение C
262 Записывает в DiffLists значение DL
263 Записывает в RegUnitMaskSequences значение RUMS
264 Записывает в RegStrings значение Strings
265 Записывает в RegClassStrings значение ClassStrings
266 Записывает в NumClasses значение NC
267 Записывает в RegUnitRoots значение RURoots
268 Записывает в NumRegUnits значение NRU
269 Записывает в SubRegIndices значение SubIndices
270 Записывает в NumSubRegIndices значение NumIndices
271 Записывает в SubRegIdxRanges значение SubIdxRanges
272 Записывает в RegEncodingTable значение RET
```

<a id="sym-1930206"></a>

## llvm::MCRegisterInfo::mapLLVMRegsToDwarfRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 278 · function

```
void llvm::MCRegisterInfo::mapLLVMRegsToDwarfRegs(const DwarfLLVMRegPair * Map,unsigned Size,bool isEH)
```

AST · строки 278–287

```
280 Если (isEH)
281   Записывает в EHL2DwarfRegs значение Map
282   Записывает в EHL2DwarfRegsSize значение Size
283 Иначе
284   Записывает в L2DwarfRegs значение Map
285   Записывает в L2DwarfRegsSize значение Size
```

<a id="sym-1930207"></a>

## llvm::MCRegisterInfo::mapDwarfRegsToLLVMRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 292 · function

```
void llvm::MCRegisterInfo::mapDwarfRegsToLLVMRegs(const DwarfLLVMRegPair * Map,unsigned Size,bool isEH)
```

AST · строки 292–301

```
294 Если (isEH)
295   Записывает в EHDwarf2LRegs значение Map
296   Записывает в EHDwarf2LRegsSize значение Size
297 Иначе
298   Записывает в Dwarf2LRegs значение Map
299   Записывает в Dwarf2LRegsSize значение Size
```

<a id="sym-1930208"></a>

## llvm::MCRegisterInfo::mapLLVMRegToSEHReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 308 · function

```
void llvm::MCRegisterInfo::mapLLVMRegToSEHReg(unsigned LLVMReg,int SEHReg)
```

AST · строки 308–310

```
309 Записывает в L2SEHRegs[LLVMReg] значение SEHReg
```

<a id="sym-1930209"></a>

## llvm::MCRegisterInfo::getRARegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 314 · function

```
unsigned llvm::MCRegisterInfo::getRARegister() const
```

AST · строки 314–316

```
315 Возвращает RAReg
```

<a id="sym-1930210"></a>

## llvm::MCRegisterInfo::getProgramCounter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 319 · function

```
unsigned llvm::MCRegisterInfo::getProgramCounter() const
```

AST · строки 319–321

```
320 Возвращает PCReg
```

<a id="sym-1930211"></a>

## llvm::MCRegisterInfo::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 323 · function

```
const MCRegisterDesc & llvm::MCRegisterInfo::operator [](unsigned RegNo) const
```

Границы Ctags · строки 323–327

```
324 Вызывает assert(RegNo < NumRegs && "Attempting to access record for invalid register number!")
326 Возвращает Desc[RegNo]
```

<a id="sym-1930212"></a>

## llvm::MCRegisterInfo::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 331 · function

```
const MCRegisterDesc & llvm::MCRegisterInfo::get(unsigned RegNo) const
```

Границы Ctags · строки 331–333

```
332 Возвращает operator[](RegNo)
```

<a id="sym-1930213"></a>

## llvm::MCRegisterInfo::getSubReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 338 · prototype

```
unsigned llvm::MCRegisterInfo::getSubReg(unsigned Reg,unsigned Idx) const
```

Комментарий исходника

```
\brief Returns the physical register number of sub-register "Index"
for physical register RegNo. Return zero if the sub-register does not
exist.
```

<a id="sym-1930214"></a>

## llvm::MCRegisterInfo::getMatchingSuperReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 342 · prototype

```
unsigned llvm::MCRegisterInfo::getMatchingSuperReg(unsigned Reg,unsigned SubIdx,const MCRegisterClass * RC) const
```

Комментарий исходника

```
\brief Return a super-register of the specified register
Reg so its sub-register of index SubIdx is Reg.
```

<a id="sym-1930215"></a>

## llvm::MCRegisterInfo::getSubRegIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 348 · prototype

```
unsigned llvm::MCRegisterInfo::getSubRegIndex(unsigned RegNo,unsigned SubRegNo) const
```

Комментарий исходника

```
\brief For a given register pair, return the sub-register index
if the second register is a sub-register of the first. Return zero
otherwise.
```

<a id="sym-1930216"></a>

## llvm::MCRegisterInfo::getSubRegIdxSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 353 · prototype

```
unsigned llvm::MCRegisterInfo::getSubRegIdxSize(unsigned Idx) const
```

Комментарий исходника

```
\brief Get the size of the bit range covered by a sub-register index.
If the index isn't continuous, return the sum of the sizes of its parts.
If the index is used to access subregisters of different sizes, return -1.
```

<a id="sym-1930217"></a>

## llvm::MCRegisterInfo::getSubRegIdxOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 358 · prototype

```
unsigned llvm::MCRegisterInfo::getSubRegIdxOffset(unsigned Idx) const
```

Комментарий исходника

```
\brief Get the offset of the bit range covered by a sub-register index.
If an Offset doesn't make sense (the index isn't continuous, or is used to
access sub-registers at different offsets), return -1.
```

<a id="sym-1930218"></a>

## llvm::MCRegisterInfo::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 362 · function

```
const char * llvm::MCRegisterInfo::getName(unsigned RegNo) const
```

AST · строки 362–364

```
363 Возвращает RegStrings + get(RegNo).Name
```

<a id="sym-1930219"></a>

## llvm::MCRegisterInfo::getNumRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 368 · function

```
unsigned llvm::MCRegisterInfo::getNumRegs() const
```

AST · строки 368–370

```
369 Возвращает NumRegs
```

<a id="sym-1930220"></a>

## llvm::MCRegisterInfo::getNumSubRegIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 375 · function

```
unsigned llvm::MCRegisterInfo::getNumSubRegIndices() const
```

AST · строки 375–377

```
376 Возвращает NumSubRegIndices
```

<a id="sym-1930221"></a>

## llvm::MCRegisterInfo::getNumRegUnits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 382 · function

```
unsigned llvm::MCRegisterInfo::getNumRegUnits() const
```

AST · строки 382–384

```
383 Возвращает NumRegUnits
```

<a id="sym-1930222"></a>

## llvm::MCRegisterInfo::getDwarfRegNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 390 · prototype

```
int llvm::MCRegisterInfo::getDwarfRegNum(unsigned RegNum,bool isEH) const
```

Комментарий исходника

```
\brief Map a target register to an equivalent dwarf register
number.  Returns -1 if there is no equivalent value.  The second
parameter allows targets to use different numberings for EH info and
debugging info.
```

<a id="sym-1930223"></a>

## llvm::MCRegisterInfo::getLLVMRegNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 393 · prototype

```
int llvm::MCRegisterInfo::getLLVMRegNum(unsigned RegNum,bool isEH) const
```

Комментарий исходника

```
\brief Map a dwarf register back to a target register.
```

<a id="sym-1930224"></a>

## llvm::MCRegisterInfo::getSEHRegNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 397 · prototype

```
int llvm::MCRegisterInfo::getSEHRegNum(unsigned RegNum) const
```

Комментарий исходника

```
\brief Map a target register to an equivalent SEH register
number.  Returns LLVM register number if there is no equivalent value.
```

<a id="sym-1930225"></a>

## llvm::MCRegisterInfo::regclass_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 399 · function

```
regclass_iterator llvm::MCRegisterInfo::regclass_begin() const
```

AST · строки 399–399

```
399 Возвращает Classes
```

<a id="sym-1930226"></a>

## llvm::MCRegisterInfo::regclass_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 400 · function

```
regclass_iterator llvm::MCRegisterInfo::regclass_end() const
```

AST · строки 400–400

```
400 Возвращает Classes+NumClasses
```

<a id="sym-1930227"></a>

## llvm::MCRegisterInfo::getNumRegClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 402 · function

```
unsigned llvm::MCRegisterInfo::getNumRegClasses() const
```

AST · строки 402–404

```
403 Возвращает (unsigned)(regclass_end()-regclass_begin())
```

<a id="sym-1930228"></a>

## llvm::MCRegisterInfo::getRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 408 · function

```
const MCRegisterClass & llvm::MCRegisterInfo::getRegClass(unsigned i) const
```

Границы Ctags · строки 408–411

```
409 Вызывает assert(i < getNumRegClasses() && "Register Class ID out of range")
410 Возвращает Classes[i]
```

<a id="sym-1930229"></a>

## llvm::MCRegisterInfo::getRegClassName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 413 · function

```
const char * llvm::MCRegisterInfo::getRegClassName(const MCRegisterClass * Class) const
```

AST · строки 413–415

```
414 Возвращает RegClassStrings + Class->NameIdx
```

<a id="sym-1930230"></a>

## llvm::MCRegisterInfo::getEncodingValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 418 · function

```
uint16_t llvm::MCRegisterInfo::getEncodingValue(unsigned RegNo) const
```

AST · строки 418–422

```
419 Вызывает assert(RegNo < NumRegs && "Attempting to get encoding for invalid register number!")
421 Возвращает RegEncodingTable[RegNo]
```

<a id="sym-1930231"></a>

## llvm::MCRegisterInfo::isSubRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 425 · function

```
bool llvm::MCRegisterInfo::isSubRegister(unsigned RegA,unsigned RegB) const
```

Возвращает результат isSuperRegister с аргументами RegB, RegA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–427

```
426 Возвращает isSuperRegister(RegB, RegA)
```

<a id="sym-1930232"></a>

## llvm::MCRegisterInfo::isSuperRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 430 · prototype

```
bool llvm::MCRegisterInfo::isSuperRegister(unsigned RegA,unsigned RegB) const
```

[Разбор связанной реализации](symbols-1931.md#sym-1930243)

Комментарий исходника

```
\brief Returns true if RegB is a super-register of RegA.
```

<a id="sym-1930233"></a>

## llvm::MCRegisterInfo::isSubRegisterEq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 433 · function

```
bool llvm::MCRegisterInfo::isSubRegisterEq(unsigned RegA,unsigned RegB) const
```

Возвращает результат isSuperRegisterEq с аргументами RegB, RegA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–435

```
434 Возвращает isSuperRegisterEq(RegB, RegA)
```

<a id="sym-1930234"></a>

## llvm::MCRegisterInfo::isSuperRegisterEq

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 439 · function

```
bool llvm::MCRegisterInfo::isSuperRegisterEq(unsigned RegA,unsigned RegB) const
```

AST · строки 439–441

```
440 Возвращает RegA == RegB || isSuperRegister(RegA, RegB)
```

<a id="sym-1930235"></a>

## llvm::MCSubRegIterator::MCSubRegIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 456 · function

```
llvm::MCSubRegIterator::MCSubRegIterator(unsigned Reg,const MCRegisterInfo * MCRI,bool IncludeSelf=false)
```

AST · строки 456–462

```
458 Вызывает init(Reg, MCRI->DiffLists + MCRI->get(Reg).SubRegs)
460 Если (!IncludeSelf)
461   Операция — ++*this
```

<a id="sym-1930236"></a>

## llvm::MCSubRegIndexIterator::MCSubRegIndexIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 473 · function

```
llvm::MCSubRegIndexIterator::MCSubRegIndexIterator(unsigned Reg,const MCRegisterInfo * MCRI)
```

AST · строки 473–476

```
474 Инициализирует — : SRIter(Reg, MCRI)
475 Записывает в SRIndex значение MCRI->SubRegIndices + MCRI->get(Reg).SubRegIndices
```

<a id="sym-1930237"></a>

## llvm::MCSubRegIndexIterator::getSubReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 479 · function

```
unsigned llvm::MCSubRegIndexIterator::getSubReg() const
```

AST · строки 479–481

```
480 Возвращает *SRIter
```

<a id="sym-1930238"></a>

## llvm::MCSubRegIndexIterator::getSubRegIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 483 · function

```
unsigned llvm::MCSubRegIndexIterator::getSubRegIndex() const
```

AST · строки 483–485

```
484 Возвращает *SRIndex
```

<a id="sym-1930239"></a>

## llvm::MCSubRegIndexIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 488 · function

```
bool llvm::MCSubRegIndexIterator::isValid() const
```

Возвращает результат SRIter.isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–488

```
488 Возвращает SRIter.isValid()
```

<a id="sym-1930240"></a>

## llvm::MCSubRegIndexIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 491 · function

```
void llvm::MCSubRegIndexIterator::operator ++()
```

AST · строки 491–494

```
492 Операция — ++SRIter
493 Операция — ++SRIndex
```

<a id="sym-1930241"></a>

## llvm::MCSuperRegIterator::MCSuperRegIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 501 · function

```
llvm::MCSuperRegIterator::MCSuperRegIterator()
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1930242"></a>

## llvm::MCSuperRegIterator::MCSuperRegIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 502 · function

```
llvm::MCSuperRegIterator::MCSuperRegIterator(unsigned Reg,const MCRegisterInfo * MCRI,bool IncludeSelf=false)
```

AST · строки 502–508

```
504 Вызывает init(Reg, MCRI->DiffLists + MCRI->get(Reg).SuperRegs)
506 Если (!IncludeSelf)
507   Операция — ++*this
```

<a id="sym-1930243"></a>

## llvm::MCRegisterInfo::isSuperRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 513 · function

```
bool llvm::MCRegisterInfo::isSuperRegister(unsigned RegA,unsigned RegB) const
```

AST · строки 513–518

```
514 Цикл — for (MCSuperRegIterator I(RegA, this); I.isValid(); ++I)
515   Если (*I == RegB)
516     Возвращает true
517 Возвращает false
```

<a id="sym-1930244"></a>

## llvm::MCRegUnitIterator::MCRegUnitIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 539 · function

```
llvm::MCRegUnitIterator::MCRegUnitIterator()
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1930245"></a>

## llvm::MCRegUnitIterator::MCRegUnitIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 540 · function

```
llvm::MCRegUnitIterator::MCRegUnitIterator(unsigned Reg,const MCRegisterInfo * MCRI)
```

AST · строки 540–556

```
541 Вызывает assert(Reg && "Null register has no regunits")
543 Объявляет — unsigned RU = MCRI->get(Reg).RegUnits;
544 Объявляет — unsigned Scale = RU & 15;
545 Объявляет — unsigned Offset = RU >> 4;
549 Вызывает init(Reg * Scale, MCRI->DiffLists + Offset)
555 Вызывает advance()
```

<a id="sym-1930246"></a>

## llvm::MCRegUnitMaskIterator::MCRegUnitMaskIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 565 · function

```
llvm::MCRegUnitMaskIterator::MCRegUnitMaskIterator()
```

AST · строки 565–565

```
565 Пустое тело функции.
```

<a id="sym-1930247"></a>

## llvm::MCRegUnitMaskIterator::MCRegUnitMaskIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 568 · function

```
llvm::MCRegUnitMaskIterator::MCRegUnitMaskIterator(unsigned Reg,const MCRegisterInfo * MCRI)
```

AST · строки 568–572

```
569 Инициализирует — : RUIter(Reg, MCRI)
570 Объявляет — uint16_t Idx = MCRI->get(Reg).RegUnitLaneMasks;
571 Записывает в MaskListIter значение &MCRI->RegUnitMaskSequences[Idx]
```

<a id="sym-1930248"></a>

## llvm::MCRegUnitMaskIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 575 · function

```
std::pair<unsigned,unsigned> llvm::MCRegUnitMaskIterator::operator *() const
```

Возвращает результат std::make_pair с аргументами *RUIter, *MaskListIter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–577

```
576 Возвращает std::make_pair(*RUIter, *MaskListIter)
```

<a id="sym-1930249"></a>

## llvm::MCRegUnitMaskIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 580 · function

```
bool llvm::MCRegUnitMaskIterator::isValid() const
```

Возвращает результат RUIter.isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–580

```
580 Возвращает RUIter.isValid()
```

<a id="sym-1930250"></a>

## llvm::MCRegUnitMaskIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 583 · function

```
void llvm::MCRegUnitMaskIterator::operator ++()
```

AST · строки 583–586

```
584 Операция — ++MaskListIter
585 Операция — ++RUIter
```

<a id="sym-1930251"></a>

## llvm::MCRegUnitRootIterator::MCRegUnitRootIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 603 · function

```
llvm::MCRegUnitRootIterator::MCRegUnitRootIterator()
```

AST · строки 603–603

```
603 Инициализирует — : Reg0(0), Reg1(0)
603 Пустое тело функции.
```

<a id="sym-1930252"></a>

## llvm::MCRegUnitRootIterator::MCRegUnitRootIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 604 · function

```
llvm::MCRegUnitRootIterator::MCRegUnitRootIterator(unsigned RegUnit,const MCRegisterInfo * MCRI)
```

AST · строки 604–608

```
605 Вызывает assert(RegUnit < MCRI->getNumRegUnits() && "Invalid register unit")
606 Записывает в Reg0 значение MCRI->RegUnitRoots[RegUnit][0]
607 Записывает в Reg1 значение MCRI->RegUnitRoots[RegUnit][1]
```

<a id="sym-1930253"></a>

## llvm::MCRegUnitRootIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 611 · function

```
unsigned llvm::MCRegUnitRootIterator::operator *() const
```

AST · строки 611–613

```
612 Возвращает Reg0
```

<a id="sym-1930254"></a>

## llvm::MCRegUnitRootIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 616 · function

```
bool llvm::MCRegUnitRootIterator::isValid() const
```

AST · строки 616–618

```
617 Возвращает Reg0
```

<a id="sym-1930255"></a>

## llvm::MCRegUnitRootIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 621 · function

```
void llvm::MCRegUnitRootIterator::operator ++()
```

AST · строки 621–625

```
622 Вызывает assert(isValid() && "Cannot move off the end of the list.")
623 Записывает в Reg0 значение Reg1
624 Записывает в Reg1 значение 0
```

<a id="sym-1930256"></a>

## llvm::MCRegAliasIterator::MCRegAliasIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 641 · function

```
llvm::MCRegAliasIterator::MCRegAliasIterator(unsigned Reg,const MCRegisterInfo * MCRI,bool IncludeSelf)
```

AST · строки 641–654

```
643 Инициализирует — : Reg(Reg), MCRI(MCRI), IncludeSelf(IncludeSelf)
646 Цикл — for (RI = MCRegUnitIterator(Reg, MCRI); RI.isValid(); ++RI)
647   Цикл — for (RRI = MCRegUnitRootIterator(*RI, MCRI); RRI.isValid(); ++RRI)
648     Цикл — for (SI = MCSuperRegIterator(*RRI, MCRI, true); SI.isValid(); ++SI)
649       Если (!(!IncludeSelf && Reg == *SI))
650         Завершает вызов без значения
```

<a id="sym-1930257"></a>

## llvm::MCRegAliasIterator::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 656 · function

```
bool llvm::MCRegAliasIterator::isValid() const
```

Возвращает результат RI.isValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–658

```
657 Возвращает RI.isValid()
```

<a id="sym-1930258"></a>

## llvm::MCRegAliasIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 660 · function

```
unsigned llvm::MCRegAliasIterator::operator *() const
```

AST · строки 660–663

```
661 Вызывает assert (SI.isValid() && "Cannot dereference an invalid iterator.")
662 Возвращает *SI
```

<a id="sym-1930259"></a>

## llvm::MCRegAliasIterator::advance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 665 · function

```
void llvm::MCRegAliasIterator::advance()
```

AST · строки 665–681

```
667 Операция — ++SI
668 Если (SI.isValid())
668   Завершает вызов без значения
670 Операция — ++RRI
671 Если (RRI.isValid())
672   Записывает в SI значение MCSuperRegIterator(*RRI, MCRI, true)
673   Завершает вызов без значения
676 Операция — ++RI
677 Если (RI.isValid())
678   Записывает в RRI значение MCRegUnitRootIterator(*RI, MCRI)
679   Записывает в SI значение MCSuperRegIterator(*RRI, MCRI, true)
```

<a id="sym-1930260"></a>

## llvm::MCRegAliasIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRegisterInfo.h, строка 683 · function

```
void llvm::MCRegAliasIterator::operator ++()
```

AST · строки 683–687

```
684 Вызывает assert(isValid() && "Cannot move off the end of the list.")
685 Тело цикла — do
685   Вызывает advance()
685 Условие продолжения — (!IncludeSelf && isValid() && *SI == Reg)
```

<a id="sym-1930261"></a>

## llvm::MCRelocationInfo::MCRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRelocationInfo.h, строка 31 · prototype

```
llvm::MCRelocationInfo::MCRelocationInfo(const MCRelocationInfo &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930262"></a>

## llvm::MCRelocationInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRelocationInfo.h, строка 32 · prototype

```
void llvm::MCRelocationInfo::operator =(const MCRelocationInfo &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930263"></a>

## llvm::MCRelocationInfo::MCRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRelocationInfo.h, строка 38 · prototype

```
llvm::MCRelocationInfo::MCRelocationInfo(MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930264"></a>

## llvm::MCRelocationInfo::~MCRelocationInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRelocationInfo.h, строка 39 · prototype

```
llvm::MCRelocationInfo::~MCRelocationInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930265"></a>

## llvm::MCRelocationInfo::createExprForRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRelocationInfo.h, строка 43 · prototype

```
const MCExpr * llvm::MCRelocationInfo::createExprForRelocation(object::RelocationRef Rel)
```

Комментарий исходника

```
\brief Create an MCExpr for the relocation \p Rel.
\returns If possible, an MCExpr corresponding to Rel, else 0.
```

<a id="sym-1930266"></a>

## llvm::MCRelocationInfo::createExprForCAPIVariantKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCRelocationInfo.h, строка 49 · prototype

```
const MCExpr * llvm::MCRelocationInfo::createExprForCAPIVariantKind(const MCExpr * SubExpr,unsigned VariantKind)
```

Комментарий исходника

```
\brief Create an MCExpr for the target-specific \p VariantKind.
The VariantKinds are defined in llvm-c/Disassembler.h.
Used by MCExternalSymbolizer.
\returns If possible, an MCExpr corresponding to VariantKind, else 0.
```

<a id="sym-1930267"></a>

## llvm::MCProcResourceDesc::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 47 · function

```
bool llvm::MCProcResourceDesc::operator ==(const MCProcResourceDesc & Other) const
```

AST · строки 47–50

```
48 Возвращает NumUnits == Other.NumUnits && SuperIdx == Other.SuperIdx && BufferSize == Other.BufferSize
```

<a id="sym-1930268"></a>

## llvm::MCWriteProcResEntry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 59 · function

```
bool llvm::MCWriteProcResEntry::operator ==(const MCWriteProcResEntry & Other) const
```

AST · строки 59–61

```
60 Возвращает ProcResourceIdx == Other.ProcResourceIdx && Cycles == Other.Cycles
```

<a id="sym-1930269"></a>

## llvm::MCWriteLatencyEntry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 73 · function

```
bool llvm::MCWriteLatencyEntry::operator ==(const MCWriteLatencyEntry & Other) const
```

AST · строки 73–75

```
74 Возвращает Cycles == Other.Cycles && WriteResourceID == Other.WriteResourceID
```

<a id="sym-1930270"></a>

## llvm::MCReadAdvanceEntry::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 91 · function

```
bool llvm::MCReadAdvanceEntry::operator ==(const MCReadAdvanceEntry & Other) const
```

AST · строки 91–94

```
92 Возвращает UseIdx == Other.UseIdx && WriteResourceID == Other.WriteResourceID && Cycles == Other.Cycles
```

<a id="sym-1930271"></a>

## llvm::MCSchedClassDesc::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 118 · function

```
bool llvm::MCSchedClassDesc::isValid() const
```

Результат определяет оператор != для левого операнда NumMicroOps и правого операнда InvalidNumMicroOps.

AST · строки 118–120

```
119 Возвращает NumMicroOps != InvalidNumMicroOps
```

<a id="sym-1930272"></a>

## llvm::MCSchedClassDesc::isVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 121 · function

```
bool llvm::MCSchedClassDesc::isVariant() const
```

Результат определяет оператор == для левого операнда NumMicroOps и правого операнда VariantNumMicroOps.

AST · строки 121–123

```
122 Возвращает NumMicroOps == VariantNumMicroOps
```

<a id="sym-1930273"></a>

## llvm::MCSchedModel::getProcessorID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 200 · function

```
unsigned llvm::MCSchedModel::getProcessorID() const
```

AST · строки 200–200

```
200 Возвращает ProcID
```

<a id="sym-1930274"></a>

## llvm::MCSchedModel::hasInstrSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 203 · function

```
bool llvm::MCSchedModel::hasInstrSchedModel() const
```

AST · строки 203–203

```
203 Возвращает SchedClassTable
```

<a id="sym-1930275"></a>

## llvm::MCSchedModel::isComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 207 · function

```
bool llvm::MCSchedModel::isComplete() const
```

AST · строки 207–207

```
207 Возвращает CompleteModel
```

<a id="sym-1930276"></a>

## llvm::MCSchedModel::getNumProcResourceKinds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 209 · function

```
unsigned llvm::MCSchedModel::getNumProcResourceKinds() const
```

AST · строки 209–211

```
210 Возвращает NumProcResourceKinds
```

<a id="sym-1930277"></a>

## llvm::MCSchedModel::getProcResource

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 213 · function

```
const MCProcResourceDesc * llvm::MCSchedModel::getProcResource(unsigned ProcResourceIdx) const
```

AST · строки 213–218

```
214 Вызывает assert(hasInstrSchedModel() && "No scheduling machine model")
216 Вызывает assert(ProcResourceIdx < NumProcResourceKinds && "bad proc resource idx")
217 Возвращает &ProcResourceTable[ProcResourceIdx]
```

<a id="sym-1930278"></a>

## llvm::MCSchedModel::getSchedClassDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 220 · function

```
const MCSchedClassDesc * llvm::MCSchedModel::getSchedClassDesc(unsigned SchedClassIdx) const
```

AST · строки 220–225

```
221 Вызывает assert(hasInstrSchedModel() && "No scheduling machine model")
223 Вызывает assert(SchedClassIdx < NumSchedClasses && "bad scheduling class idx")
224 Возвращает &SchedClassTable[SchedClassIdx]
```

<a id="sym-1930279"></a>

## llvm::MCSchedModel::GetDefaultSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSchedule.h, строка 228 · function

```
const MCSchedModel & llvm::MCSchedModel::GetDefaultSchedModel()
```

Границы Ctags · строки 228–228

```
228 Возвращает Default
```

<a id="sym-1930280"></a>

## llvm::ilist_node_traits::createNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 36 · prototype

```
MCFragment * llvm::ilist_node_traits::createNode(const MCFragment & V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930281"></a>

## llvm::ilist_node_traits::deleteNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 37 · prototype

```
void llvm::ilist_node_traits::deleteNode(MCFragment * V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930282"></a>

## llvm::ilist_node_traits::addNodeToList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 39 · function

```
void llvm::ilist_node_traits::addNodeToList(MCFragment *)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1930283"></a>

## llvm::ilist_node_traits::removeNodeFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 40 · function

```
void llvm::ilist_node_traits::removeNodeFromList(MCFragment *)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1930284"></a>

## llvm::ilist_node_traits::transferNodesFromList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 41 · function

```
void llvm::ilist_node_traits::transferNodesFromList(ilist_node_traits &,ilist_iterator<MCFragment>,ilist_iterator<MCFragment>)
```

AST · строки 41–43

```
43 Пустое тело функции.
```

<a id="sym-1930285"></a>

## llvm::MCSection::MCSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 68 · prototype

```
llvm::MCSection::MCSection(const MCSection &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930286"></a>

## llvm::MCSection::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 69 · prototype

```
void llvm::MCSection::operator =(const MCSection &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930287"></a>

## llvm::MCSection::MCSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 102 · prototype

```
llvm::MCSection::MCSection(SectionVariant V,SectionKind K,MCSymbol * Begin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930288"></a>

## llvm::MCSection::~MCSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 107 · prototype

```
llvm::MCSection::~MCSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930289"></a>

## llvm::MCSection::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 109 · function

```
SectionKind llvm::MCSection::getKind() const
```

AST · строки 109–109

```
109 Возвращает Kind
```

<a id="sym-1930290"></a>

## llvm::MCSection::getVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 111 · function

```
SectionVariant llvm::MCSection::getVariant() const
```

AST · строки 111–111

```
111 Возвращает Variant
```

<a id="sym-1930291"></a>

## llvm::MCSection::getBeginSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 113 · function

```
MCSymbol * llvm::MCSection::getBeginSymbol()
```

AST · строки 113–113

```
113 Возвращает Begin
```

<a id="sym-1930292"></a>

## llvm::MCSection::getBeginSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 114 · function

```
const MCSymbol * llvm::MCSection::getBeginSymbol() const
```

AST · строки 114–116

```
115 Возвращает const_cast<MCSection *>(this)->getBeginSymbol()
```

<a id="sym-1930293"></a>

## llvm::MCSection::setBeginSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 117 · function

```
void llvm::MCSection::setBeginSymbol(MCSymbol * Sym)
```

AST · строки 117–120

```
118 Вызывает assert(!Begin)
119 Записывает в Begin значение Sym
```

<a id="sym-1930294"></a>

## llvm::MCSection::getEndSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 121 · prototype

```
MCSymbol * llvm::MCSection::getEndSymbol(MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930295"></a>

## llvm::MCSection::hasEnded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 122 · prototype

```
bool llvm::MCSection::hasEnded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930296"></a>

## llvm::MCSection::getAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 124 · function

```
unsigned llvm::MCSection::getAlignment() const
```

AST · строки 124–124

```
124 Возвращает Alignment
```

<a id="sym-1930297"></a>

## llvm::MCSection::setAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 125 · function

```
void llvm::MCSection::setAlignment(unsigned Value)
```

Выполняет присваивание Alignment из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в Alignment значение Value
```

<a id="sym-1930298"></a>

## llvm::MCSection::getOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 127 · function

```
unsigned llvm::MCSection::getOrdinal() const
```

AST · строки 127–127

```
127 Возвращает Ordinal
```

<a id="sym-1930299"></a>

## llvm::MCSection::setOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 128 · function

```
void llvm::MCSection::setOrdinal(unsigned Value)
```

Выполняет присваивание Ordinal из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в Ordinal значение Value
```

<a id="sym-1930300"></a>

## llvm::MCSection::getLayoutOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 130 · function

```
unsigned llvm::MCSection::getLayoutOrder() const
```

AST · строки 130–130

```
130 Возвращает LayoutOrder
```

<a id="sym-1930301"></a>

## llvm::MCSection::setLayoutOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 131 · function

```
void llvm::MCSection::setLayoutOrder(unsigned Value)
```

Выполняет присваивание LayoutOrder из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в LayoutOrder значение Value
```

<a id="sym-1930302"></a>

## llvm::MCSection::getBundleLockState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 133 · function

```
BundleLockStateType llvm::MCSection::getBundleLockState() const
```

AST · строки 133–133

```
133 Возвращает BundleLockState
```

<a id="sym-1930303"></a>

## llvm::MCSection::setBundleLockState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 134 · prototype

```
void llvm::MCSection::setBundleLockState(BundleLockStateType NewState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930304"></a>

## llvm::MCSection::isBundleLocked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 135 · function

```
bool llvm::MCSection::isBundleLocked() const
```

Результат определяет оператор != для левого операнда BundleLockState и правого операнда NotBundleLocked.

AST · строки 135–135

```
135 Возвращает BundleLockState != NotBundleLocked
```

<a id="sym-1930305"></a>

## llvm::MCSection::isBundleGroupBeforeFirstInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 137 · function

```
bool llvm::MCSection::isBundleGroupBeforeFirstInst() const
```

AST · строки 137–139

```
138 Возвращает BundleGroupBeforeFirstInst
```

<a id="sym-1930306"></a>

## llvm::MCSection::setBundleGroupBeforeFirstInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 140 · function

```
void llvm::MCSection::setBundleGroupBeforeFirstInst(bool IsFirst)
```

Выполняет присваивание BundleGroupBeforeFirstInst из IsFirst. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–142

```
141 Записывает в BundleGroupBeforeFirstInst значение IsFirst
```

<a id="sym-1930307"></a>

## llvm::MCSection::hasInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 144 · function

```
bool llvm::MCSection::hasInstructions() const
```

AST · строки 144–144

```
144 Возвращает HasInstructions
```

<a id="sym-1930308"></a>

## llvm::MCSection::setHasInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 145 · function

```
void llvm::MCSection::setHasInstructions(bool Value)
```

Выполняет присваивание HasInstructions из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в HasInstructions значение Value
```

<a id="sym-1930309"></a>

## llvm::MCSection::isRegistered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 147 · function

```
bool llvm::MCSection::isRegistered() const
```

AST · строки 147–147

```
147 Возвращает IsRegistered
```

<a id="sym-1930310"></a>

## llvm::MCSection::setIsRegistered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 148 · function

```
void llvm::MCSection::setIsRegistered(bool Value)
```

Выполняет присваивание IsRegistered из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в IsRegistered значение Value
```

<a id="sym-1930311"></a>

## llvm::MCSection::getFragmentList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 150 · function

```
MCSection::FragmentListType & llvm::MCSection::getFragmentList()
```

Границы Ctags · строки 150–150

```
150 Возвращает Fragments
```

<a id="sym-1930312"></a>

## llvm::MCSection::getFragmentList

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 151 · function

```
const MCSection::FragmentListType & llvm::MCSection::getFragmentList() const
```

Границы Ctags · строки 151–153

```
152 Возвращает const_cast<MCSection *>(this)->getFragmentList()
```

<a id="sym-1930313"></a>

## llvm::MCSection::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 155 · prototype

```
MCSection::iterator llvm::MCSection::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930314"></a>

## llvm::MCSection::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 156 · function

```
MCSection::const_iterator llvm::MCSection::begin() const
```

AST · строки 156–158

```
157 Возвращает const_cast<MCSection *>(this)->begin()
```

<a id="sym-1930315"></a>

## llvm::MCSection::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 160 · prototype

```
MCSection::iterator llvm::MCSection::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930316"></a>

## llvm::MCSection::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 161 · function

```
MCSection::const_iterator llvm::MCSection::end() const
```

AST · строки 161–163

```
162 Возвращает const_cast<MCSection *>(this)->end()
```

<a id="sym-1930317"></a>

## llvm::MCSection::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 165 · prototype

```
MCSection::reverse_iterator llvm::MCSection::rbegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930318"></a>

## llvm::MCSection::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 166 · function

```
MCSection::const_reverse_iterator llvm::MCSection::rbegin() const
```

AST · строки 166–168

```
167 Возвращает const_cast<MCSection *>(this)->rbegin()
```

<a id="sym-1930319"></a>

## llvm::MCSection::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 170 · prototype

```
MCSection::reverse_iterator llvm::MCSection::rend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930320"></a>

## llvm::MCSection::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 171 · function

```
MCSection::const_reverse_iterator llvm::MCSection::rend() const
```

AST · строки 171–173

```
172 Возвращает const_cast<MCSection *>(this)->rend()
```

<a id="sym-1930321"></a>

## llvm::MCSection::getSubsectionInsertionPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 175 · prototype

```
MCSection::iterator llvm::MCSection::getSubsectionInsertionPoint(unsigned Subsection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930322"></a>

## llvm::MCSection::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 177 · prototype

```
void llvm::MCSection::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930323"></a>

## llvm::MCSection::PrintSwitchToSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 179 · prototype

```
void llvm::MCSection::PrintSwitchToSection(const MCAsmInfo & MAI,raw_ostream & OS,const MCExpr * Subsection) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930324"></a>

## llvm::MCSection::UseCodeAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 184 · prototype

```
bool llvm::MCSection::UseCodeAlign() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930325"></a>

## llvm::MCSection::isVirtualSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSection.h, строка 188 · prototype

```
bool llvm::MCSection::isVirtualSection() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930326"></a>

## llvm::MCSectionCOFF::MCSectionCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 47 · function

```
llvm::MCSectionCOFF::MCSectionCOFF(StringRef Section,unsigned Characteristics,MCSymbol * COMDATSymbol,int Selection,SectionKind K,MCSymbol * Begin)
```

AST · строки 47–55

```
50 Инициализирует — : MCSection(SV_COFF, K, Begin), SectionName(Section), Characteristics(Characteristics), COMDATSymbol(COMDATSymbol), Selection(Selection)
53 Вызывает assert ((Characteristics & 0x00F00000) == 0 && "alignment must not be set upon section creation")
```

<a id="sym-1930327"></a>

## llvm::MCSectionCOFF::ShouldOmitSectionDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 61 · prototype

```
bool llvm::MCSectionCOFF::ShouldOmitSectionDirective(StringRef Name,const MCAsmInfo & MAI) const
```

Комментарий исходника

```
ShouldOmitSectionDirective - Decides whether a '.section' directive
should be printed before the section name
```

<a id="sym-1930328"></a>

## llvm::MCSectionCOFF::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 63 · function

```
StringRef llvm::MCSectionCOFF::getSectionName() const
```

AST · строки 63–63

```
63 Возвращает SectionName
```

<a id="sym-1930329"></a>

## llvm::MCSectionCOFF::getCharacteristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 64 · function

```
unsigned llvm::MCSectionCOFF::getCharacteristics() const
```

AST · строки 64–64

```
64 Возвращает Characteristics
```

<a id="sym-1930330"></a>

## llvm::MCSectionCOFF::getCOMDATSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 65 · function

```
MCSymbol * llvm::MCSectionCOFF::getCOMDATSymbol() const
```

AST · строки 65–65

```
65 Возвращает COMDATSymbol
```

<a id="sym-1930331"></a>

## llvm::MCSectionCOFF::getSelection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 66 · function

```
int llvm::MCSectionCOFF::getSelection() const
```

AST · строки 66–66

```
66 Возвращает Selection
```

<a id="sym-1930332"></a>

## llvm::MCSectionCOFF::setSelection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 68 · prototype

```
void llvm::MCSectionCOFF::setSelection(int Selection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930333"></a>

## llvm::MCSectionCOFF::PrintSwitchToSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 70 · prototype

```
void llvm::MCSectionCOFF::PrintSwitchToSection(const MCAsmInfo & MAI,raw_ostream & OS,const MCExpr * Subsection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930334"></a>

## llvm::MCSectionCOFF::UseCodeAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 72 · prototype

```
bool llvm::MCSectionCOFF::UseCodeAlign() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930335"></a>

## llvm::MCSectionCOFF::isVirtualSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 73 · prototype

```
bool llvm::MCSectionCOFF::isVirtualSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930336"></a>

## llvm::MCSectionCOFF::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionCOFF.h, строка 75 · function

```
bool llvm::MCSectionCOFF::classof(const MCSection * S)
```

AST · строки 75–77

```
76 Возвращает S->getVariant() == SV_COFF
```

<a id="sym-1930337"></a>

## llvm::MCSectionELF::MCSectionELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 56 · function

```
llvm::MCSectionELF::MCSectionELF(StringRef Section,unsigned type,unsigned flags,SectionKind K,unsigned entrySize,const MCSymbolELF * group,unsigned UniqueID,MCSymbol * Begin,const MCSectionELF * Associated)
```

AST · строки 56–64

```
59 Инициализирует — : MCSection(SV_ELF, K, Begin), SectionName(Section), Type(type), Flags(flags), UniqueID(UniqueID), EntrySize(entrySize), Group(group), Associated(Associated)
62 Если (Group)
63   Вызывает Group->setIsSignature()
```

<a id="sym-1930338"></a>

## llvm::MCSectionELF::setSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 67 · function

```
void llvm::MCSectionELF::setSectionName(StringRef Name)
```

Выполняет присваивание SectionName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в SectionName значение Name
```

<a id="sym-1930339"></a>

## llvm::MCSectionELF::ShouldOmitSectionDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 73 · prototype

```
bool llvm::MCSectionELF::ShouldOmitSectionDirective(StringRef Name,const MCAsmInfo & MAI) const
```

Комментарий исходника

```
ShouldOmitSectionDirective - Decides whether a '.section' directive
should be printed before the section name
```

<a id="sym-1930340"></a>

## llvm::MCSectionELF::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 75 · function

```
StringRef llvm::MCSectionELF::getSectionName() const
```

AST · строки 75–75

```
75 Возвращает SectionName
```

<a id="sym-1930341"></a>

## llvm::MCSectionELF::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 76 · function

```
unsigned llvm::MCSectionELF::getType() const
```

AST · строки 76–76

```
76 Возвращает Type
```

<a id="sym-1930342"></a>

## llvm::MCSectionELF::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 77 · function

```
unsigned llvm::MCSectionELF::getFlags() const
```

AST · строки 77–77

```
77 Возвращает Flags
```

<a id="sym-1930343"></a>

## llvm::MCSectionELF::getEntrySize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 78 · function

```
unsigned llvm::MCSectionELF::getEntrySize() const
```

AST · строки 78–78

```
78 Возвращает EntrySize
```

<a id="sym-1930344"></a>

## llvm::MCSectionELF::getGroup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 79 · function

```
const MCSymbolELF * llvm::MCSectionELF::getGroup() const
```

AST · строки 79–79

```
79 Возвращает Group
```

<a id="sym-1930345"></a>

## llvm::MCSectionELF::PrintSwitchToSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 81 · prototype

```
void llvm::MCSectionELF::PrintSwitchToSection(const MCAsmInfo & MAI,raw_ostream & OS,const MCExpr * Subsection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930346"></a>

## llvm::MCSectionELF::UseCodeAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 83 · prototype

```
bool llvm::MCSectionELF::UseCodeAlign() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930347"></a>

## llvm::MCSectionELF::isVirtualSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 84 · prototype

```
bool llvm::MCSectionELF::isVirtualSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930348"></a>

## llvm::MCSectionELF::isUnique

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 86 · function

```
bool llvm::MCSectionELF::isUnique() const
```

AST · строки 86–86

```
86 Возвращает UniqueID != ~0U
```

<a id="sym-1930349"></a>

## llvm::MCSectionELF::getUniqueID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 87 · function

```
unsigned llvm::MCSectionELF::getUniqueID() const
```

AST · строки 87–87

```
87 Возвращает UniqueID
```

<a id="sym-1930350"></a>

## llvm::MCSectionELF::getAssociatedSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 89 · function

```
const MCSectionELF * llvm::MCSectionELF::getAssociatedSection() const
```

AST · строки 89–89

```
89 Возвращает Associated
```

<a id="sym-1930351"></a>

## llvm::MCSectionELF::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionELF.h, строка 91 · function

```
bool llvm::MCSectionELF::classof(const MCSection * S)
```

AST · строки 91–93

```
92 Возвращает S->getVariant() == SV_ELF
```

<a id="sym-1930352"></a>

## llvm::MCSectionMachO::MCSectionMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 38 · prototype

```
llvm::MCSectionMachO::MCSectionMachO(StringRef Segment,StringRef Section,unsigned TAA,unsigned reserved2,SectionKind K,MCSymbol * Begin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930353"></a>

## llvm::MCSectionMachO::getSegmentName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 43 · function

```
StringRef llvm::MCSectionMachO::getSegmentName() const
```

AST · строки 43–48

```
45 Если (SegmentName[15])
46   Возвращает StringRef(SegmentName, 16)
47 Возвращает StringRef(SegmentName)
```

<a id="sym-1930354"></a>

## llvm::MCSectionMachO::getSectionName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 49 · function

```
StringRef llvm::MCSectionMachO::getSectionName() const
```

AST · строки 49–54

```
51 Если (SectionName[15])
52   Возвращает StringRef(SectionName, 16)
53 Возвращает StringRef(SectionName)
```

<a id="sym-1930355"></a>

## llvm::MCSectionMachO::getTypeAndAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 56 · function

```
unsigned llvm::MCSectionMachO::getTypeAndAttributes() const
```

AST · строки 56–56

```
56 Возвращает TypeAndAttributes
```

<a id="sym-1930356"></a>

## llvm::MCSectionMachO::getStubSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 57 · function

```
unsigned llvm::MCSectionMachO::getStubSize() const
```

AST · строки 57–57

```
57 Возвращает Reserved2
```

<a id="sym-1930357"></a>

## llvm::MCSectionMachO::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 59 · function

```
MachO::SectionType llvm::MCSectionMachO::getType() const
```

AST · строки 59–62

```
60 Возвращает static_cast<MachO::SectionType>(TypeAndAttributes & MachO::SECTION_TYPE)
```

<a id="sym-1930358"></a>

## llvm::MCSectionMachO::hasAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 63 · function

```
bool llvm::MCSectionMachO::hasAttribute(unsigned Value) const
```

AST · строки 63–65

```
64 Возвращает (TypeAndAttributes & Value) != 0
```

<a id="sym-1930359"></a>

## llvm::MCSectionMachO::ParseSectionSpecifier

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 73 · prototype

```
std::string llvm::MCSectionMachO::ParseSectionSpecifier(StringRef Spec,StringRef & Segment,StringRef & Section,unsigned & TAA,bool & TAAParsed,unsigned & StubSize)
```

Комментарий исходника

```
ParseSectionSpecifier - Parse the section specifier indicated by "Spec".
This is a string that can appear after a .section directive in a mach-o
flavored .s file.  If successful, this fills in the specified Out
parameters and returns an empty string.  When an invalid section
specifier is present, this returns a string indicating the problem.
If no TAA was parsed, TAA is not altered, and TAAWasSet becomes false.
```

<a id="sym-1930360"></a>

## llvm::MCSectionMachO::PrintSwitchToSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 80 · prototype

```
void llvm::MCSectionMachO::PrintSwitchToSection(const MCAsmInfo & MAI,raw_ostream & OS,const MCExpr * Subsection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930361"></a>

## llvm::MCSectionMachO::UseCodeAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 82 · prototype

```
bool llvm::MCSectionMachO::UseCodeAlign() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930362"></a>

## llvm::MCSectionMachO::isVirtualSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 83 · prototype

```
bool llvm::MCSectionMachO::isVirtualSection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930363"></a>

## llvm::MCSectionMachO::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSectionMachO.h, строка 85 · function

```
bool llvm::MCSectionMachO::classof(const MCSection * S)
```

AST · строки 85–87

```
86 Возвращает S->getVariant() == SV_MachO
```

<a id="sym-1930364"></a>

## llvm::MCTargetStreamer::MCTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 79 · prototype

```
llvm::MCTargetStreamer::MCTargetStreamer(MCStreamer & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930365"></a>

## llvm::MCTargetStreamer::~MCTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 80 · prototype

```
llvm::MCTargetStreamer::~MCTargetStreamer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930366"></a>

## llvm::MCTargetStreamer::getStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 82 · function

```
MCStreamer & llvm::MCTargetStreamer::getStreamer()
```

Границы Ctags · строки 82–82

```
82 Возвращает Streamer
```

<a id="sym-1930367"></a>

## llvm::MCTargetStreamer::emitLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 85 · prototype

```
void llvm::MCTargetStreamer::emitLabel(MCSymbol * Symbol)
```

Комментарий исходника

```
Allow a target to add behavior to the EmitLabel of MCStreamer.
```

<a id="sym-1930368"></a>

## llvm::MCTargetStreamer::emitAssignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 87 · prototype

```
void llvm::MCTargetStreamer::emitAssignment(MCSymbol * Symbol,const MCExpr * Value)
```

Комментарий исходника

```
Allow a target to add behavior to the emitAssignment of MCStreamer.
```

<a id="sym-1930369"></a>

## llvm::MCTargetStreamer::prettyPrintAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 89 · prototype

```
void llvm::MCTargetStreamer::prettyPrintAsm(MCInstPrinter & InstPrinter,raw_ostream & OS,const MCInst & Inst,const MCSubtargetInfo & STI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930370"></a>

## llvm::MCTargetStreamer::finish

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 92 · prototype

```
void llvm::MCTargetStreamer::finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930371"></a>

## llvm::ARMTargetStreamer::ARMTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 99 · prototype

```
llvm::ARMTargetStreamer::ARMTargetStreamer(MCStreamer & S)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930372"></a>

## llvm::ARMTargetStreamer::emitFnStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 102 · prototype

```
void llvm::ARMTargetStreamer::emitFnStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930373"></a>

## llvm::ARMTargetStreamer::emitFnEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 103 · prototype

```
void llvm::ARMTargetStreamer::emitFnEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930374"></a>

## llvm::ARMTargetStreamer::emitCantUnwind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 104 · prototype

```
void llvm::ARMTargetStreamer::emitCantUnwind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930375"></a>

## llvm::ARMTargetStreamer::emitPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 105 · prototype

```
void llvm::ARMTargetStreamer::emitPersonality(const MCSymbol * Personality)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930376"></a>

## llvm::ARMTargetStreamer::emitPersonalityIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 106 · prototype

```
void llvm::ARMTargetStreamer::emitPersonalityIndex(unsigned Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930377"></a>

## llvm::ARMTargetStreamer::emitHandlerData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 107 · prototype

```
void llvm::ARMTargetStreamer::emitHandlerData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930378"></a>

## llvm::ARMTargetStreamer::emitSetFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 108 · prototype

```
void llvm::ARMTargetStreamer::emitSetFP(unsigned FpReg,unsigned SpReg,int64_t Offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930379"></a>

## llvm::ARMTargetStreamer::emitMovSP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 110 · prototype

```
void llvm::ARMTargetStreamer::emitMovSP(unsigned Reg,int64_t Offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930380"></a>

## llvm::ARMTargetStreamer::emitPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 111 · prototype

```
void llvm::ARMTargetStreamer::emitPad(int64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930381"></a>

## llvm::ARMTargetStreamer::emitRegSave

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 112 · prototype

```
void llvm::ARMTargetStreamer::emitRegSave(const SmallVectorImpl<unsigned> & RegList,bool isVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930382"></a>

## llvm::ARMTargetStreamer::emitUnwindRaw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 114 · prototype

```
void llvm::ARMTargetStreamer::emitUnwindRaw(int64_t StackOffset,const SmallVectorImpl<uint8_t> & Opcodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930383"></a>

## llvm::ARMTargetStreamer::switchVendor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 117 · prototype

```
void llvm::ARMTargetStreamer::switchVendor(StringRef Vendor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930384"></a>

## llvm::ARMTargetStreamer::emitAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 118 · prototype

```
void llvm::ARMTargetStreamer::emitAttribute(unsigned Attribute,unsigned Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930385"></a>

## llvm::ARMTargetStreamer::emitTextAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 119 · prototype

```
void llvm::ARMTargetStreamer::emitTextAttribute(unsigned Attribute,StringRef String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930386"></a>

## llvm::ARMTargetStreamer::emitIntTextAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 120 · prototype

```
void llvm::ARMTargetStreamer::emitIntTextAttribute(unsigned Attribute,unsigned IntValue,StringRef StringValue="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1930387"></a>

## llvm::ARMTargetStreamer::emitFPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 122 · prototype

```
void llvm::ARMTargetStreamer::emitFPU(unsigned FPU)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930388"></a>

## llvm::ARMTargetStreamer::emitArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 123 · prototype

```
void llvm::ARMTargetStreamer::emitArch(unsigned Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930389"></a>

## llvm::ARMTargetStreamer::emitArchExtension

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 124 · prototype

```
void llvm::ARMTargetStreamer::emitArchExtension(unsigned ArchExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930390"></a>

## llvm::ARMTargetStreamer::emitObjectArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 125 · prototype

```
void llvm::ARMTargetStreamer::emitObjectArch(unsigned Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930391"></a>

## llvm::ARMTargetStreamer::finishAttributeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 126 · prototype

```
void llvm::ARMTargetStreamer::finishAttributeSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930392"></a>

## llvm::ARMTargetStreamer::emitInst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 127 · prototype

```
void llvm::ARMTargetStreamer::emitInst(uint32_t Inst,char Suffix='\0')
```

Реализация для этой записи пока не установлена.

<a id="sym-1930393"></a>

## llvm::ARMTargetStreamer::AnnotateTLSDescriptorSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 129 · prototype

```
void llvm::ARMTargetStreamer::AnnotateTLSDescriptorSequence(const MCSymbolRefExpr * SRE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930394"></a>

## llvm::ARMTargetStreamer::emitThumbSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 131 · prototype

```
void llvm::ARMTargetStreamer::emitThumbSet(MCSymbol * Symbol,const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930395"></a>

## llvm::ARMTargetStreamer::finish

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 133 · prototype

```
void llvm::ARMTargetStreamer::finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930396"></a>

## llvm::ARMTargetStreamer::addConstantPoolEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 138 · prototype

```
const MCExpr * llvm::ARMTargetStreamer::addConstantPoolEntry(const MCExpr *)
```

Комментарий исходника

```
Callback used to implement the ldr= pseudo.
Add a new entry to the constant pool for the current section and return an
MCExpr that can be used to refer to the constant pool location.
```

<a id="sym-1930397"></a>

## llvm::ARMTargetStreamer::emitCurrentConstantPool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 142 · prototype

```
void llvm::ARMTargetStreamer::emitCurrentConstantPool()
```

Комментарий исходника

```
Callback used to implemnt the .ltorg directive.
Emit contents of constant pool for the current section.
```

<a id="sym-1930398"></a>

## llvm::MCStreamer::MCStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 162 · prototype

```
llvm::MCStreamer::MCStreamer(const MCStreamer &)
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930399"></a>

## llvm::MCStreamer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 163 · prototype

```
MCStreamer & llvm::MCStreamer::operator =(const MCStreamer &)
```

Явное объявление · строки 163–163

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930400"></a>

## llvm::MCStreamer::getCurrentDwarfFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 166 · prototype

```
MCDwarfFrameInfo * llvm::MCStreamer::getCurrentDwarfFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930401"></a>

## llvm::MCStreamer::EnsureValidDwarfFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 167 · prototype

```
void llvm::MCStreamer::EnsureValidDwarfFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930402"></a>

## llvm::MCStreamer::EmitCFICommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 169 · prototype

```
MCSymbol * llvm::MCStreamer::EmitCFICommon()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930403"></a>

## llvm::MCStreamer::EnsureValidWinFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 173 · prototype

```
void llvm::MCStreamer::EnsureValidWinFrameInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930404"></a>

## llvm::MCStreamer::MCStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 184 · prototype

```
llvm::MCStreamer::MCStreamer(MCContext & Ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930405"></a>

## llvm::MCStreamer::EmitCFIStartProcImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 186 · prototype

```
void llvm::MCStreamer::EmitCFIStartProcImpl(MCDwarfFrameInfo & Frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930406"></a>

## llvm::MCStreamer::EmitCFIEndProcImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 187 · prototype

```
void llvm::MCStreamer::EmitCFIEndProcImpl(MCDwarfFrameInfo & CurFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930407"></a>

## llvm::MCStreamer::getCurrentWinFrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 189 · function

```
WinEH::FrameInfo * llvm::MCStreamer::getCurrentWinFrameInfo()
```

AST · строки 189–191

```
190 Возвращает CurrentWinFrameInfo
```

<a id="sym-1930408"></a>

## llvm::MCStreamer::EmitWindowsUnwindTables

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 193 · prototype

```
void llvm::MCStreamer::EmitWindowsUnwindTables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930409"></a>

## llvm::MCStreamer::EmitRawTextImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 195 · prototype

```
void llvm::MCStreamer::EmitRawTextImpl(StringRef String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930410"></a>

## llvm::MCStreamer::~MCStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 198 · prototype

```
llvm::MCStreamer::~MCStreamer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930411"></a>

## llvm::MCStreamer::visitUsedExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 200 · prototype

```
void llvm::MCStreamer::visitUsedExpr(const MCExpr & Expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930412"></a>

## llvm::MCStreamer::visitUsedSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 201 · prototype

```
void llvm::MCStreamer::visitUsedSymbol(const MCSymbol & Sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930413"></a>

## llvm::MCStreamer::setTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 203 · function

```
void llvm::MCStreamer::setTargetStreamer(MCTargetStreamer * TS)
```

Передаёт управление TargetStreamer.reset с аргументами TS. Сам вызов записан как отдельная инструкция.

AST · строки 203–205

```
204 Вызывает TargetStreamer.reset(TS)
```

<a id="sym-1930414"></a>

## llvm::MCStreamer::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 209 · prototype

```
void llvm::MCStreamer::reset()
```

Комментарий исходника

```
State management
```

<a id="sym-1930415"></a>

## llvm::MCStreamer::getContext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 211 · function

```
MCContext & llvm::MCStreamer::getContext() const
```

Границы Ctags · строки 211–211

```
211 Возвращает Context
```

<a id="sym-1930416"></a>

## llvm::MCStreamer::getTargetStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 213 · function

```
MCTargetStreamer * llvm::MCStreamer::getTargetStreamer()
```

Возвращает результат TargetStreamer.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает TargetStreamer.get()
```

<a id="sym-1930417"></a>

## llvm::MCStreamer::getNumFrameInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 217 · function

```
unsigned llvm::MCStreamer::getNumFrameInfos()
```

Возвращает результат DwarfFrameInfos.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает DwarfFrameInfos.size()
```

<a id="sym-1930418"></a>

## llvm::MCStreamer::getDwarfFrameInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 218 · function

```
ArrayRef<MCDwarfFrameInfo> llvm::MCStreamer::getDwarfFrameInfos() const
```

AST · строки 218–220

```
219 Возвращает DwarfFrameInfos
```

<a id="sym-1930419"></a>

## llvm::MCStreamer::getNumWinFrameInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 222 · function

```
unsigned llvm::MCStreamer::getNumWinFrameInfos()
```

Возвращает результат WinFrameInfos.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает WinFrameInfos.size()
```

<a id="sym-1930420"></a>

## llvm::MCStreamer::getWinFrameInfos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 223 · function

```
ArrayRef<WinEH::FrameInfo * > llvm::MCStreamer::getWinFrameInfos() const
```

AST · строки 223–225

```
224 Возвращает WinFrameInfos
```

<a id="sym-1930421"></a>

## llvm::MCStreamer::generateCompactUnwindEncodings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 227 · prototype

```
void llvm::MCStreamer::generateCompactUnwindEncodings(MCAsmBackend * MAB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930422"></a>

## llvm::MCStreamer::isVerboseAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 234 · function

```
bool llvm::MCStreamer::isVerboseAsm() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 234–234

```
234 Возвращает false
```

<a id="sym-1930423"></a>

## llvm::MCStreamer::hasRawTextSupport

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 238 · function

```
bool llvm::MCStreamer::hasRawTextSupport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–238

```
238 Возвращает false
```

<a id="sym-1930424"></a>

## llvm::MCStreamer::isIntegratedAssemblerRequired

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 242 · function

```
bool llvm::MCStreamer::isIntegratedAssemblerRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–242

```
242 Возвращает false
```

<a id="sym-1930425"></a>

## llvm::MCStreamer::AddComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 253 · function

```
void llvm::MCStreamer::AddComment(const Twine & T)
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1930426"></a>

## llvm::MCStreamer::GetCommentOS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 258 · prototype

```
raw_ostream & llvm::MCStreamer::GetCommentOS()
```

Комментарий исходника

```
\brief Return a raw_ostream that comments can be written to. Unlike
AddComment, you are required to terminate comments with \n if you use this
method.
```

<a id="sym-1930427"></a>

## llvm::MCStreamer::emitRawComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 264 · prototype

```
void llvm::MCStreamer::emitRawComment(const Twine & T,bool TabPrefix=true)
```

Комментарий исходника

```
\brief Print T and prefix it with the comment string (normally #) and
optionally a tab. This prints the comment immediately, not at the end of
the current line. It is basically a safe version of EmitRawText: since it
only prints comments, the object streamer ignores it instead of asserting.
```

<a id="sym-1930428"></a>

## llvm::MCStreamer::AddBlankLine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 267 · function

```
void llvm::MCStreamer::AddBlankLine()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1930429"></a>

## llvm::MCStreamer::getCurrentSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 275 · function

```
MCSectionSubPair llvm::MCStreamer::getCurrentSection() const
```

AST · строки 275–279

```
276 Если (!SectionStack.empty())
277   Возвращает SectionStack.back().first
278 Возвращает MCSectionSubPair()
```

<a id="sym-1930430"></a>

## llvm::MCStreamer::getCurrentSectionOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 280 · function

```
MCSection * llvm::MCStreamer::getCurrentSectionOnly() const
```

AST · строки 280–280

```
280 Возвращает getCurrentSection().first
```

<a id="sym-1930431"></a>

## llvm::MCStreamer::getPreviousSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 283 · function

```
MCSectionSubPair llvm::MCStreamer::getPreviousSection() const
```

AST · строки 283–287

```
284 Если (!SectionStack.empty())
285   Возвращает SectionStack.back().second
286 Возвращает MCSectionSubPair()
```

<a id="sym-1930432"></a>

## llvm::MCStreamer::GetSymbolOrder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 291 · function

```
unsigned llvm::MCStreamer::GetSymbolOrder(const MCSymbol * Sym) const
```

Возвращает результат SymbolOrdering.lookup с аргументами Sym. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–293

```
292 Возвращает SymbolOrdering.lookup(Sym)
```

<a id="sym-1930433"></a>

## llvm::MCStreamer::ChangeSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 299 · prototype

```
void llvm::MCStreamer::ChangeSection(MCSection *,const MCExpr *)
```

Комментарий исходника

```
\brief Update streamer for a new active section.

This is called by PopSection and SwitchSection, if the current
section changes.
```

<a id="sym-1930434"></a>

## llvm::MCStreamer::PushSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 302 · function

```
void llvm::MCStreamer::PushSection()
```

AST · строки 302–305

```
303 Вызывает SectionStack.push_back( std::make_pair(getCurrentSection(), getPreviousSection()))
```

<a id="sym-1930435"></a>

## llvm::MCStreamer::PopSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 311 · function

```
bool llvm::MCStreamer::PopSection()
```

AST · строки 311–324

```
312 Если (SectionStack.size() <= 1)
313   Возвращает false
314 Объявляет — auto I = SectionStack.end();
315 Операция — --I
316 Объявляет — MCSectionSubPair OldSection = I->first;
317 Операция — --I
318 Объявляет — MCSectionSubPair NewSection = I->first;
320 Если (OldSection != NewSection)
321   Вызывает ChangeSection(NewSection.first, NewSection.second)
322 Вызывает SectionStack.pop_back()
323 Возвращает true
```

<a id="sym-1930436"></a>

## llvm::MCStreamer::SubSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 326 · function

```
bool llvm::MCStreamer::SubSection(const MCExpr * Subsection)
```

AST · строки 326–332

```
327 Если (SectionStack.empty())
328   Возвращает false
330 Вызывает SwitchSection(SectionStack.back().first.first, Subsection)
331 Возвращает true
```

<a id="sym-1930437"></a>

## llvm::MCStreamer::SwitchSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 338 · prototype

```
void llvm::MCStreamer::SwitchSection(MCSection * Section,const MCExpr * Subsection=nullptr)
```

Комментарий исходника

```
Set the current section where code is being emitted to \p Section.  This
is required to update CurSection.

This corresponds to assembler directives like .section, .text, etc.
```

<a id="sym-1930438"></a>

## llvm::MCStreamer::SwitchSectionNoChange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 344 · function

```
void llvm::MCStreamer::SwitchSectionNoChange(MCSection * Section,const MCExpr * Subsection=nullptr)
```

AST · строки 344–351

```
346 Вызывает assert(Section && "Cannot switch to a null section!")
347 Объявляет — MCSectionSubPair curSection = SectionStack.back().first;
348 Записывает в SectionStack.back().second значение curSection
349 Если (MCSectionSubPair(Section, Subsection) != curSection)
350   Записывает в SectionStack.back().first значение MCSectionSubPair(Section, Subsection)
```

<a id="sym-1930439"></a>

## llvm::MCStreamer::InitSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 354 · prototype

```
void llvm::MCStreamer::InitSections(bool NoExecStack)
```

Комментарий исходника

```
\brief Create the default sections and set the initial one.
```

<a id="sym-1930440"></a>

## llvm::MCStreamer::endSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 356 · prototype

```
MCSymbol * llvm::MCStreamer::endSection(MCSection * Section)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930441"></a>

## llvm::MCStreamer::AssignSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 362 · prototype

```
void llvm::MCStreamer::AssignSection(MCSymbol * Symbol,MCSection * Section)
```

Комментарий исходника

```
\brief Sets the symbol's section.

Each emitted symbol will be tracked in the ordering table,
so we can sort on them later.
```

<a id="sym-1930442"></a>

## llvm::MCStreamer::EmitLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 374 · prototype

```
void llvm::MCStreamer::EmitLabel(MCSymbol * Symbol)
```

Комментарий исходника

```
\brief Emit a label for \p Symbol into the current section.

This corresponds to an assembler statement such as:
foo:

\param Symbol - The symbol to emit. A given symbol should only be
emitted as a label once, and symbols emitted as a label should never be
used in an assignment.
FIXME: These emission are non-const because we mutate the symbol to
add the section we're emitting it to later.
```

<a id="sym-1930443"></a>

## llvm::MCStreamer::EmitEHSymAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 376 · prototype

```
void llvm::MCStreamer::EmitEHSymAttributes(const MCSymbol * Symbol,MCSymbol * EHSymbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930444"></a>

## llvm::MCStreamer::EmitAssemblerFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 379 · prototype

```
void llvm::MCStreamer::EmitAssemblerFlag(MCAssemblerFlag Flag)
```

Комментарий исходника

```
\brief Note in the output the specified \p Flag.
```

<a id="sym-1930445"></a>

## llvm::MCStreamer::EmitLinkerOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 383 · function

```
void llvm::MCStreamer::EmitLinkerOptions(ArrayRef<std::string> Kind)
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-1930446"></a>

## llvm::MCStreamer::EmitDataRegion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 386 · function

```
void llvm::MCStreamer::EmitDataRegion(MCDataRegionType Kind)
```

AST · строки 386–386

```
386 Пустое тело функции.
```

<a id="sym-1930447"></a>

## llvm::MCStreamer::EmitVersionMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 389 · function

```
void llvm::MCStreamer::EmitVersionMin(MCVersionMinType,unsigned Major,unsigned Minor,unsigned Update)
```

AST · строки 389–390

```
390 Пустое тело функции.
```

<a id="sym-1930448"></a>

## llvm::MCStreamer::EmitThumbFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 394 · prototype

```
void llvm::MCStreamer::EmitThumbFunc(MCSymbol * Func)
```

Комментарий исходника

```
\brief Note in the output that the specified \p Func is a Thumb mode
function (ARM target only).
```

<a id="sym-1930449"></a>

## llvm::MCStreamer::EmitAssignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 407 · prototype

```
void llvm::MCStreamer::EmitAssignment(MCSymbol * Symbol,const MCExpr * Value)
```

Комментарий исходника

```
\brief Emit an assignment of \p Value to \p Symbol.

This corresponds to an assembler statement such as:
symbol = value

The assignment generates no code, but has the side effect of binding the
value in the current context. For the assembly streamer, this prints the
binding into the .s file.

\param Symbol - The symbol being assigned to.
\param Value - The value for the symbol.
```

<a id="sym-1930450"></a>

## llvm::MCStreamer::EmitWeakReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 416 · prototype

```
void llvm::MCStreamer::EmitWeakReference(MCSymbol * Alias,const MCSymbol * Symbol)
```

Комментарий исходника

```
\brief Emit an weak reference from \p Alias to \p Symbol.

This corresponds to an assembler statement such as:
.weakref alias, symbol

\param Alias - The alias that is being created.
\param Symbol - The symbol being aliased.
```

<a id="sym-1930451"></a>

## llvm::MCStreamer::EmitSymbolAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 419 · prototype

```
bool llvm::MCStreamer::EmitSymbolAttribute(MCSymbol * Symbol,MCSymbolAttr Attribute)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930452"></a>

## llvm::MCStreamer::EmitSymbolDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 426 · prototype

```
void llvm::MCStreamer::EmitSymbolDesc(MCSymbol * Symbol,unsigned DescValue)
```

Комментарий исходника

```
\brief Set the \p DescValue for the \p Symbol.

\param Symbol - The symbol to have its n_desc field set.
\param DescValue - The value to set into the n_desc field.
```

<a id="sym-1930453"></a>

## llvm::MCStreamer::BeginCOFFSymbolDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 431 · prototype

```
void llvm::MCStreamer::BeginCOFFSymbolDef(const MCSymbol * Symbol)
```

Комментарий исходника

```
\brief Start emitting COFF symbol definition

\param Symbol - The symbol to have its External & Type fields set.
```

<a id="sym-1930454"></a>

## llvm::MCStreamer::EmitCOFFSymbolStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 436 · prototype

```
void llvm::MCStreamer::EmitCOFFSymbolStorageClass(int StorageClass)
```

Комментарий исходника

```
\brief Emit the storage class of the symbol.

\param StorageClass - The storage class the symbol should have.
```

<a id="sym-1930455"></a>

## llvm::MCStreamer::EmitCOFFSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 441 · prototype

```
void llvm::MCStreamer::EmitCOFFSymbolType(int Type)
```

Комментарий исходника

```
\brief Emit the type of the symbol.

\param Type - A COFF type identifier (see COFF::SymbolType in X86COFF.h)
```

<a id="sym-1930456"></a>

## llvm::MCStreamer::EndCOFFSymbolDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 444 · prototype

```
void llvm::MCStreamer::EndCOFFSymbolDef()
```

Комментарий исходника

```
\brief Marks the end of the symbol definition.
```

<a id="sym-1930457"></a>

## llvm::MCStreamer::EmitCOFFSafeSEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 446 · prototype

```
void llvm::MCStreamer::EmitCOFFSafeSEH(MCSymbol const * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930458"></a>

## llvm::MCStreamer::EmitCOFFSectionIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 451 · prototype

```
void llvm::MCStreamer::EmitCOFFSectionIndex(MCSymbol const * Symbol)
```

Комментарий исходника

```
\brief Emits a COFF section index.

\param Symbol - Symbol the section number relocation should point to.
```

<a id="sym-1930459"></a>

## llvm::MCStreamer::EmitCOFFSecRel32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 456 · prototype

```
void llvm::MCStreamer::EmitCOFFSecRel32(MCSymbol const * Symbol)
```

Комментарий исходника

```
\brief Emits a COFF section relative relocation.

\param Symbol - Symbol the section relative relocation should point to.
```

<a id="sym-1930460"></a>

## llvm::MCStreamer::emitELFSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 462 · prototype

```
void llvm::MCStreamer::emitELFSize(MCSymbolELF * Symbol,const MCExpr * Value)
```

Комментарий исходника

```
\brief Emit an ELF .size directive.

This corresponds to an assembler statement such as:
.size symbol, expression
```

<a id="sym-1930461"></a>

## llvm::MCStreamer::EmitLOHDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 466 · function

```
void llvm::MCStreamer::EmitLOHDirective(MCLOHType Kind,const MCLOHArgs & Args)
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-1930462"></a>

## llvm::MCStreamer::EmitCommonSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 474 · prototype

```
void llvm::MCStreamer::EmitCommonSymbol(MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930463"></a>

## llvm::MCStreamer::EmitLocalCommonSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 482 · prototype

```
void llvm::MCStreamer::EmitLocalCommonSymbol(MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Комментарий исходника

```
\brief Emit a local common (.lcomm) symbol.

\param Symbol - The common symbol to emit.
\param Size - The size of the common symbol.
\param ByteAlignment - The alignment of the common symbol in bytes.
```

<a id="sym-1930464"></a>

## llvm::MCStreamer::EmitZerofill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 492 · prototype

```
void llvm::MCStreamer::EmitZerofill(MCSection * Section,MCSymbol * Symbol=nullptr,uint64_t Size=0,unsigned ByteAlignment=0)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930465"></a>

## llvm::MCStreamer::EmitTBSSSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 502 · prototype

```
void llvm::MCStreamer::EmitTBSSSymbol(MCSection * Section,MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment=0)
```

Комментарий исходника

```
\brief Emit a thread local bss (.tbss) symbol.

\param Section - The thread local common section.
\param Symbol - The thread local common symbol to emit.
\param Size - The size of the symbol.
\param ByteAlignment - The alignment of the thread local common symbol
if non-zero.  This must be a power of 2 on some targets.
```

<a id="sym-1930466"></a>

## llvm::MCStreamer::EmitBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 513 · prototype

```
void llvm::MCStreamer::EmitBytes(StringRef Data)
```

Комментарий исходника

```
\brief Emit the bytes in \p Data into the output.

This is used to implement assembler directives such as .byte, .ascii,
etc.
```

<a id="sym-1930467"></a>

## llvm::MCStreamer::EmitValueImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 525 · prototype

```
void llvm::MCStreamer::EmitValueImpl(const MCExpr * Value,unsigned Size,const SMLoc & Loc=SMLoc ())
```

Комментарий исходника

```
\brief Emit the expression \p Value into the output as a native
integer of the given \p Size bytes.

This is used to implement assembler directives such as .word, .quad,
etc.

\param Value - The value to emit.
\param Size - The size of the integer (in bytes) to emit. This must
match a native machine width.
\param Loc - The location of the expression for error reporting.
```

<a id="sym-1930468"></a>

## llvm::MCStreamer::EmitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 528 · prototype

```
void llvm::MCStreamer::EmitValue(const MCExpr * Value,unsigned Size,const SMLoc & Loc=SMLoc ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1930469"></a>

## llvm::MCStreamer::EmitIntValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 533 · prototype

```
void llvm::MCStreamer::EmitIntValue(uint64_t Value,unsigned Size)
```

Комментарий исходника

```
\brief Special case of EmitValue that avoids the client having
to pass in a MCExpr for constant integers.
```

<a id="sym-1930470"></a>

## llvm::MCStreamer::EmitULEB128Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 535 · prototype

```
void llvm::MCStreamer::EmitULEB128Value(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930471"></a>

## llvm::MCStreamer::EmitSLEB128Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 537 · prototype

```
void llvm::MCStreamer::EmitSLEB128Value(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930472"></a>

## llvm::MCStreamer::EmitULEB128IntValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 541 · prototype

```
void llvm::MCStreamer::EmitULEB128IntValue(uint64_t Value,unsigned Padding=0)
```

Комментарий исходника

```
\brief Special case of EmitULEB128Value that avoids the client having to
pass in a MCExpr for constant integers.
```

<a id="sym-1930473"></a>

## llvm::MCStreamer::EmitSLEB128IntValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 545 · prototype

```
void llvm::MCStreamer::EmitSLEB128IntValue(int64_t Value)
```

Комментарий исходника

```
\brief Special case of EmitSLEB128Value that avoids the client having to
pass in a MCExpr for constant integers.
```

<a id="sym-1930474"></a>

## llvm::MCStreamer::EmitSymbolValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 549 · prototype

```
void llvm::MCStreamer::EmitSymbolValue(const MCSymbol * Sym,unsigned Size,bool IsSectionRelative=false)
```

Комментарий исходника

```
\brief Special case of EmitValue that avoids the client having to pass in
a MCExpr for MCSymbols.
```

<a id="sym-1930475"></a>

## llvm::MCStreamer::EmitGPRel64Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 557 · prototype

```
void llvm::MCStreamer::EmitGPRel64Value(const MCExpr * Value)
```

Комментарий исходника

```
\brief Emit the expression \p Value into the output as a gprel64 (64-bit
GP relative) value.

This is used to implement assembler directives such as .gpdword on
targets that support them.
```

<a id="sym-1930476"></a>

## llvm::MCStreamer::EmitGPRel32Value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 564 · prototype

```
void llvm::MCStreamer::EmitGPRel32Value(const MCExpr * Value)
```

Комментарий исходника

```
\brief Emit the expression \p Value into the output as a gprel32 (32-bit
GP relative) value.

This is used to implement assembler directives such as .gprel32 on
targets that support them.
```

<a id="sym-1930477"></a>

## llvm::MCStreamer::EmitFill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 568 · prototype

```
void llvm::MCStreamer::EmitFill(uint64_t NumBytes,uint8_t FillValue)
```

Комментарий исходника

```
\brief Emit NumBytes bytes worth of the value specified by FillValue.
This implements directives such as '.space'.
```

<a id="sym-1930478"></a>

## llvm::MCStreamer::EmitZeros

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 572 · prototype

```
void llvm::MCStreamer::EmitZeros(uint64_t NumBytes)
```

Комментарий исходника

```
\brief Emit NumBytes worth of zeros.
This function properly handles data in virtual sections.
```

<a id="sym-1930479"></a>

## llvm::MCStreamer::EmitValueToAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 591 · prototype

```
void llvm::MCStreamer::EmitValueToAlignment(unsigned ByteAlignment,int64_t Value=0,unsigned ValueSize=1,unsigned MaxBytesToEmit=0)
```

Комментарий исходника

```
\brief Emit some number of copies of \p Value until the byte alignment \p
ByteAlignment is reached.

If the number of bytes need to emit for the alignment is not a multiple
of \p ValueSize, then the contents of the emitted fill bytes is
undefined.

This used to implement the .align assembler directive.

\param ByteAlignment - The alignment to reach. This must be a power of
two on some targets.
\param Value - The value to use when filling bytes.
\param ValueSize - The size of the integer (in bytes) to emit for
\p Value. This must match a native machine width.
\param MaxBytesToEmit - The maximum numbers of bytes to emit, or 0. If
the alignment cannot be reached in this many bytes, no bytes are
emitted.
```

<a id="sym-1930480"></a>

## llvm::MCStreamer::EmitCodeAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 605 · prototype

```
void llvm::MCStreamer::EmitCodeAlignment(unsigned ByteAlignment,unsigned MaxBytesToEmit=0)
```

Комментарий исходника

```
\brief Emit nops until the byte alignment \p ByteAlignment is reached.

This used to align code where the alignment bytes may be executed.  This
can emit different bytes for different sizes to optimize execution.

\param ByteAlignment - The alignment to reach. This must be a power of
two on some targets.
\param MaxBytesToEmit - The maximum numbers of bytes to emit, or 0. If
the alignment cannot be reached in this many bytes, no bytes are
emitted.
```

<a id="sym-1930481"></a>

## llvm::MCStreamer::EmitValueToOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 617 · prototype

```
bool llvm::MCStreamer::EmitValueToOffset(const MCExpr * Offset,unsigned char Value=0)
```

Комментарий исходника

```
\brief Emit some number of copies of \p Value until the byte offset \p
Offset is reached.

This is used to implement assembler directives such as .org.

\param Offset - The offset to reach. This may be an expression, but the
expression must be associated with the current section.
\param Value - The value to use when filling bytes.
\return false on success, true if the offset was invalid.
```

<a id="sym-1930482"></a>

## llvm::MCStreamer::EmitFileDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 624 · prototype

```
void llvm::MCStreamer::EmitFileDirective(StringRef Filename)
```

Комментарий исходника

```
\brief Switch to a new logical file.  This is used to implement the '.file
"foo.c"' assembler directive.
```

<a id="sym-1930483"></a>

## llvm::MCStreamer::EmitIdent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 628 · function

```
void llvm::MCStreamer::EmitIdent(StringRef IdentString)
```

AST · строки 628–628

```
628 Пустое тело функции.
```

<a id="sym-1930484"></a>

## llvm::MCStreamer::EmitDwarfFileDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 632 · prototype

```
unsigned llvm::MCStreamer::EmitDwarfFileDirective(unsigned FileNo,StringRef Directory,StringRef Filename,unsigned CUID=0)
```

Комментарий исходника

```
\brief Associate a filename with a specified logical file number.  This
implements the DWARF2 '.file 4 "foo.c"' assembler directive.
```

<a id="sym-1930485"></a>

## llvm::MCStreamer::EmitDwarfLocDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 638 · prototype

```
void llvm::MCStreamer::EmitDwarfLocDirective(unsigned FileNo,unsigned Line,unsigned Column,unsigned Flags,unsigned Isa,unsigned Discriminator,StringRef FileName)
```

Комментарий исходника

```
\brief This implements the DWARF2 '.loc fileno lineno ...' assembler
directive.
```

<a id="sym-1930486"></a>

## llvm::MCStreamer::emitAbsoluteSymbolDiff

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 646 · prototype

```
void llvm::MCStreamer::emitAbsoluteSymbolDiff(const MCSymbol * Hi,const MCSymbol * Lo,unsigned Size)
```

Комментарий исходника

```
Emit the absolute difference between two symbols.

\pre Offset of \c Hi is greater than the offset \c Lo.
```

<a id="sym-1930487"></a>

## llvm::MCStreamer::getDwarfLineTableSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 649 · prototype

```
MCSymbol * llvm::MCStreamer::getDwarfLineTableSymbol(unsigned CUID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930488"></a>

## llvm::MCStreamer::EmitCFISections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 650 · prototype

```
void llvm::MCStreamer::EmitCFISections(bool EH,bool Debug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930489"></a>

## llvm::MCStreamer::EmitCFIStartProc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 651 · prototype

```
void llvm::MCStreamer::EmitCFIStartProc(bool IsSimple)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930490"></a>

## llvm::MCStreamer::EmitCFIEndProc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 652 · prototype

```
void llvm::MCStreamer::EmitCFIEndProc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930491"></a>

## llvm::MCStreamer::EmitCFIDefCfa

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 653 · prototype

```
void llvm::MCStreamer::EmitCFIDefCfa(int64_t Register,int64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930492"></a>

## llvm::MCStreamer::EmitCFIDefCfaOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 654 · prototype

```
void llvm::MCStreamer::EmitCFIDefCfaOffset(int64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930493"></a>

## llvm::MCStreamer::EmitCFIDefCfaRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 655 · prototype

```
void llvm::MCStreamer::EmitCFIDefCfaRegister(int64_t Register)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930494"></a>

## llvm::MCStreamer::EmitCFIOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 656 · prototype

```
void llvm::MCStreamer::EmitCFIOffset(int64_t Register,int64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930495"></a>

## llvm::MCStreamer::EmitCFIPersonality

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 657 · prototype

```
void llvm::MCStreamer::EmitCFIPersonality(const MCSymbol * Sym,unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930496"></a>

## llvm::MCStreamer::EmitCFILsda

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 658 · prototype

```
void llvm::MCStreamer::EmitCFILsda(const MCSymbol * Sym,unsigned Encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930497"></a>

## llvm::MCStreamer::EmitCFIRememberState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 659 · prototype

```
void llvm::MCStreamer::EmitCFIRememberState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930498"></a>

## llvm::MCStreamer::EmitCFIRestoreState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 660 · prototype

```
void llvm::MCStreamer::EmitCFIRestoreState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930499"></a>

## llvm::MCStreamer::EmitCFISameValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 661 · prototype

```
void llvm::MCStreamer::EmitCFISameValue(int64_t Register)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930500"></a>

## llvm::MCStreamer::EmitCFIRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 662 · prototype

```
void llvm::MCStreamer::EmitCFIRestore(int64_t Register)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930501"></a>

## llvm::MCStreamer::EmitCFIRelOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 663 · prototype

```
void llvm::MCStreamer::EmitCFIRelOffset(int64_t Register,int64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930502"></a>

## llvm::MCStreamer::EmitCFIAdjustCfaOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 664 · prototype

```
void llvm::MCStreamer::EmitCFIAdjustCfaOffset(int64_t Adjustment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930503"></a>

## llvm::MCStreamer::EmitCFIEscape

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 665 · prototype

```
void llvm::MCStreamer::EmitCFIEscape(StringRef Values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930504"></a>

## llvm::MCStreamer::EmitCFISignalFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 666 · prototype

```
void llvm::MCStreamer::EmitCFISignalFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930505"></a>

## llvm::MCStreamer::EmitCFIUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 667 · prototype

```
void llvm::MCStreamer::EmitCFIUndefined(int64_t Register)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930506"></a>

## llvm::MCStreamer::EmitCFIRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 668 · prototype

```
void llvm::MCStreamer::EmitCFIRegister(int64_t Register1,int64_t Register2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930507"></a>

## llvm::MCStreamer::EmitCFIWindowSave

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 669 · prototype

```
void llvm::MCStreamer::EmitCFIWindowSave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930508"></a>

## llvm::MCStreamer::EmitWinCFIStartProc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 671 · prototype

```
void llvm::MCStreamer::EmitWinCFIStartProc(const MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930509"></a>

## llvm::MCStreamer::EmitWinCFIEndProc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 672 · prototype

```
void llvm::MCStreamer::EmitWinCFIEndProc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930510"></a>

## llvm::MCStreamer::EmitWinCFIStartChained

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 673 · prototype

```
void llvm::MCStreamer::EmitWinCFIStartChained()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930511"></a>

## llvm::MCStreamer::EmitWinCFIEndChained

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 674 · prototype

```
void llvm::MCStreamer::EmitWinCFIEndChained()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930512"></a>

## llvm::MCStreamer::EmitWinCFIPushReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 675 · prototype

```
void llvm::MCStreamer::EmitWinCFIPushReg(unsigned Register)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930513"></a>

## llvm::MCStreamer::EmitWinCFISetFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 676 · prototype

```
void llvm::MCStreamer::EmitWinCFISetFrame(unsigned Register,unsigned Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930514"></a>

## llvm::MCStreamer::EmitWinCFIAllocStack

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 677 · prototype

```
void llvm::MCStreamer::EmitWinCFIAllocStack(unsigned Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930515"></a>

## llvm::MCStreamer::EmitWinCFISaveReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 678 · prototype

```
void llvm::MCStreamer::EmitWinCFISaveReg(unsigned Register,unsigned Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930516"></a>

## llvm::MCStreamer::EmitWinCFISaveXMM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 679 · prototype

```
void llvm::MCStreamer::EmitWinCFISaveXMM(unsigned Register,unsigned Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930517"></a>

## llvm::MCStreamer::EmitWinCFIPushFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 680 · prototype

```
void llvm::MCStreamer::EmitWinCFIPushFrame(bool Code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930518"></a>

## llvm::MCStreamer::EmitWinCFIEndProlog

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 681 · prototype

```
void llvm::MCStreamer::EmitWinCFIEndProlog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930519"></a>

## llvm::MCStreamer::EmitWinEHHandler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 683 · prototype

```
void llvm::MCStreamer::EmitWinEHHandler(const MCSymbol * Sym,bool Unwind,bool Except)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930520"></a>

## llvm::MCStreamer::EmitWinEHHandlerData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 684 · prototype

```
void llvm::MCStreamer::EmitWinEHHandlerData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930521"></a>

## llvm::MCStreamer::EmitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 687 · prototype

```
void llvm::MCStreamer::EmitInstruction(const MCInst & Inst,const MCSubtargetInfo & STI)
```

Комментарий исходника

```
\brief Emit the given \p Instruction into the current section.
```

<a id="sym-1930522"></a>

## llvm::MCStreamer::EmitBundleAlignMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 692 · prototype

```
void llvm::MCStreamer::EmitBundleAlignMode(unsigned AlignPow2)
```

Комментарий исходника

```
\brief Set the bundle alignment mode from now on in the section.
The argument is the power of 2 to which the alignment is set. The
value 0 means turn the bundle alignment off.
```

<a id="sym-1930523"></a>

## llvm::MCStreamer::EmitBundleLock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 698 · prototype

```
void llvm::MCStreamer::EmitBundleLock(bool AlignToEnd)
```

Комментарий исходника

```
\brief The following instructions are a bundle-locked group.

\param AlignToEnd - If true, the bundle-locked group will be aligned to
the end of a bundle.
```

<a id="sym-1930524"></a>

## llvm::MCStreamer::EmitBundleUnlock

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 701 · prototype

```
void llvm::MCStreamer::EmitBundleUnlock()
```

Комментарий исходника

```
\brief Ends a bundle-locked group.
```

<a id="sym-1930525"></a>

## llvm::MCStreamer::EmitRawText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 706 · prototype

```
void llvm::MCStreamer::EmitRawText(const Twine & String)
```

Комментарий исходника

```
\brief If this file is backed by a assembly streamer, this dumps the
specified string in the output .s file.  This capability is indicated by
the hasRawTextSupport() predicate.  By default this aborts.
```

<a id="sym-1930526"></a>

## llvm::MCStreamer::Flush

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 709 · function

```
void llvm::MCStreamer::Flush()
```

AST · строки 709–709

```
709 Пустое тело функции.
```

<a id="sym-1930527"></a>

## llvm::MCStreamer::FinishImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 712 · prototype

```
void llvm::MCStreamer::FinishImpl()
```

Комментарий исходника

```
\brief Streamer specific finalization.
```

<a id="sym-1930528"></a>

## llvm::MCStreamer::Finish

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 714 · prototype

```
void llvm::MCStreamer::Finish()
```

Комментарий исходника

```
\brief Finish emission of machine code.
```

<a id="sym-1930529"></a>

## llvm::MCStreamer::mayHaveInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 716 · function

```
bool llvm::MCStreamer::mayHaveInstructions(MCSection & Sec) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 716–716

```
716 Возвращает true
```

<a id="sym-1930530"></a>

## llvm::createNullStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 721 · prototype

```
MCStreamer * llvm::createNullStreamer(MCContext & Ctx)
```

Комментарий исходника

```
Create a dummy machine code streamer, which does nothing. This is useful for
timing the assembler front end.
```

<a id="sym-1930531"></a>

## llvm::createAsmStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCStreamer.h, строка 739 · prototype

```
MCStreamer * llvm::createAsmStreamer(MCContext & Ctx,std::unique_ptr<formatted_raw_ostream> OS,bool isVerboseAsm,bool useDwarfDirectory,MCInstPrinter * InstPrint,MCCodeEmitter * CE,MCAsmBackend * TAB,bool ShowInst)
```

Комментарий исходника

```
Create a machine code streamer which will print out assembly for the native
target, suitable for compiling with a native assembler.

\param InstPrint - If given, the instruction printer to use. If not given
the MCInst representation will be printed.  This method takes ownership of
InstPrint.

\param CE - If given, a code emitter to use to show the instruction
encoding inline with the assembly. This method takes ownership of \p CE.

\param TAB - If given, a target asm backend to use to show the fixup
information in conjunction with encoding information. This method takes
ownership of \p TAB.

\param ShowInst - Whether to show the MCInst representation inline with
the assembly.
```

<a id="sym-1930532"></a>

## llvm::MCSubtargetInfo::MCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 47 · prototype

```
llvm::MCSubtargetInfo::MCSubtargetInfo()
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930533"></a>

## llvm::MCSubtargetInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 48 · prototype

```
MCSubtargetInfo & llvm::MCSubtargetInfo::operator =(MCSubtargetInfo &&)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930534"></a>

## llvm::MCSubtargetInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 49 · prototype

```
MCSubtargetInfo & llvm::MCSubtargetInfo::operator =(const MCSubtargetInfo &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930535"></a>

## llvm::MCSubtargetInfo::MCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 52 · prototype

```
llvm::MCSubtargetInfo::MCSubtargetInfo(const MCSubtargetInfo &)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1930536"></a>

## llvm::MCSubtargetInfo::MCSubtargetInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 53 · prototype

```
llvm::MCSubtargetInfo::MCSubtargetInfo(const Triple & TT,StringRef CPU,StringRef FS,ArrayRef<SubtargetFeatureKV> PF,ArrayRef<SubtargetFeatureKV> PD,const SubtargetInfoKV * ProcSched,const MCWriteProcResEntry * WPR,const MCWriteLatencyEntry * WL,const MCReadAdvanceEntry * RA,const InstrStage * IS,const unsigned * OC,const unsigned * FP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930537"></a>

## llvm::MCSubtargetInfo::getTargetTriple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 62 · function

```
const Triple & llvm::MCSubtargetInfo::getTargetTriple() const
```

Границы Ctags · строки 62–62

```
62 Возвращает TargetTriple
```

<a id="sym-1930538"></a>

## llvm::MCSubtargetInfo::getCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 65 · function

```
StringRef llvm::MCSubtargetInfo::getCPU() const
```

AST · строки 65–67

```
66 Возвращает CPU
```

<a id="sym-1930539"></a>

## llvm::MCSubtargetInfo::getFeatureBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 71 · function

```
const FeatureBitset & llvm::MCSubtargetInfo::getFeatureBits() const
```

Границы Ctags · строки 71–73

```
72 Возвращает FeatureBits
```

<a id="sym-1930540"></a>

## llvm::MCSubtargetInfo::setFeatureBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 77 · function

```
void llvm::MCSubtargetInfo::setFeatureBits(const FeatureBitset & FeatureBits_)
```

Выполняет присваивание FeatureBits из FeatureBits_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–79

```
78 Записывает в FeatureBits значение FeatureBits_
```

<a id="sym-1930541"></a>

## llvm::MCSubtargetInfo::InitMCProcessorInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 86 · prototype

```
void llvm::MCSubtargetInfo::InitMCProcessorInfo(StringRef CPU,StringRef FS)
```

Комментарий исходника

```
Initialize the scheduling model and feature bits.

FIXME: Find a way to stick this in the constructor, since it should only
be called during initialization.
```

<a id="sym-1930542"></a>

## llvm::MCSubtargetInfo::setDefaultFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 90 · prototype

```
void llvm::MCSubtargetInfo::setDefaultFeatures(StringRef CPU)
```

Комментарий исходника

```
Set the features to the default for the given CPU.
```

<a id="sym-1930543"></a>

## llvm::MCSubtargetInfo::ToggleFeature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 94 · prototype

```
FeatureBitset llvm::MCSubtargetInfo::ToggleFeature(uint64_t FB)
```

Комментарий исходника

```
ToggleFeature - Toggle a feature and returns the re-computed feature
bits. This version does not change the implied bits.
```

<a id="sym-1930544"></a>

## llvm::MCSubtargetInfo::ToggleFeature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 98 · prototype

```
FeatureBitset llvm::MCSubtargetInfo::ToggleFeature(const FeatureBitset & FB)
```

Комментарий исходника

```
ToggleFeature - Toggle a feature and returns the re-computed feature
bits. This version does not change the implied bits.
```

<a id="sym-1930545"></a>

## llvm::MCSubtargetInfo::ToggleFeature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 102 · prototype

```
FeatureBitset llvm::MCSubtargetInfo::ToggleFeature(StringRef FS)
```

Комментарий исходника

```
ToggleFeature - Toggle a set of features and returns the re-computed
feature bits. This version will also change all implied bits.
```

<a id="sym-1930546"></a>

## llvm::MCSubtargetInfo::ApplyFeatureFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 106 · prototype

```
FeatureBitset llvm::MCSubtargetInfo::ApplyFeatureFlag(StringRef FS)
```

Комментарий исходника

```
Apply a feature flag and return the re-computed feature bits, including
all feature bits implied by the flag.
```

<a id="sym-1930547"></a>

## llvm::MCSubtargetInfo::getSchedModelForCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 110 · prototype

```
const MCSchedModel & llvm::MCSubtargetInfo::getSchedModelForCPU(StringRef CPU) const
```

Комментарий исходника

```
getSchedModelForCPU - Get the machine model of a CPU.
```

<a id="sym-1930548"></a>

## llvm::MCSubtargetInfo::getSchedModel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 113 · function

```
const MCSchedModel & llvm::MCSubtargetInfo::getSchedModel() const
```

Границы Ctags · строки 113–113

```
113 Возвращает *CPUSchedModel
```

<a id="sym-1930549"></a>

## llvm::MCSubtargetInfo::getWriteProcResBegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 117 · function

```
const MCWriteProcResEntry * llvm::MCSubtargetInfo::getWriteProcResBegin(const MCSchedClassDesc * SC) const
```

AST · строки 117–120

```
119 Возвращает &WriteProcResTable[SC->WriteProcResIdx]
```

<a id="sym-1930550"></a>

## llvm::MCSubtargetInfo::getWriteProcResEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 121 · function

```
const MCWriteProcResEntry * llvm::MCSubtargetInfo::getWriteProcResEnd(const MCSchedClassDesc * SC) const
```

AST · строки 121–124

```
123 Возвращает getWriteProcResBegin(SC) + SC->NumWriteProcResEntries
```

<a id="sym-1930551"></a>

## llvm::MCSubtargetInfo::getWriteLatencyEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 126 · function

```
const MCWriteLatencyEntry * llvm::MCSubtargetInfo::getWriteLatencyEntry(const MCSchedClassDesc * SC,unsigned DefIdx) const
```

AST · строки 126–132

```
128 Вызывает assert(DefIdx < SC->NumWriteLatencyEntries && "MachineModel does not specify a WriteResource for DefIdx")
131 Возвращает &WriteLatencyTable[SC->WriteLatencyIdx + DefIdx]
```

<a id="sym-1930552"></a>

## llvm::MCSubtargetInfo::getReadAdvanceCycles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 134 · function

```
int llvm::MCSubtargetInfo::getReadAdvanceCycles(const MCSchedClassDesc * SC,unsigned UseIdx,unsigned WriteResID) const
```

AST · строки 134–151

```
139 Цикл — for (const MCReadAdvanceEntry *I = &ReadAdvanceTable[SC->ReadAdvanceIdx], *E = I + SC->NumReadAdvanceEntries; I != E; ++I)
141   Если (I->UseIdx < UseIdx)
142     Переходит к следующей итерации — continue;
143   Если (I->UseIdx > UseIdx)
144     Выходит из ближайшего цикла или switch — break;
146   Если (!I->WriteResourceID || I->WriteResourceID == WriteResID)
147     Возвращает I->Cycles
150 Возвращает 0
```

<a id="sym-1930553"></a>

## llvm::MCSubtargetInfo::getInstrItineraryForCPU

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 155 · prototype

```
InstrItineraryData llvm::MCSubtargetInfo::getInstrItineraryForCPU(StringRef CPU) const
```

Комментарий исходника

```
getInstrItineraryForCPU - Get scheduling itinerary of a CPU.
```

<a id="sym-1930554"></a>

## llvm::MCSubtargetInfo::initInstrItins

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 158 · prototype

```
void llvm::MCSubtargetInfo::initInstrItins(InstrItineraryData & InstrItins) const
```

Комментарий исходника

```
Initialize an InstrItineraryData instance.
```

<a id="sym-1930555"></a>

## llvm::MCSubtargetInfo::isCPUStringValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 161 · function

```
bool llvm::MCSubtargetInfo::isCPUStringValid(StringRef CPU) const
```

AST · строки 161–167

```
162 Объявляет — auto Found = std::find_if(ProcDesc.begin(), ProcDesc.end(), [=](const SubtargetFeatureKV &KV) { return CPU == KV.Key; });
166 Возвращает Found != ProcDesc.end()
```

<a id="sym-1930556"></a>

## llvm::MCSubtargetInfo::isCPUStringValid::__anon19bbb9920102

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSubtargetInfo.h, строка 163 · function

```
llvm::MCSubtargetInfo::isCPUStringValid::__anon19bbb9920102(const SubtargetFeatureKV &KV)
```

Лямбда AST · строки 163–165

```
163 Захват лямбды — [=]
164 Возвращает CPU == KV.Key
```

<a id="sym-1930557"></a>

## llvm::MCSymbol::MCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 152 · function

```
llvm::MCSymbol::MCSymbol(SymbolKind Kind,const StringMapEntry<bool> * Name,bool isTemporary)
```

AST · строки 152–161

```
153 Инициализирует — : IsTemporary(isTemporary), IsRedefinable(false), IsUsed(false), IsRegistered(false), IsExternal(false), IsPrivateExtern(false), Kind(Kind), IsUsedInReloc(false), SymbolContents(SymContentsUnset), CommonAlignLog2(0), Flags(0)
157 Записывает в Offset значение 0
158 Вызывает SectionOrFragmentAndHasName.setInt(!!Name)
159 Если (Name)
160   Записывает в getNameEntryPtr() значение Name
```

<a id="sym-1930558"></a>

## llvm::MCSymbol::operator new

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 165 · prototype

```
void * llvm::MCSymbol::operator new(size_t s,const StringMapEntry<bool> * Name,MCContext & Ctx)
```

Комментарий исходника

```
Provide custom new/delete as we will only allocate space for a name
if we need one.
```

<a id="sym-1930559"></a>

## llvm::MCSymbol::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 170 · prototype

```
void llvm::MCSymbol::operator delete(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930560"></a>

## llvm::MCSymbol::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 172 · function

```
void llvm::MCSymbol::operator delete(void *,unsigned)
```

Передаёт управление llvm_unreachable с аргументами "Constructor throws?". Сам вызов записан как отдельная инструкция.

AST · строки 172–174

```
173 Вызывает llvm_unreachable("Constructor throws?")
```

<a id="sym-1930561"></a>

## llvm::MCSymbol::operator delete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 176 · function

```
void llvm::MCSymbol::operator delete(void *,unsigned,bool)
```

Передаёт управление llvm_unreachable с аргументами "Constructor throws?". Сам вызов записан как отдельная инструкция.

AST · строки 176–178

```
177 Вызывает llvm_unreachable("Constructor throws?")
```

<a id="sym-1930562"></a>

## llvm::MCSymbol::MCSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 180 · prototype

```
llvm::MCSymbol::MCSymbol(const MCSymbol &)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930563"></a>

## llvm::MCSymbol::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 181 · prototype

```
void llvm::MCSymbol::operator =(const MCSymbol &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930564"></a>

## llvm::MCSymbol::getSectionPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 182 · function

```
MCSection * llvm::MCSymbol::getSectionPtr() const
```

AST · строки 182–191

```
183 Если (MCFragment *F = getFragment())
184   Возвращает F->getParent()
185 Объявляет — const auto &SectionOrFragment = SectionOrFragmentAndHasName.getPointer();
186 Вызывает assert(!SectionOrFragment.is<MCFragment *>() && "Section or null expected")
187 Объявляет — MCSection *Section = SectionOrFragment.dyn_cast<MCSection *>();
188 Если (Section || !isVariable())
189   Возвращает Section
190 Возвращает Section = getVariableValue()->findAssociatedSection()
```

<a id="sym-1930565"></a>

## llvm::MCSymbol::getNameEntryPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 194 · function

```
const StringMapEntry<bool> * & llvm::MCSymbol::getNameEntryPtr()
```

Границы Ctags · строки 194–198

```
195 Вызывает assert(SectionOrFragmentAndHasName.getInt() && "Name is required")
196 Объявляет — NameEntryStorageTy *Name = reinterpret_cast<NameEntryStorageTy *>(this);
197 Возвращает (*(Name - 1)).NameEntry
```

<a id="sym-1930566"></a>

## llvm::MCSymbol::getNameEntryPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 199 · function

```
const StringMapEntry<bool> * & llvm::MCSymbol::getNameEntryPtr() const
```

Границы Ctags · строки 199–201

```
200 Возвращает const_cast<MCSymbol*>(this)->getNameEntryPtr()
```

<a id="sym-1930567"></a>

## llvm::MCSymbol::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 205 · function

```
StringRef llvm::MCSymbol::getName() const
```

AST · строки 205–210

```
206 Если (!SectionOrFragmentAndHasName.getInt())
207   Возвращает StringRef()
209 Возвращает getNameEntryPtr()->first()
```

<a id="sym-1930568"></a>

## llvm::MCSymbol::isRegistered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 212 · function

```
bool llvm::MCSymbol::isRegistered() const
```

AST · строки 212–212

```
212 Возвращает IsRegistered
```

<a id="sym-1930569"></a>

## llvm::MCSymbol::setIsRegistered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 213 · function

```
void llvm::MCSymbol::setIsRegistered(bool Value) const
```

Выполняет присваивание IsRegistered из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в IsRegistered значение Value
```

<a id="sym-1930570"></a>

## llvm::MCSymbol::setUsedInReloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 215 · function

```
void llvm::MCSymbol::setUsedInReloc() const
```

Выполняет присваивание IsUsedInReloc из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–215

```
215 Записывает в IsUsedInReloc значение true
```

<a id="sym-1930571"></a>

## llvm::MCSymbol::isUsedInReloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 216 · function

```
bool llvm::MCSymbol::isUsedInReloc() const
```

AST · строки 216–216

```
216 Возвращает IsUsedInReloc
```

<a id="sym-1930572"></a>

## llvm::MCSymbol::isTemporary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 222 · function

```
bool llvm::MCSymbol::isTemporary() const
```

AST · строки 222–222

```
222 Возвращает IsTemporary
```

<a id="sym-1930573"></a>

## llvm::MCSymbol::isUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 225 · function

```
bool llvm::MCSymbol::isUsed() const
```

AST · строки 225–225

```
225 Возвращает IsUsed
```

<a id="sym-1930574"></a>

## llvm::MCSymbol::setUsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 226 · function

```
void llvm::MCSymbol::setUsed(bool Value) const
```

Выполняет присваивание IsUsed из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в IsUsed значение Value
```

<a id="sym-1930575"></a>

## llvm::MCSymbol::isRedefinable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 229 · function

```
bool llvm::MCSymbol::isRedefinable() const
```

AST · строки 229–229

```
229 Возвращает IsRedefinable
```

<a id="sym-1930576"></a>

## llvm::MCSymbol::setRedefinable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 231 · function

```
void llvm::MCSymbol::setRedefinable(bool Value)
```

Выполняет присваивание IsRedefinable из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в IsRedefinable значение Value
```

<a id="sym-1930577"></a>

## llvm::MCSymbol::redefineIfPossible

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 233 · function

```
void llvm::MCSymbol::redefineIfPossible()
```

AST · строки 233–242

```
234 Если (IsRedefinable)
235   Если (SymbolContents == SymContentsVariable)
236     Записывает в Value значение nullptr
237     Записывает в SymbolContents значение SymContentsUnset
239   Вызывает setUndefined()
240   Записывает в IsRedefinable значение false
```

<a id="sym-1930578"></a>

## llvm::MCSymbol::isDefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 251 · function

```
bool llvm::MCSymbol::isDefined() const
```

AST · строки 251–251

```
251 Возвращает getSectionPtr() != nullptr
```

<a id="sym-1930579"></a>

## llvm::MCSymbol::isInSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 255 · function

```
bool llvm::MCSymbol::isInSection() const
```

AST · строки 255–255

```
255 Возвращает isDefined() && !isAbsolute()
```

<a id="sym-1930580"></a>

## llvm::MCSymbol::isUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 258 · function

```
bool llvm::MCSymbol::isUndefined() const
```

AST · строки 258–258

```
258 Возвращает !isDefined()
```

<a id="sym-1930581"></a>

## llvm::MCSymbol::isAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 261 · function

```
bool llvm::MCSymbol::isAbsolute() const
```

AST · строки 261–261

```
261 Возвращает getSectionPtr() == AbsolutePseudoSection
```

<a id="sym-1930582"></a>

## llvm::MCSymbol::getSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 264 · function

```
MCSection & llvm::MCSymbol::getSection() const
```

Границы Ctags · строки 264–267

```
265 Вызывает assert(isInSection() && "Invalid accessor!")
266 Возвращает *getSectionPtr()
```

<a id="sym-1930583"></a>

## llvm::MCSymbol::setSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 270 · function

```
void llvm::MCSymbol::setSection(MCSection & S)
```

AST · строки 270–275

```
271 Вызывает assert(!isVariable() && "Cannot set section of variable")
272 Вызывает assert(!SectionOrFragmentAndHasName.getPointer().is<MCFragment *>() && "Section or null expected")
274 Вызывает SectionOrFragmentAndHasName.setPointer(&S)
```

<a id="sym-1930584"></a>

## llvm::MCSymbol::setUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 278 · function

```
void llvm::MCSymbol::setUndefined()
```

AST · строки 278–281

```
279 Вызывает SectionOrFragmentAndHasName.setPointer( PointerUnion<MCSection *, MCFragment *>())
```

<a id="sym-1930585"></a>

## llvm::MCSymbol::isELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 283 · function

```
bool llvm::MCSymbol::isELF() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда SymbolKindELF.

AST · строки 283–283

```
283 Возвращает Kind == SymbolKindELF
```

<a id="sym-1930586"></a>

## llvm::MCSymbol::isCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 285 · function

```
bool llvm::MCSymbol::isCOFF() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда SymbolKindCOFF.

AST · строки 285–285

```
285 Возвращает Kind == SymbolKindCOFF
```

<a id="sym-1930587"></a>

## llvm::MCSymbol::isMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 287 · function

```
bool llvm::MCSymbol::isMachO() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда SymbolKindMachO.

AST · строки 287–287

```
287 Возвращает Kind == SymbolKindMachO
```

<a id="sym-1930588"></a>

## llvm::MCSymbol::isVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 294 · function

```
bool llvm::MCSymbol::isVariable() const
```

Результат определяет оператор == для левого операнда SymbolContents и правого операнда SymContentsVariable.

AST · строки 294–296

```
295 Возвращает SymbolContents == SymContentsVariable
```

<a id="sym-1930589"></a>

## llvm::MCSymbol::getVariableValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 299 · function

```
const MCExpr * llvm::MCSymbol::getVariableValue() const
```

AST · строки 299–303

```
300 Вызывает assert(isVariable() && "Invalid accessor!")
301 Записывает в IsUsed значение true
302 Возвращает Value
```

<a id="sym-1930590"></a>

## llvm::MCSymbol::setVariableValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 305 · prototype

```
void llvm::MCSymbol::setVariableValue(const MCExpr * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930591"></a>

## llvm::MCSymbol::getIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 310 · function

```
uint32_t llvm::MCSymbol::getIndex() const
```

AST · строки 310–312

```
311 Возвращает Index
```

<a id="sym-1930592"></a>

## llvm::MCSymbol::setIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 315 · function

```
void llvm::MCSymbol::setIndex(uint32_t Value) const
```

Выполняет присваивание Index из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–317

```
316 Записывает в Index значение Value
```

<a id="sym-1930593"></a>

## llvm::MCSymbol::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 319 · function

```
uint64_t llvm::MCSymbol::getOffset() const
```

AST · строки 319–324

```
320 Вызывает assert((SymbolContents == SymContentsUnset || SymbolContents == SymContentsOffset) && "Cannot get offset for a common/variable symbol")
323 Возвращает Offset
```

<a id="sym-1930594"></a>

## llvm::MCSymbol::setOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 325 · function

```
void llvm::MCSymbol::setOffset(uint64_t Value)
```

AST · строки 325–331

```
326 Вызывает assert((SymbolContents == SymContentsUnset || SymbolContents == SymContentsOffset) && "Cannot set offset for a common/variable symbol")
329 Записывает в Offset значение Value
330 Записывает в SymbolContents значение SymContentsOffset
```

<a id="sym-1930595"></a>

## llvm::MCSymbol::getCommonSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 334 · function

```
uint64_t llvm::MCSymbol::getCommonSize() const
```

AST · строки 334–337

```
335 Вызывает assert(isCommon() && "Not a 'common' symbol!")
336 Возвращает CommonSize
```

<a id="sym-1930596"></a>

## llvm::MCSymbol::setCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 343 · function

```
void llvm::MCSymbol::setCommon(uint64_t Size,unsigned Align)
```

AST · строки 343–354

```
344 Вызывает assert(getOffset() == 0)
345 Записывает в CommonSize значение Size
346 Записывает в SymbolContents значение SymContentsCommon
348 Вызывает assert((!Align || isPowerOf2_32(Align)) && "Alignment must be a power of 2")
350 Объявляет — unsigned Log2Align = Log2_32(Align) + 1;
351 Вызывает assert(Log2Align < (1U << NumCommonAlignmentBits) && "Out of range alignment")
353 Записывает в CommonAlignLog2 значение Log2Align
```

<a id="sym-1930597"></a>

## llvm::MCSymbol::getCommonAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 357 · function

```
unsigned llvm::MCSymbol::getCommonAlignment() const
```

AST · строки 357–360

```
358 Вызывает assert(isCommon() && "Not a 'common' symbol!")
359 Возвращает CommonAlignLog2 ? (1U << (CommonAlignLog2 - 1)) : 0
```

<a id="sym-1930598"></a>

## llvm::MCSymbol::declareCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 367 · function

```
bool llvm::MCSymbol::declareCommon(uint64_t Size,unsigned Align)
```

AST · строки 367–375

```
368 Вызывает assert(isCommon() || getOffset() == 0)
369 Если (isCommon())
370   Если (CommonSize != Size || getCommonAlignment() != Align)
371     Возвращает true
372 Иначе
373   Вызывает setCommon(Size, Align)
374 Возвращает false
```

<a id="sym-1930599"></a>

## llvm::MCSymbol::isCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 378 · function

```
bool llvm::MCSymbol::isCommon() const
```

Результат определяет оператор == для левого операнда SymbolContents и правого операнда SymContentsCommon.

AST · строки 378–380

```
379 Возвращает SymbolContents == SymContentsCommon
```

<a id="sym-1930600"></a>

## llvm::MCSymbol::getFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 382 · function

```
MCFragment * llvm::MCSymbol::getFragment() const
```

AST · строки 382–384

```
383 Возвращает SectionOrFragmentAndHasName.getPointer().dyn_cast<MCFragment *>()
```

<a id="sym-1930601"></a>

## llvm::MCSymbol::setFragment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 385 · function

```
void llvm::MCSymbol::setFragment(MCFragment * Value) const
```

Передаёт управление SectionOrFragmentAndHasName.setPointer с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 385–387

```
386 Вызывает SectionOrFragmentAndHasName.setPointer(Value)
```

<a id="sym-1930602"></a>

## llvm::MCSymbol::isExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 389 · function

```
bool llvm::MCSymbol::isExternal() const
```

AST · строки 389–389

```
389 Возвращает IsExternal
```

<a id="sym-1930603"></a>

## llvm::MCSymbol::setExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 390 · function

```
void llvm::MCSymbol::setExternal(bool Value) const
```

Выполняет присваивание IsExternal из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–390

```
390 Записывает в IsExternal значение Value
```

<a id="sym-1930604"></a>

## llvm::MCSymbol::isPrivateExtern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 392 · function

```
bool llvm::MCSymbol::isPrivateExtern() const
```

AST · строки 392–392

```
392 Возвращает IsPrivateExtern
```

<a id="sym-1930605"></a>

## llvm::MCSymbol::setPrivateExtern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 393 · function

```
void llvm::MCSymbol::setPrivateExtern(bool Value)
```

Выполняет присваивание IsPrivateExtern из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–393

```
393 Записывает в IsPrivateExtern значение Value
```

<a id="sym-1930606"></a>

## llvm::MCSymbol::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 396 · prototype

```
void llvm::MCSymbol::print(raw_ostream & OS,const MCAsmInfo * MAI) const
```

Комментарий исходника

```
print - Print the value to the stream \p OS.
```

<a id="sym-1930607"></a>

## llvm::MCSymbol::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 399 · prototype

```
void llvm::MCSymbol::dump() const
```

Комментарий исходника

```
dump - Print the value to stderr.
```

<a id="sym-1930608"></a>

## llvm::MCSymbol::getFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 403 · function

```
uint32_t llvm::MCSymbol::getFlags() const
```

AST · строки 403–403

```
403 Возвращает Flags
```

<a id="sym-1930609"></a>

## llvm::MCSymbol::setFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 406 · function

```
void llvm::MCSymbol::setFlags(uint32_t Value) const
```

AST · строки 406–409

```
407 Вызывает assert(Value < (1U << NumFlagsBits) && "Out of range flags")
408 Записывает в Flags значение Value
```

<a id="sym-1930610"></a>

## llvm::MCSymbol::modifyFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 412 · function

```
void llvm::MCSymbol::modifyFlags(uint32_t Value,uint32_t Mask) const
```

AST · строки 412–415

```
413 Вызывает assert(Value < (1U << NumFlagsBits) && "Out of range flags")
414 Записывает в Flags значение (Flags & ~Mask) | Value
```

<a id="sym-1930611"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbol.h, строка 418 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const MCSymbol & Sym)
```

Границы Ctags · строки 418–421

```
419 Вызывает Sym.print(OS, nullptr)
420 Возвращает OS
```

<a id="sym-1930612"></a>

## llvm::MCSymbolCOFF::MCSymbolCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 29 · function

```
llvm::MCSymbolCOFF::MCSymbolCOFF(const StringMapEntry<bool> * Name,bool isTemporary)
```

AST · строки 29–30

```
30 Инициализирует — : MCSymbol(SymbolKindCOFF, Name, isTemporary), Type(0)
30 Пустое тело функции.
```

<a id="sym-1930613"></a>

## llvm::MCSymbolCOFF::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 32 · function

```
uint16_t llvm::MCSymbolCOFF::getType() const
```

AST · строки 32–34

```
33 Возвращает Type
```

<a id="sym-1930614"></a>

## llvm::MCSymbolCOFF::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 35 · function

```
void llvm::MCSymbolCOFF::setType(uint16_t Ty) const
```

Выполняет присваивание Type из Ty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–37

```
36 Записывает в Type значение Ty
```

<a id="sym-1930615"></a>

## llvm::MCSymbolCOFF::getClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 39 · function

```
uint16_t llvm::MCSymbolCOFF::getClass() const
```

AST · строки 39–41

```
40 Возвращает (getFlags() & SF_ClassMask) >> SF_ClassShift
```

<a id="sym-1930616"></a>

## llvm::MCSymbolCOFF::setClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 42 · function

```
void llvm::MCSymbolCOFF::setClass(uint16_t StorageClass) const
```

Передаёт управление modifyFlags с аргументами StorageClass << SF_ClassShift, SF_ClassMask. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает modifyFlags(StorageClass << SF_ClassShift, SF_ClassMask)
```

<a id="sym-1930617"></a>

## llvm::MCSymbolCOFF::isWeakExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 46 · function

```
bool llvm::MCSymbolCOFF::isWeakExternal() const
```

AST · строки 46–48

```
47 Возвращает getFlags() & SF_WeakExternal
```

<a id="sym-1930618"></a>

## llvm::MCSymbolCOFF::setIsWeakExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 49 · function

```
void llvm::MCSymbolCOFF::setIsWeakExternal() const
```

Передаёт управление modifyFlags с аргументами SF_WeakExternal, SF_WeakExternal. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает modifyFlags(SF_WeakExternal, SF_WeakExternal)
```

<a id="sym-1930619"></a>

## llvm::MCSymbolCOFF::isSafeSEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 53 · function

```
bool llvm::MCSymbolCOFF::isSafeSEH() const
```

AST · строки 53–55

```
54 Возвращает getFlags() & SF_SafeSEH
```

<a id="sym-1930620"></a>

## llvm::MCSymbolCOFF::setIsSafeSEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 56 · function

```
void llvm::MCSymbolCOFF::setIsSafeSEH() const
```

Передаёт управление modifyFlags с аргументами SF_SafeSEH, SF_SafeSEH. Сам вызов записан как отдельная инструкция.

AST · строки 56–58

```
57 Вызывает modifyFlags(SF_SafeSEH, SF_SafeSEH)
```

<a id="sym-1930621"></a>

## llvm::MCSymbolCOFF::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolCOFF.h, строка 60 · function

```
bool llvm::MCSymbolCOFF::classof(const MCSymbol * S)
```

Возвращает результат S->isCOFF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает S->isCOFF()
```

<a id="sym-1930622"></a>

## llvm::MCSymbolELF::MCSymbolELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 21 · function

```
llvm::MCSymbolELF::MCSymbolELF(const StringMapEntry<bool> * Name,bool isTemporary)
```

AST · строки 21–22

```
22 Инициализирует — : MCSymbol(SymbolKindELF, Name, isTemporary)
22 Пустое тело функции.
```

<a id="sym-1930623"></a>

## llvm::MCSymbolELF::setSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 23 · function

```
void llvm::MCSymbolELF::setSize(const MCExpr * SS)
```

Выполняет присваивание SymbolSize из SS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в SymbolSize значение SS
```

<a id="sym-1930624"></a>

## llvm::MCSymbolELF::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 25 · function

```
const MCExpr * llvm::MCSymbolELF::getSize() const
```

AST · строки 25–25

```
25 Возвращает SymbolSize
```

<a id="sym-1930625"></a>

## llvm::MCSymbolELF::setVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 27 · prototype

```
void llvm::MCSymbolELF::setVisibility(unsigned Visibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930626"></a>

## llvm::MCSymbolELF::getVisibility

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 28 · prototype

```
unsigned llvm::MCSymbolELF::getVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930627"></a>

## llvm::MCSymbolELF::setOther

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 30 · prototype

```
void llvm::MCSymbolELF::setOther(unsigned Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930628"></a>

## llvm::MCSymbolELF::getOther

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 31 · prototype

```
unsigned llvm::MCSymbolELF::getOther() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930629"></a>

## llvm::MCSymbolELF::setType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 33 · prototype

```
void llvm::MCSymbolELF::setType(unsigned Type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930630"></a>

## llvm::MCSymbolELF::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 34 · prototype

```
unsigned llvm::MCSymbolELF::getType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930631"></a>

## llvm::MCSymbolELF::setBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 36 · prototype

```
void llvm::MCSymbolELF::setBinding(unsigned Binding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930632"></a>

## llvm::MCSymbolELF::getBinding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 37 · prototype

```
unsigned llvm::MCSymbolELF::getBinding() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930633"></a>

## llvm::MCSymbolELF::isBindingSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 39 · prototype

```
bool llvm::MCSymbolELF::isBindingSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930634"></a>

## llvm::MCSymbolELF::setIsWeakrefUsedInReloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 41 · prototype

```
void llvm::MCSymbolELF::setIsWeakrefUsedInReloc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930635"></a>

## llvm::MCSymbolELF::isWeakrefUsedInReloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 42 · prototype

```
bool llvm::MCSymbolELF::isWeakrefUsedInReloc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930636"></a>

## llvm::MCSymbolELF::setIsSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 44 · prototype

```
void llvm::MCSymbolELF::setIsSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930637"></a>

## llvm::MCSymbolELF::isSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 45 · prototype

```
bool llvm::MCSymbolELF::isSignature() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930638"></a>

## llvm::MCSymbolELF::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 47 · function

```
bool llvm::MCSymbolELF::classof(const MCSymbol * S)
```

Возвращает результат S->isELF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает S->isELF()
```

<a id="sym-1930639"></a>

## llvm::MCSymbolELF::setIsBindingSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolELF.h, строка 50 · prototype

```
void llvm::MCSymbolELF::setIsBindingSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930640"></a>

## llvm::MCSymbolMachO::MCSymbolMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 43 · function

```
llvm::MCSymbolMachO::MCSymbolMachO(const StringMapEntry<bool> * Name,bool isTemporary)
```

AST · строки 43–44

```
44 Инициализирует — : MCSymbol(SymbolKindMachO, Name, isTemporary)
44 Пустое тело функции.
```

<a id="sym-1930641"></a>

## llvm::MCSymbolMachO::clearReferenceType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 48 · function

```
void llvm::MCSymbolMachO::clearReferenceType() const
```

Передаёт управление modifyFlags с аргументами 0, SF_ReferenceTypeMask. Сам вызов записан как отдельная инструкция.

AST · строки 48–50

```
49 Вызывает modifyFlags(0, SF_ReferenceTypeMask)
```

<a id="sym-1930642"></a>

## llvm::MCSymbolMachO::setReferenceTypeUndefinedLazy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 52 · function

```
void llvm::MCSymbolMachO::setReferenceTypeUndefinedLazy(bool Value) const
```

Передаёт управление modifyFlags с аргументами Value ? SF_ReferenceTypeUndefinedLazy : 0, SF_ReferenceTypeUndefinedLazy. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
53 Вызывает modifyFlags(Value ? SF_ReferenceTypeUndefinedLazy : 0, SF_ReferenceTypeUndefinedLazy)
```

<a id="sym-1930643"></a>

## llvm::MCSymbolMachO::setThumbFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 59 · function

```
void llvm::MCSymbolMachO::setThumbFunc() const
```

Передаёт управление modifyFlags с аргументами SF_ThumbFunc, SF_ThumbFunc. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает modifyFlags(SF_ThumbFunc, SF_ThumbFunc)
```

<a id="sym-1930644"></a>

## llvm::MCSymbolMachO::isNoDeadStrip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 63 · function

```
bool llvm::MCSymbolMachO::isNoDeadStrip() const
```

AST · строки 63–65

```
64 Возвращает getFlags() & SF_NoDeadStrip
```

<a id="sym-1930645"></a>

## llvm::MCSymbolMachO::setNoDeadStrip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 66 · function

```
void llvm::MCSymbolMachO::setNoDeadStrip() const
```

Передаёт управление modifyFlags с аргументами SF_NoDeadStrip, SF_NoDeadStrip. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает modifyFlags(SF_NoDeadStrip, SF_NoDeadStrip)
```

<a id="sym-1930646"></a>

## llvm::MCSymbolMachO::isWeakReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 70 · function

```
bool llvm::MCSymbolMachO::isWeakReference() const
```

AST · строки 70–72

```
71 Возвращает getFlags() & SF_WeakReference
```

<a id="sym-1930647"></a>

## llvm::MCSymbolMachO::setWeakReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 73 · function

```
void llvm::MCSymbolMachO::setWeakReference() const
```

Передаёт управление modifyFlags с аргументами SF_WeakReference, SF_WeakReference. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает modifyFlags(SF_WeakReference, SF_WeakReference)
```

<a id="sym-1930648"></a>

## llvm::MCSymbolMachO::isWeakDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 77 · function

```
bool llvm::MCSymbolMachO::isWeakDefinition() const
```

AST · строки 77–79

```
78 Возвращает getFlags() & SF_WeakDefinition
```

<a id="sym-1930649"></a>

## llvm::MCSymbolMachO::setWeakDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 80 · function

```
void llvm::MCSymbolMachO::setWeakDefinition() const
```

Передаёт управление modifyFlags с аргументами SF_WeakDefinition, SF_WeakDefinition. Сам вызов записан как отдельная инструкция.

AST · строки 80–82

```
81 Вызывает modifyFlags(SF_WeakDefinition, SF_WeakDefinition)
```

<a id="sym-1930650"></a>

## llvm::MCSymbolMachO::isSymbolResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 84 · function

```
bool llvm::MCSymbolMachO::isSymbolResolver() const
```

AST · строки 84–86

```
85 Возвращает getFlags() & SF_SymbolResolver
```

<a id="sym-1930651"></a>

## llvm::MCSymbolMachO::setSymbolResolver

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 87 · function

```
void llvm::MCSymbolMachO::setSymbolResolver() const
```

Передаёт управление modifyFlags с аргументами SF_SymbolResolver, SF_SymbolResolver. Сам вызов записан как отдельная инструкция.

AST · строки 87–89

```
88 Вызывает modifyFlags(SF_SymbolResolver, SF_SymbolResolver)
```

<a id="sym-1930652"></a>

## llvm::MCSymbolMachO::setDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 91 · function

```
void llvm::MCSymbolMachO::setDesc(unsigned Value) const
```

AST · строки 91–95

```
92 Вызывает assert(Value == (Value & SF_DescFlagsMask) && "Invalid .desc value!")
94 Вызывает setFlags(Value & SF_DescFlagsMask)
```

<a id="sym-1930653"></a>

## llvm::MCSymbolMachO::getEncodedFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 99 · function

```
uint16_t llvm::MCSymbolMachO::getEncodedFlags() const
```

AST · строки 99–117

```
100 Объявляет — uint16_t Flags = getFlags();
103 Если (isCommon())
104   Если (unsigned Align = getCommonAlignment())
105     Объявляет — unsigned Log2Size = Log2_32(Align);
106     Вызывает assert((1U << Log2Size) == Align && "Invalid 'common' alignment!")
107     Если (Log2Size > 15)
108       Вызывает report_fatal_error("invalid 'common' alignment '" + Twine(Align) + "' for '" + getName() + "'", false)
111     Записывает в Flags значение (Flags & SF_CommonAlignmentMask) | (Log2Size << SF_CommonAlignmentShift)
116 Возвращает Flags
```

<a id="sym-1930654"></a>

## llvm::MCSymbolMachO::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolMachO.h, строка 119 · function

```
bool llvm::MCSymbolMachO::classof(const MCSymbol * S)
```

Возвращает результат S->isMachO без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает S->isMachO()
```

<a id="sym-1930655"></a>

## llvm::MCSymbolizer::MCSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolizer.h, строка 41 · prototype

```
llvm::MCSymbolizer::MCSymbolizer(const MCSymbolizer &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930656"></a>

## llvm::MCSymbolizer::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolizer.h, строка 42 · prototype

```
void llvm::MCSymbolizer::operator =(const MCSymbolizer &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930657"></a>

## llvm::MCSymbolizer::MCSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolizer.h, строка 50 · function

```
llvm::MCSymbolizer::MCSymbolizer(MCContext & Ctx,std::unique_ptr<MCRelocationInfo> RelInfo)
```

AST · строки 50–52

```
51 Инициализирует — : Ctx(Ctx), RelInfo(std::move(RelInfo))
51 Пустое тело функции.
```

<a id="sym-1930658"></a>

## llvm::MCSymbolizer::~MCSymbolizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolizer.h, строка 54 · prototype

```
llvm::MCSymbolizer::~MCSymbolizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930659"></a>

## llvm::MCSymbolizer::tryAddingSymbolicOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolizer.h, строка 70 · prototype

```
bool llvm::MCSymbolizer::tryAddingSymbolicOperand(MCInst & Inst,raw_ostream & cStream,int64_t Value,uint64_t Address,bool IsBranch,uint64_t Offset,uint64_t InstSize)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930660"></a>

## llvm::MCSymbolizer::tryAddingPcLoadReferenceComment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCSymbolizer.h, строка 78 · prototype

```
void llvm::MCSymbolizer::tryAddingPcLoadReferenceComment(raw_ostream & cStream,int64_t Value,uint64_t Address)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930661"></a>

## llvm::AsmRewrite::AsmRewrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 65 · function

```
llvm::AsmRewrite::AsmRewrite(AsmRewriteKind kind,SMLoc loc,unsigned len=0,unsigned val=0)
```

AST · строки 65–66

```
66 Инициализирует — : Kind(kind), Loc(loc), Len(len), Val(val)
66 Пустое тело функции.
```

<a id="sym-1930662"></a>

## llvm::AsmRewrite::AsmRewrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 67 · function

```
llvm::AsmRewrite::AsmRewrite(AsmRewriteKind kind,SMLoc loc,unsigned len,StringRef label)
```

AST · строки 67–68

```
68 Инициализирует — : Kind(kind), Loc(loc), Len(len), Val(0), Label(label)
68 Пустое тело функции.
```

<a id="sym-1930663"></a>

## llvm::ParseInstructionInfo::ParseInstructionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 75 · function

```
llvm::ParseInstructionInfo::ParseInstructionInfo()
```

AST · строки 75–75

```
75 Инициализирует — : AsmRewrites(nullptr)
75 Пустое тело функции.
```

<a id="sym-1930664"></a>

## llvm::ParseInstructionInfo::ParseInstructionInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 76 · function

```
llvm::ParseInstructionInfo::ParseInstructionInfo(SmallVectorImpl<AsmRewrite> * rewrites)
```

AST · строки 76–77

```
77 Инициализирует — : AsmRewrites(rewrites)
77 Пустое тело функции.
```

<a id="sym-1930665"></a>

## llvm::MCTargetAsmParser::MCTargetAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 92 · prototype

```
llvm::MCTargetAsmParser::MCTargetAsmParser(const MCTargetAsmParser &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930666"></a>

## llvm::MCTargetAsmParser::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 93 · prototype

```
void llvm::MCTargetAsmParser::operator =(const MCTargetAsmParser &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1930667"></a>

## llvm::MCTargetAsmParser::MCTargetAsmParser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 95 · prototype

```
llvm::MCTargetAsmParser::MCTargetAsmParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930668"></a>

## llvm::MCTargetAsmParser::getAvailableFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 113 · function

```
uint64_t llvm::MCTargetAsmParser::getAvailableFeatures() const
```

AST · строки 113–113

```
113 Возвращает AvailableFeatures
```

<a id="sym-1930669"></a>

## llvm::MCTargetAsmParser::setAvailableFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 114 · function

```
void llvm::MCTargetAsmParser::setAvailableFeatures(uint64_t Value)
```

Выполняет присваивание AvailableFeatures из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в AvailableFeatures значение Value
```

<a id="sym-1930670"></a>

## llvm::MCTargetAsmParser::isParsingInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 116 · function

```
bool llvm::MCTargetAsmParser::isParsingInlineAsm()
```

AST · строки 116–116

```
116 Возвращает ParsingInlineAsm
```

<a id="sym-1930671"></a>

## llvm::MCTargetAsmParser::setParsingInlineAsm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 117 · function

```
void llvm::MCTargetAsmParser::setParsingInlineAsm(bool Value)
```

Выполняет присваивание ParsingInlineAsm из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в ParsingInlineAsm значение Value
```

<a id="sym-1930672"></a>

## llvm::MCTargetAsmParser::getTargetOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 119 · function

```
MCTargetOptions llvm::MCTargetAsmParser::getTargetOptions() const
```

AST · строки 119–119

```
119 Возвращает MCOptions
```

<a id="sym-1930673"></a>

## llvm::MCTargetAsmParser::setSemaCallback

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 121 · function

```
void llvm::MCTargetAsmParser::setSemaCallback(MCAsmParserSemaCallback * Callback)
```

Выполняет присваивание SemaCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–123

```
122 Записывает в SemaCallback значение Callback
```

<a id="sym-1930674"></a>

## llvm::MCTargetAsmParser::ParseRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 125 · prototype

```
bool llvm::MCTargetAsmParser::ParseRegister(unsigned & RegNo,SMLoc & StartLoc,SMLoc & EndLoc)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930675"></a>

## llvm::MCTargetAsmParser::SetFrameRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 129 · function

```
void llvm::MCTargetAsmParser::SetFrameRegister(unsigned RegNo)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1930676"></a>

## llvm::MCTargetAsmParser::ParseInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 144 · prototype

```
bool llvm::MCTargetAsmParser::ParseInstruction(ParseInstructionInfo & Info,StringRef Name,SMLoc NameLoc,OperandVector & Operands)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930677"></a>

## llvm::MCTargetAsmParser::ParseDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 157 · prototype

```
bool llvm::MCTargetAsmParser::ParseDirective(AsmToken DirectiveID)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930678"></a>

## llvm::MCTargetAsmParser::mnemonicIsValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 161 · prototype

```
bool llvm::MCTargetAsmParser::mnemonicIsValid(StringRef Mnemonic,unsigned VariantID)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930679"></a>

## llvm::MCTargetAsmParser::MatchAndEmitInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 169 · prototype

```
bool llvm::MCTargetAsmParser::MatchAndEmitInstruction(SMLoc IDLoc,unsigned & Opcode,OperandVector & Operands,MCStreamer & Out,uint64_t & ErrorInfo,bool MatchingInlineAsm)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930680"></a>

## llvm::MCTargetAsmParser::OmitRegisterFromClobberLists

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 175 · function

```
bool llvm::MCTargetAsmParser::OmitRegisterFromClobberLists(unsigned RegNo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1930681"></a>

## llvm::MCTargetAsmParser::validateTargetOperandClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 181 · function

```
unsigned llvm::MCTargetAsmParser::validateTargetOperandClass(MCParsedAsmOperand & Op,unsigned Kind)
```

AST · строки 181–184

```
183 Возвращает Match_InvalidOperand
```

<a id="sym-1930682"></a>

## llvm::MCTargetAsmParser::checkTargetMatchPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 188 · function

```
unsigned llvm::MCTargetAsmParser::checkTargetMatchPredicate(MCInst & Inst)
```

AST · строки 188–190

```
189 Возвращает Match_Success
```

<a id="sym-1930683"></a>

## llvm::MCTargetAsmParser::convertToMapAndConstraints

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 192 · prototype

```
void llvm::MCTargetAsmParser::convertToMapAndConstraints(unsigned Kind,const OperandVector & Operands)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930684"></a>

## llvm::MCTargetAsmParser::applyModifierToExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 195 · function

```
const MCExpr * llvm::MCTargetAsmParser::applyModifierToExpr(const MCExpr * E,MCSymbolRefExpr::VariantKind,MCContext & Ctx)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 195–199

```
198 Возвращает nullptr
```

<a id="sym-1930685"></a>

## llvm::MCTargetAsmParser::onLabelParsed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetAsmParser.h, строка 201 · function

```
void llvm::MCTargetAsmParser::onLabelParsed(MCSymbol * Symbol)
```

Границы Ctags · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1930686"></a>

## llvm::MCTargetOptions::getABIName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetOptions.h, строка 41 · function

```
StringRef llvm::MCTargetOptions::getABIName() const
```

AST · строки 41–43

```
42 Возвращает ABIName
```

<a id="sym-1930687"></a>

## llvm::MCTargetOptions::MCTargetOptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetOptions.h, строка 45 · function

```
llvm::MCTargetOptions::MCTargetOptions()
```

AST · строки 45–49

```
46 Инициализирует — : SanitizeAddress(false), MCRelaxAll(false), MCNoExecStack(false), MCFatalWarnings(false), MCSaveTempLabels(false), MCUseDwarfDirectory(false), ShowMCEncoding(false), ShowMCInst(false), AsmVerbose(false), DwarfVersion(0), ABIName()
49 Пустое тело функции.
```

<a id="sym-1930688"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetOptions.h, строка 52 · function

```
bool llvm::operator ==(const MCTargetOptions & LHS,const MCTargetOptions & RHS)
```

AST · строки 52–66

```
53 Операция — #define ARE_EQUAL(X) LHS.X == RHS.X
54 Возвращает (ARE_EQUAL(SanitizeAddress) && ARE_EQUAL(MCRelaxAll) && ARE_EQUAL(MCNoExecStack) && ARE_EQUAL(MCFatalWarnings) && ARE_EQUAL(MCSaveTempLabels) && ARE_EQUAL(MCUseDwarfDirectory) && ARE_EQUAL(ShowMCEncoding) && ARE_EQUAL(ShowMCInst) && ARE_EQUAL(AsmVerbose) && ARE_EQUAL(DwarfVersion) && ARE_EQUAL(ABIName))
65 Операция — #undef ARE_EQUAL
```

<a id="sym-1930689"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetOptions.h, строка 68 · function

```
bool llvm::operator !=(const MCTargetOptions & LHS,const MCTargetOptions & RHS)
```

AST · строки 68–70

```
69 Возвращает !(LHS == RHS)
```

<a id="sym-1930690"></a>

## InitMCTargetOptionsFromFlags

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCTargetOptionsCommandFlags.h, строка 48 · function

```
MCTargetOptions InitMCTargetOptionsFromFlags()
```

AST · строки 48–57

```
49 Объявляет — MCTargetOptions Options;
50 Записывает в Options.SanitizeAddress значение (AsmInstrumentation == MCTargetOptions::AsmInstrumentationAddress)
52 Записывает в Options.MCRelaxAll значение RelaxAll
53 Записывает в Options.DwarfVersion значение DwarfVersion
54 Записывает в Options.ShowMCInst значение ShowMCInst
55 Записывает в Options.ABIName значение ABIName
56 Возвращает Options
```

<a id="sym-1930691"></a>

## llvm::MCValue::getConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 50 · function

```
int64_t llvm::MCValue::getConstant() const
```

AST · строки 50–50

```
50 Возвращает Cst
```

<a id="sym-1930692"></a>

## llvm::MCValue::getSymA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 51 · function

```
const MCSymbolRefExpr * llvm::MCValue::getSymA() const
```

AST · строки 51–51

```
51 Возвращает SymA
```

<a id="sym-1930693"></a>

## llvm::MCValue::getSymB

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 52 · function

```
const MCSymbolRefExpr * llvm::MCValue::getSymB() const
```

AST · строки 52–52

```
52 Возвращает SymB
```

<a id="sym-1930694"></a>

## llvm::MCValue::getRefKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 53 · function

```
uint32_t llvm::MCValue::getRefKind() const
```

AST · строки 53–53

```
53 Возвращает RefKind
```

<a id="sym-1930695"></a>

## llvm::MCValue::isAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 56 · function

```
bool llvm::MCValue::isAbsolute() const
```

AST · строки 56–56

```
56 Возвращает !SymA && !SymB
```

<a id="sym-1930696"></a>

## llvm::MCValue::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 59 · prototype

```
void llvm::MCValue::print(raw_ostream & OS) const
```

Комментарий исходника

```
\brief Print the value to the stream \p OS.
```

<a id="sym-1930697"></a>

## llvm::MCValue::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 62 · prototype

```
void llvm::MCValue::dump() const
```

Комментарий исходника

```
\brief Print the value to stderr.
```

<a id="sym-1930698"></a>

## llvm::MCValue::getAccessVariant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 64 · prototype

```
MCSymbolRefExpr::VariantKind llvm::MCValue::getAccessVariant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930699"></a>

## llvm::MCValue::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 66 · function

```
MCValue llvm::MCValue::get(const MCSymbolRefExpr * SymA,const MCSymbolRefExpr * SymB=nullptr,int64_t Val=0,uint32_t RefKind=0)
```

AST · строки 66–76

```
69 Объявляет — MCValue R;
70 Вызывает assert((!SymB || SymA) && "Invalid relocatable MCValue!")
71 Записывает в R.Cst значение Val
72 Записывает в R.SymA значение SymA
73 Записывает в R.SymB значение SymB
74 Записывает в R.RefKind значение RefKind
75 Возвращает R
```

<a id="sym-1930700"></a>

## llvm::MCValue::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCValue.h, строка 78 · function

```
MCValue llvm::MCValue::get(int64_t Val)
```

AST · строки 78–85

```
79 Объявляет — MCValue R;
80 Записывает в R.Cst значение Val
81 Записывает в R.SymA значение nullptr
82 Записывает в R.SymB значение nullptr
83 Записывает в R.RefKind значение 0
84 Возвращает R
```

<a id="sym-1930701"></a>

## llvm::Win64EH::Instruction::PushNonVol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 28 · function

```
WinEH::Instruction llvm::Win64EH::Instruction::PushNonVol(MCSymbol * L,unsigned Reg)
```

Возвращает результат WinEH::Instruction с аргументами Win64EH::UOP_PushNonVol, L, Reg, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает WinEH::Instruction(Win64EH::UOP_PushNonVol, L, Reg, -1)
```

<a id="sym-1930702"></a>

## llvm::Win64EH::Instruction::Alloc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 31 · function

```
WinEH::Instruction llvm::Win64EH::Instruction::Alloc(MCSymbol * L,unsigned Size)
```

Возвращает результат WinEH::Instruction с аргументами Size > 128 ? UOP_AllocLarge : UOP_AllocSmall, L, -1, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
32 Возвращает WinEH::Instruction(Size > 128 ? UOP_AllocLarge : UOP_AllocSmall, L, -1, Size)
```

<a id="sym-1930703"></a>

## llvm::Win64EH::Instruction::PushMachFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 35 · function

```
WinEH::Instruction llvm::Win64EH::Instruction::PushMachFrame(MCSymbol * L,bool Code)
```

Возвращает результат WinEH::Instruction с аргументами UOP_PushMachFrame, L, -1, Code ? 1 : 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает WinEH::Instruction(UOP_PushMachFrame, L, -1, Code ? 1 : 0)
```

<a id="sym-1930704"></a>

## llvm::Win64EH::Instruction::SaveNonVol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 38 · function

```
WinEH::Instruction llvm::Win64EH::Instruction::SaveNonVol(MCSymbol * L,unsigned Reg,unsigned Offset)
```

Возвращает результат WinEH::Instruction с аргументами Offset > 512 * 1024 - 8 ? UOP_SaveNonVolBig : UOP_SaveNonVol, L, Reg, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–43

```
40 Возвращает WinEH::Instruction(Offset > 512 * 1024 - 8 ? UOP_SaveNonVolBig : UOP_SaveNonVol, L, Reg, Offset)
```

<a id="sym-1930705"></a>

## llvm::Win64EH::Instruction::SaveXMM

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 44 · function

```
WinEH::Instruction llvm::Win64EH::Instruction::SaveXMM(MCSymbol * L,unsigned Reg,unsigned Offset)
```

Возвращает результат WinEH::Instruction с аргументами Offset > 512 * 1024 - 8 ? UOP_SaveXMM128Big : UOP_SaveXMM128, L, Reg, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–49

```
46 Возвращает WinEH::Instruction(Offset > 512 * 1024 - 8 ? UOP_SaveXMM128Big : UOP_SaveXMM128, L, Reg, Offset)
```

<a id="sym-1930706"></a>

## llvm::Win64EH::Instruction::SetFPReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 50 · function

```
WinEH::Instruction llvm::Win64EH::Instruction::SetFPReg(MCSymbol * L,unsigned Reg,unsigned Off)
```

Возвращает результат WinEH::Instruction с аргументами UOP_SetFPReg, L, Reg, Off. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает WinEH::Instruction(UOP_SetFPReg, L, Reg, Off)
```

<a id="sym-1930707"></a>

## llvm::Win64EH::UnwindEmitter::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 57 · prototype

```
void llvm::Win64EH::UnwindEmitter::Emit(MCStreamer & Streamer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930708"></a>

## llvm::Win64EH::UnwindEmitter::EmitUnwindInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWin64EH.h, строка 58 · prototype

```
void llvm::Win64EH::UnwindEmitter::EmitUnwindInfo(MCStreamer & Streamer,WinEH::FrameInfo * FI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930709"></a>

## llvm::MCWinCOFFObjectTargetWriter::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 22 · prototype

```
void llvm::MCWinCOFFObjectTargetWriter::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930710"></a>

## llvm::MCWinCOFFObjectTargetWriter::MCWinCOFFObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 26 · prototype

```
llvm::MCWinCOFFObjectTargetWriter::MCWinCOFFObjectTargetWriter(unsigned Machine_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930711"></a>

## llvm::MCWinCOFFObjectTargetWriter::~MCWinCOFFObjectTargetWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 29 · function

```
llvm::MCWinCOFFObjectTargetWriter::~MCWinCOFFObjectTargetWriter()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1930712"></a>

## llvm::MCWinCOFFObjectTargetWriter::getMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 31 · function

```
unsigned llvm::MCWinCOFFObjectTargetWriter::getMachine() const
```

AST · строки 31–31

```
31 Возвращает Machine
```

<a id="sym-1930713"></a>

## llvm::MCWinCOFFObjectTargetWriter::getRelocType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 32 · prototype

```
unsigned llvm::MCWinCOFFObjectTargetWriter::getRelocType(const MCValue & Target,const MCFixup & Fixup,bool IsCrossSection,const MCAsmBackend & MAB) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930714"></a>

## llvm::MCWinCOFFObjectTargetWriter::recordRelocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 35 · function

```
bool llvm::MCWinCOFFObjectTargetWriter::recordRelocation(const MCFixup &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1930715"></a>

## llvm::createWinCOFFObjectWriter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFObjectWriter.h, строка 43 · prototype

```
MCObjectWriter * llvm::createWinCOFFObjectWriter(MCWinCOFFObjectTargetWriter * MOTW,raw_pwrite_stream & OS)
```

Комментарий исходника

```
\brief Construct a new Win COFF writer instance.

\param MOTW - The target specific WinCOFF writer subclass.
\param OS - The stream to write to.
\returns The constructed object writer.
```

<a id="sym-1930716"></a>

## llvm::MCWinCOFFStreamer::MCWinCOFFStreamer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 31 · prototype

```
llvm::MCWinCOFFStreamer::MCWinCOFFStreamer(MCContext & Context,MCAsmBackend & MAB,MCCodeEmitter & CE,raw_pwrite_stream & OS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930717"></a>

## llvm::MCWinCOFFStreamer::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 35 · function

```
void llvm::MCWinCOFFStreamer::reset()
```

AST · строки 35–38

```
36 Записывает в CurSymbol значение nullptr
37 Вызывает MCObjectStreamer::reset()
```

<a id="sym-1930718"></a>

## llvm::MCWinCOFFStreamer::InitSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 43 · prototype

```
void llvm::MCWinCOFFStreamer::InitSections(bool NoExecStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930719"></a>

## llvm::MCWinCOFFStreamer::EmitLabel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 44 · prototype

```
void llvm::MCWinCOFFStreamer::EmitLabel(MCSymbol * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930720"></a>

## llvm::MCWinCOFFStreamer::EmitAssemblerFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 45 · prototype

```
void llvm::MCWinCOFFStreamer::EmitAssemblerFlag(MCAssemblerFlag Flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930721"></a>

## llvm::MCWinCOFFStreamer::EmitThumbFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 46 · prototype

```
void llvm::MCWinCOFFStreamer::EmitThumbFunc(MCSymbol * Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930722"></a>

## llvm::MCWinCOFFStreamer::EmitSymbolAttribute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 47 · prototype

```
bool llvm::MCWinCOFFStreamer::EmitSymbolAttribute(MCSymbol * Symbol,MCSymbolAttr Attribute)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930723"></a>

## llvm::MCWinCOFFStreamer::EmitSymbolDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 48 · prototype

```
void llvm::MCWinCOFFStreamer::EmitSymbolDesc(MCSymbol * Symbol,unsigned DescValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930724"></a>

## llvm::MCWinCOFFStreamer::BeginCOFFSymbolDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 49 · prototype

```
void llvm::MCWinCOFFStreamer::BeginCOFFSymbolDef(MCSymbol const * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930725"></a>

## llvm::MCWinCOFFStreamer::EmitCOFFSymbolStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 50 · prototype

```
void llvm::MCWinCOFFStreamer::EmitCOFFSymbolStorageClass(int StorageClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930726"></a>

## llvm::MCWinCOFFStreamer::EmitCOFFSymbolType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 51 · prototype

```
void llvm::MCWinCOFFStreamer::EmitCOFFSymbolType(int Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930727"></a>

## llvm::MCWinCOFFStreamer::EndCOFFSymbolDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 52 · prototype

```
void llvm::MCWinCOFFStreamer::EndCOFFSymbolDef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930728"></a>

## llvm::MCWinCOFFStreamer::EmitCOFFSafeSEH

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 53 · prototype

```
void llvm::MCWinCOFFStreamer::EmitCOFFSafeSEH(MCSymbol const * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930729"></a>

## llvm::MCWinCOFFStreamer::EmitCOFFSectionIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 54 · prototype

```
void llvm::MCWinCOFFStreamer::EmitCOFFSectionIndex(MCSymbol const * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930730"></a>

## llvm::MCWinCOFFStreamer::EmitCOFFSecRel32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 55 · prototype

```
void llvm::MCWinCOFFStreamer::EmitCOFFSecRel32(MCSymbol const * Symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930731"></a>

## llvm::MCWinCOFFStreamer::EmitCommonSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 56 · prototype

```
void llvm::MCWinCOFFStreamer::EmitCommonSymbol(MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930732"></a>

## llvm::MCWinCOFFStreamer::EmitLocalCommonSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 58 · prototype

```
void llvm::MCWinCOFFStreamer::EmitLocalCommonSymbol(MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930733"></a>

## llvm::MCWinCOFFStreamer::EmitZerofill

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 60 · prototype

```
void llvm::MCWinCOFFStreamer::EmitZerofill(MCSection * Section,MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930734"></a>

## llvm::MCWinCOFFStreamer::EmitTBSSSymbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 62 · prototype

```
void llvm::MCWinCOFFStreamer::EmitTBSSSymbol(MCSection * Section,MCSymbol * Symbol,uint64_t Size,unsigned ByteAlignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930735"></a>

## llvm::MCWinCOFFStreamer::EmitFileDirective

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 64 · prototype

```
void llvm::MCWinCOFFStreamer::EmitFileDirective(StringRef Filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930736"></a>

## llvm::MCWinCOFFStreamer::EmitIdent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 65 · prototype

```
void llvm::MCWinCOFFStreamer::EmitIdent(StringRef IdentString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930737"></a>

## llvm::MCWinCOFFStreamer::EmitWinEHHandlerData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 66 · prototype

```
void llvm::MCWinCOFFStreamer::EmitWinEHHandlerData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930738"></a>

## llvm::MCWinCOFFStreamer::FinishImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 67 · prototype

```
void llvm::MCWinCOFFStreamer::FinishImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930739"></a>

## llvm::MCWinCOFFStreamer::EmitInstToData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 73 · prototype

```
void llvm::MCWinCOFFStreamer::EmitInstToData(const MCInst & Inst,const MCSubtargetInfo & STI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930740"></a>

## llvm::MCWinCOFFStreamer::FatalError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinCOFFStreamer.h, строка 76 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::MCWinCOFFStreamer::FatalError(const Twine & Msg) const
```

[Одноимённые определения макроса](macros.md#macro-568)

<a id="sym-1930741"></a>

## llvm::WinEH::Instruction::Instruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 29 · function

```
llvm::WinEH::Instruction::Instruction(unsigned Op,MCSymbol * L,unsigned Reg,unsigned Off)
```

AST · строки 29–30

```
30 Инициализирует — : Label(L), Offset(Off), Register(Reg), Operation(Op)
30 Пустое тело функции.
```

<a id="sym-1930742"></a>

## llvm::WinEH::FrameInfo::FrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 48 · function

```
llvm::WinEH::FrameInfo::FrameInfo()
```

AST · строки 48–52

```
49 Инициализирует — : Begin(nullptr), End(nullptr), ExceptionHandler(nullptr), Function(nullptr), PrologEnd(nullptr), Symbol(nullptr), HandlesUnwind(false), HandlesExceptions(false), LastFrameInst(-1), ChainedParent(nullptr), Instructions()
52 Пустое тело функции.
```

<a id="sym-1930743"></a>

## llvm::WinEH::FrameInfo::FrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 53 · function

```
llvm::WinEH::FrameInfo::FrameInfo(const MCSymbol * Function,const MCSymbol * BeginFuncEHLabel)
```

AST · строки 53–57

```
54 Инициализирует — : Begin(BeginFuncEHLabel), End(nullptr), ExceptionHandler(nullptr), Function(Function), PrologEnd(nullptr), Symbol(nullptr), HandlesUnwind(false), HandlesExceptions(false), LastFrameInst(-1), ChainedParent(nullptr), Instructions()
57 Пустое тело функции.
```

<a id="sym-1930744"></a>

## llvm::WinEH::FrameInfo::FrameInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 58 · function

```
llvm::WinEH::FrameInfo::FrameInfo(const MCSymbol * Function,const MCSymbol * BeginFuncEHLabel,const FrameInfo * ChainedParent)
```

AST · строки 58–63

```
60 Инициализирует — : Begin(BeginFuncEHLabel), End(nullptr), ExceptionHandler(nullptr), Function(Function), PrologEnd(nullptr), Symbol(nullptr), HandlesUnwind(false), HandlesExceptions(false), LastFrameInst(-1), ChainedParent(ChainedParent), Instructions()
63 Пустое тело функции.
```

<a id="sym-1930745"></a>

## llvm::WinEH::UnwindEmitter::getPDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 68 · prototype

```
MCSection * llvm::WinEH::UnwindEmitter::getPDataSection(const MCSymbol * Function,MCContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930746"></a>

## llvm::WinEH::UnwindEmitter::getXDataSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 70 · prototype

```
MCSection * llvm::WinEH::UnwindEmitter::getXDataSection(const MCSymbol * Function,MCContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930747"></a>

## llvm::WinEH::UnwindEmitter::~UnwindEmitter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 73 · function

```
llvm::WinEH::UnwindEmitter::~UnwindEmitter()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1930748"></a>

## llvm::WinEH::UnwindEmitter::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 78 · prototype

```
void llvm::WinEH::UnwindEmitter::Emit(MCStreamer & Streamer) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930749"></a>

## llvm::WinEH::UnwindEmitter::EmitUnwindInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MCWinEH.h, строка 79 · prototype

```
void llvm::WinEH::UnwindEmitter::EmitUnwindInfo(MCStreamer & Streamer,FrameInfo * FI) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1930750"></a>

## llvm::MachineLocation::MachineLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 36 · function

```
llvm::MachineLocation::MachineLocation()
```

AST · строки 36–37

```
37 Инициализирует — : IsRegister(false), Register(0), Offset(0)
37 Пустое тело функции.
```

<a id="sym-1930751"></a>

## llvm::MachineLocation::MachineLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 39 · function

```
llvm::MachineLocation::MachineLocation(unsigned R)
```

AST · строки 39–40

```
40 Инициализирует — : IsRegister(true), Register(R), Offset(0)
40 Пустое тело функции.
```

<a id="sym-1930752"></a>

## llvm::MachineLocation::MachineLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 42 · function

```
llvm::MachineLocation::MachineLocation(unsigned R,int O)
```

AST · строки 42–43

```
43 Инициализирует — : IsRegister(false), Register(R), Offset(O)
43 Пустое тело функции.
```

<a id="sym-1930753"></a>

## llvm::MachineLocation::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 45 · function

```
bool llvm::MachineLocation::operator ==(const MachineLocation & Other) const
```

AST · строки 45–48

```
46 Возвращает IsRegister == Other.IsRegister && Register == Other.Register && Offset == Other.Offset
```

<a id="sym-1930754"></a>

## llvm::MachineLocation::isIndirect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 52 · function

```
bool llvm::MachineLocation::isIndirect() const
```

Возвращает результат применения оператора ! к IsRegister.

AST · строки 52–52

```
52 Возвращает !IsRegister
```

<a id="sym-1930755"></a>

## llvm::MachineLocation::isReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 53 · function

```
bool llvm::MachineLocation::isReg() const
```

AST · строки 53–53

```
53 Возвращает IsRegister
```

<a id="sym-1930756"></a>

## llvm::MachineLocation::getReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 54 · function

```
unsigned llvm::MachineLocation::getReg() const
```

AST · строки 54–54

```
54 Возвращает Register
```

<a id="sym-1930757"></a>

## llvm::MachineLocation::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 55 · function

```
int llvm::MachineLocation::getOffset() const
```

AST · строки 55–55

```
55 Возвращает Offset
```

<a id="sym-1930758"></a>

## llvm::MachineLocation::setIsRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 56 · function

```
void llvm::MachineLocation::setIsRegister(bool Is)
```

Выполняет присваивание IsRegister из Is. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в IsRegister значение Is
```

<a id="sym-1930759"></a>

## llvm::MachineLocation::setRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 57 · function

```
void llvm::MachineLocation::setRegister(unsigned R)
```

Выполняет присваивание Register из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в Register значение R
```

<a id="sym-1930760"></a>

## llvm::MachineLocation::setOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 58 · function

```
void llvm::MachineLocation::setOffset(int O)
```

Выполняет присваивание Offset из O. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в Offset значение O
```

<a id="sym-1930761"></a>

## llvm::MachineLocation::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 60 · function

```
void llvm::MachineLocation::set(unsigned R)
```

AST · строки 60–64

```
61 Записывает в IsRegister значение true
62 Записывает в Register значение R
63 Записывает в Offset значение 0
```

<a id="sym-1930762"></a>

## llvm::MachineLocation::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 66 · function

```
void llvm::MachineLocation::set(unsigned R,int O)
```

AST · строки 66–70

```
67 Записывает в IsRegister значение false
68 Записывает в Register значение R
69 Записывает в Offset значение O
```

<a id="sym-1930763"></a>

## llvm::MachineLocation::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 73 · prototype

```
void llvm::MachineLocation::dump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930764"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/MachineLocation.h, строка 77 · function

```
bool llvm::operator !=(const MachineLocation & LHS,const MachineLocation & RHS)
```

AST · строки 77–79

```
78 Возвращает !(LHS == RHS)
```

<a id="sym-1930765"></a>

## llvm::SectionKind::isMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 136 · function

```
bool llvm::SectionKind::isMetadata() const
```

Результат определяет оператор == для левого операнда K и правого операнда Metadata.

AST · строки 136–136

```
136 Возвращает K == Metadata
```

<a id="sym-1930766"></a>

## llvm::SectionKind::isText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 137 · function

```
bool llvm::SectionKind::isText() const
```

Результат определяет оператор == для левого операнда K и правого операнда Text.

AST · строки 137–137

```
137 Возвращает K == Text
```

<a id="sym-1930767"></a>

## llvm::SectionKind::isReadOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 139 · function

```
bool llvm::SectionKind::isReadOnly() const
```

AST · строки 139–142

```
140 Возвращает K == ReadOnly || isMergeableCString() || isMergeableConst()
```

<a id="sym-1930768"></a>

## llvm::SectionKind::isMergeableCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 144 · function

```
bool llvm::SectionKind::isMergeableCString() const
```

AST · строки 144–147

```
145 Возвращает K == Mergeable1ByteCString || K == Mergeable2ByteCString || K == Mergeable4ByteCString
```

<a id="sym-1930769"></a>

## llvm::SectionKind::isMergeable1ByteCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 148 · function

```
bool llvm::SectionKind::isMergeable1ByteCString() const
```

Результат определяет оператор == для левого операнда K и правого операнда Mergeable1ByteCString.

AST · строки 148–148

```
148 Возвращает K == Mergeable1ByteCString
```

<a id="sym-1930770"></a>

## llvm::SectionKind::isMergeable2ByteCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 149 · function

```
bool llvm::SectionKind::isMergeable2ByteCString() const
```

Результат определяет оператор == для левого операнда K и правого операнда Mergeable2ByteCString.

AST · строки 149–149

```
149 Возвращает K == Mergeable2ByteCString
```

<a id="sym-1930771"></a>

## llvm::SectionKind::isMergeable4ByteCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 150 · function

```
bool llvm::SectionKind::isMergeable4ByteCString() const
```

Результат определяет оператор == для левого операнда K и правого операнда Mergeable4ByteCString.

AST · строки 150–150

```
150 Возвращает K == Mergeable4ByteCString
```

<a id="sym-1930772"></a>

## llvm::SectionKind::isMergeableConst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 152 · function

```
bool llvm::SectionKind::isMergeableConst() const
```

AST · строки 152–155

```
153 Возвращает K == MergeableConst4 || K == MergeableConst8 || K == MergeableConst16
```

<a id="sym-1930773"></a>

## llvm::SectionKind::isMergeableConst4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 156 · function

```
bool llvm::SectionKind::isMergeableConst4() const
```

Результат определяет оператор == для левого операнда K и правого операнда MergeableConst4.

AST · строки 156–156

```
156 Возвращает K == MergeableConst4
```

<a id="sym-1930774"></a>

## llvm::SectionKind::isMergeableConst8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 157 · function

```
bool llvm::SectionKind::isMergeableConst8() const
```

Результат определяет оператор == для левого операнда K и правого операнда MergeableConst8.

AST · строки 157–157

```
157 Возвращает K == MergeableConst8
```

<a id="sym-1930775"></a>

## llvm::SectionKind::isMergeableConst16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 158 · function

```
bool llvm::SectionKind::isMergeableConst16() const
```

Результат определяет оператор == для левого операнда K и правого операнда MergeableConst16.

AST · строки 158–158

```
158 Возвращает K == MergeableConst16
```

<a id="sym-1930776"></a>

## llvm::SectionKind::isWriteable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 160 · function

```
bool llvm::SectionKind::isWriteable() const
```

AST · строки 160–162

```
161 Возвращает isThreadLocal() || isGlobalWriteableData()
```

<a id="sym-1930777"></a>

## llvm::SectionKind::isThreadLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 164 · function

```
bool llvm::SectionKind::isThreadLocal() const
```

AST · строки 164–166

```
165 Возвращает K == ThreadData || K == ThreadBSS
```

<a id="sym-1930778"></a>

## llvm::SectionKind::isThreadBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 168 · function

```
bool llvm::SectionKind::isThreadBSS() const
```

Результат определяет оператор == для левого операнда K и правого операнда ThreadBSS.

AST · строки 168–168

```
168 Возвращает K == ThreadBSS
```

<a id="sym-1930779"></a>

## llvm::SectionKind::isThreadData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 169 · function

```
bool llvm::SectionKind::isThreadData() const
```

Результат определяет оператор == для левого операнда K и правого операнда ThreadData.

AST · строки 169–169

```
169 Возвращает K == ThreadData
```

<a id="sym-1930780"></a>

## llvm::SectionKind::isGlobalWriteableData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 171 · function

```
bool llvm::SectionKind::isGlobalWriteableData() const
```

AST · строки 171–173

```
172 Возвращает isBSS() || isCommon() || isDataRel() || isReadOnlyWithRel()
```

<a id="sym-1930781"></a>

## llvm::SectionKind::isBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 175 · function

```
bool llvm::SectionKind::isBSS() const
```

AST · строки 175–175

```
175 Возвращает K == BSS || K == BSSLocal || K == BSSExtern
```

<a id="sym-1930782"></a>

## llvm::SectionKind::isBSSLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 176 · function

```
bool llvm::SectionKind::isBSSLocal() const
```

Результат определяет оператор == для левого операнда K и правого операнда BSSLocal.

AST · строки 176–176

```
176 Возвращает K == BSSLocal
```

<a id="sym-1930783"></a>

## llvm::SectionKind::isBSSExtern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 177 · function

```
bool llvm::SectionKind::isBSSExtern() const
```

Результат определяет оператор == для левого операнда K и правого операнда BSSExtern.

AST · строки 177–177

```
177 Возвращает K == BSSExtern
```

<a id="sym-1930784"></a>

## llvm::SectionKind::isCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 179 · function

```
bool llvm::SectionKind::isCommon() const
```

Результат определяет оператор == для левого операнда K и правого операнда Common.

AST · строки 179–179

```
179 Возвращает K == Common
```

<a id="sym-1930785"></a>

## llvm::SectionKind::isDataRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 181 · function

```
bool llvm::SectionKind::isDataRel() const
```

AST · строки 181–183

```
182 Возвращает K == DataRel || K == DataRelLocal || K == DataNoRel
```

<a id="sym-1930786"></a>

## llvm::SectionKind::isDataRelLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 185 · function

```
bool llvm::SectionKind::isDataRelLocal() const
```

AST · строки 185–187

```
186 Возвращает K == DataRelLocal || K == DataNoRel
```

<a id="sym-1930787"></a>

## llvm::SectionKind::isDataNoRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 189 · function

```
bool llvm::SectionKind::isDataNoRel() const
```

Результат определяет оператор == для левого операнда K и правого операнда DataNoRel.

AST · строки 189–189

```
189 Возвращает K == DataNoRel
```

<a id="sym-1930788"></a>

## llvm::SectionKind::isReadOnlyWithRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 191 · function

```
bool llvm::SectionKind::isReadOnlyWithRel() const
```

AST · строки 191–193

```
192 Возвращает K == ReadOnlyWithRel || K == ReadOnlyWithRelLocal
```

<a id="sym-1930789"></a>

## llvm::SectionKind::isReadOnlyWithRelLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 195 · function

```
bool llvm::SectionKind::isReadOnlyWithRelLocal() const
```

Результат определяет оператор == для левого операнда K и правого операнда ReadOnlyWithRelLocal.

AST · строки 195–197

```
196 Возвращает K == ReadOnlyWithRelLocal
```

<a id="sym-1930790"></a>

## llvm::SectionKind::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 199 · function

```
SectionKind llvm::SectionKind::get(Kind K)
```

AST · строки 199–203

```
200 Объявляет — SectionKind Res;
201 Записывает в Res.K значение K
202 Возвращает Res
```

<a id="sym-1930791"></a>

## llvm::SectionKind::getMetadata

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 206 · function

```
SectionKind llvm::SectionKind::getMetadata()
```

Возвращает результат get с аргументами Metadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает get(Metadata)
```

<a id="sym-1930792"></a>

## llvm::SectionKind::getText

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 207 · function

```
SectionKind llvm::SectionKind::getText()
```

Возвращает результат get с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает get(Text)
```

<a id="sym-1930793"></a>

## llvm::SectionKind::getReadOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 208 · function

```
SectionKind llvm::SectionKind::getReadOnly()
```

Возвращает результат get с аргументами ReadOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает get(ReadOnly)
```

<a id="sym-1930794"></a>

## llvm::SectionKind::getMergeable1ByteCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 209 · function

```
SectionKind llvm::SectionKind::getMergeable1ByteCString()
```

Возвращает результат get с аргументами Mergeable1ByteCString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–211

```
210 Возвращает get(Mergeable1ByteCString)
```

<a id="sym-1930795"></a>

## llvm::SectionKind::getMergeable2ByteCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 212 · function

```
SectionKind llvm::SectionKind::getMergeable2ByteCString()
```

Возвращает результат get с аргументами Mergeable2ByteCString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–214

```
213 Возвращает get(Mergeable2ByteCString)
```

<a id="sym-1930796"></a>

## llvm::SectionKind::getMergeable4ByteCString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 215 · function

```
SectionKind llvm::SectionKind::getMergeable4ByteCString()
```

Возвращает результат get с аргументами Mergeable4ByteCString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–217

```
216 Возвращает get(Mergeable4ByteCString)
```

<a id="sym-1930797"></a>

## llvm::SectionKind::getMergeableConst4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 218 · function

```
SectionKind llvm::SectionKind::getMergeableConst4()
```

Возвращает результат get с аргументами MergeableConst4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает get(MergeableConst4)
```

<a id="sym-1930798"></a>

## llvm::SectionKind::getMergeableConst8

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 219 · function

```
SectionKind llvm::SectionKind::getMergeableConst8()
```

Возвращает результат get с аргументами MergeableConst8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает get(MergeableConst8)
```

<a id="sym-1930799"></a>

## llvm::SectionKind::getMergeableConst16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 220 · function

```
SectionKind llvm::SectionKind::getMergeableConst16()
```

Возвращает результат get с аргументами MergeableConst16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает get(MergeableConst16)
```

<a id="sym-1930800"></a>

## llvm::SectionKind::getThreadBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 221 · function

```
SectionKind llvm::SectionKind::getThreadBSS()
```

Возвращает результат get с аргументами ThreadBSS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает get(ThreadBSS)
```

<a id="sym-1930801"></a>

## llvm::SectionKind::getThreadData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 222 · function

```
SectionKind llvm::SectionKind::getThreadData()
```

Возвращает результат get с аргументами ThreadData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает get(ThreadData)
```

<a id="sym-1930802"></a>

## llvm::SectionKind::getBSS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 223 · function

```
SectionKind llvm::SectionKind::getBSS()
```

Возвращает результат get с аргументами BSS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает get(BSS)
```

<a id="sym-1930803"></a>

## llvm::SectionKind::getBSSLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 224 · function

```
SectionKind llvm::SectionKind::getBSSLocal()
```

Возвращает результат get с аргументами BSSLocal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает get(BSSLocal)
```

<a id="sym-1930804"></a>

## llvm::SectionKind::getBSSExtern

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 225 · function

```
SectionKind llvm::SectionKind::getBSSExtern()
```

Возвращает результат get с аргументами BSSExtern. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает get(BSSExtern)
```

<a id="sym-1930805"></a>

## llvm::SectionKind::getCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 226 · function

```
SectionKind llvm::SectionKind::getCommon()
```

Возвращает результат get с аргументами Common. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает get(Common)
```

<a id="sym-1930806"></a>

## llvm::SectionKind::getDataRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 227 · function

```
SectionKind llvm::SectionKind::getDataRel()
```

Возвращает результат get с аргументами DataRel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает get(DataRel)
```

<a id="sym-1930807"></a>

## llvm::SectionKind::getDataRelLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 228 · function

```
SectionKind llvm::SectionKind::getDataRelLocal()
```

Возвращает результат get с аргументами DataRelLocal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает get(DataRelLocal)
```

<a id="sym-1930808"></a>

## llvm::SectionKind::getDataNoRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 229 · function

```
SectionKind llvm::SectionKind::getDataNoRel()
```

Возвращает результат get с аргументами DataNoRel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает get(DataNoRel)
```

<a id="sym-1930809"></a>

## llvm::SectionKind::getReadOnlyWithRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 230 · function

```
SectionKind llvm::SectionKind::getReadOnlyWithRel()
```

Возвращает результат get с аргументами ReadOnlyWithRel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает get(ReadOnlyWithRel)
```

<a id="sym-1930810"></a>

## llvm::SectionKind::getReadOnlyWithRelLocal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SectionKind.h, строка 231 · function

```
SectionKind llvm::SectionKind::getReadOnlyWithRelLocal()
```

Возвращает результат get с аргументами ReadOnlyWithRelLocal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–233

```
232 Возвращает get(ReadOnlyWithRelLocal)
```

<a id="sym-1930811"></a>

## llvm::StringTableBuilder::add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/StringTableBuilder.h, строка 27 · function

```
StringRef llvm::StringTableBuilder::add(StringRef s)
```

AST · строки 27–30

```
28 Вызывает assert(!isFinalized())
29 Возвращает StringIndexMap.insert(std::make_pair(s, 0)).first->first()
```

<a id="sym-1930812"></a>

## llvm::StringTableBuilder::finalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/StringTableBuilder.h, строка 40 · prototype

```
void llvm::StringTableBuilder::finalize(Kind kind)
```

Комментарий исходника

```
\brief Analyze the strings and build the final table. No more strings can
be added after this point.
```

<a id="sym-1930813"></a>

## llvm::StringTableBuilder::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/StringTableBuilder.h, строка 44 · function

```
StringRef llvm::StringTableBuilder::data()
```

AST · строки 44–47

```
45 Вызывает assert(isFinalized())
46 Возвращает StringTable
```

<a id="sym-1930814"></a>

## llvm::StringTableBuilder::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/StringTableBuilder.h, строка 51 · function

```
size_t llvm::StringTableBuilder::getOffset(StringRef s)
```

AST · строки 51–55

```
52 Вызывает assert(isFinalized())
53 Вызывает assert(StringIndexMap.count(s) && "String is not in table!")
54 Возвращает StringIndexMap[s]
```

<a id="sym-1930815"></a>

## llvm::StringTableBuilder::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/StringTableBuilder.h, строка 57 · prototype

```
void llvm::StringTableBuilder::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930816"></a>

## llvm::StringTableBuilder::isFinalized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/StringTableBuilder.h, строка 60 · function

```
bool llvm::StringTableBuilder::isFinalized()
```

AST · строки 60–62

```
61 Возвращает !StringTable.empty()
```

<a id="sym-1930817"></a>

## llvm::FeatureBitset::FeatureBitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 37 · function

```
llvm::FeatureBitset::FeatureBitset()
```

AST · строки 37–37

```
37 Инициализирует — : bitset()
37 Пустое тело функции.
```

<a id="sym-1930818"></a>

## llvm::FeatureBitset::FeatureBitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 39 · function

```
llvm::FeatureBitset::FeatureBitset(const bitset<MAX_SUBTARGET_FEATURES> & B)
```

AST · строки 39–39

```
39 Инициализирует — : bitset(B)
39 Пустое тело функции.
```

<a id="sym-1930819"></a>

## llvm::FeatureBitset::FeatureBitset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 41 · function

```
llvm::FeatureBitset::FeatureBitset(std::initializer_list<unsigned> Init)
```

AST · строки 41–44

```
41 Инициализирует — : bitset()
42 Цикл — for (auto I = Init.begin() , E = Init.end(); I != E; ++I)
43   Вызывает set(*I)
```

<a id="sym-1930820"></a>

## llvm::SubtargetFeatureKV::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 59 · function

```
bool llvm::SubtargetFeatureKV::operator <(StringRef S) const
```

AST · строки 59–61

```
60 Возвращает StringRef(Key) < S
```

<a id="sym-1930821"></a>

## llvm::SubtargetInfoKV::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 74 · function

```
bool llvm::SubtargetInfoKV::operator <(StringRef S) const
```

AST · строки 74–76

```
75 Возвращает StringRef(Key) < S
```

<a id="sym-1930822"></a>

## llvm::SubtargetFeatures::SubtargetFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 93 · prototype

```
llvm::SubtargetFeatures::SubtargetFeatures(StringRef Initial="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1930823"></a>

## llvm::SubtargetFeatures::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 96 · prototype

```
std::string llvm::SubtargetFeatures::getString() const
```

Комментарий исходника

```
Features string accessors.
```

<a id="sym-1930824"></a>

## llvm::SubtargetFeatures::AddFeature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 99 · prototype

```
void llvm::SubtargetFeatures::AddFeature(StringRef String,bool Enable=true)
```

Комментарий исходника

```
Adding Features.
```

<a id="sym-1930825"></a>

## llvm::SubtargetFeatures::ToggleFeature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 103 · prototype

```
FeatureBitset llvm::SubtargetFeatures::ToggleFeature(FeatureBitset Bits,StringRef String,ArrayRef<SubtargetFeatureKV> FeatureTable)
```

Комментарий исходника

```
ToggleFeature - Toggle a feature and returns the newly updated feature
bits.
```

<a id="sym-1930826"></a>

## llvm::SubtargetFeatures::ApplyFeatureFlag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 107 · prototype

```
FeatureBitset llvm::SubtargetFeatures::ApplyFeatureFlag(FeatureBitset Bits,StringRef Feature,ArrayRef<SubtargetFeatureKV> FeatureTable)
```

Комментарий исходника

```
Apply the feature flag and return the newly updated feature bits.
```

<a id="sym-1930827"></a>

## llvm::SubtargetFeatures::getFeatureBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 111 · prototype

```
FeatureBitset llvm::SubtargetFeatures::getFeatureBits(StringRef CPU,ArrayRef<SubtargetFeatureKV> CPUTable,ArrayRef<SubtargetFeatureKV> FeatureTable)
```

Комментарий исходника

```
Get feature bits of a CPU.
```

<a id="sym-1930828"></a>

## llvm::SubtargetFeatures::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 116 · prototype

```
void llvm::SubtargetFeatures::print(raw_ostream & OS) const
```

Комментарий исходника

```
Print feature string.
```

<a id="sym-1930829"></a>

## llvm::SubtargetFeatures::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 119 · prototype

```
void llvm::SubtargetFeatures::dump() const
```

Комментарий исходника

```
Dump feature info.
```

<a id="sym-1930830"></a>

## llvm::SubtargetFeatures::getDefaultSubtargetFeatures

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/SubtargetFeature.h, строка 122 · prototype

```
void llvm::SubtargetFeatures::getDefaultSubtargetFeatures(const Triple & Triple)
```

Комментарий исходника

```
Adds the default features for the specified target triple.
```

<a id="sym-1930831"></a>

## llvm::yaml::BinaryRef::BinaryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 58 · function

```
llvm::yaml::BinaryRef::BinaryRef(ArrayRef<uint8_t> Data)
```

AST · строки 58–58

```
58 Инициализирует — : Data(Data), DataIsHexString(false)
58 Пустое тело функции.
```

<a id="sym-1930832"></a>

## llvm::yaml::BinaryRef::BinaryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 59 · function

```
llvm::yaml::BinaryRef::BinaryRef(StringRef Data)
```

AST · строки 59–61

```
60 Инициализирует — : Data(reinterpret_cast<const uint8_t *>(Data.data()), Data.size()), DataIsHexString(true)
61 Пустое тело функции.
```

<a id="sym-1930833"></a>

## llvm::yaml::BinaryRef::BinaryRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 62 · function

```
llvm::yaml::BinaryRef::BinaryRef()
```

AST · строки 62–62

```
62 Инициализирует — : DataIsHexString(true)
62 Пустое тело функции.
```

<a id="sym-1930834"></a>

## llvm::yaml::BinaryRef::binary_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 65 · function

```
ArrayRef<uint8_t>::size_type llvm::yaml::BinaryRef::binary_size() const
```

AST · строки 65–69

```
66 Если (DataIsHexString)
67   Возвращает Data.size() / 2
68 Возвращает Data.size()
```

<a id="sym-1930835"></a>

## llvm::yaml::BinaryRef::writeAsBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 72 · prototype

```
void llvm::yaml::BinaryRef::writeAsBinary(raw_ostream & OS) const
```

Комментарий исходника

```
\brief Write the contents (regardless of whether it is binary or a
hex string) as binary to the given raw_ostream.
```

<a id="sym-1930836"></a>

## llvm::yaml::BinaryRef::writeAsHex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 77 · prototype

```
void llvm::yaml::BinaryRef::writeAsHex(raw_ostream & OS) const
```

Комментарий исходника

```
\brief Write the contents (regardless of whether it is binary or a
hex string) as hex to the given raw_ostream.

For example, a possible output could be `DEADBEEFCAFEBABE`.
```

<a id="sym-1930837"></a>

## llvm::yaml::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 80 · function

```
bool llvm::yaml::operator ==(const BinaryRef & LHS,const BinaryRef & RHS)
```

AST · строки 80–86

```
82 Если (LHS.Data.empty() && RHS.Data.empty())
83   Возвращает true
85 Возвращает LHS.DataIsHexString == RHS.DataIsHexString && LHS.Data == RHS.Data
```

<a id="sym-1930838"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 89 · prototype

```
void llvm::yaml::ScalarTraits::output(const BinaryRef &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930839"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 90 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,BinaryRef &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930840"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/MC/YAML.h, строка 91 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef S)
```

Возвращает результат needsQuotes с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает needsQuotes(S)
```

<a id="sym-1930841"></a>

## llvm::object::ArchiveMemberHeader::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 37 · prototype

```
llvm::StringRef llvm::object::ArchiveMemberHeader::getName() const
```

Комментарий исходника

```
Get the name without looking up long names.
```

<a id="sym-1930842"></a>

## llvm::object::ArchiveMemberHeader::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 40 · prototype

```
uint32_t llvm::object::ArchiveMemberHeader::getSize() const
```

Комментарий исходника

```
Members are not larger than 4GB.
```

<a id="sym-1930843"></a>

## llvm::object::ArchiveMemberHeader::getAccessMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 42 · prototype

```
sys::fs::perms llvm::object::ArchiveMemberHeader::getAccessMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930844"></a>

## llvm::object::ArchiveMemberHeader::getLastModified

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 43 · prototype

```
sys::TimeValue llvm::object::ArchiveMemberHeader::getLastModified() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930845"></a>

## llvm::object::ArchiveMemberHeader::getRawLastModified

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 44 · function

```
llvm::StringRef llvm::object::ArchiveMemberHeader::getRawLastModified() const
```

AST · строки 44–46

```
45 Возвращает StringRef(LastModified, sizeof(LastModified)).rtrim(" ")
```

<a id="sym-1930846"></a>

## llvm::object::ArchiveMemberHeader::getUID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 47 · prototype

```
unsigned llvm::object::ArchiveMemberHeader::getUID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930847"></a>

## llvm::object::ArchiveMemberHeader::getGID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 48 · prototype

```
unsigned llvm::object::ArchiveMemberHeader::getGID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930848"></a>

## llvm::object::Archive::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 52 · prototype

```
void llvm::object::Archive::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930849"></a>

## llvm::object::Archive::Child::getHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 61 · function

```
const ArchiveMemberHeader * llvm::object::Archive::Child::getHeader() const
```

AST · строки 61–63

```
62 Возвращает reinterpret_cast<const ArchiveMemberHeader *>(Data.data())
```

<a id="sym-1930850"></a>

## llvm::object::Archive::Child::Child

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 66 · prototype

```
llvm::object::Archive::Child::Child(const Archive * Parent,const char * Start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930851"></a>

## llvm::object::Archive::Child::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 68 · function

```
bool llvm::object::Archive::Child::operator ==(const Child & other) const
```

AST · строки 68–71

```
69 Вызывает assert(Parent == other.Parent)
70 Возвращает Data.begin() == other.Data.begin()
```

<a id="sym-1930852"></a>

## llvm::object::Archive::Child::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 73 · function

```
bool llvm::object::Archive::Child::operator <(const Child & other) const
```

AST · строки 73–75

```
74 Возвращает Data.begin() < other.Data.begin()
```

<a id="sym-1930853"></a>

## llvm::object::Archive::Child::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 77 · prototype

```
Child llvm::object::Archive::Child::getNext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930854"></a>

## llvm::object::Archive::Child::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 79 · prototype

```
ErrorOr<StringRef> llvm::object::Archive::Child::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930855"></a>

## llvm::object::Archive::Child::getRawName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 80 · function

```
StringRef llvm::object::Archive::Child::getRawName() const
```

AST · строки 80–80

```
80 Возвращает getHeader()->getName()
```

<a id="sym-1930856"></a>

## llvm::object::Archive::Child::getLastModified

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 81 · function

```
sys::TimeValue llvm::object::Archive::Child::getLastModified() const
```

AST · строки 81–83

```
82 Возвращает getHeader()->getLastModified()
```

<a id="sym-1930857"></a>

## llvm::object::Archive::Child::getRawLastModified

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 84 · function

```
StringRef llvm::object::Archive::Child::getRawLastModified() const
```

AST · строки 84–86

```
85 Возвращает getHeader()->getRawLastModified()
```

<a id="sym-1930858"></a>

## llvm::object::Archive::Child::getUID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 87 · function

```
unsigned llvm::object::Archive::Child::getUID() const
```

AST · строки 87–87

```
87 Возвращает getHeader()->getUID()
```

<a id="sym-1930859"></a>

## llvm::object::Archive::Child::getGID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 88 · function

```
unsigned llvm::object::Archive::Child::getGID() const
```

AST · строки 88–88

```
88 Возвращает getHeader()->getGID()
```

<a id="sym-1930860"></a>

## llvm::object::Archive::Child::getAccessMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 89 · function

```
sys::fs::perms llvm::object::Archive::Child::getAccessMode() const
```

AST · строки 89–91

```
90 Возвращает getHeader()->getAccessMode()
```

<a id="sym-1930861"></a>

## llvm::object::Archive::Child::getSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 93 · prototype

```
uint64_t llvm::object::Archive::Child::getSize() const
```

Комментарий исходника

```
\return the size of the archive member without the header or padding.
```

<a id="sym-1930862"></a>

## llvm::object::Archive::Child::getRawSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 95 · prototype

```
uint64_t llvm::object::Archive::Child::getRawSize() const
```

Комментарий исходника

```
\return the size in the archive header for this member.
```

<a id="sym-1930863"></a>

## llvm::object::Archive::Child::getBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 97 · prototype

```
ErrorOr<StringRef> llvm::object::Archive::Child::getBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930864"></a>

## llvm::object::Archive::Child::getChildOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 98 · prototype

```
uint64_t llvm::object::Archive::Child::getChildOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930865"></a>

## llvm::object::Archive::Child::getMemoryBufferRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 100 · prototype

```
ErrorOr<MemoryBufferRef> llvm::object::Archive::Child::getMemoryBufferRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930866"></a>

## llvm::object::Archive::Child::getAsBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 103 · prototype

```
ErrorOr<std::unique_ptr<Binary>> llvm::object::Archive::Child::getAsBinary(LLVMContext * Context=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930867"></a>

## llvm::object::Archive::child_iterator::child_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 110 · function

```
llvm::object::Archive::child_iterator::child_iterator()
```

AST · строки 110–110

```
110 Инициализирует — : child(Child(nullptr, nullptr))
110 Пустое тело функции.
```

<a id="sym-1930868"></a>

## llvm::object::Archive::child_iterator::child_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 111 · function

```
llvm::object::Archive::child_iterator::child_iterator(const Child & c)
```

AST · строки 111–111

```
111 Инициализирует — : child(c)
111 Пустое тело функции.
```

<a id="sym-1930869"></a>

## llvm::object::Archive::child_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 112 · function

```
const Child * llvm::object::Archive::child_iterator::operator ->() const
```

Применяет унарный оператор & к child и возвращает результат.

AST · строки 112–112

```
112 Возвращает &child
```

<a id="sym-1930870"></a>

## llvm::object::Archive::child_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 113 · function

```
const Child & llvm::object::Archive::child_iterator::operator *() const
```

Границы Ctags · строки 113–113

```
113 Возвращает child
```

<a id="sym-1930871"></a>

## llvm::object::Archive::child_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 115 · function

```
bool llvm::object::Archive::child_iterator::operator ==(const child_iterator & other) const
```

Результат определяет оператор == для левого операнда child и правого операнда other.child.

AST · строки 115–117

```
116 Возвращает child == other.child
```

<a id="sym-1930872"></a>

## llvm::object::Archive::child_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 119 · function

```
bool llvm::object::Archive::child_iterator::operator !=(const child_iterator & other) const
```

AST · строки 119–121

```
120 Возвращает !(*this == other)
```

<a id="sym-1930873"></a>

## llvm::object::Archive::child_iterator::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 123 · function

```
bool llvm::object::Archive::child_iterator::operator <(const child_iterator & other) const
```

Результат определяет оператор < для левого операнда child и правого операнда other.child.

AST · строки 123–125

```
124 Возвращает child < other.child
```

<a id="sym-1930874"></a>

## llvm::object::Archive::child_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 127 · function

```
child_iterator & llvm::object::Archive::child_iterator::operator ++()
```

Границы Ctags · строки 127–130

```
128 Записывает в child значение child.getNext()
129 Возвращает *this
```

<a id="sym-1930875"></a>

## llvm::object::Archive::Symbol::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 139 · function

```
bool llvm::object::Archive::Symbol::operator ==(const Symbol & other) const
```

AST · строки 139–141

```
140 Возвращает (Parent == other.Parent) && (SymbolIndex == other.SymbolIndex)
```

<a id="sym-1930876"></a>

## llvm::object::Archive::Symbol::Symbol

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 143 · function

```
llvm::object::Archive::Symbol::Symbol(const Archive * p,uint32_t symi,uint32_t stri)
```

AST · строки 143–146

```
144 Инициализирует — : Parent(p) , SymbolIndex(symi) , StringIndex(stri)
146 Пустое тело функции.
```

<a id="sym-1930877"></a>

## llvm::object::Archive::Symbol::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 147 · prototype

```
StringRef llvm::object::Archive::Symbol::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930878"></a>

## llvm::object::Archive::Symbol::getMember

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 148 · prototype

```
ErrorOr<child_iterator> llvm::object::Archive::Symbol::getMember() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930879"></a>

## llvm::object::Archive::Symbol::getNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 149 · prototype

```
Symbol llvm::object::Archive::Symbol::getNext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930880"></a>

## llvm::object::Archive::symbol_iterator::symbol_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 155 · function

```
llvm::object::Archive::symbol_iterator::symbol_iterator(const Symbol & s)
```

AST · строки 155–155

```
155 Инициализирует — : symbol(s)
155 Пустое тело функции.
```

<a id="sym-1930881"></a>

## llvm::object::Archive::symbol_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 156 · function

```
const Symbol * llvm::object::Archive::symbol_iterator::operator ->() const
```

Применяет унарный оператор & к symbol и возвращает результат.

AST · строки 156–156

```
156 Возвращает &symbol
```

<a id="sym-1930882"></a>

## llvm::object::Archive::symbol_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 157 · function

```
const Symbol & llvm::object::Archive::symbol_iterator::operator *() const
```

Границы Ctags · строки 157–157

```
157 Возвращает symbol
```

<a id="sym-1930883"></a>

## llvm::object::Archive::symbol_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 159 · function

```
bool llvm::object::Archive::symbol_iterator::operator ==(const symbol_iterator & other) const
```

Результат определяет оператор == для левого операнда symbol и правого операнда other.symbol.

AST · строки 159–161

```
160 Возвращает symbol == other.symbol
```

<a id="sym-1930884"></a>

## llvm::object::Archive::symbol_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 163 · function

```
bool llvm::object::Archive::symbol_iterator::operator !=(const symbol_iterator & other) const
```

AST · строки 163–165

```
164 Возвращает !(*this == other)
```

<a id="sym-1930885"></a>

## llvm::object::Archive::symbol_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 167 · function

```
symbol_iterator & llvm::object::Archive::symbol_iterator::operator ++()
```

Границы Ctags · строки 167–170

```
168 Записывает в symbol значение symbol.getNext()
169 Возвращает *this
```

<a id="sym-1930886"></a>

## llvm::object::Archive::Archive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 173 · prototype

```
llvm::object::Archive::Archive(MemoryBufferRef Source,std::error_code & EC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930887"></a>

## llvm::object::Archive::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 174 · prototype

```
ErrorOr<std::unique_ptr<Archive>> llvm::object::Archive::create(MemoryBufferRef Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930888"></a>

## llvm::object::Archive::kind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 183 · function

```
Kind llvm::object::Archive::kind() const
```

AST · строки 183–183

```
183 Возвращает (Kind)Format
```

<a id="sym-1930889"></a>

## llvm::object::Archive::isThin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 184 · function

```
bool llvm::object::Archive::isThin() const
```

AST · строки 184–184

```
184 Возвращает IsThin
```

<a id="sym-1930890"></a>

## llvm::object::Archive::child_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 186 · prototype

```
child_iterator llvm::object::Archive::child_begin(bool SkipInternal=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930891"></a>

## llvm::object::Archive::child_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 187 · prototype

```
child_iterator llvm::object::Archive::child_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930892"></a>

## llvm::object::Archive::children

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 188 · function

```
iterator_range<child_iterator> llvm::object::Archive::children(bool SkipInternal=true) const
```

AST · строки 188–191

```
189 Возвращает iterator_range<child_iterator>(child_begin(SkipInternal), child_end())
```

<a id="sym-1930893"></a>

## llvm::object::Archive::symbol_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 193 · prototype

```
symbol_iterator llvm::object::Archive::symbol_begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930894"></a>

## llvm::object::Archive::symbol_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 194 · prototype

```
symbol_iterator llvm::object::Archive::symbol_end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930895"></a>

## llvm::object::Archive::symbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 195 · function

```
iterator_range<symbol_iterator> llvm::object::Archive::symbols() const
```

AST · строки 195–197

```
196 Возвращает iterator_range<symbol_iterator>(symbol_begin(), symbol_end())
```

<a id="sym-1930896"></a>

## llvm::object::Archive::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 200 · function

```
bool llvm::object::Archive::classof(Binary const * v)
```

Возвращает результат v->isArchive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает v->isArchive()
```

<a id="sym-1930897"></a>

## llvm::object::Archive::findSym

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 205 · prototype

```
child_iterator llvm::object::Archive::findSym(StringRef name) const
```

Комментарий исходника

```
check if a symbol is in the archive
```

<a id="sym-1930898"></a>

## llvm::object::Archive::hasSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 207 · prototype

```
bool llvm::object::Archive::hasSymbolTable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930899"></a>

## llvm::object::Archive::getSymbolTableChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 208 · function

```
child_iterator llvm::object::Archive::getSymbolTableChild() const
```

AST · строки 208–208

```
208 Возвращает SymbolTable
```

<a id="sym-1930900"></a>

## llvm::object::Archive::getSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 209 · function

```
StringRef llvm::object::Archive::getSymbolTable() const
```

AST · строки 209–213

```
212 Возвращает *SymbolTable->getBuffer()
```

<a id="sym-1930901"></a>

## llvm::object::Archive::getNumberOfSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Archive.h, строка 214 · prototype

```
uint32_t llvm::object::Archive::getNumberOfSymbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930902"></a>

## llvm::NewArchiveIterator::NewArchiveIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 32 · prototype

```
llvm::NewArchiveIterator::NewArchiveIterator(object::Archive::child_iterator I,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930903"></a>

## llvm::NewArchiveIterator::NewArchiveIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 33 · prototype

```
llvm::NewArchiveIterator::NewArchiveIterator(StringRef I,StringRef Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930904"></a>

## llvm::NewArchiveIterator::isNewMember

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 34 · prototype

```
bool llvm::NewArchiveIterator::isNewMember() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930905"></a>

## llvm::NewArchiveIterator::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 35 · prototype

```
StringRef llvm::NewArchiveIterator::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930906"></a>

## llvm::NewArchiveIterator::getOld

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 37 · prototype

```
object::Archive::child_iterator llvm::NewArchiveIterator::getOld() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930907"></a>

## llvm::NewArchiveIterator::getNew

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 39 · prototype

```
StringRef llvm::NewArchiveIterator::getNew() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930908"></a>

## llvm::NewArchiveIterator::getFD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 40 · prototype

```
llvm::ErrorOr<int> llvm::NewArchiveIterator::getFD(sys::fs::file_status & NewStatus) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930909"></a>

## llvm::NewArchiveIterator::getStatus

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 41 · prototype

```
const sys::fs::file_status & llvm::NewArchiveIterator::getStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930910"></a>

## llvm::writeArchive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/ArchiveWriter.h, строка 45 · prototype

```
std::pair<StringRef,std::error_code> llvm::writeArchive(StringRef ArcName,std::vector<NewArchiveIterator> & NewMembers,bool WriteSymtab,object::Archive::Kind Kind,bool Deterministic)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930911"></a>

## llvm::object::Binary::Binary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 31 · prototype

```
llvm::object::Binary::Binary()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930912"></a>

## llvm::object::Binary::Binary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 32 · prototype

```
llvm::object::Binary::Binary(const Binary & other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1930913"></a>

## llvm::object::Binary::Binary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 39 · prototype

```
llvm::object::Binary::Binary(unsigned int Type,MemoryBufferRef Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930914"></a>

## llvm::object::Binary::getELFType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 63 · function

```
unsigned int llvm::object::Binary::getELFType(bool isLE,bool is64Bits)
```

AST · строки 63–68

```
64 Если (isLE)
65   Возвращает is64Bits ? ID_ELF64L : ID_ELF32L
66 Иначе
67   Возвращает is64Bits ? ID_ELF64B : ID_ELF32B
```

<a id="sym-1930915"></a>

## llvm::object::Binary::getMachOType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 70 · function

```
unsigned int llvm::object::Binary::getMachOType(bool isLE,bool is64Bits)
```

AST · строки 70–75

```
71 Если (isLE)
72   Возвращает is64Bits ? ID_MachO64L : ID_MachO32L
73 Иначе
74   Возвращает is64Bits ? ID_MachO64B : ID_MachO32B
```

<a id="sym-1930916"></a>

## llvm::object::Binary::~Binary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 78 · prototype

```
llvm::object::Binary::~Binary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930917"></a>

## llvm::object::Binary::getData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 80 · prototype

```
StringRef llvm::object::Binary::getData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930918"></a>

## llvm::object::Binary::getFileName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 81 · prototype

```
StringRef llvm::object::Binary::getFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930919"></a>

## llvm::object::Binary::getMemoryBufferRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 82 · prototype

```
MemoryBufferRef llvm::object::Binary::getMemoryBufferRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930920"></a>

## llvm::object::Binary::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 85 · function

```
unsigned int llvm::object::Binary::getType() const
```

AST · строки 85–85

```
85 Возвращает TypeID
```

<a id="sym-1930921"></a>

## llvm::object::Binary::isObject

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 88 · function

```
bool llvm::object::Binary::isObject() const
```

AST · строки 88–90

```
89 Возвращает TypeID > ID_StartObjects && TypeID < ID_EndObjects
```

<a id="sym-1930922"></a>

## llvm::object::Binary::isSymbolic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 92 · function

```
bool llvm::object::Binary::isSymbolic() const
```

AST · строки 92–94

```
93 Возвращает isIR() || isObject()
```

<a id="sym-1930923"></a>

## llvm::object::Binary::isArchive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 96 · function

```
bool llvm::object::Binary::isArchive() const
```

Результат определяет оператор == для левого операнда TypeID и правого операнда ID_Archive.

AST · строки 96–98

```
97 Возвращает TypeID == ID_Archive
```

<a id="sym-1930924"></a>

## llvm::object::Binary::isMachOUniversalBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 100 · function

```
bool llvm::object::Binary::isMachOUniversalBinary() const
```

Результат определяет оператор == для левого операнда TypeID и правого операнда ID_MachOUniversalBinary.

AST · строки 100–102

```
101 Возвращает TypeID == ID_MachOUniversalBinary
```

<a id="sym-1930925"></a>

## llvm::object::Binary::isELF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 104 · function

```
bool llvm::object::Binary::isELF() const
```

AST · строки 104–106

```
105 Возвращает TypeID >= ID_ELF32L && TypeID <= ID_ELF64B
```

<a id="sym-1930926"></a>

## llvm::object::Binary::isMachO

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 108 · function

```
bool llvm::object::Binary::isMachO() const
```

AST · строки 108–110

```
109 Возвращает TypeID >= ID_MachO32L && TypeID <= ID_MachO64B
```

<a id="sym-1930927"></a>

## llvm::object::Binary::isCOFF

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 112 · function

```
bool llvm::object::Binary::isCOFF() const
```

Результат определяет оператор == для левого операнда TypeID и правого операнда ID_COFF.

AST · строки 112–114

```
113 Возвращает TypeID == ID_COFF
```

<a id="sym-1930928"></a>

## llvm::object::Binary::isIR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 116 · function

```
bool llvm::object::Binary::isIR() const
```

Результат определяет оператор == для левого операнда TypeID и правого операнда ID_IR.

AST · строки 116–118

```
117 Возвращает TypeID == ID_IR
```

<a id="sym-1930929"></a>

## llvm::object::Binary::isLittleEndian

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 120 · function

```
bool llvm::object::Binary::isLittleEndian() const
```

AST · строки 120–123

```
121 Возвращает !(TypeID == ID_ELF32B || TypeID == ID_ELF64B || TypeID == ID_MachO32B || TypeID == ID_MachO64B)
```

<a id="sym-1930930"></a>

## llvm::object::createBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 129 · prototype

```
ErrorOr<std::unique_ptr<Binary>> llvm::object::createBinary(MemoryBufferRef Source,LLVMContext * Context=nullptr)
```

Комментарий исходника

```
@brief Create a Binary from Source, autodetecting the file type.

@param Source The data to create the Binary from.
```

<a id="sym-1930931"></a>

## llvm::object::OwningBinary::OwningBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 137 · prototype

```
llvm::object::OwningBinary::OwningBinary()
```

[Разбор связанной реализации](symbols-1931.md#sym-1930939)

<a id="sym-1930932"></a>

## llvm::object::OwningBinary::OwningBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 138 · prototype

```
llvm::object::OwningBinary::OwningBinary(std::unique_ptr<T> Bin,std::unique_ptr<MemoryBuffer> Buf)
```

[Разбор связанной реализации](symbols-1931.md#sym-1930938)

<a id="sym-1930933"></a>

## llvm::object::OwningBinary::OwningBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 139 · prototype

```
llvm::object::OwningBinary::OwningBinary(OwningBinary<T> && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930934"></a>

## llvm::object::OwningBinary::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 140 · prototype

```
OwningBinary<T> & llvm::object::OwningBinary::operator =(OwningBinary<T> && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930935"></a>

## llvm::object::OwningBinary::takeBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 142 · prototype

```
std::pair<std::unique_ptr<T>,std::unique_ptr<MemoryBuffer>> llvm::object::OwningBinary::takeBinary()
```

[Разбор связанной реализации](symbols-1931.md#sym-1930942)

<a id="sym-1930936"></a>

## llvm::object::OwningBinary::getBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 144 · prototype

```
T * llvm::object::OwningBinary::getBinary()
```

[Разбор связанной реализации](symbols-1931.md#sym-1930943)

<a id="sym-1930937"></a>

## llvm::object::OwningBinary::getBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 145 · prototype

```
const T * llvm::object::OwningBinary::getBinary() const
```

[Разбор связанной реализации](symbols-1931.md#sym-1930944)

<a id="sym-1930938"></a>

## llvm::object::OwningBinary::OwningBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 149 · function

```
llvm::object::OwningBinary::OwningBinary(std::unique_ptr<T> Bin,std::unique_ptr<MemoryBuffer> Buf)
```

AST · строки 149–151

```
151 Инициализирует — : Bin(std::move(Bin)), Buf(std::move(Buf))
151 Пустое тело функции.
```

<a id="sym-1930939"></a>

## llvm::object::OwningBinary::OwningBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 153 · function

```
llvm::object::OwningBinary::OwningBinary()
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1930940"></a>

## llvm::object::OwningBinary::OwningBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 156 · function

```
llvm::object::OwningBinary::OwningBinary(OwningBinary && Other)
```

AST · строки 156–157

```
157 Инициализирует — : Bin(std::move(Other.Bin)), Buf(std::move(Other.Buf))
157 Пустое тело функции.
```

<a id="sym-1930941"></a>

## llvm::object::OwningBinary::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 160 · function

```
OwningBinary<T> & llvm::object::OwningBinary::operator =(OwningBinary && Other)
```

Границы Ctags · строки 160–164

```
161 Записывает в Bin значение std::move(Other.Bin)
162 Записывает в Buf значение std::move(Other.Buf)
163 Возвращает *this
```

<a id="sym-1930942"></a>

## llvm::object::OwningBinary::takeBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 168 · function

```
std::pair<std::unique_ptr<T>,std::unique_ptr<MemoryBuffer>> llvm::object::OwningBinary::takeBinary()
```

AST · строки 168–170

```
169 Возвращает std::make_pair(std::move(Bin), std::move(Buf))
```

<a id="sym-1930943"></a>

## llvm::object::OwningBinary::getBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 172 · function

```
T * llvm::object::OwningBinary::getBinary()
```

Возвращает результат Bin.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает Bin.get()
```

<a id="sym-1930944"></a>

## llvm::object::OwningBinary::getBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 176 · function

```
const T * llvm::object::OwningBinary::getBinary() const
```

Возвращает результат Bin.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–178

```
177 Возвращает Bin.get()
```

<a id="sym-1930945"></a>

## llvm::object::createBinary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/Binary.h, строка 180 · prototype

```
ErrorOr<OwningBinary<Binary>> llvm::object::createBinary(StringRef Path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1930946"></a>

## llvm::object::coff_file_header::isImportLibrary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 71 · function

```
bool llvm::object::coff_file_header::isImportLibrary() const
```

AST · строки 71–71

```
71 Возвращает NumberOfSections == 0xffff
```

<a id="sym-1930947"></a>

## llvm::object::import_lookup_table_entry::isOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 176 · function

```
bool llvm::object::import_lookup_table_entry::isOrdinal() const
```

Результат определяет оператор < для левого операнда Data и правого операнда 0.

AST · строки 176–176

```
176 Возвращает Data < 0
```

<a id="sym-1930948"></a>

## llvm::object::import_lookup_table_entry::getOrdinal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 178 · function

```
uint16_t llvm::object::import_lookup_table_entry::getOrdinal() const
```

AST · строки 178–181

```
179 Вызывает assert(isOrdinal() && "ILT entry is not an ordinal!")
180 Возвращает Data & 0xFFFF
```

<a id="sym-1930949"></a>

## llvm::object::import_lookup_table_entry::getHintNameRVA

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 183 · function

```
uint32_t llvm::object::import_lookup_table_entry::getHintNameRVA() const
```

AST · строки 183–186

```
184 Вызывает assert(!isOrdinal() && "ILT entry is not a Hint/Name RVA!")
185 Возвращает Data & 0xFFFFFFFF
```

<a id="sym-1930950"></a>

## llvm::object::COFFSymbolRef::COFFSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 263 · function

```
llvm::object::COFFSymbolRef::COFFSymbolRef(const coff_symbol16 * CS)
```

AST · строки 263–263

```
263 Инициализирует — : CS16(CS), CS32(nullptr)
263 Пустое тело функции.
```

<a id="sym-1930951"></a>

## llvm::object::COFFSymbolRef::COFFSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 264 · function

```
llvm::object::COFFSymbolRef::COFFSymbolRef(const coff_symbol32 * CS)
```

AST · строки 264–264

```
264 Инициализирует — : CS16(nullptr), CS32(CS)
264 Пустое тело функции.
```

<a id="sym-1930952"></a>

## llvm::object::COFFSymbolRef::COFFSymbolRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 265 · function

```
llvm::object::COFFSymbolRef::COFFSymbolRef()
```

AST · строки 265–265

```
265 Инициализирует — : CS16(nullptr), CS32(nullptr)
265 Пустое тело функции.
```

<a id="sym-1930953"></a>

## llvm::object::COFFSymbolRef::getRawPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 267 · function

```
const void * llvm::object::COFFSymbolRef::getRawPtr() const
```

AST · строки 267–269

```
268 Возвращает CS16 ? static_cast<const void *>(CS16) : CS32
```

<a id="sym-1930954"></a>

## llvm::object::COFFSymbolRef::getGeneric

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 271 · function

```
const coff_symbol_generic * llvm::object::COFFSymbolRef::getGeneric() const
```

AST · строки 271–275

```
272 Если (CS16)
273   Возвращает reinterpret_cast<const coff_symbol_generic *>(CS16)
274 Возвращает reinterpret_cast<const coff_symbol_generic *>(CS32)
```

<a id="sym-1930955"></a>

## llvm::object::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 277 · function

```
bool llvm::object::operator <(COFFSymbolRef A,COFFSymbolRef B)
```

AST · строки 277–279

```
278 Возвращает A.getRawPtr() < B.getRawPtr()
```

<a id="sym-1930956"></a>

## llvm::object::COFFSymbolRef::isBigObj

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 281 · function

```
bool llvm::object::COFFSymbolRef::isBigObj() const
```

AST · строки 281–287

```
282 Если (CS16)
283   Возвращает false
284 Если (CS32)
285   Возвращает true
286 Вызывает llvm_unreachable("COFFSymbolRef points to nothing!")
```

<a id="sym-1930957"></a>

## llvm::object::COFFSymbolRef::getShortName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 289 · function

```
const char * llvm::object::COFFSymbolRef::getShortName() const
```

Выбирает возвращаемое выражение по условию CS16. При истинном условии вычисляется CS16->Name.ShortName, при ложном — CS32->Name.ShortName.

AST · строки 289–291

```
290 Возвращает CS16 ? CS16->Name.ShortName : CS32->Name.ShortName
```

<a id="sym-1930958"></a>

## llvm::object::COFFSymbolRef::getStringTableOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 293 · function

```
const StringTableOffset & llvm::object::COFFSymbolRef::getStringTableOffset() const
```

Границы Ctags · строки 293–296

```
294 Вызывает assert(isSet() && "COFFSymbolRef points to nothing!")
295 Возвращает CS16 ? CS16->Name.Offset : CS32->Name.Offset
```

<a id="sym-1930959"></a>

## llvm::object::COFFSymbolRef::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 298 · function

```
uint32_t llvm::object::COFFSymbolRef::getValue() const
```

Выбирает возвращаемое выражение по условию CS16. При истинном условии вычисляется CS16->Value, при ложном — CS32->Value.

AST · строки 298–298

```
298 Возвращает CS16 ? CS16->Value : CS32->Value
```

<a id="sym-1930960"></a>

## llvm::object::COFFSymbolRef::getSectionNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 300 · function

```
int32_t llvm::object::COFFSymbolRef::getSectionNumber() const
```

AST · строки 300–309

```
301 Вызывает assert(isSet() && "COFFSymbolRef points to nothing!")
302 Если (CS16)
304   Если (CS16->SectionNumber <= COFF::MaxNumberOfSections16)
305     Возвращает CS16->SectionNumber
306   Возвращает static_cast<int16_t>(CS16->SectionNumber)
308 Возвращает static_cast<int32_t>(CS32->SectionNumber)
```

<a id="sym-1930961"></a>

## llvm::object::COFFSymbolRef::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 311 · function

```
uint16_t llvm::object::COFFSymbolRef::getType() const
```

AST · строки 311–314

```
312 Вызывает assert(isSet() && "COFFSymbolRef points to nothing!")
313 Возвращает CS16 ? CS16->Type : CS32->Type
```

<a id="sym-1930962"></a>

## llvm::object::COFFSymbolRef::getStorageClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 316 · function

```
uint8_t llvm::object::COFFSymbolRef::getStorageClass() const
```

AST · строки 316–319

```
317 Вызывает assert(isSet() && "COFFSymbolRef points to nothing!")
318 Возвращает CS16 ? CS16->StorageClass : CS32->StorageClass
```

<a id="sym-1930963"></a>

## llvm::object::COFFSymbolRef::getNumberOfAuxSymbols

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 321 · function

```
uint8_t llvm::object::COFFSymbolRef::getNumberOfAuxSymbols() const
```

AST · строки 321–324

```
322 Вызывает assert(isSet() && "COFFSymbolRef points to nothing!")
323 Возвращает CS16 ? CS16->NumberOfAuxSymbols : CS32->NumberOfAuxSymbols
```

<a id="sym-1930964"></a>

## llvm::object::COFFSymbolRef::getBaseType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 326 · function

```
uint8_t llvm::object::COFFSymbolRef::getBaseType() const
```

AST · строки 326–326

```
326 Возвращает getType() & 0x0F
```

<a id="sym-1930965"></a>

## llvm::object::COFFSymbolRef::getComplexType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 328 · function

```
uint8_t llvm::object::COFFSymbolRef::getComplexType() const
```

AST · строки 328–330

```
329 Возвращает (getType() & 0xF0) >> COFF::SCT_COMPLEX_TYPE_SHIFT
```

<a id="sym-1930966"></a>

## llvm::object::COFFSymbolRef::isAbsolute

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 332 · function

```
bool llvm::object::COFFSymbolRef::isAbsolute() const
```

AST · строки 332–334

```
333 Возвращает getSectionNumber() == -1
```

<a id="sym-1930967"></a>

## llvm::object::COFFSymbolRef::isExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 336 · function

```
bool llvm::object::COFFSymbolRef::isExternal() const
```

AST · строки 336–338

```
337 Возвращает getStorageClass() == COFF::IMAGE_SYM_CLASS_EXTERNAL
```

<a id="sym-1930968"></a>

## llvm::object::COFFSymbolRef::isCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 340 · function

```
bool llvm::object::COFFSymbolRef::isCommon() const
```

AST · строки 340–343

```
341 Возвращает isExternal() && getSectionNumber() == COFF::IMAGE_SYM_UNDEFINED && getValue() != 0
```

<a id="sym-1930969"></a>

## llvm::object::COFFSymbolRef::isUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 345 · function

```
bool llvm::object::COFFSymbolRef::isUndefined() const
```

AST · строки 345–348

```
346 Возвращает isExternal() && getSectionNumber() == COFF::IMAGE_SYM_UNDEFINED && getValue() == 0
```

<a id="sym-1930970"></a>

## llvm::object::COFFSymbolRef::isWeakExternal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 350 · function

```
bool llvm::object::COFFSymbolRef::isWeakExternal() const
```

AST · строки 350–352

```
351 Возвращает getStorageClass() == COFF::IMAGE_SYM_CLASS_WEAK_EXTERNAL
```

<a id="sym-1930971"></a>

## llvm::object::COFFSymbolRef::isFunctionDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 354 · function

```
bool llvm::object::COFFSymbolRef::isFunctionDefinition() const
```

AST · строки 354–358

```
355 Возвращает isExternal() && getBaseType() == COFF::IMAGE_SYM_TYPE_NULL && getComplexType() == COFF::IMAGE_SYM_DTYPE_FUNCTION && !COFF::isReservedSectionNumber(getSectionNumber())
```

<a id="sym-1930972"></a>

## llvm::object::COFFSymbolRef::isFunctionLineInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 360 · function

```
bool llvm::object::COFFSymbolRef::isFunctionLineInfo() const
```

AST · строки 360–362

```
361 Возвращает getStorageClass() == COFF::IMAGE_SYM_CLASS_FUNCTION
```

<a id="sym-1930973"></a>

## llvm::object::COFFSymbolRef::isAnyUndefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 364 · function

```
bool llvm::object::COFFSymbolRef::isAnyUndefined() const
```

AST · строки 364–366

```
365 Возвращает isUndefined() || isWeakExternal()
```

<a id="sym-1930974"></a>

## llvm::object::COFFSymbolRef::isFileRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 368 · function

```
bool llvm::object::COFFSymbolRef::isFileRecord() const
```

AST · строки 368–370

```
369 Возвращает getStorageClass() == COFF::IMAGE_SYM_CLASS_FILE
```

<a id="sym-1930975"></a>

## llvm::object::COFFSymbolRef::isSection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 372 · function

```
bool llvm::object::COFFSymbolRef::isSection() const
```

AST · строки 372–374

```
373 Возвращает getStorageClass() == COFF::IMAGE_SYM_CLASS_SECTION
```

<a id="sym-1930976"></a>

## llvm::object::COFFSymbolRef::isSectionDefinition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 376 · function

```
bool llvm::object::COFFSymbolRef::isSectionDefinition() const
```

AST · строки 376–386

```
379 Объявляет — bool isAppdomainGlobal = getStorageClass() == COFF::IMAGE_SYM_CLASS_EXTERNAL && getSectionNumber() == COFF::IMAGE_SYM_ABSOLUTE;
382 Объявляет — bool isOrdinarySection = getStorageClass() == COFF::IMAGE_SYM_CLASS_STATIC;
383 Если (!getNumberOfAuxSymbols())
384   Возвращает false
385 Возвращает isAppdomainGlobal || isOrdinarySection
```

<a id="sym-1930977"></a>

## llvm::object::COFFSymbolRef::isCLRToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 388 · function

```
bool llvm::object::COFFSymbolRef::isCLRToken() const
```

AST · строки 388–390

```
389 Возвращает getStorageClass() == COFF::IMAGE_SYM_CLASS_CLR_TOKEN
```

<a id="sym-1930978"></a>

## llvm::object::COFFSymbolRef::isSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 393 · function

```
bool llvm::object::COFFSymbolRef::isSet() const
```

AST · строки 393–393

```
393 Возвращает CS16 || CS32
```

<a id="sym-1930979"></a>

## llvm::object::coff_section::hasExtendedRelocations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 413 · function

```
bool llvm::object::coff_section::hasExtendedRelocations() const
```

AST · строки 413–416

```
414 Возвращает (Characteristics & COFF::IMAGE_SCN_LNK_NRELOC_OVFL) && NumberOfRelocations == UINT16_MAX
```

<a id="sym-1930980"></a>

## llvm::object::coff_aux_section_definition::getNumber

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 453 · function

```
int32_t llvm::object::coff_aux_section_definition::getNumber(bool IsBigObj) const
```

AST · строки 453–458

```
454 Объявляет — uint32_t Number = static_cast<uint32_t>(NumberLowPart);
455 Если (IsBigObj)
456   Обновляет Number операцией |= с static_cast<uint32_t>(NumberHighPart) << 16
457 Возвращает static_cast<int32_t>(Number)
```

<a id="sym-1930981"></a>

## llvm::object::coff_import_header::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 476 · function

```
int llvm::object::coff_import_header::getType() const
```

AST · строки 476–476

```
476 Возвращает TypeInfo & 0x3
```

<a id="sym-1930982"></a>

## llvm::object::coff_import_header::getNameType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 477 · function

```
int llvm::object::coff_import_header::getNameType() const
```

AST · строки 477–477

```
477 Возвращает (TypeInfo >> 2) & 0x7
```

<a id="sym-1930983"></a>

## llvm::object::coff_base_reloc_block_entry::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 547 · function

```
int llvm::object::coff_base_reloc_block_entry::getType() const
```

AST · строки 547–547

```
547 Возвращает Data >> 12
```

<a id="sym-1930984"></a>

## llvm::object::coff_base_reloc_block_entry::getOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 548 · function

```
int llvm::object::coff_base_reloc_block_entry::getOffset() const
```

AST · строки 548–548

```
548 Возвращает Data & ((1 << 12) - 1)
```

<a id="sym-1930985"></a>

## llvm::object::COFFObjectFile::getString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 573 · prototype

```
std::error_code llvm::object::COFFObjectFile::getString(uint32_t offset,StringRef & Res) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930986"></a>

## llvm::object::COFFObjectFile::toSymb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 576 · prototype

```
const coff_symbol_type * llvm::object::COFFObjectFile::toSymb(DataRefImpl Symb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930987"></a>

## llvm::object::COFFObjectFile::toSec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 577 · prototype

```
const coff_section * llvm::object::COFFObjectFile::toSec(DataRefImpl Sec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930988"></a>

## llvm::object::COFFObjectFile::toRel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 578 · prototype

```
const coff_relocation * llvm::object::COFFObjectFile::toRel(DataRefImpl Rel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1930989"></a>

## llvm::object::COFFObjectFile::initSymbolTablePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 580 · prototype

```
std::error_code llvm::object::COFFObjectFile::initSymbolTablePtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930990"></a>

## llvm::object::COFFObjectFile::initImportTablePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 581 · prototype

```
std::error_code llvm::object::COFFObjectFile::initImportTablePtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930991"></a>

## llvm::object::COFFObjectFile::initDelayImportTablePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 582 · prototype

```
std::error_code llvm::object::COFFObjectFile::initDelayImportTablePtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930992"></a>

## llvm::object::COFFObjectFile::initExportTablePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 583 · prototype

```
std::error_code llvm::object::COFFObjectFile::initExportTablePtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930993"></a>

## llvm::object::COFFObjectFile::initBaseRelocPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 584 · prototype

```
std::error_code llvm::object::COFFObjectFile::initBaseRelocPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1930994"></a>

## llvm::object::COFFObjectFile::getSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 587 · function

```
uintptr_t llvm::object::COFFObjectFile::getSymbolTable() const
```

AST · строки 587–593

```
588 Если (SymbolTable16)
589   Возвращает reinterpret_cast<uintptr_t>(SymbolTable16)
590 Если (SymbolTable32)
591   Возвращает reinterpret_cast<uintptr_t>(SymbolTable32)
592 Возвращает uintptr_t(0)
```

<a id="sym-1930995"></a>

## llvm::object::COFFObjectFile::getMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 594 · function

```
uint16_t llvm::object::COFFObjectFile::getMachine() const
```

AST · строки 594–600

```
595 Если (COFFHeader)
596   Возвращает COFFHeader->Machine
597 Если (COFFBigObjHeader)
598   Возвращает COFFBigObjHeader->Machine
599 Вызывает llvm_unreachable("no COFF header!")
```

<a id="sym-1930996"></a>

## llvm::object::COFFObjectFile::getSizeOfOptionalHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 601 · function

```
uint16_t llvm::object::COFFObjectFile::getSizeOfOptionalHeader() const
```

AST · строки 601–609

```
602 Если (COFFHeader)
603   Возвращает COFFHeader->isImportLibrary() ? 0 : COFFHeader->SizeOfOptionalHeader
606 Если (COFFBigObjHeader)
607   Возвращает 0
608 Вызывает llvm_unreachable("no COFF header!")
```

<a id="sym-1930997"></a>

## llvm::object::COFFObjectFile::getCharacteristics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 610 · function

```
uint16_t llvm::object::COFFObjectFile::getCharacteristics() const
```

AST · строки 610–618

```
611 Если (COFFHeader)
612   Возвращает COFFHeader->isImportLibrary() ? 0 : COFFHeader->Characteristics
615 Если (COFFBigObjHeader)
616   Возвращает 0
617 Вызывает llvm_unreachable("no COFF header!")
```

<a id="sym-1930998"></a>

## llvm::object::COFFObjectFile::getTimeDateStamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 619 · function

```
uint32_t llvm::object::COFFObjectFile::getTimeDateStamp() const
```

AST · строки 619–625

```
620 Если (COFFHeader)
621   Возвращает COFFHeader->TimeDateStamp
622 Если (COFFBigObjHeader)
623   Возвращает COFFBigObjHeader->TimeDateStamp
624 Вызывает llvm_unreachable("no COFF header!")
```

<a id="sym-1930999"></a>

## llvm::object::COFFObjectFile::getNumberOfSections

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 626 · function

```
uint32_t llvm::object::COFFObjectFile::getNumberOfSections() const
```

AST · строки 626–632

```
627 Если (COFFHeader)
628   Возвращает COFFHeader->isImportLibrary() ? 0 : COFFHeader->NumberOfSections
629 Если (COFFBigObjHeader)
630   Возвращает COFFBigObjHeader->NumberOfSections
631 Вызывает llvm_unreachable("no COFF header!")
```

<a id="sym-1931000"></a>

## llvm::object::COFFObjectFile::getPointerToSymbolTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Object/COFF.h, строка 633 · function

```
uint32_t llvm::object::COFFObjectFile::getPointerToSymbolTable() const
```

AST · строки 633–640

```
634 Если (COFFHeader)
635   Возвращает COFFHeader->isImportLibrary() ? 0 : COFFHeader->PointerToSymbolTable
637 Если (COFFBigObjHeader)
638   Возвращает COFFBigObjHeader->PointerToSymbolTable
639 Вызывает llvm_unreachable("no COFF header!")
```

