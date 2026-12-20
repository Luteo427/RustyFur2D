# Записи 1519001–1520000

[По модулям](README.md) · [Предыдущий том](symbols-1519.md) · [Следующий том](symbols-1521.md)

<a id="sym-1519001"></a>

## FRadAudioInfo::~FRadAudioInfo

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 16 · prototype

```
FRadAudioInfo::~FRadAudioInfo()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518987)

<a id="sym-1519002"></a>

## FRadAudioInfo::ParseHeader

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 19 · prototype

```
bool FRadAudioInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518992)

Комментарий исходника

```
~ Begin IStreamedCompressedInfo Interface
```

<a id="sym-1519003"></a>

## FRadAudioInfo::GetFrameSize

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 20 · prototype

```
int32 FRadAudioInfo::GetFrameSize()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518994)

<a id="sym-1519004"></a>

## FRadAudioInfo::GetMaxFrameSizeSamples

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 21 · prototype

```
uint32 FRadAudioInfo::GetMaxFrameSizeSamples() const
```

[Разбор связанной реализации](symbols-1519.md#sym-1518989)

<a id="sym-1519005"></a>

## FRadAudioInfo::CreateDecoder

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 22 · prototype

```
bool FRadAudioInfo::CreateDecoder()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518993)

<a id="sym-1519006"></a>

## FRadAudioInfo::SeekToTime

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 23 · prototype

```
void FRadAudioInfo::SeekToTime(const float SeekToTimeSeconds)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518990)

<a id="sym-1519007"></a>

## FRadAudioInfo::SeekToFrame

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 24 · prototype

```
void FRadAudioInfo::SeekToFrame(const uint32 SeekTimeFrames)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518991)

<a id="sym-1519008"></a>

## FRadAudioInfo::PrepareToLoop

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 25 · prototype

```
void FRadAudioInfo::PrepareToLoop()
```

[Разбор связанной реализации](symbols-1519.md#sym-1518988)

<a id="sym-1519009"></a>

## FRadAudioInfo::Decode

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 26 · prototype

```
FDecodeResult FRadAudioInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

[Разбор связанной реализации](symbols-1519.md#sym-1518995)

<a id="sym-1519010"></a>

## FRadAudioInfo::HasError

Source/Runtime/RadAudioCodec/Module/Public/RadAudioInfo.h, строка 27 · prototype

```
bool FRadAudioInfo::HasError() const
```

[Разбор связанной реализации](symbols-1519.md#sym-1518996)

<a id="sym-1519011"></a>

## RadAGetSeekTableSizeOnDisk

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 62 · function

```
uint32_t RadAGetSeekTableSizeOnDisk(const RadAFileHeader * FileHeader)
```

AST · строки 62–70

```
64 Если (FileHeader == 0 || FileHeader->seek_table_entry_count == 0)
65   Возвращает 0
67 Объявляет — uint32_t seek_table_bits = FileHeader->bits_for_seek_table_samples + FileHeader->bits_for_seek_table_bytes;
68 Объявляет — uint32_t seek_table_bytes = 8 * ((seek_table_bits * FileHeader->seek_table_entry_count + 63) / 64);
69 Возвращает seek_table_bytes
```

<a id="sym-1519012"></a>

## RadAGetBytesToOpen

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 78 · function

```
uint32_t RadAGetBytesToOpen(const RadAFileHeader * FileHeader)
```

AST · строки 78–88

```
80 Если (FileHeader == 0)
81   Возвращает 0
82 Объявляет — uint32_t SizeWithoutSeekTable = sizeof(RadAFileHeader) + FileHeader->rada_header_bytes;
83 Если (FileHeader->seek_table_entry_count)
85   Возвращает SizeWithoutSeekTable + sizeof(RadASeekTableHeader) + RadAGetSeekTableSizeOnDisk(FileHeader)
87 Возвращает SizeWithoutSeekTable
```

<a id="sym-1519013"></a>

## RadAGetOffsetToSeekTable

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 90 · function

```
uint32_t RadAGetOffsetToSeekTable(const RadAFileHeader * FileHeader)
```

AST · строки 90–96

```
92 Если (FileHeader == 0 || FileHeader->seek_table_entry_count == 0)
94   Возвращает 0
95 Возвращает sizeof(RadAFileHeader) + sizeof(RadASeekTableHeader) + FileHeader->rada_header_bytes
```

<a id="sym-1519014"></a>

## RadAGetFileHeader

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 101 · prototype

```
const RadAFileHeader * RadAGetFileHeader(const uint8_t * InFileData,size_t InFileDataLenBytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519040)

Комментарий исходника

```
Returns a pointer to the file header from the given data. The header will be validated.
This function needs at least sizeof(RadAFileHeader) passed to it to succeed. If insufficient
data is provided, or the header is incorrect in any way, 0 is returned.
```

<a id="sym-1519015"></a>

## RadAGetSeekTableHeader

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 102 · prototype

```
const RadASeekTableHeader * RadAGetSeekTableHeader(const uint8_t * InFileData,size_t InFileDataLenBytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519041)

<a id="sym-1519016"></a>

## RadAGetFileHeaderFromContainer

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 105 · function

```
const RadAFileHeader * RadAGetFileHeaderFromContainer(const RadAContainer * InContainer)
```

AST · строки 105–105

```
105 Возвращает (const RadAFileHeader*)InContainer
```

<a id="sym-1519017"></a>

## RadAStripSeekTable

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 109 · prototype

```
size_t RadAStripSeekTable(uint8_t * InFileData,size_t InFileDataLenBytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519043)

Комментарий исходника

```
Removes the seek table, if present, from the given file and returns the new size of the data.
Returns 0 on invalid file.
```

<a id="sym-1519018"></a>

## RadAGetMemoryNeededToOpen

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 118 · prototype

```
int32_t RadAGetMemoryNeededToOpen(const uint8_t * InFileData,size_t InFileDataLenBytes,uint32_t * OutMemoryRequired)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519044)

Комментарий исходника

```
Gets the size of the RadAContainer to pass to RadAOpenDecoder. You use this to determine how much to allocate
for the entirely of the decoder structure (note: you are responsible for allocating seek table space yourself)
returns:
0 on success
-1 on bad data
>0 is the amount of file data we need to make progress in getting the result. This can happen multiple times
in a row.
```

<a id="sym-1519019"></a>

## RadAOpenDecoder

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 126 · prototype

```
int32_t RadAOpenDecoder(const uint8_t * InFileData,size_t InFileDataLenBytes,RadAContainer * InContainer,size_t InContainerBytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519045)

Комментарий исходника

```
InData is the file data loaded in to memory. The amount to read is specified by RadABytesToOpen(). InContainer
must be allocated to the size specified by RadAGetMemoryNeeded. When done decoding, no function needs to be called,
just free the container.
RadAContainer* Container = malloc(RadAGetMemoryNeeded());
RadAOpenDecoder(FileData, FileDataSize, Container, RadAGetMemoryNeeded());
Returns 1 on success, 0 on fail.
```

<a id="sym-1519020"></a>

## SeekTableEnumerationState::SeekTableEnumerationState

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 132 · function

```
SeekTableEnumerationState::SeekTableEnumerationState()
```

AST · строки 132–132

```
132 Записывает в state[0] значение state[1] = 0
```

<a id="sym-1519021"></a>

## RadADecodeSeekTable

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 184 · prototype

```
RadASeekTableReturn RadADecodeSeekTable(const RadAFileHeader * InFileHeader,const RadASeekTableHeader * InSeekHeader,uint8_t * InSeekTableData,size_t InSeekTableDataLenBytes,bool InSeekTableIs64Bits,SeekTableEnumerationState * InOutEnumerationState,uint8_t * OutSeekTableSamples,uint8_t * OutSeekTableBytes,size_t * OutConsumed)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519047)

Комментарий исходника

```
Iteratively decode the seek table in to your own management structures. This is to facilitate allocating during opening or needing a large stack.

InData is the on disk encoded seek table. This is offset from the beginning of the file at RadABytesToOpen(). This can be streamed
in chunks, but to get the entire table you'll need to overall provide RadASeekTableSizeOnDisk() to the function (at which point
it will return ::Done.

OutSeekTableSamples and OutSeekTableBytes need to be point to arrays of either uint32s or uint64s based on whether InSeekTableIs64Bits, of
size InFileHeader->seek_table_entry_count.

OutConsumed will emit how much of the buffer got consumed this run. This might not be completely consumed before more data is needed.

You can of course just pass the entire seek table in one go.

Roughly:


SeekTableEnumerationState EnumState;
for (;;)
{
    size_t bytes_consumed = 0;
    RadASeekTableReturn result = RadADecodeSeekTable(file_header, seek_table_buffer, seek_table_buffer_valid_bytes, false, &EnumState, ptr_to_samples, ptr_to_bytes, &bytes_consumed);
     
    if (result == RadASeekTableReturn::Done)
        break;
    if (result != RadASeekTableReturn::NeedsMoreData)
        return failure;

    seek_table_bytes_remaining -= bytes_consumed;
    seek_table_buffer_valid -= bytes_consumed;
    if (seek_table_bytes_remaining == 0)
        return MilesDecoderOpenReturnFail; // they asked for more data but exceed what they said they'd need!
}
```

<a id="sym-1519022"></a>

## RadADirectSeekTableLookup

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 195 · prototype

```
size_t RadADirectSeekTableLookup(const uint8_t * InFileData,size_t InFileDataLenBytes,uint64_t InTargetFrame,size_t * OutFrameAtLocation,size_t * OutFrameBlockSize)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519052)

Комментарий исходника

```
Look up where a given frame is in the file without doing a full decoder open. This is a binary search on the seek table
and should be fairly fast.
The return is 0 on failure, or the byte location of the encoded block that will provide the given frame. OutFrameAtLocation
returns the frame that first gets emitted when decoding starts at that location, and OutFrameBlockSize will return the size
required to decode the first block at that location.

NOTE!! OutFrameBlockSize will allow you to decode at least 1 block, however due to the mDCT nature of the codec,
one block must be "wasted" to prime the decoder before it starts to emit. So do not expect to get the desired frame out
after one decode, and you may need more than that amount. That just gets you *a* block.
```

<a id="sym-1519023"></a>

## RadASeekTableLookup

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 198 · prototype

```
size_t RadASeekTableLookup(const RadAContainer * InContainer,uint64_t InTargetFrame,size_t * OutFrameAtLocation,size_t * OutFrameBlockSize)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519051)

Комментарий исходника

```
Same as above, except if you've opened the decoder.
```

<a id="sym-1519024"></a>

## RadAExamineBlock

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 211 · prototype

```
RadAExamineBlockResult RadAExamineBlock(const RadAContainer * InContainer,const uint8_t * InBuffer,size_t InBufferLenBytes,uint32_t * OutBufferLenBytesNeeded)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519053)

Комментарий исходника

```
Examine encoded data to determine how much data is needed to decode the next block.
```

<a id="sym-1519025"></a>

## RadANotifySeek

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 214 · prototype

```
void RadANotifySeek(RadAContainer * InContainer)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519054)

Комментарий исходника

```
This function must be called before RadADecodeBlock if data from the file is not provided sequentially.
```

<a id="sym-1519026"></a>

## RadADecodeBlock

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 236 · prototype

```
int16_t RadADecodeBlock(RadAContainer * InContainer,const uint8_t * InBuffer,size_t InBufferLenBytes,float * InOutputBuffer,size_t InOutBufferStrideInFloats,size_t * OutConsumedBytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519055)

Комментарий исходника

```
Decode a single block of encoded rad audio data.

The data provided shoulid have passed a RadAExamineBlock check beforehand.
The return value is the number of frames decoded, or one of RadADecodeBlock_Error or
RadADecodeBlock_Done, which indicates end of file.

At most RadADecodeBlock_MaxOutputFrames will be emitted into the output buffer.

It is normal for 0 frames to get emitted after a seek or the beginning of the file.

InBuffer should be advanced by OutConsumedBytes, which should then point at the next
block to pass to RadAExamineBlock.
```

<a id="sym-1519027"></a>

## RadAInterleave

Source/Runtime/RadAudioCodec/SDK/Include/rada_decode.h, строка 243 · prototype

```
void RadAInterleave(int16_t * output,float const ** inputs,uint32_t input_count,uint32_t samples)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519056)

<a id="sym-1519028"></a>

## RadAGetBuildVersion

Source/Runtime/RadAudioCodec/SDK/Include/rada_encode.h, строка 52 · prototype

```
uint32_t RadAGetBuildVersion()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519103)

Комментарий исходника

```
Return the build version that the library was compiled with. This should match RADA_BUILD_VERSION!
```

<a id="sym-1519029"></a>

## RadAErrorString

Source/Runtime/RadAudioCodec/SDK/Include/rada_encode.h, строка 56 · prototype

```
const char * RadAErrorString(uint8_t InError)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519102)

Комментарий исходника

```
Pass in one of the above values to get a human readable error, returned
as a utf8 string.
```

<a id="sym-1519030"></a>

## EncodeRadAFile

Source/Runtime/RadAudioCodec/SDK/Include/rada_encode.h, строка 78 · prototype

```
uint8_t EncodeRadAFile(void * InPcmData,uint64_t InPcmDataLen,uint32_t InPcmRate,uint8_t InPcmChannels,uint8_t InQuality,uint8_t InSeamlessLooping,uint8_t InGenerateSeekTable,uint16_t InSeekTableMaxEntries,RadACompressAllocFnType * InMemAlloc,RadACompressFreeFnType * InMemFree,void ** OutData,uint64_t * OutDataLen)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519101)

<a id="sym-1519031"></a>

## RadASampleRateFromEnum

Source/Runtime/RadAudioCodec/SDK/Include/rada_file_header.h, строка 59 · function

```
uint32_t RadASampleRateFromEnum(ERadASampleRate InRate)
```

AST · строки 59–69

```
61 Выбор ветви — switch (InRate)
63   Ветка ERadASampleRate::Rate_24000
63     Возвращает 24000
64   Ветка ERadASampleRate::Rate_32000
64     Возвращает 32000
65   Ветка ERadASampleRate::Rate_44100
65     Возвращает 44100
66   Ветка ERadASampleRate::Rate_48000
66     Возвращает 48000
67   Ветка default
67     Возвращает 0
```

<a id="sym-1519032"></a>

## Container_StreamCount

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 20 · function

```
uint8_t Container_StreamCount(RadAContainer * rada)
```

AST · строки 20–20

```
20 Возвращает (rada->Header.channels + 1) >> 1
```

<a id="sym-1519033"></a>

## Container_Decoders

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 21 · function

```
RadAudioDecoder ** Container_Decoders(RadAContainer * rada)
```

AST · строки 21–21

```
21 Возвращает (RadAudioDecoder**)(rada + 1)
```

<a id="sym-1519034"></a>

## Container_Decoders

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 22 · function

```
RadAudioDecoder ** Container_Decoders(const RadAContainer * rada)
```

AST · строки 22–22

```
22 Возвращает (RadAudioDecoder**)(rada + 1)
```

<a id="sym-1519035"></a>

## Container_DecoderMemory

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 23 · function

```
uint8_t * Container_DecoderMemory(RadAContainer * rada)
```

AST · строки 23–26

```
25 Возвращает (uint8_t*)(Container_Decoders(rada) + Container_StreamCount(rada))
```

<a id="sym-1519036"></a>

## Container_SeekHeader

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 27 · function

```
RadASeekTableHeader * Container_SeekHeader(RadAContainer * rada)
```

AST · строки 27–30

```
29 Возвращает rada->OffsetToSeekHeader ? (RadASeekTableHeader*)((uint8_t*)rada + rada->OffsetToSeekHeader) : 0
```

<a id="sym-1519037"></a>

## Container_SeekHeader

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 31 · function

```
const RadASeekTableHeader * Container_SeekHeader(const RadAContainer * rada)
```

AST · строки 31–34

```
33 Возвращает rada->OffsetToSeekHeader ? (const RadASeekTableHeader*)((uint8_t*)rada + rada->OffsetToSeekHeader) : 0
```

<a id="sym-1519038"></a>

## Container_SeekTable

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 35 · function

```
uint8_t * Container_SeekTable(RadAContainer * rada)
```

AST · строки 35–38

```
37 Возвращает rada->OffsetToSeekHeader ? (uint8_t*)(Container_SeekHeader(rada) + 1) : 0
```

<a id="sym-1519039"></a>

## Container_SeekTable

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 39 · function

```
const uint8_t * Container_SeekTable(const RadAContainer * rada)
```

AST · строки 39–42

```
41 Возвращает rada->OffsetToSeekHeader ? (const uint8_t*)(Container_SeekHeader(rada) + 1) : 0
```

<a id="sym-1519040"></a>

## RadAGetFileHeader

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 48 · function

```
const RadAFileHeader * RadAGetFileHeader(const uint8_t * InData,size_t InDataSize)
```

AST · строки 48–70

```
50 Если (InDataSize < sizeof(RadAFileHeader))
51   Возвращает 0
53 Если (InData == 0)
54   Возвращает 0
56 Объявляет — const RadAFileHeader* FileHeader = (const RadAFileHeader*)InData;
59 Если (FileHeader->tag != 'RADA')
60   Возвращает 0
63 Если (FileHeader->version > 1)
64   Возвращает 0
66 Если (FileHeader->channels > RADA_MAX_CHANNELS)
67   Возвращает 0
69 Возвращает FileHeader
```

<a id="sym-1519041"></a>

## RadAGetSeekTableHeader

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 72 · function

```
const RadASeekTableHeader * RadAGetSeekTableHeader(const uint8_t * InData,size_t InDataSize)
```

AST · строки 72–82

```
74 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(InData, InDataSize);
75 Если (FileHeader == 0 || FileHeader->seek_table_entry_count == 0)
76   Возвращает 0
78 Если (InDataSize < (sizeof(RadAFileHeader) + sizeof(RadASeekTableHeader)))
79   Возвращает 0
81 Возвращает (const RadASeekTableHeader*)(FileHeader + 1)
```

<a id="sym-1519042"></a>

## align8

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 85 · function

```
size_t align8(size_t n)
```

AST · строки 85–85

```
85 Возвращает (n + 7) & ~7
```

<a id="sym-1519043"></a>

## RadAStripSeekTable

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 87 · function

```
size_t RadAStripSeekTable(uint8_t * InData,size_t InDataSize)
```

AST · строки 87–128

```
89 Объявляет — RadAFileHeader* FileHeader = (RadAFileHeader*)RadAGetFileHeader(InData, InDataSize);
90 Если (FileHeader == 0 || InDataSize != FileHeader->file_size)
91   Возвращает 0
93 Если (FileHeader->seek_table_entry_count == 0)
94   Возвращает InDataSize
113 Объявляет — size_t OffsetToData = RadAGetBytesToOpen(FileHeader);
114 Объявляет — size_t BytesToRemove = RadAGetSeekTableSizeOnDisk(FileHeader) + sizeof(RadASeekTableHeader);
115 Объявляет — size_t EncodedDataSize = InDataSize - OffsetToData;
118 Вызывает memmove(InData + sizeof(RadAFileHeader), InData + sizeof(RadAFileHeader) + sizeof(RadASeekTableHeader), FileHeader->rada_header_bytes)
121 Вызывает memmove(InData + sizeof(RadAFileHeader) + FileHeader->rada_header_bytes, InData + OffsetToData, EncodedDataSize)
124 Записывает в FileHeader->seek_table_entry_count значение 0
125 Обновляет FileHeader->file_size операцией -= с BytesToRemove
127 Возвращает InDataSize - BytesToRemove
```

<a id="sym-1519044"></a>

## RadAGetMemoryNeededToOpen

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 130 · function

```
int32_t RadAGetMemoryNeededToOpen(const uint8_t * InData,size_t InDataSize,uint32_t * OutMemoryRequired)
```

AST · строки 130–187

```
132 Если (OutMemoryRequired == 0)
133   Возвращает -1
135 Если (InDataSize < sizeof(RadAFileHeader))
136   Возвращает sizeof(RadAFileHeader)
147 Объявляет — const RadAFileHeader* FileHeader = (const RadAFileHeader*)InData;
148 Объявляет — uint8_t StreamCount = (FileHeader->channels + 1) >> 1;
150 Объявляет — const RadASeekTableHeader* SeekHeader = FileHeader->seek_table_entry_count ? (const RadASeekTableHeader*)(FileHeader + 1) : 0;
153 Объявляет — const uint8_t* StreamHeaders = SeekHeader ? (const uint8_t*)(SeekHeader + 1) : (const uint8_t*)(FileHeader + 1);
157 Объявляет — size_t BytesToStreamHeaders = StreamHeaders - InData;
158 Если (BytesToStreamHeaders + FileHeader->rada_header_bytes > InDataSize)
159   Возвращает sizeof(RadAFileHeader) + FileHeader->rada_header_bytes
161 Объявляет — size_t RemainingHeaderBytes = FileHeader->rada_header_bytes;
162 Объявляет — size_t CodecMemoryRequired = 0;
163 Цикл — for (uint8_t StreamIndex = 0; StreamIndex < StreamCount; StreamIndex++)
165   Если (RemainingHeaderBytes < 64)
166     Возвращает -1
168   Обновляет CodecMemoryRequired операцией += с align8(RadAudioDecoderMemoryRequired((uint8_t*)StreamHeaders, RemainingHeaderBytes))
169   Объявляет — RadAudioInfo Info = {};
170   Объявляет — size_t HeaderSizeBytes = RadAudioDecoderGetInfoHeader((uint8_t*)StreamHeaders, RemainingHeaderBytes, &Info);
171   Если (HeaderSizeBytes == 0 || HeaderSizeBytes > RemainingHeaderBytes)
173     Возвращает -1
174   Обновляет RemainingHeaderBytes операцией -= с HeaderSizeBytes
175   Обновляет StreamHeaders операцией += с HeaderSizeBytes
178 Объявляет — size_t TotalMemoryRequired = sizeof(RadAContainer) + CodecMemoryRequired + sizeof(RadAudioDecoder*) * StreamCount;
179 Если (SeekHeader)
180   Обновляет TotalMemoryRequired операцией += с sizeof(RadASeekTableHeader) + RadAGetSeekTableSizeOnDisk(FileHeader)
182 Если (TotalMemoryRequired >= ~0U)
183   Возвращает -1
185 Записывает в *OutMemoryRequired значение (uint32_t)TotalMemoryRequired
186 Возвращает 0
```

<a id="sym-1519045"></a>

## RadAOpenDecoder

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 190 · function

```
int32_t RadAOpenDecoder(const uint8_t * InData,size_t InDataSize,RadAContainer * InContainerPtr,size_t InContainerBytes)
```

AST · строки 190–265

```
192 Если (InContainerBytes < sizeof(RadAContainer))
193   Возвращает 0
195 Объявляет — RadAContainer* Container = (RadAContainer*)InContainerPtr;
198 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(InData, InDataSize);
199 Если (FileHeader == 0)
200   Возвращает 0
202 Записывает в Container->Header значение *FileHeader
204 Если (InDataSize < RadAGetBytesToOpen(&Container->Header))
205   Возвращает 0
208 Объявляет — uint32_t StreamHeaderBytes = Container->Header.rada_header_bytes;
211 Объявляет — uint8_t StreamCount = Container_StreamCount(Container);
212 Если (StreamHeaderBytes > (uint32_t)(RADAUDIO_STREAM_HEADER_SIZE * StreamCount))
213   Возвращает 0
215 Объявляет — uint32_t MemoryRequired = 0;
216 Если (RadAGetMemoryNeededToOpen(InData, InDataSize, &MemoryRequired) != 0 || MemoryRequired > InContainerBytes)
219   Возвращает 0
222 Объявляет — uint8_t* ContainerEnd = (uint8_t*)InContainerPtr + InContainerBytes;
224 Объявляет — RadAudioDecoder** Decomps = Container_Decoders(Container);
225 Объявляет — uint8_t* StreamMemory = Container_DecoderMemory(Container);
227 Если (StreamMemory + StreamHeaderBytes >= ContainerEnd)
228   Возвращает 0
230 Объявляет — uint32_t RemainingHeaderBytes = StreamHeaderBytes;
231 Объявляет — const uint8_t* HeaderBytes = InData + sizeof(RadAFileHeader) + (Container->Header.seek_table_entry_count ? sizeof(RadASeekTableHeader) : 0);
233 Цикл — for (uint8_t stream = 0; stream < StreamCount; stream++)
235   Если (RemainingHeaderBytes < 64)
236     Возвращает 0
238   Объявляет — size_t codec_bytes = RadAudioDecoderMemoryRequired((uint8_t*)HeaderBytes, RemainingHeaderBytes);
239   Если (StreamMemory + codec_bytes > ContainerEnd)
240     Возвращает 0
242   Объявляет — size_t header_bytes_this_stream = 0;
243   Записывает в Decomps[stream] значение RadAudioDecoderOpen((uint8_t*)HeaderBytes, RemainingHeaderBytes, StreamMemory, codec_bytes, &header_bytes_this_stream)
244   Если (Decomps[stream] == 0 || header_bytes_this_stream > RemainingHeaderBytes)
245     Возвращает 0
247   Обновляет HeaderBytes операцией += с header_bytes_this_stream
248   Обновляет RemainingHeaderBytes операцией -= с (uint32_t)header_bytes_this_stream
250   Обновляет StreamMemory операцией += с align8(codec_bytes)
253 Объявляет — const RadASeekTableHeader* SeekHeader = RadAGetSeekTableHeader(InData, InDataSize);
254 Если (SeekHeader)
257   Записывает в Container->OffsetToSeekHeader значение (StreamMemory - (uint8_t*)Container)
258   Записывает в *Container_SeekHeader(Container) значение *SeekHeader
259   Вызывает memcpy(Container_SeekTable(Container), InData + RadAGetOffsetToSeekTable(FileHeader), RadAGetSeekTableSizeOnDisk(FileHeader))
262 Если (RemainingHeaderBytes != 0)
263   Возвращает 0
264 Возвращает 1
```

<a id="sym-1519046"></a>

## BitContainerExtract

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 267 · function

```
bool BitContainerExtract(const uint8_t * bit_data,size_t bit_data_len_words,uint64_t bit_position,uint32_t bit_count,uint64_t & out_bits)
```

AST · строки 267–305

```
270 Объявляет — uint64_t base_bit = bit_position;
271 Объявляет — uint64_t base_word = base_bit / 64;
272 Объявляет — uint64_t base_offset = base_bit - base_word * 64;
274 Если (base_word >= bit_data_len_words)
275   Возвращает false
277 Объявляет — uint64_t output = 0;
279 Объявляет — uint64_t bits_avail = 64 - base_offset;
281 Объявляет — uint64_t bits_from_first = bit_count;
282 Если (bits_from_first > bits_avail)
283   Записывает в bits_from_first значение bits_avail
285 Объявляет — uint64_t bits_to_clear = 64 - (base_offset + bits_from_first);
286 Объявляет — uint64_t read_bits;
287 Вызывает memcpy(&read_bits, bit_data + base_word*8, 8)
288 Записывает в output значение (read_bits << bits_to_clear) >> (bits_to_clear + base_offset)
290 Если (bits_from_first != bit_count)
293   Операция — base_word++
294   Если (base_word >= bit_data_len_words)
295     Возвращает false
297   Записывает в base_offset значение 0
298   Записывает в bits_to_clear значение 64 - (bit_count - bits_from_first)
300   Вызывает memcpy(&read_bits, bit_data + base_word*8, 8)
301   Обновляет output операцией |= с ((read_bits << bits_to_clear) >> bits_to_clear) << bits_from_first
303 Записывает в out_bits значение output
304 Возвращает true
```

<a id="sym-1519047"></a>

## RadADecodeSeekTable

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 321 · function

```
RadASeekTableReturn RadADecodeSeekTable(const RadAFileHeader * InFileHeader,const RadASeekTableHeader * InSeekHeader,uint8_t * InData,size_t InDataLenBytes,bool InSeekTableIs64Bits,SeekTableEnumerationState * InOutEnumerationState,uint8_t * OutSeekTableSamples,uint8_t * OutSeekTableBytes,size_t * OutConsumed)
```

AST · строки 321–412

```
323 Если (InOutEnumerationState == 0 || OutSeekTableBytes == 0 || OutSeekTableSamples == 0 || InData == 0 || InDataLenBytes == 0 || InFileHeader == 0 || InSeekHeader == 0 || OutConsumed == 0)
331   Возвращает RadASeekTableReturn::InvalidParam
335 Объявляет — size_t DataLenWords = InDataLenBytes / 8;
337 Объявляет — SeekTableEnumerationStateInternal EnumState;
338 Вызывает memcpy(&EnumState, InOutEnumerationState, sizeof(SeekTableEnumerationState))
339 Если (EnumState.done)
341   Записывает в *OutConsumed значение 0
342   Возвращает RadASeekTableReturn::Done
345 Объявляет — const uint8_t sample_bits = InFileHeader->bits_for_seek_table_samples;
346 Объявляет — const uint8_t byte_bits = InFileHeader->bits_for_seek_table_bytes;
347 Объявляет — const uint8_t sample_shift_bits = InFileHeader->shift_bits_for_seek_table_samples;
349 Объявляет — uint32_t offset_to_data = RadAGetBytesToOpen(InFileHeader);
350 Объявляет — int64_t avg_index = InFileHeader->seek_table_entry_count/2;
352 Цикл — for (; EnumState.seek_table_position < InFileHeader->seek_table_entry_count; EnumState.seek_table_position++)
355   Объявляет — uint64_t request_bit_position = (sample_bits + byte_bits) * EnumState.seek_table_position;
356   Обновляет request_bit_position операцией -= с EnumState.consumed_qwords * 64
358   Объявляет — uint64_t sample_biased_error = 0;
359   Объявляет — uint64_t byte_biased_error = 0;
360   Если (BitContainerExtract(InData, DataLenWords, request_bit_position, sample_bits, sample_biased_error) == false || BitContainerExtract(InData, DataLenWords, request_bit_position + sample_bits, byte_bits, byte_biased_error) == false)
365     Объявляет — uint64_t base_need_qword = request_bit_position / 64;
366     Если (base_need_qword)
367       Операция — base_need_qword--
369     Записывает в *OutConsumed значение base_need_qword * 8
371     Обновляет EnumState.consumed_qwords операцией += с base_need_qword
372     Вызывает memcpy(InOutEnumerationState, &EnumState, sizeof(SeekTableEnumerationState))
373     Возвращает RadASeekTableReturn::NeedsMoreData
376   Объявляет — int64_t sample_predicted = InSeekHeader->sample_intercept + ((int64_t)EnumState.seek_table_position - avg_index) * InSeekHeader->sample_line_slope[0] / InSeekHeader->sample_line_slope[1];
377   Объявляет — int64_t sample_unbiased_error = sample_biased_error + InSeekHeader->sample_bias;
378   Объявляет — uint64_t sample_result = (sample_predicted + sample_unbiased_error) << sample_shift_bits;
380   Объявляет — int64_t byte_predicted = InSeekHeader->byte_intercept + ((int64_t)EnumState.seek_table_position - avg_index) * InSeekHeader->byte_line_slope[0] / InSeekHeader->byte_line_slope[1];
381   Объявляет — int64_t byte_unbiased_error = byte_biased_error + InSeekHeader->byte_bias;
382   Объявляет — uint64_t byte_result = (byte_predicted + byte_unbiased_error) + offset_to_data;
384   Если (InSeekTableIs64Bits)
386     Вызывает memcpy(OutSeekTableSamples + sizeof(uint64_t) * EnumState.seek_table_position, &sample_result, sizeof(uint64_t))
387     Вызывает memcpy(OutSeekTableBytes + sizeof(uint64_t) * EnumState.seek_table_position, &byte_result, sizeof(uint64_t))
389   Иначе
391     Если (sample_result > ~0U || byte_result > ~0U)
393       Возвращает RadASeekTableReturn::Needs64Bits
395     Объявляет — uint32_t sample_32 = (uint32_t)sample_result;
396     Объявляет — uint32_t byte_32 = (uint32_t)byte_result;
398     Вызывает memcpy(OutSeekTableSamples + sizeof(uint32_t) * EnumState.seek_table_position, &sample_32, sizeof(uint32_t))
399     Вызывает memcpy(OutSeekTableBytes + sizeof(uint32_t) * EnumState.seek_table_position, &byte_32, sizeof(uint32_t))
403 Записывает в EnumState.done значение 1
404 Вызывает memcpy(InOutEnumerationState, &EnumState, sizeof(SeekTableEnumerationState))
406 Объявляет — uint64_t request_bit_position = ((sample_bits + byte_bits) * EnumState.seek_table_position + 63) & ~63;
407 Обновляет request_bit_position операцией -= с EnumState.consumed_qwords * 64
408 Объявляет — uint64_t last_success_qword = (request_bit_position) / 64;
409 Записывает в *OutConsumed значение last_success_qword * 8
411 Возвращает RadASeekTableReturn::Done
```

<a id="sym-1519048"></a>

## RadAEvaluateSeekTableSamplePosition

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 414 · function

```
uint64_t RadAEvaluateSeekTableSamplePosition(const RadAFileHeader * InFileHeader,const RadASeekTableHeader * InSeekHeader,const uint8_t * InSeekTable,size_t InSeekTableQWords,uint32_t InIndex)
```

AST · строки 414–426

```
416 Объявляет — int32_t avg_index = InFileHeader->seek_table_entry_count / 2;
417 Объявляет — uint64_t request_bit_position = (InFileHeader->bits_for_seek_table_samples + InFileHeader->bits_for_seek_table_bytes) * InIndex;
419 Объявляет — uint64_t sample_biased_error = 0;
420 Вызывает BitContainerExtract(InSeekTable, InSeekTableQWords, request_bit_position, InFileHeader->bits_for_seek_table_samples, sample_biased_error)
422 Объявляет — int64_t sample_predicted = InSeekHeader->sample_intercept + ((int64_t)InIndex - avg_index) * InSeekHeader->sample_line_slope[0] / InSeekHeader->sample_line_slope[1];
423 Объявляет — int64_t sample_unbiased_error = sample_biased_error + InSeekHeader->sample_bias;
424 Объявляет — uint64_t sample_result = (sample_predicted + sample_unbiased_error) << InFileHeader->shift_bits_for_seek_table_samples;
425 Возвращает sample_result
```

<a id="sym-1519049"></a>

## RadAEvaluateSeekTableBytePosition

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 428 · function

```
uint64_t RadAEvaluateSeekTableBytePosition(const RadAFileHeader * InFileHeader,const RadASeekTableHeader * InSeekHeader,const uint8_t * InSeekTable,size_t InSeekTableQWords,uint32_t InIndex)
```

AST · строки 428–441

```
430 Объявляет — int32_t avg_index = InFileHeader->seek_table_entry_count / 2;
432 Объявляет — uint64_t request_bit_position = (InFileHeader->bits_for_seek_table_samples + InFileHeader->bits_for_seek_table_bytes) * InIndex;
434 Объявляет — uint64_t biased_error = 0;
435 Вызывает BitContainerExtract(InSeekTable, InSeekTableQWords, request_bit_position + InFileHeader->bits_for_seek_table_samples, InFileHeader->bits_for_seek_table_bytes, biased_error)
437 Объявляет — int64_t predicted = InSeekHeader->byte_intercept + ((int64_t)InIndex - avg_index) * InSeekHeader->byte_line_slope[0] / InSeekHeader->byte_line_slope[1];
438 Объявляет — int64_t unbiased_error = biased_error + InSeekHeader->byte_bias;
439 Объявляет — uint64_t result = (predicted + unbiased_error);
440 Возвращает result
```

<a id="sym-1519050"></a>

## RadASeekTableLookupInternal

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 443 · function

```
size_t RadASeekTableLookupInternal(const RadAFileHeader * InFileHeader,const RadASeekTableHeader * InSeekHeader,const uint8_t * InSeekTableData,size_t InSeekTableSizeBytes,uint64_t InTargetFrame,size_t * OutFrameAtLocation,size_t * OutFrameBlockSize)
```

AST · строки 443–497

```
445 Если (InTargetFrame >= InFileHeader->frame_count)
446   Записывает в InTargetFrame значение InFileHeader->frame_count - 1
448 Объявляет — size_t seek_table_qwords = InSeekTableSizeBytes / 8;
452 Объявляет — uint32_t block_index = 0;
453 Объявляет — uint32_t count = InFileHeader->seek_table_entry_count;
454 Цикл с условием — while (count > 0)
456   Объявляет — uint32_t examine = block_index;
457   Объявляет — uint32_t step = count / 2;
458   Обновляет examine операцией += с step
459   Объявляет — uint64_t sample_for_index = RadAEvaluateSeekTableSamplePosition(InFileHeader, InSeekHeader, InSeekTableData, seek_table_qwords, examine);
460   Если (!(InTargetFrame < sample_for_index))
463     Записывает в block_index значение examine + 1
464     Обновляет count операцией -= с step + 1
466   Иначе
467     Записывает в count значение step
473 Если (block_index)
474   Операция — block_index--
476 Если (OutFrameAtLocation)
477   Записывает в *OutFrameAtLocation значение RadAEvaluateSeekTableSamplePosition(InFileHeader, InSeekHeader, InSeekTableData, seek_table_qwords, block_index)
477 Операция — ;
479 Объявляет — uint64_t byte_result = RadAEvaluateSeekTableBytePosition(InFileHeader, InSeekHeader, InSeekTableData, seek_table_qwords, block_index);
481 Если (OutFrameBlockSize)
486   Объявляет — size_t next_entry_bytes = 0;
487   Если ((block_index + 1) < InFileHeader->seek_table_entry_count)
488     Записывает в next_entry_bytes значение RadAEvaluateSeekTableBytePosition(InFileHeader, InSeekHeader, InSeekTableData, seek_table_qwords, block_index + 1)
489   Иначе
490     Записывает в next_entry_bytes значение InFileHeader->file_size - RadAGetBytesToOpen(InFileHeader)
492   Записывает в *OutFrameBlockSize значение next_entry_bytes - byte_result
495 Возвращает byte_result + RadAGetBytesToOpen(InFileHeader)
```

<a id="sym-1519051"></a>

## RadASeekTableLookup

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 500 · function

```
size_t RadASeekTableLookup(const RadAContainer * InContainer,uint64_t InTargetFrame,size_t * OutFrameAtLocation,size_t * OutFrameBlockSize)
```

AST · строки 500–514

```
502 Если (InContainer == 0 || InContainer->OffsetToSeekHeader == 0)
504   Возвращает 0
506 Объявляет — const RadAFileHeader* FileHeader = &InContainer->Header;
507 Если (InTargetFrame >= FileHeader->frame_count)
508   Записывает в InTargetFrame значение FileHeader->frame_count - 1
510 Объявляет — const RadASeekTableHeader* SeekHeader = Container_SeekHeader(InContainer);
511 Объявляет — const uint8_t* SeekData = Container_SeekTable(InContainer);
513 Возвращает RadASeekTableLookupInternal(FileHeader, SeekHeader, SeekData, RadAGetSeekTableSizeOnDisk(FileHeader), InTargetFrame, OutFrameAtLocation, OutFrameBlockSize)
```

<a id="sym-1519052"></a>

## RadADirectSeekTableLookup

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 519 · function

```
size_t RadADirectSeekTableLookup(const uint8_t * InFileData,size_t InFileDataLenBytes,uint64_t InTargetFrame,size_t * OutFrameAtLocation,size_t * OutFrameBlockSize)
```

AST · строки 519–541

```
524 Объявляет — const RadAFileHeader* FileHeader = RadAGetFileHeader(InFileData, InFileDataLenBytes);
525 Если (FileHeader == 0)
526   Возвращает 0
528 Объявляет — const RadASeekTableHeader* SeekHeader = RadAGetSeekTableHeader(InFileData, InFileDataLenBytes);
529 Если (SeekHeader == 0)
530   Возвращает 0
532 Объявляет — uint32_t bytes_to_seek_table = RadAGetOffsetToSeekTable(FileHeader);
533 Объявляет — uint32_t seek_table_len = RadAGetSeekTableSizeOnDisk(FileHeader);
535 Объявляет — uint32_t bytes_to_evaluate = bytes_to_seek_table + seek_table_len;
536 Если (InFileDataLenBytes < bytes_to_evaluate)
537   Возвращает 0
539 Объявляет — const uint8_t* seek_table_bytes = InFileData + bytes_to_seek_table;
540 Возвращает RadASeekTableLookupInternal(FileHeader, SeekHeader, seek_table_bytes, seek_table_len, InTargetFrame, OutFrameAtLocation, OutFrameBlockSize)
```

<a id="sym-1519053"></a>

## RadAExamineBlock

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 553 · function

```
RadAExamineBlockResult RadAExamineBlock(const RadAContainer * rada,const uint8_t * input_reservoir,size_t input_reservoir_len,uint32_t * out_input_reservoir_needed)
```

AST · строки 553–633

```
555 Объявляет — size_t original_input_reservoir_len = input_reservoir_len;
556 Если (input_reservoir_len < input_reservoir_min_size)
558   Если (out_input_reservoir_needed)
559     Записывает в *out_input_reservoir_needed значение input_reservoir_min_size
560   Возвращает RadAExamineBlockResult::Incomplete
564 Объявляет — uint32_t header_check;
565 Вызывает memcpy(&header_check, input_reservoir, 4)
566 Если (header_check == 'RADA')
570   Объявляет — constexpr size_t offset_to_bytes_for_first_decode = offsetof(RadAFileHeader, bytes_for_first_decode);
572   Операция — static_assert(offset_to_bytes_for_first_decode == 4, "incorrect offset in RadAFileHeader!");
574   Объявляет — uint32_t bytes_for_first_decode;
575   Вызывает memcpy(&bytes_for_first_decode, input_reservoir + offset_to_bytes_for_first_decode, 4)
577   Если (out_input_reservoir_needed)
578     Записывает в *out_input_reservoir_needed значение bytes_for_first_decode
580   Если (input_reservoir_len < bytes_for_first_decode)
581     Возвращает RadAExamineBlockResult::Incomplete
582   Возвращает RadAExamineBlockResult::Valid
585 Если (input_reservoir[0] != RADA_SYNC_BYTE)
586   Возвращает RadAExamineBlockResult::Invalid
588 Операция — input_reservoir++
589 Операция — input_reservoir_len--
591 Объявляет — uint16_t multi_stream_bytes = 0;
592 Если (rada->Header.channels > 2)
595   Вызывает memcpy(&multi_stream_bytes, input_reservoir, 2)
596   Обновляет input_reservoir операцией += с 2
597   Обновляет input_reservoir_len операцией -= с 2
601 Объявляет — int chunk_length_result = RadAudioDecoderGetChunkLength(Container_Decoders(rada)[0], input_reservoir, input_reservoir_len);
602 Если (chunk_length_result < 0)
604   Если (chunk_length_result == RADAUDIO_DECODER_INCOMPLETE_DATA)
608     Если (out_input_reservoir_needed)
609       Записывает в *out_input_reservoir_needed значение input_reservoir_min_size * 2
610     Возвращает RadAExamineBlockResult::Incomplete
612   Возвращает RadAExamineBlockResult::Invalid
615 Объявляет — uint32_t total_frame_size = multi_stream_bytes + chunk_length_result;
617 Если (total_frame_size > rada->Header.max_block_size)
618   Возвращает RadAExamineBlockResult::Invalid
620 Если (out_input_reservoir_needed)
621   Записывает в *out_input_reservoir_needed значение (uint32_t)(total_frame_size + (original_input_reservoir_len - input_reservoir_len))
623 Если (input_reservoir_len < total_frame_size)
624   Возвращает RadAExamineBlockResult::Incomplete
626 Если (input_reservoir_len > total_frame_size)
629   Если (input_reservoir[total_frame_size] != RADA_SYNC_BYTE)
630     Возвращает RadAExamineBlockResult::Invalid
632 Возвращает RadAExamineBlockResult::Valid
```

<a id="sym-1519054"></a>

## RadANotifySeek

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 635 · function

```
void RadANotifySeek(RadAContainer * rada)
```

AST · строки 635–643

```
637 Объявляет — uint8_t stream_count = Container_StreamCount(rada);
638 Цикл — for (uint8_t stream_index = 0; stream_index < stream_count; stream_index++)
640   Вызывает RadAudioDecoderDidSeek(Container_Decoders(rada)[stream_index])
```

<a id="sym-1519055"></a>

## RadADecodeBlock

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 650 · function

```
int16_t RadADecodeBlock(RadAContainer * rada,const uint8_t * input_reservoir,size_t input_reservoir_len,float * output_reservoir,size_t output_reservoir_stride_in_floats,size_t * consumed_bytes)
```

AST · строки 650–713

```
659 Объявляет — const uint8_t* input_buffer = input_reservoir;
660 Операция — input_buffer++
661 Операция — input_reservoir_len--
663 Объявляет — uint8_t stream_count = Container_StreamCount(rada);
664 Если (stream_count > 1)
666   Обновляет input_buffer операцией += с 2
667   Обновляет input_reservoir_len операцией -= с 2
673 Объявляет — float* current_output_reservoir = output_reservoir;
674 Объявляет — int16_t decoded_samples = 0;
675 Цикл — for (uint8_t stream_index = 0; stream_index < stream_count; stream_index++)
677   Объявляет — float* channel_outputs[2];
679   Записывает в channel_outputs[0] значение current_output_reservoir
680   Обновляет current_output_reservoir операцией += с output_reservoir_stride_in_floats
681   Записывает в channel_outputs[1] значение current_output_reservoir
682   Обновляет current_output_reservoir операцией += с output_reservoir_stride_in_floats
684   Объявляет — int chunk_length_result = RadAudioDecoderGetChunkLength(Container_Decoders(rada)[stream_index], input_buffer, input_reservoir_len);
685   Если ((uint32_t)chunk_length_result > input_reservoir_len)
686     Возвращает RadADecodeBlock_Error
688   Объявляет — size_t codec_consumed_bytes = 0;
689   Объявляет — int got_samples = RadAudioDecoderDecodeChunk(Container_Decoders(rada)[stream_index], input_buffer, input_reservoir_len, &codec_consumed_bytes, channel_outputs, 1024);
690   Если (got_samples == RADAUDIO_DECODER_AT_EOF)
692     Записывает в *consumed_bytes значение 0
693     Возвращает RadADecodeBlock_Done
696   Если (got_samples < 0)
697     Возвращает RadADecodeBlock_Error
698   Если (decoded_samples && got_samples != decoded_samples)
699     Возвращает RadADecodeBlock_Error
700   Если (decoded_samples > 1024)
701     Возвращает RadADecodeBlock_Error
702   Записывает в decoded_samples значение (int16_t)got_samples
704   Если (input_reservoir_len < codec_consumed_bytes)
705     Возвращает RadADecodeBlock_Error
707   Обновляет input_buffer операцией += с codec_consumed_bytes
708   Обновляет input_reservoir_len операцией -= с codec_consumed_bytes
711 Записывает в *consumed_bytes значение input_buffer - input_reservoir
712 Возвращает decoded_samples
```

<a id="sym-1519056"></a>

## RadAInterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_decode.cpp, строка 717 · function

```
void RadAInterleave(int16_t * output,float const ** inputs,uint32_t input_count,uint32_t samples)
```

Передаёт управление RadAudioInterleave с аргументами  output, inputs, input_count, samples . Сам вызов записан как отдельная инструкция.

AST · строки 717–720

```
719 Вызывает RadAudioInterleave( output, inputs, input_count, samples )
```

<a id="sym-1519057"></a>

## __anon1b7abdd30111::sanity

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 17 · function

```
void __anon1b7abdd30111::sanity(bool to_test)
```

AST · строки 17–21

```
19 Если (to_test == false)
20   Записывает в *(volatile int*)0 значение 0
```

<a id="sym-1519058"></a>

## __anon1b7abdd30111::UInt64Array::construct

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 33 · function

```
void __anon1b7abdd30111::UInt64Array::construct(allocator_fn_type * _memalloc,free_fn_type * _memfree)
```

AST · строки 33–33

```
33 Записывает в data значение nullptr
33 Записывает в count значение allocated = 0
33 Записывает в memalloc значение _memalloc
33 Записывает в memfree значение _memfree
```

<a id="sym-1519059"></a>

## __anon1b7abdd30111::UInt64Array::destroy

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 34 · function

```
void __anon1b7abdd30111::UInt64Array::destroy()
```

Передаёт управление memfree с аргументами data. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает memfree(data)
```

<a id="sym-1519060"></a>

## __anon1b7abdd30111::UInt64ArrayLowerBound

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 37 · function

```
size_t __anon1b7abdd30111::UInt64ArrayLowerBound(UInt64Array * sa,uint64_t search_value)
```

AST · строки 37–55

```
39 Объявляет — uint64_t* first = sa->data;
40 Объявляет — size_t count = sa->count;
41 Цикл с условием — while (count > 0)
43   Объявляет — uint64_t* it = first;
44   Объявляет — size_t step = count / 2;
45   Обновляет it операцией += с step
46   Если (*it < search_value)
48     Записывает в first значение it + 1
49     Обновляет count операцией -= с step + 1
51   Иначе
52     Записывает в count значение step
54 Возвращает first - sa->data
```

<a id="sym-1519061"></a>

## __anon1b7abdd30111::UInt64ArrayMakeFit

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 57 · function

```
void __anon1b7abdd30111::UInt64ArrayMakeFit(UInt64Array * sa,size_t count_to_add)
```

AST · строки 57–73

```
59 Если (sa->count + count_to_add <= sa->allocated)
60   Завершает вызов без значения
62 Объявляет — size_t new_allocated = sa->allocated * 2;
63 Если (new_allocated < count_to_add)
64   Записывает в new_allocated значение count_to_add
65 Если (new_allocated < 16)
66   Записывает в new_allocated значение 16
68 Объявляет — size_t* new_data = (size_t*)sa->memalloc(sizeof(size_t) * new_allocated);
69 Вызывает memcpy(new_data, sa->data, sizeof(size_t)*sa->count)
70 Вызывает sa->memfree(sa->data)
71 Записывает в sa->data значение (uint64_t*)new_data
72 Записывает в sa->allocated значение (uint64_t)new_allocated
```

<a id="sym-1519062"></a>

## __anon1b7abdd30111::UInt64ArrayAdd

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 75 · function

```
void __anon1b7abdd30111::UInt64ArrayAdd(UInt64Array * sa,size_t to_add)
```

AST · строки 75–80

```
77 Вызывает UInt64ArrayMakeFit(sa, 1)
78 Записывает в sa->data[sa->count] значение to_add
79 Операция — sa->count++
```

<a id="sym-1519063"></a>

## __anon1b7abdd30111::UInt64ArrayFree

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 82 · function

```
void __anon1b7abdd30111::UInt64ArrayFree(UInt64Array * sa)
```

AST · строки 82–86

```
84 Вызывает sa->memfree(sa->data)
85 Записывает в sa->data значение 0
85 Записывает в sa->count значение 0
85 Записывает в sa->allocated значение 0
```

<a id="sym-1519064"></a>

## __anon1b7abdd30111::MemBufferEntry::extra_needed

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 95 · function

```
size_t __anon1b7abdd30111::MemBufferEntry::extra_needed(size_t request_size) const
```

AST · строки 95–95

```
95 Возвращает (count + request_size <= allocated) ? 0 : (request_size - (allocated - count))
```

<a id="sym-1519065"></a>

## __anon1b7abdd30111::MemBuffer::construct

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 106 · function

```
void __anon1b7abdd30111::MemBuffer::construct(allocator_fn_type * _memalloc,free_fn_type * _memfree)
```

AST · строки 106–106

```
106 Записывает в head значение tail = nullptr
106 Записывает в total_bytes значение 0
106 Записывает в memalloc значение _memalloc
106 Записывает в memfree значение _memfree
```

<a id="sym-1519066"></a>

## __anon1b7abdd30111::MemBuffer::destroy

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 107 · function

```
void __anon1b7abdd30111::MemBuffer::destroy()
```

AST · строки 107–119

```
109 Объявляет — MemBufferEntry* entry = head;
110 Цикл с условием — while (entry)
112   Объявляет — MemBufferEntry* next = entry->next;
113   Вызывает memfree(entry)
114   Записывает в entry значение next
116 Записывает в total_bytes значение 0
117 Записывает в head значение 0
118 Записывает в tail значение 0
```

<a id="sym-1519067"></a>

## __anon1b7abdd30111::MemBufferMakeFit

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 126 · function

```
MemBufferEntry * __anon1b7abdd30111::MemBufferMakeFit(MemBuffer * mem,size_t amount_needed)
```

AST · строки 126–167

```
128 Если (mem->tail == nullptr)
131   Объявляет — size_t allocate_amount = membuffer_default_buffer_size;
132   Если (amount_needed > allocate_amount)
133     Записывает в amount_needed значение allocate_amount
136   Объявляет — MemBufferEntry* entry = (MemBufferEntry*)mem->memalloc(sizeof(MemBufferEntry) + allocate_amount);
137   Записывает в entry->allocated значение allocate_amount
138   Записывает в entry->count значение 0
139   Записывает в entry->next значение 0
140   Записывает в mem->head значение entry
141   Записывает в mem->tail значение entry
142   Возвращает entry
146 Объявляет — MemBufferEntry* existing = mem->tail;
147 Объявляет — size_t extra_needed = existing->extra_needed(amount_needed);
148 Если (extra_needed == 0)
149   Возвращает existing
153 Если (extra_needed < membuffer_default_buffer_size)
154   Записывает в extra_needed значение membuffer_default_buffer_size
156 Объявляет — MemBufferEntry* new_entry = (MemBufferEntry*)mem->memalloc(sizeof(MemBufferEntry) + extra_needed);
157 Записывает в new_entry->allocated значение extra_needed
158 Записывает в new_entry->count значение 0
159 Записывает в new_entry->next значение 0
160 Записывает в mem->tail->next значение new_entry
161 Записывает в mem->tail значение new_entry
164 Если (existing->allocated == existing->count)
165   Возвращает new_entry
166 Возвращает existing
```

<a id="sym-1519068"></a>

## __anon1b7abdd30111::MemBufferAdd

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 171 · function

```
void __anon1b7abdd30111::MemBufferAdd(MemBuffer * mem,void * data,size_t data_len)
```

AST · строки 171–192

```
173 Обновляет mem->total_bytes операцией += с data_len
175 Объявляет — MemBufferEntry* dest = MemBufferMakeFit(mem, data_len);
176 Объявляет — size_t extra_needed = dest->extra_needed(data_len);
177 Если (extra_needed == 0)
180   Вызывает memcpy(dest->bytes + dest->count, data, data_len)
181   Обновляет dest->count операцией += с data_len
182   Завершает вызов без значения
186 Объявляет — size_t bytes_first = data_len - extra_needed;
187 Вызывает memcpy(dest->bytes + dest->count, data, bytes_first)
188 Обновляет dest->count операцией += с bytes_first
189 Записывает в dest значение dest->next
190 Вызывает memcpy(dest->bytes, (uint8_t*)data + bytes_first, extra_needed)
191 Обновляет dest->count операцией += с extra_needed
```

<a id="sym-1519069"></a>

## __anon1b7abdd30111::MemBufferCopy

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 197 · function

```
MemBufferEntry * __anon1b7abdd30111::MemBufferCopy(MemBuffer * dest,MemBuffer * source,MemBufferEntry * source_entry,size_t start_offset,size_t byte_count,size_t * end_offset)
```

AST · строки 197–224

```
200 Цикл с условием — while (byte_count)
202   Объявляет — size_t available_bytes = source_entry->count - start_offset;
203   Вызывает sanity(available_bytes != 0)
204   Если (available_bytes == 0)
205     Возвращает nullptr
206   Объявляет — size_t from_this = byte_count;
207   Если (available_bytes < from_this)
208     Записывает в from_this значение available_bytes
210   Вызывает MemBufferAdd(dest, source_entry->bytes + start_offset, from_this)
212   Обновляет byte_count операцией -= с from_this
213   Обновляет start_offset операцией += с from_this
215   Если (start_offset == source_entry->count)
217     Записывает в source_entry значение source_entry->next
218     Записывает в start_offset значение 0
222 Записывает в *end_offset значение start_offset
223 Возвращает source_entry
```

<a id="sym-1519070"></a>

## __anon1b7abdd30111::MemBufferCanCopyDirect

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 229 · function

```
uint8_t * __anon1b7abdd30111::MemBufferCanCopyDirect(MemBuffer * mem,size_t data_len)
```

AST · строки 229–236

```
231 Объявляет — MemBufferEntry* dest = MemBufferMakeFit(mem, data_len);
232 Объявляет — size_t extra_needed = dest->extra_needed(data_len);
233 Если (extra_needed == 0)
234   Возвращает dest->bytes + dest->count
235 Возвращает nullptr
```

<a id="sym-1519071"></a>

## __anon1b7abdd30111::MemBufferCommitDirect

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 240 · function

```
void __anon1b7abdd30111::MemBufferCommitDirect(MemBuffer * mem,size_t data_len)
```

AST · строки 240–246

```
243 Объявляет — MemBufferEntry* dest = mem->tail;
244 Обновляет dest->count операцией += с data_len
245 Обновляет mem->total_bytes операцией += с data_len
```

<a id="sym-1519072"></a>

## __anon1b7abdd30111::MemBufferWriteBuffer

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 251 · function

```
uint8_t * __anon1b7abdd30111::MemBufferWriteBuffer(MemBuffer * mem,uint8_t * buffer)
```

AST · строки 251–263

```
253 Объявляет — uint8_t* write_cursor = buffer;
254 Объявляет — MemBufferEntry* entry = mem->head;
255 Цикл с условием — while (entry)
257   Объявляет — MemBufferEntry* next = entry->next;
258   Вызывает memcpy(write_cursor, entry->bytes, entry->count)
259   Обновляет write_cursor операцией += с entry->count
260   Записывает в entry значение next
262 Возвращает write_cursor
```

<a id="sym-1519073"></a>

## __anon1b7abdd30111::SeekTableBufferTrim

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 267 · function

```
bool __anon1b7abdd30111::SeekTableBufferTrim(UInt64Array * samples,UInt64Array * offsets,size_t max_entry_count)
```

AST · строки 267–319

```
269 Вызывает sanity(offsets->count == samples->count)
271 Цикл с условием — while (samples->count > max_entry_count)
274   Объявляет — size_t read_index = 0;
275   Объявляет — size_t write_index = 0;
276   Цикл с условием — while (read_index < samples->count)
279     Объявляет — uint64_t total_samples = samples->data[read_index];
280     Если (read_index + 1 < samples->count)
282       Обновляет total_samples операцией += с samples->data[read_index + 1]
285     Если (total_samples > 65535)
289       Возвращает false
292     Записывает в samples->data[write_index] значение total_samples
295     Объявляет — uint64_t total_offsets = offsets->data[read_index];
296     Если (read_index + 1 < offsets->count)
298       Обновляет total_offsets операцией += с offsets->data[read_index + 1]
301     Если (total_offsets > 65535)
305       Возвращает false
308     Записывает в offsets->data[write_index] значение total_offsets
310     Операция — write_index++
311     Обновляет read_index операцией += с 2
314   Записывает в samples->count значение write_index
315   Записывает в offsets->count значение write_index
318 Возвращает true
```

<a id="sym-1519074"></a>

## __anon1b7abdd30111::BitContainer::construct

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 329 · function

```
void __anon1b7abdd30111::BitContainer::construct(allocator_fn_type * allocator_fn,free_fn_type * free_fn)
```

AST · строки 329–335

```
331 Вызывает container.construct(allocator_fn, free_fn)
332 Записывает в working_bits значение 0
333 Записывает в working_bit_count значение 0
334 Записывает в total_bit_count значение 0
```

<a id="sym-1519075"></a>

## __anon1b7abdd30111::BitContainer::destroy

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 336 · function

```
void __anon1b7abdd30111::BitContainer::destroy()
```

Передаёт управление container.destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает container.destroy()
```

<a id="sym-1519076"></a>

## __anon1b7abdd30111::BitContainerExtract

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 342 · function

```
uint64_t __anon1b7abdd30111::BitContainerExtract(BitContainer * bit_container,uint64_t bit_position,uint32_t bit_count)
```

AST · строки 342–371

```
345 Объявляет — uint64_t base_bit = bit_position;
346 Объявляет — uint64_t base_word = base_bit / 64;
347 Объявляет — uint64_t base_offset = base_bit - base_word * 64;
349 Вызывает sanity(base_word < bit_container->container.count)
350 Объявляет — uint64_t output = 0;
352 Объявляет — uint64_t bits_avail = 64 - base_offset;
354 Объявляет — uint64_t bits_from_first = bit_count;
355 Если (bits_from_first > bits_avail)
356   Записывает в bits_from_first значение bits_avail
358 Объявляет — uint64_t bits_to_clear = 64 - (base_offset + bits_from_first);
359 Записывает в output значение (bit_container->container.data[base_word] << bits_to_clear) >> (bits_to_clear + base_offset)
361 Если (bits_from_first != bit_count)
364   Операция — base_word++
365   Записывает в base_offset значение 0
366   Записывает в bits_to_clear значение 64 - (bit_count - bits_from_first)
368   Обновляет output операцией |= с ((bit_container->container.data[base_word] << bits_to_clear) >> bits_to_clear) << bits_from_first
370 Возвращает output
```

<a id="sym-1519077"></a>

## __anon1b7abdd30111::BitContainerPut

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 373 · function

```
void __anon1b7abdd30111::BitContainerPut(BitContainer * bit_container,uint64_t bits,uint32_t bit_count_to_add)
```

AST · строки 373–402

```
375 Обновляет bit_container->total_bit_count операцией += с bit_count_to_add
378 Объявляет — uint64_t sanitized_bits = (bits << (64 - bit_count_to_add)) >> (64 - bit_count_to_add);
381 Обновляет bit_container->working_bits операцией |= с sanitized_bits << bit_container->working_bit_count
384 Обновляет bit_container->working_bit_count операцией += с bit_count_to_add
387 Если (bit_container->working_bit_count >= 64)
390   Вызывает UInt64ArrayAdd(&bit_container->container, bit_container->working_bits)
393   Обновляет bit_container->working_bit_count операцией -= с 64
394   Записывает в bit_container->working_bits значение 0
397   Если (bit_container->working_bit_count)
399     Записывает в bit_container->working_bits значение sanitized_bits >> (bit_count_to_add - bit_container->working_bit_count)
```

<a id="sym-1519078"></a>

## __anon1b7abdd30111::BitContainerFlush

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 405 · function

```
void __anon1b7abdd30111::BitContainerFlush(BitContainer * bit_container)
```

AST · строки 405–412

```
407 Объявляет — uint32_t bits_remaining_in_working = (64 - bit_container->working_bit_count) & (64 - 1);
408 Если (bits_remaining_in_working)
410   Вызывает BitContainerPut(bit_container, 0, bits_remaining_in_working)
```

<a id="sym-1519079"></a>

## __anon1b7abdd30111::FPStateScope::FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 420 · prototype

```
__anon1b7abdd30111::FPStateScope::FPStateScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1519080"></a>

## __anon1b7abdd30111::FPStateScope::~FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 421 · prototype

```
__anon1b7abdd30111::FPStateScope::~FPStateScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1519081"></a>

## __anon1b7abdd30111::FPStateScope::FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 425 · function

```
__anon1b7abdd30111::FPStateScope::FPStateScope()
```

AST · строки 425–432

```
427 Записывает в saved_state значение _mm_getcsr()
431 Вызывает _mm_setcsr(_MM_MASK_MASK /* all exceptions masked */ | _MM_ROUND_NEAREST | _MM_FLUSH_ZERO_OFF)
```

<a id="sym-1519082"></a>

## __anon1b7abdd30111::FPStateScope::~FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 434 · function

```
__anon1b7abdd30111::FPStateScope::~FPStateScope()
```

Передаёт управление _mm_setcsr с аргументами saved_state. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает _mm_setcsr(saved_state)
```

<a id="sym-1519083"></a>

## __anon1b7abdd30111::read_fpcr

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 444 · function

```
U32 __anon1b7abdd30111::read_fpcr()
```

AST · строки 444–449

```
448 Возвращает (U32)_ReadStatusReg(ARM64_FPCR)
```

<a id="sym-1519084"></a>

## __anon1b7abdd30111::write_fpcr

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 451 · function

```
void __anon1b7abdd30111::write_fpcr(U32 state)
```

Передаёт управление _WriteStatusReg с аргументами ARM64_FPCR, state. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает _WriteStatusReg(ARM64_FPCR, state)
```

<a id="sym-1519085"></a>

## __anon1b7abdd30111::read_fpcr

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 458 · function

```
U32 __anon1b7abdd30111::read_fpcr()
```

AST · строки 458–465

```
462 Объявляет — U64 value;
463 Операция — __asm__ volatile("mrs %0, fpcr" : "=r"(value))
464 Возвращает (U32)value
```

<a id="sym-1519086"></a>

## __anon1b7abdd30111::write_fpcr

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 467 · function

```
void __anon1b7abdd30111::write_fpcr(U32 state)
```

AST · строки 467–471

```
469 Объявляет — U64 state64 = state;
470 Операция — __asm__ volatile("msr fpcr, %0" : : "r"(state64))
```

<a id="sym-1519087"></a>

## __anon1b7abdd30111::FPStateScope::FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 479 · function

```
__anon1b7abdd30111::FPStateScope::FPStateScope()
```

AST · строки 479–485

```
481 Записывает в saved_state значение read_fpcr()
484 Вызывает write_fpcr(0)
```

<a id="sym-1519088"></a>

## __anon1b7abdd30111::FPStateScope::~FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 487 · function

```
__anon1b7abdd30111::FPStateScope::~FPStateScope()
```

Передаёт управление write_fpcr с аргументами saved_state. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает write_fpcr(saved_state)
```

<a id="sym-1519089"></a>

## __anon1b7abdd30111::FPStateScope::FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 494 · function

```
__anon1b7abdd30111::FPStateScope::FPStateScope()
```

AST · строки 494–497

```
495 Инициализирует — : saved_state(0)
496 Пустое тело функции.
```

<a id="sym-1519090"></a>

## __anon1b7abdd30111::FPStateScope::~FPStateScope

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 499 · function

```
__anon1b7abdd30111::FPStateScope::~FPStateScope()
```

AST · строки 499–501

```
500 Пустое тело функции.
```

<a id="sym-1519091"></a>

## __anon1b7abdd30111::GetBitsToShift

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 506 · function

```
uint8_t __anon1b7abdd30111::GetBitsToShift(uint64_t val)
```

AST · строки 506–517

```
509 Объявляет — static uint8_t const lut[16] = { 4,0,1,0, 2,0,1,0, 3,0,1,0, 2,0,1,0 };
511 Объявляет — uint8_t nz = 0;
512 Если ((val & 0xffffffff) == 0)
512   Обновляет nz операцией += с 32
512   Обновляет val операцией >>= с 32
513 Если ((val & 0x0000ffff) == 0)
513   Обновляет nz операцией += с 16
513   Обновляет val операцией >>= с 16
514 Если ((val & 0x000000ff) == 0)
514   Обновляет nz операцией += с 8
514   Обновляет val операцией >>= с 8
515 Если ((val & 0x0000000f) == 0)
515   Обновляет nz операцией += с 4
515   Обновляет val операцией >>= с 4
516 Возвращает nz + lut[val & 0xf]
```

<a id="sym-1519092"></a>

## __anon1b7abdd30111::GetBitsRequiredToSend

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 520 · function

```
uint8_t __anon1b7abdd30111::GetBitsRequiredToSend(uint64_t value)
```

AST · строки 520–536

```
522 Объявляет — uint8_t bits = 0;
524 Если (value & 0xffffffff00000000ULL)
524   Обновляет bits операцией += с 32
524   Обновляет value операцией >>= с 32
525 Если (value & 0xffff0000U)
525   Обновляет bits операцией += с 16
525   Обновляет value операцией >>= с 16
526 Если (value & 0xff00)
526   Обновляет bits операцией += с 8
526   Обновляет value операцией >>= с 8
527 Если (value & 0xf0)
527   Обновляет bits операцией += с 4
527   Обновляет value операцией >>= с 4
528 Объявляет — static U8 table[16] = { // 0 1 10 11 100 101 110 111 0, 1, 2, 2, 3, 3, 3, 3, // 1000 1001 1010 1011 1100 1101 1110 1111 4, 4, 4, 4, 4, 4, 4, 4 };
534 Возвращает bits + table[value & 0xf]
```

<a id="sym-1519093"></a>

## __anon1b7abdd30111::align4

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 538 · function

```
size_t __anon1b7abdd30111::align4(size_t in)
```

AST · строки 538–538

```
538 Возвращает (in + 3) & ~3
```

<a id="sym-1519094"></a>

## __anon1b7abdd30111::align64

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 539 · function

```
size_t __anon1b7abdd30111::align64(size_t in)
```

AST · строки 539–539

```
539 Возвращает (in + 63) & ~63
```

<a id="sym-1519095"></a>

## __anon1b7abdd30111::LinearRegressionDeltasToBits

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 548 · function

```
void __anon1b7abdd30111::LinearRegressionDeltasToBits(UInt64Array * resolved_deltas,uint8_t delta_shift,uint64_t * deltas,size_t count,LineEquation * out_regression,uint8_t * out_bits_per_entry)
```

AST · строки 548–627

```
552 Записывает в resolved_deltas->count значение 0
554 Если (count == 0)
556   Записывает в out_regression->intercept значение 0
557   Записывает в out_regression->slope_numerator значение 0
558   Записывает в out_regression->slope_denomenator значение 1
559   Записывает в out_regression->bias значение 0
560   Записывает в *out_bits_per_entry значение 0
561   Завершает вызов без значения
566 Объявляет — uint64_t delta_sum = 0;
567 Объявляет — uint64_t resolved_delta_sum = 0;
568 Цикл — for (size_t index = 0; index < count; index++)
570   Вызывает UInt64ArrayAdd(resolved_deltas, delta_sum)
572   Обновляет resolved_delta_sum операцией += с resolved_deltas->data[index]
573   Обновляет delta_sum операцией += с deltas[index] >> delta_shift
576 Объявляет — int64_t resolved_delta_avg = resolved_delta_sum / count;
577 Объявляет — int64_t index_avg = count / 2;
580 Объявляет — int64_t beta_numerator = 0;
581 Объявляет — int64_t beta_denomenator = 0;
582 Цикл — for (size_t index = 0; index < count; index++)
584   Обновляет beta_numerator операцией += с (index - index_avg) * (resolved_deltas->data[index] - resolved_delta_avg)
585   Обновляет beta_denomenator операцией += с (index - index_avg) * (index - index_avg)
597 Объявляет — int64_t bias = resolved_deltas->data[0] - (resolved_delta_avg + (beta_numerator * (0 - index_avg)) / beta_denomenator);
598 Цикл — for (size_t index = 1; index < count; index++)
600   Объявляет — int64_t estimated_seek_table = resolved_delta_avg + (beta_numerator * ((int64_t)index - index_avg)) / beta_denomenator;
601   Объявляет — int64_t error = resolved_deltas->data[index] - estimated_seek_table;
603   Если (error < bias)
604     Записывает в bias значение error
608 Объявляет — uint8_t max_bits_required = 0;
609 Цикл — for (size_t index = 0; index < count; index++)
611   Объявляет — int64_t estimated_seek_table = resolved_delta_avg + (beta_numerator * ((int64_t)index - index_avg)) / beta_denomenator;
612   Объявляет — int64_t error = resolved_deltas->data[index] - estimated_seek_table;
613   Объявляет — int64_t biased_error = error - bias;
615   Объявляет — uint8_t bits_required = GetBitsRequiredToSend(biased_error);
617   Если (bits_required > max_bits_required)
618     Записывает в max_bits_required значение bits_required
622 Записывает в out_regression->intercept значение resolved_delta_avg
623 Записывает в out_regression->slope_numerator значение beta_numerator
624 Записывает в out_regression->slope_denomenator значение beta_denomenator
625 Записывает в out_regression->bias значение bias
626 Записывает в *out_bits_per_entry значение max_bits_required
```

<a id="sym-1519096"></a>

## __anon1b7abdd30111::SeekTableInfo::get_header

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 635 · function

```
RadASeekTableHeader __anon1b7abdd30111::SeekTableInfo::get_header()
```

AST · строки 635–648

```
637 Объявляет — RadASeekTableHeader header = {};
638 Записывает в header.byte_bias значение byte_line.bias
639 Записывает в header.byte_intercept значение byte_line.intercept
640 Записывает в header.byte_line_slope[0] значение byte_line.slope_numerator
641 Записывает в header.byte_line_slope[1] значение byte_line.slope_denomenator
643 Записывает в header.sample_bias значение sample_line.bias
644 Записывает в header.sample_intercept значение sample_line.intercept
645 Записывает в header.sample_line_slope[0] значение sample_line.slope_numerator
646 Записывает в header.sample_line_slope[1] значение sample_line.slope_denomenator
647 Возвращает header
```

<a id="sym-1519097"></a>

## __anon1b7abdd30111::SeekTableInfo::construct

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 651 · function

```
void __anon1b7abdd30111::SeekTableInfo::construct(allocator_fn_type * _memalloc,free_fn_type * _memfree)
```

AST · строки 651–654

```
653 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-1519098"></a>

## __anon1b7abdd30111::SeekTableInfo::destroy

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 655 · function

```
void __anon1b7abdd30111::SeekTableInfo::destroy()
```

AST · строки 655–657

```
656 Пустое тело функции.
```

<a id="sym-1519099"></a>

## __anon1b7abdd30111::stream_info::construct

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 683 · function

```
void __anon1b7abdd30111::stream_info::construct(allocator_fn_type * allocator_fn,free_fn_type * in_free_fn)
```

AST · строки 683–699

```
685 Записывает в free_fn значение in_free_fn
686 Вызывает bytes_in_block.construct(allocator_fn, in_free_fn)
687 Вызывает samples_in_block.construct(allocator_fn, in_free_fn)
688 Вызывает encoded_data.construct(allocator_fn, in_free_fn)
689 Записывает в samples значение nullptr
690 Записывает в channels значение 0
691 Записывает в channel_offset значение 0
692 Записывает в current_offset_frame значение 0
693 Записывает в writing_entry значение nullptr
694 Записывает в writing_entry_offset значение 0
695 Записывает в block_count значение 0
696 Записывает в header_size значение 0
697 Записывает в first_block_type значение (radaudio_blocktype)0
698 Записывает в consumed_frames_last_block значение 0
```

<a id="sym-1519100"></a>

## __anon1b7abdd30111::stream_info::destroy

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 700 · function

```
void __anon1b7abdd30111::stream_info::destroy()
```

AST · строки 700–706

```
702 Вызывает bytes_in_block.destroy()
703 Вызывает samples_in_block.destroy()
704 Вызывает encoded_data.destroy()
705 Вызывает free_fn(samples)
```

<a id="sym-1519101"></a>

## EncodeRadAFile

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 714 · function

```
uint8_t EncodeRadAFile(void * WavData,uint64_t WavDataLen,uint32_t WavRate,uint8_t WavChannels,uint8_t Quality,uint8_t SeamlessLooping,uint8_t GenerateSeekTable,uint16_t SeekTableMaxEntries,RadACompressAllocFnType * MemAlloc,RadACompressFreeFnType * MemFree,void ** OutData,uint64_t * OutDataLen)
```

AST · строки 714–1277

```
720 Объявляет — FPStateScope FixFloatingPoint;
722 Если (WavChannels == 0 || WavChannels > (MAX_STREAMS*2))
723   Возвращает RADA_COMPRESS_ERROR_CHANS
724 Если (Quality > 9 || Quality < 1)
725   Возвращает RADA_COMPRESS_ERROR_QUALITY
726 Если (MemAlloc == nullptr || MemFree == nullptr)
728   Возвращает RADA_COMPRESS_ERROR_ALLOCATORS
729 Если (OutData == nullptr || OutDataLen == nullptr)
731   Возвращает RADA_COMPRESS_ERROR_OUTPUT
732 Если (GenerateSeekTable && SeekTableMaxEntries < 2)
733   Возвращает RADA_COMPRESS_ERROR_SEEKTABLE
736 Объявляет — uint32_t rate_index = 0;
737 Цикл — for (; rate_index < sizeof(RADA_VALID_RATES) / sizeof(RADA_VALID_RATES[0]); rate_index++)
739   Если (RADA_VALID_RATES[rate_index] == WavRate)
740     Выходит из ближайшего цикла или switch — break;
742 Если (rate_index == sizeof(RADA_VALID_RATES) / sizeof(RADA_VALID_RATES[0]))
743   Возвращает RADA_COMPRESS_ERROR_RATE
749 Объявляет — uint64_t SamplesPerChannel = WavDataLen / (sizeof(short) * WavChannels);
750 Объявляет — uint8_t StreamCount = (WavChannels / 2) + (WavChannels & 1);
751 Если (SamplesPerChannel == 0)
752   Возвращает RADA_COMPRESS_ERROR_SAMPLES
753 Если (StreamCount > MAX_STREAMS)
754   Возвращает RADA_COMPRESS_ERROR_CHANS
761 Объявляет — stream_info* streams = (stream_info*)MemAlloc(sizeof(stream_info) * StreamCount);
763 Цикл — for (S32 i = 0; i < StreamCount; i++)
765   Вызывает streams[i].construct(MemAlloc, MemFree)
767   Если (i)
768     Записывает в streams[i].channel_offset значение streams[i-1].channel_offset + streams[i-1].channels
769   Записывает в streams[i].channels значение (WavChannels - streams[i].channel_offset) > 1 ? 2 : 1
770   Записывает в streams[i].samples значение (float*)MemAlloc(sizeof(float) * SamplesPerChannel * streams[i].channels)
772   Объявляет — int16_t* input_samples = (int16_t*)WavData;
774   Если (streams[i].channels == 2)
776     Цикл — for (uint64_t sample = 0; sample < SamplesPerChannel; sample++)
778       Записывает в streams[i].samples[2*sample + 0] значение input_samples[WavChannels*sample + streams[i].channel_offset + 0] / 32768.0f
779       Записывает в streams[i].samples[2*sample + 1] значение input_samples[WavChannels*sample + streams[i].channel_offset + 1] / 32768.0f
782   Иначе
784     Цикл — for (uint64_t sample = 0; sample < SamplesPerChannel; sample++)
786       Записывает в streams[i].samples[sample] значение input_samples[WavChannels*sample + streams[i].channel_offset + 0] / 32768.0f
791 Объявляет — size_t encoder_total_size = 0;
792 Цикл — for (S32 i = 0; i < StreamCount; i++)
794   Объявляет — size_t result = radaudio_encode_create( &streams[i].encoder, streams[i].encoder_header_buffer, streams[i].channels, WavRate, Quality, SeamlessLooping ? RADAUDIO_ENC_FLAG_improve_seamless_loop : 0);
797   Если (result == 0)
799     Возвращает RADA_COMPRESS_ERROR_ENCODER
801   Обновляет encoder_total_size операцией += с align4(result)
802   Вызывает sanity(result <= 255)
803   Записывает в streams[i].header_size значение (uint8_t)align4(result)
806 Объявляет — uint32_t block_header_bytes = 1;
807 Если (StreamCount > 1)
808   Обновляет block_header_bytes операцией += с 2
810 Объявляет — radaudio_blocktype first_block_type = radaudio_determine_preferred_first_block_length(&streams[0].encoder, streams[0].samples, SamplesPerChannel);
810 Операция — ;
811 Цикл — for (uint8_t StreamIndex = 1; StreamIndex < StreamCount; StreamIndex++)
813   Объявляет — radaudio_blocktype check_block_type = radaudio_determine_preferred_first_block_length(&streams[StreamIndex].encoder, streams[StreamIndex].samples, SamplesPerChannel);
813   Операция — ;
814   Если (check_block_type == RADAUDIO_BLOCKTYPE_short)
815     Записывает в first_block_type значение RADAUDIO_BLOCKTYPE_short
817 Цикл — for (uint8_t StreamIndex = 0; StreamIndex < StreamCount; StreamIndex++)
818   Записывает в streams[StreamIndex].first_block_type значение first_block_type
821 Объявляет — size_t bytes_for_inital_data = 0;
822 Объявляет — uint32_t max_compressed_size = 0;
823 Цикл — for (;;)
825   Объявляет — bool all_done = false;
829   Объявляет — radaudio_blocktype block_type_for_all_streams = RADAUDIO_BLOCKTYPE_long;
831   Цикл — for (uint8_t StreamIndex = 0; StreamIndex < StreamCount; StreamIndex++)
833     Объявляет — stream_info* stream = streams + StreamIndex;
834     Объявляет — radaudio_blocktype block_type = (radaudio_blocktype)radaudio_determine_preferred_next_block_length(&stream->encoder, stream->first_block_type, stream->samples, SamplesPerChannel, stream->current_offset_frame);
835     Если (block_type == RADAUDIO_BLOCKTYPE_short)
836       Записывает в block_type_for_all_streams значение RADAUDIO_BLOCKTYPE_short
839   Объявляет — uint32_t compressed_size_sum = 0;
841   Цикл — for (uint8_t StreamIndex = 0; StreamIndex < StreamCount; StreamIndex++)
843     Объявляет — stream_info* stream = streams + StreamIndex;
844     Объявляет — uint8_t encoded_buffer[MAX_ENCODED_BLOCK_SIZE];
846     Объявляет — radaudio_encode_info encode_info = {};
847     Записывает в encode_info.force_first_blocktype значение first_block_type
848     Записывает в encode_info.force_next_blocktype значение block_type_for_all_streams
851     Если (SeamlessLooping)
853       Если (SamplesPerChannel < 2048)
856         Записывает в encode_info.padding значение stream->samples
857         Записывает в encode_info.padding_len значение SamplesPerChannel
859       Иначе
859         Если (stream->current_offset_frame < 1024)
862           Записывает в encode_info.padding значение stream->samples + SamplesPerChannel - 2048*WavChannels
863           Записывает в encode_info.padding_len значение 2048
865         Иначе
867           Записывает в encode_info.padding значение stream->samples
868           Записывает в encode_info.padding_len значение SamplesPerChannel
872     Объявляет — uint8_t* contiguous_dest = MemBufferCanCopyDirect(&stream->encoded_data, MAX_ENCODED_BLOCK_SIZE);
873     Объявляет — uint8_t* encode_dest = encoded_buffer;
874     Если (contiguous_dest)
875       Записывает в encode_dest значение contiguous_dest
877     Объявляет — size_t starting_offset_frame = stream->current_offset_frame;
878     Объявляет — int32_t encode_result = radaudio_encode_block_ext(&stream->encoder, stream->samples, SamplesPerChannel, (size_t*)&stream->current_offset_frame, encode_dest, MAX_ENCODED_BLOCK_SIZE, &encode_info);
886     Если (encode_result == RADAUDIOENC_AT_EOF)
889       Записывает в all_done значение true
890       Выходит из ближайшего цикла или switch — break;
892     Иначе
892       Если (encode_result <= 0)
895         Записывает в all_done значение true
896         Выходит из ближайшего цикла или switch — break;
899     Если (contiguous_dest)
900       Вызывает MemBufferCommitDirect(&stream->encoded_data, encode_result)
901     Иначе
902       Вызывает MemBufferAdd(&stream->encoded_data, encoded_buffer, encode_result)
904     Обновляет compressed_size_sum операцией += с encode_result
907     Если (stream->block_count <= 1)
908       Обновляет bytes_for_inital_data операцией += с encode_result
910     Вызывает UInt64ArrayAdd(&stream->bytes_in_block, encode_result)
912     Объявляет — size_t produced_samples = stream->consumed_frames_last_block;
913     Вызывает UInt64ArrayAdd(&stream->samples_in_block, produced_samples)
915     Записывает в stream->consumed_frames_last_block значение stream->current_offset_frame - starting_offset_frame
916     Операция — stream->block_count++
919   Если (compressed_size_sum > max_compressed_size)
920     Записывает в max_compressed_size значение compressed_size_sum
922   Если (all_done)
923     Выходит из ближайшего цикла или switch — break;
927 Цикл — for (uint8_t stream_index = 1; stream_index < StreamCount; stream_index++)
929   Вызывает sanity(streams[stream_index].block_count == streams[0].block_count)
941 Объявляет — MemBuffer encoded_stream;
942 Вызывает encoded_stream.construct(MemAlloc, MemFree)
944 Цикл — for (uint8_t stream = 0; stream < StreamCount; stream++)
946   Записывает в streams[stream].writing_entry значение streams[stream].encoded_data.head
950 Цикл — for (size_t current_block_index = 0; current_block_index < streams[0].block_count; current_block_index++)
956   Объявляет — uint64_t multi_stream_bytes = 0;
957   Цикл — for (uint8_t stream_index = 1; stream_index < StreamCount; stream_index++)
959     Объявляет — stream_info* stream = streams + stream_index;
961     Объявляет — uint64_t block_bytes = stream->bytes_in_block.data[current_block_index];
962     Вызывает sanity(block_bytes < 4096)
964     Обновляет multi_stream_bytes операцией += с block_bytes
967   Объявляет — uint8_t block_header = RADA_SYNC_BYTE;
968   Вызывает MemBufferAdd(&encoded_stream, &block_header, 1)
970   Если (StreamCount > 1)
972     Вызывает sanity(multi_stream_bytes < 65535)
973     Объявляет — uint16_t multi_stream_bytes_16 = (uint16_t)multi_stream_bytes;
974     Вызывает MemBufferAdd(&encoded_stream, &multi_stream_bytes_16, 2)
977   Цикл — for (uint8_t stream_index = 0; stream_index < StreamCount; stream_index++)
979     Объявляет — stream_info* stream = streams + stream_index;
981     Объявляет — uint64_t block_bytes = stream->bytes_in_block.data[current_block_index];
982     Вызывает sanity(block_bytes < 4096)
984     Записывает в stream->writing_entry значение MemBufferCopy(&encoded_stream, &stream->encoded_data, stream->writing_entry, stream->writing_entry_offset, block_bytes, (size_t*)&stream->writing_entry_offset)
990 Если (streams[0].samples_in_block.count <= 2)
991   Записывает в GenerateSeekTable значение 0
997 Объявляет — UInt64Array seek_table_bytes, seek_table_samples;
998 Вызывает seek_table_bytes.construct(MemAlloc, MemFree)
999 Вызывает seek_table_samples.construct(MemAlloc, MemFree)
1002 Объявляет — uint8_t Result = RADA_COMPRESS_SUCCESS;
1012 Объявляет — size_t seek_table_entries = 0;
1013 Если (GenerateSeekTable)
1015   Объявляет — uint64_t frames_per_seek_table_block = SamplesPerChannel / SeekTableMaxEntries;
1020   Если (frames_per_seek_table_block < 8192)
1021     Записывает в frames_per_seek_table_block значение 8192
1023   Объявляет — uint64_t current_seek_table_frame = 0;
1025   Объявляет — size_t current_block_index = 1;
1026   Цикл — for (; current_block_index < streams[0].samples_in_block.count; )
1030     Если (seek_table_bytes.count == SeekTableMaxEntries)
1031       Выходит из ближайшего цикла или switch — break;
1039     Объявляет — size_t end = current_block_index + 1;
1040     Объявляет — uint64_t end_seek_table_frame = current_seek_table_frame;
1041     Цикл — for (; end < streams[0].samples_in_block.count; end++)
1043       Обновляет end_seek_table_frame операцией += с streams[0].samples_in_block.data[end]
1044       Если (end_seek_table_frame > frames_per_seek_table_block * seek_table_bytes.count)
1045         Выходит из ближайшего цикла или switch — break;
1047     Объявляет — size_t blocks_per_entry = end - current_block_index;
1049     Записывает в current_seek_table_frame значение end_seek_table_frame
1051     Объявляет — uint64_t entry_bytes = 0;
1052     Объявляет — uint64_t entry_samples = 0;
1054     Объявляет — size_t entry_block_start_index = current_block_index ? current_block_index - 1 : current_block_index;
1055     Объявляет — size_t entry_block_end_index = current_block_index + blocks_per_entry - 1;
1056     Если (entry_block_end_index >= streams[0].samples_in_block.count)
1057       Записывает в entry_block_end_index значение streams[0].samples_in_block.count - 1
1059     Объявляет — size_t entry_block_end_index_unadjusted = current_block_index + blocks_per_entry;
1060     Если (entry_block_end_index_unadjusted >= streams[0].samples_in_block.count)
1061       Записывает в entry_block_end_index_unadjusted значение streams[0].samples_in_block.count - 1
1064     Цикл — for (uint8_t stream_index = 0; stream_index < StreamCount; stream_index++)
1066       Цикл — for (size_t entry_block_index = entry_block_start_index; entry_block_index < entry_block_end_index; entry_block_index++)
1067         Обновляет entry_bytes операцией += с streams[stream_index].bytes_in_block.data[entry_block_index]
1069     Цикл — for (size_t entry_block_index = current_block_index; entry_block_index < entry_block_end_index_unadjusted; entry_block_index++)
1070       Обновляет entry_samples операцией += с streams[0].samples_in_block.data[entry_block_index]
1072     Обновляет entry_bytes операцией += с block_header_bytes * (entry_block_end_index - entry_block_start_index)
1074     Записывает в current_block_index значение entry_block_end_index + 1
1075     Вызывает UInt64ArrayAdd(&seek_table_bytes, entry_bytes)
1076     Вызывает UInt64ArrayAdd(&seek_table_samples, entry_samples)
1079   Записывает в seek_table_entries значение seek_table_samples.count
1083 Объявляет — uint8_t seek_table_samples_shift_bits = GenerateSeekTable ? 255 : 0;
1084 Цикл — for (size_t entry_index = 0; entry_index < seek_table_entries; entry_index++)
1086   Объявляет — uint8_t shift_bits = GetBitsToShift(seek_table_samples.data[entry_index]);
1087   Если (shift_bits < seek_table_samples_shift_bits)
1088     Записывает в seek_table_samples_shift_bits значение shift_bits
1092 Объявляет — SeekTableInfo seek_table_info;
1093 Вызывает seek_table_info.construct(MemAlloc, MemFree)
1094 Объявляет — BitContainer encoded_residuals;
1095 Вызывает encoded_residuals.construct(MemAlloc, MemFree)
1100 Объявляет — UInt64Array sample_positions;
1101 Объявляет — UInt64Array byte_positions;
1102 Вызывает sample_positions.construct(MemAlloc, MemFree)
1103 Вызывает byte_positions.construct(MemAlloc, MemFree)
1105 Вызывает LinearRegressionDeltasToBits(&sample_positions, seek_table_samples_shift_bits, seek_table_samples.data, seek_table_entries, &seek_table_info.sample_line, &seek_table_info.sample_bits_per_entry)
1106 Вызывает LinearRegressionDeltasToBits(&byte_positions, 0, seek_table_bytes.data, seek_table_entries, &seek_table_info.byte_line, &seek_table_info.byte_bits_per_entry)
1110 Объявляет — int64_t index_avg = seek_table_entries / 2;
1111 Цикл — for (size_t index = 0; index < seek_table_entries; index++)
1115   Объявляет — int64_t predicted_sample = seek_table_info.sample_line.intercept + (seek_table_info.sample_line.slope_numerator * ((int64_t)index - index_avg)) / seek_table_info.sample_line.slope_denomenator;
1116   Объявляет — int64_t unbiased_sample_error = sample_positions.data[index] - predicted_sample;
1117   Объявляет — int64_t biased_sample_error = unbiased_sample_error - seek_table_info.sample_line.bias;
1119   Объявляет — int64_t predicted_byte = seek_table_info.byte_line.intercept + (seek_table_info.byte_line.slope_numerator * ((int64_t)index - index_avg)) / seek_table_info.byte_line.slope_denomenator;
1120   Объявляет — int64_t unbiased_byte_error = byte_positions.data[index] - predicted_byte;
1121   Объявляет — int64_t biased_byte_error = unbiased_byte_error - seek_table_info.byte_line.bias;
1123   Вызывает BitContainerPut(&encoded_residuals, biased_sample_error, seek_table_info.sample_bits_per_entry)
1124   Вызывает BitContainerPut(&encoded_residuals, biased_byte_error, seek_table_info.byte_bits_per_entry)
1126 Вызывает BitContainerFlush(&encoded_residuals)
1128 Вызывает sample_positions.destroy()
1129 Вызывает byte_positions.destroy()
1131 Если (false)
1134   Объявляет — uint64_t current_sample_sum = 0;
1135   Объявляет — uint64_t current_byte_sum = 0;
1136   Цикл — for (int64_t entry_index = 0; entry_index < (int64_t)seek_table_entries; entry_index++)
1138     Объявляет — int64_t avg_index = seek_table_entries / 2;
1140     Объявляет — int64_t estimated_seek_table = seek_table_info.sample_line.intercept + (entry_index - avg_index) * seek_table_info.sample_line.slope_numerator / seek_table_info.sample_line.slope_denomenator;
1142     Объявляет — uint64_t biased_error = BitContainerExtract(&encoded_residuals, (seek_table_info.sample_bits_per_entry + seek_table_info.byte_bits_per_entry) * entry_index, seek_table_info.sample_bits_per_entry);
1143     Объявляет — int64_t unbiased_error = biased_error + seek_table_info.sample_line.bias;
1144     Объявляет — uint64_t sample_result = (estimated_seek_table + unbiased_error) << seek_table_samples_shift_bits;
1146     Записывает в estimated_seek_table значение seek_table_info.byte_line.intercept + (entry_index - avg_index) * seek_table_info.byte_line.slope_numerator / seek_table_info.byte_line.slope_denomenator
1148     Записывает в biased_error значение BitContainerExtract(&encoded_residuals, (seek_table_info.sample_bits_per_entry + seek_table_info.byte_bits_per_entry) * entry_index + seek_table_info.sample_bits_per_entry, seek_table_info.byte_bits_per_entry)
1149     Записывает в unbiased_error значение biased_error + seek_table_info.byte_line.bias
1150     Объявляет — uint64_t byte_result = estimated_seek_table + unbiased_error;
1152     Если (byte_result != current_byte_sum || sample_result != current_sample_sum)
1156       Вызывает printf("miss\n")
1159     Обновляет current_byte_sum операцией += с seek_table_bytes.data[entry_index]
1160     Обновляет current_sample_sum операцией += с seek_table_samples.data[entry_index]
1165 Объявляет — size_t seek_table_header_bytes = GenerateSeekTable ? sizeof(RadASeekTableHeader) : 0;
1166 Объявляет — size_t packed_seek_table_bytes = encoded_residuals.container.count * sizeof(uint64_t);
1169 Объявляет — size_t bytes_to_data = sizeof(RadAFileHeader);
1170 Обновляет bytes_to_data операцией += с encoder_total_size
1171 Обновляет bytes_to_data операцией += с packed_seek_table_bytes
1172 Обновляет bytes_to_data операцией += с seek_table_header_bytes
1174 Объявляет — uint64_t output_file_size = bytes_to_data + encoded_stream.total_bytes;
1176 Если (encoder_total_size >= 65535)
1177   Записывает в Result значение RADA_COMPRESS_ERROR_SIZE
1178 Если (output_file_size > ~0U)
1179   Записывает в Result значение RADA_COMPRESS_ERROR_SIZE
1180 Если (bytes_to_data + bytes_for_inital_data > ~0U)
1181   Записывает в Result значение RADA_COMPRESS_ERROR_SIZE
1183 Если (Result == RADA_COMPRESS_SUCCESS)
1185   Объявляет — RadAFileHeader Header = {};
1186   Записывает в Header.tag значение 'RADA'
1187   Записывает в Header.version значение 1
1188   Записывает в Header.channels значение (U8)WavChannels
1189   Записывает в Header.rada_header_bytes значение (uint16_t)encoder_total_size
1190   Записывает в Header.frame_count значение SamplesPerChannel
1191   Записывает в Header.bits_for_seek_table_bytes значение seek_table_info.byte_bits_per_entry
1192   Записывает в Header.shift_bits_for_seek_table_samples значение seek_table_samples_shift_bits
1193   Записывает в Header.bits_for_seek_table_samples значение seek_table_info.sample_bits_per_entry
1194   Записывает в Header.seek_table_entry_count значение (uint16_t)seek_table_entries
1196   Выбор ветви — switch (WavRate)
1198     Ветка 24000
1198       Записывает в Header.sample_rate значение ERadASampleRate::Rate_24000
1198       Выходит из ближайшего цикла или switch — break;
1199     Ветка 32000
1199       Записывает в Header.sample_rate значение ERadASampleRate::Rate_32000
1199       Выходит из ближайшего цикла или switch — break;
1200     Ветка 44100
1200       Записывает в Header.sample_rate значение ERadASampleRate::Rate_44100
1200       Выходит из ближайшего цикла или switch — break;
1201     Ветка 48000
1201       Записывает в Header.sample_rate значение ERadASampleRate::Rate_48000
1201       Выходит из ближайшего цикла или switch — break;
1202     Ветка default
1202       Вызывает sanity(0)
1205   Вызывает sanity(packed_seek_table_bytes == 8 * (align64((seek_table_info.byte_bits_per_entry + seek_table_info.sample_bits_per_entry) * seek_table_entries) / 64))
1208   Записывает в Header.bytes_for_first_decode значение (uint32_t)(bytes_to_data + bytes_for_inital_data)
1212   Записывает в Header.file_size значение output_file_size
1214   Объявляет — uint32_t block_header_size = 1;
1215   Если (StreamCount)
1216     Обновляет block_header_size операцией += с 2
1217   Записывает в Header.max_block_size значение (uint16_t)(block_header_size + max_compressed_size)
1225   Объявляет — uint8_t* Output = (uint8_t*)MemAlloc(Header.file_size);
1226   Если (Output == 0)
1228     Записывает в Result значение RADA_COMPRESS_ERROR_ALLOCATION
1230   Иначе
1232     Объявляет — uint8_t* Current = Output;
1233     Вызывает memcpy(Current, &Header, sizeof(RadAFileHeader))
1234     Обновляет Current операцией += с sizeof(RadAFileHeader)
1236     Если (GenerateSeekTable)
1238       Объявляет — RadASeekTableHeader seek_table_header = seek_table_info.get_header();
1239       Вызывает memcpy(Current, &seek_table_header, sizeof(RadASeekTableHeader))
1240       Обновляет Current операцией += с sizeof(RadASeekTableHeader)
1243     Цикл — for (uint8_t stream_index = 0; stream_index < StreamCount; stream_index++)
1245       Вызывает memcpy(Current, streams[stream_index].encoder_header_buffer, streams[stream_index].header_size)
1246       Обновляет Current операцией += с streams[stream_index].header_size
1249     Вызывает memcpy(Current, encoded_residuals.container.data, packed_seek_table_bytes)
1250     Обновляет Current операцией += с packed_seek_table_bytes
1252     Записывает в Current значение MemBufferWriteBuffer(&encoded_stream, Current)
1254     Вызывает sanity(Current == Output + Header.file_size)
1256     Записывает в *OutData значение Output
1257     Записывает в *OutDataLen значение Header.file_size
1259     Записывает в Result значение RADA_COMPRESS_SUCCESS
1263 Вызывает encoded_residuals.destroy()
1264 Вызывает seek_table_info.destroy()
1265 Вызывает seek_table_bytes.destroy()
1266 Вызывает seek_table_samples.destroy()
1268 Вызывает encoded_stream.destroy()
1269 Цикл — for (S32 i = 0; i < StreamCount; i++)
1271   Вызывает streams[i].destroy()
1273 Вызывает MemFree(streams)
1276 Возвращает Result
```

<a id="sym-1519102"></a>

## RadAErrorString

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 1279 · function

```
const char * RadAErrorString(uint8_t InError)
```

AST · строки 1279–1296

```
1281 Выбор ветви — switch (InError)
1283   Ветка RADA_COMPRESS_SUCCESS
1283     Возвращает "No Error"
1284   Ветка RADA_COMPRESS_ERROR_CHANS
1284     Возвращает "Invalid channel count supplied (max 32 channels)"
1285   Ветка RADA_COMPRESS_ERROR_SAMPLES
1285     Возвращает "No samples provided"
1286   Ветка RADA_COMPRESS_ERROR_RATE
1286     Возвращает "Invalid sample rate provided: only 48khz, 44.1khz, 32khz, and 24khz are allowed."
1287   Ветка RADA_COMPRESS_ERROR_QUALITY
1287     Возвращает "Invalid quality value specified: my be withing 1 and 9, inclusive."
1288   Ветка RADA_COMPRESS_ERROR_ALLOCATORS
1288     Возвращает "No allocators provided."
1289   Ветка RADA_COMPRESS_ERROR_OUTPUT
1289     Возвращает "No output provided."
1290   Ветка RADA_COMPRESS_ERROR_SEEKTABLE
1290     Возвращает "Invalid seek table size requested."
1291   Ветка RADA_COMPRESS_ERROR_SIZE
1291     Возвращает "Output file is too big to fit in the container."
1292   Ветка RADA_COMPRESS_ERROR_ENCODER
1292     Возвращает "Internal encoder error (please report!"
1293   Ветка RADA_COMPRESS_ERROR_ALLOCATION
1293     Возвращает "Allocator returned null pointer."
1295 Возвращает "Invalid RadA Error Code"
```

<a id="sym-1519103"></a>

## RadAGetBuildVersion

Source/Runtime/RadAudioCodec/SDK/Src/RadA/rada_encode.cpp, строка 1298 · function

```
uint32_t RadAGetBuildVersion()
```

AST · строки 1298–1301

```
1300 Возвращает RADA_BUILD_VERSION
```

<a id="sym-1519104"></a>

## xgetbv

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.cpp, строка 17 · function

```
U64 xgetbv(U32 xcr)
```

Возвращает результат _xgetbv с аргументами xcr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает _xgetbv(xcr)
```

<a id="sym-1519105"></a>

## xgetbv

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.cpp, строка 22 · function

```
U64 xgetbv(U32 xcr)
```

AST · строки 22–25

```
24 Возвращает 0
```

<a id="sym-1519106"></a>

## xgetbv

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.cpp, строка 47 · function

```
U64 xgetbv(U32 xcr)
```

AST · строки 47–52

```
49 Объявляет — U32 lo, hi;
50 Операция — __asm__ __volatile__("xgetbv" : "=a"(lo), "=d"(hi) : "c"(xcr))
51 Возвращает ((U64)hi << 32) | lo
```

<a id="sym-1519107"></a>

## rrCPUx86_detect

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.cpp, строка 64 · function

```
void rrCPUx86_detect()
```

AST · строки 64–200

```
66 Объявляет — int cpuid_info[4];
67 Объявляет — U32 features = 0;
68 Объявляет — U32 max_leaf;
69 Объявляет — bool is_amd = false;
72 Записывает в features значение g_rrCPUx86_feature_flags
73 Если (features & RRX86_CPU_INITIALIZED)
74   Завершает вызов без значения
77 Вызывает __cpuid(cpuid_info, 0)
78 Записывает в max_leaf значение cpuid_info[0]
81 Если (cpuid_info[1] == 0x68747541 /* "Auth" */ && cpuid_info[3] == 0x69746e65 /* "enti" */ && cpuid_info[2] == 0x444d4163 /* "cAMD" */)
84   Записывает в is_amd значение true
88 Вызывает __cpuid(cpuid_info, 1)
90 Если (cpuid_info[3] & (1u<<26))
90   Обновляет features операцией |= с RRX86_CPU_SSE2
91 Если (cpuid_info[2] & (1u<< 9))
91   Обновляет features операцией |= с RRX86_CPU_SSSE3
92 Если (cpuid_info[2] & (1u<<19))
92   Обновляет features операцией |= с RRX86_CPU_SSE41
93 Если (cpuid_info[2] & (1u<<20))
93   Обновляет features операцией |= с RRX86_CPU_SSE42
96 Объявляет — bool has_popcnt = (cpuid_info[2] & (1u<<23)) != 0;
97 Объявляет — bool has_osxsave = (cpuid_info[2] & (1u<<27)) != 0;
98 Объявляет — bool has_cpu_avx = (cpuid_info[2] & (1u<<28)) != 0;
99 Объявляет — bool has_cpu_f16c = (cpuid_info[2] & (1u<<29)) != 0;
101 Если (has_popcnt)
101   Обновляет features операцией |= с RRX86_CPU_POPCNT
103 Если (is_amd)
105   Объявляет — U32 family = (cpuid_info[0] >> 8) & 0xf;
106   Объявляет — U32 ext_family = (cpuid_info[0] >> 20) & 0xff;
111   Если (family == 0xf && ext_family >= 0x08)
112     Обновляет features операцией |= с RRX86_CPU_AMD_ZEN
116 Объявляет — U64 xcr0 = 0;
117 Если (has_osxsave)
119   Записывает в xcr0 значение xgetbv(0)
123 Объявляет — bool has_os_avx_support = (xcr0 & 6) == 6;
124 Объявляет — bool has_os_avx512_support = (xcr0 & 0xe6) == 0xe6;
127 Если (has_os_avx_support)
129   Если (has_cpu_avx)
129     Обновляет features операцией |= с RRX86_CPU_AVX
130   Если (has_cpu_f16c)
130     Обновляет features операцией |= с RRX86_CPU_F16C
133 Ветка препроцессора — #ifdef HAVE_CPUIDEX
134   Если (max_leaf >= 7)
137     Вызывает __cpuidex(cpuid_info, 7, 0)
147     Если (has_cpu_avx && has_os_avx_support && has_popcnt)
149       Если (cpuid_info[1] & (1u<<3))
149         Обновляет features операцией |= с RRX86_CPU_BMI1
150       Если (cpuid_info[1] & (1u<<8))
150         Обновляет features операцией |= с RRX86_CPU_BMI2
159       Объявляет — const U32 avx2_bits = (1u<<3) /* BMI1 */ | (1u<<5) /* AVX2 */ | (1u<<8) /* BMI2 */;
160       Если ((cpuid_info[1] & avx2_bits) == avx2_bits)
161         Обновляет features операцией |= с RRX86_CPU_AVX2
163       Если (has_os_avx512_support)
166         Объявляет — const U32 avx512_bits = (1u << 31) /* AVX512VL */ | (1u << 30) /* AVX512BW */ | (1u << 17) /* AVX512DQ */ | (1u << 16) /* AVX512F */;
167         Если ((cpuid_info[1] & avx512_bits) == avx512_bits)
168           Обновляет features операцией |= с RRX86_CPU_AVX512
174         Если (cpuid_info[2] & (1u << 6))
175           Обновляет features операцией |= с RRX86_CPU_PREFER512
185 Если (features & RRX86_CPU_AMD_ZEN)
187   Объявляет — const U32 zen_features = RRX86_CPU_SSE2 | RRX86_CPU_SSSE3 | RRX86_CPU_SSE41 | RRX86_CPU_SSE42 | RRX86_CPU_F16C | RRX86_CPU_AVX | RRX86_CPU_AVX2 | RRX86_CPU_BMI1 | RRX86_CPU_BMI2;
191   Если ((features & zen_features) != zen_features)
192     Обновляет features операцией &= с ~RRX86_CPU_AMD_ZEN
197 Обновляет features операцией |= с RRX86_CPU_INITIALIZED
199 Записывает в g_rrCPUx86_feature_flags значение features
```

<a id="sym-1519108"></a>

## rrCPUx86_detect

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.h, строка 60 · prototype

```
void rrCPUx86_detect()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519107)

<a id="sym-1519109"></a>

## rrCPUx86_detect

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.h, строка 63 · prototype

```
void rrCPUx86_detect()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519107)

<a id="sym-1519110"></a>

## rrCPUx86_feature_present

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.h, строка 70 · function

```
RADINLINE U8 rrCPUx86_feature_present(U32 bit)
```

AST · строки 70–76

```
73 Объявляет — U32 flags = g_rrCPUx86_feature_flags;
74 Вызывает RR_ASSERT( flags & RRX86_CPU_INITIALIZED )
75 Возвращает (flags & bit) ? 1 : 0
```

<a id="sym-1519111"></a>

## rrCPUx86_all_features_present

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/cpux86.h, строка 78 · function

```
RADINLINE U8 rrCPUx86_all_features_present(U32 bits)
```

AST · строки 78–84

```
81 Объявляет — U32 flags = g_rrCPUx86_feature_flags;
82 Вызывает RR_ASSERT( flags & RRX86_CPU_INITIALIZED )
83 Возвращает (flags & bits) == bits
```

<a id="sym-1519112"></a>

## __anona51e6f350808::__anona51e6f35090a::FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.h, строка 149 · prototype

```
__anona51e6f350808::__anona51e6f35090a::FFT_ALIGN(F32,dequantized_coeff_decode[MAX_COEFFS])
```

[Одноимённые определения макроса](macros.md#macro-554)

<a id="sym-1519113"></a>

## lcg

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.h, строка 223 · function

```
RADINLINE U32 lcg(U32 value)
```

AST · строки 223–226

```
225 Возвращает value * LCG_MUL + LCG_ADD
```

<a id="sym-1519114"></a>

## compute_packorder

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 71 · function

```
void compute_packorder(radaudio_nonzero_blockmode_descriptor * nz_desc)
```

AST · строки 71–106

```
73 Цикл — for (int i=0; i < nz_desc->num_8byte_chunks; ++i)
74   Операция — ++nz_desc->num_chunks_per_huff[nz_desc->huffman_table_for_chunk[i]]
77 Объявляет — U8 pos[NUM_NZ_HUFF] = { 0 };
80 Записывает в pos[0] значение 0
81 Цикл — for (int i=1; i < NUM_NZ_HUFF; ++i)
83   Записывает в pos[i] значение pos[i-1] + nz_desc->num_chunks_per_huff[i-1]
86 Цикл — for (int i=0; i < nz_desc->num_8byte_chunks; ++i)
87   Объявляет — int ht = nz_desc->huffman_table_for_chunk[i];
88   Записывает в nz_desc->source_pos[0][i] значение pos[ht]
89   Операция — ++pos[ht]
93 Записывает в pos[0] значение 0
94 Цикл — for (int i=1; i < NUM_NZ_HUFF; ++i)
96   Записывает в pos[i] значение pos[i-1] + 2*nz_desc->num_chunks_per_huff[i-1]
99 Цикл — for (int c=0; c < MAX_RADAUD_CHANNELS; ++c)
100   Цикл — for (int i=0; i < nz_desc->num_8byte_chunks; ++i)
101     Объявляет — int ht = nz_desc->huffman_table_for_chunk[i];
102     Записывает в nz_desc->source_pos[1+c][i] значение pos[ht]
103     Операция — ++pos[ht]
```

<a id="sym-1519115"></a>

## radaudio_init_nz_desc

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 108 · function

```
void radaudio_init_nz_desc(radaudio_nonzero_blockmode_descriptor nz_desc[4])
```

AST · строки 108–113

```
110 Цикл — for (int i=0; i < 3; ++i)
111   Вызывает compute_packorder(&nz_desc[i])
```

<a id="sym-1519116"></a>

## cpu_detect

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 118 · function

```
radaudio_cpu_features cpu_detect(void)
```

AST · строки 118–134

```
120 Объявляет — radaudio_cpu_features f = { 0 };
122 Ветка препроцессора — #ifdef __RADX86__
124   Вызывает rrCPUx86_detect()
126   Записывает в f.has_sse2 значение rrCPUx86_feature_present(RRX86_CPU_SSE2)
127   Записывает в f.has_ssse3 значение rrCPUx86_feature_present(RRX86_CPU_SSSE3)
128   Записывает в f.has_sse4_1 значение rrCPUx86_feature_present(RRX86_CPU_SSE41)
129   Записывает в f.has_popcnt значение rrCPUx86_feature_present(RRX86_CPU_POPCNT)
130   Записывает в f.has_avx2 значение rrCPUx86_feature_present(RRX86_CPU_AVX2)
133 Возвращает f
```

<a id="sym-1519117"></a>

## compute_mantissa_bitcount

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 146 · function

```
void compute_mantissa_bitcount(int rate_mode,int is_short_block,S8 mantissa_param[][MAX_BANDS][2],int * exponents,U8 * mantissa_bitcount)
```

AST · строки 146–172

```
152 Объявляет — radaudio_rate_info *info = &radaudio_rateinfo[is_short_block][rate_mode];
153 Объявляет — int j;
154 Объявляет — int limit = 12 * rate_scale[rate_mode];
155 Если (limit > 16*256)
155   Записывает в limit значение 16*256
157 Цикл — for (j=0; j < info->num_bands; ++j)
158   Объявляет — int be_log2 = exponents[j];
159   Объявляет — int mantissa_bits;
160   Объявляет — int base_bits = mantissa_param[is_short_block][j][0]<<5;
161   Объявляет — int bits_for_energy = be_log2 * mantissa_param[is_short_block][j][1];
162   Если (be_log2 == BAND_EXPONENT_NONE)
163     Записывает в mantissa_bits значение 0
164   Иначе
165     Записывает в mantissa_bits значение base_bits + bits_for_energy
166     Записывает в mantissa_bits значение (mantissa_bits * rate_scale[rate_mode]) >> 8
168   Если (mantissa_bits < 0)
168     Записывает в mantissa_bits значение 0
169   Если (mantissa_bits > limit)
169     Записывает в mantissa_bits значение limit
170   Записывает в mantissa_bitcount[j] значение (U8) (mantissa_bits >> 8)
```

<a id="sym-1519118"></a>

## radaudio_code_sample_rate

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 174 · function

```
int radaudio_code_sample_rate(int rate)
```

AST · строки 174–182

```
176 Объявляет — int i;
177 Если (rate > 0)
178   Цикл — for (i=0; i < 4; ++i)
179     Если (sample_rates[i] == rate)
180       Возвращает i
181 Возвращает -1
```

<a id="sym-1519119"></a>

## compute_bias_set

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 184 · function

```
void compute_bias_set(radaudio_block_header_biases * bc,U16 bias)
```

AST · строки 184–194

```
186 Записывает в bc->bytes_bias[0][0] значение bc->bytes_bias[0][1] = bc->bytes_bias[0][2] = 0
187 Записывает в bc->bytes_bias[1][0] значение bc->bytes_bias[1][1] = bc->bytes_bias[1][2] = 0
190 Записывает в bc->bytes_bias[0][2] значение bias
193 Записывает в bc->bytes_bias[0][1] значение (bias >> 1)
```

<a id="sym-1519120"></a>

## countbits8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 227 · function

```
int countbits8(U32 flags)
```

AST · строки 227–232

```
229 Записывает в flags значение ((flags>>1) & 0x5555) + (flags & 0x5555)
230 Записывает в flags значение ((flags>>2) & 0x3333) + (flags & 0x3333)
231 Возвращает ((flags>>4) & 0x0f0f) + (flags & 0x0f0f)
```

<a id="sym-1519121"></a>

## put_8bits_or_16bits

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 234 · function

```
int put_8bits_or_16bits(U8 buffer[9],int offset,U16 value)
```

AST · строки 234–240

```
236 Записывает в buffer[offset++] значение (U8) (value & 255)
237 Если (value >= 256)
238   Записывает в buffer[offset++] значение (U8) (value >> 8)
239 Возвращает offset
```

<a id="sym-1519122"></a>

## radaudio_encode_block_header

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 254 · function

```
int radaudio_encode_block_header(U8 buffer[10],const radaudio_block_header_biases * bc,const radaudio_block_header_unpacked * bh)
```

AST · строки 254–326

```
256 Объявляет — int offset=0;
257 Объявляет — U32 flags = 0;
260 Если (bh->vbstream0_length > 65535)
261   Возвращает COMMON_INVALID_DATA
262 Если (bh->block_bytes > 65535)
263   Возвращает COMMON_INVALID_DATA
264 Если (bh->num_runlength_array > 65535)
265   Возвращает COMMON_INVALID_DATA
268 Если (bh->num_channels_encoded != 1 && bh->num_channels_encoded != 2)
269   Возвращает COMMON_INVALID_DATA
270 Если (bh->num_runlength_array > 2u * (bh->this_block_short ? RADAUDIO_SHORT_BLOCK_LEN+1 : RADAUDIO_LONG_BLOCK_LEN+1))
271   Возвращает COMMON_INVALID_DATA
273 Если (bh->final_block)
274   Если (bh->this_block_short)
275     Если (bh->final_samples_discard > RADAUDIO_SHORT_BLOCK_LEN)
276       Возвращает COMMON_INVALID_DATA
277   Иначе
280     Если (bh->final_samples_discard != 0)
281       Возвращает COMMON_INVALID_DATA
285 Объявляет — U16 bias = bc->bytes_bias[bh->this_block_short][bh->num_channels_encoded];
287 Объявляет — U16 block_bytes_biased = (U16) ((bh->block_bytes - bias) & 0xffff);
288 Объявляет — U16 num_runlength_biased = (U16) ((bh->num_runlength_array - 0 ) & 0xffff);
289 Объявляет — U16 vbstream0_length_biased = (U16) ((bh->vbstream0_length - 0 ) & 0xffff);
291 Если ( bh->this_block_short )
291   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_THIS_SHORT
292 Если ( bh->next_block_short )
292   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_NEXT_SHORT
293 Если ( bh->num_channels_encoded == 2 )
293   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_STEREO
294 Если ( bh->predict_stereo_subband )
294   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_PREDICT_SUBBAND_STEREO
295 Если ( bh->predict_stereo_exponent )
295   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_PREDICT_EXPONENT_STEREO
297 Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_NONZERO_BITARRAY_MODE_SET(bh->nonzero_bitarray_mode)
298 Если ( bh->final_block )
298   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_FINAL
299 Если ( bh->disable_final_subband_predict )
299   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_DISABLE_SUBBAND_PREDICT
300 Если ( bh->mid_side_encoded )
300   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_MIDSIDE_ENCODED
301 Если ( bh->mid_side_bands )
301   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_MIDSIDE_BANDS
303 Если ( block_bytes_biased >= 256 )
303   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_EXCESS_BLOCK_BYTES
304 Если ( num_runlength_biased >= 256 )
304   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_EXCESS_RUNLENGTH_ARRAY
305 Если ( vbstream0_length_biased >= 256 )
305   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_EXCESS_VBSTREAM0_LENGTH
307 Если ( flags >= 256 )
307   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_16BIT_FLAGS
310 Если ( (countbits8(flags&255) & 1) == 0 )
310   Обновляет flags операцией |= с RADAUDIO_BLOCKFLAG_8BIT_PARITY
313 Записывает в offset значение put_8bits_or_16bits(buffer, offset, (U16) flags)
314 Записывает в offset значение put_8bits_or_16bits(buffer, offset, block_bytes_biased)
315 Записывает в offset значение put_8bits_or_16bits(buffer, offset, num_runlength_biased)
316 Записывает в offset значение put_8bits_or_16bits(buffer, offset, vbstream0_length_biased)
318 Если (bh->final_block)
319   Вызывает RR_PUT16_LE(&buffer[offset], (U16) bh->final_samples_discard)
320   Обновляет offset операцией += с 2
325 Возвращает offset
```

<a id="sym-1519123"></a>

## radaudio_decode_block_header

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 331 · function

```
int radaudio_decode_block_header(const U8 buffer[10],const radaudio_block_header_biases * bc,radaudio_block_header_unpacked * bh,size_t memavail)
```

AST · строки 331–423

```
333 Объявляет — int offset = 0;
336 Если (memavail < 4)
337   Возвращает COMMON_INCOMPLETE_DATA
339 Объявляет — U16 flags = buffer[offset++];
342 Если (flags == RADAUDIO_STREAMHEADER_FLAGS)
343   Возвращает COMMON_STREAM_HEADER
347 Если ((countbits8(flags) & 1) == 0)
348   Возвращает COMMON_INVALID_DATA
351 Если (flags & RADAUDIO_BLOCKFLAG_16BIT_FLAGS)
352   Обновляет flags операцией |= с buffer[offset++] << 8
355 Объявляет — size_t header_length = offset;
357 Обновляет header_length операцией += с (flags & RADAUDIO_BLOCKFLAG_EXCESS_BLOCK_BYTES) ? 2 : 1
358 Обновляет header_length операцией += с (flags & RADAUDIO_BLOCKFLAG_EXCESS_RUNLENGTH_ARRAY) ? 2 : 1
359 Обновляет header_length операцией += с (flags & RADAUDIO_BLOCKFLAG_EXCESS_VBSTREAM0_LENGTH) ? 2 : 1
360 Обновляет header_length операцией += с (flags & RADAUDIO_BLOCKFLAG_FINAL) ? 2 : 0
362 Если ((size_t)header_length > memavail)
363   Возвращает COMMON_INCOMPLETE_DATA
367 Записывает в bh->this_block_short значение ((flags & RADAUDIO_BLOCKFLAG_THIS_SHORT ) != 0 )
368 Записывает в bh->next_block_short значение ((flags & RADAUDIO_BLOCKFLAG_NEXT_SHORT ) != 0 )
369 Записывает в bh->num_channels_encoded значение ((flags & RADAUDIO_BLOCKFLAG_STEREO ) ? 2 : 1)
370 Записывает в bh->predict_stereo_subband значение ((flags & RADAUDIO_BLOCKFLAG_PREDICT_SUBBAND_STEREO ) != 0 )
371 Записывает в bh->predict_stereo_exponent значение ((flags & RADAUDIO_BLOCKFLAG_PREDICT_EXPONENT_STEREO ) != 0 )
373 Записывает в bh->nonzero_bitarray_mode значение RADAUDIO_BLOCKFLAG_NONZERO_BITARRAY_MODE_GET(flags)
374 Записывает в bh->final_block значение ((flags & RADAUDIO_BLOCKFLAG_FINAL ) != 0 )
375 Записывает в bh->disable_final_subband_predict значение ((flags & RADAUDIO_BLOCKFLAG_DISABLE_SUBBAND_PREDICT ) != 0 )
376 Записывает в bh->mid_side_encoded значение ((flags & RADAUDIO_BLOCKFLAG_MIDSIDE_ENCODED ) != 0 )
377 Записывает в bh->mid_side_bands значение ((flags & RADAUDIO_BLOCKFLAG_MIDSIDE_BANDS ) != 0 )
379 Объявляет — U16 block_bytes, num_runlength_array, vbstream0_length;
384 Если ((flags & RADAUDIO_BLOCKFLAG_EXCESS_BLOCK_BYTES)==0)
385   Записывает в block_bytes значение buffer[offset++]
386 Иначе
387   Записывает в block_bytes значение RR_GET16_LE(&buffer[offset])
388   Если (block_bytes < 256)
389     Возвращает COMMON_INVALID_DATA
390   Обновляет offset операцией += с 2
393 Если ((flags & RADAUDIO_BLOCKFLAG_EXCESS_RUNLENGTH_ARRAY) == 0)
394   Записывает в num_runlength_array значение buffer[offset++]
395 Иначе
396   Записывает в num_runlength_array значение RR_GET16_LE(&buffer[offset])
397   Если (num_runlength_array < 256)
398     Возвращает COMMON_INVALID_DATA
399   Обновляет offset операцией += с 2
402 Если ((flags & RADAUDIO_BLOCKFLAG_EXCESS_VBSTREAM0_LENGTH) == 0)
403   Записывает в vbstream0_length значение buffer[offset++]
404 Иначе
405   Записывает в vbstream0_length значение RR_GET16_LE(&buffer[offset])
406   Если (vbstream0_length < 256)
407     Возвращает COMMON_INVALID_DATA
408   Обновляет offset операцией += с 2
411 Если (bh->final_block)
412   Записывает в bh->final_samples_discard значение RR_GET16_LE(&buffer[offset])
413   Обновляет offset операцией += с 2
416 Записывает в bh->block_bytes значение (U16) (block_bytes + bc->bytes_bias[bh->this_block_short][bh->num_channels_encoded])
417 Записывает в bh->num_runlength_array значение (U16) (num_runlength_array + 0 )
418 Записывает в bh->vbstream0_length значение (U16) (vbstream0_length + 0 )
422 Возвращает offset
```

<a id="sym-1519124"></a>

## radaudio_pack_stream_header

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 461 · function

```
size_t radaudio_pack_stream_header(U8 * raw_header,radaudio_stream_header_unpacked * h)
```

AST · строки 461–514

```
464 Если (h->sample_rate <= 0 || h->sample_rate > 65535)
465   Возвращает 0
466 Если (h->version < 0 || h->version > MAX_VALID_VERSION )
467   Возвращает 0
468 Если (h->num_channels <= 0 || h->num_channels > 2 )
469   Возвращает 0
471 Если (h->sample_rate != 48000 && h->sample_rate != 44100 && h->sample_rate != 32000 && h->sample_rate != 24000)
472   Возвращает 0
474 Объявляет — radaudio_stream_header *header = (radaudio_stream_header *) raw_header;
475 Вызывает memset(header, 0, sizeof(*header))
477 Вызывает memcpy(header->magic, RADAUDIO_MAGIC, sizeof(header->magic))
478 Записывает в header->version значение h->version
479 Записывает в header->num_channels значение (U8 ) h->num_channels
480 Записывает в header->sample_rate значение (U16) h->sample_rate
482 Вызывает memcpy(header->subband_predicted_sum, h->subband_predicted_sum, 24)
483 Цикл — for (int i=0; i < MAX_BANDS/4; ++i)
484   Записывает в header->mantissa_param[0][i][0] значение h->mantissa_param[0][i*4+0][0]
485   Записывает в header->mantissa_param[0][i][1] значение h->mantissa_param[0][i*4+0][1]
486   Записывает в header->mantissa_param[1][i][0] значение h->mantissa_param[1][i*4+0][0]
487   Записывает в header->mantissa_param[1][i][1] значение h->mantissa_param[1][i*4+0][1]
489 Записывает в header->bytes_bias значение h->bytes_bias
492 Цикл — for (int i=0; i < NUM_NZ_MODE/2; ++i)
493   Записывает в header->nzmode_data1[i] значение h->nzmode_num64[2*i+0] | (h->nzmode_num64[2*i+1] << 4)
496 Цикл — for (int i=0; i < NUM_SELECTOR_MODES; ++i)
497   Объявляет — U8 value = 0;
498   Цикл — for (int j=0; j < 4; ++j)
499     Обновляет value операцией |= с h->nzmode_selectors[j][i] << (2*j)
500   Записывает в header->nzmode_data2[i] значение value
504 Цикл — for (int i=0; i < NUM_NZ_MODE-1; ++i)
505   Цикл — for (int j=0; j < MAX_NZ_BLOCKS/2; ++j)
506     Объявляет — U8 value;
507     Записывает в value значение h->nzmode_huff[i][j*2+0]
508     Обновляет value операцией |= с h->nzmode_huff[i][j*2+1] << 4
509     Записывает в header->nzmode_data3[i*MAX_NZ_BLOCKS/2+j] значение value
513 Возвращает sizeof(*header)
```

<a id="sym-1519125"></a>

## radaudio_check_stream_header

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 516 · function

```
rrbool radaudio_check_stream_header(U8 * raw_header,size_t raw_header_bytes_valid)
```

AST · строки 516–522

```
518 Объявляет — radaudio_stream_header *header = (radaudio_stream_header *) raw_header;
519 Если (raw_header_bytes_valid < 8)
520   Возвращает false
521 Возвращает (0 == memcmp(header->magic, RADAUDIO_MAGIC, sizeof(header->magic)))
```

<a id="sym-1519126"></a>

## radaudio_unpack_stream_header

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_common.inl, строка 524 · function

```
size_t radaudio_unpack_stream_header(U8 * raw_header,size_t raw_header_bytes_valid,radaudio_stream_header_unpacked * h)
```

AST · строки 524–595

```
526 Объявляет — radaudio_stream_header *header = (radaudio_stream_header *) raw_header;
528 Если (!radaudio_check_stream_header(raw_header, raw_header_bytes_valid))
529   Возвращает 0
533 Объявляет — size_t required_header_bytes = sizeof(radaudio_stream_header) - sizeof(header->padding);
534 Если (raw_header_bytes_valid < required_header_bytes)
535   Возвращает 0
537 Записывает в h->sample_rate_mode значение radaudio_code_sample_rate(header->sample_rate)
538 Если (h->sample_rate_mode < 0)
539   Возвращает 0
541 Записывает в h->sample_rate значение header->sample_rate
542 Записывает в h->num_channels значение header->num_channels
543 Записывает в h->version значение header->version
544 Записывает в h->bytes_bias значение header->bytes_bias
545 Вызывает memcpy(h->subband_predicted_sum, header->subband_predicted_sum, 24)
546 Вызывает memcpy(h->mantissa_param, header->mantissa_param, sizeof(header->mantissa_param))
548 Цикл — for (int i=0; i < MAX_BANDS/4; ++i)
549   Цикл — for (int j=0; j < 4; ++j)
550     Записывает в h->mantissa_param[0][i*4+j][0] значение header->mantissa_param[0][i][0]
551     Записывает в h->mantissa_param[0][i*4+j][1] значение header->mantissa_param[0][i][1]
552     Записывает в h->mantissa_param[1][i*4+j][0] значение header->mantissa_param[1][i][0]
553     Записывает в h->mantissa_param[1][i*4+j][1] значение header->mantissa_param[1][i][1]
558 Цикл — for (int i=0; i < NUM_NZ_MODE/2; ++i)
559   Записывает в h->nzmode_num64[2*i+0] значение header->nzmode_data1[i] & 15
560   Записывает в h->nzmode_num64[2*i+1] значение header->nzmode_data1[i] >> 4
564 Цикл — for (int i=0; i < NUM_SELECTOR_MODES; ++i)
565   Объявляет — U8 value = header->nzmode_data2[i];
566   Цикл — for (int j=0; j < 4; ++j)
567     Записывает в h->nzmode_selectors[j][i] значение (value >> (2*j)) & 3
572 Цикл — for (int i=0; i < NUM_NZ_MODE-1; ++i)
573   Цикл — for (int j=0; j < MAX_NZ_BLOCKS/2; ++j)
574     Объявляет — U8 value = header->nzmode_data3[i*MAX_NZ_BLOCKS/2+j];
575     Записывает в h->nzmode_huff[i][j*2+0] значение value & 15
576     Записывает в h->nzmode_huff[i][j*2+1] значение value >> 4
580 Объявляет — radaudio_rate_info *bi = &radaudio_rateinfo[0][h->sample_rate_mode];
582 Цикл — for (int i=0; i < bi->num_bands; ++i)
583   Если (bi->num_subbands_for_band[i] != 1)
584     Записывает в h->subband_bias[i] значение (S8) (SUBBAND_BIAS_CENTER - (h->subband_predicted_sum[i] / bi->num_subbands_for_band[i]))
586   Иначе
587     Записывает в h->subband_bias[i] значение (S8) -1
589 Если (h->num_channels < 1 || h->num_channels > 2)
590   Возвращает 0
591 Если (h->version > MAX_VALID_VERSION)
592   Возвращает 0
594 Возвращает sizeof(*header)
```

<a id="sym-1519127"></a>

## e

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 90 · function

```
int e(int code)
```

AST · строки 90–93

```
92 Возвращает code
```

<a id="sym-1519128"></a>

## decode_vbstream_init

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 145 · function

```
void decode_vbstream_init(rada_bit_decoder * d,U8 * bitstream,U8 * end,int * error)
```

AST · строки 145–175

```
147 Если (bitstream > end)
150   Записывает в d->bitstream значение bitstream
151   Записывает в d->end значение end
152   Записывает в d->read_pos_in_bits значение 0
153   Записывает в d->fast_num_bits значение 0
154   Записывает в d->total_num_bits значение 0
155   Завершает вызов без значения
158 Записывает в d->bitstream значение bitstream
159 Записывает в d->end значение end
160 Записывает в d->read_pos_in_bits значение 0
162 Объявляет — size_t num_bytes = end - bitstream;
163 Если (num_bytes > MAX_ENCODED_BLOCK_BYTES)
165   Записывает в num_bytes значение 0
166   Записывает в *error значение 1
169 Записывает в d->total_num_bits значение (U32) (num_bytes * 8)
170 Если (d->total_num_bits >= 32)
171   Записывает в d->fast_num_bits значение d->total_num_bits - 32
172 Иначе
173   Записывает в d->fast_num_bits значение 0
```

<a id="sym-1519129"></a>

## decode_vbstream_bits_cold

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 178 · function

```
RADNOINLINE U32 decode_vbstream_bits_cold(rada_bit_decoder * d,int bitlength,int * error)
```

AST · строки 178–202

```
181 Если (d->read_pos_in_bits + bitlength > d->total_num_bits)
182   Записывает в *error значение 1
183   Возвращает 0
187 Если (bitlength == 0)
188   Возвращает 0
191 Объявляет — size_t first_byte = (d->read_pos_in_bits >> 3);
192 Объявляет — U32 bits = d->bitstream[first_byte++];
193 Объявляет — U32 shift = 8;
194 Цикл с условием — while (d->bitstream+first_byte < d->end)
195   Записывает в bits значение bits + (d->bitstream[first_byte++] << shift)
196   Обновляет shift операцией += с 8
198 Обновляет bits операцией >>= с (d->read_pos_in_bits & 7)
199 Обновляет bits операцией &= с (1 << bitlength)-1
200 Обновляет d->read_pos_in_bits операцией += с bitlength
201 Возвращает bits
```

<a id="sym-1519130"></a>

## decode_vbstream_bits

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 204 · function

```
RADFORCEINLINE U32 decode_vbstream_bits(rada_bit_decoder * d,int bitlength,int * error)
```

AST · строки 204–218

```
207 Если (d->read_pos_in_bits < d->fast_num_bits)
209   Объявляет — size_t first_byte = (d->read_pos_in_bits >> 3);
210   Объявляет — U32 bits = RR_GET32_LE(d->bitstream + first_byte);
211   Обновляет bits операцией >>= с (d->read_pos_in_bits & 7)
212   Обновляет bits операцией &= с (1 << bitlength)-1
213   Обновляет d->read_pos_in_bits операцией += с bitlength
214   Возвращает bits
215 Иначе
216   Возвращает decode_vbstream_bits_cold(d, bitlength, error)
```

<a id="sym-1519131"></a>

## huff_decode_precise_finish

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 243 · function

```
rrbool huff_decode_precise_finish(rada_internal_huff_state * s,radaudio_huffman * huff)
```

AST · строки 243–379

```
245 Объявляет — const U8 * in0 = s->bitp[0];
246 Объявляет — const U8 * in1 = s->bitp[1];
247 Объявляет — const U8 * in2 = s->bitp[2];
249 Объявляет — U32 bits0 = s->bits[0], bitc0 = s->bitc[0];
250 Объявляет — U32 bits1 = s->bits[1], bitc1 = s->bitc[1];
251 Объявляет — U32 bits2 = s->bits[2], bitc2 = s->bitc[2];
253 Если (in0 > in2)
254   Возвращает false
256 Объявляет — U8 *decodeptr = s->decodeptr;
257 Объявляет — U8 *decodeend = s->decodeend;
259 Операция — #define DECONE(strm) \ peek = bits##strm & NEWLZ_HUFF_DECODE_TABLE_MASK; \ cl = huff->decode[peek].length; \ sym = huff->decode[peek].symbol; \ bits##strm >>= cl & HUFF32LENMASK; bitc##strm -= cl; \ *decodeptr++ = (U8) sym
266 Операция — #define DECTHREE() \ DECONE(0); \ DECONE(1); \ DECONE(2)
271 Вызывает RR_COMPILER_ASSERT( NEWLZ_HUFF_CODELEN_LIMIT <= 12 )
272 Операция — #define N_DECS_PER_REFILL 2
273 Операция — #define TRIPLE_DECS_PER_REFILL (3*N_DECS_PER_REFILL)
276 Если (in1 - in2 >= 4 && decodeend - decodeptr >= TRIPLE_DECS_PER_REFILL)
278   Обновляет in1 операцией -= с 4
279   Обновляет decodeend операцией -= с TRIPLE_DECS_PER_REFILL-1
281   Цикл с условием — while (decodeptr < decodeend)
284     Если (in0 > in2 || in2 > in1)
285       Выходит из ближайшего цикла или switch — break;
292     Обновляет bits0 операцией |= с RR_GET32_LE(in0) << bitc0
293     Обновляет in0 операцией += с (31 - bitc0)>>3
294     Обновляет bitc0 операцией |= с 24
296     Обновляет bits1 операцией |= с RR_GET32_BE(in1) << bitc1
297     Обновляет in1 операцией -= с (31 - bitc1)>>3
298     Обновляет bitc1 операцией |= с 24
300     Обновляет bits2 операцией |= с RR_GET32_LE(in2) << bitc2
301     Обновляет in2 операцией += с (31 - bitc2)>>3
302     Обновляет bitc2 операцией |= с 24
304     Объявляет — U32 peek;
304     Объявляет — int cl;
304     Объявляет — int sym;
306     Вызывает RR_COMPILER_ASSERT( N_DECS_PER_REFILL == 2 )
307     Вызывает DECTHREE()
308     Вызывает DECTHREE()
311   Обновляет decodeend операцией += с TRIPLE_DECS_PER_REFILL-1
312   Обновляет in1 операцией += с 4
315   Обновляет in0 операцией -= с (bitc0 >> 3)
315   Обновляет bitc0 операцией &= с 7
316   Обновляет in1 операцией += с (bitc1 >> 3)
316   Обновляет bitc1 операцией &= с 7
317   Обновляет in2 операцией -= с (bitc2 >> 3)
317   Обновляет bitc2 операцией &= с 7
321 Цикл с условием — while (decodeptr < decodeend)
323   Объявляет — U32 peek, cl, sym;
326   Если (in2 - in0 > 1)
327     Обновляет bits0 операцией |= с RR_GET16_LE(in0) << bitc0
328   Иначе
328     Если (in2 - in0 == 1)
329       Обновляет bits0 операцией |= с in0[0] << bitc0
331   Вызывает DECONE(0)
332   Обновляет in0 операцией += с (7 - bitc0) >> 3
333   Обновляет bitc0 операцией &= с 7
335   Если (decodeptr >= decodeend)
336     Выходит из ближайшего цикла или switch — break;
339   Если (in1 - in2 > 1)
341     Обновляет bits1 операцией |= с RR_GET16_BE(in1 - 2) << bitc1
342     Обновляет bits2 операцией |= с RR_GET16_LE(in2) << bitc2
344   Иначе
344     Если (in1 - in2 == 1)
347       Обновляет bits1 операцией |= с in2[0] << bitc1
348       Обновляет bits2 операцией |= с in2[0] << bitc2
351   Вызывает DECONE(1)
352   Обновляет in1 операцией -= с (7 - bitc1) >> 3
353   Обновляет bitc1 операцией &= с 7
355   Если (decodeptr >= decodeend)
356     Выходит из ближайшего цикла или switch — break;
358   Вызывает DECONE(2)
359   Обновляет in2 операцией += с (7 - bitc2) >> 3
360   Обновляет bitc2 операцией &= с 7
362   Если (in0 > in2 || in2 > in1)
363     Возвращает false
366 Если (decodeptr != decodeend)
367   Возвращает false
369 Операция — #undef DECONE
370 Операция — #undef DECTHREE
371 Операция — #undef N_DECS_PER_REFILL
372 Операция — #undef TRIPLE_DECS_PER_REFILL
374 Записывает в s->bitp[0] значение in0
374 Записывает в s->bits[0] значение bits0
374 Записывает в s->bitc[0] значение bitc0
375 Записывает в s->bitp[1] значение in1
375 Записывает в s->bits[1] значение bits1
375 Записывает в s->bitc[1] значение bitc1
376 Записывает в s->bitp[2] значение in2
376 Записывает в s->bits[2] значение bits2
376 Записывает в s->bitc[2] значение bitc2
378 Возвращает true
```

<a id="sym-1519132"></a>

## huff_decode_inner64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 382 · function

```
rrbool huff_decode_inner64(rada_internal_huff_state * s,radaudio_huffman * huff)
```

AST · строки 382–484

```
385 Объявляет — const U8 * in0 = s->bitp[0];
386 Объявляет — const U8 * in1 = s->bitp[1];
387 Объявляет — const U8 * in2 = s->bitp[2];
389 Объявляет — U8 * decodeptr = s->decodeptr;
390 Объявляет — U8 * decodeend = s->decodeend;
393 Ветка препроцессора — #if (56/NEWLZ_HUFF_CODELEN_LIMIT) >= 5
394   Операция — #define N_DECS_PER_REFILL 5
395   Ветка препроцессора — #elif (56/NEWLZ_HUFF_CODELEN_LIMIT) >= 4
396     Операция — #define N_DECS_PER_REFILL 4
397     Ветка препроцессора — #else
398       Операция — #define N_DECS_PER_REFILL 3
400 Операция — #define TRIPLE_DECS_PER_REFILL (3*N_DECS_PER_REFILL)
403 Если (decodeend - decodeptr > TRIPLE_DECS_PER_REFILL-1 && in1 - in2 > 8)
406   Обновляет decodeend операцией -= с TRIPLE_DECS_PER_REFILL-1
407   Обновляет in1 операцией -= с 8
409   Объявляет — U64 bits0=s->bits[0], bitcount0 = s->bitc[0];
410   Объявляет — U64 bits1=s->bits[1], bitcount1 = s->bitc[1];
411   Объявляет — U64 bits2=s->bits[2], bitcount2 = s->bitc[2];
412   Объявляет — const U8 *hufftab_base = &huff->decode[0].length;
414   Операция — #define DECONE(strm) \ /* NOTE(fg): This address calc is a single UBFIZ */ \ tabv = (bits##strm & NEWLZ_HUFF_DECODE_TABLE_MASK) * sizeof(radaudio_huff_symbol); \ tabv = RR_GET16_LE((const U16 *) (hufftab_base + tabv)); \ bits##strm >>= tabv & 63; bitcount##strm -= tabv; \ *decodeptr++ = (U8) (tabv >> 8)
421   Операция — #define DECTHREE() \ DECONE(0); \ DECONE(1); \ DECONE(2)
426   Цикл с условием — while (decodeptr < decodeend)
429     Если (in0 > in2)
430       Выходит из ближайшего цикла или switch — break;
431     Если (in2 > in1)
432       Выходит из ближайшего цикла или switch — break;
435     Объявляет — U64 next0 = RR_GET64_LE(in0);
436     Обновляет bits0 операцией |= с next0 << bitcount0
437     Обновляет in0 операцией += с (63 - bitcount0)>>3
438     Обновляет bitcount0 операцией |= с 56
440     Объявляет — U64 next1 = RR_GET64_BE(in1);
441     Обновляет bits1 операцией |= с next1 << bitcount1
442     Обновляет in1 операцией -= с (63 - bitcount1)>>3
443     Обновляет bitcount1 операцией |= с 56
445     Объявляет — U64 next2 = RR_GET64_LE(in2);
446     Обновляет bits2 операцией |= с next2 << bitcount2
447     Обновляет in2 операцией += с (63 - bitcount2)>>3
448     Обновляет bitcount2 операцией |= с 56
450     Объявляет — U32 tabv;
452     Вызывает RR_COMPILER_ASSERT( N_DECS_PER_REFILL >= 3 && N_DECS_PER_REFILL <= 5 )
453     Вызывает DECTHREE()
454     Вызывает DECTHREE()
455     Вызывает DECTHREE()
456     Ветка препроцессора — #if N_DECS_PER_REFILL > 3
457       Вызывает DECTHREE()
459     Ветка препроцессора — #if N_DECS_PER_REFILL > 4
460       Вызывает DECTHREE()
464     Обновляет bitcount0 операцией &= с 63
465     Обновляет bitcount1 операцией &= с 63
466     Обновляет bitcount2 операцией &= с 63
468   Операция — #undef DECONE
469   Операция — #undef DECTHREE
471   Обновляет in1 операцией += с 8
474   Записывает в s->decodeptr значение decodeptr
475   Записывает в s->bitp[0] значение in0 - (bitcount0 >> 3)
475   Записывает в s->bits[0] значение (U32) (bits0 & 0xff)
475   Записывает в s->bitc[0] значение bitcount0 & 7
476   Записывает в s->bitp[1] значение in1 + (bitcount1 >> 3)
476   Записывает в s->bits[1] значение (U32) (bits1 & 0xff)
476   Записывает в s->bitc[1] значение bitcount1 & 7
477   Записывает в s->bitp[2] значение in2 - (bitcount2 >> 3)
477   Записывает в s->bits[2] значение (U32) (bits2 & 0xff)
477   Записывает в s->bitc[2] значение bitcount2 & 7
480 Операция — #undef N_DECS_PER_REFILL
481 Операция — #undef TRIPLE_DECS_PER_REFILL
483 Возвращает huff_decode_precise_finish(s, huff)
```

<a id="sym-1519133"></a>

## decode_huff_array

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 487 · function

```
void decode_huff_array(huff3_decoder * ds,radaudio_huffman * huff,U8 * array,int length,int * error)
```

AST · строки 487–526

```
489 Объявляет — rada_internal_huff_state s;
491 Записывает в s.decodeptr значение array
492 Записывает в s.decodeend значение array+length
495 Цикл — for (int i=0; i <= 2; i += 2)
496   Записывает в s.bitp[i] значение &ds->stream[i].bitstream[ds->stream[i].read_pos_in_bits>>3]
497   Записывает в s.bitc[i] значение (0-ds->stream[i].read_pos_in_bits) & 7
498   Если (s.bitc[i] == 0)
499     Записывает в s.bits[i] значение 0
500   Иначе
501     Записывает в s.bits[i] значение *(s.bitp[i]) >> (8-s.bitc[i])
502     Операция — ++s.bitp[i]
506 Записывает в s.bitp[1] значение &ds->stream[1].bitstream[-(int)(ds->stream[1].read_pos_in_bits>>3)]
507 Записывает в s.bitc[1] значение (0-ds->stream[1].read_pos_in_bits) & 7
508 Если (s.bitc[1] == 0)
509   Записывает в s.bits[1] значение 0
510 Иначе
511   Записывает в s.bits[1] значение *(s.bitp[1]-1) >> (8-s.bitc[1])
512   Операция — --s.bitp[1]
515 Ветка препроцессора — #ifdef __RAD64REGS__
516   Если (!huff_decode_inner64(&s, huff))
517     Записывает в *error значение 1
518   Ветка препроцессора — #else
519     Если (!huff_decode_precise_finish(&s, huff))
520       Записывает в *error значение 1
523 Записывает в ds->stream[0].read_pos_in_bits значение (int) (8*(s.bitp[0] - ds->stream[0].bitstream) - s.bitc[0])
524 Записывает в ds->stream[2].read_pos_in_bits значение (int) (8*(s.bitp[2] - ds->stream[2].bitstream) - s.bitc[2])
525 Записывает в ds->stream[1].read_pos_in_bits значение (int) (8*(ds->stream[1].bitstream - s.bitp[1]) - s.bitc[1])
```

<a id="sym-1519134"></a>

## compute_windowed_sum_multiple64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 530 · function

```
void compute_windowed_sum_multiple64(radaudio_decoder_state * ds,float * output,int n,const float * fwd_data,S16 * rev_data,int revlen,int revoff,float rev_scale,const float * window,int block_number,int channel,int stream_offset)
```

AST с фрагментами · строки 530–596

```
534 Вызывает rrAssert(n % 64 == 0)
564 Объявляет — const float *fwd = fwd_data;
565 Объявляет — S16 *rev = rev_data + revoff;
567 Ветка препроцессора — #if defined(DO_BUILD_SSE4) || defined(DO_BUILD_AVX2)
568   Если (ds->cpu.has_sse2)
569     Ветка препроцессора — #ifdef DO_BUILD_AVX2
570       Если (ds->cpu.has_avx2)
571         Вызывает radaudio_avx2_compute_windowed_sum_multiple16(output, n, fwd, rev, rev_scale, window)
572       Фрагмент с неоднозначным синтаксисом — else
574     Вызывает radaudio_sse2_compute_windowed_sum_multiple8(output, n, fwd, rev, rev_scale, window)
575     Завершает вызов без значения
579 Ветка препроцессора — #if defined(DO_BUILD_NEON)
581   Вызывает radaudio_neon_compute_windowed_sum_multiple8(output, n, fwd, rev, rev_scale, window)
583   Ветка препроцессора — #else
585     Объявляет — SINTa N2 = n >> 1;
587     Цикл — for (SINTa j = 0; j < N2; ++j)
588       Записывает в output[j] значение rev_scale * rev[j] * window[n-1-j] - fwd[N2-1-j] * window[j]
591     Цикл — for (SINTa j = 0; j < N2; ++j)
592       Записывает в output[j+N2] значение rev_scale * rev[N2-1-j] * window[N2-1-j] + fwd[j] * window[N2+j]
```

<a id="sym-1519135"></a>

## copy_samples_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 598 · function

```
void copy_samples_multiple16(float * output,int n,const float * input)
```

AST · строки 598–603

```
600 Вызывает rrAssert(n % 16 == 0)
602 Вызывает memcpy(output, input, 4*n)
```

<a id="sym-1519136"></a>

## copy_samples_multiple16_scaled

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 605 · function

```
void copy_samples_multiple16_scaled(float * output,int n,const S16 * input,float rescale)
```

AST · строки 605–618

```
607 Вызывает rrAssert(n % 16 == 0)
608 Цикл — for (int i=0; i < n; i += 8)
609   Записывает в output[i+0] значение input[i+0] * rescale
610   Записывает в output[i+1] значение input[i+1] * rescale
611   Записывает в output[i+2] значение input[i+2] * rescale
612   Записывает в output[i+3] значение input[i+3] * rescale
613   Записывает в output[i+4] значение input[i+4] * rescale
614   Записывает в output[i+5] значение input[i+5] * rescale
615   Записывает в output[i+6] значение input[i+6] * rescale
616   Записывает в output[i+7] значение input[i+7] * rescale
```

<a id="sym-1519137"></a>

## build_rand_state

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 620 · function

```
void build_rand_state(U32 * rand_state,U32 randval)
```

AST · строки 620–627

```
622 Объявляет — U32 r2 = (U32) (((randval + 5000) * (U64) 0xc4ceb9fe1a85ec53ULL) >> 33);
623 Записывает в rand_state[0] значение randval
624 Записывает в rand_state[1] значение r2
625 Записывает в rand_state[2] значение randval ^ 0x55555555
626 Записывает в rand_state[3] значение r2 ^ 0x55555555
```

<a id="sym-1519138"></a>

## randomize_long_block_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 629 · function

```
void randomize_long_block_8x8_Nx16(radaudio_decoder_state * ds,S8 * quantized_coeff,U32 randval,int num_subbands,int * num_coeffs_for_band)
```

AST · строки 629–711

```
631 Вызывает RAD_ALIGN(U32, rand_state[4], 16)
632 Вызывает build_rand_state(rand_state, randval)
634 Объявляет — static S8 random_table[16] = { -1,1, -2,2, -3,3, -4,4, -5,5, -6,6, -7,7, -8,8 };
638 Ветка препроцессора — #ifdef DO_BUILD_SSE4
639   Если (ds->cpu.has_sse4_1)
640     Вызывает radaudio_sse4_randomize_long_block_8x8_Nx16(quantized_coeff, rand_state, num_subbands)
641     Завершает вызов без значения
645 Объявляет — int j;
647 Объявляет — int cb = 0;
648 Объявляет — U32 randval0 = rand_state[0];
649 Объявляет — U32 randval1 = rand_state[1];
650 Цикл — for (j=0; num_coeffs_for_band[j] == 4; ++j)
651   Если (RR_GET64_NATIVE(&quantized_coeff[cb]) == 0)
652     Объявляет — U32 rbits = randval0 >> 4;
653     Записывает в randval0 значение lcg(randval0)
654     Цикл — for (int i=0; i < 4; ++i)
655       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
656       Обновляет rbits операцией >>= с 8
659   Обновляет cb операцией += с 4
662 Цикл — for (; num_coeffs_for_band[j] == 8; ++j)
663   Если (RR_GET64_NATIVE(&quantized_coeff[cb]) == 0)
664     Объявляет — U32 rbits = randval0 >> 4;
665     Записывает в randval0 значение lcg(randval0)
666     Цикл — for (int i=0; i < 4; ++i)
667       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
668       Обновляет rbits операцией >>= с 8
670     Записывает в rbits значение randval1 >> 4
671     Записывает в randval1 значение lcg(randval1)
672     Цикл — for (int i=4; i < 8; ++i)
673       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
674       Обновляет rbits операцией >>= с 8
677   Обновляет cb операцией += с 8
679 Записывает в rand_state[0] значение randval0
680 Записывает в rand_state[1] значение randval1
682 Цикл — for (; j < num_subbands; ++j)
683   Если ((RR_GET64_NATIVE(&quantized_coeff[cb+0]) | RR_GET64_NATIVE(&quantized_coeff[cb+8])) == 0)
684     Объявляет — U32 rbits = rand_state[0] >> 4;
685     Записывает в rand_state[0] значение lcg(rand_state[0])
686     Цикл — for (int i=0; i < 4; ++i)
687       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
688       Обновляет rbits операцией >>= с 8
690     Записывает в rbits значение rand_state[1] >> 4
691     Записывает в rand_state[1] значение lcg(rand_state[1])
692     Цикл — for (int i=4; i < 8; ++i)
693       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
694       Обновляет rbits операцией >>= с 8
696     Записывает в rbits значение rand_state[2] >> 4
697     Записывает в rand_state[2] значение lcg(rand_state[2])
698     Цикл — for (int i=8; i < 12; ++i)
699       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
700       Обновляет rbits операцией >>= с 8
702     Записывает в rbits значение rand_state[3] >> 4
703     Записывает в rand_state[3] значение lcg(rand_state[3])
704     Цикл — for (int i=12; i < 16; ++i)
705       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
706       Обновляет rbits операцией >>= с 8
709   Обновляет cb операцией += с 16
```

<a id="sym-1519139"></a>

## randomize_short_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 713 · function

```
void randomize_short_block(S8 quantized_coeff[],U32 randval,int num_bands,int * num_coeffs_for_band)
```

AST · строки 713–777

```
715 Объявляет — static S8 random_table[16] = { -1,1, -2,2, -3,3, -4,4, -5,5, -6,6, -7,7, -8,8 };
717 Объявляет — int cb = 0;
718 Объявляет — U32 rbits = randval;
719 Записывает в randval значение lcg(randval)
720 Обновляет rbits операцией >>= с 10
723 Цикл — for (int j=0; j < 4; ++j)
724   Если (quantized_coeff[j] == 0)
725     Записывает в quantized_coeff[j] значение random_table[rbits & 1]
727   Обновляет rbits операцией >>= с 4
731 Цикл — for (int j=4; j < 8; ++j)
732   Если (RR_GET16_LE_UNALIGNED(&quantized_coeff[j*2-4]) == 0)
733     Операция — rbits = randval, randval = lcg(randval)
734     Обновляет rbits операцией >>= с 20
735     Записывает в quantized_coeff[j*2-4] значение random_table[rbits & 15]
736     Записывает в quantized_coeff[j*2-3] значение random_table[(rbits >> 4) & 15]
741 Цикл — for (int j=8; j < 13; ++j)
742   Если (RR_GET32_LE_UNALIGNED(&quantized_coeff[j*4-20]) == 0)
743     Операция — rbits = randval, randval = lcg(randval)
744     Записывает в quantized_coeff[j*4-20] значение random_table[(rbits >> 12) & 15]
745     Записывает в quantized_coeff[j*4-19] значение random_table[(rbits >> 16) & 15]
746     Записывает в quantized_coeff[j*4-18] значение random_table[(rbits >> 20) & 15]
747     Записывает в quantized_coeff[j*4-17] значение random_table[(rbits >> 24) & 15]
752 Записывает в cb значение 4*1 + 4*2 + 5*4
753 Цикл — for (int j=13; j < num_bands; ++j)
754   Объявляет — int i;
755   Объявляет — U32 sum1=0, sum2=0;
756   Объявляет — int num = num_coeffs_for_band[j];
757   Цикл — for (i=0; i < num; i += 8)
758     Обновляет sum1 операцией |= с RR_GET32_LE_UNALIGNED(&quantized_coeff[cb+i+0])
759     Обновляет sum2 операцией |= с RR_GET32_LE_UNALIGNED(&quantized_coeff[cb+i+4])
761   Если ((sum1|sum2) == 0)
762     Цикл — for (i=0; i+7 < num; i += 8)
763       Операция — rbits = randval, randval = lcg(randval)
764       Цикл — for (int k=0; k < 8; ++k)
765         Записывает в quantized_coeff[cb+i+k] значение random_table[rbits & 15]
766         Обновляет rbits операцией >>= с 4
769     Операция — rbits = randval, randval = lcg(randval)
770     Цикл — for (; i < num; ++i)
771       Записывает в quantized_coeff[cb+i] значение random_table[rbits & 15]
772       Обновляет rbits операцией >>= с 4
775   Обновляет cb операцией += с num_coeffs_for_band[j]
```

<a id="sym-1519140"></a>

## count_bytes_below_value_sentinel16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 779 · function

```
int count_bytes_below_value_sentinel16(radaudio_decoder_state * ds,U8 * data,int num_bytes,U8 threshold)
```

AST · строки 779–795

```
781 Ветка препроцессора — #ifdef DO_BUILD_SSE4
782   Если (ds->cpu.has_sse2)
783     Возвращает radaudio_sse2_count_bytes_below_value_sentinel16(data, num_bytes, threshold)
786 Ветка препроцессора — #if defined(DO_BUILD_NEON)
787   Возвращает radaudio_neon_count_bytes_below_value_sentinel16(data, num_bytes, threshold)
788   Ветка препроцессора — #else
789     Объявляет — int num=0;
790     Цикл — for (int i=0; i < num_bytes; ++i)
791       Обновляет num операцией += с (data[i] < threshold)
793     Возвращает num
```

<a id="sym-1519141"></a>

## count_set_bits_multiple8_sentinel8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 798 · function

```
int count_set_bits_multiple8_sentinel8(radaudio_decoder_state * ds,U8 * data,int num_bytes)
```

AST · строки 798–843

```
800 Ветка препроцессора — #ifdef DO_BUILD_SSE4
801   Если (ds->cpu.has_sse4_1)
802     Возвращает radaudio_intel_popcnt_count_set_bits_read_multiple8_sentinel8(data, num_bytes)
804 Ветка препроцессора — #ifdef DO_BUILD_NEON
805   Возвращает radaudio_neon_count_set_bits_read_multiple8_sentinel8(data, num_bytes)
808 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
809   Ветка препроцессора — #ifdef __RAD64REGS__
811     Объявляет — int num=0;
812     Объявляет — int padded_size = (num_bytes + 7) & ~7;
813     Если (num_bytes != padded_size)
814       Вызывает RR_PUT64_NATIVE(&data[num_bytes], 0)
815     Цикл — for (int i=0; i < padded_size; i += 8)
816       Объявляет — U64 value = RR_GET64_NATIVE(&data[i]);
817       Записывает в value значение value - ((value >> 1) & 0x5555555555555555ull)
820       Объявляет — U64 threes = 0x0303030303030303ull;
821       Записывает в value значение (value & threes) + ((value >> 2) & threes) + ((value >> 4) & threes) + ((value >> 6) & threes)
823       Записывает в value значение (value * 0x0101010101010101ull) >> 56
824       Обновляет num операцией += с (int)value
826     Ветка препроцессора — #else
828       Объявляет — int num=0;
829       Объявляет — int padded_size = (num_bytes + 3) & ~3;
830       Если (num_bytes != padded_size)
831         Вызывает RR_PUT32_NATIVE(&data[num_bytes], 0)
832       Цикл — for (int i=0; i < padded_size; i += 4)
833         Объявляет — U32 value = RR_GET32_NATIVE(&data[i]);
834         Записывает в value значение value - ((value >> 1) & 0x55555555)
835         Записывает в value значение (value & 0x33333333) + ((value>> 2) & 0x33333333)
836         Записывает в value значение (value & 0x0f0f0f0f) + ((value>> 4) & 0x0f0f0f0f)
837         Записывает в value значение (value * 0x01010101) >> 24
838         Обновляет num операцией += с (int)value
841   Возвращает num
```

<a id="sym-1519142"></a>

## unpack_nibbles_input_excess16_output_excess16_multiple32_default1

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 848 · function

```
void unpack_nibbles_input_excess16_output_excess16_multiple32_default1(radaudio_decoder_state * ds,S8 * unpacked,U8 * packed,int num_packed)
```

AST · строки 848–872

```
850 Ветка препроцессора — #ifdef DO_BUILD_SSE4
851   Если (ds->cpu.has_sse2)
852     Вызывает radaudio_sse2_unpack_nibbles_read_sentinel16_write_multiple32(unpacked, packed, num_packed, 0x1111111111111111ull)
853     Завершает вызов без значения
856 Ветка препроцессора — #ifdef DO_BUILD_NEON
858   Вызывает radaudio_neon_unpack_nibbles_read_sentinel16_write_multiple32(unpacked, packed, num_packed, 0x1111111111111111ull)
859   Завершает вызов без значения
863 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
864   Цикл — for (int i=0; i < num_packed; ++i)
865     Записывает в unpacked[i*2+0] значение (S8) (packed[i] & 15)
866     Записывает в unpacked[i*2+1] значение (S8) (packed[i] >> 4)
869   Вызывает RR_PUT64_NATIVE(&unpacked[num_packed*2+0], 0x0101010101010101ull)
870   Вызывает RR_PUT64_NATIVE(&unpacked[num_packed*2+8], 0x0101010101010101ull)
```

<a id="sym-1519143"></a>

## expand_nonzero_coefficients

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 876 · function

```
rrbool expand_nonzero_coefficients(radaudio_decoder_state * ds,S8 * nonzero_coefficients,int num_nonzero,S8 * big_coeff,S8 * big_limit,S8 * safe_read)
```

AST · строки 876–900

```
878 Если (safe_read - big_limit > 15)
879   Ветка препроцессора — #ifdef DO_BUILD_SSE4
880     Если (ds->cpu.has_sse2)
881       Возвращает radaudio_sse2_expand_coefficients_excess_read15(nonzero_coefficients, num_nonzero, big_coeff, big_limit)
884   Ветка препроцессора — #ifdef DO_BUILD_NEON
885     Возвращает radaudio_neon_expand_coefficients_excess_read15(nonzero_coefficients, num_nonzero, big_coeff, big_limit)
891 Цикл — for (int i = 0; i < num_nonzero; ++i)
892   Если (nonzero_coefficients[i] == 0)
893     Если (big_coeff == big_limit)
894       Возвращает false
895     Записывает в nonzero_coefficients[i] значение *big_coeff++
896   Иначе
897     Обновляет nonzero_coefficients[i] операцией -= с 8
899 Возвращает true
```

<a id="sym-1519144"></a>

## compute_band_energy_multiple4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 902 · function

```
void compute_band_energy_multiple4(radaudio_decoder_state * ds,F32 * band_energy,int num_bands,int band_exponent[],U16 fine_energy[],F32 band_scale_decode[])
```

AST · строки 902–929

```
904 Ветка препроцессора — #ifdef DO_BUILD_SSE4
905   Если (ds->cpu.has_sse2)
906     Вызывает radaudio_sse2_compute_band_energy_multiple4(band_energy, num_bands, band_exponent, fine_energy, band_scale_decode)
907     Завершает вызов без значения
911 Ветка препроцессора — #ifdef DO_BUILD_NEON
912   Вызывает radaudio_neon_compute_band_energy_multiple4(band_energy, num_bands, band_exponent, fine_energy, band_scale_decode)
913   Ветка препроцессора — #else
914     Цикл — for (int j=0; j < num_bands; ++j)
915       Объявляет — int qe = fine_energy[j];
916       Объявляет — F32 fe, ce, pe;
918       Записывает в pe значение qe / (float) (1 << MAX_FINE_ENERGY_BITS)
919       Записывает в fe значение (0.34375f*pe + 0.65625f)*pe + 1.0f
921       Если (band_exponent[j] == BAND_EXPONENT_NONE)
922         Записывает в ce значение 0
923       Иначе
924         Записывает в ce значение (float) (1 << (band_exponent[j] + 16))
926       Записывает в band_energy[j] значение (fe * ce) * band_scale_decode[j]
```

<a id="sym-1519145"></a>

## compute_subband_energy_skip12_excess_read7

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 931 · function

```
void compute_subband_energy_skip12_excess_read7(radaudio_decoder_state * ds,F32 * subband_energy,const F32 * band_energy,int num_bands,int num_subbands,int * num_subbands_for_band,U16 * quantized_subbands)
```

AST · строки 931–965

```
933 Ветка препроцессора — #ifdef DO_BUILD_SSE4
934   Если (ds->cpu.has_sse4_1)
935     Вызывает radaudio_sse4_compute_subband_energy_skip12_excess_read7(subband_energy, band_energy, num_bands, num_subbands_for_band, quantized_subbands)
936     Завершает вызов без значения
940 Ветка препроцессора — #ifdef DO_BUILD_NEON
941   Вызывает radaudio_neon_compute_subband_energy_skip12_excess_read7(subband_energy, band_energy, num_bands, num_subbands_for_band, quantized_subbands)
942   Ветка препроцессора — #else
943     Объявляет — int start, j;
944     Цикл — for (j=0; num_subbands_for_band[j] == 1; ++j)
945       Операция — ;
946     Записывает в start значение j
947     Цикл — for (; j < num_bands; ++j)
948       Объявляет — int sum=0;
949       Объявляет — int num = num_subbands_for_band[j];
951       Цикл — for (int i=0; i < num; ++i)
952         Обновляет sum операцией += с (quantized_subbands[start+i] * quantized_subbands[start+i])
955       Объявляет — F32 scale = band_energy[j] / sqrtf((F32) sum);
956       Вызывает rrAssert(!isnan(band_energy[j]))
957       Вызывает rrAssert(sum != 0)
958       Цикл — for (int i=0; i < num; ++i)
959         Записывает в subband_energy[start+i] значение scale * quantized_subbands[start+i]
961       Обновляет start операцией += с num
963     Вызывает rrAssert(start == num_subbands)
```

<a id="sym-1519146"></a>

## distribute_bitflag_coefficients_multiple64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 967 · function

```
void distribute_bitflag_coefficients_multiple64(radaudio_decoder_state * ds,S8 * quantized_coeff,int num_coeff,U8 * nonzero_flagbits,S8 * nonzero_coeffs,int * pcur_nonzero_coeffs)
```

AST · строки 967–1014

```
972 Ветка препроцессора — #ifdef DO_BUILD_SSE4
973   Если (ds->cpu.has_ssse3)
974     Вызывает radaudio_ssse3_distribute_bitflag_coefficients_multiple16( ds->cpu, quantized_coeff, num_coeff, nonzero_flagbits, nonzero_coeffs, pcur_nonzero_coeffs)
979     Завершает вызов без значения
982 Ветка препроцессора — #ifdef DO_BUILD_NEON
984   Вызывает radaudio_neon_distribute_bitflag_coefficients_multiple16( quantized_coeff, num_coeff, nonzero_flagbits, nonzero_coeffs, pcur_nonzero_coeffs)
988   Завершает вызов без значения
992 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
993   Объявляет — int cur_nonzero_coeffs = *pcur_nonzero_coeffs;
995   Вызывает memset(quantized_coeff, 0, num_coeff)
998   Объявляет — int pos=0;
999   Цикл — for (int i=0; i < num_coeff; i += 64)
1000     Объявляет — U64 flags = RR_GET64_LE(nonzero_flagbits + pos);
1001     Обновляет pos операцией += с 8
1004     Объявляет — int offset = i;
1005     Цикл с условием — while (flags)
1006       Объявляет — SINTa dist = rrCtz64(flags);
1007       Записывает в quantized_coeff[offset+dist] значение nonzero_coeffs[cur_nonzero_coeffs++]
1008       Записывает в flags значение rrClearLowestSetBit64(flags)
1012   Записывает в *pcur_nonzero_coeffs значение cur_nonzero_coeffs
```

<a id="sym-1519147"></a>

## distribute_nonzero_coefficients

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1016 · function

```
rrbool distribute_nonzero_coefficients(radaudio_decoder_state * ds,S8 * quantized_coeff,int num_coeff32,U8 * runlength_data,int * pcur_runlength_data,S8 * nonzero_coeffs,int * pcur_nonzero_coeffs,U8 * nonzero_flagbits,int num_nonzero_flagbits,int channel)
```

AST · строки 1016–1057

```
1022 Вызывает RR_UNUSED_VARIABLE(channel)
1023 Объявляет — SINTa num_coeff = num_coeff32;
1024 Объявляет — SINTa k=0;
1025 Если (num_nonzero_flagbits)
1026   Вызывает PROF_BEGIN(distribute_bitflag)
1027   Вызывает distribute_bitflag_coefficients_multiple64(ds, quantized_coeff, num_nonzero_flagbits, nonzero_flagbits, nonzero_coeffs, pcur_nonzero_coeffs)
1028   Вызывает PROF_END(distribute_bitflag)
1029   Записывает в k значение num_nonzero_flagbits
1032 Объявляет — const U8 *runlens = runlength_data + *pcur_runlength_data;
1033 Объявляет — const S8 *nzcoeffs = nonzero_coeffs + *pcur_nonzero_coeffs;
1035 Вызывает PROF_BEGIN(distribute_rle)
1036 Вызывает memset(quantized_coeff+k, 0, num_coeff-k)
1039 Цикл — for(;;)
1040   Объявляет — U8 rl = *runlens++;
1041   Если (rl == END_OF_ZERORUN)
1042     Выходит из ближайшего цикла или switch — break;
1043   Обновляет k операцией += с rl
1044   Если (rl < MAX_RUNLEN)
1045     Если (k >= num_coeff)
1046       Возвращает false
1047     Записывает в quantized_coeff[k] значение *nzcoeffs++
1048     Операция — ++k
1052 Записывает в *pcur_runlength_data значение (int)(SINTa)(runlens - runlength_data)
1053 Записывает в *pcur_nonzero_coeffs значение (int)(SINTa)(nzcoeffs - nonzero_coeffs)
1054 Вызывает PROF_END(distribute_rle)
1056 Возвращает true
```

<a id="sym-1519148"></a>

## dequantize_long_block_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1059 · function

```
void dequantize_long_block_8x8_Nx16(radaudio_decoder_state * ds,float * coeffs,S8 * quantized_coeff,float * subband_energy,int num_subbands,int * num_coeffs_for_band)
```

AST · строки 1059–1099

```
1061 Ветка препроцессора — #ifdef DO_BUILD_SSE4
1062   Если (ds->cpu.has_sse4_1)
1063     Вызывает radaudio_sse4_dequantize_long_block_8x8_Nx16(coeffs, quantized_coeff, subband_energy, num_subbands)
1064     Завершает вызов без значения
1068 Объявляет — int cb=0;
1069 Объявляет — int j=0;
1072 Цикл с условием — while (num_coeffs_for_band[j] < 16)
1073   Объявляет — F32 sum=1.e-20f,scale;
1074   Цикл — for (int i=0; i < num_coeffs_for_band[j]; ++i)
1075     Объявляет — F32 n = (F32) quantized_coeff[cb+i];
1076     Обновляет sum операцией += с n*n
1078   Записывает в scale значение subband_energy[j] / sqrtf(sum)
1079   Цикл — for (int i=0; i < 8; ++i)
1080     Записывает в coeffs[cb+i] значение quantized_coeff[cb+i] * scale
1081   Обновляет cb операцией += с num_coeffs_for_band[j]
1082   Операция — ++j
1086 Цикл — for (; j < num_subbands; ++j)
1087   Объявляет — F32 sum=1.e-20f,scale;
1088   Цикл — for (int i=0; i < 16; ++i)
1089     Объявляет — F32 n = (F32) quantized_coeff[cb+i];
1090     Обновляет sum операцией += с n*n
1092   Записывает в scale значение subband_energy[j] / sqrtf(sum)
1093   Цикл — for (int i=0; i < 16; ++i)
1094     Записывает в coeffs[cb+i] значение quantized_coeff[cb+i] * scale
1095   Обновляет cb операцией += с 16
1097 Цикл — for (int i=cb; i < RADAUDIO_LONG_BLOCK_LEN; ++i)
1098   Записывает в coeffs[i] значение 0
```

<a id="sym-1519149"></a>

## dequantize_long_block_with_random_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1101 · function

```
void dequantize_long_block_with_random_8x8_Nx16(radaudio_decoder_state * ds,F32 * coeffs,S8 * quantized_coeff,F32 * subband_energy,int num_subbands,int * num_coeffs_for_band,U32 randval)
```

AST · строки 1101–1124

```
1103 Ветка препроцессора — #ifdef DO_BUILD_SSE4
1104   Если (ds->cpu.has_sse4_1)
1105     Вызывает RAD_ALIGN(U32, rand_state[4], 16)
1106     Вызывает build_rand_state(rand_state, randval)
1107     Вызывает radaudio_sse4_dequantize_long_block_replace_0_with_random_8x8_Nx16(coeffs, quantized_coeff, subband_energy, num_subbands, rand_state)
1108     Завершает вызов без значения
1111 Ветка препроцессора — #ifdef DO_BUILD_NEON
1113   Вызывает RAD_ALIGN(U32, rand_state[4], 16)
1114   Вызывает build_rand_state(rand_state, randval)
1115   Вызывает radaudio_neon_dequantize_long_block_replace_0_with_random_8x8_Nx16(coeffs, quantized_coeff, subband_energy, num_subbands, rand_state)
1116   Завершает вызов без значения
1120 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
1121   Вызывает randomize_long_block_8x8_Nx16(ds, quantized_coeff, randval, num_subbands, num_coeffs_for_band)
1122   Вызывает dequantize_long_block_8x8_Nx16(ds, coeffs, quantized_coeff, subband_energy, num_subbands, num_coeffs_for_band)
```

<a id="sym-1519150"></a>

## scalar_dequantize_short_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1126 · function

```
void scalar_dequantize_short_block(float * coeffs,S8 * quantized_coeff,float * band_energy,int num_bands,int * num_coeffs_for_band)
```

AST · строки 1126–1184

```
1128 Объявляет — int i,j;
1129 Объявляет — int cb=0;
1131 Цикл — for (j=0; j < 4; ++j)
1132   Вызывает rrAssert(abs(quantized_coeff[j]) == 1)
1133   Записывает в coeffs[j] значение (F32) quantized_coeff[j] * band_energy[j]
1137 Цикл — for (j=0; j < 4; ++j)
1138   Объявляет — float x = (F32) quantized_coeff[4+j*2+0];
1139   Объявляет — float y = (F32) quantized_coeff[4+j*2+1];
1140   Объявляет — float scale = band_energy[4+j] / sqrtf(x*x+y*y+1.e-20f);
1141   Записывает в coeffs[4+j*2+0] значение x*scale
1142   Записывает в coeffs[4+j*2+1] значение y*scale
1147 Записывает в cb значение 4*1 + 4*2
1148 Цикл — for (j=8; j < 12; ++j)
1149   Объявляет — float sum=1.e-20f, scale;
1150   Цикл — for (i=0; i < 4; ++i)
1151     Объявляет — float n = (F32) quantized_coeff[cb+i];
1152     Обновляет sum операцией += с n*n
1154   Записывает в scale значение band_energy[j] / sqrtf(sum)
1155   Цикл — for (i=0; i < 4; ++i)
1156     Записывает в coeffs[cb+i] значение (F32) quantized_coeff[cb+i] * scale
1157   Обновляет cb операцией += с 4
1162 Записывает в cb значение 4*1 + 4*2 + 4*4
1163 Цикл — for (j=12; j < num_bands; ++j)
1164   Объявляет — int count = num_coeffs_for_band[j];
1165   Объявляет — F32 sum=1.e-20f,scale;
1166   Цикл — for (i=0; i < count; i += 4)
1167     Цикл — for (int k=0; k < 4; ++k)
1168       Объявляет — F32 n = (F32) quantized_coeff[cb+i+k];
1169       Обновляет sum операцией += с n*n
1172   Записывает в scale значение band_energy[j] / sqrtf(sum)
1173   Цикл — for (i=0; i < count; i += 4)
1174     Цикл — for (int k=0; k < 4; ++k)
1175       Записывает в coeffs[cb+i+k] значение quantized_coeff[cb+i+k] * scale
1178   Обновляет cb операцией += с count
1181 Цикл — for (i=cb; i < RADAUDIO_SHORT_BLOCK_LEN; ++i)
1182   Записывает в coeffs[i] значение 0
```

<a id="sym-1519151"></a>

## dequantize_short_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1186 · function

```
void dequantize_short_block(radaudio_decoder_state * ds,float * coeffs,S8 * quantized_coeff,float * band_energy,int num_bands,int * num_coeffs_for_band)
```

AST · строки 1186–1204

```
1188 Ветка препроцессора — #ifdef DO_BUILD_SSE4
1189   Если (ds->cpu.has_sse4_1)
1190     Вызывает radaudio_sse4_dequantize_short_block_sse4(coeffs, quantized_coeff, band_energy, num_bands, num_coeffs_for_band)
1191     Завершает вызов без значения
1194 Ветка препроцессора — #ifdef DO_BUILD_NEON
1196   Вызывает radaudio_neon_dequantize_short_block(coeffs, quantized_coeff, band_energy, num_bands, num_coeffs_for_band)
1197   Завершает вызов без значения
1201 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
1202   Вызывает scalar_dequantize_short_block(coeffs, quantized_coeff, band_energy, num_bands, num_coeffs_for_band)
```

<a id="sym-1519152"></a>

## save_overlapping_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1212 · function

```
float save_overlapping_samples(radaudio_decoder_state * ds,S16 * buffer,const float * data,int num)
```

AST · строки 1212–1379

```
1216 Вызывает rrAssert(num % 64 == 0)
1218 Обновляет num операцией /= с 2
1220 Ветка препроцессора — #if defined(DO_BUILD_SSE4) || defined(DO_BUILD_AVX2)
1221   Если (ds->cpu.has_sse2)
1222     Ветка препроцессора — #ifdef DO_BUILD_AVX2
1223       Если (ds->cpu.has_avx2)
1224         Возвращает radaudio_avx2_save_samples(buffer, data, num)
1227     Возвращает radaudio_sse2_save_samples(buffer, data, num)
1231 Ветка препроцессора — #ifdef DO_BUILD_NEON
1232   Возвращает radaudio_neon_save_samples(buffer, data, num)
1235 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
1237   Операция — #define FAST_FLOAT_TO_INT // best solution i've found for x64
1239   Ветка препроцессора — #if 0
1244     Объявляет — float largest0 = 1.0f;
1245     Объявляет — float largest1 = 1.0f;
1246     Объявляет — float scale = 32767.0f;
1247     Цикл — for (int i=0; i < num; i += 2)
1248       Объявляет — F32 d0 = data[i+0];
1249       Объявляет — F32 d1 = data[i+1];
1250       Записывает в buffer[i+0] значение (S16) floorf(d0 * scale + 0.5f)
1251       Записывает в buffer[i+1] значение (S16) floorf(d1 * scale + 0.5f)
1252       Объявляет — F32 a0 = fabsf(d0);
1253       Объявляет — F32 a1 = fabsf(d1);
1254       Записывает в largest0 значение RR_MAX(largest0, a0)
1255       Записывает в largest1 значение RR_MAX(largest1, a1)
1257     Объявляет — float largest = RR_MAX(largest0,largest1);
1258     Если (largest > 1.0f)
1259       Записывает в scale значение 32767.0f / largest
1260       Цикл — for (int i=0; i < num; i += 2)
1261         Записывает в buffer[i+0] значение (S16) floorf(data[i+0] * scale + 0.5f)
1262         Записывает в buffer[i+1] значение (S16) floorf(data[i+1] * scale + 0.5f)
1265     Возвращает 1.0f / scale
1267     Ветка препроцессора — #elif defined(FAST_FLOAT_TO_INT)
1271       Операция — typedef union { F32 f; S32 i; } float_conv;
1276       Объявляет — float_conv temp0,temp1,temp2,temp3;
1278       Операция — #define MAGIC(SHIFT) (1.5f * (1 << (23-SHIFT)) + 0.5f/(1 << SHIFT))
1279       Операция — #define ADDEND(SHIFT) (((150-SHIFT) << 23) + (1 << 22))
1280       Операция — #define FAST_SCALED_FLOAT_TO_INT(temp,x,s) (temp.f = (x) + MAGIC(s), temp.i - ADDEND(s))
1282       Объявляет — float largest0 = 1.0f;
1283       Объявляет — float largest1 = 1.0f;
1284       Объявляет — float largest2 = 1.0f;
1285       Объявляет — float largest3 = 1.0f;
1286       Объявляет — float scale = 32767.0f;
1287       Цикл — for (int i=0; i < num; i += 4)
1288         Объявляет — F32 d0 = data[i+0];
1289         Объявляет — F32 d1 = data[i+1];
1290         Объявляет — F32 d2 = data[i+2];
1291         Объявляет — F32 d3 = data[i+3];
1292         Объявляет — F32 a0 = fabsf(d0);
1293         Объявляет — F32 a1 = fabsf(d1);
1294         Объявляет — F32 a2 = fabsf(d2);
1295         Объявляет — F32 a3 = fabsf(d3);
1296         Записывает в buffer[i+0] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp0, d0 * scale, 0)
1297         Записывает в buffer[i+1] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp1, d1 * scale, 0)
1298         Записывает в buffer[i+2] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp2, d2 * scale, 0)
1299         Записывает в buffer[i+3] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp3, d3 * scale, 0)
1300         Записывает в largest0 значение RR_MAX(largest0, a0)
1301         Записывает в largest1 значение RR_MAX(largest1, a1)
1302         Записывает в largest2 значение RR_MAX(largest2, a2)
1303         Записывает в largest3 значение RR_MAX(largest3, a3)
1305       Объявляет — float largest01 = RR_MAX(largest0,largest1);
1306       Объявляет — float largest23 = RR_MAX(largest2,largest3);
1307       Объявляет — float largest = RR_MAX(largest01,largest23);
1308       Если (largest > 1.0f)
1309         Записывает в scale значение 32767.0f / largest
1310         Цикл — for (int i=0; i < num; i += 4)
1311           Записывает в buffer[i+0] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp0, data[i+0] * scale, 0)
1312           Записывает в buffer[i+1] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp0, data[i+1] * scale, 0)
1313           Записывает в buffer[i+2] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp0, data[i+2] * scale, 0)
1314           Записывает в buffer[i+3] значение (S16) FAST_SCALED_FLOAT_TO_INT(temp0, data[i+3] * scale, 0)
1317       Возвращает 1.0f / scale
1319       Ветка препроцессора — #else
1329         Операция — #define TRUNC_SHIFT 15
1331         Объявляет — float largest0 = 1.0f;
1332         Объявляет — float largest1 = 1.0f;
1333         Объявляет — float largest2 = 1.0f;
1334         Объявляет — float largest3 = 1.0f;
1335         Объявляет — float scale = 32767.0f;
1336         Цикл — for (int i=0; i < num; i += 4)
1337           Объявляет — F32 d0 = data[i+0];
1338           Объявляет — F32 d1 = data[i+1];
1339           Объявляет — F32 d2 = data[i+2];
1340           Объявляет — F32 d3 = data[i+3];
1341           Объявляет — F32 a0 = fabsf(d0);
1342           Объявляет — F32 a1 = fabsf(d1);
1343           Объявляет — F32 a2 = fabsf(d2);
1344           Объявляет — F32 a3 = fabsf(d3);
1345           Объявляет — S32 i0 = (S32) (d0 * scale * (1 << TRUNC_SHIFT));
1346           Объявляет — S32 i1 = (S32) (d1 * scale * (1 << TRUNC_SHIFT));
1347           Объявляет — S32 i2 = (S32) (d2 * scale * (1 << TRUNC_SHIFT));
1348           Объявляет — S32 i3 = (S32) (d3 * scale * (1 << TRUNC_SHIFT));
1349           Записывает в buffer[i+0] значение (S16) ((i0 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1350           Записывает в buffer[i+1] значение (S16) ((i1 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1351           Записывает в buffer[i+2] значение (S16) ((i2 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1352           Записывает в buffer[i+3] значение (S16) ((i3 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1353           Записывает в largest0 значение RR_MAX(largest0, a0)
1354           Записывает в largest1 значение RR_MAX(largest1, a1)
1355           Записывает в largest2 значение RR_MAX(largest2, a2)
1356           Записывает в largest3 значение RR_MAX(largest3, a3)
1358         Объявляет — float largest01 = RR_MAX(largest0,largest1);
1359         Объявляет — float largest23 = RR_MAX(largest2,largest3);
1360         Объявляет — float largest = RR_MAX(largest01,largest23);
1361         Если (largest > 1.0f)
1362           Записывает в scale значение 32767.0f / largest
1363           Цикл — for (int i=0; i < num; i += 4)
1364             Объявляет — S32 i0 = (S32) (data[i+0] * scale * (1 << TRUNC_SHIFT));
1365             Объявляет — S32 i1 = (S32) (data[i+1] * scale * (1 << TRUNC_SHIFT));
1366             Объявляет — S32 i2 = (S32) (data[i+2] * scale * (1 << TRUNC_SHIFT));
1367             Объявляет — S32 i3 = (S32) (data[i+3] * scale * (1 << TRUNC_SHIFT));
1368             Записывает в buffer[i+0] значение (S16) ((i0 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1369             Записывает в buffer[i+1] значение (S16) ((i1 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1370             Записывает в buffer[i+2] значение (S16) ((i2 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1371             Записывает в buffer[i+3] значение (S16) ((i3 + (1 << (TRUNC_SHIFT-1))) >> TRUNC_SHIFT)
1374         Возвращает 1.0f / scale
```

<a id="sym-1519153"></a>

## decode_channel_before_imdct

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1403 · function

```
void decode_channel_before_imdct(radaudio_decoder_state * ds,radaudio_block_data * bd,int channel,U32 rand_seed,U16 fine_energy[])
```

AST · строки 1403–1460

```
1409 Объявляет — radaudio_rate_info *info;
1411 Записывает в RAD_ALIGN(F32, band_energy[24+16], 16) значение { 0 }
1412 Записывает в RAD_ALIGN(F32, subband_energy[MAX_SUBBANDS+16], 16) значение { 0 }
1414 Объявляет — int is_short_block = ds->current_block_short;
1415 Записывает в info значение ds->info[is_short_block]
1417 Вызывает PROF_BEGIN(compute_band_energy)
1419 Вызывает compute_band_energy_multiple4(ds, band_energy, info->num_bands, bd->band_exponent, fine_energy, info->band_scale_decode)
1420 Вызывает PROF_END(compute_band_energy)
1423 Если (!is_short_block)
1424   Вызывает PROF_BEGIN(compute_subband_energy)
1426   Объявляет — int j;
1427   Цикл — for (j=0; info->num_subbands_for_band[j] == 1; ++j)
1428     Записывает в subband_energy[j] значение band_energy[j]
1430   Вызывает compute_subband_energy_skip12_excess_read7(ds, subband_energy, band_energy, info->num_bands, info->num_subbands, info->num_subbands_for_band, bd->quantized_subbands)
1432   Цикл — for (j=0; j < info->num_subbands; ++j)
1433     Вызывает rrAssert(!isnan(subband_energy[j]))
1435   Вызывает PROF_END(compute_subband_energy)
1439 Объявляет — U32 randval = (rand_seed + (rand_seed >> 5)) * 0x27d4eb2d;
1440 Записывает в randval значение lcg(randval)
1442 Объявляет — F32 *coeffs = bd->dequantized_coeff_decode;
1444 Если (!is_short_block)
1445   Цикл — for (int j=0; j < info->num_subbands; ++j)
1446     Вызывает rrAssert(info->num_coeffs_for_subband[j] == (j < 8 ? 8 : 16))
1448   Вызывает PROF_BEGIN(unquantize)
1449   Вызывает dequantize_long_block_with_random_8x8_Nx16(ds, coeffs, bd->quantized_coeff_decode, subband_energy, info->num_subbands, info->num_coeffs_for_band, randval)
1450   Вызывает PROF_END(unquantize)
1451 Иначе
1452   Вызывает PROF_BEGIN(randomize)
1453   Вызывает randomize_short_block(bd->quantized_coeff_decode, randval, info->num_bands, info->num_coeffs_for_band)
1454   Вызывает PROF_END(randomize)
1456   Вызывает PROF_BEGIN(unquantize)
1457   Вызывает dequantize_short_block(ds, coeffs, bd->quantized_coeff_decode, band_energy, info->num_bands, info->num_coeffs_for_band)
1458   Вызывает PROF_END(unquantize)
```

<a id="sym-1519154"></a>

## decode_channel_imdct

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1551 · function

```
void decode_channel_imdct(radaudio_decoder_state * ds,F32 rawdata[MAX_COEFFS],radaudio_block_data * bd,int channel)
```

AST · строки 1551–1568

```
1556 Объявляет — radaudio_rate_info *info;
1558 Объявляет — int is_short_block = ds->current_block_short;
1559 Записывает в info значение ds->info[is_short_block]
1561 Объявляет — F32 *coeffs = bd->dequantized_coeff_decode;
1562 Цикл — for (int j=0; j < info->num_coeffs; ++j)
1563   Вызывает rrAssert(!isnan(coeffs[j]))
1565 Вызывает PROF_BEGIN(imdct)
1566 Вызывает radaudio_imdct_fft_only_middle(ds->cpu, rawdata, coeffs, info->num_coeffs)
1567 Вызывает PROF_END(imdct)
```

<a id="sym-1519155"></a>

## decode_channel_after_imdct

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1570 · function

```
int decode_channel_after_imdct(radaudio_decoder_state * ds,F32 data1[MAX_COEFFS],F32 data2[MAX_COEFFS],radaudio_block_data * bd,int channel,F32 * output)
```

AST · строки 1570–1658

```
1577 Объявляет — int result_length;
1578 Объявляет — radaudio_rate_info *info;
1580 Объявляет — int is_short_block = ds->current_block_short;
1581 Записывает в info значение ds->info[is_short_block]
1583 Вызывает PROF_BEGIN(window)
1584 Если (ds->post_seek)
1586   Записывает в result_length значение 0
1587 Иначе
1590   Если (ds->current_block_short == ds->last_block_short)
1591     Объявляет — F32 *window = radaudio_windows[ds->current_block_short];
1592     Объявляет — int len = ds->current_block_short ? RADAUDIO_SHORT_BLOCK_LEN : RADAUDIO_LONG_BLOCK_LEN;
1594     Вызывает compute_windowed_sum_multiple64(ds, output, len, data1, ds->prev_block_right_samples[channel], len, 0, ds->restore_scale[channel], window, ds->block_number, channel, ds->fully_decoded)
1597     Записывает в result_length значение len
1598   Иначе
1599     Объявляет — F32 *window = radaudio_windows[RADAUDIO_SHORT];
1600     Объявляет — const int n = RADAUDIO_SHORT_BLOCK_LEN;
1601     Если (is_short_block)
1618       Объявляет — const int len = RADAUDIO_LONG_BLOCK_LEN/2 - RADAUDIO_SHORT_BLOCK_LEN/2;
1619       Вызывает copy_samples_multiple16_scaled(output, len, ds->prev_block_right_samples[channel], ds->restore_scale[channel])
1620       Вызывает compute_windowed_sum_multiple64(ds, output+len, n, data1, ds->prev_block_right_samples[channel], RADAUDIO_LONG_BLOCK_LEN, len, ds->restore_scale[channel], window, ds->block_number, channel, ds->fully_decoded+len)
1624       Записывает в result_length значение RADAUDIO_LONG_BLOCK_LEN/2 + RADAUDIO_SHORT_BLOCK_LEN/2
1625     Иначе
1643       Объявляет — const int offset = RADAUDIO_LONG_BLOCK_LEN/2 - RADAUDIO_SHORT_BLOCK_LEN/2;
1644       Вызывает compute_windowed_sum_multiple64(ds, output, n, data1, ds->prev_block_right_samples[channel], RADAUDIO_SHORT_BLOCK_LEN, 0, ds->restore_scale[channel], window, ds->block_number, channel, ds->fully_decoded)
1645       Вызывает copy_samples_multiple16(output+n, RADAUDIO_LONG_BLOCK_LEN - (offset+n), data1 + n/2)
1647       Записывает в result_length значение RADAUDIO_SHORT_BLOCK_LEN/2 + RADAUDIO_LONG_BLOCK_LEN/2
1651 Вызывает PROF_END(window)
1653 Вызывает PROF_BEGIN(copy)
1654 Записывает в ds->restore_scale[channel] значение save_overlapping_samples(ds, ds->prev_block_right_samples[channel], data2, info->num_coeffs)
1655 Вызывает PROF_END(copy)
1657 Возвращает result_length
```

<a id="sym-1519156"></a>

## find_next_coarse_run_excess16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1660 · function

```
U8 * find_next_coarse_run_excess16(radaudio_decoder_state * ds,U8 * cur,U8 * end)
```

AST · строки 1660–1710

```
1662 Ветка препроцессора — #ifdef DO_BUILD_SSE4
1663   Если (ds->cpu.has_sse2)
1664     Возвращает radaudio_sse2_find_next_coarse_run_excess16(cur, end)
1668 Ветка препроцессора — #ifdef __RAD64REGS__
1669   Вызывает RR_COMPILER_ASSERT(COARSE_RUNLEN_THRESHOLD < 128)
1670   Вызывает RR_COMPILER_ASSERT(MAX_RUNLEN >= 128)
1672   Объявляет — const U64 splat8 = ~(U64)0 / 255;
1673   Объявляет — const U64 msb_mask = 0x80 * splat8;
1674   Объявляет — const U64 low7_mask = ~msb_mask;
1675   Объявляет — const U64 bias0 = (128 - COARSE_RUNLEN_THRESHOLD) * splat8;
1676   Объявляет — const U64 bias1 = (256 - MAX_RUNLEN) * splat8;
1678   Цикл с условием — while (cur < end)
1679     Объявляет — U64 bytes = RR_GET64_LE(cur);
1680     Обновляет cur операцией += с 8
1692     Объявляет — U64 low7 = bytes & low7_mask;
1693     Объявляет — U64 above_coarse_runlen_thresh = (low7 + bias0) | bytes;
1694     Объявляет — U64 above_max_runlen_thresh = (low7 + bias1) & bytes;
1695     Объявляет — U64 active = above_coarse_runlen_thresh & ~above_max_runlen_thresh & msb_mask;
1696     Если (active)
1699       Возвращает (cur - 8) + rrCtzBytes64(active)
1703   Возвращает cur
1704   Ветка препроцессора — #else
1705     Цикл с условием — while (cur < end && (*cur < COARSE_RUNLEN_THRESHOLD || *cur >= MAX_RUNLEN))
1706       Операция — ++cur
1708     Возвращает cur
```

<a id="sym-1519157"></a>

## decode_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 1712 · function

```
int decode_block(radaudio_decoder_state * ds,F32 * output[2],void * mem,size_t memavail,size_t * memconsumed)
```

AST с фрагментами · строки 1712–2264

```
1714 Объявляет — int len, skip=0;
1715 Объявляет — radaudio_block_data bd[2];
1717 Записывает в *memconsumed значение 0
1718 Объявляет — U8 *memory = mem;
1721 Объявляет — int c;
1723 Объявляет — huff3_decoder dec;
1726 Вызывает PROF_BEGIN(overhead)
1727 Вызывает PROF_END(overhead)
1729 Вызывает PROF_BEGIN(header)
1730 Объявляет — radaudio_block_header_unpacked header;
1732 Объявляет — int offset = radaudio_decode_block_header(memory, &ds->biases, &header, memavail);
1736 Если (offset == COMMON_STREAM_HEADER)
1740   Если (memavail < 8)
1741     Возвращает e(RADAUDIO_INCOMPLETE_DATA)
1744   Если (!radaudio_check_stream_header(memory, memavail))
1745     Возвращает e(RADAUDIO_INVALID_DATA)
1748   Если (memavail < sizeof(radaudio_stream_header))
1749     Возвращает e(RADAUDIO_INCOMPLETE_DATA)
1752   Объявляет — radaudio_stream_header_unpacked fh;
1753   Объявляет — size_t header_size = radaudio_unpack_stream_header(memory, memavail, &fh);
1756   Если (header_size == 0)
1757     Возвращает e(RADAUDIO_INVALID_DATA)
1760   Если (header_size > memavail)
1761     Возвращает e(RADAUDIO_INTERNAL_ERROR)
1764   Записывает в ds->post_seek значение true
1767   Записывает в ds->block_number значение 0
1770   Обновляет memory операцией += с header_size
1771   Обновляет memavail операцией -= с header_size
1772   Записывает в skip значение (int) header_size
1775   Записывает в offset значение radaudio_decode_block_header(memory, &ds->biases, &header, memavail)
1778   Если (offset == COMMON_STREAM_HEADER)
1779     Возвращает e(RADAUDIO_INVALID_DATA)
1782 Если (offset == COMMON_INCOMPLETE_DATA)
1783   Возвращает e(RADAUDIO_INCOMPLETE_DATA)
1784 Иначе
1784   Если (offset < 0)
1785     Возвращает e(RADAUDIO_INVALID_DATA)
1787 Объявляет — U32 block_length_in_bytes = header.block_bytes + offset;
1794 Если (block_length_in_bytes > MAX_ENCODED_BLOCK_BYTES)
1795   Возвращает RADAUDIO_INVALID_DATA
1798 Объявляет — U32 mid_side_band_length = header.mid_side_bands ? (24/MACRO_BAND_SIZE+7)/8 : 0;
1799 Если (offset + mid_side_band_length + header.vbstream0_length > block_length_in_bytes)
1800   Возвращает e(RADAUDIO_INVALID_DATA)
1803 Если (header.final_block)
1804   Если (header.final_samples_discard > RADAUDIO_SHORT_BLOCK_LEN)
1805     Возвращает e(RADAUDIO_INVALID_DATA)
1808 Если (header.num_runlength_array > (U32) 2*(header.this_block_short ? RADAUDIO_SHORT_BLOCK_LEN+1 : RADAUDIO_LONG_BLOCK_LEN+1))
1809   Возвращает e(RADAUDIO_INVALID_DATA)
1811 Если (block_length_in_bytes > memavail)
1812   Возвращает e(RADAUDIO_INCOMPLETE_DATA)
1814 Если (header.final_block)
1815   Записывает в ds->at_eof значение true
1817 Объявляет — rrbool is_short_block = header.this_block_short;
1818 Записывает в ds->current_block_short значение (U8) is_short_block
1819 Записывает в ds->next_block_short значение header.next_block_short
1821 Объявляет — radaudio_rate_info *bi = ds->info[is_short_block];
1822 Объявляет — int num_channels = header.num_channels_encoded;
1824 Объявляет — int nz_mode = header.nonzero_bitarray_mode;
1826 Объявляет — U8 *mid_side_bands = memory + offset;
1827 Объявляет — U8 *post_header = mid_side_bands + mid_side_band_length;
1829 Объявляет — U8 *vbstream2 = post_header + header.vbstream0_length;
1830 Объявляет — U8 *packet_end = memory + block_length_in_bytes;
1832 Объявляет — int error=0;
1838 Вызывает decode_vbstream_init(&dec.stream[0], post_header, packet_end, &error)
1839 Вызывает decode_vbstream_init(&dec.stream[1], packet_end , post_header, &error)
1840 Вызывает decode_vbstream_init(&dec.stream[2], vbstream2 , packet_end, &error)
1842 Объявляет — U32 midside_bands=0;
1843 Если (header.mid_side_encoded)
1844   Записывает в midside_bands значение 0xffffffff
1845 Иначе
1845   Если (header.mid_side_bands)
1846     Вызывает RR_COMPILER_ASSERT(MACRO_BAND_SIZE == 3)
1847     Объявляет — U8 midside_band_triples = *mid_side_bands;
1848     Объявляет — int k=0;
1849     Цикл — for (int j=0; j < bi->num_bands; j += 3, ++k)
1850       Если (midside_band_triples & (1 << k))
1851         Обновляет midside_bands операцией |= с (7 << j)
1855 Объявляет — U8 band_exponents[32*2];
1856 Объявляет — int cur_band_exponents=0;
1858 Вызывает PROF_END(header)
1865 Вызывает PROF_BEGIN(huffman)
1866 Если (header.predict_stereo_exponent && num_channels == 2)
1867   Вызывает decode_huff_array(&dec, &rada_band_exponent_correct_huff , band_exponents , bi->num_bands, &error)
1868   Вызывает decode_huff_array(&dec, &rada_band_exponent_stereo_correct_huff, band_exponents+32, bi->num_bands, &error)
1869 Иначе
1870   Вызывает decode_huff_array(&dec, &rada_band_exponent_correct_huff, band_exponents, bi->num_bands * num_channels, &error)
1872 Вызывает PROF_END(huffman)
1874 Если (error)
1875   Возвращает e(RADAUDIO_INVALID_DATA)
1878 Вызывает PROF_BEGIN(unpack)
1879 Цикл — for (c=0; c < (header.predict_stereo_exponent ? 1 : num_channels); ++c)
1880   Объявляет — int lastv = PREDICT_FIRST_BAND_EXP;
1881   Цикл — for (int j=0; j < bi->num_bands; ++j)
1882     Объявляет — int v = (S8) band_exponents[cur_band_exponents++];
1883     Обновляет v операцией += с lastv
1884     Записывает в lastv значение v
1885     Записывает в bd[c].band_exponent[j] значение v
1890 Если (header.predict_stereo_exponent && num_channels == 2)
1891   Цикл — for (int j=0; j < bi->num_bands; ++j)
1892     Записывает в bd[1].band_exponent[j] значение bd[0].band_exponent[j] + (S8) band_exponents[32+j]
1894 Вызывает PROF_END(unpack)
1896 Вызывает RAD_ALIGN(U16, m_mantissa[MAX_BANDS*2+16], 16)
1898 Вызывает PROF_BEGIN(compute_mantissa_len)
1899 Цикл — for (c=0; c < num_channels; ++c)
1901   Вызывает compute_mantissa_bitcount( ds->samprate_mode, is_short_block, ds->mantissa_param, bd[c].band_exponent, bd[c].band_mantissa_bitcount)
1908 Вызывает PROF_END(compute_mantissa_len)
1910 Если (error)
1911   Возвращает e(RADAUDIO_INVALID_DATA)
1913 Вызывает PROF_BEGIN(varbits)
1915 Объявляет — int slot=0;
1917 Цикл — for (c = 0; c < num_channels; ++c)
1918   Цикл — for (int j=0; j < bi->num_bands; ++j)
1919     Объявляет — U8 size = bd[c].band_mantissa_bitcount[j];
1920     Объявляет — U16 mantissa = (U16) decode_vbstream_bits(&dec.stream[2], size, &error);
1921     Записывает в m_mantissa[slot] значение mantissa << (MAX_FINE_ENERGY_BITS - size)
1922     Операция — ++slot
1926 Вызывает PROF_END(varbits)
1928 Если (error)
1929   Возвращает e(RADAUDIO_INVALID_DATA)
1935 Операция — #define runlen_value_sentinel_size 2 // room to write two END_OF_ZERORUN markers to preven overread if input doesn't have them
1936 Операция — #define runlen_read_sentinel_size 16 // room to write dummy values for SIMD to run on multiple-of-16-bytes
1937 Операция — #define nonzero_coefficients_padding 32 // room to write dummy values for SIMD overwrite/overread, both of which are at most 16
1938 Операция — #define coeff_pair_padding 16 // room to write dummy data when unpacking
1940 Операция — #define runlen_pad (runlen_value_sentinel_size + runlen_read_sentinel_size)
1942 Операция — #define max_runlength_data 1025 // 1024 empty runs per channel, plus two end-of-run markers
1944 Вызывает RAD_ALIGN(U8, subband_value [2* MAX_SUBBANDS ], 16)
1945 Вызывает RAD_ALIGN(U8, subband_correction [2* MAX_BANDS ], 16)
1946 Вызывает RAD_ALIGN(U8, subband_stereo_correct[ MAX_SUBBANDS ], 16)
1948 Вызывает RAD_ALIGN(S8, nonzero_coefficients [2* 1024+nonzero_coefficients_padding ], 16)
1950 Вызывает RAD_ALIGN(U8, runlength_data [2* max_runlength_data + runlen_pad ], 16)
1951 Вызывает RAD_ALIGN(U8, nonzero_flagbits [2* (1024/8) + 16 ], 16)
1953 Объявляет — int num_subband_values0=0;
1954 Объявляет — int num_subband_corrections=0, num_subband_stereo_correct=0;
1955 Объявляет — int num_runlength_data=header.num_runlength_array;
1956 Объявляет — int num_coeff_pairs;
1958 Цикл — for (int j=0; j < bi->num_bands; ++j)
1959   Объявляет — int numsub = bi->num_subbands_for_band[j];
1960   Если (numsub > 1)
1961     Цикл — for (c=0; c < num_channels; ++c)
1962       Если (bd[c].band_exponent[j] == BAND_EXPONENT_NONE && SUBBANDS_SKIP_EMPTY_BANDS)
1963         Переходит к следующей итерации — continue;
1964       Объявляет — int n = numsub;
1965       Если (c == 1 && header.predict_stereo_subband)
1966         Обновляет num_subband_stereo_correct операцией += с n
1967       Иначе
1968         Если (!header.disable_final_subband_predict)
1969           Операция — --n
1970           Операция — ++num_subband_corrections
1972         Обновляет num_subband_values0 операцией += с n
1979 Вызывает PROF_BEGIN(huffman)
1980 Если (!is_short_block)
1981   Вызывает decode_huff_array(&dec, &rada_subband_value_huff , subband_value , num_subband_values0 , &error)
1982   Если (!header.disable_final_subband_predict)
1983     Вызывает decode_huff_array(&dec, &rada_subband_value_last_in_band_correct_huff, subband_correction, num_subband_corrections, &error)
1984   Если (header.predict_stereo_subband)
1985     Вызывает decode_huff_array(&dec, &rada_subband_value_stereo_correct_huff, subband_stereo_correct, num_subband_stereo_correct, &error)
1987 Вызывает PROF_END(huffman)
1989 Если (error)
1990   Возвращает e(RADAUDIO_INVALID_DATA)
1992 Если (num_runlength_data > 1025*2)
1993   Возвращает e(RADAUDIO_INVALID_DATA)
1995 Если (!is_short_block && nz_mode != 3)
1996   Объявляет — U8 huffbits[2048];
1997   Объявляет — radaudio_nonzero_blockmode_descriptor *bdesc = &ds->nz_desc[nz_mode];
1999   Вызывает PROF_BEGIN(huffman)
2001   Объявляет — int p=0;
2002   Цикл — for (int i=0; i < NUM_NZ_HUFF; ++i)
2003     Объявляет — int q = bdesc->num_chunks_per_huff[i];
2004     Если (q)
2005       Вызывает decode_huff_array(&dec, rada_nonzero_bitflags_huff[i], huffbits+p, q*8*num_channels, &error)
2006       Обновляет p операцией += с q*8*num_channels
2010   Вызывает PROF_END(huffman)
2012   Вызывает PROF_BEGIN(huffman)
2013   Объявляет — int j=0, s=num_channels-1;
2014   Цикл — for (c=0; c < num_channels; ++c, ++s)
2015     Цикл — for (int i=0; i < bdesc->num_8byte_chunks; ++i, ++j)
2016       Объявляет — U8 p = bdesc->source_pos[s][i];
2017       Операция — U64 xor = (U64)0 - bdesc->invert_chunk[i]
2018       Вызывает RR_PUT64_NATIVE(&nonzero_flagbits[j*8], xor ^ RR_GET64_NATIVE(huffbits+p*8))
2021   Вызывает PROF_END(huffman)
2024 Если (error)
2025   Возвращает e(RADAUDIO_INVALID_DATA)
2027 Вызывает PROF_BEGIN(huffman)
2028 Вызывает decode_huff_array(&dec, &rada_zero_runlength_huff, runlength_data, num_runlength_data, &error)
2031 Записывает в runlength_data[num_runlength_data+0] значение END_OF_ZERORUN
2034 Записывает в runlength_data[num_runlength_data+1] значение END_OF_ZERORUN
2035 Вызывает PROF_END(huffman)
2037 Если (error)
2038   Возвращает e(RADAUDIO_INVALID_DATA)
2040 Вызывает PROF_BEGIN(count_coefficients_huff)
2042 Объявляет — int num_nonzero_coefficients = count_bytes_below_value_sentinel16(ds, runlength_data, num_runlength_data, MAX_RUNLEN);
2044 Если (!is_short_block)
2045   Объявляет — int num_flagbit_bytes = ds->nz_desc[nz_mode].num_8byte_chunks * 8;
2046   Если (num_flagbit_bytes != 0)
2047     Обновляет num_nonzero_coefficients операцией += с count_set_bits_multiple8_sentinel8(ds, nonzero_flagbits, num_flagbit_bytes*num_channels)
2049 Вызывает PROF_END(count_coefficients_huff)
2053 Если (num_nonzero_coefficients > num_channels*1024)
2054   Возвращает e(RADAUDIO_INVALID_DATA)
2056 Объявляет — int nz_selector = is_short_block ? 4 : nz_mode;
2061 Вызывает RAD_ALIGN(U8, coefficient_pairs[2* 1024/2 * 2 + coeff_pair_padding], 16)
2063 Вызывает PROF_BEGIN(huffman)
2064 Записывает в num_coeff_pairs значение (num_nonzero_coefficients+1)/2
2065 Объявляет — int tp = ds->nz_correlated_huffman_selectors[HS_COEFF_PAIR][nz_selector];
2066 Вызывает decode_huff_array(&dec, rada_nonzero_coefficient_pair_huff[tp], coefficient_pairs, num_coeff_pairs, &error)
2067 Вызывает PROF_END(huffman)
2070 Вызывает PROF_BEGIN(unpack)
2071 Вызывает unpack_nibbles_input_excess16_output_excess16_multiple32_default1(ds, nonzero_coefficients, coefficient_pairs, num_coeff_pairs)
2072 Вызывает PROF_END(unpack)
2079 Вызывает PROF_BEGIN(update_runlength)
2081 Объявляет — U8 *cur = runlength_data;
2082 Объявляет — U8 *end = runlength_data + num_runlength_data;
2083 Цикл с условием — while (cur < end)
2084   Записывает в cur значение find_next_coarse_run_excess16(ds, cur, end)
2085   Если (cur >= end)
2086     Выходит из ближайшего цикла или switch — break;
2088   Вызывает rrAssert(*cur >= COARSE_RUNLEN_THRESHOLD && *cur < MAX_RUNLEN)
2091   Объявляет — U8 extra = (U8) decode_vbstream_bits(&dec.stream[2], 2, &error);
2092   Обновляет *cur операцией += с extra
2093   Операция — ++cur
2096 Вызывает PROF_END(update_runlength)
2102 Вызывает RAD_ALIGN(S8, big_coefficients[2* 1024 + 16], 16)
2105 Объявляет — int num_big_coefficients = count_bytes_below_value_sentinel16(ds, (U8*) nonzero_coefficients, num_nonzero_coefficients, 1);
2107 Вызывает PROF_BEGIN(huffman)
2108 Объявляет — int tb = ds->nz_correlated_huffman_selectors[HS_COEFF_BIG][nz_selector];
2109 Вызывает decode_huff_array(&dec, rada_nonzero_coefficient_big_huff[tb], (U8*) big_coefficients, num_big_coefficients, &error)
2110 Вызывает PROF_END(huffman)
2112 Вызывает PROF_BEGIN(unbias)
2121 Если (!expand_nonzero_coefficients(ds, nonzero_coefficients, num_nonzero_coefficients, big_coefficients, (big_coefficients+num_nonzero_coefficients), (big_coefficients+sizeof(big_coefficients))))
2123   Возвращает e(RADAUDIO_INVALID_DATA)
2124 Вызывает PROF_END(unbias)
2127 Если (error)
2128   Возвращает e(RADAUDIO_INVALID_DATA)
2130 Объявляет — int cur_subband_values0=0;
2131 Объявляет — int cur_subband_corrections=0;
2132 Объявляет — int cur_subband_stereo_correct=0;
2133 Объявляет — int cur_nonzero_coefficients=0;
2134 Объявляет — int cur_runlength_data=0;
2136 Вызывает PROF_BEGIN(compute_subbands)
2137 Цикл — for (c=0; c < num_channels; ++c)
2138   Вызывает memset(bd[c].quantized_subbands, 0, bi->num_subbands * 2)
2140 Если (!is_short_block)
2142   Цикл — for (c=0; c < num_channels; ++c)
2143     Цикл — for (int j=0; j < bi->num_bands; ++j)
2144       Если (bi->num_subbands_for_band[j] == 1)
2145         Переходит к следующей итерации — continue;
2147       Объявляет — int start = bi->first_subband_for_band[j];
2148       Объявляет — int num_coded_subbands = bi->num_subbands_for_band[j];
2150       Если (bd[c].band_exponent[j] == BAND_EXPONENT_NONE && SUBBANDS_SKIP_EMPTY_BANDS)
2151         Цикл — for (int i=0; i < num_coded_subbands; ++i)
2152           Записывает в bd[c].quantized_subbands[start+i] значение (U16) (ds->subband_predicted_sum[j] / num_coded_subbands)
2153       Иначе
2153         Если (header.predict_stereo_subband && c == 1)
2154           Цикл — for (int i=0; i < num_coded_subbands; ++i)
2155             Объявляет — int predict = bd[0].quantized_subbands[start+i];
2156             Объявляет — int correct = (S8) subband_stereo_correct[cur_subband_stereo_correct++];
2157             Записывает в bd[c].quantized_subbands[start+i] значение (U16) (predict + correct)
2159         Иначе
2160           Объявляет — int predicted_sum = ds->subband_predicted_sum[j];
2161           Объявляет — int bias = ds->subband_bias[j];
2162           Объявляет — int partial_sum = 0;
2164           Если (!header.disable_final_subband_predict)
2165             Операция — --num_coded_subbands
2167           Цикл — for (int i=0; i < num_coded_subbands; ++i)
2168             Объявляет — int v = subband_value[cur_subband_values0++];
2169             Обновляет v операцией -= с bias
2170             Записывает в v значение (v & 63)
2171             Записывает в bd[c].quantized_subbands[start+i] значение (U16) v
2172             Обновляет partial_sum операцией += с v
2175           Если (!header.disable_final_subband_predict)
2176             Объявляет — int actual_sum = predicted_sum + (S8) subband_correction[cur_subband_corrections++];
2177             Объявляет — int v = actual_sum - partial_sum;
2179             Если (v < 0)
2180               Возвращает e(RADAUDIO_INVALID_DATA)
2182             Записывает в bd[c].quantized_subbands[start+num_coded_subbands] значение (U16) v
2188 Вызывает PROF_END(compute_subbands)
2190 Если (error)
2191   Возвращает e(RADAUDIO_INVALID_DATA)
2193 Цикл — for (c=0; c < num_channels; ++c)
2194   Объявляет — int num_nonzero_bitarray_bytes = ds->nz_desc[nz_mode].num_8byte_chunks * 8;
2195   Объявляет — rrbool result = distribute_nonzero_coefficients(ds, bd[c].quantized_coeff_decode, bi->num_quantized_coeffs, runlength_data, &cur_runlength_data, nonzero_coefficients, &cur_nonzero_coefficients, nonzero_flagbits + c*num_nonzero_bitarray_bytes, is_short_block ? 0 : num_nonzero_bitarray_bytes*8, c);
2199   Если (!result)
2200     Возвращает e(RADAUDIO_INVALID_DATA)
2204 Если (cur_runlength_data > num_runlength_data+1)
2205   Возвращает e(RADAUDIO_INVALID_DATA)
2207 Вызывает FFT_ALIGN(F32, rawdata[MAX_COEFFS])
2208 Объявляет — F32 *data1 = rawdata, *data2 = rawdata + (bi->num_coeffs >> 1);
2210 Если (ds->num_channels==1)
2212   Операция — (void) decode_channel_before_imdct(ds, &bd[0], 0, ds->block_number, m_mantissa)
2213   Операция — (void) decode_channel_imdct (ds, rawdata , &bd[0], 0)
2214   Записывает в len значение decode_channel_after_imdct (ds, data1, data2, &bd[0], 0, output[0])
2215 Иначе
2215   Если (ds->num_channels==2 && num_channels==1)
2217     Операция — (void) decode_channel_before_imdct(ds, &bd[0], 0, ds->block_number, m_mantissa)
2218     Операция — (void) decode_channel_imdct (ds, rawdata , &bd[0], 0)
2219     Операция — (void) decode_channel_after_imdct (ds, data1, data2, &bd[0], 0, output[0])
2220     Записывает в len значение decode_channel_after_imdct (ds, data1, data2, &bd[0], 1, output[1])
2221   Иначе
2223     Операция — (void) decode_channel_before_imdct(ds, &bd[0], 0, ds->block_number , m_mantissa)
2224     Операция — (void) decode_channel_before_imdct(ds, &bd[1], 1, ds->block_number^0x55555555, m_mantissa+ds->info[is_short_block]->num_bands)
2227     Цикл — for (int j=0; j < bi->num_bands; ++j)
2228       Если (midside_bands & (1 << j))
2229         Объявляет — F32 *coeffs1 = bd[0].dequantized_coeff_decode;
2230         Объявляет — F32 *coeffs2 = bd[1].dequantized_coeff_decode;
2231         Объявляет — int start = bi->first_coeff_for_band[j];
2232         Объявляет — int end = start + bi->num_coeffs_for_band[j];
2233         Цикл — for (int i=start; i < end; ++i)
2234           Объявляет — float x = coeffs1[i];
2235           Объявляет — float y = coeffs2[i]*0.5f;
2236           Записывает в coeffs1[i] значение x+y
2237           Записывает в coeffs2[i] значение x-y
2241     Операция — (void) decode_channel_imdct (ds, rawdata , &bd[0], 0)
2242     Операция — (void) decode_channel_after_imdct (ds, data1, data2, &bd[0], 0, output[0])
2243     Операция — (void) decode_channel_imdct (ds, rawdata , &bd[1], 1)
2244     Записывает в len значение decode_channel_after_imdct (ds, data1, data2, &bd[1], 1, output[1])
2247 Если (error)
2248   Возвращает e(RADAUDIO_INVALID_DATA)
2250 Записывает в *memconsumed значение block_length_in_bytes + skip
2252 Операция — ++ds->block_number
2253 Записывает в ds->last_block_short значение ds->current_block_short
2255 Если (header.final_block)
2256   Если (header.final_samples_discard > (U32) len)
2257     Возвращает e(RADAUDIO_INVALID_DATA)
2258   Иначе
2259     Объявляет — int total = len - header.final_samples_discard;
2260     Возвращает total
2262 Иначе
2263   Возвращает len
```

<a id="sym-1519158"></a>

## RadAudioDecoderMemoryRequired

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2266 · function

```
size_t RadAudioDecoderMemoryRequired(U8 * raw_header,size_t raw_header_size)
```

AST · строки 2266–2284

```
2268 Объявляет — size_t size = sizeof(radaudio_decoder_state);
2269 Обновляет size операцией += с decoder_align-1
2271 Объявляет — int num_channels;
2272 Если (raw_header == NULL)
2273   Записывает в num_channels значение 2
2274 Иначе
2275   Объявляет — radaudio_stream_header_unpacked header;
2276   Если (radaudio_unpack_stream_header(raw_header, raw_header_size, &header) == 0)
2277     Возвращает 0
2278   Записывает в num_channels значение header.num_channels
2282 Обновляет size операцией += с RADAUDIO_LONG_BLOCK_LEN/2 * sizeof(S16) * num_channels
2283 Возвращает size
```

<a id="sym-1519159"></a>

## radaudio_decompressor_memalloc

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2286 · function

```
radaudio_decoder_state * radaudio_decompressor_memalloc(radaudio_stream_header_unpacked * header,void * vmem,size_t memsize)
```

AST · строки 2286–2317

```
2288 Объявляет — int i;
2289 Объявляет — union { UINTa addr; U8 * ptr; } convert;
2294 Если (memsize < sizeof(radaudio_decoder_state))
2295   Возвращает 0
2297 Объявляет — U8 *mem = vmem;
2298 Объявляет — radaudio_decoder_state *ds;
2299 Записывает в ds значение (void*) mem
2299 Обновляет mem операцией += с sizeof(*ds)
2300 Вызывает memset(ds, 0, sizeof(*ds))
2303 Записывает в convert.ptr значение mem
2304 Записывает в convert.addr значение (convert.addr + decoder_align-1) & ~(decoder_align-1)
2305 Записывает в mem значение convert.ptr
2306 Цикл — for (i=0; i < header->num_channels; ++i)
2307   Записывает в ds->prev_block_right_samples[i] значение (void *) mem
2308   Обновляет mem операцией += с RADAUDIO_LONG_BLOCK_LEN/2 * sizeof(S16)
2311 Объявляет — size_t memneeded = mem - (U8*)vmem;
2312 Если (memneeded > memsize)
2313   Возвращает 0
2315 Записывает в ds->last_block_short значение 1
2316 Возвращает ds
```

<a id="sym-1519160"></a>

## RadAudioDecoderOpen

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2319 · function

```
RadAudioDecoder * RadAudioDecoderOpen(U8 * raw_header,size_t raw_header_size,void * vmem,size_t memsize,size_t * header_read)
```

AST · строки 2319–2377

```
2321 Объявляет — radaudio_decoder_state *ds;
2322 Объявляет — radaudio_stream_header_unpacked header;
2323 Если (raw_header_size < sizeof(radaudio_stream_header))
2324   Возвращает NULL
2325 Объявляет — size_t header_size = radaudio_unpack_stream_header(raw_header, raw_header_size, &header);
2326 Если (header_size == 0)
2327   Возвращает NULL
2331 Цикл — for (int i=0; i < NUM_NZ_MODE; ++i)
2332   Если (header.nzmode_num64[i] > MAX_NZ_BLOCKS)
2333     Возвращает 0
2335 Записывает в ds значение radaudio_decompressor_memalloc(&header, vmem, memsize)
2336 Если (ds == NULL)
2337   Возвращает 0
2339 Записывает в ds->version значение header.version
2340 Записывает в ds->num_channels значение header.num_channels
2341 Записывает в ds->skip_bytes значение 0
2342 Записывает в ds->cpu значение cpu_detect()
2343 Записывает в ds->post_seek значение true
2345 Записывает в ds->sample_rate значение header.sample_rate
2346 Записывает в ds->samprate_mode значение header.sample_rate_mode
2347 Вызывает memcpy(ds->subband_bias, header.subband_bias, sizeof(ds->subband_bias))
2349 Записывает в ds->info[0] значение &radaudio_rateinfo[0][ds->samprate_mode]
2350 Записывает в ds->info[1] значение &radaudio_rateinfo[1][ds->samprate_mode]
2352 Вызывает memcpy(ds->subband_predicted_sum, header.subband_predicted_sum, 24)
2353 Вызывает memcpy(ds->mantissa_param , header.mantissa_param, sizeof(header.mantissa_param))
2354 Вызывает compute_bias_set(&ds->biases, header.bytes_bias)
2356 Цикл — for (int i=0; i < NUM_NZ_MODE; ++i)
2357   Записывает в ds->nz_desc[i].num_8byte_chunks значение header.nzmode_num64[i]
2358   Если (ds->nz_desc[i].num_8byte_chunks > MAX_NZ_BLOCKS)
2359     Возвращает 0
2360   Цикл — for (int j=0; j < MAX_NZ_BLOCKS; ++j)
2361     Записывает в ds->nz_desc[i].huffman_table_for_chunk[j] значение (header.nzmode_huff[i][j] & ~NZ_MODE_INVERT)
2362     Записывает в ds->nz_desc[i].invert_chunk[j] значение (header.nzmode_huff[i][j] & NZ_MODE_INVERT) != 0
2363     Если (ds->nz_desc[i].huffman_table_for_chunk[j] >= NUM_NZ_HUFF)
2364       Возвращает 0
2367 Цикл — for (int j=0; j < NUM_NZ_SELECTOR; ++j)
2368   Цикл — for (int i=0; i < NUM_SELECTOR_MODES; ++i)
2369     Записывает в ds->nz_correlated_huffman_selectors[j][i] значение header.nzmode_selectors[j][i]
2371 Вызывает radaudio_init_nz_desc(ds->nz_desc)
2373 Если (header_read)
2374   Записывает в *header_read значение header_size
2376 Возвращает ds
```

<a id="sym-1519161"></a>

## RadAudioDecoderForceIntelCPU

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2380 · function

```
void RadAudioDecoderForceIntelCPU(RadAudioDecoder * hradaud,rrbool has_sse2,rrbool has_ssse3,rrbool has_sse4_1,rrbool has_popcnt,rrbool has_avx2)
```

AST · строки 2380–2391

```
2382 Объявляет — radaudio_decoder_state *ds = (radaudio_decoder_state *) hradaud;
2383 Вызывает RR_UNUSED_VARIABLE(ds)
2384 Ветка препроцессора — #ifdef __RADX86__
2385   Записывает в ds->cpu.has_sse2 значение (U8) has_sse2
2386   Записывает в ds->cpu.has_ssse3 значение (U8) has_ssse3
2387   Записывает в ds->cpu.has_sse4_1 значение (U8) has_sse4_1
2388   Записывает в ds->cpu.has_popcnt значение (U8) has_popcnt
2389   Записывает в ds->cpu.has_avx2 значение (U8) has_avx2
```

<a id="sym-1519162"></a>

## decode_version

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2394 · function

```
void decode_version(RadAudioInfo * info,U32 version)
```

AST · строки 2394–2399

```
2396 Записывает в info->major_version значение (U8 ) ((version & 0xff000000) >> 24)
2397 Записывает в info->minor_version значение (U8 ) ((version & 0x00ff0000) >> 16)
2398 Записывает в info->sequential_version значение (U16) ((version & 0x0000ffff) >> 0)
```

<a id="sym-1519163"></a>

## RadAudioDecoderGetInfo

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2401 · function

```
void RadAudioDecoderGetInfo(const RadAudioDecoder * hradaud,RadAudioInfo * out_info)
```

AST · строки 2401–2407

```
2403 Объявляет — radaudio_decoder_state *ds = (radaudio_decoder_state *) hradaud;
2404 Записывает в out_info->sample_rate значение ds->sample_rate
2405 Записывает в out_info->num_channels значение ds->num_channels
2406 Вызывает decode_version(out_info, ds->version)
```

<a id="sym-1519164"></a>

## RadAudioDecoderGetInfoHeader

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2409 · function

```
size_t RadAudioDecoderGetInfoHeader(U8 * raw_header,size_t raw_header_size,RadAudioInfo * out_info)
```

AST · строки 2409–2419

```
2411 Объявляет — radaudio_stream_header_unpacked header;
2412 Объявляет — size_t header_size = radaudio_unpack_stream_header(raw_header, raw_header_size, &header);
2413 Если (header_size == 0)
2414   Возвращает 0
2415 Записывает в out_info->sample_rate значение header.sample_rate
2416 Записывает в out_info->num_channels значение header.num_channels
2417 Вызывает decode_version(out_info, header.version)
2418 Возвращает header_size
```

<a id="sym-1519165"></a>

## RadAudioDecoderDidSeek

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2421 · function

```
RADDEFFUNC void RadAudioDecoderDidSeek(RadAudioDecoder * radaudio_decomp)
```

AST · строки 2421–2426

```
2423 Объявляет — radaudio_decoder_state *ds = (radaudio_decoder_state *) radaudio_decomp;
2424 Записывает в ds->post_seek значение true
2425 Записывает в ds->at_eof значение false
```

<a id="sym-1519166"></a>

## RadAudioDecoderGetChunkLength

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2428 · function

```
int RadAudioDecoderGetChunkLength(RadAudioDecoder * radaudio_decomp,const U8 * data,size_t data_avail)
```

AST · строки 2428–2465

```
2430 Объявляет — radaudio_decoder_state *ds = (radaudio_decoder_state *) radaudio_decomp;
2431 Если (ds->at_eof)
2432   Возвращает RADAUDIO_AT_EOF
2434 Если (data_avail < 4)
2435   Возвращает RADAUDIO_INCOMPLETE_DATA
2437 Объявляет — radaudio_block_header_unpacked header;
2438 Объявляет — int offset = radaudio_decode_block_header(data, &ds->biases, &header, data_avail);
2440 Если (offset == COMMON_STREAM_HEADER)
2441   Возвращает RADAUDIO_START_OF_STREAM
2442 Если (offset == COMMON_INCOMPLETE_DATA)
2443   Возвращает RADAUDIO_INCOMPLETE_DATA
2444 Если (offset == COMMON_INVALID_DATA)
2445   Возвращает RADAUDIO_INVALID_DATA
2447 Объявляет — U32 block_length_in_bytes = header.block_bytes + offset;
2451 Если (block_length_in_bytes > MAX_ENCODED_BLOCK_BYTES)
2452   Возвращает RADAUDIO_INVALID_DATA
2454 Если (offset + header.vbstream0_length > block_length_in_bytes)
2455   Возвращает RADAUDIO_INVALID_DATA
2457 Если (header.final_block)
2458   Если (header.final_samples_discard > RADAUDIO_SHORT_BLOCK_LEN)
2459     Возвращает RADAUDIO_INVALID_DATA
2461 Если (header.num_runlength_array > (U32) 2*(header.this_block_short ? RADAUDIO_SHORT_BLOCK_LEN+1 : RADAUDIO_LONG_BLOCK_LEN+1))
2462   Возвращает RADAUDIO_INVALID_DATA
2464 Возвращает header.block_bytes + offset
```

<a id="sym-1519167"></a>

## RadAudioDecoderDecodeChunk

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2476 · function

```
int RadAudioDecoderDecodeChunk(RadAudioDecoder * radaudio_decomp,const U8 * mem,size_t memavail,size_t * memconsumed,F32 * output_samples[2],size_t max_samples_per_channel)
```

AST · строки 2476–2513

```
2485 Записывает в *memconsumed значение 0
2487 Объявляет — radaudio_decoder_state *ds = (radaudio_decoder_state *) radaudio_decomp;
2488 Если (ds->at_eof)
2489   Возвращает RADAUDIO_AT_EOF
2491 Если (memavail < 7)
2492   Возвращает RADAUDIO_INCOMPLETE_DATA
2494 Объявляет — size_t used;
2496 Если (!ds)
2497   Возвращает -2
2499 Вызывает PROF_BEGIN(decoder_all)
2501 Объявляет — size_t skip = ds->skip_bytes;
2502 Объявляет — int len = decode_block(ds, output_samples, (U8*)mem+skip, memavail-skip, &used);
2503 Записывает в ds->post_seek значение false
2505 Если (len >= 0)
2506   Записывает в *memconsumed значение used + skip
2507   Записывает в ds->skip_bytes значение 0
2508   Обновляет ds->fully_decoded операцией += с len
2511 Вызывает PROF_END(decoder_all)
2512 Возвращает len
```

<a id="sym-1519168"></a>

## RadAudioDecoderGetProfileData

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2517 · function

```
int RadAudioDecoderGetProfileData(RadAudioDecoder * hradaud,radaudio_profile_value * aprofile,int num_profile)
```

AST с фрагментами · строки 2517–2547

```
2519 Вызывает RR_UNUSED_VARIABLE(hradaud)
2520 Объявляет — int n = RR_MIN(num_profile, PROF_total_count - 1);
2521 Объявляет — static const char *names[] = { #define PROF(x) #x, PROFILE_ZONES() #undef PROF };
2527 Если (aprofile)
2528   Объявляет — double overhead_time = 0.0;
2530   Если (profile_counts[PROF_overhead])
2531     Записывает в overhead_time значение rrTicksToSeconds(profile_times[PROF_overhead]) / profile_counts[PROF_overhead]
2533   Цикл — for (int i=0; i < n; ++i)
2534     Записывает в aprofile[i].name значение names[i]
2536     Записывает в aprofile[i].time значение rrTicksToSeconds(profile_times[i]) - overhead_time * profile_counts[i]
2538 Иначе
2539   Записывает в profile значение num_profile
2542 Цикл — for (int i=0; i < PROF_total_count; ++i)
2543   Записывает в profile_times[i] значение 0
2544   Записывает в profile_counts[i] значение 0
2546 Возвращает n
```

<a id="sym-1519169"></a>

## RadAudioDecoderGetProfileData

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.c, строка 2549 · function

```
int RadAudioDecoderGetProfileData(RadAudioDecoder * hradaud,radaudio_profile_value * profile,int num_profile)
```

AST · строки 2549–2553

```
2551 Вызывает RR_UNUSED_VARIABLE(hradaud)
2551 Вызывает RR_UNUSED_VARIABLE(profile)
2551 Вызывает RR_UNUSED_VARIABLE(num_profile)
2552 Возвращает 0
```

<a id="sym-1519170"></a>

## RadAudioDecoderMemoryRequired

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 70 · prototype

```
RADDEFSTART RADDEFFUNC size_t RadAudioDecoderMemoryRequired(U8 * stream_header,size_t stream_header_bytes_valid)
```

Комментарий исходника

```
RadAudioDecoderMemoryRequired()

returns the amount of memory that needs to be passed to Open().
stereo requires more than mono. Returns 0 if the header is invalid.

Pass in NULL to get the maximum size required for any stream.
```

<a id="sym-1519171"></a>

## RadAudioDecoderOpen

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 85 · prototype

```
RADDEFFUNC RadAudioDecoder * RadAudioDecoderOpen(U8 * stream_header,size_t stream_header_bytes_valid,void * mem,size_t memsize,size_t * out_header_size)
```

Комментарий исходника

```
RadAudioDecoderOpen()

returns a pointer to a decoder structure that is allocated in 'mem'.
you don't need to close it, just dispose of the memory yourself when done

returns NULL if header is invalid or if memsize is smaller than RadAudioDecoderMemoryRequired()
or if stream_header_bytes_valid is too small (needs to be RADAUDIO_STREAM_HEADER_SIZE bytes)

if the header is large enough to be read, the size of the header will be written
to *header_size

there is no RadAudioDecoderClose() function as the structure holds no resources;
just free the memory you passed in as necessary
```

<a id="sym-1519172"></a>

## RadAudioDecoderGetInfo

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 94 · prototype

```
RADDEFFUNC void RadAudioDecoderGetInfo(const RadAudioDecoder * radaudio_decoder,RadAudioInfo * out_info)
```

Комментарий исходника

```
RadAudioDecoderGetInfo*

return info about the decoder either from an unopened stream header or an open
decoder.
```

<a id="sym-1519173"></a>

## RadAudioDecoderGetInfoHeader

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 97 · prototype

```
RADDEFFUNC size_t RadAudioDecoderGetInfoHeader(U8 * stream_header,size_t stream_header_bytes_valid,RadAudioInfo * out_info)
```

Комментарий исходника

```
returns size of the header on success, false if not a valid stream header
```

<a id="sym-1519174"></a>

## RadAudioDecoderDecodeChunk

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 125 · prototype

```
RADDEFFUNC int RadAudioDecoderDecodeChunk(RadAudioDecoder * radaudio_decoder,const U8 * data,size_t data_avail,size_t * data_consumed,F32 * (output_samples[2]),size_t max_samples)
```

Комментарий исходника

```
RadAudioDecoderChunk()

- `radaudio_decoder`: a pointer to a decoder created with `RadAudioDecoderOpen()`
- `data`            : pointer to the next chunk of compressed data to decode
- `data_avail`      : the length of the data pointed to by `data`
- `data_consumed`   : output value, the amount of data consumed decoding this chunk
- `output_samples`  : a pointer to an array of pointers where to write the output, one pointer per channel
- `max_samples`     : the maximum number of samples that can be written to each of the `output_samples` pointers

For the first call, `data` should either point to the full stream (that is,
it points to the stream header), or it can point to the first block output by
radaudio_encode_block (e.g. if you store the stream header separately from
the sequence of blocks in the stream).

returns the number of samples output per channel, and sets `data_consumed`
to the number of bytes of input data consumed... you should advance `data`
by this much. data_consumed can be 0 if there wasn't enough data.

Note that 0 is a valid "number of samples" decoded, it means it decoded a
block but there were no samples fully decoded due to the way the codec works. (This
should only happen at the start of the stream and after seeks.)

returns RADAUDIO_DECODER_AT_EOF if at the "end of stream", i.e. there's no more data in the audio stream
returns RADAUDIO_DECODER_INCOMPLETE_DATA if there's not enough data to decode a block
returns RADAUDIO_DECODER_INVALID_DATA if the block is invalid
```

<a id="sym-1519175"></a>

## RadAudioDecoderGetChunkLength

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 134 · prototype

```
RADDEFFUNC int RadAudioDecoderGetChunkLength(RadAudioDecoder * radaudio_decoder,const U8 * data,size_t data_avail)
```

Комментарий исходника

```
Returns the length of the next block, given the block header (needs as much as 6 bytes).

returns RADAUDIO_DECODER_AT_START_OF_STREAM if you pass in the stream header instead of the block header
returns RADAUDIO_DECODER_AT_EOF if at the "end of stream", i.e. there's no more data expected in the audio stream (regardless of the block you pass in)
returns RADAUDIO_DECODER_INCOMPLETE_DATA if there's not enough data to decode the block header
returns RADAUDIO_DECODER_INVALID_DATA if the block header is invalid
```

<a id="sym-1519176"></a>

## RadAudioDecoderDidSeek

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 138 · prototype

```
RADDEFFUNC void RadAudioDecoderDidSeek(RadAudioDecoder * radaudio_decoder)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519165)

Комментарий исходника

```
inform the decoder that you performed a seek operation on the input stream,
such that the next decoder call is not continuous with the previous one.
```

<a id="sym-1519177"></a>

## RadAudioInterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 143 · prototype

```
RADDEFFUNC void RadAudioInterleave(S16 * output,float const ** inputs,U32 input_count,U32 samples)
```

Комментарий исходника

```
utility function to interleave N buffers of float data into one output buffer of S16 (scales and clamps from -1.0 to 1 into -32768 to 32767)
```

<a id="sym-1519178"></a>

## RadAudio1ChToS16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 147 · prototype

```
RADDEFFUNC int RadAudio1ChToS16(S16 * output,float const * input,U32 samples)
```

Комментарий исходника

```
low level direct routines, if these return 0, then they converted NOTHING (the sample count is too small for even one SIMD round).
if they return 1, then the ENTIRE buffer was converted.
```

<a id="sym-1519179"></a>

## RadAudioInterleave2ChToS16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 148 · prototype

```
RADDEFFUNC int RadAudioInterleave2ChToS16(S16 * output,float const * input_left,float const * input_right,U32 samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519180"></a>

## RadAudioInterleave4ChToS16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder.h, строка 149 · prototype

```
RADDEFFUNC int RadAudioInterleave4ChToS16(S16 * output,float const * input_left,float const * input_right,float const * input_back_left,float const * input_back_right,U32 samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519181"></a>

## radaudio_dummy_decode_avx2

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.c, строка 41 · function

```
int radaudio_dummy_decode_avx2(void)
```

AST · строки 41–41

```
41 Возвращает 0
```

<a id="sym-1519182"></a>

## float8_reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.c, строка 67 · function

```
RADFORCEINLINE float8 float8_reverse(float8 v)
```

AST · строки 67–70

```
69 Возвращает _mm256_permutevar8x32_ps(v, _mm256_setr_epi32(7,6,5,4,3,2,1,0))
```

<a id="sym-1519183"></a>

## float8_load_rev

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.c, строка 72 · function

```
RADFORCEINLINE float8 float8_load_rev(const float * data)
```

AST · строки 72–75

```
74 Возвращает float8_reverse(_mm256_loadu_ps(data))
```

<a id="sym-1519184"></a>

## load_16int16_scaled

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.c, строка 77 · function

```
RADFORCEINLINE void load_16int16_scaled(float8 * data_r0,float8 * data_r1,const S16 * data,float8 scale)
```

AST · строки 77–85

```
80 Объявляет — int32x8 data_r0i = _mm256_cvtepi16_epi32(_mm_loadu_si128((int16x8 *) data));
81 Объявляет — int32x8 data_r1i = _mm256_cvtepi16_epi32(_mm_loadu_si128((int16x8 *) (data + 8)));
83 Записывает в *data_r0 значение _mm256_mul_ps(scale, _mm256_cvtepi32_ps(data_r0i))
84 Записывает в *data_r1 значение _mm256_mul_ps(scale, _mm256_cvtepi32_ps(data_r1i))
```

<a id="sym-1519185"></a>

## radaudio_avx2_compute_windowed_sum_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.c, строка 88 · function

```
void radaudio_avx2_compute_windowed_sum_multiple16(float * output,int n,const float * fwd_data,const S16 * rev_data,float rev_scale,const float * window)
```

AST · строки 88–139

```
90 Объявляет — float8 scale = _mm256_set1_ps(rev_scale);
91 Объявляет — SINTa N2 = n >> 1;
94 Цикл — for (SINTa i = 0; i < N2; i += 16)
96   Объявляет — float8 data_r0, data_r1;
97   Вызывает load_16int16_scaled(&data_r0, &data_r1, rev_data + i, scale)
100   Объявляет — float8 data_f0 = float8_load_rev(fwd_data+N2 - i - 8);
101   Объявляет — float8 data_f1 = float8_load_rev(fwd_data+N2 - i - 16);
104   Объявляет — float8 win_r0 = float8_load_rev(window+n - i - 8);
105   Объявляет — float8 win_r1 = float8_load_rev(window+n - i - 16);
106   Объявляет — float8 win_f0 = _mm256_loadu_ps(window + i);
107   Объявляет — float8 win_f1 = _mm256_loadu_ps(window + i + 8);
110   Объявляет — float8 sum0 = _mm256_sub_ps(_mm256_mul_ps(data_r0, win_r0), _mm256_mul_ps(data_f0, win_f0));
111   Объявляет — float8 sum1 = _mm256_sub_ps(_mm256_mul_ps(data_r1, win_r1), _mm256_mul_ps(data_f1, win_f1));
112   Вызывает _mm256_storeu_ps(output+i , sum0)
113   Вызывает _mm256_storeu_ps(output+i+8, sum1)
117 Цикл — for (SINTa i = 0; i < N2; i += 16)
120   Объявляет — float8 data_r0, data_r1;
121   Вызывает load_16int16_scaled(&data_r1, &data_r0, rev_data+N2 - i - 16, scale)
124   Объявляет — float8 data_f0 = _mm256_loadu_ps(fwd_data + i);
125   Объявляет — float8 data_f1 = _mm256_loadu_ps(fwd_data + i + 8);
128   Объявляет — float8 win_r0 = _mm256_loadu_ps(window+N2 - i - 8);
129   Объявляет — float8 win_r1 = _mm256_loadu_ps(window+N2 - i - 16);
130   Объявляет — float8 win_f0 = _mm256_loadu_ps(window+N2 + i);
131   Объявляет — float8 win_f1 = _mm256_loadu_ps(window+N2 + i + 8);
134   Объявляет — float8 sum0 = _mm256_add_ps(float8_reverse(_mm256_mul_ps(data_r0, win_r0)), _mm256_mul_ps(data_f0, win_f0));
135   Объявляет — float8 sum1 = _mm256_add_ps(float8_reverse(_mm256_mul_ps(data_r1, win_r1)), _mm256_mul_ps(data_f1, win_f1));
136   Вызывает _mm256_storeu_ps(output+N2+i , sum0)
137   Вызывает _mm256_storeu_ps(output+N2+i+8, sum1)
```

<a id="sym-1519186"></a>

## radaudio_avx2_save_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.c, строка 142 · function

```
float radaudio_avx2_save_samples(S16 * buffer,const float * data,int num)
```

AST · строки 142–227

```
144 Объявляет — float8 scale = _mm256_set1_ps(32767.0f);
145 Объявляет — float8 maxabs8 = _mm256_set1_ps(1.0f);
146 Объявляет — float8 absmask = ps8(_mm256_set1_epi32(0x7fffffff));
149 Цикл — for (int i=0; i < num; i += 32)
152   Объявляет — float8 v0 = _mm256_loadu_ps(data+i+ 0);
153   Объявляет — float8 v1 = _mm256_loadu_ps(data+i+ 8);
154   Объявляет — float8 v2 = _mm256_loadu_ps(data+i+16);
155   Объявляет — float8 v3 = _mm256_loadu_ps(data+i+24);
157   Объявляет — float8 v0abs = _mm256_and_ps(v0, absmask);
158   Объявляет — float8 v1abs = _mm256_and_ps(v1, absmask);
159   Объявляет — float8 v2abs = _mm256_and_ps(v2, absmask);
160   Объявляет — float8 v3abs = _mm256_and_ps(v3, absmask);
161   Объявляет — float8 maxa01 = _mm256_max_ps(v0abs, v1abs);
162   Объявляет — float8 maxa23 = _mm256_max_ps(v2abs, v3abs);
164   Объявляет — float8 scaled0 = _mm256_mul_ps(v0, scale);
165   Объявляет — float8 scaled1 = _mm256_mul_ps(v1, scale);
166   Объявляет — float8 scaled2 = _mm256_mul_ps(v2, scale);
167   Объявляет — float8 scaled3 = _mm256_mul_ps(v3, scale);
168   Объявляет — float8 maxa0123 = _mm256_max_ps(maxa01, maxa23);
171   Объявляет — int32x8 int0 = _mm256_cvtps_epi32(scaled0);
172   Объявляет — int32x8 int1 = _mm256_cvtps_epi32(scaled1);
173   Объявляет — int32x8 int2 = _mm256_cvtps_epi32(scaled2);
174   Объявляет — int32x8 int3 = _mm256_cvtps_epi32(scaled3);
177   Объявляет — int16x16 pack0 = _mm256_packs_epi32(int0,int1);
178   Объявляет — int16x16 pack1 = _mm256_packs_epi32(int2,int3);
182   Объявляет — int16x16 repack0 = _mm256_permute4x64_epi64(pack0, MY_SHUFFLE(0,2,1,3));
183   Объявляет — int16x16 repack1 = _mm256_permute4x64_epi64(pack1, MY_SHUFFLE(0,2,1,3));
185   Записывает в maxabs8 значение _mm256_max_ps(maxabs8, maxa0123)
186   Вызывает _mm256_storeu_si256((int16x16 *) (buffer+i+ 0), repack0)
187   Вызывает _mm256_storeu_si256((int16x16 *) (buffer+i+16), repack1)
192 Объявляет — float8 maxabs4 = _mm256_max_ps(maxabs8, _mm256_shuffle_ps_mine(maxabs8, MY_SHUFFLE(2,3,0,1)));
193 Объявляет — float8 maxabs2 = _mm256_max_ps(maxabs4, _mm256_shuffle_ps_mine(maxabs4, MY_SHUFFLE(1,0,3,2)));
195 Объявляет — float8 repack2 = ps8(_mm256_permute4x64_epi64(pi8(maxabs2), MY_SHUFFLE(2,3,0,1)));
196 Объявляет — float8 maxabs = _mm256_max_ps(maxabs2, repack2);
197 Объявляет — float max1 = _mm_cvtss_f32(_mm256_castps256_ps128(maxabs));
199 Если (max1 > 1.0f)
202   Ветка препроцессора — #if 0
204     Записывает в scale значение _mm256_div_ps(scale, maxabs)
207     Объявляет — float temp[8];
208     Вызывает _mm256_storeu_ps(temp, maxabs)
209     Цикл — for (int i=0; i < 8; ++i)
209       Если (temp[i] != max1)
209         Вызывает __debugbreak()
210     Ветка препроцессора — #else
211       Записывает в scale значение _mm256_div_ps(scale, _mm256_set1_ps(max1))
214   Цикл — for (int i=0; i < num; i += 16)
215     Объявляет — float8 v0 = _mm256_loadu_ps(data+i+0);
216     Объявляет — float8 v1 = _mm256_loadu_ps(data+i+8);
217     Объявляет — float8 scaled0 = _mm256_mul_ps(v0, scale);
218     Объявляет — float8 scaled1 = _mm256_mul_ps(v1, scale);
219     Объявляет — int32x8 int0 = _mm256_cvtps_epi32(scaled0);
220     Объявляет — int32x8 int1 = _mm256_cvtps_epi32(scaled1);
221     Объявляет — int16x16 pack0 = _mm256_packs_epi32(int0,int1);
222     Объявляет — int16x16 repack0 = _mm256_permute4x64_epi64(pack0, MY_SHUFFLE(0,2,1,3));
223     Вызывает _mm256_storeu_si256((int16x16 *) (buffer+i+0), repack0)
226 Возвращает 1.0f / _mm_cvtss_f32(_mm256_castps256_ps128(scale))
```

<a id="sym-1519187"></a>

## radaudio_avx2_save_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.h, строка 20 · prototype

```
float radaudio_avx2_save_samples(S16 * buffer,const float * data,int num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519186)

<a id="sym-1519188"></a>

## radaudio_avx2_compute_windowed_sum_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_avx2.h, строка 21 · prototype

```
void radaudio_avx2_compute_windowed_sum_multiple16(float * output,int n,const float * fwd_data,const S16 * rev_data,float rev_scale,const float * window)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519185)

<a id="sym-1519189"></a>

## RadAudioDecoderGetProfileData

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_internal.h, строка 17 · prototype

```
int RadAudioDecoderGetProfileData(RadAudioDecoder * hradaud,radaudio_profile_value * profile,int num_profile)
```

Комментарий исходника

```
also call GetProfileData to enable profiling, profile=NULL, num_prof=1 is normal profiling, num_prof=2 is full profile
```

<a id="sym-1519190"></a>

## RadAudioDecoderForceIntelCPU

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_internal.h, строка 20 · prototype

```
void RadAudioDecoderForceIntelCPU(RadAudioDecoder * hradaud,rrbool has_sse2,rrbool has_ssse3,rrbool has_sse4_1,rrbool has_popcnt,rrbool has_avx2)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519161)

<a id="sym-1519191"></a>

## radaudio_dummy_decode_neon

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 13 · function

```
int radaudio_dummy_decode_neon(void)
```

AST · строки 13–13

```
13 Возвращает 0
```

<a id="sym-1519192"></a>

## radaudio_neon_expand_coefficients_excess_read15

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 19 · function

```
rrbool radaudio_neon_expand_coefficients_excess_read15(S8 * nonzero_coefficients,int num_nonzero,S8 * big_coeff,S8 * big_limit)
```

AST с фрагментами · строки 19–55

```
21 Вложенное определение — static const RAD_ALIGN(U8, mask_const[8], 8) = { 1,2,4,8, 16,32,64,128 };
```

<a id="sym-1519193"></a>

## radaudio_neon_compute_band_energy_multiple4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 57 · function

```
void radaudio_neon_compute_band_energy_multiple4(F32 * band_energy,int num_bands,int band_exponent[],U16 fine_energy[],F32 band_scale_decode[])
```

AST · строки 57–93

```
60 Цикл — for (int j=0; j < num_bands; j += 4)
61   Объявляет — uint16x4_t qe_raw = vld1_u16(&fine_energy[j]);
64   Объявляет — uint32x4_t qe = vmovl_u16(qe_raw);
67   Объявляет — float32x4_t pe = vmulq_f32(vcvtq_f32_u32(qe), vdupq_n_f32(1.0f / (1 << MAX_FINE_ENERGY_BITS)));
70   Объявляет — float32x4_t fe_1 = vaddq_f32(vmulq_f32(pe , vdupq_n_f32(0.34375f)), vdupq_n_f32(0.65625f));
71   Объявляет — float32x4_t fe = vaddq_f32(vmulq_f32(pe , fe_1 ), vdupq_n_f32(1.0f ));
73   Объявляет — int32x4_t bandexp = vld1q_s32(&band_exponent[j]);
77   Объявляет — int32x4_t biased = vaddq_s32(bandexp, vdupq_n_s32(16+127));
80   Объявляет — int32x4_t exp_float = vshlq_n_s32(biased, 23);
83   Объявляет — int32x4_t is_none = vceqq_s32(bandexp, vdupq_n_s32(BAND_EXPONENT_NONE));
86   Объявляет — float32x4_t ce = vreinterpretq_f32_s32(vbicq_s32(exp_float, is_none));
89   Объявляет — float32x4_t band_energy_decoded = vmulq_f32(vmulq_f32(fe, ce), vld1q_f32(&band_scale_decode[j]));
91   Вызывает vst1q_f32(&band_energy[j], band_energy_decoded)
```

<a id="sym-1519194"></a>

## float32x4_reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 95 · function

```
RADFORCEINLINE float32x4_t float32x4_reverse(float32x4_t v)
```

AST · строки 95–99

```
97 Объявляет — float32x4_t pairs_swapped = vrev64q_f32(v);
98 Возвращает vextq_f32(pairs_swapped, pairs_swapped, 2)
```

<a id="sym-1519195"></a>

## float32x4_load_rev

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 101 · function

```
RADFORCEINLINE float32x4_t float32x4_load_rev(const float * data)
```

AST · строки 101–104

```
103 Возвращает float32x4_reverse(vld1q_f32(data))
```

<a id="sym-1519196"></a>

## load_8int16_scaled

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 106 · function

```
RADFORCEINLINE void load_8int16_scaled(float32x4_t * data_r0,float32x4_t * data_r1,const S16 * data,float32x4_t scale)
```

AST · строки 106–115

```
108 Объявляет — int16x8_t data_ri = vld1q_s16(data);
110 Объявляет — int32x4_t data_r0i = vmovl_s16(vget_low_s16(data_ri));
111 Объявляет — int32x4_t data_r1i = vmovl_s16(vget_high_s16(data_ri));
113 Записывает в *data_r0 значение vmulq_f32(scale, vcvtq_f32_s32(data_r0i))
114 Записывает в *data_r1 значение vmulq_f32(scale, vcvtq_f32_s32(data_r1i))
```

<a id="sym-1519197"></a>

## radaudio_neon_compute_subband_energy_skip12_excess_read7

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 117 · function

```
void radaudio_neon_compute_subband_energy_skip12_excess_read7(F32 * subband_energy,const F32 * band_energy,int num_bands,int * num_subbands_for_band,U16 * quantized_subbands)
```

AST · строки 117–307

```
119 Объявляет — static U16 subband_mask[16] = // load at 8-count to get mask for count active subbands { 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0, 0, 0, 0, 0, 0, 0, 0 };
124 Объявляет — int start = 12;
125 Объявляет — int j = 12;
130 Цикл — for (; j+3 < num_bands && num_subbands_for_band[j+3] == 2; j += 4)
131   Вызывает rrAssert(num_subbands_for_band[j] == 2 && num_subbands_for_band[j+1] == 2 && num_subbands_for_band[j+2] == 2)
134   Объявляет — uint16x8_t qsub = vld1q_u16(&quantized_subbands[start]);
136   Объявляет — uint16x4_t qsub_lo = vget_low_u16(qsub);
137   Объявляет — uint16x4_t qsub_hi = vget_high_u16(qsub);
140   Объявляет — uint32x4_t squares_lo = vmull_u16(qsub_lo, qsub_lo);
141   Объявляет — uint32x4_t squares_hi = vmull_u16(qsub_hi, qsub_hi);
142   Объявляет — uint32x4_t total = vpaddq_u32(squares_lo, squares_hi);
145   Объявляет — float32x4_t band_scale = vdivq_f32(vld1q_f32(&band_energy[j]), vsqrtq_f32(vcvtq_f32_u32(total)));
146   Объявляет — float32x4x2_t band_scale_x2 = vzipq_f32(band_scale, band_scale);
148   Объявляет — float32x4_t subbandq_lo = vcvtq_f32_u32(vmovl_u16(qsub_lo));
149   Объявляет — float32x4_t subbandq_hi = vcvtq_f32_u32(vmovl_u16(qsub_hi));
151   Объявляет — float32x4x2_t values = { vmulq_f32(subbandq_lo, band_scale_x2.val[0]), vmulq_f32(subbandq_hi, band_scale_x2.val[1]), };
156   Вызывает vst1q_f32_x2(&subband_energy[start], values)
157   Обновляет start операцией += с 8
161 Цикл — for (; j+1 < num_bands && num_subbands_for_band[j+1] == 2; j += 2)
162   Вызывает rrAssert(num_subbands_for_band[j] == 2)
165   Объявляет — uint16x4_t qsub = vld1_u16(&quantized_subbands[start]);
168   Объявляет — uint32x4_t squared = vmull_u16(qsub, qsub);
169   Объявляет — uint32x2_t total = vget_low_u32(vpaddq_u32(squared, squared));
172   Объявляет — float32x2_t band_scale = vdiv_f32(vld1_f32(&band_energy[j]), vsqrt_f32(vcvt_f32_u32(total)));
173   Объявляет — float32x2x2_t replicated = vzip_f32(band_scale, band_scale);
174   Объявляет — float32x4_t band_scalev = vcombine_f32(replicated.val[0], replicated.val[1]);
176   Объявляет — float32x4_t subbandq_lo = vcvtq_f32_u32(vmovl_u16(qsub));
177   Объявляет — float32x4_t subband_lo = vmulq_f32(subbandq_lo, band_scalev);
180   Вызывает vst1q_f32(&subband_energy[start], subband_lo)
182   Обновляет start операцией += с 4
186 Цикл — for (; j < num_bands && num_subbands_for_band[j] <= 4; ++j)
187   Объявляет — int num = num_subbands_for_band[j];
189   Объявляет — uint16x4_t mask = vld1_u16(&subband_mask[8 - num]);
192   Объявляет — uint16x4_t qsub = vand_u16(mask, vld1_u16(&quantized_subbands[start]));
195   Объявляет — uint32x4_t squared = vmull_u16(qsub, qsub);
196   Объявляет — uint32_t total = vaddvq_u32(squared);
199   Объявляет — float band_scale = band_energy[j] / sqrtf((float) total);
200   Объявляет — float32x4_t band_scalev = vdupq_n_f32(band_scale);
202   Объявляет — float32x4_t subbandq_lo = vcvtq_f32_u32(vmovl_u16(qsub));
203   Объявляет — float32x4_t subband_lo = vmulq_f32(subbandq_lo, band_scalev);
206   Вызывает vst1q_f32(&subband_energy[start], subband_lo)
208   Обновляет start операцией += с num
212 Цикл — for (; j < num_bands && num_subbands_for_band[j] <= 8; ++j)
213   Объявляет — int num = num_subbands_for_band[j];
215   Объявляет — uint16x8_t mask = vld1q_u16(&subband_mask[8 - num]);
218   Объявляет — uint16x8_t qsub = vandq_u16(mask, vld1q_u16(&quantized_subbands[start]));
221   Объявляет — uint16x4_t qsub_lo = vget_low_u16(qsub);
222   Объявляет — uint16x4_t qsub_hi = vget_high_u16(qsub);
224   Объявляет — uint32x4_t sum0 = vmull_u16(qsub_lo, qsub_lo);
225   Объявляет — uint32x4_t sum1 = vmlal_u16(sum0, qsub_hi, qsub_hi);
228   Объявляет — uint32_t total = vaddvq_u32(sum1);
231   Объявляет — float band_scale = band_energy[j] / sqrtf((float) total);
232   Объявляет — float32x4_t band_scalev = vdupq_n_f32(band_scale);
235   Объявляет — float32x4_t subbandq_lo = vcvtq_f32_u32(vmovl_u16(qsub_lo));
236   Объявляет — float32x4_t subbandq_hi = vcvtq_f32_u32(vmovl_u16(qsub_hi));
238   Объявляет — float32x4x2_t values = { vmulq_f32(subbandq_lo, band_scalev), vmulq_f32(subbandq_hi, band_scalev), };
243   Вызывает vst1q_f32_x2(&subband_energy[start], values)
245   Обновляет start операцией += с num
249 Цикл — for (; j < num_bands && num_subbands_for_band[j] >= 9 && num_subbands_for_band[j] <= 16; ++j)
250   Объявляет — int num = num_subbands_for_band[j];
252   Объявляет — uint16x8_t mask = vld1q_u16(&subband_mask[16 - num]);
255   Объявляет — uint16x8_t qsub0 = vld1q_u16(&quantized_subbands[start+0]);
256   Объявляет — uint16x8_t qsub1 = vandq_u16(mask, vld1q_u16(&quantized_subbands[start+8]));
259   Объявляет — uint16x4_t qsub0_lo = vget_low_u16(qsub0);
260   Объявляет — uint16x4_t qsub0_hi = vget_high_u16(qsub0);
261   Объявляет — uint16x4_t qsub1_lo = vget_low_u16(qsub1);
262   Объявляет — uint16x4_t qsub1_hi = vget_high_u16(qsub1);
264   Объявляет — uint32x4_t sum0 = vmull_u16(qsub0_lo, qsub0_lo);
265   Объявляет — uint32x4_t sum1 = vmlal_u16(sum0, qsub0_hi, qsub0_hi);
266   Объявляет — uint32x4_t sum2 = vmlal_u16(sum1, qsub1_lo, qsub1_lo);
267   Объявляет — uint32x4_t sum3 = vmlal_u16(sum2, qsub1_hi, qsub1_hi);
270   Объявляет — uint32_t total = vaddvq_u32(sum3);
273   Объявляет — float band_scale = band_energy[j] / sqrtf((float) total);
274   Объявляет — float32x4_t band_scalev = vdupq_n_f32(band_scale);
277   Объявляет — float32x4_t subbandq0_lo = vcvtq_f32_u32(vmovl_u16(qsub0_lo));
278   Объявляет — float32x4_t subbandq0_hi = vcvtq_f32_u32(vmovl_u16(qsub0_hi));
279   Объявляет — float32x4_t subbandq1_lo = vcvtq_f32_u32(vmovl_u16(qsub1_lo));
280   Объявляет — float32x4_t subbandq1_hi = vcvtq_f32_u32(vmovl_u16(qsub1_hi));
282   Объявляет — float32x4x4_t values = { vmulq_f32(subbandq0_lo, band_scalev), vmulq_f32(subbandq0_hi, band_scalev), vmulq_f32(subbandq1_lo, band_scalev), vmulq_f32(subbandq1_hi, band_scalev), };
289   Вызывает vst1q_f32_x4(&subband_energy[start], values)
291   Обновляет start операцией += с num
295 Цикл — for (; j < num_bands; ++j)
296   Объявляет — int sum=0;
297   Объявляет — int num = num_subbands_for_band[j];
298   Цикл — for (int i=0; i < num; ++i)
299     Обновляет sum операцией += с (quantized_subbands[start+i] * quantized_subbands[start+i])
301   Объявляет — F32 scale = band_energy[j] / sqrtf((F32) sum);
302   Цикл — for (int i=0; i < num; ++i)
303     Записывает в subband_energy[start+i] значение scale * quantized_subbands[start+i]
305   Обновляет start операцией += с num
```

<a id="sym-1519198"></a>

## radaudio_neon_compute_windowed_sum_multiple8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 310 · function

```
void radaudio_neon_compute_windowed_sum_multiple8(float * output,int n,const float * fwd_data,const S16 * rev_data,float rev_scale,const float * window)
```

AST · строки 310–361

```
312 Объявляет — float32x4_t scale = vdupq_n_f32(rev_scale);
313 Объявляет — SINTa N2 = n >> 1;
316 Цикл — for (SINTa i = 0; i < N2; i += 8)
318   Объявляет — float32x4_t data_r0, data_r1;
319   Вызывает load_8int16_scaled(&data_r0, &data_r1, rev_data + i, scale)
322   Объявляет — float32x4_t data_f0 = float32x4_load_rev(fwd_data+N2 - i - 4);
323   Объявляет — float32x4_t data_f1 = float32x4_load_rev(fwd_data+N2 - i - 8);
326   Объявляет — float32x4_t win_r0 = float32x4_load_rev(window+n - i - 4);
327   Объявляет — float32x4_t win_r1 = float32x4_load_rev(window+n - i - 8);
328   Объявляет — float32x4_t win_f0 = vld1q_f32(window + i);
329   Объявляет — float32x4_t win_f1 = vld1q_f32(window + i + 4);
332   Объявляет — float32x4_t sum0 = vsubq_f32(vmulq_f32(data_r0, win_r0), vmulq_f32(data_f0, win_f0));
333   Объявляет — float32x4_t sum1 = vsubq_f32(vmulq_f32(data_r1, win_r1), vmulq_f32(data_f1, win_f1));
334   Вызывает vst1q_f32(output+i , sum0)
335   Вызывает vst1q_f32(output+i+4, sum1)
339 Цикл — for (SINTa i = 0; i < N2; i += 8)
342   Объявляет — float32x4_t data_r0, data_r1;
343   Вызывает load_8int16_scaled(&data_r1, &data_r0, rev_data+N2 - i - 8, scale)
346   Объявляет — float32x4_t data_f0 = vld1q_f32(fwd_data + i);
347   Объявляет — float32x4_t data_f1 = vld1q_f32(fwd_data + i + 4);
350   Объявляет — float32x4_t win_r0 = vld1q_f32(window+N2 - i - 4);
351   Объявляет — float32x4_t win_r1 = vld1q_f32(window+N2 - i - 8);
352   Объявляет — float32x4_t win_f0 = vld1q_f32(window+N2 + i);
353   Объявляет — float32x4_t win_f1 = vld1q_f32(window+N2 + i + 4);
356   Объявляет — float32x4_t sum0 = vaddq_f32(float32x4_reverse(vmulq_f32(data_r0, win_r0)), vmulq_f32(data_f0, win_f0));
357   Объявляет — float32x4_t sum1 = vaddq_f32(float32x4_reverse(vmulq_f32(data_r1, win_r1)), vmulq_f32(data_f1, win_f1));
358   Вызывает vst1q_f32(output+N2+i , sum0)
359   Вызывает vst1q_f32(output+N2+i+4, sum1)
```

<a id="sym-1519199"></a>

## radaudio_neon_unpack_nibbles_read_sentinel16_write_multiple32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 363 · function

```
void radaudio_neon_unpack_nibbles_read_sentinel16_write_multiple32(S8 * unpacked,U8 * packed,int num_packed,U64 default_nibbles)
```

AST · строки 363–380

```
365 Объявляет — const int8x16_t nibble_mask = vdupq_n_s8(0x0f);
366 Объявляет — int padded_size = (num_packed + 15) & ~15;
368 Вызывает RR_PUT64_NATIVE(&packed[num_packed+0], default_nibbles)
369 Вызывает RR_PUT64_NATIVE(&packed[num_packed+8], default_nibbles)
371 Цикл — for (int i=0; i < padded_size; i += 16)
373   Объявляет — uint16x8_t value = vreinterpretq_u16_u8(vld1q_u8(&packed[i]));
375   Объявляет — int8x16_t lo_nibble = vandq_s8(vreinterpretq_s8_u16(value), nibble_mask);
376   Объявляет — int8x16_t hi_nibble = vandq_s8(vreinterpretq_s8_u16(vshrq_n_s16(value, 4)), nibble_mask);
378   Вызывает vst1q_s8_x2(&unpacked[i*2], vzipq_s8(lo_nibble, hi_nibble))
```

<a id="sym-1519200"></a>

## radaudio_neon_count_set_bits_read_multiple8_sentinel8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 383 · function

```
int radaudio_neon_count_set_bits_read_multiple8_sentinel8(U8 * data,int num_bytes)
```

AST · строки 383–395

```
385 Объявляет — int padded_size = (num_bytes+7) & ~7;
386 Если (padded_size != num_bytes)
387   Вызывает RR_PUT64_NATIVE(&data[num_bytes], 0)
389 Объявляет — uint16x8_t num = vdupq_n_u16(0);
390 Цикл — for (int i=0; i < padded_size; i += 8)
392   Записывает в num значение vaddw_u8(num, vcnt_u8(vld1_u8(&data[i])))
394 Возвращает (int)vaddvq_u16(num)
```

<a id="sym-1519201"></a>

## radaudio_neon_save_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 397 · function

```
float radaudio_neon_save_samples(S16 * buffer,const float * data,int num)
```

AST · строки 397–446

```
399 Объявляет — float scale = 32767.0f;
400 Объявляет — float32x4_t maxabs4 = vdupq_n_f32(1.0f);
403 Цикл — for (int i=0; i < num; i += 16)
404   Объявляет — float32x4x4_t v = vld1q_f32_x4(data+i);
405   Объявляет — float32x4_t v0abs = vabsq_f32(v.val[0]);
406   Объявляет — float32x4_t v1abs = vabsq_f32(v.val[1]);
407   Объявляет — float32x4_t v2abs = vabsq_f32(v.val[2]);
408   Объявляет — float32x4_t v3abs = vabsq_f32(v.val[3]);
409   Объявляет — float32x4_t maxa01 = vmaxq_f32(v0abs, v1abs);
410   Объявляет — float32x4_t maxa23 = vmaxq_f32(v2abs, v3abs);
411   Объявляет — float32x4_t maxa0123 = vmaxq_f32(maxa01, maxa23);
412   Объявляет — float32x4_t scaled0 = vmulq_n_f32(v.val[0], scale);
413   Объявляет — float32x4_t scaled1 = vmulq_n_f32(v.val[1], scale);
414   Объявляет — float32x4_t scaled2 = vmulq_n_f32(v.val[2], scale);
415   Объявляет — float32x4_t scaled3 = vmulq_n_f32(v.val[3], scale);
417   Объявляет — int32x4_t int0 = vcvtnq_s32_f32(scaled0);
418   Объявляет — int32x4_t int1 = vcvtnq_s32_f32(scaled1);
419   Объявляет — int32x4_t int2 = vcvtnq_s32_f32(scaled2);
420   Объявляет — int32x4_t int3 = vcvtnq_s32_f32(scaled3);
421   Объявляет — int16x8x2_t pack = { vcombine_s16(vmovn_s32(int0), vmovn_s32(int1)), vcombine_s16(vmovn_s32(int2), vmovn_s32(int3)), };
426   Вызывает vst1q_s16_x2(buffer+i, pack)
427   Записывает в maxabs4 значение vmaxq_f32(maxabs4, maxa0123)
430 Объявляет — float maxabs = vmaxvq_f32(maxabs4);
431 Если (maxabs > 1.0f)
434   Записывает в scale значение scale / maxabs
435   Цикл — for (int i=0; i < num; i += 8)
436     Объявляет — float32x4x2_t v = vld1q_f32_x2(data+i);
437     Объявляет — float32x4_t scaled0 = vmulq_n_f32(v.val[0], scale);
438     Объявляет — float32x4_t scaled1 = vmulq_n_f32(v.val[1], scale);
439     Объявляет — int32x4_t int0 = vcvtnq_s32_f32(scaled0);
440     Объявляет — int32x4_t int1 = vcvtnq_s32_f32(scaled1);
441     Объявляет — int16x8_t pack = vcombine_s16(vmovn_s32(int0), vmovn_s32(int1));
442     Вызывает vst1q_s16(buffer+i, pack)
445 Возвращает 1.0f / scale
```

<a id="sym-1519202"></a>

## subband8_sum_squares

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 449 · function

```
RADFORCEINLINE int subband8_sum_squares(int8x8_t coeff_8)
```

AST · строки 449–455

```
451 Объявляет — int16x8_t squares = vmull_s8(coeff_8, coeff_8);
452 Объявляет — int full_sum = vaddlvq_s16(squares);
454 Возвращает full_sum
```

<a id="sym-1519203"></a>

## subband16_sum_squares

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 458 · function

```
RADFORCEINLINE int subband16_sum_squares(int8x16_t coeff_8)
```

AST · строки 458–468

```
460 Объявляет — int8x8_t coeff8_lo = vget_low_s8(coeff_8);
461 Объявляет — int8x8_t coeff8_hi = vget_high_s8(coeff_8);
463 Объявляет — int16x8_t squares_lo = vmull_s8(coeff8_lo, coeff8_lo);
464 Объявляет — int16x8_t pairs = vmlal_s8(squares_lo, coeff8_hi, coeff8_hi);
465 Объявляет — int full_sum = vaddlvq_s16(pairs);
467 Возвращает full_sum
```

<a id="sym-1519204"></a>

## subband_normalization_factor

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 471 · function

```
RADFORCEINLINE float subband_normalization_factor(float * energy_ptr,float sum_of_squares)
```

AST · строки 471–485

```
484 Возвращает *energy_ptr / sqrtf(sum_of_squares)
```

<a id="sym-1519205"></a>

## subband8_output

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 487 · function

```
RADFORCEINLINE void subband8_output(F32 * coeffs,int8x8_t coeff_8,float scale)
```

AST · строки 487–502

```
489 Объявляет — float32x4_t band_scale = vdupq_n_f32(scale);
491 Объявляет — int16x8_t coeff_16 = vmovl_s8(coeff_8);
492 Объявляет — int32x4_t unpacked_set0_i = vmovl_s16(vget_low_s16(coeff_16));
493 Объявляет — int32x4_t unpacked_set1_i = vmovl_s16(vget_high_s16(coeff_16));
494 Объявляет — float32x4_t unpacked_set0 = vcvtq_f32_s32(unpacked_set0_i);
495 Объявляет — float32x4_t unpacked_set1 = vcvtq_f32_s32(unpacked_set1_i);
496 Объявляет — float32x4x2_t unquantized = { vmulq_f32(unpacked_set0, band_scale), vmulq_f32(unpacked_set1, band_scale), };
501 Вызывает vst1q_f32_x2(coeffs, unquantized)
```

<a id="sym-1519206"></a>

## subband16_output

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 504 · function

```
RADFORCEINLINE void subband16_output(F32 * coeffs,int8x16_t coeff_8,float scale)
```

AST · строки 504–508

```
506 Вызывает subband8_output(coeffs+0, vget_low_s8(coeff_8), scale)
507 Вызывает subband8_output(coeffs+8, vget_high_s8(coeff_8), scale)
```

<a id="sym-1519207"></a>

## radaudio_neon_dequantize_long_block_replace_0_with_random_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 510 · function

```
void radaudio_neon_dequantize_long_block_replace_0_with_random_8x8_Nx16(F32 * coeffs,S8 * quantized_coeff,F32 * subband_energy,int num_subbands,U32 rand_state_array[4])
```

AST · строки 510–597

```
512 Объявляет — int j,cb;
514 Объявляет — static const int8_t randtab_source[16] = { -1,1, -2,2, -3,3, -4,4, -5,5, -6,6, -7,7, -8,8 };
515 Объявляет — const uint8x16_t randtab = vreinterpretq_u8_s8(vld1q_s8(randtab_source));
517 Объявляет — uint32x4_t rand_state = vld1q_u32(rand_state_array);
520 Объявляет — const uint32x4_t half_lcg_mul = vcombine_u32(vdup_n_u32(LCG_MUL), vdup_n_u32(1));
521 Объявляет — const uint32x4_t half_lcg_add = vcombine_u32(vdup_n_u32(LCG_ADD), vdup_n_u32(0));
522 Объявляет — const uint16x8_t nibble_mask = vdupq_n_u16(0x0f0f);
525 Записывает в j значение 0
526 Записывает в cb значение 0
527 Цикл — for (; j < 8; ++j)
530   Объявляет — int8x8_t coeff_8 = vld1_s8(&quantized_coeff[cb]);
533   Если (RR_GET64_NATIVE(&quantized_coeff[cb+0]) == 0)
535     Объявляет — uint16x8_t rbits = vandq_u16(vshrq_n_u16(vreinterpretq_u16_u32(rand_state), 4), nibble_mask);
538     Записывает в coeff_8 значение vget_low_u8(vqtbl1q_u8(randtab, vreinterpretq_u8_u16(rbits)))
541     Записывает в rand_state значение vmlaq_u32(half_lcg_add, rand_state, half_lcg_mul)
548   Объявляет — int coeff_sum = subband8_sum_squares(coeff_8);
549   Объявляет — float subband_scale = subband_normalization_factor(&subband_energy[j], (float)coeff_sum);
551   Вызывает subband8_output(coeffs+cb, coeff_8, subband_scale)
553   Обновляет cb операцией += с 8
557 Объявляет — const uint32x4_t lcg_mul = vdupq_n_u32(LCG_MUL);
558 Объявляет — const uint32x4_t lcg_add = vdupq_n_u32(LCG_ADD);
560 Цикл — for (; j < num_subbands; ++j)
563   Объявляет — int8x16_t coeff_8 = vld1q_s8(&quantized_coeff[cb]);
570   Если ((RR_GET64_NATIVE(&quantized_coeff[cb+0]) | RR_GET64_NATIVE(&quantized_coeff[cb+8])) == 0)
573     Объявляет — uint16x8_t rbits = vandq_u16(vshrq_n_u16(vreinterpretq_u16_u32(rand_state), 4), nibble_mask);
576     Объявляет — int8x16_t values = vqtbl1q_s8(randtab, vreinterpretq_u8_u16(rbits));
579     Записывает в coeff_8 значение values
582     Записывает в rand_state значение vmlaq_u32(lcg_add, rand_state, lcg_mul)
588   Объявляет — int sum_squares = subband16_sum_squares(coeff_8);
589   Объявляет — float subband_scale = subband_normalization_factor(&subband_energy[j], (float)sum_squares);
591   Вызывает subband16_output(coeffs+cb, coeff_8, subband_scale)
593   Обновляет cb операцией += с 16
596 Вызывает memset(&coeffs[cb], 0, 4*(RADAUDIO_LONG_BLOCK_LEN-cb))
```

<a id="sym-1519208"></a>

## radaudio_neon_dequantize_short_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 599 · function

```
void radaudio_neon_dequantize_short_block(float * coeffs,S8 * quantized_coeff,float * band_energy,int num_bands,int * num_coeffs_for_band)
```

AST · строки 599–802

```
601 Объявляет — int cb=0;
602 Объявляет — int band=0;
619 Объявляет — int16x8_t coeff8 = vmovl_s8(vld1_s8(&quantized_coeff[cb]));
620 Объявляет — int32x4_t coeff16 = vmovl_s16(vget_low_s16(coeff8));
621 Объявляет — float32x4_t coeff4 = vcvtq_f32_s32(coeff16);
622 Объявляет — float32x4_t unquantized_band4 = vmulq_f32(coeff4, vld1q_f32(&band_energy[band]));
623 Вызывает vst1q_f32(&coeffs[cb], unquantized_band4)
624 Обновляет cb операцией += с 4
625 Обновляет band операцией += с 4
643 Объявляет — const float epsilon = 1e-20f;
644 Объявляет — const float32x4_t epsilon_vec = vdupq_n_f32(epsilon);
648 Объявляет — int8x8_t coeff8_8 = vld1_s8(&quantized_coeff[cb]);
651 Объявляет — int16x8_t squared = vmull_s8(coeff8_8, coeff8_8);
654 Объявляет — int32x4_t pairs = vpaddlq_s16(squared);
657 Объявляет — float32x4_t sum = vaddq_f32(vcvtq_f32_s32(pairs), epsilon_vec);
659 Объявляет — float32x4_t band_scale = vdivq_f32(vld1q_f32(&band_energy[band]), vsqrtq_f32(sum));
660 Объявляет — float32x4x2_t scale = vzipq_f32(band_scale, band_scale);
662 Объявляет — int16x8_t coeff = vmovl_s8(coeff8_8);
663 Объявляет — float32x4_t quantized_lo = vcvtq_f32_s32(vmovl_s16(vget_low_s16(coeff)));
664 Объявляет — float32x4_t quantized_hi = vcvtq_f32_s32(vmovl_s16(vget_high_s16(coeff)));
666 Объявляет — float32x4x2_t unquantized = { vmulq_f32(quantized_lo, scale.val[0]), vmulq_f32(quantized_hi, scale.val[1]), };
671 Вызывает vst1q_f32_x2(&coeffs[cb], unquantized)
673 Обновляет cb операцией += с 8
674 Обновляет band операцией += с 4
698 Объявляет — int8x16_t coeff16 = vld1q_s8(&quantized_coeff[cb]);
700 Объявляет — int8x8_t coeff8_lo = vget_low_s8(coeff16);
701 Объявляет — int8x8_t coeff8_hi = vget_high_s8(coeff16);
704 Объявляет — int16x8_t squared_lo = vmull_s8(coeff8_lo, coeff8_lo);
705 Объявляет — int16x8_t squared_hi = vmull_s8(coeff8_hi, coeff8_hi);
708 Объявляет — int16x8_t pairs = vpaddq_s16(squared_lo, squared_hi);
711 Объявляет — int32x4_t quads = vpaddlq_s16(pairs);
714 Объявляет — float32x4_t sum = vaddq_f32(vcvtq_f32_s32(quads), epsilon_vec);
716 Объявляет — float32x4_t band_scale = vdivq_f32(vld1q_f32(&band_energy[band]), vsqrtq_f32(sum));
718 Объявляет — int16x8_t coeff_lo = vmovl_s8(coeff8_lo);
719 Объявляет — int16x8_t coeff_hi = vmovl_s8(coeff8_hi);
721 Объявляет — float32x4_t coeff4_0 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(coeff_lo)));
722 Объявляет — float32x4_t coeff4_1 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(coeff_lo)));
723 Объявляет — float32x4_t coeff4_2 = vcvtq_f32_s32(vmovl_s16(vget_low_s16(coeff_hi)));
724 Объявляет — float32x4_t coeff4_3 = vcvtq_f32_s32(vmovl_s16(vget_high_s16(coeff_hi)));
726 Объявляет — float32x4x4_t unquantized = { vmulq_laneq_f32(coeff4_0, band_scale, 0), vmulq_laneq_f32(coeff4_1, band_scale, 1), vmulq_laneq_f32(coeff4_2, band_scale, 2), vmulq_laneq_f32(coeff4_3, band_scale, 3), };
733 Вызывает vst1q_f32_x4(&coeffs[cb], unquantized)
736 Если (num_coeffs_for_band[band] == 4)
737   Обновляет cb операцией += с 16
738   Обновляет band операцией += с 4
739   Объявляет — F32 inner_sum = 0;
740   Цикл — for (int k=0; k < 4; ++k)
741     Объявляет — F32 n = (F32) quantized_coeff[cb+k];
742     Обновляет inner_sum операцией += с n*n
744   Объявляет — F32 scale = band_energy[band] / sqrtf(inner_sum);
745   Записывает в coeffs[cb+0] значение quantized_coeff[cb+0] * scale
746   Записывает в coeffs[cb+1] значение quantized_coeff[cb+1] * scale
747   Записывает в coeffs[cb+2] значение quantized_coeff[cb+2] * scale
748   Записывает в coeffs[cb+3] значение quantized_coeff[cb+3] * scale
750   Обновляет cb операцией += с 4
751   Обновляет band операцией += с 1
753 Вызывает rrAssert(num_coeffs_for_band[band] > 4)
760 Цикл с условием — while (num_coeffs_for_band[band] == 16)
766   Объявляет — int8x16_t coeff8 = vld1q_s8(&quantized_coeff[cb]);
768   Объявляет — int full_sum = subband16_sum_squares(coeff8);
771   Объявляет — float full_sum_float = (float)full_sum + epsilon;
772   Объявляет — float band_scale = subband_normalization_factor(&band_energy[band], full_sum_float);
774   Вызывает subband16_output(coeffs+cb, coeff8, band_scale)
776   Обновляет cb операцией += с 16
777   Обновляет band операцией += с 1
781 Цикл — for (; band < num_bands; ++band)
782   Объявляет — int count = num_coeffs_for_band[band];
783   Объявляет — F32 sum=epsilon,scale;
784   Цикл — for (int i=0; i < count; i += 4)
785     Цикл — for (int k=0; k < 4; ++k)
786       Объявляет — F32 n = (F32) quantized_coeff[cb+i+k];
787       Обновляет sum операцией += с n*n
790   Записывает в scale значение band_energy[band] / sqrtf(sum)
791   Цикл — for (int i=0; i < count; i += 4)
792     Цикл — for (int k=0; k < 4; ++k)
793       Записывает в coeffs[cb+i+k] значение quantized_coeff[cb+i+k] * scale
796   Обновляет cb операцией += с count
799 Вызывает rrAssert(band == num_bands)
801 Вызывает memset(&coeffs[cb], 0, 4*(RADAUDIO_SHORT_BLOCK_LEN-cb))
```

<a id="sym-1519209"></a>

## radaudio_neon_distribute_bitflag_coefficients_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 804 · function

```
void radaudio_neon_distribute_bitflag_coefficients_multiple16(S8 * quantized_coeff,int num_coeff,U8 * nonzero_flagbits,S8 * nonzero_coeffs,int * pcur_nonzero_coeffs)
```

AST · строки 804–825

```
806 Объявляет — SINTa cur_nonzero_coeffs = *pcur_nonzero_coeffs;
808 Цикл — for (int i=0; i < num_coeff; i += 8)
810   Объявляет — U8 flags = *nonzero_flagbits++;
813   Объявляет — SINTa advance = s_popcnt_table[flags];
814   Объявляет — int8x8_t shuffles = vld1_s8(s_shuffle_table[flags]);
815   Объявляет — int8x8_t nzcoeffs = vld1_s8(&nonzero_coeffs[cur_nonzero_coeffs]);
818   Объявляет — int8x8_t distributed_coeffs = vtbl1_s8(nzcoeffs, shuffles);
821   Вызывает vst1_s8(&quantized_coeff[i], distributed_coeffs)
822   Обновляет cur_nonzero_coeffs операцией += с advance
824 Записывает в *pcur_nonzero_coeffs значение (int)cur_nonzero_coeffs
```

<a id="sym-1519210"></a>

## radaudio_neon_count_bytes_below_value_sentinel16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.c, строка 827 · function

```
int radaudio_neon_count_bytes_below_value_sentinel16(U8 * data,int num_bytes,U8 threshold)
```

AST · строки 827–850

```
829 Объявляет — int num=0;
830 Объявляет — int padded_size = (num_bytes+15) & ~15;
831 Вызывает RR_PUT64_NATIVE(&data[num_bytes+0], 0xffffffffffffffffull)
832 Вызывает RR_PUT64_NATIVE(&data[num_bytes+8], 0xffffffffffffffffull)
834 Объявляет — uint8x16_t threshold_vec = vdupq_n_u8(threshold);
835 Объявляет — int max_in_group = 255 * 16;
836 Цикл — for (int base=0; base < padded_size; base += max_in_group)
837   Объявляет — int group_end = RR_MIN(base + max_in_group, padded_size);
838   Объявляет — uint8x16_t accum = vdupq_n_u8(0);
841   Цикл — for (int i=base; i < group_end; i += 16)
842     Объявляет — uint8x16_t values = vld1q_u8(&data[i]);
843     Объявляет — uint8x16_t is_below = vcltq_u8(values, threshold_vec);
844     Записывает в accum значение vsubq_u8(accum, is_below)
847   Обновляет num операцией += с vaddlvq_u8(accum)
849 Возвращает num
```

<a id="sym-1519211"></a>

## radaudio_neon_expand_coefficients_excess_read15

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 27 · prototype

```
rrbool radaudio_neon_expand_coefficients_excess_read15(S8 * nonzero_coefficients,int num_nonzero,S8 * big_coeff,S8 * big_limit)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519192)

<a id="sym-1519212"></a>

## radaudio_neon_compute_band_energy_multiple4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 28 · prototype

```
void radaudio_neon_compute_band_energy_multiple4(F32 * band_energy,int num_bands,int band_exponent[],U16 fine_energy[],F32 band_scale_decode[])
```

[Разбор связанной реализации](symbols-1520.md#sym-1519193)

<a id="sym-1519213"></a>

## radaudio_neon_compute_subband_energy_skip12_excess_read7

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 29 · prototype

```
void radaudio_neon_compute_subband_energy_skip12_excess_read7(F32 * subband_energy,const F32 * band_energy,int num_bands,int * num_subbands_for_band,U16 * quantized_subbands)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519197)

<a id="sym-1519214"></a>

## radaudio_neon_compute_windowed_sum_multiple8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 30 · prototype

```
void radaudio_neon_compute_windowed_sum_multiple8(float * output,int n,const float * fwd_data,const S16 * rev_data,float rev_scale,const float * window)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519198)

<a id="sym-1519215"></a>

## radaudio_neon_unpack_nibbles_read_sentinel16_write_multiple32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 31 · prototype

```
void radaudio_neon_unpack_nibbles_read_sentinel16_write_multiple32(S8 * unpacked,U8 * packed,int num_packed,U64 default_nibbles)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519199)

<a id="sym-1519216"></a>

## radaudio_neon_count_set_bits_read_multiple8_sentinel8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 32 · prototype

```
int radaudio_neon_count_set_bits_read_multiple8_sentinel8(U8 * data,int num_bytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519200)

<a id="sym-1519217"></a>

## radaudio_neon_save_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 33 · prototype

```
float radaudio_neon_save_samples(S16 * buffer,const float * data,int num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519201)

<a id="sym-1519218"></a>

## radaudio_neon_dequantize_long_block_replace_0_with_random_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 34 · prototype

```
void radaudio_neon_dequantize_long_block_replace_0_with_random_8x8_Nx16(F32 * coeffs,S8 * quantized_coeff,F32 * subband_energy,int num_subbands,U32 rand_state[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1519219"></a>

## radaudio_neon_dequantize_short_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 35 · prototype

```
void radaudio_neon_dequantize_short_block(float * coeffs,S8 * quantized_coeff,float * band_energy,int num_bands,int * num_coeffs_for_band)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519208)

<a id="sym-1519220"></a>

## radaudio_neon_distribute_bitflag_coefficients_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 36 · prototype

```
void radaudio_neon_distribute_bitflag_coefficients_multiple16(S8 * quantized_coeff,int num_coeff,U8 * nonzero_flagbits,S8 * nonzero_coeffs,int * pcur_nonzero_coeffs)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519209)

<a id="sym-1519221"></a>

## radaudio_neon_count_bytes_below_value_sentinel16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_neon.h, строка 37 · prototype

```
int radaudio_neon_count_bytes_below_value_sentinel16(U8 * data,int num_bytes,U8 threshold)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519210)

<a id="sym-1519222"></a>

## radaudio_dummy_decode_sse2

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 17 · function

```
int radaudio_dummy_decode_sse2(void)
```

AST · строки 17–17

```
17 Возвращает 0
```

<a id="sym-1519223"></a>

## radaudio_sse2_unpack_nibbles_read_sentinel16_write_multiple32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 35 · function

```
void radaudio_sse2_unpack_nibbles_read_sentinel16_write_multiple32(S8 * unpacked,U8 * packed,int num_packed,U64 default_nibbles)
```

AST · строки 35–54

```
37 Объявляет — int8x16 nibble_mask = _mm_set1_epi8(0x0f);
38 Объявляет — int padded_size = (num_packed + 15) & ~15;
40 Вызывает RR_PUT64_NATIVE(&packed[num_packed+0], default_nibbles)
41 Вызывает RR_PUT64_NATIVE(&packed[num_packed+8], default_nibbles)
43 Цикл — for (int i=0; i < padded_size; i += 16)
45   Объявляет — int8x16 value = _mm_loadu_si128((int8x16 *) &packed[i]);
47   Объявляет — int8x16 lo_nibble = _mm_and_si128( value , nibble_mask);
48   Объявляет — int8x16 hi_nibble = _mm_and_si128(_mm_srli_epi16(value,4) , nibble_mask);
50   Вызывает _mm_storeu_si128((int8x16*) &unpacked[i*2+ 0], _mm_unpacklo_epi8(lo_nibble, hi_nibble))
51   Вызывает _mm_storeu_si128((int8x16*) &unpacked[i*2+16], _mm_unpackhi_epi8(lo_nibble, hi_nibble))
53 Завершает вызов без значения
```

<a id="sym-1519224"></a>

## radaudio_sse2_expand_coefficients_excess_read15

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 56 · function

```
rrbool radaudio_sse2_expand_coefficients_excess_read15(S8 * nonzero_coefficients,int num_nonzero,S8 * big_coeff,S8 * big_limit)
```

AST · строки 56–88

```
58 Объявляет — int8x16 zero = _mm_setzero_si128();
59 Объявляет — int8x16 eight = _mm_set1_epi8(8);
61 Объявляет — int padded_size = (num_nonzero + 15) & ~15;
62 Цикл — for (int i=0; i < padded_size; i += 16)
65   Объявляет — int8x16 coeff = _mm_loadu_si128((int8x16 *) &nonzero_coefficients[i]);
66   Объявляет — int8x16 is_zero = _mm_cmpeq_epi8(coeff, zero);
67   Объявляет — U32 result = _mm_movemask_epi8(is_zero);
70   Вызывает _mm_storeu_si128((int8x16 *) &nonzero_coefficients[i], _mm_sub_epi8(coeff, eight))
72   Если (result != 0)
73     Тело цикла — do
74       Объявляет — SINTa k = rrCtz32(result);
75       Записывает в result значение rrClearLowestSetBit32(result)
76       Записывает в nonzero_coefficients[i+k] значение *big_coeff++
73     Условие продолжения — (result)
78     Если (big_coeff > big_limit)
79       Возвращает 0
87 Возвращает 1
```

<a id="sym-1519225"></a>

## radaudio_sse2_compute_band_energy_multiple4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 90 · function

```
void radaudio_sse2_compute_band_energy_multiple4(F32 * band_energy,int num_bands,int band_exponent[],U16 fine_energy[],F32 band_scale_decode[])
```

AST · строки 90–126

```
93 Цикл — for (int j=0; j < num_bands; j += 4)
94   Объявляет — int16x8 qe_raw = _mm_loadl_epi64((int16x8*) &fine_energy[j]);
97   Объявляет — int32x4 qe = _mm_unpacklo_epi16(qe_raw, _mm_setzero_si128());
100   Объявляет — float4 pe = _mm_mul_ps(_mm_cvtepi32_ps(qe), _mm_set1_ps(1.0f / (1 << MAX_FINE_ENERGY_BITS)));
103   Объявляет — float4 fe_1 = _mm_add_ps(_mm_mul_ps(pe , _mm_set1_ps(0.34375f)), _mm_set1_ps(0.65625f));
104   Объявляет — float4 fe = _mm_add_ps(_mm_mul_ps(pe , fe_1 ), _mm_set1_ps(1.0f ));
106   Объявляет — int32x4 bandexp = _mm_loadu_si128((int32x4*) &band_exponent[j]);
110   Объявляет — int32x4 biased = _mm_add_epi32(bandexp, _mm_set1_epi32(16+127));
113   Объявляет — int32x4 exp_float = _mm_slli_epi32(biased, 23);
116   Объявляет — int32x4 is_none = _mm_cmpeq_epi32(bandexp, _mm_set1_epi32(BAND_EXPONENT_NONE));
119   Объявляет — float4 ce = ps(_mm_andnot_si128(is_none, exp_float));
122   Объявляет — float4 band_energy_decoded = _mm_mul_ps(_mm_mul_ps(fe, ce), _mm_loadu_ps(&band_scale_decode[j]));
124   Вызывает _mm_storeu_ps(&band_energy[j], band_energy_decoded)
```

<a id="sym-1519226"></a>

## float4_reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 128 · function

```
RADFORCEINLINE float4 float4_reverse(float4 v)
```

AST · строки 128–131

```
130 Возвращает _mm_shuffle_ps_mine(v, MY_SHUFFLE(3,2,1,0))
```

<a id="sym-1519227"></a>

## float4_load_rev

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 133 · function

```
RADFORCEINLINE float4 float4_load_rev(const float * data)
```

AST · строки 133–136

```
135 Возвращает float4_reverse(_mm_loadu_ps(data))
```

<a id="sym-1519228"></a>

## load_8int16_scaled

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 138 · function

```
RADFORCEINLINE void load_8int16_scaled(float4 * data_r0,float4 * data_r1,const S16 * data,float4 scale)
```

AST · строки 138–146

```
140 Объявляет — int16x8 data_ri = _mm_loadu_si128((int16x8 *) data);
142 Объявляет — int32x4 data_r0i = _mm_unpacklo_epi16(_mm_setzero_si128(), data_ri);
143 Объявляет — int32x4 data_r1i = _mm_unpackhi_epi16(_mm_setzero_si128(), data_ri);
144 Записывает в *data_r0 значение _mm_mul_ps(scale, _mm_cvtepi32_ps(data_r0i))
145 Записывает в *data_r1 значение _mm_mul_ps(scale, _mm_cvtepi32_ps(data_r1i))
```

<a id="sym-1519229"></a>

## radaudio_sse2_compute_windowed_sum_multiple8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 149 · function

```
void radaudio_sse2_compute_windowed_sum_multiple8(float * output,int n,const float * fwd_data,const S16 * rev_data,float rev_scale,const float * window)
```

AST · строки 149–202

```
153 Объявляет — float4 scale = _mm_set1_ps(rev_scale / 65536.0f);
154 Объявляет — SINTa N2 = n >> 1;
157 Цикл — for (SINTa i = 0; i < N2; i += 8)
159   Объявляет — float4 data_r0, data_r1;
160   Вызывает load_8int16_scaled(&data_r0, &data_r1, rev_data + i, scale)
163   Объявляет — float4 data_f0 = float4_load_rev(fwd_data+N2 - i - 4);
164   Объявляет — float4 data_f1 = float4_load_rev(fwd_data+N2 - i - 8);
167   Объявляет — float4 win_r0 = float4_load_rev(window+n - i - 4);
168   Объявляет — float4 win_r1 = float4_load_rev(window+n - i - 8);
169   Объявляет — float4 win_f0 = _mm_loadu_ps(window + i);
170   Объявляет — float4 win_f1 = _mm_loadu_ps(window + i + 4);
173   Объявляет — float4 sum0 = _mm_sub_ps(_mm_mul_ps(data_r0, win_r0), _mm_mul_ps(data_f0, win_f0));
174   Объявляет — float4 sum1 = _mm_sub_ps(_mm_mul_ps(data_r1, win_r1), _mm_mul_ps(data_f1, win_f1));
175   Вызывает _mm_storeu_ps(output+i , sum0)
176   Вызывает _mm_storeu_ps(output+i+4, sum1)
180 Цикл — for (SINTa i = 0; i < N2; i += 8)
183   Объявляет — float4 data_r0, data_r1;
184   Вызывает load_8int16_scaled(&data_r1, &data_r0, rev_data+N2 - i - 8, scale)
187   Объявляет — float4 data_f0 = _mm_loadu_ps(fwd_data + i);
188   Объявляет — float4 data_f1 = _mm_loadu_ps(fwd_data + i + 4);
191   Объявляет — float4 win_r0 = _mm_loadu_ps(window+N2 - i - 4);
192   Объявляет — float4 win_r1 = _mm_loadu_ps(window+N2 - i - 8);
193   Объявляет — float4 win_f0 = _mm_loadu_ps(window+N2 + i);
194   Объявляет — float4 win_f1 = _mm_loadu_ps(window+N2 + i + 4);
197   Объявляет — float4 sum0 = _mm_add_ps(float4_reverse(_mm_mul_ps(data_r0, win_r0)), _mm_mul_ps(data_f0, win_f0));
198   Объявляет — float4 sum1 = _mm_add_ps(float4_reverse(_mm_mul_ps(data_r1, win_r1)), _mm_mul_ps(data_f1, win_f1));
199   Вызывает _mm_storeu_ps(output+N2+i , sum0)
200   Вызывает _mm_storeu_ps(output+N2+i+4, sum1)
```

<a id="sym-1519230"></a>

## radaudio_sse2_count_bytes_below_value_sentinel16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 204 · function

```
int radaudio_sse2_count_bytes_below_value_sentinel16(U8 * data,int num_bytes,U8 threshold)
```

AST · строки 204–230

```
206 Объявляет — int num=0;
207 Объявляет — int padded_size = (num_bytes+15) & ~15;
208 Вызывает RR_PUT64_NATIVE(&data[num_bytes+0], 0xffffffffffffffffull)
209 Вызывает RR_PUT64_NATIVE(&data[num_bytes+8], 0xffffffffffffffffull)
211 Объявляет — int8x16 neg128 = _mm_set1_epi8(-128);
212 Объявляет — int8x16 threshold_signed = _mm_set1_epi8((int) threshold-128);
213 Объявляет — int max_in_group = 255 * 16;
214 Цикл — for (int base=0; base < padded_size; base += max_in_group)
215   Объявляет — int group_end = RR_MIN(base + max_in_group, padded_size);
216   Объявляет — int8x16 accum = _mm_setzero_si128();
219   Цикл — for (int i=base; i < group_end; i += 16)
220     Объявляет — int8x16 values = _mm_loadu_si128((int8x16 *) &data[i]);
221     Объявляет — int8x16 is_below = _mm_cmplt_epi8(_mm_add_epi8(values, neg128), threshold_signed);
222     Записывает в accum значение _mm_sub_epi8(accum, is_below)
225   Объявляет — int32x4 subtotals = _mm_sad_epu8(accum, _mm_setzero_si128());
227   Обновляет num операцией += с _mm_cvtsi128_si32(subtotals) + _mm_extract_epi16(subtotals, 4)
229 Возвращает num
```

<a id="sym-1519231"></a>

## radaudio_sse2_find_next_coarse_run_excess16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.c, строка 232 · function

```
U8 * radaudio_sse2_find_next_coarse_run_excess16(U8 * cur,U8 * end)
```

AST · строки 232–252

```
234 Объявляет — int8x16 lower_bound = _mm_set1_epi8(COARSE_RUNLEN_THRESHOLD);
235 Объявляет — int8x16 upper_bound = _mm_set1_epi8((S8)(U8)(MAX_RUNLEN - 1));
236 Цикл с условием — while (cur < end)
237   Объявляет — int8x16 bytes = _mm_loadu_si128((int8x16 *) cur);
238   Обновляет cur операцией += с 16
241   Объявляет — int8x16 clamped = _mm_min_epu8(_mm_max_epu8(bytes, lower_bound), upper_bound);
244   Объявляет — int8x16 in_range = _mm_cmpeq_epi8(bytes, clamped);
245   Объявляет — int mask = _mm_movemask_epi8(in_range);
246   Если (mask != 0)
247     Возвращает (cur - 16) + rrCtz32(mask)
251 Возвращает cur
```

<a id="sym-1519232"></a>

## radaudio_sse2_compute_windowed_sum_multiple8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 24 · prototype

```
void radaudio_sse2_compute_windowed_sum_multiple8(float * output,int n,const float * fwd_data,const S16 * rev_data,float rev_scale,const float * window)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519229)

<a id="sym-1519233"></a>

## radaudio_sse2_compute_band_energy_multiple4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 25 · prototype

```
void radaudio_sse2_compute_band_energy_multiple4(F32 * band_energy,int num_bands,int band_exponent[],U16 fine_energy[],F32 band_scale_decode[])
```

[Разбор связанной реализации](symbols-1520.md#sym-1519225)

<a id="sym-1519234"></a>

## radaudio_sse2_count_bytes_below_value_sentinel16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 26 · prototype

```
int radaudio_sse2_count_bytes_below_value_sentinel16(U8 * data,int num_bytes,U8 threshold)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519230)

<a id="sym-1519235"></a>

## radaudio_sse2_unpack_nibbles_read_sentinel16_write_multiple32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 27 · prototype

```
void radaudio_sse2_unpack_nibbles_read_sentinel16_write_multiple32(S8 * unpacked,U8 * packed,int num_packed,U64 default_nibbles)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519223)

<a id="sym-1519236"></a>

## radaudio_sse2_expand_coefficients_excess_read15

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 28 · prototype

```
rrbool radaudio_sse2_expand_coefficients_excess_read15(S8 * nonzero_coefficients,int num_nonzero,S8 * big_coeff,S8 * big_limit)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519224)

<a id="sym-1519237"></a>

## radaudio_sse2_save_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 29 · prototype

```
float radaudio_sse2_save_samples(S16 * buffer,const float * data,int num)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519254)

<a id="sym-1519238"></a>

## radaudio_sse2_find_next_coarse_run_excess16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse2.h, строка 30 · prototype

```
U8 * radaudio_sse2_find_next_coarse_run_excess16(U8 * cur,U8 * end)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519231)

<a id="sym-1519239"></a>

## radaudio_dummy_decode_sse4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 27 · function

```
int radaudio_dummy_decode_sse4(void)
```

AST · строки 27–27

```
27 Возвращает 0
```

<a id="sym-1519240"></a>

## store_lo32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 53 · function

```
void store_lo32(void * dest,__m128i bytes)
```

AST · строки 53–56

```
55 Записывает в *(int *)dest значение _mm_cvtsi128_si32(bytes)
```

<a id="sym-1519241"></a>

## store_lo64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 58 · function

```
void store_lo64(void * dest,__m128i bytes)
```

AST · строки 58–61

```
60 Вызывает _mm_storel_epi64((__m128i*)dest, bytes)
```

<a id="sym-1519242"></a>

## radaudio_ssse3_distribute_bitflag_coefficients_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 63 · function

```
void radaudio_ssse3_distribute_bitflag_coefficients_multiple16(radaudio_cpu_features cpu,S8 * quantized_coeff,int num_coeff,U8 * nonzero_flagbits,S8 * nonzero_coeffs,int * pcur_nonzero_coeffs)
```

AST · строки 63–87

```
68 Объявляет — SINTa cur_nonzero_coeffs = *pcur_nonzero_coeffs;
70 Цикл — for (int i=0; i < num_coeff; i += 8)
72   Объявляет — U8 flags = *nonzero_flagbits++;
75   Объявляет — SINTa advance = s_popcnt_table[flags];
76   Объявляет — int16x8 shuffles = _mm_loadl_epi64((const int16x8*) s_shuffle_table[flags]);
77   Объявляет — int16x8 nzcoeffs = _mm_loadl_epi64((const int16x8*) &nonzero_coeffs[cur_nonzero_coeffs]);
80   Объявляет — int16x8 distributed_coeffs = _mm_shuffle_epi8(nzcoeffs, shuffles);
83   Вызывает store_lo64(&quantized_coeff[i], distributed_coeffs)
84   Обновляет cur_nonzero_coeffs операцией += с advance
86 Записывает в *pcur_nonzero_coeffs значение (int)cur_nonzero_coeffs
```

<a id="sym-1519243"></a>

## radaudio_sse4_randomize_long_block_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 90 · function

```
void radaudio_sse4_randomize_long_block_8x8_Nx16(S8 * quantized_coeff,U32 rand_state_array[4],int num_subbands)
```

AST · строки 90–136

```
92 Объявляет — int8x16 randtab = _mm_setr_epi8(-1,1, -2,2, -3,3, -4,4, -5,5, -6,6, -7,7, -8,8 );
93 Объявляет — int32x4 rand_state = _mm_load_si128((int32x4*) rand_state_array);
94 Объявляет — const int8x16 nibble_mask = _mm_set1_epi8(0x0f);
95 Объявляет — const int32x4 lcg_mul = _mm_set1_epi32(LCG_MUL);
96 Объявляет — const int32x4 lcg_add = _mm_set1_epi32(LCG_ADD);
97 Объявляет — const int32x4 lcg_mul_partial = _mm_setr_epi32(LCG_MUL, LCG_MUL, 1, 1);
98 Объявляет — const int32x4 lcg_add_partial = _mm_setr_epi32(LCG_ADD, LCG_ADD, 0, 0);
100 Объявляет — int cb = 0;
101 Объявляет — int j=0;
102 Цикл — for (; j < 8; ++j)
103   Если (RR_GET64_NATIVE(&quantized_coeff[cb+0]) == 0)
105     Объявляет — int8x16 rbits = _mm_and_si128(_mm_srli_epi16(rand_state, 4), nibble_mask);
108     Объявляет — int8x16 values = _mm_shuffle_epi8(randtab, rbits);
111     Вызывает store_lo64(&quantized_coeff[cb], values)
114     Записывает в rand_state значение _mm_add_epi32(_mm_mullo_epi32(rand_state, lcg_mul_partial), lcg_add_partial)
116   Обновляет cb операцией += с 8
119 Цикл — for (; j < num_subbands; ++j)
120   Если ((RR_GET64_NATIVE(&quantized_coeff[cb+0]) | RR_GET64_NATIVE(&quantized_coeff[cb+8])) == 0)
122     Объявляет — int8x16 rbits = _mm_and_si128(_mm_srli_epi16(rand_state, 4), nibble_mask);
125     Объявляет — int8x16 values = _mm_shuffle_epi8(randtab, rbits);
128     Вызывает _mm_storeu_si128((int8x16*) &quantized_coeff[cb], values)
131     Записывает в rand_state значение _mm_add_epi32(_mm_mullo_epi32(rand_state, lcg_mul), lcg_add)
134   Обновляет cb операцией += с 16
```

<a id="sym-1519244"></a>

## radaudio_sse4_compute_subband_energy_skip12_excess_read7

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 138 · function

```
void radaudio_sse4_compute_subband_energy_skip12_excess_read7(F32 * subband_energy,const F32 * band_energy,int num_bands,int * num_subbands_for_band,U16 * quantized_subbands)
```

Текст тела в диапазоне Ctags · строки 138–321

```
140 Строка реализации — static RAD_ALIGN(U16, subband_mask[9][8], 16) =
142 Строка реализации — { 0 },
143 Строка реализации — { 0xffff, },
144 Строка реализации — { 0xffff, 0xffff, },
145 Строка реализации — { 0xffff, 0xffff, 0xffff, },
146 Строка реализации — { 0xffff, 0xffff, 0xffff, 0xffff, },
147 Строка реализации — { 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, },
148 Строка реализации — { 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, },
149 Строка реализации — { 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, },
150 Строка реализации — { 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff, 0xffff },
153 Строка реализации — int start = 12;
154 Строка реализации — int j = 12;
159 Цикл — for (; j+3 < num_bands && num_subbands_for_band[j+3] == 2; j += 4) {
160 Строка реализации — rrAssert(num_subbands_for_band[j] == 2 && num_subbands_for_band[j+1] == 2 && num_subbands_for_band[j+2] == 2);
163 Строка реализации — int16x8 qsub = _mm_loadu_si128((int16x8*) &quantized_subbands[start]);
166 Строка реализации — int32x4 total = _mm_madd_epi16(qsub, qsub);
169 Строка реализации — float4 band_scale = _mm_div_ps(_mm_loadu_ps(&band_energy[j]), _mm_sqrt_ps(_mm_cvtepi32_ps(total)));
171 Строка реализации — float4 subbandq_lo = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(qsub));
172 Строка реализации — float4 subbandq_hi = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(_mm_shuffle_epi32(qsub, MY_SHUFFLE(2,3,0,1))));
174 Строка реализации — float4 subband_lo = _mm_mul_ps(subbandq_lo, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(0,0,1,1)));
175 Строка реализации — float4 subband_hi = _mm_mul_ps(subbandq_hi, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(2,2,3,3)));
177 Строка реализации — _mm_storeu_ps(&subband_energy[start+0], subband_lo);
178 Строка реализации — _mm_storeu_ps(&subband_energy[start+4], subband_hi);
180 Строка реализации — start += 8;
184 Цикл — for (; j+1 < num_bands && num_subbands_for_band[j+1] == 2; j += 2) {
185 Строка реализации — rrAssert(num_subbands_for_band[j] == 2);
188 Строка реализации — int16x8 qsub = _mm_loadl_epi64((int16x8*) &quantized_subbands[start]);
191 Строка реализации — int32x4 total = _mm_madd_epi16(qsub, qsub);
194 Строка реализации — float4 band_scale = _mm_div_ps(_mm_loadu_ps(&band_energy[j]), _mm_sqrt_ps(_mm_cvtepi32_ps(total)));
196 Строка реализации — float4 subbandq_lo = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(qsub));
197 Строка реализации — float4 subband_lo = _mm_mul_ps(subbandq_lo, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(0,0,1,1)));
198 Строка реализации — _mm_storeu_ps(&subband_energy[start], subband_lo);
200 Строка реализации — start += 4;
204 Цикл — for (; j < num_bands && num_subbands_for_band[j] <= 4; ++j) {
205 Строка реализации — int num = num_subbands_for_band[j];
207 Строка реализации — int16x8 mask = _mm_load_si128((int16x8 *) &subband_mask[num][0]);
210 Строка реализации — int16x8 qsub = _mm_and_si128(mask, _mm_loadl_epi64((int16x8*) &quantized_subbands[start]));
213 Строка реализации — int32x4 pairsum = _mm_madd_epi16(qsub, qsub);
216 Строка реализации — int32x4 total = _mm_add_epi32(pairsum, _mm_shuffle_epi32(pairsum, MY_SHUFFLE(1,0,3,2)));
219 Строка реализации — float4 band_scale = _mm_div_ps(_mm_load_ss(&band_energy[j]), _mm_sqrt_ps(_mm_cvtepi32_ps(total)));
221 Строка реализации — float4 subbandq_lo = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(qsub));
222 Строка реализации — float4 subband_lo = _mm_mul_ps(subbandq_lo, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(0,0,0,0)));
225 Строка реализации — _mm_storeu_ps(&subband_energy[start], subband_lo);
227 Строка реализации — start += num;
231 Цикл — for (; j < num_bands && num_subbands_for_band[j] <= 8; ++j) {
232 Строка реализации — int num = num_subbands_for_band[j];
234 Строка реализации — int16x8 mask = _mm_load_si128((int16x8 *) &subband_mask[num][0]);
237 Строка реализации — int16x8 qsub = _mm_and_si128(mask, _mm_loadu_si128((int16x8*) &quantized_subbands[start]));
240 Строка реализации — int32x4 pairsum = _mm_madd_epi16(qsub, qsub);
243 Строка реализации — int32x4 quadsum = _mm_add_epi32(pairsum, _mm_shuffle_epi32(pairsum, MY_SHUFFLE(1,0,3,2)));
246 Строка реализации — int32x4 total = _mm_add_epi32(quadsum, _mm_shuffle_epi32(quadsum, MY_SHUFFLE(2,3,0,1)));
249 Строка реализации — float4 band_scale = _mm_div_ps(_mm_load_ss(&band_energy[j]), _mm_sqrt_ps(_mm_cvtepi32_ps(total)));
251 Строка реализации — float4 subbandq_lo = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(qsub));
252 Строка реализации — float4 subbandq_hi = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(_mm_shuffle_epi32(qsub, MY_SHUFFLE(2,3,0,1))));
253 Строка реализации — float4 subband_lo = _mm_mul_ps(subbandq_lo, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(0,0,0,0)));
254 Строка реализации — float4 subband_hi = _mm_mul_ps(subbandq_hi, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(0,0,0,0)));
257 Строка реализации — _mm_storeu_ps(&subband_energy[start+0], subband_lo);
258 Строка реализации — _mm_storeu_ps(&subband_energy[start+4], subband_hi);
260 Строка реализации — start += num;
264 Цикл — for (; j < num_bands && num_subbands_for_band[j] >= 9 && num_subbands_for_band[j] <= 16; ++j) {
265 Строка реализации — int num = num_subbands_for_band[j];
267 Строка реализации — int16x8 mask = _mm_load_si128((int16x8 *) &subband_mask[num-8][0]);
270 Строка реализации — int16x8 qsub0 =                     _mm_loadu_si128((int16x8*) &quantized_subbands[start+0]);
271 Строка реализации — int16x8 qsub1 = _mm_and_si128(mask, _mm_loadu_si128((int16x8*) &quantized_subbands[start+8]));
274 Строка реализации — int32x4 pairsum0 = _mm_madd_epi16(qsub0, qsub0);
275 Строка реализации — int32x4 pairsum1 = _mm_madd_epi16(qsub1, qsub1);
278 Строка реализации — int32x4 quadsum = _mm_add_epi32(pairsum0, pairsum1);
281 Строка реализации — int32x4 octsum = _mm_add_epi32(quadsum, _mm_shuffle_epi32(quadsum, MY_SHUFFLE(1,0,3,2)));
284 Строка реализации — int32x4 total = _mm_add_epi32(octsum, _mm_shuffle_epi32(octsum, MY_SHUFFLE(2,3,0,1)));
287 Строка реализации — float4 band_scale = _mm_div_ps(_mm_set1_ps(band_energy[j]), _mm_sqrt_ps(_mm_cvtepi32_ps(total)));
289 Строка реализации — float4 subbandq0 = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(qsub0));
290 Строка реализации — float4 subbandq1 = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(_mm_shuffle_epi32(qsub0, MY_SHUFFLE(2,3,0,1))));
291 Строка реализации — float4 subbandq2 = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(qsub1));
292 Строка реализации — float4 subbandq3 = _mm_cvtepi32_ps(_mm_cvtepi16_epi32(_mm_shuffle_epi32(qsub1, MY_SHUFFLE(2,3,0,1))));
294 Строка реализации — float4 subband0 = _mm_mul_ps(subbandq0, band_scale);
295 Строка реализации — float4 subband1 = _mm_mul_ps(subbandq1, band_scale);
296 Строка реализации — float4 subband2 = _mm_mul_ps(subbandq2, band_scale);
297 Строка реализации — float4 subband3 = _mm_mul_ps(subbandq3, band_scale);
300 Строка реализации — _mm_storeu_ps(&subband_energy[start+ 0], subband0);
301 Строка реализации — _mm_storeu_ps(&subband_energy[start+ 4], subband1);
302 Строка реализации — _mm_storeu_ps(&subband_energy[start+ 8], subband2);
303 Строка реализации — _mm_storeu_ps(&subband_energy[start+12], subband3);
305 Строка реализации — start += num;
309 Цикл — for (; j < num_bands; ++j) {
310 Строка реализации — int sum=0;
311 Строка реализации — int num = num_subbands_for_band[j];
312 Цикл — for (int i=0; i < num; ++i)
313 Строка реализации — sum += (quantized_subbands[start+i] * quantized_subbands[start+i]);
315 Строка реализации — F32 scale = band_energy[j] / sqrtf((F32) sum);
316 Цикл — for (int i=0; i < num; ++i) {
317 Строка реализации — subband_energy[start+i] = scale * quantized_subbands[start+i];
319 Строка реализации — start += num;
```

<a id="sym-1519245"></a>

## subband8_sum_squares

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 326 · function

```
RADFORCEINLINE int32x4 subband8_sum_squares(int8x16 coeff_8)
```

AST · строки 326–341

```
329 Объявляет — int8x16 abscoeff_8 = _mm_abs_epi8(coeff_8);
332 Объявляет — int16x8 pair_sums16 = _mm_maddubs_epi16(abscoeff_8, abscoeff_8);
335 Объявляет — int32x4 quad_sums = _mm_madd_epi16(pair_sums16, _mm_set1_epi16(1));
338 Объявляет — int32x4 full_sums = _mm_add_epi32(quad_sums, _mm_shuffle_epi32(quad_sums, MY_SHUFFLE(1,0,3,2)));
340 Возвращает full_sums
```

<a id="sym-1519246"></a>

## subband16_sum_squares

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 344 · function

```
RADFORCEINLINE int32x4 subband16_sum_squares(int8x16 coeff_8)
```

AST · строки 344–353

```
347 Объявляет — int32x4 oct_sums = subband8_sum_squares(coeff_8);
350 Объявляет — int32x4 full_sums = _mm_add_epi32(oct_sums, _mm_shuffle_epi32(oct_sums, MY_SHUFFLE(2,3,0,1)));
352 Возвращает full_sums
```

<a id="sym-1519247"></a>

## subband_normalization_factor

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 356 · function

```
RADFORCEINLINE float4 subband_normalization_factor(float * energy_ptr,float4 sum_of_squares)
```

AST · строки 356–374

```
369 Объявляет — float4 energy = _mm_load_ss(energy_ptr);
370 Объявляет — float4 scale_factor = _mm_div_ss(energy, _mm_sqrt_ss(sum_of_squares));
373 Возвращает _mm_shuffle_ps_mine(scale_factor, MY_SHUFFLE(0,0,0,0))
```

<a id="sym-1519248"></a>

## subband8_output

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 377 · function

```
RADFORCEINLINE void subband8_output(float * coeffs,int8x16 coeff_8,float4 scale)
```

AST · строки 377–390

```
379 Объявляет — int32x4 unpacked_set0_i = _mm_cvtepi8_epi32(coeff_8);
380 Объявляет — int32x4 unpacked_set1_i = _mm_cvtepi8_epi32(_mm_srli_epi64(coeff_8, 32));
382 Объявляет — float4 unpacked_set0 = _mm_cvtepi32_ps(unpacked_set0_i);
383 Объявляет — float4 unpacked_set1 = _mm_cvtepi32_ps(unpacked_set1_i);
385 Объявляет — float4 unquantized_set0 = _mm_mul_ps(unpacked_set0, scale);
386 Объявляет — float4 unquantized_set1 = _mm_mul_ps(unpacked_set1, scale);
388 Вызывает _mm_storeu_ps(coeffs+0, unquantized_set0)
389 Вызывает _mm_storeu_ps(coeffs+4, unquantized_set1)
```

<a id="sym-1519249"></a>

## subband16_output

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 393 · function

```
RADFORCEINLINE void subband16_output(float * coeffs,int8x16 coeff_8,float4 scale)
```

AST · строки 393–397

```
395 Вызывает subband8_output(coeffs+0, coeff_8, scale)
396 Вызывает subband8_output(coeffs+8, _mm_shuffle_epi32(coeff_8, MY_SHUFFLE(2,3,0,1)), scale)
```

<a id="sym-1519250"></a>

## radaudio_sse4_dequantize_long_block_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 399 · function

```
void radaudio_sse4_dequantize_long_block_8x8_Nx16(float * coeffs,S8 * quantized_coeff,float * subband_energy,int num_subbands)
```

AST · строки 399–445

```
401 Объявляет — int cb=0;
404 Объявляет — int j;
405 Цикл — for (j=0; j < 8; ++j)
412   Объявляет — int8x16 coeff_8 = _mm_loadl_epi64((int8x16 *) &quantized_coeff[cb]);
414   Объявляет — int32x4 oct_sums = subband8_sum_squares(coeff_8);
415   Объявляет — float4 oct_sum_float = _mm_cvtepi32_ps(oct_sums);
416   Объявляет — float4 subband_scale = subband_normalization_factor(&subband_energy[j], oct_sum_float);
418   Вызывает subband8_output(coeffs+cb, coeff_8, subband_scale)
420   Обновляет cb операцией += с 8
426 Цикл — for (; j < num_subbands; ++j)
433   Объявляет — int8x16 coeff_8 = _mm_loadu_si128((int8x16 *) &quantized_coeff[cb]);
435   Объявляет — int32x4 full_sums = subband16_sum_squares(coeff_8);
436   Объявляет — float4 full_sum_float = _mm_cvtepi32_ps(full_sums);
437   Объявляет — float4 subband_scale = subband_normalization_factor(&subband_energy[j], full_sum_float);
439   Вызывает subband16_output(coeffs+cb, coeff_8, subband_scale)
441   Обновляет cb операцией += с 16
444 Вызывает memset(&coeffs[cb], 0, 4*(RADAUDIO_LONG_BLOCK_LEN-cb))
```

<a id="sym-1519251"></a>

## radaudio_sse4_dequantize_long_block_replace_0_with_random_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 447 · function

```
void radaudio_sse4_dequantize_long_block_replace_0_with_random_8x8_Nx16(F32 * coeffs,S8 * quantized_coeff,F32 * subband_energy,int num_subbands,U32 rand_state_array[4])
```

AST · строки 447–539

```
449 Объявляет — int j,cb;
451 Объявляет — int8x16 randtab = _mm_setr_epi8(-1,1, -2,2, -3,3, -4,4, -5,5, -6,6, -7,7, -8,8 );
453 Объявляет — int32x4 rand_state = _mm_loadu_si128((int32x4*) rand_state_array);
456 Объявляет — const int32x4 half_lcg_mul = _mm_setr_epi32(LCG_MUL,LCG_MUL,1,1);
457 Объявляет — const int32x4 half_lcg_add = _mm_setr_epi32(LCG_ADD,LCG_ADD,0,0);
458 Объявляет — const int8x16 nibble_mask = _mm_set1_epi8(0x0f);
461 Записывает в j значение 0
462 Записывает в cb значение 0
463 Цикл — for (; j < 8; ++j)
466   Объявляет — int8x16 coeff_8 = _mm_loadl_epi64((int8x16 *) &quantized_coeff[cb]);
469   Если (RR_GET64_NATIVE(&quantized_coeff[cb+0]) == 0)
471     Объявляет — int8x16 rbits = _mm_and_si128(_mm_srli_epi16(rand_state, 4), nibble_mask);
474     Записывает в coeff_8 значение _mm_shuffle_epi8(randtab, rbits)
477     Записывает в rand_state значение _mm_add_epi32(_mm_mullo_epi32(rand_state, half_lcg_mul), half_lcg_add)
484   Объявляет — int32x4 oct_sums = subband8_sum_squares(coeff_8);
485   Объявляет — float4 oct_sum_float = _mm_cvtepi32_ps(oct_sums);
486   Объявляет — float4 subband_scale = subband_normalization_factor(&subband_energy[j], oct_sum_float);
489   Вызывает subband8_output(coeffs+cb, coeff_8, subband_scale)
491   Обновляет cb операцией += с 8
496 Объявляет — const int32x4 lcg_mul = _mm_set1_epi32(LCG_MUL);
497 Объявляет — const int32x4 lcg_add = _mm_set1_epi32(LCG_ADD);
499 Цикл — for (; j < num_subbands; ++j)
502   Объявляет — int8x16 coeff_8 = _mm_loadu_si128((int8x16 *) &quantized_coeff[cb]);
509   Если ((RR_GET64_NATIVE(&quantized_coeff[cb+0]) | RR_GET64_NATIVE(&quantized_coeff[cb+8])) == 0)
513     Объявляет — int8x16 rbits = _mm_and_si128(_mm_srli_epi16(rand_state, 4), nibble_mask);
516     Объявляет — int8x16 values = _mm_shuffle_epi8(randtab, rbits);
519     Записывает в coeff_8 значение values
522     Записывает в rand_state значение _mm_add_epi32(_mm_mullo_epi32(rand_state, lcg_mul), lcg_add)
528   Объявляет — int32x4 full_sums = subband16_sum_squares(coeff_8);
529   Объявляет — float4 full_sum_float = _mm_cvtepi32_ps(full_sums);
530   Объявляет — float4 subband_scale = subband_normalization_factor(&subband_energy[j], full_sum_float);
533   Вызывает subband16_output(coeffs+cb, coeff_8, subband_scale)
535   Обновляет cb операцией += с 16
538 Вызывает memset(&coeffs[cb], 0, 4*(RADAUDIO_LONG_BLOCK_LEN-cb))
```

<a id="sym-1519252"></a>

## radaudio_sse4_dequantize_short_block_sse4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 541 · function

```
void radaudio_sse4_dequantize_short_block_sse4(float * coeffs,S8 * quantized_coeff,float * band_energy,int num_bands,int * num_coeffs_for_band)
```

AST · строки 541–731

```
543 Объявляет — int cb=0;
544 Объявляет — int band=0;
562 Объявляет — int8x16 coeff16 = _mm_cvtepi8_epi32(_mm_loadu_si128((int8x16 *) &quantized_coeff[cb]));
563 Объявляет — float4 coeff4 = _mm_cvtepi32_ps(coeff16);
564 Объявляет — float4 unquantized_band4 = _mm_mul_ps(coeff4, _mm_loadu_ps(&band_energy[band]));
565 Вызывает _mm_storeu_ps(&coeffs[cb], unquantized_band4)
566 Обновляет cb операцией += с 4
567 Обновляет band операцией += с 4
585 Объявляет — float4 epsilon = _mm_set1_ps(1.e-20f);
589 Объявляет — int8x16 coeff8_8 = _mm_loadl_epi64((int8x16 *) &quantized_coeff[cb]);
592 Объявляет — int16x8 coeff8 = _mm_cvtepi8_epi16(coeff8_8);
595 Объявляет — int32x4 squared = _mm_madd_epi16(coeff8, coeff8);
598 Объявляет — float4 sum = _mm_cvtepi32_ps(squared);
599 Записывает в sum значение _mm_add_ps(sum, epsilon)
601 Объявляет — float4 band_scale = _mm_div_ps(_mm_loadu_ps(&band_energy[band]), _mm_sqrt_ps(sum));
603 Объявляет — float4 quantized_lo = _mm_cvtepi32_ps(_mm_cvtepi8_epi32(coeff8_8));
604 Объявляет — float4 quantized_hi = _mm_cvtepi32_ps(_mm_cvtepi8_epi32(_mm_shuffle_epi32(coeff8_8, MY_SHUFFLE(1,0,3,2))));
605 Объявляет — float4 unquantized_lo = _mm_mul_ps(quantized_lo, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(0,0,1,1)));
606 Объявляет — float4 unquantized_hi = _mm_mul_ps(quantized_hi, _mm_shuffle_ps_mine(band_scale, MY_SHUFFLE(2,2,3,3)));
608 Вызывает _mm_storeu_ps(&coeffs[cb+0], unquantized_lo)
609 Вызывает _mm_storeu_ps(&coeffs[cb+4], unquantized_hi)
611 Обновляет cb операцией += с 8
612 Обновляет band операцией += с 4
636 Объявляет — int8x16 coeff16 = _mm_loadu_si128((int8x16 *) &quantized_coeff[cb]);
639 Объявляет — int8x16 abscoeff16 = _mm_abs_epi8(coeff16);
640 Объявляет — int16x8 pair_sums = _mm_maddubs_epi16(abscoeff16, abscoeff16);
643 Объявляет — int32x4 quad_sum_i = _mm_madd_epi16(pair_sums, _mm_set1_epi16(1));
646 Объявляет — float4 quad_sum = _mm_cvtepi32_ps(quad_sum_i);
647 Записывает в quad_sum значение _mm_add_ps(quad_sum, epsilon)
649 Объявляет — float4 band_scale = _mm_div_ps(_mm_loadu_ps(&band_energy[band]), _mm_sqrt_ps(quad_sum));
651 Объявляет — float4 coeff4_0 = _mm_mul_ps(_mm_shuffle_ps_mine(band_scale,MY_SHUFFLE(0,0,0,0)), _mm_cvtepi32_ps(_mm_cvtepi8_epi32( coeff16 )));
652 Объявляет — float4 coeff4_1 = _mm_mul_ps(_mm_shuffle_ps_mine(band_scale,MY_SHUFFLE(1,1,1,1)), _mm_cvtepi32_ps(_mm_cvtepi8_epi32(_mm_shuffle_epi32(coeff16, MY_SHUFFLE(1,2,3,0)))));
653 Объявляет — float4 coeff4_2 = _mm_mul_ps(_mm_shuffle_ps_mine(band_scale,MY_SHUFFLE(2,2,2,2)), _mm_cvtepi32_ps(_mm_cvtepi8_epi32(_mm_shuffle_epi32(coeff16, MY_SHUFFLE(2,3,0,1)))));
654 Объявляет — float4 coeff4_3 = _mm_mul_ps(_mm_shuffle_ps_mine(band_scale,MY_SHUFFLE(3,3,3,3)), _mm_cvtepi32_ps(_mm_cvtepi8_epi32(_mm_shuffle_epi32(coeff16, MY_SHUFFLE(3,0,1,2)))));
656 Вызывает _mm_storeu_ps(&coeffs[cb+ 0], coeff4_0)
657 Вызывает _mm_storeu_ps(&coeffs[cb+ 4], coeff4_1)
658 Вызывает _mm_storeu_ps(&coeffs[cb+ 8], coeff4_2)
659 Вызывает _mm_storeu_ps(&coeffs[cb+12], coeff4_3)
662 Если (num_coeffs_for_band[band] == 4)
663   Обновляет cb операцией += с 16
664   Обновляет band операцией += с 4
665   Объявляет — F32 sum = 0;
666   Цикл — for (int k=0; k < 4; ++k)
667     Объявляет — F32 n = (F32) quantized_coeff[cb+k];
668     Обновляет sum операцией += с n*n
670   Объявляет — F32 scale = band_energy[band] / sqrtf(sum);
671   Записывает в coeffs[cb+0] значение quantized_coeff[cb+0] * scale
672   Записывает в coeffs[cb+1] значение quantized_coeff[cb+1] * scale
673   Записывает в coeffs[cb+2] значение quantized_coeff[cb+2] * scale
674   Записывает в coeffs[cb+3] значение quantized_coeff[cb+3] * scale
676   Обновляет cb операцией += с 4
677   Обновляет band операцией += с 1
679 Вызывает rrAssert(num_coeffs_for_band[band] > 4)
686 Цикл с условием — while (num_coeffs_for_band[band] == 16)
694   Объявляет — int8x16 coeff_8 = _mm_loadu_si128((int8x16 *) &quantized_coeff[cb]);
696   Объявляет — int32x4 full_sums = subband16_sum_squares(coeff_8);
697   Объявляет — float4 full_sum_float = _mm_cvtepi32_ps(full_sums);
698   Записывает в full_sum_float значение _mm_add_ps(full_sum_float, epsilon)
700   Объявляет — float4 band_scale = subband_normalization_factor(&band_energy[band], full_sum_float);
703   Вызывает subband16_output(coeffs+cb, coeff_8, band_scale)
705   Обновляет cb операцией += с 16
706   Обновляет band операцией += с 1
710 Цикл — for (; band < num_bands; ++band)
711   Объявляет — int count = num_coeffs_for_band[band];
712   Объявляет — F32 sum=1.e-20f,scale;
713   Цикл — for (int i=0; i < count; i += 4)
714     Цикл — for (int k=0; k < 4; ++k)
715       Объявляет — F32 n = (F32) quantized_coeff[cb+i+k];
716       Обновляет sum операцией += с n*n
719   Записывает в scale значение band_energy[band] / (F32) sqrtf(sum)
720   Цикл — for (int i=0; i < count; i += 4)
721     Цикл — for (int k=0; k < 4; ++k)
722       Записывает в coeffs[cb+i+k] значение quantized_coeff[cb+i+k] * scale
725   Обновляет cb операцией += с count
728 Вызывает rrAssert(band == num_bands)
730 Вызывает memset(&coeffs[cb], 0, 4*(RADAUDIO_SHORT_BLOCK_LEN-cb))
```

<a id="sym-1519253"></a>

## radaudio_intel_popcnt_count_set_bits_read_multiple8_sentinel8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 735 · function

```
int radaudio_intel_popcnt_count_set_bits_read_multiple8_sentinel8(U8 * data,int num_bytes)
```

AST · строки 735–751

```
737 Объявляет — U64 num=0;
738 Объявляет — int padded_size = (num_bytes+7) & ~7;
739 Если (padded_size != num_bytes)
740   Вызывает RR_PUT64_NATIVE(&data[num_bytes], 0)
742 Ветка препроцессора — #ifdef __RADX64__
743   Цикл — for (int i=0; i < padded_size; i += 8)
744     Обновляет num операцией += с __popcnt64(RR_GET64_NATIVE(&data[i]))
745   Ветка препроцессора — #else
746     Цикл — for (int i=0; i < padded_size; i += 4)
747       Обновляет num операцией += с __popcnt(RR_GET32_NATIVE(&data[i]))
750 Возвращает (int) num
```

<a id="sym-1519254"></a>

## radaudio_sse2_save_samples

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.c, строка 757 · function

```
float radaudio_sse2_save_samples(S16 * buffer,const float * data,int num)
```

AST · строки 757–814

```
759 Объявляет — float4 scale = _mm_set1_ps(32767.0f);
760 Объявляет — float4 maxabs4 = _mm_set1_ps( 1.0f);
761 Объявляет — float4 absmask = ps(_mm_set1_epi32(0x7fffffff));
764 Цикл — for (int i=0; i < num; i += 16)
767   Объявляет — float4 v0 = _mm_loadu_ps(data+i+ 0);
768   Объявляет — float4 v1 = _mm_loadu_ps(data+i+ 4);
769   Объявляет — float4 v2 = _mm_loadu_ps(data+i+ 8);
770   Объявляет — float4 v3 = _mm_loadu_ps(data+i+12);
772   Объявляет — float4 v0abs = _mm_and_ps(v0,absmask);
773   Объявляет — float4 v1abs = _mm_and_ps(v1,absmask);
774   Объявляет — float4 v2abs = _mm_and_ps(v2,absmask);
775   Объявляет — float4 v3abs = _mm_and_ps(v3,absmask);
776   Объявляет — float4 maxa01 = _mm_max_ps(v0abs,v1abs);
777   Объявляет — float4 maxa23 = _mm_max_ps(v2abs,v3abs);
778   Объявляет — float4 scaled0 = _mm_mul_ps(v0, scale);
779   Объявляет — float4 scaled1 = _mm_mul_ps(v1, scale);
780   Объявляет — float4 scaled2 = _mm_mul_ps(v2, scale);
781   Объявляет — float4 scaled3 = _mm_mul_ps(v3, scale);
782   Объявляет — float4 maxa0123 = _mm_max_ps(maxa01,maxa23);
784   Объявляет — int32x4 int0 = _mm_cvtps_epi32(scaled0);
785   Объявляет — int32x4 int1 = _mm_cvtps_epi32(scaled1);
786   Объявляет — int32x4 int2 = _mm_cvtps_epi32(scaled2);
787   Объявляет — int32x4 int3 = _mm_cvtps_epi32(scaled3);
788   Объявляет — int16x8 pack0 = _mm_packs_epi32(int0,int1);
789   Объявляет — int16x8 pack1 = _mm_packs_epi32(int2,int3);
791   Записывает в maxabs4 значение _mm_max_ps(maxabs4, maxa0123)
792   Вызывает _mm_storeu_si128((int16x8 *) (buffer+i+0), pack0)
793   Вызывает _mm_storeu_si128((int16x8 *) (buffer+i+8), pack1)
796 Объявляет — float4 maxabs2 = _mm_max_ps(maxabs4, _mm_shuffle_ps_mine(maxabs4, MY_SHUFFLE(2,3,0,1)));
797 Объявляет — float4 maxabs = _mm_max_ps(maxabs2, _mm_shuffle_ps_mine(maxabs2, MY_SHUFFLE(1,0,3,2)));
798 Если (_mm_cvtss_f32(maxabs) > 1.0f)
801   Записывает в scale значение _mm_div_ps(scale, maxabs)
802   Цикл — for (int i=0; i < num; i += 8)
803     Объявляет — float4 v0 = _mm_loadu_ps(data+i+0);
804     Объявляет — float4 v1 = _mm_loadu_ps(data+i+4);
805     Объявляет — float4 scaled0 = _mm_mul_ps(v0, scale);
806     Объявляет — float4 scaled1 = _mm_mul_ps(v1, scale);
807     Объявляет — int32x4 int0 = _mm_cvtps_epi32(scaled0);
808     Объявляет — int32x4 int1 = _mm_cvtps_epi32(scaled1);
809     Объявляет — int16x8 pack0 = _mm_packs_epi32(int0,int1);
810     Вызывает _mm_storeu_si128((int16x8 *) (buffer+i+0), pack0)
813 Возвращает 1.0f / _mm_cvtss_f32(scale)
```

<a id="sym-1519255"></a>

## radaudio_sse4_compute_subband_energy_skip12_excess_read7

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 20 · prototype

```
void radaudio_sse4_compute_subband_energy_skip12_excess_read7(F32 * subband_energy,const F32 * band_energy,int num_bands,int * num_subbands_for_band,U16 * quantized_subbands)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519256"></a>

## radaudio_sse4_dequantize_long_block_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 21 · prototype

```
void radaudio_sse4_dequantize_long_block_8x8_Nx16(float * coeffs,S8 * quantized_coeff,float * subband_energy,int num_subbands)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519250)

<a id="sym-1519257"></a>

## radaudio_sse4_dequantize_short_block_sse4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 22 · prototype

```
void radaudio_sse4_dequantize_short_block_sse4(float * coeffs,S8 * quantized_coeff,float * band_energy,int num_bands,int * num_coeffs_for_band)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519252)

<a id="sym-1519258"></a>

## radaudio_sse4_randomize_long_block_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 23 · prototype

```
void radaudio_sse4_randomize_long_block_8x8_Nx16(S8 * quantized_coeff,U32 rand_state[4],int num_subbands)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519259"></a>

## radaudio_sse4_dequantize_long_block_replace_0_with_random_8x8_Nx16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 24 · prototype

```
void radaudio_sse4_dequantize_long_block_replace_0_with_random_8x8_Nx16(F32 * coeffs,S8 * quantized_coeff,F32 * subband_energy,int num_subbands,U32 rand_state[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1519260"></a>

## radaudio_ssse3_distribute_bitflag_coefficients_multiple16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 25 · prototype

```
void radaudio_ssse3_distribute_bitflag_coefficients_multiple16(radaudio_cpu_features cpu,S8 * quantized_coeff,int num_coeff,U8 * nonzero_flagbits,S8 * nonzero_coeffs,int * pcur_nonzero_coeffs)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519242)

<a id="sym-1519261"></a>

## radaudio_intel_popcnt_count_set_bits_read_multiple8_sentinel8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_decoder_sse4.h, строка 26 · prototype

```
int radaudio_intel_popcnt_count_set_bits_read_multiple8_sentinel8(U8 * data,int num_bytes)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519253)

<a id="sym-1519262"></a>

## encode_vbstream_init

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 87 · function

```
void encode_vbstream_init(radaudio_bit_encoder * e,U8 * buffer,int capacity)
```

AST · строки 87–95

```
89 Записывает в e->capacity значение capacity
90 Записывает в e->bitstream значение buffer
91 Записывает в e->pending_bits значение 0
92 Записывает в e->pending_bitcount значение 0
93 Записывает в e->length значение 0
94 Записывает в e->error значение 0
```

<a id="sym-1519263"></a>

## encode_vbstream_bits

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 97 · function

```
void encode_vbstream_bits(radaudio_bit_encoder * e,U32 bits,int bitlength)
```

AST · строки 97–115

```
99 Вызывает rrAssert(bitlength < 32)
100 Если (e->pending_bitcount+bitlength >= 32)
102   Если (e->length + 4 > e->capacity)
103     Записывает в e->error значение 1
104     Завершает вызов без значения
106   Цикл с условием — while (e->pending_bitcount >= 8)
107     Записывает в e->bitstream[e->length++] значение (U8) (e->pending_bits & 255)
108     Обновляет e->pending_bits операцией >>= с 8
109     Обновляет e->pending_bitcount операцией -= с 8
112 Обновляет bits операцией &= с ((1 << bitlength) - 1)
113 Обновляет e->pending_bits операцией |= с bits << e->pending_bitcount
114 Обновляет e->pending_bitcount операцией += с bitlength
```

<a id="sym-1519264"></a>

## encode_vbstream_huff

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 117 · function

```
void encode_vbstream_huff(radaudio_bit_encoder * e,radaudio_huffman * h,U8 symbol)
```

AST · строки 117–121

```
119 Вызывает rrAssert(h->encode[symbol].length > 0)
120 Вызывает encode_vbstream_bits(e, h->encode[symbol].code, h->encode[symbol].length)
```

<a id="sym-1519265"></a>

## encode_vbstream_flush

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 123 · function

```
void encode_vbstream_flush(radaudio_bit_encoder * e)
```

AST · строки 123–136

```
125 Если (e->length + 4 > e->capacity)
126   Записывает в e->error значение 1
127   Завершает вызов без значения
129 Цикл с условием — while (e->pending_bitcount > 0)
130   Записывает в e->bitstream[e->length++] значение (U8) (e->pending_bits & 255)
131   Обновляет e->pending_bits операцией >>= с 8
132   Обновляет e->pending_bitcount операцией -= с 8
134 Записывает в e->pending_bitcount значение 0
135 Записывает в e->pending_bits значение 0
```

<a id="sym-1519266"></a>

## encode_bits

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 138 · function

```
void encode_bits(huff3_encoder * es,U32 bits,int bitlength)
```

AST · строки 138–145

```
143 Вызывает encode_vbstream_bits(&es->stream[2], bits, bitlength)
144 Обновляет es->total_bits операцией += с bitlength
```

<a id="sym-1519267"></a>

## encode_huff

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 147 · function

```
void encode_huff(huff3_encoder * es,radaudio_huffman * h,U8 symbol,unsigned int stream_index)
```

AST · строки 147–151

```
149 Вызывает rrAssert(stream_index >= 0 && stream_index < 3)
150 Вызывает encode_vbstream_huff(&es->stream[stream_index], h, symbol)
```

<a id="sym-1519268"></a>

## encode_recompute_stats

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 153 · function

```
void encode_recompute_stats(huff3_encoder * es)
```

AST · строки 153–158

```
155 Записывает в es->total_bits значение 8 * (es->stream[0].length + es->stream[1].length + es->stream[2].length ) + (es->stream[0].pending_bitcount + es->stream[1].pending_bitcount + es->stream[2].pending_bitcount)
```

<a id="sym-1519269"></a>

## encode_huff_array

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 160 · function

```
void encode_huff_array(huff3_encoder * es,radaudio_huffman * huff,U8 * values,int num_values,char * file,int line,int * error)
```

AST · строки 160–169

```
162 Цикл — for (int i=0; i < num_values; ++i)
163   Если (huff->encode[values[i]].length == 0)
164     Записывает в *error значение 1
165   Иначе
166     Вызывает encode_huff(es, huff, values[i], (unsigned int) i % 3)
168 Вызывает encode_recompute_stats(es)
```

<a id="sym-1519270"></a>

## linear_remap

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 171 · function

```
float linear_remap(float x,float a,float b,float c,float d)
```

AST · строки 171–174

```
173 Возвращает (x-a)/(b-a)*(d-c)+c
```

<a id="sym-1519271"></a>

## inverse_approx_pow_2

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 182 · function

```
float inverse_approx_pow_2(float x)
```

AST · строки 182–192

```
185 Объявляет — float A = 0.34375f, B = 0.65625f, C = 1-x;
186 Объявляет — float B2 = 0.4306640625f;
187 Объявляет — float discr = B2 - (4*A)*C;
188 Объявляет — float d = sqrtf(discr);
189 Объявляет — float y = (-B + d) / (2*A);
190 Вызывает rrAssert(x >= 1 && x <= 2)
191 Возвращает y
```

<a id="sym-1519272"></a>

## mdct_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 194 · function

```
void mdct_block(radaudio_encoder_state * es,float * coeff,int is_short_block,float * samples,int offset,int len,int prev_short,int next_short,int stride,rrbool average,radaudio_encode_info * info,int pad_channel)
```

AST · строки 194–322

```
196 Вызывает PROF_BEGIN(window)
197 Объявляет — int i;
198 Объявляет — static int block_length[2] = { RADAUDIO_LONG_BLOCK_LEN, RADAUDIO_SHORT_BLOCK_LEN };
199 Вызывает FFT_ALIGN(F32, data[MAX_MDCT_SAMPLES])
200 Вызывает FFT_ALIGN(F32, workspace[MAX_MDCT_SAMPLES])
201 Объявляет — F32 *window;
204 Объявляет — int windowleft = RR_MAX(is_short_block, prev_short);
205 Объявляет — int windowright = RR_MAX(is_short_block, next_short);
206 Объявляет — int n = block_length[is_short_block];
207 Объявляет — int wlen;
209 Объявляет — int raw_start = offset - n;
210 Объявляет — int raw_end = offset + n;
213 Объявляет — int clamped_start = RR_MAX(raw_start, 0);
214 Объявляет — int clamped_end = RR_MIN(raw_end , len);
217 Объявляет — int convert_offset = raw_start;
218 Обновляет raw_start операцией -= с convert_offset
219 Обновляет raw_end операцией -= с convert_offset
220 Обновляет clamped_start операцией -= с convert_offset
221 Обновляет clamped_end операцией -= с convert_offset
223 Вызывает rrAssert(raw_start == 0)
224 Вызывает rrAssert(raw_end == 2*n)
225 Записывает в raw_start значение 0
226 Записывает в raw_end значение 2*n
228 Если (clamped_start > raw_start)
229   Если (info->padding_len > 0)
232     Цикл — for (i=raw_start ; i < clamped_start; ++i)
235       Объявляет — int sample_pos = i+convert_offset;
237       Объявляет — int padding_pos = sample_pos + (int) info->padding_len;
238       Если (padding_pos >= 0 && padding_pos < (int) info->padding_len)
239         Записывает в data[i] значение info->padding[padding_pos*stride+pad_channel]
240       Иначе
241         Записывает в data[i] значение 0
243   Иначе
244     Цикл — for (i=raw_start ; i < clamped_start; ++i)
245       Записывает в data[i] значение 0
248 Если (average)
249   Цикл — for (i=clamped_start; i < clamped_end ; ++i)
249     Записывает в data[i] значение (samples[(offset-n+i)*stride] + samples[(offset-n+i)*stride]) * 0.5f
250 Иначе
251   Цикл — for (i=clamped_start; i < clamped_end ; ++i)
251     Записывает в data[i] значение samples[(offset-n+i)*stride]
253 Ветка препроцессора — #if 0
254   Если (clamped_start > raw_start)
255     Цикл — for (i=0; i < raw_end; ++i)
256       Вызывает printf("%4d %d\n", i, (int) (data[i]*32767))
258     Вызывает printf("seamless fix for channel %d ends at %d\n", pad_channel, clamped_start)
262 Если (clamped_end < raw_end)
263   Если (info->padding_len > 0)
264     Цикл — for (i=clamped_end; i < raw_end; ++i)
267       Вызывает rrAssert(clamped_end + convert_offset == len)
268       Объявляет — int sample_pos = i+convert_offset;
270       Объявляет — int padding_pos = sample_pos - len;
271       Если (padding_pos >= 0 && padding_pos < (int) info->padding_len)
272         Записывает в data[i] значение info->padding[padding_pos*stride+pad_channel]
273       Иначе
274         Записывает в data[i] значение 0
276     Ветка препроцессора — #if 0
277       Цикл — for (i=0; i < raw_end; ++i)
278         Вызывает printf("%4d %d\n", i, (int) (data[i]*32767))
280       Вызывает printf("seamless fix for channel %d starts at %d\n", pad_channel, clamped_end)
282   Иначе
283     Цикл — for (i=clamped_end ; i < raw_end ; ++i)
284       Записывает в data[i] значение 0
289 Записывает в wlen значение block_length[windowleft]
290 Записывает в window значение radaudio_windows[windowleft]
291 Если (wlen < n)
293   Объявляет — int wstart = RADAUDIO_LONG_BLOCK_LEN/2 - RADAUDIO_SHORT_BLOCK_LEN/2;
294   Цикл — for (i=0; i < wstart; ++i)
295     Записывает в data[i] значение 0
296   Цикл — for (i=0; i < RADAUDIO_SHORT_BLOCK_LEN; ++i)
297     Обновляет data[wstart+i] операцией *= с window[i]
298 Иначе
299   Цикл — for (i=0; i < wlen; ++i)
300     Обновляет data[i] операцией *= с window[i]
304 Записывает в wlen значение block_length[windowright]
305 Записывает в window значение radaudio_windows[windowright]
306 Если (wlen < n)
308   Объявляет — int wstart = RADAUDIO_LONG_BLOCK_LEN/2 - RADAUDIO_SHORT_BLOCK_LEN/2;
309   Цикл — for (i=0; i < RADAUDIO_SHORT_BLOCK_LEN; ++i)
310     Обновляет data[n+wstart+i] операцией *= с window[wlen-1-i]
311   Цикл — for (i=n-wstart; i < n; ++i)
312     Записывает в data[n+i] значение 0
313 Иначе
314   Цикл — for (i=0; i < wlen; ++i)
315     Обновляет data[n+i] операцией *= с window[wlen-1-i]
317 Вызывает PROF_END(window)
319 Вызывает PROF_BEGIN(mdct)
320 Вызывает radaudio_mdct_fft(es->cpu, coeff, (size_t) n, data, data+n, workspace)
321 Вызывает PROF_END(mdct)
```

<a id="sym-1519273"></a>

## compute_quantized_coefficients

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 334 · function

```
float compute_quantized_coefficients(S16 quantized_coeff[],F32 normalized_coeff[],int num_coeff,F32 quantizer)
```

AST · строки 334–347

```
336 Объявляет — float cross_sum=0;
337 Объявляет — float unnorm_sum2=0;
338 Цикл — for (int k=0; k < num_coeff; ++k)
339   Объявляет — float unquantized = (normalized_coeff[k] * quantizer);
340   Объявляет — int quantized = (int) floor(unquantized+0.5);
341   Записывает в quantized_coeff[k] значение (S16) quantized
342   Обновляет cross_sum операцией += с quantized * normalized_coeff[k]
343   Обновляет unnorm_sum2 операцией += с (F32) quantized * quantized
345 Объявляет — F32 normalize_scale = 1.0f / sqrtf(unnorm_sum2);
346 Возвращает 2 - 2 * normalize_scale * cross_sum
```

<a id="sym-1519274"></a>

## compute_best_quantized_coeff8_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 353 · function

```
void compute_best_quantized_coeff8_loop(radaudio_encoder_state * es,S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

AST · строки 353–375

```
355 Вызывает RR_UNUSED_VARIABLE(es)
356 Объявляет — int n = 8;
357 Цикл — for (int q=0; q < num_quantizers; ++q, quantizer += step_quantizer)
358   Объявляет — S16 quantized_attempt[8];
360   Объявляет — F32 dot_product=0;
361   Объявляет — F32 unnorm_sum2=0;
362   Цикл — for (int z=0; z < n; ++z)
363     Объявляет — float unquantized = (ncoeff[z] * quantizer);
364     Объявляет — int quantized = (int) floor(unquantized+0.5f);
365     Записывает в quantized_attempt[z] значение (S16) quantized
366     Обновляет dot_product операцией += с quantized * ncoeff[z]
367     Обновляет unnorm_sum2 операцией += с (F32) quantized * quantized
369   Объявляет — float err2 = (dot_product * dot_product) / unnorm_sum2;
370   Если (err2 > best_so_far)
371     Записывает в best_so_far значение err2
372     Вызывает memcpy(best_quantized, quantized_attempt, n * sizeof(best_quantized[0]))
```

<a id="sym-1519275"></a>

## compute_best_quantized_coeff16_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 377 · function

```
void compute_best_quantized_coeff16_loop(radaudio_encoder_state * es,S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

AST · строки 377–432

```
379 Вызывает RR_UNUSED_VARIABLE(es)
380 Ветка препроцессора — #ifdef DO_BUILD_SSE4
381   Если (es->cpu.has_sse4_1)
382     Вызывает radaudio_sse2_compute_best_quantized_coeff16_loop(best_quantized, best_so_far, ncoeff, quantizer, step_quantizer, num_quantizers)
383     Завершает вызов без значения
387 Ветка препроцессора — #ifdef DO_BUILD_NEON
388   Вызывает radaudio_neon_compute_best_quantized_coeff16_loop(best_quantized, best_so_far, ncoeff, quantizer, step_quantizer, num_quantizers)
389   Завершает вызов без значения
392 Ветка препроцессора — #ifndef DO_BUILD_NEON // for unreachable code warnings
393   Объявляет — int n = 16;
394   Цикл — for (int q=0; q < num_quantizers; ++q, quantizer += step_quantizer)
395     Объявляет — S16 quantized_attempt[16];
397     Цикл — for (int z=0; z < n; ++z)
398       Объявляет — float unquantized = (ncoeff[z] * quantizer);
399       Объявляет — int quantized = (int) floor(unquantized+0.5f);
400       Записывает в quantized_attempt[z] значение (S16) quantized
404     Объявляет — F32 dot_product_arr[4];
405     Объявляет — F32 unnorm_sum2_arr[4];
406     Цикл — for (int z = 0; z < 4; z++)
408       Объявляет — F32 q0 = (F32) quantized_attempt[0 + z];
409       Объявляет — F32 q1 = (F32) quantized_attempt[4 + z];
410       Объявляет — F32 q2 = (F32) quantized_attempt[8 + z];
411       Объявляет — F32 q3 = (F32) quantized_attempt[12 + z];
412       Записывает в unnorm_sum2_arr[z] значение 1.0e-20f
413       Обновляет unnorm_sum2_arr[z] операцией += с q0 * q0
414       Обновляет unnorm_sum2_arr[z] операцией += с q1 * q1
415       Обновляет unnorm_sum2_arr[z] операцией += с q2 * q2
416       Обновляет unnorm_sum2_arr[z] операцией += с q3 * q3
417       Записывает в dot_product_arr[z] значение ncoeff[0 + z] * q0
418       Обновляет dot_product_arr[z] операцией += с ncoeff[4 + z] * q1
419       Обновляет dot_product_arr[z] операцией += с ncoeff[8 + z] * q2
420       Обновляет dot_product_arr[z] операцией += с ncoeff[12 + z] * q3
422     Объявляет — F32 unnorm_sum2 = (unnorm_sum2_arr[0] + unnorm_sum2_arr[2]) + (unnorm_sum2_arr[1] + unnorm_sum2_arr[3]);
423     Объявляет — F32 dot_product = (dot_product_arr[0] + dot_product_arr[2]) + (dot_product_arr[1] + dot_product_arr[3]);
425     Объявляет — float err2 = (dot_product * dot_product) / unnorm_sum2;
426     Если (err2 > best_so_far)
427       Записывает в best_so_far значение err2
428       Вызывает memcpy(best_quantized, quantized_attempt, n * sizeof(best_quantized[0]))
```

<a id="sym-1519276"></a>

## get_rounded_exponent

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 434 · function

```
int get_rounded_exponent(float n)
```

AST · строки 434–445

```
436 Ветка препроцессора — #if 0
437   Объявляет — float recip_log2 = 1.0f / logf(2.0f);
438   Объявляет — int exp2 = (int) floor(logf(n) * recip_log2 + 0.5);
439   Ветка препроцессора — #else
440     Объявляет — float two_to_one_half = 1.414213562373f;
441     Объявляет — int exp=0;
442     Вызывает frexp(n * 0.5 * two_to_one_half, &exp)
443     Возвращает exp
```

<a id="sym-1519277"></a>

## compute_band_energies

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 447 · function

```
void compute_band_energies(radaudio_rate_info * info,float coeff[],int band_exponent[],F32 band_energy[])
```

AST · строки 447–471

```
450 Объявляет — int k = 0;
451 Цикл — for (int j=0; j < info->num_bands; ++j)
452   Объявляет — float be = 0;
453   Цикл — for (int i=0; i < info->num_coeffs_for_band[j]; ++i)
454     Объявляет — float x = coeff[k++];
455     Обновляет be операцией += с x*x
457   Записывает в be значение sqrtf(be) * info->band_scale_encode[j]
458   Если (be < 0.00002f)
459     Записывает в be значение 0
460   Записывает в band_energy[j] значение be
462   Если (be == 0)
463     Записывает в band_exponent[j] значение BAND_EXPONENT_NONE
464   Иначе
465     Объявляет — int exp = get_rounded_exponent(be);
466     Если (exp < -16)
466       Записывает в exp значение BAND_EXPONENT_NONE
467     Если (exp > 4)
467       Записывает в exp значение 4
468     Записывает в band_exponent[j] значение exp
```

<a id="sym-1519278"></a>

## imin

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 476 · function

```
int imin(int p0,int p1)
```

AST · строки 476–476

```
476 Возвращает p0 < p1 ? p0 : p1
```

<a id="sym-1519279"></a>

## imax

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 477 · function

```
int imax(int p0,int p1)
```

AST · строки 477–477

```
477 Возвращает p0 > p1 ? p0 : p1
```

<a id="sym-1519280"></a>

## ifind_nth_slow

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 479 · function

```
int ifind_nth_slow(S16 * data,int count,int n)
```

AST · строки 479–497

```
481 Цикл — for (int i=0; i <= n; ++i)
482   Объявляет — S16 smallest = data[i];
483   Объявляет — int smallest_j = i;
484   Цикл — for (int j=i+1; j < count; ++j)
485     Если (data[j] < smallest)
486       Записывает в smallest значение data[j]
487       Записывает в smallest_j значение j
491   Объявляет — S16 t = data[i];
492   Записывает в data[i] значение smallest
493   Записывает в data[smallest_j] значение t
495 Вызывает rrAssert(data[n] >= 0)
496 Возвращает data[n]
```

<a id="sym-1519281"></a>

## ifind_nth_fast

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 500 · function

```
int ifind_nth_fast(radaudio_encoder_state * es,S16 * data,int count,int n)
```

AST с фрагментами · строки 500–560

```
502 Вызывает rrAssert(n <= MAX_COEFF_PER_SUBBAND)
503 Объявляет — S16 temp1[MAX_COEFF_PER_SUBBAND],temp2[MAX_COEFF_PER_SUBBAND], *buf1 = temp1, *buf2 = temp2, *(buf[2]);
504 Записывает в buf[0] значение buf1
505 Записывает в buf[1] значение buf2
506 Объявляет — int next_buf=0;
508 Записывает в buf1 значение data
509 Цикл — for(;;)
510   Если (count <= 8)
511     Объявляет — int result;
512     Ветка препроцессора — #ifdef DO_BUILD_SSE4
513       Если (es->cpu.has_sse4_1)
514         Записывает в result значение radaudio_sse4_findnth_of_8_or_less(buf1, count, n)
515       Фрагмент с неоднозначным синтаксисом — else
517     Записывает в result значение ifind_nth_slow(buf1, count, n)
518     Возвращает result
521   Объявляет — int v0 = data[0];
522   Объявляет — int v1 = data[count-1];
523   Объявляет — int v2 = data[count>>1];
524   Объявляет — int lo = imin(v0,v1);
525   Объявляет — int hi = imax(v0,v1);
526   Объявляет — int clamp_lo = imax(lo,v2);
527   Объявляет — int mid = imin(hi,clamp_lo);
530   Объявляет — int below=0;
531   Объявляет — int above=MAX_COEFF_PER_SUBBAND;
533   Цикл — for (int i=0; i < count; ++i)
534     Вызывает rrAssert(buf1[i] >= 0)
536   Цикл — for (int i=0; i < count; ++i)
537     Если (buf1[i] < mid)
538       Записывает в buf2[below++] значение buf1[i]
539     Иначе
540       Записывает в buf2[--above] значение buf1[i]
542   Если (n < below)
543     Если (below == count)
544       Возвращает ifind_nth_slow(buf1, count, n)
547     Записывает в buf1 значение buf2
548     Записывает в count значение below
549   Иначе
550     Если (below == 0)
551       Возвращает ifind_nth_slow(buf1, count, n)
553     Записывает в buf1 значение buf2+above
554     Записывает в count значение MAX_COEFF_PER_SUBBAND-above
555     Обновляет n операцией -= с below
557   Записывает в buf2 значение buf[next_buf]
558   Обновляет next_buf операцией ^= с 1
```

<a id="sym-1519282"></a>

## find_median

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 570 · function

```
float find_median(radaudio_encoder_state * es,F32 * data,int num_data)
```

AST с фрагментами · строки 570–609

```
575 Объявляет — S32 idata[MAX_COEFF_PER_SUBBAND];
576 Объявляет — S16 idata16[MAX_COEFF_PER_SUBBAND];
577 Вызывает memcpy(idata, data, 4*num_data)
578 Цикл — for (int i=0; i < num_data; ++i)
579   Записывает в idata16[i] значение (S16) (idata[i] >> 16)
583 Объявляет — S32 result;
585 Ветка препроцессора — #ifdef DO_BUILD_SSE4
586   Если (num_data == 8 && es->cpu.has_sse4_1)
587     Записывает в result значение radaudio_sse4_find_median_4th_of_8(idata16)
588   Иначе
588     Если (num_data == 16 && es->cpu.has_sse4_1 && es->cpu.has_popcnt)
589       Записывает в result значение radaudio_sse4popcnt_find_median_8th_of_16(idata16)
591   Фрагмент с неоднозначным синтаксисом — else
592   Ветка препроцессора — #elif defined(DO_BUILD_NEON)
593     Если (num_data == 8)
594       Записывает в result значение radaudio_neon_find_median_4th_of_8(idata16)
595     Иначе
595       Если (num_data == 16)
596         Записывает в result значение radaudio_neon_find_median_8th_of_16(idata16)
598   Фрагмент с неоднозначным синтаксисом — else
601 Записывает в result значение ifind_nth_fast(es, idata16, num_data, num_data>>1)
605 Обновляет result операцией <<= с 16
606 Объявляет — F32 int_median;
607 Вызывает memcpy(&int_median, &result, 4)
608 Возвращает int_median
```

<a id="sym-1519283"></a>

## encode_channel

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 611 · function

```
void encode_channel(radaudio_encoder_state * es,radaudio_block_data * bd,F32 * coeff,int channel,F32 * sbb_energy,U32 midside_bands,radaudio_block_data * mid)
```

AST с фрагментами · строки 611–1121

```
620 Объявляет — float band_pulses_raw[2][MAX_BANDS] = { 0 };
622 Объявляет — int is_short_block = es->current_block_short;
623 Объявляет — radaudio_rate_info *info = es->info[is_short_block];
624 Объявляет — int i,j,k,s,c;
625 Объявляет — U8 has_nonempty_subbands[24] = { 0 };
626 Фрагмент с неоднозначным синтаксисом — RAD_ALIGN(int, band_exponent[24], 16); RAD_ALIGN(F32, band_energy[24], 16); RAD_ALIGN(F32, subband_energy[72], 16); bd->num_bands = info->num_bands; bd->num_quantized_subbands = info->num_quantized_subbands; bd->num_quantized_coeffs = info->num_quantized_coeffs; int blocksize = is_short_block ? RADAUDIO_SHORT_BLOCK_LEN : RADAUDIO_LONG_BLOCK_LEN; // ramp off the highest frequencies (if they're even used, only 24/32khz) int ramp_to_zero_length = 8; for (i=1; i < ramp_to_zero_length; ++i) coeff[blocksize-i] *= (float) i / ramp_to_zero_length; for (j=info->num_quantized_coeffs; j < info->num_coeffs; ++j) bd->quantized_coeff_encode[j] = 0; PROF_BEGIN(bands); compute_band_energies(info, coeff, band_exponent, band_energy); for (j=0; j < info->num_bands; ++j) bd->band_exponent[j] = band_exponent[j]
647 Операция — ;
649 Вызывает compute_mantissa_bitcount(es->samprate_mode, is_short_block, es->mantissa_param, bd->band_exponent, bd->band_mantissa_bitcount)
654 Цикл — for (j=0; j < info->num_bands; ++j)
655   Если (band_exponent[j] == BAND_EXPONENT_NONE)
656     Записывает в bd->band_mantissa[j] значение 0
657   Иначе
658     Объявляет — int nb = bd->band_mantissa_bitcount[j];
659     Если (nb == 0)
660       Записывает в bd->band_mantissa[j] значение 0
661     Иначе
662       Объявляет — float be = band_energy[j];
663       Объявляет — int raw_fine;
664       Объявляет — float x = be / powf(2.0f, (F32) band_exponent[j]);
665       Вызывает rrAssert(x >= 0.70f && x <= 1.42f)
666       Обновляет x операцией *= с sqrtf(2.0f)
667       Если (x < 1)
667         Записывает в x значение 1
668       Если (x > 1.9999f)
668         Записывает в x значение 1.9999f
669       Записывает в x значение inverse_approx_pow_2(x)
670       Если (x < 0)
670         Записывает в x значение 0
671       Если (x > 0.9999f)
671         Записывает в x значение 0.9999f
672       Записывает в raw_fine значение (int) (((1 << MAX_FINE_ENERGY_BITS)-1) * x + 0.5)
673       Записывает в bd->band_mantissa[j] значение raw_fine >> (MAX_FINE_ENERGY_BITS-nb)
677 Вызывает PROF_END(bands)
679 Вызывает PROF_BEGIN(subbands)
681 Если (es->current_block_short)
682   Цикл — for (j=0; j < info->num_bands; ++j)
683     Записывает в has_nonempty_subbands[j] значение 1
684     Записывает в subband_energy[j] значение band_energy[j]
686 Иначе
688   Цикл — for (j=0; j < info->num_subbands; ++j)
689     Объявляет — float sbe = 0;
690     Объявляет — int start = info->first_coeff_for_subband[j];
691     Цикл — for (i=0; i < info->num_coeffs_for_subband[j]; ++i)
692       Объявляет — float x = coeff[start+i];
693       Обновляет sbe операцией += с x*x
695     Записывает в sbe значение sqrtf(sbe)
696     Записывает в subband_energy[j] значение sbe
699   Цикл — for (j=0; info->num_subbands_for_band[j] == 1; ++j)
700     Записывает в has_nonempty_subbands[j] значение (band_exponent[j] != BAND_EXPONENT_NONE)
701     Записывает в bd->quantized_subbands[j] значение (U16) 1
704   Цикл — for (; j < info->num_bands; ++j)
705     Объявляет — int count = info->num_subbands_for_band[j];
706     Объявляет — int start = info->first_subband_for_band[j];
707     Объявляет — int num_pulses = es->subband_predicted_sum[j];
709     Вызывает rrAssert(count != 1)
710     Если (num_pulses == 0 || band_exponent[j] == BAND_EXPONENT_NONE)
715       Объявляет — float subband_pulses = (float) num_pulses / count;
716       Если (SUBBANDS_SKIP_EMPTY_BANDS)
717         Записывает в subband_pulses значение floorf(subband_pulses)
718       Цикл — for (i=0; i < count; ++i)
719         Записывает в bd->quantized_subbands[start+i] значение (U16) (subband_pulses + 0.5*(i & 1))
720       Записывает в has_nonempty_subbands[j] значение false
721     Иначе
722       Объявляет — S32 maxsub=0;
723       Объявляет — F32 sum = 1.0e-20f, inv_sum;
724       Цикл — for (i=0; i < count; ++i)
725         Обновляет sum операцией += с subband_energy[start+i]
727       Записывает в inv_sum значение 1.0f / sum
728       Цикл — for (i=0; i < count; ++i)
729         Объявляет — U16 val = (U16) ((num_pulses * (subband_energy[start+i]*inv_sum)+0.5));
730         Записывает в bd->quantized_subbands[start+i] значение val
731         Записывает в maxsub значение RR_MAX(maxsub,val)
733       Если (maxsub > 63)
736         Объявляет — float revised_pulses = num_pulses * 62 / (float) maxsub;
737         Записывает в maxsub значение 0
738         Цикл — for (i=0; i < count; ++i)
739           Объявляет — U16 val = (U16) ((revised_pulses * (subband_energy[start+i]*inv_sum)+0.5));
740           Записывает в bd->quantized_subbands[start+i] значение val
741           Записывает в maxsub значение RR_MAX(maxsub,val)
743         Вызывает rrAssert(maxsub <= 63)
744         Операция — es->stats.block_events[E_subband_renormalize]++
747       Записывает в has_nonempty_subbands[j] значение false
748       Цикл — for (i=0; i < count; ++i)
749         Если (bd->quantized_subbands[start+i] != 0)
750           Записывает в has_nonempty_subbands[j] значение true
751           Выходит из ближайшего цикла или switch — break;
754       Объявляет — int total=0;
755       Цикл — for (i=0; i < count; ++i)
756         Обновляет total операцией += с bd->quantized_subbands[start+i]
760 Цикл — for (j=0; j < info->num_subbands; ++j)
761   Записывает в sbb_energy[j] значение subband_energy[j]
762 Вызывает PROF_END(subbands)
764 Вызывает PROF_BEGIN(analysis1)
766 Объявляет — float total_desired=0;
767 Объявляет — float total_expected=0;
769 Объявляет — float weighting[MAX_BANDS] = { 0 };
770 Объявляет — float total_weighting=1.0e-20f, recip_total;
771 Объявляет — float base_pulses = es->heur.pulse_quality * 100;
772 Объявляет — float num_pulses = (base_pulses * base_pulses * (is_short_block ? es->heur.short_block_pulse_scale : 1));
774 Если (!is_short_block)
775   Если (es->prev_block_short && es->next_block_short)
776     Обновляет num_pulses операцией *= с es->heur.short_overlap_scale2
777   Иначе
777     Если (es->prev_block_short || es->next_block_short)
778       Обновляет num_pulses операцией *= с es->heur.short_overlap_scale1
781 Цикл — for (j=0; j < info->num_bands; ++j)
782   Объявляет — float w;
783   Объявляет — rrbool midside=false;
784   Объявляет — int be = band_exponent[j];
785   Если (midside_bands & (1 << j))
786     Записывает в be значение RR_MAX(be, mid->band_exponent[j])
787     Записывает в midside значение true
789   Если (be == BAND_EXPONENT_NONE)
790     Записывает в w значение 0
791   Иначе
792     Объявляет — float exp = (float) be;
793     Записывает в w значение powf(es->heur.band_exponent_base[is_short_block], exp)
796   Обновляет total_expected операцией += с 1.0
797   Если (be < -14)
798     Если (be == -15)
798       Обновляет total_desired операцией += с 0.75f
799     Если (be == -16)
799       Обновляет total_desired операцией += с 0.33f
800   Иначе
801     Обновляет total_desired операцией += с 1.0
803   Обновляет w операцией *= с powf((F32) info->num_coeffs_for_band[j], (F32) es->heur.band_count_exponent[is_short_block])
805   Операция — #define RADA_LERP(t,a,b) ((a)+(t)*((b)-(a)))
806   Обновляет w операцией *= с RADA_LERP((float) j/info->num_bands, es->heur.quality_weight_low[is_short_block], 1.0f)
808   Ветка препроцессора — #if 0 // this makes 0.002 PEAQ difference even after tuning, not worth the time it would take to tune at all rates
810     Если (j > 0 && j < info->num_bands-1 && !midside)
811       Объявляет — int exp = band_exponent[j];
812       Объявляет — int quietest_neighboring_band_exp = RR_MIN(band_exponent[j-1], band_exponent[j+1]);
813       Если (exp < quietest_neighboring_band_exp-5)
813         Обновляет w операцией *= с es->heur.band_mask_8[es->samprate_mode][is_short_block][quality]
814       Иначе
814         Если (exp < quietest_neighboring_band_exp-3)
814           Обновляет w операцией *= с es->heur.band_mask_4[es->samprate_mode][is_short_block][quality]
815         Иначе
815           Если (exp < quietest_neighboring_band_exp-2)
815             Обновляет w операцией *= с es->heur.band_mask_2[es->samprate_mode][is_short_block][quality]
816           Иначе
816             Если (exp < quietest_neighboring_band_exp-1)
816               Обновляет w операцией *= с es->heur.band_mask_1[es->samprate_mode][is_short_block][quality]
819   Если (info->num_coeffs_for_band[j] == 1)
820     Записывает в w значение 0
822   Записывает в weighting[j] значение w
823   Обновляет total_weighting операцией += с weighting[j]
825 Записывает в recip_total значение 1.0f/total_weighting
827 Обновляет num_pulses операцией *= с total_desired / total_expected
829 Цикл — for (j=0; j < info->num_bands; ++j)
830   Объявляет — float raw_pulses = num_pulses * weighting[j] * recip_total;
832   Объявляет — float expectation = (band_exponent[j] - es->heur.expectation_base) * es->heur.expectation_scale;
833   Если (expectation < 0.0f)
833     Записывает в expectation значение 0.0f
834   Если (expectation > 1.0f)
834     Записывает в expectation значение 1.0f
835   Если (midside_bands & (1 << j))
836     Если (band_exponent[j] < mid->band_exponent[j])
837       Объявляет — float scale1=1, scale2=1;
841       Если (midside_bands == 0xffffffff)
847         Если (band_exponent[j] < mid->band_exponent[j] - es->heur.side_exp_threshold_all)
848           Если (band_exponent[j] <= mid->band_exponent[j] - es->heur.side_exp_start2_all)
849             Записывает в scale1 значение 0
850           Иначе
851             Записывает в scale1 значение linear_remap((float) band_exponent[j], (float) mid->band_exponent[j]-es->heur.side_exp_start2, (float) mid->band_exponent[j]-es->heur.side_exp_threshold, 0.0f, 1.0)
853         Если (band_exponent[j] < es->heur.side_exp_end_all)
854           Если (band_exponent[j] <= es->heur.side_exp_start_all)
855             Записывает в scale2 значение 0
856           Иначе
857             Записывает в scale2 значение linear_remap((float) band_exponent[j], (float) es->heur.side_exp_start, (float) es->heur.side_exp_end, 0.0f, 1.0)
859       Иначе
865         Если (band_exponent[j] < mid->band_exponent[j] - es->heur.side_exp_threshold)
866           Если (band_exponent[j] <= mid->band_exponent[j] - es->heur.side_exp_start2)
867             Записывает в scale1 значение 0
868           Иначе
869             Записывает в scale1 значение linear_remap((float) band_exponent[j], (float) mid->band_exponent[j]-es->heur.side_exp_start2, (float) mid->band_exponent[j]-es->heur.side_exp_threshold, 0.0f, 1.0)
871         Если (band_exponent[j] < es->heur.side_exp_end)
872           Если (band_exponent[j] <= es->heur.side_exp_start)
873             Записывает в scale2 значение 0
874           Иначе
875             Записывает в scale2 значение linear_remap((float) band_exponent[j], (float) es->heur.side_exp_start , (float) es->heur.side_exp_end, 0.0f, 1.0)
879       Если (scale1 > 1.00)
879         Записывает в scale1 значение 1.00
880       Если (scale1 < 0.00)
880         Записывает в scale1 значение 0.00
881       Если (scale2 > 1.00)
881         Записывает в scale2 значение 1.00
882       Если (scale2 < 0.00)
882         Записывает в scale2 значение 0.00
884       Объявляет — float scale = RR_MIN(scale1,scale2);
886       Обновляет expectation операцией *= с scale
890   Если (band_exponent[j] < -9)
891     Объявляет — float scale = linear_remap((float) band_exponent[j], -15.0f , (float) silence_exp_start, 0.05f, (float) silence_exp_value);
893     Если (scale > 1.00)
893       Записывает в scale значение 1.00
894     Если (scale < 0.00)
894       Записывает в scale значение 0.00
895     Если (band_exponent[j] == -16)
896       Записывает в scale значение 0
897     Обновляет expectation операцией *= с scale
899   Обновляет raw_pulses операцией *= с expectation
901   Записывает в band_pulses_raw[0][j] значение raw_pulses
904 Вызывает PROF_END(analysis1)
906 Вызывает PROF_BEGIN(coefficients_sum)
907 Записывает в c значение s=0
908 Цикл — for (j=0; j < info->num_bands; ++j)
909   Объявляет — float recip;
910   Объявляет — int num_pulses;
912   Вызывает PROF_BEGIN(coefficients_1)
913   Если (band_exponent[j] == BAND_EXPONENT_NONE)
914     Записывает в num_pulses значение 0
915   Иначе
915     Если (info->num_coeffs_for_band[j] == 1)
916       Записывает в num_pulses значение 1
917     Иначе
918       Объявляет — float base_pulses = band_pulses_raw[0][j];
919       Записывает в num_pulses значение (int) (base_pulses * 44100.0 / es->sample_rate)
923   Объявляет — float sum = 1.0e-12f;
924   Цикл — for (i=0; i < info->num_subbands_for_band[j]; ++i)
925     Объявляет — float x = (float) subband_energy[s+i];
926     Обновляет sum операцией += с x*x
928   Записывает в recip значение 1.0f/sum
930   Вызывает PROF_END(coefficients_1)
932   Цикл — for (i=0; i < info->num_subbands_for_band[j]; ++i)
933     Вызывает PROF_BEGIN(coefficients_2)
935     Объявляет — float x = (float) subband_energy[s+i];
936     Объявляет — float data[32], median;
937     Объявляет — int n = info->num_coeffs_for_subband[s+i];
940     Объявляет — int sub_pulses = (int) (num_pulses * x*x * recip+0.5);
943     Если (band_exponent[j] >= -13 && n >= 8)
946       Ветка препроцессора — #ifdef DO_BUILD_SSE4x
947         Если (es->cpu.has_sse2)
948           Вызывает radaudio_sse2_fabs_coefficients(data, coeff+c, n)
949         Фрагмент с неоднозначным синтаксисом — else
952       Цикл — for (k=0; k < n; ++k)
953         Записывает в data[k] значение fabsf(coeff[c+k])
955       Записывает в median значение find_median(es, data, n)
958       Цикл — for (k=0; k < n; ++k)
959         Если (data[k] > median * es->heur.large_boost_median_test[is_short_block])
960           Обновляет sub_pulses операцией += с 2
961         Иначе
961           Если (data[k] > median * es->heur.small_boost_median_test[is_short_block])
962             Обновляет sub_pulses операцией += с 1
965     Вызывает PROF_END(coefficients_2)
969     Вызывает PROF_BEGIN(coefficients_3)
970     Объявляет — rrbool no_pulses = false;
971     Если (sub_pulses == 0)
972       Записывает в no_pulses значение true
973     Если (band_exponent[j] == BAND_EXPONENT_NONE)
974       Записывает в no_pulses значение true
976     Если (!is_short_block)
978       Если (info->num_subbands_for_band[j] > 1 && bd->quantized_subbands[s+i]==0 && has_nonempty_subbands[j])
979         Записывает в no_pulses значение true
981     Если (no_pulses)
982       Цикл — for (k=0; k < n; ++k)
983         Записывает в bd->quantized_coeff_encode[c+k] значение 0
984       Вызывает PROF_END(coefficients_3)
985     Иначе
985       Если (info->num_coeffs_for_subband[s+i] == 1)
987         Записывает в bd->quantized_coeff_encode[c] значение coeff[c] < 0 ? -1 : 1
988         Вызывает PROF_END(coefficients_3)
989       Иначе
990         Вызывает PROF_END(coefficients_3)
991         Вызывает PROF_BEGIN(coefficients_normalize)
992         Объявляет — float ncoeff[MAX_COEFF_PER_BAND], sum2=0;
993         Цикл — for (k=0; k < n; ++k)
994           Обновляет sum2 операцией += с coeff[c+k]*coeff[c+k]
996         Вызывает rrAssert(sum2 != 0)
997         Объявляет — float sum=0;
999         Объявляет — float scale = 1.0f / (sqrtf(sum2) + 1.e-24f);
1000         Цикл — for (k=0; k < n; ++k)
1001           Объявляет — float v = scale * coeff[c+k];
1002           Записывает в ncoeff[k] значение v
1003           Обновляет sum операцией += с fabsf(v)
1006         Вызывает rrAssert(sum != 0)
1008         Объявляет — S16 best_coeff[MAX_COEFF_PER_BAND];
1009         Вызывает memset(best_coeff, 0, n*sizeof(best_coeff[0]))
1014         Объявляет — float t0,t1;
1015         Объявляет — float pc = (float) sub_pulses;
1017         Записывает в t0 значение (F32) (int) (pc/1.30f + 0.5)
1018         Записывает в t1 значение (F32) (int) (pc*1.125f + 0.5)
1022         Если (t1 > pc+8)
1022           Записывает в t1 значение pc+8
1023         Если (t0 < pc-8)
1023           Записывает в t0 значение pc-8
1025         Если (t1 > pc+n/2)
1025           Записывает в t1 значение pc+n/2
1026         Если (t0 < pc-n)
1026           Записывает в t0 значение pc-n
1029         Объявляет — float error2_for_zeroes = 1.0f;
1039         Объявляет — float min_error2 = error2_for_zeroes / 2;
1040         Вызывает PROF_END(coefficients_normalize)
1042         Вызывает PROF_BEGIN(coefficients_4)
1043         Объявляет — float best_so_far = min_error2;
1047         Обновляет best_so_far операцией -= с 2
1048         Обновляет best_so_far операцией *= с best_so_far
1049         Обновляет best_so_far операцией /= с 4
1051         Объявляет — int num_steps = (int) (t1-t0) + 1;
1052         Объявляет — float recip_sum = 1.0f / sum;
1053         Объявляет — float quantizer = t0 * recip_sum;
1054         Объявляет — float step_quantizer = recip_sum;
1056         Если (n == 8)
1057           Вызывает PROF_END(coefficients_4)
1058           Вызывает PROF_BEGIN(coefficients_n8)
1059           Вызывает compute_best_quantized_coeff8_loop(es, best_coeff, best_so_far, ncoeff, quantizer, step_quantizer, num_steps)
1060           Вызывает PROF_END(coefficients_n8)
1061         Иначе
1061           Если (n == 16)
1062             Вызывает PROF_END(coefficients_4)
1063             Вызывает PROF_BEGIN(coefficients_n16)
1064             Вызывает compute_best_quantized_coeff16_loop(es, best_coeff, best_so_far, ncoeff, quantizer, step_quantizer, num_steps)
1065             Вызывает PROF_END(coefficients_n16)
1066           Иначе
1067             Цикл — for (int q=0; q < num_steps; ++q, quantizer += step_quantizer)
1068               Объявляет — S16 quantized_attempt[MAX_COEFF_PER_SUBBAND];
1070               Объявляет — F32 cross_sum=0;
1071               Объявляет — F32 unnorm_sum2=0;
1072               Цикл — for (int z=0; z < n; ++z)
1073                 Объявляет — float unquantized = (ncoeff[z] * quantizer);
1074                 Объявляет — int quantized = (int) floor(unquantized+0.5f);
1075                 Записывает в quantized_attempt[z] значение (S16) quantized
1076                 Обновляет cross_sum операцией += с quantized * ncoeff[z]
1077                 Обновляет unnorm_sum2 операцией += с (F32) quantized * quantized
1080               Объявляет — float err2 = (cross_sum*cross_sum) / unnorm_sum2;
1081               Если (err2 > best_so_far)
1082                 Записывает в best_so_far значение err2
1083                 Вызывает memcpy(best_coeff, quantized_attempt, n * sizeof(best_coeff[0]))
1086             Вызывает PROF_END(coefficients_4)
1089         Вызывает PROF_BEGIN(coefficients_5)
1091         Объявляет — int largest = 0;
1092         Цикл — for (k=0; k < n; ++k)
1093           Записывает в largest значение RR_MAX(largest, abs(best_coeff[k]))
1095         Если (largest > 112)
1096           Операция — ++es->stats.block_events[E_coefficients_renormalize]
1098           Объявляет — float flargest = 0.00001f;
1099           Цикл — for (k=0; k < n; ++k)
1100             Если (fabsf(ncoeff[k]) > flargest)
1101               Записывает в flargest значение fabsf(ncoeff[k])
1103           Объявляет — int target = 112;
1104           Объявляет — float scale = target / flargest;
1105           Цикл — for (k=0; k < n; ++k)
1106             Записывает в best_coeff[k] значение (S16) floorf(ncoeff[k] * scale + 0.5f)
1110         Цикл — for (k=0; k < n; ++k)
1111           Записывает в bd->quantized_coeff_encode[c+k] значение (S16) best_coeff[k]
1113         Вызывает PROF_END(coefficients_5)
1116     Обновляет c операцией += с info->num_coeffs_for_subband[s+i]
1118   Обновляет s операцией += с info->num_subbands_for_band[j]
1120 Вызывает PROF_END(coefficients_sum)
```

<a id="sym-1519284"></a>

## transient_analysis

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1123 · prototype

```
int transient_analysis(F32 * in,int N,int stride,F32 threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519285"></a>

## transient_analysis_wrapper

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1125 · function

```
int transient_analysis_wrapper(F32 * in,int offset,int stride,F32 threshold)
```

AST · строки 1125–1129

```
1127 Объявляет — int result = transient_analysis(in+offset*stride, 1024, stride, threshold);
1128 Возвращает result
```

<a id="sym-1519286"></a>

## stereo_count_effective_channels

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1131 · function

```
int stereo_count_effective_channels(float * stereo_input,size_t input_len,size_t offset,int num_samples,int mono_detection_aggressiveness)
```

AST · строки 1131–1146

```
1133 Объявляет — float threshold = ((F32) mono_detection_aggressiveness+0.5f) / 32768.0f;
1136 Объявляет — size_t begin = (offset < (size_t)num_samples) ? 0 : offset-num_samples;
1137 Объявляет — size_t end = (offset+num_samples > input_len) ? input_len : offset+num_samples;
1139 Цикл — for (size_t i=begin; i < end; ++i) // if signals deviate enough, it's stereo
1141   Если (fabsf(stereo_input[i*2+0] - stereo_input[i*2+1]) > threshold)
1142     Возвращает 2
1145 Возвращает 1
```

<a id="sym-1519287"></a>

## radaudio_determine_preferred_next_block_length

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1148 · function

```
RADDEFFUNC int radaudio_determine_preferred_next_block_length(radaudio_encoder * rae,radaudio_blocktype firsttype,F32 * input,size_t input_len,size_t offset)
```

AST · строки 1148–1175

```
1154 Объявляет — int cur_short;
1155 Объявляет — radaudio_encoder_state *es = (radaudio_encoder_state *) rae;
1157 Если (es->block_number == 0)
1158   Записывает в cur_short значение (firsttype == RADAUDIO_BLOCKTYPE_short)
1159 Иначе
1160   Записывает в cur_short значение es->current_block_short
1161 Объявляет — int num_samples = cur_short ? RADAUDIO_SHORT_BLOCK_LEN : RADAUDIO_LONG_BLOCK_LEN;
1163 Если (offset + num_samples + RADAUDIO_LONG_BLOCK_LEN >= input_len)
1164   Возвращает RADAUDIO_BLOCKTYPE_short
1165 Иначе
1166   Объявляет — int stride = es->num_channels;
1167   Если (transient_analysis_wrapper(input, (int) offset + num_samples, stride, TRANSIENT_THRESHOLD))
1168     Возвращает RADAUDIO_BLOCKTYPE_short
1169   Если (es->num_channels == 2)
1170     Если (transient_analysis_wrapper(input+1, (int) offset + num_samples, stride, TRANSIENT_THRESHOLD))
1171       Возвращает RADAUDIO_BLOCKTYPE_short
1174 Возвращает RADAUDIO_BLOCKTYPE_long
```

<a id="sym-1519288"></a>

## radaudio_determine_preferred_first_block_length

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1177 · function

```
RADDEFFUNC radaudio_blocktype radaudio_determine_preferred_first_block_length(radaudio_encoder * rae,F32 * input,size_t input_len)
```

AST · строки 1177–1194

```
1181 Объявляет — radaudio_encoder_state *es = (radaudio_encoder_state *) rae;
1182 Объявляет — size_t offset=0;
1183 Если (offset + RADAUDIO_LONG_BLOCK_LEN >= input_len)
1184   Возвращает RADAUDIO_BLOCKTYPE_short
1185 Иначе
1186   Если (transient_analysis_wrapper(input, (int) offset, es->num_channels, TRANSIENT_THRESHOLD))
1187     Возвращает RADAUDIO_BLOCKTYPE_short
1188   Если (es->num_channels == 2)
1189     Если (transient_analysis_wrapper(input+1, (int) offset, es->num_channels, TRANSIENT_THRESHOLD))
1190       Возвращает RADAUDIO_BLOCKTYPE_short
1193 Возвращает RADAUDIO_BLOCKTYPE_long
```

<a id="sym-1519289"></a>

## radaudio_encode_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1196 · function

```
RADDEFFUNC int radaudio_encode_block(radaudio_encoder * rae,float * input,size_t input_len,size_t * poffset,U8 * encode_buffer,size_t encode_buffer_size)
```

AST · строки 1196–1205

```
1203 Объявляет — radaudio_encode_info info = { 0 };
1204 Возвращает radaudio_encode_block_ext(rae, input, input_len, poffset, encode_buffer, encode_buffer_size, &info)
```

<a id="sym-1519290"></a>

## compute_rle_length

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1207 · function

```
int compute_rle_length(radaudio_encoder_state * es,radaudio_block_data bd[2],int out_channels,int start,int * numsym)
```

AST · строки 1207–1250

```
1209 Объявляет — radaudio_rate_info *bi = es->info[0];
1210 Объявляет — int numbits=0;
1211 Объявляет — int k=0;
1212 Объявляет — int syms=0;
1213 Цикл — for (int c=0; c < out_channels; ++c)
1214   Записывает в k значение 0
1215   Цикл — for (int i=start; i < bi->num_quantized_coeffs; ++i)
1216     Объявляет — int bits = bd[c].quantized_coeff_encode[i];
1217     Если (bits == 0)
1218       Операция — ++k
1219     Иначе
1221       Объявляет — int zr = k;
1223       Цикл с условием — while (zr >= MAX_RUNLEN)
1224         Обновляет numbits операцией += с rada_zero_runlength_huff.encode[MAX_RUNLEN].length
1225         Обновляет zr операцией -= с MAX_RUNLEN
1226         Операция — ++syms
1228       Если (zr >= COARSE_RUNLEN_THRESHOLD)
1229         Объявляет — int coarse = zr & ~3;
1230         Обновляет numbits операцией += с rada_zero_runlength_huff.encode[coarse].length
1231         Операция — ++syms
1232         Обновляет numbits операцией += с 2
1233       Иначе
1234         Обновляет numbits операцией += с rada_zero_runlength_huff.encode[zr].length
1235         Операция — ++syms
1238       Записывает в k значение 0
1241   Если (c == 0 && out_channels == 2)
1242     Обновляет numbits операцией += с rada_zero_runlength_huff.encode[END_OF_ZERORUN].length
1243     Операция — ++syms
1246 Если (numsym != NULL)
1247   Записывает в *numsym значение syms
1249 Возвращает numbits
```

<a id="sym-1519291"></a>

## radaudio_encode_block_ext

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1257 · function

```
int radaudio_encode_block_ext(radaudio_encoder * rae,F32 * input,size_t input_len,size_t * poffset,U8 * encode_buffer,size_t encode_buffer_max,radaudio_encode_info * info)
```

AST с фрагментами · строки 1257–1987

```
1265 Объявляет — int force_first_block = -1;
1266 Объявляет — int force_next_block = -1;
1267 Объявляет — radaudio_encoder_state *es = (radaudio_encoder_state *) rae;
1268 Объявляет — size_t offset = *poffset;
1273 Вызывает PROF_BEGIN(encode_all)
1275 Объявляет — radaudio_rate_info *bi;
1277 Вызывает RAD_ALIGN(radaudio_block_data, bd[2], 16)
1278 Объявляет — int num_samples;
1280 Если (info->force_first_blocktype == RADAUDIO_BLOCKTYPE_short)
1281   Записывает в force_first_block значение 1
1282 Иначе
1282   Если (info->force_first_blocktype == RADAUDIO_BLOCKTYPE_long)
1283     Записывает в force_first_block значение 0
1285 Если (info->force_next_blocktype == RADAUDIO_BLOCKTYPE_short)
1286   Записывает в force_next_block значение 1
1287 Иначе
1287   Если (info->force_next_blocktype == RADAUDIO_BLOCKTYPE_long)
1288     Записывает в force_next_block значение 0
1291 Если (es->block_number == 0)
1292   Если (force_first_block >= 0)
1293     Записывает в es->current_block_short значение force_first_block
1294   Иначе
1295     Если (offset + RADAUDIO_LONG_BLOCK_LEN >= input_len)
1296       Записывает в es->current_block_short значение 1
1297     Иначе
1298       Вызывает PROF_BEGIN(transient_analysis)
1299       Записывает в es->current_block_short значение (U8) transient_analysis_wrapper(input, (int) offset, es->num_channels, TRANSIENT_THRESHOLD)
1300       Если (es->num_channels == 2)
1301         Если (transient_analysis_wrapper(input+1, (int) offset, es->num_channels, TRANSIENT_THRESHOLD))
1302           Записывает в es->current_block_short значение 1
1304       Вызывает PROF_END(transient_analysis)
1309 Записывает в num_samples значение es->current_block_short ? RADAUDIO_SHORT_BLOCK_LEN : RADAUDIO_LONG_BLOCK_LEN
1311 Если (force_next_block >= 0)
1312   Записывает в es->next_block_short значение force_next_block
1313 Иначе
1319   Если (offset + num_samples + RADAUDIO_LONG_BLOCK_LEN >= input_len)
1320     Записывает в es->next_block_short значение 1
1321   Иначе
1322     Объявляет — int stride = es->num_channels;
1323     Записывает в es->next_block_short значение (U8) transient_analysis_wrapper(input, (int) offset + num_samples, stride, TRANSIENT_THRESHOLD)
1324     Если (es->num_channels == 2)
1325       Если (transient_analysis_wrapper(input+1, (int) offset + num_samples, stride, TRANSIENT_THRESHOLD))
1326         Записывает в es->next_block_short значение 1
1332 Если (offset >= input_len + RADAUDIO_SHORT_BLOCK_LEN)
1333   Вызывает PROF_END(encode_all)
1334   Возвращает RADAUDIOENC_AT_EOF
1338 Если (offset >= input_len + RADAUDIO_SHORT_BLOCK_LEN*2 + RADAUDIO_LONG_BLOCK_LEN)
1339   Записывает в es->next_block_short значение 1
1341 Записывает в bi значение es->info[es->current_block_short]
1343 Вызывает PROF_BEGIN(check_mono)
1344 Объявляет — int num_channels = es->num_channels;
1345 Объявляет — int out_channels = num_channels == 1 ? 1 : stereo_count_effective_channels(input, input_len, offset, num_samples, 12);
1346 Если (out_channels == 1 && es->num_channels == 2)
1347   Операция — ++es->stats.block_events[E_stereo_as_mono]
1348 Вызывает PROF_END(check_mono)
1350 Объявляет — F32 subband_energy[2][256];
1352 Объявляет — rrbool do_mid_side = false;
1353 Объявляет — rrbool do_mid_side_bands = false;
1355 Объявляет — U32 mid_side_bands=0;
1357 Объявляет — int error = 0;
1359 Если (out_channels == 1)
1360   Вызывает FFT_ALIGN(F32, coeff[MAX_COEFFS])
1361   Вызывает mdct_block(es, coeff, es->current_block_short, input, (int) offset, (int) input_len, es->prev_block_short, es->next_block_short, es->num_channels, es->num_channels==2, info, 0)
1362   Вызывает encode_channel(es, &bd[0], coeff, 0, subband_energy[0], 0, NULL)
1363 Иначе
1364   Вызывает FFT_ALIGN(F32, coeff1[MAX_COEFFS])
1365   Вызывает FFT_ALIGN(F32, coeff2[MAX_COEFFS])
1366   Вызывает mdct_block(es, coeff1, es->current_block_short, input , (int) offset, (int) input_len, es->prev_block_short, es->next_block_short, es->num_channels, false, info, 0)
1367   Вызывает mdct_block(es, coeff2, es->current_block_short, input+1, (int) offset, (int) input_len, es->prev_block_short, es->next_block_short, es->num_channels, false, info, 1)
1368   Если (es->allow_mid_side)
1371     Вызывает FFT_ALIGN(F32, coeff_mid [MAX_COEFFS])
1372     Вызывает FFT_ALIGN(F32, coeff_side[MAX_COEFFS])
1373     Цикл — for (int i=0; i < bi->num_coeffs; ++i)
1374       Записывает в coeff_mid [i] значение (coeff1[i] + coeff2[i]) * 0.5f
1375       Записывает в coeff_side[i] значение (coeff1[i] - coeff2[i]) * 1.0f
1377     Вызывает RAD_ALIGN(F32, band_energy_dummy [MAX_BANDS], 16)
1378     Вложенное определение — RAD_ALIGN(int, band_exponent_mid [MAX_BANDS], 16);
1444   Если (!do_mid_side && !do_mid_side_bands)
1445     Вызывает encode_channel(es, &bd[0], coeff1, 0, subband_energy[0], 0, NULL)
1446     Вызывает encode_channel(es, &bd[1], coeff2, 1, subband_energy[1], 0, NULL)
1450 Объявляет — int c;
1452 Объявляет — U8 band_exponents[32*2];
1453 Объявляет — int num_band_exponents=0;
1454 Объявляет — rrbool stereo_predict_exponent = false;
1458 Цикл — for (c=0; c < out_channels; ++c)
1459   Объявляет — int lastn = PREDICT_FIRST_BAND_EXP;
1461   Цикл — for (int j=0; j < bi->num_bands; ++j)
1462     Объявляет — int n = bd[c].band_exponent[j];
1463     Вызывает rrAssert(n == BAND_EXPONENT_NONE || (n >= -32 && n < 32))
1464     Если (BAND_EXPONENT_NONE == -17)
1465       Вызывает rrAssert(n >= -17 && n < 32)
1467     Записывает в band_exponents[num_band_exponents++] значение (U8) (n - lastn)
1468     Записывает в lastn значение n
1472 Если (out_channels == 2)
1474   Объявляет — int right_cost_nostereo=0, right_cost_stereo=0;
1475   Цикл — for (int j=0; j < bi->num_bands; ++j)
1476     Обновляет right_cost_nostereo операцией += с rada_band_exponent_correct_huff.encode[band_exponents[bi->num_bands + j]].length
1478     Объявляет — int predict = bd[1].band_exponent[j] - bd[0].band_exponent[j];
1479     Объявляет — int cost = rada_band_exponent_stereo_correct_huff.encode[(U8) predict].length;
1480     Если (cost == 0)
1481       Записывает в right_cost_stereo значение 256*bi->num_bands
1482     Иначе
1483       Обновляет right_cost_stereo операцией += с cost
1486   Если (right_cost_stereo < right_cost_nostereo)
1487     Записывает в stereo_predict_exponent значение true
1488     Обновляет num_band_exponents операцией >>= с 1
1489     Цикл — for (int i=0; i < bi->num_bands; ++i)
1490       Записывает в band_exponents[32+i] значение (U8) (bd[1].band_exponent[i] - bd[0].band_exponent[i])
1494 Объявляет — U8 subband_value[128*2];
1495 Объявляет — U8 subband_correction[32*2];
1496 Объявляет — S8 big_coefficients[1024*2];
1497 Объявляет — U8 nonzero_coefficients[1024*2];
1498 Объявляет — U8 runlength_data[1025*2];
1499 Объявляет — U8 runlength_bottom[1024*2];
1500 Объявляет — U8 nonzero_flagbits[1024*2/8*16];
1501 Объявляет — U8 subband_stereo_correct[128];
1503 Объявляет — int num_subband_values0=0;
1504 Объявляет — int num_subband_corrections=0;
1505 Объявляет — int num_subband_stereo_correct=0;
1506 Объявляет — int num_big_coefficients=0;
1507 Объявляет — int num_nonzero_coefficients=0;
1508 Объявляет — int num_runlength_data=0;
1509 Объявляет — int num_runlength_bottom=0;
1511 Объявляет — rrbool disable_subband_predict = false;
1513 Цикл — for (c=0; c < out_channels; ++c)
1514   Цикл — for (int j=0; j < bi->num_bands; ++j)
1516     Если (bi->num_subbands_for_band[j] == 1)
1517       Переходит к следующей итерации — continue;
1519     Объявляет — int start = bi->first_subband_for_band[j];
1520     Объявляет — int predicted_sum = es->subband_predicted_sum[j];
1521     Объявляет — int actual_sum = 0;
1522     Цикл — for (int i=0; i < bi->num_subbands_for_band[j]; ++i)
1523       Объявляет — int v = bd[c].quantized_subbands[start+i];
1524       Обновляет actual_sum операцией += с v
1526     Объявляет — int predict = (actual_sum - predicted_sum);
1527     Если (predict < -128 || predict > 127)
1528       Записывает в disable_subband_predict значение true
1530     Иначе
1530       Если (rada_subband_value_last_in_band_correct_huff.encode[(U8) predict].length == 0)
1531         Записывает в disable_subband_predict значение true
1535 Обновляет es->stats.block_events[E_subband_nopredict] операцией += с disable_subband_predict ? 1 : 0
1537 Объявляет — rrbool stereo_predict_subbands = false;
1538 Если (!es->current_block_short)
1539   Если (out_channels == 2)
1541     Объявляет — int right_cost_nostereo=0, right_cost_stereo=0;
1542     Цикл — for (int j=0; j < bi->num_bands; ++j)
1543       Если (bi->num_subbands_for_band[j] == 1)
1544         Переходит к следующей итерации — continue;
1546       Если (bd[1].band_exponent[j] == BAND_EXPONENT_NONE && SUBBANDS_SKIP_EMPTY_BANDS)
1547         Переходит к следующей итерации — continue;
1549       Объявляет — int start = bi->first_subband_for_band[j];
1550       Объявляет — int num = bi->num_subbands_for_band[j];
1552       Объявляет — int bias = es->subband_bias[j];
1554       Объявляет — int actual_sum=0;
1555       Цикл — for (int i=0; i < num; ++i)
1556         Обновляет actual_sum операцией += с bd[1].quantized_subbands[start+i]
1557         Если (i == num-1 && !disable_subband_predict)
1558           Обновляет right_cost_nostereo операцией += с rada_subband_value_last_in_band_correct_huff.encode[(U8) (actual_sum - es->subband_predicted_sum[j])].length
1559         Иначе
1560           Обновляет right_cost_nostereo операцией += с rada_subband_value_huff.encode[(bias + bd[1].quantized_subbands[start+i])&63].length
1562         Объявляет — int correct = bd[1].quantized_subbands[start+i] - bd[0].quantized_subbands[start+i];
1563         Объявляет — int cost = rada_subband_value_stereo_correct_huff.encode[(U8) correct].length;
1564         Если (cost == 0)
1565           Записывает в right_cost_stereo значение 256*bi->num_subbands
1566         Иначе
1567           Обновляет right_cost_stereo операцией += с cost
1571     Если (right_cost_stereo < right_cost_nostereo)
1572       Записывает в stereo_predict_subbands значение true
1577   Цикл — for (c=0; c < out_channels; ++c)
1578     Цикл — for (int j=0; j < bi->num_bands; ++j)
1580       Если (bi->num_subbands_for_band[j] == 1)
1581         Переходит к следующей итерации — continue;
1583       Объявляет — int start = bi->first_subband_for_band[j];
1584       Объявляет — int num_to_write = bi->num_subbands_for_band[j];
1586       Если (bd[c].band_exponent[j] == BAND_EXPONENT_NONE && SUBBANDS_SKIP_EMPTY_BANDS)
1587         Переходит к следующей итерации — continue;
1589       Если (c == 1 && stereo_predict_subbands)
1590         Цикл — for (int i = 0; i < num_to_write; ++i)
1591           Объявляет — int correct = bd[1].quantized_subbands[start+i] - bd[0].quantized_subbands[start+i];
1592           Записывает в subband_stereo_correct[num_subband_stereo_correct++] значение (U8) correct
1594       Иначе
1595         Объявляет — int predicted_sum = es->subband_predicted_sum[j];
1596         Объявляет — int bias = es->subband_bias[j];
1597         Объявляет — int actual_sum = 0;
1599         Если (!disable_subband_predict)
1600           Операция — --num_to_write
1602         Цикл — for (int i=0; i < num_to_write; ++i)
1603           Объявляет — int v = bd[c].quantized_subbands[start+i];
1604           Обновляет actual_sum операцией += с v
1605           Объявляет — int code = (v + bias)&63;
1606           Если (code < 0 || code > LARGEST_BIASED_SUBBAND)
1606             Вызывает fprintf(stderr, "encoded subband value %d (value %d) was outside of range 0..%d\n", code, v, LARGEST_BIASED_SUBBAND)
1607           Записывает в subband_value[num_subband_values0++] значение (U8) code
1610         Если (!disable_subband_predict)
1611           Обновляет actual_sum операцией += с bd[c].quantized_subbands[start+num_to_write]
1612           Объявляет — U8 correct = (U8) (actual_sum - predicted_sum);
1613           Записывает в subband_correction[num_subband_corrections++] значение correct
1620 Объявляет — int nz_mode = 0;
1622 Если (!es->current_block_short)
1624   Цикл — for (c=0; c < out_channels; ++c)
1625     Объявляет — int p=c*(1024/8);
1626     Цикл — for (int j=0; j < 1024; j += 8)
1627       Объявляет — U8 flags=0;
1628       Цикл — for (int k=0; k < 8; ++k)
1629         Объявляет — int bits = bd[c].quantized_coeff_encode[j+k];
1630         Если (bits != 0)
1631           Обновляет flags операцией |= с (1 << k)
1634       Записывает в nonzero_flagbits[p++] значение flags
1638   Объявляет — int best_no_rle=0, best_num=0;
1639   Объявляет — int best_mode=0, best_cost=0x7fffffff;
1641   Цикл — for (int m=0; m < 4; ++m)
1642     Объявляет — radaudio_nonzero_blockmode_descriptor *nz_desc = &es->nz_desc[m];
1643     Объявляет — int bits= (m==0 ? 0 : 6);
1644     Объявляет — int nc = nz_desc->num_8byte_chunks;
1645     Объявляет — int num=0, numsym=0;
1646     Объявляет — int base;
1647     Объявляет — int bitc[8] = { 0 };
1649     Записывает в bits значение compute_rle_length(es, bd, out_channels, nc*64, &numsym)
1650     Записывает в base значение bits
1651     Цикл — for (c=0; c < out_channels; ++c)
1652       Объявляет — int p = (1024/8)*c;
1653       Цикл — for (int i=0; i < nc; ++i)
1654         Объявляет — radaudio_huffman *h = rada_nonzero_bitflags_huff[nz_desc->huffman_table_for_chunk[i]];
1655         Обновляет num операцией += с 8
1656         Объявляет — int pre = bits;
1658         Если (nz_desc->invert_chunk[i])
1659           Цикл — for (int j=0; j < 8; ++j)
1660             Обновляет bits операцией += с h->encode[255^nonzero_flagbits[p++]].length
1661         Иначе
1662           Цикл — for (int j=0; j < 8; ++j)
1663             Обновляет bits операцией += с h->encode[ nonzero_flagbits[p++]].length
1664         Если (m == 0)
1665           Обновляет bitc[nz_desc->huffman_table_for_chunk[i]] операцией += с (bits - pre)
1669     Если (bits < best_cost)
1670       Записывает в best_cost значение bits
1671       Записывает в best_mode значение m
1673     Если (m == 0)
1674       Записывает в best_no_rle значение bits - base
1675       Записывает в best_num значение num
1679   Записывает в nz_mode значение best_mode
1681 Обновляет es->stats.block_events[E_nzmode0 + nz_mode] операцией += с 1
1684 Цикл — for (c=0; c < out_channels; ++c)
1685   Объявляет — int i,j,k;
1687   Если (!es->current_block_short && nz_mode != 3)
1688     Объявляет — int count = es->nz_desc[nz_mode].num_8byte_chunks*64;
1691     Цикл — for (j=0; j < count; j += 8)
1692       Объявляет — U8 flags=0;
1693       Цикл — for (k=0; k < 8; ++k)
1694         Объявляет — int bits = bd[c].quantized_coeff_encode[j+k];
1695         Если (bits != 0)
1696           Обновляет flags операцией |= с (1 << k)
1697           Если (abs(bits) > 7)
1698             Записывает в nonzero_coefficients[num_nonzero_coefficients++] значение 0
1699             Записывает в big_coefficients [num_big_coefficients++ ] значение (S8) bits
1700           Иначе
1701             Записывает в nonzero_coefficients[num_nonzero_coefficients++] значение (U8) (bits+8)
1710   Записывает в k значение 0
1711   Объявляет — int skip = es->nz_desc[nz_mode].num_8byte_chunks * 64;
1712   Цикл — for (j=0; j < bi->num_bands; ++j)
1713     Объявляет — int start = bi->first_coeff_for_band[j];
1714     Объявляет — int count = bi->num_coeffs_for_band[j];
1716     Вызывает rrAssert(bi->num_coeffs <= 1024)
1717     Цикл — for (i=0; i < count; ++i)
1719       Если (!es->current_block_short && nz_mode != 3 && start+i < skip)
1720         Переходит к следующей итерации — continue;
1722       Объявляет — int bits = bd[c].quantized_coeff_encode[start+i];
1723       Если (bits == 0)
1724         Операция — ++k
1725       Иначе
1727         Объявляет — int zr = k;
1729         Цикл с условием — while (zr >= MAX_RUNLEN)
1730           Записывает в runlength_data[num_runlength_data++] значение (U8) MAX_RUNLEN
1731           Обновляет zr операцией -= с MAX_RUNLEN
1733         Если (zr >= COARSE_RUNLEN_THRESHOLD)
1734           Объявляет — int coarse = zr & ~3;
1735           Записывает в runlength_data[num_runlength_data++] значение (U8) coarse
1736           Обновляет zr операцией -= с coarse
1737           Записывает в runlength_bottom[num_runlength_bottom++] значение (U8) zr
1738         Иначе
1739           Записывает в runlength_data[num_runlength_data++] значение (U8) zr
1741         Если (abs(bits) > 7)
1742           Записывает в nonzero_coefficients[num_nonzero_coefficients++] значение 0
1743           Записывает в big_coefficients [num_big_coefficients++ ] значение (S8) bits
1744         Иначе
1745           Записывает в nonzero_coefficients[num_nonzero_coefficients++] значение (U8) (bits+8)
1747         Записывает в k значение 0
1753   Если (c != out_channels-1)
1754     Записывает в runlength_data[num_runlength_data++] значение (U8) END_OF_ZERORUN
1758 Объявляет — U8 coeff_pairs[1024/2 * 2];
1759 Если ((num_nonzero_coefficients & 1) != 0)
1760   Записывает в nonzero_coefficients[num_nonzero_coefficients++] значение 7
1762 Объявляет — int num_coeff_pairs = (num_nonzero_coefficients+1)/2;
1763 Цикл — for (int i=0; i < num_coeff_pairs; ++i)
1764   Записывает в coeff_pairs[i] значение nonzero_coefficients[i*2+0] | (nonzero_coefficients[i*2+1]<<4)
1766 Объявляет — int nz_selector = es->current_block_short ? 4 : nz_mode;
1768 Объявляет — huff3_encoder he;
1769 Вызывает encode_vbstream_init(&he.stream[0], &es->buffer[0] , 1000)
1770 Вызывает encode_vbstream_init(&he.stream[1], &es->buffer[0]+1024*1, 1000)
1771 Вызывает encode_vbstream_init(&he.stream[2], &es->buffer[0]+1024*2, 3000)
1772 Записывает в he.total_bits значение 0
1774 Объявляет — size_t prev_bitcount;
1775 Записывает в prev_bitcount значение he.total_bits
1778 Вызывает PROF_BEGIN(huffman)
1779 Вызывает encode_huff_array(&he, &rada_band_exponent_correct_huff, band_exponents, num_band_exponents, __FILE__, __LINE__, &error)
1780 Если (stereo_predict_exponent)
1781   Вызывает encode_huff_array(&he, &rada_band_exponent_stereo_correct_huff, &band_exponents[32], num_band_exponents, __FILE__, __LINE__, &error)
1782 Вызывает PROF_END(huffman)
1784 Обновляет es->stats.bit_allocation[S_band_exponent] операцией += с (he.total_bits - prev_bitcount)
1787 Объявляет — U8 m_sizes[64];
1788 Объявляет — U32 m_values[64];
1789 Объявляет — int num_mantissas=0;
1791 Записывает в prev_bitcount значение he.total_bits
1792 Цикл — for (c=0; c < out_channels; ++c)
1793   Цикл — for (int j=0; j < bi->num_bands; ++j)
1794     Записывает в m_values[num_mantissas] значение bd[c].band_mantissa[j]
1795     Записывает в m_sizes [num_mantissas] значение (U8) bd[c].band_mantissa_bitcount[j]
1796     Операция — ++num_mantissas
1800 Цикл — for (int j=0; j < num_mantissas; ++j)
1801   Вызывает encode_vbstream_bits(&he.stream[2], m_values[j], m_sizes[j])
1803 Вызывает encode_recompute_stats(&he)
1804 Обновляет es->stats.bit_allocation[S_band_mantissa] операцией += с (he.total_bits - prev_bitcount)
1806 Вызывает PROF_BEGIN(huffman)
1807 Если (!es->current_block_short)
1809   Записывает в prev_bitcount значение he.total_bits
1810   Вызывает encode_huff_array(&he, &rada_subband_value_huff , subband_value , num_subband_values0 , __FILE__, __LINE__, &error)
1811   Если (!disable_subband_predict)
1812     Вызывает encode_huff_array(&he, &rada_subband_value_last_in_band_correct_huff, subband_correction , num_subband_corrections , __FILE__, __LINE__, &error)
1813   Если (stereo_predict_subbands)
1814     Вызывает encode_huff_array(&he, &rada_subband_value_stereo_correct_huff , subband_stereo_correct, num_subband_stereo_correct, __FILE__, __LINE__, &error)
1815   Обновляет es->stats.bit_allocation[S_subband] операцией += с (he.total_bits - prev_bitcount)
1817 Вызывает PROF_END(huffman)
1819 Если (!es->current_block_short && nz_mode != 3)
1820   Объявляет — U8 nonzero_flag_huff[1024*2/8*16];
1821   Объявляет — radaudio_nonzero_blockmode_descriptor *nz_desc = &es->nz_desc[nz_mode];
1826   Объявляет — int p=0, s=out_channels-1;
1827   Цикл — for (c=0; c < out_channels; ++c)
1828     Записывает в p значение (1024/8/8) * c
1829     Цикл — for (int i=0; i < nz_desc->num_8byte_chunks; ++i)
1830       Объявляет — int off = nz_desc->source_pos[s+c][i];
1831       Операция — U64 xor = (U64)0 - nz_desc->invert_chunk[i]
1832       Вызывает RR_PUT64_NATIVE(&nonzero_flag_huff[8*off], xor ^ RR_GET64_NATIVE(&nonzero_flagbits[8*p]))
1833       Операция — p++
1838   Записывает в prev_bitcount значение he.total_bits
1839   Записывает в p значение 0
1840   Вызывает PROF_BEGIN(huffman)
1841   Цикл — for (int i=0; i < NUM_NZ_HUFF; ++i)
1842     Объявляет — int nc = nz_desc->num_chunks_per_huff[i];
1843     Если (nc != 0)
1844       Вызывает encode_huff_array(&he, rada_nonzero_bitflags_huff[i], &nonzero_flag_huff[p], nc*8*out_channels, __FILE__, __LINE__, &error)
1845       Обновляет p операцией += с nc * 8 * out_channels
1848   Вызывает PROF_END(huffman)
1849   Обновляет es->stats.bit_allocation[S_coeff_location] операцией += с (he.total_bits - prev_bitcount)
1852 Вызывает PROF_BEGIN(huffman)
1853 Записывает в prev_bitcount значение he.total_bits
1854 Вызывает encode_huff_array(&he, &rada_zero_runlength_huff, runlength_data, num_runlength_data, __FILE__, __LINE__, &error)
1855 Обновляет es->stats.bit_allocation[S_coeff_location] операцией += с (he.total_bits - prev_bitcount)
1858 Записывает в prev_bitcount значение he.total_bits
1859 Объявляет — int tp = es->nz_correlated_huffman_selectors[HS_COEFF_PAIR][nz_selector];
1860 Вызывает encode_huff_array(&he, rada_nonzero_coefficient_pair_huff[tp], coeff_pairs, num_coeff_pairs, __FILE__, __LINE__, &error)
1861 Обновляет es->stats.bit_allocation[S_coeff_value] операцией += с (he.total_bits - prev_bitcount)
1862 Вызывает PROF_END(huffman)
1864 Вызывает PROF_BEGIN(varbits)
1866 Записывает в prev_bitcount значение he.total_bits
1867 Цикл — for (int j=0; j < num_runlength_bottom; ++j)
1868   Вызывает encode_vbstream_bits(&he.stream[2], runlength_bottom[j], 2)
1869 Обновляет es->stats.bit_allocation[S_coeff_location] операцией += с (he.total_bits - prev_bitcount)
1870 Вызывает PROF_END(varbits)
1872 Вызывает PROF_BEGIN(huffman)
1874 Записывает в prev_bitcount значение he.total_bits
1875 Объявляет — int tb = es->nz_correlated_huffman_selectors[HS_COEFF_BIG][nz_selector];
1876 Вызывает encode_huff_array(&he, rada_nonzero_coefficient_big_huff[tb], (U8*) big_coefficients, num_big_coefficients, __FILE__, __LINE__, &error)
1877 Обновляет es->stats.bit_allocation[S_coeff_value_large] операцией += с (he.total_bits - prev_bitcount)
1878 Вызывает PROF_END(huffman)
1880 Записывает в prev_bitcount значение he.total_bits
1881 Цикл — for (int i=0; i < 3; ++i)
1882   Вызывает encode_vbstream_flush(&he.stream[i])
1883 Вызывает encode_recompute_stats(&he)
1884 Обновляет es->stats.bit_allocation[S_padding] операцией += с (he.total_bits - prev_bitcount)
1887 Объявляет — radaudio_block_header_unpacked bh = { 0 };
1890 Объявляет — int completed_samples = es->info[es->current_block_short]->num_coeffs/2 + es->info[es->next_block_short ]->num_coeffs/2;
1893 Записывает в *poffset значение offset + completed_samples
1895 Если (error)
1896   Возвращает RADAUDIOENC_INTERNAL_ERROR
1906 Записывает в bh.final_block значение (*poffset >= input_len + RADAUDIO_SHORT_BLOCK_LEN)
1907 Объявляет — int discard_samples = 0;
1908 Если (bh.final_block)
1909   Записывает в discard_samples значение (int) (*poffset-RADAUDIO_SHORT_BLOCK_LEN - input_len)
1911 Записывает в bh.this_block_short значение es->current_block_short
1912 Записывает в bh.next_block_short значение es->next_block_short
1913 Записывает в bh.num_channels_encoded значение out_channels
1914 Записывает в bh.final_samples_discard значение discard_samples
1916 Записывает в bh.vbstream0_length значение he.stream[0].length
1917 Записывает в bh.num_runlength_array значение num_runlength_data
1918 Записывает в bh.nonzero_bitarray_mode значение nz_mode
1919 Записывает в bh.disable_final_subband_predict значение disable_subband_predict
1920 Записывает в bh.predict_stereo_subband значение stereo_predict_subbands
1921 Записывает в bh.predict_stereo_exponent значение stereo_predict_exponent
1922 Записывает в bh.mid_side_encoded значение do_mid_side
1923 Записывает в bh.mid_side_bands значение do_mid_side_bands
1925 Объявляет — size_t byte_offset = 0;
1927 Если (encode_buffer_max < 10)
1928   Возвращает RADAUDIOENC_INSUFFICIENT_BUFFER
1930 Объявляет — size_t midside_len = do_mid_side_bands ? (24/MACRO_BAND_SIZE+7)/8 : 0;
1932 Объявляет — size_t non_header_length = he.stream[0].length + he.stream[1].length + he.stream[2].length + midside_len;
1933 Записывает в bh.block_bytes значение (U32) non_header_length
1935 Объявляет — int header_size = radaudio_encode_block_header(encode_buffer, &es->biases, &bh);
1936 Вызывает rrAssert(header_size >= 0)
1937 Если (header_size < 0)
1938   Возвращает RADAUDIOENC_INTERNAL_ERROR
1940 Записывает в byte_offset значение header_size
1941 Обновляет es->stats.bit_allocation[S_header] операцией += с byte_offset * 8
1942 Вызывает rrAssert(encode_buffer[0] != 0)
1944 Ветка препроцессора — #ifdef _DEBUG
1945   Объявляет — size_t total_size = byte_offset + non_header_length;
1948 Если (byte_offset + midside_len > encode_buffer_max)
1949   Возвращает RADAUDIOENC_INSUFFICIENT_BUFFER
1950 Цикл — for (int i=0; i < (int)midside_len; ++i)
1951   Записывает в encode_buffer[byte_offset++] значение (U8) ((mid_side_bands >> (8*i)) & 255)
1953 Если (byte_offset + he.stream[0].length > encode_buffer_max)
1954   Возвращает RADAUDIOENC_INSUFFICIENT_BUFFER
1955 Цикл — for (int i=0; i < he.stream[0].length; ++i)
1956   Записывает в encode_buffer[byte_offset++] значение he.stream[0].bitstream[i]
1958 Если (byte_offset + he.stream[2].length > encode_buffer_max)
1959   Возвращает RADAUDIOENC_INSUFFICIENT_BUFFER
1960 Цикл — for (int i=0; i < he.stream[2].length; ++i)
1961   Записывает в encode_buffer[byte_offset++] значение he.stream[2].bitstream[i]
1963 Если (byte_offset + he.stream[1].length > encode_buffer_max)
1964   Возвращает RADAUDIOENC_INSUFFICIENT_BUFFER
1965 Цикл — for (int i=he.stream[1].length-1; i >= 0; --i)
1966   Записывает в encode_buffer[byte_offset++] значение he.stream[1].bitstream[i]
1968 Если (he.stream[0].error || he.stream[1].error | he.stream[2].error)
1969   Возвращает RADAUDIOENC_INTERNAL_ERROR
1971 Вызывает rrAssert(encode_buffer[0] != 0)
1973 Записывает в es->prev_block_short значение es->current_block_short
1974 Записывает в es->current_block_short значение es->next_block_short
1975 Записывает в es->samples_fully_coded значение (int) *poffset
1976 Операция — ++es->block_number
1978 Записывает в es->lastblock_vbstream0_length значение bh.vbstream0_length
1979 Записывает в es->lastblock_num_runlength_array значение bh.num_runlength_array
1980 Записывает в es->lastblock_block_bytes значение bh.block_bytes
1982 Вызывает rrAssert(byte_offset == total_size)
1984 Вызывает PROF_END(encode_all)
1986 Возвращает (int) byte_offset
```

<a id="sym-1519292"></a>

## transient_analysis

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 1996 · function

```
int transient_analysis(float * input,int N,int stride,float transient_threshold)
```

AST · строки 1996–2065

```
1998 Вызывает RAD_ALIGN(F32, w[512], 16)
2000 Вызывает rrAssert(N >= 40 && N <= 1024 && N%2 == 0)
2001 Объявляет — int N2 = N/2;
2004 Объявляет — float x1 = 0, x2 = 0;
2005 Цикл — for (int i = 0; i < N2; i++)
2007   Объявляет — float x0 = *input + x1 - 0.5f * x2;
2008   Объявляет — float ya = 0.625f * (x0 + x2) - 1.25f * x1;
2009   Записывает в x2 значение x1
2010   Записывает в x1 значение x0
2011   Обновляет input операцией += с stride
2013   Записывает в x0 значение *input + x1 - 0.5f * x2
2014   Объявляет — float yb = 0.625f * (x0 + x2) - 1.25f * x1;
2015   Записывает в x2 значение x1
2016   Записывает в x1 значение x0
2017   Обновляет input операцией += с stride
2019   Записывает в w[i] значение ya*ya + yb*yb
2023 Цикл — for (int i = 0; i < 6; i++)
2025   Записывает в w[i] значение 0
2029 Объявляет — float sum_sq = 0;
2030 Объявляет — float ema = 0;
2031 Цикл — for (int i = 6; i < N2; i++)
2033   Обновляет sum_sq операцией += с w[i]
2034   Объявляет — const float k = 1.f / 16.f;
2035   Записывает в ema значение ema + k * (w[i] - ema)
2036   Записывает в w[i] значение ema
2040 Записывает в ema значение 0
2041 Объявляет — float max_sq = 0;
2042 Цикл — for (int i = N2-1; i >= 0; i--)
2044   Объявляет — const float k = 1.f / 8.f;
2045   Записывает в ema значение ema + k * (w[i] - ema)
2046   Записывает в w[i] значение ema
2047   Записывает в max_sq значение TA_MAX(ema, max_sq)
2051 Объявляет — const float eps = 1e-15f;
2052 Объявляет — float geomean = sqrtf(sum_sq * (max_sq * N2 * 0.5f));
2053 Объявляет — float scale = N2 / (geomean + eps);
2056 Объявляет — const float min_threshold = 1.5f / 64.f;
2057 Объявляет — float rcp_sum = 0;
2058 Цикл — for (int i = 12; i < N2-5; i += 4)
2060   Обновляет rcp_sum операцией += с 1.f / TA_MAX((w[i] + eps) * scale, min_threshold)
2062 Объявляет — const int num_summed = (N2 - 17 + 3) >> 2;
2064 Возвращает rcp_sum > (transient_threshold / 64.f) * num_summed
```

<a id="sym-1519293"></a>

## radaudio_load_heuristics_from_environment_variables

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 2322 · function

```
void radaudio_load_heuristics_from_environment_variables(radaudio_encoder_state * es,radaudio_stream_header_unpacked * h)
```

AST · строки 2322–2423

```
2324 Объявляет — char *env;
2326 Объявляет — int qmode = es->quality_mode;
2327 Объявляет — int rate_mode = es->samprate_mode;
2328 Вызывает RR_UNUSED_VARIABLE(qmode)
2329 Вызывает RR_UNUSED_VARIABLE(rate_mode)
2331 Объявляет — int side_exp_spacing = es->heur.side_exp_start2 - es->heur.side_exp_threshold;
2332 Объявляет — int side_exp_deadzone = es->heur.side_exp_end - es->heur.side_exp_start;
2334 Записывает в env значение getenv("SIDE_EXP_START" )
2334 Если (env)
2334   Записывает в es->heur.side_exp_start значение atoi(env)
2335 Записывает в env значение getenv("SIDE_EXP_THRESHOLD")
2335 Если (env)
2335   Записывает в es->heur.side_exp_threshold значение atoi(env)
2336 Записывает в env значение getenv("SIDE_EXP_DEADZONE" )
2336 Если (env)
2336   Записывает в side_exp_deadzone значение atoi(env)
2337 Записывает в env значение getenv("SIDE_EXP_SPACING" )
2337 Если (env)
2337   Записывает в side_exp_spacing значение atoi(env)
2339 Записывает в es->heur.side_exp_start2 значение es->heur.side_exp_threshold + side_exp_spacing
2340 Записывает в es->heur.side_exp_end значение es->heur.side_exp_start + side_exp_deadzone
2342 Записывает в env значение getenv("MID_SIDE_TINY" )
2342 Если (env)
2342   Записывает в es->heur.mid_side_tiny значение atoi(env)
2343 Записывает в env значение getenv("MID_SIDE_OFFSET" )
2343 Если (env)
2343   Записывает в es->heur.mid_side_offset значение atoi(env)
2344 Записывает в env значение getenv("MID_SIDE_THRESHOLD" )
2344 Если (env)
2344   Записывает в es->heur.mid_side_threshold значение atoi(env)
2345 Записывает в env значение getenv("MID_SIDE_MAX_BAD_BANDS")
2345 Если (env)
2345   Записывает в es->heur.mid_side_max_bad_bands значение atoi(env)
2347 Записывает в env значение getenv("EXPECTATION_SCALE" )
2347 Если (env)
2347   Записывает в es->heur.expectation_scale значение strtof(env,NULL)
2348 Записывает в env значение getenv("EXPECTATION_BASE" )
2348 Если (env)
2348   Записывает в es->heur.expectation_base значение strtof(env,NULL)
2349 Записывает в env значение getenv("SHORT_OVERLAP_SCALE1" )
2349 Если (env)
2349   Записывает в es->heur.short_overlap_scale1 значение strtof(env,NULL)
2350 Записывает в env значение getenv("SHORT_OVERLAP_SCALE2" )
2350 Если (env)
2350   Записывает в es->heur.short_overlap_scale2 значение strtof(env,NULL)
2352 Записывает в env значение getenv("BAND_EXPONENT_BASE0" )
2352 Если (env)
2352   Записывает в es->heur.band_exponent_base [0] значение strtof(env,NULL)
2353 Записывает в env значение getenv("BAND_EXPONENT_BASE1" )
2353 Если (env)
2353   Записывает в es->heur.band_exponent_base [1] значение strtof(env,NULL)
2354 Записывает в env значение getenv("BAND_COUNT_EXPONENT0" )
2354 Если (env)
2354   Записывает в es->heur.band_count_exponent [0] значение strtof(env,NULL)
2355 Записывает в env значение getenv("BAND_COUNT_EXPONENT1" )
2355 Если (env)
2355   Записывает в es->heur.band_count_exponent [1] значение strtof(env,NULL)
2356 Записывает в env значение getenv("QUALITY_WEIGHT_LOW0" )
2356 Если (env)
2356   Записывает в es->heur.quality_weight_low [0] значение strtof(env,NULL)
2357 Записывает в env значение getenv("QUALITY_WEIGHT_LOW1" )
2357 Если (env)
2357   Записывает в es->heur.quality_weight_low [1] значение strtof(env,NULL)
2358 Записывает в env значение getenv("EXTRA_THRESHOLD_BIG0" )
2358 Если (env)
2358   Записывает в es->heur.large_boost_median_test[0] значение strtof(env,NULL)
2359 Записывает в env значение getenv("EXTRA_THRESHOLD_BIG1" )
2359 Если (env)
2359   Записывает в es->heur.large_boost_median_test[1] значение strtof(env,NULL)
2360 Записывает в env значение getenv("EXTRA_THRESHOLD_SMALL0" )
2360 Если (env)
2360   Записывает в es->heur.small_boost_median_test[0] значение strtof(env,NULL)
2361 Записывает в env значение getenv("EXTRA_THRESHOLD_SMALL1" )
2361 Если (env)
2361   Записывает в es->heur.small_boost_median_test[1] значение strtof(env,NULL)
2363 Записывает в env значение getenv("SHORT_BLOCK_PULSES" )
2363 Если (env)
2363   Записывает в es->heur.short_block_pulse_scale значение strtof(env,NULL)
2364 Ветка препроцессора — #if 0
2365   Записывает в env значение getenv("BAND_MASK_8" )
2365   Если (env)
2365     Записывает в es->heur.band_mask_8 [0] значение strtof(env,NULL)
2366   Записывает в env значение getenv("BAND_MASK_4" )
2366   Если (env)
2366     Записывает в es->heur.band_mask_4 [0] значение strtof(env,NULL)
2367   Записывает в env значение getenv("BAND_MASK_2" )
2367   Если (env)
2367     Записывает в es->heur.band_mask_2 [0] значение strtof(env,NULL)
2368   Записывает в env значение getenv("BAND_MASK_1" )
2368   Если (env)
2368     Записывает в es->heur.band_mask_1 [0] значение strtof(env,NULL)
2371 Объявляет — float mantissa_scale[2] = { 1.00,1.00f };
2372 Записывает в env значение getenv("MANTISSA_SCALE_LONG" )
2372 Если (env)
2372   Записывает в mantissa_scale[0] значение strtof(env,NULL)
2373 Записывает в env значение getenv("MANTISSA_SCALE_SHORT" )
2373 Если (env)
2373   Записывает в mantissa_scale[1] значение strtof(env,NULL)
2375 Объявляет — float band_mantissa_base0 = 0, band_mantissa_decay0 = 0;
2376 Объявляет — int band_mantissa_slot=-1;
2378 Записывает в env значение getenv("BAND_MANTISSA_BASE0_I" )
2378 Если (env)
2378   Записывает в band_mantissa_base0 значение strtof(env,NULL)
2379 Записывает в env значение getenv("BAND_MANTISSA_DECAY0_I")
2379 Если (env)
2379   Записывает в band_mantissa_decay0 значение strtof(env,NULL)
2380 Записывает в env значение getenv("BAND_MANTISSA_I" )
2380 Если (env)
2380   Записывает в band_mantissa_slot значение atoi(env)
2382 Цикл — for (int i=0; i < radaudio_rateinfo[0][rate_mode].num_bands; ++i)
2383   Объявляет — F32 base0 = band_mantissa_base [qmode][0][i/4];
2384   Объявляет — F32 base1 = band_mantissa_base [qmode][1][i/4];
2385   Объявляет — F32 decay0 = band_mantissa_decay[qmode][0][i/4];
2386   Объявляет — F32 decay1 = band_mantissa_decay[qmode][1][i/4];
2387   Если (i/4 == band_mantissa_slot)
2388     Записывает в base0 значение band_mantissa_base0
2389     Записывает в decay0 значение band_mantissa_decay0
2391   Обновляет base0 операцией *= с mantissa_scale[0]
2392   Обновляет base1 операцией *= с mantissa_scale[1]
2393   Обновляет decay0 операцией *= с mantissa_scale[0]
2394   Обновляет decay1 операцией *= с mantissa_scale[1]
2396   Записывает в h->mantissa_param[0][i][0] значение (S8) ( base0 * 8 + 0.5)
2397   Записывает в h->mantissa_param[1][i][0] значение (S8) ( base1 * 8 + 0.5)
2398   Записывает в h->mantissa_param[0][i][1] значение (S8) (decay0 * 256 + 0.5)
2399   Записывает в h->mantissa_param[1][i][1] значение (S8) (decay1 * 256 + 0.5)
2402 Объявляет — float pulse_value_lo = 5.0;
2403 Объявляет — float pulse_value_hi = 5.0;
2404 Объявляет — int pulse_range_lo = -1;
2405 Объявляет — int pulse_range_hi = -1;
2407 Записывает в env значение getenv("PULSE_VALUE_LO" )
2407 Если (env)
2407   Записывает в pulse_value_lo значение strtof(env,NULL)
2408 Записывает в pulse_value_hi значение pulse_value_lo
2409 Записывает в env значение getenv("PULSE_VALUE_HI" )
2409 Если (env)
2409   Записывает в pulse_value_hi значение strtof(env,NULL)
2410 Записывает в env значение getenv("PULSE_RANGE_LO" )
2410 Если (env)
2410   Записывает в pulse_range_lo значение atoi(env)
2411 Записывает в env значение getenv("PULSE_RANGE_HI" )
2411 Если (env)
2411   Записывает в pulse_range_hi значение atoi(env)
2413 Объявляет — float subband_scale = 1.0f;
2414 Записывает в env значение getenv("SUBBAND_SCALE" )
2414 Если (env)
2414   Записывает в subband_scale значение strtof(env,NULL)
2415 Цикл — for (int i=0; i < radaudio_rateinfo[0][rate_mode].num_bands; ++i)
2416   Объявляет — float pulses_per = subband_pulses_for_band[rate_mode][qmode][i] * subband_scale;
2417   Если (i >= pulse_range_lo && i <= pulse_range_hi)
2418     Записывает в pulses_per значение linear_remap((float) i, (float) pulse_range_lo, (float) pulse_range_hi, (float) pulse_value_lo, (float) pulse_value_hi)
2420   Объявляет — int predicted_subband_sum = (int) (pulses_per * radaudio_rateinfo[0][rate_mode].num_subbands_for_band[i] + 0.5f);
2421   Записывает в h->subband_predicted_sum[i] значение (U8) RR_MIN(255, predicted_subband_sum)
```

<a id="sym-1519294"></a>

## set_nz_desc

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 2723 · function

```
void set_nz_desc(radaudio_nonzero_blockmode_descriptor nz_desc[NUM_NZ_MODE],U8 nz_correlated_huffman_selectors[NUM_NZ_SELECTOR][NUM_SELECTOR_MODES],int ratemode,int quality_mode)
```

AST · строки 2723–2732

```
2726 Если (quality_mode < 5)
2727   Записывает в quality_mode значение 5
2728 Вызывает memcpy(nz_desc, nz_encode[ratemode][quality_mode], sizeof(nz_desc[0]) * NUM_NZ_MODE)
2729 Вызывает memset(nz_correlated_huffman_selectors, 0, NUM_NZ_SELECTOR*NUM_SELECTOR_MODES)
2730 Вызывает memcpy(nz_correlated_huffman_selectors[HS_COEFF_PAIR], nz_mode_correlated_selectors_pair[ratemode][quality_mode], NUM_SELECTOR_MODES)
2731 Вызывает memcpy(nz_correlated_huffman_selectors[HS_COEFF_BIG ], nz_mode_correlated_selectors_big [ratemode][quality_mode], NUM_SELECTOR_MODES)
```

<a id="sym-1519295"></a>

## radaudio_encode_create_internal

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 2735 · function

```
size_t radaudio_encode_create_internal(radaudio_encoder * rae,U8 header[RADAUDIO_STREAM_HEADER_MAX],int num_channels,int sample_rate,int qmode,float quality_pulse,U32 flags)
```

AST · строки 2735–2871

```
2743 Объявляет — radaudio_encoder_state *es = (radaudio_encoder_state *) rae;
2744 Объявляет — int i, rate_mode;
2745 Объявляет — size_t pack_length, unpack_length;
2747 Если (qmode > 9)
2748   Записывает в qmode значение 9
2749 Если (qmode < 0)
2750   Записывает в qmode значение 0
2754 Записывает в rate_mode значение radaudio_code_sample_rate(sample_rate)
2755 Если (rate_mode < 0)
2756   Возвращает 0
2758 Вызывает memset(es, 0, sizeof(*es))
2760 Записывает в es->quality_mode значение (U8) qmode
2761 Записывает в es->cpu значение cpu_detect()
2763 Записывает в es->num_channels значение num_channels
2764 Записывает в es->sample_rate значение sample_rate
2765 Записывает в es->samprate_mode значение rate_mode
2766 Записывает в es->allow_mid_side значение true
2768 Если (quality_pulse == 0)
2769   Записывает в es->heur.pulse_quality значение pulse_quality_table[es->samprate_mode][es->quality_mode]
2770 Иначе
2771   Записывает в es->heur.pulse_quality значение quality_pulse / 100.0f
2773 Цикл — for (i=0; i < 2; ++i)
2774   Записывает в es->heur.band_exponent_base [i] значение band_exponent_base [rate_mode][i][qmode]
2775   Записывает в es->heur.band_count_exponent[i] значение band_count_exponent[rate_mode][i][qmode]
2776   Записывает в es->heur.quality_weight_low [i] значение quality_weight_low [rate_mode][i][qmode]
2777   Записывает в es->heur.large_boost_median_test[i] значение extra_threshold_big [rate_mode][i][qmode]
2778   Записывает в es->heur.small_boost_median_test[i] значение extra_threshold_small[rate_mode][i][qmode]
2781 Записывает в es->heur.short_block_pulse_scale значение short_block_pulses[rate_mode][qmode]
2783 Записывает в es->heur.side_exp_threshold_all значение 3
2784 Записывает в es->heur.side_exp_start2_all значение 6
2785 Записывает в es->heur.side_exp_threshold значение 2
2786 Записывает в es->heur.side_exp_end_all значение -13
2787 Записывает в es->heur.side_exp_start_all значение -15
2788 Записывает в es->heur.side_exp_start значение -15
2789 Записывает в es->heur.side_exp_start2 значение 4
2790 Записывает в es->heur.side_exp_end значение -13
2792 Записывает в es->heur.mid_side_tiny значение -15
2793 Записывает в es->heur.mid_side_offset значение - 4
2794 Записывает в es->heur.mid_side_threshold значение -16
2795 Записывает в es->heur.mid_side_max_bad_bands значение 6
2797 Записывает в es->heur.expectation_base значение -16
2798 Записывает в es->heur.expectation_scale значение 0.195f
2799 Записывает в es->heur.short_overlap_scale1 значение 1.0f
2800 Записывает в es->heur.short_overlap_scale2 значение 1.0f
2802 Вызывает set_nz_desc(es->nz_desc, es->nz_correlated_huffman_selectors, rate_mode, qmode)
2804 Объявляет — radaudio_stream_header_unpacked h;
2805 Вызывает memset(&h, 0, sizeof(h))
2807 Записывает в h.num_channels значение num_channels
2808 Записывает в h.sample_rate значение sample_rate
2809 Записывает в h.version значение ENCODER_VERSION
2810 Записывает в h.bytes_bias значение header_size_bias[qmode]
2811 Вызывает compute_bias_set(&es->biases, h.bytes_bias)
2813 Цикл — for (i=0; i < radaudio_rateinfo[0][rate_mode].num_bands; ++i)
2814   Объявляет — F32 base0,base1,decay0,decay1;
2815   Если (flags & RADAUDIO_ENC_FLAG_improve_seamless_loop)
2816     Записывает в base0 значение band_mantissa_base_improved_short_dc [qmode][0][i/4]
2817     Записывает в base1 значение band_mantissa_base_improved_short_dc [qmode][1][i/4]
2818     Записывает в decay0 значение band_mantissa_decay_improved_short_dc[qmode][0][i/4]
2819     Записывает в decay1 значение band_mantissa_decay_improved_short_dc[qmode][1][i/4]
2820   Иначе
2821     Записывает в base0 значение band_mantissa_base [qmode][0][i/4]
2822     Записывает в base1 значение band_mantissa_base [qmode][1][i/4]
2823     Записывает в decay0 значение band_mantissa_decay[qmode][0][i/4]
2824     Записывает в decay1 значение band_mantissa_decay[qmode][1][i/4]
2827   Записывает в h.mantissa_param[0][i][0] значение (S8) ( base0 * 8 + 0.5)
2828   Записывает в h.mantissa_param[1][i][0] значение (S8) ( base1 * 8 + 0.5)
2829   Записывает в h.mantissa_param[0][i][1] значение (S8) (decay0 * 256 + 0.5)
2830   Записывает в h.mantissa_param[1][i][1] значение (S8) (decay1 * 256 + 0.5)
2833 Цикл — for (i=0; i < radaudio_rateinfo[0][rate_mode].num_bands; ++i)
2834   Объявляет — float pulses_per = subband_pulses_for_band[rate_mode][qmode][i];
2835   Объявляет — int predicted_subband_sum = (int) (pulses_per * radaudio_rateinfo[0][rate_mode].num_subbands_for_band[i] + 0.5f);
2836   Записывает в h.subband_predicted_sum[i] значение (U8) RR_MIN(255, predicted_subband_sum)
2839 Цикл — for (i=0; i < NUM_NZ_MODE; ++i)
2840   Записывает в h.nzmode_num64[i] значение es->nz_desc[i].num_8byte_chunks
2841   Цикл — for (int j=0; j < MAX_NZ_BLOCKS; ++j)
2842     Записывает в h.nzmode_huff[i][j] значение es->nz_desc[i].huffman_table_for_chunk[j] | (es->nz_desc[i].invert_chunk[j] ? NZ_MODE_INVERT : 0)
2844 Цикл — for (int j=0; j < NUM_NZ_SELECTOR; ++j)
2845   Цикл — for (i=0; i < NUM_SELECTOR_MODES; ++i)
2846     Записывает в h.nzmode_selectors[j][i] значение es->nz_correlated_huffman_selectors[j][i]
2848 Ветка препроцессора — #ifdef RADAUDIO_DEVELOPMENT
2849   Вызывает radaudio_load_heuristics_from_environment_variables(es, &h)
2852 Записывает в pack_length значение radaudio_pack_stream_header(header, &h)
2853 Если (pack_length == 0)
2854   Возвращает 0
2856 Записывает в unpack_length значение radaudio_unpack_stream_header(header, RADAUDIO_STREAM_HEADER_MAX, &h)
2857 Если (unpack_length != pack_length)
2858   Возвращает 0
2861 Вызывает memcpy(es->subband_predicted_sum, h.subband_predicted_sum, 24)
2862 Вызывает memcpy(es->mantissa_param , h.mantissa_param , sizeof(es->mantissa_param ))
2863 Вызывает memcpy(es->subband_bias , h.subband_bias , 24*sizeof(es->subband_bias[0]))
2865 Цикл — for (i=0; i < 2; ++i)
2866   Записывает в es->info[i] значение &radaudio_rateinfo[i][es->samprate_mode]
2868 Вызывает radaudio_init_nz_desc(es->nz_desc)
2870 Возвращает unpack_length
```

<a id="sym-1519296"></a>

## radaudio_encode_create

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 2873 · function

```
size_t radaudio_encode_create(radaudio_encoder * es,U8 header[RADAUDIO_STREAM_HEADER_MAX],int num_channels,int sample_rate,int quality,U32 flags)
```

Возвращает результат radaudio_encode_create_internal с аргументами es, header, num_channels, sample_rate, quality, 0.0f, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2873–2876

```
2875 Возвращает radaudio_encode_create_internal(es, header, num_channels, sample_rate, quality, 0.0f, flags)
```

<a id="sym-1519297"></a>

## RadAudioCompressGetProfileData

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 2880 · function

```
int RadAudioCompressGetProfileData(radaudio_encoder * hradaud,radaudio_eprofile_value * profile,int num_profile)
```

AST с фрагментами · строки 2880–2894

```
2882 Объявляет — radaudio_encoder_state *es = (radaudio_encoder_state *) hradaud;
2883 Объявляет — int n = RR_MIN(num_profile, PROF_total_count);
2884 Объявляет — static const char *names[] = { #define PROF(x) #x, PROFILE_ZONES() #undef PROF };
2889 Цикл — for (int i=0; i < n; ++i)
2890   Записывает в profile[i].name значение names[i]
2891   Записывает в profile[i].time значение rrTicksToSeconds(es->profile_times[i])
2893 Возвращает n
```

<a id="sym-1519298"></a>

## RadAudioCompressGetProfileData

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.c, строка 2896 · function

```
int RadAudioCompressGetProfileData(radaudio_encoder * hradaud,radaudio_eprofile_value * profile,int num_profile)
```

AST · строки 2896–2900

```
2898 Вызывает RR_UNUSED_VARIABLE(hradaud)
2898 Вызывает RR_UNUSED_VARIABLE(profile)
2898 Вызывает RR_UNUSED_VARIABLE(num_profile)
2899 Возвращает 0
```

<a id="sym-1519299"></a>

## radaudio_encode_create

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.h, строка 82 · prototype

```
RADDEFSTART RADDEFFUNC size_t radaudio_encode_create(radaudio_encoder * rae,U8 header[RADAUDIO_STREAM_HEADER_MAX],int num_channels,int sample_rate,int quality,U32 flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519300"></a>

## radaudio_encode_block

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.h, строка 116 · prototype

```
RADDEFFUNC int radaudio_encode_block(radaudio_encoder * es,float * input,size_t input_len,size_t * offset,unsigned char * encode_buffer,size_t encode_buffer_size)
```

Комментарий исходника

```
radaudio_encode_block()

Generate a block of audio data in RADaudio format.

Pass in a radaudio_encoder initialized by radaudio_encode_init.

- `encode_buffer`     :  storage where the encoder will write compressed data
- `encode_buffer_max` :  size of encode buffer
- `input`             :  an array of audio samples
- values from [-1..1] (can exceed this range, but will distort if you go too far)
- for stereo input, interleave the channels in a single array
- `input_len`         :  the number of mono samples or stereo sample pairs in the input
- `offset`            :  the current encoding offset within the input buffer (in mono samples or stereo pairs)
- initialize to 0 for the first call
- the encoder will encode samples in the range up to [offset-1024, offset+1024)
- the encoder will potentially look at samples up to [offset-1024, offset+2047)
- the encoder will update `*offset` to reflect the number of samples partially encoded
- samples up to `*offset` are only fully encoded after the NEXT encoder step

returns:
n > 0                   number of bytes of data output for this block
RADAUDIOENC_AT_EOF                at end of stream, previously generated block is last block
RADAUDIOENC_INSUFFICIENT_BUFFER   if output buffer isn't large enough
RADAUDIOENC_INTERNAL_ERROR        an internal error occurred. this is probably a bug
```

<a id="sym-1519301"></a>

## radaudio_encode_block_ext

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.h, строка 205 · prototype

```
RADDEFFUNC int radaudio_encode_block_ext(radaudio_encoder * es,float * input,size_t input_len,size_t * offset,unsigned char * encode_buffer,size_t encode_buffer_size,radaudio_encode_info * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519302"></a>

## radaudio_determine_preferred_first_block_length

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.h, строка 218 · prototype

```
RADDEFFUNC radaudio_blocktype radaudio_determine_preferred_first_block_length(radaudio_encoder * rae,F32 * input,size_t input_len)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519288)

Комментарий исходника

```
determine the preferred blocktype for the first block in the stream;
pass this in as radaudio_encode_info.force_first_blocktype.
you can specify a different value than this function returns by overriding radaudio_encode_info,
but specifying long when short is requested will decrease quality, and
specifying short when long is requested will increase rate
```

<a id="sym-1519303"></a>

## radaudio_determine_preferred_next_block_length

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder.h, строка 227 · prototype

```
RADDEFFUNC int radaudio_determine_preferred_next_block_length(radaudio_encoder * rae,radaudio_blocktype firsttype,F32 * input,size_t input_len,size_t offset)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519287)

Комментарий исходника

```
determine the preferred blocktype for the next block in the stream;
this is stateful; it assumes `offset` points into the middle of the block to encode, as described for encode_block
you can specify a different value than this function returns by overriding radaudio_encode_info,
but specifying long when short is requested will decrease quality, and
specifying short when long is requested will increase rate
```

<a id="sym-1519304"></a>

## radaudio_encode_create_internal

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_internal.h, строка 124 · prototype

```
RADDEFFUNC size_t radaudio_encode_create_internal(radaudio_encoder * es,unsigned char header[64],int num_channels,int sample_rate,int quality,float pulse_quality_override,U32 flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519305"></a>

## RadAudioCompressGetProfileData

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_internal.h, строка 136 · prototype

```
RADDEFFUNC int RadAudioCompressGetProfileData(radaudio_encoder * hradaud,radaudio_eprofile_value * profile,int num_profile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519306"></a>

## radaudio_hack_encoder

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_internal.h, строка 138 · prototype

```
RADDEFFUNC void radaudio_hack_encoder(int * data,U8 * small,U8 * large)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519307"></a>

## radaudio_dummy_encode_neon

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 11 · function

```
int radaudio_dummy_encode_neon(void)
```

AST · строки 11–11

```
11 Возвращает 0
```

<a id="sym-1519308"></a>

## radaudio_neon_compute_best_quantized_coeff16_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 17 · function

```
void radaudio_neon_compute_best_quantized_coeff16_loop(S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

AST · строки 17–55

```
19 Объявляет — float32x4x4_t data = vld1q_f32_x4(ncoeff);
21 Цикл — for (int q=0; q < num_quantizers; ++q, quantizer += step_quantizer)
22   Объявляет — float32x4_t v0f = vrndnq_f32(vmulq_n_f32(data.val[0], quantizer));
23   Объявляет — float32x4_t v1f = vrndnq_f32(vmulq_n_f32(data.val[1], quantizer));
24   Объявляет — float32x4_t v2f = vrndnq_f32(vmulq_n_f32(data.val[2], quantizer));
25   Объявляет — float32x4_t v3f = vrndnq_f32(vmulq_n_f32(data.val[3], quantizer));
27   Объявляет — float32x4_t sum2_0 = vdupq_n_f32(1.0e-20f);
28   Объявляет — float32x4_t sum2_1 = vaddq_f32(sum2_0, vmulq_f32(v0f, v0f));
29   Объявляет — float32x4_t sum2_2 = vaddq_f32(sum2_1, vmulq_f32(v1f, v1f));
30   Объявляет — float32x4_t sum2_3 = vaddq_f32(sum2_2, vmulq_f32(v2f, v2f));
31   Объявляет — float32x4_t sum2_4 = vaddq_f32(sum2_3, vmulq_f32(v3f, v3f));
32   Объявляет — float sum2 = vpadds_f32(vadd_f32(vget_low_f32(sum2_4), vget_high_f32(sum2_4)));
34   Объявляет — float32x4_t dotproduct_1 = vmulq_f32(data.val[0], v0f) ;
35   Объявляет — float32x4_t dotproduct_2 = vaddq_f32(dotproduct_1, vmulq_f32(data.val[1], v1f));
36   Объявляет — float32x4_t dotproduct_3 = vaddq_f32(dotproduct_2, vmulq_f32(data.val[2], v2f));
37   Объявляет — float32x4_t dotproduct_4 = vaddq_f32(dotproduct_3, vmulq_f32(data.val[3], v3f));
38   Объявляет — float dotproduct = vpadds_f32(vadd_f32(vget_low_f32(dotproduct_4), vget_high_f32(dotproduct_4)));
40   Объявляет — float err2 = (dotproduct * dotproduct) / sum2;
41   Если (err2 > best_so_far)
42     Записывает в best_so_far значение err2
43     Объявляет — int32x4_t v0 = vcvtq_s32_f32(v0f);
44     Объявляет — int32x4_t v1 = vcvtq_s32_f32(v1f);
45     Объявляет — int32x4_t v2 = vcvtq_s32_f32(v2f);
46     Объявляет — int32x4_t v3 = vcvtq_s32_f32(v3f);
47     Объявляет — int16x8x2_t v = { vcombine_s16(vqmovn_s32(v0), vqmovn_s32(v1)), vcombine_s16(vqmovn_s32(v2), vqmovn_s32(v3)), };
52     Вызывает vst1q_s16_x2(best_quantized, v)
```

<a id="sym-1519309"></a>

## interleave16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 58 · function

```
uint16x8_t interleave16(uint16x8_t a,uint16x8_t b)
```

Возвращает результат vtrn1q_u16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает vtrn1q_u16(a, b)
```

<a id="sym-1519310"></a>

## interleave32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 59 · function

```
uint16x8_t interleave32(uint16x8_t a,uint16x8_t b)
```

AST · строки 59–59

```
59 Возвращает vreinterpretq_u16_u32(vtrn1q_u32(vreinterpretq_u32_u16(a), vreinterpretq_u32_u16(b)))
```

<a id="sym-1519311"></a>

## interleave64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 60 · function

```
uint16x8_t interleave64(uint16x8_t a,uint16x8_t b)
```

AST · строки 60–60

```
60 Возвращает vreinterpretq_u16_u64(vtrn1q_u64(vreinterpretq_u64_u16(a), vreinterpretq_u64_u16(b)))
```

<a id="sym-1519312"></a>

## radaudio_neon_find_median_4th_of_8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 64 · function

```
int radaudio_neon_find_median_4th_of_8(S16 * data)
```

AST · строки 64–107

```
66 Объявляет — uint16x8_t vdata = vreinterpretq_u16_s16(vld1q_s16(data));
67 Объявляет — uint16x8_t t, a, b;
70 Записывает в t значение vrev32q_u16(vdata)
71 Записывает в a значение vminq_u16(vdata, t)
72 Записывает в b значение vmaxq_u16(vdata, t)
73 Записывает в vdata значение interleave16(a, b)
76 Записывает в t значение vrev64q_u16(vdata)
77 Записывает в a значение vminq_u16(vdata, t)
78 Записывает в b значение vmaxq_u16(vdata, t)
79 Записывает в vdata значение interleave32(a, b)
82 Записывает в t значение vrev32q_u16(vdata)
83 Записывает в a значение vminq_u16(vdata, t)
84 Записывает в b значение vmaxq_u16(vdata, t)
85 Записывает в vdata значение interleave16(a, b)
88 Записывает в t значение vrev64q_u16(vdata)
89 Записывает в t значение vcombine_u16(vget_high_u16(t), vget_low_u16(t))
90 Записывает в a значение vminq_u16(vdata, t)
91 Записывает в b значение vmaxq_u16(vdata, t)
92 Записывает в vdata значение interleave64(a, b)
95 Записывает в t значение vreinterpretq_u16_u32(vrev64q_u32(vreinterpretq_u32_u16(vdata)))
96 Записывает в a значение vminq_u16(vdata, t)
97 Записывает в b значение vmaxq_u16(vdata, t)
98 Записывает в vdata значение interleave32(a, b)
101 Записывает в t значение vrev32q_u16(vdata)
102 Записывает в a значение vminq_u16(vdata, t)
106 Возвращает vgetq_lane_u16(a, 4)
```

<a id="sym-1519313"></a>

## rrPopCnt32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 110 · function

```
RADINLINE U32 rrPopCnt32(U32 v)
```

AST · строки 110–117

```
113 Записывает в v значение v - ((v >> 1) & 0x55555555)
114 Записывает в v значение (v & 0x33333333) + ((v >> 2) & 0x33333333)
115 Объявляет — U32 c = (((v + (v >> 4)) & 0xF0F0F0F) * 0x1010101) >> 24;
116 Возвращает c
```

<a id="sym-1519314"></a>

## radaudio_neon_find_median_8th_of_16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.c, строка 122 · function

```
int radaudio_neon_find_median_8th_of_16(S16 * data)
```

AST · строки 122–175

```
124 Объявляет — int n = 0;
126 Объявляет — int16x8x2_t v = vld1q_s16_x2(data);
127 Объявляет — uint16x8_t v0 = vreinterpretq_u16_s16(v.val[0]);
128 Объявляет — uint16x8_t v1 = vreinterpretq_u16_s16(v.val[1]);
134 Объявляет — static const uint16_t pos0_source[8] = { 0x0080, 0x0040, 0x0020, 0x0010, 0x0008, 0x0004, 0x0002, 0x0001 };
135 Объявляет — static const uint16_t pos1_source[8] = { 0x8000, 0x4000, 0x2000, 0x1000, 0x0800, 0x0400, 0x0200, 0x0100 };
137 Объявляет — const uint16x8_t pos0 = vld1q_u16(pos0_source);
138 Объявляет — const uint16x8_t pos1 = vld1q_u16(pos1_source);
141 Цикл с условием — while (n <= 8)
144   Объявляет — uint16_t min = vminvq_u16(vpminq_u16(v0, v1));
147   Объявляет — uint16x8_t mask0 = vceqq_u16(v0, vdupq_n_u16(min));
148   Объявляет — uint16x8_t mask1 = vceqq_u16(v1, vdupq_n_u16(min));
151   Объявляет — uint16x8_t bits0 = vandq_u16(pos0, mask0);
152   Объявляет — uint16x8_t bits1 = vandq_u16(pos1, mask1);
153   Объявляет — uint16_t count = vaddvq_u16(vpaddq_u16(bits0, bits1));
155   Ветка препроцессора — #ifdef _MSC_VER
156     Обновляет n операцией += с rrPopCnt32(count)
157     Ветка препроцессора — #else
158       Обновляет n операцией += с __builtin_popcount(count)
162   Если (n > 8)
164     Возвращает min
168   Записывает в v0 значение vorrq_u16(v0, mask0)
169   Записывает в v1 значение vorrq_u16(v1, mask1)
174 Возвращает vminvq_u16(vpminq_u16(v0, v1))
```

<a id="sym-1519315"></a>

## radaudio_neon_compute_best_quantized_coeff16_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.h, строка 17 · prototype

```
void radaudio_neon_compute_best_quantized_coeff16_loop(S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519308)

<a id="sym-1519316"></a>

## radaudio_neon_find_median_4th_of_8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.h, строка 19 · prototype

```
int radaudio_neon_find_median_4th_of_8(S16 * data)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519312)

<a id="sym-1519317"></a>

## radaudio_neon_find_median_8th_of_16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_neon.h, строка 20 · prototype

```
int radaudio_neon_find_median_8th_of_16(S16 * data)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519314)

<a id="sym-1519318"></a>

## radaudio_dummy_encode_sse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 11 · function

```
int radaudio_dummy_encode_sse(void)
```

AST · строки 11–11

```
11 Возвращает 0
```

<a id="sym-1519319"></a>

## radaudio_sse2_compute_best_quantized_coeff16_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 49 · function

```
void radaudio_sse2_compute_best_quantized_coeff16_loop(S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

AST · строки 49–89

```
51 Объявляет — float4 data0 = _mm_loadu_ps(ncoeff + 0);
52 Объявляет — float4 data1 = _mm_loadu_ps(ncoeff + 4);
53 Объявляет — float4 data2 = _mm_loadu_ps(ncoeff + 8);
54 Объявляет — float4 data3 = _mm_loadu_ps(ncoeff + 12);
55 Цикл — for (int q=0; q < num_quantizers; ++q, quantizer += step_quantizer)
56   Объявляет — float4 quant = _mm_set1_ps(quantizer);
57   Объявляет — int4x32 v0 = _mm_cvtps_epi32(_mm_mul_ps(data0, quant));
58   Объявляет — int4x32 v1 = _mm_cvtps_epi32(_mm_mul_ps(data1, quant));
59   Объявляет — int4x32 v2 = _mm_cvtps_epi32(_mm_mul_ps(data2, quant));
60   Объявляет — int4x32 v3 = _mm_cvtps_epi32(_mm_mul_ps(data3, quant));
61   Объявляет — float4 v0f = _mm_cvtepi32_ps(v0);
62   Объявляет — float4 v1f = _mm_cvtepi32_ps(v1);
63   Объявляет — float4 v2f = _mm_cvtepi32_ps(v2);
64   Объявляет — float4 v3f = _mm_cvtepi32_ps(v3);
65   Объявляет — float4 sum2_0 = _mm_set1_ps(1.0e-20f);
66   Объявляет — float4 sum2_1 = _mm_add_ps(sum2_0, _mm_mul_ps( v0f, v0f));
67   Объявляет — float4 sum2_2 = _mm_add_ps(sum2_1, _mm_mul_ps( v1f, v1f));
68   Объявляет — float4 sum2_3 = _mm_add_ps(sum2_2, _mm_mul_ps( v2f, v2f));
69   Объявляет — float4 sum2_4 = _mm_add_ps(sum2_3, _mm_mul_ps( v3f, v3f));
70   Объявляет — float4 sum2_8 = _mm_add_ps(sum2_4, _mm_shuffle_ps_mine(sum2_4, MY_SHUFFLE(2,3,0,1)));
71   Объявляет — float4 sum2_16 = _mm_add_ps(sum2_8, _mm_shuffle_ps_mine(sum2_8, MY_SHUFFLE(1,0,3,2)));
73   Объявляет — float4 dotproduct_1 = _mm_mul_ps(data0, v0f) ;
74   Объявляет — float4 dotproduct_2 = _mm_add_ps(dotproduct_1, _mm_mul_ps(data1, v1f));
75   Объявляет — float4 dotproduct_3 = _mm_add_ps(dotproduct_2, _mm_mul_ps(data2, v2f));
76   Объявляет — float4 dotproduct_4 = _mm_add_ps(dotproduct_3, _mm_mul_ps(data3, v3f));
77   Объявляет — float4 dotproduct_8 = _mm_add_ps(dotproduct_4, _mm_shuffle_ps_mine(dotproduct_4, MY_SHUFFLE(2,3,0,1)));
78   Объявляет — float4 dotproduct_16 = _mm_add_ps(dotproduct_8, _mm_shuffle_ps_mine(dotproduct_8, MY_SHUFFLE(1,0,3,2)));
80   Объявляет — float4 err2_sse = _mm_div_ss(_mm_mul_ps(dotproduct_16, dotproduct_16), sum2_16);
81   Объявляет — float err2 = _mm_cvtss_f32(err2_sse);
83   Если (err2 > best_so_far)
84     Записывает в best_so_far значение err2
85     Вызывает _mm_storeu_si128((int8x16 *) (best_quantized+0), _mm_packs_epi32(v0,v1))
86     Вызывает _mm_storeu_si128((int8x16 *) (best_quantized+8), _mm_packs_epi32(v2,v3))
```

<a id="sym-1519320"></a>

## radaudio_sse2_fabs_coefficients

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 91 · function

```
void radaudio_sse2_fabs_coefficients(float * absval,float * data,int num_coeff)
```

AST · строки 91–123

```
93 Если (num_coeff == 16)
95   Объявляет — float4 data0 = _mm_loadu_ps(data+ 0);
96   Объявляет — float4 data1 = _mm_loadu_ps(data+ 4);
97   Объявляет — float4 data2 = _mm_loadu_ps(data+ 8);
98   Объявляет — float4 data3 = _mm_loadu_ps(data+12);
100   Объявляет — float4 abs0 = _mm_and_ps(data0, ps(_mm_set1_epi32(0x7fffffff)));
101   Объявляет — float4 abs1 = _mm_and_ps(data1, ps(_mm_set1_epi32(0x7fffffff)));
102   Объявляет — float4 abs2 = _mm_and_ps(data2, ps(_mm_set1_epi32(0x7fffffff)));
103   Объявляет — float4 abs3 = _mm_and_ps(data3, ps(_mm_set1_epi32(0x7fffffff)));
105   Вызывает _mm_storeu_ps(absval+ 0, abs0)
106   Вызывает _mm_storeu_ps(absval+ 4, abs1)
107   Вызывает _mm_storeu_ps(absval+ 8, abs2)
108   Вызывает _mm_storeu_ps(absval+12, abs3)
109 Иначе
109   Если (num_coeff == 8)
110     Объявляет — float4 data0 = _mm_loadu_ps(data+ 0);
111     Объявляет — float4 data1 = _mm_loadu_ps(data+ 4);
112     Объявляет — float4 abs0 = _mm_and_ps(data0, ps(_mm_set1_epi32(0x7fffffff)));
113     Объявляет — float4 abs1 = _mm_and_ps(data1, ps(_mm_set1_epi32(0x7fffffff)));
114     Вызывает _mm_storeu_ps(absval+0, abs0)
115     Вызывает _mm_storeu_ps(absval+4, abs1)
116   Иначе
117     Цикл — for (int i=0; i < num_coeff; i += 4)
118       Объявляет — float4 data0 = _mm_loadu_ps(data+ 0);
119       Объявляет — float4 abs0 = _mm_and_ps(data0, ps(_mm_set1_epi32(0x7fffffff)));
120       Вызывает _mm_storeu_ps(absval+i, abs0)
```

<a id="sym-1519321"></a>

## radaudio_sse4_find_median_4th_of_8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 142 · function

```
int radaudio_sse4_find_median_4th_of_8(S16 * data)
```

AST · строки 142–177

```
144 Объявляет — int16x8 select_index = _mm_setr_epi8( 2,3,2,3, 2,3,2,3, 2,3,2,3, 2,3,2,3 );
145 Объявляет — int8x16 index_of_lane = _mm_setr_epi16(0,1,2,3,4,5,6,7);
147 Объявляет — int8x16 v0 = _mm_loadu_si128((int8x16 *) data);
150 Объявляет — int8x16 min0 = _mm_minpos_epu16(v0);
153 Объявляет — int8x16 idx0 = _mm_shuffle_epi8(min0, select_index);
156 Объявляет — int8x16 mask0 = _mm_cmpeq_epi16(idx0, index_of_lane);
159 Объявляет — int8x16 v1 = _mm_or_si128(v0,mask0);
162 Объявляет — int8x16 min1 = _mm_minpos_epu16(v1);
163 Объявляет — int8x16 idx1 = _mm_shuffle_epi8(min1, select_index);
164 Объявляет — int8x16 v2 = _mm_or_si128(v1,_mm_cmpeq_epi16(idx1, index_of_lane));
166 Объявляет — int8x16 min2 = _mm_minpos_epu16(v2);
167 Объявляет — int8x16 idx2 = _mm_shuffle_epi8(min2, select_index);
168 Объявляет — int8x16 v3 = _mm_or_si128(v2,_mm_cmpeq_epi16(idx2, index_of_lane));
170 Объявляет — int8x16 min3 = _mm_minpos_epu16(v3);
171 Объявляет — int8x16 idx3 = _mm_shuffle_epi8(min3, select_index);
172 Объявляет — int8x16 v4 = _mm_or_si128(v3,_mm_cmpeq_epi16(idx3, index_of_lane));
175 Объявляет — int8x16 min4 = _mm_minpos_epu16(v4);
176 Возвращает _mm_extract_epi16(min4, 0)
```

<a id="sym-1519322"></a>

## findnth_of_8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 179 · function

```
int findnth_of_8(int8x16 value,int n)
```

AST · строки 179–207

```
181 Объявляет — int16x8 select_index = _mm_setr_epi8( 2,3,2,3, 2,3,2,3, 2,3,2,3, 2,3,2,3 );
182 Объявляет — int8x16 index_of_lane = _mm_setr_epi16(0,1,2,3,4,5,6,7);
185 Объявляет — int8x16 v0 = value;
188 Цикл с условием — while (n >= 2)
189   Объявляет — int8x16 min0 = _mm_minpos_epu16(v0);
190   Объявляет — int8x16 idx0 = _mm_shuffle_epi8(min0, select_index);
191   Объявляет — int8x16 v1 = _mm_or_si128(v0,_mm_cmpeq_epi16(idx0, index_of_lane));
192   Объявляет — int8x16 min1 = _mm_minpos_epu16(v1);
193   Объявляет — int8x16 idx1 = _mm_shuffle_epi8(min1, select_index);
194   Объявляет — int8x16 v2 = _mm_or_si128(v1,_mm_cmpeq_epi16(idx1, index_of_lane));
195   Записывает в v0 значение v2
196   Обновляет n операцией -= с 2
198 Если (n >= 1)
199   Объявляет — int8x16 min3 = _mm_minpos_epu16(v0);
200   Объявляет — int8x16 idx3 = _mm_shuffle_epi8(min3, select_index);
201   Объявляет — int8x16 v4 = _mm_or_si128(v0,_mm_cmpeq_epi16(idx3, index_of_lane));
202   Записывает в v0 значение v4
205 Объявляет — int8x16 min4 = _mm_minpos_epu16(v0);
206 Возвращает _mm_extract_epi16(min4, 0)
```

<a id="sym-1519323"></a>

## radaudio_sse4_findnth_of_8_or_less

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 209 · function

```
int radaudio_sse4_findnth_of_8_or_less(S16 * data,int count,int n)
```

AST · строки 209–224

```
211 Вызывает rrAssert(n < count)
214 Объявляет — int8x16 vbase = _mm_loadu_si128((int8x16 *) data);
217 Объявляет — int8x16 mask = _mm_cmpgt_epi16(_mm_setr_epi16(0,1,2,3,4,5,6,7), _mm_set1_epi16((S16) count-1));
220 Объявляет — int8x16 v0 = _mm_or_si128(vbase, mask);
223 Возвращает findnth_of_8(v0, n)
```

<a id="sym-1519324"></a>

## radaudio_sse4popcnt_find_median_8th_of_16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.c, строка 239 · function

```
int radaudio_sse4popcnt_find_median_8th_of_16(S16 * data)
```

AST · строки 239–286

```
241 Объявляет — int n=0;
243 Объявляет — int8x16 v0 = _mm_loadu_si128((int8x16 *) (data+0));
244 Объявляет — int8x16 v1 = _mm_loadu_si128((int8x16 *) (data+8));
255 Цикл с условием — while (n <= 8)
257   Объявляет — int8x16 min0 = _mm_minpos_epu16(_mm_min_epu16(v0,v1));
260   Объявляет — int8x16 minlo = _mm_shufflelo_epi16(min0, MY_SHUFFLE(0,0,0,0));
261   Объявляет — float4 minlof = _mm_castsi128_ps(minlo);
262   Объявляет — int8x16 minall = _mm_castps_si128(_mm_movelh_ps(minlof,minlof));
265   Объявляет — int8x16 mask0 = _mm_cmpeq_epi16(v0, minall);
266   Объявляет — int8x16 mask1 = _mm_cmpeq_epi16(v1, minall);
269   Объявляет — int16x8 merged = _mm_or_si128(_mm_and_si128(mask0, _mm_set1_epi16(0x00ff)), _mm_and_si128(mask1, _mm_set1_epi16(0xff00)));
271   Обновляет n операцией += с __popcnt(_mm_movemask_epi8(merged))
274   Если (n > 8)
275     Возвращает _mm_extract_epi16(minall, 0)
279   Записывает в v0 значение _mm_or_si128(v0, mask0)
280   Записывает в v1 значение _mm_or_si128(v1, mask1)
285 Возвращает _mm_extract_epi16(_mm_minpos_epu16(_mm_min_epu16(v0,v1)), 0)
```

<a id="sym-1519325"></a>

## radaudio_sse2_compute_best_quantized_coeff16_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.h, строка 20 · prototype

```
void radaudio_sse2_compute_best_quantized_coeff16_loop(S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519319)

<a id="sym-1519326"></a>

## radaudio_sse2_compute_best_quantized_coeff8_loop

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.h, строка 21 · prototype

```
void radaudio_sse2_compute_best_quantized_coeff8_loop(S16 best_quantized[],F32 best_so_far,F32 ncoeff[],F32 quantizer,F32 step_quantizer,int num_quantizers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519327"></a>

## radaudio_sse2_fabs_coefficients

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.h, строка 23 · prototype

```
void radaudio_sse2_fabs_coefficients(float * absval,float * data,int num_coeff)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519320)

<a id="sym-1519328"></a>

## radaudio_sse4_find_median_4th_of_8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.h, строка 24 · prototype

```
int radaudio_sse4_find_median_4th_of_8(S16 * data)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519321)

<a id="sym-1519329"></a>

## radaudio_sse4_findnth_of_8_or_less

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.h, строка 25 · prototype

```
int radaudio_sse4_findnth_of_8_or_less(S16 * data,int count,int n)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519323)

<a id="sym-1519330"></a>

## radaudio_sse4popcnt_find_median_8th_of_16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_encoder_sse.h, строка 26 · prototype

```
int radaudio_sse4popcnt_find_median_8th_of_16(S16 * data)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519324)

<a id="sym-1519331"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::ElemF32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 64 · function

```
radaudio_fft_impl::__anon79f76e0f0111::ElemF32::ElemF32()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1519332"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::ElemF32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 65 · function

```
radaudio_fft_impl::__anon79f76e0f0111::ElemF32::ElemF32(float f)
```

AST · строки 65–65

```
65 Инициализирует — : v(f)
65 Пустое тело функции.
```

<a id="sym-1519333"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::load

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 67 · function

```
ElemF32 radaudio_fft_impl::__anon79f76e0f0111::ElemF32::load(float const * ptr)
```

Возвращает результат ElemF32 с аргументами *ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ElemF32(*ptr)
```

<a id="sym-1519334"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::store

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 68 · function

```
void radaudio_fft_impl::__anon79f76e0f0111::ElemF32::store(float * ptr)
```

AST · строки 68–68

```
68 Записывает в *ptr значение v
```

<a id="sym-1519335"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::operator +

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 70 · function

```
ElemF32 radaudio_fft_impl::__anon79f76e0f0111::ElemF32::operator +(ElemF32 b) const
```

Возвращает результат ElemF32 с аргументами v + b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает ElemF32(v + b.v)
```

<a id="sym-1519336"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::operator -

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 71 · function

```
ElemF32 radaudio_fft_impl::__anon79f76e0f0111::ElemF32::operator -(ElemF32 b) const
```

Возвращает результат ElemF32 с аргументами v - b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает ElemF32(v - b.v)
```

<a id="sym-1519337"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::operator *

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 72 · function

```
ElemF32 radaudio_fft_impl::__anon79f76e0f0111::ElemF32::operator *(ElemF32 b) const
```

Возвращает результат ElemF32 с аргументами v * b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает ElemF32(v * b.v)
```

<a id="sym-1519338"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 74 · function

```
ElemF32 radaudio_fft_impl::__anon79f76e0f0111::ElemF32::reverse() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 74–74

```
74 Возвращает *this
```

<a id="sym-1519339"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::radix2_twiddle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 76 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anon79f76e0f0111::ElemF32::radix2_twiddle(ElemF32 & ar,ElemF32 & ai,ElemF32 & br,ElemF32 & bi,ElemF32 wr,ElemF32 wi)
```

Передаёт управление radix2_twiddle_unfused с аргументами ar, ai, br, bi, wr, wi. Сам вызов записан как отдельная инструкция.

AST · строки 76–81

```
80 Вызывает radix2_twiddle_unfused(ar, ai, br, bi, wr, wi)
```

<a id="sym-1519340"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::load_deinterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 83 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anon79f76e0f0111::ElemF32::load_deinterleave(ElemF32 & re,ElemF32 & im,float const * ptr)
```

AST · строки 83–87

```
85 Записывает в re.v значение ptr[0]
86 Записывает в im.v значение ptr[1]
```

<a id="sym-1519341"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::bitrev_initial_radix4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 89 · function

```
size_t radaudio_fft_impl::__anon79f76e0f0111::ElemF32::bitrev_initial_radix4(float * out,float const * in,size_t N,FftSign sign)
```

AST · строки 89–166

```
91 Объявляет — size_t Nbits = rrCtz64(N);
92 Объявляет — size_t shift_amt = kMaxFFTLog2 - Nbits;
93 Объявляет — size_t step = N / 4;
95 Объявляет — float const * inA = in;
96 Объявляет — float const * inB = in + burst_swizzle(2 * step);
97 Объявляет — float const * inC = in + burst_swizzle(1 * step);
98 Объявляет — float const * inD = in + burst_swizzle(3 * step);
102 Если (sign == FftSign_Positive)
103   Вызывает swap(inC, inD)
107 Цикл — for (size_t i = 0; i < N; i += 4)
109   Объявляет — size_t is = burst_swizzle(i);
110   Объявляет — size_t j = s_bit_reverse[i] >> shift_amt;
111   Объявляет — size_t js = burst_swizzle(j);
113   Объявляет — float ar = inA[js + 0*kBurstSize];
114   Объявляет — float ai = inA[js + 1*kBurstSize];
115   Объявляет — float br = inB[js + 0*kBurstSize];
116   Объявляет — float bi = inB[js + 1*kBurstSize];
117   Объявляет — float cr = inC[js + 0*kBurstSize];
118   Объявляет — float ci = inC[js + 1*kBurstSize];
119   Объявляет — float dr = inD[js + 0*kBurstSize];
120   Объявляет — float di = inD[js + 1*kBurstSize];
122   Вызывает dft4_bfly_permuted(ar, ai, br, bi, cr, ci, dr, di)
124   Записывает в out[is + 0 + 0*kBurstSize] значение ar
125   Записывает в out[is + 0 + 1*kBurstSize] значение ai
126   Записывает в out[is + 1 + 0*kBurstSize] значение br
127   Записывает в out[is + 1 + 1*kBurstSize] значение bi
128   Записывает в out[is + 2 + 0*kBurstSize] значение cr
129   Записывает в out[is + 2 + 1*kBurstSize] значение ci
130   Записывает в out[is + 3 + 0*kBurstSize] значение dr
131   Записывает в out[is + 3 + 1*kBurstSize] значение di
134 Если (Nbits & 1)
136   Объявляет — size_t const swiz_N = burst_swizzle(N);
137   Объявляет — float const * twiddle_i = &s_fft_twiddles[8 + 4];
138   Объявляет — float const * twiddle_r = &s_fft_twiddles[8 + 2];
140   Объявляет — float * outA = out;
141   Объявляет — float * outB = out + burst_swizzle(4);
142   Объявляет — size_t swiz_dec = burst_swizzle(~size_t(4));
143   Операция — static_assert(kBurstSize >= 4, "Twiddle addressing assumes kBurstSwizzle >= 4");
145   Цикл — for (size_t j = 0; j < swiz_N; j = (j - swiz_dec) & swiz_dec)
147     Объявляет — float ar = outA[j + 0*kBurstSize];
148     Объявляет — float ai = outA[j + 1*kBurstSize];
149     Объявляет — float br = outB[j + 0*kBurstSize];
150     Объявляет — float bi = outB[j + 1*kBurstSize];
153     Объявляет — size_t const k = j & 3;
154     Вызывает radix2_twiddle_unfused(ar, ai, br, bi, twiddle_r[k], twiddle_i[k])
156     Записывает в outA[j + 0*kBurstSize] значение ar
157     Записывает в outA[j + 1*kBurstSize] значение ai
158     Записывает в outB[j + 0*kBurstSize] значение br
159     Записывает в outB[j + 1*kBurstSize] значение bi
162   Возвращает 8
164 Иначе
165   Возвращает 4
```

<a id="sym-1519342"></a>

## radaudio_fft_impl::__anon79f76e0f0111::ElemF32::store_interleaved

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 168 · function

```
void radaudio_fft_impl::__anon79f76e0f0111::ElemF32::store_interleaved(float * dest,ElemF32 re,ElemF32 im)
```

AST · строки 168–172

```
170 Записывает в dest[0] значение re.v
171 Записывает в dest[1] значение im.v
```

<a id="sym-1519343"></a>

## choose_kernels

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 186 · function

```
radaudio_fft_impl::FftKernelSet const * choose_kernels(radaudio_cpu_features cpu)
```

AST с фрагментами · строки 186–206

```
188 Объявляет — using namespace radaudio_fft_impl;
190 Ветка препроцессора — #if defined(DO_BUILD_SSE4) || defined(DO_BUILD_AVX2)
191   Если (cpu.has_sse2)
192     Ветка препроцессора — #if defined(DO_BUILD_AVX2)
193       Если (cpu.has_avx2)
194         Возвращает &kernels_avx2
195       Фрагмент с неоднозначным синтаксисом — else
197     Возвращает &kernels_sse2
201 Ветка препроцессора — #ifdef DO_BUILD_NEON
202   Возвращает &kernels_neon
203   Ветка препроцессора — #else
204     Возвращает &kernels_scalar
```

<a id="sym-1519344"></a>

## radaudio_fft

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 209 · function

```
void radaudio_fft(float * out,float const * in,size_t N,FftSign sign,radaudio_fft_impl::FftKernelSet const * kernels)
```

AST · строки 209–227

```
211 Объявляет — using namespace radaudio_fft_impl;
213 Объявляет — const size_t swiz_N = burst_swizzle(N);
215 Вызывает RR_ASSERT(16 <= N && N <= kMaxFFTN)
216 Вызывает RR_ASSERT((N & (N - 1)) == 0)
218 Объявляет — size_t const initial_step = kernels->initial(out, in, N, sign);
225 Цикл — for (size_t step = initial_step; step <= N / 4; step *= 4)
226   Вызывает kernels->cfft_pass(out, step, swiz_N, sign)
```

<a id="sym-1519345"></a>

## get_mdct_twiddles

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 231 · function

```
void get_mdct_twiddles(const float ** out_tw_re,const float ** out_tw_im,size_t N)
```

AST · строки 231–244

```
233 Объявляет — const float *base = nullptr;
234 Если (N == RADAUDIO_LONG_BLOCK_LEN)
235   Записывает в base значение radaudio_fft_impl::s_mdct_long_twiddles
236 Иначе
236   Если (N == RADAUDIO_SHORT_BLOCK_LEN)
237     Записывает в base значение radaudio_fft_impl::s_mdct_short_twiddles
238   Иначе
239     Вызывает RR_BREAK()
242 Записывает в *out_tw_re значение base
243 Записывает в *out_tw_im значение base + N/2
```

<a id="sym-1519346"></a>

## radaudio_mdct_fft

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 250 · function

```
void radaudio_mdct_fft(radaudio_cpu_features cpu,float * mdct_coef,size_t N,float const * signal0,float const * signal1,float * work)
```

AST · строки 250–330

```
252 Объявляет — size_t M1 = N>>2;
253 Объявляет — size_t M2 = N>>1;
280 Объявляет — using namespace radaudio_fft_impl;
282 Объявляет — FftKernelSet const * kernels = choose_kernels(cpu);
284 Объявляет — const float *tw_re = nullptr;
285 Объявляет — const float *tw_im = nullptr;
286 Вызывает get_mdct_twiddles(&tw_re, &tw_im, N)
289 Цикл — for (size_t i = 0; i < M1; i++)
291   Объявляет — size_t j = M2 - 1 - i;
292   Объявляет — size_t k = i*2;
294   Объявляет — size_t is = burst_swizzle(i);
295   Объявляет — size_t js = burst_swizzle(j);
297   Объявляет — float w0re = tw_re[i];
298   Объявляет — float w0im = tw_im[i];
299   Объявляет — float w1re = tw_re[j];
300   Объявляет — float w1im = tw_im[j];
302   Объявляет — float re0 = signal1[M2-k-1] + signal1[M2+k+0];
303   Объявляет — float im0 = signal0[M2+k+0] - signal0[M2-k-1];
304   Объявляет — float re1 = signal0[M2+k+1] - signal0[M2-k-2];
305   Объявляет — float im1 = signal1[M2-k-2] + signal1[M2+k+1];
307   Записывает в mdct_coef[is + 0*kBurstSize] значение w0re*re0 - w0im*im0
308   Записывает в mdct_coef[is + 1*kBurstSize] значение w0re*im0 + w0im*re0
309   Записывает в mdct_coef[js + 0*kBurstSize] значение w1re*re1 - w1im*im1
310   Записывает в mdct_coef[js + 1*kBurstSize] значение w1re*im1 + w1im*re1
314 Вызывает radaudio_fft(work, mdct_coef, M2, FftSign_Negative, kernels)
317 Цикл — for (size_t i = 0; i < M2; i++)
319   Объявляет — size_t is = burst_swizzle(i);
320   Объявляет — size_t j = i*2;
322   Объявляет — float wre = tw_re[i];
323   Объявляет — float wim = tw_im[i];
324   Объявляет — float re = work[is + 0*kBurstSize];
325   Объявляет — float im = work[is + 1*kBurstSize];
327   Записывает в mdct_coef[j] значение wim*im - wre*re
328   Записывает в mdct_coef[N-1-j] значение wre*im + wim*re
```

<a id="sym-1519347"></a>

## radaudio_imdct_fft_only_middle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.cpp, строка 342 · function

```
void radaudio_imdct_fft_only_middle(radaudio_cpu_features cpu,float * signal_both,float * mdct_coef,size_t N)
```

AST · строки 342–366

```
344 Объявляет — size_t M2 = N>>1;
345 Объявляет — float *signal0 = signal_both;
346 Объявляет — float *signal1 = signal_both + M2;
348 Объявляет — using namespace radaudio_fft_impl;
350 Объявляет — FftKernelSet const * kernels = choose_kernels(cpu);
352 Объявляет — const float *tw_re = nullptr;
353 Объявляет — const float *tw_im = nullptr;
354 Вызывает get_mdct_twiddles(&tw_re, &tw_im, N)
360 Вызывает kernels->imdct_pre(signal_both, mdct_coef, tw_re, tw_im, N)
363 Вызывает radaudio_fft(mdct_coef, signal_both, M2, FftSign_Negative, kernels)
365 Вызывает kernels->imdct_post(signal0, signal1, mdct_coef, tw_re, tw_im, N)
```

<a id="sym-1519348"></a>

## radaudio_mdct_fft

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.h, строка 17 · prototype

```
void radaudio_mdct_fft(radaudio_cpu_features cpu,float * mdct_coef,size_t N,float const * signal0,float const * signal1,float * work)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519346)

Комментарий исходника

```
void radaudio_mdct_fft(float *mdct_coef, size_t N, float const *signal0, float const *signal1, float *work);
```

<a id="sym-1519349"></a>

## radaudio_imdct_fft_only_middle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct.h, строка 29 · prototype

```
void radaudio_imdct_fft_only_middle(radaudio_cpu_features cpu,float * signal_both,float * mdct_coef,size_t N)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519347)

Комментарий исходника

```
Abstractly, computes 2N IMDCT results signal0:signal1 from N input coeffs
Practically, computes N IMDCT results [--:sig0:sig1:--] from N input coeffs
and packs them as [sig0:sig1] in signal_both.

mdct_coeff[] is overwritten in the process. (It's used internally as workspace.)

both signal outputs are packed into a single buffer to allow the signal buffer
to be used as an additional work buffer.

N must be even, >=4.
```

<a id="sym-1519350"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::ElemF32x8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 46 · function

```
radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::ElemF32x8()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1519351"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::ElemF32x8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 47 · function

```
radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::ElemF32x8(__m256 x)
```

AST · строки 47–47

```
47 Инициализирует — : v(x)
47 Пустое тело функции.
```

<a id="sym-1519352"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 49 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load(float const * ptr)
```

AST · строки 49–49

```
49 Возвращает ElemF32x8(_mm256_loadu_ps(ptr))
```

<a id="sym-1519353"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::store

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 50 · function

```
void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::store(float * ptr)
```

Передаёт управление _mm256_storeu_ps с аргументами ptr, v. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает _mm256_storeu_ps(ptr, v)
```

<a id="sym-1519354"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::operator +

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 52 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::operator +(ElemF32x8 b) const
```

AST · строки 52–52

```
52 Возвращает ElemF32x8(_mm256_add_ps(v, b.v))
```

<a id="sym-1519355"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::operator -

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 53 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::operator -(ElemF32x8 b) const
```

AST · строки 53–53

```
53 Возвращает ElemF32x8(_mm256_sub_ps(v, b.v))
```

<a id="sym-1519356"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::operator *

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 54 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::operator *(ElemF32x8 b) const
```

AST · строки 54–54

```
54 Возвращает ElemF32x8(_mm256_mul_ps(v, b.v))
```

<a id="sym-1519357"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 55 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::reverse() const
```

AST · строки 55–55

```
55 Возвращает ElemF32x8(_mm256_permutevar8x32_ps(v, _mm256_setr_epi32(7,6,5,4,3,2,1,0)))
```

<a id="sym-1519358"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::constant

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 57 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::constant(float t)
```

AST · строки 57–57

```
57 Возвращает ElemF32x8(_mm256_set1_ps(t))
```

<a id="sym-1519359"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::radix2_twiddle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 59 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::radix2_twiddle(ElemF32x8 & ar,ElemF32x8 & ai,ElemF32x8 & br,ElemF32x8 & bi,ElemF32x8 wr,ElemF32x8 wi)
```

Передаёт управление radix2_twiddle_unfused с аргументами ar, ai, br, bi, wr, wi. Сам вызов записан как отдельная инструкция.

AST · строки 59–64

```
63 Вызывает radix2_twiddle_unfused(ar, ai, br, bi, wr, wi)
```

<a id="sym-1519360"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load_deinterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 66 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load_deinterleave(ElemF32x8 & re,ElemF32x8 & im,float const * ptr)
```

Передаёт управление load_halves_deinterleave с аргументами re, im, ptr, ptr + 8. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает load_halves_deinterleave(re, im, ptr, ptr + 8)
```

<a id="sym-1519361"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 71 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load4(float const * ptr)
```

AST · строки 71–71

```
71 Возвращает ElemF32x8(_mm256_broadcast_ps((const __m128 *)ptr))
```

<a id="sym-1519362"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::concat

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 72 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::concat(__m128 a,__m128 b)
```

AST · строки 72–72

```
72 Возвращает ElemF32x8(_mm256_insertf128_ps(_mm256_castps128_ps256(a), b, 1))
```

<a id="sym-1519363"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load_halves

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 74 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load_halves(float const * ptr_lo,float const * ptr_hi)
```

AST · строки 74–77

```
76 Возвращает concat(_mm_loadu_ps(ptr_lo), _mm_loadu_ps(ptr_hi))
```

<a id="sym-1519364"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::negate_upper

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 79 · function

```
ElemF32x8 radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::negate_upper(ElemF32x8 x)
```

AST · строки 79–82

```
81 Возвращает ElemF32x8(_mm256_xor_ps(x.v, _mm256_setr_ps(0.0f, 0.0f, 0.0f, 0.0f, -0.0f, -0.0f, -0.0f, -0.0f)))
```

<a id="sym-1519365"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::initial_radix2_core_vec8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 84 · function

```
void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::initial_radix2_core_vec8(float * out,size_t N,FftSign sign)
```

AST · строки 84–118

```
86 Операция — using T = ElemF32x8;
91 Объявляет — T const wi = negate_upper(load4(&s_fft_twiddles[(sign == FftSign_Positive) ? 8 : 8+4]));
92 Объявляет — T const wr = negate_upper(load4(&s_fft_twiddles[8 + 2]));
94 Объявляет — size_t const swiz_dec = burst_swizzle(~size_t(7));
95 Объявляет — size_t const swiz_N = burst_swizzle(N);
98 Цикл — for (size_t j = 0; j < swiz_N;)
101   Объявляет — T ar = T::load4(&out[j + 0*kBurstSize]);
102   Объявляет — T ai = T::load4(&out[j + 1*kBurstSize]);
103   Объявляет — T br = T::load4(&out[j + 0*kBurstSize + 4]);
104   Объявляет — T bi = T::load4(&out[j + 1*kBurstSize + 4]);
107   Объявляет — T btr = br*wr - bi*wi;
108   Объявляет — T bti = bi*wr + br*wi;
109   Объявляет — T abr = ar + btr;
110   Объявляет — T abi = ai + bti;
113   Вызывает abr.store(&out[j + 0*kBurstSize])
114   Вызывает abi.store(&out[j + 1*kBurstSize])
116   Записывает в j значение (j - swiz_dec) & swiz_dec
```

<a id="sym-1519366"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::initial_radix4_core_vec8

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 120 · function

```
void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::initial_radix4_core_vec8(float * out,size_t N,FftSign sign)
```

AST · строки 120–187

```
122 Операция — using T = ElemF32x8;
125 Объявляет — T w0i = negate_upper(load4(&s_fft_twiddles[(sign == FftSign_Positive) ? 8 : 8+4]));
126 Объявляет — T w0r = negate_upper(load4(&s_fft_twiddles[8 + 2]));
132 Объявляет — __m128 w1i_lo = _mm_loadu_ps(&s_fft_twiddles[(sign == FftSign_Positive) ? 16 : 16+8]);
133 Объявляет — __m128 w1r_lo = _mm_loadu_ps(&s_fft_twiddles[16 + 4]);
134 Объявляет — T w1r, w1i;
136 Если (sign == FftSign_Positive)
138   Записывает в w1r значение negate_upper(concat(w1r_lo, w1i_lo))
139   Записывает в w1i значение concat(w1i_lo, w1r_lo)
141 Иначе
144   Записывает в w1r значение concat(w1r_lo, w1i_lo)
145   Записывает в w1i значение negate_upper(concat(w1i_lo, w1r_lo))
149 Объявляет — size_t const step = 4;
150 Объявляет — size_t const swiz_dec = burst_swizzle(~size_t(15));
151 Объявляет — size_t const cd_step = burst_swizzle(2 * step);
152 Объявляет — size_t const swiz_N = burst_swizzle(N);
154 Цикл — for (size_t j = 0; j < swiz_N;)
157   Объявляет — T ar = T::load4(&out[j + 0*kBurstSize]);
158   Объявляет — T ai = T::load4(&out[j + 1*kBurstSize]);
159   Объявляет — T br = T::load4(&out[j + 0*kBurstSize + 4]);
160   Объявляет — T bi = T::load4(&out[j + 1*kBurstSize + 4]);
161   Объявляет — T cr = T::load4(&out[j + 0*kBurstSize + cd_step]);
162   Объявляет — T ci = T::load4(&out[j + 1*kBurstSize + cd_step]);
163   Объявляет — T dr = T::load4(&out[j + 0*kBurstSize + cd_step + 4]);
164   Объявляет — T di = T::load4(&out[j + 1*kBurstSize + cd_step + 4]);
167   Объявляет — T btr = br*w0r - bi*w0i;
168   Объявляет — T bti = bi*w0r + br*w0i;
169   Объявляет — T abr = ar + btr;
170   Объявляет — T abi = ai + bti;
172   Объявляет — T dtr = dr*w0r - di*w0i;
173   Объявляет — T dti = di*w0r + dr*w0i;
174   Объявляет — T cdr = cr + dtr;
175   Объявляет — T cdi = ci + dti;
178   Вызывает radix2_twiddle(abr, abi, cdr, cdi, w1r, w1i)
180   Вызывает abr.store(&out[j + 0*kBurstSize])
181   Вызывает abi.store(&out[j + 1*kBurstSize])
182   Вызывает cdr.store(&out[j + 0*kBurstSize + cd_step])
183   Вызывает cdi.store(&out[j + 1*kBurstSize + cd_step])
185   Записывает в j значение (j - swiz_dec) & swiz_dec
```

<a id="sym-1519367"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load_halves_deinterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 189 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::load_halves_deinterleave(ElemF32x8 & re,ElemF32x8 & im,float const * ptr_lo,float const * ptr_hi)
```

AST · строки 189–202

```
192 Объявляет — __m256 a0 = _mm256_loadu_ps(ptr_lo);
193 Объявляет — __m256 a1 = _mm256_loadu_ps(ptr_hi);
196 Объявляет — __m256 b0 = _mm256_permute2f128_ps(a0, a1, 0x20);
197 Объявляет — __m256 b1 = _mm256_permute2f128_ps(a0, a1, 0x31);
200 Записывает в re.v значение _mm256_shuffle_ps(b0, b1, _MM_SHUFFLE(2, 0, 2, 0))
201 Записывает в im.v значение _mm256_shuffle_ps(b0, b1, _MM_SHUFFLE(3, 1, 3, 1))
```

<a id="sym-1519368"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::transpose4x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 204 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::transpose4x4(ElemF32x8 & A,ElemF32x8 & B,ElemF32x8 & C,ElemF32x8 & D)
```

AST · строки 204–217

```
207 Объявляет — const __m256 t0 = _mm256_unpacklo_ps(A.v, C.v);
208 Объявляет — const __m256 t1 = _mm256_unpacklo_ps(B.v, D.v);
209 Объявляет — const __m256 t2 = _mm256_unpackhi_ps(A.v, C.v);
210 Объявляет — const __m256 t3 = _mm256_unpackhi_ps(B.v, D.v);
213 Записывает в A.v значение _mm256_unpacklo_ps(t0, t1)
214 Записывает в B.v значение _mm256_unpackhi_ps(t0, t1)
215 Записывает в C.v значение _mm256_unpacklo_ps(t2, t3)
216 Записывает в D.v значение _mm256_unpackhi_ps(t2, t3)
```

<a id="sym-1519369"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::bitrev_initial_radix4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 219 · function

```
size_t radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::bitrev_initial_radix4(float * out,float const * in,size_t N,FftSign sign)
```

AST · строки 219–291

```
221 Объявляет — size_t Nbits = rrCtz64(N);
223 Объявляет — const size_t shift_amt = kMaxFFTLog2 - Nbits;
224 Объявляет — const size_t step = N / 4;
226 Объявляет — float * outA = out;
227 Объявляет — float * outB = out + burst_swizzle(2 * step);
228 Объявляет — float * outC = out + burst_swizzle(1 * step);
229 Объявляет — float * outD = out + burst_swizzle(3 * step);
231 Операция — using T = ElemF32x8;
233 Объявляет — const size_t half_step_sw = burst_swizzle(step / 2);
235 Объявляет — float const * inA = in;
236 Объявляет — float const * inB = in + burst_swizzle(2 * step);
237 Объявляет — float const * inC = in + burst_swizzle(1 * step);
238 Объявляет — float const * inD = in + burst_swizzle(3 * step);
242 Если (sign == FftSign_Positive)
243   Вызывает swap(inC, inD)
247 Цикл — for (size_t i = 0; i < step; i += 8)
249   Объявляет — size_t is = burst_swizzle(i);
250   Объявляет — size_t j = s_bit_reverse[i] >> shift_amt;
251   Объявляет — size_t js = burst_swizzle(j);
252   Объявляет — size_t jsh = js + half_step_sw;
254   Объявляет — T ar = load_halves(&inA[js + 0*kBurstSize], &inA[jsh + 0*kBurstSize]);
255   Объявляет — T ai = load_halves(&inA[js + 1*kBurstSize], &inA[jsh + 1*kBurstSize]);
256   Объявляет — T br = load_halves(&inB[js + 0*kBurstSize], &inB[jsh + 0*kBurstSize]);
257   Объявляет — T bi = load_halves(&inB[js + 1*kBurstSize], &inB[jsh + 1*kBurstSize]);
258   Объявляет — T cr = load_halves(&inC[js + 0*kBurstSize], &inC[jsh + 0*kBurstSize]);
259   Объявляет — T ci = load_halves(&inC[js + 1*kBurstSize], &inC[jsh + 1*kBurstSize]);
260   Объявляет — T dr = load_halves(&inD[js + 0*kBurstSize], &inD[jsh + 0*kBurstSize]);
261   Объявляет — T di = load_halves(&inD[js + 1*kBurstSize], &inD[jsh + 1*kBurstSize]);
264   Вызывает dft4_bfly_permuted(ar, ai, br, bi, cr, ci, dr, di)
267   Вызывает transpose4x4(ar, br, cr, dr)
268   Вызывает transpose4x4(ai, bi, ci, di)
271   Вызывает ar.store(&outA[is + 0*kBurstSize])
272   Вызывает ai.store(&outA[is + 1*kBurstSize])
273   Вызывает br.store(&outB[is + 0*kBurstSize])
274   Вызывает bi.store(&outB[is + 1*kBurstSize])
275   Вызывает cr.store(&outC[is + 0*kBurstSize])
276   Вызывает ci.store(&outC[is + 1*kBurstSize])
277   Вызывает dr.store(&outD[is + 0*kBurstSize])
278   Вызывает di.store(&outD[is + 1*kBurstSize])
281 Если (Nbits & 1)
283   Вызывает initial_radix2_core_vec8(out, N, sign)
284   Возвращает 8
286 Иначе
288   Вызывает initial_radix4_core_vec8(out, N, sign)
289   Возвращает 16
```

<a id="sym-1519370"></a>

## radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::store_interleaved

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_avx2.cpp, строка 293 · function

```
void radaudio_fft_impl::__anon5e41ef0f0111::ElemF32x8::store_interleaved(float * dest,ElemF32x8 re,ElemF32x8 im)
```

AST · строки 293–306

```
296 Объявляет — __m256 a0 = _mm256_unpacklo_ps(re.v, im.v);
297 Объявляет — __m256 a1 = _mm256_unpackhi_ps(re.v, im.v);
300 Объявляет — __m256 b0 = _mm256_permute2f128_ps(a0, a1, 0x20);
301 Объявляет — __m256 b1 = _mm256_permute2f128_ps(a0, a1, 0x31);
304 Вызывает _mm256_storeu_ps(dest + 0, b0)
305 Вызывает _mm256_storeu_ps(dest + 8, b1)
```

<a id="sym-1519371"></a>

## bitreverse32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_build_tables.cpp, строка 9 · function

```
uint32_t bitreverse32(uint32_t n)
```

AST · строки 9–16

```
11 Записывает в n значение ((n & 0xAAAAAAAA) >> 1) | ((n & 0x55555555) << 1)
12 Записывает в n значение ((n & 0xCCCCCCCC) >> 2) | ((n & 0x33333333) << 2)
13 Записывает в n значение ((n & 0xF0F0F0F0) >> 4) | ((n & 0x0F0F0F0F) << 4)
14 Записывает в n значение ((n & 0xFF00FF00) >> 8) | ((n & 0x00FF00FF) << 8)
15 Возвращает (n >> 16) | (n << 16)
```

<a id="sym-1519372"></a>

## compute_fft_twiddles

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_build_tables.cpp, строка 18 · function

```
void compute_fft_twiddles(float * twiddle_table,int max_log2)
```

AST · строки 18–30

```
20 Вызывает memset(twiddle_table, 0, (2 << max_log2) * sizeof(float))
22 Цикл — for (size_t lev = 0; lev <= max_log2; lev++)
23   Объявляет — const size_t N = size_t(1) << lev;
24   Объявляет — const double step = 2.0 * RADAUDIO_PI / (double)N;
26   Объявляет — float *twiddle = twiddle_table + N;
27   Цикл — for (size_t k = 0; k < N; k++)
28     Записывает в twiddle[k] значение (float)sin(step * (double)k)
```

<a id="sym-1519373"></a>

## compute_mdct_twiddles

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_build_tables.cpp, строка 32 · function

```
void compute_mdct_twiddles(float * twiddles,int n)
```

AST · строки 32–42

```
34 Объявляет — int m = n/2;
35 Объявляет — double step = -RADAUDIO_PI / n;
36 Объявляет — double scale = -sqrt(sqrt(2.0 / n));
37 Цикл — for (int i=0; i < m; ++i)
38   Объявляет — double phase = step * ((double)i + 0.125);
39   Записывает в twiddles[i+0*m] значение (float) (scale * cos(phase))
40   Записывает в twiddles[i+1*m] значение (float) (scale * sin(phase))
```

<a id="sym-1519374"></a>

## radaudio_compute_fft_tables

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_build_tables.cpp, строка 44 · function

```
void radaudio_compute_fft_tables()
```

AST · строки 44–81

```
46 Объявляет — const int max_log2 = 9;
47 Объявляет — const int maxn = 1 << max_log2;
48 Объявляет — const int twiddle_len = 2 * maxn;
49 Объявляет — float fft_twiddles[twiddle_len];
51 Вызывает compute_fft_twiddles(fft_twiddles, max_log2)
52 Вызывает printf("FFT_ALIGN(float, s_fft_twiddles[%d]) = {\n", twiddle_len)
53 Цикл — for (int i = 0; i < twiddle_len; ++i)
54   Если (i % 8 == 0)
54     Вызывает printf("   ")
55   Вызывает printf("%15.6a, ", fft_twiddles[i])
56   Если (i % 8 == 7)
56     Вызывает printf("\n")
58 Вызывает printf("};\n\n")
60 Объявляет — float mdct_twiddles[RADAUDIO_LONG_BLOCK_LEN];
61 Цикл — for (int j = 0; j < 2; ++j)
62   Объявляет — int n = (j == 0) ? RADAUDIO_SHORT_BLOCK_LEN : RADAUDIO_LONG_BLOCK_LEN;
63   Объявляет — const char *label = (j == 0) ? "short" : "long";
64   Вызывает printf("FFT_ALIGN(float, s_mdct_%s_twiddles[%d]) = {\n", label, n)
65   Вызывает compute_mdct_twiddles(mdct_twiddles, n)
66   Цикл — for (int i = 0; i < n; ++i)
67     Если (i % 8 == 0)
67       Вызывает printf("   ")
68     Вызывает printf("%15.6a, ", mdct_twiddles[i])
69     Если (i % 8 == 7)
69       Вызывает printf("\n")
71   Вызывает printf("};\n\n")
74 Вызывает printf("FFTIndex s_bit_reverse[%d] = {\n", maxn)
75 Цикл — for (int i = 0; i < maxn; ++i)
76   Если (i % 16 == 0)
76     Вызывает printf("   ")
77   Вызывает printf("%3d, ", bitreverse32(i) >> (32 - max_log2))
78   Если (i % 16 == 15)
78     Вызывает printf("\n")
80 Вызывает printf("};\n\n")
```

<a id="sym-1519375"></a>

## main

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_build_tables.cpp, строка 83 · function

```
int main()
```

AST · строки 83–87

```
85 Вызывает radaudio_compute_fft_tables()
86 Возвращает 0
```

<a id="sym-1519376"></a>

## radaudio_fft_impl::FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.h, строка 41 · prototype

```
radaudio_fft_impl::FFT_ALIGN(float,s_fft_twiddles[kMaxFFTN * 2])
```

[Одноимённые определения макроса](macros.md#macro-554)

Комментарий исходника

```
Main twiddle array:
sine of N values for N=1,2,4,8,...,kMaxN

First radix2 level uses N/4 twiddles from N/2 twiddle array (so 1/2 the table);
cosine table is offset by N/8 from it (another 1/4 the table); for inverse
transform, we just start into the sine table from offset N/4 (halfway into the
circle). That means we use all of the sine table.

Second radix2 level uses N/4 twiddles from N twiddle array (1/4 the table)
and has the cosine table offset by 1/4; for an inverse FFT the sine table is
accessed offset by N/2. In total, we end up using 3/4 of that larger sine table.
```

<a id="sym-1519377"></a>

## radaudio_fft_impl::FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.h, строка 45 · prototype

```
radaudio_fft_impl::FFT_ALIGN(float,s_mdct_long_twiddles[RADAUDIO_LONG_BLOCK_LEN])
```

[Одноимённые определения макроса](macros.md#macro-554)

Комментарий исходника

```
A size-N MDCT/IMDCT needs N/2 complex twiddles, which are just scaled complex
exponentials. We store first all the real parts then all the imaginary parts.
```

<a id="sym-1519378"></a>

## radaudio_fft_impl::FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.h, строка 46 · prototype

```
radaudio_fft_impl::FFT_ALIGN(float,s_mdct_short_twiddles[RADAUDIO_SHORT_BLOCK_LEN])
```

[Одноимённые определения макроса](macros.md#macro-554)

<a id="sym-1519379"></a>

## radaudio_fft_impl::burst_swizzle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.h, строка 58 · function

```
size_t radaudio_fft_impl::burst_swizzle(size_t i)
```

AST · строки 58–66

```
65 Возвращает i + (i & ~kBurstMask)
```

<a id="sym-1519380"></a>

## radaudio_fft_impl::swap

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 7 · function

```
RADFORCEINLINE void radaudio_fft_impl::swap(T & a,T & b)
```

AST · строки 7–12

```
9 Объявляет — T t { a };
10 Записывает в a значение b
11 Записывает в b значение t
```

<a id="sym-1519381"></a>

## radaudio_fft_impl::radix2_bfly

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 18 · function

```
RADFORCEINLINE void radaudio_fft_impl::radix2_bfly(T & ar,T & ai,T & br,T & bi)
```

AST · строки 18–27

```
20 Объявляет — T in_ar = ar;
21 Объявляет — T in_ai = ai;
23 Записывает в ar значение in_ar + br
24 Записывает в ai значение in_ai + bi
25 Записывает в br значение in_ar - br
26 Записывает в bi значение in_ai - bi
```

<a id="sym-1519382"></a>

## radaudio_fft_impl::radix2_twiddle_unfused

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 33 · function

```
RADFORCEINLINE void radaudio_fft_impl::radix2_twiddle_unfused(T & ar,T & ai,T & br,T & bi,T wr,T wi)
```

AST · строки 33–44

```
35 Объявляет — T btr = br*wr - bi*wi;
36 Объявляет — T bti = bi*wr + br*wi;
37 Объявляет — T in_ar = ar;
38 Объявляет — T in_ai = ai;
40 Записывает в ar значение in_ar + btr
41 Записывает в ai значение in_ai + bti
42 Записывает в br значение in_ar - btr
43 Записывает в bi значение in_ai - bti
```

<a id="sym-1519383"></a>

## radaudio_fft_impl::dft4_bfly_permuted

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 48 · function

```
RADFORCEINLINE void radaudio_fft_impl::dft4_bfly_permuted(T & ar,T & ai,T & br,T & bi,T & cr,T & ci,T & dr,T & di)
```

AST · строки 48–67

```
51 Вызывает radix2_bfly(ar, ai, br, bi)
52 Вызывает radix2_bfly(cr, ci, dr, di)
55 Вызывает radix2_bfly(ar, ai, cr, ci)
59 Объявляет — T in_br = br;
60 Объявляет — T in_bi = bi;
61 Объявляет — T in_dr = dr;
62 Объявляет — T in_di = di;
63 Записывает в br значение in_br + in_di
64 Записывает в bi значение in_bi - in_dr
65 Записывает в dr значение in_br - in_di
66 Записывает в di значение in_bi + in_dr
```

<a id="sym-1519384"></a>

## radaudio_fft_impl::DefaultBitReverse::DefaultBitReverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 74 · function

```
radaudio_fft_impl::DefaultBitReverse::DefaultBitReverse(size_t fft_nbits)
```

AST · строки 74–77

```
75 Инициализирует — : shift_amt(kMaxFFTLog2 - fft_nbits)
76 Пустое тело функции.
```

<a id="sym-1519385"></a>

## radaudio_fft_impl::DefaultBitReverse::operator ()

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 79 · function

```
size_t radaudio_fft_impl::DefaultBitReverse::operator ()(size_t i) const
```

AST · строки 79–82

```
81 Возвращает s_bit_reverse[i] >> shift_amt
```

<a id="sym-1519386"></a>

## radaudio_fft_impl::bitrev_initial_radix4_core_vec4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 86 · function

```
size_t radaudio_fft_impl::bitrev_initial_radix4_core_vec4(float * out,float const * in,size_t N,FftSign sign)
```

AST · строки 86–145

```
88 Операция — static_assert(kBurstSize >= 4, "This code requires a burst size of at least 4.");
90 Объявляет — size_t Nbits = rrCtz64(N);
91 Объявляет — TBitReverse bit_reverse(Nbits);
93 Объявляет — size_t step = N / 4;
94 Объявляет — float * outA = out;
95 Объявляет — float * outB = out + burst_swizzle(2 * step);
96 Объявляет — float * outC = out + burst_swizzle(1 * step);
97 Объявляет — float * outD = out + burst_swizzle(3 * step);
99 Объявляет — float const * inA = in;
100 Объявляет — float const * inB = in + burst_swizzle(2 * step);
101 Объявляет — float const * inC = in + burst_swizzle(1 * step);
102 Объявляет — float const * inD = in + burst_swizzle(3 * step);
106 Если (sign == FftSign_Positive)
107   Вызывает swap(inC, inD)
111 Цикл — for (size_t i = 0; i < step; i += 4)
113   Объявляет — size_t is = burst_swizzle(i);
114   Объявляет — size_t j = bit_reverse(i);
115   Объявляет — size_t js = burst_swizzle(j);
117   Объявляет — T ar = T::load(&inA[js + 0*kBurstSize]);
118   Объявляет — T ai = T::load(&inA[js + 1*kBurstSize]);
119   Объявляет — T br = T::load(&inB[js + 0*kBurstSize]);
120   Объявляет — T bi = T::load(&inB[js + 1*kBurstSize]);
121   Объявляет — T cr = T::load(&inC[js + 0*kBurstSize]);
122   Объявляет — T ci = T::load(&inC[js + 1*kBurstSize]);
123   Объявляет — T dr = T::load(&inD[js + 0*kBurstSize]);
124   Объявляет — T di = T::load(&inD[js + 1*kBurstSize]);
127   Вызывает dft4_bfly_permuted(ar, ai, br, bi, cr, ci, dr, di)
130   Вызывает T::transpose4x4(ar, br, cr, dr)
131   Вызывает T::transpose4x4(ai, bi, ci, di)
134   Вызывает ar.store(&outA[is + 0*kBurstSize])
135   Вызывает ai.store(&outA[is + 1*kBurstSize])
136   Вызывает br.store(&outB[is + 0*kBurstSize])
137   Вызывает bi.store(&outB[is + 1*kBurstSize])
138   Вызывает cr.store(&outC[is + 0*kBurstSize])
139   Вызывает ci.store(&outC[is + 1*kBurstSize])
140   Вызывает dr.store(&outD[is + 0*kBurstSize])
141   Вызывает di.store(&outD[is + 1*kBurstSize])
144 Возвращает Nbits
```

<a id="sym-1519387"></a>

## radaudio_fft_impl::initial_radix2_core_vec4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 148 · function

```
void radaudio_fft_impl::initial_radix2_core_vec4(float * out,size_t N,FftSign sign)
```

AST · строки 148–172

```
150 Объявляет — size_t const swiz_N = burst_swizzle(N);
151 Объявляет — T wr = T::load(&s_fft_twiddles[8 + 2]);
152 Объявляет — T wi = T::load(&s_fft_twiddles[((sign == FftSign_Positive) ? 8 : 8 + 4)]);
154 Объявляет — float * outA = out;
155 Объявляет — float * outB = out + burst_swizzle(4);
156 Объявляет — size_t swiz_dec = burst_swizzle(~size_t(7));
158 Цикл — for (size_t j = 0; j < swiz_N; j = (j - swiz_dec) & swiz_dec)
160   Объявляет — T ar = T::load(&outA[j + 0*kBurstSize]);
161   Объявляет — T ai = T::load(&outA[j + 1*kBurstSize]);
162   Объявляет — T br = T::load(&outB[j + 0*kBurstSize]);
163   Объявляет — T bi = T::load(&outB[j + 1*kBurstSize]);
165   Вызывает T::radix2_twiddle(ar, ai, br, bi, wr, wi)
167   Вызывает ar.store(&outA[j + 0*kBurstSize])
168   Вызывает ai.store(&outA[j + 1*kBurstSize])
169   Вызывает br.store(&outB[j + 0*kBurstSize])
170   Вызывает bi.store(&outB[j + 1*kBurstSize])
```

<a id="sym-1519388"></a>

## radaudio_fft_impl::bitrev_initial_radix8_core_vec4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 177 · function

```
size_t radaudio_fft_impl::bitrev_initial_radix8_core_vec4(float * out,float const * in,size_t N,FftSign sign)
```

AST · строки 177–275

```
179 Операция — static_assert(kBurstSize >= 8, "This code requires a burst size of at least 8.");
181 Объявляет — size_t Nbits = rrCtz64(N);
182 Объявляет — TBitReverse bit_reverse(Nbits);
185 Объявляет — T wr = T::load(&s_fft_twiddles[8 + 2]);
186 Объявляет — T wi = T::load(&s_fft_twiddles[((sign == FftSign_Positive) ? 8 : 8 + 4)]);
188 Объявляет — size_t step = N / 4;
189 Объявляет — float * outA = out;
190 Объявляет — float * outB = out + burst_swizzle(2 * step);
191 Объявляет — float * outC = out + burst_swizzle(1 * step);
192 Объявляет — float * outD = out + burst_swizzle(3 * step);
194 Объявляет — size_t group1_offs = burst_swizzle(step / 2);
196 Объявляет — float const * inA = in;
197 Объявляет — float const * inB = in + burst_swizzle(2 * step);
198 Объявляет — float const * inC = in + burst_swizzle(1 * step);
199 Объявляет — float const * inD = in + burst_swizzle(3 * step);
203 Если (sign == FftSign_Positive)
204   Вызывает swap(inC, inD)
208 Цикл — for (size_t i = 0; i < step; i += 8)
211   Объявляет — size_t j0s = burst_swizzle(bit_reverse(i));
212   Объявляет — T a0r = T::load(&inA[j0s + 0*kBurstSize]);
213   Объявляет — T a0i = T::load(&inA[j0s + 1*kBurstSize]);
214   Объявляет — T b0r = T::load(&inB[j0s + 0*kBurstSize]);
215   Объявляет — T b0i = T::load(&inB[j0s + 1*kBurstSize]);
216   Объявляет — T c0r = T::load(&inC[j0s + 0*kBurstSize]);
217   Объявляет — T c0i = T::load(&inC[j0s + 1*kBurstSize]);
218   Объявляет — T d0r = T::load(&inD[j0s + 0*kBurstSize]);
219   Объявляет — T d0i = T::load(&inD[j0s + 1*kBurstSize]);
222   Вызывает dft4_bfly_permuted(a0r, a0i, b0r, b0i, c0r, c0i, d0r, d0i)
225   Вызывает T::transpose4x4(a0r, b0r, c0r, d0r)
226   Вызывает T::transpose4x4(a0i, b0i, c0i, d0i)
229   Объявляет — size_t j1s = j0s + group1_offs;
230   Объявляет — T a1r = T::load(&inA[j1s + 0*kBurstSize]);
231   Объявляет — T a1i = T::load(&inA[j1s + 1*kBurstSize]);
232   Объявляет — T b1r = T::load(&inB[j1s + 0*kBurstSize]);
233   Объявляет — T b1i = T::load(&inB[j1s + 1*kBurstSize]);
234   Объявляет — T c1r = T::load(&inC[j1s + 0*kBurstSize]);
235   Объявляет — T c1i = T::load(&inC[j1s + 1*kBurstSize]);
236   Объявляет — T d1r = T::load(&inD[j1s + 0*kBurstSize]);
237   Объявляет — T d1i = T::load(&inD[j1s + 1*kBurstSize]);
240   Вызывает dft4_bfly_permuted(a1r, a1i, b1r, b1i, c1r, c1i, d1r, d1i)
243   Вызывает T::transpose4x4(a1r, b1r, c1r, d1r)
244   Вызывает T::transpose4x4(a1i, b1i, c1i, d1i)
247   Объявляет — size_t is = burst_swizzle(i);
249   Вызывает T::radix2_twiddle(a0r, a0i, a1r, a1i, wr, wi)
250   Вызывает a0r.store(&outA[is + 0*kBurstSize])
251   Вызывает a1r.store(&outA[is + 0*kBurstSize + 4])
252   Вызывает a0i.store(&outA[is + 1*kBurstSize])
253   Вызывает a1i.store(&outA[is + 1*kBurstSize + 4])
255   Вызывает T::radix2_twiddle(b0r, b0i, b1r, b1i, wr, wi)
256   Вызывает b0r.store(&outB[is + 0*kBurstSize])
257   Вызывает b1r.store(&outB[is + 0*kBurstSize + 4])
258   Вызывает b0i.store(&outB[is + 1*kBurstSize])
259   Вызывает b1i.store(&outB[is + 1*kBurstSize + 4])
261   Вызывает T::radix2_twiddle(c0r, c0i, c1r, c1i, wr, wi)
262   Вызывает c0r.store(&outC[is + 0*kBurstSize])
263   Вызывает c1r.store(&outC[is + 0*kBurstSize + 4])
264   Вызывает c0i.store(&outC[is + 1*kBurstSize])
265   Вызывает c1i.store(&outC[is + 1*kBurstSize + 4])
267   Вызывает T::radix2_twiddle(d0r, d0i, d1r, d1i, wr, wi)
268   Вызывает d0r.store(&outD[is + 0*kBurstSize])
269   Вызывает d1r.store(&outD[is + 0*kBurstSize + 4])
270   Вызывает d0i.store(&outD[is + 1*kBurstSize])
271   Вызывает d1i.store(&outD[is + 1*kBurstSize + 4])
274 Возвращает Nbits
```

<a id="sym-1519389"></a>

## radaudio_fft_impl::burst_r4_fft_single_pass

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 278 · function

```
void radaudio_fft_impl::burst_r4_fft_single_pass(float * out,size_t step,size_t swiz_N,FftSign sign)
```

AST · строки 278–368

```
280 Объявляет — float const *twiddle1_i = s_fft_twiddles + step*2;
281 Объявляет — float const *twiddle1_r = twiddle1_i + step/2;
283 Объявляет — float const *twiddle2_i = s_fft_twiddles + step*4;
284 Объявляет — float const *twiddle2_r = twiddle2_i + step;
288 Объявляет — const size_t twiddle_mask = step - 1;
290 Объявляет — size_t swiz_dec = burst_swizzle(~((3 * step) | (T::kCount - 1)));
291 Объявляет — float * outA = out;
292 Объявляет — float * outB = out + burst_swizzle(1 * step);
293 Объявляет — float * outC = out + burst_swizzle(2 * step);
294 Объявляет — float * outD = out + burst_swizzle(3 * step);
297 Объявляет — float * outWrB = outD;
298 Объявляет — float * outWrD = outB;
302 Если (sign == FftSign_Negative)
304   Обновляет twiddle1_i операцией += с step
305   Обновляет twiddle2_i операцией += с step*2
306   Вызывает swap(outWrB, outWrD)
310 Цикл — for (size_t j = 0, k = 0; j < swiz_N; )
312   Объявляет — T ar = T::load(&outA[j + 0*kBurstSize]);
313   Объявляет — T ai = T::load(&outA[j + 1*kBurstSize]);
314   Объявляет — T br = T::load(&outB[j + 0*kBurstSize]);
315   Объявляет — T bi = T::load(&outB[j + 1*kBurstSize]);
316   Объявляет — T cr = T::load(&outC[j + 0*kBurstSize]);
317   Объявляет — T ci = T::load(&outC[j + 1*kBurstSize]);
318   Объявляет — T dr = T::load(&outD[j + 0*kBurstSize]);
319   Объявляет — T di = T::load(&outD[j + 1*kBurstSize]);
322   Объявляет — T w0r = T::load(&twiddle1_r[k]);
323   Объявляет — T w0i = T::load(&twiddle1_i[k]);
326   Вызывает T::radix2_twiddle(ar, ai, br, bi, w0r, w0i)
327   Вызывает T::radix2_twiddle(cr, ci, dr, di, w0r, w0i)
330   Объявляет — T w1r = T::load(&twiddle2_r[k]);
331   Объявляет — T w1i = T::load(&twiddle2_i[k]);
334   Вызывает T::radix2_twiddle(ar, ai, cr, ci, w1r, w1i)
335   Вызывает ar.store(&outA[j + 0*kBurstSize])
336   Вызывает ai.store(&outA[j + 1*kBurstSize])
337   Вызывает cr.store(&outC[j + 0*kBurstSize])
338   Вызывает ci.store(&outC[j + 1*kBurstSize])
359   Вызывает T::radix2_twiddle(bi, br, di, dr, w1i, w1r)
360   Вызывает br.store(&outWrB[j + 0*kBurstSize])
361   Вызывает bi.store(&outWrB[j + 1*kBurstSize])
362   Вызывает dr.store(&outWrD[j + 0*kBurstSize])
363   Вызывает di.store(&outWrD[j + 1*kBurstSize])
365   Записывает в j значение (j - swiz_dec) & swiz_dec
366   Записывает в k значение (k + T::kCount) & twiddle_mask
```

<a id="sym-1519390"></a>

## radaudio_fft_impl::burst_imdct_prefft

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 371 · function

```
void radaudio_fft_impl::burst_imdct_prefft(float * dest,float const * coeffs,float const * tw_re,float const * tw_im,size_t N)
```

AST · строки 371–473

```
373 Объявляет — size_t M1 = N >> 2;
374 Объявляет — size_t M2 = N >> 1;
423 Цикл — for (size_t i = 0; i < M1; i += T::kCount)
425   Объявляет — size_t j = M2 - T::kCount - i;
426   Объявляет — size_t is = burst_swizzle(i);
427   Объявляет — size_t js = burst_swizzle(j);
430   Объявляет — T wr0 = T::load(&tw_re[i]);
431   Объявляет — T wi0 = T::load(&tw_im[i]);
432   Объявляет — T wr1 = T::load(&tw_re[j]);
433   Объявляет — T wi1 = T::load(&tw_im[j]);
436   Объявляет — T re0, im0, re1, im1;
437   Вызывает T::load_deinterleave(re0, im1, &coeffs[i*2])
438   Вызывает T::load_deinterleave(re1, im0, &coeffs[j*2])
459   Записывает в im0 значение im0.reverse()
460   Записывает в im1 значение im1.reverse()
463   Объявляет — T oir = wr0*re0 - wi0*im0;
464   Объявляет — T oii = wr0*im0 + wi0*re0;
465   Объявляет — T ojr = wr1*re1 - wi1*im1;
466   Объявляет — T oji = wr1*im1 + wi1*re1;
468   Вызывает oir.store(&dest[is + 0*kBurstSize])
469   Вызывает oii.store(&dest[is + 1*kBurstSize])
470   Вызывает ojr.store(&dest[js + 0*kBurstSize])
471   Вызывает oji.store(&dest[js + 1*kBurstSize])
```

<a id="sym-1519391"></a>

## radaudio_fft_impl::burst_imdct_postfft

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_internal.inl, строка 476 · function

```
void radaudio_fft_impl::burst_imdct_postfft(float * signal0,float * signal1,float const * dft,float const * tw_re,float const * tw_im,size_t N)
```

AST · строки 476–529

```
478 Объявляет — size_t M1 = N >> 2;
479 Объявляет — size_t M2 = N >> 1;
481 Цикл — for (size_t i = 0; i < M1; i += T::kCount)
483   Объявляет — size_t j = M2 - T::kCount - i;
484   Объявляет — size_t is = burst_swizzle(i);
485   Объявляет — size_t js = burst_swizzle(j);
488   Объявляет — T w0re = T::load(&tw_re[i]);
489   Объявляет — T w0im = T::load(&tw_im[i]);
490   Объявляет — T w1re = T::load(&tw_re[j]);
491   Объявляет — T w1im = T::load(&tw_im[j]);
494   Объявляет — T re0 = T::load(&dft[is + 0*kBurstSize]);
495   Объявляет — T im0 = T::load(&dft[is + 1*kBurstSize]);
496   Объявляет — T re1 = T::load(&dft[js + 0*kBurstSize]);
497   Объявляет — T im1 = T::load(&dft[js + 1*kBurstSize]);
520   Объявляет — T out0e = w0re*im0 + w0im*re0;
521   Объявляет — T out0o = (w1im*im1 - w1re*re1).reverse();
522   Объявляет — T out1e = w1re*im1 + w1im*re1;
523   Объявляет — T out1o = (w0im*im0 - w0re*re0).reverse();
526   Вызывает T::store_interleaved(&signal0[i*2], out0e, out0o)
527   Вызывает T::store_interleaved(&signal1[M2 - T::kCount*2 - i*2], out1e, out1o)
```

<a id="sym-1519392"></a>

## radaudio_fft_impl::NeonBitReverse::NeonBitReverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 30 · function

```
radaudio_fft_impl::NeonBitReverse::NeonBitReverse(size_t fft_nbits)
```

AST · строки 30–33

```
31 Инициализирует — : shift_amt(BITREVERSE_WIDTH - fft_nbits)
32 Пустое тело функции.
```

<a id="sym-1519393"></a>

## radaudio_fft_impl::NeonBitReverse::operator ()

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 35 · function

```
size_t radaudio_fft_impl::NeonBitReverse::operator ()(size_t i) const
```

AST · строки 35–38

```
37 Возвращает BITREVERSE_BUILTIN(i) >> shift_amt
```

<a id="sym-1519394"></a>

## radaudio_fft_impl::ElemF32x4::ElemF32x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 53 · function

```
radaudio_fft_impl::ElemF32x4::ElemF32x4()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1519395"></a>

## radaudio_fft_impl::ElemF32x4::ElemF32x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 54 · function

```
radaudio_fft_impl::ElemF32x4::ElemF32x4(float32x4_t x)
```

AST · строки 54–54

```
54 Инициализирует — : v(x)
54 Пустое тело функции.
```

<a id="sym-1519396"></a>

## radaudio_fft_impl::ElemF32x4::load

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 56 · function

```
ElemF32x4 radaudio_fft_impl::ElemF32x4::load(float const * ptr)
```

AST · строки 56–56

```
56 Возвращает ElemF32x4(vld1q_f32(ptr))
```

<a id="sym-1519397"></a>

## radaudio_fft_impl::ElemF32x4::loadu

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 57 · function

```
ElemF32x4 radaudio_fft_impl::ElemF32x4::loadu(float const * ptr)
```

AST · строки 57–57

```
57 Возвращает ElemF32x4(vld1q_f32(ptr))
```

<a id="sym-1519398"></a>

## radaudio_fft_impl::ElemF32x4::store

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 58 · function

```
void radaudio_fft_impl::ElemF32x4::store(float * ptr)
```

Передаёт управление vst1q_f32 с аргументами ptr, v. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает vst1q_f32(ptr, v)
```

<a id="sym-1519399"></a>

## radaudio_fft_impl::ElemF32x4::operator +

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 60 · function

```
ElemF32x4 radaudio_fft_impl::ElemF32x4::operator +(ElemF32x4 b) const
```

AST · строки 60–60

```
60 Возвращает ElemF32x4(vaddq_f32(v, b.v))
```

<a id="sym-1519400"></a>

## radaudio_fft_impl::ElemF32x4::operator -

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 61 · function

```
ElemF32x4 radaudio_fft_impl::ElemF32x4::operator -(ElemF32x4 b) const
```

AST · строки 61–61

```
61 Возвращает ElemF32x4(vsubq_f32(v, b.v))
```

<a id="sym-1519401"></a>

## radaudio_fft_impl::ElemF32x4::operator *

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 62 · function

```
ElemF32x4 radaudio_fft_impl::ElemF32x4::operator *(ElemF32x4 b) const
```

AST · строки 62–62

```
62 Возвращает ElemF32x4(vmulq_f32(v, b.v))
```

<a id="sym-1519402"></a>

## radaudio_fft_impl::ElemF32x4::reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 63 · function

```
ElemF32x4 radaudio_fft_impl::ElemF32x4::reverse() const
```

AST · строки 63–67

```
65 Объявляет — float32x4_t r = vrev64q_f32(v);
66 Возвращает ElemF32x4(vcombine_f32(vget_high_f32(r), vget_low_f32(r)))
```

<a id="sym-1519403"></a>

## radaudio_fft_impl::ElemF32x4::radix2_twiddle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 69 · function

```
RADFORCEINLINE void radaudio_fft_impl::ElemF32x4::radix2_twiddle(ElemF32x4 & ar,ElemF32x4 & ai,ElemF32x4 & br,ElemF32x4 & bi,ElemF32x4 wr,ElemF32x4 wi)
```

Передаёт управление radix2_twiddle_unfused с аргументами ar, ai, br, bi, wr, wi. Сам вызов записан как отдельная инструкция.

AST · строки 69–74

```
73 Вызывает radix2_twiddle_unfused(ar, ai, br, bi, wr, wi)
```

<a id="sym-1519404"></a>

## radaudio_fft_impl::ElemF32x4::load_deinterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 76 · function

```
RADFORCEINLINE void radaudio_fft_impl::ElemF32x4::load_deinterleave(ElemF32x4 & re,ElemF32x4 & im,float const * ptr)
```

AST · строки 76–81

```
78 Объявляет — float32x4x2_t pair = vld2q_f32(ptr);
79 Записывает в re.v значение pair.val[0]
80 Записывает в im.v значение pair.val[1]
```

<a id="sym-1519405"></a>

## radaudio_fft_impl::ElemF32x4::transpose4x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 83 · function

```
RADFORCEINLINE void radaudio_fft_impl::ElemF32x4::transpose4x4(ElemF32x4 & A,ElemF32x4 & B,ElemF32x4 & C,ElemF32x4 & D)
```

AST · строки 83–97

```
86 Объявляет — const float32x4x2_t t0 = vzipq_f32(A.v, C.v);
87 Объявляет — const float32x4x2_t t1 = vzipq_f32(B.v, D.v);
90 Объявляет — const float32x4x2_t t2 = vzipq_f32(t0.val[0], t1.val[0]);
91 Объявляет — const float32x4x2_t t3 = vzipq_f32(t0.val[1], t1.val[1]);
93 Записывает в A.v значение t2.val[0]
94 Записывает в B.v значение t2.val[1]
95 Записывает в C.v значение t3.val[0]
96 Записывает в D.v значение t3.val[1]
```

<a id="sym-1519406"></a>

## radaudio_fft_impl::ElemF32x4::bitrev_initial_radix4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 99 · function

```
size_t radaudio_fft_impl::ElemF32x4::bitrev_initial_radix4(float * out,float const * in,size_t N,FftSign sign)
```

AST · строки 99–113

```
101 Объявляет — size_t const Nbits = rrCtz64(N);
103 Если (Nbits & 1)
105   Вызывает bitrev_initial_radix8_core_vec4<ElemF32x4, NeonBitReverse>(out, in, N, sign)
106   Возвращает 8
108 Иначе
110   Вызывает bitrev_initial_radix4_core_vec4<ElemF32x4, NeonBitReverse>(out, in, N, sign)
111   Возвращает 4
```

<a id="sym-1519407"></a>

## radaudio_fft_impl::ElemF32x4::store_interleaved

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_neon.cpp, строка 115 · function

```
void radaudio_fft_impl::ElemF32x4::store_interleaved(float * dest,ElemF32x4 re,ElemF32x4 im)
```

AST · строки 115–119

```
117 Объявляет — float32x4x2_t pair = { re.v, im.v };
118 Вызывает vst2q_f32(dest, pair)
```

<a id="sym-1519408"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::ElemF32x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 21 · function

```
radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::ElemF32x4()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1519409"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::ElemF32x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 22 · function

```
radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::ElemF32x4(__m128 x)
```

AST · строки 22–22

```
22 Инициализирует — : v(x)
22 Пустое тело функции.
```

<a id="sym-1519410"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::load

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 24 · function

```
ElemF32x4 radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::load(float const * ptr)
```

AST · строки 24–24

```
24 Возвращает ElemF32x4(_mm_loadu_ps(ptr))
```

<a id="sym-1519411"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::store

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 25 · function

```
void radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::store(float * ptr)
```

Передаёт управление _mm_storeu_ps с аргументами ptr, v. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает _mm_storeu_ps(ptr, v)
```

<a id="sym-1519412"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::operator +

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 27 · function

```
ElemF32x4 radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::operator +(ElemF32x4 b) const
```

AST · строки 27–27

```
27 Возвращает ElemF32x4(_mm_add_ps(v, b.v))
```

<a id="sym-1519413"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::operator -

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 28 · function

```
ElemF32x4 radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::operator -(ElemF32x4 b) const
```

AST · строки 28–28

```
28 Возвращает ElemF32x4(_mm_sub_ps(v, b.v))
```

<a id="sym-1519414"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::operator *

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 29 · function

```
ElemF32x4 radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::operator *(ElemF32x4 b) const
```

AST · строки 29–29

```
29 Возвращает ElemF32x4(_mm_mul_ps(v, b.v))
```

<a id="sym-1519415"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::reverse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 30 · function

```
ElemF32x4 radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::reverse() const
```

AST · строки 30–30

```
30 Возвращает ElemF32x4(_mm_shuffle_ps(v, v, _MM_SHUFFLE(0, 1, 2, 3)))
```

<a id="sym-1519416"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::radix2_twiddle

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 32 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::radix2_twiddle(ElemF32x4 & ar,ElemF32x4 & ai,ElemF32x4 & br,ElemF32x4 & bi,ElemF32x4 wr,ElemF32x4 wi)
```

Передаёт управление radix2_twiddle_unfused с аргументами ar, ai, br, bi, wr, wi. Сам вызов записан как отдельная инструкция.

AST · строки 32–37

```
36 Вызывает radix2_twiddle_unfused(ar, ai, br, bi, wr, wi)
```

<a id="sym-1519417"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::load_deinterleave

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 39 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::load_deinterleave(ElemF32x4 & re,ElemF32x4 & im,float const * ptr)
```

AST · строки 39–48

```
42 Объявляет — const __m128 a0 = _mm_load_ps(ptr);
43 Объявляет — const __m128 a1 = _mm_load_ps(ptr + 4);
46 Записывает в re.v значение _mm_shuffle_ps(a0, a1, _MM_SHUFFLE(2, 0, 2, 0))
47 Записывает в im.v значение _mm_shuffle_ps(a0, a1, _MM_SHUFFLE(3, 1, 3, 1))
```

<a id="sym-1519418"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::transpose4x4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 50 · function

```
RADFORCEINLINE void radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::transpose4x4(ElemF32x4 & A,ElemF32x4 & B,ElemF32x4 & C,ElemF32x4 & D)
```

AST · строки 50–63

```
53 Объявляет — const __m128 t0 = _mm_unpacklo_ps(A.v, C.v);
54 Объявляет — const __m128 t1 = _mm_unpacklo_ps(B.v, D.v);
55 Объявляет — const __m128 t2 = _mm_unpackhi_ps(A.v, C.v);
56 Объявляет — const __m128 t3 = _mm_unpackhi_ps(B.v, D.v);
59 Записывает в A.v значение _mm_unpacklo_ps(t0, t1)
60 Записывает в B.v значение _mm_unpackhi_ps(t0, t1)
61 Записывает в C.v значение _mm_unpacklo_ps(t2, t3)
62 Записывает в D.v значение _mm_unpackhi_ps(t2, t3)
```

<a id="sym-1519419"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::bitrev_initial_radix4

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 65 · function

```
size_t radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::bitrev_initial_radix4(float * out,float const * in,size_t N,FftSign sign)
```

AST · строки 65–76

```
67 Объявляет — size_t const Nbits = bitrev_initial_radix4_core_vec4<ElemF32x4>(out, in, N, sign);
69 Если (Nbits & 1)
71   Вызывает initial_radix2_core_vec4<ElemF32x4>(out, N, sign)
72   Возвращает 8
74 Иначе
75   Возвращает 4
```

<a id="sym-1519420"></a>

## radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::store_interleaved

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_sse2.cpp, строка 78 · function

```
void radaudio_fft_impl::__anone7a22cab0111::ElemF32x4::store_interleaved(float * dest,ElemF32x4 re,ElemF32x4 im)
```

AST · строки 78–84

```
80 Объявляет — __m128 i0 = _mm_unpacklo_ps(re.v, im.v);
81 Объявляет — __m128 i1 = _mm_unpackhi_ps(re.v, im.v);
82 Вызывает _mm_store_ps(dest + 0, i0)
83 Вызывает _mm_store_ps(dest + 4, i1)
```

<a id="sym-1519421"></a>

## FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_tables.inl, строка 2 · prototype

```
FFT_ALIGN(float,s_fft_twiddles[1024])
```

[Одноимённые определения макроса](macros.md#macro-554)

Комментарий исходника

```
Copyright Epic Games Tools, LLC. All Rights Reserved.
```

<a id="sym-1519422"></a>

## FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_tables.inl, строка 133 · prototype

```
FFT_ALIGN(float,s_mdct_short_twiddles[128])
```

[Одноимённые определения макроса](macros.md#macro-554)

<a id="sym-1519423"></a>

## FFT_ALIGN

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_tables.inl, строка 152 · prototype

```
FFT_ALIGN(float,s_mdct_long_twiddles[1024])
```

[Одноимённые определения макроса](macros.md#macro-554)

<a id="sym-1519424"></a>

## decode_features

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 41 · function

```
radaudio_cpu_features decode_features(const CpuFlagVariant * variant)
```

AST · строки 41–62

```
43 Объявляет — radaudio_cpu_features decoded = {};
45 Ветка препроцессора — #if defined(DO_BUILD_SSE4)
46   Если (variant->flags & CPUFLAGS_SSE2)
48     Записывает в decoded.has_sse2 значение 1
51 Ветка препроцессора — #if defined(DO_BUILD_AVX2)
52   Если (variant->flags & CPUFLAGS_AVX2)
54     Записывает в decoded.has_ssse3 значение 1
55     Записывает в decoded.has_sse4_1 значение 1
56     Записывает в decoded.has_popcnt значение 1
57     Записывает в decoded.has_avx2 значение 1
61 Возвращает decoded
```

<a id="sym-1519425"></a>

## mdct_ref_sparse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 68 · function

```
void mdct_ref_sparse(float * mdct_coef,size_t N,float const * signal0,float const * signal1,int n0,int n1)
```

AST · строки 68–87

```
70 Объявляет — int Nint = static_cast<int>(N);
72 Объявляет — double const kPi = 3.1415926535897932384626433832795;
73 Объявляет — double nbias0 = (Nint + 1.0) / 2.0;
74 Объявляет — double nbias1 = nbias0 + Nint;
75 Объявляет — double mult = kPi/Nint;
76 Объявляет — double scale = sqrt(2.0 / Nint);
78 Цикл — for (int k = 0; k < Nint; k++)
80   Объявляет — double sum = 0.0;
81   Объявляет — double kfactor = mult * (k + 0.5);
82   Цикл — for (int n = n0; n <= n1; n++)
83     Обновляет sum операцией += с signal0[n]*cos(kfactor * (n + nbias0)) + signal1[n]*cos(kfactor * (n + nbias1))
85   Записывает в mdct_coef[k] значение static_cast<float>(sum * scale)
```

<a id="sym-1519426"></a>

## imdct_ref_sparse

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 93 · function

```
void imdct_ref_sparse(float * signal0,float * signal1,float const * mdct_coef,size_t N,int k0,int k1)
```

AST · строки 93–119

```
95 Объявляет — int Nint = static_cast<int>(N);
97 Объявляет — double const kPi = 3.1415926535897932384626433832795;
98 Объявляет — double nbias0 = (Nint + 1.0) / 2.0;
99 Объявляет — double nbias1 = nbias0 + Nint;
100 Объявляет — double mult = kPi/Nint;
101 Объявляет — double scale = sqrt(2.0 / Nint);
103 Цикл — for (int n = 0; n < Nint; n++)
105   Объявляет — double sum0 = 0.0;
106   Объявляет — double sum1 = 0.0;
107   Объявляет — double nfactor0 = mult * (n + nbias0);
108   Объявляет — double nfactor1 = mult * (n + nbias1);
109   Цикл — for (int k = k0; k <= k1; k++)
111     Объявляет — double kfactor = k + 0.5;
112     Обновляет sum0 операцией += с mdct_coef[k]*cos(nfactor0 * kfactor)
113     Обновляет sum1 операцией += с mdct_coef[k]*cos(nfactor1 * kfactor)
116   Записывает в signal0[n] значение static_cast<float>(sum0 * scale)
117   Записывает в signal1[n] значение static_cast<float>(sum1 * scale)
```

<a id="sym-1519427"></a>

## norm2

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 121 · function

```
double norm2(float const * a,size_t N)
```

AST · строки 121–128

```
123 Объявляет — double sum_sq = 0.0;
124 Цикл — for (size_t i = 0; i < N; i++)
125   Обновляет sum_sq операцией += с (double)a[i] * (double)a[i]
127 Возвращает sqrt(sum_sq)
```

<a id="sym-1519428"></a>

## norm2_diff

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 130 · function

```
double norm2_diff(float const * a,float const * b,size_t N)
```

AST · строки 130–140

```
132 Объявляет — double diff_mag_sq = 0.0;
133 Цикл — for (size_t i = 0; i < N; i++)
135   Объявляет — double d = (double)a[i] - (double)b[i];
136   Обновляет diff_mag_sq операцией += с d * d
139 Возвращает sqrt(diff_mag_sq)
```

<a id="sym-1519429"></a>

## pcg32_random_r

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 147 · function

```
uint32_t pcg32_random_r(pcg32_random_t * rng)
```

AST · строки 147–156

```
149 Объявляет — uint64_t oldstate = rng->state;
151 Записывает в rng->state значение oldstate * 6364136223846793005ULL + (rng->inc|1)
153 Объявляет — uint32_t xorshifted = (uint32_t) (((oldstate >> 18u) ^ oldstate) >> 27u);
154 Объявляет — uint32_t rot = oldstate >> 59u;
155 Возвращает (xorshifted >> rot) | (xorshifted << ((0u - rot) & 31))
```

<a id="sym-1519430"></a>

## unit_random_float

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 160 · function

```
float unit_random_float(pcg32_random_t * rng)
```

AST · строки 160–164

```
162 Объявляет — uint32_t x = pcg32_random_r(rng);
163 Возвращает 2.0f * ((x & 0xffffff) / 16777216.0f) - 1.0f
```

<a id="sym-1519431"></a>

## test_mdct

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 166 · function

```
bool test_mdct(size_t N)
```

Текст тела в диапазоне Ctags · строки 166–270

```
168 Строка реализации — radaudio_cpu_features cpu_none = {};
170 Условие в исходнике — if (N > RADAUDIO_LONG_BLOCK_LEN)
171 Возвращает — return false;
173 Строка реализации — RAD_ALIGN(float, signal[RADAUDIO_LONG_BLOCK_LEN * 2 * 3], 64);
174 Строка реализации — RAD_ALIGN(float, coeffs[RADAUDIO_LONG_BLOCK_LEN * 3], 64);
175 Строка реализации — RAD_ALIGN(float, workspace[RADAUDIO_LONG_BLOCK_LEN], 64);
177 Строка реализации — printf("mdct N=%zd:\n", N);
178 Строка реализации — const int nIters = 100;
180 Цикл — for (int iter = 0; iter < nIters; ++iter)
183 Цикл — for (size_t i = 0; i < N * 2 * 2; ++i)
184 Строка реализации — signal[i] = unit_random_float(&s_pcg_rand);
186 Строка реализации — float linear_coeff = 2.0f + 1.75f * unit_random_float(&s_pcg_rand);
189 Цикл — for (size_t i = 0; i < N * 2; ++i)
190 Строка реализации — signal[N*4 + i] = signal[i] + linear_coeff * signal[N*2 + i];
193 Цикл — for (size_t i = 0; i < 3; ++i)
194 Строка реализации — radaudio_mdct_fft(cpu_none, &coeffs[N*i], N, &signal[i*2*N], &signal[(i*2+1)*N], workspace);
197 Цикл — for (size_t i = 0; i < N; ++i)
198 Строка реализации — coeffs[N*2 + i] -= coeffs[i] + linear_coeff * coeffs[N + i];
200 Строка реализации — double err = norm2(&coeffs[N*2], N);
201 Условие в исходнике — if (err > 1e-4)
203 Строка реализации — printf("  MDCT fail N=%zd test=%d (L2 err=%.5f)\n", N, iter, err);
204 Возвращает — return false;
208 Строка реализации — printf("  linearity pass\n");
212 Цикл — for (size_t i = 0; i < N*2; ++i)
214 Цикл — for (size_t j = 0; j < N*2; ++j)
215 Строка реализации — signal[j] = (i == j) ? 1.0f : 0.0f;
217 Строка реализации — int n0 = (int) (i & (N - 1));
218 Строка реализации — float *tst_results = &coeffs[0];
219 Строка реализации — float *ref_results = &coeffs[N];
221 Строка реализации — radaudio_mdct_fft(cpu_none, tst_results, N, &signal[0], &signal[N], workspace);
222 Строка реализации — mdct_ref_sparse(ref_results, N, &signal[0], &signal[N], n0, n0);
224 Строка реализации — double err = norm2_diff(tst_results, ref_results, N);
225 Условие в исходнике — if (err > 1e-4)
227 Строка реализации — printf("  MDCT basis fail N=%zd i=%zd (L2 err=%.5f)\n", N, i, err);
228 Цикл — for (size_t j = 0; j < N; ++j)
229 Строка реализации — printf("[%4zd] ref=%10.5f tst=%10.5f\n", j, ref_results[j], tst_results[j]);
231 Возвращает — return false;
235 Строка реализации — printf("  basis pass\n");
238 Цикл — for (int iter = 0; iter < nIters; ++iter)
241 Цикл — for (size_t i = 0; i < N * 2; ++i)
242 Строка реализации — signal[i] = unit_random_float(&s_pcg_rand);
244 Строка реализации — float *ref_results = &coeffs[0];
245 Строка реализации — float *tst_results = &coeffs[N];
248 Строка реализации — radaudio_mdct_fft(cpu_none, ref_results, N, &signal[0], &signal[N], workspace);
250 Цикл — for (const CpuFlagVariant& variant : s_cpu_variants)
252 Строка реализации — radaudio_cpu_features features = decode_features(&variant);
255 Строка реализации — radaudio_mdct_fft(features, tst_results, N, &signal[0], &signal[N], workspace);
259 Условие в исходнике — if (memcmp(ref_results, tst_results, N * sizeof(float)) != 0)
261 Строка реализации — printf("  MDCT CPU variant fail type=%s N=%zd iter=%d\n", variant.name, N, iter);
262 Возвращает — return false;
267 Строка реализации — printf("  CPU variants pass\n");
269 Возвращает — return true;
```

<a id="sym-1519432"></a>

## test_imdct

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 272 · function

```
bool test_imdct(size_t N)
```

Текст тела в диапазоне Ctags · строки 272–386

```
274 Строка реализации — radaudio_cpu_features cpu_none = {};
276 Условие в исходнике — if (N > RADAUDIO_LONG_BLOCK_LEN)
277 Возвращает — return false;
279 Строка реализации — RAD_ALIGN(float, signal[RADAUDIO_LONG_BLOCK_LEN * 2 * 3], 64);
280 Строка реализации — RAD_ALIGN(float, coeffs[RADAUDIO_LONG_BLOCK_LEN * 3], 64);
281 Строка реализации — RAD_ALIGN(float, workspace[RADAUDIO_LONG_BLOCK_LEN], 64);
283 Строка реализации — printf("imdct N=%zd:\n", N);
284 Строка реализации — const int nIters = 100;
286 Цикл — for (int iter = 0; iter < nIters; ++iter)
289 Цикл — for (size_t i = 0; i < N * 2; ++i)
290 Строка реализации — coeffs[i] = unit_random_float(&s_pcg_rand);
292 Строка реализации — float linear_coeff = 2.0f + 1.75f * unit_random_float(&s_pcg_rand);
295 Цикл — for (size_t i = 0; i < N; ++i)
296 Строка реализации — coeffs[N*2 + i] = coeffs[i] + linear_coeff * coeffs[N + i];
299 Цикл — for (size_t i = 0; i < 3; ++i)
301 Строка реализации — memcpy(workspace, &coeffs[i*N], N*sizeof(float));
302 Строка реализации — radaudio_imdct_fft_only_middle(cpu_none, &signal[i*N], workspace, N);
306 Цикл — for (size_t i = 0; i < N; ++i)
307 Строка реализации — signal[N*2 + i] -= signal[i] + linear_coeff * signal[N + i];
309 Строка реализации — double err = norm2(&signal[N*2], N);
310 Условие в исходнике — if (err > 1e-4)
312 Строка реализации — printf("  IMDCT fail N=%zd test=%d (L2 err=%.5f)\n", N, iter, err);
313 Возвращает — return false;
317 Строка реализации — printf("  linearity pass\n");
321 Цикл — for (size_t i = 0; i < N; ++i)
323 Цикл — for (size_t j = 0; j < N; ++j)
324 Строка реализации — coeffs[j] = (i == j) ? 1.0f : 0.0f;
326 Строка реализации — int k0 = (int) i;
327 Строка реализации — float *tst_results = &signal[0];
328 Строка реализации — float *ref_results = &signal[N*2];
332 Строка реализации — memcpy(workspace, coeffs, N*sizeof(float));
333 Строка реализации — radaudio_imdct_fft_only_middle(cpu_none, &tst_results[N/2], workspace, N);
334 Строка реализации — imdct_ref_sparse(&ref_results[0], &ref_results[N], coeffs, N, k0, k0);
337 Строка реализации — double err = norm2_diff(&tst_results[N/2], &ref_results[N/2], N);
338 Условие в исходнике — if (err > 1e-4)
340 Строка реализации — printf("  IMDCT basis fail N=%zd i=%zd (L2 err=%.5f)\n", N, i, err);
341 Цикл — for (size_t j = 0; j < N; ++j)
342 Строка реализации — printf("[%4zd] ref=%10.5f tst=%10.5f\n", j, ref_results[j], tst_results[j]);
344 Возвращает — return false;
348 Строка реализации — printf("  basis pass\n");
351 Цикл — for (int iter = 0; iter < nIters; ++iter)
354 Цикл — for (size_t i = 0; i < N; ++i)
355 Строка реализации — coeffs[i] = unit_random_float(&s_pcg_rand);
357 Строка реализации — float *ref_results = &signal[0];
358 Строка реализации — float *tst_results = &signal[N];
361 Строка реализации — memcpy(workspace, coeffs, N*sizeof(float));
362 Строка реализации — radaudio_imdct_fft_only_middle(cpu_none, ref_results, workspace, N);
364 Цикл — for (const CpuFlagVariant& variant : s_cpu_variants)
366 Строка реализации — radaudio_cpu_features features = decode_features(&variant);
369 Строка реализации — memcpy(workspace, coeffs, N*sizeof(float));
370 Строка реализации — radaudio_imdct_fft_only_middle(features, tst_results, workspace, N);
374 Условие в исходнике — if (memcmp(ref_results, tst_results, N * sizeof(float)) != 0)
376 Строка реализации — printf("  IMDCT CPU variant fail type=%s N=%zd iter=%d\n", variant.name, N, iter);
377 Возвращает — return false;
382 Строка реализации — printf("  CPU variants pass\n");
384 Возвращает — return true;
```

<a id="sym-1519433"></a>

## main

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/radaudio_mdct_test.cpp, строка 388 · function

```
int main()
```

AST · строки 388–398

```
390 Если (!test_mdct(RADAUDIO_SHORT_BLOCK_LEN))
390   Возвращает 1
391 Если (!test_mdct(RADAUDIO_LONG_BLOCK_LEN))
391   Возвращает 1
393 Если (!test_imdct(RADAUDIO_SHORT_BLOCK_LEN))
393   Возвращает 1
394 Если (!test_imdct(RADAUDIO_LONG_BLOCK_LEN))
394   Возвращает 1
396 Вызывает printf("all ok!\n")
397 Возвращает 0
```

<a id="sym-1519434"></a>

## _byteswap_ushort

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 627 · prototype

```
RADDEFFUNC unsigned short __cdecl _byteswap_ushort(unsigned short _Short)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519435"></a>

## _byteswap_ulong

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 628 · prototype

```
RADDEFFUNC unsigned long __cdecl _byteswap_ulong(unsigned long _Long)
```

[Одноимённые определения макроса](macros.md#macro-2256)

<a id="sym-1519436"></a>

## _byteswap_uint64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 634 · prototype

```
RADDEFFUNC unsigned __int64 __cdecl _byteswap_uint64(unsigned __int64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519437"></a>

## RR_BSWAP16

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 638 · function

```
RADDEFFUNC RADFORCEINLINE unsigned long RR_BSWAP16(unsigned long _Long)
```

Границы Ctags с фрагментами · строки 638–646

```
640 Фрагмент с неоднозначным синтаксисом — __asm
641 Объявляет — mov eax, [_Long]
642 Объявляет — rol ax, 8 mov [_Long], eax;
645 Возвращает _Long
```

<a id="sym-1519438"></a>

## RR_BSWAP32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 648 · function

```
RADDEFFUNC RADFORCEINLINE unsigned long RR_BSWAP32(unsigned long _Long)
```

Границы Ctags с фрагментами · строки 648–656

```
650 Фрагмент с неоднозначным синтаксисом — __asm
651 Объявляет — mov eax, [_Long]
652 Объявляет — bswap eax mov [_Long], eax
655 Возвращает _Long
```

<a id="sym-1519439"></a>

## RR_BSWAP64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 658 · function

```
RADDEFFUNC RADFORCEINLINE unsigned __int64 RR_BSWAP64(unsigned __int64 _Long)
```

Границы Ctags с фрагментами · строки 658–669

```
660 Фрагмент с неоднозначным синтаксисом — __asm
661 Объявляет — mov eax, DWORD PTR _Long mov edx, DWORD PTR _Long+4 bswap eax bswap edx mov DWORD PTR _Long, edx mov DWORD PTR _Long+4, eax
668 Возвращает _Long
```

<a id="sym-1519440"></a>

## _byteswap_ushort

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 714 · prototype

```
RADDEFFUNC unsigned short __cdecl _byteswap_ushort(unsigned short _Short)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519441"></a>

## _byteswap_ulong

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 715 · prototype

```
RADDEFFUNC unsigned long __cdecl _byteswap_ulong(unsigned long _Long)
```

[Одноимённые определения макроса](macros.md#macro-2256)

<a id="sym-1519442"></a>

## _byteswap_uint64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 716 · prototype

```
RADDEFFUNC unsigned __int64 __cdecl _byteswap_uint64(unsigned __int64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519443"></a>

## _lrotl

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 825 · prototype

```
RADDEFFUNC unsigned long __cdecl _lrotl(unsigned long,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519444"></a>

## _rotl64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrCore.h, строка 841 · prototype

```
RADDEFFUNC unsigned __int64 __cdecl _rotl64(unsigned __int64 _Val,int _Shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519445"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 23 · prototype

```
U32 rrClz32(U32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519446"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 24 · prototype

```
U32 rrClz64(U64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519447"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 25 · prototype

```
U32 rrCtz32(U32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519448"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 26 · prototype

```
U32 rrCtz64(U64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519449"></a>

## rrClzBytes32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 28 · prototype

```
U32 rrClzBytes32(U32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519450"></a>

## rrClzBytes64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 29 · prototype

```
U32 rrClzBytes64(U64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519451"></a>

## rrCtzBytes32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 30 · prototype

```
U32 rrCtzBytes32(U32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519452"></a>

## rrCtzBytes64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 31 · prototype

```
U32 rrCtzBytes64(U64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519453"></a>

## rrLowestSetBitMask32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 42 · function

```
RADINLINE U32 rrLowestSetBitMask32(U32 val)
```

AST · строки 42–42

```
42 Возвращает val & (0 - val)
```

<a id="sym-1519454"></a>

## rrLowestSetBitMask64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 43 · function

```
RADINLINE U64 rrLowestSetBitMask64(U64 val)
```

AST · строки 43–43

```
43 Возвращает val & (0 - val)
```

<a id="sym-1519455"></a>

## rrMaskThroughToLowestSet32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 46 · function

```
RADINLINE U32 rrMaskThroughToLowestSet32(U32 val)
```

AST · строки 46–46

```
46 Возвращает val ^ (val - 1)
```

<a id="sym-1519456"></a>

## rrMaskThroughToLowestSet64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 47 · function

```
RADINLINE U64 rrMaskThroughToLowestSet64(U64 val)
```

AST · строки 47–47

```
47 Возвращает val ^ (val - 1)
```

<a id="sym-1519457"></a>

## rrClearLowestSetBit32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 50 · function

```
RADINLINE U32 rrClearLowestSetBit32(U32 val)
```

AST · строки 50–50

```
50 Возвращает val & (val - 1)
```

<a id="sym-1519458"></a>

## rrClearLowestSetBit64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 51 · function

```
RADINLINE U64 rrClearLowestSetBit64(U64 val)
```

AST · строки 51–51

```
51 Возвращает val & (val - 1)
```

<a id="sym-1519459"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 56 · function

```
RADINLINE U32 rrClz32(U32 val)
```

Возвращает результат __builtin_clz с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает __builtin_clz(val)
```

<a id="sym-1519460"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 57 · function

```
RADINLINE U32 rrClz64(U64 val)
```

Возвращает результат __builtin_clzll с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает __builtin_clzll(val)
```

<a id="sym-1519461"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 59 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

Возвращает результат __builtin_ctz с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает __builtin_ctz(val)
```

<a id="sym-1519462"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 60 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

Возвращает результат __builtin_ctzll с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает __builtin_ctzll(val)
```

<a id="sym-1519463"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 75 · function

```
RADINLINE U32 rrClz32(U32 val)
```

Возвращает результат _CountLeadingZeros с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает _CountLeadingZeros(val)
```

<a id="sym-1519464"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 76 · function

```
RADINLINE U32 rrClz64(U64 val)
```

Возвращает результат _CountLeadingZeros64 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает _CountLeadingZeros64(val)
```

<a id="sym-1519465"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 80 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

AST · строки 80–80

```
80 Возвращает 31 - rrClz32(val & (0u - val))
```

<a id="sym-1519466"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 81 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 81–81

```
81 Возвращает 63 - rrClz64(val & (0ull - val))
```

<a id="sym-1519467"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 89 · function

```
RADINLINE U32 rrClz32(U32 val)
```

Возвращает результат _arm_clz с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает _arm_clz(val)
```

<a id="sym-1519468"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 90 · function

```
RADINLINE U32 rrClz64(U64 val)
```

AST · строки 90–90

```
90 Объявляет — U32 hi = (U32) (val >> 32);
90 Возвращает hi ? rrClz32(hi) : 32 + rrClz32((U32) val)
```

<a id="sym-1519469"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 94 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

AST · строки 94–94

```
94 Возвращает 31 - rrClz32(val & (0u - val))
```

<a id="sym-1519470"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 95 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 95–95

```
95 Возвращает 63 - rrClz64(val & (0ull - val))
```

<a id="sym-1519471"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 103 · function

```
RADINLINE U32 rrClz32(U32 val)
```

Возвращает результат _CountLeadingZeros с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает _CountLeadingZeros(val)
```

<a id="sym-1519472"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 104 · function

```
RADINLINE U32 rrClz64(U64 val)
```

Возвращает результат _CountLeadingZeros64 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает _CountLeadingZeros64(val)
```

<a id="sym-1519473"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 108 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

AST · строки 108–108

```
108 Возвращает 31 - rrClz32(val & (0u - val))
```

<a id="sym-1519474"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 109 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 109–109

```
109 Возвращает 63 - rrClz64(val & (0ull - val))
```

<a id="sym-1519475"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 117 · function

```
RADINLINE U32 rrClz32(U32 val)
```

Возвращает результат _lzcnt_u32 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает _lzcnt_u32(val)
```

<a id="sym-1519476"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 118 · function

```
RADINLINE U32 rrClz64(U64 val)
```

AST · строки 118–118

```
118 Возвращает (U32) _lzcnt_u64(val)
```

<a id="sym-1519477"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 120 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

Возвращает результат _tzcnt_u32 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает _tzcnt_u32(val)
```

<a id="sym-1519478"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 121 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 121–121

```
121 Возвращает (U32) _tzcnt_u64(val)
```

<a id="sym-1519479"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 129 · function

```
RADINLINE U32 rrClz32(U32 val)
```

AST · строки 129–129

```
129 Объявляет — unsigned long idx;
129 Вызывает _BitScanReverse(&idx, val)
129 Возвращает 31 - idx
```

<a id="sym-1519480"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 130 · function

```
RADINLINE U32 rrClz64(U64 val)
```

AST · строки 130–130

```
130 Объявляет — unsigned long idx;
130 Вызывает _BitScanReverse64(&idx, val)
130 Возвращает 63 - idx
```

<a id="sym-1519481"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 132 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

AST · строки 132–132

```
132 Объявляет — unsigned long idx;
132 Вызывает _BitScanForward(&idx, val)
132 Возвращает idx
```

<a id="sym-1519482"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 133 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 133–133

```
133 Объявляет — unsigned long idx;
133 Вызывает _BitScanForward64(&idx, val)
133 Возвращает idx
```

<a id="sym-1519483"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 141 · function

```
RADINLINE U32 rrClz32(U32 val)
```

AST · строки 141–141

```
141 Объявляет — unsigned long idx;
141 Вызывает _BitScanReverse(&idx, val)
141 Возвращает 31 - idx
```

<a id="sym-1519484"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 142 · function

```
RADINLINE U32 rrClz64(U64 val)
```

AST · строки 142–142

```
142 Объявляет — U32 hi = (U32) (val >> 32);
142 Возвращает hi ? rrClz32(hi) : 32 + rrClz32((U32) val)
```

<a id="sym-1519485"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 144 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

AST · строки 144–144

```
144 Объявляет — unsigned long idx;
144 Вызывает _BitScanForward(&idx, val)
144 Возвращает idx
```

<a id="sym-1519486"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 145 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 145–145

```
145 Объявляет — U32 lo = (U32) val;
145 Возвращает lo ? rrCtz32(lo) : 32 + rrCtz32((U32) (val >> 32))
```

<a id="sym-1519487"></a>

## rrClzBytes32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 165 · function

```
RADINLINE U32 rrClzBytes32(U32 val)
```

AST · строки 165–165

```
165 Возвращает rrClz32(val) >> 3
```

<a id="sym-1519488"></a>

## rrClzBytes64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 166 · function

```
RADINLINE U32 rrClzBytes64(U64 val)
```

AST · строки 166–166

```
166 Возвращает rrClz64(val) >> 3
```

<a id="sym-1519489"></a>

## rrCtzBytes32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 168 · function

```
RADINLINE U32 rrCtzBytes32(U32 val)
```

AST · строки 168–168

```
168 Возвращает rrCtz32(val) >> 3
```

<a id="sym-1519490"></a>

## rrCtzBytes64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 169 · function

```
RADINLINE U32 rrCtzBytes64(U64 val)
```

AST · строки 169–169

```
169 Возвращает rrCtz64(val) >> 3
```

<a id="sym-1519491"></a>

## rrClz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 177 · function

```
RADINLINE U32 rrClz32(U32 val)
```

AST · строки 177–187

```
180 Объявляет — static U8 const lut[16] = { 0,1,2,2, 3,3,3,3, 4,4,4,4, 4,4,4,4 };
182 Объявляет — U32 nz = 32;
183 Если (val & 0xffff0000u)
183   Обновляет nz операцией -= с 16
183   Обновляет val операцией >>= с 16
184 Если (val & 0x0000ff00u)
184   Обновляет nz операцией -= с 8
184   Обновляет val операцией >>= с 8
185 Если (val & 0x000000f0u)
185   Обновляет nz операцией -= с 4
185   Обновляет val операцией >>= с 4
186 Возвращает nz - lut[val & 0xf]
```

<a id="sym-1519492"></a>

## rrCtz32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 189 · function

```
RADINLINE U32 rrCtz32(U32 val)
```

AST · строки 189–199

```
192 Объявляет — static U8 const lut[16] = { 4,0,1,0, 2,0,1,0, 3,0,1,0, 2,0,1,0 };
194 Объявляет — U32 nz = 0;
195 Если ((val & 0xffff) == 0)
195   Обновляет nz операцией += с 16
195   Обновляет val операцией >>= с 16
196 Если ((val & 0x00ff) == 0)
196   Обновляет nz операцией += с 8
196   Обновляет val операцией >>= с 8
197 Если ((val & 0x000f) == 0)
197   Обновляет nz операцией += с 4
197   Обновляет val операцией >>= с 4
198 Возвращает nz + lut[val & 0xf]
```

<a id="sym-1519493"></a>

## rrClz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 201 · function

```
RADINLINE U32 rrClz64(U64 val)
```

AST · строки 201–201

```
201 Объявляет — U32 hi = (U32) (val >> 32);
201 Возвращает hi ? rrClz32(hi) : 32 + rrClz32((U32) val)
```

<a id="sym-1519494"></a>

## rrCtz64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 202 · function

```
RADINLINE U32 rrCtz64(U64 val)
```

AST · строки 202–202

```
202 Объявляет — U32 lo = (U32) val;
202 Возвращает lo ? rrCtz32(lo) : 32 + rrCtz32((U32) (val >> 32))
```

<a id="sym-1519495"></a>

## rrClzBytes32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 206 · function

```
RADINLINE U32 rrClzBytes32(U32 val)
```

AST · строки 206–213

```
209 Если (val & 0xff000000u)
209   Возвращает 0
210 Если (val & 0x00ff0000u)
210   Возвращает 1
211 Если (val & 0x0000ff00u)
211   Возвращает 2
212 Возвращает 3
```

<a id="sym-1519496"></a>

## rrCtzBytes32

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 215 · function

```
RADINLINE U32 rrCtzBytes32(U32 val)
```

AST · строки 215–222

```
218 Если (val & 0x000000ffu)
218   Возвращает 0
219 Если (val & 0x0000ff00u)
219   Возвращает 1
220 Если (val & 0x00ff0000u)
220   Возвращает 2
221 Возвращает 3
```

<a id="sym-1519497"></a>

## rrClzBytes64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 224 · function

```
RADINLINE U32 rrClzBytes64(U64 val)
```

AST · строки 224–224

```
224 Объявляет — U32 hi = (U32) (val >> 32);
224 Возвращает hi ? rrClzBytes32(hi) : 4 + rrClzBytes32((U32) val)
```

<a id="sym-1519498"></a>

## rrCtzBytes64

Source/Runtime/RadAudioCodec/SDK/Src/RadAudio/rrbits.h, строка 225 · function

```
RADINLINE U32 rrCtzBytes64(U64 val)
```

AST · строки 225–225

```
225 Объявляет — U32 lo = (U32) val;
225 Возвращает lo ? rrCtzBytes32(lo) : 4 + rrCtzBytes32((U32) (val >> 32))
```

<a id="sym-1519499"></a>

## IMPLEMENT_MODULE

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RawMesh)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1519500"></a>

## FRawMesh::Empty

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 17 · function

```
void FRawMesh::Empty()
```

AST · строки 17–31

```
19 Вызывает FaceMaterialIndices.Empty()
20 Вызывает FaceSmoothingMasks.Empty()
21 Вызывает VertexPositions.Empty()
22 Вызывает WedgeIndices.Empty()
23 Вызывает WedgeTangentX.Empty()
24 Вызывает WedgeTangentY.Empty()
25 Вызывает WedgeTangentZ.Empty()
26 Вызывает WedgeColors.Empty()
27 Цикл — for (int32 i = 0; i < MAX_MESH_TEXTURE_COORDS; ++i)
29   Вызывает WedgeTexCoords[i].Empty()
```

<a id="sym-1519501"></a>

## ValidateArraySize

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 34 · function

```
bool ValidateArraySize(ArrayType const & Array,int32 ExpectedSize)
```

AST · строки 34–37

```
36 Возвращает Array.Num() == 0 || Array.Num() == ExpectedSize
```

<a id="sym-1519502"></a>

## FRawMesh::IsValid

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 39 · function

```
bool FRawMesh::IsValid() const
```

AST · строки 39–71

```
41 Объявляет — int32 NumVertices = VertexPositions.Num();
42 Объявляет — int32 NumWedges = WedgeIndices.Num();
43 Объявляет — int32 NumFaces = NumWedges / 3;
45 Объявляет — bool bValid = NumVertices > 0 && NumWedges > 0 && NumFaces > 0 && (NumWedges / 3) == NumFaces && ValidateArraySize(FaceMaterialIndices, NumFaces) && ValidateArraySize(FaceSmoothingMasks, NumFaces) && ValidateArraySize(WedgeTangentX, NumWedges) && ValidateArraySize(WedgeTangentY, NumWedges) && ValidateArraySize(WedgeTangentZ, NumWedges) && ValidateArraySize(WedgeColors, NumWedges) // All meshes must have a valid texture coordinate. && WedgeTexCoords[0].Num() == NumWedges;
58 Цикл — for (int32 TexCoordIndex = 1; TexCoordIndex < MAX_MESH_TEXTURE_COORDS; ++TexCoordIndex)
60   Записывает в bValid значение bValid && ValidateArraySize(WedgeTexCoords[TexCoordIndex], NumWedges)
63 Объявляет — int32 WedgeIndex = 0;
64 Цикл с условием — while (bValid && WedgeIndex < NumWedges)
66   Записывает в bValid значение bValid && ( WedgeIndices[WedgeIndex] < (uint32)NumVertices )
67   Операция — WedgeIndex++
70 Возвращает bValid
```

<a id="sym-1519503"></a>

## FRawMesh::IsValidOrFixable

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 73 · function

```
bool FRawMesh::IsValidOrFixable() const
```

AST · строки 73–105

```
75 Объявляет — int32 NumVertices = VertexPositions.Num();
76 Объявляет — int32 NumWedges = WedgeIndices.Num();
77 Объявляет — int32 NumFaces = NumWedges / 3;
78 Объявляет — int32 NumTexCoords = WedgeTexCoords[0].Num();
79 Объявляет — int32 NumFaceSmoothingMasks = FaceSmoothingMasks.Num();
80 Объявляет — int32 NumFaceMaterialIndices = FaceMaterialIndices.Num();
82 Объявляет — bool bValidOrFixable = NumVertices > 0 && NumWedges > 0 && NumFaces > 0 && (NumWedges / 3) == NumFaces && NumFaceMaterialIndices == NumFaces && NumFaceSmoothingMasks == NumFaces && ValidateArraySize(WedgeColors, NumWedges) // All meshes must have a valid texture coordinate. && NumTexCoords == NumWedges;
92 Цикл — for (int32 TexCoordIndex = 1; TexCoordIndex < MAX_MESH_TEXTURE_COORDS; ++TexCoordIndex)
94   Записывает в bValidOrFixable значение bValidOrFixable && ValidateArraySize(WedgeTexCoords[TexCoordIndex], NumWedges)
97 Объявляет — int32 WedgeIndex = 0;
98 Цикл с условием — while (bValidOrFixable && WedgeIndex < NumWedges)
100   Записывает в bValidOrFixable значение bValidOrFixable && ( WedgeIndices[WedgeIndex] < (uint32)NumVertices )
101   Операция — WedgeIndex++
104 Возвращает bValidOrFixable
```

<a id="sym-1519504"></a>

## FRawMesh::CompactMaterialIndices

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 107 · function

```
void FRawMesh::CompactMaterialIndices()
```

AST · строки 107–154

```
109 Вызывает MaterialIndexToImportIndex.Reset()
110 Если (IsValidOrFixable())
113   Объявляет — TArray<int32, TInlineAllocator<8> > NumTrianglesPerSection;
114   Объявляет — int32 NumFaces = FaceMaterialIndices.Num();
115   Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
117     Объявляет — int32 MaterialIndex = FaceMaterialIndices[FaceIndex];
118     Если (MaterialIndex >= NumTrianglesPerSection.Num())
120       Вызывает NumTrianglesPerSection.AddZeroed(MaterialIndex - NumTrianglesPerSection.Num() + 1)
122     Если (MaterialIndex >= 0)
124       Операция — NumTrianglesPerSection[MaterialIndex]++
129   Объявляет — TArray<int32, TInlineAllocator<8> > ImportIndexToMaterialIndex;
130   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumTrianglesPerSection.Num(); ++SectionIndex)
132     Объявляет — int32 NewMaterialIndex = INDEX_NONE;
133     Если (NumTrianglesPerSection[SectionIndex] > 0)
135       Записывает в NewMaterialIndex значение MaterialIndexToImportIndex.Add(SectionIndex)
137     Вызывает ImportIndexToMaterialIndex.Add(NewMaterialIndex)
141   Если (MaterialIndexToImportIndex.Num() != ImportIndexToMaterialIndex.Num())
143     Цикл — for (int32 FaceIndex = 0; FaceIndex < NumFaces; ++FaceIndex)
145       Объявляет — int32 MaterialIndex = FaceMaterialIndices[FaceIndex];
146       Записывает в FaceMaterialIndices[FaceIndex] значение ImportIndexToMaterialIndex[MaterialIndex]
149   Иначе
151     Вызывает MaterialIndexToImportIndex.Reset()
```

<a id="sym-1519505"></a>

## FRawMeshBulkData::FRawMeshBulkData

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 160 · function

```
FRawMeshBulkData::FRawMeshBulkData()
```

AST · строки 160–163

```
161 Инициализирует — : bGuidIsHash(false)
162 Пустое тело функции.
```

<a id="sym-1519506"></a>

## operator <<

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 187 · function

```
FArchive & operator <<(FArchive & Ar,FRawMesh & RawMesh)
```

Границы Ctags · строки 187–222

```
189 Объявляет — int32 Version = RAW_MESH_VER;
190 Объявляет — int32 LicenseeVersion = RAW_MESH_LIC_VER;
191 Операция — Ar << Version
192 Операция — Ar << LicenseeVersion
199 Операция — Ar << RawMesh.FaceMaterialIndices
200 Операция — Ar << RawMesh.FaceSmoothingMasks
201 Операция — Ar << RawMesh.VertexPositions
202 Операция — Ar << RawMesh.WedgeIndices
203 Операция — Ar << RawMesh.WedgeTangentX
204 Операция — Ar << RawMesh.WedgeTangentY
205 Операция — Ar << RawMesh.WedgeTangentZ
206 Цикл — for (int32 i = 0; i < MAX_MESH_TEXTURE_COORDS; ++i)
208   Операция — Ar << RawMesh.WedgeTexCoords[i]
210 Операция — Ar << RawMesh.WedgeColors
212 Если (Version < RAW_MESH_VER_REMOVE_ZERO_TRIANGLE_SECTIONS)
214   Вызывает RawMesh.CompactMaterialIndices()
216 Иначе
218   Операция — Ar << RawMesh.MaterialIndexToImportIndex
221 Возвращает Ar
```

<a id="sym-1519507"></a>

## FRawMeshBulkData::Serialize

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 224 · function

```
void FRawMeshBulkData::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 224–229

```
226 Вызывает BulkData.Serialize(Ar, Owner)
227 Операция — Ar << Guid
228 Операция — Ar << bGuidIsHash
```

<a id="sym-1519508"></a>

## GetRawMeshSerializedDataSize

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 231 · function

```
int64 GetRawMeshSerializedDataSize(const FRawMesh & InMesh)
```

AST · строки 231–250

```
233 Объявляет — int64 NumBytes = 0;
234 Обновляет NumBytes операцией += с sizeof(int32)
235 Обновляет NumBytes операцией += с sizeof(int32)
236 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.FaceMaterialIndices.Num() * InMesh.FaceMaterialIndices.GetTypeSize()
237 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.FaceSmoothingMasks.Num() * InMesh.FaceSmoothingMasks.GetTypeSize()
238 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.VertexPositions.Num() * InMesh.VertexPositions.GetTypeSize()
239 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.WedgeIndices.Num() * InMesh.WedgeIndices.GetTypeSize()
240 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.WedgeTangentX.Num() * InMesh.WedgeTangentX.GetTypeSize()
241 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.WedgeTangentY.Num() * InMesh.WedgeTangentY.GetTypeSize()
242 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.WedgeTangentZ.Num() * InMesh.WedgeTangentZ.GetTypeSize()
243 Цикл — for (int32 i = 0; i < MAX_MESH_TEXTURE_COORDS; ++i)
245   Обновляет NumBytes операцией += с sizeof(int32) + InMesh.WedgeTexCoords[i].Num() * InMesh.WedgeTexCoords[i].GetTypeSize()
247 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.WedgeColors.Num() * InMesh.WedgeColors.GetTypeSize()
248 Обновляет NumBytes операцией += с sizeof(int32) + InMesh.MaterialIndexToImportIndex.Num() * InMesh.MaterialIndexToImportIndex.GetTypeSize()
249 Возвращает NumBytes
```

<a id="sym-1519509"></a>

## FRawMeshBulkData::SaveRawMesh

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 252 · function

```
void FRawMeshBulkData::SaveRawMesh(FRawMesh & InMesh)
```

AST · строки 252–266

```
254 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRawMeshBulkData::SaveRawMesh)
256 Объявляет — int64 NumBytes = GetRawMeshSerializedDataSize(InMesh);
257 Вызывает BulkData.Lock(LOCK_READ_WRITE)
258 Объявляет — uint8* Dest = (uint8*)BulkData.Realloc(NumBytes);
259 Объявляет — FBufferWriter Ar(Dest, NumBytes);
260 Вызывает Ar.SetIsPersistent(true)
261 Операция — Ar << InMesh
262 Вызывает check(Ar.AtEnd())
263 Вызывает check(Dest == Ar.GetWriterData())
264 Вызывает BulkData.Unlock()
265 Вызывает FPlatformMisc::CreateGuid(Guid)
```

<a id="sym-1519510"></a>

## FRawMeshBulkData::LoadRawMesh

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 268 · function

```
void FRawMeshBulkData::LoadRawMesh(FRawMesh & OutMesh)
```

AST · строки 268–305

```
270 Вызывает OutMesh.Empty()
271 Если (BulkData.GetElementCount() > 0)
273   Ветка препроцессора — #if WITH_EDITOR
275     Объявляет — FRWScopeLock ScopeLock(BulkDataLock.Get(), SLT_Write);
279     Объявляет — bool bHasBeenLoadedFromFileReader = false;
280     Если (!BulkData.IsBulkDataLoaded())
283       Записывает в bHasBeenLoadedFromFileReader значение BulkData.LoadBulkDataWithFileReader()
290   Объявляет — const bool bIsPersistent = true;
291   Объявляет — FBulkDataReader Ar(BulkData, bIsPersistent);
292   Операция — Ar << OutMesh
295   Ветка препроцессора — #if WITH_EDITOR
299     Если (bHasBeenLoadedFromFileReader)
301       Вызывает verify(BulkData.UnloadBulkData())
```

<a id="sym-1519511"></a>

## FRawMeshBulkData::GetIdString

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 307 · function

```
FString FRawMeshBulkData::GetIdString() const
```

AST · строки 307–315

```
309 Объявляет — FString GuidString = Guid.ToString();
310 Если (bGuidIsHash)
312   Обновляет GuidString операцией += с TEXT("X")
314 Возвращает GuidString
```

<a id="sym-1519512"></a>

## FRawMeshBulkData::UseHashAsGuid

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 317 · function

```
void FRawMeshBulkData::UseHashAsGuid(UObject * Owner)
```

AST · строки 317–336

```
320 Объявляет — FSHA1 Sha;
321 Объявляет — TArray<TCHAR, FString::AllocatorType> OwnerName = Owner->GetPathName().GetCharArray();
322 Вызывает Sha.Update((uint8*)OwnerName.GetData(), OwnerName.Num() * OwnerName.GetTypeSize())
323 Если (BulkData.GetBulkDataSize() > 0)
325   Объявляет — uint8* Buffer = (uint8*)BulkData.Lock(LOCK_READ_ONLY);
326   Вызывает Sha.Update(Buffer, BulkData.GetBulkDataSize())
327   Вызывает BulkData.Unlock()
329 Вызывает Sha.Final()
332 Объявляет — uint32 Hash[5];
333 Вызывает Sha.GetHash((uint8*)Hash)
334 Записывает в Guid значение FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
335 Записывает в bGuidIsHash значение true
```

<a id="sym-1519513"></a>

## FRawMeshBulkData::GetBulkData

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 338 · function

```
const FByteBulkData & FRawMeshBulkData::GetBulkData() const
```

Границы Ctags · строки 338–341

```
340 Возвращает BulkData
```

<a id="sym-1519514"></a>

## FRawMeshBulkData::Empty

Source/Runtime/RawMesh/Private/RawMesh.cpp, строка 343 · function

```
void FRawMeshBulkData::Empty()
```

AST · строки 343–348

```
345 Вызывает BulkData.RemoveBulkData()
346 Вызывает Guid.Invalidate()
347 Записывает в bGuidIsHash значение false
```

<a id="sym-1519515"></a>

## FRawMesh::Empty

Source/Runtime/RawMesh/Public/RawMesh.h, строка 69 · prototype

```
void FRawMesh::Empty()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519500)

Комментарий исходника

```
Empties all data streams.
```

<a id="sym-1519516"></a>

## FRawMesh::IsValid

Source/Runtime/RawMesh/Public/RawMesh.h, строка 77 · prototype

```
bool FRawMesh::IsValid() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519502)

Комментарий исходника

```
Returns true if the mesh contains valid information.
 - Validates that stream sizes match.
 - Validates that there is at least one texture coordinate.
 - Validates that indices are valid positions in the vertex stream.
```

<a id="sym-1519517"></a>

## FRawMesh::IsValidOrFixable

Source/Runtime/RawMesh/Public/RawMesh.h, строка 85 · prototype

```
bool FRawMesh::IsValidOrFixable() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519503)

Комментарий исходника

```
Returns true if the mesh contains valid information or slightly invalid information that we can fix.
 - Validates that stream sizes match.
 - Validates that there is at least one texture coordinate.
 - Validates that indices are valid positions in the vertex stream.
```

<a id="sym-1519518"></a>

## FRawMesh::GetWedgePosition

Source/Runtime/RawMesh/Public/RawMesh.h, строка 88 · function

```
FVector3f FRawMesh::GetWedgePosition(int32 WedgeIndex) const
```

AST · строки 88–91

```
90 Возвращает VertexPositions[WedgeIndices[WedgeIndex]]
```

<a id="sym-1519519"></a>

## FRawMesh::CompactMaterialIndices

Source/Runtime/RawMesh/Public/RawMesh.h, строка 97 · prototype

```
void FRawMesh::CompactMaterialIndices()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519504)

Комментарий исходника

```
Compacts materials by removing any that have no associated triangles.
Also updates the material index map.
```

<a id="sym-1519520"></a>

## operator <<

Source/Runtime/RawMesh/Public/RawMesh.h, строка 105 · prototype

```
FArchive & operator <<(FArchive & Ar,FRawMesh & RawMesh)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519506)

Комментарий исходника

```
Add the raw mesh data to an archive
```

<a id="sym-1519521"></a>

## FRawMeshBulkData::FRawMeshBulkData

Source/Runtime/RawMesh/Public/RawMesh.h, строка 126 · prototype

```
FRawMeshBulkData::FRawMeshBulkData()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519505)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1519522"></a>

## FRawMeshBulkData::Serialize

Source/Runtime/RawMesh/Public/RawMesh.h, строка 129 · prototype

```
void FRawMeshBulkData::Serialize(class FArchive & Ar,class UObject * Owner)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519507)

Комментарий исходника

```
Serialization.
```

<a id="sym-1519523"></a>

## FRawMeshBulkData::SaveRawMesh

Source/Runtime/RawMesh/Public/RawMesh.h, строка 132 · prototype

```
void FRawMeshBulkData::SaveRawMesh(struct FRawMesh & InMesh)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519509)

Комментарий исходника

```
Store a new raw mesh in the bulk data.
```

<a id="sym-1519524"></a>

## FRawMeshBulkData::LoadRawMesh

Source/Runtime/RawMesh/Public/RawMesh.h, строка 135 · prototype

```
void FRawMeshBulkData::LoadRawMesh(struct FRawMesh & OutMesh)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519510)

Комментарий исходника

```
Load the raw mesh from bulk data.
```

<a id="sym-1519525"></a>

## FRawMeshBulkData::GetIdString

Source/Runtime/RawMesh/Public/RawMesh.h, строка 138 · prototype

```
FString FRawMeshBulkData::GetIdString() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519511)

Комментарий исходника

```
Retrieve a string uniquely identifying the contents of this bulk data.
```

<a id="sym-1519526"></a>

## FRawMeshBulkData::UseHashAsGuid

Source/Runtime/RawMesh/Public/RawMesh.h, строка 141 · prototype

```
void FRawMeshBulkData::UseHashAsGuid(class UObject * Owner)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519512)

Комментарий исходника

```
Uses a hash as the GUID, useful to prevent creating new GUIDs on load for legacy assets.
```

<a id="sym-1519527"></a>

## FRawMeshBulkData::UsesHashAsGuid

Source/Runtime/RawMesh/Public/RawMesh.h, строка 142 · function

```
bool FRawMeshBulkData::UsesHashAsGuid() const
```

AST · строки 142–142

```
142 Возвращает bGuidIsHash
```

<a id="sym-1519528"></a>

## FRawMeshBulkData::GetBulkData

Source/Runtime/RawMesh/Public/RawMesh.h, строка 144 · prototype

```
const FByteBulkData & FRawMeshBulkData::GetBulkData() const
```

[Разбор связанной реализации](symbols-1520.md#sym-1519513)

<a id="sym-1519529"></a>

## FRawMeshBulkData::IsEmpty

Source/Runtime/RawMesh/Public/RawMesh.h, строка 147 · function

```
bool FRawMeshBulkData::IsEmpty() const
```

AST · строки 147–147

```
147 Возвращает BulkData.GetBulkDataSize() == 0
```

<a id="sym-1519530"></a>

## FRawMeshBulkData::Empty

Source/Runtime/RawMesh/Public/RawMesh.h, строка 150 · prototype

```
void FRawMeshBulkData::Empty()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519514)

Комментарий исходника

```
Returns true if no bulk data is available for this mesh.
```

<a id="sym-1519531"></a>

## SuspendRenderThreadTimeout

Source/Runtime/RenderCore/Internal/RenderThreadTimeoutControl.h, строка 7 · prototype

```
void SuspendRenderThreadTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1519532"></a>

## ResumeRenderThreadTimeout

Source/Runtime/RenderCore/Internal/RenderThreadTimeoutControl.h, строка 8 · prototype

```
void ResumeRenderThreadTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1519533"></a>

## UE::RenderViewportFeedback::FReceiver::FReceiver

Source/Runtime/RenderCore/Internal/RenderViewportFeedback.h, строка 38 · prototype

```
UE::RenderViewportFeedback::FReceiver::FReceiver()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521210)

<a id="sym-1519534"></a>

## UE::RenderViewportFeedback::FReceiver::Data

Source/Runtime/RenderCore/Internal/RenderViewportFeedback.h, строка 42 · prototype

```
FRenderViewportFeedback UE::RenderViewportFeedback::FReceiver::Data() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521211)

Комментарий исходника

```
Call from game thread only
Returns a copy, as the internal raw data may be updated at any time.
```

<a id="sym-1519535"></a>

## UE::RenderViewportFeedback::FReceiver::MakeCollector

Source/Runtime/RenderCore/Internal/RenderViewportFeedback.h, строка 44 · prototype

```
TSharedPtr<FCollector> UE::RenderViewportFeedback::FReceiver::MakeCollector()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521212)

<a id="sym-1519536"></a>

## UE::RenderViewportFeedback::FCollector::FCollector

Source/Runtime/RenderCore/Internal/RenderViewportFeedback.h, строка 57 · prototype

```
UE::RenderViewportFeedback::FCollector::FCollector(FReceiver & InReceiver)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521213)

<a id="sym-1519537"></a>

## UE::RenderViewportFeedback::FCollector::Data

Source/Runtime/RenderCore/Internal/RenderViewportFeedback.h, строка 60 · function

```
FRenderViewportFeedback & UE::RenderViewportFeedback::FCollector::Data()
```

Границы Ctags · строки 60–63

```
62 Возвращает InternalData
```

<a id="sym-1519538"></a>

## UE::RenderViewportFeedback::FCollector::EndFrameRenderThread

Source/Runtime/RenderCore/Internal/RenderViewportFeedback.h, строка 66 · prototype

```
void UE::RenderViewportFeedback::FCollector::EndFrameRenderThread()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521214)

Комментарий исходника

```
Data collection finished, push the data to the receiver.
```

<a id="sym-1519539"></a>

## FSCWErrorCode::Report

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 37 · prototype

```
void FSCWErrorCode::Report(ECode Code,const FStringView & Info={})
```

[Разбор связанной реализации](symbols-1522.md#sym-1521635)

Комментарий исходника

```
Sets the global SCW error code if it hasn't been set before.
Call Reset first before setting a new value.
Returns true on success, otherwise the error code has already been set.
```

<a id="sym-1519540"></a>

## FSCWErrorCode::Reset

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 40 · prototype

```
void FSCWErrorCode::Reset()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521636)

Комментарий исходника

```
Resets the global SCW error code to NotSet.
```

<a id="sym-1519541"></a>

## FSCWErrorCode::Get

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 43 · prototype

```
ECode FSCWErrorCode::Get()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521637)

Комментарий исходника

```
Returns the global SCW error code.
```

<a id="sym-1519542"></a>

## FSCWErrorCode::GetInfo

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 46 · prototype

```
const FString & FSCWErrorCode::GetInfo()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521638)

Комментарий исходника

```
Returns the global SCW error code information string. Empty string if not set.
```

<a id="sym-1519543"></a>

## FSCWErrorCode::IsSet

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 49 · prototype

```
bool FSCWErrorCode::IsSet()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521639)

Комментарий исходника

```
Returns true if the SCW global error code has been set. Equivalent to 'Get() != NotSet'.
```

<a id="sym-1519544"></a>

## FShaderCompileWorkerUtil::LogQueuedCompileJobs

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 68 · prototype

```
void FShaderCompileWorkerUtil::LogQueuedCompileJobs(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,int32 NumProcessedJobs)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521536)

<a id="sym-1519545"></a>

## FShaderCompileWorkerUtil::DumpDebugCompileInput

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 69 · prototype

```
void FShaderCompileWorkerUtil::DumpDebugCompileInput(FShaderCommonCompileJob & Job,FShaderDebugDataContext & Ctx)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521559)

<a id="sym-1519546"></a>

## FShaderCompileWorkerUtil::WriteTasks

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 70 · prototype

```
bool FShaderCompileWorkerUtil::WriteTasks(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,FArchive & TransferFile,EWriteTasksFlags Flags=EWriteTasksFlags::None,TArray<FMemoryView> * OutCompressedSource=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521556)

<a id="sym-1519547"></a>

## FShaderCompileWorkerUtil::ReadTasks

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 71 · prototype

```
FSCWErrorCode::ECode FShaderCompileWorkerUtil::ReadTasks(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,FArchive & OutputFile,FShaderCompileWorkerDiagnostics * OutWorkerDiagnostics,EReadTasksFlags Flags=EReadTasksFlags::None)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521564)

<a id="sym-1519548"></a>

## FShaderCompileWorkerUtil::GetShaderFormats

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 73 · prototype

```
const TArray<const IShaderFormat * > & FShaderCompileWorkerUtil::GetShaderFormats()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521565)

<a id="sym-1519549"></a>

## FShaderCompileWorkerUtil::ProcessInputFromArchive

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 75 · prototype

```
void FShaderCompileWorkerUtil::ProcessInputFromArchive(FArchive * InputFilePtr,const FString & DumpDebugInfoPathOverride,TConstArrayView<FString> DebugSourceFiles,TFunctionRef<TArray<uint8> (int32)> LoadVirtualSourceFile,int32 & OutNumProcessedJobs,TArray<FShaderCompileJob> & OutSingleJobs,TArray<FShaderPipelineCompileJob> & OutPipelineJobs,TArray<FString> & OutPipelineNames)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521570)

<a id="sym-1519550"></a>

## FShaderCompileWorkerUtil::WriteToOutputArchive

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 85 · prototype

```
void FShaderCompileWorkerUtil::WriteToOutputArchive(FArchive & OutputFile,const FString & HostName,FShaderCompileWorkerDiagnostics & WorkerDiagnostics,int32 NumProcessedJobs,TArray<FShaderCompileJob> & SingleJobs,TArray<FShaderPipelineCompileJob> & PipelineJobs,TArray<FString> & PipelineNames)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521578)

<a id="sym-1519551"></a>

## FShaderCompileWorkerUtil::WriteOutputFileHeader

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 94 · prototype

```
int64 FShaderCompileWorkerUtil::WriteOutputFileHeader(FArchive & OutputFile,const FString & HostName,FShaderCompileWorkerDiagnostics & WorkerDiagnostics,int32 NumProcessedJobs,int32 CallstackLength,const TCHAR * Callstack,int32 ExceptionInfoLength,const TCHAR * ExceptionInfo)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521577)

<a id="sym-1519552"></a>

## FShaderCompileWorkerUtil::UpdateFileSize

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 104 · prototype

```
void FShaderCompileWorkerUtil::UpdateFileSize(FArchive & OutputFile,int64 FileSizePosition)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521576)

<a id="sym-1519553"></a>

## FShaderCompileWorkerUtil::HandleWorkerCrash

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 107 · prototype

```
bool FShaderCompileWorkerUtil::HandleWorkerCrash(const TArray<FShaderCommonCompileJobPtr> & QueuedJobs,FArchive & OutputFile,int32 OutputVersion,int64 FileSize,FSCWErrorCode::ECode ErrorCode,int32 NumProcessedJobs,int32 CallstackLength,int32 ExceptionInfoLength,int32 HostnameLength,bool bWillRetry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1519554"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 120 · prototype

```
ENUM_CLASS_FLAGS(FShaderCompileWorkerUtil::EWriteTasksFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1519555"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Internal/ShaderCompileWorkerUtil.h, строка 121 · prototype

```
ENUM_CLASS_FLAGS(FShaderCompileWorkerUtil::EReadTasksFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1519556"></a>

## FShaderCompilerDefinitions::FShaderCompilerDefinitions

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 26 · prototype

```
FShaderCompilerDefinitions::FShaderCompilerDefinitions(bool bIncludeInitialDefines=false)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521617)

<a id="sym-1519557"></a>

## FShaderCompilerDefinitions::FShaderCompilerDefinitions

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 27 · prototype

```
FShaderCompilerDefinitions::FShaderCompilerDefinitions(const FShaderCompilerDefinitions &)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521618)

<a id="sym-1519558"></a>

## FShaderCompilerDefinitions::SetDefine

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 31 · function

```
void FShaderCompilerDefinitions::SetDefine(FName Name,ValueType Value)
```

AST · строки 31–31

```
31 Вызывает InternalSetValue(FindOrAddMapIndex(Name), Value)
```

<a id="sym-1519559"></a>

## FShaderCompilerDefinitions::SetDefine

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 32 · function

```
void FShaderCompilerDefinitions::SetDefine(FName Name,const TCHAR * Value)
```

AST · строки 32–32

```
32 Вызывает InternalSetValue(FindOrAddMapIndex(Name), Value)
```

<a id="sym-1519560"></a>

## FShaderCompilerDefinitions::SetDefine

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 33 · function

```
void FShaderCompilerDefinitions::SetDefine(FName Name,const FString & Value)
```

AST · строки 33–33

```
33 Вызывает InternalSetValue(FindOrAddMapIndex(Name), *Value)
```

<a id="sym-1519561"></a>

## FShaderCompilerDefinitions::SetDefine

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 36 · function

```
void FShaderCompilerDefinitions::SetDefine(FShaderCompilerDefineNameCache & Name,ValueType Value)
```

AST · строки 36–36

```
36 Вызывает InternalSetValue(FindOrAddMapIndex(Name), Value)
```

<a id="sym-1519562"></a>

## FShaderCompilerDefinitions::SetDefine

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 37 · function

```
void FShaderCompilerDefinitions::SetDefine(FShaderCompilerDefineNameCache & Name,const TCHAR * Value)
```

AST · строки 37–37

```
37 Вызывает InternalSetValue(FindOrAddMapIndex(Name), Value)
```

<a id="sym-1519563"></a>

## FShaderCompilerDefinitions::SetDefine

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 38 · function

```
void FShaderCompilerDefinitions::SetDefine(FShaderCompilerDefineNameCache & Name,const FString & Value)
```

AST · строки 38–38

```
38 Вызывает InternalSetValue(FindOrAddMapIndex(Name), *Value)
```

<a id="sym-1519564"></a>

## FShaderCompilerDefinitions::GetIntegerValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 40 · function

```
int32 FShaderCompilerDefinitions::GetIntegerValue(FName Name) const
```

AST · строки 40–62

```
42 Объявляет — int32 Result = 0;
43 Объявляет — int32 KeyIndex = FindMapIndex(Name, GetTypeHash(Name));
44 Если (KeyIndex != INDEX_NONE)
47   Если (ValueTypes[KeyIndex] <= EShaderCompilerDefineVariant::Unsigned)
49     Записывает в Result значение Pairs[KeyIndex].ValueInteger
51   Иначе
51     Если (ValueTypes[KeyIndex] == EShaderCompilerDefineVariant::String)
53       Записывает в Result значение FCString::Atoi(*StringValues[Pairs[KeyIndex].ValueInteger])
55     Иначе
58       Записывает в Result значение (int32)Pairs[KeyIndex].ValueFloat
61 Возвращает Result
```

<a id="sym-1519565"></a>

## FShaderCompilerDefinitions::GetIntegerValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 64 · function

```
int32 FShaderCompilerDefinitions::GetIntegerValue(FShaderCompilerDefineNameCache & NameCache,int32 ResultIfNotFound) const
```

AST · строки 64–107

```
66 Объявляет — int32 Result = ResultIfNotFound;
67 Объявляет — int32 KeyIndex;
72 Если ((uint32)NameCache.MapIndex < InitialDefineCount)
74   Записывает в KeyIndex значение NameCache.MapIndex
76 Иначе
78   Записывает в KeyIndex значение FindMapIndex(NameCache.Name, GetTypeHash(NameCache.Name))
81 Если (KeyIndex != INDEX_NONE)
85   Если (InitialDefineCount && NameCache.MapIndex == INDEX_NONE)
87     Записывает в NameCache.MapIndex значение KeyIndex
90   Объявляет — EShaderCompilerDefineVariant ValueType = ValueTypes[KeyIndex];
91   Если (ValueType == EShaderCompilerDefineVariant::Integer || ValueType == EShaderCompilerDefineVariant::Unsigned)
94     Записывает в Result значение Pairs[KeyIndex].ValueInteger
96   Иначе
96     Если (ValueType == EShaderCompilerDefineVariant::String)
98       Записывает в Result значение FCString::Atoi(*StringValues[Pairs[KeyIndex].ValueInteger])
100     Иначе
100       Если (ValueType == EShaderCompilerDefineVariant::Float)
103         Записывает в Result значение (int32)Pairs[KeyIndex].ValueFloat
106 Возвращает Result
```

<a id="sym-1519566"></a>

## FShaderCompilerDefinitions::Contains

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 109 · function

```
bool FShaderCompilerDefinitions::Contains(FName Name) const
```

AST · строки 109–113

```
111 Объявляет — int32 KeyIndex = FindMapIndex(Name, GetTypeHash(Name));
112 Возвращает KeyIndex != INDEX_NONE && ValueTypes[KeyIndex] != EShaderCompilerDefineVariant::None
```

<a id="sym-1519567"></a>

## FShaderCompilerDefinitions::Num

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 115 · function

```
int32 FShaderCompilerDefinitions::Num() const
```

AST · строки 115–118

```
117 Возвращает ValueCount
```

<a id="sym-1519568"></a>

## FShaderCompilerDefinitions::Empty

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 120 · function

```
void FShaderCompilerDefinitions::Empty()
```

AST · строки 120–136

```
122 Если (ValueCount)
124   Вызывает KeyHashTable.Free()
125   Вызывает Pairs.Empty()
126   Вызывает ValueTypes.Empty()
127   Вызывает StringValues.Empty()
128   Записывает в ValueCount значение 0
131   Если (InitialDefineCount)
133     Записывает в *this значение *GInitialDefines
```

<a id="sym-1519569"></a>

## FShaderCompilerDefinitions::Merge

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 138 · function

```
void FShaderCompilerDefinitions::Merge(const FShaderCompilerDefinitions & Other)
```

AST · строки 138–159

```
140 Цикл — for (FConstIterator OtherIt(Other); OtherIt; ++OtherIt)
142   Объявляет — int32 OtherIndex = OtherIt.GetIndex();
143   Выбор ветви — switch (Other.ValueTypes[OtherIndex])
145     Ветка EShaderCompilerDefineVariant::Integer
146       Вызывает SetDefine(OtherIt.KeyFName(), Other.Pairs[OtherIndex].ValueInteger)
147       Выходит из ближайшего цикла или switch — break;
148     Ветка EShaderCompilerDefineVariant::Unsigned
149       Вызывает SetDefine(OtherIt.KeyFName(), Other.Pairs[OtherIndex].ValueUnsigned)
150       Выходит из ближайшего цикла или switch — break;
151     Ветка EShaderCompilerDefineVariant::Float
152       Вызывает SetDefine(OtherIt.KeyFName(), Other.Pairs[OtherIndex].ValueFloat)
153       Выходит из ближайшего цикла или switch — break;
154     Ветка EShaderCompilerDefineVariant::String
155       Вызывает SetDefine(OtherIt.KeyFName(), OtherIt.Value())
156       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1519570"></a>

## FShaderCompilerDefinitions::operator =

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 161 · function

```
FShaderCompilerDefinitions & FShaderCompilerDefinitions::operator =(const FShaderCompilerDefinitions & Other)
```

Границы Ctags · строки 161–170

```
163 Записывает в KeyHashTable значение Other.KeyHashTable
164 Записывает в Pairs значение Other.Pairs
165 Записывает в ValueTypes значение Other.ValueTypes
166 Записывает в StringValues значение Other.StringValues
167 Записывает в InitialDefineCount значение Other.InitialDefineCount
168 Записывает в ValueCount значение Other.ValueCount
169 Возвращает *this
```

<a id="sym-1519571"></a>

## operator <<

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 172 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompilerDefinitions & Defs)
```

Границы Ctags · строки 172–200

```
174 Если (Ar.IsSaving())
177   Операция — Ar << Defs.ValueCount
178   Цикл — for (FShaderCompilerDefinitions::FConstIterator DefineIt(Defs); DefineIt; ++DefineIt)
180     Объявляет — int32 Index = DefineIt.GetIndex();
181     Операция — Ar << Defs.Pairs[Index]
182     Операция — Ar << Defs.ValueTypes[Index]
184   Операция — Ar << Defs.StringValues
186 Иначе
186   Если (Ar.IsLoading())
188     Операция — Ar << Defs.ValueCount
189     Цикл — for (uint32 ValueIndex = 0; ValueIndex < Defs.ValueCount; ValueIndex++)
191       Объявляет — FShaderCompilerDefinitions::FPairType Pair;
192       Операция — Ar << Pair
193       Объявляет — int32 Index = Defs.FindOrAddMapIndex(Pair.Key);
194       Записывает в Defs.Pairs[Index] значение Pair
195       Операция — Ar << Defs.ValueTypes[Index]
197     Операция — Ar << Defs.StringValues
199 Возвращает Ar
```

<a id="sym-1519572"></a>

## FShaderCompilerDefinitions::FConstIterator::FConstIterator

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 205 · function

```
FShaderCompilerDefinitions::FConstIterator::FConstIterator(const FShaderCompilerDefinitions & InDefines)
```

Границы Ctags · строки 205–214

```
209 Записывает в KeyStringBuffer[0] значение 0
210 Записывает в ValueStringBuffer[0] значение 0
213 Операция — ++(*this)
```

<a id="sym-1519573"></a>

## FShaderCompilerDefinitions::FConstIterator::operator bool

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 217 · function

```
FShaderCompilerDefinitions::FConstIterator::operator bool() const
```

Границы Ctags · строки 217–220

```
219 Возвращает Index < Defines.Pairs.Num()
```

<a id="sym-1519574"></a>

## FShaderCompilerDefinitions::FConstIterator::operator !

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 222 · function

```
bool FShaderCompilerDefinitions::FConstIterator::operator !() const
```

AST · строки 222–225

```
224 Возвращает !(bool)*this
```

<a id="sym-1519575"></a>

## FShaderCompilerDefinitions::FConstIterator::operator ++

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 227 · function

```
FConstIterator & FShaderCompilerDefinitions::FConstIterator::operator ++()
```

Границы Ctags · строки 227–238

```
229 Операция — Index++
232 Объявляет — int32 PairNum = Defines.Pairs.Num();
233 Цикл с условием — while (Index < PairNum && Defines.ValueTypes[Index] == EShaderCompilerDefineVariant::None)
235   Операция — Index++
237 Возвращает *this
```

<a id="sym-1519576"></a>

## FShaderCompilerDefinitions::FConstIterator::Key

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 241 · function

```
const TCHAR * FShaderCompilerDefinitions::FConstIterator::Key()
```

AST · строки 241–245

```
243 Вызывает Defines.Pairs[Index].Key.ToString(KeyStringBuffer)
244 Возвращает KeyStringBuffer
```

<a id="sym-1519577"></a>

## FShaderCompilerDefinitions::FConstIterator::KeyFName

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 247 · function

```
const FName & FShaderCompilerDefinitions::FConstIterator::KeyFName() const
```

Границы Ctags · строки 247–250

```
249 Возвращает Defines.Pairs[Index].Key
```

<a id="sym-1519578"></a>

## FShaderCompilerDefinitions::FConstIterator::Value

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 253 · function

```
const TCHAR * FShaderCompilerDefinitions::FConstIterator::Value()
```

AST · строки 253–298

```
255 Объявляет — const TCHAR* Result;
257 Если (Defines.ValueTypes[Index] == EShaderCompilerDefineVariant::Integer)
259   Объявляет — int32 ValueInteger = Defines.Pairs[Index].ValueInteger;
260   Если (ValueInteger >= 0 && ValueInteger <= 9)
262     Записывает в ValueStringBuffer[0] значение (TCHAR)ValueInteger + '0'
263     Записывает в ValueStringBuffer[1] значение 0
265   Иначе
267     Вызывает FCString::Sprintf(ValueStringBuffer, TEXT("%d"), ValueInteger)
269   Записывает в Result значение ValueStringBuffer
271 Иначе
271   Если (Defines.ValueTypes[Index] == EShaderCompilerDefineVariant::Unsigned)
273     Объявляет — uint32 ValueUnsigned = Defines.Pairs[Index].ValueUnsigned;
274     Если (ValueUnsigned >= 0 && ValueUnsigned <= 9)
276       Записывает в ValueStringBuffer[0] значение (TCHAR)ValueUnsigned + '0'
277       Записывает в ValueStringBuffer[1] значение 0
279     Иначе
281       Вызывает FCString::Sprintf(ValueStringBuffer, TEXT("%u"), ValueUnsigned)
283     Записывает в Result значение ValueStringBuffer
285   Иначе
285     Если (Defines.ValueTypes[Index] == EShaderCompilerDefineVariant::Float)
288       Вызывает FCString::Sprintf(ValueStringBuffer, SHADER_COMPILER_FLOAT32_FORMAT_STRING, Defines.Pairs[Index].ValueFloat)
289       Записывает в Result значение ValueStringBuffer
291     Иначе
293       Вызывает check(Defines.ValueTypes[Index] == EShaderCompilerDefineVariant::String)
294       Записывает в Result значение *Defines.StringValues[Defines.Pairs[Index].ValueInteger]
297 Возвращает Result
```

<a id="sym-1519579"></a>

## FShaderCompilerDefinitions::FConstIterator::GetIndex

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 300 · function

```
int32 FShaderCompilerDefinitions::FConstIterator::GetIndex() const
```

AST · строки 300–303

```
302 Возвращает Index
```

<a id="sym-1519580"></a>

## FShaderCompilerDefinitions::FindMapIndex

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 314 · function

```
int32 FShaderCompilerDefinitions::FindMapIndex(FName Key,uint32 KeyHash) const
```

AST · строки 314–324

```
316 Цикл — for (uint32 KeyIndex = KeyHashTable.First(KeyHash); KeyHashTable.IsValid(KeyIndex); KeyIndex = KeyHashTable.Next(KeyIndex))
318   Если (Pairs[KeyIndex].Key == Key)
320     Возвращает KeyIndex
323 Возвращает INDEX_NONE
```

<a id="sym-1519581"></a>

## FShaderCompilerDefinitions::FindOrAddMapIndex

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 326 · function

```
int32 FShaderCompilerDefinitions::FindOrAddMapIndex(FName Name)
```

AST · строки 326–337

```
328 Объявляет — uint32 KeyHash = GetTypeHash(Name);
329 Объявляет — int32 KeyIndex = FindMapIndex(Name, KeyHash);
330 Если (KeyIndex == INDEX_NONE)
332   Записывает в KeyIndex значение Pairs.Add(FPairType({ Name, {0} }))
333   Вызывает ValueTypes.Add(EShaderCompilerDefineVariant::None)
334   Вызывает KeyHashTable.Add(KeyHash, KeyIndex)
336 Возвращает KeyIndex
```

<a id="sym-1519582"></a>

## FShaderCompilerDefinitions::FindOrAddMapIndex

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 339 · function

```
int32 FShaderCompilerDefinitions::FindOrAddMapIndex(FShaderCompilerDefineNameCache & NameCache)
```

AST · строки 339–364

```
344 Если ((uint32)NameCache.MapIndex < InitialDefineCount)
346   Возвращает NameCache.MapIndex
349 Объявляет — uint32 KeyHash = GetTypeHash(NameCache.Name);
350 Объявляет — int32 KeyIndex = FindMapIndex(NameCache.Name, KeyHash);
351 Если (KeyIndex == INDEX_NONE)
353   Записывает в KeyIndex значение Pairs.Add(FPairType({ NameCache.Name, {0} }))
354   Вызывает ValueTypes.Add(EShaderCompilerDefineVariant::None)
355   Вызывает KeyHashTable.Add(KeyHash, KeyIndex)
359 Если (InitialDefineCount && NameCache.MapIndex == INDEX_NONE)
361   Записывает в NameCache.MapIndex значение KeyIndex
363 Возвращает KeyIndex
```

<a id="sym-1519583"></a>

## FShaderCompilerDefinitions::InternalSetValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 366 · function

```
void FShaderCompilerDefinitions::InternalSetValue(int32 Index,const TCHAR * Value)
```

AST · строки 366–386

```
368 Если (Value[0] >= '0' && Value[0] <= '9' && Value[1] == 0)
372   Вызывает SetValueType(Index, EShaderCompilerDefineVariant::Integer)
373   Записывает в Pairs[Index].ValueInteger значение Value[0] - '0'
375 Иначе
375   Если (ValueTypes[Index] == EShaderCompilerDefineVariant::String)
378     Записывает в StringValues[Pairs[Index].ValueInteger] значение Value
380   Иначе
383     Вызывает SetValueType(Index, EShaderCompilerDefineVariant::String)
384     Записывает в Pairs[Index].ValueInteger значение StringValues.Add(Value)
```

<a id="sym-1519584"></a>

## FShaderCompilerDefinitions::InternalSetValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 388 · function

```
void FShaderCompilerDefinitions::InternalSetValue(int32 Index,bool Value)
```

AST · строки 388–392

```
390 Вызывает SetValueType(Index, EShaderCompilerDefineVariant::Integer)
391 Записывает в Pairs[Index].ValueInteger значение Value ? 1 : 0
```

<a id="sym-1519585"></a>

## FShaderCompilerDefinitions::InternalSetValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 394 · function

```
void FShaderCompilerDefinitions::InternalSetValue(int32 Index,int32 Value)
```

AST · строки 394–398

```
396 Вызывает SetValueType(Index, EShaderCompilerDefineVariant::Integer)
397 Записывает в Pairs[Index].ValueInteger значение Value
```

<a id="sym-1519586"></a>

## FShaderCompilerDefinitions::InternalSetValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 400 · function

```
void FShaderCompilerDefinitions::InternalSetValue(int32 Index,uint32 Value)
```

AST · строки 400–404

```
402 Вызывает SetValueType(Index, EShaderCompilerDefineVariant::Unsigned)
403 Записывает в Pairs[Index].ValueUnsigned значение Value
```

<a id="sym-1519587"></a>

## FShaderCompilerDefinitions::InternalSetValue

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 406 · function

```
void FShaderCompilerDefinitions::InternalSetValue(int32 Index,float Value)
```

AST · строки 406–410

```
408 Вызывает SetValueType(Index, EShaderCompilerDefineVariant::Float)
409 Записывает в Pairs[Index].ValueFloat значение Value
```

<a id="sym-1519588"></a>

## FShaderCompilerDefinitions::SetValueType

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 412 · function

```
void FShaderCompilerDefinitions::SetValueType(int32 Index,EShaderCompilerDefineVariant InValueType)
```

AST · строки 412–420

```
414 Объявляет — EShaderCompilerDefineVariant& ValueType = ValueTypes[Index];
415 Если (ValueType == EShaderCompilerDefineVariant::None)
417   Операция — ValueCount++
419 Записывает в ValueType значение InValueType
```

<a id="sym-1519589"></a>

## FShaderCompilerDefinitions::InitializeInitialDefines

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 423 · prototype

```
void FShaderCompilerDefinitions::InitializeInitialDefines(const FShaderCompilerDefinitions & InDefines)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521619)

Комментарий исходника

```
Called from FShaderInitialDefinesInitializer
```

<a id="sym-1519590"></a>

## FShaderCompilerDefinitions::operator <<

Source/Runtime/RenderCore/Internal/ShaderCompilerDefinitions.h, строка 435 · function

```
FArchive & FShaderCompilerDefinitions::operator <<(FArchive & Ar,FPairType & Pair)
```

Границы Ctags · строки 435–464

```
440 Объявляет — TCHAR KeyBuffer[FName::StringBufferSize];
441 Объявляет — ANSICHAR KeyBufferAnsi[FName::StringBufferSize];
442 Объявляет — uint32 StringLength;
444 Если (Ar.IsLoading())
446   Операция — Ar << StringLength
447   Вызывает checkf(StringLength < FName::StringBufferSize, TEXT("Trying to deserialize FName with length %d; buffer size is %d"), StringLength, FName::StringBufferSize)
448   Вызывает Ar.Serialize(KeyBufferAnsi, StringLength + 1)
449   Записывает в Pair.Key значение FName(KeyBufferAnsi)
451 Иначе
453   Записывает в StringLength значение Pair.Key.ToString(KeyBuffer)
454   Вызывает checkf(StringLength < FName::StringBufferSize, TEXT("FName %s length (%d) exceeds buffer size (%d)"), *Pair.Key.ToString(), StringLength, FName::StringBufferSize)
455   Цикл — for (uint32 CharIndex = 0; CharIndex < StringLength + 1; CharIndex++)
457     Записывает в KeyBufferAnsi[CharIndex] значение (ANSICHAR)KeyBuffer[CharIndex]
459   Операция — Ar << StringLength
460   Вызывает Ar.Serialize(KeyBufferAnsi, StringLength + 1)
462 Операция — Ar << Pair.ValueInteger
463 Возвращает Ar
```

<a id="sym-1519591"></a>

## FShaderDiagnosticInfo::FShaderDiagnosticInfo

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 17 · prototype

```
FShaderDiagnosticInfo::FShaderDiagnosticInfo(const TArray<FShaderCommonCompileJobPtr> & Jobs)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521855)

<a id="sym-1519592"></a>

## FShaderDiagnosticInfo::AddAndProcessErrorsForJob

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 20 · prototype

```
void FShaderDiagnosticInfo::AddAndProcessErrorsForJob(FShaderCommonCompileJob & Job)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521856)

<a id="sym-1519593"></a>

## FShaderDiagnosticInfo::AddAndProcessErrorsForFailedJobFiltered

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 21 · prototype

```
int32 FShaderDiagnosticInfo::AddAndProcessErrorsForFailedJobFiltered(FShaderCompileJob & Job,const TCHAR * FilterMessage)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521849)

<a id="sym-1519594"></a>

## FShaderDiagnosticInfo::AddWarningsForJob

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 22 · prototype

```
void FShaderDiagnosticInfo::AddWarningsForJob(const FShaderCommonCompileJob & Job)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521858)

<a id="sym-1519595"></a>

## GetSingleJobCompilationDump

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 27 · prototype

```
FString GetSingleJobCompilationDump(const FShaderCompileJob * SingleJob)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521850)

<a id="sym-1519596"></a>

## IsShaderDevelopmentModeEnabled

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 28 · prototype

```
bool IsShaderDevelopmentModeEnabled()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521851)

<a id="sym-1519597"></a>

## ShouldShowShaderWarnings

Source/Runtime/RenderCore/Internal/ShaderDiagnostics.h, строка 29 · prototype

```
bool ShouldShowShaderWarnings()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521852)

<a id="sym-1519598"></a>

## FShaderCodeStats::AddEntry

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 45 · function

```
void FShaderCodeStats::AddEntry(uint64 InShaderTypeHash,uint32 InShaderCodeSize)
```

AST · строки 45–50

```
47 Объявляет — FShaderCodeStats::FPerTypeStats& OutTypeCodeStats = ShaderTypeStats.FindOrAdd(InShaderTypeHash);
48 Операция — OutTypeCodeStats.NumShaders++
49 Обновляет OutTypeCodeStats.ShadersSize операцией += с InShaderCodeSize
```

<a id="sym-1519599"></a>

## FEditorShaderCodeArchive::FEditorShaderCodeArchive

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 87 · prototype

```
FEditorShaderCodeArchive::FEditorShaderCodeArchive(FName InFormatAndPlatformName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521863)

Комментарий исходника

```
@InFormatAndPlatformName specifies the combined shader and platform format name, e.g. "SF_VULKAN_ES31_ANDROID-VULKAN_ES3_1_ANDROID".
```

<a id="sym-1519600"></a>

## FEditorShaderCodeArchive::~FEditorShaderCodeArchive

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 88 · prototype

```
FEditorShaderCodeArchive::~FEditorShaderCodeArchive()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521864)

<a id="sym-1519601"></a>

## FEditorShaderCodeArchive::SupportsShaderArchives

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 91 · prototype

```
bool FEditorShaderCodeArchive::SupportsShaderArchives() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521865)

Комментарий исходника

```
Returns true if the IShaderFormat interface this code archive was created with supports native shader archives.
```

<a id="sym-1519602"></a>

## FEditorShaderCodeArchive::OpenLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 94 · prototype

```
void FEditorShaderCodeArchive::OpenLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521866)

Комментарий исходника

```
Resets the library name and flushes all serialized shaders and their shader code.
```

<a id="sym-1519603"></a>

## FEditorShaderCodeArchive::CloseLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 97 · prototype

```
void FEditorShaderCodeArchive::CloseLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521867)

Комментарий исходника

```
Clears the library name and validates the specified library name was opened previously.
```

<a id="sym-1519604"></a>

## FEditorShaderCodeArchive::HasShaderMap

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 100 · function

```
bool FEditorShaderCodeArchive::HasShaderMap(const FShaderHash & Hash) const
```

AST · строки 100–103

```
102 Возвращает SerializedShaders.FindShaderMap(Hash) != INDEX_NONE
```

<a id="sym-1519605"></a>

## FEditorShaderCodeArchive::IsEmpty

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 106 · function

```
bool FEditorShaderCodeArchive::IsEmpty() const
```

AST · строки 106–109

```
108 Возвращает SerializedShaders.GetNumShaders() == 0
```

<a id="sym-1519606"></a>

## FEditorShaderCodeArchive::AddShaderCode

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 112 · prototype

```
int32 FEditorShaderCodeArchive::AddShaderCode(const FShaderMapResourceCode * Code,const FShaderMapAssetPaths & AssociatedAssets,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521868)

Комментарий исходника

```
Adds and deduplicates shader code from the specified shader map resoure to the list of serialized shaders.
```

<a id="sym-1519607"></a>

## FEditorShaderCodeArchive::HasDataToCopy

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 116 · prototype

```
bool FEditorShaderCodeArchive::HasDataToCopy() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521871)

Комментарий исходника

```
Returns true if this archive has any data that can be copied in CopyToArchiveAndClear().
```

<a id="sym-1519608"></a>

## FEditorShaderCodeArchive::CopyToCompactBinary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 120 · prototype

```
void FEditorShaderCodeArchive::CopyToCompactBinary(FCbWriter & Writer,FSerializedShaderArchive & TransferArchive,TArray<uint8> & TransferCode)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521872)

Комментарий исходника

```
Writes the specified transfer archive and transfer code with the compact binary writer.
This is only a member function for consistency with FEditorShaderStableInfo.
```

<a id="sym-1519609"></a>

## FEditorShaderCodeArchive::AppendFromCompactBinary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 123 · prototype

```
bool FEditorShaderCodeArchive::AppendFromCompactBinary(FCbFieldView Field,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521873)

Комментарий исходника

```
Loads (LoadFromCompactBinary) and appends (AppendFromArchive) all serialized shaders from the specified compact binary field to this archive.
```

<a id="sym-1519610"></a>

## FEditorShaderCodeArchive::CopyToArchiveAndClear

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 128 · prototype

```
void FEditorShaderCodeArchive::CopyToArchiveAndClear(FSerializedShaderArchive & TargetArchive,TArray<uint8> & TargetFlatShaderCode,bool & bOutRanOutOfRoom,int64 MaxShaderSize,int64 MaxShaderCount,ECookShaderLibrarySource CookSource)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521874)

Комментарий исходника

```
Copies all serialized shaders to the target archive and its flat shader code array.
This also flushes the shared buffer of all serialized shaders in this archive to release potentially large amounts of memory.
If output parameter bOutRanOutOfRoom is true after this call, additional serialized shaders should be copied into the next target archive.
```

<a id="sym-1519611"></a>

## FEditorShaderCodeArchive::AppendFromArchive

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 132 · prototype

```
bool FEditorShaderCodeArchive::AppendFromArchive(const FSerializedShaderArchive & SourceArchive,TConstArrayView64<uint8> SourceFlatShaderCode,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521875)

Комментарий исходника

```
Appends all entries of the source archive to the list of serialized shaders in this archive, including copies of the shader code.
```

<a id="sym-1519612"></a>

## FEditorShaderCodeArchive::CreateChunk

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 136 · prototype

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateChunk(int32 ChunkId,const TSet<FName> & PackagesInChunk)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521883)

Комментарий исходника

```
Produces another archive that contains the code only for these assets and generates a chunked name
```

<a id="sym-1519613"></a>

## FEditorShaderCodeArchive::CreateNamedChunk

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 139 · prototype

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateNamedChunk(const FString & ChunkName,const TSet<FName> & PackagesInChunk,FShaderMapAssetAssociations::FShaderMapFilterFunction ShouldExcludeShaderMap=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521884)

Комментарий исходника

```
Produces another archive that contains the code only for these assets and uses a custom chunk name.
```

<a id="sym-1519614"></a>

## FEditorShaderCodeArchive::AddShaderCode

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 142 · prototype

```
int32 FEditorShaderCodeArchive::AddShaderCode(int32 OtherShaderMapIndex,const FEditorShaderCodeArchive & OtherArchive,ECookShaderLibrarySource CookSource)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521886)

Комментарий исходника

```
Adds entries for the specified shader map from another archive with all its individual shaders and their code to this archive.
```

<a id="sym-1519615"></a>

## FEditorShaderCodeArchive::AddShaderCodeLibraryFromDirectory

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 145 · function

```
void FEditorShaderCodeArchive::AddShaderCodeLibraryFromDirectory(const FString & BaseDir,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

Передаёт управление AddShaderCodeLibraryByName с аргументами BaseDir, LibraryName, CookSource, OutCodeStats. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает AddShaderCodeLibraryByName(BaseDir, LibraryName, CookSource, OutCodeStats)
```

<a id="sym-1519616"></a>

## FEditorShaderCodeArchive::FinishPopulate

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 151 · function

```
void FEditorShaderCodeArchive::FinishPopulate(const FString & OutputDir,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

Передаёт управление AddExistingShaderCodeLibrary с аргументами OutputDir, CookSource, OutCodeStats. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает AddExistingShaderCodeLibrary(OutputDir, CookSource, OutCodeStats)
```

<a id="sym-1519617"></a>

## FEditorShaderCodeArchive::SaveToDisk

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 160 · prototype

```
bool FEditorShaderCodeArchive::SaveToDisk(const FString & OutputDir,const FString & MetaOutputDir,ESaveToDiskTarget Target,ESaveToDiskSortOrder SortOrder,TArray<FString> * OutputFilenames=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521898)

Комментарий исходника

```
Saves this shader archive to disk:
Shader entries and all their code to *.ushaderbytecode file,
Asset-shader associations to *.assetinfo.json file,
and shader type information to *.stinfo file.
```

<a id="sym-1519618"></a>

## FEditorShaderCodeArchive::PackageNativeShaderLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 166 · prototype

```
bool FEditorShaderCodeArchive::PackageNativeShaderLibrary(const FString & ShaderCodeDir,TArray<FString> * OutputFilenames=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521901)

Комментарий исходника

```
Creates a native shader library for this archive, returns the output filenames,
and deletes the shader code and pipeline files as they are no longer needed.
```

<a id="sym-1519619"></a>

## FEditorShaderCodeArchive::DumpStatsAndDebugInfo

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 169 · prototype

```
void FEditorShaderCodeArchive::DumpStatsAndDebugInfo()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521904)

Комментарий исходника

```
Prints the shader library statistics to the log.
```

<a id="sym-1519620"></a>

## FEditorShaderCodeArchive::ForEachAssetReferencingShaderType

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 174 · prototype

```
void FEditorShaderCodeArchive::ForEachAssetReferencingShaderType(uint64 InShaderTypeHash,FShaderMapAssetAssociations::FAssetFilterFunctionRef AssetReferenceCallback) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521906)

Комментарий исходника

```
Invokes the specified callback for each asset that references the specified shader type hash.
This can be slow and should only be used for debugging code or fallback conditions for assertions.
The callback must return true to continue iterating.
```

<a id="sym-1519621"></a>

## FEditorShaderCodeArchive::InitializeReferenceTracking

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 179 · prototype

```
void FEditorShaderCodeArchive::InitializeReferenceTracking()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521894)

Комментарий исходника

```
Resets bReferencedByOplog and bReferencedByStaging to false for all shadermap-asset associations.
```

<a id="sym-1519622"></a>

## FEditorShaderCodeArchive::UpdateOplogPackages

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 182 · prototype

```
void FEditorShaderCodeArchive::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521895)

Комментарий исходника

```
Called by the cooker to report which assets are referenced in the current cook or in incrementalcook oplog.
```

<a id="sym-1519623"></a>

## FEditorShaderCodeArchive::Prune

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 185 · prototype

```
void FEditorShaderCodeArchive::Prune()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521896)

Комментарий исходника

```
Called by the cooker to ask the archive to prune no-longer referenced shaders.
```

<a id="sym-1519624"></a>

## FEditorShaderCodeArchive::CreatePatchLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 190 · prototype

```
bool FEditorShaderCodeArchive::CreatePatchLibrary(FName FormatName,FString const & LibraryName,TArray<FString> const & OldMetaDataDirs,FString const & NewMetaDataDir,FString const & OutDir,bool bNativeFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521903)

Комментарий исходника

```
Loads all existing shader code libraries from the new meta data directory and patches their entries into this archive.
```

<a id="sym-1519625"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByStaging

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 193 · prototype

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByStaging()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521877)

<a id="sym-1519626"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByOplog

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 194 · prototype

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromAssetsReferencedByOplog()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521879)

<a id="sym-1519627"></a>

## FEditorShaderCodeArchive::CreateArchiveFromAssetsOnlyReferencedByOplog

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 195 · prototype

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromAssetsOnlyReferencedByOplog()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521881)

<a id="sym-1519628"></a>

## FEditorShaderCodeArchive::CreateArchiveFromFilteredAssets

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 200 · prototype

```
TUniquePtr<FEditorShaderCodeArchive> FEditorShaderCodeArchive::CreateArchiveFromFilteredAssets(const FString & NewLibraryName,FShaderMapAssetAssociations::FAssetFilterFunctionRef ShouldKeepAsset,FShaderMapAssetAssociations::FShaderMapFilterFunction ShouldExcludeShaderMap=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521876)

Комментарий исходника

```
Primary function to create a new shader code archive with a filtered set of assets under the condition specified by a function callback.
```

<a id="sym-1519629"></a>

## FEditorShaderCodeArchive::MakePatchLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 205 · prototype

```
void FEditorShaderCodeArchive::MakePatchLibrary(TArray<FEditorShaderCodeArchive * > const & OldLibraries,FEditorShaderCodeArchive const & NewLibrary)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521902)

Комментарий исходника

```
Calls AddShaderCode() for all shader maps from the new library unless they were already added in one of the old libraries.
```

<a id="sym-1519630"></a>

## FEditorShaderCodeArchive::AddExistingShaderCodeLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 214 · prototype

```
void FEditorShaderCodeArchive::AddExistingShaderCodeLibrary(FString const & OutputDir,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521893)

<a id="sym-1519631"></a>

## FEditorShaderCodeArchive::LoadExistingShaderCodeLibrary

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 215 · prototype

```
bool FEditorShaderCodeArchive::LoadExistingShaderCodeLibrary(FString const & MetaDataDir,ECookShaderLibrarySource CookSource)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521892)

<a id="sym-1519632"></a>

## FEditorShaderCodeArchive::PrepareAddShaderCode

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 216 · prototype

```
int32 FEditorShaderCodeArchive::PrepareAddShaderCode(int32 OtherShaderMapIndex,const FSerializedShaderArchive & OtherShaders,TArray<FShaderCodeReadInfo> & ReadInfo,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521887)

<a id="sym-1519633"></a>

## FEditorShaderCodeArchive::AddShaderCodeLibraryByName

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 227 · prototype

```
EShaderCodeReadStatus FEditorShaderCodeArchive::AddShaderCodeLibraryByName(const FString & BaseDir,const FString & InLibraryName,ECookShaderLibrarySource CookSource,FShaderCodeStats * OutCodeStats=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521891)

<a id="sym-1519634"></a>

## FEditorShaderCodeArchive::ReadShaderCode

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 229 · prototype

```
EShaderCodeReadStatus FEditorShaderCodeArchive::ReadShaderCode(FArchive & Ar,TArray<FShaderCodeReadInfo> & ReadInfo)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521889)

<a id="sym-1519635"></a>

## FEditorShaderCodeArchive::ReadShaderCodeBlock

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 230 · prototype

```
EShaderCodeReadStatus FEditorShaderCodeArchive::ReadShaderCodeBlock(FArchive & Ar,int64 StartOffset,const TArrayView<FShaderCodeReadInfo> & BlockReadInfo)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521888)

<a id="sym-1519636"></a>

## FEditorShaderCodeArchive::MarkShaderMapDirty

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 232 · prototype

```
void FEditorShaderCodeArchive::MarkShaderMapDirty(int32 ShaderMapIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521869)

<a id="sym-1519637"></a>

## FEditorShaderCodeArchive::MarkAllShaderMapsDirty

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 233 · prototype

```
void FEditorShaderCodeArchive::MarkAllShaderMapsDirty()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521870)

<a id="sym-1519638"></a>

## FEditorShaderCodeArchive::AssignFrom

Source/Runtime/RenderCore/Internal/ShaderLibrary/EditorShaderCodeArchive.h, строка 237 · prototype

```
void FEditorShaderCodeArchive::AssignFrom(FEditorShaderCodeArchive & InArchive)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521897)

Комментарий исходника

```
Wrapper to move all data from InArchive into this archive.
Constant members such as Format and such must be equal since they must never change.
```

<a id="sym-1519639"></a>

## ShaderCodeArchive::GetShaderCodeArchiveChunkId

Source/Runtime/RenderCore/Internal/ShaderLibrary/ShaderCodeArchiveInternal.h, строка 41 · function

```
FIoChunkId ShaderCodeArchive::GetShaderCodeArchiveChunkId(const FString & LibraryName,FName FormatName)
```

AST · строки 41–47

```
43 Объявляет — FString Name = FString::Printf(TEXT("%s-%s"), *LibraryName, *FormatName.ToString());
44 Вызывает Name.ToLowerInline()
45 Объявляет — uint64 Hash = FShaderHash::HashBuffer(reinterpret_cast<const char*>(*Name), Name.Len() * sizeof(TCHAR)).Hash;
46 Возвращает CreateIoChunkId(Hash, 0, EIoChunkType::ShaderCodeLibrary)
```

<a id="sym-1519640"></a>

## ShaderCodeArchive::GetShaderCodeChunkId

Source/Runtime/RenderCore/Internal/ShaderLibrary/ShaderCodeArchiveInternal.h, строка 50 · function

```
FIoChunkId ShaderCodeArchive::GetShaderCodeChunkId(const uint8 (& HashBytes)[HashSize])
```

AST · строки 50–59

```
52 Операция — static_assert(HashSize >= 11);
53 Объявляет — uint8 Data[12];
54 Вызывает FMemory::Memcpy(Data, HashBytes, 11)
55 Записывает в *reinterpret_cast<uint8*>(&Data[11]) значение static_cast<uint8>(EIoChunkType::ShaderCode)
56 Объявляет — FIoChunkId ChunkId;
57 Вызывает ChunkId.Set(Data, 12)
58 Возвращает ChunkId
```

<a id="sym-1519641"></a>

## ShaderCodeArchive::GetLibraryScopedShaderGroupChunkId

Source/Runtime/RenderCore/Internal/ShaderLibrary/ShaderCodeArchiveInternal.h, строка 61 · function

```
FIoChunkId ShaderCodeArchive::GetLibraryScopedShaderGroupChunkId(const FIoChunkId & ContentChunkId,const FIoChunkId & LibraryChunkId)
```

AST · строки 61–68

```
63 Объявляет — uint8 Input[24];
64 Вызывает FMemory::Memcpy(Input, ContentChunkId.GetData(), 12)
65 Вызывает FMemory::Memcpy(Input + 12, LibraryChunkId.GetData(), 12)
66 Объявляет — const uint64 Hash = FShaderHash::HashBuffer(Input, sizeof(Input)).Hash;
67 Возвращает CreateIoChunkId(Hash, 0, EIoChunkType::ShaderCode)
```

<a id="sym-1519642"></a>

## FShaderCodeLibraryInternal::MoveShaderMapResourceOwnership

Source/Runtime/RenderCore/Internal/ShaderLibrary/ShaderCodeLibraryInternal.h, строка 17 · prototype

```
bool FShaderCodeLibraryInternal::MoveShaderMapResourceOwnership(class FShaderMapResource_SharedCode * Resource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522201)

Комментарий исходника

```
Tries to find a new shader library instance for the specified resource.
This must only be called when a shader library instance is being closed, when all the mutexes are already locked.
See destructor of FShaderLibraryInstance.
```

<a id="sym-1519643"></a>

## FShaderSerializeContext::FShaderSerializeContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 28 · prototype

```
FShaderSerializeContext::FShaderSerializeContext()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519644"></a>

## FShaderSerializeContext::FShaderSerializeContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 31 · function

```
FShaderSerializeContext::FShaderSerializeContext(FArchive & InArchive)
```

AST · строки 31–31

```
31 Инициализирует — : Ar(&InArchive)
31 Пустое тело функции.
```

<a id="sym-1519645"></a>

## FShaderSerializeContext::~FShaderSerializeContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 33 · prototype

```
FShaderSerializeContext::~FShaderSerializeContext()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519646"></a>

## FShaderSerializeContext::EnableCustomCodeSerialize

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 36 · function

```
bool FShaderSerializeContext::EnableCustomCodeSerialize()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1519647"></a>

## FShaderSerializeContext::SerializeCode

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 39 · function

```
void FShaderSerializeContext::SerializeCode(FShaderCodeResource & Resource,int32 Index)
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1519648"></a>

## FShaderSerializeContext::ReserveCode

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 42 · function

```
void FShaderSerializeContext::ReserveCode(int32 Count)
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1519649"></a>

## FShaderSerializeContext::GetMainArchive

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 54 · function

```
FArchive & FShaderSerializeContext::GetMainArchive()
```

Границы Ctags · строки 54–58

```
56 Вызывает check(Ar)
57 Возвращает *Ar
```

<a id="sym-1519650"></a>

## FShaderCacheSerializeContext::FShaderCacheSerializeContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 67 · function

```
FShaderCacheSerializeContext::FShaderCacheSerializeContext()
```

AST · строки 67–73

```
67 Инициализирует — : FShaderSerializeContext()
69 Записывает в ShaderCode значение OwnedShaderCode
70 Записывает в ShaderSymbols значение OwnedShaderSymbols
72 Вызывает checkf(ShaderCode.Num() == ShaderSymbols.Num(), TEXT("It is required to serialize a (possibly empty, but non-null) symbols buffer for every code buffer."))
```

<a id="sym-1519651"></a>

## FShaderCacheSerializeContext::~FShaderCacheSerializeContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 75 · prototype

```
FShaderCacheSerializeContext::~FShaderCacheSerializeContext()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519652"></a>

## FShaderCacheSerializeContext::EnableCustomCodeSerialize

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 101 · function

```
bool FShaderCacheSerializeContext::EnableCustomCodeSerialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-1519653"></a>

## FShaderCacheSerializeContext::GetSerializedSize

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 106 · function

```
int64 FShaderCacheSerializeContext::GetSerializedSize() const
```

AST · строки 106–119

```
108 Объявляет — int64 Size = 0u;
109 Если (ShaderObjectData)
111   Обновляет Size операцией += с ShaderObjectData.GetSize()
113   Перебор — for (FCompositeBuffer& CodeBuf : ShaderCode)
115     Обновляет Size операцией += с CodeBuf.GetSize()
118 Возвращает Size
```

<a id="sym-1519654"></a>

## FShaderCacheSerializeContext::MoveCode

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 122 · function

```
void FShaderCacheSerializeContext::MoveCode(TArray<FCompositeBuffer> & TargetCode,TArray<FCompressedBuffer> & TargetSymbols)
```

AST · строки 122–130

```
124 Записывает в TargetCode значение MoveTemp(OwnedShaderCode)
125 Записывает в ShaderCode значение TargetCode
126 Записывает в TargetSymbols значение MoveTemp(OwnedShaderSymbols)
127 Записывает в ShaderSymbols значение TargetSymbols
129 Вызывает checkf(ShaderCode.Num() == ShaderSymbols.Num(), TEXT("It is required to serialize a (possibly empty, but non-null) symbols buffer for every code buffer."))
```

<a id="sym-1519655"></a>

## FShaderCacheSerializeContext::HasData

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 133 · function

```
bool FShaderCacheSerializeContext::HasData() const
```

AST · строки 133–133

```
133 Возвращает ShaderObjectData && !ShaderCode.IsEmpty()
```

<a id="sym-1519656"></a>

## FShaderCacheSaveContext::FShaderCacheSaveContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 140 · prototype

```
FShaderCacheSaveContext::FShaderCacheSaveContext()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522695)

Комментарий исходника

```
Default constructor; sets up base class FArchive pointing to the owned memory writer.
```

<a id="sym-1519657"></a>

## FShaderCacheSaveContext::~FShaderCacheSaveContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 142 · prototype

```
FShaderCacheSaveContext::~FShaderCacheSaveContext()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519658"></a>

## FShaderCacheSaveContext::Finalize

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 147 · prototype

```
void FShaderCacheSaveContext::Finalize()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522699)

Комментарий исходника

```
Converts the raw serialized object data into the ShaderObjectData FSharedBuffer.
Note that this is called by BuildCacheRecord as well, calls subsequent to the first will have no effect.
```

<a id="sym-1519659"></a>

## FShaderCacheSaveContext::SerializeCode

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 150 · prototype

```
void FShaderCacheSaveContext::SerializeCode(FShaderCodeResource & Resource,int32 Index)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522696)

Комментарий исходника

```
Overridden code serialize implementation.
```

<a id="sym-1519660"></a>

## FShaderCacheSaveContext::ReserveCode

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 153 · prototype

```
void FShaderCacheSaveContext::ReserveCode(int32 Count)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522697)

Комментарий исходника

```
Overridden code reserve implementation.
```

<a id="sym-1519661"></a>

## FShaderCacheSaveContext::BuildCacheRecord

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 159 · prototype

```
UE::DerivedData::FCacheRecord FShaderCacheSaveContext::BuildCacheRecord(const UE::DerivedData::FCacheKey & Key)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522700)

Комментарий исходника

```
Helper function to generate a DDC record from the data serialized using this context. Serialization must
be executed prior to calling this function.
```

<a id="sym-1519662"></a>

## FShaderCacheSaveContext::Reset

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 163 · prototype

```
void FShaderCacheSaveContext::Reset()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522698)

Комментарий исходника

```
Call to reset internal state, this allows re-using internal allocations to store other objects (as an optimization).
```

<a id="sym-1519663"></a>

## FShaderCacheLoadContext::FShaderCacheLoadContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 176 · prototype

```
FShaderCacheLoadContext::FShaderCacheLoadContext()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519664"></a>

## FShaderCacheLoadContext::FShaderCacheLoadContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 179 · prototype

```
FShaderCacheLoadContext::FShaderCacheLoadContext(FSharedBuffer ShaderObjectData,TArrayView<FCompositeBuffer> CodeBuffers,TArrayView<FCompressedBuffer> SymbolBuffers)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522701)

Комментарий исходника

```
Constructor which references buffers (and an array of code buffers) owned elsewhere, does not allocate the OwnedShaderCode array
```

<a id="sym-1519665"></a>

## FShaderCacheLoadContext::~FShaderCacheLoadContext

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 181 · prototype

```
FShaderCacheLoadContext::~FShaderCacheLoadContext()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519666"></a>

## FShaderCacheLoadContext::Reset

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 184 · prototype

```
void FShaderCacheLoadContext::Reset(FSharedBuffer ShaderObjectData,TArrayView<FCompositeBuffer> CodeBuffers,TArrayView<FCompressedBuffer> SymbolBuffers)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522702)

Комментарий исходника

```
Resets internal state to point to the given buffers and recreates the owned memoryreader
```

<a id="sym-1519667"></a>

## FShaderCacheLoadContext::Reuse

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 187 · prototype

```
void FShaderCacheLoadContext::Reuse()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522704)

Комментарий исходника

```
Call to reset reader to start position so the same load context can be used to populate multiple objects.
```

<a id="sym-1519668"></a>

## FShaderCacheLoadContext::SerializeCode

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 190 · prototype

```
void FShaderCacheLoadContext::SerializeCode(FShaderCodeResource & Resource,int32 Index)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522703)

Комментарий исходника

```
Overridden code serialize implementation.
```

<a id="sym-1519669"></a>

## FShaderCacheLoadContext::ReadFromRecord

Source/Runtime/RenderCore/Internal/ShaderSerialization.h, строка 194 · prototype

```
void FShaderCacheLoadContext::ReadFromRecord(const UE::DerivedData::FCacheRecord & CacheRecord,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522705)

Комментарий исходника

```
Helper function to populate the internal state (FSharedBuffers defined on FShaderCacheSerializeContext) from a DDC record.
```

<a id="sym-1519670"></a>

## IMeshDeformerProvider::Get

Source/Runtime/RenderCore/Private/Animation/MeshDeformerProvider.cpp, строка 8 · function

```
IMeshDeformerProvider * IMeshDeformerProvider::Get()
```

AST · строки 8–15

```
10 Если (IsAvailable())
12   Возвращает &IModularFeatures::Get().GetModularFeature<IMeshDeformerProvider>(ModularFeatureName)
14 Возвращает nullptr
```

<a id="sym-1519671"></a>

## IMeshDeformerProvider::IsAvailable

Source/Runtime/RenderCore/Private/Animation/MeshDeformerProvider.cpp, строка 17 · function

```
bool IMeshDeformerProvider::IsAvailable()
```

AST · строки 17–20

```
19 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(ModularFeatureName)
```

<a id="sym-1519672"></a>

## GetRaytracingMaterialPayloadSizeFullySimplified

Source/Runtime/RenderCore/Private/BuiltInRayTracingShaders.cpp, строка 12 · function

```
uint32 GetRaytracingMaterialPayloadSizeFullySimplified()
```

AST · строки 12–27

```
14 Если (Substrate::IsSubstrateEnabled())
17   Объявляет — uint32 PayloadSizeBytes = 7 * sizeof(uint32);
20   Объявляет — const bool bFullySimplifiedMaterial = true;
21   Обновляет PayloadSizeBytes операцией += с Substrate::GetRayTracingMaterialPayloadSizeInBytes(bFullySimplifiedMaterial)
23   Возвращает PayloadSizeBytes
26 Возвращает 64u
```

<a id="sym-1519673"></a>

## IMPLEMENT_RT_PAYLOAD_TYPE_FUNCTION

Source/Runtime/RenderCore/Private/BuiltInRayTracingShaders.cpp, строка 30 · prototype

```
IMPLEMENT_RT_PAYLOAD_TYPE_FUNCTION(ERayTracingPayloadType::RayTracingMaterial,GetRaytracingMaterialPayloadSizeFullySimplified)
```

[Одноимённые определения макроса](macros.md#macro-664)

<a id="sym-1519674"></a>

## FDefaultPayloadMS::GetRayTracingPayloadType

Source/Runtime/RenderCore/Private/BuiltInRayTracingShaders.cpp, строка 37 · function

```
ERayTracingPayloadType FDefaultPayloadMS::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 37–40

```
39 Возвращает ERayTracingPayloadType::Default
```

<a id="sym-1519675"></a>

## FPackedMaterialClosestHitPayloadMS::GetRayTracingPayloadType

Source/Runtime/RenderCore/Private/BuiltInRayTracingShaders.cpp, строка 42 · function

```
ERayTracingPayloadType FPackedMaterialClosestHitPayloadMS::GetRayTracingPayloadType(const int32 PermutationId)
```

AST · строки 42–45

```
44 Возвращает ERayTracingPayloadType::RayTracingMaterial
```

<a id="sym-1519676"></a>

## FRayTracingDispatchDescCS::Dispatch

Source/Runtime/RenderCore/Private/BuiltInRayTracingShaders.cpp, строка 48 · function

```
void FRayTracingDispatchDescCS::Dispatch(FRHICommandList & RHICmdList,const void * DispatchDescInput,uint32 DispatchDescSize,uint32 DispatchDescDimensionsOffset,FRHIShaderResourceView * DispatchDimensionsSRV,uint32 DimensionsBufferOffset,FRHIUnorderedAccessView * DispatchDescOutputUAV)
```

AST · строки 48–92

```
53 Объявляет — const uint32 DispatchDescSizeDwords = DispatchDescSize / 4;
54 Объявляет — const uint32 DispatchDescDimensionsOffsetDwords = DispatchDescDimensionsOffset / 4;
56 Вызывает checkf(DimensionsBufferOffset % 4 == 0, TEXT("Dispatch dimensions buffer offset must be DWORD-aligned"))
57 Объявляет — const uint32 DimensionsBufferOffsetDwords = DimensionsBufferOffset / 4;
59 Вызывает check(DispatchDescSizeDwords <= DispatchDescMaxSizeDwords)
61 Объявляет — TShaderMapRef<FRayTracingDispatchDescCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
62 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
63 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
65 Операция — static_assert(DispatchDescMaxSizeDwords % 4 == 0, "DispatchDescMaxSizeDwords must be a multiple of 4");
66 Объявляет — static constexpr uint32 DispatchDescMaxSizeUint4s = DispatchDescMaxSizeDwords / 4;
68 Объявляет — FUintVector4 DispatchDescData[DispatchDescMaxSizeUint4s] = {};
69 Вызывает FMemory::Memcpy(DispatchDescData, DispatchDescInput, DispatchDescSize)
71 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
73 Вызывает SetShaderValueArray(BatchedParameters, ComputeShader->DispatchDescInputParam, DispatchDescData, DispatchDescMaxSizeUint4s)
74 Вызывает SetShaderValue(BatchedParameters, ComputeShader->DispatchDescSizeDwordsParam, DispatchDescSizeDwords)
75 Вызывает SetShaderValue(BatchedParameters, ComputeShader->DispatchDescDimensionsOffsetDwordsParam, DispatchDescDimensionsOffsetDwords)
76 Вызывает SetShaderValue(BatchedParameters, ComputeShader->DimensionsBufferOffsetDwordsParam, DimensionsBufferOffsetDwords)
78 Вызывает SetSRVParameter(BatchedParameters, ComputeShader->DispatchDimensionsParam, DispatchDimensionsSRV)
79 Вызывает SetUAVParameter(BatchedParameters, ComputeShader->DispatchDescOutputParam, DispatchDescOutputUAV)
80 Вызывает RHICmdList.SetBatchedShaderParameters(ComputeShader.GetComputeShader(), BatchedParameters)
82 Вызывает RHICmdList.DispatchComputeShader(1, 1, 1)
84 Если (RHICmdList.NeedsShaderUnbinds())
86   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
88   Вызывает UnsetSRVParameter(BatchedUnbinds, ComputeShader->DispatchDimensionsParam)
89   Вызывает UnsetUAVParameter(BatchedUnbinds, ComputeShader->DispatchDescOutputParam)
90   Вызывает RHICmdList.SetBatchedShaderUnbinds(ComputeShader.GetComputeShader(), BatchedUnbinds)
```

<a id="sym-1519677"></a>

## FClearVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 21 · function

```
void FClearVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 21–25

```
24 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FClearVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GClearVertexBufferVertices))
```

<a id="sym-1519678"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 29 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogClearQuad,Log,Log)
```

Границы Ctags · строки 29–102

```
36 Если (UNLIKELY(!FApp::CanEverRender()))
38   Завершает вызов без значения
41 Вызывает check(ColorWriteMask == CW_NONE || NumClearColors > 0)
44 Объявляет — FRHIBlendState* BlendStateRHI = TStaticBlendStateWriteMask<ColorWriteMask, ColorWriteMask, ColorWriteMask, ColorWriteMask, ColorWriteMask, ColorWriteMask, ColorWriteMask, ColorWriteMask>::GetRHI();
46 Объявляет — FRHIDepthStencilState* DepthStencilStateRHI = (bClearDepth && bClearStencil) ? TStaticDepthStencilState< true, CF_Always, true,CF_Always,SO_Replace,SO_Replace,SO_Replace, false,CF_Always,SO_Replace,SO_Replace,SO_Replace, 0xff,0xff >::GetRHI() : bClearDepth ? TStaticDepthStencilState<true, CF_Always>::GetRHI() : bClearStencil ? TStaticDepthStencilState< false, CF_Always, true,CF_Always,SO_Replace,SO_Replace,SO_Replace, false,CF_Always,SO_Replace,SO_Replace,SO_Replace, 0xff,0xff >::GetRHI() : TStaticDepthStencilState<false, CF_Always>::GetRHI();
65 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
66 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
68 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
69 Записывает в GraphicsPSOInit.BlendState значение BlendStateRHI
70 Записывает в GraphicsPSOInit.DepthStencilState значение DepthStencilStateRHI
72 Объявляет — auto* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
75 Объявляет — TShaderMapRef<TOneColorVS<true> > VertexShader(ShaderMap);
79 Объявляет — TOneColorPixelShaderMRT::FPermutationDomain PermutationVector;
80 Вызывает PermutationVector.Set<TOneColorPixelShaderMRT::TOneColorPixelShaderNumOutputs>(NumClearColors ? NumClearColors : 1)
81 Вызывает PermutationVector.Set<TOneColorPixelShaderMRT::TOneColorPixelShader128bitRT>(PlatformRequires128bitRT((EPixelFormat)GraphicsPSOInit.RenderTargetFormats[0]))
82 Вызывает PermutationVector.Set<TOneColorPixelShaderMRT::TOneColorPixelNumUintOutputs>(NumUintOutput)
83 Объявляет — TShaderMapRef<TOneColorPixelShaderMRT > PixelShader(ShaderMap, PermutationVector);
85 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
86 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
87 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
88 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
90 Если (PSOModifier)
92   Вызывает PSOModifier(GraphicsPSOInit)
95 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, Stencil)
97 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, Depth)
99 Объявляет — TOneColorPixelShaderMRT::FParameters PixelParameters;
100 Вызывает PixelShader->FillParameters(PixelParameters, ClearColorArray, NumClearColors)
101 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PixelParameters)
```

<a id="sym-1519679"></a>

## DrawClearQuadAlpha

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 104 · function

```
void DrawClearQuadAlpha(FRHICommandList & RHICmdList,float Alpha)
```

AST · строки 104–111

```
106 Объявляет — FLinearColor Color(0, 0, 0, Alpha);
107 Вызывает ClearQuadSetup<CW_ALPHA>(RHICmdList, 1, &Color, false, 0, false, 0)
109 Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
110 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-1519680"></a>

## DrawClearQuadMRT

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 113 · function

```
void DrawClearQuadMRT(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

AST · строки 113–126

```
115 Если (bClearColor)
117   Вызывает ClearQuadSetup<CW_RGBA>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil)
119 Иначе
121   Вызывает ClearQuadSetup<CW_NONE>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil)
124 Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
125 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-1519681"></a>

## DrawClearQuadMRTWithUints

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 128 · function

```
void DrawClearQuadMRTWithUints(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,uint8 NumUintOutput)
```

AST · строки 128–142

```
130 Вызывает check(NumUintOutput <= NumClearColors)
131 Если (bClearColor)
133   Вызывает ClearQuadSetup<CW_RGBA>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil, nullptr , NumUintOutput)
135 Иначе
137   Вызывает ClearQuadSetup<CW_NONE>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil, nullptr, NumUintOutput)
140 Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
141 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-1519682"></a>

## DrawClearQuadMRT

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 144 · function

```
void DrawClearQuadMRT(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,FClearQuadCallbacks ClearQuadCallbacks)
```

AST · строки 144–168

```
146 Если (bClearColor)
148   Вызывает ClearQuadSetup<CW_RGBA>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil, ClearQuadCallbacks.PSOModifier)
150 Иначе
152   Вызывает ClearQuadSetup<CW_NONE>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil, ClearQuadCallbacks.PSOModifier)
155 Если (ClearQuadCallbacks.PreClear)
157   Вызывает ClearQuadCallbacks.PreClear(RHICmdList)
161 Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
162 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
164 Если (ClearQuadCallbacks.PostClear)
166   Вызывает ClearQuadCallbacks.PostClear(RHICmdList)
```

<a id="sym-1519683"></a>

## DrawClearQuadMRT

Source/Runtime/RenderCore/Private/ClearQuad.cpp, строка 170 · function

```
void DrawClearQuadMRT(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,FIntPoint ViewSize,FIntRect ExcludeRect)
```

AST · строки 170–231

```
172 Если (ExcludeRect.Min == FIntPoint::ZeroValue && ExcludeRect.Max == ViewSize)
175   Завершает вызов без значения
178 Если (bClearColor)
180   Вызывает ClearQuadSetup<CW_RGBA>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil)
182 Иначе
184   Вызывает ClearQuadSetup<CW_NONE>(RHICmdList, NumClearColors, ClearColorArray, bClearDepth, Depth, bClearStencil, Stencil)
188 Если (ExcludeRect.Width() > 0 && ExcludeRect.Height() > 0)
191   Объявляет — FVector4f OuterVertices[4];
192   Вызывает OuterVertices[0].Set(-1.0f, 1.0f, Depth, 1.0f)
193   Вызывает OuterVertices[1].Set(1.0f, 1.0f, Depth, 1.0f)
194   Вызывает OuterVertices[2].Set(1.0f, -1.0f, Depth, 1.0f)
195   Вызывает OuterVertices[3].Set(-1.0f, -1.0f, Depth, 1.0f)
197   Объявляет — float InvViewWidth = 1.0f / ViewSize.X;
198   Объявляет — float InvViewHeight = 1.0f / ViewSize.Y;
199   Объявляет — FVector4f FractionRect = FVector4f(ExcludeRect.Min.X * InvViewWidth, ExcludeRect.Min.Y * InvViewHeight, (ExcludeRect.Max.X - 1) * InvViewWidth, (ExcludeRect.Max.Y - 1) * InvViewHeight);
201   Объявляет — FVector4f InnerVertices[4];
202   Вызывает InnerVertices[0].Set(FMath::Lerp(-1.0f, 1.0f, FractionRect.X), FMath::Lerp(1.0f, -1.0f, FractionRect.Y), Depth, 1.0f)
203   Вызывает InnerVertices[1].Set(FMath::Lerp(-1.0f, 1.0f, FractionRect.Z), FMath::Lerp(1.0f, -1.0f, FractionRect.Y), Depth, 1.0f)
204   Вызывает InnerVertices[2].Set(FMath::Lerp(-1.0f, 1.0f, FractionRect.Z), FMath::Lerp(1.0f, -1.0f, FractionRect.W), Depth, 1.0f)
205   Вызывает InnerVertices[3].Set(FMath::Lerp(-1.0f, 1.0f, FractionRect.X), FMath::Lerp(1.0f, -1.0f, FractionRect.W), Depth, 1.0f)
207   Объявляет — const FVector4f Vertices[] = { OuterVertices[0], InnerVertices[0], OuterVertices[1], InnerVertices[1], OuterVertices[2], InnerVertices[2], OuterVertices[3], InnerVertices[3], OuterVertices[0], InnerVertices[0], };
220   Объявляет — FBufferRHIRef VertexBufferRHI = UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("DrawClearQuadMRT"), EBufferUsageFlags::Volatile, MakeConstArrayView(Vertices));
222   Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
223   Вызывает RHICmdList.DrawPrimitive(0, 8, 1)
225 Иначе
228   Вызывает RHICmdList.SetStreamSource(0, GClearVertexBuffer.VertexBufferRHI, 0)
229   Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-1519684"></a>

## CreateClearReplacementShaders

Source/Runtime/RenderCore/Private/ClearReplacementShaders.cpp, строка 54 · function

```
void CreateClearReplacementShaders()
```

AST · строки 54–104

```
56 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Uint_Bounds>()
58 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Float_Bounds>()
59 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Float4_Bounds>()
60 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Uint_Bounds>()
61 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Float_Bounds>()
62 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Float4_Bounds>()
63 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Uint_Bounds>()
64 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Float_Bounds>()
65 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Float4_Bounds>()
66 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture3D_Float4_Bounds>()
67 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2D_Float4_Bounds>()
68 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Float4_Bounds>()
71 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Uint_Zero>()
72 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Uint_Zero>()
73 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Uint_Zero>()
74 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Uint>()
75 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Uint>()
76 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Uint>()
77 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Uint>()
79 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture3D_Float4>()
80 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2D_Float4>()
81 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Float4>()
84 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture3D_Uint4>()
85 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2D_Uint4>()
86 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Uint4>()
87 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Uint4>()
88 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Uint4>()
89 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Uint4>()
91 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Uint4_Bounds>()
92 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Uint4_Bounds>()
93 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Uint4_Bounds>()
94 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture3D_Uint4_Bounds>()
95 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2D_Uint4_Bounds>()
96 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Uint4_Bounds>()
98 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Buffer_Sint4_Bounds>()
99 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_LargeBuffer_Sint4_Bounds>()
100 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_StructuredBuffer_Sint4_Bounds>()
101 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture3D_Sint4_Bounds>()
102 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2D_Sint4_Bounds>()
103 Вызывает ForceInitGlobalShaderType<FClearReplacementCS_Texture2DArray_Sint4_Bounds>()
```

<a id="sym-1519685"></a>

## FInstancedScreenVertexShaderVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/CommonRenderResources.cpp, строка 26 · function

```
bool FInstancedScreenVertexShaderVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 26–30

```
28 Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(Parameters.Platform);
29 Возвращает Aspects.IsInstancedStereoEnabled()
```

<a id="sym-1519686"></a>

## FMobileMultiViewVertexShaderVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/CommonRenderResources.cpp, строка 32 · function

```
bool FMobileMultiViewVertexShaderVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 32–36

```
34 Объявляет — UE::StereoRenderUtils::FStereoShaderAspects Aspects(Parameters.Platform);
35 Возвращает Aspects.IsMobileMultiViewEnabled()
```

<a id="sym-1519687"></a>

## FScreenRectangleVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/CommonRenderResources.cpp, строка 50 · function

```
void FScreenRectangleVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 50–59

```
53 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray( RHICmdList, TEXT("FScreenRectangleVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GScreenRectangleVertexBufferData) )
```

<a id="sym-1519688"></a>

## FScreenRectangleIndexBuffer::InitRHI

Source/Runtime/RenderCore/Private/CommonRenderResources.cpp, строка 68 · function

```
void FScreenRectangleIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 68–77

```
71 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray( RHICmdList, TEXT("FScreenRectangleIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GScreenRectangleIndexBufferData) )
```

<a id="sym-1519689"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 5 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FCopyTextureCS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1519690"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 16 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture2D,Texture2D)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519691"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 17 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture2D,Texture2DArray)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519692"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 18 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture2D,Texture3D)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519693"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 19 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture2DArray,Texture2D)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519694"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 20 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture2DArray,Texture2DArray)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519695"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 21 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture2DArray,Texture3D)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519696"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 22 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture3D,Texture2D)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519697"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 23 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture3D,Texture2DArray)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519698"></a>

## IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES

Source/Runtime/RenderCore/Private/CopyTextureShaders.cpp, строка 24 · prototype

```
IMPLEMENT_COPY_RESOURCE_SHADER_ALL_TYPES(Texture3D,Texture3D)
```

[Одноимённые определения макроса](macros.md#macro-633)

<a id="sym-1519699"></a>

## ICustomResourcePool::TickPoolElements

Source/Runtime/RenderCore/Private/CustomResourcePool.cpp, строка 8 · function

```
void ICustomResourcePool::TickPoolElements(FRHICommandListImmediate & RHICmdList)
```

AST · строки 8–15

```
10 Вызывает check(IsInRenderingThread())
11 Если (GCustomResourcePool)
13   Вызывает GCustomResourcePool->Tick(RHICmdList)
```

<a id="sym-1519700"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDumpGPU,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1519701"></a>

## IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFileContent

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 33 · function

```
FString IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFileContent() const
```

Границы Ctags · строки 33–46

```
35 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
36 Вызывает JsonObject->SetStringField(TEXT("Type"), *Type)
37 Вызывает JsonObject->SetStringField(TEXT("Time"), *Time)
38 Вызывает JsonObject->SetStringField(TEXT("CompressionName"), *CompressionName.ToString())
39 Вызывает JsonObject->SetStringField(TEXT("CompressionFiles"), *CompressionFiles)
41 Объявляет — FString OutputString;
42 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutputString);
43 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
45 Возвращает OutputString
```

<a id="sym-1519702"></a>

## IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 48 · function

```
bool IDumpGPUUploadServiceProvider::FDumpParameters::DumpServiceParametersFile() const
```

Границы Ctags · строки 48–54

```
50 Объявляет — FString FileName = LocalPath / kServiceFileName;
51 Объявляет — FString OutputString = DumpServiceParametersFileContent();
53 Возвращает FFileHelper::SaveStringToFile(OutputString, *FileName)
```

<a id="sym-1519703"></a>

## __anonb72cc40d0211::FDumpTextureCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 203 · prototype

```
__anonb72cc40d0211::FDumpTextureCS::DECLARE_GLOBAL_SHADER(FDumpTextureCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1519704"></a>

## __anonb72cc40d0211::FDumpTextureCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 204 · prototype

```
__anonb72cc40d0211::FDumpTextureCS::SHADER_USE_PARAMETER_STRUCT(FDumpTextureCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1519705"></a>

## __anonb72cc40d0311::SHADER_PARAMETER_RDG_TEXTURE_SRV

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 232 · prototype

```
FDumpTexturePass, __anonb72cc40d0311::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D,Texture)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-1519706"></a>

## FUnifiedPassResourceFilter::FUnifiedPassResourceFilter

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 250 · function

```
FUnifiedPassResourceFilter::FUnifiedPassResourceFilter(const FString & InPassPattern,const FString & InResourcePattern)
```

AST · строки 250–250

```
250 Инициализирует — : PassPattern(InPassPattern), ResourcePattern(InResourcePattern)
250 Пустое тело функции.
```

<a id="sym-1519707"></a>

## FRDGResourceDumpContext::FTimeBucketMeasure::FTimeBucketMeasure

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 308 · function

```
FRDGResourceDumpContext::FTimeBucketMeasure::FTimeBucketMeasure(FRDGResourceDumpContext * InDumpCtx,ETimingBucket InBucket)
```

AST · строки 308–312

```
309 Инициализирует — : DumpCtx(InDumpCtx) , Start(FPlatformTime::Cycles64()) , Bucket(InBucket)
312 Пустое тело функции.
```

<a id="sym-1519708"></a>

## FRDGResourceDumpContext::FTimeBucketMeasure::~FTimeBucketMeasure

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 314 · function

```
FRDGResourceDumpContext::FTimeBucketMeasure::~FTimeBucketMeasure()
```

AST · строки 314–324

```
316 Объявляет — uint64 End = FPlatformTime::Cycles64();
318 Объявляет — double Add = FPlatformTime::ToSeconds64(FMath::Max(End - Start, uint64(0)));
319 Объявляет — double Old;
320 Тело цикла — do
322   Записывает в Old значение DumpCtx->TimingBucket[int32(Bucket)].Load()
320 Условие продолжения — (!DumpCtx->TimingBucket[int32(Bucket)].CompareExchange(Old, Old + Add))
```

<a id="sym-1519709"></a>

## FRDGResourceDumpContext::FFileWriteCtx::FFileWriteCtx

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 337 · function

```
FRDGResourceDumpContext::FFileWriteCtx::FFileWriteCtx(FRDGResourceDumpContext * InDumpCtx,ETimingBucket InBucket,int64 WriteSizeBytes,int32 FilesOpened=1)
```

AST · строки 337–359

```
338 Инициализирует — : FTimeBucketMeasure(InDumpCtx, InBucket)
340 Если (InBucket == ETimingBucket::MetadataFileWrite)
342   Обновляет DumpCtx->MetadataFilesOpened операцией += с FilesOpened
343   Обновляет DumpCtx->MetadataFilesWriteBytes операцией += с WriteSizeBytes
345 Иначе
345   Если (InBucket == ETimingBucket::ParametersFileWrite)
347     Обновляет DumpCtx->ParametersFilesOpened операцией += с FilesOpened
348     Обновляет DumpCtx->ParametersFilesWriteBytes операцией += с WriteSizeBytes
350   Иначе
350     Если (InBucket == ETimingBucket::ResourceBinaryFileWrite)
352       Обновляет DumpCtx->ResourceBinaryFilesOpened операцией += с FilesOpened
353       Обновляет DumpCtx->ResourceBinaryWriteBytes операцией += с WriteSizeBytes
355     Иначе
357       Вызывает unimplemented()
```

<a id="sym-1519710"></a>

## FRDGResourceDumpContext::FRDGResourceDumpContext

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 364 · function

```
FRDGResourceDumpContext::FRDGResourceDumpContext()
```

AST · строки 364–370

```
366 Цикл — for (int32 i = 0; i < int32(ETimingBucket::MAX); i++)
368   Записывает в TimingBucket[i] значение 0.0f
```

<a id="sym-1519711"></a>

## FRDGResourceDumpContext::FDumpGPUTask::FDumpGPUTask

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 379 · function

```
FRDGResourceDumpContext::FDumpGPUTask::FDumpGPUTask(FTaskCallback && InTaskCallback)
```

AST · строки 379–381

```
380 Инициализирует — : TaskCallback(InTaskCallback)
381 Пустое тело функции.
```

<a id="sym-1519712"></a>

## FRDGResourceDumpContext::FDumpGPUTask::DoWork

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 383 · function

```
void FRDGResourceDumpContext::FDumpGPUTask::DoWork()
```

Передаёт управление TaskCallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает TaskCallback()
```

<a id="sym-1519713"></a>

## FRDGResourceDumpContext::FDumpGPUTask::GetStatId

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 388 · function

```
TStatId FRDGResourceDumpContext::FDumpGPUTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDumpGPUTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDumpGPUTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1519714"></a>

## FRDGResourceDumpContext::KickOffAsyncTask

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 394 · function

```
void FRDGResourceDumpContext::KickOffAsyncTask(FTaskCallback && Callback)
```

AST · строки 394–404

```
396 Если (bStream)
398   Вызывает (new FAutoDeleteAsyncTask<FDumpGPUTask>(MoveTemp(Callback)))->StartBackgroundTask()
400 Иначе
402   Вызывает Callback()
```

<a id="sym-1519715"></a>

## FRDGResourceDumpContext::GetDumpParameters

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 406 · function

```
IDumpGPUUploadServiceProvider::FDumpParameters FRDGResourceDumpContext::GetDumpParameters() const
```

AST · строки 406–413

```
408 Объявляет — IDumpGPUUploadServiceProvider::FDumpParameters DumpServiceParameters;
409 Записывает в DumpServiceParameters.Type значение TEXT("DumpGPU")
410 Записывает в DumpServiceParameters.LocalPath значение DumpingDirectoryPath
411 Записывает в DumpServiceParameters.Time значение Time.ToString()
412 Возвращает DumpServiceParameters
```

<a id="sym-1519716"></a>

## FRDGResourceDumpContext::GetDumpFullPath

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 415 · function

```
FString FRDGResourceDumpContext::GetDumpFullPath(const FString & DumpRelativeFileName) const
```

AST · строки 415–419

```
417 Вызывает check(bEnableDiskWrite)
418 Возвращает DumpingDirectoryPath / DumpRelativeFileName
```

<a id="sym-1519717"></a>

## FRDGResourceDumpContext::DumpStringToFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 421 · function

```
bool FRDGResourceDumpContext::DumpStringToFile(FStringView OutputString,const FString & FileName,uint32 WriteFlags=FILEWRITE_None)
```

AST · строки 421–435

```
424 Если (!bEnableDiskWrite)
426   Возвращает true
429 Объявляет — FString FullPath = GetDumpFullPath(FileName);
431 Объявляет — FFileWriteCtx WriteCtx(this, ETimingBucket::MetadataFileWrite, OutputString.Len());
432 Возвращает FFileHelper::SaveStringToFile( OutputString, *FullPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM, &IFileManager::Get(), WriteFlags)
```

<a id="sym-1519718"></a>

## FRDGResourceDumpContext::DumpStatusToFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 437 · function

```
bool FRDGResourceDumpContext::DumpStatusToFile(FStringView StatusString)
```

AST · строки 437–441

```
439 Вызывает UE_LOGF(LogDumpGPU, Display, "DumpGPU status = %ls", StatusString.GetData())
440 Возвращает DumpStringToFile(StatusString, FString(FRDGResourceDumpContext::kBaseDir) / TEXT("Status.txt"))
```

<a id="sym-1519719"></a>

## FRDGResourceDumpContext::DumpJsonToFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 443 · function

```
bool FRDGResourceDumpContext::DumpJsonToFile(const TSharedPtr<FJsonObject> & JsonObject,const FString & FileName,uint32 WriteFlags=FILEWRITE_None)
```

AST · строки 443–450

```
445 Объявляет — FString OutputString;
446 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutputString);
447 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
449 Возвращает DumpStringToFile(OutputString, FileName, WriteFlags)
```

<a id="sym-1519720"></a>

## FRDGResourceDumpContext::DumpBinaryToFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 452 · function

```
bool FRDGResourceDumpContext::DumpBinaryToFile(TArrayView<const uint8> ArrayView,const FString & FileName,ETimingBucket Bucket)
```

AST · строки 452–463

```
455 Если (!bEnableDiskWrite)
457   Возвращает true
460 Объявляет — FString FullPath = GetDumpFullPath(FileName);
461 Объявляет — FFileWriteCtx WriteCtx(this, Bucket, ArrayView.Num());
462 Возвращает FFileHelper::SaveArrayToFile(ArrayView, *FullPath)
```

<a id="sym-1519721"></a>

## FRDGResourceDumpContext::DumpBinaryToFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 465 · function

```
bool FRDGResourceDumpContext::DumpBinaryToFile(const uint8 * Data,int64 DataByteSize,const FString & FileName,ETimingBucket Bucket)
```

AST · строки 465–487

```
468 Если (!bEnableDiskWrite)
470   Возвращает true
473 Объявляет — FString FullPath = GetDumpFullPath(FileName);
474 Объявляет — FFileWriteCtx WriteCtx(this, Bucket, DataByteSize);
476 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FullPath, /* WriteFlags = */ 0));
477 Если (!Ar)
479   Возвращает false
481 Вызывает Ar->Serialize((void*)Data, DataByteSize)
484 Вызывает Ar->Close()
486 Возвращает !Ar->IsError() && !Ar->IsCriticalError()
```

<a id="sym-1519722"></a>

## FRDGResourceDumpContext::DumpResourceBinaryToFile

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 489 · function

```
bool FRDGResourceDumpContext::DumpResourceBinaryToFile(const uint8 * UncompressedData,int64 UncompressedSize,const FString & FileName)
```

Возвращает результат DumpBinaryToFile с аргументами UncompressedData, UncompressedSize, FileName, ETimingBucket::ResourceBinaryFileWrite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает DumpBinaryToFile(UncompressedData, UncompressedSize, FileName, ETimingBucket::ResourceBinaryFileWrite)
```

<a id="sym-1519723"></a>

## FRDGResourceDumpContext::IsUnsafeToDumpResource

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 494 · function

```
bool FRDGResourceDumpContext::IsUnsafeToDumpResource(SIZE_T ResourceByteSize,float DumpMemoryMultiplier) const
```

AST · строки 494–502

```
496 Объявляет — const uint64 AproximatedStagingMemoryRequired = uint64(double(ResourceByteSize) * DumpMemoryMultiplier);
499 Объявляет — const uint64 MaxMemoryAvailable = (MemoryStats.AvailableVirtual > 0) ? FMath::Min(MemoryStats.AvailablePhysical, MemoryStats.AvailableVirtual) : MemoryStats.AvailablePhysical;
501 Возвращает AproximatedStagingMemoryRequired > MaxMemoryAvailable
```

<a id="sym-1519724"></a>

## FRDGResourceDumpContext::PtrToString

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 505 · function

```
FString FRDGResourceDumpContext::PtrToString(const T * Ptr)
```

AST с фрагментами · строки 505–512

```
507 Если (Ptr == nullptr)
509   Возвращает TEXT("00000000000000000000")
511 Возвращает FString::Printf(TEXT("%04u%016" UINT64_x_FMT), uint32(GraphBuilderIndex), static_cast<uint64>(reinterpret_cast<size_t>(Ptr)))
```

<a id="sym-1519725"></a>

## FRDGResourceDumpContext::GetUniqueResourceName

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 514 · function

```
FString FRDGResourceDumpContext::GetUniqueResourceName(const FRDGResource * Resource)
```

AST · строки 514–524

```
516 Если (GDumpTestPrettifyResourceFileNames.GetValueOnRenderThread())
518   Объявляет — FString UniqueResourceName = FString::Printf(TEXT("%s.%s"), Resource->Name, *PtrToString(Resource));
519   Вызывает UniqueResourceName.ReplaceInline(TEXT("/"), TEXT(""))
520   Вызывает UniqueResourceName.ReplaceInline(TEXT("\\"), TEXT(""))
521   Возвращает UniqueResourceName
523 Возвращает PtrToString(Resource)
```

<a id="sym-1519726"></a>

## FRDGResourceDumpContext::GetUniqueSubResourceName

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 526 · function

```
FString FRDGResourceDumpContext::GetUniqueSubResourceName(const FRDGTextureSRVDesc & SubResourceDesc)
```

AST · строки 526–544

```
528 Вызывает check(SubResourceDesc.NumMipLevels == 1)
529 Вызывает check(!SubResourceDesc.Texture->Desc.IsTextureArray() || SubResourceDesc.NumArraySlices == 1)
531 Объявляет — FString UniqueResourceName = GetUniqueResourceName(SubResourceDesc.Texture);
533 Если (SubResourceDesc.Texture->Desc.IsTextureArray())
535   Обновляет UniqueResourceName операцией += с FString::Printf(TEXT(".[%d]"), SubResourceDesc.FirstArraySlice)
538 Если (SubResourceDesc.Format == PF_X24_G8)
540   Возвращает FString::Printf(TEXT("%s.stencil"), *UniqueResourceName)
543 Возвращает FString::Printf(TEXT("%s.mip%d"), *UniqueResourceName, SubResourceDesc.MipLevel)
```

<a id="sym-1519727"></a>

## FRDGResourceDumpContext::ReleaseRHIResources

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 546 · function

```
void FRDGResourceDumpContext::ReleaseRHIResources(FRHICommandListImmediate & RHICmdList)
```

AST · строки 546–555

```
548 Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReleaseResources);
552 Объявляет — constexpr bool bFlushResources = true;
553 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
```

<a id="sym-1519728"></a>

## FRDGResourceDumpContext::UpdatePassProgress

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 557 · function

```
void FRDGResourceDumpContext::UpdatePassProgress()
```

AST · строки 557–565

```
559 Операция — ResourcesDumpExecutedPasses++
561 Если (ResourcesDumpExecutedPasses % 10 == 0)
563   Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped %d / %d resources", ResourcesDumpExecutedPasses, ResourcesDumpPasses)
```

<a id="sym-1519729"></a>

## FRDGResourceDumpContext::DumpRenderingCVarsToCSV

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 567 · function

```
void FRDGResourceDumpContext::DumpRenderingCVarsToCSV() const
```

AST · строки 567–653

```
569 Объявляет — FString FileName = GetDumpFullPath(FString(FRDGResourceDumpContext::kBaseDir) / TEXT("ConsoleVariables.csv"));
571 Объявляет — TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FileName));
572 Объявляет — auto OnConsoleVariable = [&Ar](const TCHAR* CVarName, IConsoleObject* ConsoleObj) { if (ConsoleObj->TestFlags(ECVF_Unregistered)) { return; } const IConsoleVariable* CVar = ConsoleObj->AsVariable(); if (!CVar) { return; } EConsoleVariableFlags CVarFlags = CVar->GetFlags(); const TCHAR* Type = nullptr; if (CVar->IsVariableBool()) { Type = TEXT("bool"); } else if (CVar->IsVariableInt()) { Type = TEXT("int32"); } else if (CVar->IsVariableFloat()) { Type = TEXT("float"); } else if (CVar->IsVariableString()) { Type = TEXT("FString"); } else { return; } const TCHAR* SetByName = GetConsoleVariableSetByName(CVarFlags); FString Value = CVar->GetString(); FString CSVLine = FString::Printf(TEXT("%s,%s,%s,%s\n"), CVarName, Type, SetByName, *Value); FStringView CSVLineView(CSVLine); auto Src = StringCast<ANSICHAR>(CSVLineView.GetData(), CSVLineView.Len()); Ar->Serialize((ANSICHAR*)Src.Get(), Src.Length() * sizeof(ANSICHAR)); };
620 Объявляет — bool bSuccess = false;
621 Если (Ar)
624   Объявляет — FString CSVLine = "CVar,Type,SetBy,Value\n";
625   Объявляет — FStringView CSVLineView(CSVLine);
627   Объявляет — auto Src = StringCast<ANSICHAR>(CSVLineView.GetData(), CSVLineView.Len());
628   Вызывает Ar->Serialize((ANSICHAR*)Src.Get(), Src.Length() * sizeof(ANSICHAR))
631   Если (GDumpRenderingConsoleVariablesCVar.GetValueOnAnyThread() != 0)
633     Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), TEXT(""))
635   Иначе
637     Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda(OnConsoleVariable), TEXT("r.DumpGPU."))
640   Вызывает Ar->Close()
642   Записывает в bSuccess значение !Ar->IsError() && !Ar->IsCriticalError()
645 Если (bSuccess)
647   Вызывает UE_LOGF(LogDumpGPU, Display, "DumpGPU dumped rendering cvars to %ls.", *FileName)
649 Иначе
651   Вызывает UE_LOGF(LogDumpGPU, Error, "DumpGPU had a file error when dumping rendering cvars to %ls.", *FileName)
```

<a id="sym-1519730"></a>

## FRDGResourceDumpContext::DumpRenderingCVarsToCSV::__anonb72cc40d0402

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 573 · function

```
FRDGResourceDumpContext::DumpRenderingCVarsToCSV::__anonb72cc40d0402(const TCHAR* CVarName, IConsoleObject* ConsoleObj)
```

Лямбда AST · строки 573–618

```
572 Захват лямбды — [&Ar]
574 Если (ConsoleObj->TestFlags(ECVF_Unregistered))
576   Завершает вызов без значения
579 Объявляет — const IConsoleVariable* CVar = ConsoleObj->AsVariable();
580 Если (!CVar)
582   Завершает вызов без значения
585 Объявляет — EConsoleVariableFlags CVarFlags = CVar->GetFlags();
587 Объявляет — const TCHAR* Type = nullptr;
588 Если (CVar->IsVariableBool())
590   Записывает в Type значение TEXT("bool")
592 Иначе
592   Если (CVar->IsVariableInt())
594     Записывает в Type значение TEXT("int32")
596   Иначе
596     Если (CVar->IsVariableFloat())
598       Записывает в Type значение TEXT("float")
600     Иначе
600       Если (CVar->IsVariableString())
602         Записывает в Type значение TEXT("FString")
604       Иначе
606         Завершает вызов без значения
609 Объявляет — const TCHAR* SetByName = GetConsoleVariableSetByName(CVarFlags);
611 Объявляет — FString Value = CVar->GetString();
613 Объявляет — FString CSVLine = FString::Printf(TEXT("%s,%s,%s,%s\n"), CVarName, Type, SetByName, *Value);
614 Объявляет — FStringView CSVLineView(CSVLine);
616 Объявляет — auto Src = StringCast<ANSICHAR>(CSVLineView.GetData(), CSVLineView.Len());
617 Вызывает Ar->Serialize((ANSICHAR*)Src.Get(), Src.Length() * sizeof(ANSICHAR))
```

<a id="sym-1519731"></a>

## FRDGResourceDumpContext::IsDumped

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 656 · function

```
bool FRDGResourceDumpContext::IsDumped(const T * Ptr) const
```

AST · строки 656–659

```
658 Возвращает IsDumpedToDisk.Contains(static_cast<const void*>(Ptr))
```

<a id="sym-1519732"></a>

## FRDGResourceDumpContext::SetDumped

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 662 · function

```
void FRDGResourceDumpContext::SetDumped(const T * Ptr)
```

AST · строки 662–670

```
664 Вызывает check(!IsDumped(Ptr))
665 Если (IsDumpedToDisk.Num() % 1024 == 0)
667   Вызывает IsDumpedToDisk.Reserve(IsDumpedToDisk.Num() + 1024)
669 Вызывает IsDumpedToDisk.Add(static_cast<const void*>(Ptr))
```

<a id="sym-1519733"></a>

## FRDGResourceDumpContext::HasResourceEverBeenDumped

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 672 · function

```
bool FRDGResourceDumpContext::HasResourceEverBeenDumped(const FRDGResource * Resource) const
```

Возвращает результат LastResourceVersion.Contains с аргументами Resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает LastResourceVersion.Contains(Resource)
```

<a id="sym-1519734"></a>

## FRDGResourceDumpContext::RegisterResourceAsDumped

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 677 · function

```
void FRDGResourceDumpContext::RegisterResourceAsDumped(const FRDGResource * Resource,const FRDGPass * LastModifyingPass)
```

AST · строки 677–687

```
681 Вызывает check(!LastResourceVersion.Contains(Resource))
682 Если (LastResourceVersion.Num() % 1024 == 0)
684   Вызывает LastResourceVersion.Reserve(LastResourceVersion.Num() + 1024)
686 Вызывает LastResourceVersion.Add(Resource, LastModifyingPass)
```

<a id="sym-1519735"></a>

## FRDGResourceDumpContext::UpdateResourceLastModifyingPass

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 689 · function

```
void FRDGResourceDumpContext::UpdateResourceLastModifyingPass(const FRDGResource * Resource,const FRDGPass * LastModifyingPass)
```

AST · строки 689–696

```
693 Вызывает check(LastResourceVersion.Contains(Resource))
694 Вызывает check(LastModifyingPass)
695 Записывает в LastResourceVersion[Resource] значение LastModifyingPass
```

<a id="sym-1519736"></a>

## FRDGResourceDumpContext::ToJson

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 698 · function

```
FString FRDGResourceDumpContext::ToJson(EPixelFormat Format)
```

AST · строки 698–706

```
700 Объявляет — FString PixelFormat = GPixelFormats[Format].Name;
701 Если (!PixelFormat.StartsWith(TEXT("PF_")))
703   Записывает в PixelFormat значение FString::Printf(TEXT("PF_%s"), GPixelFormats[Format].Name)
705 Возвращает PixelFormat
```

<a id="sym-1519737"></a>

## FRDGResourceDumpContext::ToJson

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 708 · function

```
TSharedPtr<FJsonObject> FRDGResourceDumpContext::ToJson(const FShaderParametersMetadata::FMember & Member)
```

AST · строки 708–722

```
710 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
711 Вызывает JsonObject->SetStringField(TEXT("Name"), Member.GetName())
712 Вызывает JsonObject->SetStringField(TEXT("ShaderType"), Member.GetShaderType())
713 Вызывает JsonObject->SetNumberField(TEXT("FileLine"), Member.GetFileLine())
714 Вызывает JsonObject->SetNumberField(TEXT("Offset"), Member.GetOffset())
715 Вызывает JsonObject->SetStringField(TEXT("BaseType"), GetUniformBufferBaseTypeString(Member.GetBaseType()))
716 Вызывает JsonObject->SetNumberField(TEXT("Precision"), Member.GetPrecision())
717 Вызывает JsonObject->SetNumberField(TEXT("NumRows"), Member.GetNumRows())
718 Вызывает JsonObject->SetNumberField(TEXT("NumColumns"), Member.GetNumColumns())
719 Вызывает JsonObject->SetNumberField(TEXT("NumElements"), Member.GetNumElements())
720 Вызывает JsonObject->SetStringField(TEXT("StructMetadata"), *PtrToString(Member.GetStructMetadata()))
721 Возвращает JsonObject
```

<a id="sym-1519738"></a>

## FRDGResourceDumpContext::ToJson

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 724 · function

```
TSharedPtr<FJsonObject> FRDGResourceDumpContext::ToJson(const FShaderParametersMetadata * Metadata)
```

AST · строки 724–744

```
726 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
727 Вызывает JsonObject->SetStringField(TEXT("StructTypeName"), Metadata->GetStructTypeName())
728 Вызывает JsonObject->SetStringField(TEXT("ShaderVariableName"), Metadata->GetShaderVariableName())
729 Вызывает JsonObject->SetStringField(TEXT("FileName"), Metadata->GetFileName())
730 Вызывает JsonObject->SetNumberField(TEXT("FileLine"), Metadata->GetFileLine())
731 Вызывает JsonObject->SetNumberField(TEXT("Size"), Metadata->GetSize())
735 Объявляет — TArray<TSharedPtr<FJsonValue>> Members;
736 Перебор — for (const FShaderParametersMetadata::FMember& Member : Metadata->GetMembers())
738   Вызывает Members.Add(MakeShared<FJsonValueObject>(ToJson(Member)))
740 Вызывает JsonObject->SetArrayField(TEXT("Members"), Members)
743 Возвращает JsonObject
```

<a id="sym-1519739"></a>

## FRDGResourceDumpContext::ToJson

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 746 · function

```
TSharedPtr<FJsonObject> FRDGResourceDumpContext::ToJson(const FString & UniqueResourceName,const TCHAR * Name,const FRDGTextureDesc & Desc)
```

AST · строки 746–780

```
748 Объявляет — FString PixelFormat = ToJson(Desc.Format);
750 Объявляет — int32 ResourceByteSize = Desc.Extent.X * Desc.Extent.Y * Desc.Depth * Desc.ArraySize * Desc.NumSamples * GPixelFormats[Desc.Format].BlockBytes;
752 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
753 Вызывает JsonObject->SetStringField(TEXT("Name"), Name)
754 Вызывает JsonObject->SetStringField(TEXT("UniqueResourceName"), UniqueResourceName)
755 Вызывает JsonObject->SetNumberField(TEXT("ByteSize"), ResourceByteSize)
756 Вызывает JsonObject->SetStringField(TEXT("Desc"), TEXT("FRDGTextureDesc"))
757 Вызывает JsonObject->SetStringField(TEXT("Type"), GetTextureDimensionString(Desc.Dimension))
758 Вызывает JsonObject->SetStringField(TEXT("Format"), *PixelFormat)
759 Вызывает JsonObject->SetNumberField(TEXT("ExtentX"), Desc.Extent.X)
760 Вызывает JsonObject->SetNumberField(TEXT("ExtentY"), Desc.Extent.Y)
761 Вызывает JsonObject->SetNumberField(TEXT("Depth"), Desc.Depth)
762 Вызывает JsonObject->SetNumberField(TEXT("ArraySize"), Desc.ArraySize)
763 Вызывает JsonObject->SetNumberField(TEXT("NumMips"), Desc.NumMips)
764 Вызывает JsonObject->SetNumberField(TEXT("NumSamples"), Desc.NumSamples)
767 Объявляет — TArray<TSharedPtr<FJsonValue>> FlagsNames;
768 Цикл — for (uint64 BitId = 0; BitId < uint64(8 * sizeof(ETextureCreateFlags)); BitId++)
770   Объявляет — ETextureCreateFlags Flag = ETextureCreateFlags(uint64(1) << BitId);
771   Если (EnumHasAnyFlags(Desc.Flags, Flag))
773     Вызывает FlagsNames.Add(MakeShareable(new FJsonValueString(GetTextureCreateFlagString(Flag))))
776 Вызывает JsonObject->SetArrayField(TEXT("Flags"), FlagsNames)
779 Возвращает JsonObject
```

<a id="sym-1519740"></a>

## FRDGResourceDumpContext::ToJson

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 782 · function

```
TSharedPtr<FJsonObject> FRDGResourceDumpContext::ToJson(const FString & UniqueResourceName,const TCHAR * Name,const FRDGBufferDesc & Desc,uint32 ResourceByteSize,uint32 ReservedSize)
```

AST · строки 782–811

```
784 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
785 Вызывает JsonObject->SetStringField(TEXT("Name"), Name)
786 Вызывает JsonObject->SetStringField(TEXT("UniqueResourceName"), UniqueResourceName)
787 Вызывает JsonObject->SetNumberField(TEXT("ByteSize"), ResourceByteSize)
788 Вызывает JsonObject->SetStringField(TEXT("Desc"), TEXT("FRDGBufferDesc"))
789 Вызывает JsonObject->SetNumberField(TEXT("BytesPerElement"), Desc.BytesPerElement)
790 Вызывает JsonObject->SetNumberField(TEXT("NumElements"), Desc.NumElements)
791 Вызывает JsonObject->SetStringField(TEXT("Metadata"), *PtrToString(Desc.Metadata))
793 Если (EnumHasAnyFlags(Desc.Usage, EBufferUsageFlags::ReservedResource))
795   Вызывает JsonObject->SetNumberField(TEXT("ReservedSize"), ReservedSize)
799 Объявляет — TArray<TSharedPtr<FJsonValue>> UsageNames;
800 Цикл — for (uint64 BitId = 0; BitId < uint64(8 * sizeof(EBufferUsageFlags)); BitId++)
802   Объявляет — EBufferUsageFlags Flag = EBufferUsageFlags(uint64(1) << BitId);
803   Если (EnumHasAnyFlags(Desc.Usage, Flag))
805     Вызывает UsageNames.Add(MakeShareable(new FJsonValueString(GetBufferUsageFlagString(Flag))))
808 Вызывает JsonObject->SetArrayField(TEXT("Usage"), UsageNames)
810 Возвращает JsonObject
```

<a id="sym-1519741"></a>

## FRDGResourceDumpContext::Dump

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 813 · function

```
void FRDGResourceDumpContext::Dump(const FShaderParametersMetadata * Metadata)
```

AST · строки 813–834

```
815 Если (IsDumped(Metadata))
817   Завершает вызов без значения
820 Объявляет — TSharedPtr<FJsonObject> JsonObject = ToJson(Metadata);
821 Объявляет — FString JsonPath = kStructuresMetadataDir / PtrToString(Metadata) + TEXT(".json");
822 Вызывает DumpJsonToFile(JsonObject, JsonPath)
823 Вызывает SetDumped(Metadata)
826 Вызывает Metadata->IterateStructureMetadataDependencies( [&](const FShaderParametersMetadata* Struct) { if (Struct) { Dump(Struct); } })
```

<a id="sym-1519742"></a>

## FRDGResourceDumpContext::Dump::__anonb72cc40d0502

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 828 · function

```
FRDGResourceDumpContext::Dump::__anonb72cc40d0502(const FShaderParametersMetadata* Struct)
```

Лямбда AST · строки 828–833

```
827 Захват лямбды — [&]
829 Если (Struct)
831   Вызывает Dump(Struct)
```

<a id="sym-1519743"></a>

## FRDGResourceDumpContext::FTextureSubresourceDumpDesc::IsDumpSupported

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 845 · function

```
bool FRDGResourceDumpContext::FTextureSubresourceDumpDesc::IsDumpSupported() const
```

AST · строки 845–848

```
847 Возвращает ByteSize != SIZE_T(0)
```

<a id="sym-1519744"></a>

## FRDGResourceDumpContext::TranslateSubresourceDumpDesc

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 851 · function

```
FTextureSubresourceDumpDesc FRDGResourceDumpContext::TranslateSubresourceDumpDesc(FRDGTextureSRVDesc SubresourceDesc)
```

AST · строки 851–959

```
853 Вызывает check(SubresourceDesc.NumMipLevels == 1)
854 Вызывает check(!SubresourceDesc.Texture->Desc.IsTextureArray() || SubresourceDesc.NumArraySlices == 1)
856 Объявляет — const FRDGTextureDesc& Desc = SubresourceDesc.Texture->Desc;
858 Объявляет — FTextureSubresourceDumpDesc SubresourceDumpDesc;
859 Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение Desc.Format
861 Объявляет — bool bIsUnsupported = false;
867 Если ((GPixelFormats[Desc.Format].BlockSizeX != 1 || GPixelFormats[Desc.Format].BlockSizeY != 1 || GPixelFormats[Desc.Format].BlockSizeZ != 1) && !(Desc.Format == PF_BC4 || Desc.Format == PF_BC5 || Desc.Format == PF_BC6H || Desc.Format == PF_BC7))
875   Записывает в bIsUnsupported значение true
878 Если (!bIsUnsupported && Desc.IsTexture2D() && !Desc.IsMultisample())
880   Записывает в SubresourceDumpDesc.SubResourceExtent.X значение Desc.Extent.X >> SubresourceDesc.MipLevel
881   Записывает в SubresourceDumpDesc.SubResourceExtent.Y значение Desc.Extent.Y >> SubresourceDesc.MipLevel
883   Если (IsUintFormat(Desc.Format) || IsSintFormat(Desc.Format))
885     Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DUintNoMSAA
887   Иначе
889     Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
892   Если (SubresourceDesc.Format == PF_X24_G8)
894     Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_R8_UINT
895     Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DDepthStencilNoMSAA
897   Иначе
897     Если (Desc.Format == PF_DepthStencil)
899       Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_R32_FLOAT
900       Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
902     Иначе
902       Если (Desc.Format == PF_ShadowDepth)
904         Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_R32_FLOAT
905         Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
907       Иначе
907         Если (Desc.Format == PF_D24)
909           Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_R32_FLOAT
910           Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
912         Иначе
912           Если (Desc.Format == PF_BC4)
914             Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_R32_FLOAT
915             Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
917           Иначе
917             Если (Desc.Format == PF_BC5)
919               Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_G16R16F
920               Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
922             Иначе
922               Если ((Desc.Format == PF_BC6H) || (Desc.Format == PF_BC7))
924                 Записывает в SubresourceDumpDesc.PostprocessedPixelFormat значение PF_FloatRGBA
925                 Записывает в SubresourceDumpDesc.DumpTextureType значение FDumpTextureCS::ETextureType::Texture2DFloatNoMSAA
932 Обновляет SubresourceDumpDesc.bPreprocessForStaging операцией |= с SubresourceDumpDesc.PostprocessedPixelFormat != Desc.Format
935 Обновляет SubresourceDumpDesc.bPreprocessForStaging операцией |= с SubresourceDesc.Texture->Desc.NumMips > 1
938 Обновляет SubresourceDumpDesc.bPreprocessForStaging операцией |= с SubresourceDesc.Texture->Desc.IsTextureArray()
941 Обновляет SubresourceDumpDesc.bPreprocessForStaging операцией |= с EnumHasAnyFlags(SubresourceDesc.Texture->Flags, ERDGTextureFlags::SkipTracking)
945 Записывает в SubresourceDumpDesc.PreprocessedPixelFormat значение SubresourceDumpDesc.PostprocessedPixelFormat
946 Если (SubresourceDumpDesc.bPreprocessForStaging)
948   Если (IsOpenGLPlatform(GMaxRHIShaderPlatform) && GPixelFormats[SubresourceDumpDesc.PostprocessedPixelFormat].NumComponents == 1 && GPixelFormats[SubresourceDumpDesc.PostprocessedPixelFormat].BlockBytes < 4)
952     Записывает в SubresourceDumpDesc.PreprocessedPixelFormat значение PF_R32_UINT
956 Записывает в SubresourceDumpDesc.ByteSize значение SIZE_T(SubresourceDumpDesc.SubResourceExtent.X) * SIZE_T(SubresourceDumpDesc.SubResourceExtent.Y) * SIZE_T(GPixelFormats[SubresourceDumpDesc.PreprocessedPixelFormat].BlockBytes)
958 Возвращает SubresourceDumpDesc
```

<a id="sym-1519745"></a>

## FRDGResourceDumpContext::PostProcessTexture

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 961 · function

```
void FRDGResourceDumpContext::PostProcessTexture(const FTextureSubresourceDumpDesc & SubresourceDumpDesc,void * Content,int32 RowPitchInPixels,int32 ColumnPitchInPixels,TArray64<uint8> & Array)
```

AST · строки 961–1008

```
968 Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::CPUPostProcessing);
970 Вызывает Array.SetNumUninitialized(SubresourceDumpDesc.ByteSize)
972 Объявляет — SIZE_T BytePerPixel = SIZE_T(GPixelFormats[SubresourceDumpDesc.PreprocessedPixelFormat].BlockBytes);
974 Объявляет — const uint8* SrcData = static_cast<const uint8*>(Content);
976 Цикл — for (int32 y = 0; y < SubresourceDumpDesc.SubResourceExtent.Y; y++)
979   Объявляет — const uint8* SrcPos = SrcData + SIZE_T(y) * SIZE_T(RowPitchInPixels) * BytePerPixel;
980   Объявляет — uint8* DstPos = (&Array[0]) + SIZE_T(y) * SIZE_T(SubresourceDumpDesc.SubResourceExtent.X) * BytePerPixel;
982   Вызывает FPlatformMemory::Memmove(DstPos, SrcPos, SIZE_T(SubresourceDumpDesc.SubResourceExtent.X) * BytePerPixel)
985 Если (SubresourceDumpDesc.PreprocessedPixelFormat != SubresourceDumpDesc.PostprocessedPixelFormat)
988   Объявляет — const int32 DstPixelNumBytes = GPixelFormats[SubresourceDumpDesc.PostprocessedPixelFormat].BlockBytes;
989   Объявляет — const uint32* SrcData32 = (const uint32*)Array.GetData();
990   Объявляет — uint8* DstData8 = Array.GetData();
991   Объявляет — uint16* DstData16 = (uint16*)Array.GetData();
993   Цикл — for (int32 Index = 0; Index < Array.Num() / 4; Index++)
995     Объявляет — uint32 Value32 = SrcData32[Index];
996     Если (DstPixelNumBytes == 2)
998       Записывает в DstData16[Index] значение (uint16)Value32
1000     Иначе
1002       Записывает в DstData8[Index] значение (uint8)Value32
1006   Вызывает Array.SetNum(Array.Num() / (4 / DstPixelNumBytes))
```

<a id="sym-1519746"></a>

## FRDGResourceDumpContext::CreateStagingTexture

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1046 · function

```
void FRDGResourceDumpContext::CreateStagingTexture(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & Desc,FTextureRHIRef * Texture)
```

AST · строки 1046–1051

```
1048 Вызывает check(IsInRenderingThread())
1049 Записывает в (*Texture) значение RHICmdList.CreateTexture(Desc)
1050 Вызывает (*Texture)->DisableLifetimeExtension()
```

<a id="sym-1519747"></a>

## FRDGResourceDumpContext::CreateSRVNoLifetimeExtension

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1053 · function

```
FShaderResourceViewRHIRef FRDGResourceDumpContext::CreateSRVNoLifetimeExtension(FRHICommandList & RHICmdList,FRHITexture * Texture,FRHIViewDesc::FTextureSRV::FInitializer const & CreateInfo)
```

AST · строки 1053–1058

```
1055 Объявляет — FShaderResourceViewRHIRef SRV = RHICmdList.CreateShaderResourceView(Texture, CreateInfo);
1056 Вызывает SRV->DisableLifetimeExtension()
1057 Возвращает SRV
```

<a id="sym-1519748"></a>

## FRDGResourceDumpContext::CreateUAVNoLifetimeExtension

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1060 · function

```
FUnorderedAccessViewRHIRef FRDGResourceDumpContext::CreateUAVNoLifetimeExtension(FRHICommandList & RHICmdList,FRHITexture * Texture,uint32 MipLevel)
```

AST · строки 1060–1069

```
1062 Объявляет — FUnorderedAccessViewRHIRef UAV = RHICmdList.CreateUnorderedAccessView( Texture, FRHIViewDesc::CreateTextureUAV() .SetDimensionFromTexture(Texture) .SetMipLevel(uint8(MipLevel)));
1067 Вызывает UAV->DisableLifetimeExtension()
1068 Возвращает UAV
```

<a id="sym-1519749"></a>

## FRDGResourceDumpContext::ReuseStagingTexture

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1071 · function

```
FStagingTexturePoolEntry & FRDGResourceDumpContext::ReuseStagingTexture(FRHICommandListImmediate & RHICmdList,const FRHITextureCreateDesc & Desc,ERHIAccess Access,FTextureRHIRef * Texture,FUnorderedAccessViewRHIRef * UAV)
```

Границы Ctags · строки 1071–1138

```
1078 Вызывает check(IsInRenderingThread())
1079 Вызывает check(bStream)
1080 Вызывает check(Access == ERHIAccess::CopyDest || Access == ERHIAccess::UAVCompute)
1082 Перебор — for (TUniquePtr<FStagingTexturePoolEntry>& Entry : StagingTexturePool)
1084   Если (Entry->Desc != Desc)
1086     Переходит к следующей итерации — continue;
1089   Если (Access == ERHIAccess::CopyDest)
1091     Если (Entry->Status == FStagingResourceStatus::Unused)
1093       Вызывает check(Entry->Texture.GetRefCount() == 1)
1094       Записывает в *Texture значение Entry->Texture
1095       Вызывает check(Entry->Texture.GetRefCount() == 2)
1096       Записывает в Entry->Status значение FStagingResourceStatus::Rendering
1097       Вызывает Entry->WriteToResourceComplete->Clear()
1098       Возвращает *Entry
1101   Иначе
1103     Если (Entry->Status == FStagingResourceStatus::RenderingIntermediaryOnly && Entry->Texture.GetRefCount() == 1)
1105       Записывает в *Texture значение Entry->Texture
1106       Вызывает check(Entry->Texture.GetRefCount() == 2)
1107       Вызывает check(!Entry->WriteToResourceComplete)
1108       Возвращает *Entry
1113 Вызывает CreateStagingTexture(RHICmdList, Desc, /* out */ Texture)
1115 Объявляет — FStagingTexturePoolEntry* NewEntry = new FStagingTexturePoolEntry;
1116 Записывает в NewEntry->Status значение Access == ERHIAccess::CopyDest ? FStagingResourceStatus::Rendering : FStagingResourceStatus::RenderingIntermediaryOnly
1117 Записывает в NewEntry->Desc значение Desc
1118 Записывает в NewEntry->Texture значение *Texture
1120 Вызывает StagingTexturePool.Add(TUniquePtr<FStagingTexturePoolEntry>(NewEntry))
1122 Вызывает RHICmdList.Transition(FRHITransitionInfo(*Texture, ERHIAccess::Unknown, Access))
1124 Если (UAV)
1126   Вызывает check(Access == ERHIAccess::UAVCompute)
1127   Записывает в NewEntry->UAV значение CreateUAVNoLifetimeExtension(RHICmdList, *Texture, /* MipLevel = */ 0)
1128   Записывает в *UAV значение NewEntry->UAV
1130 Иначе
1132   Вызывает check(Access == ERHIAccess::CopyDest)
1133   Записывает в NewEntry->WriteToResourceComplete значение RHICreateGPUFence(GDumpGPUTextureFenceName)
1134   Вызывает NewEntry->WriteToResourceComplete->Clear()
1137 Возвращает *NewEntry
```

<a id="sym-1519750"></a>

## FRDGResourceDumpContext::ReuseStagingBuffer

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1140 · function

```
FStagingBufferPoolEntry & FRDGResourceDumpContext::ReuseStagingBuffer(FRHICommandListImmediate & RHICmdList,uint32 ByteSize)
```

Границы Ctags · строки 1140–1173

```
1144 Вызывает check(IsInRenderingThread())
1145 Вызывает check(bStream)
1147 Перебор — for (TUniquePtr<FStagingBufferPoolEntry>& Entry : StagingBufferPool)
1149   Если (Entry->ByteSize != ByteSize)
1151     Переходит к следующей итерации — continue;
1154   Если (Entry->Status == FStagingResourceStatus::Unused)
1156     Записывает в Entry->Status значение FStagingResourceStatus::Rendering
1157     Вызывает Entry->WriteToResourceComplete->Clear()
1158     Возвращает *Entry
1162 Объявляет — FStagingBufferPoolEntry* NewEntry = new FStagingBufferPoolEntry;
1163 Записывает в NewEntry->Status значение FStagingResourceStatus::Rendering
1164 Записывает в NewEntry->ByteSize значение ByteSize
1165 Записывает в NewEntry->StagingBuffer значение RHICreateStagingBuffer()
1166 Вызывает NewEntry->StagingBuffer->DisableLifetimeExtension()
1167 Записывает в NewEntry->WriteToResourceComplete значение RHICreateGPUFence(GDumpGPUBufferFenceName)
1168 Вызывает NewEntry->WriteToResourceComplete->Clear()
1170 Вызывает StagingBufferPool.Add(TUniquePtr<FStagingBufferPoolEntry>(NewEntry))
1172 Возвращает *NewEntry
```

<a id="sym-1519751"></a>

## FRDGResourceDumpContext::DumpTextureSubResource

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1175 · function

```
void FRDGResourceDumpContext::DumpTextureSubResource(FRHICommandListImmediate & RHICmdList,const TCHAR * TextureDebugName,FRHITexture * Texture,FRHIShaderResourceView * SubResourceSRV,const FTextureSubresourceDumpDesc & SubresourceDumpDesc,const FString & DumpFilePath)
```

AST · строки 1175–1322

```
1183 Вызывает check(IsInRenderingThread())
1186 Объявляет — FTextureRHIRef StagingSrcTextureRef;
1187 Объявляет — FRHITexture* StagingSrcTexture;
1188 Объявляет — FTextureRHIRef StagingTexture;
1189 Объявляет — FStagingTexturePoolEntry* StagingTexturePoolEntry = nullptr;
1192 Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands);
1193 Если (SubresourceDumpDesc.bPreprocessForStaging)
1195   Объявляет — FUnorderedAccessViewRHIRef StagingOutput;
1197   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DumpGPU.PreprocessTexture"), SubresourceDumpDesc.SubResourceExtent, SubresourceDumpDesc.PreprocessedPixelFormat) .SetFlags(ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::HideInVisualizeTexture);
1201   Если (bStream)
1203     Вызывает ReuseStagingTexture(RHICmdList, Desc, ERHIAccess::UAVCompute, /* out */ &StagingSrcTextureRef, /* out */ &StagingOutput)
1205   Иначе
1207     Вызывает CreateStagingTexture(RHICmdList, Desc, /* out */ &StagingSrcTextureRef)
1209     Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingSrcTextureRef, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
1210     Записывает в StagingOutput значение CreateUAVNoLifetimeExtension(RHICmdList, StagingSrcTextureRef, /* MipLevel = */ 0)
1212   Записывает в StagingSrcTexture значение StagingSrcTextureRef
1215   Объявляет — FDumpTextureCS::FPermutationDomain PermutationVector;
1216   Вызывает PermutationVector.Set<FDumpTextureCS::FTextureTypeDim>(SubresourceDumpDesc.DumpTextureType)
1217   Объявляет — TShaderMapRef<FDumpTextureCS> ComputeShader(GetGlobalShaderMap(GMaxRHIShaderPlatform), PermutationVector);
1219   Объявляет — FDumpTextureCS::FParameters ShaderParameters;
1220   Записывает в ShaderParameters.Texture значение SubResourceSRV
1221   Записывает в ShaderParameters.StagingOutput значение StagingOutput
1222   Вызывает FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, ShaderParameters, FComputeShaderUtils::GetGroupCount(SubresourceDumpDesc.SubResourceExtent, 8))
1228   Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingSrcTexture, ERHIAccess::UAVCompute, ERHIAccess::CopySrc))
1230 Иначе
1232   Записывает в StagingSrcTexture значение Texture
1237 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DumpGPU.StagingTexture"), SubresourceDumpDesc.SubResourceExtent, SubresourceDumpDesc.PreprocessedPixelFormat) .SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::HideInVisualizeTexture);
1241 Если (bStream)
1243   Записывает в StagingTexturePoolEntry значение &ReuseStagingTexture(RHICmdList, Desc, ERHIAccess::CopyDest, /* out */ &StagingTexture, /* UAV = */ nullptr)
1245 Иначе
1247   Вызывает CreateStagingTexture(RHICmdList, Desc, /* out */ &StagingTexture)
1248   Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest))
1252 Вызывает RHICmdList.CopyTexture(StagingSrcTexture, StagingTexture, {})
1254 Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingTexture, ERHIAccess::CopyDest, ERHIAccess::CPURead))
1258 Если (StagingSrcTextureRef && bStream)
1260   Вызывает RHICmdList.Transition(FRHITransitionInfo(StagingSrcTextureRef, ERHIAccess::CopySrc, ERHIAccess::UAVCompute))
1269 Объявляет — uint32 GPUIndex = RHICmdList.GetGPUMask().GetLastIndex();
1271 Если (bStream)
1273   Вызывает check(StagingTexturePoolEntry)
1275   Вызывает RHICmdList.WriteGPUFence(StagingTexturePoolEntry->WriteToResourceComplete)
1276   Записывает в StagingTexturePoolEntry->SubresourceDumpDesc значение SubresourceDumpDesc
1277   Записывает в StagingTexturePoolEntry->DumpFilePath значение DumpFilePath
1278   Записывает в StagingTexturePoolEntry->GPUIndex значение GPUIndex
1280 Иначе
1283   Объявляет — FGPUFenceRHIRef Fence = RHICreateGPUFence(GDumpGPUTextureFenceName);
1285   Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::GPUWait);
1287   Вызывает Fence->Clear()
1288   Вызывает RHICmdList.WriteGPUFence(Fence)
1289   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1292   Объявляет — void* Content = nullptr;
1293   Объявляет — int32 RowPitchInPixels = 0;
1294   Объявляет — int32 ColumnPitchInPixels = 0;
1296   Вызывает RHICmdList.MapStagingSurface(StagingTexture, Fence.GetReference(), Content, RowPitchInPixels, ColumnPitchInPixels, GPUIndex)
1298   Если (Content)
1300     Объявляет — TArray64<uint8> Array;
1301     Вызывает PostProcessTexture( SubresourceDumpDesc, Content, RowPitchInPixels, ColumnPitchInPixels, /* out */ Array)
1308     Вызывает RHICmdList.UnmapStagingSurface(StagingTexture, GPUIndex)
1310     Объявляет — bool bDumpSucceeded = DumpResourceBinaryToFile(Array.GetData(), Array.Num(), DumpFilePath);
1312     Если (!bDumpSucceeded)
1314       Вызывает UE_LOGF(LogDumpGPU, Warning, "DumpResourceBinaryToFile() to dump texture %ls failed.", TextureDebugName)
1317   Иначе
1319     Вызывает UE_LOGF(LogDumpGPU, Warning, "RHICmdList.MapStagingSurface() to dump texture %ls failed.", TextureDebugName)
```

<a id="sym-1519752"></a>

## FRDGResourceDumpContext::AddDumpTextureSubResourcePass

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1324 · function

```
void FRDGResourceDumpContext::AddDumpTextureSubResourcePass(FRDGBuilder & GraphBuilder,TArray<TSharedPtr<FJsonValue>> & InputResourceNames,TArray<TSharedPtr<FJsonValue>> & OutputResourceNames,const FRDGPass * Pass,FRDGTextureSRVDesc SubresourceDesc,bool bRegisterSubResourceToPass,bool bIsOutputResource,bool bAllowDumpBinary)
```

AST · строки 1324–1440

```
1334 Объявляет — int32 DumpTextureMode = GDumpTextureCVar.GetValueOnRenderThread();
1337 Объявляет — bool IsMemoryless = EnumHasAnyFlags(SubresourceDesc.Texture->Desc.Flags, TexCreate_Memoryless);
1339 Если (DumpTextureMode == 0 || IsMemoryless)
1341   Завершает вызов без значения
1344 Объявляет — const FRDGTextureDesc& Desc = SubresourceDesc.Texture->Desc;
1345 Объявляет — const FString UniqueResourceSubResourceName = GetUniqueSubResourceName(SubresourceDesc);
1346 Объявляет — const FTextureSubresourceDumpDesc SubresourceDumpDesc = TranslateSubresourceDumpDesc(SubresourceDesc);
1348 Если (bRegisterSubResourceToPass)
1350   Если (bIsOutputResource)
1352     Вызывает OutputResourceNames.AddUnique(MakeShareable(new FJsonValueString(UniqueResourceSubResourceName)))
1354   Иначе
1356     Вызывает InputResourceNames.AddUnique(MakeShareable(new FJsonValueString(UniqueResourceSubResourceName)))
1361 Если (!bAllowDumpBinary || DumpTextureMode != 2)
1363   Завершает вызов без значения
1366 Если (!SubresourceDumpDesc.IsDumpSupported())
1368   Завершает вызов без значения
1372 Если (IsUnsafeToDumpResource(SubresourceDumpDesc.ByteSize, 2.2f + (SubresourceDumpDesc.bPreprocessForStaging ? 1.0f : 0.0f)))
1374   Вызывает UE_LOGF(LogDumpGPU, Warning, "Not dumping %ls because of insuficient memory available for staging texture.", SubresourceDesc.Texture->Name)
1375   Завершает вызов без значения
1378 Объявляет — const FRDGViewableResource::FAccessModeState AccessModeState = SubresourceDesc.Texture->AccessModeState;
1380 Объявляет — const bool bIsExternalMode = AccessModeState.Mode == FRDGViewableResource::EAccessMode::External && !EnumHasAnyFlags(SubresourceDesc.Texture->Flags, ERDGTextureFlags::SkipTracking);
1381 Если (bIsExternalMode)
1383   Вызывает GraphBuilder.UseInternalAccessMode(SubresourceDesc.Texture)
1388 Объявляет — const FRDGPass* VersionPass = bIsOutputResource ? Pass : LastResourceVersion.FindRef(SubresourceDesc.Texture);
1389 Объявляет — FString DumpFilePath = kResourcesDir / FString::Printf(TEXT("%s.v%s.bin"), *UniqueResourceSubResourceName, *PtrToString(VersionPass));
1391 Объявляет — FDumpTexturePass* PassParameters = GraphBuilder.AllocParameters<FDumpTexturePass>();
1392 Если (SubresourceDumpDesc.bPreprocessForStaging)
1394   Если (!(SubresourceDesc.Texture->Desc.Flags & TexCreate_ShaderResource))
1396     Вызывает UE_LOGF(LogDumpGPU, Warning, "Not dumping %ls because requires copy to staging texture using compute, but is missing TexCreate_ShaderResource.", *UniqueResourceSubResourceName)
1397     Завершает вызов без значения
1400   Записывает в PassParameters->Texture значение GraphBuilder.CreateSRV(SubresourceDesc)
1402 Иначе
1404   Записывает в PassParameters->TextureAccess значение FRDGTextureAccess(SubresourceDesc.Texture, ERHIAccess::CopySrc)
1407 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("RDG DumpTexture(%s -> %s) %dx%d", SubresourceDesc.Texture->Name, *DumpFilePath, SubresourceDumpDesc.SubResourceExtent.X, SubresourceDumpDesc.SubResourceExtent.Y), PassParameters, (SubresourceDumpDesc.bPreprocessForStaging ? ERDGPassFlags::Compute : ERDGPassFlags::Copy) | ERDGPassFlags::NeverCull, [ PassParameters, this, DumpFilePath, SubresourceDesc, SubresourceDumpDesc] (FRHICommandListImmediate& RHICmdList) { this->DumpTextureSubResource( RHICmdList, SubresourceDesc.Texture->Name, SubresourceDumpDesc.bPreprocessForStaging ? nullptr : SubresourceDesc.Texture->GetRHI(), SubresourceDumpDesc.bPreprocessForStaging ? PassParameters->Texture->GetRHI() : nullptr, SubresourceDumpDesc, DumpFilePath); if (!bStream) { this->ReleaseRHIResources(RHICmdList); } this->UpdatePassProgress(); })
1433 Операция — ResourcesDumpPasses++
1436 Если (bIsExternalMode)
1438   Вызывает GraphBuilder.UseExternalAccessMode(SubresourceDesc.Texture, AccessModeState.Access, AccessModeState.Pipelines)
```

<a id="sym-1519753"></a>

## FRDGResourceDumpContext::AddDumpTextureSubResourcePass::__anonb72cc40d0602

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1417 · function

```
FRDGResourceDumpContext::AddDumpTextureSubResourcePass::__anonb72cc40d0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1417–1431

```
1413 Захват лямбды — [ PassParameters, this, DumpFilePath, SubresourceDesc, SubresourceDumpDesc]
1419 Вызывает this->DumpTextureSubResource( RHICmdList, SubresourceDesc.Texture->Name, SubresourceDumpDesc.bPreprocessForStaging ? nullptr : SubresourceDesc.Texture->GetRHI(), SubresourceDumpDesc.bPreprocessForStaging ? PassParameters->Texture->GetRHI() : nullptr, SubresourceDumpDesc, DumpFilePath)
1426 Если (!bStream)
1428   Вызывает this->ReleaseRHIResources(RHICmdList)
1430 Вызывает this->UpdatePassProgress()
```

<a id="sym-1519754"></a>

## FRDGResourceDumpContext::AddDumpTextureAllSubResourcesPasses

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1442 · function

```
void FRDGResourceDumpContext::AddDumpTextureAllSubResourcesPasses(FRDGBuilder & GraphBuilder,TArray<TSharedPtr<FJsonValue>> & InputResourceNames,TArray<TSharedPtr<FJsonValue>> & OutputResourceNames,const FRDGPass * Pass,const FRDGTextureSRVDesc & SubresourceRangeDesc,bool bRegisterSubResourceToPass,bool bIsOutputResource,bool bAllowDumpBinary)
```

AST · строки 1442–1512

```
1452 Если (SubresourceRangeDesc.Texture->Desc.IsTextureArray() && SubresourceRangeDesc.NumArraySlices != 1)
1455   Объявляет — uint32 ArraySliceStart = SubresourceRangeDesc.FirstArraySlice;
1456   Объявляет — uint32 ArraySliceCount = (SubresourceRangeDesc.NumArraySlices > 0) ? SubresourceRangeDesc.NumArraySlices : (SubresourceRangeDesc.Texture->Desc.ArraySize - SubresourceRangeDesc.FirstArraySlice);
1458   Цикл — for (uint32 ArraySlice = ArraySliceStart; ArraySlice < (ArraySliceStart + ArraySliceCount); ArraySlice++)
1460     Объявляет — FRDGTextureSRVDesc SubresourceDesc = SubresourceRangeDesc;
1461     Записывает в SubresourceDesc.FirstArraySlice значение ArraySlice
1462     Записывает в SubresourceDesc.NumArraySlices значение 1
1463     Записывает в SubresourceDesc.DimensionOverride значение ETextureDimension::Texture2D
1465     Вызывает AddDumpTextureAllSubResourcesPasses( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, SubresourceDesc, bRegisterSubResourceToPass, bIsOutputResource, bAllowDumpBinary)
1476 Иначе
1476   Если (SubresourceRangeDesc.Format == PF_X24_G8)
1479     Вызывает AddDumpTextureSubResourcePass( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, SubresourceRangeDesc, bRegisterSubResourceToPass, bIsOutputResource, bAllowDumpBinary)
1489   Иначе
1491     Цикл — for (int32 MipLevel = SubresourceRangeDesc.MipLevel; MipLevel < (SubresourceRangeDesc.MipLevel + SubresourceRangeDesc.NumMipLevels); MipLevel++)
1493       Объявляет — FRDGTextureSRVDesc SubresourceDesc = SubresourceRangeDesc;
1494       Записывает в SubresourceDesc.MipLevel значение MipLevel
1495       Записывает в SubresourceDesc.NumMipLevels значение 1
1496       Если (SubresourceRangeDesc.Texture->Desc.IsTextureArray())
1498         Записывает в SubresourceDesc.DimensionOverride значение ETextureDimension::Texture2D
1501       Вызывает AddDumpTextureSubResourcePass( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, SubresourceDesc, bRegisterSubResourceToPass, bIsOutputResource, bAllowDumpBinary)
```

<a id="sym-1519755"></a>

## FRDGResourceDumpContext::AddDumpTexturePasses

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1514 · function

```
void FRDGResourceDumpContext::AddDumpTexturePasses(FRDGBuilder & GraphBuilder,TArray<TSharedPtr<FJsonValue>> & InputResourceNames,TArray<TSharedPtr<FJsonValue>> & OutputResourceNames,const FRDGPass * Pass,const FRDGTextureSRVDesc & SubresourceRangeDesc,bool bIsOutputResource)
```

AST · строки 1514–1607

```
1522 Если (!IsDumpingResource(SubresourceRangeDesc.Texture->Name, Pass))
1524   Завершает вызов без значения
1527 Объявляет — bool bAllowDumpBinary = true;
1528 Если (!HasResourceEverBeenDumped(SubresourceRangeDesc.Texture))
1530   Вызывает RegisterResourceAsDumped(SubresourceRangeDesc.Texture, /* LastModifyingPass = */ bIsOutputResource ? Pass : nullptr)
1534   Объявляет — const FString UniqueResourceName = GetUniqueResourceName(SubresourceRangeDesc.Texture);
1535   Объявляет — TSharedPtr<FJsonObject> JsonObject = ToJson(UniqueResourceName, SubresourceRangeDesc.Texture->Name, SubresourceRangeDesc.Texture->Desc);
1536   Вызывает DumpJsonToFile(JsonObject, FString(FRDGResourceDumpContext::kBaseDir) / TEXT("ResourceDescs.json"), FILEWRITE_Append)
1540   Если (!bIsOutputResource)
1543     Если (IsStencilFormat(SubresourceRangeDesc.Texture->Desc.Format))
1545       Вызывает AddDumpTextureAllSubResourcesPasses( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, FRDGTextureSRVDesc::CreateWithPixelFormat(SubresourceRangeDesc.Texture, PF_X24_G8), /* bRegisterSubResourceToPass = */ false, bIsOutputResource, /* bAllowDumpBinary = */ true)
1557     Вызывает AddDumpTextureAllSubResourcesPasses( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, FRDGTextureSRVDesc::Create(SubresourceRangeDesc.Texture), /* bRegisterSubResourceToPass = */ false, bIsOutputResource, /* bAllowDumpBinary = */ true)
1568     Возвращает AddDumpTextureAllSubResourcesPasses( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, SubresourceRangeDesc, /* bRegisterSubResourceToPass = */ true, bIsOutputResource, /* bAllowDumpBinary = */ false)
1579 Иначе
1579   Если (bIsOutputResource)
1581     Вызывает UpdateResourceLastModifyingPass(SubresourceRangeDesc.Texture, Pass)
1583   Иначе
1585     Если (GDumpGPURedumpInputs.GetValueOnRenderThread() != 0)
1589       Вызывает UpdateResourceLastModifyingPass(SubresourceRangeDesc.Texture, Pass)
1591     Иначе
1594       Записывает в bAllowDumpBinary значение false
1598 Возвращает AddDumpTextureAllSubResourcesPasses( GraphBuilder, InputResourceNames, OutputResourceNames, Pass, SubresourceRangeDesc, /* bRegisterSubResourceToPass = */ true, bIsOutputResource, bAllowDumpBinary)
```

<a id="sym-1519756"></a>

## FRDGResourceDumpContext::AddDumpBufferPass

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1609 · function

```
void FRDGResourceDumpContext::AddDumpBufferPass(FRDGBuilder & GraphBuilder,TArray<TSharedPtr<FJsonValue>> & InputResourceNames,TArray<TSharedPtr<FJsonValue>> & OutputResourceNames,const FRDGPass * Pass,FRDGBuffer * Buffer,bool bIsOutputResource)
```

AST · строки 1609–1826

```
1617 Если (!IsDumpingResource(Buffer->Name, Pass))
1619   Завершает вызов без значения
1622 Объявляет — int32 DumpBufferMode = GDumpBufferCVar.GetValueOnRenderThread();
1624 Если (DumpBufferMode == 0)
1626   Завершает вызов без значения
1629 Объявляет — FString UniqueResourceName = GetUniqueResourceName(Buffer);
1631 Если (bIsOutputResource)
1633   Вызывает OutputResourceNames.AddUnique(MakeShareable(new FJsonValueString(UniqueResourceName)))
1635 Иначе
1637   Вызывает InputResourceNames.AddUnique(MakeShareable(new FJsonValueString(UniqueResourceName)))
1640 Объявляет — const FRDGBufferDesc& Desc = Buffer->Desc;
1641 Объявляет — uint32 ByteSize = Desc.GetSize();
1642 Объявляет — uint32 ReservedSize = 0;
1647 Если (EnumHasAnyFlags(Desc.Usage, EBufferUsageFlags::ReservedResource))
1649   Записывает в ReservedSize значение ByteSize
1652   Записывает в ByteSize значение static_cast<uint32>(Buffer->GetCommittedSize())
1655 Объявляет — bool bDumpResourceInfos = false;
1656 Объявляет — bool bDumpResourceBinary = bIsOutputResource;
1658 Если (!HasResourceEverBeenDumped(Buffer))
1661   Записывает в bDumpResourceInfos значение true
1664   Если (!bIsOutputResource)
1666     Записывает в bDumpResourceBinary значение true
1669   Вызывает RegisterResourceAsDumped(Buffer, bIsOutputResource ? Pass : nullptr)
1671 Иначе
1671   Если (bIsOutputResource)
1673     Вызывает UpdateResourceLastModifyingPass(Buffer, Pass)
1678 Если (bDumpResourceInfos)
1680   Объявляет — TSharedPtr<FJsonObject> JsonObject = ToJson(UniqueResourceName, Buffer->Name, Desc, ByteSize, ReservedSize);
1681   Вызывает DumpJsonToFile(JsonObject, FString(FRDGResourceDumpContext::kBaseDir) / TEXT("ResourceDescs.json"), FILEWRITE_Append)
1683   Если (Desc.Metadata && DumpBufferMode == 2)
1685     Вызывает Dump(Desc.Metadata)
1690 Если (bDumpResourceBinary && DumpBufferMode == 2)
1692   Если (ByteSize == 0)
1695     Завершает вызов без значения
1698   Объявляет — const uint32 StagingResourceByteSize = bStream ? ByteSize : FMath::Min(ByteSize, GDumpMaxStagingSize.GetValueOnRenderThread() * 1024U * 1024U);
1700   Объявляет — FString DumpFilePath = kResourcesDir / FString::Printf(TEXT("%s.v%s.bin"), *UniqueResourceName, *PtrToString(bIsOutputResource ? Pass : nullptr));
1702   Если (IsUnsafeToDumpResource(StagingResourceByteSize, 1.2f))
1704     Вызывает UE_LOGF(LogDumpGPU, Warning, "Not dumping %ls because of insuficient memory available for staging buffer.", *DumpFilePath)
1705     Завершает вызов без значения
1709   Если (EnumHasAnyFlags(Buffer->Flags, ERDGBufferFlags::SkipTracking))
1711     Вызывает UE_LOGF(LogDumpGPU, Warning, "Not dumping %ls because has ERDGBufferFlags::SkipTracking.", Buffer->Name)
1712     Завершает вызов без значения
1715   Объявляет — const FRDGViewableResource::FAccessModeState AccessModeState = Buffer->AccessModeState;
1717   Если (AccessModeState.Mode == FRDGViewableResource::EAccessMode::External)
1719     Вызывает GraphBuilder.UseInternalAccessMode(Buffer)
1722   Объявляет — FDumpBufferPass* PassParameters = GraphBuilder.AllocParameters<FDumpBufferPass>();
1723   Записывает в PassParameters->Buffer значение Buffer
1725   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("RDG DumpBuffer(%s -> %s)", Buffer->Name, *DumpFilePath), PassParameters, ERDGPassFlags::Readback, [this, DumpFilePath, Buffer, ByteSize, StagingResourceByteSize](FRHICommandListImmediate& RHICmdList) { check(IsInRenderingThread()); if (bStream) { check(ByteSize == StagingResourceByteSize); FStagingBufferPoolEntry& StagingBufferPoolEntry = ReuseStagingBuffer(RHICmdList, StagingResourceByteSize); StagingBufferPoolEntry.DumpFilePath = DumpFilePath; // Transfer memory GPU -> CPU { FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands); RHICmdList.CopyToStagingBuffer(Buffer->GetRHI(), StagingBufferPoolEntry.StagingBuffer, /* Offset = */ 0, ByteSize); RHICmdList.WriteGPUFence(StagingBufferPoolEntry.WriteToResourceComplete); } } else // if (!bStream) { FStagingBufferRHIRef StagingBuffer; FGPUFenceRHIRef Fence; { FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands); StagingBuffer = RHICreateStagingBuffer(); StagingBuffer->DisableLifetimeExtension(); Fence = RHICreateGPUFence(GDumpGPUBufferFenceName); } TUniquePtr<FArchive> Ar; if (bEnableDiskWrite) { FString FullPath = GetDumpFullPath(DumpFilePath); FFileWriteCtx WriteCtx(this, ETimingBucket::ResourceBinaryFileWrite, /* ByteSize = */ 0); Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FullPath, /* WriteFlags = */ 0)); } for (uint32 Offset = 0; Offset < ByteSize; Offset += StagingResourceByteSize) { uint32 CopyByteSize = FMath::Min(StagingResourceByteSize, ByteSize - Offset); // Transfer memory GPU -> CPU { FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands); RHICmdList.CopyToStagingBuffer(Buffer->GetRHI(), StagingBuffer, Offset, CopyByteSize); } // Submit to GPU and wait for completion. { FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::GPUWait); Fence->Clear(); RHICmdList.WriteGPUFence(Fence); RHICmdList.SubmitAndBlockUntilGPUIdle(); } void* Content = RHICmdList.LockStagingBuffer(StagingBuffer, Fence.GetReference(), 0, CopyByteSize); if (Content) { if (Ar) { FFileWriteCtx WriteCtx(this, ETimingBucket::ResourceBinaryFileWrite, CopyByteSize, /* OpenedFiles = */ 0); Ar->Serialize((void*)Content, CopyByteSize); Ar->Flush(); } RHICmdList.UnlockStagingBuffer(StagingBuffer); } else { UE_LOGF(LogDumpGPU, Warning, "RHICmdList.LockStagingBuffer() to dump buffer %ls failed.", Buffer->Name); break; } } if (Ar) { FFileWriteCtx WriteCtx(this, ETimingBucket::ResourceBinaryFileWrite, /* ByteSize = */ 0, /* OpenedFiles = */ 0); // Always explicitly close to catch errors from flush/close Ar->Close(); Ar = nullptr; } StagingBuffer = nullptr; Fence = nullptr; this->ReleaseRHIResources(RHICmdList); } // if (!bStream) this->UpdatePassProgress(); })
1819   Если (AccessModeState.Mode == FRDGViewableResource::EAccessMode::External)
1821     Вызывает GraphBuilder.UseExternalAccessMode(Buffer, AccessModeState.Access, AccessModeState.Pipelines)
1824   Операция — ResourcesDumpPasses++
```

<a id="sym-1519757"></a>

## FRDGResourceDumpContext::AddDumpBufferPass::__anonb72cc40d0702

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1730 · function

```
FRDGResourceDumpContext::AddDumpBufferPass::__anonb72cc40d0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1730–1817

```
1729 Захват лямбды — [this, DumpFilePath, Buffer, ByteSize, StagingResourceByteSize]
1731 Вызывает check(IsInRenderingThread())
1732 Если (bStream)
1734   Вызывает check(ByteSize == StagingResourceByteSize)
1736   Объявляет — FStagingBufferPoolEntry& StagingBufferPoolEntry = ReuseStagingBuffer(RHICmdList, StagingResourceByteSize);
1737   Записывает в StagingBufferPoolEntry.DumpFilePath значение DumpFilePath
1741   Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands);
1742   Вызывает RHICmdList.CopyToStagingBuffer(Buffer->GetRHI(), StagingBufferPoolEntry.StagingBuffer, /* Offset = */ 0, ByteSize)
1743   Вызывает RHICmdList.WriteGPUFence(StagingBufferPoolEntry.WriteToResourceComplete)
1746 Иначе
1748   Объявляет — FStagingBufferRHIRef StagingBuffer;
1749   Объявляет — FGPUFenceRHIRef Fence;
1751   Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands);
1752   Записывает в StagingBuffer значение RHICreateStagingBuffer()
1753   Вызывает StagingBuffer->DisableLifetimeExtension()
1755   Записывает в Fence значение RHICreateGPUFence(GDumpGPUBufferFenceName)
1758   Объявляет — TUniquePtr<FArchive> Ar;
1759   Если (bEnableDiskWrite)
1761     Объявляет — FString FullPath = GetDumpFullPath(DumpFilePath);
1762     Объявляет — FFileWriteCtx WriteCtx(this, ETimingBucket::ResourceBinaryFileWrite, /* ByteSize = */ 0);
1764     Записывает в Ar значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FullPath, /* WriteFlags = */ 0))
1767   Цикл — for (uint32 Offset = 0; Offset < ByteSize; Offset += StagingResourceByteSize)
1769     Объявляет — uint32 CopyByteSize = FMath::Min(StagingResourceByteSize, ByteSize - Offset);
1773     Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::RHIReadbackCommands);
1774     Вызывает RHICmdList.CopyToStagingBuffer(Buffer->GetRHI(), StagingBuffer, Offset, CopyByteSize)
1779     Объявляет — FTimeBucketMeasure TimeBucketMeasure(this, ETimingBucket::GPUWait);
1780     Вызывает Fence->Clear()
1781     Вызывает RHICmdList.WriteGPUFence(Fence)
1782     Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1785     Объявляет — void* Content = RHICmdList.LockStagingBuffer(StagingBuffer, Fence.GetReference(), 0, CopyByteSize);
1786     Если (Content)
1788       Если (Ar)
1790         Объявляет — FFileWriteCtx WriteCtx(this, ETimingBucket::ResourceBinaryFileWrite, CopyByteSize, /* OpenedFiles = */ 0);
1791         Вызывает Ar->Serialize((void*)Content, CopyByteSize)
1792         Вызывает Ar->Flush()
1794       Вызывает RHICmdList.UnlockStagingBuffer(StagingBuffer)
1796     Иначе
1798       Вызывает UE_LOGF(LogDumpGPU, Warning, "RHICmdList.LockStagingBuffer() to dump buffer %ls failed.", Buffer->Name)
1799       Выходит из ближайшего цикла или switch — break;
1803   Если (Ar)
1805     Объявляет — FFileWriteCtx WriteCtx(this, ETimingBucket::ResourceBinaryFileWrite, /* ByteSize = */ 0, /* OpenedFiles = */ 0);
1807     Вызывает Ar->Close()
1808     Записывает в Ar значение nullptr
1811   Записывает в StagingBuffer значение nullptr
1812   Записывает в Fence значение nullptr
1813   Вызывает this->ReleaseRHIResources(RHICmdList)
1816 Вызывает this->UpdatePassProgress()
```

<a id="sym-1519758"></a>

## FRDGResourceDumpContext::WaitDiskWriteAndReset

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1828 · function

```
void FRDGResourceDumpContext::WaitDiskWriteAndReset(FStagingPoolEntry * Entry)
```

AST · строки 1828–1839

```
1830 Вызывает check(Entry->Status == FStagingResourceStatus::WritingToDisk || Entry->Status == FStagingResourceStatus::WritingToDiskComplete)
1831 Вызывает check(Entry->WriteToDiskComplete)
1833 Вызывает Entry->WriteToDiskComplete->Wait()
1834 Вызывает FPlatformProcess::ReturnSynchEventToPool(Entry->WriteToDiskComplete)
1835 Записывает в Entry->WriteToDiskComplete значение nullptr
1837 Вызывает check(Entry->Status == FStagingResourceStatus::WritingToDiskComplete)
1838 Записывает в Entry->Status значение FStagingResourceStatus::Unused
```

<a id="sym-1519759"></a>

## FRDGResourceDumpContext::LandCompletedResources

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1841 · function

```
void FRDGResourceDumpContext::LandCompletedResources(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1841–1934

```
1843 Вызывает check(IsInRenderingThread())
1844 Вызывает check(bStream)
1845 Перебор — for (TUniquePtr<FStagingTexturePoolEntry>& Entry : StagingTexturePool)
1847   Если (Entry->Status == FStagingResourceStatus::Rendering)
1851     Объявляет — void* Content = nullptr;
1852     Объявляет — int32 RowPitchInPixels = 0;
1853     Объявляет — int32 ColumnPitchInPixels = 0;
1855     Вызывает RHICmdList.MapStagingSurface(Entry->Texture, Entry->WriteToResourceComplete.GetReference(), Content, RowPitchInPixels, ColumnPitchInPixels, Entry->GPUIndex)
1857     Если (!Content)
1861     Иначе
1863       Вызывает check(Entry->WriteToDiskComplete == nullptr)
1864       Записывает в Entry->WriteToDiskComplete значение FPlatformProcess::GetSynchEventFromPool(true)
1865       Записывает в Entry->Status значение FStagingResourceStatus::WritingToDisk
1867       Объявляет — FStagingTexturePoolEntry* Staging = Entry.Get();
1869       Вызывает KickOffAsyncTask([this, Staging, Content, RowPitchInPixels, ColumnPitchInPixels](){ check(Staging->WriteToDiskComplete); check(Staging->Status == FStagingResourceStatus::WritingToDisk); TArray64<uint8> Array; this->PostProcessTexture( Staging->SubresourceDumpDesc, Content, RowPitchInPixels, ColumnPitchInPixels, /* out */ Array); this->DumpResourceBinaryToFile(Array.GetData(), Array.Num(), Staging->DumpFilePath); Staging->Status = FStagingResourceStatus::WritingToDiskComplete; Staging->WriteToDiskComplete->Trigger(); })
1888   Иначе
1888     Если (Entry->Status == FStagingResourceStatus::WritingToDiskComplete)
1890       Вызывает WaitDiskWriteAndReset(Entry.Get())
1892       Вызывает RHICmdList.UnmapStagingSurface(Entry->Texture, Entry->GPUIndex)
1893       Вызывает RHICmdList.Transition(FRHITransitionInfo(Entry->Texture, ERHIAccess::CPURead, ERHIAccess::CopyDest))
1897 Перебор — for (TUniquePtr<FStagingBufferPoolEntry>& Entry : StagingBufferPool)
1899   Если (Entry->Status == FStagingResourceStatus::Rendering)
1902     Объявляет — void* Content = RHICmdList.LockStagingBuffer(Entry->StagingBuffer, Entry->WriteToResourceComplete.GetReference(), 0, Entry->ByteSize);
1903     Если (!Content)
1907     Иначе
1909       Вызывает check(Entry->WriteToDiskComplete == nullptr)
1910       Записывает в Entry->WriteToDiskComplete значение FPlatformProcess::GetSynchEventFromPool(true)
1911       Записывает в Entry->Status значение FStagingResourceStatus::WritingToDisk
1913       Объявляет — FStagingBufferPoolEntry* Staging = Entry.Get();
1915       Вызывает KickOffAsyncTask([this, Staging, Content]() { check(Staging->WriteToDiskComplete); check(Staging->Status == FStagingResourceStatus::WritingToDisk); this->DumpResourceBinaryToFile(static_cast<const uint8*>(Content), Staging->ByteSize, Staging->DumpFilePath); Staging->Status = FStagingResourceStatus::WritingToDiskComplete; Staging->WriteToDiskComplete->Trigger(); })
1926   Иначе
1926     Если (Entry->Status == FStagingResourceStatus::WritingToDiskComplete)
1928       Вызывает WaitDiskWriteAndReset(Entry.Get())
1930       Вызывает RHICmdList.UnlockStagingBuffer(Entry->StagingBuffer)
1931       Записывает в Entry->Status значение FStagingResourceStatus::Unused
```

<a id="sym-1519760"></a>

## FRDGResourceDumpContext::LandCompletedResources::__anonb72cc40d0802

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1869 · function

```
FRDGResourceDumpContext::LandCompletedResources::__anonb72cc40d0802()
```

Лямбда AST · строки 1869–1885

```
1869 Захват лямбды — [this, Staging, Content, RowPitchInPixels, ColumnPitchInPixels]
1870 Вызывает check(Staging->WriteToDiskComplete)
1871 Вызывает check(Staging->Status == FStagingResourceStatus::WritingToDisk)
1873 Объявляет — TArray64<uint8> Array;
1874 Вызывает this->PostProcessTexture( Staging->SubresourceDumpDesc, Content, RowPitchInPixels, ColumnPitchInPixels, /* out */ Array)
1881 Вызывает this->DumpResourceBinaryToFile(Array.GetData(), Array.Num(), Staging->DumpFilePath)
1883 Записывает в Staging->Status значение FStagingResourceStatus::WritingToDiskComplete
1884 Вызывает Staging->WriteToDiskComplete->Trigger()
```

<a id="sym-1519761"></a>

## FRDGResourceDumpContext::LandCompletedResources::__anonb72cc40d0902

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1915 · function

```
FRDGResourceDumpContext::LandCompletedResources::__anonb72cc40d0902()
```

Лямбда AST · строки 1915–1923

```
1915 Захват лямбды — [this, Staging, Content]
1916 Вызывает check(Staging->WriteToDiskComplete)
1917 Вызывает check(Staging->Status == FStagingResourceStatus::WritingToDisk)
1919 Вызывает this->DumpResourceBinaryToFile(static_cast<const uint8*>(Content), Staging->ByteSize, Staging->DumpFilePath)
1921 Записывает в Staging->Status значение FStagingResourceStatus::WritingToDiskComplete
1922 Вызывает Staging->WriteToDiskComplete->Trigger()
```

<a id="sym-1519762"></a>

## FRDGResourceDumpContext::WaitAndReleaseStagingResources

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1936 · function

```
void FRDGResourceDumpContext::WaitAndReleaseStagingResources(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1936–1977

```
1938 Вызывает check(IsInRenderingThread())
1939 Вызывает check(bStream)
1941 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1943 Вызывает LandCompletedResources(RHICmdList)
1945 Перебор — for (TUniquePtr<FStagingTexturePoolEntry>& Entry : StagingTexturePool)
1947   Если (Entry->Status == FStagingResourceStatus::WritingToDisk || Entry->Status == FStagingResourceStatus::WritingToDiskComplete)
1949     Вызывает WaitDiskWriteAndReset(Entry.Get())
1951     Вызывает RHICmdList.UnmapStagingSurface(Entry->Texture, Entry->GPUIndex)
1954   Вызывает check(Entry->WriteToDiskComplete == nullptr)
1955   Вызывает check(Entry->Status == FStagingResourceStatus::Unused || Entry->Status == FStagingResourceStatus::RenderingIntermediaryOnly)
1958 Перебор — for (TUniquePtr<FStagingBufferPoolEntry>& Entry : StagingBufferPool)
1960   Если (Entry->Status == FStagingResourceStatus::WritingToDisk || Entry->Status == FStagingResourceStatus::WritingToDiskComplete)
1962     Вызывает WaitDiskWriteAndReset(Entry.Get())
1964     Вызывает RHICmdList.UnlockStagingBuffer(Entry->StagingBuffer)
1967   Вызывает check(Entry->WriteToDiskComplete == nullptr)
1968   Вызывает check(Entry->Status == FStagingResourceStatus::Unused)
1971 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1974 Вызывает StagingTexturePool.Reset()
1975 Вызывает StagingBufferPool.Reset()
1976 Вызывает ReleaseRHIResources(RHICmdList)
```

<a id="sym-1519763"></a>

## FRDGResourceDumpContext::IsDumpingPass

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 1980 · function

```
bool FRDGResourceDumpContext::IsDumpingPass(const FRDGPass * Pass)
```

AST · строки 1980–2019

```
1982 Объявляет — FString RootWildcardString = GDumpGPURootCVar.GetValueOnRenderThread();
1983 Объявляет — FWildcardString WildcardRootFilter(RootWildcardString);
1985 Объявляет — bool bDumpPass = (RootWildcardString == TEXT("*"));
1987 Если (!bDumpPass)
1989   Записывает в bDumpPass значение WildcardRootFilter.IsMatch(Pass->GetEventName().GetTCHAR())
1992 Объявляет — FString PassPath = Pass->GetEventName().GetTCHAR();
1994 Ветка препроцессора — #if RDG_EVENTS
1995   Цикл — for (FRDGScope const* ParentScope = Pass->GetScope(); ParentScope; ParentScope = ParentScope->Parent)
1997     Если (FRDGScope_RHI const* RHIScope = ParentScope->Get<FRDGScope_RHI>())
1999       Объявляет — FRHIBreadcrumb::FBuffer Buffer;
2000       Обновляет bDumpPass операцией |= с WildcardRootFilter.IsMatch(RHIScope->GetTCHAR(Buffer))
2001       Записывает в PassPath значение RHIScope->GetTCHAR(Buffer) / PassPath
2006 Если (!UnifiedPassResourceFilter.IsEmpty())
2008   Объявляет — bool bPathPassAllowed = false;
2010   Перебор — for (const FUnifiedPassResourceFilter& Filter : UnifiedPassResourceFilter)
2012     Объявляет — FWildcardString WildcardPassPathFilter(Filter.PassPattern);
2013     Обновляет bPathPassAllowed операцией |= с WildcardPassPathFilter.IsMatch(*PassPath)
2015   Обновляет bDumpPass операцией &= с bPathPassAllowed
2018 Возвращает bDumpPass
```

<a id="sym-1519764"></a>

## FRDGResourceDumpContext::IsDumpingResource

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2021 · function

```
bool FRDGResourceDumpContext::IsDumpingResource(const TCHAR * ResourceName,const FRDGPass * Pass) const
```

AST · строки 2021–2038

```
2023 Если (UnifiedPassResourceFilter.IsEmpty())
2025   Возвращает true
2028 Объявляет — FString PassName = Pass->GetEventName().GetTCHAR();
2029 Перебор — for (const FUnifiedPassResourceFilter& Filter : UnifiedPassResourceFilter)
2031   Если (Filter.PassPattern.IsMatch(PassName) && Filter.ResourcePattern.IsMatch(ResourceName))
2033     Возвращает true
2037 Возвращает false
```

<a id="sym-1519765"></a>

## FRDGResourceDumpContext::OnCrash

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2040 · function

```
void FRDGResourceDumpContext::OnCrash()
```

AST · строки 2040–2048

```
2042 Если (GLog)
2044   Вызывает GLog->Panic()
2046 Вызывает DumpStatusToFile(TEXT("crash"))
2047 Вызывает FGenericCrashContext::DumpLog(DumpingDirectoryPath / FRDGResourceDumpContext::kBaseDir)
```

<a id="sym-1519766"></a>

## FRDGResourceDumpContext::Start

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2050 · prototype

```
void FRDGResourceDumpContext::Start()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519769)

<a id="sym-1519767"></a>

## FRDGResourceDumpContext::Finish

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2051 · prototype

```
void FRDGResourceDumpContext::Finish()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519773)

<a id="sym-1519768"></a>

## FRDGBuilder::BeginResourceDump

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2062 · function

```
FString FRDGBuilder::BeginResourceDump(const TCHAR * Cmd,const TCHAR * Context)
```

AST · строки 2062–2235

```
2064 Вызывает check(IsInGameThread())
2066 Если (Cmd == nullptr)
2068   Записывает в Cmd значение TEXT("")
2070 Если (Context == nullptr)
2072   Записывает в Context значение TEXT("")
2074 Если (GRDGResourceDumpContext_GameThread || GNextRDGResourceDumpContext)
2076   Возвращает FString()
2079 Объявляет — TArray<FString> Tokens;
2080 Объявляет — TArray<FString> Switches;
2081 Объявляет — TMap<FString, FString> Parameters;
2083 Объявляет — const TCHAR* LocalCmd = Cmd;
2085 Объявляет — FString NextToken;
2086 Цикл с условием — while (FParse::Token(LocalCmd, NextToken, false))
2088   Если (**NextToken == TCHAR('-'))
2090     Вызывает Switches.Add(NextToken.Mid(1))
2092   Иначе
2094     Вызывает Tokens.Add(NextToken)
2098 Цикл — for (int32 SwitchIdx = Switches.Num() - 1; SwitchIdx >= 0; --SwitchIdx)
2100   Объявляет — FString& Switch = Switches[SwitchIdx];
2101   Объявляет — TArray<FString> SplitSwitch;
2105   Объявляет — int32 AssignmentIndex = 0;
2106   Если (Switch.FindChar(TEXT('='), AssignmentIndex))
2108     Вызывает Parameters.Add(Switch.Left(AssignmentIndex), Switch.RightChop(AssignmentIndex + 1).TrimQuotes())
2109     Вызывает Switches.RemoveAt(SwitchIdx)
2114 Объявляет — FRDGResourceDumpContext* NewResourceDumpContext;
2115 Записывает в NewResourceDumpContext значение new FRDGResourceDumpContext
2117 Записывает в NewResourceDumpContext->Time значение FDateTime::Now()
2119 Объявляет — FString CVarDirectoryPath = GDumpGPUDirectoryCVar.GetValueOnGameThread();
2120 Объявляет — FString EnvDirectoryPath = FPlatformMisc::GetEnvironmentVariable(TEXT("UE-DumpGPUPath"));
2122 Объявляет — FString DirectoryPath;
2123 Если (!CVarDirectoryPath.IsEmpty())
2125   Записывает в DirectoryPath значение CVarDirectoryPath
2127 Иначе
2127   Если (!EnvDirectoryPath.IsEmpty())
2129     Записывает в DirectoryPath значение EnvDirectoryPath
2131   Иначе
2133     Записывает в DirectoryPath значение FPaths::ProjectSavedDir() / TEXT("GPUDumps/")
2135 Записывает в NewResourceDumpContext->DumpingDirectoryPath значение DirectoryPath / FApp::GetProjectName() + TEXT("-") + FPlatformProperties::PlatformName() + TEXT("-") + NewResourceDumpContext->Time.ToString() + TEXT("/")
2139 Если (Parameters.Contains(TEXT("path")))
2141   Записывает в NewResourceDumpContext->DumpingDirectoryPath значение Parameters[TEXT("path")]
2144 Если (Parameters.Contains(TEXT("unified_filter")))
2147   Объявляет — TArray<FString> RawFilters;
2148   Вызывает Parameters[TEXT("unified_filter")].ParseIntoArray(RawFilters, TEXT("|"))
2150   Перебор — for (const FString& RawFilter : RawFilters)
2152     Объявляет — FString PassStr, ResourceStr;
2154     Если (RawFilter.Split(TEXT("@"), &PassStr, &ResourceStr))
2156       Вызывает NewResourceDumpContext->UnifiedPassResourceFilter.Emplace(PassStr, ResourceStr)
2158     Иначе
2160       Вызывает UE_LOGF(LogDumpGPU, Warning, "Invalid unified filter format: %ls. Expected Pass@Resource", *RawFilter)
2165 Записывает в NewResourceDumpContext->bStream значение GDumpGPUStream.GetValueOnGameThread() != 0
2166 Записывает в NewResourceDumpContext->bEnableDiskWrite значение GDumpTestEnableDiskWrite.GetValueOnGameThread() != 0
2167 Записывает в NewResourceDumpContext->DeltaTime значение FApp::GetDeltaTime()
2168 Записывает в NewResourceDumpContext->FrameCount значение FMath::Max(GDumpGPUFrameCount.GetValueOnGameThread(), 1)
2169 Записывает в NewResourceDumpContext->Context значение Context
2171 Если (Switches.Contains(TEXT("upload")))
2173   Если (!IDumpGPUUploadServiceProvider::GProvider || !NewResourceDumpContext->bEnableDiskWrite)
2175     Вызывает UE_LOGF(LogDumpGPU, Warning, "DumpGPU upload services are not set up.")
2177   Иначе
2177     Если (GDumpGPUUploadCVar.GetValueOnGameThread() == 0)
2179       Вызывает UE_LOGF(LogDumpGPU, Warning, "DumpGPU upload services are not available because r.DumpGPU.Upload=0.")
2181     Иначе
2183       Записывает в NewResourceDumpContext->bUpload значение true
2188 Если (Switches.Contains(TEXT("oneframe")))
2190   Записывает в NewResourceDumpContext->FrameCount значение 1
2193 Если (NewResourceDumpContext->bUpload)
2195   Если (GDumpGPUUploadCompressResources.GetValueOnGameThread() == 1)
2197     Записывает в NewResourceDumpContext->UploadResourceCompressionName значение NAME_Zlib
2199   Иначе
2199     Если (GDumpGPUUploadCompressResources.GetValueOnGameThread() == 2)
2201       Записывает в NewResourceDumpContext->UploadResourceCompressionName значение NAME_Gzip
2205 Записывает в NewResourceDumpContext->bShowInExplore значение NewResourceDumpContext->bEnableDiskWrite && GDumpExploreCVar.GetValueOnGameThread() != 0 && !NewResourceDumpContext->bUpload
2208 Если (Switches.Contains(TEXT("noexplorer")))
2210   Записывает в NewResourceDumpContext->bShowInExplore значение false
2213 Вызывает check(GNextRDGResourceDumpContext == nullptr)
2214 Записывает в GNextRDGResourceDumpContext значение NewResourceDumpContext
2215 Если (GDumpGPUDelay.GetValueOnGameThread() > 0.0f)
2217   Записывает в GNextDumpingRemainingTime значение GDumpGPUDelay.GetValueOnGameThread()
2218   Вызывает UE_LOGF(LogDumpGPU, Display, "DumpGPU to %ls armed for %d frames starting in %f seconds.", *NewResourceDumpContext->DumpingDirectoryPath, NewResourceDumpContext->FrameCount, GNextDumpingRemainingTime)
2220 Иначе
2220   Если (GDumpGPUFrameDelay.GetValueOnGameThread() > 0)
2222     Записывает в GNextDumpingRemaingFrames значение GDumpGPUFrameDelay.GetValueOnGameThread()
2223     Вызывает UE_LOGF(LogDumpGPU, Display, "DumpGPU to %ls armed for %d frames starting in %d frames.", *NewResourceDumpContext->DumpingDirectoryPath, NewResourceDumpContext->FrameCount, GNextDumpingRemaingFrames)
2225   Иначе
2227     Вызывает UE_LOGF(LogDumpGPU, Display, "Dump to %ls armed for %d frames starting next frame.", *NewResourceDumpContext->DumpingDirectoryPath, NewResourceDumpContext->FrameCount)
2230 Если (NewResourceDumpContext->bEnableDiskWrite)
2232   Возвращает NewResourceDumpContext->DumpingDirectoryPath
2234 Возвращает FString()
```

<a id="sym-1519769"></a>

## FRDGResourceDumpContext::Start

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2237 · function

```
void FRDGResourceDumpContext::Start()
```

AST · строки 2237–2385

```
2239 Вызывает check(IsInGameThread())
2240 Вызывает check(GNextRDGResourceDumpContext == this)
2244 Вызывает FThreadHeartBeat::Get().SuspendHeartBeat(true)
2245 Вызывает SuspendRenderThreadTimeout()
2247 Вызывает UE_LOGF(LogDumpGPU, Display, "DumpGPU to %ls starting this frame", *DumpingDirectoryPath)
2248 Записывает в MemoryConstants значение FPlatformMemory::GetConstants()
2249 Записывает в MemoryStats значение FPlatformMemory::GetStats()
2251 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
2252 Если (bEnableDiskWrite)
2254   Если (!PlatformFile.DirectoryExists(*DumpingDirectoryPath))
2256     Вызывает PlatformFile.CreateDirectoryTree(*DumpingDirectoryPath)
2258   Вызывает PlatformFile.CreateDirectoryTree(*(DumpingDirectoryPath / FRDGResourceDumpContext::kBaseDir))
2259   Вызывает PlatformFile.CreateDirectoryTree(*(DumpingDirectoryPath / FRDGResourceDumpContext::kResourcesDir))
2261   Вызывает DumpStringToFile(TEXT(""), FString(FRDGResourceDumpContext::kBaseDir) / TEXT("Passes.json"))
2262   Вызывает DumpStringToFile(TEXT(""), FString(FRDGResourceDumpContext::kBaseDir) / TEXT("ResourceDescs.json"))
2263   Вызывает DumpStringToFile(TEXT(""), FString(FRDGResourceDumpContext::kBaseDir) / TEXT("PassDrawCounts.json"))
2268 Вызывает DumpStatusToFile(TEXT("dumping"))
2269 Вызывает FCoreDelegates::OnShutdownAfterError.AddRaw(this, &FRDGResourceDumpContext::OnCrash)
2273 Если (bEnableDiskWrite)
2275   Вызывает GetDumpParameters().DumpServiceParametersFile()
2278 Если (GDumpGPUFixedTickRate.GetValueOnGameThread() > 0.0f && !FApp::UseFixedTimeStep())
2280   Записывает в bOverrideFixedDeltaTime значение true
2281   Записывает в PreviousFixedDeltaTime значение FApp::GetFixedDeltaTime()
2283   Вызывает FApp::SetFixedDeltaTime(1.0f / GDumpGPUFixedTickRate.GetValueOnGameThread())
2284   Вызывает FApp::SetUseFixedTimeStep(true)
2286   Вызывает UE_LOGF(LogDumpGPU, Display, "DumpGPU overriding tick rate to %fs", float(FApp::GetFixedDeltaTime()))
2291 Объявляет — const TCHAR* BranchName = BuildSettings::GetBranchName();
2292 Объявляет — const TCHAR* BuildDate = BuildSettings::GetBuildDate();
2293 Объявляет — const TCHAR* BuildVersion = BuildSettings::GetBuildVersion();
2295 Объявляет — FString BuildConfiguration = LexToString(FApp::GetBuildConfiguration());
2296 Объявляет — FString BuildTarget = LexToString(FApp::GetBuildTargetType());
2298 Объявляет — FString OSLabel, OSVersion;
2299 Вызывает FPlatformMisc::GetOSVersions(OSLabel, OSVersion)
2300 Если (!OSVersion.IsEmpty())
2302   Записывает в OSLabel значение FString::Printf(TEXT("%s %s"), *OSLabel, *OSVersion)
2305 Объявляет — FGPUDriverInfo GPUDriverInfo = FPlatformMisc::GetGPUDriverInfo(GRHIAdapterName);
2307 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
2308 Вызывает JsonObject->SetStringField(TEXT("Project"), FApp::GetProjectName())
2309 Вызывает JsonObject->SetNumberField(TEXT("EngineMajorVersion"), ENGINE_MAJOR_VERSION)
2310 Вызывает JsonObject->SetNumberField(TEXT("EngineMinorVersion"), ENGINE_MINOR_VERSION)
2311 Вызывает JsonObject->SetNumberField(TEXT("EnginePatchVersion"), ENGINE_PATCH_VERSION)
2312 Вызывает JsonObject->SetStringField(TEXT("BuildBranch"), BranchName ? BranchName : TEXT(""))
2313 Вызывает JsonObject->SetStringField(TEXT("BuildDate"), BuildDate ? BuildDate : TEXT(""))
2314 Вызывает JsonObject->SetStringField(TEXT("BuildVersion"), BuildVersion ? BuildVersion : TEXT(""))
2315 Вызывает JsonObject->SetStringField(TEXT("BuildTarget"), BuildTarget)
2316 Вызывает JsonObject->SetStringField(TEXT("BuildConfiguration"), BuildConfiguration)
2317 Вызывает JsonObject->SetNumberField(TEXT("Build64Bits"), 1)
2318 Вызывает JsonObject->SetStringField(TEXT("Platform"), FPlatformProperties::IniPlatformName())
2319 Вызывает JsonObject->SetStringField(TEXT("OS"), OSLabel)
2320 Вызывает JsonObject->SetStringField(TEXT("DeviceName"), FPlatformProcess::ComputerName())
2321 Вызывает JsonObject->SetStringField(TEXT("CPUVendor"), FPlatformMisc::GetCPUVendor())
2322 Вызывает JsonObject->SetStringField(TEXT("CPUBrand"), FPlatformMisc::GetCPUBrand())
2323 Вызывает JsonObject->SetNumberField(TEXT("CPUNumberOfCores"), FPlatformMisc::NumberOfCores())
2324 Вызывает JsonObject->SetNumberField(TEXT("CPUNumberOfCoresIncludingHyperthreads"), FPlatformMisc::NumberOfCoresIncludingHyperthreads())
2325 Вызывает JsonObject->SetStringField(TEXT("GPUVendor"), RHIVendorIdToString())
2326 Вызывает JsonObject->SetStringField(TEXT("GPUDeviceDescription"), GPUDriverInfo.DeviceDescription)
2327 Вызывает JsonObject->SetStringField(TEXT("GPUDriverUserVersion"), GPUDriverInfo.UserDriverVersion)
2328 Вызывает JsonObject->SetStringField(TEXT("GPUDriverInternalVersion"), GPUDriverInfo.GetUnifiedDriverVersion())
2329 Вызывает JsonObject->SetStringField(TEXT("GPUDriverDate"), GPUDriverInfo.DriverDate)
2330 Вызывает JsonObject->SetNumberField(TEXT("MemoryTotalPhysical"), MemoryConstants.TotalPhysical)
2331 Вызывает JsonObject->SetNumberField(TEXT("MemoryPageSize"), MemoryConstants.PageSize)
2332 Вызывает JsonObject->SetStringField(TEXT("RHI"), GDynamicRHI->GetName())
2333 Вызывает JsonObject->SetStringField(TEXT("RHIMaxFeatureLevel"), LexToString(GMaxRHIFeatureLevel))
2334 Вызывает JsonObject->SetStringField(TEXT("DumpTime"), Time.ToString())
2335 Вызывает JsonObject->SetStringField(TEXT("DumpContext"), Context)
2337 Объявляет — const FString LogSrcAbsolute = FPlatformOutputDevices::GetAbsoluteLogFilename();
2338 Объявляет — FString LogFilename = FPaths::GetCleanFilename(LogSrcAbsolute);
2339 Вызывает JsonObject->SetStringField(TEXT("LogFilename"), LogFilename)
2342 Вызывает DumpJsonToFile(JsonObject, FString(FRDGResourceDumpContext::kBaseDir) / TEXT("Infos.json"))
2346 Если (bEnableDiskWrite)
2348   Вызывает KickOffAsyncTask([this]() { this->DumpRenderingCVarsToCSV(); })
2354 Если (bEnableDiskWrite)
2356   Вызывает KickOffAsyncTask([this, &PlatformFile]() { const TCHAR* OpenGPUDumpViewerBatName = TEXT("OpenGPUDumpViewer.bat"); const TCHAR* OpenGPUDumpViewerShName = TEXT("OpenGPUDumpViewer.sh"); const TCHAR* ViewerHTML = TEXT("GPUDumpViewer.html"); FString DumpGPUViewerSourcePath = FPaths::EngineDir() + FString("Extras") / TEXT("GPUDumpViewer"); PlatformFile.CopyFile(*(this->DumpingDirectoryPath / ViewerHTML), *(DumpGPUViewerSourcePath / ViewerHTML)); PlatformFile.CopyFile(*(this->DumpingDirectoryPath / OpenGPUDumpViewerBatName), *(DumpGPUViewerSourcePath / OpenGPUDumpViewerBatName)); PlatformFile.CopyFile(*(this->DumpingDirectoryPath / OpenGPUDumpViewerShName), *(DumpGPUViewerSourcePath / OpenGPUDumpViewerShName)); })
2369 Записывает в GNextRDGResourceDumpContext значение nullptr
2370 Записывает в GRDGResourceDumpContext_GameThread значение this
2372 Вызывает ENQUEUE_RENDER_COMMAND(FStartGPUDump)( [this](FRHICommandListImmediate& ImmediateRHICmdList) { check(IsInRenderingThread()); GRDGResourceDumpContext_RenderThread = this; ImmediateRHICmdList.SubmitAndBlockUntilGPUIdle(); // Disable the validation for BUF_SourceCopy so that all buffers can be copied into staging buffer for CPU readback. #if ENABLE_RHI_VALIDATION GRHIValidateBufferSourceCopy = false; #endif })
```

<a id="sym-1519770"></a>

## FRDGResourceDumpContext::Start::__anonb72cc40d0a02

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2348 · function

```
FRDGResourceDumpContext::Start::__anonb72cc40d0a02()
```

Лямбда AST · строки 2348–2350

```
2348 Захват лямбды — [this]
2349 Вызывает this->DumpRenderingCVarsToCSV()
```

<a id="sym-1519771"></a>

## FRDGResourceDumpContext::Start::__anonb72cc40d0b02

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2356 · function

```
FRDGResourceDumpContext::Start::__anonb72cc40d0b02()
```

Лямбда AST · строки 2356–2366

```
2356 Захват лямбды — [this, &PlatformFile]
2357 Объявляет — const TCHAR* OpenGPUDumpViewerBatName = TEXT("OpenGPUDumpViewer.bat");
2358 Объявляет — const TCHAR* OpenGPUDumpViewerShName = TEXT("OpenGPUDumpViewer.sh");
2360 Объявляет — const TCHAR* ViewerHTML = TEXT("GPUDumpViewer.html");
2361 Объявляет — FString DumpGPUViewerSourcePath = FPaths::EngineDir() + FString("Extras") / TEXT("GPUDumpViewer");
2363 Вызывает PlatformFile.CopyFile(*(this->DumpingDirectoryPath / ViewerHTML), *(DumpGPUViewerSourcePath / ViewerHTML))
2364 Вызывает PlatformFile.CopyFile(*(this->DumpingDirectoryPath / OpenGPUDumpViewerBatName), *(DumpGPUViewerSourcePath / OpenGPUDumpViewerBatName))
2365 Вызывает PlatformFile.CopyFile(*(this->DumpingDirectoryPath / OpenGPUDumpViewerShName), *(DumpGPUViewerSourcePath / OpenGPUDumpViewerShName))
```

<a id="sym-1519772"></a>

## FRDGResourceDumpContext::Start::__anonb72cc40d0c02

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2374 · function

```
FRDGResourceDumpContext::Start::__anonb72cc40d0c02(FRHICommandListImmediate& ImmediateRHICmdList)
```

Лямбда AST · строки 2374–2384

```
2373 Захват лямбды — [this]
2375 Вызывает check(IsInRenderingThread())
2376 Записывает в GRDGResourceDumpContext_RenderThread значение this
2378 Вызывает ImmediateRHICmdList.SubmitAndBlockUntilGPUIdle()
2381 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2382   Записывает в GRHIValidateBufferSourceCopy значение false
```

<a id="sym-1519773"></a>

## FRDGResourceDumpContext::Finish

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2387 · function

```
void FRDGResourceDumpContext::Finish()
```

AST · строки 2387–2496

```
2389 Вызывает check(IsInGameThread())
2390 Вызывает check(GRDGResourceDumpContext_GameThread == this)
2394 Вызывает UE_LOGF(LogDumpGPU, Display, "Stalling game thread until render thread finishes to dump resources")
2396 Вызывает ENQUEUE_RENDER_COMMAND(FEndGPUDump)( [this](FRHICommandListImmediate& ImmediateRHICmdList) { if (bStream) { WaitAndReleaseStagingResources(ImmediateRHICmdList); } ImmediateRHICmdList.SubmitAndBlockUntilGPUIdle(); #if ENABLE_RHI_VALIDATION GRHIValidateBufferSourceCopy = true; #endif })
2410 Вызывает FlushRenderingCommands()
2414 Объявляет — FString AbsDumpingDirectoryPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*DumpingDirectoryPath);
2416 Объявляет — FDateTime Now = FDateTime::Now();
2417 Объявляет — double TotalDumpSeconds = (Now - Time).GetTotalSeconds();
2418 Объявляет — double RHIReadbackCommandsSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::RHIReadbackCommands)];
2419 Объявляет — double GPUWaitSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::GPUWait)];
2420 Объявляет — double CPUPostProcessingSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::CPUPostProcessing)];
2421 Объявляет — double MetadataFileWriteSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::MetadataFileWrite)];
2422 Объявляет — double ParametersFileWriteSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::ParametersFileWrite)];
2423 Объявляет — double ResourceBinaryFileWriteSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::ResourceBinaryFileWrite)];
2424 Объявляет — double RHIReleaseResourcesTimeSeconds = TimingBucket[int32(FRDGResourceDumpContext::ETimingBucket::RHIReleaseResources)];
2426 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped %d resources in %.3f s to %ls", ResourcesDumpPasses, float(TotalDumpSeconds), *AbsDumpingDirectoryPath)
2427 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped GPU readback commands: %.3f s", float(RHIReadbackCommandsSeconds))
2428 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped GPU wait: %.3f s", float(GPUWaitSeconds))
2429 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped CPU resource binary post processing: %.3f s", float(CPUPostProcessingSeconds))
2430 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped metadata: %.3f MB in %d files under %.3f s at %.3f MB/s", float(MetadataFilesWriteBytes) / float(1024 * 1024), int32(MetadataFilesOpened), float(MetadataFileWriteSeconds), float(MetadataFilesWriteBytes) / (float(1024 * 1024) * float(MetadataFileWriteSeconds)))
2435 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped parameters: %.3f MB in %d files under %.3f s at %.3f MB/s", float(ParametersFilesWriteBytes) / float(1024 * 1024), int32(ParametersFilesOpened), float(ParametersFileWriteSeconds), float(ParametersFilesWriteBytes) / (float(1024 * 1024) * float(ParametersFileWriteSeconds)))
2440 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped resource binary: %.3f MB in %d files under %.3f s at %.3f MB/s", float(ResourceBinaryWriteBytes) / float(1024 * 1024), int32(ResourceBinaryFilesOpened), float(ResourceBinaryFileWriteSeconds), float(ResourceBinaryWriteBytes) / (float(1024 * 1024) * float(ResourceBinaryFileWriteSeconds)))
2445 Вызывает UE_LOGF(LogDumpGPU, Display, "Dumped GPU readback resource release: %.3f s", float(RHIReleaseResourcesTimeSeconds))
2449 Если (bEnableDiskWrite)
2451   Если (GLog)
2453     Вызывает GLog->FlushThreadedLogs()
2454     Вызывает GLog->Flush()
2456   Если (GDumpGPUEnableLogWrite.GetValueOnGameThread())
2458     Вызывает FGenericCrashContext::DumpLog(DumpingDirectoryPath / FRDGResourceDumpContext::kBaseDir)
2464 Вызывает DumpStatusToFile(TEXT("ok"))
2465 Вызывает FCoreDelegates::OnShutdownAfterError.RemoveAll(this)
2468 Если (bUpload && IDumpGPUUploadServiceProvider::GProvider)
2470   Объявляет — IDumpGPUUploadServiceProvider::FDumpParameters DumpCompletedParameters = GetDumpParameters();
2473   Если (!UploadResourceCompressionName.IsNone())
2475     Записывает в DumpCompletedParameters.CompressionName значение UploadResourceCompressionName
2476     Записывает в DumpCompletedParameters.CompressionFiles значение FWildcardString(TEXT("*.bin"))
2479   Вызывает IDumpGPUUploadServiceProvider::GProvider->UploadDump(DumpCompletedParameters)
2482 Ветка препроцессора — #if PLATFORM_DESKTOP
2483   Если (bShowInExplore)
2485     Вызывает FPlatformProcess::ExploreFolder(*AbsDumpingDirectoryPath)
2490 Если (bOverrideFixedDeltaTime)
2492   Вызывает FApp::SetFixedDeltaTime(PreviousFixedDeltaTime)
2493   Вызывает FApp::SetUseFixedTimeStep(false)
```

<a id="sym-1519774"></a>

## FRDGResourceDumpContext::Finish::__anonb72cc40d0d02

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2398 · function

```
FRDGResourceDumpContext::Finish::__anonb72cc40d0d02(FRHICommandListImmediate& ImmediateRHICmdList)
```

Лямбда AST · строки 2398–2408

```
2397 Захват лямбды — [this]
2399 Если (bStream)
2401   Вызывает WaitAndReleaseStagingResources(ImmediateRHICmdList)
2404 Вызывает ImmediateRHICmdList.SubmitAndBlockUntilGPUIdle()
2405 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
2406   Записывает в GRHIValidateBufferSourceCopy значение true
```

<a id="sym-1519775"></a>

## GetPassEventNameWithGPUMask

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2498 · function

```
const TCHAR * GetPassEventNameWithGPUMask(const FRDGPass * Pass,FString & OutNameStorage)
```

AST с фрагментами · строки 2498–2514

```
2500 Ветка препроцессора — #if WITH_MGPU
2501   Если ((GNumExplicitGPUsForRendering > 1) && GDumpGPUMask.GetValueOnRenderThread())
2506     Записывает в OutNameStorage значение FString::Printf(TEXT("[%x] %s"), Pass->GetGPUMask().GetForDisplay(), Pass->GetEventName().GetTCHAR())
2507     Возвращает *OutNameStorage
2509   Фрагмент с неоднозначным синтаксисом — else
2512 Возвращает Pass->GetEventName().GetTCHAR()
```

<a id="sym-1519776"></a>

## DumpReferencedStructs

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2517 · function

```
void DumpReferencedStructs(const FShaderParametersMetadata * Metadata,const uint8 * Content,uint32 ParentOffset,const FString & Prefix,TSharedPtr<FJsonObject> OutReferencedStructs)
```

AST · строки 2517–2592

```
2519 Вызывает check(Metadata)
2520 Вызывает check(Content)
2522 Объявляет — FRDGResourceDumpContext* ResourceDumpContext = GRDGResourceDumpContext_RenderThread;
2524 Перебор — for (const FShaderParametersMetadata::FMember& Member : Metadata->GetMembers())
2526   Объявляет — const FShaderParametersMetadata* MemberMetadata = Member.GetStructMetadata();
2527   Если (!MemberMetadata)
2530     Переходит к следующей итерации — continue;
2533   Объявляет — FString MemberName = Prefix + Member.GetName();
2535   Если (Member.GetBaseType() != EUniformBufferBaseType::UBMT_REFERENCED_STRUCT)
2538     Вызывает DumpReferencedStructs(MemberMetadata, Content, ParentOffset + Member.GetOffset(), MemberName + TEXT("."), OutReferencedStructs)
2539     Переходит к следующей итерации — continue;
2542   Объявляет — const FUniformBufferBinding* UniformBufferBinding = reinterpret_cast<const FUniformBufferBinding*>(Content + ParentOffset + Member.GetOffset());
2543   Если (!UniformBufferBinding)
2546     Переходит к следующей итерации — continue;
2549   Объявляет — FRHIUniformBuffer* UniformBuffer = UniformBufferBinding->GetUniformBuffer();
2550   Если (!UniformBuffer)
2553     Переходит к следующей итерации — continue;
2556   Объявляет — const uint8* ReferencedStructContent = (const uint8*)UE::RHI::UniformBufferContentMap::Get(UniformBuffer);
2558   Если (ReferencedStructContent)
2560     Если (OutReferencedStructs)
2562       Объявляет — TSharedPtr<FJsonObject> RefStructEntry = MakeShareable(new FJsonObject);
2563       Вызывает RefStructEntry->SetStringField(TEXT("Content"), ResourceDumpContext->PtrToString(UniformBuffer))
2564       Вызывает RefStructEntry->SetStringField(TEXT("Metadata"), ResourceDumpContext->PtrToString(MemberMetadata))
2565       Вызывает OutReferencedStructs->SetObjectField(MemberName, RefStructEntry)
2569   Если (!ResourceDumpContext->IsDumped(UniformBuffer))
2571     Вызывает ResourceDumpContext->SetDumped(UniformBuffer)
2572     Вызывает ResourceDumpContext->Dump(MemberMetadata)
2574     Если (ReferencedStructContent)
2576       Вызывает DumpReferencedStructs(MemberMetadata, ReferencedStructContent, 0, MemberName + TEXT("."), OutReferencedStructs)
2578       Объявляет — uint32 PassParametersByteSize = MemberMetadata->GetSize();
2579       Если (PassParametersByteSize > 0)
2581         Объявляет — TArrayView<const uint8> ArrayView(ReferencedStructContent, PassParametersByteSize);
2582         Объявляет — FString DumpFilePath = FRDGResourceDumpContext::kStructuresDir / ResourceDumpContext->PtrToString(UniformBuffer) + TEXT(".bin");
2583         Вызывает ResourceDumpContext->DumpBinaryToFile(ArrayView, DumpFilePath, FRDGResourceDumpContext::ETimingBucket::ParametersFileWrite)
2586     Иначе
2588       Вызывает UE_LOGF(LogDumpGPU, Warning, "Unable to dump referenced struct %ls as content could not be found. Please make sure to enable r.RHI.UniformBufferContentMap.Enable.", Member.GetShaderType())
```

<a id="sym-1519777"></a>

## FRDGBuilder::DumpNewGraphBuilder

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2595 · function

```
void FRDGBuilder::DumpNewGraphBuilder()
```

AST · строки 2595–2607

```
2597 Объявляет — FRDGResourceDumpContext* ResourceDumpContext = GRDGResourceDumpContext_RenderThread;
2598 Если (!ResourceDumpContext)
2600   Завершает вызов без значения
2603 Вызывает check(IsInRenderingThread())
2604 Операция — ResourceDumpContext->GraphBuilderIndex++
2605 Вызывает ResourceDumpContext->LastResourceVersion.Empty()
2606 Вызывает ResourceDumpContext->IsDumpedToDisk.Empty()
```

<a id="sym-1519778"></a>

## FRDGBuilder::DumpResourcePassOutputs

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2609 · function

```
void FRDGBuilder::DumpResourcePassOutputs(const FRDGPass * Pass)
```

AST · строки 2609–2898

```
2611 Если (!AuxiliaryPasses.IsDumpAllowed())
2613   Завершает вызов без значения
2616 Объявляет — FRDGResourceDumpContext* ResourceDumpContext = GRDGResourceDumpContext_RenderThread;
2618 Если (!ResourceDumpContext)
2620   Завершает вызов без значения
2623 Вызывает check(IsInRenderingThread())
2624 Если (!ResourceDumpContext->IsDumpingPass(Pass))
2626   Завершает вызов без значения
2629 Вызывает RDG_RECURSION_COUNTER_SCOPE(AuxiliaryPasses.Dump)
2631 Объявляет — TArray<TSharedPtr<FJsonValue>> InputResourceNames;
2632 Объявляет — TArray<TSharedPtr<FJsonValue>> OutputResourceNames;
2633 Вызывает Pass->GetParameters().Enumerate([&](FRDGParameter Parameter) { switch (Parameter.GetType()) { case UBMT_RDG_TEXTURE: { if (FRDGTextureRef Texture = Parameter.GetAsTexture()) { FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(Texture); ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ false); } } break; case UBMT_RDG_TEXTURE_SRV: case UBMT_RDG_TEXTURE_NON_PIXEL_SRV: { if (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV()) { if (SRV->Desc.MetaData == ERHITextureMetaDataAccess::None) { ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, SRV->Desc, /* bIsOutputResource = */ false); } else { UE_LOGF(LogDumpGPU, Warning, "Dumping texture %ls's meta data unsupported", SRV->Desc.Texture->Name); } } } break; case UBMT_RDG_TEXTURE_UAV: { if (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV()) { if (UAV->Desc.MetaData == ERHITextureMetaDataAccess::None) { FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(UAV->Desc.Texture); TextureSubResource.MipLevel = UAV->Desc.MipLevel; TextureSubResource.NumMipLevels = 1; if (UAV->Desc.Texture->Desc.IsTextureArray()) { TextureSubResource.FirstArraySlice = UAV->Desc.FirstArraySlice; TextureSubResource.NumArraySlices = UAV->Desc.NumArraySlices; } ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ true); } else { UE_LOGF(LogDumpGPU, Warning, "Dumping texture %ls's meta data unsupported", UAV->Desc.Texture->Name); } } } break; case UBMT_RDG_TEXTURE_ACCESS: { if (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess()) { bool bIsOutputResource = IsWritableAccess(TextureAccess.GetAccess()); FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(TextureAccess); ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, bIsOutputResource); } } break; case UBMT_RDG_TEXTURE_ACCESS_ARRAY: { const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray(); for (FRDGTextureAccess TextureAccess : TextureAccessArray) { bool bIsOutputResource = IsWritableAccess(TextureAccess.GetAccess()); FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(TextureAccess); ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, bIsOutputResource); } } break; case UBMT_RDG_BUFFER_SRV: { if (FRDGBufferSRVRef SRV = Parameter.GetAsBufferSRV()) { FRDGBufferRef Buffer = SRV->Desc.Buffer; ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, Buffer, /* bIsOutputResource = */ false); } } break; case UBMT_RDG_BUFFER_UAV: { if (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV()) { FRDGBufferRef Buffer = UAV->Desc.Buffer; ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, Buffer, /* bIsOutputResource = */ true); } } break; case UBMT_RDG_BUFFER_ACCESS: { if (FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess()) { bool bIsOutputResource = IsWritableAccess(BufferAccess.GetAccess()); ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, BufferAccess, bIsOutputResource); } } break; case UBMT_RDG_BUFFER_ACCESS_ARRAY: { const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray(); for (FRDGBufferAccess BufferAccess : BufferAccessArray) { bool bIsOutputResource = IsWritableAccess(BufferAccess.GetAccess()); ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, BufferAccess, bIsOutputResource); } } break; case UBMT_RENDER_TARGET_BINDING_SLOTS: { const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots(); RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateForMipLevel(Texture, RenderTarget.GetMipIndex()); if (Texture->Desc.IsTextureArray() && RenderTarget.GetArraySlice() != -1) { TextureSubResource.FirstArraySlice = RenderTarget.GetArraySlice(); TextureSubResource.NumArraySlices = 1; } ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ true); }); const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil; if (FRDGTextureRef Texture = DepthStencil.GetTexture()) { FExclusiveDepthStencil DepthStencilAccess = DepthStencil.GetDepthStencilAccess(); if (DepthStencilAccess.IsUsingDepth()) { FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateForMipLevel(Texture, 0); if (Texture->Desc.IsTextureArray()) { TextureSubResource.FirstArraySlice = 0; TextureSubResource.NumArraySlices = 1; } ResourceDumpContext->AddDumpTexturePasses( *this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ DepthStencilAccess.IsDepthWrite()); } if (DepthStencilAccess.IsUsingStencil()) { FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateWithPixelFormat(Texture, PF_X24_G8); if (Texture->Desc.IsTextureArray()) { TextureSubResource.FirstArraySlice = 0; TextureSubResource.NumArraySlices = 1; } ResourceDumpContext->AddDumpTexturePasses( *this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ DepthStencilAccess.IsStencilWrite()); } } } break; } })
2810 Объявляет — TArray<TSharedPtr<FJsonValue>> ParentEventScopeNames;
2812 Ветка препроцессора — #if RDG_EVENTS
2813   Объявляет — FRDGScope const* ParentScope = Pass->GetScope();
2814   Если (ParentScope)
2817     Записывает в ParentScope значение ParentScope->Parent
2819   Цикл — for (; ParentScope; ParentScope = ParentScope->Parent)
2821     Если (FRDGScope_RHI const* RHIScope = ParentScope->Get<FRDGScope_RHI>())
2823       Объявляет — FRHIBreadcrumb::FBuffer Buffer;
2824       Вызывает ParentEventScopeNames.Add(MakeShareable(new FJsonValueString(RHIScope->GetTCHAR(Buffer))))
2829 Вызывает ParentEventScopeNames.Add(MakeShareable(new FJsonValueString(FString::Printf(TEXT("Frame %llu (Delta=%fs)"), GFrameCounterRenderThread, ResourceDumpContext->DeltaTime))))
2832 Объявляет — FString EventNameStorage;
2834 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
2835 Вызывает JsonObject->SetStringField(TEXT("EventName"), GetPassEventNameWithGPUMask(Pass, EventNameStorage))
2836 Вызывает JsonObject->SetStringField(TEXT("ParametersName"), Pass->GetParameters().GetLayout().GetDebugName())
2837 Вызывает JsonObject->SetStringField(TEXT("Parameters"), ResourceDumpContext->PtrToString(Pass->GetParameters().GetContents()))
2838 Вызывает JsonObject->SetStringField(TEXT("ParametersMetadata"), ResourceDumpContext->PtrToString(Pass->GetParameters().GetMetadata()))
2839 Вызывает JsonObject->SetStringField(TEXT("Pointer"), ResourceDumpContext->PtrToString(Pass))
2840 Вызывает JsonObject->SetNumberField(TEXT("Id"), ResourceDumpContext->PassesCount)
2841 Вызывает JsonObject->SetArrayField(TEXT("ParentEventScopes"), ParentEventScopeNames)
2842 Вызывает JsonObject->SetArrayField(TEXT("InputResources"), InputResourceNames)
2843 Вызывает JsonObject->SetArrayField(TEXT("OutputResources"), OutputResourceNames)
2845 Вызывает ResourceDumpContext->DumpJsonToFile(JsonObject, FString(FRDGResourceDumpContext::kBaseDir) / TEXT("Passes.json"), FILEWRITE_Append)
2849 Если (GDumpGPUPassParameters.GetValueOnRenderThread() != 0)
2851   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2852     Объявляет — TSharedPtr<FJsonObject> ReferencedStructsJson = MakeShareable(new FJsonObject);
2854   Объявляет — int32 PassParametersByteSize = 0;
2856   Объявляет — const FShaderParametersMetadata* Metadata = Pass->GetParameters().GetMetadata();
2857   Если (Metadata)
2859     Вызывает ResourceDumpContext->Dump(Metadata)
2860     Записывает в PassParametersByteSize значение Metadata->GetSize()
2861     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2862       Если (const uint8* Content = Pass->GetParameters().GetContents())
2864         Вызывает DumpReferencedStructs(Metadata, Content, 0, TEXT(""), ReferencedStructsJson)
2870   Если (PassParametersByteSize == 0 && Pass->GetParameters().GetLayoutPtr())
2872     Записывает в PassParametersByteSize значение Pass->GetParameters().GetLayout().ConstantBufferSize
2875   Объявляет — const uint8* PassParametersContent = Pass->GetParameters().GetContents();
2876   Если (PassParametersContent && !ResourceDumpContext->IsDumped(PassParametersContent))
2878     Объявляет — TArrayView<const uint8> ArrayView(PassParametersContent, PassParametersByteSize);
2879     Объявляет — FString DumpFilePath = FRDGResourceDumpContext::kStructuresDir / ResourceDumpContext->PtrToString(PassParametersContent) + TEXT(".bin");
2880     Вызывает ResourceDumpContext->DumpBinaryToFile(ArrayView, DumpFilePath, FRDGResourceDumpContext::ETimingBucket::ParametersFileWrite)
2881     Вызывает ResourceDumpContext->SetDumped(PassParametersContent)
2883   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2885     Если (ReferencedStructsJson->Values.Num() > 0)
2887       Объявляет — TSharedPtr<FJsonObject> ReferencedStructsFile = MakeShareable(new FJsonObject);
2888       Вызывает ReferencedStructsFile->SetStringField(TEXT("Pass"), ResourceDumpContext->PtrToString(Pass))
2889       Вызывает ReferencedStructsFile->SetObjectField(TEXT("ReferencedStructs"), ReferencedStructsJson)
2890       Объявляет — FString RefStructsPath = FString(FRDGResourceDumpContext::kBaseDir) / TEXT("ReferencedStructs.json");
2891       Вызывает ResourceDumpContext->DumpJsonToFile(ReferencedStructsFile, RefStructsPath, FILEWRITE_Append)
2897 Операция — ResourceDumpContext->PassesCount++
```

<a id="sym-1519779"></a>

## FRDGBuilder::DumpResourcePassOutputs::__anonb72cc40d0e02

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2634 · function

```
FRDGBuilder::DumpResourcePassOutputs::__anonb72cc40d0e02(FRDGParameter Parameter)
```

Лямбда AST · строки 2634–2806

```
2633 Захват лямбды — [&]
2635 Выбор ветви — switch (Parameter.GetType())
2637   Ветка UBMT_RDG_TEXTURE
2639     Если (FRDGTextureRef Texture = Parameter.GetAsTexture())
2641       Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(Texture);
2642       Вызывает ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ false)
2645     Выходит из ближайшего цикла или switch — break;
2646   Ветка UBMT_RDG_TEXTURE_SRV
2647   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
2649     Если (FRDGTextureSRVRef SRV = Parameter.GetAsTextureSRV())
2651       Если (SRV->Desc.MetaData == ERHITextureMetaDataAccess::None)
2653         Вызывает ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, SRV->Desc, /* bIsOutputResource = */ false)
2655       Иначе
2657         Вызывает UE_LOGF(LogDumpGPU, Warning, "Dumping texture %ls's meta data unsupported", SRV->Desc.Texture->Name)
2661     Выходит из ближайшего цикла или switch — break;
2662   Ветка UBMT_RDG_TEXTURE_UAV
2664     Если (FRDGTextureUAVRef UAV = Parameter.GetAsTextureUAV())
2666       Если (UAV->Desc.MetaData == ERHITextureMetaDataAccess::None)
2668         Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(UAV->Desc.Texture);
2669         Записывает в TextureSubResource.MipLevel значение UAV->Desc.MipLevel
2670         Записывает в TextureSubResource.NumMipLevels значение 1
2671         Если (UAV->Desc.Texture->Desc.IsTextureArray())
2673           Записывает в TextureSubResource.FirstArraySlice значение UAV->Desc.FirstArraySlice
2674           Записывает в TextureSubResource.NumArraySlices значение UAV->Desc.NumArraySlices
2676         Вызывает ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ true)
2678       Иначе
2680         Вызывает UE_LOGF(LogDumpGPU, Warning, "Dumping texture %ls's meta data unsupported", UAV->Desc.Texture->Name)
2684     Выходит из ближайшего цикла или switch — break;
2685   Ветка UBMT_RDG_TEXTURE_ACCESS
2687     Если (FRDGTextureAccess TextureAccess = Parameter.GetAsTextureAccess())
2689       Объявляет — bool bIsOutputResource = IsWritableAccess(TextureAccess.GetAccess());
2691       Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(TextureAccess);
2692       Вызывает ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, bIsOutputResource)
2695     Выходит из ближайшего цикла или switch — break;
2696   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
2698     Объявляет — const FRDGTextureAccessArray& TextureAccessArray = Parameter.GetAsTextureAccessArray();
2700     Перебор — for (FRDGTextureAccess TextureAccess : TextureAccessArray)
2702       Объявляет — bool bIsOutputResource = IsWritableAccess(TextureAccess.GetAccess());
2704       Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::Create(TextureAccess);
2705       Вызывает ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, bIsOutputResource)
2708     Выходит из ближайшего цикла или switch — break;
2710   Ветка UBMT_RDG_BUFFER_SRV
2712     Если (FRDGBufferSRVRef SRV = Parameter.GetAsBufferSRV())
2714       Объявляет — FRDGBufferRef Buffer = SRV->Desc.Buffer;
2715       Вызывает ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, Buffer, /* bIsOutputResource = */ false)
2718     Выходит из ближайшего цикла или switch — break;
2719   Ветка UBMT_RDG_BUFFER_UAV
2721     Если (FRDGBufferUAVRef UAV = Parameter.GetAsBufferUAV())
2723       Объявляет — FRDGBufferRef Buffer = UAV->Desc.Buffer;
2724       Вызывает ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, Buffer, /* bIsOutputResource = */ true)
2727     Выходит из ближайшего цикла или switch — break;
2728   Ветка UBMT_RDG_BUFFER_ACCESS
2730     Если (FRDGBufferAccess BufferAccess = Parameter.GetAsBufferAccess())
2732       Объявляет — bool bIsOutputResource = IsWritableAccess(BufferAccess.GetAccess());
2734       Вызывает ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, BufferAccess, bIsOutputResource)
2737     Выходит из ближайшего цикла или switch — break;
2738   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
2740     Объявляет — const FRDGBufferAccessArray& BufferAccessArray = Parameter.GetAsBufferAccessArray();
2742     Перебор — for (FRDGBufferAccess BufferAccess : BufferAccessArray)
2744       Объявляет — bool bIsOutputResource = IsWritableAccess(BufferAccess.GetAccess());
2746       Вызывает ResourceDumpContext->AddDumpBufferPass(*this, InputResourceNames, OutputResourceNames, Pass, BufferAccess, bIsOutputResource)
2749     Выходит из ближайшего цикла или switch — break;
2751   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
2753     Объявляет — const FRenderTargetBindingSlots& RenderTargets = Parameter.GetAsRenderTargetBindingSlots();
2755     Вызывает RenderTargets.Enumerate([&](FRenderTargetBinding RenderTarget) { FRDGTextureRef Texture = RenderTarget.GetTexture(); FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateForMipLevel(Texture, RenderTarget.GetMipIndex()); if (Texture->Desc.IsTextureArray() && RenderTarget.GetArraySlice() != -1) { TextureSubResource.FirstArraySlice = RenderTarget.GetArraySlice(); TextureSubResource.NumArraySlices = 1; } ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ true); })
2769     Объявляет — const FDepthStencilBinding& DepthStencil = RenderTargets.DepthStencil;
2771     Если (FRDGTextureRef Texture = DepthStencil.GetTexture())
2773       Объявляет — FExclusiveDepthStencil DepthStencilAccess = DepthStencil.GetDepthStencilAccess();
2775       Если (DepthStencilAccess.IsUsingDepth())
2777         Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateForMipLevel(Texture, 0);
2778         Если (Texture->Desc.IsTextureArray())
2780           Записывает в TextureSubResource.FirstArraySlice значение 0
2781           Записывает в TextureSubResource.NumArraySlices значение 1
2784         Вызывает ResourceDumpContext->AddDumpTexturePasses( *this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ DepthStencilAccess.IsDepthWrite())
2789       Если (DepthStencilAccess.IsUsingStencil())
2791         Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateWithPixelFormat(Texture, PF_X24_G8);
2792         Если (Texture->Desc.IsTextureArray())
2794           Записывает в TextureSubResource.FirstArraySlice значение 0
2795           Записывает в TextureSubResource.NumArraySlices значение 1
2798         Вызывает ResourceDumpContext->AddDumpTexturePasses( *this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ DepthStencilAccess.IsStencilWrite())
2804     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1519780"></a>

## FRDGBuilder::DumpResourcePassOutputs::__anonb72cc40d0e02::__anonb72cc40d0f02

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2756 · function

```
FRDGBuilder::DumpResourcePassOutputs::__anonb72cc40d0e02::__anonb72cc40d0f02(FRenderTargetBinding RenderTarget)
```

Лямбда AST · строки 2756–2767

```
2755 Захват лямбды — [&]
2757 Объявляет — FRDGTextureRef Texture = RenderTarget.GetTexture();
2758 Объявляет — FRDGTextureSRVDesc TextureSubResource = FRDGTextureSRVDesc::CreateForMipLevel(Texture, RenderTarget.GetMipIndex());
2760 Если (Texture->Desc.IsTextureArray() && RenderTarget.GetArraySlice() != -1)
2762   Записывает в TextureSubResource.FirstArraySlice значение RenderTarget.GetArraySlice()
2763   Записывает в TextureSubResource.NumArraySlices значение 1
2766 Вызывает ResourceDumpContext->AddDumpTexturePasses(*this, InputResourceNames, OutputResourceNames, Pass, TextureSubResource, /* bIsOutputResource = */ true)
```

<a id="sym-1519781"></a>

## FRDGBuilder::IsDumpingFrame

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2900 · function

```
bool FRDGBuilder::IsDumpingFrame()
```

Внешние ветви препроцессора по исходному тексту

```
#if RDG_DUMP_RESOURCES
```

Результат определяет оператор != для левого операнда GRDGResourceDumpContext_RenderThread и правого операнда nullptr.

AST · строки 2900–2903

```
2902 Возвращает GRDGResourceDumpContext_RenderThread != nullptr
```

<a id="sym-1519782"></a>

## UE::RenderCore::DumpGPU::FDumpScope::FDumpScope

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2908 · function

```
UE::RenderCore::DumpGPU::FDumpScope::FDumpScope(bool bInCondition,const TCHAR * Cmd,const TCHAR * Context)
```

Границы Ctags · строки 2908–2926

```
2911 Если (bCondition)
2914   Если (Cmd == nullptr)
2916     Записывает в Cmd значение TEXT("")
2919   Объявляет — const FString CmdWithOneFrame = FString::Printf(TEXT("-oneframe %s"), Cmd);
2921   Вызывает FRDGBuilder::BeginResourceDump(*CmdWithOneFrame, Context)
2924   Вызывает TickEndFrame()
```

<a id="sym-1519783"></a>

## UE::RenderCore::DumpGPU::TickEndFrame

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2928 · function

```
void UE::RenderCore::DumpGPU::TickEndFrame()
```

AST · строки 2928–2994

```
2930 Вызывает check(IsInGameThread())
2932 Если (GRDGResourceDumpContext_GameThread)
2934   Вызывает check(GNextRDGResourceDumpContext == nullptr)
2936   Операция — GRDGResourceDumpContext_GameThread->DumpedFrameId++
2937   Вызывает check(GRDGResourceDumpContext_GameThread->DumpedFrameId <= GRDGResourceDumpContext_GameThread->FrameCount)
2939   Если (GRDGResourceDumpContext_GameThread->DumpedFrameId < GRDGResourceDumpContext_GameThread->FrameCount)
2941     Объявляет — int32 RemainingFrameCount = GRDGResourceDumpContext_GameThread->FrameCount - GRDGResourceDumpContext_GameThread->DumpedFrameId;
2942     Вызывает ENQUEUE_RENDER_COMMAND(FDumpGPULogRemaingFrames)( [RemainingFrameCount](FRHICommandListImmediate& ImmediateRHICmdList) { UE_LOGF(LogDumpGPU, Display, "Remaining frames %d", RemainingFrameCount); if (GRDGResourceDumpContext_RenderThread->bStream) { GRDGResourceDumpContext_RenderThread->LandCompletedResources(ImmediateRHICmdList); } })
2953   Иначе
2955     Вызывает GRDGResourceDumpContext_GameThread->Finish()
2956     Операция — delete GRDGResourceDumpContext_GameThread
2957     Записывает в GRDGResourceDumpContext_GameThread значение nullptr
2958     Записывает в GRDGResourceDumpContext_RenderThread значение nullptr
2961     Вызывает FThreadHeartBeat::Get().ResumeHeartBeat(true)
2962     Вызывает ResumeRenderThreadTimeout()
2965 Иначе
2965   Если (GNextRDGResourceDumpContext)
2967     Вызывает check(GRDGResourceDumpContext_GameThread == nullptr)
2969     Если (GNextDumpingRemainingTime > 0.0f)
2971       Вызывает check(GNextRDGResourceDumpContext)
2972       Обновляет GNextDumpingRemainingTime операцией -= с FApp::GetDeltaTime()
2973       Если (GNextDumpingRemainingTime <= 0.0)
2975         Записывает в GNextDumpingRemainingTime значение -1.0f
2976         Вызывает GNextRDGResourceDumpContext->Start()
2979     Иначе
2979       Если (GNextDumpingRemaingFrames > 0)
2981         Вызывает check(GNextRDGResourceDumpContext)
2982         Обновляет GNextDumpingRemaingFrames операцией -= с 1
2983         Если (GNextDumpingRemaingFrames <= 0)
2985           Записывает в GNextDumpingRemaingFrames значение -1
2986           Вызывает GNextRDGResourceDumpContext->Start()
2989       Иначе
2991         Вызывает GNextRDGResourceDumpContext->Start()
```

<a id="sym-1519784"></a>

## UE::RenderCore::DumpGPU::TickEndFrame::__anonb72cc40d1002

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2944 · function

```
UE::RenderCore::DumpGPU::TickEndFrame::__anonb72cc40d1002(FRHICommandListImmediate& ImmediateRHICmdList)
```

Лямбда AST · строки 2944–2951

```
2943 Захват лямбды — [RemainingFrameCount]
2945 Вызывает UE_LOGF(LogDumpGPU, Display, "Remaining frames %d", RemainingFrameCount)
2947 Если (GRDGResourceDumpContext_RenderThread->bStream)
2949   Вызывает GRDGResourceDumpContext_RenderThread->LandCompletedResources(ImmediateRHICmdList)
```

<a id="sym-1519785"></a>

## UE::RenderCore::DumpGPU::IsDumpingFrame

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 2996 · function

```
bool UE::RenderCore::DumpGPU::IsDumpingFrame()
```

AST · строки 2996–3013

```
2998 Вызывает check(IsInGameThread() || IsInRenderingThread())
3000 Если (IsInGameThread())
3002   Возвращает GRDGResourceDumpContext_GameThread != nullptr
3004 Иначе
3004   Если (IsInRenderingThread())
3006     Возвращает GRDGResourceDumpContext_RenderThread != nullptr
3008   Иначе
3010     Вызывает check(0)
3012 Возвращает false
```

<a id="sym-1519786"></a>

## UE::RenderCore::DumpGPU::ShouldCameraCut

Source/Runtime/RenderCore/Private/DumpGPU.cpp, строка 3015 · function

```
bool UE::RenderCore::DumpGPU::ShouldCameraCut()
```

AST · строки 3015–3029

```
3017 Вызывает check(IsInGameThread())
3018 Если (GRDGResourceDumpContext_GameThread == nullptr)
3020   Возвращает false
3023 Если (GDumpGPUCameraCut.GetValueOnGameThread() == 0)
3025   Возвращает false
3028 Возвращает GRDGResourceDumpContext_GameThread->DumpedFrameId == 0
```

<a id="sym-1519787"></a>

## FDynamicReadBufferPool::FDynamicReadBufferPool

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 49 · function

```
FDynamicReadBufferPool::FDynamicReadBufferPool()
```

AST · строки 49–52

```
50 Инициализирует — : CurrentBuffer(NULL)
51 Пустое тело функции.
```

<a id="sym-1519788"></a>

## FDynamicReadBufferPool::~FDynamicReadBufferPool

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 55 · function

```
FDynamicReadBufferPool::~FDynamicReadBufferPool()
```

AST · строки 55–62

```
57 Объявляет — int32 NumVertexBuffers = Buffers.Num();
58 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumVertexBuffers; ++BufferIndex)
60   Вызывает Buffers[BufferIndex].Release()
```

<a id="sym-1519789"></a>

## FGlobalDynamicReadBuffer::FGlobalDynamicReadBuffer

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 67 · function

```
FGlobalDynamicReadBuffer::FGlobalDynamicReadBuffer()
```

AST · строки 67–74

```
68 Инициализирует — : TotalAllocatedSinceLastCommit(0)
70 Записывает в FloatBufferPool значение new FDynamicReadBufferPool()
71 Записывает в Int32BufferPool значение new FDynamicReadBufferPool()
72 Записывает в UInt32BufferPool значение new FDynamicReadBufferPool()
73 Записывает в HalfBufferPool значение new FDynamicReadBufferPool()
```

<a id="sym-1519790"></a>

## FGlobalDynamicReadBuffer::~FGlobalDynamicReadBuffer

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 76 · function

```
FGlobalDynamicReadBuffer::~FGlobalDynamicReadBuffer()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Cleanup()
```

<a id="sym-1519791"></a>

## FGlobalDynamicReadBuffer::Cleanup

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 81 · function

```
void FGlobalDynamicReadBuffer::Cleanup()
```

AST · строки 81–106

```
83 Если (FloatBufferPool)
85   Операция — delete FloatBufferPool
86   Записывает в FloatBufferPool значение nullptr
89 Если (Int32BufferPool)
91   Операция — delete Int32BufferPool
92   Записывает в Int32BufferPool значение nullptr
95 Если (UInt32BufferPool)
97   Операция — delete UInt32BufferPool
98   Записывает в UInt32BufferPool значение nullptr
101 Если (HalfBufferPool)
103   Операция — delete HalfBufferPool
104   Записывает в HalfBufferPool значение nullptr
```

<a id="sym-1519792"></a>

## FGlobalDynamicReadBuffer::InitRHI

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 107 · function

```
void FGlobalDynamicReadBuffer::InitRHI(FRHICommandListBase &)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1519793"></a>

## FGlobalDynamicReadBuffer::ReleaseRHI

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 111 · function

```
void FGlobalDynamicReadBuffer::ReleaseRHI()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Cleanup()
```

<a id="sym-1519794"></a>

## FGlobalDynamicReadBuffer::AllocateInternal

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 117 · function

```
FGlobalDynamicReadBuffer::FAllocation FGlobalDynamicReadBuffer::AllocateInternal(FDynamicReadBufferPool * BufferPool,uint32 Num)
```

AST · строки 117–193

```
119 Объявляет — UE::TScopeLock ScopeLock(Mutex);
120 Объявляет — FGlobalDynamicReadBuffer::FAllocation Allocation;
122 Если (!RHICmdList)
124   Записывает в RHICmdList значение new FRHICommandList(FRHIGPUMask::All())
125   Вызывает RHICmdList->SwitchPipeline(ERHIPipeline::Graphics)
128 Объявляет — uint32 SizeInBytes = sizeof(Type) * Num;
129 Объявляет — FDynamicAllocReadBuffer* Buffer = BufferPool->CurrentBuffer;
131 Объявляет — uint64 BufferAlignment = RHIGetMinimumAlignmentForBufferBackedSRV(Format);
132 Объявляет — uint32 ByteOffset = Buffer == nullptr ? 0 : Align(Buffer->AllocatedByteCount, BufferAlignment);
134 Если (Buffer == nullptr || ByteOffset + SizeInBytes > Buffer->NumBytes)
137   Записывает в Buffer значение nullptr
138   Цикл — for (int32 BufferIndex = 0, NumBuffers = BufferPool->Buffers.Num(); BufferIndex < NumBuffers; ++BufferIndex)
140     Объявляет — FDynamicAllocReadBuffer& BufferToCheck = BufferPool->Buffers[BufferIndex];
141     Объявляет — uint32 ByteOffsetToCheck = Align(BufferToCheck.AllocatedByteCount, BufferAlignment);
142     Если (ByteOffsetToCheck + SizeInBytes <= BufferToCheck.NumBytes)
144       Записывает в Buffer значение &BufferToCheck
145       Выходит из ближайшего цикла или switch — break;
150   Если (Buffer == nullptr)
152     Объявляет — const uint32 AlignedNum = FMath::DivideAndRoundUp(Num, (uint32)GAlignReadBufferRenderingBufferSize) * GAlignReadBufferRenderingBufferSize;
153     Объявляет — const uint64 MaxViewDimensionForTypedBuffer = GRHIGlobals.MaxViewDimensionForTypedBuffer;
155     Объявляет — const uint32 AdjustedMinReadBufferRenderingBufferSize = FMath::Min<uint32>(GMinReadBufferRenderingBufferSize, MaxViewDimensionForTypedBuffer);
156     Объявляет — const uint32 NewBufferSize = FMath::Max(AlignedNum, AdjustedMinReadBufferRenderingBufferSize);
157     Если (UNLIKELY(NewBufferSize > MaxViewDimensionForTypedBuffer))
159       Вызывает UE_LOGF(LogRendererCore, Warning, "FGlobalDynamicReadBuffer::AllocateInternal, trying to allocate a Buffer of size (in elements) %d that is greater than the platform max of %llu", NewBufferSize, MaxViewDimensionForTypedBuffer)
161     Записывает в Buffer значение new FDynamicAllocReadBuffer()
162     Вызывает BufferPool->Buffers.Add(Buffer)
165     Объявляет — EBufferUsageFlags Flags = BUF_Dynamic;
166     Если (GReadBufferD3D11StaticAllocation && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D11)
168       Записывает в Flags значение BUF_Static
170     Вызывает Buffer->Initialize(*RHICmdList, TEXT("FGlobalDynamicReadBuffer_AllocateInternal"), sizeof(Type), NewBufferSize, Format, Flags)
174   Если (Buffer->MappedBuffer == nullptr)
176     Вызывает Buffer->Lock(*RHICmdList)
180   Записывает в BufferPool->CurrentBuffer значение Buffer
182 Записывает в Buffer->AllocatedByteCount значение Align(Buffer->AllocatedByteCount, BufferAlignment)
184 Вызывает check(Buffer != nullptr)
185 Вызывает checkf(Buffer->AllocatedByteCount + SizeInBytes <= Buffer->NumBytes, TEXT("Global dynamic read buffer allocation failed: BufferSize=%d AllocatedByteCount=%d SizeInBytes=%d"), Buffer->NumBytes, Buffer->AllocatedByteCount, SizeInBytes)
186 Записывает в Allocation.Buffer значение Buffer->MappedBuffer + Buffer->AllocatedByteCount
187 Записывает в Allocation.ReadBuffer значение Buffer
188 Вызывает Buffer->SubAllocations.Emplace(RHICmdList->CreateShaderResourceView(FShaderResourceViewInitializer(Buffer->Buffer, Format, Buffer->AllocatedByteCount, Num)))
189 Записывает в Allocation.SRV значение Buffer->SubAllocations.Last()
190 Обновляет Buffer->AllocatedByteCount операцией += с SizeInBytes
192 Возвращает Allocation
```

<a id="sym-1519795"></a>

## FGlobalDynamicReadBuffer::IncrementTotalAllocations

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 195 · function

```
void FGlobalDynamicReadBuffer::IncrementTotalAllocations(uint32 Num)
```

AST с фрагментами · строки 195–202

```
197 Обновляет TotalAllocatedSinceLastCommit операцией += с Num
198 Если (IsRenderAlarmLoggingEnabled())
200   Вызывает UE_LOG(LogRendererCore, Warning, TEXT("FGlobalReadBuffer::AllocateInternal(%u), will have allocated %" SIZE_T_FMT " total this frame"), Num, TotalAllocatedSinceLastCommit)
```

<a id="sym-1519796"></a>

## FGlobalDynamicReadBuffer::AllocateFloat

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 204 · function

```
FGlobalDynamicReadBuffer::FAllocation FGlobalDynamicReadBuffer::AllocateFloat(uint32 Num)
```

AST · строки 204–208

```
206 Вызывает IncrementTotalAllocations(Num)
207 Возвращает AllocateInternal<PF_R32_FLOAT, float>(FloatBufferPool, Num)
```

<a id="sym-1519797"></a>

## FGlobalDynamicReadBuffer::AllocateHalf

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 210 · function

```
FGlobalDynamicReadBuffer::FAllocation FGlobalDynamicReadBuffer::AllocateHalf(uint32 Num)
```

AST · строки 210–214

```
212 Вызывает IncrementTotalAllocations(Num)
213 Возвращает AllocateInternal<PF_R16F, FFloat16>(HalfBufferPool, Num)
```

<a id="sym-1519798"></a>

## FGlobalDynamicReadBuffer::AllocateInt32

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 216 · function

```
FGlobalDynamicReadBuffer::FAllocation FGlobalDynamicReadBuffer::AllocateInt32(uint32 Num)
```

AST · строки 216–220

```
218 Вызывает IncrementTotalAllocations(Num)
219 Возвращает AllocateInternal<PF_R32_SINT, int32>(Int32BufferPool, Num)
```

<a id="sym-1519799"></a>

## FGlobalDynamicReadBuffer::AllocateUInt32

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 222 · function

```
FGlobalDynamicReadBuffer::FAllocation FGlobalDynamicReadBuffer::AllocateUInt32(uint32 Num)
```

AST · строки 222–226

```
224 Вызывает IncrementTotalAllocations(Num)
225 Возвращает AllocateInternal<PF_R32_UINT, uint32>(UInt32BufferPool, Num)
```

<a id="sym-1519800"></a>

## FGlobalDynamicReadBuffer::IsRenderAlarmLoggingEnabled

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 228 · function

```
bool FGlobalDynamicReadBuffer::IsRenderAlarmLoggingEnabled() const
```

AST · строки 228–231

```
230 Возвращает GMaxReadBufferRenderingBytesAllocatedPerFrame > 0 && TotalAllocatedSinceLastCommit >= (size_t)GMaxReadBufferRenderingBytesAllocatedPerFrame
```

<a id="sym-1519801"></a>

## RemoveUnusedBuffers

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 233 · function

```
void RemoveUnusedBuffers(FRHICommandListBase * RHICmdList,FDynamicReadBufferPool * BufferPool)
```

AST · строки 233–258

```
235 Объявляет — extern int32 GGlobalBufferNumFramesUnusedThreshold;
237 Цикл — for (int32 BufferIndex = 0, NumBuffers = BufferPool->Buffers.Num(); BufferIndex < NumBuffers; ++BufferIndex)
239   Объявляет — FDynamicAllocReadBuffer& Buffer = BufferPool->Buffers[BufferIndex];
240   Если (Buffer.MappedBuffer != nullptr)
242     Вызывает check(RHICmdList)
243     Вызывает Buffer.Unlock(*RHICmdList)
245   Иначе
245     Если (GGlobalBufferNumFramesUnusedThreshold && !Buffer.AllocatedByteCount)
247       Операция — ++Buffer.NumFramesUnused
248       Если (Buffer.NumFramesUnused >= GGlobalBufferNumFramesUnusedThreshold)
251         Вызывает Buffer.Release()
252         Вызывает BufferPool->Buffers.RemoveAtSwap(BufferIndex)
253         Операция — --BufferIndex
254         Операция — --NumBuffers
```

<a id="sym-1519802"></a>

## FGlobalDynamicReadBuffer::Commit

Source/Runtime/RenderCore/Private/DynamicBufferAllocator.cpp, строка 260 · function

```
void FGlobalDynamicReadBuffer::Commit(FRHICommandListImmediate & RHICmdListImmediate)
```

AST · строки 260–284

```
262 Объявляет — UE::TScopeLock ScopeLock(Mutex);
264 Вызывает RemoveUnusedBuffers(RHICmdList, FloatBufferPool)
265 Записывает в FloatBufferPool->CurrentBuffer значение nullptr
267 Вызывает RemoveUnusedBuffers(RHICmdList, Int32BufferPool)
268 Записывает в Int32BufferPool->CurrentBuffer значение nullptr
270 Вызывает RemoveUnusedBuffers(RHICmdList, UInt32BufferPool)
271 Записывает в UInt32BufferPool->CurrentBuffer значение nullptr
273 Вызывает RemoveUnusedBuffers(RHICmdList, HalfBufferPool)
274 Записывает в HalfBufferPool->CurrentBuffer значение nullptr
276 Если (RHICmdList)
278   Вызывает RHICmdList->FinishRecording()
279   Вызывает RHICmdListImmediate.QueueAsyncCommandListSubmit(RHICmdList)
280   Записывает в RHICmdList значение nullptr
283 Записывает в TotalAllocatedSinceLastCommit значение 0
```

<a id="sym-1519803"></a>

## DynamicRenderScaling::FHeuristicSettings::IsEnabled

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 16 · function

```
bool DynamicRenderScaling::FHeuristicSettings::IsEnabled() const
```

Результат определяет оператор > для левого операнда BudgetMs и правого операнда 0.0f.

AST · строки 16–19

```
18 Возвращает BudgetMs > 0.0f
```

<a id="sym-1519804"></a>

## DynamicRenderScaling::FHeuristicSettings::GetTargetedMs

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 21 · function

```
float DynamicRenderScaling::FHeuristicSettings::GetTargetedMs(float InBudgetMs) const
```

AST · строки 21–25

```
23 Вызывает check(IsEnabled())
24 Возвращает InBudgetMs * (1.0f - TargetedHeadRoom)
```

<a id="sym-1519805"></a>

## DynamicRenderScaling::FHeuristicSettings::EstimateCostScale

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 27 · function

```
float DynamicRenderScaling::FHeuristicSettings::EstimateCostScale(float ResolutionFraction) const
```

AST · строки 27–43

```
29 Объявляет — float Cost = ResolutionFraction;
30 Если (Model == EHeuristicModel::Linear)
32   Записывает в Cost значение ResolutionFraction
34 Иначе
34   Если (Model == EHeuristicModel::Quadratic)
36     Записывает в Cost значение ResolutionFraction * ResolutionFraction
38   Иначе
40     Вызывает unimplemented()
42 Возвращает Cost
```

<a id="sym-1519806"></a>

## DynamicRenderScaling::FHeuristicSettings::EstimateResolutionFactor

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 45 · function

```
float DynamicRenderScaling::FHeuristicSettings::EstimateResolutionFactor(float TargetedMS,float TimingMs) const
```

AST · строки 45–62

```
47 Объявляет — float S = 1.0f;
48 Если (Model == EHeuristicModel::Linear)
50   Записывает в S значение TargetedMS / TimingMs
52 Иначе
52   Если (Model == EHeuristicModel::Quadratic)
54     Записывает в S значение FMath::Sqrt(TargetedMS / TimingMs)
56   Иначе
58     Вызывает unimplemented()
61 Возвращает S
```

<a id="sym-1519807"></a>

## DynamicRenderScaling::FHeuristicSettings::CorrectNewResolutionFraction

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 64 · function

```
float DynamicRenderScaling::FHeuristicSettings::CorrectNewResolutionFraction(float CurrentResolutionFraction,float NewResolutionFraction,float ResolutionFractionScale) const
```

AST · строки 64–85

```
67 Если (NewResolutionFraction > CurrentResolutionFraction)
69   Записывает в NewResolutionFraction значение FMath::Lerp( CurrentResolutionFraction, NewResolutionFraction, IncreaseAmortizationFactor)
75 Если (FractionQuantization <= 0)
77   Возвращает FMath::Clamp(NewResolutionFraction, MinResolutionFraction * ResolutionFractionScale, MaxResolutionFraction * ResolutionFractionScale)
80 Объявляет — float Lerp = FMath::Clamp((NewResolutionFraction - MinResolutionFraction * ResolutionFractionScale) / (MaxResolutionFraction * ResolutionFractionScale - MinResolutionFraction * ResolutionFractionScale), 0.0f, 1.0f);
81 Объявляет — int32 Quantization = FMath::RoundToZero(Lerp * FractionQuantization);
82 Объявляет — float NewLerp = float(Quantization) / float(FractionQuantization);
84 Возвращает FMath::Lerp(MinResolutionFraction, MaxResolutionFraction, Lerp) * ResolutionFractionScale
```

<a id="sym-1519808"></a>

## DynamicRenderScaling::FHeuristicSettings::DoesResolutionChangeEnough

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 87 · function

```
bool DynamicRenderScaling::FHeuristicSettings::DoesResolutionChangeEnough(float CurrentResolutionFraction,float NewResolutionFraction,bool bCanChangeResolution) const
```

AST · строки 87–101

```
89 Если (ChangeThreshold == 0.0f)
91   Возвращает true
94 Объявляет — float IncreaseResolutionFractionThreshold = CurrentResolutionFraction * (1.0f + ChangeThreshold);
95 Объявляет — float DecreaseResolutionFractionThreshold = CurrentResolutionFraction * (1.0f - ChangeThreshold);
96 Возвращает bCanChangeResolution && ( (NewResolutionFraction > IncreaseResolutionFractionThreshold) || (NewResolutionFraction < DecreaseResolutionFractionThreshold) || (NewResolutionFraction != CurrentResolutionFraction && NewResolutionFraction == MinResolutionFraction) || (NewResolutionFraction != CurrentResolutionFraction && NewResolutionFraction == MaxResolutionFraction))
```

<a id="sym-1519809"></a>

## DynamicRenderScaling::FHeuristicSettings::EstimateTimeFactor

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 103 · function

```
float DynamicRenderScaling::FHeuristicSettings::EstimateTimeFactor(float CurrentResolutionFraction,float NewResolutionFraction) const
```

AST · строки 103–121

```
105 Объявляет — float R = NewResolutionFraction / CurrentResolutionFraction;
107 Если (Model == EHeuristicModel::Linear)
109   Возвращает R
111 Иначе
111   Если (Model == EHeuristicModel::Quadratic)
113     Возвращает R * R
115   Иначе
117     Вызывает unimplemented()
120 Возвращает 1.0f
```

<a id="sym-1519810"></a>

## DynamicRenderScaling::FBudget::FBudget

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 123 · function

```
DynamicRenderScaling::FBudget::FBudget(const TCHAR * InName,FHeuristicSettings (* InHeuristicSettingsGetter)(void))
```

AST · строки 123–153

```
124 Инициализирует — : Name(InName) , HeuristicSettingsGetter(InHeuristicSettingsGetter) , GlobalListLink(this)
128 Вызывает check(InName)
130 Вызывает AnsiName.SetNumZeroed(FCString::Strlen(InName) + 1)
131 Вызывает FCStringAnsi::Strncpy(AnsiName.GetData(), TCHAR_TO_ANSI(InName), AnsiName.Num())
133 Вызывает GlobalListLink.LinkHead(FBudget::GetGlobalList())
134 Записывает в BudgetId значение GRDSGlobalListLinkSize
135 Операция — GRDSGlobalListLinkSize++
137 Ветка препроцессора — #if !UE_BUILD_SHIPPING
138   Если (GRDSGlobalListLinkSize > TMap<float>::kInlineAllocatedBudgets)
140     Вызывает UE_LOGF(LogRendererCore, Warning, "Consider bumping DynamicRenderScaling::TMap::kInlineAlloactedBudgets to %d.", GRDSGlobalListLinkSize)
144 Ветка препроцессора — #if STATS
145   Записывает в StatId_TargetMs значение FDynamicStats::CreateStatIdDouble<STAT_GROUP_TO_FStatGroup(STATGROUP_RenderScaling)>(FString::Printf(TEXT("%s_TargetMs"), InName))
146   Записывает в StatId_MeasuredMs значение FDynamicStats::CreateStatIdDouble<STAT_GROUP_TO_FStatGroup(STATGROUP_RenderScaling)>(FString::Printf(TEXT("%s_MeasuredMs"), InName))
147   Записывает в StatId_MinScaling значение FDynamicStats::CreateStatIdDouble<STAT_GROUP_TO_FStatGroup(STATGROUP_RenderScaling)>(FString::Printf(TEXT("%s_MinFraction"), InName))
148   Записывает в StatId_MaxScaling значение FDynamicStats::CreateStatIdDouble<STAT_GROUP_TO_FStatGroup(STATGROUP_RenderScaling)>(FString::Printf(TEXT("%s_MaxFraction"), InName))
149   Записывает в StatId_CurrentScaling значение FDynamicStats::CreateStatIdDouble<STAT_GROUP_TO_FStatGroup(STATGROUP_RenderScaling)>(FString::Printf(TEXT("%s_Fraction"), InName))
152 Записывает в CachedSettings значение (*HeuristicSettingsGetter)()
```

<a id="sym-1519811"></a>

## DynamicRenderScaling::FBudget::~FBudget

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 155 · function

```
DynamicRenderScaling::FBudget::~FBudget()
```

AST · строки 155–159

```
157 Операция — GRDSGlobalListLinkSize--
158 Вызывает GlobalListLink.Unlink()
```

<a id="sym-1519812"></a>

## DynamicRenderScaling::FBudget::GetGlobalList

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 162 · function

```
TLinkedList<FBudget * > * & DynamicRenderScaling::FBudget::GetGlobalList()
```

Границы Ctags · строки 162–166

```
164 Объявляет — static TLinkedList<FBudget*>* GDynamicScalingBudgetsList = nullptr;
165 Возвращает GDynamicScalingBudgetsList
```

<a id="sym-1519813"></a>

## DynamicRenderScaling::DynamicRenderScaling::FBudget::GetGlobalListSize

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 169 · function

```
int32 DynamicRenderScaling::DynamicRenderScaling::FBudget::GetGlobalListSize()
```

Границы Ctags · строки 169–172

```
171 Возвращает GRDSGlobalListLinkSize
```

<a id="sym-1519814"></a>

## DynamicRenderScaling::UpdateHeuristicsSettings

Source/Runtime/RenderCore/Private/DynamicRenderScaling.cpp, строка 174 · function

```
void DynamicRenderScaling::UpdateHeuristicsSettings()
```

AST · строки 174–183

```
176 Вызывает check(IsInRenderingThread())
177 Цикл — for (TLinkedList<DynamicRenderScaling::FBudget*>::TIterator BudgetIt(DynamicRenderScaling::FBudget::GetGlobalList()); BudgetIt; BudgetIt.Next())
179   Объявляет — DynamicRenderScaling::FBudget& Budget = **BudgetIt;
180   Записывает в Budget.CachedSettings значение (*Budget.HeuristicSettingsGetter)()
181   Вызывает check(Budget.CachedSettings.Model != EHeuristicModel::Unknown)
```

<a id="sym-1519815"></a>

## FExtensibleUniformBufferTypeRegistry::FExtensibleUniformBufferTypeRegistry

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 38 · function

```
FExtensibleUniformBufferTypeRegistry::FExtensibleUniformBufferTypeRegistry(const TCHAR * InLayoutName,const TCHAR * InStructTypeName,const TCHAR * InShaderVariableName,const TCHAR * InStaticSlotName,const ANSICHAR * InFileName,const int32 InFileLine,const uint64 InMaxStructSize)
```

AST · строки 38–59

```
46 Инициализирует — : Impl(new FImpl)
48 Записывает в Impl->LayoutName значение InLayoutName
49 Записывает в Impl->StructTypeName значение InStructTypeName
50 Записывает в Impl->ShaderVariableName значение InShaderVariableName
51 Записывает в Impl->StaticSlotName значение InStaticSlotName
52 Записывает в Impl->FileName значение InFileName
53 Записывает в Impl->FileLine значение InFileLine
54 Записывает в Impl->MaxStructSize значение InMaxStructSize
56 Ветка препроцессора — #if !UE_BUILD_SHIPPING
57   Вызывает FImpl::Instances.Add(Impl)
```

<a id="sym-1519816"></a>

## FExtensibleUniformBufferTypeRegistry::~FExtensibleUniformBufferTypeRegistry

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 61 · function

```
FExtensibleUniformBufferTypeRegistry::~FExtensibleUniformBufferTypeRegistry()
```

AST · строки 61–67

```
63 Ветка препроцессора — #if !UE_BUILD_SHIPPING
64   Вызывает FImpl::Instances.Remove(Impl)
66 Операция — delete Impl
```

<a id="sym-1519817"></a>

## __anon9c4c5ab80102

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 75 · function

```
__anon9c4c5ab80102(FOutputDevice& Ar)
```

Лямбда AST · строки 75–109

```
74 Захват лямбды — []
76 Вызывает Ar.Log(TEXT("ExtensibleUniformBuffers:"))
77 Перебор — for (const FExtensibleUniformBufferTypeRegistry::FImpl* Registry : FExtensibleUniformBufferTypeRegistry::FImpl::Instances)
79   Объявляет — uint32 BytesUsed = 0;
80   Перебор — for (const FExtensibleUniformBufferTypeRegistry::FMemberInfo& Member : Registry->MemberInfos)
82     Объявляет — const FShaderParametersMetadata* Metadata = Member.Metadata;
83     Записывает в BytesUsed значение FMath::Max(BytesUsed, Member.Offset + Member.Metadata->GetSize())
86   Вызывает Ar.Logf(TEXT("  - TypeName: '%s'"), Registry->StructTypeName)
87   Вызывает Ar.Logf(TEXT("    LayoutName: '%s'"), Registry->LayoutName)
88   Вызывает Ar.Logf(TEXT("    ShaderVariableName: '%s'"), Registry->ShaderVariableName)
89   Вызывает Ar.Logf(TEXT("    StaticSlotName: '%s'"), Registry->StaticSlotName)
90   Вызывает Ar.Logf(TEXT("    FileName: '%s'"), StringCast<TCHAR>(Registry->FileName).Get())
91   Вызывает Ar.Logf(TEXT("    FileLine: %d"), Registry->FileLine)
92   Вызывает Ar.Logf(TEXT("    MaxStructSize: %d"), Registry->MaxStructSize)
93   Вызывает Ar.Logf(TEXT("    SizeUsed: %d"), BytesUsed)
94   Вызывает Ar.Logf(TEXT("    Members: %s"), TEXT(""))
96   Перебор — for (const FExtensibleUniformBufferTypeRegistry::FMemberInfo& Member : Registry->MemberInfos)
98     Объявляет — const FShaderParametersMetadata* Metadata = Member.Metadata;
100     Вызывает Ar.Logf(TEXT("      - Name: '%s'"), *Member.Name)
101     Вызывает Ar.Logf(TEXT("        TypeName: '%s'"), Metadata->GetStructTypeName())
102     Вызывает Ar.Logf(TEXT("        Id: %d"), Member.Id)
103     Вызывает Ar.Logf(TEXT("        Offset: %d"), Member.Offset)
104     Вызывает Ar.Logf(TEXT("        Size: %d"), Metadata->GetSize())
105     Вызывает Ar.Logf(TEXT("        FileName: '%s'"), StringCast<TCHAR>(Metadata->GetFileName()).Get())
106     Вызывает Ar.Logf(TEXT("        FileLine: %d"), Metadata->GetFileLine())
```

<a id="sym-1519818"></a>

## FExtensibleUniformBufferTypeRegistry::RegisterMember

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 113 · function

```
FExtensibleUniformBufferTypeRegistry::FMemberId FExtensibleUniformBufferTypeRegistry::RegisterMember(const TCHAR * Name,const FShaderParametersMetadata & Metadata,FShaderParameterStructConstructor Factory)
```

AST · строки 113–126

```
116 Вызывает check(Impl->StructMetaData == nullptr)
118 Объявляет — int NewMemberInfoIndex = Impl->MemberInfos.Emplace();
119 Объявляет — FMemberInfo& NewMember = Impl->MemberInfos[NewMemberInfoIndex];
120 Записывает в NewMember.Id значение NewMemberInfoIndex
121 Записывает в NewMember.Name значение Name
122 Записывает в NewMember.Offset значение -1
123 Записывает в NewMember.Metadata значение &Metadata
124 Записывает в NewMember.DefaultValueFactory значение Factory
125 Возвращает NewMemberInfoIndex
```

<a id="sym-1519819"></a>

## FExtensibleUniformBufferMemberRegistration::CommitAll

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 128 · function

```
void FExtensibleUniformBufferMemberRegistration::CommitAll()
```

AST · строки 128–135

```
130 Перебор — for (FExtensibleUniformBufferMemberRegistration* Instance : GetInstances())
132   Вызывает Instance->Commit()
134 Вызывает GetInstances().Empty()
```

<a id="sym-1519820"></a>

## FExtensibleUniformBufferMemberRegistration::GetInstances

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 138 · function

```
TArray<FExtensibleUniformBufferMemberRegistration * > & FExtensibleUniformBufferMemberRegistration::GetInstances()
```

Границы Ctags · строки 138–146

```
141 Если (GExtensibleUniformBufferMemberRegistrationInstances == nullptr)
143   Записывает в GExtensibleUniformBufferMemberRegistrationInstances значение new TArray<FExtensibleUniformBufferMemberRegistration*>()
145 Возвращает *GExtensibleUniformBufferMemberRegistrationInstances
```

<a id="sym-1519821"></a>

## FExtensibleUniformBufferMemberRegistration::Register

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 148 · function

```
void FExtensibleUniformBufferMemberRegistration::Register(FExtensibleUniformBufferMemberRegistration & Entry)
```

AST · строки 148–151

```
150 Вызывает GetInstances().Add(&Entry)
```

<a id="sym-1519822"></a>

## FExtensibleUniformBufferTypeRegistry::GetStructMetadata

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 153 · function

```
FShaderParametersMetadata * FExtensibleUniformBufferTypeRegistry::GetStructMetadata()
```

AST · строки 153–191

```
155 Если (Impl->StructMetaData)
157   Возвращает Impl->StructMetaData
160 Вызывает FExtensibleUniformBufferMemberRegistration::CommitAll()
163 Объявляет — TArray<FMemberInfo*> SortedMembers;
164 Вызывает SortedMembers.Reserve(Impl->MemberInfos.Num())
165 Перебор — for (FMemberInfo& Member : Impl->MemberInfos)
167   Вызывает SortedMembers.Emplace(&Member)
169 Вызывает Algo::SortBy(SortedMembers, &FMemberInfo::Name)
171 Объявляет — FShaderParametersMetadataBuilder Builder{};
173 Перебор — for (FMemberInfo* Member : SortedMembers)
175   Записывает в Member->Offset значение Builder.AddNestedStruct(*Member->Name, Member->Metadata)
178 Записывает в Impl->StructMetaData значение Builder.Build( FShaderParametersMetadata::EUseCase::UniformBuffer, EUniformBufferBindingFlags::StaticAndShader, Impl->LayoutName, Impl->StructTypeName, Impl->ShaderVariableName, Impl->StaticSlotName, Impl->FileName, Impl->FileLine )
188 Вызывает checkf(Impl->StructMetaData->GetSize() <= Impl->MaxStructSize, TEXT("The total size of the extensible uniform buffer members exceeds the storage capacity of the parameter struct. Increase the capacity. Use 'r.PrintExtensibleUBs' for details."))
190 Возвращает Impl->StructMetaData
```

<a id="sym-1519823"></a>

## FExtensibleUniformBufferBase::FExtensibleUniformBufferBase

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 197 · function

```
FExtensibleUniformBufferBase::FExtensibleUniformBufferBase(FParameterTypeAdaptor & InParameterTypeAdaptor)
```

AST · строки 197–203

```
198 Инициализирует — : ParameterTypeAdaptor(InParameterTypeAdaptor) , MemberHasBeenSet(false, ParameterTypeAdaptor.Registry.Impl->MemberInfos.Num())
201 Вызывает CachedData.Init(0, ParameterTypeAdaptor.StructMetadata.GetSize())
202 Вызывает check(Align(CachedData.GetData(), SHADER_PARAMETER_STRUCT_ALIGNMENT) == CachedData.GetData())
```

<a id="sym-1519824"></a>

## FExtensibleUniformBufferBase::Set

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 205 · function

```
bool FExtensibleUniformBufferBase::Set(const FMemberId MemberId,const void * Value,const int32 ValueSize)
```

AST · строки 205–224

```
207 Объявляет — const TArray<FRegistry::FMemberInfo>& MemberInfos = ParameterTypeAdaptor.Registry.Impl->MemberInfos;
209 Вызывает check(MemberId >= 0 && MemberId < MemberInfos.Num())
210 Объявляет — const FRegistry::FMemberInfo& MemberInfo = MemberInfos[MemberId];
211 Вызывает check(MemberInfo.Metadata->GetSize() == ValueSize)
212 Вызывает check((MemberInfo.Offset + ValueSize) <= CachedData.Num())
214 Записывает в MemberHasBeenSet[MemberId] значение true
216 Объявляет — uint8_t* MemberDataPtr = &CachedData[MemberInfo.Offset];
217 Если (FPlatformMemory::Memcmp(MemberDataPtr, Value, ValueSize) != 0)
219   Записывает в bAnyMemberDirty значение true
220   Вызывает FPlatformMemory::Memcpy(MemberDataPtr, Value, ValueSize)
221   Возвращает true
223 Возвращает false
```

<a id="sym-1519825"></a>

## FExtensibleUniformBufferBase::Get

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 226 · function

```
const void * FExtensibleUniformBufferBase::Get(const FMemberId MemberId,const int32 ValueSize) const
```

AST · строки 226–241

```
228 Объявляет — const TArray<FRegistry::FMemberInfo>& MemberInfos = ParameterTypeAdaptor.Registry.Impl->MemberInfos;
230 Вызывает check(MemberId >= 0 && MemberId < MemberInfos.Num())
231 Объявляет — const FRegistry::FMemberInfo& MemberInfo = MemberInfos[MemberId];
232 Вызывает check(MemberInfo.Metadata->GetSize() == ValueSize)
233 Вызывает check((MemberInfo.Offset + ValueSize) <= CachedData.Num())
235 Если (!MemberHasBeenSet[MemberId])
237   Возвращает nullptr
240 Возвращает &CachedData[MemberInfo.Offset]
```

<a id="sym-1519826"></a>

## FExtensibleUniformBufferBase::GetOrDefault

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 243 · function

```
const void * FExtensibleUniformBufferBase::GetOrDefault(const FMemberId MemberId,const int32 ValueSize,FRDGBuilder & GraphBuilder)
```

AST · строки 243–261

```
245 Объявляет — const TArray<FRegistry::FMemberInfo>& MemberInfos = ParameterTypeAdaptor.Registry.Impl->MemberInfos;
247 Вызывает check(MemberId >= 0 && MemberId < MemberInfos.Num())
248 Объявляет — const FRegistry::FMemberInfo& MemberInfo = MemberInfos[MemberId];
249 Вызывает check(MemberInfo.Metadata->GetSize() == ValueSize)
250 Вызывает check((MemberInfo.Offset + ValueSize) <= CachedData.Num())
252 Объявляет — uint8* Offset = &CachedData[MemberInfo.Offset];
253 Если (!MemberHasBeenSet[MemberId])
255   Вызывает check((MemberInfo.Offset + MemberInfo.Metadata->GetSize()) <= static_cast<uint32>(CachedData.Num()))
256   Вызывает MemberInfo.DefaultValueFactory(Offset, *MemberInfo.Metadata, GraphBuilder)
257   Записывает в MemberHasBeenSet[MemberId] значение true
260 Возвращает Offset
```

<a id="sym-1519827"></a>

## FExtensibleUniformBufferBase::GetBufferGeneric

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 263 · function

```
FRDGUniformBuffer * FExtensibleUniformBufferBase::GetBufferGeneric(FRDGBuilder & GraphBuilder)
```

AST · строки 263–289

```
265 Вызывает check(IsInRenderingThread())
267 Объявляет — const TArray<FRegistry::FMemberInfo>& MemberInfos = ParameterTypeAdaptor.Registry.Impl->MemberInfos;
268 Если (Buffer == nullptr || bAnyMemberDirty)
270   Цикл — for (int MemberIndex = 0; MemberIndex < MemberInfos.Num(); ++MemberIndex)
272     Объявляет — const FRegistry::FMemberInfo& MemberInfo = MemberInfos[MemberIndex];
273     Если (!MemberHasBeenSet[MemberIndex])
276       Объявляет — uint8* Offset = &CachedData[MemberInfo.Offset];
278       Вызывает check((MemberInfo.Offset + MemberInfo.Metadata->GetSize()) <= static_cast<uint32>(CachedData.Num()))
279       Вызывает MemberInfo.DefaultValueFactory(Offset, *MemberInfo.Metadata, GraphBuilder)
280       Записывает в MemberHasBeenSet[MemberIndex] значение true
284   Записывает в Buffer значение ParameterTypeAdaptor.BuildRDGUniformBuffer(GraphBuilder, *this)
286   Записывает в bAnyMemberDirty значение false
288 Возвращает Buffer
```

<a id="sym-1519828"></a>

## FExtensibleUniformBufferBase::GetBufferRHI

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 291 · function

```
FRHIUniformBuffer * FExtensibleUniformBufferBase::GetBufferRHI(FRDGBuilder & GraphBuilder)
```

AST · строки 291–296

```
294 Вызывает GetBufferGeneric(GraphBuilder)
295 Возвращает GraphBuilder.ConvertToExternalUniformBuffer(Buffer)
```

<a id="sym-1519829"></a>

## FExtensibleUniformBufferBase::GetDebugInfo

Source/Runtime/RenderCore/Private/ExtensibleUniformBuffer.cpp, строка 299 · function

```
TArray<FExtensibleUniformBufferBase::FDebugMemberInfo> FExtensibleUniformBufferBase::GetDebugInfo() const
```

AST · строки 299–311

```
301 Объявляет — TArray<FExtensibleUniformBufferBase::FDebugMemberInfo> DebugInfo;
302 Перебор — for (const auto& Member : ParameterTypeAdaptor.StructMetadata.GetMembers())
304   Объявляет — FExtensibleUniformBufferBase::FDebugMemberInfo Info;
305   Записывает в Info.ShaderType значение Member.GetShaderType()
306   Записывает в Info.Name значение Member.GetName()
307   Записывает в Info.Data значение &CachedData[Member.GetOffset()]
308   Вызывает DebugInfo.Add(Info)
310 Возвращает DebugInfo
```

<a id="sym-1519830"></a>

## IsGBufferPackingEqual

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 24 · function

```
bool IsGBufferPackingEqual(const FGBufferPacking & Lhs,const FGBufferPacking & Rhs)
```

AST · строки 24–35

```
26 Возвращает Lhs.bFull == Rhs.bFull && Lhs.bIsValid == Rhs.bIsValid && Lhs.TargetIndex == Rhs.TargetIndex && Lhs.DstBitStart == Rhs.DstBitStart && Lhs.DstChannelIndex == Rhs.DstChannelIndex && Lhs.SrcBitStart == Rhs.SrcBitStart && Lhs.SrcChannelIndex == Rhs.SrcChannelIndex && Lhs.BitNum == Rhs.BitNum
```

<a id="sym-1519831"></a>

## IsGBufferItemEqual

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 37 · function

```
bool IsGBufferItemEqual(const FGBufferItem & Lhs,const FGBufferItem & Rhs)
```

AST · строки 37–53

```
39 Цикл — for (int32 I = 0; I < FGBufferItem::MaxPacking; I++)
41   Объявляет — const bool bSame = IsGBufferPackingEqual(Lhs.Packing[I], Rhs.Packing[I]);
42   Если (!bSame)
44     Возвращает false
48 Возвращает Lhs.bIsValid == Rhs.bIsValid && Lhs.bQuantizationBias == Rhs.bQuantizationBias && Lhs.BufferSlot == Rhs.BufferSlot && Lhs.Compression == Rhs.Compression && Lhs.Checker == Rhs.Checker
```

<a id="sym-1519832"></a>

## IsMobileDeferred

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 55 · function

```
bool IsMobileDeferred(const FGBufferParams & Params)
```

AST · строки 55–58

```
57 Возвращает IsMobilePlatform(Params.ShaderPlatform) && IsMobileDeferredShadingEnabled(Params.ShaderPlatform)
```

<a id="sym-1519833"></a>

## IsGBufferInfoEqual

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 60 · function

```
bool IsGBufferInfoEqual(const FGBufferInfo & Lhs,const FGBufferInfo & Rhs)
```

AST · строки 60–84

```
62 Если (Lhs.NumTargets != Rhs.NumTargets)
64   Возвращает false
67 Цикл — for (int32 I = 0; I < Lhs.NumTargets; I++)
69   Если (!(Lhs.Targets[I] == Rhs.Targets[I]))
71     Возвращает false
75 Цикл — for (int32 I = 0; I < GBS_Num; I++)
77   Если (!IsGBufferItemEqual(Lhs.Slots[I], Rhs.Slots[I]))
79     Возвращает false
83 Возвращает true
```

<a id="sym-1519834"></a>

## FetchGBufferSlots

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 87 · function

```
TArray<EGBufferSlot> FetchGBufferSlots(bool bHasVelocity,bool bHasTangent,bool bHasPrecShadowFactor)
```

AST · строки 87–120

```
89 Объявляет — TArray < EGBufferSlot > NeededSlots;
91 Вызывает NeededSlots.Push(GBS_SceneColor)
92 Вызывает NeededSlots.Push(GBS_WorldNormal)
93 Вызывает NeededSlots.Push(GBS_PerObjectGBufferData)
94 Вызывает NeededSlots.Push(GBS_Metallic)
95 Вызывает NeededSlots.Push(GBS_Specular)
96 Вызывает NeededSlots.Push(GBS_Roughness)
97 Вызывает NeededSlots.Push(GBS_ShadingModelId)
98 Вызывает NeededSlots.Push(GBS_SelectiveOutputMask)
99 Вызывает NeededSlots.Push(GBS_BaseColor)
102 Вызывает NeededSlots.Push(GBS_GenericAO)
104 Если (bHasVelocity)
106   Вызывает NeededSlots.Push(GBS_Velocity)
108 Если (bHasPrecShadowFactor)
110   Вызывает NeededSlots.Push(GBS_PrecomputedShadowFactor)
112 Если (bHasTangent)
114   Вызывает NeededSlots.Push(GBS_WorldTangent)
115   Вызывает NeededSlots.Push(GBS_Anisotropy)
117 Вызывает NeededSlots.Push(GBS_CustomData)
119 Возвращает NeededSlots
```

<a id="sym-1519835"></a>

## FindGBufferTargetByName

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 124 · function

```
int32 FindGBufferTargetByName(const FGBufferInfo & GBufferInfo,const FString & Name)
```

AST · строки 124–135

```
126 Цикл — for (int32 I = 0; I < GBufferInfo.NumTargets; I++)
128   Если (GBufferInfo.Targets[I].TargetName.Compare(Name) == 0)
130     Возвращает I
134 Возвращает -1
```

<a id="sym-1519836"></a>

## FindGBufferBindingByName

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 137 · function

```
FGBufferBinding FindGBufferBindingByName(const FGBufferInfo & GBufferInfo,const FString & Name,EShaderPlatform ShaderPlatform)
```

AST · строки 137–202

```
139 Объявляет — const int32 Index = FindGBufferTargetByName(GBufferInfo, Name);
141 Объявляет — FGBufferBinding Binding;
143 Если (Index >= 0)
145   Объявляет — const FGBufferTarget& Target = GBufferInfo.Targets[Index];
147   Объявляет — EPixelFormat PixelFormat = PF_Unknown;
149   Выбор ветви — switch (Target.TargetType)
151     Ветка GBT_Unorm_16_16
152       Записывает в PixelFormat значение PF_G16R16
153       Выходит из ближайшего цикла или switch — break;
154     Ветка GBT_Unorm_8_8_8_8
155       Записывает в PixelFormat значение PF_B8G8R8A8
156       Выходит из ближайшего цикла или switch — break;
157     Ветка GBT_Unorm_11_11_10
158       Записывает в PixelFormat значение PF_FloatR11G11B10
159       Выходит из ближайшего цикла или switch — break;
160     Ветка GBT_Unorm_10_10_10_2
161       Записывает в PixelFormat значение PF_A2B10G10R10
162       Выходит из ближайшего цикла или switch — break;
163     Ветка GBT_Unorm_16_16_16_16
164       Записывает в PixelFormat значение PF_A16B16G16R16
165       Выходит из ближайшего цикла или switch — break;
166     Ветка GBT_Float_16_16
167       Записывает в PixelFormat значение PF_G16R16F
168       Выходит из ближайшего цикла или switch — break;
169     Ветка GBT_Float_16_16_16_16
170       Записывает в PixelFormat значение PF_FloatRGBA
171       Выходит из ближайшего цикла или switch — break;
172     Ветка GBT_Float_32
173       Записывает в PixelFormat значение PF_R32_FLOAT
174       Выходит из ближайшего цикла или switch — break;
175     Ветка GBT_Invalid
176     Ветка default
177       Вызывает check(0)
178       Выходит из ближайшего цикла или switch — break;
181   Записывает в Binding.Index значение Index
182   Записывает в Binding.Format значение PixelFormat
183   Записывает в Binding.Flags значение TexCreate_ShaderResource | TexCreate_RenderTargetable
185   Если (Target.bIsSrgb)
187     Обновляет Binding.Flags операцией |= с TexCreate_SRGB
190   Если (DoesPlatformSupportNanite(ShaderPlatform, true))
192     Обновляет Binding.Flags операцией |= с TexCreate_UAV
194     Если (UseNaniteFastTileClear())
196       Обновляет Binding.Flags операцией |= с TexCreate_DisableDCC
201 Возвращает Binding
```

<a id="sym-1519837"></a>

## FetchLegacyGBufferInfo

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 247 · function

```
FGBufferInfo FetchLegacyGBufferInfo(const FGBufferParams & Params)
```

AST · строки 247–553

```
249 Объявляет — FGBufferInfo Info = {};
251 Вызывает check(!Params.bHasVelocity || !Params.bHasTangent)
253 Объявляет — bool bStaticLighting = Params.bHasPrecShadowFactor;
255 Объявляет — int32 TargetLighting = 0;
256 Объявляет — int32 TargetGBufferA = 1;
257 Объявляет — int32 TargetGBufferB = 2;
258 Объявляет — int32 TargetGBufferC = 3;
259 Объявляет — int32 TargetGBufferD = -1;
260 Объявляет — int32 TargetGBufferE = -1;
261 Объявляет — int32 TargetGBufferF = -1;
262 Объявляет — int32 TargetVelocity = -1;
263 Объявляет — int32 TargetSeparatedMainDirLight = -1;
266 Если (Substrate::IsSubstrateEnabled() && !Substrate::IsSubstrateBlendableGBufferEnabled(Params.ShaderPlatform))
268   Записывает в TargetGBufferA значение -1
269   Записывает в TargetGBufferB значение -1
270   Записывает в TargetGBufferC значение -1
272   Записывает в Info.NumTargets значение 1
273   Если (Params.bHasVelocity)
275     Записывает в TargetVelocity значение Info.NumTargets++
277   Если (Params.bHasPrecShadowFactor)
279     Записывает в TargetGBufferE значение Info.NumTargets++
281   Если (Params.bHasSingleLayerWaterSeparatedMainLight)
283     Записывает в TargetSeparatedMainDirLight значение Info.NumTargets++
288   Вызывает Info.Targets[TargetLighting].Init(GBT_Unorm_11_11_10, TEXT("Lighting"), false, true, true, true)
289   Записывает в Info.Slots[GBS_SceneColor] значение FGBufferItem(GBS_SceneColor, GBC_Raw_Float_11_11_10, GBCH_Both)
290   Записывает в Info.Slots[GBS_SceneColor].Packing[0] значение FGBufferPacking(TargetLighting, 0, 0)
291   Записывает в Info.Slots[GBS_SceneColor].Packing[1] значение FGBufferPacking(TargetLighting, 1, 1)
292   Записывает в Info.Slots[GBS_SceneColor].Packing[2] значение FGBufferPacking(TargetLighting, 2, 2)
294   Если (Params.bHasVelocity)
296     Вызывает Info.Targets[TargetVelocity].Init(Params.bUsesVelocityDepth ? GBT_Unorm_16_16_16_16 : (IsAndroidOpenGLESPlatform(Params.ShaderPlatform) ? GBT_Float_16_16 : GBT_Unorm_16_16), TEXT("Velocity"), false, true, true, false)
297     Записывает в Info.Slots[GBS_Velocity] значение FGBufferItem(GBS_Velocity, Params.bUsesVelocityDepth ? GBC_Raw_Float_16_16_16_16 : GBC_Raw_Float_16_16, GBCH_Both)
298     Записывает в Info.Slots[GBS_Velocity].Packing[0] значение FGBufferPacking(TargetVelocity, 0, 0)
299     Записывает в Info.Slots[GBS_Velocity].Packing[1] значение FGBufferPacking(TargetVelocity, 1, 1)
301     Если (Params.bUsesVelocityDepth)
303       Записывает в Info.Slots[GBS_Velocity].Packing[2] значение FGBufferPacking(TargetVelocity, 2, 2)
304       Записывает в Info.Slots[GBS_Velocity].Packing[3] значение FGBufferPacking(TargetVelocity, 3, 3)
308   Если (Params.bHasPrecShadowFactor)
310     Вызывает Info.Targets[TargetGBufferE].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferE"), false, true, true, false)
311     Записывает в Info.Slots[GBS_PrecomputedShadowFactor] значение FGBufferItem(GBS_PrecomputedShadowFactor, GBC_Raw_Unorm_8_8_8_8, GBCH_Both)
312     Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[0] значение FGBufferPacking(TargetGBufferE, 0, 0)
313     Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[1] значение FGBufferPacking(TargetGBufferE, 1, 1)
314     Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[2] значение FGBufferPacking(TargetGBufferE, 2, 2)
315     Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[3] значение FGBufferPacking(TargetGBufferE, 3, 3)
319   Если (Params.bHasSingleLayerWaterSeparatedMainLight)
321     Записывает в Info.Slots[GBS_SeparatedMainDirLight] значение FGBufferItem(GBS_SeparatedMainDirLight, GBC_Raw_Float_11_11_10, GBCH_Both)
322     Записывает в Info.Slots[GBS_SeparatedMainDirLight].Packing[0] значение FGBufferPacking(TargetSeparatedMainDirLight, 0, 0)
323     Записывает в Info.Slots[GBS_SeparatedMainDirLight].Packing[1] значение FGBufferPacking(TargetSeparatedMainDirLight, 1, 1)
324     Записывает в Info.Slots[GBS_SeparatedMainDirLight].Packing[2] значение FGBufferPacking(TargetSeparatedMainDirLight, 2, 2)
327   Возвращает Info
330 Если (Params.bHasVelocity == 0 && Params.bHasTangent == 0)
332   Записывает в Info.NumTargets значение Params.bHasPrecShadowFactor ? 6 : 5
334 Иначе
336   Записывает в Info.NumTargets значение Params.bHasPrecShadowFactor ? 7 : 6
340 Объявляет — const bool bHighPrecisionGBuffers = (Params.LegacyFormatIndex >= EGBufferFormat_Force16BitsPerChannel);
342 Объявляет — const bool bEnforce8BitPerChannel = (Params.LegacyFormatIndex == EGBufferFormat_Force8BitsPerChannel);
344 Объявляет — EGBufferType NormalGBufferFormatTarget = bHighPrecisionGBuffers ? GBT_Float_16_16_16_16 : GBT_Unorm_10_10_10_2;
345 Объявляет — EGBufferCompression NormalGBufferFormatChannel = bHighPrecisionGBuffers ? GBC_EncodeNormal_Normal_16_16_16 : GBC_EncodeNormal_Normal_10_10_10;
347 Если (bEnforce8BitPerChannel)
349   Записывает в NormalGBufferFormatTarget значение GBT_Unorm_8_8_8_8
350   Записывает в NormalGBufferFormatChannel значение GBC_EncodeNormal_Normal_8_8_8
352 Иначе
352   Если (Params.LegacyFormatIndex == EGBufferFormat_HighPrecisionNormals)
354     Записывает в NormalGBufferFormatTarget значение GBT_Float_16_16_16_16
355     Записывает в NormalGBufferFormatChannel значение GBC_EncodeNormal_Normal_16_16_16
358 Объявляет — const EGBufferType DiffuseAndSpecularGBufferFormat = bHighPrecisionGBuffers ? GBT_Float_16_16_16_16 : GBT_Unorm_8_8_8_8;
359 Объявляет — const EGBufferCompression DiffuseGBufferChannel = bHighPrecisionGBuffers ? GBC_Raw_Float_16_16_16 : GBC_Raw_Unorm_8_8_8;
360 Объявляет — const EGBufferCompression SpecularGBufferChannel = bHighPrecisionGBuffers ? GBC_Raw_Float_16 : GBC_Raw_Unorm_8;
362 Вызывает Info.Targets[0].Init(GBT_Unorm_11_11_10, TEXT("Lighting"), false, true, true, true)
363 Вызывает Info.Targets[1].Init(NormalGBufferFormatTarget,TEXT("GBufferA"), false, true, true, true)
364 Вызывает Info.Targets[2].Init(DiffuseAndSpecularGBufferFormat, TEXT("GBufferB"), false, true, true, true)
366 Объявляет — const bool bLegacyAlbedoSrgb = true;
367 Вызывает Info.Targets[3].Init(DiffuseAndSpecularGBufferFormat, TEXT("GBufferC"), bLegacyAlbedoSrgb && !bHighPrecisionGBuffers, true, true, true)
370 Если (Params.bHasVelocity == 0 && Params.bHasTangent == 0)
372   Записывает в TargetGBufferD значение 4
373   Вызывает Info.Targets[4].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferD"), false, true, true, true)
375   Если (Params.bHasPrecShadowFactor)
377     Записывает в TargetGBufferE значение 5
378     Вызывает Info.Targets[5].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferE"), false, true, true, true)
381 Иначе
381   Если (Params.bHasVelocity)
383     Записывает в TargetVelocity значение 4
384     Записывает в TargetGBufferD значение 5
387     Вызывает Info.Targets[4].Init(Params.bUsesVelocityDepth ? GBT_Unorm_16_16_16_16 : (IsAndroidOpenGLESPlatform(Params.ShaderPlatform) ? GBT_Float_16_16 : GBT_Unorm_16_16), TEXT("Velocity"), false, true, true, false)
388     Вызывает Info.Targets[5].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferD"), false, true, true, true)
390     Если (Params.bHasPrecShadowFactor)
392       Записывает в TargetGBufferE значение 6
393       Вызывает Info.Targets[6].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferE"), false, true, true, false)
396   Иначе
396     Если (Params.bHasTangent)
398       Записывает в TargetGBufferF значение 4
399       Записывает в TargetGBufferD значение 5
400       Вызывает Info.Targets[4].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferF"), false, true, true, true)
401       Вызывает Info.Targets[5].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferD"), false, true, true, true)
402       Если (Params.bHasPrecShadowFactor)
404         Записывает в TargetGBufferE значение 6
405         Вызывает Info.Targets[6].Init(GBT_Unorm_8_8_8_8, TEXT("GBufferE"), false, true, true, true)
408     Иначе
411       Вызывает check(0)
415 Записывает в TargetSeparatedMainDirLight значение TargetGBufferD
419 Записывает в Info.Slots[GBS_SceneColor] значение FGBufferItem(GBS_SceneColor, GBC_Raw_Float_11_11_10, GBCH_Both)
420 Записывает в Info.Slots[GBS_SceneColor].Packing[0] значение FGBufferPacking(TargetLighting, 0, 0)
421 Записывает в Info.Slots[GBS_SceneColor].Packing[1] значение FGBufferPacking(TargetLighting, 1, 1)
422 Записывает в Info.Slots[GBS_SceneColor].Packing[2] значение FGBufferPacking(TargetLighting, 2, 2)
424 Записывает в Info.Slots[GBS_WorldNormal] значение FGBufferItem(GBS_WorldNormal, NormalGBufferFormatChannel, GBCH_Both)
425 Записывает в Info.Slots[GBS_WorldNormal].Packing[0] значение FGBufferPacking(TargetGBufferA, 0, 0)
426 Записывает в Info.Slots[GBS_WorldNormal].Packing[1] значение FGBufferPacking(TargetGBufferA, 1, 1)
427 Записывает в Info.Slots[GBS_WorldNormal].Packing[2] значение FGBufferPacking(TargetGBufferA, 2, 2)
429 Записывает в Info.Slots[GBS_PerObjectGBufferData] значение FGBufferItem(GBS_PerObjectGBufferData, GBC_Raw_Unorm_2, GBCH_Both)
430 Записывает в Info.Slots[GBS_PerObjectGBufferData].Packing[0] значение FGBufferPacking(TargetGBufferA, 0, 3)
432 Ветка препроцессора — #if 1
433   Записывает в Info.Slots[GBS_Metallic] значение FGBufferItem(GBS_Metallic, SpecularGBufferChannel, GBCH_Both)
434   Записывает в Info.Slots[GBS_Metallic].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 0)
436   Записывает в Info.Slots[GBS_Specular] значение FGBufferItem(GBS_Specular, SpecularGBufferChannel, GBCH_Both)
437   Записывает в Info.Slots[GBS_Specular].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 1)
439   Записывает в Info.Slots[GBS_Roughness] значение FGBufferItem(GBS_Roughness, SpecularGBufferChannel, GBCH_Both)
440   Записывает в Info.Slots[GBS_Roughness].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 2)
441   Ветка препроцессора — #else
442     Записывает в Info.Slots[GBS_Metallic] значение FGBufferItem(GBS_Metallic, GBC_Packed_Quantized_4, GBCH_Both)
443     Записывает в Info.Slots[GBS_Metallic].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 0, 0, 0, 4)
445     Записывает в Info.Slots[GBS_Specular] значение FGBufferItem(GBS_Specular, GBC_Packed_Quantized_4, GBCH_Both)
446     Записывает в Info.Slots[GBS_Specular].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 0, 0, 4, 4)
448     Записывает в Info.Slots[GBS_Roughness] значение FGBufferItem(GBS_Roughness, GBC_Packed_Quantized_4, GBCH_Both)
449     Записывает в Info.Slots[GBS_Roughness].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 1, 0, 0, 4)
453 Записывает в Info.Slots[GBS_ShadingModelId] значение FGBufferItem(GBS_ShadingModelId, GBC_Bits_4, GBCH_Both)
454 Записывает в Info.Slots[GBS_ShadingModelId].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 3, 0, 0, 4)
457 Записывает в Info.Slots[GBS_SelectiveOutputMask] значение FGBufferItem(GBS_SelectiveOutputMask, GBC_Bits_4, GBCH_Both)
458 Записывает в Info.Slots[GBS_SelectiveOutputMask].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 3, 0, 4, 4)
461 Ветка препроцессора — #if 1
462   Объявляет — EGBufferCompression BaseColorCompression = GBC_Invalid;
464   Записывает в Info.Slots[GBS_BaseColor] значение FGBufferItem(GBS_BaseColor, DiffuseGBufferChannel, GBCH_Both)
465   Записывает в Info.Slots[GBS_BaseColor].Packing[0] значение FGBufferPacking(TargetGBufferC, 0, 0)
466   Записывает в Info.Slots[GBS_BaseColor].Packing[1] значение FGBufferPacking(TargetGBufferC, 1, 1)
467   Записывает в Info.Slots[GBS_BaseColor].Packing[2] значение FGBufferPacking(TargetGBufferC, 2, 2)
468   Ветка препроцессора — #elif 0
470     Записывает в Info.Slots[GBS_BaseColor] значение FGBufferItem(GBS_BaseColor, GBC_Packed_Color_5_6_5, GBCH_Both)
471     Записывает в Info.Slots[GBS_BaseColor].bQuantizationBias значение true
472     Записывает в Info.Slots[GBS_BaseColor].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 0, 0, 0, 5)
473     Записывает в Info.Slots[GBS_BaseColor].Packing[1] значение FGBufferPacking(TargetGBufferB, 1, 1, 0, 0, 6)
474     Записывает в Info.Slots[GBS_BaseColor].Packing[2] значение FGBufferPacking(TargetGBufferB, 2, 2, 0, 0, 5)
475     Ветка препроцессора — #elif 0
477       Записывает в Info.Slots[GBS_BaseColor] значение FGBufferItem(GBS_BaseColor, GBC_Packed_Color_5_6_5, GBCH_Both)
478       Записывает в Info.Slots[GBS_BaseColor].bQuantizationBias значение true
479       Записывает в Info.Slots[GBS_BaseColor].Packing[0] значение FGBufferPacking(TargetGBufferC, 0, 0, 0, 0, 5)
480       Записывает в Info.Slots[GBS_BaseColor].Packing[1] значение FGBufferPacking(TargetGBufferC, 1, 0, 0, 5, 3)
481       Записывает в Info.Slots[GBS_BaseColor].Packing[2] значение FGBufferPacking(TargetGBufferC, 1, 1, 3, 5, 3)
482       Записывает в Info.Slots[GBS_BaseColor].Packing[3] значение FGBufferPacking(TargetGBufferC, 2, 1, 0, 0, 5)
483       Ветка препроцессора — #elif 1
485         Записывает в Info.Slots[GBS_BaseColor] значение FGBufferItem(GBS_BaseColor, GBC_Packed_Color_4_4_4_Sqrt, GBCH_Both)
486         Записывает в Info.Slots[GBS_BaseColor].bQuantizationBias значение true
487         Записывает в Info.Slots[GBS_BaseColor].Packing[0] значение FGBufferPacking(TargetGBufferB, 0, 1, 0, 4, 4)
488         Записывает в Info.Slots[GBS_BaseColor].Packing[1] значение FGBufferPacking(TargetGBufferB, 1, 2, 0, 0, 4)
489         Записывает в Info.Slots[GBS_BaseColor].Packing[2] значение FGBufferPacking(TargetGBufferB, 2, 2, 0, 4, 4)
490         Ветка препроцессора — #else
492           Записывает в Info.Slots[GBS_BaseColor] значение FGBufferItem(GBS_BaseColor, GBC_Packed_Color_3_3_2_Sqrt, GBCH_Both)
493           Записывает в Info.Slots[GBS_BaseColor].bQuantizationBias значение true
494           Записывает в Info.Slots[GBS_BaseColor].Packing[0] значение FGBufferPacking(TargetGBufferC, 0, 0, 0, 0, 3)
495           Записывает в Info.Slots[GBS_BaseColor].Packing[1] значение FGBufferPacking(TargetGBufferC, 1, 0, 0, 3, 3)
496           Записывает в Info.Slots[GBS_BaseColor].Packing[2] значение FGBufferPacking(TargetGBufferC, 2, 0, 0, 6, 2)
500 Записывает в Info.Slots[GBS_GenericAO] значение FGBufferItem(GBS_GenericAO, GBC_Raw_Unorm_8, GBCH_Both)
501 Записывает в Info.Slots[GBS_GenericAO].Packing[0] значение FGBufferPacking(TargetGBufferC, 0, 3)
505 Если (Params.bHasVelocity)
507   Записывает в Info.Slots[GBS_Velocity] значение FGBufferItem(GBS_Velocity, Params.bUsesVelocityDepth ? GBC_Raw_Float_16_16_16_16 : GBC_Raw_Float_16_16, GBCH_Both)
508   Записывает в Info.Slots[GBS_Velocity].Packing[0] значение FGBufferPacking(TargetVelocity, 0, 0)
509   Записывает в Info.Slots[GBS_Velocity].Packing[1] значение FGBufferPacking(TargetVelocity, 1, 1)
511   Если (Params.bUsesVelocityDepth)
513     Записывает в Info.Slots[GBS_Velocity].Packing[2] значение FGBufferPacking(TargetVelocity, 2, 2)
514     Записывает в Info.Slots[GBS_Velocity].Packing[3] значение FGBufferPacking(TargetVelocity, 3, 3)
517 Если (Params.bHasPrecShadowFactor)
519   Записывает в Info.Slots[GBS_PrecomputedShadowFactor] значение FGBufferItem(GBS_PrecomputedShadowFactor, GBC_Raw_Unorm_8_8_8_8, GBCH_Both)
520   Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[0] значение FGBufferPacking(TargetGBufferE, 0, 0)
521   Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[1] значение FGBufferPacking(TargetGBufferE, 1, 1)
522   Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[2] значение FGBufferPacking(TargetGBufferE, 2, 2)
523   Записывает в Info.Slots[GBS_PrecomputedShadowFactor].Packing[3] значение FGBufferPacking(TargetGBufferE, 3, 3)
525 Если (Params.bHasTangent)
527   Записывает в Info.Slots[GBS_WorldTangent] значение FGBufferItem(GBS_WorldTangent, GBC_Raw_Unorm_8_8_8, GBCH_Both)
528   Записывает в Info.Slots[GBS_WorldTangent].Packing[0] значение FGBufferPacking(TargetGBufferF, 0, 0)
529   Записывает в Info.Slots[GBS_WorldTangent].Packing[1] значение FGBufferPacking(TargetGBufferF, 1, 1)
530   Записывает в Info.Slots[GBS_WorldTangent].Packing[2] значение FGBufferPacking(TargetGBufferF, 2, 2)
532   Записывает в Info.Slots[GBS_Anisotropy] значение FGBufferItem(GBS_Anisotropy, GBC_Raw_Unorm_8, GBCH_Both)
533   Записывает в Info.Slots[GBS_Anisotropy].Packing[0] значение FGBufferPacking(TargetGBufferF, 0, 3)
537 Записывает в Info.Slots[GBS_CustomData] значение FGBufferItem(GBS_CustomData, GBC_Raw_Unorm_8_8_8_8, GBCH_Both)
538 Записывает в Info.Slots[GBS_CustomData].Packing[0] значение FGBufferPacking(TargetGBufferD, 0, 0)
539 Записывает в Info.Slots[GBS_CustomData].Packing[1] значение FGBufferPacking(TargetGBufferD, 1, 1)
540 Записывает в Info.Slots[GBS_CustomData].Packing[2] значение FGBufferPacking(TargetGBufferD, 2, 2)
541 Записывает в Info.Slots[GBS_CustomData].Packing[3] значение FGBufferPacking(TargetGBufferD, 3, 3)
544 Если (Params.bHasSingleLayerWaterSeparatedMainLight)
546   Записывает в Info.Slots[GBS_SeparatedMainDirLight] значение FGBufferItem(GBS_SeparatedMainDirLight, GBC_Raw_Float_11_11_10, GBCH_Both)
547   Записывает в Info.Slots[GBS_SeparatedMainDirLight].Packing[0] значение FGBufferPacking(TargetSeparatedMainDirLight, 0, 0)
548   Записывает в Info.Slots[GBS_SeparatedMainDirLight].Packing[1] значение FGBufferPacking(TargetSeparatedMainDirLight, 1, 1)
549   Записывает в Info.Slots[GBS_SeparatedMainDirLight].Packing[2] значение FGBufferPacking(TargetSeparatedMainDirLight, 2, 2)
552 Возвращает Info
```

<a id="sym-1519838"></a>

## FetchMobileGBufferInfo

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 556 · function

```
FGBufferInfo FetchMobileGBufferInfo(const FGBufferParams & Params)
```

AST · строки 556–584

```
559 Объявляет — FGBufferInfo Info = FetchLegacyGBufferInfo(Params);
562 Объявляет — bool bUsingPixelLocalStorage = IsAndroidOpenGLESPlatform(Params.ShaderPlatform) && GSupportsPixelLocalStorage && GSupportsShaderDepthStencilFetch;
563 Если (bUsingPixelLocalStorage)
565   Записывает в Info.NumTargets значение 1
567 Иначе
569   Записывает в Info.NumTargets значение 4
570   Если (MobileUsesExtendedGBuffer(Params.ShaderPlatform))
572     Операция — Info.NumTargets++
575   Если (MobileRequiresSceneDepthAux(Params.ShaderPlatform))
578     Вызывает Info.Targets[Info.NumTargets].Init(GBT_Float_32, TEXT("DepthAux"), false, true, true, false)
579     Операция — Info.NumTargets++
583 Возвращает Info
```

<a id="sym-1519839"></a>

## FetchFullGBufferInfo

Source/Runtime/RenderCore/Private/GBufferInfo.cpp, строка 586 · function

```
FGBufferInfo FetchFullGBufferInfo(const FGBufferParams & Params)
```

AST · строки 586–597

```
589 Если (IsMobileDeferred(Params))
591   Возвращает FetchMobileGBufferInfo(Params)
593 Иначе
595   Возвращает FetchLegacyGBufferInfo(Params)
```

<a id="sym-1519840"></a>

## FGPUDebugCrashUtilsCS::SHADER_PARAMETER_RDG_TEXTURE_UAV

Source/Runtime/RenderCore/Private/GPUDebugCrashUtils.cpp, строка 26 · function

```
FParameters, FGPUDebugCrashUtilsCS::SHADER_PARAMETER_RDG_TEXTURE_UAV(RWTexture2D<uint>,PageFaultUAV)
```

Границы Ctags · строки 26–33

```
31 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
32 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE"), FComputeShaderUtils::kGolden2DGroupSize)
```

<a id="sym-1519841"></a>

## ScheduleGPUDebugCrash

Source/Runtime/RenderCore/Private/GPUDebugCrashUtils.cpp, строка 39 · function

```
void ScheduleGPUDebugCrash(FRDGBuilder & GraphBuilder)
```

AST · строки 39–94

```
41 Объявляет — FGPUDebugCrashUtilsCS::FPermutationDomain PermutationVector;
42 Вызывает PermutationVector.Set<FGPUDebugCrashUtilsCS::FPlatformBreakRequested>(EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_PlatformBreak))
43 Вызывает PermutationVector.Set<FGPUDebugCrashUtilsCS::FAssertRequested>(EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_Assert))
44 Вызывает PermutationVector.Set<FGPUDebugCrashUtilsCS::FHangRequested>(EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_Hang))
46 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FGPUDebugCrashUtilsCS>(PermutationVector);
47 Объявляет — FGPUDebugCrashUtilsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGPUDebugCrashUtilsCS::FParameters>();
48 Объявляет — ETextureCreateFlags TexFlags = TexCreate_UAV | TexCreate_ShaderResource | TexCreate_NoFastClear | TexCreate_RenderTargetable;
49 Объявляет — FRDGTextureDesc CreateInfo = FRDGTextureDesc::Create2D( FIntPoint(64, 64), EPixelFormat::PF_R32_UINT, FClearValueBinding::None, TexFlags);
56 Если (EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_PageFault))
58   Обновляет CreateInfo.Flags операцией |= с TexCreate_Invalid
61 Объявляет — FRDGTextureRef PageFaultUAV = GraphBuilder.CreateTexture(CreateInfo, TEXT("GPUDebugCrashUtils.PageFaultUAV"));
62 Записывает в PassParameters->PageFaultUAV значение GraphBuilder.CreateUAV(PageFaultUAV)
64 Объявляет — FString CrashTypeString = EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_PageFault) ? TEXT("PageFault") : TEXT("Hang");
65 Если (EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_PlatformBreak))
67   Записывает в CrashTypeString значение TEXT("PlatformBreak")
70 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GPUDebugCrash_%s_%s", EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Queue_Compute) ? TEXT("ComputeQueue") : TEXT("DirectQueue"), *CrashTypeString)
74 Если (EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Type_CmdListCorruption))
76   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("GPUDebugCrashCmdCorruption"), ERDGPassFlags::None, [](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.GpuHangCommandListCorruption(); })
85 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GPUDebugCrash"), (EnumHasAnyFlags(GRHIGlobals.TriggerGPUCrash, ERequestedGPUCrash::Queue_Compute) ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute) | ERDGPassFlags::NeverCull, ComputeShader, PassParameters, FIntVector(1, 1, 1) )
93 Записывает в GRHIGlobals.TriggerGPUCrash значение ERequestedGPUCrash::None
```

<a id="sym-1519842"></a>

## ScheduleGPUDebugCrash::__anon9e4192800102

Source/Runtime/RenderCore/Private/GPUDebugCrashUtils.cpp, строка 80 · function

```
ScheduleGPUDebugCrash::__anon9e4192800102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Вызывает RHICmdList.GpuHangCommandListCorruption()
```

<a id="sym-1519843"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGPUMessaging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1519844"></a>

## FClearMessageBufferCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 16 · prototype

```
FClearMessageBufferCS::DECLARE_GLOBAL_SHADER(FClearMessageBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1519845"></a>

## GPUMessage::FSystem::RegisterHandler

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 55 · function

```
FSocket GPUMessage::FSystem::RegisterHandler(const TSharedPtr<FHandler> & Handler)
```

AST · строки 55–62

```
57 Объявляет — FScopeLock Lock(&AccessCS);
58 Объявляет — const FMessageId MessageId(NextMessageId++);
59 Вызывает check(!MessageHandlers.Contains(MessageId))
60 Вызывает MessageHandlers.Add(MessageId, Handler)
61 Возвращает FSocket(MessageId)
```

<a id="sym-1519846"></a>

## GPUMessage::FSystem::RemoveHandler

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 64 · function

```
void GPUMessage::FSystem::RemoveHandler(FMessageId MessageId)
```

AST · строки 64–70

```
66 Объявляет — FScopeLock Lock(&AccessCS);
67 Вызывает check(MessageId.IsValid())
68 Вызывает check(MessageHandlers.Contains(MessageId))
69 Вызывает MessageHandlers.Remove(MessageId)
```

<a id="sym-1519847"></a>

## GPUMessage::FSystem::BeginMessageScope

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 72 · function

```
void GPUMessage::FSystem::BeginMessageScope(FRDGBuilder & GraphBuilder)
```

AST · строки 72–100

```
74 Вызывает check(MessageBuffer == nullptr)
75 Объявляет — FScopeLock Lock(&AccessCS);
77 Вызывает PollMessages()
79 Если (MessageHandlers.IsEmpty())
81   Завершает вызов без значения
84 Объявляет — const int32 MaxBufferSize = GetMaxBufferSize();
86 Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), MaxBufferSize);
87 Обновляет Desc.Usage операцией |= с EBufferUsageFlags::SourceCopy
88 Записывает в MessageBuffer значение GraphBuilder.CreateBuffer(Desc, TEXT("GPUMessageManager.MessageBuffer"))
90 Объявляет — FParameters& Parameters = GraphBuilder.Blackboard.Create<FParameters>();
91 Записывает в Parameters.GPUMessageDataBuffer значение GraphBuilder.CreateUAV(MessageBuffer)
92 Записывает в Parameters.GPUMessageDataBufferSize значение MaxBufferSize
94 Объявляет — TShaderMapRef<FClearMessageBufferCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
96 Объявляет — FClearMessageBufferCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FClearMessageBufferCS::FParameters>();
97 Записывает в PassParameters->GPUMessageDataBuffer значение Parameters.GPUMessageDataBuffer
99 Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("ClearGPUMessageBuffer"), ComputeShader, PassParameters, FIntVector(1, 1, 1))
```

<a id="sym-1519848"></a>

## GPUMessage::FSystem::EndMessageScope

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 102 · function

```
void GPUMessage::FSystem::EndMessageScope(FRDGBuilder & GraphBuilder)
```

AST · строки 102–128

```
104 Объявляет — FScopeLock Lock(&AccessCS);
106 Если (MessageHandlers.IsEmpty())
108   Вызывает check(MessageBuffer == nullptr)
109   Завершает вызов без значения
112 Вызывает check(MessageBuffer != nullptr)
114 Объявляет — FRHIGPUBufferReadback* GPUBufferReadback = nullptr;
115 Если (!MessageReadbackBuffersReady.IsEmpty())
117   Записывает в GPUBufferReadback значение MessageReadbackBuffersReady.Pop()
119 Иначе
121   Записывает в GPUBufferReadback значение new FRHIGPUBufferReadback(TEXT("GPUMessageManager.Readback"))
124 Вызывает AddEnqueueCopyPass(GraphBuilder, GPUBufferReadback, MessageBuffer, 0u)
125 Вызывает MessageReadbackBuffersInUse.Add(GPUBufferReadback)
127 Записывает в MessageBuffer значение nullptr
```

<a id="sym-1519849"></a>

## GPUMessage::FSystem::PollMessages

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 131 · function

```
void GPUMessage::FSystem::PollMessages()
```

AST · строки 131–234

```
133 Цикл — for (int32 Index = 0; Index < MessageReadbackBuffersInUse.Num();)
135   Объявляет — FRHIGPUBufferReadback* GPUBufferReadback = MessageReadbackBuffersInUse[Index];
137   Если (GPUBufferReadback->IsReady())
139     Объявляет — const int32 MaxBufferSize = GetMaxBufferSize();
141     Объявляет — const uint32* BufferPtr = (const uint32*)GPUBufferReadback->Lock(MaxBufferSize * sizeof(uint32));
142     Объявляет — int32 ValidRangeEnd = (int32)BufferPtr[0] + 1;
144     Объявляет — const int32 OriginalValidRangeEnd = ValidRangeEnd;
145     Записывает в ValidRangeEnd значение FMath::Min(ValidRangeEnd, MaxBufferSize)
146     Вызывает ensureMsgf(ValidRangeEnd == OriginalValidRangeEnd, TEXT("GPU messages size %d exceeded maximum size %d. Results have been truncated."), OriginalValidRangeEnd, MaxBufferSize)
148     Если (GLogAllMessages != 0)
150       Объявляет — FString LogMessage;
152       Вызывает LogMessage.Appendf(TEXT("\nMessage Buffer[0] = %u;\n"), BufferPtr[0])
154       Если (ValidRangeEnd != OriginalValidRangeEnd)
156         Вызывает LogMessage.Appendf(TEXT("GPU messages size %d exceeded maximum size %d. Results have been truncated.\n"), OriginalValidRangeEnd, MaxBufferSize)
160       Цикл — for (int32 ReadOffset = 1; ReadOffset < ValidRangeEnd - 1; )
162         Объявляет — const FMessageId MessageId(BufferPtr[ReadOffset]);
163         Объявляет — int32 PayloadNumUints = (int32)BufferPtr[ReadOffset + 1];
165         Объявляет — const int32 OriginalPayloadNumUints = PayloadNumUints;
166         Записывает в PayloadNumUints значение FMath::Min(PayloadNumUints, ValidRangeEnd - ReadOffset - 2)
168         Вызывает LogMessage.Appendf(TEXT("  Message[Offset: %d, ID: %d, PayloadSize: %d, "), ReadOffset, MessageId.GetIndexUnchecked(), OriginalPayloadNumUints)
170         Если (PayloadNumUints != OriginalPayloadNumUints)
172           Вызывает LogMessage.Appendf(TEXT("!payload size %d exceeds buffer size (ReadOffset=%d, ValidRangeEnd=%d), truncated to %d!, "), OriginalPayloadNumUints, ReadOffset, ValidRangeEnd, PayloadNumUints)
175         Если (auto Handler = MessageHandlers.Find(MessageId))
177           Вызывает LogMessage.Appendf(TEXT("Name: %s]"), (*Handler)->GetName())
179         Иначе
181           Вызывает LogMessage.Append(TEXT("<Unknown>]"))
184         Если (PayloadNumUints > 0)
186           Вызывает LogMessage.Append(TEXT(" Payload: { "))
187           Цикл — for (int32 PayloadIndex = 0; PayloadIndex < PayloadNumUints; ++PayloadIndex)
189             Вызывает LogMessage.Appendf(TEXT("%u%s"), BufferPtr[ReadOffset + 2 + PayloadIndex], PayloadIndex + 1 == PayloadNumUints ? TEXT("") : TEXT(", "))
191           Вызывает LogMessage.Append(TEXT(" }"))
194         Вызывает LogMessage.Append(TEXT("\n"))
197         Обновляет ReadOffset операцией += с PayloadNumUints + 2
200       Вызывает UE_LOGF(LogGPUMessaging, Log, "%ls", *LogMessage)
203     Объявляет — int32 ReadOffset;
204     Цикл — for (ReadOffset = 1; ReadOffset < ValidRangeEnd - 1; )
206       Объявляет — const FMessageId MessageId(BufferPtr[ReadOffset]);
207       Объявляет — int32 PayloadNumUints = (int32)BufferPtr[ReadOffset + 1];
209       Объявляет — const int32 OriginalPayloadNumUints = PayloadNumUints;
210       Записывает в PayloadNumUints значение FMath::Min(PayloadNumUints, ValidRangeEnd - ReadOffset - 2)
211       Вызывает ensureMsgf(PayloadNumUints == OriginalPayloadNumUints, TEXT("GPU message payload size %d exceeds buffer size (ReadOffset=%d, ValidRangeEnd=%d), truncated to %d."), OriginalPayloadNumUints, ReadOffset, ValidRangeEnd, PayloadNumUints)
213       Если (auto Handler = MessageHandlers.Find(MessageId))
215         Вызывает (*Handler)->Execute(FReader(MessageId, PayloadNumUints, &BufferPtr[ReadOffset + 2]))
219       Обновляет ReadOffset операцией += с PayloadNumUints + 2
222     Вызывает ensureMsgf(ReadOffset == ValidRangeEnd, TEXT("Garbage at the end of the GPU message buffer, ReadOffset=%d, ValidRangeEnd=%d"), ReadOffset, ValidRangeEnd)
224     Вызывает GPUBufferReadback->Unlock()
226     Вызывает MessageReadbackBuffersInUse.RemoveAt(Index)
227     Вызывает MessageReadbackBuffersReady.Push(GPUBufferReadback)
229   Иначе
231     Операция — ++Index
```

<a id="sym-1519850"></a>

## GPUMessage::FSystem::ReleaseRHI

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 236 · function

```
void GPUMessage::FSystem::ReleaseRHI()
```

AST · строки 236–253

```
238 Объявляет — FScopeLock Lock(&AccessCS);
240 Вызывает check(MessageBuffer == nullptr)
242 Перебор — for (FRHIGPUBufferReadback* ReadbackBuffer : MessageReadbackBuffersInUse)
244   Операция — delete ReadbackBuffer
246 Вызывает MessageReadbackBuffersInUse.Empty()
248 Перебор — for (FRHIGPUBufferReadback* ReadbackBuffer : MessageReadbackBuffersReady)
250   Операция — delete ReadbackBuffer
252 Вызывает MessageReadbackBuffersReady.Empty()
```

<a id="sym-1519851"></a>

## GPUMessage::FSystem::GetMaxBufferSize

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 255 · function

```
int32 GPUMessage::FSystem::GetMaxBufferSize() const
```

AST · строки 255–255

```
255 Возвращает GMaxBufferSize * 1024
```

<a id="sym-1519852"></a>

## GPUMessage::FSocket::Reset

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 268 · function

```
void GPUMessage::FSocket::Reset()
```

AST · строки 268–276

```
270 Если (MessageId.IsValid() && GSystem.IsInitialized())
272   Вызывает GSystem.RemoveHandler(MessageId)
275 Записывает в MessageId значение FMessageId::Null
```

<a id="sym-1519853"></a>

## GPUMessage::FScope::FScope

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 280 · function

```
GPUMessage::FScope::FScope(FRDGBuilder & InGraphBuilder)
```

AST · строки 280–286

```
281 Инициализирует — : GraphBuilder(InGraphBuilder)
283 Вызывает checkf(!bRecursionCheck, TEXT("GPUMessage::FScope (GPU_MESSAGE_SCOPE) has already been pushed. Only one scope can be active at a time."))
284 Записывает в bRecursionCheck значение true
285 Вызывает GSystem.BeginMessageScope(InGraphBuilder)
```

<a id="sym-1519854"></a>

## GPUMessage::FScope::~FScope

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 288 · function

```
GPUMessage::FScope::~FScope()
```

AST · строки 288–292

```
290 Вызывает GSystem.EndMessageScope(GraphBuilder)
291 Записывает в bRecursionCheck значение false
```

<a id="sym-1519855"></a>

## GPUMessage::RegisterHandler

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 294 · function

```
FSocket GPUMessage::RegisterHandler(const TSharedPtr<FHandler> & Handler)
```

Возвращает результат GSystem.RegisterHandler с аргументами Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает GSystem.RegisterHandler(Handler)
```

<a id="sym-1519856"></a>

## GPUMessage::GetShaderParameters

Source/Runtime/RenderCore/Private/GPUMessaging.cpp, строка 299 · function

```
FParameters GPUMessage::GetShaderParameters(FRDGBuilder & GraphBuilder)
```

AST · строки 299–304

```
301 Объявляет — const FParameters* Parameters = GraphBuilder.Blackboard.Get<FParameters>();
302 Вызывает checkf(Parameters, TEXT("Shader parameters not initialized. GPUMessage::GetShaderParameters may only be called within a GPU_MESSAGE_SCOPE."))
303 Возвращает *Parameters
```

<a id="sym-1519857"></a>

## FGenerateMipsCS::SHADER_PARAMETER

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 26 · function

```
FParameters, FGenerateMipsCS::SHADER_PARAMETER(FVector2f,TexelSize)
```

Границы Ctags · строки 26–35

```
34 Вызывает OutEnvironment.SetDefine(TEXT("GENMIPS_COMPUTE"), 1)
```

<a id="sym-1519858"></a>

## FGenerateMipsVS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 43 · prototype

```
FGenerateMipsVS::DECLARE_GLOBAL_SHADER(FGenerateMipsVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1519859"></a>

## FGenerateMipsVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 44 · prototype

```
FGenerateMipsVS::SHADER_USE_PARAMETER_STRUCT(FGenerateMipsVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1519860"></a>

## FGenerateMipsVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 47 · function

```
void FGenerateMipsVS::ModifyCompilationEnvironment(const FShaderPermutationParameters &,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 47–50

```
49 Вызывает OutEnvironment.SetDefine(TEXT("GENMIPS_COMPUTE"), 0)
```

<a id="sym-1519861"></a>

## FGenerateMipsPS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 58 · prototype

```
FGenerateMipsPS::DECLARE_GLOBAL_SHADER(FGenerateMipsPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1519862"></a>

## FGenerateMipsPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 59 · prototype

```
FGenerateMipsPS::SHADER_USE_PARAMETER_STRUCT(FGenerateMipsPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1519863"></a>

## FGenerateMipsPS::SHADER_PARAMETER

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 62 · function

```
FParameters, FGenerateMipsPS::SHADER_PARAMETER(float,Level)
```

Границы Ctags · строки 62–71

```
70 Вызывает OutEnvironment.SetDefine(TEXT("GENMIPS_COMPUTE"), 0)
```

<a id="sym-1519864"></a>

## FBuildIndirectDispatchArgsBufferCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 81 · function

```
FBuildIndirectDispatchArgsBufferCS FBuildIndirectDispatchArgsBufferCS::SHADER_USE_PARAMETER_STRUCT(FBuildIndirectDispatchArgsBufferCS,FGlobalShader)
```

Границы Ctags · строки 81–94

```
93 Вызывает OutEnvironment.SetDefine(TEXT("GENMIPS_COMPUTE"), 1)
```

<a id="sym-1519865"></a>

## FGenerateMipsIndirectCS::SHADER_PARAMETER

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 110 · function

```
FParameters, FGenerateMipsIndirectCS::SHADER_PARAMETER(FVector2f,TexelSize)
```

Границы Ctags · строки 110–120

```
119 Вызывает OutEnvironment.SetDefine(TEXT("GENMIPS_COMPUTE"), 1)
```

<a id="sym-1519866"></a>

## RDG_TEXTURE_ACCESS

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 126 · function

```
FGenerateMipsRHIImplParameters, RDG_TEXTURE_ACCESS(Texture,ERHIAccess::CopyDest)
```

Границы Ctags · строки 126–198

```
131 Вызывает check(Texture)
132 Вызывает check(Sampler)
134 Объявляет — const FRDGTextureDesc& TextureDesc = Texture->Desc;
136 Объявляет — auto ShaderMap = GetGlobalShaderMap(FeatureLevel);
137 Объявляет — TShaderMapRef<FGenerateMipsVS> VertexShader(ShaderMap);
138 Объявляет — TShaderMapRef<FGenerateMipsPS> PixelShader(ShaderMap);
140 Объявляет — int32 SliceCount = 1;
142 Объявляет — FRDGTextureSRVDesc SRVDesc(Texture);
143 Записывает в SRVDesc.NumMipLevels значение 1
145 Если (TextureDesc.Dimension == ETextureDimension::TextureCube)
147   Записывает в SliceCount значение ECubeFace::CubeFace_MAX
149   Записывает в SRVDesc.DimensionOverride значение ETextureDimension::Texture2DArray
150   Записывает в SRVDesc.NumArraySlices значение 1
154 Цикл — for (uint8 MipLevel = 1, MipCount = TextureDesc.NumMips; MipLevel < MipCount; ++MipLevel)
156   Объявляет — const uint32 InputMipLevel = MipLevel - 1;
158   Объявляет — const FIntPoint DestTextureSize( FMath::Max(TextureDesc.Extent.X >> MipLevel, 1), FMath::Max(TextureDesc.Extent.Y >> MipLevel, 1));
162   Записывает в SRVDesc.MipLevel значение InputMipLevel
164   Цикл — for (int32 SliceIndex = 0; SliceIndex < SliceCount; ++SliceIndex)
166     Записывает в SRVDesc.FirstArraySlice значение SliceIndex
168     Объявляет — FGenerateMipsPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGenerateMipsPS::FParameters>();
169     Записывает в PassParameters->Level значение InputMipLevel
170     Записывает в PassParameters->MipInSRV значение GraphBuilder.CreateSRV(SRVDesc)
171     Записывает в PassParameters->MipSampler значение Sampler
172     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(Texture, ERenderTargetLoadAction::ELoad, MipLevel, SliceCount > 1 ? SliceIndex : INDEX_NONE)
174     Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("GenerateMips DestMipLevel=%d Slice=%d", MipLevel, SliceIndex), PassParameters, ERDGPassFlags::Raster, [VertexShader, PixelShader, PassParameters, DestTextureSize](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)DestTextureSize.X, (float)DestTextureSize.Y, 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.BlendState = TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleStrip; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList, 1); })
```

<a id="sym-1519867"></a>

## RDG_TEXTURE_ACCESS::__anon5e36486f0102

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 179 · function

```
RDG_TEXTURE_ACCESS::__anon5e36486f0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 179–195

```
178 Захват лямбды — [VertexShader, PixelShader, PassParameters, DestTextureSize]
180 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)DestTextureSize.X, (float)DestTextureSize.Y, 1.0f)
182 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
183 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
184 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
185 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
186 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
187 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
188 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
189 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
190 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
191 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
192 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
194 Вызывает FPixelShaderUtils::DrawFullscreenTriangle(RHICmdList, 1)
```

<a id="sym-1519868"></a>

## FGenerateMips::ExecuteCompute

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 200 · function

```
void FGenerateMips::ExecuteCompute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler)
```

AST · строки 200–262

```
202 Вызывает check(Texture)
203 Вызывает check(Sampler)
205 Объявляет — const FRDGTextureDesc& TextureDesc = Texture->Desc;
209 Объявляет — bool bMipsSRGB = EnumHasAnyFlags(TextureDesc.Flags, TexCreate_SRGB) && !IsFloatFormat(TextureDesc.Format);
210 Объявляет — const bool bMipsSwizzle = false;
212 Объявляет — FGenerateMipsCS::FPermutationDomain PermutationVector;
213 Вызывает PermutationVector.Set<FGenerateMipsCS::FGenMipsSRGB>(bMipsSRGB)
214 Вызывает PermutationVector.Set<FGenerateMipsCS::FGenMipsSwizzle>(bMipsSwizzle)
215 Объявляет — TShaderMapRef<FGenerateMipsCS> ComputeShader(GetGlobalShaderMap(FeatureLevel), PermutationVector);
217 Объявляет — int32 SliceCount = 1;
219 Объявляет — FRDGTextureSRVDesc SRVDesc(Texture);
220 Объявляет — FRDGTextureUAVDesc UAVDesc(Texture);
221 Записывает в SRVDesc.NumMipLevels значение 1
223 Если (TextureDesc.Dimension == ETextureDimension::TextureCube)
225   Записывает в SliceCount значение ECubeFace::CubeFace_MAX
227   Записывает в SRVDesc.DimensionOverride значение ETextureDimension::Texture2DArray
228   Записывает в SRVDesc.NumArraySlices значение 1
229   Записывает в UAVDesc.DimensionOverride значение ETextureDimension::Texture2DArray
230   Записывает в UAVDesc.NumArraySlices значение 1
234 Цикл — for (uint8 MipLevel = 1, MipCount = TextureDesc.NumMips; MipLevel < MipCount; ++MipLevel)
236   Объявляет — const FIntPoint DestTextureSize( FMath::Max(TextureDesc.Extent.X >> MipLevel, 1), FMath::Max(TextureDesc.Extent.Y >> MipLevel, 1));
240   Записывает в SRVDesc.MipLevel значение (int8)(MipLevel - 1)
241   Записывает в UAVDesc.MipLevel значение (int8)(MipLevel)
243   Цикл — for (int32 SliceIndex = 0; SliceIndex < SliceCount; ++SliceIndex)
245     Записывает в SRVDesc.FirstArraySlice значение SliceIndex
246     Записывает в UAVDesc.FirstArraySlice значение SliceIndex
248     Объявляет — FGenerateMipsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGenerateMipsCS::FParameters>();
249     Записывает в PassParameters->TexelSize значение FVector2f(1.0f / DestTextureSize.X, 1.0f / DestTextureSize.Y)
250     Записывает в PassParameters->MipInSRV значение GraphBuilder.CreateSRV(SRVDesc)
251     Записывает в PassParameters->MipOutUAV значение GraphBuilder.CreateUAV(UAVDesc)
252     Записывает в PassParameters->MipSampler значение Sampler
254     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GenerateMips DestMipLevel=%d Slice=%d", MipLevel, SliceIndex), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DestTextureSize, FComputeShaderUtils::kGolden2DGroupSize))
```

<a id="sym-1519869"></a>

## FGenerateMips::ExecuteCompute

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 264 · function

```
void FGenerateMips::ExecuteCompute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler,FRDGBufferRef ConditionBuffer,uint32 Offset)
```

AST · строки 264–332

```
272 Вызывает check(Texture)
273 Вызывает check(Sampler)
275 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
277 Объявляет — const FRDGTextureDesc& TextureDesc = Texture->Desc;
279 Объявляет — FRDGBufferRef IndirectDispatchArgsBuffer = GraphBuilder.CreateBuffer( FRDGBufferDesc::CreateIndirectDesc<FRHIDispatchIndirectParameters>(FMath::Max(TextureDesc.NumMips - 1,1)), TEXT("IndirectDispatchArgsBuffer"));
284 Объявляет — FBuildIndirectDispatchArgsBufferCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FBuildIndirectDispatchArgsBufferCS::FParameters>();
286 Записывает в PassParameters->TextureSize значение TextureDesc.Extent
287 Записывает в PassParameters->Offset значение Offset
288 Записывает в PassParameters->NumMips значение TextureDesc.NumMips
289 Записывает в PassParameters->ConditionBuffer значение GraphBuilder.CreateSRV(ConditionBuffer, EPixelFormat::PF_R32_UINT)
290 Записывает в PassParameters->RWIndirectDispatchArgsBuffer значение GraphBuilder.CreateUAV(IndirectDispatchArgsBuffer, EPixelFormat::PF_R32_UINT)
292 Объявляет — TShaderMapRef<FBuildIndirectDispatchArgsBufferCS> ComputeShader(ShaderMap);
294 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GenerateMips BuildIndirectArgs(Mips=%d)", TextureDesc.NumMips), ComputeShader, PassParameters, FIntVector(FMath::DivideAndRoundUp(TextureDesc.NumMips - 1,FComputeShaderUtils::kGolden2DGroupSize), 1, 1))
303 Объявляет — bool bMipsSRGB = EnumHasAnyFlags(TextureDesc.Flags, TexCreate_SRGB);
304 Объявляет — const bool bMipsSwizzle = false;
306 Объявляет — FGenerateMipsIndirectCS::FPermutationDomain PermutationVector;
307 Вызывает PermutationVector.Set<FGenerateMipsIndirectCS::FGenMipsSRGB>(bMipsSRGB)
308 Вызывает PermutationVector.Set<FGenerateMipsIndirectCS::FGenMipsSwizzle>(bMipsSwizzle)
309 Объявляет — TShaderMapRef<FGenerateMipsIndirectCS> ComputeShader(ShaderMap, PermutationVector);
312 Цикл — for (uint8 MipLevel = 1, MipCount = TextureDesc.NumMips; MipLevel < MipCount; ++MipLevel)
314   Объявляет — const FIntPoint DestTextureSize( FMath::Max(TextureDesc.Extent.X >> MipLevel, 1), FMath::Max(TextureDesc.Extent.Y >> MipLevel, 1));
318   Объявляет — FGenerateMipsIndirectCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGenerateMipsIndirectCS::FParameters>();
319   Записывает в PassParameters->TexelSize значение FVector2f(1.0f / DestTextureSize.X, 1.0f / DestTextureSize.Y)
320   Записывает в PassParameters->MipInSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(Texture, MipLevel - 1))
321   Записывает в PassParameters->MipOutUAV значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(Texture, MipLevel))
322   Записывает в PassParameters->MipSampler значение Sampler
323   Записывает в PassParameters->IndirectDispatchArgsBuffer значение IndirectDispatchArgsBuffer
325   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GenerateMips DestMipLevel=%d", MipLevel), ComputeShader, PassParameters, IndirectDispatchArgsBuffer, sizeof(FRHIDispatchIndirectParameters) * (MipLevel - 1))
```

<a id="sym-1519870"></a>

## FGenerateMips::WillFormatSupportCompute

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 334 · function

```
bool FGenerateMips::WillFormatSupportCompute(EPixelFormat InPixelFormat)
```

Возвращает результат UE::PixelFormat::HasCapabilities с аргументами InPixelFormat, EPixelFormatCapabilities::TypedUAVStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает UE::PixelFormat::HasCapabilities(InPixelFormat, EPixelFormatCapabilities::TypedUAVStore)
```

<a id="sym-1519871"></a>

## FGenerateMips::Execute

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 339 · function

```
void FGenerateMips::Execute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FGenerateMipsParams Params,EGenerateMipsPass Pass)
```

AST · строки 339–347

```
341 Если (Texture->Desc.NumMips > 1)
343   Объявляет — FSamplerStateInitializerRHI SamplerInit(Params.Filter, Params.AddressU, Params.AddressV, Params.AddressW);
344   Объявляет — FSamplerStateRHIRef Sampler = *GraphBuilder.AllocObject<FSamplerStateRHIRef>(RHICreateSamplerState(SamplerInit));
345   Вызывает Execute(GraphBuilder, FeatureLevel, Texture, Sampler, Pass)
```

<a id="sym-1519872"></a>

## FGenerateMips::Execute

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 349 · function

```
void FGenerateMips::Execute(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type FeatureLevel,FRDGTextureRef Texture,FRHISamplerState * Sampler,EGenerateMipsPass Pass)
```

AST с фрагментами · строки 349–393

```
351 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_ANDROID || PLATFORM_LINUX
352   Если (RHIGetInterfaceType() == ERHIInterfaceType::OpenGL)
355     Объявляет — FGenerateMipsRHIImplParameters* PassParameters = GraphBuilder.AllocParameters<FGenerateMipsRHIImplParameters>();
356     Записывает в PassParameters->Texture значение Texture
358     Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("GenerateMips - OpenGL"), PassParameters, ERDGPassFlags::Copy, [Texture](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.EnqueueLambda(TEXT("GenerateMips - OpenGL"), [Texture = Texture->GetRHI()](FRHICommandList&) { GetIOpenGLDynamicRHI()->RHIGenerateMips(Texture); }); })
367   Фрагмент с неоднозначным синтаксисом — else
370 Если (Pass == EGenerateMipsPass::AutoDetect)
373   Записывает в Pass значение WillFormatSupportCompute(Texture->Desc.Format) && EnumHasAnyFlags(Texture->Desc.Flags, ETextureCreateFlags::UAV) ? EGenerateMipsPass::Compute : EGenerateMipsPass::Raster
378 Если (Pass == EGenerateMipsPass::Compute)
380   Вызывает ensureMsgf(EnumHasAllFlags(Texture->Desc.Flags, ETextureCreateFlags::UAV | ETextureCreateFlags::ShaderResource), TEXT("Texture must be created with ETextureCreateFlags::UAV and ETextureCreateFlags::ShaderResource to be used in compute-based mip generation."))
383   Вызывает ExecuteCompute(GraphBuilder, FeatureLevel, Texture, Sampler)
385 Иначе
387   Вызывает ensureMsgf(EnumHasAllFlags(Texture->Desc.Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource), TEXT("Texture must be created with ETextureCreateFlags::RenderTargetable and ETextureCreateFlags::ShaderResource to be used in raster-based mip generation."))
390   Вызывает ExecuteRaster(GraphBuilder, FeatureLevel, Texture, Sampler)
```

<a id="sym-1519873"></a>

## FGenerateMips::Execute::__anon5e36486f0202

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 360 · function

```
FGenerateMips::Execute::__anon5e36486f0202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 360–365

```
359 Захват лямбды — [Texture]
361 Вызывает RHICmdList.EnqueueLambda(TEXT("GenerateMips - OpenGL"), [Texture = Texture->GetRHI()](FRHICommandList&) { GetIOpenGLDynamicRHI()->RHIGenerateMips(Texture); })
```

<a id="sym-1519874"></a>

## FGenerateMips::Execute::__anon5e36486f0202::__anon5e36486f0302

Source/Runtime/RenderCore/Private/GenerateMips.cpp, строка 362 · function

```
FGenerateMips::Execute::__anon5e36486f0202::__anon5e36486f0302(FRHICommandList&)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [Texture = Texture->GetRHI()]
363 Вызывает GetIOpenGLDynamicRHI()->RHIGenerateMips(Texture)
```

<a id="sym-1519875"></a>

## FColorBulkData::FColorBulkData

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 32 · function

```
FColorBulkData::FColorBulkData(uint8 Alpha)
```

AST · строки 32–32

```
32 Инициализирует — : Color(0, 0, 0, Alpha)
32 Пустое тело функции.
```

<a id="sym-1519876"></a>

## FColorBulkData::FColorBulkData

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 33 · function

```
FColorBulkData::FColorBulkData(int32 R,int32 G,int32 B,int32 A)
```

AST · строки 33–33

```
33 Инициализирует — : Color(R, G, B, A)
33 Пустое тело функции.
```

<a id="sym-1519877"></a>

## FColorBulkData::FColorBulkData

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 34 · function

```
FColorBulkData::FColorBulkData(FColor InColor)
```

AST · строки 34–34

```
34 Инициализирует — : Color(InColor)
34 Пустое тело функции.
```

<a id="sym-1519878"></a>

## FColorBulkData::GetResourceBulkData

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 36 · function

```
const void * FColorBulkData::GetResourceBulkData() const
```

Применяет унарный оператор & к Color и возвращает результат.

AST · строки 36–36

```
36 Возвращает &Color
```

<a id="sym-1519879"></a>

## FColorBulkData::GetResourceBulkDataSize

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 37 · function

```
uint32 FColorBulkData::GetResourceBulkDataSize() const
```

Возвращает результат sizeof с аргументами Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает sizeof(Color)
```

<a id="sym-1519880"></a>

## FColorBulkData::Discard

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 38 · function

```
void FColorBulkData::Discard()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1519881"></a>

## FColoredTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 51 · function

```
void FColoredTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 51–73

```
53 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(GetTextureName(), 1, 1, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FColoredTexture")) .SetInitActionInitializer();
59 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(Desc);
61 Объявляет — const FColor ColorValue(R, G, B, A);
62 Вызывает Initializer.GetTexture2DSubresource(0).WriteColor(ColorValue)
65 Записывает в TextureRHI значение Initializer.Finalize()
68 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
69 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
72 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView(TextureRHI, FRHIViewDesc::CreateTextureSRV().SetDimensionFromTexture(TextureRHI))
```

<a id="sym-1519882"></a>

## FColoredTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 75 · function

```
uint32 FColoredTexture::GetSizeX() const
```

AST · строки 75–75

```
75 Возвращает 1
```

<a id="sym-1519883"></a>

## FColoredTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 76 · function

```
uint32 FColoredTexture::GetSizeY() const
```

AST · строки 76–76

```
76 Возвращает 1
```

<a id="sym-1519884"></a>

## FColoredTexture::GetTextureName

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 77 · function

```
const TCHAR * FColoredTexture::GetTextureName() const
```

Возвращает результат TEXT с аргументами "ColoredTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TEXT("ColoredTexture")
```

<a id="sym-1519885"></a>

## FEmptyVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 83 · function

```
void FEmptyVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 83–104

```
86 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("EmptyVertexBuffer"), 16) .AddUsage(BUF_Static | BUF_ShaderResource | BUF_UnorderedAccess) .DetermineInitialState();
91 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
94 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
99 Записывает в UnorderedAccessViewRHI значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-1519886"></a>

## FEmptyUInt4VertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 110 · function

```
void FEmptyUInt4VertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 110–131

```
112 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("EmptyUInt4VertexBuffer"), sizeof(FUintVector4)) .AddUsage(BUF_Static | BUF_ShaderResource | BUF_UnorderedAccess) .DetermineInitialState();
117 Объявляет — const FUintVector4 InitialData(ForceInitToZero);
118 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithValue(RHICmdList, CreateDesc, InitialData)
120 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32G32B32A32_UINT))
126 Записывает в UnorderedAccessViewRHI значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32G32B32A32_UINT))
```

<a id="sym-1519887"></a>

## FEmptyStructuredBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 137 · function

```
void FEmptyStructuredBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 137–150

```
139 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("EmptyStructuredBuffer"), sizeof(uint32) * 4, sizeof(uint32)) .AddUsage(BUF_Static | BUF_ShaderResource | BUF_UnorderedAccess) .DetermineInitialState();
145 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
148 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView(VertexBufferRHI, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(VertexBufferRHI))
149 Записывает в UnorderedAccessViewRHI значение RHICmdList.CreateUnorderedAccessView(VertexBufferRHI, FRHIViewDesc::CreateBufferUAV().SetTypeFromBuffer(VertexBufferRHI))
```

<a id="sym-1519888"></a>

## FBlackFloat4StructuredBufferWithSRV::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 156 · function

```
void FBlackFloat4StructuredBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 156–171

```
158 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("BlackFloat4StructuredBuffer"), sizeof(FVector4f), sizeof(FVector4f)) .AddUsage(BUF_Static | BUF_ShaderResource | BUF_UnorderedAccess) .SetInitialState(ERHIAccess::SRVMask);
163 Объявляет — const FVector4f InitialData(0.0f, 0.0f, 0.0f, 0.0f);
166 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithValue(RHICmdList, CreateDesc, InitialData)
169 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView(VertexBufferRHI, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(VertexBufferRHI))
170 Записывает в UnorderedAccessViewRHI значение RHICmdList.CreateUnorderedAccessView(VertexBufferRHI, FRHIViewDesc::CreateBufferUAV().SetTypeFromBuffer(VertexBufferRHI))
```

<a id="sym-1519889"></a>

## FBlackFloat4VertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 177 · function

```
void FBlackFloat4VertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 177–199

```
179 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("BlackFloat4VertexBuffer"), sizeof(FVector4f)) .AddUsage(BUF_Static | BUF_ShaderResource | BUF_UnorderedAccess) .SetInitialState(ERHIAccess::SRVMask);
184 Объявляет — const FVector4f InitialData(0.0f, 0.0f, 0.0f, 0.0f);
187 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithValue(RHICmdList, CreateDesc, InitialData)
190 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
195 Записывает в UnorderedAccessViewRHI значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-1519890"></a>

## FDummyTransitionTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 206 · function

```
void FDummyTransitionTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 206–225

```
208 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("DummyTransitionTexture"), 1, 1, PF_R8G8B8A8) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FDummyTransitionTexture")) .SetInitActionInitializer();
214 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(Desc);
216 Объявляет — const FColor ColorValue(0, 0, 0, 255);
217 Вызывает Initializer.GetTexture2DSubresource(0).WriteColor(ColorValue)
220 Записывает в TextureRHI значение Initializer.Finalize()
223 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
224 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1519891"></a>

## FDummyTransitionTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 227 · function

```
uint32 FDummyTransitionTexture::GetSizeX() const
```

AST · строки 227–227

```
227 Возвращает 1
```

<a id="sym-1519892"></a>

## FDummyTransitionTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 228 · function

```
uint32 FDummyTransitionTexture::GetSizeY() const
```

AST · строки 228–228

```
228 Возвращает 1
```

<a id="sym-1519893"></a>

## FWhiteTexture::GetTextureName

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 233 · function

```
const TCHAR * FWhiteTexture::GetTextureName() const
```

Возвращает результат TEXT с аргументами "FWhiteTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает TEXT("FWhiteTexture")
```

<a id="sym-1519894"></a>

## FBlackTexture::GetTextureName

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 238 · function

```
const TCHAR * FBlackTexture::GetTextureName() const
```

Возвращает результат TEXT с аргументами "FBlackTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает TEXT("FBlackTexture")
```

<a id="sym-1519895"></a>

## FBlackTextureWithSRV::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 244 · function

```
void FBlackTextureWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 244–248

```
246 Вызывает FColoredTexture::InitRHI(RHICmdList)
247 Записывает в FRHITextureReference::DefaultTexture значение TextureRHI
```

<a id="sym-1519896"></a>

## FBlackTextureWithSRV::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 250 · function

```
void FBlackTextureWithSRV::ReleaseRHI()
```

AST · строки 250–254

```
252 Вызывает FRHITextureReference::DefaultTexture.SafeRelease()
253 Вызывает FColoredTexture::ReleaseRHI()
```

<a id="sym-1519897"></a>

## FBlackTextureWithSRV::GetTextureName

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 256 · function

```
const TCHAR * FBlackTextureWithSRV::GetTextureName() const
```

Возвращает результат TEXT с аргументами "FBlackTextureWithSRV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает TEXT("FBlackTextureWithSRV")
```

<a id="sym-1519898"></a>

## FWhiteVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 277 · function

```
void FWhiteVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 277–295

```
279 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("WhiteVertexBuffer"), sizeof(FVector4f)) .AddUsage(BUF_Static | BUF_ShaderResource) .DetermineInitialState();
284 Объявляет — const FVector4f InitialData(1.0f, 1.0f, 1.0f, 1.0f);
287 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithValue(RHICmdList, CreateDesc, InitialData)
290 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-1519899"></a>

## FBlackVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 303 · function

```
void FBlackVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 303–321

```
305 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("BlackVertexBuffer"), sizeof(FVector4f)) .AddUsage(BUF_Static | BUF_ShaderResource) .DetermineInitialState();
310 Объявляет — const FVector4f InitialData(0.0f, 0.0f, 0.0f, 0.0f);
313 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithValue(RHICmdList, CreateDesc, InitialData)
316 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_A32B32G32R32F))
```

<a id="sym-1519900"></a>

## FWhiteVertexBufferWithRDG::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 329 · function

```
void FWhiteVertexBufferWithRDG::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 329–339

```
331 Если (!Buffer.IsValid())
333   Записывает в Buffer значение AllocatePooledBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(FVector4f), 1), TEXT("WhiteVertexBufferWithRDG"))
335   Объявляет — FVector4f* BufferData = (FVector4f*)RHICmdList.LockBuffer(Buffer->GetRHI(), 0, sizeof(FVector4f), RLM_WriteOnly);
336   Записывает в *BufferData значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
337   Вызывает RHICmdList.UnlockBuffer(Buffer->GetRHI())
```

<a id="sym-1519901"></a>

## FBlackVolumeTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 351 · function

```
void FBlackVolumeTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 351–369

```
353 Объявляет — FColorBulkData BulkData(Alpha);
355 Объявляет — FRHITextureCreateDesc Desc = GSupportsTexture3D ? FRHITextureCreateDesc::Create3D(TEXT("BlackVolumeTexture3D"), 1, 1, 1, PixelFormat) : FRHITextureCreateDesc::Create2D(TEXT("BlackVolumeTexture2D"), 1, 1, PixelFormat);
360 Вызывает Desc.SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FBlackVolumeTexture")) .SetInitActionBulkData(&BulkData)
364 Записывает в TextureRHI значение RHICmdList.CreateTexture(Desc)
367 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
368 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1519902"></a>

## FBlackVolumeTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 371 · function

```
uint32 FBlackVolumeTexture::GetSizeX() const
```

AST · строки 371–371

```
371 Возвращает 1
```

<a id="sym-1519903"></a>

## FBlackVolumeTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 372 · function

```
uint32 FBlackVolumeTexture::GetSizeY() const
```

AST · строки 372–372

```
372 Возвращает 1
```

<a id="sym-1519904"></a>

## FBlackArrayTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 385 · function

```
void FBlackArrayTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 385–404

```
387 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2DArray(TEXT("BlackArrayTexture"), 1, 1, 1, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FBlackArrayTexture")) .SetInitActionInitializer();
393 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(Desc);
395 Объявляет — const FColor ColorValue(0, 0, 0, 0);
396 Вызывает Initializer.GetTexture2DSubresource(0).WriteColor(ColorValue)
399 Записывает в TextureRHI значение Initializer.Finalize()
402 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
403 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1519905"></a>

## FBlackArrayTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 406 · function

```
uint32 FBlackArrayTexture::GetSizeX() const
```

AST · строки 406–406

```
406 Возвращает 1
```

<a id="sym-1519906"></a>

## FBlackArrayTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 407 · function

```
uint32 FBlackArrayTexture::GetSizeY() const
```

AST · строки 407–407

```
407 Возвращает 1
```

<a id="sym-1519907"></a>

## FMipColorTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 429 · function

```
void FMipColorTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 429–470

```
432 Объявляет — int32 TextureSize = 1 << (NumMips - 1);
434 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FMipColorTexture"), TextureSize, TextureSize, PF_B8G8R8A8) .SetNumMips(NumMips) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FMipColorTexture")) .SetInitActionInitializer();
441 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(Desc);
444 Объявляет — int32 Size = TextureSize;
445 Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
447   Объявляет — const FRHITextureSubresourceInitializer Subresource = Initializer.GetTexture2DSubresource(MipIndex);
449   Объявляет — FColor* DestBuffer = reinterpret_cast<FColor*>(Subresource.Data);
450   Объявляет — uint64 DestBufferOffset = 0;
452   Цикл — for (int32 Y = 0; Y < Size; ++Y)
454     Цикл — for (int32 X = 0; X < Size; ++X)
456       Записывает в DestBuffer[X + DestBufferOffset] значение MipColors[NumMips - 1 - MipIndex]
458     Обновляет DestBufferOffset операцией += с Subresource.Stride / sizeof(FColor)
459     Вызывает check(DestBufferOffset <= Subresource.Size)
462   Обновляет Size операцией >>= с 1
465 Записывает в TextureRHI значение Initializer.Finalize()
468 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
469 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1519908"></a>

## FMipColorTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 473 · function

```
uint32 FMipColorTexture::GetSizeX() const
```

AST · строки 473–477

```
475 Объявляет — int32 TextureSize = 1 << (NumMips - 1);
476 Возвращает TextureSize
```

<a id="sym-1519909"></a>

## FMipColorTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 482 · function

```
uint32 FMipColorTexture::GetSizeY() const
```

AST · строки 482–486

```
484 Объявляет — int32 TextureSize = 1 << (NumMips - 1);
485 Возвращает TextureSize
```

<a id="sym-1519910"></a>

## FSolidColorTextureCube::FSolidColorTextureCube

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 515 · function

```
FSolidColorTextureCube::FSolidColorTextureCube(const FColor & InColor)
```

AST · строки 515–519

```
516 Инициализирует — : bInitToZero(false) , PixelFormat(PF_B8G8R8A8) , ColorData(InColor.DWColor())
519 Пустое тело функции.
```

<a id="sym-1519911"></a>

## FSolidColorTextureCube::FSolidColorTextureCube

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 521 · function

```
FSolidColorTextureCube::FSolidColorTextureCube(EPixelFormat InPixelFormat)
```

AST · строки 521–525

```
522 Инициализирует — : bInitToZero(true) , PixelFormat(InPixelFormat) , ColorData(0)
525 Пустое тело функции.
```

<a id="sym-1519912"></a>

## FSolidColorTextureCube::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 528 · function

```
void FSolidColorTextureCube::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 528–558

```
531 Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::CreateCube(TEXT("SolidColorCube"), 1, PixelFormat) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FSolidColorTextureCube")) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionInitializer();
538 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(CreateDesc);
540 Цикл — for (uint32 FaceIndex = 0; FaceIndex < 6; FaceIndex++)
542   Объявляет — FRHITextureSubresourceInitializer Subresource = Initializer.GetTextureCubeSubresource(FaceIndex, 0);
543   Если (bInitToZero)
545     Вызывает FMemory::Memzero(Subresource.Data, GPixelFormats[PixelFormat].BlockBytes)
547   Иначе
549     Вызывает FMemory::Memcpy(Subresource.Data, &ColorData, sizeof(ColorData))
553 Записывает в TextureRHI значение Initializer.Finalize()
556 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
557 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1519913"></a>

## FSolidColorTextureCube::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 560 · function

```
uint32 FSolidColorTextureCube::GetSizeX() const
```

AST · строки 560–560

```
560 Возвращает 1
```

<a id="sym-1519914"></a>

## FSolidColorTextureCube::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 561 · function

```
uint32 FSolidColorTextureCube::GetSizeY() const
```

AST · строки 561–561

```
561 Возвращает 1
```

<a id="sym-1519915"></a>

## FBlackCubeArrayTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 582 · function

```
void FBlackCubeArrayTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 582–607

```
584 Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::CreateCubeArray(TEXT("BlackCubeArray"), 1, 1, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FBlackCubeArrayTexture")) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionInitializer();
591 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(CreateDesc);
593 Цикл — for (uint32 FaceIndex = 0; FaceIndex < 6; FaceIndex++)
595   Объявляет — FRHITextureSubresourceInitializer Subresource = Initializer.GetTextureCubeSubresource(FaceIndex, 0);
598   Вызывает Subresource.WriteColor(FColor(0, 0, 0, 0))
602 Записывает в TextureRHI значение Initializer.Finalize()
605 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
606 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1519916"></a>

## FBlackCubeArrayTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 609 · function

```
uint32 FBlackCubeArrayTexture::GetSizeX() const
```

AST · строки 609–609

```
609 Возвращает 1
```

<a id="sym-1519917"></a>

## FBlackCubeArrayTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 610 · function

```
uint32 FBlackCubeArrayTexture::GetSizeY() const
```

AST · строки 610–610

```
610 Возвращает 1
```

<a id="sym-1519918"></a>

## FBlackUintTexture::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 621 · function

```
void FBlackUintTexture::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 621–642

```
623 Объявляет — const FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("BlackUintTexture"), 1, 1, PF_R32G32B32A32_UINT) .SetFlags(ETextureCreateFlags::ShaderResource) .SetClassName(TEXT("FBlackUintTexture")) .SetInitActionInitializer();
629 Объявляет — FRHITextureInitializer Initializer = RHICmdList.CreateTextureInitializer(CreateDesc);
631 Объявляет — FRHITextureSubresourceInitializer Subresource = Initializer.GetTextureCubeSubresource(0, 0);
632 Вызывает FMemory::Memzero(Subresource.Data, Subresource.Size)
634 Записывает в TextureRHI значение Initializer.Finalize()
637 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer(SF_Point, AM_Wrap, AM_Wrap, AM_Wrap);
638 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
641 Записывает в ShaderResourceViewRHI значение RHICmdList.CreateShaderResourceView(TextureRHI, FRHIViewDesc::CreateTextureSRV().SetDimensionFromTexture(TextureRHI))
```

<a id="sym-1519919"></a>

## FBlackUintTexture::GetSizeX

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 644 · function

```
uint32 FBlackUintTexture::GetSizeX() const
```

AST · строки 644–644

```
644 Возвращает 1
```

<a id="sym-1519920"></a>

## FBlackUintTexture::GetSizeY

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 645 · function

```
uint32 FBlackUintTexture::GetSizeY() const
```

AST · строки 645–645

```
645 Возвращает 1
```

<a id="sym-1519921"></a>

## FNullColorVertexBuffer::FNullColorVertexBuffer

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 654 · prototype

```
FNullColorVertexBuffer::FNullColorVertexBuffer()
```

Явное объявление · строки 654–654

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519922"></a>

## FNullColorVertexBuffer::~FNullColorVertexBuffer

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 655 · prototype

```
FNullColorVertexBuffer::~FNullColorVertexBuffer()
```

Явное объявление · строки 655–655

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519923"></a>

## FNullColorVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 657 · function

```
void FNullColorVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 657–674

```
660 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<uint32>(TEXT("FNullColorVertexBuffer"), 4) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
665 Объявляет — const uint32 DWWhite = FColor(255, 255, 255, 255).DWColor();
666 Объявляет — const uint32 ColorValues[4] = { DWWhite, DWWhite, DWWhite, DWWhite };
668 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithArray(RHICmdList, CreateDesc, ColorValues)
669 Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8))
```

<a id="sym-1519924"></a>

## FNullColorVertexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 676 · function

```
void FNullColorVertexBuffer::ReleaseRHI()
```

AST · строки 676–680

```
678 Вызывает VertexBufferSRV.SafeRelease()
679 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1519925"></a>

## FNullVertexBuffer::FNullVertexBuffer

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 688 · prototype

```
FNullVertexBuffer::FNullVertexBuffer()
```

Явное объявление · строки 688–688

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519926"></a>

## FNullVertexBuffer::~FNullVertexBuffer

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 689 · prototype

```
FNullVertexBuffer::~FNullVertexBuffer()
```

Явное объявление · строки 689–689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519927"></a>

## FNullVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 691 · function

```
void FNullVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 691–707

```
694 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector3f>(TEXT("FNullVertexBuffer"), 1) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
699 Объявляет — const FVector3f InitialValue(0.0f);
701 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferWithValue(RHICmdList, CreateDesc, InitialValue)
702 Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8))
```

<a id="sym-1519928"></a>

## FNullVertexBuffer::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 709 · function

```
void FNullVertexBuffer::ReleaseRHI()
```

AST · строки 709–713

```
711 Вызывает VertexBufferSRV.SafeRelease()
712 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1519929"></a>

## FScreenSpaceVertexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 729 · function

```
void FScreenSpaceVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 729–733

```
732 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FScreenSpaceVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GScreenSpaceVertexBufferData))
```

<a id="sym-1519930"></a>

## FTileVertexDeclaration::FTileVertexDeclaration

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 740 · prototype

```
FTileVertexDeclaration::FTileVertexDeclaration()
```

Явное объявление · строки 740–740

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519931"></a>

## FTileVertexDeclaration::~FTileVertexDeclaration

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 741 · prototype

```
FTileVertexDeclaration::~FTileVertexDeclaration()
```

Явное объявление · строки 741–741

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1519932"></a>

## FTileVertexDeclaration::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 743 · function

```
void FTileVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 743–749

```
745 Объявляет — FVertexDeclarationElementList Elements;
746 Объявляет — uint16 Stride = sizeof(FVector2f);
747 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float2, 0, Stride, false))
748 Записывает в VertexDeclarationRHI значение RHICreateVertexDeclaration(Elements)
```

<a id="sym-1519933"></a>

## FTileVertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 751 · function

```
void FTileVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 751–754

```
753 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1519934"></a>

## FCubeIndexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 761 · function

```
void FCubeIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 761–765

```
764 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FCubeIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GCubeIndices))
```

<a id="sym-1519935"></a>

## FTwoTrianglesIndexBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 774 · function

```
void FTwoTrianglesIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 774–778

```
777 Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FTwoTrianglesIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(GTwoTrianglesIndexBufferData))
```

<a id="sym-1519936"></a>

## FEmptyResourceCollection::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 782 · function

```
void FEmptyResourceCollection::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 782–785

```
784 Записывает в ResourceCollection значение RHICmdList.CreateResourceCollection({})
```

<a id="sym-1519937"></a>

## FEmptyResourceCollection::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 787 · function

```
void FEmptyResourceCollection::ReleaseRHI()
```

Передаёт управление ResourceCollection.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 787–790

```
789 Вызывает ResourceCollection.SafeRelease()
```

<a id="sym-1519938"></a>

## TDynamicBuffer::TDynamicBuffer

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 819 · function

```
TDynamicBuffer::TDynamicBuffer(uint32 InMinBufferSize,uint32 InStride)
```

AST · строки 819–825

```
820 Инициализирует — : MappedBuffer(NULL) , BufferSize(FMath::Max<uint32>(Align(InMinBufferSize, ALIGNMENT), ALIGNMENT)) , AllocatedByteCount(0) , Stride(InStride)
824 Пустое тело функции.
```

<a id="sym-1519939"></a>

## TDynamicBuffer::Lock

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 830 · function

```
void TDynamicBuffer::Lock(FRHICommandListBase & RHICmdList)
```

AST · строки 830–836

```
832 Вызывает check(MappedBuffer == NULL)
833 Вызывает check(AllocatedByteCount == 0)
834 Вызывает check(IsValidRef(BufferType::GetRHI()))
835 Записывает в MappedBuffer значение (uint8*)RHICmdList.LockBuffer(BufferType::GetRHI(), 0, BufferSize, RLM_WriteOnly)
```

<a id="sym-1519940"></a>

## TDynamicBuffer::Unlock

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 841 · function

```
void TDynamicBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 841–848

```
843 Вызывает check(MappedBuffer != NULL)
844 Вызывает check(IsValidRef(BufferType::GetRHI()))
845 Вызывает RHICmdList.UnlockBuffer(BufferType::GetRHI())
846 Записывает в MappedBuffer значение NULL
847 Записывает в AllocatedByteCount значение 0
```

<a id="sym-1519941"></a>

## TDynamicBuffer::InitRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 851 · function

```
void TDynamicBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 851–863

```
853 Вызывает check(!IsValidRef(BufferType::GetRHI()))
855 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("FDynamicBuffer"), BufferSize, Stride, Stride == 0 ? EBufferUsageFlags::VertexBuffer : EBufferUsageFlags::IndexBuffer) .AddUsage(EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVCompute);
860 Вызывает BufferType::SetRHI(RHICmdList.CreateBuffer(CreateDesc))
861 Записывает в MappedBuffer значение NULL
862 Записывает в AllocatedByteCount значение 0
```

<a id="sym-1519942"></a>

## TDynamicBuffer::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 865 · function

```
void TDynamicBuffer::ReleaseRHI()
```

AST · строки 865–870

```
867 Вызывает BufferType::ReleaseRHI()
868 Записывает в MappedBuffer значение NULL
869 Записывает в AllocatedByteCount значение 0
```

<a id="sym-1519943"></a>

## TDynamicBufferPool::Acquire

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 887 · function

```
DynamicBufferType * TDynamicBufferPool::Acquire(FRHICommandListBase & RHICmdList,uint32 SizeInBytes,uint32 Stride)
```

AST · строки 887–936

```
889 Объявляет — const uint32 MinimumBufferSize = 65536u;
890 Записывает в SizeInBytes значение FMath::Max(SizeInBytes, MinimumBufferSize)
892 Объявляет — DynamicBufferType* FoundBuffer = nullptr;
893 Объявляет — bool bInitializeBuffer = false;
896 Объявляет — UE::TScopeLock Lock(Mutex);
899 Цикл — for (int32 Index = FreeList.Num() - 1; Index >= 0; --Index)
901   Объявляет — DynamicBufferType* Buffer = FreeList[Index];
903   Если (SizeInBytes <= Buffer->BufferSize && Buffer->Stride == Stride)
905     Вызывает FreeList.RemoveAt(Index, EAllowShrinking::No)
906     Записывает в FoundBuffer значение Buffer
907     Выходит из ближайшего цикла или switch — break;
911 Если (!FoundBuffer)
913   Записывает в FoundBuffer значение new DynamicBufferType(SizeInBytes, Stride)
914   Вызывает LiveList.Emplace(FoundBuffer)
915   Записывает в bInitializeBuffer значение true
918 Вызывает check(FoundBuffer)
921 Если (IsRenderAlarmLoggingEnabled())
923   Вызывает UE_LOGF(LogRendererCore, Warning, "FGlobalDynamicVertexBuffer::Allocate(%u), will have allocated %u total this frame", SizeInBytes, TotalAllocatedMemory.load())
926 Если (bInitializeBuffer)
928   Вызывает FoundBuffer->InitResource(RHICmdList)
929   Обновляет TotalAllocatedMemory операцией += с FoundBuffer->BufferSize
932 Вызывает FoundBuffer->Lock(RHICmdList)
933 Записывает в FoundBuffer->LastUsedFrame значение GFrameCounterRenderThread
935 Возвращает FoundBuffer
```

<a id="sym-1519944"></a>

## TDynamicBufferPool::Forfeit

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 938 · function

```
void TDynamicBufferPool::Forfeit(FRHICommandListBase & RHICmdList,TConstArrayView<DynamicBufferType * > BuffersToForfeit)
```

AST · строки 938–950

```
940 Если (!BuffersToForfeit.IsEmpty())
942   Перебор — for (DynamicBufferType* Buffer : BuffersToForfeit)
944     Вызывает Buffer->Unlock(RHICmdList)
947   Объявляет — UE::TScopeLock Lock(Mutex);
948   Вызывает ReclaimList.Append(BuffersToForfeit)
```

<a id="sym-1519945"></a>

## TDynamicBufferPool::GarbageCollect

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 952 · function

```
void TDynamicBufferPool::GarbageCollect()
```

AST · строки 952–971

```
954 Объявляет — UE::TScopeLock Lock(Mutex);
955 Вызывает FreeList.Append(ReclaimList)
956 Вызывает ReclaimList.Reset()
958 Цикл — for (int32 Index = 0; Index < LiveList.Num(); ++Index)
960   Объявляет — DynamicBufferType* Buffer = LiveList[Index];
962   Если (GGlobalBufferNumFramesUnusedThreshold > 0 && Buffer->LastUsedFrame + GGlobalBufferNumFramesUnusedThreshold <= GFrameCounterRenderThread)
964     Обновляет TotalAllocatedMemory операцией -= с Buffer->BufferSize
965     Вызывает Buffer->ReleaseResource()
966     Вызывает LiveList.RemoveAt(Index, EAllowShrinking::No)
967     Вызывает FreeList.Remove(Buffer)
968     Операция — delete Buffer
```

<a id="sym-1519946"></a>

## TDynamicBufferPool::IsRenderAlarmLoggingEnabled

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 973 · function

```
bool TDynamicBufferPool::IsRenderAlarmLoggingEnabled() const
```

AST · строки 973–976

```
975 Возвращает GMaxVertexBytesAllocatedPerFrame > 0 && TotalAllocatedMemory >= (size_t)GMaxVertexBytesAllocatedPerFrame
```

<a id="sym-1519947"></a>

## TDynamicBufferPool::ReleaseRHI

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 979 · function

```
void TDynamicBufferPool::ReleaseRHI()
```

AST · строки 979–992

```
981 Вызывает check(LockList.IsEmpty())
982 Вызывает check(FreeList.Num() == LiveList.Num())
984 Перебор — for (DynamicBufferType* Buffer : LiveList)
986   Обновляет TotalAllocatedMemory операцией -= с Buffer->BufferSize
987   Вызывает Buffer->ReleaseResource()
988   Операция — delete Buffer
990 Вызывает LiveList.Empty()
991 Вызывает FreeList.Empty()
```

<a id="sym-1519948"></a>

## FGlobalDynamicVertexBuffer::Allocate

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 997 · function

```
FGlobalDynamicVertexBuffer::FAllocation FGlobalDynamicVertexBuffer::Allocate(uint32 SizeInBytes)
```

AST · строки 997–1016

```
999 Вызывает checkf(RHICmdList, TEXT("FGlobalDynamicVertexBuffer was not initialized prior to calling Allocate."))
1001 Объявляет — FAllocation Allocation;
1003 Если (VertexBuffers.IsEmpty() || VertexBuffers.Last()->AllocatedByteCount + SizeInBytes > VertexBuffers.Last()->BufferSize)
1005   Вызывает VertexBuffers.Emplace(GDynamicVertexBufferPool.Acquire(*RHICmdList, SizeInBytes, 0))
1008 Объявляет — FDynamicVertexBuffer* VertexBuffer = VertexBuffers.Last();
1010 Вызывает checkf(VertexBuffer->AllocatedByteCount + SizeInBytes <= VertexBuffer->BufferSize, TEXT("Global vertex buffer allocation failed: BufferSize=%d AllocatedByteCount=%d SizeInBytes=%d"), VertexBuffer->BufferSize, VertexBuffer->AllocatedByteCount, SizeInBytes)
1011 Записывает в Allocation.Buffer значение VertexBuffer->MappedBuffer + VertexBuffer->AllocatedByteCount
1012 Записывает в Allocation.VertexBuffer значение VertexBuffer
1013 Записывает в Allocation.VertexOffset значение VertexBuffer->AllocatedByteCount
1014 Обновляет VertexBuffer->AllocatedByteCount операцией += с Align(SizeInBytes, RHI_RAW_VIEW_ALIGNMENT)
1015 Возвращает Allocation
```

<a id="sym-1519949"></a>

## FGlobalDynamicVertexBuffer::IsRenderAlarmLoggingEnabled

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 1018 · function

```
bool FGlobalDynamicVertexBuffer::IsRenderAlarmLoggingEnabled() const
```

Возвращает результат GDynamicVertexBufferPool.IsRenderAlarmLoggingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает GDynamicVertexBufferPool.IsRenderAlarmLoggingEnabled()
```

<a id="sym-1519950"></a>

## FGlobalDynamicVertexBuffer::Commit

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 1023 · function

```
void FGlobalDynamicVertexBuffer::Commit()
```

AST · строки 1023–1030

```
1025 Если (RHICmdList)
1027   Вызывает GDynamicVertexBufferPool.Forfeit(*RHICmdList, VertexBuffers)
1028   Вызывает VertexBuffers.Reset()
```

<a id="sym-1519951"></a>

## FGlobalDynamicIndexBuffer::Allocate

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 1034 · function

```
FGlobalDynamicIndexBuffer::FAllocation FGlobalDynamicIndexBuffer::Allocate(uint32 NumIndices,uint32 IndexStride)
```

AST · строки 1034–1064

```
1036 Вызывает checkf(RHICmdList, TEXT("FGlobalDynamicIndexBuffer was not initialized prior to calling Allocate."))
1038 Объявляет — FAllocation Allocation;
1040 Если (IndexStride != 2 && IndexStride != 4)
1042   Возвращает Allocation
1045 Объявляет — const uint32 SizeInBytes = NumIndices * IndexStride;
1047 Объявляет — TArray<FDynamicIndexBuffer*>& IndexBuffers = (IndexStride == 2) ? IndexBuffers16 : IndexBuffers32;
1051 Если (IndexBuffers.IsEmpty() || IndexBuffers.Last()->AllocatedByteCount + SizeInBytes > IndexBuffers.Last()->BufferSize)
1053   Вызывает IndexBuffers.Emplace(GDynamicIndexBufferPool.Acquire(*RHICmdList, SizeInBytes, IndexStride))
1056 Объявляет — FDynamicIndexBuffer* IndexBuffer = IndexBuffers.Last();
1058 Вызывает checkf(IndexBuffer->AllocatedByteCount + SizeInBytes <= IndexBuffer->BufferSize, TEXT("Global index buffer allocation failed: BufferSize=%d BufferStride=%d AllocatedByteCount=%d SizeInBytes=%d"), IndexBuffer->BufferSize, IndexBuffer->Stride, IndexBuffer->AllocatedByteCount, SizeInBytes)
1059 Записывает в Allocation.Buffer значение IndexBuffer->MappedBuffer + IndexBuffer->AllocatedByteCount
1060 Записывает в Allocation.IndexBuffer значение IndexBuffer
1061 Записывает в Allocation.FirstIndex значение IndexBuffer->AllocatedByteCount / IndexStride
1062 Обновляет IndexBuffer->AllocatedByteCount операцией += с Align(SizeInBytes, RHI_RAW_VIEW_ALIGNMENT)
1063 Возвращает Allocation
```

<a id="sym-1519952"></a>

## FGlobalDynamicIndexBuffer::Commit

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 1066 · function

```
void FGlobalDynamicIndexBuffer::Commit()
```

AST · строки 1066–1075

```
1068 Если (RHICmdList)
1070   Вызывает GDynamicIndexBufferPool.Forfeit(*RHICmdList, IndexBuffers16)
1071   Вызывает GDynamicIndexBufferPool.Forfeit(*RHICmdList, IndexBuffers32)
1072   Вызывает IndexBuffers16.Reset()
1073   Вызывает IndexBuffers32.Reset()
```

<a id="sym-1519953"></a>

## GlobalDynamicBuffer::GarbageCollect

Source/Runtime/RenderCore/Private/GlobalRenderResources.cpp, строка 1079 · function

```
void GlobalDynamicBuffer::GarbageCollect()
```

AST · строки 1079–1083

```
1081 Вызывает GDynamicVertexBufferPool.GarbageCollect()
1082 Вызывает GDynamicIndexBufferPool.GarbageCollect()
```

<a id="sym-1519954"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 23 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1519955"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 24 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FGlobalShaderMapContent)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1519956"></a>

## FGlobalShaderConfigDefines::ApplyConfigDefines

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 33 · function

```
void FGlobalShaderConfigDefines::ApplyConfigDefines(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 33–49

```
35 Объявляет — FName ShaderFormat;
36 Если (const FPlatformInfo* Platform = GetPlatformInfoAndErrorCheck(Parameters.Platform, ShaderFormat))
38   Если (const TArray<FDefine>* ShaderDefines = Platform->ShaderDefines.Find(Parameters.GlobalShaderName))
40     Перебор — for (const FDefine& Define : *ShaderDefines)
42       Если (Define.IsRelevant(ShaderFormat, Parameters.PermutationId))
44         Вызывает OutEnvironment.SetDefineAndCompileArgument(*Define.Name, Define.Value)
```

<a id="sym-1519957"></a>

## FGlobalShaderConfigDefines::AppendKeyString

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 51 · function

```
void FGlobalShaderConfigDefines::AppendKeyString(FString & KeyString,FName ShaderName,int32 PermutationID,FName IniPlatform,EShaderPlatform ShaderPlatform)
```

AST · строки 51–88

```
53 Объявляет — FName ShaderFormat;
54 Если (const FPlatformInfo* Platform = GetPlatformInfoAndErrorCheck(ShaderPlatform, ShaderFormat))
56   Если (const TArray<FDefine>* ShaderDefines = Platform->ShaderDefines.Find(ShaderName))
58     Объявляет — TArray<FDefine> FilteredDefines;
59     Перебор — for (const FDefine& Define : *ShaderDefines)
61       Если (Define.IsRelevant(ShaderFormat, PermutationID))
63         Вызывает FilteredDefines.Add(Define)
67     Если (FilteredDefines.Num() > 0)
70       Вызывает FilteredDefines.Sort()
72       Объявляет — FSHA1 HashState;
73       Перебор — for (const FDefine& Define : FilteredDefines)
75         Вызывает HashState.UpdateWithString(*Define.Name, Define.Name.Len())
76         Вызывает HashState.UpdateWithString(*Define.Value, Define.Value.Len())
78         Объявляет — const uint32 ShaderFormatHash = GetTypeHash(Define.ShaderFormat);
79         Вызывает HashState.Update((const uint8*)&ShaderFormatHash, sizeof(ShaderFormatHash))
81         Вызывает HashState.Update((const uint8*)&Define.PermutationID, sizeof(Define.PermutationID))
84       Обновляет KeyString операцией += с HashState.Finalize().ToString()
```

<a id="sym-1519958"></a>

## FGlobalShaderConfigDefines::FDefine::IsRelevant

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 98 · function

```
bool FGlobalShaderConfigDefines::FDefine::IsRelevant(FName InShaderFormat,int32 InPermutationID) const
```

AST · строки 98–113

```
100 Если (ShaderFormat != NAME_None && ShaderFormat != InShaderFormat)
103   Возвращает false
106 Если (PermutationID != INDEX_NONE && PermutationID != InPermutationID)
109   Возвращает false
112 Возвращает true
```

<a id="sym-1519959"></a>

## FGlobalShaderConfigDefines::FDefine::Compare

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 115 · function

```
int32 FGlobalShaderConfigDefines::FDefine::Compare(const FDefine & Other) const
```

AST · строки 115–132

```
117 Объявляет — int Cmp = Name.Compare(Other.Name, ESearchCase::IgnoreCase);
118 Если (Cmp == 0)
120   Записывает в Cmp значение Value.Compare(Other.Value, ESearchCase::CaseSensitive)
121   Если (Cmp == 0)
123     Записывает в Cmp значение ShaderFormat.Compare(Other.ShaderFormat)
124     Если (Cmp == 0)
126       Записывает в Cmp значение Other.PermutationID - PermutationID
131 Возвращает Cmp
```

<a id="sym-1519960"></a>

## FGlobalShaderConfigDefines::FDefine::operator ==

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 134 · function

```
bool FGlobalShaderConfigDefines::FDefine::operator ==(const FDefine & Other) const
```

AST · строки 134–140

```
136 Возвращает Name.Equals(Other.Name, ESearchCase::IgnoreCase) && Value == Other.Value && ShaderFormat == Other.ShaderFormat && PermutationID == Other.PermutationID
```

<a id="sym-1519961"></a>

## FGlobalShaderConfigDefines::FDefine::operator !=

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 142 · function

```
bool FGlobalShaderConfigDefines::FDefine::operator !=(const FDefine & Other) const
```

AST · строки 142–145

```
144 Возвращает !(*this == Other)
```

<a id="sym-1519962"></a>

## FGlobalShaderConfigDefines::FDefine::operator <

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 147 · function

```
bool FGlobalShaderConfigDefines::FDefine::operator <(const FDefine & Other) const
```

AST · строки 147–150

```
149 Возвращает Compare(Other) < 0
```

<a id="sym-1519963"></a>

## FGlobalShaderConfigDefines::GetPlatformInfoAndErrorCheck

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 166 · function

```
const FPlatformInfo * FGlobalShaderConfigDefines::GetPlatformInfoAndErrorCheck(EShaderPlatform ShaderPlatform,FName & OutShaderFormat)
```

AST · строки 166–247

```
168 Записывает в OutShaderFormat значение LegacyShaderPlatformToShaderFormat(ShaderPlatform)
170 Объявляет — const TArray<ITargetPlatform*> AllPlatforms = GetTargetPlatformManagerRef().GetTargetPlatforms();
171 Если (AllPlatforms.Num() != ConfigDefines.Num())
175   Вызывает ConfigDefines.SetNum(AllPlatforms.Num())
176   Цикл — for (uint16 SpIndex = 0; SpIndex < EShaderPlatform::SP_NumPlatforms; ++SpIndex)
178     Записывает в PerPlatformConfigs[SpIndex] значение nullptr
182 Если (PerPlatformConfigs[ShaderPlatform] != nullptr)
184   Возвращает PerPlatformConfigs[ShaderPlatform]
188 Объявляет — TArray<const ITargetPlatform*, TInlineAllocator<16>> IniPlatforms;
189 Перебор — for(const ITargetPlatform* TP : AllPlatforms)
191   Вызывает check(TP)
192   Объявляет — TArray<FName> PlatformShaderFormats;
193   Вызывает TP->GetAllPossibleShaderFormats(PlatformShaderFormats)
194   Если (PlatformShaderFormats.Contains(OutShaderFormat))
196     Вызывает IniPlatforms.AddUnique(TP)
200 Если (IniPlatforms.Num() == 0)
203   Возвращает nullptr
207 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < IniPlatforms.Num(); ++PlatformIndex)
209   Объявляет — int32 PlatformOrdinal = IniPlatforms[PlatformIndex]->GetPlatformOrdinal();
210   Если (ConfigDefines.Num() < PlatformOrdinal + 1)
212     Вызывает ConfigDefines.SetNum(PlatformOrdinal + 1)
214   Объявляет — FPlatformInfo& Platform = ConfigDefines[PlatformOrdinal];
216   Если (!Platform.bInitialized)
218     Вызывает InitializePlatform(Platform, IniPlatforms[PlatformIndex])
219     Вызывает check(Platform.bInitialized)
223 Если (!ErrorCheckedPlatforms[ShaderPlatform])
225   Записывает в ErrorCheckedPlatforms[ShaderPlatform] значение true
227   Если (IniPlatforms.Num() > 1)
231     Объявляет — const FPlatformInfo& Platform0 = ConfigDefines[IniPlatforms[0]->GetPlatformOrdinal()];
232     Вызывает check(Platform0.bInitialized)
234     Цикл — for (int32 PlatformIndex = 1; PlatformIndex < IniPlatforms.Num(); ++PlatformIndex)
236       Объявляет — const FPlatformInfo& OtherPlatform = ConfigDefines[IniPlatforms[PlatformIndex]->GetPlatformOrdinal()];
237       Вызывает check(OtherPlatform.bInitialized)
239       Вызывает ErrorCheckPlatformsForShaderFormat(Platform0, OtherPlatform, OutShaderFormat)
244 Объявляет — const FPlatformInfo& Platform = ConfigDefines[IniPlatforms[0]->GetPlatformOrdinal()];
245 Записывает в PerPlatformConfigs[ShaderPlatform] значение &Platform
246 Возвращает &Platform
```

<a id="sym-1519964"></a>

## FGlobalShaderConfigDefines::InitializePlatform

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 249 · function

```
void FGlobalShaderConfigDefines::InitializePlatform(FPlatformInfo & Platform,const ITargetPlatform * TP)
```

AST · строки 249–307

```
251 Записывает в Platform.Name значение FName(TP->IniPlatformName())
252 Если (FConfigCacheIni* ConfigCache = FConfigCacheIni::ForPlatform(Platform.Name))
254   Объявляет — TArray<FString> DefineStrings;
255   Вызывает ConfigCache->GetArray(TEXT("GlobalShaderDefines"), TEXT("Definitions"), DefineStrings, GEngineIni)
257   Перебор — for (const FString& DefineString : DefineStrings)
259     Объявляет — FString ShaderName, DefineName;
260     Если (FParse::Value(*DefineString, TEXT("Shader="), ShaderName) && FParse::Value(*DefineString, TEXT("Define="), DefineName))
263       Объявляет — FName ShaderFormat = NAME_None;
264       Вызывает FParse::Value(*DefineString, TEXT("ShaderFormat="), ShaderFormat)
266       Объявляет — int32 PermutationID = INDEX_NONE;
267       Вызывает FParse::Value(*DefineString, TEXT("PermutationID="), PermutationID)
269       Объявляет — FString DefineValue;
270       Объявляет — int32 EqualsIndex = INDEX_NONE;
271       Если (DefineName.FindChar(TCHAR('='), EqualsIndex))
273         Записывает в DefineValue значение DefineName.Mid(EqualsIndex + 1)
274         Вызывает DefineName.MidInline(0, EqualsIndex, EAllowShrinking::No)
277       Объявляет — const FShaderType* ShaderType = FindShaderTypeByName(ShaderName);
278       Если (ShaderType == nullptr || ShaderType->GetGlobalShaderType() == nullptr)
281         Вызывает UE_LOGF(LogShaders, Warning, "Global shader definition '%ls' found in engine config for global shader '%ls', which does not exist", *DefineName, *ShaderName)
282         Переходит к следующей итерации — continue;
285       Объявляет — TArray<FDefine>& ShaderDefines = Platform.ShaderDefines.FindOrAdd(FName(ShaderName));
286       Объявляет — FDefine* Define = ShaderDefines.FindByPredicate( [&](const FDefine& Define) { return Define.Name.Equals(DefineName, ESearchCase::IgnoreCase) && Define.ShaderFormat == ShaderFormat && Define.PermutationID == PermutationID; });
294       Если (!Define)
296         Записывает в Define значение &ShaderDefines.AddDefaulted_GetRef()
297         Записывает в Define->Name значение DefineName
298         Записывает в Define->ShaderFormat значение ShaderFormat
299         Записывает в Define->PermutationID значение PermutationID
302       Записывает в Define->Value значение DefineValue
306 Записывает в Platform.bInitialized значение true
```

<a id="sym-1519965"></a>

## FGlobalShaderConfigDefines::InitializePlatform::__anon4fbf34530102

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 288 · function

```
FGlobalShaderConfigDefines::InitializePlatform::__anon4fbf34530102(const FDefine& Define)
```

Лямбда AST · строки 288–292

```
287 Захват лямбды — [&]
289 Возвращает Define.Name.Equals(DefineName, ESearchCase::IgnoreCase) && Define.ShaderFormat == ShaderFormat && Define.PermutationID == PermutationID
```

<a id="sym-1519966"></a>

## FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 309 · function

```
void FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat(const FPlatformInfo & PlatformA,const FPlatformInfo & PlatformB,FName ShaderFormat)
```

AST · строки 309–370

```
311 Объявляет — auto FilterShaderDefines = [ShaderFormat](const FShaderDefines& ShaderDefines) -> FShaderDefines { FShaderDefines FilteredShaderDefines; for (const auto& ShaderIt : ShaderDefines) { TArray<FDefine> FilteredDefines = ShaderIt.Value.FilterByPredicate( [ShaderFormat](const FDefine& Define) { return Define.ShaderFormat == NAME_None || Define.ShaderFormat == ShaderFormat; }); if (FilteredDefines.Num() > 0) { // Sort the filtered defines for every shader for the purposes of comparison in error checking FilteredDefines.Sort(); FilteredShaderDefines.Add(ShaderIt.Key, MoveTemp(FilteredDefines)); } } return MoveTemp(FilteredShaderDefines); };
334 Объявляет — FShaderDefines FilteredDefinesA = FilterShaderDefines(PlatformA.ShaderDefines);
335 Объявляет — FShaderDefines FilteredDefinesB = FilterShaderDefines(PlatformB.ShaderDefines);
337 Объявляет — TSet<FName> ShadersWithError;
341 Объявляет — TSet<FName> ShaderNamesA, ShaderNamesB;
342 Вызывает FilteredDefinesA.GetKeys(ShaderNamesA)
343 Вызывает FilteredDefinesB.GetKeys(ShaderNamesB)
345 Вызывает ShadersWithError.Append(ShaderNamesA.Difference(ShaderNamesB))
346 Вызывает ShadersWithError.Append(ShaderNamesB.Difference(ShaderNamesA))
350 Перебор — for (const auto& ShaderIt : FilteredDefinesA)
352   Объявляет — const TArray<FDefine>& DefinesA = ShaderIt.Value;
353   Объявляет — const TArray<FDefine>* DefinesB = FilteredDefinesB.Find(ShaderIt.Key);
355   Если (DefinesB && DefinesA != *DefinesB)
357     Вызывает ShadersWithError.Add(ShaderIt.Key)
361 Если (ShadersWithError.Num() > 0)
363   Объявляет — FString ShaderListString = *FString::JoinBy(ShadersWithError, TEXT("\n    "), [](const FName& A) { return A.ToString(); });
364   Вызывает UE_LOGF(LogShaders, Fatal, "It has been detected that one or more global shaders are configured differently between platform '%ls' and '%ls' for " "shader format '%ls'. This is unsupported, and could result in data mismatches in the Derived Data Cache. Please check that all entries " "of '[GlobalShaderDefines]` in the various engine config .ini files are the same for these shaders on all platforms that use this shader " "model.\n\nGlobal shaders with errors:\n    %ls\n", *PlatformA.Name.ToString(), *PlatformB.Name.ToString(), *ShaderFormat.ToString(), *ShaderListString)
```

<a id="sym-1519967"></a>

## FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat::__anon4fbf34530202

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 312 · function

```
FShaderDefines FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat::__anon4fbf34530202(const FShaderDefines& ShaderDefines)
```

Лямбда AST · строки 312–332

```
311 Захват лямбды — [ShaderFormat]
313 Объявляет — FShaderDefines FilteredShaderDefines;
315 Перебор — for (const auto& ShaderIt : ShaderDefines)
317   Объявляет — TArray<FDefine> FilteredDefines = ShaderIt.Value.FilterByPredicate( [ShaderFormat](const FDefine& Define) { return Define.ShaderFormat == NAME_None || Define.ShaderFormat == ShaderFormat; });
323   Если (FilteredDefines.Num() > 0)
326     Вызывает FilteredDefines.Sort()
327     Вызывает FilteredShaderDefines.Add(ShaderIt.Key, MoveTemp(FilteredDefines))
331 Возвращает MoveTemp(FilteredShaderDefines)
```

<a id="sym-1519968"></a>

## FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat::__anon4fbf34530202::__anon4fbf34530302

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 319 · function

```
FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat::__anon4fbf34530202::__anon4fbf34530302(const FDefine& Define)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [ShaderFormat]
320 Возвращает Define.ShaderFormat == NAME_None || Define.ShaderFormat == ShaderFormat
```

<a id="sym-1519969"></a>

## FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat::__anon4fbf34530402

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 363 · function

```
FGlobalShaderConfigDefines::ErrorCheckPlatformsForShaderFormat::__anon4fbf34530402(const FName& A)
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — []
363 Возвращает A.ToString()
```

<a id="sym-1519970"></a>

## FGlobalShaderMapId::FGlobalShaderMapId

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 380 · function

```
FGlobalShaderMapId::FGlobalShaderMapId(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform)
```

AST · строки 380–469

```
382 Если (TargetPlatform == nullptr)
384   Записывает в TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
385   Вызывает check(TargetPlatform)
388 Записывает в ShaderPlatform значение Platform
389 Записывает в IniPlatformName значение FName(TargetPlatform->IniPlatformName())
391 Вызывает LayoutParams.InitializeForPlatform(TargetPlatform)
392 Объявляет — const EShaderPermutationFlags PermutationFlags = GetShaderPermutationFlags();
393 Объявляет — TArray<FShaderType*> ShaderTypes;
394 Объявляет — TArray<const FShaderPipelineType*> ShaderPipelineTypes;
396 Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
398   Объявляет — FGlobalShaderType* GlobalShaderType = ShaderTypeIt->GetGlobalShaderType();
399   Если (!GlobalShaderType)
401     Переходит к следующей итерации — continue;
404   Объявляет — bool bList = false;
405   Цикл — for (int32 PermutationId = 0; PermutationId < GlobalShaderType->GetPermutationCount(); PermutationId++)
407     Если (GlobalShaderType->ShouldCompilePermutation(Platform, PermutationId, PermutationFlags))
409       Записывает в bList значение true
410       Выходит из ближайшего цикла или switch — break;
414   Если (bList)
416     Вызывает ShaderTypes.Add(GlobalShaderType)
420 Объявляет — const TArray<FShaderPipelineType*>& SortedMaterialPipelineTypes = FShaderPipelineType::GetSortedTypes(FShaderType::EShaderTypeForDynamicCast::Global);
422 Перебор — for (FShaderPipelineType* Pipeline : SortedMaterialPipelineTypes)
424   Вызывает check(Pipeline)
425   Если (Pipeline->IsGlobalTypePipeline())
427     Объявляет — int32 NumStagesNeeded = 0;
428     Объявляет — auto& StageTypes = Pipeline->GetStages();
429     Перебор — for (const FShaderType* Shader : StageTypes)
431       Объявляет — const FGlobalShaderType* GlobalShaderType = Shader->GetGlobalShaderType();
432       Если (GlobalShaderType->ShouldCompilePermutation(Platform, /* PermutationId = */ 0, PermutationFlags))
434         Операция — ++NumStagesNeeded
436       Иначе
438         Выходит из ближайшего цикла или switch — break;
442     Если (NumStagesNeeded == StageTypes.Num())
444       Вызывает ShaderPipelineTypes.Add(Pipeline)
450 Вызывает ShaderTypes.Sort(FCompareShaderTypes())
451 Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderTypes.Num(); TypeIndex++)
453   Объявляет — FShaderType* ShaderType = ShaderTypes[TypeIndex];
454   Объявляет — FShaderTypeDependency Dependency(ShaderType, Platform);
456   Объявляет — const TCHAR* ShaderFilename = ShaderType->GetShaderFilename();
458   Объявляет — TArray<FShaderTypeDependency>& Dependencies = ShaderFilenameToDependenciesMap.FindOrAdd(ShaderFilename);
460   Вызывает Dependencies.Add(Dependency)
463 Цикл — for (int32 TypeIndex = 0; TypeIndex < ShaderPipelineTypes.Num(); TypeIndex++)
465   Объявляет — const FShaderPipelineType* Pipeline = ShaderPipelineTypes[TypeIndex];
466   Объявляет — FShaderPipelineTypeDependency Dependency(Pipeline, Platform);
467   Вызывает ShaderPipelineTypeDependencies.Add(Dependency)
```

<a id="sym-1519971"></a>

## FGlobalShaderMapId::AppendKeyString

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 471 · function

```
void FGlobalShaderMapId::AppendKeyString(FString & KeyString,const TArray<FShaderTypeDependency> & Dependencies) const
```

AST · строки 471–502

```
473 Ветка препроцессора — #if WITH_EDITOR
475   Вызывает LayoutParams.AppendKeyString(KeyString)
478   Объявляет — const FSHAHash LayoutHash = GetShaderTypeLayoutHash(StaticGetTypeLayoutDesc<FGlobalShaderMapContent>(), LayoutParams);
479   Вызывает KeyString.AppendChar('_')
480   Вызывает LayoutHash.AppendString(KeyString)
481   Вызывает KeyString.AppendChar('_')
484   Объявляет — const FName PreferredShaderCodeFormat = FDataDrivenShaderPlatformInfo::GetPreferredShaderCodeFormat(ShaderPlatform);
485   Если (PreferredShaderCodeFormat != NAME_None)
487     Вызывает KeyString.Append(PreferredShaderCodeFormat.ToString())
488     Вызывает KeyString.AppendChar('_')
491   Вызывает AppendKeyStringShaderDependencies(Dependencies, ShaderPipelineTypeDependencies, TConstArrayView<FVertexFactoryTypeDependency>(), LayoutParams, KeyString)
494   Перебор — for (const FShaderTypeDependency& ShaderTypeDependency : Dependencies)
496     Объявляет — const FShaderType* ShaderType = FindShaderTypeByName(ShaderTypeDependency.ShaderTypeName);
498     Вызывает FGlobalShaderConfigDefines::AppendKeyString(KeyString, ShaderType->GetFName(), ShaderTypeDependency.PermutationId, IniPlatformName, ShaderPlatform)
```

<a id="sym-1519972"></a>

## FGlobalShaderMapId::WithEditorOnly

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 504 · function

```
bool FGlobalShaderMapId::WithEditorOnly() const
```

Возвращает результат LayoutParams.WithEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает LayoutParams.WithEditorOnly()
```

<a id="sym-1519973"></a>

## FGlobalShaderType::ShouldCompilePipeline

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 509 · function

```
bool FGlobalShaderType::ShouldCompilePipeline(const FShaderPipelineType * ShaderPipelineType,EShaderPlatform Platform,EShaderPermutationFlags Flags)
```

AST · строки 509–521

```
511 Перебор — for (const FShaderType* ShaderType : ShaderPipelineType->GetStages())
513   Объявляет — const FGlobalShaderPermutationParameters Parameters(ShaderType->GetFName(), Platform, kUniqueShaderPermutationId, Flags);
514   Вызывает checkSlow(ShaderType->GetGlobalShaderType())
515   Если (!ShaderType->ShouldCompilePermutation(Parameters))
517     Возвращает false
520 Возвращает true
```

<a id="sym-1519974"></a>

## FGlobalShaderType::ForEachCompiledPermutation

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 523 · function

```
bool FGlobalShaderType::ForEachCompiledPermutation(EShaderPlatform Platform,EShaderPermutationFlags PermutationFlags,TFunction<bool (int32)> Function)
```

AST · строки 523–562

```
525 Объявляет — bool bSuccess = true;
526 Если (FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(Platform) && (GetSpecializationCount() > 0))
529   Объявляет — TSet<int32> UnspecializedIDs;
530   Вызывает UnspecializedIDs.Reserve(GetPermutationCount())
531   Цикл — for (int32 PermutationId = 0; PermutationId < GetPermutationCount(); PermutationId++)
533     Если (ShouldCompilePermutation(Platform, PermutationId, PermutationFlags))
535       Вызывает UnspecializedIDs.Add(GetUnspecializedId(PermutationId))
538   Перебор — for (int32 PermutationId : UnspecializedIDs)
540     Если (!Function(PermutationId))
542       Записывает в bSuccess значение false
543       Выходит из ближайшего цикла или switch — break;
547 Иначе
549   Цикл — for (int32 PermutationId = 0; PermutationId < GetPermutationCount(); PermutationId++)
551     Если (ShouldCompilePermutation(Platform, PermutationId, PermutationFlags))
553       Если (!Function(PermutationId))
555         Записывает в bSuccess значение false
556         Выходит из ближайшего цикла или switch — break;
561 Возвращает bSuccess
```

<a id="sym-1519975"></a>

## FGlobalShader::FGlobalShader

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 565 · function

```
FGlobalShader::FGlobalShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 565–567

```
566 Инициализирует — : FShader(Initializer)
567 Пустое тело функции.
```

<a id="sym-1519976"></a>

## FGlobalShaderType::SetupCompileEnvironment

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 570 · function

```
void FGlobalShaderType::SetupCompileEnvironment(EShaderPlatform Platform,int32 PermutationId,EShaderPermutationFlags Flags,FShaderCompilerEnvironment & Environment) const
```

AST · строки 570–579

```
572 Объявляет — FGlobalShaderPermutationParameters Parameters(GetFName(), Platform, PermutationId, Flags);
575 Вызывает FGlobalShaderConfigDefines::ApplyConfigDefines(Parameters, Environment)
578 Вызывает ModifyCompilationEnvironment(Parameters, Environment)
```

<a id="sym-1519977"></a>

## GetGlobalShaderMap

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 582 · function

```
FGlobalShaderMap * GetGlobalShaderMap(EShaderPlatform Platform)
```

AST · строки 582–587

```
585 Вызывает check(GGlobalShaderMap[Platform])
586 Возвращает GGlobalShaderMap[Platform]
```

<a id="sym-1519978"></a>

## PrimeGlobalShaderSourceHashCache

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 589 · function

```
void PrimeGlobalShaderSourceHashCache(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform)
```

AST · строки 589–626

```
591 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrimeGlobalShaderSourceHashCache)
593 Ветка препроцессора — #if WITH_EDITOR
594   Объявляет — FPlatformTypeLayoutParameters LayoutParams;
595   Вызывает LayoutParams.InitializeForPlatform(TargetPlatform)
596   Объявляет — const EShaderPermutationFlags PermutationFlags = GetShaderPermutationFlags(LayoutParams);
598   Объявляет — TArray<FGlobalShaderType*> ShaderTypesToHash;
599   Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
601     Объявляет — FGlobalShaderType* GlobalShaderType = ShaderTypeIt->GetGlobalShaderType();
602     Если (!GlobalShaderType)
604       Переходит к следующей итерации — continue;
607     Цикл — for (int32 PermutationId = 0; PermutationId < GlobalShaderType->GetPermutationCount(); PermutationId++)
609       Если (GlobalShaderType->ShouldCompilePermutation(Platform, PermutationId, PermutationFlags))
611         Вызывает ShaderTypesToHash.Add(GlobalShaderType)
612         Выходит из ближайшего цикла или switch — break;
617   Объявляет — TArray<FString> ShaderFilenames;
618   Вызывает ShaderFilenames.Reserve(ShaderTypesToHash.Num())
619   Перебор — for (FGlobalShaderType* GlobalShaderType : ShaderTypesToHash)
621     Вызывает ShaderFilenames.Add(GlobalShaderType->GetShaderFilename())
624   Вызывает PrimeShaderFileHashCache(ShaderFilenames, Platform)
```

<a id="sym-1519979"></a>

## FGlobalShaderMapSection::CreateFromArchive

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 628 · function

```
FGlobalShaderMapSection * FGlobalShaderMapSection::CreateFromArchive(FArchive & Ar)
```

AST · строки 628–638

```
630 Объявляет — FGlobalShaderMapSection* Section = new FGlobalShaderMapSection();
631 Объявляет — FShaderSerializeContext Ctx(Ar);
632 Если (Section->Serialize(Ctx))
634   Возвращает Section
636 Операция — delete Section
637 Возвращает nullptr
```

<a id="sym-1519980"></a>

## FGlobalShaderMapSection::CreateFromCache

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 641 · function

```
FGlobalShaderMapSection * FGlobalShaderMapSection::CreateFromCache(FShaderCacheLoadContext & Ctx)
```

AST · строки 641–652

```
643 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FGlobalShaderMapSection::CreateFromCache)
645 Объявляет — FGlobalShaderMapSection* Section = new FGlobalShaderMapSection();
646 Если (Section->Serialize(Ctx))
648   Возвращает Section
650 Операция — delete Section
651 Возвращает nullptr
```

<a id="sym-1519981"></a>

## FGlobalShaderMapSection::Serialize

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 655 · function

```
bool FGlobalShaderMapSection::Serialize(FShaderSerializeContext & Ctx)
```

Возвращает результат Super::Serialize с аргументами Ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает Super::Serialize(Ctx)
```

<a id="sym-1519982"></a>

## FGlobalShaderMapSection::GetShader

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 660 · function

```
TShaderRef<FShader> FGlobalShaderMapSection::GetShader(EShaderPlatform ShaderPlatform,FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 660–665

```
662 Объявляет — const bool bSupportsSpecConsts = FDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(ShaderPlatform);
663 Объявляет — FShader* Shader = GetContent()->GetShader(ShaderType, bSupportsSpecConsts ? ShaderType->GetUnspecializedId(PermutationId) : PermutationId);
664 Возвращает Shader ? TShaderRef<FShader>(Shader, *this, bSupportsSpecConsts ? ShaderType->GetSpecializationValues(PermutationId) : FSpecializationContainerType()) : TShaderRef<FShader>()
```

<a id="sym-1519983"></a>

## FGlobalShaderMapSection::GetShaderPipeline

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 667 · function

```
FShaderPipelineRef FGlobalShaderMapSection::GetShaderPipeline(const FShaderPipelineType * PipelineType) const
```

AST · строки 667–671

```
669 Объявляет — FShaderPipeline* Pipeline = GetContent()->GetShaderPipeline(PipelineType);
670 Возвращает Pipeline ? FShaderPipelineRef(Pipeline, *this) : FShaderPipelineRef()
```

<a id="sym-1519984"></a>

## FGlobalShaderMapSection::GetShaderList

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 673 · function

```
void FGlobalShaderMapSection::GetShaderList(TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 673–676

```
675 Вызывает GetContent()->GetShaderList(*this, OutShaders)
```

<a id="sym-1519985"></a>

## FGlobalShaderMapSection::GetShaderPipelineList

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 678 · function

```
void FGlobalShaderMapSection::GetShaderPipelineList(TArray<FShaderPipelineRef> & OutShaderPipelines) const
```

AST · строки 678–681

```
680 Вызывает GetContent()->GetShaderPipelineList(*this, OutShaderPipelines, FShaderPipeline::EAll)
```

<a id="sym-1519986"></a>

## FGlobalShaderMap::FGlobalShaderMap

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 683 · function

```
FGlobalShaderMap::FGlobalShaderMap(EShaderPlatform InPlatform)
```

AST · строки 683–686

```
684 Инициализирует — : Platform(InPlatform)
685 Пустое тело функции.
```

<a id="sym-1519987"></a>

## FGlobalShaderMap::~FGlobalShaderMap

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 688 · function

```
FGlobalShaderMap::~FGlobalShaderMap()
```

Передаёт управление ReleaseAllSections без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает ReleaseAllSections()
```

<a id="sym-1519988"></a>

## FGlobalShaderMap::GetShader

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 693 · function

```
TShaderRef<FShader> FGlobalShaderMap::GetShader(FShaderType * ShaderType,int32 PermutationId) const
```

AST · строки 693–697

```
695 Объявляет — FGlobalShaderMapSection* const* Section = SectionMap.Find(ShaderType->GetHashedShaderFilename());
696 Возвращает Section ? (*Section)->GetShader(Platform, ShaderType, PermutationId) : TShaderRef<FShader>()
```

<a id="sym-1519989"></a>

## FGlobalShaderMap::GetShaderPipeline

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 699 · function

```
FShaderPipelineRef FGlobalShaderMap::GetShaderPipeline(const FShaderPipelineType * ShaderPipelineType) const
```

AST · строки 699–703

```
701 Объявляет — FGlobalShaderMapSection* const* Section = SectionMap.Find(ShaderPipelineType->GetHashedPrimaryShaderFilename());
702 Возвращает Section ? (*Section)->GetShaderPipeline(ShaderPipelineType) : FShaderPipelineRef()
```

<a id="sym-1519990"></a>

## FGlobalShaderMap::BeginCreateAllShaders

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 705 · function

```
void FGlobalShaderMap::BeginCreateAllShaders()
```

AST · строки 705–711

```
707 Перебор — for (const auto& It : SectionMap)
709   Вызывает It.Value->GetResource()->BeginCreateAllShaders()
```

<a id="sym-1519991"></a>

## FGlobalShaderMap::GetOutdatedTypes

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 714 · function

```
void FGlobalShaderMap::GetOutdatedTypes(TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

AST · строки 714–720

```
716 Перебор — for (const auto& It : SectionMap)
718   Вызывает It.Value->GetOutdatedTypes(OutdatedShaderTypes, OutdatedShaderPipelineTypes, OutdatedFactoryTypes)
```

<a id="sym-1519992"></a>

## FGlobalShaderMap::SaveShaderStableKeys

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 722 · function

```
void FGlobalShaderMap::SaveShaderStableKeys(EShaderPlatform TargetShaderPlatform)
```

AST · строки 722–729

```
724 Объявляет — FStableShaderKeyAndValue SaveKeyVal;
725 Перебор — for (const auto& It : SectionMap)
727   Вызывает It.Value->SaveShaderStableKeys(TargetShaderPlatform, SaveKeyVal)
```

<a id="sym-1519993"></a>

## FGlobalShaderMap::IsEmpty

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 733 · function

```
bool FGlobalShaderMap::IsEmpty() const
```

AST · строки 733–743

```
735 Перебор — for (const auto& It : SectionMap)
737   Если (!It.Value->GetContent()->IsEmpty())
739     Возвращает false
742 Возвращает true
```

<a id="sym-1519994"></a>

## FGlobalShaderMap::IsComplete

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 745 · function

```
bool FGlobalShaderMap::IsComplete(const ITargetPlatform * TargetPlatform) const
```

AST · строки 745–786

```
747 Объявляет — FGlobalShaderMapId ShaderMapId(Platform, TargetPlatform);
750 Объявляет — const EShaderPermutationFlags PermutationFlags = ShaderMapId.GetShaderPermutationFlags() & ~EShaderPermutationFlags::IsODSCOnly;
753 Цикл — for (TLinkedList<FShaderType*>::TIterator ShaderTypeIt(FShaderType::GetTypeList()); ShaderTypeIt; ShaderTypeIt.Next())
755   Объявляет — FGlobalShaderType* GlobalShaderType = ShaderTypeIt->GetGlobalShaderType();
756   Если (!GlobalShaderType)
758     Переходит к следующей итерации — continue;
761   Объявляет — int32 PermutationCountToCompile = 0;
762   Объявляет — const bool bSuccess = GlobalShaderType->ForEachCompiledPermutation(Platform, PermutationFlags, [&](int32 PermutationId) { return HasShader(GlobalShaderType, PermutationId); });
766   Если (!bSuccess)
768     Возвращает false
774 Цикл — for (TLinkedList<FShaderPipelineType*>::TIterator ShaderPipelineIt(FShaderPipelineType::GetTypeList()); ShaderPipelineIt; ShaderPipelineIt.Next())
776   Объявляет — const FShaderPipelineType* Pipeline = *ShaderPipelineIt;
777   Если (Pipeline->IsGlobalTypePipeline() && FGlobalShaderType::ShouldCompilePipeline(Pipeline, Platform, PermutationFlags) && !HasShaderPipeline(Pipeline))
781     Возвращает false
785 Возвращает true
```

<a id="sym-1519995"></a>

## FGlobalShaderMap::IsComplete::__anon4fbf34530502

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 763 · function

```
FGlobalShaderMap::IsComplete::__anon4fbf34530502(int32 PermutationId)
```

Лямбда AST · строки 763–765

```
762 Захват лямбды — [&]
764 Возвращает HasShader(GlobalShaderType, PermutationId)
```

<a id="sym-1519996"></a>

## FGlobalShaderMap::Empty

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 788 · function

```
void FGlobalShaderMap::Empty()
```

AST · строки 788–794

```
790 Перебор — for (const auto& It : SectionMap)
792   Вызывает It.Value->GetMutableContent()->Empty()
```

<a id="sym-1519997"></a>

## FGlobalShaderMap::ReleaseAllSections

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 796 · function

```
void FGlobalShaderMap::ReleaseAllSections()
```

AST · строки 796–803

```
798 Перебор — for (auto& It : SectionMap)
800   Операция — delete It.Value
802 Вызывает SectionMap.Empty()
```

<a id="sym-1519998"></a>

## FGlobalShaderMap::FindOrAddShader

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 805 · function

```
FShader * FGlobalShaderMap::FindOrAddShader(const FShaderType * ShaderType,int32 PermutationId,FShader * Shader)
```

AST · строки 805–814

```
807 Объявляет — const FHashedName HashedFilename(ShaderType->GetHashedShaderFilename());
808 Объявляет — FGlobalShaderMapSection*& Section = SectionMap.FindOrAdd(HashedFilename);
809 Если (!Section)
811   Записывает в Section значение new FGlobalShaderMapSection(Platform, HashedFilename)
813 Возвращает Section->GetMutableContent()->FindOrAddShader(ShaderType->GetHashedName(), PermutationId, Shader)
```

<a id="sym-1519999"></a>

## FGlobalShaderMap::FindOrAddShaderPipeline

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 816 · function

```
FShaderPipeline * FGlobalShaderMap::FindOrAddShaderPipeline(const FShaderPipelineType * ShaderPipelineType,FShaderPipeline * ShaderPipeline)
```

AST · строки 816–824

```
818 Объявляет — FGlobalShaderMapSection*& Section = SectionMap.FindOrAdd(ShaderPipelineType->GetHashedPrimaryShaderFilename());
819 Если (!Section)
821   Записывает в Section значение new FGlobalShaderMapSection(Platform, ShaderPipelineType->GetHashedPrimaryShaderFilename())
823 Возвращает Section->GetMutableContent()->FindOrAddShaderPipeline(ShaderPipeline)
```

<a id="sym-1520000"></a>

## FGlobalShaderMap::RemoveShaderTypePermutaion

Source/Runtime/RenderCore/Private/GlobalShader.cpp, строка 826 · function

```
void FGlobalShaderMap::RemoveShaderTypePermutaion(const FShaderType * Type,int32 PermutationId)
```

AST · строки 826–833

```
828 Объявляет — FGlobalShaderMapSection** Section = SectionMap.Find(Type->GetHashedShaderFilename());
829 Если (Section)
831   Вызывает (*Section)->GetMutableContent()->RemoveShaderTypePermutaion(Type->GetHashedName(), PermutationId)
```

