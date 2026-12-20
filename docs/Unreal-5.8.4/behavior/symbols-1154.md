# Записи 1153001–1154000

[По модулям](README.md) · [Предыдущий том](symbols-1153.md) · [Следующий том](symbols-1155.md)

<a id="sym-1153001"></a>

## uba::Max

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBase.h, строка 34 · function

```
const T & uba::Max(const T & a,const T & b)
```

Границы Ctags · строки 34–34

```
34 Возвращает (b > a) ? b : a
```

<a id="sym-1153002"></a>

## uba::GetUtf8WrittenBytes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 16 · prototype

```
u64 uba::GetUtf8WrittenBytes(const CharType * str,u64 strlen)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153081)

<a id="sym-1153003"></a>

## uba::Get7BitEncodedCount

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 17 · prototype

```
u8 uba::Get7BitEncodedCount(u64 value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153082)

<a id="sym-1153004"></a>

## uba::GetStringWriteSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 18 · prototype

```
u64 uba::GetStringWriteSize(const tchar * str,u64 len)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153083)

<a id="sym-1153005"></a>

## uba::BinaryWriter::WriteByte

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 24 · prototype

```
void uba::BinaryWriter::WriteByte(u8 value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153084)

<a id="sym-1153006"></a>

## uba::BinaryWriter::WriteBytes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 25 · prototype

```
void uba::BinaryWriter::WriteBytes(const void * data,u64 size)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153085)

<a id="sym-1153007"></a>

## uba::BinaryWriter::WriteU16

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 27 · prototype

```
void uba::BinaryWriter::WriteU16(u16 value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153096)

<a id="sym-1153008"></a>

## uba::BinaryWriter::WriteU32

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 28 · prototype

```
void uba::BinaryWriter::WriteU32(u32 value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153095)

<a id="sym-1153009"></a>

## uba::BinaryWriter::WriteU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 29 · prototype

```
void uba::BinaryWriter::WriteU64(u64 value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153097)

<a id="sym-1153010"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 30 · prototype

```
void uba::BinaryWriter::WriteString(const tchar * str)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153086)

<a id="sym-1153011"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 31 · prototype

```
void uba::BinaryWriter::WriteString(const tchar * str,u64 len)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153088)

<a id="sym-1153012"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 32 · prototype

```
void uba::BinaryWriter::WriteString(const StringView & str)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153089)

<a id="sym-1153013"></a>

## uba::BinaryWriter::WriteStringf

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 33 · prototype

```
void uba::BinaryWriter::WriteStringf(const tchar * format,...)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153090)

<a id="sym-1153014"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 34 · prototype

```
void uba::BinaryWriter::WriteString(const TString & str)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153091)

<a id="sym-1153015"></a>

## uba::BinaryWriter::WriteStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 35 · prototype

```
void uba::BinaryWriter::WriteStringKey(const StringKey & g)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153093)

<a id="sym-1153016"></a>

## uba::BinaryWriter::WriteGuid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 36 · prototype

```
void uba::BinaryWriter::WriteGuid(const Guid & g)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153092)

<a id="sym-1153017"></a>

## uba::BinaryWriter::WriteCasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 37 · prototype

```
void uba::BinaryWriter::WriteCasKey(const CasKey & casKey)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153094)

<a id="sym-1153018"></a>

## uba::BinaryWriter::Write7BitEncoded

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 38 · prototype

```
void uba::BinaryWriter::Write7BitEncoded(u64 value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153098)

<a id="sym-1153019"></a>

## uba::BinaryWriter::WriteBool

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 39 · function

```
void uba::BinaryWriter::WriteBool(bool value)
```

Передаёт управление WriteByte с аргументами value ? 1 : 0. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает WriteByte(value ? 1 : 0)
```

<a id="sym-1153020"></a>

## uba::BinaryWriter::WriteUtf8String

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 42 · prototype

```
void uba::BinaryWriter::WriteUtf8String(const CharType * str,u64 len)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153087)

<a id="sym-1153021"></a>

## uba::BinaryWriter::WriteLongString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 44 · prototype

```
void uba::BinaryWriter::WriteLongString(const StringView & str,u32 threshold=10000)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153022"></a>

## uba::BinaryWriter::PreparedLongString::PreparedLongString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 51 · prototype

```
uba::BinaryWriter::PreparedLongString::PreparedLongString(const StringView & s,u32 threshold=10000)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153023"></a>

## uba::BinaryWriter::PreparedLongString::GetWriteSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 52 · prototype

```
u64 uba::BinaryWriter::PreparedLongString::GetWriteSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153024"></a>

## uba::BinaryWriter::WriteLongString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 57 · prototype

```
void uba::BinaryWriter::WriteLongString(const PreparedLongString & prepared)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153025"></a>

## uba::BinaryWriter::WriteBytesCompressed

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 59 · prototype

```
bool uba::BinaryWriter::WriteBytesCompressed(const void * data,u64 size,bool assertOnFail=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153026"></a>

## uba::BinaryWriter::WriteFileTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 61 · function

```
void uba::BinaryWriter::WriteFileTime(u64 fileTime)
```

Передаёт управление WriteU64 с аргументами fileTime. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает WriteU64(fileTime)
```

<a id="sym-1153027"></a>

## uba::BinaryWriter::WriteFileAttributes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 62 · function

```
void uba::BinaryWriter::WriteFileAttributes(u32 attributes)
```

Передаёт управление Write7BitEncoded с аргументами attributes. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает Write7BitEncoded(attributes)
```

<a id="sym-1153028"></a>

## uba::BinaryWriter::WriteVolumeSerial

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 63 · function

```
void uba::BinaryWriter::WriteVolumeSerial(u32 volumeSerial)
```

Передаёт управление Write7BitEncoded с аргументами volumeSerial. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает Write7BitEncoded(volumeSerial)
```

<a id="sym-1153029"></a>

## uba::BinaryWriter::WriteFileIndex

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 64 · function

```
void uba::BinaryWriter::WriteFileIndex(u64 fileIndex)
```

Передаёт управление WriteU64 с аргументами fileIndex. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает WriteU64(fileIndex)
```

<a id="sym-1153030"></a>

## uba::BinaryWriter::WriteFileSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 65 · function

```
void uba::BinaryWriter::WriteFileSize(u64 fileSize)
```

Передаёт управление Write7BitEncoded с аргументами fileSize. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает Write7BitEncoded(fileSize)
```

<a id="sym-1153031"></a>

## uba::BinaryWriter::AllocWrite

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 67 · prototype

```
u8 * uba::BinaryWriter::AllocWrite(u64 bytes)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153099)

<a id="sym-1153032"></a>

## uba::BinaryWriter::GetPosition

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 68 · function

```
u64 uba::BinaryWriter::GetPosition() const
```

Возвращает результат u64 с аргументами m_pos - m_begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает u64(m_pos - m_begin)
```

<a id="sym-1153033"></a>

## uba::BinaryWriter::GetCapacityLeft

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 69 · function

```
u64 uba::BinaryWriter::GetCapacityLeft() const
```

Возвращает результат u64 с аргументами m_end - m_pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает u64(m_end - m_pos)
```

<a id="sym-1153034"></a>

## uba::BinaryWriter::GetData

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 70 · function

```
u8 * uba::BinaryWriter::GetData() const
```

AST · строки 70–70

```
70 Возвращает m_begin
```

<a id="sym-1153035"></a>

## uba::BinaryWriter::ChangeData

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 71 · function

```
void uba::BinaryWriter::ChangeData(u8 * newData,u64 newCapacity=InvalidValue)
```

AST · строки 71–71

```
71 Объявляет — u64 offset = u64(m_pos - m_begin);
71 Записывает в m_begin значение newData
71 Записывает в m_pos значение newData + offset
71 Записывает в m_end значение newData + newCapacity
```

<a id="sym-1153036"></a>

## uba::BinaryWriter::Reset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 72 · function

```
void uba::BinaryWriter::Reset(u8 * data,u64 offset=0,u64 capacity=InvalidValue)
```

AST · строки 72–72

```
72 Записывает в m_begin значение data
72 Записывает в m_pos значение data + offset
72 Записывает в m_end значение data + capacity
```

<a id="sym-1153037"></a>

## uba::BinaryWriter::BinaryWriter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 73 · function

```
uba::BinaryWriter::BinaryWriter(u8 * data,u64 offset=0,u64 capacity=InvalidValue)
```

Передаёт управление Reset с аргументами data, offset, capacity. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает Reset(data, offset, capacity)
```

<a id="sym-1153038"></a>

## uba::BinaryWriter::Flush

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 75 · prototype

```
BinaryReader uba::BinaryWriter::Flush(bool waitOnResponse=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153039"></a>

## uba::BinaryWriter::BinaryWriter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 76 · prototype

```
uba::BinaryWriter::BinaryWriter(ProcessCommunication)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153040"></a>

## uba::StackBinaryWriter::StackBinaryWriter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 87 · function

```
uba::StackBinaryWriter::StackBinaryWriter()
```

AST · строки 87–87

```
87 Инициализирует — : BinaryWriter(buffer, 0, Capacity)
87 Пустое тело функции.
```

<a id="sym-1153041"></a>

## uba::StackBinaryWriter::Reset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 88 · function

```
StackBinaryWriter & uba::StackBinaryWriter::Reset()
```

Границы Ctags · строки 88–88

```
88 Записывает в m_pos значение m_begin
88 Записывает в m_end значение buffer + Capacity
88 Возвращает *this
```

<a id="sym-1153042"></a>

## uba::BinaryReader::ReadBytes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 96 · prototype

```
void uba::BinaryReader::ReadBytes(void * data,u64 size)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153100)

<a id="sym-1153043"></a>

## uba::BinaryReader::ReadByte

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 97 · prototype

```
u8 uba::BinaryReader::ReadByte()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153101)

<a id="sym-1153044"></a>

## uba::BinaryReader::ReadU16

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 98 · prototype

```
u16 uba::BinaryReader::ReadU16()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153102)

<a id="sym-1153045"></a>

## uba::BinaryReader::ReadU32

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 99 · prototype

```
u32 uba::BinaryReader::ReadU32()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153103)

<a id="sym-1153046"></a>

## uba::BinaryReader::ReadU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 100 · prototype

```
u64 uba::BinaryReader::ReadU64()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153104)

<a id="sym-1153047"></a>

## uba::BinaryReader::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 101 · prototype

```
u64 uba::BinaryReader::ReadString(tchar * str,u64 strCapacity)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153105)

<a id="sym-1153048"></a>

## uba::BinaryReader::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 102 · prototype

```
void uba::BinaryReader::ReadString(StringBufferBase & out)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153108)

<a id="sym-1153049"></a>

## uba::BinaryReader::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 103 · prototype

```
TString uba::BinaryReader::ReadString()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153109)

<a id="sym-1153050"></a>

## uba::BinaryReader::SkipString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 104 · prototype

```
void uba::BinaryReader::SkipString()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153110)

<a id="sym-1153051"></a>

## uba::BinaryReader::ReadStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 105 · prototype

```
StringKey uba::BinaryReader::ReadStringKey()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153112)

<a id="sym-1153052"></a>

## uba::BinaryReader::ReadGuid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 106 · prototype

```
Guid uba::BinaryReader::ReadGuid()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153111)

<a id="sym-1153053"></a>

## uba::BinaryReader::ReadCasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 107 · prototype

```
CasKey uba::BinaryReader::ReadCasKey()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153113)

<a id="sym-1153054"></a>

## uba::BinaryReader::ReadBool

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 108 · function

```
bool uba::BinaryReader::ReadBool()
```

AST · строки 108–108

```
108 Возвращает ReadByte() != 0
```

<a id="sym-1153055"></a>

## uba::BinaryReader::Read7BitEncoded

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 109 · prototype

```
u64 uba::BinaryReader::Read7BitEncoded()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153114)

<a id="sym-1153056"></a>

## uba::BinaryReader::ReadUtf8Char

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 110 · prototype

```
CharType uba::BinaryReader::ReadUtf8Char()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153117)

<a id="sym-1153057"></a>

## uba::BinaryReader::ReadLongString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 111 · prototype

```
TString uba::BinaryReader::ReadLongString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153058"></a>

## uba::BinaryReader::ReadBytesCompressed

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 112 · prototype

```
void uba::BinaryReader::ReadBytesCompressed(void * outData,u64 outCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153059"></a>

## uba::BinaryReader::ReadFileTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 114 · function

```
u64 uba::BinaryReader::ReadFileTime()
```

Возвращает результат ReadU64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает ReadU64()
```

<a id="sym-1153060"></a>

## uba::BinaryReader::ReadFileAttributes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 115 · function

```
u32 uba::BinaryReader::ReadFileAttributes()
```

AST · строки 115–115

```
115 Возвращает u32(Read7BitEncoded())
```

<a id="sym-1153061"></a>

## uba::BinaryReader::ReadVolumeSerial

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 116 · function

```
u32 uba::BinaryReader::ReadVolumeSerial()
```

AST · строки 116–116

```
116 Возвращает u32(Read7BitEncoded())
```

<a id="sym-1153062"></a>

## uba::BinaryReader::ReadFileIndex

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 117 · function

```
u64 uba::BinaryReader::ReadFileIndex()
```

Возвращает результат ReadU64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает ReadU64()
```

<a id="sym-1153063"></a>

## uba::BinaryReader::ReadFileSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 118 · function

```
u64 uba::BinaryReader::ReadFileSize()
```

Возвращает результат Read7BitEncoded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает Read7BitEncoded()
```

<a id="sym-1153064"></a>

## uba::BinaryReader::TryRead7BitEncoded

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 120 · prototype

```
bool uba::BinaryReader::TryRead7BitEncoded(u64 & outValue)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153115)

<a id="sym-1153065"></a>

## uba::BinaryReader::TryReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 121 · prototype

```
bool uba::BinaryReader::TryReadString(StringBufferBase & out)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153116)

<a id="sym-1153066"></a>

## uba::BinaryReader::PeekU32

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 122 · prototype

```
u32 uba::BinaryReader::PeekU32()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153118)

<a id="sym-1153067"></a>

## uba::BinaryReader::PeekU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 123 · prototype

```
u64 uba::BinaryReader::PeekU64()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153119)

<a id="sym-1153068"></a>

## uba::BinaryReader::Skip

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 124 · function

```
void uba::BinaryReader::Skip(u64 size)
```

AST · строки 124–124

```
124 Обновляет m_pos операцией += с size
```

<a id="sym-1153069"></a>

## uba::BinaryReader::GetPosition

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 125 · function

```
u64 uba::BinaryReader::GetPosition() const
```

Возвращает результат u64 с аргументами m_pos - m_begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает u64(m_pos - m_begin)
```

<a id="sym-1153070"></a>

## uba::BinaryReader::GetLeft

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 126 · function

```
u64 uba::BinaryReader::GetLeft() const
```

Возвращает результат u64 с аргументами m_end - m_pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает u64(m_end - m_pos)
```

<a id="sym-1153071"></a>

## uba::BinaryReader::SetPosition

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 127 · function

```
void uba::BinaryReader::SetPosition(u64 pos)
```

AST · строки 127–127

```
127 Записывает в m_pos значение m_begin + pos
```

<a id="sym-1153072"></a>

## uba::BinaryReader::SetSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 128 · function

```
void uba::BinaryReader::SetSize(u64 size)
```

AST · строки 128–128

```
128 Записывает в m_end значение m_begin + size
```

<a id="sym-1153073"></a>

## uba::BinaryReader::GetPositionData

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 129 · function

```
const u8 * uba::BinaryReader::GetPositionData()
```

AST · строки 129–129

```
129 Возвращает m_pos
```

<a id="sym-1153074"></a>

## uba::BinaryReader::BinaryReader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 130 · function

```
uba::BinaryReader::BinaryReader(const u8 * data,u64 offset=0,u64 size=InvalidValue)
```

AST · строки 130–130

```
130 Записывает в m_begin значение data
130 Записывает в m_pos значение data + offset
130 Записывает в m_end значение data + size
```

<a id="sym-1153075"></a>

## uba::BinaryReader::BinaryReader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 131 · function

```
uba::BinaryReader::BinaryReader(const Vector<u8> & data,u64 offset=0)
```

AST · строки 131–131

```
131 Записывает в m_begin значение data.data()
131 Записывает в m_pos значение m_begin + offset
131 Записывает в m_end значение m_begin + data.size()
```

<a id="sym-1153076"></a>

## uba::BinaryReader::InternalReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 134 · prototype

```
u64 uba::BinaryReader::InternalReadString(tchar * str,u64 charLen)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153106)

<a id="sym-1153077"></a>

## uba::BinaryReader::InternalSkipString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 135 · prototype

```
void uba::BinaryReader::InternalSkipString(u64 charLen)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153107)

<a id="sym-1153078"></a>

## uba::BinaryReader::BinaryReader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 141 · prototype

```
uba::BinaryReader::BinaryReader()
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153079"></a>

## uba::StackBinaryReader::StackBinaryReader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 147 · function

```
uba::StackBinaryReader::StackBinaryReader()
```

AST · строки 147–147

```
147 Инициализирует — : BinaryReader(buffer, 0, Capacity)
147 Записывает в *buffer значение 0
```

<a id="sym-1153080"></a>

## uba::StackBinaryReader::Reset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 148 · function

```
StackBinaryReader & uba::StackBinaryReader::Reset()
```

Границы Ctags · строки 148–148

```
148 Записывает в m_pos значение m_begin
148 Записывает в m_end значение buffer + Capacity
148 Возвращает *this
```

<a id="sym-1153081"></a>

## uba::GetUtf8WrittenBytes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 158 · function

```
u64 uba::GetUtf8WrittenBytes(const CharType * str,u64 strlen)
```

AST · строки 158–172

```
160 Объявляет — u64 actualBytes = 0;
161 Цикл — for (const CharType* i = str, *e = str + strlen; i != e; ++i)
163   Объявляет — u16 c = u16(*i);
164   Если (c < 128)
165     Обновляет actualBytes операцией += с 1
166   Иначе
166     Если (c <= 2047)
167       Обновляет actualBytes операцией += с 2
168     Иначе
169       Обновляет actualBytes операцией += с 3
171 Возвращает actualBytes
```

<a id="sym-1153082"></a>

## uba::Get7BitEncodedCount

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 174 · function

```
u8 uba::Get7BitEncodedCount(u64 value)
```

AST · строки 174–183

```
176 Объявляет — u8 count = 0;
177 Тело цикла — do
179   Операция — ++count
180   Обновляет value операцией >>= с 7
177 Условие продолжения — (value > 0)
182 Возвращает count
```

<a id="sym-1153083"></a>

## uba::GetStringWriteSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 185 · function

```
u64 uba::GetStringWriteSize(const tchar * str,u64 len)
```

AST · строки 185–193

```
187 Ветка препроцессора — #if PLATFORM_WINDOWS
188   Объявляет — u64 actualBytes = GetUtf8WrittenBytes(str, len);
189   Ветка препроцессора — #else
190     Объявляет — u64 actualBytes = len;
192 Возвращает Get7BitEncodedCount(len) + actualBytes
```

<a id="sym-1153084"></a>

## uba::BinaryWriter::WriteByte

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 197 · function

```
void uba::BinaryWriter::WriteByte(u8 value)
```

AST · строки 197–202

```
199 Вызывает UBA_ASSERT_WRITE(1)
200 Записывает в *m_pos значение value
201 Операция — ++m_pos
```

<a id="sym-1153085"></a>

## uba::BinaryWriter::WriteBytes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 204 · function

```
void uba::BinaryWriter::WriteBytes(const void * data,u64 size)
```

AST · строки 204–209

```
206 Вызывает UBA_ASSERT_WRITE(size)
207 Вызывает memcpy(m_pos, data, size)
208 Обновляет m_pos операцией += с size
```

<a id="sym-1153086"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 211 · function

```
void uba::BinaryWriter::WriteString(const tchar * str)
```

AST · строки 211–215

```
213 Вызывает UBA_ASSERT(str)
214 Вызывает WriteString(str, u64(TStrlen(str)))
```

<a id="sym-1153087"></a>

## uba::BinaryWriter::WriteUtf8String

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 218 · function

```
void uba::BinaryWriter::WriteUtf8String(const CharType * str,u64 len)
```

AST · строки 218–241

```
220 Вызывает UBA_ASSERT(str)
222 Вызывает UBA_ASSERT_WRITE(GetUtf8WrittenBytes(str, len))
224 Цикл — for (const CharType* i = str, *e = str + len; i != e; ++i)
226   Объявляет — int c = *i;
227   Если (c < 128)
228     Записывает в *m_pos++ значение u8(c)
229   Иначе
229     Если (c <= 2047)
231       Записывает в *m_pos++ значение u8(c / 64 + 192)
232       Записывает в *m_pos++ значение u8(c % 64 + 128)
234     Иначе
236       Записывает в *m_pos++ значение u8(c / 4096 + 224)
237       Записывает в *m_pos++ значение u8((c / 64) % 64 + 128)
238       Записывает в *m_pos++ значение u8((c % 64) + 128)
```

<a id="sym-1153088"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 243 · function

```
void uba::BinaryWriter::WriteString(const tchar * str,u64 len)
```

AST · строки 243–255

```
245 Вызывает UBA_ASSERT(str)
247 Вызывает Write7BitEncoded(len)
249 Ветка препроцессора — #if PLATFORM_WINDOWS
250   Вызывает UBA_ASSERT_WRITE(GetUtf8WrittenBytes(str, len))
251   Вызывает WriteUtf8String(str, len)
252   Ветка препроцессора — #else
253     Вызывает WriteBytes(str, len)
```

<a id="sym-1153089"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 257 · function

```
void uba::BinaryWriter::WriteString(const StringView & str)
```

Передаёт управление WriteString с аргументами str.data, str.count. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает WriteString(str.data, str.count)
```

<a id="sym-1153090"></a>

## uba::BinaryWriter::WriteStringf

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 262 · function

```
void uba::BinaryWriter::WriteStringf(const tchar * format,...)
```

AST · строки 262–271

```
264 Объявляет — va_list arg;
265 Вызывает va_start (arg, format)
266 Объявляет — tchar buffer[1024];
267 Объявляет — int done = Tvsprintf_s(buffer, 1024, format, arg);
267 Операция — (void)done
268 Вызывает UBA_ASSERT(done >= 0)
269 Вызывает va_end (arg)
270 Вызывает WriteString(buffer)
```

<a id="sym-1153091"></a>

## uba::BinaryWriter::WriteString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 273 · function

```
void uba::BinaryWriter::WriteString(const TString & str)
```

AST · строки 273–276

```
275 Вызывает WriteString(str.c_str(), str.size())
```

<a id="sym-1153092"></a>

## uba::BinaryWriter::WriteGuid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 278 · function

```
void uba::BinaryWriter::WriteGuid(const Guid & g)
```

AST · строки 278–285

```
280 Вызывает UBA_ASSERT_WRITE(16)
281 Объявляет — u64* v = (u64*)&g;
282 Записывает в ((u64*)m_pos)[0] значение v[0]
283 Записывает в ((u64*)m_pos)[1] значение v[1]
284 Обновляет m_pos операцией += с sizeof(u64) * 2
```

<a id="sym-1153093"></a>

## uba::BinaryWriter::WriteStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 287 · function

```
void uba::BinaryWriter::WriteStringKey(const StringKey & key)
```

AST · строки 287–293

```
289 Вызывает UBA_ASSERT_WRITE(16)
290 Записывает в ((u64*)m_pos)[0] значение key.a
291 Записывает в ((u64*)m_pos)[1] значение key.b
292 Обновляет m_pos операцией += с sizeof(u64) * 2
```

<a id="sym-1153094"></a>

## uba::BinaryWriter::WriteCasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 295 · function

```
void uba::BinaryWriter::WriteCasKey(const CasKey & key)
```

AST · строки 295–302

```
297 Вызывает UBA_ASSERT_WRITE(20)
298 Записывает в ((u64*)m_pos)[0] значение key.a
299 Записывает в ((u64*)m_pos)[1] значение key.b
300 Записывает в ((u32*)m_pos)[4] значение key.c
301 Обновляет m_pos операцией += с sizeof(u64) * 2 + sizeof(u32)
```

<a id="sym-1153095"></a>

## uba::BinaryWriter::WriteU32

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 304 · function

```
void uba::BinaryWriter::WriteU32(u32 value)
```

AST · строки 304–309

```
306 Вызывает UBA_ASSERT_WRITE(sizeof(u32))
307 Записывает в *(u32*)m_pos значение value
308 Обновляет m_pos операцией += с sizeof(u32)
```

<a id="sym-1153096"></a>

## uba::BinaryWriter::WriteU16

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 311 · function

```
void uba::BinaryWriter::WriteU16(u16 value)
```

AST · строки 311–316

```
313 Вызывает UBA_ASSERT_WRITE(sizeof(u16))
314 Записывает в *(u16*)m_pos значение value
315 Обновляет m_pos операцией += с sizeof(u16)
```

<a id="sym-1153097"></a>

## uba::BinaryWriter::WriteU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 318 · function

```
void uba::BinaryWriter::WriteU64(u64 value)
```

AST · строки 318–323

```
320 Вызывает UBA_ASSERT_WRITE(sizeof(u64))
321 Записывает в *(u64*)m_pos значение value
322 Обновляет m_pos операцией += с sizeof(u64)
```

<a id="sym-1153098"></a>

## uba::BinaryWriter::Write7BitEncoded

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 325 · function

```
void uba::BinaryWriter::Write7BitEncoded(u64 value)
```

AST · строки 325–334

```
327 Вызывает UBA_ASSERT_WRITE(Get7BitEncodedCount(value))
328 Тело цикла — do
330   Объявляет — u8 HasMoreBytes = (u8)((value > u64(0x7F)) << 7);
331   Записывает в *(m_pos++) значение (u8)(value & 0x7F) | HasMoreBytes
332   Обновляет value операцией >>= с 7
328 Условие продолжения — (value > 0)
```

<a id="sym-1153099"></a>

## uba::BinaryWriter::AllocWrite

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 336 · function

```
u8 * uba::BinaryWriter::AllocWrite(u64 bytes)
```

AST · строки 336–342

```
338 Вызывает UBA_ASSERT_WRITE(bytes)
339 Объявляет — u8* data = m_pos;
340 Обновляет m_pos операцией += с bytes
341 Возвращает data
```

<a id="sym-1153100"></a>

## uba::BinaryReader::ReadBytes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 346 · function

```
void uba::BinaryReader::ReadBytes(void * data,u64 size)
```

AST · строки 346–351

```
348 Вызывает UBA_ASSERT_READ(size)
349 Вызывает memcpy(data, m_pos, size)
350 Обновляет m_pos операцией += с size
```

<a id="sym-1153101"></a>

## uba::BinaryReader::ReadByte

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 354 · function

```
u8 uba::BinaryReader::ReadByte()
```

AST · строки 354–358

```
356 Вызывает UBA_ASSERT_READ(sizeof(u8))
357 Возвращает *m_pos++
```

<a id="sym-1153102"></a>

## uba::BinaryReader::ReadU16

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 360 · function

```
u16 uba::BinaryReader::ReadU16()
```

AST · строки 360–366

```
362 Вызывает UBA_ASSERT_READ(sizeof(u16))
363 Объявляет — u16 value = *(u16*)m_pos;
364 Обновляет m_pos операцией += с sizeof(u16)
365 Возвращает value
```

<a id="sym-1153103"></a>

## uba::BinaryReader::ReadU32

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 368 · function

```
u32 uba::BinaryReader::ReadU32()
```

AST · строки 368–374

```
370 Вызывает UBA_ASSERT_READ(sizeof(u32))
371 Объявляет — u32 value = *(u32*)m_pos;
372 Обновляет m_pos операцией += с sizeof(u32)
373 Возвращает value
```

<a id="sym-1153104"></a>

## uba::BinaryReader::ReadU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 376 · function

```
u64 uba::BinaryReader::ReadU64()
```

AST · строки 376–382

```
378 Вызывает UBA_ASSERT_READ(sizeof(u64))
379 Объявляет — u64 value = *(u64*)m_pos;
380 Обновляет m_pos операцией += с sizeof(u64)
381 Возвращает value
```

<a id="sym-1153105"></a>

## uba::BinaryReader::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 384 · function

```
u64 uba::BinaryReader::ReadString(tchar * str,u64 strCapacity)
```

AST · строки 384–395

```
386 Объявляет — u64 charLen = Read7BitEncoded();
387 Если (charLen < strCapacity - 1)
388   Возвращает InternalReadString(str, charLen)
390 Объявляет — u64 newCharLen = strCapacity - 1;
391 Объявляет — u64 res = InternalReadString(str, newCharLen);
392 Вызывает UBA_ASSERTF(false, TC("Strlen: %llu, Capacity: %llu Read: %s"), charLen, strCapacity, str)
393 Вызывает InternalSkipString(charLen - newCharLen)
394 Возвращает res
```

<a id="sym-1153106"></a>

## uba::BinaryReader::InternalReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 397 · function

```
u64 uba::BinaryReader::InternalReadString(tchar * str,u64 charLen)
```

AST · строки 397–444

```
399 Ветка препроцессора — #if PLATFORM_WINDOWS
400   Объявляет — tchar* it = str;
401   Объявляет — const u8* pos = m_pos;
402   Объявляет — u64 left = charLen;
403   Цикл с условием — while (left--)
405     Вызывает UBA_ASSERT_READ(1)
406     Объявляет — u8 a = *pos++;
407     Если (a <= 127)
409       Записывает в *it++ значение a
410       Переходит к следующей итерации — continue;
412     Вызывает UBA_ASSERT_READ(1)
413     Объявляет — u8 b = *pos++;
414     Если (a >= 192 && a <= 223)
416       Записывает в *it++ значение (a-192)*64 + (b-128)
417       Переходит к следующей итерации — continue;
419     Вызывает UBA_ASSERT_READ(1)
420     Объявляет — u8 c = *pos++;
421     Если (a >= 224 && a <= 239)
423       Записывает в *it++ значение (a-224)*4096 + (b-128)*64 + (c-128)
424       Переходит к следующей итерации — continue;
426     Если (a >= 240 && a <= 253)
429       Вызывает UBA_ASSERTF(false, TC("This should not happen, data is corrupt (Reader Start:0x%llx Pos:%llu Length:%llu Data:%.*s)"), u64(m_begin), u64(pos - m_begin), u64(m_end - m_begin), u32(it - str), str)
430       Записывает в *it++ значение tchar(~0)
431       Переходит к следующей итерации — continue;
433     Вызывает UBA_ASSERTF(false, TC("This should not happen, data is corrupt (Reader Start:0x%llx Pos:%llu Length:%llu Data:%.*s)"), u64(m_begin), u64(pos - m_begin), u64(m_end - m_begin), u32(it - str), str)
434     Записывает в *it++ значение tchar(~0)
436   Записывает в *it значение 0
437   Записывает в m_pos значение pos
438   Возвращает u64(it - str)
439   Ветка препроцессора — #else
440     Вызывает ReadBytes(str, charLen)
441     Записывает в str[charLen] значение 0
442     Возвращает charLen
```

<a id="sym-1153107"></a>

## uba::BinaryReader::InternalSkipString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 446 · function

```
void uba::BinaryReader::InternalSkipString(u64 charLen)
```

AST · строки 446–476

```
448 Ветка препроцессора — #if PLATFORM_WINDOWS
449   Объявляет — const u8* pos = m_pos;
450   Объявляет — u64 left = charLen;
451   Цикл с условием — while (left--)
453     Вызывает UBA_ASSERT_READ(1)
454     Объявляет — u8 a = *pos++;
455     Если (a <= 127)
456       Переходит к следующей итерации — continue;
457     Вызывает UBA_ASSERT_READ(1)
458     Операция — pos++
459     Если (a >= 192 && a <= 223)
460       Переходит к следующей итерации — continue;
461     Вызывает UBA_ASSERT_READ(1)
462     Операция — pos++
463     Если (a >= 224 && a <= 239)
464       Переходит к следующей итерации — continue;
465     Если (a >= 240 && a <= 253)
467       Вызывает UBA_ASSERT(false)
468       Переходит к следующей итерации — continue;
470     Вызывает UBA_ASSERT(false)
472   Записывает в m_pos значение pos
473   Ветка препроцессора — #else
474     Вызывает Skip(charLen)
```

<a id="sym-1153108"></a>

## uba::BinaryReader::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 478 · function

```
void uba::BinaryReader::ReadString(StringBufferBase & out)
```

AST · строки 478–481

```
480 Обновляет out.count операцией += с u32(ReadString(out.data + out.count, (out.capacity - out.count)))
```

<a id="sym-1153109"></a>

## uba::BinaryReader::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 483 · function

```
TString uba::BinaryReader::ReadString()
```

AST · строки 483–490

```
485 Объявляет — TString res;
486 Объявляет — u64 len = Read7BitEncoded();
487 Вызывает res.resize(len)
488 Вызывает InternalReadString((tchar*)res.data(), len)
489 Возвращает res
```

<a id="sym-1153110"></a>

## uba::BinaryReader::SkipString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 492 · function

```
void uba::BinaryReader::SkipString()
```

AST · строки 492–496

```
494 Объявляет — u64 charLen = Read7BitEncoded();
495 Вызывает InternalSkipString(charLen)
```

<a id="sym-1153111"></a>

## uba::BinaryReader::ReadGuid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 498 · function

```
Guid uba::BinaryReader::ReadGuid()
```

AST · строки 498–506

```
500 Вызывает UBA_ASSERT_READ(sizeof(Guid))
501 Объявляет — u64 g[2];
502 Записывает в g[0] значение *(u64*)m_pos
503 Записывает в g[1] значение ((u64*)m_pos)[1]
504 Обновляет m_pos операцией += с sizeof(u64) * 2
505 Возвращает *(Guid*)g
```

<a id="sym-1153112"></a>

## uba::BinaryReader::ReadStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 508 · function

```
StringKey uba::BinaryReader::ReadStringKey()
```

AST · строки 508–516

```
510 Вызывает UBA_ASSERT_READ(sizeof(StringKey))
511 Объявляет — StringKey k;
512 Записывает в k.a значение *(u64*)m_pos
513 Записывает в k.b значение ((u64*)m_pos)[1]
514 Обновляет m_pos операцией += с sizeof(u64) * 2
515 Возвращает k
```

<a id="sym-1153113"></a>

## uba::BinaryReader::ReadCasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 518 · function

```
CasKey uba::BinaryReader::ReadCasKey()
```

AST · строки 518–527

```
520 Вызывает UBA_ASSERT_READ(sizeof(CasKey))
521 Объявляет — CasKey k;
522 Записывает в k.a значение *(u64*)m_pos
523 Записывает в k.b значение ((u64*)m_pos)[1]
524 Записывает в k.c значение ((u32*)m_pos)[4]
525 Обновляет m_pos операцией += с sizeof(u64) * 2 + sizeof(u32)
526 Возвращает k
```

<a id="sym-1153114"></a>

## uba::BinaryReader::Read7BitEncoded

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 529 · function

```
u64 uba::BinaryReader::Read7BitEncoded()
```

AST · строки 529–545

```
531 Объявляет — const u8* pos = m_pos;
532 Объявляет — u64 result = 0;
533 Объявляет — u64 byteIndex = 0;
534 Объявляет — bool hasMoreBytes;
535 Тело цикла — do
537   Вызывает UBA_ASSERT_READ(1)
538   Объявляет — u8 value = *pos++;
539   Записывает в hasMoreBytes значение value & 0x80
540   Обновляет result операцией |= с u64(value & 0x7f) << (byteIndex * 7)
541   Операция — ++byteIndex
535 Условие продолжения — (hasMoreBytes)
543 Записывает в m_pos значение pos
544 Возвращает result
```

<a id="sym-1153115"></a>

## uba::BinaryReader::TryRead7BitEncoded

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 547 · function

```
bool uba::BinaryReader::TryRead7BitEncoded(u64 & outValue)
```

AST · строки 547–565

```
549 Объявляет — const u8* pos = m_pos;
550 Объявляет — u64 result = 0;
551 Объявляет — u64 byteIndex = 0;
552 Объявляет — bool hasMoreBytes;
553 Тело цикла — do
555   Если (m_pos >= m_end)
556     Возвращает false
557   Объявляет — u8 value = *pos++;
558   Записывает в hasMoreBytes значение value & 0x80
559   Обновляет result операцией |= с u64(value & 0x7f) << (byteIndex * 7)
560   Операция — ++byteIndex
553 Условие продолжения — (hasMoreBytes)
562 Записывает в outValue значение result
563 Записывает в m_pos значение pos
564 Возвращает true
```

<a id="sym-1153116"></a>

## uba::BinaryReader::TryReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 567 · function

```
bool uba::BinaryReader::TryReadString(StringBufferBase & out)
```

AST · строки 567–617

```
569 Ветка препроцессора — #if PLATFORM_WINDOWS
570   Объявляет — u64 charLen;
571   Если (!TryRead7BitEncoded(charLen))
572     Возвращает false
573   Объявляет — tchar* it = out.data + out.count;
574   Объявляет — u64 left = charLen;
575   Цикл с условием — while (left--)
577     Если (m_pos >= m_end)
578       Возвращает false
579     Объявляет — u8 a = *m_pos++;
580     Если (a <= 127)
582       Записывает в *it++ значение a
583       Переходит к следующей итерации — continue;
585     Если (m_pos >= m_end)
586       Возвращает false
587     Объявляет — u8 b = *m_pos++;
588     Если (a >= 192 && a <= 223)
590       Записывает в *it++ значение (a-192)*64 + (b-128)
591       Переходит к следующей итерации — continue;
593     Если (m_pos >= m_end)
594       Возвращает false
595     Объявляет — u8 c = *m_pos++;
596     Если (a >= 224 && a <= 239)
598       Записывает в *it++ значение (a-224)*4096 + (b-128)*64 + (c-128)
599       Переходит к следующей итерации — continue;
601     Возвращает false
603   Записывает в *it значение 0
604   Записывает в out.count значение u32(it - out.data)
605   Ветка препроцессора — #else
606     Объявляет — u64 charLen;
607     Если (!TryRead7BitEncoded(charLen))
608       Возвращает false
609     Объявляет — u32 strCapacity = out.capacity - out.count;
610     Если (charLen >= strCapacity)
611       Возвращает false
612     Вызывает ReadBytes(out.data + out.count, charLen)
613     Обновляет out.count операцией += с charLen
614     Записывает в out.data[out.count] значение 0
616 Возвращает true
```

<a id="sym-1153117"></a>

## uba::BinaryReader::ReadUtf8Char

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 620 · function

```
CharType uba::BinaryReader::ReadUtf8Char()
```

AST · строки 620–645

```
622 Вызывает UBA_ASSERT_READ(1)
623 Объявляет — u8 a = *m_pos++;
624 Если (a <= 127)
625   Возвращает CharType(a)
627 Вызывает UBA_ASSERT_READ(1)
628 Объявляет — u8 b = *m_pos++;
629 Если (a >= 192 && a <= 223)
630   Возвращает CharType((a-192)*64 + (b-128))
632 Вызывает UBA_ASSERT_READ(1)
633 Объявляет — u8 c = *m_pos++;
634 Если (a >= 224 && a <= 239)
635   Возвращает CharType((a-224)*4096 + (b-128)*64 + (c-128))
637 Если (a >= 240 && a <= 253)
639   Вызывает UBA_ASSERT(false)
640   Возвращает CharType(~0)
643 Вызывает UBA_ASSERT(false)
644 Возвращает CharType(~0)
```

<a id="sym-1153118"></a>

## uba::BinaryReader::PeekU32

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 647 · function

```
u32 uba::BinaryReader::PeekU32()
```

AST · строки 647–650

```
649 Возвращает *(u32*)m_pos
```

<a id="sym-1153119"></a>

## uba::BinaryReader::PeekU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaBinaryReaderWriter.h, строка 652 · function

```
u64 uba::BinaryReader::PeekU64()
```

AST · строки 652–655

```
654 Возвращает *(u64*)m_pos
```

<a id="sym-1153120"></a>

## uba::CompressedFileHeader::CompressedFileHeader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaCompressedFileHeader.h, строка 13 · function

```
uba::CompressedFileHeader::CompressedFileHeader(const CasKey & key)
```

AST · строки 13–16

```
13 Инициализирует — : casKey(key)
15 Вызывает memcpy(&magic, Magic, sizeof(magic))
```

<a id="sym-1153121"></a>

## uba::CompressedFileHeader::IsValid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaCompressedFileHeader.h, строка 18 · function

```
bool uba::CompressedFileHeader::IsValid() const
```

AST · строки 18–18

```
18 Возвращает memcmp(&magic, Magic, sizeof(Magic)) == 0
```

<a id="sym-1153122"></a>

## std::mi_realloc

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaCorePch.h, строка 9 · function

```
void * std::mi_realloc(void * p,size_t newsize)
```

AST · строки 9–9

```
9 Возвращает ::mi_realloc(p, newsize)
```

<a id="sym-1153123"></a>

## uba::FromU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 55 · function

```
DirTableSize uba::FromU64(u64 v)
```

AST · строки 55–55

```
55 Возвращает {u32(v), u32(v >> 32u)}
```

<a id="sym-1153124"></a>

## uba::ToU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 56 · function

```
u64 uba::ToU64(DirTableSize size)
```

AST · строки 56–56

```
56 Возвращает size.main + (u64(size.overlay) << 32llu)
```

<a id="sym-1153125"></a>

## uba::IsDirectoryEntry

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 59 · function

```
bool uba::IsDirectoryEntry(DirTableOffset d)
```

AST · строки 59–59

```
59 Возвращает (d.internal & DirectoryEntryFlag) != 0
```

<a id="sym-1153126"></a>

## uba::IsValidEntry

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 60 · function

```
bool uba::IsValidEntry(DirTableOffset d)
```

Результат определяет оператор != для левого операнда d.internal и правого операнда InvalidTableOffset.

AST · строки 60–60

```
60 Возвращает d.internal != InvalidTableOffset
```

<a id="sym-1153127"></a>

## uba::IsOverlayOffset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 61 · function

```
bool uba::IsOverlayOffset(DirTableOffset d)
```

AST · строки 61–61

```
61 Возвращает (d.internal & OverlayTableFlag) != 0
```

<a id="sym-1153128"></a>

## uba::DirectoryTable::BucketAllocator::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 73 · function

```
void * uba::DirectoryTable::BucketAllocator::Allocate(u64 size,u64 align)
```

AST · строки 73–81

```
75 Если (!m_block)
76   Возвращает Allocator::Allocate(size, align)
77 Объявляет — u64 aligned = AlignUp(m_block->writtenSize, align);
78 Если (aligned + size > m_block->reserveSize)
79   Возвращает Allocator::Allocate(size, align)
80 Возвращает m_block->Allocate(size, align, TC("Buckets"))
```

<a id="sym-1153129"></a>

## uba::DirectoryTable::BucketAllocator::Deallocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 82 · function

```
void uba::DirectoryTable::BucketAllocator::Deallocate(void * p,u64 size,u64 align)
```

AST · строки 82–86

```
84 Если (!m_block || p < m_block->memory || p >= m_block->memory + m_block->reserveSize)
85   Вызывает Allocator::Deallocate(p, size, align)
```

<a id="sym-1153130"></a>

## uba::DirectoryTable::BucketAllocator::BucketAllocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 87 · function

```
uba::DirectoryTable::BucketAllocator::BucketAllocator()
```

AST · строки 87–87

```
87 Инициализирует — : m_block(nullptr)
87 Пустое тело функции.
```

<a id="sym-1153131"></a>

## uba::DirectoryTable::BucketAllocator::BucketAllocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 88 · function

```
uba::DirectoryTable::BucketAllocator::BucketAllocator(MemoryBlock & b)
```

AST · строки 88–88

```
88 Инициализирует — : m_block(&b)
88 Пустое тело функции.
```

<a id="sym-1153132"></a>

## uba::DirectoryTable::Directory::Directory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 96 · function

```
uba::DirectoryTable::Directory::Directory(MemoryBlock & block)
```

AST · строки 96–96

```
96 Инициализирует — : files(block, block)
96 Пустое тело функции.
```

<a id="sym-1153133"></a>

## uba::DirectoryTable::Init

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 107 · prototype

```
void uba::DirectoryTable::Init(const u8 * mem,u32 tableCount,u32 tableSize)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153162)

<a id="sym-1153134"></a>

## uba::DirectoryTable::InitOverlay

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 108 · prototype

```
void uba::DirectoryTable::InitOverlay(const u8 * mem,u32 tableSize)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153163)

<a id="sym-1153135"></a>

## uba::DirectoryTable::DeinitOverlay

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 109 · prototype

```
void uba::DirectoryTable::DeinitOverlay()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153164)

<a id="sym-1153136"></a>

## uba::DirectoryTable::ParseDirectoryTable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 110 · prototype

```
void uba::DirectoryTable::ParseDirectoryTable(DirTableSize size)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153165)

<a id="sym-1153137"></a>

## uba::DirectoryTable::ParseDirectoryTableNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 111 · prototype

```
void uba::DirectoryTable::ParseDirectoryTableNoLock(DirTableSize size)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153166)

<a id="sym-1153138"></a>

## uba::DirectoryTable::ParseDirectoryTableNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 112 · prototype

```
void uba::DirectoryTable::ParseDirectoryTableNoLock(const u8 * memory,u32 from,u32 to,u32 isOverlayFlag)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153167)

<a id="sym-1153139"></a>

## uba::DirectoryTable::PopulateDirectory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 113 · prototype

```
void uba::DirectoryTable::PopulateDirectory(const StringKeyHasher & hasher,Directory & dir)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153168)

<a id="sym-1153140"></a>

## uba::DirectoryTable::IsDirectoryUpToDate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 114 · prototype

```
bool uba::DirectoryTable::IsDirectoryUpToDate(Directory & dir)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153169)

<a id="sym-1153141"></a>

## uba::DirectoryTable::PopulateDirectoryNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 115 · prototype

```
void uba::DirectoryTable::PopulateDirectoryNoLock(const StringKeyHasher & hasher,Directory & dir)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153170)

<a id="sym-1153142"></a>

## uba::DirectoryTable::GetReader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 116 · prototype

```
BinaryReader uba::DirectoryTable::GetReader(u32 tableOffset)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153171)

<a id="sym-1153143"></a>

## uba::DirectoryTable::PopulateDirectoryRecursive

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 117 · prototype

```
void uba::DirectoryTable::PopulateDirectoryRecursive(const StringKeyHasher & hasher,u32 latestOffset,u32 populatedOffset,EntryLookup & files,u32 isOverlayFlag)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153172)

<a id="sym-1153144"></a>

## uba::DirectoryTable::PopulateDirectoryWithFiles

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 118 · prototype

```
void uba::DirectoryTable::PopulateDirectoryWithFiles(BinaryReader & reader,const StringKeyHasher & hasher,EntryLookup & files,u32 isOverlayFlag)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153173)

<a id="sym-1153145"></a>

## uba::DirectoryTable::EntryExists

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 130 · prototype

```
Exists uba::DirectoryTable::EntryExists(StringKey entryKey,StringView entryName,bool checkIfDir=false,DirTableOffset * outTableOffset=nullptr)
```

Комментарий исходника

```
When checkIfDir is true these functions will search for the offset where a directory stores its files.
It is only useful when the intention is to traverse files inside the dir.
NOTE, even if checkIfDir is true you can still get back a normal "file entry" representing the dir. "IsDirectoryEntry(tableOffset)" can be used to check which one it is
```

<a id="sym-1153146"></a>

## uba::DirectoryTable::EntryExistsNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 131 · prototype

```
Exists uba::DirectoryTable::EntryExistsNoLock(StringKey entryKey,StringView entryName,bool checkIfDir=false,DirTableOffset * outTableOffset=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153147"></a>

## uba::DirectoryTable::EntryExists

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 132 · prototype

```
Exists uba::DirectoryTable::EntryExists(StringView str,bool checkIfDir=false,DirTableOffset * outTableOffset=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153148"></a>

## uba::DirectoryTable::GetAttributes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 143 · prototype

```
u32 uba::DirectoryTable::GetAttributes(DirTableOffset tableOffset)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153177)

<a id="sym-1153149"></a>

## uba::DirectoryTable::GetEntryInformation

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 144 · prototype

```
u32 uba::DirectoryTable::GetEntryInformation(EntryInformation & outInfo,DirTableOffset tableOffset,tchar * outFileName=nullptr,u32 fileNameCapacity=0)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153178)

<a id="sym-1153150"></a>

## uba::DirectoryTable::GetEntrySymlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 145 · prototype

```
bool uba::DirectoryTable::GetEntrySymlink(StringBufferBase & out,DirTableOffset tableOffset)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153179)

<a id="sym-1153151"></a>

## uba::DirectoryTable::GetFinalPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 146 · prototype

```
void uba::DirectoryTable::GetFinalPath(StringBufferBase & out,const tchar * path)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153180)

<a id="sym-1153152"></a>

## uba::DirectoryTable::GetRealPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 147 · prototype

```
bool uba::DirectoryTable::GetRealPath(StringBufferBase & out,const tchar * path,u32 maxLinkDepth=40)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153181)

<a id="sym-1153153"></a>

## uba::DirectoryTable::GetLatestOffset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 148 · prototype

```
bool uba::DirectoryTable::GetLatestOffset(DirTableOffset & out,const Directory & dir)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153182)

<a id="sym-1153154"></a>

## uba::DirectoryTable::ContainsFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 149 · prototype

```
bool uba::DirectoryTable::ContainsFile(const StringKeyHasher & hasher,Directory & dir,StringKey fileNameKey)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153183)

<a id="sym-1153155"></a>

## uba::DirectoryTable::TraverseOriginalFilesNoPopulate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 153 · prototype

```
void uba::DirectoryTable::TraverseOriginalFilesNoPopulate(DirTableOffset tableOffset,const Func & func)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153184)

Комментарий исходника

```
This function only traverses the entries that was in the original populate and does not populate the lookup table.
Can be used for scenarios where we know we only want the files that existed before the session started and not files that were added while active
```

<a id="sym-1153156"></a>

## uba::DirectoryTable::TraverseFilesRecursiveNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 156 · prototype

```
void uba::DirectoryTable::TraverseFilesRecursiveNoLock(StringView path,const Func & func)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153185)

Комментарий исходника

```
Func is (const DirectoryTable::EntryInformation& info, StringView fileName, DirTableOffset fileOffset)
```

<a id="sym-1153157"></a>

## uba::DirectoryTable::TraverseAllFilesNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 157 · prototype

```
void uba::DirectoryTable::TraverseAllFilesNoLock(const Func & func)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153186)

Комментарий исходника

```
Func is (const DirectoryTable::EntryInformation& info, StringView fileName, DirTableOffset fileOffset)
```

<a id="sym-1153158"></a>

## uba::DirectoryTable::DirectoryTable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 159 · prototype

```
uba::DirectoryTable::DirectoryTable(MemoryBlock & block)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153187)

<a id="sym-1153159"></a>

## uba::DirectoryTable::DirectoryTable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 160 · prototype

```
uba::DirectoryTable::DirectoryTable(const DirectoryTable &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153160"></a>

## uba::DirectoryTable::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 161 · prototype

```
void uba::DirectoryTable::operator =(const DirectoryTable &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153161"></a>

## uba::DirectoryTable::IsOverlayOffset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 162 · function

```
bool uba::DirectoryTable::IsOverlayOffset(u32 offset)
```

AST · строки 162–162

```
162 Возвращает (offset & OverlayTableFlag) != 0
```

<a id="sym-1153162"></a>

## uba::DirectoryTable::Init

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 178 · function

```
void uba::DirectoryTable::Init(const u8 * mem,u32 tableCount,u32 tableSize)
```

AST · строки 178–184

```
180 Записывает в m_memory значение mem
181 Вызывает m_lookup.reserve(tableCount + 100)
182 Вызывает m_memoryBlock.CommitNoLock(tableCount*(sizeof(DirLookup::value_type)+16), TC(""))
183 Вызывает ParseDirectoryTable({tableSize, 0u})
```

<a id="sym-1153163"></a>

## uba::DirectoryTable::InitOverlay

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 186 · function

```
void uba::DirectoryTable::InitOverlay(const u8 * mem,u32 tableSize)
```

AST · строки 186–191

```
188 Записывает в m_overlayMemory значение mem
189 Вызывает ParseDirectoryTableNoLock(mem, 0, tableSize, OverlayTableFlag)
190 Записывает в m_overlaySize значение tableSize
```

<a id="sym-1153164"></a>

## uba::DirectoryTable::DeinitOverlay

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 193 · function

```
void uba::DirectoryTable::DeinitOverlay()
```

AST · строки 193–228

```
195 Если (!m_overlaySize)
196   Завершает вызов без значения
198 Цикл — for (auto i=m_lookup.begin(), e=m_lookup.end(); i!=e;)
200   Объявляет — auto& dir = i->second;
203   Если (dir.latestOverlayOffset == InvalidTableOffset)
205     Операция — ++i
206     Переходит к следующей итерации — continue;
210   Если (dir.latestOffset == InvalidTableOffset)
212     Записывает в i значение m_lookup.erase(i)
213     Записывает в e значение m_lookup.end()
214     Переходит к следующей итерации — continue;
217   Записывает в dir.latestOverlayOffset значение InvalidTableOffset
218   Записывает в dir.populatedOverlayOffset значение InvalidTableOffset
221   Вызывает dir.files.clear()
222   Записывает в dir.populatedOffset значение InvalidTableOffset
224   Операция — ++i
226 Записывает в m_overlayMemory значение nullptr
227 Записывает в m_overlaySize значение 0
```

<a id="sym-1153165"></a>

## uba::DirectoryTable::ParseDirectoryTable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 230 · function

```
void uba::DirectoryTable::ParseDirectoryTable(DirTableSize size)
```

AST · строки 230–234

```
232 Вызывает SCOPED_WRITE_LOCK(m_lookupLock, lock)
233 Вызывает ParseDirectoryTableNoLock(size)
```

<a id="sym-1153166"></a>

## uba::DirectoryTable::ParseDirectoryTableNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 236 · function

```
void uba::DirectoryTable::ParseDirectoryTableNoLock(DirTableSize size)
```

AST · строки 236–248

```
238 Если (size.main > m_memorySize)
240   Вызывает ParseDirectoryTableNoLock(m_memory, m_memorySize, size.main, 0)
241   Записывает в m_memorySize значение size.main
243 Если (size.overlay > m_overlaySize)
245   Вызывает ParseDirectoryTableNoLock(m_overlayMemory, m_overlaySize, size.overlay, OverlayTableFlag)
246   Записывает в m_overlaySize значение size.overlay
```

<a id="sym-1153167"></a>

## uba::DirectoryTable::ParseDirectoryTableNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 250 · function

```
void uba::DirectoryTable::ParseDirectoryTableNoLock(const u8 * memory,u32 from,u32 to,u32 isOverlayFlag)
```

AST · строки 250–267

```
252 Объявляет — BinaryReader reader(memory, from, to);
253 Цикл с условием — while (true)
255   Объявляет — u64 pos = reader.GetPosition();
256   Если (pos == to)
257     Выходит из ближайшего цикла или switch — break;
258   Вызывает UBA_ASSERTF(pos < to, TC("Should never read past size (pos: %llu, size: %u)"), pos, to)
259   Объявляет — u64 storageSize = reader.Read7BitEncoded();
260   Объявляет — StringKey dirKey = reader.ReadStringKey();
261   Объявляет — Directory& dir = m_lookup.try_emplace(dirKey, m_memoryBlock).first->second;
262   Объявляет — u32& tableOffset = isOverlayFlag ? dir.latestOverlayOffset : dir.latestOffset;
263   Вызывает UBA_ASSERTF(!IsOverlayOffset(tableOffset) || IsOverlayOffset(isOverlayFlag), TC("Can't add non-overlay directory items after overlay items"))
264   Записывает в tableOffset значение u32(reader.GetPosition()) | isOverlayFlag
265   Вызывает reader.Skip(storageSize - sizeof(dirKey))
```

<a id="sym-1153168"></a>

## uba::DirectoryTable::PopulateDirectory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 269 · function

```
void uba::DirectoryTable::PopulateDirectory(const StringKeyHasher & hasher,Directory & dir)
```

AST · строки 269–273

```
271 Вызывает SCOPED_WRITE_LOCK(dir.lock, lock)
272 Вызывает PopulateDirectoryNoLock(hasher, dir)
```

<a id="sym-1153169"></a>

## uba::DirectoryTable::IsDirectoryUpToDate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 275 · function

```
bool uba::DirectoryTable::IsDirectoryUpToDate(Directory & dir)
```

AST · строки 275–278

```
277 Возвращает dir.populatedOffset == dir.latestOffset && dir.populatedOverlayOffset == dir.latestOverlayOffset
```

<a id="sym-1153170"></a>

## uba::DirectoryTable::PopulateDirectoryNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 280 · function

```
void uba::DirectoryTable::PopulateDirectoryNoLock(const StringKeyHasher & hasher,Directory & dir)
```

AST · строки 280–292

```
282 Если (dir.populatedOffset != dir.latestOffset)
284   Вызывает PopulateDirectoryRecursive(hasher, dir.latestOffset, dir.populatedOffset, dir.files, 0)
285   Записывает в dir.populatedOffset значение dir.latestOffset
287 Если (dir.populatedOverlayOffset != dir.latestOverlayOffset)
289   Вызывает PopulateDirectoryRecursive(hasher, dir.latestOverlayOffset, dir.populatedOverlayOffset, dir.files, OverlayTableFlag)
290   Записывает в dir.populatedOverlayOffset значение dir.latestOverlayOffset
```

<a id="sym-1153171"></a>

## uba::DirectoryTable::GetReader

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 294 · function

```
BinaryReader uba::DirectoryTable::GetReader(u32 tableOffset)
```

AST · строки 294–300

```
296 Если (IsOverlayOffset(tableOffset))
297   Возвращает BinaryReader(m_overlayMemory, tableOffset - OverlayTableFlag)
298 Иначе
299   Возвращает BinaryReader(m_memory, tableOffset)
```

<a id="sym-1153172"></a>

## uba::DirectoryTable::PopulateDirectoryRecursive

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 302 · function

```
void uba::DirectoryTable::PopulateDirectoryRecursive(const StringKeyHasher & hasher,u32 latestOffset,u32 populatedOffset,EntryLookup & files,u32 isOverlayFlag)
```

AST · строки 302–356

```
304 Объявляет — BinaryReader reader(isOverlayFlag?m_overlayMemory:m_memory, latestOffset&~isOverlayFlag);
306 Объявляет — u32 prevTableOffset = u32(reader.Read7BitEncoded());
312 Ветка препроцессора — #if UBA_STUB_BUILD
313   Объявляет — u32 buffer[1024];
314   Ветка препроцессора — #else
315     Объявляет — u32 buffer[48*1024];
317 Объявляет — u32 count = 0;
318 Объявляет — u32* readerOffsets = buffer;
319 Записывает в readerOffsets[count++] значение u32(reader.GetPosition())
320 Объявляет — bool firstIsRoot = true;
321 Цикл с условием — while (true)
323   Если (prevTableOffset == InvalidTableOffset || prevTableOffset == populatedOffset)
325     Записывает в firstIsRoot значение prevTableOffset == InvalidTableOffset
326     Выходит из ближайшего цикла или switch — break;
328   Вызывает reader.SetPosition(prevTableOffset)
329   Записывает в prevTableOffset значение u32(reader.Read7BitEncoded())
330   Записывает в readerOffsets[count++] значение u32(reader.GetPosition())
331   Если (count == sizeof_array(buffer))
333     Записывает в readerOffsets значение new u32[1024*1024]
334     Вызывает memcpy(readerOffsets, buffer, sizeof(buffer))
338 Цикл — for (u32 i=count; i>0; --i)
340   Вызывает reader.SetPosition(readerOffsets[i-1])
341   Если (firstIsRoot)
343     Записывает в firstIsRoot значение false
344     Объявляет — u32 attr = reader.ReadFileAttributes();
345     Если (!attr)
346       Переходит к следующей итерации — continue;
347     Вызывает reader.ReadVolumeSerial()
348     Вызывает reader.ReadFileIndex()
351   Вызывает PopulateDirectoryWithFiles(reader, hasher, files, isOverlayFlag)
354 Если (readerOffsets != buffer)
355   Операция — delete[] readerOffsets
```

<a id="sym-1153173"></a>

## uba::DirectoryTable::PopulateDirectoryWithFiles

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 358 · function

```
void uba::DirectoryTable::PopulateDirectoryWithFiles(BinaryReader & reader,const StringKeyHasher & hasher,EntryLookup & files,u32 isOverlayFlag)
```

AST · строки 358–399

```
360 Объявляет — u64 itemCount = reader.Read7BitEncoded();
362 Вызывает files.reserve(u32(files.size() + itemCount))
364 Объявляет — StringBuffer<> filename;
365 Вызывает filename.Append(PathSeparator)
367 Цикл с условием — while (itemCount--)
369   Объявляет — u32 offset = u32(reader.GetPosition());
370   Вызывает filename.Resize(1)
371   Вызывает reader.ReadString(filename)
372   Если (CaseInsensitiveFs)
373     Вызывает filename.MakeLower()
374   Объявляет — u32 attr = reader.ReadFileAttributes();
375   Вызывает reader.ReadVolumeSerial()
376   Вызывает reader.ReadFileIndex()
378   Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
379     Если (IsSymlink(attr))
380       Вызывает reader.SkipString()
383   Если (!IsDirectory(attr))
385     Вызывает reader.ReadFileTime()
386     Вызывает reader.ReadFileSize()
389   Объявляет — StringKey filenameKey = ToStringKey(hasher, filename.data, filename.count);
391   Объявляет — DirTableOffset& fileOffset = files[filenameKey];
395   Если (!isOverlayFlag && fileOffset.internal != InvalidTableOffset && IsOverlayOffset(fileOffset.internal))
396     Переходит к следующей итерации — continue;
397   Записывает в fileOffset.internal значение offset | isOverlayFlag
```

<a id="sym-1153174"></a>

## uba::DirectoryTable::EntryExists

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 401 · function

```
DirectoryTable::Exists uba::DirectoryTable::EntryExists(StringKey entryKey,StringView entryName,bool checkIfDir,DirTableOffset * outTableOffset)
```

AST · строки 401–405

```
403 Вызывает SCOPED_READ_LOCK(m_lookupLock, lock)
404 Возвращает EntryExistsNoLock(entryKey, entryName, checkIfDir, outTableOffset)
```

<a id="sym-1153175"></a>

## uba::DirectoryTable::EntryExistsNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 407 · function

```
DirectoryTable::Exists uba::DirectoryTable::EntryExistsNoLock(StringKey entryKey,StringView entryName,bool checkIfDir,DirTableOffset * outTableOffset)
```

AST с фрагментами · строки 407–490

```
409 Объявляет — u32 startSkip = 2;
410 Если (checkIfDir)
412   Объявляет — auto findIt = m_lookup.find(entryKey);
413   Если (findIt != m_lookup.end())
415     Если (outTableOffset)
417       Если (findIt->second.latestOverlayOffset)
418         Записывает в outTableOffset->internal значение u32(findIt->second.latestOverlayOffset) | DirectoryEntryFlag
419       Иначе
420         Записывает в outTableOffset->internal значение u32(findIt->second.latestOffset) | DirectoryEntryFlag
422     Возвращает Exists_Yes
424   Записывает в startSkip значение 1
428 Объявляет — const tchar* rend = entryName.data;
429 Объявляет — const tchar* rit = rend + entryName.count - startSkip;
431 Объявляет — bool inAncestor = false;
432 Цикл с условием — while (rit > rend)
434   Если (*rit != PathSeparator)
436     Операция — --rit
438     Ветка препроцессора — #if !PLATFORM_WINDOWS
439       Если (rit != rend)
439         Операция — 
441     Переходит к следующей итерации — continue;
444   Объявляет — u64 sublen = u64(rit - rend);
446   Объявляет — StringKeyHasher ancestorHasher;
447   Вызывает ancestorHasher.Update(rend, sublen)
448   Объявляет — StringKey ancestorKey = ToStringKey(ancestorHasher);
449   Объявляет — auto dirIt = m_lookup.find(ancestorKey);
450   Если (dirIt != m_lookup.end())
452     Объявляет — DirectoryTable::Directory& parentDir = dirIt->second;
453     Если (parentDir.populatedOffset != parentDir.latestOffset || parentDir.populatedOverlayOffset != parentDir.latestOverlayOffset)
455       Вызывает SCOPED_WRITE_LOCK(parentDir.lock, lock)
456       Если (parentDir.populatedOffset != parentDir.latestOffset)
458         Вызывает PopulateDirectoryRecursive(ancestorHasher, parentDir.latestOffset, parentDir.populatedOffset, parentDir.files, 0)
459         Записывает в parentDir.populatedOffset значение parentDir.latestOffset
461       Если (parentDir.populatedOverlayOffset != parentDir.latestOverlayOffset)
463         Вызывает PopulateDirectoryRecursive(ancestorHasher, parentDir.latestOverlayOffset, parentDir.populatedOverlayOffset, parentDir.files, OverlayTableFlag)
464         Записывает в parentDir.populatedOverlayOffset значение parentDir.latestOverlayOffset
468     Вызывает SCOPED_READ_LOCK(parentDir.lock, lock)
469     Объявляет — auto entryIt = parentDir.files.find(entryKey);
470     Если (entryIt == parentDir.files.end())
471       Возвращает Exists_No
472     Если (inAncestor)
474       Объявляет — BinaryReader reader(GetReader(entryIt->second.internal));
475       Вызывает reader.SkipString()
476       Если (!IsDirectory(reader.ReadFileAttributes()))
477         Возвращает Exists_No
478       Возвращает Exists_Maybe
480     Если (outTableOffset)
481       Записывает в outTableOffset->internal значение entryIt->second.internal
482     Возвращает Exists_Yes
485   Записывает в entryKey значение ancestorKey
486   Операция — --rit
487   Записывает в inAncestor значение true
489 Возвращает Exists_Maybe
```

<a id="sym-1153176"></a>

## uba::DirectoryTable::EntryExists

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 492 · function

```
DirectoryTable::Exists uba::DirectoryTable::EntryExists(StringView str,bool checkIfDir,DirTableOffset * outTableOffset)
```

AST · строки 492–500

```
494 Объявляет — StringBuffer<> str2(str);
495 Если (str2[str2.count-1] == PathSeparator)
496   Вызывает str2.Resize(str2.count-1)
497 Если (CaseInsensitiveFs)
498   Вызывает str2.MakeLower()
499 Возвращает EntryExists(ToStringKey(str2), str2, checkIfDir, outTableOffset)
```

<a id="sym-1153177"></a>

## uba::DirectoryTable::GetAttributes

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 502 · function

```
u32 uba::DirectoryTable::GetAttributes(DirTableOffset tableOffset)
```

AST · строки 502–518

```
504 Если (IsDirectoryEntry(tableOffset))
506   Объявляет — BinaryReader reader(GetReader(tableOffset.internal & ~DirectoryEntryFlag));
507   Объявляет — u64 prevTableOffset = reader.Read7BitEncoded();
508   Цикл с условием — while (prevTableOffset != InvalidTableOffset)
510     Вызывает reader.SetPosition(prevTableOffset)
511     Записывает в prevTableOffset значение reader.Read7BitEncoded()
513   Возвращает reader.ReadFileAttributes()
515 Объявляет — BinaryReader reader(GetReader(tableOffset.internal));
516 Вызывает reader.SkipString()
517 Возвращает reader.ReadFileAttributes()
```

<a id="sym-1153178"></a>

## uba::DirectoryTable::GetEntryInformation

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 520 · function

```
u32 uba::DirectoryTable::GetEntryInformation(EntryInformation & outInfo,DirTableOffset tableOffset,tchar * outFileName,u32 fileNameCapacity)
```

AST · строки 520–572

```
522 Если (IsDirectoryEntry(tableOffset))
524   Объявляет — BinaryReader reader(GetReader(tableOffset.internal & ~DirectoryEntryFlag));
525   Объявляет — u64 prevTableOffset = reader.Read7BitEncoded();
526   Цикл с условием — while (prevTableOffset != InvalidTableOffset)
528     Вызывает reader.SetPosition(prevTableOffset)
529     Записывает в prevTableOffset значение reader.Read7BitEncoded()
531   Записывает в outInfo.attributes значение reader.ReadFileAttributes()
532   Если (outInfo.attributes)
534     Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
535       Вызывает UBA_ASSERT(!IsSymlink(outInfo.attributes))
538     Записывает в outInfo.volumeSerial значение reader.ReadVolumeSerial()
539     Записывает в outInfo.fileIndex значение reader.ReadFileIndex()
541   Записывает в outInfo.size значение 0
542   Записывает в outInfo.lastWrite значение 0
543   Вызывает UBA_ASSERT(!outFileName)
544   Возвращает ~u32(0)
547 Объявляет — BinaryReader reader(GetReader(tableOffset.internal));
548 Если (outFileName)
549   Вызывает reader.ReadString(outFileName, fileNameCapacity)
550 Иначе
551   Вызывает reader.SkipString()
552 Записывает в outInfo.attributes значение reader.ReadFileAttributes()
553 Записывает в outInfo.volumeSerial значение reader.ReadVolumeSerial()
554 Записывает в outInfo.fileIndex значение reader.ReadFileIndex()
556 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
557   Если (IsSymlink(outInfo.attributes))
558     Вызывает reader.SkipString()
561 Если (IsDirectory(outInfo.attributes))
563   Записывает в outInfo.size значение 0
564   Записывает в outInfo.lastWrite значение 0
566 Иначе
568   Записывает в outInfo.lastWrite значение reader.ReadFileTime()
569   Записывает в outInfo.size значение reader.ReadFileSize()
571 Возвращает u32(reader.GetPosition())
```

<a id="sym-1153179"></a>

## uba::DirectoryTable::GetEntrySymlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 574 · function

```
bool uba::DirectoryTable::GetEntrySymlink(StringBufferBase & out,DirTableOffset tableOffset)
```

AST · строки 574–591

```
576 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
577   Если (IsDirectoryEntry(tableOffset))
578     Возвращает false
579   Объявляет — BinaryReader reader(GetReader(tableOffset.internal));
580   Вызывает reader.SkipString()
581   Объявляет — u32 attributes = reader.ReadFileAttributes();
582   Если (!IsSymlink(attributes))
583     Возвращает false
584   Вызывает reader.ReadVolumeSerial()
585   Вызывает reader.ReadFileIndex()
586   Вызывает reader.ReadString(out)
587   Возвращает true
588   Ветка препроцессора — #else
589     Возвращает false
```

<a id="sym-1153180"></a>

## uba::DirectoryTable::GetFinalPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 593 · function

```
void uba::DirectoryTable::GetFinalPath(StringBufferBase & out,const tchar * path)
```

AST · строки 593–661

```
595 Вызывает UBA_ASSERT(IsAbsolutePath(path))
597 Объявляет — Directory* directory = nullptr;
598 Объявляет — const tchar* prevSlash = TStrchr(path+3, PathSeparator);
599 Если (!prevSlash)
602   Вызывает out.Append(path)
603   Завершает вызов без значения
605 Вызывает out.Append(path, u64(prevSlash - path))
606 Объявляет — const tchar* end = path + TStrlen(path);
608 Объявляет — StringBuffer<> forHash;
609 Вызывает forHash.Append(path, u64(prevSlash - path))
610 Если (CaseInsensitiveFs)
611   Вызывает forHash.MakeLower()
613 Объявляет — StringKeyHasher hasher;
614 Вызывает hasher.Update(forHash.data, forHash.count)
616 Вызывает SCOPED_READ_LOCK(m_lookupLock, lock)
617 Цикл с условием — while (true)
619   Объявляет — const tchar* slash = TStrchr(prevSlash + 1, PathSeparator);
620   Если (!slash)
621     Записывает в slash значение end
623   Вызывает forHash.Clear().Append(prevSlash, u64(slash - prevSlash))
624   Если (CaseInsensitiveFs)
625     Вызывает forHash.MakeLower()
626   Вызывает hasher.Update(forHash.data, forHash.count)
627   Объявляет — StringKey fileNameKey = ToStringKey(hasher);
629   Если (directory)
631     Вызывает SCOPED_READ_LOCK(directory->lock, lock2)
632     Объявляет — auto fileIt = directory->files.find(fileNameKey);
633     Если (fileIt != directory->files.end())
635       Вызывает UBA_ASSERT(IsValidEntry(fileIt->second))
636       Объявляет — BinaryReader reader(GetReader(fileIt->second.internal));
637       Объявляет — StringBuffer<> fileName;
638       Вызывает reader.ReadString(fileName)
639       Вызывает out.Append(PathSeparator).Append(fileName)
641     Иначе
642       Вызывает out.Append(prevSlash, u64(slash - prevSlash))
644   Иначе
645     Вызывает out.Append(prevSlash, u64(slash - prevSlash))
647   Если (slash == end)
648     Завершает вызов без значения
650   Записывает в prevSlash значение slash
652   Объявляет — auto findIt = m_lookup.find(fileNameKey);
653   Если (findIt == m_lookup.end())
655     Записывает в directory значение nullptr
656     Переходит к следующей итерации — continue;
658   Записывает в directory значение &findIt->second
659   Вызывает PopulateDirectory(hasher, *directory)
```

<a id="sym-1153181"></a>

## uba::DirectoryTable::GetRealPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 663 · function

```
bool uba::DirectoryTable::GetRealPath(StringBufferBase & out,const tchar * path,u32 maxLinkDepth)
```

AST · строки 663–825

```
665 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
666   Вызывает UBA_ASSERT(IsAbsolutePath(path))
670   Объявляет — StringBuffer<MaxPath> work;
671   Вызывает work.Append(path)
673   Операция — restart: if (maxLinkDepth-- == 0) return false;
678   Вызывает out.Clear()
680   Объявляет — const tchar* end = work.data + work.count;
681   Объявляет — const tchar* p = work.data;
683   Объявляет — StringBuffer<> forHash;
684   Объявляет — StringKeyHasher hasher;
695   Объявляет — Directory* parent = nullptr;
696   Если (IsWindows)
698     Вызывает out.Append(p, 3)
699     Вызывает forHash.Append(p, 3)
700     Если (CaseInsensitiveFs)
701       Вызывает forHash.MakeLower()
702     Вызывает hasher.Update(forHash.data, forHash.count)
703     Обновляет p операцией += с 3
705   Иначе
707     Если (*p == '/')
708       Операция — ++p
711   Вызывает SCOPED_READ_LOCK(m_lookupLock, lock)
717   Объявляет — StringKey rootKey = ToStringKey(hasher);
718   Объявляет — auto findIt = m_lookup.find(rootKey);
719   Если (findIt != m_lookup.end())
721     Записывает в parent значение &findIt->second
722     Вызывает PopulateDirectory(hasher, *parent)
726   Цикл с условием — while (p < end)
728     Объявляет — const tchar* slash = TStrchr(p, PathSeparator);
729     Если (!slash)
730       Записывает в slash значение end
734     Вызывает forHash.Clear().Append(PathSeparator).Append(p, u64(slash - p))
735     Если (CaseInsensitiveFs)
736       Вызывает forHash.MakeLower()
737     Вызывает hasher.Update(forHash.data, forHash.count)
738     Объявляет — StringKey fileNameKey = ToStringKey(hasher);
740     Объявляет — bool emitted = false;
742     Если (parent)
744       Вызывает SCOPED_READ_LOCK(parent->lock, lock2)
745       Объявляет — auto fileIt = parent->files.find(fileNameKey);
746       Если (fileIt != parent->files.end())
748         Вызывает UBA_ASSERT(IsValidEntry(fileIt->second))
749         Объявляет — BinaryReader reader(GetReader(fileIt->second.internal));
750         Объявляет — StringBuffer<> fileName;
751         Вызывает reader.ReadString(fileName)
752         Объявляет — u32 attributes = reader.ReadFileAttributes();
754         Если (IsSymlink(attributes))
756           Вызывает reader.ReadVolumeSerial()
757           Вызывает reader.ReadFileIndex()
758           Объявляет — StringBuffer<> linkTarget;
759           Вызывает reader.ReadString(linkTarget)
766           Объявляет — StringBuffer<MaxPath> next;
767           Если (IsAbsolutePath(linkTarget.data))
768             Вызывает next.Append(linkTarget)
769           Иначе
771             Вызывает next.Append(out)
772             Вызывает next.Append(PathSeparator).Append(linkTarget)
774           Если (slash != end)
775             Вызывает next.Append(slash)
783           Объявляет — StringBuffer<MaxPath> fixed;
784           Вызывает FixPath(fixed, ToView(next), StringView())
785           Вызывает work.Clear()
786           Вызывает work.Append(fixed)
791           Переходит к метке — goto restart;
793         Вызывает out.Append(PathSeparator).Append(fileName)
794         Записывает в emitted значение true
798     Если (!emitted)
799       Вызывает out.Append(PathSeparator).Append(p, u64(slash - p))
801     Если (slash == end)
802       Возвращает true
804     Записывает в p значение slash + 1
809     Объявляет — auto findIt = m_lookup.find(fileNameKey);
810     Если (findIt != m_lookup.end())
812       Записывает в parent значение &findIt->second
813       Вызывает PopulateDirectory(hasher, *parent)
815     Иначе
817       Записывает в parent значение nullptr
820   Возвращает true
821   Ветка препроцессора — #else
822     Возвращает false
```

<a id="sym-1153182"></a>

## uba::DirectoryTable::GetLatestOffset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 827 · function

```
bool uba::DirectoryTable::GetLatestOffset(DirTableOffset & out,const Directory & dir)
```

AST · строки 827–840

```
829 Если (dir.latestOverlayOffset != InvalidTableOffset)
831   Записывает в out.internal значение dir.latestOverlayOffset | DirectoryEntryFlag | OverlayTableFlag
832   Возвращает true
834 Если (dir.latestOffset != InvalidTableOffset)
836   Записывает в out.internal значение dir.latestOffset | DirectoryEntryFlag
837   Возвращает true
839 Возвращает false
```

<a id="sym-1153183"></a>

## uba::DirectoryTable::ContainsFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 842 · function

```
bool uba::DirectoryTable::ContainsFile(const StringKeyHasher & hasher,Directory & dir,StringKey fileNameKey)
```

AST · строки 842–852

```
844 Вызывает SCOPED_WRITE_LOCK(dir.lock, lock)
845 Вызывает PopulateDirectoryNoLock(hasher, dir)
846 Объявляет — auto findIt = dir.files.find(fileNameKey);
847 Если (findIt == dir.files.end())
848   Возвращает false
849 Объявляет — EntryInformation info;
850 Вызывает GetEntryInformation(info, findIt->second)
851 Возвращает info.attributes != 0
```

<a id="sym-1153184"></a>

## uba::DirectoryTable::TraverseOriginalFilesNoPopulate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 855 · function

```
void uba::DirectoryTable::TraverseOriginalFilesNoPopulate(DirTableOffset tableOffset,const Func & func)
```

AST · строки 855–898

```
857 Вызывает UBA_ASSERT(IsDirectoryEntry(tableOffset))
858 Обновляет tableOffset.internal операцией &= с ~DirectoryEntryFlag
861 Объявляет — BinaryReader reader(m_memory, tableOffset.internal, m_memorySize);
862 Цикл с условием — while (true)
864   Объявляет — u32 prevTableOffset = u32(reader.Read7BitEncoded());
865   Если (!prevTableOffset)
866     Выходит из ближайшего цикла или switch — break;
867   Вызывает reader.SetPosition(prevTableOffset)
870 Объявляет — u32 dirAttr = reader.ReadFileAttributes();
871 Если (!dirAttr)
872   Завершает вызов без значения
873 Вызывает reader.ReadVolumeSerial()
874 Вызывает reader.ReadFileIndex()
875 Объявляет — u64 itemCount = reader.Read7BitEncoded();
876 Цикл с условием — while (itemCount--)
878   Объявляет — StringBuffer<> fileName;
879   Вызывает reader.ReadString(fileName)
880   Если (CaseInsensitiveFs)
881     Вызывает fileName.MakeLower()
882   Объявляет — u32 attr = reader.ReadFileAttributes();
883   Объявляет — bool isDir = IsDirectory(attr);
884   Вызывает func(fileName, isDir)
885   Вызывает reader.ReadVolumeSerial()
886   Вызывает reader.ReadFileIndex()
888   Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
889     Если (IsSymlink(attr))
890       Вызывает reader.SkipString()
893   Если (isDir)
894     Переходит к следующей итерации — continue;
895   Вызывает reader.ReadFileTime()
896   Вызывает reader.ReadFileSize()
```

<a id="sym-1153185"></a>

## uba::DirectoryTable::TraverseFilesRecursiveNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 901 · function

```
void uba::DirectoryTable::TraverseFilesRecursiveNoLock(StringView path,const Func & func)
```

AST · строки 901–922

```
903 Объявляет — auto findIt = m_lookup.find(ToStringKey(path));
904 Если (findIt == m_lookup.end())
905   Завершает вызов без значения
906 Объявляет — StringKeyHasher hasher;
907 Вызывает hasher.Update(path.data, path.count)
908 Вызывает PopulateDirectory(hasher, findIt->second)
909 Перебор — for (auto& fileKv : findIt->second.files)
911   Объявляет — DirectoryTable::EntryInformation info;
912   Объявляет — StringBuffer<> fileName(path);
913   Вызывает fileName.Append(PathSeparator)
914   Объявляет — DirTableOffset fileOffset = fileKv.second;
915   Вызывает GetEntryInformation(info, fileOffset, fileName.data + fileName.count, fileName.capacity - fileName.count)
916   Записывает в fileName.count значение TStrlen(fileName.data)
917   Если (CaseInsensitiveFs)
918     Вызывает fileName.MakeLower()
919   Вызывает func(info, fileName, fileOffset)
920   Вызывает TraverseFilesRecursiveNoLock(fileName, func)
```

<a id="sym-1153186"></a>

## uba::DirectoryTable::TraverseAllFilesNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 925 · function

```
void uba::DirectoryTable::TraverseAllFilesNoLock(const Func & func)
```

AST · строки 925–937

```
927 Ветка препроцессора — #if PLATFORM_WINDOWS
928   Цикл — for (tchar l='a';l!='z'; ++l)
930     Объявляет — StringBuffer<4> drive;
931     Вызывает drive.Append(l).Append(':')
932     Вызывает TraverseFilesRecursiveNoLock(drive, func)
934   Ветка препроцессора — #else
935     Вызывает TraverseFilesRecursiveNoLock(TCV("/"), func)
```

<a id="sym-1153187"></a>

## uba::DirectoryTable::DirectoryTable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaDirectoryTable.h, строка 939 · function

```
uba::DirectoryTable::DirectoryTable(MemoryBlock & block)
```

AST · строки 939–943

```
940 Инициализирует — : m_memoryBlock(block) , m_lookup(block, block)
942 Пустое тело функции.
```

<a id="sym-1153188"></a>

## uba::Event::Event

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 27 · prototype

```
uba::Event::Event()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153189"></a>

## uba::Event::Event

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 28 · prototype

```
uba::Event::Event(EventResetType resetType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153190"></a>

## uba::Event::~Event

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 29 · prototype

```
uba::Event::~Event()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153191"></a>

## uba::Event::Create

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 30 · prototype

```
bool uba::Event::Create(EventResetType resetType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153192"></a>

## uba::Event::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 31 · prototype

```
void uba::Event::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153193"></a>

## uba::Event::Set

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 32 · prototype

```
void uba::Event::Set()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153194"></a>

## uba::Event::Reset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 33 · prototype

```
void uba::Event::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153195"></a>

## uba::Event::IsCreated

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 34 · prototype

```
bool uba::Event::IsCreated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153196"></a>

## uba::Event::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 35 · prototype

```
bool uba::Event::IsSet(u32 timeOutMs=~0u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153197"></a>

## uba::Event::GetHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 36 · prototype

```
void * uba::Event::GetHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153198"></a>

## uba::Event::IsNative

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 37 · prototype

```
bool uba::Event::IsNative()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153199"></a>

## uba::Event::ClearCache

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 38 · prototype

```
void uba::Event::ClearCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153200"></a>

## uba::Event::Event

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 41 · prototype

```
uba::Event::Event(const Event &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153201"></a>

## uba::Event::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 42 · prototype

```
void uba::Event::operator =(const Event &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153202"></a>

## uba::SharedEvent::SharedEvent

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 50 · prototype

```
uba::SharedEvent::SharedEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153203"></a>

## uba::SharedEvent::~SharedEvent

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 51 · prototype

```
uba::SharedEvent::~SharedEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153204"></a>

## uba::SharedEvent::Create

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 52 · prototype

```
bool uba::SharedEvent::Create(EventResetType resetType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153205"></a>

## uba::SharedEvent::Create

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 53 · prototype

```
bool uba::SharedEvent::Create(StringView name,bool isOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153206"></a>

## uba::SharedEvent::Destroy

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 54 · prototype

```
void uba::SharedEvent::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153207"></a>

## uba::SharedEvent::Set

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 55 · prototype

```
void uba::SharedEvent::Set()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153208"></a>

## uba::SharedEvent::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 56 · prototype

```
bool uba::SharedEvent::IsSet(u32 timeOutMs=~0u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153209"></a>

## uba::SharedEvent::ToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 57 · prototype

```
void uba::SharedEvent::ToString(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153210"></a>

## uba::SharedEvent::GetHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 58 · prototype

```
void * uba::SharedEvent::GetHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153211"></a>

## uba::SharedEvent::IsSemaphore

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 60 · prototype

```
bool uba::SharedEvent::IsSemaphore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153212"></a>

## uba::SharedEvent::SharedEvent

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 68 · prototype

```
uba::SharedEvent::SharedEvent(const SharedEvent &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153213"></a>

## uba::SharedEvent::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEvent.h, строка 69 · prototype

```
void uba::SharedEvent::operator =(const SharedEvent &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153214"></a>

## uba::EventWaitOnAddress::EventWaitOnAddress

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEventWaitOnAddress.inl, строка 16 · prototype

```
uba::EventWaitOnAddress::EventWaitOnAddress()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153215"></a>

## uba::EventWaitOnAddress::EventWaitOnAddress

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEventWaitOnAddress.inl, строка 17 · function

```
uba::EventWaitOnAddress::EventWaitOnAddress(EventResetType rt)
```

Передаёт управление Create с аргументами rt. Сам вызов записан как отдельная инструкция.

AST · строки 17–17

```
17 Вызывает Create(rt)
```

<a id="sym-1153216"></a>

## uba::EventWaitOnAddress::Create

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEventWaitOnAddress.inl, строка 19 · function

```
bool uba::EventWaitOnAddress::Create(EventResetType rt)
```

AST · строки 19–25

```
21 Операция — static_assert(sizeof(Atomic<u32>) == 4);
22 Записывает в m_resetType значение rt
23 Вызывает m_state.store(0, std::memory_order_relaxed)
24 Возвращает true
```

<a id="sym-1153217"></a>

## uba::EventWaitOnAddress::Set

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEventWaitOnAddress.inl, строка 27 · function

```
void uba::EventWaitOnAddress::Set()
```

AST · строки 27–34

```
29 Вызывает m_state.store(1, std::memory_order_release)
30 Если (m_resetType == EventResetType_Manual)
31   Вызывает WakeByAddressAll((void*)&m_state)
32 Иначе
33   Вызывает WakeByAddressSingle((void*)&m_state)
```

<a id="sym-1153218"></a>

## uba::EventWaitOnAddress::Reset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEventWaitOnAddress.inl, строка 36 · function

```
void uba::EventWaitOnAddress::Reset()
```

Передаёт управление m_state.store с аргументами 0, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает m_state.store(0, std::memory_order_release)
```

<a id="sym-1153219"></a>

## uba::EventWaitOnAddress::IsSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaEventWaitOnAddress.inl, строка 41 · function

```
bool uba::EventWaitOnAddress::IsSet(u32 timeoutMs=~0u)
```

AST · строки 41–97

```
43 Если (m_resetType == EventResetType_Manual)
45   Если (m_state.load(std::memory_order_acquire) == 1)
46     Возвращает true
48   Объявляет — u64 start = GetTime();
49   Цикл с условием — while (true)
51     Объявляет — u32 expected = 0;
52     Если (!WaitOnAddress((void*)&m_state, &expected, sizeof(expected), timeoutMs))
53       Если (GetLastError() == ERROR_TIMEOUT)
54         Возвращает false
56     Если (m_state.load(std::memory_order_acquire) == 1)
57       Возвращает true
59     Если (timeoutMs == ~0u)
60       Переходит к следующей итерации — continue;
61     Объявляет — u64 now = GetTime();
62     Объявляет — u32 timePassedMs = u32(TimeToMs(now - start));
63     Если (timePassedMs >= timeoutMs)
64       Возвращает false
65     Записывает в start значение now
66     Обновляет timeoutMs операцией -= с timePassedMs
69 Иначе
71   Объявляет — u32 expected = 1;
72   Если (m_state.compare_exchange_strong(expected, 0, std::memory_order_acquire, std::memory_order_relaxed))
73     Возвращает true
75   Объявляет — u64 start = GetTime();
76   Цикл с условием — while (true)
78     Записывает в expected значение 0
79     Если (!WaitOnAddress((void*)&m_state, &expected, sizeof(expected), timeoutMs))
80       Если (GetLastError() == ERROR_TIMEOUT)
81         Возвращает false
83     Записывает в expected значение 1
84     Если (m_state.compare_exchange_strong(expected, 0, std::memory_order_acquire, std::memory_order_relaxed))
85       Возвращает true
87     Если (timeoutMs == ~0u)
88       Переходит к следующей итерации — continue;
89     Объявляет — u64 now = GetTime();
90     Объявляет — u32 timePassedMs = u32(TimeToMs(now - start));
91     Если (timePassedMs >= timeoutMs)
92       Возвращает false
93     Записывает в start значение now
94     Обновляет timeoutMs операцией -= с timePassedMs
```

<a id="sym-1153220"></a>

## uba::AsHANDLE

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileHandle.h, строка 20 · function

```
HANDLE uba::AsHANDLE(FileHandle fh)
```

AST · строки 20–20

```
20 Возвращает (HANDLE)(fh == InvalidFileHandle ? InvalidFileHandle : (fh & FileHandleFlagMask))
```

<a id="sym-1153221"></a>

## uba::AsFileDescriptor

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileHandle.h, строка 22 · function

```
int uba::AsFileDescriptor(FileHandle fh)
```

AST · строки 22–22

```
22 Возвращает fh == InvalidFileHandle ? (int)fh : (int)(fh & FileHandleFlagMask)
```

<a id="sym-1153222"></a>

## uba::FileMapping_Create

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 42 · prototype

```
FileMappingHandle uba::FileMapping_Create(Logger & logger,u32 flProtect,u64 maxSize,const fmchar * name,const fmchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153223"></a>

## uba::FileMapping_CreateFromFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 43 · prototype

```
FileMappingHandle uba::FileMapping_CreateFromFile(Logger & logger,FileHandle file,u32 flProtect,u64 maxSize,const fmchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153224"></a>

## uba::FileMapping_Map

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 44 · prototype

```
u8 * uba::FileMapping_Map(Logger & logger,FileMappingHandle fileMappingObject,u32 dwDesiredAccess,u64 offset,u64 dwNumberOfBytesToMap,bool allowDiscard=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153225"></a>

## uba::FileMapping_Commit

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 45 · prototype

```
bool uba::FileMapping_Commit(Logger & logger,void * address,u64 size,bool allowDiscard=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153226"></a>

## uba::FileMapping_Unmap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 46 · prototype

```
bool uba::FileMapping_Unmap(Logger & logger,const void * lpBaseAddress,u64 bytesToUnmap,const fmchar * hint,bool allowDiscard=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153227"></a>

## uba::FileMapping_Close

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 47 · prototype

```
bool uba::FileMapping_Close(Logger & logger,FileMappingHandle h,const fmchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153228"></a>

## uba::FileMapping_ReservePlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 48 · prototype

```
void * uba::FileMapping_ReservePlaceholder(void * baseAddress,u64 capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153229"></a>

## uba::FileMapping_MapPlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 49 · prototype

```
void * uba::FileMapping_MapPlaceholder(FileMappingHandle handle,MemoryMapType mapType,void * targetAddress,u64 targetOffset,u64 targetCapacity,u64 handleOffset,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153230"></a>

## uba::FileMapping_UnmapPlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 50 · prototype

```
bool uba::FileMapping_UnmapPlaceholder(void * memory,u64 capacity,u64 mappedSize,u64 * subMappings,u64 subMappingsCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153231"></a>

## uba::FileMapping_CopyMem

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 51 · prototype

```
void uba::FileMapping_CopyMem(void * dest,const void * source,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153232"></a>

## uba::FileMapping_DuplicateFromHost

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 53 · prototype

```
FileMappingHandle uba::FileMapping_DuplicateFromHost(FileMappingHandle handle,const char * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153233"></a>

## uba::FileMapping_MapFromHost

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 54 · prototype

```
u8 * uba::FileMapping_MapFromHost(FileMappingHandle handle,u64 size,u64 offset,bool writable,const char * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153234"></a>

## uba::FileMapping_MapFromHost2

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 55 · prototype

```
u8 * uba::FileMapping_MapFromHost2(FileMappingHandle handle,u64 size,u64 offset,MemoryMapType mapType,void * targetAddress,const char * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153235"></a>

## uba::FileMapping_ResolveBacking

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 58 · prototype

```
bool uba::FileMapping_ResolveBacking(Logger & logger,const fmchar * preferredDir,u64 shmFloorBytes,char * outEnv=nullptr,int outEnvCap=0)
```

Комментарий исходника

```
Pick memfd/shm/disk backing once before any mapping is created (Linux). outEnv gets the env var to inject into children.
```

<a id="sym-1153236"></a>

## uba::FileMapping_GetWineBackend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.h, строка 92 · prototype

```
bool uba::FileMapping_GetWineBackend(FileMappingBackend & out,Logger & logger,HMODULE wineDll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153237"></a>

## InternalCreateFileMappingW

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 24 · function

```
HANDLE InternalCreateFileMappingW(Logger & logger,HANDLE hFile,DWORD flProtect,DWORD dwMaximumSizeHigh,DWORD dwMaximumSizeLow,LPCWSTR lpName,const tchar * hint)
```

AST с фрагментами · строки 24–48

```
26 Объявляет — HANDLE res;
27 Если (flProtect == PAGE_READWRITE)
30   Объявляет — Timer timer;
31   Объявляет — BottleneckScope bs(g_createFileHandleBottleneck, timer);
32   Записывает в res значение ::CreateFileMappingW(hFile, NULL, flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName)
34 Иначе
35   Записывает в res значение ::CreateFileMappingW(hFile, NULL, flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName)
37 Ветка препроцессора — #if UBA_DEBUG_FILE_MAPPING
38   Если (res)
40     Вызывает SCOPED_FUTEX(g_fileMappingsLock, lock)
41     Фрагмент с неоднозначным синтаксисом — UBA_FOR_ASSERT(auto insres =) g_fileMappings.try_emplace(res, hint); UBA_ASSERT(insres.second)
42     Операция — ;
47 Возвращает res
```

<a id="sym-1153238"></a>

## InternalDiscard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 49 · function

```
void InternalDiscard(Logger & logger,u8 * mem,u64 size,const tchar * from,const tchar * hint)
```

AST · строки 49–64

```
51 Ветка препроцессора — #if PLATFORM_WINDOWS
52   Объявляет — u64 stepSize = 16ull*1024*1024*1024;
53   Объявляет — u64 left = size;
54   Цикл с условием — while (left)
56     Объявляет — u64 toDiscard = Min(left, stepSize);
57     Объявляет — DWORD res = DiscardVirtualMemory(mem, AlignUp(toDiscard, 4*1024));
58     Если (res != ERROR_SUCCESS)
59       Вызывает logger.Warning(TC("%s - Failed to discard memory (%s) (%u)"), from, hint, res)
60     Обновляет mem операцией += с toDiscard
61     Обновляет left операцией -= с toDiscard
```

<a id="sym-1153239"></a>

## UbaSyscallIsErr

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 128 · function

```
bool UbaSyscallIsErr(long r)
```

AST · строки 128–128

```
128 Возвращает (unsigned long)r > (unsigned long)-4096L
```

<a id="sym-1153240"></a>

## FmBackingDir

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 131 · function

```
const char * FmBackingDir()
```

AST · строки 131–140

```
133 Ветка препроцессора — #if UBA_STUB_BUILD
134   Объявляет — extern const char* g_ubaFileMappingDir;
135   Возвращает (g_ubaFileMappingDir && *g_ubaFileMappingDir) ? g_ubaFileMappingDir : nullptr
136   Ветка препроцессора — #else
137     Объявляет — const char* d = getenv("UBA_FILE_MAPPING_DIR");
138     Возвращает (d && *d) ? d : nullptr
```

<a id="sym-1153241"></a>

## FmUseMemfd

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 143 · function

```
bool FmUseMemfd()
```

AST · строки 143–152

```
145 Ветка препроцессора — #if UBA_STUB_BUILD
146   Объявляет — extern bool g_ubaUseMemfd;
147   Возвращает g_ubaUseMemfd
148   Ветка препроцессора — #else
149     Объявляет — const char* m = getenv("UBA_FILE_MAPPING_MEMFD");
150     Возвращает m && *m == '1'
```

<a id="sym-1153242"></a>

## FmRawFork

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 154 · function

```
long FmRawFork()
```

AST · строки 154–161

```
156 Ветка препроцессора — #if defined(__x86_64__)
157   Возвращает RawSyscallDirect(UBA_NR_FORK, 0, 0, 0).r1
158   Ветка препроцессора — #else
159     Возвращает RawSyscallDirect(UBA_NR_CLONE, 17 /*SIGCHLD*/, 0, 0, 0, 0).r1
```

<a id="sym-1153243"></a>

## FmMemfdProbe

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 164 · function

```
bool FmMemfdProbe(char * outWhy,int whyCap)
```

AST · строки 164–192

```
167 Если (const char* m = getenv("UBA_FILE_MAPPING_MEMFD"); m && *m == '0')
167   Вызывает snprintf(outWhy, whyCap, "not allowed by config")
167   Возвращает false
169 Вызывает RawSyscallDirect(UBA_NR_PRCTL, 0x59616d61 /*PR_SET_PTRACER*/, -1L /*PR_SET_PTRACER_ANY*/, 0, 0, 0)
170 Объявляет — long probeFd = RawSyscallDirect(UBA_NR_MEMFD_CREATE, (long)"ubaprobe", UBA_MFD_CLOEXEC, 0).r1;
171 Если (UbaSyscallIsErr(probeFd))
171   Вызывает snprintf(outWhy, whyCap, "memfd_create errno=%ld", -probeFd)
171   Возвращает false
172 Объявляет — long myPid = RawSyscallDirect(UBA_NR_GETPID, 0, 0, 0).r1;
173 Объявляет — long child = FmRawFork();
174 Если (child == 0)
176   Объявляет — long pidfd = RawSyscallDirect(UBA_NR_PIDFD_OPEN, myPid, 0, 0).r1;
177   Если (UbaSyscallIsErr(pidfd))
177     Вызывает RawSyscallDirect(UBA_NR_EXIT_GROUP, 50 + (-pidfd & 0x3f), 0, 0)
178   Объявляет — long got = RawSyscallDirect(UBA_NR_PIDFD_GETFD, pidfd, probeFd, 0).r1;
179   Вызывает RawSyscallDirect(UBA_NR_EXIT_GROUP, UbaSyscallIsErr(got) ? 128 + (-got & 0x7f) : 0, 0, 0)
180   Вызывает __builtin_unreachable()
182 Если (child < 0)
182   Вызывает RawSyscallDirect(UBA_NR_CLOSE, probeFd, 0, 0)
182   Вызывает snprintf(outWhy, whyCap, "fork errno=%ld", -child)
182   Возвращает false
183 Объявляет — long status = 0;
184 Объявляет — long w = RawSyscallDirect(UBA_NR_WAIT4, child, (long)&status, 0, 0).r1;
185 Вызывает RawSyscallDirect(UBA_NR_CLOSE, probeFd, 0, 0)
186 Если (UbaSyscallIsErr(w))
186   Вызывает snprintf(outWhy, whyCap, "wait4 errno=%ld", -w)
186   Возвращает false
187 Если ((status & 0x7f) != 0)
187   Вызывает snprintf(outWhy, whyCap, "killed sig %ld", status & 0x7f)
187   Возвращает false
188 Объявляет — int code = (int)((status >> 8) & 0xff);
189 Если (code >= 128)
189   Вызывает snprintf(outWhy, whyCap, "pidfd_getfd errno=%d", code - 128)
189   Возвращает false
190 Если (code >= 50)
190   Вызывает snprintf(outWhy, whyCap, "pidfd_open errno=%d", code - 50)
190   Возвращает false
191 Возвращает true
```

<a id="sym-1153244"></a>

## FmBuildShmPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 195 · function

```
bool FmBuildShmPath(const char * name,char * out,int outSize)
```

AST · строки 195–205

```
197 Объявляет — const char* prefix = FmBackingDir();
198 Объявляет — bool disk = prefix != nullptr;
199 Если (!disk)
199   Записывает в prefix значение "/dev/shm"
200 Объявляет — int i = 0;
201 Цикл — for (; prefix[i] && i < outSize - 1; ++i)
201   Записывает в out[i] значение prefix[i]
202 Цикл с условием — while (*name && i < outSize - 1)
202   Записывает в out[i++] значение *name++
203 Записывает в out[i] значение 0
204 Возвращает disk
```

<a id="sym-1153245"></a>

## FmShmOpen

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 206 · function

```
int FmShmOpen(const char * name,int flags,int mode)
```

AST · строки 206–213

```
208 Объявляет — char path[512];
209 Вызывает FmBuildShmPath(name, path, sizeof(path))
210 Объявляет — auto r = RawSyscallDirect(UBA_NR_OPENAT, UBA_AT_FDCWD, (long)path, flags | UBA_O_CLOEXEC, mode);
211 Если (UbaSyscallIsErr(r.r1))
211   Вызывает SetLastError((int)-r.r1)
211   Возвращает -1
212 Возвращает (int)r.r1
```

<a id="sym-1153246"></a>

## FmShmUnlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 214 · function

```
int FmShmUnlink(const char * name)
```

AST · строки 214–221

```
216 Объявляет — char path[512];
217 Вызывает FmBuildShmPath(name, path, sizeof(path))
218 Объявляет — auto r = RawSyscallDirect(UBA_NR_UNLINKAT, UBA_AT_FDCWD, (long)path, 0);
219 Если (UbaSyscallIsErr(r.r1))
219   Вызывает SetLastError((int)-r.r1)
219   Возвращает -1
220 Возвращает 0
```

<a id="sym-1153247"></a>

## FmFcntl

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 222 · function

```
int FmFcntl(int fd,int cmd,int arg)
```

AST · строки 222–227

```
224 Объявляет — auto r = RawSyscallDirect(UBA_NR_FCNTL, fd, cmd, arg);
225 Если (UbaSyscallIsErr(r.r1))
225   Вызывает SetLastError((int)-r.r1)
225   Возвращает -1
226 Возвращает (int)r.r1
```

<a id="sym-1153248"></a>

## FmClose

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 228 · function

```
int FmClose(int fd)
```

AST · строки 228–233

```
230 Объявляет — auto r = RawSyscallDirect(UBA_NR_CLOSE, fd, 0, 0);
231 Если (UbaSyscallIsErr(r.r1))
231   Вызывает SetLastError((int)-r.r1)
231   Возвращает -1
232 Возвращает 0
```

<a id="sym-1153249"></a>

## FmMmap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 234 · function

```
void * FmMmap(void * addr,u64 size,int prot,int flags,int fd,u64 offset)
```

AST · строки 234–239

```
236 Объявляет — auto r = RawSyscallDirect(UBA_NR_MMAP, (long)addr, (long)size, prot, flags, fd, (long)offset);
237 Если (UbaSyscallIsErr(r.r1))
237   Вызывает SetLastError((int)-r.r1)
237   Возвращает (void*)-1L
238 Возвращает (void*)r.r1
```

<a id="sym-1153250"></a>

## FmMunmap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 240 · function

```
int FmMunmap(void * addr,u64 size)
```

AST · строки 240–245

```
242 Объявляет — auto r = RawSyscallDirect(UBA_NR_MUNMAP, (long)addr, (long)size, 0);
243 Если (UbaSyscallIsErr(r.r1))
243   Вызывает SetLastError((int)-r.r1)
243   Возвращает -1
244 Возвращает 0
```

<a id="sym-1153251"></a>

## FmShmOpen

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 247 · function

```
int FmShmOpen(const char * name,int flags,int mode)
```

Возвращает результат shm_open с аргументами name, flags, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает shm_open(name, flags, mode)
```

<a id="sym-1153252"></a>

## FmShmUnlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 248 · function

```
int FmShmUnlink(const char * name)
```

Возвращает результат shm_unlink с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает shm_unlink(name)
```

<a id="sym-1153253"></a>

## FmFcntl

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 249 · function

```
int FmFcntl(int fd,int cmd,int arg)
```

Возвращает результат fcntl с аргументами fd, cmd, arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает fcntl(fd, cmd, arg)
```

<a id="sym-1153254"></a>

## FmClose

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 250 · function

```
int FmClose(int fd)
```

Возвращает результат close с аргументами fd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает close(fd)
```

<a id="sym-1153255"></a>

## FmMmap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 251 · function

```
void * FmMmap(void * addr,u64 size,int prot,int flags,int fd,u64 offset)
```

AST · строки 251–251

```
251 Возвращает mmap(addr, size, prot, flags, fd, (off_t)offset)
```

<a id="sym-1153256"></a>

## FmMunmap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 252 · function

```
int FmMunmap(void * addr,u64 size)
```

Возвращает результат munmap с аргументами addr, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает munmap(addr, size)
```

<a id="sym-1153257"></a>

## AppendPrefixAndValue

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 257 · function

```
void AppendPrefixAndValue(char * out,const char * prefix,u64 value,bool addSeparatorAfterPrefix=false)
```

AST · строки 257–274

```
261 Цикл с условием — while (*prefix)
261   Записывает в *out++ значение *prefix++
262 Если (addSeparatorAfterPrefix)
263   Записывает в *out++ значение '/'
264 Объявляет — constexpr char hexChars[] = "0123456789abcdef";
265 Цикл — for (int i=0;i!=8;++i)
267   Записывает в *out++ значение hexChars[(value >> 4) & 0xf]
268   Записывает в *out++ значение hexChars[value & 0xf]
269   Записывает в value значение value >> 8
270   Если (!value)
271     Выходит из ближайшего цикла или switch — break;
273 Записывает в *out значение 0
```

<a id="sym-1153258"></a>

## GetMappingHandleName

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 275 · function

```
void GetMappingHandleName(char * out,u64 uid)
```

AST · строки 275–285

```
277 Ветка препроцессора — #if PLATFORM_MAC
278   Если (!IsRunningDarling())
280     Вызывает memcpy(out, "/tmp", 4)
281     Обновляет out операцией += с 4
284 Вызывает AppendPrefixAndValue(out, "/uba_", uid)
```

<a id="sym-1153259"></a>

## ParseMappingUid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 286 · function

```
u64 ParseMappingUid(const char * str)
```

AST · строки 286–298

```
288 Объявляет — u64 result = 0;
289 Объявляет — int shift = 0;
290 Цикл с условием — while (str[0] && str[1] && shift < 64)
292   Объявляет — auto hexVal = [](char c) -> u8 { return c >= 'a' ? c - 'a' + 10 : c - '0'; };
293   Обновляет result операцией |= с (u64)((hexVal(str[0]) << 4) | hexVal(str[1])) << shift
294   Обновляет shift операцией += с 8
295   Обновляет str операцией += с 2
297 Возвращает result
```

<a id="sym-1153260"></a>

## ParseMappingUid::__anon8e3d01450102

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 292 · function

```
u8 ParseMappingUid::__anon8e3d01450102(char c)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — []
292 Возвращает c >= 'a' ? c - 'a' + 10 : c - '0'
```

<a id="sym-1153261"></a>

## FmHostShmOpen

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 302 · function

```
int FmHostShmOpen(const char * leafName,int flags,int mode)
```

AST · строки 302–312

```
304 Объявляет — const char* dir = getenv("UBA_FILE_MAPPING_DIR");
305 Если (dir && *dir)
307   Объявляет — char p[512];
308   Вызывает snprintf(p, sizeof(p), "%s%s", dir, leafName)
309   Возвращает open(p, flags, mode)
311 Возвращает shm_open(leafName, flags, mode)
```

<a id="sym-1153262"></a>

## FmHostShmUnlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 313 · function

```
int FmHostShmUnlink(const char * leafName)
```

AST · строки 313–323

```
315 Объявляет — const char* dir = getenv("UBA_FILE_MAPPING_DIR");
316 Если (dir && *dir)
318   Объявляет — char p[512];
319   Вызывает snprintf(p, sizeof(p), "%s%s", dir, leafName)
320   Возвращает unlink(p)
322 Возвращает shm_unlink(leafName)
```

<a id="sym-1153263"></a>

## InitLockDir

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 336 · function

```
void InitLockDir()
```

AST · строки 336–360

```
338 Объявляет — auto isUsable = [](const char* p) { struct stat st; return ::stat(p, &st) == 0 && S_ISDIR(st.st_mode) && access(p, R_OK|W_OK|X_OK) == 0; };
344 Объявляет — const char* tmp = getenv("TMPDIR");
345 Если (!tmp || !*tmp)
346   Записывает в tmp значение "/tmp"
347 Если (isUsable(tmp))
349   Вызывает snprintf(g_lockDirBuf, sizeof(g_lockDirBuf), "%s/uba_shm_locks", tmp)
350   Записывает в g_lockDirShared значение true
351   Завершает вызов без значения
353 Объявляет — const char* xdg = getenv("XDG_RUNTIME_DIR");
354 Если (xdg && *xdg && isUsable(xdg))
356   Вызывает snprintf(g_lockDirBuf, sizeof(g_lockDirBuf), "%s/uba_shm_locks", xdg)
357   Завершает вызов без значения
359 Вызывает snprintf(g_lockDirBuf, sizeof(g_lockDirBuf), "uba_shm_locks")
```

<a id="sym-1153264"></a>

## InitLockDir::__anon8e3d01450202

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 339 · function

```
InitLockDir::__anon8e3d01450202(const char* p)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — []
340 Объявляет — struct stat st;
341 Возвращает ::stat(p, &st) == 0 && S_ISDIR(st.st_mode) && access(p, R_OK|W_OK|X_OK) == 0
```

<a id="sym-1153265"></a>

## GetLockDir

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 361 · function

```
const char * GetLockDir()
```

AST · строки 361–365

```
363 Вызывает pthread_once(&g_lockDirOnce, InitLockDir)
364 Возвращает g_lockDirBuf
```

<a id="sym-1153266"></a>

## GarbageCollectFileMappings

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 367 · function

```
bool GarbageCollectFileMappings(Logger & logger)
```

AST · строки 367–442

```
370 Объявляет — char filePath[512];
371 Вызывает strcpy(filePath, GetLockDir())
376 Объявляет — mode_t dirMode = g_lockDirShared ? 0777 : 0700;
377 Если (mkdir(filePath, dirMode) == 0)
379   Если (g_lockDirShared)
380     Вызывает chmod(filePath, 0777)
382 Иначе
382   Если (errno != EEXIST)
383     Вызывает FatalError(9886, TC("Failed to create %s for memory mapping (%s)"), filePath, strerror(errno))
386 Если (DIR* dir = opendir(filePath))
388   Объявляет — auto pathLen = strlen(filePath);
389   Записывает в filePath[pathLen++] значение '/'
390   Цикл с условием — while (true)
392     Записывает в errno значение 0
393     Объявляет — struct dirent* pDirent = readdir(dir);
394     Если (!pDirent)
396       Если (errno == 0)
397         Выходит из ближайшего цикла или switch — break;
400       Выходит из ближайшего цикла или switch — break;
403     Объявляет — char* fileName = pDirent->d_name;
404     Если (fileName[0] == '.' && (fileName[1] == 0 || (fileName[1] == '.' && fileName[2] == 0)))
405       Переходит к следующей итерации — continue;
407     Объявляет — u32 uid = ParseMappingUid(fileName);
409     Вызывает strcpy(filePath+pathLen, fileName)
410     Объявляет — int lockFd = open(filePath, O_RDWR | O_CLOEXEC, S_IRUSR | S_IWUSR);
411     Если (lockFd == -1)
413       Если (errno == EPERM)
415         Записывает в g_mappingUidCounter значение uid
416         Возвращает true
418       Вызывает logger.Warning("Failed to open %s for memory mapping (%s)", filePath, strerror(errno))
419       Вызывает UBA_ASSERTF(false, "Failed to open %s (%s)", filePath, strerror(errno))
420       Возвращает false
423     Если (flock(lockFd, LOCK_EX | LOCK_NB) == 0)
425       Объявляет — char uidName[64];
426       Вызывает GetMappingHandleName(uidName, uid)
427       Если (FmHostShmUnlink(uidName) == 0)
428         Операция — ;
429       Вызывает remove(filePath)
431     Иначе
433       Записывает в g_mappingUidCounter значение uid
435     Вызывает close(lockFd)
437   Вызывает closedir(dir)
439 Если (g_mappingUidCounter)
440   Вызывает logger.Info("Starting shared memory files at %u", g_mappingUidCounter.load())
441 Возвращает true
```

<a id="sym-1153267"></a>

## FileMapping_ResolveBackingUnix

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 453 · function

```
bool FileMapping_ResolveBackingUnix(Logger & logger,const char * preferredDirUnix,u64 shmFloorBytes,char * outEnv,int outEnvCap)
```

AST · строки 453–525

```
455 Если (outEnv && outEnvCap)
455   Записывает в outEnv[0] значение 0
456 Ветка препроцессора — #if PLATFORM_LINUX
457   Объявляет — char why[48] = "";
462   Если (const char* m = getenv("UBA_FILE_MAPPING_MEMFD"); m && *m == '1')
464     Если (FmMemfdProbe(why, sizeof(why)))
466       Если (outEnv)
466         Вызывает snprintf(outEnv, outEnvCap, "UBA_FILE_MAPPING_MEMFD=1")
467       Вызывает logger.Info("FileMapping backing: memfd (inherited)")
468       Возвращает true
470     Вызывает setenv("UBA_FILE_MAPPING_MEMFD", "0", 1)
471     Вызывает logger.Warning("FileMapping backing: ignoring inherited UBA_FILE_MAPPING_MEMFD=1 - memfd does not work in this process (%s)", why)
473   Если (const char* cur = getenv("UBA_FILE_MAPPING_DIR"); cur && *cur)
475     Если (outEnv)
475       Вызывает snprintf(outEnv, outEnvCap, "UBA_FILE_MAPPING_DIR=%s", cur)
476     Вызывает logger.Info("FileMapping backing: disk %s (UBA_FILE_MAPPING_DIR override)", cur)
477     Возвращает true
480   Если (!why[0] && FmMemfdProbe(why, sizeof(why)))
482     Вызывает setenv("UBA_FILE_MAPPING_MEMFD", "1", 1)
483     Если (outEnv)
483       Вызывает snprintf(outEnv, outEnvCap, "UBA_FILE_MAPPING_MEMFD=1")
484     Вызывает logger.Info("FileMapping backing: memfd")
485     Возвращает true
489   Объявляет — const char* containerHint = strstr(why, "pidfd_getfd errno=1") ? " Container? memfd needs CAP_SYS_PTRACE (or a seccomp profile allowing pidfd_getfd); alternatively raise --shm-size to use /dev/shm." : "";
494   Объявляет — struct { u64 w[16]; } sf;
495   Объявляет — auto r = RawSyscallDirect(UBA_NR_STATFS, (long)"/dev/shm", (long)&sf, 0);
496   Объявляет — u64 total = UbaSyscallIsErr(r.r1) ? 0 : sf.w[1] /*f_bsize*/ * sf.w[2] /*f_blocks*/;
497   Если (total >= shmFloorBytes)
499     Вызывает logger.Info("FileMapping backing: /dev/shm (%lluMB; memfd: %s)", total >> 20, why)
500     Возвращает false
503   Если (!preferredDirUnix || !*preferredDirUnix)
505     Вызывает logger.Warning("FileMapping backing: /dev/shm (%lluMB < floor %lluMB, no fallback dir; memfd: %s) - mappings may fail with ENOSPC under load.%s", total >> 20, shmFloorBytes >> 20, why, containerHint)
506     Возвращает false
509   Объявляет — char dir[1024];
510   Объявляет — int i = 0;
511   Цикл — for (; preferredDirUnix[i] && i < (int)sizeof(dir) - 16; ++i)
511     Записывает в dir[i] значение preferredDirUnix[i]
512   Если (i && dir[i-1] != '/')
512     Записывает в dir[i++] значение '/'
513   Цикл — for (const char* leaf = "uba_filemap"; *leaf; ++leaf)
513     Записывает в dir[i++] значение *leaf
514   Записывает в dir[i] значение 0
516   Вызывает RawSyscallDirect(UBA_NR_MKDIRAT, UBA_AT_FDCWD, (long)dir, 0777)
517   Вызывает setenv("UBA_FILE_MAPPING_DIR", dir, 1)
518   Если (outEnv)
518     Вызывает snprintf(outEnv, outEnvCap, "UBA_FILE_MAPPING_DIR=%s", dir)
519   Вызывает logger.Info("FileMapping backing: disk %s (/dev/shm %lluMB < floor %lluMB; memfd: %s) - this works but is slower.%s", dir, total >> 20, shmFloorBytes >> 20, why, containerHint)
520   Возвращает true
521   Ветка препроцессора — #else
522     Операция — (void)logger
522     Операция — (void)preferredDirUnix
522     Операция — (void)shmFloorBytes
523     Возвращает false
```

<a id="sym-1153268"></a>

## FileMapping_ResolveBacking

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 527 · function

```
bool FileMapping_ResolveBacking(Logger & logger,const fmchar * preferredDir,u64 shmFloorBytes,char * outEnv,int outEnvCap)
```

AST · строки 527–541

```
529 Если (outEnv && outEnvCap)
529   Записывает в outEnv[0] значение 0
530 Ветка препроцессора — #if PLATFORM_WINDOWS
531   Операция — (void)logger
531   Операция — (void)preferredDir
531   Операция — (void)shmFloorBytes
532   Возвращает false
533   Ветка препроцессора — #elif defined(UBA_FM_STRING_TYPE)
536     Операция — (void)logger
536     Операция — (void)preferredDir
536     Операция — (void)shmFloorBytes
537     Возвращает false
538     Ветка препроцессора — #else
539       Возвращает FileMapping_ResolveBackingUnix(logger, preferredDir, shmFloorBytes, outEnv, outEnvCap)
```

<a id="sym-1153269"></a>

## FileMapping_Create

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 543 · function

```
FileMappingHandle FileMapping_Create(Logger & logger,u32 flProtect,u64 maxSize,const fmchar * name,const fmchar * hint)
```

AST · строки 543–685

```
545 Ветка препроцессора — #if PLATFORM_WINDOWS
546   Объявляет — ExtendedTimerScope ts(KernelStats::GetCurrent().createFileMapping);
547   Возвращает u64(InternalCreateFileMappingW(logger, INVALID_HANDLE_VALUE, flProtect, (DWORD)ToHigh(maxSize), ToLow(maxSize), name, hint))
548   Ветка препроцессора — #else
549     Вызывает UBA_ASSERT(!name)
550     Вызывает UBA_ASSERT((flProtect & (~u32(PAGE_READWRITE | SEC_RESERVE))) == 0)
552     Ветка препроцессора — #if PLATFORM_LINUX
553       Если (FmUseMemfd())
555         Объявляет — alignas(16) static const char s_memfdName[] = "uba";
556         Объявляет — auto rc = RawSyscallDirect(UBA_NR_MEMFD_CREATE, (long)s_memfdName, UBA_MFD_CLOEXEC, 0);
557         Объявляет — int shmFd = (int)rc.r1;
558         Если (shmFd < 0)
560           Вызывает SetLastError(-shmFd)
561           Вызывает UBA_ASSERTF(false, "memfd_create failed for %s (errno %d)", hint, -shmFd)
562           Возвращает {}
564         Если (maxSize != 0)
566           Объявляет — auto rt = RawSyscallDirect(UBA_NR_FTRUNCATE, shmFd, (long)maxSize, 0);
567           Если (rt.r1 < 0)
569             Вызывает SetLastError(-(int)rt.r1)
570             Вызывает RawSyscallDirect(UBA_NR_CLOSE, shmFd, 0, 0)
571             Возвращает {}
574         Вызывает SetLastError(0)
575         Объявляет — int myPid = (int)RawSyscallDirect(UBA_NR_GETPID, 0, 0, 0).r1;
576         Объявляет — FileMappingHandle h;
577         Записывает в h.internal значение FileMappingMemfdFlag | (u64(u32(myPid)) << 32) | u64(u32(shmFd))
578         Записывает в h.shmFd значение shmFd
579         Записывает в h.lockFd значение -1
580         Возвращает h
583     Вызывает pthread_mutex_lock(&g_mappingUidCounterLock)
584     Если (!g_mappingUidCounter)
585       Если (!GarbageCollectFileMappings(logger))
587         Вызывает pthread_mutex_unlock(&g_mappingUidCounterLock)
588         Возвращает {}
590     Вызывает pthread_mutex_unlock(&g_mappingUidCounterLock)
593     Объявляет — u64 uid;
594     Объявляет — int shmFd;
595     Объявляет — int lockFd;
596     Объявляет — char lockFilePath[256];
597     Объявляет — char uidName[64];
599     Объявляет — int retryCount = 4;
600     Цикл с условием — while (true)
602       Записывает в uid значение ++g_mappingUidCounter
604       Вызывает AppendPrefixAndValue(lockFilePath, GetLockDir(), uid, true)
606       Объявляет — mode_t lockFileMode = g_lockDirShared ? 0666 : (S_IRUSR | S_IWUSR);
607       Записывает в lockFd значение open(lockFilePath, O_CREAT | O_RDWR | O_NOFOLLOW | O_EXCL | O_CLOEXEC, lockFileMode)
608       Если (lockFd == -1)
610         Если (errno == EEXIST)
611           Переходит к следующей итерации — continue;
612         Вызывает logger.Warning(TC("Failed to open/create %s (%s)"), lockFilePath, strerror(errno))
613         Вызывает UBA_ASSERTF(false, "Failed to open/create %s (%s)", lockFilePath, strerror(errno))
614         Переходит к следующей итерации — continue;
617       Если (flock(lockFd, LOCK_EX | LOCK_NB) != 0)
619         Вызывает close(lockFd)
620         Переходит к следующей итерации — continue;
623       Вызывает GetMappingHandleName(uidName, uid)
629       Ветка препроцессора — #if PLATFORM_MAC
630         Объявляет — int oflags = O_CREAT | O_RDWR | O_EXCL;
631         Ветка препроцессора — #else
632           Объявляет — int oflags = O_CREAT | O_RDWR | O_NOFOLLOW | O_EXCL;
634       Записывает в shmFd значение FmHostShmOpen(uidName, oflags, S_IRUSR | S_IWUSR)
635       Если (shmFd != -1)
636         Выходит из ближайшего цикла или switch — break;
638       Объявляет — int err = errno;
639       Если (err == EEXIST)
644         Вызывает FmHostShmUnlink(uidName)
645         Записывает в shmFd значение FmHostShmOpen(uidName, oflags, S_IRUSR | S_IWUSR)
646         Если (shmFd != -1)
647           Выходит из ближайшего цикла или switch — break;
648         Записывает в err значение errno
651       Объявляет — bool retry = retryCount-- > 0;
653       Объявляет — auto logType = retry ? LogEntryType_Warning : LogEntryType_Error;
654       Вызывает logger.Logf(logType, TC("Failed to create shm %s after getting lock-file %s (%s)"), uidName, lockFilePath, strerror(err))
656       Вызывает remove(lockFilePath)
657       Вызывает close(lockFd)
659       Если (retry)
660         Переходит к следующей итерации — continue;
662       Вызывает SetLastError(err)
663       Возвращает {}
666     Если (maxSize != 0)
668       Если (ftruncate(shmFd, (s64)maxSize) == -1)
670         Вызывает SetLastError(errno)
671         Вызывает close(shmFd)
672         Вызывает FmHostShmUnlink(uidName)
673         Вызывает remove(lockFilePath)
674         Вызывает close(lockFd)
676         Возвращает {}
679     Вызывает SetLastError(0)
680     Объявляет — FileMappingHandle h(uid);
681     Записывает в h.shmFd значение shmFd
682     Записывает в h.lockFd значение lockFd
683     Возвращает h
```

<a id="sym-1153270"></a>

## FileMapping_CreateFromFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 687 · function

```
FileMappingHandle FileMapping_CreateFromFile(Logger & logger,FileHandle file,u32 protect,u64 maxSize,const fmchar * hint)
```

AST · строки 687–724

```
689 Ветка препроцессора — #if PLATFORM_WINDOWS
690   Объявляет — ExtendedTimerScope ts(KernelStats::GetCurrent().createFileMapping);
691   Возвращает u64(InternalCreateFileMappingW(logger, AsHANDLE(file), protect, (DWORD)ToHigh(maxSize), ToLow(maxSize), NULL, hint))
692   Ветка препроцессора — #else
693     Объявляет — FileMappingHandle h;
694     Объявляет — int fd = AsFileDescriptor(file);
695     Если (maxSize && (protect & (~PAGE_READONLY)) != 0)
697       Ветка препроцессора — #if PLATFORM_MAC // For some reason lseek+write does not work on apple silicon platform
698         Если (ftruncate(fd, maxSize) == -1)
700           Вызывает logger.Error("ftruncate to %llu on fd %i failed for %s: %s\n", maxSize, fd, hint, strerror(errno))
701           Возвращает h
703         Ветка препроцессора — #else
704           Если (lseek(fd, maxSize - 1, SEEK_SET) != maxSize - 1)
706             Вызывает logger.Error("lseek to %llu failed for %s: %s\n", maxSize - 1, hint, strerror(errno))
707             Возвращает h
710           Записывает в errno значение 0
711           Объявляет — int res = write(fd, "", 1);
712           Если (res != 1)
714             Вызывает logger.Error("write one byte at %llu on fd %i (%s) failed (res: %i): %s\n", maxSize - 1, fd, hint, res, strerror(errno))
715             Возвращает h
720     Записывает в h.shmFd значение fd
721     Записывает в h.internal значение ~0ull
722     Возвращает h
```

<a id="sym-1153271"></a>

## FileMapping_Map

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 726 · function

```
u8 * FileMapping_Map(Logger & logger,FileMappingHandle fileMappingObject,u32 desiredAccess,u64 offset,u64 bytesToMap,bool allowDiscard)
```

AST · строки 726–780

```
728 Ветка препроцессора — #if PLATFORM_WINDOWS
729   Объявляет — ExtendedTimerScope ts(KernelStats::GetCurrent().mapViewOfFile);
730   Объявляет — u8* res = (u8*)::MapViewOfFile(AsHANDLE(fileMappingObject), desiredAccess, (DWORD)ToHigh(offset), ToLow(offset), bytesToMap);
731   Если (!res)
732     Возвращает nullptr
733   Если (allowDiscard)
734     Вызывает InternalDiscard(logger, res, bytesToMap, TC("MapViewOfFile"), TC(""))
735   Ветка препроцессора — #elif UBA_USE_MEMFD
736     Объявляет — int prot = 0;
737     Если (desiredAccess & FILE_MAP_READ)
738       Обновляет prot операцией |= с UBA_PROT_READ
739     Если (desiredAccess & FILE_MAP_WRITE)
740       Обновляет prot операцией |= с UBA_PROT_WRITE
741     Вызывает UBA_ASSERT(fileMappingObject.IsValid())
742     Объявляет — int shmFd = fileMappingObject.shmFd;
743     Объявляет — auto rm = RawSyscallDirect(UBA_NR_MMAP, 0, (long)bytesToMap, prot, UBA_MAP_SHARED, shmFd, (long)offset);
744     Если (UbaSyscallIsErr(rm.r1))
746       Вызывает SetLastError(-(int)rm.r1)
747       Возвращает nullptr
749     Объявляет — u8* res = (u8*)rm.r1;
750     Ветка препроцессора — #else
751       Объявляет — int prot = 0;
752       Если (desiredAccess & FILE_MAP_READ)
753         Обновляет prot операцией |= с PROT_READ
754       Если (desiredAccess & FILE_MAP_WRITE)
755         Обновляет prot операцией |= с PROT_WRITE
756       Вызывает UBA_ASSERT(fileMappingObject.IsValid())
757       Объявляет — int shmFd = fileMappingObject.shmFd;
758       Объявляет — void* rptr = mmap(NULL, bytesToMap, prot, MAP_SHARED, shmFd, s64(offset));
759       Если (rptr == MAP_FAILED)
761         Вызывает SetLastError(errno)
762         Возвращает nullptr
764       Объявляет — u8* res = (u8*)rptr;
768 Ветка препроцессора — #if UBA_DEBUG_FILE_MAPPING
770   Вызывает SCOPED_FUTEX(g_fileMappingsLock, lock)
771   Объявляет — auto findIt = g_fileMappings.find(fileMappingObject.mh);
772   Вызывает UBA_ASSERTF(findIt != g_fileMappings.end(), TC("Mapping nonexisting handle: %llu"), u64(fileMappingObject.mh))
773   Объявляет — auto insres = g_viewMappings.try_emplace(res, fileMappingObject.mh);
774   Вызывает UBA_ASSERT(insres.second)
775   Операция — ++findIt->second.viewCount
779 Возвращает res
```

<a id="sym-1153272"></a>

## FileMapping_Commit

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 782 · function

```
bool FileMapping_Commit(Logger & logger,void * address,u64 size,bool allowDiscard)
```

AST · строки 782–794

```
784 Ветка препроцессора — #if PLATFORM_WINDOWS
785   Объявляет — ExtendedTimerScope ts(KernelStats::GetCurrent().virtualAlloc);
786   Если (!::VirtualAlloc(address, size, MEM_COMMIT, PAGE_READWRITE))
787     Возвращает false
788   Если (allowDiscard)
789     Вызывает InternalDiscard(logger, (u8*)address, size, TC("MapViewCommit"), TC(""))
790   Возвращает true
791   Ветка препроцессора — #else
792     Возвращает true
```

<a id="sym-1153273"></a>

## FileMapping_Unmap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 796 · function

```
bool FileMapping_Unmap(Logger & logger,const void * address,u64 bytesToUnmap,const fmchar * hint,bool allowDiscard)
```

AST · строки 796–832

```
798 Если (!address)
799   Возвращает true
801 Ветка препроцессора — #if UBA_DEBUG_FILE_MAPPING
803   Вызывает SCOPED_FUTEX(g_fileMappingsLock, lock)
804   Объявляет — auto findIt = g_viewMappings.find(address);
805   Вызывает UBA_ASSERT(findIt != g_viewMappings.end())
806   Объявляет — auto findIt2 = g_fileMappings.find(findIt->second);
807   Вызывает g_viewMappings.erase(findIt)
808   Вызывает UBA_ASSERTF(findIt2 != g_fileMappings.end(), TC("Unmap nonexisting handle: %llu"), u64(findIt->second))
809   Операция — --findIt2->second.viewCount
813 Ветка препроцессора — #if PLATFORM_WINDOWS
814   Объявляет — ExtendedTimerScope ts(KernelStats::GetCurrent().unmapViewOfFile);
815   Если (allowDiscard)
816     Вызывает InternalDiscard(logger, (u8*)address, bytesToUnmap, TC("UnmapViewOfFile"), hint)
817   Возвращает ::UnmapViewOfFile(address)
818   Ветка препроцессора — #elif UBA_USE_MEMFD
819     Вызывает UBA_ASSERTF(bytesToUnmap, TC("bytesToUnmap is zero unmapping %p (%s)"), address, hint)
820     Объявляет — auto ru = RawSyscallDirect(UBA_NR_MUNMAP, (long)address, (long)bytesToUnmap, 0);
821     Если (ru.r1 == 0)
822       Возвращает true
823     Вызывает UBA_ASSERT(false)
824     Возвращает false
825     Ветка препроцессора — #else
826       Вызывает UBA_ASSERTF(bytesToUnmap, TC("bytesToUnmap is zero unmapping %p (%s)"), address, hint)
827       Если (munmap((void*)address, bytesToUnmap) == 0)
828         Возвращает true
829       Вызывает UBA_ASSERT(false)
830       Возвращает false
```

<a id="sym-1153274"></a>

## FileMapping_Close

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 834 · function

```
bool FileMapping_Close(Logger & logger,FileMappingHandle h,const fmchar * hint)
```

AST · строки 834–888

```
836 Если (!h.IsValid())
837   Возвращает true
839 Ветка препроцессора — #if UBA_DEBUG_FILE_MAPPING
840   Вызывает SCOPED_FUTEX(g_fileMappingsLock, lock)
841   Объявляет — auto findIt = g_fileMappings.find(h.mh);
842   Вызывает UBA_ASSERTF(findIt != g_fileMappings.end(), TC("Handle: %llu"), u64(h.mh))
843   Вызывает UBA_ASSERTF(!findIt->second.viewCount.load(), TC("Closing file mapping with %llu open views (%s)"), findIt->second.viewCount.load(), findIt->second.hint.c_str())
844   Вызывает logger.Info(TC("FILEMAPPING CLOSE: %s %llu (%llu)"), findIt->second.hint.c_str(), u64(h.mh), g_fileMappings.size() - 1)
845   Вызывает g_fileMappings.erase(findIt)
848 Ветка препроцессора — #if PLATFORM_WINDOWS
849   Возвращает ::CloseHandle(AsHANDLE(h))
850   Ветка препроцессора — #else
851     Ветка препроцессора — #if PLATFORM_LINUX
852       Если (IsMemfdHandle(h))
856         Если (h.shmFd != -1 && h.internal != ~0ull)
858           Объявляет — auto rc = RawSyscallDirect(UBA_NR_CLOSE, h.shmFd, 0, 0);
859           Если (rc.r1 < 0)
860             Вызывает UBA_ASSERTF(false, "Failed to close memfd (errno %ld)", -rc.r1)
862         Возвращает true
865     Если (h.shmFd != -1 && h.internal != ~0ull)
866       Если (close(h.shmFd) != 0)
867         Вызывает UBA_ASSERTF(false, "Failed to close file mapping (%s)", strerror(errno))
869     Если (h.internal != 0 && h.internal != ~0ull)
871       Объявляет — char uidName[128];
872       Вызывает GetMappingHandleName(uidName, h.internal)
873       Если (FmHostShmUnlink(uidName) != 0)
875         Вызывает SetLastError(errno)
876         Вызывает UBA_ASSERTF(false, "Failed to unlink %s (%s)", uidName, strerror(errno))
877         Возвращает false
880       Объявляет — char lockFile[256];
881       Вызывает AppendPrefixAndValue(lockFile, GetLockDir(), h.internal, true)
882       Вызывает remove(lockFile)
884     Если (h.lockFd != -1)
885       Вызывает close(h.lockFd)
886     Возвращает true
```

<a id="sym-1153275"></a>

## FileMapping_ReservePlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 892 · function

```
void * FileMapping_ReservePlaceholder(void * baseAddress,u64 capacity)
```

AST · строки 892–913

```
894 Ветка препроцессора — #if PLATFORM_WINDOWS
895   Объявляет — void* memory = VirtualAlloc2(GetCurrentProcess(), baseAddress, capacity, MEM_RESERVE | MEM_RESERVE_PLACEHOLDER, PAGE_NOACCESS, nullptr, 0);
896   Ветка препроцессора — #else
897     Ветка препроцессора — #if PLATFORM_LINUX
898       Объявляет — int flags = UBA_MAP_PRIVATE | UBA_MAP_ANONYMOUS;
899       Если (baseAddress)
900         Обновляет flags операцией |= с UBA_MAP_FIXED
901       Объявляет — void* memory = FmMmap(baseAddress, capacity, UBA_PROT_NONE, flags, -1, 0);
902       Ветка препроцессора — #else
903         Объявляет — int flags = MAP_PRIVATE | MAP_ANON;
904         Если (baseAddress)
905           Обновляет flags операцией |= с MAP_FIXED
906         Объявляет — void* memory = FmMmap(baseAddress, capacity, PROT_NONE, flags, -1, 0);
908     Если (memory == (void*)-1L)
909       Записывает в memory значение nullptr
911 Вызывает UBA_ASSERTF(memory, TC("VirtualAlloc2 failed (%s)"), LastErrorToText().data)
912 Возвращает memory
```

<a id="sym-1153276"></a>

## FileMapping_MapPlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 915 · function

```
void * FileMapping_MapPlaceholder(FileMappingHandle handle,MemoryMapType mapType,void * targetAddress,u64 targetOffset,u64 targetCapacity,u64 handleOffset,u64 size)
```

AST · строки 915–975

```
917 Ветка препроцессора — #if PLATFORM_WINDOWS
918   Объявляет — u32 protect = PAGE_READWRITE;
919   Если (mapType == MemoryMapType_ReadOnly)
920     Записывает в protect значение PAGE_READONLY
921   Иначе
921     Если (mapType == MemoryMapType_CopyOnWrite)
922       Записывает в protect значение PAGE_WRITECOPY
923     Иначе
923       Если (mapType == MemoryMapType_LazyCopyOnWrite)
924         Записывает в protect значение PAGE_READONLY
926   Записывает в size значение AlignUp(size, 4*1024)
928   Если (u64 toRelease = targetCapacity - targetOffset - size)
931     Объявляет — bool res = VirtualFree((u8*)targetAddress + targetOffset + size, toRelease, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER);
933     Если (!res)
934       Возвращает nullptr
939   Объявляет — void* viewA = MapViewOfFile3(AsHANDLE(handle), GetCurrentProcess(), (u8*)targetAddress+targetOffset, handleOffset, size, MEM_REPLACE_PLACEHOLDER, protect, nullptr, 0);
940   Ветка препроцессора — #else
941     Ветка препроцессора — #if PLATFORM_LINUX
942       Объявляет — u32 protect = UBA_PROT_READ;
943       Объявляет — u32 mapFlags = UBA_MAP_FIXED;
944       Если (mapType == MemoryMapType_CopyOnWrite || mapType == MemoryMapType_LazyCopyOnWrite)
946         Обновляет mapFlags операцией |= с UBA_MAP_PRIVATE
947         Обновляет protect операцией |= с UBA_PROT_WRITE
949       Иначе
951         Обновляет mapFlags операцией |= с UBA_MAP_SHARED
952         Если (mapType == MemoryMapType_ReadWrite)
953           Обновляет protect операцией |= с UBA_PROT_WRITE
955       Ветка препроцессора — #else
956         Объявляет — u32 protect = PROT_READ;
957         Объявляет — u32 mapFlags = MAP_FIXED;
958         Если (mapType == MemoryMapType_CopyOnWrite || mapType == MemoryMapType_LazyCopyOnWrite)
960           Обновляет mapFlags операцией |= с MAP_PRIVATE
961           Обновляет protect операцией |= с PROT_WRITE
963         Иначе
965           Обновляет mapFlags операцией |= с MAP_SHARED
966           Если (mapType == MemoryMapType_ReadWrite)
967             Обновляет protect операцией |= с PROT_WRITE
970     Объявляет — void* viewA = FmMmap((u8*)targetAddress+targetOffset, size, protect, mapFlags, handle.shmFd, handleOffset);
971     Если (viewA == (void*)-1L)
972       Записывает в viewA значение nullptr
974 Возвращает viewA
```

<a id="sym-1153277"></a>

## FileMapping_UnmapPlaceholder

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 977 · function

```
bool FileMapping_UnmapPlaceholder(void * memory,u64 capacity,u64 mappedSize,u64 * subMappings,u64 subMappingsCount)
```

AST · строки 977–1010

```
979 Ветка препроцессора — #if PLATFORM_WINDOWS
980   Если (mappedSize)
982     Объявляет — auto& kernelStats = KernelStats::GetCurrent();
984     Объявляет — TimerScope ts(kernelStats.unmapViewOfFile2);
985     Если (!UnmapViewOfFile2(GetCurrentProcess(), memory, MEM_PRESERVE_PLACEHOLDER))
986       Вызывает UBA_ASSERTF(false, TC("UnmapViewOfFile2 failed (%u)"), GetLastError())
989     Цикл — for (u64 i=0;i!=subMappingsCount; ++i)
991       Объявляет — TimerScope ts(kernelStats.unmapViewOfFile2);
992       Если (!UnmapViewOfFile2(GetCurrentProcess(), (u8*)memory + subMappings[i], MEM_PRESERVE_PLACEHOLDER))
993         Вызывает UBA_ASSERTF(false, TC("UnmapViewOfFile2 failed (%u)"), GetLastError())
996     Если (mappedSize < capacity || subMappingsCount)
998       Объявляет — TimerScope ts(kernelStats.virtualFree);
999       Если (!VirtualFree(memory, capacity, MEM_RELEASE | MEM_COALESCE_PLACEHOLDERS))
1000         Вызывает UBA_ASSERTF(false, TC("VirtualFree failed (%u)"), GetLastError())
1003   Если (!VirtualFree(memory, 0, MEM_RELEASE))
1004     Вызывает UBA_ASSERTF(false, TC("VirtualFree failed (%u)"), GetLastError())
1005   Ветка препроцессора — #else
1006     Объявляет — int res = FmMunmap(memory, capacity);
1007     Вызывает UBA_ASSERT(res == 0)
1007     Операция — (void)res
1009 Возвращает true
```

<a id="sym-1153278"></a>

## FileMapping_DuplicateFromHost

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 1012 · function

```
FileMappingHandle FileMapping_DuplicateFromHost(FileMappingHandle handle,const char * hint)
```

AST · строки 1012–1069

```
1014 Ветка препроцессора — #if PLATFORM_WINDOWS
1015   Объявляет — HANDLE realHandle;
1016   Если (!DuplicateHandle(g_hostProcess, AsHANDLE(handle), GetCurrentProcess(), &realHandle, 0, FALSE, DUPLICATE_SAME_ACCESS))
1018     Вызывает UBA_ASSERTF(false, L"Failed to duplicate %S handle (%u)", hint, GetLastError())
1019     Возвращает {}
1021   Возвращает FileMappingHandle(u64(realHandle))
1022   Ветка препроцессора — #else
1023     Ветка препроцессора — #if PLATFORM_LINUX
1024       Если (IsMemfdHandle(handle))
1026         Объявляет — u32 creatorPid = u32((handle.internal & ~FileMappingMemfdFlag) >> 32);
1027         Объявляет — u32 creatorFd = u32(handle.internal & 0xffffffffu);
1028         Объявляет — auto rp = RawSyscallDirect(UBA_NR_PIDFD_OPEN, (long)creatorPid, 0, 0);
1029         Объявляет — int pidfd = (int)rp.r1;
1030         Если (pidfd < 0)
1032           Вызывает SetLastError(-pidfd)
1033           Вызывает UBA_ASSERTF(false, "pidfd_open(%u) failed for %s (errno %d)", creatorPid, hint, -pidfd)
1034           Возвращает {}
1036         Объявляет — auto rg = RawSyscallDirect(UBA_NR_PIDFD_GETFD, pidfd, (long)creatorFd, 0);
1037         Объявляет — int shmFd = (int)rg.r1;
1038         Вызывает RawSyscallDirect(UBA_NR_CLOSE, pidfd, 0, 0)
1039         Если (shmFd < 0)
1041           Вызывает SetLastError(-shmFd)
1042           Вызывает UBA_ASSERTF(false, "pidfd_getfd(pid=%u fd=%u) failed for %s (errno %d)", creatorPid, creatorFd, hint, -shmFd)
1043           Возвращает {}
1045         Объявляет — FileMappingHandle newHandle = handle;
1046         Записывает в newHandle.shmFd значение shmFd
1047         Возвращает newHandle
1050     Объявляет — char uidName[128];
1051     Вызывает GetMappingHandleName(uidName, handle.internal)
1052     Ветка препроцессора — #if PLATFORM_LINUX
1053       Объявляет — int shmFd = FmShmOpen(uidName, UBA_O_RDWR, 0600);
1054       Ветка препроцессора — #else
1055         Объявляет — int shmFd = FmShmOpen(uidName, O_RDWR, S_IRUSR | S_IWUSR);
1057     Вызывает UBA_ASSERTF(shmFd != -1, "shm_open failed for %s and handle %s", hint, uidName)
1058     Если (shmFd == -1)
1059       Возвращает {}
1060     Ветка препроцессора — #if PLATFORM_LINUX
1061       Вызывает FmFcntl(shmFd, UBA_F_SETFD, UBA_FD_CLOEXEC)
1062       Ветка препроцессора — #else
1063         Вызывает FmFcntl(shmFd, F_SETFD, FD_CLOEXEC)
1065     Объявляет — FileMappingHandle newHandle = handle;
1066     Записывает в newHandle.shmFd значение shmFd
1067     Возвращает newHandle
```

<a id="sym-1153279"></a>

## FileMapping_MapFromHost

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 1071 · function

```
u8 * FileMapping_MapFromHost(FileMappingHandle handle,u64 size,u64 offset,bool writable,const char * hint)
```

AST · строки 1071–1075

```
1073 Объявляет — MemoryMapType mapType = writable ? MemoryMapType_ReadWrite : MemoryMapType_ReadOnly;
1074 Возвращает FileMapping_MapFromHost2(handle, size, offset, mapType, nullptr, hint)
```

<a id="sym-1153280"></a>

## FileMapping_MapFromHost2

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMapping.inl, строка 1077 · function

```
u8 * FileMapping_MapFromHost2(FileMappingHandle handle,u64 size,u64 offset,MemoryMapType mapType,void * targetAddress,const char * hint)
```

AST · строки 1077–1174

```
1079 Ветка препроцессора — #if PLATFORM_WINDOWS
1080   Объявляет — DWORD dwDesiredAccess = FILE_MAP_READ;
1081   Если (mapType == MemoryMapType_ReadWrite)
1082     Обновляет dwDesiredAccess операцией |= с FILE_MAP_WRITE
1083   Иначе
1083     Если (mapType == MemoryMapType_CopyOnWrite)
1084       Записывает в dwDesiredAccess значение FILE_MAP_COPY
1085   Объявляет — LARGE_INTEGER li;
1086   Записывает в li.QuadPart значение (LONGLONG)offset
1088   Объявляет — u8* mem = (u8*)::MapViewOfFileEx(AsHANDLE(handle), dwDesiredAccess, li.HighPart, li.LowPart, size, targetAddress);
1089   Вызывает ::CloseHandle(AsHANDLE(handle))
1090   Возвращает mem
1091   Ветка препроцессора — #else
1092     Ветка препроцессора — #if PLATFORM_LINUX
1093       Если (IsMemfdHandle(handle))
1095         Объявляет — u32 creatorPid = u32((handle.internal & ~FileMappingMemfdFlag) >> 32);
1096         Объявляет — u32 creatorFd = u32(handle.internal & 0xffffffffu);
1097         Объявляет — auto rp = RawSyscallDirect(UBA_NR_PIDFD_OPEN, (long)creatorPid, 0, 0);
1098         Объявляет — int pidfd = (int)rp.r1;
1099         Если (pidfd < 0)
1101           Вызывает SetLastError(-pidfd)
1102           Вызывает UBA_ASSERTF(false, "pidfd_open(%u) failed for %s (errno %d)", creatorPid, hint, -pidfd)
1103           Возвращает nullptr
1105         Объявляет — auto rg = RawSyscallDirect(UBA_NR_PIDFD_GETFD, pidfd, (long)creatorFd, 0);
1106         Объявляет — int shmFd = (int)rg.r1;
1107         Вызывает RawSyscallDirect(UBA_NR_CLOSE, pidfd, 0, 0)
1108         Если (shmFd < 0)
1110           Вызывает SetLastError(-shmFd)
1111           Вызывает UBA_ASSERTF(false, "pidfd_getfd(pid=%u fd=%u) failed for %s (errno %d)", creatorPid, creatorFd, hint, -shmFd)
1112           Возвращает nullptr
1114         Объявляет — int prot = UBA_PROT_READ;
1115         Если (mapType == MemoryMapType_ReadWrite || mapType == MemoryMapType_CopyOnWrite)
1116           Обновляет prot операцией |= с UBA_PROT_WRITE
1117         Объявляет — int mmapFlags = (mapType == MemoryMapType_CopyOnWrite) ? UBA_MAP_PRIVATE : UBA_MAP_SHARED;
1118         Если (targetAddress)
1119           Обновляет mmapFlags операцией |= с UBA_MAP_FIXED_NOREPLACE
1120         Объявляет — auto rm = RawSyscallDirect(UBA_NR_MMAP, (long)targetAddress, (long)size, prot, mmapFlags, shmFd, (long)offset);
1121         Вызывает RawSyscallDirect(UBA_NR_CLOSE, shmFd, 0, 0)
1122         Если (!UbaSyscallIsErr(rm.r1))
1123           Возвращает (u8*)rm.r1
1124         Вызывает SetLastError(-(int)rm.r1)
1125         Если (targetAddress)
1126           Возвращает nullptr
1127         Вызывает UBA_ASSERTF(false, "mmap failed for %s (errno %ld)", hint, -rm.r1)
1128         Возвращает nullptr
1131     Объявляет — char uidName[128];
1132     Вызывает GetMappingHandleName(uidName, handle.internal)
1133     Ветка препроцессора — #if PLATFORM_LINUX
1134       Объявляет — int openFlags = (mapType == MemoryMapType_ReadWrite) ? UBA_O_RDWR : UBA_O_RDONLY;
1135       Объявляет — int shmFd = FmShmOpen(uidName, openFlags, 0600);
1136       Вызывает UBA_ASSERTF(shmFd != -1, "shm_open failed for %s and handle %s", hint, uidName)
1137       Если (shmFd == -1)
1138         Возвращает nullptr
1139       Объявляет — int prot = UBA_PROT_READ;
1140       Если (mapType == MemoryMapType_ReadWrite || mapType == MemoryMapType_CopyOnWrite)
1141         Обновляет prot операцией |= с UBA_PROT_WRITE
1142       Объявляет — int mmapFlags = (mapType == MemoryMapType_CopyOnWrite) ? UBA_MAP_PRIVATE : UBA_MAP_SHARED;
1143       Если (targetAddress)
1144         Обновляет mmapFlags операцией |= с UBA_MAP_FIXED_NOREPLACE
1145       Ветка препроцессора — #else
1146         Объявляет — int openFlags = (mapType == MemoryMapType_ReadWrite) ? O_RDWR : O_RDONLY;
1147         Объявляет — int shmFd = FmShmOpen(uidName, openFlags, S_IRUSR | S_IWUSR);
1148         Вызывает UBA_ASSERTF(shmFd != -1, "shm_open failed for %s and handle %s", hint, uidName)
1149         Если (shmFd == -1)
1150           Возвращает nullptr
1151         Объявляет — int prot = PROT_READ;
1152         Если (mapType == MemoryMapType_ReadWrite || mapType == MemoryMapType_CopyOnWrite)
1153           Обновляет prot операцией |= с PROT_WRITE
1154         Объявляет — int mmapFlags = (mapType == MemoryMapType_CopyOnWrite) ? MAP_PRIVATE : MAP_SHARED;
1155         Если (targetAddress)
1156           Обновляет mmapFlags операцией |= с MAP_FIXED
1158     Объявляет — void* mem = FmMmap(targetAddress, size, prot, mmapFlags, shmFd, offset);
1159     Если (mem != (void*)-1L)
1161       Вызывает FmClose(shmFd)
1162       Возвращает (u8*)mem
1164     Если (targetAddress)
1166       Вызывает FmClose(shmFd)
1167       Возвращает nullptr
1169     Объявляет — [[maybe_unused]] int mmapErr = (int)GetLastError();
1170     Вызывает FmClose(shmFd)
1171     Вызывает UBA_ASSERTF(false, "mmap failed for %s (errno=%d size=%llu offset=%llu prot=0x%x flags=0x%x targetAddress=%p shmFd=%d uidName=%s)", hint, mmapErr, (u64)size, (u64)offset, prot, mmapFlags, targetAddress, shmFd, uidName)
1172     Возвращает nullptr
```

<a id="sym-1153281"></a>

## uba::FileMappingHandle::FileMappingHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 16 · prototype

```
uba::FileMappingHandle::FileMappingHandle()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153282"></a>

## uba::FileMappingHandle::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 17 · function

```
bool uba::FileMappingHandle::operator ==(const FileMappingHandle & o) const
```

Результат определяет оператор == для левого операнда internal и правого операнда o.internal.

AST · строки 17–17

```
17 Возвращает internal == o.internal
```

<a id="sym-1153283"></a>

## uba::FileMappingHandle::IsValid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 18 · function

```
bool uba::FileMappingHandle::IsValid() const
```

Результат определяет оператор != для левого операнда internal и правого операнда 0.

AST · строки 18–18

```
18 Возвращает internal != 0
```

<a id="sym-1153284"></a>

## uba::FileMappingHandle::ToU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 19 · function

```
u64 uba::FileMappingHandle::ToU64() const
```

AST · строки 19–19

```
19 Возвращает internal
```

<a id="sym-1153285"></a>

## uba::FileMappingHandle::FromU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 20 · function

```
FileMappingHandle uba::FileMappingHandle::FromU64(u64 v)
```

AST · строки 20–20

```
20 Возвращает { v }
```

<a id="sym-1153286"></a>

## uba::FileMappingHandle::FileMappingHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 22 · function

```
uba::FileMappingHandle::FileMappingHandle(u64 v)
```

Выполняет присваивание internal из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в internal значение v
```

<a id="sym-1153287"></a>

## uba::AsHANDLE

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 32 · function

```
HANDLE uba::AsHANDLE(FileMappingHandle h)
```

AST · строки 32–32

```
32 Возвращает (HANDLE)h.internal
```

<a id="sym-1153288"></a>

## uba::IsMemfdHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingHandle.h, строка 39 · function

```
bool uba::IsMemfdHandle(FileMappingHandle h)
```

AST · строки 39–39

```
39 Возвращает h.internal != ~0ull && (h.internal & FileMappingMemfdFlag) != 0
```

<a id="sym-1153289"></a>

## uba::FileMapping_GetWineBackend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFileMappingWin.inl, строка 14 · function

```
bool uba::FileMapping_GetWineBackend(FileMappingBackend & out,Logger & logger,HMODULE wineDll)
```

AST с фрагментами · строки 14–27

```
16 Операция — #define UBA_FM_FUNC(func) \ auto func##Func = (decltype(FileMapping_##func)*)(void*)GetProcAddress(wineDll, "FileMapping_" #func); \ if (!func##Func) return logger.Warning(TC("FileMapping_" #func " is not exported from wine dll"));
19 Операция — UBA_FM_FUNCTIONS
20 Операция — #undef UBA_FM_FUNC
22 Операция — #define UBA_FM_FUNC(func) out.func = func##Func;
23 Операция — UBA_FM_FUNCTIONS
24 Операция — #undef UBA_FM_FUNC
25 Записывает в out.linuxBackend значение true
26 Возвращает true
```

<a id="sym-1153290"></a>

## uba::Function::CallableBase::~CallableBase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 19 · prototype

```
uba::Function::CallableBase::~CallableBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153291"></a>

## uba::Function::CallableBase::Invoke

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 20 · prototype

```
R uba::Function::CallableBase::Invoke(Args...args)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1153292"></a>

## uba::Function::CallableBase::Clone

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 21 · prototype

```
CallableBase * uba::Function::CallableBase::Clone() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1153293"></a>

## uba::Function::Callable::Callable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 29 · function

```
uba::Function::Callable::Callable(G && g)
```

AST · строки 29–29

```
29 Инициализирует — : fn(std::forward<G>(g))
29 Пустое тело функции.
```

<a id="sym-1153294"></a>

## uba::Function::Callable::Invoke

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 30 · function

```
R uba::Function::Callable::Invoke(Args...args)
```

AST · строки 30–36

```
32 Если (std::is_void_v<R>)
33   Вызывает fn(static_cast<Args&&>(args)...)
34 Иначе
35   Возвращает fn(static_cast<Args&&>(args)...)
```

<a id="sym-1153295"></a>

## uba::Function::Callable::Clone

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 37 · function

```
CallableBase * uba::Function::Callable::Clone() const
```

AST · строки 37–37

```
37 Возвращает new Callable(*this)
```

<a id="sym-1153296"></a>

## uba::Function::Function

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 41 · prototype

```
uba::Function::Function()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153297"></a>

## uba::Function::Function

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 42 · function

```
uba::Function::Function(decltype(nullptr) )
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1153298"></a>

## uba::Function::Function

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 51 · function

```
uba::Function::Function(F && f)
```

AST · строки 51–51

```
51 Инициализирует — : m_impl(new Callable<std::decay_t<F>>(std::forward<F>(f)))
51 Пустое тело функции.
```

<a id="sym-1153299"></a>

## uba::Function::Function

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 53 · function

```
uba::Function::Function(const Function & o)
```

AST · строки 53–53

```
53 Инициализирует — : m_impl(o.m_impl ? o.m_impl->Clone() : nullptr)
53 Пустое тело функции.
```

<a id="sym-1153300"></a>

## uba::Function::Function

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 55 · function

```
uba::Function::Function(Function && o)
```

AST · строки 55–55

```
55 Инициализирует — : m_impl(o.m_impl)
55 Записывает в o.m_impl значение nullptr
```

<a id="sym-1153301"></a>

## uba::Function::~Function

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 57 · function

```
uba::Function::~Function()
```

AST · строки 57–57

```
57 Операция — delete m_impl
```

<a id="sym-1153302"></a>

## uba::Function::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 59 · function

```
Function & uba::Function::operator =(const Function & o)
```

Границы Ctags · строки 59–67

```
61 Если (this != &o)
63   Операция — delete m_impl
64   Записывает в m_impl значение o.m_impl ? o.m_impl->Clone() : nullptr
66 Возвращает *this
```

<a id="sym-1153303"></a>

## uba::Function::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 69 · function

```
Function & uba::Function::operator =(Function && o)
```

Границы Ctags · строки 69–78

```
71 Если (this != &o)
73   Операция — delete m_impl
74   Записывает в m_impl значение o.m_impl
75   Записывает в o.m_impl значение nullptr
77 Возвращает *this
```

<a id="sym-1153304"></a>

## uba::Function::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 80 · function

```
Function & uba::Function::operator =(decltype(nullptr) )
```

Границы Ctags · строки 80–85

```
82 Операция — delete m_impl
83 Записывает в m_impl значение nullptr
84 Возвращает *this
```

<a id="sym-1153305"></a>

## uba::Function::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 91 · function

```
Function & uba::Function::operator =(F && f)
```

Границы Ctags · строки 91–96

```
93 Операция — delete m_impl
94 Записывает в m_impl значение new Callable<std::decay_t<F>>(std::forward<F>(f))
95 Возвращает *this
```

<a id="sym-1153306"></a>

## uba::Function::operator bool

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 98 · function

```
uba::Function::operator bool() const
```

Результат определяет оператор != для левого операнда m_impl и правого операнда nullptr.

Границы Ctags · строки 98–98

```
98 Возвращает m_impl != nullptr
```

<a id="sym-1153307"></a>

## uba::Function::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 100 · function

```
R uba::Function::operator ()(Args...args) const
```

AST · строки 100–103

```
102 Возвращает m_impl->Invoke(static_cast<Args&&>(args)...)
```

<a id="sym-1153308"></a>

## uba::FunctionWithContext::FunctionWithContext

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 122 · function

```
uba::FunctionWithContext::FunctionWithContext(CallableType && callable UBA_LIFETIMEBOUND)
```

AST · строки 122–128

```
125 Инициализирует — : function(&Call<std::decay_t<CallableType>>) , context(&callable)
127 Пустое тело функции.
```

<a id="sym-1153309"></a>

## uba::FunctionWithContext::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 131 · function

```
FunctionWithContext & uba::FunctionWithContext::operator =(CallableType && callable UBA_LIFETIMEBOUND)
```

Границы Ctags · строки 131–138

```
135 Записывает в function значение &Call<std::decay_t<CallableType>>
136 Записывает в context значение &callable
137 Возвращает *this
```

<a id="sym-1153310"></a>

## uba::FunctionWithContext::FunctionWithContext

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 140 · function

```
uba::FunctionWithContext::FunctionWithContext(FunctionType * inFunction,void * inContext)
```

AST · строки 140–144

```
141 Инициализирует — : function(inFunction) , context(inContext)
143 Пустое тело функции.
```

<a id="sym-1153311"></a>

## uba::FunctionWithContext::FunctionWithContext

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 146 · function

```
uba::FunctionWithContext::FunctionWithContext(decltype(nullptr) )
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1153312"></a>

## uba::FunctionWithContext::operator bool

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 150 · function

```
uba::FunctionWithContext::operator bool() const
```

Границы Ctags · строки 150–153

```
152 Возвращает !!function
```

<a id="sym-1153313"></a>

## uba::FunctionWithContext::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 155 · function

```
ReturnType uba::FunctionWithContext::operator ()(ArgTypes...args) const
```

AST · строки 155–158

```
157 Возвращает function(context, (ArgTypes&&)args...)
```

<a id="sym-1153314"></a>

## uba::FunctionWithContext::GetFunction

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 160 · function

```
FunctionType * uba::FunctionWithContext::GetFunction() const
```

AST · строки 160–163

```
162 Возвращает function
```

<a id="sym-1153315"></a>

## uba::FunctionWithContext::GetContext

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 165 · function

```
void * uba::FunctionWithContext::GetContext() const
```

AST · строки 165–168

```
167 Возвращает context
```

<a id="sym-1153316"></a>

## uba::FunctionWithContext::Call

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaFunctional.h, строка 172 · function

```
ReturnType uba::FunctionWithContext::Call(void * callable,ArgTypes...args)
```

AST · строки 172–178

```
174 Если (std::is_void_v<ReturnType>)
175   Вызывает (*(CallableType*)callable)((ArgTypes&&)args...)
176 Иначе
177   Возвращает (*(CallableType*)callable)((ArgTypes&&)args...)
```

<a id="sym-1153317"></a>

## uba::StringKey::StringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 16 · function

```
uba::StringKey::StringKey(u64 a_=0,u64 b_=0)
```

AST · строки 16–16

```
16 Инициализирует — : a(a_), b(b_)
16 Пустое тело функции.
```

<a id="sym-1153318"></a>

## uba::StringKey::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 19 · function

```
bool uba::StringKey::operator ==(const StringKey & o) const
```

AST · строки 19–19

```
19 Возвращает a == o.a && b == o.b
```

<a id="sym-1153319"></a>

## uba::StringKey::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 20 · function

```
bool uba::StringKey::operator !=(const StringKey & o) const
```

AST · строки 20–20

```
20 Возвращает a != o.a || b != o.b
```

<a id="sym-1153320"></a>

## uba::StringKey::operator <

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 21 · function

```
bool uba::StringKey::operator <(const StringKey & o) const
```

AST · строки 21–21

```
21 Если (a != o.a)
21   Возвращает a < o.a
21 Возвращает b < o.b
```

<a id="sym-1153321"></a>

## uba::CasKey::CasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 29 · function

```
uba::CasKey::CasKey()
```

AST · строки 29–29

```
29 Инициализирует — : a(0), b(0), c(0)
29 Пустое тело функции.
```

<a id="sym-1153322"></a>

## uba::CasKey::CasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 30 · function

```
uba::CasKey::CasKey(u64 a_,u64 b_,u32 c_)
```

AST · строки 30–30

```
30 Инициализирует — : a(a_), b(b_), c(c_)
30 Пустое тело функции.
```

<a id="sym-1153323"></a>

## uba::CasKey::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 34 · function

```
bool uba::CasKey::operator ==(const CasKey & o) const
```

AST · строки 34–34

```
34 Возвращает a == o.a && b == o.b && c == o.c
```

<a id="sym-1153324"></a>

## uba::CasKey::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 35 · function

```
bool uba::CasKey::operator !=(const CasKey & o) const
```

AST · строки 35–35

```
35 Возвращает a != o.a || b != o.b || c != o.c
```

<a id="sym-1153325"></a>

## uba::CasKey::operator <

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 36 · function

```
bool uba::CasKey::operator <(const CasKey & o) const
```

AST · строки 36–36

```
36 Если (a != o.a)
36   Возвращает a < o.a
36 Если (b != o.b)
36   Возвращает b < o.b
36 Возвращает c < o.c
```

<a id="sym-1153326"></a>

## uba::GuidToStr

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 44 · function

```
void uba::GuidToStr(tchar * out,u32 capacity,const Guid & g)
```

AST · строки 44–47

```
46 Вызывает TSprintf_s(out, capacity, TC("%08x-%04hx-%04hx-%02hhx%02hhx-%02hhx%02hhx%02hhx%02hhx%02hhx%02hhx"), g.data1, g.data2, g.data3, g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4], g.data4[5], g.data4[6], g.data4[7])
```

<a id="sym-1153327"></a>

## uba::GuidToString::GuidToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 51 · function

```
uba::GuidToString::GuidToString(const Guid & g)
```

AST · строки 51–51

```
51 Инициализирует — : StringView(str, 36)
51 Вызывает GuidToStr(str, 37, g)
```

<a id="sym-1153328"></a>

## uba::KeyToString::KeyToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 57 · function

```
uba::KeyToString::KeyToString(const StringKey & key)
```

AST · строки 57–57

```
57 Вызывает AppendHex(key.a)
57 Вызывает AppendHex(key.b)
```

<a id="sym-1153329"></a>

## uba::HashString::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 63 · function

```
size_t uba::HashString::operator ()(const tchar * s) const
```

AST · строки 63–69

```
65 Объявляет — size_t h = 5381;
66 Цикл с условием — while (tchar c = *s++)
67   Записывает в h значение ((h << 5) + h) + size_t(c)
68 Возвращает h
```

<a id="sym-1153330"></a>

## uba::EqualString::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 74 · function

```
bool uba::EqualString::operator ()(const tchar * a,const tchar * b) const
```

AST · строки 74–77

```
76 Возвращает TStrcmp(a, b) == 0
```

<a id="sym-1153331"></a>

## uba::HashStringNoCase::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 82 · function

```
size_t uba::HashStringNoCase::operator ()(const tchar * s) const
```

AST · строки 82–88

```
84 Объявляет — size_t h = 5381;
85 Цикл с условием — while (tchar c = *s++)
86   Записывает в h значение ((h << 5) + h) + size_t(ToLower(c))
87 Возвращает h
```

<a id="sym-1153332"></a>

## uba::EqualStringNoCase::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 93 · function

```
bool uba::EqualStringNoCase::operator ()(const tchar * a,const tchar * b) const
```

Возвращает результат Equals с аргументами a, b, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Equals(a, b, true)
```

<a id="sym-1153333"></a>

## uba::StringKeyHasher::StringKeyHasher

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 101 · prototype

```
uba::StringKeyHasher::StringKeyHasher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153334"></a>

## uba::StringKeyHasher::Update

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 102 · prototype

```
void uba::StringKeyHasher::Update(const StringView & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153335"></a>

## uba::StringKeyHasher::Update

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 103 · prototype

```
void uba::StringKeyHasher::Update(const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153336"></a>

## uba::StringKeyHasher::UpdateNoCheck

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 104 · prototype

```
void uba::StringKeyHasher::UpdateNoCheck(const StringView & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153337"></a>

## uba::ToStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 108 · prototype

```
StringKey uba::ToStringKey(const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153338"></a>

## uba::ToStringKeyLower

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 109 · prototype

```
StringKey uba::ToStringKeyLower(const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153339"></a>

## uba::ToStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 110 · prototype

```
StringKey uba::ToStringKey(const StringView & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153340"></a>

## uba::ToStringKeyLower

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 111 · prototype

```
StringKey uba::ToStringKeyLower(const StringView & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153341"></a>

## uba::ToStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 112 · prototype

```
StringKey uba::ToStringKey(const StringKeyHasher & hasher,const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153342"></a>

## uba::ToStringKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 113 · prototype

```
StringKey uba::ToStringKey(const StringKeyHasher & hasher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153343"></a>

## uba::ToStringKeyNoCheck

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 114 · prototype

```
StringKey uba::ToStringKeyNoCheck(const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153344"></a>

## uba::ToStringKeyRaw

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 115 · prototype

```
StringKey uba::ToStringKeyRaw(const void * data,u64 dataLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153345"></a>

## uba::AlignUp

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 117 · function

```
u64 uba::AlignUp(u64 v,u64 a)
```

AST · строки 117–117

```
117 Возвращает ((v + a - 1)/a) * a
```

<a id="sym-1153346"></a>

## uba::IsCompressed

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 126 · function

```
bool uba::IsCompressed(const CasKey & key)
```

AST · строки 126–130

```
128 Вызывает UBA_ASSERT(key != CasKeyZero)
129 Возвращает (((u8*)&key)[19] & IsCompressedMask) == IsCompressedMask
```

<a id="sym-1153347"></a>

## uba::AsCompressed

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 132 · function

```
CasKey uba::AsCompressed(const CasKey & key,bool compressed)
```

AST · строки 132–141

```
134 Вызывает UBA_ASSERT(key != CasKeyZero)
135 Объявляет — CasKey newKey = key;
136 Ветка препроцессора — #ifndef __clang_analyzer__
137   Объявляет — u8 flagField = ((u8*)&key)[19];
138   Записывает в ((u8*)&newKey)[19] значение compressed ? (flagField | IsCompressedMask) : (flagField & ~IsCompressedMask)
140 Возвращает newKey
```

<a id="sym-1153348"></a>

## uba::IsExecutable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 144 · function

```
bool uba::IsExecutable(const CasKey & key)
```

AST · строки 144–148

```
146 Вызывает UBA_ASSERT(key != CasKeyZero)
147 Возвращает (((u8*)&key)[19] & IsExecutableMask) == IsExecutableMask
```

<a id="sym-1153349"></a>

## uba::AsExecutable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 150 · function

```
CasKey uba::AsExecutable(const CasKey & key,bool executable)
```

AST · строки 150–159

```
152 Вызывает UBA_ASSERT(key != CasKeyZero)
153 Объявляет — CasKey newKey = key;
154 Ветка препроцессора — #ifndef __clang_analyzer__
155   Объявляет — u8 flagField = ((u8*)&key)[19];
156   Записывает в ((u8*)&newKey)[19] значение executable ? (flagField | IsExecutableMask) : (flagField & ~IsExecutableMask)
158 Возвращает newKey
```

<a id="sym-1153350"></a>

## uba::IsNormalized

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 161 · function

```
bool uba::IsNormalized(const CasKey & key)
```

AST · строки 161–165

```
163 Вызывает UBA_ASSERT(key != CasKeyZero)
164 Возвращает (((u8*)&key)[19] & IsNormalizedMask) == IsNormalizedMask
```

<a id="sym-1153351"></a>

## uba::AsNormalized

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 167 · function

```
CasKey uba::AsNormalized(const CasKey & key,bool normalized)
```

AST · строки 167–174

```
169 Вызывает UBA_ASSERT(key != CasKeyZero)
170 Объявляет — CasKey newKey = key;
171 Объявляет — u8 flagField = ((u8*)&key)[19];
172 Записывает в ((u8*)&newKey)[19] значение normalized ? (flagField | IsNormalizedMask) : (flagField & ~IsNormalizedMask)
173 Возвращает newKey
```

<a id="sym-1153352"></a>

## uba::CasKeyHasher::CasKeyHasher

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 178 · prototype

```
uba::CasKeyHasher::CasKeyHasher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153353"></a>

## uba::CasKeyHasher::Update

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 179 · prototype

```
CasKeyHasher & uba::CasKeyHasher::Update(const void * data,u64 bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153354"></a>

## uba::ToCasKey

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 183 · prototype

```
CasKey uba::ToCasKey(const CasKeyHasher & hasher,bool compressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153355"></a>

## uba::CasKeyFromString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 185 · function

```
CasKey uba::CasKeyFromString(const tchar * str)
```

AST · строки 185–198

```
187 Вызывает UBA_ASSERT(TStrlen(str) == 40)
188 Объявляет — CasKey key;
189 Объявляет — u8* data = (u8*)&key;
190 Объявляет — const tchar* pos = str;
191 Цикл с условием — while (*pos)
193   Объявляет — u8 a = HexToByte(*pos++);
194   Объявляет — u8 b = HexToByte(*pos++);
195   Записывает в *data++ значение u8(a << 4) | b
197 Возвращает key
```

<a id="sym-1153356"></a>

## uba::ToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 200 · function

```
void uba::ToString(tchar * out,int capacity,const CasKey & key)
```

AST · строки 200–215

```
202 Объявляет — tchar* pos = out;
203 Ветка препроцессора — #ifndef __clang_analyzer__
204   Операция — (void)capacity
205   Объявляет — u8* data = (u8*)&key;
206   Цикл — for (int i=0; i!=sizeof(key); ++i)
208     Объявляет — u8 first = (data[i] >> 4);
209     Объявляет — u8 second = (data[i] & 0xf);
210     Записывает в *pos++ значение g_hexChars[first]
211     Записывает в *pos++ значение g_hexChars[second]
214 Записывает в *pos значение 0
```

<a id="sym-1153357"></a>

## uba::CasKeyString::CasKeyString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 219 · function

```
uba::CasKeyString::CasKeyString(const CasKey & g)
```

AST · строки 219–219

```
219 Инициализирует — : StringView(str, 40)
219 Вызывает uba::ToString(str, 41, g)
```

<a id="sym-1153358"></a>

## uba::CheckPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 224 · function

```
void uba::CheckPath(const StringView & fileName)
```

AST · строки 224–242

```
226 Объявляет — tchar history[3] = { 0 };
227 Цикл — for (auto i = fileName.data, e = i + fileName.count; i != e; ++i)
229   Объявляет — tchar c = *i;
230   Вызывает UBA_ASSERTF(!CaseInsensitiveFs || c < 'A' || c > 'Z', TC("Path is not valid (%.*s)"), fileName.count, fileName.data)
231   Вызывает UBA_ASSERTF(!(c == PathSeparator && history[0] == '.' && history[1] == PathSeparator) || (IsWindows && fileName.Contains(TC("\\\\.\\pipe"))), TC("Path is not valid (%.*s)"), fileName.count, fileName.data)
232   Вызывает UBA_ASSERTF(!(c == PathSeparator && history[0] == '.' && history[1] == '.' && history[2] == PathSeparator), TC("Path is not valid (%.*s)"), fileName.count, fileName.data)
233   Вызывает UBA_ASSERTF(!IsWindows || c != NonPathSeparator, TC("Path is not valid (%.*s)"), fileName.count, fileName.data)
235   Записывает в history[2] значение history[1]
236   Записывает в history[1] значение history[0]
237   Записывает в history[0] значение c
```

<a id="sym-1153359"></a>

## uba::BloomFilter::Add

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 252 · prototype

```
void uba::BloomFilter::Add(const StringKey & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153360"></a>

## uba::BloomFilter::IsGuaranteedMiss

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 253 · prototype

```
bool uba::BloomFilter::IsGuaranteedMiss(const StringKey & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153361"></a>

## uba::BloomFilter::IsEmpty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 254 · prototype

```
bool uba::BloomFilter::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153362"></a>

## std::hash::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 259 · function

```
size_t std::hash::operator ()(const uba::StringKey & g) const
```

AST · строки 259–259

```
259 Возвращает g.a
```

<a id="sym-1153363"></a>

## std::hash::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 260 · function

```
size_t std::hash::operator ()(const uba::CasKey & g) const
```

AST · строки 260–260

```
260 Возвращает g.a
```

<a id="sym-1153364"></a>

## PrintMapInfo

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaHash.h, строка 263 · function

```
void PrintMapInfo(const char * name,const Map & map)
```

AST · строки 263–273

```
265 Объявляет — double l = map.size() / double(map.bucket_count());
266 Объявляет — double c = 0.0;
267 Перебор — for (auto& kv : map)
268   Обновляет c операцией += с map.bucket_size(map.bucket(kv.first))
269 Обновляет c операцией /= с map.size()
271 Объявляет — double quality = 1.0 - uba::Max(0.0, c / (1 + l) - 1);
272 Вызывает printf("%s Size: %llu Buckets: %llu Quality: %f\r\n", name, map.size(), map.bucket_count(), quality)
```

<a id="sym-1153365"></a>

## uba::linux::IsKnownSystemFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 111 · function

```
bool uba::linux::IsKnownSystemFile(const tchar * fileName)
```

AST · строки 111–121

```
113 Объявляет — StringView file = ToView(fileName);
114 Перебор — for (auto systemFile : g_kernelBoundFiles)
115   Если (file.StartsWith(systemFile.data))
116     Возвращает true
117 Перебор — for (auto systemFile : g_commonSystemFiles)
118   Если (file.StartsWith(systemFile.data))
119     Возвращает true
120 Возвращает false
```

<a id="sym-1153366"></a>

## uba::linux::ParseBinary

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 123 · function

```
bool uba::linux::ParseBinary(StringView filePath,StringView originalPath,BinaryInfo & outInfo,const Function<void (const tchar * import,bool isKnown,const tchar * const * loaderPaths)> & func,StringBufferBase & outError)
```

AST · строки 123–355

```
125 Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
126   Вызывает printf("FINDIMPORTS: %s\n", filePath.data)
129 Вызывает UBA_ASSERT(filePath.IsTerminated())
131 Ветка препроцессора — #if !PLATFORM_WINDOWS
132   Объявляет — int fd = TRUE_WRAPPER(open)(filePath.data, O_RDONLY | O_CLOEXEC);
133   Если (fd == -1)
134     Возвращает outError.Appendf("Open failed for file %s", filePath.data).ToFalse()
136   Объявляет — auto closeFileHandle = MakeGuard([&]() { TRUE_WRAPPER(close)(fd); });
137   Объявляет — struct stat sb;
138   Если (TRUE_WRAPPER(fstat)(fd, &sb) == -1)
139     Возвращает outError.Appendf("Stat failed for file %s", filePath.data).ToFalse()
141   Объявляет — u32 fileSize = sb.st_size;
143   Объявляет — auto mem = (u8*)mmap(nullptr, fileSize, PROT_READ, MAP_PRIVATE, fd, 0);
144   Если (mem == MAP_FAILED)
145     Возвращает outError.Appendf("Mmap failed for file %s", filePath.data).ToFalse()
146   Объявляет — auto unmap = MakeGuard([&]() { munmap(mem, fileSize); });
147   Ветка препроцессора — #else
148     Объявляет — HANDLE fileHandle = ::CreateFileW(filePath.data, GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN, 0);
149     Если (fileHandle == INVALID_HANDLE_VALUE)
150       Возвращает true
151     Объявляет — auto closeFileHandle = MakeGuard([&]() { ::CloseHandle(fileHandle); });
152     Объявляет — HANDLE fileMapping = ::CreateFileMappingW(fileHandle, NULL, PAGE_READONLY, 0, 0, NULL);
153     Если (!fileMapping)
154       Возвращает false
155     Объявляет — auto closeMappingHandle = MakeGuard([&]() { ::CloseHandle(fileMapping); });
156     Объявляет — u8* mem = (u8*)::MapViewOfFile(fileMapping, FILE_MAP_READ, 0, 0, 0);
157     Если (!mem)
158       Возвращает false
159     Объявляет — auto unmap = MakeGuard([&]() { ::UnmapViewOfFile(mem); });
160     Объявляет — LARGE_INTEGER fileSize2;
161     Если (!::GetFileSizeEx(fileHandle, &fileSize2))
162       Возвращает false
163     Объявляет — u32 fileSize = u32(fileSize2.QuadPart);
166 Объявляет — auto ehdr = (Elf64FileHeader*)mem;
167 Если (memcmp(ehdr->e_ident, ELFMAG, SELFMAG) != 0 || ehdr->e_ident[EI_CLASS] != ELFCLASS64)
168   Возвращает outError.Append("Not a valid 64-bit ELF file").ToFalse()
170 Объявляет — auto phdrs = (Elf64ProgramHeader*)(mem + ehdr->e_phoff);
171 Объявляет — auto shdrs = (Elf64SectionHeader*)(mem + ehdr->e_shoff);
172 Объявляет — Elf64Dyn* dynamic = NULL;
173 Объявляет — size_t dyn_count = 0;
175 Объявляет — auto vaddr_to_offset = [](Elf64Addr vaddr, Elf64ProgramHeader* phdrs, int phnum) -> Elf64Off { for (int i = 0; i < phnum; i++) { if (phdrs[i].p_type != PT_LOAD) continue; Elf64Addr start = phdrs[i].p_vaddr; Elf64Addr end = start + phdrs[i].p_memsz; if (vaddr >= start && vaddr < end) { return phdrs[i].p_offset + (vaddr - start); } } return 0; };
187 Цикл — for (int i = 0; i < ehdr->e_phnum; ++i)
189   Если (phdrs[i].p_type != PT_DYNAMIC)
190     Переходит к следующей итерации — continue;
191   Объявляет — Elf64Off dyn_offset = vaddr_to_offset(phdrs[i].p_vaddr, phdrs, ehdr->e_phnum);
192   Если (dyn_offset >= fileSize || dyn_offset + sizeof(Elf64Dyn) > fileSize)
193     Возвращает outError.Appendf(TC("Dynamic offset out of file bounds!")).ToFalse()
194   Записывает в dynamic значение (Elf64Dyn*)(mem + dyn_offset)
195   Записывает в dyn_count значение phdrs[i].p_filesz / sizeof(Elf64Dyn)
196   Выходит из ближайшего цикла или switch — break;
199 Если (!dynamic)
200   Возвращает outError.Appendf(TC("No PT_DYNAMIC segment found.")).ToFalse()
201 Если ((u8*)dynamic < mem || (u8*)dynamic >= mem + fileSize)
202   Возвращает outError.Appendf(TC("Dynamic segment is out of file bounds!")).ToFalse()
204 Объявляет — Elf64Addr strtab_addr = 0;
205 Объявляет — u64 strsz = 0;
206 Объявляет — u64 needed[512];
207 Объявляет — u32 needed_count = 0;
209 Цикл — for (size_t i = 0; i < dyn_count; ++i)
211   Объявляет — auto& dyn = dynamic[i];
212   Если (dyn.d_tag == DT_NULL)
213     Выходит из ближайшего цикла или switch — break;
214   Если (dyn.d_tag == DT_STRTAB)
215     Записывает в strtab_addr значение dyn.d_un.d_ptr
216   Иначе
216     Если (dyn.d_tag == DT_STRSZ)
217       Записывает в strsz значение dyn.d_un.d_val
218     Иначе
218       Если (dyn.d_tag == DT_NEEDED && needed_count < sizeof_array(needed))
219         Записывает в needed[needed_count++] значение dyn.d_un.d_val
222 Объявляет — char* strtab = NULL;
225 Если (!strtab_addr && ehdr->e_shoff != 0)
226   Цикл — for (int i = 0; i < ehdr->e_shnum; i++)
227     Если (shdrs[i].sh_type == SHT_STRTAB && shdrs[i].sh_flags == 0)
228       Записывает в strtab значение (char *)mem + shdrs[i].sh_offset
229       Записывает в strsz значение shdrs[i].sh_size
230       Выходит из ближайшего цикла или switch — break;
236 Если (strtab_addr && !strtab)
238   Объявляет — Elf64Off str_off = vaddr_to_offset(strtab_addr, phdrs, ehdr->e_phnum);
239   Записывает в strtab значение (char *)mem + str_off
242 Если (!strtab)
243   Возвращает outError.Appendf(TC("Failed to find string table.")).ToFalse()
245 Объявляет — const tchar* loaderPaths[256];
246 Объявляет — u32 loaderPathsCount = 0;
248 Объявляет — List<TString> fixedLoaderPaths;
250 Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
251   Вызывает printf("ELF: %s\n", filePath.data)
254 Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
255   Вызывает printf("RPATH / RUNPATH:\n")
261 Цикл — for (Elf64Dyn* dyn = dynamic; dyn->d_tag != DT_NULL; dyn++)
263   Если (dyn->d_tag != DT_RPATH && dyn->d_tag != DT_RUNPATH)
264     Переходит к следующей итерации — continue;
266   Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
267     Если (dyn->d_tag == DT_RPATH)
268       Вызывает printf("  DT_RPATH: %s\n", strtab + dyn->d_un.d_val)
269     Иначе
269       Если (dyn->d_tag == DT_RUNPATH)
270         Вызывает printf("  DT_RUNPATH: %s\n", strtab + dyn->d_un.d_val)
273   Объявляет — char* begin = strtab + dyn->d_un.d_val;
274   Объявляет — char* end = begin + strlen(begin);
275   Объявляет — char* pathBegin = begin;
276   Цикл с условием — while (pathBegin < end)
278     Объявляет — char* pathEnd = strchr(pathBegin, ':');
279     Если (!pathEnd)
280       Записывает в pathEnd значение end
281     Ветка препроцессора — #if PLATFORM_WINDOWS
282       Объявляет — StringBuffer temp;
283       Вызывает temp.Append(pathBegin, u32(pathEnd - pathBegin))
284       Объявляет — StringView loaderPath(temp);
285       Ветка препроцессора — #else
286         Объявляет — StringView loaderPath(pathBegin, pathEnd - pathBegin);
289     Если (loaderPath.StartsWith(TCV("${ORIGIN}")) || loaderPath.StartsWith(TCV("$ORIGIN")))
292       Объявляет — u32 skip = loaderPath.StartsWith(TCV("${ORIGIN}")) ? 9 : 7;
293       Объявляет — StringView rest = loaderPath.Skip(skip);
294       Если (rest.StartsWith(TCV("/")))
295         Записывает в rest значение rest.Skip(1)
296       Объявляет — TString resolved;
297       Вызывает resolved.append(originalPath.data, originalPath.count)
298       Если (!resolved.empty() && resolved.back() != '/')
299         Вызывает resolved.push_back('/')
300       Вызывает resolved.append(rest.data, rest.count)
301       Записывает в loaderPaths[loaderPathsCount++] значение fixedLoaderPaths.emplace_back(std::move(resolved)).c_str()
303     Иначе
304       Записывает в loaderPaths[loaderPathsCount++] значение fixedLoaderPaths.emplace_back(loaderPath.ToString()).c_str()
306     Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
307       Вызывает printf("  SEARCH_PATH: %s\n", loaderPaths[loaderPathsCount-1])
310     Записывает в pathBegin значение pathEnd + 1
313 Записывает в loaderPaths[loaderPathsCount] значение nullptr
315 Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
316   Вызывает printf("DT_NEEDED:\n")
319 Ветка препроцессора — #if 0
320   Цикл — for (Elf64Dyn* dyn = dynamic; dyn->d_tag != DT_NULL; dyn++)
321     Если (dyn->d_tag != DT_NEEDED)
322       Переходит к следующей итерации — continue;
323     Вызывает printf("  %s\n", strtab + dyn->d_un.d_val)
324     Вызывает func(strtab + dyn->d_un.d_val, false, loaderPaths)
328 Цикл — for (u32 i = 0; i < needed_count; i++)
329   Если (needed[i] < strsz || strsz == 0)
331     Ветка препроцессора — #if PLATFORM_WINDOWS
332       Объявляет — StringBuffer<> temp;
333       Вызывает temp.Append(strtab + needed[i])
334       Объявляет — StringView file(temp);
335       Ветка препроцессора — #else
336         Объявляет — StringView file = ToView(strtab + needed[i]);
338     Если (IsKnownSystemFile(file.data))
339       Переходит к следующей итерации — continue;
341     Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
342       Вызывает printf("  %s\n", strtab + needed[i])
345     Вызывает func(file.data, false, loaderPaths)
347   Иначе
349     Ветка препроцессора — #if UBA_FINDIMPORTS_DEBUG
350       Вызывает printf("  [offset %llu out of bounds]\n", needed[i])
354 Возвращает true
```

<a id="sym-1153367"></a>

## uba::linux::ParseBinary::__anon904c54d30102

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 136 · function

```
uba::linux::ParseBinary::__anon904c54d30102()
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [&]
136 Вызывает TRUE_WRAPPER(close)(fd)
```

<a id="sym-1153368"></a>

## uba::linux::ParseBinary::__anon904c54d30202

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 146 · function

```
uba::linux::ParseBinary::__anon904c54d30202()
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [&]
146 Вызывает munmap(mem, fileSize)
```

<a id="sym-1153369"></a>

## uba::linux::ParseBinary::__anon904c54d30302

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 151 · function

```
uba::linux::ParseBinary::__anon904c54d30302()
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [&]
151 Вызывает ::CloseHandle(fileHandle)
```

<a id="sym-1153370"></a>

## uba::linux::ParseBinary::__anon904c54d30402

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 155 · function

```
uba::linux::ParseBinary::__anon904c54d30402()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [&]
155 Вызывает ::CloseHandle(fileMapping)
```

<a id="sym-1153371"></a>

## uba::linux::ParseBinary::__anon904c54d30502

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 159 · function

```
uba::linux::ParseBinary::__anon904c54d30502()
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [&]
159 Вызывает ::UnmapViewOfFile(mem)
```

<a id="sym-1153372"></a>

## uba::linux::ParseBinary::__anon904c54d30602

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxBinDependencyParser.h, строка 175 · function

```
Elf64Off uba::linux::ParseBinary::__anon904c54d30602(Elf64Addr vaddr, Elf64ProgramHeader* phdrs, int phnum)
```

Лямбда AST · строки 175–185

```
175 Захват лямбды — []
176 Цикл — for (int i = 0; i < phnum; i++)
177   Если (phdrs[i].p_type != PT_LOAD)
177     Переходит к следующей итерации — continue;
178   Объявляет — Elf64Addr start = phdrs[i].p_vaddr;
179   Объявляет — Elf64Addr end = start + phdrs[i].p_memsz;
180   Если (vaddr >= start && vaddr < end)
181     Возвращает phdrs[i].p_offset + (vaddr - start)
184 Возвращает 0
```

<a id="sym-1153373"></a>

## uba::RawSyscallDirect

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxRawSyscall.h, строка 15 · function

```
RawSyscallResult uba::RawSyscallDirect(long nr,long a1,long a2,long a3,long a4=0,long a5=0,long a6=0)
```

AST с фрагментами · строки 15–46

```
17 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
18   Объявляет — register long x8 __asm__("x8") = nr;
19   Объявляет — register long x0 __asm__("x0") = a1;
20   Объявляет — register long x1 __asm__("x1") = a2;
21   Объявляет — register long x2 __asm__("x2") = a3;
22   Объявляет — register long x3 __asm__("x3") = a4;
23   Объявляет — register long x4 __asm__("x4") = a5;
24   Объявляет — register long x5 __asm__("x5") = a6;
25   Операция — __asm__ volatile ( "svc #0" : "+r" (x0), "+r" (x1) : "r" (x8), "r" (x2), "r" (x3), "r" (x4), "r" (x5) : "memory" )
31   Возвращает { x0, x1 }
32   Ветка препроцессора — #else
33     Объявляет — register long rax __asm__("rax") = nr;
34     Объявляет — register long rdx __asm__("rdx") = a3;
35     Объявляет — register long r10 __asm__("r10") = a4;
36     Объявляет — register long r8 __asm__("r8") = a5;
37     Объявляет — register long r9 __asm__("r9") = a6;
38     Операция — __asm__ volatile ( "syscall" : "+a" (rax), "+d" (rdx) : "D" (a1), "S" (a2), "r" (r10), "r" (r8), "r" (r9) : "memory", "rcx", "r11" )
44     Возвращает { rax, rdx }
```

<a id="sym-1153374"></a>

## uba::RawReadlinkat

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxRawSyscall.h, строка 50 · function

```
long uba::RawReadlinkat(const char * path,char * buf,unsigned long bufSize)
```

AST · строки 50–59

```
52 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
53   Объявляет — constexpr long NR_READLINKAT = 78;
54   Ветка препроцессора — #else
55     Объявляет — constexpr long NR_READLINKAT = 267;
57 Объявляет — auto r = RawSyscallDirect(NR_READLINKAT, /*AT_FDCWD*/ -100, (long)path, (long)buf, (long)bufSize);
58 Возвращает r.r1
```

<a id="sym-1153375"></a>

## uba::RawSyscall0

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxRawSyscall.h, строка 63 · function

```
long uba::RawSyscall0(long num)
```

AST · строки 63–63

```
63 Возвращает RawSyscallDirect(num, 0, 0, 0).r1
```

<a id="sym-1153376"></a>

## uba::RawSyscall1

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxRawSyscall.h, строка 64 · function

```
long uba::RawSyscall1(long num,long a)
```

AST · строки 64–64

```
64 Возвращает RawSyscallDirect(num, a, 0, 0).r1
```

<a id="sym-1153377"></a>

## uba::RawSyscall3

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxRawSyscall.h, строка 65 · function

```
long uba::RawSyscall3(long num,long a,long b,long c)
```

AST · строки 65–65

```
65 Возвращает RawSyscallDirect(num, a, b, c).r1
```

<a id="sym-1153378"></a>

## uba::RawSyscall6

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaLinuxRawSyscall.h, строка 66 · function

```
long uba::RawSyscall6(long num,long a,long b,long c,long d,long e,long f)
```

AST · строки 66–66

```
66 Возвращает RawSyscallDirect(num, a, b, c, d, e, f).r1
```

<a id="sym-1153379"></a>

## uba::List::Node::Node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 25 · function

```
uba::List::Node::Node(Args &&...args)
```

AST · строки 25–25

```
25 Инициализирует — : value(std::forward<Args>(args)...)
25 Пустое тело функции.
```

<a id="sym-1153380"></a>

## uba::List::iterator::iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 38 · prototype

```
uba::List::iterator::iterator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153381"></a>

## uba::List::iterator::iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 39 · function

```
uba::List::iterator::iterator(NodeBase * n)
```

AST · строки 39–39

```
39 Инициализирует — : m_node(n)
39 Пустое тело функции.
```

<a id="sym-1153382"></a>

## uba::List::iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 40 · function

```
T & uba::List::iterator::operator *() const
```

Границы Ctags · строки 40–40

```
40 Возвращает static_cast<Node*>(m_node)->value
```

<a id="sym-1153383"></a>

## uba::List::iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 41 · function

```
T * uba::List::iterator::operator ->() const
```

AST · строки 41–41

```
41 Возвращает &static_cast<Node*>(m_node)->value
```

<a id="sym-1153384"></a>

## uba::List::iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 42 · function

```
iterator & uba::List::iterator::operator ++()
```

Границы Ctags · строки 42–42

```
42 Записывает в m_node значение m_node->next
42 Возвращает *this
```

<a id="sym-1153385"></a>

## uba::List::iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 43 · function

```
iterator uba::List::iterator::operator ++(int)
```

AST · строки 43–43

```
43 Объявляет — iterator t = *this;
43 Записывает в m_node значение m_node->next
43 Возвращает t
```

<a id="sym-1153386"></a>

## uba::List::iterator::operator --

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 44 · function

```
iterator & uba::List::iterator::operator --()
```

Границы Ctags · строки 44–44

```
44 Записывает в m_node значение m_node->prev
44 Возвращает *this
```

<a id="sym-1153387"></a>

## uba::List::iterator::operator --

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 45 · function

```
iterator uba::List::iterator::operator --(int)
```

AST · строки 45–45

```
45 Объявляет — iterator t = *this;
45 Записывает в m_node значение m_node->prev
45 Возвращает t
```

<a id="sym-1153388"></a>

## uba::List::iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 46 · function

```
bool uba::List::iterator::operator ==(const iterator & o) const
```

Результат определяет оператор == для левого операнда m_node и правого операнда o.m_node.

AST · строки 46–46

```
46 Возвращает m_node == o.m_node
```

<a id="sym-1153389"></a>

## uba::List::iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 47 · function

```
bool uba::List::iterator::operator !=(const iterator & o) const
```

Результат определяет оператор != для левого операнда m_node и правого операнда o.m_node.

AST · строки 47–47

```
47 Возвращает m_node != o.m_node
```

<a id="sym-1153390"></a>

## uba::List::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 54 · prototype

```
uba::List::const_iterator::const_iterator()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153391"></a>

## uba::List::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 55 · function

```
uba::List::const_iterator::const_iterator(const NodeBase * n)
```

AST · строки 55–55

```
55 Инициализирует — : m_node(n)
55 Пустое тело функции.
```

<a id="sym-1153392"></a>

## uba::List::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 56 · function

```
uba::List::const_iterator::const_iterator(iterator it)
```

AST · строки 56–56

```
56 Инициализирует — : m_node(it.m_node)
56 Пустое тело функции.
```

<a id="sym-1153393"></a>

## uba::List::const_iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 57 · function

```
const T & uba::List::const_iterator::operator *() const
```

Границы Ctags · строки 57–57

```
57 Возвращает static_cast<const Node*>(m_node)->value
```

<a id="sym-1153394"></a>

## uba::List::const_iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 58 · function

```
const T * uba::List::const_iterator::operator ->() const
```

AST · строки 58–58

```
58 Возвращает &static_cast<const Node*>(m_node)->value
```

<a id="sym-1153395"></a>

## uba::List::const_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 59 · function

```
const_iterator & uba::List::const_iterator::operator ++()
```

Границы Ctags · строки 59–59

```
59 Записывает в m_node значение m_node->next
59 Возвращает *this
```

<a id="sym-1153396"></a>

## uba::List::const_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 60 · function

```
const_iterator uba::List::const_iterator::operator ++(int)
```

AST · строки 60–60

```
60 Объявляет — const_iterator t = *this;
60 Записывает в m_node значение m_node->next
60 Возвращает t
```

<a id="sym-1153397"></a>

## uba::List::const_iterator::operator --

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 61 · function

```
const_iterator & uba::List::const_iterator::operator --()
```

Границы Ctags · строки 61–61

```
61 Записывает в m_node значение m_node->prev
61 Возвращает *this
```

<a id="sym-1153398"></a>

## uba::List::const_iterator::operator --

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 62 · function

```
const_iterator uba::List::const_iterator::operator --(int)
```

AST · строки 62–62

```
62 Объявляет — const_iterator t = *this;
62 Записывает в m_node значение m_node->prev
62 Возвращает t
```

<a id="sym-1153399"></a>

## uba::List::const_iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 63 · function

```
bool uba::List::const_iterator::operator ==(const const_iterator & o) const
```

Результат определяет оператор == для левого операнда m_node и правого операнда o.m_node.

AST · строки 63–63

```
63 Возвращает m_node == o.m_node
```

<a id="sym-1153400"></a>

## uba::List::const_iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 64 · function

```
bool uba::List::const_iterator::operator !=(const const_iterator & o) const
```

Результат определяет оператор != для левого операнда m_node и правого операнда o.m_node.

AST · строки 64–64

```
64 Возвращает m_node != o.m_node
```

<a id="sym-1153401"></a>

## uba::List::List

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 68 · function

```
uba::List::List()
```

Передаёт управление init_sentinel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает init_sentinel()
```

<a id="sym-1153402"></a>

## uba::List::List

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 70 · function

```
uba::List::List(const List & o)
```

AST · строки 70–74

```
72 Вызывает init_sentinel()
73 Цикл — for (auto it = o.begin(); it != o.end(); ++it)
73   Вызывает emplace_back(*it)
```

<a id="sym-1153403"></a>

## uba::List::List

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 76 · function

```
uba::List::List(List && o)
```

AST · строки 76–80

```
78 Вызывает init_sentinel()
79 Вызывает swap(o)
```

<a id="sym-1153404"></a>

## uba::List::~List

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 82 · function

```
uba::List::~List()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает clear()
```

<a id="sym-1153405"></a>

## uba::List::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 84 · function

```
List & uba::List::operator =(const List & o)
```

Границы Ctags · строки 84–92

```
86 Если (this != &o)
88   Вызывает clear()
89   Цикл — for (auto it = o.begin(); it != o.end(); ++it)
89     Вызывает emplace_back(*it)
91 Возвращает *this
```

<a id="sym-1153406"></a>

## uba::List::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 94 · function

```
List & uba::List::operator =(List && o)
```

Границы Ctags · строки 94–98

```
96 Если (this != &o)
96   Вызывает clear()
96   Вызывает swap(o)
97 Возвращает *this
```

<a id="sym-1153407"></a>

## uba::List::empty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 100 · function

```
bool uba::List::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 100–100

```
100 Возвращает m_size == 0
```

<a id="sym-1153408"></a>

## uba::List::size

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 101 · function

```
size_type uba::List::size() const
```

AST · строки 101–101

```
101 Возвращает m_size
```

<a id="sym-1153409"></a>

## uba::List::front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 103 · function

```
T & uba::List::front()
```

Границы Ctags · строки 103–103

```
103 Возвращает static_cast<Node*>(m_sentinel.next)->value
```

<a id="sym-1153410"></a>

## uba::List::front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 104 · function

```
const T & uba::List::front() const
```

Границы Ctags · строки 104–104

```
104 Возвращает static_cast<const Node*>(m_sentinel.next)->value
```

<a id="sym-1153411"></a>

## uba::List::back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 105 · function

```
T & uba::List::back()
```

Границы Ctags · строки 105–105

```
105 Возвращает static_cast<Node*>(m_sentinel.prev)->value
```

<a id="sym-1153412"></a>

## uba::List::back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 106 · function

```
const T & uba::List::back() const
```

Границы Ctags · строки 106–106

```
106 Возвращает static_cast<const Node*>(m_sentinel.prev)->value
```

<a id="sym-1153413"></a>

## uba::List::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 108 · function

```
iterator uba::List::begin()
```

Возвращает результат iterator с аргументами m_sentinel.next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает iterator(m_sentinel.next)
```

<a id="sym-1153414"></a>

## uba::List::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 109 · function

```
iterator uba::List::end()
```

Возвращает результат iterator с аргументами &m_sentinel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает iterator(&m_sentinel)
```

<a id="sym-1153415"></a>

## uba::List::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 110 · function

```
const_iterator uba::List::begin() const
```

Возвращает результат const_iterator с аргументами m_sentinel.next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает const_iterator(m_sentinel.next)
```

<a id="sym-1153416"></a>

## uba::List::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 111 · function

```
const_iterator uba::List::end() const
```

Возвращает результат const_iterator с аргументами &m_sentinel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает const_iterator(&m_sentinel)
```

<a id="sym-1153417"></a>

## uba::List::cbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 112 · function

```
const_iterator uba::List::cbegin() const
```

Возвращает результат const_iterator с аргументами m_sentinel.next. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает const_iterator(m_sentinel.next)
```

<a id="sym-1153418"></a>

## uba::List::cend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 113 · function

```
const_iterator uba::List::cend() const
```

Возвращает результат const_iterator с аргументами &m_sentinel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает const_iterator(&m_sentinel)
```

<a id="sym-1153419"></a>

## uba::List::reverse_iterator::reverse_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 119 · prototype

```
uba::List::reverse_iterator::reverse_iterator()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153420"></a>

## uba::List::reverse_iterator::reverse_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 120 · function

```
uba::List::reverse_iterator::reverse_iterator(NodeBase * n)
```

AST · строки 120–120

```
120 Инициализирует — : m_node(n)
120 Пустое тело функции.
```

<a id="sym-1153421"></a>

## uba::List::reverse_iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 121 · function

```
T & uba::List::reverse_iterator::operator *() const
```

Границы Ctags · строки 121–121

```
121 Возвращает static_cast<Node*>(m_node)->value
```

<a id="sym-1153422"></a>

## uba::List::reverse_iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 122 · function

```
T * uba::List::reverse_iterator::operator ->() const
```

AST · строки 122–122

```
122 Возвращает &static_cast<Node*>(m_node)->value
```

<a id="sym-1153423"></a>

## uba::List::reverse_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 123 · function

```
reverse_iterator & uba::List::reverse_iterator::operator ++()
```

Границы Ctags · строки 123–123

```
123 Записывает в m_node значение m_node->prev
123 Возвращает *this
```

<a id="sym-1153424"></a>

## uba::List::reverse_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 124 · function

```
reverse_iterator uba::List::reverse_iterator::operator ++(int)
```

AST · строки 124–124

```
124 Объявляет — reverse_iterator t = *this;
124 Записывает в m_node значение m_node->prev
124 Возвращает t
```

<a id="sym-1153425"></a>

## uba::List::reverse_iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 125 · function

```
bool uba::List::reverse_iterator::operator ==(const reverse_iterator & o) const
```

Результат определяет оператор == для левого операнда m_node и правого операнда o.m_node.

AST · строки 125–125

```
125 Возвращает m_node == o.m_node
```

<a id="sym-1153426"></a>

## uba::List::reverse_iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 126 · function

```
bool uba::List::reverse_iterator::operator !=(const reverse_iterator & o) const
```

Результат определяет оператор != для левого операнда m_node и правого операнда o.m_node.

AST · строки 126–126

```
126 Возвращает m_node != o.m_node
```

<a id="sym-1153427"></a>

## uba::List::rbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 129 · function

```
reverse_iterator uba::List::rbegin()
```

Возвращает результат reverse_iterator с аргументами m_sentinel.prev. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает reverse_iterator(m_sentinel.prev)
```

<a id="sym-1153428"></a>

## uba::List::rend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 130 · function

```
reverse_iterator uba::List::rend()
```

Возвращает результат reverse_iterator с аргументами &m_sentinel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает reverse_iterator(&m_sentinel)
```

<a id="sym-1153429"></a>

## uba::List::clear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 132 · function

```
void uba::List::clear()
```

AST · строки 132–143

```
134 Объявляет — NodeBase* n = m_sentinel.next;
135 Цикл с условием — while (n != &m_sentinel)
137   Объявляет — NodeBase* nx = n->next;
138   Вызывает destroy_node(static_cast<Node*>(n))
139   Записывает в n значение nx
141 Вызывает init_sentinel()
142 Записывает в m_size значение 0
```

<a id="sym-1153430"></a>

## uba::List::emplace_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 146 · function

```
T & uba::List::emplace_back(Args &&...args)
```

Границы Ctags · строки 146–152

```
148 Объявляет — Node* n = create_node(std::forward<Args>(args)...);
149 Вызывает link_before(&m_sentinel, n)
150 Операция — ++m_size
151 Возвращает n->value
```

<a id="sym-1153431"></a>

## uba::List::emplace_front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 155 · function

```
T & uba::List::emplace_front(Args &&...args)
```

Границы Ctags · строки 155–161

```
157 Объявляет — Node* n = create_node(std::forward<Args>(args)...);
158 Вызывает link_before(m_sentinel.next, n)
159 Операция — ++m_size
160 Возвращает n->value
```

<a id="sym-1153432"></a>

## uba::List::push_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 163 · function

```
void uba::List::push_back(const T & v)
```

Передаёт управление emplace_back с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает emplace_back(v)
```

<a id="sym-1153433"></a>

## uba::List::push_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 164 · function

```
void uba::List::push_back(T && v)
```

AST · строки 164–164

```
164 Вызывает emplace_back(std::move(v))
```

<a id="sym-1153434"></a>

## uba::List::push_front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 165 · function

```
void uba::List::push_front(const T & v)
```

Передаёт управление emplace_front с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает emplace_front(v)
```

<a id="sym-1153435"></a>

## uba::List::push_front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 166 · function

```
void uba::List::push_front(T && v)
```

AST · строки 166–166

```
166 Вызывает emplace_front(std::move(v))
```

<a id="sym-1153436"></a>

## uba::List::pop_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 168 · function

```
void uba::List::pop_back()
```

AST · строки 168–175

```
170 Если (m_size == 0)
170   Завершает вызов без значения
171 Объявляет — Node* n = static_cast<Node*>(m_sentinel.prev);
172 Вызывает unlink(n)
173 Вызывает destroy_node(n)
174 Операция — --m_size
```

<a id="sym-1153437"></a>

## uba::List::pop_front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 177 · function

```
void uba::List::pop_front()
```

AST · строки 177–184

```
179 Если (m_size == 0)
179   Завершает вызов без значения
180 Объявляет — Node* n = static_cast<Node*>(m_sentinel.next);
181 Вызывает unlink(n)
182 Вызывает destroy_node(n)
183 Операция — --m_size
```

<a id="sym-1153438"></a>

## uba::List::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 186 · function

```
iterator uba::List::insert(const_iterator pos,const T & v)
```

AST · строки 186–192

```
188 Объявляет — Node* n = create_node(v);
189 Вызывает link_before(const_cast<NodeBase*>(pos.m_node), n)
190 Операция — ++m_size
191 Возвращает iterator(n)
```

<a id="sym-1153439"></a>

## uba::List::emplace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 196 · function

```
iterator uba::List::emplace(const_iterator pos,Args &&...args)
```

AST · строки 196–202

```
198 Объявляет — Node* n = create_node(std::forward<Args>(args)...);
199 Вызывает link_before(const_cast<NodeBase*>(pos.m_node), n)
200 Операция — ++m_size
201 Возвращает iterator(n)
```

<a id="sym-1153440"></a>

## uba::List::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 204 · function

```
iterator uba::List::insert(const_iterator pos,T && v)
```

AST · строки 204–210

```
206 Объявляет — Node* n = create_node(std::move(v));
207 Вызывает link_before(const_cast<NodeBase*>(pos.m_node), n)
208 Операция — ++m_size
209 Возвращает iterator(n)
```

<a id="sym-1153441"></a>

## uba::List::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 212 · function

```
iterator uba::List::erase(const_iterator pos)
```

AST · строки 212–220

```
214 Объявляет — NodeBase* target = const_cast<NodeBase*>(pos.m_node);
215 Объявляет — NodeBase* nx = target->next;
216 Вызывает unlink(target)
217 Вызывает destroy_node(static_cast<Node*>(target))
218 Операция — --m_size
219 Возвращает iterator(nx)
```

<a id="sym-1153442"></a>

## uba::List::swap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 222 · function

```
void uba::List::swap(List & o)
```

AST · строки 222–251

```
227 Объявляет — NodeBase* thisFirst = m_sentinel.next;
228 Объявляет — NodeBase* thisLast = m_sentinel.prev;
229 Объявляет — NodeBase* otherFirst = o.m_sentinel.next;
230 Объявляет — NodeBase* otherLast = o.m_sentinel.prev;
231 Объявляет — bool thisEmpty = (thisFirst == &m_sentinel);
232 Объявляет — bool otherEmpty = (otherFirst == &o.m_sentinel);
234 Если (otherEmpty)
234   Вызывает init_sentinel()
235 Иначе
237   Записывает в m_sentinel.next значение otherFirst
238   Записывает в m_sentinel.prev значение otherLast
239   Записывает в otherFirst->prev значение &m_sentinel
240   Записывает в otherLast->next значение &m_sentinel
242 Если (thisEmpty)
242   Вызывает o.init_sentinel()
243 Иначе
245   Записывает в o.m_sentinel.next значение thisFirst
246   Записывает в o.m_sentinel.prev значение thisLast
247   Записывает в thisFirst->prev значение &o.m_sentinel
248   Записывает в thisLast->next значение &o.m_sentinel
250 Объявляет — size_type ts = m_size;
250 Записывает в m_size значение o.m_size
250 Записывает в o.m_size значение ts
```

<a id="sym-1153443"></a>

## uba::List::init_sentinel

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 254 · function

```
void uba::List::init_sentinel()
```

AST · строки 254–254

```
254 Записывает в m_sentinel.prev значение &m_sentinel
254 Записывает в m_sentinel.next значение &m_sentinel
```

<a id="sym-1153444"></a>

## uba::List::create_node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 257 · function

```
Node * uba::List::create_node(Args &&...args)
```

AST · строки 257–262

```
259 Объявляет — Node* n = (Node*)m_alloc.Allocate(sizeof(Node), alignof(Node));
260 Операция — new (n) Node(std::forward<Args>(args)...)
261 Возвращает n
```

<a id="sym-1153445"></a>

## uba::List::destroy_node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 264 · function

```
void uba::List::destroy_node(Node * n)
```

AST · строки 264–268

```
266 Вызывает n->~Node()
267 Вызывает m_alloc.Deallocate(n, sizeof(Node), alignof(Node))
```

<a id="sym-1153446"></a>

## uba::List::link_before

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 270 · function

```
void uba::List::link_before(NodeBase * pos,NodeBase * n)
```

AST · строки 270–276

```
272 Записывает в n->prev значение pos->prev
273 Записывает в n->next значение pos
274 Записывает в pos->prev->next значение n
275 Записывает в pos->prev значение n
```

<a id="sym-1153447"></a>

## uba::List::unlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaList.h, строка 278 · function

```
void uba::List::unlink(NodeBase * n)
```

AST · строки 278–282

```
280 Записывает в n->prev->next значение n->next
281 Записывает в n->next->prev значение n->prev
```

<a id="sym-1153448"></a>

## uba::IsKnownSystemFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMacBinDependencyParser.h, строка 23 · function

```
bool uba::IsKnownSystemFile(const tchar * fileName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1153449"></a>

## uba::ParseBinary

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMacBinDependencyParser.h, строка 28 · function

```
bool uba::ParseBinary(const StringView & filePath,const StringView & originalPath,BinaryInfo & outInfo,const Function<void (const tchar * import,bool isKnown,const char * const * loaderPaths)> & func,StringBufferBase & outError)
```

AST · строки 28–149

```
30 Объявляет — int fd = TRUE_WRAPPER(open)(filePath.data, O_RDONLY);
31 Если (fd == -1)
33   Вызывает outError.Appendf("Open failed for file %s", filePath.data)
34   Возвращает false
36 Объявляет — auto closeFileHandle = MakeGuard([&]() { TRUE_WRAPPER(close)(fd); });
37 Объявляет — struct stat sb;
38 Если (TRUE_WRAPPER(fstat)(fd, &sb) == -1)
40   Вызывает outError.Appendf("Stat failed for file %s", filePath.data)
41   Возвращает false
43 Объявляет — u32 fileSize = Min(u32(sb.st_size), 1024u*1024u);
45 Объявляет — auto mem = (u8*)TRUE_WRAPPER(mmap)(nullptr, fileSize, PROT_READ, MAP_PRIVATE, fd, 0);
46 Если (mem == MAP_FAILED)
48   Вызывает outError.Appendf("Mmap failed for file %s", filePath.data)
49   Возвращает false
51 Объявляет — auto unmap = MakeGuard([&]() { TRUE_WRAPPER(munmap)(mem, fileSize); });
53 Объявляет — StringView fileName = originalPath.GetFileName();
55 Объявляет — const char* libs[1024];
56 Объявляет — u32 libsCount = 0;
58 Объявляет — const char* loaderPaths[256];
59 Объявляет — u32 loaderPathsCount = 0;
61 Объявляет — auto handleHeader = [&](u32 offset) { u8* memIt = mem + offset; u32 magic = *(const u32*)memIt; UBA_ASSERT(magic == MH_MAGIC_64); if (magic != MH_MAGIC_64) return true; auto& mh = *(mach_header_64*)memIt; memIt += sizeof(mach_header_64); for (u32 i = 0; i < mh.ncmds; i++) { auto& lc = *(load_command*)memIt; auto g = MakeGuard([&]() { memIt += lc.cmdsize; }); if (lc.cmd ==0x24) // LC_VERSION_MIN_MAXOSX { struct version_min_command { u32 cmd; u32 cmdsize; u32 version; u32 sdk; }; auto& version = *(version_min_command*)memIt; outInfo.minVersion = version.version; continue; } if (lc.cmd == LC_BUILD_VERSION) { auto& version = *(build_version_command*)memIt; outInfo.minVersion = version.minos; continue; } if (lc.cmd != LC_LOAD_DYLIB && lc.cmd != LC_RPATH) // && lc.cmd != LC_LOAD_WEAK_DYLIB continue; auto& cmdData = *(dylib_command*)memIt; u32 nameOffset = cmdData.dylib.name.offset; if (nameOffset >= lc.cmdsize) continue; auto name = ToView((const char*)(memIt + nameOffset)); if (*name.data != '@') continue; name = name.Skip(1); if (name.StartsWith("rpath/")) { auto importFile = name.Skip(6); if (!importFile.EndsWith(".dylib")) { outError.Appendf("Found @rpath in binary %s that did not end with .dylib (%s)", filePath.data, importFile.data); return false; } if (fileName.Equals(importFile)) continue; libs[libsCount++] = importFile.data; } else if (name.StartsWith("executable_path/")) { auto executablePath = name.Skip(16).data; if (*executablePath != 0) loaderPaths[loaderPathsCount++] = executablePath; } else if (name.StartsWith("loader_path/")) { loaderPaths[loaderPathsCount++] = name.Skip(12).data; } } return true; };
125 Объявляет — u32 magic = *(const u32*)mem;
126 Если (magic == FAT_CIGAM || magic == FAT_MAGIC)
128   Объявляет — u8* memIt = mem;
129   Объявляет — auto& fh = *(fat_header*)memIt;
130   Обновляет memIt операцией += с sizeof(fat_header)
131   Цикл — for (u32 i = 0, e = ntohl(fh.nfat_arch); i<e; i++)
133     Объявляет — auto& arch = *(fat_arch_64*)memIt;
134     Обновляет memIt операцией += с sizeof(fat_arch_64)
135     Объявляет — u32 offset = ntohl(arch.offset);
136     Объявляет — u32 cputype = ntohl(arch.cputype);
137     Если (cputype == CPU_TYPE_X86_64 || cputype == CPU_TYPE_ARM64)
138       Если (!handleHeader(offset))
139         Возвращает false
142 Иначе
142   Если (!handleHeader(0))
143     Возвращает false
145 Записывает в loaderPaths[loaderPathsCount] значение nullptr
146 Цикл — for (u32 i=0; i!=libsCount; ++i)
147   Вызывает func(libs[i], false, loaderPaths)
148 Возвращает true
```

<a id="sym-1153450"></a>

## uba::ParseBinary::__anon8f6ae8540102

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMacBinDependencyParser.h, строка 36 · function

```
uba::ParseBinary::__anon8f6ae8540102()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [&]
36 Вызывает TRUE_WRAPPER(close)(fd)
```

<a id="sym-1153451"></a>

## uba::ParseBinary::__anon8f6ae8540202

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMacBinDependencyParser.h, строка 51 · function

```
uba::ParseBinary::__anon8f6ae8540202()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [&]
51 Вызывает TRUE_WRAPPER(munmap)(mem, fileSize)
```

<a id="sym-1153452"></a>

## uba::ParseBinary::__anon8f6ae8540302

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMacBinDependencyParser.h, строка 62 · function

```
uba::ParseBinary::__anon8f6ae8540302(u32 offset)
```

Лямбда AST · строки 62–123

```
61 Захват лямбды — [&]
63 Объявляет — u8* memIt = mem + offset;
64 Объявляет — u32 magic = *(const u32*)memIt;
65 Вызывает UBA_ASSERT(magic == MH_MAGIC_64)
66 Если (magic != MH_MAGIC_64)
67   Возвращает true
68 Объявляет — auto& mh = *(mach_header_64*)memIt;
69 Обновляет memIt операцией += с sizeof(mach_header_64)
70 Цикл — for (u32 i = 0; i < mh.ncmds; i++)
72   Объявляет — auto& lc = *(load_command*)memIt;
73   Объявляет — auto g = MakeGuard([&]() { memIt += lc.cmdsize; });
75   Если (lc.cmd ==0x24)
77     Операция — struct version_min_command { u32 cmd; u32 cmdsize; u32 version; u32 sdk; }
78     Объявляет — auto& version = *(version_min_command*)memIt;
79     Записывает в outInfo.minVersion значение version.version
80     Переходит к следующей итерации — continue;
82   Если (lc.cmd == LC_BUILD_VERSION)
84     Объявляет — auto& version = *(build_version_command*)memIt;
85     Записывает в outInfo.minVersion значение version.minos
86     Переходит к следующей итерации — continue;
89   Если (lc.cmd != LC_LOAD_DYLIB && lc.cmd != LC_RPATH)
90     Переходит к следующей итерации — continue;
91   Объявляет — auto& cmdData = *(dylib_command*)memIt;
92   Объявляет — u32 nameOffset = cmdData.dylib.name.offset;
93   Если (nameOffset >= lc.cmdsize)
94     Переходит к следующей итерации — continue;
95   Объявляет — auto name = ToView((const char*)(memIt + nameOffset));
96   Если (*name.data != '@')
97     Переходит к следующей итерации — continue;
98   Записывает в name значение name.Skip(1)
99   Если (name.StartsWith("rpath/"))
101     Объявляет — auto importFile = name.Skip(6);
102     Если (!importFile.EndsWith(".dylib"))
104       Вызывает outError.Appendf("Found @rpath in binary %s that did not end with .dylib (%s)", filePath.data, importFile.data)
105       Возвращает false
107     Если (fileName.Equals(importFile))
108       Переходит к следующей итерации — continue;
109     Записывает в libs[libsCount++] значение importFile.data
111   Иначе
111     Если (name.StartsWith("executable_path/"))
113       Объявляет — auto executablePath = name.Skip(16).data;
114       Если (*executablePath != 0)
115         Записывает в loaderPaths[loaderPathsCount++] значение executablePath
117     Иначе
117       Если (name.StartsWith("loader_path/"))
119         Записывает в loaderPaths[loaderPathsCount++] значение name.Skip(12).data
122 Возвращает true
```

<a id="sym-1153453"></a>

## uba::ParseBinary::__anon8f6ae8540302::__anon8f6ae8540402

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMacBinDependencyParser.h, строка 73 · function

```
uba::ParseBinary::__anon8f6ae8540302::__anon8f6ae8540402()
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [&]
73 Обновляет memIt операцией += с lc.cmdsize
```

<a id="sym-1153454"></a>

## uba::AlignUp

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 25 · function

```
T uba::AlignUp(T arg,uintptr_t alignment)
```

AST · строки 25–25

```
25 Возвращает T(((uintptr_t)arg+(alignment-1)) & ~(alignment-1))
```

<a id="sym-1153455"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 31 · prototype

```
uba::Allocator::Allocator()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153456"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 32 · prototype

```
uba::Allocator::Allocator(const Allocator & o)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153457"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 33 · prototype

```
uba::Allocator::Allocator(Allocator && o)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153458"></a>

## uba::Allocator::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 34 · prototype

```
Allocator & uba::Allocator::operator =(const Allocator & o)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1153459"></a>

## uba::Allocator::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 35 · prototype

```
Allocator & uba::Allocator::operator =(Allocator && o)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1153460"></a>

## uba::Allocator::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 36 · function

```
void * uba::Allocator::Allocate(u64 size,u64 align)
```

Возвращает результат mi_malloc_aligned с аргументами size, align. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает mi_malloc_aligned(size, align)
```

<a id="sym-1153461"></a>

## uba::Allocator::Deallocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 37 · function

```
void uba::Allocator::Deallocate(void * p,u64 size,u64 align)
```

Передаёт управление mi_free_size_aligned с аргументами p, size, align. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает mi_free_size_aligned(p, size, align)
```

<a id="sym-1153462"></a>

## uba::Allocator::TryGrowInPlace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 38 · function

```
bool uba::Allocator::TryGrowInPlace(void * p,u64,u64 newSize)
```

AST · строки 38–38

```
38 Возвращает mi_expand(p, newSize) != nullptr
```

<a id="sym-1153463"></a>

## uba::StubAllocatorAllocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 41 · prototype

```
void * uba::StubAllocatorAllocate(u64 bytes,u64 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153464"></a>

## uba::StubAllocatorFree

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 42 · prototype

```
void uba::StubAllocatorFree(void * p,u64 bytes,u64 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153465"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 45 · prototype

```
uba::Allocator::Allocator()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153466"></a>

## uba::Allocator::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 46 · function

```
void * uba::Allocator::Allocate(u64 size,u64 align)
```

Возвращает результат StubAllocatorAllocate с аргументами size, align. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает StubAllocatorAllocate(size, align)
```

<a id="sym-1153467"></a>

## uba::Allocator::Deallocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 47 · function

```
void uba::Allocator::Deallocate(void * p,u64 size,u64 align)
```

Передаёт управление StubAllocatorFree с аргументами p, size, align. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает StubAllocatorFree(p, size, align)
```

<a id="sym-1153468"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 52 · prototype

```
uba::Allocator::Allocator()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153469"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 53 · prototype

```
uba::Allocator::Allocator(const Allocator & o)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153470"></a>

## uba::Allocator::Allocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 54 · prototype

```
uba::Allocator::Allocator(Allocator && o)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153471"></a>

## uba::Allocator::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 55 · prototype

```
Allocator & uba::Allocator::operator =(const Allocator & o)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1153472"></a>

## uba::Allocator::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 56 · prototype

```
Allocator & uba::Allocator::operator =(Allocator && o)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1153473"></a>

## uba::Allocator::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 57 · function

```
void * uba::Allocator::Allocate(u64 size,u64 align)
```

AST · строки 57–65

```
62 Если (align <= sizeof(void*))
63   Возвращает malloc(size)
64 Возвращает aligned_alloc(align, (size + align - 1) & ~(align - 1))
```

<a id="sym-1153474"></a>

## uba::Allocator::Deallocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 66 · function

```
void uba::Allocator::Deallocate(void * p,u64 size,u64 align)
```

Передаёт управление free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает free(p)
```

<a id="sym-1153475"></a>

## uba::Allocator::TryGrowInPlace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 67 · function

```
bool uba::Allocator::TryGrowInPlace(void * p,u64,u64 newSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1153476"></a>

## uba::MemoryBlock::MemoryBlock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 73 · prototype

```
uba::MemoryBlock::MemoryBlock(const tchar * name_,u64 reserveSize_,void * baseAddress_=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153477"></a>

## uba::MemoryBlock::MemoryBlock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 74 · prototype

```
uba::MemoryBlock::MemoryBlock(const tchar * name_,u8 * baseAddress_=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153478"></a>

## uba::MemoryBlock::~MemoryBlock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 75 · prototype

```
uba::MemoryBlock::~MemoryBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153479"></a>

## uba::MemoryBlock::Init

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 76 · prototype

```
bool uba::MemoryBlock::Init(u64 reserveSize_,void * baseAddress_=nullptr,bool useHugePages=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153480"></a>

## uba::MemoryBlock::Deinit

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 77 · prototype

```
void uba::MemoryBlock::Deinit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153481"></a>

## uba::MemoryBlock::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 78 · prototype

```
void * uba::MemoryBlock::Allocate(u64 bytes,u64 alignment,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153482"></a>

## uba::MemoryBlock::AllocateNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 79 · prototype

```
void * uba::MemoryBlock::AllocateNoLock(u64 bytes,u64 alignment,const tchar * hint,bool lockMemory=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153483"></a>

## uba::MemoryBlock::CommitNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 80 · prototype

```
void * uba::MemoryBlock::CommitNoLock(u64 bytes,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153484"></a>

## uba::MemoryBlock::TryGrowTail

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 84 · prototype

```
bool uba::MemoryBlock::TryGrowTail(void * p,u64 oldBytes,u64 newBytes)
```

Комментарий исходника

```
Grow the allocation ending at (p + oldBytes) to newBytes in place. Only succeeds if
that allocation sits at the current bump tail; otherwise returns false and the caller
must allocate + copy. Used by Vector::reserve to avoid the copy when growing alone.
```

<a id="sym-1153485"></a>

## uba::MemoryBlock::TryGrowTailNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 85 · prototype

```
bool uba::MemoryBlock::TryGrowTailNoLock(void * p,u64 oldBytes,u64 newBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153486"></a>

## uba::MemoryBlock::Free

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 86 · prototype

```
void uba::MemoryBlock::Free(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153487"></a>

## uba::MemoryBlock::Strdup

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 87 · prototype

```
StringView uba::MemoryBlock::Strdup(const StringView & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153488"></a>

## uba::MemoryBlock::Strdup

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 88 · prototype

```
tchar * uba::MemoryBlock::Strdup(const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153489"></a>

## uba::MemoryBlock::Swap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 89 · prototype

```
void uba::MemoryBlock::Swap(MemoryBlock & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153490"></a>

## uba::GrowingAllocator::GrowingAllocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 102 · function

```
uba::GrowingAllocator::GrowingAllocator(MemoryBlock & block)
```

AST · строки 102–102

```
102 Инициализирует — : m_block(&block)
102 Пустое тело функции.
```

<a id="sym-1153491"></a>

## uba::GrowingAllocator::GrowingAllocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 103 · function

```
uba::GrowingAllocator::GrowingAllocator(const GrowingAllocator & o)
```

AST · строки 103–103

```
103 Инициализирует — : m_block(o.m_block)
103 Пустое тело функции.
```

<a id="sym-1153492"></a>

## uba::GrowingAllocator::GrowingAllocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 104 · function

```
uba::GrowingAllocator::GrowingAllocator(GrowingAllocator && o)
```

AST · строки 104–104

```
104 Инициализирует — : m_block(o.m_block)
104 Пустое тело функции.
```

<a id="sym-1153493"></a>

## uba::GrowingAllocator::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 105 · function

```
void * uba::GrowingAllocator::Allocate(u64 size,u64 align)
```

AST · строки 105–105

```
105 Возвращает m_block->Allocate(size, align, TC("GrowingAllocator"))
```

<a id="sym-1153494"></a>

## uba::GrowingAllocator::Deallocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 106 · function

```
void uba::GrowingAllocator::Deallocate(void * p,u64 size,u64 align)
```

AST · строки 106–106

```
106 Операция — (void)size
106 Операция — (void)align
106 Вызывает m_block->Free(p)
```

<a id="sym-1153495"></a>

## uba::GrowingAllocator::TryGrowInPlace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 107 · function

```
bool uba::GrowingAllocator::TryGrowInPlace(void * p,u64 oldSize,u64 newSize)
```

Возвращает результат m_block->TryGrowTail с аргументами p, oldSize, newSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает m_block->TryGrowTail(p, oldSize, newSize)
```

<a id="sym-1153496"></a>

## uba::GrowingAllocatorNoLock::GrowingAllocatorNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 113 · function

```
uba::GrowingAllocatorNoLock::GrowingAllocatorNoLock(MemoryBlock * block)
```

AST · строки 113–113

```
113 Инициализирует — : m_block(block)
113 Пустое тело функции.
```

<a id="sym-1153497"></a>

## uba::GrowingAllocatorNoLock::GrowingAllocatorNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 114 · function

```
uba::GrowingAllocatorNoLock::GrowingAllocatorNoLock(const GrowingAllocatorNoLock & o)
```

AST · строки 114–114

```
114 Инициализирует — : m_block(o.m_block)
114 Пустое тело функции.
```

<a id="sym-1153498"></a>

## uba::GrowingAllocatorNoLock::GrowingAllocatorNoLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 115 · function

```
uba::GrowingAllocatorNoLock::GrowingAllocatorNoLock(GrowingAllocatorNoLock && o)
```

AST · строки 115–115

```
115 Инициализирует — : m_block(o.m_block)
115 Пустое тело функции.
```

<a id="sym-1153499"></a>

## uba::GrowingAllocatorNoLock::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 116 · function

```
void * uba::GrowingAllocatorNoLock::Allocate(u64 size,u64 align)
```

AST · строки 116–116

```
116 Возвращает m_block->AllocateNoLock(size, align, TC("GrowingAllocator"))
```

<a id="sym-1153500"></a>

## uba::GrowingAllocatorNoLock::Deallocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 117 · function

```
void uba::GrowingAllocatorNoLock::Deallocate(void * p,u64 size,u64 align)
```

AST · строки 117–117

```
117 Операция — (void)p
117 Операция — (void)size
117 Операция — (void)align
```

<a id="sym-1153501"></a>

## uba::GrowingAllocatorNoLock::TryGrowInPlace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 118 · function

```
bool uba::GrowingAllocatorNoLock::TryGrowInPlace(void * p,u64 oldSize,u64 newSize)
```

Возвращает результат m_block->TryGrowTailNoLock с аргументами p, oldSize, newSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает m_block->TryGrowTailNoLock(p, oldSize, newSize)
```

<a id="sym-1153502"></a>

## uba::BlockAllocator::BlockAllocator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 126 · function

```
uba::BlockAllocator::BlockAllocator(MemoryBlock & memory)
```

AST · строки 126–128

```
126 Инициализирует — : m_memory(memory)
127 Пустое тело функции.
```

<a id="sym-1153503"></a>

## uba::BlockAllocator::Allocate

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 130 · function

```
void * uba::BlockAllocator::Allocate()
```

AST · строки 130–141

```
132 Вызывает SCOPED_FUTEX(m_lock, lock)
133 Если (m_nextFree)
135   Объявляет — void* ptr = (void*)m_nextFree;
136   Записывает в m_nextFree значение *(u64*)m_nextFree
137   Возвращает ptr
139 Объявляет — void* mem = m_memory.Allocate(sizeof(Type), alignof(Type), TC("BlockAllocator"));
140 Возвращает mem
```

<a id="sym-1153504"></a>

## uba::BlockAllocator::Free

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 143 · function

```
void uba::BlockAllocator::Free(void * mem)
```

AST · строки 143–151

```
145 Ветка препроцессора — #if UBA_DEBUG
146   Вызывает memset(mem, 0xFE, sizeof(Type))
148 Вызывает SCOPED_FUTEX(m_lock, lock)
149 Записывает в *(u64*)mem значение m_nextFree
150 Записывает в m_nextFree значение u64(mem)
```

<a id="sym-1153505"></a>

## uba::HexToByte

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 158 · function

```
u8 uba::HexToByte(tchar c)
```

AST · строки 158–164

```
160 Если (c >= '0' && c <= '9')
160   Возвращает u8(c - '0')
161 Иначе
161   Если (c >= 'a' && c <= 'f')
161     Возвращает u8(c - 'a' + 10)
162   Иначе
162     Если (c >= 'A' && c <= 'F')
162       Возвращает u8(c - 'A' + 10)
163     Иначе
163       Возвращает 0
```

<a id="sym-1153506"></a>

## uba::ValueToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 168 · function

```
u32 uba::ValueToString(tchar * out,int capacity,u64 value)
```

AST · строки 168–182

```
170 Операция — (void)capacity
171 Объявляет — tchar* it = out;
172 Цикл — for (int i=0;i!=8;++i)
174   Записывает в *it++ значение g_hexChars[(value >> 4) & 0xf]
175   Записывает в *it++ значение g_hexChars[value & 0xf]
176   Записывает в value значение value >> 8
177   Если (!value)
178     Выходит из ближайшего цикла или switch — break;
180 Записывает в *it значение 0
181 Возвращает u32(it - out)
```

<a id="sym-1153507"></a>

## uba::StringToValue

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 185 · function

```
u64 uba::StringToValue(const tchar * str,u64 len)
```

AST · строки 185–197

```
187 Объявляет — u64 v = 0;
188 Объявляет — const tchar* pos = str + len;
189 Цикл с условием — while (pos != str)
191   Объявляет — u8 b = HexToByte(*--pos);
192   Объявляет — u8 a = HexToByte(*--pos);
193   Записывает в v значение u64(v << 8) | u64(a << 4 | b)
196 Возвращает v
```

<a id="sym-1153508"></a>

## uba::StringToValue2

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 199 · function

```
u64 uba::StringToValue2(const tchar * str,u64 len)
```

AST · строки 199–211

```
201 Объявляет — u64 v = 0;
202 Объявляет — const tchar* pos = str;
203 Цикл с условием — while (*pos)
205   Объявляет — u8 a = HexToByte(*pos++);
206   Объявляет — u8 b = HexToByte(*pos++);
207   Записывает в v значение u64(v << 8) | u64(a << 4 | b)
210 Возвращает v
```

<a id="sym-1153509"></a>

## uba::StringToValueBase62

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 215 · function

```
u64 uba::StringToValueBase62(const tchar * str,u64 len)
```

AST · строки 215–232

```
217 Объявляет — u64 result = 0;
218 Объявляет — const tchar* it = str;
219 Объявляет — const tchar* end = it + len;
220 Цикл с условием — while (it != end)
222   Объявляет — tchar c = *it++;
223   Обновляет result операцией *= с 62
224   Если ('0' <= c && c <= '9')
225     Обновляет result операцией += с c - '0'
226   Иначе
226     Если ('A' <= c && c <= 'Z')
227       Обновляет result операцией += с c - 'A' + 10
228     Иначе
229       Обновляет result операцией += с c - 'a' + 36
231 Возвращает result
```

<a id="sym-1153510"></a>

## uba::RoundUpPow2

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 234 · function

```
u32 uba::RoundUpPow2(u64 value)
```

AST · строки 234–245

```
236 Объявляет — u32 v = u32(value);
237 Операция — v--
238 Обновляет v операцией |= с v >> 1
239 Обновляет v операцией |= с v >> 2
240 Обновляет v операцией |= с v >> 4
241 Обновляет v операцией |= с v >> 8
242 Обновляет v операцией |= с v >> 16
243 Операция — v++
244 Возвращает v
```

<a id="sym-1153511"></a>

## uba::SupportsHugePages

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 247 · prototype

```
bool uba::SupportsHugePages()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153512"></a>

## uba::GetHugePageCount

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaMemory.h, строка 248 · prototype

```
u64 uba::GetHugePageCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153513"></a>

## uba::ParkingLot::Private::Wait

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 35 · prototype

```
UBA_API WaitState uba::ParkingLot::Private::Wait(const void * address,bool (* canWait)(void *),void * canWaitContext,void (* beforeWait)(void *),void * beforeWaitContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153514"></a>

## uba::ParkingLot::Private::WaitFor

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 36 · prototype

```
UBA_API WaitState uba::ParkingLot::Private::WaitFor(const void * address,bool (* canWait)(void *),void * canWaitContext,void (* beforeWait)(void *),void * beforeWaitContext,u32 waitTimeMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153515"></a>

## uba::ParkingLot::Private::WakeOne

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 37 · prototype

```
UBA_API void uba::ParkingLot::Private::WakeOne(const void * address,u64 (* onWakeState)(void *,WakeState),void * onWakeStateContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153516"></a>

## uba::ParkingLot::Wait

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 41 · function

```
WaitState uba::ParkingLot::Wait(const void * address,FunctionWithContext<bool ()> canWait,FunctionWithContext<void ()> beforeWait)
```

AST · строки 41–44

```
43 Возвращает Private::Wait(address, canWait.GetFunction(), canWait.GetContext(), beforeWait.GetFunction(), beforeWait.GetContext())
```

<a id="sym-1153517"></a>

## uba::ParkingLot::WaitFor

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 47 · function

```
WaitState uba::ParkingLot::WaitFor(const void * address,FunctionWithContext<bool ()> canWait,FunctionWithContext<void ()> beforeWait,u32 waitTimeMs)
```

AST · строки 47–50

```
49 Возвращает Private::WaitFor(address, canWait.GetFunction(), canWait.GetContext(), beforeWait.GetFunction(), beforeWait.GetContext(), waitTimeMs)
```

<a id="sym-1153518"></a>

## uba::ParkingLot::WakeOne

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 53 · function

```
void uba::ParkingLot::WakeOne(const void * address,FunctionWithContext<u64 (WakeState)> onWakeState)
```

AST · строки 53–56

```
55 Возвращает Private::WakeOne(address, onWakeState.GetFunction(), onWakeState.GetContext())
```

<a id="sym-1153519"></a>

## uba::ParkingLot::WakeOne

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 59 · prototype

```
UBA_API WakeState uba::ParkingLot::WakeOne(const void * address)
```

Комментарий исходника

```
Wake one thread from the queue of threads waiting on the address.
```

<a id="sym-1153520"></a>

## uba::ParkingLot::WakeMultiple

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 62 · prototype

```
UBA_API u32 uba::ParkingLot::WakeMultiple(const void * address,u32 wakeCount)
```

Комментарий исходника

```
Wake up to wakeCount threads from the queue of threads waiting on the address.
```

<a id="sym-1153521"></a>

## uba::ParkingLot::WakeAll

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 65 · prototype

```
UBA_API u32 uba::ParkingLot::WakeAll(const void * address)
```

Комментарий исходника

```
Wake all threads from the queue of threads waiting on the address.
```

<a id="sym-1153522"></a>

## uba::ParkingLot::WordMutex::WordMutex

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 76 · prototype

```
uba::ParkingLot::WordMutex::WordMutex()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153523"></a>

## uba::ParkingLot::WordMutex::WordMutex

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 78 · prototype

```
uba::ParkingLot::WordMutex::WordMutex(const WordMutex &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153524"></a>

## uba::ParkingLot::WordMutex::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 79 · prototype

```
WordMutex & uba::ParkingLot::WordMutex::operator =(const WordMutex &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153525"></a>

## uba::ParkingLot::WordMutex::TryEnter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 81 · prototype

```
bool uba::ParkingLot::WordMutex::TryEnter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153526"></a>

## uba::ParkingLot::WordMutex::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 82 · prototype

```
void uba::ParkingLot::WordMutex::Enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153527"></a>

## uba::ParkingLot::WordMutex::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 83 · prototype

```
void uba::ParkingLot::WordMutex::Leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153528"></a>

## uba::ParkingLot::WordMutex::EnterSlow

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 86 · prototype

```
void uba::ParkingLot::WordMutex::EnterSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153529"></a>

## uba::ParkingLot::WordMutex::LeaveSlow

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaParkingLot.h, строка 87 · prototype

```
void uba::ParkingLot::WordMutex::LeaveSlow(u64 currentState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153530"></a>

## uba::GetLongPathNameW

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 11 · prototype

```
u32 uba::GetLongPathNameW(const tchar * lpszShortPath,tchar * lpszLongPath,u32 cchBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153531"></a>

## uba::IsUncPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 15 · function

```
bool uba::IsUncPath(const tchar * path)
```

AST · строки 15–15

```
15 Возвращает IsWindows ? (path[0] == '\\' && path[1] == '\\') : false
```

<a id="sym-1153532"></a>

## uba::IsUncPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 16 · function

```
bool uba::IsUncPath(StringView path)
```

Возвращает результат IsUncPath с аргументами path.data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает IsUncPath(path.data)
```

<a id="sym-1153533"></a>

## uba::FixPath2

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 18 · function

```
bool uba::FixPath2(const tchar * fileName,u32 fileNameLen,const tchar * workingDir,u64 workingDirCharLen,tchar * buffer,u64 bufferCharCapacity,u32 * outBufferCharLen)
```

AST · строки 18–380

```
20 Записывает в buffer[1] значение 0
21 Вызывает UBA_ASSERT(fileName)
22 Вызывает UBA_ASSERTF(workingDir == nullptr || !*workingDir || workingDir[workingDirCharLen-1] == PathSeparator, TC("WorkingDir needs to end with path separator"))
24 Ветка препроцессора — #if PLATFORM_WINDOWS
26   Если (fileNameLen == ~0u)
27     Записывает в fileNameLen значение TStrlen(fileName)
29   Объявляет — const tchar* read = fileName;
30   Объявляет — tchar* write = buffer;
32   Объявляет — tchar lastLastChar = 0;
33   Объявляет — tchar lastChar = 0;
34   Объявляет — bool hasDotBeforeSlash = false;
35   Объявляет — bool hasDotDot = false;
36   Объявляет — bool seenNonBackslash = false;
38   Если (fileName[0] == '\"')
40     Операция — ++read
41     Операция — --fileNameLen
44   Объявляет — StringBuffer<1024> fullName;
45   Цикл с условием — while (true)
47     Объявляет — tchar temp[1024];
48     Если (read == fullName.data)
50       Вызывает TStrcpy_s(temp, sizeof_array(temp), read)
51       Записывает в read значение temp
54     Объявляет — StringView sv(read, fileNameLen);
55     Объявляет — u32 tildePos;
56     Если (!sv.Contains('~', &tildePos))
57       Выходит из ближайшего цикла или switch — break;
60     Объявляет — StringView tilde = sv.Skip(tildePos);
61     Объявляет — u32 backslashAfterTilde = tilde.count;
62     Объявляет — bool hasBackslashAfterTilde = tilde.Contains('\\', &backslashAfterTilde);
64     Вызывает fullName.Clear().Append(sv.data, tildePos + backslashAfterTilde)
65     Объявляет — u32 len = Local_GetLongPathNameW(fullName.data, fullName.data, sizeof_array(fullName));
66     Если (!len)
68       Если (outBufferCharLen)
69         Записывает в *outBufferCharLen значение 0
70       Возвращает false
72     Записывает в fullName.count значение len
73     Если (hasBackslashAfterTilde)
74       Вызывает fullName.Append(tilde.Skip(backslashAfterTilde))
75     Записывает в read значение fullName.data
76     Записывает в fileNameLen значение fullName.count
79   Если (read[0] == '\\')
81     Объявляет — const tchar* prevRead = read;
82     Если (read[1] == '\\')
84       Если (read[2] == '?' && read[3] == '\\')
85         Обновляет read операцией += с 4
86       Иначе
86         Если (read[2] == '.' && read[3] == '\\')
88           Если (read[5] != ':')
90             Вызывает UBA_ASSERT(false)
91             Записывает в *write++ значение '\\'
92             Записывает в *write++ значение '\\'
93             Записывает в *write++ значение '.'
94             Записывает в *write++ значение '\\'
96           Обновляет read операцией += с 4
99     Иначе
99       Если (read[1] == '?' && read[2] == '?' && read[3] == '\\')
101         Обновляет read операцией += с 4
102         Если (read[0] == 'U' && read[1] == 'N' && read[2] == 'C')
104           Записывает в *write++ значение '\\'
105           Обновляет read операцией += с 3
108     Обновляет fileNameLen операцией -= с u32(read - prevRead)
111   Объявляет — bool isAbsolute = false;
113   Объявляет — const tchar* readEnd = read + fileNameLen;
114   Цикл с условием — while (read < readEnd)
116     Объявляет — tchar c = *read++;
117     Если (!c)
118       Выходит из ближайшего цикла или switch — break;
120     Если (c == '/')
121       Записывает в c значение '\\'
122     Иначе
122       Если (c == '\"')
124         Записывает в *write значение 0
125         Выходит из ближайшего цикла или switch — break;
127       Иначе
127         Если (c == '.' && lastChar == '.')
128           Записывает в hasDotDot значение true
129         Иначе
129           Если (c == ':')
131             Если ((write - buffer) != 1)
132               Возвращает false
133             Записывает в isAbsolute значение true
135     Если (c == '\\')
137       Если (lastChar == '.')
138         Записывает в hasDotBeforeSlash значение true
139       Если (lastChar == '\\' && seenNonBackslash)
140         Переходит к следующей итерации — continue;
142     Иначе
144       Записывает в seenNonBackslash значение true
146     Записывает в *write++ значение c
147     Записывает в lastLastChar значение lastChar
148     Записывает в lastChar значение c
151   Если (lastChar == '.' && lastLastChar == '\\')
152     Обновляет write операцией -= с 2
154   Если (lastChar == '\\')
155     Операция — --write
156   Записывает в *write значение 0
158   Объявляет — u64 charLen = u64(write - buffer + 1);
159   Объявляет — bool startsWithDoubleBackslash = false;
161   Если (lastChar == '.' && lastLastChar == 0)
163     Вызывает UBA_ASSERTF(workingDir && *workingDir, TC("Working dir is null or empty"))
164     Вызывает UBA_ASSERTF(workingDirCharLen < bufferCharCapacity, TC("%llu < %llu"), workingDirCharLen, bufferCharCapacity)
165     Вызывает memcpy(buffer, workingDir, workingDirCharLen*sizeof(tchar))
166     Записывает в buffer[workingDirCharLen - 1] значение 0
167     Записывает в charLen значение workingDirCharLen
169   Иначе
169     Если (IsUncPath(buffer))
171       Записывает в startsWithDoubleBackslash значение true
173     Иначе
173       Если (!isAbsolute)
175         Объявляет — tchar* copyFrom = buffer;
176         Если (copyFrom[0] == '\\')
178           Операция — ++copyFrom
179           Операция — --charLen
182         Объявляет — bool hasWorkDir = workingDir && *workingDir;
183         Вызывает UBA_ASSERTF(hasWorkDir, TC("No working dir provided but path is relative (%s)"), buffer)
184         Если (!hasWorkDir)
185           Возвращает false
186         Объявляет — tchar temp2[1024];
187         Вызывает UBA_ASSERTF(workingDirCharLen + charLen < sizeof_array(temp2), TC("%llu + %llu < %i"), workingDirCharLen, charLen, sizeof_array(temp2))
188         Вызывает memcpy(temp2, workingDir, workingDirCharLen*sizeof(tchar))
189         Вызывает memcpy(temp2 + workingDirCharLen, copyFrom, charLen*sizeof(tchar))
190         Обновляет charLen операцией += с workingDirCharLen
191         Вызывает UBA_ASSERTF(charLen+1 <= bufferCharCapacity, TC("%llu+1 <= %llu"), charLen, bufferCharCapacity)
192         Вызывает memcpy(buffer, temp2, (charLen+1)*sizeof(tchar))
193         Записывает в startsWithDoubleBackslash значение IsUncPath(buffer)
195       Иначе
195         Если (lastChar == '.' && charLen == 4)
197           Вызывает UBA_ASSERT(workingDir && *workingDir)
198           Если (ToLower(fileName[0]) == ToLower(workingDir[0]))
200             Вызывает memcpy(buffer, workingDir, workingDirCharLen * sizeof(tchar))
201             Записывает в buffer[workingDirCharLen - 1] значение 0
202             Записывает в charLen значение workingDirCharLen
204           Иначе
206             Операция — --charLen
210   Если (hasDotDot || hasDotBeforeSlash)
212     Записывает в write значение buffer
213     Если (startsWithDoubleBackslash)
214       Обновляет write операцией += с 2
215     Записывает в read значение write
217     Объявляет — tchar* folders[128];
218     Объявляет — u32 folderCount = 0;
220     Объявляет — tchar lastLastLastChar = 0;
221     Записывает в lastLastChar значение 0
222     Записывает в lastChar значение 0
223     Цикл с условием — while (true)
225       Объявляет — tchar c = *read;
227       Если (c == '\\' || c == 0)
229         Если (lastChar == '.' && lastLastChar == '.' && lastLastLastChar == '\\')
231           Если (folderCount > 1)
232             Операция — --folderCount
233           Записывает в write значение folders[folderCount - 1]
235         Иначе
235           Если (lastChar == '.' && lastLastChar == '\\')
237             Вызывает UBA_ASSERT(folderCount > 0)
238             Если (folderCount > 0)
239               Записывает в write значение folders[folderCount - 1]
241           Иначе
241             Если (lastChar == '\\')
243               Операция — --write
245             Иначе
246               Записывает в folders[folderCount++] значение write
247         Если (c == 0)
248           Выходит из ближайшего цикла или switch — break;
251       Записывает в lastLastLastChar значение lastLastChar
252       Записывает в lastLastChar значение lastChar
253       Записывает в lastChar значение c
255       Записывает в *write значение *read
256       Операция — read++
257       Операция — write++
260     Вызывает UBA_ASSERT(write)
261     Если (write)
262       Записывает в *write значение 0
263     Записывает в charLen значение u32(write - buffer + 1)
266   Если (buffer[charLen - 2] == '\\')
268     Операция — --charLen
269     Записывает в buffer[charLen-1] значение 0
271   Иначе
271     Если (charLen == 3)
273       Записывает в buffer[2] значение '\\'
274       Записывает в buffer[3] значение 0
275       Операция — ++charLen
278   Вызывает UBA_ASSERTF(charLen <= bufferCharCapacity, TC("Buffer overflow (Capacity %llu) fixing path %s"), bufferCharCapacity, fileName)
280   Если (outBufferCharLen)
281     Записывает в *outBufferCharLen значение u32(charLen - 1)
282   Возвращает true
283   Ветка препроцессора — #else
284     Если (fileName[0] == '\"')
285       Операция — ++fileName
287     Объявляет — StringBuffer<MaxPath> tmp;
288     Если (fileName[0] == '~')
290       Объявляет — const char* homeDir = getenv("HOME");
291       Вызывает tmp.Append(homeDir).EnsureEndsWithSlash().Append(fileName + 1)
292       Записывает в fileName значение tmp.data
295     Объявляет — u64 memPos = 0;
296     Если (fileName[0] != '/')
298       Вызывает UBA_ASSERTF(workingDir && *workingDir, "Need workingDir to fix path %s", fileName)
299       Вызывает UBA_ASSERTF(workingDirCharLen < bufferCharCapacity, TC("Buffer overflow (Capacity %llu, workingDirCharLen %llu) fixing path %s with workingDir %s"), bufferCharCapacity, workingDirCharLen, fileName, workingDir)
300       Вызывает memcpy(buffer, workingDir, workingDirCharLen)
301       Записывает в memPos значение workingDirCharLen
303     Иначе
305       Цикл с условием — while (fileName[1] == '/')
306         Операция — ++fileName
308     Объявляет — u64 len = strlen(fileName);
309     Вызывает UBA_ASSERTF(memPos + len + 1 <= bufferCharCapacity, TC("Buffer overflow (Capacity %llu, memPos %llu, len %llu) fixing path %s"), bufferCharCapacity, memPos, len, fileName)
310     Вызывает memcpy(buffer + memPos, fileName, len)
311     Обновляет memPos операцией += с len
312     Если (buffer[memPos -1] == '\"')
313       Операция — --memPos
314     Записывает в buffer[memPos] значение 0
319     Объявляет — char* write = buffer;
320     Объявляет — char* read = write;
321     Объявляет — char* folders[128];
322     Объявляет — u32 folderCount = 0;
324     Объявляет — char lastLastLastChar = 0;
325     Объявляет — char lastLastChar = 0;
326     Объявляет — char lastChar = 0;
327     Цикл с условием — while (true)
329       Объявляет — tchar c = *read;
331       Если (c == '/' || c == 0)
333         Если (lastChar == '.' && lastLastChar == '.' && lastLastLastChar == '/')
335           Если (folderCount > 1)
336             Операция — --folderCount
337           Записывает в write значение folders[folderCount - 1]
339         Иначе
339           Если (lastChar == '.' && lastLastChar == '/')
342             Записывает в write значение folders[folderCount - 1]
344           Иначе
344             Если (lastChar == '/')
346               Операция — --write
348             Иначе
349               Записывает в folders[folderCount++] значение write
350         Если (c == 0)
351           Выходит из ближайшего цикла или switch — break;
354       Записывает в lastLastLastChar значение lastLastChar
355       Записывает в lastLastChar значение lastChar
356       Записывает в lastChar значение c
358       Записывает в *write значение *read
359       Операция — read++
360       Операция — write++
363     Записывает в *write значение 0
364     Записывает в memPos значение u32(write - buffer)
367     Если (memPos == 0)
369       Записывает в buffer[0] значение '/'
370       Записывает в buffer[1] значение 0
371       Записывает в memPos значение 1
373     Вызывает UBA_ASSERTF(memPos + 1 <= bufferCharCapacity, TC("Buffer overflow (Capacity %llu, memPos %llu) fixing path %s"), bufferCharCapacity, memPos, fileName)
374     Записывает в buffer[memPos] значение 0
376     Если (outBufferCharLen)
377       Записывает в *outBufferCharLen значение memPos
378     Возвращает true
```

<a id="sym-1153534"></a>

## uba::FixPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 382 · function

```
bool uba::FixPath(const tchar * fileName,const tchar * workingDir,u64 workingDirCharLen,StringBufferBase & buffer)
```

AST · строки 382–388

```
384 Объявляет — u32 count = buffer.count;
385 Объявляет — bool res = FixPath2(fileName, ~0u, workingDir, workingDirCharLen, buffer.data + count, buffer.capacity - count, &buffer.count);
386 Обновляет buffer.count операцией += с count
387 Возвращает res
```

<a id="sym-1153535"></a>

## uba::FixPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 390 · function

```
bool uba::FixPath(StringBufferBase & out,StringView fileName,StringView workingDir)
```

AST · строки 390–396

```
392 Объявляет — u32 count = out.count;
393 Объявляет — bool res = FixPath2(fileName.data, fileName.count, workingDir.data, workingDir.count, out.data + count, out.capacity - count, &out.count);
394 Обновляет out.count операцией += с count
395 Возвращает res
```

<a id="sym-1153536"></a>

## uba::IsAbsolutePath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 398 · function

```
bool uba::IsAbsolutePath(const tchar * path)
```

AST · строки 398–406

```
400 Если (!path)
401   Возвращает false
402 Если (IsWindows)
403   Возвращает (path[0] && path[1] == ':') || IsUncPath(path)
404 Иначе
405   Возвращает path[0] == '/'
```

<a id="sym-1153537"></a>

## uba::IsAbsolutePath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPathUtils.h, строка 408 · function

```
bool uba::IsAbsolutePath(StringView path)
```

AST · строки 408–416

```
410 Если (!path.count)
411   Возвращает false
412 Если (IsWindows)
413   Возвращает (path[0] && path[1] == ':') || IsUncPath(path)
414 Иначе
415   Возвращает path[0] == '/'
```

<a id="sym-1153538"></a>

## getenv

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 42 · prototype

```
char * getenv(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2294)

Комментарий исходника

```
-ffreestanding strips these from stdlib; shared core references them on dead paths or via stub-local bodies — declare so .cpp compiles.
```

<a id="sym-1153539"></a>

## aligned_alloc

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 43 · prototype

```
void * aligned_alloc(size_t alignment,size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2264)

<a id="sym-1153540"></a>

## free

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 44 · prototype

```
void free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153541"></a>

## uba::GetCallstack

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 118 · prototype

```
u32 uba::GetCallstack(void ** outCallstack,u32 callstackCapacity,u32 skipCallstack,void * contextPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153542"></a>

## uba::WriteCallstackInfo

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 119 · prototype

```
bool uba::WriteCallstackInfo(BinaryWriter & out,u32 skipCallstack,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153543"></a>

## uba::WriteCallstackInfo

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 120 · prototype

```
bool uba::WriteCallstackInfo(BinaryWriter & out,void ** callstack,u32 callstackCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153544"></a>

## uba::WriteAssertInfo

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 121 · prototype

```
void uba::WriteAssertInfo(StringBufferBase & out,const tchar * text,const char * file,u32 line,const char * expr,void * context=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153545"></a>

## uba::UbaAssert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 122 · prototype

```
ANALYSIS_NORETURN void uba::UbaAssert(const tchar * text,const char * file,u32 line,const char * expr,bool allowTerminate,u32 terminateCode,void * context,u32 skipCallstackCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153546"></a>

## uba::FatalError

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 123 · prototype

```
ANALYSIS_NORETURN void uba::FatalError(u32 code,const tchar * format,...)
```

[Одноимённые определения макроса](macros.md#macro-568)

<a id="sym-1153547"></a>

## uba::SetCustomAssertHandler

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 125 · prototype

```
void uba::SetCustomAssertHandler(CustomAssertHandler * handler,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153548"></a>

## uba::CreateGuid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 126 · prototype

```
bool uba::CreateGuid(Guid & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153549"></a>

## uba::GetWineVersion

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 127 · prototype

```
const char * uba::GetWineVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153550"></a>

## uba::IsRunningWine

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 128 · prototype

```
bool uba::IsRunningWine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153551"></a>

## uba::IsRunningDarling

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 129 · prototype

```
bool uba::IsRunningDarling()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153552"></a>

## uba::IsRunningArm

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 130 · prototype

```
bool uba::IsRunningArm()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153553"></a>

## uba::IsEscapePressed

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 131 · prototype

```
bool uba::IsEscapePressed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153554"></a>

## uba::Sleep

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 133 · prototype

```
void uba::Sleep(u32 milliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153555"></a>

## uba::YieldInSpinWait

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 135 · function

```
void uba::YieldInSpinWait()
```

AST · строки 135–148

```
137 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
138   Вызывает _mm_pause()
139   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
140     Ветка препроцессора — #if !defined(__clang__)
141       Вызывает __yield()
142       Ветка препроцессора — #else
143         Вызывает __builtin_arm_yield()
145     Ветка препроцессора — #else
146       Операция — #error YieldInSpinWait() is not implemented on this architecture.
```

<a id="sym-1153556"></a>

## uba::GetUserDefaultUILanguage

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 150 · prototype

```
u32 uba::GetUserDefaultUILanguage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153557"></a>

## uba::GetLastError

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 151 · prototype

```
u32 uba::GetLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153558"></a>

## uba::SetLastError

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 152 · prototype

```
void uba::SetLastError(u32 error)
```

[Одноимённые определения макроса](macros.md#macro-1850)

<a id="sym-1153559"></a>

## uba::GetComputerNameW

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 153 · prototype

```
bool uba::GetComputerNameW(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153560"></a>

## uba::GetOsVersion

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 154 · prototype

```
bool uba::GetOsVersion(StringBufferBase & outPretty,u32 & outValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153561"></a>

## uba::GetCurrentProcessId

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 155 · prototype

```
u32 uba::GetCurrentProcessId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153562"></a>

## uba::AddExceptionHandler

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 157 · prototype

```
void uba::AddExceptionHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153563"></a>

## uba::InitMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 158 · prototype

```
void uba::InitMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153564"></a>

## uba::SetMemoryWorkingSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 159 · prototype

```
bool uba::SetMemoryWorkingSet(u64 minWorkingSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153565"></a>

## uba::UseSemaphoreForLocalEvents

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 160 · prototype

```
bool uba::UseSemaphoreForLocalEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153566"></a>

## uba::UseSemaphoreForSharedEvents

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 161 · prototype

```
bool uba::UseSemaphoreForSharedEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153567"></a>

## uba::ToLow

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 170 · function

```
DWORD uba::ToLow(u64 v)
```

AST · строки 170–170

```
170 Объявляет — LARGE_INTEGER li;
170 Записывает в li.QuadPart значение (LONGLONG)v
170 Возвращает li.LowPart
```

<a id="sym-1153568"></a>

## uba::ToHigh

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 171 · function

```
LONG uba::ToHigh(u64 v)
```

AST · строки 171–171

```
171 Объявляет — LARGE_INTEGER li;
171 Записывает в li.QuadPart значение (LONGLONG)v
171 Возвращает li.HighPart
```

<a id="sym-1153569"></a>

## uba::ToLargeInteger

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 172 · function

```
LARGE_INTEGER uba::ToLargeInteger(u64 v)
```

AST · строки 172–172

```
172 Объявляет — LARGE_INTEGER li;
172 Записывает в li.QuadPart значение (LONGLONG)v
172 Возвращает li
```

<a id="sym-1153570"></a>

## uba::ToLargeInteger

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 173 · function

```
LARGE_INTEGER uba::ToLargeInteger(u32 high,u32 low)
```

AST · строки 173–173

```
173 Объявляет — LARGE_INTEGER li;
173 Записывает в li.HighPart значение (LONG)high
173 Записывает в li.LowPart значение low
173 Возвращает li
```

<a id="sym-1153571"></a>

## uba::IsDirectory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 174 · function

```
bool uba::IsDirectory(u32 attributes)
```

AST · строки 174–174

```
174 Возвращает (attributes & FILE_ATTRIBUTE_DIRECTORY) != 0
```

<a id="sym-1153572"></a>

## uba::IsSymlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 175 · function

```
bool uba::IsSymlink(u32 attributes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1153573"></a>

## uba::IsExecutable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 176 · function

```
bool uba::IsExecutable(u32 attributes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–176

```
176 Возвращает false
```

<a id="sym-1153574"></a>

## uba::TStrdup

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 177 · function

```
tchar * uba::TStrdup(const tchar * s)
```

Возвращает результат _wcsdup с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает _wcsdup(s)
```

<a id="sym-1153575"></a>

## uba::strcpy_s

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 207 · prototype

```
void uba::strcpy_s(tchar * dest,u64 destCapacity,const tchar * source)
```

[Одноимённые определения макроса](macros.md#macro-2358)

<a id="sym-1153576"></a>

## uba::strcat_s

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 208 · prototype

```
void uba::strcat_s(tchar * dest,u64 destCapacity,const tchar * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153577"></a>

## uba::GetMappingHandleName

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 209 · prototype

```
void uba::GetMappingHandleName(StringBufferBase & out,u64 uid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153578"></a>

## uba::GetPhysicallyInstalledSystemMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 210 · prototype

```
bool uba::GetPhysicallyInstalledSystemMemory(u64 & outKb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153579"></a>

## uba::FromTimeSpec

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 211 · function

```
u64 uba::FromTimeSpec(const timespec & ts)
```

AST · строки 211–211

```
211 Возвращает u64(ts.tv_sec) * 10'000'000ull + u64(ts.tv_nsec/100)
```

<a id="sym-1153580"></a>

## uba::ToTimeSpec

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 212 · function

```
timespec uba::ToTimeSpec(u64 time)
```

AST · строки 212–212

```
212 Объявляет — timespec ts;
212 Записывает в ts.tv_sec значение time / 10'000'000ull
212 Записывает в ts.tv_nsec значение (time - (u64(ts.tv_sec) * 10'000'000ull)) * 100
212 Возвращает ts
```

<a id="sym-1153581"></a>

## uba::IsDirectory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 213 · function

```
bool uba::IsDirectory(u32 attributes)
```

Возвращает результат S_ISDIR с аргументами attributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает S_ISDIR(attributes)
```

<a id="sym-1153582"></a>

## uba::IsSymlink

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 214 · function

```
bool uba::IsSymlink(u32 attributes)
```

Возвращает результат S_ISLNK с аргументами attributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает S_ISLNK(attributes)
```

<a id="sym-1153583"></a>

## uba::IsExecutable

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 215 · function

```
bool uba::IsExecutable(u32 attributes)
```

AST · строки 215–215

```
215 Возвращает (attributes & (S_IXUSR | S_IXGRP | S_IXOTH)) != 0
```

<a id="sym-1153584"></a>

## uba::TStrdup

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaPlatform.h, строка 216 · function

```
tchar * uba::TStrdup(const tchar * s)
```

Возвращает результат strdup с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает strdup(s)
```

<a id="sym-1153585"></a>

## uba::Write

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 12 · function

```
void uba::Write(BinaryWriter & writer,const Timer & timer)
```

AST · строки 12–12

```
12 Вызывает writer.Write7BitEncoded(timer.time)
12 Вызывает writer.Write7BitEncoded(timer.count)
```

<a id="sym-1153586"></a>

## uba::Write

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 13 · function

```
void uba::Write(BinaryWriter & writer,const AtomicU64 & v)
```

AST · строки 13–13

```
13 Вызывает writer.Write7BitEncoded(v.load())
```

<a id="sym-1153587"></a>

## uba::IsEmpty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 14 · function

```
bool uba::IsEmpty(const Timer & timer)
```

Результат определяет оператор == для левого операнда timer.count и правого операнда 0.

AST · строки 14–14

```
14 Возвращает timer.count == 0
```

<a id="sym-1153588"></a>

## uba::IsEmpty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 15 · function

```
bool uba::IsEmpty(const AtomicU64 & v)
```

AST · строки 15–15

```
15 Возвращает v.load() == 0
```

<a id="sym-1153589"></a>

## uba::ProcessStats::Print

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 91 · prototype

```
void uba::ProcessStats::Print(Logger & logger,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1153590"></a>

## uba::ProcessStats::GetTotalTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 93 · prototype

```
u64 uba::ProcessStats::GetTotalTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153591"></a>

## uba::ProcessStats::GetTotalCount

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 94 · prototype

```
u32 uba::ProcessStats::GetTotalCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153592"></a>

## uba::ProcessStats::Read

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 95 · prototype

```
void uba::ProcessStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153593"></a>

## uba::ProcessStats::Add

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 96 · prototype

```
void uba::ProcessStats::Add(const ProcessStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153594"></a>

## uba::ProcessStats::Write

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 98 · function

```
void uba::ProcessStats::Write(BinaryWriter & writer) const
```

AST с фрагментами · строки 98–125

```
100 Вызывает uba::Write(writer, waitOnResponse)
102 Объявляет — u64 bits = 0;
103 Операция — #define UBA_PROCESS_STAT(var, ver) if (!uba::IsEmpty(var)) bits |= (1llu << Bit_##var);
104 Операция — UBA_PROCESS_STATS
105 Операция — #undef UBA_PROCESS_STAT
107 Вызывает writer.Write7BitEncoded(bits)
109 Операция — #define UBA_PROCESS_STAT(var, ver) if (!uba::IsEmpty(var)) uba::Write(writer, var);
110 Операция — UBA_PROCESS_STATS
111 Операция — #undef UBA_PROCESS_STAT
113 Вызывает writer.Write7BitEncoded(startupTime)
114 Вызывает writer.Write7BitEncoded(exitTime)
115 Вызывает writer.Write7BitEncoded(wallTime)
116 Вызывает writer.Write7BitEncoded(cpuTime)
117 Вызывает writer.Write7BitEncoded(peakProcessMemory)
118 Вызывает writer.Write7BitEncoded(peakJobMemory)
119 Вызывает writer.Write7BitEncoded(detoursMemory)
120 Вызывает writer.Write7BitEncoded(peakMemory)
121 Вызывает writer.Write7BitEncoded(iopsRead)
122 Вызывает writer.Write7BitEncoded(iopsWrite)
123 Вызывает writer.Write7BitEncoded(iopsOther)
124 Вызывает writer.Write7BitEncoded(hostTotalTime)
```

<a id="sym-1153595"></a>

## uba::TimeAndBytes::operator +=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 130 · function

```
void uba::TimeAndBytes::operator +=(const TimeAndBytes & o)
```

AST · строки 130–130

```
130 Обновляет time операцией += с o.time
130 Обновляет count операцией += с o.count
130 Обновляет bytes операцией += с o.bytes
```

<a id="sym-1153596"></a>

## uba::Write

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 134 · function

```
void uba::Write(BinaryWriter & writer,const TimeAndBytes & timer)
```

AST · строки 134–134

```
134 Вызывает writer.Write7BitEncoded(timer.time)
134 Вызывает writer.Write7BitEncoded(timer.count)
134 Вызывает writer.Write7BitEncoded(timer.bytes)
```

<a id="sym-1153597"></a>

## uba::KernelStats::Read

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 168 · prototype

```
UBA_KERNEL_STATS void uba::KernelStats::Read(BinaryReader & reader,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153598"></a>

## uba::KernelStats::Print

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 169 · prototype

```
void uba::KernelStats::Print(Logger & logger,bool writeHeader,u64 frequency=GetFrequency ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1153599"></a>

## uba::KernelStats::IsEmpty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 170 · prototype

```
bool uba::KernelStats::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153600"></a>

## uba::KernelStats::Add

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 171 · prototype

```
void uba::KernelStats::Add(const KernelStats & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153601"></a>

## uba::KernelStats::GetCurrent

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 172 · prototype

```
KernelStats & uba::KernelStats::GetCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153602"></a>

## uba::KernelStats::GetGlobal

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 173 · prototype

```
KernelStats & uba::KernelStats::GetGlobal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153603"></a>

## uba::KernelStats::Write

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 182 · function

```
void uba::KernelStats::Write(BinaryWriter & writer)
```

AST с фрагментами · строки 182–194

```
184 Объявляет — u64 bits = 0;
185 Операция — #define UBA_KERNEL_STAT(type, var, ver) if (var.count) bits |= (1 << Bit_##var);
186 Операция — UBA_KERNEL_STATS
187 Операция — #undef UBA_KERNEL_STAT
189 Вызывает writer.Write7BitEncoded(bits)
191 Операция — #define UBA_KERNEL_STAT(type, var, ver) if (var.count) uba::Write(writer, var);
192 Операция — UBA_KERNEL_STATS
193 Операция — #undef UBA_KERNEL_STAT
```

<a id="sym-1153604"></a>

## uba::KernelStatsScope::KernelStatsScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 199 · prototype

```
uba::KernelStatsScope::KernelStatsScope(KernelStats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153605"></a>

## uba::KernelStatsScope::~KernelStatsScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessStats.h, строка 200 · prototype

```
uba::KernelStatsScope::~KernelStatsScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153606"></a>

## uba::ParseArguments

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessUtils.h, строка 11 · function

```
bool uba::ParseArguments(const CharType * arguments,u64 argumentsLen,const Func & argumentFunc)
```

AST с фрагментами · строки 11–187

```
13 Если (argumentsLen == 0)
14   Возвращает true
16 Объявляет — const CharType* argStart = arguments;
17 Объявляет — bool isInArg = false;
18 Объявляет — bool isInQuotes = false;
19 Объявляет — bool isInSingleQuotes = false;
20 Объявляет — bool isInBackslashQuote = false;
21 Объявляет — bool isEnd = *arguments == 0;
22 Объявляет — CharType currentChar = 0;
23 Объявляет — CharType lastChar = 0;
24 Объявляет — bool isBackslashOwned = false;
27 Объявляет — CharType temp[4*1024];
29 Объявляет — CharType* argWriteBuffer = temp;
30 Объявляет — u64 argBufferSize = sizeof_array(temp);
31 Объявляет — auto g = MakeGuard([&]() { if (argWriteBuffer != temp) delete[] argWriteBuffer; });
33 Цикл — for (const CharType* it = arguments; !isEnd; lastChar = currentChar, ++it)
35   Объявляет — bool pastEnd = u64(it - arguments) == argumentsLen;
36   Если (!pastEnd)
37     Записывает в currentChar значение *it
38   Записывает в isEnd значение pastEnd || currentChar == 0
39   Если (isEnd || currentChar == ' ' || currentChar == '\t' || currentChar == '\n')
41     Если (isInQuotes || isInSingleQuotes || !isInArg)
42       Переходит к следующей итерации — continue;
44     Ветка препроцессора — #if !PLATFORM_WINDOWS
48       Если (!isEnd && currentChar == TC(' ') && lastChar == TC('\\') && !isBackslashOwned)
49         Переходит к следующей итерации — continue;
52     Объявляет — const CharType* argIt = argStart;
53     Объявляет — const CharType* argEnd = it;
55     Если ((pastEnd || *argEnd == '\n') && argStart != argEnd && *(argEnd-1) == '\r')
56       Операция — --argEnd
59     Объявляет — u64 maxArgLen = argEnd - argStart;
60     Если (maxArgLen + 1 > argBufferSize)
63       Если (argWriteBuffer != temp)
64         Операция — delete[] argWriteBuffer
65       Записывает в argBufferSize значение maxArgLen + 16
66       Записывает в argWriteBuffer значение new CharType[argBufferSize]
69     Объявляет — CharType* argWriteIt = argWriteBuffer;
70     Объявляет — CharType lastChar2 = 0;
71     Записывает в isBackslashOwned значение false
72     Объявляет — bool inSingleQ = false;
73     Объявляет — bool inDoubleQ = false;
74     Цикл с условием — while (argIt != argEnd)
77       Если (*argIt == '\'' && !inDoubleQ)
79         Записывает в inSingleQ значение !inSingleQ
80         Записывает в lastChar2 значение 0
81         Операция — ++argIt
82         Переходит к следующей итерации — continue;
86       Если (*argIt == '\"' && !inSingleQ)
88         Если (lastChar2 == '\\' && !isBackslashOwned)
92           Записывает в argWriteIt[-1] значение '\"'
94         Иначе
96           Записывает в inDoubleQ значение !inDoubleQ
98         Записывает в lastChar2 значение 0
99         Операция — ++argIt
100         Переходит к следующей итерации — continue;
104       Если (!inSingleQ)
106         Если (*argIt == '\\' && lastChar2 == '\\')
107           Записывает в isBackslashOwned значение !isBackslashOwned
108         Иначе
109           Записывает в isBackslashOwned значение false
112       Ветка препроцессора — #if !PLATFORM_WINDOWS
115         Если (!inSingleQ && !inDoubleQ && *argIt == '\\' && argIt + 1 != argEnd)
117           Операция — ++argIt
118           Записывает в *argWriteIt++ значение *argIt
119           Записывает в lastChar2 значение *argIt
120           Записывает в isBackslashOwned значение false
121           Операция — ++argIt
122           Переходит к следующей итерации — continue;
126       Записывает в *argWriteIt++ значение *argIt
128       Записывает в lastChar2 значение *argIt
129       Операция — ++argIt
132     Если (argWriteBuffer != argWriteIt)
134       Записывает в *argWriteIt значение 0
135       Вызывает argumentFunc(argWriteBuffer, u32(argWriteIt - argWriteBuffer))
137     Записывает в isInArg значение false
138     Записывает в isBackslashOwned значение false
139     Переходит к следующей итерации — continue;
142   Если (!isInArg)
144     Записывает в isInArg значение true
145     Записывает в argStart значение it
146     Если (currentChar == '\"')
147       Записывает в isInQuotes значение true
148     Иначе
148       Если (currentChar == '\'')
149         Записывает в isInSingleQuotes значение true
150     Переходит к следующей итерации — continue;
154   Если (*it == '\'' && !isInQuotes)
156     Ветка препроцессора — #if !PLATFORM_WINDOWS
162       Если (!isInSingleQuotes && lastChar == '\\' && !isBackslashOwned)
166       Фрагмент с неоднозначным синтаксисом — else
168     Записывает в isInSingleQuotes значение !isInSingleQuotes
172   Если (*it == '\"' && !isInSingleQuotes)
174     Если (isInQuotes && lastChar == '\\' && (!isBackslashOwned && !isInBackslashQuote))
175       Переходит к следующей итерации — continue;
177     Записывает в isInQuotes значение !isInQuotes
178     Записывает в isInBackslashQuote значение isInQuotes && lastChar == '\\'
181   Если (*it == '\\' && lastChar == '\\')
182     Записывает в isBackslashOwned значение !isBackslashOwned
183   Иначе
184     Записывает в isBackslashOwned значение false
186 Возвращает true
```

<a id="sym-1153607"></a>

## uba::ParseArguments::__anonca2ed0ce0102

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessUtils.h, строка 31 · function

```
uba::ParseArguments::__anonca2ed0ce0102()
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [&]
31 Если (argWriteBuffer != temp)
31   Операция — delete[] argWriteBuffer
```

<a id="sym-1153608"></a>

## uba::ParseArguments

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaProcessUtils.h, строка 190 · function

```
bool uba::ParseArguments(const tchar * arguments,const Func & argumentFunc)
```

AST · строки 190–193

```
192 Возвращает ParseArguments(arguments, TStrlen(arguments), argumentFunc)
```

<a id="sym-1153609"></a>

## uba::SharedMemoryHandle::IsValid

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 20 · function

```
bool uba::SharedMemoryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда internalHandle и правого операнда 0.

AST · строки 20–20

```
20 Возвращает internalHandle != 0
```

<a id="sym-1153610"></a>

## uba::SharedMemoryHandle::ToU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 21 · function

```
u64 uba::SharedMemoryHandle::ToU64() const
```

AST · строки 21–21

```
21 Возвращает internalHandle
```

<a id="sym-1153611"></a>

## uba::SharedMemoryHandle::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 22 · function

```
bool uba::SharedMemoryHandle::operator ==(const SharedMemoryHandle & o) const
```

Результат определяет оператор == для левого операнда internalHandle и правого операнда o.internalHandle.

AST · строки 22–22

```
22 Возвращает internalHandle == o.internalHandle
```

<a id="sym-1153612"></a>

## uba::SharedMemoryHandle::FromU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 23 · function

```
SharedMemoryHandle uba::SharedMemoryHandle::FromU64(u64 v)
```

AST · строки 23–23

```
23 Возвращает { v }
```

<a id="sym-1153613"></a>

## uba::SharedMemoryView::SharedMemoryView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 35 · prototype

```
uba::SharedMemoryView::SharedMemoryView(FileMappingBackend & backend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153614"></a>

## uba::SharedMemoryView::SharedMemoryView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 36 · prototype

```
uba::SharedMemoryView::SharedMemoryView(SharedMemoryView &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153615"></a>

## uba::SharedMemoryView::Init

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 38 · prototype

```
bool uba::SharedMemoryView::Init(SharedMemoryAllocatorHandle handle,u64 capacity,void * baseAddress=nullptr,const tchar * hint=TC (""))
```

Реализация для этой записи пока не установлена.

<a id="sym-1153616"></a>

## uba::SharedMemoryView::Init

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 39 · prototype

```
bool uba::SharedMemoryView::Init(SharedMemoryAllocatorHandle handle,u8 * sharedMemory,BinaryReader & reader,u64 capacity,const tchar * hint=TC (""),SharedMemoryMapType type=SharedMemoryMapType_ReadOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153617"></a>

## uba::SharedMemoryView::AddRequestedMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 41 · prototype

```
bool uba::SharedMemoryView::AddRequestedMemory(SharedMemoryAllocatorHandle handle,BinaryReader & reader,SharedMemoryMapType mapType=SharedMemoryMapType_ReadWrite,u64 offset=0,const tchar * hint=TC (""),u8 init=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153618"></a>

## uba::SharedMemoryView::Reset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 42 · prototype

```
void uba::SharedMemoryView::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153619"></a>

## uba::SharedMemoryView::GetMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 44 · function

```
u8 * uba::SharedMemoryView::GetMemory()
```

AST · строки 44–44

```
44 Возвращает m_memory
```

<a id="sym-1153620"></a>

## uba::SharedMemoryView::GetMappedSize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 45 · function

```
u64 uba::SharedMemoryView::GetMappedSize()
```

AST · строки 45–45

```
45 Возвращает m_mappedSize
```

<a id="sym-1153621"></a>

## uba::SharedMemoryView::GetCapacity

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 46 · function

```
u64 uba::SharedMemoryView::GetCapacity()
```

AST · строки 46–46

```
46 Возвращает m_capacity
```

<a id="sym-1153622"></a>

## uba::SharedMemoryView::SetMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 48 · prototype

```
void uba::SharedMemoryView::SetMemory(u8 * memory,u64 capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153623"></a>

## uba::SharedMemoryView::DetachMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 49 · prototype

```
u8 * uba::SharedMemoryView::DetachMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153624"></a>

## uba::SharedMemoryView::~SharedMemoryView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 50 · prototype

```
uba::SharedMemoryView::~SharedMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153625"></a>

## uba::SharedMemoryView::InternalInit

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 53 · prototype

```
bool uba::SharedMemoryView::InternalInit(SharedMemoryAllocatorHandle handle,u64 capacity,void * baseAddress,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153626"></a>

## uba::SharedMemoryView::AddRequestedMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 54 · prototype

```
bool uba::SharedMemoryView::AddRequestedMemory(SharedMemoryAllocatorHandle handle,BinaryReader & reader,u32 sliceCount,SharedMemoryMapType mapType,u64 offset,const tchar * hint,u8 init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153627"></a>

## uba::SharedMemoryView::ReferenceExternalMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 55 · prototype

```
void uba::SharedMemoryView::ReferenceExternalMemory(u8 * memory,u64 mappedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153628"></a>

## uba::SharedMemoryView::ExtendMemory

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 56 · prototype

```
bool uba::SharedMemoryView::ExtendMemory(SharedMemoryAllocatorHandle handle,u64 offset,u64 size,SharedMemoryMapType mapType,const tchar * hint,u8 init=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153629"></a>

## uba::SharedMemoryView::SharedMemoryView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 65 · prototype

```
uba::SharedMemoryView::SharedMemoryView(const SharedMemoryView &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153630"></a>

## uba::SharedMemoryView::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 66 · prototype

```
SharedMemoryView & uba::SharedMemoryView::operator =(const SharedMemoryView &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153631"></a>

## uba::IsMemoryHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 72 · prototype

```
bool uba::IsMemoryHandle(const tchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153632"></a>

## uba::IsFreeableMemoryHandle

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 73 · prototype

```
bool uba::IsFreeableMemoryHandle(const tchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153633"></a>

## uba::GetMappingHandleAndOffset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 74 · prototype

```
void uba::GetMappingHandleAndOffset(const tchar * str,u64 & outHandle,u64 & outOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153634"></a>

## std::hash::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSharedMemoryView.h, строка 82 · function

```
size_t std::hash::operator ()(const uba::SharedMemoryHandle & h) const
```

AST · строки 82–82

```
82 Возвращает h.internalHandle
```

<a id="sym-1153635"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 20 · prototype

```
uba::TString::TString()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153636"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 22 · function

```
uba::TString::TString(const tchar * s)
```

AST · строки 22–27

```
24 Если (!s || !*s)
24   Завершает вызов без значения
25 Объявляет — size_type n = strlen_tchar(s);
26 Вызывает assign_raw(s, n)
```

<a id="sym-1153637"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 29 · function

```
uba::TString::TString(const tchar * s,size_type n)
```

Передаёт управление assign_raw с аргументами s, n. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает assign_raw(s, n)
```

<a id="sym-1153638"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 32 · function

```
uba::TString::TString(const tchar * first,const tchar * last)
```

AST · строки 32–35

```
34 Если (last > first)
34   Вызывает assign_raw(first, size_type(last - first))
```

<a id="sym-1153639"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 40 · function

```
uba::TString::TString(InputIt first,InputIt last)
```

AST · строки 40–43

```
42 Цикл с условием — while (first != last)
42   Вызывает push_back(tchar(*first++))
```

<a id="sym-1153640"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 45 · function

```
uba::TString::TString(size_type n,tchar c)
```

AST · строки 45–51

```
47 Вызывает reserve(n)
48 Цикл — for (size_type i = 0; i < n; ++i)
48   Записывает в m_data[i] значение c
49 Записывает в m_size значение n
50 Если (m_data)
50   Записывает в m_data[m_size] значение 0
```

<a id="sym-1153641"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 53 · function

```
uba::TString::TString(const TString & o)
```

Передаёт управление assign_raw с аргументами o.m_data, o.m_size. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает assign_raw(o.m_data, o.m_size)
```

<a id="sym-1153642"></a>

## uba::TString::TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 55 · function

```
uba::TString::TString(TString && o)
```

Передаёт управление swap с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает swap(o)
```

<a id="sym-1153643"></a>

## uba::TString::~TString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 57 · function

```
uba::TString::~TString()
```

AST · строки 57–60

```
59 Если (m_data)
59   Вызывает m_alloc.Deallocate(m_data, sizeof(tchar)*m_capacity, alignof(tchar))
```

<a id="sym-1153644"></a>

## uba::TString::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 62 · function

```
TString & uba::TString::operator =(const TString & o)
```

Границы Ctags · строки 62–70

```
64 Если (this != &o)
66   Вызывает clear()
67   Вызывает assign_raw(o.m_data, o.m_size)
69 Возвращает *this
```

<a id="sym-1153645"></a>

## uba::TString::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 72 · function

```
TString & uba::TString::operator =(TString && o)
```

Границы Ctags · строки 72–81

```
74 Если (this != &o)
76   Если (m_data)
76     Вызывает m_alloc.Deallocate(m_data, sizeof(tchar)*m_capacity, alignof(tchar))
77   Записывает в m_data значение nullptr
77   Записывает в m_size значение 0
77   Записывает в m_capacity значение 0
78   Вызывает swap(o)
80 Возвращает *this
```

<a id="sym-1153646"></a>

## uba::TString::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 83 · function

```
TString & uba::TString::operator =(const tchar * s)
```

Границы Ctags · строки 83–88

```
85 Вызывает clear()
86 Если (s && *s)
86   Вызывает assign_raw(s, strlen_tchar(s))
87 Возвращает *this
```

<a id="sym-1153647"></a>

## uba::TString::size

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 90 · function

```
size_type uba::TString::size() const
```

AST · строки 90–90

```
90 Возвращает m_size
```

<a id="sym-1153648"></a>

## uba::TString::length

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 91 · function

```
size_type uba::TString::length() const
```

AST · строки 91–91

```
91 Возвращает m_size
```

<a id="sym-1153649"></a>

## uba::TString::empty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 92 · function

```
bool uba::TString::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 92–92

```
92 Возвращает m_size == 0
```

<a id="sym-1153650"></a>

## uba::TString::capacity

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 93 · function

```
size_type uba::TString::capacity() const
```

AST · строки 93–93

```
93 Возвращает m_capacity ? m_capacity - 1 : 0
```

<a id="sym-1153651"></a>

## uba::TString::c_str

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 95 · function

```
const tchar * uba::TString::c_str() const
```

AST · строки 95–95

```
95 Возвращает m_data ? m_data : empty_str()
```

<a id="sym-1153652"></a>

## uba::TString::data

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 96 · function

```
const tchar * uba::TString::data() const
```

Возвращает результат c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает c_str()
```

<a id="sym-1153653"></a>

## uba::TString::data

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 97 · function

```
tchar * uba::TString::data()
```

AST · строки 97–97

```
97 Возвращает m_data ? m_data : const_cast<tchar*>(empty_str())
```

<a id="sym-1153654"></a>

## uba::TString::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 99 · function

```
tchar & uba::TString::operator [](size_type i)
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 99–99

```
99 Возвращает m_data[i]
```

<a id="sym-1153655"></a>

## uba::TString::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 100 · function

```
const tchar & uba::TString::operator [](size_type i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 100–100

```
100 Возвращает m_data[i]
```

<a id="sym-1153656"></a>

## uba::TString::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 105 · function

```
iterator uba::TString::begin()
```

AST · строки 105–105

```
105 Возвращает m_data ? m_data : const_cast<tchar*>(empty_str())
```

<a id="sym-1153657"></a>

## uba::TString::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 106 · function

```
iterator uba::TString::end()
```

AST · строки 106–106

```
106 Возвращает begin() + m_size
```

<a id="sym-1153658"></a>

## uba::TString::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 107 · function

```
const_iterator uba::TString::begin() const
```

AST · строки 107–107

```
107 Возвращает m_data ? m_data : empty_str()
```

<a id="sym-1153659"></a>

## uba::TString::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 108 · function

```
const_iterator uba::TString::end() const
```

AST · строки 108–108

```
108 Возвращает begin() + m_size
```

<a id="sym-1153660"></a>

## uba::TString::cbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 109 · function

```
const_iterator uba::TString::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает begin()
```

<a id="sym-1153661"></a>

## uba::TString::cend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 110 · function

```
const_iterator uba::TString::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает end()
```

<a id="sym-1153662"></a>

## uba::TString::front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 112 · function

```
tchar & uba::TString::front()
```

Возвращает результат индексирования m_data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 112–112

```
112 Возвращает m_data[0]
```

<a id="sym-1153663"></a>

## uba::TString::front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 113 · function

```
const tchar & uba::TString::front() const
```

Возвращает результат индексирования m_data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 113–113

```
113 Возвращает m_data[0]
```

<a id="sym-1153664"></a>

## uba::TString::back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 114 · function

```
tchar & uba::TString::back()
```

Границы Ctags · строки 114–114

```
114 Возвращает m_data[m_size - 1]
```

<a id="sym-1153665"></a>

## uba::TString::back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 115 · function

```
const tchar & uba::TString::back() const
```

Границы Ctags · строки 115–115

```
115 Возвращает m_data[m_size - 1]
```

<a id="sym-1153666"></a>

## uba::TString::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 120 · function

```
size_type uba::TString::find(const tchar * s,size_type from=0) const
```

AST · строки 120–133

```
122 Если (!s || !m_data)
122   Возвращает npos
123 Объявляет — size_type sn = strlen_tchar(s);
124 Если (sn == 0)
124   Возвращает from <= m_size ? from : npos
125 Если (from > m_size || m_size - from < sn)
125   Возвращает npos
126 Цикл — for (size_type i = from; i + sn <= m_size; ++i)
128   Объявляет — size_type j = 0;
129   Цикл с условием — while (j < sn && m_data[i + j] == s[j])
129     Операция — ++j
130   Если (j == sn)
130     Возвращает i
132 Возвращает npos
```

<a id="sym-1153667"></a>

## uba::TString::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 135 · function

```
size_type uba::TString::find(tchar c,size_type from=0) const
```

AST · строки 135–139

```
137 Цикл — for (size_type i = from; i < m_size; ++i)
137   Если (m_data[i] == c)
137     Возвращает i
138 Возвращает npos
```

<a id="sym-1153668"></a>

## uba::TString::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 141 · function

```
size_type uba::TString::find(const TString & o,size_type from=0) const
```

AST · строки 141–141

```
141 Возвращает find(o.c_str(), from)
```

<a id="sym-1153669"></a>

## uba::TString::replace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 144 · function

```
TString & uba::TString::replace(size_type pos,size_type count,const tchar * s,size_type slen)
```

Границы Ctags · строки 144–168

```
146 Если (pos > m_size)
146   Записывает в pos значение m_size
147 Если (count > m_size - pos)
147   Записывает в count значение m_size - pos
148 Объявляет — size_type newSize = m_size - count + slen;
149 Если (slen != count)
151   Вызывает reserve(newSize)
153   Если (slen < count)
155     Цикл — for (size_type i = pos + slen; i < newSize; ++i)
156       Записывает в m_data[i] значение m_data[i - slen + count]
158   Иначе
160     Цикл — for (size_type i = newSize; i-- > pos + slen; )
161       Записывает в m_data[i] значение m_data[i + count - slen]
164 Цикл — for (size_type i = 0; i < slen; ++i)
164   Записывает в m_data[pos + i] значение s[i]
165 Записывает в m_size значение newSize
166 Если (m_data)
166   Записывает в m_data[m_size] значение 0
167 Возвращает *this
```

<a id="sym-1153670"></a>

## uba::TString::replace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 170 · function

```
TString & uba::TString::replace(size_type pos,size_type count,const tchar * s)
```

Границы Ctags · строки 170–173

```
172 Возвращает replace(pos, count, s, s ? strlen_tchar(s) : 0)
```

<a id="sym-1153671"></a>

## uba::TString::replace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 175 · function

```
TString & uba::TString::replace(size_type pos,size_type count,const TString & o)
```

Возвращает результат replace с аргументами pos, count, o.m_data, o.m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–178

```
177 Возвращает replace(pos, count, o.m_data, o.m_size)
```

<a id="sym-1153672"></a>

## uba::TString::assign

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 180 · function

```
TString & uba::TString::assign(const tchar * s)
```

Границы Ctags · строки 180–180

```
180 Записывает в *this значение s
180 Возвращает *this
```

<a id="sym-1153673"></a>

## uba::TString::assign

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 181 · function

```
TString & uba::TString::assign(const tchar * s,size_type n)
```

Границы Ctags · строки 181–181

```
181 Вызывает clear()
181 Вызывает assign_raw(s, n)
181 Возвращает *this
```

<a id="sym-1153674"></a>

## uba::TString::assign

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 182 · function

```
TString & uba::TString::assign(const TString & o)
```

Границы Ctags · строки 182–182

```
182 Записывает в *this значение o
182 Возвращает *this
```

<a id="sym-1153675"></a>

## uba::TString::assign

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 183 · function

```
TString & uba::TString::assign(size_type n,tchar c)
```

Границы Ctags · строки 183–191

```
185 Вызывает clear()
186 Вызывает reserve(n)
187 Цикл — for (size_type i = 0; i < n; ++i)
187   Записывает в m_data[i] значение c
188 Записывает в m_size значение n
189 Если (m_data)
189   Записывает в m_data[m_size] значение 0
190 Возвращает *this
```

<a id="sym-1153676"></a>

## uba::TString::assign

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 196 · function

```
TString & uba::TString::assign(InputIt first,InputIt last)
```

Границы Ctags · строки 196–201

```
198 Вызывает clear()
199 Цикл с условием — while (first != last)
199   Вызывает push_back(tchar(*first++))
200 Возвращает *this
```

<a id="sym-1153677"></a>

## uba::TString::substr

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 204 · function

```
TString uba::TString::substr(size_type pos=0,size_type count=npos) const
```

AST · строки 204–209

```
206 Если (pos > m_size)
206   Записывает в pos значение m_size
207 Объявляет — size_type n = (count == npos || count > m_size - pos) ? m_size - pos : count;
208 Возвращает TString(m_data + pos, n)
```

<a id="sym-1153678"></a>

## uba::TString::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 212 · function

```
TString & uba::TString::erase(size_type pos,size_type count=npos)
```

Границы Ctags · строки 212–222

```
214 Если (pos > m_size)
214   Возвращает *this
215 Если (count > m_size - pos)
215   Записывает в count значение m_size - pos
216 Если (!count)
216   Возвращает *this
217 Цикл — for (size_type i = pos; i + count < m_size; ++i)
218   Записывает в m_data[i] значение m_data[i + count]
219 Обновляет m_size операцией -= с count
220 Если (m_data)
220   Записывает в m_data[m_size] значение 0
221 Возвращает *this
```

<a id="sym-1153679"></a>

## uba::TString::clear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 224 · function

```
void uba::TString::clear()
```

AST · строки 224–228

```
226 Записывает в m_size значение 0
227 Если (m_data)
227   Записывает в m_data[0] значение 0
```

<a id="sym-1153680"></a>

## uba::TString::reserve

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 230 · function

```
void uba::TString::reserve(size_type n)
```

AST · строки 230–247

```
233 Объявляет — size_type need = n + 1;
234 Если (need <= m_capacity)
234   Завершает вызов без значения
235 Объявляет — tchar* nd = (tchar*)m_alloc.Allocate(sizeof(tchar)*need, alignof(tchar));
236 Если (m_data)
238   Цикл — for (size_type i = 0; i <= m_size; ++i)
238     Записывает в nd[i] значение m_data[i]
239   Вызывает m_alloc.Deallocate(m_data, sizeof(tchar)*m_capacity, alignof(tchar))
241 Иначе
243   Записывает в nd[0] значение 0
245 Записывает в m_data значение nd
246 Записывает в m_capacity значение need
```

<a id="sym-1153681"></a>

## uba::TString::resize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 249 · function

```
void uba::TString::resize(size_type n)
```

AST · строки 249–255

```
251 Вызывает reserve(n)
252 Если (n > m_size)
252   Цикл — for (size_type i = m_size; i < n; ++i)
252     Записывает в m_data[i] значение 0
253 Записывает в m_size значение n
254 Если (m_data)
254   Записывает в m_data[m_size] значение 0
```

<a id="sym-1153682"></a>

## uba::TString::append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 257 · function

```
TString & uba::TString::append(const tchar * s,size_type n)
```

Границы Ctags · строки 257–265

```
259 Если (!s || !n)
259   Возвращает *this
260 Вызывает reserve(m_size + n)
261 Цикл — for (size_type i = 0; i < n; ++i)
261   Записывает в m_data[m_size + i] значение s[i]
262 Обновляет m_size операцией += с n
263 Записывает в m_data[m_size] значение 0
264 Возвращает *this
```

<a id="sym-1153683"></a>

## uba::TString::append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 267 · function

```
TString & uba::TString::append(const tchar * s)
```

Границы Ctags · строки 267–270

```
269 Возвращает append(s, s ? strlen_tchar(s) : 0)
```

<a id="sym-1153684"></a>

## uba::TString::append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 272 · function

```
TString & uba::TString::append(const TString & o)
```

Возвращает результат append с аргументами o.m_data, o.m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 272–272

```
272 Возвращает append(o.m_data, o.m_size)
```

<a id="sym-1153685"></a>

## uba::TString::operator +=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 274 · function

```
TString & uba::TString::operator +=(const tchar * s)
```

Возвращает результат append с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–274

```
274 Возвращает append(s)
```

<a id="sym-1153686"></a>

## uba::TString::operator +=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 275 · function

```
TString & uba::TString::operator +=(const TString & o)
```

Возвращает результат append с аргументами o. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–275

```
275 Возвращает append(o)
```

<a id="sym-1153687"></a>

## uba::TString::operator +=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 276 · function

```
TString & uba::TString::operator +=(tchar c)
```

Границы Ctags · строки 276–282

```
278 Вызывает reserve(m_size + 1)
279 Записывает в m_data[m_size++] значение c
280 Записывает в m_data[m_size] значение 0
281 Возвращает *this
```

<a id="sym-1153688"></a>

## uba::TString::push_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 284 · function

```
void uba::TString::push_back(tchar c)
```

AST · строки 284–284

```
284 Обновляет *this операцией += с c
```

<a id="sym-1153689"></a>

## uba::TString::swap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 286 · function

```
void uba::TString::swap(TString & o)
```

AST · строки 286–291

```
288 Объявляет — tchar* td = m_data;
288 Записывает в m_data значение o.m_data
288 Записывает в o.m_data значение td
289 Объявляет — size_type ts = m_size;
289 Записывает в m_size значение o.m_size
289 Записывает в o.m_size значение ts
290 Объявляет — size_type tc = m_capacity;
290 Записывает в m_capacity значение o.m_capacity
290 Записывает в o.m_capacity значение tc
```

<a id="sym-1153690"></a>

## uba::TString::compare

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 294 · function

```
int uba::TString::compare(const TString & o) const
```

Возвращает результат compare_raw с аргументами m_data, m_size, o.m_data, o.m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает compare_raw(m_data, m_size, o.m_data, o.m_size)
```

<a id="sym-1153691"></a>

## uba::TString::compare

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 295 · function

```
int uba::TString::compare(const tchar * s) const
```

AST · строки 295–299

```
297 Объявляет — size_type n = s ? strlen_tchar(s) : 0;
298 Возвращает compare_raw(m_data, m_size, s, n)
```

<a id="sym-1153692"></a>

## uba::TString::compare

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 302 · function

```
int uba::TString::compare(size_type pos,size_type count,const tchar * s,size_type slen) const
```

AST · строки 302–307

```
304 Если (pos > m_size)
304   Записывает в pos значение m_size
305 Если (count > m_size - pos)
305   Записывает в count значение m_size - pos
306 Возвращает compare_raw(m_data + pos, count, s, slen)
```

<a id="sym-1153693"></a>

## uba::TString::compare

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 308 · function

```
int uba::TString::compare(size_type pos,size_type count,const tchar * s) const
```

AST · строки 308–311

```
310 Возвращает compare(pos, count, s, s ? strlen_tchar(s) : 0)
```

<a id="sym-1153694"></a>

## uba::TString::compare

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 312 · function

```
int uba::TString::compare(size_type pos,size_type count,const TString & o) const
```

Возвращает результат compare с аргументами pos, count, o.m_data, o.m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает compare(pos, count, o.m_data, o.m_size)
```

<a id="sym-1153695"></a>

## uba::TString::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 317 · function

```
bool uba::TString::operator ==(const TString & o) const
```

AST · строки 317–322

```
319 Если (m_size != o.m_size)
319   Возвращает false
320 Цикл — for (size_type i = 0; i < m_size; ++i)
320   Если (m_data[i] != o.m_data[i])
320     Возвращает false
321 Возвращает true
```

<a id="sym-1153696"></a>

## uba::TString::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 323 · function

```
bool uba::TString::operator !=(const TString & o) const
```

AST · строки 323–323

```
323 Возвращает !(*this == o)
```

<a id="sym-1153697"></a>

## uba::TString::operator <

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 324 · function

```
bool uba::TString::operator <(const TString & o) const
```

AST · строки 324–324

```
324 Возвращает compare(o) < 0
```

<a id="sym-1153698"></a>

## uba::TString::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 326 · function

```
bool uba::TString::operator ==(const tchar * s) const
```

AST · строки 326–332

```
328 Объявляет — size_type n = s ? strlen_tchar(s) : 0;
329 Если (m_size != n)
329   Возвращает false
330 Цикл — for (size_type i = 0; i < n; ++i)
330   Если (m_data[i] != s[i])
330     Возвращает false
331 Возвращает true
```

<a id="sym-1153699"></a>

## uba::TString::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 333 · function

```
bool uba::TString::operator !=(const tchar * s) const
```

AST · строки 333–333

```
333 Возвращает !(*this == s)
```

<a id="sym-1153700"></a>

## uba::TString::empty_str

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 336 · function

```
const tchar * uba::TString::empty_str()
```

AST · строки 336–336

```
336 Объявляет — static const tchar z[1] = { 0 };
336 Возвращает z
```

<a id="sym-1153701"></a>

## uba::TString::strlen_tchar

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 338 · function

```
size_type uba::TString::strlen_tchar(const tchar * s)
```

AST · строки 338–343

```
340 Объявляет — size_type n = 0;
341 Цикл с условием — while (s[n])
341   Операция — ++n
342 Возвращает n
```

<a id="sym-1153702"></a>

## uba::TString::compare_raw

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 345 · function

```
int uba::TString::compare_raw(const tchar * a,size_type an,const tchar * b,size_type bn)
```

AST · строки 345–356

```
347 Объявляет — size_type m = an < bn ? an : bn;
348 Цикл — for (size_type i = 0; i < m; ++i)
350   Если (a[i] < b[i])
350     Возвращает -1
351   Если (a[i] > b[i])
351     Возвращает 1
353 Если (an < bn)
353   Возвращает -1
354 Если (an > bn)
354   Возвращает 1
355 Возвращает 0
```

<a id="sym-1153703"></a>

## uba::TString::assign_raw

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 358 · function

```
void uba::TString::assign_raw(const tchar * s,size_type n)
```

AST · строки 358–365

```
360 Если (n == 0)
360   Завершает вызов без значения
361 Вызывает reserve(n)
362 Цикл — for (size_type i = 0; i < n; ++i)
362   Записывает в m_data[i] значение s[i]
363 Записывает в m_size значение n
364 Записывает в m_data[m_size] значение 0
```

<a id="sym-1153704"></a>

## uba::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 374 · function

```
bool uba::operator ==(const tchar * s,const TString & t)
```

Результат определяет оператор == для левого операнда t и правого операнда s.

AST · строки 374–374

```
374 Возвращает t == s
```

<a id="sym-1153705"></a>

## uba::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 375 · function

```
bool uba::operator !=(const tchar * s,const TString & t)
```

Результат определяет оператор != для левого операнда t и правого операнда s.

AST · строки 375–375

```
375 Возвращает t != s
```

<a id="sym-1153706"></a>

## uba::operator <

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 379 · function

```
bool uba::operator <(const TString & a,const tchar * b)
```

AST · строки 379–379

```
379 Возвращает a.compare(b) < 0
```

<a id="sym-1153707"></a>

## uba::operator <

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 380 · function

```
bool uba::operator <(const tchar * a,const TString & b)
```

AST · строки 380–380

```
380 Возвращает b.compare(a) > 0
```

<a id="sym-1153708"></a>

## uba::operator +

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 383 · function

```
TString uba::operator +(const TString & a,const TString & b)
```

AST · строки 383–386

```
385 Объявляет — TString r;
385 Вызывает r.reserve(a.size() + b.size())
385 Обновляет r операцией += с a
385 Обновляет r операцией += с b
385 Возвращает r
```

<a id="sym-1153709"></a>

## uba::operator +

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 387 · function

```
TString uba::operator +(const TString & a,const tchar * b)
```

AST · строки 387–390

```
389 Объявляет — TString r;
389 Обновляет r операцией += с a
389 Обновляет r операцией += с b
389 Возвращает r
```

<a id="sym-1153710"></a>

## uba::operator +

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 391 · function

```
TString uba::operator +(const tchar * a,const TString & b)
```

AST · строки 391–394

```
393 Объявляет — TString r;
393 Обновляет r операцией += с a
393 Обновляет r операцией += с b
393 Возвращает r
```

<a id="sym-1153711"></a>

## uba::operator +

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 395 · function

```
TString uba::operator +(const TString & a,tchar b)
```

AST · строки 395–398

```
397 Объявляет — TString r;
397 Обновляет r операцией += с a
397 Обновляет r операцией += с b
397 Возвращает r
```

<a id="sym-1153712"></a>

## uba::operator +

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 399 · function

```
TString uba::operator +(tchar a,const TString & b)
```

AST · строки 399–402

```
401 Объявляет — TString r;
401 Обновляет r операцией += с a
401 Обновляет r операцией += с b
401 Возвращает r
```

<a id="sym-1153713"></a>

## std::hash::operator ()

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaString.h, строка 412 · function

```
size_t std::hash::operator ()(const uba::TString & s) const
```

AST · строки 412–424

```
415 Объявляет — uba::u64 h = 14695981039346656037ull;
416 Объявляет — const uba::u8* p = reinterpret_cast<const uba::u8*>(s.data());
417 Объявляет — uba::u64 n = s.size() * sizeof(uba::tchar);
418 Цикл — for (uba::u64 i = 0; i < n; ++i)
420   Обновляет h операцией ^= с p[i]
421   Обновляет h операцией *= с 1099511628211ull
423 Возвращает static_cast<size_t>(h)
```

<a id="sym-1153714"></a>

## uba::StartsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 15 · prototype

```
bool uba::StartsWith(const tchar * data,const tchar * str,bool ignoreCase=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153715"></a>

## uba::EndsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 16 · prototype

```
bool uba::EndsWith(const tchar * str,u64 strLen,const tchar * value,u64 valueLen,bool ignoreCase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153716"></a>

## uba::Contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 17 · prototype

```
bool uba::Contains(const tchar * str,const tchar * sub,bool ignoreCase=true,const tchar ** pos=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153717"></a>

## uba::Equals

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 18 · prototype

```
bool uba::Equals(const tchar * str1,const tchar * str2,bool ignoreCase=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153718"></a>

## uba::Equals

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 19 · prototype

```
bool uba::Equals(const tchar * str1,const tchar * str2,u64 count,bool ignoreCase=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153719"></a>

## uba::Replace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 20 · prototype

```
void uba::Replace(tchar * str,tchar from,tchar to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153720"></a>

## uba::FixPathSeparators

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 21 · prototype

```
void uba::FixPathSeparators(tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153721"></a>

## uba::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 22 · prototype

```
bool uba::Parse(u64 & out,const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153722"></a>

## uba::ToLower

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 23 · function

```
void uba::ToLower(tchar * str)
```

AST · строки 23–23

```
23 Цикл с условием — while (tchar c = *str)
23   Если (c >= 'A' && c <= 'Z')
23     Записывает в *str значение c - 'A' + 'a'
23   Операция — ++str
```

<a id="sym-1153723"></a>

## uba::ToLower

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 24 · function

```
tchar uba::ToLower(tchar c)
```

AST · строки 24–24

```
24 Возвращает (c >= 'A' && c <= 'Z') ? (c - 'A' + 'a') : c
```

<a id="sym-1153724"></a>

## uba::ToUpper

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 25 · function

```
tchar uba::ToUpper(tchar c)
```

AST · строки 25–25

```
25 Возвращает (c >= 'a' && c <= 'z') ? (c - 'a' + 'A') : c
```

<a id="sym-1153725"></a>

## uba::GetFileName

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 26 · prototype

```
const tchar * uba::GetFileName(const tchar * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153726"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 33 · function

```
StringBufferBase & uba::StringBufferBase::Append(const StringBufferBase & str)
```

Возвращает результат Append с аргументами str.data, str.count. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–33

```
33 Возвращает Append(str.data, str.count)
```

<a id="sym-1153727"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 34 · function

```
StringBufferBase & uba::StringBufferBase::Append(const TString & str)
```

Границы Ctags · строки 34–34

```
34 Возвращает Append(str.data(), str.size())
```

<a id="sym-1153728"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 35 · prototype

```
StringBufferBase & uba::StringBufferBase::Append(const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153729"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 36 · function

```
StringBufferBase & uba::StringBufferBase::Append(const tchar c)
```

Возвращает результат Append с аргументами &c, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–36

```
36 Возвращает Append(&c, 1)
```

<a id="sym-1153730"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 37 · prototype

```
StringBufferBase & uba::StringBufferBase::Append(const tchar * str,u64 charCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153731"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 38 · prototype

```
StringBufferBase & uba::StringBufferBase::Append(StringView view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153732"></a>

## uba::StringBufferBase::Appendf

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 39 · prototype

```
StringBufferBase & uba::StringBufferBase::Appendf(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153733"></a>

## uba::StringBufferBase::AppendDir

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 40 · prototype

```
StringBufferBase & uba::StringBufferBase::AppendDir(const StringBufferBase & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153734"></a>

## uba::StringBufferBase::AppendDir

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 41 · prototype

```
StringBufferBase & uba::StringBufferBase::AppendDir(const tchar * dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153735"></a>

## uba::StringBufferBase::AppendFileName

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 42 · prototype

```
StringBufferBase & uba::StringBufferBase::AppendFileName(const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153736"></a>

## uba::StringBufferBase::AppendHex

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 43 · prototype

```
StringBufferBase & uba::StringBufferBase::AppendHex(u64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153737"></a>

## uba::StringBufferBase::AppendBase62

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 44 · prototype

```
StringBufferBase & uba::StringBufferBase::AppendBase62(u64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153738"></a>

## uba::StringBufferBase::AppendValue

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 45 · prototype

```
StringBufferBase & uba::StringBufferBase::AppendValue(u64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153739"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 46 · prototype

```
StringBufferBase & uba::StringBufferBase::Append(const tchar * format,va_list & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153740"></a>

## uba::StringBufferBase::Prepend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 47 · prototype

```
StringBufferBase & uba::StringBufferBase::Prepend(StringView view,u32 overwriteCount=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153741"></a>

## uba::StringBufferBase::Resize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 48 · prototype

```
StringBufferBase & uba::StringBufferBase::Resize(u64 newSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153742"></a>

## uba::StringBufferBase::Clear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 49 · prototype

```
StringBufferBase & uba::StringBufferBase::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153743"></a>

## uba::StringBufferBase::ReadString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 51 · prototype

```
StringBufferBase & uba::StringBufferBase::ReadString(BinaryReader & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153744"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 54 · prototype

```
StringBufferBase & uba::StringBufferBase::Append(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153745"></a>

## uba::StringBufferBase::Append

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 55 · prototype

```
StringBufferBase & uba::StringBufferBase::Append(const char * str,u32 charCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153746"></a>

## uba::StringBufferBase::Join

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 59 · prototype

```
StringBufferBase & uba::StringBufferBase::Join(const Container & c,const Func & f,const tchar * separator=TC (","))
```

[Разбор связанной реализации](symbols-1154.md#sym-1153825)

<a id="sym-1153747"></a>

## uba::StringBufferBase::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 61 · function

```
tchar uba::StringBufferBase::operator [](u64 i) const
```

Возвращает результат индексирования data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа data.

AST · строки 61–61

```
61 Возвращает data[i]
```

<a id="sym-1153748"></a>

## uba::StringBufferBase::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 62 · function

```
tchar & uba::StringBufferBase::operator [](u64 i)
```

Возвращает результат индексирования data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа data.

Границы Ctags · строки 62–62

```
62 Возвращает data[i]
```

<a id="sym-1153749"></a>

## uba::StringBufferBase::IsEmpty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 64 · function

```
bool uba::StringBufferBase::IsEmpty() const
```

Результат определяет оператор == для левого операнда count и правого операнда 0.

AST · строки 64–64

```
64 Возвращает count == 0
```

<a id="sym-1153750"></a>

## uba::StringBufferBase::StartsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 65 · function

```
bool uba::StringBufferBase::StartsWith(const tchar * str,bool ignoreCase=true) const
```

Возвращает результат uba::StartsWith с аргументами data, str, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает uba::StartsWith(data, str, ignoreCase)
```

<a id="sym-1153751"></a>

## uba::StringBufferBase::StartsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 66 · prototype

```
bool uba::StringBufferBase::StartsWith(StringView str,bool ignoreCase=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153752"></a>

## uba::StringBufferBase::EndsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 67 · prototype

```
bool uba::StringBufferBase::EndsWith(const tchar * value,bool ignoreCase=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153753"></a>

## uba::StringBufferBase::EndsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 68 · prototype

```
bool uba::StringBufferBase::EndsWith(StringView value,bool ignoreCase=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153754"></a>

## uba::StringBufferBase::Contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 69 · prototype

```
bool uba::StringBufferBase::Contains(tchar c) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153755"></a>

## uba::StringBufferBase::Contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 70 · function

```
bool uba::StringBufferBase::Contains(const tchar * str,bool ignoreCase=true,const tchar ** pos=nullptr) const
```

Возвращает результат uba::Contains с аргументами data, str, ignoreCase, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает uba::Contains(data, str, ignoreCase, pos)
```

<a id="sym-1153756"></a>

## uba::StringBufferBase::Equals

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 71 · function

```
bool uba::StringBufferBase::Equals(const tchar * str,bool ignoreCase=true) const
```

Возвращает результат uba::Equals с аргументами data, str, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает uba::Equals(data, str, ignoreCase)
```

<a id="sym-1153757"></a>

## uba::StringBufferBase::Equals

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 72 · prototype

```
bool uba::StringBufferBase::Equals(StringView str,bool ignoreCase=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153758"></a>

## uba::StringBufferBase::First

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 73 · prototype

```
const tchar * uba::StringBufferBase::First(tchar c,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153759"></a>

## uba::StringBufferBase::Last

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 74 · prototype

```
const tchar * uba::StringBufferBase::Last(tchar c,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153760"></a>

## uba::StringBufferBase::GetFileName

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 75 · function

```
const tchar * uba::StringBufferBase::GetFileName() const
```

Возвращает результат uba::GetFileName с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает uba::GetFileName(data)
```

<a id="sym-1153761"></a>

## uba::StringBufferBase::Replace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 76 · function

```
StringBufferBase & uba::StringBufferBase::Replace(tchar from,tchar to)
```

Границы Ctags · строки 76–76

```
76 Вызывает uba::Replace(data, from, to)
76 Возвращает *this
```

<a id="sym-1153762"></a>

## uba::StringBufferBase::EnsureEndsWithSlash

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 78 · prototype

```
StringBufferBase & uba::StringBufferBase::EnsureEndsWithSlash()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153763"></a>

## uba::StringBufferBase::FixPathSeparators

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 79 · prototype

```
StringBufferBase & uba::StringBufferBase::FixPathSeparators()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153764"></a>

## uba::StringBufferBase::MakeLower

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 80 · prototype

```
StringBufferBase & uba::StringBufferBase::MakeLower()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153765"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 82 · prototype

```
bool uba::StringBufferBase::Parse(u64 & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153766"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 83 · prototype

```
bool uba::StringBufferBase::Parse(u32 & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153767"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 84 · prototype

```
bool uba::StringBufferBase::Parse(u16 & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153768"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 85 · prototype

```
bool uba::StringBufferBase::Parse(bool & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153769"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 86 · prototype

```
bool uba::StringBufferBase::Parse(float & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153770"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 87 · prototype

```
bool uba::StringBufferBase::Parse(TString & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153771"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 88 · prototype

```
bool uba::StringBufferBase::Parse(StringBufferBase & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153772"></a>

## uba::StringBufferBase::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 89 · prototype

```
u32 uba::StringBufferBase::Parse(char * out,u64 outCapacity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153773"></a>

## uba::StringBufferBase::ToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 91 · function

```
TString uba::StringBufferBase::ToString() const
```

Возвращает результат TString с аргументами data, data + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает TString(data, data + count)
```

<a id="sym-1153774"></a>

## uba::StringBufferBase::ToStringAndClear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 92 · function

```
TString uba::StringBufferBase::ToStringAndClear()
```

AST · строки 92–92

```
92 Объявляет — TString s(data, data + count);
92 Вызывает Clear()
92 Возвращает s
```

<a id="sym-1153775"></a>

## uba::StringBufferBase::ToFalse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 93 · function

```
bool uba::StringBufferBase::ToFalse() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-1153776"></a>

## uba::StringBufferBase::StringBufferBase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 100 · function

```
uba::StringBufferBase::StringBufferBase(u32 c)
```

AST · строки 100–100

```
100 Инициализирует — : capacity(c)
100 Записывает в count значение 0
100 Записывает в *data значение 0
```

<a id="sym-1153777"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 109 · function

```
uba::StringView::StringView()
```

AST · строки 109–109

```
109 Инициализирует — : data(TC("")), count(0)
109 Пустое тело функции.
```

<a id="sym-1153778"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 110 · function

```
uba::StringView::StringView(NoInitEnum)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1153779"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 111 · prototype

```
uba::StringView::StringView(const StringView &)
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153780"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 112 · function

```
uba::StringView::StringView(const tchar * d,u32 c)
```

AST · строки 112–112

```
112 Инициализирует — : data(d), count(c)
112 Пустое тело функции.
```

<a id="sym-1153781"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 113 · function

```
uba::StringView::StringView(const StringBufferBase & sb)
```

AST · строки 113–113

```
113 Инициализирует — : data(sb.data), count(sb.count)
113 Пустое тело функции.
```

<a id="sym-1153782"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 114 · prototype

```
uba::StringView::StringView(const tchar * d)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153783"></a>

## uba::StringView::StringView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 115 · function

```
uba::StringView::StringView(const TString & str)
```

AST · строки 115–115

```
115 Инициализирует — : data(str.data()), count(u32(str.size()))
115 Пустое тело функции.
```

<a id="sym-1153784"></a>

## uba::StringView::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 117 · function

```
tchar uba::StringView::operator [](u64 i) const
```

Возвращает результат индексирования data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа data.

AST · строки 117–117

```
117 Возвращает data[i]
```

<a id="sym-1153785"></a>

## uba::StringView::Last

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 118 · function

```
tchar uba::StringView::Last()
```

AST · строки 118–118

```
118 Возвращает count ? data[count - 1] : 0
```

<a id="sym-1153786"></a>

## uba::StringView::IsEmpty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 120 · function

```
bool uba::StringView::IsEmpty() const
```

Результат определяет оператор == для левого операнда count и правого операнда 0.

AST · строки 120–120

```
120 Возвращает count == 0
```

<a id="sym-1153787"></a>

## uba::StringView::IsTerminated

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 121 · function

```
bool uba::StringView::IsTerminated() const
```

AST · строки 121–121

```
121 Возвращает data[count] == 0
```

<a id="sym-1153788"></a>

## uba::StringView::StartsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 122 · prototype

```
bool uba::StringView::StartsWith(StringView str,bool ignoreCase=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153789"></a>

## uba::StringView::StartsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 123 · function

```
bool uba::StringView::StartsWith(const tchar * str,bool ignoreCase=true) const
```

Возвращает результат uba::StartsWith с аргументами data, str, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает uba::StartsWith(data, str, ignoreCase)
```

<a id="sym-1153790"></a>

## uba::StringView::EndsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 124 · function

```
bool uba::StringView::EndsWith(StringView value,bool ignoreCase=true) const
```

Возвращает результат uba::EndsWith с аргументами data, count, value.data, value.count, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает uba::EndsWith(data, count, value.data, value.count, ignoreCase)
```

<a id="sym-1153791"></a>

## uba::StringView::EndsWith

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 125 · prototype

```
bool uba::StringView::EndsWith(const tchar * value,bool ignoreCase=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153792"></a>

## uba::StringView::Contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 126 · prototype

```
bool uba::StringView::Contains(tchar c,u32 * outPos=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153793"></a>

## uba::StringView::Contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 127 · function

```
bool uba::StringView::Contains(const tchar * str,bool ignoreCase=true) const
```

Возвращает результат uba::Contains с аргументами data, str, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает uba::Contains(data, str, ignoreCase)
```

<a id="sym-1153794"></a>

## uba::StringView::Contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 128 · function

```
bool uba::StringView::Contains(StringView str,bool ignoreCase=true) const
```

Возвращает результат uba::Contains с аргументами data, str.data, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает uba::Contains(data, str.data, ignoreCase)
```

<a id="sym-1153795"></a>

## uba::StringView::Equals

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 129 · function

```
bool uba::StringView::Equals(const tchar * str,bool ignoreCase=true) const
```

Возвращает результат uba::Equals с аргументами data, str, ignoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает uba::Equals(data, str, ignoreCase)
```

<a id="sym-1153796"></a>

## uba::StringView::Equals

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 130 · function

```
bool uba::StringView::Equals(StringView str,bool ignoreCase=true) const
```

AST · строки 130–130

```
130 Возвращает count == str.count && uba::Equals(data, str.data, count, ignoreCase)
```

<a id="sym-1153797"></a>

## uba::StringView::GetFileName

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 131 · prototype

```
StringView uba::StringView::GetFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153798"></a>

## uba::StringView::GetPath

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 132 · prototype

```
StringView uba::StringView::GetPath(bool keepLastSlash=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153799"></a>

## uba::StringView::Skip

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 133 · function

```
StringView uba::StringView::Skip(u32 skipCount) const
```

Возвращает результат StringView с аргументами data + skipCount, count - skipCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает StringView(data + skipCount, count - skipCount)
```

<a id="sym-1153800"></a>

## uba::StringView::RemoveSuffix

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 134 · function

```
StringView uba::StringView::RemoveSuffix(u32 removeCount)
```

Возвращает результат StringView с аргументами data, count - removeCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает StringView(data, count - removeCount)
```

<a id="sym-1153801"></a>

## uba::StringView::SubStr

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 135 · function

```
StringView uba::StringView::SubStr(u32 startOffset,u32 length) const
```

Возвращает результат StringView с аргументами data + startOffset, length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает StringView(data + startOffset, length)
```

<a id="sym-1153802"></a>

## uba::StringView::Trim

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 136 · prototype

```
StringView uba::StringView::Trim()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153803"></a>

## uba::StringView::CheckTerminated

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 138 · prototype

```
const tchar * uba::StringView::CheckTerminated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153804"></a>

## uba::StringView::ToString

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 140 · function

```
TString uba::StringView::ToString() const
```

Возвращает результат TString с аргументами data, data + count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает TString(data, data + count)
```

<a id="sym-1153805"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 142 · prototype

```
bool uba::StringView::Parse(u64 & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153806"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 143 · prototype

```
bool uba::StringView::Parse(u32 & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153807"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 144 · prototype

```
bool uba::StringView::Parse(u16 & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153808"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 145 · prototype

```
bool uba::StringView::Parse(bool & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153809"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 146 · prototype

```
bool uba::StringView::Parse(float & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153810"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 147 · prototype

```
bool uba::StringView::Parse(TString & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153811"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 148 · prototype

```
bool uba::StringView::Parse(StringBufferBase & out,u64 offset=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153812"></a>

## uba::StringView::Parse

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 149 · prototype

```
u32 uba::StringView::Parse(char * out,u64 outCapacity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153813"></a>

## uba::ToView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 155 · prototype

```
StringView uba::ToView(const tchar * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153814"></a>

## uba::ToView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 156 · prototype

```
StringView uba::ToView(StringView sv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153815"></a>

## uba::ToView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 157 · prototype

```
StringView uba::ToView(StringBufferBase & sb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153816"></a>

## uba::AsView

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 160 · function

```
StringView uba::AsView(T (& buffer)[size])
```

Возвращает результат StringView с аргументами buffer, size-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает StringView(buffer, size-1)
```

<a id="sym-1153817"></a>

## uba::StringBuffer::StringBuffer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 170 · function

```
uba::StringBuffer::StringBuffer()
```

AST · строки 170–170

```
170 Инициализирует — : StringBufferBase(Capacity)
170 Записывает в *buf значение 0
```

<a id="sym-1153818"></a>

## uba::StringBuffer::StringBuffer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 171 · function

```
uba::StringBuffer::StringBuffer(const TString & str)
```

AST · строки 171–171

```
171 Инициализирует — : StringBufferBase(Capacity)
171 Записывает в *buf значение 0
171 Вызывает Append(str)
```

<a id="sym-1153819"></a>

## uba::StringBuffer::StringBuffer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 172 · function

```
uba::StringBuffer::StringBuffer(const tchar * str)
```

AST · строки 172–172

```
172 Инициализирует — : StringBufferBase(Capacity)
172 Записывает в *buf значение 0
172 Если (str)
172   Вызывает Append(str)
```

<a id="sym-1153820"></a>

## uba::StringBuffer::StringBuffer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 173 · function

```
uba::StringBuffer::StringBuffer(const StringBufferBase & str)
```

AST · строки 173–173

```
173 Инициализирует — : StringBufferBase(Capacity)
173 Записывает в *buf значение 0
173 Вызывает Append(str)
```

<a id="sym-1153821"></a>

## uba::StringBuffer::StringBuffer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 174 · function

```
uba::StringBuffer::StringBuffer(StringView str)
```

AST · строки 174–174

```
174 Инициализирует — : StringBufferBase(Capacity)
174 Записывает в *buf значение 0
174 Вызывает Append(str)
```

<a id="sym-1153822"></a>

## uba::LastErrorToText::LastErrorToText

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 183 · prototype

```
uba::LastErrorToText::LastErrorToText()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153823"></a>

## uba::LastErrorToText::LastErrorToText

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 184 · prototype

```
uba::LastErrorToText::LastErrorToText(u32 lastError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153824"></a>

## uba::LastErrorToText::operator const tchar*

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 185 · function

```
uba::LastErrorToText::operator const tchar*() const
```

Границы Ctags · строки 185–185

```
185 Возвращает data
```

<a id="sym-1153825"></a>

## uba::StringBufferBase::Join

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaStringBuffer.h, строка 189 · function

```
StringBufferBase & uba::StringBufferBase::Join(const Container & c,const Func & f,const tchar * separator)
```

Границы Ctags · строки 189–200

```
191 Объявляет — bool isFirst = true;
192 Перебор — for (auto& e : c)
194   Если (!isFirst)
195     Вызывает Append(separator)
196   Записывает в isFirst значение false
197   Вызывает f(e)
199 Возвращает *this
```

<a id="sym-1153826"></a>

## uba::AtomicU64::AtomicU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 23 · function

```
uba::AtomicU64::AtomicU64(u64 initialValue=0)
```

AST · строки 23–23

```
23 Инициализирует — : Atomic<u64>(initialValue)
23 Пустое тело функции.
```

<a id="sym-1153827"></a>

## uba::AtomicU64::AtomicU64

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 24 · function

```
uba::AtomicU64::AtomicU64(AtomicU64 && o)
```

AST · строки 24–24

```
24 Инициализирует — : Atomic<u64>(o.load())
24 Пустое тело функции.
```

<a id="sym-1153828"></a>

## uba::AtomicU64::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 25 · function

```
void uba::AtomicU64::operator =(u64 o)
```

Передаёт управление store с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает store(o)
```

<a id="sym-1153829"></a>

## uba::AtomicU64::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 26 · function

```
void uba::AtomicU64::operator =(const AtomicU64 & o)
```

Передаёт управление store с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает store(o)
```

<a id="sym-1153830"></a>

## uba::AtomicMax

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 30 · prototype

```
void uba::AtomicMax(Atomic<T> & target,T value)
```

[Разбор связанной реализации](symbols-1154.md#sym-1153895)

<a id="sym-1153831"></a>

## uba::CriticalSection::CriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 38 · prototype

```
uba::CriticalSection::CriticalSection()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153832"></a>

## uba::CriticalSection::TryEnter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 40 · prototype

```
bool uba::CriticalSection::TryEnter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153833"></a>

## uba::CriticalSection::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 41 · prototype

```
void uba::CriticalSection::Enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153834"></a>

## uba::CriticalSection::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 42 · prototype

```
void uba::CriticalSection::Leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153835"></a>

## uba::CriticalSection::EnterSlow

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 45 · prototype

```
void uba::CriticalSection::EnterSlow(u32 currentState,u32 currentThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153836"></a>

## uba::CriticalSection::WakeWaitingThread

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 46 · prototype

```
void uba::CriticalSection::WakeWaitingThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153837"></a>

## uba::CriticalSection::CriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 55 · prototype

```
uba::CriticalSection::CriticalSection(const CriticalSection &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153838"></a>

## uba::CriticalSection::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 56 · prototype

```
CriticalSection & uba::CriticalSection::operator =(const CriticalSection &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153839"></a>

## uba::CriticalSection::CriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 62 · prototype

```
uba::CriticalSection::CriticalSection(bool recursive=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153840"></a>

## uba::CriticalSection::~CriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 63 · prototype

```
uba::CriticalSection::~CriticalSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153841"></a>

## uba::CriticalSection::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 65 · prototype

```
void uba::CriticalSection::Enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153842"></a>

## uba::CriticalSection::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 66 · prototype

```
void uba::CriticalSection::Leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153843"></a>

## uba::CriticalSection::TryEnter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 68 · prototype

```
bool uba::CriticalSection::TryEnter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153844"></a>

## uba::CriticalSection::CriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 77 · prototype

```
uba::CriticalSection::CriticalSection(const CriticalSection &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153845"></a>

## uba::CriticalSection::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 78 · prototype

```
CriticalSection & uba::CriticalSection::operator =(const CriticalSection &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153846"></a>

## uba::ReaderWriterLock::ReaderWriterLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 88 · prototype

```
uba::ReaderWriterLock::ReaderWriterLock()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153847"></a>

## uba::ReaderWriterLock::TryEnter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 90 · function

```
bool uba::ReaderWriterLock::TryEnter()
```

AST · строки 90–96

```
92 Объявляет — u32 expected = state.load(std::memory_order_relaxed);
93 Возвращает !(expected & (isLockedFlag | readLockCountMask)) && state.compare_exchange_strong(expected, expected | isLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1153848"></a>

## uba::ReaderWriterLock::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 98 · function

```
void uba::ReaderWriterLock::Enter()
```

AST · строки 98–106

```
100 Объявляет — u32 expected = 0;
101 Если (state.compare_exchange_weak(expected, isLockedFlag, std::memory_order_acquire, std::memory_order_relaxed))
103   Завершает вызов без значения
105 Вызывает EnterSlow()
```

<a id="sym-1153849"></a>

## uba::ReaderWriterLock::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 108 · function

```
void uba::ReaderWriterLock::Leave()
```

AST · строки 108–117

```
111 Объявляет — u32 lastState = state.fetch_sub(isLockedFlag, std::memory_order_release);
112 Если (!(lastState & (mayHaveWaitingLockFlag | mayHaveWaitingReadLockFlag)))
114   Завершает вызов без значения
116 Вызывает WakeWaitingThreads(lastState)
```

<a id="sym-1153850"></a>

## uba::ReaderWriterLock::EnterRead

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 119 · function

```
void uba::ReaderWriterLock::EnterRead() const
```

AST · строки 119–129

```
121 Объявляет — u32 expected = state.load(std::memory_order_relaxed);
122 Если (!(expected & (isLockedFlag | mayHaveWaitingLockFlag)) && state.compare_exchange_weak(expected, expected + (1 << readLockCountShift), std::memory_order_acquire, std::memory_order_relaxed))
126   Завершает вызов без значения
128 Вызывает EnterReadSlow()
```

<a id="sym-1153851"></a>

## uba::ReaderWriterLock::LeaveRead

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 131 · function

```
void uba::ReaderWriterLock::LeaveRead() const
```

AST · строки 131–141

```
134 Объявляет — const u32 lastState = state.fetch_sub(1 << readLockCountShift, std::memory_order_release);
135 Объявляет — constexpr u32 wakeState = mayHaveWaitingLockFlag | (1 << readLockCountShift);
136 Если ((lastState & ~mayHaveWaitingReadLockFlag) != wakeState)
138   Завершает вызов без значения
140 Вызывает WakeWaitingThread()
```

<a id="sym-1153852"></a>

## uba::ReaderWriterLock::EnterSlow

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 144 · prototype

```
void uba::ReaderWriterLock::EnterSlow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153853"></a>

## uba::ReaderWriterLock::EnterReadSlow

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 145 · prototype

```
void uba::ReaderWriterLock::EnterReadSlow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153854"></a>

## uba::ReaderWriterLock::WakeWaitingThread

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 146 · prototype

```
void uba::ReaderWriterLock::WakeWaitingThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153855"></a>

## uba::ReaderWriterLock::WakeWaitingThreads

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 147 · prototype

```
void uba::ReaderWriterLock::WakeWaitingThreads(u32 lastState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153856"></a>

## uba::ReaderWriterLock::GetLockAddress

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 149 · prototype

```
const void * uba::ReaderWriterLock::GetLockAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153857"></a>

## uba::ReaderWriterLock::GetReadLockAddress

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 150 · prototype

```
const void * uba::ReaderWriterLock::GetReadLockAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1153858"></a>

## uba::ReaderWriterLock::ReaderWriterLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 160 · prototype

```
uba::ReaderWriterLock::ReaderWriterLock(const ReaderWriterLock &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153859"></a>

## uba::ReaderWriterLock::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 161 · prototype

```
ReaderWriterLock & uba::ReaderWriterLock::operator =(const ReaderWriterLock &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153860"></a>

## uba::ReaderWriterLock::ReaderWriterLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 167 · prototype

```
uba::ReaderWriterLock::ReaderWriterLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153861"></a>

## uba::ReaderWriterLock::~ReaderWriterLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 168 · prototype

```
uba::ReaderWriterLock::~ReaderWriterLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153862"></a>

## uba::ReaderWriterLock::EnterRead

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 170 · prototype

```
void uba::ReaderWriterLock::EnterRead() const
```

[Разбор связанной реализации](symbols-1154.md#sym-1153850)

<a id="sym-1153863"></a>

## uba::ReaderWriterLock::LeaveRead

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 171 · prototype

```
void uba::ReaderWriterLock::LeaveRead() const
```

[Разбор связанной реализации](symbols-1154.md#sym-1153851)

<a id="sym-1153864"></a>

## uba::ReaderWriterLock::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 173 · prototype

```
void uba::ReaderWriterLock::Enter()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153848)

<a id="sym-1153865"></a>

## uba::ReaderWriterLock::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 174 · prototype

```
void uba::ReaderWriterLock::Leave()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153849)

<a id="sym-1153866"></a>

## uba::ReaderWriterLock::TryEnter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 176 · prototype

```
bool uba::ReaderWriterLock::TryEnter()
```

[Разбор связанной реализации](symbols-1154.md#sym-1153847)

<a id="sym-1153867"></a>

## uba::ReaderWriterLock::ReaderWriterLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 188 · prototype

```
uba::ReaderWriterLock::ReaderWriterLock(const ReaderWriterLock &)
```

Явное объявление · строки 188–188

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153868"></a>

## uba::ReaderWriterLock::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 189 · prototype

```
ReaderWriterLock & uba::ReaderWriterLock::operator =(const ReaderWriterLock &)
```

Явное объявление · строки 189–189

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153869"></a>

## uba::GetTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 202 · prototype

```
u64 uba::GetTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153870"></a>

## uba::ContentionTracker::Add

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 203 · function

```
void uba::ContentionTracker::Add(u64 t)
```

AST · строки 203–203

```
203 Обновляет time операцией += с t
203 Операция — ++count
```

<a id="sym-1153871"></a>

## uba::GetContentionTracker

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 204 · prototype

```
ContentionTracker & uba::GetContentionTracker(const char * file,u64 line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1153872"></a>

## uba::ScopedCriticalSection::ScopedCriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 225 · function

```
uba::ScopedCriticalSection::ScopedCriticalSection(MutexType & mutex)
```

AST · строки 225–225

```
225 Инициализирует — : m_mutex(mutex), m_active(true)
225 Вызывает mutex.Enter()
```

<a id="sym-1153873"></a>

## uba::ScopedCriticalSection::~ScopedCriticalSection

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 226 · function

```
uba::ScopedCriticalSection::~ScopedCriticalSection()
```

Передаёт управление Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–226

```
226 Вызывает Leave()
```

<a id="sym-1153874"></a>

## uba::ScopedCriticalSection::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 227 · function

```
void uba::ScopedCriticalSection::Enter()
```

AST · строки 227–227

```
227 Если (m_active)
227   Завершает вызов без значения
227 Вызывает m_mutex.Enter()
227 Записывает в m_active значение true
```

<a id="sym-1153875"></a>

## uba::ScopedCriticalSection::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 228 · function

```
void uba::ScopedCriticalSection::Leave()
```

AST · строки 228–228

```
228 Если (!m_active)
228   Завершает вызов без значения
228 Вызывает m_mutex.Leave()
228 Записывает в m_active значение false
```

<a id="sym-1153876"></a>

## uba::ScopedReadLock::ScopedReadLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 239 · function

```
uba::ScopedReadLock::ScopedReadLock(const ReaderWriterLock & lock)
```

AST · строки 239–239

```
239 Инициализирует — : m_lock(lock)
239 Вызывает lock.EnterRead()
```

<a id="sym-1153877"></a>

## uba::ScopedReadLock::~ScopedReadLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 240 · function

```
uba::ScopedReadLock::~ScopedReadLock()
```

Передаёт управление Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–240

```
240 Вызывает Leave()
```

<a id="sym-1153878"></a>

## uba::ScopedReadLock::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 241 · function

```
void uba::ScopedReadLock::Enter()
```

AST · строки 241–241

```
241 Если (m_active)
241   Завершает вызов без значения
241 Записывает в m_active значение true
241 Вызывает m_lock.EnterRead()
```

<a id="sym-1153879"></a>

## uba::ScopedReadLock::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 242 · function

```
void uba::ScopedReadLock::Leave()
```

AST · строки 242–242

```
242 Если (!m_active)
242   Завершает вызов без значения
242 Записывает в m_active значение false
242 Вызывает m_lock.LeaveRead()
```

<a id="sym-1153880"></a>

## uba::ScopedWriteLock::ScopedWriteLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 253 · function

```
uba::ScopedWriteLock::ScopedWriteLock(ReaderWriterLock & lock)
```

AST · строки 253–253

```
253 Инициализирует — : m_lock(lock)
253 Вызывает lock.Enter()
```

<a id="sym-1153881"></a>

## uba::ScopedWriteLock::~ScopedWriteLock

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 254 · function

```
uba::ScopedWriteLock::~ScopedWriteLock()
```

Передаёт управление Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–254

```
254 Вызывает Leave()
```

<a id="sym-1153882"></a>

## uba::ScopedWriteLock::Enter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 255 · function

```
void uba::ScopedWriteLock::Enter()
```

AST · строки 255–255

```
255 Если (m_active)
255   Завершает вызов без значения
255 Записывает в m_active значение true
255 Вызывает m_lock.Enter()
```

<a id="sym-1153883"></a>

## uba::ScopedWriteLock::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 256 · function

```
void uba::ScopedWriteLock::Leave()
```

AST · строки 256–256

```
256 Если (!m_active)
256   Завершает вызов без значения
256 Записывает в m_active значение false
256 Вызывает m_lock.Leave()
```

<a id="sym-1153884"></a>

## uba::Futex::Futex

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 269 · function

```
uba::Futex::Futex()
```

AST · строки 269–269

```
269 Инициализирует — : CriticalSection(false)
269 Пустое тело функции.
```

<a id="sym-1153885"></a>

## uba::ScopeGuard::Cancel

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 280 · function

```
void uba::ScopeGuard::Cancel()
```

Выполняет присваивание m_called из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–280

```
280 Записывает в m_called значение true
```

<a id="sym-1153886"></a>

## uba::ScopeGuard::Execute

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 281 · function

```
auto uba::ScopeGuard::Execute()
```

AST с фрагментами · строки 281–281

```
281 Объявляет — bool called = m_called;
281 Записывает в m_called значение true
281 Если (!std::is_void_v<std::invoke_result_t<Lambda>>)
281   Возвращает (called ? decltype(m_lambda()){} : m_lambda())
281 Иначе
281   Если (!called)
281     Вызывает m_lambda()
```

<a id="sym-1153887"></a>

## uba::ScopeGuard::ScopeGuard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 283 · function

```
uba::ScopeGuard::ScopeGuard(Lambda lambda)
```

AST · строки 283–283

```
283 Инициализирует — : m_lambda(lambda)
283 Пустое тело функции.
```

<a id="sym-1153888"></a>

## uba::ScopeGuard::ScopeGuard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 284 · function

```
uba::ScopeGuard::ScopeGuard(ScopeGuard && o)
```

AST · строки 284–284

```
284 Записывает в m_lambda значение std::move(o.m_lambda)
284 Записывает в o.m_called значение true
```

<a id="sym-1153889"></a>

## uba::ScopeGuard::ScopeGuard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 285 · prototype

```
uba::ScopeGuard::ScopeGuard()
```

Явное объявление · строки 285–285

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153890"></a>

## uba::ScopeGuard::ScopeGuard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 286 · prototype

```
uba::ScopeGuard::ScopeGuard(const ScopeGuard & o)
```

Явное объявление · строки 286–286

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153891"></a>

## uba::ScopeGuard::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 287 · prototype

```
void uba::ScopeGuard::operator =(const ScopeGuard &)
```

Явное объявление · строки 287–287

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153892"></a>

## uba::ScopeGuard::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 288 · prototype

```
void uba::ScopeGuard::operator =(ScopeGuard &&)
```

Явное объявление · строки 288–288

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153893"></a>

## uba::ScopeGuard::~ScopeGuard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 289 · function

```
uba::ScopeGuard::~ScopeGuard()
```

AST · строки 289–289

```
289 Если (!m_called)
289   Вызывает m_lambda()
```

<a id="sym-1153894"></a>

## uba::MakeGuard

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 295 · function

```
ScopeGuard<Lambda> uba::MakeGuard(Lambda && lambda)
```

AST · строки 295–295

```
295 Возвращает ScopeGuard<Lambda>(std::move(lambda))
```

<a id="sym-1153895"></a>

## uba::AtomicMax

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 300 · function

```
void uba::AtomicMax(Atomic<T> & target,T value)
```

AST · строки 300–304

```
302 Объявляет — T current = target.load(std::memory_order_relaxed);
303 Цикл с условием — while (current < value && !target.compare_exchange_weak(current, value, std::memory_order_relaxed, std::memory_order_relaxed))
```

<a id="sym-1153896"></a>

## uba::AtomicMin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaSynchronization.h, строка 307 · function

```
void uba::AtomicMin(Atomic<T> & target,T value)
```

AST · строки 307–311

```
309 Объявляет — T current = target.load(std::memory_order_relaxed);
310 Цикл с условием — while (current > value && !target.compare_exchange_weak(current, value, std::memory_order_relaxed, std::memory_order_relaxed))
```

<a id="sym-1153897"></a>

## uba::GetTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 11 · prototype

```
u64 uba::GetTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153898"></a>

## uba::GetFrequency

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 12 · prototype

```
u64 uba::GetFrequency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153899"></a>

## uba::GetSystemTimeUs

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 13 · prototype

```
u64 uba::GetSystemTimeUs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1153900"></a>

## uba::TimeToUs

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 15 · function

```
u64 uba::TimeToUs(u64 time,u64 frequency)
```

AST · строки 15–15

```
15 Возвращает time * 1'000'000 / frequency
```

<a id="sym-1153901"></a>

## uba::TimeToMs

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 16 · function

```
u64 uba::TimeToMs(u64 time,u64 frequency)
```

AST · строки 16–16

```
16 Возвращает time * 1'000 / frequency
```

<a id="sym-1153902"></a>

## uba::TimeToS

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 17 · function

```
float uba::TimeToS(u64 time,u64 frequency)
```

AST · строки 17–17

```
17 Возвращает float(double(time) / double(frequency))
```

<a id="sym-1153903"></a>

## uba::TimeToUs

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 19 · function

```
u64 uba::TimeToUs(u64 time)
```

AST · строки 19–19

```
19 Возвращает TimeToUs(time, GetFrequency())
```

<a id="sym-1153904"></a>

## uba::TimeToMs

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 20 · function

```
u64 uba::TimeToMs(u64 time)
```

AST · строки 20–20

```
20 Возвращает TimeToMs(time, GetFrequency())
```

<a id="sym-1153905"></a>

## uba::TimeToS

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 21 · function

```
float uba::TimeToS(u64 time)
```

AST · строки 21–21

```
21 Возвращает TimeToS(time, GetFrequency())
```

<a id="sym-1153906"></a>

## uba::UsToTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 23 · function

```
u64 uba::UsToTime(u64 us)
```

AST · строки 23–23

```
23 Возвращает us * GetFrequency() / 1'000'000
```

<a id="sym-1153907"></a>

## uba::MsToTime

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 24 · function

```
u64 uba::MsToTime(u64 ms)
```

AST · строки 24–24

```
24 Возвращает ms * GetFrequency() / 1'000
```

<a id="sym-1153908"></a>

## uba::Timer::Timer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 30 · function

```
uba::Timer::Timer(Timer & o)
```

AST · строки 30–30

```
30 Вызывает time.store(o.time.load())
30 Вызывает count.store(o.count.load())
```

<a id="sym-1153909"></a>

## uba::Timer::Timer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 31 · prototype

```
uba::Timer::Timer()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153910"></a>

## uba::Timer::Timer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 32 · function

```
uba::Timer::Timer(u64 t,u32 c)
```

AST · строки 32–32

```
32 Инициализирует — : time(t), count(c)
32 Пустое тело функции.
```

<a id="sym-1153911"></a>

## uba::Timer::Timer

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 33 · function

```
uba::Timer::Timer(Timer && o)
```

AST · строки 33–33

```
33 Инициализирует — : time(o.time.load()), count(o.count.load())
33 Пустое тело функции.
```

<a id="sym-1153912"></a>

## uba::Timer::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 34 · function

```
void uba::Timer::operator =(const Timer & o)
```

AST · строки 34–34

```
34 Вызывает time.store(o.time.load())
34 Вызывает count.store(o.count.load())
```

<a id="sym-1153913"></a>

## uba::Timer::operator +=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 37 · function

```
void uba::Timer::operator +=(const Timer & o)
```

AST · строки 37–37

```
37 Обновляет time операцией += с o.time
37 Обновляет count операцией += с o.count
```

<a id="sym-1153914"></a>

## uba::Timer::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 38 · function

```
bool uba::Timer::operator ==(const Timer & o) const
```

AST · строки 38–38

```
38 Возвращает time == o.time && count == o.count
```

<a id="sym-1153915"></a>

## uba::TimerScope::TimerScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 52 · function

```
uba::TimerScope::TimerScope(Timer & t)
```

AST · строки 52–52

```
52 Инициализирует — : timer(t), start(GetTime())
52 Пустое тело функции.
```

<a id="sym-1153916"></a>

## uba::TimerScope::~TimerScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 53 · function

```
uba::TimerScope::~TimerScope()
```

AST · строки 53–53

```
53 Если (start == ~u64(0))
53   Завершает вызов без значения
53 Объявляет — u64 t = GetTime();
53 Обновляет timer.time операцией += с t - start
53 Операция — ++timer.count
```

<a id="sym-1153917"></a>

## uba::TimerScope::Leave

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 54 · function

```
void uba::TimerScope::Leave()
```

AST · строки 54–54

```
54 Объявляет — u64 t = GetTime();
54 Если (t > start)
54   Обновляет timer.time операцией += с t - start
54 Записывает в start значение ~u64(0)
54 Операция — ++timer.count
```

<a id="sym-1153918"></a>

## uba::TimerScope::Cancel

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 55 · function

```
void uba::TimerScope::Cancel()
```

AST · строки 55–55

```
55 Записывает в start значение ~u64(0)
```

<a id="sym-1153919"></a>

## uba::TimerScope::TimerScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 58 · prototype

```
uba::TimerScope::TimerScope(const TimerScope &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1153920"></a>

## uba::TimerScope::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 59 · prototype

```
void uba::TimerScope::operator =(const TimerScope &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1153921"></a>

## uba::ExtendedTimerScope::ExtendedTimerScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 66 · function

```
uba::ExtendedTimerScope::ExtendedTimerScope(ExtendedTimer & t)
```

AST · строки 66–66

```
66 Инициализирует — : timer(t), start(GetTime())
66 Операция — ++timer.count
```

<a id="sym-1153922"></a>

## uba::ExtendedTimerScope::~ExtendedTimerScope

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaTimer.h, строка 67 · function

```
uba::ExtendedTimerScope::~ExtendedTimerScope()
```

AST · строки 67–73

```
69 Объявляет — u64 t = GetTime() - start;
70 Обновляет timer.time операцией += с t
71 Объявляет — u64 prev = timer.longest.load();
72 Цикл с условием — while(prev < t && !timer.longest.compare_exchange_weak(prev, t))
```

<a id="sym-1153923"></a>

## uba::detail::next_pow2

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 16 · function

```
T uba::detail::next_pow2(T v)
```

AST · строки 16–25

```
18 Если (v < 2)
18   Возвращает 2
19 Операция — --v
20 Обновляет v операцией |= с v >> 1
20 Обновляет v операцией |= с v >> 2
20 Обновляет v операцией |= с v >> 4
21 Если (sizeof(T) >= 2)
21   Обновляет v операцией |= с v >> 8
22 Если (sizeof(T) >= 4)
22   Обновляет v операцией |= с v >> 16
23 Если (sizeof(T) >= 8)
23   Обновляет v операцией |= с v >> 32
24 Возвращает v + 1
```

<a id="sym-1153924"></a>

## uba::UnorderedMap::Node::Node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 48 · function

```
uba::UnorderedMap::Node::Node(Node * n,std::piecewise_construct_t,std::tuple<K_> kt,std::tuple<VArgs...> vt)
```

AST · строки 48–50

```
49 Инициализирует — : kv(std::piecewise_construct, std::move(kt), std::move(vt)) , next(n)
50 Пустое тело функции.
```

<a id="sym-1153925"></a>

## uba::UnorderedMap::Node::Node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 53 · function

```
uba::UnorderedMap::Node::Node(Node * n,P && p)
```

AST · строки 53–55

```
54 Инициализирует — : kv(std::forward<P>(p)) , next(n)
55 Пустое тело функции.
```

<a id="sym-1153926"></a>

## uba::UnorderedMap::iterator::iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 68 · prototype

```
uba::UnorderedMap::iterator::iterator()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153927"></a>

## uba::UnorderedMap::iterator::iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 69 · function

```
uba::UnorderedMap::iterator::iterator(const UnorderedMap * m,size_type b,Node * n)
```

AST · строки 69–69

```
69 Инициализирует — : m_map(m), m_bucket(b), m_node(n)
69 Пустое тело функции.
```

<a id="sym-1153928"></a>

## uba::UnorderedMap::iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 71 · function

```
reference uba::UnorderedMap::iterator::operator *() const
```

AST · строки 71–71

```
71 Вызывает UBA_ASSUME(m_node)
71 Возвращает m_node->kv
```

<a id="sym-1153929"></a>

## uba::UnorderedMap::iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 72 · function

```
pointer uba::UnorderedMap::iterator::operator ->() const
```

AST · строки 72–72

```
72 Вызывает UBA_ASSUME(m_node)
72 Возвращает &m_node->kv
```

<a id="sym-1153930"></a>

## uba::UnorderedMap::iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 74 · function

```
iterator & uba::UnorderedMap::iterator::operator ++()
```

Границы Ctags · строки 74–83

```
76 Если (m_node->next)
76   Записывает в m_node значение m_node->next
76   Возвращает *this
77 Объявляет — size_type bc = m_map->m_bucketCount;
78 Цикл — for (++m_bucket; m_bucket < bc; ++m_bucket)
79   Если (m_map->m_buckets[m_bucket])
79     Записывает в m_node значение m_map->m_buckets[m_bucket]
79     Возвращает *this
80 Записывает в m_node значение nullptr
81 Записывает в m_bucket значение bc
82 Возвращает *this
```

<a id="sym-1153931"></a>

## uba::UnorderedMap::iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 84 · function

```
iterator uba::UnorderedMap::iterator::operator ++(int)
```

AST · строки 84–84

```
84 Объявляет — iterator t = *this;
84 Операция — ++(*this)
84 Возвращает t
```

<a id="sym-1153932"></a>

## uba::UnorderedMap::iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 86 · function

```
bool uba::UnorderedMap::iterator::operator ==(const iterator & o) const
```

Результат определяет оператор == для левого операнда m_node и правого операнда o.m_node.

AST · строки 86–86

```
86 Возвращает m_node == o.m_node
```

<a id="sym-1153933"></a>

## uba::UnorderedMap::iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 87 · function

```
bool uba::UnorderedMap::iterator::operator !=(const iterator & o) const
```

Результат определяет оператор != для левого операнда m_node и правого операнда o.m_node.

AST · строки 87–87

```
87 Возвращает m_node != o.m_node
```

<a id="sym-1153934"></a>

## uba::UnorderedMap::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 101 · prototype

```
uba::UnorderedMap::const_iterator::const_iterator()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153935"></a>

## uba::UnorderedMap::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 102 · function

```
uba::UnorderedMap::const_iterator::const_iterator(const UnorderedMap * m,size_type b,const Node * n)
```

AST · строки 102–102

```
102 Инициализирует — : m_map(m), m_bucket(b), m_node(n)
102 Пустое тело функции.
```

<a id="sym-1153936"></a>

## uba::UnorderedMap::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 103 · function

```
uba::UnorderedMap::const_iterator::const_iterator(iterator it)
```

AST · строки 103–103

```
103 Инициализирует — : m_map(it.m_map), m_bucket(it.m_bucket), m_node(it.m_node)
103 Пустое тело функции.
```

<a id="sym-1153937"></a>

## uba::UnorderedMap::const_iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 105 · function

```
reference uba::UnorderedMap::const_iterator::operator *() const
```

AST · строки 105–105

```
105 Вызывает UBA_ASSUME(m_node)
105 Возвращает m_node->kv
```

<a id="sym-1153938"></a>

## uba::UnorderedMap::const_iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 106 · function

```
pointer uba::UnorderedMap::const_iterator::operator ->() const
```

AST · строки 106–106

```
106 Вызывает UBA_ASSUME(m_node)
106 Возвращает &m_node->kv
```

<a id="sym-1153939"></a>

## uba::UnorderedMap::const_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 108 · function

```
const_iterator & uba::UnorderedMap::const_iterator::operator ++()
```

Границы Ctags · строки 108–117

```
110 Если (m_node->next)
110   Записывает в m_node значение m_node->next
110   Возвращает *this
111 Объявляет — size_type bc = m_map->m_bucketCount;
112 Цикл — for (++m_bucket; m_bucket < bc; ++m_bucket)
113   Если (m_map->m_buckets[m_bucket])
113     Записывает в m_node значение m_map->m_buckets[m_bucket]
113     Возвращает *this
114 Записывает в m_node значение nullptr
115 Записывает в m_bucket значение bc
116 Возвращает *this
```

<a id="sym-1153940"></a>

## uba::UnorderedMap::const_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 118 · function

```
const_iterator uba::UnorderedMap::const_iterator::operator ++(int)
```

AST · строки 118–118

```
118 Объявляет — const_iterator t = *this;
118 Операция — ++(*this)
118 Возвращает t
```

<a id="sym-1153941"></a>

## uba::UnorderedMap::const_iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 120 · function

```
bool uba::UnorderedMap::const_iterator::operator ==(const const_iterator & o) const
```

Результат определяет оператор == для левого операнда m_node и правого операнда o.m_node.

AST · строки 120–120

```
120 Возвращает m_node == o.m_node
```

<a id="sym-1153942"></a>

## uba::UnorderedMap::const_iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 121 · function

```
bool uba::UnorderedMap::const_iterator::operator !=(const const_iterator & o) const
```

Результат определяет оператор != для левого операнда m_node и правого операнда o.m_node.

AST · строки 121–121

```
121 Возвращает m_node != o.m_node
```

<a id="sym-1153943"></a>

## uba::UnorderedMap::UnorderedMap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 128 · prototype

```
uba::UnorderedMap::UnorderedMap()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153944"></a>

## uba::UnorderedMap::UnorderedMap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 129 · function

```
uba::UnorderedMap::UnorderedMap(const NodeAlloc & na,const BucketAlloc & ba={})
```

AST · строки 129–129

```
129 Инициализирует — : m_nodeAlloc(na), m_bucketAlloc(ba)
129 Пустое тело функции.
```

<a id="sym-1153945"></a>

## uba::UnorderedMap::UnorderedMap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 130 · function

```
uba::UnorderedMap::UnorderedMap(size_type reserveCount)
```

AST · строки 130–130

```
130 Если (reserveCount)
130   Вызывает reserve(reserveCount)
```

<a id="sym-1153946"></a>

## uba::UnorderedMap::UnorderedMap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 131 · function

```
uba::UnorderedMap::UnorderedMap(const UnorderedMap & o)
```

AST · строки 131–131

```
131 Перебор — for (const auto& kv : o)
131   Вызывает emplace(kv.first, kv.second)
```

<a id="sym-1153947"></a>

## uba::UnorderedMap::UnorderedMap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 132 · function

```
uba::UnorderedMap::UnorderedMap(UnorderedMap && o)
```

Передаёт управление swap с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает swap(o)
```

<a id="sym-1153948"></a>

## uba::UnorderedMap::~UnorderedMap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 134 · function

```
uba::UnorderedMap::~UnorderedMap()
```

AST · строки 134–138

```
136 Вызывает clear()
137 Если (m_buckets)
137   Вызывает m_bucketAlloc.Deallocate(m_buckets, sizeof(Node*)*m_bucketCount, alignof(Node*))
```

<a id="sym-1153949"></a>

## uba::UnorderedMap::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 140 · function

```
UnorderedMap & uba::UnorderedMap::operator =(const UnorderedMap & o)
```

Границы Ctags · строки 140–148

```
142 Если (this != &o)
144   Вызывает clear()
145   Перебор — for (const auto& kv : o)
145     Вызывает emplace(kv.first, kv.second)
147 Возвращает *this
```

<a id="sym-1153950"></a>

## uba::UnorderedMap::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 150 · function

```
UnorderedMap & uba::UnorderedMap::operator =(UnorderedMap && o)
```

Границы Ctags · строки 150–160

```
152 Если (this != &o)
154   Вызывает clear()
155   Если (m_buckets)
155     Вызывает m_bucketAlloc.Deallocate(m_buckets, m_bucketCount)
156   Записывает в m_buckets значение nullptr
156   Записывает в m_bucketCount значение 0
156   Записывает в m_size значение 0
157   Вызывает swap(o)
159 Возвращает *this
```

<a id="sym-1153951"></a>

## uba::UnorderedMap::size

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 164 · function

```
size_type uba::UnorderedMap::size() const
```

AST · строки 164–164

```
164 Возвращает m_size
```

<a id="sym-1153952"></a>

## uba::UnorderedMap::empty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 165 · function

```
bool uba::UnorderedMap::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 165–165

```
165 Возвращает m_size == 0
```

<a id="sym-1153953"></a>

## uba::UnorderedMap::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 167 · function

```
iterator uba::UnorderedMap::begin()
```

AST · строки 167–167

```
167 Возвращает first_iter<iterator>()
```

<a id="sym-1153954"></a>

## uba::UnorderedMap::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 168 · function

```
iterator uba::UnorderedMap::end()
```

Возвращает результат iterator с аргументами this, m_bucketCount, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает iterator(this, m_bucketCount, nullptr)
```

<a id="sym-1153955"></a>

## uba::UnorderedMap::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 169 · function

```
const_iterator uba::UnorderedMap::begin() const
```

AST · строки 169–169

```
169 Возвращает first_iter<const_iterator>()
```

<a id="sym-1153956"></a>

## uba::UnorderedMap::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 170 · function

```
const_iterator uba::UnorderedMap::end() const
```

Возвращает результат const_iterator с аргументами this, m_bucketCount, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает const_iterator(this, m_bucketCount, nullptr)
```

<a id="sym-1153957"></a>

## uba::UnorderedMap::cbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 171 · function

```
const_iterator uba::UnorderedMap::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает begin()
```

<a id="sym-1153958"></a>

## uba::UnorderedMap::cend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 172 · function

```
const_iterator uba::UnorderedMap::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает end()
```

<a id="sym-1153959"></a>

## uba::UnorderedMap::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 176 · function

```
iterator uba::UnorderedMap::find(const Key & k)
```

AST · строки 176–183

```
178 Если (!m_bucketCount)
178   Возвращает end()
179 Объявляет — size_type b = bucket_of(k);
180 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
181   Если (KeyEqual{}(n->kv.first, k))
181     Возвращает iterator(this, b, n)
182 Возвращает end()
```

<a id="sym-1153960"></a>

## uba::UnorderedMap::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 185 · function

```
const_iterator uba::UnorderedMap::find(const Key & k) const
```

AST · строки 185–192

```
187 Если (!m_bucketCount)
187   Возвращает end()
188 Объявляет — size_type b = bucket_of(k);
189 Цикл — for (const Node* n = m_buckets[b]; n; n = n->next)
190   Если (KeyEqual{}(n->kv.first, k))
190     Возвращает const_iterator(this, b, n)
191 Возвращает end()
```

<a id="sym-1153961"></a>

## uba::UnorderedMap::contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 194 · function

```
bool uba::UnorderedMap::contains(const Key & k) const
```

AST · строки 194–194

```
194 Возвращает find(k) != end()
```

<a id="sym-1153962"></a>

## uba::UnorderedMap::count

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 196 · function

```
size_type uba::UnorderedMap::count(const Key & k) const
```

AST · строки 196–196

```
196 Возвращает contains(k) ? 1 : 0
```

<a id="sym-1153963"></a>

## uba::UnorderedMap::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 200 · function

```
Value & uba::UnorderedMap::operator [](const Key & k)
```

Границы Ctags · строки 200–210

```
202 Вызывает ensure_capacity()
203 Объявляет — size_type b = bucket_of(k);
204 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
205   Если (KeyEqual{}(n->kv.first, k))
205     Возвращает n->kv.second
206 Объявляет — Node* nn = create_node_piecewise(m_buckets[b], k);
207 Записывает в m_buckets[b] значение nn
208 Операция — ++m_size
209 Возвращает nn->kv.second
```

<a id="sym-1153964"></a>

## uba::UnorderedMap::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 212 · function

```
std::pair<iterator,bool> uba::UnorderedMap::insert(const value_type & p)
```

Возвращает результат emplace_impl с аргументами p.first, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает emplace_impl(p.first, p)
```

<a id="sym-1153965"></a>

## uba::UnorderedMap::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 217 · function

```
std::pair<iterator,bool> uba::UnorderedMap::insert(value_type && p)
```

AST · строки 217–220

```
219 Возвращает emplace_impl(p.first, std::move(p))
```

<a id="sym-1153966"></a>

## uba::UnorderedMap::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 229 · function

```
std::pair<iterator,bool> uba::UnorderedMap::insert(P && p)
```

AST · строки 229–232

```
231 Возвращает emplace_impl(p.first, std::forward<P>(p))
```

<a id="sym-1153967"></a>

## uba::UnorderedMap::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 239 · function

```
void uba::UnorderedMap::insert(InputIt first,InputIt last)
```

AST · строки 239–242

```
241 Цикл — for (; first != last; ++first)
241   Вызывает insert(*first)
```

<a id="sym-1153968"></a>

## uba::UnorderedMap::try_emplace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 244 · function

```
std::pair<iterator,bool> uba::UnorderedMap::try_emplace(const Key & k)
```

AST · строки 244–254

```
246 Вызывает ensure_capacity()
247 Объявляет — size_type b = bucket_of(k);
248 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
249   Если (KeyEqual{}(n->kv.first, k))
249     Возвращает { iterator(this, b, n), false }
250 Объявляет — Node* nn = create_node_piecewise(m_buckets[b], k);
251 Записывает в m_buckets[b] значение nn
252 Операция — ++m_size
253 Возвращает { iterator(this, b, nn), true }
```

<a id="sym-1153969"></a>

## uba::UnorderedMap::try_emplace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 257 · function

```
std::pair<iterator,bool> uba::UnorderedMap::try_emplace(const Key & k,Args &&...args)
```

AST · строки 257–267

```
259 Вызывает ensure_capacity()
260 Объявляет — size_type b = bucket_of(k);
261 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
262   Если (KeyEqual{}(n->kv.first, k))
262     Возвращает { iterator(this, b, n), false }
263 Объявляет — Node* nn = create_node_piecewise_args(m_buckets[b], k, std::forward<Args>(args)...);
264 Записывает в m_buckets[b] значение nn
265 Операция — ++m_size
266 Возвращает { iterator(this, b, nn), true }
```

<a id="sym-1153970"></a>

## uba::UnorderedMap::emplace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 270 · function

```
std::pair<iterator,bool> uba::UnorderedMap::emplace(Args &&...args)
```

AST · строки 270–275

```
273 Объявляет — value_type tmp(std::forward<Args>(args)...);
274 Возвращает insert(std::move(tmp))
```

<a id="sym-1153971"></a>

## uba::UnorderedMap::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 279 · function

```
size_type uba::UnorderedMap::erase(const Key & k)
```

AST · строки 279–297

```
281 Если (!m_bucketCount)
281   Возвращает 0
282 Объявляет — size_type b = bucket_of(k);
283 Объявляет — Node** prev = &m_buckets[b];
284 Цикл с условием — while (*prev)
286   Если (KeyEqual{}((*prev)->kv.first, k))
288     Объявляет — Node* t = *prev;
289     Записывает в *prev значение t->next
290     Вызывает destroy_node(t)
291     Операция — --m_size
292     Возвращает 1
294   Записывает в prev значение &(*prev)->next
296 Возвращает 0
```

<a id="sym-1153972"></a>

## uba::UnorderedMap::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 299 · function

```
iterator uba::UnorderedMap::erase(const_iterator it)
```

AST · строки 299–316

```
301 Если (it.m_node == nullptr)
301   Возвращает end()
302 Объявляет — size_type b = it.m_bucket;
303 Объявляет — const Node* target = it.m_node;
304 Объявляет — Node** prev = &m_buckets[b];
305 Цикл с условием — while (*prev && *prev != target)
305   Записывает в prev значение &(*prev)->next
306 Если (!*prev)
306   Возвращает end()
307 Объявляет — Node* nextNode = (*prev)->next;
308 Объявляет — Node* dead = *prev;
309 Записывает в *prev значение nextNode
310 Вызывает destroy_node(dead)
311 Операция — --m_size
312 Если (nextNode)
312   Возвращает iterator(this, b, nextNode)
313 Цикл — for (size_type i = b + 1; i < m_bucketCount; ++i)
314   Если (m_buckets[i])
314     Возвращает iterator(this, i, m_buckets[i])
315 Возвращает end()
```

<a id="sym-1153973"></a>

## uba::UnorderedMap::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 318 · function

```
iterator uba::UnorderedMap::erase(iterator it)
```

AST · строки 318–318

```
318 Возвращает erase(const_iterator(it))
```

<a id="sym-1153974"></a>

## uba::UnorderedMap::clear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 320 · function

```
void uba::UnorderedMap::clear()
```

AST · строки 320–330

```
322 Если (!m_buckets)
322   Завершает вызов без значения
323 Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
325   Объявляет — Node* n = m_buckets[i];
326   Цикл с условием — while (n)
326     Объявляет — Node* nx = n->next;
326     Вызывает destroy_node(n)
326     Записывает в n значение nx
327   Записывает в m_buckets[i] значение nullptr
329 Записывает в m_size значение 0
```

<a id="sym-1153975"></a>

## uba::UnorderedMap::reserve

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 332 · function

```
void uba::UnorderedMap::reserve(size_type n)
```

AST · строки 332–336

```
334 Объявляет — size_type want = detail::next_pow2<size_type>(n ? n : 2);
335 Если (want > m_bucketCount)
335   Вызывает rehash(want)
```

<a id="sym-1153976"></a>

## uba::UnorderedMap::set_bucket_alloc

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 339 · function

```
void uba::UnorderedMap::set_bucket_alloc(const BucketAlloc & alloc)
```

Выполняет присваивание m_bucketAlloc из alloc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в m_bucketAlloc значение alloc
```

<a id="sym-1153977"></a>

## uba::UnorderedMap::compact_buckets

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 344 · function

```
void uba::UnorderedMap::compact_buckets(const BucketAlloc & newAlloc,size_type minBucketCount=0)
```

AST · строки 344–372

```
346 Объявляет — size_type want = m_size;
347 Если (minBucketCount > want)
347   Записывает в want значение minBucketCount
348 Объявляет — size_type target = detail::next_pow2<size_type>(want ? want : 2);
350 Объявляет — BucketAlloc swapAlloc = newAlloc;
351 Объявляет — Node** newBuckets = (Node**)swapAlloc.Allocate(sizeof(Node*)*target, alignof(Node*));
352 Цикл — for (size_type i = 0; i < target; ++i)
352   Записывает в newBuckets[i] значение nullptr
353 Если (m_buckets)
355   Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
357     Объявляет — Node* n = m_buckets[i];
358     Цикл с условием — while (n)
360       Объявляет — Node* nx = n->next;
361       Объявляет — size_type b = size_type(Hash{}(n->kv.first)) & (target - 1);
362       Записывает в n->next значение newBuckets[b]
363       Записывает в newBuckets[b] значение n
364       Записывает в n значение nx
367   Вызывает m_bucketAlloc.Deallocate(m_buckets, sizeof(Node*)*m_bucketCount, alignof(Node*))
369 Записывает в m_buckets значение newBuckets
370 Записывает в m_bucketCount значение target
371 Записывает в m_bucketAlloc значение swapAlloc
```

<a id="sym-1153978"></a>

## uba::UnorderedMap::swap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 374 · function

```
void uba::UnorderedMap::swap(UnorderedMap & o)
```

AST · строки 374–379

```
376 Объявляет — Node** tb = m_buckets;
376 Записывает в m_buckets значение o.m_buckets
376 Записывает в o.m_buckets значение tb
377 Объявляет — size_type tc = m_bucketCount;
377 Записывает в m_bucketCount значение o.m_bucketCount
377 Записывает в o.m_bucketCount значение tc
378 Объявляет — size_type ts = m_size;
378 Записывает в m_size значение o.m_size
378 Записывает в o.m_size значение ts
```

<a id="sym-1153979"></a>

## uba::UnorderedMap::merge_move

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 381 · function

```
void uba::UnorderedMap::merge_move(UnorderedMap & o)
```

AST · строки 381–418

```
383 Если (&o == this || !o.m_buckets)
384   Завершает вызов без значения
385 Объявляет — size_type combined = m_size + o.m_size;
386 Если (combined > m_bucketCount)
387   Вызывает reserve(combined)
388 Объявляет — Node* rejects = nullptr;
389 Объявляет — size_type rejectCount = 0;
390 Цикл — for (size_type i = 0; i < o.m_bucketCount; ++i)
392   Объявляет — Node* n = o.m_buckets[i];
393   Записывает в o.m_buckets[i] значение nullptr
394   Цикл с условием — while (n)
396     Объявляет — Node* nx = n->next;
397     Объявляет — size_type b = bucket_of(n->kv.first);
398     Объявляет — Node* e = m_buckets[b];
399     Цикл — for (; e; e = e->next)
400       Если (KeyEqual{}(e->kv.first, n->kv.first))
400         Выходит из ближайшего цикла или switch — break;
401     Если (e)
403       Записывает в n->next значение rejects
404       Записывает в rejects значение n
405       Операция — ++rejectCount
407     Иначе
409       Записывает в n->next значение m_buckets[b]
410       Записывает в m_buckets[b] значение n
411       Операция — ++m_size
413     Записывает в n значение nx
416 Записывает в o.m_buckets[0] значение rejects
417 Записывает в o.m_size значение rejectCount
```

<a id="sym-1153980"></a>

## uba::UnorderedMap::first_iter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 422 · function

```
It uba::UnorderedMap::first_iter() const
```

AST · строки 422–427

```
424 Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
425   Если (m_buckets[i])
425     Возвращает It(this, i, m_buckets[i])
426 Возвращает It(this, m_bucketCount, nullptr)
```

<a id="sym-1153981"></a>

## uba::UnorderedMap::bucket_of

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 429 · function

```
size_type uba::UnorderedMap::bucket_of(const Key & k) const
```

AST · строки 429–432

```
431 Возвращает size_type(Hash{}(k)) & (m_bucketCount - 1)
```

<a id="sym-1153982"></a>

## uba::UnorderedMap::emplace_impl

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 435 · function

```
std::pair<iterator,bool> uba::UnorderedMap::emplace_impl(const Key & k,Args &&...args)
```

AST · строки 435–445

```
437 Вызывает ensure_capacity()
438 Объявляет — size_type b = bucket_of(k);
439 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
440   Если (KeyEqual{}(n->kv.first, k))
440     Возвращает { iterator(this, b, n), false }
441 Объявляет — Node* nn = create_node_from_pair(m_buckets[b], std::forward<Args>(args)...);
442 Записывает в m_buckets[b] значение nn
443 Операция — ++m_size
444 Возвращает { iterator(this, b, nn), true }
```

<a id="sym-1153983"></a>

## uba::UnorderedMap::create_node_piecewise

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 447 · function

```
Node * uba::UnorderedMap::create_node_piecewise(Node * next,const Key & k)
```

AST · строки 447–452

```
449 Объявляет — Node* n = (Node*)m_nodeAlloc.Allocate(sizeof(Node), alignof(Node));
450 Операция — new (n) Node(next, std::piecewise_construct, std::forward_as_tuple(k), std::forward_as_tuple())
451 Возвращает n
```

<a id="sym-1153984"></a>

## uba::UnorderedMap::create_node_piecewise_args

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 455 · function

```
Node * uba::UnorderedMap::create_node_piecewise_args(Node * next,const Key & k,Args &&...args)
```

AST · строки 455–462

```
457 Объявляет — Node* n = (Node*)m_nodeAlloc.Allocate(sizeof(Node), alignof(Node));
458 Операция — new (n) Node(next, std::piecewise_construct, std::forward_as_tuple(k), std::forward_as_tuple(std::forward<Args>(args)...))
461 Возвращает n
```

<a id="sym-1153985"></a>

## uba::UnorderedMap::create_node_from_pair

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 465 · function

```
Node * uba::UnorderedMap::create_node_from_pair(Node * next,P && p)
```

AST · строки 465–470

```
467 Объявляет — Node* n = (Node*)m_nodeAlloc.Allocate(sizeof(Node), alignof(Node));
468 Операция — new (n) Node(next, std::forward<P>(p))
469 Возвращает n
```

<a id="sym-1153986"></a>

## uba::UnorderedMap::destroy_node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 472 · function

```
void uba::UnorderedMap::destroy_node(Node * n)
```

AST · строки 472–476

```
474 Вызывает n->~Node()
475 Вызывает m_nodeAlloc.Deallocate(n, sizeof(Node), alignof(Node))
```

<a id="sym-1153987"></a>

## uba::UnorderedMap::ensure_capacity

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 478 · function

```
void uba::UnorderedMap::ensure_capacity()
```

AST · строки 478–483

```
480 Если (m_bucketCount == 0)
480   Вызывает rehash(16)
480   Завершает вызов без значения
482 Если (m_size + 1 > m_bucketCount)
482   Вызывает rehash(m_bucketCount * 2)
```

<a id="sym-1153988"></a>

## uba::UnorderedMap::rehash

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 485 · function

```
void uba::UnorderedMap::rehash(size_type newCount)
```

AST · строки 485–507

```
487 Объявляет — Node** newBuckets = (Node**)m_bucketAlloc.Allocate(sizeof(Node*)*newCount, alignof(Node*));
488 Цикл — for (size_type i = 0; i < newCount; ++i)
488   Записывает в newBuckets[i] значение nullptr
489 Если (m_buckets)
491   Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
493     Объявляет — Node* n = m_buckets[i];
494     Цикл с условием — while (n)
496       Объявляет — Node* nx = n->next;
497       Объявляет — size_type b = size_type(Hash{}(n->kv.first)) & (newCount - 1);
498       Записывает в n->next значение newBuckets[b]
499       Записывает в newBuckets[b] значение n
500       Записывает в n значение nx
503   Вызывает m_bucketAlloc.Deallocate(m_buckets, sizeof(Node*)*m_bucketCount, alignof(Node*))
505 Записывает в m_buckets значение newBuckets
506 Записывает в m_bucketCount значение newCount
```

<a id="sym-1153989"></a>

## uba::UnorderedSet::Node::Node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 532 · function

```
uba::UnorderedSet::Node::Node(Node * n,K_ && k)
```

AST · строки 532–532

```
532 Инициализирует — : key(std::forward<K_>(k)), next(n)
532 Пустое тело функции.
```

<a id="sym-1153990"></a>

## uba::UnorderedSet::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 539 · prototype

```
uba::UnorderedSet::const_iterator::const_iterator()
```

Явное объявление · строки 539–539

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153991"></a>

## uba::UnorderedSet::const_iterator::const_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 540 · function

```
uba::UnorderedSet::const_iterator::const_iterator(const UnorderedSet * m,size_type b,const Node * n)
```

AST · строки 540–540

```
540 Инициализирует — : m_set(m), m_bucket(b), m_node(n)
540 Пустое тело функции.
```

<a id="sym-1153992"></a>

## uba::UnorderedSet::const_iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 542 · function

```
const Key & uba::UnorderedSet::const_iterator::operator *() const
```

Границы Ctags · строки 542–542

```
542 Вызывает UBA_ASSUME(m_node)
542 Возвращает m_node->key
```

<a id="sym-1153993"></a>

## uba::UnorderedSet::const_iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 543 · function

```
const Key * uba::UnorderedSet::const_iterator::operator ->() const
```

AST · строки 543–543

```
543 Вызывает UBA_ASSUME(m_node)
543 Возвращает &m_node->key
```

<a id="sym-1153994"></a>

## uba::UnorderedSet::const_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 545 · function

```
const_iterator & uba::UnorderedSet::const_iterator::operator ++()
```

Границы Ctags · строки 545–554

```
547 Если (m_node->next)
547   Записывает в m_node значение m_node->next
547   Возвращает *this
548 Объявляет — size_type bc = m_set->m_bucketCount;
549 Цикл — for (++m_bucket; m_bucket < bc; ++m_bucket)
550   Если (m_set->m_buckets[m_bucket])
550     Записывает в m_node значение m_set->m_buckets[m_bucket]
550     Возвращает *this
551 Записывает в m_node значение nullptr
552 Записывает в m_bucket значение bc
553 Возвращает *this
```

<a id="sym-1153995"></a>

## uba::UnorderedSet::const_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 555 · function

```
const_iterator uba::UnorderedSet::const_iterator::operator ++(int)
```

AST · строки 555–555

```
555 Объявляет — const_iterator t = *this;
555 Операция — ++(*this)
555 Возвращает t
```

<a id="sym-1153996"></a>

## uba::UnorderedSet::const_iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 557 · function

```
bool uba::UnorderedSet::const_iterator::operator ==(const const_iterator & o) const
```

Результат определяет оператор == для левого операнда m_node и правого операнда o.m_node.

AST · строки 557–557

```
557 Возвращает m_node == o.m_node
```

<a id="sym-1153997"></a>

## uba::UnorderedSet::const_iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 558 · function

```
bool uba::UnorderedSet::const_iterator::operator !=(const const_iterator & o) const
```

Результат определяет оператор != для левого операнда m_node и правого операнда o.m_node.

AST · строки 558–558

```
558 Возвращает m_node != o.m_node
```

<a id="sym-1153998"></a>

## uba::UnorderedSet::UnorderedSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 566 · prototype

```
uba::UnorderedSet::UnorderedSet()
```

Явное объявление · строки 566–566

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1153999"></a>

## uba::UnorderedSet::UnorderedSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 567 · function

```
uba::UnorderedSet::UnorderedSet(const NodeAlloc & na,const BucketAlloc & ba={})
```

AST · строки 567–567

```
567 Инициализирует — : m_nodeAlloc(na), m_bucketAlloc(ba)
567 Пустое тело функции.
```

<a id="sym-1154000"></a>

## uba::UnorderedSet::UnorderedSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 568 · function

```
uba::UnorderedSet::UnorderedSet(size_type reserveCount)
```

AST · строки 568–568

```
568 Если (reserveCount)
568   Вызывает reserve(reserveCount)
```

