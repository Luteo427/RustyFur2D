# Записи 949001–950000

[По модулям](README.md) · [Предыдущий том](symbols-0949.md) · [Следующий том](symbols-0951.md)

<a id="sym-949001"></a>

## FPacketExport::GetPayload

Source/Developer/Horde/Public/Storage/Bundles/V2/Packet.h, строка 103 · prototype

```
UE_API FSharedBufferView FPacketExport::GetPayload() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948544)

Комментарий исходника

```
Gets the payload for this export.
```

<a id="sym-949002"></a>

## FPacketHandleData::FPacketHandleData

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 26 · prototype

```
UE_API FPacketHandleData::FPacketHandleData(TSharedRef<FStorageClient> InStorageClient,FBlobHandle InBundle,size_t InPacketOffset,size_t InPacketLength)
```

[Разбор связанной реализации](symbols-0949.md#sym-948545)

<a id="sym-949003"></a>

## FPacketHandleData::FPacketHandleData

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 27 · prototype

```
UE_API FPacketHandleData::FPacketHandleData(TSharedRef<FStorageClient> InStorageClient,FBlobHandle InBundle,const FUtf8StringView & InFragment)
```

[Разбор связанной реализации](symbols-0949.md#sym-948546)

<a id="sym-949004"></a>

## FPacketHandleData::~FPacketHandleData

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 28 · prototype

```
UE_API FPacketHandleData::~FPacketHandleData()
```

[Разбор связанной реализации](symbols-0949.md#sym-948547)

<a id="sym-949005"></a>

## FPacketHandleData::ReadExport

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 31 · prototype

```
UE_API FBlob FPacketHandleData::ReadExport(size_t ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948548)

Комментарий исходника

```
Reads an export from this packet.
```

<a id="sym-949006"></a>

## FPacketHandleData::ReadExportBody

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 34 · prototype

```
UE_API FSharedBufferView FPacketHandleData::ReadExportBody(size_t ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948549)

Комментарий исходника

```
Reads an export body from this packet.
```

<a id="sym-949007"></a>

## FPacketHandleData::Equals

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 37 · prototype

```
UE_API bool FPacketHandleData::Equals(const FBlobHandleData & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948550)

Комментарий исходника

```
Implementation of FBlobHandle
```

<a id="sym-949008"></a>

## FPacketHandleData::GetHashCode

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 38 · prototype

```
UE_API uint32 FPacketHandleData::GetHashCode() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948551)

<a id="sym-949009"></a>

## FPacketHandleData::GetOuter

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 39 · prototype

```
UE_API FBlobHandle FPacketHandleData::GetOuter() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948552)

<a id="sym-949010"></a>

## FPacketHandleData::GetType

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 40 · prototype

```
UE_API const char * FPacketHandleData::GetType() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948553)

<a id="sym-949011"></a>

## FPacketHandleData::Read

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 41 · prototype

```
UE_API FBlob FPacketHandleData::Read() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948554)

<a id="sym-949012"></a>

## FPacketHandleData::TryAppendIdentifier

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 42 · prototype

```
UE_API bool FPacketHandleData::TryAppendIdentifier(FUtf8String & OutBuffer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948555)

<a id="sym-949013"></a>

## FPacketHandleData::GetFragmentHandle

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 43 · prototype

```
UE_API FBlobHandle FPacketHandleData::GetFragmentHandle(const FUtf8StringView & Fragment) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948556)

<a id="sym-949014"></a>

## FPacketHandleData::GetPacketReader

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 57 · prototype

```
UE_API const FPacketReader & FPacketHandleData::GetPacketReader() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948557)

<a id="sym-949015"></a>

## FPacketHandleData::TryParse

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketHandle.h, строка 58 · prototype

```
UE_API bool FPacketHandleData::TryParse(const FUtf8StringView & Fragment,size_t & OutPacketOffset,size_t & OutPacketLength)
```

[Разбор связанной реализации](symbols-0949.md#sym-948558)

<a id="sym-949016"></a>

## FPacketReader::FPacketReader

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketReader.h, строка 18 · prototype

```
UE_API FPacketReader::FPacketReader(TSharedRef<FStorageClient> InStorageClient,FBlobHandle InBundleHandle,FPacketHandle InPacketHandle,FPacket InPacket)
```

[Разбор связанной реализации](symbols-0949.md#sym-948559)

<a id="sym-949017"></a>

## FPacketReader::~FPacketReader

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketReader.h, строка 19 · prototype

```
UE_API FPacketReader::~FPacketReader()
```

[Разбор связанной реализации](symbols-0949.md#sym-948560)

<a id="sym-949018"></a>

## FPacketReader::ReadPacket

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketReader.h, строка 22 · prototype

```
UE_API FBlob FPacketReader::ReadPacket() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948561)

Комментарий исходника

```
Read a blob object for the entire packet.
```

<a id="sym-949019"></a>

## FPacketReader::ReadExport

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketReader.h, строка 25 · prototype

```
UE_API FBlob FPacketReader::ReadExport(size_t ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948562)

Комментарий исходника

```
Reads an export from this packet.
```

<a id="sym-949020"></a>

## FPacketReader::ReadExportBody

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketReader.h, строка 28 · prototype

```
UE_API FSharedBufferView FPacketReader::ReadExportBody(size_t ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948563)

Комментарий исходника

```
Reads an export body from this packet.
```

<a id="sym-949021"></a>

## FPacketReader::GetImportHandle

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketReader.h, строка 37 · prototype

```
UE_API FBlobHandle FPacketReader::GetImportHandle(size_t Index) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948564)

<a id="sym-949022"></a>

## FPacketWriter::FPacketWriter

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 19 · prototype

```
UE_API FPacketWriter::FPacketWriter(FBlobHandle InBundleHandle,FBlobHandle InPacketHandle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948565)

<a id="sym-949023"></a>

## FPacketWriter::FPacketWriter

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 20 · prototype

```
FPacketWriter::FPacketWriter(const FPacketWriter &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-949024"></a>

## FPacketWriter::~FPacketWriter

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 21 · prototype

```
UE_API FPacketWriter::~FPacketWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948566)

<a id="sym-949025"></a>

## FPacketWriter::GetLength

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 24 · prototype

```
UE_API size_t FPacketWriter::GetLength() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948567)

Комментарий исходника

```
Current length of the packet
```

<a id="sym-949026"></a>

## FPacketWriter::AddImport

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 27 · prototype

```
UE_API void FPacketWriter::AddImport(FBlobHandle Import)
```

[Разбор связанной реализации](symbols-0949.md#sym-948568)

Комментарий исходника

```
Adds an import to the current blob
```

<a id="sym-949027"></a>

## FPacketWriter::GetImportCount

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 30 · prototype

```
UE_API int FPacketWriter::GetImportCount() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948569)

Комментарий исходника

```
Gets the number of unique imports current added to this packet
```

<a id="sym-949028"></a>

## FPacketWriter::GetImport

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 33 · prototype

```
UE_API FBlobHandle FPacketWriter::GetImport(int ImportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948570)

Комментарий исходника

```
Gets a packet import by index
```

<a id="sym-949029"></a>

## FPacketWriter::GetOutputBuffer

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 36 · prototype

```
UE_API FMutableMemoryView FPacketWriter::GetOutputBuffer(size_t UsedSize,size_t DesiredSize)
```

[Разбор связанной реализации](symbols-0949.md#sym-948571)

Комментарий исходника

```
Gets data to write new export
```

<a id="sym-949030"></a>

## FPacketWriter::Advance

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 39 · prototype

```
UE_API void FPacketWriter::Advance(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948572)

Комментарий исходника

```
Increase the length of the current blob
```

<a id="sym-949031"></a>

## FPacketWriter::CompleteBlob

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 42 · prototype

```
UE_API int FPacketWriter::CompleteBlob(const FBlobType & Type)
```

[Разбор связанной реализации](symbols-0949.md#sym-948573)

Комментарий исходника

```
Writes a new blob to this packet
```

<a id="sym-949032"></a>

## FPacketWriter::GetExportCount

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 45 · prototype

```
UE_API int FPacketWriter::GetExportCount() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948574)

Комментарий исходника

```
Gets the number of exports currently in this packet
```

<a id="sym-949033"></a>

## FPacketWriter::GetExport

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 48 · prototype

```
UE_API FBlob FPacketWriter::GetExport(int ExportIdx) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948575)

Комментарий исходника

```
Reads data for a blob written to storage
```

<a id="sym-949034"></a>

## FPacketWriter::CompletePacket

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 51 · prototype

```
UE_API FPacket FPacketWriter::CompletePacket()
```

[Разбор связанной реализации](symbols-0949.md#sym-948576)

Комментарий исходника

```
Mark the current packet as complete
```

<a id="sym-949035"></a>

## FPacketWriter::operator =

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 53 · prototype

```
FPacketWriter & FPacketWriter::operator =(const FPacketWriter &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-949036"></a>

## FPacketWriter::GetOutputBufferInternal

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 73 · prototype

```
UE_API FMutableMemoryView FPacketWriter::GetOutputBufferInternal(size_t UsedSize,size_t DesiredSize)
```

[Разбор связанной реализации](symbols-0949.md#sym-948577)

<a id="sym-949037"></a>

## FPacketWriter::GetOutputSpanAndAdvance

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 74 · prototype

```
UE_API uint8 * FPacketWriter::GetOutputSpanAndAdvance(size_t Length)
```

Реализация для этой записи пока не установлена.

<a id="sym-949038"></a>

## FPacketWriter::FindOrAddType

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 76 · prototype

```
UE_API int32 FPacketWriter::FindOrAddType(FBlobType Type)
```

[Разбор связанной реализации](symbols-0949.md#sym-948579)

<a id="sym-949039"></a>

## FPacketWriter::FindOrAddImport

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 77 · prototype

```
UE_API int32 FPacketWriter::FindOrAddImport(const FBlobHandle & Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948580)

<a id="sym-949040"></a>

## FPacketWriter::WriteTypeTable

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 79 · prototype

```
UE_API void FPacketWriter::WriteTypeTable()
```

[Разбор связанной реализации](symbols-0949.md#sym-948581)

<a id="sym-949041"></a>

## FPacketWriter::WriteImportTable

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 80 · prototype

```
UE_API void FPacketWriter::WriteImportTable()
```

[Разбор связанной реализации](symbols-0949.md#sym-948582)

<a id="sym-949042"></a>

## FPacketWriter::WriteExportTable

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 81 · prototype

```
UE_API void FPacketWriter::WriteExportTable()
```

[Разбор связанной реализации](symbols-0949.md#sym-948583)

<a id="sym-949043"></a>

## FPacketWriter::Align

Source/Developer/Horde/Public/Storage/Bundles/V2/PacketWriter.h, строка 83 · prototype

```
UE_API size_t FPacketWriter::Align(size_t Offset)
```

[Разбор связанной реализации](symbols-0949.md#sym-948584)

<a id="sym-949044"></a>

## FChunkedBufferWriter::FChunkedBufferWriter

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 16 · prototype

```
UE_API FChunkedBufferWriter::FChunkedBufferWriter(size_t InitialSize=1024)
```

[Разбор связанной реализации](symbols-0949.md#sym-948594)

<a id="sym-949045"></a>

## FChunkedBufferWriter::FChunkedBufferWriter

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 17 · prototype

```
FChunkedBufferWriter::FChunkedBufferWriter(const FChunkedBufferWriter &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-949046"></a>

## FChunkedBufferWriter::operator =

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 18 · prototype

```
FChunkedBufferWriter & FChunkedBufferWriter::operator =(const FChunkedBufferWriter &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-949047"></a>

## FChunkedBufferWriter::~FChunkedBufferWriter

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 19 · prototype

```
UE_API FChunkedBufferWriter::~FChunkedBufferWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948595)

<a id="sym-949048"></a>

## FChunkedBufferWriter::Reset

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 22 · prototype

```
UE_API void FChunkedBufferWriter::Reset()
```

[Разбор связанной реализации](symbols-0949.md#sym-948596)

Комментарий исходника

```
Reset the contents of this writer.
```

<a id="sym-949049"></a>

## FChunkedBufferWriter::GetLength

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 25 · prototype

```
UE_API size_t FChunkedBufferWriter::GetLength() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948597)

Комментарий исходника

```
Gets the current written length of this buffer.
```

<a id="sym-949050"></a>

## FChunkedBufferWriter::Slice

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 28 · prototype

```
UE_API FSharedBufferView FChunkedBufferWriter::Slice(size_t Offset,size_t Length) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948598)

Комментарий исходника

```
Get a handle to part of the written buffer
```

<a id="sym-949051"></a>

## FChunkedBufferWriter::GetView

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 31 · prototype

```
UE_API TArray<FMemoryView> FChunkedBufferWriter::GetView() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948599)

Комментарий исходника

```
Gets a view over the underlying buffer.
```

<a id="sym-949052"></a>

## FChunkedBufferWriter::CopyTo

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 34 · prototype

```
UE_API void FChunkedBufferWriter::CopyTo(void * Buffer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948600)

Комментарий исходника

```
Copies the entire contents of this writer to another buffer.
```

<a id="sym-949053"></a>

## FChunkedBufferWriter::GetOutputBuffer

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 37 · prototype

```
UE_API FMutableMemoryView FChunkedBufferWriter::GetOutputBuffer(size_t UsedSize,size_t DesiredSize)
```

[Разбор связанной реализации](symbols-0949.md#sym-948601)

Комментарий исходника

```
Gets an output buffer for writing.
```

<a id="sym-949054"></a>

## FChunkedBufferWriter::Advance

Source/Developer/Horde/Public/Storage/ChunkedBufferWriter.h, строка 40 · prototype

```
UE_API void FChunkedBufferWriter::Advance(size_t Size)
```

[Разбор связанной реализации](symbols-0949.md#sym-948602)

Комментарий исходника

```
Increase the length of the written data.
```

<a id="sym-949055"></a>

## FBundleStorageClient::FBundleStorageClient

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 19 · prototype

```
UE_API FBundleStorageClient::FBundleStorageClient(TSharedRef<FKeyValueStorageClient> InInner)
```

[Разбор связанной реализации](symbols-0949.md#sym-948616)

<a id="sym-949056"></a>

## FBundleStorageClient::~FBundleStorageClient

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 20 · prototype

```
UE_API FBundleStorageClient::~FBundleStorageClient()
```

[Разбор связанной реализации](symbols-0949.md#sym-948617)

<a id="sym-949057"></a>

## FBundleStorageClient::ReadBlob

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 23 · prototype

```
UE_API FBlob FBundleStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948618)

Комментарий исходника

```
FKeyValueStorageClient implementation
```

<a id="sym-949058"></a>

## FBundleStorageClient::WriteBlob

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 24 · prototype

```
UE_API FBlobHandle FBundleStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

[Разбор связанной реализации](symbols-0949.md#sym-948619)

<a id="sym-949059"></a>

## FBundleStorageClient::CreateHandle

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 27 · prototype

```
UE_API FBlobHandle FBundleStorageClient::CreateHandle(const FBlobLocator & Locator) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948620)

Комментарий исходника

```
FBundleStorageClient implementation
```

<a id="sym-949060"></a>

## FBundleStorageClient::CreateWriter

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 28 · prototype

```
UE_API TUniquePtr<FBlobWriter> FBundleStorageClient::CreateWriter(FUtf8String BasePath)
```

[Разбор связанной реализации](symbols-0949.md#sym-948621)

<a id="sym-949061"></a>

## FBundleStorageClient::CreateWriter

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 29 · prototype

```
UE_API TUniquePtr<FBlobWriter> FBundleStorageClient::CreateWriter(FUtf8String BasePath,const FBundleOptions & Options)
```

[Разбор связанной реализации](symbols-0949.md#sym-948622)

<a id="sym-949062"></a>

## FBundleStorageClient::AddAlias

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 31 · prototype

```
UE_API void FBundleStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

[Разбор связанной реализации](symbols-0949.md#sym-948623)

<a id="sym-949063"></a>

## FBundleStorageClient::RemoveAlias

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 32 · prototype

```
UE_API void FBundleStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948624)

<a id="sym-949064"></a>

## FBundleStorageClient::FindAliases

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 33 · prototype

```
UE_API void FBundleStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

[Разбор связанной реализации](symbols-0949.md#sym-948625)

<a id="sym-949065"></a>

## FBundleStorageClient::DeleteRef

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 35 · prototype

```
UE_API bool FBundleStorageClient::DeleteRef(const FRefName & Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948626)

<a id="sym-949066"></a>

## FBundleStorageClient::ReadRef

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 36 · prototype

```
UE_API FBlobHandle FBundleStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948627)

<a id="sym-949067"></a>

## FBundleStorageClient::WriteRef

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 37 · prototype

```
UE_API void FBundleStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Handle,const FRefOptions & Options)
```

[Разбор связанной реализации](symbols-0949.md#sym-948628)

<a id="sym-949068"></a>

## FBundleStorageClient::CreateBundleHandle

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 45 · prototype

```
UE_API TBlobHandle<FBundleHandleData> FBundleStorageClient::CreateBundleHandle(const FBlobLocator & Locator) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 161](symbols-0949.md#sym-948620)

<a id="sym-949069"></a>

## FBundleStorageClient::GetFragmentHandle

Source/Developer/Horde/Public/Storage/Clients/BundleStorageClient.h, строка 46 · prototype

```
UE_API FBlobHandle FBundleStorageClient::GetFragmentHandle(const FBlobHandle & BundleHandle,const FUtf8StringView & Fragment) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948630)

<a id="sym-949070"></a>

## FFileStorageClient::FFileStorageClient

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 17 · prototype

```
UE_API FFileStorageClient::FFileStorageClient(std::filesystem::path InRootDir)
```

[Разбор связанной реализации](symbols-0949.md#sym-948631)

<a id="sym-949071"></a>

## FFileStorageClient::~FFileStorageClient

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 18 · prototype

```
UE_API FFileStorageClient::~FFileStorageClient()
```

[Разбор связанной реализации](symbols-0949.md#sym-948632)

<a id="sym-949072"></a>

## FFileStorageClient::ReadRefFromFile

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 20 · prototype

```
UE_API FBlobLocator FFileStorageClient::ReadRefFromFile(const std::filesystem::path & File)
```

[Разбор связанной реализации](symbols-0949.md#sym-948633)

<a id="sym-949073"></a>

## FFileStorageClient::WriteRefToFile

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 21 · prototype

```
UE_API void FFileStorageClient::WriteRefToFile(const std::filesystem::path & File,const FBlobLocator & Locator)
```

[Разбор связанной реализации](symbols-0949.md#sym-948634)

<a id="sym-949074"></a>

## FFileStorageClient::GetBlobFile

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 23 · prototype

```
UE_API std::filesystem::path FFileStorageClient::GetBlobFile(const FBlobLocator & Locator) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948635)

<a id="sym-949075"></a>

## FFileStorageClient::GetRefFile

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 24 · prototype

```
UE_API std::filesystem::path FFileStorageClient::GetRefFile(const FRefName & Name) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948636)

<a id="sym-949076"></a>

## FFileStorageClient::AddAlias

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 26 · prototype

```
UE_API void FFileStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

[Разбор связанной реализации](symbols-0949.md#sym-948637)

<a id="sym-949077"></a>

## FFileStorageClient::RemoveAlias

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 27 · prototype

```
UE_API void FFileStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948638)

<a id="sym-949078"></a>

## FFileStorageClient::FindAliases

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 28 · prototype

```
UE_API void FFileStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

[Разбор связанной реализации](symbols-0949.md#sym-948639)

<a id="sym-949079"></a>

## FFileStorageClient::DeleteRef

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 30 · prototype

```
UE_API bool FFileStorageClient::DeleteRef(const FRefName & Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948640)

<a id="sym-949080"></a>

## FFileStorageClient::ReadRef

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 31 · prototype

```
UE_API FBlobHandle FFileStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948641)

<a id="sym-949081"></a>

## FFileStorageClient::WriteRef

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 32 · prototype

```
UE_API void FFileStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Handle,const FRefOptions & Options)
```

[Разбор связанной реализации](symbols-0949.md#sym-948642)

<a id="sym-949082"></a>

## FFileStorageClient::ReadBlob

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 35 · prototype

```
UE_API FBlob FFileStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948643)

<a id="sym-949083"></a>

## FFileStorageClient::WriteBlob

Source/Developer/Horde/Public/Storage/Clients/FileStorageClient.h, строка 36 · prototype

```
UE_API FBlobHandle FFileStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

[Разбор связанной реализации](symbols-0949.md#sym-948644)

<a id="sym-949084"></a>

## FKeyValueStorageClient::ReadBlob

Source/Developer/Horde/Public/Storage/Clients/KeyValueStorageClient.h, строка 18 · prototype

```
FBlob FKeyValueStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949085"></a>

## FKeyValueStorageClient::WriteBlob

Source/Developer/Horde/Public/Storage/Clients/KeyValueStorageClient.h, строка 21 · prototype

```
FBlobHandle FKeyValueStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949086"></a>

## FKeyValueStorageClient::CreateHandle

Source/Developer/Horde/Public/Storage/Clients/KeyValueStorageClient.h, строка 24 · prototype

```
UE_API FBlobHandle FKeyValueStorageClient::CreateHandle(const FBlobLocator & Locator) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948652)

Комментарий исходника

```
Implementation of FStorageClient
```

<a id="sym-949087"></a>

## FKeyValueStorageClient::CreateWriter

Source/Developer/Horde/Public/Storage/Clients/KeyValueStorageClient.h, строка 25 · prototype

```
UE_API TUniquePtr<FBlobWriter> FKeyValueStorageClient::CreateWriter(FUtf8String BasePath=FUtf8String ())
```

[Разбор связанной реализации](symbols-0949.md#sym-948653)

<a id="sym-949088"></a>

## FMemoryStorageClient::FMemoryStorageClient

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 16 · prototype

```
UE_API FMemoryStorageClient::FMemoryStorageClient()
```

[Разбор связанной реализации](symbols-0949.md#sym-948654)

<a id="sym-949089"></a>

## FMemoryStorageClient::~FMemoryStorageClient

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 17 · prototype

```
UE_API FMemoryStorageClient::~FMemoryStorageClient()
```

[Разбор связанной реализации](symbols-0949.md#sym-948655)

<a id="sym-949090"></a>

## FMemoryStorageClient::AddAlias

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 19 · prototype

```
UE_API void FMemoryStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

[Разбор связанной реализации](symbols-0949.md#sym-948656)

<a id="sym-949091"></a>

## FMemoryStorageClient::RemoveAlias

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 20 · prototype

```
UE_API void FMemoryStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948657)

<a id="sym-949092"></a>

## FMemoryStorageClient::FindAliases

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 21 · prototype

```
UE_API void FMemoryStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

[Разбор связанной реализации](symbols-0949.md#sym-948659)

<a id="sym-949093"></a>

## FMemoryStorageClient::DeleteRef

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 23 · prototype

```
UE_API bool FMemoryStorageClient::DeleteRef(const FRefName & Name)
```

[Разбор связанной реализации](symbols-0949.md#sym-948660)

<a id="sym-949094"></a>

## FMemoryStorageClient::ReadRef

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 24 · prototype

```
UE_API FBlobHandle FMemoryStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948661)

<a id="sym-949095"></a>

## FMemoryStorageClient::WriteRef

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 25 · prototype

```
UE_API void FMemoryStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Target,const FRefOptions & Options)
```

[Разбор связанной реализации](symbols-0949.md#sym-948662)

<a id="sym-949096"></a>

## FMemoryStorageClient::ReadBlob

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 28 · prototype

```
UE_API FBlob FMemoryStorageClient::ReadBlob(const FBlobLocator & Locator) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948663)

<a id="sym-949097"></a>

## FMemoryStorageClient::WriteBlob

Source/Developer/Horde/Public/Storage/Clients/MemoryStorageClient.h, строка 29 · prototype

```
UE_API FBlobHandle FMemoryStorageClient::WriteBlob(const FUtf8StringView & BasePath,const FBlobType & Type,const TArrayView<FMemoryView> & Data,const TArrayView<FBlobHandle> & Imports)
```

[Разбор связанной реализации](symbols-0949.md#sym-948664)

<a id="sym-949098"></a>

## FChunkNode::FChunkNode

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 41 · prototype

```
UE_API FChunkNode::FChunkNode()
```

[Разбор связанной реализации](symbols-0949.md#sym-948665)

<a id="sym-949099"></a>

## FChunkNode::FChunkNode

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 42 · prototype

```
UE_API FChunkNode::FChunkNode(TArray<FBlobHandleWithHash> InChildren,FSharedBufferView InData)
```

[Разбор связанной реализации](symbols-0949.md#sym-948666)

<a id="sym-949100"></a>

## FChunkNode::~FChunkNode

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 43 · prototype

```
UE_API FChunkNode::~FChunkNode()
```

[Разбор связанной реализации](symbols-0949.md#sym-948667)

<a id="sym-949101"></a>

## FChunkNode::Read

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 45 · prototype

```
UE_API FChunkNode FChunkNode::Read(FBlob Blob)
```

[Разбор связанной реализации](symbols-0949.md#sym-948668)

<a id="sym-949102"></a>

## FChunkNode::Write

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 46 · prototype

```
UE_API FBlobHandleWithHash FChunkNode::Write(FBlobWriter & Writer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948669)

<a id="sym-949103"></a>

## FChunkNode::Write

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 48 · prototype

```
UE_API FBlobHandleWithHash FChunkNode::Write(FBlobWriter & Writer,const TArrayView<const FBlobHandleWithHash> & Children,FMemoryView Data)
```

[Разбор связанной реализации](symbols-0949.md#sym-948670)

<a id="sym-949104"></a>

## FChunkNodeReader::FChunkNodeReader

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 57 · prototype

```
UE_API FChunkNodeReader::FChunkNodeReader(FBlob Blob)
```

[Разбор связанной реализации](symbols-0949.md#sym-948671)

<a id="sym-949105"></a>

## FChunkNodeReader::FChunkNodeReader

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 58 · prototype

```
UE_API FChunkNodeReader::FChunkNodeReader(const FBlobHandle & Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948672)

<a id="sym-949106"></a>

## FChunkNodeReader::~FChunkNodeReader

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 59 · prototype

```
UE_API FChunkNodeReader::~FChunkNodeReader()
```

[Разбор связанной реализации](symbols-0949.md#sym-948673)

<a id="sym-949107"></a>

## FChunkNodeReader::IsComplete

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 61 · prototype

```
UE_API bool FChunkNodeReader::IsComplete() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948674)

<a id="sym-949108"></a>

## FChunkNodeReader::GetBuffer

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 62 · prototype

```
UE_API FMemoryView FChunkNodeReader::GetBuffer() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948675)

<a id="sym-949109"></a>

## FChunkNodeReader::Advance

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 63 · prototype

```
UE_API void FChunkNodeReader::Advance(int32 Length)
```

[Разбор связанной реализации](symbols-0949.md#sym-948676)

<a id="sym-949110"></a>

## FChunkNodeReader::operator bool

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 65 · prototype

```
UE_API FChunkNodeReader::operator bool() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948677)

<a id="sym-949111"></a>

## FChunkNodeReader::FStackEntry::FStackEntry

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 73 · function

```
FChunkNodeReader::FStackEntry::FStackEntry(FBlob InBlob)
```

AST · строки 73–76

```
74 Инициализирует — : Blob(MoveTemp(InBlob)) , Position(0)
76 Пустое тело функции.
```

<a id="sym-949112"></a>

## FChunkNodeWriter::FChunkNodeWriter

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 87 · prototype

```
UE_API FChunkNodeWriter::FChunkNodeWriter(FBlobWriter & InWriter,const FChunkingOptions & InOptions=FChunkingOptions::Default)
```

[Разбор связанной реализации](symbols-0949.md#sym-948678)

<a id="sym-949113"></a>

## FChunkNodeWriter::~FChunkNodeWriter

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 88 · prototype

```
UE_API FChunkNodeWriter::~FChunkNodeWriter()
```

[Разбор связанной реализации](symbols-0949.md#sym-948679)

<a id="sym-949114"></a>

## FChunkNodeWriter::Write

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 90 · prototype

```
UE_API void FChunkNodeWriter::Write(FMemoryView Data)
```

[Разбор связанной реализации](symbols-0949.md#sym-948680)

<a id="sym-949115"></a>

## FChunkNodeWriter::Flush

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 92 · prototype

```
UE_API FBlobHandleWithHash FChunkNodeWriter::Flush(FIoHash & OutStreamHash)
```

[Разбор связанной реализации](symbols-0949.md#sym-948681)

<a id="sym-949116"></a>

## FChunkNodeWriter::WriteNode

Source/Developer/Horde/Public/Storage/Nodes/ChunkNode.h, строка 106 · prototype

```
UE_API void FChunkNodeWriter::WriteNode()
```

[Разбор связанной реализации](symbols-0949.md#sym-948682)

<a id="sym-949117"></a>

## FDirectoryEntry::FDirectoryEntry

Source/Developer/Horde/Public/Storage/Nodes/DirectoryEntry.h, строка 30 · prototype

```
UE_API FDirectoryEntry::FDirectoryEntry(FBlobHandle InTarget,const FIoHash & InTargetHash,FUtf8String InName,int64 InLength)
```

[Разбор связанной реализации](symbols-0949.md#sym-948683)

<a id="sym-949118"></a>

## FDirectoryEntry::~FDirectoryEntry

Source/Developer/Horde/Public/Storage/Nodes/DirectoryEntry.h, строка 31 · prototype

```
UE_API FDirectoryEntry::~FDirectoryEntry()
```

[Разбор связанной реализации](symbols-0949.md#sym-948684)

<a id="sym-949119"></a>

## FDirectoryEntry::Read

Source/Developer/Horde/Public/Storage/Nodes/DirectoryEntry.h, строка 33 · prototype

```
UE_API FDirectoryEntry FDirectoryEntry::Read(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948685)

<a id="sym-949120"></a>

## FDirectoryEntry::Write

Source/Developer/Horde/Public/Storage/Nodes/DirectoryEntry.h, строка 34 · prototype

```
UE_API void FDirectoryEntry::Write(FBlobWriter & Writer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948686)

<a id="sym-949121"></a>

## FDirectoryNode::FDirectoryNode

Source/Developer/Horde/Public/Storage/Nodes/DirectoryNode.h, строка 34 · prototype

```
UE_API FDirectoryNode::FDirectoryNode(EDirectoryFlags InFlags=EDirectoryFlags::None)
```

[Разбор связанной реализации](symbols-0949.md#sym-948687)

<a id="sym-949122"></a>

## FDirectoryNode::~FDirectoryNode

Source/Developer/Horde/Public/Storage/Nodes/DirectoryNode.h, строка 35 · prototype

```
UE_API FDirectoryNode::~FDirectoryNode()
```

[Разбор связанной реализации](symbols-0949.md#sym-948688)

<a id="sym-949123"></a>

## FDirectoryNode::Read

Source/Developer/Horde/Public/Storage/Nodes/DirectoryNode.h, строка 37 · prototype

```
UE_API FDirectoryNode FDirectoryNode::Read(const FBlob & Blob)
```

[Разбор связанной реализации](symbols-0949.md#sym-948689)

<a id="sym-949124"></a>

## FDirectoryNode::Write

Source/Developer/Horde/Public/Storage/Nodes/DirectoryNode.h, строка 38 · prototype

```
UE_API FBlobHandle FDirectoryNode::Write(FBlobWriter & Writer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948690)

<a id="sym-949125"></a>

## FFileEntry::FFileEntry

Source/Developer/Horde/Public/Storage/Nodes/FileEntry.h, строка 67 · prototype

```
UE_API FFileEntry::FFileEntry(FBlobHandleWithHash InTarget,FUtf8String InName,EFileEntryFlags InFlags,int64 InLength,const FIoHash & InHash,FSharedBufferView InCustomData)
```

[Разбор связанной реализации](symbols-0949.md#sym-948691)

<a id="sym-949126"></a>

## FFileEntry::~FFileEntry

Source/Developer/Horde/Public/Storage/Nodes/FileEntry.h, строка 68 · prototype

```
UE_API FFileEntry::~FFileEntry()
```

[Разбор связанной реализации](symbols-0949.md#sym-948692)

<a id="sym-949127"></a>

## FFileEntry::Read

Source/Developer/Horde/Public/Storage/Nodes/FileEntry.h, строка 70 · prototype

```
UE_API FFileEntry FFileEntry::Read(FBlobReader & Reader)
```

[Разбор связанной реализации](symbols-0949.md#sym-948693)

<a id="sym-949128"></a>

## FFileEntry::Write

Source/Developer/Horde/Public/Storage/Nodes/FileEntry.h, строка 71 · prototype

```
UE_API void FFileEntry::Write(FBlobWriter & Writer) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948694)

<a id="sym-949129"></a>

## FRefName::FRefName

Source/Developer/Horde/Public/Storage/RefName.h, строка 14 · prototype

```
UE_API FRefName::FRefName(FUtf8String Text)
```

[Разбор связанной реализации](symbols-0949.md#sym-948695)

<a id="sym-949130"></a>

## FRefName::~FRefName

Source/Developer/Horde/Public/Storage/RefName.h, строка 15 · prototype

```
UE_API FRefName::~FRefName()
```

[Разбор связанной реализации](symbols-0949.md#sym-948696)

<a id="sym-949131"></a>

## FRefName::GetText

Source/Developer/Horde/Public/Storage/RefName.h, строка 18 · prototype

```
UE_API const FUtf8String & FRefName::GetText() const
```

[Разбор связанной реализации](symbols-0949.md#sym-948697)

Комментарий исходника

```
Accessor for the underlying string.
```

<a id="sym-949132"></a>

## FRefName::operator ==

Source/Developer/Horde/Public/Storage/RefName.h, строка 20 · prototype

```
UE_API bool FRefName::operator ==(const FRefName & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948698)

<a id="sym-949133"></a>

## FRefName::operator !=

Source/Developer/Horde/Public/Storage/RefName.h, строка 21 · prototype

```
UE_API bool FRefName::operator !=(const FRefName & Other) const
```

[Разбор связанной реализации](symbols-0949.md#sym-948699)

<a id="sym-949134"></a>

## FRefOptions::FRefOptions

Source/Developer/Horde/Public/Storage/RefOptions.h, строка 22 · prototype

```
UE_API FRefOptions::FRefOptions()
```

[Разбор связанной реализации](symbols-0949.md#sym-948701)

<a id="sym-949135"></a>

## FRefCacheTime::FRefCacheTime

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 26 · prototype

```
FRefCacheTime::FRefCacheTime()
```

[Разбор связанной реализации](symbols-0949.md#sym-948702)

<a id="sym-949136"></a>

## FRefCacheTime::FRefCacheTime

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 27 · prototype

```
FRefCacheTime::FRefCacheTime(FTimespan InMaxAge)
```

[Разбор связанной реализации](symbols-0949.md#sym-948703)

<a id="sym-949137"></a>

## FRefCacheTime::FRefCacheTime

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 28 · prototype

```
FRefCacheTime::FRefCacheTime(FDateTime InTime)
```

[Разбор связанной реализации](symbols-0949.md#sym-948704)

<a id="sym-949138"></a>

## FStorageClient::~FStorageClient

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 37 · prototype

```
UE_API FStorageClient::~FStorageClient()
```

[Разбор связанной реализации](symbols-0949.md#sym-948705)

<a id="sym-949139"></a>

## FStorageClient::CreateHandle

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 44 · prototype

```
FBlobHandle FStorageClient::CreateHandle(const FBlobLocator & Locator) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949140"></a>

## FStorageClient::CreateWriter

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 47 · prototype

```
TUniquePtr<FBlobWriter> FStorageClient::CreateWriter(FUtf8String BasePath=FUtf8String ())
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949141"></a>

## FStorageClient::AddAlias

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 54 · prototype

```
void FStorageClient::AddAlias(const char * Name,FBlobAlias Alias)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949142"></a>

## FStorageClient::RemoveAlias

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 57 · prototype

```
void FStorageClient::RemoveAlias(const char * Name,FBlobHandle Handle)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949143"></a>

## FStorageClient::FindAliases

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 60 · prototype

```
void FStorageClient::FindAliases(const char * Name,int MaxResults,TArray<FBlobAlias> & OutAliases)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949144"></a>

## FStorageClient::DeleteRef

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 67 · prototype

```
bool FStorageClient::DeleteRef(const FRefName & Name)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949145"></a>

## FStorageClient::ReadRef

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 70 · prototype

```
FBlobHandle FStorageClient::ReadRef(const FRefName & Name,const FRefCacheTime & CacheTime) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949146"></a>

## FStorageClient::WriteRef

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 73 · prototype

```
UE_API void FStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Handle)
```

[Разбор связанной реализации](symbols-0949.md#sym-948706)

Комментарий исходника

```
Writes a new ref to the store.
```

<a id="sym-949147"></a>

## FStorageClient::WriteRef

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 74 · prototype

```
void FStorageClient::WriteRef(const FRefName & Name,const FBlobHandle & Handle,const FRefOptions & Options)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949148"></a>

## FStorageClient::CreateLocator

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 79 · prototype

```
UE_API FBlobLocator FStorageClient::CreateLocator(const FUtf8StringView & BasePath)
```

[Разбор связанной реализации](symbols-0949.md#sym-948707)

Комментарий исходника

```
Creates a new locator with a particular base path.
```

<a id="sym-949149"></a>

## FBlobAlias::FBlobAlias

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 97 · prototype

```
FBlobAlias::FBlobAlias(FBlobHandle InTarget,int InRank,FSharedBufferView InData)
```

[Разбор связанной реализации](symbols-0949.md#sym-948708)

<a id="sym-949150"></a>

## FBlobAlias::~FBlobAlias

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 98 · prototype

```
FBlobAlias::~FBlobAlias()
```

[Разбор связанной реализации](symbols-0949.md#sym-948709)

<a id="sym-949151"></a>

## FAliasInfo::FAliasInfo

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 115 · prototype

```
FAliasInfo::FAliasInfo(FUtf8String InName,int InRank=0)
```

[Разбор связанной реализации](symbols-0949.md#sym-948710)

<a id="sym-949152"></a>

## FAliasInfo::FAliasInfo

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 116 · prototype

```
FAliasInfo::FAliasInfo(FUtf8String InName,int InRank,FSharedBufferView InData)
```

[Разбор связанной реализации](symbols-0949.md#sym-948711)

<a id="sym-949153"></a>

## FAliasInfo::~FAliasInfo

Source/Developer/Horde/Public/Storage/StorageClient.h, строка 117 · prototype

```
FAliasInfo::~FAliasInfo()
```

[Разбор связанной реализации](symbols-0949.md#sym-948712)

<a id="sym-949154"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/HotReload/Private/HotReload.cpp, строка 57 · prototype

```
DEFINE_LOG_CATEGORY(LogHotReload)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-949155"></a>

## LLM_DEFINE_TAG

Source/Developer/HotReload/Private/HotReload.cpp, строка 61 · prototype

```
LLM_DEFINE_TAG(HotReload)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-949156"></a>

## EThreeStateBool::ToBool

Source/Developer/HotReload/Private/HotReload.cpp, строка 72 · function

```
bool EThreeStateBool::ToBool(EThreeStateBool::Type Value)
```

AST · строки 72–85

```
74 Выбор ветви — switch (Value)
76   Ветка EThreeStateBool::False
77     Возвращает false
78   Ветка EThreeStateBool::True
79     Возвращает true
80   Ветка default
81     Вызывает UE_LOGF(LogHotReload, Fatal, "Can't convert EThreeStateBool to bool value because it's Unknown")
82     Выходит из ближайшего цикла или switch — break;
84 Возвращает false
```

<a id="sym-949157"></a>

## EThreeStateBool::FromBool

Source/Developer/HotReload/Private/HotReload.cpp, строка 87 · function

```
EThreeStateBool::Type EThreeStateBool::FromBool(bool Value)
```

Выбирает возвращаемое выражение по условию Value. При истинном условии вычисляется EThreeStateBool::True, при ложном — EThreeStateBool::False.

AST · строки 87–90

```
89 Возвращает Value ? EThreeStateBool::True : EThreeStateBool::False
```

<a id="sym-949158"></a>

## FScopedHotReload::FScopedHotReload

Source/Developer/HotReload/Private/HotReload.cpp, строка 97 · function

```
FScopedHotReload::FScopedHotReload(TUniquePtr<FReload> & InUniquePtr,const TArray<UPackage * > & InPackages)
```

AST · строки 97–101

```
98 Инициализирует — : UniquePtr(InUniquePtr)
100 Вызывает UniquePtr.Reset(new FReload(EActiveReloadType::HotReload, TEXT("HOTRELOAD"), InPackages, *GLog))
```

<a id="sym-949159"></a>

## FScopedHotReload::FScopedHotReload

Source/Developer/HotReload/Private/HotReload.cpp, строка 103 · function

```
FScopedHotReload::FScopedHotReload(TUniquePtr<FReload> & InUniquePtr)
```

AST · строки 103–107

```
104 Инициализирует — : UniquePtr(InUniquePtr)
106 Вызывает UniquePtr.Reset(new FReload(EActiveReloadType::HotReload, TEXT("HOTRELOAD"), *GLog))
```

<a id="sym-949160"></a>

## FScopedHotReload::~FScopedHotReload

Source/Developer/HotReload/Private/HotReload.cpp, строка 109 · function

```
FScopedHotReload::~FScopedHotReload()
```

Передаёт управление UniquePtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает UniquePtr.Reset()
```

<a id="sym-949161"></a>

## FHotReloadModule::FHotReloadModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 126 · function

```
FHotReloadModule::FHotReloadModule()
```

AST · строки 126–132

```
128 Записывает в ModuleCompileReadPipe значение nullptr
129 Записывает в bRequestCancelCompilation значение false
130 Записывает в bIsAnyGameModuleLoaded значение EThreeStateBool::Unknown
131 Записывает в bDirectoryWatcherInitialized значение false
```

<a id="sym-949162"></a>

## FHotReloadModule::StartupModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 135 · prototype

```
void FHotReloadModule::StartupModule()
```

[Разбор связанной реализации](symbols-0950.md#sym-949208)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-949163"></a>

## FHotReloadModule::ShutdownModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 136 · prototype

```
void FHotReloadModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0950.md#sym-949209)

<a id="sym-949164"></a>

## FHotReloadModule::SaveConfig

Source/Developer/HotReload/Private/HotReload.cpp, строка 139 · prototype

```
void FHotReloadModule::SaveConfig()
```

[Разбор связанной реализации](symbols-0950.md#sym-949211)

Комментарий исходника

```
IHotReloadInterface implementation
```

<a id="sym-949165"></a>

## FHotReloadModule::RecompileModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 140 · prototype

```
bool FHotReloadModule::RecompileModule(const FName InModuleName,FOutputDevice & Ar,ERecompileModuleFlags Flags)
```

[Разбор связанной реализации](symbols-0950.md#sym-949213)

<a id="sym-949166"></a>

## FHotReloadModule::IsCurrentlyCompiling

Source/Developer/HotReload/Private/HotReload.cpp, строка 141 · function

```
bool FHotReloadModule::IsCurrentlyCompiling() const
```

Возвращает результат ModuleCompileProcessHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает ModuleCompileProcessHandle.IsValid()
```

<a id="sym-949167"></a>

## FHotReloadModule::RequestStopCompilation

Source/Developer/HotReload/Private/HotReload.cpp, строка 142 · function

```
void FHotReloadModule::RequestStopCompilation()
```

Выполняет присваивание bRequestCancelCompilation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в bRequestCancelCompilation значение true
```

<a id="sym-949168"></a>

## FHotReloadModule::RebindPackages

Source/Developer/HotReload/Private/HotReload.cpp, строка 143 · prototype

```
ECompilationResult::Type FHotReloadModule::RebindPackages(const TArray<UPackage * > & Packages,EHotReloadFlags Flags,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0950.md#sym-949217)

<a id="sym-949169"></a>

## FHotReloadModule::DoHotReloadFromEditor

Source/Developer/HotReload/Private/HotReload.cpp, строка 144 · prototype

```
ECompilationResult::Type FHotReloadModule::DoHotReloadFromEditor(EHotReloadFlags Flags)
```

[Разбор связанной реализации](symbols-0950.md#sym-949215)

<a id="sym-949170"></a>

## FHotReloadModule::OnModuleCompilerStarted

Source/Developer/HotReload/Private/HotReload.cpp, строка 145 · function

```
FModuleCompilerStartedEvent & FHotReloadModule::OnModuleCompilerStarted()
```

Границы Ctags · строки 145–145

```
145 Возвращает ModuleCompilerStartedEvent
```

<a id="sym-949171"></a>

## FHotReloadModule::OnModuleCompilerFinished

Source/Developer/HotReload/Private/HotReload.cpp, строка 146 · function

```
FModuleCompilerFinishedEvent & FHotReloadModule::OnModuleCompilerFinished()
```

Границы Ctags · строки 146–146

```
146 Возвращает ModuleCompilerFinishedEvent
```

<a id="sym-949172"></a>

## FHotReloadModule::GetModuleCompileMethod

Source/Developer/HotReload/Private/HotReload.cpp, строка 147 · prototype

```
FString FHotReloadModule::GetModuleCompileMethod(FName InModuleName)
```

[Разбор связанной реализации](symbols-0950.md#sym-949212)

<a id="sym-949173"></a>

## FHotReloadModule::IsAnyGameModuleLoaded

Source/Developer/HotReload/Private/HotReload.cpp, строка 148 · prototype

```
bool FHotReloadModule::IsAnyGameModuleLoaded()
```

[Разбор связанной реализации](symbols-0950.md#sym-949239)

<a id="sym-949174"></a>

## FHotReloadModule::Exec_Dev

Source/Developer/HotReload/Private/HotReload.cpp, строка 152 · prototype

```
bool FHotReloadModule::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0950.md#sym-949210)

Комментарий исходника

```
FSelfRegisteringExec implementation
```

<a id="sym-949175"></a>

## FHotReloadModule::FModuleCompilationData::FModuleCompilationData

Source/Developer/HotReload/Private/HotReload.cpp, строка 194 · function

```
FHotReloadModule::FModuleCompilationData::FModuleCompilationData()
```

AST · строки 194–197

```
195 Инициализирует — : bHasFileTimeStamp(false) , CompileMethod(EModuleCompileMethod::Unknown)
197 Пустое тело функции.
```

<a id="sym-949176"></a>

## FHotReloadModule::RefreshHotReloadWatcher

Source/Developer/HotReload/Private/HotReload.cpp, строка 203 · prototype

```
void FHotReloadModule::RefreshHotReloadWatcher()
```

[Разбор связанной реализации](symbols-0950.md#sym-949224)

Комментарий исходника

```
Adds a callback to directory watcher for the game binaries folder.
```

<a id="sym-949177"></a>

## FHotReloadModule::AddHotReloadDirectory

Source/Developer/HotReload/Private/HotReload.cpp, строка 208 · prototype

```
void FHotReloadModule::AddHotReloadDirectory(IDirectoryWatcher * DirectoryWatcher,const FString & BaseDir)
```

[Разбор связанной реализации](symbols-0950.md#sym-949225)

Комментарий исходника

```
Adds a directory watch on the binaries directory under the given folder.
```

<a id="sym-949178"></a>

## FHotReloadModule::ShutdownHotReloadWatcher

Source/Developer/HotReload/Private/HotReload.cpp, строка 213 · prototype

```
void FHotReloadModule::ShutdownHotReloadWatcher()
```

[Разбор связанной реализации](symbols-0950.md#sym-949226)

Комментарий исходника

```
Removes a directory watcher callback
```

<a id="sym-949179"></a>

## FHotReloadModule::DoHotReloadFromIDE

Source/Developer/HotReload/Private/HotReload.cpp, строка 218 · prototype

```
void FHotReloadModule::DoHotReloadFromIDE(const TMap<FName,FString> & NewModules)
```

[Разбор связанной реализации](symbols-0950.md#sym-949228)

Комментарий исходника

```
Performs hot-reload from IDE (when game DLLs change)
```

<a id="sym-949180"></a>

## FHotReloadModule::RebindPackagesInternal

Source/Developer/HotReload/Private/HotReload.cpp, строка 223 · prototype

```
ECompilationResult::Type FHotReloadModule::RebindPackagesInternal(const TArray<UPackage * > & Packages,const TArray<FName> & DependentModules,EHotReloadFlags Flags,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0950.md#sym-949218)

Комментарий исходника

```
Performs internal module recompilation
```

<a id="sym-949181"></a>

## FHotReloadModule::DoHotReloadInternal

Source/Developer/HotReload/Private/HotReload.cpp, строка 228 · prototype

```
ECompilationResult::Type FHotReloadModule::DoHotReloadInternal(const TMap<FName,FString> & ChangedModuleNames,const TArray<UPackage * > & Packages,const TArray<FName> & InDependentModules,FOutputDevice & HotReloadAr)
```

[Разбор связанной реализации](symbols-0950.md#sym-949216)

Комментарий исходника

```
Does the actual hot-reload, unloads old modules, loads new ones
```

<a id="sym-949182"></a>

## FHotReloadModule::RegisterForReinstancing

Source/Developer/HotReload/Private/HotReload.cpp, строка 231 · prototype

```
void FHotReloadModule::RegisterForReinstancing(UClass * OldClass,UClass * NewClass,EHotReloadedClassFlags Flags)
```

[Разбор связанной реализации](symbols-0950.md#sym-949220)

<a id="sym-949183"></a>

## FHotReloadModule::ReinstanceClasses

Source/Developer/HotReload/Private/HotReload.cpp, строка 232 · prototype

```
void FHotReloadModule::ReinstanceClasses()
```

[Разбор связанной реализации](symbols-0950.md#sym-949221)

<a id="sym-949184"></a>

## FHotReloadModule::Tick

Source/Developer/HotReload/Private/HotReload.cpp, строка 238 · prototype

```
bool FHotReloadModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0950.md#sym-949227)

Комментарий исходника

```
Tick function for FTSTicker: checks for re-loaded modules and does hot-reload from IDE
```

<a id="sym-949185"></a>

## FHotReloadModule::OnHotReloadBinariesChanged

Source/Developer/HotReload/Private/HotReload.cpp, строка 243 · prototype

```
void FHotReloadModule::OnHotReloadBinariesChanged(const TArray<struct FFileChangeData> & FileChanges)
```

[Разбор связанной реализации](symbols-0950.md#sym-949222)

Комментарий исходника

```
Directory watcher callback
```

<a id="sym-949186"></a>

## FHotReloadModule::StripModuleSuffixFromFilename

Source/Developer/HotReload/Private/HotReload.cpp, строка 248 · prototype

```
void FHotReloadModule::StripModuleSuffixFromFilename(FString & InOutModuleFilename,const FString & ModuleName)
```

[Разбор связанной реализации](symbols-0950.md#sym-949223)

Комментарий исходника

```
Strips hot-reload suffix from module filename.
```

<a id="sym-949187"></a>

## FHotReloadModule::RecordAnalyticsEvent

Source/Developer/HotReload/Private/HotReload.cpp, строка 253 · prototype

```
void FHotReloadModule::RecordAnalyticsEvent(const TCHAR * ReloadFrom,ECompilationResult::Type Result,double Duration,int32 PackageCount,int32 DependentModulesCount)
```

[Разбор связанной реализации](symbols-0950.md#sym-949229)

Комментарий исходника

```
Sends analytics event about the re-load
```

<a id="sym-949188"></a>

## FHotReloadModule::OnModuleCompileSucceeded

Source/Developer/HotReload/Private/HotReload.cpp, строка 265 · prototype

```
void FHotReloadModule::OnModuleCompileSucceeded(FName ModuleName,const FString & ModuleFilename)
```

[Разбор связанной реализации](symbols-0950.md#sym-949230)

Комментарий исходника

```
Called for successfully re-complied module
```

<a id="sym-949189"></a>

## FHotReloadModule::MakeUBTArgumentsForModuleCompiling

Source/Developer/HotReload/Private/HotReload.cpp, строка 268 · prototype

```
FString FHotReloadModule::MakeUBTArgumentsForModuleCompiling()
```

[Разбор связанной реализации](symbols-0950.md#sym-949231)

Комментарий исходника

```
Returns arguments to pass to UnrealBuildTool when compiling modules
```

<a id="sym-949190"></a>

## FHotReloadModule::StartCompilingModuleDLLs

Source/Developer/HotReload/Private/HotReload.cpp, строка 281 · prototype

```
bool FHotReloadModule::StartCompilingModuleDLLs(const TArray<FModuleToRecompile> & ModuleNames,FRecompileModulesCallback && InRecompileModulesCallback,FOutputDevice & Ar,const FString & InAdditionalCmdLineArgs,ERecompileModuleFlags Flags)
```

[Разбор связанной реализации](symbols-0950.md#sym-949232)

Комментарий исходника

```
Starts compiling DLL files for one or more modules.

@param ModuleNames The list of modules to compile.
@param InRecompileModulesCallback Callback function to make when module recompiles.
@param Ar
@param InAdditionalCmdLineArgs Additional arguments to pass to UBT.
 @param Flags Compilation flags
@return true if successful, false otherwise.
```

<a id="sym-949191"></a>

## FHotReloadModule::InvokeUnrealBuildToolForCompile

Source/Developer/HotReload/Private/HotReload.cpp, строка 287 · prototype

```
bool FHotReloadModule::InvokeUnrealBuildToolForCompile(const FString & InCmdLineParams,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0950.md#sym-949233)

Комментарий исходника

```
Launches UnrealBuildTool with the specified command line parameters
```

<a id="sym-949192"></a>

## FHotReloadModule::CheckForFinishedModuleDLLCompile

Source/Developer/HotReload/Private/HotReload.cpp, строка 290 · prototype

```
void FHotReloadModule::CheckForFinishedModuleDLLCompile(EHotReloadFlags Flags,bool & bCompileStillInProgress,bool & bCompileSucceeded,FOutputDevice & Ar,bool bFireEvents=true)
```

[Разбор связанной реализации](symbols-0950.md#sym-949234)

Комментарий исходника

```
Checks to see if a pending compilation action has completed and optionally waits for it to finish.  If completed, fires any appropriate callbacks and reports status provided bFireEvents is true.
```

<a id="sym-949193"></a>

## FHotReloadModule::UpdateModuleCompileData

Source/Developer/HotReload/Private/HotReload.cpp, строка 293 · prototype

```
void FHotReloadModule::UpdateModuleCompileData(FName ModuleName)
```

[Разбор связанной реализации](symbols-0950.md#sym-949235)

Комментарий исходника

```
Called when the compile data for a module need to be update in memory and written to config
```

<a id="sym-949194"></a>

## FHotReloadModule::ReadModuleCompilationInfoFromConfig

Source/Developer/HotReload/Private/HotReload.cpp, строка 296 · prototype

```
void FHotReloadModule::ReadModuleCompilationInfoFromConfig(FName ModuleName,FModuleCompilationData & CompileData)
```

[Разбор связанной реализации](symbols-0950.md#sym-949236)

Комментарий исходника

```
Called when a new module is added to the manager to get the saved compile data from config
```

<a id="sym-949195"></a>

## FHotReloadModule::WriteModuleCompilationInfoToConfig

Source/Developer/HotReload/Private/HotReload.cpp, строка 299 · prototype

```
void FHotReloadModule::WriteModuleCompilationInfoToConfig(FName ModuleName,const FModuleCompilationData & CompileData)
```

[Разбор связанной реализации](symbols-0950.md#sym-949237)

Комментарий исходника

```
Saves the module's compile data to config
```

<a id="sym-949196"></a>

## FHotReloadModule::GetModuleFileTimeStamp

Source/Developer/HotReload/Private/HotReload.cpp, строка 302 · prototype

```
bool FHotReloadModule::GetModuleFileTimeStamp(FName ModuleName,FDateTime & OutFileTimeStamp) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949238)

Комментарий исходника

```
Access the module's file and read the timestamp from the file system. Returns true if the timestamp was read successfully.
```

<a id="sym-949197"></a>

## FHotReloadModule::ContainsOnlyGameModules

Source/Developer/HotReload/Private/HotReload.cpp, строка 305 · prototype

```
bool FHotReloadModule::ContainsOnlyGameModules(const TArray<FModuleToRecompile> & ModuleNames) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949240)

Комментарий исходника

```
Checks if the specified array of modules to recompile contains only game modules
```

<a id="sym-949198"></a>

## FHotReloadModule::ModulesChangedCallback

Source/Developer/HotReload/Private/HotReload.cpp, строка 308 · prototype

```
void FHotReloadModule::ModulesChangedCallback(FName ModuleName,EModuleChangeReason ReasonForChange)
```

[Разбор связанной реализации](symbols-0950.md#sym-949241)

Комментарий исходника

```
Callback registered with ModuleManager to know if any new modules have been loaded
```

<a id="sym-949199"></a>

## FHotReloadModule::PluginMountedCallback

Source/Developer/HotReload/Private/HotReload.cpp, строка 311 · prototype

```
void FHotReloadModule::PluginMountedCallback(IPlugin & Plugin)
```

[Разбор связанной реализации](symbols-0950.md#sym-949242)

Комментарий исходника

```
Callback registered with PluginManager to know if any new plugins have been created
```

<a id="sym-949200"></a>

## IMPLEMENT_MODULE

Source/Developer/HotReload/Private/HotReload.cpp, строка 374 · prototype

```
IMPLEMENT_MODULE(FHotReloadModule,HotReload)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949201"></a>

## UEHotReload_Private::GetEditorRunsDir

Source/Developer/HotReload/Private/HotReload.cpp, строка 395 · function

```
FString UEHotReload_Private::GetEditorRunsDir()
```

AST · строки 395–400

```
397 Объявляет — FString TempDir = FPaths::EngineIntermediateDir();
399 Возвращает FPaths::Combine(*TempDir, TEXT("EditorRuns"))
```

<a id="sym-949202"></a>

## UEHotReload_Private::CreateFileThatIndicatesEditorRunIfNeeded

Source/Developer/HotReload/Private/HotReload.cpp, строка 405 · function

```
void UEHotReload_Private::CreateFileThatIndicatesEditorRunIfNeeded()
```

AST · строки 405–433

```
407 Ветка препроцессора — #if WITH_EDITOR
408   Объявляет — IPlatformFile& FS = IPlatformFile::GetPlatformPhysical();
410   Объявляет — FString EditorRunsDir = GetEditorRunsDir();
411   Объявляет — FString FileName = FPaths::Combine(*EditorRunsDir, *FString::Printf(TEXT("%d"), FPlatformProcess::GetCurrentProcessId()));
413   Если (FS.FileExists(*FileName))
415     Если (!GIsEditor)
417       Вызывает FS.DeleteFile(*FileName)
420   Иначе
422     Если (GIsEditor)
424       Если (!FS.CreateDirectory(*EditorRunsDir))
426         Завершает вызов без значения
429       Операция — delete FS.OpenWrite(*FileName)
```

<a id="sym-949203"></a>

## UEHotReload_Private::DeleteFileThatIndicatesEditorRunIfNeeded

Source/Developer/HotReload/Private/HotReload.cpp, строка 438 · function

```
void UEHotReload_Private::DeleteFileThatIndicatesEditorRunIfNeeded()
```

AST · строки 438–451

```
440 Ветка препроцессора — #if WITH_EDITOR
441   Объявляет — IPlatformFile& FS = IPlatformFile::GetPlatformPhysical();
443   Объявляет — FString EditorRunsDir = GetEditorRunsDir();
444   Объявляет — FString FileName = FPaths::Combine(*EditorRunsDir, *FString::Printf(TEXT("%d"), FPlatformProcess::GetCurrentProcessId()));
446   Если (FS.FileExists(*FileName))
448     Вызывает FS.DeleteFile(*FileName)
```

<a id="sym-949204"></a>

## UEHotReload_Private::GetGameModuleNames

Source/Developer/HotReload/Private/HotReload.cpp, строка 456 · function

```
TArray<FString> UEHotReload_Private::GetGameModuleNames(const FModuleManager & ModuleManager)
```

AST · строки 456–474

```
458 Объявляет — TArray<FString> Result;
461 Объявляет — TArray<FModuleStatus> ModuleStatuses;
462 Вызывает ModuleManager.QueryModules(ModuleStatuses)
464 Перебор — for (FModuleStatus& ModuleStatus : ModuleStatuses)
467   Если (ModuleStatus.bIsLoaded && ModuleStatus.bIsGameModule)
469     Вызывает Result.Add(MoveTemp(ModuleStatus.Name))
473 Возвращает Result
```

<a id="sym-949205"></a>

## UEHotReload_Private::GetGameModuleFilenames

Source/Developer/HotReload/Private/HotReload.cpp, строка 479 · function

```
TMap<FName,FString> UEHotReload_Private::GetGameModuleFilenames(const FModuleManager & ModuleManager)
```

AST · строки 479–497

```
481 Объявляет — TMap<FName, FString> Result;
484 Объявляет — TArray< FModuleStatus > ModuleStatuses;
485 Вызывает ModuleManager.QueryModules(ModuleStatuses)
487 Перебор — for (FModuleStatus& ModuleStatus : ModuleStatuses)
490   Если (ModuleStatus.bIsLoaded && ModuleStatus.bIsGameModule)
492     Вызывает Result.Add(*ModuleStatus.Name, MoveTemp(ModuleStatus.FilePath))
496 Возвращает Result
```

<a id="sym-949206"></a>

## UEHotReload_Private::SplitByPackagesAndDependentNames

Source/Developer/HotReload/Private/HotReload.cpp, строка 508 · function

```
FPackagesAndDependentNames UEHotReload_Private::SplitByPackagesAndDependentNames(const TArray<FString> & ModuleNames)
```

AST · строки 508–527

```
510 Объявляет — FPackagesAndDependentNames Result;
512 Перебор — for (const FString& ModuleName : ModuleNames)
514   Объявляет — FString PackagePath = TEXT("/Script/") + ModuleName;
516   Если (UPackage* Package = FindPackage(nullptr, *PackagePath))
518     Вызывает Result.Packages.Add(Package)
520   Иначе
522     Вызывает Result.DependentNames.Add(*ModuleName)
526 Возвращает Result
```

<a id="sym-949207"></a>

## HotReloadModule::DisableHotReloadForThisRun

Source/Developer/HotReload/Private/HotReload.cpp, строка 532 · function

```
bool HotReloadModule::DisableHotReloadForThisRun()
```

AST · строки 532–536

```
535 Возвращает FApp::IsUnattended() || IsRunningCommandlet()
```

<a id="sym-949208"></a>

## FHotReloadModule::StartupModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 539 · function

```
void FHotReloadModule::StartupModule()
```

AST с фрагментами · строки 539–570

```
541 Вызывает LLM_SCOPE_BYTAG(HotReload)
543 Если (HotReloadModule::DisableHotReloadForThisRun())
545   Завершает вызов без значения
548 Вызывает UEHotReload_Private::CreateFileThatIndicatesEditorRunIfNeeded()
550 Записывает в bIsHotReloadingFromEditor значение false
552 Ветка препроцессора — #if WITH_ENGINE
554   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCoreUObjectDelegates::RegisterClassForHotReloadReinstancingDelegate.AddRaw(this, &FHotReloadModule::RegisterForReinstancing);
556   Вызывает FCoreUObjectDelegates::ReinstanceHotReloadedClassesDelegate.AddRaw(this, &FHotReloadModule::ReinstanceClasses)
557   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
561 Вызывает RefreshHotReloadWatcher()
564 Записывает в TickerDelegate значение FTickerDelegate::CreateRaw(this, &FHotReloadModule::Tick)
565 Записывает в TickerDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickerDelegate)
567 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FHotReloadModule::ModulesChangedCallback)
569 Вызывает IPluginManager::Get().OnNewPluginCreated().AddRaw(this, &FHotReloadModule::PluginMountedCallback)
```

<a id="sym-949209"></a>

## FHotReloadModule::ShutdownModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 572 · function

```
void FHotReloadModule::ShutdownModule()
```

AST · строки 572–583

```
574 Если (HotReloadModule::DisableHotReloadForThisRun())
576   Завершает вызов без значения
579 Вызывает FTSTicker::RemoveTicker(TickerDelegateHandle)
580 Вызывает ShutdownHotReloadWatcher()
582 Вызывает UEHotReload_Private::DeleteFileThatIndicatesEditorRunIfNeeded()
```

<a id="sym-949210"></a>

## FHotReloadModule::Exec_Dev

Source/Developer/HotReload/Private/HotReload.cpp, строка 585 · function

```
bool FHotReloadModule::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 585–607

```
587 Ветка препроцессора — #if !UE_BUILD_SHIPPING
588   Если ( FParse::Command( &Cmd, TEXT( "Module" ) ) )
590     Ветка препроцессора — #if WITH_HOT_RELOAD
592       Если ( FParse::Command( &Cmd, TEXT( "Recompile" ) ) )
594         Объявляет — const FString ModuleNameStr = FParse::Token( Cmd, 0 );
595         Если ( !ModuleNameStr.IsEmpty() )
597           Объявляет — const FName ModuleName( *ModuleNameStr );
598           Вызывает RecompileModule(ModuleName, Ar, ERecompileModuleFlags::ReloadAfterRecompile | ERecompileModuleFlags::FailIfGeneratedCodeChanges)
601         Возвращает true
606 Возвращает false
```

<a id="sym-949211"></a>

## FHotReloadModule::SaveConfig

Source/Developer/HotReload/Private/HotReload.cpp, строка 609 · function

```
void FHotReloadModule::SaveConfig()
```

AST · строки 609–620

```
612 Объявляет — TArray<FModuleStatus> Modules;
613 Вызывает FModuleManager::Get().QueryModules(Modules)
616 Перебор — for( const FModuleStatus &Module : Modules )
618   Вызывает UpdateModuleCompileData(*Module.Name)
```

<a id="sym-949212"></a>

## FHotReloadModule::GetModuleCompileMethod

Source/Developer/HotReload/Private/HotReload.cpp, строка 622 · function

```
FString FHotReloadModule::GetModuleCompileMethod(FName InModuleName)
```

AST · строки 622–640

```
624 Вызывает LLM_SCOPE_BYTAG(HotReload)
626 Если (!ModuleCompileData.Contains(InModuleName))
628   Вызывает UpdateModuleCompileData(InModuleName)
631 Выбор ветви — switch(ModuleCompileData.FindChecked(InModuleName).Get().CompileMethod)
633   Ветка EModuleCompileMethod::External
634     Возвращает HotReloadDefs::CompileMethodExternal
635   Ветка EModuleCompileMethod::Runtime
636     Возвращает HotReloadDefs::CompileMethodRuntime
637   Ветка default
638     Возвращает HotReloadDefs::CompileMethodUnknown
```

<a id="sym-949213"></a>

## FHotReloadModule::RecompileModule

Source/Developer/HotReload/Private/HotReload.cpp, строка 642 · function

```
bool FHotReloadModule::RecompileModule(const FName InModuleName,FOutputDevice & Ar,ERecompileModuleFlags Flags)
```

AST · строки 642–758

```
644 Ветка препроцессора — #if WITH_HOT_RELOAD
646   Ветка препроцессора — #if WITH_LIVE_CODING
647     Объявляет — ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME);
648     Если (LiveCoding != nullptr && LiveCoding->IsEnabledForSession())
650       Вызывает UE_LOGF(LogHotReload, Error, "Unable to hot-reload modules while Live Coding is enabled.")
651       Возвращает false
655   Вызывает UE_LOGF(LogHotReload, Log, "Recompiling module %ls...", *InModuleName.ToString())
658   Объявляет — TGuardValue<bool> GuardHotReloadingFromEditorFlag(bIsHotReloadingFromEditor, true);
663   Вызывает ModulesRecentlyCompiledInTheEditor.Empty()
666   Объявляет — FFormatNamedArguments Args;
667   Вызывает Args.Add( TEXT("CodeModuleName"), FText::FromName( InModuleName ) )
668   Объявляет — const FText StatusUpdate = FText::Format( NSLOCTEXT("ModuleManager", "Recompile_SlowTaskName", "Compiling {CodeModuleName}..."), Args );
670   Объявляет — FScopedSlowTask SlowTask(2, StatusUpdate);
671   Вызывает SlowTask.MakeDialog()
673   Вызывает ModuleCompilerStartedEvent.Broadcast(false)
675   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
678   Вызывает ModuleManager.AddModule( InModuleName )
682   Объявляет — const bool bWasModuleLoaded = ModuleManager.IsModuleLoaded( InModuleName );
684   Вызывает SlowTask.EnterProgressFrame()
693   Объявляет — auto RecompileModuleDLLs = [this, &Ar, Flags](const TArray< FModuleToRecompile >& ModuleNames) { bool bCompileSucceeded = false; const FString AdditionalArguments = MakeUBTArgumentsForModuleCompiling(); if (StartCompilingModuleDLLs(ModuleNames, nullptr, Ar, AdditionalArguments, Flags)) { bool bCompileStillInProgress = false; CheckForFinishedModuleDLLCompile( EHotReloadFlags::WaitForCompletion, bCompileStillInProgress, bCompileSucceeded, Ar ); } return bCompileSucceeded; };
709   Объявляет — FModuleToRecompile ModuleToRecompile;
710   Записывает в ModuleToRecompile.ModuleName значение InModuleName
711   Вызывает ModuleManager.MakeUniqueModuleFilename( InModuleName, ModuleToRecompile.ModuleFileSuffix, ModuleToRecompile.NewModuleFilename )
713   Объявляет — TArray< FModuleToRecompile > ModulesToRecompile;
714   Вызывает ModulesToRecompile.Add( MoveTemp(ModuleToRecompile) )
715   Вызывает ModulesRecentlyCompiledInTheEditor.Add(InModuleName)
716   Если (!RecompileModuleDLLs(ModulesToRecompile))
718     Возвращает false
721   Вызывает SlowTask.EnterProgressFrame()
724   Если ( bWasModuleLoaded )
726     Вызывает Ar.Logf( TEXT( "Unloading module before compile." ) )
727     Вызывает ModuleManager.UnloadOrAbandonModuleWithCallback( InModuleName, Ar )
729   Иначе
732     Вызывает ModuleManager.ResetModulePathsCache()
736   Если ((bWasModuleLoaded || !!(Flags & ERecompileModuleFlags::ForceCodeProject)) && !!(Flags & ERecompileModuleFlags::ReloadAfterRecompile))
738     Объявляет — FScopedHotReload Guard(Reload);
739     Вызывает Reload->SetSendReloadCompleteNotification(false)
740     Вызывает Ar.Logf( TEXT( "Reloading module %s after successful compile." ), *InModuleName.ToString() )
741     Если (!ModuleManager.LoadModuleWithCallback( InModuleName, Ar ))
743       Возвращает false
746     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
749   Если (!!(Flags & ERecompileModuleFlags::ForceCodeProject))
751     Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.Broadcast(EReloadCompleteReason::HotReloadManual)
754   Возвращает true
755   Ветка препроцессора — #else
756     Возвращает false
```

<a id="sym-949214"></a>

## FHotReloadModule::RecompileModule::__anon0c4256880102

Source/Developer/HotReload/Private/HotReload.cpp, строка 694 · function

```
FHotReloadModule::RecompileModule::__anon0c4256880102(const TArray< FModuleToRecompile >& ModuleNames)
```

Лямбда AST · строки 694–703

```
693 Захват лямбды — [this, &Ar, Flags]
695 Объявляет — bool bCompileSucceeded = false;
696 Объявляет — const FString AdditionalArguments = MakeUBTArgumentsForModuleCompiling();
697 Если (StartCompilingModuleDLLs(ModuleNames, nullptr, Ar, AdditionalArguments, Flags))
699   Объявляет — bool bCompileStillInProgress = false;
700   Вызывает CheckForFinishedModuleDLLCompile( EHotReloadFlags::WaitForCompletion, bCompileStillInProgress, bCompileSucceeded, Ar )
702 Возвращает bCompileSucceeded
```

<a id="sym-949215"></a>

## FHotReloadModule::DoHotReloadFromEditor

Source/Developer/HotReload/Private/HotReload.cpp, строка 760 · function

```
ECompilationResult::Type FHotReloadModule::DoHotReloadFromEditor(EHotReloadFlags Flags)
```

AST · строки 760–781

```
763 Объявляет — const FModuleManager& ModuleManager = FModuleManager::Get();
764 Объявляет — TArray<FString> GameModuleNames = UEHotReload_Private::GetGameModuleNames(ModuleManager);
766 Объявляет — ECompilationResult::Type Result = ECompilationResult::Unsupported;
768 Объявляет — UEHotReload_Private::FPackagesAndDependentNames PackagesAndDependentNames = UEHotReload_Private::SplitByPackagesAndDependentNames(GameModuleNames);
771 Объявляет — double Duration = 0.0;
773 Объявляет — FScopedDurationTimer Timer(Duration);
775 Записывает в Result значение RebindPackagesInternal(PackagesAndDependentNames.Packages, PackagesAndDependentNames.DependentNames, Flags, *GLog)
778 Вызывает RecordAnalyticsEvent(TEXT("Editor"), Result, Duration, PackagesAndDependentNames.Packages.Num(), PackagesAndDependentNames.DependentNames.Num())
780 Возвращает Result
```

<a id="sym-949216"></a>

## FHotReloadModule::DoHotReloadInternal

Source/Developer/HotReload/Private/HotReload.cpp, строка 783 · function

```
ECompilationResult::Type FHotReloadModule::DoHotReloadInternal(const TMap<FName,FString> & ChangedModules,const TArray<UPackage * > & Packages,const TArray<FName> & InDependentModules,FOutputDevice & HotReloadAr)
```

AST · строки 783–882

```
785 Ветка препроцессора — #if WITH_HOT_RELOAD
787   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
789   Вызывает ModuleManager.ResetModulePathsCache()
791   Объявляет — FFeedbackContext& ErrorsFC = UClass::GetDefaultPropertiesFeedbackContext();
792   Вызывает ErrorsFC.ClearWarningsAndErrors()
795   Объявляет — FScopedHotReload Guard(Reload, Packages);
796   Вызывает Reload->SetSendReloadCompleteNotification(false)
799   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
802   Объявляет — TGuardValue<bool> GuardIsInitialLoad(GIsInitialLoad, true);
805   Объявляет — bool bReloadSucceeded = false;
806   Объявляет — ECompilationResult::Type Result = ECompilationResult::Unsupported;
807   Перебор — for (UPackage* Package : Packages)
809     Объявляет — FString PackageName = Package->GetName();
810     Объявляет — FName ShortPackageFName = *FPackageName::GetShortName(PackageName);
812     Если (!ChangedModules.Contains(ShortPackageFName))
814       Переходит к следующей итерации — continue;
819     Вызывает ModuleManager.AbandonModuleWithCallback(ShortPackageFName)
822     Записывает в bReloadSucceeded значение ModuleManager.LoadModule(ShortPackageFName) != nullptr
823     Если (!bReloadSucceeded)
825       Вызывает HotReloadAr.Logf(ELogVerbosity::Warning, TEXT("HotReload failed, reload failed %s."), *PackageName)
826       Записывает в Result значение ECompilationResult::OtherCompilationError
827       Выходит из ближайшего цикла или switch — break;
832   Перебор — for (FName ModuleName : InDependentModules)
834     Если (!ChangedModules.Contains(ModuleName))
836       Переходит к следующей итерации — continue;
839     Вызывает ModuleManager.UnloadOrAbandonModuleWithCallback(ModuleName, HotReloadAr)
840     Объявляет — const bool bLoaded = ModuleManager.LoadModuleWithCallback(ModuleName, HotReloadAr);
841     Если (!bLoaded)
843       Вызывает HotReloadAr.Logf(ELogVerbosity::Warning, TEXT("Unable to reload module %s"), *ModuleName.GetPlainNameString())
847   Если (ErrorsFC.GetNumErrors() || ErrorsFC.GetNumWarnings())
849     Объявляет — TArray<FString> AllErrorsAndWarnings;
850     Вызывает ErrorsFC.GetErrorsAndWarningsAndEmpty(AllErrorsAndWarnings)
852     Объявляет — FString AllInOne;
853     Перебор — for (const FString& ErrorOrWarning : AllErrorsAndWarnings)
855       Обновляет AllInOne операцией += с ErrorOrWarning
856       Обновляет AllInOne операцией += с TEXT("\n")
858     Вызывает HotReloadAr.Logf(ELogVerbosity::Warning, TEXT("Some classes could not be reloaded:\n%s"), *AllInOne)
861   Если (bReloadSucceeded)
863     Вызывает Reload->Finalize()
865     Записывает в Result значение ECompilationResult::Succeeded
869   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.Broadcast(bIsHotReloadingFromEditor ? EReloadCompleteReason::HotReloadManual : EReloadCompleteReason::HotReloadAutomatic)
871   Вызывает HotReloadAr.Logf(ELogVerbosity::Display, TEXT("HotReload took %4.1fs."), FPlatformTime::Seconds() - HotReloadStartTime)
873   Записывает в bIsHotReloadingFromEditor значение false
874   Возвращает Result
876   Ветка препроцессора — #else
878     Записывает в bIsHotReloadingFromEditor значение false
879     Возвращает ECompilationResult::Unsupported
```

<a id="sym-949217"></a>

## FHotReloadModule::RebindPackages

Source/Developer/HotReload/Private/HotReload.cpp, строка 884 · function

```
ECompilationResult::Type FHotReloadModule::RebindPackages(const TArray<UPackage * > & InPackages,EHotReloadFlags Flags,FOutputDevice & Ar)
```

AST · строки 884–922

```
886 Объявляет — ECompilationResult::Type Result = ECompilationResult::Unknown;
889 Объявляет — const FModuleManager& ModuleManager = FModuleManager::Get();
890 Объявляет — TArray<FString> GameModuleNames = UEHotReload_Private::GetGameModuleNames(ModuleManager);
891 Объявляет — UEHotReload_Private::FPackagesAndDependentNames PackagesAndDependentNames = UEHotReload_Private::SplitByPackagesAndDependentNames(GameModuleNames);
894 Объявляет — TSet<UPackage*> PackagesIncludingGame(InPackages);
895 Объявляет — int32 NumInPackages = PackagesIncludingGame.Num();
896 Вызывает PackagesIncludingGame.Append(PackagesAndDependentNames.Packages)
899 Объявляет — bool bInPackagesIncludeGame = PackagesIncludingGame.Num() < NumInPackages + PackagesAndDependentNames.Packages.Num();
902 Объявляет — TArray<UPackage*> Packages;
903 Объявляет — TArray<FName> Dependencies;
904 Если (bInPackagesIncludeGame)
906   Записывает в Packages значение PackagesIncludingGame.Array()
907   Записывает в Dependencies значение MoveTemp(PackagesAndDependentNames.DependentNames)
909 Иначе
911   Записывает в Packages значение InPackages
914 Объявляет — double Duration = 0.0;
916 Объявляет — FScopedDurationTimer RebindTimer(Duration);
917 Записывает в Result значение RebindPackagesInternal(Packages, Dependencies, Flags, Ar)
919 Вызывает RecordAnalyticsEvent(TEXT("Rebind"), Result, Duration, Packages.Num(), Dependencies.Num())
921 Возвращает Result
```

<a id="sym-949218"></a>

## FHotReloadModule::RebindPackagesInternal

Source/Developer/HotReload/Private/HotReload.cpp, строка 924 · function

```
ECompilationResult::Type FHotReloadModule::RebindPackagesInternal(const TArray<UPackage * > & InPackages,const TArray<FName> & DependentModules,EHotReloadFlags Flags,FOutputDevice & Ar)
```

AST · строки 924–1049

```
926 Ветка препроцессора — #if WITH_HOT_RELOAD
927   Если (InPackages.Num() == 0)
929     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("RebindPackages not possible (no packages specified)"))
930     Возвращает ECompilationResult::Unsupported
934   Перебор — for (UPackage* Package : InPackages)
936     Вызывает check(Package)
938     Если (Package->GetOuter())
940       Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Could not rebind package for %s, package is either not bound yet or is not a DLL."), *Package->GetName())
941       Возвращает ECompilationResult::Unsupported
946   Если (IsCurrentlyCompiling())
948     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Could not rebind package because a module compile is already in progress."))
949     Возвращает ECompilationResult::Unsupported
952   Вызывает FModuleManager::Get().ResetModulePathsCache()
954   Записывает в bIsHotReloadingFromEditor значение true
956   Записывает в HotReloadStartTime значение FPlatformTime::Seconds()
958   Объявляет — TArray< FName > ModuleNames;
959   Перебор — for (UPackage* Package : InPackages)
962     Объявляет — FName ShortPackageName = FPackageName::GetShortFName(Package->GetFName());
963     Вызывает ModuleNames.Add(ShortPackageName)
967   Вызывает ModuleNames.Append(DependentModules)
974   Вызывает ModuleCompilerStartedEvent.Broadcast(!(Flags & EHotReloadFlags::WaitForCompletion))
976   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
978   Объявляет — TArray< FModuleToRecompile > ModulesToRecompile;
979   Перебор — for( FName CurModuleName : ModuleNames )
982     Вызывает ModuleManager.AddModule( CurModuleName )
985     Объявляет — FModuleToRecompile ModuleToRecompile;
986     Записывает в ModuleToRecompile.ModuleName значение CurModuleName
987     Вызывает ModuleManager.MakeUniqueModuleFilename( CurModuleName, ModuleToRecompile.ModuleFileSuffix, ModuleToRecompile.NewModuleFilename )
989     Вызывает ModulesToRecompile.Add( ModuleToRecompile )
993   Объявляет — const FString AdditionalArguments = MakeUBTArgumentsForModuleCompiling();
994   Объявляет — bool bCompileStarted = StartCompilingModuleDLLs( ModulesToRecompile, [this, InPackages, DependentModules, &Ar](const TMap<FName, FString>& ChangedModules, bool bRecompileFinished, ECompilationResult::Type CompilationResult) { if (ECompilationResult::Failed(CompilationResult) && bRecompileFinished) { Ar.Logf(ELogVerbosity::Warning, TEXT("HotReload failed, recompile failed")); return; } DoHotReloadInternal(ChangedModules, InPackages, DependentModules, Ar); }, Ar, AdditionalArguments, ERecompileModuleFlags::None );
1011   Если (!bCompileStarted)
1013     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("RebindPackages failed because the compiler could not be started."))
1014     Записывает в bIsHotReloadingFromEditor значение false
1015     Возвращает ECompilationResult::OtherCompilationError
1020   Если (!!(Flags & EHotReloadFlags::WaitForCompletion))
1022     Объявляет — bool bCompileStillInProgress = false;
1023     Объявляет — bool bCompileSucceeded = false;
1024     Объявляет — FOutputDeviceNull NullOutput;
1025     Вызывает CheckForFinishedModuleDLLCompile( Flags, bCompileStillInProgress, bCompileSucceeded, NullOutput )
1026     Если ( !bCompileStillInProgress && !bCompileSucceeded )
1028       Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("RebindPackages failed because compilation failed."))
1029       Записывает в bIsHotReloadingFromEditor значение false
1030       Возвращает ECompilationResult::OtherCompilationError
1034   Если (!!(Flags & EHotReloadFlags::WaitForCompletion))
1036     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("HotReload operation took %4.1fs."), float(FPlatformTime::Seconds() - HotReloadStartTime))
1037     Записывает в bIsHotReloadingFromEditor значение false
1039   Иначе
1041     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("Starting HotReload took %4.1fs."), float(FPlatformTime::Seconds() - HotReloadStartTime))
1044   Возвращает ECompilationResult::Succeeded
1045   Ветка препроцессора — #else
1046     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("RebindPackages not possible (hot reload not supported)"))
1047     Возвращает ECompilationResult::Unsupported
```

<a id="sym-949219"></a>

## FHotReloadModule::RebindPackagesInternal::__anon0c4256880202

Source/Developer/HotReload/Private/HotReload.cpp, строка 997 · function

```
FHotReloadModule::RebindPackagesInternal::__anon0c4256880202(const TMap<FName, FString>& ChangedModules, bool bRecompileFinished, ECompilationResult::Type CompilationResult)
```

Лямбда AST · строки 997–1005

```
996 Захват лямбды — [this, InPackages, DependentModules, &Ar]
998 Если (ECompilationResult::Failed(CompilationResult) && bRecompileFinished)
1000   Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("HotReload failed, recompile failed"))
1001   Завершает вызов без значения
1004 Вызывает DoHotReloadInternal(ChangedModules, InPackages, DependentModules, Ar)
```

<a id="sym-949220"></a>

## FHotReloadModule::RegisterForReinstancing

Source/Developer/HotReload/Private/HotReload.cpp, строка 1052 · function

```
void FHotReloadModule::RegisterForReinstancing(UClass * OldClass,UClass * NewClass,EHotReloadedClassFlags Flags)
```

AST · строки 1052–1072

```
1057 Объявляет — IReload* TempReload = GetActiveReloadInterface();
1058 Если (TempReload == nullptr)
1060   Вызывает Reload.Reset(new FReload(EActiveReloadType::Reinstancing, TEXT(""), *GLog))
1061   Ветка препроцессора — #if WITH_RELOAD
1062     Вызывает BeginReload(Reload->GetType(), *Reload)
1064   Записывает в TempReload значение Reload.Get()
1068 Если (TempReload == Reload.Get() && TempReload->GetType() == EActiveReloadType::Reinstancing)
1070   Вызывает TempReload->NotifyChange(EnumHasAnyFlags(Flags, EHotReloadedClassFlags::Changed) ? NewClass : OldClass, OldClass)
```

<a id="sym-949221"></a>

## FHotReloadModule::ReinstanceClasses

Source/Developer/HotReload/Private/HotReload.cpp, строка 1074 · function

```
void FHotReloadModule::ReinstanceClasses()
```

AST · строки 1074–1083

```
1077 Объявляет — IReload* TempReload = GetActiveReloadInterface();
1078 Если (TempReload == Reload.Get() && TempReload->GetType() == EActiveReloadType::Reinstancing)
1080   Вызывает TempReload->Reinstance()
1081   Вызывает Reload.Reset()
```

<a id="sym-949222"></a>

## FHotReloadModule::OnHotReloadBinariesChanged

Source/Developer/HotReload/Private/HotReload.cpp, строка 1086 · function

```
void FHotReloadModule::OnHotReloadBinariesChanged(const TArray<FFileChangeData> & FileChanges)
```

AST с фрагментами · строки 1086–1148

```
1088 Если (bIsHotReloadingFromEditor)
1091   Завершает вызов без значения
1094 Объявляет — const FModuleManager& ModuleManager = FModuleManager::Get();
1095 Объявляет — TMap<FName, FString> GameModuleFilenames = UEHotReload_Private::GetGameModuleFilenames(ModuleManager);
1097 Если (GameModuleFilenames.Num() == 0)
1099   Завершает вызов без значения
1103 Перебор — for (const FFileChangeData& Change : FileChanges)
1110   Ветка препроцессора — #if PLATFORM_MAC
1111     Если (Change.Action != FFileChangeData::FCA_Modified)
1113       Если (Change.Action != FFileChangeData::FCA_Added)
1113         Операция — 
1116   Переходит к следующей итерации — continue;
1120   Объявляет — FString Filename = FPaths::GetCleanFilename(Change.Filename);
1121   Если (!Filename.EndsWith(FPlatformProcess::GetModuleExtension()))
1123     Переходит к следующей итерации — continue;
1126   Перебор — for (const TPair<FName, FString>& NameFilename : GameModuleFilenames)
1129     Объявляет — FString BaseName = FPaths::GetBaseFilename(NameFilename.Value);
1130     Вызывает StripModuleSuffixFromFilename(BaseName, NameFilename.Key.ToString())
1133     Если (!Filename.StartsWith(BaseName + TEXT("-")))
1135       Переходит к следующей итерации — continue;
1138     Если (ModulesRecentlyCompiledInTheEditor.Contains(NameFilename.Key))
1140       Переходит к следующей итерации — continue;
1144     Вызывает DetectedNewModules.Emplace(NameFilename.Key, Change.Filename)
1145     Вызывает UE_LOGF(LogHotReload, Log, "New module detected: %ls", *Filename)
```

<a id="sym-949223"></a>

## FHotReloadModule::StripModuleSuffixFromFilename

Source/Developer/HotReload/Private/HotReload.cpp, строка 1150 · function

```
void FHotReloadModule::StripModuleSuffixFromFilename(FString & InOutModuleFilename,const FString & ModuleName)
```

AST · строки 1150–1173

```
1153 Объявляет — int32 FirstHyphenIndex = INDEX_NONE;
1154 Если (InOutModuleFilename.FindChar('-', FirstHyphenIndex))
1157   Объявляет — int32 SecondHyphenIndex = FirstHyphenIndex;
1158   Тело цикла — do
1160     Записывает в SecondHyphenIndex значение InOutModuleFilename.Find(TEXT("-"), ESearchCase::CaseSensitive, ESearchDir::FromStart, SecondHyphenIndex + 1)
1161     Если (SecondHyphenIndex != INDEX_NONE)
1164       Объявляет — FString HotReloadedModuleName = InOutModuleFilename.Mid(FirstHyphenIndex + 1, SecondHyphenIndex - FirstHyphenIndex - 1);
1165       Если (HotReloadedModuleName == ModuleName)
1167         Вызывает InOutModuleFilename.MidInline(0, SecondHyphenIndex, EAllowShrinking::No)
1168         Записывает в SecondHyphenIndex значение INDEX_NONE
1158   Условие продолжения — (SecondHyphenIndex != INDEX_NONE)
```

<a id="sym-949224"></a>

## FHotReloadModule::RefreshHotReloadWatcher

Source/Developer/HotReload/Private/HotReload.cpp, строка 1175 · function

```
void FHotReloadModule::RefreshHotReloadWatcher()
```

AST · строки 1175–1193

```
1177 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::Get().LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
1178 Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
1179 Если (DirectoryWatcher)
1182   Вызывает AddHotReloadDirectory(DirectoryWatcher, FPaths::ProjectDir())
1185   Перебор — for(const TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetEnabledPlugins())
1187     Если (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Project && Plugin->GetDescriptor().Modules.Num() > 0)
1189       Вызывает AddHotReloadDirectory(DirectoryWatcher, Plugin->GetBaseDir())
```

<a id="sym-949225"></a>

## FHotReloadModule::AddHotReloadDirectory

Source/Developer/HotReload/Private/HotReload.cpp, строка 1195 · function

```
void FHotReloadModule::AddHotReloadDirectory(IDirectoryWatcher * DirectoryWatcher,const FString & BaseDir)
```

AST · строки 1195–1208

```
1197 Объявляет — FString BinariesPath = FPaths::ConvertRelativePathToFull(BaseDir / TEXT("Binaries") / FPlatformProcess::GetBinariesSubdirectory());
1198 Если (FPaths::DirectoryExists(BinariesPath) && !BinariesFolderChangedDelegateHandles.Contains(BinariesPath))
1200   Объявляет — IDirectoryWatcher::FDirectoryChanged BinariesFolderChangedDelegate = IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FHotReloadModule::OnHotReloadBinariesChanged);
1202   Объявляет — FDelegateHandle Handle;
1203   Если (DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(BinariesPath, BinariesFolderChangedDelegate, Handle))
1205     Вызывает BinariesFolderChangedDelegateHandles.Add(BinariesPath, Handle)
```

<a id="sym-949226"></a>

## FHotReloadModule::ShutdownHotReloadWatcher

Source/Developer/HotReload/Private/HotReload.cpp, строка 1210 · function

```
void FHotReloadModule::ShutdownHotReloadWatcher()
```

AST · строки 1210–1224

```
1212 Объявляет — FDirectoryWatcherModule* DirectoryWatcherModule = FModuleManager::GetModulePtr<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
1213 Если ( DirectoryWatcherModule != nullptr )
1215   Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule->Get();
1216   Если (DirectoryWatcher)
1218     Перебор — for (const TPair<FString, FDelegateHandle>& Pair : BinariesFolderChangedDelegateHandles)
1220       Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(Pair.Key, Pair.Value)
```

<a id="sym-949227"></a>

## FHotReloadModule::Tick

Source/Developer/HotReload/Private/HotReload.cpp, строка 1226 · function

```
bool FHotReloadModule::Tick(float DeltaTime)
```

AST · строки 1226–1298

```
1228 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHotReloadModule_Tick)
1233 Объявляет — bool bCompileStillInProgress = false;
1234 Объявляет — bool bCompileSucceeded = false;
1235 Объявляет — FOutputDeviceNull NullOutput;
1236 Вызывает CheckForFinishedModuleDLLCompile( EHotReloadFlags::None, bCompileStillInProgress, bCompileSucceeded, NullOutput )
1238 Если (DetectedNewModules.Num() == 0)
1240   Возвращает true
1244 Ветка препроцессора — #if WITH_LIVE_CODING
1245   Объявляет — ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME);
1246   Если (LiveCoding != nullptr && LiveCoding->IsEnabledForSession())
1248     Возвращает false
1252 Ветка препроцессора — #if WITH_EDITOR
1253   Если (GEditor)
1256     Если (GEditor->IsPlaySessionInProgress())
1258       Возвращает true
1263     Объявляет — const TIndirectArray<FWorldContext>& WorldContextList = GEditor->GetWorldContexts();
1265     Перебор — for (const FWorldContext& WorldContext : WorldContextList)
1267       Если (WorldContext.World() && WorldContext.World()->WorldType == EWorldType::PIE && WorldContext.World()->NetDriver)
1269         Возвращает true
1276 Если (!FDesktopPlatformModule::Get()->IsUnrealBuildToolRunning())
1278   Объявляет — IFileManager& FileManager = IFileManager::Get();
1282   Цикл — for (auto It = DetectedNewModules.CreateIterator(); It; ++It)
1284     Если (!FileManager.FileExists(*It->Value))
1286       Вызывает It.RemoveCurrent()
1289   Вызывает DoHotReloadFromIDE(DetectedNewModules)
1290   Вызывает DetectedNewModules.Empty()
1292 Иначе
1294   Вызывает UE_LOGF(LogHotReload, Verbose, "Detected %d reloaded modules but UnrealBuildTool is still running", DetectedNewModules.Num())
1297 Возвращает true
```

<a id="sym-949228"></a>

## FHotReloadModule::DoHotReloadFromIDE

Source/Developer/HotReload/Private/HotReload.cpp, строка 1300 · function

```
void FHotReloadModule::DoHotReloadFromIDE(const TMap<FName,FString> & NewModules)
```

AST · строки 1300–1350

```
1302 Объявляет — const FModuleManager& ModuleManager = FModuleManager::Get();
1304 Объявляет — int32 NumPackagesToRebind = 0;
1305 Объявляет — int32 NumDependentModules = 0;
1307 Объявляет — ECompilationResult::Type Result = ECompilationResult::Unsupported;
1309 Объявляет — double Duration = 0.0;
1311 Объявляет — TArray<FString> GameModuleNames = UEHotReload_Private::GetGameModuleNames(ModuleManager);
1312 Если (GameModuleNames.Num() > 0)
1314   Объявляет — FScopedDurationTimer Timer(Duration);
1316   Если (NewModules.Num() == 0)
1318     Завершает вызов без значения
1321   Вызывает UE_LOGF(LogHotReload, Log, "Starting Hot-Reload from IDE")
1323   Записывает в HotReloadStartTime значение FPlatformTime::Seconds()
1325   Объявляет — FScopedSlowTask SlowTask(100.f, LOCTEXT("CompilingGameCode", "Compiling Game Code"));
1326   Вызывает SlowTask.MakeDialog()
1329   Перебор — for (const TPair<FName, FString>& NewModule : NewModules)
1332     Вызывает SlowTask.EnterProgressFrame(10.f / NewModules.Num())
1334     Объявляет — FName ModuleName = NewModule.Key;
1336     Вызывает UpdateModuleCompileData(ModuleName)
1337     Вызывает OnModuleCompileSucceeded(ModuleName, NewModule.Value)
1340   Вызывает SlowTask.EnterProgressFrame(10)
1341   Объявляет — UEHotReload_Private::FPackagesAndDependentNames PackagesAndDependentNames = UEHotReload_Private::SplitByPackagesAndDependentNames(GameModuleNames);
1342   Вызывает SlowTask.EnterProgressFrame(80)
1344   Записывает в NumPackagesToRebind значение PackagesAndDependentNames.Packages.Num()
1345   Записывает в NumDependentModules значение PackagesAndDependentNames.DependentNames.Num()
1346   Записывает в Result значение DoHotReloadInternal(NewModules, PackagesAndDependentNames.Packages, PackagesAndDependentNames.DependentNames, *GLog)
1349 Вызывает RecordAnalyticsEvent(TEXT("IDE"), Result, Duration, NumPackagesToRebind, NumDependentModules)
```

<a id="sym-949229"></a>

## FHotReloadModule::RecordAnalyticsEvent

Source/Developer/HotReload/Private/HotReload.cpp, строка 1352 · function

```
void FHotReloadModule::RecordAnalyticsEvent(const TCHAR * ReloadFrom,ECompilationResult::Type Result,double Duration,int32 PackageCount,int32 DependentModulesCount)
```

AST · строки 1352–1366

```
1354 Ветка препроцессора — #if WITH_ENGINE
1355   Если (FEngineAnalytics::IsAvailable())
1357     Объявляет — TArray< FAnalyticsEventAttribute > ReloadAttribs;
1358     Вызывает ReloadAttribs.Add(FAnalyticsEventAttribute(TEXT("ReloadFrom"), ReloadFrom))
1359     Вызывает ReloadAttribs.Add(FAnalyticsEventAttribute(TEXT("Result"), ECompilationResult::ToString(Result)))
1360     Вызывает ReloadAttribs.Add(FAnalyticsEventAttribute(TEXT("Duration"), FString::Printf(TEXT("%.4lf"), Duration)))
1361     Вызывает ReloadAttribs.Add(FAnalyticsEventAttribute(TEXT("Packages"), FString::Printf(TEXT("%d"), PackageCount)))
1362     Вызывает ReloadAttribs.Add(FAnalyticsEventAttribute(TEXT("DependentModules"), FString::Printf(TEXT("%d"), DependentModulesCount)))
1363     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.HotReload"), ReloadAttribs)
```

<a id="sym-949230"></a>

## FHotReloadModule::OnModuleCompileSucceeded

Source/Developer/HotReload/Private/HotReload.cpp, строка 1368 · function

```
void FHotReloadModule::OnModuleCompileSucceeded(FName ModuleName,const FString & ModuleFilename)
```

AST · строки 1368–1396

```
1370 Ветка препроцессора — #if !IS_MONOLITHIC
1372   Вызывает FModuleManager::Get().SetModuleFilename(ModuleName, ModuleFilename)
1375 Ветка препроцессора — #if WITH_HOT_RELOAD
1378   Объявляет — FModuleCompilationData& CompileData = ModuleCompileData.FindChecked(ModuleName).Get();
1380   Объявляет — FDateTime FileTimeStamp;
1381   Объявляет — bool bGotFileTimeStamp = GetModuleFileTimeStamp(ModuleName, FileTimeStamp);
1383   Записывает в CompileData.bHasFileTimeStamp значение bGotFileTimeStamp
1384   Записывает в CompileData.FileTimeStamp значение FileTimeStamp
1386   Если (CompileData.bHasFileTimeStamp)
1388     Записывает в CompileData.CompileMethod значение EModuleCompileMethod::Runtime
1390   Иначе
1392     Записывает в CompileData.CompileMethod значение EModuleCompileMethod::Unknown
1394   Вызывает WriteModuleCompilationInfoToConfig(ModuleName, CompileData)
```

<a id="sym-949231"></a>

## FHotReloadModule::MakeUBTArgumentsForModuleCompiling

Source/Developer/HotReload/Private/HotReload.cpp, строка 1398 · function

```
FString FHotReloadModule::MakeUBTArgumentsForModuleCompiling()
```

AST · строки 1398–1413

```
1400 Объявляет — FString AdditionalArguments;
1401 Если ( FPaths::IsProjectFilePathSet() )
1404   Объявляет — FString FullProjectPath = FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath());
1405   Обновляет AdditionalArguments операцией += с FString::Printf(TEXT("\"%s\" "), *FullProjectPath)
1408 Ветка препроцессора — #if PLATFORM_MAC_ARM64
1409   Обновляет AdditionalArguments операцией += с "-architecture=arm64"
1412 Возвращает AdditionalArguments
```

<a id="sym-949232"></a>

## FHotReloadModule::StartCompilingModuleDLLs

Source/Developer/HotReload/Private/HotReload.cpp, строка 1416 · function

```
bool FHotReloadModule::StartCompilingModuleDLLs(const TArray<FModuleToRecompile> & ModuleNames,FRecompileModulesCallback && InRecompileModulesCallback,FOutputDevice & Ar,const FString & InAdditionalCmdLineArgs,ERecompileModuleFlags Flags)
```

AST · строки 1416–1491

```
1421 Вызывает ModulesBeingCompiled.Empty(ModuleNames.Num())
1422 Вызывает Algo::Transform(ModuleNames, ModulesBeingCompiled, &FModuleToRecompile::ModuleName)
1423 Записывает в ModulesThatWereBeingRecompiled значение ModuleNames
1425 Объявляет — const TCHAR* BuildPlatformName = FPlatformMisc::GetUBTPlatform();
1426 Объявляет — const TCHAR* BuildConfigurationName = FModuleManager::GetUBTConfiguration();
1427 Объявляет — const TCHAR* BuildTargetName = FPlatformMisc::GetUBTTargetName();
1429 Записывает в RecompileModulesCallback значение MoveTemp(InRecompileModulesCallback)
1432 Объявляет — FString ModuleArg;
1433 Если (ModuleNames.Num())
1435   Вызывает Ar.Logf(TEXT("Candidate modules for hot reload:"))
1436   Перебор — for( const FModuleToRecompile& Module : ModuleNames )
1438     Объявляет — FString ModuleNameStr = Module.ModuleName.ToString();
1440     Если ( !Module.ModuleFileSuffix.IsEmpty() )
1442       Обновляет ModuleArg операцией += с FString::Printf( TEXT( " -ModuleWithSuffix=%s,%s" ), *ModuleNameStr, *Module.ModuleFileSuffix )
1444     Иначе
1446       Обновляет ModuleArg операцией += с FString::Printf( TEXT( " -Module=%s" ), *ModuleNameStr )
1448     Вызывает Ar.Logf( TEXT( "  %s" ), *ModuleNameStr )
1451     Вызывает UpdateModuleCompileData(Module.ModuleName)
1455 Объявляет — FString ExtraArg;
1457 Если (FPaths::IsProjectFilePathSet())
1459   Обновляет ExtraArg операцией += с FString::Printf(TEXT("-Project=\"%s\" "), *FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()))
1462 Если (!!(Flags & ERecompileModuleFlags::FailIfGeneratedCodeChanges))
1465   Обновляет ExtraArg операцией += с TEXT( "-FailIfGeneratedCodeChanges " )
1468 Объявляет — FString CmdLineParams = FString::Printf( TEXT( "%s %s %s %s %s%s -IgnoreJunk" ), *ModuleArg, BuildTargetName, BuildPlatformName, BuildConfigurationName, *ExtraArg, *InAdditionalCmdLineArgs );
1473 Объявляет — const bool bInvocationSuccessful = InvokeUnrealBuildToolForCompile(CmdLineParams, Ar);
1474 Если ( !bInvocationSuccessful )
1477   Вызывает ModulesBeingCompiled.Empty()
1479   Вызывает ModuleCompilerFinishedEvent.Broadcast(FString(), ECompilationResult::OtherCompilationError, false)
1483   Если (RecompileModulesCallback)
1485     Вызывает RecompileModulesCallback( TMap<FName, FString>(), false, ECompilationResult::OtherCompilationError )
1486     Записывает в RecompileModulesCallback значение nullptr
1490 Возвращает bInvocationSuccessful
```

<a id="sym-949233"></a>

## FHotReloadModule::InvokeUnrealBuildToolForCompile

Source/Developer/HotReload/Private/HotReload.cpp, строка 1494 · function

```
bool FHotReloadModule::InvokeUnrealBuildToolForCompile(const FString & InCmdLineParams,FOutputDevice & Ar)
```

AST · строки 1494–1530

```
1496 Ветка препроцессора — #if WITH_HOT_RELOAD
1499   Вызывает check(!IsCurrentlyCompiling())
1502   Объявляет — void* PipeRead = NULL;
1503   Объявляет — void* PipeWrite = NULL;
1505   Вызывает verify(FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
1506   Записывает в ModuleCompileReadPipeText значение TEXT("")
1508   Объявляет — FProcHandle ProcHandle = FDesktopPlatformModule::Get()->InvokeUnrealBuildToolAsync(InCmdLineParams, Ar, PipeRead, PipeWrite);
1512   Вызывает FPlatformProcess::ClosePipe(0, PipeWrite)
1514   Если (!ProcHandle.IsValid())
1517     Вызывает ModuleCompileProcessHandle.Reset()
1518     Записывает в ModuleCompileReadPipe значение NULL
1520   Иначе
1522     Записывает в ModuleCompileProcessHandle значение ProcHandle
1523     Записывает в ModuleCompileReadPipe значение PipeRead
1526   Возвращает ProcHandle.IsValid()
1527   Ветка препроцессора — #else
1528     Возвращает false
```

<a id="sym-949234"></a>

## FHotReloadModule::CheckForFinishedModuleDLLCompile

Source/Developer/HotReload/Private/HotReload.cpp, строка 1532 · function

```
void FHotReloadModule::CheckForFinishedModuleDLLCompile(EHotReloadFlags Flags,bool & bCompileStillInProgress,bool & bCompileSucceeded,FOutputDevice & Ar,bool bFireEvents)
```

AST · строки 1532–1695

```
1534 Ветка препроцессора — #if WITH_HOT_RELOAD
1535   Записывает в bCompileStillInProgress значение false
1536   Объявляет — ECompilationResult::Type CompilationResult = ECompilationResult::OtherCompilationError;
1539   Если ( !IsCurrentlyCompiling() )
1541     Вызывает Ar.Logf(TEXT("Error: CheckForFinishedModuleDLLCompile: There is no compilation in progress right now"))
1542     Завершает вызов без значения
1545   Записывает в bCompileStillInProgress значение true
1547   Объявляет — FText StatusUpdate;
1548   Если ( ModulesBeingCompiled.Num() > 0 )
1550     Объявляет — FFormatNamedArguments Args;
1551     Вызывает Args.Add( TEXT("CodeModuleName"), FText::FromName( ModulesBeingCompiled[0] ) )
1552     Записывает в StatusUpdate значение FText::Format( NSLOCTEXT("FModuleManager", "CompileSpecificModuleStatusMessage", "{CodeModuleName}: Compiling modules..."), Args )
1554   Иначе
1556     Записывает в StatusUpdate значение NSLOCTEXT("FModuleManager", "CompileStatusMessage", "Compiling modules...")
1559   Объявляет — FScopedSlowTask SlowTask(0, StatusUpdate, GIsSlowTask);
1560   Вызывает SlowTask.MakeDialog()
1563   Объявляет — int32 ReturnCode = -1;
1564   Цикл с условием — while (bCompileStillInProgress)
1568     Объявляет — int32 ProcReturnCode = -1;
1569     Если ( FPlatformProcess::GetProcReturnCode( ModuleCompileProcessHandle, &ProcReturnCode ) )
1571       Записывает в ReturnCode значение ProcReturnCode
1572       Записывает в bCompileStillInProgress значение false
1575     Если (bRequestCancelCompilation)
1577       Вызывает FPlatformProcess::TerminateProc(ModuleCompileProcessHandle)
1578       Записывает в bCompileStillInProgress значение bRequestCancelCompilation = false
1581     Если ( bCompileStillInProgress )
1583       Обновляет ModuleCompileReadPipeText операцией += с FPlatformProcess::ReadPipe(ModuleCompileReadPipe)
1585       Если (!(Flags & EHotReloadFlags::WaitForCompletion))
1588         Выходит из ближайшего цикла или switch — break;
1591       Вызывает SlowTask.EnterProgressFrame(0.0f)
1594       Вызывает FPlatformProcess::Sleep( 0.01f )
1598   Записывает в bRequestCancelCompilation значение false
1600   Если ( bCompileStillInProgress )
1602     Вызывает Ar.Logf(TEXT("Error: CheckForFinishedModuleDLLCompile: Compilation is still in progress"))
1603     Завершает вызов без значения
1607   Обновляет ModuleCompileReadPipeText операцией += с FPlatformProcess::ReadPipe(ModuleCompileReadPipe)
1610   Записывает в CompilationResult значение (ECompilationResult::Type)ReturnCode
1616   Объявляет — TMap<FName, FString> ChangedModules;
1617   Если (CompilationResult == ECompilationResult::Succeeded)
1619     Вызывает ChangedModules.Reserve(ModulesThatWereBeingRecompiled.Num())
1620     Перебор — for( FModuleToRecompile& CurModule : ModulesThatWereBeingRecompiled )
1622       Объявляет — bool bModuleChanged = !CurModule.NewModuleFilename.IsEmpty();
1625       Если (!bModuleChanged)
1627         Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
1630         Вызывает ModuleManager.ResetModulePathsCache()
1631         Вызывает ModuleManager.RefreshModuleFilenameFromManifest(CurModule.ModuleName)
1632         Записывает в CurModule.NewModuleFilename значение ModuleManager.GetModuleFilename(CurModule.ModuleName)
1635       Если (IFileManager::Get().FileSize(*CurModule.NewModuleFilename) <= 0)
1637         Переходит к следующей итерации — continue;
1641       Объявляет — FDateTime FileTimeStamp = IFileManager::Get().GetTimeStamp(*CurModule.NewModuleFilename);
1642       Если (FileTimeStamp == FDateTime::MinValue())
1644         Переходит к следующей итерации — continue;
1648       Объявляет — TSharedRef<FModuleCompilationData>* CompileDataPtr = ModuleCompileData.Find(CurModule.ModuleName);
1649       Если (CompileDataPtr && (*CompileDataPtr)->FileTimeStamp == FileTimeStamp)
1651         Переходит к следующей итерации — continue;
1655       Вызывает OnModuleCompileSucceeded(CurModule.ModuleName, CurModule.NewModuleFilename)
1657       Если (bModuleChanged)
1660         Вызывает ChangedModules.Emplace(CurModule.ModuleName, MoveTemp(CurModule.NewModuleFilename))
1664   Вызывает ModulesThatWereBeingRecompiled.Empty()
1667   Вызывает FPlatformProcess::CloseProc(ModuleCompileProcessHandle)
1668   Вызывает ModuleCompileProcessHandle.Reset()
1670   Вызывает FPlatformProcess::ClosePipe(ModuleCompileReadPipe, 0)
1672   Вызывает Ar.Log(*ModuleCompileReadPipeText)
1673   Объявляет — const FString FinalOutput = ModuleCompileReadPipeText;
1674   Записывает в ModuleCompileReadPipe значение NULL
1675   Записывает в ModuleCompileReadPipeText значение TEXT("")
1678   Вызывает ModulesBeingCompiled.Empty()
1680   Записывает в bCompileSucceeded значение !ECompilationResult::Failed(CompilationResult)
1682   Если ( bFireEvents )
1684     Объявляет — const bool bShowLogOnSuccess = false;
1685     Вызывает ModuleCompilerFinishedEvent.Broadcast(FinalOutput, CompilationResult, !bCompileSucceeded || bShowLogOnSuccess)
1688     Если (RecompileModulesCallback)
1690       Вызывает RecompileModulesCallback( ChangedModules, true, CompilationResult )
1691       Записывает в RecompileModulesCallback значение nullptr
```

<a id="sym-949235"></a>

## FHotReloadModule::UpdateModuleCompileData

Source/Developer/HotReload/Private/HotReload.cpp, строка 1697 · function

```
void FHotReloadModule::UpdateModuleCompileData(FName ModuleName)
```

AST · строки 1697–1749

```
1700 Объявляет — TSharedRef<FModuleCompilationData>* CompileDataPtr = ModuleCompileData.Find(ModuleName);
1701 Если (CompileDataPtr == nullptr)
1703   Записывает в CompileDataPtr значение &ModuleCompileData.Add(ModuleName, TSharedRef<FModuleCompilationData>(new FModuleCompilationData()))
1707 Объявляет — FModuleCompilationData& CompileData = CompileDataPtr->Get();
1708 Записывает в CompileData.bHasFileTimeStamp значение false
1709 Записывает в CompileData.FileTimeStamp значение FDateTime(0)
1710 Записывает в CompileData.CompileMethod значение EModuleCompileMethod::Unknown
1712 Ветка препроцессора — #if WITH_HOT_RELOAD
1713   Вызывает ReadModuleCompilationInfoFromConfig(ModuleName, CompileData)
1715   Объявляет — FDateTime FileTimeStamp;
1716   Объявляет — bool bGotFileTimeStamp = GetModuleFileTimeStamp(ModuleName, FileTimeStamp);
1718   Если (!bGotFileTimeStamp)
1721     Записывает в CompileData.bHasFileTimeStamp значение false
1722     Записывает в CompileData.FileTimeStamp значение FDateTime(0)
1723     Записывает в CompileData.CompileMethod значение EModuleCompileMethod::Unknown
1724     Вызывает WriteModuleCompilationInfoToConfig(ModuleName, CompileData)
1726   Иначе
1728     Если (CompileData.bHasFileTimeStamp)
1730       Если (FileTimeStamp > CompileData.FileTimeStamp + HotReloadDefs::TimeStampEpsilon)
1734         Записывает в CompileData.FileTimeStamp значение FileTimeStamp
1735         Записывает в CompileData.CompileMethod значение EModuleCompileMethod::External
1736         Вызывает WriteModuleCompilationInfoToConfig(ModuleName, CompileData)
1739     Иначе
1743       Записывает в CompileData.bHasFileTimeStamp значение true
1744       Записывает в CompileData.FileTimeStamp значение FileTimeStamp
1745       Вызывает WriteModuleCompilationInfoToConfig(ModuleName, CompileData)
```

<a id="sym-949236"></a>

## FHotReloadModule::ReadModuleCompilationInfoFromConfig

Source/Developer/HotReload/Private/HotReload.cpp, строка 1751 · function

```
void FHotReloadModule::ReadModuleCompilationInfoFromConfig(FName ModuleName,FModuleCompilationData & CompileData)
```

AST · строки 1751–1776

```
1753 Объявляет — FString DateTimeString;
1754 Если (GConfig->GetString(HotReloadDefs::CompilationInfoConfigSection, *FString::Printf(TEXT("%s.TimeStamp"), *ModuleName.ToString()), DateTimeString, GEditorPerProjectIni))
1756   Объявляет — FDateTime TimeStamp;
1757   Если (!DateTimeString.IsEmpty() && FDateTime::Parse(DateTimeString, TimeStamp))
1759     Записывает в CompileData.bHasFileTimeStamp значение true
1760     Записывает в CompileData.FileTimeStamp значение TimeStamp
1762     Объявляет — FString CompileMethodString;
1763     Если (GConfig->GetString(HotReloadDefs::CompilationInfoConfigSection, *FString::Printf(TEXT("%s.LastCompileMethod"), *ModuleName.ToString()), CompileMethodString, GEditorPerProjectIni))
1765       Если (FCString::Stricmp(*CompileMethodString, HotReloadDefs::CompileMethodRuntime) == 0)
1767         Записывает в CompileData.CompileMethod значение EModuleCompileMethod::Runtime
1769       Иначе
1769         Если (FCString::Stricmp(*CompileMethodString, HotReloadDefs::CompileMethodExternal) == 0)
1771           Записывает в CompileData.CompileMethod значение EModuleCompileMethod::External
```

<a id="sym-949237"></a>

## FHotReloadModule::WriteModuleCompilationInfoToConfig

Source/Developer/HotReload/Private/HotReload.cpp, строка 1778 · function

```
void FHotReloadModule::WriteModuleCompilationInfoToConfig(FName ModuleName,const FModuleCompilationData & CompileData)
```

AST · строки 1778–1799

```
1780 Объявляет — FString DateTimeString;
1781 Если (CompileData.bHasFileTimeStamp)
1783   Записывает в DateTimeString значение CompileData.FileTimeStamp.ToString()
1786 Вызывает GConfig->SetString(HotReloadDefs::CompilationInfoConfigSection, *FString::Printf(TEXT("%s.TimeStamp"), *ModuleName.ToString()), *DateTimeString, GEditorPerProjectIni)
1788 Объявляет — const TCHAR* CompileMethodString = HotReloadDefs::CompileMethodUnknown;
1789 Если (CompileData.CompileMethod == EModuleCompileMethod::Runtime)
1791   Записывает в CompileMethodString значение HotReloadDefs::CompileMethodRuntime
1793 Иначе
1793   Если (CompileData.CompileMethod == EModuleCompileMethod::External)
1795     Записывает в CompileMethodString значение HotReloadDefs::CompileMethodExternal
1798 Вызывает GConfig->SetString(HotReloadDefs::CompilationInfoConfigSection, *FString::Printf(TEXT("%s.LastCompileMethod"), *ModuleName.ToString()), CompileMethodString, GEditorPerProjectIni)
```

<a id="sym-949238"></a>

## FHotReloadModule::GetModuleFileTimeStamp

Source/Developer/HotReload/Private/HotReload.cpp, строка 1801 · function

```
bool FHotReloadModule::GetModuleFileTimeStamp(FName ModuleName,FDateTime & OutFileTimeStamp) const
```

AST · строки 1801–1812

```
1803 Ветка препроцессора — #if !IS_MONOLITHIC
1804   Объявляет — FString Filename = FModuleManager::Get().GetModuleFilename(ModuleName);
1805   Если (IFileManager::Get().FileSize(*Filename) > 0)
1807     Записывает в OutFileTimeStamp значение FDateTime(IFileManager::Get().GetTimeStamp(*Filename))
1808     Возвращает true
1811 Возвращает false
```

<a id="sym-949239"></a>

## FHotReloadModule::IsAnyGameModuleLoaded

Source/Developer/HotReload/Private/HotReload.cpp, строка 1814 · function

```
bool FHotReloadModule::IsAnyGameModuleLoaded()
```

AST · строки 1814–1836

```
1816 Если (bIsAnyGameModuleLoaded == EThreeStateBool::Unknown)
1818   Объявляет — bool bGameModuleFound = false;
1820   Объявляет — TArray< FModuleStatus > ModuleStatuses;
1821   Вызывает FModuleManager::Get().QueryModules(ModuleStatuses)
1823   Перебор — for (const FModuleStatus& ModuleStatus : ModuleStatuses)
1826     Если (ModuleStatus.bIsLoaded && ModuleStatus.bIsGameModule)
1829       Записывает в bGameModuleFound значение true
1830       Выходит из ближайшего цикла или switch — break;
1833   Записывает в bIsAnyGameModuleLoaded значение EThreeStateBool::FromBool(bGameModuleFound)
1835 Возвращает EThreeStateBool::ToBool(bIsAnyGameModuleLoaded)
```

<a id="sym-949240"></a>

## FHotReloadModule::ContainsOnlyGameModules

Source/Developer/HotReload/Private/HotReload.cpp, строка 1838 · function

```
bool FHotReloadModule::ContainsOnlyGameModules(const TArray<FModuleToRecompile> & ModulesToCompile) const
```

AST · строки 1838–1850

```
1840 Объявляет — FString AbsoluteProjectDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
1841 Перебор — for (const FModuleToRecompile& ModuleToCompile : ModulesToCompile)
1843   Объявляет — FString FullModulePath = FPaths::ConvertRelativePathToFull(ModuleToCompile.NewModuleFilename);
1844   Если (!FullModulePath.StartsWith(AbsoluteProjectDir))
1846     Возвращает false
1849 Возвращает true
```

<a id="sym-949241"></a>

## FHotReloadModule::ModulesChangedCallback

Source/Developer/HotReload/Private/HotReload.cpp, строка 1852 · function

```
void FHotReloadModule::ModulesChangedCallback(FName ModuleName,EModuleChangeReason ReasonForChange)
```

AST · строки 1852–1863

```
1855 Записывает в bIsAnyGameModuleLoaded значение EThreeStateBool::Unknown
1858 Если (!bDirectoryWatcherInitialized)
1860   Вызывает RefreshHotReloadWatcher()
1861   Записывает в bDirectoryWatcherInitialized значение true
```

<a id="sym-949242"></a>

## FHotReloadModule::PluginMountedCallback

Source/Developer/HotReload/Private/HotReload.cpp, строка 1865 · function

```
void FHotReloadModule::PluginMountedCallback(IPlugin & Plugin)
```

AST · строки 1865–1877

```
1867 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::Get().LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
1869 Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
1870 Если (DirectoryWatcher)
1872   Если (Plugin.GetLoadedFrom() == EPluginLoadedFrom::Project && Plugin.GetDescriptor().Modules.Num() > 0)
1874     Вызывает AddHotReloadDirectory(DirectoryWatcher, Plugin.GetBaseDir())
```

<a id="sym-949243"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/HotReload/Private/HotReloadLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHotReload,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-949244"></a>

## IHotReloadModule::Get

Source/Developer/HotReload/Public/IHotReload.h, строка 24 · function

```
IHotReloadModule & IHotReloadModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IHotReloadModule>("HotReload")
```

<a id="sym-949245"></a>

## IHotReloadModule::IsAvailable

Source/Developer/HotReload/Public/IHotReload.h, строка 34 · function

```
bool IHotReloadModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("HotReload")
```

<a id="sym-949246"></a>

## RequiresBuild

Source/Developer/IOS/IOSPlatformEditor/Private/IOSCustomIconProjectBuildMutatorFeature.cpp, строка 13 · function

```
bool RequiresBuild()
```

AST · строки 13–47

```
16 Объявляет — FString IconDir = FPaths::Combine(FPaths::ProjectDir(), TEXT("Build/IOS/Resources/Graphics"));
17 Операция — struct FDirectoryVisitor : public IPlatformFile::FDirectoryVisitor { TArray<FString>& FileNames; FDirectoryVisitor(TArray<FString>& InFileNames) : FileNames(InFileNames) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { FString FileName(FilenameOrDirectory); if (FileName.EndsWith(TEXT(".png")) && FileName.Contains(TEXT("Icon"))) { FileNames.Add(FileName); } return true; } }
38 Объявляет — TArray<FString> FileNames;
39 Объявляет — FDirectoryVisitor Visitor(FileNames);
40 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectory(*IconDir, Visitor)
42 Если (FileNames.Num() > 0)
44   Возвращает true
46 Возвращает false
```

<a id="sym-949247"></a>

## RequiresBuild::FDirectoryVisitor::FDirectoryVisitor

Source/Developer/IOS/IOSPlatformEditor/Private/IOSCustomIconProjectBuildMutatorFeature.cpp, строка 21 · function

```
RequiresBuild::FDirectoryVisitor::FDirectoryVisitor(TArray<FString> & InFileNames)
```

AST · строки 21–24

```
22 Инициализирует — : FileNames(InFileNames)
23 Пустое тело функции.
```

<a id="sym-949248"></a>

## RequiresBuild::FDirectoryVisitor::Visit

Source/Developer/IOS/IOSPlatformEditor/Private/IOSCustomIconProjectBuildMutatorFeature.cpp, строка 26 · function

```
bool RequiresBuild::FDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 26–34

```
28 Объявляет — FString FileName(FilenameOrDirectory);
29 Если (FileName.EndsWith(TEXT(".png")) && FileName.Contains(TEXT("Icon")))
31   Вызывает FileNames.Add(FileName)
33 Возвращает true
```

<a id="sym-949249"></a>

## FIOSCustomIconProjectBuildMutatorFeature::RequiresProjectBuild

Source/Developer/IOS/IOSPlatformEditor/Private/IOSCustomIconProjectBuildMutatorFeature.cpp, строка 49 · function

```
bool FIOSCustomIconProjectBuildMutatorFeature::RequiresProjectBuild(const FName & InPlatformInfoName,FText & OutReason) const
```

AST · строки 49–73

```
51 Ветка препроцессора — #if UE_WITH_TURNKEY_SUPPORT
52   Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatInfo = PlatformInfo::FindPlatformInfo(InPlatformInfoName);
53   Вызывает check(PlatInfo)
55   Если (ITurnkeySupportModule::Get().GetSdkInfo(PlatInfo->IniPlatformName).Status == ETurnkeyPlatformSdkStatus::Valid)
57     Объявляет — const ITargetPlatform* const Platform = GetTargetPlatformManager()->FindTargetPlatform(PlatInfo->Name.ToString());
58     Если (Platform)
60       Если (InPlatformInfoName.ToString() == TEXT("IOS"))
62         Объявляет — bool bResult = RequiresBuild();
63         Если (bResult)
65           Записывает в OutReason значение NSLOCTEXT("IOSPlatformEditor", "RequiresBuildDueToCustomIcon", "custom icon for IOS")
67         Возвращает bResult
72 Возвращает false
```

<a id="sym-949250"></a>

## FIOSCustomIconProjectBuildMutatorFeature::RequiresProjectBuild

Source/Developer/IOS/IOSPlatformEditor/Private/IOSCustomIconProjectBuildMutatorFeature.h, строка 10 · prototype

```
bool FIOSCustomIconProjectBuildMutatorFeature::RequiresProjectBuild(const FName & InPlatformInfoName,FText & OutReason) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949249)

<a id="sym-949251"></a>

## FIOSPlatformEditorModule::StartupModule

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.cpp, строка 22 · function

```
void FIOSPlatformEditorModule::StartupModule()
```

AST · строки 22–71

```
25 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
26 Вызывает PropertyModule.RegisterCustomClassLayout( "IOSRuntimeSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FIOSTargetSettingsCustomization::MakeInstance) )
31 Объявляет — FOnUpdateMaterialShaderQuality UpdateMaterials = FOnUpdateMaterialShaderQuality::CreateLambda([]() { FGlobalComponentRecreateRenderStateContext Recreate; FlushRenderingCommands(); UMaterial::AllMaterialsCacheResourceShadersForRendering(); UMaterialInstance::AllMaterialsCacheResourceShadersForRendering(); });
39 Вызывает PropertyModule.RegisterCustomClassLayout( UShaderPlatformQualitySettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialShaderQualitySettingsCustomization::MakeInstance, UpdateMaterials) )
44 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
47 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
49 Если (SettingsModule != nullptr)
51   Объявляет — TSharedPtr<ISettingsSection> SelectedSection = SettingsModule->RegisterSettings("Project", "Platforms", "iOS", LOCTEXT("RuntimeSettingsName", "iOS"), LOCTEXT("RuntimeSettingsDescription", "Settings and resources for the iOS platform"), GetMutableDefault<UIOSRuntimeSettings>() );
57   Вызывает SelectedSection->OnSelect().BindRaw(this, &FIOSPlatformEditorModule::HandleSelectIOSSection)
60   Объявляет — static FName NAME_SF_METAL_ES3_1_IOS(TEXT("SF_METAL_ES3_1_IOS"));
61   Объявляет — UShaderPlatformQualitySettings* IOSMaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(NAME_SF_METAL_ES3_1_IOS);
62   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "iOSMetalQuality", LOCTEXT("IOSMetalQualitySettingsName", "iOS Material Quality"), LOCTEXT("IOSMetalQualitySettingsDescription", "Settings for iOS material quality"), IOSMaterialQualitySettings )
70 Вызывает IModularFeatures::Get().RegisterModularFeature(PROJECT_BUILD_MUTATOR_FEATURE, &ProjectBuildMutator)
```

<a id="sym-949252"></a>

## FIOSPlatformEditorModule::StartupModule::__anon3eff97120102

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.cpp, строка 32 · function

```
FIOSPlatformEditorModule::StartupModule::__anon3eff97120102()
```

Лямбда AST · строки 32–37

```
31 Захват лямбды — []
33 Объявляет — FGlobalComponentRecreateRenderStateContext Recreate;
34 Вызывает FlushRenderingCommands()
35 Вызывает UMaterial::AllMaterialsCacheResourceShadersForRendering()
36 Вызывает UMaterialInstance::AllMaterialsCacheResourceShadersForRendering()
```

<a id="sym-949253"></a>

## FIOSPlatformEditorModule::ShutdownModule

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.cpp, строка 73 · function

```
void FIOSPlatformEditorModule::ShutdownModule()
```

AST · строки 73–84

```
75 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
77 Если (SettingsModule != nullptr)
79   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "iOS")
80   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "iOSMetalQuality")
83 Вызывает IModularFeatures::Get().UnregisterModularFeature(PROJECT_BUILD_MUTATOR_FEATURE, &ProjectBuildMutator)
```

<a id="sym-949254"></a>

## FIOSPlatformEditorModule::HandleSelectIOSSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.cpp, строка 86 · function

```
void FIOSPlatformEditorModule::HandleSelectIOSSection()
```

Передаёт управление FIOSPlatformEditorModule::OnSelect.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает FIOSPlatformEditorModule::OnSelect.Broadcast()
```

<a id="sym-949255"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.cpp, строка 91 · prototype

```
IMPLEMENT_MODULE(FIOSPlatformEditorModule,IOSPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949256"></a>

## FIOSPlatformEditorModule::StartupModule

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.h, строка 17 · prototype

```
void FIOSPlatformEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0950.md#sym-949251)

<a id="sym-949257"></a>

## FIOSPlatformEditorModule::ShutdownModule

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.h, строка 18 · prototype

```
void FIOSPlatformEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0950.md#sym-949253)

<a id="sym-949258"></a>

## FIOSPlatformEditorModule::HandleSelectIOSSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSPlatformEditorModule.h, строка 20 · prototype

```
void FIOSPlatformEditorModule::HandleSelectIOSSection()
```

[Разбор связанной реализации](symbols-0950.md#sym-949254)

<a id="sym-949259"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIOSTargetSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-949260"></a>

## FIOSTargetSettingsCustomization::MakeInstance

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 60 · function

```
TSharedRef<IDetailCustomization> FIOSTargetSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FIOSTargetSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает MakeShareable(new FIOSTargetSettingsCustomization)
```

<a id="sym-949261"></a>

## FIOSTargetSettingsCustomization::FIOSTargetSettingsCustomization

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 65 · function

```
FIOSTargetSettingsCustomization::FIOSTargetSettingsCustomization()
```

AST · строки 65–132

```
66 Инициализирует — : EngineInfoPath(FString::Printf(TEXT("%sBuild/IOS/UnrealGame-Info.plist"), *FPaths::EngineDir())) , GameInfoPath(FString::Printf(TEXT("%sBuild/IOS/Info.plist"), *FPaths::ProjectDir())) , EngineGraphicsPath(FString::Printf(TEXT("%sBuild/IOS/Resources/Graphics"), *FPaths::EngineDir())) , GameGraphicsPath(FString::Printf(TEXT("%sBuild/IOS/Resources/Graphics"), *FPaths::ProjectDir())) , TVOSEngineGraphicsPath(FString::Printf(TEXT("%sBuild/TVOS/Resources/Graphics"), *FPaths::EngineDir())) , TVOSGameGraphicsPath(FString::Printf(TEXT("%sBuild/TVOS/Resources/Graphics"), *FPaths::ProjectDir()))
77 Операция — new (IconNames)FPlatformIconInfo(TEXT("Icon1024.png"), LOCTEXT("AppIcon_Marketing", "Marketing Icon (1024x1024)\n\nOther iOS icons sizes can be generated from the Marketing Icon."), FText::GetEmpty(), 1024, 1024, FPlatformIconInfo::Required)
79 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon60@2x.png"), LOCTEXT("Default_iPhone_AppIcon", "Default iPhone Icon (120x120)"), FText::GetEmpty(), 120, 120, FPlatformIconInfo::Required)
80 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon76@2x.png"), LOCTEXT("Default_iPad_AppIcon", "Default iPad App Icon (152x152)"), FText::GetEmpty(), 152, 152, FPlatformIconInfo::Required)
85 Операция — new (IconNames)FPlatformIconInfo(TEXT("Icon83.5@2x.png"), LOCTEXT("iPad_Pro_Retina_App_Icon", "iPad Pro Retina App Icon (167x167)"), FText::GetEmpty(), 167, 167, FPlatformIconInfo::Required)
88 Операция — new (IconNames)FPlatformIconInfo(TEXT("Icon60@3x.png"), LOCTEXT("3x_iPhone_App_Icon", "3x iPhone App Icon (180x180)"), FText::GetEmpty(), 180, 180, FPlatformIconInfo::Optional)
90 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon40@3x.png"), LOCTEXT("3x_iPhone_Spotlight_Icon", "3x iPhone Spotlight Icon (120x120)"), FText::GetEmpty(), 120, 120, FPlatformIconInfo::Optional)
91 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon40@2x.png"), LOCTEXT("Default_Spotlight_Icon", "Default Spotlight Icon (80x80)"), FText::GetEmpty(), 80, 80, FPlatformIconInfo::Optional)
93 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon29@3x.png"), LOCTEXT("3x_iPhone_Settings_Icon", "3x iPhone Settings Icon (87x87)"), FText::GetEmpty(), 87, 87, FPlatformIconInfo::Optional)
94 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon29@2x.png"), LOCTEXT("Default_Settings_Icon", "Default Settings Icon (58x58)"), FText::GetEmpty(), 58, 58, FPlatformIconInfo::Optional)
96 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon20@3x.png"), LOCTEXT("3x_iPhone_Notification_Icon", "3x iPhone Notification Icon (60x60)"), FText::GetEmpty(), 60, 60, FPlatformIconInfo::Optional)
97 Операция — new (IconNames) FPlatformIconInfo(TEXT("Icon20@2x.png"), LOCTEXT("Default_Notification_Icon", "Default Notification Icon (40x40)"), FText::GetEmpty(), 40, 40, FPlatformIconInfo::Optional)
100 Операция — new (LaunchImageNames)FPlatformIconInfo(TEXT("LaunchScreenIOS.png"), LOCTEXT("LaunchImageIOS", "Launch Screen Image"), LOCTEXT("LaunchImageIOSDesc", "This image is used for the Launch Screen when custom launch screen storyboards are not in use. The image is used in both portait and landscape modes and will be uniformly scaled to occupy the full width or height as necessary for of all devices, so if your app supports both a square image is recommended. The png file supplied must not have an alpha channel."), -1, -1, FPlatformIconInfo::Required)
105 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("TopShelfWide-2320x720@2x.png"), LOCTEXT("2x_TVOS_Top_Shelf_Wide", "2x Top Shelf Wide (4640x1440)\n\nOther tvOS Topshelf Image sizes can be generated from it."), FText::GetEmpty(), 4640, 1440, FPlatformIconInfo::Required)
108 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("TopShelfWide-2320x720.png"), LOCTEXT("TVOS_Top_Shelf_Wide", "Top Shelf Wide (2320x720)"), FText::GetEmpty(), 2320, 720, FPlatformIconInfo::Optional)
111 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Large_Front.png"), LOCTEXT("TVOS_Icon_Large_Front", "Icon Large Front (1280x768)\n\nOther tvOS icons sizes can be generated from it."), FText::GetEmpty(), 1280, 768, FPlatformIconInfo::Required)
114 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Large_Middle.png"), LOCTEXT("TVOS_Icon_Large_Middle", "Icon Large Middle (1280x768)"), FText::GetEmpty(), 1280, 768, FPlatformIconInfo::Required)
115 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Large_Back.png"), LOCTEXT("TVOS_Icon_Large_Back", "Icon Large Back (1280x768)"), FText::GetEmpty(), 1280, 768, FPlatformIconInfo::Required)
117 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Medium_Front.png"), LOCTEXT("TVOS_Icon_Medium_Front", "Icon Medium Front (800x480)"), FText::GetEmpty(), 800, 480, FPlatformIconInfo::Required)
118 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Medium_Middle.png"), LOCTEXT("TVOS_Icon_Medium_Middle", "Icon Medium Middle (800x480)"), FText::GetEmpty(), 800, 480, FPlatformIconInfo::Required)
119 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Medium_Back.png"), LOCTEXT("TVOS_Icon_Medium_Back", "Icon Medium Back (800x480)"), FText::GetEmpty(), 800, 480, FPlatformIconInfo::Required)
121 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Small_Front.png"), LOCTEXT("TVOS_Icon_Small_Front", "Icon Small Front (400x240)"), FText::GetEmpty(), 400, 240, FPlatformIconInfo::Optional)
122 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Small_Middle.png"), LOCTEXT("TVOS_Icon_Small_Middle", "Icon Small Middle (400x240)"), FText::GetEmpty(), 400, 240, FPlatformIconInfo::Optional)
123 Операция — new (TvOSImageNames)FPlatformIconInfo(TEXT("Icon_Small_Back.png"), LOCTEXT("TVOS_Icon_Small_Back", "Icon Small Back (400x240)"), FText::GetEmpty(), 400, 240, FPlatformIconInfo::Optional)
125 Записывает в bShowAllProvisions значение false
126 Записывает в bShowAllCertificates значение false
127 Записывает в ProvisionList значение MakeShareable(new TArray<ProvisionPtr>())
128 Записывает в CertificateList значение MakeShareable(new TArray<CertificatePtr>())
130 Вызывает FIOSPlatformEditorModule::OnSelect.AddRaw(this, &FIOSTargetSettingsCustomization::OnSelect)
```

<a id="sym-949262"></a>

## FIOSTargetSettingsCustomization::~FIOSTargetSettingsCustomization

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 134 · function

```
FIOSTargetSettingsCustomization::~FIOSTargetSettingsCustomization()
```

AST · строки 134–143

```
136 Если (IPPProcess.IsValid())
138   Записывает в IPPProcess значение NULL
139   Вызывает FTSTicker::RemoveTicker(TickerHandle)
142 Вызывает FIOSPlatformEditorModule::OnSelect.RemoveAll(this)
```

<a id="sym-949263"></a>

## FIOSTargetSettingsCustomization::CustomizeDetails

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 145 · function

```
void FIOSTargetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 145–160

```
147 Записывает в SavedLayoutBuilder значение &DetailLayout
149 Вызывает BuildPListSection(DetailLayout)
151 Вызывает BuildIconSection(DetailLayout)
153 Вызывает BuildRemoteBuildingSection(DetailLayout)
155 Вызывает BuildSecondaryRemoteMacBuildingSection(DetailLayout)
157 Вызывает AudioPluginWidgetManager.BuildAudioCategory(DetailLayout, FString(TEXT("IOS")))
159 Вызывает UE::ShaderPlatformConfigEditor::AddShaderPlatformConfigsFromSettingsModule(DetailLayout, "IOSTargetPlatformSettings")
```

<a id="sym-949264"></a>

## FIOSTargetSettingsCustomization::OnSelect

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 162 · function

```
void FIOSTargetSettingsCustomization::OnSelect()
```

Передаёт управление FindRequiredFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает FindRequiredFiles()
```

<a id="sym-949265"></a>

## OnOutput

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 168 · function

```
void OnOutput(FString Message)
```

AST · строки 168–173

```
170 Обновляет OutputMessage операцией += с Message
171 Обновляет OutputMessage операцией += с "\n"
172 Вызывает UE_LOGF(LogTemp, Log, "%ls", *Message)
```

<a id="sym-949266"></a>

## FIOSTargetSettingsCustomization::UpdateStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 175 · function

```
void FIOSTargetSettingsCustomization::UpdateStatus()
```

AST · строки 175–304

```
177 Если (OutputMessage.Len() > 0)
179   Вызывает CertificateList->Reset()
180   Вызывает ProvisionList->Reset()
183   Объявляет — TArray<FString> LogLines;
184   Вызывает OutputMessage.ParseIntoArray(LogLines, TEXT("\n"), true)
187   Объявляет — bool bCerts = false;
188   Записывает в bManuallySelected значение false
189   Цикл — for (int Index = 0; Index < LogLines.Num(); Index++)
191     Объявляет — FString& Line = LogLines[Index];
192     Объявляет — TArray<FString> Fields;
193     Вызывает Line.ParseIntoArray(Fields, TEXT(","), true)
194     Если (Line.Contains(TEXT("CERTIFICATE-"), ESearchCase::CaseSensitive))
196       Объявляет — CertificatePtr Cert = MakeShareable<FCertificate>(new FCertificate());
197       Цикл — for (int FieldIndex = 0; FieldIndex < Fields.Num(); ++FieldIndex)
199         Объявляет — FString Key, Value;
200         Вызывает Fields[FieldIndex].Split(TEXT(":"), &Key, &Value)
201         Если (Key.Contains("Name"))
203           Записывает в Cert->Name значение Value
205         Иначе
205           Если (Key.Contains(TEXT("Validity")))
207             Записывает в Cert->Status значение Value
209           Иначе
209             Если (Key.Contains(TEXT("EndDate")))
211               Объявляет — FString Date, Time;
212               Вызывает Value.Split(TEXT("T"), &Date, &Time)
213               Записывает в Cert->Expires значение Date
216       Объявляет — CertificatePtr PrevCert = NULL;
217       Цикл — for (int CIndex = 0; CIndex < CertificateList->Num() && !PrevCert.IsValid(); ++CIndex)
219         Если ((*CertificateList)[CIndex]->Name == Cert->Name)
221           Записывает в PrevCert значение (*CertificateList)[CIndex]
222           Выходит из ближайшего цикла или switch — break;
227       Объявляет — FString OutString;
228       Вызывает SignCertificateProperty->GetValueAsFormattedString(OutString)
229       Записывает в Cert->bManuallySelected значение (OutString == Cert->Name)
230       Обновляет bManuallySelected операцией |= с Cert->bManuallySelected
231       Если (!PrevCert.IsValid())
233         Вызывает CertificateList->Add(Cert)
235       Иначе
237         Объявляет — FDateTime time1, time2;
238         Вызывает FDateTime::ParseIso8601(*(PrevCert->Expires), time1)
239         Вызывает FDateTime::ParseIso8601(*(Cert->Expires), time2)
240         Если (time2 > time1)
242           Записывает в PrevCert->Expires значение Cert->Expires
243           Записывает в PrevCert->Status значение Cert->Status
245         Записывает в Cert значение NULL
248     Иначе
248       Если (Line.Contains(TEXT("PROVISION-"), ESearchCase::CaseSensitive))
250         Объявляет — ProvisionPtr Prov = MakeShareable<FProvision>(new FProvision());
251         Цикл — for (int FieldIndex = 0; FieldIndex < Fields.Num(); ++FieldIndex)
253           Объявляет — FString Key, Value;
254           Вызывает Fields[FieldIndex].Split(TEXT(":"), &Key, &Value)
255           Если (Key.Contains("File"))
257             Записывает в Prov->FileName значение Value
259           Иначе
259             Если (Key.Contains("Name"))
261               Записывает в Prov->Name значение Value
263             Иначе
263               Если (Key.Contains(TEXT("Validity")))
265                 Записывает в Prov->Status значение Value
267               Иначе
267                 Если (Key.Contains(TEXT("Type")))
269                   Записывает в Prov->bDistribution значение Value.Contains(TEXT("DISTRIBUTION"))
274         Объявляет — FString OutString;
275         Вызывает MobileProvisionProperty->GetValueAsFormattedString(OutString)
276         Записывает в Prov->bManuallySelected значение (OutString == Prov->FileName)
277         Обновляет bManuallySelected операцией |= с Prov->bManuallySelected
278         Вызывает ProvisionList->Add(Prov)
280       Иначе
280         Если (Line.Contains(TEXT("MATCHED-"), ESearchCase::CaseSensitive))
282           Цикл — for (int FieldIndex = 0; FieldIndex < Fields.Num(); ++FieldIndex)
284             Объявляет — FString Key, Value;
285             Вызывает Fields[FieldIndex].Split(TEXT(":"), &Key, &Value)
286             Если (Key.Contains("File"))
288               Записывает в SelectedFile значение Value
290             Иначе
290               Если (Key.Contains("Provision"))
292                 Записывает в SelectedProvision значение Value
294               Иначе
294                 Если (Key.Contains(TEXT("Cert")))
296                   Записывает в SelectedCert значение Value
302   Вызывает FilterLists()
```

<a id="sym-949267"></a>

## FIOSTargetSettingsCustomization::UpdateSSHStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 306 · function

```
void FIOSTargetSettingsCustomization::UpdateSSHStatus()
```

AST · строки 306–311

```
309 Объявляет — const UIOSRuntimeSettings* Settings = GetDefault<UIOSRuntimeSettings>();
310 Вызывает const_cast<UIOSRuntimeSettings*>(Settings)->PostInitProperties()
```

<a id="sym-949268"></a>

## FIOSTargetSettingsCustomization::BuildPListSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 313 · function

```
void FIOSTargetSettingsCustomization::BuildPListSection(IDetailLayoutBuilder & DetailLayout)
```

AST с фрагментами · строки 313–912

```
316 Объявляет — IDetailCategoryBuilder& ProvisionCategory = DetailLayout.EditCategory(TEXT("Mobile Provision"));
317 Объявляет — IDetailCategoryBuilder& AppManifestCategory = DetailLayout.EditCategory(TEXT("Info.plist"));
318 Объявляет — IDetailCategoryBuilder& BundleCategory = DetailLayout.EditCategory(TEXT("BundleInformation"));
319 Объявляет — IDetailCategoryBuilder& OrientationCategory = DetailLayout.EditCategory(TEXT("Orientation"));
320 Объявляет — IDetailCategoryBuilder& FileSystemCategory = DetailLayout.EditCategory(TEXT("FileSystem"));
321 Объявляет — IDetailCategoryBuilder& RenderCategory = DetailLayout.EditCategory(TEXT("Rendering"));
322 Объявляет — IDetailCategoryBuilder& BuildCategory = DetailLayout.EditCategory(TEXT("Build"));
323 Объявляет — IDetailCategoryBuilder& OnlineCategory = DetailLayout.EditCategory(TEXT("Online"));
324 Записывает в MobileProvisionProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, MobileProvision))
325 Вызывает BuildCategory.AddProperty(MobileProvisionProperty) .Visibility(EVisibility::Hidden)
327 Записывает в SignCertificateProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SigningCertificate))
328 Вызывает BuildCategory.AddProperty(SignCertificateProperty) .Visibility(EVisibility::Hidden)
330 Записывает в AutomaticSigningProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bAutomaticSigning))
332 Фрагмент с неоднозначным синтаксисом — BuildCategory.AddProperty(AutomaticSigningProperty) #if
333 Вызывает PLATFORM_MAC .Visibility(EVisibility::Visible)
335 Операция — #else
336 Фрагмент с неоднозначным синтаксисом — .
336 Вызывает Visibility(EVisibility::Hidden)
337 Операция — #endif // PLATFORM_MAC
339 Объявляет — TSharedRef<IPropertyHandle> IOSTeamIDHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, IOSTeamID));
340 Вызывает BuildCategory.AddProperty(IOSTeamIDHandle) .Visibility(EVisibility::Hidden)
342 Вызывает BuildCategory.AddCustomRow(LOCTEXT("IOSTeamID", "IOSTeamID"), false) .EditCondition(!UXcodeProjectSettings::ShouldDisableIOSSettings(), nullptr)
344 Ветка препроцессора — #if !PLATFORM_MAC
345   Фрагмент с неоднозначным синтаксисом — .Visibility(EVisibility::Hidden)
347 Фрагмент с неоднозначным синтаксисом — .
347 Операция — NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("IOSTeamIDLabel", "IOS Team ID")) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) [ SAssignNew(IOSTeamIDTextBox, SEditableTextBox) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsAutomaticSigningEnabled) .Text(this, &FIOSTargetSettingsCustomization::GetIOSTeamIDText, IOSTeamIDHandle) .Font(DetailLayout.GetDetailFont()) .SelectAllTextOnCommit(true) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .ToolTipText(IOSTeamIDHandle->GetToolTipText()) .OnTextCommitted(this, &FIOSTargetSettingsCustomization::OnIOSTeamIDTextChanged, IOSTeamIDHandle) ] ]
407 Операция — ProvisionCategory.AddCustomRow(LOCTEXT("ModernXcodeSigningLabel", "XcodeSigning"), false) .Visibility(UXcodeProjectSettings::ShouldDisableIOSSettings() ? EVisibility::Visible : EVisibility::Hidden) .WholeRowWidget .MinDesiredWidth(0.f) .MaxDesiredWidth(0.f) .HAlign(HAlign_Fill) [ SNew( STextBlock ) .Text( LOCTEXT( "ModernXcodeSigningText", "Code signing is handled by \"Xcode Projects\" section") ) .AutoWrapText( true ) ]
419 Операция — ProvisionCategory.AddCustomRow(LOCTEXT("ProvisionLabel", "Provision"), false) .EditCondition(!UXcodeProjectSettings::ShouldDisableIOSSettings(), nullptr) .WholeRowWidget .MinDesiredWidth(0.f) .MaxDesiredWidth(0.f) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ProvisionInfoSwitcher, SWidgetSwitcher) .WidgetIndex(0) // searching for provisions +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(4) [ SNew( STextBlock ) .Text( LOCTEXT( "ProvisionViewerFindingProvisions", "Please wait while we gather information." ) ) .AutoWrapText( true ) ] ] // importing a provision +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(4) [ SNew( STextBlock ) .Text( LOCTEXT( "ProvisionViewerImportingProvisions", "Importing Provision.  Please wait..." ) ) .AutoWrapText( true ) ] ] // no provisions found or no valid provisions +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(4) [ SNew( STextBlock ) .Text( LOCTEXT( "ProvisionViewerNoValidProvisions", "No Provisions Found. Please Import a Provision." ) ) .AutoWrapText( true ) ] ] +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(10, 10, 10, 10)) .AutoHeight() [ SAssignNew(ProvisionListView, SListView<ProvisionPtr>) .ListItemsSource(&FilteredProvisionList) .OnGenerateRow(this, &FIOSTargetSettingsCustomization::HandleProvisionListGenerateRow) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Selected") .DefaultLabel(FText::GetEmpty()) .FixedWidth(30.0f) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("ProvisionListNameColumnHeader", "Provision")) .FillWidth(1.0f) + SHeaderRow::Column("File") .DefaultLabel(LOCTEXT("ProvisionListFileColumnHeader", "File")) + SHeaderRow::Column("Status") .DefaultLabel(LOCTEXT("ProvisionListStatusColumnHeader", "Status")) + SHeaderRow::Column("Distribution") .DefaultLabel(LOCTEXT("ProvisionListDistributionColumnHeader", "Distribution")) .FixedWidth(75.0f) ) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 6.0f, 0.0f, 4.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SRichTextBlock) .Text(LOCTEXT("ProvisionMessage", "<RichTextBlock.TextHighlight>Note</>: If no provision is selected the one in green will be used to provision the IPA.")) .TextStyle(FAppStyle::Get(), "MessageLog") .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ViewLabel", "View:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f) [ // all provisions hyper link SNew(SHyperlink) .OnNavigate(this, &FIOSTargetSettingsCustomization::HandleAllProvisionsHyperlinkNavigate, true) .Text(LOCTEXT("AllProvisionsHyperLinkLabel", "All")) .ToolTipText(LOCTEXT("AllProvisionsButtonTooltip", "View all provisions.")) ] + SHorizontalBox::Slot() .AutoWidth() [ // valid provisions hyper link SNew(SHyperlink) .OnNavigate(this, &FIOSTargetSettingsCustomization::HandleAllProvisionsHyperlinkNavigate, false) .Text(LOCTEXT("ValidProvisionsHyperlinkLabel", "Valid Only")) .ToolTipText(LOCTEXT("ValidProvisionsHyperlinkTooltip", "View Valid provisions.")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 0, 10)) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FIOSTargetSettingsCustomization::OnInstallProvisionClicked) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) [ SNew(STextBlock) .Text(LOCTEXT("ImportProvision", "Import Provision")) ] ] ] ]
576 Операция — ProvisionCategory.AddCustomRow(LOCTEXT("CertificateLabel", "Certificate"), false) .EditCondition(!UXcodeProjectSettings::ShouldDisableIOSSettings(), nullptr) .WholeRowWidget .MinDesiredWidth(0.f) .MaxDesiredWidth(0.f) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CertificateInfoSwitcher, SWidgetSwitcher) .WidgetIndex(0) // searching for provisions +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(4) [ SNew( STextBlock ) .Text( LOCTEXT( "CertificateViewerFindingProvisions", "Please wait while we gather information." ) ) .AutoWrapText( true ) ] ] // importing certificate +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(4) [ SNew( STextBlock ) .Text( LOCTEXT( "CertificateViewerImportingCertificate", "Importing Certificate.  Please wait..." ) ) .AutoWrapText( true ) ] ] // no provisions found or no valid provisions +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(4) [ SNew( STextBlock ) .Text( LOCTEXT( "CertificateViewerNoValidProvisions", "No Certificates Found.  Please Import a Certificate." ) ) .AutoWrapText( true ) ] ] +SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(10, 10, 10, 10)) .FillWidth(1.0f) [ SAssignNew(CertificateListView, SListView<CertificatePtr>) .ListItemsSource(&FilteredCertificateList) .OnGenerateRow(this, &FIOSTargetSettingsCustomization::HandleCertificateListGenerateRow) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Selected") .DefaultLabel(FText::GetEmpty()) .FixedWidth(30.0f) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("CertificateListNameColumnHeader", "Certificate")) + SHeaderRow::Column("Status") .DefaultLabel(LOCTEXT("CertificateListStatusColumnHeader", "Status")) .FixedWidth(75.0f) + SHeaderRow::Column("Expires") .DefaultLabel(LOCTEXT("CertificateListExpiresColumnHeader", "Expires")) .FixedWidth(75.0f) ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 6.0f, 0.0f, 4.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SRichTextBlock) .Text(LOCTEXT("CertificateMessage", "<RichTextBlock.TextHighlight>Note</>: If no certificate is selected then the one in green will be used to sign the IPA.")) .TextStyle(FAppStyle::Get(), "MessageLog") .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("ViewLabel", "View:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f) [ // all provisions hyper link SNew(SHyperlink) .OnNavigate(this, &FIOSTargetSettingsCustomization::HandleAllCertificatesHyperlinkNavigate, true) .Text(LOCTEXT("AllCertificatesHyperLinkLabel", "All")) .ToolTipText(LOCTEXT("AllCertificatesButtonTooltip", "View all certificates.")) ] + SHorizontalBox::Slot() .AutoWidth() [ // valid provisions hyper link SNew(SHyperlink) .OnNavigate(this, &FIOSTargetSettingsCustomization::HandleAllCertificatesHyperlinkNavigate, false) .Text(LOCTEXT("ValidCertificatesHyperlinkLabel", "Valid Only")) .ToolTipText(LOCTEXT("ValidCertificatesHyperlinkTooltip", "View Valid certificates.")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 0, 10)) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FIOSTargetSettingsCustomization::OnInstallCertificateClicked) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) [ SNew(STextBlock) .Text(LOCTEXT("ImportCertificate", "Import Certificate")) ] ] ] ]
735 Записывает в RunningIPPProcess значение false
737 Операция — #define SETUP_SOURCEONLY_PROP(PropName, Category) \ { \ TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, PropName)); \ Category.AddProperty(PropertyHandle) \ .IsEnabled(FEngineBuildSettings::IsSourceDistribution()) \ .ToolTip(FEngineBuildSettings::IsSourceDistribution() ? PropertyHandle->GetToolTipText() : FIOSTargetSettingsCustomizationConstants::DisabledTip); \ }
745 Операция — #define SETUP_PLIST_PROP(PropName, Category) \ { \ TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, PropName)); \ Category.AddProperty(PropertyHandle); \ }
751 Операция — #define SETUP_STATUS_PROP(PropName, Category) \ { \ TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, PropName)); \ Category.AddProperty(PropertyHandle) \ .Visibility(EVisibility::Hidden); \ Category.AddCustomRow(LOCTEXT("BundleIdentifier", "BundleIdentifier"), false) \ .EditCondition(!UXcodeProjectSettings::ShouldDisableIOSSettings(), nullptr) \ .NameContent() \ [ \ SNew(SHorizontalBox) \ + SHorizontalBox::Slot() \ .Padding(FMargin(0, 1, 0, 1)) \ .FillWidth(1.0f) \ [ \ SNew(STextBlock) \ .Text(LOCTEXT("BundleIdentifierLabel", "Bundle Identifier")) \ .Font(DetailLayout.GetDetailFont()) \ ]\ ] \ .ValueContent() \ .MinDesiredWidth( 0.0f ) \ .MaxDesiredWidth( 0.0f ) \ [ \ SNew(SHorizontalBox) \ + SHorizontalBox::Slot() \ .FillWidth(1.0f) \ .HAlign(HAlign_Fill) \ [ \ SAssignNew(BundleIdTextBox, SEditableTextBox) \ .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) \ .Text(this, &FIOSTargetSettingsCustomization::GetBundleText, PropertyHandle) \ .Font(DetailLayout.GetDetailFont()) \ .SelectAllTextOnCommit( true ) \ .SelectAllTextWhenFocused( true ) \ .ClearKeyboardFocusOnCommit(false) \ .ToolTipText(PropertyHandle->GetToolTipText()) \ .OnTextCommitted(this, &FIOSTargetSettingsCustomization::OnBundleIdentifierChanged, PropertyHandle) \ .OnTextChanged(this, &FIOSTargetSettingsCustomization::OnBundleIdentifierTextChanged, ETextCommit::Default, PropertyHandle) \ ] \ ]; \ }
793 Объявляет — const UIOSRuntimeSettings& Settings = *GetDefault<UIOSRuntimeSettings>();
795 Объявляет — FSimpleDelegate OnUpdateShaderStandardWarning = FSimpleDelegate::CreateSP(this, &FIOSTargetSettingsCustomization::UpdateShaderStandardWarning);
796 Объявляет — FSimpleDelegate OnUpdateOSVersionWarning = FSimpleDelegate::CreateSP(this, &FIOSTargetSettingsCustomization::UpdateOSVersionWarning);
797 Объявляет — FSimpleDelegate OnEnableMetalMobileSM5 = FSimpleDelegate::CreateSP(this, &FIOSTargetSettingsCustomization::UpdateMetalMobileWarning);
798 Объявляет — FSimpleDelegate OnEnableMetalMobileSM6 = FSimpleDelegate::CreateSP(this, &FIOSTargetSettingsCustomization::UpdateMetalMobileWarning);
800 Вызывает SETUP_PLIST_PROP(BundleDisplayName, BundleCategory)
801 Вызывает SETUP_PLIST_PROP(BundleName, BundleCategory)
802 Вызывает SETUP_STATUS_PROP(BundleIdentifier, BundleCategory)
803 Вызывает SETUP_PLIST_PROP(VersionInfo, BundleCategory)
804 Вызывает SETUP_PLIST_PROP(bSupportsPortraitOrientation, OrientationCategory)
805 Вызывает SETUP_PLIST_PROP(bSupportsUpsideDownOrientation, OrientationCategory)
806 Вызывает SETUP_PLIST_PROP(bSupportsLandscapeLeftOrientation, OrientationCategory)
807 Вызывает SETUP_PLIST_PROP(bSupportsLandscapeRightOrientation, OrientationCategory)
808 Вызывает SETUP_PLIST_PROP(PreferredLandscapeOrientation, OrientationCategory)
810 Вызывает SETUP_PLIST_PROP(bSupportsITunesFileSharing, FileSystemCategory)
811 Вызывает SETUP_PLIST_PROP(bSupportsFilesApp, FileSystemCategory)
813 Вызывает SETUP_PLIST_PROP(bSupportsMetal, RenderCategory)
815 Записывает в MRTPropertyHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bSupportsMetalMobileSM5))
816 Вызывает MRTPropertyHandle->SetOnPropertyValueChanged(OnEnableMetalMobileSM5)
817 Вызывает RenderCategory.AddProperty(MRTPropertyHandle)
819 Записывает в SM6PropertyHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bSupportsMetalMobileSM6))
820 Вызывает SM6PropertyHandle->SetOnPropertyValueChanged(OnEnableMetalMobileSM6)
821 Вызывает RenderCategory.AddProperty(SM6PropertyHandle)
823 Вложенное определение — SETUP_SOURCEONLY_PROP(bEnableRemoteNotificationsSupport, OnlineCategory)
871 Записывает в MinOSPropertyHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, MinimumiOSVersion))
872 Вызывает MinOSPropertyHandle->SetOnPropertyValueChanged(OnUpdateOSVersionWarning)
875 Объявляет — IDetailPropertyRow& MinOSPropertyRow = BuildCategory.AddProperty(MinOSPropertyHandle.ToSharedRef());
876 Операция — MinOSPropertyRow.CustomWidget() .NameContent() [ MinOSPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SComboButton) .OnGetMenuContent(this, &FIOSTargetSettingsCustomization::OnGetMinVersionContent) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FIOSTargetSettingsCustomization::GetMinVersionDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SAssignNew(IOSVersionWarningTextBox, SErrorText) .AutoWrapText(true) ] ]
909 Вызывает UpdateOSVersionWarning()
911 Операция — #undef SETUP_SOURCEONLY_PROP
```

<a id="sym-949269"></a>

## FIOSTargetSettingsCustomization::BuildRemoteBuildingSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 915 · function

```
void FIOSTargetSettingsCustomization::BuildRemoteBuildingSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 915–1056

```
917 Ветка препроцессора — #if PLATFORM_WINDOWS
918   Объявляет — IDetailCategoryBuilder& BuildCategory = DetailLayout.EditCategory(TEXT("Remote Build"));
921   Объявляет — FText RemoteBuildingGroupName = LOCTEXT("RemoteBuildingGroupName", "Remote Build Options");
922   Объявляет — IDetailGroup& RemoteBuildingGroup = BuildCategory.AddGroup(*RemoteBuildingGroupName.ToString(), RemoteBuildingGroupName, false);
926   Объявляет — TSharedRef<IPropertyHandle> RemoteServerNamePropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, RemoteServerName));
927   Объявляет — IDetailPropertyRow& RemoteServerNamePropertyRow = RemoteBuildingGroup.AddPropertyRow(RemoteServerNamePropertyHandle);
928   Операция — RemoteServerNamePropertyRow .ToolTip(RemoteServerNamePropertyHandle->GetToolTipText()) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("RemoteServerNameLabel", "Remote Server Name")) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 8.0f)) [ SNew(SEditableTextBox) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) .Text(this, &FIOSTargetSettingsCustomization::GetBundleText, RemoteServerNamePropertyHandle) .Font(DetailLayout.GetDetailFont()) .SelectAllTextOnCommit(true) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .ToolTipText(RemoteServerNamePropertyHandle->GetToolTipText()) .OnTextCommitted(this, &FIOSTargetSettingsCustomization::OnRemoteServerChanged, RemoteServerNamePropertyHandle) ] ]
966   Объявляет — TSharedRef<IPropertyHandle> UseRSyncPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bUseRSync));
967   Вызывает BuildCategory.AddProperty(UseRSyncPropertyHandle) .Visibility(EVisibility::Hidden)
971   Объявляет — TSharedRef<IPropertyHandle> RSyncUsernamePropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, RSyncUsername));
972   Объявляет — IDetailPropertyRow& RSyncUsernamePropertyRow = RemoteBuildingGroup.AddPropertyRow(RSyncUsernamePropertyHandle);
973   Операция — RSyncUsernamePropertyRow .ToolTip(RSyncUsernamePropertyHandle->GetToolTipText()) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("RSyncUserNameLabel", "RSync User Name")) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 8.0f)) [ SNew(SEditableTextBox) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) .Text(this, &FIOSTargetSettingsCustomization::GetBundleText, RSyncUsernamePropertyHandle) .Font(DetailLayout.GetDetailFont()) .SelectAllTextOnCommit(true) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .ToolTipText(RSyncUsernamePropertyHandle->GetToolTipText()) .OnTextCommitted(this, &FIOSTargetSettingsCustomization::OnRemoteServerChanged, RSyncUsernamePropertyHandle) ] ]
1009   Объявляет — TSharedRef<IPropertyHandle> RemoteServerOverrideBuildPathPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, RemoteServerOverrideBuildPath));
1010   Объявляет — IDetailPropertyRow& RemoteServerOverrideBuildPathPropertyRow = RemoteBuildingGroup.AddPropertyRow(RemoteServerOverrideBuildPathPropertyHandle);
1011   Вызывает RemoteServerOverrideBuildPathPropertyRow .ToolTip(RemoteServerOverrideBuildPathPropertyHandle->GetToolTipText())
1015   Объявляет — TSharedRef<IPropertyHandle> SSHPrivateKeyLocationPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SSHPrivateKeyLocation));
1016   Объявляет — IDetailPropertyRow& SSHPrivateKeyLocationPropertyRow = RemoteBuildingGroup.AddPropertyRow(SSHPrivateKeyLocationPropertyHandle);
1017   Вызывает SSHPrivateKeyLocationPropertyRow .ToolTip(SSHPrivateKeyLocationPropertyHandle->GetToolTipText())
1021   Объявляет — TSharedRef<IPropertyHandle> CwRsyncOverridePathPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, CwRsyncInstallPath));
1022   Объявляет — IDetailPropertyRow& CwRsyncOverridePathPropertyRow = RemoteBuildingGroup.AddPropertyRow(CwRsyncOverridePathPropertyHandle);
1024   Объявляет — const FText GenerateSSHText = LOCTEXT("GenerateSSHKey", "Generate SSH Key");
1027   Операция — RemoteBuildingGroup.AddWidgetRow() .FilterString(GenerateSSHText) .WholeRowWidget .MinDesiredWidth(0.f) .MaxDesiredWidth(0.f) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 0, 10)) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FIOSTargetSettingsCustomization::OnGenerateSSHKey, true) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) [ SNew(STextBlock) .Text(GenerateSSHText) ] ] ] ]
```

<a id="sym-949270"></a>

## FIOSTargetSettingsCustomization::BuildSecondaryRemoteMacBuildingSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1058 · function

```
void FIOSTargetSettingsCustomization::BuildSecondaryRemoteMacBuildingSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1058–1199

```
1060 Ветка препроцессора — #if PLATFORM_WINDOWS
1061   Объявляет — IDetailCategoryBuilder& BuildCategory = DetailLayout.EditCategory(TEXT("Remote Build"));
1064   Объявляет — FText RemoteBuildingGroupName = LOCTEXT("SecondaryRemoteBuildingGroupName", "Secondary Remote Build Options");
1065   Объявляет — IDetailGroup& RemoteBuildingGroup = BuildCategory.AddGroup(*RemoteBuildingGroupName.ToString(), RemoteBuildingGroupName, false);
1068   Объявляет — TSharedRef<IPropertyHandle> RemoteServerNamePropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SecondaryRemoteServerName));
1070   Объявляет — IDetailPropertyRow& RemoteServerNamePropertyRow = RemoteBuildingGroup.AddPropertyRow(RemoteServerNamePropertyHandle);
1071   Операция — RemoteServerNamePropertyRow .ToolTip(RemoteServerNamePropertyHandle->GetToolTipText()) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("SecondaryRemoteServerNameLabel", "Secondary Remote Server Name")) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 8.0f)) [ SNew(SEditableTextBox) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) .Text(this, &FIOSTargetSettingsCustomization::GetBundleText, RemoteServerNamePropertyHandle) .Font(DetailLayout.GetDetailFont()) .SelectAllTextOnCommit(true) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .ToolTipText(RemoteServerNamePropertyHandle->GetToolTipText()) .OnTextCommitted(this, &FIOSTargetSettingsCustomization::OnRemoteServerChanged, RemoteServerNamePropertyHandle) ] ]
1109   Объявляет — TSharedRef<IPropertyHandle> UseRSyncPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, bUseRSync));
1110   Вызывает BuildCategory.AddProperty(UseRSyncPropertyHandle) .Visibility(EVisibility::Hidden)
1114   Объявляет — TSharedRef<IPropertyHandle> RSyncUsernamePropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SecondaryRSyncUsername));
1115   Объявляет — IDetailPropertyRow& RSyncUsernamePropertyRow = RemoteBuildingGroup.AddPropertyRow(RSyncUsernamePropertyHandle);
1116   Операция — RSyncUsernamePropertyRow .ToolTip(RSyncUsernamePropertyHandle->GetToolTipText()) .CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("SecondaryRSyncUserNameLabel", "Secondary RSync User Name")) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 8.0f)) [ SNew(SEditableTextBox) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) .Text(this, &FIOSTargetSettingsCustomization::GetBundleText, RSyncUsernamePropertyHandle) .Font(DetailLayout.GetDetailFont()) .SelectAllTextOnCommit(true) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .ToolTipText(RSyncUsernamePropertyHandle->GetToolTipText()) .OnTextCommitted(this, &FIOSTargetSettingsCustomization::OnRemoteServerChanged, RSyncUsernamePropertyHandle) ] ]
1152   Объявляет — TSharedRef<IPropertyHandle> RemoteServerOverrideBuildPathPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SecondaryRemoteServerOverrideBuildPath));
1153   Объявляет — IDetailPropertyRow& RemoteServerOverrideBuildPathPropertyRow = RemoteBuildingGroup.AddPropertyRow(RemoteServerOverrideBuildPathPropertyHandle);
1154   Вызывает RemoteServerOverrideBuildPathPropertyRow .ToolTip(RemoteServerOverrideBuildPathPropertyHandle->GetToolTipText())
1158   Объявляет — TSharedRef<IPropertyHandle> SSHPrivateKeyLocationPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SecondarySSHPrivateKeyLocation));
1159   Объявляет — IDetailPropertyRow& SSHPrivateKeyLocationPropertyRow = RemoteBuildingGroup.AddPropertyRow(SSHPrivateKeyLocationPropertyHandle);
1160   Вызывает SSHPrivateKeyLocationPropertyRow .ToolTip(SSHPrivateKeyLocationPropertyHandle->GetToolTipText())
1164   Объявляет — TSharedRef<IPropertyHandle> CwRsyncOverridePathPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UIOSRuntimeSettings, SecondaryCwRsyncInstallPath));
1165   Объявляет — IDetailPropertyRow& CwRsyncOverridePathPropertyRow = RemoteBuildingGroup.AddPropertyRow(CwRsyncOverridePathPropertyHandle);
1167   Объявляет — const FText GenerateSSHText = LOCTEXT("SecondaryGenerateSSHKey", "Secondary Generate SSH Key");
1170   Операция — RemoteBuildingGroup.AddWidgetRow() .FilterString(GenerateSSHText) .WholeRowWidget .MinDesiredWidth(0.f) .MaxDesiredWidth(0.f) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 0, 10)) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FIOSTargetSettingsCustomization::OnGenerateSSHKey, false) .IsEnabled(this, &FIOSTargetSettingsCustomization::IsImportEnabled) [ SNew(STextBlock) .Text(GenerateSSHText) ] ] ] ]
```

<a id="sym-949271"></a>

## FIOSTargetSettingsCustomization::BuildIconSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1201 · function

```
void FIOSTargetSettingsCustomization::BuildIconSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1201–1236

```
1203 Объявляет — IDetailCategoryBuilder& RequiredIconCategoryIOS = DetailLayout.EditCategory("RequiredIOSIcons", LOCTEXT("RequiredIOSIcons", "Required Icons (iPhone and iPad)"));
1204 Объявляет — IDetailCategoryBuilder& OptionalIconCategoryIOS = DetailLayout.EditCategory("OptionalIOSIcons", LOCTEXT("OptionalIOSIcons", "Optional Icons (iPhone and iPad)"));
1207 Перебор — for (const FPlatformIconInfo& Info : IconNames)
1209   Объявляет — FVector2D IconImageMaxSize(Info.IconRequiredSize);
1210   Записывает в IconImageMaxSize.X значение FMath::Min(IconImageMaxSize.X, 150.0f)
1211   Записывает в IconImageMaxSize.Y значение FMath::Min(IconImageMaxSize.Y, 150.0f)
1212   Объявляет — IDetailCategoryBuilder& IconCategory = (Info.RequiredState == FPlatformIconInfo::Required) ? RequiredIconCategoryIOS : OptionalIconCategoryIOS;
1213   Вызывает BuildImageRow(DetailLayout, IconCategory, Info, IconImageMaxSize)
1217 Объявляет — IDetailCategoryBuilder& RequiredIconCategoryTvOS = DetailLayout.EditCategory("RequiredTVOSAssets", LOCTEXT("RequiredTVOSAssets", "Required Assets (AppleTV)"));
1218 Объявляет — IDetailCategoryBuilder& OptionalIconCategoryTvOS = DetailLayout.EditCategory("OptionalTVOSAssets", LOCTEXT("OptionalTVOSAssets", "Optional Assets (AppleTV)"));
1220 Объявляет — const FVector2D TvOSImageMaxSize(150.0f, 150.0f);
1221 Перебор — for (const FPlatformIconInfo& Info : TvOSImageNames)
1223   Объявляет — IDetailCategoryBuilder& ImageCategory = (Info.RequiredState == FPlatformIconInfo::Required) ? RequiredIconCategoryTvOS : OptionalIconCategoryTvOS;
1224   Вызывает BuildImageRow(DetailLayout, ImageCategory, Info, TvOSImageMaxSize, true)
1229 Объявляет — IDetailCategoryBuilder& LaunchImageCategory = DetailLayout.EditCategory(FName("LaunchScreen"));
1230 Объявляет — const FVector2D LaunchImageMaxSize(150.0f, 150.0f);
1231 Перебор — for (const FPlatformIconInfo& Info : LaunchImageNames)
1233   Вызывает BuildImageRow(DetailLayout, LaunchImageCategory, Info, LaunchImageMaxSize)
```

<a id="sym-949272"></a>

## FIOSTargetSettingsCustomization::OpenPlistFolder

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1239 · function

```
FReply FIOSTargetSettingsCustomization::OpenPlistFolder()
```

AST · строки 1239–1245

```
1241 Объявляет — const FString EditPlistFolder = FPaths::ConvertRelativePathToFull(FPaths::GetPath(GameInfoPath));
1242 Вызывает FPlatformProcess::ExploreFolder(*EditPlistFolder)
1244 Возвращает FReply::Handled()
```

<a id="sym-949273"></a>

## FIOSTargetSettingsCustomization::CopySetupFilesIntoProject

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1247 · function

```
void FIOSTargetSettingsCustomization::CopySetupFilesIntoProject()
```

AST · строки 1247–1278

```
1250 Объявляет — FText ErrorMessage;
1251 Если (!SourceControlHelpers::CopyFileUnderSourceControl(GameInfoPath, EngineInfoPath, LOCTEXT("InfoPlist", "Info.plist"), /*out*/ ErrorMessage))
1253   Объявляет — FNotificationInfo Info(ErrorMessage);
1254   Записывает в Info.ExpireDuration значение 3.0f
1255   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1257 Иначе
1260   Объявляет — TArray<FPlatformIconInfo> Graphics;
1261   Вызывает Graphics.Empty(IconNames.Num() + LaunchImageNames.Num())
1262   Вызывает Graphics.Append(IconNames)
1263   Вызывает Graphics.Append(LaunchImageNames)
1265   Перебор — for (const FPlatformIconInfo& Info : Graphics)
1267     Объявляет — const FString EngineImagePath = EngineGraphicsPath / Info.IconPath;
1268     Объявляет — const FString ProjectImagePath = GameGraphicsPath / Info.IconPath;
1270     Если (!FPaths::FileExists(ProjectImagePath))
1272       Вызывает SourceControlHelpers::CopyFileUnderSourceControl(ProjectImagePath, EngineImagePath, Info.IconName, /*out*/ ErrorMessage)
1277 Вызывает SavedLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-949274"></a>

## FIOSTargetSettingsCustomization::BuildImageRow

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1280 · function

```
void FIOSTargetSettingsCustomization::BuildImageRow(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & Category,const FPlatformIconInfo & Info,const FVector2D & MaxDisplaySize,bool bIsTVOS)
```

AST · строки 1280–1373

```
1282 Объявляет — FString AutomaticImagePath = EngineGraphicsPath / Info.IconPath;
1283 Объявляет — FString TargetImagePath = GameGraphicsPath / Info.IconPath;
1284 Объявляет — FString SourceImagePath = FPaths::GetPath(FPaths::GetProjectFilePath()) + TEXT("/Build/IOS/Resources/Graphics/Icon1024.png");
1286 Если (bIsTVOS)
1288   Записывает в AutomaticImagePath значение TVOSEngineGraphicsPath / Info.IconPath
1289   Записывает в TargetImagePath значение TVOSGameGraphicsPath / Info.IconPath
1290   Записывает в SourceImagePath значение FPaths::GetPath(FPaths::GetProjectFilePath()) + TEXT("/Build/TVOS/Resources/Graphics/Icon_Large_Front.png")
1292   Если (Info.IconName.ToString().Contains("Top Shelf"))
1294     Записывает в SourceImagePath значение FPaths::GetPath(FPaths::GetProjectFilePath()) + TEXT("/Build/TVOS/Resources/Graphics/TopShelfWide-2320x720@2x.png")
1298 Если (Info.RequiredState == FPlatformIconInfo::Required)
1300   Операция — Category.AddCustomRow(Info.IconName) .EditCondition(!UXcodeProjectSettings::ShouldDisableIOSSettings(), nullptr) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(Info.IconName) .Font(DetailLayout.GetDetailFont()) // IconDescription is not used, repurpose for tooltip .ToolTipText(Info.IconDescription) ] ] .ValueContent() .MaxDesiredWidth(400.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, AutomaticImagePath, TargetImagePath) .RequiredSize(Info.IconRequiredSize) .MaxDisplaySize(MaxDisplaySize) .GenerateImageVisibility(this, &FIOSTargetSettingsCustomization::ShouldShowGenerateButtonForIcon, Info.IconName.ToString().Contains("Launch Screen Image") || Info.IconName.ToString().Contains("Marketing Icon") || Info.IconName.ToString().Contains("Icon Large Front (1280x768)") || Info.IconName.ToString().Contains("2x Top Shelf Wide (4640x1440)"), SourceImagePath) .GenerateImageToolTipText(LOCTEXT("GenerateFromOtherIcon", "Generate from Bigger Image (see image tooltip)")) .OnGenerateImageClicked(this, &FIOSTargetSettingsCustomization::OnGenerateImageClicked, SourceImagePath, TargetImagePath, Info.IconRequiredSize) .DeleteTargetWhenDefaultChosen(true) ] ]
1336 Иначе
1338   Операция — Category.AddCustomRow(Info.IconName) .EditCondition(!UXcodeProjectSettings::ShouldDisableIOSSettings(), nullptr) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(Info.IconName) .Font(DetailLayout.GetDetailFont()) // IconDescription is not used, repurpose for tooltip .ToolTipText(Info.IconDescription) ] ] .ValueContent() .MaxDesiredWidth(400.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, "", TargetImagePath) .RequiredSize(Info.IconRequiredSize) .MaxDisplaySize(MaxDisplaySize) .GenerateImageVisibility(this, &FIOSTargetSettingsCustomization::ShouldShowGenerateButtonForIcon, Info.IconName.ToString().Contains("Launch Screen Image") || Info.IconName.ToString().Contains("Marketing Icon") || Info.IconName.ToString().Contains("Icon Large Front (1280x768)") || Info.IconName.ToString().Contains("2x Top Shelf Wide (4640x1440)"), SourceImagePath) .GenerateImageToolTipText(LOCTEXT("GenerateFromOtherIcon", "Generate from Bigger Image (see image tooltip)")) .OnGenerateImageClicked(this, &FIOSTargetSettingsCustomization::OnGenerateImageClicked, SourceImagePath, TargetImagePath, Info.IconRequiredSize) ] ]
```

<a id="sym-949275"></a>

## FIOSTargetSettingsCustomization::FindRequiredFiles

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1375 · function

```
void FIOSTargetSettingsCustomization::FindRequiredFiles()
```

AST · строки 1375–1404

```
1377 Объявляет — const UIOSRuntimeSettings& Settings = *GetDefault<UIOSRuntimeSettings>();
1378 Объявляет — FString BundleIdentifier = Settings.BundleIdentifier.Replace(*gProjectNameText, FApp::GetProjectName());
1379 Записывает в BundleIdentifier значение BundleIdentifier.Replace(TEXT("_"), TEXT(""))
1380 Ветка препроцессора — #if PLATFORM_MAC
1381   Объявляет — FString CmdExe = TEXT("/bin/sh");
1382   Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.sh"));
1383   Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackagerCLI.dll"));
1384   Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" \"%s\" certificates Engine -bundlename \"%s\""), *ScriptPath, *IPPPath, *(BundleIdentifier));
1385   Ветка препроцессора — #else
1386     Объявляет — FString CmdExe = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.bat"));
1387     Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackager.dll"));
1388     Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" certificates Engine -bundlename \"%s\""), *IPPPath, *(BundleIdentifier));
1390 Записывает в IPPProcess значение MakeShareable(new FMonitoredProcess(CmdExe, CommandLine, true))
1391 Записывает в OutputMessage значение TEXT("")
1392 Вызывает IPPProcess->OnOutput().BindStatic(&OnOutput)
1393 Вызывает IPPProcess->Launch()
1394 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIOSTargetSettingsCustomization::UpdateStatusDelegate), 1.0f)
1395 Если (ProvisionInfoSwitcher.IsValid())
1397   Вызывает ProvisionInfoSwitcher->SetActiveWidgetIndex(0)
1399 Если (CertificateInfoSwitcher.IsValid())
1401   Вызывает CertificateInfoSwitcher->SetActiveWidgetIndex(0)
1403 Записывает в RunningIPPProcess значение true
```

<a id="sym-949276"></a>

## FIOSTargetSettingsCustomization::OnInstallProvisionClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1406 · function

```
FReply FIOSTargetSettingsCustomization::OnInstallProvisionClicked()
```

AST · строки 1406–1484

```
1409 Объявляет — FString ProjectPath = FPaths::IsProjectFilePathSet() ? FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()) : FPaths::RootDir() / FApp::GetProjectName() / FApp::GetProjectName() + TEXT(".uproject");
1410 Объявляет — FString ProvisionPath;
1413 Объявляет — TArray<FString> OpenFilenames;
1414 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1415 Объявляет — bool bOpened = false;
1416 Объявляет — int32 FilterIndex = -1;
1417 Объявляет — FString FileTypes = TEXT("Provision Files (*.mobileprovision)|*.mobileprovision");
1419 Если ( DesktopPlatform )
1421   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportProvisionDialogTitle", "Import Provision").ToString(), FPaths::GetProjectFilePath(), TEXT(""), FileTypes, EFileDialogFlags::None, OpenFilenames, FilterIndex )
1433 Если ( bOpened )
1435   Записывает в ProvisionPath значение FPaths::ConvertRelativePathToFull(OpenFilenames[0])
1438   Объявляет — FString DestName = FPaths::GetBaseFilename(ProvisionPath);
1439   Объявляет — FString Path;
1440   Ветка препроцессора — #if PLATFORM_MAC
1441     Записывает в Path значение FString::Printf(TEXT("%s/Library/%s/Provisioning Profiles"), *FMacPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), FPlatformMisc::XCodeVersionCompare(16, 0, 0) < 0 ? TEXT("MobileDevice") : TEXT("Developer/Xcode/UserData"))
1442     Объявляет — FString Destination = FString::Printf(TEXT("\"%s/%s.mobileprovision\""), *Path, *DestName);
1443     Объявляет — FString Destination2 = FString::Printf(TEXT("\"%s/%s.mobileprovision\""), *Path, FApp::GetProjectName());
1444     Ветка препроцессора — #else
1445       Записывает в Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"))
1446       Объявляет — FString Destination = FString::Printf(TEXT("%s\\Apple Computer\\MobileDevice\\Provisioning Profiles\\%s.mobileprovision"), *Path, *DestName);
1447       Объявляет — FString Destination2 = FString::Printf(TEXT("%s\\Apple Computer\\MobileDevice\\Provisioning Profiles\\%s.mobileprovision"), *Path, FApp::GetProjectName());
1449   Если (FPaths::FileExists(Destination) || FPaths::FileExists(Destination2))
1451     Объявляет — FString MessagePrompt = FString::Printf(TEXT("%s mobile provision file already exists.  Do you want to replace this provision?"), *DestName);
1452     Если (FPlatformMisc::MessageBoxExt(EAppMsgType::OkCancel, *MessagePrompt, TEXT("File Exists")) == EAppReturnType::Cancel)
1454       Возвращает FReply::Handled()
1458   Объявляет — const UIOSRuntimeSettings& Settings = *GetDefault<UIOSRuntimeSettings>();
1459   Объявляет — FString BundleIdentifier = Settings.BundleIdentifier.Replace(*gProjectNameText, FApp::GetProjectName());
1460   Записывает в BundleIdentifier значение BundleIdentifier.Replace(TEXT("_"), TEXT(""))
1461   Ветка препроцессора — #if PLATFORM_MAC
1462     Объявляет — FString CmdExe = TEXT("/bin/sh");
1463     Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.sh"));
1464     Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackagerCLI.dll"));
1465     Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" \"%s\" Install Engine -project \"%s\" -provision \"%s\" -bundlename \"%s\""), *ScriptPath, *IPPPath, *ProjectPath, *ProvisionPath, *BundleIdentifier);
1466     Ветка препроцессора — #else
1467       Объявляет — FString CmdExe = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.bat"));
1468       Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackager.dll"));
1469       Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" Install Engine -project \"%s\" -provision \"%s\" -bundlename \"%s\""), *IPPPath, *ProjectPath, *ProvisionPath, *BundleIdentifier);
1471   Записывает в IPPProcess значение MakeShareable(new FMonitoredProcess(CmdExe, CommandLine, true))
1472   Записывает в OutputMessage значение TEXT("")
1473   Вызывает IPPProcess->OnOutput().BindStatic(&OnOutput)
1474   Вызывает IPPProcess->Launch()
1475   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIOSTargetSettingsCustomization::UpdateStatusDelegate), 10.0f)
1476   Если (ProvisionInfoSwitcher.IsValid())
1478     Вызывает ProvisionInfoSwitcher->SetActiveWidgetIndex(1)
1480   Записывает в RunningIPPProcess значение true
1483 Возвращает FReply::Handled()
```

<a id="sym-949277"></a>

## FIOSTargetSettingsCustomization::OnGenerateImageClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1486 · function

```
FReply FIOSTargetSettingsCustomization::OnGenerateImageClicked(const FString SourceImagePath,const FString TargetImagePath,FIntPoint IconRequiredSize)
```

AST · строки 1486–1542

```
1488 Если (FPaths::FileExists(*TargetImagePath))
1490   Объявляет — const EAppReturnType::Type Answer = FMessageDialog::Open(EAppMsgType::YesNo, FText::FromString(TEXT("File already exists. Do you want to overwrite it ?")));
1491   Если (Answer == EAppReturnType::No)
1493     Возвращает FReply::Handled()
1497 Если (ensure(FPaths::FileExists(*SourceImagePath)))
1499   Вызывает FUEFreeImageWrapper::FreeImage_Initialise()
1500   Если (!FUEFreeImageWrapper::IsValid())
1502     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Generate_FreeImageFailure", "The FreeImage library could not be correctly initialized."))
1503     Возвращает FReply::Unhandled()
1506   Объявляет — FREE_IMAGE_FORMAT FileType = FIF_UNKNOWN;
1507   Записывает в FileType значение FreeImage_GetFileType(TCHAR_TO_FICHAR(*SourceImagePath), 0)
1508   Если (FileType == FIF_UNKNOWN)
1510     Записывает в FileType значение FreeImage_GetFIFFromFilename(TCHAR_TO_FICHAR(*SourceImagePath))
1511     Если (FileType == FIF_UNKNOWN)
1513       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Generate_UnknownFileType", "An unknown filetype error occurred while trying to resize the image."))
1514       Возвращает FReply::Unhandled()
1518   Объявляет — FIBITMAP* Bitmap = FreeImage_Load(FileType, TCHAR_TO_FICHAR(*SourceImagePath), 0);
1519   Если (Bitmap == nullptr)
1521     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Generate_LoadFailed", "The image file could not be loaded while trying to resize it."))
1522     Возвращает FReply::Unhandled()
1525   Объявляет — FIBITMAP* RescaledImage;
1526   Объявляет — FREE_IMAGE_FORMAT FifW;
1527   Если ((RescaledImage = FreeImage_Rescale(Bitmap, IconRequiredSize.X, IconRequiredSize.Y, FREE_IMAGE_FILTER::FILTER_LANCZOS3)) == nullptr || (FifW = FreeImage_GetFIFFromFilename(TCHAR_TO_FICHAR(*TargetImagePath))) == FIF_UNKNOWN || !FreeImage_Save(FifW, RescaledImage, TCHAR_TO_FICHAR(*TargetImagePath), 0))
1531     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Generate_ResizeSaveFailed", "An error occurred while resizing or saving the icon file."))
1532     Возвращает FReply::Unhandled()
1535   Возвращает FReply::Handled()
1537 Иначе
1539   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Generate_OpenFailed", "The image file could not be found."))
1540   Возвращает FReply::Unhandled()
```

<a id="sym-949278"></a>

## FIOSTargetSettingsCustomization::OnInstallCertificateClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1544 · function

```
FReply FIOSTargetSettingsCustomization::OnInstallCertificateClicked()
```

AST · строки 1544–1600

```
1547 Объявляет — FString ProjectPath = FPaths::IsProjectFilePathSet() ? FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()) : FPaths::RootDir() / FApp::GetProjectName() / FApp::GetProjectName() + TEXT(".uproject");
1548 Объявляет — FString CertPath;
1551 Объявляет — TArray<FString> OpenFilenames;
1552 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1553 Объявляет — bool bOpened = false;
1554 Объявляет — int32 FilterIndex = -1;
1555 Объявляет — FString FileTypes = TEXT("Code Signing Certificates (*.cer;*.p12)|*.cer;*p12");
1557 Если ( DesktopPlatform )
1559   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportCertificateDialogTitle", "Import Certificate").ToString(), FPaths::GetProjectFilePath(), TEXT(""), FileTypes, EFileDialogFlags::None, OpenFilenames, FilterIndex )
1571 Если ( bOpened )
1573   Объявляет — const UIOSRuntimeSettings& Settings = *GetDefault<UIOSRuntimeSettings>();
1574   Объявляет — FString BundleIdentifier = Settings.BundleIdentifier.Replace(*gProjectNameText, FApp::GetProjectName());
1575   Записывает в BundleIdentifier значение BundleIdentifier.Replace(TEXT("_"), TEXT(""))
1576   Записывает в CertPath значение FPaths::ConvertRelativePathToFull(OpenFilenames[0])
1577   Ветка препроцессора — #if PLATFORM_MAC
1578     Объявляет — FString CmdExe = TEXT("/bin/sh");
1579     Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.sh"));
1580     Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackagerCLI.dll"));
1581     Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" \"%s\" Install Engine -project \"%s\" -certificate \"%s\" -bundlename \"%s\""), *ScriptPath, *IPPPath, *ProjectPath, *CertPath, *BundleIdentifier);
1582     Ветка препроцессора — #else
1583       Объявляет — FString CmdExe = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.bat"));
1584       Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackager.dll"));
1585       Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" Install Engine -project \"%s\" -certificate \"%s\" -bundlename \"%s\""), *IPPPath, *ProjectPath, *CertPath, *BundleIdentifier);
1587   Записывает в IPPProcess значение MakeShareable(new FMonitoredProcess(CmdExe, CommandLine, false))
1588   Записывает в OutputMessage значение TEXT("")
1589   Вызывает IPPProcess->OnOutput().BindStatic(&OnOutput)
1590   Вызывает IPPProcess->Launch()
1591   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIOSTargetSettingsCustomization::UpdateStatusDelegate), 10.0f)
1592   Если (CertificateInfoSwitcher.IsValid())
1594     Вызывает CertificateInfoSwitcher->SetActiveWidgetIndex(1)
1596   Записывает в RunningIPPProcess значение true
1599 Возвращает FReply::Handled()
```

<a id="sym-949279"></a>

## FIOSTargetSettingsCustomization::OnCertificateRequestClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1602 · function

```
FReply FIOSTargetSettingsCustomization::OnCertificateRequestClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1606

```
1605 Возвращает FReply::Handled()
```

<a id="sym-949280"></a>

## FIOSTargetSettingsCustomization::OnGenerateSSHKey

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1608 · function

```
FReply FIOSTargetSettingsCustomization::OnGenerateSSHKey(bool IsPrimary)
```

AST · строки 1608–1690

```
1611 Объявляет — const UIOSRuntimeSettings& Settings = *GetDefault<UIOSRuntimeSettings>();
1613 Объявляет — FString RemoteServerAddress;
1614 Объявляет — FString RemoteServerPort;
1615 Объявляет — FString RSyncUsername;
1616 Объявляет — int32 colonIndex;
1618 Если (IsPrimary)
1620   Если (Settings.RemoteServerName.FindChar(':', colonIndex))
1622     Записывает в RemoteServerAddress значение Settings.RemoteServerName.Left(colonIndex)
1623     Записывает в RemoteServerPort значение Settings.RemoteServerName.RightChop(colonIndex + 1)
1625   Иначе
1627     Записывает в RemoteServerAddress значение Settings.RemoteServerName
1628     Записывает в RemoteServerPort значение "22"
1630   Записывает в RSyncUsername значение Settings.RSyncUsername
1632 Иначе
1634   Если (Settings.SecondaryRemoteServerName.FindChar(':', colonIndex))
1636     Записывает в RemoteServerAddress значение Settings.SecondaryRemoteServerName.Left(colonIndex)
1637     Записывает в RemoteServerPort значение Settings.SecondaryRemoteServerName.RightChop(colonIndex + 1)
1639   Иначе
1641     Записывает в RemoteServerAddress значение Settings.SecondaryRemoteServerName
1642     Записывает в RemoteServerPort значение "22"
1644   Записывает в RSyncUsername значение Settings.SecondaryRSyncUsername
1647 Объявляет — FString Path = FPlatformMisc::GetEnvironmentVariable(TEXT("APPDATA"));
1648 Объявляет — FString Destination = FString::Printf(TEXT("%s\\Unreal Engine\\UnrealBuildTool\\SSHKeys\\%s\\%s\\RemoteToolChainPrivate.key"), *Path, *RemoteServerAddress, *RSyncUsername);
1649 Если (FPaths::FileExists(Destination))
1651   Объявляет — FString MessagePrompt = FString::Printf(TEXT("An SSH Key already exists.  Do you want to replace this key?"));
1652   Если (FPlatformMisc::MessageBoxExt(EAppMsgType::OkCancel, *MessagePrompt, TEXT("Key Exists")) == EAppReturnType::Cancel)
1654     Возвращает FReply::Handled()
1658 Объявляет — FString CmdExe = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/MakeAndInstallSSHKey.bat"));
1659 Объявляет — FString CwRsyncPath = Settings.CwRsyncInstallPath.Path;
1660 Если (CwRsyncPath.IsEmpty() || !FPaths::DirectoryExists(CwRsyncPath))
1663   Записывает в CwRsyncPath значение FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Extras\\ThirdPartyNotUE\\cwrsync\\bin"))
1666 Если (!FPaths::DirectoryExists(CwRsyncPath))
1668   Вызывает UE_LOGF(LogIOSTargetSettings, Error, "cwRsync is not installed correctly")
1671 Объявляет — FString CygwinPath = TEXT("/cygdrive/") + FString(Path).Replace(TEXT(":"), TEXT("")).Replace(TEXT("\\"), TEXT("/"));
1672 Объявляет — FString EnginePath = FPaths::EngineDir();
1673 Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s/ssh.exe\" %s \"%s\\rsync.exe\" \"%s\" %s \"%s\" \"%s\" \"%s\""), *CwRsyncPath, *RemoteServerPort, *CwRsyncPath, *(Settings.RSyncUsername), *RemoteServerAddress, *Path, *CygwinPath, *EnginePath);
1683 Записывает в OutputMessage значение TEXT("")
1684 Записывает в IPPProcess значение MakeShareable(new FMonitoredProcess(CmdExe, CommandLine, false, false))
1685 Вызывает IPPProcess->Launch()
1686 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIOSTargetSettingsCustomization::UpdateStatusDelegate), 10.0f)
1687 Записывает в RunningIPPProcess значение true
1689 Возвращает FReply::Handled()
```

<a id="sym-949281"></a>

## FIOSTargetSettingsCustomization::GetProvisionStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1692 · function

```
const FSlateBrush * FIOSTargetSettingsCustomization::GetProvisionStatus() const
```

AST · строки 1692–1702

```
1694 Если ( bProvisionInstalled )
1696   Возвращает FAppStyle::GetBrush("Icons.Success")
1698 Иначе
1700   Возвращает FAppStyle::GetBrush("Icons.Error")
```

<a id="sym-949282"></a>

## FIOSTargetSettingsCustomization::GetCertificateStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1704 · function

```
const FSlateBrush * FIOSTargetSettingsCustomization::GetCertificateStatus() const
```

AST · строки 1704–1714

```
1706 Если ( bCertificateInstalled )
1708   Возвращает FAppStyle::GetBrush("Icons.Success")
1710 Иначе
1712   Возвращает FAppStyle::GetBrush("Icons.Error")
```

<a id="sym-949283"></a>

## FIOSTargetSettingsCustomization::UpdateStatusDelegate

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1716 · function

```
bool FIOSTargetSettingsCustomization::UpdateStatusDelegate(float DeltaTime)
```

AST · строки 1716–1734

```
1718 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FIOSTargetSettingsCustomization_UpdateStatusDelegate)
1720 Если (IPPProcess.IsValid())
1722   Если (IPPProcess->Update())
1724     Возвращает true
1726   Объявляет — int RetCode = IPPProcess->GetReturnCode();
1727   Записывает в IPPProcess значение NULL
1728   Вызывает UpdateStatus()
1729   Вызывает UpdateSSHStatus()
1731 Записывает в RunningIPPProcess значение false
1733 Возвращает false
```

<a id="sym-949284"></a>

## FIOSTargetSettingsCustomization::HandleProvisionListGenerateRow

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1736 · function

```
TSharedRef<ITableRow> FIOSTargetSettingsCustomization::HandleProvisionListGenerateRow(ProvisionPtr InProvision,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1736–1742

```
1738 Возвращает SNew(SProvisionListRow, OwnerTable) .Provision(InProvision) .ProvisionList(ProvisionList) .OnProvisionChanged(this, &FIOSTargetSettingsCustomization::HandleProvisionChanged)
```

<a id="sym-949285"></a>

## FIOSTargetSettingsCustomization::HandleProvisionChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1744 · function

```
void FIOSTargetSettingsCustomization::HandleProvisionChanged(FString Provision)
```

AST · строки 1744–1763

```
1746 Объявляет — FText OutText;
1747 Вызывает MobileProvisionProperty->GetValueAsFormattedText(OutText)
1748 Если (OutText.ToString() != Provision)
1750   Вызывает MobileProvisionProperty->SetValueFromFormattedString(Provision)
1752 Вызывает SignCertificateProperty->GetValueAsFormattedText(OutText)
1753 Если (Provision == TEXT("") && OutText.ToString() == TEXT(""))
1755   Записывает в bManuallySelected значение false
1756   Вызывает FilterLists()
1758 Иначе
1758   Если (!bManuallySelected)
1760     Записывает в bManuallySelected значение true
1761     Вызывает FilterLists()
```

<a id="sym-949286"></a>

## FIOSTargetSettingsCustomization::HandleCertificateChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1765 · function

```
void FIOSTargetSettingsCustomization::HandleCertificateChanged(FString Certificate)
```

AST · строки 1765–1784

```
1767 Объявляет — FText OutText;
1768 Вызывает SignCertificateProperty->GetValueAsFormattedText(OutText)
1769 Если (OutText.ToString() != Certificate)
1771   Вызывает SignCertificateProperty->SetValueFromFormattedString(Certificate)
1773 Вызывает MobileProvisionProperty->GetValueAsFormattedText(OutText)
1774 Если (Certificate == TEXT("") && OutText.ToString() == TEXT(""))
1776   Записывает в bManuallySelected значение false
1777   Вызывает FilterLists()
1779 Иначе
1779   Если (!bManuallySelected)
1781     Записывает в bManuallySelected значение true
1782     Вызывает FilterLists()
```

<a id="sym-949287"></a>

## FIOSTargetSettingsCustomization::HandleCertificateListGenerateRow

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1786 · function

```
TSharedRef<ITableRow> FIOSTargetSettingsCustomization::HandleCertificateListGenerateRow(CertificatePtr InCertificate,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1786–1792

```
1788 Возвращает SNew(SCertificateListRow, OwnerTable) .Certificate(InCertificate) .CertificateList(CertificateList) .OnCertificateChanged(this, &FIOSTargetSettingsCustomization::HandleCertificateChanged)
```

<a id="sym-949288"></a>

## FIOSTargetSettingsCustomization::HandleAllProvisionsHyperlinkNavigate

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1794 · function

```
void FIOSTargetSettingsCustomization::HandleAllProvisionsHyperlinkNavigate(bool AllProvisions)
```

AST · строки 1794–1798

```
1796 Записывает в bShowAllProvisions значение AllProvisions
1797 Вызывает FilterLists()
```

<a id="sym-949289"></a>

## FIOSTargetSettingsCustomization::HandleAllCertificatesHyperlinkNavigate

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1800 · function

```
void FIOSTargetSettingsCustomization::HandleAllCertificatesHyperlinkNavigate(bool AllCertificates)
```

AST · строки 1800–1804

```
1802 Записывает в bShowAllCertificates значение AllCertificates
1803 Вызывает FilterLists()
```

<a id="sym-949290"></a>

## FIOSTargetSettingsCustomization::FilterLists

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1806 · function

```
void FIOSTargetSettingsCustomization::FilterLists()
```

AST · строки 1806–1883

```
1808 Вызывает FilteredProvisionList.Reset()
1809 Вызывает FilteredCertificateList.Reset()
1811 Цикл — for (int Index = 0; Index < ProvisionList->Num(); ++Index)
1813   Если (SelectedProvision.Contains((*ProvisionList)[Index]->Name) && SelectedFile.Contains((*ProvisionList)[Index]->FileName) && !bManuallySelected)
1815     Записывает в (*ProvisionList)[Index]->bSelected значение true
1817   Иначе
1819     Записывает в (*ProvisionList)[Index]->bSelected значение false
1821   Если (bShowAllProvisions || (*ProvisionList)[Index]->Status.Contains("VALID"))
1823     Вызывает FilteredProvisionList.Add((*ProvisionList)[Index])
1827 Если (ProvisionList->Num() > 0)
1829   Если (ProvisionInfoSwitcher.IsValid())
1831     Вызывает ProvisionInfoSwitcher->SetActiveWidgetIndex(3)
1833   Если (FilteredProvisionList.Num() == 0 && !bShowAllProvisions)
1835     Вызывает FilteredProvisionList.Append(*ProvisionList)
1838 Иначе
1840   Если (ProvisionInfoSwitcher.IsValid())
1842     Вызывает ProvisionInfoSwitcher->SetActiveWidgetIndex(2)
1846 Цикл — for (int Index = 0; Index < CertificateList->Num(); ++Index)
1848   Если (SelectedCert.Contains((*CertificateList)[Index]->Name) && !bManuallySelected)
1850     Записывает в (*CertificateList)[Index]->bSelected значение true
1852   Иначе
1854     Записывает в (*CertificateList)[Index]->bSelected значение false
1856   Если (bShowAllCertificates || (*CertificateList)[Index]->Status.Contains("VALID"))
1858     Вызывает FilteredCertificateList.Add((*CertificateList)[Index])
1862 Если (CertificateList->Num() > 0)
1864   Если (CertificateInfoSwitcher.IsValid())
1866     Вызывает CertificateInfoSwitcher->SetActiveWidgetIndex(3)
1868   Если (FilteredCertificateList.Num() == 0 && !bShowAllCertificates)
1870     Вызывает FilteredCertificateList.Append(*CertificateList)
1873 Иначе
1875   Если (CertificateInfoSwitcher.IsValid())
1877     Вызывает CertificateInfoSwitcher->SetActiveWidgetIndex(2)
1881 Вызывает CertificateListView->RequestListRefresh()
1882 Вызывает ProvisionListView->RequestListRefresh()
```

<a id="sym-949291"></a>

## FIOSTargetSettingsCustomization::IsImportEnabled

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1885 · function

```
bool FIOSTargetSettingsCustomization::IsImportEnabled() const
```

AST · строки 1885–1888

```
1887 Возвращает !RunningIPPProcess.Get()
```

<a id="sym-949292"></a>

## FIOSTargetSettingsCustomization::IsAutomaticSigningEnabled

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1890 · function

```
bool FIOSTargetSettingsCustomization::IsAutomaticSigningEnabled() const
```

AST · строки 1890–1895

```
1892 Объявляет — bool bAutomaticSigning = false;
1893 Вызывает AutomaticSigningProperty->GetValue(bAutomaticSigning)
1894 Возвращает bAutomaticSigning
```

<a id="sym-949293"></a>

## FIOSTargetSettingsCustomization::OnBundleIdentifierChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1897 · function

```
void FIOSTargetSettingsCustomization::OnBundleIdentifierChanged(const FText & NewText,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1897–1915

```
1899 Если (!IsBundleIdentifierValid(NewText.ToString()))
1901   Вызывает BundleIdTextBox->SetError( LOCTEXT("NameContainsInvalidCharacters", "Identifier may only contain the characters 0-9, A-Z, a-z, period, hyphen, or [PROJECT_NAME]") )
1903 Иначе
1905   Вызывает BundleIdTextBox->SetError(FText::GetEmpty())
1907   Объявляет — FText OutText;
1908   Вызывает InPropertyHandle->GetValueAsFormattedText(OutText)
1909   Если (OutText.ToString() != NewText.ToString())
1911     Вызывает InPropertyHandle->SetValueFromFormattedString( NewText.ToString() )
1912     Вызывает FindRequiredFiles()
```

<a id="sym-949294"></a>

## FIOSTargetSettingsCustomization::OnIOSTeamIDTextChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1917 · function

```
void FIOSTargetSettingsCustomization::OnIOSTeamIDTextChanged(const FText & NewText,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1917–1928

```
1919 Вызывает BundleIdTextBox->SetError(FText::GetEmpty())
1921 Объявляет — FText OutText;
1922 Вызывает InPropertyHandle->GetValueAsFormattedText(OutText)
1923 Если (OutText.ToString() != NewText.ToString())
1925   Вызывает InPropertyHandle->SetValueFromFormattedString(NewText.ToString())
1926   Вызывает FindRequiredFiles()
```

<a id="sym-949295"></a>

## FIOSTargetSettingsCustomization::OnBundleIdentifierTextChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1930 · function

```
void FIOSTargetSettingsCustomization::OnBundleIdentifierTextChanged(const FText & NewText,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1930–1940

```
1932 Если (!IsBundleIdentifierValid(NewText.ToString()))
1934   Вызывает BundleIdTextBox->SetError( LOCTEXT("NameContainsInvalidCharacters", "Identifier may only contain the characters 0-9, A-Z, a-z, period, hyphen, or [PROJECT_NAME]") )
1936 Иначе
1938   Вызывает BundleIdTextBox->SetError(FText::GetEmpty())
```

<a id="sym-949296"></a>

## FIOSTargetSettingsCustomization::IsBundleIdentifierValid

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1942 · function

```
bool FIOSTargetSettingsCustomization::IsBundleIdentifierValid(const FString & inIdentifier)
```

AST · строки 1942–1963

```
1944 Цикл — for(int32 i = 0; i < inIdentifier.Len(); ++i)
1946   Объявляет — TCHAR c = inIdentifier[i];
1948   Если (c == '[')
1950     Если (inIdentifier.Find(gProjectNameText, ESearchCase::CaseSensitive, ESearchDir::FromStart, i) != i)
1952       Возвращает false
1954     Обновляет i операцией += с gProjectNameText.Len()
1956   Иначе
1956     Если ((c < '0' || c > '9') && (c < 'a' || c > 'z') && (c < 'A' || c > 'Z') && c != '.' && c != '-')
1958       Возвращает false
1962 Возвращает true
```

<a id="sym-949297"></a>

## FIOSTargetSettingsCustomization::OnRemoteServerChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1965 · function

```
void FIOSTargetSettingsCustomization::OnRemoteServerChanged(const FText & NewText,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 1965–1975

```
1967 Объявляет — FText OutText;
1968 Вызывает InPropertyHandle->GetValueAsFormattedText(OutText)
1969 Если (OutText.ToString() != NewText.ToString())
1971   Вызывает InPropertyHandle->SetValueFromFormattedString(NewText.ToString())
1972   Записывает в OutputMessage значение TEXT("")
1973   Вызывает UpdateSSHStatus()
```

<a id="sym-949298"></a>

## FIOSTargetSettingsCustomization::GetBundleText

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1977 · function

```
FText FIOSTargetSettingsCustomization::GetBundleText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

AST · строки 1977–1982

```
1979 Объявляет — FText OutText;
1980 Вызывает InPropertyHandle->GetValueAsFormattedText(OutText)
1981 Возвращает OutText
```

<a id="sym-949299"></a>

## FIOSTargetSettingsCustomization::GetIOSTeamIDText

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1984 · function

```
FText FIOSTargetSettingsCustomization::GetIOSTeamIDText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

AST · строки 1984–1989

```
1986 Объявляет — FText OutText;
1987 Вызывает InPropertyHandle->GetValueAsFormattedText(OutText)
1988 Возвращает OutText
```

<a id="sym-949300"></a>

## FIOSTargetSettingsCustomization::OnGetShaderVersionContent

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 1991 · function

```
TSharedRef<SWidget> FIOSTargetSettingsCustomization::OnGetShaderVersionContent()
```

AST · строки 1991–2007

```
1993 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1995 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/IOSRuntimeSettings.EIOSMetalShaderStandard"), EFindObjectFlags::ExactClass);
1997 Цикл — for (int32 i = 0; i < Enum->GetMaxEnumValue(); i++)
1999   Если (Enum->IsValidEnumValue(i) && !Enum->HasMetaData(TEXT("Hidden"), Enum->GetIndexByValue(i)))
2001     Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FIOSTargetSettingsCustomization::SetShaderStandard, i));
2002     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByValue(i), TAttribute<FText>(), FSlateIcon(), ItemAction)
2006 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-949301"></a>

## FIOSTargetSettingsCustomization::GetShaderVersionDesc

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2009 · function

```
FText FIOSTargetSettingsCustomization::GetShaderVersionDesc() const
```

AST · строки 2009–2022

```
2011 Объявляет — uint8 EnumValue;
2012 Вызывает ShaderVersionPropertyHandle->GetValue(EnumValue)
2014 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/IOSRuntimeSettings.EIOSMetalShaderStandard"), EFindObjectFlags::ExactClass);
2016 Если (EnumValue < Enum->GetMaxEnumValue() && Enum->IsValidEnumValue(EnumValue))
2018   Возвращает Enum->GetDisplayNameTextByValue(EnumValue)
2021 Возвращает FText::GetEmpty()
```

<a id="sym-949302"></a>

## FIOSTargetSettingsCustomization::OnGetMinVersionContent

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2024 · function

```
TSharedRef<SWidget> FIOSTargetSettingsCustomization::OnGetMinVersionContent()
```

AST · строки 2024–2040

```
2026 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
2028 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/IOSRuntimeSettings.EIOSVersion"), EFindObjectFlags::ExactClass);
2030 Цикл — for (int32 i = 0; i < Enum->GetMaxEnumValue(); i++)
2032   Если (Enum->IsValidEnumValue(i) && !Enum->HasMetaData(TEXT("Hidden"), Enum->GetIndexByValue(i)))
2034     Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FIOSTargetSettingsCustomization::SetMinVersion, i));
2035     Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByValue(i), TAttribute<FText>(), FSlateIcon(), ItemAction)
2039 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-949303"></a>

## FIOSTargetSettingsCustomization::GetMinVersionDesc

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2042 · function

```
FText FIOSTargetSettingsCustomization::GetMinVersionDesc() const
```

AST · строки 2042–2055

```
2044 Объявляет — uint8 EnumValue;
2045 Вызывает MinOSPropertyHandle->GetValue(EnumValue)
2047 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/IOSRuntimeSettings.EIOSVersion"), EFindObjectFlags::ExactClass);
2049 Если (EnumValue < Enum->GetMaxEnumValue() && Enum->IsValidEnumValue(EnumValue))
2051   Возвращает Enum->GetDisplayNameTextByValue(EnumValue)
2054 Возвращает FText::GetEmpty()
```

<a id="sym-949304"></a>

## FIOSTargetSettingsCustomization::SetShaderStandard

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2057 · function

```
void FIOSTargetSettingsCustomization::SetShaderStandard(int32 Value)
```

AST · строки 2057–2070

```
2059 Объявляет — FPropertyAccess::Result Res = ShaderVersionPropertyHandle->SetValue((uint8)Value);
2060 Вызывает check(Res == FPropertyAccess::Success)
2062 Если (MinOSPropertyHandle.IsValid())
2064   Объявляет — uint8 IOSVersion = (uint8)EIOSVersion::IOS_Minimum;
2065   Если (MinOSPropertyHandle.IsValid())
2067     Вызывает MinOSPropertyHandle->GetValue(IOSVersion)
```

<a id="sym-949305"></a>

## FIOSTargetSettingsCustomization::UpdateShaderStandardWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2072 · function

```
void FIOSTargetSettingsCustomization::UpdateShaderStandardWarning()
```

AST · строки 2072–2078

```
2075 Объявляет — uint8 EnumValue;
2076 Вызывает ShaderVersionPropertyHandle->GetValue(EnumValue)
2077 Вызывает SetShaderStandard(EnumValue)
```

<a id="sym-949306"></a>

## FIOSTargetSettingsCustomization::UpdateOSVersionWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2080 · function

```
void FIOSTargetSettingsCustomization::UpdateOSVersionWarning()
```

AST · строки 2080–2121

```
2082 Объявляет — uint8 EnumValue;
2083 Вызывает MinOSPropertyHandle->GetValue(EnumValue)
2085 Если (MRTPropertyHandle.IsValid() && ShaderVersionPropertyHandle.IsValid() && MinOSPropertyHandle.IsValid())
2087   Объявляет — bool bSM5Enabled = false;
2088   Объявляет — bool bSM6Enabled = false;
2089   Вызывает MRTPropertyHandle->GetValue(bSM5Enabled)
2090   Если (SM6PropertyHandle.IsValid())
2092     Вызывает SM6PropertyHandle->GetValue(bSM6Enabled)
2095   Если (bSM5Enabled || bSM6Enabled)
2097     Если (EnumValue < (uint8)EIOSVersion::IOS_Minimum)
2099       Вызывает SetMinVersion((int32)EIOSVersion::IOS_Minimum)
2102   Иначе
2104     Объявляет — FText Message;
2105     Вызывает IOSVersionWarningTextBox->SetError(Message)
2109 Вызывает IOSVersionWarningTextBox->SetError(TEXT(""))
2112 Объявляет — uint8 ShaderStandard;
2113 Вызывает ShaderVersionPropertyHandle->GetValue(ShaderStandard)
2114 Выбор ветви — switch (ShaderStandard)
2116   Ветка (int32)EIOSMetalShaderStandard::IOSMetalSLStandard_Minimum
2117   Ветка (int32)EIOSMetalShaderStandard::IOSMetalSLStandard_2_4
2118     Если (EnumValue < (uint8)EIOSVersion::IOS_15)
2118       Вызывает IOSVersionWarningTextBox->SetError(TEXT("iOS15 is the Minimum for Metal 2.4"))
2118       Завершает вызов без значения
2119     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-949307"></a>

## FIOSTargetSettingsCustomization::UpdateMetalMobileWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2123 · function

```
void FIOSTargetSettingsCustomization::UpdateMetalMobileWarning()
```

AST · строки 2123–2156

```
2125 Если (MRTPropertyHandle.IsValid() && ShaderVersionPropertyHandle.IsValid() && MinOSPropertyHandle.IsValid())
2127   Объявляет — bool bSM5Enabled = false;
2128   Объявляет — bool bSM6Enabled = false;
2129   Вызывает MRTPropertyHandle->GetValue(bSM5Enabled)
2130   Если (SM6PropertyHandle.IsValid())
2132     Вызывает SM6PropertyHandle->GetValue(bSM6Enabled)
2135   Если (bSM5Enabled || bSM6Enabled)
2137     Объявляет — uint8 EnumValue;
2138     Вызывает MinOSPropertyHandle->GetValue(EnumValue)
2139     Если (EnumValue < (uint8)EIOSVersion::IOS_Minimum)
2141       Вызывает SetMinVersion((int32)EIOSVersion::IOS_Minimum)
2144     Вызывает ShaderVersionPropertyHandle->GetValue(EnumValue)
2145     Если (EnumValue < (int32)EIOSMetalShaderStandard::IOSMetalSLStandard_2_4)
2147       Вызывает SetShaderStandard((int32)EIOSMetalShaderStandard::IOSMetalSLStandard_Minimum)
2150   Иначе
2152     Вызывает UpdateOSVersionWarning()
2153     Вызывает UpdateShaderStandardWarning()
```

<a id="sym-949308"></a>

## FIOSTargetSettingsCustomization::UpdateGLVersionWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2158 · function

```
void FIOSTargetSettingsCustomization::UpdateGLVersionWarning()
```

Передаёт управление UpdateShaderStandardWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2158–2161

```
2160 Вызывает UpdateShaderStandardWarning()
```

<a id="sym-949309"></a>

## FIOSTargetSettingsCustomization::SetMinVersion

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2163 · function

```
void FIOSTargetSettingsCustomization::SetMinVersion(int32 Value)
```

AST · строки 2163–2167

```
2165 Объявляет — FPropertyAccess::Result Res = MinOSPropertyHandle->SetValue((uint8)Value);
2166 Вызывает check(Res == FPropertyAccess::Success)
```

<a id="sym-949310"></a>

## FIOSTargetSettingsCustomization::ShouldShowGenerateButtonForIcon

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.cpp, строка 2169 · function

```
EVisibility FIOSTargetSettingsCustomization::ShouldShowGenerateButtonForIcon(bool bCannotBeGenerated,const FString ImageToCheck) const
```

AST · строки 2169–2179

```
2171 Если (!bCannotBeGenerated && FPlatformFileManager::Get().GetPlatformFile().FileExists(*ImageToCheck))
2173   Возвращает EVisibility::Visible
2175 Иначе
2177   Возвращает EVisibility::Collapsed
```

<a id="sym-949311"></a>

## FIOSTargetSettingsCustomization::~FIOSTargetSettingsCustomization

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 57 · prototype

```
FIOSTargetSettingsCustomization::~FIOSTargetSettingsCustomization()
```

[Разбор связанной реализации](symbols-0950.md#sym-949262)

<a id="sym-949312"></a>

## FIOSTargetSettingsCustomization::MakeInstance

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 60 · prototype

```
TSharedRef<IDetailCustomization> FIOSTargetSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0950.md#sym-949260)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-949313"></a>

## FIOSTargetSettingsCustomization::CustomizeDetails

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 63 · prototype

```
void FIOSTargetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0950.md#sym-949263)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-949314"></a>

## FIOSTargetSettingsCustomization::ShouldShowGenerateButtonForIcon

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 66 · prototype

```
EVisibility FIOSTargetSettingsCustomization::ShouldShowGenerateButtonForIcon(bool bCannotBeGenerated,FString ImageToCheck) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949310)

<a id="sym-949315"></a>

## FIOSTargetSettingsCustomization::FIOSTargetSettingsCustomization

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 117 · prototype

```
FIOSTargetSettingsCustomization::FIOSTargetSettingsCustomization()
```

[Разбор связанной реализации](symbols-0950.md#sym-949261)

<a id="sym-949316"></a>

## FIOSTargetSettingsCustomization::BuildPListSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 119 · prototype

```
void FIOSTargetSettingsCustomization::BuildPListSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0950.md#sym-949268)

<a id="sym-949317"></a>

## FIOSTargetSettingsCustomization::BuildIconSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 120 · prototype

```
void FIOSTargetSettingsCustomization::BuildIconSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0950.md#sym-949271)

<a id="sym-949318"></a>

## FIOSTargetSettingsCustomization::BuildRemoteBuildingSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 121 · prototype

```
void FIOSTargetSettingsCustomization::BuildRemoteBuildingSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0950.md#sym-949269)

<a id="sym-949319"></a>

## FIOSTargetSettingsCustomization::BuildSecondaryRemoteMacBuildingSection

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 122 · prototype

```
void FIOSTargetSettingsCustomization::BuildSecondaryRemoteMacBuildingSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0950.md#sym-949270)

<a id="sym-949320"></a>

## FIOSTargetSettingsCustomization::OpenPlistFolder

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 125 · prototype

```
FReply FIOSTargetSettingsCustomization::OpenPlistFolder()
```

[Разбор связанной реализации](symbols-0950.md#sym-949272)

Комментарий исходника

```
Navigates to the plist in explorer or finder
```

<a id="sym-949321"></a>

## FIOSTargetSettingsCustomization::CopySetupFilesIntoProject

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 128 · prototype

```
void FIOSTargetSettingsCustomization::CopySetupFilesIntoProject()
```

[Разбор связанной реализации](symbols-0950.md#sym-949273)

Комментарий исходника

```
Copies the setup files for the platform into the project
```

<a id="sym-949322"></a>

## FIOSTargetSettingsCustomization::BuildImageRow

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 131 · prototype

```
void FIOSTargetSettingsCustomization::BuildImageRow(class IDetailLayoutBuilder & DetailLayout,class IDetailCategoryBuilder & Category,const struct FPlatformIconInfo & Info,const FVector2D & MaxDisplaySize,bool bIsTVOS=false)
```

[Разбор связанной реализации](symbols-0950.md#sym-949274)

Комментарий исходника

```
Builds an image row
```

<a id="sym-949323"></a>

## FIOSTargetSettingsCustomization::OnInstallProvisionClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 134 · prototype

```
FReply FIOSTargetSettingsCustomization::OnInstallProvisionClicked()
```

[Разбор связанной реализации](symbols-0950.md#sym-949276)

Комментарий исходника

```
Install the provision
```

<a id="sym-949324"></a>

## FIOSTargetSettingsCustomization::OnInstallCertificateClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 137 · prototype

```
FReply FIOSTargetSettingsCustomization::OnInstallCertificateClicked()
```

[Разбор связанной реализации](symbols-0950.md#sym-949278)

Комментарий исходника

```
Install the provision
```

<a id="sym-949325"></a>

## FIOSTargetSettingsCustomization::OnCertificateRequestClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 140 · prototype

```
FReply FIOSTargetSettingsCustomization::OnCertificateRequestClicked()
```

[Разбор связанной реализации](symbols-0950.md#sym-949279)

Комментарий исходника

```
certificate request
```

<a id="sym-949326"></a>

## FIOSTargetSettingsCustomization::OnGenerateImageClicked

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 142 · prototype

```
FReply FIOSTargetSettingsCustomization::OnGenerateImageClicked(const FString SourceImagePath,const FString TargetImagePath,FIntPoint IconRequiredSize)
```

[Разбор связанной реализации](symbols-0950.md#sym-949277)

<a id="sym-949327"></a>

## FIOSTargetSettingsCustomization::OnGenerateSSHKey

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 145 · prototype

```
FReply FIOSTargetSettingsCustomization::OnGenerateSSHKey(bool IsPrimary)
```

[Разбор связанной реализации](symbols-0950.md#sym-949280)

Комментарий исходника

```
ssh key request
```

<a id="sym-949328"></a>

## FIOSTargetSettingsCustomization::GetProvisionStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 148 · prototype

```
const FSlateBrush * FIOSTargetSettingsCustomization::GetProvisionStatus() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949281)

Комментарий исходника

```
Get the image to display for the provision status
```

<a id="sym-949329"></a>

## FIOSTargetSettingsCustomization::GetCertificateStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 151 · prototype

```
const FSlateBrush * FIOSTargetSettingsCustomization::GetCertificateStatus() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949282)

Комментарий исходника

```
Get the image to display for the certificate status
```

<a id="sym-949330"></a>

## FIOSTargetSettingsCustomization::FindRequiredFiles

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 154 · prototype

```
void FIOSTargetSettingsCustomization::FindRequiredFiles()
```

[Разбор связанной реализации](symbols-0950.md#sym-949275)

Комментарий исходника

```
find the installed certificates and provisions
```

<a id="sym-949331"></a>

## FIOSTargetSettingsCustomization::UpdateStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 157 · prototype

```
void FIOSTargetSettingsCustomization::UpdateStatus()
```

[Разбор связанной реализации](symbols-0950.md#sym-949266)

Комментарий исходника

```
Update the provision status
```

<a id="sym-949332"></a>

## FIOSTargetSettingsCustomization::UpdateSSHStatus

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 160 · prototype

```
void FIOSTargetSettingsCustomization::UpdateSSHStatus()
```

[Разбор связанной реализации](symbols-0950.md#sym-949267)

Комментарий исходника

```
Update the ssh key status
```

<a id="sym-949333"></a>

## FIOSTargetSettingsCustomization::UpdateStatusDelegate

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 163 · prototype

```
bool FIOSTargetSettingsCustomization::UpdateStatusDelegate(float delay)
```

[Разбор связанной реализации](symbols-0950.md#sym-949283)

Комментарий исходника

```
status tick delay
```

<a id="sym-949334"></a>

## FIOSTargetSettingsCustomization::HandleProvisionListGenerateRow

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 166 · prototype

```
TSharedRef<ITableRow> FIOSTargetSettingsCustomization::HandleProvisionListGenerateRow(ProvisionPtr Provision,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0950.md#sym-949284)

Комментарий исходника

```
handle provision list generate row
```

<a id="sym-949335"></a>

## FIOSTargetSettingsCustomization::HandleCertificateListGenerateRow

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 169 · prototype

```
TSharedRef<ITableRow> FIOSTargetSettingsCustomization::HandleCertificateListGenerateRow(CertificatePtr Certificate,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0950.md#sym-949287)

Комментарий исходника

```
handle certificate list generate row
```

<a id="sym-949336"></a>

## FIOSTargetSettingsCustomization::HandleAllProvisionsHyperlinkNavigate

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 172 · prototype

```
void FIOSTargetSettingsCustomization::HandleAllProvisionsHyperlinkNavigate(bool AllProvisions)
```

[Разбор связанной реализации](symbols-0950.md#sym-949288)

Комментарий исходника

```
handle which set of provisions to view
```

<a id="sym-949337"></a>

## FIOSTargetSettingsCustomization::HandleAllCertificatesHyperlinkNavigate

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 175 · prototype

```
void FIOSTargetSettingsCustomization::HandleAllCertificatesHyperlinkNavigate(bool AllCertificates)
```

[Разбор связанной реализации](symbols-0950.md#sym-949289)

Комментарий исходника

```
handle which set of provisions to view
```

<a id="sym-949338"></a>

## FIOSTargetSettingsCustomization::FilterLists

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 178 · prototype

```
void FIOSTargetSettingsCustomization::FilterLists()
```

[Разбор связанной реализации](symbols-0950.md#sym-949290)

Комментарий исходника

```
filter the lists based on the settings
```

<a id="sym-949339"></a>

## FIOSTargetSettingsCustomization::IsImportEnabled

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 181 · prototype

```
bool FIOSTargetSettingsCustomization::IsImportEnabled() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949291)

Комментарий исходника

```
returns whether we are importing or not
```

<a id="sym-949340"></a>

## FIOSTargetSettingsCustomization::IsAutomaticSigningEnabled

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 184 · prototype

```
bool FIOSTargetSettingsCustomization::IsAutomaticSigningEnabled() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949292)

Комментарий исходника

```
returns whether we are importing or not
```

<a id="sym-949341"></a>

## FIOSTargetSettingsCustomization::OnBundleIdentifierChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 187 · prototype

```
void FIOSTargetSettingsCustomization::OnBundleIdentifierChanged(const FText & NewText,ETextCommit::Type,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0950.md#sym-949293)

Комментарий исходника

```
updates the bundle identifier if it is valid and checks for a matching provision/certificate
```

<a id="sym-949342"></a>

## FIOSTargetSettingsCustomization::OnBundleIdentifierTextChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 190 · prototype

```
void FIOSTargetSettingsCustomization::OnBundleIdentifierTextChanged(const FText & NewText,ETextCommit::Type,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0950.md#sym-949295)

Комментарий исходника

```
posts an error if the bundle identifier has become invalid
```

<a id="sym-949343"></a>

## FIOSTargetSettingsCustomization::OnIOSTeamIDTextChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 193 · prototype

```
void FIOSTargetSettingsCustomization::OnIOSTeamIDTextChanged(const FText & NewText,ETextCommit::Type,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0950.md#sym-949294)

Комментарий исходника

```
posts an error if the bundle identifier has become invalid
```

<a id="sym-949344"></a>

## FIOSTargetSettingsCustomization::IsBundleIdentifierValid

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 196 · prototype

```
bool FIOSTargetSettingsCustomization::IsBundleIdentifierValid(const FString & inIdentifier)
```

[Разбор связанной реализации](symbols-0950.md#sym-949296)

Комментарий исходника

```
returns true if the given string is a valid bundle identifier
```

<a id="sym-949345"></a>

## FIOSTargetSettingsCustomization::OnRemoteServerChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 199 · prototype

```
void FIOSTargetSettingsCustomization::OnRemoteServerChanged(const FText & NewText,ETextCommit::Type,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0950.md#sym-949297)

Комментарий исходника

```
updates the text in the ini file and checks for a valid provision/certificate
```

<a id="sym-949346"></a>

## FIOSTargetSettingsCustomization::HandleProvisionChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 201 · prototype

```
void FIOSTargetSettingsCustomization::HandleProvisionChanged(FString Provision)
```

[Разбор связанной реализации](symbols-0950.md#sym-949285)

<a id="sym-949347"></a>

## FIOSTargetSettingsCustomization::HandleCertificateChanged

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 203 · prototype

```
void FIOSTargetSettingsCustomization::HandleCertificateChanged(FString Certificate)
```

[Разбор связанной реализации](symbols-0950.md#sym-949286)

<a id="sym-949348"></a>

## FIOSTargetSettingsCustomization::OnGetShaderVersionContent

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 206 · prototype

```
TSharedRef<SWidget> FIOSTargetSettingsCustomization::OnGetShaderVersionContent()
```

[Разбор связанной реализации](symbols-0950.md#sym-949300)

Комментарий исходника

```
Delegate handler to get the list of shader standards
```

<a id="sym-949349"></a>

## FIOSTargetSettingsCustomization::GetShaderVersionDesc

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 209 · prototype

```
FText FIOSTargetSettingsCustomization::GetShaderVersionDesc() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949301)

Комментарий исходника

```
Delegate handler to get the description of the shader standard
```

<a id="sym-949350"></a>

## FIOSTargetSettingsCustomization::OnGetMinVersionContent

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 212 · prototype

```
TSharedRef<SWidget> FIOSTargetSettingsCustomization::OnGetMinVersionContent()
```

[Разбор связанной реализации](symbols-0950.md#sym-949302)

Комментарий исходника

```
Delegate handler to get the list of shader standards
```

<a id="sym-949351"></a>

## FIOSTargetSettingsCustomization::GetMinVersionDesc

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 215 · prototype

```
FText FIOSTargetSettingsCustomization::GetMinVersionDesc() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949303)

Комментарий исходника

```
Delegate handler to get the description of the shader standard
```

<a id="sym-949352"></a>

## FIOSTargetSettingsCustomization::SetShaderStandard

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 217 · prototype

```
void FIOSTargetSettingsCustomization::SetShaderStandard(int32 Value)
```

[Разбор связанной реализации](symbols-0950.md#sym-949304)

<a id="sym-949353"></a>

## FIOSTargetSettingsCustomization::UpdateShaderStandardWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 219 · prototype

```
void FIOSTargetSettingsCustomization::UpdateShaderStandardWarning()
```

[Разбор связанной реализации](symbols-0950.md#sym-949305)

<a id="sym-949354"></a>

## FIOSTargetSettingsCustomization::UpdateOSVersionWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 221 · prototype

```
void FIOSTargetSettingsCustomization::UpdateOSVersionWarning()
```

[Разбор связанной реализации](symbols-0950.md#sym-949306)

<a id="sym-949355"></a>

## FIOSTargetSettingsCustomization::UpdateMetalMobileWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 223 · prototype

```
void FIOSTargetSettingsCustomization::UpdateMetalMobileWarning()
```

[Разбор связанной реализации](symbols-0950.md#sym-949307)

<a id="sym-949356"></a>

## FIOSTargetSettingsCustomization::UpdateGLVersionWarning

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 225 · prototype

```
void FIOSTargetSettingsCustomization::UpdateGLVersionWarning()
```

[Разбор связанной реализации](symbols-0950.md#sym-949308)

<a id="sym-949357"></a>

## FIOSTargetSettingsCustomization::SetMinVersion

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 227 · prototype

```
void FIOSTargetSettingsCustomization::SetMinVersion(int32 Value)
```

[Разбор связанной реализации](symbols-0950.md#sym-949309)

<a id="sym-949358"></a>

## FIOSTargetSettingsCustomization::GetBundleText

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 230 · prototype

```
FText FIOSTargetSettingsCustomization::GetBundleText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949298)

<a id="sym-949359"></a>

## FIOSTargetSettingsCustomization::GetIOSTeamIDText

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 233 · prototype

```
FText FIOSTargetSettingsCustomization::GetIOSTeamIDText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949299)

<a id="sym-949360"></a>

## FIOSTargetSettingsCustomization::OnSelect

Source/Developer/IOS/IOSPlatformEditor/Private/IOSTargetSettingsCustomization.h, строка 236 · prototype

```
void FIOSTargetSettingsCustomization::OnSelect()
```

[Разбор связанной реализации](symbols-0950.md#sym-949264)

Комментарий исходника

```
Module callback for when the iOS settings tab is selected
```

<a id="sym-949361"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCertificateChanged,FString)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCertificateChanged,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-949362"></a>

## SCertificateListRow::SLATE_BEGIN_ARGS

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 31 · function

```
SCertificateListRow::SLATE_BEGIN_ARGS(SCertificateListRow)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-949363"></a>

## SCertificateListRow::Construct

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 44 · function

```
void SCertificateListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 44–51

```
46 Записывает в Certificate значение InArgs._Certificate
47 Записывает в CertificateList значение InArgs._CertificateList
48 Записывает в OnCertificateChanged_Handler значение InArgs._OnCertificateChanged
50 Вызывает SMultiColumnTableRow<CertificatePtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-949364"></a>

## SCertificateListRow::GenerateWidgetForColumn

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 62 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SCertificateListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 62–106

```
64 Если (ColumnName == TEXT("Selected"))
66   Возвращает SNew(SCheckBox) .IsChecked(this, &SCertificateListRow::HandleChecked) .OnCheckStateChanged(this, &SCertificateListRow::HandleCheckStateChanged)
70 Иначе
70   Если (ColumnName == TEXT("Name"))
72     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SCertificateListRow::HandleSelectedColorAndOpacity) .Text(this, &SCertificateListRow::HandleNameText) ]
81   Иначе
81     Если (ColumnName == TEXT("Status"))
83       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SCertificateListRow::HandleStatusTextColorAndOpacity) .Text(this, &SCertificateListRow::HandleStatusTextBlockText) ]
92     Иначе
92       Если (ColumnName == TEXT("Expires"))
94         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SCertificateListRow::HandleSelectedColorAndOpacity) .Text(this, &SCertificateListRow::HandleExpiresText) ]
105 Возвращает SNullWidget::NullWidget
```

<a id="sym-949365"></a>

## SCertificateListRow::HandleNameText

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 112 · function

```
FText SCertificateListRow::HandleNameText() const
```

Возвращает результат FText::FromString с аргументами Certificate->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FText::FromString(Certificate->Name)
```

<a id="sym-949366"></a>

## SCertificateListRow::HandleStatusTextBlockText

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 118 · function

```
FText SCertificateListRow::HandleStatusTextBlockText() const
```

AST · строки 118–125

```
120 Если (Certificate->Status == TEXT("EXPIRED"))
122   Возвращает FText::FromString(TEXT("Expired"))
124 Возвращает FText::FromString(TEXT("Valid"))
```

<a id="sym-949367"></a>

## SCertificateListRow::HandleStatusTextColorAndOpacity

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 128 · function

```
FSlateColor SCertificateListRow::HandleStatusTextColorAndOpacity() const
```

AST · строки 128–139

```
130 Если (Certificate->Status == TEXT("EXPIRED"))
132   Возвращает FSlateColor(FLinearColor(1.0f, 0.0f, 0.0f))
134 Иначе
134   Если (Certificate->bSelected)
136     Возвращает FSlateColor(FLinearColor(0.0f, 1.0f, 0.0f))
138 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))
```

<a id="sym-949368"></a>

## SCertificateListRow::HandleSelectedColorAndOpacity

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 142 · function

```
FSlateColor SCertificateListRow::HandleSelectedColorAndOpacity() const
```

AST · строки 142–149

```
144 Если (Certificate->bSelected)
146   Возвращает FSlateColor(FLinearColor(0.0f, 1.0f, 0.0f))
148 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))
```

<a id="sym-949369"></a>

## SCertificateListRow::HandleExpiresText

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 152 · function

```
FText SCertificateListRow::HandleExpiresText() const
```

Возвращает результат FText::FromString с аргументами Certificate->Expires. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FText::FromString(Certificate->Expires)
```

<a id="sym-949370"></a>

## SCertificateListRow::HandleChecked

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 157 · function

```
ECheckBoxState SCertificateListRow::HandleChecked() const
```

Выбирает возвращаемое выражение по условию Certificate->bManuallySelected. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 157–160

```
159 Возвращает Certificate->bManuallySelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-949371"></a>

## SCertificateListRow::HandleCheckStateChanged

Source/Developer/IOS/IOSPlatformEditor/Private/SCertificateListRow.h, строка 162 · function

```
void SCertificateListRow::HandleCheckStateChanged(ECheckBoxState InState)
```

AST · строки 162–180

```
164 Записывает в Certificate->bManuallySelected значение InState == ECheckBoxState::Checked
167 Если (OnCertificateChanged_Handler.IsBound())
169   Вызывает OnCertificateChanged_Handler.Execute(Certificate->bManuallySelected ? Certificate->Name : "")
173 Цикл — for (int32 Idx = 0; Idx < CertificateList->Num(); ++Idx)
175   Если ((*CertificateList)[Idx] != Certificate && (*CertificateList)[Idx]->bManuallySelected)
177     Записывает в (*CertificateList)[Idx]->bManuallySelected значение false
```

<a id="sym-949372"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnProvisionChanged,FString)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProvisionChanged,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-949373"></a>

## SProvisionListRow::SLATE_BEGIN_ARGS

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 36 · function

```
SProvisionListRow::SLATE_BEGIN_ARGS(SProvisionListRow)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-949374"></a>

## SProvisionListRow::Construct

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 49 · function

```
void SProvisionListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 49–74

```
51 Записывает в Provision значение InArgs._Provision
52 Записывает в ProvisionList значение InArgs._ProvisionList
53 Записывает в OnProvisionChanged_Handler значение InArgs._OnProvisionChanged
55 Вызывает SMultiColumnTableRow<ProvisionPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
58 Если (!bInitialized)
60   Записывает в ProvisionCheckBoxStyle значение FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::CheckBox) .SetUncheckedImage( FSlateNoResource() ) .SetUncheckedHoveredImage( FSlateNoResource() ) .SetUncheckedPressedImage( FSlateNoResource() ) .SetCheckedImage( IMAGE_BRUSH( "Automation/Success", FVector2D(16.0f, 16.0f) ) ) .SetCheckedHoveredImage( IMAGE_BRUSH( "Automation/Success", FVector2D(16.0f, 16.0f), FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetCheckedPressedImage( IMAGE_BRUSH( "Automation/Success", FVector2D(16.0f, 16.0f) ) ) .SetUndeterminedImage(FSlateNoResource() ) .SetUndeterminedHoveredImage( FSlateNoResource() ) .SetUndeterminedPressedImage( FSlateNoResource() )
72   Записывает в bInitialized значение true
```

<a id="sym-949375"></a>

## SProvisionListRow::GenerateWidgetForColumn

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 85 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SProvisionListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 85–140

```
87 Если (ColumnName == TEXT("Selected"))
89   Возвращает SNew(SCheckBox) .IsChecked(this, &SProvisionListRow::HandleChecked) .OnCheckStateChanged(this, &SProvisionListRow::HandleCheckStateChanged)
93 Иначе
93   Если (ColumnName == TEXT("Name"))
95     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SProvisionListRow::HandleSelectedColorAndOpacity) .Text(this, &SProvisionListRow::HandleNameText) ]
104   Иначе
104     Если (ColumnName == TEXT("File"))
106       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SProvisionListRow::HandleSelectedColorAndOpacity) .Text(this, &SProvisionListRow::HandleFileText) ]
115     Иначе
115       Если (ColumnName == TEXT("Status"))
117         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(this, &SProvisionListRow::HandleStatusTextColorAndOpacity) .Text(this, &SProvisionListRow::HandleStatusTextBlockText) ]
126       Иначе
126         Если (ColumnName == TEXT("Distribution"))
128           Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SProvisionListRow::HandleDistribution) .Style(&ProvisionCheckBoxStyle) ]
139 Возвращает SNullWidget::NullWidget
```

<a id="sym-949376"></a>

## SProvisionListRow::HandleNameText

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 147 · function

```
FText SProvisionListRow::HandleNameText() const
```

Возвращает результат FText::FromString с аргументами Provision->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FText::FromString(Provision->Name)
```

<a id="sym-949377"></a>

## SProvisionListRow::HandleFileText

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 153 · function

```
FText SProvisionListRow::HandleFileText() const
```

Возвращает результат FText::FromString с аргументами Provision->FileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FText::FromString(Provision->FileName)
```

<a id="sym-949378"></a>

## SProvisionListRow::HandleStatusTextBlockText

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 159 · function

```
FText SProvisionListRow::HandleStatusTextBlockText() const
```

AST · строки 159–174

```
161 Если (Provision->Status == TEXT("NO_MATCH"))
163   Возвращает FText::FromString(TEXT("Identifier Not Matched"))
165 Иначе
165   Если (Provision->Status == TEXT("NO_CERT"))
167     Возвращает FText::FromString(TEXT("No Valid Certificate Found"))
169   Иначе
169     Если (Provision->Status == TEXT("EXPIRED"))
171       Возвращает FText::FromString(TEXT("Expired"))
173 Возвращает FText::FromString(TEXT("Valid"))
```

<a id="sym-949379"></a>

## SProvisionListRow::HandleStatusTextColorAndOpacity

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 177 · function

```
FSlateColor SProvisionListRow::HandleStatusTextColorAndOpacity() const
```

AST · строки 177–192

```
179 Если (Provision->Status == TEXT("NO_MATCH"))
181   Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 0.0f))
183 Иначе
183   Если (Provision->Status == TEXT("NO_CERT") || Provision->Status == TEXT("EXPIRED"))
185     Возвращает FSlateColor(FLinearColor(1.0f, 0.0f, 0.0f))
187   Иначе
187     Если (Provision->bSelected)
189       Возвращает FSlateColor(FLinearColor(0.0f, 1.0f, 0.0f))
191 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))
```

<a id="sym-949380"></a>

## SProvisionListRow::HandleSelectedColorAndOpacity

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 195 · function

```
FSlateColor SProvisionListRow::HandleSelectedColorAndOpacity() const
```

AST · строки 195–202

```
197 Если (Provision->bSelected)
199   Возвращает FSlateColor(FLinearColor(0.0f, 1.0f, 0.0f))
201 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f))
```

<a id="sym-949381"></a>

## SProvisionListRow::HandleDistribution

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 205 · function

```
ECheckBoxState SProvisionListRow::HandleDistribution() const
```

Выбирает возвращаемое выражение по условию Provision->bDistribution. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 205–208

```
207 Возвращает Provision->bDistribution ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-949382"></a>

## SProvisionListRow::HandleChecked

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 210 · function

```
ECheckBoxState SProvisionListRow::HandleChecked() const
```

Выбирает возвращаемое выражение по условию Provision->bManuallySelected. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 210–213

```
212 Возвращает Provision->bManuallySelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-949383"></a>

## SProvisionListRow::HandleCheckStateChanged

Source/Developer/IOS/IOSPlatformEditor/Private/SProvisionListRow.h, строка 215 · function

```
void SProvisionListRow::HandleCheckStateChanged(ECheckBoxState InState)
```

AST · строки 215–233

```
217 Записывает в Provision->bManuallySelected значение InState == ECheckBoxState::Checked
220 Если (OnProvisionChanged_Handler.IsBound())
222   Вызывает OnProvisionChanged_Handler.Execute(Provision->bManuallySelected ? Provision->FileName : "")
226 Цикл — for (int32 Idx = 0; Idx < ProvisionList->Num(); ++Idx)
228   Если ((*ProvisionList)[Idx] != Provision && (*ProvisionList)[Idx]->bManuallySelected)
230     Записывает в (*ProvisionList)[Idx]->bManuallySelected значение false
```

<a id="sym-949384"></a>

## FIOSTargetPlatformModule::GetTargetPlatforms

Source/Developer/IOS/IOSTargetPlatform/Private/IOSTargetPlatformModule.cpp, строка 14 · function

```
void FIOSTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-949385"></a>

## FIOSTargetPlatformModule::GetTargetPlatforms

Source/Developer/IOS/IOSTargetPlatform/Private/IOSTargetPlatformModule.cpp, строка 18 · function

```
void FIOSTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 18–24

```
20 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
22   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-949386"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/IOSTargetPlatform/Private/IOSTargetPlatformModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FIOSTargetPlatformModule,IOSTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949387"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIOSDeviceHelper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-949388"></a>

## StringifyDeviceConnection

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 20 · function

```
const FString StringifyDeviceConnection(EDeviceConnectionInterface Interface)
```

AST · строки 20–40

```
22 Выбор ветви — switch(Interface)
24   Ветка EDeviceConnectionInterface::NoValue
25     Возвращает TEXT("NoValue")
27   Ветка EDeviceConnectionInterface::Network
28     Возвращает TEXT("Network")
30   Ветка EDeviceConnectionInterface::USB
31     Возвращает TEXT("USB")
33   Ветка EDeviceConnectionInterface::Simulator
34     Возвращает TEXT("Simulator")
36   Ветка default
37     Вызывает UE_LOGF(LogIOSDeviceHelper, Warning, "Unknown EDeviceConnectionInterface type:%d", Interface)
38     Возвращает TEXT("NoValue")
```

<a id="sym-949389"></a>

## FIOSDeviceHelper::GetLibIMobileDevices

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 42 · function

```
TArray<FLibIMobileDevice> FIOSDeviceHelper::GetLibIMobileDevices()
```

AST · строки 42–154

```
44 Объявляет — FString OutStdOut;
45 Объявляет — FString OutStdErr;
46 Объявляет — FString LibimobileDeviceId = GetLibImobileDeviceExe("idevice_id");
47 Объявляет — int ReturnCode;
49 Вызывает FPlatformProcess::ExecProcess(*LibimobileDeviceId, TEXT(""), &ReturnCode, &OutStdOut, &OutStdErr, NULL, true)
52 Объявляет — TArray<FLibIMobileDevice> ToReturn;
54 Объявляет — TArray<FString> OngoingDeviceIds;
56 Вызывает OutStdOut.ParseIntoArray(OngoingDeviceIds, TEXT("\n"), true)
57 Объявляет — TArray<FString> DeviceStrings;
58 Цикл — for (int32 StringIndex = 0; StringIndex < OngoingDeviceIds.Num(); ++StringIndex)
60   Объявляет — const FString& DeviceUDID = OngoingDeviceIds[StringIndex];
61   Объявляет — EDeviceConnectionInterface OngoingDeviceInterface = EDeviceConnectionInterface::NoValue;
63   Объявляет — FString OutStdOutInfo;
64   Объявляет — FString OutStdErrInfo;
65   Объявляет — FString LibimobileDeviceInfo = GetLibImobileDeviceExe("ideviceinfo");
66   Объявляет — int ReturnCodeInfo;
67   Объявляет — FString Arguments;
69   Если (OngoingDeviceIds[StringIndex].Contains("USB"))
71     Записывает в OngoingDeviceInterface значение EDeviceConnectionInterface::USB
73   Иначе
73     Если (OngoingDeviceIds[StringIndex].Contains("Network"))
75       Записывает в OngoingDeviceInterface значение EDeviceConnectionInterface::Network
77   Вызывает OngoingDeviceIds[StringIndex].Split(TEXT(" "), &OngoingDeviceIds[StringIndex], nullptr, ESearchCase::CaseSensitive, ESearchDir::FromStart)
79   Если (OngoingDeviceInterface == EDeviceConnectionInterface::USB)
81     Записывает в Arguments значение "-u " + DeviceUDID
83   Иначе
83     Если (OngoingDeviceInterface == EDeviceConnectionInterface::Network)
85       Записывает в Arguments значение "-n -u " + DeviceUDID
88   Вызывает FPlatformProcess::ExecProcess(*LibimobileDeviceInfo, *Arguments, &ReturnCodeInfo, &OutStdOutInfo, &OutStdErrInfo, NULL, true)
90   Объявляет — FLibIMobileDevice ToAdd;
94   Если (OutStdErrInfo.Contains("ERROR: "))
96     Если (OutStdErrInfo.Contains("Could not connect to lockdownd"))
99       Объявляет — FString LibimobileDevicePair = GetLibImobileDeviceExe("idevicepair");
100       Объявляет — FString PairArguments = "-u " + DeviceUDID + " pair";
101       Вызывает FPlatformProcess::ExecProcess(*LibimobileDevicePair, *PairArguments, &ReturnCodeInfo, &OutStdOutInfo, &OutStdErrInfo, NULL, true)
103     Иначе
105       Вызывает UE_LOGF(LogIOSDeviceHelper, Warning, "Libimobile call failed : %ls", *OutStdErrInfo)
107     Вызывает OutStdOutInfo.Empty()
108     Вызывает OutStdErrInfo.Empty()
109     Записывает в ToAdd.IsAuthorized значение false
111   Иначе
113     Записывает в ToAdd.IsAuthorized значение true
117   Объявляет — FString DeviceName;
118   Вызывает OutStdOutInfo.Split(TEXT("DeviceName: "), nullptr, &DeviceName, ESearchCase::CaseSensitive, ESearchDir::FromStart)
119   Вызывает DeviceName.Split(LINE_TERMINATOR, &DeviceName, nullptr, ESearchCase::CaseSensitive, ESearchDir::FromStart)
120   Если (!ToAdd.IsAuthorized)
122     Записывает в DeviceName значение LOCTEXT("IosTvosUnauthorizedDevice", "iOS / tvOS (Unauthorized)").ToString()
124   Иначе
126     Если (OngoingDeviceInterface == EDeviceConnectionInterface::Network)
128       Обновляет DeviceName операцией += с " [Wifi]"
132   Объявляет — FString ProductType;
133   Вызывает OutStdOutInfo.Split(TEXT("ProductType: "), nullptr, &ProductType, ESearchCase::CaseSensitive, ESearchDir::FromStart)
134   Вызывает ProductType.Split(LINE_TERMINATOR, &ProductType, nullptr, ESearchCase::CaseSensitive, ESearchDir::FromStart)
136   Объявляет — FString OSVersion;
137   Вызывает OutStdOutInfo.Split(TEXT("ProductVersion: "), nullptr, &OSVersion, ESearchCase::CaseSensitive, ESearchDir::FromStart)
138   Вызывает OSVersion.Split(LINE_TERMINATOR, &OSVersion, nullptr, ESearchCase::CaseSensitive, ESearchDir::FromStart)
140   Объявляет — FString DeviceID = FString::Printf(TEXT("%s@%s"), ProductType.Contains(TEXT("AppleTV")) ? TEXT("TVOS") : TEXT("IOS"), *DeviceUDID);
144   Записывает в ToAdd.DeviceID значение DeviceID
145   Записывает в ToAdd.DeviceUDID значение DeviceUDID
146   Записывает в ToAdd.DeviceName значение DeviceName
147   Записывает в ToAdd.DeviceType значение ProductType
148   Записывает в ToAdd.DeviceOSVersion значение OSVersion
149   Записывает в ToAdd.DeviceInterface значение OngoingDeviceInterface
150   Записывает в ToAdd.IsDealtWith значение false
151   Вызывает ToReturn.Add(ToAdd)
153 Возвращает ToReturn
```

<a id="sym-949390"></a>

## GetLocalMacDevices

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 160 · function

```
TArray<FLibIMobileDevice> GetLocalMacDevices()
```

AST · строки 160–185

```
162 Объявляет — TArray<FLibIMobileDevice> ToReturn;
164 Объявляет — FLibIMobileDevice ToAdd;
165 Записывает в ToAdd.IsAuthorized значение true
166 Записывает в ToAdd.DeviceOSVersion значение TEXT("99.99")
167 Записывает в ToAdd.DeviceUDID значение FIOSDeviceHelper::LocalMacDummyUUID
168 Записывает в ToAdd.DeviceType значение TEXT("iOSAppOnMac")
169 Объявляет — bool bSupportsIPad = true;
170 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsIPad"), bSupportsIPad, GEngineIni)
171 Если (bSupportsIPad)
173   Записывает в ToAdd.DeviceName значение TEXT("My Mac (Designed for iPad)")
175 Иначе
177   Записывает в ToAdd.DeviceName значение TEXT("My Mac (Designed for iPhone)")
179 Записывает в ToAdd.DeviceID значение FString::Printf(TEXT("IOS@%s"), *ToAdd.DeviceUDID)
180 Записывает в ToAdd.DeviceInterface значение EDeviceConnectionInterface::NoValue
182 Вызывает ToReturn.Add(ToAdd)
184 Возвращает ToReturn
```

<a id="sym-949391"></a>

## FIOSDevice::FIOSDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 190 · function

```
FIOSDevice::FIOSDevice(FString InID,FString InName,EDeviceConnectionInterface InConnectionType)
```

AST · строки 190–195

```
191 Инициализирует — : UDID(InID) , Name(InName) , ConnectionType(InConnectionType)
194 Пустое тело функции.
```

<a id="sym-949392"></a>

## FIOSDevice::~FIOSDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 197 · function

```
FIOSDevice::~FIOSDevice()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-949393"></a>

## FIOSDevice::SerialNumber

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 201 · function

```
FString FIOSDevice::SerialNumber() const
```

AST · строки 201–204

```
203 Возвращает UDID
```

<a id="sym-949394"></a>

## FIOSDevice::ConnectionInterface

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 206 · function

```
EDeviceConnectionInterface FIOSDevice::ConnectionInterface() const
```

AST · строки 206–209

```
208 Возвращает ConnectionType
```

<a id="sym-949395"></a>

## FDeviceQueryTask::FDeviceQueryTask

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 228 · function

```
FDeviceQueryTask::FDeviceQueryTask()
```

AST · строки 228–232

```
229 Инициализирует — : Stopping(false) , bCheckDevices(true) , RetryQuery(5)
232 Пустое тело функции.
```

<a id="sym-949396"></a>

## FDeviceQueryTask::Init

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 234 · function

```
bool FDeviceQueryTask::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–237

```
236 Возвращает true
```

<a id="sym-949397"></a>

## FDeviceQueryTask::Run

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 239 · function

```
uint32 FDeviceQueryTask::Run()
```

AST с фрагментами · строки 239–295

```
241 Объявляет — int32 RecheckRateInt = 10;
242 Вызывает GConfig->GetInt(TEXT("DeviceDiscovery"), TEXT("AppleRescanRate"), RecheckRateInt, GEditorIni)
243 Цикл с условием — while (!Stopping)
245   Если (IsEngineExitRequested())
247     Выходит из ближайшего цикла или switch — break;
249   Если (GetTargetPlatformManager())
251     Объявляет — FString OutTutorialPath;
252     Объявляет — const ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(TEXT("IOS"));
253     Если (Platform)
255       Если (Platform->IsSdkInstalled(false, OutTutorialPath))
257         Выходит из ближайшего цикла или switch — break;
260     Вызывает Enable(false)
261     Возвращает 0
263   Иначе
265     Вызывает FPlatformProcess::Sleep(1.0f)
269 Записывает в bCheckDevices значение true
270 Объявляет — float RecheckRate = static_cast<float>(RecheckRateInt);
271 Объявляет — double StartTime = FPlatformTime::Seconds();
272 Цикл с условием — while (!Stopping)
274   Если (IsEngineExitRequested())
276     Выходит из ближайшего цикла или switch — break;
278   Если (bCheckDevices)
280     Ветка препроцессора — #if WITH_EDITOR
282       Если (!IsRunningCommandlet())
282         Операция — 
285     Вызывает QueryDevices()
289   Объявляет — float TimeDelta = FPlatformTime::Seconds() - StartTime;
290   Вызывает FPlatformProcess::Sleep(FMath::Clamp((RecheckRate-TimeDelta), 0, RecheckRate))
291   Записывает в StartTime значение FPlatformTime::Seconds()
294 Возвращает 0
```

<a id="sym-949398"></a>

## FDeviceQueryTask::Stop

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 297 · function

```
void FDeviceQueryTask::Stop()
```

Выполняет присваивание Stopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 297–300

```
299 Записывает в Stopping значение true
```

<a id="sym-949399"></a>

## FDeviceQueryTask::Exit

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 302 · function

```
void FDeviceQueryTask::Exit()
```

AST · строки 302–303

```
303 Пустое тело функции.
```

<a id="sym-949400"></a>

## FDeviceQueryTask::OnDeviceNotification

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 305 · function

```
FDeviceNotification & FDeviceQueryTask::OnDeviceNotification()
```

Границы Ctags · строки 305–308

```
307 Возвращает DeviceNotification
```

<a id="sym-949401"></a>

## FDeviceQueryTask::Enable

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 310 · function

```
void FDeviceQueryTask::Enable(bool bInCheckDevices)
```

Выполняет присваивание bCheckDevices из bInCheckDevices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–313

```
312 Записывает в bCheckDevices значение bInCheckDevices
```

<a id="sym-949402"></a>

## FDeviceQueryTask::NotifyDeviceChange

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 317 · function

```
void FDeviceQueryTask::NotifyDeviceChange(FLibIMobileDevice & Device,bool bAdd)
```

AST · строки 317–343

```
319 Объявляет — FDeviceNotificationCallbackInformation CallbackInfo;
321 Если (bAdd)
323   Записывает в CallbackInfo.DeviceID значение Device.DeviceID
324   Записывает в CallbackInfo.DeviceName значение Device.DeviceName
325   Записывает в CallbackInfo.DeviceUDID значение Device.DeviceUDID
326   Записывает в CallbackInfo.DeviceInterface значение Device.DeviceInterface
327   Записывает в CallbackInfo.ProductType значение Device.DeviceType
328   Записывает в CallbackInfo.DeviceOSVersion значение Device.DeviceOSVersion
329   Записывает в CallbackInfo.msgType значение 1
330   Записывает в CallbackInfo.IsAuthorized значение Device.IsAuthorized
332 Иначе
334   Записывает в CallbackInfo.DeviceID значение Device.DeviceID
335   Записывает в CallbackInfo.DeviceName значение Device.DeviceName
336   Записывает в CallbackInfo.DeviceUDID значение Device.DeviceUDID
337   Записывает в CallbackInfo.DeviceInterface значение Device.DeviceInterface
338   Записывает в CallbackInfo.msgType значение 2
339   Вызывает DeviceNotification.Broadcast(&CallbackInfo)
342 Вызывает DeviceNotification.Broadcast(&CallbackInfo)
```

<a id="sym-949403"></a>

## FDeviceQueryTask::QueryDevices

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 345 · function

```
void FDeviceQueryTask::QueryDevices()
```

AST · строки 345–438

```
347 Объявляет — bool HasOtherDevices = false;
348 Объявляет — bool HasDevices = true;
350 Ветка препроцессора — #if PLATFORM_MAC_ARM64
352   Объявляет — TArray<FLibIMobileDevice> ParsedDevices = GetLocalMacDevices();
353   Записывает в HasOtherDevices значение true
354   Ветка препроцессора — #else
355     Объявляет — TArray<FLibIMobileDevice> ParsedDevices;
358 Объявляет — FString LibimobileDeviceId = GetLibImobileDeviceExe("idevice_id");
359 Если (LibimobileDeviceId.Len() == 0)
361   Вызывает UE_LOGF(LogIOSDeviceHelper, Warning, "idevice_id (iOS device detection) executable missing. Turning off iOS/tvOS device detection.")
362   Записывает в HasDevices значение false
363   Вызывает Enable(false)
364   Если (!HasOtherDevices)
366     Завершает вызов без значения
371 Если (HasDevices)
373   Объявляет — FString OutStdOut;
374   Объявляет — FString OutStdErr;
375   Объявляет — int ReturnCode;
376   Вызывает FPlatformProcess::ExecProcess(*LibimobileDeviceId, TEXT(""), &ReturnCode, &OutStdOut, &OutStdErr, NULL, true)
377   Если (OutStdOut.Len() == 0)
379     Операция — RetryQuery--
380     Если (RetryQuery < 0)
382       Вызывает UE_LOGF(LogIOSDeviceHelper, Verbose, "IOS device listing is disabled for 1 minute (too many failed attempts)!")
383       Вызывает Enable(false)
385     Перебор — for (FLibIMobileDevice device : CachedDevices)
387       Вызывает NotifyDeviceChange(device, false)
389     Вызывает CachedDevices.Empty()
390     Записывает в HasDevices значение false
391     Если (!HasOtherDevices)
393       Завершает вызов без значения
396   Записывает в RetryQuery значение 5
399 Если (HasDevices)
401   Вызывает ParsedDevices.Append(FIOSDeviceHelper::GetLibIMobileDevices())
404 Цикл — for (int32 Index = 0; Index < ParsedDevices.Num(); ++Index)
406   Объявляет — FLibIMobileDevice *Found = CachedDevices.FindByPredicate( [&](FLibIMobileDevice Element) { return (Element.DeviceUDID == ParsedDevices[Index].DeviceUDID && Element.DeviceInterface == ParsedDevices[Index].DeviceInterface); });
412   Если (Found != nullptr)
414     Если (Found->IsAuthorized != ParsedDevices[Index].IsAuthorized)
416       Вызывает NotifyDeviceChange(ParsedDevices[Index], false)
417       Вызывает NotifyDeviceChange(ParsedDevices[Index], true)
419     Записывает в Found->IsDealtWith значение true
421   Иначе
423     Вызывает NotifyDeviceChange(ParsedDevices[Index], true)
428 Цикл — for (int32 Index = 0; Index < CachedDevices.Num(); ++Index)
430   Если (!CachedDevices[Index].IsDealtWith)
432     Вызывает NotifyDeviceChange(CachedDevices[Index], false)
436 Вызывает CachedDevices.Empty()
437 Записывает в CachedDevices значение ParsedDevices
```

<a id="sym-949404"></a>

## FDeviceQueryTask::QueryDevices::__anona7fa59440102

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 408 · function

```
FDeviceQueryTask::QueryDevices::__anona7fa59440102(FLibIMobileDevice Element)
```

Лямбда AST · строки 408–411

```
407 Захват лямбды — [&]
409 Возвращает (Element.DeviceUDID == ParsedDevices[Index].DeviceUDID && Element.DeviceInterface == ParsedDevices[Index].DeviceInterface)
```

<a id="sym-949405"></a>

## FIOSDeviceHelper::MessageTickDelegate

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 455 · function

```
bool FIOSDeviceHelper::MessageTickDelegate(float DeltaTime)
```

AST · строки 455–467

```
457 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FIOSDeviceHelper_MessageTickDelegate)
459 Цикл — for (int Index = 0; Index < NotificationMessages.Num(); ++Index)
461   Объявляет — FDeviceNotificationCallbackInformation cbi = NotificationMessages[Index];
462   Вызывает FIOSDeviceHelper::DeviceCallback(&cbi)
464 Вызывает NotificationMessages.Empty()
466 Возвращает true
```

<a id="sym-949406"></a>

## FIOSDeviceHelper::Initialize

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 469 · function

```
void FIOSDeviceHelper::Initialize(bool bIsTVOS)
```

AST · строки 469–489

```
471 Если (!bIsTVOS)
474   Записывает в TickDelegate значение FTickerDelegate::CreateStatic(MessageTickDelegate)
475   Вызывает FTSTicker::GetCoreTicker().AddTicker(TickDelegate, 5.0f)
478   Записывает в QueryTask значение new FDeviceQueryTask()
479   Вызывает QueryTask->OnDeviceNotification().AddStatic(FIOSDeviceHelper::DeviceCallback)
481   Объявляет — static int32 QueryTaskCount = 1;
482   Если (QueryTaskCount == 1)
485     Объявляет — ISocketSubsystem* SSS = ISocketSubsystem::Get();
486     Записывает в QueryThread значение FRunnableThread::Create(QueryTask, *FString::Printf(TEXT("FIOSDeviceHelper.QueryTask_%d"), QueryTaskCount++), 128 * 1024, TPri_Normal)
```

<a id="sym-949407"></a>

## FIOSDeviceHelper::DeviceCallback

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 491 · function

```
void FIOSDeviceHelper::DeviceCallback(void * CallbackInfo)
```

AST · строки 491–512

```
493 Объявляет — struct FDeviceNotificationCallbackInformation* cbi = (FDeviceNotificationCallbackInformation*)CallbackInfo;
495 Если (!IsInGameThread())
497   Вызывает NotificationMessages.Add(*cbi)
499 Иначе
501   Выбор ветви — switch(cbi->msgType)
503     Ветка 1
504       Вызывает FIOSDeviceHelper::DoDeviceConnect(CallbackInfo)
505       Выходит из ближайшего цикла или switch — break;
507     Ветка 2
508       Вызывает FIOSDeviceHelper::DoDeviceDisconnect(CallbackInfo)
509       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-949408"></a>

## FIOSDeviceHelper::DoDeviceConnect

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 514 · function

```
void FIOSDeviceHelper::DoDeviceConnect(void * CallbackInfo)
```

AST · строки 514–537

```
517 Объявляет — struct FDeviceNotificationCallbackInformation* cbi = (FDeviceNotificationCallbackInformation*)CallbackInfo;
518 Объявляет — FIOSDevice* Device = new FIOSDevice(cbi->DeviceUDID, cbi->DeviceName, cbi->DeviceInterface);
521 Объявляет — FIOSLaunchDaemonPong Event;
522 Записывает в Event.DeviceID значение cbi->DeviceID
523 Записывает в Event.DeviceUDID значение cbi->DeviceUDID
524 Записывает в Event.DeviceName значение cbi->DeviceName
525 Записывает в Event.DeviceType значение cbi->ProductType
526 Записывает в Event.DeviceOSVersion значение cbi->DeviceOSVersion
527 Записывает в Event.DeviceModelId значение cbi->ProductType
528 Записывает в Event.DeviceConnectionType значение StringifyDeviceConnection(cbi->DeviceInterface)
529 Записывает в Event.bIsAuthorized значение cbi->IsAuthorized
530 Записывает в Event.bCanReboot значение false
531 Записывает в Event.bCanPowerOn значение false
532 Записывает в Event.bCanPowerOff значение false
533 Вызывает FIOSDeviceHelper::OnDeviceConnected().Broadcast(Event)
536 Вызывает ConnectedDevices.Add(Device, Event)
```

<a id="sym-949409"></a>

## FIOSDeviceHelper::DoDeviceDisconnect

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 539 · function

```
void FIOSDeviceHelper::DoDeviceDisconnect(void * CallbackInfo)
```

AST · строки 539–564

```
541 Объявляет — struct FDeviceNotificationCallbackInformation* cbi = (FDeviceNotificationCallbackInformation*)CallbackInfo;
542 Объявляет — FIOSDevice* device = NULL;
543 Цикл — for (auto DeviceIterator = ConnectedDevices.CreateIterator(); DeviceIterator; ++DeviceIterator)
545   Если (DeviceIterator.Key()->SerialNumber() == cbi->DeviceUDID && DeviceIterator.Key()->ConnectionInterface() == cbi->DeviceInterface)
548     Записывает в device значение DeviceIterator.Key()
549     Выходит из ближайшего цикла или switch — break;
553 Если (device != NULL)
556   Объявляет — FIOSLaunchDaemonPong Event = ConnectedDevices.FindAndRemoveChecked(device);
559   Вызывает FIOSDeviceHelper::OnDeviceDisconnected().Broadcast(Event)
562   Операция — delete device
```

<a id="sym-949410"></a>

## FIOSDeviceHelper::InstallIPAOnDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 566 · function

```
bool FIOSDeviceHelper::InstallIPAOnDevice(const FTargetDeviceId & DeviceId,const FString & IPAPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 566–569

```
568 Возвращает false
```

<a id="sym-949411"></a>

## FIOSDeviceHelper::EnableDeviceCheck

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSDeviceHelper.cpp, строка 571 · function

```
void FIOSDeviceHelper::EnableDeviceCheck(bool OnOff)
```

Передаёт управление QueryTask->Enable с аргументами OnOff. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает QueryTask->Enable(OnOff)
```

<a id="sym-949412"></a>

## FIOSTargetDevice::FIOSTargetDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 17 · function

```
FIOSTargetDevice::FIOSTargetDevice(const ITargetPlatformControls & InTargetPlatformControls)
```

AST · строки 17–31

```
18 Инициализирует — : TargetPlatformControls(InTargetPlatformControls) , DeviceEndpoint() , AppId() , bCanReboot(false) , bCanPowerOn(false) , bCanPowerOff(false) , DeviceType(ETargetDeviceTypes::Indeterminate) , DeviceModelId(TEXT(""))
27 Записывает в DeviceId значение FTargetDeviceId(TargetPlatformControls.PlatformName(), FPlatformProcess::ComputerName())
28 Записывает в DeviceName значение FPlatformProcess::ComputerName()
29 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FIOSTargetDevice").Build()
30 Записывает в DeviceConnectionType значение ETargetDeviceConnectionTypes::USB
```

<a id="sym-949413"></a>

## FIOSTargetDevice::Connect

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 34 · function

```
bool FIOSTargetDevice::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–40

```
39 Возвращает true
```

<a id="sym-949414"></a>

## FIOSTargetDevice::Disconnect

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 42 · function

```
void FIOSTargetDevice::Disconnect()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-949415"></a>

## FIOSTargetDevice::GetProcessSnapshot

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 46 · function

```
int32 FIOSTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

AST · строки 46–49

```
48 Возвращает 0
```

<a id="sym-949416"></a>

## FIOSTargetDevice::GetDeviceType

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 51 · function

```
ETargetDeviceTypes FIOSTargetDevice::GetDeviceType() const
```

AST · строки 51–54

```
53 Возвращает DeviceType
```

<a id="sym-949417"></a>

## FIOSTargetDevice::GetDeviceConnectionType

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 56 · function

```
ETargetDeviceConnectionTypes FIOSTargetDevice::GetDeviceConnectionType() const
```

AST · строки 56–59

```
58 Возвращает DeviceConnectionType
```

<a id="sym-949418"></a>

## FIOSTargetDevice::GetId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 61 · function

```
FTargetDeviceId FIOSTargetDevice::GetId() const
```

AST · строки 61–64

```
63 Возвращает DeviceId
```

<a id="sym-949419"></a>

## FIOSTargetDevice::GetName

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 66 · function

```
FString FIOSTargetDevice::GetName() const
```

AST · строки 66–69

```
68 Возвращает DeviceName
```

<a id="sym-949420"></a>

## FIOSTargetDevice::GetOperatingSystemName

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 71 · function

```
FString FIOSTargetDevice::GetOperatingSystemName()
```

Возвращает результат TargetPlatformControls.PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает TargetPlatformControls.PlatformName()
```

<a id="sym-949421"></a>

## FIOSTargetDevice::GetModelId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 76 · function

```
FString FIOSTargetDevice::GetModelId() const
```

AST · строки 76–79

```
78 Возвращает DeviceModelId
```

<a id="sym-949422"></a>

## FIOSTargetDevice::GetOSVersion

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 81 · function

```
FString FIOSTargetDevice::GetOSVersion() const
```

AST · строки 81–84

```
83 Возвращает DeviceOSVersion
```

<a id="sym-949423"></a>

## FIOSTargetDevice::GetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 86 · function

```
const class ITargetPlatformSettings & FIOSTargetDevice::GetPlatformSettings() const
```

Границы Ctags · строки 86–89

```
88 Возвращает *(TargetPlatformControls.GetTargetPlatformSettings())
```

<a id="sym-949424"></a>

## FIOSTargetDevice::GetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 90 · function

```
const class ITargetPlatformControls & FIOSTargetDevice::GetPlatformControls() const
```

Границы Ctags · строки 90–93

```
92 Возвращает TargetPlatformControls
```

<a id="sym-949425"></a>

## FIOSTargetDevice::IsConnected

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 95 · function

```
bool FIOSTargetDevice::IsConnected()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-949426"></a>

## FIOSTargetDevice::IsDefault

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 100 · function

```
bool FIOSTargetDevice::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-949427"></a>

## FIOSTargetDevice::PowerOff

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 105 · function

```
bool FIOSTargetDevice::PowerOff(bool Force)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–110

```
109 Возвращает false
```

<a id="sym-949428"></a>

## FIOSTargetDevice::PowerOn

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 112 · function

```
bool FIOSTargetDevice::PowerOn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–117

```
116 Возвращает false
```

<a id="sym-949429"></a>

## FIOSTargetDevice::Reboot

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 119 · function

```
bool FIOSTargetDevice::Reboot(bool bReconnect)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–124

```
123 Возвращает false
```

<a id="sym-949430"></a>

## FIOSTargetDevice::SupportsFeature

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 126 · function

```
bool FIOSTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

AST · строки 126–145

```
128 Выбор ветви — switch (Feature)
130   Ветка ETargetDeviceFeatures::Reboot
131     Возвращает bCanReboot
133   Ветка ETargetDeviceFeatures::PowerOn
134     Возвращает bCanPowerOn
136   Ветка ETargetDeviceFeatures::PowerOff
137     Возвращает bCanPowerOff
139   Ветка ETargetDeviceFeatures::ProcessSnapshot
140     Возвращает false
142   Ветка default
143     Возвращает false
```

<a id="sym-949431"></a>

## FIOSTargetDevice::TerminateProcess

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 147 · function

```
bool FIOSTargetDevice::TerminateProcess(const int64 ProcessId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–150

```
149 Возвращает false
```

<a id="sym-949432"></a>

## FIOSTargetDevice::SetUserCredentials

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 152 · function

```
void FIOSTargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-949433"></a>

## FIOSTargetDevice::GetUserCredentials

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 156 · function

```
bool FIOSTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–159

```
158 Возвращает false
```

<a id="sym-949434"></a>

## FIOSTargetDevice::ExecuteConsoleCommand

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 161 · function

```
void FIOSTargetDevice::ExecuteConsoleCommand(const FString & ExecCommand) const
```

AST · строки 161–184

```
163 Объявляет — FString OutStdOut;
164 Объявляет — FString OutStdErr;
165 Объявляет — FString Exe = GetLibImobileDeviceExe("itcpconnect");
166 Объявляет — FString Params = FString::Printf(TEXT(" -u %s 8888"), *DeviceId.GetDeviceName());
168 Объявляет — void* StdInPipe_Read = nullptr;
169 Объявляет — void* StdInPipe_Write = nullptr;
171 Вызывает verify(FPlatformProcess::CreatePipe(StdInPipe_Read, StdInPipe_Write, true))
173 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*Exe, *Params, true, false, false, nullptr, 0, nullptr, nullptr, StdInPipe_Read);
174 Если (ProcHandle.IsValid())
176   Вызывает FPlatformProcess::WritePipe(StdInPipe_Write, ExecCommand, nullptr)
177   Вызывает FPlatformProcess::ClosePipe(StdInPipe_Read, StdInPipe_Write)
178   Вызывает FPlatformProcess::WaitForProc(ProcHandle)
180 Иначе
182   Вызывает FPlatformProcess::ClosePipe(StdInPipe_Read, StdInPipe_Write)
```

<a id="sym-949435"></a>

## FIOSTargetDevice::CreateDeviceOutputRouter

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.cpp, строка 186 · function

```
ITargetDeviceOutputPtr FIOSTargetDevice::CreateDeviceOutputRouter(FOutputDevice * Output) const
```

AST · строки 186–195

```
188 Объявляет — FIOSTargetDeviceOutputPtr DeviceOutputPtr = MakeShareable(new FIOSTargetDeviceOutput());
189 Если (DeviceOutputPtr->Init(*this, Output))
191   Возвращает DeviceOutputPtr
194 Возвращает nullptr
```

<a id="sym-949436"></a>

## FTcpDSCommander::FTcpDSCommander

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 36 · prototype

```
FTcpDSCommander::FTcpDSCommander(const uint8 * Data,int32 Count,TQueue<FString> & InOutputQueue)
```

Комментарий исходника

```
Creates and initializes a new instance.
```

<a id="sym-949437"></a>

## FTcpDSCommander::~FTcpDSCommander

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 39 · prototype

```
FTcpDSCommander::~FTcpDSCommander()
```

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-949438"></a>

## FTcpDSCommander::IsDSRunning

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 42 · prototype

```
bool FTcpDSCommander::IsDSRunning()
```

Комментарий исходника

```
Check if DeploymentServer mutex is active
```

<a id="sym-949439"></a>

## FTcpDSCommander::Exit

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 48 · prototype

```
void FTcpDSCommander::Exit()
```

Реализация для этой записи пока не установлена.

<a id="sym-949440"></a>

## FTcpDSCommander::Init

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 49 · prototype

```
bool FTcpDSCommander::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-949441"></a>

## FTcpDSCommander::Run

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 50 · prototype

```
uint32 FTcpDSCommander::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-949442"></a>

## FTcpDSCommander::Stop

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 51 · prototype

```
void FTcpDSCommander::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-949443"></a>

## FTcpDSCommander::IsValid

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 53 · function

```
bool FTcpDSCommander::IsValid()
```

AST · строки 53–56

```
55 Возвращает (Thread != nullptr)
```

<a id="sym-949444"></a>

## FTcpDSCommander::IsStopped

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 57 · function

```
bool FTcpDSCommander::IsStopped()
```

AST · строки 57–60

```
59 Возвращает bStopped
```

<a id="sym-949445"></a>

## FTcpDSCommander::WasSuccess

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 61 · function

```
bool FTcpDSCommander::WasSuccess()
```

AST · строки 61–64

```
63 Возвращает bIsSuccess
```

<a id="sym-949446"></a>

## FTcpDSCommander::IsSystemError

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 65 · function

```
bool FTcpDSCommander::IsSystemError()
```

AST · строки 65–68

```
67 Возвращает bIsSystemError
```

<a id="sym-949447"></a>

## FTcpDSCommander::StartDSProcess

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 72 · prototype

```
bool FTcpDSCommander::StartDSProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-949448"></a>

## FIOSTargetDevice::FIOSTargetDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 105 · prototype

```
FIOSTargetDevice::FIOSTargetDevice(const ITargetPlatformControls & InTargetPlatformControls)
```

[Разбор связанной реализации](symbols-0950.md#sym-949412)

Комментарий исходника

```
Create and initialize a new instance.

@param InTargetPlatformControls The target platform that owns the device.
```

<a id="sym-949449"></a>

## FIOSTargetDevice::Connect

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 111 · prototype

```
bool FIOSTargetDevice::Connect()
```

[Разбор связанной реализации](symbols-0950.md#sym-949413)

<a id="sym-949450"></a>

## FIOSTargetDevice::Disconnect

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 112 · prototype

```
void FIOSTargetDevice::Disconnect()
```

[Разбор связанной реализации](symbols-0950.md#sym-949414)

<a id="sym-949451"></a>

## FIOSTargetDevice::GetProcessSnapshot

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 113 · prototype

```
int32 FIOSTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

[Разбор связанной реализации](symbols-0950.md#sym-949415)

<a id="sym-949452"></a>

## FIOSTargetDevice::GetDeviceType

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 114 · prototype

```
ETargetDeviceTypes FIOSTargetDevice::GetDeviceType() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949416)

<a id="sym-949453"></a>

## FIOSTargetDevice::GetDeviceConnectionType

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 115 · prototype

```
ETargetDeviceConnectionTypes FIOSTargetDevice::GetDeviceConnectionType() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949417)

<a id="sym-949454"></a>

## FIOSTargetDevice::GetId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 116 · prototype

```
FTargetDeviceId FIOSTargetDevice::GetId() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949418)

<a id="sym-949455"></a>

## FIOSTargetDevice::GetName

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 117 · prototype

```
FString FIOSTargetDevice::GetName() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949419)

<a id="sym-949456"></a>

## FIOSTargetDevice::GetOperatingSystemName

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 118 · prototype

```
FString FIOSTargetDevice::GetOperatingSystemName()
```

[Разбор связанной реализации](symbols-0950.md#sym-949420)

<a id="sym-949457"></a>

## FIOSTargetDevice::GetModelId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 119 · prototype

```
FString FIOSTargetDevice::GetModelId() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949421)

<a id="sym-949458"></a>

## FIOSTargetDevice::GetOSVersion

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 120 · prototype

```
FString FIOSTargetDevice::GetOSVersion() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949422)

<a id="sym-949459"></a>

## FIOSTargetDevice::GetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 121 · prototype

```
const class ITargetPlatformSettings & FIOSTargetDevice::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949423)

<a id="sym-949460"></a>

## FIOSTargetDevice::GetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 122 · prototype

```
const class ITargetPlatformControls & FIOSTargetDevice::GetPlatformControls() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949424)

<a id="sym-949461"></a>

## FIOSTargetDevice::IsConnected

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 123 · prototype

```
bool FIOSTargetDevice::IsConnected()
```

[Разбор связанной реализации](symbols-0950.md#sym-949425)

<a id="sym-949462"></a>

## FIOSTargetDevice::IsDefault

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 124 · prototype

```
bool FIOSTargetDevice::IsDefault() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949426)

<a id="sym-949463"></a>

## FIOSTargetDevice::PowerOff

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 125 · prototype

```
bool FIOSTargetDevice::PowerOff(bool Force)
```

[Разбор связанной реализации](symbols-0950.md#sym-949427)

<a id="sym-949464"></a>

## FIOSTargetDevice::PowerOn

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 126 · prototype

```
bool FIOSTargetDevice::PowerOn()
```

[Разбор связанной реализации](symbols-0950.md#sym-949428)

<a id="sym-949465"></a>

## FIOSTargetDevice::IsAuthorized

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 127 · function

```
bool FIOSTargetDevice::IsAuthorized() const
```

AST · строки 127–127

```
127 Возвращает bIsDeviceAuthorized
```

<a id="sym-949466"></a>

## FIOSTargetDevice::Reboot

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 128 · prototype

```
bool FIOSTargetDevice::Reboot(bool bReconnect=false)
```

[Разбор связанной реализации](symbols-0950.md#sym-949429)

<a id="sym-949467"></a>

## FIOSTargetDevice::SupportsFeature

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 129 · prototype

```
bool FIOSTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949430)

<a id="sym-949468"></a>

## FIOSTargetDevice::TerminateProcess

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 130 · prototype

```
bool FIOSTargetDevice::TerminateProcess(const int64 ProcessId)
```

[Разбор связанной реализации](symbols-0950.md#sym-949431)

<a id="sym-949469"></a>

## FIOSTargetDevice::SetUserCredentials

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 131 · prototype

```
void FIOSTargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

[Разбор связанной реализации](symbols-0950.md#sym-949432)

<a id="sym-949470"></a>

## FIOSTargetDevice::GetUserCredentials

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 132 · prototype

```
bool FIOSTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

[Разбор связанной реализации](symbols-0950.md#sym-949433)

<a id="sym-949471"></a>

## FIOSTargetDevice::ExecuteConsoleCommand

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 133 · prototype

```
void FIOSTargetDevice::ExecuteConsoleCommand(const FString & ExecCommand) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949434)

<a id="sym-949472"></a>

## FIOSTargetDevice::CreateDeviceOutputRouter

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 134 · prototype

```
ITargetDeviceOutputPtr FIOSTargetDevice::CreateDeviceOutputRouter(FOutputDevice * Output) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949435)

<a id="sym-949473"></a>

## FIOSTargetDevice::SetFeature

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 198 · function

```
void FIOSTargetDevice::SetFeature(ETargetDeviceFeatures InFeature,bool bFlag)
```

AST · строки 198–212

```
200 Если (InFeature == ETargetDeviceFeatures::Reboot)
202   Записывает в bCanReboot значение bFlag
204 Иначе
204   Если (InFeature == ETargetDeviceFeatures::PowerOn)
206     Записывает в bCanPowerOn значение bFlag
208   Иначе
208     Если (InFeature == ETargetDeviceFeatures::PowerOff)
210       Записывает в bCanPowerOff значение bFlag
```

<a id="sym-949474"></a>

## FIOSTargetDevice::SetDeviceId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 215 · function

```
void FIOSTargetDevice::SetDeviceId(const FTargetDeviceId InDeviceId)
```

Выполняет присваивание DeviceId из InDeviceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в DeviceId значение InDeviceId
```

<a id="sym-949475"></a>

## FIOSTargetDevice::SetDeviceName

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 221 · function

```
void FIOSTargetDevice::SetDeviceName(const FString InDeviceName)
```

Выполняет присваивание DeviceName из InDeviceName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в DeviceName значение InDeviceName
```

<a id="sym-949476"></a>

## FIOSTargetDevice::SetModelId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 227 · function

```
void FIOSTargetDevice::SetModelId(const FString InModelId)
```

Выполняет присваивание DeviceModelId из InModelId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–230

```
229 Записывает в DeviceModelId значение InModelId
```

<a id="sym-949477"></a>

## FIOSTargetDevice::SetOSVersion

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 233 · function

```
void FIOSTargetDevice::SetOSVersion(const FString InOSVersion)
```

Выполняет присваивание DeviceOSVersion из InOSVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в DeviceOSVersion значение InOSVersion
```

<a id="sym-949478"></a>

## FIOSTargetDevice::SetAuthorized

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 243 · function

```
void FIOSTargetDevice::SetAuthorized(bool bInIsAuthorized)
```

Выполняет присваивание bIsDeviceAuthorized из bInIsAuthorized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в bIsDeviceAuthorized значение bInIsAuthorized
```

<a id="sym-949479"></a>

## FIOSTargetDevice::SetDeviceType

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 249 · function

```
void FIOSTargetDevice::SetDeviceType(const FString InDeviceTypeString)
```

AST · строки 249–275

```
251 Если (InDeviceTypeString.Contains(TEXT("Browser")))
253   Записывает в DeviceType значение ETargetDeviceTypes::Browser
255 Иначе
255   Если (InDeviceTypeString.Contains(TEXT("Console")))
257     Записывает в DeviceType значение ETargetDeviceTypes::Console
259   Иначе
259     Если (InDeviceTypeString.Contains(TEXT("Phone")))
261       Записывает в DeviceType значение ETargetDeviceTypes::Phone
263     Иначе
263       Если (InDeviceTypeString.Contains(TEXT("Tablet")))
265         Записывает в DeviceType значение ETargetDeviceTypes::Tablet
267       Иначе
267         Если (InDeviceTypeString.Contains(TEXT("iPad")))
269           Записывает в DeviceType значение ETargetDeviceTypes::Tablet
271         Иначе
273           Записывает в DeviceType значение ETargetDeviceTypes::Indeterminate
```

<a id="sym-949480"></a>

## FIOSTargetDevice::SetDeviceConnectionType

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 278 · function

```
void FIOSTargetDevice::SetDeviceConnectionType(const FString InDeviceConnectionTypeString)
```

AST · строки 278–296

```
280 Если (InDeviceConnectionTypeString == TEXT("Network"))
282   Записывает в DeviceConnectionType значение ETargetDeviceConnectionTypes::Wifi
284 Иначе
284   Если (InDeviceConnectionTypeString == TEXT("USB"))
286     Записывает в DeviceConnectionType значение ETargetDeviceConnectionTypes::USB
288   Иначе
288     Если (InDeviceConnectionTypeString == TEXT("Simulator"))
290       Записывает в DeviceConnectionType значение ETargetDeviceConnectionTypes::Simulator
292     Иначе
294       Записывает в DeviceConnectionType значение ETargetDeviceConnectionTypes::Unknown
```

<a id="sym-949481"></a>

## FIOSTargetDevice::SetDeviceEndpoint

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 298 · function

```
void FIOSTargetDevice::SetDeviceEndpoint(const FMessageAddress & DeviceAddress)
```

Выполняет присваивание DeviceEndpoint из DeviceAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в DeviceEndpoint значение DeviceAddress
```

<a id="sym-949482"></a>

## FIOSTargetDevice::SetAppId

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 303 · function

```
void FIOSTargetDevice::SetAppId(const FString & GameName)
```

Выполняет присваивание AppId из GameName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в AppId значение GameName
```

<a id="sym-949483"></a>

## FIOSTargetDevice::SetAppConfiguration

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 308 · function

```
void FIOSTargetDevice::SetAppConfiguration(EBuildConfiguration Configuration)
```

Выполняет присваивание BuildConfiguration из Configuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в BuildConfiguration значение Configuration
```

<a id="sym-949484"></a>

## FIOSTargetDevice::SetIsSimulated

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDevice.h, строка 313 · function

```
void FIOSTargetDevice::SetIsSimulated(bool IsSimulated)
```

Выполняет присваивание bIsSimulated из IsSimulated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–316

```
315 Записывает в bIsSimulated значение IsSimulated
```

<a id="sym-949485"></a>

## GetLibImobileDeviceExe

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 15 · function

```
FString GetLibImobileDeviceExe(const FString & ExeName)
```

AST · строки 15–30

```
17 Объявляет — FString ToReturn;
18 Ветка препроцессора — #if PLATFORM_WINDOWS
19   Записывает в ToReturn значение FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Extras/ThirdPartyNotUE/libimobiledevice/x64/"))
20   Ветка препроцессора — #elif PLATFORM_MAC
21     Записывает в ToReturn значение FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Extras/ThirdPartyNotUE/libimobiledevice/Mac/"))
22     Ветка препроцессора — #else
23       Вызывает UE_LOGF(LogIOSDeviceHelper, Error, "The current platform is unsupported by Libimobile library.")
25 Обновляет ToReturn операцией += с ExeName
26 Ветка препроцессора — #if PLATFORM_WINDOWS
27   Обновляет ToReturn операцией += с TEXT(".exe")
29 Возвращает FPaths::FileExists(ToReturn) ? ToReturn : TEXT("")
```

<a id="sym-949486"></a>

## FIOSDeviceOutputReaderRunnable::FIOSDeviceOutputReaderRunnable

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 35 · prototype

```
FIOSDeviceOutputReaderRunnable::FIOSDeviceOutputReaderRunnable(const FString & InDeviceUDID,FOutputDevice * Output)
```

[Разбор связанной реализации](symbols-0950.md#sym-949493)

<a id="sym-949487"></a>

## FIOSDeviceOutputReaderRunnable::Init

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 38 · prototype

```
bool FIOSDeviceOutputReaderRunnable::Init(void)
```

[Разбор связанной реализации](symbols-0950.md#sym-949495)

Комментарий исходника

```
FRunnable interface.
```

<a id="sym-949488"></a>

## FIOSDeviceOutputReaderRunnable::Exit

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 39 · prototype

```
void FIOSDeviceOutputReaderRunnable::Exit(void)
```

[Разбор связанной реализации](symbols-0950.md#sym-949496)

<a id="sym-949489"></a>

## FIOSDeviceOutputReaderRunnable::Stop

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 40 · prototype

```
void FIOSDeviceOutputReaderRunnable::Stop(void)
```

[Разбор связанной реализации](symbols-0950.md#sym-949497)

<a id="sym-949490"></a>

## FIOSDeviceOutputReaderRunnable::Run

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 41 · prototype

```
uint32 FIOSDeviceOutputReaderRunnable::Run(void)
```

[Разбор связанной реализации](symbols-0950.md#sym-949498)

<a id="sym-949491"></a>

## FIOSDeviceOutputReaderRunnable::StartSyslogProcess

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 44 · prototype

```
bool FIOSDeviceOutputReaderRunnable::StartSyslogProcess(void)
```

[Разбор связанной реализации](symbols-0950.md#sym-949494)

<a id="sym-949492"></a>

## FIOSTargetDeviceOutput::Init

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.h, строка 62 · prototype

```
bool FIOSTargetDeviceOutput::Init(const FIOSTargetDevice & TargetDevice,FOutputDevice * Output)
```

[Разбор связанной реализации](symbols-0950.md#sym-949499)

<a id="sym-949493"></a>

## FIOSDeviceOutputReaderRunnable::FIOSDeviceOutputReaderRunnable

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 14 · function

```
FIOSDeviceOutputReaderRunnable::FIOSDeviceOutputReaderRunnable(const FString & InDeviceUDID,FOutputDevice * InOutput)
```

AST · строки 14–21

```
15 Инициализирует — : StopTaskCounter(0) , DeviceUDID(InDeviceUDID) , Output(InOutput) , SyslogReadPipe(nullptr) , SyslogWritePipe(nullptr)
20 Пустое тело функции.
```

<a id="sym-949494"></a>

## FIOSDeviceOutputReaderRunnable::StartSyslogProcess

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 23 · function

```
bool FIOSDeviceOutputReaderRunnable::StartSyslogProcess(void)
```

AST · строки 23–29

```
25 Объявляет — FString Exe = GetLibImobileDeviceExe("idevicesyslog");
26 Объявляет — FString Params = FString::Printf(TEXT(" -u %s -m [UE]"), *DeviceUDID);
27 Записывает в SyslogProcHandle значение FPlatformProcess::CreateProc(*Exe, *Params, true, false, false, NULL, 0, NULL, SyslogWritePipe)
28 Возвращает SyslogProcHandle.IsValid()
```

<a id="sym-949495"></a>

## FIOSDeviceOutputReaderRunnable::Init

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 31 · function

```
bool FIOSDeviceOutputReaderRunnable::Init(void)
```

AST · строки 31–35

```
33 Вызывает FPlatformProcess::CreatePipe(SyslogReadPipe, SyslogWritePipe)
34 Возвращает StartSyslogProcess()
```

<a id="sym-949496"></a>

## FIOSDeviceOutputReaderRunnable::Exit

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 37 · function

```
void FIOSDeviceOutputReaderRunnable::Exit(void)
```

AST · строки 37–44

```
39 Если (SyslogProcHandle.IsValid())
41   Вызывает FPlatformProcess::TerminateProc(SyslogProcHandle)
43 Вызывает FPlatformProcess::ClosePipe(SyslogReadPipe, SyslogWritePipe)
```

<a id="sym-949497"></a>

## FIOSDeviceOutputReaderRunnable::Stop

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 46 · function

```
void FIOSDeviceOutputReaderRunnable::Stop(void)
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает StopTaskCounter.Increment()
```

<a id="sym-949498"></a>

## FIOSDeviceOutputReaderRunnable::Run

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 51 · function

```
uint32 FIOSDeviceOutputReaderRunnable::Run(void)
```

AST · строки 51–104

```
53 Объявляет — FString SyslogOutput;
55 Цикл с условием — while (StopTaskCounter.GetValue() == 0 && SyslogProcHandle.IsValid())
57   Если (!FPlatformProcess::IsProcRunning(SyslogProcHandle))
61     Вызывает Output->Serialize(TEXT("Trying to restore connection to device..."), ELogVerbosity::Log, NAME_None)
62     Вызывает FPlatformProcess::CloseProc(SyslogProcHandle)
63     Если (StartSyslogProcess())
65       Вызывает FPlatformProcess::Sleep(1.0f)
67     Иначе
69       Вызывает Output->Serialize(TEXT("Failed to start idevicesyslog proccess"), ELogVerbosity::Log, NAME_None)
70       Вызывает Stop()
73   Иначе
75     Вызывает SyslogOutput.Append(FPlatformProcess::ReadPipe(SyslogReadPipe))
77     Если (SyslogOutput.Len() > 0)
79       Объявляет — TArray<FString> OutputLines;
80       Вызывает SyslogOutput.ParseIntoArray(OutputLines, TEXT("\n"), false)
82       Если (!SyslogOutput.EndsWith(TEXT("\n")))
85         Записывает в SyslogOutput значение OutputLines.Last()
86         Вызывает OutputLines.RemoveAt(OutputLines.Num() - 1)
88       Иначе
90         Вызывает SyslogOutput.Reset()
93       Цикл — for (int32 i = 0; i < OutputLines.Num(); ++i)
95         Вызывает Output->Serialize(*OutputLines[i], ELogVerbosity::Log, NAME_None)
99     Вызывает FPlatformProcess::Sleep(0.1f)
103 Возвращает 0
```

<a id="sym-949499"></a>

## FIOSTargetDeviceOutput::Init

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetDeviceOutput.inl, строка 106 · function

```
bool FIOSTargetDeviceOutput::Init(const FIOSTargetDevice & TargetDevice,FOutputDevice * Output)
```

AST · строки 106–115

```
108 Вызывает check(Output)
110 Вызывает check(Output->CanBeUsedOnAnyThread())
111 Записывает в DeviceName значение TargetDevice.GetName()
112 Объявляет — auto* Runnable = new FIOSDeviceOutputReaderRunnable(TargetDevice.GetId().GetDeviceName(), Output);
113 Записывает в DeviceOutputThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(Runnable, TEXT("FIOSDeviceOutputReaderRunnable")))
114 Возвращает true
```

<a id="sym-949500"></a>

## FIOSTargetPlatformControls::FIOSTargetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 31 · function

```
FIOSTargetPlatformControls::FIOSTargetPlatformControls(bool bInIsTVOS,bool bInIsVisionOS,bool bIsClientOnly,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 31–41

```
33 Инициализирует — : TNonDesktopTargetPlatformControlsBase(bIsClientOnly, TargetPlatformSettings, nullptr, bInIsTVOS ? TEXT("TVOS") : bInIsVisionOS ? TEXT("VisionOS") : nullptr) , bIsTVOS(bInIsTVOS) , bIsVisionOS(bInIsVisionOS)
38 Вызывает DeviceHelper.OnDeviceConnected().AddRaw(this, &FIOSTargetPlatformControls::HandleDeviceConnected)
39 Вызывает DeviceHelper.OnDeviceDisconnected().AddRaw(this, &FIOSTargetPlatformControls::HandleDeviceDisconnected)
40 Вызывает DeviceHelper.Initialize(bIsTVOS || bIsVisionOS)
```

<a id="sym-949501"></a>

## FIOSTargetPlatformControls::~FIOSTargetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 44 · function

```
FIOSTargetPlatformControls::~FIOSTargetPlatformControls()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-949502"></a>

## FIOSTargetPlatformControls::EnableDeviceCheck

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 52 · function

```
void FIOSTargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

Передаёт управление FIOSDeviceHelper::EnableDeviceCheck с аргументами OnOff. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает FIOSDeviceHelper::EnableDeviceCheck(OnOff)
```

<a id="sym-949503"></a>

## FIOSTargetPlatformControls::GetAllDevices

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 57 · function

```
void FIOSTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 57–65

```
59 Вызывает OutDevices.Reset()
61 Цикл — for (auto Iter = Devices.CreateConstIterator(); Iter; ++Iter)
63   Вызывает OutDevices.Add(Iter.Value())
```

<a id="sym-949504"></a>

## FIOSTargetPlatformControls::GetDefaultDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 68 · function

```
ITargetDevicePtr FIOSTargetPlatformControls::GetDefaultDevice() const
```

AST · строки 68–81

```
70 Если (Devices.Num() > 0)
73   Объявляет — auto Iter = Devices.CreateConstIterator();
74   Если (Iter)
76     Возвращает Iter.Value()
80 Возвращает NULL
```

<a id="sym-949505"></a>

## FIOSTargetPlatformControls::GetDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 84 · function

```
ITargetDevicePtr FIOSTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

Возвращает результат Devices.FindRef с аргументами DeviceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Devices.FindRef(DeviceId)
```

<a id="sym-949506"></a>

## OnOutput

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 90 · function

```
void OnOutput(FString Message)
```

AST · строки 90–94

```
92 Обновляет OutputMessage операцией += с Message
93 Вызывает UE_LOGF(LogTemp, Display, "%ls\n", *Message)
```

<a id="sym-949507"></a>

## FIOSTargetPlatformControls::IsSdkInstalled

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 96 · function

```
bool FIOSTargetPlatformControls::IsSdkInstalled(bool bProjectHasCode,FString & OutTutorialPath) const
```

AST · строки 96–217

```
98 Ветка препроцессора — #if PLATFORM_MAC
99   Записывает в OutTutorialPath значение FString("Shared/Tutorials/InstallingXCodeTutorial")
102   Объявляет — FString CmdExe = TEXT("/usr/bin/xcode-select");
103   Объявляет — FString CommandLine = FString::Printf(TEXT("--print-path"));
104   Объявляет — TSharedPtr<FMonitoredProcess> IPPProcess = MakeShareable(new FMonitoredProcess(CmdExe, CommandLine, true));
105   Записывает в OutputMessage значение TEXT("")
106   Вызывает IPPProcess->OnOutput().BindStatic(&OnOutput)
107   Вызывает IPPProcess->Launch()
108   Цикл с условием — while (IPPProcess->Update())
110     Вызывает FPlatformProcess::Sleep(0.01f)
112   Объявляет — int RetCode = IPPProcess->GetReturnCode();
115   Объявляет — bool biOSSDKInstalled = IFileManager::Get().DirectoryExists(*OutputMessage);
116   Ветка препроцессора — #else
117     Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/InstallingiTunesTutorial.InstallingiTunesTutorial")
123     Объявляет — bool biOSSDKInstalled = false;
125     Объявляет — HKEY hKey;
126     Объявляет — TCHAR dllPath[256];
127     Объявляет — unsigned long pathSize = 256;
132     Если (!biOSSDKInstalled && RegOpenKeyEx(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Wow6432Node\\Apple Inc.\\Apple Mobile Device Support\\Shared"), 0, KEY_READ, &hKey) == ERROR_SUCCESS)
134       Если (RegQueryValueEx(hKey, TEXT("MobileDeviceDLL"), 0, NULL, (BYTE*)dllPath, &pathSize) == ERROR_SUCCESS && IFileManager::Get().FileSize(*FString(dllPath)) != INDEX_NONE)
137         Записывает в biOSSDKInstalled значение true
139       Иначе
142         Если (RegQueryValueEx(hKey, TEXT("ASMapiInterfaceDLL"), 0, NULL, (BYTE*)dllPath, &pathSize) == ERROR_SUCCESS)
144           Объявляет — FString MobileDeviceDLLPath = FString(dllPath);
145           Объявляет — int32 Index = MobileDeviceDLLPath.Find(TEXT("\\"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
146           Если (Index != INDEX_NONE)
148             Записывает в MobileDeviceDLLPath значение MobileDeviceDLLPath.Left(Index+1) + TEXT("MobileDevice.dll")
149             Если (IFileManager::Get().FileSize(*MobileDeviceDLLPath) != INDEX_NONE)
151               Записывает в biOSSDKInstalled значение true
159     Если (!biOSSDKInstalled)
161       Объявляет — HKEY hPackagesKey;
162       Объявляет — FString PackagesKeyName(TEXT("Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\PackageRepository\\Packages"));
163       Если (RegOpenKeyEx(HKEY_LOCAL_MACHINE, *PackagesKeyName, 0, KEY_READ, &hPackagesKey) == ERROR_SUCCESS)
165         Объявляет — DWORD NumSubKeys = 0;
166         Объявляет — DWORD LongestSubKeyLength;
167         Если (RegQueryInfoKey(hPackagesKey, NULL, NULL, NULL, &NumSubKeys, &LongestSubKeyLength, NULL, NULL, NULL, NULL, NULL, NULL) == ERROR_SUCCESS)
169           Объявляет — static const uint32 MAX_SUBKEY_LENGTH = 512;
170           Вызывает check(LongestSubKeyLength < MAX_SUBKEY_LENGTH)
172           Цикл — for (uint32 i = 0; i < NumSubKeys; i++)
174             Объявляет — TCHAR SubKeyName[MAX_SUBKEY_LENGTH];
175             Объявляет — DWORD SubKeyLength = MAX_SUBKEY_LENGTH;
176             Если (RegEnumKeyEx(hPackagesKey, i, SubKeyName, &SubKeyLength, NULL, NULL, NULL, NULL) == ERROR_SUCCESS)
178               Вызывает check(SubKeyLength < MAX_SUBKEY_LENGTH)
180               Если (FString(SubKeyName).Contains(TEXT("AppleInc.iTunes")) && (FString(SubKeyName).Contains(TEXT("_x64")) || FString(SubKeyName).Contains(TEXT("_x86"))))
182                 Объявляет — HKEY iTunesKey;
183                 Объявляет — TCHAR FullPackageSubKeyName[MAX_SUBKEY_LENGTH + MAX_SUBKEY_LENGTH + 1];
184                 Вызывает _stprintf_s(FullPackageSubKeyName, MAX_SUBKEY_LENGTH + MAX_SUBKEY_LENGTH + 1, TEXT("%s\\%s"), *PackagesKeyName, SubKeyName)
185                 Если (RegOpenKeyEx(HKEY_LOCAL_MACHINE, FullPackageSubKeyName, 0, KEY_READ, &iTunesKey) == ERROR_SUCCESS)
187                   Если (RegQueryValueEx(iTunesKey, TEXT("Path"), NULL, NULL, (BYTE*)dllPath, &pathSize) == ERROR_SUCCESS)
189                     Объявляет — TCHAR dllFullPath[MAX_SUBKEY_LENGTH + MAX_SUBKEY_LENGTH + 32];
190                     Вызывает _stprintf_s(dllFullPath, MAX_SUBKEY_LENGTH + MAX_SUBKEY_LENGTH + 32, TEXT("%s\\AMDS32\\MobileDevice.dll"), dllPath)
192                     Если (IFileManager::Get().FileSize(*FString(dllFullPath)) != INDEX_NONE)
194                       Записывает в biOSSDKInstalled значение true
195                       Выходит из ближайшего цикла или switch — break;
207     Если (!biOSSDKInstalled && RegOpenKeyEx(HKEY_LOCAL_MACHINE, TEXT("SOFTWARE\\Wow6432Node\\Apple Inc.\\Apple Mobile Device Support\\Shared"), 0, KEY_READ, &hKey) == ERROR_SUCCESS && RegQueryValueEx(hKey, TEXT("iTunesMobileDeviceDLL"), 0, NULL, (BYTE*)dllPath, &pathSize) == ERROR_SUCCESS && IFileManager::Get().FileSize(*FString(dllPath)) != INDEX_NONE)
212       Записывает в biOSSDKInstalled значение true
216 Возвращает biOSSDKInstalled
```

<a id="sym-949508"></a>

## FIOSTargetPlatformControls::CheckRequirements

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 219 · function

```
int32 FIOSTargetPlatformControls::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

AST · строки 219–336

```
221 Записывает в OutDocumentationPath значение TEXT("Platforms/iOS/QuickStart/6")
223 Объявляет — int32 bReadyToBuild = ETargetPlatformReadyStatus::Ready;
224 Если (!IsSdkInstalled(bProjectHasCode, OutTutorialPath))
226   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::SDKNotFound
228 Ветка препроцессора — #if PLATFORM_MAC
229   Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Installation/InstallingXCodeTutorial.InstallingXCodeTutorial")
231   Ветка препроцессора — #else
232     Если (!FInstalledPlatformInfo::Get().IsValidPlatform(GetPlatformInfo().UBTPlatformString, EProjectType::Code))
234       Если (bProjectHasCode)
236         Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/iOSonPCRestrictions.iOSonPCRestrictions")
237         Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::CodeUnsupported
240       Объявляет — FText Reason;
241       Если (RequiresTempTarget(bProjectHasCode, Configuration, bRequiresAssetNativization, Reason))
243         Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/iOSonPCValidPlugins.iOSonPCValidPlugins")
244         Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::PluginsUnsupported
251 Объявляет — bool bForDistribtion = false;
252 Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("ForDistribution"), bForDistribtion, GGameIni)
254 Объявляет — FString BundleIdentifier;
255 Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("BundleIdentifier"), BundleIdentifier, GEngineIni)
256 Записывает в BundleIdentifier значение BundleIdentifier.Replace(TEXT("[PROJECT_NAME]"), FApp::GetProjectName())
257 Записывает в BundleIdentifier значение BundleIdentifier.Replace(TEXT("_"), TEXT(""))
259 Объявляет — bool bAutomaticSigning = false;
260 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bAutomaticSigning"), bAutomaticSigning, GEngineIni)
262 Объявляет — FString TeamID;
263 Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("IOSTeamID"), TeamID, GEngineIni)
265 Объявляет — FString ProjectPath = FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath());
266 Ветка препроцессора — #if PLATFORM_MAC
267   Объявляет — FString CmdExe = TEXT("/bin/sh");
268   Объявляет — FString ScriptPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.sh"));
269   Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackagerCLI.dll"));
270   Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" \"%s\" Validate Engine -project \"%s\" -bundlename \"%s\" -teamID \"%s\" %s %s"), *ScriptPath, *IPPPath, *ProjectPath, *(BundleIdentifier), *(TeamID), (bForDistribtion ? TEXT("-distribution") : TEXT("")), bAutomaticSigning ? TEXT("-autosigning") : TEXT(""));
271   Ветка препроцессора — #else
272     Объявляет — FString CmdExe = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Build/BatchFiles/RunDotnet.bat"));
273     Объявляет — FString IPPPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir() / TEXT("Binaries/DotNET/IOS/IPhonePackager.dll"));
274     Объявляет — FString CommandLine = FString::Printf(TEXT("\"%s\" Validate Engine -project \"%s\" -bundlename \"%s\" %s"), *IPPPath, *ProjectPath, *(BundleIdentifier), (bForDistribtion ? TEXT("-distribution") : TEXT("")) );
275     Объявляет — FString RemoteServerName;
276     Объявляет — FString SecondaryRemoteServerName;
277     Объявляет — FString RSyncUsername;
278     Объявляет — FString SecondaryRSyncUsername;
279     Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("RemoteServerName"), RemoteServerName, GEngineIni)
280     Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("RSyncUsername"), RSyncUsername, GEngineIni)
281     Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("SecondaryRemoteServerName"), SecondaryRemoteServerName, GEngineIni)
282     Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("SecondaryRSyncUsername"), SecondaryRSyncUsername, GEngineIni)
283     Если (RemoteServerName.Len() == 0 || RSyncUsername.Len() == 0)
285       Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::RemoveServerNameEmpty
289 Если (bIsTVOS)
291   Обновляет CommandLine операцией += с " -tvos"
293 Объявляет — TSharedPtr<FMonitoredProcess> IPPProcess = MakeShareable(new FMonitoredProcess(CmdExe, CommandLine, true));
294 Записывает в OutputMessage значение TEXT("")
295 Вызывает IPPProcess->OnOutput().BindStatic(&OnOutput)
296 Вызывает IPPProcess->Launch()
297 Цикл с условием — while(IPPProcess->Update())
299   Вызывает FPlatformProcess::Sleep(0.01f)
301 Объявляет — int RetCode = IPPProcess->GetReturnCode();
303 Если (RetCode == 14)
305   Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/CreatingInfoPlist.CreatingInfoPlist")
306   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::ManifestNotFound
308 Иначе
308   Если (RetCode == 13)
310     Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/CreatingSigningCertAndProvisionTutorial.CreatingSigningCertAndProvisionTutorial")
311     Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::SigningKeyNotFound
312     Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::ProvisionNotFound
314   Иначе
314     Если (RetCode == 12)
316       Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/CreatingSigningCertAndProvisionTutorial.CreatingSigningCertAndProvisionTutorial")
317       Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::SigningKeyNotFound
319     Иначе
319       Если (RetCode == 11)
321         Записывает в OutTutorialPath значение FString("/Engine/Tutorial/Mobile/CreatingSigningCertAndProvisionTutorial.CreatingSigningCertAndProvisionTutorial")
322         Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::ProvisionNotFound
326 Объявляет — TArray<FString> FoundIconFiles;
327 Объявляет — FString Wildcard = FPaths::Combine(FPaths::ProjectDir(), TEXT("Build"), TEXT("IOS"), TEXT("Resources"), TEXT("Graphics"), TEXT("Icon*.png"));
328 Вызывает IFileManager::Get().FindFiles(FoundIconFiles, *Wildcard, true, false)
329 Если (FoundIconFiles.Num() > 0)
331   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::CodeBuildRequired
335 Возвращает bReadyToBuild
```

<a id="sym-949509"></a>

## FIOSTargetPlatformControls::HandlePongMessage

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 343 · function

```
void FIOSTargetPlatformControls::HandlePongMessage(const FIOSLaunchDaemonPong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 343–370

```
345 Объявляет — FTargetDeviceId DeviceId;
346 Вызывает FTargetDeviceId::Parse(Message.DeviceID, DeviceId)
348 Объявляет — FIOSTargetDevicePtr& Device = Devices.FindOrAdd(DeviceId);
350 Если (!Device.IsValid())
352   Записывает в Device значение MakeShareable(new FIOSTargetDevice(*this))
354   Вызывает Device->SetFeature(ETargetDeviceFeatures::Reboot, Message.bCanReboot)
355   Вызывает Device->SetFeature(ETargetDeviceFeatures::PowerOn, Message.bCanPowerOn)
356   Вызывает Device->SetFeature(ETargetDeviceFeatures::PowerOff, Message.bCanPowerOff)
357   Вызывает Device->SetDeviceId(DeviceId)
358   Вызывает Device->SetDeviceName(Message.DeviceName)
359   Вызывает Device->SetDeviceType(Message.DeviceType)
360   Вызывает Device->SetModelId(Message.DeviceModelId)
361   Вызывает Device->SetOSVersion(Message.DeviceOSVersion)
362   Вызывает Device->SetDeviceConnectionType(Message.DeviceConnectionType)
363   Вызывает Device->SetDeviceEndpoint(Context->GetSender())
364   Вызывает Device->SetIsSimulated(Message.DeviceID.Contains(TEXT("Simulator")))
366   Вызывает ITargetPlatformControls::OnDeviceDiscovered().Broadcast(Device.ToSharedRef())
369 Записывает в Device->LastPinged значение FDateTime::UtcNow()
```

<a id="sym-949510"></a>

## FIOSTargetPlatformControls::HandleDeviceConnected

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 372 · function

```
void FIOSTargetPlatformControls::HandleDeviceConnected(const FIOSLaunchDaemonPong & Message)
```

AST · строки 372–413

```
374 Объявляет — FTargetDeviceId DeviceId;
375 Вызывает FTargetDeviceId::Parse(Message.DeviceID, DeviceId)
377 Объявляет — FIOSTargetDevicePtr& Device = Devices.FindOrAdd(DeviceId);
379 Если (!Device.IsValid())
381   Объявляет — bool bIsTVOSDevice = Message.DeviceType.Contains(TEXT("AppleTV"));
382   Объявляет — bool bIsVisionOSDevice = Message.DeviceType.Contains(TEXT("RealityDevice"));
383   Объявляет — bool bIsIOSDevice = !bIsTVOSDevice && !bIsVisionOSDevice;
385   Объявляет — bool bIsIOS = !bIsTVOS && !bIsVisionOS;
387   Если ((bIsIOS && bIsIOSDevice) || (bIsTVOS && bIsTVOSDevice) || (bIsVisionOS && bIsVisionOSDevice))
389     Записывает в Device значение MakeShareable(new FIOSTargetDevice(*this))
391     Вызывает Device->SetFeature(ETargetDeviceFeatures::Reboot, Message.bCanReboot)
392     Вызывает Device->SetFeature(ETargetDeviceFeatures::PowerOn, Message.bCanPowerOn)
393     Вызывает Device->SetFeature(ETargetDeviceFeatures::PowerOff, Message.bCanPowerOff)
394     Вызывает Device->SetDeviceId(DeviceId)
395     Вызывает Device->SetDeviceName(Message.DeviceName)
396     Вызывает Device->SetAuthorized(Message.bIsAuthorized)
397     Вызывает Device->SetDeviceType(Message.DeviceType)
398     Вызывает Device->SetModelId(Message.DeviceModelId)
399     Вызывает Device->SetOSVersion(Message.DeviceOSVersion)
400     Вызывает Device->SetDeviceConnectionType(Message.DeviceConnectionType)
401     Вызывает Device->SetIsSimulated(Message.DeviceID.Contains(TEXT("Simulator")))
403     Вызывает OnDeviceDiscovered().Broadcast(Device.ToSharedRef())
405   Иначе
407     Завершает вызов без значения
412 Записывает в Device->LastPinged значение FDateTime::UtcNow() + FTimespan::FromDays(100.0)
```

<a id="sym-949511"></a>

## FIOSTargetPlatformControls::HandleDeviceDisconnected

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 416 · function

```
void FIOSTargetPlatformControls::HandleDeviceDisconnected(const FIOSLaunchDaemonPong & Message)
```

AST · строки 416–428

```
418 Объявляет — FTargetDeviceId DeviceId;
419 Вызывает FTargetDeviceId::Parse(Message.DeviceID, DeviceId)
421 Объявляет — FIOSTargetDevicePtr& Device = Devices.FindOrAdd(DeviceId);
423 Если (Device.IsValid())
425   Вызывает ITargetPlatformControls::OnDeviceLost().Broadcast(Device.ToSharedRef())
426   Вызывает Devices.Remove(DeviceId)
```

<a id="sym-949512"></a>

## SupportsMetal

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 433 · function

```
bool SupportsMetal()
```

AST · строки 433–439

```
436 Объявляет — bool bSupportsMetal = false;
437 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetal"), bSupportsMetal, GEngineIni)
438 Возвращает bSupportsMetal
```

<a id="sym-949513"></a>

## SupportsMetalMobileSM5

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 441 · function

```
bool SupportsMetalMobileSM5()
```

AST · строки 441–446

```
443 Объявляет — bool bSupportsMetalMobileSM5 = false;
444 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM5"), bSupportsMetalMobileSM5, GEngineIni)
445 Возвращает bSupportsMetalMobileSM5
```

<a id="sym-949514"></a>

## SupportsMetalMobileSM6

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 448 · function

```
bool SupportsMetalMobileSM6()
```

AST · строки 448–453

```
450 Объявляет — bool bSupportsMetalMobileSM6 = false;
451 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM6"), bSupportsMetalMobileSM6, GEngineIni)
452 Возвращает bSupportsMetalMobileSM6
```

<a id="sym-949515"></a>

## FIOSTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 455 · function

```
void FIOSTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 455–463

```
457 Вызывает TNonDesktopTargetPlatformControlsBase<FIOSPlatformProperties>::GetPlatformSpecificProjectAnalytics( AnalyticsParamArray )
459 Вызывает AppendAnalyticsEventAttributeArray(AnalyticsParamArray, TEXT("SupportsMetalMobileSM5"), SupportsMetalMobileSM5(), TEXT("SupportsMetalMobileSM6"), SupportsMetalMobileSM6() )
```

<a id="sym-949516"></a>

## FIOSTargetPlatformControls::GetTextureFormats

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 490 · function

```
void FIOSTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 490–576

```
492 Вызывает check(Texture)
494 Объявляет — const int32 NumLayers = Texture->Source.GetNumLayers();
496 Объявляет — TArray<FName>& TextureFormatNames = OutFormats.AddDefaulted_GetRef();
497 Вызывает TextureFormatNames.Reserve(NumLayers)
503 Объявляет — bool bCompressLandscapeWeightMaps = false;
504 Вызывает GetTargetPlatformSettings()->GetConfigSystem()->GetBool(TEXT("/Script/Engine.RendererSettings"), TEXT("r.Mobile.CompressLandscapeWeightMaps"), bCompressLandscapeWeightMaps, GEngineIni)
506 Если (Texture->LODGroup == TEXTUREGROUP_Terrain_Weightmap && bCompressLandscapeWeightMaps)
508   Вызывает TextureFormatNames.Init(FName(TEXT("AutoDXT")), NumLayers)
512 Если (TextureFormatNames.Num() == 0)
514   Объявляет — int32 BlockSize = 1;
516   Объявляет — bool bSupportCompressedVolumeTexture = true;
517   Объявляет — bool bSupportFilteredFloat32Textures = false;
518   Вызывает GetDefaultTextureFormatNamePerLayer(TextureFormatNames, this->GetTargetPlatformSettings(), this, Texture, bSupportCompressedVolumeTexture, BlockSize, bSupportFilteredFloat32Textures)
522 Объявляет — const bool bSupportsNormalLA = GetTargetPlatformSettings()->SupportsFeature(ETargetPlatformFeatures::NormalmapLAEncodingMode);
525 Перебор — for (FName& TextureFormatName : TextureFormatNames)
527   Если (bSupportsNormalLA && TextureFormatName == NameBC5)
529     Записывает в TextureFormatName значение NameASTC_NormalLA
530     Переходит к следующей итерации — continue;
534   Если (TextureFormatName == NameBC4 && Texture->GetTextureClass() == ETextureClass::Volume)
536     Записывает в TextureFormatName значение NameR16F
537     Переходит к следующей итерации — continue;
540   Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(FormatRemap); RemapIndex += 2)
542     Если (TextureFormatName == FormatRemap[RemapIndex])
544       Записывает в TextureFormatName значение FormatRemap[RemapIndex + 1]
545       Выходит из ближайшего цикла или switch — break;
550 Объявляет — bool bSupportASTCHDR = GetTargetPlatformSettings()->UsesASTCHDR();
552 Если ( ! bSupportASTCHDR )
554   Перебор — for (FName& TextureFormatName : TextureFormatNames)
556     Если ( TextureFormatName == NameASTC_RGB_HDR )
558       Записывает в TextureFormatName значение GetTargetPlatformSettings()->GetFallbackASTCHDR()
563 Перебор — for (FName& TextureFormatName : OutFormats.Last())
565   Если (Texture->GetTextureClass() == ETextureClass::Cube)
567     Объявляет — FTextureFormatSettings FormatSettings;
568     Вызывает Texture->GetDefaultFormatSettings(FormatSettings)
570     Если (FormatSettings.CompressionSettings == TC_EncodedReflectionCapture && !FormatSettings.CompressionNone)
572       Записывает в TextureFormatName значение FName(TEXT("ETC2_RGBA"))
```

<a id="sym-949517"></a>

## FIOSTargetPlatformControls::FinalizeVirtualTextureLayerFormat

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.cpp, строка 578 · function

```
FName FIOSTargetPlatformControls::FinalizeVirtualTextureLayerFormat(FName Format) const
```

AST · строки 578–616

```
580 Ветка препроцессора — #if WITH_EDITOR
589   Объявляет — const static FName NameETC2_RGB(TEXT("ETC2_RGB"));
590   Объявляет — const static FName NameETC2_RGBA(TEXT("ETC2_RGBA"));
591   Объявляет — const static FName NameAutoETC2(TEXT("AutoETC2"));
592   Объявляет — const static FName NameETC2_RG11(TEXT("ETC2_RG11"));
595   Объявляет — const static FName ETCRemap[][2] = { { { FName(TEXT("ASTC_RGB")) }, { NameETC2_RGB } }, { { FName(TEXT("ASTC_RGBA")) }, { NameETC2_RGBA } }, { { FName(TEXT("ASTC_RGBAuto")) }, { NameAutoETC2 } }, { { FName(TEXT("ASTC_RGBA_HQ")) }, { NameETC2_RGBA } }, // { { FName(TEXT("ASTC_RGB_HDR")) }, { NameRGBA16F } }, // ? { { FName(TEXT("ASTC_NormalAG")) }, { NameETC2_RGB } }, { { FName(TEXT("ASTC_NormalRG")) }, { NameETC2_RG11 } }, { { FName(TEXT("ASTC_NormalLA")) }, { NameETC2_RG11 } }, };
607   Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(ETCRemap); RemapIndex++)
609     Если (ETCRemap[RemapIndex][0] == Format)
611       Возвращает ETCRemap[RemapIndex][1]
615 Возвращает Format
```

<a id="sym-949518"></a>

## FIOSTargetPlatformControls::FIOSTargetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 34 · prototype

```
FIOSTargetPlatformControls::FIOSTargetPlatformControls(bool bInISTVOS,bool bInIsVisionOS,bool bInIsClientOnly,ITargetPlatformSettings * TargetPlatformSettings)
```

[Разбор связанной реализации](symbols-0950.md#sym-949500)

Комментарий исходника

```
Default constructor.
```

<a id="sym-949519"></a>

## FIOSTargetPlatformControls::~FIOSTargetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 39 · prototype

```
FIOSTargetPlatformControls::~FIOSTargetPlatformControls()
```

[Разбор связанной реализации](symbols-0950.md#sym-949501)

Комментарий исходника

```
Destructor.
```

<a id="sym-949520"></a>

## FIOSTargetPlatformControls::EnableDeviceCheck

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 43 · prototype

```
void FIOSTargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

[Разбор связанной реализации](symbols-0950.md#sym-949502)

<a id="sym-949521"></a>

## FIOSTargetPlatformControls::GetAllDevices

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 45 · prototype

```
void FIOSTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949503)

<a id="sym-949522"></a>

## FIOSTargetPlatformControls::GenerateStreamingInstallManifest

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 47 · function

```
bool FIOSTargetPlatformControls::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-949523"></a>

## FIOSTargetPlatformControls::GetDefaultDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 52 · prototype

```
ITargetDevicePtr FIOSTargetPlatformControls::GetDefaultDevice() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949504)

<a id="sym-949524"></a>

## FIOSTargetPlatformControls::GetDevice

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 54 · prototype

```
ITargetDevicePtr FIOSTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

[Разбор связанной реализации](symbols-0950.md#sym-949505)

<a id="sym-949525"></a>

## FIOSTargetPlatformControls::IsSdkInstalled

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 56 · prototype

```
bool FIOSTargetPlatformControls::IsSdkInstalled(bool bProjectHasCode,FString & OutTutorialPath) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949507)

<a id="sym-949526"></a>

## FIOSTargetPlatformControls::CheckRequirements

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 57 · prototype

```
int32 FIOSTargetPlatformControls::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949508)

<a id="sym-949527"></a>

## FIOSTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 59 · prototype

```
void FIOSTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949515)

<a id="sym-949528"></a>

## FIOSTargetPlatformControls::GetTextureFormats

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 63 · prototype

```
void FIOSTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949516)

<a id="sym-949529"></a>

## FIOSTargetPlatformControls::FinalizeVirtualTextureLayerFormat

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 65 · prototype

```
FName FIOSTargetPlatformControls::FinalizeVirtualTextureLayerFormat(FName Format) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949517)

<a id="sym-949530"></a>

## FIOSTargetPlatformControls::GetBuildProjectSettingKeys

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 69 · function

```
void FIOSTargetPlatformControls::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

AST · строки 69–83

```
71 Записывает в OutSection значение TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings")
72 Вызывает InBoolKeys.Add(TEXT("bGeneratedSYMFile"))
73 Вызывает InBoolKeys.Add(TEXT("bGeneratedSYMBundle"))
74 Вызывает InBoolKeys.Add(TEXT("bGenerateXCArchive"))
75 Если (bIsTVOS)
77   Вызывает InStringKeys.Add(TEXT("MinimumTVOSVersion"))
79 Иначе
81   Вызывает InStringKeys.Add(TEXT("MinimumiOSVersion"))
```

<a id="sym-949531"></a>

## FIOSTargetPlatformControls::HandlePongMessage

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 90 · prototype

```
void FIOSTargetPlatformControls::HandlePongMessage(const FIOSLaunchDaemonPong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0950.md#sym-949509)

Комментарий исходника

```
Handles received pong messages from the LauncherDaemon.
```

<a id="sym-949532"></a>

## FIOSTargetPlatformControls::HandleDeviceConnected

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 92 · prototype

```
void FIOSTargetPlatformControls::HandleDeviceConnected(const FIOSLaunchDaemonPong & Message)
```

[Разбор связанной реализации](symbols-0950.md#sym-949510)

<a id="sym-949533"></a>

## FIOSTargetPlatformControls::HandleDeviceDisconnected

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControls.h, строка 93 · prototype

```
void FIOSTargetPlatformControls::HandleDeviceDisconnected(const FIOSLaunchDaemonPong & Message)
```

[Разбор связанной реализации](symbols-0950.md#sym-949511)

<a id="sym-949534"></a>

## FIOSTargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControlsModule.cpp, строка 16 · function

```
void FIOSTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 16–30

```
18 Если (FIOSTargetPlatformControls::IsUsable())
20   Объявляет — ITargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<ITargetPlatformSettingsModule>(PlatformSettingsModuleName);
21   Если (ModuleSettings != nullptr)
23     Объявляет — TArray<ITargetPlatformSettings*> TargetPlatformSettings = ModuleSettings->GetTargetPlatformSettings();
24     Вызывает check(TargetPlatformSettings.Num() == 1)
26     Вызывает TargetPlatforms.Add(new FIOSTargetPlatformControls(false, false, false, TargetPlatformSettings[0]))
27     Вызывает TargetPlatforms.Add(new FIOSTargetPlatformControls(false, false, true, TargetPlatformSettings[0]))
```

<a id="sym-949535"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/IOSTargetPlatformControls/Private/IOSTargetPlatformControlsModule.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FIOSTargetPlatformControlsModule,IOSTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949536"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 55 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDeviceConnectEvent,const struct FIOSLaunchDaemonPong &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeviceConnectEvent,const struct FIOSLaunchDaemonPong &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-949537"></a>

## FIOSDeviceHelper::Initialize

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 63 · prototype

```
void FIOSDeviceHelper::Initialize(bool bIsTVOS)
```

[Разбор связанной реализации](symbols-0950.md#sym-949406)

<a id="sym-949538"></a>

## FIOSDeviceHelper::GetLibIMobileDevices

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 64 · prototype

```
TArray<FLibIMobileDevice> FIOSDeviceHelper::GetLibIMobileDevices()
```

[Разбор связанной реализации](symbols-0950.md#sym-949389)

<a id="sym-949539"></a>

## FIOSDeviceHelper::OnDeviceConnected

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 70 · function

```
FOnDeviceConnectEvent & FIOSDeviceHelper::OnDeviceConnected()
```

Границы Ctags · строки 70–74

```
72 Объявляет — static FOnDeviceConnectEvent DeviceConnectedDelegate;
73 Возвращает DeviceConnectedDelegate
```

<a id="sym-949540"></a>

## FIOSDeviceHelper::OnDeviceDisconnected

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 81 · function

```
FOnDeviceConnectEvent & FIOSDeviceHelper::OnDeviceDisconnected()
```

Границы Ctags · строки 81–85

```
83 Объявляет — static FOnDeviceConnectEvent DeviceDisconnectedDelegate;
84 Возвращает DeviceDisconnectedDelegate
```

<a id="sym-949541"></a>

## FIOSDeviceHelper::InstallIPAOnDevice

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 90 · prototype

```
bool FIOSDeviceHelper::InstallIPAOnDevice(const class FTargetDeviceId & DeviceId,const FString & IPAPath)
```

[Разбор связанной реализации](symbols-0950.md#sym-949410)

Комментарий исходника

```
Installs an ipa on to the device
```

<a id="sym-949542"></a>

## FIOSDeviceHelper::EnableDeviceCheck

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 95 · prototype

```
void FIOSDeviceHelper::EnableDeviceCheck(bool OnOff)
```

[Разбор связанной реализации](symbols-0950.md#sym-949411)

Комментарий исходника

```
Suspends/Enables the device connect/disconnect thread
```

<a id="sym-949543"></a>

## FIOSDeviceHelper::DeviceCallback

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 100 · prototype

```
void FIOSDeviceHelper::DeviceCallback(void *)
```

[Разбор связанной реализации](symbols-0950.md#sym-949407)

<a id="sym-949544"></a>

## FIOSDeviceHelper::DoDeviceConnect

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 101 · prototype

```
void FIOSDeviceHelper::DoDeviceConnect(void *)
```

[Разбор связанной реализации](symbols-0950.md#sym-949408)

<a id="sym-949545"></a>

## FIOSDeviceHelper::DoDeviceDisconnect

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 102 · prototype

```
void FIOSDeviceHelper::DoDeviceDisconnect(void *)
```

[Разбор связанной реализации](symbols-0950.md#sym-949409)

<a id="sym-949546"></a>

## FIOSDeviceHelper::MessageTickDelegate

Source/Developer/IOS/IOSTargetPlatformControls/Public/IOSDeviceHelper.h, строка 103 · prototype

```
bool FIOSDeviceHelper::MessageTickDelegate(float)
```

[Разбор связанной реализации](symbols-0950.md#sym-949405)

<a id="sym-949547"></a>

## SupportsMetal

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 18 · function

```
bool SupportsMetal()
```

AST · строки 18–24

```
21 Объявляет — bool bSupportsMetal = false;
22 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetal"), bSupportsMetal, GEngineIni)
23 Возвращает bSupportsMetal
```

<a id="sym-949548"></a>

## SupportsMetalMobileSM5

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 27 · function

```
bool SupportsMetalMobileSM5()
```

AST · строки 27–32

```
29 Объявляет — bool bSupportsMetalMobileSM5 = false;
30 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM5"), bSupportsMetalMobileSM5, GEngineIni)
31 Возвращает bSupportsMetalMobileSM5
```

<a id="sym-949549"></a>

## SupportsMetalMobileSM6

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 35 · function

```
bool SupportsMetalMobileSM6()
```

AST · строки 35–40

```
37 Объявляет — bool bSupportsMetalMobileSM6 = false;
38 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM6"), bSupportsMetalMobileSM6, GEngineIni)
39 Возвращает bSupportsMetalMobileSM6
```

<a id="sym-949550"></a>

## FIOSTargetPlatformSettings::FIOSTargetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 45 · function

```
FIOSTargetPlatformSettings::FIOSTargetPlatformSettings(bool bInIsTVOS,bool bInIsVisionOS)
```

AST · строки 45–55

```
47 Инициализирует — : TTargetPlatformSettingsBase(nullptr, bInIsVisionOS ? TEXT("VisionOS") : nullptr) , bIsTVOS(bInIsTVOS) , bIsVisionOS(bInIsVisionOS)
51 Ветка препроцессора — #if WITH_ENGINE
52   Записывает в TextureLODSettings значение nullptr
53   Вызывает StaticMeshLODSettings.Initialize(this)
```

<a id="sym-949551"></a>

## FIOSTargetPlatformSettings::GetIsDistanceField

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 58 · function

```
bool FIOSTargetPlatformSettings::GetIsDistanceField() const
```

AST · строки 58–82

```
60 Объявляет — static TOptional<bool> bDistanceField;
61 Если (!bDistanceField.IsSet())
63   Записывает в bDistanceField значение false
64   Ветка препроцессора — #if WITH_ENGINE
65     Объявляет — static IConsoleVariable* CvarDistanceFields = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DistanceFields"));
66     Если (CvarDistanceFields != nullptr)
68       Записывает в bDistanceField значение CvarDistanceFields->GetInt() != 0
71     Вызывает GetConfigSystem()->GetBool(TEXT("/Script/Engine.RendererSettings"), TEXT("r.DistanceFields"), bDistanceField.GetValue(), GEngineIni)
75   Если (SupportsMetalMobileSM6())
77     Записывает в bDistanceField.GetValue() значение true
81 Возвращает bDistanceField.GetValue()
```

<a id="sym-949552"></a>

## FIOSTargetPlatformSettings::GetMobileShadingPath

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 84 · function

```
int32 FIOSTargetPlatformSettings::GetMobileShadingPath() const
```

AST · строки 84–99

```
86 Объявляет — static TOptional<int32> MobileShadingPath;
87 Если (!MobileShadingPath.IsSet())
89   Записывает в MobileShadingPath значение 0
90   Ветка препроцессора — #if WITH_ENGINE
91     Объявляет — static IConsoleVariable* CvarShadingPath = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.ShadingPath"));
92     Если (CvarShadingPath != nullptr)
94       Записывает в MobileShadingPath значение CvarShadingPath->GetPlatformValueVariable(*IniPlatformName())->GetInt()
98 Возвращает MobileShadingPath.GetValue()
```

<a id="sym-949553"></a>

## FIOSTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 101 · function

```
bool FIOSTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections() const
```

AST · строки 101–116

```
103 Объявляет — static TOptional<bool> bMobileForwardEnableClusteredReflections;
104 Если (!bMobileForwardEnableClusteredReflections.IsSet())
106   Записывает в bMobileForwardEnableClusteredReflections значение false
107   Ветка препроцессора — #if WITH_ENGINE
108     Объявляет — static IConsoleVariable* CvarFwdEnableClusteredReflections = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.Forward.EnableClusteredReflections"));
109     Если (CvarFwdEnableClusteredReflections != nullptr)
111       Записывает в bMobileForwardEnableClusteredReflections значение CvarFwdEnableClusteredReflections->GetPlatformValueVariable(*IniPlatformName())->GetInt() != 0
115 Возвращает bMobileForwardEnableClusteredReflections.GetValue()
```

<a id="sym-949554"></a>

## FIOSTargetPlatformSettings::UsesDistanceFields

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 118 · function

```
bool FIOSTargetPlatformSettings::UsesDistanceFields() const
```

Возвращает результат GetIsDistanceField без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает GetIsDistanceField()
```

<a id="sym-949555"></a>

## FIOSTargetPlatformSettings::~FIOSTargetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 123 · function

```
FIOSTargetPlatformSettings::~FIOSTargetPlatformSettings()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-949556"></a>

## FIOSTargetPlatformSettings::SupportsFeature

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 130 · function

```
bool FIOSTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 130–160

```
132 Выбор ветви — switch (Feature)
134   Ветка ETargetPlatformFeatures::Packaging
135   Ветка ETargetPlatformFeatures::DeviceOutputLog
136     Возвращает true
138   Ветка ETargetPlatformFeatures::MobileRendering
139   Ветка ETargetPlatformFeatures::LowQualityLightmaps
140     Возвращает SupportsMetal()
142   Ветка ETargetPlatformFeatures::DeferredRendering
143   Ветка ETargetPlatformFeatures::HighQualityLightmaps
144     Возвращает SupportsMetalMobileSM5() || SupportsMetalMobileSM6()
146   Ветка ETargetPlatformFeatures::DistanceFieldAO
147     Возвращает UsesDistanceFields()
149   Ветка ETargetPlatformFeatures::NormalmapLAEncodingMode
150     Возвращает true
152   Ветка ETargetPlatformFeatures::SupportsMultipleConnectionTypes
153     Возвращает true
155   Ветка default
156     Выходит из ближайшего цикла или switch — break;
159 Возвращает TTargetPlatformSettingsBase<FIOSPlatformProperties>::SupportsFeature(Feature)
```

<a id="sym-949557"></a>

## FIOSTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 162 · function

```
void FIOSTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 162–202

```
164 Объявляет — static FName NAME_SF_METAL_ES3_1_IOS(TEXT("SF_METAL_ES3_1_IOS"));
165 Объявляет — static FName NAME_SF_METAL_SIM(TEXT("SF_METAL_SIM"));
166 Объявляет — static FName NAME_SF_METAL_SM5_IOS(TEXT("SF_METAL_SM5_IOS"));
167 Объявляет — static FName NAME_SF_METAL_SM6_IOS(TEXT("SF_METAL_SM6_IOS"));
168 Объявляет — static FName NAME_SF_METAL_ES3_1_TVOS(TEXT("SF_METAL_ES3_1_TVOS"));
169 Объявляет — static FName NAME_SF_METAL_SM5_TVOS(TEXT("SF_METAL_SM5_TVOS"));
171 Если (bIsTVOS)
173   Если (SupportsMetalMobileSM5())
175     Вызывает OutFormats.AddUnique(NAME_SF_METAL_SM5_TVOS)
180   Если (SupportsMetal() || !SupportsMetalMobileSM5())
182     Вызывает OutFormats.AddUnique(NAME_SF_METAL_ES3_1_TVOS)
185 Иначе
187   Если (SupportsMetal())
189     Вызывает OutFormats.AddUnique(NAME_SF_METAL_ES3_1_IOS)
192   Если (SupportsMetalMobileSM6())
194     Вызывает OutFormats.AddUnique(NAME_SF_METAL_SM6_IOS)
197   Если (SupportsMetalMobileSM5())
199     Вызывает OutFormats.AddUnique(NAME_SF_METAL_SM5_IOS)
```

<a id="sym-949558"></a>

## FIOSTargetPlatformSettings::UsesRayTracing

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 204 · function

```
bool FIOSTargetPlatformSettings::UsesRayTracing() const
```

AST · строки 204–210

```
206 Объявляет — bool bEnableRayTracing = false;
207 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bEnableRayTracing"), bEnableRayTracing, GEngineIni)
209 Возвращает bEnableRayTracing
```

<a id="sym-949559"></a>

## FIOSTargetPlatformSettings::GetRayTracingMode

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 212 · function

```
ERayTracingRuntimeMode FIOSTargetPlatformSettings::GetRayTracingMode() const
```

AST · строки 212–220

```
214 Если (!TTargetPlatformSettingsBase<FIOSPlatformProperties>::UsesRayTracing())
216   Возвращает ERayTracingRuntimeMode::Disabled
219 Возвращает TTargetPlatformSettingsBase<FIOSPlatformProperties>::ParseRuntimeRayTracingMode(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"))
```

<a id="sym-949560"></a>

## FIOSTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 222 · function

```
void FIOSTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

Передаёт управление GetAllPossibleShaderFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает GetAllPossibleShaderFormats(OutFormats)
```

<a id="sym-949561"></a>

## FIOSTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 229 · function

```
void FIOSTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 229–239

```
231 Объявляет — const bool bMobileDeferredShading = (GetMobileShadingPath() == 1);
233 Если (SupportsMetalMobileSM5() || SupportsMetalMobileSM6() || bMobileDeferredShading || GetIsMobileForwardEnableClusteredReflections())
235   Вызывает OutFormats.Add(FName(TEXT("FullHDR")))
238 Вызывает OutFormats.Add(FName(TEXT("EncodedHDR")))
```

<a id="sym-949562"></a>

## FIOSTargetPlatformSettings::GetTextureLODSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.cpp, строка 241 · function

```
const UTextureLODSettings & FIOSTargetPlatformSettings::GetTextureLODSettings() const
```

Границы Ctags · строки 241–244

```
243 Возвращает *TextureLODSettings
```

<a id="sym-949563"></a>

## FIOSTargetPlatformSettings::FIOSTargetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 28 · prototype

```
FIOSTargetPlatformSettings::FIOSTargetPlatformSettings(bool bInISTVOS,bool bInIsVisionOS)
```

[Разбор связанной реализации](symbols-0950.md#sym-949550)

Комментарий исходника

```
Default constructor.
```

<a id="sym-949564"></a>

## FIOSTargetPlatformSettings::~FIOSTargetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 33 · prototype

```
FIOSTargetPlatformSettings::~FIOSTargetPlatformSettings()
```

[Разбор связанной реализации](symbols-0950.md#sym-949555)

Комментарий исходника

```
Destructor.
```

<a id="sym-949565"></a>

## FIOSTargetPlatformSettings::SupportsFeature

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 37 · prototype

```
bool FIOSTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949556)

<a id="sym-949566"></a>

## FIOSTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 39 · prototype

```
void FIOSTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949557)

<a id="sym-949567"></a>

## FIOSTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 41 · prototype

```
void FIOSTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949560)

<a id="sym-949568"></a>

## FIOSTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 44 · prototype

```
void FIOSTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949561)

<a id="sym-949569"></a>

## FIOSTargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 46 · function

```
const class FStaticMeshLODSettings & FIOSTargetPlatformSettings::GetStaticMeshLODSettings() const
```

Границы Ctags · строки 46–49

```
48 Возвращает StaticMeshLODSettings
```

<a id="sym-949570"></a>

## FIOSTargetPlatformSettings::GetTextureLODSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 51 · prototype

```
const UTextureLODSettings & FIOSTargetPlatformSettings::GetTextureLODSettings() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949562)

<a id="sym-949571"></a>

## FIOSTargetPlatformSettings::RegisterTextureLODSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 53 · function

```
void FIOSTargetPlatformSettings::RegisterTextureLODSettings(const UTextureLODSettings * InTextureLODSettings)
```

Выполняет присваивание TextureLODSettings из InTextureLODSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в TextureLODSettings значение InTextureLODSettings
```

<a id="sym-949572"></a>

## FIOSTargetPlatformSettings::UsesDistanceFields

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 62 · prototype

```
bool FIOSTargetPlatformSettings::UsesDistanceFields() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949554)

<a id="sym-949573"></a>

## FIOSTargetPlatformSettings::UsesRayTracing

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 64 · prototype

```
bool FIOSTargetPlatformSettings::UsesRayTracing() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949558)

<a id="sym-949574"></a>

## FIOSTargetPlatformSettings::GetRayTracingMode

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 65 · prototype

```
ERayTracingRuntimeMode FIOSTargetPlatformSettings::GetRayTracingMode() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949559)

<a id="sym-949575"></a>

## FIOSTargetPlatformSettings::GetIsDistanceField

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 79 · prototype

```
bool FIOSTargetPlatformSettings::GetIsDistanceField() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949551)

<a id="sym-949576"></a>

## FIOSTargetPlatformSettings::GetMobileShadingPath

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 80 · prototype

```
int32 FIOSTargetPlatformSettings::GetMobileShadingPath() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949552)

<a id="sym-949577"></a>

## FIOSTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettings.h, строка 81 · prototype

```
bool FIOSTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949553)

<a id="sym-949578"></a>

## FIOSTargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettingsModule.cpp, строка 13 · function

```
void FIOSTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 13–16

```
15 Вызывает TargetPlatforms.Add(new FIOSTargetPlatformSettings(false, false))
```

<a id="sym-949579"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/IOSTargetPlatformSettings/Private/IOSTargetPlatformSettingsModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FIOSTargetPlatformSettingsModule,IOSTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949580"></a>

## FTVOSTargetPlatformModule::GetTargetPlatforms

Source/Developer/IOS/TVOSTargetPlatform/Private/TVOSTargetPlatformModule.cpp, строка 14 · function

```
void FTVOSTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-949581"></a>

## FTVOSTargetPlatformModule::GetTargetPlatforms

Source/Developer/IOS/TVOSTargetPlatform/Private/TVOSTargetPlatformModule.cpp, строка 18 · function

```
void FTVOSTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 18–24

```
20 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
22   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-949582"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/TVOSTargetPlatform/Private/TVOSTargetPlatformModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FTVOSTargetPlatformModule,TVOSTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949583"></a>

## FTVOSTargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/IOS/TVOSTargetPlatformControls/Private/TVOSTargetPlatformControlsModule.cpp, строка 14 · function

```
void FTVOSTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 14–28

```
16 Если (FIOSTargetPlatformControls::IsUsable())
18   Объявляет — ITargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<ITargetPlatformSettingsModule>(PlatformSettingsModuleName);
19   Если (ModuleSettings != nullptr)
21     Объявляет — TArray<ITargetPlatformSettings*> TargetPlatformSettings = ModuleSettings->GetTargetPlatformSettings();
22     Вызывает check(TargetPlatformSettings.Num() == 1)
24     Вызывает TargetPlatforms.Add(new FIOSTargetPlatformControls(true, false, false, TargetPlatformSettings[0]))
25     Вызывает TargetPlatforms.Add(new FIOSTargetPlatformControls(true, false, true, TargetPlatformSettings[0]))
```

<a id="sym-949584"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/TVOSTargetPlatformControls/Private/TVOSTargetPlatformControlsModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FTVOSTargetPlatformControlsModule,TVOSTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949585"></a>

## FTVOSTargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/IOS/TVOSTargetPlatformSettings/Private/TVOSTargetPlatformSettingsModule.cpp, строка 14 · function

```
void FTVOSTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 14–17

```
16 Вызывает TargetPlatforms.Add(new FIOSTargetPlatformSettings(true, false))
```

<a id="sym-949586"></a>

## IMPLEMENT_MODULE

Source/Developer/IOS/TVOSTargetPlatformSettings/Private/TVOSTargetPlatformSettingsModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FTVOSTargetPlatformSettingsModule,TVOSTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-949587"></a>

## UE::IoStore::Tool::FS3Params::FS3Params

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 66 · function

```
UE::IoStore::Tool::FS3Params::FS3Params(const FContext & Context)
```

AST · строки 66–78

```
68 Записывает в S3ServiceUrl значение FString(Context.Get<FStringView>(TEXT("-ServiceUrl"), FString()))
69 Записывает в S3Bucket значение FString(Context.Get<FStringView>(TEXT("-Bucket"), FString()))
70 Записывает в S3Region значение FString(Context.Get<FStringView>(TEXT("-Region"), FString()))
71 Записывает в S3AccessKey значение FString(Context.Get<FStringView>(TEXT("-AccessKey"), FString()))
72 Записывает в S3SecretKey значение FString(Context.Get<FStringView>(TEXT("-SecretKey"), FString()))
73 Записывает в S3SessionToken значение FString(Context.Get<FStringView>(TEXT("-SessionToken"), FString()))
76 Записывает в S3BucketPrefix значение FString(Context.Get<FStringView>(TEXT("-BucketPrefix"), FString()))
77 Записывает в S3MaxConcurrentUploads значение Context.Get<int32>(TEXT("-MaxConcurrentUploads"), 10)
```

<a id="sym-949588"></a>

## UE::IoStore::Tool::FS3Params::IsValid

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 80 · function

```
bool UE::IoStore::Tool::FS3Params::IsValid()
```

AST · строки 80–83

```
82 Возвращает !S3AccessKey.IsEmpty() && !S3SecretKey.IsEmpty() && !S3SessionToken.IsEmpty()
```

<a id="sym-949589"></a>

## UE::IoStore::Tool::FChunkPluginSettings::LoadFromFile

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 90 · function

```
int32 UE::IoStore::Tool::FChunkPluginSettings::LoadFromFile(const FString & SettingsFile)
```

AST · строки 90–149

```
92 Если (!SettingsFile.IsEmpty())
94   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Loading settings file '%ls'...", *SettingsFile)
96   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*SettingsFile));
97   Если (!Ar || Ar->IsError())
99     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open settings file '%ls'", *SettingsFile)
100     Возвращает -1
103   Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(Ar.Get());
105   Объявляет — TSharedPtr<FJsonValue> JsonSettings;
106   Если (!FJsonSerializer::Deserialize(*JsonReader, JsonSettings))
108     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to read settings file '%ls'", *SettingsFile)
109     Возвращает -1
112   Объявляет — TSharedPtr<FJsonObject> JsonSettingsObject = JsonSettings->AsObject();
113   Если (!JsonSettingsObject)
115     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Bad settings file '%ls'", *SettingsFile)
116     Возвращает -1
119   Если (TSharedPtr<FJsonValue> PackageSetsValue = JsonSettingsObject->TryGetField(TEXT("PackageSets")))
121     Объявляет — TSharedPtr<FJsonObject> PackageSetsObject = PackageSetsValue->AsObject();
122     Если (!PackageSetsObject)
124       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Bad settings file '%ls'", *SettingsFile)
125       Возвращает -1
128     Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : PackageSetsObject->Values)
130       Объявляет — TArray<FString> Packages;
131       Если (!PackageSetsObject->TryGetStringArrayField(Pair.Key, Packages))
133         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Bad settings file '%ls'", *SettingsFile)
134         Возвращает -1
137       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Found Package Set '%ls' with %d entries", *Pair.Key, Packages.Num())
138       Перебор — for (const FString& Package : Packages)
140         Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "->\t'%ls'", *Package)
143       Вызывает PackageSets.Add(FString(Pair.Key), MoveTemp(Packages))
148 Возвращает 0
```

<a id="sym-949590"></a>

## UE::IoStore::Tool::FChunkWriterInterface::~FChunkWriterInterface

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 157 · function

```
UE::IoStore::Tool::FChunkWriterInterface::~FChunkWriterInterface()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-949591"></a>

## UE::IoStore::Tool::FChunkWriterInterface::WriteChunk

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 158 · prototype

```
FIoStatus UE::IoStore::Tool::FChunkWriterInterface::WriteChunk(const FString & RelativeDir,FIoBuffer Chunk,const FIoHash & Hash)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949592"></a>

## UE::IoStore::Tool::FChunkWriterInterface::Flush

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 160 · prototype

```
bool UE::IoStore::Tool::FChunkWriterInterface::Flush()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949593"></a>

## UE::IoStore::Tool::FS3ChunkWriter::FS3ChunkWriter

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 168 · function

```
UE::IoStore::Tool::FS3ChunkWriter::FS3ChunkWriter(const FS3Params & S3Params)
```

AST · строки 168–173

```
168 Инициализирует — : BucketPrefix(S3Params.S3BucketPrefix), Client(FS3ClientConfig({ S3Params.S3Region, S3Params.S3ServiceUrl }), FS3ClientCredentials(S3Params.S3AccessKey, S3Params.S3SecretKey, S3Params.S3SessionToken)), UploadQueue(Client, S3Params.S3Bucket, S3Params.S3MaxConcurrentUploads)
172 Пустое тело функции.
```

<a id="sym-949594"></a>

## UE::IoStore::Tool::FS3ChunkWriter::~FS3ChunkWriter

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 175 · function

```
UE::IoStore::Tool::FS3ChunkWriter::~FS3ChunkWriter()
```

Передаёт управление UploadQueue.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–179

```
178 Вызывает UploadQueue.Flush()
```

<a id="sym-949595"></a>

## UE::IoStore::Tool::FS3ChunkWriter::WriteChunk

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 182 · function

```
FIoStatus UE::IoStore::Tool::FS3ChunkWriter::WriteChunk(const FString & RelativeDirectory,FIoBuffer Chunk,const FIoHash & Hash)
```

AST · строки 182–201

```
184 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FS3ChunkWriter::WriteChunk)
186 Объявляет — const FString HashString = LexToString(Hash);
188 Объявляет — TStringBuilder<256> Key;
189 Операция — Key << BucketPrefix << TEXT("/") << RelativeDirectory << TEXT("/") << HashString.Left(2) << TEXT("/") << HashString << UE::IoStore::Serialization::FOnDemandFileExt::Partition
195 Если (UploadQueue.Enqueue(Key, Chunk) == false)
197   Возвращает FIoStatus(EIoErrorCode::WriteError, TEXT("Failed to upload chunk"))
200 Возвращает FIoStatus(EIoErrorCode::Ok)
```

<a id="sym-949596"></a>

## UE::IoStore::Tool::FS3ChunkWriter::Flush

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 203 · function

```
bool UE::IoStore::Tool::FS3ChunkWriter::Flush()
```

AST · строки 203–212

```
205 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FS3ChunkWriter::Flush)
207 Если (!UploadQueue.Flush())
209   Возвращает false
211 Возвращает true
```

<a id="sym-949597"></a>

## UE::IoStore::Tool::FDiskChunkWriter::FDiskChunkWriter

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 225 · function

```
UE::IoStore::Tool::FDiskChunkWriter::FDiskChunkWriter(const FString & InOutputFolder)
```

AST · строки 225–228

```
226 Инициализирует — : OutputFolder(InOutputFolder)
227 Пустое тело функции.
```

<a id="sym-949598"></a>

## UE::IoStore::Tool::FDiskChunkWriter::~FDiskChunkWriter

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 230 · prototype

```
UE::IoStore::Tool::FDiskChunkWriter::~FDiskChunkWriter()
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-949599"></a>

## UE::IoStore::Tool::FDiskChunkWriter::WriteChunk

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 232 · function

```
FIoStatus UE::IoStore::Tool::FDiskChunkWriter::WriteChunk(const FString & Directory,FIoBuffer Chunk,const FIoHash & Hash)
```

AST · строки 232–269

```
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDiskChunkWriter::WriteChunk)
236 Объявляет — IFileManager& FileMgr = IFileManager::Get();
237 Объявляет — const FString HashString = LexToString(Hash);
239 Объявляет — TStringBuilder<256> Sb;
240 Операция — Sb << OutputFolder << TEXT("/") << Directory << TEXT("/") << HashString.Left(2)
242 Объявляет — bool bTree = true;
243 Если (FileMgr.MakeDirectory(Sb.ToString(), bTree) == false)
245   Возвращает FIoStatusBuilder(EIoErrorCode::WriteError) << TEXT("Failed to create directory '") << FString(Sb.ToString()) << TEXT("'")
251 Операция — Sb << TEXT("/") << HashString << UE::IoStore::Serialization::FOnDemandFileExt::Partition
253 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(Sb.ToString()));
255 Если (!Ar.IsValid())
257   Возвращает FIoStatusBuilder(EIoErrorCode::WriteError) << TEXT("Failed to open handle to write file '") << FString(Sb.ToString()) << TEXT("'")
260 Вызывает Ar->Serialize((void*)Chunk.GetView().GetData(), Chunk.GetView().GetSize())
262 Если (!Ar->Close())
264   Возвращает FIoStatusBuilder(EIoErrorCode::WriteError) << TEXT("Failed to write to file '") << FString(Sb.ToString()) << TEXT("'")
267 Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Writing file '%ls' (%.2lf KiB)", Sb.ToString(), double(Chunk.GetView().GetSize()) / 1024.0)
268 Возвращает EIoErrorCode::Ok
```

<a id="sym-949600"></a>

## UE::IoStore::Tool::FDiskChunkWriter::Flush

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 271 · function

```
bool UE::IoStore::Tool::FDiskChunkWriter::Flush()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–274

```
273 Возвращает true
```

<a id="sym-949601"></a>

## UE::IoStore::Tool::FChunkOutput::FChunkOutput

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 294 · function

```
UE::IoStore::Tool::FChunkOutput::FChunkOutput(const FString & HostGroupName,const FString & Platform,const FString & BuildVersion)
```

AST · строки 294–305

```
296 Объявляет — const TCHAR* ChunksDirectory = TEXT("");
298 Вызывает InstallOnDemandToc.SetMetadata(BuildVersion, Platform)
299 Вызывает InstallOnDemandToc.SetChunksDirectory(ChunksDirectory)
300 Вызывает InstallOnDemandToc.SetHostGroup(HostGroupName)
302 Вызывает StreamOnDemandToc.SetMetadata(BuildVersion, Platform)
303 Вызывает StreamOnDemandToc.SetChunksDirectory(ChunksDirectory)
304 Вызывает StreamOnDemandToc.SetHostGroup(HostGroupName)
```

<a id="sym-949602"></a>

## UE::IoStore::Tool::FChunkOutput::GetToc

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 307 · function

```
FOnDemandTocWriter & UE::IoStore::Tool::FChunkOutput::GetToc(EOnDemandContainerEntryFlags Flags)
```

Границы Ctags · строки 307–317

```
309 Если (EnumHasAnyFlags(Flags, EOnDemandContainerEntryFlags::InstallOnDemand))
311   Возвращает InstallOnDemandToc
313 Иначе
315   Возвращает StreamOnDemandToc
```

<a id="sym-949603"></a>

## UE::IoStore::Tool::ChunkContainer

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 328 · function

```
int32 UE::IoStore::Tool::ChunkContainer(const FString & ContainerUTocPath,EOnDemandContainerEntryFlags ContainerFlags,const FChunkParams & Input,FChunkOutput & Output)
```

AST · строки 328–406

```
330 Объявляет — using namespace UE::IoStore::Tool::Upload;
332 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkPluginCommand::ChunkContainer)
334 Вызывает check(Input.ChunkWriter.IsValid())
336 Объявляет — TConstArrayView<FString> FileNames(&ContainerUTocPath, 1);
337 Объявляет — TPagedArray<FContainerData> Containers;
338 Объявляет — const bool bIgnoreContainerFlags = true;
339 Если (FIoStatus Status = LoadContainers( FileNames, Input.EncryptionKeys, Containers, bIgnoreContainerFlags); !Status.IsOk())
345   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open container '%ls' for reading due to: %ls", *ContainerUTocPath, *Status.ToString())
347   Возвращает -1
350 Если (Containers.IsEmpty())
352   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load container '%ls'", *ContainerUTocPath)
353   Возвращает -1
356 Объявляет — const FTagSets& TagSets = Input.Settings.PackageSets;
357 Если (EnumHasAnyFlags(ContainerFlags, EOnDemandContainerEntryFlags::InstallOnDemand) && !TagSets.IsEmpty())
360   Если (Containers[0].Header.GetSize() > 0)
362     Если (FIoStatus Status = CreateTagSets(TagSets, Containers[0]); !Status.IsOk())
364       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to create tag set(s) for container '%ls' due to: %ls", *ContainerUTocPath, *Status.ToString())
366       Возвращает -1
371 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Processing container '%ls'", *ContainerUTocPath)
373 Объявляет — FOnDemandTocWriter& TocWriter = Output.GetToc(ContainerFlags);
375 Объявляет — auto WriteChunk = [&Input](FIoBuffer Chunk, const FIoHash& Hash) -> FIoStatus { return Input.ChunkWriter->WriteChunk(Input.ChunksRelativeFolder, Chunk, Hash); };
380 Объявляет — FChunkValidationSettings ValidationSettings { .bValidate = Input.bValidateChunks, .MaxRawChunkSize = 32 << 20 };
386 Объявляет — TSet<FIoHash> ExistingChunks;
387 Если (FIoStatus Status = UploadContainer( Containers[0], Input.EncryptionKeys, Input.MaxPartitionSize, ContainerFlags, ExistingChunks, MoveTemp(WriteChunk), TocWriter, ValidationSettings); !Status.IsOk())
397   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to process container '%ls' due to: %ls", *ContainerUTocPath, *Status.ToString())
399   Возвращает -1
402 Вызывает Output.ContainerFilePaths.Add(ContainerUTocPath)
403 Вызывает Containers[0].Reader->GetContainerFilePaths(Output.ContainerFilePaths)
405 Возвращает 0
```

<a id="sym-949604"></a>

## UE::IoStore::Tool::ChunkContainer::__anon8796e6820102

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 376 · function

```
FIoStatus UE::IoStore::Tool::ChunkContainer::__anon8796e6820102(FIoBuffer Chunk, const FIoHash& Hash)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [&Input]
377 Возвращает Input.ChunkWriter->WriteChunk(Input.ChunksRelativeFolder, Chunk, Hash)
```

<a id="sym-949605"></a>

## UE::IoStore::Tool::WriteOnDemandToc

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 408 · function

```
int32 UE::IoStore::Tool::WriteOnDemandToc(EOnDemandContainerEntryFlags TocFlags,FOnDemandTocWriter & OnDemandToc,const FString & ContainerName,const FString & OutputFolder,FChunkPluginStats & OutStats)
```

AST · строки 408–440

```
410 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkPluginCommand::WriteOnDemandToc)
412 Объявляет — IFileManager& FileMgr = IFileManager::Get();
414 Объявляет — FString Filename = FPathViews::SetExtension(ContainerName, UE::IoStore::Serialization::FOnDemandFileExt::Toc);
415 Вызывает Filename.ToLowerInline()
417 Объявляет — const FString TocPath = OutputFolder / Filename;
419 Объявляет — TIoStatusOr<uint64> Status = OnDemandToc.Write(TocPath);
420 Если (!Status.IsOk())
422   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to serialize on-demand container TOC '%ls', reason: %ls", *TocPath, *Status.Status().ToString())
423   Возвращает -1
426 Объявляет — const uint64 TocSize = Status.ConsumeValueOrDie();
428 Если (EnumHasAnyFlags(TocFlags, EOnDemandContainerEntryFlags::InstallOnDemand))
430   Обновляет OutStats.IADTocSize операцией += с TocSize
432 Иначе
434   Обновляет OutStats.IASTocSize операцией += с TocSize
437 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Saved on-demand container TOC '%ls' (%.2lf KiB)", *TocPath, static_cast<double>(TocSize) / 1024.0)
439 Возвращает 0
```

<a id="sym-949606"></a>

## UE::IoStore::Tool::ChunkPluginCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/ChunkPlugin.cpp, строка 443 · function

```
int32 UE::IoStore::Tool::ChunkPluginCommandEntry(const FContext & Context)
```

AST · строки 443–690

```
445 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkPluginCommand)
449 Объявляет — const FString Platform = FString(Context.Get<FStringView>(TEXT("-Platform"), FString()));
450 Объявляет — const FString BuildVersion = FString(Context.Get<FStringView>(TEXT("-BuildVersion"), FString()));
451 Объявляет — const FString OnDemandTocName = FString(Context.Get<FStringView>(TEXT("-OnDemandTocName"), FString()));
452 Объявляет — const FString InputFolder = FString(Context.Get<FStringView>(TEXT("-InputFolder"), FString()));
453 Объявляет — const FString InOutputFolder = FString(Context.Get<FStringView>(TEXT("-OutputFolder"), FString()));
454 Объявляет — const FString IntermediateFolder = FString(Context.Get<FStringView>(TEXT("-IntermediateFolder"), FString()));
455 Объявляет — FString SettingsFile = FString(Context.Get<FStringView>(TEXT("-SettingsFile"), FString()));
456 Объявляет — FString OutputStatsJson = FString(Context.Get<FStringView>(TEXT("-OutputStatsJson"), FString()));
457 Объявляет — const FString HostGroupName = FString(Context.Get<FStringView>(TEXT("-HostGroupName"), FString()));
458 Объявляет — int32 PartitionSize = Context.Get<int32>(TEXT("-MaxPartitionSize"), Upload::FUploadSettings::DefaultPartitionSize);
460 Объявляет — const bool bSupportInstalledContainers = !Context.Get<bool>(TEXT("-SkipInstallOnDemand"), false);
461 Объявляет — const bool bSupportStreamingContainers = !Context.Get<bool>(TEXT("-SkipStreamOnDemand"), false);
463 Объявляет — FS3Params S3Params(Context);
465 Объявляет — const bool bIncludeSigPak = Context.Get<bool>(TEXT("-IncludeSigPak"), false);
466 Объявляет — const bool bDeleteContainerFiles = !Context.Get<bool>(TEXT("-KeepContainerFiles"), false);
467 Объявляет — const bool bValidateChunks = Context.Get<bool>(TEXT("-ValidateChunks"), false);
469 Объявляет — FString OutputFolder = InOutputFolder;
470 Объявляет — FString ContainerFolder = InputFolder;
471 Объявляет — FString IoStoreRelativeFolder = "iostore";
472 Объявляет — FString ChunksRelativeFolder = IoStoreRelativeFolder / TEXT("chunks");
474 Вызывает FPaths::NormalizeDirectoryName(ContainerFolder)
475 Вызывает FPaths::NormalizeDirectoryName(OutputFolder)
476 Вызывает FPaths::NormalizeFilename(SettingsFile)
477 Вызывает FPaths::NormalizeFilename(OutputStatsJson)
479 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "I/O store chunk plugin:")
480 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "----------------------------------------")
481 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tBuildVersion: %ls", *BuildVersion)
482 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tPlatform: %ls", *Platform)
483 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tOnDemandTocName: %ls", *OnDemandTocName)
484 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tInputFolder: %ls", *InputFolder)
485 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tOutputFolder: %ls", *OutputFolder)
486 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tIntermediateFolder: %ls", *IntermediateFolder)
487 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tSkipInstallOnDemand: %ls", !bSupportInstalledContainers ? TEXT("true") : TEXT("false"))
488 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tSkipStreamOnDemand: %ls", !bSupportStreamingContainers ? TEXT("true") : TEXT("false"))
489 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tSettingsFile: %ls", *SettingsFile)
490 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tOutputStatsJson: %ls", *OutputStatsJson)
491 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tIncludeSigPak: %ls", bIncludeSigPak ? TEXT("true") : TEXT("false"))
492 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tDeleteContainerFiles: %ls", bDeleteContainerFiles ? TEXT("true") : TEXT("false"))
493 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\tValidateChunks: %ls", bValidateChunks ? TEXT("true") : TEXT("false"))
495 Объявляет — FChunkParams Input;
496 Записывает в Input.ChunksRelativeFolder значение ChunksRelativeFolder
497 Записывает в Input.bValidateChunks значение bValidateChunks
498 Записывает в Input.MaxPartitionSize значение FMath::Clamp(PartitionSize, 0, Upload::FUploadSettings::MaxPartitionSize)
500 Объявляет — IFileManager& FileMgr = IFileManager::Get();
502 Если (S3Params.IsValid())
504   Записывает в Input.ChunkWriter значение MakeUnique<FS3ChunkWriter>(S3Params)
506 Иначе
508   Записывает в Input.ChunkWriter значение MakeUnique<FDiskChunkWriter>(OutputFolder)
511 Если (int32 Result = Input.Settings.LoadFromFile(SettingsFile); Result < 0)
513   Возвращает Result
517 Объявляет — FKeyChain KeyChain = Common::LoadCryptoKeys(Context);
518 Перебор — for (const TPair<FGuid, FNamedAESKey>& KeyPair : KeyChain.GetEncryptionKeys())
520   Вызывает Input.EncryptionKeys.Add(KeyPair.Key, KeyPair.Value.Key)
524 Если (FileMgr.DirectoryExists(*ContainerFolder) == false)
526   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Directory '%ls' does not exist", *ContainerFolder)
527   Возвращает -1
530 Объявляет — TArray<FString> ContainerFilenames;
531 Вызывает FileMgr.FindFiles(ContainerFilenames, *ContainerFolder, TEXT("*.utoc"))
532 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Found %d container files(s)", ContainerFilenames.Num())
534 Если (!bSupportInstalledContainers && !bSupportStreamingContainers)
536   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Neither Installed or Streaming containers were requested")
537   Возвращает -1
540 Объявляет — FChunkOutput Output(HostGroupName, Platform, BuildVersion);
542 Перебор — for (const FString& Filename : ContainerFilenames)
544   Объявляет — const FString FullPath = ContainerFolder / Filename;
547   Объявляет — const bool bIsStreamOnDemandContainer = FullPath.Contains(TEXT("OnDemand"));
549   Объявляет — EOnDemandContainerEntryFlags ContainerFlags = EOnDemandContainerEntryFlags::None;
551   Если (bSupportStreamingContainers && bIsStreamOnDemandContainer)
553     Записывает в ContainerFlags значение EOnDemandContainerEntryFlags::StreamOnDemand
555   Иначе
555     Если (bSupportInstalledContainers && !bIsStreamOnDemandContainer)
557       Записывает в ContainerFlags значение EOnDemandContainerEntryFlags::InstallOnDemand
559     Иначе
561       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Skipping container '%ls'", *FullPath)
562       Переходит к следующей итерации — continue;
565   Если (int32 Result = ChunkContainer(FullPath, ContainerFlags, Input, Output); Result < 0)
567     Возвращает Result
571 Если (bDeleteContainerFiles)
573   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkPluginCommand::DeleteContainerFiles)
575   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Deleting chunked  containers...")
577   Перебор — for (const FString& Path : Output.ContainerFilePaths)
579     Если (FileMgr.FileExists(*Path))
581       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Deleting '%ls'", *Path)
582       Если (!FileMgr.Delete(*Path, /*RequireExists*/true))
584         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to delete '%ls'", *Path)
591 Если (bIncludeSigPak)
593   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Adding additional file(s) to the on-demand container TOC is no longer supported")
598 Объявляет — const FString OnDemandTocOutputFolder = OutputFolder / IoStoreRelativeFolder;
600 Если (bSupportInstalledContainers && !Output.InstallOnDemandToc.IsEmpty())
602   Если (int32 Result = WriteOnDemandToc(EOnDemandContainerEntryFlags::InstallOnDemand, Output.InstallOnDemandToc, OnDemandTocName, OnDemandTocOutputFolder, Output.Stats); Result < 0)
604     Возвращает Result
608 Если (bSupportStreamingContainers && !Output.StreamOnDemandToc.IsEmpty())
611   Если (int32 Result = WriteOnDemandToc(EOnDemandContainerEntryFlags::StreamOnDemand, Output.StreamOnDemandToc, OnDemandTocName + TEXT("ondemand"), OnDemandTocOutputFolder, Output.Stats); Result < 0)
613     Возвращает Result
618 Если (bDeleteContainerFiles)
620   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkPluginCommand::WriteDummyContainerFiles)
622   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Replacing .utoc for chunked  containers...")
624   Перебор — for (const FString& SourcePath : Output.ContainerFilePaths)
626     Если (!SourcePath.EndsWith(TEXT(".utoc")))
628       Переходит к следующей итерации — continue;
631     Объявляет — FNameBuilder NameBuilder;
632     Операция — NameBuilder << BuildVersion << FPathViews::GetBaseFilename(SourcePath) << TEXTVIEW("dummy")
634     Объявляет — FIoContainerSettings ContainerSettings;
635     Записывает в ContainerSettings.ContainerId значение FIoContainerId::FromName(FName(NameBuilder))
637     Объявляет — const FString FullPath = ContainerFolder / FPaths::GetCleanFilename(SourcePath);
639     Объявляет — FIoStoreTocResource Toc;
641     Объявляет — TIoStatusOr<uint64> Status = FIoStoreTocResource::Write(*FullPath, Toc, 0, 0, ContainerSettings);
642     Если (!Status.IsOk())
644       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to write dummy container '%ls' (%ls)", *FullPath, *Status.Status().ToString())
645       Возвращает -1
648     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Wrote dummy file '%ls' (%.2lf KiB)", *FullPath, double(Status.ValueOrDie()) / 1024)
652 Если (!Input.ChunkWriter->Flush())
654   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Writer error: Failed to upload chunk(s)")
655   Возвращает -1
658 Если (!OutputStatsJson.IsEmpty())
660   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChunkPluginCommand::WritStatisticsFile)
662   Объявляет — TUniquePtr<FArchive> FileWriter(FileMgr.CreateFileWriter(*OutputStatsJson));
663   Если (!FileWriter)
665     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Failed writing stats file '%ls'", *OutputStatsJson)
666     Возвращает -1
670   Объявляет — TSharedRef<TJsonWriter<UTF8CHAR>> JsonWriter = TJsonWriterFactory<UTF8CHAR>::Create(FileWriter.Get());
671   Вызывает Output.Stats.ToJson(JsonWriter, false)
673   Если (!JsonWriter->Close())
675     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Failed writing stats file '%ls'", *OutputStatsJson)
676     Возвращает -1
680   Если (!FileWriter->Close())
682     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Failed writing stats file '%ls'", *OutputStatsJson)
683     Возвращает -1
686   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Stats file written to '%ls'", *OutputStatsJson)
689 Возвращает 0
```

<a id="sym-949607"></a>

## UE::IoStore::Tool::Error::FBase::FBase

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 24 · function

```
UE::IoStore::Tool::Error::FBase::FBase(const TCHAR * Ever,FStringView Not)
```

AST · строки 24–24

```
24 Инициализирует — : What(Ever), Why(Not)
24 Пустое тело функции.
```

<a id="sym-949608"></a>

## UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 33 · prototype

```
UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR(FMissingValue)
```

[Одноимённые определения макроса](macros.md#macro-1536)

<a id="sym-949609"></a>

## UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 34 · prototype

```
UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR(FCommandNotFound)
```

[Одноимённые определения макроса](macros.md#macro-1536)

<a id="sym-949610"></a>

## UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 35 · prototype

```
UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR(FBoolPositional)
```

[Одноимённые определения макроса](macros.md#macro-1536)

<a id="sym-949611"></a>

## UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 36 · prototype

```
UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR(FUnexpectedValue)
```

[Одноимённые определения макроса](macros.md#macro-1536)

<a id="sym-949612"></a>

## UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 37 · prototype

```
UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR(FUnknownKey)
```

[Одноимённые определения макроса](macros.md#macro-1536)

<a id="sym-949613"></a>

## UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 38 · prototype

```
UE::IoStore::Tool::Error::MAKE_IASTOOL_ERROR(FCommandAbort)
```

[Одноимённые определения макроса](macros.md#macro-1536)

<a id="sym-949614"></a>

## UE::IoStore::Tool::FatalError

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 46 · function

```
requires std::is_base_of<Error::FBase,ErrorType>::value void UE::IoStore::Tool::FatalError(ArgTypes &&...Args)
```

AST · строки 46–49

```
48 Выбрасывает исключение — throw ErrorType(Forward<ArgTypes>(Args)...);
```

<a id="sym-949615"></a>

## UE::IoStore::Tool::WriteLine

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 54 · function

```
void UE::IoStore::Tool::WriteLine(const TCHAR * Format,...)
```

AST с фрагментами · строки 54–65

```
56 Объявляет — va_list VaList;
57 Вызывает va_start(VaList, Format)
58 Операция — ON_SCOPE_EXIT { va_end(VaList); }
60 Объявляет — TCHAR Buffer[256];
61 Вызывает FCString::GetVarArgs(Buffer, UE_ARRAY_COUNT(Buffer), Format, VaList)
63 Объявляет — static FName Category = FName("IasTool");
64 Вызывает GLog->Serialize(Buffer, ELogVerbosity::Type::Display, Category)
```

<a id="sym-949616"></a>

## UE::IoStore::Tool::IsAnAstleySingleFrom91

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 68 · function

```
bool UE::IoStore::Tool::IsAnAstleySingleFrom91(const TCHAR * Cassette)
```

AST · строки 68–85

```
70 Если (Cassette[0] != '-' && Cassette[0] != '/')
72   Возвращает false
75 Объявляет — FStringView Cd = Cassette + 1;
76 Перебор — for (const TCHAR* TwelveInch : { TEXT("help"), TEXT("h"), TEXT("?"), TEXT("-help") }) // '/-help' :)
78   Если (Cd.Equals(TwelveInch, ESearchCase::IgnoreCase))
80     Возвращает true
84 Возвращает false
```

<a id="sym-949617"></a>

## UE::IoStore::Tool::TArgumentParse::GetParser

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 96 · function

```
ParseFunc * UE::IoStore::Tool::TArgumentParse::GetParser()
```

AST · строки 96–102

```
98 Возвращает [] (void* Out, FStringView Input) { auto* Inner = (Type*)Out; LexFromString(*Inner, Input); }
```

<a id="sym-949618"></a>

## UE::IoStore::Tool::TArgumentParse::GetParser::__anona29153d90102

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 98 · function

```
UE::IoStore::Tool::TArgumentParse::GetParser::__anona29153d90102(void* Out, FStringView Input)
```

Лямбда AST · строки 98–101

```
98 Захват лямбды — []
99 Объявляет — auto* Inner = (Type*)Out;
100 Вызывает LexFromString(*Inner, Input)
```

<a id="sym-949619"></a>

## UE::IoStore::Tool::TArgumentParse::GetParser

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 109 · function

```
ParseFunc * UE::IoStore::Tool::TArgumentParse::GetParser()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 109–109

```
109 Возвращает nullptr
```

<a id="sym-949620"></a>

## UE::IoStore::Tool::TArgumentParse::GetParser

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 116 · function

```
ParseFunc * UE::IoStore::Tool::TArgumentParse::GetParser()
```

AST · строки 116–122

```
118 Возвращает [] (void* Out, FStringView Input) { auto* Inner = (FStringView*)Out; new (Inner) FStringView(Input); }
```

<a id="sym-949621"></a>

## UE::IoStore::Tool::TArgumentParse::GetParser::__anona29153d90202

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 118 · function

```
UE::IoStore::Tool::TArgumentParse::GetParser::__anona29153d90202(void* Out, FStringView Input)
```

Лямбда AST · строки 118–121

```
118 Захват лямбды — []
119 Объявляет — auto* Inner = (FStringView*)Out;
120 Операция — new (Inner) FStringView(Input)
```

<a id="sym-949622"></a>

## UE::IoStore::Tool::Parse

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 126 · function

```
void UE::IoStore::Tool::Parse(const FArgument & Argument,void * Out,FStringView Input)
```

AST · строки 126–131

```
128 Операция — static_assert(sizeof(PTRINT) == sizeof(ParseFunc*));
129 Объявляет — auto* Parser = (ParseFunc*)(Argument.Inner);
130 Возвращает Parser(Out, Input)
```

<a id="sym-949623"></a>

## UE::IoStore::Tool::MakeArgument

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 135 · function

```
FArgument UE::IoStore::Tool::MakeArgument(FStringView Name,FStringView Desc)
```

AST · строки 135–140

```
137 Операция — static_assert(alignof(Type) <= FArgument::ValueAlign);
138 Операция — static_assert(sizeof(Type) <= FArgument::ValueSize);
139 Возвращает { Name, Desc, PTRINT(TArgumentParse<Type>::GetParser()) }
```

<a id="sym-949624"></a>

## UE::IoStore::Tool::TARGUMENT_IMPL

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 147 · function

```
FStringView UE::IoStore::Tool::TARGUMENT_IMPL(bool)
```

Границы Ctags · строки 147–161

```
160 Пустое тело функции.
```

<a id="sym-949625"></a>

## UE::IoStore::Tool::FArgumentSet::operator FArgument

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 164 · function

```
UE::IoStore::Tool::FArgumentSet::operator FArgument() const
```

Границы Ctags · строки 164–167

```
166 Возвращает { FStringView(), FStringView(), 0 - PTRINT(this) }
```

<a id="sym-949626"></a>

## UE::IoStore::Tool::FContext::FContext

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 172 · function

```
UE::IoStore::Tool::FContext::FContext(const FArguments & InArguments,int32 ArgC,const TCHAR * const * ArgV)
```

AST · строки 172–281

```
174 Вызывает SetArguments(InArguments)
176 Объявляет — auto NextArg = [&ArgC, &ArgV, i=int32(1), Pending=FStringView()] () mutable -> FStringView { ArgC--; if (auto Ret = Pending; !Ret.IsEmpty()) { Pending.Reset(); return Ret.Mid(Ret[0] == '='); } const TCHAR* Arg = ArgV[i++]; if (Arg[0] != '-') { return FStringView(Arg); } const TCHAR* End = Arg; for (uint32 c = *End; c == '-' || uint32('z' - (c | 0x20)) <= 26; c = *++End); Pending = FStringView(End); ArgC += (Pending.IsEmpty() == false); return FStringView(Arg, int32(ptrdiff_t(End - Arg))); };
196 Объявляет — int32 PendingOptional = -1;
197 Объявляет — auto HandleOptional = [this, &PendingOptional] (FStringView Arg) { if (int32 i = PendingOptional; i >= 0) { if (Arg.IsEmpty() || Arg[0] == '-') { FArgument Argument = Arguments[i]; FatalError<Error::FMissingValue>(Argument.Name); } Parse(Arguments[i], Values[i].Buffer, Arg); SetMask |= 1ull << uint64(i); PendingOptional = -1; return; } for (int32 i = 0, n = Arguments.Num(); i < n; ++i) { FArgument& Argument = Arguments[i]; if (Argument.Name != Arg) { continue; } if (Argument.Inner != 0) { PendingOptional = i; return; } Values[i].Buffer[0] = 1; SetMask |= 1ull << uint64(i); return; } FatalError<Error::FUnknownKey>(Arg); };
234 Объявляет — int32 PositionalIndex = -1;
235 Объявляет — auto HandlePositional = [this, &PositionalIndex] (FStringView Arg) { for (;;) { ++PositionalIndex; if (PositionalIndex >= Arguments.Num()) { FatalError<Error::FUnexpectedValue>(Arg); } if (Arguments[PositionalIndex].Name[0] != '-') { break; } } FArgument& Argument = Arguments[PositionalIndex]; if (Argument.Inner == 0) { FatalError<Error::FBoolPositional>(Arg); } Parse(Argument, Values[PositionalIndex].Buffer, Arg); SetMask |= 1ull << uint64(PositionalIndex); };
261 Вызывает Values.SetNum(Arguments.Num())
263 Цикл с условием — while (ArgC > 1)
265   Объявляет — FStringView Arg = NextArg();
266   Если (Arg == TEXT("--"))
268     Выходит из ближайшего цикла или switch — break;
271   Операция — (PendingOptional >= 0 || Arg[0] == '-') ? HandleOptional(Arg) : HandlePositional(Arg)
276 Если (PendingOptional >= 0)
278   Объявляет — FArgument Argument = Arguments[PendingOptional];
279   Вызывает FatalError<Error::FMissingValue>(Argument.Name)
```

<a id="sym-949627"></a>

## UE::IoStore::Tool::FContext::FContext::__anona29153d90302

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 177 · function

```
FStringView UE::IoStore::Tool::FContext::FContext::__anona29153d90302()
```

Лямбда AST · строки 177–194

```
176 Захват лямбды — [&ArgC, &ArgV, i=int32(1), Pending=FStringView()]
178 Операция — ArgC--
179 Если (auto Ret = Pending; !Ret.IsEmpty())
181   Вызывает Pending.Reset()
182   Возвращает Ret.Mid(Ret[0] == '=')
184 Объявляет — const TCHAR* Arg = ArgV[i++];
185 Если (Arg[0] != '-')
187   Возвращает FStringView(Arg)
189 Объявляет — const TCHAR* End = Arg;
190 Цикл — for (uint32 c = *End; c == '-' || uint32('z' - (c | 0x20)) <= 26; c = *++End)
190   Операция — ;
191 Записывает в Pending значение FStringView(End)
192 Обновляет ArgC операцией += с (Pending.IsEmpty() == false)
193 Возвращает FStringView(Arg, int32(ptrdiff_t(End - Arg)))
```

<a id="sym-949628"></a>

## UE::IoStore::Tool::FContext::FContext::__anona29153d90402

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 198 · function

```
UE::IoStore::Tool::FContext::FContext::__anona29153d90402(FStringView Arg)
```

Лямбда AST · строки 198–232

```
197 Захват лямбды — [this, &PendingOptional]
199 Если (int32 i = PendingOptional; i >= 0)
201   Если (Arg.IsEmpty() || Arg[0] == '-')
203     Объявляет — FArgument Argument = Arguments[i];
204     Вызывает FatalError<Error::FMissingValue>(Argument.Name)
206   Вызывает Parse(Arguments[i], Values[i].Buffer, Arg)
207   Обновляет SetMask операцией |= с 1ull << uint64(i)
208   Записывает в PendingOptional значение -1
209   Завершает вызов без значения
212 Цикл — for (int32 i = 0, n = Arguments.Num(); i < n; ++i)
214   Объявляет — FArgument& Argument = Arguments[i];
215   Если (Argument.Name != Arg)
217     Переходит к следующей итерации — continue;
220   Если (Argument.Inner != 0)
222     Записывает в PendingOptional значение i
223     Завершает вызов без значения
226   Записывает в Values[i].Buffer[0] значение 1
227   Обновляет SetMask операцией |= с 1ull << uint64(i)
228   Завершает вызов без значения
231 Вызывает FatalError<Error::FUnknownKey>(Arg)
```

<a id="sym-949629"></a>

## UE::IoStore::Tool::FContext::FContext::__anona29153d90502

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 236 · function

```
UE::IoStore::Tool::FContext::FContext::__anona29153d90502(FStringView Arg)
```

Лямбда AST · строки 236–259

```
235 Захват лямбды — [this, &PositionalIndex]
237 Цикл — for (;;)
239   Операция — ++PositionalIndex
240   Если (PositionalIndex >= Arguments.Num())
242     Вызывает FatalError<Error::FUnexpectedValue>(Arg)
245   Если (Arguments[PositionalIndex].Name[0] != '-')
247     Выходит из ближайшего цикла или switch — break;
251 Объявляет — FArgument& Argument = Arguments[PositionalIndex];
252 Если (Argument.Inner == 0)
254   Вызывает FatalError<Error::FBoolPositional>(Arg)
257 Вызывает Parse(Argument, Values[PositionalIndex].Buffer, Arg)
258 Обновляет SetMask операцией |= с 1ull << uint64(PositionalIndex)
```

<a id="sym-949630"></a>

## UE::IoStore::Tool::FContext::SetArguments

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 284 · function

```
void UE::IoStore::Tool::FContext::SetArguments(const FArguments & Input)
```

AST · строки 284–297

```
286 Перебор — for (const FArgument& Item : Input)
288   Если (Item.Inner >= 0)
290     Вызывает Arguments.Add(Item)
291     Переходит к следующей итерации — continue;
294   Объявляет — const auto* Set = (FArgumentSet*)(0 - Item.Inner);
295   Вызывает SetArguments(Set->Arguments)
```

<a id="sym-949631"></a>

## UE::IoStore::Tool::FContext::FindArgument

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 300 · function

```
uint32 UE::IoStore::Tool::FContext::FindArgument(FStringView Name) const
```

AST · строки 300–311

```
302 Перебор — for (const FArgument& Argument : Arguments)
304   Если (Argument.Name == Name)
306     Возвращает uint32(ptrdiff_t(&Argument - Arguments.GetData()))
310 Вызывает FatalError<Error::FUnknownKey>(Name)
```

<a id="sym-949632"></a>

## UE::IoStore::Tool::FContext::OnMissingValue

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 314 · function

```
void UE::IoStore::Tool::FContext::OnMissingValue(FStringView Name) const
```

AST · строки 314–317

```
316 Вызывает FatalError<Error::FMissingValue>(Name)
```

<a id="sym-949633"></a>

## UE::IoStore::Tool::FContext::Abort

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 320 · function

```
void UE::IoStore::Tool::FContext::Abort(const TCHAR * Reason) const
```

AST · строки 320–323

```
322 Вызывает FatalError<Error::FCommandAbort>(Reason)
```

<a id="sym-949634"></a>

## UE::IoStore::Tool::IterArguments

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 327 · function

```
void UE::IoStore::Tool::IterArguments(const FArguments & Arguments,const Lambda & Callback)
```

AST · строки 327–340

```
329 Перебор — for (const FArgument& Argument : Arguments)
331   Если (Argument.Inner >= 0)
333     Вызывает Callback(Argument)
334     Переходит к следующей итерации — continue;
337   Объявляет — const auto* Set = (FArgumentSet*)(0 - Argument.Inner);
338   Вызывает IterArguments(Set->Arguments, Callback)
```

<a id="sym-949635"></a>

## UE::IoStore::Tool::FCommand::FCommand

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 345 · function

```
UE::IoStore::Tool::FCommand::FCommand(EntryFunc * InEntry,FStringView InName,FStringView InDesc,FArguments && InArguments)
```

AST · строки 345–353

```
351 Вызывает Initialize(InEntry, InName, InDesc, MoveTemp(InArguments))
352 Записывает в FCommand::Head() значение this
```

<a id="sym-949636"></a>

## UE::IoStore::Tool::FCommand::Initialize

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 356 · function

```
void UE::IoStore::Tool::FCommand::Initialize(EntryFunc * InEntry,FStringView InName,FStringView InDesc,FArguments && InArguments)
```

AST · строки 356–366

```
362 Записывает в Entry значение InEntry
363 Записывает в Name значение InName
364 Записывает в Desc значение InDesc
365 Записывает в Arguments значение InArguments
```

<a id="sym-949637"></a>

## UE::IoStore::Tool::FCommand::Head

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 369 · function

```
FCommand * & UE::IoStore::Tool::FCommand::Head()
```

Границы Ctags · строки 369–373

```
371 Объявляет — static FCommand* Instance;
372 Возвращает Instance
```

<a id="sym-949638"></a>

## UE::IoStore::Tool::FCommand::GetContext

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 376 · function

```
FContext UE::IoStore::Tool::FCommand::GetContext(int32 ArgC,const TCHAR * const * ArgV) const
```

Возвращает результат FContext с аргументами Arguments, ArgC, ArgV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает FContext(Arguments, ArgC, ArgV)
```

<a id="sym-949639"></a>

## UE::IoStore::Tool::FCommand::Usage

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 382 · function

```
void UE::IoStore::Tool::FCommand::Usage() const
```

AST · строки 382–438

```
384 Если (!Desc.IsEmpty())
386   Вызывает WriteLine(TEXT("%s"), *WriteToString<128>(Desc))
387   Вызывает WriteLine(TEXT(""))
390 Объявляет — bool bHasOpts = false;
392 Объявляет — TStringBuilder<128> UsageLine;
393 Операция — UsageLine << TEXT("  ")
394 Операция — UsageLine << Name
395 Вызывает IterArguments(Arguments, [&bHasOpts, &UsageLine] (const FArgument& Argument) { if (Argument.Name.StartsWith('-')) { bHasOpts = true; return; } UsageLine << TEXT(" <"); UsageLine << Argument.Name; UsageLine << TEXT(">"); })
408 Если (bHasOpts)
410   Операция — UsageLine << TEXT(" [Options]")
413 Вызывает WriteLine(TEXT("Usage:"))
414 Вызывает WriteLine(TEXT("  %s"), *UsageLine)
416 Если (!bHasOpts)
418   Завершает вызов без значения
421 Вызывает WriteLine(TEXT(""))
422 Вызывает WriteLine(TEXT("Options:"))
423 Вызывает IterArguments(Arguments, [] (const FArgument& Argument) { if (!Argument.Name.StartsWith('-')) { return; } const TCHAR* Suffix = (Argument.Inner != 0) ? TEXT("=<value>") : TEXT(""); WriteLine(TEXT( "  %s%s"), Argument.Name.GetData(), Suffix); if (!Argument.Desc.IsEmpty()) { WriteLine(TEXT("    %s"), Argument.Desc.GetData()); WriteLine(TEXT("")); } })
```

<a id="sym-949640"></a>

## UE::IoStore::Tool::FCommand::Usage::__anona29153d90602

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 396 · function

```
UE::IoStore::Tool::FCommand::Usage::__anona29153d90602(const FArgument& Argument)
```

Лямбда AST · строки 396–406

```
395 Захват лямбды — [&bHasOpts, &UsageLine]
397 Если (Argument.Name.StartsWith('-'))
399   Записывает в bHasOpts значение true
400   Завершает вызов без значения
403 Операция — UsageLine << TEXT(" <")
404 Операция — UsageLine << Argument.Name
405 Операция — UsageLine << TEXT(">")
```

<a id="sym-949641"></a>

## UE::IoStore::Tool::FCommand::Usage::__anona29153d90702

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 424 · function

```
UE::IoStore::Tool::FCommand::Usage::__anona29153d90702(const FArgument& Argument)
```

Лямбда AST · строки 424–437

```
423 Захват лямбды — []
425 Если (!Argument.Name.StartsWith('-'))
427   Завершает вызов без значения
430 Объявляет — const TCHAR* Suffix = (Argument.Inner != 0) ? TEXT("=<value>") : TEXT("");
431 Вызывает WriteLine(TEXT( "  %s%s"), Argument.Name.GetData(), Suffix)
432 Если (!Argument.Desc.IsEmpty())
434   Вызывает WriteLine(TEXT("    %s"), Argument.Desc.GetData())
435   Вызывает WriteLine(TEXT(""))
```

<a id="sym-949642"></a>

## UE::IoStore::Tool::FCommand::Call

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 441 · function

```
int32 UE::IoStore::Tool::FCommand::Call(int32 ArgC,const TCHAR * const * ArgV)
```

AST · строки 441–454

```
443 Цикл — for (int32 i = 1; i < ArgC; ++i)
445   Если (IsAnAstleySingleFrom91(ArgV[i]))
447     Вызывает Usage()
448     Возвращает 126
452 Объявляет — FContext Context = GetContext(ArgC, ArgV);
453 Возвращает Entry(Context)
```

<a id="sym-949643"></a>

## UE::IoStore::Tool::FCommand::Main

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 457 · function

```
int32 UE::IoStore::Tool::FCommand::Main(int32 ArgC,const TCHAR * const * ArgV)
```

AST · строки 457–480

```
459 Ветка препроцессора — #if PLATFORM_WINDOWS
460   Вызывает ::SetUnhandledExceptionFilter([] (EXCEPTION_POINTERS* Pointers) -> LONG { uint32 Code = Pointers->ExceptionRecord->ExceptionCode; void* Where = Pointers->ExceptionRecord->ExceptionAddress; WriteLine(TEXT("ERROR: An exceptional circumstance occurred; %08x @ %p"), Code, Where); check(false); return EXCEPTION_CONTINUE_SEARCH; })
470 Защищённый блок — try
472   Возвращает MainInner(ArgC, ArgV)
474   Обработчик исключения — catch (const Error::FBase& Err)
476     Вызывает WriteLine(TEXT("ERROR: %s : %s"), Err.What, *(Err.Why))
479 Возвращает 125
```

<a id="sym-949644"></a>

## UE::IoStore::Tool::FCommand::Main::__anona29153d90802

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 461 · function

```
LONG UE::IoStore::Tool::FCommand::Main::__anona29153d90802(EXCEPTION_POINTERS* Pointers)
```

Лямбда AST · строки 461–467

```
460 Захват лямбды — []
462 Объявляет — uint32 Code = Pointers->ExceptionRecord->ExceptionCode;
463 Объявляет — void* Where = Pointers->ExceptionRecord->ExceptionAddress;
464 Вызывает WriteLine(TEXT("ERROR: An exceptional circumstance occurred; %08x @ %p"), Code, Where)
465 Вызывает check(false)
466 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-949645"></a>

## UE::IoStore::Tool::FCommand::MainInner

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 483 · function

```
int32 UE::IoStore::Tool::FCommand::MainInner(int32 ArgC,const TCHAR * const * ArgV)
```

AST · строки 483–505

```
485 Если ((ArgC < 2) || IsAnAstleySingleFrom91(ArgV[1]))
487   Вызывает WriteLine(TEXT("Available commands:"))
488   Цикл — for (FCommand* Cmd = Head(); Cmd != nullptr; Cmd = Cmd->Next)
490     Вызывает WriteLine(TEXT("  %-12s %s"), Cmd->Name.GetData(), Cmd->Desc.GetData())
492   Возвращает 127
495 Объявляет — FStringView Action = ArgV[1];
496 Цикл — for (FCommand* Cmd = Head(); Cmd != nullptr; Cmd = Cmd->Next)
498   Если (Cmd->Name == Action)
500     Возвращает Cmd->Call(ArgC - 1, ArgV + 1)
504 Вызывает FatalError<Error::FCommandNotFound>(Action)
```

<a id="sym-949646"></a>

## UE::IoStore::Tool::CommandTest

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 510 · function

```
void UE::IoStore::Tool::CommandTest()
```

AST · строки 510–577

```
512 Объявляет — auto Entry = [] (const FContext&) { return 0; };
513 Объявляет — FCommand Command;
514 Вызывает Command.Initialize(Entry, TEXT("name"), TEXT("desc"), { TArgument<FStringView>(TEXT("pos0"), TEXT("description")), TArgument<FStringView>(TEXT("-string"), TEXT("description")), TArgument<FStringView>(TEXT("pos1"), TEXT("description")), TArgument<FStringView>(TEXT("pos2"), TEXT("description")), TArgument<bool>(TEXT("-bool"), TEXT("description")), })
522 Операция — using TestArgs = TArray<const TCHAR*>;
524 Объявляет — auto TestContext = [&] (TestArgs Args) { Args.Insert(TEXT("$"), 0); return Command.GetContext(Args.Num(), Args.GetData()); };
531 Объявляет — struct { TestArgs Args; FStringView ExpectString; bool ExpectBool; } TestCases0[] = { { {TEXT("-bool")}, TEXT(""), true }, { {TEXT("-string=abc")}, TEXT("abc"), false }, { {TEXT("-bool"), TEXT("-string=a c")}, TEXT("a c"), true }, { {TEXT("-string"), TEXT("abc")}, TEXT("abc"), false }, { {TEXT("-string"), TEXT("a=c"), TEXT("-bool")}, TEXT("a=c"), true }, { {TEXT("-string=a=c")}, TEXT("a=c"), false }, };
543 Перебор — for (auto& TestCase : TestCases0)
545   Объявляет — FContext Context = TestContext(MoveTemp(TestCase.Args));
546   Вызывает check(Context.Get<bool>(TEXT("-bool")) == TestCase.ExpectBool)
547   Вызывает check(Context.Get<FStringView>(TEXT("-string")) == TestCase.ExpectString)
550 Перебор — for (TestArgs TestCase : { TestArgs{ TEXT("-string") }, TestArgs{ TEXT("-string"), TEXT("-a9e") }, })
555   Защищённый блок — try
555     Вызывает TestContext(MoveTemp(TestCase))
556     Обработчик исключения — catch (const Error::FMissingValue&)
556       Переходит к следующей итерации — continue;
557   Вызывает check(false)
561 Перебор — for (TestArgs TestCase : { TestArgs{ TEXT("pos0") }, TestArgs{ TEXT("pos0"), TEXT("pos1") }, TestArgs{ TEXT("pos0"), TEXT("pos1"), TEXT("pos2") }, })
567   Защищённый блок — try
567     Вызывает TestContext(MoveTemp(TestCase))
568     Обработчик исключения — catch (...)
568       Вызывает check(false)
571 Если (bool bTestPass = false; true)
573   Защищённый блок — try
573     Вызывает TestContext(TestArgs{TEXT("a"), TEXT("b"), TEXT("b"), TEXT("POP!")})
574     Обработчик исключения — catch (const Error::FUnexpectedValue&)
574       Записывает в bTestPass значение true
575   Вызывает check(bTestPass)
```

<a id="sym-949647"></a>

## UE::IoStore::Tool::CommandTest::__anona29153d90902

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 512 · function

```
UE::IoStore::Tool::CommandTest::__anona29153d90902(const FContext&)
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — []
512 Возвращает 0
```

<a id="sym-949648"></a>

## UE::IoStore::Tool::CommandTest::__anona29153d90a02

Source/Developer/IoStore/OnDemandUtilities/Private/Command.cpp, строка 525 · function

```
UE::IoStore::Tool::CommandTest::__anona29153d90a02(TestArgs Args)
```

Лямбда AST · строки 525–528

```
524 Захват лямбды — [&]
526 Вызывает Args.Insert(TEXT("$"), 0)
527 Возвращает Command.GetContext(Args.Num(), Args.GetData())
```

<a id="sym-949649"></a>

## UE::IoStore::Tool::FArgumentSet::FArgumentSet

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 29 · prototype

```
UE::IoStore::Tool::FArgumentSet::FArgumentSet(std::initializer_list<FArgument>)
```

Реализация для этой записи пока не установлена.

<a id="sym-949650"></a>

## UE::IoStore::Tool::FArgumentSet::operator FArgument

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 30 · prototype

```
UE::IoStore::Tool::FArgumentSet::operator FArgument() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949625)

<a id="sym-949651"></a>

## UE::IoStore::Tool::TArgument

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 44 · prototype

```
FArgument UE::IoStore::Tool::TArgument(FStringView Name,FStringView Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-949652"></a>

## UE::IoStore::Tool::FContext::Get

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 62 · prototype

```
Type UE::IoStore::Tool::FContext::Get(FStringView Name) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949660)

<a id="sym-949653"></a>

## UE::IoStore::Tool::FContext::Get

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 63 · prototype

```
Type UE::IoStore::Tool::FContext::Get(FStringView Name,Type Default) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949661)

<a id="sym-949654"></a>

## UE::IoStore::Tool::FContext::Abort

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 64 · prototype

```
void UE::IoStore::Tool::FContext::Abort(const TCHAR * Reason) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949633)

<a id="sym-949655"></a>

## UE::IoStore::Tool::FContext::FContext

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 73 · prototype

```
UE::IoStore::Tool::FContext::FContext(const FArguments & InArguments,int32 ArgC,const TCHAR * const * ArgV)
```

[Разбор связанной реализации](symbols-0950.md#sym-949626)

<a id="sym-949656"></a>

## UE::IoStore::Tool::FContext::SetArguments

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 74 · prototype

```
void UE::IoStore::Tool::FContext::SetArguments(const FArguments & Input)
```

[Разбор связанной реализации](symbols-0950.md#sym-949630)

<a id="sym-949657"></a>

## UE::IoStore::Tool::FContext::FindArgument

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 75 · prototype

```
uint32 UE::IoStore::Tool::FContext::FindArgument(FStringView Name) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949631)

<a id="sym-949658"></a>

## UE::IoStore::Tool::FContext::OnMissingValue

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 76 · prototype

```
void UE::IoStore::Tool::FContext::OnMissingValue(FStringView Name) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949632)

<a id="sym-949659"></a>

## UE::IoStore::Tool::FContext::IsSet

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 77 · function

```
bool UE::IoStore::Tool::FContext::IsSet(uint32 Index) const
```

AST · строки 77–77

```
77 Возвращает !!((1ull << Index) & SetMask)
```

<a id="sym-949660"></a>

## UE::IoStore::Tool::FContext::Get

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 85 · function

```
Type UE::IoStore::Tool::FContext::Get(FStringView Name) const
```

AST · строки 85–99

```
87 Если (Name.StartsWith(TEXT('-')))
89   Возвращает Get(Name, Type{})
92 Объявляет — uint32 Index = FindArgument(Name);
93 Если (IsSet(Index))
95   Возвращает *(Type*)(Values[Index].Buffer)
98 Вызывает OnMissingValue(Name)
```

<a id="sym-949661"></a>

## UE::IoStore::Tool::FContext::Get

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 103 · function

```
Type UE::IoStore::Tool::FContext::Get(FStringView Name,Type Default) const
```

AST · строки 103–107

```
105 Объявляет — uint32 Index = FindArgument(Name);
106 Возвращает IsSet(Index) ? *(Type*)(Values[Index].Buffer) : Default
```

<a id="sym-949662"></a>

## UE::IoStore::Tool::FCommand::FCommand

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 116 · prototype

```
UE::IoStore::Tool::FCommand::FCommand(EntryFunc * InEntry,FStringView InName,FStringView InDesc,FArguments && InArguments)
```

[Разбор связанной реализации](symbols-0950.md#sym-949635)

<a id="sym-949663"></a>

## UE::IoStore::Tool::FCommand::Main

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 117 · prototype

```
int32 UE::IoStore::Tool::FCommand::Main(int32 ArgC,const TCHAR * const * ArgV)
```

[Разбор связанной реализации](symbols-0950.md#sym-949643)

<a id="sym-949664"></a>

## UE::IoStore::Tool::FCommand::FCommand

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 121 · prototype

```
UE::IoStore::Tool::FCommand::FCommand()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-949665"></a>

## UE::IoStore::Tool::FCommand::Initialize

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 122 · prototype

```
void UE::IoStore::Tool::FCommand::Initialize(EntryFunc * InEntry,FStringView InName,FStringView InDesc,FArguments && InArguments)
```

[Разбор связанной реализации](symbols-0950.md#sym-949636)

<a id="sym-949666"></a>

## UE::IoStore::Tool::FCommand::GetContext

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 123 · prototype

```
FContext UE::IoStore::Tool::FCommand::GetContext(int32 ArgC,const TCHAR * const * ArgV) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949638)

<a id="sym-949667"></a>

## UE::IoStore::Tool::FCommand::Head

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 124 · prototype

```
FCommand * & UE::IoStore::Tool::FCommand::Head()
```

[Разбор связанной реализации](symbols-0950.md#sym-949637)

<a id="sym-949668"></a>

## UE::IoStore::Tool::FCommand::MainInner

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 125 · prototype

```
int32 UE::IoStore::Tool::FCommand::MainInner(int32 ArgC,const TCHAR * const * ArgV)
```

[Разбор связанной реализации](symbols-0950.md#sym-949645)

<a id="sym-949669"></a>

## UE::IoStore::Tool::FCommand::Usage

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 126 · prototype

```
void UE::IoStore::Tool::FCommand::Usage() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949639)

<a id="sym-949670"></a>

## UE::IoStore::Tool::FCommand::Call

Source/Developer/IoStore/OnDemandUtilities/Private/Command.h, строка 127 · prototype

```
int32 UE::IoStore::Tool::FCommand::Call(int32 ArgC,const TCHAR * const * ArgV)
```

[Разбор связанной реализации](symbols-0950.md#sym-949642)

<a id="sym-949671"></a>

## UE::IoStore::Tool::Common::LoadCryptoKeys

Source/Developer/IoStore/OnDemandUtilities/Private/Common.cpp, строка 12 · function

```
FKeyChain UE::IoStore::Tool::Common::LoadCryptoKeys(const FContext & Context)
```

AST · строки 12–25

```
14 Объявляет — FKeyChain Ret;
16 Объявляет — const FString Path = FString(Context.Get<FStringView>(TEXT("-CryptoKeys")));
17 Если (Path.IsEmpty())
19   Возвращает Ret
22 Вызывает KeyChainUtilities::LoadKeyChainFromFile(*Path, Ret)
24 Возвращает Ret
```

<a id="sym-949672"></a>

## UE::IoStore::Tool::Common::LoadCryptoKeys

Source/Developer/IoStore/OnDemandUtilities/Private/Common.h, строка 12 · prototype

```
FKeyChain UE::IoStore::Tool::Common::LoadCryptoKeys(const FContext & Context)
```

[Разбор связанной реализации](symbols-0950.md#sym-949671)

<a id="sym-949673"></a>

## UE::IoStore::Tool::GetPackageChunkId

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 27 · function

```
FIoChunkId UE::IoStore::Tool::GetPackageChunkId(const FIoChunkId & ChunkId,FPackageId & OutPackageId)
```

AST · строки 27–37

```
29 Вызывает FMemory::Memcpy(&OutPackageId, &ChunkId, sizeof(FPackageId))
31 Если (ChunkId.GetChunkType() == EIoChunkType::ExportBundleData)
33   Возвращает ChunkId
36 Возвращает CreatePackageDataChunkId(OutPackageId)
```

<a id="sym-949674"></a>

## UE::IoStore::Tool::GetPackageChunkId

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 40 · function

```
FIoChunkId UE::IoStore::Tool::GetPackageChunkId(const FIoChunkId & ChunkId)
```

AST · строки 40–44

```
42 Объявляет — FPackageId Unused;
43 Возвращает GetPackageChunkId(ChunkId, Unused)
```

<a id="sym-949675"></a>

## UE::IoStore::Tool::FContainerMeta::GetFilename

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 50 · prototype

```
FUtf8StringView UE::IoStore::Tool::FContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

[Разбор связанной реализации](symbols-0950.md#sym-949678)

<a id="sym-949676"></a>

## UE::IoStore::Tool::FContainerMeta::GetFilename

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 54 · prototype

```
FUtf8StringView UE::IoStore::Tool::FContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename)
```

[Разбор связанной реализации](symbols-0950.md#sym-949679)

<a id="sym-949677"></a>

## UE::IoStore::Tool::FContainerMeta::Load

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 57 · prototype

```
FContainerMeta UE::IoStore::Tool::FContainerMeta::Load(const FString & Directory)
```

[Разбор связанной реализации](symbols-0950.md#sym-949680)

<a id="sym-949678"></a>

## UE::IoStore::Tool::FContainerMeta::GetFilename

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 64 · function

```
FUtf8StringView UE::IoStore::Tool::FContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

AST · строки 64–80

```
69 Вызывает OutFilename.Reset()
70 Перебор — for (FIoContainerMetaReader& Reader : Readers)
72   Объявляет — FUtf8StringView Filename = Reader.GetFilename(ChunkId, OutFilename, OutContainerName);
73   Если (!Filename.IsEmpty())
75     Возвращает Filename
79 Возвращает FUtf8StringView()
```

<a id="sym-949679"></a>

## UE::IoStore::Tool::FContainerMeta::GetFilename

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 82 · function

```
FUtf8StringView UE::IoStore::Tool::FContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename)
```

AST · строки 82–88

```
86 Объявляет — FUtf8StringView Unused;
87 Возвращает GetFilename(ChunkId, OutFilename, Unused)
```

<a id="sym-949680"></a>

## UE::IoStore::Tool::FContainerMeta::Load

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 90 · function

```
FContainerMeta UE::IoStore::Tool::FContainerMeta::Load(const FString & Directory)
```

AST · строки 90–114

```
92 Объявляет — FContainerMeta OutMeta;
93 Объявляет — TArray<FString> MetaFiles;
95 Объявляет — IFileManager& Ifm = IFileManager::Get();
96 Вызывает Ifm.FindFiles(MetaFiles, *Directory, TEXT(".umeta"))
98 Перебор — for (const FString& Filename : MetaFiles)
100   Объявляет — const FString FullPath = Directory / Filename;
101   Объявляет — const bool bMemoryMap = false;
103   Если (TIoStatusOr<FIoContainerMetaReader> Status = FIoContainerMetaReader::Load(FullPath, bMemoryMap); Status.IsOk())
105     Вызывает OutMeta.Readers.Add(Status.ConsumeValueOrDie())
107   Иначе
109     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Failed to load container meta '%ls'", *FullPath)
113 Возвращает OutMeta
```

<a id="sym-949681"></a>

## UE::IoStore::Tool::LoadContainerTocs

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 117 · function

```
TArray<UE::IoStore::Serialization::V2::FOnDemandTocReader> UE::IoStore::Tool::LoadContainerTocs(const FString & PathOrDir)
```

AST · строки 117–157

```
119 Объявляет — using namespace UE::IoStore::Serialization;
120 Объявляет — using namespace UE::IoStore::Serialization::V2;
122 Объявляет — IFileManager& Ifm = IFileManager::Get();
124 Объявляет — TArray<FString> FilePaths;
125 Если (Ifm.FileExists(*PathOrDir))
127   Вызывает FilePaths.Add(PathOrDir)
129 Иначе
131   Объявляет — TArray<FString> Filenames;
132   Вызывает Ifm.FindFiles(Filenames, *PathOrDir, FOnDemandFileExt::Toc)
134   Перебор — for (const FString& Filename : Filenames)
136     Вызывает FilePaths.Add(PathOrDir / Filename)
140 Объявляет — TArray<FOnDemandTocReader> Readers;
141 Перебор — for (const FString& FilePath : FilePaths)
143   Объявляет — TIoStatusOr<FOnDemandTocReader> MaybeReader = FOnDemandTocReader::Read(FilePath);
144   Если (MaybeReader.IsOk())
146     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Loaded '%ls'", *FilePath)
147     Вызывает Readers.Add(MaybeReader.ConsumeValueOrDie())
149   Иначе
151     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to read on-demand TOC '%ls', reason: %ls", *PathOrDir, *MaybeReader.Status().ToString())
156 Возвращает Readers
```

<a id="sym-949682"></a>

## UE::IoStore::Tool::ConvertTocCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/ConvertToc.cpp, строка 160 · function

```
int32 UE::IoStore::Tool::ConvertTocCommandEntry(const FContext & Context)
```

AST · строки 160–406

```
162 Объявляет — using namespace UE::IoStore::Serialization;
163 Объявляет — using namespace UE::IoStore::Serialization::V2;
164 Операция — using FChunkEntry = UE::IoStore::Serialization::V2::FOnDemandChunkEntry;
166 Записывает в GPrintLogCategory значение false
167 Записывает в GPrintLogVerbosity значение false
168 Записывает в GPrintLogTimes значение ELogTimes::None
170 Объявляет — FString FilePath = FString(Context.Get<FStringView>(TEXT("-Path")));
171 Если (FilePath.IsEmpty())
173   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Invalid filename")
174   Возвращает -1
177 Объявляет — FString OutFilePath = FString(Context.Get<FStringView>(TEXT("-Out")));
178 Если (OutFilePath.IsEmpty())
180   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Invalid JSON output filename")
181   Возвращает -1
184 Объявляет — const FString Ext = FPaths::GetExtension(OutFilePath).ToLower();
185 Если (Ext != TEXT("json") && Ext != TEXT("csv"))
187   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Invalid output file extension")
188   Возвращает -1
191 Объявляет — TArray<FOnDemandTocReader> Readers = LoadContainerTocs(FilePath);
192 Если (Readers.IsEmpty())
194   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find container TOC file(s)")
195   Возвращает -1
198 Объявляет — const bool bIncludePackageStore = Context.Get<bool>(TEXT("-IncludePackageStoreEntries"), false);
199 Объявляет — const bool bExcludeChunkEntries = Context.Get<bool>(TEXT("-ExcludeChunkEntries"), false);
201 Объявляет — IFileManager& Ifm = IFileManager::Get();
202 Объявляет — FContainerMeta ContainerMeta = FContainerMeta::Load(FPaths::GetPath(FilePath));
204 Если (Ext == TEXT("json"))
206   Объявляет — FCbWriter Writer;
207   Вызывает Writer.BeginArray()
208   Перебор — for (FOnDemandTocReader& Reader : Readers)
210     Вызывает Writer.BeginObject()
212     Вызывает Writer.BeginObject(UTF8TEXTVIEW("Header"))
213     Вызывает Writer.AddString(UTF8TEXTVIEW("CreationTime"), Reader.CreationTime().ToString())
214     Вызывает Writer.AddString(UTF8TEXTVIEW("BuildVersion"), Reader.BuildVersion())
215     Вызывает Writer.AddString(UTF8TEXTVIEW("TargetPlatform"), Reader.TargetPlatform())
216     Вызывает Writer.AddString(UTF8TEXTVIEW("ChunksDirectory"), Reader.ChunksDirectory())
217     Вызывает Writer.EndObject()
219     Вызывает Writer.BeginArray(UTF8TEXTVIEW("Containers"))
220     Перебор — for (const FOnDemandContainerEntry& ContainerEntry : Reader.Containers())
222       Объявляет — FOnDemandTocStorage Storage;
223       Объявляет — TIoStatusOr<FOnDemandContainerTocView> MaybeContainerView = Reader.ReadContainer(ContainerEntry, Storage, EOnDemandTocReaderOptions::None);
226       Если (MaybeContainerView.IsOk() == false)
228         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to read on-demand container TOC '%ls', reason: %ls", *FilePath, *MaybeContainerView.Status().ToString())
230         Возвращает -1
233       Объявляет — FOnDemandContainerTocView ContainerView = MaybeContainerView.ConsumeValueOrDie();
235       Вызывает Writer.BeginObject()
237       Вызывает Writer.AddString(UTF8TEXTVIEW("ContainerName"), ContainerView.Header.ContainerName())
238       Вызывает Writer.AddString(UTF8TEXTVIEW("ContainerId"), LexToString(ContainerView.Header.ContainerId()))
239       Вызывает Writer.AddInteger(UTF8TEXTVIEW("ContainerFlags"), uint32(ContainerView.Header.ContainerFlags()))
240       Вызывает Writer.AddString(UTF8TEXTVIEW("EncryptionKeyGuid"), ContainerView.Header.EncryptionKeyGuid().ToString())
241       Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockSize"), ContainerView.Header.BlockSize())
243       Если (bExcludeChunkEntries == false)
245         Объявляет — TUtf8StringBuilder<512> Sb;
246         Вызывает Writer.BeginArray(UTF8TEXTVIEW("PartitionEntries"))
247         Перебор — for (const FOnDemandPartitionEntry& Partition : ContainerView.PartitionEntries)
249           Вызывает Writer.BeginObject()
250           Вызывает Writer.AddString(UTF8TEXTVIEW("Hash"), LexToString(Partition.Hash))
251           Вызывает Writer.AddInteger(UTF8TEXTVIEW("Size"), Partition.Size)
252           Вызывает Writer.EndObject()
254         Вызывает Writer.EndArray()
256         Вызывает Writer.BeginArray(UTF8TEXTVIEW("ChunkEntries"))
257         Перебор — for (int32 Idx = 0; const FIoChunkId& ChunkId : ContainerView.ChunkIds)
259           Объявляет — FPackageId PackageId;
260           Объявляет — FUtf8StringView Filename = ContainerMeta.GetFilename(GetPackageChunkId(ChunkId, PackageId), Sb);
261           Объявляет — const FChunkEntry& ChunkEntry = ContainerView.ChunkEntries[Idx++];
262           Вызывает Writer.BeginObject()
264           Вызывает Writer.AddString(UTF8TEXTVIEW("Filename"), Filename)
265           Вызывает Writer.AddString(UTF8TEXTVIEW("ChunkId"), LexToString(ChunkId))
266           Вызывает Writer.AddString(UTF8TEXTVIEW("PackageId"), LexToString(PackageId))
267           Вызывает Writer.AddString(UTF8TEXTVIEW("Hash"), LexToString(ChunkEntry.Hash))
268           Вызывает Writer.AddInteger(UTF8TEXTVIEW("RawSize"), ChunkEntry.RawSize)
269           Вызывает Writer.AddInteger(UTF8TEXTVIEW("EncodedSize"), ChunkEntry.EncodedSize)
270           Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockOffset"), ChunkEntry.BlockInfo.Offset())
271           Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockCount"), ChunkEntry.BlockInfo.Count())
272           Если (ChunkEntry.BlockInfo.Count() == 1)
274             Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockSize"), ChunkEntry.BlockInfo.Size())
275             Вызывает Writer.AddInteger(UTF8TEXTVIEW("BlockHash"), ChunkEntry.BlockInfo.Hash())
278           Вызывает Writer.EndObject()
280         Вызывает Writer.EndArray()
283       Если (bIncludePackageStore)
285         Объявляет — FLargeMemoryReader Ar( ContainerView.ContainerHeaderChunk.GetData(), ContainerView.ContainerHeaderChunk.GetSize());
289         Объявляет — FIoContainerHeader ContainerHeader;
290         Операция — Ar << ContainerHeader
292         Если (Ar.IsError() || Ar.IsCriticalError())
294           Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to serialize container header")
296         Иначе
298           Объявляет — TConstArrayView<FFilePackageStoreEntry> PackageStoreEntries = MakeArrayView( reinterpret_cast<const FFilePackageStoreEntry*>( ContainerHeader.StoreEntries.GetData()), ContainerHeader.PackageIds.Num());
303           Вызывает Writer.BeginArray(UTF8TEXTVIEW("PackageStoreEntries"))
304           Перебор — for (int32 Index = 0; const FPackageId& PackageId : ContainerHeader.PackageIds)
306             Объявляет — const FFilePackageStoreEntry& Entry = PackageStoreEntries[Index++];
308             Вызывает Writer.BeginObject()
310             Вызывает Writer.AddString(UTF8TEXTVIEW("PackageId"), LexToString(PackageId))
311             Вызывает Writer.BeginArray(UTF8TEXTVIEW("ImportedPackageIds"))
313             Перебор — for (const FPackageId& Import : Entry.ImportedPackages)
315               Операция — Writer << LexToString(Import)
318             Вызывает Writer.EndArray()
319             Вызывает Writer.BeginArray(UTF8TEXTVIEW("ShaderMapHashes"))
321             Перебор — for (const FShaderHash& Hash : Entry.ShaderMapHashes)
323               Операция — Writer << LexToString(Hash)
326             Вызывает Writer.EndArray()
328             Вызывает Writer.EndObject()
330           Вызывает Writer.EndArray()
334       Вызывает Writer.EndObject()
336     Вызывает Writer.EndArray()
338     Вызывает Writer.EndObject()
340   Вызывает Writer.EndArray()
342   Объявляет — TStringBuilder<4096> Json;
343   Вызывает CompactBinaryToJson(Writer.Save().AsArray(), Json)
345   Если (!FFileHelper::SaveStringToFile(Json.ToView(), *OutFilePath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
347     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to save JSON '%ls'", *OutFilePath)
348     Возвращает -1
351 Иначе
353   Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileWriter(*OutFilePath));
354   Если (!Ar.IsValid())
356     Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open '%ls' for writing", *OutFilePath)
357     Возвращает -1
360   Вызывает Ar->Logf(TEXT("Platform, ContainerName, ChunkId, PackageId, Hash, Size, CompressedSize, Filename"))
361   Перебор — for (FOnDemandTocReader& Reader : Readers)
363     Перебор — for (const FOnDemandContainerEntry& ContainerEntry : Reader.Containers())
365       Объявляет — FOnDemandTocStorage Storage;
366       Объявляет — TIoStatusOr<FOnDemandContainerTocView> MaybeContainerView = Reader.ReadContainer(ContainerEntry, Storage, EOnDemandTocReaderOptions::None);
369       Если (MaybeContainerView.IsOk() == false)
371         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to read on-demand container TOC '%ls', reason: %ls", *FilePath, *MaybeContainerView.Status().ToString())
373         Возвращает -1
376       Объявляет — FOnDemandContainerTocView ContainerView = MaybeContainerView.ConsumeValueOrDie();
378       Объявляет — TUtf8StringBuilder<512> Sb;
379       Перебор — for (int32 Idx = 0; const FIoChunkId& ChunkId : ContainerView.ChunkIds)
381         Объявляет — FPackageId PackageId;
382         Объявляет — FUtf8StringView Filename = ContainerMeta.GetFilename(GetPackageChunkId(ChunkId, PackageId), Sb);
383         Объявляет — const FChunkEntry& ChunkEntry = ContainerView.ChunkEntries[Idx++];
384         Объявляет — FString ContainerFullName = FString(ContainerView.Header.ContainerName());
386         Объявляет — FString PakChunk, Platform;
387         Вызывает ContainerFullName.Split(TEXT("-"), &PakChunk, &Platform, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
389         Вызывает Ar->Logf(TEXT("%s, %s, %s, %s, %s, %u, %u, %s"), *Platform, *PakChunk, *LexToString(ChunkId), *LexToString(PackageId), *LexToString(ChunkEntry.Hash), ChunkEntry.RawSize, ChunkEntry.EncodedSize, *FString(Filename))
403 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Saved '%ls'", *OutFilePath)
405 Возвращает 0
```

<a id="sym-949683"></a>

## UE::IoStore::Tool::FDownloadParams::Parse

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 32 · prototype

```
TIoStatusOr<FDownloadParams> UE::IoStore::Tool::FDownloadParams::Parse(const TCHAR * CommandLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-949684"></a>

## UE::IoStore::Tool::FDownloadParams::Validate

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 33 · prototype

```
FIoStatus UE::IoStore::Tool::FDownloadParams::Validate() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949685)

<a id="sym-949685"></a>

## UE::IoStore::Tool::FDownloadParams::Validate

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 36 · function

```
FIoStatus UE::IoStore::Tool::FDownloadParams::Validate() const
```

AST · строки 36–58

```
38 Если (!AccessKey.IsEmpty() && SecretKey.IsEmpty())
40   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid secret key"))
42 Иначе
42   Если (AccessKey.IsEmpty() && !SecretKey.IsEmpty())
44     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid access key"))
47 Если (!CredentialsFile.IsEmpty() && CredentialsFileKeyName.IsEmpty())
49   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid credential file key name"))
52 Если (ServiceUrl.IsEmpty() && Region.IsEmpty())
54   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Service URL or AWS region needs to be specified"))
57 Возвращает FIoStatus::Ok
```

<a id="sym-949686"></a>

## UE::IoStore::Tool::DownloadContainerFiles

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 61 · function

```
FIoStatus UE::IoStore::Tool::DownloadContainerFiles(const FDownloadParams & DownloadParams,const FString & TocPath)
```

AST · строки 61–327

```
63 Операция — struct FContainerStats { uint64 TocEntryCount = 0; uint64 TocRawSize = 0; uint64 RawSize = 0; uint64 CompressedSize = 0; EIoContainerFlags ContainerFlags = EIoContainerFlags::None; FName CompressionMethod; }
72 Объявляет — TMap<FString, FContainerStats> ContainerSummary;
74 Объявляет — const double StartTime = FPlatformTime::Seconds();
76 Объявляет — FS3ClientConfig Config;
77 Записывает в Config.ServiceUrl значение DownloadParams.ServiceUrl
78 Записывает в Config.Region значение DownloadParams.Region
80 Объявляет — FS3ClientCredentials Credentials;
81 Если (DownloadParams.CredentialsFile.IsEmpty() == false)
83   Вызывает UE_LOGF(LogIas, Display, "Loading credentials file '%ls'", *DownloadParams.CredentialsFile)
84   Объявляет — FS3CredentialsProfileStore CredentialsStore = FS3CredentialsProfileStore::FromFile(DownloadParams.CredentialsFile);
85   Если (CredentialsStore.TryGetCredentials(DownloadParams.CredentialsFileKeyName, Credentials) == false)
87     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Failed to find valid credentials in credentials file"))
89   Иначе
91     Вызывает UE_LOGF(LogIas, Display, "Found credentials for '%ls'", *DownloadParams.CredentialsFileKeyName)
94 Иначе
96   Записывает в Credentials значение FS3ClientCredentials(DownloadParams.AccessKey, DownloadParams.SecretKey, DownloadParams.SessionToken)
99 Объявляет — FS3Client Client(Config, Credentials);
101 Вызывает UE_LOGF(LogIas, Display, "Fetching TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *DownloadParams.Bucket, *TocPath)
102 Объявляет — FS3GetObjectResponse TocResponse = Client.GetObject(FS3GetObjectRequest { DownloadParams.Bucket, TocPath });
108 Если (TocResponse.IsOk() == false)
110   Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Failed to fetch TOC"))
113 Объявляет — FOnDemandToc OnDemandToc;
114 Объявляет — FMemoryReaderView Ar(TocResponse.GetBody().GetView());
115 Операция — Ar << OnDemandToc
117 Если (Ar.IsError())
119   Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Failed to load on demand TOC"))
122 Объявляет — FStringView BucketPrefix;
124 Объявляет — FStringView TocPathView = TocPath;
125 Объявляет — int32 Index = INDEX_NONE;
126 Если (TocPathView.FindLastChar(TEXT('/'), Index))
128   Записывает в BucketPrefix значение TocPathView.Left(Index)
132 Перебор — for (const FOnDemandTocContainerEntry& ContainerEntry : OnDemandToc.Containers)
134   Объявляет — TStringBuilder<256> FileTocKey;
135   Если (BucketPrefix.IsEmpty() == false)
137     Операция — FileTocKey << BucketPrefix << TEXT("/")
139   Операция — FileTocKey << ContainerEntry.UTocHash << TEXT(".utoc")
141   Вызывает UE_LOGF(LogIas, Display, "Fetching '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *DownloadParams.Bucket, FileTocKey.ToString())
142   Объявляет — FS3GetObjectResponse Response = Client.GetObject(FS3GetObjectRequest { DownloadParams.Bucket, FString(FileTocKey).ToLower() });
148   Если (Response.IsOk() == false)
150     Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Failed to load container .utoc file"))
153   Объявляет — const FString UTocPath = FString::Printf(TEXT("%s/%s.utoc"), *DownloadParams.Directory, *ContainerEntry.ContainerName);
154   Объявляет — const FString UCasPath = FPaths::ChangeExtension(UTocPath, TEXT(".ucas"));
155   Объявляет — FContainerStats& ContainerStats = ContainerSummary.FindOrAdd(ContainerEntry.ContainerName);
156   Записывает в ContainerStats.TocRawSize значение Response.GetBody().GetSize()
158   Если (TUniquePtr<FArchive> TocFile(IFileManager::Get().CreateFileWriter(*UTocPath)); TocFile.IsValid())
160     Вызывает UE_LOGF(LogIas, Display, "Writing '%ls'", *UTocPath)
161     Вызывает TocFile->Serialize((void*)Response.GetBody().GetData(), Response.GetBody().GetSize())
163   Иначе
165     Возвращает FIoStatus(EIoErrorCode::WriteError, TEXT("Failed to write container .utoc file"))
168   Объявляет — FIoStoreTocResource FileToc;
169   Если (FIoStatus Status = FIoStoreTocResource::Read(*UTocPath, EIoStoreTocReadOptions::ReadAll, FileToc); Status.IsOk() == false)
171     Возвращает Status
174   Объявляет — const int32 TocEntryCount = int32(FileToc.Header.TocEntryCount);
175   Объявляет — const uint64 CompressionBlockSize = FileToc.Header.CompressionBlockSize;
176   Записывает в ContainerStats.TocEntryCount значение TocEntryCount
177   Записывает в ContainerStats.ContainerFlags значение FileToc.Header.ContainerFlags
179   Объявляет — TMap<FIoChunkId, FIoHash> ChunkHashes;
180   Перебор — for (const FOnDemandTocEntry& Entry : ContainerEntry.Entries)
182     Вызывает ChunkHashes.Add(Entry.ChunkId, Entry.Hash)
183     Обновляет ContainerStats.RawSize операцией += с Entry.RawSize
186   Объявляет — TArray<int32> SortedIndices;
187   Цикл — for (int32 Idx = 0; Idx < TocEntryCount; ++Idx)
189     Вызывает SortedIndices.Add(Idx)
192   Вызывает Algo::Sort(SortedIndices, [&FileToc](int32 Lhs, int32 Rhs) { return FileToc.ChunkOffsetLengths[Lhs].GetOffset() < FileToc.ChunkOffsetLengths[Rhs].GetOffset(); })
197   Объявляет — FString ChunksRelativePath = BucketPrefix.IsEmpty() ? TEXT("chunks") : FString::Printf(TEXT("%s/chunks"), *FString(BucketPrefix));
201   Объявляет — TUniquePtr<FArchive> CasFile(IFileManager::Get().CreateFileWriter(*UCasPath));
202   Объявляет — TArray<uint8> PaddingBuffer;
204   Цикл — for (int32 Idx = 0; Idx < TocEntryCount; ++Idx)
206     Объявляет — const int32 SortedIdx = SortedIndices[Idx];
207     Объявляет — const FIoChunkId& ChunkId = FileToc.ChunkIds[SortedIdx];
208     Объявляет — const FIoOffsetAndLength& OffsetLength = FileToc.ChunkOffsetLengths[SortedIdx];
209     Объявляет — const FIoHash ChunkHash = ChunkHashes.FindChecked(ChunkId);
210     Объявляет — const FString HashString = LexToString(ChunkHash);
211     Объявляет — const int32 FirstBlockIndex = int32(OffsetLength.GetOffset() / CompressionBlockSize);
212     Объявляет — const int32 LastBlockIndex = int32((Align(OffsetLength.GetOffset() + OffsetLength.GetLength(), CompressionBlockSize) - 1) / CompressionBlockSize);
213     Объявляет — const FIoStoreTocCompressedBlockEntry& FirstBlock = FileToc.CompressionBlocks[FirstBlockIndex];
214     Объявляет — const FName CompressionMethod = FileToc.CompressionMethods[FirstBlock.GetCompressionMethodIndex()];
216     Если (CompressionMethod.IsNone() == false && ContainerStats.CompressionMethod.IsNone())
218       Записывает в ContainerStats.CompressionMethod значение CompressionMethod
221     Объявляет — TStringBuilder<256> ChunkKey;
222     Операция — ChunkKey << ChunksRelativePath << TEXT("/") << HashString.Left(2) << TEXT("/") << HashString << TEXT(".iochunk")
227     Вызывает UE_LOGF(LogIas, Display, "Fetching '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *DownloadParams.Bucket, ChunkKey.ToString())
228     Объявляет — FS3GetObjectResponse ChunkResponse = Client.GetObject(FS3GetObjectRequest { DownloadParams.Bucket, FString(ChunkKey).ToLower() });
234     Если (ChunkResponse.IsOk() == false)
236       Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Failed to fetch chunk"))
239     Объявляет — const uint64 Padding = FirstBlock.GetOffset() - CasFile->Tell();
240     Если (Padding > PaddingBuffer.Num())
242       Вызывает PaddingBuffer.SetNumZeroed(int32(Padding))
245     Если (Padding > 0)
247       Вызывает CasFile->Serialize(PaddingBuffer.GetData(), Padding)
250     Вызывает UE_LOGF(LogIas, Display, "Serializing chunk %d/%d '%ls' -> '%ls' (%llu B)", Idx + 1, TocEntryCount, *HashString, *LexToString(ChunkId), ChunkResponse.GetBody().GetSize())
253     Вызывает check(CasFile->Tell() == FirstBlock.GetOffset())
254     Вызывает CasFile->Serialize((void*)ChunkResponse.GetBody().GetData(), ChunkResponse.GetBody().GetSize())
257   Записывает в ContainerStats.CompressedSize значение CasFile->Tell()
261 Объявляет — const double Duration = FPlatformTime::Seconds() - StartTime;
263 Вызывает UE_LOGF(LogIas, Display, "")
264 Вызывает UE_LOGF(LogIas, Display, "---------------------------------------- Download Summary --------------------------------------")
265 Вызывает UE_LOGF(LogIas, Display, "%-40ls: %ls", TEXT("Service URL"), *DownloadParams.ServiceUrl)
266 Вызывает UE_LOGF(LogIas, Display, "%-40ls: %ls", TEXT("Bucket"), *DownloadParams.Bucket)
267 Вызывает UE_LOGF(LogIas, Display, "%-40ls: %ls", TEXT("TOC"), *TocPath)
268 Вызывает UE_LOGF(LogIas, Display, "%-40ls: %.2lf second(s)", TEXT("Duration"), Duration)
269 Вызывает UE_LOGF(LogIas, Display, "")
271 Вызывает UE_LOGF(LogIas, Display, "%-30ls %10ls %15ls %15ls %15ls %25ls", TEXT("Container"), TEXT("Flags"), TEXT("TOC Size (KB)"), TEXT("TOC Entries"), TEXT("Size (MB)"), TEXT("Compressed (MB)"))
273 Вызывает UE_LOGF(LogIas, Display, "-------------------------------------------------------------------------------------------------------------------------")
275 Объявляет — FContainerStats TotalStats;
276 Перебор — for (const TTuple<FString, FContainerStats>& Kv : ContainerSummary)
278   Объявляет — const FString& ContainerName = Kv.Key;
279   Объявляет — const FContainerStats& Stats = Kv.Value;
281   Объявляет — FString CompressionInfo = "-";
283   Если (Stats.CompressionMethod != NAME_None)
285     Объявляет — const double Percentage = Stats.RawSize > 0 ? (double(Stats.RawSize - Stats.CompressedSize) / double(Stats.RawSize)) * 100.0 : 0.0;
286     Записывает в CompressionInfo значение FString::Printf(TEXT("%.2lf (%.2lf%% %s)"), (double)Stats.CompressedSize / 1024.0 / 1024.0, Percentage, *Stats.CompressionMethod.ToString())
292   Объявляет — FString ContainerSettings = FString::Printf(TEXT("%s/%s/%s/%s/%s"), EnumHasAnyFlags(Stats.ContainerFlags, EIoContainerFlags::Compressed) ? TEXT("C") : TEXT("-"), EnumHasAnyFlags(Stats.ContainerFlags, EIoContainerFlags::Encrypted) ? TEXT("E") : TEXT("-"), EnumHasAnyFlags(Stats.ContainerFlags, EIoContainerFlags::Signed) ? TEXT("S") : TEXT("-"), EnumHasAnyFlags(Stats.ContainerFlags, EIoContainerFlags::Indexed) ? TEXT("I") : TEXT("-"), EnumHasAnyFlags(Stats.ContainerFlags, EIoContainerFlags::OnDemand) ? TEXT("O") : TEXT("-"));
299   Вызывает UE_LOGF(LogIas, Display, "%-30ls %10ls %15.2lf %15llu %15.2lf %25ls", *ContainerName, *ContainerSettings, (double)Stats.TocRawSize / 1024.0, Stats.TocEntryCount, (double)Stats.RawSize / 1024.0 / 1024.0, *CompressionInfo)
307   Обновляет TotalStats.TocEntryCount операцией += с Stats.TocEntryCount
308   Обновляет TotalStats.TocRawSize операцией += с Stats.TocRawSize
309   Обновляет TotalStats.RawSize операцией += с Stats.RawSize
310   Обновляет TotalStats.CompressedSize операцией += с Stats.CompressedSize
312 Вызывает UE_LOGF(LogIas, Display, "-------------------------------------------------------------------------------------------------------------------------")
313 Вызывает UE_LOGF(LogIas, Display, "%-30ls %10ls %15.2lf %15llu %15.2lf %25.2lf ", TEXT("Total"), TEXT(""), (double)TotalStats.TocRawSize / 1024.0, TotalStats.TocEntryCount, (double)TotalStats.RawSize / 1024.0 / 1024.0, (double)TotalStats.CompressedSize / 1024.0 / 1024.0)
321 Вызывает UE_LOGF(LogIas, Display, "")
322 Вызывает UE_LOGF(LogIas, Display, "** Flags: (C)ompressed / (E)ncrypted / (S)igned) / (I)ndexed) / (O)nDemand **")
323 Вызывает UE_LOGF(LogIas, Display, "")
326 Возвращает FIoStatus::Ok
```

<a id="sym-949687"></a>

## UE::IoStore::Tool::DownloadContainerFiles::__anon331815720102

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 193 · function

```
UE::IoStore::Tool::DownloadContainerFiles::__anon331815720102(int32 Lhs, int32 Rhs)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&FileToc]
194 Возвращает FileToc.ChunkOffsetLengths[Lhs].GetOffset() < FileToc.ChunkOffsetLengths[Rhs].GetOffset()
```

<a id="sym-949688"></a>

## UE::IoStore::Tool::BuildDownloadParams

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 330 · function

```
FDownloadParams UE::IoStore::Tool::BuildDownloadParams(const FContext & Context)
```

AST · строки 330–353

```
332 Объявляет — FDownloadParams Ret;
334 Записывает в Ret.Directory значение Context.Get<FStringView>(TEXT("-Directory"), Ret.Directory)
335 Записывает в Ret.ServiceUrl значение Context.Get<FStringView>(TEXT("-ServiceUrl"), Ret.ServiceUrl)
336 Записывает в Ret.Bucket значение Context.Get<FStringView>(TEXT("-Bucket"), Ret.Bucket)
337 Записывает в Ret.Region значение Context.Get<FStringView>(TEXT("-Region"), Ret.Region)
338 Записывает в Ret.AccessKey значение Context.Get<FStringView>(TEXT("-AccessKey"), Ret.AccessKey)
339 Записывает в Ret.SecretKey значение Context.Get<FStringView>(TEXT("-SecretKey"), Ret.SecretKey)
340 Записывает в Ret.SessionToken значение Context.Get<FStringView>(TEXT("-SessionToken"), Ret.SessionToken)
341 Записывает в Ret.CredentialsFile значение Context.Get<FStringView>(TEXT("-CredentialsFile"), Ret.CredentialsFile)
342 Записывает в Ret.CredentialsFileKeyName значение Context.Get<FStringView>(TEXT("-CredentialsFileKeyName"), Ret.CredentialsFileKeyName)
344 Записывает в Ret.MaxConcurrentDownloads значение Context.Get(TEXT("-MaxConcurrentDownloads"), Ret.MaxConcurrentDownloads)
346 Если (FIoStatus Validation = Ret.Validate(); !Validation.IsOk())
348   Объявляет — FString Reason = Validation.ToString();
349   Вызывает Context.Abort(*Reason)
352 Возвращает Ret
```

<a id="sym-949689"></a>

## UE::IoStore::Tool::DownloadCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Download.cpp, строка 356 · function

```
int32 UE::IoStore::Tool::DownloadCommandEntry(const Tool::FContext & Context)
```

AST · строки 356–370

```
358 Объявляет — FStringView TocPath = Context.Get<FStringView>(TEXT("TocPath"));
360 Объявляет — FDownloadParams Params = BuildDownloadParams(Context);
362 Объявляет — FIoStatus Status = DownloadContainerFiles(Params, FString(TocPath));
363 Если (!Status.IsOk())
365   Объявляет — FString Reason = Status.ToString();
366   Вызывает Context.Abort(*Reason)
369 Возвращает 0
```

<a id="sym-949690"></a>

## UE::IoStore::Tool::ExportGephiCsv

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 29 · function

```
FIoStatus UE::IoStore::Tool::ExportGephiCsv(const FPackageGraph & Graph,const FString & OutFilename)
```

AST · строки 29–83

```
31 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Exporting CSV with %d nodes and %d edges", Graph.GetNodeCount(), Graph.GetEdgeCount())
32 Объявляет — IFileManager& Ifm = IFileManager::Get();
34 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileWriter(*OutFilename));
35 Если (!Ar.IsValid())
37   Возвращает FIoStatus(EIoErrorCode::WriteError)
40 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Saving '%ls'", *OutFilename)
41 Вызывает Ar->Logf(TEXT("Id, Label"))
42 Цикл — for (int32 Idx = 0; Idx < Graph.GetNodeCount(); ++Idx)
44   Объявляет — FPackageGraph::FNode Node{Idx};
45   Объявляет — const FPackageGraph::FNodeData& Data = Graph.GetNodeData(Node);
46   Вызывает Ar->Logf(TEXT("%d, %s"), Idx, *LexToString(Data.PackageId))
49 Если (!Ar->Close())
51   Возвращает FIoStatus(EIoErrorCode::WriteError)
56 Объявляет — FString Filename = FPaths::GetBaseFilename(OutFilename);
57 Объявляет — FString Path = FPaths::GetPath(OutFilename);
58 Объявляет — FString EdgesFilename = Path / Filename + TEXT("-edges.csv");
60 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileWriter(*EdgesFilename));
61 Если (!Ar.IsValid())
63   Возвращает FIoStatus(EIoErrorCode::WriteError)
66 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Saving '%ls'", *EdgesFilename)
67 Вызывает Ar->Logf(TEXT("Source, Target, Type, Weight, Id"))
68 Цикл — for (int32 Idx = 0; Idx < Graph.GetEdgeCount(); ++Idx)
70   Объявляет — const FPackageGraph::FEdgeData& Edge = Graph.GetEdgeData(FPackageGraph::FEdge { .Index = Idx });
71   Объявляет — const float Weight = 1.0f;
72   Объявляет — const TCHAR* Type = TEXT("Directed");
73   Вызывает Ar->Logf(TEXT("%d, %d, %s, %.2f, %d"), Edge.From.Index, Edge.To.Index, Type, Weight, Idx)
76 Если (!Ar->Close())
78   Возвращает FIoStatus(EIoErrorCode::WriteError)
82 Возвращает FIoStatus::Ok
```

<a id="sym-949691"></a>

## UE::IoStore::Tool::FPackageGraph::Reserve

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 86 · function

```
void UE::IoStore::Tool::FPackageGraph::Reserve(int32 ContainerCount,int32 PackageCount)
```

AST · строки 86–92

```
88 Вызывает ContainerNodeData.Reserve(ContainerCount)
89 Вызывает NodeData.Reserve(PackageCount)
90 Вызывает EdgeData.Reserve(PackageCount)
91 Вызывает PackageIdToNode.Reserve(PackageCount)
```

<a id="sym-949692"></a>

## UE::IoStore::Tool::FPackageGraph::AddContainerNode

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 94 · function

```
FPackageGraph::FContainerNode UE::IoStore::Tool::FPackageGraph::AddContainerNode(FString && Name,const FIoContainerId & Id)
```

AST · строки 94–104

```
96 Объявляет — const int32 Index = ContainerNodeData.Num();
97 Вызывает ContainerNodeData.Add(FContainerData { .Name = MoveTemp(Name), .Id = Id })
103 Возвращает FContainerNode { .Index = Index }
```

<a id="sym-949693"></a>

## UE::IoStore::Tool::FPackageGraph::AddNode

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 106 · function

```
FPackageGraph::FNode UE::IoStore::Tool::FPackageGraph::AddNode(FPackageGraph::FContainerNode ContainerNode,const FPackageId & PackageId,const FString * Filename,uint64 ChunkSize)
```

AST · строки 106–134

```
112 Вызывает check(ContainerNode.IsValid())
113 Если (FNode Node = PackageIdToNode.FindRef(PackageId); Node.IsValid())
115   Возвращает Node
118 Объявляет — const int32 Index = NodeData.Num();
119 Объявляет — FNodeData& Data = NodeData.AddDefaulted_GetRef();
120 Записывает в Data.PackageId значение PackageId
121 Записывает в Data.Size значение ChunkSize
122 Записывает в Data.ContainerNode значение ContainerNode
124 Если (Filename != nullptr)
126   Записывает в Data.Filename значение *Filename
129 Объявляет — FNode NewNode{Index};
130 Вызывает PackageIdToNode.Add(PackageId, NewNode)
131 Вызывает ContainerNodeData[ContainerNode.Index].PackageNodes.Add(NewNode)
133 Возвращает NewNode
```

<a id="sym-949694"></a>

## UE::IoStore::Tool::FPackageGraph::AddEdge

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 136 · function

```
void UE::IoStore::Tool::FPackageGraph::AddEdge(FNode From,FNode To,bool bSoft)
```

AST · строки 136–148

```
138 Вызывает check(From.IsValid() && To.IsValid())
140 Объявляет — const FEdge Edge { .Index = EdgeData.Num() };
141 Вызывает EdgeData.Add(FEdgeData { .From = From, .To = To, .bSoft = bSoft })
143 Объявляет — FNodeData& FromNodeData = NodeData[From.Index];
144 Объявляет — FNodeData& ToNodeData = NodeData[To.Index];
146 Вызывает FromNodeData.Connections.Out.Add(Edge)
147 Вызывает ToNodeData.Connections.In.Add(Edge)
```

<a id="sym-949695"></a>

## UE::IoStore::Tool::FPackageGraph::AddMissingEdge

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 150 · function

```
void UE::IoStore::Tool::FPackageGraph::AddMissingEdge(FNode From,const FPackageId To,bool bSoft)
```

AST · строки 150–158

```
152 Вызывает check(From.IsValid())
154 Объявляет — const FMissingEdge MissingEdge { .Index = MissingEdgeData.Num() };
155 Вызывает MissingEdgeData.Add(FMissingEdgeData { .From = From, .To = To, .bSoft = bSoft})
157 Объявляет — FNodeData& FromNodeData = NodeData[From.Index];
```

<a id="sym-949696"></a>

## UE::IoStore::Tool::FPackageGraph::AddRedirect

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 160 · function

```
void UE::IoStore::Tool::FPackageGraph::AddRedirect(const FPackageId & From,const FPackageId & To)
```

Передаёт управление Redirects.Add с аргументами FRedirect { .From = From, .To = To }. Сам вызов записан как отдельная инструкция.

AST · строки 160–167

```
162 Вызывает Redirects.Add(FRedirect { .From = From, .To = To })
```

<a id="sym-949697"></a>

## UE::IoStore::Tool::FPackageGraph::AddShaderMapHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 169 · function

```
void UE::IoStore::Tool::FPackageGraph::AddShaderMapHashes(FNode Node,TConstArrayView<FShaderHash> Hashes)
```

AST · строки 169–186

```
171 Если (Hashes.IsEmpty())
173   Завершает вызов без значения
176 Объявляет — FNodeData& Data = NodeData[Node.Index];
177 Записывает в Data.ShaderMapOffset значение ShaderMapHashes.Num()
178 Записывает в Data.ShaderMapCount значение Hashes.Num()
180 Вызывает ShaderMapHashes.Append(Hashes)
182 Перебор — for (const FShaderHash& Hash : Hashes)
184   Вызывает ShaderHashToNode.Add(Hash, Node)
```

<a id="sym-949698"></a>

## UE::IoStore::Tool::FPackageGraph::GetShaderMapHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 188 · function

```
TConstArrayView<FShaderHash> UE::IoStore::Tool::FPackageGraph::GetShaderMapHashes(const FNodeData & Data)
```

AST · строки 188–196

```
190 Если (Data.ShaderMapCount < 1)
192   Возвращает TConstArrayView<FShaderHash>()
195 Возвращает MakeArrayView(ShaderMapHashes.GetData() + Data.ShaderMapOffset, Data.ShaderMapCount)
```

<a id="sym-949699"></a>

## UE::IoStore::Tool::FPackageGraph::GetNodesForShaderMapHash

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 198 · function

```
void UE::IoStore::Tool::FPackageGraph::GetNodesForShaderMapHash(const FShaderHash & Hash,TArray<FNode> & Out)
```

Передаёт управление ShaderHashToNode.MultiFind с аргументами Hash, Out. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает ShaderHashToNode.MultiFind(Hash, Out)
```

<a id="sym-949700"></a>

## UE::IoStore::Tool::FPackageGraph::Traverse

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 203 · function

```
void UE::IoStore::Tool::FPackageGraph::Traverse(FNode StartNode,bool bIncoming,bool bSkipSoftRefs,FVisitor & Visitor)
```

AST · строки 203–244

```
205 Объявляет — TSet<FNode> Visited;
206 Объявляет — TArray<FNode> Stack;
208 Вызывает check(StartNode.IsValid())
210 Вызывает Stack.Push(StartNode)
211 Цикл с условием — while (Stack.IsEmpty() == false)
213   Объявляет — const FNode Node = Stack.Pop();
215   Объявляет — bool bAlreadyInSet = false;
216   Вызывает Visited.Add(Node, &bAlreadyInSet)
217   Если (bAlreadyInSet)
219     Переходит к следующей итерации — continue;
222   Объявляет — const FNodeData& Data = GetNodeData(Node);
223   Если (Visitor.Visit(*this, Node, Data) == false)
225     Завершает вызов без значения
228   Объявляет — const TSet<FEdge>& Edges = bIncoming ? Data.Connections.In : Data.Connections.Out;
229   Перебор — for (FEdge Edge : Edges)
231     Объявляет — const FEdgeData& ToTraverseEdgeData = EdgeData[Edge.Index];
232     Если (ToTraverseEdgeData.bSoft && bSkipSoftRefs)
234       Переходит к следующей итерации — continue;
237     Объявляет — const FNode ToTraverse = bIncoming ? ToTraverseEdgeData.From : ToTraverseEdgeData.To;
238     Если (Visited.Contains(ToTraverse) == false)
240       Вызывает Stack.Push(ToTraverse)
```

<a id="sym-949701"></a>

## UE::IoStore::Tool::FPackageGraph::Build

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 246 · function

```
void UE::IoStore::Tool::FPackageGraph::Build(TConstArrayView<FString> ContainerFilenames,const FKeyChain & KeyChain,bool bIncludeSoftRefs,bool bShaderMaps,bool bIncludeOnDemand,FPackageGraph & Graph)
```

AST · строки 246–552

```
254 Объявляет — using namespace UE::IoStore::Serialization;
255 Объявляет — using namespace UE::IoStore::Serialization::V1;
257 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Building package graph...")
259 Объявляет — TMap<FGuid, FAES::FAESKey> EncryptionKeys;
260 Перебор — for (const TPair<FGuid, FNamedAESKey>& KeyPair: KeyChain.GetEncryptionKeys())
262   Вызывает EncryptionKeys.Add(KeyPair.Key, KeyPair.Value.Key)
265 Операция — struct FLoadedContainer { FString Name; FIoStoreReader Reader; FOnDemandTocStorage OnDemandContainerStorage; FOnDemandContainerTocView OnDemandContainerView; FIoContainerHeader Header; TMap<FIoChunkId, FString> ChunkFileNamesMap; bool bOnDemand = false; }
275 Объявляет — TArray<TUniquePtr<FLoadedContainer>> Containers;
276 Вызывает Containers.Reserve(ContainerFilenames.Num())
277 Объявляет — int32 TotalPackages = 0;
280 Перебор — for (const FString& Filename : ContainerFilenames)
283   Если (FPaths::GetExtension(Filename, false) != TEXT("utoc") && FPaths::GetExtension(Filename, false) != TEXT("uondemandtoc"))
285     Переходит к следующей итерации — continue;
289   Если (FPaths::GetExtension(FPaths::GetBaseFilename(Filename), false) == TEXT("o"))
291     Переходит к следующей итерации — continue;
294   Объявляет — FString Path = Filename;
296   Если (FPaths::GetExtension(Filename, false) == TEXT("uondemandtoc"))
298     Если (bIncludeOnDemand == false)
300       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Skipping '%ls'", *Filename)
301       Переходит к следующей итерации — continue;
304     Объявляет — TIoStatusOr<FOnDemandTocReader> MaybeReader = FOnDemandTocReader::Read(Filename);
306     Если (MaybeReader.IsOk() == false)
308       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open container '%ls' for reading due to: '%ls'", *Path, *MaybeReader.Status().ToString())
310       Переходит к следующей итерации — continue;
313     Объявляет — FOnDemandTocReader Reader = MaybeReader.ConsumeValueOrDie();
315     Перебор — for (const FOnDemandContainerEntry& ContainerEntry : Reader.Containers())
317       Объявляет — TUniquePtr<FLoadedContainer> Container = MakeUnique<FLoadedContainer>();
318       Записывает в Container->bOnDemand значение true
320       Объявляет — TIoStatusOr<FOnDemandContainerTocView> MaybeContainerView = Reader.ReadContainer(ContainerEntry, Container->OnDemandContainerStorage, EOnDemandTocReaderOptions::None);
323       Если (MaybeContainerView.IsOk() == false)
325         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to read on-demand container TOC '%ls', reason: %ls", *Filename, *MaybeContainerView.Status().ToString())
327         Переходит к следующей итерации — continue;
330       Объявляет — FOnDemandContainerTocView ContainerView = MaybeContainerView.ConsumeValueOrDie();
331       Если (ContainerView.ContainerHeaderChunk.GetSize() > 0)
333         Объявляет — FLargeMemoryReader Ar(ContainerView.ContainerHeaderChunk.GetData(), ContainerView.ContainerHeaderChunk.GetSize());
335         Операция — Ar << Container->Header
336         Если (Ar.IsError())
338           Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to serialize container header, filename '%ls'", *Filename)
339           Переходит к следующей итерации — continue;
342         Если (Container->Header.SoftPackageReferencesSerialInfo.Size > 0)
344           Вызывает Ar.Seek(Container->Header.SoftPackageReferencesSerialInfo.Offset)
345           Операция — Ar << Container->Header.SoftPackageReferences
348         Если (Ar.IsError())
350           Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to serialize container soft references, filename '%ls'", *Filename)
351           Переходит к следующей итерации — continue;
354         Перебор — for (const FIoContainerHeaderPackageRedirect& Redirect : Container->Header.PackageRedirects)
356           Вызывает Graph.AddRedirect(Redirect.SourcePackageId, Redirect.TargetPackageId)
360       Записывает в Container->OnDemandContainerView значение ContainerView
361       Обновляет TotalPackages операцией += с Container->Header.PackageIds.Num()
362       Записывает в Container->Name значение FString(ContainerView.Header.ContainerName())
363       Вызывает Containers.Add(MoveTemp(Container))
366   Иначе
368     Объявляет — TUniquePtr<FLoadedContainer> Container = MakeUnique<FLoadedContainer>();
369     Объявляет — FIoStatus Status = Container->Reader.Initialize(*FPaths::ChangeExtension(Path, TEXT("")), EncryptionKeys);
371     Если (!Status.IsOk())
373       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to open container '%ls' for reading due to: '%ls'", *Path, *Status.ToString())
374       Переходит к следующей итерации — continue;
377     Объявляет — const FIoChunkId HeaderChunkId = CreateContainerHeaderChunkId(Container->Reader.GetContainerId());
378     Объявляет — TIoStatusOr<FIoBuffer> Chunk = Container->Reader.Read(HeaderChunkId, FIoReadOptions());
380     Если (Chunk.IsOk() == false)
383       Переходит к следующей итерации — continue;
386     Объявляет — FIoBuffer Buffer = Chunk.ValueOrDie();
387     Объявляет — FLargeMemoryReader Ar(Buffer.GetData(), Buffer.GetSize());
389     Операция — Ar << Container->Header
390     Если (Ar.IsError())
392       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to serialize container header, filename '%ls'", *Filename)
393       Переходит к следующей итерации — continue;
396     Если (Container->Header.SoftPackageReferencesSerialInfo.Size > 0)
398       Вызывает Ar.Seek(Container->Header.SoftPackageReferencesSerialInfo.Offset)
399       Операция — Ar << Container->Header.SoftPackageReferences
402     Если (Ar.IsError())
404       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to serialize container soft references, filename '%ls'", *Filename)
405       Переходит к следующей итерации — continue;
408     Перебор — for (const FIoContainerHeaderPackageRedirect& Redirect : Container->Header.PackageRedirects)
410       Вызывает Graph.AddRedirect(Redirect.SourcePackageId, Redirect.TargetPackageId)
413     Вызывает Container->Reader.GetDirectoryIndexReader().IterateDirectoryIndex(FIoDirectoryIndexHandle::RootDirectory(), TEXT(""), [&Container](FStringView Filename, uint32 TocEntryIndex) -> bool { TIoStatusOr<FIoStoreTocChunkInfo> ChunkInfo = Container->Reader.GetChunkInfo(TocEntryIndex); if (ChunkInfo.IsOk()) { Container->ChunkFileNamesMap.Add(ChunkInfo.ValueOrDie().Id, FString(Filename)); } return true; })
424     Обновляет TotalPackages операцией += с Container->Header.PackageIds.Num()
425     Записывает в Container->Name значение FPaths::GetBaseFilename(Filename)
426     Вызывает Containers.Add(MoveTemp(Container))
430 Вызывает Graph.Reserve(Containers.Num(), TotalPackages)
433 Перебор — for (const TUniquePtr<FLoadedContainer>& Container : Containers)
435   Объявляет — const FIoContainerHeader& Header = Container->Header;
436   Объявляет — const FIoContainerId ContainerId = Container->bOnDemand ? Container->OnDemandContainerView.Header.ContainerId() : Container->Reader.GetContainerId();
440   Объявляет — FString Name = Container->Name;
441   Объявляет — const FPackageGraph::FContainerNode ContainerNode = Graph.AddContainerNode(MoveTemp(Name), ContainerId);
442   Объявляет — const int32 NodeCount = Graph.GetNodeCount();
444   Цикл — for (int32 Idx = 0; Idx < Header.PackageIds.Num(); ++Idx)
446     Объявляет — const FPackageId PackageId = Header.PackageIds[Idx];
447     Объявляет — const FIoChunkId ChunkId = CreatePackageDataChunkId(PackageId);
448     Объявляет — const FString* ChunkFilename = Container->ChunkFileNamesMap.Find(ChunkId);
450     Объявляет — uint64 ChunkSize = 0;
451     Если (Container->bOnDemand)
453       Объявляет — const FOnDemandContainerTocView& ContainerView = Container->OnDemandContainerView;
454       Объявляет — const int32 Index = Algo::LowerBound(ContainerView.ChunkIds, ChunkId);
455       Если (Index < 0 || Index >= ContainerView.ChunkIds.Num() || ContainerView.ChunkIds[Index] != ChunkId)
457         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find chunk info for package '%ls'", *LexToString(PackageId))
458         Переходит к следующей итерации — continue;
460       Записывает в ChunkSize значение ContainerView.ChunkEntries[Index].GetDiskSize()
462     Иначе
464       Объявляет — TIoStatusOr<FIoStoreTocChunkInfo> ChunkInfo = Container->Reader.GetChunkInfo(ChunkId);
465       Если (ChunkInfo.IsOk() == false)
467         Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find chunk info for package '%ls'", *LexToString(PackageId))
468         Переходит к следующей итерации — continue;
470       Записывает в ChunkSize значение Align(ChunkInfo.ValueOrDie().CompressedSize, 16)
473     Вызывает Graph.AddNode(ContainerNode, PackageId, ChunkFilename, ChunkSize)
476   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Created %d node(s) from '%ls'", Graph.GetNodeCount() - NodeCount, *Container->Name)
480 Перебор — for (const TUniquePtr<FLoadedContainer>& Container : Containers)
482   Объявляет — const FString& Name = Container->Name;
483   Объявляет — const FIoContainerHeader& Header = Container->Header;
484   Объявляет — const int32 EdgeCount = Graph.GetEdgeCount();
486   Объявляет — TConstArrayView<FFilePackageStoreEntry> PackageStoreEntries = MakeArrayView( reinterpret_cast<const FFilePackageStoreEntry*>(Header.StoreEntries.GetData()), Header.PackageIds.Num());
489   Объявляет — TConstArrayView<FFilePackageStoreEntrySoftReferences> AllSoftReferences;
490   Если (Header.SoftPackageReferences.bContainsSoftPackageReferences)
492     Записывает в AllSoftReferences значение MakeArrayView<const FFilePackageStoreEntrySoftReferences>( reinterpret_cast<const FFilePackageStoreEntrySoftReferences*>(Header.SoftPackageReferences.PackageIndices.GetData()), Header.PackageIds.Num())
497   Цикл — for (int32 Idx = 0; Idx < Header.PackageIds.Num(); ++Idx)
499     Объявляет — const FPackageId PackageId = Header.PackageIds[Idx];
500     Объявляет — const FFilePackageStoreEntry& Entry = PackageStoreEntries[Idx];
503     Объявляет — FPackageGraph::FNode FromNode = Graph.GetNode(PackageId);
504     Вызывает check(FromNode.IsValid())
505     Перебор — for (const FPackageId& ImportedPackageId : Entry.ImportedPackages)
507       Объявляет — const bool bSoftEdge = false;
508       Объявляет — const FPackageGraph::FNode ToNode = Graph.GetNode(ImportedPackageId);
509       Если (ToNode.IsValid())
512         Вызывает Graph.AddEdge(FromNode, ToNode, bSoftEdge)
514       Иначе
516         Вызывает Graph.AddMissingEdge(FromNode, ImportedPackageId, bSoftEdge)
521     Если (bIncludeSoftRefs && AllSoftReferences.IsEmpty() == false)
523       Объявляет — const FFilePackageStoreEntrySoftReferences& SoftRefs = AllSoftReferences[Idx];
524       Если (SoftRefs.Indices.Num() > 0)
526         Перебор — for (int32 SoftRefIdx : SoftRefs.Indices)
528           Объявляет — const bool bSoftEdge = true;
529           Объявляет — const FPackageId SoftRef = Header.SoftPackageReferences.PackageIds[SoftRefIdx];
530           Объявляет — const FPackageGraph::FNode ToNode = Graph.GetNode(SoftRef);
531           Если (ToNode.IsValid())
533             Вызывает Graph.AddEdge(FromNode, ToNode, bSoftEdge)
535           Иначе
537             Вызывает Graph.AddMissingEdge(FromNode, SoftRef, bSoftEdge)
544     Если (bShaderMaps)
546       Вызывает Graph.AddShaderMapHashes(FromNode, MakeArrayView(Entry.ShaderMapHashes.Data(), Entry.ShaderMapHashes.Num()))
550   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Created %d edges(s) from '%ls'", Graph.GetEdgeCount() - EdgeCount, *Name)
```

<a id="sym-949702"></a>

## UE::IoStore::Tool::FPackageGraph::Build::__anone7b12dcc0102

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 415 · function

```
bool UE::IoStore::Tool::FPackageGraph::Build::__anone7b12dcc0102(FStringView Filename, uint32 TocEntryIndex)
```

Лямбда AST · строки 415–422

```
414 Захват лямбды — [&Container]
416 Объявляет — TIoStatusOr<FIoStoreTocChunkInfo> ChunkInfo = Container->Reader.GetChunkInfo(TocEntryIndex);
417 Если (ChunkInfo.IsOk())
419   Вызывает Container->ChunkFileNamesMap.Add(ChunkInfo.ValueOrDie().Id, FString(Filename))
421 Возвращает true
```

<a id="sym-949703"></a>

## UE::IoStore::Tool::FPackageGraph::Save

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 554 · function

```
FIoStatus UE::IoStore::Tool::FPackageGraph::Save(const FPackageGraph & Graph,const FString & Filename)
```

AST · строки 554–603

```
556 Объявляет — const FString Ext = FPaths::GetExtension(Filename);
558 Если (Ext == TEXT("json") || Ext == TEXT("cb"))
560   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Saving graph to '%ls'", *Filename)
562   Объявляет — IFileManager& Ifm = IFileManager::Get();
563   Объявляет — FCbWriter Writer;
565   Операция — Writer << Graph
567   Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(Ifm.CreateFileWriter(*Filename));
568   Если (Ar.IsValid())
570     Если (Ext == TEXT("cb"))
572       Вызывает Writer.Save(*Ar)
574     Иначе
576       Объявляет — FCbObject GraphCb = Writer.Save().AsObject();
577       Объявляет — TUtf8StringBuilder<4096> Sb;
578       Вызывает CompactBinaryToJson(GraphCb, Sb)
579       Объявляет — UTF8CHAR UTF8BOM[] = { (UTF8CHAR)0xEF, (UTF8CHAR)0xBB, (UTF8CHAR)0xBF };
580       Вызывает Ar->Serialize(&UTF8BOM, UE_ARRAY_COUNT(UTF8BOM) * sizeof(UTF8CHAR))
581       Вызывает Ar->Serialize(Sb.GetData(), Sb.Len() * sizeof(UTF8CHAR))
583     Вызывает Ar->Close()
585     Если (Ar->IsError())
587       Возвращает FIoStatus(EIoErrorCode::WriteError)
590     Возвращает FIoStatus::Ok
592   Иначе
594     Возвращает FIoStatus(EIoErrorCode::FileOpenFailed)
597 Иначе
597   Если (Ext == TEXT("csv"))
599     Возвращает ExportGephiCsv(Graph, Filename)
602 Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Unsupported file format"))
```

<a id="sym-949704"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 606 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph::FIndex & Index)
```

AST · строки 606–615

```
608 Если (Field.IsInteger())
610   Записывает в Index.Index значение Field.AsInt32()
611   Возвращает true
614 Возвращает false
```

<a id="sym-949705"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 618 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph::FIndex & Index)
```

Границы Ctags · строки 618–622

```
620 Вызывает Writer.AddInteger(Index.Index)
621 Возвращает Writer
```

<a id="sym-949706"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 625 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph::FEdgeData & Edge)
```

AST · строки 625–637

```
627 Если (FCbObjectView Obj = Field.AsObjectView())
629   Записывает в Edge.From значение FPackageGraph::FNode { .Index = Obj["From"].AsInt32() }
630   Записывает в Edge.To значение FPackageGraph::FNode { .Index = Obj["To"].AsInt32() }
631   Записывает в Edge.bSoft значение Obj["Soft"].AsBool()
633   Возвращает true
636 Возвращает false
```

<a id="sym-949707"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 640 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph::FEdgeData & Edge)
```

Границы Ctags · строки 640–649

```
642 Вызывает Writer.BeginObject()
643 Операция — Writer << UTF8TEXT("From") << Edge.From
644 Операция — Writer << UTF8TEXT("To") << Edge.To
645 Операция — Writer << UTF8TEXT("Soft") << Edge.bSoft
646 Вызывает Writer.EndObject()
648 Возвращает Writer
```

<a id="sym-949708"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 652 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph::FNodeData & Node)
```

AST · строки 652–687

```
654 Объявляет — FCbObjectView Obj = Field.AsObjectView();
656 Если (!Obj)
658   Возвращает false
661 Записывает в Node.Filename значение FString(Obj["Filename"].AsString())
662 Записывает в Node.PackageId значение FPackageId::FromValue(Obj["PackageId"].AsUInt64())
663 Записывает в Node.Size значение Obj["Size"].AsUInt64()
664 Записывает в Node.ContainerNode значение FPackageGraph::FContainerNode { .Index = Obj["Container"].AsInt32() }
665 Записывает в Node.ShaderMapOffset значение Obj["ShaderMapOffset"].AsInt32(INDEX_NONE)
666 Записывает в Node.ShaderMapCount значение Obj["ShaderMapCount"].AsInt32(0)
668 Если (FCbArrayView ArrayView = Obj["In"].AsArrayView())
670   Вызывает Node.Connections.In.Reserve(int32(ArrayView.Num()))
671   Перебор — for (FCbFieldView ArrayField : ArrayView)
673     Вызывает Node.Connections.In.Add(FPackageGraph::FEdge { .Index = ArrayField.AsInt32() })
677 Если (FCbArrayView ArrayView = Obj["Out"].AsArrayView())
679   Вызывает Node.Connections.Out.Reserve(int32(ArrayView.Num()))
680   Перебор — for (FCbFieldView ArrayField : ArrayView)
682     Вызывает Node.Connections.Out.Add(FPackageGraph::FEdge { .Index = ArrayField.AsInt32() })
686 Возвращает true
```

<a id="sym-949709"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 690 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph::FNodeData & Data)
```

Границы Ctags · строки 690–716

```
692 Вызывает Writer.BeginObject()
693 Операция — Writer << UTF8TEXT("Filename") << Data.Filename
694 Операция — Writer << UTF8TEXT("PackageId") << Data.PackageId.Value()
695 Операция — Writer << UTF8TEXT("Size") << Data.Size
696 Операция — Writer << UTF8TEXT("Container") << Data.ContainerNode
697 Операция — Writer << UTF8TEXT("ShaderMapOffset") << Data.ShaderMapOffset
698 Операция — Writer << UTF8TEXT("ShaderMapCount") << Data.ShaderMapCount
700 Вызывает Writer.BeginArray(UTF8TEXT("In"))
701 Перебор — for (FPackageGraph::FEdge Edge : Data.Connections.In)
703   Операция — Writer << Edge
705 Вызывает Writer.EndArray()
707 Вызывает Writer.BeginArray(UTF8TEXT("Out"))
708 Перебор — for (FPackageGraph::FEdge Edge : Data.Connections.Out)
710   Операция — Writer << Edge
712 Вызывает Writer.EndArray()
714 Вызывает Writer.EndObject()
715 Возвращает Writer
```

<a id="sym-949710"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 719 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph::FContainerData & Container)
```

AST · строки 719–753

```
721 Объявляет — FCbObjectView Obj = Field.AsObjectView();
723 Если (!Obj)
725   Возвращает false
728 Записывает в Container.Name значение FString(Obj["Name"].AsString())
729 Если (!LoadFromCompactBinary(Obj["Id"], Container.Id))
731   Возвращает false
734 Если (FCbArrayView ArrayView = Obj["In"].AsArrayView())
736   Вызывает Container.Connections.In.Reserve(int32(ArrayView.Num()))
737   Перебор — for (FCbFieldView ArrayField : ArrayView)
739     Вызывает Container.Connections.In.Add(FPackageGraph::FEdge { .Index = ArrayField.AsInt32() })
743 Если (FCbArrayView ArrayView = Obj["Out"].AsArrayView())
745   Вызывает Container.Connections.Out.Reserve(int32(ArrayView.Num()))
746   Перебор — for (FCbFieldView ArrayField : ArrayView)
748     Вызывает Container.Connections.Out.Add(FPackageGraph::FEdge { .Index = ArrayField.AsInt32() })
752 Возвращает true
```

<a id="sym-949711"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 756 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph::FContainerData & Container)
```

Границы Ctags · строки 756–778

```
758 Вызывает Writer.BeginObject()
759 Операция — Writer << UTF8TEXT("Name") << Container.Name
760 Операция — Writer << UTF8TEXT("Id") << Container.Id
762 Вызывает Writer.BeginArray(UTF8TEXT("In"))
763 Перебор — for (FPackageGraph::FEdge Edge : Container.Connections.In)
765   Операция — Writer << Edge
767 Вызывает Writer.EndArray()
769 Вызывает Writer.BeginArray(UTF8TEXT("Out"))
770 Перебор — for (FPackageGraph::FEdge Edge : Container.Connections.Out)
772   Операция — Writer << Edge
774 Вызывает Writer.EndArray()
776 Вызывает Writer.EndObject()
777 Возвращает Writer
```

<a id="sym-949712"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 781 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph::FMissingEdgeData & MissingEdge)
```

AST · строки 781–793

```
783 Если (FCbObjectView Obj = Field.AsObjectView())
785   Записывает в MissingEdge.From значение FPackageGraph::FNode { .Index = Obj["From"].AsInt32() }
786   Записывает в MissingEdge.To значение FPackageId::FromValue(Obj["To"].AsUInt64())
787   Записывает в MissingEdge.bSoft значение Obj["Soft"].AsBool()
789   Возвращает true
792 Возвращает false
```

<a id="sym-949713"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 796 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph::FMissingEdgeData & MissingEdge)
```

Границы Ctags · строки 796–805

```
798 Вызывает Writer.BeginObject()
799 Операция — Writer << UTF8TEXT("From") << MissingEdge.From
800 Операция — Writer << UTF8TEXT("To") << MissingEdge.To.Value()
801 Операция — Writer << UTF8TEXT("Soft") << MissingEdge.bSoft
802 Вызывает Writer.EndObject()
804 Возвращает Writer
```

<a id="sym-949714"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 808 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph::FRedirect & Redirect)
```

AST · строки 808–819

```
810 Если (FCbObjectView Obj = Field.AsObjectView())
812   Записывает в Redirect.From значение FPackageId::FromValue(Obj["From"].AsUInt64())
813   Записывает в Redirect.To значение FPackageId::FromValue(Obj["To"].AsUInt64())
815   Возвращает true
818 Возвращает false
```

<a id="sym-949715"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 822 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph::FRedirect & Redirect)
```

Границы Ctags · строки 822–830

```
824 Вызывает Writer.BeginObject()
825 Операция — Writer << UTF8TEXT("From") << Redirect.From.Value()
826 Операция — Writer << UTF8TEXT("To") << Redirect.To.Value()
827 Вызывает Writer.EndObject()
829 Возвращает Writer
```

<a id="sym-949716"></a>

## UE::IoStore::Tool::operator <<

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 833 · function

```
FCbWriter & UE::IoStore::Tool::operator <<(FCbWriter & Writer,const FPackageGraph & Graph)
```

Границы Ctags · строки 833–900

```
835 Вызывает Writer.BeginObject()
837 Если (Graph.ContainerNodeData.IsEmpty() == false)
839   Вызывает Writer.BeginArray(UTF8TEXT("Containers"))
840   Перебор — for (const FPackageGraph::FContainerData& Data : Graph.ContainerNodeData)
842     Операция — Writer << Data
844   Вызывает Writer.EndArray()
847 Если (Graph.NodeData.IsEmpty() == false)
849   Вызывает Writer.BeginArray(UTF8TEXT("Nodes"))
850   Перебор — for (const FPackageGraph::FNodeData& Data : Graph.NodeData)
852     Операция — Writer << Data
854   Вызывает Writer.EndArray()
857 Если (Graph.EdgeData.IsEmpty() == false)
859   Вызывает Writer.BeginArray(UTF8TEXT("Edges"))
860   Перебор — for (const FPackageGraph::FEdgeData& Edge : Graph.EdgeData)
862     Операция — Writer << Edge
864   Вызывает Writer.EndArray()
867 Если (Graph.MissingEdgeData.IsEmpty() == false)
869   Вызывает Writer.BeginArray(UTF8TEXT("MissingEdges"))
870   Перебор — for (const FPackageGraph::FMissingEdgeData& Missing : Graph.MissingEdgeData)
872     Операция — Writer << Missing
874   Вызывает Writer.EndArray()
877 Если (Graph.Redirects.IsEmpty() == false)
879   Вызывает Writer.BeginArray(UTF8TEXT("Redirects"))
880   Перебор — for (const FPackageGraph::FRedirect& Redirect : Graph.Redirects)
882     Операция — Writer << Redirect
884   Вызывает Writer.EndArray()
887 Если (Graph.ShaderMapHashes.IsEmpty() == false)
889   Вызывает Writer.BeginArray(UTF8TEXT("ShaderMapHashes"))
890   Перебор — for (const FShaderHash& Hash : Graph.ShaderMapHashes)
892     Операция — Writer << Hash
894   Вызывает Writer.EndArray()
897 Вызывает Writer.EndObject()
899 Возвращает Writer
```

<a id="sym-949717"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 903 · function

```
bool UE::IoStore::Tool::LoadFromCompactBinary(FCbFieldView Field,FPackageGraph & Graph)
```

AST · строки 903–1015

```
905 Объявляет — FCbObjectView Obj = Field.AsObjectView();
907 Если (!Obj)
909   Возвращает false
912 Если (FCbArrayView ArrayView = Obj["Containers"].AsArrayView())
914   Вызывает Graph.ContainerNodeData.Reserve(int32(ArrayView.Num()))
915   Перебор — for (FCbFieldView ArrayField : ArrayView)
917     Если (!LoadFromCompactBinary(ArrayField, Graph.ContainerNodeData.AddDefaulted_GetRef()))
919       Возвращает false
924 Если (FCbArrayView ArrayView = Obj["Nodes"].AsArrayView())
926   Вызывает Graph.NodeData.Reserve(int32(ArrayView.Num()))
927   Перебор — for (FCbFieldView ArrayField : ArrayView)
929     Объявляет — const int32 Index = Graph.NodeData.Num();
930     Объявляет — FPackageGraph::FNode Node { .Index = Index };
931     Объявляет — FPackageGraph::FNodeData& Data = Graph.NodeData.AddDefaulted_GetRef();
933     Если (LoadFromCompactBinary(ArrayField, Data))
935       Вызывает Graph.PackageIdToNode.Add(Data.PackageId, Node)
936       Вызывает Graph.ContainerNodeData[Data.ContainerNode.Index].PackageNodes.Add(Node)
938     Иначе
940       Возвращает false
945 Если (FCbArrayView ArrayView = Obj["Edges"].AsArrayView())
947   Вызывает Graph.EdgeData.Reserve(int32(ArrayView.Num()))
948   Перебор — for (FCbFieldView ArrayField : ArrayView)
950     Если (!LoadFromCompactBinary(ArrayField, Graph.EdgeData.AddDefaulted_GetRef()))
952       Возвращает false
957 Если (FCbArrayView ArrayView = Obj["MissingEdges"].AsArrayView())
959   Вызывает Graph.MissingEdgeData.Reserve(int32(ArrayView.Num()))
960   Перебор — for (FCbFieldView ArrayField : ArrayView)
962     Если (!LoadFromCompactBinary(ArrayField, Graph.MissingEdgeData.AddDefaulted_GetRef()))
964       Возвращает false
969 Если (FCbArrayView ArrayView = Obj["Redirects"].AsArrayView())
971   Вызывает Graph.Redirects.Reserve(int32(ArrayView.Num()))
972   Перебор — for (FCbFieldView ArrayField : ArrayView)
974     Объявляет — FPackageGraph::FRedirect Redirect;
975     Если (LoadFromCompactBinary(ArrayField, Redirect))
977       Вызывает Graph.Redirects.Add(Redirect)
979     Иначе
981       Возвращает false
986 Если (FCbArrayView ArrayView = Obj["ShaderMapHashes"].AsArrayView())
988   Вызывает Graph.ShaderMapHashes.Reserve(int32(ArrayView.Num()))
989   Перебор — for (FCbFieldView ArrayField : ArrayView)
991     Объявляет — FShaderHash Hash;
992     Если (LoadFromCompactBinary(ArrayField, Hash))
994       Вызывает Graph.ShaderMapHashes.Add(Hash)
996     Иначе
998       Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to load shader map hash")
999       Возвращает false
1004 Перебор — for (int32 Index = 0; const FPackageGraph::FNodeData& Data : Graph.NodeData)
1006   Объявляет — const FPackageGraph::FNode Node { .Index = Index++ };
1007   Объявляет — TConstArrayView<FShaderHash> Hashes = Graph.GetShaderMapHashes(Data);
1008   Перебор — for (const FShaderHash& Hash : Hashes)
1010     Вызывает Graph.ShaderHashToNode.Add(Hash, Node)
1014 Возвращает true
```

<a id="sym-949718"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 1018 · function

```
FIoStatus UE::IoStore::Tool::LoadFromCompactBinary(const FString & Filename,FPackageGraph & OutGraph)
```

AST · строки 1018–1038

```
1020 Объявляет — IFileManager& Ifm = IFileManager::Get();
1022 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileReader(*Filename));
1024 Если (Ar.IsValid() == false)
1026   Возвращает FIoStatusBuilder(EIoErrorCode::FileNotOpen) << TEXT("Failed to open '") << Filename << TEXT("'")
1029 Если (FCbField GraphCb = LoadCompactBinary(*Ar))
1031   Если (LoadFromCompactBinary(GraphCb, OutGraph))
1033     Возвращает FIoStatus::Ok
1037 Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read combact binary from '") << Filename << TEXT("'")
```

<a id="sym-949719"></a>

## UE::IoStore::Tool::GraphTool::GlobContainers

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 1045 · function

```
TArray<FString> UE::IoStore::Tool::GraphTool::GlobContainers(const FContext & Context)
```

AST · строки 1045–1084

```
1047 Объявляет — IFileManager& Ifm = IFileManager::Get();
1049 Объявляет — const FString GlobPattern = FString(Context.Get<FStringView>(TEXT("ContainerGlob")));
1050 Объявляет — TArray<FString> Ret;
1052 Если (Ifm.FileExists(*GlobPattern))
1054   Вызывает Ret.Add(GlobPattern)
1056 Иначе
1056   Если (Ifm.DirectoryExists(*GlobPattern))
1058     Объявляет — FString Directory = GlobPattern;
1059     Вызывает FPaths::NormalizeDirectoryName(Directory)
1061     Объявляет — TArray<FString> FoundContainerFiles;
1062     Вызывает Ifm.FindFiles(FoundContainerFiles, *(Directory / TEXT("*.utoc")), true, false)
1064     Перебор — for (const FString& Filename : FoundContainerFiles)
1066       Вызывает Ret.Emplace(Directory / Filename)
1069   Иначе
1071     Объявляет — FString Directory = FPaths::GetPath(GlobPattern);
1072     Вызывает FPaths::NormalizeDirectoryName(Directory)
1074     Объявляет — TArray<FString> FoundContainerFiles;
1075     Вызывает Ifm.FindFiles(FoundContainerFiles, *GlobPattern, true, false)
1077     Перебор — for (const FString& Filename : FoundContainerFiles)
1079       Вызывает Ret.Emplace(Directory / Filename)
1083 Возвращает Ret
```

<a id="sym-949720"></a>

## UE::IoStore::Tool::BuildGraphCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 1089 · function

```
int32 UE::IoStore::Tool::BuildGraphCommandEntry(const FContext & Context)
```

AST · строки 1089–1126

```
1091 Записывает в GPrintLogCategory значение false
1092 Записывает в GPrintLogVerbosity значение false
1093 Записывает в GPrintLogTimes значение ELogTimes::None
1095 Объявляет — TArray<FString> Containers = GraphTool::GlobContainers(Context);
1096 Объявляет — FKeyChain KeyChain = Common::LoadCryptoKeys(Context);
1097 Объявляет — FString OutFilename = FString(Context.Get<FStringView>(TEXT("-Out")));
1099 Если (Containers.IsEmpty())
1101   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find any container(s).")
1102   Возвращает -1
1105 Если (OutFilename.IsEmpty())
1107   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "No filename specified")
1108   Возвращает -1
1111 Объявляет — const bool bSkipSoftRefs = Context.Get<bool>(TEXT("-SkipSoftRefs"));
1112 Объявляет — const bool bShaderMaps = Context.Get<bool>(TEXT("-ShaderMaps"));
1113 Объявляет — const bool bIncludeOnDemand = Context.Get<bool>(TEXT("-IncludeOnDemand"));
1115 Объявляет — FPackageGraph Graph;
1116 Вызывает FPackageGraph::Build(Containers, KeyChain, !bSkipSoftRefs, bShaderMaps, bIncludeOnDemand, Graph)
1117 Объявляет — FIoStatus Status = FPackageGraph::Save(Graph, OutFilename);
1119 Если (Status.IsOk() == false)
1121   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *Status.ToString())
1122   Возвращает -1
1125 Возвращает 0
```

<a id="sym-949721"></a>

## UE::IoStore::Tool::QueryGraphCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 1129 · function

```
int32 UE::IoStore::Tool::QueryGraphCommandEntry(const FContext & Context)
```

AST · строки 1129–1350

```
1131 Записывает в GPrintLogCategory значение false
1132 Записывает в GPrintLogVerbosity значение false
1133 Записывает в GPrintLogTimes значение ELogTimes::None
1135 Объявляет — FString GraphFilename = FString(Context.Get<FStringView>(TEXT("Graph")));
1136 Объявляет — FPackageGraph Graph;
1138 Объявляет — bool bTraverse = false;
1139 Объявляет — bool bPrintDeps = false;
1140 Объявляет — FPackageId PackageId = FPackageId();
1141 Объявляет — TArray<FShaderHash> ShaderMapHashes;
1143 Если (FStringView ShaderHashView = Context.Get<FStringView>(TEXT("-Shader")); ShaderHashView.IsEmpty() == false)
1145   Объявляет — IFileManager& Ifm = IFileManager::Get();
1146   Объявляет — FString Filename = FString(ShaderHashView);
1148   Объявляет — auto ParseHash = [&ShaderMapHashes](const FString& Str) { if (Str.Len() == FShaderHash::GetStringLen()) { LexFromString(ShaderMapHashes.AddDefaulted_GetRef(), *Str); } else { UE_LOGF(LogIoStoreOnDemand, Warning, "Skipping invalid shader hash '%ls' (expected %d hex chars)", *Str, FShaderHash::GetStringLen()); } };
1160   Если (Ifm.FileExists(*Filename))
1162     Объявляет — TArray<FString> Lines;
1163     Вызывает FFileHelper::LoadFileToStringArray(Lines, *Filename)
1164     Перебор — for (const FString& Line : Lines)
1166       Если (Line.IsEmpty() == false)
1168         Вызывает ParseHash(Line)
1172   Иначе
1174     Вызывает ParseHash(FString(ShaderHashView))
1178 Если (FStringView PackageNameOrId = Context.Get<FStringView>(TEXT("-Traverse")); PackageNameOrId.IsEmpty() == false)
1180   Вызывает LexFromString(PackageId, PackageNameOrId)
1181   Записывает в bTraverse значение true
1184 Если (FStringView PackageNameOrId = Context.Get<FStringView>(TEXT("-Deps")); PackageNameOrId.IsEmpty() == false)
1186   Вызывает LexFromString(PackageId, PackageNameOrId)
1187   Записывает в bPrintDeps значение true
1190 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Loading graph '%ls'", *GraphFilename)
1191 Если (FIoStatus Status = LoadFromCompactBinary(GraphFilename, Graph); !Status.IsOk())
1193   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "%ls", *Status.ToString())
1194   Возвращает -1
1197 Если (ShaderMapHashes.IsEmpty() == false)
1199   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1200   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-40s %-40s %-20s %s", "ShaderMapHash", "Container", "Package ID", "Filename")
1202   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "----------------------------------------------------------------------------------------------------------------")
1203   Перебор — for (const FShaderHash& Hash : ShaderMapHashes)
1205     Объявляет — TArray<FPackageGraph::FNode> Nodes;
1206     Вызывает Graph.GetNodesForShaderMapHash(Hash, Nodes)
1208     Если (Nodes.IsEmpty())
1210       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-40ls %ls", *LexToString(Hash), TEXT("<NotFound>"))
1211       Переходит к следующей итерации — continue;
1214     Перебор — for (int32 Idx = 0; const FPackageGraph::FNode& Node : Nodes)
1216       Объявляет — const FPackageGraph::FNodeData& Data = Graph.GetNodeData(Node);
1217       Объявляет — const FPackageGraph::FContainerData& ContainerData = Graph.GetContainerData(Data.ContainerNode);
1219       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-40ls %-40ls %-20ls %ls", *LexToString(Hash), *ContainerData.Name, *LexToString(Data.PackageId), *Data.Filename)
1224   Возвращает 0
1227 Если (PackageId.IsValid() == false)
1229   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Invalid package ID 0x%ls", *LexToString(PackageId))
1230   Возвращает -1
1233 Объявляет — const FPackageGraph::FNode Node = Graph.GetNode(PackageId);
1234 Если (Node.IsValid() == false)
1236   Вызывает UE_LOGF(LogIoStoreOnDemand, Error, "Failed to find graph node for 0x%ls", *LexToString(PackageId))
1237   Возвращает -1
1240 Если (bTraverse)
1242   Операция — struct FContainerStats { uint64 PackageCount = 0; uint64 TotalSize = 0; }
1248   Операция — struct FVisitor final : public FPackageGraph::FVisitor { virtual bool Visit(const FPackageGraph& Graph, FPackageGraph::FNode Node, const FPackageGraph::FNodeData& Data) override { bool bAlreadyInSet = false; Visited.Add(Node, &bAlreadyInSet); check(!bAlreadyInSet); TraverseOrder.Add(Node); FContainerStats& Stats = ContainerStats.FindOrAdd(Data.ContainerNode); Stats.TotalSize += Data.Size; Stats.PackageCount++; TotalSize += Data.Size; return true; } TSet<FPackageGraph::FNode> Visited; TArray<FPackageGraph::FNode> TraverseOrder; TMap<FPackageGraph::FContainerNode, FContainerStats> ContainerStats; uint64 TotalSize = 0; }
1272   Объявляет — const bool bSkipSoftRefs = Context.Get<bool>(TEXT("-SkipSoftRefs"));
1273   Объявляет — const bool bIncoming = Context.Get<bool>(TEXT("-Incoming"));
1275   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Traversing %s graph node(s) %s for package ID 0x%ls", bIncoming ? "incoming" : "outgoing", bSkipSoftRefs ? "skipping soft references" : "including soft references", *LexToString(PackageId))
1279   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1280   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%4s %-20s %-40s %-20s %s", "#", "Container ID", "Container", "Package ID", "Filename")
1282   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "----------------------------------------------------------------------------------------------------")
1284   Объявляет — FVisitor Visitor;
1285   Вызывает Graph.Traverse(Node, bIncoming, bSkipSoftRefs, Visitor)
1287   Перебор — for (int32 Idx = 1; FPackageGraph::FNode Traversed : Visitor.TraverseOrder)
1289     Объявляет — const FPackageGraph::FNodeData& Data = Graph.GetNodeData(Traversed);
1290     Объявляет — const FPackageGraph::FContainerData& ContainerData = Graph.GetContainerData(Data.ContainerNode);
1292     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%3d: 0x%-18ls %-40ls %s%-18ls '%ls' (%.2fKiB)", Idx++, *LexToString(ContainerData.Id), *ContainerData.Name, "0x", *LexToString(Data.PackageId), *Data.Filename, float(Data.Size) / 1024.0f)
1296   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "----------------------------------------------------------------------------------------------------")
1297   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Traversed %d package(s) of total %.2f KiB in %d container(s) for package ID 0x%ls", Visitor.TraverseOrder.Num(), float(Visitor.TotalSize) / 1024.0f, Visitor.ContainerStats.Num(), *LexToString(PackageId))
1300   Перебор — for (const TPair<FPackageGraph::FContainerNode, FContainerStats>& Kv : Visitor.ContainerStats)
1302     Объявляет — const FPackageGraph::FContainerData& ContainerData = Graph.GetContainerData(Kv.Key);
1303     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "\t* %-40ls : %.2f KiB (%llu)", *ContainerData.Name, float(Kv.Value.TotalSize) / 1024.0f, Kv.Value.PackageCount)
1306 Иначе
1306   Если (bPrintDeps)
1308     Объявляет — const bool bIncoming = Context.Get<bool>(TEXT("-Incoming"));
1309     Объявляет — const FPackageGraph::FNodeData& NodeData = Graph.GetNodeData(Node);
1310     Объявляет — const FPackageGraph::FContainerData& ContainerData = Graph.GetContainerData(NodeData.ContainerNode);
1312     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1313     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Dependencies: 0x%ls", *LexToString(NodeData.PackageId))
1314     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "--------------------------------------------------------------------------------")
1315     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-16s: %ls", "Container", *ContainerData.Name)
1316     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-16s: '%ls'", "Filename", *LexToString(NodeData.Filename))
1317     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-16s: %.2fKiB", "Size", float(NodeData.Size) / 1024.0f)
1318     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1320     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Outgoing:")
1321     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "---------")
1322     Перебор — for (int32 Idx = 1; FPackageGraph::FEdge Edge : NodeData.Connections.Out)
1324       Объявляет — const FPackageGraph::FEdgeData& EdgeData = Graph.GetEdgeData(Edge);
1325       Объявляет — const FPackageGraph::FNodeData& ToData = Graph.GetNodeData(EdgeData.To);
1326       Объявляет — const FPackageGraph::FContainerData ToContainerData = Graph.GetContainerData(ToData.ContainerNode);
1327       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%d: %-40ls %s%-18ls '%ls' (%.2f KiB)", Idx++, *ToContainerData.Name, "0x", *LexToString(ToData.PackageId), *ToData.Filename, float(ToData.Size) / 1024.0f)
1329       Вызывает ensure(EdgeData.From == Node)
1332     Если (bIncoming)
1334       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1335       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Incoming:")
1336       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "---------")
1337       Перебор — for (int32 Idx = 1; FPackageGraph::FEdge Edge : NodeData.Connections.In)
1339         Объявляет — const FPackageGraph::FEdgeData& EdgeData = Graph.GetEdgeData(Edge);
1340         Объявляет — const FPackageGraph::FNodeData& FromData = Graph.GetNodeData(EdgeData.From);
1341         Объявляет — const FPackageGraph::FContainerData FromContainerData = Graph.GetContainerData(FromData.ContainerNode);
1342         Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%d: %-40ls %s%-18ls '%ls' (%.2f KiB)", Idx++, *FromContainerData.Name, "0x", *LexToString(FromData.PackageId), *FromData.Filename, float(FromData.Size) / 1024.0f)
1344         Вызывает ensure(EdgeData.To == Node)
1349 Возвращает 0
```

<a id="sym-949722"></a>

## UE::IoStore::Tool::QueryGraphCommandEntry::__anone7b12dcc0202

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 1149 · function

```
UE::IoStore::Tool::QueryGraphCommandEntry::__anone7b12dcc0202(const FString& Str)
```

Лямбда AST · строки 1149–1158

```
1148 Захват лямбды — [&ShaderMapHashes]
1150 Если (Str.Len() == FShaderHash::GetStringLen())
1152   Вызывает LexFromString(ShaderMapHashes.AddDefaulted_GetRef(), *Str)
1154 Иначе
1156   Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Skipping invalid shader hash '%ls' (expected %d hex chars)", *Str, FShaderHash::GetStringLen())
```

<a id="sym-949723"></a>

## UE::IoStore::Tool::QueryGraphCommandEntry::FVisitor::Visit

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.cpp, строка 1251 · function

```
bool UE::IoStore::Tool::QueryGraphCommandEntry::FVisitor::Visit(const FPackageGraph & Graph,FPackageGraph::FNode Node,const FPackageGraph::FNodeData & Data)
```

AST · строки 1251–1264

```
1253 Объявляет — bool bAlreadyInSet = false;
1254 Вызывает Visited.Add(Node, &bAlreadyInSet)
1255 Вызывает check(!bAlreadyInSet)
1256 Вызывает TraverseOrder.Add(Node)
1258 Объявляет — FContainerStats& Stats = ContainerStats.FindOrAdd(Data.ContainerNode);
1259 Обновляет Stats.TotalSize операцией += с Data.Size
1260 Операция — Stats.PackageCount++
1261 Обновляет TotalSize операцией += с Data.Size
1263 Возвращает true
```

<a id="sym-949724"></a>

## UE::IoStore::Tool::FPackageGraph::FIndex::IsValid

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 25 · function

```
bool UE::IoStore::Tool::FPackageGraph::FIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 25–25

```
25 Возвращает Index != INDEX_NONE
```

<a id="sym-949725"></a>

## UE::IoStore::Tool::FPackageGraph::GetTypeHash

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 26 · function

```
uint32 UE::IoStore::Tool::FPackageGraph::GetTypeHash(FIndex Node)
```

Возвращает результат GetTypeHash с аргументами Node.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает GetTypeHash(Node.Index)
```

<a id="sym-949726"></a>

## UE::IoStore::Tool::FPackageGraph::FIndex::operator bool

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 27 · function

```
UE::IoStore::Tool::FPackageGraph::FIndex::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–27

```
27 Возвращает IsValid()
```

<a id="sym-949727"></a>

## UE::IoStore::Tool::FPackageGraph::FIndex::operator ==

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 28 · function

```
bool UE::IoStore::Tool::FPackageGraph::FIndex::operator ==(FIndex Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 28–28

```
28 Возвращает Index == Other.Index
```

<a id="sym-949728"></a>

## UE::IoStore::Tool::FPackageGraph::GetTypeHash

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 79 · function

```
uint32 UE::IoStore::Tool::FPackageGraph::GetTypeHash(const FRedirect & Redirect)
```

Возвращает результат GetTypeHash с аргументами Redirect.From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает GetTypeHash(Redirect.From)
```

<a id="sym-949729"></a>

## UE::IoStore::Tool::FPackageGraph::FRedirect::operator ==

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 80 · function

```
bool UE::IoStore::Tool::FPackageGraph::FRedirect::operator ==(const FRedirect & Other) const
```

Результат определяет оператор == для левого операнда From и правого операнда Other.From.

AST · строки 80–80

```
80 Возвращает From == Other.From
```

<a id="sym-949730"></a>

## UE::IoStore::Tool::FPackageGraph::FRedirect::operator <

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 81 · function

```
bool UE::IoStore::Tool::FPackageGraph::FRedirect::operator <(const FRedirect & Other) const
```

Результат определяет оператор < для левого операнда From и правого операнда Other.From.

AST · строки 81–81

```
81 Возвращает From < Other.From
```

<a id="sym-949731"></a>

## UE::IoStore::Tool::FPackageGraph::FVisitor::Visit

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 89 · prototype

```
bool UE::IoStore::Tool::FPackageGraph::FVisitor::Visit(const FPackageGraph & Graph,FNode Node,const FNodeData & Data)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-949732"></a>

## UE::IoStore::Tool::FPackageGraph::Reserve

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 92 · prototype

```
void UE::IoStore::Tool::FPackageGraph::Reserve(int32 ContainerCount,int32 PackageCount)
```

[Разбор связанной реализации](symbols-0950.md#sym-949691)

<a id="sym-949733"></a>

## UE::IoStore::Tool::FPackageGraph::AddContainerNode

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 93 · prototype

```
FContainerNode UE::IoStore::Tool::FPackageGraph::AddContainerNode(FString && Name,const FIoContainerId & Id)
```

[Разбор связанной реализации](symbols-0950.md#sym-949692)

<a id="sym-949734"></a>

## UE::IoStore::Tool::FPackageGraph::GetContainerData

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 94 · function

```
const FContainerData & UE::IoStore::Tool::FPackageGraph::GetContainerData(FContainerNode Node) const
```

Возвращает результат индексирования ContainerNodeData значением Node.Index. Проверка допустимости индекса внутри оператора [] зависит от типа ContainerNodeData.

Границы Ctags · строки 94–94

```
94 Возвращает ContainerNodeData[Node.Index]
```

<a id="sym-949735"></a>

## UE::IoStore::Tool::FPackageGraph::AddNode

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 95 · prototype

```
FNode UE::IoStore::Tool::FPackageGraph::AddNode(FContainerNode ContainerNode,const FPackageId & PackageId,const FString * Filename,uint64 ChunkSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-949736"></a>

## UE::IoStore::Tool::FPackageGraph::GetNode

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 96 · function

```
FNode UE::IoStore::Tool::FPackageGraph::GetNode(const FPackageId & PackageId) const
```

Возвращает результат PackageIdToNode.FindRef с аргументами PackageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает PackageIdToNode.FindRef(PackageId)
```

<a id="sym-949737"></a>

## UE::IoStore::Tool::FPackageGraph::GetNodeData

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 97 · function

```
const FNodeData & UE::IoStore::Tool::FPackageGraph::GetNodeData(FNode Node) const
```

Возвращает результат индексирования NodeData значением Node.Index. Проверка допустимости индекса внутри оператора [] зависит от типа NodeData.

Границы Ctags · строки 97–97

```
97 Возвращает NodeData[Node.Index]
```

<a id="sym-949738"></a>

## UE::IoStore::Tool::FPackageGraph::GetNodeCount

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 98 · function

```
int32 UE::IoStore::Tool::FPackageGraph::GetNodeCount() const
```

Возвращает результат NodeData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает NodeData.Num()
```

<a id="sym-949739"></a>

## UE::IoStore::Tool::FPackageGraph::AddEdge

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 99 · prototype

```
void UE::IoStore::Tool::FPackageGraph::AddEdge(FNode From,FNode To,bool bSoft)
```

[Разбор связанной реализации](symbols-0950.md#sym-949694)

<a id="sym-949740"></a>

## UE::IoStore::Tool::FPackageGraph::GetEdgeData

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 100 · function

```
const FEdgeData & UE::IoStore::Tool::FPackageGraph::GetEdgeData(FEdge Edge) const
```

Возвращает результат индексирования EdgeData значением Edge.Index. Проверка допустимости индекса внутри оператора [] зависит от типа EdgeData.

Границы Ctags · строки 100–100

```
100 Возвращает EdgeData[Edge.Index]
```

<a id="sym-949741"></a>

## UE::IoStore::Tool::FPackageGraph::GetEdgeCount

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 101 · function

```
int32 UE::IoStore::Tool::FPackageGraph::GetEdgeCount() const
```

Возвращает результат EdgeData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает EdgeData.Num()
```

<a id="sym-949742"></a>

## UE::IoStore::Tool::FPackageGraph::AddMissingEdge

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 102 · prototype

```
void UE::IoStore::Tool::FPackageGraph::AddMissingEdge(FNode From,const FPackageId To,bool bSoft)
```

[Разбор связанной реализации](symbols-0950.md#sym-949695)

<a id="sym-949743"></a>

## UE::IoStore::Tool::FPackageGraph::AddRedirect

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 103 · prototype

```
void UE::IoStore::Tool::FPackageGraph::AddRedirect(const FPackageId & From,const FPackageId & To)
```

[Разбор связанной реализации](symbols-0950.md#sym-949696)

<a id="sym-949744"></a>

## UE::IoStore::Tool::FPackageGraph::AddShaderMapHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 104 · prototype

```
void UE::IoStore::Tool::FPackageGraph::AddShaderMapHashes(FNode Node,TConstArrayView<FShaderHash> Hashes)
```

[Разбор связанной реализации](symbols-0950.md#sym-949697)

<a id="sym-949745"></a>

## UE::IoStore::Tool::FPackageGraph::GetShaderMapHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 105 · prototype

```
TConstArrayView<FShaderHash> UE::IoStore::Tool::FPackageGraph::GetShaderMapHashes(const FNodeData & Data)
```

[Разбор связанной реализации](symbols-0950.md#sym-949698)

<a id="sym-949746"></a>

## UE::IoStore::Tool::FPackageGraph::GetNodesForShaderMapHash

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 106 · prototype

```
void UE::IoStore::Tool::FPackageGraph::GetNodesForShaderMapHash(const FShaderHash & Hash,TArray<FNode> & Out)
```

[Разбор связанной реализации](symbols-0950.md#sym-949699)

<a id="sym-949747"></a>

## UE::IoStore::Tool::FPackageGraph::Traverse

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 108 · prototype

```
void UE::IoStore::Tool::FPackageGraph::Traverse(FNode Node,bool bIncoming,bool bSkipSoftRefs,FVisitor & Visitor)
```

[Разбор связанной реализации](symbols-0950.md#sym-949700)

<a id="sym-949748"></a>

## UE::IoStore::Tool::FPackageGraph::Build

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 113 · prototype

```
void UE::IoStore::Tool::FPackageGraph::Build(TConstArrayView<FString> ContainerFilenames,const FKeyChain & KeyChain,bool bSkipSoftRefs,bool bShaderMaps,bool bIncludeOnDemand,FPackageGraph & Graph)
```

[Разбор связанной реализации](symbols-0950.md#sym-949701)

<a id="sym-949749"></a>

## UE::IoStore::Tool::FPackageGraph::Save

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 120 · prototype

```
FIoStatus UE::IoStore::Tool::FPackageGraph::Save(const FPackageGraph & Graph,const FString & Filename)
```

[Разбор связанной реализации](symbols-0950.md#sym-949703)

<a id="sym-949750"></a>

## UE::IoStore::Tool::LoadFromCompactBinary

Source/Developer/IoStore/OnDemandUtilities/Private/Graph.h, строка 136 · prototype

```
FIoStatus UE::IoStore::Tool::LoadFromCompactBinary(const FString & Filename,FPackageGraph & OutGraph)
```

[Разбор связанной реализации](symbols-0950.md#sym-949718)

<a id="sym-949751"></a>

## UE::IoStore::Tool::ENUM_CLASS_FLAGS

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 71 · prototype

```
UE::IoStore::Tool::ENUM_CLASS_FLAGS(EOnDemandTocJsonOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-949752"></a>

## UE::IoStore::Tool::LexFromContext

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 73 · function

```
EOnDemandTocJsonOptions UE::IoStore::Tool::LexFromContext(const FContext & Context)
```

AST · строки 73–103

```
75 Если (Context.Get<bool>(TEXT("-AllFilters"), false))
77   Возвращает EOnDemandTocJsonOptions::All
80 Объявляет — EOnDemandTocJsonOptions JsonOptions = EOnDemandTocJsonOptions::Header;
82 Если (Context.Get<bool>(TEXT("-TocEntries"), false))
84   Обновляет JsonOptions операцией |= с EOnDemandTocJsonOptions::TocEntries
87 Если (Context.Get<bool>(TEXT("-BlockSizes"), false))
89   Обновляет JsonOptions операцией |= с EOnDemandTocJsonOptions::BlockSizes
92 Если (Context.Get<bool>(TEXT("-BlockSizes"), false))
94   Обновляет JsonOptions операцией |= с EOnDemandTocJsonOptions::BlockHashes
97 Если (Context.Get<bool>(TEXT("-ContainerHeader"), false))
99   Обновляет JsonOptions операцией |= с EOnDemandTocJsonOptions::ContainerHeader
102 Возвращает JsonOptions
```

<a id="sym-949753"></a>

## UE::IoStore::Tool::FListTocsParams::Validate

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 127 · prototype

```
FIoStatus UE::IoStore::Tool::FListTocsParams::Validate() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949754)

<a id="sym-949754"></a>

## UE::IoStore::Tool::FListTocsParams::Validate

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 130 · function

```
FIoStatus UE::IoStore::Tool::FListTocsParams::Validate() const
```

AST · строки 130–164

```
132 Если (!TocUrl.IsEmpty())
134   Возвращает FIoStatus::Ok
136 Если (!TocPath.IsEmpty())
138   Возвращает FIoStatus::Ok
140 Если (Bucket.IsEmpty())
142   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid bucket name"))
144 Если (!AccessKey.IsEmpty() && SecretKey.IsEmpty())
146   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid secret key"))
148 Иначе
148   Если (AccessKey.IsEmpty() && !SecretKey.IsEmpty())
150     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid access key"))
153 Если (!CredentialsFile.IsEmpty() && CredentialsFileKeyName.IsEmpty())
155   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid credential file key name"))
158 Если (TocUrl.IsEmpty() && ServiceUrl.IsEmpty() && Region.IsEmpty())
160   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Service URL or AWS region needs to be specified"))
163 Возвращает FIoStatus::Ok
```

<a id="sym-949755"></a>

## UE::IoStore::Tool::BuildListTocsParams

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 167 · function

```
FListTocsParams UE::IoStore::Tool::BuildListTocsParams(const FContext & Context)
```

AST · строки 167–230

```
169 Объявляет — FListTocsParams Ret;
171 Если (auto Value = Context.Get<FStringView>(TEXT("-BucketPath")); !Value.IsEmpty())
173   Объявляет — int32 Idx = INDEX_NONE;
174   Если (Value.FindChar(TCHAR('/'), Idx))
176     Записывает в Ret.Bucket значение Value.Left(Idx)
177     Объявляет — FStringView BucketPrefix = Value.RightChop(Idx + 1);
178     Если (BucketPrefix.EndsWith(TEXT("/")))
180       Вызывает BucketPrefix.LeftChopInline(1)
182     Записывает в Ret.BucketPrefix значение BucketPrefix
184   Иначе
186     Записывает в Ret.Bucket значение Value
190 Записывает в Ret.OutFile значение Context.Get<FStringView>(TEXT("-Json"), Ret.OutFile)
191 Записывает в Ret.Bucket значение Context.Get<FStringView>(TEXT("-Bucket"), Ret.Bucket)
192 Записывает в Ret.BucketPrefix значение Context.Get<FStringView>(TEXT("-BucketPrefix"), Ret.BucketPrefix)
193 Записывает в Ret.ServiceUrl значение Context.Get<FStringView>(TEXT("-ServiceUrl"), Ret.ServiceUrl)
194 Записывает в Ret.Region значение Context.Get<FStringView>(TEXT("-Region"), Ret.Region)
195 Записывает в Ret.AccessKey значение Context.Get<FStringView>(TEXT("-AccessKey"), Ret.AccessKey)
196 Записывает в Ret.SecretKey значение Context.Get<FStringView>(TEXT("-SecretKey"), Ret.SecretKey)
197 Записывает в Ret.SessionToken значение Context.Get<FStringView>(TEXT("-SessionToken"), Ret.SessionToken)
198 Записывает в Ret.CredentialsFile значение Context.Get<FStringView>(TEXT("-CredentialsFile"), Ret.CredentialsFile)
199 Записывает в Ret.CredentialsFileKeyName значение Context.Get<FStringView>(TEXT("-CredentialsFileKeyName"), Ret.CredentialsFileKeyName)
200 Записывает в Ret.TocUrl значение Context.Get<FStringView>(TEXT("-TocUrl"), Ret.TocUrl)
201 Записывает в Ret.TocPath значение Context.Get<FStringView>(TEXT("-TocPath"), Ret.TocPath)
202 Записывает в Ret.TocKey значение Context.Get<FStringView>(TEXT("-TocKey"), Ret.TocKey)
203 Записывает в Ret.BuildVersion значение Context.Get<FStringView>(TEXT("-BuildVersion"), Ret.BuildVersion)
204 Записывает в Ret.TargetPlatform значение Context.Get<FStringView>(TEXT("-TargetPlatform"), Ret.TargetPlatform)
205 Записывает в Ret.ChunkKeys значение Context.Get<FStringView>(TEXT("-ChunkKeys"), Ret.ChunkKeys)
207 Записывает в Ret.JsonOptions значение LexFromContext(Context)
209 Если (!Ret.TocUrl.IsEmpty())
211   Объявляет — FStringView View = Ret.TocUrl;
212   Если (View.StartsWith(TEXTVIEW("http://")) && View.EndsWith(TEXTVIEW(".iochunktoc")))
214     Объявляет — int32 Delim = INDEX_NONE;
215     Если (View.RightChop(7).FindChar(TEXT('/'), Delim))
217       Записывает в Ret.ServiceUrl значение FString(View.Left(7 + Delim))
218       Записывает в Ret.TocKey значение View.RightChop(Ret.ServiceUrl.Len() + 1)
223 Если (FIoStatus Validation = Ret.Validate(); !Validation.IsOk())
225   Объявляет — FString Reason = Validation.ToString();
226   Вызывает Context.Abort(*Reason)
229 Возвращает Ret
```

<a id="sym-949756"></a>

## UE::IoStore::Tool::GetChunkObjectKeys

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 233 · function

```
void UE::IoStore::Tool::GetChunkObjectKeys(const FOnDemandToc & Toc,FString Prefix,TArray<FString> & OutKeys)
```

AST · строки 233–251

```
235 Если (Prefix.EndsWith(TEXT("/")))
237   Записывает в Prefix значение Prefix.Left(Prefix.Len() - 1)
240 Объявляет — TStringBuilder<256> Sb;
241 Перебор — for (const FOnDemandTocContainerEntry& Container : Toc.Containers)
243   Перебор — for (const FOnDemandTocEntry& Entry : Container.Entries)
245     Вызывает Sb.Reset()
246     Объявляет — const FString Hash = LexToString(Entry.Hash);
247     Операция — Sb << Prefix << TEXT("/") << Toc.Header.ChunksDirectory << TEXT("/") << Hash.Left(2) << TEXT("/") << Hash << TEXT(".iochunk")
248     Вызывает OutKeys.Add(FString(Sb.ToString()).ToLower())
```

<a id="sym-949757"></a>

## UE::IoStore::Tool::ToJson

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 255 · function

```
void UE::IoStore::Tool::ToJson(FJsonWriter JsonWriter,const FOnDemandToc & Toc,EOnDemandTocJsonOptions Options)
```

AST · строки 255–355

```
257 Вызывает JsonWriter->WriteObjectStart(TEXT("Header"))
259 Вызывает JsonWriter->WriteValue(TEXT("Magic"), Toc.Header.Magic)
260 Вызывает JsonWriter->WriteValue(TEXT("Version"), uint64(Toc.Header.Version))
261 Вызывает JsonWriter->WriteValue(TEXT("BlockSize"), uint64(Toc.Header.BlockSize))
262 Вызывает JsonWriter->WriteValue(TEXT("CompressionFormat"), Toc.Header.CompressionFormat)
263 Вызывает JsonWriter->WriteValue(TEXT("ChunksDirectory"), Toc.Header.ChunksDirectory)
264 Вызывает JsonWriter->WriteValue(TEXT("HostGroupName"), Toc.Header.HostGroupName)
266 Вызывает JsonWriter->WriteObjectEnd()
267 Вызывает JsonWriter->WriteObjectStart(TEXT("Meta"))
269 Объявляет — const FDateTime Dt = FDateTime::FromUnixTimestamp(Toc.Meta.EpochTimestamp);
270 Операция — JsonWriter->WriteValue(TEXT("DateTime"), Dt.ToString()), JsonWriter->WriteValue(TEXT("BuildVersion"), Toc.Meta.BuildVersion)
272 Вызывает JsonWriter->WriteValue(TEXT("TargetPlatform"), Toc.Meta.TargetPlatform)
274 Вызывает JsonWriter->WriteObjectEnd()
275 Вызывает JsonWriter->WriteArrayStart(TEXT("Containers"))
277 Перебор — for (const FOnDemandTocContainerEntry& Container : Toc.Containers)
279   Вызывает JsonWriter->WriteObjectStart()
280   Вызывает JsonWriter->WriteValue(TEXT("Name"), Container.ContainerName)
281   Вызывает JsonWriter->WriteValue(TEXT("EncryptionKeyGuid"), Container.EncryptionKeyGuid)
282   Вызывает JsonWriter->WriteValue(TEXT("UTocHash"), LexToString(Container.UTocHash))
284   Если (EnumHasAnyFlags(Options, EOnDemandTocJsonOptions::ContainerHeader))
286     Вызывает JsonWriter->WriteObjectStart(TEXT("Header"))
288     Объявляет — FIoContainerHeader ContainerHeader;
289     Объявляет — FMemoryReaderView Ar(Container.Header);
290     Операция — Ar << ContainerHeader
292     Вызывает JsonWriter->WriteValue(TEXT("ContainerId"), LexToString(ContainerHeader.ContainerId))
294     Вызывает JsonWriter->WriteArrayStart("PackageIds")
295     Перебор — for (const FPackageId& PackageId : ContainerHeader.PackageIds)
297       Вызывает JsonWriter->WriteValue(LexToString(PackageId))
299     Вызывает JsonWriter->WriteArrayEnd()
301     Вызывает JsonWriter->WriteArrayStart("OptionalSegmentPackageIds")
302     Перебор — for (const FPackageId& PackageId : ContainerHeader.OptionalSegmentPackageIds)
304       Вызывает JsonWriter->WriteValue(LexToString(PackageId))
306     Вызывает JsonWriter->WriteArrayEnd()
308     Вызывает JsonWriter->WriteObjectEnd()
311   Если (EnumHasAnyFlags(Options, EOnDemandTocJsonOptions::TocEntries))
313     Вызывает JsonWriter->WriteArrayStart("Entries")
314     Перебор — for (const FOnDemandTocEntry& Entry : Container.Entries)
316       Вызывает JsonWriter->WriteObjectStart()
317       Вызывает JsonWriter->WriteValue(TEXT("Hash"), LexToString(Entry.Hash))
318       Вызывает JsonWriter->WriteValue(TEXT("ChunkId"), LexToString(Entry.ChunkId))
319       Вызывает JsonWriter->WriteValue(TEXT("RawSize"), Entry.RawSize)
320       Вызывает JsonWriter->WriteValue(TEXT("EncodedSize"), Entry.EncodedSize)
321       Вызывает JsonWriter->WriteValue(TEXT("BlockOffset"), int32(Entry.BlockOffset))
322       Вызывает JsonWriter->WriteValue(TEXT("BlockCount"), int32(Entry.BlockCount))
323       Вызывает JsonWriter->WriteObjectEnd()
325     Вызывает JsonWriter->WriteArrayEnd()
328   Если (EnumHasAnyFlags(Options, EOnDemandTocJsonOptions::BlockSizes))
330     Вызывает JsonWriter->WriteArrayStart("Blocks")
332     Перебор — for (uint32 BlockSize : Container.BlockSizes)
334       Вызывает JsonWriter->WriteValue(int32(BlockSize))
337     Вызывает JsonWriter->WriteArrayEnd()
340   Если (EnumHasAnyFlags(Options, EOnDemandTocJsonOptions::BlockHashes))
342     Вызывает JsonWriter->WriteArrayStart("BlockHashes")
344     Перебор — for (const FIoBlockHash& BlockHash : Container.BlockHashes)
346       Вызывает JsonWriter->WriteValue(int32(BlockHash))
349     Вызывает JsonWriter->WriteArrayEnd()
351   Вызывает JsonWriter->WriteObjectEnd()
354 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-949758"></a>

## UE::IoStore::Tool::ListTocs

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 358 · function

```
FIoStatus UE::IoStore::Tool::ListTocs(const FListTocsParams & Params)
```

AST · строки 358–716

```
360 Операция — struct FChunkStats { TSet<FIoHash> Chunks; uint64 TotalChunkSize = 0; void Add(const FIoHash& Hash, uint64 ChunkSize) { bool bExist = false; Chunks.Add(Hash, &bExist); if (!bExist) { TotalChunkSize += ChunkSize; } } }
375 Объявляет — TMap<FString, FChunkStats> Stats;
377 Операция — struct FTocDescription { FOnDemandToc Toc; FDateTime DateTime; FString Key; uint64 Size = 0; uint64 ChunkCount = 0; uint64 TotalChunkSize = 0; }
387 Объявляет — const bool bFilteredQuery = !Params.TocKey.IsEmpty() || !Params.BuildVersion.IsEmpty() || !Params.TargetPlatform.IsEmpty();
389 Объявляет — FS3ClientConfig Config;
390 Записывает в Config.ServiceUrl значение Params.ServiceUrl
391 Записывает в Config.Region значение Params.Region
393 Объявляет — FS3ClientCredentials Credentials;
394 Если (Params.CredentialsFile.IsEmpty() == false)
396   Вызывает UE_LOGF(LogIas, Display, "Loading credentials file '%ls'", *Params.CredentialsFile)
397   Объявляет — FS3CredentialsProfileStore CredentialsStore = FS3CredentialsProfileStore::FromFile(Params.CredentialsFile);
398   Если (CredentialsStore.TryGetCredentials(Params.CredentialsFileKeyName, Credentials) == false)
400     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Failed to find valid credentials in credentials file"))
402   Иначе
404     Вызывает UE_LOGF(LogIas, Display, "Found credentials for '%ls'", *Params.CredentialsFileKeyName)
407 Иначе
409   Записывает в Credentials значение FS3ClientCredentials(Params.AccessKey, Params.SecretKey, Params.SessionToken)
412 Объявляет — FS3Client Client(Config, Credentials);
413 Объявляет — FMutex TocMutex;
414 Объявляет — TArray<FTocDescription> Tocs;
416 Если (!Params.TocPath.IsEmpty())
418   Вызывает UE_LOGF(LogIas, Display, "Loading TOC from file '%ls'", *Params.TocPath)
420   Объявляет — const int64 FileSize = IFileManager::Get().FileSize(*Params.TocPath);
421   Если (FileSize <= 0)
423     Возвращает FIoStatus(EIoErrorCode::NotFound)
426   Объявляет — TIoStatusOr<FOnDemandToc> TocStatus = FOnDemandToc::LoadFromFile(Params.TocPath, false);
427   Если (!TocStatus.IsOk())
429     Возвращает TocStatus.Status()
432   Объявляет — FOnDemandToc Toc = TocStatus.ConsumeValueOrDie();
433   Если (Toc.Header.Magic == FOnDemandTocHeader::ExpectedMagic)
435     Объявляет — FDateTime DateTime = FDateTime::FromUnixTimestamp(Toc.Meta.EpochTimestamp);
436     Вызывает Tocs.Add(FTocDescription { .Toc = MoveTemp(Toc), .DateTime = DateTime, .Size = static_cast<uint64>(FileSize) })
443   Иначе
445     Возвращает FIoStatus(EIoErrorCode::FileOpenFailed, TEXT("Header mismatch"))
448 Иначе
448   Если (Params.TocUrl.IsEmpty())
450     Объявляет — FStringView PrefixView = Params.BucketPrefix;
451     Если (PrefixView.StartsWith(TEXT("/")))
453       Вызывает PrefixView.RightChopInline(1)
456     Объявляет — TStringBuilder<256> Path;
457     Если (!PrefixView.IsEmpty())
459       Операция — Path << PrefixView << TEXT("/")
462     Вызывает UE_LOGF(LogIas, Display, "Fetching TOC's from '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Params.Bucket, Path.ToString())
463     Объявляет — FS3ListObjectResponse Response = Client.ListObjects(FS3ListObjectsRequest { Params.Bucket, Path.ToString(), TEXT('/') });
470     Если (Response.Objects.IsEmpty())
472       Вызывает UE_LOGF(LogIas, Display, "Not TOC's found at '%ls/%ls/%ls' (%ls)", *Client.GetConfig().ServiceUrl, *Params.Bucket, Path.ToString(), *Response.GetErrorStatus())
473       Возвращает FIoStatus(EIoErrorCode::NotFound)
476     Вызывает ParallelFor(Response.Objects.Num(), [&Params, &Client, &Response, &Tocs, &TocMutex](int32 Index) { const FS3Object& Obj = Response.Objects[Index]; if (Obj.Key.EndsWith(TEXT("iochunktoc")) == false) { return; } if (!Params.TocKey.IsEmpty() && !Params.TocKey.Equals(FPaths::GetBaseFilename(Obj.Key), ESearchCase::IgnoreCase)) { return; } UE_LOGF(LogIas, Display, "Fetching TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Params.Bucket, *Obj.Key); FS3GetObjectResponse TocResponse = Client.GetObject(FS3GetObjectRequest { Params.Bucket, Obj.Key }); if (TocResponse.IsOk() == false) { UE_LOGF(LogIas, Warning, "Failed to fetch TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Params.Bucket, *Obj.Key); return; } FOnDemandToc Toc; FMemoryReaderView Ar(TocResponse.GetBody().GetView()); Ar << Toc; if (Ar.IsError() || Toc.Header.Magic != FOnDemandTocHeader::ExpectedMagic) { UE_LOGF(LogIas, Warning, "Failed to serialize TOC '%ls/%ls/%ls'. Header version/magic mimsatch", *Client.GetConfig().ServiceUrl, *Params.Bucket, *Obj.Key); return; } if (!Params.BuildVersion.IsEmpty() && !Params.BuildVersion.Equals(Toc.Meta.BuildVersion, ESearchCase::IgnoreCase)) { return; } if (!Params.TargetPlatform.IsEmpty() && !Params.TargetPlatform.Equals(Toc.Meta.TargetPlatform, ESearchCase::IgnoreCase)) { return; } FDateTime DateTime = FDateTime::FromUnixTimestamp(Toc.Meta.EpochTimestamp); FTocDescription Desc = FTocDescription { .Toc = MoveTemp(Toc), .DateTime = DateTime, .Key = Obj.Key, .Size = Obj.Size }; { TUniqueLock Lock(TocMutex); Tocs.Add(MoveTemp(Desc)); } })
537   Иначе
539     Вызывает UE_LOGF(LogIas, Display, "Fetching TOC '%ls/%ls'", *Client.GetConfig().ServiceUrl, *Params.TocKey)
540     Объявляет — FS3GetObjectResponse TocResponse = Client.GetObject(FS3GetObjectRequest { .Key = Params.TocKey });
545     Если (TocResponse.IsOk())
547       Объявляет — FOnDemandToc Toc;
548       Объявляет — FMemoryReaderView Ar(TocResponse.GetBody().GetView());
549       Операция — Ar << Toc
551       Если (Toc.Header.Magic == FOnDemandTocHeader::ExpectedMagic)
553         Объявляет — FDateTime DateTime = FDateTime::FromUnixTimestamp(Toc.Meta.EpochTimestamp);
554         Вызывает Tocs.Add(FTocDescription { .Toc = MoveTemp(Toc), .DateTime = DateTime, .Key = Params.TocKey, .Size = TocResponse.GetBody().GetSize() })
562       Иначе
564         Вызывает UE_LOGF(LogIas, Warning, "Failed to serialize TOC '%ls/%ls'. Header magic mimsatch", *Client.GetConfig().ServiceUrl, *Params.TocKey)
569 Если (Tocs.IsEmpty())
571   Возвращает FIoStatus(EIoErrorCode::NotFound)
574 Перебор — for (FTocDescription& Desc : Tocs)
576   Объявляет — FChunkStats& BuildStats = Stats.FindOrAdd(Desc.Toc.Meta.BuildVersion);
577   Объявляет — FChunkStats& BucketStats = Stats.FindOrAdd(Params.Bucket);
578   Перебор — for (const FOnDemandTocContainerEntry& Container : Desc.Toc.Containers)
580     Перебор — for (const FOnDemandTocEntry& Entry : Container.Entries)
582       Операция — Desc.ChunkCount++
583       Обновляет Desc.TotalChunkSize операцией += с Entry.EncodedSize
584       Вызывает BucketStats.Add(Entry.Hash, Entry.EncodedSize)
585       Вызывает BuildStats.Add(Entry.Hash, Entry.EncodedSize)
590 Вызывает Tocs.Sort([](const auto& LHS, const auto& RHS) { return LHS.DateTime > RHS.DateTime; })
592 Если (Params.OutFile.IsEmpty())
594   Объявляет — int32 Counter = 1;
595   Объявляет — TStringBuilder<256> Url;
597   Перебор — for (const FTocDescription& Desc : Tocs)
599     Вызывает Url.Reset()
600     Операция — Url << Client.GetConfig().ServiceUrl << TEXT("/") << Params.Bucket << TEXT("/") << Desc.Key
602     Вызывает UE_LOGF(LogIas, Display, "")
603     Вызывает UE_LOGF(LogIas, Display, "%d) %ls", Counter++, *Desc.Key)
604     Вызывает UE_LOGF(LogIas, Display, "%-20ls: %ls",TEXT("Date"), *Desc.DateTime.ToString())
605     Вызывает UE_LOGF(LogIas, Display, "%-20ls: %ls", TEXT("BuildVersion"), *Desc.Toc.Meta.BuildVersion)
606     Вызывает UE_LOGF(LogIas, Display, "%-20ls: %ls", TEXT("TargetPlatform"), *Desc.Toc.Meta.TargetPlatform)
607     Вызывает UE_LOGF(LogIas, Display, "%-20ls: %.2lf KiB", TEXT("TocSize"), double(Desc.Size) / 1024.0)
608     Вызывает UE_LOGF(LogIas, Display, "%-20ls: %llu", TEXT("ChunkCount"), Desc.ChunkCount)
609     Вызывает UE_LOGF(LogIas, Display, "%-20ls: %.2lf MiB", TEXT("TotalChunkSize"), double(Desc.TotalChunkSize) / 1024.0 / 1024.0)
610     Если (Params.TocPath.IsEmpty())
612       Вызывает UE_LOGF(LogIas, Display, "%-20ls: %ls", TEXT("Url"), Url.ToString())
614     Иначе
616       Вызывает UE_LOGF(LogIas, Display, "%-20ls: %ls", TEXT("FilePath"), *Params.TocPath)
619   Вызывает UE_LOGF(LogIas, Display, "")
621   Если (bFilteredQuery == false)
623     Объявляет — TArray<FString> Keys;
624     Вызывает Stats.GetKeys(Keys)
625     Вызывает Keys.Sort()
627     Вызывает UE_LOGF(LogIas, Display, "%-80ls %15ls %15ls", TEXT("BuildVersion"), TEXT("Chunk(s)"), TEXT("MiB"))
628     Вызывает UE_LOGF(LogIas, Display, "-------------------------------------------------------------------------------------------------------------------")
629     Перебор — for (const FString& Key : Keys)
631       Если (Key != Params.Bucket)
633         Объявляет — const FChunkStats& ChunkStats = Stats.FindChecked(Key);
634         Вызывает UE_LOGF(LogIas, Display, "%-80ls %15d %15.2f", *Key, ChunkStats.Chunks.Num(), double(ChunkStats.TotalChunkSize) / 1024.0 / 1024.0)
637     Вызывает UE_LOGF(LogIas, Display, "-------------------------------------------------------------------------------------------------------------------")
638     Объявляет — FChunkStats& BucketStats = Stats.FindOrAdd(Params.Bucket);
639     Вызывает UE_LOGF(LogIas, Display, "%-80ls %15d %15.2f", *Params.Bucket, BucketStats.Chunks.Num(), double(BucketStats.TotalChunkSize) / 1024.0 / 1024.0)
640     Вызывает UE_LOGF(LogIas, Display, "")
643 Иначе
645   Объявляет — FString Json;
646   Объявляет — FJsonWriter JsonWriter = FJsonWriterFactory::Create(&Json);
647   Вызывает JsonWriter->WriteObjectStart()
648   Вызывает JsonWriter->WriteValue(TEXT("ServiceUrl"), Client.GetConfig().ServiceUrl)
649   Вызывает JsonWriter->WriteValue(TEXT("Bucket"), Params.Bucket)
650   Вызывает JsonWriter->WriteValue(TEXT("BucketPrefix"), Params.BucketPrefix)
652   Вызывает JsonWriter->WriteArrayStart(TEXT("Tocs"))
653   Перебор — for (const FTocDescription& Desc : Tocs)
655     Вызывает JsonWriter->WriteObjectStart()
656     Вызывает JsonWriter->WriteValue(TEXT("Key"), Desc.Key)
657     Вызывает JsonWriter->WriteValue(TEXT("ChunkCount"), Desc.ChunkCount)
658     Вызывает JsonWriter->WriteValue(TEXT("TotalChunkSize"), Desc.TotalChunkSize)
660     Вызывает ToJson(JsonWriter, Desc.Toc, Params.JsonOptions)
661     Вызывает JsonWriter->WriteObjectEnd()
663   Вызывает JsonWriter->WriteArrayEnd()
665   Вызывает JsonWriter->WriteObjectEnd()
666   Вызывает JsonWriter->Close()
668   Вызывает UE_LOGF(LogIas, Display, "Saving file '%ls'", *Params.OutFile)
669   Если (!FFileHelper::SaveStringToFile(Json, *Params.OutFile))
671     Возвращает FIoStatus(EIoErrorCode::WriteError, TEXTVIEW("Failed writing JSON file"))
675 Если (Params.ChunkKeys.IsEmpty() == false)
677   Объявляет — FString Json;
678   Объявляет — FJsonWriter JsonWriter = FJsonWriterFactory::Create(&Json);
680   Вызывает JsonWriter->WriteObjectStart()
681   Вызывает JsonWriter->WriteValue(TEXT("ServiceUrl"), Client.GetConfig().ServiceUrl)
682   Вызывает JsonWriter->WriteValue(TEXT("Bucket"), Params.Bucket)
683   Вызывает JsonWriter->WriteValue(TEXT("BucketPrefix"), Params.BucketPrefix)
685   Вызывает JsonWriter->WriteArrayStart(TEXT("Tocs"))
686   Перебор — for (const FTocDescription& Desc : Tocs)
688     Объявляет — TArray<FString> ObjKeys;
689     Вызывает GetChunkObjectKeys(Desc.Toc, Params.BucketPrefix, ObjKeys)
691     Вызывает JsonWriter->WriteObjectStart()
692     Вызывает JsonWriter->WriteValue(TEXT("Key"), Desc.Key)
693     Вызывает JsonWriter->WriteValue(TEXT("BuildVersion"), Desc.Toc.Meta.BuildVersion)
694     Вызывает JsonWriter->WriteValue(TEXT("TargetPlatform"), Desc.Toc.Meta.TargetPlatform)
695     Вызывает JsonWriter->WriteArrayStart(TEXT("ChunkKeys"))
696     Перебор — for (const FString& Key : ObjKeys)
698       Вызывает JsonWriter->WriteValue(Key)
700     Вызывает JsonWriter->WriteArrayEnd()
701     Вызывает JsonWriter->WriteObjectEnd()
703   Вызывает JsonWriter->WriteArrayEnd()
705   Вызывает JsonWriter->WriteObjectEnd()
706   Вызывает JsonWriter->Close()
708   Вызывает UE_LOGF(LogIas, Display, "Saving chunk key(s) '%ls'", *Params.ChunkKeys)
709   Если (!FFileHelper::SaveStringToFile(Json, *Params.ChunkKeys))
711     Возвращает FIoStatus(EIoErrorCode::WriteError, TEXTVIEW("Failed writing JSON file"))
715 Возвращает FIoStatus::Ok
```

<a id="sym-949759"></a>

## UE::IoStore::Tool::ListTocs::FChunkStats::Add

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 365 · function

```
void UE::IoStore::Tool::ListTocs::FChunkStats::Add(const FIoHash & Hash,uint64 ChunkSize)
```

AST · строки 365–373

```
367 Объявляет — bool bExist = false;
368 Вызывает Chunks.Add(Hash, &bExist)
369 Если (!bExist)
371   Обновляет TotalChunkSize операцией += с ChunkSize
```

<a id="sym-949760"></a>

## UE::IoStore::Tool::ListTocs::__anon24d4ee2f0102

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 477 · function

```
UE::IoStore::Tool::ListTocs::__anon24d4ee2f0102(int32 Index)
```

Лямбда AST · строки 477–535

```
476 Захват лямбды — [&Params, &Client, &Response, &Tocs, &TocMutex]
478 Объявляет — const FS3Object& Obj = Response.Objects[Index];
479 Если (Obj.Key.EndsWith(TEXT("iochunktoc")) == false)
481   Завершает вызов без значения
484 Если (!Params.TocKey.IsEmpty() && !Params.TocKey.Equals(FPaths::GetBaseFilename(Obj.Key), ESearchCase::IgnoreCase))
486   Завершает вызов без значения
489 Вызывает UE_LOGF(LogIas, Display, "Fetching TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Params.Bucket, *Obj.Key)
490 Объявляет — FS3GetObjectResponse TocResponse = Client.GetObject(FS3GetObjectRequest { Params.Bucket, Obj.Key });
496 Если (TocResponse.IsOk() == false)
498   Вызывает UE_LOGF(LogIas, Warning, "Failed to fetch TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Params.Bucket, *Obj.Key)
499   Завершает вызов без значения
502 Объявляет — FOnDemandToc Toc;
503 Объявляет — FMemoryReaderView Ar(TocResponse.GetBody().GetView());
504 Операция — Ar << Toc
506 Если (Ar.IsError() || Toc.Header.Magic != FOnDemandTocHeader::ExpectedMagic)
508   Вызывает UE_LOGF(LogIas, Warning, "Failed to serialize TOC '%ls/%ls/%ls'. Header version/magic mimsatch", *Client.GetConfig().ServiceUrl, *Params.Bucket, *Obj.Key)
509   Завершает вызов без значения
512 Если (!Params.BuildVersion.IsEmpty() && !Params.BuildVersion.Equals(Toc.Meta.BuildVersion, ESearchCase::IgnoreCase))
514   Завершает вызов без значения
517 Если (!Params.TargetPlatform.IsEmpty() && !Params.TargetPlatform.Equals(Toc.Meta.TargetPlatform, ESearchCase::IgnoreCase))
519   Завершает вызов без значения
522 Объявляет — FDateTime DateTime = FDateTime::FromUnixTimestamp(Toc.Meta.EpochTimestamp);
523 Объявляет — FTocDescription Desc = FTocDescription { .Toc = MoveTemp(Toc), .DateTime = DateTime, .Key = Obj.Key, .Size = Obj.Size };
532 Объявляет — TUniqueLock Lock(TocMutex);
533 Вызывает Tocs.Add(MoveTemp(Desc))
```

<a id="sym-949761"></a>

## UE::IoStore::Tool::ListTocs::__anon24d4ee2f0202

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 590 · function

```
UE::IoStore::Tool::ListTocs::__anon24d4ee2f0202(const auto& LHS, const auto& RHS)
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — []
590 Возвращает LHS.DateTime > RHS.DateTime
```

<a id="sym-949762"></a>

## UE::IoStore::Tool::ListTocsCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/ListTocs.cpp, строка 719 · function

```
int32 UE::IoStore::Tool::ListTocsCommandEntry(const Tool::FContext & Context)
```

AST · строки 719–731

```
721 Объявляет — FListTocsParams Params = BuildListTocsParams(Context);
723 Объявляет — FIoStatus Status = ListTocs(Params);
724 Если (!Status.IsOk())
726   Объявляет — FString Reason = Status.ToString();
727   Вызывает Context.Abort(*Reason)
730 Возвращает 0
```

<a id="sym-949763"></a>

## UE::IoStore::Tool::Main

Source/Developer/IoStore/OnDemandUtilities/Private/Main.cpp, строка 20 · function

```
int32 UE::IoStore::Tool::Main(int32 ArgC,TCHAR * ArgV[])
```

Возвращает результат FCommand::Main с аргументами ArgC, ArgV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FCommand::Main(ArgC, ArgV)
```

<a id="sym-949764"></a>

## UE::IoStore::Tool::LoadCaCerts

Source/Developer/IoStore/OnDemandUtilities/Private/Purl.cpp, строка 26 · function

```
void UE::IoStore::Tool::LoadCaCerts(bool bSystemStore)
```

AST с фрагментами · строки 26–56

```
28 Объявляет — using namespace UE::IoStore::HTTP;
30 Если (bSystemStore)
32   Объявляет — FMemoryView NoData;
33   Объявляет — FCertRoots CaRoots(NoData);
34   Если (CaRoots.IsValid())
36     Вызывает FCertRoots::SetDefault(MoveTemp(CaRoots))
37     Завершает вызов без значения
41 Объявляет — IFileManager& Ifm = IFileManager::Get();
42 Объявляет — FString PemPath = FPaths::EngineContentDir() / TEXT("Certificates/ThirdParty/cacert.pem");
43 Объявляет — FArchive* Reader = Ifm.CreateFileReader(*PemPath);
44 Вызывает check(Reader != nullptr)
46 Объявляет — uint32 Size = uint32(Reader->TotalSize());
47 Объявляет — FIoBuffer PemData(Size);
48 Объявляет — FMutableMemoryView PemView = PemData.GetMutableView();
49 Вызывает Reader->Serialize(PemView.GetData(), Size)
51 Объявляет — FCertRoots CaRoots(PemData.GetView());
52 Вызывает check(CaRoots.IsValid())
54 Вызывает FCertRoots::SetDefault(MoveTemp(CaRoots))
55 Операция — delete Reader
```

<a id="sym-949765"></a>

## UE::IoStore::Tool::PurlCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Purl.cpp, строка 59 · function

```
int32 UE::IoStore::Tool::PurlCommandEntry(const FContext & Context)
```

AST с фрагментами · строки 59–169

```
61 Ветка препроцессора — #if PLATFORM_WINDOWS
62   Объявляет — WSADATA WsaData;
63   Если (WSAStartup(MAKEWORD(2, 2), &WsaData) == 0x0a9e0493)
64     Возвращает 1
65   Операция — ON_SCOPE_EXIT { WSACleanup(); }
68 Объявляет — using namespace UE::IoStore::HTTP;
71 Объявляет — bool bSystemStore = Context.Get<bool>(TEXT("-SystemCA"));
72 Вызывает LoadCaCerts(bSystemStore)
75 Объявляет — FStringView Url = Context.Get<FStringView>(TEXT("Url"));
76 Объявляет — auto AnsiUrl = StringCast<ANSICHAR>(Url.GetData(), Url.Len());
78 Объявляет — FString Method(Context.Get<FStringView>(TEXT("-Method"), TEXT("GET")));
79 Записывает в Method значение Method.ToUpper()
80 Объявляет — auto AnsiMethod = StringCast<ANSICHAR>(*Method);
82 Объявляет — bool bChunked = false;
83 Объявляет — uint32 ContentSize = 0;
84 Объявляет — auto Sink = [Dest=FIoBuffer(), &ContentSize, &bChunked] (const FTicketStatus& Status) mutable { if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); FAnsiStringView Message = Response.GetStatusMessage(); std::printf("%u %.*s\n", Response.GetStatusCode(), Message.Len(), Message.GetData() ); Response.ReadHeaders([] (FAnsiStringView Name, FAnsiStringView Value) { std::printf("%.*s: %.*s\n", Name.Len(), Name.GetData(), Value.Len(), Value.GetData() ); return true; }); bChunked = (Response.GetContentLength() == -1); Response.SetDestination(&Dest); return; } if (Status.GetId() == FTicketStatus::EId::Content) { ContentSize += uint32(Dest.GetSize()); return; } if (Status.GetId() == FTicketStatus::EId::Error) { const char* Reason = Status.GetError().Reason; std::printf("ERROR: %s\n", Reason); return; } };
125 Объявляет — bool bRedirect = Context.Get<bool>(TEXT("-Redirect"));
126 Объявляет — bool bUseHttp2 = Context.Get<bool>(TEXT("-HttpTwo"));
127 Объявляет — int32 BufSizeKiB = Context.Get<int32>(TEXT("-BufSize"), -1);
128 Объявляет — uint32 ThrottleKiBps = Context.Get<uint32>(TEXT("-Throttle"), 0);
130 Объявляет — FConnectionPool::FParams PoolParams = { .RecvBufSize = BufSizeKiB << 10, .ConnectionCount = 1, .HttpVersion = (bUseHttp2 ? EHttpVersion::Two : EHttpVersion::One), };
135 Если (!PoolParams.SetHostFromUrl(AnsiUrl))
137   Вызывает std::printf("ERROR: invalid url\n")
138   Возвращает 1
140 Объявляет — FConnectionPool Pool(PoolParams);
142 Объявляет — FEventLoop Loop;
144 Объявляет — FEventLoop::FRequestParams RequestParams = { .bAutoRedirect = bRedirect, };
148 Объявляет — FAnsiStringView AnsiPath = AnsiUrl;
149 Цикл — for (int32 i = 2; i >= 0; i -= 2)
151   Объявляет — int32 Index;
152   Вызывает AnsiPath.FindChar('/', Index)
153   Записывает в AnsiPath значение AnsiPath.Mid(Index + i)
156 Объявляет — FRequest Request = Loop.Request(AnsiMethod, AnsiPath, Pool, &RequestParams);
157 Вызывает Request.Header("user-agent", "purl")
158 Вызывает Loop.Send(MoveTemp(Request), Sink)
160 Вызывает Loop.SetFailTimeout(4000)
161 Вызывает Loop.Throttle(ThrottleKiBps)
162 Цикл с условием — while (Loop.Tick(-1))
166 Вызывает std::printf("Data: %u bytes\n", ContentSize)
168 Возвращает 0
```

<a id="sym-949766"></a>

## UE::IoStore::Tool::PurlCommandEntry::__anon99d289dd0102

Source/Developer/IoStore/OnDemandUtilities/Private/Purl.cpp, строка 85 · function

```
UE::IoStore::Tool::PurlCommandEntry::__anon99d289dd0102(const FTicketStatus& Status)
```

Лямбда AST · строки 85–123

```
84 Захват лямбды — [Dest=FIoBuffer(), &ContentSize, &bChunked]
86 Если (Status.GetId() == FTicketStatus::EId::Response)
88   Объявляет — FResponse& Response = Status.GetResponse();
89   Объявляет — FAnsiStringView Message = Response.GetStatusMessage();
90   Вызывает std::printf("%u %.*s\n", Response.GetStatusCode(), Message.Len(), Message.GetData() )
95   Вызывает Response.ReadHeaders([] (FAnsiStringView Name, FAnsiStringView Value) { std::printf("%.*s: %.*s\n", Name.Len(), Name.GetData(), Value.Len(), Value.GetData() ); return true; })
106   Записывает в bChunked значение (Response.GetContentLength() == -1)
107   Вызывает Response.SetDestination(&Dest)
108   Завершает вызов без значения
111 Если (Status.GetId() == FTicketStatus::EId::Content)
113   Обновляет ContentSize операцией += с uint32(Dest.GetSize())
114   Завершает вызов без значения
117 Если (Status.GetId() == FTicketStatus::EId::Error)
119   Объявляет — const char* Reason = Status.GetError().Reason;
120   Вызывает std::printf("ERROR: %s\n", Reason)
121   Завершает вызов без значения
```

<a id="sym-949767"></a>

## UE::IoStore::Tool::PurlCommandEntry::__anon99d289dd0102::__anon99d289dd0202

Source/Developer/IoStore/OnDemandUtilities/Private/Purl.cpp, строка 96 · function

```
UE::IoStore::Tool::PurlCommandEntry::__anon99d289dd0102::__anon99d289dd0202(FAnsiStringView Name, FAnsiStringView Value)
```

Лямбда AST · строки 96–104

```
95 Захват лямбды — []
97 Вызывает std::printf("%.*s: %.*s\n", Name.Len(), Name.GetData(), Value.Len(), Value.GetData() )
103 Возвращает true
```

<a id="sym-949768"></a>

## UE::IoStore::Tool::Socks5Peer

Source/Developer/IoStore/OnDemandUtilities/Private/Socks.cpp, строка 36 · function

```
void UE::IoStore::Tool::Socks5Peer(SOCKET Peer,FSocks5Stats * Stats)
```

AST с фрагментами · строки 36–163

```
38 Ветка препроцессора — #ifdef _MSC_VER
41   Операция — #pragma warning(push)
42   Операция — #pragma warning(disable : 6385)
45 Операция — ON_SCOPE_EXIT { closesocket(Peer)
48 Вызывает Stats->Id.store(-1, std::memory_order_release)
```

<a id="sym-949769"></a>

## UE::IoStore::Tool::Socks5Peer::__anon27d2b71d0102

Source/Developer/IoStore/OnDemandUtilities/Private/Socks.cpp, строка 128 · function

```
UE::IoStore::Tool::Socks5Peer::__anon27d2b71d0102(SOCKET In, SOCKET Out)
```

Лямбда AST · строки 128–142

```
127 Захват лямбды — [&]
129 Объявляет — int32 Size = recv(In, Buffer, BufferSize, 0);
130 Цикл — for (int32 Remaining = Size; Remaining > 0;)
132   Записывает в Result значение send(Out, Buffer, Size, 0)
133   Если (Result <= 0)
135     Завершает вызов без значения
137   Обновляет Remaining операцией -= с Size
140 Объявляет — int32 Index = (Out == Remote);
141 Вызывает Stats->Counts[Index].fetch_add(Size >> 10, std::memory_order_relaxed)
```

<a id="sym-949770"></a>

## UE::IoStore::Tool::Socks5Server

Source/Developer/IoStore/OnDemandUtilities/Private/Socks.cpp, строка 166 · function

```
void UE::IoStore::Tool::Socks5Server(uint32 Port)
```

AST · строки 166–267

```
168 Объявляет — auto PrintIp = [] (uint32 Ip4) { std::printf( "%3u.%3u.%3u.%3u", (Ip4 & 0x00'00'00'ff) >>  0,
			(Ip4 & 0x00'00'ff'00) >> 8, (Ip4 & 0x00'ff'00'00) >> 16,
			(Ip4 & 0xff'00'00'00) >> 24 ); };
179 Объявляет — TArray<FSocks5Stats*> AllStats;
180 Объявляет — int32 Counter = 0;
181 Объявляет — uint64 SoFar[2] = {};
183 Вызывает std::printf("Listening on 0.0.0.0:%u\n\n", Port)
185 Объявляет — SOCKET Sock = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
186 Вызывает check(Sock != INVALID_SOCKET)
188 Объявляет — sockaddr_in Addr = { sizeof(sockaddr_in) };
189 Записывает в Addr.sin_family значение AF_INET
190 Записывает в Addr.sin_addr.s_addr значение 0
191 Записывает в Addr.sin_port значение htons(uint16(Port))
192 Вызывает check(bind(Sock, &(sockaddr&)Addr, sizeof(Addr)) == 0)
193 Вызывает check(listen(Sock, 32) == 0)
194 Цикл — for (uint32 Tick = 0; !IsEngineExitRequested();)
196   Объявляет — pollfd Poll = { Sock, POLLIN };
197   Объявляет — int32 Result = WSAPoll(&Poll, 1, 654);
198   Если (Result == -1)
200     Выходит из ближайшего цикла или switch — break;
203   Если (Result == 1)
205     Объявляет — int32 AddrSize = sizeof(Addr);
206     Объявляет — SOCKET Client = accept(Sock, &(sockaddr&)Addr, &AddrSize);
208     Объявляет — FSocks5Stats* PeerStats = new FSocks5Stats();
209     Записывает в PeerStats->Source значение Addr.sin_addr.s_addr
210     Записывает в PeerStats->Id значение ++Counter
211     Вызывает AllStats.Add(PeerStats)
212     Вызывает std::thread(Socks5Peer, Client, PeerStats).detach()
213     Переходит к следующей итерации — continue;
216   Объявляет — uint64 UpDown[2] = {};
217   Объявляет — uint32 LineClears = 0;
218   Цикл — for (int32 i = 0, n = AllStats.Num(); i < n; ++i)
220     Объявляет — FSocks5Stats* Stats = AllStats[i];
222     Объявляет — uint64 DownKiB = Stats->Counts[0].load(std::memory_order_relaxed);
223     Объявляет — uint64 UpKiB = Stats->Counts[1].load(std::memory_order_relaxed);
225     Если (Stats->Id.load(std::memory_order_acquire) == -1)
227       Обновляет SoFar[0] операцией += с UpKiB
228       Обновляет SoFar[1] операцией += с DownKiB
229       Операция — delete Stats
230       Записывает в AllStats[i] значение AllStats.Last()
231       Вызывает AllStats.Pop()
232       Операция — --i, --n, ++LineClears
233       Переходит к следующей итерации — continue;
236     Вызывает std::printf("%04d: ", Stats->Id.load(std::memory_order_relaxed))
237     Вызывает PrintIp(Stats->Source)
238     Вызывает std::printf("  ->  ")
239     Вызывает PrintIp(Stats->Dest.load(std::memory_order_relaxed))
240     Вызывает std::printf( " : d:%9llu u:%9llu KiB\n", DownKiB, UpKiB )
246     Обновляет UpDown[0] операцией += с DownKiB
247     Обновляет UpDown[1] операцией += с UpKiB
250   Цикл — for (uint32 i = 0; i < LineClears; ++i)
252     Вызывает std::printf("\x1b[2K\n")
254   Вызывает std::printf("\x1b[%uF", uint32(AllStats.Num()) + LineClears + 1)
256   Объявляет — const char* SignOfLife = ".oOo";
257   Вызывает std::printf( "[%c] n:%d d:%llu u:%llu\n", SignOfLife[Tick++ & 0x3], Counter, SoFar[0] + UpDown[0], SoFar[1] + UpDown[1] )
266 Вызывает closesocket(Sock)
```

<a id="sym-949771"></a>

## UE::IoStore::Tool::Socks5Server::__anon27d2b71d0202

Source/Developer/IoStore/OnDemandUtilities/Private/Socks.cpp, строка 169 · function

```
UE::IoStore::Tool::Socks5Server::__anon27d2b71d0202(uint32 Ip4)
```

Лямбда AST · строки 169–177

```
168 Захват лямбды — []
170 Вызывает std::printf( "%3u.%3u.%3u.%3u", (Ip4 & 0x00'00'00'ff) >>  0,
			(Ip4 & 0x00'00'ff'00) >> 8, (Ip4 & 0x00'ff'00'00) >> 16,
			(Ip4 & 0xff'00'00'00) >> 24 )
```

<a id="sym-949772"></a>

## UE::IoStore::Tool::SocksCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Socks.cpp, строка 270 · function

```
int32 UE::IoStore::Tool::SocksCommandEntry(const FContext & Context)
```

AST с фрагментами · строки 270–283

```
272 Объявляет — WSADATA WsaData;
273 Если (WSAStartup(MAKEWORD(2, 2), &WsaData) == 0x0a9e0493)
275   Возвращает 1
277 Операция — ON_SCOPE_EXIT { WSACleanup(); }
279 Объявляет — uint32 Port = Context.Get<uint32>(TEXT("-Port"), 24930u);
280 Вызывает std::thread(Socks5Server, Port).join()
282 Возвращает 0
```

<a id="sym-949773"></a>

## UE::IoStore::IasJournaledFileCacheTest::Tests

Source/Developer/IoStore/OnDemandUtilities/Private/Test.cpp, строка 14 · prototype

```
void UE::IoStore::IasJournaledFileCacheTest::Tests(const TCHAR *)
```

Реализация для этой записи пока не установлена.

<a id="sym-949774"></a>

## UE::IoStore::HTTP::IasHttpTest

Source/Developer/IoStore/OnDemandUtilities/Private/Test.cpp, строка 15 · prototype

```
void UE::IoStore::HTTP::IasHttpTest(const ANSICHAR *,uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-949775"></a>

## UE::IoStore::Tool::CommandTest

Source/Developer/IoStore/OnDemandUtilities/Private/Test.cpp, строка 20 · prototype

```
void UE::IoStore::Tool::CommandTest()
```

[Разбор связанной реализации](symbols-0950.md#sym-949646)

<a id="sym-949776"></a>

## UE::IoStore::Tool::HttpTests

Source/Developer/IoStore/OnDemandUtilities/Private/Test.cpp, строка 23 · function

```
void UE::IoStore::Tool::HttpTests(const FContext & Context)
```

AST · строки 23–29

```
25 Объявляет — FAnsiString TestHost = FAnsiString(Context.Get<FStringView>(TEXT("-Host"), TEXT("localhost")));
27 Объявляет — uint32 Seed = Context.Get<uint32>(TEXT("-HttpSeed"), 493);
28 Вызывает HTTP::IasHttpTest(*TestHost, Seed)
```

<a id="sym-949777"></a>

## UE::IoStore::Tool::CacheTests

Source/Developer/IoStore/OnDemandUtilities/Private/Test.cpp, строка 32 · function

```
void UE::IoStore::Tool::CacheTests(const FContext & Context)
```

AST · строки 32–38

```
34 Объявляет — FString CacheDirStr = FString(Context.Get<FStringView>(TEXT("-Dir")));
36 Объявляет — const TCHAR* CacheDir = CacheDirStr.IsEmpty() ? nullptr : *CacheDirStr;
37 Вызывает IasJournaledFileCacheTest::Tests(CacheDir)
```

<a id="sym-949778"></a>

## UE::IoStore::Tool::TestCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Test.cpp, строка 41 · function

```
int32 UE::IoStore::Tool::TestCommandEntry(const FContext & Context)
```

AST · строки 41–64

```
44 Объявляет — FStringView Only = Context.Get<FStringView>(TEXT("-Only"));
45 Ветка препроцессора — #if !UE_BUILD_SHIPPING
46   Если (Only.IsEmpty())
48     Вызывает CommandTest()
51 Ветка препроцессора — #if IS_PROGRAM
52   Если (Only.IsEmpty() || Only == TEXT("cache"))
54     Вызывает CacheTests(Context)
57 Ветка препроцессора — #if !UE_BUILD_SHIPPING
58   Если (Only.IsEmpty() || Only == TEXT("http"))
60     Вызывает HttpTests(Context)
63 Возвращает 0
```

<a id="sym-949779"></a>

## UE::IoStore::Tool::Upload::LoadContainers

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 36 · function

```
FIoStatus UE::IoStore::Tool::Upload::LoadContainers(TConstArrayView<FString> FilePaths,const FEncryptionKeys & EncryptionKeys,TPagedArray<FContainerData> & OutContainers,bool bIgnoreContainerFlags)
```

AST · строки 36–120

```
42 Перебор — for (const FString& FilePath : FilePaths)
44   Объявляет — TUniquePtr<FIoStoreReader> MaybeReader = MakeUnique<FIoStoreReader>();
45   Если (FIoStatus Status = MaybeReader->Initialize( *FPaths::ChangeExtension(FilePath, TEXT("")), EncryptionKeys); !Status.IsOk())
49     Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open container '") << FilePath << TEXT("'")
53   Если (bIgnoreContainerFlags == false && EnumHasAnyFlags(MaybeReader->GetContainerFlags(), EIoContainerFlags::OnDemand) == false)
56     Переходит к следующей итерации — continue;
59   Объявляет — FContainerData& Container = OutContainers.Add_GetRef(FContainerData());
60   Записывает в Container.FilePath значение FilePath
61   Записывает в Container.Name значение FPaths::GetBaseFilename(FilePath)
62   Записывает в Container.Reader значение MoveTemp(MaybeReader)
63   Объявляет — FIoStoreReader& Reader = *Container.Reader;
65   Вызывает Reader.EnumerateChunks([&Container](FIoStoreTocChunkInfo&& Info) { Container.ChunkInfos.Emplace(MoveTemp(Info)); return true; })
72   Вызывает Container.ChunkInfos.Sort([](const FIoStoreTocChunkInfo& LHS, const FIoStoreTocChunkInfo& RHS) { return LHS.Offset < RHS.Offset; })
78   Объявляет — const bool bDecrypt = false;
79   Объявляет — const FIoChunkId ChunkId = CreateContainerHeaderChunkId(Reader.GetContainerId());
80   Объявляет — TIoStatusOr<FIoStoreCompressedReadResult> ReadResult = Reader.ReadCompressed(ChunkId, FIoReadOptions(), bDecrypt);
81   Если (ReadResult.IsOk())
83     Записывает в Container.Header значение ReadResult.ValueOrDie().IoBuffer
85   Иначе
87     Объявляет — const EIoErrorCode Err = ReadResult.Status().GetErrorCode();
88     Если (Err != EIoErrorCode::UnknownChunkID && Err != EIoErrorCode::NotFound)
90       Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container header '") << FilePath << TEXT("'")
97   Объявляет — const FString UTocFilePath = FPaths::ChangeExtension(FilePath, TEXT(".utoc"));
98   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*UTocFilePath));
100   Если (!Ar || Ar->IsError())
102     Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to read container TOC '") << UTocFilePath << TEXT("'")
106   Записывает в Container.UToc значение FIoBuffer(Ar->TotalSize())
107   Вызывает Ar->Serialize(Container.UToc.GetData(), Ar->TotalSize())
109   Если (Ar->Close() == false)
111     Возвращает FIoStatusBuilder(EIoErrorCode::ReadError) << TEXT("Failed to read container TOC '") << UTocFilePath << TEXT("'")
115   Записывает в Container.UTocHash значение FIoHash::HashBuffer(Container.UToc.GetView())
119 Возвращает FIoStatus::Ok
```

<a id="sym-949780"></a>

## UE::IoStore::Tool::Upload::LoadContainers::__anonfaaba5df0102

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 66 · function

```
UE::IoStore::Tool::Upload::LoadContainers::__anonfaaba5df0102(FIoStoreTocChunkInfo&& Info)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&Container]
67 Вызывает Container.ChunkInfos.Emplace(MoveTemp(Info))
68 Возвращает true
```

<a id="sym-949781"></a>

## UE::IoStore::Tool::Upload::LoadContainers::__anonfaaba5df0202

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 73 · function

```
UE::IoStore::Tool::Upload::LoadContainers::__anonfaaba5df0202(const FIoStoreTocChunkInfo& LHS, const FIoStoreTocChunkInfo& RHS)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает LHS.Offset < RHS.Offset
```

<a id="sym-949782"></a>

## UE::IoStore::Tool::Upload::LoadTagSets

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 123 · function

```
FIoStatus UE::IoStore::Tool::Upload::LoadTagSets(const FString & FilePath,FTagSets & Out)
```

AST · строки 123–175

```
127 Объявляет — IFileManager& Ifm = IFileManager::Get();
129 Если (FilePath.IsEmpty() || Ifm.FileExists(*FilePath) == false)
131   Возвращает FIoStatus(EIoErrorCode::NotFound)
134 Объявляет — TUniquePtr<FArchive> Ar(Ifm.CreateFileReader(*FilePath));
135 Если (!Ar || Ar->IsError())
137   Возвращает FIoStatus( EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to open tag set file '%s'"), *FilePath))
142 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(Ar.Get());
144 Объявляет — TSharedPtr<FJsonValue> JsonValue;
145 Если (!FJsonSerializer::Deserialize(*JsonReader, JsonValue))
147   Возвращает FIoStatus( EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to read tag set file '%s'"), *FilePath))
152 Объявляет — TSharedPtr<FJsonObject> PackageSetsObject = JsonValue->AsObject();
153 Если (!PackageSetsObject)
155   Возвращает FIoStatus( EIoErrorCode::ReadError, FString::Printf(TEXT("Invalid JSON object in tag set file '%s'"), *FilePath))
160 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Kv : PackageSetsObject->Values)
162   Объявляет — TArray<FString> PackageNames;
163   Если (!PackageSetsObject->TryGetStringArrayField(Kv.Key, PackageNames))
165     Возвращает FIoStatus( EIoErrorCode::ReadError, FString::Printf(TEXT("Invalid JSON value at '%s' in tag set file '%s'"), *Kv.Key, *FilePath))
171   Вызывает Out.Add(FString(Kv.Key), MoveTemp(PackageNames))
174 Возвращает FIoStatus::Ok
```

<a id="sym-949783"></a>

## UE::IoStore::Tool::Upload::CreateTagSets

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 178 · function

```
FIoStatus UE::IoStore::Tool::Upload::CreateTagSets(const FTagSets & TagSets,FContainerData & Container)
```

AST · строки 178–224

```
182 Если (Container.Header.GetSize() == 0)
184   Возвращает FIoStatus(EIoErrorCode::InvalidParameter)
187 Объявляет — FIoContainerHeader ContainerHeader;
189 Объявляет — FMemoryReaderView Ar(Container.Header.GetView());
190 Операция — Ar << ContainerHeader
191 Если (Ar.Close() == false)
193   Возвращает FIoStatus( EIoErrorCode::ReadError, FString::Printf(TEXT("Failed to deserialize header chunk for container '%s'"), *Container.FilePath))
200 Перебор — for (const TPair<FString, TArray<FString>>& Kv : TagSets)
202   Объявляет — TConstArrayView<FString> PackageNames = Kv.Value;
203   Объявляет — TArray<uint32> Indices;
205   Перебор — for (const FString& PackageName : PackageNames)
207     Объявляет — const FPackageId PackageId = FPackageId::FromName(FName(PackageName));
208     Объявляет — int32 Index = INDEX_NONE;
210     Если (ContainerHeader.PackageIds.Find(PackageId, Index))
212       Вызывает check(Index >= 0)
213       Вызывает Indices.Add(uint32(Index))
217   Если (Indices.IsEmpty() == false)
219     Вызывает Container.TagSets.Add(Kv.Key, MoveTemp(Indices))
223 Возвращает FIoStatus::Ok
```

<a id="sym-949784"></a>

## UE::IoStore::Tool::Upload::GenerateTestChunks

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 227 · function

```
void UE::IoStore::Tool::Upload::GenerateTestChunks(FS3Client & Client,const FString & Bucket,const FString & BucketRelativePath,uint8 MaxExp)
```

AST · строки 227–276

```
233 Объявляет — using namespace UE::IoStore::Serialization;
236 Объявляет — const int32 Exp = FMath::Clamp(int32(MaxExp), 1, 16);
238 Объявляет — TStringBuilder<256> Key;
239 Цикл — for (int32 Shft = 0; Shft < Exp; ++Shft)
241   Вызывает Key.Reset()
242   Объявляет — const int32 ChunkId = (1 << Shft);
243   Объявляет — const int32 ChunkSize = ChunkId << 10;
244   Операция — Key << BucketRelativePath << TEXT("/") << ChunkId << TEXT("kib") << FOnDemandFileExt::Chunk
246   Объявляет — const FS3HeadObjectResponse HeadResponse = Client.HeadObject(FS3HeadObjectRequest{Bucket, Key.ToString()});
247   Если (HeadResponse.IsOk())
249     Переходит к следующей итерации — continue;
252   Объявляет — FIoBuffer Buffer(ChunkSize);
253   Объявляет — ANSICHAR* BufferContent = reinterpret_cast<ANSICHAR*>(Buffer.GetData());
254   Объявляет — FAnsiString SizeText = FAnsiString::Printf("%d", ChunkSize);
255   Цикл — for (int32 Idx = 0; Idx < Buffer.GetSize(); ++Idx)
257     Записывает в BufferContent[Idx] значение SizeText[Idx % SizeText.Len()]
260   Объявляет — const FS3PutObjectResponse Response = Client.TryPutObject(FS3PutObjectRequest { .BucketName = Bucket, .Key = Key.ToString(), .ObjectData = Buffer.GetView() });
267   Если (Response.IsOk())
269     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Uploaded test chunk '%ls'", Key.ToString())
271   Иначе
273     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Failed to upload test chunk '%ls'", Key.ToString())
```

<a id="sym-949785"></a>

## UE::IoStore::Tool::Upload::DownloadPartitionChunkHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 279 · function

```
FIoStatus UE::IoStore::Tool::Upload::DownloadPartitionChunkHashes(FS3Client & Client,const FString & Bucket,const FString & BucketRelativePath,int32 MaxTocListCount,int32 MaxTocDownloadCount,TSet<FIoHash> & Out)
```

AST · строки 279–391

```
287 Если (Bucket.IsEmpty())
289   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid bucket name"))
292 Объявляет — TStringBuilder<256> Key;
293 Если (!BucketRelativePath.IsEmpty())
295   Операция — Key << BucketRelativePath << TEXT("/")
298 Объявляет — const int32 MaxKeys = 1000;
299 Объявляет — const int32 MaxPaginationCount = FMath::Max(1, MaxTocListCount / MaxKeys);
300 Объявляет — TArray<FS3Object> Objects;
301 Объявляет — FString Marker;
303 Цикл — for (int32 Pagination = 0; Pagination < MaxPaginationCount; ++Pagination)
305   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "List #%d/%d '%ls/%ls/%ls' TocCount=%d, MaxTocCount=%d", Pagination + 1, MaxPaginationCount, *Client.GetConfig().ServiceUrl, *Bucket, Key.ToString(), Objects.Num(), MaxTocListCount)
309   Объявляет — FS3ListObjectResponse Response = Client.ListObjects(FS3ListObjectsRequest { .BucketName = Bucket, .Prefix = Key.ToString(), .Delimiter = TCHAR('/'), .MaxKeys = MaxKeys, .Marker = Marker });
318   Записывает в Marker значение MoveTemp(Response.NextMarker)
320   Перебор — for (FS3Object& Object : Response.Objects)
322     Если (Object.Key.EndsWith(UE::IoStore::Serialization::FOnDemandFileExt::PartitionToc))
324       Вызывает Objects.Add(MoveTemp(Object))
328   Если (Response.IsOk() == false || Response.Objects.IsEmpty() || Response.bIsTruncated == false || Objects.Num() >= MaxTocListCount)
330     Выходит из ближайшего цикла или switch — break;
336 Объявляет — const int32 TotalObjectCount = Objects.Num();
337 Объявляет — TSet<FS3Object> UniqueObjects(Objects);
338 Записывает в Objects значение UniqueObjects.Array()
340 Если (Objects.Num() < TotalObjectCount)
342   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Removed %d non unique TOC objects", TotalObjectCount - Objects.Num())
346 Вызывает Objects.Sort([](const FS3Object& LHS, const FS3Object& RHS) { return LHS.LastModified > RHS.LastModified; })
348 Объявляет — uint64 TotalExistingTocs = 0;
349 Объявляет — const int32 TocDownloadCount = FMath::Min(Objects.Num(), MaxTocDownloadCount);
351 Если (TocDownloadCount == 0)
353   Возвращает FIoStatus::Ok
356 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Fetching %d latest TOC file(s) ...", TocDownloadCount)
358 Цикл — for (int32 Idx = 0; Idx < TocDownloadCount; ++Idx)
360   Объявляет — const FS3Object& TocInfo = Objects[Idx];
361   Если (TocInfo.Key.EndsWith(UE::IoStore::Serialization::FOnDemandFileExt::PartitionToc) == false)
363     Переходит к следующей итерации — continue;
366   Вызывает UE_LOGF(LogIoStoreOnDemand, Verbose, "Fetching TOC %d/%d '%ls/%ls/%ls', Size=%llu, LastModified=%ls", Idx + 1, TocDownloadCount, *Client.GetConfig().ServiceUrl, *Bucket, *TocInfo.Key, TocInfo.Size, *TocInfo.LastModifiedText)
370   Объявляет — FS3GetObjectResponse TocResponse = Client.GetObject(FS3GetObjectRequest{ Bucket, TocInfo.Key });
371   Если (TocResponse.IsOk() == false)
373     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Failed to fetch TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Bucket, *TocInfo.Key)
375     Переходит к следующей итерации — continue;
378   Объявляет — FCbObjectView TocView(TocResponse.GetBody().GetData());
379   Объявляет — FCbArrayView HashesView = TocView[UTF8TEXT("Hashes")].AsArrayView();
381   Перебор — for (FCbFieldView Item : HashesView)
383     Объявляет — const FIoHash& Hash = Item.AsHash();
384     Вызывает Out.Add(Hash)
387   Операция — TotalExistingTocs++
390 Возвращает FIoStatus::Ok
```

<a id="sym-949786"></a>

## UE::IoStore::Tool::Upload::DownloadPartitionChunkHashes::__anonfaaba5df0302

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 346 · function

```
UE::IoStore::Tool::Upload::DownloadPartitionChunkHashes::__anonfaaba5df0302(const FS3Object& LHS, const FS3Object& RHS)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — []
346 Возвращает LHS.LastModified > RHS.LastModified
```

<a id="sym-949787"></a>

## UE::IoStore::Tool::Upload::UploadPartitionChunkHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 394 · function

```
FIoStatus UE::IoStore::Tool::Upload::UploadPartitionChunkHashes(FS3Client & Client,const FString & Bucket,const FString & BucketRelativePath,const FString & TargetPlatform,const FString & BuildVersion,TConstArrayView<FPartitionInfo> Partitions)
```

AST · строки 394–443

```
402 Объявляет — FCbWriter Writer;
403 Вызывает Writer.BeginObject()
405 Вызывает Writer.BeginObject(UTF8TEXT("Header"))
407 Операция — Writer << UTF8TEXT("Timestamp") << FDateTime::Now().ToUnixTimestamp()
408 Операция — Writer << UTF8TEXT("TargetPlatform") << TargetPlatform
409 Операция — Writer << UTF8TEXT("BuildVersion") << BuildVersion
411 Вызывает Writer.EndObject()
413 Вызывает Writer.BeginArray(UTF8TEXT("Hashes"))
414 Перебор — for (const FPartitionInfo& Info : Partitions)
416   Вызывает Writer.AddHash(Info.Hash)
418 Вызывает Writer.EndArray()
420 Вызывает Writer.EndObject()
422 Объявляет — FLargeMemoryWriter Ar;
423 Вызывает Writer.Save(Ar)
424 Объявляет — const FIoHash ObjHash = FIoHash::HashBuffer(Ar.GetView());
426 Объявляет — TStringBuilder<256> Key;
427 Если (!BucketRelativePath.IsEmpty())
429   Операция — Key << BucketRelativePath << TEXT("/")
431 Операция — Key << ObjHash << UE::IoStore::Serialization::FOnDemandFileExt::PartitionToc
433 Объявляет — const FS3PutObjectResponse Response = Client.TryPutObject(FS3PutObjectRequest{ Bucket, Key.ToString(), Ar.GetView() });
434 Если (Response.IsOk() == false)
436   Возвращает FIoStatus( EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to upload partition hash(s), reason: %s"), *Response.GetErrorStatus()))
442 Возвращает FIoStatus::Ok
```

<a id="sym-949788"></a>

## UE::IoStore::Tool::Upload::ShouldValidateChunk

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 446 · function

```
bool UE::IoStore::Tool::Upload::ShouldValidateChunk(const FChunkValidationSettings & ValidationSettings,FName CompressionFormat,uint64 RawChunkSize)
```

AST с фрагментами · строки 446–484

```
451 Объявляет — static TMap<FName, bool> ValidatedFormats;
453 Если (ValidationSettings.bValidate == false)
455   Возвращает false
458 Если (!CompressionFormat.IsNone())
460   Если (bool* bCachedResult = ValidatedFormats.Find(CompressionFormat))
462     Если (*bCachedResult == false)
464       Возвращает false
467   Иначе
472     Объявляет — bool bValid = FCompression::IsFormatValid(CompressionFormat);
473     Вызывает ValidatedFormats.Add(CompressionFormat, bValid)
475     Если (bValid == false)
477       Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Skipping validation tests for chunks with the compression format '%ls'", *CompressionFormat.ToString())
478       Возвращает false
483 Возвращает RawChunkSize < ValidationSettings.MaxRawChunkSize
```

<a id="sym-949789"></a>

## UE::IoStore::Tool::Upload::UploadContainer

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 487 · function

```
FIoStatus UE::IoStore::Tool::Upload::UploadContainer(FContainerData & Container,const FEncryptionKeys & EncryptionKeys,int32 MaxPartitionSize,UE::IoStore::Serialization::EOnDemandContainerEntryFlags ContainerFlags,const TSet<FIoHash> & ExistingChunks,FUploadChunkCallback && Upload,UE::IoStore::Serialization::FOnDemandTocWriter & OutWriter,const FChunkValidationSettings & ValidationSettings)
```

AST · строки 487–701

```
497 Объявляет — using namespace UE::IoStore::Serialization;
499 Вызывает check(Container.Reader.IsValid())
500 Объявляет — FIoStoreReader& Reader = *Container.Reader;
502 Объявляет — FIoBuffer DecodedBuffer;
503 Объявляет — FName ContainerCompressionFormat = NAME_None;
504 Объявляет — int32 Partition = INDEX_NONE;
505 Объявляет — uint64 PartitionSize = 0;
507 Объявляет — auto EndPartition = [&Container, &ExistingChunks, &Upload, &OutWriter, &Partition, &PartitionSize]() -> FIoStatus { FIoHash Hash; FIoBuffer Chunk = OutWriter.EndPartition(Partition, Hash); const FString HashString = LexToString(Hash); Partition = INDEX_NONE; PartitionSize = 0; Container.Stats.Partitions.Count++; Container.Stats.Partitions.Size += Chunk.GetSize(); if (ExistingChunks.Contains(Hash)) { return FIoStatus::Ok; } if (FIoStatus Status = Upload(Chunk, Hash); !Status.IsOk()) { return Status; } Container.UploadedPartitions.Add(FPartitionInfo { .Hash = Hash, .Size = Chunk.GetSize() }); Container.Stats.UploadedPartitions.Count++; Container.Stats.UploadedPartitions.Size += Chunk.GetSize(); return FIoStatus::Ok; };
540 Вызывает OutWriter.BeginContainer( Container.Name, Reader.GetContainerId(), Container.UTocHash, Reader.GetEncryptionKeyGuid(), Reader.GetCompressionBlockSize(), uint32(Reader.GetContainerFlags()), ContainerFlags, Container.Header)
550 Перебор — for (const FIoStoreTocChunkInfo& ChunkInfo : Container.ChunkInfos)
552   Объявляет — const bool bDecrypt = false;
553   Объявляет — TIoStatusOr<FIoStoreCompressedReadResult> ReadStatus = Reader.ReadCompressed( ChunkInfo.Id, FIoReadOptions(), bDecrypt);
558   Если (!ReadStatus.IsOk())
560     Возвращает ReadStatus.Status()
563   Объявляет — FIoStoreCompressedReadResult ReadResult = ReadStatus.ConsumeValueOrDie();
564   Объявляет — FMemoryView EncodedBlocks = ReadResult.IoBuffer.GetView();
565   Объявляет — TArray<uint32> BlockSizes;
566   Объявляет — TArray<FIoBlockHash> BlockHashes;
567   Объявляет — uint64 RawChunkSize = 0;
568   Объявляет — uint64 EncodedChunkSize = 0;
569   Объявляет — FName CompressionFormat = NAME_None;
571   Перебор — for (const FIoStoreCompressedBlockInfo& BlockInfo : ReadResult.Blocks)
573     Вызывает check(Align(BlockInfo.CompressedSize, FAES::AESBlockSize) == BlockInfo.AlignedSize)
574     Объявляет — const uint64 EncodedBlockSize = BlockInfo.AlignedSize;
575     Вызывает BlockSizes.Add(uint32(BlockInfo.CompressedSize))
577     Объявляет — FMemoryView EncodedBlock = EncodedBlocks.Left(EncodedBlockSize);
578     Обновляет EncodedBlocks операцией += с EncodedBlock.GetSize()
579     Вызывает BlockHashes.Add(FIoChunkEncoding::HashBlock(EncodedBlock))
581     Обновляет EncodedChunkSize операцией += с EncodedBlockSize
582     Обновляет RawChunkSize операцией += с BlockInfo.UncompressedSize
584     Если (CompressionFormat.IsNone() && BlockInfo.CompressionMethod != NAME_None)
586       Записывает в CompressionFormat значение BlockInfo.CompressionMethod
591   Если (ContainerCompressionFormat.IsNone())
593     Записывает в ContainerCompressionFormat значение CompressionFormat
595   Иначе
595     Если (!CompressionFormat.IsNone() && CompressionFormat != ContainerCompressionFormat)
597       Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Container contains multiple compression format(s)"))
600   Если (EncodedChunkSize != ReadResult.IoBuffer.GetSize())
602     Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Encoded chunk size does not match buffer"))
609   Если (RawChunkSize > MAX_uint32 || EncodedChunkSize > MAX_uint32)
611     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, WriteToString<512>(*ChunkInfo.FileName, TEXT(": Chunk size should not exceed MAX_uint32")))
614   Если (ShouldValidateChunk(ValidationSettings, CompressionFormat, RawChunkSize))
616     Объявляет — FIoChunkDecodingParams Params;
617     Записывает в Params.CompressionFormat значение CompressionFormat
618     Записывает в Params.TotalRawSize значение RawChunkSize
619     Записывает в Params.EncodedBlockSize значение BlockSizes
620     Записывает в Params.BlockHash значение BlockHashes
622     Если (EnumHasAnyFlags(Reader.GetContainerFlags(), EIoContainerFlags::Encrypted))
624       Объявляет — const FAES::FAESKey* EncryptionKey = EncryptionKeys.Find(Reader.GetEncryptionKeyGuid());
625       Если (EncryptionKey == nullptr)
627         Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Encryption key not found"))
630       Записывает в Params.EncryptionKey значение FMemoryView(EncryptionKey->Key, EncryptionKey->KeySize)
633     Если (DecodedBuffer.GetSize() < RawChunkSize)
635       Записывает в DecodedBuffer значение FIoBuffer(FMath::RoundUpToPowerOfTwo64(RawChunkSize))
638     Объявляет — FMemoryView Src = ReadResult.IoBuffer.GetView();
639     Объявляет — FMutableMemoryView Dst = DecodedBuffer.GetMutableView().Left(RawChunkSize);
641     Если (FIoChunkEncoding::Decode(Params, Src, Dst, EIoDecodeFlags::None) == false)
643       Возвращает FIoStatus( EIoErrorCode::CompressionError, FString::Printf(TEXT("Failed to decode chunk, Container='%s', ChunkId='%s'"), *Container.Name, *LexToString(ChunkInfo.Id)))
652   Если (PartitionSize > 0 && (PartitionSize + EncodedChunkSize >= MaxPartitionSize))
654     Если (FIoStatus Status = EndPartition(); !Status.IsOk())
656       Возвращает Status
660   Если (Partition == INDEX_NONE)
662     Записывает в Partition значение OutWriter.BeginPartition()
663     Вызывает check(Partition >= 0)
664     Вызывает check(PartitionSize == 0)
667   Записывает в PartitionSize значение OutWriter.AddChunk( Partition, ChunkInfo.Id, ReadResult.IoBuffer, BlockSizes, BlockHashes, RawChunkSize)
675   Операция — Container.Stats.Chunks.Count++
676   Обновляет Container.Stats.Chunks.Size операцией += с EncodedChunkSize
680 Если (Partition != INDEX_NONE)
682   Если (FIoStatus Status = EndPartition(); !Status.IsOk())
684     Возвращает Status
688 Вызывает check(Partition == INDEX_NONE)
689 Вызывает check(PartitionSize == 0)
691 Перебор — for (const TPair<FString, TArray<uint32>>& Kv : Container.TagSets)
693   Вызывает check(!Kv.Key.IsEmpty())
694   Вызывает check(!Kv.Value.IsEmpty())
695   Вызывает OutWriter.AddTagSet(Kv.Key, Kv.Value)
698 Вызывает OutWriter.EndContainer(ContainerCompressionFormat)
700 Возвращает FIoStatus::Ok
```

<a id="sym-949790"></a>

## UE::IoStore::Tool::Upload::UploadContainer::__anonfaaba5df0402

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 508 · function

```
FIoStatus UE::IoStore::Tool::Upload::UploadContainer::__anonfaaba5df0402()
```

Лямбда AST · строки 508–538

```
507 Захват лямбды — [&Container, &ExistingChunks, &Upload, &OutWriter, &Partition, &PartitionSize]
509 Объявляет — FIoHash Hash;
510 Объявляет — FIoBuffer Chunk = OutWriter.EndPartition(Partition, Hash);
511 Объявляет — const FString HashString = LexToString(Hash);
512 Записывает в Partition значение INDEX_NONE
513 Записывает в PartitionSize значение 0
515 Операция — Container.Stats.Partitions.Count++
516 Обновляет Container.Stats.Partitions.Size операцией += с Chunk.GetSize()
518 Если (ExistingChunks.Contains(Hash))
520   Возвращает FIoStatus::Ok
523 Если (FIoStatus Status = Upload(Chunk, Hash); !Status.IsOk())
525   Возвращает Status
528 Вызывает Container.UploadedPartitions.Add(FPartitionInfo { .Hash = Hash, .Size = Chunk.GetSize() })
534 Операция — Container.Stats.UploadedPartitions.Count++
535 Обновляет Container.Stats.UploadedPartitions.Size операцией += с Chunk.GetSize()
537 Возвращает FIoStatus::Ok
```

<a id="sym-949791"></a>

## UE::IoStore::Tool::Upload::FUploadParams::Validate

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 732 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::FUploadParams::Validate() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949792)

<a id="sym-949792"></a>

## UE::IoStore::Tool::Upload::FUploadParams::Validate

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 735 · function

```
FIoStatus UE::IoStore::Tool::Upload::FUploadParams::Validate() const
```

AST · строки 735–757

```
737 Если (!AccessKey.IsEmpty() && SecretKey.IsEmpty())
739   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid secret key"))
741 Иначе
741   Если (AccessKey.IsEmpty() && !SecretKey.IsEmpty())
743     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid access key"))
746 Если (!CredentialsFile.IsEmpty() && CredentialsFileKeyName.IsEmpty())
748   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid credential file key name"))
751 Если (ServiceUrl.IsEmpty() && Region.IsEmpty())
753   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Service URL or AWS region needs to be specified"))
756 Возвращает FIoStatus::Ok
```

<a id="sym-949793"></a>

## UE::IoStore::Tool::Upload::BuildUploadParams

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 760 · function

```
FUploadParams UE::IoStore::Tool::Upload::BuildUploadParams(const FContext & Context)
```

AST · строки 760–833

```
762 Объявляет — FUploadParams Ret;
764 Записывает в Ret.ServiceUrl значение Context.Get<FStringView>(TEXT("-ServiceUrl"), Ret.ServiceUrl)
765 Записывает в Ret.Bucket значение Context.Get<FStringView>(TEXT("-Bucket"), Ret.Bucket)
766 Записывает в Ret.BucketPrefix значение Context.Get<FStringView>(TEXT("-BucketPrefix"), Ret.BucketPrefix)
767 Записывает в Ret.Region значение Context.Get<FStringView>(TEXT("-Region"), Ret.Region)
768 Записывает в Ret.AccessKey значение Context.Get<FStringView>(TEXT("-AccessKey"), Ret.AccessKey)
769 Записывает в Ret.SecretKey значение Context.Get<FStringView>(TEXT("-SecretKey"), Ret.SecretKey)
770 Записывает в Ret.SessionToken значение Context.Get<FStringView>(TEXT("-SessionToken"), Ret.SessionToken)
771 Записывает в Ret.CredentialsFile значение Context.Get<FStringView>(TEXT("-CredentialsFile"), Ret.CredentialsFile)
772 Записывает в Ret.CredentialsFileKeyName значение Context.Get<FStringView>(TEXT("-CredentialsFileKeyName"), Ret.CredentialsFileKeyName)
773 Записывает в Ret.BuildVersion значение Context.Get<FStringView>(TEXT("-BuildVersion"), Ret.BuildVersion)
774 Записывает в Ret.TargetPlatform значение Context.Get<FStringView>(TEXT("-TargetPlatform"), Ret.TargetPlatform)
775 Записывает в Ret.HostGroupName значение Context.Get<FStringView>(TEXT("-HostGroupName"), Ret.HostGroupName)
776 Записывает в Ret.GlobalContainerPath значение Context.Get<FStringView>(TEXT("-GlobalContainerPath"), Ret.GlobalContainerPath)
777 Записывает в Ret.TagSetFile значение Context.Get<FStringView>(TEXT("-TagSetFile"), Ret.TagSetFile)
778 Записывает в Ret.bPerContainerTocs значение Context.Get<bool>(TEXT("-PerContainerTocs"), Ret.bPerContainerTocs)
779 Записывает в Ret.MaxConcurrentUploads значение Context.Get<int32>(TEXT("-MaxConcurrentUploads"), FUploadSettings::MaxConcurrentUploads)
780 Записывает в Ret.MaxTocListCount значение Context.Get<int32>(TEXT("-MaxTocListCount"), FUploadSettings::MaxTocListCount)
781 Записывает в Ret.MaxTocDownloadCount значение Context.Get<int32>(TEXT("-MaxTocDownloadCount"), FUploadSettings::MaxTocDownloadCount)
782 Записывает в Ret.MaxPartitionSize значение Context.Get<int32>(TEXT("-MaxPartitionSize"), FUploadSettings::DefaultPartitionSize)
784 Объявляет — const bool bStreamOnDemand = Context.Get<bool>(TEXT("-StreamOnDemand"), false);
785 Объявляет — const bool bInstallOnDemand = Context.Get<bool>(TEXT("-InstallOnDemand"), false);
787 Если (bStreamOnDemand)
789   Записывает в Ret.ContainerFlags значение EOnDemandContainerEntryFlags::StreamOnDemand
791 Иначе
791   Если (bInstallOnDemand)
793     Записывает в Ret.ContainerFlags значение EOnDemandContainerEntryFlags::InstallOnDemand
795   Иначе
797     Объявляет — EOnDemandContainerEntryFlags FallbackFlags = EOnDemandContainerEntryFlags::StreamOnDemand;
798     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "No TOC flags was specified, falling back to '%ls'", *LexToString(FallbackFlags))
799     Записывает в Ret.ContainerFlags значение FallbackFlags
802 Записывает в Ret.bDeleteContainerFiles значение !Context.Get<bool>(TEXT("-KeepContainerFiles"), !Ret.bDeleteContainerFiles)
803 Записывает в Ret.bDeletePakFiles значение !Context.Get<bool>(TEXT("-KeepPakFiles"), !Ret.bDeletePakFiles)
804 Записывает в Ret.bIgnoreContainerFlags значение Context.Get<bool>(TEXT("-IgnoreContainerFlags"), Ret.bIgnoreContainerFlags)
805 Записывает в Ret.bValidateChunks значение Context.Get<bool>(TEXT("-ValidateChunks"), false)
807 Если (FIoStatus Validation = Ret.Validate(); !Validation.IsOk())
809   Объявляет — FString Reason = Validation.ToString();
810   Вызывает Context.Abort(*Reason)
813 Записывает в Ret.MaxTocListCount значение FMath::Clamp(Ret.MaxTocListCount, FUploadSettings::MinTocListCount, FUploadSettings::MaxTocListCount)
814 Записывает в Ret.MaxTocDownloadCount значение FMath::Clamp(Ret.MaxTocDownloadCount, 1, FUploadSettings::MaxTocDownloadCount)
815 Записывает в Ret.MaxPartitionSize значение FMath::Clamp(Ret.MaxPartitionSize, 0, FUploadSettings::MaxPartitionSize)
818 Если (FPaths::GetExtension(Ret.GlobalContainerPath).IsEmpty() == false)
820   Записывает в Ret.GlobalContainerPath значение FPaths::GetPath(Ret.GlobalContainerPath)
823 Объявляет — bool bPerContainerTocsConfigValue = false;
824 Если (GConfig->GetBool(TEXT("Ias"), TEXT("CreatePerContainerTocs"), bPerContainerTocsConfigValue, GEngineIni))
826   Если (bPerContainerTocsConfigValue)
828     Записывает в Ret.bPerContainerTocs значение true
832 Возвращает Ret
```

<a id="sym-949794"></a>

## UE::IoStore::Tool::Upload::GetTocPath

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 836 · function

```
void UE::IoStore::Tool::Upload::GetTocPath(FStringView ServiceUrl,FStringView Bucket,FStringView BucketPrefix,FString & OutServiceUrl,FString & OutTocPath)
```

AST · строки 836–894

```
848 Если (BucketPrefix.StartsWith(TEXT("/")))
850   Вызывает BucketPrefix.RemovePrefix(1)
852 Если (BucketPrefix.EndsWith(TEXT("/")))
854   Вызывает BucketPrefix.RemoveSuffix(1)
857 Если (ServiceUrl.IsEmpty())
861   Вызывает OutServiceUrl.Empty()
862   Записывает в OutTocPath значение BucketPrefix
864 Иначе
866   Объявляет — FStringView HostSuffix;
867   Объявляет — int32 Idx = INDEX_NONE;
868   Вызывает ensure(ServiceUrl.FindChar(':', Idx))
869   Объявляет — const int32 SchemeEnd = Idx + 3;
871   Записывает в Idx значение INDEX_NONE
872   Если (ServiceUrl.RightChop(SchemeEnd).FindChar('/', Idx))
874     Записывает в OutServiceUrl значение ServiceUrl.Left(SchemeEnd + Idx)
875     Записывает в HostSuffix значение ServiceUrl.RightChop(OutServiceUrl.Len() + 1)
876     Если (HostSuffix.EndsWith(TEXT("/")))
878       Вызывает HostSuffix.RemoveSuffix(1)
881   Иначе
883     Записывает в OutServiceUrl значение ServiceUrl
886   Объявляет — TStringBuilder<256> Sb;
887   Если (!HostSuffix.IsEmpty())
889     Операция — Sb << HostSuffix << TEXT("/")
891   Операция — Sb << Bucket << TEXT("/") << BucketPrefix
892   Записывает в OutTocPath значение Sb
```

<a id="sym-949795"></a>

## UE::IoStore::Tool::Upload::SaveContainerToc

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 897 · function

```
FIoStatus UE::IoStore::Tool::Upload::SaveContainerToc(UE::IoStore::Serialization::FOnDemandTocWriter & TocWriter,const FString & FilePath,const FUploadParams & UploadParams)
```

AST · строки 897–921

```
902 Объявляет — FString ServiceUrl;
903 Объявляет — FString ChunksDirectory;
904 Вызывает GetTocPath(UploadParams.ServiceUrl, UploadParams.Bucket, UploadParams.BucketPrefix, ServiceUrl, ChunksDirectory)
906 Вызывает TocWriter.SetMetadata(UploadParams.BuildVersion, UploadParams.TargetPlatform)
907 Вызывает TocWriter.SetChunksDirectory(ChunksDirectory)
908 Вызывает TocWriter.SetHostGroup(UploadParams.HostGroupName)
910 Если (TIoStatusOr<uint64> Status = TocWriter.Write(FilePath); Status.IsOk())
912   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Saved on-demand TOC file '%ls' (%.2lf KiB)", *FilePath, double(Status.ConsumeValueOrDie()) / 1024.0)
915   Возвращает FIoStatus::Ok
917 Иначе
919   Возвращает Status.Status()
```

<a id="sym-949796"></a>

## UE::IoStore::Tool::Upload::UploadContainerFiles

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 924 · function

```
FIoStatus UE::IoStore::Tool::Upload::UploadContainerFiles(const FUploadParams & UploadParams,TConstArrayView<FString> ContainerFiles,const FKeyChain & KeyChain,TArray<FString> & OutFilesToDelete)
```

AST · строки 924–1183

```
930 Объявляет — using namespace UE::IoStore::Serialization;
932 Объявляет — const bool bGlobalToc = UploadParams.GlobalContainerPath.IsEmpty() == false && UploadParams.bPerContainerTocs == false;
934 Объявляет — TMap<FGuid, FAES::FAESKey> EncryptionKeys;
935 Перебор — for (const TPair<FGuid, FNamedAESKey>& KeyPair: KeyChain.GetEncryptionKeys())
937   Вызывает EncryptionKeys.Add(KeyPair.Key, KeyPair.Value.Key)
940 Объявляет — FS3ClientConfig Config;
941 Записывает в Config.ServiceUrl значение UploadParams.ServiceUrl
942 Записывает в Config.Region значение UploadParams.Region
944 Объявляет — FS3ClientCredentials Credentials;
945 Если (UploadParams.CredentialsFile.IsEmpty() == false)
947   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Loading credentials file '%ls'", *UploadParams.CredentialsFile)
948   Объявляет — FS3CredentialsProfileStore CredentialsStore = FS3CredentialsProfileStore::FromFile(UploadParams.CredentialsFile);
949   Если (CredentialsStore.TryGetCredentials(UploadParams.CredentialsFileKeyName, Credentials) == false)
951     Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Failed to find valid credentials in credentials file"))
953   Иначе
955     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Found credentials for '%ls'", *UploadParams.CredentialsFileKeyName)
958 Иначе
960   Записывает в Credentials значение FS3ClientCredentials(UploadParams.AccessKey, UploadParams.SecretKey, UploadParams.SessionToken)
963 Объявляет — FS3Client Client(Config, Credentials);
964 Объявляет — FUploadQueue UploadQueue(Client, UploadParams.Bucket, UploadParams.MaxConcurrentUploads);
966 Объявляет — FString ChunksRelativePath = UploadParams.BucketPrefix.IsEmpty() ? TEXT("Chunks") : FString::Printf(TEXT("%s/Chunks"), *UploadParams.BucketPrefix);
969 Вызывает ChunksRelativePath.ToLowerInline()
971 Объявляет — TPagedArray<FContainerData> Containers;
972 Если (FIoStatus Status = LoadContainers( ContainerFiles, EncryptionKeys, Containers, UploadParams.bIgnoreContainerFlags); !Status.IsOk())
978   Возвращает Status
981 Если (Containers.IsEmpty())
983   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("No container file(s) marked as on demand"))
986 Объявляет — FTagSets TagSets;
987 Если (FIoStatus Status = LoadTagSets(UploadParams.TagSetFile, TagSets); Status.IsOk())
989   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Creating tag set(s) from '%ls'", *UploadParams.TagSetFile)
990   Перебор — for (FContainerData& Container : Containers)
993     Если (Container.Header.GetSize() > 0)
995       Если (Status = CreateTagSets(TagSets, Container); !Status.IsOk())
997         Возвращает Status
1002 Иначе
1002   Если (Status.GetErrorCode() != EIoErrorCode::NotFound)
1004     Возвращает Status
1007 Объявляет — TSet<FIoHash> ExistingChunks;
1008 Если (FIoStatus Status = DownloadPartitionChunkHashes( Client, UploadParams.Bucket, UploadParams.BucketPrefix, UploadParams.MaxTocListCount, UploadParams.MaxTocDownloadCount, ExistingChunks); !Status.IsOk())
1016   Возвращает Status
1019 Объявляет — FOnDemandTocWriter GlobalToc;
1020 Перебор — for (FContainerData& Container : Containers)
1022   Объявляет — auto Upload = [&UploadQueue, &ChunksRelativePath](FIoBuffer Chunk, const FIoHash& Hash) -> FIoStatus { const FString HashString = LexToString(Hash); TStringBuilder<256> Key; Key << ChunksRelativePath << TEXT("/") << HashString.Left(2) << TEXT("/") << HashString << UE::IoStore::Serialization::FOnDemandFileExt::Partition; if (UploadQueue.Enqueue(Key.ToView(), Chunk) == false) { return FIoStatus(EIoErrorCode::WriteError); } return FIoStatus::Ok; };
1040   Объявляет — FChunkValidationSettings ValidationSettings { .bValidate = UploadParams.bValidateChunks };
1045   Объявляет — FOnDemandTocWriter ContainerToc;
1046   Объявляет — FOnDemandTocWriter& Writer = bGlobalToc ? GlobalToc : ContainerToc;
1047   Если (FIoStatus Status = UploadContainer( Container, EncryptionKeys, UploadParams.MaxPartitionSize, UploadParams.ContainerFlags, ExistingChunks, MoveTemp(Upload), Writer, ValidationSettings); !Status.IsOk())
1057     Возвращает Status
1060   Если (UploadParams.bDeleteContainerFiles)
1062     Вызывает OutFilesToDelete.Add(Container.FilePath)
1063     Вызывает Container.Reader->GetContainerFilePaths(OutFilesToDelete)
1065     Если (UploadParams.bDeletePakFiles)
1067       Вызывает OutFilesToDelete.Add(FPaths::ChangeExtension(Container.FilePath, TEXT(".pak")))
1068       Вызывает OutFilesToDelete.Add(FPaths::ChangeExtension(Container.FilePath, TEXT(".sig")))
1072   Если (bGlobalToc == false)
1074     Объявляет — const FString FilePath = FPaths::ChangeExtension(Container.FilePath, FOnDemandFileExt::Toc);
1075     Если (FIoStatus Status = SaveContainerToc(ContainerToc, FilePath, UploadParams); !Status.IsOk())
1077       Возвращает Status
1082 Если (bGlobalToc)
1084   Объявляет — TStringBuilder<512> Sb;
1085   Вызывает FPathViews::Append(Sb, UploadParams.GlobalContainerPath, FString(TEXT("global")) + FOnDemandFileExt::Toc)
1086   Если (FIoStatus Status = SaveContainerToc(GlobalToc, Sb.ToString(), UploadParams); !Status.IsOk())
1088     Возвращает Status
1092 Если (!UploadQueue.Flush())
1094   Возвращает FIoStatus(EIoErrorCode::WriteError, TEXT("Failed to upload chunk(s)"))
1097 Вызывает GenerateTestChunks(Client, UploadParams.Bucket, ChunksRelativePath)
1099 Объявляет — TStringBuilder<256> BucketRelativePath;
1100 Если (!UploadParams.BucketPrefix.IsEmpty())
1102   Операция — BucketRelativePath << UploadParams.BucketPrefix
1105 Перебор — for (const FContainerData& Container : Containers)
1107   Если (FIoStatus Status = UploadPartitionChunkHashes( Client, UploadParams.Bucket, BucketRelativePath.ToString(), UploadParams.TargetPlatform, UploadParams.BuildVersion, Container.UploadedPartitions); !Status.IsOk())
1115     Возвращает Status
1121 Перебор — for (const FContainerData& Container : Containers)
1123   Объявляет — TStringBuilder<256> Key;
1124   Если (!UploadParams.BucketPrefix.IsEmpty())
1126     Операция — Key << UploadParams.BucketPrefix << TEXT("/")
1128   Операция — Key << Container.UTocHash << TEXT(".utoc")
1130   Объявляет — const FS3PutObjectResponse Response = Client.TryPutObject(FS3PutObjectRequest{ UploadParams.Bucket, Key.ToString(), Container.UToc.GetView() });
1131   Если (Response.IsOk())
1133     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Uploaded file TOC '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *UploadParams.Bucket, Key.ToString())
1136   Иначе
1138     Возвращает FIoStatus( EIoErrorCode::WriteError, FString::Printf(TEXT("Failed to upload container file TOC, reason: %s"), *Response.GetErrorStatus()))
1146 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1147 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "---------------------------------------------------- Upload Summary ----------------------------------------------------")
1148 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("Service URL"), *UploadParams.ServiceUrl)
1149 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("Bucket"), *UploadParams.Bucket)
1150 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("BucketPrefix"), *UploadParams.BucketPrefix)
1151 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("TargetPlatform"), *UploadParams.TargetPlatform)
1152 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("BuildVersion"), *UploadParams.BuildVersion)
1153 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("HostGroupName"), *UploadParams.HostGroupName)
1154 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %ls", TEXT("Flags"), *LexToString(UploadParams.ContainerFlags))
1155 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-20ls: %.2lf MiB", TEXT("PartitionSize"), double(UploadParams.MaxPartitionSize) / 1024.0 / 1024.0)
1156 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1158 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-40ls %15ls %15ls %15ls %15ls %15ls", TEXT("Container"), TEXT("Size (MiB)"), TEXT("Chunk(s)"), TEXT("Partition(s)"), TEXT("Uploaded"), TEXT("Uploaded (MiB)"))
1160 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "------------------------------------------------------------------------------------------------------------------------")
1162 Объявляет — FContainerStats TotalStats;
1163 Перебор — for (const FContainerData& Container : Containers)
1165   Объявляет — const FContainerStats& Stats = Container.Stats;
1166   Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-40ls %15.2lf %15llu %15llu %15llu %15.2lf", *Container.Name, double(Stats.Chunks.Size) / 1024.0 / 1024.0, Stats.Chunks.Count, Stats.Partitions.Count, Stats.UploadedPartitions.Count, double(Stats.UploadedPartitions.Size) / 1024.0 / 1024.0)
1170   Записывает в TotalStats.Chunks значение TotalStats.Chunks + Stats.Chunks
1171   Записывает в TotalStats.Partitions значение TotalStats.Partitions + Stats.Partitions
1172   Записывает в TotalStats.UploadedPartitions значение TotalStats.UploadedPartitions + Stats.UploadedPartitions
1175 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "------------------------------------------------------------------------------------------------------------------------")
1176 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "%-40ls %15.2lf %15llu %15llu %15llu %15.2lf", TEXT("Total"), double(TotalStats.Chunks.Size) / 1024.0 / 1024.0, TotalStats.Chunks.Count, TotalStats.Partitions.Count, TotalStats.UploadedPartitions.Count, double(TotalStats.UploadedPartitions.Size) / 1024.0 / 1024.0)
1180 Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "")
1182 Возвращает FIoStatus::Ok
```

<a id="sym-949797"></a>

## UE::IoStore::Tool::Upload::UploadContainerFiles::__anonfaaba5df0502

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 1023 · function

```
FIoStatus UE::IoStore::Tool::Upload::UploadContainerFiles::__anonfaaba5df0502(FIoBuffer Chunk, const FIoHash& Hash)
```

Лямбда AST · строки 1023–1038

```
1022 Захват лямбды — [&UploadQueue, &ChunksRelativePath]
1024 Объявляет — const FString HashString = LexToString(Hash);
1026 Объявляет — TStringBuilder<256> Key;
1027 Операция — Key << ChunksRelativePath << TEXT("/") << HashString.Left(2) << TEXT("/") << HashString << UE::IoStore::Serialization::FOnDemandFileExt::Partition
1032 Если (UploadQueue.Enqueue(Key.ToView(), Chunk) == false)
1034   Возвращает FIoStatus(EIoErrorCode::WriteError)
1037 Возвращает FIoStatus::Ok
```

<a id="sym-949798"></a>

## UE::IoStore::Tool::Upload::GlobContainers

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 1186 · function

```
TArray<FString> UE::IoStore::Tool::Upload::GlobContainers(const FContext & Context)
```

AST · строки 1186–1224

```
1188 Объявляет — const TCHAR* GlobPattern = Context.Get<FStringView>(TEXT("ContainerGlob")).GetData();
1190 Объявляет — TArray<FString> Ret;
1192 Если (IFileManager::Get().FileExists(GlobPattern))
1194   Вызывает Ret.Add(GlobPattern)
1196 Иначе
1196   Если (IFileManager::Get().DirectoryExists(GlobPattern))
1198     Объявляет — FString Directory = GlobPattern;
1199     Вызывает FPaths::NormalizeDirectoryName(Directory)
1201     Объявляет — TArray<FString> FoundContainerFiles;
1202     Вызывает IFileManager::Get().FindFiles(FoundContainerFiles, *(Directory / TEXT("*.utoc")), true, false)
1204     Перебор — for (const FString& Filename : FoundContainerFiles)
1206       Вызывает Ret.Emplace(Directory / Filename)
1209   Иначе
1211     Объявляет — FString Directory = FPaths::GetPath(GlobPattern);
1212     Вызывает FPaths::NormalizeDirectoryName(Directory)
1214     Объявляет — TArray<FString> FoundContainerFiles;
1215     Вызывает IFileManager::Get().FindFiles(FoundContainerFiles, GlobPattern, true, false)
1217     Перебор — for (const FString& Filename : FoundContainerFiles)
1219       Вызывает Ret.Emplace(Directory / Filename)
1223 Возвращает Ret
```

<a id="sym-949799"></a>

## UE::IoStore::Tool::Upload::UploadCommandEntry

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.cpp, строка 1227 · function

```
int32 UE::IoStore::Tool::Upload::UploadCommandEntry(const FContext & Context)
```

AST · строки 1227–1256

```
1229 Объявляет — TArray<FString> Containers = GlobContainers(Context);
1230 Объявляет — FKeyChain KeyChain = Common::LoadCryptoKeys(Context);
1231 Объявляет — FUploadParams Params = BuildUploadParams(Context);
1233 Объявляет — TArray<FString> FilesToDelete;
1234 Объявляет — const FIoStatus Status = UploadContainerFiles(Params, Containers, KeyChain, FilesToDelete);
1235 Если (!Status.IsOk())
1237   Объявляет — FString Reason = Status.ToString();
1238   Вызывает Context.Abort(*Reason)
1242 Перебор — for (const FString& Path : FilesToDelete)
1244   Если (IFileManager::Get().FileExists(*Path))
1246     Вызывает UE_LOGF(LogIoStoreOnDemand, Display, "Deleting '%ls'", *Path)
1247     Если (IFileManager::Get().Delete(*Path) == false)
1249       Объявляет — FString Reason = FString::Printf(TEXT("Failed to delete '%s'"), *Path);
1250       Вызывает Context.Abort(*Reason)
1255 Возвращает 0
```

<a id="sym-949800"></a>

## UE::IoStore::Tool::Upload::operator +

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 48 · function

```
FCountSize UE::IoStore::Tool::Upload::operator +(const FCountSize & Lhs,const FCountSize & Rhs)
```

AST · строки 48–55

```
50 Возвращает FCountSize { .Count = Lhs.Count + Rhs.Count, .Size = Lhs.Size + Rhs.Size }
```

<a id="sym-949801"></a>

## UE::IoStore::Tool::Upload::LoadContainers

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 98 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::LoadContainers(TConstArrayView<FString> FilePaths,const FEncryptionKeys & EncryptionKeys,TPagedArray<FContainerData> & OutContainers,bool bIgnoreContainerFlags=false)
```

[Разбор связанной реализации](symbols-0950.md#sym-949779)

<a id="sym-949802"></a>

## UE::IoStore::Tool::Upload::LoadTagSets

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 105 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::LoadTagSets(const FString & FilePath,FTagSets & Out)
```

[Разбор связанной реализации](symbols-0950.md#sym-949782)

<a id="sym-949803"></a>

## UE::IoStore::Tool::Upload::CreateTagSets

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 110 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::CreateTagSets(const FTagSets & TagSets,FContainerData & Container)
```

[Разбор связанной реализации](symbols-0950.md#sym-949783)

<a id="sym-949804"></a>

## UE::IoStore::Tool::Upload::GenerateTestChunks

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 115 · prototype

```
void UE::IoStore::Tool::Upload::GenerateTestChunks(FS3Client & Client,const FString & Bucket,const FString & BucketRelativePath,uint8 MaxExp=16)
```

[Разбор связанной реализации](symbols-0950.md#sym-949784)

<a id="sym-949805"></a>

## UE::IoStore::Tool::Upload::DownloadPartitionChunkHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 122 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::DownloadPartitionChunkHashes(FS3Client & Client,const FString & Bucket,const FString & BucketRelativePath,int32 MaxTocListCount,int32 MaxTocDownloadCount,TSet<FIoHash> & Out)
```

[Разбор связанной реализации](symbols-0950.md#sym-949785)

<a id="sym-949806"></a>

## UE::IoStore::Tool::Upload::UploadPartitionChunkHashes

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 131 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::UploadPartitionChunkHashes(FS3Client & Client,const FString & Bucket,const FString & BucketRelativePath,const FString & TargetPlatform,const FString & BuildVersion,TConstArrayView<FPartitionInfo> Partitions)
```

[Разбор связанной реализации](symbols-0950.md#sym-949787)

<a id="sym-949807"></a>

## UE::IoStore::Tool::Upload::UploadContainer

Source/Developer/IoStore/OnDemandUtilities/Private/Upload.h, строка 140 · prototype

```
FIoStatus UE::IoStore::Tool::Upload::UploadContainer(FContainerData & Container,const FEncryptionKeys & EncryptionKeys,int32 MaxPartitionSize,UE::IoStore::Serialization::EOnDemandContainerEntryFlags ContainerFlags,const TSet<FIoHash> & ExistingChunks,FUploadChunkCallback && Upload,UE::IoStore::Serialization::FOnDemandTocWriter & OutWriter,const FChunkValidationSettings & ValidationSettings=FChunkValidationSettings ())
```

[Разбор связанной реализации](symbols-0950.md#sym-949789)

<a id="sym-949808"></a>

## UE::IoStore::Tool::FUploadQueue::FUploadQueue

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.cpp, строка 15 · function

```
UE::IoStore::Tool::FUploadQueue::FUploadQueue(UE::FS3Client & InClient,const FString & InBucket,int32 ThreadCount)
```

AST · строки 15–27

```
16 Инициализирует — : Client(InClient) , Bucket(InBucket)
19 Записывает в ActiveThreadCount значение ThreadCount
20 Цикл — for (int32 Idx = 0; Idx < ThreadCount; ++Idx)
22   Вызывает Threads.Add(AsyncThread([this]() { ThreadEntry(); }))
```

<a id="sym-949809"></a>

## UE::IoStore::Tool::FUploadQueue::FUploadQueue::__anon96b55b640102

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.cpp, строка 23 · function

```
UE::IoStore::Tool::FUploadQueue::FUploadQueue::__anon96b55b640102()
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [this]
24 Вызывает ThreadEntry()
```

<a id="sym-949810"></a>

## UE::IoStore::Tool::FUploadQueue::Enqueue

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.cpp, строка 29 · function

```
bool UE::IoStore::Tool::FUploadQueue::Enqueue(FStringView Key,FIoBuffer Payload)
```

AST · строки 29–57

```
31 Если (ActiveThreadCount == 0)
33   Возвращает false
36 Цикл — for (;;)
38   Объявляет — bool bEnqueued = false;
40   Объявляет — FScopeLock _(&CriticalSection);
41   Если (ConcurrentUploads < Threads.Num())
43     Записывает в bEnqueued значение Queue.Enqueue(FQueueEntry{ FString(Key), Payload })
47   Если (bEnqueued)
49     Вызывает WakeUpEvent->Trigger()
50     Выходит из ближайшего цикла или switch — break;
53   Вызывает UploadCompleteEvent->Wait()
56 Возвращает true
```

<a id="sym-949811"></a>

## UE::IoStore::Tool::FUploadQueue::ThreadEntry

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.cpp, строка 59 · function

```
void UE::IoStore::Tool::FUploadQueue::ThreadEntry()
```

AST · строки 59–111

```
61 Объявляет — const int32 MaxAttempts = 3;
62 Объявляет — const float RetryTimeouts[] = {0.5f, 1.0f, 2.0f};
64 Цикл — for (;;)
66   Объявляет — FQueueEntry Entry;
67   Объявляет — bool bDequeued = false;
69   Объявляет — FScopeLock _(&CriticalSection);
70   Записывает в bDequeued значение Queue.Dequeue(Entry)
73   Если (!bDequeued)
75     Если (bCompleteAdding)
77       Выходит из ближайшего цикла или switch — break;
79     Вызывает WakeUpEvent->Wait()
80     Переходит к следующей итерации — continue;
83   Операция — ConcurrentUploads++
84   Объявляет — FS3PutObjectResponse Response;
85   Цикл — for (int32 Attempt = 0; Attempt < MaxAttempts; ++Attempt)
87     Если (Response = Client.TryPutObject(FS3PutObjectRequest{ Bucket, Entry.Key, Entry.Payload.GetView() }); Response.IsOk())
89       Выходит из ближайшего цикла или switch — break;
91     Вызывает FPlatformProcess::Sleep(RetryTimeouts[Attempt])
94   Если (Response.IsOk())
96     Вызывает UE_LOGF(LogIoStoreOnDemand, Log, "Uploaded chunk '%ls/%ls/%ls'", *Client.GetConfig().ServiceUrl, *Bucket, *Entry.Key)
98   Иначе
100     Объявляет — TStringBuilder<256> ErrorResponse;
101     Вызывает Response.GetErrorResponse(ErrorResponse)
103     Вызывает UE_LOGF(LogIoStoreOnDemand, Warning, "Failed to upload chunk '%ls/%ls/%ls' (%ls)", *Client.GetConfig().ServiceUrl, *Bucket, *Entry.Key, ErrorResponse.ToString())
104     Операция — ErrorCount++
106   Операция — ConcurrentUploads--
107   Вызывает UploadCompleteEvent->Trigger()
110 Операция — ActiveThreadCount--
```

<a id="sym-949812"></a>

## UE::IoStore::Tool::FUploadQueue::Flush

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.cpp, строка 113 · function

```
bool UE::IoStore::Tool::FUploadQueue::Flush()
```

AST · строки 113–127

```
115 Записывает в bCompleteAdding значение true
116 Цикл — for (int32 Idx = 0; Idx < Threads.Num(); ++Idx)
118   Вызывает WakeUpEvent->Trigger()
121 Перебор — for (TFuture<void>& Thread : Threads)
123   Вызывает Thread.Wait()
126 Возвращает ErrorCount == 0
```

<a id="sym-949813"></a>

## UE::IoStore::Tool::FUploadQueue::FUploadQueue

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.h, строка 27 · prototype

```
UE::IoStore::Tool::FUploadQueue::FUploadQueue(UE::FS3Client & Client,const FString & Bucket,int32 ThreadCount)
```

[Разбор связанной реализации](symbols-0950.md#sym-949808)

<a id="sym-949814"></a>

## UE::IoStore::Tool::FUploadQueue::Enqueue

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.h, строка 28 · prototype

```
bool UE::IoStore::Tool::FUploadQueue::Enqueue(FStringView Key,FIoBuffer Payload)
```

[Разбор связанной реализации](symbols-0950.md#sym-949810)

<a id="sym-949815"></a>

## UE::IoStore::Tool::FUploadQueue::Flush

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.h, строка 29 · prototype

```
bool UE::IoStore::Tool::FUploadQueue::Flush()
```

[Разбор связанной реализации](symbols-0950.md#sym-949812)

<a id="sym-949816"></a>

## UE::IoStore::Tool::FUploadQueue::ThreadEntry

Source/Developer/IoStore/OnDemandUtilities/Private/UploadQueue.h, строка 32 · prototype

```
void UE::IoStore::Tool::FUploadQueue::ThreadEntry()
```

[Разбор связанной реализации](symbols-0950.md#sym-949811)

<a id="sym-949817"></a>

## FCookedPackageStore::FCookedPackageStore

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 33 · prototype

```
FCookedPackageStore::FCookedPackageStore(FStringView InCookedDir)
```

[Разбор связанной реализации](symbols-0950.md#sym-949933)

<a id="sym-949818"></a>

## FCookedPackageStore::LoadManifest

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 35 · prototype

```
FIoStatus FCookedPackageStore::LoadManifest(const TCHAR * ManifestFilename)
```

[Разбор связанной реализации](symbols-0950.md#sym-949934)

<a id="sym-949819"></a>

## FCookedPackageStore::LoadProjectStore

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 36 · prototype

```
FIoStatus FCookedPackageStore::LoadProjectStore(const TCHAR * ProjectStoreFilename)
```

[Разбор связанной реализации](symbols-0950.md#sym-949935)

<a id="sym-949820"></a>

## FCookedPackageStore::GetChunkIdFromFileName

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 38 · prototype

```
FIoChunkId FCookedPackageStore::GetChunkIdFromFileName(const FString & Filename) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949939)

<a id="sym-949821"></a>

## FCookedPackageStore::GetChunkInfoFromChunkId

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 39 · prototype

```
const FChunkInfo * FCookedPackageStore::GetChunkInfoFromChunkId(const FIoChunkId & ChunkId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-949822"></a>

## FCookedPackageStore::GetChunkInfoFromFileName

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 40 · prototype

```
const FChunkInfo * FCookedPackageStore::GetChunkInfoFromFileName(const FString & Filename) const
```

Реализация для этой записи пока не установлена.

<a id="sym-949823"></a>

## FCookedPackageStore::GetRelativeFilenameFromChunkId

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 41 · prototype

```
FString FCookedPackageStore::GetRelativeFilenameFromChunkId(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949942)

<a id="sym-949824"></a>

## FCookedPackageStore::GetPackageNameFromChunkId

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 42 · prototype

```
FName FCookedPackageStore::GetPackageNameFromChunkId(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949943)

<a id="sym-949825"></a>

## FCookedPackageStore::GetPackageNameFromFileName

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 43 · prototype

```
FName FCookedPackageStore::GetPackageNameFromFileName(const FString & Filename) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949944)

<a id="sym-949826"></a>

## FCookedPackageStore::GetPackageStoreEntry

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 44 · prototype

```
const FPackageStoreEntryResource * FCookedPackageStore::GetPackageStoreEntry(FPackageId PackageId) const
```

[Разбор связанной реализации](symbols-0950.md#sym-949945)

<a id="sym-949827"></a>

## FCookedPackageStore::HasZenStoreClient

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 46 · prototype

```
bool FCookedPackageStore::HasZenStoreClient() const
```

[Разбор связанной реализации](symbols-0950.md#sym-949946)

<a id="sym-949828"></a>

## FCookedPackageStore::GetZenStoreClient

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 47 · prototype

```
UE::FZenStoreHttpClient * FCookedPackageStore::GetZenStoreClient()
```

[Разбор связанной реализации](symbols-0950.md#sym-949947)

<a id="sym-949829"></a>

## FCookedPackageStore::ReadChunk

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 49 · prototype

```
TIoStatusOr<FIoBuffer> FCookedPackageStore::ReadChunk(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-0950.md#sym-949948)

<a id="sym-949830"></a>

## FCookedPackageStore::ReadChunkAsync

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 50 · prototype

```
UE::Tasks::FTask FCookedPackageStore::ReadChunkAsync(const FIoChunkId & ChunkId,TFunction<void (TIoStatusOr<FIoBuffer>)> && Callback)
```

[Разбор связанной реализации](symbols-0950.md#sym-949949)

<a id="sym-949831"></a>

## FCookedPackageStore::ParseOplog

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 53 · prototype

```
void FCookedPackageStore::ParseOplog(FCbObject & OplogObject)
```

[Разбор связанной реализации](symbols-0950.md#sym-949936)

<a id="sym-949832"></a>

## FCookedPackageStore::LoadChunkHashes

Source/Developer/IoStoreUtilities/Internal/CookedPackageStore.h, строка 54 · prototype

```
FIoStatus FCookedPackageStore::LoadChunkHashes()
```

[Разбор связанной реализации](symbols-0950.md#sym-949938)

<a id="sym-949833"></a>

## FPackageStoreNameMapBuilder::SetNameMapType

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 19 · function

```
void FPackageStoreNameMapBuilder::SetNameMapType(FMappedName::EType InNameMapType)
```

Выполняет присваивание NameMapType из InNameMapType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в NameMapType значение InNameMapType
```

<a id="sym-949834"></a>

## FPackageStoreNameMapBuilder::AddName

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 24 · function

```
void FPackageStoreNameMapBuilder::AddName(FName Name)
```

AST · строки 24–27

```
26 Вызывает AddName(FDisplayNameEntryId(Name))
```

<a id="sym-949835"></a>

## FPackageStoreNameMapBuilder::AddName

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 29 · function

```
void FPackageStoreNameMapBuilder::AddName(FDisplayNameEntryId DisplayId)
```

AST · строки 29–34

```
31 Вызывает NameMap.Add(DisplayId)
32 Объявляет — int32 Index = NameMap.Num();
33 Вызывает NameIndices.Add(DisplayId, Index)
```

<a id="sym-949836"></a>

## FPackageStoreNameMapBuilder::MarkNamesAsReferenced

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 36 · function

```
void FPackageStoreNameMapBuilder::MarkNamesAsReferenced(const TArray<FName> & Names,TArray<int32> & OutNameIndices)
```

AST · строки 36–50

```
38 Перебор — for (FName Name : Names)
40   Объявляет — FDisplayNameEntryId DisplayId(Name);
41   Объявляет — int32& Index = NameIndices.FindOrAdd(DisplayId);
42   Если (Index == 0)
44     Вызывает NameMap.Add(DisplayId)
45     Записывает в Index значение NameMap.Num()
48   Вызывает OutNameIndices.Add(Index - 1)
```

<a id="sym-949837"></a>

## FPackageStoreNameMapBuilder::MarkNameAsReferenced

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 52 · function

```
void FPackageStoreNameMapBuilder::MarkNameAsReferenced(FName Name)
```

AST · строки 52–61

```
54 Объявляет — FDisplayNameEntryId DisplayId(Name);
55 Объявляет — int32& Index = NameIndices.FindOrAdd(DisplayId);
56 Если (Index == 0)
58   Вызывает NameMap.Add(DisplayId)
59   Записывает в Index значение NameMap.Num()
```

<a id="sym-949838"></a>

## FPackageStoreNameMapBuilder::MapName

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 63 · function

```
FMappedName FPackageStoreNameMapBuilder::MapName(FName Name) const
```

AST · строки 63–67

```
65 Объявляет — int32 Index = NameIndices.FindChecked(FDisplayNameEntryId(Name));
66 Возвращает FMappedName::Create(Index - 1, Name.GetNumber(), NameMapType)
```

<a id="sym-949839"></a>

## FPackageStoreNameMapBuilder::GetNameMap

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 69 · function

```
TConstArrayView<FDisplayNameEntryId> FPackageStoreNameMapBuilder::GetNameMap() const
```

AST · строки 69–72

```
71 Возвращает NameMap
```

<a id="sym-949840"></a>

## FPackageStoreNameMapBuilder::Empty

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 74 · function

```
void FPackageStoreNameMapBuilder::Empty()
```

AST · строки 74–78

```
76 Вызывает NameIndices.Empty()
77 Вызывает NameMap.Empty()
```

<a id="sym-949841"></a>

## FPackageStorePackage::GetId

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 89 · function

```
FPackageId FPackageStorePackage::GetId() const
```

AST · строки 89–92

```
91 Возвращает Id
```

<a id="sym-949842"></a>

## FPackageStorePackage::GetHeaderSize

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 94 · function

```
uint64 FPackageStorePackage::GetHeaderSize() const
```

Возвращает результат HeaderBuffer.DataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает HeaderBuffer.DataSize()
```

<a id="sym-949843"></a>

## FPackageStorePackage::GetNameCount

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 99 · function

```
uint64 FPackageStorePackage::GetNameCount() const
```

AST · строки 99–102

```
101 Возвращает NameMapBuilder.GetNameMap().Num()
```

<a id="sym-949844"></a>

## FPackageStorePackage::HasEditorData

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 104 · function

```
const bool FPackageStorePackage::HasEditorData() const
```

AST · строки 104–107

```
106 Возвращает (PackageFlags & PKG_FilterEditorOnly) == 0
```

<a id="sym-949845"></a>

## FPackageStorePackage::GetBulkDataEntries

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 109 · function

```
const TArray<FBulkDataMapEntry> & FPackageStorePackage::GetBulkDataEntries() const
```

Границы Ctags · строки 109–112

```
111 Возвращает BulkDataEntries
```

<a id="sym-949846"></a>

## FPackageStorePackage::FImportedPackageRef::FImportedPackageRef

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 183 · function

```
FPackageStorePackage::FImportedPackageRef::FImportedPackageRef(FName InName)
```

AST · строки 183–187

```
184 Инициализирует — : Id(FPackageId::FromName(InName)) , Name(InName)
186 Пустое тело функции.
```

<a id="sym-949847"></a>

## FPackageStorePackage::FImportedPackageRef::operator <

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 189 · function

```
bool FPackageStorePackage::FImportedPackageRef::operator <(const FImportedPackageRef & Other) const
```

Результат определяет оператор < для левого операнда Id и правого операнда Other.Id.

AST · строки 189–192

```
191 Возвращает Id < Other.Id
```

<a id="sym-949848"></a>

## FPackageStoreOptimizer::GetTotalScriptObjectCount

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 241 · function

```
uint64 FPackageStoreOptimizer::GetTotalScriptObjectCount() const
```

AST · строки 241–244

```
243 Возвращает TotalScriptObjectCount
```

<a id="sym-949849"></a>

## FPackageStoreOptimizer::Initialize

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 246 · prototype

```
void FPackageStoreOptimizer::Initialize()
```

[Разбор связанной реализации](symbols-0951.md#sym-950533)

<a id="sym-949850"></a>

## FPackageStoreOptimizer::Initialize

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 247 · prototype

```
void FPackageStoreOptimizer::Initialize(const FIoBuffer & ScriptObjectsBuffer)
```

[Разбор связанной реализации](symbols-0951.md#sym-950534)

<a id="sym-949851"></a>

## FPackageStoreOptimizer::CreateMissingPackage

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 249 · prototype

```
FPackageStorePackage * FPackageStoreOptimizer::CreateMissingPackage(const FName & Name) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950535)

<a id="sym-949852"></a>

## FPackageStoreOptimizer::CreatePackageFromCookedHeader

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 250 · prototype

```
FPackageStorePackage * FPackageStoreOptimizer::CreatePackageFromCookedHeader(const FName & Name,const FIoBuffer & CookedHeaderBuffer) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950536)

<a id="sym-949853"></a>

## FPackageStoreOptimizer::CreatePackageBuffer

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 251 · prototype

```
FIoBuffer FPackageStoreOptimizer::CreatePackageBuffer(const FPackageStorePackage * Package,const FIoBuffer & CookedExportsBuffer) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950558)

<a id="sym-949854"></a>

## FPackageStoreOptimizer::CreatePackageStoreEntry

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 252 · prototype

```
FPackageStoreEntryResource FPackageStoreOptimizer::CreatePackageStoreEntry(const FPackageStorePackage * Package,const FPackageStorePackage * OptionalSegmentPackage) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950566)

<a id="sym-949855"></a>

## FPackageStoreOptimizer::CreateScriptObjectsBuffer

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 253 · prototype

```
FIoBuffer FPackageStoreOptimizer::CreateScriptObjectsBuffer() const
```

[Разбор связанной реализации](symbols-0951.md#sym-950563)

<a id="sym-949856"></a>

## FPackageStoreOptimizer::LoadScriptObjectsBuffer

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 254 · prototype

```
void FPackageStoreOptimizer::LoadScriptObjectsBuffer(const FIoBuffer & ScriptObjectsBuffer)
```

[Разбор связанной реализации](symbols-0951.md#sym-950565)

<a id="sym-949857"></a>

## FPackageStoreOptimizer::FindScriptObjects

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 256 · prototype

```
void FPackageStoreOptimizer::FindScriptObjects(TMap<FPackageObjectIndex,FScriptObjectData> & OutScriptObjectsMap)
```

[Разбор связанной реализации](symbols-0951.md#sym-950561)

<a id="sym-949858"></a>

## FPackageStoreOptimizer::AppendPathForPublicExportHash

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 257 · prototype

```
void FPackageStoreOptimizer::AppendPathForPublicExportHash(UObject * Object,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-0951.md#sym-950541)

<a id="sym-949859"></a>

## FPackageStoreOptimizer::TryGetPublicExportHash

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 258 · prototype

```
bool FPackageStoreOptimizer::TryGetPublicExportHash(FStringView PackageRelativeExportPath,uint64 & OutPublicExportHash)
```

[Разбор связанной реализации](symbols-0951.md#sym-950542)

<a id="sym-949860"></a>

## FPackageStoreOptimizer::GetPublicExportHash

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 277 · prototype

```
uint64 FPackageStoreOptimizer::GetPublicExportHash(FStringView PackageRelativeExportPath)
```

[Разбор связанной реализации](symbols-0951.md#sym-950543)

<a id="sym-949861"></a>

## FPackageStoreOptimizer::GetCellExportHash

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 279 · prototype

```
uint64 FPackageStoreOptimizer::GetCellExportHash(Verse::VUniqueString * VersePath)
```

[Разбор связанной реализации](symbols-0951.md#sym-950544)

<a id="sym-949862"></a>

## FPackageStoreOptimizer::GetCellExportHash

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 281 · prototype

```
uint64 FPackageStoreOptimizer::GetCellExportHash(FUtf8StringView VersePath)
```

[Разбор связанной реализации](symbols-0951.md#sym-950545)

<a id="sym-949863"></a>

## FPackageStoreOptimizer::LoadCookedHeader

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 282 · prototype

```
FCookedHeaderData FPackageStoreOptimizer::LoadCookedHeader(const FIoBuffer & CookedHeaderBuffer) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950537)

<a id="sym-949864"></a>

## FPackageStoreOptimizer::ResolveImport

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 283 · prototype

```
void FPackageStoreOptimizer::ResolveImport(FPackageStorePackage::FUnresolvedImport * Imports,FPackageStorePackage::FUnresolvedExport * Exports,const FObjectImport * ObjectImports,const FObjectExport * ObjectExports,const FName & PackageName,int32 LocalImportIndex) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950540)

<a id="sym-949865"></a>

## FPackageStoreOptimizer::ProcessImports

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 284 · prototype

```
void FPackageStoreOptimizer::ProcessImports(const FCookedHeaderData & CookedHeaderData,FPackageStorePackage * Package,TArray<FPackageStorePackage::FUnresolvedImport> & UnresolvedImports,TArray<FPackageStorePackage::FUnresolvedExport> & UnresolvedExports) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950546)

<a id="sym-949866"></a>

## FPackageStoreOptimizer::ResolveExport

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 285 · prototype

```
void FPackageStoreOptimizer::ResolveExport(FPackageStorePackage::FUnresolvedImport * Imports,FPackageStorePackage::FUnresolvedExport * Exports,const FObjectImport * ObjectImports,const FObjectExport * ObjectExports,const FName & PackageName,int32 LocalExportIndex) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950547)

<a id="sym-949867"></a>

## FPackageStoreOptimizer::ProcessExports

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 286 · prototype

```
void FPackageStoreOptimizer::ProcessExports(const FCookedHeaderData & CookedHeaderData,FPackageStorePackage * Package,TArray<FPackageStorePackage::FUnresolvedImport> & UnresolvedImports,TArray<FPackageStorePackage::FUnresolvedExport> & UnresolvedExports) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950548)

<a id="sym-949868"></a>

## FPackageStoreOptimizer::ProcessPreloadDependencies

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 287 · prototype

```
void FPackageStoreOptimizer::ProcessPreloadDependencies(const FCookedHeaderData & CookedHeaderData,FPackageStorePackage * Package) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950550)

<a id="sym-949869"></a>

## FPackageStoreOptimizer::ProcessDataResources

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 288 · prototype

```
void FPackageStoreOptimizer::ProcessDataResources(const FCookedHeaderData & CookedHeaderData,FPackageStorePackage * Package) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950553)

<a id="sym-949870"></a>

## FPackageStoreOptimizer::SortExportGraphNodesInLoadOrder

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 289 · prototype

```
TArray<FPackageStorePackage::FExportGraphNode * > FPackageStoreOptimizer::SortExportGraphNodesInLoadOrder(FPackageStorePackage * Package,FExportGraphEdges & Edges) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950554)

<a id="sym-949871"></a>

## FPackageStoreOptimizer::CreateExportBundle

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 290 · prototype

```
void FPackageStoreOptimizer::CreateExportBundle(FPackageStorePackage * Package) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950556)

<a id="sym-949872"></a>

## FPackageStoreOptimizer::FinalizePackageHeader

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 291 · prototype

```
void FPackageStoreOptimizer::FinalizePackageHeader(FPackageStorePackage * Package) const
```

[Разбор связанной реализации](symbols-0951.md#sym-950557)

<a id="sym-949873"></a>

## FPackageStoreOptimizer::FindScriptObjectsRecursive

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 292 · prototype

```
void FPackageStoreOptimizer::FindScriptObjectsRecursive(TMap<FPackageObjectIndex,FScriptObjectData> & OutScriptObjectsMap,FPackageObjectIndex OuterIndex,bool bOuterIsVerseVNI,UObject * Object)
```

[Разбор связанной реализации](symbols-0951.md#sym-950559)

<a id="sym-949874"></a>

## FPackageStoreOptimizer::FindScriptObjects

Source/Developer/IoStoreUtilities/Internal/PackageStoreOptimizer.h, строка 294 · prototype

```
void FPackageStoreOptimizer::FindScriptObjects()
```

[Разбор связанной реализации](symbols-0951.md#sym-950560)

<a id="sym-949875"></a>

## UE::FZenStoreHttpClient::FZenStoreHttpClient

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 42 · prototype

```
UE_API UE::FZenStoreHttpClient::FZenStoreHttpClient()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950673) · [вариант 2](symbols-0951.md#sym-950726)

<a id="sym-949876"></a>

## UE::FZenStoreHttpClient::FZenStoreHttpClient

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 43 · prototype

```
UE_API UE::FZenStoreHttpClient::FZenStoreHttpClient(FStringView HostName,uint16 Port)
```

[Разбор связанной реализации](symbols-0951.md#sym-950674)

<a id="sym-949877"></a>

## UE::FZenStoreHttpClient::FZenStoreHttpClient

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 44 · prototype

```
UE_API UE::FZenStoreHttpClient::FZenStoreHttpClient(UE::Zen::FServiceSettings && InSettings)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950675) · [вариант 2](symbols-0951.md#sym-950728)

<a id="sym-949878"></a>

## UE::FZenStoreHttpClient::~FZenStoreHttpClient

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 45 · prototype

```
UE_API UE::FZenStoreHttpClient::~FZenStoreHttpClient()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950676) · [вариант 2](symbols-0951.md#sym-950729)

<a id="sym-949879"></a>

## UE::FZenStoreHttpClient::TryCreateProject

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 47 · prototype

```
UE_API bool UE::FZenStoreHttpClient::TryCreateProject(FStringView InProjectId,FStringView InParentProjectId,FStringView InOplogId,FStringView ServerRoot,FStringView EngineRoot,FStringView ProjectRoot,FStringView ProjectFilePath)
```

[Разбор связанной реализации](symbols-0951.md#sym-950678)

<a id="sym-949880"></a>

## UE::FZenStoreHttpClient::TryCreateOplog

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 50 · prototype

```
UE_API bool UE::FZenStoreHttpClient::TryCreateOplog(FStringView InProjectId,FStringView InOplogId,FStringView InOplogLifetimeMarkerPath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950680) · [вариант 2](symbols-0951.md#sym-950732)

<a id="sym-949881"></a>

## UE::FZenStoreHttpClient::TryDeleteOplog

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 51 · prototype

```
UE_API bool UE::FZenStoreHttpClient::TryDeleteOplog(FStringView InProjectId,FStringView InOplogId)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950679) · [вариант 2](symbols-0951.md#sym-950731)

<a id="sym-949882"></a>

## UE::FZenStoreHttpClient::InitializeReadOnly

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 53 · prototype

```
UE_API void UE::FZenStoreHttpClient::InitializeReadOnly(FStringView InProjectId,FStringView InOplogId)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950681) · [вариант 2](symbols-0951.md#sym-950733)

<a id="sym-949883"></a>

## UE::FZenStoreHttpClient::IsConnected

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 55 · prototype

```
UE_API bool UE::FZenStoreHttpClient::IsConnected() const
```

[Разбор связанной реализации](symbols-0951.md#sym-950750)

<a id="sym-949884"></a>

## UE::FZenStoreHttpClient::StartBuildPass

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 57 · prototype

```
UE_API void UE::FZenStoreHttpClient::StartBuildPass()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950724) · [вариант 2](symbols-0951.md#sym-950743)

<a id="sym-949885"></a>

## UE::FZenStoreHttpClient::EndBuildPass

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 58 · prototype

```
UE_API TIoStatusOr<uint64> UE::FZenStoreHttpClient::EndBuildPass(FCbPackage OpEntry)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950725) · [вариант 2](symbols-0951.md#sym-950744)

<a id="sym-949886"></a>

## UE::FZenStoreHttpClient::AppendOp

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 60 · prototype

```
UE_API TIoStatusOr<uint64> UE::FZenStoreHttpClient::AppendOp(FCbPackage OpEntry)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950693) · [вариант 2](symbols-0951.md#sym-950745)

<a id="sym-949887"></a>

## UE::FZenStoreHttpClient::GetChunkSize

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 62 · prototype

```
UE_API TIoStatusOr<uint64> UE::FZenStoreHttpClient::GetChunkSize(const FIoChunkId & Id)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950695) · [вариант 2](symbols-0951.md#sym-950734)

<a id="sym-949888"></a>

## UE::FZenStoreHttpClient::ReadChunk

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 63 · prototype

```
UE_API TIoStatusOr<FIoBuffer> UE::FZenStoreHttpClient::ReadChunk(const FIoChunkId & Id,uint64 Offset=0,uint64 Size=~0ull)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950696) · [вариант 2](symbols-0951.md#sym-950735)

<a id="sym-949889"></a>

## UE::FZenStoreHttpClient::ReadChunk

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 64 · prototype

```
UE_API TIoStatusOr<FIoBuffer> UE::FZenStoreHttpClient::ReadChunk(const FIoHash & RawHash,uint64 Offset=0,uint64 Size=~0ull)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950697) · [вариант 2](symbols-0951.md#sym-950736)

<a id="sym-949890"></a>

## UE::FZenStoreHttpClient::ReadChunks

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 66 · prototype

```
UE_INTERNAL UE_API void UE::FZenStoreHttpClient::ReadChunks(TConstArrayView<FIoChunkId> Ids,TUniqueFunction<void (const FIoChunkId & Id,TIoStatusOr<FIoBuffer> Result)> && ChunkCallback)
```

Комментарий исходника

```
TODO: Expand API to add partial chunk requests and ModTag field
```

<a id="sym-949891"></a>

## UE::FZenStoreHttpClient::ReadChunks

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 67 · prototype

```
UE_INTERNAL UE_API void UE::FZenStoreHttpClient::ReadChunks(TConstArrayView<FIoHash> RawHashes,TUniqueFunction<void (const FIoHash & RawHash,TIoStatusOr<FIoBuffer> Result)> && ChunkCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-949892"></a>

## UE::FZenStoreHttpClient::ReadChunksAsync

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 68 · prototype

```
UE_INTERNAL UE_API void UE::FZenStoreHttpClient::ReadChunksAsync(TConstArrayView<FIoChunkId> Ids,TUniqueFunction<void (const FIoChunkId & Id,TIoStatusOr<FIoBuffer> Result)> && ChunkCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-949893"></a>

## UE::FZenStoreHttpClient::ReadChunksAsync

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 69 · prototype

```
UE_INTERNAL UE_API void UE::FZenStoreHttpClient::ReadChunksAsync(TConstArrayView<FIoHash> RawHashes,TUniqueFunction<void (const FIoHash & RawHash,TIoStatusOr<FIoBuffer> Result)> && ChunkCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-949894"></a>

## UE::FZenStoreHttpClient::ReadOpLogAttachment

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 72 · prototype

```
UE_API TIoStatusOr<FIoBuffer> UE::FZenStoreHttpClient::ReadOpLogAttachment(FStringView Id)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950711) · [вариант 2](symbols-0951.md#sym-950741)

<a id="sym-949895"></a>

## UE::FZenStoreHttpClient::GetZenServiceInstance

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 74 · function

```
const UE::Zen::FZenServiceInstance & UE::FZenStoreHttpClient::GetZenServiceInstance() const
```

Возвращает результат ZenService.GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–74

```
74 Возвращает ZenService.GetInstance()
```

<a id="sym-949896"></a>

## UE::FZenStoreHttpClient::GetZenServiceInstance

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 75 · function

```
UE::Zen::FZenServiceInstance & UE::FZenStoreHttpClient::GetZenServiceInstance()
```

Возвращает результат ZenService.GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–75

```
75 Возвращает ZenService.GetInstance()
```

<a id="sym-949897"></a>

## UE::FZenStoreHttpClient::GetProjectInfo

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 77 · prototype

```
UE_API TFuture<TIoStatusOr<FCbObject>> UE::FZenStoreHttpClient::GetProjectInfo()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950714) · [вариант 2](symbols-0951.md#sym-950746)

<a id="sym-949898"></a>

## UE::FZenStoreHttpClient::GetOplog

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 78 · prototype

```
UE_API TFuture<TIoStatusOr<FCbObject>> UE::FZenStoreHttpClient::GetOplog(bool bTrimByReferencedset=true)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950716) · [вариант 2](symbols-0951.md#sym-950747)

<a id="sym-949899"></a>

## UE::FZenStoreHttpClient::GetOplogEntries

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 79 · prototype

```
UE_API TFuture<TArray<TIoStatusOr<FCbObject>>> UE::FZenStoreHttpClient::GetOplogEntries(FStringView TargetProject,FStringView TargetOplog,TArray<FString> EntryKeys)
```

[Разбор связанной реализации](symbols-0951.md#sym-950718)

<a id="sym-949900"></a>

## UE::FZenStoreHttpClient::GetFiles

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 80 · prototype

```
UE_API TFuture<TIoStatusOr<FCbObject>> UE::FZenStoreHttpClient::GetFiles()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950720) · [вариант 2](symbols-0951.md#sym-950748)

<a id="sym-949901"></a>

## UE::FZenStoreHttpClient::GetChunkInfos

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 81 · prototype

```
UE_API TFuture<TIoStatusOr<FCbObject>> UE::FZenStoreHttpClient::GetChunkInfos()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950722) · [вариант 2](symbols-0951.md#sym-950749)

<a id="sym-949902"></a>

## UE::FZenStoreHttpClient::FindOrAddAttachmentId

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 83 · prototype

```
UE_API const UTF8CHAR * UE::FZenStoreHttpClient::FindOrAddAttachmentId(FUtf8StringView AttachmentText)
```

[Разбор связанной реализации](symbols-0951.md#sym-950751)

<a id="sym-949903"></a>

## UE::FZenStoreHttpClient::FindAttachmentId

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 84 · prototype

```
UE_API const UTF8CHAR * UE::FZenStoreHttpClient::FindAttachmentId(FUtf8StringView AttachmentText)
```

[Разбор связанной реализации](symbols-0951.md#sym-950754)

<a id="sym-949904"></a>

## UE::FZenStoreHttpClient::ReadOpLogUri

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 87 · prototype

```
TIoStatusOr<FIoBuffer> UE::FZenStoreHttpClient::ReadOpLogUri(FStringBuilderBase & ChunkUri,uint64 Offset=0,uint64 Size=~0ull)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0951.md#sym-950712) · [вариант 2](symbols-0951.md#sym-950742)

Употребления имени в той же области · [строка 728](symbols-0951.md#sym-950696) · [строка 736](symbols-0951.md#sym-950697) · [строка 905](symbols-0951.md#sym-950711)

<a id="sym-949905"></a>

## UE::FZenStoreHttpClient::Download

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 88 · prototype

```
bool UE::FZenStoreHttpClient::Download(Zen::FZenHttpRequest & Request,FStringView Uri,TArray64<uint8> * Buffer,Zen::EContentType AcceptType)
```

[Разбор связанной реализации](symbols-0951.md#sym-950682)

<a id="sym-949906"></a>

## UE::FZenStoreHttpClient::Post

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 89 · prototype

```
bool UE::FZenStoreHttpClient::Post(Zen::FZenHttpRequest & Request,FStringView Uri,FCbObjectView Obj)
```

[Разбор связанной реализации](symbols-0951.md#sym-950683)

<a id="sym-949907"></a>

## UE::FZenStoreHttpClient::Post

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 90 · prototype

```
bool UE::FZenStoreHttpClient::Post(Zen::FZenHttpRequest & Request,FStringView Uri,FMemoryView Payload)
```

[Разбор связанной реализации](symbols-0951.md#sym-950684)

<a id="sym-949908"></a>

## UE::FZenStoreHttpClient::Rpc

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 91 · prototype

```
void UE::FZenStoreHttpClient::Rpc(FAnsiStringView Uri,FCbObject RpcRequestObject,FCbPackage & OutResponse)
```

[Разбор связанной реализации](symbols-0951.md#sym-950686)

<a id="sym-949909"></a>

## UE::FZenStoreHttpClient::RpcAsync

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 92 · prototype

```
void UE::FZenStoreHttpClient::RpcAsync(FAnsiStringView Uri,FCbObject RpcRequestObject,TUniqueFunction<void (const FCbPackage & Response)> && ResponseCallback)
```

[Разбор связанной реализации](symbols-0951.md#sym-950687)

<a id="sym-949910"></a>

## UE::FZenStoreHttpClient::Delete

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 93 · prototype

```
bool UE::FZenStoreHttpClient::Delete(Zen::FZenHttpRequest & Request,FStringView Uri)
```

[Разбор связанной реализации](symbols-0951.md#sym-950690)

<a id="sym-949911"></a>

## UE::FZenStoreHttpClient::ShouldRetry

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 94 · prototype

```
bool UE::FZenStoreHttpClient::ShouldRetry(Zen::FZenHttpRequest & Request)
```

[Разбор связанной реализации](symbols-0951.md#sym-950691)

<a id="sym-949912"></a>

## UE::FZenStoreHttpClient::TryRecover

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 95 · prototype

```
bool UE::FZenStoreHttpClient::TryRecover()
```

[Разбор связанной реализации](symbols-0951.md#sym-950692)

<a id="sym-949913"></a>

## UE::FZenStoreHttpClient::SetRequestUri

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 96 · prototype

```
void UE::FZenStoreHttpClient::SetRequestUri(class IHttpRequest & Request,FAnsiStringView Path)
```

[Разбор связанной реализации](symbols-0951.md#sym-950685)

<a id="sym-949914"></a>

## UE::FZenStoreHttpClient::ReadChunks_Internal

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 99 · prototype

```
void UE::FZenStoreHttpClient::ReadChunks_Internal(TConstArrayView<T> Requests,TUniqueFunction<void (const T & Id,TIoStatusOr<FIoBuffer> Result)> && ChunkCallback)
```

[Разбор связанной реализации](symbols-0951.md#sym-950704)

<a id="sym-949915"></a>

## UE::FZenStoreHttpClient::InitCommon

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 101 · prototype

```
UE_API void UE::FZenStoreHttpClient::InitCommon()
```

[Разбор связанной реализации](symbols-0951.md#sym-950677)

<a id="sym-949916"></a>

## UE::FZenStoreHttpClient::FSaltGenerator::FSaltGenerator

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 106 · prototype

```
UE::FZenStoreHttpClient::FSaltGenerator::FSaltGenerator()
```

[Разбор связанной реализации](symbols-0951.md#sym-950672)

<a id="sym-949917"></a>

## UE::FZenStoreHttpClient::FSaltGenerator::Next

Source/Developer/IoStoreUtilities/Internal/ZenStoreHttpClient.h, строка 107 · function

```
int32_t UE::FZenStoreHttpClient::FSaltGenerator::Next()
```

AST · строки 107–111

```
109 Объявляет — const uint32_t A = ++GOpCounter;
110 Возвращает static_cast<int32_t>((A ^ (SaltBase + (A << 6) + (A >> 2))) & 0x7fffffffu)
```

<a id="sym-949918"></a>

## FCookArtifactReaderCommon::CreateFileReader

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 16 · function

```
FArchive * FCookArtifactReaderCommon::CreateFileReader(const TCHAR * Filename)
```

AST · строки 16–26

```
18 Если (IFileHandle* File = OpenRead(Filename))
20   Если (TUniquePtr<FArchive> Reader = MakeUnique<FArchiveFileReaderGeneric>(File, Filename, File->Size()))
22     Возвращает Reader.Release()
25 Возвращает nullptr
```

<a id="sym-949919"></a>

## FCookArtifactReaderCommon::IterateDirectoryRecursively

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 28 · function

```
bool FCookArtifactReaderCommon::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 28–83

```
30 Операция — class FRecurse : public IPlatformFile::FDirectoryVisitor { public: FDirectoryVisitor& Visitor; TArray<FString>& Directories; FRecurse(FDirectoryVisitor& InVisitor, TArray<FString>& InDirectories) : FDirectoryVisitor(InVisitor.DirectoryVisitorFlags) , Visitor(InVisitor) , Directories(InDirectories) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { bool bResult = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, bIsDirectory); if (bResult && bIsDirectory) { Directories.Emplace(FilenameOrDirectory); } return bResult; } }
52 Объявляет — TArray<FString> DirectoriesToVisit;
53 Вызывает DirectoriesToVisit.Add(Directory)
55 Объявляет — constexpr int32 MinBatchSize = 1;
56 Объявляет — const EParallelForFlags ParallelForFlags = FTaskGraphInterface::IsRunning() && Visitor.IsThreadSafe() ? EParallelForFlags::Unbalanced : EParallelForFlags::ForceSingleThread;
58 Объявляет — std::atomic<bool> bResult{true};
59 Объявляет — TArray<TArray<FString>> DirectoriesToVisitNext;
60 Цикл с условием — while (bResult && DirectoriesToVisit.Num() > 0)
62   Вызывает ParallelForWithTaskContext(TEXT("IterateDirectoryRecursively.PF"), DirectoriesToVisitNext, DirectoriesToVisit.Num(), MinBatchSize, [this, &Visitor, &DirectoriesToVisit, &bResult](TArray<FString>& Directories, int32 Index) { FRecurse Recurse(Visitor, Directories); if (bResult.load(std::memory_order_relaxed) && !IterateDirectory(*DirectoriesToVisit[Index], Recurse)) { bResult.store(false, std::memory_order_relaxed); } }, ParallelForFlags)
75   Вызывает DirectoriesToVisit.Reset(Algo::TransformAccumulate(DirectoriesToVisitNext, &TArray<FString>::Num, 0))
76   Перебор — for (TArray<FString>& Directories : DirectoriesToVisitNext)
78     Вызывает DirectoriesToVisit.Append(MoveTemp(Directories))
82 Возвращает bResult
```

<a id="sym-949920"></a>

## FCookArtifactReaderCommon::IterateDirectoryRecursively::FRecurse::FRecurse

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 35 · function

```
FCookArtifactReaderCommon::IterateDirectoryRecursively::FRecurse::FRecurse(FDirectoryVisitor & InVisitor,TArray<FString> & InDirectories)
```

AST · строки 35–40

```
36 Инициализирует — : FDirectoryVisitor(InVisitor.DirectoryVisitorFlags) , Visitor(InVisitor) , Directories(InDirectories)
39 Пустое тело функции.
```

<a id="sym-949921"></a>

## FCookArtifactReaderCommon::IterateDirectoryRecursively::FRecurse::Visit

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 41 · function

```
bool FCookArtifactReaderCommon::IterateDirectoryRecursively::FRecurse::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 41–49

```
43 Объявляет — bool bResult = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, bIsDirectory);
44 Если (bResult && bIsDirectory)
46   Вызывает Directories.Emplace(FilenameOrDirectory)
48 Возвращает bResult
```

<a id="sym-949922"></a>

## FCookArtifactReaderCommon::IterateDirectoryRecursively::__anonad40a43b0102

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 67 · function

```
FCookArtifactReaderCommon::IterateDirectoryRecursively::__anonad40a43b0102(TArray<FString>& Directories, int32 Index)
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [this, &Visitor, &DirectoriesToVisit, &bResult]
68 Объявляет — FRecurse Recurse(Visitor, Directories);
69 Если (bResult.load(std::memory_order_relaxed) && !IterateDirectory(*DirectoriesToVisit[Index], Recurse))
71   Вызывает bResult.store(false, std::memory_order_relaxed)
```

<a id="sym-949923"></a>

## CookArtifactReaderImpl::FFileMatch::FFileMatch

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 96 · function

```
CookArtifactReaderImpl::FFileMatch::FFileMatch(TArray<FString> & InResult,const FString & InWildCard,bool bInFiles,bool bInDirectories,bool bInStoreFullPath=false)
```

AST · строки 96–104

```
97 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , Result(InResult) , WildCard(InWildCard) , bFiles(bInFiles) , bDirectories(bInDirectories) , bStoreFullPath(bInStoreFullPath)
103 Пустое тело функции.
```

<a id="sym-949924"></a>

## CookArtifactReaderImpl::FFileMatch::ShouldVisitLeafPathname

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 106 · function

```
bool CookArtifactReaderImpl::FFileMatch::ShouldVisitLeafPathname(FStringView LeafFilename)
```

AST · строки 106–109

```
108 Возвращает FString(LeafFilename).MatchesWildcard(WildCard)
```

<a id="sym-949925"></a>

## CookArtifactReaderImpl::FFileMatch::Visit

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 111 · function

```
bool CookArtifactReaderImpl::FFileMatch::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 111–125

```
113 Если ((bIsDirectory && bDirectories) || (!bIsDirectory && bFiles))
115   Объявляет — FString Filename = FPaths::GetCleanFilename(FilenameOrDirectory);
116   Если (ensureMsgf(ShouldVisitLeafPathname(Filename), TEXT("PlatformFile.IterateDirectory needs to call ShouldVisitLeafFilename before calling Visit.")))
119     Объявляет — FString FullPath = bStoreFullPath ? FString(FilenameOrDirectory) : MoveTemp(Filename);
120     Объявляет — FWriteScopeLock ScopeLock(ResultLock);
121     Вызывает Result.Add(MoveTemp(FullPath))
124 Возвращает true
```

<a id="sym-949926"></a>

## FCookArtifactReaderCommon::FindFiles

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 129 · function

```
void FCookArtifactReaderCommon::FindFiles(TArray<FString> & Result,const TCHAR * InFilename,bool Files,bool Directories)
```

AST · строки 129–137

```
131 Объявляет — FString Filename( InFilename );
132 Вызывает FPaths::NormalizeFilename( Filename )
133 Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(Filename);
134 Объявляет — const bool bFindAllFiles = CleanFilename == TEXT("*") || CleanFilename == TEXT("*.*");
135 Объявляет — CookArtifactReaderImpl::FFileMatch FileMatch( Result, bFindAllFiles ? TEXT("*") : CleanFilename, Files, Directories );
136 Вызывает IterateDirectory( *FPaths::GetPath(Filename), FileMatch )
```

<a id="sym-949927"></a>

## FCookArtifactReaderCommon::FindFiles

Source/Developer/IoStoreUtilities/Private/CookArtifactReaderCommon.cpp, строка 139 · function

```
void FCookArtifactReaderCommon::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 139–174

```
141 Если (!Directory)
143   Завершает вызов без значения
146 Объявляет — FString RootDir(Directory);
147 Объявляет — FString ExtStr = (FileExtension != nullptr) ? FString(FileExtension) : "";
150 Если (RootDir.Len() < 1)
152   Завершает вызов без значения
155 Вызывает FPaths::NormalizeDirectoryName(RootDir)
158 Если (!ExtStr.Contains(TEXT("*")))
160   Если (ExtStr == "")
162     Записывает в ExtStr значение "*.*"
164   Иначе
167     Записывает в ExtStr значение (ExtStr.Left(1) == ".") ? "*" + ExtStr : "*." + ExtStr
172 Объявляет — FString FinalPath = RootDir + "/" + ExtStr;
173 Вызывает FindFiles(FoundFiles, *FinalPath, true, false)
```

<a id="sym-949928"></a>

## LoadAssetRegistry

Source/Developer/IoStoreUtilities/Private/CookMetadataFiles.cpp, строка 20 · function

```
uint64 LoadAssetRegistry(FCookedPackageStore * InPackageStore,const FString & InAssetRegistryFileName,FIoChunkId InAssetRegistryChunkId,FAssetRegistryState & OutAssetRegistry)
```

AST · строки 20–58

```
22 Объявляет — FAssetRegistryVersion::Type Version;
23 Объявляет — FAssetRegistryLoadOptions Options(UE::AssetRegistry::ESerializationTarget::ForDevelopment);
25 Если (InPackageStore && InPackageStore->HasZenStoreClient() && InAssetRegistryChunkId.IsValid())
27   Объявляет — FIoBuffer Buffer;
28   Записывает в Buffer значение InPackageStore->ReadChunk(InAssetRegistryChunkId).ConsumeValueOrDie()
29   Объявляет — uint64 DevArHash = UE::Cook::FCookMetadataState::ComputeHashOfDevelopmentAssetRegistry(Buffer.GetView());
31   Объявляет — FLargeMemoryReader MemoryReader(Buffer.GetData(), Buffer.GetSize());
32   Если (OutAssetRegistry.Load(MemoryReader, Options, &Version))
34     Возвращает DevArHash
37 Иначе
39   Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InAssetRegistryFileName));
40   Если (FileReader)
42     Объявляет — TArray64<uint8> Data;
43     Вызывает Data.SetNumUninitialized(FileReader->TotalSize())
44     Вызывает FileReader->Serialize(Data.GetData(), Data.Num())
45     Вызывает check(!FileReader->IsError())
47     Объявляет — uint64 DevArHash = UE::Cook::FCookMetadataState::ComputeHashOfDevelopmentAssetRegistry(MakeMemoryView(Data));
49     Объявляет — FLargeMemoryReader MemoryReader(Data.GetData(), Data.Num());
50     Если (OutAssetRegistry.Load(MemoryReader, Options, &Version))
52       Возвращает DevArHash
57 Возвращает 0
```

<a id="sym-949929"></a>

## FindAndLoadMetadataFiles

Source/Developer/IoStoreUtilities/Private/CookMetadataFiles.cpp, строка 60 · function

```
ECookMetadataFiles FindAndLoadMetadataFiles(FCookedPackageStore * InPackageStore,const FString & InCookedDir,ECookMetadataFiles InRequiredFiles,FAssetRegistryState & OutAssetRegistry,FString * OutAssetRegistryFileName,UE::Cook::FCookMetadataState * OutCookMetadata,FString * OutCookMetadataFileName)
```

AST · строки 60–235

```
66 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadingAssetRegistry)
69 Объявляет — TArray<FString> PossibleAssetRegistryFiles;
70 Вызывает IFileManager::Get().FindFilesRecursive(PossibleAssetRegistryFiles, *InCookedDir, GetDevelopmentAssetRegistryFilename(), true, false)
72 Если (PossibleAssetRegistryFiles.Num() > 1)
74   Вызывает UE_LOGF(LogIoStore, Warning, "Found multiple possible development asset registries:")
75   Перебор — for (FString& Filename : PossibleAssetRegistryFiles)
77     Вызывает UE_LOGF(LogIoStore, Warning, "    %ls", *Filename)
81 Объявляет — FIoChunkId AssetRegistryChunkId = FIoChunkId::InvalidChunkId;
82 Если ((PossibleAssetRegistryFiles.Num() == 0) && InPackageStore)
84   Если (UE::FZenStoreHttpClient* ZenStoreClient = InPackageStore->GetZenStoreClient())
86     Объявляет — TIoStatusOr<FCbObject> ProjectInfoStatus = ZenStoreClient->GetProjectInfo().Get();
87     Если (ProjectInfoStatus.IsOk())
89       Объявляет — FCbObject ProjectInfo = ProjectInfoStatus.ConsumeValueOrDie();
90       Объявляет — FString ProjectFile(ProjectInfo["projectfile"].AsString());
91       Объявляет — FString ProjectName = FPaths::GetBaseFilename(ProjectFile);
92       Если (!ProjectName.IsEmpty())
94         Объявляет — FString CandidateAssetRegistryFilename = FPaths::Combine(InCookedDir, ProjectName, "Metadata", GetDevelopmentAssetRegistryFilename());
95         Вызывает FPaths::NormalizeFilename(CandidateAssetRegistryFilename)
96         Записывает в AssetRegistryChunkId значение InPackageStore->GetChunkIdFromFileName(CandidateAssetRegistryFilename)
97         Если (AssetRegistryChunkId.IsValid())
99           Вызывает PossibleAssetRegistryFiles.Add(MoveTemp(CandidateAssetRegistryFilename))
106 Если (PossibleAssetRegistryFiles.Num() == 0)
108   Если (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::AssetRegistry))
110     Вызывает UE_LOGF(LogIoStore, Error, "No development asset registry file found!")
112   Иначе
114     Вызывает UE_LOGF(LogIoStore, Display, "No development asset registry file found!")
116   Возвращает ECookMetadataFiles::None
119 Вызывает FPaths::NormalizeFilename(PossibleAssetRegistryFiles[0])
121 Вызывает UE_LOGF(LogIoStore, Display, "Using input asset registry: %ls", *PossibleAssetRegistryFiles[0])
122 Объявляет — uint64 LoadedDevArHash = LoadAssetRegistry(InPackageStore, PossibleAssetRegistryFiles[0], AssetRegistryChunkId, OutAssetRegistry);
124 Если (LoadedDevArHash == 0)
126   Возвращает ECookMetadataFiles::None
130 Объявляет — ECookMetadataFiles ResultFiles = ECookMetadataFiles::AssetRegistry;
132 Если (OutCookMetadata)
135   Объявляет — FString CookMetadataFileName = FPaths::GetPath(PossibleAssetRegistryFiles[0]) / UE::Cook::GetCookMetadataFilename();
137   Объявляет — auto ValidateAndOutputCookMetadata = [InRequiredFiles, LoadedDevArHash, &CookMetadataFileName, &OutCookMetadata, &OutCookMetadataFileName, &ResultFiles]() { if (OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHash() != LoadedDevArHash && OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHashPostWriteback() != LoadedDevArHash) // during testing we can repeat stage after cook so we might have already edited it. { if (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::CookMetadata)) { UE_LOGF(LogIoStore, Error, "Cook metadata file mismatch: Hash of associated development asset registry does not match. [%ls] %llx vs %llx (%llx post writeback)", *CookMetadataFileName, LoadedDevArHash, OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHash(), OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHashPostWriteback()); return false; } else { UE_LOGF(LogIoStore, Display, "Cook metadata file mismatch: Hash of associated development asset registry does not match. [%ls] %llx vs %llx (%llx post writeback)", *CookMetadataFileName, LoadedDevArHash, OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHash(), OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHashPostWriteback()); OutCookMetadata->Reset(); } } else { EnumAddFlags(ResultFiles, ECookMetadataFiles::CookMetadata); if (OutCookMetadataFileName) { *OutCookMetadataFileName = MoveTemp(CookMetadataFileName); } } return true; };
169   Если (InPackageStore && InPackageStore->HasZenStoreClient() && AssetRegistryChunkId.IsValid())
171     Объявляет — FIoChunkId CookMetadataChunkId = InPackageStore->GetChunkIdFromFileName(CookMetadataFileName);
172     Если (!CookMetadataChunkId.IsValid())
174       Вызывает UE_LOGF(LogIoStore, Error, "Failed to find cook metadata file - chunk missing from package store. [%ls]", *CookMetadataFileName)
175       Если (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::CookMetadata))
177         Возвращает ECookMetadataFiles::None
181     Объявляет — FIoBuffer Buffer;
182     Записывает в Buffer значение InPackageStore->ReadChunk(CookMetadataChunkId).ConsumeValueOrDie()
184     Объявляет — FLargeMemoryReader MemoryReader(Buffer.GetData(), Buffer.GetSize());
185     Если (!OutCookMetadata->Serialize(MemoryReader))
187       Вызывает UE_LOGF(LogIoStore, Error, "Failed to deserialize cook metadata from package store (%ls)", *CookMetadataFileName)
188       Если (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::CookMetadata))
190         Возвращает ECookMetadataFiles::None
193     Иначе
193       Если (!ValidateAndOutputCookMetadata())
195         Возвращает ECookMetadataFiles::None
198   Иначе
198     Если (IFileManager::Get().FileExists(*CookMetadataFileName))
200       Если (!OutCookMetadata->ReadFromFile(CookMetadataFileName))
202         Вызывает UE_LOGF(LogIoStore, Error, "Failed to deserialize cook metadata file - invalid data. [%ls]", *CookMetadataFileName)
203         Если (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::CookMetadata))
205           Возвращает ECookMetadataFiles::None
208       Иначе
208         Если (!ValidateAndOutputCookMetadata())
210           Возвращает ECookMetadataFiles::None
213     Иначе
215       Если (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::CookMetadata))
217         Вызывает UE_LOGF(LogIoStore, Error, "Failed to open and read cook metadata file %ls", *CookMetadataFileName)
218         Возвращает ECookMetadataFiles::None
221       Вызывает UE_LOGF(LogIoStore, Display, "No cook metadata file found, checked %ls", *CookMetadataFileName)
222       Если (OutCookMetadataFileName)
224         Записывает в *OutCookMetadataFileName значение FString("")
230 Если (OutAssetRegistryFileName)
232   Записывает в *OutAssetRegistryFileName значение MoveTemp(PossibleAssetRegistryFiles[0])
234 Возвращает ResultFiles
```

<a id="sym-949930"></a>

## FindAndLoadMetadataFiles::__anona50730c50102

Source/Developer/IoStoreUtilities/Private/CookMetadataFiles.cpp, строка 138 · function

```
FindAndLoadMetadataFiles::__anona50730c50102()
```

Лямбда AST · строки 138–167

```
137 Захват лямбды — [InRequiredFiles, LoadedDevArHash, &CookMetadataFileName, &OutCookMetadata, &OutCookMetadataFileName, &ResultFiles]
140 Если (OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHash() != LoadedDevArHash && OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHashPostWriteback() != LoadedDevArHash)
143   Если (EnumHasAnyFlags(InRequiredFiles, ECookMetadataFiles::CookMetadata))
145     Вызывает UE_LOGF(LogIoStore, Error, "Cook metadata file mismatch: Hash of associated development asset registry does not match. [%ls] %llx vs %llx (%llx post writeback)", *CookMetadataFileName, LoadedDevArHash, OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHash(), OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHashPostWriteback())
148     Возвращает false
150   Иначе
152     Вызывает UE_LOGF(LogIoStore, Display, "Cook metadata file mismatch: Hash of associated development asset registry does not match. [%ls] %llx vs %llx (%llx post writeback)", *CookMetadataFileName, LoadedDevArHash, OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHash(), OutCookMetadata->GetAssociatedDevelopmentAssetRegistryHashPostWriteback())
155     Вызывает OutCookMetadata->Reset()
158 Иначе
160   Вызывает EnumAddFlags(ResultFiles, ECookMetadataFiles::CookMetadata)
161   Если (OutCookMetadataFileName)
163     Записывает в *OutCookMetadataFileName значение MoveTemp(CookMetadataFileName)
166 Возвращает true
```

<a id="sym-949931"></a>

## ENUM_CLASS_FLAGS

Source/Developer/IoStoreUtilities/Private/CookMetadataFiles.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(ECookMetadataFiles)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-949932"></a>

## FindAndLoadMetadataFiles

Source/Developer/IoStoreUtilities/Private/CookMetadataFiles.h, строка 21 · prototype

```
ECookMetadataFiles FindAndLoadMetadataFiles(FCookedPackageStore * InPackageStore,const FString & InCookedDir,ECookMetadataFiles InRequiredFiles,FAssetRegistryState & OutAssetRegistry,FString * OutAssetRegistryFileName,UE::Cook::FCookMetadataState * OutCookMetadata,FString * OutCookMetadataFileName)
```

[Разбор связанной реализации](symbols-0950.md#sym-949929)

<a id="sym-949933"></a>

## FCookedPackageStore::FCookedPackageStore

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 19 · function

```
FCookedPackageStore::FCookedPackageStore(FStringView InCookedDir)
```

AST · строки 19–22

```
20 Инициализирует — : CookedDir(InCookedDir)
21 Пустое тело функции.
```

<a id="sym-949934"></a>

## FCookedPackageStore::LoadManifest

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 24 · function

```
FIoStatus FCookedPackageStore::LoadManifest(const TCHAR * ManifestFilename)
```

AST · строки 24–74

```
26 Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(LoadCookedPackageStoreManifest)
27 Объявляет — double StartTime = FPlatformTime::Seconds();
29 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(ManifestFilename));
30 Если (!Ar)
32   Возвращает FIoStatus(EIoErrorCode::NotFound)
34 Объявляет — FCbObject ManifestObject = LoadCompactBinary(*Ar).AsObject();
35 Объявляет — FCbObject OplogObject;
36 Если (FCbFieldView ZenServerField = ManifestObject["zenserver"])
38   Объявляет — FString ProjectId = FString(ZenServerField["projectid"].AsString());
39   Объявляет — FString OplogId = FString(ZenServerField["oplogid"].AsString());
41   Объявляет — UE::Zen::FServiceSettings ZenServiceSettings;
42   Если (ZenServiceSettings.ReadFromCompactBinary(ZenServerField["settings"]))
44     Записывает в ZenStoreClient значение MakeUnique<UE::FZenStoreHttpClient>(MoveTemp(ZenServiceSettings))
46   Иначе
48     Записывает в ZenStoreClient значение MakeUnique<UE::FZenStoreHttpClient>()
50   Вызывает ZenStoreClient->InitializeReadOnly(ProjectId, OplogId)
52   Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(FetchOplog)
53   Объявляет — TIoStatusOr<FCbObject> OplogStatus = ZenStoreClient->GetOplog().Get();
54   Если (!OplogStatus.IsOk())
56     Возвращает OplogStatus.Status()
58   Записывает в OplogObject значение OplogStatus.ConsumeValueOrDie()
61 Иначе
63   Записывает в OplogObject значение ManifestObject["oplog"].AsObject()
65 Вызывает UE_LOGF(LogIoStore, Display, "Fetched %lld oplog items from %ls in %.2lf seconds", OplogObject["entries"].AsArrayView().Num(), HasZenStoreClient() ? TEXT("Zen") : TEXT("Manifest"), FPlatformTime::Seconds() - StartTime)
70 Вызывает ParseOplog(OplogObject)
71 Вызывает LoadChunkHashes()
73 Возвращает FIoStatus::Ok
```

<a id="sym-949935"></a>

## FCookedPackageStore::LoadProjectStore

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 76 · function

```
FIoStatus FCookedPackageStore::LoadProjectStore(const TCHAR * ProjectStoreFilename)
```

AST · строки 76–125

```
78 Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(LoadCookedProjectStore)
79 Объявляет — double StartTime = FPlatformTime::Seconds();
81 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(ProjectStoreFilename));
82 Если (!Ar)
84   Возвращает FIoStatus(EIoErrorCode::NotFound)
87 Объявляет — TSharedPtr<FJsonObject> ProjectStoreObject;
88 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> Reader = TJsonReaderFactory<UTF8CHAR>::Create(Ar.Get());
89 Если (FJsonSerializer::Deserialize(Reader, ProjectStoreObject) && ProjectStoreObject.IsValid())
91   Объявляет — const TSharedPtr<FJsonObject>* ZenServerObjectPtr = nullptr;
92   Если (ProjectStoreObject->TryGetObjectField(TEXT("zenserver"), ZenServerObjectPtr) && (ZenServerObjectPtr != nullptr))
94     Объявляет — FString ProjectId;
95     Объявляет — FString OplogId;
97     Объявляет — const TSharedPtr<FJsonObject>& ZenServerObject = *ZenServerObjectPtr;
98     Если (ZenServerObject->TryGetStringField(TEXT("projectid"), ProjectId) && !ProjectId.IsEmpty() && ZenServerObject->TryGetStringField(TEXT("oplogid"), OplogId) && !OplogId.IsEmpty())
101       Записывает в ZenStoreClient значение MakeUnique<UE::FZenStoreHttpClient>()
102       Вызывает ZenStoreClient->InitializeReadOnly(ProjectId, OplogId)
104       Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(FetchOplog)
105       Объявляет — TIoStatusOr<FCbObject> OplogStatus = ZenStoreClient->GetOplog().Get();
106       Если (!OplogStatus.IsOk())
108         Возвращает OplogStatus.Status()
110       Объявляет — FCbObject OplogObject = OplogStatus.ConsumeValueOrDie();
112       Вызывает UE_LOGF(LogIoStore, Display, "Fetched %lld oplog items from Zen in %.2lf seconds", OplogObject["entries"].AsArrayView().Num(), FPlatformTime::Seconds() - StartTime)
116       Вызывает ParseOplog(OplogObject)
117       Вызывает LoadChunkHashes()
119       Возвращает FIoStatus::Ok
124 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-949936"></a>

## FCookedPackageStore::ParseOplog

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 127 · function

```
void FCookedPackageStore::ParseOplog(FCbObject & OplogObject)
```

AST · строки 127–222

```
129 Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(ParseOplog)
130 Объявляет — double StartTime = FPlatformTime::Seconds();
132 Объявляет — const FCbArrayView EntriesArray = OplogObject["entries"].AsArrayView();
133 Объявляет — const int32 EstimatedChunksCount = 3 * EntriesArray.Num();
134 Вызывает ChunkInfoMap.Reserve(EstimatedChunksCount)
135 Вызывает FilenameToChunkIdMap.Reserve(EstimatedChunksCount)
136 Вызывает PackageIdToEntry.Reserve(EntriesArray.Num())
137 Перебор — for (FCbFieldView& OplogEntry : EntriesArray)
139   Объявляет — FCbObjectView OplogObj = OplogEntry.AsObjectView();
140   Объявляет — FPackageStoreEntryResource PackageStoreEntry = FPackageStoreEntryResource::FromCbObject(OplogObj["packagestoreentry"].AsObjectView());
142   Объявляет — auto AddChunksFromOplog = [this, &OplogEntry, &PackageStoreEntry](const char* Field) { for (FCbFieldView& ChunkEntry : OplogEntry[Field].AsArrayView()) { FCbObjectView ChunkObj = ChunkEntry.AsObjectView(); FIoChunkId ChunkId; ChunkId.Set(ChunkObj["id"].AsObjectId().GetView()); if (ChunkId.IsValid()) { FChunkInfo& ChunkInfo = ChunkInfoMap.Add(ChunkId); ChunkInfo.ChunkId = ChunkId; ChunkInfo.PackageName = PackageStoreEntry.PackageName; if (ChunkObj["filename"]) { TStringBuilder<1024> RelativeFilename; RelativeFilename.Append(ChunkObj["filename"].AsString()); ChunkInfo.RelativeFileName = RelativeFilename; TStringBuilder<1024> PathBuilder; FPathViews::AppendPath(PathBuilder, CookedDir); FPathViews::AppendPath(PathBuilder, RelativeFilename); FPathViews::NormalizeFilename(PathBuilder); FilenameToChunkIdMap.Add(*PathBuilder, ChunkId); } else if (ChunkObj["clientpath"]) { TStringBuilder<1024> RelativeFilename; FUtf8StringView ClientPathView = ChunkObj["clientpath"].AsString(); if (ClientPathView.StartsWith("/{project}/")) { if (!FPaths::IsProjectFilePathSet()) { RelativeFilename.Append(ClientPathView); UE_LOGF(LogIoStore, Warning, "Project relative path could not be remapped because project file path is unset (possibly due to not specifying uproject path as first argument). %ls", RelativeFilename.ToString()); } else { RelativeFilename.Append(FPathViews::GetBaseFilename(FPaths::GetProjectFilePath())); RelativeFilename.AppendChar('/'); RelativeFilename.Append(ClientPathView.RightChop(11)); } } else if (ClientPathView.StartsWith("/{engine}/")) { RelativeFilename.Append(TEXT("Engine/")); RelativeFilename.Append(ClientPathView.RightChop(10)); } else { RelativeFilename.Append(ClientPathView); } ChunkInfo.RelativeFileName = RelativeFilename; TStringBuilder<1024> PathBuilder; FPathViews::AppendPath(PathBuilder, CookedDir); FPathViews::AppendPath(PathBuilder, RelativeFilename); FPathViews::NormalizeFilename(PathBuilder); FilenameToChunkIdMap.Add(*PathBuilder, ChunkId); } const FCbArrayView RegionsArray = ChunkObj["fileregions"].AsArrayView(); ChunkInfo.FileRegions.Reserve(RegionsArray.Num()); for (FCbFieldView RegionObj : RegionsArray) { FFileRegion& Region = ChunkInfo.FileRegions.AddDefaulted_GetRef(); FFileRegion::LoadFromCompactBinary(RegionObj, Region); } } } };
211   Вызывает AddChunksFromOplog("packagedata")
212   Вызывает AddChunksFromOplog("bulkdata")
213   Вызывает AddChunksFromOplog("files")
215   Вызывает PackageIdToEntry.Add(PackageStoreEntry.GetPackageId(), MoveTemp(PackageStoreEntry))
218 Вызывает UE_LOGF(LogIoStore, Display, "Parsed %lld oplog items %.2lf seconds, %d chunks", EntriesArray.Num(), FPlatformTime::Seconds() - StartTime, ChunkInfoMap.Num())
```

<a id="sym-949937"></a>

## FCookedPackageStore::ParseOplog::__anon8a1b75330102

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 143 · function

```
FCookedPackageStore::ParseOplog::__anon8a1b75330102(const char* Field)
```

Лямбда AST · строки 143–209

```
142 Захват лямбды — [this, &OplogEntry, &PackageStoreEntry]
144 Перебор — for (FCbFieldView& ChunkEntry : OplogEntry[Field].AsArrayView())
146   Объявляет — FCbObjectView ChunkObj = ChunkEntry.AsObjectView();
147   Объявляет — FIoChunkId ChunkId;
148   Вызывает ChunkId.Set(ChunkObj["id"].AsObjectId().GetView())
149   Если (ChunkId.IsValid())
151     Объявляет — FChunkInfo& ChunkInfo = ChunkInfoMap.Add(ChunkId);
152     Записывает в ChunkInfo.ChunkId значение ChunkId
153     Записывает в ChunkInfo.PackageName значение PackageStoreEntry.PackageName
154     Если (ChunkObj["filename"])
156       Объявляет — TStringBuilder<1024> RelativeFilename;
157       Вызывает RelativeFilename.Append(ChunkObj["filename"].AsString())
158       Записывает в ChunkInfo.RelativeFileName значение RelativeFilename
159       Объявляет — TStringBuilder<1024> PathBuilder;
160       Вызывает FPathViews::AppendPath(PathBuilder, CookedDir)
161       Вызывает FPathViews::AppendPath(PathBuilder, RelativeFilename)
162       Вызывает FPathViews::NormalizeFilename(PathBuilder)
163       Вызывает FilenameToChunkIdMap.Add(*PathBuilder, ChunkId)
165     Иначе
165       Если (ChunkObj["clientpath"])
167         Объявляет — TStringBuilder<1024> RelativeFilename;
168         Объявляет — FUtf8StringView ClientPathView = ChunkObj["clientpath"].AsString();
169         Если (ClientPathView.StartsWith("/{project}/"))
171           Если (!FPaths::IsProjectFilePathSet())
173             Вызывает RelativeFilename.Append(ClientPathView)
174             Вызывает UE_LOGF(LogIoStore, Warning, "Project relative path could not be remapped because project file path is unset (possibly due to not specifying uproject path as first argument). %ls", RelativeFilename.ToString())
176           Иначе
178             Вызывает RelativeFilename.Append(FPathViews::GetBaseFilename(FPaths::GetProjectFilePath()))
179             Вызывает RelativeFilename.AppendChar('/')
180             Вызывает RelativeFilename.Append(ClientPathView.RightChop(11))
183         Иначе
183           Если (ClientPathView.StartsWith("/{engine}/"))
185             Вызывает RelativeFilename.Append(TEXT("Engine/"))
186             Вызывает RelativeFilename.Append(ClientPathView.RightChop(10))
188           Иначе
190             Вызывает RelativeFilename.Append(ClientPathView)
192         Записывает в ChunkInfo.RelativeFileName значение RelativeFilename
193         Объявляет — TStringBuilder<1024> PathBuilder;
194         Вызывает FPathViews::AppendPath(PathBuilder, CookedDir)
195         Вызывает FPathViews::AppendPath(PathBuilder, RelativeFilename)
196         Вызывает FPathViews::NormalizeFilename(PathBuilder)
197         Вызывает FilenameToChunkIdMap.Add(*PathBuilder, ChunkId)
200     Объявляет — const FCbArrayView RegionsArray = ChunkObj["fileregions"].AsArrayView();
201     Вызывает ChunkInfo.FileRegions.Reserve(RegionsArray.Num())
202     Перебор — for (FCbFieldView RegionObj : RegionsArray)
204       Объявляет — FFileRegion& Region = ChunkInfo.FileRegions.AddDefaulted_GetRef();
205       Вызывает FFileRegion::LoadFromCompactBinary(RegionObj, Region)
```

<a id="sym-949938"></a>

## FCookedPackageStore::LoadChunkHashes

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 224 · function

```
FIoStatus FCookedPackageStore::LoadChunkHashes()
```

AST · строки 224–306

```
226 Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(LoadChunkHashes)
227 Объявляет — double StartLoadTime = FPlatformTime::Seconds();
228 Объявляет — double StartUpdateTime = StartLoadTime;
230 Объявляет — uint32 LoadedHashCount = 0;
231 Объявляет — uint32 UpdatedHashCount = 0;
233 Если (HasZenStoreClient())
235   Объявляет — FCbObject ChunksObj;
237   Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(GetChunkInfos)
238   Объявляет — TIoStatusOr<FCbObject> Chunks = ZenStoreClient->GetChunkInfos().Get();
239   Если (!Chunks.IsOk())
241     Возвращает Chunks.Status()
243   Записывает в ChunksObj значение Chunks.ConsumeValueOrDie()
246   Записывает в StartUpdateTime значение FPlatformTime::Seconds()
248   Вызывает COOKEDPACKAGESTORE_CPU_SCOPE(ParseChunkInfos)
249   Перебор — for (FCbField& ChunkEntry : ChunksObj["chunkinfos"])
251     Объявляет — FCbObject ChunkObj = ChunkEntry.AsObject();
252     Объявляет — FIoChunkId ChunkId;
253     Если (!LoadFromCompactBinary(ChunkObj["id"], ChunkId))
255       Вызывает UE_LOGF(LogIoStore, Warning, "Received invalid chunk id, skipping.")
256       Переходит к следующей итерации — continue;
258     Если (FChunkInfo* FindChunkInfo = ChunkInfoMap.Find(ChunkId); FindChunkInfo != nullptr)
260       Записывает в FindChunkInfo->ChunkHash значение ChunkObj["rawhash"].AsHash()
261       Записывает в FindChunkInfo->ChunkSize значение ChunkObj["rawsize"].AsUInt64()
262       Операция — ++UpdatedHashCount
264     Операция — ++LoadedHashCount
267 Иначе
269   Объявляет — FAssetRegistryState AssetRegistry;
270   Если (FindAndLoadMetadataFiles(this, CookedDir, ECookMetadataFiles::None, AssetRegistry, nullptr, nullptr, nullptr) == ECookMetadataFiles::None)
272     Возвращает FIoStatus(EIoErrorCode::NotFound)
275   Записывает в StartUpdateTime значение FPlatformTime::Seconds()
277   Объявляет — const TMap<FName, const FAssetPackageData*>& Packages = AssetRegistry.GetAssetPackageDataMap();
278   Перебор — for (auto PackageIter : Packages)
280     Перебор — for (const TPair<FIoChunkId, FIoHash>& HashIter : PackageIter.Value->ChunkHashes)
284       Если (HashIter.Key.GetChunkType() == EIoChunkType::BulkData || HashIter.Key.GetChunkType() == EIoChunkType::OptionalBulkData)
287         Если (FChunkInfo* FindChunkInfo = ChunkInfoMap.Find(HashIter.Key); FindChunkInfo != nullptr)
289           Записывает в FindChunkInfo->ChunkHash значение HashIter.Value
290           Операция — ++UpdatedHashCount
292         Операция — ++LoadedHashCount
298 Вызывает UE_LOGF(LogIoStore, Display, "Loaded %u chunk hashes from %ls in %.2lf seconds, %d hashes updated in %.2lf seconds", LoadedHashCount, HasZenStoreClient() ? TEXT("Zen") : TEXT("AssetRegistry"), StartUpdateTime - StartLoadTime, UpdatedHashCount, FPlatformTime::Seconds() - StartUpdateTime)
305 Возвращает FIoStatus::Ok
```

<a id="sym-949939"></a>

## FCookedPackageStore::GetChunkIdFromFileName

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 308 · function

```
FIoChunkId FCookedPackageStore::GetChunkIdFromFileName(const FString & Filename) const
```

Возвращает результат FilenameToChunkIdMap.FindRef с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает FilenameToChunkIdMap.FindRef(Filename)
```

<a id="sym-949940"></a>

## FCookedPackageStore::GetChunkInfoFromChunkId

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 313 · function

```
const FCookedPackageStore::FChunkInfo * FCookedPackageStore::GetChunkInfoFromChunkId(const FIoChunkId & ChunkId) const
```

Возвращает результат ChunkInfoMap.Find с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает ChunkInfoMap.Find(ChunkId)
```

<a id="sym-949941"></a>

## FCookedPackageStore::GetChunkInfoFromFileName

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 318 · function

```
const FCookedPackageStore::FChunkInfo * FCookedPackageStore::GetChunkInfoFromFileName(const FString & Filename) const
```

AST · строки 318–322

```
320 Объявляет — FIoChunkId ChunkId = GetChunkIdFromFileName(Filename);
321 Возвращает ChunkInfoMap.Find(ChunkId)
```

<a id="sym-949942"></a>

## FCookedPackageStore::GetRelativeFilenameFromChunkId

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 324 · function

```
FString FCookedPackageStore::GetRelativeFilenameFromChunkId(const FIoChunkId & ChunkId) const
```

AST · строки 324–332

```
326 Объявляет — const FChunkInfo* FindChunkInfo = ChunkInfoMap.Find(ChunkId);
327 Если (!FindChunkInfo)
329   Возвращает FString()
331 Возвращает FindChunkInfo->RelativeFileName
```

<a id="sym-949943"></a>

## FCookedPackageStore::GetPackageNameFromChunkId

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 334 · function

```
FName FCookedPackageStore::GetPackageNameFromChunkId(const FIoChunkId & ChunkId) const
```

AST · строки 334–342

```
336 Объявляет — const FChunkInfo* FindChunkInfo = ChunkInfoMap.Find(ChunkId);
337 Если (!FindChunkInfo)
339   Возвращает NAME_None
341 Возвращает FindChunkInfo->PackageName
```

<a id="sym-949944"></a>

## FCookedPackageStore::GetPackageNameFromFileName

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 344 · function

```
FName FCookedPackageStore::GetPackageNameFromFileName(const FString & Filename) const
```

AST · строки 344–348

```
346 Объявляет — FIoChunkId ChunkId = GetChunkIdFromFileName(Filename);
347 Возвращает GetPackageNameFromChunkId(ChunkId)
```

<a id="sym-949945"></a>

## FCookedPackageStore::GetPackageStoreEntry

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 350 · function

```
const FPackageStoreEntryResource * FCookedPackageStore::GetPackageStoreEntry(FPackageId PackageId) const
```

Возвращает результат PackageIdToEntry.Find с аргументами PackageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает PackageIdToEntry.Find(PackageId)
```

<a id="sym-949946"></a>

## FCookedPackageStore::HasZenStoreClient

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 355 · function

```
bool FCookedPackageStore::HasZenStoreClient() const
```

Возвращает результат ZenStoreClient.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает ZenStoreClient.IsValid()
```

<a id="sym-949947"></a>

## FCookedPackageStore::GetZenStoreClient

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 360 · function

```
UE::FZenStoreHttpClient * FCookedPackageStore::GetZenStoreClient()
```

Возвращает результат ZenStoreClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает ZenStoreClient.Get()
```

<a id="sym-949948"></a>

## FCookedPackageStore::ReadChunk

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 365 · function

```
TIoStatusOr<FIoBuffer> FCookedPackageStore::ReadChunk(const FIoChunkId & ChunkId)
```

AST · строки 365–369

```
367 Объявляет — FIoReadOptions ReadOptions;
368 Возвращает ZenStoreClient->ReadChunk(ChunkId, ReadOptions.GetOffset(), ReadOptions.GetSize())
```

<a id="sym-949949"></a>

## FCookedPackageStore::ReadChunkAsync

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 371 · function

```
UE::Tasks::FTask FCookedPackageStore::ReadChunkAsync(const FIoChunkId & ChunkId,TFunction<void (TIoStatusOr<FIoBuffer>)> && Callback)
```

AST · строки 371–378

```
373 Возвращает UE::Tasks::Launch(TEXT("ReadChunkAsync"), [this, ChunkId, Callback = MoveTemp(Callback)]() { FIoReadOptions ReadOptions; Callback(ZenStoreClient->ReadChunk(ChunkId, ReadOptions.GetOffset(), ReadOptions.GetSize())); }, UE::Tasks::ETaskPriority::Normal)
```

<a id="sym-949950"></a>

## FCookedPackageStore::ReadChunkAsync::__anon8a1b75330202

Source/Developer/IoStoreUtilities/Private/CookedPackageStore.cpp, строка 374 · function

```
FCookedPackageStore::ReadChunkAsync::__anon8a1b75330202()
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — [this, ChunkId, Callback = MoveTemp(Callback)]
375 Объявляет — FIoReadOptions ReadOptions;
376 Вызывает Callback(ZenStoreClient->ReadChunk(ChunkId, ReadOptions.GetOffset(), ReadOptions.GetSize()))
```

<a id="sym-949951"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::FPendingWrite::FPendingWrite

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 34 · function

```
__anone599eeff0111::FLooseFilesIoStoreWriter::FPendingWrite::FPendingWrite(const FIoChunkId & Id,IIoStoreWriteRequest * Request,const FIoWriteOptions & Options)
```

AST · строки 34–39

```
35 Инициализирует — : ChunkId(Id) , WriteRequest(Request) , WriteOptions(Options) , TaskPipe(UE_SOURCE_LOCATION)
39 Пустое тело функции.
```

<a id="sym-949952"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::FLooseFilesIoStoreWriter

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 53 · function

```
__anone599eeff0111::FLooseFilesIoStoreWriter::FLooseFilesIoStoreWriter(const FLooseFilesWriterSettings & WriterSettings,uint32 MaxConcurrentWrites)
```

AST · строки 53–59

```
55 Инициализирует — : MaxConcurrentWrites(MaxConcurrentWrites) , Settings(WriterSettings)
58 Записывает в Settings.TocFilePath значение FPaths::SetExtension(Settings.TocFilePath, TEXT("utocmanifest"))
```

<a id="sym-949953"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::~FLooseFilesIoStoreWriter

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 61 · function

```
__anone599eeff0111::FLooseFilesIoStoreWriter::~FLooseFilesIoStoreWriter()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-949954"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::SetReferenceChunkDatabase

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 64 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::SetReferenceChunkDatabase(TSharedPtr<IIoStoreWriterReferenceChunkDatabase> ReferenceChunkDatabase,TSharedPtr<IIoStoreWriterReferenceChunkDatabase> PatchInPlaceReferenceChunkDatabase)
```

AST · строки 64–65

```
65 Пустое тело функции.
```

<a id="sym-949955"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::EnableDiskLayoutOrdering

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 67 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::EnableDiskLayoutOrdering(const TArray<TUniquePtr<FIoStoreReader>> & PatchSourceReaders=TArray<TUniquePtr<FIoStoreReader>> ())
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-949956"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 70 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::Append(const FIoChunkId & ChunkId,FIoBuffer Chunk,const FIoWriteOptions & WriteOptions,uint64 OrderHint=MAX_uint64)
```

AST · строки 70–128

```
72 Операция — struct FWriteRequest : IIoStoreWriteRequest { FWriteRequest(FIoBuffer InSourceBuffer, uint64 InOrderHint) : OrderHint(InOrderHint) { SourceBuffer = InSourceBuffer; SourceBuffer.MakeOwned(); } virtual ~FWriteRequest() = default; void PrepareSourceBufferAsync(UE::Tasks::FTaskEvent& CompletionEvent) override { CompletionEvent.Trigger(); } const FIoBuffer* GetSourceBuffer() override { return &SourceBuffer; } void FreeSourceBuffer() override { } uint64 GetOrderHint() override { return OrderHint; } TArrayView<const FFileRegion> GetRegions() { return TArrayView<const FFileRegion>(); } virtual const FIoHash* GetChunkHash() override { return nullptr; } virtual uint64 GetSourceBufferSizeEstimate() override { return SourceBuffer.DataSize(); } virtual const TCHAR* DebugNameOfRepository() const override { return TEXT("FLooseFilesIoStoreWriter::Append"); } FIoBuffer SourceBuffer; uint64 OrderHint; }
127 Вызывает Append(ChunkId, new FWriteRequest(Chunk, OrderHint), WriteOptions)
```

<a id="sym-949957"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::FWriteRequest

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 75 · function

```
__anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::FWriteRequest(FIoBuffer InSourceBuffer,uint64 InOrderHint)
```

AST · строки 75–80

```
76 Инициализирует — : OrderHint(InOrderHint)
78 Записывает в SourceBuffer значение InSourceBuffer
79 Вызывает SourceBuffer.MakeOwned()
```

<a id="sym-949958"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::~FWriteRequest

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 82 · prototype

```
__anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::~FWriteRequest()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-949959"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::PrepareSourceBufferAsync

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 84 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::PrepareSourceBufferAsync(UE::Tasks::FTaskEvent & CompletionEvent)
```

Передаёт управление CompletionEvent.Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает CompletionEvent.Trigger()
```

<a id="sym-949960"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetSourceBuffer

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 89 · function

```
const FIoBuffer * __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetSourceBuffer()
```

Применяет унарный оператор & к SourceBuffer и возвращает результат.

AST · строки 89–92

```
91 Возвращает &SourceBuffer
```

<a id="sym-949961"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::FreeSourceBuffer

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 94 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::FreeSourceBuffer()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-949962"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetOrderHint

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 98 · function

```
uint64 __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetOrderHint()
```

AST · строки 98–101

```
100 Возвращает OrderHint
```

<a id="sym-949963"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetRegions

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 103 · function

```
TArrayView<const FFileRegion> __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetRegions()
```

AST · строки 103–106

```
105 Возвращает TArrayView<const FFileRegion>()
```

<a id="sym-949964"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetChunkHash

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 108 · function

```
const FIoHash * __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetChunkHash()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 108–111

```
110 Возвращает nullptr
```

<a id="sym-949965"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetSourceBufferSizeEstimate

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 113 · function

```
uint64 __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::GetSourceBufferSizeEstimate()
```

Возвращает результат SourceBuffer.DataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает SourceBuffer.DataSize()
```

<a id="sym-949966"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::DebugNameOfRepository

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 118 · function

```
const TCHAR * __anone599eeff0111::FLooseFilesIoStoreWriter::Append::FWriteRequest::DebugNameOfRepository() const
```

Возвращает результат TEXT с аргументами "FLooseFilesIoStoreWriter::Append". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает TEXT("FLooseFilesIoStoreWriter::Append")
```

<a id="sym-949967"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 130 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::Append(const FIoChunkId & ChunkId,IIoStoreWriteRequest * Request,const FIoWriteOptions & WriteOptions)
```

AST · строки 130–201

```
132 Вызывает check(Request)
134 Цикл — for(;;)
137   Объявляет — FScopeLock _(&PendingLock);
138   Если (WriteStats.PendingCount.load() < MaxConcurrentWrites)
140     Операция — WriteStats.PendingCount++
141     Объявляет — FPendingWrite* PendingWrite = PendingWrites.Add_GetRef(MakeUnique<FPendingWrite>(ChunkId, Request, WriteOptions)).Get();
145     Объявляет — UE::Tasks::FTaskEvent Event { UE_SOURCE_LOCATION };
146     Вызывает PendingWrite->WriteRequest->PrepareSourceBufferAsync(Event)
147     Объявляет — UE::Tasks::FTask ReadChunkTask = PendingWrite->TaskPipe.Launch(TEXT("ReadChunk"), [PendingWrite, Event]() mutable { Event.Wait(); });
152     Объявляет — UE::Tasks::FTask WriteChunkTask = PendingWrite->TaskPipe.Launch(TEXT("WriteChunk"), [this, PendingWrite]() mutable { if (const FIoBuffer* SourceBuffer = PendingWrite->WriteRequest->GetSourceBuffer()) { FString FileName = PendingWrite->WriteOptions.FileName; FString FilePath = FPaths::ConvertRelativePathToFull(Settings.TargetRootPath, FileName); FString FileDirectory = FPaths::GetPath(FilePath); if (IFileManager::Get().MakeDirectory(*FileDirectory, true)) { if (TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*FilePath)); Ar.IsValid()) { const uint64 ChunkSize = SourceBuffer->GetSize(); const uint32 CurrentCount = WriteStats.TotalCount.fetch_add(1) + 1; UE_CLOGF((CurrentCount % 128 == 0), LogIoStore, Display, "Writing loose file chunk #%u '%ls' -> '%ls' (%llu Bytes)", CurrentCount, *PendingWrite->WriteOptions.FileName, *FileName, ChunkSize); Ar->Serialize((void*)SourceBuffer->GetData(), ChunkSize); PendingWrite->UncompressedSize = PendingWrite->CompressedSize = ChunkSize; PendingWrite->WriteRequest->FreeSourceBuffer(); WriteStats.TotalByteCount += ChunkSize; } else { PendingWrite->ErrorText = FString::Printf(TEXT("Failed to create directory '%s'"), *FileDirectory); } } else { PendingWrite->ErrorText = FString::Printf(TEXT("Failed to create parent folder for file '%s'"), *FileName); } } else { PendingWrite->ErrorText = TEXT("Invalid source buffer"); } PendingWrite->WriteRequest.Reset(); WriteStats.PendingCount--; WriteCompletedEvent->Trigger(); }, ReadChunkTask);
195     Выходит из ближайшего цикла или switch — break;
199   Вызывает WriteCompletedEvent->Wait()
```

<a id="sym-949968"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::__anone599eeff0202

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 148 · function

```
__anone599eeff0111::FLooseFilesIoStoreWriter::Append::__anone599eeff0202()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [PendingWrite, Event]
149 Вызывает Event.Wait()
```

<a id="sym-949969"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::Append::__anone599eeff0302

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 153 · function

```
__anone599eeff0111::FLooseFilesIoStoreWriter::Append::__anone599eeff0302()
```

Лямбда AST · строки 153–193

```
152 Захват лямбды — [this, PendingWrite]
154 Если (const FIoBuffer* SourceBuffer = PendingWrite->WriteRequest->GetSourceBuffer())
156   Объявляет — FString FileName = PendingWrite->WriteOptions.FileName;
157   Объявляет — FString FilePath = FPaths::ConvertRelativePathToFull(Settings.TargetRootPath, FileName);
158   Объявляет — FString FileDirectory = FPaths::GetPath(FilePath);
159   Если (IFileManager::Get().MakeDirectory(*FileDirectory, true))
161     Если (TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*FilePath)); Ar.IsValid())
163       Объявляет — const uint64 ChunkSize = SourceBuffer->GetSize();
164       Объявляет — const uint32 CurrentCount = WriteStats.TotalCount.fetch_add(1) + 1;
165       Вызывает UE_CLOGF((CurrentCount % 128 == 0), LogIoStore, Display, "Writing loose file chunk #%u '%ls' -> '%ls' (%llu Bytes)", CurrentCount, *PendingWrite->WriteOptions.FileName, *FileName, ChunkSize)
169       Вызывает Ar->Serialize((void*)SourceBuffer->GetData(), ChunkSize)
170       Записывает в PendingWrite->UncompressedSize значение PendingWrite->CompressedSize = ChunkSize
171       Вызывает PendingWrite->WriteRequest->FreeSourceBuffer()
172       Обновляет WriteStats.TotalByteCount операцией += с ChunkSize
174     Иначе
176       Записывает в PendingWrite->ErrorText значение FString::Printf(TEXT("Failed to create directory '%s'"), *FileDirectory)
179   Иначе
181     Записывает в PendingWrite->ErrorText значение FString::Printf(TEXT("Failed to create parent folder for file '%s'"), *FileName)
184 Иначе
186   Записывает в PendingWrite->ErrorText значение TEXT("Invalid source buffer")
189 Вызывает PendingWrite->WriteRequest.Reset()
191 Операция — WriteStats.PendingCount--
192 Вызывает WriteCompletedEvent->Trigger()
```

<a id="sym-949970"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::GetResult

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 203 · function

```
TIoStatusOr<FIoStoreWriterResult> __anone599eeff0111::FLooseFilesIoStoreWriter::GetResult()
```

AST · строки 203–252

```
205 Объявляет — FScopeLock _(&PendingLock);
207 Перебор — for (TUniquePtr<FPendingWrite>& PendingWrite : PendingWrites)
209   Вызывает PendingWrite->TaskPipe.WaitUntilEmpty()
212 Объявляет — FIoStoreWriterResult WriteResult;
213 Записывает в WriteResult.ContainerId значение FIoContainerId::FromName(Settings.ContainerName)
214 Записывает в WriteResult.ContainerName значение Settings.ContainerName.ToString()
216 Объявляет — FString Json;
217 Объявляет — FJsonWriter JsonWriter = FJsonWriterFactory::Create(&Json);
218 Вызывает JsonWriter->WriteObjectStart()
219 Вызывает JsonWriter->WriteValue(TEXT("ContainerName"), Settings.ContainerName.ToString())
220 Вызывает JsonWriter->WriteArrayStart(TEXT("Chunks"))
222 Перебор — for (TUniquePtr<FPendingWrite>& PendingWrite : PendingWrites)
224   Если (PendingWrite->ErrorText.IsEmpty() == false)
226     Вызывает UE_LOGF(LogIoStore, Display, "Failed to write on demand chunk '%ls', reason '%ls'", *LexToString(PendingWrite->ChunkId), *PendingWrite->ErrorText)
227     Возвращает FIoStatus(EIoErrorCode::WriteError, PendingWrite->ErrorText)
229   Вызывает JsonWriter->WriteObjectStart()
230   Вызывает JsonWriter->WriteValue(TEXT("IoChunkId"), LexToString(PendingWrite->ChunkId))
231   Вызывает JsonWriter->WriteValue(TEXT("FileName"), *PendingWrite->WriteOptions.FileName)
232   Вызывает JsonWriter->WriteObjectEnd()
234   Обновляет WriteResult.UncompressedContainerSize операцией += с PendingWrite->UncompressedSize
235   Обновляет WriteResult.CompressedContainerSize операцией += с PendingWrite->CompressedSize
236   Операция — WriteResult.TocEntryCount++
239 Вызывает JsonWriter->WriteArrayEnd()
240 Вызывает JsonWriter->WriteObjectEnd()
241 Вызывает JsonWriter->Close()
243 Вызывает UE_LOGF(LogIoStore, Display, "Saving loose file JSON manifest '%ls'", *Settings.TocFilePath)
244 Если (!FFileHelper::SaveStringToFile(Json, *Settings.TocFilePath))
246   Возвращает FIoStatus(EIoErrorCode::CorruptToc, TEXTVIEW("Failed writing loose file JSON manifest"))
249 Записывает в WriteResult.TocSize значение sizeof(TCHAR) + Json.Len()
251 Возвращает WriteResult
```

<a id="sym-949971"></a>

## __anone599eeff0111::FLooseFilesIoStoreWriter::EnumerateChunks

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 254 · function

```
void __anone599eeff0111::FLooseFilesIoStoreWriter::EnumerateChunks(TFunction<bool (FIoStoreTocChunkInfo &&)> && Callback) const
```

AST · строки 254–256

```
255 Пустое тело функции.
```

<a id="sym-949972"></a>

## MakeLooseFilesIoStoreWriter

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.cpp, строка 268 · function

```
TSharedPtr<IIoStoreWriter> MakeLooseFilesIoStoreWriter(const FLooseFilesWriterSettings & WriterSettings,uint32 MaxConcurrentWrites)
```

AST · строки 268–272

```
271 Возвращает MakeShared<FLooseFilesIoStoreWriter>(WriterSettings, MaxConcurrentWrites)
```

<a id="sym-949973"></a>

## MakeLooseFilesIoStoreWriter

Source/Developer/IoStoreUtilities/Private/IoStoreLooseFiles.h, строка 18 · prototype

```
TSharedPtr<IIoStoreWriter> MakeLooseFilesIoStoreWriter(const FLooseFilesWriterSettings & WriterSettings,uint32 MaxConcurrentWrites=64)
```

[Разбор связанной реализации](symbols-0950.md#sym-949972)

<a id="sym-949974"></a>

## UE::IoStore::Private::IsGenerateChunksEnabled

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 45 · function

```
bool UE::IoStore::Private::IsGenerateChunksEnabled(const FString & ProjectDir)
```

AST · строки 45–62

```
47 Объявляет — FString PlatformIniName;
48 Если (!ProjectDir.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("platform="), PlatformIniName, false))
50   Объявляет — FConfigFile PlatformIniFile;
51   Вызывает FConfigCacheIni::LoadExternalIniFile(PlatformIniFile, TEXT("Game"), *FPaths::EngineConfigDir(), *FPaths::Combine(ProjectDir, TEXT("Config/")), true, *PlatformIniName)
55   Объявляет — bool bGenerateChunks = false;
56   Если (PlatformIniFile.GetBool(GProjectPackagingSettingConfigSection, TEXT("bGenerateChunks"), bGenerateChunks))
58     Возвращает bGenerateChunks
61 Возвращает false
```

<a id="sym-949975"></a>

## UE::IoStore::Private::GetPrimaryContainerForOnDemandShaderLibTOC

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 65 · function

```
FString UE::IoStore::Private::GetPrimaryContainerForOnDemandShaderLibTOC()
```

AST · строки 65–70

```
67 Объявляет — FString PrimaryContainerName;
68 Вызывает GConfig->GetString(TEXT("ShaderCodeLibrary.PakChunkOverride"), TEXT("PrimaryContainerForOnDemandShaderLibTOC"), PrimaryContainerName, GEngineIni)
69 Возвращает PrimaryContainerName
```

<a id="sym-949976"></a>

## UE::IoStore::Private::IsChunkOverrideEnabled

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 74 · function

```
bool UE::IoStore::Private::IsChunkOverrideEnabled(const FString & ProjectDir)
```

AST · строки 74–82

```
76 Если (IsGenerateChunksEnabled(ProjectDir))
78   Объявляет — const bool bIsChunkOverrideEnabledByCmdLine = FParse::Param(FCommandLine::Get(), TEXT("OverrideShaderChunks"));
79   Возвращает bIsChunkOverrideEnabledByCmdLine || CVarShaderLibraryPakChunkOverride.GetValueOnAnyThread()
81 Возвращает false
```

<a id="sym-949977"></a>

## UE::IoStore::Private::IsChunkOverrideDebugEnabled

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 84 · function

```
bool UE::IoStore::Private::IsChunkOverrideDebugEnabled()
```

Возвращает результат CVarShaderLibraryPakChunkOverrideDumpDebugInfo.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает CVarShaderLibraryPakChunkOverrideDumpDebugInfo.GetValueOnAnyThread()
```

<a id="sym-949978"></a>

## UE::IoStore::Private::ShouldCompressShaderGroups

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 91 · function

```
bool UE::IoStore::Private::ShouldCompressShaderGroups(FStringView ContainerTargetChunkName,const FString & InProjectDir)
```

AST · строки 91–119

```
93 Операция — struct FShaderGroupCompressionConfig { FShaderGroupCompressionConfig(const FString& ProjectDir) { FString PlatformIniName; if (!ProjectDir.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("platform="), PlatformIniName, false)) { FConfigFile PlatformIniFile; FConfigCacheIni::LoadExternalIniFile(PlatformIniFile, TEXT("Game"), *FPaths::EngineConfigDir(), *FPaths::Combine(ProjectDir, TEXT("Config/")), true, *PlatformIniName); if (PlatformIniFile.GetBool(GProjectPackagingSettingConfigSection, TEXT("bFilterShaderGroupCompression"), bIsFiltered) && bIsFiltered) { PlatformIniFile.GetArray(GProjectPackagingSettingConfigSection, TEXT("FilteredShaderGroupCompressionContainers"), FilteredContainerNames); } } } bool bIsFiltered = false; TArray<FString> FilteredContainerNames; }
117 Объявляет — static FShaderGroupCompressionConfig ShaderGroupCompressionConfig(InProjectDir);
118 Возвращает !ShaderGroupCompressionConfig.bIsFiltered || ShaderGroupCompressionConfig.FilteredContainerNames.Contains(ContainerTargetChunkName)
```

<a id="sym-949979"></a>

## UE::IoStore::Private::ShouldCompressShaderGroups::FShaderGroupCompressionConfig::FShaderGroupCompressionConfig

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 95 · function

```
UE::IoStore::Private::ShouldCompressShaderGroups::FShaderGroupCompressionConfig::FShaderGroupCompressionConfig(const FString & ProjectDir)
```

AST · строки 95–110

```
97 Объявляет — FString PlatformIniName;
98 Если (!ProjectDir.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("platform="), PlatformIniName, false))
100   Объявляет — FConfigFile PlatformIniFile;
101   Вызывает FConfigCacheIni::LoadExternalIniFile(PlatformIniFile, TEXT("Game"), *FPaths::EngineConfigDir(), *FPaths::Combine(ProjectDir, TEXT("Config/")), true, *PlatformIniName)
105   Если (PlatformIniFile.GetBool(GProjectPackagingSettingConfigSection, TEXT("bFilterShaderGroupCompression"), bIsFiltered) && bIsFiltered)
107     Вызывает PlatformIniFile.GetArray(GProjectPackagingSettingConfigSection, TEXT("FilteredShaderGroupCompressionContainers"), FilteredContainerNames)
```

<a id="sym-949980"></a>

## UE::IoStore::Private::LoadShaderAssetInfo

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 122 · function

```
bool UE::IoStore::Private::LoadShaderAssetInfo(const FString & Filename,FCookedPackageStore * PackageStore,FShaderMapAssetAssociations & OutShaderCodeToAssets)
```

AST · строки 122–190

```
124 Объявляет — FString JsonText;
125 Если (PackageStore && PackageStore->HasZenStoreClient())
127   Объявляет — FIoChunkId ChunkId = PackageStore->GetChunkIdFromFileName(Filename);
128   Если (!ChunkId.IsValid())
130     Возвращает false
132   Объявляет — TIoStatusOr<FIoBuffer> Buffer = PackageStore->ReadChunk(ChunkId);
133   Если (!Buffer.IsOk())
135     Возвращает false
137   Вызывает FFileHelper::BufferToString(JsonText, Buffer.ValueOrDie().GetData(), (int32)Buffer.ValueOrDie().GetSize())
139 Иначе
141   Если (!FFileHelper::LoadFileToString(JsonText, *Filename))
143     Возвращает false
147 Объявляет — TSharedPtr<FJsonObject> JsonObject;
148 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonText);
150 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
152   Возвращает false
155 Объявляет — TSharedPtr<FJsonValue> AssetInfoArrayValue = JsonObject->GetFieldUntyped(FStringView(TEXT("ShaderCodeToAssets")));
156 Если (!AssetInfoArrayValue.IsValid())
158   Возвращает false
161 Объявляет — TArray<TSharedPtr<FJsonValue>> AssetInfoArray = AssetInfoArrayValue->AsArray();
162 Цикл — for (int32 IdxPair = 0, NumPairs = AssetInfoArray.Num(); IdxPair < NumPairs; ++IdxPair)
164   Объявляет — TSharedPtr<FJsonObject> Pair = AssetInfoArray[IdxPair]->AsObject();
165   Если (Pair.IsValid())
167     Объявляет — TSharedPtr<FJsonValue> ShaderMapHashJson = Pair->GetFieldUntyped(FStringView(TEXT("ShaderMapHash")));
168     Если (!ShaderMapHashJson.IsValid())
170       Переходит к следующей итерации — continue;
172     Объявляет — FShaderHash ShaderMapHash;
173     Вызывает ShaderMapHash.FromString(ShaderMapHashJson->AsString())
175     Объявляет — TSharedPtr<FJsonValue> AssetPathsArrayValue = Pair->GetFieldUntyped(FStringView(TEXT("Assets")));
176     Если (!AssetPathsArrayValue.IsValid())
178       Переходит к следующей итерации — continue;
181     Объявляет — TArray<TSharedPtr<FJsonValue>> AssetPathsArray = AssetPathsArrayValue->AsArray();
182     Цикл — for (int32 IdxAsset = 0, NumAssets = AssetPathsArray.Num(); IdxAsset < NumAssets; ++IdxAsset)
184       Объявляет — const FName AssetName = FName(*AssetPathsArray[IdxAsset]->AsString());
185       Вызывает OutShaderCodeToAssets.FindOrAddAsset(AssetName, ShaderMapHash)
189 Возвращает true
```

<a id="sym-949981"></a>

## UE::IoStore::Private::LoadShaderTypeInfo

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 195 · function

```
bool UE::IoStore::Private::LoadShaderTypeInfo(const FString & Filename,FCookedPackageStore * PackageStore,TArray<FSerializedShaderArchive::FShaderTypeHashes> & OutShaderTypes)
```

AST · строки 195–224

```
197 Объявляет — TArray<uint8> FileData;
198 Если (PackageStore && PackageStore->HasZenStoreClient())
200   Объявляет — FIoChunkId ChunkId = PackageStore->GetChunkIdFromFileName(Filename);
201   Если (!ChunkId.IsValid())
203     Возвращает false
205   Объявляет — TIoStatusOr<FIoBuffer> Buffer = PackageStore->ReadChunk(ChunkId);
206   Если (!Buffer.IsOk())
208     Возвращает false
210   Вызывает FileData.Append(Buffer.ValueOrDie().GetData(), (int32)Buffer.ValueOrDie().GetSize())
212 Иначе
214   Если (!FFileHelper::LoadFileToArray(FileData, *Filename))
216     Возвращает false
220 Объявляет — FMemoryReaderView MemoryReader(FMemoryView(FileData.GetData(), FileData.NumBytes()));
221 Операция — MemoryReader << OutShaderTypes
223 Возвращает true
```

<a id="sym-949982"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::LoadFromIoBuffer

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 238 · function

```
bool UE::IoStore::Private::FSerializedShaderArchiveBuffer::LoadFromIoBuffer(FIoBuffer && InBuffer)
```

AST · строки 238–253

```
240 Записывает в LibraryBuffer значение MoveTemp(InBuffer)
243 Объявляет — FLargeMemoryReader LibraryAr(LibraryBuffer.GetData(), LibraryBuffer.GetSize());
244 Если (!FSerializedShaderArchive::SerializeHeaderVersion(LibraryAr))
246   Вызывает UE_LOGF(LogIoStore, Error, "Failed to serialize header version from ShaderCodeArchive")
247   Возвращает false
249 Операция — LibraryAr << *this
250 Записывает в OffsetToShaderCode значение LibraryAr.Tell()
252 Возвращает true
```

<a id="sym-949983"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::LoadFromTargetFile

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 256 · function

```
bool UE::IoStore::Private::FSerializedShaderArchiveBuffer::LoadFromTargetFile(const TCHAR * InFilename,const FContainerTargetFile * InTargetFile,FCookedPackageStore * PackageStore)
```

AST · строки 256–290

```
258 Вызывает check(InTargetFile)
259 Записывает в TargetFile значение InTargetFile
261 Если (PackageStore && PackageStore->HasZenStoreClient() && InTargetFile->ChunkId.IsValid())
265   Объявляет — TIoStatusOr<FIoBuffer> ReadChunkResult = PackageStore->ReadChunk(InTargetFile->ChunkId);
266   Если (!ReadChunkResult.IsOk())
268     Вызывает UE_LOGF(LogIoStore, Error, "Missing shader code libary ChunkId. ChunkId = '%ls'. InFilename = '%ls'. IOStatus = '%ls'.", *LexToString(InTargetFile->ChunkId), InFilename ? InFilename : TEXT("<nullptr>"), *ReadChunkResult.Status().ToString())
272     Возвращает false
274   Возвращает LoadFromIoBuffer(ReadChunkResult.ConsumeValueOrDie())
276 Иначе
279   Объявляет — TUniquePtr<FArchive> LibraryAr(IFileManager::Get().CreateFileReader(InFilename));
280   Если (!LibraryAr)
282     Вызывает UE_LOGF(LogIoStore, Error, "Missing shader code library file '%ls'.", InFilename)
283     Возвращает false
286   Объявляет — FIoBuffer IntermediateLibraryBuffer(LibraryAr->TotalSize());
287   Вызывает LibraryAr->Serialize(IntermediateLibraryBuffer.GetData(), IntermediateLibraryBuffer.GetSize())
288   Возвращает LoadFromIoBuffer(MoveTemp(IntermediateLibraryBuffer))
```

<a id="sym-949984"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::LoadFromEditorArchive

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 293 · function

```
bool UE::IoStore::Private::FSerializedShaderArchiveBuffer::LoadFromEditorArchive(FEditorShaderCodeArchive & ShaderCodeArchive)
```

AST · строки 293–320

```
296 Объявляет — TArray<uint8> FlatShaderCode;
297 Объявляет — bool bRanOutOfRoom = false;
298 Объявляет — constexpr int64 kShaderSizeLimit = MAX_int32;
299 Объявляет — constexpr int64 kNoShaderCountLimit = -1;
300 Вызывает ShaderCodeArchive.CopyToArchiveAndClear(*this, FlatShaderCode, bRanOutOfRoom, kShaderSizeLimit, kNoShaderCountLimit, ECookShaderLibrarySource::CurrentCook)
301 Если (bRanOutOfRoom)
303   Возвращает false
307 Объявляет — FLargeMemoryWriter HeaderWriter;
308 Объявляет — const bool bSerializeVersionSucceeded = FSerializedShaderArchive::SerializeHeaderVersion(HeaderWriter);
309 Вызывает check(bSerializeVersionSucceeded)
310 Операция — HeaderWriter << *this
313 Записывает в LibraryBuffer значение FIoBuffer(HeaderWriter.TotalSize() + FlatShaderCode.NumBytes())
314 Записывает в OffsetToShaderCode значение HeaderWriter.TotalSize()
316 Вызывает FMemory::Memcpy(LibraryBuffer.GetData(), HeaderWriter.GetData(), HeaderWriter.TotalSize())
317 Вызывает FMemory::Memcpy(LibraryBuffer.GetData() + OffsetToShaderCode, FlatShaderCode.GetData(), FlatShaderCode.NumBytes())
319 Возвращает true
```

<a id="sym-949985"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::DecompressShaderFromLibraryBuffer

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 324 · function

```
void UE::IoStore::Private::FSerializedShaderArchiveBuffer::DecompressShaderFromLibraryBuffer(int32 ShaderIndex,TArray<uint8> & OutDecompressedShader) const
```

AST · строки 324–328

```
326 Объявляет — const FShaderCodeEntry& Entry = ShaderEntries[ShaderIndex];
327 Вызывает FSerializedShaderArchive::DecompressShaderEntryAndAppend(Entry, GetShaderCodeDataStart() + Entry.Offset, OutDecompressedShader)
```

<a id="sym-949986"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::GetShaderCodeDataStart

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 331 · function

```
const uint8 * UE::IoStore::Private::FSerializedShaderArchiveBuffer::GetShaderCodeDataStart() const
```

AST · строки 331–334

```
333 Возвращает LibraryBuffer.GetData() + OffsetToShaderCode
```

<a id="sym-949987"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::GetShaderCodeView

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 337 · function

```
TConstArrayView64<uint8> UE::IoStore::Private::FSerializedShaderArchiveBuffer::GetShaderCodeView() const
```

AST · строки 337–340

```
339 Возвращает TConstArrayView64<uint8>(GetShaderCodeDataStart(), static_cast<int64>(LibraryBuffer.GetSize()) - OffsetToShaderCode)
```

<a id="sym-949988"></a>

## UE::IoStore::Private::FSerializedShaderArchiveBuffer::GetTargetFile

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 343 · function

```
const FContainerTargetFile * UE::IoStore::Private::FSerializedShaderArchiveBuffer::GetTargetFile() const
```

AST · строки 343–346

```
345 Возвращает TargetFile
```

<a id="sym-949989"></a>

## UE::IoStore::Private::ValidateAndLogShaderGroupStats

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 349 · function

```
void UE::IoStore::Private::ValidateAndLogShaderGroupStats(const FShaderLibraryNameInfo & LibraryNameInfo,const FIoStoreShaderCodeArchiveHeader & IoStoreLibraryHeader,const FSerializedShaderArchive & SerializedShaders)
```

AST · строки 349–391

```
352 Объявляет — int64 TotalUncompressedSizeViaGroups = 0;
353 Объявляет — int64 TotalUncompressedSizeViaShaders = 0;
354 Объявляет — int64 TotalIndividuallyCompressedSize = 0;
355 Объявляет — int64 TotalGroupCompressedSize = 0;
357 Цикл — for (int32 IdxGroup = 0, NumGroups = IoStoreLibraryHeader.ShaderGroupEntries.Num(); IdxGroup < NumGroups; ++IdxGroup)
359   Объявляет — const FIoStoreShaderGroupEntry& Group = IoStoreLibraryHeader.ShaderGroupEntries[IdxGroup];
360   Обновляет TotalGroupCompressedSize операцией += с Group.CompressedSize
361   Обновляет TotalUncompressedSizeViaGroups операцией += с Group.UncompressedSize
364   Цикл — for (uint32 IdxShaderInGroup = 0; IdxShaderInGroup < Group.NumShaders; ++IdxShaderInGroup)
366     Объявляет — int32 ShaderIndex = IoStoreLibraryHeader.ShaderIndices[Group.ShaderIndicesOffset + IdxShaderInGroup];
367     Объявляет — const FShaderCodeEntry& IndividuallyCompressedShader = SerializedShaders.ShaderEntries[ShaderIndex];
369     Обновляет TotalIndividuallyCompressedSize операцией += с IndividuallyCompressedShader.Size
370     Обновляет TotalUncompressedSizeViaShaders операцией += с IndividuallyCompressedShader.GetUncompressedSize()
374 Вызывает checkf(TotalUncompressedSizeViaGroups == TotalUncompressedSizeViaShaders, TEXT("Sanity check failure: total uncompressed shader size differs if calculated via shader groups (%lld) or individual shaders (%lld)"), TotalUncompressedSizeViaGroups, TotalUncompressedSizeViaShaders )
379 Вызывает UE_LOGF(LogIoStore, Display, "%ls(%ls): Recompressed %d shaders as %d groups. Library size changed from %lld KB (%.2f : 1 ratio) to %lld KB (%.2f : 1 ratio), %.2f%% of previous.", *LibraryNameInfo.GetLibraryName(), *LibraryNameInfo.ShaderPlatformName.ToString(), SerializedShaders.ShaderEntries.Num(), IoStoreLibraryHeader.ShaderGroupEntries.Num(), TotalIndividuallyCompressedSize / 1024, TotalIndividuallyCompressedSize > 0 ? static_cast<double>(TotalUncompressedSizeViaShaders) / static_cast<double>(TotalIndividuallyCompressedSize) : 0.0, TotalGroupCompressedSize / 1024, TotalGroupCompressedSize > 0 ? static_cast<double>(TotalUncompressedSizeViaShaders) / static_cast<double>(TotalGroupCompressedSize) : 0.0, TotalIndividuallyCompressedSize > 0 ? 100.0 * static_cast<double>(TotalGroupCompressedSize) / static_cast<double>(TotalIndividuallyCompressedSize) : 0.0 )
```

<a id="sym-949990"></a>

## UE::IoStore::Private::ParseIoStoreShaderLibraryName

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 393 · function

```
bool UE::IoStore::Private::ParseIoStoreShaderLibraryName(FShaderLibraryNameInfo & OutLibraryNameInfo,const TCHAR * InFilename)
```

AST · строки 393–401

```
395 Если (!OutLibraryNameInfo.ParseFromFilename(InFilename))
397   Вызывает UE_LOGF(LogIoStore, Error, "Invalid shader code library filename '%ls'.", InFilename)
398   Возвращает false
400 Возвращает true
```

<a id="sym-949991"></a>

## UE::IoStore::Private::FIoStoreShaderLibraryProcessor::FIoStoreShaderLibraryProcessor

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 403 · function

```
UE::IoStore::Private::FIoStoreShaderLibraryProcessor::FIoStoreShaderLibraryProcessor()
```

AST · строки 403–406

```
404 Пустое тело функции.
```

<a id="sym-949992"></a>

## UE::IoStore::Private::FIoStoreShaderLibraryProcessor::~FIoStoreShaderLibraryProcessor

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 408 · function

```
UE::IoStore::Private::FIoStoreShaderLibraryProcessor::~FIoStoreShaderLibraryProcessor()
```

AST · строки 408–411

```
409 Пустое тело функции.
```

<a id="sym-949993"></a>

## UE::IoStore::Private::FIoStoreShaderLibraryProcessor::LoadSerializedShaders

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 413 · function

```
bool UE::IoStore::Private::FIoStoreShaderLibraryProcessor::LoadSerializedShaders(const FContainerTargetFile & TargetFile,FSerializedShaderArchiveBuffer & OutSerializedShaders,bool bIncludeTypeInfo,FShaderLibraryNameInfo * OutNameInfo)
```

AST · строки 413–473

```
416 Объявляет — const TCHAR* InFilename = *TargetFile.NormalizedSourcePath;
419 Объявляет — FShaderLibraryNameInfo LibraryNameInfo;
420 Если (!ParseIoStoreShaderLibraryName(LibraryNameInfo, InFilename))
422   Возвращает false
425 Если (OutNameInfo)
427   Записывает в *OutNameInfo значение LibraryNameInfo
431 Объявляет — const bool bIsProxyTargetFile = FPathViews::GetPath(InFilename).IsEmpty();
432 Если (bIsProxyTargetFile)
434   Возвращает true
438 Объявляет — FCookedPackageStore* CurrentPackageStore = PackageStore;
439 Если (!OutSerializedShaders.LoadFromTargetFile(InFilename, &TargetFile, CurrentPackageStore))
441   Возвращает false
444 Если (CurrentPackageStore && !TargetFile.ChunkId.IsValid())
446   Записывает в CurrentPackageStore значение nullptr
451 Объявляет — const FString AssetInfoFilename = FPaths::GetPath(InFilename) / LibraryNameInfo.GetAssetInfoFilename();
452 Если (!LoadShaderAssetInfo(AssetInfoFilename, CurrentPackageStore, OutSerializedShaders.GetShaderMapAssetAssociations()))
454   Вызывает UE_LOGF(LogIoStore, Error, "Failed loading shader asset info file '%ls'", *AssetInfoFilename)
455   Возвращает false
459 Ветка препроцессора — #if WITH_EDITORONLY_DATA
461   Если (bIncludeTypeInfo)
463     Объявляет — const FString TypeInfoFilename = FPaths::GetPath(InFilename) / LibraryNameInfo.GetTypeInfoFilename();
464     Если (!LoadShaderTypeInfo(TypeInfoFilename, CurrentPackageStore, OutSerializedShaders.ShaderTypes))
466       Вызывает UE_LOGF(LogIoStore, Error, "Failed loading shader type info file '%ls'", *TypeInfoFilename)
467       Возвращает false
472 Возвращает true
```

<a id="sym-949994"></a>

## UE::IoStore::Private::DecompressGroupedShaders

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 475 · function

```
TArray<uint8> UE::IoStore::Private::DecompressGroupedShaders(const FIoStoreShaderCodeArchiveHeader & IoStoreLibraryHeader,const FIoStoreShaderGroupEntry & Group,const FSerializedShaderArchiveBuffer & SerializedShaders,int32 & OutSmallestShaderInGroupByOrdinal)
```

AST · строки 475–514

```
481 Объявляет — TArray<uint8> UncompressedGroupMemory;
482 Вызывает UncompressedGroupMemory.Reserve(Group.UncompressedSize)
483 Объявляет — const uint64 UncompressedGroupMemoryPtr = reinterpret_cast<uint64>(UncompressedGroupMemory.GetData());
485 Объявляет — int32 SmallestShaderInGroupByOrdinal = MAX_int32;
489 Объявляет — const uint8* UncompressedShaderStart = UncompressedGroupMemory.GetData();
490 Цикл — for (uint32 IdxShaderInGroup = 0; IdxShaderInGroup < Group.NumShaders; ++IdxShaderInGroup)
492   Объявляет — const int32 ShaderIndex = IoStoreLibraryHeader.ShaderIndices[Group.ShaderIndicesOffset + IdxShaderInGroup];
493   Записывает в SmallestShaderInGroupByOrdinal значение FMath::Min(SmallestShaderInGroupByOrdinal, ShaderIndex)
494   Объявляет — const FIoStoreShaderCodeEntry& Shader = IoStoreLibraryHeader.ShaderEntries[ShaderIndex];
496   Вызывает checkf((reinterpret_cast<uint64>(UncompressedShaderStart) - UncompressedGroupMemoryPtr) == Shader.UncompressedOffsetInGroup, TEXT("Shader uncompressed offset in group does not agree with its actual placement: Shader.UncompressedOffsetInGroup=%llu, actual=%llu"), Shader.UncompressedOffsetInGroup, (reinterpret_cast<uint64>(UncompressedShaderStart) - UncompressedGroupMemoryPtr) )
502   Вызывает SerializedShaders.DecompressShaderFromLibraryBuffer(ShaderIndex, UncompressedGroupMemory)
503   Записывает в UncompressedShaderStart значение UncompressedGroupMemory.GetData() + UncompressedGroupMemory.Num()
506 Вызывает checkf((reinterpret_cast<uint64>(UncompressedShaderStart) - UncompressedGroupMemoryPtr) == Group.UncompressedSize, TEXT("Uncompressed shader group size does not agree with the actual results (Group.UncompressedSize=%u, actual=%llu)"), Group.UncompressedSize, (reinterpret_cast<uint64>(UncompressedShaderStart) - UncompressedGroupMemoryPtr))
511 Записывает в OutSmallestShaderInGroupByOrdinal значение SmallestShaderInGroupByOrdinal
513 Возвращает UncompressedGroupMemory
```

<a id="sym-949995"></a>

## UE::IoStore::Private::CompressShaderGroup

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 516 · function

```
TArray<uint8> UE::IoStore::Private::CompressShaderGroup(const uint8 * UncompressedGroupMemory,const FIoStoreShaderGroupEntry & Group,FOodleDataCompression::ECompressor InOodleCompressor,FOodleDataCompression::ECompressionLevel InOodleLevel)
```

AST · строки 516–538

```
523 Объявляет — int64 CompressedGroupSize = 0;
524 Вызывает ShaderCodeArchive::CompressShaderWithOodle(nullptr, CompressedGroupSize, UncompressedGroupMemory, Group.UncompressedSize, InOodleCompressor, InOodleLevel)
525 Вызывает checkf(CompressedGroupSize > 0, TEXT("CompressedGroupSize estimate seems wrong (%lld)"), CompressedGroupSize)
526 Вызывает checkf(CompressedGroupSize <= MAX_int32, TEXT("CompressedGroupSize exceeded limit of signed integer (%lld)"), CompressedGroupSize)
529 Объявляет — TArray<uint8> CompressedGroupMemory;
530 Вызывает CompressedGroupMemory.SetNumUninitialized(static_cast<int32>(CompressedGroupSize))
531 Объявляет — const bool bCompressed = ShaderCodeArchive::CompressShaderWithOodle(CompressedGroupMemory.GetData(), CompressedGroupSize, UncompressedGroupMemory, Group.UncompressedSize, InOodleCompressor, InOodleLevel);
532 Вызывает checkf(bCompressed, TEXT("We could not compress the shader group after providing an estimated memory."))
535 Вызывает CompressedGroupMemory.SetNum(CompressedGroupSize, EAllowShrinking::No)
537 Возвращает CompressedGroupMemory
```

<a id="sym-949996"></a>

## UE::IoStore::Private::FIoStoreShaderLibraryProcessor::ConvertToIoStoreShaderLibrary

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 540 · function

```
bool UE::IoStore::Private::FIoStoreShaderLibraryProcessor::ConvertToIoStoreShaderLibrary(FContainerTargetFile & TargetFile,const FSerializedShaderArchiveBuffer & SerializedShaders,const FString & ProjectDir)
```

AST · строки 540–671

```
542 Объявляет — const TCHAR* InFilename = *TargetFile.NormalizedSourcePath;
545 Объявляет — FShaderLibraryNameInfo LibraryNameInfo;
546 Если (!ParseIoStoreShaderLibraryName(LibraryNameInfo, InFilename))
548   Возвращает false
551 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*LibraryNameInfo.GetLibraryName())
554 Объявляет — FIoStoreShaderCodeArchiveHeader IoStoreLibraryHeader;
555 Вызывает FIoStoreShaderCodeArchive::CreateIoStoreShaderCodeArchiveHeader(LibraryNameInfo.ShaderPlatformName, SerializedShaders, IoStoreLibraryHeader)
556 Вызывает checkf(SerializedShaders.ShaderEntries.Num() == IoStoreLibraryHeader.ShaderEntries.Num(), TEXT("IoStore header has different number of shaders (%d) than the original library (%d)"), IoStoreLibraryHeader.ShaderEntries.Num(), SerializedShaders.ShaderEntries.Num())
558 Вызывает checkf(SerializedShaders.ShaderMapEntries.Num() == IoStoreLibraryHeader.ShaderMapEntries.Num(), TEXT("IoStore header has different number of shadermaps (%d) than the original library (%d)"), IoStoreLibraryHeader.ShaderMapEntries.Num(), SerializedShaders.ShaderMapEntries.Num())
563 Объявляет — const int32 GroupCount = IoStoreLibraryHeader.ShaderGroupEntries.Num();
564 Вызывает CodeIoChunks.SetNum(GroupCount)
567 Объявляет — const bool bCompressShaderGroup = ShouldCompressShaderGroups(LibraryNameInfo.ChunkName, ProjectDir);
571 Объявляет — const FIoChunkId LibraryChunkId = ShaderCodeArchive::GetShaderCodeArchiveChunkId(LibraryNameInfo.ChunkName, FName(LibraryNameInfo.GetFormatAndPlatformName()));
573 Вызывает ParallelFor(CodeIoChunks.Num(), [this, &IoStoreLibraryHeader, &SerializedShaders, bCompressShaderGroup, &LibraryChunkId](int32 GroupIndex) { FIoStoreShaderGroupEntry& Group = IoStoreLibraryHeader.ShaderGroupEntries[GroupIndex]; // Decompress all individual shaders of the current group int32 SmallestShaderInGroupByOrdinal = MAX_int32; const TArray<uint8> UncompressedGroupMemory = DecompressGroupedShaders(IoStoreLibraryHeader, Group, SerializedShaders, SmallestShaderInGroupByOrdinal); TArray<uint8> CompressedGroupMemory; uint32 CompressedGroupMemorySize = 0; if (bCompressShaderGroup) { // Now compress the whole group CompressedGroupMemory = CompressShaderGroup(UncompressedGroupMemory.GetData(), Group, this->ShaderOodleCompressor, this->ShaderOodleLevel); CompressedGroupMemorySize = static_cast<uint32>(CompressedGroupMemory.Num()); } // Write out IoChunk for current shader group { FShaderGroupIoChunk& OutCodeIoChunk = this->CodeIoChunks[GroupIndex]; // Fuse the content-based group hash with the library's ChunkId so that the same
				// shader group present in two different libraries produces distinct ChunkIds,
				// preventing collisions in the IoStore container. Both the code chunk and the
				// serialized header entry must use the same scoped id so the runtime can resolve them.
				const FIoChunkId ScopedChunkId = ShaderCodeArchive::GetLibraryScopedShaderGroupChunkId(IoStoreLibraryHeader.ShaderGroupIoHashes[GroupIndex], LibraryChunkId);
				OutCodeIoChunk.ChunkId = ScopedChunkId;
				IoStoreLibraryHeader.ShaderGroupIoHashes[GroupIndex] = ScopedChunkId;
				// This value is the load order factor for the group (the smaller, the more likely), that IoStore will use to sort the chunks.
				// We calculate it as the smallest shader index in the group, which shouldn't be bad. Arguably a better way would be to get the lowest-numbered shadermap that references _any_ shader in the group, // but it's much, much slower to calculate and the resulting order would be likely the same/similar most of the time checkf(SmallestShaderInGroupByOrdinal >= 0 && SmallestShaderInGroupByOrdinal < IoStoreLibraryHeader.ShaderEntries.Num(), TEXT("SmallestShaderInGroupByOrdinal has an invalid value of %d (not within [0, %d) range as expected)"), SmallestShaderInGroupByOrdinal, IoStoreLibraryHeader.ShaderEntries.Num()); OutCodeIoChunk.LoadOrderFactor = static_cast<uint32>(SmallestShaderInGroupByOrdinal); // Copy shader group payload into IoBuffer if (bCompressShaderGroup && CompressedGroupMemorySize < Group.UncompressedSize) { OutCodeIoChunk.CodeIoBuffer = FIoBuffer(CompressedGroupMemorySize); FMemory::Memcpy(OutCodeIoChunk.CodeIoBuffer.GetData(), CompressedGroupMemory.GetData(), CompressedGroupMemorySize); Group.CompressedSize = CompressedGroupMemorySize; } else { // store uncompressed (unlikely, but happens for a 200-byte sized shader that happens to get its own group) OutCodeIoChunk.CodeIoBuffer = FIoBuffer(Group.UncompressedSize); FMemory::Memcpy(OutCodeIoChunk.CodeIoBuffer.GetData(), UncompressedGroupMemory.GetData(), Group.UncompressedSize); Group.CompressedSize = Group.UncompressedSize; } } }, EParallelForFlags::Unbalanced )
629 Вызывает ValidateAndLogShaderGroupStats(LibraryNameInfo, IoStoreLibraryHeader, SerializedShaders)
636 Объявляет — FLargeMemoryWriter IoStoreLibraryAr(0, true);
637 Вызывает FIoStoreShaderCodeArchive::SaveIoStoreShaderCodeArchive(IoStoreLibraryHeader, IoStoreLibraryAr)
638 Записывает в TargetFile.ChunkId значение ShaderCodeArchive::GetShaderCodeArchiveChunkId(LibraryNameInfo.ChunkName, FName(LibraryNameInfo.GetFormatAndPlatformName()))
639 Записывает в TargetFile.SourceSize значение static_cast<uint64>(IoStoreLibraryAr.TotalSize())
640 Вызывает TargetFile.SourceBuffer.Emplace(FIoBuffer(FIoBuffer::AssumeOwnership, IoStoreLibraryAr.ReleaseOwnership(), TargetFile.SourceSize))
643 Вызывает UE_LOGF(LogIoStore, Display, "Save IoStoreShaderCodeArchive '%ls-%ls' with ChunkId '%ls' for target file '%ls'", *LibraryNameInfo.ChunkName, *LibraryNameInfo.GetFormatAndPlatformName(), *LexToString(TargetFile.ChunkId), *TargetFile.NormalizedSourcePath)
649 Объявляет — const int32 ShaderMapCount = IoStoreLibraryHeader.ShaderMapHashes.Num();
650 Вызывает CodeIoChunkMaps.SetNum(ShaderMapCount)
651 Вызывает ParallelFor(CodeIoChunkMaps.Num(), [this, &IoStoreLibraryHeader](int32 ShaderMapIndex) { FShaderGroupIoChunkMap& OutShaderMap = this->CodeIoChunkMaps[ShaderMapIndex]; OutShaderMap.ShaderMapHash = IoStoreLibraryHeader.ShaderMapHashes[ShaderMapIndex]; const FIoStoreShaderMapEntry& ShaderMapEntry = IoStoreLibraryHeader.ShaderMapEntries[ShaderMapIndex]; int32 LookupIndexEnd = ShaderMapEntry.ShaderIndicesOffset + ShaderMapEntry.NumShaders; OutShaderMap.ShaderGroupChunkIds.Reserve(ShaderMapEntry.NumShaders); // worst-case, 1 group == 1 shader for (int32 ShaderLookupIndex = ShaderMapEntry.ShaderIndicesOffset; ShaderLookupIndex < LookupIndexEnd; ++ShaderLookupIndex) { int32 ShaderIndex = IoStoreLibraryHeader.ShaderIndices[ShaderLookupIndex]; int32 GroupIndex = IoStoreLibraryHeader.ShaderEntries[ShaderIndex].ShaderGroupIndex; OutShaderMap.ShaderGroupChunkIds.AddUnique(IoStoreLibraryHeader.ShaderGroupIoHashes[GroupIndex]); } }, EParallelForFlags::Unbalanced )
670 Возвращает true
```

<a id="sym-949997"></a>

## UE::IoStore::Private::FIoStoreShaderLibraryProcessor::ConvertToIoStoreShaderLibrary::__anon74129d760102

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 575 · function

```
UE::IoStore::Private::FIoStoreShaderLibraryProcessor::ConvertToIoStoreShaderLibrary::__anon74129d760102(int32 GroupIndex)
```

Лямбда AST · строки 575–624

```
574 Захват лямбды — [this, &IoStoreLibraryHeader, &SerializedShaders, bCompressShaderGroup, &LibraryChunkId]
576 Объявляет — FIoStoreShaderGroupEntry& Group = IoStoreLibraryHeader.ShaderGroupEntries[GroupIndex];
579 Объявляет — int32 SmallestShaderInGroupByOrdinal = MAX_int32;
580 Объявляет — const TArray<uint8> UncompressedGroupMemory = DecompressGroupedShaders(IoStoreLibraryHeader, Group, SerializedShaders, SmallestShaderInGroupByOrdinal);
582 Объявляет — TArray<uint8> CompressedGroupMemory;
583 Объявляет — uint32 CompressedGroupMemorySize = 0;
584 Если (bCompressShaderGroup)
587   Записывает в CompressedGroupMemory значение CompressShaderGroup(UncompressedGroupMemory.GetData(), Group, this->ShaderOodleCompressor, this->ShaderOodleLevel)
588   Записывает в CompressedGroupMemorySize значение static_cast<uint32>(CompressedGroupMemory.Num())
593 Объявляет — FShaderGroupIoChunk& OutCodeIoChunk = this->CodeIoChunks[GroupIndex];
598 Объявляет — const FIoChunkId ScopedChunkId = ShaderCodeArchive::GetLibraryScopedShaderGroupChunkId(IoStoreLibraryHeader.ShaderGroupIoHashes[GroupIndex], LibraryChunkId);
599 Записывает в OutCodeIoChunk.ChunkId значение ScopedChunkId
600 Записывает в IoStoreLibraryHeader.ShaderGroupIoHashes[GroupIndex] значение ScopedChunkId
604 Вызывает checkf(SmallestShaderInGroupByOrdinal >= 0 && SmallestShaderInGroupByOrdinal < IoStoreLibraryHeader.ShaderEntries.Num(), TEXT("SmallestShaderInGroupByOrdinal has an invalid value of %d (not within [0, %d) range as expected)"), SmallestShaderInGroupByOrdinal, IoStoreLibraryHeader.ShaderEntries.Num())
606 Записывает в OutCodeIoChunk.LoadOrderFactor значение static_cast<uint32>(SmallestShaderInGroupByOrdinal)
610 Если (bCompressShaderGroup && CompressedGroupMemorySize < Group.UncompressedSize)
612   Записывает в OutCodeIoChunk.CodeIoBuffer значение FIoBuffer(CompressedGroupMemorySize)
613   Вызывает FMemory::Memcpy(OutCodeIoChunk.CodeIoBuffer.GetData(), CompressedGroupMemory.GetData(), CompressedGroupMemorySize)
614   Записывает в Group.CompressedSize значение CompressedGroupMemorySize
616 Иначе
619   Записывает в OutCodeIoChunk.CodeIoBuffer значение FIoBuffer(Group.UncompressedSize)
620   Вызывает FMemory::Memcpy(OutCodeIoChunk.CodeIoBuffer.GetData(), UncompressedGroupMemory.GetData(), Group.UncompressedSize)
621   Записывает в Group.CompressedSize значение Group.UncompressedSize
```

<a id="sym-949998"></a>

## UE::IoStore::Private::FIoStoreShaderLibraryProcessor::ConvertToIoStoreShaderLibrary::__anon74129d760202

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 653 · function

```
UE::IoStore::Private::FIoStoreShaderLibraryProcessor::ConvertToIoStoreShaderLibrary::__anon74129d760202(int32 ShaderMapIndex)
```

Лямбда AST · строки 653–665

```
652 Захват лямбды — [this, &IoStoreLibraryHeader]
654 Объявляет — FShaderGroupIoChunkMap& OutShaderMap = this->CodeIoChunkMaps[ShaderMapIndex];
655 Записывает в OutShaderMap.ShaderMapHash значение IoStoreLibraryHeader.ShaderMapHashes[ShaderMapIndex]
656 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = IoStoreLibraryHeader.ShaderMapEntries[ShaderMapIndex];
657 Объявляет — int32 LookupIndexEnd = ShaderMapEntry.ShaderIndicesOffset + ShaderMapEntry.NumShaders;
658 Вызывает OutShaderMap.ShaderGroupChunkIds.Reserve(ShaderMapEntry.NumShaders)
659 Цикл — for (int32 ShaderLookupIndex = ShaderMapEntry.ShaderIndicesOffset; ShaderLookupIndex < LookupIndexEnd; ++ShaderLookupIndex)
661   Объявляет — int32 ShaderIndex = IoStoreLibraryHeader.ShaderIndices[ShaderLookupIndex];
662   Объявляет — int32 GroupIndex = IoStoreLibraryHeader.ShaderEntries[ShaderIndex].ShaderGroupIndex;
663   Вызывает OutShaderMap.ShaderGroupChunkIds.AddUnique(IoStoreLibraryHeader.ShaderGroupIoHashes[GroupIndex])
```

<a id="sym-949999"></a>

## UE::IoStore::Private::FContainerTargetFileIterator::BuildChunkdIdToDependencyTreeDepthMap

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 686 · function

```
void UE::IoStore::Private::FContainerTargetFileIterator::BuildChunkdIdToDependencyTreeDepthMap(const FChunkDependencyTreeNode & TreeNode,TMap<int32,int32> & OutChunkIdToTreeDepthMap,int32 TreeDepth=0)
```

AST · строки 686–693

```
688 Записывает в OutChunkIdToTreeDepthMap.Add(TreeNode.ChunkID) значение TreeDepth
689 Перебор — for (const FChunkDependencyTreeNode& ChildTreeNode : TreeNode.ChildNodes)
691   Вызывает FContainerTargetFileIterator::BuildChunkdIdToDependencyTreeDepthMap(ChildTreeNode, OutChunkIdToTreeDepthMap, TreeDepth + 1)
```

<a id="sym-950000"></a>

## UE::IoStore::Private::FContainerTargetFileIterator::FContainerTargetFileIterator

Source/Developer/IoStoreUtilities/Private/IoStoreShaderLibraryProcessor.cpp, строка 696 · prototype

```
UE::IoStore::Private::FContainerTargetFileIterator::FContainerTargetFileIterator()
```

Явное объявление · строки 696–696

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

