# Записи 1229001–1230000

[По модулям](README.md) · [Предыдущий том](symbols-1229.md) · [Следующий том](symbols-1231.md)

<a id="sym-1229001"></a>

## FBitReader::FBitReader

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 29 · prototype

```
FBitReader::FBitReader(const uint8 * Src=nullptr,int64 CountBits=0)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202450)

<a id="sym-1229002"></a>

## FBitReader::~FBitReader

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 30 · prototype

```
FBitReader::~FBitReader()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202451)

<a id="sym-1229003"></a>

## FBitReader::FBitReader

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 32 · prototype

```
FBitReader::FBitReader(const FBitReader &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202452)

<a id="sym-1229004"></a>

## FBitReader::operator =

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 33 · prototype

```
FBitReader & FBitReader::operator =(const FBitReader &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202453)

<a id="sym-1229005"></a>

## FBitReader::FBitReader

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 34 · prototype

```
FBitReader::FBitReader(FBitReader &&)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202454)

<a id="sym-1229006"></a>

## FBitReader::operator =

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 35 · prototype

```
FBitReader & FBitReader::operator =(FBitReader &&)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202455)

<a id="sym-1229007"></a>

## FBitReader::SetData

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 37 · prototype

```
void FBitReader::SetData(FBitReader & Src,int64 CountBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202458)

<a id="sym-1229008"></a>

## FBitReader::SetData

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 38 · prototype

```
void FBitReader::SetData(uint8 * Src,int64 CountBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202456)

<a id="sym-1229009"></a>

## FBitReader::SetData

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 39 · prototype

```
void FBitReader::SetData(TArray<uint8> && Src,int64 CountBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202457)

<a id="sym-1229010"></a>

## FBitReader::ResetData

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 42 · prototype

```
void FBitReader::ResetData(FBitReader & Src,int64 CountBits,int64 CountBitsWithSlack=0)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202459)

Комментарий исходника

```
Equivalent to SetData (reset position, copy from Src into internal buffer), but uses Reset not Empty to avoid a realloc if possible. The internal buffer wiill be able to hold at least the maximum of CountBits and CountBitsWithSlack
```

<a id="sym-1229011"></a>

## FBitReader::SerializeBits

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 46 · function

```
PGO_LINK_DISABLE_WARNINGS void FBitReader::SerializeBits(void * Dest,int64 LengthBits)
```

AST · строки 46–75

```
49 Если ( IsError() || Pos+LengthBits > Num)
51   Если (!IsError())
53     Вызывает SetOverflowed(LengthBits)
56   Вызывает FMemory::Memzero( Dest, (LengthBits+7)>>3 )
57   Завершает вызов без значения
62 Если ( LengthBits == 1 )
64   Записывает в ((uint8*)Dest)[0] значение 0
65   Если ( Buffer[(int32)(Pos>>3)] & Shift(Pos&7) )
66     Обновляет ((uint8*)Dest)[0] операцией |= с 0x01
67   Операция — Pos++
69 Иначе
69   Если (LengthBits != 0)
71     Записывает в ((uint8*)Dest)[((LengthBits+7)>>3) - 1] значение 0
72     Вызывает appBitsCpy((uint8*)Dest, 0, Buffer.GetData(), (int32)Pos, (int32)LengthBits)
73     Обновляет Pos операцией += с LengthBits
```

<a id="sym-1229012"></a>

## FBitReader::SerializeBitsWithOffset

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 78 · prototype

```
PGO_LINK_ENABLE_WARNINGS void FBitReader::SerializeBitsWithOffset(void * Dest,int32 DestBit,int64 LengthBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1229013"></a>

## FBitReader::SerializeInt

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 81 · function

```
void FBitReader::SerializeInt(uint32 & OutValue,uint32 ValueMax)
```

AST · строки 81–108

```
83 Если (!IsError())
86   Объявляет — uint32 Value = 0;
87   Объявляет — int64 LocalPos = Pos;
88   Объявляет — const int64 LocalNum = Num;
90   Цикл — for (uint32 Mask=1; (Value + Mask) < ValueMax && Mask; Mask *= 2, LocalPos++)
92     Если (LocalPos >= LocalNum)
94       Вызывает SetOverflowed(LocalPos - Pos)
95       Выходит из ближайшего цикла или switch — break;
98     Если (Buffer[(int32)(LocalPos >> 3)] & Shift(LocalPos & 7))
100       Обновляет Value операцией |= с Mask
105   Записывает в Pos значение LocalPos
106   Записывает в OutValue значение Value
```

<a id="sym-1229014"></a>

## FBitReader::SerializeIntPacked

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 110 · prototype

```
void FBitReader::SerializeIntPacked(uint32 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202466)

<a id="sym-1229015"></a>

## FBitReader::ReadInt

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 112 · function

```
uint32 FBitReader::ReadInt(uint32 Max)
```

AST · строки 112–119

```
114 Объявляет — uint32 Value = 0;
116 Вызывает SerializeInt(Value, Max)
118 Возвращает Value
```

<a id="sym-1229016"></a>

## FBitReader::ReadBit

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 121 · function

```
uint8 FBitReader::ReadBit()
```

AST · строки 121–141

```
123 Объявляет — uint8 Bit=0;
125 Если ( !IsError() )
127   Объявляет — int64 LocalPos = Pos;
128   Объявляет — const int64 LocalNum = Num;
129   Если (LocalPos >= LocalNum)
131     Вызывает SetOverflowed(1)
134   Иначе
136     Записывает в Bit значение !!(Buffer[(int32)(LocalPos>>3)] & Shift(LocalPos&7))
137     Операция — Pos++
140 Возвращает Bit
```

<a id="sym-1229017"></a>

## FBitReader::Serialize

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 143 · function

```
UE_FORCEINLINE_HINT void FBitReader::Serialize(void * Dest,int64 LengthBytes)
```

Передаёт управление SerializeBits с аргументами  Dest, LengthBytes*8 . Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает SerializeBits( Dest, LengthBytes*8 )
```

<a id="sym-1229018"></a>

## FBitReader::GetData

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 148 · function

```
UE_FORCEINLINE_HINT uint8 * FBitReader::GetData()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Buffer.GetData()
```

<a id="sym-1229019"></a>

## FBitReader::GetData

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 153 · function

```
UE_FORCEINLINE_HINT const uint8 * FBitReader::GetData() const
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает Buffer.GetData()
```

<a id="sym-1229020"></a>

## FBitReader::GetBuffer

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 158 · function

```
UE_FORCEINLINE_HINT const TArray<uint8> & FBitReader::GetBuffer() const
```

Границы Ctags · строки 158–161

```
160 Возвращает Buffer
```

<a id="sym-1229021"></a>

## FBitReader::GetDataPosChecked

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 163 · function

```
uint8 * FBitReader::GetDataPosChecked()
```

AST · строки 163–167

```
165 Вызывает check(Pos % 8 == 0)
166 Возвращает &Buffer[(int32)(Pos >> 3)]
```

<a id="sym-1229022"></a>

## FBitReader::GetBytesLeft

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 169 · function

```
UE_FORCEINLINE_HINT int64 FBitReader::GetBytesLeft() const
```

AST · строки 169–172

```
171 Возвращает ((Num - Pos) + 7) >> 3
```

<a id="sym-1229023"></a>

## FBitReader::GetBitsLeft

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 173 · function

```
UE_FORCEINLINE_HINT int64 FBitReader::GetBitsLeft() const
```

AST · строки 173–176

```
175 Возвращает (Num - Pos)
```

<a id="sym-1229024"></a>

## FBitReader::AtEnd

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 177 · function

```
UE_FORCEINLINE_HINT bool FBitReader::AtEnd()
```

AST · строки 177–180

```
179 Возвращает IsError() || Pos>=Num
```

<a id="sym-1229025"></a>

## FBitReader::GetNumBytes

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 181 · function

```
UE_FORCEINLINE_HINT int64 FBitReader::GetNumBytes() const
```

AST · строки 181–184

```
183 Возвращает (Num+7)>>3
```

<a id="sym-1229026"></a>

## FBitReader::GetNumBits

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 185 · function

```
UE_FORCEINLINE_HINT int64 FBitReader::GetNumBits() const
```

AST · строки 185–188

```
187 Возвращает Num
```

<a id="sym-1229027"></a>

## FBitReader::GetPosBits

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 189 · function

```
UE_FORCEINLINE_HINT int64 FBitReader::GetPosBits() const
```

AST · строки 189–192

```
191 Возвращает Pos
```

<a id="sym-1229028"></a>

## FBitReader::EatByteAlign

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 193 · function

```
void FBitReader::EatByteAlign()
```

AST · строки 193–205

```
195 Объявляет — int64 PrePos = Pos;
198 Записывает в Pos значение (Pos+7) & (~0x07)
200 Если ( Pos > Num )
203   Вызывает SetOverflowed(Pos - PrePos)
```

<a id="sym-1229029"></a>

## FBitReader::Skip

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 206 · function

```
void FBitReader::Skip(int32 BitCount)
```

AST · строки 206–216

```
208 Если (Pos + BitCount > Num)
210   Вызывает SetOverflowed(Pos)
212 Иначе
214   Обновляет Pos операцией += с BitCount
```

<a id="sym-1229030"></a>

## FBitReader::SetOverflowed

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 223 · prototype

```
void FBitReader::SetOverflowed(int64 LengthBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202464)

Комментарий исходника

```
Marks this bit reader as overflowed.

@param LengthBits	The number of bits being read at the time of overflow
```

<a id="sym-1229031"></a>

## FBitReader::SetAtEnd

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 226 · function

```
void FBitReader::SetAtEnd()
```

Выполняет присваивание Pos из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в Pos значение Num
```

<a id="sym-1229032"></a>

## FBitReader::AppendDataFromChecked

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 228 · prototype

```
void FBitReader::AppendDataFromChecked(FBitReader & Src)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202460)

<a id="sym-1229033"></a>

## FBitReader::AppendDataFromChecked

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 229 · prototype

```
void FBitReader::AppendDataFromChecked(uint8 * Src,uint32 NumBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202461)

<a id="sym-1229034"></a>

## FBitReader::AppendTo

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 230 · prototype

```
void FBitReader::AppendTo(TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202462)

<a id="sym-1229035"></a>

## FBitReader::CountMemory

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 233 · prototype

```
void FBitReader::CountMemory(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202463)

Комментарий исходника

```
Counts the in-memory bytes used by this object
```

<a id="sym-1229036"></a>

## FBitReader::SetNetVersionsFromArchive

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 242 · prototype

```
void FBitReader::SetNetVersionsFromArchive(FArchive & Source)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202467)

Комментарий исходника

```
Copies version information used for network compatibility from Source to this archive
```

<a id="sym-1229037"></a>

## FBitReader::Shift

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 246 · function

```
UE_FORCEINLINE_HINT uint8 FBitReader::Shift(uint8 Cnt)
```

AST · строки 246–249

```
248 Возвращает (uint8)(1<<Cnt)
```

<a id="sym-1229038"></a>

## FBitReaderMark::FBitReaderMark

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 261 · function

```
FBitReaderMark::FBitReaderMark()
```

AST · строки 261–263

```
262 Инициализирует — : Pos(0)
263 Пустое тело функции.
```

<a id="sym-1229039"></a>

## FBitReaderMark::FBitReaderMark

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 265 · function

```
FBitReaderMark::FBitReaderMark(FBitReader & Reader)
```

AST · строки 265–267

```
266 Инициализирует — : Pos(Reader.Pos)
267 Пустое тело функции.
```

<a id="sym-1229040"></a>

## FBitReaderMark::GetPos

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 269 · function

```
UE_FORCEINLINE_HINT int64 FBitReaderMark::GetPos() const
```

AST · строки 269–272

```
271 Возвращает Pos
```

<a id="sym-1229041"></a>

## FBitReaderMark::Pop

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 274 · function

```
UE_FORCEINLINE_HINT void FBitReaderMark::Pop(FBitReader & Reader)
```

Выполняет присваивание Reader.Pos из Pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в Reader.Pos значение Pos
```

<a id="sym-1229042"></a>

## FBitReaderMark::Copy

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 279 · prototype

```
void FBitReaderMark::Copy(FBitReader & Reader,TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202468)

<a id="sym-1229043"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 27 · prototype

```
FBitWriter::FBitWriter()
```

Комментарий исходника

```
Default constructor. Zeros everything.
```

<a id="sym-1229044"></a>

## FBitWriter::~FBitWriter

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 28 · prototype

```
FBitWriter::~FBitWriter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202476)

<a id="sym-1229045"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 33 · prototype

```
FBitWriter::FBitWriter(int64 InMaxBits,bool AllowResize=false)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202470)

Комментарий исходника

```
Constructor using known size the buffer needs to be
```

<a id="sym-1229046"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 35 · prototype

```
FBitWriter::FBitWriter(const FBitWriter &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202472)

<a id="sym-1229047"></a>

## FBitWriter::operator =

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 36 · prototype

```
FBitWriter & FBitWriter::operator =(const FBitWriter &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202473)

<a id="sym-1229048"></a>

## FBitWriter::FBitWriter

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 37 · prototype

```
FBitWriter::FBitWriter(FBitWriter &&)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202474)

<a id="sym-1229049"></a>

## FBitWriter::operator =

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 38 · prototype

```
FBitWriter & FBitWriter::operator =(FBitWriter &&)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202475)

<a id="sym-1229050"></a>

## FBitWriter::SerializeBits

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 40 · prototype

```
void FBitWriter::SerializeBits(void * Src,int64 LengthBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202478)

<a id="sym-1229051"></a>

## FBitWriter::SerializeBitsWithOffset

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 42 · prototype

```
void FBitWriter::SerializeBitsWithOffset(void * Src,int32 SourceBit,int64 LengthBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202479)

<a id="sym-1229052"></a>

## FBitWriter::SerializeInt

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 50 · prototype

```
void FBitWriter::SerializeInt(uint32 & Value,uint32 Max)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202481)

Комментарий исходника

```
Serializes a compressed integer - Value must be < Max

@param Value		The value to serialize, must be < Max
@param Max		The maximum allowed value - good to aim for power-of-two
```

<a id="sym-1229053"></a>

## FBitWriter::SerializeIntPacked

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 52 · prototype

```
void FBitWriter::SerializeIntPacked(uint32 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202486)

<a id="sym-1229054"></a>

## FBitWriter::WriteIntWrapped

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 61 · prototype

```
void FBitWriter::WriteIntWrapped(uint32 Value,uint32 ValueMax)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202482)

Комментарий исходника

```
Serializes the specified Value, but does not bounds check against ValueMax;
instead, it will wrap around if the value exceeds ValueMax (this differs from SerializeInt, which clamps)

@param Value		The value to serialize
@param ValueMax	The maximum value to write; wraps Value if it exceeds this
```

<a id="sym-1229055"></a>

## FBitWriter::WriteBit

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 63 · prototype

```
void FBitWriter::WriteBit(uint8 In)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202483)

<a id="sym-1229056"></a>

## FBitWriter::Serialize

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 64 · prototype

```
void FBitWriter::Serialize(void * Src,int64 LengthBytes)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202480)

<a id="sym-1229057"></a>

## FBitWriter::GetData

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 69 · function

```
uint8 * FBitWriter::GetData(void)
```

AST · строки 69–77

```
71 Ветка препроцессора — #if !UE_BUILD_SHIPPING
73   Вызывает check(!IsError())
76 Возвращает Buffer.GetData()
```

<a id="sym-1229058"></a>

## FBitWriter::GetData

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 79 · function

```
const uint8 * FBitWriter::GetData(void) const
```

AST · строки 79–87

```
81 Ветка препроцессора — #if !UE_BUILD_SHIPPING
83   Вызывает check(!IsError())
86 Возвращает Buffer.GetData()
```

<a id="sym-1229059"></a>

## FBitWriter::GetBuffer

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 89 · function

```
const TArray<uint8> * FBitWriter::GetBuffer(void) const
```

AST · строки 89–97

```
91 Ветка препроцессора — #if !UE_BUILD_SHIPPING
93   Вызывает check(!IsError())
96 Возвращает &Buffer
```

<a id="sym-1229060"></a>

## FBitWriter::SetNumBits

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 104 · function

```
void FBitWriter::SetNumBits(int64 NumBits)
```

AST · строки 104–108

```
106 Вызывает check(NumBits <= Max)
107 Записывает в Num значение NumBits
```

<a id="sym-1229061"></a>

## FBitWriter::GetNumBytes

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 113 · function

```
UE_FORCEINLINE_HINT int64 FBitWriter::GetNumBytes(void) const
```

AST · строки 113–116

```
115 Возвращает (Num+7)>>3
```

<a id="sym-1229062"></a>

## FBitWriter::GetNumBits

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 121 · function

```
UE_FORCEINLINE_HINT int64 FBitWriter::GetNumBits(void) const
```

AST · строки 121–124

```
123 Возвращает Num
```

<a id="sym-1229063"></a>

## FBitWriter::GetMaxBits

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 129 · function

```
UE_FORCEINLINE_HINT int64 FBitWriter::GetMaxBits(void) const
```

AST · строки 129–132

```
131 Возвращает Max
```

<a id="sym-1229064"></a>

## FBitWriter::SetOverflowed

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 139 · prototype

```
void FBitWriter::SetOverflowed(int32 LengthBits)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202484)

Комментарий исходника

```
Marks this bit writer as overflowed.

@param LengthBits	The number of bits being written at the time of overflow
```

<a id="sym-1229065"></a>

## FBitWriter::SetAllowOverflow

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 144 · function

```
UE_FORCEINLINE_HINT void FBitWriter::SetAllowOverflow(bool bInAllow)
```

Выполняет присваивание bAllowOverflow из bInAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в bAllowOverflow значение bInAllow
```

<a id="sym-1229066"></a>

## FBitWriter::AllowAppend

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 149 · function

```
bool FBitWriter::AllowAppend(int64 LengthBits)
```

AST · строки 149–174

```
153 Если (Num+LengthBits > Max)
155   Если (bAllowResize)
162     Записывает в Max значение FMath::Max<int64>(Max<<1,Num+LengthBits)
163     Объявляет — int64 ByteMax = (Max+7)>>3;
164     Вызывает Buffer.AddZeroed((int32)(ByteMax - Buffer.Num()))
165     Вызывает check((Max+7)>>3== Buffer.Num())
166     Возвращает true
168   Иначе
170     Возвращает false
173 Возвращает true
```

<a id="sym-1229067"></a>

## FBitWriter::SetAllowResize

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 176 · function

```
UE_FORCEINLINE_HINT void FBitWriter::SetAllowResize(bool NewResize)
```

Выполняет присваивание bAllowResize из NewResize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в bAllowResize значение NewResize
```

<a id="sym-1229068"></a>

## FBitWriter::Reset

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 184 · prototype

```
void FBitWriter::Reset()
```

Комментарий исходника

```
Resets the bit writer back to its initial state
```

<a id="sym-1229069"></a>

## FBitWriter::WriteAlign

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 186 · function

```
UE_FORCEINLINE_HINT void FBitWriter::WriteAlign()
```

AST · строки 186–189

```
188 Записывает в Num значение ( Num + 7 ) & ( ~0x07 )
```

<a id="sym-1229070"></a>

## FBitWriter::CountMemory

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 192 · prototype

```
void FBitWriter::CountMemory(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202485)

Комментарий исходника

```
Counts the in-memory bytes used by this object
```

<a id="sym-1229071"></a>

## FBitWriterMark::FBitWriterMark

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 212 · function

```
FBitWriterMark::FBitWriterMark()
```

AST · строки 212–215

```
213 Инициализирует — : Overflowed(false) , Num(0)
215 Пустое тело функции.
```

<a id="sym-1229072"></a>

## FBitWriterMark::FBitWriterMark

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 217 · function

```
FBitWriterMark::FBitWriterMark(FBitWriter & Writer)
```

Передаёт управление Init с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Init(Writer)
```

<a id="sym-1229073"></a>

## FBitWriterMark::GetNumBits

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 222 · function

```
UE_FORCEINLINE_HINT int64 FBitWriterMark::GetNumBits() const
```

AST · строки 222–225

```
224 Возвращает Num
```

<a id="sym-1229074"></a>

## FBitWriterMark::Init

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 227 · function

```
void FBitWriterMark::Init(FBitWriter & Writer)
```

AST · строки 227–231

```
229 Записывает в Num значение Writer.Num
230 Записывает в Overflowed значение Writer.IsError()
```

<a id="sym-1229075"></a>

## FBitWriterMark::Reset

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 233 · function

```
void FBitWriterMark::Reset()
```

AST · строки 233–237

```
235 Записывает в Overflowed значение false
236 Записывает в Num значение 0
```

<a id="sym-1229076"></a>

## FBitWriterMark::Pop

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 239 · prototype

```
void FBitWriterMark::Pop(FBitWriter & Writer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202487)

<a id="sym-1229077"></a>

## FBitWriterMark::Copy

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 240 · prototype

```
void FBitWriterMark::Copy(FBitWriter & Writer,TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202488)

<a id="sym-1229078"></a>

## FBitWriterMark::PopWithoutClear

Source/Runtime/Core/Public/Serialization/BitWriter.h, строка 243 · function

```
UE_FORCEINLINE_HINT void FBitWriterMark::PopWithoutClear(FBitWriter & Writer)
```

Выполняет присваивание Writer.Num из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в Writer.Num значение Num
```

<a id="sym-1229079"></a>

## TBufferArchive::TBufferArchive

Source/Runtime/Core/Public/Serialization/BufferArchive.h, строка 22 · function

```
TBufferArchive::TBufferArchive(bool bIsPersistent=false,const FName InArchiveName=NAME_None)
```

AST · строки 22–24

```
23 Инициализирует — : TMemoryWriter<IndexSize>( *static_cast<ArrayType*>(this), bIsPersistent, false, InArchiveName )
24 Пустое тело функции.
```

<a id="sym-1229080"></a>

## TBufferArchive::GetArchiveName

Source/Runtime/Core/Public/Serialization/BufferArchive.h, строка 31 · function

```
FString TBufferArchive::GetArchiveName() const
```

AST · строки 31–41

```
33 Если (IndexSize == 64)
35   Возвращает TEXT("FBufferArchive64 ") + this->ArchiveName.ToString()
37 Иначе
39   Возвращает TEXT("FBufferArchive ") + this->ArchiveName.ToString()
```

<a id="sym-1229081"></a>

## FBufferReaderBase::FBufferReaderBase

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 27 · function

```
FBufferReaderBase::FBufferReaderBase(void * Data,int64 Size,bool bInFreeOnClose,bool bIsPersistent=false)
```

AST · строки 27–35

```
28 Инициализирует — : ReaderData(Data) , ReaderPos(0) , ReaderSize(Size) , bFreeOnClose(bInFreeOnClose)
33 Вызывает this->SetIsLoading(true)
34 Вызывает this->SetIsPersistent(bIsPersistent)
```

<a id="sym-1229082"></a>

## FBufferReaderBase::~FBufferReaderBase

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 38 · prototype

```
FBufferReaderBase::~FBufferReaderBase()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229090)

Комментарий исходника

```
Abstract to force implementors to call Close() themselves, since it's a virtual function.
```

<a id="sym-1229083"></a>

## FBufferReaderBase::Close

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 40 · function

```
bool FBufferReaderBase::Close()
```

AST · строки 40–48

```
42 Если (bFreeOnClose)
44   Вызывает FMemory::Free(ReaderData)
45   Записывает в ReaderData значение nullptr
47 Возвращает !IsError()
```

<a id="sym-1229084"></a>

## FBufferReaderBase::Serialize

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 49 · function

```
void FBufferReaderBase::Serialize(void * Data,int64 Num)
```

AST · строки 49–55

```
51 Вызывает check(ReaderPos >= 0)
52 Вызывает check(ReaderPos + Num <= ReaderSize)
53 Вызывает FMemory::Memcpy(Data, (uint8*)ReaderData + ReaderPos, Num)
54 Обновляет ReaderPos операцией += с Num
```

<a id="sym-1229085"></a>

## FBufferReaderBase::Tell

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 56 · function

```
int64 FBufferReaderBase::Tell()
```

AST · строки 56–59

```
58 Возвращает ReaderPos
```

<a id="sym-1229086"></a>

## FBufferReaderBase::TotalSize

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 60 · function

```
int64 FBufferReaderBase::TotalSize()
```

AST · строки 60–63

```
62 Возвращает ReaderSize
```

<a id="sym-1229087"></a>

## FBufferReaderBase::Seek

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 64 · function

```
void FBufferReaderBase::Seek(int64 InPos)
```

AST · строки 64–69

```
66 Вызывает check(InPos >= 0)
67 Вызывает check(InPos <= ReaderSize)
68 Записывает в ReaderPos значение InPos
```

<a id="sym-1229088"></a>

## FBufferReaderBase::AtEnd

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 70 · function

```
bool FBufferReaderBase::AtEnd()
```

Результат определяет оператор >= для левого операнда ReaderPos и правого операнда ReaderSize.

AST · строки 70–73

```
72 Возвращает ReaderPos >= ReaderSize
```

<a id="sym-1229089"></a>

## FBufferReaderBase::GetArchiveName

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 80 · function

```
FString FBufferReaderBase::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FBufferReaderBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает TEXT("FBufferReaderBase")
```

<a id="sym-1229090"></a>

## FBufferReaderBase::~FBufferReaderBase

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 88 · function

```
FBufferReaderBase::~FBufferReaderBase()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1229091"></a>

## FBufferReader::FBufferReader

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 108 · function

```
FBufferReader::FBufferReader(void * Data,int64 Size,bool bInFreeOnClose,bool bIsPersistent=false)
```

AST · строки 108–111

```
109 Инициализирует — : FBufferReaderBase(Data, Size, bInFreeOnClose, bIsPersistent)
110 Пустое тело функции.
```

<a id="sym-1229092"></a>

## FBufferReader::~FBufferReader

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 113 · function

```
FBufferReader::~FBufferReader()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Close()
```

<a id="sym-1229093"></a>

## FBufferReader::GetArchiveName

Source/Runtime/Core/Public/Serialization/BufferReader.h, строка 118 · function

```
FString FBufferReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FBufferReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает TEXT("FBufferReader")
```

<a id="sym-1229094"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EBufferWriterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1229095"></a>

## FBufferWriter::FBufferWriter

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 38 · function

```
FBufferWriter::FBufferWriter(void * Data,int64 Size,EBufferWriterFlags InFlags=EBufferWriterFlags::None)
```

AST · строки 38–46

```
39 Инициализирует — : WriterData(Data) , WriterPos(0) , WriterSize(Size) , bFreeOnClose((InFlags & EBufferWriterFlags::TakeOwnership) != EBufferWriterFlags::None) , bAllowResize((InFlags & EBufferWriterFlags::AllowResize) != EBufferWriterFlags::None)
45 Вызывает this->SetIsSaving(true)
```

<a id="sym-1229096"></a>

## FBufferWriter::~FBufferWriter

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 48 · function

```
FBufferWriter::~FBufferWriter()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Close()
```

<a id="sym-1229097"></a>

## FBufferWriter::Close

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 52 · function

```
bool FBufferWriter::Close()
```

AST · строки 52–60

```
54 Если (bFreeOnClose)
56   Вызывает FMemory::Free(WriterData)
57   Записывает в WriterData значение nullptr
59 Возвращает !IsError()
```

<a id="sym-1229098"></a>

## FBufferWriter::Serialize

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 61 · function

```
void FBufferWriter::Serialize(void * Data,int64 Num)
```

AST · строки 61–87

```
63 Объявляет — const int64 NumBytesToAdd = WriterPos + Num - WriterSize;
64 Если (NumBytesToAdd > 0)
66   Если (bAllowResize)
68     Объявляет — const int64 NewArrayCount = WriterSize + NumBytesToAdd;
69     Если (NewArrayCount >= MAX_int32)
71       Вызывает UE_LOGF(LogSerialization, Fatal, "FBufferWriter does not support data larger than 2GB. Archive name: %ls.", *GetArchiveName())
74     Записывает в WriterData значение FMemory::Realloc(WriterData, NewArrayCount)
75     Записывает в WriterSize значение NewArrayCount
77   Иначе
79     Вызывает UE_LOGF(LogSerialization, Fatal, "FBufferWriter overflowed. Archive name: %ls.", *GetArchiveName())
83 Вызывает check(WriterPos >= 0)
84 Вызывает check((WriterPos + Num) <= WriterSize)
85 Вызывает FMemory::Memcpy((uint8*)WriterData + WriterPos, Data, Num)
86 Обновляет WriterPos операцией += с Num
```

<a id="sym-1229099"></a>

## FBufferWriter::Tell

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 88 · function

```
int64 FBufferWriter::Tell()
```

AST · строки 88–91

```
90 Возвращает WriterPos
```

<a id="sym-1229100"></a>

## FBufferWriter::TotalSize

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 92 · function

```
int64 FBufferWriter::TotalSize()
```

AST · строки 92–95

```
94 Возвращает WriterSize
```

<a id="sym-1229101"></a>

## FBufferWriter::Seek

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 96 · function

```
void FBufferWriter::Seek(int64 InPos)
```

AST · строки 96–101

```
98 Вызывает check(InPos >= 0)
99 Вызывает check(InPos <= WriterSize)
100 Записывает в WriterPos значение InPos
```

<a id="sym-1229102"></a>

## FBufferWriter::AtEnd

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 102 · function

```
bool FBufferWriter::AtEnd()
```

Результат определяет оператор >= для левого операнда WriterPos и правого операнда WriterSize.

AST · строки 102–105

```
104 Возвращает WriterPos >= WriterSize
```

<a id="sym-1229103"></a>

## FBufferWriter::SerializeUninitialized

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 107 · function

```
Type * FBufferWriter::SerializeUninitialized()
```

AST · строки 107–114

```
109 Вызывает check(WriterPos >= 0)
110 Вызывает check((WriterPos + (int64)sizeof(Type)) <= WriterSize)
111 Объявляет — Type* Data = reinterpret_cast<Type*>((uint8*)WriterData + WriterPos);
112 Обновляет WriterPos операцией += с sizeof(Type)
113 Возвращает Data
```

<a id="sym-1229104"></a>

## FBufferWriter::GetArchiveName

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 121 · function

```
FString FBufferWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FBufferWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает TEXT("FBufferWriter")
```

<a id="sym-1229105"></a>

## FBufferWriter::GetWriterData

Source/Runtime/Core/Public/Serialization/BufferWriter.h, строка 123 · function

```
void * FBufferWriter::GetWriterData()
```

AST · строки 123–126

```
125 Возвращает WriterData
```

<a id="sym-1229106"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 235 · prototype

```
ENUM_CLASS_FLAGS(ECbFieldType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1229107"></a>

## FCbFieldType::StaticAssertTypeConstants

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 263 · prototype

```
void FCbFieldType::StaticAssertTypeConstants()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202489)

<a id="sym-1229108"></a>

## FCbFieldType::GetType

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 267 · function

```
ECbFieldType FCbFieldType::GetType(ECbFieldType Type)
```

AST · строки 267–267

```
267 Возвращает Type & TypeMask
```

<a id="sym-1229109"></a>

## FCbFieldType::GetSerializedType

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 269 · function

```
ECbFieldType FCbFieldType::GetSerializedType(ECbFieldType Type)
```

AST · строки 269–269

```
269 Возвращает Type & SerializedTypeMask
```

<a id="sym-1229110"></a>

## FCbFieldType::HasFieldType

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 271 · function

```
bool FCbFieldType::HasFieldType(ECbFieldType Type)
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ECbFieldType::HasFieldType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает EnumHasAnyFlags(Type, ECbFieldType::HasFieldType)
```

<a id="sym-1229111"></a>

## FCbFieldType::HasFieldName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 272 · function

```
bool FCbFieldType::HasFieldName(ECbFieldType Type)
```

Возвращает результат EnumHasAnyFlags с аргументами Type, ECbFieldType::HasFieldName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает EnumHasAnyFlags(Type, ECbFieldType::HasFieldName)
```

<a id="sym-1229112"></a>

## FCbFieldType::IsNone

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 274 · function

```
bool FCbFieldType::IsNone(ECbFieldType Type)
```

AST · строки 274–274

```
274 Возвращает GetType(Type) == ECbFieldType::None
```

<a id="sym-1229113"></a>

## FCbFieldType::IsNull

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 275 · function

```
bool FCbFieldType::IsNull(ECbFieldType Type)
```

AST · строки 275–275

```
275 Возвращает GetType(Type) == ECbFieldType::Null
```

<a id="sym-1229114"></a>

## FCbFieldType::IsObject

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 277 · function

```
bool FCbFieldType::IsObject(ECbFieldType Type)
```

AST · строки 277–277

```
277 Возвращает (Type & ObjectMask) == ObjectBase
```

<a id="sym-1229115"></a>

## FCbFieldType::IsArray

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 278 · function

```
bool FCbFieldType::IsArray(ECbFieldType Type)
```

AST · строки 278–278

```
278 Возвращает (Type & ArrayMask) == ArrayBase
```

<a id="sym-1229116"></a>

## FCbFieldType::IsBinary

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 280 · function

```
bool FCbFieldType::IsBinary(ECbFieldType Type)
```

AST · строки 280–280

```
280 Возвращает GetType(Type) == ECbFieldType::Binary
```

<a id="sym-1229117"></a>

## FCbFieldType::IsString

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 281 · function

```
bool FCbFieldType::IsString(ECbFieldType Type)
```

AST · строки 281–281

```
281 Возвращает GetType(Type) == ECbFieldType::String
```

<a id="sym-1229118"></a>

## FCbFieldType::IsInteger

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 283 · function

```
bool FCbFieldType::IsInteger(ECbFieldType Type)
```

AST · строки 283–283

```
283 Возвращает (Type & IntegerMask) == IntegerBase
```

<a id="sym-1229119"></a>

## FCbFieldType::IsFloat

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 285 · function

```
bool FCbFieldType::IsFloat(ECbFieldType Type)
```

AST · строки 285–285

```
285 Возвращает (Type & FloatMask) == FloatBase
```

<a id="sym-1229120"></a>

## FCbFieldType::IsBool

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 286 · function

```
bool FCbFieldType::IsBool(ECbFieldType Type)
```

AST · строки 286–286

```
286 Возвращает (Type & BoolMask) == BoolBase
```

<a id="sym-1229121"></a>

## FCbFieldType::IsObjectAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 288 · function

```
bool FCbFieldType::IsObjectAttachment(ECbFieldType Type)
```

AST · строки 288–288

```
288 Возвращает GetType(Type) == ECbFieldType::ObjectAttachment
```

<a id="sym-1229122"></a>

## FCbFieldType::IsBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 289 · function

```
bool FCbFieldType::IsBinaryAttachment(ECbFieldType Type)
```

AST · строки 289–289

```
289 Возвращает GetType(Type) == ECbFieldType::BinaryAttachment
```

<a id="sym-1229123"></a>

## FCbFieldType::IsAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 290 · function

```
bool FCbFieldType::IsAttachment(ECbFieldType Type)
```

AST · строки 290–290

```
290 Возвращает (Type & AttachmentMask) == AttachmentBase
```

<a id="sym-1229124"></a>

## FCbFieldType::IsHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 292 · function

```
bool FCbFieldType::IsHash(ECbFieldType Type)
```

AST · строки 292–292

```
292 Возвращает GetType(Type) == ECbFieldType::Hash || IsAttachment(Type)
```

<a id="sym-1229125"></a>

## FCbFieldType::IsUuid

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 293 · function

```
bool FCbFieldType::IsUuid(ECbFieldType Type)
```

AST · строки 293–293

```
293 Возвращает GetType(Type) == ECbFieldType::Uuid
```

<a id="sym-1229126"></a>

## FCbFieldType::IsDateTime

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 295 · function

```
bool FCbFieldType::IsDateTime(ECbFieldType Type)
```

AST · строки 295–295

```
295 Возвращает GetType(Type) == ECbFieldType::DateTime
```

<a id="sym-1229127"></a>

## FCbFieldType::IsTimeSpan

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 296 · function

```
bool FCbFieldType::IsTimeSpan(ECbFieldType Type)
```

AST · строки 296–296

```
296 Возвращает GetType(Type) == ECbFieldType::TimeSpan
```

<a id="sym-1229128"></a>

## FCbFieldType::IsObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 298 · function

```
bool FCbFieldType::IsObjectId(ECbFieldType Type)
```

AST · строки 298–298

```
298 Возвращает GetType(Type) == ECbFieldType::ObjectId
```

<a id="sym-1229129"></a>

## FCbFieldType::IsCustomById

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 300 · function

```
bool FCbFieldType::IsCustomById(ECbFieldType Type)
```

AST · строки 300–300

```
300 Возвращает GetType(Type) == ECbFieldType::CustomById
```

<a id="sym-1229130"></a>

## FCbFieldType::IsCustomByName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 301 · function

```
bool FCbFieldType::IsCustomByName(ECbFieldType Type)
```

AST · строки 301–301

```
301 Возвращает GetType(Type) == ECbFieldType::CustomByName
```

<a id="sym-1229131"></a>

## FCbFieldType::HasFields

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 303 · function

```
bool FCbFieldType::HasFields(ECbFieldType Type)
```

AST · строки 303–306

```
305 Возвращает GetType(Type) >= ECbFieldType::Object && GetType(Type) <= ECbFieldType::UniformArray
```

<a id="sym-1229132"></a>

## FCbFieldType::HasUniformFields

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 308 · function

```
bool FCbFieldType::HasUniformFields(ECbFieldType Type)
```

AST · строки 308–311

```
310 Возвращает GetType(Type) == ECbFieldType::UniformObject || GetType(Type) == ECbFieldType::UniformArray
```

<a id="sym-1229133"></a>

## FCbFieldType::MayContainAttachments

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 314 · function

```
bool FCbFieldType::MayContainAttachments(ECbFieldType Type)
```

AST · строки 314–318

```
317 Возвращает !!IsObject(Type) | !!IsArray(Type) | !!IsAttachment(Type)
```

<a id="sym-1229134"></a>

## TCbFieldIterator::TCbFieldIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 346 · prototype

```
TCbFieldIterator::TCbFieldIterator()
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229135"></a>

## TCbFieldIterator::operator ++

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 348 · prototype

```
TCbFieldIterator & TCbFieldIterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-1229136"></a>

## TCbFieldIterator::operator ++

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 350 · function

```
TCbFieldIterator TCbFieldIterator::operator ++(int)
```

AST · строки 350–355

```
352 Объявляет — TCbFieldIterator It(*this);
353 Операция — ++*this
354 Возвращает It
```

<a id="sym-1229137"></a>

## TCbFieldIterator::operator *

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 357 · function

```
FieldType & TCbFieldIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 357–357

```
357 Возвращает *this
```

<a id="sym-1229138"></a>

## TCbFieldIterator::operator ->

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 358 · function

```
FieldType * TCbFieldIterator::operator ->()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 358–358

```
358 Возвращает this
```

<a id="sym-1229139"></a>

## TCbFieldIterator::Reset

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 361 · function

```
void TCbFieldIterator::Reset()
```

AST · строки 361–361

```
361 Записывает в *this значение TCbFieldIterator()
```

<a id="sym-1229140"></a>

## TCbFieldIterator::GetRangeSize

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 364 · prototype

```
uint64 TCbFieldIterator::GetRangeSize() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202551)

Комментарий исходника

```
Returns the size of the fields in the range in bytes.
```

<a id="sym-1229141"></a>

## TCbFieldIterator::GetRangeHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 367 · prototype

```
FIoHash TCbFieldIterator::GetRangeHash() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202552)

Комментарий исходника

```
Calculate the hash of every field in the range.
```

<a id="sym-1229142"></a>

## TCbFieldIterator::AppendRangeHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 369 · prototype

```
void TCbFieldIterator::AppendRangeHash(FIoHashBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202553)

Комментарий исходника

```
Append the hash of every field in the range.
```

<a id="sym-1229143"></a>

## TCbFieldIterator::Equals

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 374 · function

```
bool TCbFieldIterator::Equals(const TCbFieldIterator<OtherFieldType> & Other) const
```

AST · строки 374–377

```
376 Возвращает FieldType::GetValueData() == Other.OtherFieldType::GetValueData() && FieldsEnd == Other.FieldsEnd
```

<a id="sym-1229144"></a>

## TCbFieldIterator::operator ==

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 380 · function

```
bool TCbFieldIterator::operator ==(const TCbFieldIterator<OtherFieldType> & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает Equals(Other)
```

<a id="sym-1229145"></a>

## TCbFieldIterator::operator !=

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 386 · function

```
bool TCbFieldIterator::operator !=(const TCbFieldIterator<OtherFieldType> & Other) const
```

AST · строки 386–389

```
388 Возвращает !Equals(Other)
```

<a id="sym-1229146"></a>

## TCbFieldIterator::operator ==

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 391 · function

```
bool TCbFieldIterator::operator ==(const FCbIteratorSentinel &) const
```

AST · строки 391–391

```
391 Возвращает !FieldType::HasValue()
```

<a id="sym-1229147"></a>

## TCbFieldIterator::operator !=

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 392 · function

```
bool TCbFieldIterator::operator !=(const FCbIteratorSentinel &) const
```

Возвращает результат FieldType::HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает FieldType::HasValue()
```

<a id="sym-1229148"></a>

## TCbFieldIterator::CopyRangeTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 395 · prototype

```
void TCbFieldIterator::CopyRangeTo(FMutableMemoryView Buffer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202554)

Комментарий исходника

```
Copy the field range into a buffer of exactly GetRangeSize() bytes.
```

<a id="sym-1229149"></a>

## TCbFieldIterator::CopyRangeTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 398 · prototype

```
void TCbFieldIterator::CopyRangeTo(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202555)

Комментарий исходника

```
Copy the field range into an archive, as if calling CopyTo on every field.
```

<a id="sym-1229150"></a>

## TCbFieldIterator::IterateRangeAttachments

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 401 · prototype

```
void TCbFieldIterator::IterateRangeAttachments(FCbFieldVisitor Visitor) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202556)

Комментарий исходника

```
Invoke the visitor for every attachment in the field range.
```

<a id="sym-1229151"></a>

## TCbFieldIterator::TryGetRangeView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 409 · function

```
bool TCbFieldIterator::TryGetRangeView(FMemoryView & OutView) const
```

AST · строки 409–418

```
411 Объявляет — FMemoryView View;
412 Если (FieldType::TryGetView(View))
414   Записывает в OutView значение MakeMemoryView(View.GetData(), FieldsEnd)
415   Возвращает true
417 Возвращает false
```

<a id="sym-1229152"></a>

## TCbFieldIterator::begin

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 421 · function

```
TCbFieldIterator TCbFieldIterator::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 421–421

```
421 Возвращает *this
```

<a id="sym-1229153"></a>

## TCbFieldIterator::end

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 422 · function

```
FCbIteratorSentinel TCbFieldIterator::end() const
```

Возвращает результат FCbIteratorSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает FCbIteratorSentinel()
```

<a id="sym-1229154"></a>

## TCbFieldIterator::TCbFieldIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 426 · function

```
TCbFieldIterator::TCbFieldIterator(FieldType InField)
```

AST · строки 426–430

```
427 Инициализирует — : FieldType(MoveTemp(InField)) , FieldsEnd(FieldType::GetValueEnd())
429 Пустое тело функции.
```

<a id="sym-1229155"></a>

## TCbFieldIterator::TCbFieldIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 438 · function

```
TCbFieldIterator::TCbFieldIterator(FieldType && InField,const void * InFieldsEnd)
```

AST · строки 438–442

```
439 Инициализирует — : FieldType(MoveTemp(InField)) , FieldsEnd(InFieldsEnd)
441 Пустое тело функции.
```

<a id="sym-1229156"></a>

## TCbFieldIterator::GetFieldsEnd

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 446 · function

```
const void * TCbFieldIterator::GetFieldsEnd(const TCbFieldIterator<OtherFieldType> & It)
```

AST · строки 446–449

```
448 Возвращает It.FieldsEnd
```

<a id="sym-1229157"></a>

## FCbObjectId::FCbObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 485 · prototype

```
FCbObjectId::FCbObjectId()
```

Явное объявление · строки 485–485

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229158"></a>

## FCbObjectId::FCbObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 488 · prototype

```
FCbObjectId::FCbObjectId(const ByteArray & ObjectId)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229169)

Комментарий исходника

```
Construct an ObjectId from an array of 12 bytes.
```

<a id="sym-1229159"></a>

## FCbObjectId::FCbObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 491 · prototype

```
FCbObjectId::FCbObjectId(FMemoryView ObjectId)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202490)

Комментарий исходника

```
Construct an ObjectId from a view of 12 bytes.
```

<a id="sym-1229160"></a>

## FCbObjectId::GetBytes

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 494 · function

```
const ByteArray & FCbObjectId::GetBytes() const
```

Границы Ctags · строки 494–494

```
494 Возвращает Bytes
```

<a id="sym-1229161"></a>

## FCbObjectId::operator const ByteArray&

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 495 · function

```
FCbObjectId::operator const ByteArray&() const
```

Границы Ctags · строки 495–495

```
495 Возвращает Bytes
```

<a id="sym-1229162"></a>

## FCbObjectId::GetView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 498 · function

```
FMemoryView FCbObjectId::GetView() const
```

Возвращает результат MakeMemoryView с аргументами Bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает MakeMemoryView(Bytes)
```

<a id="sym-1229163"></a>

## FCbObjectId::NewObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 500 · prototype

```
FCbObjectId FCbObjectId::NewObjectId()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202491)

<a id="sym-1229164"></a>

## FCbObjectId::operator ==

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 502 · function

```
bool FCbObjectId::operator ==(const FCbObjectId & B) const
```

AST · строки 502–505

```
504 Возвращает FMemory::Memcmp(this, &B, sizeof(FCbObjectId)) == 0
```

<a id="sym-1229165"></a>

## FCbObjectId::operator !=

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 507 · function

```
bool FCbObjectId::operator !=(const FCbObjectId & B) const
```

AST · строки 507–510

```
509 Возвращает FMemory::Memcmp(this, &B, sizeof(FCbObjectId)) != 0
```

<a id="sym-1229166"></a>

## FCbObjectId::operator <

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 512 · function

```
bool FCbObjectId::operator <(const FCbObjectId & B) const
```

AST · строки 512–515

```
514 Возвращает FMemory::Memcmp(this, &B, sizeof(FCbObjectId)) <= 0
```

<a id="sym-1229167"></a>

## GetTypeHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 517 · function

```
uint32 GetTypeHash(const FCbObjectId & Id)
```

AST · строки 517–520

```
519 Возвращает *reinterpret_cast<const uint32*>(&Id)
```

<a id="sym-1229168"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 524 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FCbObjectId & Id)
```

Границы Ctags · строки 524–528

```
526 Вызывает UE::String::BytesToHexLower(Id.GetBytes(), Builder)
527 Возвращает Builder
```

<a id="sym-1229169"></a>

## FCbObjectId::FCbObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 534 · function

```
FCbObjectId::FCbObjectId(const ByteArray & ObjectId)
```

AST · строки 534–537

```
536 Вызывает FMemory::Memcpy(Bytes, ObjectId, sizeof(ByteArray))
```

<a id="sym-1229170"></a>

## ToGuid

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 539 · prototype

```
FGuid ToGuid(const FCbObjectId & Id)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202492)

<a id="sym-1229171"></a>

## FromGuid

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 540 · prototype

```
FCbObjectId FromGuid(const FGuid & Id)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202493)

<a id="sym-1229172"></a>

## UE::CompactBinary::Private::MakeIntegerParams

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 578 · function

```
FIntegerParams UE::CompactBinary::Private::MakeIntegerParams()
```

AST · строки 578–584

```
580 Объявляет — FIntegerParams Params;
581 Записывает в Params.IsSigned значение IntType(-1) < IntType(0)
582 Записывает в Params.MagnitudeBits значение 8 * sizeof(IntType) - Params.IsSigned
583 Возвращает Params
```

<a id="sym-1229173"></a>

## FCbFieldView::FCbFieldView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 614 · prototype

```
FCbFieldView::FCbFieldView()
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229174"></a>

## FCbFieldView::FCbFieldView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 622 · prototype

```
FCbFieldView::FCbFieldView(const void * Data,ECbFieldType Type=ECbFieldType::HasFieldType)
```

Комментарий исходника

```
Construct a field from a pointer to its data and an optional externally-provided type.

@param Data Pointer to the start of the field data.
@param Type HasFieldType means that Data contains the type. Otherwise, use the given type.
```

<a id="sym-1229175"></a>

## FCbFieldView::FCbFieldView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 625 · prototype

```
FCbFieldView::FCbFieldView(const FCbValue & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229507)

Комментарий исходника

```
Construct a field from a value, without access to the name.
```

<a id="sym-1229176"></a>

## FCbFieldView::RemoveName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 628 · function

```
FCbFieldView FCbFieldView::RemoveName() const
```

AST · строки 628–634

```
630 Объявляет — FCbFieldView Field;
631 Записывает в Field.TypeWithFlags значение TypeWithFlags & ~(ECbFieldType::HasFieldType | ECbFieldType::HasFieldName)
632 Записывает в Field.Value значение Value
633 Возвращает Field
```

<a id="sym-1229177"></a>

## FCbFieldView::GetName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 637 · function

```
FUtf8StringView FCbFieldView::GetName() const
```

AST · строки 637–640

```
639 Возвращает FUtf8StringView(static_cast<const UTF8CHAR*>(Value) - NameLen, NameLen)
```

<a id="sym-1229178"></a>

## FCbFieldView::GetValue

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 643 · prototype

```
FCbValue FCbFieldView::GetValue() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229508)

Комментарий исходника

```
Returns the value for unchecked access. Prefer the typed accessors below.
```

<a id="sym-1229179"></a>

## FCbFieldView::AsObjectView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 646 · prototype

```
FCbObjectView FCbFieldView::AsObjectView()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202495)

Комментарий исходника

```
Access the field as an object. Defaults to an empty object on error.
```

<a id="sym-1229180"></a>

## FCbFieldView::AsArrayView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 649 · prototype

```
FCbArrayView FCbFieldView::AsArrayView()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202496)

Комментарий исходника

```
Access the field as an array. Defaults to an empty array on error.
```

<a id="sym-1229181"></a>

## FCbFieldView::AsBinaryView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 652 · prototype

```
FMemoryView FCbFieldView::AsBinaryView(FMemoryView Default=FMemoryView ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202497)

Комментарий исходника

```
Access the field as binary. Returns the provided default on error.
```

<a id="sym-1229182"></a>

## FCbFieldView::AsString

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 655 · prototype

```
FUtf8StringView FCbFieldView::AsString(FUtf8StringView Default=FUtf8StringView ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202498)

Комментарий исходника

```
Access the field as a string. Returns the provided default on error.
```

<a id="sym-1229183"></a>

## FCbFieldView::AsInt8

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 658 · function

```
int8 FCbFieldView::AsInt8(int8 Default=0)
```

AST · строки 658–658

```
658 Возвращает AsInteger<int8>(Default)
```

<a id="sym-1229184"></a>

## FCbFieldView::AsInt16

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 660 · function

```
int16 FCbFieldView::AsInt16(int16 Default=0)
```

AST · строки 660–660

```
660 Возвращает AsInteger<int16>(Default)
```

<a id="sym-1229185"></a>

## FCbFieldView::AsInt32

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 662 · function

```
int32 FCbFieldView::AsInt32(int32 Default=0)
```

AST · строки 662–662

```
662 Возвращает AsInteger<int32>(Default)
```

<a id="sym-1229186"></a>

## FCbFieldView::AsInt64

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 664 · function

```
int64 FCbFieldView::AsInt64(int64 Default=0)
```

AST · строки 664–664

```
664 Возвращает AsInteger<int64>(Default)
```

<a id="sym-1229187"></a>

## FCbFieldView::AsUInt8

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 666 · function

```
uint8 FCbFieldView::AsUInt8(uint8 Default=0)
```

AST · строки 666–666

```
666 Возвращает AsInteger<uint8>(Default)
```

<a id="sym-1229188"></a>

## FCbFieldView::AsUInt16

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 668 · function

```
uint16 FCbFieldView::AsUInt16(uint16 Default=0)
```

AST · строки 668–668

```
668 Возвращает AsInteger<uint16>(Default)
```

<a id="sym-1229189"></a>

## FCbFieldView::AsUInt32

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 670 · function

```
uint32 FCbFieldView::AsUInt32(uint32 Default=0)
```

AST · строки 670–670

```
670 Возвращает AsInteger<uint32>(Default)
```

<a id="sym-1229190"></a>

## FCbFieldView::AsUInt64

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 672 · function

```
uint64 FCbFieldView::AsUInt64(uint64 Default=0)
```

AST · строки 672–672

```
672 Возвращает AsInteger<uint64>(Default)
```

<a id="sym-1229191"></a>

## FCbFieldView::AsFloat

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 675 · prototype

```
float FCbFieldView::AsFloat(float Default=0.0f)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202500)

Комментарий исходника

```
Access the field as a float. Returns the provided default on error.
```

<a id="sym-1229192"></a>

## FCbFieldView::AsDouble

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 677 · prototype

```
double FCbFieldView::AsDouble(double Default=0.0)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202501)

Комментарий исходника

```
Access the field as a double. Returns the provided default on error.
```

<a id="sym-1229193"></a>

## FCbFieldView::AsBool

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 680 · prototype

```
bool FCbFieldView::AsBool(bool bDefault=false)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202502)

Комментарий исходника

```
Access the field as a bool. Returns the provided default on error.
```

<a id="sym-1229194"></a>

## FCbFieldView::AsObjectAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 683 · prototype

```
FIoHash FCbFieldView::AsObjectAttachment(const FIoHash & Default=FIoHash ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202503)

Комментарий исходника

```
Access the field as a hash referencing an object attachment. Returns the provided default on error.
```

<a id="sym-1229195"></a>

## FCbFieldView::AsBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 685 · prototype

```
FIoHash FCbFieldView::AsBinaryAttachment(const FIoHash & Default=FIoHash ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202504)

Комментарий исходника

```
Access the field as a hash referencing a binary attachment. Returns the provided default on error.
```

<a id="sym-1229196"></a>

## FCbFieldView::AsAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 687 · prototype

```
FIoHash FCbFieldView::AsAttachment(const FIoHash & Default=FIoHash ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202505)

Комментарий исходника

```
Access the field as a hash referencing an attachment. Returns the provided default on error.
```

<a id="sym-1229197"></a>

## FCbFieldView::AsHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 690 · prototype

```
FIoHash FCbFieldView::AsHash(const FIoHash & Default=FIoHash ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202506)

Комментарий исходника

```
Access the field as a hash. Returns the provided default on error.
```

<a id="sym-1229198"></a>

## FCbFieldView::AsUuid

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 693 · prototype

```
FGuid FCbFieldView::AsUuid()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202507)

Комментарий исходника

```
Access the field as a UUID. Returns a nil UUID on error.
```

<a id="sym-1229199"></a>

## FCbFieldView::AsUuid

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 695 · prototype

```
FGuid FCbFieldView::AsUuid(const FGuid & Default)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202508)

Комментарий исходника

```
Access the field as a UUID. Returns the provided default on error.
```

<a id="sym-1229200"></a>

## FCbFieldView::AsDateTimeTicks

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 698 · prototype

```
int64 FCbFieldView::AsDateTimeTicks(int64 Default=0)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202509)

Комментарий исходника

```
Access the field as a date/time tick count. Returns the provided default on error.
```

<a id="sym-1229201"></a>

## FCbFieldView::AsDateTime

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 701 · prototype

```
FDateTime FCbFieldView::AsDateTime()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202510)

Комментарий исходника

```
Access the field as a date/time. Returns a date/time at the epoch on error.
```

<a id="sym-1229202"></a>

## FCbFieldView::AsDateTime

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 703 · prototype

```
FDateTime FCbFieldView::AsDateTime(FDateTime Default)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202511)

Комментарий исходника

```
Access the field as a date/time. Returns the provided default on error.
```

<a id="sym-1229203"></a>

## FCbFieldView::AsTimeSpanTicks

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 706 · prototype

```
int64 FCbFieldView::AsTimeSpanTicks(int64 Default=0)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202512)

Комментарий исходника

```
Access the field as a timespan tick count. Returns the provided default on error.
```

<a id="sym-1229204"></a>

## FCbFieldView::AsTimeSpan

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 709 · prototype

```
FTimespan FCbFieldView::AsTimeSpan()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202513)

Комментарий исходника

```
Access the field as a timespan. Returns an empty timespan on error.
```

<a id="sym-1229205"></a>

## FCbFieldView::AsTimeSpan

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 711 · prototype

```
FTimespan FCbFieldView::AsTimeSpan(FTimespan Default)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202514)

Комментарий исходника

```
Access the field as a timespan. Returns the provided default on error.
```

<a id="sym-1229206"></a>

## FCbFieldView::AsObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 714 · prototype

```
FCbObjectId FCbFieldView::AsObjectId(const FCbObjectId & Default=FCbObjectId ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202515)

Комментарий исходника

```
Access the field as an object identifier. Returns the provided default on error.
```

<a id="sym-1229207"></a>

## FCbFieldView::AsCustomById

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 717 · prototype

```
FCbCustomById FCbFieldView::AsCustomById(FCbCustomById Default=FCbCustomById ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202516)

Комментарий исходника

```
Access the field as a custom sub-type with an integer identifier. Returns the provided default on error.
```

<a id="sym-1229208"></a>

## FCbFieldView::AsCustomByName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 719 · prototype

```
FCbCustomByName FCbFieldView::AsCustomByName(FCbCustomByName Default=FCbCustomByName ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202517)

Комментарий исходника

```
Access the field as a custom sub-type with a string identifier. Returns the provided default on error.
```

<a id="sym-1229209"></a>

## FCbFieldView::AsCustom

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 722 · prototype

```
FMemoryView FCbFieldView::AsCustom(uint64 Id,FMemoryView Default=FMemoryView ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202518)

Комментарий исходника

```
Access the field as a custom sub-type with an integer identifier. Returns the provided default on error.
```

<a id="sym-1229210"></a>

## FCbFieldView::AsCustom

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 724 · prototype

```
FMemoryView FCbFieldView::AsCustom(FUtf8StringView Name,FMemoryView Default=FMemoryView ())
```

[Разбор связанной реализации](symbols-1203.md#sym-1202519)

Комментарий исходника

```
Access the field as a custom sub-type with a string identifier. Returns the provided default on error.
```

<a id="sym-1229211"></a>

## FCbFieldView::HasName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 727 · function

```
bool FCbFieldView::HasName() const
```

Возвращает результат FCbFieldType::HasFieldName с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает FCbFieldType::HasFieldName(TypeWithFlags)
```

<a id="sym-1229212"></a>

## FCbFieldView::IsNull

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 729 · function

```
bool FCbFieldView::IsNull() const
```

Возвращает результат FCbFieldType::IsNull с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–729

```
729 Возвращает FCbFieldType::IsNull(TypeWithFlags)
```

<a id="sym-1229213"></a>

## FCbFieldView::IsObject

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 731 · function

```
bool FCbFieldView::IsObject() const
```

Возвращает результат FCbFieldType::IsObject с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–731

```
731 Возвращает FCbFieldType::IsObject(TypeWithFlags)
```

<a id="sym-1229214"></a>

## FCbFieldView::IsArray

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 732 · function

```
bool FCbFieldView::IsArray() const
```

Возвращает результат FCbFieldType::IsArray с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–732

```
732 Возвращает FCbFieldType::IsArray(TypeWithFlags)
```

<a id="sym-1229215"></a>

## FCbFieldView::IsBinary

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 734 · function

```
bool FCbFieldView::IsBinary() const
```

Возвращает результат FCbFieldType::IsBinary с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–734

```
734 Возвращает FCbFieldType::IsBinary(TypeWithFlags)
```

<a id="sym-1229216"></a>

## FCbFieldView::IsString

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 735 · function

```
bool FCbFieldView::IsString() const
```

Возвращает результат FCbFieldType::IsString с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–735

```
735 Возвращает FCbFieldType::IsString(TypeWithFlags)
```

<a id="sym-1229217"></a>

## FCbFieldView::IsInteger

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 738 · function

```
bool FCbFieldView::IsInteger() const
```

Возвращает результат FCbFieldType::IsInteger с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–738

```
738 Возвращает FCbFieldType::IsInteger(TypeWithFlags)
```

<a id="sym-1229218"></a>

## FCbFieldView::IsFloat

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 740 · function

```
bool FCbFieldView::IsFloat() const
```

Возвращает результат FCbFieldType::IsFloat с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–740

```
740 Возвращает FCbFieldType::IsFloat(TypeWithFlags)
```

<a id="sym-1229219"></a>

## FCbFieldView::IsBool

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 741 · function

```
bool FCbFieldView::IsBool() const
```

Возвращает результат FCbFieldType::IsBool с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–741

```
741 Возвращает FCbFieldType::IsBool(TypeWithFlags)
```

<a id="sym-1229220"></a>

## FCbFieldView::IsObjectAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 743 · function

```
bool FCbFieldView::IsObjectAttachment() const
```

Возвращает результат FCbFieldType::IsObjectAttachment с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–743

```
743 Возвращает FCbFieldType::IsObjectAttachment(TypeWithFlags)
```

<a id="sym-1229221"></a>

## FCbFieldView::IsBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 744 · function

```
bool FCbFieldView::IsBinaryAttachment() const
```

Возвращает результат FCbFieldType::IsBinaryAttachment с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает FCbFieldType::IsBinaryAttachment(TypeWithFlags)
```

<a id="sym-1229222"></a>

## FCbFieldView::IsAttachment

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 745 · function

```
bool FCbFieldView::IsAttachment() const
```

Возвращает результат FCbFieldType::IsAttachment с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–745

```
745 Возвращает FCbFieldType::IsAttachment(TypeWithFlags)
```

<a id="sym-1229223"></a>

## FCbFieldView::IsHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 747 · function

```
bool FCbFieldView::IsHash() const
```

Возвращает результат FCbFieldType::IsHash с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–747

```
747 Возвращает FCbFieldType::IsHash(TypeWithFlags)
```

<a id="sym-1229224"></a>

## FCbFieldView::IsUuid

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 748 · function

```
bool FCbFieldView::IsUuid() const
```

Возвращает результат FCbFieldType::IsUuid с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–748

```
748 Возвращает FCbFieldType::IsUuid(TypeWithFlags)
```

<a id="sym-1229225"></a>

## FCbFieldView::IsDateTime

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 750 · function

```
bool FCbFieldView::IsDateTime() const
```

Возвращает результат FCbFieldType::IsDateTime с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–750

```
750 Возвращает FCbFieldType::IsDateTime(TypeWithFlags)
```

<a id="sym-1229226"></a>

## FCbFieldView::IsTimeSpan

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 751 · function

```
bool FCbFieldView::IsTimeSpan() const
```

Возвращает результат FCbFieldType::IsTimeSpan с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–751

```
751 Возвращает FCbFieldType::IsTimeSpan(TypeWithFlags)
```

<a id="sym-1229227"></a>

## FCbFieldView::IsObjectId

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 753 · function

```
bool FCbFieldView::IsObjectId() const
```

Возвращает результат FCbFieldType::IsObjectId с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–753

```
753 Возвращает FCbFieldType::IsObjectId(TypeWithFlags)
```

<a id="sym-1229228"></a>

## FCbFieldView::IsCustomById

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 755 · function

```
bool FCbFieldView::IsCustomById() const
```

Возвращает результат FCbFieldType::IsCustomById с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–755

```
755 Возвращает FCbFieldType::IsCustomById(TypeWithFlags)
```

<a id="sym-1229229"></a>

## FCbFieldView::IsCustomByName

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 756 · function

```
bool FCbFieldView::IsCustomByName() const
```

Возвращает результат FCbFieldType::IsCustomByName с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–756

```
756 Возвращает FCbFieldType::IsCustomByName(TypeWithFlags)
```

<a id="sym-1229230"></a>

## FCbFieldView::operator bool

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 759 · function

```
FCbFieldView::operator bool() const
```

Возвращает результат HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 759–759

```
759 Возвращает HasValue()
```

<a id="sym-1229231"></a>

## FCbFieldView::HasValue

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 767 · function

```
bool FCbFieldView::HasValue() const
```

AST · строки 767–767

```
767 Возвращает !FCbFieldType::IsNone(TypeWithFlags)
```

<a id="sym-1229232"></a>

## FCbFieldView::HasError

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 770 · function

```
bool FCbFieldView::HasError() const
```

Результат определяет оператор != для левого операнда Error и правого операнда ECbFieldError::None.

AST · строки 770–770

```
770 Возвращает Error != ECbFieldError::None
```

<a id="sym-1229233"></a>

## FCbFieldView::GetError

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 773 · function

```
ECbFieldError FCbFieldView::GetError() const
```

AST · строки 773–773

```
773 Возвращает Error
```

<a id="sym-1229234"></a>

## FCbFieldView::GetSize

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 776 · prototype

```
uint64 FCbFieldView::GetSize() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202520)

Комментарий исходника

```
Returns the size of the field in bytes, including the type and name.
```

<a id="sym-1229235"></a>

## FCbFieldView::GetHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 779 · prototype

```
FIoHash FCbFieldView::GetHash() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202522)

Комментарий исходника

```
Calculate the hash of the field, including the type and name.
```

<a id="sym-1229236"></a>

## FCbFieldView::AppendHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 781 · prototype

```
void FCbFieldView::AppendHash(FIoHashBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202523)

Комментарий исходника

```
Append the hash of the field, including the type and name.
```

<a id="sym-1229237"></a>

## FCbFieldView::Equals

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 792 · prototype

```
bool FCbFieldView::Equals(const FCbFieldView & Other) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202524)

Комментарий исходника

```
Whether this field is identical to the other field.

Performs a deep comparison of any contained arrays or objects and their fields. Comparison
assumes that both fields are valid and are written in the canonical format. Fields must be
written in the same order in arrays and objects, and name comparison is case sensitive. If
these assumptions do not hold, this may return false for equivalent inputs. Validation can
be performed with ValidateCompactBinary, except for field order and field name case.
```

<a id="sym-1229238"></a>

## FCbFieldView::CopyTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 795 · prototype

```
void FCbFieldView::CopyTo(FMutableMemoryView Buffer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202525)

Комментарий исходника

```
Copy the field into a buffer of exactly GetSize() bytes, including the type and name.
```

<a id="sym-1229239"></a>

## FCbFieldView::CopyTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 798 · prototype

```
void FCbFieldView::CopyTo(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202526)

Комментарий исходника

```
Copy the field into an archive, including its type and name.
```

<a id="sym-1229240"></a>

## FCbFieldView::IterateAttachments

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 801 · prototype

```
void FCbFieldView::IterateAttachments(FCbFieldVisitor Visitor) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202527)

Комментарий исходника

```
Invoke the visitor for every attachment in the field.
```

<a id="sym-1229241"></a>

## FCbFieldView::TryGetView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 809 · function

```
bool FCbFieldView::TryGetView(FMemoryView & OutView) const
```

AST · строки 809–817

```
811 Если (FCbFieldType::HasFieldType(TypeWithFlags))
813   Записывает в OutView значение GetView()
814   Возвращает true
816 Возвращает false
```

<a id="sym-1229242"></a>

## FCbFieldView::operator []

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 820 · prototype

```
FCbFieldView FCbFieldView::operator [](FUtf8StringView Name) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202530)

Комментарий исходника

```
Find a field of an object by case-sensitive name comparison, otherwise a field with no value.
```

<a id="sym-1229243"></a>

## FCbFieldView::CreateViewIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 823 · prototype

```
FCbFieldViewIterator FCbFieldView::CreateViewIterator() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202531)

Комментарий исходника

```
Create an iterator for the fields of an array or object, otherwise an empty iterator.
```

<a id="sym-1229244"></a>

## FCbFieldView::begin

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 826 · prototype

```
FCbFieldViewIterator FCbFieldView::begin() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229261)

Комментарий исходника

```
DO NOT USE DIRECTLY. These functions enable range-based for loop support.
```

<a id="sym-1229245"></a>

## FCbFieldView::end

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 827 · function

```
FCbIteratorSentinel FCbFieldView::end() const
```

Возвращает результат FCbIteratorSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–827

```
827 Возвращает FCbIteratorSentinel()
```

<a id="sym-1229246"></a>

## FCbFieldView::GetView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 831 · prototype

```
FMemoryView FCbFieldView::GetView() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202528)

Комментарий исходника

```
Returns a view of the field, including the type and name when present.
```

<a id="sym-1229247"></a>

## FCbFieldView::GetViewNoType

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 834 · prototype

```
FMemoryView FCbFieldView::GetViewNoType() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202529)

Комментарий исходника

```
Returns a view of the name and value, which excludes the type.
```

<a id="sym-1229248"></a>

## FCbFieldView::GetValueView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 837 · function

```
FMemoryView FCbFieldView::GetValueView() const
```

AST · строки 837–837

```
837 Возвращает MakeMemoryView(Value, GetValueSize())
```

<a id="sym-1229249"></a>

## FCbFieldView::GetType

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 840 · function

```
ECbFieldType FCbFieldView::GetType() const
```

Возвращает результат FCbFieldType::GetType с аргументами TypeWithFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–840

```
840 Возвращает FCbFieldType::GetType(TypeWithFlags)
```

<a id="sym-1229250"></a>

## FCbFieldView::GetTypeWithFlags

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 843 · function

```
ECbFieldType FCbFieldView::GetTypeWithFlags() const
```

AST · строки 843–843

```
843 Возвращает TypeWithFlags
```

<a id="sym-1229251"></a>

## FCbFieldView::GetValueData

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 846 · function

```
const void * FCbFieldView::GetValueData() const
```

AST · строки 846–846

```
846 Возвращает Value
```

<a id="sym-1229252"></a>

## FCbFieldView::GetValueEnd

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 849 · function

```
const void * FCbFieldView::GetValueEnd() const
```

AST · строки 849–849

```
849 Возвращает static_cast<const uint8*>(Value) + GetValueSize()
```

<a id="sym-1229253"></a>

## FCbFieldView::GetValueSize

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 852 · prototype

```
uint64 FCbFieldView::GetValueSize() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202521)

Комментарий исходника

```
Returns the size of the value in bytes, which is the field excluding the type and name.
```

<a id="sym-1229254"></a>

## FCbFieldView::Assign

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 855 · function

```
void FCbFieldView::Assign(const void * InData,const ECbFieldType InType)
```

AST · строки 855–860

```
857 Операция — static_assert(std::is_trivially_destructible_v<FCbFieldView>, "This optimization requires FCbFieldView to be trivially destructible!");
859 Операция — new(this) FCbFieldView(InData, InType)
```

<a id="sym-1229255"></a>

## FCbFieldView::AsInteger

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 869 · function

```
IntType FCbFieldView::AsInteger(IntType Default)
```

AST · строки 869–872

```
871 Возвращает IntType(AsInteger(uint64(Default), UE::CompactBinary::Private::MakeIntegerParams<IntType>()))
```

<a id="sym-1229256"></a>

## FCbFieldView::AsInteger

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 874 · prototype

```
uint64 FCbFieldView::AsInteger(uint64 Default,UE::CompactBinary::Private::FIntegerParams Params)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202499)

<a id="sym-1229257"></a>

## FCbFieldViewIterator::MakeSingle

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 896 · function

```
FCbFieldViewIterator FCbFieldViewIterator::MakeSingle(const FCbFieldView & Field)
```

Возвращает результат FCbFieldViewIterator с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–899

```
898 Возвращает FCbFieldViewIterator(Field)
```

<a id="sym-1229258"></a>

## FCbFieldViewIterator::MakeRange

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 907 · function

```
FCbFieldViewIterator FCbFieldViewIterator::MakeRange(FMemoryView View,ECbFieldType Type=ECbFieldType::HasFieldType)
```

AST · строки 907–910

```
909 Возвращает !View.IsEmpty() ? FCbFieldViewIterator(FCbFieldView(View.GetData(), Type), View.GetDataEnd()) : FCbFieldViewIterator()
```

<a id="sym-1229259"></a>

## FCbFieldViewIterator::FCbFieldViewIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 913 · prototype

```
FCbFieldViewIterator::FCbFieldViewIterator()
```

Явное объявление · строки 913–913

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229260"></a>

## FCbFieldViewIterator::FCbFieldViewIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 917 · function

```
FCbFieldViewIterator::FCbFieldViewIterator(const TCbFieldIterator<OtherFieldType> & It)
```

AST · строки 917–920

```
918 Инициализирует — : TCbFieldIterator(ImplicitConv<FCbFieldView>(It), GetFieldsEnd(It))
919 Пустое тело функции.
```

<a id="sym-1229261"></a>

## FCbFieldView::begin

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 926 · function

```
FCbFieldViewIterator FCbFieldView::begin() const
```

Возвращает результат CreateViewIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–929

```
928 Возвращает CreateViewIterator()
```

<a id="sym-1229262"></a>

## FCbArrayView::FCbArrayView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 949 · prototype

```
FCbArrayView::FCbArrayView()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202532)

Комментарий исходника

```
Construct an array with no fields.
```

<a id="sym-1229263"></a>

## FCbArrayView::Num

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 952 · prototype

```
uint64 FCbArrayView::Num() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202533)

Комментарий исходника

```
Returns the number of items in the array.
```

<a id="sym-1229264"></a>

## FCbArrayView::AsFieldView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 955 · function

```
FCbFieldView FCbArrayView::AsFieldView() const
```

Возвращает результат RemoveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–955

```
955 Возвращает RemoveName()
```

<a id="sym-1229265"></a>

## FCbArrayView::FromFieldNoCheck

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 958 · function

```
FCbArrayView FCbArrayView::FromFieldNoCheck(const FCbFieldView & Field)
```

Возвращает результат FCbArrayView с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–958

```
958 Возвращает FCbArrayView(Field)
```

<a id="sym-1229266"></a>

## FCbArrayView::operator bool

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 961 · function

```
FCbArrayView::operator bool() const
```

Границы Ctags · строки 961–961

```
961 Возвращает Num() > 0
```

<a id="sym-1229267"></a>

## FCbArrayView::GetSize

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 964 · prototype

```
uint64 FCbArrayView::GetSize() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202534)

Комментарий исходника

```
Returns the size of the array in bytes if serialized by itself with no name.
```

<a id="sym-1229268"></a>

## FCbArrayView::GetHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 967 · prototype

```
FIoHash FCbArrayView::GetHash() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202535)

Комментарий исходника

```
Calculate the hash of the array if serialized by itself with no name.
```

<a id="sym-1229269"></a>

## FCbArrayView::AppendHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 969 · prototype

```
void FCbArrayView::AppendHash(FIoHashBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202536)

Комментарий исходника

```
Append the hash of the array if serialized by itself with no name.
```

<a id="sym-1229270"></a>

## FCbArrayView::Equals

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 980 · prototype

```
bool FCbArrayView::Equals(const FCbArrayView & Other) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202537)

Комментарий исходника

```
Whether this array is identical to the other array.

Performs a deep comparison of any contained arrays or objects and their fields. Comparison
assumes that both fields are valid and are written in the canonical format. Fields must be
written in the same order in arrays and objects, and name comparison is case sensitive. If
these assumptions do not hold, this may return false for equivalent inputs. Validation can
be done with the All mode to check these assumptions about the format of the inputs.
```

<a id="sym-1229271"></a>

## FCbArrayView::CopyTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 983 · prototype

```
void FCbArrayView::CopyTo(FMutableMemoryView Buffer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202538)

Комментарий исходника

```
Copy the array into a buffer of exactly GetSize() bytes, with no name.
```

<a id="sym-1229272"></a>

## FCbArrayView::CopyTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 986 · prototype

```
void FCbArrayView::CopyTo(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202539)

Комментарий исходника

```
Copy the array into an archive. This will write GetSize() bytes, with no name.
```

<a id="sym-1229273"></a>

## FCbArrayView::IterateAttachments

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 989 · function

```
void FCbArrayView::IterateAttachments(FCbFieldVisitor Visitor) const
```

AST · строки 989–989

```
989 Вызывает CreateViewIterator().IterateRangeAttachments(Visitor)
```

<a id="sym-1229274"></a>

## FCbArrayView::TryGetView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 997 · function

```
bool FCbArrayView::TryGetView(FMemoryView & OutView) const
```

AST · строки 997–1000

```
999 Возвращает !FCbFieldView::HasName() && FCbFieldView::TryGetView(OutView)
```

<a id="sym-1229275"></a>

## FCbArrayView::FCbArrayView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1009 · function

```
FCbArrayView::FCbArrayView(const FCbFieldView & Field)
```

AST · строки 1009–1009

```
1009 Инициализирует — : FCbFieldView(Field)
1009 Пустое тело функции.
```

<a id="sym-1229276"></a>

## FCbObjectView::FCbObjectView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1032 · prototype

```
FCbObjectView::FCbObjectView()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202540)

Комментарий исходника

```
Construct an object with no fields.
```

<a id="sym-1229277"></a>

## FCbObjectView::FindView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1043 · prototype

```
FCbFieldView FCbObjectView::FindView(FUtf8StringView Name) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202541)

Комментарий исходника

```
Find a field by case-sensitive name comparison.

The cost of this operation scales linearly with the number of fields in the object. Prefer to
iterate over the fields only once when consuming an object.

@param Name The name of the field.
@return The matching field if found, otherwise a field with no value.
```

<a id="sym-1229278"></a>

## FCbObjectView::FindViewIgnoreCase

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1046 · prototype

```
FCbFieldView FCbObjectView::FindViewIgnoreCase(FUtf8StringView Name) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202542)

Комментарий исходника

```
Find a field by case-insensitive name comparison.
```

<a id="sym-1229279"></a>

## FCbObjectView::operator []

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1049 · function

```
FCbFieldView FCbObjectView::operator [](FUtf8StringView Name) const
```

Возвращает результат FindView с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1049

```
1049 Возвращает FindView(Name)
```

<a id="sym-1229280"></a>

## FCbObjectView::AsFieldView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1052 · function

```
FCbFieldView FCbObjectView::AsFieldView() const
```

Возвращает результат RemoveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1052

```
1052 Возвращает RemoveName()
```

<a id="sym-1229281"></a>

## FCbObjectView::FromFieldNoCheck

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1055 · function

```
FCbObjectView FCbObjectView::FromFieldNoCheck(const FCbFieldView & Field)
```

Возвращает результат FCbObjectView с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает FCbObjectView(Field)
```

<a id="sym-1229282"></a>

## FCbObjectView::operator bool

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1058 · prototype

```
FCbObjectView::operator bool() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202543)

Комментарий исходника

```
Whether the object has any fields.
```

<a id="sym-1229283"></a>

## FCbObjectView::GetSize

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1061 · prototype

```
uint64 FCbObjectView::GetSize() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202544)

Комментарий исходника

```
Returns the size of the object in bytes if serialized by itself with no name.
```

<a id="sym-1229284"></a>

## FCbObjectView::GetHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1064 · prototype

```
FIoHash FCbObjectView::GetHash() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202545)

Комментарий исходника

```
Calculate the hash of the object if serialized by itself with no name.
```

<a id="sym-1229285"></a>

## FCbObjectView::AppendHash

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1066 · prototype

```
void FCbObjectView::AppendHash(FIoHashBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202546)

Комментарий исходника

```
Append the hash of the object if serialized by itself with no name.
```

<a id="sym-1229286"></a>

## FCbObjectView::Equals

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1077 · prototype

```
bool FCbObjectView::Equals(const FCbObjectView & Other) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202547)

Комментарий исходника

```
Whether this object is identical to the other object.

Performs a deep comparison of any contained arrays or objects and their fields. Comparison
assumes that both fields are valid and are written in the canonical format. Fields must be
written in the same order in arrays and objects, and name comparison is case sensitive. If
these assumptions do not hold, this may return false for equivalent inputs. Validation can
be done with the All mode to check these assumptions about the format of the inputs.
```

<a id="sym-1229287"></a>

## FCbObjectView::CopyTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1080 · prototype

```
void FCbObjectView::CopyTo(FMutableMemoryView Buffer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202548)

Комментарий исходника

```
Copy the object into a buffer of exactly GetSize() bytes, with no name.
```

<a id="sym-1229288"></a>

## FCbObjectView::CopyTo

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1083 · prototype

```
void FCbObjectView::CopyTo(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202549)

Комментарий исходника

```
Copy the object into an archive. This will write GetSize() bytes, with no name.
```

<a id="sym-1229289"></a>

## FCbObjectView::IterateAttachments

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1086 · function

```
void FCbObjectView::IterateAttachments(FCbFieldVisitor Visitor) const
```

AST · строки 1086–1086

```
1086 Вызывает CreateViewIterator().IterateRangeAttachments(Visitor)
```

<a id="sym-1229290"></a>

## FCbObjectView::TryGetView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1094 · function

```
bool FCbObjectView::TryGetView(FMemoryView & OutView) const
```

AST · строки 1094–1097

```
1096 Возвращает !FCbFieldView::HasName() && FCbFieldView::TryGetView(OutView)
```

<a id="sym-1229291"></a>

## FCbObjectView::FCbObjectView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1106 · function

```
FCbObjectView::FCbObjectView(const FCbFieldView & Field)
```

AST · строки 1106–1106

```
1106 Инициализирует — : FCbFieldView(Field)
1106 Пустое тело функции.
```

<a id="sym-1229292"></a>

## TCbBuffer::TCbBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1117 · prototype

```
TCbBuffer::TCbBuffer()
```

Явное объявление · строки 1117–1117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229293"></a>

## TCbBuffer::TCbBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1125 · function

```
TCbBuffer::TCbBuffer(FSharedBuffer ValueBuffer,ECbFieldType Type=ECbFieldType::HasFieldType)
```

AST · строки 1125–1133

```
1127 Если (ValueBuffer)
1129   Вызывает ViewType::operator=(ViewType(ValueBuffer.GetData(), Type))
1130   Вызывает check(ValueBuffer.GetView().Contains(ViewType::GetView()))
1131   Записывает в Buffer значение MoveTemp(ValueBuffer)
```

<a id="sym-1229294"></a>

## TCbBuffer::TCbBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1136 · function

```
TCbBuffer::TCbBuffer(const ViewType & Value,FSharedBuffer OuterBuffer)
```

AST · строки 1136–1144

```
1137 Инициализирует — : ViewType(Value)
1139 Если (OuterBuffer)
1141   Вызывает check(OuterBuffer.GetView().Contains(ViewType::GetView()))
1142   Записывает в Buffer значение MoveTemp(OuterBuffer)
```

<a id="sym-1229295"></a>

## TCbBuffer::TCbBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1148 · function

```
TCbBuffer::TCbBuffer(const ViewType & Value,TCbBuffer<OtherViewType> OuterBuffer)
```

AST · строки 1148–1151

```
1149 Инициализирует — : TCbBuffer(Value, MoveTemp(OuterBuffer.Buffer))
1150 Пустое тело функции.
```

<a id="sym-1229296"></a>

## TCbBuffer::Reset

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1154 · function

```
void TCbBuffer::Reset()
```

AST · строки 1154–1154

```
1154 Записывает в *this значение TCbBuffer()
```

<a id="sym-1229297"></a>

## TCbBuffer::IsOwned

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1157 · function

```
bool TCbBuffer::IsOwned() const
```

AST · строки 1157–1157

```
1157 Возвращает Buffer && Buffer.IsOwned()
```

<a id="sym-1229298"></a>

## TCbBuffer::MakeOwned

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1160 · function

```
void TCbBuffer::MakeOwned()
```

AST · строки 1160–1169

```
1162 Если (!IsOwned())
1164   Объявляет — FUniqueBuffer MutableBuffer = FUniqueBuffer::Alloc(ViewType::GetSize());
1165   Вызывает ViewType::CopyTo(MutableBuffer)
1166   Вызывает ViewType::operator=(ViewType(MutableBuffer.GetData()))
1167   Записывает в Buffer значение MutableBuffer.MoveToShared()
```

<a id="sym-1229299"></a>

## TCbBuffer::AsView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1172 · function

```
const ViewType & TCbBuffer::AsView() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1172–1172

```
1172 Возвращает *this
```

<a id="sym-1229300"></a>

## TCbBuffer::GetOuterBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1180 · function

```
const FSharedBuffer & TCbBuffer::GetOuterBuffer() const
```

Границы Ctags · строки 1180–1180

```
1180 Возвращает Buffer
```

<a id="sym-1229301"></a>

## TCbBuffer::GetOuterBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1181 · function

```
FSharedBuffer TCbBuffer::GetOuterBuffer()
```

Возвращает результат MoveTemp с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1181–1181

```
1181 Возвращает MoveTemp(Buffer)
```

<a id="sym-1229302"></a>

## TCbBuffer::operator []

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1184 · prototype

```
FCbField TCbBuffer::operator [](FUtf8StringView Name) const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229317)

Комментарий исходника

```
Find a field of an object by case-sensitive name comparison, otherwise a field with no value.
```

<a id="sym-1229303"></a>

## TCbBuffer::CreateIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1187 · prototype

```
FCbFieldIterator TCbBuffer::CreateIterator() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229326)

Комментарий исходника

```
Create an iterator for the fields of an array or object, otherwise an empty iterator.
```

<a id="sym-1229304"></a>

## TCbBuffer::begin

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1190 · prototype

```
FCbFieldIterator TCbBuffer::begin() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229327)

Комментарий исходника

```
DO NOT USE DIRECTLY. These functions enable range-based for loop support.
```

<a id="sym-1229305"></a>

## TCbBuffer::end

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1191 · function

```
FCbIteratorSentinel TCbBuffer::end() const
```

Возвращает результат FCbIteratorSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1191–1191

```
1191 Возвращает FCbIteratorSentinel()
```

<a id="sym-1229306"></a>

## TCbBufferFactory::Clone

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1213 · function

```
Type TCbBufferFactory::Clone(const void * const Data)
```

AST · строки 1213–1216

```
1215 Возвращает Clone(ViewType(Data))
```

<a id="sym-1229307"></a>

## TCbBufferFactory::Clone

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1219 · function

```
Type TCbBufferFactory::Clone(const ViewType & Value)
```

AST · строки 1219–1224

```
1221 Объявляет — Type Owned = MakeView(Value);
1222 Вызывает Owned.MakeOwned()
1223 Возвращает Owned
```

<a id="sym-1229308"></a>

## TCbBufferFactory::MakeView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1227 · function

```
Type TCbBufferFactory::MakeView(const void * const Data,FSharedBuffer OuterBuffer=FSharedBuffer ())
```

AST · строки 1227–1230

```
1229 Возвращает MakeView(ViewType(Data), MoveTemp(OuterBuffer))
```

<a id="sym-1229309"></a>

## TCbBufferFactory::MakeView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1233 · function

```
Type TCbBufferFactory::MakeView(const ViewType & Value,FSharedBuffer OuterBuffer=FSharedBuffer ())
```

AST · строки 1233–1236

```
1235 Возвращает Type(Value, MoveTemp(OuterBuffer))
```

<a id="sym-1229310"></a>

## FCbField::AsObject

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1258 · prototype

```
FCbObject FCbField::AsObject()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1230.md#sym-1229337) · [вариант 2](symbols-1230.md#sym-1229338)

Комментарий исходника

```
Access the field as an object. Defaults to an empty object on error.
```

<a id="sym-1229311"></a>

## FCbField::AsObject

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1259 · prototype

```
FCbObject FCbField::AsObject()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1230.md#sym-1229337) · [вариант 2](symbols-1230.md#sym-1229338)

Комментарий исходника

```
Access the field as an object. Defaults to an empty object on error.
```

<a id="sym-1229312"></a>

## FCbField::AsArray

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1262 · prototype

```
FCbArray FCbField::AsArray()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1230.md#sym-1229339) · [вариант 2](symbols-1230.md#sym-1229340)

Комментарий исходника

```
Access the field as an array. Defaults to an empty array on error.
```

<a id="sym-1229313"></a>

## FCbField::AsArray

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1263 · prototype

```
FCbArray FCbField::AsArray()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1230.md#sym-1229339) · [вариант 2](symbols-1230.md#sym-1229340)

Комментарий исходника

```
Access the field as an array. Defaults to an empty array on error.
```

<a id="sym-1229314"></a>

## FCbField::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1266 · prototype

```
FSharedBuffer FCbField::AsBinary(const FSharedBuffer & Default=FSharedBuffer ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1230.md#sym-1229341) · [вариант 2](symbols-1230.md#sym-1229342)

Комментарий исходника

```
Access the field as binary. Returns the provided default on error.
```

<a id="sym-1229315"></a>

## FCbField::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1267 · prototype

```
FSharedBuffer FCbField::AsBinary(const FSharedBuffer & Default=FSharedBuffer ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1230.md#sym-1229341) · [вариант 2](symbols-1230.md#sym-1229342)

Комментарий исходника

```
Access the field as binary. Returns the provided default on error.
```

<a id="sym-1229316"></a>

## FCbField::GetBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1270 · prototype

```
FCompositeBuffer FCbField::GetBuffer() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202558)

Комментарий исходника

```
Returns a buffer that contains the field as it would be serialized by CopyTo.
```

<a id="sym-1229317"></a>

## TCbBuffer::operator []

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1274 · function

```
FCbField TCbBuffer::operator [](FUtf8StringView Name) const
```

AST · строки 1274–1281

```
1276 Если (FCbFieldView Field = ViewType::operator[](Name))
1278   Возвращает FCbField::MakeView(Field, GetOuterBuffer())
1280 Возвращает FCbField()
```

<a id="sym-1229318"></a>

## FCbFieldIterator::CloneRange

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1292 · prototype

```
FCbFieldIterator FCbFieldIterator::CloneRange(const FCbFieldViewIterator & It)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202557)

Комментарий исходника

```
Construct a field range from an owned clone of a range.
```

<a id="sym-1229319"></a>

## FCbFieldIterator::CloneRange

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1295 · function

```
FCbFieldIterator FCbFieldIterator::CloneRange(const FCbFieldIterator & It)
```

AST · строки 1295–1298

```
1297 Возвращает CloneRange(FCbFieldViewIterator(It))
```

<a id="sym-1229320"></a>

## FCbFieldIterator::MakeSingle

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1301 · function

```
FCbFieldIterator FCbFieldIterator::MakeSingle(FCbField Field)
```

AST · строки 1301–1304

```
1303 Возвращает FCbFieldIterator(MoveTemp(Field))
```

<a id="sym-1229321"></a>

## FCbFieldIterator::MakeRange

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1312 · function

```
FCbFieldIterator FCbFieldIterator::MakeRange(FSharedBuffer Buffer,ECbFieldType Type=ECbFieldType::HasFieldType)
```

AST · строки 1312–1320

```
1314 Если (Buffer.GetSize())
1316   Объявляет — const void* const DataEnd = Buffer.GetView().GetDataEnd();
1317   Возвращает FCbFieldIterator(FCbField(MoveTemp(Buffer), Type), DataEnd)
1319 Возвращает FCbFieldIterator()
```

<a id="sym-1229322"></a>

## FCbFieldIterator::MakeRangeView

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1323 · function

```
FCbFieldIterator FCbFieldIterator::MakeRangeView(const FCbFieldViewIterator & It,FSharedBuffer OuterBuffer=FSharedBuffer ())
```

AST · строки 1323–1326

```
1325 Возвращает FCbFieldIterator(FCbField(It, MoveTemp(OuterBuffer)), GetFieldsEnd(It))
```

<a id="sym-1229323"></a>

## FCbFieldIterator::FCbFieldIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1329 · prototype

```
FCbFieldIterator::FCbFieldIterator()
```

Явное объявление · строки 1329–1329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229324"></a>

## FCbFieldIterator::MakeRangeOwned

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1332 · function

```
void FCbFieldIterator::MakeRangeOwned()
```

AST · строки 1332–1338

```
1334 Если (!IsOwned())
1336   Записывает в *this значение CloneRange(*this)
```

<a id="sym-1229325"></a>

## FCbFieldIterator::MakeOwned

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1341 · prototype

```
void FCbFieldIterator::MakeOwned()
```

Явное объявление · строки 1341–1341

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229326"></a>

## TCbBuffer::CreateIterator

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1348 · function

```
FCbFieldIterator TCbBuffer::CreateIterator() const
```

AST · строки 1348–1355

```
1350 Если (FCbFieldViewIterator It = ViewType::CreateViewIterator())
1352   Возвращает FCbFieldIterator::MakeRangeView(It, GetOuterBuffer())
1354 Возвращает FCbFieldIterator()
```

<a id="sym-1229327"></a>

## TCbBuffer::begin

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1358 · function

```
FCbFieldIterator TCbBuffer::begin() const
```

Возвращает результат CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1361

```
1360 Возвращает CreateIterator()
```

<a id="sym-1229328"></a>

## FCbArray::AsField

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1377 · function

```
FCbField FCbArray::AsField() const
```

AST · строки 1377–1377

```
1377 Возвращает FCbField(FCbArrayView::AsFieldView(), *this)
```

<a id="sym-1229329"></a>

## FCbArray::AsField

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1378 · function

```
FCbField FCbArray::AsField()
```

AST · строки 1378–1378

```
1378 Возвращает FCbField(FCbArrayView::AsFieldView(), MoveTemp(*this))
```

<a id="sym-1229330"></a>

## FCbArray::GetBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1381 · prototype

```
FCompositeBuffer FCbArray::GetBuffer() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202559)

Комментарий исходника

```
Returns a buffer that contains the array as it would be serialized by CopyTo.
```

<a id="sym-1229331"></a>

## FCbObject::Find

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1398 · function

```
FCbField FCbObject::Find(FUtf8StringView Name) const
```

AST · строки 1398–1405

```
1400 Если (::FCbFieldView Field = FindView(Name))
1402   Возвращает FCbField(Field, *this)
1404 Возвращает FCbField()
```

<a id="sym-1229332"></a>

## FCbObject::FindIgnoreCase

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1408 · function

```
FCbField FCbObject::FindIgnoreCase(FUtf8StringView Name) const
```

AST · строки 1408–1415

```
1410 Если (::FCbFieldView Field = FindViewIgnoreCase(Name))
1412   Возвращает FCbField(Field, *this)
1414 Возвращает FCbField()
```

<a id="sym-1229333"></a>

## FCbObject::operator []

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1418 · function

```
FCbField FCbObject::operator [](FUtf8StringView Name) const
```

Возвращает результат Find с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1418–1418

```
1418 Возвращает Find(Name)
```

<a id="sym-1229334"></a>

## FCbObject::AsField

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1421 · function

```
FCbField FCbObject::AsField() const
```

AST · строки 1421–1421

```
1421 Возвращает FCbField(FCbObjectView::AsFieldView(), *this)
```

<a id="sym-1229335"></a>

## FCbObject::AsField

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1422 · function

```
FCbField FCbObject::AsField()
```

AST · строки 1422–1422

```
1422 Возвращает FCbField(FCbObjectView::AsFieldView(), MoveTemp(*this))
```

<a id="sym-1229336"></a>

## FCbObject::GetBuffer

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1425 · prototype

```
FCompositeBuffer FCbObject::GetBuffer() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202560)

Комментарий исходника

```
Returns a buffer that contains the object as it would be serialized by CopyTo.
```

<a id="sym-1229337"></a>

## FCbField::AsObject

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1430 · function

```
FCbObject FCbField::AsObject()
```

AST · строки 1430–1434

```
1432 Объявляет — const FCbObjectView View = AsObjectView();
1433 Возвращает !HasError() ? FCbObject(View, *this) : FCbObject()
```

<a id="sym-1229338"></a>

## FCbField::AsObject

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1436 · function

```
FCbObject FCbField::AsObject()
```

AST · строки 1436–1440

```
1438 Объявляет — const FCbObjectView View = AsObjectView();
1439 Возвращает !HasError() ? FCbObject(View, MoveTemp(*this)) : FCbObject()
```

<a id="sym-1229339"></a>

## FCbField::AsArray

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1442 · function

```
FCbArray FCbField::AsArray()
```

AST · строки 1442–1446

```
1444 Объявляет — const FCbArrayView View = AsArrayView();
1445 Возвращает !HasError() ? FCbArray(View, *this) : FCbArray()
```

<a id="sym-1229340"></a>

## FCbField::AsArray

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1448 · function

```
FCbArray FCbField::AsArray()
```

AST · строки 1448–1452

```
1450 Объявляет — const FCbArrayView View = AsArrayView();
1451 Возвращает !HasError() ? FCbArray(View, MoveTemp(*this)) : FCbArray()
```

<a id="sym-1229341"></a>

## FCbField::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1454 · function

```
FSharedBuffer FCbField::AsBinary(const FSharedBuffer & Default)
```

AST · строки 1454–1458

```
1456 Объявляет — const FMemoryView View = AsBinaryView();
1457 Возвращает !HasError() ? FSharedBuffer::MakeView(View, GetOuterBuffer()) : Default
```

<a id="sym-1229342"></a>

## FCbField::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1460 · function

```
FSharedBuffer FCbField::AsBinary(const FSharedBuffer & Default)
```

AST · строки 1460–1464

```
1462 Объявляет — const FMemoryView View = AsBinaryView();
1463 Возвращает !HasError() ? FSharedBuffer::MakeView(View, MoveTemp(*this).GetOuterBuffer()) : Default
```

<a id="sym-1229343"></a>

## UE::CompactBinary::Private::ReferenceDebugTypes

Source/Runtime/Core/Public/Serialization/CompactBinary.h, строка 1499 · prototype

```
void UE::CompactBinary::Private::ReferenceDebugTypes(FDebugCb *,FDebugCbObject *,FDebugCbUniformObject *,FDebugCbArray *,FDebugCbUniformArray *,FDebugCbBinary *,FDebugCbString *,FDebugCbIntegerPositive *,FDebugCbIntegerNegative *,FDebugCbFloat32 *,FDebugCbFloat64 *,FDebugCbObjectAttachment *,FDebugCbBinaryAttachment *,FDebugCbHash *,FDebugCbUuid *,FDebugCbDateTime *,FDebugCbTimeSpan *,FDebugCbObjectId *,FDebugCbCustomById *,FDebugCbCustomByName *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1229344"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryContainerSerialization.h, строка 10 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const TTuple<Types...> & Tuple)
```

Границы Ctags · строки 10–16

```
12 Вызывает Writer.BeginArray()
13 Вызывает VisitTupleElements([&Writer](auto&& ElementValue) { Writer << ElementValue; }, Tuple)
14 Вызывает Writer.EndArray()
15 Возвращает Writer
```

<a id="sym-1229345"></a>

## operator <<::__anon3d44acce0102

Source/Runtime/Core/Public/Serialization/CompactBinaryContainerSerialization.h, строка 13 · function

```
operator <<::__anon3d44acce0102(auto&& ElementValue)
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [&Writer]
13 Операция — Writer << ElementValue
```

<a id="sym-1229346"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryContainerSerialization.h, строка 19 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,TTuple<Types...> & Tuple)
```

AST · строки 19–31

```
21 Объявляет — bool bOk = Field.AsArrayView().Num() == sizeof...(Types);
22 Объявляет — FCbFieldViewIterator ElementIterator = Field.CreateViewIterator();
24 Вызывает VisitTupleElements([&ElementIterator, &bOk](auto&& ElementValue) { bOk = LoadFromCompactBinary(ElementIterator++, ElementValue) & bOk; }, Tuple )
30 Возвращает bOk
```

<a id="sym-1229347"></a>

## LoadFromCompactBinary::__anon3d44acce0202

Source/Runtime/Core/Public/Serialization/CompactBinaryContainerSerialization.h, строка 25 · function

```
LoadFromCompactBinary::__anon3d44acce0202(auto&& ElementValue)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&ElementIterator, &bOk]
26 Записывает в bOk значение LoadFromCompactBinary(ElementIterator++, ElementValue) & bOk
```

<a id="sym-1229348"></a>

## FCbAttachment::FObjectValue::FObjectValue

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 44 · prototype

```
FCbAttachment::FObjectValue::FObjectValue(FCbObject && Object,const FIoHash * Hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1229349"></a>

## FCbAttachment::FBinaryValue::FBinaryValue

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 53 · function

```
FCbAttachment::FBinaryValue::FBinaryValue(BufferType && InBuffer)
```

AST · строки 53–57

```
54 Инициализирует — : Buffer(Forward<BufferType>(InBuffer).MakeOwned()) , Hash(FIoHash::HashBuffer(Buffer))
56 Пустое тело функции.
```

<a id="sym-1229350"></a>

## FCbAttachment::FBinaryValue::FBinaryValue

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 60 · function

```
FCbAttachment::FBinaryValue::FBinaryValue(BufferType && InBuffer,const FIoHash & InHash)
```

AST · строки 60–65

```
61 Инициализирует — : Buffer(Forward<BufferType>(InBuffer).MakeOwned()) , Hash(InHash)
64 Вызывает checkSlow(Hash == FIoHash::HashBuffer(Buffer))
```

<a id="sym-1229351"></a>

## FCbAttachment::FCompressedBinaryValue::FCompressedBinaryValue

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 74 · function

```
FCbAttachment::FCompressedBinaryValue::FCompressedBinaryValue(BufferType && InBuffer)
```

AST · строки 74–78

```
75 Инициализирует — : Buffer(Forward<BufferType>(InBuffer).MakeOwned()) , Hash(Buffer.GetRawHash())
77 Пустое тело функции.
```

<a id="sym-1229352"></a>

## FCbAttachment::FCompressedBinaryValue::FCompressedBinaryValue

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 81 · function

```
FCbAttachment::FCompressedBinaryValue::FCompressedBinaryValue(BufferType && InBuffer,const FIoHash & InHash)
```

AST · строки 81–85

```
82 Инициализирует — : Buffer(Forward<BufferType>(InBuffer).MakeOwned()) , Hash(InHash)
84 Пустое тело функции.
```

<a id="sym-1229353"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 89 · function

```
FCbAttachment::FCbAttachment(TInPlaceType<FBinaryValue>,ArgTypes &&...Args)
```

AST · строки 89–96

```
90 Инициализирует — : Value(TInPlaceType<FBinaryValue>(), Forward<ArgTypes>(Args)...)
92 Если (Value.Get<FBinaryValue>().Buffer.IsNull())
94   Вызывает Value.Emplace<TYPE_OF_NULLPTR>()
```

<a id="sym-1229354"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 100 · prototype

```
FCbAttachment::FCbAttachment()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229355"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 103 · function

```
FCbAttachment::FCbAttachment(const FCbObject & InValue)
```

AST · строки 103–104

```
104 Инициализирует — : Value(TInPlaceType<FObjectValue>(), FCbObject(InValue), nullptr)
104 Пустое тело функции.
```

<a id="sym-1229356"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 105 · function

```
FCbAttachment::FCbAttachment(FCbObject && InValue)
```

AST · строки 105–106

```
106 Инициализирует — : Value(TInPlaceType<FObjectValue>(), MoveTemp(InValue), nullptr)
106 Пустое тело функции.
```

<a id="sym-1229357"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 107 · function

```
FCbAttachment::FCbAttachment(const FCbObject & InValue,const FIoHash & Hash)
```

AST · строки 107–108

```
108 Инициализирует — : Value(TInPlaceType<FObjectValue>(), FCbObject(InValue), &Hash)
108 Пустое тело функции.
```

<a id="sym-1229358"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 109 · function

```
FCbAttachment::FCbAttachment(FCbObject && InValue,const FIoHash & Hash)
```

AST · строки 109–110

```
110 Инициализирует — : Value(TInPlaceType<FObjectValue>(), MoveTemp(InValue), &Hash)
110 Пустое тело функции.
```

<a id="sym-1229359"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 114 · function

```
FCbAttachment::FCbAttachment(BufferType && InValue)
```

AST · строки 114–115

```
115 Инициализирует — : FCbAttachment(TInPlaceType<FBinaryValue>(), Forward<BufferType>(InValue).MakeOwned())
115 Пустое тело функции.
```

<a id="sym-1229360"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 117 · function

```
FCbAttachment::FCbAttachment(BufferType && InValue,const FIoHash & InHash)
```

AST · строки 117–118

```
118 Инициализирует — : FCbAttachment(TInPlaceType<FBinaryValue>(), Forward<BufferType>(InValue).MakeOwned(), InHash)
118 Пустое тело функции.
```

<a id="sym-1229361"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 121 · function

```
FCbAttachment::FCbAttachment(const FCompressedBuffer & InValue)
```

AST · строки 121–128

```
122 Инициализирует — : Value(TInPlaceType<FCompressedBinaryValue>(), InValue)
124 Если (Value.Get<FCompressedBinaryValue>().Buffer.IsNull())
126   Вызывает Value.Emplace<TYPE_OF_NULLPTR>()
```

<a id="sym-1229362"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 130 · function

```
UE_INTERNAL FCbAttachment::FCbAttachment(const FCompressedBuffer & InValue,const FIoHash & Hash)
```

Границы Ctags · строки 130–137

```
133 Если (Value.Get<FCompressedBinaryValue>().Buffer.IsNull())
135   Вызывает Value.Emplace<TYPE_OF_NULLPTR>()
```

<a id="sym-1229363"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 139 · function

```
FCbAttachment::FCbAttachment(FCompressedBuffer && InValue)
```

AST · строки 139–146

```
140 Инициализирует — : Value(TInPlaceType<FCompressedBinaryValue>(), InValue)
142 Если (Value.Get<FCompressedBinaryValue>().Buffer.IsNull())
144   Вызывает Value.Emplace<TYPE_OF_NULLPTR>()
```

<a id="sym-1229364"></a>

## FCbAttachment::FCbAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 148 · function

```
UE_INTERNAL FCbAttachment::FCbAttachment(FCompressedBuffer && InValue,const FIoHash & Hash)
```

Границы Ctags · строки 148–155

```
151 Если (Value.Get<FCompressedBinaryValue>().Buffer.IsNull())
153   Вызывает Value.Emplace<TYPE_OF_NULLPTR>()
```

<a id="sym-1229365"></a>

## FCbAttachment::Reset

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 158 · function

```
void FCbAttachment::Reset()
```

AST · строки 158–158

```
158 Записывает в *this значение FCbAttachment()
```

<a id="sym-1229366"></a>

## FCbAttachment::AsObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 161 · prototype

```
FCbObject FCbAttachment::AsObject() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229415)

Комментарий исходника

```
Access the attachment as an object. Defaults to an empty object on error.
```

<a id="sym-1229367"></a>

## FCbAttachment::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 164 · prototype

```
FSharedBuffer FCbAttachment::AsBinary() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229416)

Комментарий исходника

```
Access the attachment as raw binary in a single contiguous buffer. Defaults to a null buffer on error.
```

<a id="sym-1229368"></a>

## FCbAttachment::AsCompositeBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 167 · prototype

```
const FCompositeBuffer & FCbAttachment::AsCompositeBinary() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229417)

Комментарий исходника

```
Access the attachment as raw binary. Defaults to a null buffer on error.
```

<a id="sym-1229369"></a>

## FCbAttachment::AsCompressedBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 170 · prototype

```
const FCompressedBuffer & FCbAttachment::AsCompressedBinary() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229418)

Комментарий исходника

```
Access the attachment as compressed binary. Defaults to a null buffer on error.
```

<a id="sym-1229370"></a>

## FCbAttachment::operator bool

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 173 · function

```
FCbAttachment::operator bool() const
```

Границы Ctags · строки 173–173

```
173 Возвращает !IsNull()
```

<a id="sym-1229371"></a>

## FCbAttachment::IsNull

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 176 · function

```
bool FCbAttachment::IsNull() const
```

AST · строки 176–176

```
176 Возвращает Value.IsType<TYPE_OF_NULLPTR>()
```

<a id="sym-1229372"></a>

## FCbAttachment::IsObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 179 · function

```
bool FCbAttachment::IsObject() const
```

AST · строки 179–179

```
179 Возвращает Value.IsType<FObjectValue>()
```

<a id="sym-1229373"></a>

## FCbAttachment::IsBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 182 · function

```
bool FCbAttachment::IsBinary() const
```

AST · строки 182–182

```
182 Возвращает Value.IsType<FBinaryValue>()
```

<a id="sym-1229374"></a>

## FCbAttachment::IsCompressedBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 185 · function

```
bool FCbAttachment::IsCompressedBinary() const
```

AST · строки 185–185

```
185 Возвращает Value.IsType<FCompressedBinaryValue>()
```

<a id="sym-1229375"></a>

## FCbAttachment::GetHash

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 188 · prototype

```
FIoHash FCbAttachment::GetHash() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202564)

Комментарий исходника

```
Returns the hash of the attachment value.
```

<a id="sym-1229376"></a>

## FCbAttachment::operator ==

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 191 · function

```
bool FCbAttachment::operator ==(const FCbAttachment & Attachment) const
```

AST · строки 191–191

```
191 Возвращает GetHash() == Attachment.GetHash()
```

<a id="sym-1229377"></a>

## FCbAttachment::operator !=

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 192 · function

```
bool FCbAttachment::operator !=(const FCbAttachment & Attachment) const
```

AST · строки 192–192

```
192 Возвращает GetHash() != Attachment.GetHash()
```

<a id="sym-1229378"></a>

## FCbAttachment::operator <

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 193 · function

```
bool FCbAttachment::operator <(const FCbAttachment & Attachment) const
```

AST · строки 193–193

```
193 Возвращает GetHash() < Attachment.GetHash()
```

<a id="sym-1229379"></a>

## FCbAttachment::TryLoad

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 202 · prototype

```
bool FCbAttachment::TryLoad(FCbFieldIterator & Fields)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202565)

Комментарий исходника

```
Load the attachment from compact binary as written by Save.

The attachment references the input iterator if it is owned, and otherwise clones the value.

The iterator is advanced as attachment fields are consumed from it.
```

<a id="sym-1229380"></a>

## FCbAttachment::TryLoad

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 213 · prototype

```
bool FCbAttachment::TryLoad(FArchive & Ar,FCbBufferAllocator Allocator=FUniqueBuffer::Alloc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202566)

Комментарий исходника

```
Load the attachment from compact binary as written by Save.

The attachments value will be loaded into an owned buffer.

@param Ar Archive to read the attachment from. An error state is set on failure.
@param Allocator Allocator for the attachment value buffer.
@note Allocated buffers will be cloned if they are not owned.
```

<a id="sym-1229381"></a>

## FCbAttachment::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 216 · prototype

```
void FCbAttachment::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202567)

Комментарий исходника

```
Save the attachment into the writer as a stream of compact binary fields.
```

<a id="sym-1229382"></a>

## FCbAttachment::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 219 · prototype

```
void FCbAttachment::Save(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202568)

Комментарий исходника

```
Save the attachment into the archive as a stream of compact binary fields.
```

<a id="sym-1229383"></a>

## GetTypeHash

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 226 · function

```
uint32 GetTypeHash(const FCbAttachment & Attachment)
```

AST · строки 226–229

```
228 Возвращает GetTypeHash(Attachment.GetHash())
```

<a id="sym-1229384"></a>

## FCbPackage::FCbPackage

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 266 · prototype

```
FCbPackage::FCbPackage()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229385"></a>

## FCbPackage::FCbPackage

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 273 · function

```
FCbPackage::FCbPackage(FCbObject InObject)
```

AST · строки 273–276

```
275 Вызывает SetObject(MoveTemp(InObject))
```

<a id="sym-1229386"></a>

## FCbPackage::FCbPackage

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 284 · function

```
FCbPackage::FCbPackage(FCbObject InObject,FAttachmentResolver InResolver)
```

AST · строки 284–287

```
286 Вызывает SetObject(MoveTemp(InObject), InResolver)
```

<a id="sym-1229387"></a>

## FCbPackage::FCbPackage

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 295 · function

```
FCbPackage::FCbPackage(FCbObject InObject,const FIoHash & InObjectHash)
```

AST · строки 295–298

```
297 Вызывает SetObject(MoveTemp(InObject), InObjectHash)
```

<a id="sym-1229388"></a>

## FCbPackage::FCbPackage

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 307 · function

```
FCbPackage::FCbPackage(FCbObject InObject,const FIoHash & InObjectHash,FAttachmentResolver InResolver)
```

AST · строки 307–310

```
309 Вызывает SetObject(MoveTemp(InObject), InObjectHash, InResolver)
```

<a id="sym-1229389"></a>

## FCbPackage::Reset

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 313 · function

```
void FCbPackage::Reset()
```

AST · строки 313–313

```
313 Записывает в *this значение FCbPackage()
```

<a id="sym-1229390"></a>

## FCbPackage::operator bool

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 316 · function

```
FCbPackage::operator bool() const
```

Границы Ctags · строки 316–316

```
316 Возвращает !IsNull()
```

<a id="sym-1229391"></a>

## FCbPackage::IsNull

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 319 · function

```
bool FCbPackage::IsNull() const
```

AST · строки 319–319

```
319 Возвращает !Object && Attachments.IsEmpty()
```

<a id="sym-1229392"></a>

## FCbPackage::GetObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 322 · function

```
const FCbObject & FCbPackage::GetObject() const
```

Границы Ctags · строки 322–322

```
322 Возвращает Object
```

<a id="sym-1229393"></a>

## FCbPackage::GetObjectHash

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 325 · function

```
const FIoHash & FCbPackage::GetObjectHash() const
```

Границы Ctags · строки 325–325

```
325 Возвращает ObjectHash
```

<a id="sym-1229394"></a>

## FCbPackage::SetObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 332 · function

```
void FCbPackage::SetObject(FCbObject InObject)
```

AST · строки 332–335

```
334 Вызывает SetObject(MoveTemp(InObject), nullptr, nullptr)
```

<a id="sym-1229395"></a>

## FCbPackage::SetObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 343 · function

```
void FCbPackage::SetObject(FCbObject InObject,FAttachmentResolver InResolver)
```

AST · строки 343–346

```
345 Вызывает SetObject(MoveTemp(InObject), nullptr, &InResolver)
```

<a id="sym-1229396"></a>

## FCbPackage::SetObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 354 · function

```
void FCbPackage::SetObject(FCbObject InObject,const FIoHash & InObjectHash)
```

AST · строки 354–357

```
356 Вызывает SetObject(MoveTemp(InObject), &InObjectHash, nullptr)
```

<a id="sym-1229397"></a>

## FCbPackage::SetObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 366 · function

```
void FCbPackage::SetObject(FCbObject InObject,const FIoHash & InObjectHash,FAttachmentResolver InResolver)
```

AST · строки 366–369

```
368 Вызывает SetObject(MoveTemp(InObject), &InObjectHash, &InResolver)
```

<a id="sym-1229398"></a>

## FCbPackage::GetAttachments

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 372 · function

```
TConstArrayView<FCbAttachment> FCbPackage::GetAttachments() const
```

AST · строки 372–372

```
372 Возвращает Attachments
```

<a id="sym-1229399"></a>

## FCbPackage::FindAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 380 · prototype

```
const FCbAttachment * FCbPackage::FindAttachment(const FIoHash & Hash) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202573)

Комментарий исходника

```
Find an attachment by its hash.

@return The attachment, or null if the attachment is not found.
@note The returned pointer is only valid until the attachments on this package are modified.
```

<a id="sym-1229400"></a>

## FCbPackage::FindAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 383 · function

```
const FCbAttachment * FCbPackage::FindAttachment(const FCbAttachment & Attachment) const
```

AST · строки 383–386

```
385 Возвращает FindAttachment(Attachment.GetHash())
```

<a id="sym-1229401"></a>

## FCbPackage::AddAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 389 · function

```
void FCbPackage::AddAttachment(const FCbAttachment & Attachment)
```

Передаёт управление AddAttachment с аргументами Attachment, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает AddAttachment(Attachment, nullptr)
```

<a id="sym-1229402"></a>

## FCbPackage::AddAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 395 · function

```
void FCbPackage::AddAttachment(const FCbAttachment & Attachment,FAttachmentResolver Resolver)
```

Передаёт управление AddAttachment с аргументами Attachment, &Resolver. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает AddAttachment(Attachment, &Resolver)
```

<a id="sym-1229403"></a>

## FCbPackage::RemoveAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 405 · prototype

```
int32 FCbPackage::RemoveAttachment(const FIoHash & Hash)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202571)

Комментарий исходника

```
Remove an attachment by hash.

@return Number of attachments removed, which will be either 0 or 1.
```

<a id="sym-1229404"></a>

## FCbPackage::RemoveAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 406 · function

```
int32 FCbPackage::RemoveAttachment(const FCbAttachment & Attachment)
```

AST · строки 406–406

```
406 Возвращает RemoveAttachment(Attachment.GetHash())
```

<a id="sym-1229405"></a>

## FCbPackage::Equals

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 409 · prototype

```
bool FCbPackage::Equals(const FCbPackage & Package) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202572)

Комментарий исходника

```
Compares packages by their object and attachment hashes.
```

<a id="sym-1229406"></a>

## FCbPackage::operator ==

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 410 · function

```
bool FCbPackage::operator ==(const FCbPackage & Package) const
```

Возвращает результат Equals с аргументами Package. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает Equals(Package)
```

<a id="sym-1229407"></a>

## FCbPackage::operator !=

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 411 · function

```
bool FCbPackage::operator !=(const FCbPackage & Package) const
```

AST · строки 411–411

```
411 Возвращает !Equals(Package)
```

<a id="sym-1229408"></a>

## FCbPackage::TryLoad

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 421 · prototype

```
bool FCbPackage::TryLoad(FCbFieldIterator & Fields)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202576)

Комментарий исходника

```
Load the object and attachments from compact binary as written by Save.

The object and attachments reference the input iterator, if it is owned, and otherwise clones
the object and attachments individually to make owned copies.

The iterator is advanced as object and attachment fields are consumed from it.
```

<a id="sym-1229409"></a>

## FCbPackage::TryLoad

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 432 · prototype

```
bool FCbPackage::TryLoad(FArchive & Ar,FCbBufferAllocator Allocator=FUniqueBuffer::Alloc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202577)

Комментарий исходника

```
Load the object and attachments from compact binary as written by Save.

The object and attachments will be individually loaded into owned buffers.

@param Ar Archive to read the package from. An error state is set on failure.
@param Allocator Allocator for object and attachment buffers.
@note Allocated buffers will be cloned if they are not owned.
```

<a id="sym-1229410"></a>

## FCbPackage::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 435 · prototype

```
void FCbPackage::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202578)

Комментарий исходника

```
Save the object and attachments into the writer as a stream of compact binary fields.
```

<a id="sym-1229411"></a>

## FCbPackage::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 438 · prototype

```
void FCbPackage::Save(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202579)

Комментарий исходника

```
Save the object and attachments into the archive as a stream of compact binary fields.
```

<a id="sym-1229412"></a>

## FCbPackage::SetObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 441 · prototype

```
void FCbPackage::SetObject(FCbObject Object,const FIoHash * Hash,FAttachmentResolver * Resolver)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202569)

<a id="sym-1229413"></a>

## FCbPackage::AddAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 442 · prototype

```
void FCbPackage::AddAttachment(const FCbAttachment & Attachment,FAttachmentResolver * Resolver)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202570)

<a id="sym-1229414"></a>

## FCbPackage::GatherAttachments

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 444 · prototype

```
void FCbPackage::GatherAttachments(const FCbObject & Object,FAttachmentResolver Resolver)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202574)

<a id="sym-1229415"></a>

## FCbAttachment::AsObject

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 454 · function

```
FCbObject FCbAttachment::AsObject() const
```

AST · строки 454–461

```
456 Если (const FObjectValue* ObjectValue = Value.TryGet<FObjectValue>())
458   Возвращает ObjectValue->Object
460 Возвращает FCbObject()
```

<a id="sym-1229416"></a>

## FCbAttachment::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 463 · function

```
FSharedBuffer FCbAttachment::AsBinary() const
```

AST · строки 463–470

```
465 Если (const FBinaryValue* BinaryValue = Value.TryGet<FBinaryValue>())
467   Возвращает BinaryValue->Buffer.ToShared()
469 Возвращает FSharedBuffer()
```

<a id="sym-1229417"></a>

## FCbAttachment::AsCompositeBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 472 · function

```
const FCompositeBuffer & FCbAttachment::AsCompositeBinary() const
```

Границы Ctags · строки 472–479

```
474 Если (const FBinaryValue* BinaryValue = Value.TryGet<FBinaryValue>())
476   Возвращает BinaryValue->Buffer
478 Возвращает FCompositeBuffer::Null
```

<a id="sym-1229418"></a>

## FCbAttachment::AsCompressedBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryPackage.h, строка 481 · function

```
const FCompressedBuffer & FCbAttachment::AsCompressedBinary() const
```

Границы Ctags · строки 481–488

```
483 Если (const FCompressedBinaryValue* CompressedBuffer = Value.TryGet<FCompressedBinaryValue>())
485   Возвращает CompressedBuffer->Buffer
487 Возвращает FCompressedBuffer::Null
```

<a id="sym-1229419"></a>

## UE::Serialization::Private::LogFieldTooLargeForArrayWarning

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 27 · prototype

```
void UE::Serialization::Private::LogFieldTooLargeForArrayWarning(uint64 ArraySize)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202583)

Комментарий исходника

```
Utility for logging problems with FCbField. For internal use only
```

<a id="sym-1229420"></a>

## MeasureCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 47 · prototype

```
uint64 MeasureCompactBinary(FMemoryView View,ECbFieldType Type=ECbFieldType::HasFieldType)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202584)

Комментарий исходника

```
Determine the size in bytes of the compact binary field at the start of the view.

This may be called on an incomplete or invalid field, in which case the returned size is zero.
A size can always be extracted from a valid field with no name if a view of at least the first
10 bytes is provided, regardless of field size. For fields with names, the size of view needed
to calculate a size is at most 10 + MaxNameLen + MeasureVarUInt(MaxNameLen).

This function can be used when streaming a field, for example, to determine the size of buffer
to fill before attempting to construct a field from it.

@param View A memory view that may contain the start of a field.
@param Type HasFieldType means that View contains the type. Otherwise, use the given type.
```

<a id="sym-1229421"></a>

## TryMeasureCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 65 · prototype

```
bool TryMeasureCompactBinary(FMemoryView InView,ECbFieldType & OutType,uint64 & OutSize,ECbFieldType InType=ECbFieldType::HasFieldType)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202585)

Комментарий исходника

```
Try to determine the type and size of the compact binary field at the start of the view.

This may be called on an incomplete or invalid field, in which case it will return false, with
OutSize being 0 for invalid fields, otherwise the minimum view size necessary to make progress
in measuring the field on the next call to this function.

@note A return of true from this function does not indicate that the entire field is valid.

@param InView A memory view that may contain the start of a field.
@param OutType The type (with flags) of the field. None is written until a value is available.
@param OutSize The total field size for a return of true, 0 for invalid fields, or the size to
               make progress in measuring the field on the next call to this function.
@param InType HasFieldType means that InView contains the type. Otherwise, use the given type.
@return true if the size of the field was determined, otherwise false.
```

<a id="sym-1229422"></a>

## LoadCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 84 · prototype

```
FCbField LoadCompactBinary(FArchive & Ar,FCbBufferAllocator Allocator=FUniqueBuffer::Alloc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202586)

Комментарий исходника

```
Load a compact binary field from an archive.

The field may be an array or an object, which the caller can convert to by using AsArray or
AsObject as appropriate. The buffer allocator is called to provide the buffer for the field
to load into once its size has been determined. Validated with ECbValidateMode::Default.

@param Ar Archive to read the field from. An error state is set on failure.
@param Allocator Allocator for the buffer that the field is loaded into.
@return A field with a reference to the allocated buffer, or a default field on failure.
```

<a id="sym-1229423"></a>

## LoadCompactBinaryView

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 86 · prototype

```
FCbFieldView LoadCompactBinaryView(FArchive & Ar,FCbMemoryAllocator Allocator)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202588)

Комментарий исходника

```
Load a compact binary field view from an archive. Allocator must manage lifetime.
```

<a id="sym-1229424"></a>

## LoadAndValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 100 · prototype

```
FCbField LoadAndValidateCompactBinary(FArchive & Ar,FCbBufferAllocator Allocator,ECbValidateMode ValidateMode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202587)

Комментарий исходника

```
Load a compact binary field from an archive.

The field may be an array or an object, which the caller can convert to by using AsArray or
AsObject as appropriate. The buffer allocator is called to provide the buffer for the field
to load into once its size has been determined.

@param Ar Archive to read the field from. An error state is set on failure.
@param Allocator Allocator for the buffer that the field is loaded into. May be FUniqueBuffer::Alloc.
@param ValidateMode Validation mode in which to validate the loaded field. May be None.
@return A field with a reference to the allocated buffer, or a default field on failure.
```

<a id="sym-1229425"></a>

## LoadAndValidateCompactBinaryView

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 102 · prototype

```
FCbFieldView LoadAndValidateCompactBinaryView(FArchive & Ar,FCbMemoryAllocator Allocator,ECbValidateMode ValidateMode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202589)

Комментарий исходника

```
Load a compact binary field view from an archive. Allocator must manage lifetime.
```

<a id="sym-1229426"></a>

## SaveCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 105 · prototype

```
void SaveCompactBinary(FArchive & Ar,const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202590)

Комментарий исходника

```
Save a compact binary value to an archive.
```

<a id="sym-1229427"></a>

## SaveCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 106 · prototype

```
void SaveCompactBinary(FArchive & Ar,const FCbArrayView & Array)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202591)

<a id="sym-1229428"></a>

## SaveCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 107 · prototype

```
void SaveCompactBinary(FArchive & Ar,const FCbObjectView & Object)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202592)

<a id="sym-1229429"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 110 · prototype

```
FArchive & operator <<(FArchive & Ar,FCbField & Field)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202594)

Комментарий исходника

```
Serialize a compact binary value to/from an archive.
```

<a id="sym-1229430"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 111 · prototype

```
FArchive & operator <<(FArchive & Ar,FCbArray & Array)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202595)

<a id="sym-1229431"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 112 · prototype

```
FArchive & operator <<(FArchive & Ar,FCbObject & Object)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202597)

<a id="sym-1229432"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 125 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FUtf8StringBuilderBase & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202599)

<a id="sym-1229433"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 126 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FWideStringBuilderBase & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202600)

<a id="sym-1229434"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 127 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::FUtf8SharedString & OutString)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202601)

<a id="sym-1229435"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 128 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,UE::FWideSharedString & OutString)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202602)

<a id="sym-1229436"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 129 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FUtf8String & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202603)

<a id="sym-1229437"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 130 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FWideString & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202604)

<a id="sym-1229438"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 131 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FName & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202605)

<a id="sym-1229439"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 133 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,int8 & OutValue,const int8 Default=0)
```

AST · строки 133–137

```
135 Записывает в OutValue значение Field.AsInt8(Default)
136 Возвращает !Field.HasError()
```

<a id="sym-1229440"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 139 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,int16 & OutValue,const int16 Default=0)
```

AST · строки 139–143

```
141 Записывает в OutValue значение Field.AsInt16(Default)
142 Возвращает !Field.HasError()
```

<a id="sym-1229441"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 145 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,int32 & OutValue,const int32 Default=0)
```

AST · строки 145–149

```
147 Записывает в OutValue значение Field.AsInt32(Default)
148 Возвращает !Field.HasError()
```

<a id="sym-1229442"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 151 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,int64 & OutValue,const int64 Default=0)
```

AST · строки 151–155

```
153 Записывает в OutValue значение Field.AsInt64(Default)
154 Возвращает !Field.HasError()
```

<a id="sym-1229443"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 157 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,uint8 & OutValue,const uint8 Default=0)
```

AST · строки 157–161

```
159 Записывает в OutValue значение Field.AsUInt8(Default)
160 Возвращает !Field.HasError()
```

<a id="sym-1229444"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 163 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,uint16 & OutValue,const uint16 Default=0)
```

AST · строки 163–167

```
165 Записывает в OutValue значение Field.AsUInt16(Default)
166 Возвращает !Field.HasError()
```

<a id="sym-1229445"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 169 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,uint32 & OutValue,const uint32 Default=0)
```

AST · строки 169–173

```
171 Записывает в OutValue значение Field.AsUInt32(Default)
172 Возвращает !Field.HasError()
```

<a id="sym-1229446"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 175 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,uint64 & OutValue,const uint64 Default=0)
```

AST · строки 175–179

```
177 Записывает в OutValue значение Field.AsUInt64(Default)
178 Возвращает !Field.HasError()
```

<a id="sym-1229447"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 181 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,float & OutValue,const float Default=0.0f)
```

AST · строки 181–185

```
183 Записывает в OutValue значение Field.AsFloat(Default)
184 Возвращает !Field.HasError()
```

<a id="sym-1229448"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 187 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,double & OutValue,const double Default=0.0)
```

AST · строки 187–191

```
189 Записывает в OutValue значение Field.AsDouble(Default)
190 Возвращает !Field.HasError()
```

<a id="sym-1229449"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 193 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,bool & OutValue,const bool Default=false)
```

AST · строки 193–197

```
195 Записывает в OutValue значение Field.AsBool(Default)
196 Возвращает !Field.HasError()
```

<a id="sym-1229450"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 199 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FIoHash & OutValue,const FIoHash & Default=FIoHash ())
```

AST · строки 199–203

```
201 Записывает в OutValue значение Field.AsHash(Default)
202 Возвращает !Field.HasError()
```

<a id="sym-1229451"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 205 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FGuid & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202606)

<a id="sym-1229452"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 206 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FGuid & OutValue,const FGuid & Default)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202607)

<a id="sym-1229453"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 208 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FDateTime & OutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202608)

<a id="sym-1229454"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 209 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FDateTime & OutValue,FDateTime Default)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202609)

<a id="sym-1229455"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 211 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FCbObjectId & OutValue,const FCbObjectId & Default=FCbObjectId ())
```

AST · строки 211–215

```
213 Записывает в OutValue значение Field.AsObjectId(Default)
214 Возвращает !Field.HasError()
```

<a id="sym-1229456"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 218 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,TArray<T,Allocator> & OutValue)
```

AST · строки 218–236

```
220 Объявляет — const uint64 Size = Field.AsArrayView().Num();
221 Если (Size <= MAX_int32)
223   Вызывает OutValue.Reset((int32)Size)
224   Объявляет — bool bOk = !Field.HasError();
225   Перебор — for (const FCbFieldView& ElementField : Field)
227     Обновляет bOk операцией &= с LoadFromCompactBinary(ElementField, OutValue.Emplace_GetRef())
229   Возвращает bOk
231 Иначе
233   Вызывает UE::Serialization::Private::LogFieldTooLargeForArrayWarning(Size)
234   Возвращает false
```

<a id="sym-1229457"></a>

## CompactBinaryToJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 241 · prototype

```
void CompactBinaryToJson(const FCbFieldView & Field,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202616)

Комментарий исходника

```
Convert the compact binary to JSON in a multi-line format with indentation.
```

<a id="sym-1229458"></a>

## CompactBinaryToJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 242 · prototype

```
void CompactBinaryToJson(const FCbFieldView & Field,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202617)

<a id="sym-1229459"></a>

## CompactBinaryToJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 243 · prototype

```
void CompactBinaryToJson(const FCbArrayView & Array,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202618)

<a id="sym-1229460"></a>

## CompactBinaryToJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 244 · prototype

```
void CompactBinaryToJson(const FCbArrayView & Array,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202619)

<a id="sym-1229461"></a>

## CompactBinaryToJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 245 · prototype

```
void CompactBinaryToJson(const FCbObjectView & Object,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202620)

<a id="sym-1229462"></a>

## CompactBinaryToJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 246 · prototype

```
void CompactBinaryToJson(const FCbObjectView & Object,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202621)

<a id="sym-1229463"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 249 · prototype

```
void CompactBinaryToCompactJson(const FCbFieldView & Field,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202622)

Комментарий исходника

```
Convert the compact binary to JSON in a compact format with no added whitespace.
```

<a id="sym-1229464"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 250 · prototype

```
void CompactBinaryToCompactJson(const FCbFieldView & Field,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202623)

<a id="sym-1229465"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 251 · prototype

```
void CompactBinaryToCompactJson(const FCbArrayView & Array,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202624)

<a id="sym-1229466"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 252 · prototype

```
void CompactBinaryToCompactJson(const FCbArrayView & Array,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202625)

<a id="sym-1229467"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 253 · prototype

```
void CompactBinaryToCompactJson(const FCbObjectView & Object,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202626)

<a id="sym-1229468"></a>

## CompactBinaryToCompactJson

Source/Runtime/Core/Public/Serialization/CompactBinarySerialization.h, строка 254 · prototype

```
void CompactBinaryToCompactJson(const FCbObjectView & Object,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202627)

<a id="sym-1229469"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 72 · prototype

```
ENUM_CLASS_FLAGS(ECbValidateMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1229470"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 132 · prototype

```
ENUM_CLASS_FLAGS(ECbValidateError)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1229471"></a>

## ValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 150 · prototype

```
ECbValidateError ValidateCompactBinary(FMemoryView View,ECbValidateMode Mode,ECbFieldType Type=ECbFieldType::HasFieldType)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202647)

Комментарий исходника

```
Validate the compact binary data for one field in the view as specified by the mode flags.

Only one top-level field is processed from the view, and validation recurses into any array or
object within that field. To validate multiple consecutive top-level fields, call the function
once for each top-level field. If the given view might contain multiple top-level fields, then
either exclude the Padding flag from the Mode or use MeasureCompactBinary to break up the view
into its constituent fields before validating.

@param View A memory view containing at least one top-level field.
@param Mode A combination of the flags for the types of validation to perform.
@param Type HasFieldType means that View contains the type. Otherwise, use the given type.
@return None on success, otherwise the flags for the types of errors that were detected.
```

<a id="sym-1229472"></a>

## ValidateCompactBinaryRange

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 161 · prototype

```
ECbValidateError ValidateCompactBinaryRange(FMemoryView View,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202648)

Комментарий исходника

```
Validate the compact binary data for every field in the view as specified by the mode flags.

This function expects the entire view to contain fields. Any trailing region of the view which
does not contain a valid field will produce an OutOfBounds or InvalidType error instead of the
Padding error that would be produced by the single field validation function.

@see ValidateCompactBinary
```

<a id="sym-1229473"></a>

## ValidateCompactBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 175 · prototype

```
ECbValidateError ValidateCompactBinaryAttachment(FMemoryView View,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202649)

Комментарий исходника

```
Validate the compact binary attachment pointed to by the view as specified by the mode flags.

The attachment is validated with ValidateCompactBinary by using the validation mode specified.
Include ECbValidateMode::Package to validate the attachment format and hash.

@see ValidateCompactBinary

@param View A memory view containing a package.
@param Mode A combination of the flags for the types of validation to perform.
@return None on success, otherwise the flags for the types of errors that were detected.
```

<a id="sym-1229474"></a>

## ValidateCompactBinaryPackage

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 189 · prototype

```
ECbValidateError ValidateCompactBinaryPackage(FMemoryView View,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202650)

Комментарий исходника

```
Validate the compact binary package pointed to by the view as specified by the mode flags.

The package, and attachments, are validated with ValidateCompactBinary by using the validation
mode specified. Include ECbValidateMode::Package to validate the package format and hashes.

@see ValidateCompactBinary

@param View A memory view containing a package.
@param Mode A combination of the flags for the types of validation to perform.
@return None on success, otherwise the flags for the types of errors that were detected.
```

<a id="sym-1229475"></a>

## ValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 198 · prototype

```
ECbValidateError ValidateCompactBinary(const FCbField & Value,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202651)

Комментарий исходника

```
Validate the compact binary data for one value as specified by the mode flags.

Validation recurses into attachments, objects, arrays, and fields within the top-level value.

@return None on success, otherwise the flags for the types of errors that were detected.
```

<a id="sym-1229476"></a>

## ValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 199 · prototype

```
ECbValidateError ValidateCompactBinary(const FCbArray & Value,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202652)

<a id="sym-1229477"></a>

## ValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 200 · prototype

```
ECbValidateError ValidateCompactBinary(const FCbObject & Value,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202653)

<a id="sym-1229478"></a>

## ValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 201 · prototype

```
ECbValidateError ValidateCompactBinary(const FCbPackage & Value,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202654)

<a id="sym-1229479"></a>

## ValidateCompactBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValidation.h, строка 202 · prototype

```
ECbValidateError ValidateCompactBinary(const FCbAttachment & Value,ECbValidateMode Mode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202655)

<a id="sym-1229480"></a>

## FCbValue::FCbValue

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 25 · prototype

```
FCbValue::FCbValue()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229481"></a>

## FCbValue::FCbValue

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 26 · prototype

```
FCbValue::FCbValue(const FCbFieldView & View)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229506)

<a id="sym-1229482"></a>

## FCbValue::FCbValue

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 27 · prototype

```
FCbValue::FCbValue(ECbFieldType Type,const void * Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229509)

<a id="sym-1229483"></a>

## FCbValue::AsObjectView

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 29 · prototype

```
FCbObjectView FCbValue::AsObjectView() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229510)

<a id="sym-1229484"></a>

## FCbValue::AsArrayView

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 30 · prototype

```
FCbArrayView FCbValue::AsArrayView() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229511)

<a id="sym-1229485"></a>

## FCbValue::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 32 · prototype

```
FMemoryView FCbValue::AsBinary() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229512)

<a id="sym-1229486"></a>

## FCbValue::AsString

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 34 · prototype

```
FUtf8StringView FCbValue::AsString(ECbFieldError * OutError=nullptr,FUtf8StringView Default=FUtf8StringView ()) const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229513)

Комментарий исходника

```
Access as a string. Checks for range errors and uses the default if OutError is not null.
```

<a id="sym-1229487"></a>

## FCbValue::AsInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 41 · prototype

```
uint64 FCbValue::AsInteger(UE::CompactBinary::Private::FIntegerParams Params,ECbFieldError * OutError=nullptr,uint64 Default=0) const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229514)

Комментарий исходника

```
Access as an integer, with both positive and negative values returned as unsigned.

Checks for range errors and uses the default if OutError is not null.
```

<a id="sym-1229488"></a>

## FCbValue::AsIntegerPositive

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 43 · prototype

```
uint64 FCbValue::AsIntegerPositive() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229515)

<a id="sym-1229489"></a>

## FCbValue::AsIntegerNegative

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 44 · prototype

```
int64 FCbValue::AsIntegerNegative() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229516)

<a id="sym-1229490"></a>

## FCbValue::AsFloat32

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 46 · prototype

```
float FCbValue::AsFloat32() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229517)

<a id="sym-1229491"></a>

## FCbValue::AsFloat64

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 47 · prototype

```
double FCbValue::AsFloat64() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229518)

<a id="sym-1229492"></a>

## FCbValue::AsBool

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 49 · prototype

```
bool FCbValue::AsBool() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229519)

<a id="sym-1229493"></a>

## FCbValue::AsObjectAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 51 · function

```
FIoHash FCbValue::AsObjectAttachment() const
```

Возвращает результат AsHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает AsHash()
```

<a id="sym-1229494"></a>

## FCbValue::AsBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 52 · function

```
FIoHash FCbValue::AsBinaryAttachment() const
```

Возвращает результат AsHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает AsHash()
```

<a id="sym-1229495"></a>

## FCbValue::AsAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 53 · function

```
FIoHash FCbValue::AsAttachment() const
```

Возвращает результат AsHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает AsHash()
```

<a id="sym-1229496"></a>

## FCbValue::AsHash

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 55 · prototype

```
FIoHash FCbValue::AsHash() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229520)

<a id="sym-1229497"></a>

## FCbValue::AsUuid

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 56 · prototype

```
FGuid FCbValue::AsUuid() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229521)

<a id="sym-1229498"></a>

## FCbValue::AsDateTimeTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 58 · prototype

```
int64 FCbValue::AsDateTimeTicks() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229522)

<a id="sym-1229499"></a>

## FCbValue::AsTimeSpanTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 59 · prototype

```
int64 FCbValue::AsTimeSpanTicks() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229523)

<a id="sym-1229500"></a>

## FCbValue::AsObjectId

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 61 · prototype

```
FCbObjectId FCbValue::AsObjectId() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229524)

<a id="sym-1229501"></a>

## FCbValue::AsCustomById

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 63 · prototype

```
FCbCustomById FCbValue::AsCustomById() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229525)

<a id="sym-1229502"></a>

## FCbValue::AsCustomByName

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 64 · prototype

```
FCbCustomByName FCbValue::AsCustomByName() const
```

[Разбор связанной реализации](symbols-1230.md#sym-1229526)

<a id="sym-1229503"></a>

## FCbValue::GetType

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 66 · function

```
ECbFieldType FCbValue::GetType() const
```

AST · строки 66–66

```
66 Возвращает Type
```

<a id="sym-1229504"></a>

## FCbValue::GetData

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 67 · function

```
const void * FCbValue::GetData() const
```

AST · строки 67–67

```
67 Возвращает Data
```

<a id="sym-1229505"></a>

## FCbValue::operator bool

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 69 · function

```
FCbValue::operator bool() const
```

Результат определяет оператор != для левого операнда Type и правого операнда ECbFieldType::None.

Границы Ctags · строки 69–69

```
69 Возвращает Type != ECbFieldType::None
```

<a id="sym-1229506"></a>

## FCbValue::FCbValue

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 76 · function

```
FCbValue::FCbValue(const FCbFieldView & View)
```

Границы Ctags · строки 76–79

```
78 Пустое тело функции.
```

<a id="sym-1229507"></a>

## FCbFieldView::FCbFieldView

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 81 · function

```
FCbFieldView::FCbFieldView(const FCbValue & InValue)
```

Границы Ctags · строки 81–85

```
84 Пустое тело функции.
```

<a id="sym-1229508"></a>

## FCbFieldView::GetValue

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 87 · function

```
FCbValue FCbFieldView::GetValue() const
```

AST · строки 87–90

```
89 Возвращает FCbValue(FCbFieldType::GetType(TypeWithFlags), Value)
```

<a id="sym-1229509"></a>

## FCbValue::FCbValue

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 92 · function

```
FCbValue::FCbValue(ECbFieldType InType,const void * InValue)
```

Границы Ctags · строки 92–96

```
95 Пустое тело функции.
```

<a id="sym-1229510"></a>

## FCbValue::AsObjectView

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 98 · function

```
FCbObjectView FCbValue::AsObjectView() const
```

Возвращает результат FCbObjectView с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FCbObjectView(*this)
```

<a id="sym-1229511"></a>

## FCbValue::AsArrayView

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 103 · function

```
FCbArrayView FCbValue::AsArrayView() const
```

Возвращает результат FCbArrayView с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FCbArrayView(*this)
```

<a id="sym-1229512"></a>

## FCbValue::AsBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 108 · function

```
FMemoryView FCbValue::AsBinary() const
```

AST · строки 108–114

```
110 Объявляет — const uint8* const Bytes = static_cast<const uint8*>(Data);
111 Объявляет — uint32 ValueSizeByteCount;
112 Объявляет — const uint64 ValueSize = ReadVarUInt(Bytes, ValueSizeByteCount);
113 Возвращает MakeMemoryView(Bytes + ValueSizeByteCount, ValueSize)
```

<a id="sym-1229513"></a>

## FCbValue::AsString

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 116 · function

```
FUtf8StringView FCbValue::AsString(ECbFieldError * OutError,FUtf8StringView Default) const
```

AST · строки 116–133

```
118 Объявляет — const UTF8CHAR* const Chars = static_cast<const UTF8CHAR*>(Data);
119 Объявляет — uint32 ValueSizeByteCount;
120 Объявляет — const uint64 ValueSize = ReadVarUInt(Chars, ValueSizeByteCount);
122 Если (OutError)
124   Если (ValueSize >= (uint64(1) << 31))
126     Записывает в *OutError значение ECbFieldError::RangeError
127     Возвращает Default
129   Записывает в *OutError значение ECbFieldError::None
132 Возвращает FUtf8StringView(Chars + ValueSizeByteCount, int32(ValueSize))
```

<a id="sym-1229514"></a>

## FCbValue::AsInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 135 · function

```
uint64 FCbValue::AsInteger(UE::CompactBinary::Private::FIntegerParams Params,ECbFieldError * OutError,uint64 Default) const
```

AST · строки 135–155

```
138 Объявляет — const uint64 OutOfRangeMask = uint64(-2) << (Params.MagnitudeBits - 1);
139 Объявляет — const uint64 IsNegative = uint8(Type) & 1;
141 Объявляет — uint32 MagnitudeByteCount;
142 Объявляет — const uint64 Magnitude = ReadVarUInt(Data, MagnitudeByteCount);
143 Объявляет — const uint64 Value = Magnitude ^ -int64(IsNegative);
145 Если (OutError)
147   Объявляет — const uint64 IsInRange = (!(Magnitude & OutOfRangeMask)) & ((!IsNegative) | Params.IsSigned);
148   Записывает в *OutError значение IsInRange ? ECbFieldError::None : ECbFieldError::RangeError
150   Объявляет — const uint64 UseValueMask = -int64(IsInRange);
151   Возвращает (Value & UseValueMask) | (Default & ~UseValueMask)
154 Возвращает Value
```

<a id="sym-1229515"></a>

## FCbValue::AsIntegerPositive

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 157 · function

```
uint64 FCbValue::AsIntegerPositive() const
```

AST · строки 157–161

```
159 Объявляет — uint32 MagnitudeByteCount;
160 Возвращает ReadVarUInt(Data, MagnitudeByteCount)
```

<a id="sym-1229516"></a>

## FCbValue::AsIntegerNegative

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 163 · function

```
int64 FCbValue::AsIntegerNegative() const
```

AST · строки 163–167

```
165 Объявляет — uint32 MagnitudeByteCount;
166 Возвращает int64(ReadVarUInt(Data, MagnitudeByteCount)) ^ -int64(1)
```

<a id="sym-1229517"></a>

## FCbValue::AsFloat32

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 169 · function

```
float FCbValue::AsFloat32() const
```

AST · строки 169–173

```
171 Объявляет — const uint32 Value = NETWORK_ORDER32(FPlatformMemory::ReadUnaligned<uint32>(Data));
172 Возвращает reinterpret_cast<const float&>(Value)
```

<a id="sym-1229518"></a>

## FCbValue::AsFloat64

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 175 · function

```
double FCbValue::AsFloat64() const
```

AST · строки 175–179

```
177 Объявляет — const uint64 Value = NETWORK_ORDER64(FPlatformMemory::ReadUnaligned<uint64>(Data));
178 Возвращает reinterpret_cast<const double&>(Value)
```

<a id="sym-1229519"></a>

## FCbValue::AsBool

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 181 · function

```
bool FCbValue::AsBool() const
```

AST · строки 181–184

```
183 Возвращает uint8(Type) & 1
```

<a id="sym-1229520"></a>

## FCbValue::AsHash

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 186 · function

```
FIoHash FCbValue::AsHash() const
```

AST · строки 186–189

```
188 Возвращает FIoHash(*static_cast<const FIoHash::ByteArray*>(Data))
```

<a id="sym-1229521"></a>

## FCbValue::AsUuid

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 191 · function

```
FGuid FCbValue::AsUuid() const
```

AST · строки 191–199

```
193 Объявляет — FGuid Value = FPlatformMemory::ReadUnaligned<FGuid>(Data);
194 Записывает в Value.A значение NETWORK_ORDER32(Value.A)
195 Записывает в Value.B значение NETWORK_ORDER32(Value.B)
196 Записывает в Value.C значение NETWORK_ORDER32(Value.C)
197 Записывает в Value.D значение NETWORK_ORDER32(Value.D)
198 Возвращает Value
```

<a id="sym-1229522"></a>

## FCbValue::AsDateTimeTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 201 · function

```
int64 FCbValue::AsDateTimeTicks() const
```

AST · строки 201–204

```
203 Возвращает NETWORK_ORDER64(FPlatformMemory::ReadUnaligned<int64>(Data))
```

<a id="sym-1229523"></a>

## FCbValue::AsTimeSpanTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 206 · function

```
int64 FCbValue::AsTimeSpanTicks() const
```

AST · строки 206–209

```
208 Возвращает NETWORK_ORDER64(FPlatformMemory::ReadUnaligned<int64>(Data))
```

<a id="sym-1229524"></a>

## FCbValue::AsObjectId

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 211 · function

```
FCbObjectId FCbValue::AsObjectId() const
```

AST · строки 211–214

```
213 Возвращает FCbObjectId(MakeMemoryView(Data, sizeof(FCbObjectId)))
```

<a id="sym-1229525"></a>

## FCbValue::AsCustomById

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 216 · function

```
FCbCustomById FCbValue::AsCustomById() const
```

AST · строки 216–228

```
218 Объявляет — const uint8* Bytes = static_cast<const uint8*>(Data);
219 Объявляет — uint32 DataSizeByteCount;
220 Объявляет — const uint64 DataSize = ReadVarUInt(Bytes, DataSizeByteCount);
221 Обновляет Bytes операцией += с DataSizeByteCount
223 Объявляет — FCbCustomById Value;
224 Объявляет — uint32 TypeIdByteCount;
225 Записывает в Value.Id значение ReadVarUInt(Bytes, TypeIdByteCount)
226 Записывает в Value.Data значение MakeMemoryView(Bytes + TypeIdByteCount, DataSize - TypeIdByteCount)
227 Возвращает Value
```

<a id="sym-1229526"></a>

## FCbValue::AsCustomByName

Source/Runtime/Core/Public/Serialization/CompactBinaryValue.h, строка 230 · function

```
FCbCustomByName FCbValue::AsCustomByName() const
```

AST · строки 230–247

```
232 Объявляет — const uint8* Bytes = static_cast<const uint8*>(Data);
233 Объявляет — uint32 DataSizeByteCount;
234 Объявляет — const uint64 DataSize = ReadVarUInt(Bytes, DataSizeByteCount);
235 Обновляет Bytes операцией += с DataSizeByteCount
237 Объявляет — uint32 TypeNameLenByteCount;
238 Объявляет — const uint64 TypeNameLen = ReadVarUInt(Bytes, TypeNameLenByteCount);
239 Обновляет Bytes операцией += с TypeNameLenByteCount
241 Объявляет — FCbCustomByName Value;
242 Записывает в Value.Name значение FUtf8StringView( reinterpret_cast<const UTF8CHAR*>(Bytes), static_cast<int32>(TypeNameLen))
245 Записывает в Value.Data значение MakeMemoryView(Bytes + TypeNameLen, DataSize - TypeNameLen - TypeNameLenByteCount)
246 Возвращает Value
```

<a id="sym-1229527"></a>

## FCbWriter::FCbWriter

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 66 · prototype

```
FCbWriter::FCbWriter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202659)

<a id="sym-1229528"></a>

## FCbWriter::~FCbWriter

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 67 · prototype

```
FCbWriter::~FCbWriter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202661)

<a id="sym-1229529"></a>

## FCbWriter::FCbWriter

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 69 · prototype

```
FCbWriter::FCbWriter(const FCbWriter &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229530"></a>

## FCbWriter::operator =

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 70 · prototype

```
FCbWriter & FCbWriter::operator =(const FCbWriter &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229531"></a>

## FCbWriter::Reset

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 73 · prototype

```
void FCbWriter::Reset()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202662)

Комментарий исходника

```
Empty the writer without releasing any allocated memory.
```

<a id="sym-1229532"></a>

## FCbWriter::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 81 · prototype

```
FCbFieldIterator FCbWriter::Save() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202663)

Комментарий исходника

```
Serialize the field(s) to an owned buffer and return it as an iterator.

It is not valid to call this function in the middle of writing an object, array, or field.
The writer remains valid for further use when this function returns.
```

<a id="sym-1229533"></a>

## FCbWriter::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 92 · prototype

```
FCbFieldViewIterator FCbWriter::Save(FMutableMemoryView Buffer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202664)

Комментарий исходника

```
Serialize the field(s) to memory.

It is not valid to call this function in the middle of writing an object, array, or field.
The writer remains valid for further use when this function returns.

@param Buffer A mutable memory view to write to. Must be exactly GetSaveSize() bytes.
@return An iterator for the field(s) written to the buffer.
```

<a id="sym-1229534"></a>

## FCbWriter::Save

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 102 · prototype

```
void FCbWriter::Save(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202665)

Комментарий исходника

```
Serialize the field(s) to an archive.

It is not valid to call this function in the middle of writing an object, array, or field.
The writer remains valid for further use when this function returns.

@param Ar An archive to write to. Exactly GetSaveSize() bytes will be written.
```

<a id="sym-1229535"></a>

## FCbWriter::GetSaveSize

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 109 · prototype

```
uint64 FCbWriter::GetSaveSize() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202666)

Комментарий исходника

```
The size of buffer (in bytes) required to serialize the fields that have been written.

It is not valid to call this function in the middle of writing an object, array, or field.
```

<a id="sym-1229536"></a>

## FCbWriter::SetName

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 117 · prototype

```
FCbWriter & FCbWriter::SetName(FUtf8StringView Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202669)

Комментарий исходника

```
Sets the name of the next field to be written.

It is not valid to call this function when writing a field inside an array.
Names must be valid UTF-8 and must be unique within an object.
```

<a id="sym-1229537"></a>

## FCbWriter::AddField

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 120 · function

```
void FCbWriter::AddField(FUtf8StringView Name,const FCbFieldView & Value)
```

AST · строки 120–120

```
120 Вызывает SetName(Name)
120 Вызывает AddField(Value)
```

<a id="sym-1229538"></a>

## FCbWriter::AddField

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 121 · prototype

```
void FCbWriter::AddField(const FCbFieldView & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202673)

<a id="sym-1229539"></a>

## FCbWriter::AddField

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 123 · function

```
void FCbWriter::AddField(FUtf8StringView Name,const FCbField & Value)
```

AST · строки 123–123

```
123 Вызывает SetName(Name)
123 Вызывает AddField(Value)
```

<a id="sym-1229540"></a>

## FCbWriter::AddField

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 124 · prototype

```
void FCbWriter::AddField(const FCbField & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202674)

<a id="sym-1229541"></a>

## FCbWriter::BeginObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 127 · function

```
void FCbWriter::BeginObject(FUtf8StringView Name)
```

AST · строки 127–127

```
127 Вызывает SetName(Name)
127 Вызывает BeginObject()
```

<a id="sym-1229542"></a>

## FCbWriter::BeginObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 128 · prototype

```
void FCbWriter::BeginObject()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202675)

<a id="sym-1229543"></a>

## FCbWriter::EndObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 130 · prototype

```
void FCbWriter::EndObject()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202676)

Комментарий исходника

```
End an object after its fields have been written.
```

<a id="sym-1229544"></a>

## FCbWriter::AddObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 133 · function

```
void FCbWriter::AddObject(FUtf8StringView Name,const FCbObjectView & Value)
```

AST · строки 133–133

```
133 Вызывает SetName(Name)
133 Вызывает AddObject(Value)
```

<a id="sym-1229545"></a>

## FCbWriter::AddObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 134 · prototype

```
void FCbWriter::AddObject(const FCbObjectView & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202677)

<a id="sym-1229546"></a>

## FCbWriter::AddObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 136 · function

```
void FCbWriter::AddObject(FUtf8StringView Name,const FCbObject & Value)
```

AST · строки 136–136

```
136 Вызывает SetName(Name)
136 Вызывает AddObject(Value)
```

<a id="sym-1229547"></a>

## FCbWriter::AddObject

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 137 · prototype

```
void FCbWriter::AddObject(const FCbObject & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202678)

<a id="sym-1229548"></a>

## FCbWriter::BeginArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 140 · function

```
void FCbWriter::BeginArray(FUtf8StringView Name)
```

AST · строки 140–140

```
140 Вызывает SetName(Name)
140 Вызывает BeginArray()
```

<a id="sym-1229549"></a>

## FCbWriter::BeginArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 141 · prototype

```
void FCbWriter::BeginArray()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202679)

<a id="sym-1229550"></a>

## FCbWriter::EndArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 143 · prototype

```
void FCbWriter::EndArray()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202680)

Комментарий исходника

```
End an array after its fields have been written.
```

<a id="sym-1229551"></a>

## FCbWriter::AddArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 146 · function

```
void FCbWriter::AddArray(FUtf8StringView Name,const FCbArrayView & Value)
```

AST · строки 146–146

```
146 Вызывает SetName(Name)
146 Вызывает AddArray(Value)
```

<a id="sym-1229552"></a>

## FCbWriter::AddArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 147 · prototype

```
void FCbWriter::AddArray(const FCbArrayView & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202681)

<a id="sym-1229553"></a>

## FCbWriter::AddArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 149 · function

```
void FCbWriter::AddArray(FUtf8StringView Name,const FCbArray & Value)
```

AST · строки 149–149

```
149 Вызывает SetName(Name)
149 Вызывает AddArray(Value)
```

<a id="sym-1229554"></a>

## FCbWriter::AddArray

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 150 · prototype

```
void FCbWriter::AddArray(const FCbArray & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202682)

<a id="sym-1229555"></a>

## FCbWriter::AddNull

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 153 · function

```
void FCbWriter::AddNull(FUtf8StringView Name)
```

AST · строки 153–153

```
153 Вызывает SetName(Name)
153 Вызывает AddNull()
```

<a id="sym-1229556"></a>

## FCbWriter::AddNull

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 154 · prototype

```
void FCbWriter::AddNull()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202683)

<a id="sym-1229557"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 157 · function

```
void FCbWriter::AddBinary(FUtf8StringView Name,const void * Value,uint64 Size)
```

AST · строки 157–157

```
157 Вызывает SetName(Name)
157 Вызывает AddBinary(Value, Size)
```

<a id="sym-1229558"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 158 · prototype

```
void FCbWriter::AddBinary(const void * Value,uint64 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1229559"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 160 · function

```
void FCbWriter::AddBinary(FUtf8StringView Name,FMemoryView Value)
```

AST · строки 160–160

```
160 Вызывает SetName(Name)
160 Вызывает AddBinary(Value)
```

<a id="sym-1229560"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 161 · function

```
void FCbWriter::AddBinary(FMemoryView Value)
```

AST · строки 161–161

```
161 Вызывает AddBinary(Value.GetData(), Value.GetSize())
```

<a id="sym-1229561"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 163 · prototype

```
void FCbWriter::AddBinary(FUtf8StringView Name,const FSharedBuffer & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202685)

Комментарий исходника

```
Write a binary field by copying the buffer. Holds a reference if owned.
```

<a id="sym-1229562"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 164 · prototype

```
void FCbWriter::AddBinary(const FSharedBuffer & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202686)

<a id="sym-1229563"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 165 · prototype

```
void FCbWriter::AddBinary(FUtf8StringView Name,const FCompositeBuffer & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202687)

<a id="sym-1229564"></a>

## FCbWriter::AddBinary

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 166 · prototype

```
void FCbWriter::AddBinary(const FCompositeBuffer & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202688)

<a id="sym-1229565"></a>

## FCbWriter::AddString

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 169 · function

```
void FCbWriter::AddString(FUtf8StringView Name,FUtf8StringView Value)
```

AST · строки 169–169

```
169 Вызывает SetName(Name)
169 Вызывает AddString(Value)
```

<a id="sym-1229566"></a>

## FCbWriter::AddString

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 170 · prototype

```
void FCbWriter::AddString(FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202689)

<a id="sym-1229567"></a>

## FCbWriter::AddString

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 172 · function

```
void FCbWriter::AddString(FUtf8StringView Name,FWideStringView Value)
```

AST · строки 172–172

```
172 Вызывает SetName(Name)
172 Вызывает AddString(Value)
```

<a id="sym-1229568"></a>

## FCbWriter::AddString

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 173 · prototype

```
void FCbWriter::AddString(FWideStringView Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202690)

<a id="sym-1229569"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 176 · function

```
void FCbWriter::AddInteger(FUtf8StringView Name,int32 Value)
```

AST · строки 176–176

```
176 Вызывает SetName(Name)
176 Вызывает AddInteger(Value)
```

<a id="sym-1229570"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 177 · prototype

```
void FCbWriter::AddInteger(int32 Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202691)

<a id="sym-1229571"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 179 · function

```
void FCbWriter::AddInteger(FUtf8StringView Name,int64 Value)
```

AST · строки 179–179

```
179 Вызывает SetName(Name)
179 Вызывает AddInteger(Value)
```

<a id="sym-1229572"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 180 · prototype

```
void FCbWriter::AddInteger(int64 Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202692)

<a id="sym-1229573"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 182 · function

```
void FCbWriter::AddInteger(FUtf8StringView Name,uint32 Value)
```

AST · строки 182–182

```
182 Вызывает SetName(Name)
182 Вызывает AddInteger(Value)
```

<a id="sym-1229574"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 183 · prototype

```
void FCbWriter::AddInteger(uint32 Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202693)

<a id="sym-1229575"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 185 · function

```
void FCbWriter::AddInteger(FUtf8StringView Name,uint64 Value)
```

AST · строки 185–185

```
185 Вызывает SetName(Name)
185 Вызывает AddInteger(Value)
```

<a id="sym-1229576"></a>

## FCbWriter::AddInteger

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 186 · prototype

```
void FCbWriter::AddInteger(uint64 Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202694)

<a id="sym-1229577"></a>

## FCbWriter::AddFloat

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 189 · function

```
void FCbWriter::AddFloat(FUtf8StringView Name,float Value)
```

AST · строки 189–189

```
189 Вызывает SetName(Name)
189 Вызывает AddFloat(Value)
```

<a id="sym-1229578"></a>

## FCbWriter::AddFloat

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 190 · prototype

```
void FCbWriter::AddFloat(float Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202695)

<a id="sym-1229579"></a>

## FCbWriter::AddFloat

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 192 · function

```
void FCbWriter::AddFloat(FUtf8StringView Name,double Value)
```

AST · строки 192–192

```
192 Вызывает SetName(Name)
192 Вызывает AddFloat(Value)
```

<a id="sym-1229580"></a>

## FCbWriter::AddFloat

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 193 · prototype

```
void FCbWriter::AddFloat(double Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202696)

<a id="sym-1229581"></a>

## FCbWriter::AddBool

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 196 · function

```
void FCbWriter::AddBool(FUtf8StringView Name,bool bValue)
```

AST · строки 196–196

```
196 Вызывает SetName(Name)
196 Вызывает AddBool(bValue)
```

<a id="sym-1229582"></a>

## FCbWriter::AddBool

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 197 · prototype

```
void FCbWriter::AddBool(bool bValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202697)

<a id="sym-1229583"></a>

## FCbWriter::AddObjectAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 200 · function

```
void FCbWriter::AddObjectAttachment(FUtf8StringView Name,const FIoHash & Value)
```

AST · строки 200–200

```
200 Вызывает SetName(Name)
200 Вызывает AddObjectAttachment(Value)
```

<a id="sym-1229584"></a>

## FCbWriter::AddObjectAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 201 · prototype

```
void FCbWriter::AddObjectAttachment(const FIoHash & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202698)

<a id="sym-1229585"></a>

## FCbWriter::AddBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 203 · function

```
void FCbWriter::AddBinaryAttachment(FUtf8StringView Name,const FIoHash & Value)
```

AST · строки 203–203

```
203 Вызывает SetName(Name)
203 Вызывает AddBinaryAttachment(Value)
```

<a id="sym-1229586"></a>

## FCbWriter::AddBinaryAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 204 · prototype

```
void FCbWriter::AddBinaryAttachment(const FIoHash & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202699)

<a id="sym-1229587"></a>

## FCbWriter::AddAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 206 · function

```
void FCbWriter::AddAttachment(FUtf8StringView Name,const FCbAttachment & Attachment)
```

AST · строки 206–206

```
206 Вызывает SetName(Name)
206 Вызывает AddAttachment(Attachment)
```

<a id="sym-1229588"></a>

## FCbWriter::AddAttachment

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 207 · prototype

```
void FCbWriter::AddAttachment(const FCbAttachment & Attachment)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202700)

<a id="sym-1229589"></a>

## FCbWriter::AddHash

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 210 · function

```
void FCbWriter::AddHash(FUtf8StringView Name,const FIoHash & Value)
```

AST · строки 210–210

```
210 Вызывает SetName(Name)
210 Вызывает AddHash(Value)
```

<a id="sym-1229590"></a>

## FCbWriter::AddHash

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 211 · prototype

```
void FCbWriter::AddHash(const FIoHash & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202701)

<a id="sym-1229591"></a>

## FCbWriter::AddUuid

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 213 · function

```
void FCbWriter::AddUuid(FUtf8StringView Name,const FGuid & Value)
```

AST · строки 213–213

```
213 Вызывает SetName(Name)
213 Вызывает AddUuid(Value)
```

<a id="sym-1229592"></a>

## FCbWriter::AddUuid

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 214 · prototype

```
void FCbWriter::AddUuid(const FGuid & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202702)

<a id="sym-1229593"></a>

## FCbWriter::AddDateTimeTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 217 · function

```
void FCbWriter::AddDateTimeTicks(FUtf8StringView Name,int64 Ticks)
```

AST · строки 217–217

```
217 Вызывает SetName(Name)
217 Вызывает AddDateTimeTicks(Ticks)
```

<a id="sym-1229594"></a>

## FCbWriter::AddDateTimeTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 218 · prototype

```
void FCbWriter::AddDateTimeTicks(int64 Ticks)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202704)

<a id="sym-1229595"></a>

## FCbWriter::AddDateTime

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 221 · prototype

```
void FCbWriter::AddDateTime(FUtf8StringView Name,FDateTime Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202705)

Комментарий исходника

```
Write a date/time field.
```

<a id="sym-1229596"></a>

## FCbWriter::AddDateTime

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 222 · prototype

```
void FCbWriter::AddDateTime(FDateTime Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202706)

<a id="sym-1229597"></a>

## FCbWriter::AddTimeSpanTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 225 · function

```
void FCbWriter::AddTimeSpanTicks(FUtf8StringView Name,int64 Ticks)
```

AST · строки 225–225

```
225 Вызывает SetName(Name)
225 Вызывает AddTimeSpanTicks(Ticks)
```

<a id="sym-1229598"></a>

## FCbWriter::AddTimeSpanTicks

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 226 · prototype

```
void FCbWriter::AddTimeSpanTicks(int64 Ticks)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202707)

<a id="sym-1229599"></a>

## FCbWriter::AddTimeSpan

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 229 · prototype

```
void FCbWriter::AddTimeSpan(FUtf8StringView Name,FTimespan Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202708)

Комментарий исходника

```
Write a time span field.
```

<a id="sym-1229600"></a>

## FCbWriter::AddTimeSpan

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 230 · prototype

```
void FCbWriter::AddTimeSpan(FTimespan Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202709)

<a id="sym-1229601"></a>

## FCbWriter::AddObjectId

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 233 · function

```
void FCbWriter::AddObjectId(FUtf8StringView Name,const FCbObjectId & Value)
```

AST · строки 233–233

```
233 Вызывает SetName(Name)
233 Вызывает AddObjectId(Value)
```

<a id="sym-1229602"></a>

## FCbWriter::AddObjectId

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 234 · prototype

```
void FCbWriter::AddObjectId(const FCbObjectId & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202710)

<a id="sym-1229603"></a>

## FCbWriter::AddCustom

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 237 · function

```
void FCbWriter::AddCustom(FUtf8StringView FieldName,uint64 TypeId,FMemoryView Value)
```

AST · строки 237–237

```
237 Вызывает SetName(FieldName)
237 Вызывает AddCustom(TypeId, Value)
```

<a id="sym-1229604"></a>

## FCbWriter::AddCustom

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 238 · prototype

```
void FCbWriter::AddCustom(uint64 TypeId,FMemoryView Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202711)

<a id="sym-1229605"></a>

## FCbWriter::AddCustom

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 241 · function

```
void FCbWriter::AddCustom(FUtf8StringView FieldName,FUtf8StringView TypeName,FMemoryView Value)
```

AST · строки 241–241

```
241 Вызывает SetName(FieldName)
241 Вызывает AddCustom(TypeName, Value)
```

<a id="sym-1229606"></a>

## FCbWriter::AddCustom

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 242 · prototype

```
void FCbWriter::AddCustom(FUtf8StringView TypeName,FMemoryView Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202712)

<a id="sym-1229607"></a>

## FCbWriter::FCbWriter

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 249 · prototype

```
FCbWriter::FCbWriter(int64 InitialSize)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202660)

Комментарий исходника

```
Reserve the specified size up front until the format is optimized.
```

<a id="sym-1229608"></a>

## FCbWriter::BeginField

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 254 · prototype

```
void FCbWriter::BeginField()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202667)

Комментарий исходника

```
Begin writing a field. May be called twice for named fields.
```

<a id="sym-1229609"></a>

## FCbWriter::EndField

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 257 · prototype

```
void FCbWriter::EndField(ECbFieldType Type)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202668)

Комментарий исходника

```
Finish writing a field by writing its type.
```

<a id="sym-1229610"></a>

## FCbWriter::SetNameOrAddString

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 260 · prototype

```
void FCbWriter::SetNameOrAddString(FUtf8StringView NameOrValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202670)

Комментарий исходника

```
Set the field name if valid in this state, otherwise write add a string field.
```

<a id="sym-1229611"></a>

## FCbWriter::GetActiveName

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 263 · prototype

```
FUtf8StringView FCbWriter::GetActiveName() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202671)

Комментарий исходника

```
Returns a view of the name of the active field, if any, otherwise the empty view.
```

<a id="sym-1229612"></a>

## FCbWriter::MakeFieldsUniform

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 266 · prototype

```
void FCbWriter::MakeFieldsUniform(int64 FieldBeginOffset,int64 FieldEndOffset)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202672)

Комментарий исходника

```
Remove field types after the first to make the sequence uniform.
```

<a id="sym-1229613"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 293 · function

```
FCbWriter & FCbWriter::operator <<(FUtf8StringView NameOrValue)
```

Границы Ctags · строки 293–297

```
295 Вызывает SetNameOrAddString(NameOrValue)
296 Возвращает *this
```

<a id="sym-1229614"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 300 · function

```
FCbWriter & FCbWriter::operator <<(const ANSICHAR * NameOrValue)
```

Границы Ctags · строки 300–303

```
302 Возвращает *this << FAnsiStringView(NameOrValue)
```

<a id="sym-1229615"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 306 · function

```
FCbWriter & FCbWriter::operator <<(const UTF8CHAR * NameOrValue)
```

Границы Ctags · строки 306–309

```
308 Возвращает *this << FUtf8StringView(NameOrValue)
```

<a id="sym-1229616"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 311 · function

```
FCbWriter & FCbWriter::operator <<(const FCbFieldView & Value)
```

Границы Ctags · строки 311–315

```
313 Вызывает AddField(Value)
314 Возвращает *this
```

<a id="sym-1229617"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 317 · function

```
FCbWriter & FCbWriter::operator <<(const FCbField & Value)
```

Границы Ctags · строки 317–321

```
319 Вызывает AddField(Value)
320 Возвращает *this
```

<a id="sym-1229618"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 323 · function

```
FCbWriter & FCbWriter::operator <<(const FCbObjectView & Value)
```

Границы Ctags · строки 323–327

```
325 Вызывает AddObject(Value)
326 Возвращает *this
```

<a id="sym-1229619"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 329 · function

```
FCbWriter & FCbWriter::operator <<(const FCbObject & Value)
```

Границы Ctags · строки 329–333

```
331 Вызывает AddObject(Value)
332 Возвращает *this
```

<a id="sym-1229620"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 335 · function

```
FCbWriter & FCbWriter::operator <<(const FCbArrayView & Value)
```

Границы Ctags · строки 335–339

```
337 Вызывает AddArray(Value)
338 Возвращает *this
```

<a id="sym-1229621"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 341 · function

```
FCbWriter & FCbWriter::operator <<(const FCbArray & Value)
```

Границы Ctags · строки 341–345

```
343 Вызывает AddArray(Value)
344 Возвращает *this
```

<a id="sym-1229622"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 347 · function

```
FCbWriter & FCbWriter::operator <<(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 347–351

```
349 Вызывает AddNull()
350 Возвращает *this
```

<a id="sym-1229623"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 353 · function

```
FCbWriter & FCbWriter::operator <<(FWideStringView Value)
```

Границы Ctags · строки 353–357

```
355 Вызывает AddString(Value)
356 Возвращает *this
```

<a id="sym-1229624"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 359 · function

```
FCbWriter & FCbWriter::operator <<(const WIDECHAR * Value)
```

Границы Ctags · строки 359–363

```
361 Вызывает AddString(Value)
362 Возвращает *this
```

<a id="sym-1229625"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 365 · function

```
FCbWriter & FCbWriter::operator <<(int32 Value)
```

Границы Ctags · строки 365–369

```
367 Вызывает AddInteger(Value)
368 Возвращает *this
```

<a id="sym-1229626"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 371 · function

```
FCbWriter & FCbWriter::operator <<(int64 Value)
```

Границы Ctags · строки 371–375

```
373 Вызывает AddInteger(Value)
374 Возвращает *this
```

<a id="sym-1229627"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 377 · function

```
FCbWriter & FCbWriter::operator <<(uint32 Value)
```

Границы Ctags · строки 377–381

```
379 Вызывает AddInteger(Value)
380 Возвращает *this
```

<a id="sym-1229628"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 383 · function

```
FCbWriter & FCbWriter::operator <<(uint64 Value)
```

Границы Ctags · строки 383–387

```
385 Вызывает AddInteger(Value)
386 Возвращает *this
```

<a id="sym-1229629"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 393 · function

```
FCbWriter & FCbWriter::operator <<(SIZE_T Value)
```

Границы Ctags · строки 393–397

```
395 Вызывает AddInteger(static_cast<uint64>(Value))
396 Возвращает *this
```

<a id="sym-1229630"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 400 · function

```
FCbWriter & FCbWriter::operator <<(float Value)
```

Границы Ctags · строки 400–404

```
402 Вызывает AddFloat(Value)
403 Возвращает *this
```

<a id="sym-1229631"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 406 · function

```
FCbWriter & FCbWriter::operator <<(double Value)
```

Границы Ctags · строки 406–410

```
408 Вызывает AddFloat(Value)
409 Возвращает *this
```

<a id="sym-1229632"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 412 · function

```
FCbWriter & FCbWriter::operator <<(bool Value)
```

Границы Ctags · строки 412–416

```
414 Вызывает AddBool(Value)
415 Возвращает *this
```

<a id="sym-1229633"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 418 · function

```
FCbWriter & FCbWriter::operator <<(const FCbAttachment & Attachment)
```

Границы Ctags · строки 418–422

```
420 Вызывает AddAttachment(Attachment)
421 Возвращает *this
```

<a id="sym-1229634"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 424 · function

```
FCbWriter & FCbWriter::operator <<(const FIoHash & Value)
```

Границы Ctags · строки 424–428

```
426 Вызывает AddHash(Value)
427 Возвращает *this
```

<a id="sym-1229635"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 430 · function

```
FCbWriter & FCbWriter::operator <<(const FGuid & Value)
```

Границы Ctags · строки 430–434

```
432 Вызывает AddUuid(Value)
433 Возвращает *this
```

<a id="sym-1229636"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 436 · prototype

```
FCbWriter & FCbWriter::operator <<(FDateTime Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202713)

<a id="sym-1229637"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 437 · prototype

```
FCbWriter & FCbWriter::operator <<(FTimespan Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202714)

<a id="sym-1229638"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 439 · function

```
FCbWriter & FCbWriter::operator <<(const FCbObjectId & Value)
```

Границы Ctags · строки 439–443

```
441 Вызывает AddObjectId(Value)
442 Возвращает *this
```

<a id="sym-1229639"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 445 · prototype

```
FCbWriter & FCbWriter::operator <<(const FString & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202715)

<a id="sym-1229640"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 446 · prototype

```
FCbWriter & FCbWriter::operator <<(const FAnsiString & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202716)

<a id="sym-1229641"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 447 · prototype

```
FCbWriter & FCbWriter::operator <<(const FUtf8String & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202717)

<a id="sym-1229642"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 448 · prototype

```
FCbWriter & FCbWriter::operator <<(FName Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202718)

<a id="sym-1229643"></a>

## FCbWriter::operator <<

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 452 · function

```
FCbWriter & FCbWriter::operator <<(const TArray<T,Allocator> & Value)
```

Границы Ctags · строки 452–461

```
454 Вызывает BeginArray()
455 Перебор — for (const T& Element : Value)
457   Операция — *this << Element
459 Вызывает EndArray()
460 Возвращает *this
```

<a id="sym-1229644"></a>

## TCbWriter::TCbWriter

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 475 · function

```
TCbWriter::TCbWriter()
```

AST · строки 475–478

```
476 Инициализирует — : FCbWriter(InlineBufferSize)
477 Пустое тело функции.
```

<a id="sym-1229645"></a>

## TCbWriter::TCbWriter

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 480 · prototype

```
TCbWriter::TCbWriter(const TCbWriter &)
```

Явное объявление · строки 480–480

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229646"></a>

## TCbWriter::operator =

Source/Runtime/Core/Public/Serialization/CompactBinaryWriter.h, строка 481 · prototype

```
TCbWriter & TCbWriter::operator =(const TCbWriter &)
```

Явное объявление · строки 481–481

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229647"></a>

## FCsvParser::FCsvParser

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 19 · prototype

```
FCsvParser::FCsvParser(FString && InSourceString)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202720)

Комментарий исходника

```
Construct with a string.
Takes a copy because the parser tramples over the file to create null-terminated cell strings
Avoid a copy by passing overship of the source string with MoveTemp()
```

<a id="sym-1229648"></a>

## FCsvParser::FCsvParser

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 20 · prototype

```
FCsvParser::FCsvParser(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202721)

<a id="sym-1229649"></a>

## FCsvParser::GetRows

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 27 · function

```
const FRows & FCsvParser::GetRows() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Rows
```

<a id="sym-1229650"></a>

## FCsvParser::FCsvParser

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 33 · prototype

```
FCsvParser::FCsvParser(FCsvParser &&)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229651"></a>

## FCsvParser::FCsvParser

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 34 · prototype

```
FCsvParser::FCsvParser(const FCsvParser &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229652"></a>

## FCsvParser::operator =

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 35 · prototype

```
FCsvParser & FCsvParser::operator =(FCsvParser &&)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229653"></a>

## FCsvParser::operator =

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 36 · prototype

```
FCsvParser & FCsvParser::operator =(const FCsvParser &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229654"></a>

## FCsvParser::ParseRows

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 43 · prototype

```
void FCsvParser::ParseRows()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202722)

Комментарий исходника

```
Parse all the rows in the source data
```

<a id="sym-1229655"></a>

## FCsvParser::ParseRow

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 46 · prototype

```
EParseResult FCsvParser::ParseRow()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202723)

Комментарий исходника

```
Parse a single row at the current read position
```

<a id="sym-1229656"></a>

## FCsvParser::ParseCell

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 49 · prototype

```
EParseResult FCsvParser::ParseCell()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202724)

Комментарий исходника

```
Parse a cell at the current read position
```

<a id="sym-1229657"></a>

## FCsvParser::MeasureNewLine

Source/Runtime/Core/Public/Serialization/Csv/CsvParser.h, строка 68 · prototype

```
int8 FCsvParser::MeasureNewLine(const TCHAR * At)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202725)

Комментарий исходника

```
Helper to measure the size of a new line at the current read position
```

<a id="sym-1229658"></a>

## FCustomVersion::FCustomVersion

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 56 · function

```
UE_FORCEINLINE_HINT FCustomVersion::FCustomVersion()
```

Границы Ctags · строки 56–59

```
58 Пустое тело функции.
```

<a id="sym-1229659"></a>

## FCustomVersion::FCustomVersion

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 62 · function

```
FCustomVersion::FCustomVersion(FGuid InKey,int32 InVersion,FName InFriendlyName,CustomVersionValidatorFunc InValidatorFunc=nullptr)
```

AST · строки 62–69

```
63 Инициализирует — : Key (InKey) , Version (InVersion) , ReferenceCount(1) , Validator (InValidatorFunc) , FriendlyName (InFriendlyName)
68 Пустое тело функции.
```

<a id="sym-1229660"></a>

## FCustomVersion::operator ==

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 72 · function

```
UE_FORCEINLINE_HINT bool FCustomVersion::operator ==(FGuid InKey) const
```

Результат определяет оператор == для левого операнда Key и правого операнда InKey.

AST · строки 72–75

```
74 Возвращает Key == InKey
```

<a id="sym-1229661"></a>

## FCustomVersion::operator !=

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool FCustomVersion::operator !=(FGuid InKey) const
```

Результат определяет оператор != для левого операнда Key и правого операнда InKey.

AST · строки 78–81

```
80 Возвращает Key != InKey
```

<a id="sym-1229662"></a>

## FCustomVersion::GetFriendlyName

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 87 · prototype

```
const FName FCustomVersion::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202751)

Комментарий исходника

```
Gets the friendly name for error messages or whatever
```

<a id="sym-1229663"></a>

## FCustomVersionContainer::GetAllVersions

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 116 · function

```
UE_FORCEINLINE_HINT const FCustomVersionArray & FCustomVersionContainer::GetAllVersions() const
```

Границы Ctags · строки 116–119

```
118 Возвращает Versions
```

<a id="sym-1229664"></a>

## FCustomVersionContainer::GetVersion

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 127 · prototype

```
const FCustomVersion * FCustomVersionContainer::GetVersion(FGuid CustomKey) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202759)

Комментарий исходника

```
Gets a custom version from the container.

@param CustomKey Custom key for which to retrieve the version.
@return The FCustomVersion for the specified custom key, or nullptr if the key doesn't exist in the container.
```

<a id="sym-1229665"></a>

## FCustomVersionContainer::GetFriendlyName

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 135 · prototype

```
const FName FCustomVersionContainer::GetFriendlyName(FGuid CustomKey) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202760)

Комментарий исходника

```
Gets a custom version friendly name from the container.

@param CustomKey Custom key for which to retrieve the version.
@return The friendly name for the specified custom key, or NAME_None if the key doesn't exist in the container.
```

<a id="sym-1229666"></a>

## FCustomVersionContainer::SetVersion

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 144 · prototype

```
void FCustomVersionContainer::SetVersion(FGuid CustomKey,int32 Version,FName FriendlyName)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202761)

Комментарий исходника

```
Sets a specific custom version in the container.

@param CustomKey Custom key for which to retrieve the version.
@param Version The version number for the specified custom key
@param FriendlyName A friendly name to assign to this version
```

<a id="sym-1229667"></a>

## FCustomVersionContainer::SetVersionUsingRegistry

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 151 · prototype

```
void FCustomVersionContainer::SetVersionUsingRegistry(FGuid CustomKey,ESetCustomVersionFlags Options=ESetCustomVersionFlags::None)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202762)

Комментарий исходника

```
Sets a specific custom version in the container. It queries the versions registry to get the version data for the provided key
@param CustomKey Custom key for which to retrieve the version.
@param Options Optional flags used to alter the behavior of this method
```

<a id="sym-1229668"></a>

## FCustomVersionContainer::Serialize

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 154 · prototype

```
void FCustomVersionContainer::Serialize(FArchive & Ar,ECustomVersionSerializationFormat Format=ECustomVersionSerializationFormat::Latest)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202757)

Комментарий исходника

```
Serialization.
```

<a id="sym-1229669"></a>

## FCustomVersionContainer::Serialize

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 155 · prototype

```
void FCustomVersionContainer::Serialize(FStructuredArchive::FSlot Slot,ECustomVersionSerializationFormat Format=ECustomVersionSerializationFormat::Latest)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202758)

<a id="sym-1229670"></a>

## FCustomVersionContainer::Empty

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 160 · prototype

```
void FCustomVersionContainer::Empty()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202752)

Комментарий исходника

```
Empties the custom version container.
```

<a id="sym-1229671"></a>

## FCustomVersionContainer::SortByKey

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 165 · prototype

```
void FCustomVersionContainer::SortByKey()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202753)

Комментарий исходника

```
Sorts the custom version container by key.
```

<a id="sym-1229672"></a>

## FCustomVersionContainer::ToString

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 168 · prototype

```
FString FCustomVersionContainer::ToString(const FString & Indent) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202754)

Комментарий исходника

```
Return a string representation of custom versions. Used for debug.
```

<a id="sym-1229673"></a>

## FCurrentCustomVersions::GetAll

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 190 · prototype

```
FCustomVersionContainer FCurrentCustomVersions::GetAll()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202746)

Комментарий исходника

```
Get a copy of all versions that has been statically registered so far in the module loading process.
```

<a id="sym-1229674"></a>

## FCurrentCustomVersions::Get

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 193 · prototype

```
TOptional<FCustomVersion> FCurrentCustomVersions::Get(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202747)

Комментарий исходника

```
Get a copy of a single statically registered version if it exists.
```

<a id="sym-1229675"></a>

## FCurrentCustomVersions::Compare

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 196 · prototype

```
TArray<FCustomVersionDifference> FCurrentCustomVersions::Compare(const FCustomVersionArray & CompareVersions,const TCHAR * DebugContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202748)

Комментарий исходника

```
Compare a number of versions to current ones and return potential differences.
```

<a id="sym-1229676"></a>

## FCurrentCustomVersions::Register

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 201 · prototype

```
void FCurrentCustomVersions::Register(const FGuid & Key,int32 Version,const TCHAR * FriendlyName,CustomVersionValidatorFunc ValidatorFunc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202749)

<a id="sym-1229677"></a>

## FCurrentCustomVersions::Unregister

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 202 · prototype

```
void FCurrentCustomVersions::Unregister(const FGuid & Key)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202750)

<a id="sym-1229678"></a>

## FCustomVersionRegistration::FCustomVersionRegistration

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 216 · function

```
FCustomVersionRegistration::FCustomVersionRegistration(FGuid InKey,int32 Version,const TCHAR (& InFriendlyName)[N],CustomVersionValidatorFunc InValidatorFunc=nullptr)
```

AST · строки 216–220

```
217 Инициализирует — : Key(InKey)
219 Вызывает FCurrentCustomVersions::Register(InKey, Version, InFriendlyName, InValidatorFunc)
```

<a id="sym-1229679"></a>

## FCustomVersionRegistration::~FCustomVersionRegistration

Source/Runtime/Core/Public/Serialization/CustomVersion.h, строка 222 · function

```
FCustomVersionRegistration::~FCustomVersionRegistration()
```

Передаёт управление FCurrentCustomVersions::Unregister с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает FCurrentCustomVersions::Unregister(Key)
```

<a id="sym-1229680"></a>

## FFileRegion::FFileRegion

Source/Runtime/Core/Public/Serialization/FileRegions.h, строка 38 · function

```
FFileRegion::FFileRegion()
```

AST · строки 38–42

```
39 Инициализирует — : Offset(0) , Length(0) , Type(EFileRegionType::None)
42 Пустое тело функции.
```

<a id="sym-1229681"></a>

## FFileRegion::FFileRegion

Source/Runtime/Core/Public/Serialization/FileRegions.h, строка 44 · function

```
FFileRegion::FFileRegion(uint64 InOffset,uint64 InLength,EFileRegionType InType)
```

AST · строки 44–48

```
45 Инициализирует — : Offset(InOffset) , Length(InLength) , Type(InType)
48 Пустое тело функции.
```

<a id="sym-1229682"></a>

## FFileRegion::AccumulateFileRegions

Source/Runtime/Core/Public/Serialization/FileRegions.h, строка 50 · prototype

```
void FFileRegion::AccumulateFileRegions(TArray<FFileRegion> & InOutRegions,int64 EntryOffset,int64 PayloadOffset,int64 EndOffset,TArrayView<const FFileRegion> InnerFileRegions)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202767)

<a id="sym-1229683"></a>

## FFileRegion::SerializeFileRegions

Source/Runtime/Core/Public/Serialization/FileRegions.h, строка 51 · prototype

```
void FFileRegion::SerializeFileRegions(class FArchive & Ar,TArray<FFileRegion> & Regions)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202766)

<a id="sym-1229684"></a>

## FFileRegion::LoadFromCompactBinary

Source/Runtime/Core/Public/Serialization/FileRegions.h, строка 54 · prototype

```
bool FFileRegion::LoadFromCompactBinary(FCbFieldView Obj,FFileRegion & OutRegion)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202765)

<a id="sym-1229685"></a>

## FFileRegion::SelectType

Source/Runtime/Core/Public/Serialization/FileRegions.h, строка 56 · function

```
EFileRegionType FFileRegion::SelectType(EPixelFormat Format)
```

AST · строки 56–68

```
58 Выбор ветви — switch (Format)
60   Ветка PF_DXT1
60     Возвращает EFileRegionType::BC1
61   Ветка PF_DXT3
61     Возвращает EFileRegionType::BC2
62   Ветка PF_DXT5
62     Возвращает EFileRegionType::BC3
63   Ветка PF_BC4
63     Возвращает EFileRegionType::BC4
64   Ветка PF_BC5
64     Возвращает EFileRegionType::BC5
67 Возвращает EFileRegionType::None
```

<a id="sym-1229686"></a>

## FBinaryArchiveFormatter::FBinaryArchiveFormatter

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 24 · prototype

```
FBinaryArchiveFormatter::FBinaryArchiveFormatter(FArchive & InInner)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202769)

<a id="sym-1229687"></a>

## FBinaryArchiveFormatter::~FBinaryArchiveFormatter

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 25 · prototype

```
FBinaryArchiveFormatter::~FBinaryArchiveFormatter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202770)

<a id="sym-1229688"></a>

## FBinaryArchiveFormatter::HasDocumentTree

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 27 · prototype

```
bool FBinaryArchiveFormatter::HasDocumentTree() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202771)

<a id="sym-1229689"></a>

## FBinaryArchiveFormatter::GetUnderlyingArchive

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 28 · prototype

```
FArchive & FBinaryArchiveFormatter::GetUnderlyingArchive()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229738)

<a id="sym-1229690"></a>

## FBinaryArchiveFormatter::EnterRecord

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 30 · prototype

```
void FBinaryArchiveFormatter::EnterRecord()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229739)

<a id="sym-1229691"></a>

## FBinaryArchiveFormatter::LeaveRecord

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 31 · prototype

```
void FBinaryArchiveFormatter::LeaveRecord()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229740)

<a id="sym-1229692"></a>

## FBinaryArchiveFormatter::EnterField

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 32 · prototype

```
void FBinaryArchiveFormatter::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229741)

<a id="sym-1229693"></a>

## FBinaryArchiveFormatter::LeaveField

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 33 · prototype

```
void FBinaryArchiveFormatter::LeaveField()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229742)

<a id="sym-1229694"></a>

## FBinaryArchiveFormatter::TryEnterField

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 34 · prototype

```
bool FBinaryArchiveFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterIfWriting)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229743)

<a id="sym-1229695"></a>

## FBinaryArchiveFormatter::EnterArray

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 36 · prototype

```
void FBinaryArchiveFormatter::EnterArray(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229744)

<a id="sym-1229696"></a>

## FBinaryArchiveFormatter::LeaveArray

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 37 · prototype

```
void FBinaryArchiveFormatter::LeaveArray()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229745)

<a id="sym-1229697"></a>

## FBinaryArchiveFormatter::EnterArrayElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 38 · prototype

```
void FBinaryArchiveFormatter::EnterArrayElement()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229746)

<a id="sym-1229698"></a>

## FBinaryArchiveFormatter::LeaveArrayElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 39 · prototype

```
void FBinaryArchiveFormatter::LeaveArrayElement()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229747)

<a id="sym-1229699"></a>

## FBinaryArchiveFormatter::EnterStream

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 41 · prototype

```
void FBinaryArchiveFormatter::EnterStream()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229748)

<a id="sym-1229700"></a>

## FBinaryArchiveFormatter::LeaveStream

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 42 · prototype

```
void FBinaryArchiveFormatter::LeaveStream()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229749)

<a id="sym-1229701"></a>

## FBinaryArchiveFormatter::EnterStreamElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 43 · prototype

```
void FBinaryArchiveFormatter::EnterStreamElement()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229750)

<a id="sym-1229702"></a>

## FBinaryArchiveFormatter::LeaveStreamElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 44 · prototype

```
void FBinaryArchiveFormatter::LeaveStreamElement()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229751)

<a id="sym-1229703"></a>

## FBinaryArchiveFormatter::EnterMap

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 46 · prototype

```
void FBinaryArchiveFormatter::EnterMap(int32 & NumElements)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229752)

<a id="sym-1229704"></a>

## FBinaryArchiveFormatter::LeaveMap

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 47 · prototype

```
void FBinaryArchiveFormatter::LeaveMap()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229753)

<a id="sym-1229705"></a>

## FBinaryArchiveFormatter::EnterMapElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 48 · prototype

```
void FBinaryArchiveFormatter::EnterMapElement(FString & Name)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229754)

<a id="sym-1229706"></a>

## FBinaryArchiveFormatter::LeaveMapElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 49 · prototype

```
void FBinaryArchiveFormatter::LeaveMapElement()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229755)

<a id="sym-1229707"></a>

## FBinaryArchiveFormatter::EnterAttributedValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 51 · prototype

```
void FBinaryArchiveFormatter::EnterAttributedValue()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229756)

<a id="sym-1229708"></a>

## FBinaryArchiveFormatter::EnterAttribute

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 52 · prototype

```
void FBinaryArchiveFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229757)

<a id="sym-1229709"></a>

## FBinaryArchiveFormatter::EnterAttributedValueValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 53 · prototype

```
void FBinaryArchiveFormatter::EnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229758)

<a id="sym-1229710"></a>

## FBinaryArchiveFormatter::LeaveAttribute

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 54 · prototype

```
void FBinaryArchiveFormatter::LeaveAttribute()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229760)

<a id="sym-1229711"></a>

## FBinaryArchiveFormatter::LeaveAttributedValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 55 · prototype

```
void FBinaryArchiveFormatter::LeaveAttributedValue()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229761)

<a id="sym-1229712"></a>

## FBinaryArchiveFormatter::TryEnterAttribute

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 56 · prototype

```
bool FBinaryArchiveFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenWriting)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229762)

<a id="sym-1229713"></a>

## FBinaryArchiveFormatter::TryEnterAttributedValueValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 57 · prototype

```
bool FBinaryArchiveFormatter::TryEnterAttributedValueValue()
```

[Разбор связанной реализации](symbols-1230.md#sym-1229759)

<a id="sym-1229714"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 59 · prototype

```
void FBinaryArchiveFormatter::Serialize(uint8 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229763)

<a id="sym-1229715"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 60 · prototype

```
void FBinaryArchiveFormatter::Serialize(uint16 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229764)

<a id="sym-1229716"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 61 · prototype

```
void FBinaryArchiveFormatter::Serialize(uint32 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229765)

<a id="sym-1229717"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 62 · prototype

```
void FBinaryArchiveFormatter::Serialize(uint64 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229766)

<a id="sym-1229718"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 63 · prototype

```
void FBinaryArchiveFormatter::Serialize(int8 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229767)

<a id="sym-1229719"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 64 · prototype

```
void FBinaryArchiveFormatter::Serialize(int16 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229768)

<a id="sym-1229720"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 65 · prototype

```
void FBinaryArchiveFormatter::Serialize(int32 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229769)

<a id="sym-1229721"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 66 · prototype

```
void FBinaryArchiveFormatter::Serialize(int64 & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229770)

<a id="sym-1229722"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 67 · prototype

```
void FBinaryArchiveFormatter::Serialize(float & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229771)

<a id="sym-1229723"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 68 · prototype

```
void FBinaryArchiveFormatter::Serialize(double & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229772)

<a id="sym-1229724"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 69 · prototype

```
void FBinaryArchiveFormatter::Serialize(bool & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229773)

<a id="sym-1229725"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 70 · prototype

```
void FBinaryArchiveFormatter::Serialize(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229774)

<a id="sym-1229726"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 71 · prototype

```
void FBinaryArchiveFormatter::Serialize(FString & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229775)

<a id="sym-1229727"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 72 · prototype

```
void FBinaryArchiveFormatter::Serialize(FName & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229776)

<a id="sym-1229728"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 73 · prototype

```
void FBinaryArchiveFormatter::Serialize(UObject * & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229777)

<a id="sym-1229729"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 75 · prototype

```
void FBinaryArchiveFormatter::Serialize(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229778)

<a id="sym-1229730"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 77 · prototype

```
void FBinaryArchiveFormatter::Serialize(FText & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229779)

<a id="sym-1229731"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 78 · prototype

```
void FBinaryArchiveFormatter::Serialize(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229780)

<a id="sym-1229732"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 79 · prototype

```
void FBinaryArchiveFormatter::Serialize(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229781)

<a id="sym-1229733"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 80 · prototype

```
void FBinaryArchiveFormatter::Serialize(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229782)

<a id="sym-1229734"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 81 · prototype

```
void FBinaryArchiveFormatter::Serialize(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229783)

<a id="sym-1229735"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 82 · prototype

```
void FBinaryArchiveFormatter::Serialize(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229784)

<a id="sym-1229736"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 83 · prototype

```
void FBinaryArchiveFormatter::Serialize(TArray<uint8> & Value)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229785)

<a id="sym-1229737"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 84 · prototype

```
void FBinaryArchiveFormatter::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229786)

<a id="sym-1229738"></a>

## FBinaryArchiveFormatter::GetUnderlyingArchive

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 91 · function

```
FArchive & FBinaryArchiveFormatter::GetUnderlyingArchive()
```

Границы Ctags · строки 91–94

```
93 Возвращает Inner
```

<a id="sym-1229739"></a>

## FBinaryArchiveFormatter::EnterRecord

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 96 · function

```
void FBinaryArchiveFormatter::EnterRecord()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-1229740"></a>

## FBinaryArchiveFormatter::LeaveRecord

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 100 · function

```
void FBinaryArchiveFormatter::LeaveRecord()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1229741"></a>

## FBinaryArchiveFormatter::EnterField

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 104 · function

```
void FBinaryArchiveFormatter::EnterField(FArchiveFieldName Name)
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1229742"></a>

## FBinaryArchiveFormatter::LeaveField

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 108 · function

```
void FBinaryArchiveFormatter::LeaveField()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1229743"></a>

## FBinaryArchiveFormatter::TryEnterField

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 112 · function

```
bool FBinaryArchiveFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenWriting)
```

AST · строки 112–121

```
114 Объявляет — bool bValue = bEnterWhenWriting;
115 Операция — Inner << bValue
116 Если (bValue)
118   Вызывает EnterField(Name)
120 Возвращает bValue
```

<a id="sym-1229744"></a>

## FBinaryArchiveFormatter::EnterArray

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 123 · function

```
void FBinaryArchiveFormatter::EnterArray(int32 & NumElements)
```

AST · строки 123–126

```
125 Операция — Inner << NumElements
```

<a id="sym-1229745"></a>

## FBinaryArchiveFormatter::LeaveArray

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 128 · function

```
void FBinaryArchiveFormatter::LeaveArray()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1229746"></a>

## FBinaryArchiveFormatter::EnterArrayElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 132 · function

```
void FBinaryArchiveFormatter::EnterArrayElement()
```

AST · строки 132–134

```
133 Пустое тело функции.
```

<a id="sym-1229747"></a>

## FBinaryArchiveFormatter::LeaveArrayElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 136 · function

```
void FBinaryArchiveFormatter::LeaveArrayElement()
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-1229748"></a>

## FBinaryArchiveFormatter::EnterStream

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 140 · function

```
void FBinaryArchiveFormatter::EnterStream()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-1229749"></a>

## FBinaryArchiveFormatter::LeaveStream

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 144 · function

```
void FBinaryArchiveFormatter::LeaveStream()
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-1229750"></a>

## FBinaryArchiveFormatter::EnterStreamElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 148 · function

```
void FBinaryArchiveFormatter::EnterStreamElement()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-1229751"></a>

## FBinaryArchiveFormatter::LeaveStreamElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 152 · function

```
void FBinaryArchiveFormatter::LeaveStreamElement()
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-1229752"></a>

## FBinaryArchiveFormatter::EnterMap

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 156 · function

```
void FBinaryArchiveFormatter::EnterMap(int32 & NumElements)
```

AST · строки 156–159

```
158 Операция — Inner << NumElements
```

<a id="sym-1229753"></a>

## FBinaryArchiveFormatter::LeaveMap

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 161 · function

```
void FBinaryArchiveFormatter::LeaveMap()
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-1229754"></a>

## FBinaryArchiveFormatter::EnterMapElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 165 · function

```
void FBinaryArchiveFormatter::EnterMapElement(FString & Name)
```

AST · строки 165–168

```
167 Операция — Inner << Name
```

<a id="sym-1229755"></a>

## FBinaryArchiveFormatter::LeaveMapElement

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 170 · function

```
void FBinaryArchiveFormatter::LeaveMapElement()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-1229756"></a>

## FBinaryArchiveFormatter::EnterAttributedValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 174 · function

```
void FBinaryArchiveFormatter::EnterAttributedValue()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-1229757"></a>

## FBinaryArchiveFormatter::EnterAttribute

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 178 · function

```
void FBinaryArchiveFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-1229758"></a>

## FBinaryArchiveFormatter::EnterAttributedValueValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 182 · function

```
void FBinaryArchiveFormatter::EnterAttributedValueValue()
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-1229759"></a>

## FBinaryArchiveFormatter::TryEnterAttributedValueValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 186 · function

```
bool FBinaryArchiveFormatter::TryEnterAttributedValueValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–189

```
188 Возвращает false
```

<a id="sym-1229760"></a>

## FBinaryArchiveFormatter::LeaveAttribute

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 191 · function

```
void FBinaryArchiveFormatter::LeaveAttribute()
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-1229761"></a>

## FBinaryArchiveFormatter::LeaveAttributedValue

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 195 · function

```
void FBinaryArchiveFormatter::LeaveAttributedValue()
```

AST · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-1229762"></a>

## FBinaryArchiveFormatter::TryEnterAttribute

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 199 · function

```
bool FBinaryArchiveFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenWriting)
```

AST · строки 199–208

```
201 Объявляет — bool bValue = bEnterWhenWriting;
202 Операция — Inner << bValue
203 Если (bValue)
205   Вызывает EnterAttribute(AttributeName)
207 Возвращает bValue
```

<a id="sym-1229763"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 210 · function

```
void FBinaryArchiveFormatter::Serialize(uint8 & Value)
```

AST · строки 210–213

```
212 Операция — Inner << Value
```

<a id="sym-1229764"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 215 · function

```
void FBinaryArchiveFormatter::Serialize(uint16 & Value)
```

AST · строки 215–218

```
217 Операция — Inner << Value
```

<a id="sym-1229765"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 220 · function

```
void FBinaryArchiveFormatter::Serialize(uint32 & Value)
```

AST · строки 220–223

```
222 Операция — Inner << Value
```

<a id="sym-1229766"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 225 · function

```
void FBinaryArchiveFormatter::Serialize(uint64 & Value)
```

AST · строки 225–228

```
227 Операция — Inner << Value
```

<a id="sym-1229767"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 230 · function

```
void FBinaryArchiveFormatter::Serialize(int8 & Value)
```

AST · строки 230–233

```
232 Операция — Inner << Value
```

<a id="sym-1229768"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 235 · function

```
void FBinaryArchiveFormatter::Serialize(int16 & Value)
```

AST · строки 235–238

```
237 Операция — Inner << Value
```

<a id="sym-1229769"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 240 · function

```
void FBinaryArchiveFormatter::Serialize(int32 & Value)
```

AST · строки 240–243

```
242 Операция — Inner << Value
```

<a id="sym-1229770"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 245 · function

```
void FBinaryArchiveFormatter::Serialize(int64 & Value)
```

AST · строки 245–248

```
247 Операция — Inner << Value
```

<a id="sym-1229771"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 250 · function

```
void FBinaryArchiveFormatter::Serialize(float & Value)
```

AST · строки 250–253

```
252 Операция — Inner << Value
```

<a id="sym-1229772"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 255 · function

```
void FBinaryArchiveFormatter::Serialize(double & Value)
```

AST · строки 255–258

```
257 Операция — Inner << Value
```

<a id="sym-1229773"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 260 · function

```
void FBinaryArchiveFormatter::Serialize(bool & Value)
```

AST · строки 260–263

```
262 Операция — Inner << Value
```

<a id="sym-1229774"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 265 · function

```
void FBinaryArchiveFormatter::Serialize(UTF32CHAR & Value)
```

AST · строки 265–268

```
267 Операция — Inner << Value
```

<a id="sym-1229775"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 270 · function

```
void FBinaryArchiveFormatter::Serialize(FString & Value)
```

AST · строки 270–273

```
272 Операция — Inner << Value
```

<a id="sym-1229776"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 275 · function

```
void FBinaryArchiveFormatter::Serialize(FName & Value)
```

AST · строки 275–278

```
277 Операция — Inner << Value
```

<a id="sym-1229777"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 280 · function

```
void FBinaryArchiveFormatter::Serialize(UObject * & Value)
```

AST · строки 280–283

```
282 Операция — Inner << Value
```

<a id="sym-1229778"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 286 · function

```
void FBinaryArchiveFormatter::Serialize(Verse::VCell * & Value)
```

AST · строки 286–289

```
288 Операция — Inner << Value
```

<a id="sym-1229779"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 292 · function

```
void FBinaryArchiveFormatter::Serialize(FText & Value)
```

AST · строки 292–295

```
294 Операция — Inner << Value
```

<a id="sym-1229780"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 297 · function

```
void FBinaryArchiveFormatter::Serialize(FWeakObjectPtr & Value)
```

AST · строки 297–300

```
299 Операция — Inner << Value
```

<a id="sym-1229781"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 302 · function

```
void FBinaryArchiveFormatter::Serialize(FSoftObjectPtr & Value)
```

AST · строки 302–305

```
304 Операция — Inner << Value
```

<a id="sym-1229782"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 307 · function

```
void FBinaryArchiveFormatter::Serialize(FSoftObjectPath & Value)
```

AST · строки 307–310

```
309 Операция — Inner << Value
```

<a id="sym-1229783"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 312 · function

```
void FBinaryArchiveFormatter::Serialize(FLazyObjectPtr & Value)
```

AST · строки 312–315

```
314 Операция — Inner << Value
```

<a id="sym-1229784"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 317 · function

```
void FBinaryArchiveFormatter::Serialize(FObjectPtr & Value)
```

AST · строки 317–320

```
319 Операция — Inner << Value
```

<a id="sym-1229785"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 322 · function

```
void FBinaryArchiveFormatter::Serialize(TArray<uint8> & Data)
```

AST · строки 322–325

```
324 Операция — Inner << Data
```

<a id="sym-1229786"></a>

## FBinaryArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/Formatters/BinaryArchiveFormatter.h, строка 327 · function

```
void FBinaryArchiveFormatter::Serialize(void * Data,uint64 DataSize)
```

Передаёт управление Inner.Serialize с аргументами Data, DataSize. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает Inner.Serialize(Data, DataSize)
```

<a id="sym-1229787"></a>

## FLargeMemoryData::FLargeMemoryData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 20 · prototype

```
FLargeMemoryData::FLargeMemoryData(const int64 PreAllocateBytes=0)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202772)

<a id="sym-1229788"></a>

## FLargeMemoryData::~FLargeMemoryData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 21 · prototype

```
FLargeMemoryData::~FLargeMemoryData()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202773)

<a id="sym-1229789"></a>

## FLargeMemoryData::Write

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 24 · prototype

```
bool FLargeMemoryData::Write(void * InData,int64 InOffset,int64 InNum)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202774)

Комментарий исходника

```
Write data at the given offset. Returns true if the data was written.
```

<a id="sym-1229790"></a>

## FLargeMemoryData::Append

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 27 · function

```
UE_FORCEINLINE_HINT void FLargeMemoryData::Append(void * InData,int64 InNum)
```

Передаёт управление Write с аргументами InData, NumBytes, InNum. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Write(InData, NumBytes, InNum)
```

<a id="sym-1229791"></a>

## FLargeMemoryData::Read

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 33 · prototype

```
bool FLargeMemoryData::Read(void * OutData,int64 InOffset,int64 InNum) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202775)

Комментарий исходника

```
Read data at the given offset. Returns true if the data was read.
```

<a id="sym-1229792"></a>

## FLargeMemoryData::GetSize

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 36 · function

```
UE_FORCEINLINE_HINT int64 FLargeMemoryData::GetSize() const
```

AST · строки 36–39

```
38 Возвращает NumBytes
```

<a id="sym-1229793"></a>

## FLargeMemoryData::GetData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 42 · function

```
UE_FORCEINLINE_HINT uint8 * FLargeMemoryData::GetData()
```

AST · строки 42–45

```
44 Возвращает Data
```

<a id="sym-1229794"></a>

## FLargeMemoryData::GetData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 48 · function

```
UE_FORCEINLINE_HINT const uint8 * FLargeMemoryData::GetData() const
```

AST · строки 48–51

```
50 Возвращает Data
```

<a id="sym-1229795"></a>

## FLargeMemoryData::ReleaseOwnership

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 54 · prototype

```
uint8 * FLargeMemoryData::ReleaseOwnership()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202776)

Комментарий исходника

```
Releases ownership of the written data.
```

<a id="sym-1229796"></a>

## FLargeMemoryData::HasData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 57 · function

```
bool FLargeMemoryData::HasData() const
```

Результат определяет оператор != для левого операнда Data и правого операнда nullptr.

AST · строки 57–60

```
59 Возвращает Data != nullptr
```

<a id="sym-1229797"></a>

## FLargeMemoryData::Reserve

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 62 · prototype

```
void FLargeMemoryData::Reserve(int64 Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202777)

<a id="sym-1229798"></a>

## FLargeMemoryData::FLargeMemoryData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 67 · prototype

```
FLargeMemoryData::FLargeMemoryData(const FLargeMemoryData &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229799"></a>

## FLargeMemoryData::operator =

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 68 · prototype

```
FLargeMemoryData & FLargeMemoryData::operator =(const FLargeMemoryData &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229800"></a>

## FLargeMemoryData::GrowBuffer

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 80 · prototype

```
void FLargeMemoryData::GrowBuffer()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202778)

Комментарий исходника

```
Resizes the data buffer to at least NumBytes with some slack
```

<a id="sym-1229801"></a>

## FPooledLargeMemoryData::FPooledLargeMemoryData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 89 · prototype

```
FPooledLargeMemoryData::FPooledLargeMemoryData()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202779)

<a id="sym-1229802"></a>

## FPooledLargeMemoryData::~FPooledLargeMemoryData

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 90 · prototype

```
FPooledLargeMemoryData::~FPooledLargeMemoryData()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202782)

<a id="sym-1229803"></a>

## FPooledLargeMemoryData::Get

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 91 · function

```
FLargeMemoryData & FPooledLargeMemoryData::Get()
```

Границы Ctags · строки 91–91

```
91 Возвращает *Data
```

<a id="sym-1229804"></a>

## FPooledLargeMemoryData::Free

Source/Runtime/Core/Public/Serialization/LargeMemoryData.h, строка 93 · prototype

```
void FPooledLargeMemoryData::Free(FLargeMemoryData * Data)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202784)

<a id="sym-1229805"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ELargeMemoryReaderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1229806"></a>

## FLargeMemoryReader::FLargeMemoryReader

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 28 · prototype

```
FLargeMemoryReader::FLargeMemoryReader(const uint8 * InData,const int64 Num,ELargeMemoryReaderFlags InFlags=ELargeMemoryReaderFlags::None,const FName InArchiveName=NAME_None)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202785)

<a id="sym-1229807"></a>

## FLargeMemoryReader::Serialize

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 30 · prototype

```
void FLargeMemoryReader::Serialize(void * OutData,int64 Num)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202786)

<a id="sym-1229808"></a>

## FLargeMemoryReader::TotalSize

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 35 · prototype

```
int64 FLargeMemoryReader::TotalSize()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202787)

Комментарий исходника

```
Gets the total size of the data buffer
```

<a id="sym-1229809"></a>

## FLargeMemoryReader::GetArchiveName

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 43 · prototype

```
FString FLargeMemoryReader::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202788)

Комментарий исходника

```
Returns the name of the Archive.  Useful for getting the name of the package a struct or object
is in when a loading error occurs.

This is overridden for the specific Archive Types
```

<a id="sym-1229810"></a>

## FLargeMemoryReader::~FLargeMemoryReader

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 48 · prototype

```
FLargeMemoryReader::~FLargeMemoryReader()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202789)

Комментарий исходника

```
Destructor
```

<a id="sym-1229811"></a>

## FLargeMemoryReader::FLargeMemoryReader

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 53 · prototype

```
FLargeMemoryReader::FLargeMemoryReader(const FLargeMemoryReader &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229812"></a>

## FLargeMemoryReader::operator =

Source/Runtime/Core/Public/Serialization/LargeMemoryReader.h, строка 54 · prototype

```
FLargeMemoryReader & FLargeMemoryReader::operator =(const FLargeMemoryReader &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229813"></a>

## FLargeMemoryWriter::FLargeMemoryWriter

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 20 · prototype

```
FLargeMemoryWriter::FLargeMemoryWriter(const int64 PreAllocateBytes=0,bool bIsPersistent=false,const TCHAR * InFilename=nullptr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202790)

<a id="sym-1229814"></a>

## FLargeMemoryWriter::~FLargeMemoryWriter

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 21 · prototype

```
FLargeMemoryWriter::~FLargeMemoryWriter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202791)

<a id="sym-1229815"></a>

## FLargeMemoryWriter::Serialize

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 23 · prototype

```
void FLargeMemoryWriter::Serialize(void * InData,int64 Num)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202792)

<a id="sym-1229816"></a>

## FLargeMemoryWriter::GetArchiveName

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 31 · prototype

```
FString FLargeMemoryWriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202793)

Комментарий исходника

```
Returns the name of the Archive.  Useful for getting the name of the package a struct or object
is in when a loading error occurs.

This is overridden for the specific Archive Types
```

<a id="sym-1229817"></a>

## FLargeMemoryWriter::TotalSize

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 36 · function

```
int64 FLargeMemoryWriter::TotalSize()
```

Возвращает результат Data.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Data.GetSize()
```

<a id="sym-1229818"></a>

## FLargeMemoryWriter::GetData

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 44 · prototype

```
uint8 * FLargeMemoryWriter::GetData() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202794)

Комментарий исходника

```
Returns the written data. To release this archive's ownership of the data, call ReleaseOwnership()
```

<a id="sym-1229819"></a>

## FLargeMemoryWriter::GetView

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 53 · function

```
FMemoryView FLargeMemoryWriter::GetView() const
```

AST · строки 53–53

```
53 Возвращает MakeMemoryView(GetData(), Data.GetSize())
```

<a id="sym-1229820"></a>

## FLargeMemoryWriter::ReleaseOwnership

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 61 · function

```
UE_FORCEINLINE_HINT uint8 * FLargeMemoryWriter::ReleaseOwnership()
```

Возвращает результат Data.ReleaseOwnership без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Data.ReleaseOwnership()
```

<a id="sym-1229821"></a>

## FLargeMemoryWriter::Reserve

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 69 · function

```
void FLargeMemoryWriter::Reserve(int64 Size)
```

Передаёт управление Data.Reserve с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Data.Reserve(Size)
```

<a id="sym-1229822"></a>

## FLargeMemoryWriter::FLargeMemoryWriter

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 79 · prototype

```
FLargeMemoryWriter::FLargeMemoryWriter(const FLargeMemoryWriter &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1229823"></a>

## FLargeMemoryWriter::operator =

Source/Runtime/Core/Public/Serialization/LargeMemoryWriter.h, строка 80 · prototype

```
FLargeMemoryWriter & FLargeMemoryWriter::operator =(const FLargeMemoryWriter &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1229824"></a>

## FLoadTimeProfilerTrace::FRequestGroupScope::FRequestGroupScope

Source/Runtime/Core/Public/Serialization/LoadTimeTrace.h, строка 31 · function

```
FLoadTimeProfilerTrace::FRequestGroupScope::FRequestGroupScope(const TCHAR * InFormatString,Types...FormatArgs)
```

AST · строки 31–36

```
33 Записывает в FormatString значение InFormatString
34 Записывает в FormatArgsSize значение FFormatArgsTrace::EncodeArguments(FormatArgsBuffer, FormatArgs...)
35 Вызывает OutputBegin()
```

<a id="sym-1229825"></a>

## FLoadTimeProfilerTrace::FRequestGroupScope::~FRequestGroupScope

Source/Runtime/Core/Public/Serialization/LoadTimeTrace.h, строка 38 · prototype

```
FLoadTimeProfilerTrace::FRequestGroupScope::~FRequestGroupScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1229826"></a>

## FLoadTimeProfilerTrace::FRequestGroupScope::OutputBegin

Source/Runtime/Core/Public/Serialization/LoadTimeTrace.h, строка 41 · prototype

```
void FLoadTimeProfilerTrace::FRequestGroupScope::OutputBegin()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202796)

<a id="sym-1229827"></a>

## FMappedName::FMappedName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 37 · prototype

```
FMappedName::FMappedName()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229828"></a>

## FMappedName::Create

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 39 · function

```
FMappedName FMappedName::Create(const uint32 InIndex,const uint32 InNumber,EType InType)
```

AST · строки 39–43

```
41 Вызывает check(InIndex < (1 << TypeShift))
42 Возвращает FMappedName((uint32(InType) << TypeShift) | InIndex, InNumber)
```

<a id="sym-1229829"></a>

## FMappedName::FromMinimalName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 45 · function

```
FMappedName FMappedName::FromMinimalName(const FMinimalName & MinimalName)
```

AST · строки 45–48

```
47 Возвращает *reinterpret_cast<const FMappedName*>(&MinimalName)
```

<a id="sym-1229830"></a>

## FMappedName::IsResolvedToMinimalName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 50 · function

```
bool FMappedName::IsResolvedToMinimalName(const FMinimalName & MinimalName)
```

AST · строки 50–55

```
53 Объявляет — const FMappedName MappedName = FromMinimalName(MinimalName);
54 Возвращает MappedName.IsValid()
```

<a id="sym-1229831"></a>

## FMappedName::SafeMinimalNameToName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 57 · function

```
FName FMappedName::SafeMinimalNameToName(const FMinimalName & MinimalName)
```

AST · строки 57–60

```
59 Возвращает IsResolvedToMinimalName(MinimalName) ? MinimalNameToName(MinimalName) : NAME_None
```

<a id="sym-1229832"></a>

## FMappedName::ToUnresolvedMinimalName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 62 · function

```
FMinimalName FMappedName::ToUnresolvedMinimalName() const
```

AST · строки 62–65

```
64 Возвращает *reinterpret_cast<const FMinimalName*>(this)
```

<a id="sym-1229833"></a>

## FMappedName::IsValid

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 67 · function

```
bool FMappedName::IsValid() const
```

AST · строки 67–70

```
69 Возвращает Index != InvalidIndex && Number != InvalidIndex
```

<a id="sym-1229834"></a>

## FMappedName::GetType

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 72 · function

```
EType FMappedName::GetType() const
```

AST · строки 72–75

```
74 Возвращает static_cast<EType>(uint32((Index & TypeMask) >> TypeShift))
```

<a id="sym-1229835"></a>

## FMappedName::IsGlobal

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 77 · function

```
bool FMappedName::IsGlobal() const
```

AST · строки 77–80

```
79 Возвращает ((Index & TypeMask) >> TypeShift) != 0
```

<a id="sym-1229836"></a>

## FMappedName::GetIndex

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 82 · function

```
uint32 FMappedName::GetIndex() const
```

AST · строки 82–85

```
84 Возвращает Index & IndexMask
```

<a id="sym-1229837"></a>

## FMappedName::GetNumber

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 87 · function

```
uint32 FMappedName::GetNumber() const
```

AST · строки 87–90

```
89 Возвращает Number
```

<a id="sym-1229838"></a>

## FMappedName::operator !=

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 92 · function

```
bool FMappedName::operator !=(FMappedName Other) const
```

AST · строки 92–95

```
94 Возвращает Index != Other.Index || Number != Other.Number
```

<a id="sym-1229839"></a>

## FMappedName::ResolveName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 97 · function

```
FName FMappedName::ResolveName(TConstArrayView<FDisplayNameEntryId> Names) const
```

AST · строки 97–100

```
99 Возвращает Names[GetIndex()].ToName(GetNumber())
```

<a id="sym-1229840"></a>

## FMappedName::FMappedName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 105 · function

```
FMappedName::FMappedName(const uint32 InIndex,const uint32 InNumber)
```

AST · строки 105–107

```
106 Инициализирует — : Index(InIndex) , Number(InNumber)
107 Пустое тело функции.
```

<a id="sym-1229841"></a>

## FNameMap::Num

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 119 · function

```
int32 FNameMap::Num() const
```

Возвращает результат NameEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает NameEntries.Num()
```

<a id="sym-1229842"></a>

## FNameMap::Load

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 124 · prototype

```
void FNameMap::Load(FArchive & Ar,FMappedName::EType NameMapType)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202798)

<a id="sym-1229843"></a>

## FNameMap::GetName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 126 · function

```
FName FNameMap::GetName(const FMappedName & MappedName) const
```

AST · строки 126–132

```
128 Вызывает check(MappedName.GetType() == NameMapType)
129 Вызывает check(MappedName.GetIndex() < uint32(NameEntries.Num()))
131 Возвращает NameEntries[MappedName.GetIndex()].ToName(MappedName.GetNumber())
```

<a id="sym-1229844"></a>

## FNameMap::TryGetName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 134 · function

```
bool FNameMap::TryGetName(const FMappedName & MappedName,FName & OutName) const
```

AST · строки 134–147

```
136 Вызывает check(MappedName.GetType() == NameMapType)
138 Объявляет — uint32 Index = MappedName.GetIndex();
139 Если (Index < uint32(NameEntries.Num()))
141   Записывает в OutName значение NameEntries[MappedName.GetIndex()].ToName(MappedName.GetNumber())
143   Возвращает true
146 Возвращает false
```

<a id="sym-1229845"></a>

## FNameMap::GetMinimalName

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 149 · function

```
FMinimalName FNameMap::GetMinimalName(const FMappedName & MappedName) const
```

AST · строки 149–153

```
152 Возвращает NameToMinimalName(GetName(MappedName))
```

<a id="sym-1229846"></a>

## FNameMap::begin

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 156 · function

```
RangedForConstIteratorType FNameMap::begin() const
```

Возвращает результат NameEntries.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает NameEntries.begin()
```

<a id="sym-1229847"></a>

## FNameMap::end

Source/Runtime/Core/Public/Serialization/MappedName.h, строка 157 · function

```
RangedForConstIteratorType FNameMap::end() const
```

Возвращает результат NameEntries.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает NameEntries.end()
```

<a id="sym-1229848"></a>

## FMemoryArchive::GetArchiveName

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 23 · function

```
FString FMemoryArchive::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FMemoryArchive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("FMemoryArchive")
```

<a id="sym-1229849"></a>

## FMemoryArchive::Seek

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 25 · function

```
void FMemoryArchive::Seek(int64 InPos)
```

Выполняет присваивание Offset из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Offset значение InPos
```

<a id="sym-1229850"></a>

## FMemoryArchive::Tell

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 29 · function

```
int64 FMemoryArchive::Tell()
```

AST · строки 29–32

```
31 Возвращает Offset
```

<a id="sym-1229851"></a>

## FMemoryArchive::operator <<

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 36 · function

```
FArchive & FMemoryArchive::operator <<(class FName & N)
```

Границы Ctags · строки 36–51

```
39 Если (IsLoading())
41   Объявляет — FString StringName;
42   Операция — *this << StringName
43   Записывает в N значение FName(*StringName)
45 Иначе
47   Объявляет — FString StringName = N.ToString();
48   Операция — *this << StringName
50 Возвращает *this
```

<a id="sym-1229852"></a>

## FMemoryArchive::operator <<

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 53 · function

```
FArchive & FMemoryArchive::operator <<(class UObject * & Res)
```

Границы Ctags · строки 53–58

```
56 Вызывает check(0)
57 Возвращает *this
```

<a id="sym-1229853"></a>

## FMemoryArchive::operator <<

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 61 · function

```
FArchive & FMemoryArchive::operator <<(Verse::VCell * & Res)
```

Границы Ctags · строки 61–66

```
64 Вызывает check(0)
65 Возвращает *this
```

<a id="sym-1229854"></a>

## FMemoryArchive::FMemoryArchive

Source/Runtime/Core/Public/Serialization/MemoryArchive.h, строка 72 · function

```
FMemoryArchive::FMemoryArchive()
```

AST · строки 72–75

```
73 Инициализирует — : FArchive(), Offset(0)
74 Пустое тело функции.
```

<a id="sym-1229855"></a>

## TMemoryHasher::TMemoryHasher

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 25 · function

```
TMemoryHasher::TMemoryHasher()
```

AST · строки 25–30

```
26 Инициализирует — : FMemoryArchive()
28 Вызывает this->SetIsSaving(true)
29 Вызывает this->SetIsPersistent(false)
```

<a id="sym-1229856"></a>

## TMemoryHasher::Serialize

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 32 · function

```
void TMemoryHasher::Serialize(void * Data,int64 Num)
```

AST · строки 32–35

```
34 Вызывает BuilderState.Update(reinterpret_cast<uint8*>(Data), Num)
```

<a id="sym-1229857"></a>

## TMemoryHasher::Finalize

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 37 · function

```
HashDigest TMemoryHasher::Finalize()
```

Возвращает результат BuilderState.Finalize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает BuilderState.Finalize()
```

<a id="sym-1229858"></a>

## TMemoryHasher::GetArchiveName

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 48 · function

```
FString TMemoryHasher::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "TMemoryHasherTemplate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("TMemoryHasherTemplate")
```

<a id="sym-1229859"></a>

## TMemoryHasher::TotalSize

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 50 · function

```
int64 TMemoryHasher::TotalSize()
```

AST · строки 50–53

```
52 Возвращает 0
```

<a id="sym-1229860"></a>

## UE::THashingArchiveProxy::Serialize

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 76 · function

```
void UE::THashingArchiveProxy::Serialize(void * V,int64 Length)
```

AST · строки 76–80

```
78 Вызывает FArchiveProxy::Serialize(V, Length)
79 Вызывает HashBuilder.Update(V, uint64(Length))
```

<a id="sym-1229861"></a>

## UE::THashingArchiveProxy::Seek

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 82 · function

```
void UE::THashingArchiveProxy::Seek(int64 InPos)
```

AST · строки 82–86

```
84 Вызывает checkf(InPos == Tell(), TEXT("A hash cannot be computed when serialization relies on seeking."))
85 Вызывает FArchiveProxy::Seek(InPos)
```

<a id="sym-1229862"></a>

## UE::THashingArchiveProxy::GetHash

Source/Runtime/Core/Public/Serialization/MemoryHasher.h, строка 88 · function

```
decltype(DeclVal<HashBuilderType> ().Finalize ()) UE::THashingArchiveProxy::GetHash()
```

Возвращает результат HashBuilder.Finalize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает HashBuilder.Finalize()
```

<a id="sym-1229863"></a>

## FPointerTableBase::~FPointerTableBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 51 · prototype

```
FPointerTableBase::~FPointerTableBase()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229864"></a>

## FPointerTableBase::AddIndexedPointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 52 · prototype

```
int32 FPointerTableBase::AddIndexedPointer(const FTypeLayoutDesc & TypeDesc,void * Ptr)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1229865"></a>

## FPointerTableBase::GetIndexedPointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 53 · prototype

```
void * FPointerTableBase::GetIndexedPointer(const FTypeLayoutDesc & TypeDesc,uint32 i) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1229866"></a>

## FPointerTableBase::SaveToArchive

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 55 · prototype

```
void FPointerTableBase::SaveToArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,const void * FrozenObject) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202884)

<a id="sym-1229867"></a>

## FPointerTableBase::LoadFromArchive

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 56 · prototype

```
bool FPointerTableBase::LoadFromArchive(FArchive & Ar,const FPlatformTypeLayoutParameters & LayoutParams,void * FrozenObject)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202885)

<a id="sym-1229868"></a>

## FPointerTableBase::AddTypeDependency

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 59 · prototype

```
int32 FPointerTableBase::AddTypeDependency(const FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202886)

<a id="sym-1229869"></a>

## FPointerTableBase::GetTypeDependency

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 60 · function

```
const FTypeLayoutDesc * FPointerTableBase::GetTypeDependency(int32 Index) const
```

Возвращает результат индексирования TypeDependencies значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа TypeDependencies.

AST · строки 60–60

```
60 Возвращает TypeDependencies[Index]
```

<a id="sym-1229870"></a>

## FPointerTableBase::AddTypeDependency

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 64 · function

```
int32 FPointerTableBase::AddTypeDependency(const FTypeLayoutDesc & TypeDesc)
```

AST · строки 64–64

```
64 Возвращает INDEX_NONE
```

<a id="sym-1229871"></a>

## FPointerTableBase::GetTypeDependency

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 65 · function

```
const FTypeLayoutDesc * FPointerTableBase::GetTypeDependency(int32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-1229872"></a>

## TMemoryImageObject::TMemoryImageObject

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 72 · function

```
TMemoryImageObject::TMemoryImageObject()
```

AST · строки 72–72

```
72 Инициализирует — : TypeDesc(nullptr), Object(nullptr), FrozenSize(0u)
72 Пустое тело функции.
```

<a id="sym-1229873"></a>

## TMemoryImageObject::TMemoryImageObject

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 74 · function

```
TMemoryImageObject::TMemoryImageObject(const FTypeLayoutDesc & InTypeDesc,T * InObject,uint32 InFrozenSize)
```

AST · строки 74–78

```
75 Инициализирует — : TypeDesc(&InTypeDesc) , Object(InObject) , FrozenSize(InFrozenSize)
78 Пустое тело функции.
```

<a id="sym-1229874"></a>

## TMemoryImageObject::TMemoryImageObject

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 81 · function

```
TMemoryImageObject::TMemoryImageObject(TOther * InObject)
```

AST · строки 81–85

```
82 Инициализирует — : TypeDesc(InObject ? &GetTypeLayoutDesc(nullptr, *InObject) : nullptr) , Object(InObject) , FrozenSize(0u)
85 Пустое тело функции.
```

<a id="sym-1229875"></a>

## TMemoryImageObject::TMemoryImageObject

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 88 · function

```
TMemoryImageObject::TMemoryImageObject(const TMemoryImageObject<TOther> & Rhs)
```

AST · строки 88–92

```
89 Инициализирует — : TypeDesc(Rhs.TypeDesc) , Object(static_cast<T*>(Rhs.Object)) , FrozenSize(Rhs.FrozenSize)
92 Пустое тело функции.
```

<a id="sym-1229876"></a>

## TMemoryImageObject::Destroy

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 94 · prototype

```
void TMemoryImageObject::Destroy(const FPointerTableBase * PointerTable)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229881)

<a id="sym-1229877"></a>

## TMemoryImageObject::Freeze

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 97 · prototype

```
bool TMemoryImageObject::Freeze(FPointerTableBase * PointerTable)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229882)

Комментарий исходника

```
Returns true if the frozen/unfrozen state of the object was changed
```

<a id="sym-1229878"></a>

## TMemoryImageObject::Unfreeze

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 98 · prototype

```
bool TMemoryImageObject::Unfreeze(const FPointerTableBase * PointerTable)
```

[Разбор связанной реализации](symbols-1230.md#sym-1229883)

<a id="sym-1229879"></a>

## FreezeMemoryImageObject

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 106 · prototype

```
FMemoryImageObject FreezeMemoryImageObject(const void * Object,const FTypeLayoutDesc & TypeDesc,FPointerTableBase * PointerTable)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202887)

<a id="sym-1229880"></a>

## UnfreezeMemoryImageObject

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 107 · prototype

```
void * UnfreezeMemoryImageObject(const void * FrozenObject,const FTypeLayoutDesc & TypeDesc,const FPointerTableBase * PointerTable)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202888)

<a id="sym-1229881"></a>

## TMemoryImageObject::Destroy

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 110 · function

```
void TMemoryImageObject::Destroy(const FPointerTableBase * PointerTable)
```

AST · строки 110–125

```
112 Если (Object)
114   Вызывает InternalDeleteObjectFromLayout(Object, *TypeDesc, PointerTable, FrozenSize > 0u)
115   Если (FrozenSize > 0u)
120     Вызывает FMemory::Free(Object)
122   Записывает в Object значение nullptr
123   Записывает в FrozenSize значение 0u
```

<a id="sym-1229882"></a>

## TMemoryImageObject::Freeze

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 129 · function

```
bool TMemoryImageObject::Freeze(FPointerTableBase * PointerTable)
```

AST · строки 129–140

```
131 Если (FrozenSize == 0u && Object)
133   Объявляет — const FMemoryImageObject FrozenContent = FreezeMemoryImageObject(Object, *TypeDesc, PointerTable);
134   Вызывает Destroy(nullptr)
135   Записывает в Object значение static_cast<T*>(FrozenContent.Object)
136   Записывает в FrozenSize значение FrozenContent.FrozenSize
137   Возвращает true
139 Возвращает false
```

<a id="sym-1229883"></a>

## TMemoryImageObject::Unfreeze

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 143 · function

```
bool TMemoryImageObject::Unfreeze(const FPointerTableBase * PointerTable)
```

AST · строки 143–154

```
145 Если (FrozenSize > 0u)
147   Объявляет — void* UnfrozenObject = UnfreezeMemoryImageObject(Object, *TypeDesc, PointerTable);
148   Вызывает Destroy(PointerTable)
149   Записывает в Object значение static_cast<T*>(UnfrozenObject)
150   Записывает в FrozenSize значение 0u
151   Возвращает true
153 Возвращает false
```

<a id="sym-1229884"></a>

## FMemoryImageVTablePointer::operator ==

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 162 · function

```
bool FMemoryImageVTablePointer::operator ==(const FMemoryImageVTablePointer & Rhs) const
```

AST · строки 162–165

```
164 Возвращает TypeNameHash == Rhs.TypeNameHash && VTableOffset == Rhs.VTableOffset && Offset == Rhs.Offset
```

<a id="sym-1229885"></a>

## FMemoryImageVTablePointer::operator !=

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 166 · function

```
bool FMemoryImageVTablePointer::operator !=(const FMemoryImageVTablePointer & Rhs) const
```

AST · строки 166–169

```
168 Возвращает !(*this == Rhs)
```

<a id="sym-1229886"></a>

## FMemoryImageVTablePointer::operator <

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 170 · function

```
bool FMemoryImageVTablePointer::operator <(const FMemoryImageVTablePointer & Rhs) const
```

AST · строки 170–175

```
172 Если (TypeNameHash != Rhs.TypeNameHash)
172   Возвращает TypeNameHash < Rhs.TypeNameHash
173 Если (VTableOffset != Rhs.VTableOffset)
173   Возвращает VTableOffset < Rhs.VTableOffset
174 Возвращает Offset < Rhs.Offset
```

<a id="sym-1229887"></a>

## FMemoryImageNamePointer::operator ==

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 183 · function

```
bool FMemoryImageNamePointer::operator ==(const FMemoryImageNamePointer & Rhs) const
```

AST · строки 183–186

```
185 Возвращает Offset == Rhs.Offset && Name.Compare(Rhs.Name) == 0
```

<a id="sym-1229888"></a>

## FMemoryImageNamePointer::operator !=

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 187 · function

```
bool FMemoryImageNamePointer::operator !=(const FMemoryImageNamePointer & Rhs) const
```

AST · строки 187–190

```
189 Возвращает !(*this == Rhs)
```

<a id="sym-1229889"></a>

## FMemoryImageNamePointer::operator <

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 191 · function

```
bool FMemoryImageNamePointer::operator <(const FMemoryImageNamePointer & Rhs) const
```

AST · строки 191–198

```
193 Если (Name != Rhs.Name)
195   Возвращает Name.LexicalLess(Rhs.Name)
197 Возвращает Offset < Rhs.Offset
```

<a id="sym-1229890"></a>

## FMemoryImageResult::SaveToArchive

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 210 · prototype

```
void FMemoryImageResult::SaveToArchive(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202891)

<a id="sym-1229891"></a>

## FMemoryImageResult::ApplyPatches

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 211 · prototype

```
bool FMemoryImageResult::ApplyPatches(void * FrozenObject,uint64 FrozenObjectSize) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202895)

<a id="sym-1229892"></a>

## FMemoryImageResult::LoadFromArchive

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 212 · prototype

```
FMemoryImageObject FMemoryImageResult::LoadFromArchive(FArchive & Ar,const FTypeLayoutDesc & TypeDesc,FPointerTableBase * PointerTable,FPlatformTypeLayoutParameters & OutLayoutParameters)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202896)

<a id="sym-1229893"></a>

## FMemoryImageSection::FMemoryImageSection

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 225 · function

```
FMemoryImageSection::FMemoryImageSection(FMemoryImage * InImage)
```

AST · строки 225–228

```
226 Инициализирует — : ParentImage(InImage) , MaxAlignment(1u)
228 Пустое тело функции.
```

<a id="sym-1229894"></a>

## FMemoryImageSection::GetOffset

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 230 · function

```
uint32 FMemoryImageSection::GetOffset() const
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает Bytes.Num()
```

<a id="sym-1229895"></a>

## FMemoryImageSection::WriteAlignment

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 232 · function

```
uint32 FMemoryImageSection::WriteAlignment(uint32 Alignment)
```

AST · строки 232–239

```
234 Объявляет — const uint32 PrevSize = Bytes.Num();
235 Объявляет — const uint32 Offset = Align(PrevSize, Alignment);
236 Вызывает Bytes.SetNumZeroed(Offset)
237 Записывает в MaxAlignment значение FMath::Max(MaxAlignment, Alignment)
238 Возвращает Offset
```

<a id="sym-1229896"></a>

## FMemoryImageSection::WritePaddingToSize

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 241 · function

```
void FMemoryImageSection::WritePaddingToSize(uint32 Offset)
```

AST · строки 241–245

```
243 Вызывает check(Offset >= (uint32)Bytes.Num())
244 Вызывает Bytes.SetNumZeroed(Offset)
```

<a id="sym-1229897"></a>

## FMemoryImageSection::WriteBytes

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 247 · function

```
uint32 FMemoryImageSection::WriteBytes(const void * Data,uint32 Size)
```

AST · строки 247–253

```
249 Объявляет — const uint32 Offset = GetOffset();
250 Вызывает Bytes.SetNumUninitialized(Offset + Size)
251 Вызывает FMemory::Memcpy(Bytes.GetData() + Offset, Data, Size)
252 Возвращает Offset
```

<a id="sym-1229898"></a>

## FMemoryImageSection::WriteZeroBytes

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 255 · function

```
uint32 FMemoryImageSection::WriteZeroBytes(int32 Num)
```

AST · строки 255–260

```
257 Объявляет — const uint32 Offset = GetOffset();
258 Вызывает Bytes.SetNumZeroed(Offset + Num)
259 Возвращает Offset
```

<a id="sym-1229899"></a>

## FMemoryImageSection::WriteBytes

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 263 · function

```
uint32 FMemoryImageSection::WriteBytes(const T & Data)
```

AST · строки 263–263

```
263 Возвращает WriteBytes(&Data, sizeof(T))
```

<a id="sym-1229900"></a>

## FMemoryImageSection::WritePointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 265 · prototype

```
FMemoryImageSection * FMemoryImageSection::WritePointer(const FTypeLayoutDesc & StaticTypeDesc,const FTypeLayoutDesc & DerivedTypeDesc,uint32 * OutOffsetToBase=nullptr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202899)

<a id="sym-1229901"></a>

## FMemoryImageSection::WriteRawPointerSizedBytes

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 266 · prototype

```
uint32 FMemoryImageSection::WriteRawPointerSizedBytes(uint64 PointerValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202900)

<a id="sym-1229902"></a>

## FMemoryImageSection::WriteVTable

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 267 · prototype

```
uint32 FMemoryImageSection::WriteVTable(const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202901)

<a id="sym-1229903"></a>

## FMemoryImageSection::WriteFMemoryImageName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 268 · prototype

```
uint32 FMemoryImageSection::WriteFMemoryImageName(int32 NumBytes,const FName & Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202902)

<a id="sym-1229904"></a>

## FMemoryImageSection::WriteFScriptName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 269 · prototype

```
uint32 FMemoryImageSection::WriteFScriptName(const FScriptName & Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202903)

<a id="sym-1229905"></a>

## FMemoryImageSection::Flatten

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 270 · prototype

```
uint32 FMemoryImageSection::Flatten(FMemoryImageResult & OutResult) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202904)

<a id="sym-1229906"></a>

## FMemoryImageSection::ComputeHash

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 272 · prototype

```
void FMemoryImageSection::ComputeHash()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202906)

<a id="sym-1229907"></a>

## FMemoryImage::FMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 287 · function

```
FMemoryImage::FMemoryImage()
```

AST · строки 287–293

```
288 Инициализирует — : PointerTable(nullptr) , PrevPointerTable(nullptr) , CurrentStruct(nullptr)
292 Вызывает HostLayoutParameters.InitializeForCurrent()
```

<a id="sym-1229908"></a>

## FMemoryImage::GetPointerTable

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 295 · function

```
FPointerTableBase & FMemoryImage::GetPointerTable() const
```

Границы Ctags · строки 295–295

```
295 Вызывает check(PointerTable)
295 Возвращает *PointerTable
```

<a id="sym-1229909"></a>

## FMemoryImage::GetPrevPointerTable

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 296 · function

```
const FPointerTableBase & FMemoryImage::GetPrevPointerTable() const
```

Границы Ctags · строки 296–296

```
296 Вызывает check(PrevPointerTable)
296 Возвращает *PrevPointerTable
```

<a id="sym-1229910"></a>

## FMemoryImage::AllocateSection

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 298 · function

```
FMemoryImageSection * FMemoryImage::AllocateSection()
```

AST · строки 298–304

```
300 Объявляет — FMemoryImageSection* Section = new FMemoryImageSection(this);
302 Вызывает Sections.Add(Section)
303 Возвращает Section
```

<a id="sym-1229911"></a>

## FMemoryImage::Flatten

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 309 · prototype

```
void FMemoryImage::Flatten(FMemoryImageResult & OutResult,bool bMergeDuplicateSections=false)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202907)

Комментарий исходника

```
Merging duplicate sections will make the resulting memory image smaller.
This will only work for data that is expected to be read-only after freezing.  Merging sections will break any manual fix-ups applied to the frozen data
```

<a id="sym-1229912"></a>

## FFrozenMemoryImagePtr::IsFrozen

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 340 · function

```
bool FFrozenMemoryImagePtr::IsFrozen() const
```

AST · строки 340–343

```
342 Возвращает (Packed & bIsFrozenMask) != 0
```

<a id="sym-1229913"></a>

## FFrozenMemoryImagePtr::SetIsFrozen

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 345 · function

```
void FFrozenMemoryImagePtr::SetIsFrozen(bool bTrue)
```

AST · строки 345–348

```
347 Записывает в Packed значение (Packed & ~bIsFrozenMask) | (bTrue ? 1 : 0)
```

<a id="sym-1229914"></a>

## FFrozenMemoryImagePtr::GetOffsetFromThis

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 351 · function

```
int64 FFrozenMemoryImagePtr::GetOffsetFromThis() const
```

AST · строки 351–357

```
355 Операция — static_assert(OffsetShift + OffsetBits == 64);
356 Возвращает static_cast<int64>(Packed/* & OffsetMask*/) >> OffsetShift
```

<a id="sym-1229915"></a>

## FFrozenMemoryImagePtr::SetOffsetFromThis

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 359 · function

```
void FFrozenMemoryImagePtr::SetOffsetFromThis(int64 Offset)
```

AST · строки 359–362

```
361 Записывает в Packed значение (Packed & ~OffsetMask) | (static_cast<uint64>(Offset << OffsetShift) & OffsetMask)
```

<a id="sym-1229916"></a>

## FFrozenMemoryImagePtr::GetTypeIndex

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 365 · function

```
int32 FFrozenMemoryImagePtr::GetTypeIndex() const
```

AST · строки 365–368

```
367 Возвращает static_cast<int32>((Packed & TypeIndexMask) >> TypeIndexShift) - 1
```

<a id="sym-1229917"></a>

## FFrozenMemoryImagePtr::SetTypeIndex

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 370 · function

```
void FFrozenMemoryImagePtr::SetTypeIndex(int32 TypeIndex)
```

AST · строки 370–375

```
372 Операция — static_assert(INDEX_NONE == -1, "TypeIndex cannot store INDEX_NONE when it's not -1");
374 Записывает в Packed значение (Packed & ~TypeIndexMask) | ((static_cast<uint64>(TypeIndex + 1) << TypeIndexShift) & TypeIndexMask)
```

<a id="sym-1229918"></a>

## TMemoryImagePtr::IsFrozen

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 384 · function

```
bool TMemoryImagePtr::IsFrozen() const
```

Возвращает результат Frozen.IsFrozen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает Frozen.IsFrozen()
```

<a id="sym-1229919"></a>

## TMemoryImagePtr::IsValid

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 385 · function

```
bool TMemoryImagePtr::IsValid() const
```

Результат определяет оператор != для левого операнда UnfrozenPtr и правого операнда nullptr.

AST · строки 385–385

```
385 Возвращает UnfrozenPtr != nullptr
```

<a id="sym-1229920"></a>

## TMemoryImagePtr::IsNull

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 386 · function

```
bool TMemoryImagePtr::IsNull() const
```

Результат определяет оператор == для левого операнда UnfrozenPtr и правого операнда nullptr.

AST · строки 386–386

```
386 Возвращает UnfrozenPtr == nullptr
```

<a id="sym-1229921"></a>

## TMemoryImagePtr::TMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 388 · function

```
TMemoryImagePtr::TMemoryImagePtr()
```

AST · строки 388–388

```
388 Инициализирует — : UnfrozenPtr(nullptr)
388 Пустое тело функции.
```

<a id="sym-1229922"></a>

## TMemoryImagePtr::TMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 389 · function

```
TMemoryImagePtr::TMemoryImagePtr(T * InPtr)
```

AST · строки 389–389

```
389 Инициализирует — : UnfrozenPtr(InPtr)
389 Вызывает check(!Frozen.IsFrozen())
```

<a id="sym-1229923"></a>

## TMemoryImagePtr::TMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 390 · function

```
TMemoryImagePtr::TMemoryImagePtr(const TMemoryImagePtr<T> & InPtr)
```

AST · строки 390–390

```
390 Инициализирует — : UnfrozenPtr(InPtr.Get())
390 Вызывает check(!Frozen.IsFrozen())
```

<a id="sym-1229924"></a>

## TMemoryImagePtr::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 391 · function

```
TMemoryImagePtr & TMemoryImagePtr::operator =(T * InPtr)
```

Границы Ctags · строки 391–391

```
391 Записывает в UnfrozenPtr значение InPtr
391 Вызывает check(!Frozen.IsFrozen())
391 Возвращает *this
```

<a id="sym-1229925"></a>

## TMemoryImagePtr::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 392 · function

```
TMemoryImagePtr & TMemoryImagePtr::operator =(const TMemoryImagePtr<T> & InPtr)
```

Границы Ctags · строки 392–392

```
392 Записывает в UnfrozenPtr значение InPtr.Get()
392 Вызывает check(!Frozen.IsFrozen())
392 Возвращает *this
```

<a id="sym-1229926"></a>

## TMemoryImagePtr::~TMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 394 · prototype

```
TMemoryImagePtr::~TMemoryImagePtr()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229927"></a>

## TMemoryImagePtr::GetFrozenOffsetFromThis

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 396 · function

```
int64 TMemoryImagePtr::GetFrozenOffsetFromThis() const
```

AST · строки 396–396

```
396 Вызывает check(IsFrozen())
396 Возвращает Frozen.GetOffsetFromThis()
```

<a id="sym-1229928"></a>

## TMemoryImagePtr::GetFrozenTypeIndex

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 397 · function

```
int32 TMemoryImagePtr::GetFrozenTypeIndex() const
```

AST · строки 397–397

```
397 Вызывает check(IsFrozen())
397 Возвращает Frozen.GetTypeIndex()
```

<a id="sym-1229929"></a>

## TMemoryImagePtr::Get

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 399 · function

```
T * TMemoryImagePtr::Get() const
```

AST · строки 399–402

```
401 Возвращает IsFrozen() ? GetFrozenPtrInternal() : UnfrozenPtr
```

<a id="sym-1229930"></a>

## TMemoryImagePtr::GetChecked

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 404 · function

```
T * TMemoryImagePtr::GetChecked() const
```

AST · строки 404–404

```
404 Объявляет — T* Value = Get();
404 Вызывает check(Value)
404 Возвращает Value
```

<a id="sym-1229931"></a>

## TMemoryImagePtr::operator ->

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 405 · function

```
T * TMemoryImagePtr::operator ->() const
```

Возвращает результат GetChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает GetChecked()
```

<a id="sym-1229932"></a>

## TMemoryImagePtr::operator *

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 406 · function

```
T & TMemoryImagePtr::operator *() const
```

Границы Ctags · строки 406–406

```
406 Возвращает *GetChecked()
```

<a id="sym-1229933"></a>

## TMemoryImagePtr::operator T*

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 407 · function

```
TMemoryImagePtr::operator T*() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 407–407

```
407 Возвращает Get()
```

<a id="sym-1229934"></a>

## TMemoryImagePtr::SafeDelete

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 409 · function

```
void TMemoryImagePtr::SafeDelete(const FPointerTableBase * PtrTable=nullptr)
```

AST · строки 409–417

```
411 Объявляет — T* RawPtr = Get();
412 Если (RawPtr)
414   Вызывает DeleteObjectFromLayout(RawPtr, PtrTable, IsFrozen())
415   Записывает в UnfrozenPtr значение nullptr
```

<a id="sym-1229935"></a>

## TMemoryImagePtr::WriteMemoryImageWithDerivedType

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 419 · function

```
void TMemoryImagePtr::WriteMemoryImageWithDerivedType(FMemoryImageWriter & Writer,const FTypeLayoutDesc * DerivedTypeDesc) const
```

AST · строки 419–433

```
421 Объявляет — const T* RawPtr = Get();
422 Если (RawPtr)
424   Вызывает check(DerivedTypeDesc)
425   Объявляет — uint32 OffsetToBase = 0u;
426   Объявляет — FMemoryImageWriter PointerWriter = Writer.WritePointer(StaticGetTypeLayoutDesc<T>(), *DerivedTypeDesc, &OffsetToBase);
427   Вызывает PointerWriter.WriteObject((uint8*)RawPtr - OffsetToBase, *DerivedTypeDesc)
429 Иначе
431   Вызывает Writer.WriteNullPointer()
```

<a id="sym-1229936"></a>

## TMemoryImagePtr::GetFrozenPtrInternal

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 436 · function

```
T * TMemoryImagePtr::GetFrozenPtrInternal() const
```

AST · строки 436–439

```
438 Возвращает (T*)((char*)this + Frozen.GetOffsetFromThis())
```

<a id="sym-1229937"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 453 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TMemoryImagePtr<T> & Object,const FTypeLayoutDesc &)
```

AST · строки 453–468

```
455 Объявляет — T* RawPtr = Object.Get();
456 Если (RawPtr)
458   Объявляет — const FTypeLayoutDesc& DerivedTypeDesc = GetTypeLayoutDesc(Writer.TryGetPrevPointerTable(), *RawPtr);
460   Объявляет — uint32 OffsetToBase = 0u;
461   Объявляет — FMemoryImageWriter PointerWriter = Writer.WritePointer(StaticGetTypeLayoutDesc<T>(), DerivedTypeDesc, &OffsetToBase);
462   Вызывает PointerWriter.WriteObject((uint8*)RawPtr - OffsetToBase, DerivedTypeDesc)
464 Иначе
466   Вызывает Writer.WriteNullPointer()
```

<a id="sym-1229938"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 471 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TMemoryImagePtr<T> & Object,void * OutDst)
```

AST · строки 471–508

```
473 Объявляет — const T* RawPtr = Object.Get();
474 Если (RawPtr)
477   Объявляет — const FTypeLayoutDesc& StaticTypeDesc = StaticGetTypeLayoutDesc<T>();
480   Объявляет — const FTypeLayoutDesc* DerivedTypeDesc = Context.GetDerivedTypeDesc(StaticTypeDesc, Object.GetFrozenTypeIndex());
481   Если (!DerivedTypeDesc && Context.bIsFrozenForCurrentPlatform)
486     Записывает в DerivedTypeDesc значение &GetTypeLayoutDesc(Context.PrevPointerTable, *RawPtr)
488   Если (DerivedTypeDesc)
491     Объявляет — const uint32 OffsetToBase = DerivedTypeDesc->GetOffsetToBase(StaticTypeDesc);
493     Объявляет — void* UnfrozenMemory = ::operator new(DerivedTypeDesc->Size);
494     Вызывает Context.UnfreezeObject((uint8*)RawPtr - OffsetToBase, *DerivedTypeDesc, UnfrozenMemory)
495     Объявляет — T* UnfrozenObject = (T*)((uint8*)UnfrozenMemory + OffsetToBase);
496     Операция — new(OutDst) TMemoryImagePtr<T>(UnfrozenObject)
498   Иначе
500     Операция — new(OutDst) TMemoryImagePtr<T>(nullptr)
503 Иначе
505   Операция — new(OutDst) TMemoryImagePtr<T>(nullptr)
507 Возвращает sizeof(Object)
```

<a id="sym-1229939"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 511 · function

```
uint32 Freeze::IntrinsicAppendHash(const TMemoryImagePtr<T> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 511–514

```
513 Возвращает AppendHashForNameAndSize(TypeDesc.Name, sizeof(TMemoryImagePtr<T>), Hasher)
```

<a id="sym-1229940"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 517 · function

```
uint32 Freeze::IntrinsicGetTargetAlignment(const TMemoryImagePtr<T> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

Возвращает результат FMath::Min с аргументами 8u, LayoutParams.MaxFieldAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает FMath::Min(8u, LayoutParams.MaxFieldAlignment)
```

<a id="sym-1229941"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 523 · function

```
void Freeze::IntrinsicToString(const TMemoryImagePtr<T> & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 523–549

```
525 Объявляет — T* RawPtr = Object.Get();
526 Если (RawPtr)
529   Объявляет — const FTypeLayoutDesc& StaticTypeDesc = StaticGetTypeLayoutDesc<T>();
531   Объявляет — const FTypeLayoutDesc& DerivedTypeDesc = GetTypeLayoutDesc(OutContext.TryGetPrevPointerTable(), *RawPtr);
533   Объявляет — const uint32 OffsetToBase = DerivedTypeDesc.GetOffsetToBase(StaticTypeDesc);
535   Если (Object.IsFrozen())
537     Вызывает OutContext.AppendFrozenPointer(StaticTypeDesc, Object.GetFrozenTypeIndex())
539   Иначе
541     Вызывает OutContext.AppendUnfrozenPointer(StaticTypeDesc)
543   Вызывает DerivedTypeDesc.ToStringFunc((uint8*)RawPtr - OffsetToBase, DerivedTypeDesc, LayoutParams, OutContext)
545 Иначе
547   Вызывает OutContext.AppendNullptr()
```

<a id="sym-1229942"></a>

## DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 552 · prototype

```
DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT(template<typename T>,TMemoryImagePtr<T>)
```

[Одноимённые определения макроса](macros.md#macro-370)

<a id="sym-1229943"></a>

## TUniqueMemoryImagePtr::TUniqueMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 558 · function

```
TUniqueMemoryImagePtr::TUniqueMemoryImagePtr()
```

AST · строки 558–560

```
559 Инициализирует — : TMemoryImagePtr<T>(nullptr)
560 Пустое тело функции.
```

<a id="sym-1229944"></a>

## TUniqueMemoryImagePtr::TUniqueMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 561 · function

```
TUniqueMemoryImagePtr::TUniqueMemoryImagePtr(T * InPtr)
```

AST · строки 561–563

```
562 Инициализирует — : TMemoryImagePtr<T>(InPtr)
563 Пустое тело функции.
```

<a id="sym-1229945"></a>

## TUniqueMemoryImagePtr::TUniqueMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 565 · function

```
TUniqueMemoryImagePtr::TUniqueMemoryImagePtr(TUniqueMemoryImagePtr && Other)
```

AST · строки 565–570

```
567 Вызывает this->SafeDelete()
568 Записывает в this->Ptr значение Other.Ptr
569 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1229946"></a>

## TUniqueMemoryImagePtr::~TUniqueMemoryImagePtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 571 · function

```
TUniqueMemoryImagePtr::~TUniqueMemoryImagePtr()
```

Передаёт управление this->SafeDelete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает this->SafeDelete()
```

<a id="sym-1229947"></a>

## TUniqueMemoryImagePtr::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 575 · function

```
TUniqueMemoryImagePtr & TUniqueMemoryImagePtr::operator =(T * InPtr)
```

Границы Ctags · строки 575–580

```
577 Вызывает this->SafeDelete()
578 Записывает в this->Ptr значение InPtr
579 Возвращает *this
```

<a id="sym-1229948"></a>

## TUniqueMemoryImagePtr::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 581 · function

```
TUniqueMemoryImagePtr & TUniqueMemoryImagePtr::operator =(TUniqueMemoryImagePtr && Other)
```

Границы Ctags · строки 581–592

```
583 Если (this != &Other)
586   Вызывает this->SafeDelete()
587   Записывает в this->Ptr значение Other.Ptr
588   Записывает в Other.Ptr значение nullptr
591 Возвращает *this
```

<a id="sym-1229949"></a>

## FMemoryImageAllocatorBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 598 · prototype

```
FMemoryImageAllocatorBase::UE_NONCOPYABLE(FMemoryImageAllocatorBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1229950"></a>

## FMemoryImageAllocatorBase::FMemoryImageAllocatorBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 600 · prototype

```
FMemoryImageAllocatorBase::FMemoryImageAllocatorBase()
```

Явное объявление · строки 600–600

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229951"></a>

## FMemoryImageAllocatorBase::MoveToEmpty

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 607 · prototype

```
void FMemoryImageAllocatorBase::MoveToEmpty(FMemoryImageAllocatorBase & Other)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189288)

Комментарий исходника

```
Moves the state of another allocator into this one.
Assumes that the allocator is currently empty, i.e. memory may be allocated but any existing elements have already been destructed (if necessary).
@param Other - The allocator to move the state from.  This allocator should be left in a valid empty state.
```

<a id="sym-1229952"></a>

## FMemoryImageAllocatorBase::~FMemoryImageAllocatorBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 610 · prototype

```
FMemoryImageAllocatorBase::~FMemoryImageAllocatorBase()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189287)

Комментарий исходника

```
Destructor.
```

<a id="sym-1229953"></a>

## FMemoryImageAllocatorBase::GetAllocation

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 613 · function

```
UE_FORCEINLINE_HINT FScriptContainerElement * FMemoryImageAllocatorBase::GetAllocation() const
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает Data.Get()
```

<a id="sym-1229954"></a>

## FMemoryImageAllocatorBase::GetAllocatedSize

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 618 · function

```
UE_FORCEINLINE_HINT SIZE_T FMemoryImageAllocatorBase::GetAllocatedSize(int32 CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 618–621

```
620 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1229955"></a>

## FMemoryImageAllocatorBase::HasAllocation

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 622 · function

```
UE_FORCEINLINE_HINT bool FMemoryImageAllocatorBase::HasAllocation()
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает Data.IsValid()
```

<a id="sym-1229956"></a>

## FMemoryImageAllocatorBase::GetFrozenOffsetFromThis

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 626 · function

```
UE_FORCEINLINE_HINT int64 FMemoryImageAllocatorBase::GetFrozenOffsetFromThis() const
```

Возвращает результат Data.GetFrozenOffsetFromThis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–626

```
626 Возвращает Data.GetFrozenOffsetFromThis()
```

<a id="sym-1229957"></a>

## FMemoryImageAllocatorBase::ResizeAllocation

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 628 · prototype

```
void FMemoryImageAllocatorBase::ResizeAllocation(int32 PreviousNumElements,int32 NumElements,SIZE_T NumBytesPerElement,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189289)

<a id="sym-1229958"></a>

## FMemoryImageAllocatorBase::WriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 629 · prototype

```
void FMemoryImageAllocatorBase::WriteMemoryImage(FMemoryImageWriter & Writer,const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements,uint32 Alignment) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189290)

<a id="sym-1229959"></a>

## FMemoryImageAllocatorBase::ToString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 630 · prototype

```
void FMemoryImageAllocatorBase::ToString(const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements,int32 MaxAllocatedElements,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189292)

<a id="sym-1229960"></a>

## FMemoryImageAllocatorBase::CopyUnfrozen

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 631 · prototype

```
void FMemoryImageAllocatorBase::CopyUnfrozen(const FMemoryUnfreezeContent & Context,const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements,void * Dst) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189291)

<a id="sym-1229961"></a>

## TMemoryImageAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 651 · prototype

```
TMemoryImageAllocator::ForAnyElementType::ForAnyElementType()
```

Явное объявление · строки 651–651

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229962"></a>

## TMemoryImageAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 653 · function

```
UE_FORCEINLINE_HINT SizeType TMemoryImageAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 653–656

```
655 Возвращает 0
```

<a id="sym-1229963"></a>

## TMemoryImageAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 657 · function

```
UE_FORCEINLINE_HINT int32 TMemoryImageAllocator::ForAnyElementType::CalculateSlackReserve(int32 NewMax,int32 NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, true, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1229964"></a>

## TMemoryImageAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 661 · function

```
UE_FORCEINLINE_HINT int32 TMemoryImageAllocator::ForAnyElementType::CalculateSlackReserve(int32 NewMax,int32 NumBytesPerElement,uint32 AlignmentOfElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, true, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true, AlignmentOfElement)
```

<a id="sym-1229965"></a>

## TMemoryImageAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 665 · function

```
UE_FORCEINLINE_HINT int32 TMemoryImageAllocator::ForAnyElementType::CalculateSlackShrink(int32 NewMax,int32 CurrentMax,int32 NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, true, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1229966"></a>

## TMemoryImageAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 669 · function

```
UE_FORCEINLINE_HINT int32 TMemoryImageAllocator::ForAnyElementType::CalculateSlackShrink(int32 NewMax,int32 CurrentMax,int32 NumBytesPerElement,uint32 AlignmentOfElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, true, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true, AlignmentOfElement)
```

<a id="sym-1229967"></a>

## TMemoryImageAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 673 · function

```
UE_FORCEINLINE_HINT int32 TMemoryImageAllocator::ForAnyElementType::CalculateSlackGrow(int32 NewMax,int32 CurrentMax,int32 NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, true, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1229968"></a>

## TMemoryImageAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 677 · function

```
UE_FORCEINLINE_HINT int32 TMemoryImageAllocator::ForAnyElementType::CalculateSlackGrow(int32 NewMax,int32 CurrentMax,int32 NumBytesPerElement,uint32 AlignmentOfElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, true, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true, AlignmentOfElement)
```

<a id="sym-1229969"></a>

## TMemoryImageAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 681 · function

```
UE_FORCEINLINE_HINT void TMemoryImageAllocator::ForAnyElementType::ResizeAllocation(int32 CurrentNum,int32 NewMax,SIZE_T NumBytesPerElement)
```

Передаёт управление FMemoryImageAllocatorBase::ResizeAllocation с аргументами CurrentNum, NewMax, NumBytesPerElement, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает FMemoryImageAllocatorBase::ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement, Alignment)
```

<a id="sym-1229970"></a>

## TMemoryImageAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 685 · function

```
UE_FORCEINLINE_HINT void TMemoryImageAllocator::ForAnyElementType::ResizeAllocation(int32 CurrentNum,int32 NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Передаёт управление FMemoryImageAllocatorBase::ResizeAllocation с аргументами CurrentNum, NewMax, NumBytesPerElement, AlignmentOfElement. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает FMemoryImageAllocatorBase::ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1229971"></a>

## TMemoryImageAllocator::ForAnyElementType::WriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 690 · function

```
UE_FORCEINLINE_HINT void TMemoryImageAllocator::ForAnyElementType::WriteMemoryImage(FMemoryImageWriter & Writer,const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements) const
```

Передаёт управление FMemoryImageAllocatorBase::WriteMemoryImage с аргументами Writer, TypeDesc, NumAllocatedElements, Alignment. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает FMemoryImageAllocatorBase::WriteMemoryImage(Writer, TypeDesc, NumAllocatedElements, Alignment)
```

<a id="sym-1229972"></a>

## TMemoryImageAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 700 · function

```
TMemoryImageAllocator::ForElementType::ForElementType()
```

AST · строки 700–700

```
700 Пустое тело функции.
```

<a id="sym-1229973"></a>

## TMemoryImageAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 701 · function

```
UE_FORCEINLINE_HINT ElementType * TMemoryImageAllocator::ForElementType::GetAllocation() const
```

AST · строки 701–701

```
701 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1229974"></a>

## FMemoryImageString::LAYOUT_FIELD

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 745 · prototype

```
FMemoryImageString::LAYOUT_FIELD(DataType,Data)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1229975"></a>

## FMemoryImageString::ToString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 747 · prototype

```
void FMemoryImageString::ToString(FMemoryToStringContext & OutContext) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202858)

<a id="sym-1229976"></a>

## FMemoryImageString::LAYOUT_TOSTRING

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 748 · prototype

```
FMemoryImageString::LAYOUT_TOSTRING(ToString)
```

[Одноимённые определения макроса](macros.md#macro-1513)

<a id="sym-1229977"></a>

## FMemoryImageString::FMemoryImageString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 752 · prototype

```
FMemoryImageString::FMemoryImageString()
```

Явное объявление · строки 752–752

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229978"></a>

## FMemoryImageString::FMemoryImageString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 753 · prototype

```
FMemoryImageString::FMemoryImageString(FMemoryImageString &&)
```

Явное объявление · строки 753–753

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229979"></a>

## FMemoryImageString::FMemoryImageString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 754 · prototype

```
FMemoryImageString::FMemoryImageString(const FMemoryImageString &)
```

Явное объявление · строки 754–754

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1229980"></a>

## FMemoryImageString::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 755 · prototype

```
FMemoryImageString & FMemoryImageString::operator =(FMemoryImageString &&)
```

Явное объявление · строки 755–755

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1229981"></a>

## FMemoryImageString::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 756 · prototype

```
FMemoryImageString & FMemoryImageString::operator =(const FMemoryImageString &)
```

Явное объявление · строки 756–756

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1229982"></a>

## FMemoryImageString::FMemoryImageString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 758 · function

```
UE_FORCEINLINE_HINT FMemoryImageString::FMemoryImageString(const FString & Other)
```

Границы Ctags · строки 758–758

```
758 Пустое тело функции.
```

<a id="sym-1229983"></a>

## FMemoryImageString::FMemoryImageString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 764 · function

```
FMemoryImageString::FMemoryImageString(const CharType * Src)
```

AST · строки 764–773

```
766 Если (Src && *Src)
768   Объявляет — int32 SrcLen = TCString<CharType>::Strlen(Src) + 1;
769   Объявляет — int32 DestLen = FPlatformString::ConvertedLength<TCHAR>(Src, SrcLen);
770   Вызывает Data.AddUninitialized(DestLen)
771   Вызывает FPlatformString::Convert(Data.GetData(), DestLen, Src, SrcLen)
```

<a id="sym-1229984"></a>

## FMemoryImageString::operator FString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 775 · function

```
UE_FORCEINLINE_HINT FMemoryImageString::operator FString() const
```

Границы Ctags · строки 775–778

```
777 Возвращает FString::ConstructFromPtrSize(Data.GetData(), Len())
```

<a id="sym-1229985"></a>

## FMemoryImageString::operator *

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 780 · function

```
UE_FORCEINLINE_HINT const TCHAR * FMemoryImageString::operator *() const
```

AST · строки 780–783

```
782 Возвращает Data.Num() ? Data.GetData() : TEXT("")
```

<a id="sym-1229986"></a>

## FMemoryImageString::IsEmpty

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 785 · function

```
UE_FORCEINLINE_HINT bool FMemoryImageString::IsEmpty() const
```

AST · строки 785–785

```
785 Возвращает Data.Num() <= 1
```

<a id="sym-1229987"></a>

## FMemoryImageString::GetAllocatedSize

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 786 · function

```
UE_FORCEINLINE_HINT SIZE_T FMemoryImageString::GetAllocatedSize() const
```

Возвращает результат Data.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–786

```
786 Возвращает Data.GetAllocatedSize()
```

<a id="sym-1229988"></a>

## FMemoryImageString::Len

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 788 · function

```
UE_FORCEINLINE_HINT int32 FMemoryImageString::Len() const
```

AST · строки 788–791

```
790 Возвращает Data.Num() ? Data.Num() - 1 : 0
```

<a id="sym-1229989"></a>

## GetData

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 793 · function

```
const TCHAR * GetData(const FMemoryImageString & String)
```

AST · строки 793–796

```
795 Возвращает *String
```

<a id="sym-1229990"></a>

## GetNum

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 798 · function

```
int32 GetNum(const FMemoryImageString & String)
```

Возвращает результат String.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает String.Len()
```

<a id="sym-1229991"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 803 · function

```
FArchive & operator <<(FArchive & Ar,FMemoryImageString & Ref)
```

Границы Ctags · строки 803–807

```
805 Операция — Ar << Ref.Data
806 Возвращает Ar
```

<a id="sym-1229992"></a>

## FMemoryImageString::operator ==

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 809 · function

```
bool FMemoryImageString::operator ==(const FMemoryImageString & Rhs) const
```

AST · строки 809–812

```
811 Возвращает FCString::Stricmp(**this, *Rhs) == 0
```

<a id="sym-1229993"></a>

## FMemoryImageString::operator !=

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 814 · function

```
bool FMemoryImageString::operator !=(const FMemoryImageString & Rhs) const
```

AST · строки 814–817

```
816 Возвращает FCString::Stricmp(**this, *Rhs) != 0
```

<a id="sym-1229994"></a>

## FMemoryImageString::operator ==

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 819 · function

```
bool FMemoryImageString::operator ==(const FString & Rhs) const
```

AST · строки 819–822

```
821 Возвращает FCString::Stricmp(**this, *Rhs) == 0
```

<a id="sym-1229995"></a>

## FMemoryImageString::operator !=

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 824 · function

```
bool FMemoryImageString::operator !=(const FString & Rhs) const
```

AST · строки 824–827

```
826 Возвращает FCString::Stricmp(**this, *Rhs) != 0
```

<a id="sym-1229996"></a>

## FMemoryImageString::GetAllocatorInstance

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 829 · function

```
DataType::ElementAllocatorType & FMemoryImageString::GetAllocatorInstance()
```

Возвращает результат Data.GetAllocatorInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 829–829

```
829 Возвращает Data.GetAllocatorInstance()
```

<a id="sym-1229997"></a>

## GetTypeHash

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 832 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FMemoryImageString & S)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами *S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает FCrc::Strihash_DEPRECATED(*S)
```

<a id="sym-1229998"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 846 · prototype

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FHashedNameDebugString & Object,const FTypeLayoutDesc &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202873)

<a id="sym-1229999"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 847 · prototype

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const FHashedNameDebugString & Object,void * OutDst)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202874)

<a id="sym-1230000"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 850 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FHashedNameDebugString)
```

[Одноимённые определения макроса](macros.md#macro-325)

