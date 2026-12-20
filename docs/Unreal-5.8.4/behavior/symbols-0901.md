# Записи 900001–901000

[По модулям](README.md) · [Предыдущий том](symbols-0900.md) · [Следующий том](symbols-0902.md)

<a id="sym-900001"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::~FRivermaxInputAncStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 17 · function

```
UE::RivermaxCore::Private::FRivermaxInputAncStream::~FRivermaxInputAncStream()
```

Передаёт управление Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Uninitialize()
```

<a id="sym-900002"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::GetThreadName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 22 · function

```
FString UE::RivermaxCore::Private::FRivermaxInputAncStream::GetThreadName() const
```

Возвращает результат TEXT с аргументами "Rivermax ANC InputStream Thread". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("Rivermax ANC InputStream Thread")
```

<a id="sym-900003"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::OnStreamCreated

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 27 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::OnStreamCreated()
```

AST · строки 27–30

```
29 Записывает в BufferConfiguration.DataStride значение CachedAPI->rmx_input_get_stride_size(&StreamParameters, BufferConfiguration.DataBlockID)
```

<a id="sym-900004"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::GetMaxCompletionChunkSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 32 · function

```
size_t UE::RivermaxCore::Private::FRivermaxInputAncStream::GetMaxCompletionChunkSize() const
```

AST · строки 32–35

```
34 Возвращает 100
```

<a id="sym-900005"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 37 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::LogStreamDescriptionOnCreation() const
```

AST · строки 37–41

```
39 Вызывает UE_LOG(LogRivermax, Display, TEXT("ANC Input stream started listening to %s:%d on interface %s"), *Options.StreamAddress, Options.Port, *Options.InterfaceAddress)
```

<a id="sym-900006"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::PrintStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 43 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::PrintStats()
```

AST · строки 43–57

```
45 Вызывает UE_LOG(LogRivermax, Verbose, TEXT("ANC Input stream %d (%s:%u): Packets=%llu, AncOK=%llu, Bytes=%llu, ChecksumErr=%llu, ParseErr=%llu, InvalidHdr=%llu, EmptyCompl=%llu"), StreamId, *Options.StreamAddress, Options.Port, StreamStats.PacketsReceived, StreamStats.AncPacketsReceived, StreamStats.BytesReceived, StreamStats.ChecksumErrors, StreamStats.ParsingErrors, StreamStats.InvalidHeaderCount, StreamStats.EmptyCompletionCount)
```

<a id="sym-900007"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 59 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseChunks(const rmx_input_completion * Completion)
```

AST · строки 59–83

```
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::AncParseChunks)
62 Объявляет — const size_t PacketCount = rmx_input_get_completion_chunk_size(Completion);
64 Цикл — for (uint64 StrideIndex = 0; StrideIndex < PacketCount; ++StrideIndex)
66   Объявляет — const uint8* DataPtr = reinterpret_cast<const uint8*>(rmx_input_get_completion_ptr(Completion, BufferConfiguration.DataBlockID));
67   Обновляет DataPtr операцией += с StrideIndex * BufferConfiguration.DataStride
69   Объявляет — const rmx_input_packet_info* PacketInfo = CachedAPI->rmx_input_get_packet_info(&ChunkHandle, StrideIndex);
70   Объявляет — const size_t DataSize = rmx_input_get_packet_size(PacketInfo, BufferConfiguration.DataBlockID);
72   Если (DataSize > 0)
74     Операция — ++StreamStats.PacketsReceived
75     Обновляет StreamStats.BytesReceived операцией += с DataSize
76     Вызывает ParseAncPacket(DataPtr, DataSize)
78   Иначе
80     Операция — ++StreamStats.EmptyCompletionCount
```

<a id="sym-900008"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseAncPacket

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 85 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseAncPacket(const uint8 * DataPtr,size_t DataSize)
```

AST · строки 85–281

```
92 Если (DataSize < 14)
94   Операция — ++StreamStats.InvalidHeaderCount
95   Завершает вызов без значения
98 Объявляет — const uint8* HeaderPtr = DataPtr;
101 Обновляет HeaderPtr операцией += с 12
102 Объявляет — uint16 EtherType = (uint16(HeaderPtr[0]) << 8) | HeaderPtr[1];
103 Обновляет HeaderPtr операцией += с 2
106 Цикл с условием — while (EtherType == 0x8100 || EtherType == 0x88A8)
108   Если ((size_t)(HeaderPtr + 4 - DataPtr) > DataSize)
110     Операция — ++StreamStats.InvalidHeaderCount
111     Завершает вызов без значения
113   Обновляет HeaderPtr операцией += с 2
114   Записывает в EtherType значение (uint16(HeaderPtr[0]) << 8) | HeaderPtr[1]
115   Обновляет HeaderPtr операцией += с 2
119 Объявляет — size_t IPHeaderSize;
120 Если (EtherType == 0x0800)
122   Если ((size_t)(HeaderPtr + 1 - DataPtr) > DataSize)
124     Операция — ++StreamStats.InvalidHeaderCount
125     Завершает вызов без значения
127   Записывает в IPHeaderSize значение size_t(HeaderPtr[0] & 0x0F) * 4
128   Если (IPHeaderSize < 20)
130     Операция — ++StreamStats.InvalidHeaderCount
131     Завершает вызов без значения
134 Иначе
134   Если (EtherType == 0x86DD)
136     Записывает в IPHeaderSize значение 40
138   Иначе
140     Операция — ++StreamStats.InvalidHeaderCount
141     Завершает вызов без значения
144 Объявляет — const size_t NetworkHeaderSize = size_t(HeaderPtr - DataPtr) + IPHeaderSize + 8;
145 Если (DataSize <= NetworkHeaderSize)
147   Операция — ++StreamStats.InvalidHeaderCount
148   Завершает вызов без значения
150 Обновляет DataPtr операцией += с NetworkHeaderSize
151 Обновляет DataSize операцией -= с NetworkHeaderSize
153 Объявляет — FBigEndianHeaderUnpacker Unpacker(DataPtr, (int32)DataSize);
158 Объявляет — constexpr int32 RTPHeaderBits = 112;
159 Если (!Unpacker.CanRead(RTPHeaderBits))
161   Операция — ++StreamStats.InvalidHeaderCount
162   Завершает вызов без значения
166 Объявляет — const uint32 Version = Unpacker.GetNextField(2);
169 Вызывает Unpacker.SkipBits(1 + 1 + 4 + 1 + 7 + 16)
172 Объявляет — const uint32 Timestamp = Unpacker.GetNextField(32);
175 Вызывает Unpacker.SkipBits(32 + 16)
177 Если (Version != 2)
179   Операция — ++StreamStats.InvalidHeaderCount
180   Завершает вызов без значения
183 Объявляет — const uint32 FrameNumber = UE::RivermaxCore::Private::Utils::TimestampToFrameNumber(Timestamp, Options.FrameRate);
189 Объявляет — constexpr int32 ANCPayloadHeaderBits = 48;
190 Если (!Unpacker.CanRead(ANCPayloadHeaderBits))
192   Операция — ++StreamStats.ParsingErrors
193   Вызывает Listener->OnAncFrameReceptionError()
194   Завершает вызов без значения
198 Вызывает Unpacker.SkipBits(16)
201 Объявляет — const uint32 AncCount = Unpacker.GetNextField(8);
204 Вызывает Unpacker.SkipBits(2 + 22)
206 Если (AncCount == 0)
208   Завершает вызов без значения
213 Объявляет — constexpr int32 ANCDataHeaderBits = 62;
214 Объявляет — constexpr int32 BitsPerUDW = 10;
215 Объявляет — constexpr int32 BitsPerChecksum = 10;
217 Цикл — for (uint32 AncIndex = 0; AncIndex < AncCount; ++AncIndex)
219   Если (!Unpacker.CanRead(ANCDataHeaderBits))
221     Операция — ++StreamStats.ParsingErrors
222     Вызывает Listener->OnAncFrameReceptionError()
223     Выходит из ближайшего цикла или switch — break;
226   Вызывает Unpacker.SkipBits(1)
227   Объявляет — const uint16 LineNumber = (uint16)Unpacker.GetNextField(11);
228   Объявляет — const uint16 HorizOffset = (uint16)Unpacker.GetNextField(12);
229   Вызывает Unpacker.SkipBits(1 + 7)
230   Объявляет — const uint16 DID = (uint16)Unpacker.GetNextField(10);
231   Объявляет — const uint16 SDID = (uint16)Unpacker.GetNextField(10);
232   Объявляет — const uint16 RawDC = (uint16)Unpacker.GetNextField(10);
233   Объявляет — const uint8 UDWCount = DecodeDataCount(RawDC);
235   Если (!Unpacker.CanRead(UDWCount * BitsPerUDW + BitsPerChecksum))
237     Операция — ++StreamStats.ParsingErrors
238     Вызывает Listener->OnAncFrameReceptionError()
239     Выходит из ближайшего цикла или switch — break;
242   Объявляет — TArray<uint16> UDWs;
243   Вызывает UDWs.Reserve(UDWCount)
244   Цикл — for (uint8 iUDW = 0; iUDW < UDWCount; ++iUDW)
246     Вызывает UDWs.Add((uint16)Unpacker.GetNextField(BitsPerUDW))
249   Объявляет — const uint16 ReceivedChecksum = (uint16)Unpacker.GetNextField(BitsPerChecksum);
252   Объявляет — const int32 TotalAncBits = ANCDataHeaderBits + UDWCount * BitsPerUDW + BitsPerChecksum;
253   Объявляет — const int32 WordAlignBits = (32 - (TotalAncBits % 32)) % 32;
254   Вызывает Unpacker.SkipBits(WordAlignBits)
256   Если (!VerifyChecksum(DID, SDID, RawDC, UDWs, ReceivedChecksum))
258     Операция — ++StreamStats.ChecksumErrors
259     Вызывает Listener->OnAncFrameReceptionError()
260     Переходит к следующей итерации — continue;
263   Операция — ++StreamStats.AncPacketsReceived
265   Объявляет — FRivermaxInputAncFrameDescriptor Descriptor;
266   Записывает в Descriptor.Timestamp значение Timestamp
267   Записывает в Descriptor.FrameNumber значение FrameNumber
268   Записывает в Descriptor.DID значение DID
269   Записывает в Descriptor.SDID значение SDID
270   Записывает в Descriptor.LineNumber значение LineNumber
271   Записывает в Descriptor.HorizontalOffset значение HorizOffset
273   Объявляет — TSharedPtr<IRivermaxAncSample> Sample = Listener->OnAncFrameRequested(Descriptor);
274   Если (Sample.IsValid())
276     Вызывает Sample->SetAncData(DID, SDID, UDWs)
277     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::AncFrameDelivered DID=0x%02X SDID=0x%02X Frame=%u"), DID & 0xFF, SDID & 0xFF, FrameNumber))
278     Вызывает Listener->OnAncFrameReceived(Sample)
```

<a id="sym-900009"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::DecodeDataCount

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 283 · function

```
uint8 UE::RivermaxCore::Private::FRivermaxInputAncStream::DecodeDataCount(uint16 EncodedDataCount)
```

AST · строки 283–286

```
285 Возвращает static_cast<uint8>(EncodedDataCount & 0xFFu)
```

<a id="sym-900010"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::VerifyChecksum

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 288 · function

```
bool UE::RivermaxCore::Private::FRivermaxInputAncStream::VerifyChecksum(uint16 DID,uint16 SDID,uint16 DataCount,const TArray<uint16> & UDWs,uint16 ReceivedChecksum)
```

AST · строки 288–291

```
290 Возвращает UE::RivermaxCore::Private::Utils::ComputeAncChecksum(DID, SDID, DataCount, UDWs) == ReceivedChecksum
```

<a id="sym-900011"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::AllocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 293 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::AllocateBuffers()
```

AST · строки 293–299

```
295 Объявляет — constexpr uint32 CacheLineSize = PLATFORM_CACHE_LINE_SIZE;
296 Записывает в BufferConfiguration.DataMemory->addr значение FMemory::Malloc(BufferConfiguration.PayloadSize, CacheLineSize)
297 Объявляет — constexpr rmx_mkey_id InvalidKey = static_cast<rmx_mkey_id>(-1L);
298 Записывает в BufferConfiguration.DataMemory->mkey значение InvalidKey
```

<a id="sym-900012"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::DeallocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 301 · function

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::DeallocateBuffers()
```

AST · строки 301–308

```
303 Если (BufferConfiguration.DataMemory && BufferConfiguration.DataMemory->addr)
305   Вызывает FMemory::Free(BufferConfiguration.DataMemory->addr)
306   Записывает в BufferConfiguration.DataMemory->addr значение nullptr
```

<a id="sym-900013"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::InitializeStreamParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.cpp, строка 310 · function

```
bool UE::RivermaxCore::Private::FRivermaxInputAncStream::InitializeStreamParameters(FString & OutErrorMessage)
```

AST · строки 310–343

```
312 Объявляет — constexpr size_t BufferCapacity = 1 << 16;
313 Вызывает CachedAPI->rmx_input_set_mem_capacity_in_packets(&StreamParameters, BufferCapacity)
316 Объявляет — constexpr size_t SubBlockCount = 1;
317 Вызывает CachedAPI->rmx_input_set_mem_sub_block_count(&StreamParameters, SubBlockCount)
318 Вызывает CachedAPI->rmx_input_set_entry_size_range(&StreamParameters, BufferConfiguration.DataBlockID, BufferConfiguration.PayloadExpectedSize, BufferConfiguration.PayloadExpectedSize)
320 Объявляет — constexpr rmx_input_option InputOptions = RMX_INPUT_STREAM_CREATE_INFO_PER_PACKET;
321 Объявляет — constexpr rmx_input_timestamp_format TimestampFmt = RMX_INPUT_TIMESTAMP_RAW_NANO;
322 Вызывает CachedAPI->rmx_input_enable_stream_option(&StreamParameters, InputOptions)
323 Вызывает CachedAPI->rmx_input_set_timestamp_format(&StreamParameters, TimestampFmt)
325 Объявляет — const rmx_status Status = CachedAPI->rmx_input_determine_mem_layout(&StreamParameters);
326 Если (Status != RMX_OK)
328   Записывает в OutErrorMessage значение FString::Printf(TEXT("ANC: Could not determine memory layout for input stream using IP %s. Status: %d"), *Options.InterfaceAddress, Status)
329   Возвращает false
332 Записывает в BufferConfiguration.DataMemory значение CachedAPI->rmx_input_get_mem_block_buffer(&StreamParameters, BufferConfiguration.DataBlockID)
333 Если (!BufferConfiguration.DataMemory || BufferConfiguration.DataMemory->length <= 0)
335   Записывает в OutErrorMessage значение FString::Printf(TEXT("ANC: Could not get data memory block for device with IP %s."), *Options.InterfaceAddress)
336   Возвращает false
339 Записывает в BufferConfiguration.PayloadSize значение BufferConfiguration.DataMemory->length
341 Вызывает AllocateBuffers()
342 Возвращает true
```

<a id="sym-900014"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::FRivermaxInputAncStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 36 · prototype

```
UE::RivermaxCore::Private::FRivermaxInputAncStream::FRivermaxInputAncStream()
```

[Разбор связанной реализации](symbols-0900.md#sym-900000)

<a id="sym-900015"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::~FRivermaxInputAncStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 37 · prototype

```
UE::RivermaxCore::Private::FRivermaxInputAncStream::~FRivermaxInputAncStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900001)

<a id="sym-900016"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::GetThreadName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 41 · prototype

```
FString UE::RivermaxCore::Private::FRivermaxInputAncStream::GetThreadName() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900002)

Комментарий исходника

```
~ Begin FRivermaxInStream interface
```

<a id="sym-900017"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::InitializeStreamParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 42 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInputAncStream::InitializeStreamParameters(FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0901.md#sym-900013)

<a id="sym-900018"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::OnStreamCreated

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 43 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::OnStreamCreated()
```

[Разбор связанной реализации](symbols-0901.md#sym-900003)

<a id="sym-900019"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::GetMaxCompletionChunkSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 44 · prototype

```
size_t UE::RivermaxCore::Private::FRivermaxInputAncStream::GetMaxCompletionChunkSize() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900004)

<a id="sym-900020"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::DeallocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 45 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::DeallocateBuffers()
```

[Разбор связанной реализации](symbols-0901.md#sym-900012)

<a id="sym-900021"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 46 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseChunks(const rmx_input_completion * Completion)
```

[Разбор связанной реализации](symbols-0901.md#sym-900007)

<a id="sym-900022"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::PrintStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 47 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::PrintStats()
```

[Разбор связанной реализации](symbols-0901.md#sym-900006)

<a id="sym-900023"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 48 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::LogStreamDescriptionOnCreation() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900005)

<a id="sym-900024"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseAncPacket

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 55 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::ParseAncPacket(const uint8 * DataPtr,size_t DataSize)
```

[Разбор связанной реализации](symbols-0901.md#sym-900008)

Комментарий исходника

```
Parses a single RFC8331 ANC RTP packet.
```

<a id="sym-900025"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::DecodeDataCount

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 58 · prototype

```
uint8 UE::RivermaxCore::Private::FRivermaxInputAncStream::DecodeDataCount(uint16 EncodedDataCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900009)

Комментарий исходника

```
Returns the lower 8 bits of a parity-encoded 10-bit Data_Count word (the actual UDW count).
```

<a id="sym-900026"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::VerifyChecksum

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 63 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInputAncStream::VerifyChecksum(uint16 DID,uint16 SDID,uint16 DataCount,const TArray<uint16> & UDWs,uint16 ReceivedChecksum)
```

[Разбор связанной реализации](symbols-0901.md#sym-900010)

Комментарий исходника

```
Verifies the 10 bit RFC8331 checksum against DID, SDID, DataCount, and UDWs.
```

<a id="sym-900027"></a>

## UE::RivermaxCore::Private::FRivermaxInputAncStream::AllocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInAncStream.h, строка 65 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputAncStream::AllocateBuffers()
```

[Разбор связанной реализации](symbols-0901.md#sym-900011)

<a id="sym-900028"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::FRivermaxInStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 24 · function

```
UE::RivermaxCore::Private::FRivermaxInStream::FRivermaxInStream()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-900029"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::~FRivermaxInStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 28 · function

```
UE::RivermaxCore::Private::FRivermaxInStream::~FRivermaxInStream()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-900030"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 32 · function

```
bool UE::RivermaxCore::Private::FRivermaxInStream::Initialize(const FRivermaxInputStreamOptions & InOptions,IRivermaxInputStreamListener & InListener)
```

AST · строки 32–91

```
34 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::LoadModuleChecked<IRivermaxCoreModule>(TEXT("RivermaxCore"));
35 Если (RivermaxModule.GetRivermaxManager()->ValidateLibraryIsLoaded() == false)
37   Вызывает UE_LOG(LogRivermax, Warning, TEXT("Can't create Rivermax Input Stream. Library isn't initialized."))
38   Возвращает false
41 Записывает в Options значение InOptions
42 Записывает в Listener значение &InListener
43 Записывает в CachedAPI значение RivermaxModule.GetRivermaxManager()->GetApi()
44 Вызывает checkSlow(CachedAPI)
46 Вызывает OnPreInitialize(RivermaxModule)
48 Записывает в InitTaskFuture значение Async(EAsyncExecution::TaskGraph, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxInStream::InitStream); FScopeLock Lock(&GInputStreamInitCriticalSection); if (bIsShuttingDown.load(std::memory_order_acquire)) { return; } CachedAPI->rmx_input_init_stream(&StreamParameters, RMX_INPUT_RAW_PACKET); FString ErrorMessage; FNetworkSettings NetworkSettings; bool bWasSuccessful = InitializeNetworkSettings(NetworkSettings, ErrorMessage); if (bWasSuccessful) { bWasSuccessful = InitializeStreamParameters(ErrorMessage); if (bWasSuccessful) { bWasSuccessful = FinalizeStreamCreation(NetworkSettings, ErrorMessage); } } if (bWasSuccessful) { bIsActive = true; RivermaxThread = FRunnableThread::Create(this, *GetThreadName(), 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask()); LogStreamDescriptionOnCreation(); } else { UE_LOG(LogRivermax, Warning, TEXT("%s"), *ErrorMessage); DeallocateBuffers(); } FRivermaxInputInitializationResult Result; Result.bHasSucceed = bWasSuccessful; Result.bIsGPUDirectSupported = GetGPUDirectSupported(); Listener->OnInitializationCompleted(Result); })
90 Возвращает true
```

<a id="sym-900031"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Initialize::__anon73e0d1f60102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 49 · function

```
UE::RivermaxCore::Private::FRivermaxInStream::Initialize::__anon73e0d1f60102()
```

Лямбда AST · строки 49–88

```
48 Захват лямбды — [this]
50 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxInStream::InitStream)
51 Объявляет — FScopeLock Lock(&GInputStreamInitCriticalSection);
53 Если (bIsShuttingDown.load(std::memory_order_acquire))
55   Завершает вызов без значения
58 Вызывает CachedAPI->rmx_input_init_stream(&StreamParameters, RMX_INPUT_RAW_PACKET)
60 Объявляет — FString ErrorMessage;
61 Объявляет — FNetworkSettings NetworkSettings;
62 Объявляет — bool bWasSuccessful = InitializeNetworkSettings(NetworkSettings, ErrorMessage);
63 Если (bWasSuccessful)
65   Записывает в bWasSuccessful значение InitializeStreamParameters(ErrorMessage)
66   Если (bWasSuccessful)
68     Записывает в bWasSuccessful значение FinalizeStreamCreation(NetworkSettings, ErrorMessage)
72 Если (bWasSuccessful)
74   Записывает в bIsActive значение true
75   Записывает в RivermaxThread значение FRunnableThread::Create(this, *GetThreadName(), 128 * 1024, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
76   Вызывает LogStreamDescriptionOnCreation()
78 Иначе
80   Вызывает UE_LOG(LogRivermax, Warning, TEXT("%s"), *ErrorMessage)
81   Вызывает DeallocateBuffers()
84 Объявляет — FRivermaxInputInitializationResult Result;
85 Записывает в Result.bHasSucceed значение bWasSuccessful
86 Записывает в Result.bIsGPUDirectSupported значение GetGPUDirectSupported()
87 Вызывает Listener->OnInitializationCompleted(Result)
```

<a id="sym-900032"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Uninitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 93 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::Uninitialize()
```

AST · строки 93–116

```
95 Записывает в bIsShuttingDown значение true
97 Если (InitTaskFuture.IsReady() == false)
99   Вызывает InitTaskFuture.Wait()
102 Вызывает OnPreThreadStop()
104 Если (RivermaxThread != nullptr)
106   Вызывает Stop()
107   Вызывает RivermaxThread->Kill(true)
108   Операция — delete RivermaxThread
109   Записывает в RivermaxThread значение nullptr
110   Вызывает UE_LOG(LogRivermax, Log, TEXT("Rivermax Input stream has shutdown"))
113 Вызывает OnPostThreadStop()
115 Вызывает DeallocateBuffers()
```

<a id="sym-900033"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Process_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 118 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::Process_AnyThread()
```

AST · строки 118–148

```
120 Вызывает checkSlow(CachedAPI)
121 Объявляет — rmx_status Status = CachedAPI->rmx_input_get_next_chunk(&ChunkHandle);
122 Если (Status == RMX_OK)
124   Записывает в ConsecutiveChunkFailures значение 0
125   Объявляет — const rmx_input_completion* Completion = CachedAPI->rmx_input_get_chunk_completion(&ChunkHandle);
126   Если (Completion && rmx_input_get_completion_chunk_size(Completion) > 0)
128     Вызывает ParseChunks(Completion)
131 Иначе
133   Операция — ++ConsecutiveChunkFailures
134   Если (ConsecutiveChunkFailures == 1)
136     Вызывает UE_LOG(LogRivermax, Warning, TEXT("Input stream failed to get next chunk. Status: %d"), Status)
138   Иначе
138     Если (ConsecutiveChunkFailures >= MaxConsecutiveChunkFailures)
140       Вызывает UE_LOG(LogRivermax, Error, TEXT("Input stream has failed to get next chunk for %u consecutive attempts (Status: %d). Stopping."), ConsecutiveChunkFailures, Status)
141       Записывает в bIsActive значение false
142       Вызывает Listener->OnStreamError()
143       Завершает вызов без значения
147 Вызывает FPlatformProcess::SleepNoStats(UE::RivermaxCore::Private::Utils::SleepTimeSeconds)
```

<a id="sym-900034"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Init

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 150 · function

```
bool UE::RivermaxCore::Private::FRivermaxInStream::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–153

```
152 Возвращает true
```

<a id="sym-900035"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Run

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 155 · function

```
uint32 UE::RivermaxCore::Private::FRivermaxInStream::Run()
```

AST · строки 155–180

```
157 Цикл с условием — while (bIsActive)
159   Вызывает Process_AnyThread()
160   Вызывает LogStats()
163 Если (StreamId)
165   Вызывает checkSlow(CachedAPI)
166   Объявляет — rmx_status Status = CachedAPI->rmx_input_detach_flow(StreamId, &FlowAttribute);
167   Если (Status != RMX_OK)
169     Вызывает UE_LOG(LogRivermax, Warning, TEXT("Failed to detach flow from input stream %d. Status: %d"), StreamId, Status)
172   Записывает в Status значение CachedAPI->rmx_input_destroy_stream(StreamId)
173   Если (Status != RMX_OK)
175     Вызывает UE_LOG(LogRivermax, Warning, TEXT("Failed to destroy input stream %d. Status: %d"), StreamId, Status)
179 Возвращает 0
```

<a id="sym-900036"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Stop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 182 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::Stop()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в bIsActive значение false
```

<a id="sym-900037"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Exit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 187 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::Exit()
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-900038"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::InitializeNetworkSettings

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 191 · function

```
bool UE::RivermaxCore::Private::FRivermaxInStream::InitializeNetworkSettings(FNetworkSettings & OutSettings,FString & OutErrorMessage)
```

AST · строки 191–222

```
193 Вызывает FMemory::Memset(&OutSettings.DeviceInterface, 0, sizeof(OutSettings.DeviceInterface))
194 Если (inet_pton(AF_INET, StringCast<ANSICHAR>(*Options.InterfaceAddress).Get(), &OutSettings.DeviceInterface.sin_addr) != 1)
196   Записывает в OutErrorMessage значение FString::Printf(TEXT("Failed to convert device interface '%s' to network address"), *Options.InterfaceAddress)
197   Возвращает false
199 Записывает в OutSettings.DeviceInterface.sin_family значение AF_INET
201 Вызывает FMemory::Memset(&OutSettings.DestinationAddress, 0, sizeof(OutSettings.DestinationAddress))
202 Если (inet_pton(AF_INET, StringCast<ANSICHAR>(*Options.StreamAddress).Get(), &OutSettings.DestinationAddress.sin_addr) != 1)
204   Записывает в OutErrorMessage значение FString::Printf(TEXT("Failed to convert stream address '%s' to network address"), *Options.StreamAddress)
205   Возвращает false
207 Записывает в OutSettings.DestinationAddress.sin_family значение AF_INET
208 Записывает в OutSettings.DestinationAddress.sin_port значение ByteSwap((uint16)Options.Port)
210 Записывает в OutSettings.DeviceAddress.family значение AF_INET
211 Записывает в OutSettings.DeviceAddress.addr.ipv4 значение OutSettings.DeviceInterface.sin_addr
213 Объявляет — const rmx_status Status = CachedAPI->rmx_retrieve_device_iface(&OutSettings.RMXDeviceInterface, &OutSettings.DeviceAddress);
214 Если (Status != RMX_OK)
216   Записывает в OutErrorMessage значение FString::Printf(TEXT("Could not retrieve Rivermax interface for IP '%s'"), *Options.InterfaceAddress)
217   Возвращает false
220 Вызывает CachedAPI->rmx_input_set_stream_nic_address(&StreamParameters, reinterpret_cast<sockaddr*>(&OutSettings.DeviceInterface))
221 Возвращает true
```

<a id="sym-900039"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::FinalizeStreamCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 224 · function

```
bool UE::RivermaxCore::Private::FRivermaxInStream::FinalizeStreamCreation(const FNetworkSettings & NetworkSettings,FString & OutErrorMessage)
```

AST · строки 224–275

```
226 Объявляет — rmx_status Status = CachedAPI->rmx_input_create_stream(&StreamParameters, &StreamId);
227 Если (Status != RMX_OK)
229   Записывает в OutErrorMessage значение FString::Printf(TEXT("Could not create stream. Status: %d"), Status)
230   Возвращает false
233 Вызывает OnStreamCreated()
235 Объявляет — const size_t MaxChunkSize = GetMaxCompletionChunkSize();
236 Записывает в Status значение CachedAPI->rmx_input_set_completion_moderation(StreamId, 0, MaxChunkSize, 0)
237 Если (Status != RMX_OK)
239   Записывает в OutErrorMessage значение FString::Printf(TEXT("Could not setup completion moderation. Status: %d"), Status)
240   Объявляет — const rmx_status DestroyStatus = CachedAPI->rmx_input_destroy_stream(StreamId);
241   Если (DestroyStatus != RMX_OK)
243     Вызывает UE_LOG(LogRivermax, Warning, TEXT("Failed to destroy input stream %d after completion moderation failure. Status: %d"), StreamId, DestroyStatus)
245   Возвращает false
248 Вызывает CachedAPI->rmx_input_init_chunk_handle(&ChunkHandle, StreamId)
249 Вызывает CachedAPI->rmx_input_init_flow(&FlowAttribute)
250 Вызывает CachedAPI->rmx_input_set_flow_local_addr(&FlowAttribute, reinterpret_cast<const sockaddr*>(&NetworkSettings.DestinationAddress))
252 Объявляет — sockaddr_in SourceAddr;
253 Вызывает FMemory::Memset(&SourceAddr, 0, sizeof(SourceAddr))
254 Записывает в SourceAddr.sin_family значение AF_INET
255 Вызывает CachedAPI->rmx_input_set_flow_remote_addr(&FlowAttribute, reinterpret_cast<const sockaddr*>(&SourceAddr))
257 Вызывает CachedAPI->rmx_input_set_flow_tag(&FlowAttribute, FlowTag)
259 Вызывает ConfigureFlowParameters(FlowAttribute)
261 Записывает в Status значение CachedAPI->rmx_input_attach_flow(StreamId, &FlowAttribute)
262 Если (Status != RMX_OK)
264   Записывает в OutErrorMessage значение FString::Printf(TEXT("Could not attach flow to stream. Status: %d"), Status)
266   Объявляет — const rmx_status DestroyStatus = CachedAPI->rmx_input_destroy_stream(StreamId);
267   Если (DestroyStatus != RMX_OK)
269     Вызывает UE_LOG(LogRivermax, Warning, TEXT("Failed to destroy input stream %d after flow attach failure. Status: %d"), StreamId, DestroyStatus)
271   Возвращает false
274 Возвращает true
```

<a id="sym-900040"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::LogStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.cpp, строка 277 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::LogStats()
```

AST · строки 277–286

```
279 Объявляет — static constexpr double LoggingInterval = 1.0;
280 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
281 Если (CurrentTime - LastLoggingTimestamp >= LoggingInterval)
283   Записывает в LastLoggingTimestamp значение CurrentTime
284   Вызывает PrintStats()
```

<a id="sym-900041"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::FRivermaxInStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 38 · prototype

```
UE::RivermaxCore::Private::FRivermaxInStream::FRivermaxInStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900028)

<a id="sym-900042"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::~FRivermaxInStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 39 · prototype

```
UE::RivermaxCore::Private::FRivermaxInStream::~FRivermaxInStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900029)

<a id="sym-900043"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 43 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInStream::Initialize(const FRivermaxInputStreamOptions & InOptions,IRivermaxInputStreamListener & InListener)
```

[Разбор связанной реализации](symbols-0901.md#sym-900030)

Комментарий исходника

```
~ Begin IRivermaxInputStream interface
```

<a id="sym-900044"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Uninitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 44 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::Uninitialize()
```

[Разбор связанной реализации](symbols-0901.md#sym-900032)

<a id="sym-900045"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Process_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 47 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::Process_AnyThread()
```

[Разбор связанной реализации](symbols-0901.md#sym-900033)

<a id="sym-900046"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Init

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 50 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInStream::Init()
```

[Разбор связанной реализации](symbols-0901.md#sym-900034)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-900047"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Run

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 51 · prototype

```
uint32 UE::RivermaxCore::Private::FRivermaxInStream::Run()
```

[Разбор связанной реализации](symbols-0901.md#sym-900035)

<a id="sym-900048"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Stop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 52 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::Stop()
```

[Разбор связанной реализации](symbols-0901.md#sym-900036)

<a id="sym-900049"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::Exit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 53 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::Exit()
```

[Разбор связанной реализации](symbols-0901.md#sym-900037)

<a id="sym-900050"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::OnPreInitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 58 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::OnPreInitialize(IRivermaxCoreModule & RivermaxModule)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-900051"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::OnPreThreadStop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 61 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::OnPreThreadStop()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-900052"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::OnPostThreadStop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 64 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::OnPostThreadStop()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-900053"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::GetThreadName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 67 · prototype

```
FString UE::RivermaxCore::Private::FRivermaxInStream::GetThreadName() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900054"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::GetGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 70 · function

```
bool UE::RivermaxCore::Private::FRivermaxInStream::GetGPUDirectSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-900055"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::InitializeNetworkSettings

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 73 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInStream::InitializeNetworkSettings(FNetworkSettings & OutSettings,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0901.md#sym-900038)

Комментарий исходника

```
Resolves interface/stream IP addresses and configures the NIC address on StreamParameters.
```

<a id="sym-900056"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::InitializeStreamParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 76 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInStream::InitializeStreamParameters(FString & OutErrorMessage)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900057"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::FinalizeStreamCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 79 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInStream::FinalizeStreamCreation(const FNetworkSettings & NetworkSettings,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0901.md#sym-900039)

Комментарий исходника

```
Creates the Rivermax stream, sets up completion moderation, chunk handle, and attaches flow.
```

<a id="sym-900058"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::OnStreamCreated

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 82 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::OnStreamCreated()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900059"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::GetMaxCompletionChunkSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 85 · prototype

```
size_t UE::RivermaxCore::Private::FRivermaxInStream::GetMaxCompletionChunkSize() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900060"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::ConfigureFlowParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 88 · function

```
void UE::RivermaxCore::Private::FRivermaxInStream::ConfigureFlowParameters(rmx_input_flow & InFlow)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-900061"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::DeallocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 91 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::DeallocateBuffers()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900062"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::ParseChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 94 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::ParseChunks(const rmx_input_completion * Completion)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900063"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::PrintStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 97 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::PrintStats()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900064"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 100 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::LogStreamDescriptionOnCreation() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900065"></a>

## UE::RivermaxCore::Private::FRivermaxInStream::LogStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInStream.h, строка 103 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInStream::LogStats()
```

[Разбор связанной реализации](symbols-0901.md#sym-900040)

<a id="sym-900066"></a>

## UE::RivermaxCore::Private::FRivermaxScopedCudaContext::FRivermaxScopedCudaContext

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 24 · function

```
UE::RivermaxCore::Private::FRivermaxScopedCudaContext::FRivermaxScopedCudaContext(CUcontext InCtx)
```

AST · строки 24–37

```
24 Инициализирует — : Ctx(InCtx)
26 Если (Ctx)
28   Объявляет — const CUresult Res = FCUDAModule::CUDA().cuCtxPushCurrent(Ctx);
29   Записывает в bPushed значение (Res == CUDA_SUCCESS)
30   Ветка препроцессора — #if DO_CHECK
31     Если (!bPushed)
33       Вызывает UE_LOGF(LogRivermax, Warning, "cuCtxPushCurrent failed (err=%d)", (int32)Res)
```

<a id="sym-900067"></a>

## UE::RivermaxCore::Private::FRivermaxScopedCudaContext::~FRivermaxScopedCudaContext

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 39 · function

```
UE::RivermaxCore::Private::FRivermaxScopedCudaContext::~FRivermaxScopedCudaContext()
```

AST · строки 39–56

```
41 Если (bPushed)
43   Объявляет — CUcontext Popped = nullptr;
44   Объявляет — const CUresult Res = FCUDAModule::CUDA().cuCtxPopCurrent(&Popped);
45   Ветка препроцессора — #if DO_CHECK
46     Если (Res != CUDA_SUCCESS)
48       Вызывает UE_LOGF(LogRivermax, Warning, "cuCtxPopCurrent failed (err=%d)", (int32)Res)
50     Иначе
50       Если (Popped != Ctx)
52         Вызывает UE_LOGF(LogRivermax, Warning, "cuCtxPopCurrent popped unexpected context")
```

<a id="sym-900068"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::ResetSingleFrameTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 98 · function

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::ResetSingleFrameTracking()
```

Передаёт управление PayloadSizeReceived.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает PayloadSizeReceived.Empty()
```

<a id="sym-900069"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::EvaluateNewRTP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 103 · function

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::EvaluateNewRTP(const FRTPHeader & NewHeader)
```

AST · строки 103–112

```
105 Вызывает UpdateResolutionDetection(NewHeader)
106 Вызывает UpdatePayloadSizeTracking(NewHeader)
108 Если (NewHeader.bIsMarkerBit)
110   Вызывает ResetSingleFrameTracking()
```

<a id="sym-900070"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdateResolutionDetection

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 114 · function

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdateResolutionDetection(const FRTPHeader & NewHeader)
```

AST · строки 114–133

```
116 Если (NewHeader.bIsMarkerBit)
118   Объявляет — const FVideoFormatInfo ExpectedFormatInfo = FStandardVideoFormat::GetVideoFormatInfo(ExpectedSamplingType);
119   Объявляет — const uint16 LastPayloadSize = NewHeader.GetLastPayloadSize();
120   Если (LastPayloadSize % ExpectedFormatInfo.PixelGroupSize == 0)
122     Записывает в DetectedResolution.X значение NewHeader.GetLastRowOffset() + (LastPayloadSize / ExpectedFormatInfo.PixelGroupSize * ExpectedFormatInfo.PixelGroupCoverage)
123     Записывает в DetectedResolution.Y значение NewHeader.GetLastRowNumber() + 1
125     Записывает в bHasLoggedSamplingWarning значение false
127   Иначе
127     Если (!bHasLoggedSamplingWarning)
129       Записывает в bHasLoggedSamplingWarning значение true
130       Вызывает UE_LOGF(LogRivermax, Warning, "Detected incoming signal with unexpected sampling type.")
```

<a id="sym-900071"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdatePayloadSizeTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 135 · function

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdatePayloadSizeTracking(const FRTPHeader & NewHeader)
```

AST · строки 135–156

```
137 Если (NewHeader.SRD1.Length > 0)
139   Объявляет — uint32 PayloadSize = NewHeader.SRD1.Length;
140   Если (NewHeader.SRD1.bHasContinuation)
142     Обновляет PayloadSize операцией += с NewHeader.SRD2.Length
145   Если (PayloadSizeReceived.IsEmpty())
147     Записывает в CommonPayloadSize значение PayloadSize
149   Иначе
149     Если (!NewHeader.bIsMarkerBit && PayloadSize != CommonPayloadSize)
151       Записывает в CommonPayloadSize значение -1
154   Обновляет PayloadSizeReceived.FindOrAdd(PayloadSize) операцией += с 1
```

<a id="sym-900072"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::HasDetectedValidResolution

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 158 · function

```
bool UE::RivermaxCore::Private::FFrameDescriptionTrackingData::HasDetectedValidResolution() const
```

AST · строки 158–161

```
160 Возвращает DetectedResolution.X > 0 && DetectedResolution.Y > 0
```

<a id="sym-900073"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::FRivermaxInputVideoStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 163 · function

```
UE::RivermaxCore::Private::FRivermaxInputVideoStream::FRivermaxInputVideoStream()
```

Выполняет присваивание RivermaxStreamType из ERivermaxStreamType::ST2110_20. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в RivermaxStreamType значение ERivermaxStreamType::ST2110_20
```

<a id="sym-900074"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::~FRivermaxInputVideoStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 168 · function

```
UE::RivermaxCore::Private::FRivermaxInputVideoStream::~FRivermaxInputVideoStream()
```

Передаёт управление Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Uninitialize()
```

<a id="sym-900075"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreInitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 173 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreInitialize(IRivermaxCoreModule & RivermaxModule)
```

AST · строки 173–185

```
175 Записывает в FormatInfo значение FStandardVideoFormat::GetVideoFormatInfo(Options.PixelFormat)
176 Записывает в ExpectedPayloadSize значение CVarExpectedPayloadSize.GetValueOnGameThread()
177 Записывает в bIsDynamicHeaderEnabled значение RivermaxModule.GetRivermaxManager()->EnableDynamicHeaderSupport(Options.InterfaceAddress)
179 Если (Options.bEnforceVideoFormat)
181   Записывает в StreamResolution значение Options.EnforcedResolution
184 Записывает в FrameDescriptionTracking.ExpectedSamplingType значение Options.PixelFormat
```

<a id="sym-900076"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreThreadStop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 187 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreThreadStop()
```

AST · строки 187–201

```
189 Ветка препроцессора — #if PLATFORM_WINDOWS
190   Если (bIsUsingGPUDirect && GPUStream)
192     Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
193     Объявляет — FRivermaxScopedCudaContext CudaScopedContext(CudaModule.GetCudaContextForDevice(GPUDeviceIndex));
194     Объявляет — const CUresult Status = CudaModule.DriverAPI()->cuStreamSynchronize(reinterpret_cast<CUstream>(GPUStream));
195     Если (Status != CUDA_SUCCESS)
197       Вызывает UE_LOGF(LogRivermax, Warning, "CUDA Failed to synchronize stream. Status: %d", Status)
```

<a id="sym-900077"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPostThreadStop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 203 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPostThreadStop()
```

AST · строки 203–213

```
205 Если (bIsDynamicHeaderEnabled)
207   Если (IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>(TEXT("RivermaxCore")))
209     Вызывает RivermaxModule->GetRivermaxManager()->DisableDynamicHeaderSupport(Options.InterfaceAddress)
211   Записывает в bIsDynamicHeaderEnabled значение false
```

<a id="sym-900078"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetThreadName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 215 · function

```
FString UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetThreadName() const
```

Возвращает результат TEXT с аргументами "Rivermax InputStream Thread". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает TEXT("Rivermax InputStream Thread")
```

<a id="sym-900079"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 220 · function

```
bool UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetGPUDirectSupported() const
```

AST · строки 220–223

```
222 Возвращает bIsUsingGPUDirect
```

<a id="sym-900080"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnStreamCreated

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 225 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnStreamCreated()
```

AST · строки 225–229

```
227 Записывает в BufferConfiguration.DataStride значение CachedAPI->rmx_input_get_stride_size(&StreamParameters, BufferConfiguration.DataBlockID)
228 Записывает в BufferConfiguration.HeaderStride значение CachedAPI->rmx_input_get_stride_size(&StreamParameters, BufferConfiguration.HeaderBlockID)
```

<a id="sym-900081"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMaxCompletionChunkSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 231 · function

```
size_t UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMaxCompletionChunkSize() const
```

AST · строки 231–234

```
233 Возвращает 5000
```

<a id="sym-900082"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 236 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::LogStreamDescriptionOnCreation() const
```

AST · строки 236–243

```
238 Вызывает UE_LOGF(LogRivermax, Display, "Input stream started listening to stream %ls:%d on interface %ls%ls" , *Options.StreamAddress , Options.Port , *Options.InterfaceAddress , bIsUsingGPUDirect ? TEXT(" using GPUDirect") : TEXT(""))
```

<a id="sym-900083"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::PrintStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 245 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::PrintStats()
```

AST · строки 245–270

```
247 Вызывает UE_LOGF(LogRivermax, Verbose, "Stream %d (%ls:%u) stats: FrameCount: %llu, EndOfFrame: %llu, Chunks: %llu, Bytes: %llu, PacketLossInFrame: %llu, TotalPacketLoss: %llu, BiggerFrames: %llu, InvalidFrames: %llu, InvalidHeader: %llu, EmptyCompletion: %llu" , StreamId , *Options.StreamAddress , Options.Port , StreamStats.FramesReceived , StreamStats.EndOfFrameReceived , StreamStats.ChunksReceived , StreamStats.BytesReceived , StreamStats.FramePacketLossCount , StreamStats.TotalPacketLossCount , StreamStats.BiggerFramesCount , StreamStats.InvalidFramesCount , StreamStats.InvalidHeadercount , StreamStats.EmptyCompletionCount )
263 Вызывает UE_LOGF(LogRivermax, Verbose, "Stream %d (%ls:%u) first packet interval: - Min: %llu. Max: %llu. Avg: %llu." , StreamId , *Options.StreamAddress , Options.Port , StreamStats.MinFirstPacketIntervalNS , StreamStats.MaxFirstPacketIntervalNS , StreamStats.FirstPacketIntervalAccumulatorNS)
```

<a id="sym-900084"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ParseChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 272 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::ParseChunks(const rmx_input_completion * Completion)
```

AST · строки 272–394

```
274 Объявляет — const size_t PacketCount = rmx_input_get_completion_chunk_size(Completion);
276 Цикл — for (uint64 StrideIndex = 0; StrideIndex < PacketCount; ++StrideIndex)
278   Операция — ++StreamStats.ChunksReceived
280   Объявляет — const uint8* RawHeaderPtr = reinterpret_cast<const uint8_t*>(rmx_input_get_completion_ptr(Completion, BufferConfiguration.HeaderBlockID));
281   Объявляет — const uint8* DataPtr = reinterpret_cast<const uint8_t*>(rmx_input_get_completion_ptr(Completion, BufferConfiguration.DataBlockID));
283   Обновляет RawHeaderPtr операцией += с StrideIndex * BufferConfiguration.HeaderStride
284   Обновляет DataPtr операцией += с StrideIndex * BufferConfiguration.DataStride
286   Объявляет — const rmx_input_packet_info* PacketInfo = CachedAPI->rmx_input_get_packet_info(&ChunkHandle, StrideIndex);
287   Объявляет — const size_t PacketSize = rmx_input_get_packet_size(PacketInfo, BufferConfiguration.DataBlockID);
288   Объявляет — const size_t HeaderSize = rmx_input_get_packet_size(PacketInfo, BufferConfiguration.HeaderBlockID);
289   Если (PacketSize > 0 && HeaderSize > 0)
291     Если (FlowTag)
293       Объявляет — const uint32 PacketTag = rmx_input_get_packet_flow_tag(PacketInfo);
294       Если (PacketTag != FlowTag)
296         Вызывает UE_LOGF(LogRivermax, Error, "Received data from unexpected FlowTag '%d'. Expected '%d'.", PacketTag, FlowTag)
297         Вызывает Listener->OnStreamError()
298         Записывает в bIsShuttingDown значение true
299         Завершает вызов без значения
303     Объявляет — const FVideoRTPHeader& RawRTPHeaderPtr = reinterpret_cast<const FVideoRTPHeader&>(*GetRTPHeaderPointerVideo(RawHeaderPtr));
304     Если (RawRTPHeaderPtr.RTPHeader.Version == 2)
306       Объявляет — FRTPHeader RTPHeader(RawRTPHeaderPtr);
308       Если (bIsFirstPacketReceived == false)
310         Объявляет — const uint32 FrameNumber = Utils::TimestampToFrameNumber(RTPHeader.Timestamp, Options.FrameRate);
311         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxInStartingFrameTraceEvents[FrameNumber % 10])
313         Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::LoadModuleChecked<IRivermaxCoreModule>(TEXT("RivermaxCore"));
314         Объявляет — const uint64 CurrentTime = RivermaxModule.GetRivermaxManager()->GetTime();
316         Записывает в bIsFirstPacketReceived значение true
318         Если (StreamStats.EndOfFrameReceived > 0)
320           Объявляет — const uint64 FrameBoundary = GetAlignmentPointFromFrameNumber(GetFrameNumber(CurrentTime, Options.FrameRate), Options.FrameRate);
321           Объявляет — const uint64 FirstPacketInterval = CurrentTime - FrameBoundary;
322           Записывает в StreamStats.MinFirstPacketIntervalNS значение FMath::Min(StreamStats.MinFirstPacketIntervalNS, FirstPacketInterval)
323           Записывает в StreamStats.MaxFirstPacketIntervalNS значение FMath::Max(StreamStats.MaxFirstPacketIntervalNS, FirstPacketInterval)
325           Объявляет — constexpr double Alpha = 0.8;
326           Записывает в StreamStats.FirstPacketIntervalAccumulatorNS значение Alpha * FirstPacketInterval + ((1.0 - Alpha) * StreamStats.FirstPacketIntervalAccumulatorNS)
328           Если (GClearFirstPacketIntervalStats)
330             Записывает в GClearFirstPacketIntervalStats значение false
331             Записывает в StreamStats.MinFirstPacketIntervalNS значение TNumericLimits<uint64>::Max()
332             Записывает в StreamStats.MaxFirstPacketIntervalNS значение TNumericLimits<uint64>::Min()
333             Записывает в StreamStats.FirstPacketIntervalAccumulatorNS значение 0
336           Если (GEnableLargeFirstPacketIntervalLogging)
338             Объявляет — const uint32 IntervalMicroSec = FirstPacketInterval / 1000;
339             Если (IntervalMicroSec > (uint32)GLargeFirstPacketIntervalThresholdMicroSec)
341               Вызывает UE_LOGF(LogRivermax, Warning, "Large First packet interval: %llu. Min: %llu. Max: %llu. Avg: %llu." , FirstPacketInterval , StreamStats.MinFirstPacketIntervalNS , StreamStats.MaxFirstPacketIntervalNS , StreamStats.FirstPacketIntervalAccumulatorNS)
351       Обновляет StreamStats.BytesReceived операцией += с PacketSize + HeaderSize
353       Вызывает UpdateFrameTracking(RTPHeader)
355       Если (!StreamData.CurrentSamples.Contains(IRivermaxSample::ESampleType::Video) && State != EReceptionState::FrameError)
357         Объявляет — TSharedPtr<IRivermaxVideoSample> Sample = GetVideoSampleForReception(RTPHeader);
358         Вызывает StreamData.CurrentSamples.Add(IRivermaxSample::ESampleType::Video, StaticCastSharedPtr<IRivermaxSample>(Sample))
361       Выбор ветви — switch (State)
363         Ветка EReceptionState::Receiving
365           Вызывает FrameReceptionState(RTPHeader, DataPtr, StreamData.CurrentSamples[IRivermaxSample::ESampleType::Video])
366           Выходит из ближайшего цикла или switch — break;
368         Ветка EReceptionState::WaitingForMarker
370           Вызывает WaitForMarkerState(RTPHeader)
371           Выходит из ближайшего цикла или switch — break;
373         Ветка EReceptionState::FrameError
375           Вызывает FrameErrorState(RTPHeader)
376           Выходит из ближайшего цикла или switch — break;
378         Ветка default
380           Вызывает checkNoEntry()
384     Иначе
386       Операция — ++StreamStats.InvalidHeadercount
389   Иначе
391     Операция — ++StreamStats.EmptyCompletionCount
```

<a id="sym-900085"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetVideoSampleForReception

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 396 · function

```
TSharedPtr<IRivermaxVideoSample> UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetVideoSampleForReception(const FRTPHeader & RTPHeader)
```

AST · строки 396–449

```
398 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
400 Объявляет — FRivermaxInputVideoFrameDescriptor Descriptor;
401 Записывает в Descriptor.Timestamp значение RTPHeader.Timestamp
402 Записывает в Descriptor.FrameNumber значение TimestampToFrameNumber(RTPHeader.Timestamp, Options.FrameRate)
403 Записывает в Descriptor.Width значение StreamResolution.X
404 Записывает в Descriptor.Height значение StreamResolution.Y
405 Записывает в Descriptor.PixelFormat значение Options.PixelFormat
406 Объявляет — const uint32 PixelCount = StreamResolution.X * StreamResolution.Y;
407 Объявляет — const uint32 FrameSize = PixelCount / FormatInfo.PixelGroupCoverage * FormatInfo.PixelGroupSize;
408 Записывает в Descriptor.VideoBufferSize значение FrameSize
410 Объявляет — TSharedPtr<IRivermaxVideoSample> OutSample = Listener->OnVideoFrameRequested(Descriptor);
412 Записывает в StreamData.CurrentFrameVideoBuffer значение nullptr
413 Если (OutSample.IsValid())
415   Если (bIsUsingGPUDirect)
417     Объявляет — FBufferRHIRef RHIBuffer = OutSample->GetGPUBuffer()->GetRHI();
418     Если (RHIBuffer.IsValid())
420       Записывает в StreamData.CurrentFrameVideoBuffer значение GetMappedBuffer(RHIBuffer)
423   Иначе
425     Записывает в StreamData.CurrentFrameVideoBuffer значение OutSample->GetVideoBufferRawPtr(Descriptor.VideoBufferSize)
429 Если (StreamData.CurrentFrameVideoBuffer == nullptr)
431   Вызывает UE_LOGF(LogRivermax, Verbose, "Could not get a new frame for incoming frame with timestamp %u and frame number %u", RTPHeader.Timestamp, Descriptor.FrameNumber)
432   Вызывает Listener->OnVideoFrameReceptionError(OutSample)
433   Записывает в State значение EReceptionState::FrameError
434   Вызывает FrameErrorState(RTPHeader)
436 Иначе
438   Записывает в StreamData.WritingOffset значение 0
439   Записывает в StreamData.ReceivedSize значение 0
440   Записывает в StreamData.ExpectedSize значение Descriptor.VideoBufferSize
441   Записывает в StreamData.DeviceWritePointerOne значение nullptr
442   Записывает в StreamData.SizeToWriteOne значение 0
443   Записывает в StreamData.DeviceWritePointerTwo значение nullptr
444   Записывает в StreamData.SizeToWriteTwo значение 0
445   Записывает в bIsFirstPacketReceived значение false
448 Возвращает OutSample
```

<a id="sym-900086"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 451 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateBuffers()
```

AST · строки 451–470

```
453 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::LoadModuleChecked<IRivermaxCoreModule>(TEXT("RivermaxCore"));
454 Если (RivermaxModule.GetRivermaxManager()->IsGPUDirectInputSupported() && Options.bUseGPUDirect)
456   Записывает в bIsUsingGPUDirect значение AllocateGPUBuffers()
459 Объявляет — constexpr uint32 CacheLineSize = PLATFORM_CACHE_LINE_SIZE;
460 Если (bIsUsingGPUDirect == false)
462   Записывает в BufferConfiguration.DataMemory->addr значение FMemory::Malloc(BufferConfiguration.PayloadSize, CacheLineSize)
465 Записывает в BufferConfiguration.HeaderMemory->addr значение FMemory::Malloc(BufferConfiguration.HeaderSize, CacheLineSize)
467 Объявляет — constexpr rmx_mkey_id InvalidKey = ((rmx_mkey_id)(-1L));
468 Записывает в BufferConfiguration.DataMemory->mkey значение InvalidKey
469 Записывает в BufferConfiguration.HeaderMemory->mkey значение InvalidKey
```

<a id="sym-900087"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateGPUBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 472 · function

```
bool UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateGPUBuffers()
```

AST · строки 472–610

```
474 Ветка препроцессора — #if PLATFORM_WINDOWS
475   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxInputVideoStream::AllocateGPUBuffers)
477   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
478   Если (RHIType != ERHIInterfaceType::D3D12)
480     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. RHI is %d but only Dx12 is supported at the moment.", int(RHIType))
481     Возвращает false
484   Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
485   Записывает в GPUDeviceIndex значение CudaModule.GetCudaDeviceIndex()
486   Объявляет — FRivermaxScopedCudaContext CudaScopedContext(CudaModule.GetCudaContextForDevice(GPUDeviceIndex));
488   Объявляет — CUdevice CudaDevice;
489   Объявляет — CUresult Status = CudaModule.DriverAPI()->cuDeviceGet(&CudaDevice, GPUDeviceIndex);
490   Если (Status != CUDA_SUCCESS)
492     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to get a Cuda device for GPU %d. Status: %d", GPUDeviceIndex, Status)
493     Возвращает false
496   Объявляет — CUmemAllocationProp AllocationProperties = {};
497   Записывает в AllocationProperties.type значение CU_MEM_ALLOCATION_TYPE_PINNED
498   Записывает в AllocationProperties.allocFlags.gpuDirectRDMACapable значение 1
499   Записывает в AllocationProperties.allocFlags.usage значение 0
500   Записывает в AllocationProperties.location.type значение CU_MEM_LOCATION_TYPE_DEVICE
501   Записывает в AllocationProperties.location.id значение CudaDevice
503   Объявляет — size_t Granularity;
504   Записывает в Status значение CudaModule.DriverAPI()->cuMemGetAllocationGranularity(&Granularity, &AllocationProperties, CU_MEM_ALLOC_GRANULARITY_RECOMMENDED)
505   Если (Status != CUDA_SUCCESS)
507     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to get allocation granularity. Status: %d", Status)
508     Возвращает false
511   Объявляет — const size_t CudaAlignedAllocation = (BufferConfiguration.PayloadSize % Granularity) ? BufferConfiguration.PayloadSize + (Granularity - (BufferConfiguration.PayloadSize % Granularity)) : BufferConfiguration.PayloadSize;
513   Объявляет — CUdeviceptr CudaBaseAddress;
514   Объявляет — constexpr CUdeviceptr InitialAddress = 0;
515   Объявляет — constexpr int32 Flags = 0;
516   Записывает в Status значение CudaModule.DriverAPI()->cuMemAddressReserve(&CudaBaseAddress, CudaAlignedAllocation, Granularity, InitialAddress, Flags)
517   Если (Status != CUDA_SUCCESS)
519     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to reserve memory for %llu bytes. Status: %d", (unsigned long long)CudaAlignedAllocation, Status)
520     Возвращает false
523   Объявляет — CUmemGenericAllocationHandle Handle;
524   Записывает в Status значение CudaModule.DriverAPI()->cuMemCreate(&Handle, CudaAlignedAllocation, &AllocationProperties, Flags)
525   Если (Status != CUDA_SUCCESS)
527     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to create memory on device. Status: %d", Status)
528     Вызывает CudaModule.DriverAPI()->cuMemAddressFree(CudaBaseAddress, CudaAlignedAllocation)
529     Возвращает false
531   Вызывает UE_LOGF(LogRivermax, Verbose, "Allocated %llu cuda memory", (unsigned long long)CudaAlignedAllocation)
533   Объявляет — bool bMapped = false;
534   Объявляет — constexpr int32 Offset = 0;
535   Записывает в Status значение CudaModule.DriverAPI()->cuMemMap(CudaBaseAddress, CudaAlignedAllocation, Offset, Handle, Flags)
536   Если (Status != CUDA_SUCCESS)
538     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to map memory. Status: %d", Status)
540   Иначе
542     Записывает в bMapped значение true
545   Записывает в Status значение CudaModule.DriverAPI()->cuMemRelease(Handle)
546   Если (Status != CUDA_SUCCESS)
550     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to release handle (physical GPU memory leaked). Status: %d", Status)
551     Если (bMapped)
553       Вызывает CudaModule.DriverAPI()->cuMemUnmap(CudaBaseAddress, CudaAlignedAllocation)
555     Вызывает CudaModule.DriverAPI()->cuMemAddressFree(CudaBaseAddress, CudaAlignedAllocation)
556     Возвращает false
559   Если (!bMapped)
561     Вызывает CudaModule.DriverAPI()->cuMemAddressFree(CudaBaseAddress, CudaAlignedAllocation)
562     Возвращает false
565   Объявляет — CUmemAccessDesc MemoryAccessDescription = {};
566   Записывает в MemoryAccessDescription.flags значение CU_MEM_ACCESS_FLAGS_PROT_READWRITE
567   Записывает в MemoryAccessDescription.location.type значение CU_MEM_LOCATION_TYPE_DEVICE
568   Записывает в MemoryAccessDescription.location.id значение CudaDevice
569   Объявляет — constexpr int32 Count = 1;
570   Записывает в Status значение CudaModule.DriverAPI()->cuMemSetAccess(CudaBaseAddress, CudaAlignedAllocation, &MemoryAccessDescription, Count)
571   Если (Status != CUDA_SUCCESS)
573     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to configure memory access. Status: %d", Status)
574     Вызывает CudaModule.DriverAPI()->cuMemUnmap(CudaBaseAddress, CudaAlignedAllocation)
575     Вызывает CudaModule.DriverAPI()->cuMemAddressFree(CudaBaseAddress, CudaAlignedAllocation)
576     Возвращает false
579   Объявляет — CUstream CudaStream;
580   Записывает в Status значение CudaModule.DriverAPI()->cuStreamCreate(&CudaStream, CU_STREAM_NON_BLOCKING)
581   Если (Status != CUDA_SUCCESS)
583     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to create its stream. Status: %d", Status)
584     Вызывает CudaModule.DriverAPI()->cuMemUnmap(CudaBaseAddress, CudaAlignedAllocation)
585     Вызывает CudaModule.DriverAPI()->cuMemAddressFree(CudaBaseAddress, CudaAlignedAllocation)
586     Возвращает false
589   Записывает в Status значение CudaModule.DriverAPI()->cuCtxSynchronize()
590   Если (Status != CUDA_SUCCESS)
592     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize input to use GPUDirect. Failed to synchronize context. Status: %d", Status)
593     Вызывает CudaModule.DriverAPI()->cuStreamDestroy(CudaStream)
594     Вызывает CudaModule.DriverAPI()->cuMemUnmap(CudaBaseAddress, CudaAlignedAllocation)
595     Вызывает CudaModule.DriverAPI()->cuMemAddressFree(CudaBaseAddress, CudaAlignedAllocation)
596     Возвращает false
600   Записывает в GPUAllocatedMemorySize значение CudaAlignedAllocation
601   Записывает в GPUAllocatedMemoryBaseAddress значение reinterpret_cast<void*>(CudaBaseAddress)
602   Записывает в GPUStream значение CudaStream
603   Записывает в BufferConfiguration.DataMemory->addr значение GPUAllocatedMemoryBaseAddress
604   Записывает в CallbackPayload значение MakeShared<FCallbackPayload>()
606   Возвращает true
607   Ветка препроцессора — #else
608     Возвращает false
```

<a id="sym-900088"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::DeallocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 612 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::DeallocateBuffers()
```

AST · строки 612–670

```
614 Ветка препроцессора — #if PLATFORM_WINDOWS
615   Если (GPUAllocatedMemorySize > 0)
617     Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
618     Объявляет — FRivermaxScopedCudaContext CudaScopedContext(CudaModule.GetCudaContextForDevice(GPUDeviceIndex));
620     Объявляет — const CUdeviceptr BaseAddress = reinterpret_cast<CUdeviceptr>(GPUAllocatedMemoryBaseAddress);
621     Объявляет — CUresult Status = CudaModule.DriverAPI()->cuMemUnmap(BaseAddress, GPUAllocatedMemorySize);
622     Если (Status != CUDA_SUCCESS)
624       Вызывает UE_LOGF(LogRivermax, Warning, "Failed to unmap cuda memory used for input stream. Status: %d", Status)
627     Записывает в Status значение CudaModule.DriverAPI()->cuMemAddressFree(BaseAddress, GPUAllocatedMemorySize)
628     Если (Status != CUDA_SUCCESS)
630       Вызывает UE_LOGF(LogRivermax, Warning, "Failed to free cuda memory used for input stream. Status: %d", Status)
632     Вызывает UE_LOGF(LogRivermax, Verbose, "Deallocated %llu cuda memory at address %p", (unsigned long long)GPUAllocatedMemorySize, GPUAllocatedMemoryBaseAddress)
634     Записывает в GPUAllocatedMemorySize значение 0
635     Записывает в GPUAllocatedMemoryBaseAddress значение 0
637     Перебор — for (const TPair<FRHIBuffer*, FCudaExternalBufferMapping>& Entry : BufferGPUMemoryMap)
639       Если (Entry.Value.ExternalMemory)
641         Записывает в Status значение CudaModule.DriverAPI()->cuDestroyExternalMemory(reinterpret_cast<CUexternalMemory>(Entry.Value.ExternalMemory))
642         Если (Status != CUDA_SUCCESS)
644           Вызывает UE_LOGF(LogRivermax, Error, "CUDA: Error cleaning up external memory mapping. Error: %d", Status)
648     Вызывает BufferGPUMemoryMap.Empty()
650     Записывает в Status значение CudaModule.DriverAPI()->cuStreamDestroy(reinterpret_cast<CUstream>(GPUStream))
651     Если (Status != CUDA_SUCCESS)
653       Вызывает UE_LOGF(LogRivermax, Warning, "Failed to destroy cuda stream. Status: %d", Status)
655     Записывает в GPUStream значение nullptr
659 Если (BufferConfiguration.HeaderMemory && BufferConfiguration.HeaderMemory->addr)
661   Вызывает FMemory::Free(BufferConfiguration.HeaderMemory->addr)
662   Записывает в BufferConfiguration.HeaderMemory->addr значение nullptr
665 Если (bIsUsingGPUDirect == false && BufferConfiguration.DataMemory && BufferConfiguration.DataMemory->addr)
667   Вызывает FMemory::Free(BufferConfiguration.DataMemory->addr)
668   Записывает в BufferConfiguration.DataMemory->addr значение nullptr
```

<a id="sym-900089"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMappedBuffer

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 672 · function

```
void * UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMappedBuffer(const FBufferRHIRef & InBuffer)
```

AST · строки 672–760

```
674 Ветка препроцессора — #if PLATFORM_WINDOWS
675   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
676   Вызывает check(RHIType == ERHIInterfaceType::D3D12)
678   Если (BufferGPUMemoryMap.Find((InBuffer)) == nullptr)
680     Объявляет — int64 BufferMemorySize = 0;
681     Объявляет — CUexternalMemory MappedExternalMemory = nullptr;
682     Объявляет — HANDLE D3D12BufferHandle = 0;
683     Объявляет — CUDA_EXTERNAL_MEMORY_HANDLE_DESC CudaExtMemHandleDesc = {};
686     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxInput_D3D12CreateSharedHandle)
688     Объявляет — ID3D12Resource* NativeD3D12Resource = GetID3D12DynamicRHI()->RHIGetResource(InBuffer);
689     Записывает в BufferMemorySize значение GetID3D12DynamicRHI()->RHIGetResourceMemorySize(InBuffer)
691     Объявляет — TRefCountPtr<ID3D12Device> OwnerDevice;
692     Объявляет — HRESULT QueryResult;
693     Если ((QueryResult = NativeD3D12Resource->GetDevice(IID_PPV_ARGS(OwnerDevice.GetInitReference()))) != S_OK)
695       Вызывает UE_LOGF(LogRivermax, Error, "Failed to get D3D12 device for captured buffer ressource: %d)", QueryResult)
696       Возвращает nullptr
699     Если ((QueryResult = OwnerDevice->CreateSharedHandle(NativeD3D12Resource, NULL, GENERIC_ALL, NULL, &D3D12BufferHandle)) != S_OK)
701       Вызывает UE_LOGF(LogRivermax, Error, "Failed to create shared handle for captured buffer ressource: %d", QueryResult)
702       Возвращает nullptr
705     Записывает в CudaExtMemHandleDesc.type значение CU_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE
706     Записывает в CudaExtMemHandleDesc.handle.win32.name значение nullptr
707     Записывает в CudaExtMemHandleDesc.handle.win32.handle значение D3D12BufferHandle
708     Записывает в CudaExtMemHandleDesc.size значение BufferMemorySize
709     Обновляет CudaExtMemHandleDesc.flags операцией |= с CUDA_EXTERNAL_MEMORY_DEDICATED
712     Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
714     Объявляет — FRivermaxScopedCudaContext CudaScopedContext(CudaModule.GetCudaContextForDevice(GPUDeviceIndex));
717     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax_CudaImportMemory)
719     Объявляет — const CUresult Result = FCUDAModule::CUDA().cuImportExternalMemory(&MappedExternalMemory, &CudaExtMemHandleDesc);
721     Если (D3D12BufferHandle)
723       Вызывает CloseHandle(D3D12BufferHandle)
724       Записывает в D3D12BufferHandle значение nullptr
727     Если (Result != CUDA_SUCCESS)
729       Вызывает UE_LOGF(LogRivermax, Error, "Failed to import shared buffer. Error: %d", Result)
730       Возвращает nullptr
735     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax_MapCudaMemory)
737     Объявляет — CUDA_EXTERNAL_MEMORY_BUFFER_DESC BufferDescription = {};
738     Записывает в BufferDescription.offset значение 0
739     Записывает в BufferDescription.size значение BufferMemorySize
740     Объявляет — CUdeviceptr NewMemory = 0;
741     Объявляет — const CUresult Result = FCUDAModule::CUDA().cuExternalMemoryGetMappedBuffer(&NewMemory, MappedExternalMemory, &BufferDescription);
742     Если (Result != CUDA_SUCCESS || NewMemory == 0)
744       Вызывает UE_LOGF(LogRivermax, Error, "Failed to get shared buffer mapped memory. Error: %d", Result)
745       Вызывает FCUDAModule::CUDA().cuDestroyExternalMemory(MappedExternalMemory)
746       Возвращает nullptr
748     Объявляет — FCudaExternalBufferMapping MappingInfo;
749     Записывает в MappingInfo.ExternalMemory значение MappedExternalMemory
750     Записывает в MappingInfo.MappedPtr значение reinterpret_cast<void*>(NewMemory)
752     Вызывает BufferGPUMemoryMap.Add(InBuffer, MappingInfo)
756   Возвращает BufferGPUMemoryMap[InBuffer].MappedPtr
757   Ветка препроцессора — #else
758     Возвращает nullptr
```

<a id="sym-900090"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessSRD

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 762 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessSRD(const FRTPHeader & RTPHeader,const uint8 * DataPtr)
```

AST · строки 762–816

```
764 Если (RTPHeader.SRD1.Length <= 0)
766   Завершает вызов без значения
769 Объявляет — uint32 DataOffset = 0;
770 Объявляет — uint32 PayloadSize = RTPHeader.SRD1.Length;
771 Если (RTPHeader.SRD1.bHasContinuation)
773   Обновляет PayloadSize операцией += с RTPHeader.SRD2.Length
776 Если (bIsUsingGPUDirect)
778   Если (StreamData.DeviceWritePointerOne == nullptr)
780     Записывает в StreamData.DeviceWritePointerOne значение DataPtr
781     Записывает в StreamData.SizeToWriteOne значение PayloadSize
783   Иначе
785     Если (StreamData.DeviceWritePointerTwo == nullptr && DataPtr < StreamData.DeviceWritePointerOne)
787       Записывает в StreamData.DeviceWritePointerTwo значение DataPtr
788       Записывает в StreamData.SizeToWriteTwo значение 0
791     Если (StreamData.DeviceWritePointerTwo == nullptr)
793       Обновляет StreamData.SizeToWriteOne операцией += с PayloadSize
795     Иначе
797       Обновляет StreamData.SizeToWriteTwo операцией += с PayloadSize
801 Иначе
803   Объявляет — uint8* WriteBuffer = reinterpret_cast<uint8*>(StreamData.CurrentFrameVideoBuffer);
804   Вызывает FMemory::Memcpy(&WriteBuffer[StreamData.WritingOffset], &DataPtr[DataOffset], RTPHeader.SRD1.Length)
805   Обновляет StreamData.WritingOffset операцией += с RTPHeader.SRD1.Length
807   Если (RTPHeader.SRD1.bHasContinuation)
809     Обновляет DataOffset операцией += с RTPHeader.SRD1.Length
810     Вызывает FMemory::Memcpy(&WriteBuffer[StreamData.WritingOffset], &DataPtr[DataOffset], RTPHeader.SRD2.Length)
811     Обновляет StreamData.WritingOffset операцией += с RTPHeader.SRD2.Length
815 Обновляет StreamData.ReceivedSize операцией += с PayloadSize
```

<a id="sym-900091"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessLastSRD

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 818 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessLastSRD(const FRTPHeader & RTPHeader,const uint8 * DataPtr,TSharedPtr<IRivermaxSample> InSample)
```

AST с фрагментами · строки 818–974

```
820 Если (StreamData.ReceivedSize == StreamData.ExpectedSize)
822   Операция — ++StreamStats.FramesReceived
823   Объявляет — uint32 FrameNumber = Utils::TimestampToFrameNumber(RTPHeader.Timestamp, Options.FrameRate);
824   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxInReceivedFrameTraceEvents[FrameNumber % 10])
826   Если (bIsUsingGPUDirect)
828     Ветка препроцессора — #if PLATFORM_WINDOWS
829       Если (FrameDescriptionTracking.CommonPayloadSize <= 0)
831         Вызывает UE_LOGF(LogRivermax, Warning, "Unsupported variable SRD length detected while GPUDirect is used. Disable GPUDirect and reopen the stream.")
832         Вызывает Listener->OnStreamError()
833         Вызывает bIsShuttingDown.store(true, std::memory_order_release)
835         Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
836         Записывает в State значение EReceptionState::FrameError
837         Вызывает FrameErrorState(RTPHeader)
838         Завершает вызов без значения
841       Объявляет — FCUDAModule& CudaModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
842       Объявляет — FRivermaxScopedCudaContext CudaScopedContext(CudaModule.GetCudaContextForDevice(GPUDeviceIndex));
844       Объявляет — const CUdeviceptr DestinationGPUMemory = reinterpret_cast<CUdeviceptr>(StreamData.CurrentFrameVideoBuffer);
845       Объявляет — const CUdeviceptr SourceGPUMemoryOne = reinterpret_cast<CUdeviceptr>(StreamData.DeviceWritePointerOne);
847       Объявляет — const uint32 NumSRDPartOne = StreamData.SizeToWriteOne / FrameDescriptionTracking.CommonPayloadSize;
848       Объявляет — const uint32 NumSRDPartTwo = StreamData.SizeToWriteTwo / FrameDescriptionTracking.CommonPayloadSize;
850       Объявляет — CUDA_MEMCPY2D StrideDescription;
851       Вызывает FMemory::Memset(StrideDescription, 0)
852       Записывает в StrideDescription.srcDevice значение SourceGPUMemoryOne
853       Записывает в StrideDescription.dstDevice значение DestinationGPUMemory
854       Записывает в StrideDescription.dstMemoryType значение CUmemorytype::CU_MEMORYTYPE_DEVICE
855       Записывает в StrideDescription.srcMemoryType значение CUmemorytype::CU_MEMORYTYPE_DEVICE
856       Записывает в StrideDescription.srcPitch значение ExpectedPayloadSize
857       Записывает в StrideDescription.dstPitch значение FrameDescriptionTracking.CommonPayloadSize
858       Записывает в StrideDescription.WidthInBytes значение FrameDescriptionTracking.CommonPayloadSize
859       Записывает в StrideDescription.Height значение NumSRDPartOne
860       Объявляет — CUresult Result = CudaModule.DriverAPI()->cuMemcpy2DAsync(&StrideDescription, reinterpret_cast<CUstream>(GPUStream));
862       Объявляет — CUdeviceptr SourcePtr = SourceGPUMemoryOne + (ExpectedPayloadSize * NumSRDPartOne);
864       Если (StreamData.DeviceWritePointerTwo != nullptr && StreamData.SizeToWriteTwo > 0)
866         Записывает в StrideDescription.srcDevice значение reinterpret_cast<CUdeviceptr>(StreamData.DeviceWritePointerTwo)
867         Записывает в StrideDescription.dstDevice значение reinterpret_cast<CUdeviceptr>(StreamData.CurrentFrameVideoBuffer) + StreamData.SizeToWriteOne
868         Записывает в StrideDescription.Height значение NumSRDPartTwo
869         Записывает в Result значение CudaModule.DriverAPI()->cuMemcpy2DAsync(&StrideDescription, reinterpret_cast<CUstream>(GPUStream))
871         Записывает в SourcePtr значение StrideDescription.srcDevice + (ExpectedPayloadSize * NumSRDPartTwo)
874       Объявляет — const uint32 TotalMemoryCopied = (FrameDescriptionTracking.CommonPayloadSize * (NumSRDPartOne + NumSRDPartTwo));
875       Если (TotalMemoryCopied < StreamData.ExpectedSize)
877         Объявляет — const uint32 LastPacketBytes = RTPHeader.SRD1.bHasContinuation ? (RTPHeader.SRD1.Length + RTPHeader.SRD2.Length) : RTPHeader.SRD1.Length;
879         Объявляет — const uint32 SizeLeftToCopy = StreamData.ExpectedSize - TotalMemoryCopied;
880         Если (SizeLeftToCopy > 0)
882           Если (ensure(SizeLeftToCopy == LastPacketBytes))
884             Объявляет — CUdeviceptr DestinationPtr = DestinationGPUMemory + TotalMemoryCopied;
885             Записывает в Result значение CudaModule.DriverAPI()->cuMemcpyDtoDAsync(DestinationPtr, SourcePtr, SizeLeftToCopy, reinterpret_cast<CUstream>(GPUStream))
887           Иначе
889             Вызывает UE_LOGF(LogRivermax, Warning, "Unexpected tail copy size: left=%u lastPacket=%u", SizeLeftToCopy, LastPacketBytes)
890             Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
891             Записывает в State значение EReceptionState::FrameError
892             Вызывает FrameErrorState(RTPHeader)
893             Завершает вызов без значения
898       Если (Result != CUDA_SUCCESS)
900         Вызывает UE_LOGF(LogRivermax, Warning, "Failed to copy received buffer to shared memory. Error: %d", Result)
901         Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
902         Записывает в State значение EReceptionState::FrameError
903         Вызывает FrameErrorState(RTPHeader)
904         Завершает вызов без значения
907       Объявляет — auto CudaCallback = [](void* UserData) { TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxInputVideoStream::MemcopyCallback); if (UserData) { TUniquePtr<TWeakPtr<FCallbackPayload>> WeakPtrHolder(static_cast<TWeakPtr<FCallbackPayload>*>(UserData)); if (TSharedPtr<FCallbackPayload> Payload = WeakPtrHolder->Pin()) { Payload->bIsWaitingForPendingCopy.store(false, std::memory_order_release); } } };
920       Вызывает CallbackPayload->bIsWaitingForPendingCopy.store(true, std::memory_order_release)
921       Объявляет — TWeakPtr<FCallbackPayload>* WeakPayloadPtr = new TWeakPtr<FCallbackPayload>(CallbackPayload);
922       Записывает в Result значение CudaModule.DriverAPI()->cuLaunchHostFunc(reinterpret_cast<CUstream>(GPUStream), CudaCallback, WeakPayloadPtr)
923       Если (Result != CUDA_SUCCESS)
925         Операция — delete WeakPayloadPtr
927         Вызывает UE_LOGF(LogRivermax, Error, "Failed to process the last packet. cuLaunchHostFunc failed. Error: %d", Result)
928         Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
929         Записывает в State значение EReceptionState::FrameError
930         Вызывает FrameErrorState(RTPHeader)
932         Вызывает CallbackPayload->bIsWaitingForPendingCopy.store(false, std::memory_order_release)
933         Завершает вызов без значения
937       Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxInputVideoStream::WaitingPendingOperation) const
938       Объявляет — double CallbackTimestamp = FPlatformTime::Seconds();
939       Цикл с условием — while (CallbackPayload->bIsWaitingForPendingCopy.load(std::memory_order_acquire) && bIsShuttingDown.load(std::memory_order_acquire) == false)
941         Вызывает FPlatformProcess::SleepNoStats(UE::RivermaxCore::Private::Utils::SleepTimeSeconds)
942         Если (FPlatformTime::Seconds() - CallbackTimestamp > CVarWaitForCompletionTimeout.GetValueOnAnyThread())
944           Вызывает UE_LOGF(LogRivermax, Error, "Waiting for gpu copy of sample timed out.")
945           Вызывает Listener->OnStreamError()
946           Вызывает CallbackPayload->bIsWaitingForPendingCopy.store(false, std::memory_order_release)
947           Выходит из ближайшего цикла или switch — break;
954   Вызывает FrameDescriptionTracking.ResetSingleFrameTracking()
956   Если (bIsShuttingDown.load(std::memory_order_acquire) == false)
958     Вызывает Listener->OnVideoFrameReceived(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
959     Записывает в StreamData.CurrentFrameVideoBuffer значение nullptr
960     Вызывает StreamData.CurrentSamples.Empty()
961     Записывает в State значение EReceptionState::Receiving
964 Иначе
966   Вызывает UE_LOGF(LogRivermax, Warning, "End of frame received but not enough data was received (missing %d). Expected %d but received (%d)", StreamData.ExpectedSize - StreamData.ReceivedSize, StreamData.ExpectedSize, StreamData.ReceivedSize)
968   Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
969   Записывает в State значение EReceptionState::FrameError
970   Вызывает FrameErrorState(RTPHeader)
972   Операция — ++StreamStats.InvalidFramesCount
```

<a id="sym-900092"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessLastSRD::__anon9d76e4860102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 908 · function

```
UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessLastSRD::__anon9d76e4860102(void* UserData)
```

Лямбда AST · строки 908–918

```
907 Захват лямбды — []
909 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxInputVideoStream::MemcopyCallback)
910 Если (UserData)
912   Объявляет — TUniquePtr<TWeakPtr<FCallbackPayload>> WeakPtrHolder(static_cast<TWeakPtr<FCallbackPayload>*>(UserData));
913   Если (TSharedPtr<FCallbackPayload> Payload = WeakPtrHolder->Pin())
915     Вызывает Payload->bIsWaitingForPendingCopy.store(false, std::memory_order_release)
```

<a id="sym-900093"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameReceptionState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 976 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameReceptionState(const FRTPHeader & RTPHeader,const uint8 * DataPtr,TSharedPtr<IRivermaxSample> InSample)
```

AST · строки 976–1020

```
978 Объявляет — const uint64 LastSequenceNumberIncremented = StreamData.LastSequenceNumber + 1;
980 Объявляет — const uint64 LostPackets = ((uint64)RTPHeader.SequenceNumber + 0x100000000 - LastSequenceNumberIncremented) & 0xFFFFFFFF;
981 Если (LostPackets > 0)
983   Вызывает UE_LOGF(LogRivermax, Warning, "Lost %llu packets during reception of chunk", LostPackets)
985   Записывает в StreamData.WritingOffset значение 0
986   Записывает в StreamData.ReceivedSize значение 0
987   Операция — ++StreamStats.TotalPacketLossCount
988   Операция — ++StreamStats.FramePacketLossCount
990   Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
991   Записывает в State значение EReceptionState::FrameError
992   Вызывает FrameErrorState(RTPHeader)
993   Завершает вызов без значения
996 Записывает в StreamData.LastSequenceNumber значение RTPHeader.SequenceNumber
998 Вызывает ProcessSRD(RTPHeader, DataPtr)
1000 Если (StreamData.ReceivedSize > StreamData.ExpectedSize)
1002   Вызывает UE_LOGF(LogRivermax, Warning, "Received too much data (%d). Expected %d but received (%d)", StreamData.ReceivedSize - StreamData.ExpectedSize, StreamData.ExpectedSize, StreamData.ReceivedSize)
1003   Записывает в StreamData.WritingOffset значение 0
1004   Записывает в StreamData.ReceivedSize значение 0
1005   Операция — ++StreamStats.BiggerFramesCount
1007   Вызывает Listener->OnVideoFrameReceptionError(StaticCastSharedPtr<IRivermaxVideoSample>(InSample))
1008   Записывает в State значение EReceptionState::FrameError
1009   Вызывает FrameErrorState(RTPHeader)
1010   Завершает вызов без значения
1013 Если (RTPHeader.bIsMarkerBit)
1015   Вызывает ProcessLastSRD(RTPHeader, DataPtr, InSample)
1017   Записывает в StreamStats.FramePacketLossCount значение 0
1018   Операция — ++StreamStats.EndOfFrameReceived
```

<a id="sym-900094"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::WaitForMarkerState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 1022 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::WaitForMarkerState(const FRTPHeader & RTPHeader)
```

AST · строки 1022–1039

```
1024 Если (RTPHeader.bIsMarkerBit)
1026   Записывает в StreamData.LastSequenceNumber значение RTPHeader.SequenceNumber
1027   Записывает в StreamData.WritingOffset значение 0
1028   Записывает в StreamData.ReceivedSize значение 0
1029   Записывает в StreamData.DeviceWritePointerOne значение nullptr
1030   Записывает в StreamData.SizeToWriteOne значение 0
1031   Записывает в StreamData.DeviceWritePointerTwo значение nullptr
1032   Записывает в StreamData.SizeToWriteTwo значение 0
1033   Записывает в bIsFirstPacketReceived значение false
1035   Записывает в StreamData.CurrentFrameVideoBuffer значение nullptr
1036   Вызывает StreamData.CurrentSamples.Empty()
1037   Записывает в State значение EReceptionState::Receiving
```

<a id="sym-900095"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameErrorState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 1041 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameErrorState(const FRTPHeader & RTPHeader)
```

Передаёт управление WaitForMarkerState с аргументами RTPHeader. Сам вызов записан как отдельная инструкция.

AST · строки 1041–1044

```
1043 Вызывает WaitForMarkerState(RTPHeader)
```

<a id="sym-900096"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::UpdateFrameTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 1046 · function

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::UpdateFrameTracking(const FRTPHeader & NewRTPHeader)
```

AST · строки 1046–1066

```
1048 Вызывает FrameDescriptionTracking.EvaluateNewRTP(NewRTPHeader)
1050 Если (!Options.bEnforceVideoFormat)
1052   Если (FrameDescriptionTracking.DetectedResolution.X > 0 && FrameDescriptionTracking.DetectedResolution.Y > 0)
1054     Если (FrameDescriptionTracking.DetectedResolution != StreamResolution)
1056       Записывает в StreamResolution значение FrameDescriptionTracking.DetectedResolution
1058       Объявляет — FRivermaxInputVideoFormatChangedInfo FormatChangeInfo;
1059       Записывает в FormatChangeInfo.Width значение StreamResolution.X
1060       Записывает в FormatChangeInfo.Height значение StreamResolution.Y
1061       Записывает в FormatChangeInfo.PixelFormat значение FrameDescriptionTracking.ExpectedSamplingType
1062       Вызывает Listener->OnVideoFormatChanged(FormatChangeInfo)
```

<a id="sym-900097"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::InitializeStreamParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.cpp, строка 1068 · function

```
bool UE::RivermaxCore::Private::FRivermaxInputVideoStream::InitializeStreamParameters(FString & OutErrorMessage)
```

AST · строки 1068–1111

```
1070 Объявляет — size_t BufferElement = 1 << 18;
1071 Вызывает CachedAPI->rmx_input_set_mem_capacity_in_packets(&StreamParameters, BufferElement)
1073 Объявляет — constexpr size_t SubBlockCount = 2;
1074 Вызывает CachedAPI->rmx_input_set_mem_sub_block_count(&StreamParameters, SubBlockCount)
1075 Вызывает CachedAPI->rmx_input_set_entry_size_range(&StreamParameters, BufferConfiguration.HeaderBlockID, BufferConfiguration.HeaderExpectedSize, BufferConfiguration.HeaderExpectedSize)
1076 Вызывает CachedAPI->rmx_input_set_entry_size_range(&StreamParameters, BufferConfiguration.DataBlockID, ExpectedPayloadSize, ExpectedPayloadSize)
1078 Объявляет — constexpr rmx_input_option InputOptions = RMX_INPUT_STREAM_CREATE_INFO_PER_PACKET;
1079 Объявляет — constexpr rmx_input_timestamp_format TimestampFormat = RMX_INPUT_TIMESTAMP_RAW_NANO;
1080 Вызывает CachedAPI->rmx_input_enable_stream_option(&StreamParameters, InputOptions)
1081 Вызывает CachedAPI->rmx_input_set_timestamp_format(&StreamParameters, TimestampFormat)
1083 Если (bIsDynamicHeaderEnabled)
1085   Вызывает CachedAPI->rmx_input_enable_stream_option(&StreamParameters, RMX_INPUT_STREAM_RTP_SMPTE_2110_20_DYNAMIC_HDS)
1088 Объявляет — const rmx_status Status = CachedAPI->rmx_input_determine_mem_layout(&StreamParameters);
1089 Если (Status != RMX_OK)
1091   Записывает в OutErrorMessage значение FString::Printf(TEXT("Could not determine memory layout for input stream using IP %s. Status: %d."), *Options.InterfaceAddress, Status)
1092   Возвращает false
1095 Записывает в BufferElement значение CachedAPI->rmx_input_get_mem_capacity_in_packets(&StreamParameters)
1096 Записывает в BufferConfiguration.DataMemory значение CachedAPI->rmx_input_get_mem_block_buffer(&StreamParameters, BufferConfiguration.DataBlockID)
1097 Записывает в BufferConfiguration.HeaderMemory значение CachedAPI->rmx_input_get_mem_block_buffer(&StreamParameters, BufferConfiguration.HeaderBlockID)
1099 Если (BufferConfiguration.HeaderMemory->length <= 0)
1101   Записывает в OutErrorMessage значение FString::Printf(TEXT("Header data split not supported for device with IP %s. Can't initialize stream."), *Options.InterfaceAddress)
1102   Возвращает false
1105 Записывает в BufferConfiguration.PayloadSize значение BufferConfiguration.DataMemory->length
1106 Записывает в BufferConfiguration.HeaderSize значение BufferConfiguration.HeaderMemory->length
1108 Вызывает AllocateBuffers()
1110 Возвращает true
```

<a id="sym-900098"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::ResetSingleFrameTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 87 · prototype

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::ResetSingleFrameTracking()
```

[Разбор связанной реализации](symbols-0901.md#sym-900068)

Комментарий исходника

```
Resets data related to current frame being tracked
```

<a id="sym-900099"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::EvaluateNewRTP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 90 · prototype

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::EvaluateNewRTP(const FRTPHeader & NewHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900069)

Комментарий исходника

```
Look at new RTP and extract info to estimate frame description
```

<a id="sym-900100"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::HasDetectedValidResolution

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 93 · prototype

```
bool UE::RivermaxCore::Private::FFrameDescriptionTrackingData::HasDetectedValidResolution() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900072)

Комментарий исходника

```
Whether a valid resolution was detected during the last frame
```

<a id="sym-900101"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdateResolutionDetection

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 98 · prototype

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdateResolutionDetection(const FRTPHeader & NewHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900070)

Комментарий исходника

```
Updates current resolution detection using new RTP header.
```

<a id="sym-900102"></a>

## UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdatePayloadSizeTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 101 · prototype

```
void UE::RivermaxCore::Private::FFrameDescriptionTrackingData::UpdatePayloadSizeTracking(const FRTPHeader & NewHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900071)

Комментарий исходника

```
Updates payload sizes encountered throughout a frame
```

<a id="sym-900103"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::FRivermaxInputVideoStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 123 · prototype

```
UE::RivermaxCore::Private::FRivermaxInputVideoStream::FRivermaxInputVideoStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900073)

<a id="sym-900104"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::~FRivermaxInputVideoStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 124 · prototype

```
UE::RivermaxCore::Private::FRivermaxInputVideoStream::~FRivermaxInputVideoStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900074)

<a id="sym-900105"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreInitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 128 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreInitialize(IRivermaxCoreModule & RivermaxModule)
```

[Разбор связанной реализации](symbols-0901.md#sym-900075)

Комментарий исходника

```
~ Begin FRivermaxInStream interface
```

<a id="sym-900106"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreThreadStop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 129 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPreThreadStop()
```

[Разбор связанной реализации](symbols-0901.md#sym-900076)

<a id="sym-900107"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPostThreadStop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 130 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnPostThreadStop()
```

[Разбор связанной реализации](symbols-0901.md#sym-900077)

<a id="sym-900108"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetThreadName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 131 · prototype

```
FString UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetThreadName() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900078)

<a id="sym-900109"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 132 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetGPUDirectSupported() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900079)

<a id="sym-900110"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::InitializeStreamParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 133 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInputVideoStream::InitializeStreamParameters(FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0901.md#sym-900097)

<a id="sym-900111"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnStreamCreated

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 134 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::OnStreamCreated()
```

[Разбор связанной реализации](symbols-0901.md#sym-900080)

<a id="sym-900112"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMaxCompletionChunkSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 135 · prototype

```
size_t UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMaxCompletionChunkSize() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900081)

<a id="sym-900113"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::DeallocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 136 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::DeallocateBuffers()
```

[Разбор связанной реализации](symbols-0901.md#sym-900088)

<a id="sym-900114"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ParseChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 137 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::ParseChunks(const rmx_input_completion * Completion)
```

[Разбор связанной реализации](symbols-0901.md#sym-900084)

<a id="sym-900115"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::PrintStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 138 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::PrintStats()
```

[Разбор связанной реализации](symbols-0901.md#sym-900083)

<a id="sym-900116"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 139 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::LogStreamDescriptionOnCreation() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900082)

<a id="sym-900117"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameReceptionState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 145 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameReceptionState(const FRTPHeader & RTPHeader,const uint8 * DataPtr,TSharedPtr<IRivermaxSample> InSample)
```

[Разбор связанной реализации](symbols-0901.md#sym-900093)

Комментарий исходника

```
Process reception state. i.e Extract RTP, tracks data received, etc...
```

<a id="sym-900118"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::WaitForMarkerState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 148 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::WaitForMarkerState(const FRTPHeader & RTPHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900094)

Комментарий исходника

```
State where we just wait to receive an end of frame in RTP. Used to align for the first frame and when an error occurs during reception
```

<a id="sym-900119"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameErrorState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 154 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::FrameErrorState(const FRTPHeader & RTPHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900095)

Комментарий исходника

```
State we go in when an error was detected during the reception of a frame.
Once the end of frame is received, will go back to frame reception state.
```

<a id="sym-900120"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessSRD

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 157 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessSRD(const FRTPHeader & RTPHeader,const uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0901.md#sym-900090)

Комментарий исходника

```
Process a SRD / packet by copying data associated to it into output buffer or tracking memory received for gpudirect
```

<a id="sym-900121"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessLastSRD

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 160 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::ProcessLastSRD(const FRTPHeader & RTPHeader,const uint8 * DataPtr,TSharedPtr<IRivermaxSample> InSample)
```

[Разбор связанной реализации](symbols-0901.md#sym-900091)

Комментарий исходника

```
Handles wrapping up of a frame when marker bit is detected (last SRD). Will notify listener of a new frame received
```

<a id="sym-900122"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetVideoSampleForReception

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 163 · prototype

```
TSharedPtr<IRivermaxVideoSample> UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetVideoSampleForReception(const FRTPHeader & RTPHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900085)

Комментарий исходника

```
Requests a new frame from our listener. If it fails, it will fall in error state waiting for the next one
```

<a id="sym-900123"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 166 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateBuffers()
```

[Разбор связанной реализации](symbols-0901.md#sym-900086)

Комментарий исходника

```
Allocates system or GPU memory buffer used for reception
```

<a id="sym-900124"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateGPUBuffers

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 169 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxInputVideoStream::AllocateGPUBuffers()
```

[Разбор связанной реализации](symbols-0901.md#sym-900087)

Комментарий исходника

```
Allocates gpu memory buffer used for reception and used by rivermax
```

<a id="sym-900125"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMappedBuffer

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 172 · prototype

```
void * UE::RivermaxCore::Private::FRivermaxInputVideoStream::GetMappedBuffer(const FBufferRHIRef & InBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900089)

Комментарий исходника

```
Gets the mapped gpu buffer for the incoming RHI buffer. Caching will occur if a new buffer is given
```

<a id="sym-900126"></a>

## UE::RivermaxCore::Private::FRivermaxInputVideoStream::UpdateFrameTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxInputVideoStream.h, строка 175 · prototype

```
void UE::RivermaxCore::Private::FRivermaxInputVideoStream::UpdateFrameTracking(const FRTPHeader & NewRTPHeader)
```

[Разбор связанной реализации](symbols-0901.md#sym-900096)

Комментарий исходника

```
Updates frame information tracking using RTP header
```

<a id="sym-900127"></a>

## UE::RivermaxCore::Private::EncodeDataCount

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 32 · function

```
uint16 UE::RivermaxCore::Private::EncodeDataCount(uint8 UDWCount)
```

AST · строки 32–48

```
34 Объявляет — uint8 Parity = 0;
35 Объявляет — uint8 Temp = UDWCount;
37 Цикл — for (int32 i = 0; i < 8; ++i)
39   Обновляет Parity операцией ^= с (Temp & 1)
40   Обновляет Temp операцией >>= с 1
43 Объявляет — uint8 B8 = Parity;
44 Объявляет — uint8 B9 = ~B8 & 0x01;
46 Объявляет — uint16 DataCount = (B9 << 9) | (B8 << 8) | UDWCount;
47 Возвращает DataCount
```

<a id="sym-900128"></a>

## UE::RivermaxCore::Private::FillChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 85 · function

```
void UE::RivermaxCore::Private::FillChunk(const TSharedPtr<FRivermaxAncOutputOptions> InStreamOptions,const FRivermaxOutputStreamMemory & InStreamMemory,uint8 * InFirstPacketStartPointer,uint16 * InPayloadSizes,const TArray<uint16> & UDWs,const UE::RivermaxCore::Private::FRivermaxOutputStreamData & StreamData,TSharedPtr<UE::RivermaxCore::Private::FRivermaxOutputFrame> CurrentFrame)
```

AST с фрагментами · строки 85–194

```
95 Объявляет — constexpr uint8 PayloadType = 97;
98 Объявляет — constexpr uint8 ProgressiveField = 0b00;
99 Объявляет — constexpr uint8 InterlaceField = 0b10;
100 Объявляет — constexpr uint8 InterlaceSecondField = 0b11;
101 Объявляет — constexpr int32 Zero = 0;
102 Объявляет — static bool bOnce = false;
104 Цикл — for (size_t PayloadIndex = 0; PayloadIndex < InStreamMemory.PacketsPerChunk; ++PayloadIndex)
106   Объявляет — int64 PacketByte = PayloadIndex * InStreamMemory.PayloadSize;
107   Объявляет — FBigEndianHeaderPacker HeaderPacker(InFirstPacketStartPointer + PacketByte, InStreamMemory.PayloadSize, true /*bClearExisting*/);
108   Объявляет — constexpr uint8 Version = 2;
109   Вызывает HeaderPacker.AddField(Version, 2 RIVERMAX_DEBUG_FIELD_NAME("V"))
111   Вызывает HeaderPacker.AddField(Zero, 1 RIVERMAX_DEBUG_FIELD_NAME("P"))
112   Вызывает HeaderPacker.AddField(Zero, 1 RIVERMAX_DEBUG_FIELD_NAME("X"))
114   Объявляет — constexpr uint8 ContributingSourceCount = 0;
115   Вызывает HeaderPacker.AddField(ContributingSourceCount, 4 RIVERMAX_DEBUG_FIELD_NAME("CC"))
118   Объявляет — const uint8 MarkerBit = 1;
119   Вызывает HeaderPacker.AddField(MarkerBit, 1 RIVERMAX_DEBUG_FIELD_NAME("M"))
121   Вызывает HeaderPacker.AddField(PayloadType, 7 RIVERMAX_DEBUG_FIELD_NAME("PT"))
123   Вызывает HeaderPacker.AddField(StreamData.SequenceNumber & 0xFFFF, 16 RIVERMAX_DEBUG_FIELD_NAME("SEQ"))
124   Вызывает HeaderPacker.AddField(CurrentFrame->MediaTimestamp, 32 RIVERMAX_DEBUG_FIELD_NAME("Timestamp"))
125   Вызывает HeaderPacker.AddField(StreamData.SynchronizationSource, 32 RIVERMAX_DEBUG_FIELD_NAME("SSRC"))
126   Вызывает HeaderPacker.AddField((StreamData.SequenceNumber >> 16) & 0xFFFF, 16 RIVERMAX_DEBUG_FIELD_NAME("Extended Sequence Number"))
128   Объявляет — const int32 LengthBitPosition = HeaderPacker.CountFieldBits();
131   Вызывает HeaderPacker.AddField(0, 16 RIVERMAX_DEBUG_FIELD_NAME("Length"))
133   Объявляет — constexpr uint8 ANCCount = 1;
134   Вызывает HeaderPacker.AddField(ANCCount, 8 RIVERMAX_DEBUG_FIELD_NAME("ANC Count"))
135   Вызывает HeaderPacker.AddField(ProgressiveField, 2 RIVERMAX_DEBUG_FIELD_NAME("F"))
137   Вызывает HeaderPacker.AddField(Zero, 22 RIVERMAX_DEBUG_FIELD_NAME("Reserved"))
140   Объявляет — const int32 LengthCountStart = HeaderPacker.CountBytes();
142   Вызывает HeaderPacker.AddField(Zero, 1 RIVERMAX_DEBUG_FIELD_NAME("C"))
145   Объявляет — constexpr int32 LineNumber = 0x7FF;
146   Вызывает HeaderPacker.AddField(LineNumber, 11 RIVERMAX_DEBUG_FIELD_NAME("Line Number"))
150   Объявляет — constexpr int32 HorizontalOffset = 0xFFF;
151   Вызывает HeaderPacker.AddField(HorizontalOffset, 12 RIVERMAX_DEBUG_FIELD_NAME("Horizontal Offset"))
153   Вызывает HeaderPacker.AddField(Zero, 1 RIVERMAX_DEBUG_FIELD_NAME("S"))
155   Объявляет — constexpr uint8 StreamNum = 0;
156   Вызывает HeaderPacker.AddField(StreamNum, 7 RIVERMAX_DEBUG_FIELD_NAME("StreamNum"))
159   Вызывает HeaderPacker.AddField(InStreamOptions->GetDID(), 10 RIVERMAX_DEBUG_FIELD_NAME("DID"))
160   Вызывает HeaderPacker.AddField(InStreamOptions->GetSDID(), 10 RIVERMAX_DEBUG_FIELD_NAME("SDID"))
163   Объявляет — constexpr uint32 MaxNumUDW = 255;
164   Вызывает check(UDWs.Num() <= MaxNumUDW)
165   Объявляет — const int16 DataCount = EncodeDataCount(UDWs.Num());
166   Вызывает HeaderPacker.AddField(DataCount, 10 RIVERMAX_DEBUG_FIELD_NAME("Data_Count"))
169   Цикл — for (int32 UDWIndex = 0; UDWIndex < UDWs.Num(); ++UDWIndex)
171     Объявляет — FString Label = FString::Printf(TEXT("DWORD%d"), UDWIndex + 1);
172     Вызывает HeaderPacker.AddField(UDWs[UDWIndex], 10 RIVERMAX_DEBUG_FIELD_NAME(*Label))
175   Объявляет — const uint16 Checksum = UE::RivermaxCore::Private::Utils::ComputeAncChecksum( InStreamOptions->GetDID(), InStreamOptions->GetSDID(), DataCount, UDWs );
182   Вызывает HeaderPacker.AddField(Checksum, 10 RIVERMAX_DEBUG_FIELD_NAME("Checksum"))
183   Вызывает HeaderPacker.WordAlign(sizeof(int32))
185   Вызывает HeaderPacker.Finalize()
186   Объявляет — const int32 LengthCountEnd = HeaderPacker.CountBytes();
188   Вызывает check(LengthCountEnd < InStreamMemory.PayloadSize)
190   Вызывает HeaderPacker.UpdateField(LengthCountEnd - LengthCountStart, 16, LengthBitPosition RIVERMAX_DEBUG_FIELD_NAME("Length"))
192   Записывает в InPayloadSizes[PayloadIndex] значение LengthCountEnd
```

<a id="sym-900129"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::FRivermaxOutputStreamAnc

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 197 · function

```
UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::FRivermaxOutputStreamAnc(const TArray<char> & SDPDescription)
```

AST · строки 197–202

```
198 Инициализирует — : FRivermaxOutStream(SDPDescription) , FrameInfoToSend(MakeShared<FRivermaxOutputInfoAnc>())
201 Записывает в StreamType значение ERivermaxStreamType::ST2110_40
```

<a id="sym-900130"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 204 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::PushFrame(TSharedPtr<IRivermaxOutputInfo> InFrameInfo)
```

AST · строки 204–215

```
206 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutputStreamAnc::PushVideoFrame)
211 Вызывает check(ReservedFrames.RemoveAndCopyValue(InFrameInfo->FrameIdentifier, NextFrameToSend))
212 Записывает в FrameInfoToSend значение StaticCastSharedPtr<FRivermaxOutputInfoAnc>(InFrameInfo)
213 Вызывает FrameReadyToSendSignal->Trigger()
214 Возвращает true
```

<a id="sym-900131"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::InitializeStreamMemoryConfig

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 217 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::InitializeStreamMemoryConfig()
```

AST · строки 217–262

```
219 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
221 Объявляет — constexpr int64 PacketsPerFrame = 1;
224 Записывает в StreamMemory.PacketsPerFrame значение PacketsPerFrame
226 Объявляет — constexpr size_t StridesInChunk = 1;
227 Записывает в StreamMemory.PacketsPerChunk значение StridesInChunk
228 Записывает в StreamMemory.FramesFieldPerMemoryBlock значение CachedCVars.bUseSingleMemblock ? Options.NumberOfBuffers : 1
231 Объявляет — constexpr int64 ChunksPerFrame = 1.;
232 Записывает в StreamMemory.ChunksPerFrameField значение ChunksPerFrame
233 Объявляет — const uint64 RealPacketsPerFrame = StreamMemory.ChunksPerFrameField * StreamMemory.PacketsPerChunk;
234 Записывает в StreamMemory.PacketsPerMemoryBlock значение RealPacketsPerFrame * StreamMemory.FramesFieldPerMemoryBlock
235 Записывает в StreamMemory.ChunksPerMemoryBlock значение StreamMemory.FramesFieldPerMemoryBlock * StreamMemory.ChunksPerFrameField
236 Записывает в StreamMemory.MemoryBlockCount значение Options.NumberOfBuffers / StreamMemory.FramesFieldPerMemoryBlock
237 Записывает в StreamMemory.DataBlockID значение 0
239 Записывает в StreamMemory.PayloadSize значение 1300
241 Записывает в StreamMemory.ChunkSpacingBetweenMemcopies значение 1
242 Записывает в StreamMemory.bUseIntermediateBuffer значение true
244 Если (!SetupFrameManagement())
246   Возвращает false
249 Вызывает StreamMemory.MemoryBlocks.SetNumZeroed(StreamMemory.MemoryBlockCount)
250 Вызывает CachedAPI->rmx_output_media_init_mem_blocks(StreamMemory.MemoryBlocks.GetData(), StreamMemory.MemoryBlockCount)
251 Цикл — for (uint32 BlockIndex = 0; BlockIndex < StreamMemory.MemoryBlockCount; ++BlockIndex)
253   Объявляет — rmx_output_media_mem_block& Block = StreamMemory.MemoryBlocks[BlockIndex];
254   Вызывает CachedAPI->rmx_output_media_set_chunk_count(&Block, StreamMemory.ChunksPerMemoryBlock)
257   Объявляет — constexpr uint8 SubBlockCount = 1;
258   Вызывает CachedAPI->rmx_output_media_set_sub_block_count(&Block, SubBlockCount)
261 Возвращает true
```

<a id="sym-900132"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 264 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::IsFrameAvailableToSend()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 264–268

```
267 Возвращает true
```

<a id="sym-900133"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CopyFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 270 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CopyFrameData(const TSharedPtr<FRivermaxOutputFrame> & SourceFrame,uint8 * DestinationBase)
```

AST · строки 270–290

```
272 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutputStreamAnc::CopyFrameData)
274 Объявляет — const uint32 MediaFrameNumber = Utils::TimestampToFrameNumber(CurrentFrame->MediaTimestamp, GetFrameRate());
275 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutAncSendingFrameTraceEvents[MediaFrameNumber % 10])
277 Объявляет — TSharedPtr<FRivermaxAncOutputOptions> StreamOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(Options.StreamOptions[(uint8)StreamType]);
280 Вызывает CachedAPI->rmx_output_media_set_chunk_packet_count(&StreamData.ChunkHandle, (size_t)StreamMemory.PacketsPerChunk)
283 Объявляет — uint16* PayloadSizes = rmx_output_media_get_chunk_packet_sizes(&StreamData.ChunkHandle, StreamMemory.DataBlockID);
285 Вызывает FillChunk(StreamOptions, StreamMemory, reinterpret_cast<uint8*>(CurrentFrame->FrameStartPtr), PayloadSizes, FrameInfoToSend->UDWs, StreamData, CurrentFrame)
287 Вызывает OnFrameReadyToBeSent()
289 Возвращает true
```

<a id="sym-900134"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 292 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupFrameManagement()
```

AST · строки 292–297

```
294 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutputStreamAnc::SetupFrameManagement)
296 Возвращает true
```

<a id="sym-900135"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CleanupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 299 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CleanupFrameManagement()
```

Передаёт управление FRivermaxOutStream::CleanupFrameManagement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает FRivermaxOutStream::CleanupFrameManagement()
```

<a id="sym-900136"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 304 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::ReserveFrame(uint64 FrameCounter) const
```

AST · строки 304–316

```
307 Объявляет — TSharedPtr<FRivermaxOutputFrame> ReservedFrame = MakeShared<FRivermaxOutputFrame>();
309 Если (ReservedFrame.IsValid())
311   Вызывает ReservedFrame->SetFrameCounter(FrameCounter)
312   Вызывает ReservedFrames.Add(FrameCounter, ReservedFrame)
315 Возвращает ReservedFrame.IsValid()
```

<a id="sym-900137"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::GetNextFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 318 · function

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::GetNextFrameToSend(bool bWait)
```

AST · строки 318–328

```
320 Если (bWait)
322   Цикл с условием — while (!NextFrameToSend.IsValid() && bIsActive)
324     Вызывает FrameReadyToSendSignal->Wait()
327 Возвращает NextFrameToSend
```

<a id="sym-900138"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 330 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::LogStreamDescriptionOnCreation() const
```

AST · строки 330–342

```
332 Вызывает FRivermaxOutStream::LogStreamDescriptionOnCreation()
334 Объявляет — TStringBuilder<512> StreamDescription;
336 Объявляет — TSharedPtr<FRivermaxAncOutputOptions> StreamOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(Options.StreamOptions[(uint8)StreamType]);
337 Вызывает StreamDescription.Appendf(TEXT("FrameRate = %s, "), *StreamOptions->FrameRate.ToPrettyText().ToString())
338 Вызывает StreamDescription.Appendf(TEXT("Alignment = %s, "), LexToString(Options.AlignmentMode))
339 Вызывает StreamDescription.Appendf(TEXT("Framelocking = %s."), LexToString(Options.FrameLockingMode))
341 Вызывает UE_LOGF(LogRivermax, Display, "%ls", *FString(StreamDescription))
```

<a id="sym-900139"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupRTPHeadersForChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 344 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupRTPHeadersForChunk()
```

AST · строки 344–348

```
347 Операция — ++StreamData.SequenceNumber
```

<a id="sym-900140"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CompleteCurrentFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 350 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CompleteCurrentFrame(bool bReleaseFrame)
```

Передаёт управление FRivermaxOutStream::CompleteCurrentFrame с аргументами bReleaseFrame. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает FRivermaxOutStream::CompleteCurrentFrame(bReleaseFrame)
```

<a id="sym-900141"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::FRivermaxOutputStreamAncTimecode

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 355 · function

```
UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::FRivermaxOutputStreamAncTimecode(const TArray<char> & SDPDescription)
```

AST · строки 355–359

```
356 Инициализирует — : FRivermaxOutputStreamAnc(SDPDescription)
358 Записывает в StreamType значение ERivermaxStreamType::ST2110_40_TC
```

<a id="sym-900142"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.cpp, строка 361 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::PushFrame(TSharedPtr<IRivermaxOutputInfo> InFrameInfo)
```

AST · строки 361–367

```
363 Объявляет — TSharedPtr<FRivermaxOutputInfoAncTimecode> FrameInfo = StaticCastSharedPtr<FRivermaxOutputInfoAncTimecode>(InFrameInfo);
364 Записывает в FrameInfo->UDWs значение UE::RivermaxCore::Private::Utils::TimecodeToAtcUDW10(FrameInfo->Timecode, FrameInfo->FrameRate)
366 Возвращает FRivermaxOutputStreamAnc::PushFrame(FrameInfo)
```

<a id="sym-900143"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::FRivermaxOutputStreamAnc

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 27 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::FRivermaxOutputStreamAnc(const TArray<char> & SDPDescription)
```

[Разбор связанной реализации](symbols-0901.md#sym-900129)

<a id="sym-900144"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 32 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::PushFrame(TSharedPtr<IRivermaxOutputInfo> FrameInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900130)

Комментарий исходника

```
~ Begin IRivermaxOutputStream interface
```

<a id="sym-900145"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 33 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::ReserveFrame(uint64 FrameCounter) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900136)

<a id="sym-900146"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 39 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::IsFrameAvailableToSend()
```

[Разбор связанной реализации](symbols-0901.md#sym-900132)

Комментарий исходника

```
~ Begin FRivermaxOutStream interface. Refer to the parent class for more information.
```

<a id="sym-900147"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::InitializeStreamMemoryConfig

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 40 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::InitializeStreamMemoryConfig()
```

[Разбор связанной реализации](symbols-0901.md#sym-900131)

<a id="sym-900148"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CopyFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 41 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CopyFrameData(const TSharedPtr<FRivermaxOutputFrame> & SourceFrame,uint8 * DestinationBase)
```

[Разбор связанной реализации](symbols-0901.md#sym-900133)

<a id="sym-900149"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 42 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupFrameManagement()
```

[Разбор связанной реализации](symbols-0901.md#sym-900134)

<a id="sym-900150"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CleanupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 43 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CleanupFrameManagement()
```

[Разбор связанной реализации](symbols-0901.md#sym-900135)

<a id="sym-900151"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CompleteCurrentFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 44 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::CompleteCurrentFrame(bool bReleaseFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900140)

<a id="sym-900152"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupRTPHeadersForChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 45 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::SetupRTPHeadersForChunk()
```

[Разбор связанной реализации](symbols-0901.md#sym-900139)

<a id="sym-900153"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 46 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::LogStreamDescriptionOnCreation() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900138)

<a id="sym-900154"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::GetNextFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 47 · prototype

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FRivermaxOutputStreamAnc::GetNextFrameToSend(bool bWait=false)
```

[Разбор связанной реализации](symbols-0901.md#sym-900137)

<a id="sym-900155"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::FRivermaxOutputStreamAncTimecode

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 63 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::FRivermaxOutputStreamAncTimecode(const TArray<char> & SDPDescription)
```

[Разбор связанной реализации](symbols-0901.md#sym-900141)

<a id="sym-900156"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutAncStream.h, строка 67 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamAncTimecode::PushFrame(TSharedPtr<IRivermaxOutputInfo> FrameInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900142)

Комментарий исходника

```
~ Begin IRivermaxOutputStream interface
```

<a id="sym-900157"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::FRivermaxOutStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 118 · function

```
UE::RivermaxCore::Private::FRivermaxOutStream::FRivermaxOutStream(const TArray<char> & InSDPDescription)
```

AST · строки 118–123

```
119 Инициализирует — : bIsActive(false) , SDPDescription(InSDPDescription)
121 Пустое тело функции.
```

<a id="sym-900158"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::~FRivermaxOutStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 125 · function

```
UE::RivermaxCore::Private::FRivermaxOutStream::~FRivermaxOutStream()
```

Передаёт управление Uninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Uninitialize()
```

<a id="sym-900159"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 130 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::Initialize(const FRivermaxOutputOptions & InOptions,IRivermaxOutputStreamListener & InListener)
```

AST · строки 130–272

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutStream::Initialize)
134 Записывает в RivermaxModule значение FModuleManager::GetModulePtr<IRivermaxCoreModule>(TEXT("RivermaxCore"))
135 Если (RivermaxModule->GetRivermaxManager()->ValidateLibraryIsLoaded() == false)
137   Вызывает UE_LOGF(LogRivermax, Warning, "Can't create Rivermax Output Stream. Library isn't initialized.")
138   Возвращает false
141 Записывает в Options значение InOptions
142 Записывает в Listener значение &InListener
144 Если (IConsoleVariable* CvarDelay = CVarRivermaxOutputRandomDelay.AsVariable())
146   Вызывает CvarDelay->OnChangedDelegate().AddRaw(this, &FRivermaxOutStream::OnCVarRandomDelayChanged)
149 Если (IConsoleVariable* CvarDelay = CVarRivermaxOutputTriggerTimingIssue.AsVariable())
151   Вызывает CvarDelay->OnChangedDelegate().AddRaw(this, &FRivermaxOutStream::OnCVarTriggerTimingIssueChanged)
154 Вызывает CacheCVarValues()
157 Записывает в CachedAPI значение RivermaxModule->GetRivermaxManager()->GetApi()
159 Записывает в Stats.ChunkCompletionTracker значение MakeShared<FRivermaxChunkCompletionTracker>(CachedAPI, CachedCVars.bTrackChunkCompletion)
160 Вызывает checkSlow(CachedAPI)
163 Записывает в MonitoringGuid значение RivermaxModule->GetRivermaxBoundaryMonitor().StartMonitoring(GetFrameRate())
165 Если (!InitializeStreamMemoryConfig())
167   Возвращает false
178 Объявляет — rmx_output_media_stream_params OutputStreamParameters;
179 Вызывает CachedAPI->rmx_output_media_init(&OutputStreamParameters)
180 Вызывает CachedAPI->rmx_output_media_set_sdp(&OutputStreamParameters, &SDPDescription[0])
181 Вызывает CachedAPI->rmx_output_media_assign_mem_blocks(&OutputStreamParameters, StreamMemory.MemoryBlocks.GetData(), StreamMemory.MemoryBlocks.Num())
184 Объявляет — constexpr uint8 PCPAttribute = 7;
185 Вызывает CachedAPI->rmx_output_media_set_pcp(&OutputStreamParameters, PCPAttribute)
187 Если (StreamType == ERivermaxStreamType::ST2110_30)
190   Объявляет — constexpr uint8 DSCP = 34;
191   Вызывает CachedAPI->rmx_output_media_set_dscp(&OutputStreamParameters, DSCP)
194 Объявляет — constexpr uint8 ECN = 0;
195 Вызывает CachedAPI->rmx_output_media_set_ecn(&OutputStreamParameters, ECN)
199 Вызывает CachedAPI->rmx_output_media_set_packets_per_frame(&OutputStreamParameters, StreamMemory.ChunksPerFrameField * StreamMemory.PacketsPerChunk)
200 Вызывает CachedAPI->rmx_output_media_set_packets_per_chunk(&OutputStreamParameters, StreamMemory.PacketsPerChunk)
203 Если (StreamMemory.DataBlockID != 0)
205   Вызывает CachedAPI->rmx_output_media_set_stride_size(&OutputStreamParameters, StreamMemory.HeaderBlockID, StreamMemory.HeaderStrideSize)
207 Вызывает CachedAPI->rmx_output_media_set_stride_size(&OutputStreamParameters, StreamMemory.DataBlockID, StreamMemory.PayloadSize)
209 Объявляет — const size_t MediaBlockIndex = GetStreamIndexSDP();
211 Вызывает CachedAPI->rmx_output_media_set_idx_in_sdp(&OutputStreamParameters, MediaBlockIndex)
213 Объявляет — rmx_stream_id NewId;
214 Объявляет — rmx_status Status = CachedAPI->rmx_output_media_create_stream(&OutputStreamParameters, &NewId);
216 Если (Status == RMX_OK)
218   Объявляет — struct sockaddr_in SourceAddress;
219   Вызывает FMemory::Memset(&SourceAddress, 0, sizeof(SourceAddress))
221   Объявляет — rmx_output_media_context MediaContext;
222   Вызывает CachedAPI->rmx_output_media_init_context(&MediaContext, NewId)
224   Объявляет — const size_t SDPMediaIndex = MediaBlockIndex;
225   Вызывает CachedAPI->rmx_output_media_set_context_block(&MediaContext, SDPMediaIndex)
226   Записывает в Status значение CachedAPI->rmx_output_media_get_local_address(&MediaContext, reinterpret_cast<sockaddr*>(&SourceAddress))
227   Если (Status == RMX_OK)
229     Объявляет — struct sockaddr_in DestinationAddress;
230     Вызывает FMemory::Memset(&DestinationAddress, 0, sizeof(DestinationAddress))
232     Записывает в Status значение CachedAPI->rmx_output_media_get_remote_address(&MediaContext, reinterpret_cast<sockaddr*>(&DestinationAddress))
233     Если (Status == RMX_OK)
235       Записывает в StreamId значение NewId
237       Вызывает CachedAPI->rmx_output_media_init_chunk_handle(&StreamData.ChunkHandle, StreamId)
240       Записывает в StreamData.SynchronizationSource значение FRawRTPHeader::VideoSynchronizationSource + (uint32)MediaBlockIndex
242       Записывает в StreamData.FrameFieldTimeIntervalNs значение 1E9 / GetFrameRate().AsDecimal()
243       Вызывает InitializeStreamTimingSettings()
245       Вызывает LogStreamDescriptionOnCreation()
246       Объявляет — FString SDPAsAString(ANSI_TO_TCHAR(&SDPDescription[0]));
247       Вызывает UE_LOGF(LogRivermax, Verbose, "Created stream using SDP:\n%ls", *SDPAsAString)
249       Записывает в bIsActive значение true
250       Вызывает RivermaxThread.Reset(FRunnableThread::Create(this, TEXT("Rmax OutputStream Thread"), 128 * 1024, TPri_TimeCritical, FPlatformAffinity::GetPoolThreadMask()))
252     Иначе
254       Вызывает UE_LOGF(LogRivermax, Warning, "Failed querying destination address. Output Stream won't be created. Status: %d", Status)
257   Иначе
259     Вызывает UE_LOGF(LogRivermax, Warning, "Failed querying local address. Output Stream won't be created. Status: %d", Status)
262 Иначе
264   Вызывает UE_LOGF(LogRivermax, Warning, "Failed to create Rivermax output stream. Status: %d", Status)
268 Вызывает Listener->OnInitializationCompleted(bIsActive)
271 Возвращает true
```

<a id="sym-900160"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Uninitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 274 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Uninitialize()
```

AST · строки 274–301

```
276 Если (RivermaxThread != nullptr)
278   Вызывает Stop()
280   Вызывает FrameAvailableSignal->Trigger()
281   Вызывает FrameReadyToSendSignal->Trigger()
282   Вызывает RivermaxThread->Kill(true)
283   Вызывает RivermaxThread.Reset()
285   Вызывает CleanupFrameManagement()
287   Вызывает RivermaxModule->GetRivermaxBoundaryMonitor().StopMonitoring(MonitoringGuid, GetFrameRate())
289   Вызывает UE_LOGF(LogRivermax, Log, "Rivermax Output stream has shutdown")
292 Если (IConsoleVariable* CvarDelay = CVarRivermaxOutputRandomDelay.AsVariable())
294   Вызывает CvarDelay->OnChangedDelegate().RemoveAll(this)
297 Если (IConsoleVariable* CvarDelay = CVarRivermaxOutputTriggerTimingIssue.AsVariable())
299   Вызывает CvarDelay->OnChangedDelegate().RemoveAll(this)
```

<a id="sym-900161"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::InitializeNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 303 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::InitializeNextFrame(const TSharedPtr<FRivermaxOutputFrame> & NextFrame)
```

AST · строки 303–313

```
305 Записывает в NextFrame->LineNumber значение 0
306 Записывает в NextFrame->PacketCounter значение 0
307 Записывает в NextFrame->ChunkNumber значение 0
308 Записывает в NextFrame->PayloadPtr значение nullptr
309 Записывает в NextFrame->HeaderPtr значение nullptr
310 Записывает в NextFrame->FrameStartPtr значение nullptr
311 Записывает в NextFrame->bCaughtTimingIssue значение false
312 Записывает в NextFrame->Offset значение 0
```

<a id="sym-900162"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::DestroyStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 315 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::DestroyStream()
```

AST · строки 315–350

```
317 Объявляет — constexpr float TimeOutSecs = 3.f;
318 Объявляет — constexpr float TimeToWaitIncrement = 0.3f;
319 Объявляет — float TimeWaited = 0.f;
321 Объявляет — auto CancelUnsentChunks = [&] { rmx_status Status = CachedAPI->rmx_output_media_cancel_unsent_chunks(&StreamData.ChunkHandle); if (Status != RMX_OK) { UE_LOGF(LogRivermax, Warning, "Could not cancel unsent chunks when destroying output stream. Status: %d", Status); } };
329 Вызывает CancelUnsentChunks()
331 Объявляет — rmx_status Status;
332 Тело цикла — do
334   Записывает в Status значение CachedAPI->rmx_output_media_destroy_stream(StreamId)
335   Если (RMX_BUSY == Status)
339     Вызывает CancelUnsentChunks()
340     Вызывает FPlatformProcess::SleepNoStats(TimeToWaitIncrement)
341     Обновляет TimeWaited операцией += с TimeToWaitIncrement
332 Условие продолжения — (Status == RMX_BUSY && TimeWaited < TimeOutSecs)
346 Если (Status == RMX_BUSY)
348   Вызывает UE_LOGF(LogRivermax, Warning, "Could not destroy the stream. StreamId: %d", StreamId)
```

<a id="sym-900163"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::DestroyStream::__anond305fd370102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 321 · function

```
UE::RivermaxCore::Private::FRivermaxOutStream::DestroyStream::__anond305fd370102
```

Лямбда AST · строки 321–327

```
321 Захват лямбды — [&]
322 Объявляет — rmx_status Status = CachedAPI->rmx_output_media_cancel_unsent_chunks(&StreamData.ChunkHandle);
323 Если (Status != RMX_OK)
325   Вызывает UE_LOGF(LogRivermax, Warning, "Could not cancel unsent chunks when destroying output stream. Status: %d", Status)
```

<a id="sym-900164"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::WaitForNextRound

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 352 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::WaitForNextRound()
```

AST · строки 352–462

```
354 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForNextRound)
355 Объявляет — const uint64 CurrentTimeNanosec = RivermaxModule->GetRivermaxManager()->GetTime();
356 Объявляет — const double CurrentPlatformTime = FPlatformTime::Seconds();
357 Объявляет — const uint64 CurrentFrameNumber = UE::RivermaxCore::GetFrameNumber(CurrentTimeNanosec, GetFrameRate());
359 Выбор ветви — switch (Options.AlignmentMode)
361   Ветка ERivermaxAlignmentMode::AlignmentPoint
363     Вызывает CalculateNextScheduleTime_AlignementPoints(CurrentTimeNanosec, CurrentFrameNumber)
364     Выходит из ближайшего цикла или switch — break;
366   Ветка ERivermaxAlignmentMode::FrameCreation
368     Вызывает CalculateNextScheduleTime_FrameCreation(CurrentTimeNanosec, CurrentFrameNumber)
369     Выходит из ближайшего цикла или switch — break;
371   Ветка default
373     Вызывает checkNoEntry()
378 Объявляет — const uint64 WakeupTime = StreamData.NextAlignmentPointNanosec - CVarRivermaxWakeupOffset.GetValueOnAnyThread();
380 Объявляет — uint64 WaitTimeNanosec = WakeupTime - CurrentTimeNanosec;
383 Если (WakeupTime < CurrentTimeNanosec)
385   Записывает в WaitTimeNanosec значение 0
388 Объявляет — static constexpr float SleepThresholdSec = 5.0f / 1000;
389 Объявляет — static constexpr float YieldTimeSec = 2.0f / 1000;
390 Объявляет — const double WaitTimeSec = FMath::Min(WaitTimeNanosec / 1E9, 1.0);
391 Записывает в StreamData.LastSleepTimeNanoSec значение WaitTimeNanosec
393 Объявляет — bool bIsFrameReady = false;
394 Если (StreamMemory.bUseIntermediateBuffer)
400   Если (IsFrameAvailableToSend())
402     Записывает в bIsFrameReady значение true
404   Иначе
406     Объявляет — const uint32 WaitMs = FMath::Floor((WaitTimeSec - YieldTimeSec) * 1000.);
407     Тело цикла — do
409       Записывает в bIsFrameReady значение FrameReadyToSendSignal->Wait(WaitMs)
407     Условие продолжения — (!IsFrameAvailableToSend() && bIsFrameReady && bIsActive)
413 Иначе
416   Если (WaitTimeSec > SleepThresholdSec)
418     Вызывает FPlatformProcess::SleepNoStats(WaitTimeSec - YieldTimeSec)
422 Если (!bIsFrameReady)
427   Цикл с условием — while (FPlatformTime::Seconds() < (CurrentPlatformTime + WaitTimeSec))
429     Вызывает FPlatformProcess::SleepNoStats(0.f)
433   Если (StreamData.bHasValidNextFrameNumber && CachedCVars.bShowOutputStats)
435     Объявляет — const uint64 AfterSleepTimeNanosec = RivermaxModule->GetRivermaxManager()->GetTime();
436     Объявляет — const uint64 RealWaitNs = AfterSleepTimeNanosec - CurrentTimeNanosec;
437     Объявляет — const uint64 OvershootSleep = AfterSleepTimeNanosec > StreamData.NextAlignmentPointNanosec ? AfterSleepTimeNanosec - StreamData.NextAlignmentPointNanosec : 0;
438     Объявляет — const double OvershootSleepSec = OvershootSleep / 1e9;
440     Вызывает UE_LOGF(LogRivermax, Verbose, "CurrentTime %llu. OvershootSleep: %0.9f. ExpectedWait: %0.9f. RealWait: %0.9f, Scheduling at %llu. NextAlign %llu. " , CurrentTimeNanosec , OvershootSleepSec , (double)WaitTimeNanosec / 1E9 , (double)RealWaitNs / 1E9 , StreamData.NextScheduleTimeNanosec , StreamData.NextAlignmentPointNanosec)
449 Иначе
451   Если (StreamData.bHasValidNextFrameNumber && CachedCVars.bShowOutputStats)
453     Объявляет — const uint64 AfterSleepTimeNanosec = RivermaxModule->GetRivermaxManager()->GetTime();
454     Вызывает UE_LOGF(LogRivermax, Verbose, "Early data available. CurrentTime %llu. Scheduling at %llu. NextAlign %llu. " , AfterSleepTimeNanosec , StreamData.NextScheduleTimeNanosec , StreamData.NextAlignmentPointNanosec)
461 Возвращает bIsFrameReady
```

<a id="sym-900165"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetNextChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 464 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::GetNextChunk()
```

AST · строки 464–510

```
466 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetNextChunk)
468 Объявляет — bool bHasAddedTrace = false;
469 Объявляет — rmx_status Status;
471 Тело цикла — do
473   Записывает в Status значение CachedAPI->rmx_output_media_get_next_chunk(&StreamData.ChunkHandle)
474   Записывает в CurrentFrame->PayloadPtr значение rmx_output_media_get_chunk_strides(&StreamData.ChunkHandle, StreamMemory.DataBlockID)
477   Если (StreamMemory.DataBlockID != 0)
479     Записывает в CurrentFrame->HeaderPtr значение rmx_output_media_get_chunk_strides(&StreamData.ChunkHandle, StreamMemory.HeaderBlockID)
482   Если (Status == RMX_OK)
484     Если (CurrentFrame->FrameStartPtr == nullptr)
487       Записывает в CurrentFrame->FrameStartPtr значение CurrentFrame->PayloadPtr
490     Выходит из ближайшего цикла или switch — break;
492   Иначе
492     Если (Status == RMX_NO_FREE_CHUNK)
495       Если (!bHasAddedTrace)
497         Операция — Stats.LastFrameChunkRetries++
498         Вызывает UE_LOGF(LogRivermax, Verbose, "No free chunks to get for chunk '%u'. Waiting", CurrentFrame->ChunkNumber)
499         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetNextChunk::NoFreeChunk)
500         Записывает в bHasAddedTrace значение true
503     Иначе
505       Вызывает UE_LOGF(LogRivermax, Error, "Invalid error happened while trying to get next chunks. Status: %d", Status)
506       Вызывает Listener->OnStreamError()
507       Вызывает Stop()
471 Условие продолжения — (Status != RMX_OK && bIsActive)
```

<a id="sym-900166"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CommitNextChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 512 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CommitNextChunks()
```

AST · строки 512–594

```
514 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CommitNextChunks)
515 Объявляет — rmx_status Status;
516 Объявляет — int32 ErrorCount = 0;
517 Объявляет — const uint64 CurrentTimeNanosec = RivermaxModule->GetRivermaxManager()->GetTime();
518 Объявляет — uint64 ScheduleTime = CurrentFrame->ChunkNumber == 0 ? StreamData.NextScheduleTimeNanosec : 0;
520 Если (CurrentFrame->ChunkNumber == 0)
522   Вызывает Stats.ChunkCompletionTracker->MarkChunkForTracking("First Chunk", StreamData.ChunkHandle, StreamData.NextScheduleTimeNanosec, StreamData.DeltaTimePerChunkNs, CurrentFrame->ChunkNumber)
526 Если (CurrentFrame->ChunkNumber == StreamMemory.ChunksPerFrameField - 2)
532   Если (CVarRivermaxOutputCommitChunksOffsetPercent.GetValueOnAnyThread() < KINDA_SMALL_NUMBER)
534     Вызывает Stats.ChunkCompletionTracker->MarkChunkForTracking("Last Chunk", StreamData.ChunkHandle, StreamData.NextScheduleTimeNanosec, StreamData.DeltaTimePerChunkNs, CurrentFrame->ChunkNumber)
538 Тело цикла — do
541   Если (ScheduleTime != 0)
544     Если (ScheduleTime <= (CurrentTimeNanosec + CachedCVars.ForceCommitImmediateTimeNanosec))
546       Записывает в ScheduleTime значение 0
547       Операция — ++Stats.CommitImmediate
551   Вызывает checkSlow(CachedAPI)
553   Записывает в Status значение CachedAPI->rmx_output_media_commit_chunk(&StreamData.ChunkHandle, ScheduleTime)
555   Если (Status == RMX_OK)
557     Выходит из ближайшего цикла или switch — break;
559   Иначе
559     Если (Status == RMX_HW_SEND_QUEUE_IS_FULL)
561       Операция — Stats.CommitRetries++
564       Вызывает FPlatformProcess::SleepNoStats(0.f)
565       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CommitNextChunks::QUEUEFULL)
566       Операция — ++ErrorCount
568     Иначе
568       Если (Status == RMX_HW_COMPLETION_ISSUE)
570         Вызывает UE_LOGF(LogRivermax, Error, "Completion issue while trying to commit next round of chunks.")
571         Вызывает Listener->OnStreamError()
572         Вызывает Stop()
574       Иначе
576         Вызывает UE_LOGF(LogRivermax, Error, "Unhandled error (%d) while trying to commit next round of chunks.", Status)
577         Вызывает Listener->OnStreamError()
578         Вызывает Stop()
538 Условие продолжения — (Status != RMX_OK && bIsActive)
583 Если (bIsActive && CurrentFrame->ChunkNumber == 0 && CachedCVars.bShowOutputStats)
585   Вызывает UE_LOGF(LogRivermax, Verbose, "Committed frame [%llu]. Scheduled for '%llu'. Aligned with '%llu'. Current time '%llu'. Was late: %d. Slack: %llu. Errorcount: %d" , CurrentFrame->GetFrameCounter() , ScheduleTime , StreamData.NextAlignmentPointNanosec , CurrentTimeNanosec , CurrentTimeNanosec >= StreamData.NextScheduleTimeNanosec ? 1 : 0 , StreamData.NextScheduleTimeNanosec >= CurrentTimeNanosec ? StreamData.NextScheduleTimeNanosec - CurrentTimeNanosec : 0 , ErrorCount)
```

<a id="sym-900167"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Init

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 596 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 596–599

```
598 Возвращает true
```

<a id="sym-900168"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Process_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 601 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Process_AnyThread()
```

AST · строки 601–661

```
603 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
626 Объявляет — bool bCanEarlyCopy = false;
628 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::Wait)
629 Записывает в bCanEarlyCopy значение WaitForNextRound()
632 Если (bIsActive && bCanEarlyCopy)
634   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::PreprocessNextFrame)
635   Вызывает PreprocessNextFrame()
637 Иначе
639   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::PrepareNextFrame)
640   Вызывает PrepareNextFrame()
644 Если (CurrentFrame.IsValid() && bIsActive)
646   Вызывает SendFrame()
650   Если (CurrentFrame->bCaughtTimingIssue)
652     Операция — ++Stats.TimingIssueCount
653     Объявляет — constexpr uint64 ChunksToSkip = 0;
654     Вызывает SkipChunks(ChunksToSkip)
658 Обновляет Stats.TotalChunkRetries операцией += с Stats.LastFrameChunkRetries
659 Записывает в Stats.LastFrameChunkRetries значение 0
```

<a id="sym-900169"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PreprocessNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 663 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PreprocessNextFrame()
```

AST · строки 663–738

```
665 Вызывает checkSlow(Options.AlignmentMode == ERivermaxAlignmentMode::AlignmentPoint)
667 Объявляет — TSharedPtr<FRivermaxOutputFrame> NextFrameToSend = GetNextFrameToSend();
668 Если (StreamType == ERivermaxStreamType::ST2110_40_TC)
670   Вызывает check(true)
672 Если (ensure(NextFrameToSend))
674   Вызывает InitializeNextFrame(NextFrameToSend)
679   Объявляет — const uint64 CurrentRmaxTimeNanosec = RivermaxModule->GetRivermaxManager()->GetTime();
680   Объявляет — const double CurrentPlatformTime = FPlatformTime::Seconds();
681   Объявляет — const double TimeLeftSec = double(StreamData.NextAlignmentPointNanosec - CurrentRmaxTimeNanosec) / 1E9;
682   Объявляет — const double TargetPlatformTimeSec = CurrentPlatformTime + TimeLeftSec;
683   Если (CurrentRmaxTimeNanosec < StreamData.NextAlignmentPointNanosec)
685     Если (!StreamMemory.bUseIntermediateBuffer)
687       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::CopyFrame)
689       Объявляет — bool bHasDataToCopy = true;
690       Цикл с условием — while (FPlatformTime::Seconds() < TargetPlatformTimeSec && bHasDataToCopy && bIsActive)
692         Записывает в bHasDataToCopy значение CopyFrameData(NextFrameToSend, reinterpret_cast<uint8*>(StreamMemory.BufferAddresses[GET_FRAME_INDEX(NextFrameToSend)]))
696     Объявляет — const double PostCopyTimeLeftSec = TargetPlatformTimeSec - FPlatformTime::Seconds();
697     Если (PostCopyTimeLeftSec > 0)
699       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::Waiting)
700       Объявляет — static constexpr float YieldTimeSec = 1.0f / 1000;
702       Объявляет — double TargetPlatformTimeToCommitSec = TargetPlatformTimeSec;
704       Объявляет — const double CVarStartCommitEarlyPercent = FMath::Clamp(CVarRivermaxOutputCommitChunksOffsetPercent.GetValueOnAnyThread(), 0.0, 0.8);
705       Если (CVarStartCommitEarlyPercent > 0.)
708         Записывает в TargetPlatformTimeToCommitSec значение TargetPlatformTimeSec - GetFrameRate().AsInterval() * CVarStartCommitEarlyPercent
711       Цикл с условием — while (FPlatformTime::Seconds() < TargetPlatformTimeToCommitSec && bIsActive)
713         Объявляет — const double TimeLeft = TargetPlatformTimeToCommitSec - FPlatformTime::Seconds();
714         Объявляет — const double SleepTime = TimeLeft > YieldTimeSec ? TimeLeft - YieldTimeSec : 0.0;
715         Вызывает FPlatformProcess::SleepNoStats(SleepTime)
721   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::WrappingUp)
722   Если (CurrentFrame)
724     Объявляет — constexpr bool bReleaseFrame = true;
725     Вызывает CompleteCurrentFrame(bReleaseFrame)
729   Записывает в CurrentFrame значение MoveTemp(NextFrameToSend)
732 Иначе
734   Вызывает UE_LOGF(LogRivermax, Error, "Unexpected error, no frame was available.")
735   Вызывает Listener->OnStreamError()
736   Вызывает Stop()
```

<a id="sym-900170"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Run

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 740 · function

```
uint32 UE::RivermaxCore::Private::FRivermaxOutStream::Run()
```

AST · строки 740–768

```
742 Если (CachedCVars.bEnableTimeCriticalThread)
744   Ветка препроцессора — #if PLATFORM_WINDOWS
745     Вызывает ::SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL)
746     Ветка препроцессора — #elif PLATFORM_LINUX
747       Объявляет — sched_param SchedParam;
748       Записывает в SchedParam.sched_priority значение sched_get_priority_max(SCHED_FIFO)
749       Вызывает pthread_setschedparam(pthread_self(), SCHED_FIFO, &SchedParam)
755 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::InitialWait)
756 Вызывает FrameReadyToSendSignal->Wait()
759 Цикл с условием — while (bIsActive)
761   Вызывает ShowStats()
762   Вызывает Process_AnyThread()
765 Вызывает DestroyStream()
767 Возвращает 0
```

<a id="sym-900171"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Stop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 770 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Stop()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 770–773

```
772 Записывает в bIsActive значение false
```

<a id="sym-900172"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Exit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 775 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Exit()
```

AST · строки 775–778

```
776 Пустое тело функции.
```

<a id="sym-900173"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 780 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame()
```

AST · строки 780–801

```
782 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareNextFrame)
784 Выбор ветви — switch (Options.AlignmentMode)
786   Ветка ERivermaxAlignmentMode::FrameCreation
788     Вызывает PrepareNextFrame_FrameCreation()
789     Выходит из ближайшего цикла или switch — break;
791   Ветка ERivermaxAlignmentMode::AlignmentPoint
793     Вызывает PrepareNextFrame_AlignmentPoint()
794     Выходит из ближайшего цикла или switch — break;
796   Ветка default
798     Вызывает checkNoEntry()
```

<a id="sym-900174"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_FrameCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 803 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_FrameCreation()
```

AST · строки 803–822

```
806 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::WaitForReadyFrame)
807 Объявляет — TSharedPtr<FRivermaxOutputFrame> NextFrameToSend = GetNextFrameToSend(true);
810 Если (CurrentFrame.IsValid())
812   Объявляет — constexpr bool bReleaseFrame = true;
813   Вызывает CompleteCurrentFrame(bReleaseFrame)
817 Если (NextFrameToSend)
819   Записывает в CurrentFrame значение MoveTemp(NextFrameToSend)
820   Вызывает InitializeNextFrame(CurrentFrame)
```

<a id="sym-900175"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_AlignmentPoint

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 824 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_AlignmentPoint()
```

AST · строки 824–875

```
826 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::GetNextFrame_AlignmentPoint)
835 Объявляет — TSharedPtr<FRivermaxOutputFrame> NextFrameToSend = GetNextFrameToSend();
840 Если (!Options.bDoContinuousOutput || NextFrameToSend)
842   Если (CurrentFrame)
844     Объявляет — constexpr bool bReleaseFrame = true;
845     Вызывает CompleteCurrentFrame(bReleaseFrame)
849   Если (NextFrameToSend)
851     Записывает в CurrentFrame значение MoveTemp(NextFrameToSend)
852     Вызывает InitializeNextFrame(CurrentFrame)
855 Иначе
858   Объявляет — constexpr bool bReleaseFrame = false;
859   Вызывает CompleteCurrentFrame(bReleaseFrame)
862   Вызывает InitializeNextFrame(CurrentFrame)
866   Если (!StreamMemory.bUseIntermediateBuffer)
869     Вызывает UE_LOGF(LogRivermax, Verbose, "No frame to send. Reusing last frame with Frame Counter: %llu", CurrentFrame->GetFrameCounter())
872     Вызывает SkipChunks(StreamMemory.ChunksPerFrameField * (Options.NumberOfBuffers - 1))
```

<a id="sym-900176"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CleanupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 877 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CleanupFrameManagement()
```

AST · строки 877–879

```
878 Пустое тело функции.
```

<a id="sym-900177"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamTimingSettings

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 881 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamTimingSettings()
```

AST · строки 881–937

```
883 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
885 Объявляет — const double TROOverride = CVarRivermaxOutputTROOverride.GetValueOnAnyThread();
886 Если (TROOverride != 0)
888   Записывает в TransmitOffsetNanosec значение TROOverride * 1E9
890 Иначе
892   Объявляет — double FrameIntervalNs = StreamData.FrameFieldTimeIntervalNs;
893   Объявляет — const bool bIsProgressive = true;
894   Объявляет — uint32 PacketsInFrameField = StreamMemory.PacketsPerFrame;
895   Если (bIsProgressive == false)
897     Обновляет FrameIntervalNs операцией *= с 2
898     Обновляет PacketsInFrameField операцией *= с 2
901   Объявляет — auto ComputeVideoTROMultiplier = [](bool bProgressive, int32 AlignedHeight) -> double { // See https://ieeexplore.ieee.org/stamp/stamp.jsp?tp=&arnumber=8165971 for reference // Gapped PRS doesn't support non standard resolution. if (bProgressive) { // As defined by SMPTE 2110-21 6.3.2 return AlignedHeight >= FullHDHeight ? (43.0 / 1125.0) : (28.0 / 750.0); } else { // As defined by SMPTE 2110-21 6.3.3 if (AlignedHeight >= FullHDHeight) { return (22.0 / 1125.0); } if (AlignedHeight >= 576) { return (26.0 / 625.0); } return (20.0 / 525.0); } };
919   Если (StreamType == ERivermaxStreamType::ST2110_20)
921     Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = Options.GetStreamOptions<FRivermaxVideoOutputOptions>(StreamType);
922     Записывает в TransmitOffsetNanosec значение (uint64)(ComputeVideoTROMultiplier(bIsProgressive, VideoOptions->AlignedResolution.Y) * FrameIntervalNs)
924   Иначе
924     Если (StreamType == ERivermaxStreamType::ST2110_40 || StreamType == ERivermaxStreamType::ST2110_40_TC)
927       Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = Options.GetStreamOptions<FRivermaxVideoOutputOptions>(ERivermaxStreamType::ST2110_20);
928       Если (VideoOptions.IsValid())
930         Записывает в TransmitOffsetNanosec значение (uint64)(ComputeVideoTROMultiplier(bIsProgressive, VideoOptions->AlignedResolution.Y) * FrameIntervalNs)
936 Записывает в StreamData.DeltaTimePerChunkNs значение (static_cast<uint64>(StreamData.FrameFieldTimeIntervalNs) - TransmitOffsetNanosec) / StreamMemory.ChunksPerFrameField
```

<a id="sym-900178"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamTimingSettings::__anond305fd370202

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 902 · function

```
double UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamTimingSettings::__anond305fd370202(bool bProgressive, int32 AlignedHeight)
```

Лямбда AST · строки 902–917

```
901 Захват лямбды — []
905 Если (bProgressive)
908   Возвращает AlignedHeight >= FullHDHeight ? (43.0 / 1125.0) : (28.0 / 750.0)
910 Иначе
913   Если (AlignedHeight >= FullHDHeight)
913     Возвращает (22.0 / 1125.0)
914   Если (AlignedHeight >= 576)
914     Возвращает (26.0 / 625.0)
915   Возвращает (20.0 / 525.0)
```

<a id="sym-900179"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetFrameRate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 939 · function

```
const FFrameRate & UE::RivermaxCore::Private::FRivermaxOutStream::GetFrameRate() const
```

Границы Ctags · строки 939–942

```
941 Возвращает Options.StreamOptions[StreamType]->FrameRate
```

<a id="sym-900180"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 944 · function

```
const FString & UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamAddress() const
```

Границы Ctags · строки 944–947

```
946 Возвращает Options.StreamOptions[StreamType]->StreamAddress
```

<a id="sym-900181"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetInterfaceAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 949 · function

```
const FString & UE::RivermaxCore::Private::FRivermaxOutStream::GetInterfaceAddress() const
```

Границы Ctags · строки 949–952

```
951 Возвращает Options.StreamOptions[StreamType]->InterfaceAddress
```

<a id="sym-900182"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetPort

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 954 · function

```
uint32 UE::RivermaxCore::Private::FRivermaxOutStream::GetPort() const
```

AST · строки 954–957

```
956 Возвращает Options.StreamOptions[StreamType]->Port
```

<a id="sym-900183"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamIndexSDP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 959 · function

```
uint64 UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamIndexSDP() const
```

AST · строки 959–962

```
961 Возвращает Options.StreamOptions[StreamType]->StreamIndex
```

<a id="sym-900184"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 964 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::LogStreamDescriptionOnCreation() const
```

AST · строки 964–986

```
966 Объявляет — TStringBuilder<512> StreamDescription;
968 Вызывает StreamDescription.Appendf(TEXT("Output stream started sending on stream %s:%d using interface %s. ") , *GetStreamAddress() , GetPort() , *GetInterfaceAddress())
974 Объявляет — const TArray<FString> StreamTypeToStrMap = { "Video", "Audio", "Ancillary", "Ancillary_TC" };
982 Вызывает check(StreamTypeToStrMap.Num() == ERivermaxStreamType::MAX)
984 Вызывает StreamDescription.Appendf(TEXT("StreamType = %s "), *StreamTypeToStrMap[StreamType])
985 Вызывает UE_LOGF(LogRivermax, Display, "%ls", *FString(StreamDescription))
```

<a id="sym-900185"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::ShowStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 989 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::ShowStats()
```

AST · строки 989–1000

```
991 Если (CachedCVars.bShowOutputStats)
993   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
994   Если (CurrentTime - LastStatsShownTimestamp > CachedCVars.ShowOutputStatsIntervalSeconds)
996     Записывает в LastStatsShownTimestamp значение CurrentTime
997     Вызывает UE_LOGF(LogRivermax, Log, "Stats: FrameSent: %llu. CommitImmediate: %u. CommitRetries: %u. ChunkRetries: %u. ChunkSkippingRetries: %u. Timing issues: %llu", Stats.FramesSentCounter, Stats.CommitImmediate, Stats.CommitRetries, Stats.TotalChunkRetries, Stats.ChunkSkippingRetries, Stats.TimingIssueCount)
```

<a id="sym-900186"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1002 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsGPUDirectSupported() const
```

AST · строки 1002–1005

```
1004 Возвращает bUseGPUDirect
```

<a id="sym-900187"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_AlignementPoints

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1007 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_AlignementPoints(uint64 CurrentClockTimeNanosec,uint64 CurrentFrameNumber)
```

AST · строки 1007–1080

```
1010 Объявляет — uint64 NextFrameNumber = CurrentFrameNumber;
1012 Объявляет — bool bFoundValidTimings = true;
1014 Если (StreamData.bHasValidNextFrameNumber == false)
1020   Записывает в NextFrameNumber значение CurrentFrameNumber + 1
1022 Иначе
1025   Если (CurrentFrameNumber == StreamData.NextAlignmentPointFrameNumber - 1)
1027     Записывает в NextFrameNumber значение StreamData.NextAlignmentPointFrameNumber + 1
1028     Вызывает UE_LOGF(LogRivermax, Verbose, "Scheduling last frame was faster than expected. (CurrentFrame: '%llu' LastScheduled: '%llu') Scheduling for following expected one." , CurrentFrameNumber , StreamData.NextAlignmentPointFrameNumber)
1032   Иначе
1035     Если (CurrentFrameNumber >= StreamData.NextAlignmentPointFrameNumber)
1038       Если (CurrentFrame && CurrentFrame->bCaughtTimingIssue)
1040         Записывает в NextFrameNumber значение StreamData.NextAlignmentPointFrameNumber + 2
1041         Вызывает UE_LOG(LogRivermax, Warning, TEXT("Timing issue detected during frame %llu. Skipping frame %llu to keep sync."), StreamData.NextAlignmentPointFrameNumber, StreamData.NextAlignmentPointFrameNumber + 1)
1043       Иначе
1046         Объявляет — const uint64 DeltaFrames = CurrentFrameNumber - StreamData.NextAlignmentPointFrameNumber;
1047         Если (DeltaFrames >= 1)
1049           Вызывает UE_LOGF(LogRivermax, Warning, "Output missed %llu frames.", DeltaFrames)
1053           Записывает в NextFrameNumber значение CurrentFrameNumber + 2
1055         Иначе
1057           Записывает в NextFrameNumber значение CurrentFrameNumber + 1
1061     Иначе
1064       Вызывает ensureMsgf(false, TEXT("Unexpected behaviour during output stream's alignment point calculation. Current time has gone back in time compared to last scheduling."))
1065       Записывает в bFoundValidTimings значение false
1071 Объявляет — const uint64 NextAlignmentNano = UE::RivermaxCore::GetAlignmentPointFromFrameNumber(NextFrameNumber, GetFrameRate());
1074 Записывает в StreamData.NextAlignmentPointNanosec значение NextAlignmentNano
1075 Записывает в StreamData.NextScheduleTimeNanosec значение NextAlignmentNano + TransmitOffsetNanosec + CVarRivermaxScheduleOffset.GetValueOnAnyThread()
1076 Записывает в StreamData.LastAlignmentPointFrameNumber значение StreamData.NextAlignmentPointFrameNumber
1077 Записывает в StreamData.NextAlignmentPointFrameNumber значение NextFrameNumber
1079 Записывает в StreamData.bHasValidNextFrameNumber значение bFoundValidTimings
```

<a id="sym-900188"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_FrameCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1082 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_FrameCreation(uint64 CurrentClockTimeNanosec,uint64 CurrentFrameNumber)
```

AST · строки 1082–1099

```
1084 Объявляет — double NextWaitTime = 0.0;
1085 Если (StreamData.bHasValidNextFrameNumber == false)
1087   Записывает в StreamData.NextAlignmentPointNanosec значение CurrentClockTimeNanosec
1088   Записывает в StreamData.NextScheduleTimeNanosec значение StreamData.NextAlignmentPointNanosec + CVarRivermaxScheduleOffset.GetValueOnAnyThread()
1089   Записывает в StreamData.NextAlignmentPointFrameNumber значение CurrentFrameNumber
1090   Записывает в StreamData.bHasValidNextFrameNumber значение true
1092 Иначе
1095   Записывает в StreamData.NextAlignmentPointNanosec значение StreamData.LastSendStartTimeNanoSec + StreamData.FrameFieldTimeIntervalNs
1096   Записывает в StreamData.NextScheduleTimeNanosec значение StreamData.NextAlignmentPointNanosec + CVarRivermaxScheduleOffset.GetValueOnAnyThread()
1097   Записывает в StreamData.NextAlignmentPointFrameNumber значение UE::RivermaxCore::GetFrameNumber(StreamData.NextAlignmentPointNanosec, GetFrameRate())
```

<a id="sym-900189"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1101 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::ReserveFrame(uint64 FrameCounter) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1101–1104

```
1103 Возвращает false
```

<a id="sym-900190"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeSent

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1106 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeSent()
```

Передаёт управление FrameReadyToSendSignal->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1106–1109

```
1108 Вызывает FrameReadyToSendSignal->Trigger()
```

<a id="sym-900191"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeUsed

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1111 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeUsed()
```

Передаёт управление FrameAvailableSignal->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1111–1114

```
1113 Вызывает FrameAvailableSignal->Trigger()
```

<a id="sym-900192"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnPreFrameReadyToBeSent

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1116 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnPreFrameReadyToBeSent()
```

Передаёт управление Listener->OnPreFrameEnqueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1116–1119

```
1118 Вызывает Listener->OnPreFrameEnqueue()
```

<a id="sym-900193"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameManagerCriticalError

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1121 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameManagerCriticalError()
```

AST · строки 1121–1125

```
1123 Вызывает Listener->OnStreamError()
1124 Вызывает Stop()
```

<a id="sym-900194"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CacheCVarValues

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1127 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CacheCVarValues()
```

AST · строки 1127–1138

```
1129 Записывает в CachedCVars.bEnableCommitTimeProtection значение CVarRivermaxOutputEnableTimingProtection.GetValueOnAnyThread() != 0
1130 Записывает в CachedCVars.ForceCommitImmediateTimeNanosec значение CVarRivermaxOutputForceImmediateSchedulingThreshold.GetValueOnAnyThread()
1131 Записывает в CachedCVars.SkipSchedulingTimeNanosec значение CVarRivermaxOutputSkipSchedulingCutOffTime.GetValueOnAnyThread() * 1E3
1132 Записывает в CachedCVars.bUseSingleMemblock значение CVarRivermaxOutputUseSingleMemblock.GetValueOnAnyThread() == 1
1133 Записывает в CachedCVars.bEnableTimeCriticalThread значение CVarRivermaxOutputEnableTimeCriticalThread.GetValueOnAnyThread() != 0
1134 Записывает в CachedCVars.bShowOutputStats значение CVarRivermaxOutputShowStats.GetValueOnAnyThread() != 0
1135 Записывает в CachedCVars.ShowOutputStatsIntervalSeconds значение CVarRivermaxOutputShowStatsInterval.GetValueOnAnyThread()
1136 Записывает в CachedCVars.bPrefillRTPHeaders значение CVarRivermaxOutputPrefillRTPHeaders.GetValueOnAnyThread()
1137 Записывает в CachedCVars.bTrackChunkCompletion значение CVarRivermaxOutputTrackChunkCompletion.GetValueOnAnyThread()
```

<a id="sym-900195"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1140 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime() const
```

AST · строки 1140–1158

```
1142 Выбор ветви — switch (Options.AlignmentMode)
1144   Ветка ERivermaxAlignmentMode::AlignmentPoint
1146     Возвращает IsChunkOnTime_AlignmentPoints()
1148   Ветка ERivermaxAlignmentMode::FrameCreation
1150     Возвращает IsChunkOnTime_FrameCreation()
1152   Ветка default
1154     Вызывает checkNoEntry()
1155     Возвращает false
```

<a id="sym-900196"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_FrameCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1160 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_FrameCreation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1160–1163

```
1162 Возвращает true
```

<a id="sym-900197"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_AlignmentPoints

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1165 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_AlignmentPoints() const
```

AST · строки 1165–1186

```
1167 Если (CachedCVars.bEnableCommitTimeProtection)
1170   Объявляет — const uint64 NextChunkCommitTime = StreamData.NextScheduleTimeNanosec + (CurrentFrame->ChunkNumber * StreamData.DeltaTimePerChunkNs);
1174   Объявляет — const uint64 CurrentTime = RivermaxModule->GetRivermaxManager()->GetTime();
1175   Если (NextChunkCommitTime <= (CurrentTime + CachedCVars.SkipSchedulingTimeNanosec))
1177     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOut::ChunkTooLate)
1178     Возвращает false
1185 Возвращает true
```

<a id="sym-900198"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnMemoryChunksCopied

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1188 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnMemoryChunksCopied(const TSharedPtr<FBaseDataCopySideCar> & Sidecar)
```

AST · строки 1188–1190

```
1189 Пустое тело функции.
```

<a id="sym-900199"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarRandomDelayChanged

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1192 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarRandomDelayChanged(IConsoleVariable * Var)
```

Выполняет присваивание bTriggerRandomDelay из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1192–1195

```
1194 Записывает в bTriggerRandomDelay значение true
```

<a id="sym-900200"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarTriggerTimingIssueChanged

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1197 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarTriggerTimingIssueChanged(IConsoleVariable * Var)
```

AST · строки 1197–1209

```
1199 Записывает в ScheduledTimeForArtificialTimingIssue значение 0.0
1200 Объявляет — ETimingIssueMode State = static_cast<ETimingIssueMode>(Var->GetInt());
1201 Если (State == ETimingIssueMode::Delay)
1203   Записывает в ScheduledTimeForArtificialTimingIssue значение FPlatformTime::Seconds() + 10.
1205 Иначе
1205   Если (State == ETimingIssueMode::Immediate)
1207     Записывает в ScheduledTimeForArtificialTimingIssue значение FPlatformTime::Seconds()
```

<a id="sym-900201"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CalculateFrameTimestamp

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1211 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CalculateFrameTimestamp()
```

AST · строки 1211–1227

```
1213 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
1217 Объявляет — uint64 InputTime = StreamData.NextAlignmentPointNanosec;
1218 Если (Options.bDoFrameCounterTimestamping)
1220   Записывает в InputTime значение UE::RivermaxCore::GetAlignmentPointFromFrameNumber(CurrentFrame->GetFrameCounter(), GetFrameRate())
1223 Записывает в CurrentFrame->MediaTimestamp значение GetTimestampFromTime(InputTime, MediaClockSampleRate)
1226 Записывает в CurrentFrame->Timecode значение GetTimecodeFromTime(InputTime, MediaClockSampleRate, GetFrameRate())
```

<a id="sym-900202"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::SkipChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1229 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::SkipChunks(uint64 ChunkCount)
```

AST · строки 1229–1258

```
1231 Объявляет — bool bHasAddedTrace = false;
1232 Объявляет — rmx_status Status;
1233 Тело цикла — do
1235   Вызывает checkSlow(CachedAPI)
1236   Записывает в Status значение CachedAPI->rmx_output_media_skip_chunks(&StreamData.ChunkHandle, ChunkCount)
1237   Если (Status != RMX_OK)
1239     Если (Status == RMX_NO_FREE_CHUNK)
1242       Если (!bHasAddedTrace)
1244         Вызывает UE_LOGF(LogRivermax, Warning, "No chunks ready to skip. Waiting")
1245         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(NoFreeChunk)
1246         Записывает в bHasAddedTrace значение true
1249     Иначе
1251       Вызывает ensure(false)
1252       Вызывает UE_LOGF(LogRivermax, Error, "Invalid error happened while trying to skip chunks. Status: %d.", Status)
1253       Вызывает Listener->OnStreamError()
1254       Вызывает Stop()
1233 Условие продолжения — (Status != RMX_OK && bIsActive)
```

<a id="sym-900203"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::SendFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1260 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::SendFrame()
```

AST · строки 1260–1339

```
1262 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SendFrame)
1263 Записывает в StreamData.LastSendStartTimeNanoSec значение RivermaxModule->GetRivermaxManager()->GetTime()
1265 Если (bTriggerRandomDelay)
1267   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutStream::RandomDelay)
1268   Записывает в bTriggerRandomDelay значение false
1269   Вызывает FPlatformProcess::SleepNoStats(CVarRivermaxOutputRandomDelay.GetValueOnRenderThread()/1000.)
1273 Вызывает CalculateFrameTimestamp()
1275 Объявляет — const uint32 MediaFrameNumber = Utils::TimestampToFrameNumber(CurrentFrame->MediaTimestamp, GetFrameRate());
1276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutSendingFrameTraceEvents[MediaFrameNumber % 10])
1278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[CurrentFrame->GetFrameCounter() % 10])
1279 Вызывает UE_LOGF(LogRivermax, VeryVerbose, "RmaxRX Sending frame number %u with timestamp %u.", MediaFrameNumber, CurrentFrame->MediaTimestamp)
1282 Вызывает Stats.ChunkCompletionTracker->PollAndReportCompletionOfTrackedChunks()
1284 Объявляет — ETimingIssueMode TriggerTimingIssue = static_cast<ETimingIssueMode>(CVarRivermaxOutputTriggerTimingIssue.GetValueOnAnyThread());
1286 Тело цикла — do
1288   Если (bIsActive)
1290     Вызывает GetNextChunk()
1293   Если (bIsActive && StreamMemory.bUseIntermediateBuffer && ((CurrentFrame->ChunkNumber % StreamMemory.ChunkSpacingBetweenMemcopies) == 0))
1295     Вызывает CopyFrameData(CurrentFrame, reinterpret_cast<uint8*>(CurrentFrame->FrameStartPtr))
1298   Если (bIsActive)
1300     Вызывает SetupRTPHeadersForChunk()
1303   Если (bIsActive)
1305     Если (!CurrentFrame->bCaughtTimingIssue)
1311       Объявляет — const bool bIsChunkOnTime = IsChunkOnTime();
1312       Записывает в CurrentFrame->bCaughtTimingIssue значение !bIsChunkOnTime
1314       Если ((TriggerTimingIssue == ETimingIssueMode::Immediate || TriggerTimingIssue == ETimingIssueMode::Delay) && (FPlatformTime::Seconds() > ScheduledTimeForArtificialTimingIssue && ScheduledTimeForArtificialTimingIssue > 0.0))
1318         Записывает в CurrentFrame->bCaughtTimingIssue значение true
1319         Записывает в ScheduledTimeForArtificialTimingIssue значение 0.0
1321       Иначе
1321         Если (TriggerTimingIssue == ETimingIssueMode::RandomContinuous && FMath::FRandRange(0., 1.) < .1)
1323           Записывает в CurrentFrame->bCaughtTimingIssue значение true
1327     Вызывает CommitNextChunks()
1331   Если (bIsActive)
1333     Обновляет Stats.TotalPacketSent операцией += с StreamMemory.PacketsPerChunk
1334     Операция — ++CurrentFrame->ChunkNumber
1286 Условие продолжения — (CurrentFrame->ChunkNumber < StreamMemory.ChunksPerFrameField && bIsActive)
1338 Операция — Stats.FramesSentCounter++
```

<a id="sym-900204"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetLastPresentedFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1341 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::GetLastPresentedFrame(FPresentedFrameInfo & OutFrameInfo) const
```

AST · строки 1341–1345

```
1343 Объявляет — FScopeLock Lock(&PresentedFrameCS);
1344 Записывает в OutFrameInfo значение LastPresentedFrame
```

<a id="sym-900205"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CompleteCurrentFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1347 · function

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CompleteCurrentFrame(bool bReleaseFrame)
```

AST · строки 1347–1363

```
1349 Если (ensure(CurrentFrame))
1352   Объявляет — FScopeLock Lock(&PresentedFrameCS);
1353   Записывает в LastPresentedFrame.PresentedFrameBoundaryNumber значение StreamData.LastAlignmentPointFrameNumber
1354   Записывает в LastPresentedFrame.RenderedFrameNumber значение CurrentFrame->GetFrameCounter()
1358   Если (bReleaseFrame)
1360     Вызывает CurrentFrame.Reset()
```

<a id="sym-900206"></a>

## UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::MarkChunkForTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1365 · function

```
void UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::MarkChunkForTracking(const FString & ChunkId,const rmx_output_media_chunk_handle & ChunkMarkedForCompletion,uint64 FrameScheduledTimeNanosec,uint64 DeltaTimePerChunkNs,uint32 ChunkNumber)
```

AST · строки 1365–1393

```
1367 Если (!bIsActive)
1369   Завершает вызов без значения
1372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxChunkCompletionTracker::MarkChunkForTracking)
1375 Объявляет — constexpr double ChunkCompletionMargin = 1.1;
1376 Объявляет — const uint64 ExpectedChunkCompletionTime = FrameScheduledTimeNanosec + ((ChunkNumber + 1) * DeltaTimePerChunkNs) + static_cast<uint64>(static_cast<double>(DeltaTimePerChunkNs) * ChunkCompletionMargin);
1378 Объявляет — FTrackedChunkInfo TrackedChunk;
1379 Записывает в TrackedChunk.GeneratedToken значение GetTypeHash(ChunkId)
1380 Записывает в TrackedChunk.HumanReadableString значение ChunkId
1381 Записывает в TrackedChunk.ChunkHandle значение ChunkMarkedForCompletion
1382 Записывает в TrackedChunk.FrameScheduledTimeNs значение FrameScheduledTimeNanosec
1383 Записывает в TrackedChunk.ExpectedCompletionTime значение ExpectedChunkCompletionTime
1385 Объявляет — rmx_status Status = CachedAPI->rmx_output_media_mark_chunk_for_tracking(&TrackedChunk.ChunkHandle, TrackedChunk.GeneratedToken);
1387 Вызывает check(Status == RMX_OK)
1390 Вызывает check(!TrackedChunksIds.Contains(ChunkId))
1391 Вызывает TrackedChunksIds.Add(ChunkId)
1392 Вызывает TrackedChunks.Add(MoveTemp(TrackedChunk))
```

<a id="sym-900207"></a>

## UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::PollAndReportCompletionOfTrackedChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.cpp, строка 1395 · function

```
void UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::PollAndReportCompletionOfTrackedChunks()
```

AST · строки 1395–1463

```
1397 Если (!bIsActive || TrackedChunks.Num() == 0)
1399   Завершает вызов без значения
1402 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxChunkCompletionTracker::PollAndReportCompletionOfTrackedChunks)
1404 Объявляет — rmx_status Status = RMX_OK;
1406 Перебор — for (const FTrackedChunkInfo& TrackedChunk : TrackedChunks)
1408   Объявляет — const FString& HumanReadableString = TrackedChunk.HumanReadableString;
1409   Объявляет — const uint64& Token = TrackedChunk.GeneratedToken;
1410   Объявляет — const rmx_output_media_chunk_handle& ChunkHandle = TrackedChunk.ChunkHandle;
1411   Объявляет — const uint64& FrameScheduledTimeNs = TrackedChunk.FrameScheduledTimeNs;
1413   Объявляет — uint64 TimeStamp = 0, RecordedToken = 0;
1415   Тело цикла — do
1417     Записывает в Status значение CachedAPI->rmx_output_media_poll_for_completion(&ChunkHandle)
1418     Вызывает FPlatformProcess::SleepNoStats(0.f)
1415   Условие продолжения — (Status != RMX_OK)
1421   Объявляет — const rmx_output_chunk_completion* ChunkCompletion = CachedAPI->rmx_output_media_get_last_completion(&ChunkHandle);
1422   Если (!ChunkCompletion)
1424     Вызывает UE_LOGF(LogRivermax, Error, "ChunkCompletion is invalid. Rivermax stream is either shut down or chunk handle is invalid.")
1425     Переходит к следующей итерации — continue;
1427   Записывает в RecordedToken значение ((const rmx_output_chunk_completion_metadata*)(const void*)ChunkCompletion)->user_token
1428   Записывает в TimeStamp значение ((const rmx_output_chunk_completion_metadata*)(const void*)ChunkCompletion)->timestamp
1433   Вызывает checkf(Token == RecordedToken, TEXT("Chunk was transferred out of order."))
1436   Вызывает checkf(LastTimeStamp < TimeStamp, TEXT("Chunk was transferred out of order."))
1440   Объявляет — int64 TimeDeltaAlignmentPoint = (static_cast<int64>(TimeStamp) - static_cast<int64>(FrameScheduledTimeNs))/1000;
1441   Объявляет — int64 TimeDeltaExpectedChunkCompletionTime = (static_cast<int64>(TimeStamp) - static_cast<int64>(TrackedChunk.ExpectedCompletionTime)) / 1000;
1443   Вызывает UE_LOGF(LogRivermax, VeryVerbose, "Chunk \"%ls\" was completed with timestamp: %llu nanoseconds, which is %lld microseconds away from the expected alignment point.\n" "The chunk is %lld microseconds away from the predicted chunk completion time." , *HumanReadableString, TimeStamp, TimeDeltaAlignmentPoint, TimeDeltaExpectedChunkCompletionTime)
1447   Если (TimeDeltaAlignmentPoint < 0)
1449     Вызывает UE_LOGF(LogRivermax, Error, "Chunk \"%ls\" was completed %lld microseconds before the first packet was expected to be on the wire. ", *HumanReadableString, FMath::Abs(TimeDeltaAlignmentPoint))
1453   Если (TimeStamp > TrackedChunk.ExpectedCompletionTime)
1455     Вызывает UE_LOGF(LogRivermax, Verbose, "Chunk \"%ls\" was completed %lld microseconds after it was expected to be completed. ", *HumanReadableString, FMath::Abs(TimeDeltaExpectedChunkCompletionTime))
1458   Записывает в LastTimeStamp значение TimeStamp
1461 Вызывает TrackedChunks.Empty()
1462 Вызывает TrackedChunksIds.Empty()
```

<a id="sym-900208"></a>

## UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::FRivermaxChunkCompletionTracker

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 121 · function

```
UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::FRivermaxChunkCompletionTracker(const RIVERMAX_API_FUNCTION_LIST * InCachedAPI,bool bInIsActive)
```

AST · строки 121–125

```
122 Инициализирует — : bIsActive(bInIsActive) , CachedAPI(InCachedAPI)
124 Пустое тело функции.
```

<a id="sym-900209"></a>

## UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::MarkChunkForTracking

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 139 · prototype

```
void UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::MarkChunkForTracking(const FString & ChunkId,const rmx_output_media_chunk_handle & ChunkMarkedForCompletion,uint64 NextScheduleTimeNanosec,uint64 DeltaTimePerChunkNs,uint32 ChunkNumber)
```

[Разбор связанной реализации](symbols-0901.md#sym-900206)

Комментарий исходника

```
Adds a chunk to the list of tracked chunks. 
ChunkId is a string used for human identification.
ChunkMarkedForCompletion is Rivermax internal handle.
NextScheduleTimeNanosec is the time when the first packet of the frame is supposed to be on the wire.
DeltaTimePerChunk is predicted inter-chunk completion time based on frame rate and number of chunks (FrameRate/NumberOfChunks). In Nanosecs
ChunkNumber is the sequential number of the chunk in the frame.

Notes: If you mark chunk for tracking keep in mind that last chunk is completed at TRoffset from the next alignment point due to how it is setup in Rivermax. 
In ideal case scenario the last chunk will complete when the next alignment point starts, so if CVarRivermaxOutputCommitChunksOffsetPercent is used 
the chunk completion polling will eliminate the commit offset by waiting until the next alignment point.
```

<a id="sym-900210"></a>

## UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::PollAndReportCompletionOfTrackedChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 147 · prototype

```
void UE::RivermaxCore::Private::FRivermaxChunkCompletionTracker::PollAndReportCompletionOfTrackedChunks()
```

[Разбор связанной реализации](symbols-0901.md#sym-900207)

Комментарий исходника

```
Processes all chunks that are marked for completion and outputs.
Should be called at the end of the frame.
Logs the time when chunks were completed (put on the wire) and delta between when the 
first packet is supposed to be on the wire and all packets in the first chunk were actually on the wire.
```

<a id="sym-900211"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::FRivermaxOutStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 303 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutStream::FRivermaxOutStream(const TArray<char> & SDPDescription)
```

[Разбор связанной реализации](symbols-0901.md#sym-900157)

<a id="sym-900212"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::~FRivermaxOutStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 304 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutStream::~FRivermaxOutStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900158)

<a id="sym-900213"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 309 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::Initialize(const FRivermaxOutputOptions & Options,IRivermaxOutputStreamListener & InListener)
```

[Разбор связанной реализации](symbols-0901.md#sym-900159)

Комментарий исходника

```
~ Begin IRivermaxOutputStream interface
```

<a id="sym-900214"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Uninitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 310 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Uninitialize()
```

[Разбор связанной реализации](symbols-0901.md#sym-900160)

<a id="sym-900215"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 312 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsGPUDirectSupported() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900186)

<a id="sym-900216"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 313 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::ReserveFrame(uint64 FrameCounter) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900189)

<a id="sym-900217"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetLastPresentedFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 314 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::GetLastPresentedFrame(FPresentedFrameInfo & OutFrameInfo) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900204)

<a id="sym-900218"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Process_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 317 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Process_AnyThread()
```

[Разбор связанной реализации](symbols-0901.md#sym-900168)

<a id="sym-900219"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Init

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 320 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::Init()
```

[Разбор связанной реализации](symbols-0901.md#sym-900167)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-900220"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Run

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 321 · prototype

```
uint32 UE::RivermaxCore::Private::FRivermaxOutStream::Run()
```

[Разбор связанной реализации](symbols-0901.md#sym-900170)

<a id="sym-900221"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Stop

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 322 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Stop()
```

[Разбор связанной реализации](symbols-0901.md#sym-900171)

<a id="sym-900222"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::Exit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 323 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::Exit()
```

[Разбор связанной реализации](symbols-0901.md#sym-900172)

<a id="sym-900223"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamMemoryConfig

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 329 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamMemoryConfig()
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900224"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::InitializeNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 332 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::InitializeNextFrame(const TSharedPtr<FRivermaxOutputFrame> & NextFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900161)

Комментарий исходника

```
Resets NextFrame to be ready to send it out
```

<a id="sym-900225"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 335 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsFrameAvailableToSend()
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900226"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetNextChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 338 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::GetNextChunk()
```

[Разбор связанной реализации](symbols-0901.md#sym-900165)

Комментарий исходника

```
Query rivermax library for the next chunk to work with
```

<a id="sym-900227"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::SetupRTPHeadersForChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 341 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::SetupRTPHeadersForChunk()
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900228"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CopyFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 344 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::CopyFrameData(const TSharedPtr<FRivermaxOutputFrame> & SourceFrame,uint8 * DestinationBase)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900229"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CommitNextChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 347 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CommitNextChunks()
```

[Разбор связанной реализации](symbols-0901.md#sym-900166)

Комментарий исходника

```
Commits chunk to rivermax so they are scheduled to be sent
```

<a id="sym-900230"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 350 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame()
```

[Разбор связанной реализации](symbols-0901.md#sym-900173)

Комментарий исходника

```
Fetches next frame to send and prepares it for sending
```

<a id="sym-900231"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetNextFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 353 · prototype

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FRivermaxOutStream::GetNextFrameToSend(bool bWait=false)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900232"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_FrameCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 356 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_FrameCreation()
```

[Разбор связанной реализации](symbols-0901.md#sym-900174)

Комментарий исходника

```
Returns next frame to send for frame creation alignment
```

<a id="sym-900233"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_AlignmentPoint

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 359 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PrepareNextFrame_AlignmentPoint()
```

[Разбор связанной реализации](symbols-0901.md#sym-900175)

Комментарий исходника

```
Returns next frame to send for alignement point method. Can return nullptr
```

<a id="sym-900234"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::SetupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 362 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::SetupFrameManagement()
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900235"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CleanupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 365 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CleanupFrameManagement()
```

[Разбор связанной реализации](symbols-0901.md#sym-900176)

Комментарий исходника

```
Clean up frames
```

<a id="sym-900236"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::DestroyStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 368 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::DestroyStream()
```

[Разбор связанной реализации](symbols-0901.md#sym-900162)

Комментарий исходника

```
Destroys rivermax stream. Will wait until it's ready to be destroyed
```

<a id="sym-900237"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CompleteCurrentFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 371 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CompleteCurrentFrame(bool bReleaseFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900205)

Комментарий исходника

```
When a frame has been sent (after frame interval), we update last presented frame tracking and optionally release it in the presentation queue
```

<a id="sym-900238"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::WaitForNextRound

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 374 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::WaitForNextRound()
```

[Разбор связанной реализации](symbols-0901.md#sym-900164)

Комментарий исходника

```
Waits for the next point in time to send out a new frame. Returns true if it exited earlier with the next frame ready to be processed
```

<a id="sym-900239"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::PreprocessNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 377 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::PreprocessNextFrame()
```

[Разбор связанной реализации](symbols-0901.md#sym-900169)

Комментарий исходника

```
Uses time before next frame interval to copy data from next ready frame to intermediate buffer
```

<a id="sym-900240"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamTimingSettings

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 380 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::InitializeStreamTimingSettings()
```

[Разбор связанной реализации](symbols-0901.md#sym-900177)

Комментарий исходника

```
Initializes timing setup for this stream. TRO, frame interval etc...
```

<a id="sym-900241"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetFrameRate

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 383 · prototype

```
const FFrameRate & UE::RivermaxCore::Private::FRivermaxOutStream::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900179)

Комментарий исходника

```
Get frame rate according to the SDP file.
```

<a id="sym-900242"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 388 · prototype

```
const FString & UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamAddress() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900180)

Комментарий исходника

```
Get stream address according to the SDP file.
```

<a id="sym-900243"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetInterfaceAddress

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 391 · prototype

```
const FString & UE::RivermaxCore::Private::FRivermaxOutStream::GetInterfaceAddress() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900181)

Комментарий исходника

```
Get Interface Address (Physical Port address).
```

<a id="sym-900244"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetPort

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 394 · prototype

```
uint32 UE::RivermaxCore::Private::FRivermaxOutStream::GetPort() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900182)

Комментарий исходника

```
Get Port Number according to the SDP file.
```

<a id="sym-900245"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamIndexSDP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 397 · prototype

```
uint64 UE::RivermaxCore::Private::FRivermaxOutStream::GetStreamIndexSDP() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900183)

Комментарий исходника

```
Get Stream Index as it is ordered in the SDP file.
```

<a id="sym-900246"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 400 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::LogStreamDescriptionOnCreation() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900184)

Комментарий исходника

```
When stream creation is successful this should log all relevant information.
```

<a id="sym-900247"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_AlignementPoints

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 405 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_AlignementPoints(uint64 CurrentClockTimeNanosec,uint64 CurrentFrameNumber)
```

[Разбор связанной реализации](symbols-0901.md#sym-900187)

Комментарий исходника

```
Calculate next frame scheduling time for alignment points mode
```

<a id="sym-900248"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_FrameCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 408 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CalculateNextScheduleTime_FrameCreation(uint64 CurrentClockTimeNanosec,uint64 CurrentFrameNumber)
```

[Разбор связанной реализации](symbols-0901.md#sym-900188)

Комментарий исходника

```
Calculate next frame scheduling time for frame creation mode
```

<a id="sym-900249"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 411 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900195)

Комментарий исходника

```
Validates timing on every commit to see if we are respecting alignment
```

<a id="sym-900250"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_FrameCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 414 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_FrameCreation() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900196)

Комментарий исходника

```
Validates timing for frame creation alignment which always returns true.
```

<a id="sym-900251"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_AlignmentPoints

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 419 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutStream::IsChunkOnTime_AlignmentPoints() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900197)

Комментарий исходника

```
Validates timing to make sure chunk to be committed are on time. 
 Once a chunk is late, timings are at risk and next frame will be skipped
```

<a id="sym-900252"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::ShowStats

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 422 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::ShowStats()
```

[Разбор связанной реализации](symbols-0901.md#sym-900185)

Комментарий исходника

```
If enabled, print stats related to this stream
```

<a id="sym-900253"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnPreFrameReadyToBeSent

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 425 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnPreFrameReadyToBeSent()
```

[Разбор связанной реализации](symbols-0901.md#sym-900192)

Комментарий исходника

```
Used to notify the listener that a frame is ready to be enqueued for transmission
```

<a id="sym-900254"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeSent

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 428 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeSent()
```

[Разбор связанной реализации](symbols-0901.md#sym-900190)

Комментарий исходника

```
Used to detect when a frame is now ready to be sent
```

<a id="sym-900255"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeUsed

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 431 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameReadyToBeUsed()
```

[Разбор связанной реализации](symbols-0901.md#sym-900191)

Комментарий исходника

```
Used to know when a frame is ready to be used and receive new data
```

<a id="sym-900256"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameManagerCriticalError

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 434 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnFrameManagerCriticalError()
```

[Разбор связанной реализации](symbols-0901.md#sym-900193)

Комментарий исходника

```
Used to detect when the frame manager has caught a critical error
```

<a id="sym-900257"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CacheCVarValues

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 437 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CacheCVarValues()
```

[Разбор связанной реализации](symbols-0901.md#sym-900194)

Комментарий исходника

```
Used to cache cvars at initialization
```

<a id="sym-900258"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnMemoryChunksCopied

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 440 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnMemoryChunksCopied(const TSharedPtr<FBaseDataCopySideCar> & Sidecar)
```

[Разбор связанной реализации](symbols-0901.md#sym-900198)

Комментарий исходника

```
Called back when copy request was completed by allocator
```

<a id="sym-900259"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarRandomDelayChanged

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 443 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarRandomDelayChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0901.md#sym-900199)

Комментарий исходника

```
Called when delay request cvar has been changed
```

<a id="sym-900260"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarTriggerTimingIssueChanged

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 446 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::OnCVarTriggerTimingIssueChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0901.md#sym-900200)

Комментарий исходника

```
Called when Trigger Timing issue cvar value has been changed
```

<a id="sym-900261"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::CalculateFrameTimestamp

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 449 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::CalculateFrameTimestamp()
```

[Разбор связанной реализации](symbols-0901.md#sym-900201)

Комментарий исходника

```
Update frame's timestamp to be used when setting every RTP headers
```

<a id="sym-900262"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::SkipChunks

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 452 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::SkipChunks(uint64 ChunkCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900202)

Комментарий исходника

```
Tells Rivermax to skip a certain number of chunks in memory. Can be zero to just reset internals
```

<a id="sym-900263"></a>

## UE::RivermaxCore::Private::FRivermaxOutStream::SendFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutStream.h, строка 455 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutStream::SendFrame()
```

[Разбор связанной реализации](symbols-0901.md#sym-900203)

Комментарий исходника

```
Go through all chunks of current frame and commit them to Rivermax to send them at the next desired time
```

<a id="sym-900264"></a>

## UE::RivermaxCore::Private::FindPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 62 · function

```
bool UE::RivermaxCore::Private::FindPayloadSize(uint32 InBytesPerLine,const uint32 PixelGroupSize,uint16 & OutPayloadSize)
```

AST · строки 62–108

```
65 Объявляет — static constexpr uint32 MaxPayloadSize = 1420;
68 Объявляет — static constexpr uint32 MinPayloadSize = 600;
73 Объявляет — int32 TestPoint = InBytesPerLine / MaxPayloadSize;
74 Если (TestPoint == 0)
76   Если (InBytesPerLine > MinPayloadSize)
78     Если (InBytesPerLine % PixelGroupSize == 0)
80       Записывает в OutPayloadSize значение InBytesPerLine
81       Возвращает true
84   Возвращает false
87 Цикл с условием — while (true)
89   Объявляет — const int32 TestSize = InBytesPerLine / TestPoint;
90   Если (TestSize < MinPayloadSize)
92     Выходит из ближайшего цикла или switch — break;
95   Если (TestSize <= MaxPayloadSize)
97     Если ((TestSize % PixelGroupSize) == 0 && (InBytesPerLine % TestPoint) == 0)
99       Записывает в OutPayloadSize значение TestSize
100       Возвращает true
104   Операция — ++TestPoint
107 Возвращает false
```

<a id="sym-900265"></a>

## UE::RivermaxCore::Private::UpdateVideoRtpHeader

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 110 · function

```
void UE::RivermaxCore::Private::UpdateVideoRtpHeader(uint8 * OutVideoHeader,uint32 & OutPacketCounter,uint16 & OutSRDOffset,uint32 & OutLineNumber,uint32 InSequenceNumber,uint32 InTimeStamp,const FIntPoint & AlignedResolution,const FVideoFormatInfo & InFormatInfo,const FRivermaxOutputStreamMemory & InStreamMemory)
```

AST с фрагментами · строки 110–285

```
122 Объявляет — const uint8 MarkerBit = (OutPacketCounter + 1 == InStreamMemory.PacketsPerFrame);
123 Объявляет — constexpr uint8 PayloadType = 96;
125 Ветка препроцессора — #if RIVERMAX_USE_BIT_FIELDS
126   Объявляет — FVideoRTPHeader* VideoHeader = reinterpret_cast<FVideoRTPHeader*>(OutVideoHeader);
127   Записывает в *VideoHeader значение {}
128   Записывает в VideoHeader->RTPHeader значение {}
129   Записывает в VideoHeader->RTPHeader.Version значение 2
130   Записывает в VideoHeader->RTPHeader.PaddingBit значение 0
131   Записывает в VideoHeader->RTPHeader.ExtensionBit значение 0
132   Записывает в VideoHeader->RTPHeader.PayloadType значение PayloadType
134   Записывает в VideoHeader->RTPHeader.SequenceNumber значение ByteSwap((uint16)(InSequenceNumber & 0xFFFF))
135   Записывает в VideoHeader->RTPHeader.Timestamp значение ByteSwap(InTimeStamp)
136   Записывает в VideoHeader->RTPHeader.ExtendedSequenceNumber значение ByteSwap((uint16)((InSequenceNumber >> 16) & 0xFFFF))
139   Записывает в VideoHeader->RTPHeader.SynchronizationSource значение ByteSwap((uint32)FRawRTPHeader::VideoSynchronizationSource)
140   Записывает в VideoHeader->RTPHeader.MarkerBit значение MarkerBit
144 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
145   Объявляет — uint8 HeaderMemory[FVideoRTPHeader::TwoSRDSize];
146   Объявляет — FBigEndianHeaderPacker HeaderPacker(HeaderMemory, FVideoRTPHeader::TwoSRDSize, true);
147   Объявляет — constexpr uint8 Version = 2;
148   Вызывает HeaderPacker.AddField(Version, 2 RIVERMAX_DEBUG_FIELD_NAME("V"))
150   Объявляет — constexpr uint8 PaddingBit = 0;
151   Вызывает HeaderPacker.AddField(PaddingBit, 1 RIVERMAX_DEBUG_FIELD_NAME("P"))
153   Объявляет — constexpr uint8 ExtensionBit = 0;
154   Вызывает HeaderPacker.AddField(ExtensionBit, 1 RIVERMAX_DEBUG_FIELD_NAME("X"))
156   Объявляет — constexpr uint8 ContributingSourceCount = 0;
157   Вызывает HeaderPacker.AddField(ContributingSourceCount, 4 RIVERMAX_DEBUG_FIELD_NAME("CC"))
160   Вызывает HeaderPacker.AddField(MarkerBit, 1 RIVERMAX_DEBUG_FIELD_NAME("M"))
162   Вызывает HeaderPacker.AddField(PayloadType, 7 RIVERMAX_DEBUG_FIELD_NAME("PT"))
163   Вызывает HeaderPacker.AddField(InSequenceNumber & 0xFFFF, 16 RIVERMAX_DEBUG_FIELD_NAME("SEQ"))
164   Вызывает HeaderPacker.AddField(InTimeStamp, 32 RIVERMAX_DEBUG_FIELD_NAME("Timestamp"))
165   Вызывает HeaderPacker.AddField(FRawRTPHeader::VideoSynchronizationSource, 32 RIVERMAX_DEBUG_FIELD_NAME("SSRC"))
166   Вызывает HeaderPacker.AddField((InSequenceNumber >> 16) & 0xFFFF, 16 RIVERMAX_DEBUG_FIELD_NAME("Extended Sequence Number"))
170 Объявляет — const uint32 CurrentPayloadSize = InStreamMemory.PayloadSizes[OutPacketCounter];
172 Объявляет — const uint32 LineSizeOffset = ((OutSRDOffset / InFormatInfo.PixelGroupCoverage) * InFormatInfo.PixelGroupSize);
173 Объявляет — const uint32 LineSize = ((AlignedResolution.X / InFormatInfo.PixelGroupCoverage) * InFormatInfo.PixelGroupSize);
175 Объявляет — const uint16 SRD1Length = FMath::Min(LineSize - LineSizeOffset, CurrentPayloadSize);
176 Объявляет — const uint16 SRD1PixelCount = SRD1Length / InFormatInfo.PixelGroupSize * InFormatInfo.PixelGroupCoverage;
178 Объявляет — uint16 SRD2Length = (SRD1Length < CurrentPayloadSize) ? (CurrentPayloadSize - SRD1Length) : 0;
180 Вызывает ensureMsgf( ((uint32)SRD1Length + (uint32)SRD2Length) == CurrentPayloadSize, TEXT("SRD lengths must sum to payload size. SRD1=%u SRD2=%u Payload=%u Line=%u Offset=%u"), SRD1Length, SRD2Length, CurrentPayloadSize, OutLineNumber, OutSRDOffset )
185 Вызывает ensureMsgf( (SRD1Length % InFormatInfo.PixelGroupSize) == 0 && (SRD2Length % InFormatInfo.PixelGroupSize) == 0, TEXT("SRD lengths must be pixelgroup aligned. SRD1=%u SRD2=%u PixelGroupSize=%u"), SRD1Length, SRD2Length, InFormatInfo.PixelGroupSize )
191 Вызывает ensureMsgf( !(SRD2Length && OutLineNumber == ((uint32)AlignedResolution.Y - 1)), TEXT("Invalid packetization. Payload crosses past last line. SRD2=%u Line=%u Res=%dx%d Offset=%u Payload=%u"), SRD2Length, OutLineNumber, AlignedResolution.X, AlignedResolution.Y, OutSRDOffset, CurrentPayloadSize )
201 Объявляет — constexpr uint32 FieldIdentification = 0;
203 Ветка препроцессора — #if RIVERMAX_USE_BIT_FIELDS
204   Записывает в VideoHeader->SRD1.Length значение ByteSwap(SRD1Length)
205   Вызывает VideoHeader->SRD1.SetRowNumber(OutLineNumber)
206   Вызывает VideoHeader->SRD1.SetOffset(OutSRDOffset)
207   Записывает в VideoHeader->SRD1.ContinuationBit значение (SRD2Length > 0)
208   Записывает в VideoHeader->SRD1.FieldIdentification значение FieldIdentification
211 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
212   Вызывает HeaderPacker.AddField(SRD1Length, 16 RIVERMAX_DEBUG_FIELD_NAME("SRD Length"))
214   Вызывает HeaderPacker.AddField(FieldIdentification, 1 RIVERMAX_DEBUG_FIELD_NAME("F"))
215   Вызывает HeaderPacker.AddField(OutLineNumber, 15 RIVERMAX_DEBUG_FIELD_NAME("SRD Row Number"))
218   Объявляет — const uint32 C = SRD2Length > 0;
219   Вызывает HeaderPacker.AddField(C, 1 RIVERMAX_DEBUG_FIELD_NAME("C"))
220   Вызывает HeaderPacker.AddField(OutSRDOffset, 15 RIVERMAX_DEBUG_FIELD_NAME("SRD Offset"))
223 Обновляет OutSRDOffset операцией += с SRD1PixelCount
224 Если (OutSRDOffset >= AlignedResolution.X)
226   Записывает в OutSRDOffset значение 0
227   Операция — ++OutLineNumber
230 Если (SRD2Length > 0)
233   Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
234     Вызывает HeaderPacker.AddField(SRD2Length, 16 RIVERMAX_DEBUG_FIELD_NAME("SRD Length"))
235     Вызывает HeaderPacker.AddField(FieldIdentification, 1 RIVERMAX_DEBUG_FIELD_NAME("F"))
236     Вызывает HeaderPacker.AddField(OutLineNumber, 15 RIVERMAX_DEBUG_FIELD_NAME("SRD Row Number"))
239     Объявляет — const uint32 C2 = 0;
240     Вызывает HeaderPacker.AddField(C2, 1 RIVERMAX_DEBUG_FIELD_NAME("C"))
241     Вызывает HeaderPacker.AddField(OutSRDOffset, 15 RIVERMAX_DEBUG_FIELD_NAME("SRD Offset"))
244   Ветка препроцессора — #if RIVERMAX_USE_BIT_FIELDS
245     Записывает в VideoHeader->SRD2.Length значение ByteSwap(SRD2Length)
246     Вызывает VideoHeader->SRD2.SetRowNumber(OutLineNumber)
247     Вызывает VideoHeader->SRD2.SetOffset(OutSRDOffset)
248     Записывает в VideoHeader->SRD2.ContinuationBit значение 0
249     Записывает в VideoHeader->SRD2.FieldIdentification значение FieldIdentification
252   Объявляет — const uint16 SRD2PixelCount = SRD2Length / InFormatInfo.PixelGroupSize * InFormatInfo.PixelGroupCoverage;
253   Обновляет OutSRDOffset операцией += с SRD2PixelCount
254   Если (OutSRDOffset >= AlignedResolution.X)
256     Записывает в OutSRDOffset значение 0
257     Операция — ++OutLineNumber
261 Вызывает ensureMsgf( OutLineNumber <= (uint32)AlignedResolution.Y, TEXT("LineNumber overflow. Line=%u ResY=%d"), OutLineNumber, AlignedResolution.Y )
268 Ветка препроцессора — #if RIVERMAX_PACKET_DEBUG
269   Вызывает HeaderPacker.Finalize()
273 Ветка препроцессора — #if RIVERMAX_USE_BIT_FIELDS & RIVERMAX_PACKET_DEBUG
274   Объявляет — uint8* Ptr = (uint8*) VideoHeader;
275   Цикл — for (int64 Byte = 0; Byte < FVideoRTPHeader::TwoSRDSize; Byte++)
277     Вызывает check(Ptr[Byte] == HeaderMemory[Byte])
281 Ветка препроцессора — #if !RIVERMAX_USE_BIT_FIELDS & RIVERMAX_PACKET_DEBUG
283   Вызывает memcpy(OutVideoHeader, HeaderMemory, FVideoRTPHeader::TwoSRDSize)
```

<a id="sym-900266"></a>

## UE::RivermaxCore::Private::FindLinesPerChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 287 · function

```
uint32 UE::RivermaxCore::Private::FindLinesPerChunk(const FRivermaxOutputOptions & InOptions)
```

Возвращает результат CVarRivermaxOutputLinesPerChunk.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–293

```
292 Возвращает CVarRivermaxOutputLinesPerChunk.GetValueOnAnyThread()
```

<a id="sym-900267"></a>

## UE::RivermaxCore::Private::GetPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 295 · function

```
uint16 UE::RivermaxCore::Private::GetPayloadSize(ESamplingType SamplingType)
```

AST · строки 295–380

```
297 Объявляет — const FVideoFormatInfo FormatInfo = FStandardVideoFormat::GetVideoFormatInfo(SamplingType);
298 Объявляет — uint16 PayloadSize;
299 Выбор ветви — switch (SamplingType)
302   Ветка ESamplingType::YUV444_10bit
306   Ветка ESamplingType::RGB_10bit
308     Записывает в PayloadSize значение 1200
309     Выходит из ближайшего цикла или switch — break;
311   Ветка ESamplingType::YUV444_8bit
315   Ветка ESamplingType::RGB_8bit
317     Записывает в PayloadSize значение 1152
318     Выходит из ближайшего цикла или switch — break;
320   Ветка ESamplingType::YUV444_12bit
324   Ветка ESamplingType::RGB_12bit
326     Записывает в PayloadSize значение 1152
327     Выходит из ближайшего цикла или switch — break;
329   Ветка ESamplingType::YUV444_16bit
333   Ветка ESamplingType::YUV444_16bitFloat
337   Ветка ESamplingType::RGB_16bit
341   Ветка ESamplingType::RGB_16bitFloat
343     Записывает в PayloadSize значение 1152
344     Выходит из ближайшего цикла или switch — break;
346   Ветка ESamplingType::YUV422_8bit
348     Записывает в PayloadSize значение 1280
349     Выходит из ближайшего цикла или switch — break;
351   Ветка ESamplingType::YUV422_10bit
353     Записывает в PayloadSize значение 1200
354     Выходит из ближайшего цикла или switch — break;
356   Ветка ESamplingType::YUV422_12bit
358     Записывает в PayloadSize значение 1152
359     Выходит из ближайшего цикла или switch — break;
361   Ветка ESamplingType::YUV422_16bit
365   Ветка ESamplingType::YUV422_16bitFloat
367     Записывает в PayloadSize значение 1280
368     Выходит из ближайшего цикла или switch — break;
370   Ветка default
372     Вызывает checkNoEntry()
373     Записывает в PayloadSize значение 1200
374     Выходит из ближайшего цикла или switch — break;
378 Вызывает ensure(PayloadSize % FormatInfo.PixelGroupSize == 0)
379 Возвращает PayloadSize
```

<a id="sym-900268"></a>

## UE::RivermaxCore::Private::GetMaximizedPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 386 · function

```
uint16 UE::RivermaxCore::Private::GetMaximizedPayloadSize(ESamplingType SamplingType)
```

AST · строки 386–471

```
388 Объявляет — const FVideoFormatInfo FormatInfo = FStandardVideoFormat::GetVideoFormatInfo(SamplingType);
389 Объявляет — uint16 PayloadSize;
390 Выбор ветви — switch (SamplingType)
393   Ветка ESamplingType::YUV444_10bit
397   Ветка ESamplingType::RGB_10bit
399     Записывает в PayloadSize значение 1395
400     Выходит из ближайшего цикла или switch — break;
402   Ветка ESamplingType::YUV444_8bit
406   Ветка ESamplingType::RGB_8bit
408     Записывает в PayloadSize значение 1398
409     Выходит из ближайшего цикла или switch — break;
411   Ветка ESamplingType::YUV444_12bit
415   Ветка ESamplingType::RGB_12bit
417     Записывает в PayloadSize значение 1395
418     Выходит из ближайшего цикла или switch — break;
420   Ветка ESamplingType::YUV444_16bit
424   Ветка ESamplingType::YUV444_16bitFloat
428   Ветка ESamplingType::RGB_16bit
432   Ветка ESamplingType::RGB_16bitFloat
434     Записывает в PayloadSize значение 1398
435     Выходит из ближайшего цикла или switch — break;
437   Ветка ESamplingType::YUV422_8bit
439     Записывает в PayloadSize значение 1400
440     Выходит из ближайшего цикла или switch — break;
442   Ветка ESamplingType::YUV422_10bit
444     Записывает в PayloadSize значение 1400
445     Выходит из ближайшего цикла или switch — break;
447   Ветка ESamplingType::YUV422_12bit
449     Записывает в PayloadSize значение 1398
450     Выходит из ближайшего цикла или switch — break;
452   Ветка ESamplingType::YUV422_16bit
456   Ветка ESamplingType::YUV422_16bitFloat
458     Записывает в PayloadSize значение 1400
459     Выходит из ближайшего цикла или switch — break;
461   Ветка default
463     Вызывает checkNoEntry()
464     Записывает в PayloadSize значение 1200
465     Выходит из ближайшего цикла или switch — break;
469 Вызывает ensure(PayloadSize % FormatInfo.PixelGroupSize == 0)
470 Возвращает PayloadSize
```

<a id="sym-900269"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::FRivermaxOutputStreamVideo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 474 · function

```
UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::FRivermaxOutputStreamVideo(const TArray<char> & SDPDescription)
```

AST · строки 474–477

```
475 Инициализирует — : FRivermaxOutStream(SDPDescription)
476 Пустое тело функции.
```

<a id="sym-900270"></a>

## UE::RivermaxCore::Private::FRTPHeaderPrefiller::FRTPHeaderPrefiller

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 481 · function

```
UE::RivermaxCore::Private::FRTPHeaderPrefiller::FRTPHeaderPrefiller(FRivermaxOutputStreamVideo & InRmaxOutputStream)
```

AST · строки 481–486

```
482 Инициализирует — : Stream(InRmaxOutputStream)
484 Вызывает RunningSRDOffsetPerFrame.SetNumZeroed(Stream.Options.NumberOfBuffers)
485 Вызывает RunningLineNumberPerFrame.SetNumZeroed(Stream.Options.NumberOfBuffers)
```

<a id="sym-900271"></a>

## UE::RivermaxCore::Private::FRTPHeaderPrefiller::Update

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 488 · function

```
void UE::RivermaxCore::Private::FRTPHeaderPrefiller::Update(uint32 PacketIndex)
```

AST · строки 488–521

```
490 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
492 Объявляет — const int32 PacketCount = Stream.StreamMemory.ChunksPerFrameField * Stream.StreamMemory.PacketsPerChunk;
493 Объявляет — uint32 BufferIndex = 0;
494 Цикл — for (int32 MemblockIndex = 0; MemblockIndex < Stream.StreamMemory.RTPHeaders.Num(); ++MemblockIndex)
496   Цикл — for (uint32 FrameInBlockIndex = 0; FrameInBlockIndex < Stream.StreamMemory.FramesFieldPerMemoryBlock; ++FrameInBlockIndex)
498     Объявляет — uint16& SRDOffset = RunningSRDOffsetPerFrame[BufferIndex];
499     Объявляет — uint32& LineNumber = RunningLineNumberPerFrame[BufferIndex];
500     Объявляет — const uint32 HeaderIndex = PacketIndex + (FrameInBlockIndex * PacketCount);
501     Если (ensure(HeaderIndex < Stream.StreamMemory.PacketsPerMemoryBlock))
503       Объявляет — uint8* HeaderPtr = Stream.StreamMemory.RTPHeaders[MemblockIndex].Get() + HeaderIndex * Stream.StreamMemory.HeaderStrideSize;
505       Вызывает UpdateVideoRtpHeader( HeaderPtr, PacketIndex, SRDOffset, LineNumber, 0, //SequenceNumber 0, //Timestamp Stream.Options.GetStreamOptions<FRivermaxVideoOutputOptions>(Stream.StreamType)->AlignedResolution, Stream.FormatInfo, Stream.StreamMemory )
518     Операция — ++BufferIndex
```

<a id="sym-900272"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 529 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::PushFrame(TSharedPtr<IRivermaxOutputInfo> FrameInfo)
```

AST · строки 529–557

```
531 Если (!bIsActive)
533   Возвращает false
536 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutputStreamVideo::PushVideoFrame)
537 Объявляет — TSharedPtr<FRivermaxOutputInfoVideo> NewFrameInfo = StaticCastSharedPtr<FRivermaxOutputInfoVideo>(FrameInfo);
538 Записывает в NewFrameInfo->Stride значение GetRowSizeInBytes()
539 Записывает в NewFrameInfo->Height значение Options.GetStreamOptions<FRivermaxVideoOutputOptions>(StreamType)->AlignedResolution.Y
543 Объявляет — TSharedPtr<FRivermaxOutputFrame> ReservedFrame;
544 Если (!ReservedFrames.RemoveAndCopyValue(FrameInfo->FrameIdentifier, ReservedFrame))
546   Вызывает check(Options.FrameLockingMode != EFrameLockingMode::BlockOnReservation)
547   Записывает в ReservedFrame значение FrameManager->GetFreeFrame()
551 Если (ReservedFrame.IsValid())
553   Возвращает FrameManager->SetFrameData(NewFrameInfo, ReservedFrame)
556 Возвращает false
```

<a id="sym-900273"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::InitializeStreamMemoryConfig

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 559 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::InitializeStreamMemoryConfig()
```

AST · строки 559–825

```
561 Объявляет — using namespace UE::RivermaxCore::Private::Utils;
563 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> StreamOptions = Options.GetStreamOptions<FRivermaxVideoOutputOptions>(StreamType);
564 Записывает в FormatInfo значение FStandardVideoFormat::GetVideoFormatInfo(StreamOptions->PixelFormat)
567 Если (StreamOptions->AlignedResolution.X % FormatInfo.PixelGroupCoverage != 0)
569   Вызывает UE_LOGF(LogRivermax, Warning, "Can't create Rivermax Output Stream. Aligned horizontal resolution of %d doesn't align with pixel group coverage of %d.", StreamOptions->AlignedResolution.X, FormatInfo.PixelGroupCoverage)
570   Возвращает false
573 Объявляет — const SIZE_T BytesPerRow = GetRowSizeInBytes();
574 Объявляет — const SIZE_T FrameSize = BytesPerRow * StreamOptions->AlignedResolution.Y;
576 Если (FrameSize == 0)
578   Вызывает UE_LOGF(LogRivermax, Warning, "Can't create Rivermax Output Stream. Frame size of 0 is invalid. Verify resolution.")
579   Возвращает false
585 Объявляет — const bool bFoundPayload = FindPayloadSize(BytesPerRow, FormatInfo.PixelGroupSize, StreamMemory.PayloadSize);
586 Если (bFoundPayload == false)
589   Если (CVarRivermaxOutputEnableMultiSRD.GetValueOnAnyThread() >= 1)
591     Вызывает UE_LOGF(LogRivermax, Log, "Due to resolution %dx%d, row data will be sent over multiple packets with varied sizes.", StreamOptions->AlignedResolution.X, StreamOptions->AlignedResolution.Y)
592     Если (CVarRivermaxOutputMaximizePacketSize.GetValueOnAnyThread() >= 1)
594       Записывает в StreamMemory.PayloadSize значение GetMaximizedPayloadSize(FormatInfo.Sampling)
596     Иначе
598       Записывает в StreamMemory.PayloadSize значение GetPayloadSize(FormatInfo.Sampling)
601   Иначе
603     Вызывает UE_LOGF(LogRivermax, Warning, "Could not find payload size for desired resolution %dx%d for desired pixel format." "If the intention is to use non standard resolutions, users might want to enable multi-srd support via Rivermax.Output.EnableMultiSRD.", StreamOptions->AlignedResolution.X, StreamOptions->AlignedResolution.Y)
605     Возвращает false
610 Объявляет — const uint32 PixelCount = StreamOptions->AlignedResolution.X * StreamOptions->AlignedResolution.Y;
611 Объявляет — const uint64 FrameSizeInBytes = PixelCount / FormatInfo.PixelGroupCoverage * FormatInfo.PixelGroupSize;
614 Вызывает ensureMsgf( (FrameSizeInBytes % FormatInfo.PixelGroupSize) == 0, TEXT("FrameSizeInBytes (%llu) must be pixel-group aligned (PixelGroupSize=%u). Res=%dx%d Sampling=%s"), FrameSizeInBytes, FormatInfo.PixelGroupSize, StreamOptions->AlignedResolution.X, StreamOptions->AlignedResolution.Y, LexToString(FormatInfo.Sampling) )
624 Записывает в StreamMemory.PixelGroupPerPacket значение StreamMemory.PayloadSize / FormatInfo.PixelGroupSize
625 Записывает в StreamMemory.PixelsPerPacket значение StreamMemory.PixelGroupPerPacket * FormatInfo.PixelGroupCoverage
628 Записывает в StreamMemory.PacketsPerFrame значение FMath::CeilToInt32((float)PixelCount / StreamMemory.PixelsPerPacket)
631 Записывает в StreamMemory.PacketsInLine значение FMath::CeilToInt32((float)StreamMemory.PacketsPerFrame / StreamOptions->AlignedResolution.Y)
633 Записывает в StreamMemory.LinesInChunk значение FindLinesPerChunk(Options)
634 Записывает в StreamMemory.PacketsPerChunk значение StreamMemory.LinesInChunk * StreamMemory.PacketsInLine
635 Записывает в StreamMemory.FramesFieldPerMemoryBlock значение CachedCVars.bUseSingleMemblock ? Options.NumberOfBuffers : 1
640 Записывает в StreamMemory.ChunksPerFrameField значение FMath::CeilToInt32((float)StreamMemory.PacketsPerFrame / StreamMemory.PacketsPerChunk)
641 Объявляет — const uint64 RealPacketsPerFrame = StreamMemory.ChunksPerFrameField * StreamMemory.PacketsPerChunk;
642 Записывает в StreamMemory.PacketsPerMemoryBlock значение RealPacketsPerFrame * StreamMemory.FramesFieldPerMemoryBlock
643 Записывает в StreamMemory.ChunksPerMemoryBlock значение StreamMemory.FramesFieldPerMemoryBlock * StreamMemory.ChunksPerFrameField
644 Записывает в StreamMemory.MemoryBlockCount значение Options.NumberOfBuffers / StreamMemory.FramesFieldPerMemoryBlock
647 Вызывает StreamMemory.RTPHeaders.SetNumZeroed(StreamMemory.MemoryBlockCount)
648 Вызывает StreamMemory.PayloadSizes.SetNumZeroed(StreamMemory.PacketsPerMemoryBlock)
649 Вызывает StreamMemory.HeaderSizes.SetNumZeroed(StreamMemory.PacketsPerMemoryBlock)
652 Записывает в StreamMemory.HeaderStrideSize значение FVideoRTPHeader::TwoSRDSize
654 Если (!SetupFrameManagement())
656   Возвращает false
659 Объявляет — FRTPHeaderPrefiller RTPFiller(*this);
663 Объявляет — TArray<TSharedPtr<UE::RivermaxCore::Private::FRivermaxOutputFrame>> ProcessedFrames;
665 Вызывает StreamMemory.MemoryBlocks.SetNumZeroed(StreamMemory.MemoryBlockCount)
666 Вызывает CachedAPI->rmx_output_media_init_mem_blocks(StreamMemory.MemoryBlocks.GetData(), StreamMemory.MemoryBlockCount)
667 Цикл — for (uint32 BlockIndex = 0; BlockIndex < StreamMemory.MemoryBlockCount; ++BlockIndex)
669   Объявляет — rmx_output_media_mem_block& Block = StreamMemory.MemoryBlocks[BlockIndex];
670   Вызывает CachedAPI->rmx_output_media_set_chunk_count(&Block, StreamMemory.ChunksPerMemoryBlock)
673   Объявляет — constexpr uint8 SubBlockCount = 2;
674   Вызывает CachedAPI->rmx_output_media_set_sub_block_count(&Block, SubBlockCount)
677   Вызывает CachedAPI->rmx_output_media_set_packet_layout(&Block, StreamMemory.HeaderBlockID, StreamMemory.HeaderSizes.GetData())
680   Вызывает CachedAPI->rmx_output_media_set_packet_layout(&Block, StreamMemory.DataBlockID, StreamMemory.PayloadSizes.GetData())
682   Объявляет — rmx_mem_multi_key_region* DataMemory;
683   Записывает в DataMemory значение CachedAPI->rmx_output_media_get_dup_sub_block(&Block, StreamMemory.DataBlockID)
684   Если (DataMemory == nullptr)
686     Вызывает UE_LOGF(LogRivermax, Warning, "Faild to get payload memory block. Output stream won't be created.")
687     Возвращает false
691   Если (StreamMemory.bUseIntermediateBuffer)
693     Записывает в DataMemory->addr значение Allocator->GetFrameAddress(BlockIndex)
695   Иначе
697     Объявляет — TSharedPtr<UE::RivermaxCore::Private::FRivermaxOutputFrame> ProcessedFrame = FrameManager->GetFreeFrame();
698     Записывает в DataMemory->addr значение ProcessedFrame->Buffer
699     Вызывает ProcessedFrames.Add(ProcessedFrame)
702   Записывает в DataMemory->length значение StreamMemory.ChunksPerFrameField * StreamMemory.PacketsPerChunk * StreamMemory.PayloadSize
704   Объявляет — constexpr rmx_mkey_id InvalidKey = ((rmx_mkey_id)(-1L));
705   Записывает в DataMemory->mkey[0] значение InvalidKey
706   Записывает в DataMemory->mkey[1] значение InvalidKey
709   Объявляет — rmx_mem_multi_key_region* HeaderMemory;
710   Записывает в HeaderMemory значение CachedAPI->rmx_output_media_get_dup_sub_block(&Block, StreamMemory.HeaderBlockID)
711   Если (HeaderMemory == nullptr)
713     Вызывает UE_LOGF(LogRivermax, Warning, "Failed to get header memory block. Output stream won't be created.")
714     Возвращает false
716   Записывает в StreamMemory.RTPHeaders[BlockIndex] значение MakeShareable( (uint8*)FMemory::MallocZeroed(StreamMemory.PacketsPerMemoryBlock * StreamMemory.HeaderStrideSize), [](uint8* Ptr) { FMemory::Free(Ptr); } )
720   Записывает в HeaderMemory->addr значение StreamMemory.RTPHeaders[BlockIndex].Get()
721   Записывает в HeaderMemory->length значение StreamMemory.HeaderStrideSize
722   Записывает в HeaderMemory->mkey[0] значение InvalidKey
723   Записывает в HeaderMemory->mkey[1] значение InvalidKey
726 Объявляет — uint64 ProcessedBytes = 0;
727 Объявляет — uint32 LineSize = 0;
729 Объявляет — const uint32 BytesPerRowU32 = (uint32)BytesPerRow;
731 Цикл — for (uint32 PacketIndex = 0; PacketIndex < RealPacketsPerFrame; ++PacketIndex)
733   Объявляет — uint32 HeaderSize = 0;
734   Объявляет — uint32 ThisPayloadSize = 0;
736   Если (ProcessedBytes < FrameSizeInBytes)
739     Записывает в ThisPayloadSize значение StreamMemory.PayloadSize
740     Если ((ProcessedBytes + ThisPayloadSize) > FrameSizeInBytes)
742       Записывает в ThisPayloadSize значение (uint32)(FrameSizeInBytes - ProcessedBytes)
746     Вызывает ensureMsgf( (ThisPayloadSize % FormatInfo.PixelGroupSize) == 0, TEXT("Payload size (%u) must be pixel-group aligned (PixelGroupSize=%u). Packet=%u ProcessedBytes=%llu FrameSizeInBytes=%llu"), ThisPayloadSize, FormatInfo.PixelGroupSize, PacketIndex, ProcessedBytes, FrameSizeInBytes )
757     Объявляет — const uint32 RemainingInLine = BytesPerRowU32 - LineSize;
759     Если (ThisPayloadSize <= RemainingInLine)
761       Записывает в HeaderSize значение FVideoRTPHeader::OneSRDSize
763       Обновляет LineSize операцией += с ThisPayloadSize
764       Если (LineSize == BytesPerRowU32)
766         Записывает в LineSize значение 0
769     Иначе
771       Записывает в HeaderSize значение FVideoRTPHeader::TwoSRDSize
773       Объявляет — const uint32 Spill = ThisPayloadSize - RemainingInLine;
774       Записывает в LineSize значение Spill
777       Если (LineSize > BytesPerRowU32)
779         Вызывает UE_LOGF(LogRivermax, Warning, "Unsupported resolution/payload: packet crosses more than 2 lines (needs >2 SRD). Res=%dx%d Spill=%u BytesPerRow=%u Payload=%u", StreamOptions->AlignedResolution.X, StreamOptions->AlignedResolution.Y, LineSize, BytesPerRowU32, ThisPayloadSize)
782         Возвращает false
786   Иначе
789     Записывает в HeaderSize значение 0
790     Записывает в ThisPayloadSize значение 0
794   Цикл — for (uint32 BufferIndex = 0; BufferIndex < StreamMemory.FramesFieldPerMemoryBlock; ++BufferIndex)
796     Записывает в StreamMemory.HeaderSizes[PacketIndex + (BufferIndex * RealPacketsPerFrame)] значение HeaderSize
797     Записывает в StreamMemory.PayloadSizes[PacketIndex + (BufferIndex * RealPacketsPerFrame)] значение ThisPayloadSize
800   Если (CachedCVars.bPrefillRTPHeaders && HeaderSize > 0)
802     Вызывает RTPFiller.Update(PacketIndex)
805   Обновляет ProcessedBytes операцией += с ThisPayloadSize
809 Если (StreamMemory.bUseIntermediateBuffer)
811   Записывает в StreamMemory.FrameMemorySliceCount значение FMath::Clamp(CVarRivermaxOutputMaxFrameMemorySliceCount.GetValueOnAnyThread(), 1, 100)
812   Записывает в StreamMemory.ChunkSpacingBetweenMemcopies значение FMath::Clamp(CVarRivermaxOutputMemcopyChunkSpacing.GetValueOnAnyThread(), 1, 20)
814   Объявляет — const uint32 ChunkRequired = StreamMemory.ChunkSpacingBetweenMemcopies * StreamMemory.FrameMemorySliceCount;
815   Если (ChunkRequired > 0 && ChunkRequired > StreamMemory.ChunksPerFrameField)
819     Объявляет — const double Ratio = StreamMemory.ChunksPerFrameField / (double)ChunkRequired;
820     Обновляет StreamMemory.FrameMemorySliceCount операцией *= с Ratio
824 Возвращает true
```

<a id="sym-900274"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::InitializeStreamMemoryConfig::__anon586c0c2e0102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 718 · function

```
UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::InitializeStreamMemoryConfig::__anon586c0c2e0102(uint8* Ptr)
```

Лямбда AST · строки 718–718

```
718 Захват лямбды — []
718 Вызывает FMemory::Free(Ptr)
```

<a id="sym-900275"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 827 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::IsFrameAvailableToSend()
```

Возвращает результат FrameManager->IsFrameAvailableToSend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает FrameManager->IsFrameAvailableToSend()
```

<a id="sym-900276"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CopyFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 832 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CopyFrameData(const TSharedPtr<FRivermaxOutputFrame> & SourceFrame,uint8 * DestinationBase)
```

AST · строки 832–873

```
835 Объявляет — const SIZE_T FrameSize = GetRowSizeInBytes() * Options.GetStreamOptions<FRivermaxVideoOutputOptions>(StreamType)->AlignedResolution.Y;
836 Если (ensure(FrameSize > 0))
838   Объявляет — const SIZE_T BlockSize = 1 + ((FrameSize - 1) / StreamMemory.FrameMemorySliceCount);
839   Объявляет — const SIZE_T MaxSize = FrameSize - SourceFrame->Offset;
840   Объявляет — const SIZE_T CopySize = FMath::Min(BlockSize, MaxSize);
843   Если (CopySize > 0)
845     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopyFrameData)
846     Объявляет — const SIZE_T PacketsToCopy = CopySize / StreamMemory.PayloadSize;
847     Объявляет — const SIZE_T PacketOffset = SourceFrame->ChunkNumber * StreamMemory.PacketsPerChunk;
848     Объявляет — const uint64 PacketDeltaTime = (StreamData.FrameFieldTimeIntervalNs - TransmitOffsetNanosec) / StreamMemory.PacketsPerFrame;
850     Объявляет — FCopyArgs Args;
851     Объявляет — uint8* SourceStart = reinterpret_cast<uint8*>(SourceFrame->Buffer);
852     Объявляет — uint8* DestinationStart = DestinationBase;
853     Записывает в Args.SourceMemory значение SourceStart + SourceFrame->Offset
854     Записывает в Args.DestinationMemory значение DestinationStart + SourceFrame->Offset
855     Записывает в Args.SizeToCopy значение CopySize
858     Обновляет SourceFrame->Offset операцией += с CopySize
860     Вызывает Allocator->CopyData(Args)
862     Возвращает true
865 Иначе
867   Вызывает UE_LOGF(LogRivermax, Error, "Invalid frame size detected while stream was active. Shutting down.")
868   Вызывает Listener->OnStreamError()
869   Вызывает Stop()
872 Возвращает false
```

<a id="sym-900277"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 875 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupFrameManagement()
```

AST с фрагментами · строки 875–972

```
877 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxOutputStreamVideo::SetupFrameManagement)
879 Записывает в FrameManager значение MakeUnique<FFrameManager>()
880 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = Options.GetStreamOptions<FRivermaxVideoOutputOptions>(StreamType);
883 Объявляет — bool bTryGPUDirect = RivermaxModule->GetRivermaxManager()->IsGPUDirectOutputSupported() && VideoOptions->bUseGPUDirect;
884 Если (bTryGPUDirect)
886   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
887   Если (RHIType != ERHIInterfaceType::D3D12)
889     Вызывает UE_LOGF(LogRivermax, Warning, "Can't initialize output to use GPUDirect. RHI is %d but only Dx12 is supported at the moment.", EnumToUnderlyingType(RHIType))
890     Записывает в bTryGPUDirect значение false
896 Объявляет — const bool bAlignEachFrameMemory = !CachedCVars.bUseSingleMemblock;
897 Объявляет — FFrameManagerSetupArgs FrameManagerArgs;
898 Записывает в FrameManagerArgs.Resolution значение VideoOptions->AlignedResolution
899 Записывает в FrameManagerArgs.bTryGPUAllocation значение bTryGPUDirect
900 Записывает в FrameManagerArgs.NumberOfFrames значение Options.NumberOfBuffers
901 Записывает в FrameManagerArgs.Stride значение GetRowSizeInBytes()
902 Записывает в FrameManagerArgs.FrameDesiredSize значение StreamMemory.ChunksPerFrameField * StreamMemory.PacketsPerChunk * StreamMemory.PayloadSize
903 Записывает в FrameManagerArgs.bAlignEachFrameAlloc значение bAlignEachFrameMemory
904 Записывает в FrameManagerArgs.OnFreeFrameDelegate значение FOnFrameReadyDelegate::CreateRaw(this, &FRivermaxOutputStreamVideo::OnFrameReadyToBeUsed)
905 Записывает в FrameManagerArgs.OnPreFrameReadyDelegate значение FOnFrameReadyDelegate::CreateRaw(this, &FRivermaxOutputStreamVideo::OnPreFrameReadyToBeSent)
906 Записывает в FrameManagerArgs.OnFrameReadyDelegate значение FOnFrameReadyDelegate::CreateRaw(this, &FRivermaxOutputStreamVideo::OnFrameReadyToBeSent)
907 Записывает в FrameManagerArgs.OnCriticalErrorDelegate значение FOnCriticalErrorDelegate::CreateRaw(this, &FRivermaxOutputStreamVideo::OnFrameManagerCriticalError)
908 Объявляет — const EFrameMemoryLocation FrameLocation = FrameManager->Initialize(FrameManagerArgs);
909 Записывает в bUseGPUDirect значение FrameLocation == EFrameMemoryLocation::GPU
913 Объявляет — const bool bHasAllocatedFrames = (FrameLocation != EFrameMemoryLocation::None);
914 Если (bHasAllocatedFrames && Options.AlignmentMode == ERivermaxAlignmentMode::AlignmentPoint && CVarRivermaxOutputEnableIntermediateBuffer.GetValueOnAnyThread())
917   Объявляет — FOnFrameDataCopiedDelegate OnDataCopiedDelegate = FOnFrameDataCopiedDelegate::CreateRaw(this, &FRivermaxOutputStreamVideo::OnMemoryChunksCopied);
919   Объявляет — const int32 DesiredSize = FrameManagerArgs.FrameDesiredSize * StreamMemory.FramesFieldPerMemoryBlock;
920   Ветка препроцессора — #if PLATFORM_WINDOWS
921     Если (bUseGPUDirect)
923       Записывает в Allocator значение MakeUnique<FGPUAllocator>(DesiredSize, OnDataCopiedDelegate)
925     Фрагмент с неоднозначным синтаксисом — else
928   Записывает в Allocator значение MakeUnique<FSystemAllocator>(DesiredSize, OnDataCopiedDelegate)
931   Если (!Allocator->Allocate(StreamMemory.MemoryBlockCount, bAlignEachFrameMemory))
933     Возвращает false
936   Записывает в StreamMemory.bUseIntermediateBuffer значение true
940 Вызывает StreamMemory.BufferAddresses.Reserve(Options.NumberOfBuffers)
941 Если (StreamMemory.bUseIntermediateBuffer)
943   Вызывает check(Allocator)
945   Цикл — for (uint32 MemblockIndex = 0; MemblockIndex < StreamMemory.MemoryBlockCount; ++MemblockIndex)
947     Объявляет — uint8* BaseAddress = static_cast<uint8*>(Allocator->GetFrameAddress(MemblockIndex));
948     Цикл — for (uint32 FrameIndex = 0; FrameIndex < StreamMemory.FramesFieldPerMemoryBlock; ++FrameIndex)
950       Объявляет — uint8* FrameAddress = BaseAddress + (FrameIndex * FrameManagerArgs.FrameDesiredSize);
951       Вызывает StreamMemory.BufferAddresses.Add(FrameAddress)
955 Иначе
959   Объявляет — TArray<TSharedPtr<UE::RivermaxCore::Private::FRivermaxOutputFrame>> ProcessedFrames;
962   Цикл — for (int32 BufferIndex = 0; BufferIndex < Options.NumberOfBuffers; ++BufferIndex)
964     Объявляет — TSharedPtr<UE::RivermaxCore::Private::FRivermaxOutputFrame> Frame = FrameManager->GetFreeFrame();
965     Вызывает StreamMemory.BufferAddresses.Add(Frame->Buffer)
966     Вызывает ProcessedFrames.Add(Frame)
969 Вызывает check(StreamMemory.BufferAddresses.Num() == Options.NumberOfBuffers)
971 Возвращает FrameLocation != EFrameMemoryLocation::None
```

<a id="sym-900278"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CleanupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 974 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CleanupFrameManagement()
```

AST · строки 974–988

```
976 Если (FrameManager)
978   Вызывает FrameManager->Cleanup()
979   Вызывает FrameManager.Reset()
982 Если (Allocator)
984   Вызывает Allocator->Deallocate()
985   Вызывает Allocator.Reset()
987 Вызывает FRivermaxOutStream::CleanupFrameManagement()
```

<a id="sym-900279"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetRowSizeInBytes

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 990 · function

```
SIZE_T UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetRowSizeInBytes() const
```

AST · строки 990–995

```
992 Вызывает check(FormatInfo.PixelGroupCoverage != 0)
993 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = StaticCastSharedPtr<FRivermaxVideoOutputOptions>(Options.StreamOptions[(uint8)StreamType]);
994 Возвращает (VideoOptions->AlignedResolution.X / FormatInfo.PixelGroupCoverage) * FormatInfo.PixelGroupSize
```

<a id="sym-900280"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupRTPHeadersForChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 997 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupRTPHeadersForChunk()
```

AST с фрагментами · строки 997–1048

```
999 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::SetupRTPHeadersForChunk)
1000 Объявляет — uint8* FirstHeaderPtr = reinterpret_cast<uint8*>(CurrentFrame->HeaderPtr);
1001 Вызывает check(FirstHeaderPtr)
1003 Цикл — for (uint32 PacketIndex = 0; PacketIndex < StreamMemory.PacketsPerChunk && CurrentFrame->PacketCounter < StreamMemory.PacketsPerFrame; ++PacketIndex)
1005   Объявляет — using namespace UE::RivermaxCore::Private::Utils;
1007   Объявляет — uint8* DataRawPtr = FirstHeaderPtr + PacketIndex * StreamMemory.HeaderStrideSize;
1011   Если (CachedCVars.bPrefillRTPHeaders)
1013     Ветка препроцессора — #if RIVERMAX_USE_BIT_FIELDS
1014       Объявляет — FVideoRTPHeader* HeaderRawPtr = reinterpret_cast<FVideoRTPHeader*>(DataRawPtr);
1015       Записывает в HeaderRawPtr->RTPHeader.SequenceNumber значение ByteSwap((uint16)(StreamData.SequenceNumber & 0xFFFF))
1016       Записывает в HeaderRawPtr->RTPHeader.Timestamp значение ByteSwap(CurrentFrame->MediaTimestamp)
1017       Записывает в HeaderRawPtr->RTPHeader.ExtendedSequenceNumber значение ByteSwap((uint16)((StreamData.SequenceNumber >> 16) & 0xFFFF))
1018       Ветка препроцессора — #else
1019         Объявляет — FBigEndianHeaderPacker HeaderPacker(DataRawPtr, FVideoRTPHeader::TwoSRDSize, false /*bClearExisting*/);
1020         Вызывает HeaderPacker.Finalize()
1021         Вызывает HeaderPacker.UpdateField((StreamData.SequenceNumber & 0xFFFF), 16, 16 RIVERMAX_DEBUG_FIELD_NAME("SEQ"))
1022         Вызывает HeaderPacker.UpdateField(CurrentFrame->MediaTimestamp, 32, 32 RIVERMAX_DEBUG_FIELD_NAME("Timestamp"))
1023         Вызывает HeaderPacker.UpdateField((StreamData.SequenceNumber >> 16) & 0xFFFF, 16, 96 RIVERMAX_DEBUG_FIELD_NAME("Extended Sequence Number"))
1026   Иначе
1028     Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = StaticCastSharedPtr<FRivermaxVideoOutputOptions>(Options.StreamOptions[(uint8)StreamType]);
1029     Вызывает UpdateVideoRtpHeader( DataRawPtr, CurrentFrame->PacketCounter, CurrentFrame->SRDOffset, CurrentFrame->LineNumber, StreamData.SequenceNumber, CurrentFrame->MediaTimestamp, VideoOptions->AlignedResolution, FormatInfo, StreamMemory )
1042   Операция — ++StreamData.SequenceNumber
1043   Операция — ++CurrentFrame->PacketCounter
```

<a id="sym-900281"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 1050 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::LogStreamDescriptionOnCreation() const
```

AST · строки 1050–1069

```
1052 Вызывает FRivermaxOutStream::LogStreamDescriptionOnCreation()
1054 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = StaticCastSharedPtr<FRivermaxVideoOutputOptions>(Options.StreamOptions[(uint8)StreamType]);
1056 Объявляет — TStringBuilder<512> StreamDescription;
1057 Если (bUseGPUDirect)
1059   Вызывает StreamDescription.Appendf(TEXT("Using GPUDirect."))
1062 Вызывает StreamDescription.Appendf(TEXT("Settings: Resolution = %dx%d, "), VideoOptions->AlignedResolution.X, VideoOptions->AlignedResolution.Y)
1063 Вызывает StreamDescription.Appendf(TEXT("FrameRate = %s, "), *VideoOptions->FrameRate.ToPrettyText().ToString())
1064 Вызывает StreamDescription.Appendf(TEXT("Pixel format = %s, "), LexToString(VideoOptions->PixelFormat))
1065 Вызывает StreamDescription.Appendf(TEXT("Alignment = %s, "), LexToString(Options.AlignmentMode))
1066 Вызывает StreamDescription.Appendf(TEXT("Framelocking = %s."), LexToString(Options.FrameLockingMode))
1068 Вызывает UE_LOGF(LogRivermax, Display, "%ls", *FString(StreamDescription))
```

<a id="sym-900282"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 1071 · function

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::ReserveFrame(uint64 FrameCounter) const
```

AST · строки 1071–1097

```
1073 Если (!bIsActive)
1075   Возвращает false
1079 Объявляет — TSharedPtr<FRivermaxOutputFrame> ReservedFrame = FrameManager->GetFreeFrame();
1080 Если (!ReservedFrame.IsValid() && Options.FrameLockingMode == EFrameLockingMode::BlockOnReservation)
1082   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::WaitForAvailableFrame)
1083   Цикл с условием — while (!ReservedFrame && bIsActive)
1085     Вызывает FrameAvailableSignal->Wait()
1086     Записывает в ReservedFrame значение FrameManager->GetFreeFrame()
1090 Если (ReservedFrame.IsValid() && bIsActive)
1092   Вызывает ReservedFrame->SetFrameCounter(FrameCounter)
1093   Вызывает ReservedFrames.Add(FrameCounter, ReservedFrame)
1096 Возвращает ReservedFrame.IsValid()
```

<a id="sym-900283"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetNextFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 1099 · function

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetNextFrameToSend(bool bWait)
```

AST · строки 1099–1112

```
1101 Объявляет — TSharedPtr<FRivermaxOutputFrame> NextFrameToSend = FrameManager->DequeueFrameToSend();
1103 Если (bWait)
1105   Цикл с условием — while (!NextFrameToSend.IsValid() && bIsActive)
1107     Вызывает FrameReadyToSendSignal->Wait()
1108     Записывает в NextFrameToSend значение FrameManager->DequeueFrameToSend()
1111 Возвращает NextFrameToSend
```

<a id="sym-900284"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CompleteCurrentFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.cpp, строка 1114 · function

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CompleteCurrentFrame(bool bReleaseFrame)
```

AST · строки 1114–1123

```
1116 Вызывает FRivermaxOutStream::CompleteCurrentFrame(bReleaseFrame)
1119 Если (bReleaseFrame)
1121   Вызывает FrameManager->FrameSentEvent()
```

<a id="sym-900285"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::FRivermaxOutputStreamVideo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 29 · prototype

```
UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::FRivermaxOutputStreamVideo(const TArray<char> & SDPDescription)
```

[Разбор связанной реализации](symbols-0901.md#sym-900269)

<a id="sym-900286"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 34 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::PushFrame(TSharedPtr<IRivermaxOutputInfo> FrameInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900272)

Комментарий исходника

```
~ Begin IRivermaxOutputStream interface
```

<a id="sym-900287"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 35 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::ReserveFrame(uint64 FrameIdentifier) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900282)

<a id="sym-900288"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::IsFrameAvailableToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 41 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::IsFrameAvailableToSend()
```

[Разбор связанной реализации](symbols-0901.md#sym-900275)

Комментарий исходника

```
~ Begin FRivermaxOutStream interface
```

<a id="sym-900289"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::InitializeStreamMemoryConfig

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 42 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::InitializeStreamMemoryConfig()
```

[Разбор связанной реализации](symbols-0901.md#sym-900273)

<a id="sym-900290"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CopyFrameData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 43 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CopyFrameData(const TSharedPtr<FRivermaxOutputFrame> & SourceFrame,uint8 * DestinationBase)
```

[Разбор связанной реализации](symbols-0901.md#sym-900276)

<a id="sym-900291"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 44 · prototype

```
bool UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupFrameManagement()
```

[Разбор связанной реализации](symbols-0901.md#sym-900277)

<a id="sym-900292"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupRTPHeadersForChunk

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 45 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::SetupRTPHeadersForChunk()
```

[Разбор связанной реализации](symbols-0901.md#sym-900280)

<a id="sym-900293"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CleanupFrameManagement

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 46 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CleanupFrameManagement()
```

[Разбор связанной реализации](symbols-0901.md#sym-900278)

<a id="sym-900294"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CompleteCurrentFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 47 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::CompleteCurrentFrame(bool bReleaseFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900284)

<a id="sym-900295"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::LogStreamDescriptionOnCreation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 48 · prototype

```
void UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::LogStreamDescriptionOnCreation() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900281)

<a id="sym-900296"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetNextFrameToSend

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 49 · prototype

```
TSharedPtr<FRivermaxOutputFrame> UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetNextFrameToSend(bool bWait=false)
```

[Разбор связанной реализации](symbols-0901.md#sym-900283)

<a id="sym-900297"></a>

## UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetRowSizeInBytes

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Streams/RivermaxOutVideoStream.h, строка 55 · prototype

```
SIZE_T UE::RivermaxCore::Private::FRivermaxOutputStreamVideo::GetRowSizeInBytes() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900279)

Комментарий исходника

```
Get row stride for the current stream configuration
```

<a id="sym-900298"></a>

## FPTPTest::RunTest

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Tests/PTPTest.cpp, строка 27 · function

```
bool FPTPTest::RunTest(const FString & Parameters)
```

AST · строки 27–103

```
29 Объявляет — TArray<FTestData> TestPoints;
33 Вызывает TestPoints.Add({ FFrameRate(24,1), 0, 0, 41666667 })
34 Вызывает TestPoints.Add({ FFrameRate(24,1), 42000000, 1, 83333334 })
35 Вызывает TestPoints.Add({ FFrameRate(24,1), 1671408000000000000, 40113792000, 1671408000041666667 })
36 Вызывает TestPoints.Add({ FFrameRate(24,1), 1671408000041666666, 40113792000, 1671408000041666667 })
37 Вызывает TestPoints.Add({ FFrameRate(24,1), 1671408000041666667, 40113792001, 1671408000083333334 })
38 Вызывает TestPoints.Add({ FFrameRate(24,1), 1671408000083333334, 40113792002, 1671408000125000000 })
39 Вызывает TestPoints.Add({ FFrameRate(24,1), 1671408000020000000, 40113792000, 1671408000041666667 })
40 Вызывает TestPoints.Add({ FFrameRate(24,1), 1671408000040000000, 40113792000, 1671408000041666667 })
41 Вызывает TestPoints.Add({ FFrameRate(24,1), 1673079658458541667, 40153911803, 1673079658500000000 })
42 Вызывает TestPoints.Add({ FFrameRate(24,1), 4099680000000000000, 98392320000, 4099680000041666667 })
43 Вызывает TestPoints.Add({ FFrameRate(24,1), 4099680000041666667, 98392320001, 4099680000083333334 })
45 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 0, 0, 41708334 })
46 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 42000000, 1, 83416667 })
47 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408000000000, 40113792000, 1673079408041708334 })
48 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408020000000, 40113792000, 1673079408041708334 })
49 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408040000000, 40113792000, 1673079408041708334 })
50 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408041708334, 40113792001, 1673079408083416667 })
51 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408083416667, 40113792002, 1673079408125125000 })
52 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408125124999, 40113792002, 1673079408125125000 })
53 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408125125000, 40113792003, 1673079408166833334 })
54 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408166833334, 40113792004, 1673079408208541667 })
55 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408208541667, 40113792005, 1673079408250250000 })
56 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408250249998, 40113792005, 1673079408250250000 })
57 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408250250000, 40113792006, 1673079408291958334 })
58 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408291958334, 40113792007, 1673079408333666667 })
59 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 1673079408333666667, 40113792008, 1673079408375375000 })
60 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 4099680000000000000, 98294025974, 4099680000040625000 })
61 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 4099680000040625000, 98294025975, 4099680000082333334 })
62 Вызывает TestPoints.Add({ FFrameRate(24000,1001), 4099680000082333334, 98294025976, 4099680000124041667 })
64 Вызывает TestPoints.Add({ FFrameRate(60,1), 0, 0, 16666667 })
65 Вызывает TestPoints.Add({ FFrameRate(60,1), 26666666, 1, 33333334 })
66 Вызывает TestPoints.Add({ FFrameRate(60,1), 2674252800000000000, 160455168000, 2674252800016666667 })
67 Вызывает TestPoints.Add({ FFrameRate(60,1), 2674252800008000000, 160455168000, 2674252800016666667 })
68 Вызывает TestPoints.Add({ FFrameRate(60,1), 2674252800010000000, 160455168000, 2674252800016666667 })
69 Вызывает TestPoints.Add({ FFrameRate(60,1), 1673079658458541667, 100384779507, 1673079658466666667 })
70 Вызывает TestPoints.Add({ FFrameRate(60,1), 1673079658466666667, 100384779508, 1673079658483333334 })
71 Вызывает TestPoints.Add({ FFrameRate(60,1), 4099680000000000000, 245980800000, 4099680000016666667 })
72 Вызывает TestPoints.Add({ FFrameRate(60,1), 4099680000016666666, 245980800000, 4099680000016666667 })
73 Вызывает TestPoints.Add({ FFrameRate(60,1), 4099680000016666667, 245980800001, 4099680000033333334 })
75 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 0, 0, 16683334 })
76 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 26666666, 1, 33366667 })
77 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 2674252800000000000, 160294873126, 2674252800002116667 })
78 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 2674252800008000000, 160294873127, 2674252800018800000 })
79 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 2674252800010000000, 160294873127, 2674252800018800000 })
80 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 1673079658458541667, 100284495012, 1673079658466883334 })
81 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 1673079658466883334, 100284495013, 1673079658483566667 })
82 Вызывает TestPoints.Add({ FFrameRate(60000,1001), 4099680000000000000, 245735064935, 4099680000015600000 })
85 Объявляет — const auto AlignmentTestFunc = [this](const FTestData& InTestPoint) { const uint64 FoundFrameNumber = UE::RivermaxCore::GetFrameNumber(InTestPoint.TimeNanosec, InTestPoint.Rate); const FString FrameNumberError = FString::Printf(TEXT("Frame rate %s: Error calculating frame number for time %llu."), *InTestPoint.Rate.ToPrettyText().ToString(), InTestPoint.TimeNanosec); const FString AlignmentPointError = FString::Printf(TEXT("Frame rate %s: Error calculating next alignment point for time %llu."), *InTestPoint.Rate.ToPrettyText().ToString(), InTestPoint.TimeNanosec); TestEqual(*FrameNumberError, FoundFrameNumber, InTestPoint.ExpectedFrameNumber); const uint64 NextAlignmentPointNanosec = UE::RivermaxCore::GetNextAlignmentPoint(InTestPoint.TimeNanosec, InTestPoint.Rate); TestEqual(*AlignmentPointError, NextAlignmentPointNanosec, InTestPoint.ExpectedAlignmentPointNanosec); return true; };
97 Перебор — for (const FTestData& TestPoint : TestPoints)
99   Вызывает AlignmentTestFunc(TestPoint)
102 Возвращает true
```

<a id="sym-900299"></a>

## FPTPTest::RunTest::__anonf80880cd0102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Private/Tests/PTPTest.cpp, строка 86 · function

```
FPTPTest::RunTest::__anonf80880cd0102(const FTestData& InTestPoint)
```

Лямбда AST · строки 86–95

```
85 Захват лямбды — [this]
87 Объявляет — const uint64 FoundFrameNumber = UE::RivermaxCore::GetFrameNumber(InTestPoint.TimeNanosec, InTestPoint.Rate);
88 Объявляет — const FString FrameNumberError = FString::Printf(TEXT("Frame rate %s: Error calculating frame number for time %llu."), *InTestPoint.Rate.ToPrettyText().ToString(), InTestPoint.TimeNanosec);
89 Объявляет — const FString AlignmentPointError = FString::Printf(TEXT("Frame rate %s: Error calculating next alignment point for time %llu."), *InTestPoint.Rate.ToPrettyText().ToString(), InTestPoint.TimeNanosec);
90 Вызывает TestEqual(*FrameNumberError, FoundFrameNumber, InTestPoint.ExpectedFrameNumber)
91 Объявляет — const uint64 NextAlignmentPointNanosec = UE::RivermaxCore::GetNextAlignmentPoint(InTestPoint.TimeNanosec, InTestPoint.Rate);
92 Вызывает TestEqual(*AlignmentPointError, NextAlignmentPointNanosec, InTestPoint.ExpectedAlignmentPointNanosec)
94 Возвращает true
```

<a id="sym-900300"></a>

## UE::RivermaxCore::IRivermaxBoundaryMonitor::~IRivermaxBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxBoundaryMonitor.h, строка 20 · prototype

```
UE::RivermaxCore::IRivermaxBoundaryMonitor::~IRivermaxBoundaryMonitor()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-900301"></a>

## UE::RivermaxCore::IRivermaxBoundaryMonitor::EnableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxBoundaryMonitor.h, строка 23 · prototype

```
void UE::RivermaxCore::IRivermaxBoundaryMonitor::EnableMonitoring(bool bEnable)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900302"></a>

## UE::RivermaxCore::IRivermaxBoundaryMonitor::StartMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxBoundaryMonitor.h, строка 26 · prototype

```
FGuid UE::RivermaxCore::IRivermaxBoundaryMonitor::StartMonitoring(const FFrameRate & FrameRate)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900303"></a>

## UE::RivermaxCore::IRivermaxBoundaryMonitor::StopMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxBoundaryMonitor.h, строка 29 · prototype

```
void UE::RivermaxCore::IRivermaxBoundaryMonitor::StopMonitoring(const FGuid & Requester,const FFrameRate & FrameRate)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900304"></a>

## IRivermaxCoreModule::Get

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 27 · function

```
IRivermaxCoreModule & IRivermaxCoreModule::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked<IRivermaxCoreModule>("RivermaxCore")
```

<a id="sym-900305"></a>

## IRivermaxCoreModule::IsAvailable

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 32 · function

```
bool IRivermaxCoreModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("RivermaxCore")
```

<a id="sym-900306"></a>

## IRivermaxCoreModule::CreateInputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 38 · function

```
TUniquePtr<UE::RivermaxCore::IRivermaxInputStream> IRivermaxCoreModule::CreateInputStream()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 38–38

```
38 Возвращает nullptr
```

<a id="sym-900307"></a>

## IRivermaxCoreModule::CreateOutputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 41 · function

```
TUniquePtr<UE::RivermaxCore::IRivermaxOutputStream> IRivermaxCoreModule::CreateOutputStream()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-900308"></a>

## IRivermaxCoreModule::CreateInputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 44 · prototype

```
TUniquePtr<UE::RivermaxCore::IRivermaxInputStream> IRivermaxCoreModule::CreateInputStream(UE::RivermaxCore::ERivermaxStreamType,const TArray<char> & InSDPDescription)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900309"></a>

## IRivermaxCoreModule::CreateOutputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 47 · prototype

```
TUniquePtr<UE::RivermaxCore::IRivermaxOutputStream> IRivermaxCoreModule::CreateOutputStream(UE::RivermaxCore::ERivermaxStreamType,const TArray<char> & InSDPDescription)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900310"></a>

## IRivermaxCoreModule::GetRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 50 · prototype

```
TSharedPtr<UE::RivermaxCore::IRivermaxManager> IRivermaxCoreModule::GetRivermaxManager()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900311"></a>

## IRivermaxCoreModule::GetRivermaxBoundaryMonitor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxCoreModule.h, строка 53 · prototype

```
UE::RivermaxCore::IRivermaxBoundaryMonitor & IRivermaxCoreModule::GetRivermaxBoundaryMonitor()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900312"></a>

## UE::RivermaxCore::IRivermaxSample::~IRivermaxSample

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 77 · function

```
UE::RivermaxCore::IRivermaxSample::~IRivermaxSample()
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-900313"></a>

## UE::RivermaxCore::IRivermaxSample::SetReceptionState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 126 · function

```
void UE::RivermaxCore::IRivermaxSample::SetReceptionState(ESampleState State)
```

AST · строки 126–130

```
128 Объявляет — FScopeLock Lock(&StateChangeCriticalSecion);
129 Записывает в SampleState значение State
```

<a id="sym-900314"></a>

## UE::RivermaxCore::IRivermaxSample::GetReceptionState

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 135 · function

```
ESampleState UE::RivermaxCore::IRivermaxSample::GetReceptionState()
```

AST · строки 135–139

```
137 Объявляет — FScopeLock Lock(&StateChangeCriticalSecion);
138 Возвращает SampleState
```

<a id="sym-900315"></a>

## UE::RivermaxCore::IRivermaxVideoSample::GetGPUBuffer

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 160 · prototype

```
TRefCountPtr<FRDGPooledBuffer> UE::RivermaxCore::IRivermaxVideoSample::GetGPUBuffer() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900316"></a>

## UE::RivermaxCore::IRivermaxVideoSample::GetVideoBufferRawPtr

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 163 · prototype

```
uint8 * UE::RivermaxCore::IRivermaxVideoSample::GetVideoBufferRawPtr(uint32 VideoBufferSize)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900317"></a>

## UE::RivermaxCore::IRivermaxAncSample::SetAncData

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 172 · prototype

```
void UE::RivermaxCore::IRivermaxAncSample::SetAncData(uint16 DID,uint16 SDID,const TArray<uint16> & UDWs)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900318"></a>

## UE::RivermaxCore::IRivermaxAncSample::GetDID

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 173 · prototype

```
uint16 UE::RivermaxCore::IRivermaxAncSample::GetDID() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900319"></a>

## UE::RivermaxCore::IRivermaxAncSample::GetSDID

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 174 · prototype

```
uint16 UE::RivermaxCore::IRivermaxAncSample::GetSDID() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900320"></a>

## UE::RivermaxCore::IRivermaxAncSample::GetUserDataWords

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 175 · prototype

```
const TArray<uint16> & UE::RivermaxCore::IRivermaxAncSample::GetUserDataWords() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900321"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 196 · prototype

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnInitializationCompleted(const FRivermaxInputInitializationResult & Result)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900322"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 199 · prototype

```
TSharedPtr<IRivermaxVideoSample> UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFrameRequested(const FRivermaxInputVideoFrameDescriptor & FrameInfo)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900323"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 202 · prototype

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFrameReceived(TSharedPtr<IRivermaxVideoSample> InReceivedVideoFrame)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900324"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 205 · function

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFrameReceptionError(TSharedPtr<IRivermaxVideoSample> InVideoFrameSample)
```

Границы Ctags · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-900325"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 208 · prototype

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnStreamError()
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900326"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFormatChanged

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 211 · prototype

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnVideoFormatChanged(const FRivermaxInputVideoFormatChangedInfo & NewFormatInfo)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900327"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnAncFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 214 · function

```
TSharedPtr<IRivermaxAncSample> UE::RivermaxCore::IRivermaxInputStreamListener::OnAncFrameRequested(const FRivermaxInputAncFrameDescriptor & FrameInfo)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 214–217

```
216 Возвращает nullptr
```

<a id="sym-900328"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnAncFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 220 · function

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnAncFrameReceived(TSharedPtr<IRivermaxAncSample> InReceivedAncFrame)
```

AST · строки 220–222

```
221 Пустое тело функции.
```

<a id="sym-900329"></a>

## UE::RivermaxCore::IRivermaxInputStreamListener::OnAncFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 225 · function

```
void UE::RivermaxCore::IRivermaxInputStreamListener::OnAncFrameReceptionError()
```

AST · строки 225–227

```
226 Пустое тело функции.
```

<a id="sym-900330"></a>

## UE::RivermaxCore::IRivermaxInputStream::~IRivermaxInputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 236 · prototype

```
UE::RivermaxCore::IRivermaxInputStream::~IRivermaxInputStream()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-900331"></a>

## UE::RivermaxCore::IRivermaxInputStream::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 239 · prototype

```
bool UE::RivermaxCore::IRivermaxInputStream::Initialize(const FRivermaxInputStreamOptions & InOptions,IRivermaxInputStreamListener & InListener)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900332"></a>

## UE::RivermaxCore::IRivermaxInputStream::Uninitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxInputStream.h, строка 240 · prototype

```
void UE::RivermaxCore::IRivermaxInputStream::Uninitialize()
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900333"></a>

## UE::RivermaxCore::IRivermaxManager::~IRivermaxManager

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 32 · prototype

```
UE::RivermaxCore::IRivermaxManager::~IRivermaxManager()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-900334"></a>

## UE::RivermaxCore::IRivermaxManager::IsManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 37 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::IsManagerInitialized() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900335"></a>

## UE::RivermaxCore::IRivermaxManager::IsLibraryInitialized

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 40 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::IsLibraryInitialized() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900336"></a>

## UE::RivermaxCore::IRivermaxManager::ValidateLibraryIsLoaded

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 43 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::ValidateLibraryIsLoaded() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900337"></a>

## UE::RivermaxCore::IRivermaxManager::GetApi

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 46 · prototype

```
const Private::RIVERMAX_API_FUNCTION_LIST * UE::RivermaxCore::IRivermaxManager::GetApi() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900338"></a>

## UE::RivermaxCore::IRivermaxManager::OnPostRivermaxManagerInit

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 49 · prototype

```
FOnPostRivermaxManagerInit & UE::RivermaxCore::IRivermaxManager::OnPostRivermaxManagerInit()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900339"></a>

## UE::RivermaxCore::IRivermaxManager::GetTime

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 56 · prototype

```
uint64 UE::RivermaxCore::IRivermaxManager::GetTime() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900340"></a>

## UE::RivermaxCore::IRivermaxManager::GetTimeSource

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 59 · prototype

```
ERivermaxTimeSource UE::RivermaxCore::IRivermaxManager::GetTimeSource() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900341"></a>

## UE::RivermaxCore::IRivermaxManager::GetDevices

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 62 · prototype

```
TConstArrayView<FRivermaxDeviceInfo> UE::RivermaxCore::IRivermaxManager::GetDevices() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900342"></a>

## UE::RivermaxCore::IRivermaxManager::GetMatchingDevice

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 65 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::GetMatchingDevice(const FString & InSourceIP,FString & OutDeviceIP) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900343"></a>

## UE::RivermaxCore::IRivermaxManager::IsValidIP

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 68 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::IsValidIP(const FString & InSourceIP) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900344"></a>

## UE::RivermaxCore::IRivermaxManager::IsGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 71 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::IsGPUDirectSupported() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900345"></a>

## UE::RivermaxCore::IRivermaxManager::IsGPUDirectInputSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 74 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::IsGPUDirectInputSupported() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900346"></a>

## UE::RivermaxCore::IRivermaxManager::IsGPUDirectOutputSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 77 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::IsGPUDirectOutputSupported() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900347"></a>

## UE::RivermaxCore::IRivermaxManager::EnableDynamicHeaderSupport

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 80 · prototype

```
bool UE::RivermaxCore::IRivermaxManager::EnableDynamicHeaderSupport(const FString & Interface)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900348"></a>

## UE::RivermaxCore::IRivermaxManager::DisableDynamicHeaderSupport

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxManager.h, строка 83 · prototype

```
void UE::RivermaxCore::IRivermaxManager::DisableDynamicHeaderSupport(const FString & Interface)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900349"></a>

## UE::RivermaxCore::IRivermaxOutputInfo::~IRivermaxOutputInfo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 27 · function

```
UE::RivermaxCore::IRivermaxOutputInfo::~IRivermaxOutputInfo()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-900350"></a>

## UE::RivermaxCore::IRivermaxOutputStreamListener::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 74 · prototype

```
void UE::RivermaxCore::IRivermaxOutputStreamListener::OnInitializationCompleted(bool bHasSucceed)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900351"></a>

## UE::RivermaxCore::IRivermaxOutputStreamListener::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 77 · prototype

```
void UE::RivermaxCore::IRivermaxOutputStreamListener::OnStreamError()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900352"></a>

## UE::RivermaxCore::IRivermaxOutputStreamListener::OnPreFrameEnqueue

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 80 · prototype

```
void UE::RivermaxCore::IRivermaxOutputStreamListener::OnPreFrameEnqueue()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900353"></a>

## UE::RivermaxCore::IRivermaxOutputStream::~IRivermaxOutputStream

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 86 · prototype

```
UE::RivermaxCore::IRivermaxOutputStream::~IRivermaxOutputStream()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-900354"></a>

## UE::RivermaxCore::IRivermaxOutputStream::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 94 · prototype

```
bool UE::RivermaxCore::IRivermaxOutputStream::Initialize(const FRivermaxOutputOptions & Options,IRivermaxOutputStreamListener & InListener)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900355"></a>

## UE::RivermaxCore::IRivermaxOutputStream::Uninitialize

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 97 · prototype

```
void UE::RivermaxCore::IRivermaxOutputStream::Uninitialize()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900356"></a>

## UE::RivermaxCore::IRivermaxOutputStream::PushVideoFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 101 · function

```
bool UE::RivermaxCore::IRivermaxOutputStream::PushVideoFrame(const FRivermaxOutputInfoVideo & NewFrame)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-900357"></a>

## UE::RivermaxCore::IRivermaxOutputStream::PushFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 104 · prototype

```
bool UE::RivermaxCore::IRivermaxOutputStream::PushFrame(TSharedPtr<IRivermaxOutputInfo> FrameInfo)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900358"></a>

## UE::RivermaxCore::IRivermaxOutputStream::IsGPUDirectSupported

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 107 · prototype

```
bool UE::RivermaxCore::IRivermaxOutputStream::IsGPUDirectSupported() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900359"></a>

## UE::RivermaxCore::IRivermaxOutputStream::ReserveFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 114 · prototype

```
bool UE::RivermaxCore::IRivermaxOutputStream::ReserveFrame(uint64 FrameCounter) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900360"></a>

## UE::RivermaxCore::IRivermaxOutputStream::GetLastPresentedFrame

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/IRivermaxOutputStream.h, строка 117 · prototype

```
void UE::RivermaxCore::IRivermaxOutputStream::GetLastPresentedFrame(FPresentedFrameInfo & OutFrameInfo) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900361"></a>

## UE::RivermaxCore::LexToString

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxFormats.h, строка 30 · function

```
const TCHAR * UE::RivermaxCore::LexToString(ESamplingType InType)
```

AST · строки 30–103

```
32 Выбор ветви — switch (InType)
35   Ветка ESamplingType::YUV444_10bit
37     Возвращает TEXT("YUV444 10bit")
39   Ветка ESamplingType::RGB_10bit
41     Возвращает TEXT("RGB 10bit")
43   Ветка ESamplingType::YUV444_8bit
45     Возвращает TEXT("YUV444 8bit")
47   Ветка ESamplingType::RGB_8bit
49     Возвращает TEXT("RGB 8bit")
51   Ветка ESamplingType::YUV444_12bit
53     Возвращает TEXT("YUV444 12bit")
55   Ветка ESamplingType::RGB_12bit
57     Возвращает TEXT("RGB 12bit")
59   Ветка ESamplingType::YUV444_16bit
61     Возвращает TEXT("YUV444 16bit")
63   Ветка ESamplingType::YUV444_16bitFloat
65     Возвращает TEXT("YUV444 16bit float")
67   Ветка ESamplingType::RGB_16bit
69     Возвращает TEXT("RGB 16bit")
71   Ветка ESamplingType::RGB_16bitFloat
73     Возвращает TEXT("RGB 16bit float")
75   Ветка ESamplingType::YUV422_8bit
77     Возвращает TEXT("YUV422 8bit")
79   Ветка ESamplingType::YUV422_10bit
81     Возвращает TEXT("YUV422 10bit")
83   Ветка ESamplingType::YUV422_12bit
85     Возвращает TEXT("YUV422 12bit")
87   Ветка ESamplingType::YUV422_16bit
89     Возвращает TEXT("YUV422 16bit")
91   Ветка ESamplingType::YUV422_16bitFloat
93     Возвращает TEXT("YUV422 16bit float")
95   Ветка default
97     Вызывает checkNoEntry()
98     Выходит из ближайшего цикла или switch — break;
102 Возвращает TEXT("<Unknown ESamplingType>")
102 Операция — ;
```

<a id="sym-900362"></a>

## UE::RivermaxCore::FStandardVideoFormat::GetVideoFormatInfo

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxFormats.h, строка 122 · prototype

```
FVideoFormatInfo UE::RivermaxCore::FStandardVideoFormat::GetVideoFormatInfo(ESamplingType SamplingType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899847)

<a id="sym-900363"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsRGB

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxFormats.h, строка 123 · prototype

```
bool UE::RivermaxCore::FStandardVideoFormat::IsRGB(ESamplingType SamplingType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899849)

<a id="sym-900364"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsYUV

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxFormats.h, строка 124 · prototype

```
bool UE::RivermaxCore::FStandardVideoFormat::IsYUV(ESamplingType SamplingType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899850)

<a id="sym-900365"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsYUV422

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxFormats.h, строка 125 · prototype

```
bool UE::RivermaxCore::FStandardVideoFormat::IsYUV422(ESamplingType SamplingType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899851)

<a id="sym-900366"></a>

## UE::RivermaxCore::FStandardVideoFormat::IsYUV444

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxFormats.h, строка 126 · prototype

```
bool UE::RivermaxCore::FStandardVideoFormat::IsYUV444(ESamplingType SamplingType)
```

[Разбор связанной реализации](symbols-0900.md#sym-899852)

<a id="sym-900367"></a>

## UE::RivermaxCore::GetNextAlignmentPoint

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxPTPUtils.h, строка 17 · prototype

```
uint64 UE::RivermaxCore::GetNextAlignmentPoint(const uint64 InPTPTimeNanosec,const FFrameRate & InRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899975)

Комментарий исходника

```
Returns next alignment point in nanosecond based on incoming PTP time and frame rate.
Follows ST2059 standard for alignment
```

<a id="sym-900368"></a>

## UE::RivermaxCore::GetAlignmentPointFromFrameNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxPTPUtils.h, строка 22 · prototype

```
uint64 UE::RivermaxCore::GetAlignmentPointFromFrameNumber(const uint64 InFrameNumber,const FFrameRate & InRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899976)

Комментарий исходника

```
Returns alignment point in nanosecond based on incoming frame number and frame rate.
```

<a id="sym-900369"></a>

## UE::RivermaxCore::GetFrameNumber

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxPTPUtils.h, строка 27 · prototype

```
uint64 UE::RivermaxCore::GetFrameNumber(const uint64 InPTPTimeNanosec,const FFrameRate & InRate)
```

[Разбор связанной реализации](symbols-0900.md#sym-899977)

Комментарий исходника

```
Returns current frame number for the incoming PTP time for the given frame rate.
```

<a id="sym-900370"></a>

## UE::RivermaxCore::AtcUDW10ToTimecode

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxPTPUtils.h, строка 30 · prototype

```
FTimecode UE::RivermaxCore::AtcUDW10ToTimecode(const TArray<uint16> & UDWs)
```

[Разбор связанной реализации](symbols-0900.md#sym-899989)

Комментарий исходника

```
Decodes 16 ATC LTC UDWs (produced by TimecodeToAtcUDW10) back to FTimecode.
```

<a id="sym-900371"></a>

## URivermaxSettings::GetCategoryName

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxSettings.h, строка 28 · prototype

```
FName URivermaxSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899978)

Комментарий исходника

```
~ Begin UDevelopperSettings interface
```

<a id="sym-900372"></a>

## URivermaxSettings::GetSectionText

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxSettings.h, строка 30 · prototype

```
FText URivermaxSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0900.md#sym-899979)

<a id="sym-900373"></a>

## UE::RivermaxCore::LexToString

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 26 · function

```
const TCHAR * UE::RivermaxCore::LexToString(ERivermaxAlignmentMode InValue)
```

AST · строки 26–45

```
28 Выбор ветви — switch (InValue)
30   Ветка ERivermaxAlignmentMode::AlignmentPoint
32     Возвращает TEXT("Alignment point")
34   Ветка ERivermaxAlignmentMode::FrameCreation
36     Возвращает TEXT("Frame creation")
38   Ветка default
40     Вызывает checkNoEntry()
44 Возвращает TEXT("<Unknown ERivermaxAlignmentMode>")
```

<a id="sym-900374"></a>

## UE::RivermaxCore::LexToString

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 56 · function

```
const TCHAR * UE::RivermaxCore::LexToString(EFrameLockingMode InValue)
```

AST · строки 56–75

```
58 Выбор ветви — switch (InValue)
60   Ветка EFrameLockingMode::FreeRun
62     Возвращает TEXT("Freerun")
64   Ветка EFrameLockingMode::BlockOnReservation
66     Возвращает TEXT("Blocking")
68   Ветка default
70     Вызывает checkNoEntry()
74 Возвращает TEXT("<Unknown EFrameLockingMode>")
```

<a id="sym-900375"></a>

## UE::RivermaxCore::FRivermaxAncOutputOptions::FRivermaxAncOutputOptions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 143 · prototype

```
UE::RivermaxCore::FRivermaxAncOutputOptions::FRivermaxAncOutputOptions(uint8 InDID,uint8 InSDID)
```

[Разбор связанной реализации](symbols-0900.md#sym-899980)

Комментарий исходника

```
This constructor is required to process and store DID and SDID according to ST291 standard to be ready to be used in RTP packet.
```

<a id="sym-900376"></a>

## UE::RivermaxCore::FRivermaxAncOutputOptions::GetDID

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 146 · function

```
uint16 UE::RivermaxCore::FRivermaxAncOutputOptions::GetDID() const
```

AST · строки 146–146

```
146 Возвращает DID
```

<a id="sym-900377"></a>

## UE::RivermaxCore::FRivermaxAncOutputOptions::GetSDID

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 149 · function

```
uint16 UE::RivermaxCore::FRivermaxAncOutputOptions::GetSDID() const
```

AST · строки 149–149

```
149 Возвращает SDID
```

<a id="sym-900378"></a>

## UE::RivermaxCore::FRivermaxAncOutputOptions::GetDIDRaw

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 152 · function

```
uint8 UE::RivermaxCore::FRivermaxAncOutputOptions::GetDIDRaw() const
```

AST · строки 152–152

```
152 Возвращает DIDRaw
```

<a id="sym-900379"></a>

## UE::RivermaxCore::FRivermaxAncOutputOptions::GetSDIDRaw

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 155 · function

```
uint8 UE::RivermaxCore::FRivermaxAncOutputOptions::GetSDIDRaw() const
```

AST · строки 155–155

```
155 Возвращает SDIDRaw
```

<a id="sym-900380"></a>

## UE::RivermaxCore::FRivermaxOutputOptions::GetStreamOptions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 213 · function

```
TSharedPtr<T> UE::RivermaxCore::FRivermaxOutputOptions::GetStreamOptions(ERivermaxStreamType InStreamType)
```

AST · строки 213–216

```
215 Возвращает StaticCastSharedPtr<T>(StreamOptions[InStreamType])
```

<a id="sym-900381"></a>

## UE::RivermaxCore::FRivermaxOutputOptions::GetStreamOptions

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/Public/RivermaxTypes.h, строка 218 · function

```
TSharedPtr<FRivermaxOutputStreamOptions> UE::RivermaxCore::FRivermaxOutputOptions::GetStreamOptions(ERivermaxStreamType InStreamType)
```

Возвращает результат индексирования StreamOptions значением InStreamType. Проверка допустимости индекса внутри оператора [] зависит от типа StreamOptions.

AST · строки 218–221

```
220 Возвращает StreamOptions[InStreamType]
```

<a id="sym-900382"></a>

## UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxDeviceSelectionCustomization.cpp, строка 15 · function

```
void UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization(int32 InObjectIndex,const FString & InitialValue,TSharedPtr<IPropertyHandle> PropertyHandle,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–43

```
17 Объявляет — IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(PropertyHandle);
19 Объявляет — TSharedPtr<SWidget> NameWidget;
20 Объявляет — TSharedPtr<SWidget> ValueWidget;
21 Вызывает Row->GetDefaultWidgets(NameWidget, ValueWidget)
23 Операция — Row->CustomWidget() .NameContent() [ NameWidget->AsShared() ] .ValueContent() [ SNew(SRivermaxInterfaceComboBox) .InitialValue(InitialValue) .OnIPAddressSelected_Lambda([InObjectIndex, PropertyHandle](const FString& SelectedIp) { FScopedTransaction Tx(NSLOCTEXT("Rivermax", "ChangeInterfaceAddress", "Change Interface Address")); const FPropertyAccess::Result Result = PropertyHandle->SetValue(SelectedIp); if (Result != FPropertyAccess::Success) { UE_LOGF(LogTemp, Warning, "Failed to set InterfaceAddress via IPropertyHandle (Result=%d)", (int32)Result); } }) ]
```

<a id="sym-900383"></a>

## UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization::__anon9b7bbe0d0102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxDeviceSelectionCustomization.cpp, строка 33 · function

```
UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization::__anon9b7bbe0d0102(const FString& SelectedIp)
```

Лямбда AST · строки 33–41

```
32 Захват лямбды — [InObjectIndex, PropertyHandle]
34 Объявляет — FScopedTransaction Tx(NSLOCTEXT("Rivermax", "ChangeInterfaceAddress", "Change Interface Address"));
36 Объявляет — const FPropertyAccess::Result Result = PropertyHandle->SetValue(SelectedIp);
37 Если (Result != FPropertyAccess::Success)
39   Вызывает UE_LOGF(LogTemp, Warning, "Failed to set InterfaceAddress via IPropertyHandle (Result=%d)", (int32)Result)
```

<a id="sym-900384"></a>

## UE::RivermaxCore::Utils::AddInterfaceAddressRow

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxDeviceSelectionCustomization.cpp, строка 45 · function

```
void UE::RivermaxCore::Utils::AddInterfaceAddressRow(IDetailChildrenBuilder & ChildBuilder,TSharedRef<IPropertyHandle> InterfaceHandle,const FString & InitialValue,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 45–74

```
51 Объявляет — IDetailPropertyRow& Row = ChildBuilder.AddProperty(InterfaceHandle);
53 Операция — Row.CustomWidget() .NameContent() [ InterfaceHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(260.f) [ SNew(SRivermaxInterfaceComboBox) .InitialValue(InitialValue) .OnIPAddressSelected_Lambda([InterfaceHandle](const FString& SelectedIp) { FScopedTransaction Tx(NSLOCTEXT("Rivermax", "ChangeInterfaceAddress", "Change Interface Address")); const FPropertyAccess::Result Result = InterfaceHandle->SetValue(SelectedIp); if (Result != FPropertyAccess::Success) { UE_LOGF(LogTemp, Warning, "Failed to set InterfaceAddress via IPropertyHandle (Result=%d)", (int32)Result); } }) ]
```

<a id="sym-900385"></a>

## UE::RivermaxCore::Utils::AddInterfaceAddressRow::__anon9b7bbe0d0202

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxDeviceSelectionCustomization.cpp, строка 64 · function

```
UE::RivermaxCore::Utils::AddInterfaceAddressRow::__anon9b7bbe0d0202(const FString& SelectedIp)
```

Лямбда AST · строки 64–72

```
63 Захват лямбды — [InterfaceHandle]
65 Объявляет — FScopedTransaction Tx(NSLOCTEXT("Rivermax", "ChangeInterfaceAddress", "Change Interface Address"));
67 Объявляет — const FPropertyAccess::Result Result = InterfaceHandle->SetValue(SelectedIp);
68 Если (Result != FPropertyAccess::Success)
70   Вызывает UE_LOGF(LogTemp, Warning, "Failed to set InterfaceAddress via IPropertyHandle (Result=%d)", (int32)Result)
```

<a id="sym-900386"></a>

## FRivermaxSettingsDetailsCustomization::MakeInstance

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxSettingsDetailsCustomization.cpp, строка 10 · function

```
TSharedRef<IDetailCustomization> FRivermaxSettingsDetailsCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FRivermaxSettingsDetailsCustomization>()
```

<a id="sym-900387"></a>

## FRivermaxSettingsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxSettingsDetailsCustomization.cpp, строка 15 · function

```
void FRivermaxSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 15–29

```
17 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
18 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
20 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < CustomizedObjects.Num(); ++ObjectIndex)
23   Объявляет — const TWeakObjectPtr<UObject> Obj = CustomizedObjects[ObjectIndex];
24   Если (URivermaxSettings* RivermaxSettings = Cast<URivermaxSettings>(Obj.Get()))
26     Вызывает UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization(ObjectIndex, RivermaxSettings->PTPInterfaceAddress, DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(URivermaxSettings, PTPInterfaceAddress)), DetailBuilder)
```

<a id="sym-900388"></a>

## FRivermaxSettingsDetailsCustomization::MakeInstance

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxSettingsDetailsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FRivermaxSettingsDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0901.md#sym-900386)

<a id="sym-900389"></a>

## FRivermaxSettingsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Customizations/RivermaxSettingsDetailsCustomization.h, строка 17 · prototype

```
void FRivermaxSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0901.md#sym-900387)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-900390"></a>

## FRivermaxEditorModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/RivermaxEditorModule.cpp, строка 10 · function

```
void FRivermaxEditorModule::StartupModule()
```

AST · строки 10–21

```
12 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
14 Объявляет — const auto AddCustomization = [&PropertyModule, this](const FName ClassName, FOnGetDetailCustomizationInstance Customizor) { PropertyModule.RegisterCustomClassLayout(ClassName, Customizor); CustomizedClasses.Add(ClassName); };
20 Вызывает AddCustomization(URivermaxSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FRivermaxSettingsDetailsCustomization::MakeInstance))
```

<a id="sym-900391"></a>

## FRivermaxEditorModule::StartupModule::__anon87e341300102

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/RivermaxEditorModule.cpp, строка 15 · function

```
FRivermaxEditorModule::StartupModule::__anon87e341300102(const FName ClassName, FOnGetDetailCustomizationInstance Customizor)
```

Лямбда AST · строки 15–18

```
14 Захват лямбды — [&PropertyModule, this]
16 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, Customizor)
17 Вызывает CustomizedClasses.Add(ClassName)
```

<a id="sym-900392"></a>

## FRivermaxEditorModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/RivermaxEditorModule.cpp, строка 23 · function

```
void FRivermaxEditorModule::ShutdownModule()
```

AST · строки 23–33

```
25 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
26 Если (PropertyModule)
28   Перебор — for (FName ClassName : CustomizedClasses)
30     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
```

<a id="sym-900393"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/RivermaxEditorModule.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FRivermaxEditorModule,RivermaxEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900394"></a>

## FRivermaxEditorModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/RivermaxEditorModule.h, строка 14 · prototype

```
void FRivermaxEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0901.md#sym-900390)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-900395"></a>

## FRivermaxEditorModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/RivermaxEditorModule.h, строка 15 · prototype

```
void FRivermaxEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0901.md#sym-900392)

<a id="sym-900396"></a>

## UE::RivermaxEditor::Private::GetRivermaxNetworkInterfaceCardIPs

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.cpp, строка 19 · function

```
TArray<TSharedPtr<FString>> UE::RivermaxEditor::Private::GetRivermaxNetworkInterfaceCardIPs()
```

AST · строки 19–30

```
21 Объявляет — TArray<TSharedPtr<FString>> RivermaxDeviceIPs;
23 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::LoadModuleChecked<IRivermaxCoreModule>(TEXT("RivermaxCore"));
24 Перебор — for(const UE::RivermaxCore::FRivermaxDeviceInfo& Device : RivermaxModule.GetRivermaxManager()->GetDevices())
26   Вызывает RivermaxDeviceIPs.Add(MakeShared<FString>(Device.InterfaceAddress))
29 Возвращает RivermaxDeviceIPs
```

<a id="sym-900397"></a>

## SRivermaxInterfaceComboBox::Construct

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.cpp, строка 33 · function

```
void SRivermaxInterfaceComboBox::Construct(const FArguments & InArgs)
```

AST · строки 33–69

```
35 Записывает в OnIPAddressSelectedDelegate значение InArgs._OnIPAddressSelected
36 Записывает в RivermaxAdapterAddressSource значение UE::RivermaxEditor::Private::GetRivermaxNetworkInterfaceCardIPs()
37 Операция — ChildSlot [ SAssignNew(HorizontalBoxContainer, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(RivermaxAdapterAddressComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&RivermaxAdapterAddressSource) .OnGenerateWidget(this, &SRivermaxInterfaceComboBox::GenerateRivermaxAdaptersComboBoxEntry) .OnSelectionChanged(this, &SRivermaxInterfaceComboBox::OnIpAddressSelected) .Content() [ SAssignNew(IPAddressEditableTextBlock, SEditableText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(InArgs._InitialValue)) .OnTextCommitted(this, &SRivermaxInterfaceComboBox::OnIPAddressTextCommmited) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(IPAddressWarningImage, SImage) ] ]
68 Вызывает UpdateIPWarning()
```

<a id="sym-900398"></a>

## SRivermaxInterfaceComboBox::OnIpAddressSelected

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.cpp, строка 71 · function

```
void SRivermaxInterfaceComboBox::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType)
```

AST · строки 71–80

```
73 Объявляет — TSharedPtr<FString> SelectedIPAddress = RivermaxAdapterAddressComboBox->GetSelectedItem();
74 Если (SelectedIPAddress.IsValid())
76   Вызывает IPAddressEditableTextBlock->SetText(FText::FromString(*SelectedIPAddress))
77   Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound(*InAddress.Get())
78   Вызывает UpdateIPWarning()
```

<a id="sym-900399"></a>

## SRivermaxInterfaceComboBox::OnIPAddressTextCommmited

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.cpp, строка 82 · function

```
void SRivermaxInterfaceComboBox::OnIPAddressTextCommmited(const FText & Text,ETextCommit::Type)
```

AST · строки 82–86

```
84 Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound(Text.ToString())
85 Вызывает UpdateIPWarning()
```

<a id="sym-900400"></a>

## SRivermaxInterfaceComboBox::GenerateRivermaxAdaptersComboBoxEntry

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.cpp, строка 88 · function

```
TSharedRef<SWidget> SRivermaxInterfaceComboBox::GenerateRivermaxAdaptersComboBoxEntry(TSharedPtr<FString> InAddress)
```

AST · строки 88–94

```
90 Возвращает SNew(STextBlock) .Text(FText::FromString(*InAddress)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-900401"></a>

## SRivermaxInterfaceComboBox::UpdateIPWarning

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.cpp, строка 96 · function

```
void SRivermaxInterfaceComboBox::UpdateIPWarning()
```

AST · строки 96–122

```
98 Объявляет — const FString CurrentIP = IPAddressEditableTextBlock->GetText().ToString();
99 Объявляет — IRivermaxCoreModule& Module = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
100 Если (Module.GetRivermaxManager()->IsValidIP(CurrentIP))
102   Объявляет — FString MatchingDevice;
103   Если (Module.GetRivermaxManager()->GetMatchingDevice(CurrentIP, MatchingDevice))
105     Вызывает HorizontalBoxContainer->SetToolTipText(FText::Format(LOCTEXT("MatchingDeviceFound", "Provided IP resolved to Rivermax device {0}"), FText::FromString(MatchingDevice)))
106     Вызывает IPAddressWarningImage->SetVisibility(EVisibility::Collapsed)
109   Иначе
111     Вызывает IPAddressWarningImage->SetImage(FAppStyle::Get().GetBrush("Icons.WarningWithColor"))
112     Вызывает HorizontalBoxContainer->SetToolTipText(LOCTEXT("MatchingDeviceNotFound", "Could not find Rivermax device matching provided IP"))
113     Вызывает IPAddressWarningImage->SetVisibility(EVisibility::Visible)
116 Иначе
118   Вызывает IPAddressWarningImage->SetImage(FAppStyle::Get().GetBrush("Icons.ErrorWithColor"))
119   Вызывает HorizontalBoxContainer->SetToolTipText(LOCTEXT("InvalidIPProvided", "Invalid IP format provided. Must be of the form x.x.x.x with * accepted as wildcard."))
120   Вызывает IPAddressWarningImage->SetVisibility(EVisibility::Visible)
```

<a id="sym-900402"></a>

## SRivermaxInterfaceComboBox::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.h, строка 21 · function

```
SRivermaxInterfaceComboBox::DECLARE_DELEGATE_OneParam(FOnChooseIP,FString)
```

Границы Ctags · строки 21–24

```
24 Пустое тело функции.
```

<a id="sym-900403"></a>

## SRivermaxInterfaceComboBox::SLATE_ARGUMENT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.h, строка 25 · prototype

```
SRivermaxInterfaceComboBox::SLATE_ARGUMENT(FString,InitialValue)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-900404"></a>

## SRivermaxInterfaceComboBox::OnIpAddressSelected

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.h, строка 34 · prototype

```
void SRivermaxInterfaceComboBox::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType)
```

[Разбор связанной реализации](symbols-0901.md#sym-900398)

Комментарий исходника

```
Handles changes in the local adapter address combo box
```

<a id="sym-900405"></a>

## SRivermaxInterfaceComboBox::OnIPAddressTextCommmited

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.h, строка 37 · prototype

```
void SRivermaxInterfaceComboBox::OnIPAddressTextCommmited(const FText &,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0901.md#sym-900399)

Комментарий исходника

```
Called when the IP Address was commited in the editable text block
```

<a id="sym-900406"></a>

## SRivermaxInterfaceComboBox::GenerateRivermaxAdaptersComboBoxEntry

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.h, строка 40 · prototype

```
TSharedRef<SWidget> SRivermaxInterfaceComboBox::GenerateRivermaxAdaptersComboBoxEntry(TSharedPtr<FString> InAddress)
```

[Разбор связанной реализации](symbols-0901.md#sym-900400)

Комментарий исходника

```
Generates an entry in the local adapter address combo box
```

<a id="sym-900407"></a>

## SRivermaxInterfaceComboBox::UpdateIPWarning

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Private/Widgets/SRivermaxInterfaceComboBox.h, строка 43 · prototype

```
void SRivermaxInterfaceComboBox::UpdateIPWarning()
```

[Разбор связанной реализации](symbols-0901.md#sym-900401)

Комментарий исходника

```
Updates image showing warning if IP is invalid
```

<a id="sym-900408"></a>

## UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Public/Customizations/RivermaxDeviceSelectionCustomization.h, строка 14 · prototype

```
void UE::RivermaxCore::Utils::SetupDeviceSelectionCustomization(int32 InObjectIndex,const FString & InitialValue,TSharedPtr<IPropertyHandle> PropertyHandle,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0901.md#sym-900382)

<a id="sym-900409"></a>

## UE::RivermaxCore::Utils::AddInterfaceAddressRow

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/Public/Customizations/RivermaxDeviceSelectionCustomization.h, строка 15 · prototype

```
void UE::RivermaxCore::Utils::AddInterfaceAddressRow(IDetailChildrenBuilder & ChildBuilder,TSharedRef<IPropertyHandle> InterfaceHandle,const FString & InitialValue,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0901.md#sym-900384)

<a id="sym-900410"></a>

## FRivermaxRenderingModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxRenderingModule.cpp, строка 11 · function

```
void FRivermaxRenderingModule::StartupModule()
```

AST · строки 11–16

```
13 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("RivermaxCore"))->GetBaseDir(), TEXT("Shaders"));
14 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/RivermaxCore"), PluginShaderDir)
```

<a id="sym-900411"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxRenderingModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FRivermaxRenderingModule,RivermaxRendering)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900412"></a>

## FRivermaxRenderingModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxRenderingModule.h, строка 15 · prototype

```
void FRivermaxRenderingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0901.md#sym-900410)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-900413"></a>

## UE::RivermaxShaders::FYUV8Bit422ToRGBACS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 16 · function

```
FYUV8Bit422ToRGBACS::FParameters * UE::RivermaxShaders::FYUV8Bit422ToRGBACS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef YUVBuffer,FRDGTextureRef OutputTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,int32 TotalElementCount,int32 BufferLineCount)
```

AST · строки 16–27

```
18 Объявляет — FYUV8Bit422ToRGBACS::FParameters* Parameters = GraphBuilder.AllocParameters<FYUV8Bit422ToRGBACS::FParameters>();
20 Записывает в Parameters->InputYUV4228bitBuffer значение GraphBuilder.CreateSRV(YUVBuffer)
21 Записывает в Parameters->ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
22 Записывает в Parameters->TotalElementCount значение TotalElementCount
23 Записывает в Parameters->OutputTextureSizeX значение OutputTexture->Desc.Extent.X
24 Записывает в Parameters->OutTexture значение GraphBuilder.CreateUAV(OutputTexture, ERDGUnorderedAccessViewFlags::None)
26 Возвращает Parameters
```

<a id="sym-900414"></a>

## UE::RivermaxShaders::FRGBToYUV8Bit422CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 34 · function

```
FRGBToYUV8Bit422CS::FParameters * UE::RivermaxShaders::FRGBToYUV8Bit422CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGBufferRef OutputBuffer)
```

AST · строки 34–56

```
36 Объявляет — FRGBToYUV8Bit422CS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGBToYUV8Bit422CS::FParameters>();
38 Записывает в Parameters->RGBToYUVConversion.InputTexture значение SourceTexture
39 Записывает в Parameters->RGBToYUVConversion.InputSampler значение TStaticSamplerState<SF_Point, AM_Border, AM_Border, AM_Border>::GetRHI()
40 Записывает в Parameters->RGBToYUVConversion.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
41 Записывает в Parameters->RGBToYUVConversion.DoLinearToSrgb значение bDoLinearToSrgb
42 Записывает в Parameters->RGBToYUVConversion.OnePixelDeltaX значение 1.0f / (float)SourceTexture->Desc.Extent.X
43 Записывает в Parameters->OnePixelDeltaY значение 1.0f / (float)SourceTexture->Desc.Extent.Y
46 Записывает в Parameters->CapturedSizeX значение CaptureSize.X
47 Записывает в Parameters->InputPixelOffsetX значение SourceViewRect.Min.X
48 Записывает в Parameters->InputPixelOffsetY значение SourceViewRect.Min.Y
51 Записывает в Parameters->TotalElementCount значение OutputSize.X
53 Записывает в Parameters->OutYUV4228bitBuffer значение GraphBuilder.CreateUAV(OutputBuffer)
55 Возвращает Parameters
```

<a id="sym-900415"></a>

## UE::RivermaxShaders::FYUV10Bit422ToRGBACS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 63 · function

```
FYUV10Bit422ToRGBACS::FParameters * UE::RivermaxShaders::FYUV10Bit422ToRGBACS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef YUVBuffer,FRDGTextureRef OutputTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,int32 TotalElementCount,int32 BufferLineCount)
```

AST · строки 63–74

```
65 Объявляет — FYUV10Bit422ToRGBACS::FParameters* Parameters = GraphBuilder.AllocParameters<FYUV10Bit422ToRGBACS::FParameters>();
67 Записывает в Parameters->InputYCbCrBuffer значение GraphBuilder.CreateSRV(YUVBuffer)
68 Записывает в Parameters->ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
69 Записывает в Parameters->TotalElementCount значение TotalElementCount
70 Записывает в Parameters->OutputTextureSizeX значение OutputTexture->Desc.Extent.X
71 Записывает в Parameters->OutTexture значение GraphBuilder.CreateUAV(OutputTexture, ERDGUnorderedAccessViewFlags::None)
73 Возвращает Parameters
```

<a id="sym-900416"></a>

## UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 81 · function

```
FRGBToYUV10Bit422LittleEndianCS::FParameters * UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGBufferRef OutputBuffer)
```

AST · строки 81–103

```
83 Объявляет — FRGBToYUV10Bit422LittleEndianCS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGBToYUV10Bit422LittleEndianCS::FParameters>();
85 Записывает в Parameters->RGBToYUVConversion.InputTexture значение SourceTexture
86 Записывает в Parameters->RGBToYUVConversion.InputSampler значение TStaticSamplerState<SF_Point, AM_Border, AM_Border, AM_Border>::GetRHI()
87 Записывает в Parameters->RGBToYUVConversion.ColorTransform значение (FMatrix44f)MediaShaders::CombineColorTransformAndOffset(ColorTransform, YUVOffset)
88 Записывает в Parameters->RGBToYUVConversion.DoLinearToSrgb значение bDoLinearToSrgb
89 Записывает в Parameters->RGBToYUVConversion.OnePixelDeltaX значение 1.0f / (float)SourceTexture->Desc.Extent.X
90 Записывает в Parameters->OnePixelDeltaY значение 1.0f / (float)SourceTexture->Desc.Extent.Y
93 Записывает в Parameters->CapturedSizeX значение CaptureSize.X
94 Записывает в Parameters->InputPixelOffsetX значение SourceViewRect.Min.X
95 Записывает в Parameters->InputPixelOffsetY значение SourceViewRect.Min.Y
98 Записывает в Parameters->TotalElementCount значение OutputSize.X
100 Записывает в Parameters->OutYCbCrBuffer значение GraphBuilder.CreateUAV(OutputBuffer)
102 Возвращает Parameters
```

<a id="sym-900417"></a>

## UE::RivermaxShaders::FRGB8BitToRGBA8CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 110 · function

```
FRGB8BitToRGBA8CS::FParameters * UE::RivermaxShaders::FRGB8BitToRGBA8CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

AST · строки 110–120

```
112 Объявляет — FRGB8BitToRGBA8CS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGB8BitToRGBA8CS::FParameters>();
114 Записывает в Parameters->InputRGB8Buffer значение GraphBuilder.CreateSRV(RGBBuffer)
115 Записывает в Parameters->TotalElementCount значение TotalElementCount
116 Записывает в Parameters->OutputTextureSizeX значение OutputTexture->Desc.Extent.X
117 Записывает в Parameters->OutTexture значение GraphBuilder.CreateUAV(OutputTexture, ERDGUnorderedAccessViewFlags::None)
119 Возвращает Parameters
```

<a id="sym-900418"></a>

## UE::RivermaxShaders::FRGBToRGB8BitCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 127 · function

```
FRGBToRGB8BitCS::FParameters * UE::RivermaxShaders::FRGBToRGB8BitCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

AST · строки 127–146

```
129 Объявляет — FRGBToRGB8BitCS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGBToRGB8BitCS::FParameters>();
131 Записывает в Parameters->InputTexture значение SourceTexture
132 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Point, AM_Border, AM_Border, AM_Border>::GetRHI()
133 Записывает в Parameters->OnePixelDeltaX значение 1.0f / (float)SourceTexture->Desc.Extent.X
134 Записывает в Parameters->OnePixelDeltaY значение 1.0f / (float)SourceTexture->Desc.Extent.Y
137 Записывает в Parameters->CapturedSizeX значение CaptureSize.X
138 Записывает в Parameters->InputPixelOffsetX значение SourceViewRect.Min.X
139 Записывает в Parameters->InputPixelOffsetY значение SourceViewRect.Min.Y
141 Записывает в Parameters->TotalElementCount значение OutputSize.X
143 Записывает в Parameters->OutRGB8Buffer значение GraphBuilder.CreateUAV(OutputBuffer)
145 Возвращает Parameters
```

<a id="sym-900419"></a>

## UE::RivermaxShaders::FRGB10BitToRGBA10CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 154 · function

```
FRGB10BitToRGBA10CS::FParameters * UE::RivermaxShaders::FRGB10BitToRGBA10CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

AST · строки 154–164

```
156 Объявляет — FRGB10BitToRGBA10CS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGB10BitToRGBA10CS::FParameters>();
158 Записывает в Parameters->InputBuffer значение GraphBuilder.CreateSRV(RGBBuffer)
159 Записывает в Parameters->TotalElementCount значение TotalElementCount
160 Записывает в Parameters->OutputTextureSizeX значение OutputTexture->Desc.Extent.X
161 Записывает в Parameters->OutTexture значение GraphBuilder.CreateUAV(OutputTexture, ERDGUnorderedAccessViewFlags::None)
163 Возвращает Parameters
```

<a id="sym-900420"></a>

## UE::RivermaxShaders::FRGBToRGB10BitCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 172 · function

```
FRGBToRGB10BitCS::FParameters * UE::RivermaxShaders::FRGBToRGB10BitCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

AST · строки 172–192

```
174 Объявляет — FRGBToRGB10BitCS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGBToRGB10BitCS::FParameters>();
176 Записывает в Parameters->InputTexture значение SourceTexture
178 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Point, AM_Border, AM_Border, AM_Border>::GetRHI()
179 Записывает в Parameters->OnePixelDeltaX значение 1.0f / (float)SourceTexture->Desc.Extent.X
180 Записывает в Parameters->OnePixelDeltaY значение 1.0f / (float)SourceTexture->Desc.Extent.Y
183 Записывает в Parameters->CapturedSizeX значение CaptureSize.X
184 Записывает в Parameters->InputPixelOffsetX значение SourceViewRect.Min.X
185 Записывает в Parameters->InputPixelOffsetY значение SourceViewRect.Min.Y
187 Записывает в Parameters->TotalElementCount значение OutputSize.X
189 Записывает в Parameters->OutRGB10Buffer значение GraphBuilder.CreateUAV(OutputBuffer)
191 Возвращает Parameters
```

<a id="sym-900421"></a>

## UE::RivermaxShaders::FRGB12BitToRGBA12CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 200 · function

```
FRGB12BitToRGBA12CS::FParameters * UE::RivermaxShaders::FRGB12BitToRGBA12CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

AST · строки 200–210

```
202 Объявляет — FRGB12BitToRGBA12CS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGB12BitToRGBA12CS::FParameters>();
204 Записывает в Parameters->InputRGB12Buffer значение GraphBuilder.CreateSRV(RGBBuffer)
205 Записывает в Parameters->TotalElementCount значение TotalElementCount
206 Записывает в Parameters->OutputTextureSizeX значение OutputTexture->Desc.Extent.X
207 Записывает в Parameters->OutTexture значение GraphBuilder.CreateUAV(OutputTexture, ERDGUnorderedAccessViewFlags::None)
209 Возвращает Parameters
```

<a id="sym-900422"></a>

## UE::RivermaxShaders::FRGBToRGB12BitCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 218 · function

```
FRGBToRGB12BitCS::FParameters * UE::RivermaxShaders::FRGBToRGB12BitCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

AST · строки 218–237

```
220 Объявляет — FRGBToRGB12BitCS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGBToRGB12BitCS::FParameters>();
222 Записывает в Parameters->InputTexture значение SourceTexture
223 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Point, AM_Border, AM_Border, AM_Border>::GetRHI()
224 Записывает в Parameters->OnePixelDeltaX значение 1.0f / (float)SourceTexture->Desc.Extent.X
225 Записывает в Parameters->OnePixelDeltaY значение 1.0f / (float)SourceTexture->Desc.Extent.Y
228 Записывает в Parameters->CapturedSizeX значение CaptureSize.X
229 Записывает в Parameters->InputPixelOffsetX значение SourceViewRect.Min.X
230 Записывает в Parameters->InputPixelOffsetY значение SourceViewRect.Min.Y
232 Записывает в Parameters->TotalElementCount значение OutputSize.X
234 Записывает в Parameters->OutRGB12Buffer значение GraphBuilder.CreateUAV(OutputBuffer)
236 Возвращает Parameters
```

<a id="sym-900423"></a>

## UE::RivermaxShaders::FRGBToRGB16fCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 245 · function

```
FRGBToRGB16fCS::FParameters * UE::RivermaxShaders::FRGBToRGB16fCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

AST · строки 245–264

```
247 Объявляет — FRGBToRGB16fCS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGBToRGB16fCS::FParameters>();
249 Записывает в Parameters->InputTexture значение SourceTexture
250 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Point, AM_Border, AM_Border, AM_Border>::GetRHI()
251 Записывает в Parameters->OnePixelDeltaX значение 1.0f / (float)SourceTexture->Desc.Extent.X
252 Записывает в Parameters->OnePixelDeltaY значение 1.0f / (float)SourceTexture->Desc.Extent.Y
255 Записывает в Parameters->CapturedSizeX значение CaptureSize.X
256 Записывает в Parameters->InputPixelOffsetX значение SourceViewRect.Min.X
257 Записывает в Parameters->InputPixelOffsetY значение SourceViewRect.Min.Y
259 Записывает в Parameters->TotalElementCount значение OutputSize.X
261 Записывает в Parameters->OutRGB16fBuffer значение GraphBuilder.CreateUAV(OutputBuffer)
263 Возвращает Parameters
```

<a id="sym-900424"></a>

## UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Private/RivermaxShaders.cpp, строка 272 · function

```
FRGB16fBitToRGBA16fCS::FParameters * UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

AST · строки 272–282

```
274 Объявляет — FRGB16fBitToRGBA16fCS::FParameters* Parameters = GraphBuilder.AllocParameters<FRGB16fBitToRGBA16fCS::FParameters>();
276 Записывает в Parameters->InputRGB16fBuffer значение GraphBuilder.CreateSRV(RGBBuffer)
277 Записывает в Parameters->TotalElementCount значение TotalElementCount
278 Записывает в Parameters->OutputTextureSizeX значение OutputTexture->Desc.Extent.X
279 Записывает в Parameters->OutTexture значение GraphBuilder.CreateUAV(OutputTexture, ERDGUnorderedAccessViewFlags::None)
281 Возвращает Parameters
```

<a id="sym-900426"></a>

## UE::RivermaxShaders::FYUV8Bit422ToRGBACS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 31 · prototype

```
UE::RivermaxShaders::FYUV8Bit422ToRGBACS::SHADER_USE_PARAMETER_STRUCT(FYUV8Bit422ToRGBACS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900427"></a>

## UE::RivermaxShaders::FYUV8Bit422ToRGBACS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 44 · function

```
bool UE::RivermaxShaders::FYUV8Bit422ToRGBACS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900428"></a>

## UE::RivermaxShaders::FYUV8Bit422ToRGBACS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 50 · prototype

```
FYUV8Bit422ToRGBACS::FParameters * UE::RivermaxShaders::FYUV8Bit422ToRGBACS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef YUVBuffer,FRDGTextureRef OutputTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,int32 TotalElementCount,int32 BufferLineCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900413)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900430"></a>

## UE::RivermaxShaders::FRGBToYUV8Bit422CS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 67 · prototype

```
UE::RivermaxShaders::FRGBToYUV8Bit422CS::SHADER_USE_PARAMETER_STRUCT(FRGBToYUV8Bit422CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900431"></a>

## UE::RivermaxShaders::FRGBToYUV8Bit422CS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 82 · function

```
bool UE::RivermaxShaders::FRGBToYUV8Bit422CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900432"></a>

## UE::RivermaxShaders::FRGBToYUV8Bit422CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 88 · prototype

```
FRGBToYUV8Bit422CS::FParameters * UE::RivermaxShaders::FRGBToYUV8Bit422CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGBufferRef OutputBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900414)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900434"></a>

## UE::RivermaxShaders::FYUV10Bit422ToRGBACS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 109 · prototype

```
UE::RivermaxShaders::FYUV10Bit422ToRGBACS::SHADER_USE_PARAMETER_STRUCT(FYUV10Bit422ToRGBACS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900435"></a>

## UE::RivermaxShaders::FYUV10Bit422ToRGBACS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 122 · function

```
bool UE::RivermaxShaders::FYUV10Bit422ToRGBACS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900436"></a>

## UE::RivermaxShaders::FYUV10Bit422ToRGBACS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 128 · prototype

```
FYUV10Bit422ToRGBACS::FParameters * UE::RivermaxShaders::FYUV10Bit422ToRGBACS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef YUVBuffer,FRDGTextureRef OutputTexture,const FMatrix & ColorTransform,const FVector & YUVOffset,int32 TotalElementCount,int32 BufferLineCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900415)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900438"></a>

## UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 151 · prototype

```
UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::SHADER_USE_PARAMETER_STRUCT(FRGBToYUV10Bit422LittleEndianCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900439"></a>

## UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 166 · function

```
bool UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900440"></a>

## UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 172 · prototype

```
FRGBToYUV10Bit422LittleEndianCS::FParameters * UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,const FMatrix & ColorTransform,const FVector & YUVOffset,bool bDoLinearToSrgb,FRDGBufferRef OutputBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900416)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900442"></a>

## UE::RivermaxShaders::FRGB8BitToRGBA8CS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 192 · prototype

```
UE::RivermaxShaders::FRGB8BitToRGBA8CS::SHADER_USE_PARAMETER_STRUCT(FRGB8BitToRGBA8CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900443"></a>

## UE::RivermaxShaders::FRGB8BitToRGBA8CS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 204 · function

```
bool UE::RivermaxShaders::FRGB8BitToRGBA8CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900444"></a>

## UE::RivermaxShaders::FRGB8BitToRGBA8CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 210 · prototype

```
FRGB8BitToRGBA8CS::FParameters * UE::RivermaxShaders::FRGB8BitToRGBA8CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900417)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900446"></a>

## UE::RivermaxShaders::FRGBToRGB8BitCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 231 · prototype

```
UE::RivermaxShaders::FRGBToRGB8BitCS::SHADER_USE_PARAMETER_STRUCT(FRGBToRGB8BitCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900447"></a>

## UE::RivermaxShaders::FRGBToRGB8BitCS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 248 · function

```
bool UE::RivermaxShaders::FRGBToRGB8BitCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900448"></a>

## UE::RivermaxShaders::FRGBToRGB8BitCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 254 · prototype

```
FRGBToRGB8BitCS::FParameters * UE::RivermaxShaders::FRGBToRGB8BitCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900418)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900450"></a>

## UE::RivermaxShaders::FRGBToRGB10BitCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 274 · prototype

```
UE::RivermaxShaders::FRGBToRGB10BitCS::SHADER_USE_PARAMETER_STRUCT(FRGBToRGB10BitCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900451"></a>

## UE::RivermaxShaders::FRGBToRGB10BitCS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 291 · function

```
bool UE::RivermaxShaders::FRGBToRGB10BitCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900452"></a>

## UE::RivermaxShaders::FRGBToRGB10BitCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 297 · prototype

```
FRGBToRGB10BitCS::FParameters * UE::RivermaxShaders::FRGBToRGB10BitCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900420)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900454"></a>

## UE::RivermaxShaders::FRGB10BitToRGBA10CS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 316 · prototype

```
UE::RivermaxShaders::FRGB10BitToRGBA10CS::SHADER_USE_PARAMETER_STRUCT(FRGB10BitToRGBA10CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900455"></a>

## UE::RivermaxShaders::FRGB10BitToRGBA10CS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 328 · function

```
bool UE::RivermaxShaders::FRGB10BitToRGBA10CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900456"></a>

## UE::RivermaxShaders::FRGB10BitToRGBA10CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 334 · prototype

```
FRGB10BitToRGBA10CS::FParameters * UE::RivermaxShaders::FRGB10BitToRGBA10CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900419)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900458"></a>

## UE::RivermaxShaders::FRGBToRGB12BitCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 354 · prototype

```
UE::RivermaxShaders::FRGBToRGB12BitCS::SHADER_USE_PARAMETER_STRUCT(FRGBToRGB12BitCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900459"></a>

## UE::RivermaxShaders::FRGBToRGB12BitCS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 371 · function

```
bool UE::RivermaxShaders::FRGBToRGB12BitCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900460"></a>

## UE::RivermaxShaders::FRGBToRGB12BitCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 377 · prototype

```
FRGBToRGB12BitCS::FParameters * UE::RivermaxShaders::FRGBToRGB12BitCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900422)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900462"></a>

## UE::RivermaxShaders::FRGB12BitToRGBA12CS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 396 · prototype

```
UE::RivermaxShaders::FRGB12BitToRGBA12CS::SHADER_USE_PARAMETER_STRUCT(FRGB12BitToRGBA12CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900463"></a>

## UE::RivermaxShaders::FRGB12BitToRGBA12CS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 408 · function

```
bool UE::RivermaxShaders::FRGB12BitToRGBA12CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900464"></a>

## UE::RivermaxShaders::FRGB12BitToRGBA12CS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 414 · prototype

```
FRGB12BitToRGBA12CS::FParameters * UE::RivermaxShaders::FRGB12BitToRGBA12CS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900421)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900466"></a>

## UE::RivermaxShaders::FRGBToRGB16fCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 426 · prototype

```
UE::RivermaxShaders::FRGBToRGB16fCS::SHADER_USE_PARAMETER_STRUCT(FRGBToRGB16fCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900467"></a>

## UE::RivermaxShaders::FRGBToRGB16fCS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 450 · function

```
bool UE::RivermaxShaders::FRGBToRGB16fCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900468"></a>

## UE::RivermaxShaders::FRGBToRGB16fCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 456 · prototype

```
FRGBToRGB16fCS::FParameters * UE::RivermaxShaders::FRGBToRGB16fCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,const FIntPoint & CaptureSize,const FIntRect & SourceViewRect,const FIntPoint & OutputSize,FRDGBufferRef OutputBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900423)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900470"></a>

## UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 474 · prototype

```
UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::SHADER_USE_PARAMETER_STRUCT(FRGB16fBitToRGBA16fCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-900471"></a>

## UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::ShouldCompilePermutation

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 486 · function

```
bool UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-900472"></a>

## UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::AllocateAndSetParameters

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/Public/RivermaxShaders.h, строка 492 · prototype

```
FRGB16fBitToRGBA16fCS::FParameters * UE::RivermaxShaders::FRGB16fBitToRGBA16fCS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGBufferRef RGBBuffer,FRDGTextureRef OutputTexture,int32 TotalElementCount,int32 BufferLineCount)
```

[Разбор связанной реализации](symbols-0901.md#sym-900424)

Комментарий исходника

```
Allocates and setup shader parameter in the incoming graph builder
```

<a id="sym-900473"></a>

## URivermaxCustomTimeStep::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 17 · function

```
bool URivermaxCustomTimeStep::Initialize(UEngine * InEngine)
```

AST · строки 17–38

```
19 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
20 Если (RivermaxModule == nullptr)
22   Записывает в State значение ECustomTimeStepSynchronizationState::Error
23   Возвращает false
26 Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
28 Если (RivermaxModule->GetRivermaxManager()->IsManagerInitialized() == false)
30   Вызывает RivermaxModule->GetRivermaxManager()->OnPostRivermaxManagerInit().AddUObject(this, &URivermaxCustomTimeStep::OnRivermaxManagerInitialized)
32 Иначе
34   Вызывает OnRivermaxManagerInitialized()
37 Возвращает true
```

<a id="sym-900474"></a>

## URivermaxCustomTimeStep::Shutdown

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 40 · function

```
void URivermaxCustomTimeStep::Shutdown(UEngine * InEngine)
```

AST · строки 40–54

```
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Записывает в InitializedEngine значение nullptr
46 Записывает в State значение ECustomTimeStepSynchronizationState::Closed
48 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
49 Если (RivermaxModule)
51   Вызывает DisableMonitoring()
52   Вызывает RivermaxModule->GetRivermaxManager()->OnPostRivermaxManagerInit().RemoveAll(this)
```

<a id="sym-900475"></a>

## URivermaxCustomTimeStep::UpdateTimeStep

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 56 · function

```
bool URivermaxCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

AST · строки 56–92

```
58 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
59 Если (RivermaxModule == nullptr)
61   Записывает в State значение ECustomTimeStepSynchronizationState::Error
64 Если (State == ECustomTimeStepSynchronizationState::Closed || State == ECustomTimeStepSynchronizationState::Synchronizing)
66   Возвращает true
69 Если (State == ECustomTimeStepSynchronizationState::Error)
71   Записывает в bIsPreviousFrameNumberValid значение false
72   Возвращает true
76 Вызывает UpdateApplicationLastTime()
78 Объявляет — const double TimeBeforeSync = FPlatformTime::Seconds();
80 Объявляет — const bool bWaitedForSync = WaitForSync();
82 Объявляет — const double TimeAfterSync = FPlatformTime::Seconds();
84 Если (!bWaitedForSync)
86   Возвращает true
89 Вызывает UpdateAppTimes(TimeBeforeSync, TimeAfterSync)
91 Возвращает false
```

<a id="sym-900476"></a>

## URivermaxCustomTimeStep::GetSynchronizationState

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 94 · function

```
ECustomTimeStepSynchronizationState URivermaxCustomTimeStep::GetSynchronizationState() const
```

AST · строки 94–97

```
96 Возвращает State
```

<a id="sym-900477"></a>

## URivermaxCustomTimeStep::GetFixedFrameRate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 99 · function

```
FFrameRate URivermaxCustomTimeStep::GetFixedFrameRate() const
```

AST · строки 99–102

```
101 Возвращает FrameRate
```

<a id="sym-900478"></a>

## URivermaxCustomTimeStep::GetLastSyncCountDelta

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 104 · function

```
uint32 URivermaxCustomTimeStep::GetLastSyncCountDelta() const
```

AST · строки 104–107

```
106 Возвращает DeltaFrameNumber
```

<a id="sym-900479"></a>

## URivermaxCustomTimeStep::IsLastSyncDataValid

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 109 · function

```
bool URivermaxCustomTimeStep::IsLastSyncDataValid() const
```

AST · строки 109–112

```
111 Возвращает bIsPreviousFrameNumberValid
```

<a id="sym-900480"></a>

## URivermaxCustomTimeStep::GetSyncRate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 114 · function

```
FFrameRate URivermaxCustomTimeStep::GetSyncRate() const
```

AST · строки 114–119

```
116 Объявляет — FFrameRate SyncRate = GetFixedFrameRate();
118 Возвращает SyncRate
```

<a id="sym-900481"></a>

## URivermaxCustomTimeStep::WaitForSync

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 121 · function

```
bool URivermaxCustomTimeStep::WaitForSync()
```

AST · строки 121–163

```
123 Записывает в DeltaFrameNumber значение 1
125 Объявляет — const bool bWasWaitValid = WaitForNextFrame();
126 Если (!bWasWaitValid)
128   Записывает в bIsPreviousFrameNumberValid значение false
129   Если (!bIgnoreWarningForOneFrame)
131     Вызывает UE_LOGF(LogRivermaxMedia, Error, "Rivermax CustomTimeStep wait for sync timed out.")
134   Возвращает false
137 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
138 Объявляет — const uint64 CurrentPTPTimeNanosec = RivermaxModule.GetRivermaxManager()->GetTime();
139 Объявляет — const uint64 NewFrameNumber = UE::RivermaxCore::GetFrameNumber(CurrentPTPTimeNanosec, FrameRate);
140 Объявляет — const uint32 ExpectedFramesPerWait = GetExpectedSyncCountDelta();
142 Если (bEnableOverrunDetection && bIsPreviousFrameNumberValid && (NewFrameNumber != (PreviousFrameNumber + ExpectedFramesPerWait)))
146   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "The Engine couldn't run fast enough to keep up with the CustomTimeStep Sync. '%lld' frame(s) dropped.", NewFrameNumber - PreviousFrameNumber - ExpectedFramesPerWait)
152 Если (bIsPreviousFrameNumberValid)
154   Записывает в DeltaFrameNumber значение NewFrameNumber - PreviousFrameNumber
157 Записывает в PreviousFrameNumber значение NewFrameNumber
159 Записывает в bIsPreviousFrameNumberValid значение true
162 Возвращает true
```

<a id="sym-900482"></a>

## URivermaxCustomTimeStep::PostEditChangeChainProperty

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 166 · function

```
void URivermaxCustomTimeStep::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 166–178

```
168 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URivermaxCustomTimeStep, FrameRate))
171   Записывает в bIsPreviousFrameNumberValid значение false
174   Вызывает EnableMonitoring()
177 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-900483"></a>

## URivermaxCustomTimeStep::WaitForNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 181 · function

```
bool URivermaxCustomTimeStep::WaitForNextFrame()
```

AST · строки 181–217

```
183 Объявляет — static const double TimeoutSec = 5.0;
185 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
186 Объявляет — const uint64 CurrentPTPTime = RivermaxModule.GetRivermaxManager()->GetTime();
187 Объявляет — const double CurrentPlatformTime = FPlatformTime::Seconds();
188 Объявляет — const uint64 DelayNanosec = AlignmentPointDelayMS * 1E6;
189 Объявляет — const uint64 TargetTimeNanosec = UE::RivermaxCore::GetNextAlignmentPoint(CurrentPTPTime, FrameRate) + DelayNanosec;
191 Объявляет — double TimeLeftNanosec = 0.0;
192 Если (TargetTimeNanosec >= CurrentPTPTime)
194   Записывает в TimeLeftNanosec значение TargetTimeNanosec - CurrentPTPTime
197 Объявляет — const double WaitTimeSec = FMath::Clamp(TimeLeftNanosec / 1E9, 0.0, TimeoutSec);
198 Объявляет — const double StartTime = FPlatformTime::Seconds();
199 Объявляет — double ActualWaitTime = 0.0;
201 Объявляет — FSimpleScopeSecondsCounter ActualWaitTimeCounter(ActualWaitTime);
203 Объявляет — static const float SleepThresholdSec = 5.0f * (1.0f / 1000.0f);
204 Объявляет — static const float SpinningTimeSec = 2.0f * (1.0f / 1000.0f);
205 Если (WaitTimeSec > SleepThresholdSec)
207   Вызывает FPlatformProcess::SleepNoStats(WaitTimeSec - SpinningTimeSec)
210 Цикл с условием — while (FPlatformTime::Seconds() < (CurrentPlatformTime + WaitTimeSec))
212   Вызывает FPlatformProcess::SleepNoStats(0.f)
216 Возвращает ActualWaitTime < TimeoutSec
```

<a id="sym-900484"></a>

## URivermaxCustomTimeStep::OnRivermaxManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 219 · function

```
void URivermaxCustomTimeStep::OnRivermaxManagerInitialized()
```

AST с фрагментами · строки 219–244

```
221 Если (State == ECustomTimeStepSynchronizationState::Synchronizing)
223   Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::GetModuleChecked<IRivermaxCoreModule>("RivermaxCore");
225   Если (RivermaxModule.GetRivermaxManager()->ValidateLibraryIsLoaded() == false)
227     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Can't initialize Rivermax custom timestep. Library isn't available.")
229     Записывает в State значение ECustomTimeStepSynchronizationState::Error
230     Завершает вызов без значения
233   Если (RivermaxModule.GetRivermaxManager()->GetDevices().Num() <= 0)
235     Обновляет UE_LOGF(LogRivermaxMedia, Warning, "Can't initialize Rivermax custom timestep. No devices were found.") операцией State = с ECustomTimeStepSynchronizationState::Error
237     Завершает вызов без значения
240   Вызывает EnableMonitoring()
242   Записывает в State значение ECustomTimeStepSynchronizationState::Synchronized
```

<a id="sym-900485"></a>

## URivermaxCustomTimeStep::EnableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 246 · function

```
void URivermaxCustomTimeStep::EnableMonitoring()
```

AST · строки 246–261

```
248 Если (IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore"))
250   Если (FrameRate != CachedFrameRate)
252     Вызывает DisableMonitoring()
254     Если (FrameRate.IsValid())
256       Записывает в BoundaryMonitorListener значение RivermaxModule->GetRivermaxBoundaryMonitor().StartMonitoring(FrameRate)
257       Записывает в CachedFrameRate значение FrameRate
```

<a id="sym-900486"></a>

## URivermaxCustomTimeStep::DisableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxCustomTimeStep.cpp, строка 263 · function

```
void URivermaxCustomTimeStep::DisableMonitoring()
```

AST · строки 263–273

```
265 Если (IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore"))
267   Если (BoundaryMonitorListener.IsValid())
269     Вызывает RivermaxModule->GetRivermaxBoundaryMonitor().StopMonitoring(BoundaryMonitorListener, CachedFrameRate)
270     Вызывает BoundaryMonitorListener.Invalidate()
```

<a id="sym-900487"></a>

## DECLARE_GPU_STAT

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 25 · prototype

```
DECLARE_GPU_STAT(Rmax_Capture)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-900488"></a>

## DECLARE_GPU_STAT

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 26 · prototype

```
DECLARE_GPU_STAT(Rmax_FrameReservation)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-900489"></a>

## UE::RivermaxMediaCaptureUtil::GetOutputEncodingInfo

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 34 · function

```
void UE::RivermaxMediaCaptureUtil::GetOutputEncodingInfo(ERivermaxPixelFormat InPixelFormat,const FIntPoint & InSize,uint32 & OutBytesPerElement,uint32 & OutElementsPerFrame)
```

AST · строки 34–84

```
36 Объявляет — using namespace UE::RivermaxCore;
38 Объявляет — const ESamplingType SamplingType = UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType(InPixelFormat);
39 Объявляет — const FVideoFormatInfo Info = FStandardVideoFormat::GetVideoFormatInfo(SamplingType);
42 Объявляет — const uint32 PixelAlignment = Info.PixelGroupCoverage;
43 Объявляет — const FIntPoint AlignedResolution = UE::RivermaxMediaUtils::Private::GetAlignedResolution(Info, InSize);
44 Объявляет — const uint32 PixelCount = AlignedResolution.X * AlignedResolution.Y;
45 Объявляет — const uint32 PixelGroupCount = PixelCount / PixelAlignment;
46 Объявляет — const uint32 FrameByteCount = PixelGroupCount * Info.PixelGroupSize;
48 Выбор ветви — switch (InPixelFormat)
50   Ветка ERivermaxPixelFormat::YUV422_8bit
52     Записывает в OutBytesPerElement значение sizeof(UE::RivermaxShaders::FRGBToYUV8Bit422CS::FYUV8Bit422Buffer)
53     Выходит из ближайшего цикла или switch — break;
55   Ветка ERivermaxPixelFormat::YUV422_10bit
57     Записывает в OutBytesPerElement значение sizeof(UE::RivermaxShaders::FRGBToYUV10Bit422LittleEndianCS::FYUV10Bit422LEBuffer)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка ERivermaxPixelFormat::RGB_8bit
62     Записывает в OutBytesPerElement значение sizeof(UE::RivermaxShaders::FRGBToRGB8BitCS::FRGB8BitBuffer)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка ERivermaxPixelFormat::RGB_10bit
67     Записывает в OutBytesPerElement значение sizeof(UE::RivermaxShaders::FRGBToRGB10BitCS::FRGB10BitBuffer)
68     Выходит из ближайшего цикла или switch — break;
70   Ветка ERivermaxPixelFormat::RGB_12bit
72     Записывает в OutBytesPerElement значение sizeof(UE::RivermaxShaders::FRGBToRGB12BitCS::FRGB12BitBuffer)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка ERivermaxPixelFormat::RGB_16bit_Float
77     Записывает в OutBytesPerElement значение sizeof(UE::RivermaxShaders::FRGBToRGB16fCS::FRGB16fBuffer)
78     Выходит из ближайшего цикла или switch — break;
83 Записывает в OutElementsPerFrame значение FMath::CeilToInt32((float)FrameByteCount / OutBytesPerElement)
```

<a id="sym-900490"></a>

## URivermaxMediaCapture::GetOutputOptions

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 91 · function

```
UE::RivermaxCore::FRivermaxOutputOptions URivermaxMediaCapture::GetOutputOptions() const
```

AST · строки 91–94

```
93 Возвращает Options
```

<a id="sym-900491"></a>

## URivermaxMediaCapture::GetLastPresentedFrameInformation

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 96 · function

```
void URivermaxMediaCapture::GetLastPresentedFrameInformation(UE::RivermaxCore::FPresentedFrameInfo & OutFrameInfo) const
```

AST · строки 96–103

```
98 Объявляет — using namespace UE::RivermaxCore;
99 Если (Streams[ERivermaxStreamType::ST2110_20].IsValid())
101   Вызывает Streams[ERivermaxStreamType::ST2110_20]->GetLastPresentedFrame(OutFrameInfo)
```

<a id="sym-900492"></a>

## URivermaxMediaCapture::WaitForGPU

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 105 · function

```
void URivermaxMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

AST · строки 105–117

```
107 Если (bIsActive && ShouldCaptureRHIResource())
109   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URivermaxMediaCapture::GPUDirect_WaitForGPU)
110   Цикл с условием — while (!ShaderCompletedRenderingFence->Poll())
112     Вызывает FPlatformProcess::YieldThread()
114   Вызывает ShaderCompletedRenderingFence->Clear()
115   Вызывает GPUWaitCompleteEvent->Trigger()
```

<a id="sym-900493"></a>

## URivermaxMediaCapture::ValidateMediaOutput

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 119 · function

```
bool URivermaxMediaCapture::ValidateMediaOutput() const
```

AST · строки 119–129

```
121 Объявляет — URivermaxMediaOutput* RivermaxMediaOutput = Cast<URivermaxMediaOutput>(MediaOutput);
122 Если (!RivermaxMediaOutput)
124   Вызывает UE_LOGF(LogRivermaxMedia, Error, "Can not start the capture. MediaOutput's class is not supported.")
125   Возвращает false
128 Возвращает true
```

<a id="sym-900494"></a>

## URivermaxMediaCapture::InitializeCapture

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 131 · function

```
bool URivermaxMediaCapture::InitializeCapture()
```

AST · строки 131–137

```
133 Объявляет — URivermaxMediaOutput* RivermaxOutput = CastChecked<URivermaxMediaOutput>(MediaOutput);
134 Объявляет — UE::RivermaxCore::FRivermaxOutputOptions MediaOutputOptions = RivermaxOutput->GenerateStreamOptions();
135 Объявляет — bool bResult = Initialize(MediaOutputOptions);
136 Возвращает bResult
```

<a id="sym-900495"></a>

## URivermaxMediaCapture::UpdateSceneViewportImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 139 · function

```
bool URivermaxMediaCapture::UpdateSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–142

```
141 Возвращает true
```

<a id="sym-900496"></a>

## URivermaxMediaCapture::UpdateRenderTargetImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 144 · function

```
bool URivermaxMediaCapture::UpdateRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–147

```
146 Возвращает true
```

<a id="sym-900497"></a>

## URivermaxMediaCapture::StopCaptureImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 149 · function

```
void URivermaxMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

AST · строки 149–161

```
151 Записывает в bIsActive значение false
153 Перебор — for (TUniquePtr<UE::RivermaxCore::IRivermaxOutputStream>& Stream : Streams)
155   Если (Stream.IsValid())
157     Вызывает Stream->Uninitialize()
158     Вызывает Stream.Reset()
```

<a id="sym-900498"></a>

## URivermaxMediaCapture::ShouldCaptureRHIResource

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 163 · function

```
bool URivermaxMediaCapture::ShouldCaptureRHIResource() const
```

AST · строки 163–172

```
165 Объявляет — using namespace UE::RivermaxCore;
166 Если (Streams[ERivermaxStreamType::ST2110_20].IsValid())
168   Возвращает Streams[ERivermaxStreamType::ST2110_20]->IsGPUDirectSupported()
171 Возвращает false
```

<a id="sym-900499"></a>

## URivermaxMediaCapture::HasFinishedProcessing

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 174 · function

```
bool URivermaxMediaCapture::HasFinishedProcessing() const
```

Возвращает результат Super::HasFinishedProcessing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Super::HasFinishedProcessing()
```

<a id="sym-900500"></a>

## URivermaxMediaCapture::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 179 · function

```
bool URivermaxMediaCapture::Initialize(const UE::RivermaxCore::FRivermaxOutputOptions & InMediaOutputOptions)
```

AST · строки 179–245

```
181 Объявляет — using namespace UE::RivermaxCore;
182 Записывает в Options значение InMediaOutputOptions
183 Записывает в bIsActive значение false
185 Объявляет — IRivermaxCoreModule* Module = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
186 Если (!Module)
188   Возвращает false
191 Объявляет — TArray<char> SDP;
192 Если (!ConfigureCapture() || !UE::RivermaxMediaUtils::Private::StreamOptionsToSDPDescription(Options, SDP))
194   Возвращает false
197 Объявляет — bool bStreamsInitialized = false;
198 Цикл — for (uint8 StreamId = 0; StreamId < ERivermaxStreamType::MAX; ++StreamId)
200   Объявляет — const ERivermaxStreamType StreamType = static_cast<ERivermaxStreamType>(StreamId);
201   Если (Options.GetStreamOptions(StreamType).IsValid())
204     Записывает в Streams[StreamId] значение Module->CreateOutputStream(StreamType, SDP)
206     Если (Streams[StreamId].IsValid())
208       Записывает в bStreamsInitialized значение Streams[StreamId]->Initialize(Options, *this)
209       Если (!bStreamsInitialized)
211         Вызывает UE_LOGF(LogRivermaxMedia, Error, "Couldn't initialize stream ERivermaxStreamType: %d", StreamType)
212         Выходит из ближайшего цикла или switch — break;
215     Иначе
217       Записывает в bStreamsInitialized значение false
218       Вызывает UE_LOGF(LogRivermaxMedia, Error, "Unable to create stream ERivermaxStreamType: %d", StreamType)
219       Выходит из ближайшего цикла или switch — break;
224 Записывает в bIsActive значение bStreamsInitialized
227 Если (bStreamsInitialized == false)
229   Вызывает StopCaptureImpl(false /*bAllowPendingFrameToBeProcess*/)
230   Возвращает false
234 Записывает в ShaderCompletedRenderingFence значение RHICreateGPUFence(TEXT("RmaxRenderingCompleteFence"))
235 Записывает в GPUWaitCompleteEvent значение MakeShareable(FPlatformProcess::GetSynchEventFromPool(true /*bIsManualReset*/), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); })
242 Вызывает GPUWaitCompleteEvent->Trigger()
244 Возвращает bIsActive
```

<a id="sym-900501"></a>

## URivermaxMediaCapture::Initialize::__anonabf8f0670102

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 236 · function

```
URivermaxMediaCapture::Initialize::__anonabf8f0670102(FEvent* EventToDelete)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — []
237 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-900502"></a>

## URivermaxMediaCapture::ConfigureCapture

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 247 · function

```
bool URivermaxMediaCapture::ConfigureCapture() const
```

AST · строки 247–300

```
249 Объявляет — using namespace UE::RivermaxCore;
252 Объявляет — IRivermaxCoreModule* Module = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
253 Если (Module == nullptr)
255   Возвращает false
258 Если (!Module->GetRivermaxManager()->ValidateLibraryIsLoaded())
260   Возвращает false
262 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = StaticCastSharedPtr<FRivermaxVideoOutputOptions>(Options.StreamOptions[ERivermaxStreamType::ST2110_20]);
266 Если (VideoOptions.IsValid())
268   Объявляет — const bool bFoundDevice = Module->GetRivermaxManager()->GetMatchingDevice(VideoOptions->InterfaceAddress, VideoOptions->InterfaceAddress);
269   Если (bFoundDevice == false)
271     Вызывает UE_LOGF(LogRivermaxMedia, Error, "Could not find a matching interface for IP '%ls'", *VideoOptions->InterfaceAddress)
272     Возвращает false
276   Записывает в VideoOptions->Resolution значение GetDesiredSize()
278   Если (VideoOptions->Resolution.X <= 0 || VideoOptions->Resolution.Y <= 0)
280     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Can't start capture. Invalid resolution requested: %dx%d", VideoOptions->Resolution.X, VideoOptions->Resolution.Y)
281     Возвращает false
284   Объявляет — const FVideoFormatInfo Info = FStandardVideoFormat::GetVideoFormatInfo(VideoOptions->PixelFormat);
285   Записывает в VideoOptions->AlignedResolution значение UE::RivermaxMediaUtils::Private::GetAlignedResolution(Info, VideoOptions->Resolution)
288 Объявляет — TSharedPtr<FRivermaxAncOutputOptions> AncOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(Options.StreamOptions[ERivermaxStreamType::ST2110_40_TC]);
290 Если (AncOptions.IsValid())
292   Объявляет — const bool bFoundDevice = Module->GetRivermaxManager()->GetMatchingDevice(AncOptions->InterfaceAddress, AncOptions->InterfaceAddress);
293   Если (bFoundDevice == false)
295     Вызывает UE_LOGF(LogRivermaxMedia, Error, "Could not find a matching interface for IP '%ls'", *AncOptions->InterfaceAddress)
296     Возвращает false
299 Возвращает true
```

<a id="sym-900503"></a>

## URivermaxMediaCapture::AddFrameReservationPass

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 302 · function

```
void URivermaxMediaCapture::AddFrameReservationPass(FRDGBuilder & GraphBuilder)
```

AST · строки 302–331

```
304 Вызывает RHI_BREADCRUMB_EVENT_STAT(GraphBuilder.RHICmdList, Rmax_FrameReservation, "Rmax_FrameReservation")
308 Вызывает GraphBuilder.RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
312 Объявляет — URivermaxMediaCapture* Capturer = this;
313 Вызывает GraphBuilder.RHICmdList.EnqueueLambda([Capturer, FrameCounter = GFrameCounterRenderThread](FRHICommandList& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE(RmaxFrameReservation); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*UE::RivermaxCore::FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[FrameCounter % 10]); using namespace UE::RivermaxCore; if (Capturer->bIsActive) { using namespace UE::RivermaxCore; for (uint8 StreamId = 0; StreamId < ERivermaxStreamType::MAX; ++StreamId) { if (Capturer->Streams[StreamId].IsValid()) { Capturer->Streams[StreamId]->ReserveFrame(FrameCounter); } } } })
```

<a id="sym-900504"></a>

## URivermaxMediaCapture::AddFrameReservationPass::__anonabf8f0670202

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 314 · function

```
URivermaxMediaCapture::AddFrameReservationPass::__anonabf8f0670202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 314–330

```
313 Захват лямбды — [Capturer, FrameCounter = GFrameCounterRenderThread]
315 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxFrameReservation)
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*UE::RivermaxCore::FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[FrameCounter % 10])
318 Объявляет — using namespace UE::RivermaxCore;
319 Если (Capturer->bIsActive)
321   Объявляет — using namespace UE::RivermaxCore;
322   Цикл — for (uint8 StreamId = 0; StreamId < ERivermaxStreamType::MAX; ++StreamId)
324     Если (Capturer->Streams[StreamId].IsValid())
326       Вызывает Capturer->Streams[StreamId]->ReserveFrame(FrameCounter)
```

<a id="sym-900505"></a>

## URivermaxMediaCapture::OnFrameCapturedInternal_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 333 · function

```
void URivermaxMediaCapture::OnFrameCapturedInternal_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 333–362

```
335 Объявляет — using namespace UE::RivermaxCore;
336 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[InBaseData.SourceFrameNumberRenderThread % 10])
338 Объявляет — TSharedPtr<FRivermaxOutputInfoVideo> NewFrameVideo = MakeShared<FRivermaxOutputInfoVideo>();
339 Записывает в NewFrameVideo->Height значение Height
340 Записывает в NewFrameVideo->Width значение Width
341 Записывает в NewFrameVideo->Stride значение BytesPerRow
342 Записывает в NewFrameVideo->CPUBuffer значение InBuffer
343 Записывает в NewFrameVideo->FrameIdentifier значение InBaseData.SourceFrameNumberRenderThread
346 Если (!Streams[ERivermaxStreamType::ST2110_20].IsValid() || Streams[ERivermaxStreamType::ST2110_20]->PushFrame(NewFrameVideo) == false)
348   Вызывает UE_LOGF(LogRivermaxMedia, Verbose, "Failed to push captured frame")
351 Если (Streams[ERivermaxStreamType::ST2110_40_TC].IsValid())
353   Объявляет — TSharedPtr<FRivermaxAncOutputOptions> AncOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(Options.StreamOptions[ERivermaxStreamType::ST2110_40_TC]);
355   Объявляет — TSharedPtr<FRivermaxOutputInfoAncTimecode> NewFrameAnc = MakeShared<FRivermaxOutputInfoAncTimecode>();
356   Записывает в NewFrameAnc->FrameIdentifier значение InBaseData.SourceFrameNumberRenderThread
357   Записывает в NewFrameAnc->Timecode значение InBaseData.SourceFrameTimecode
358   Записывает в NewFrameAnc->FrameRate значение AncOptions->FrameRate
360   Вызывает Streams[ERivermaxStreamType::ST2110_40_TC]->PushFrame(NewFrameAnc)
```

<a id="sym-900506"></a>

## URivermaxMediaCapture::OnRHIResourceCapturedInternal_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 364 · function

```
void URivermaxMediaCapture::OnRHIResourceCapturedInternal_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

AST · строки 364–389

```
366 Объявляет — using namespace UE::RivermaxCore;
367 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[InBaseData.SourceFrameNumberRenderThread % 10])
368 Объявляет — TSharedPtr<FRivermaxOutputInfoVideo> NewFrameVideo = MakeShared<FRivermaxOutputInfoVideo>();
369 Записывает в NewFrameVideo->FrameIdentifier значение InBaseData.SourceFrameNumberRenderThread
370 Записывает в NewFrameVideo->GPUBuffer значение InBuffer
373 Если (!Streams[ERivermaxStreamType::ST2110_20].IsValid() || Streams[ERivermaxStreamType::ST2110_20]->PushFrame(NewFrameVideo) == false)
375   Вызывает UE_LOGF(LogRivermaxMedia, Verbose, "Failed to push captured frame")
378 Если (Streams[ERivermaxStreamType::ST2110_40_TC].IsValid())
380   Объявляет — TSharedPtr<FRivermaxAncOutputOptions> AncOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(Options.StreamOptions[ERivermaxStreamType::ST2110_40_TC]);
382   Объявляет — TSharedPtr<FRivermaxOutputInfoAncTimecode> NewFrameAnc = MakeShared<FRivermaxOutputInfoAncTimecode>();
383   Записывает в NewFrameAnc->FrameIdentifier значение InBaseData.SourceFrameNumberRenderThread
384   Записывает в NewFrameAnc->Timecode значение InBaseData.SourceFrameTimecode
385   Записывает в NewFrameAnc->FrameRate значение AncOptions->FrameRate
387   Вызывает Streams[ERivermaxStreamType::ST2110_40_TC]->PushFrame(NewFrameAnc)
```

<a id="sym-900507"></a>

## URivermaxMediaCapture::OnFrameCaptured_RenderingThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 391 · function

```
void URivermaxMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 391–395

```
393 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URivermaxMediaCapture::OnFrameCaptured_RenderingThread)
394 Вызывает OnFrameCapturedInternal_AnyThread(InBaseData, InUserData, InBuffer, Width, Height, BytesPerRow)
```

<a id="sym-900508"></a>

## URivermaxMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 397 · function

```
void URivermaxMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate &,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

AST · строки 397–401

```
399 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URivermaxMediaCapture::OnRHIResourceCaptured_RenderingThread)
400 Вызывает OnRHIResourceCapturedInternal_AnyThread(InBaseData, InUserData, InBuffer)
```

<a id="sym-900509"></a>

## URivermaxMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 403 · function

```
void URivermaxMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

AST · строки 403–409

```
405 Объявляет — using namespace UE::RivermaxCore;
407 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URivermaxMediaCapture::OnRHIResourceCaptured_AnyThread)
408 Вызывает OnRHIResourceCapturedInternal_AnyThread(InBaseData, InUserData, InBuffer)
```

<a id="sym-900510"></a>

## URivermaxMediaCapture::OnFrameCaptured_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 411 · function

```
void URivermaxMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

AST · строки 411–417

```
413 Объявляет — using namespace UE::RivermaxCore;
415 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URivermaxMediaCapture::OnFrameCaptured_AnyThread)
416 Вызывает OnFrameCapturedInternal_AnyThread(InBaseData, InUserData, InResourceData.Buffer, InResourceData.Width, InResourceData.Height, InResourceData.BytesPerRow)
```

<a id="sym-900511"></a>

## URivermaxMediaCapture::GetCustomOutputSize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 419 · function

```
FIntPoint URivermaxMediaCapture::GetCustomOutputSize(const FIntPoint & InSize) const
```

AST · строки 419–427

```
421 Объявляет — URivermaxMediaOutput* RivermaxOutput = CastChecked<URivermaxMediaOutput>(MediaOutput);
423 Объявляет — uint32 BytesPerElement = 0;
424 Объявляет — uint32 ElementsPerFrame = 0;
425 Вызывает UE::RivermaxMediaCaptureUtil::GetOutputEncodingInfo(RivermaxOutput->VideoStream.PixelFormat, InSize, BytesPerElement, ElementsPerFrame)
426 Возвращает FIntPoint(ElementsPerFrame, 1)
```

<a id="sym-900512"></a>

## URivermaxMediaCapture::GetCustomOutputResourceType

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 429 · function

```
EMediaCaptureResourceType URivermaxMediaCapture::GetCustomOutputResourceType() const
```

AST · строки 429–447

```
431 Объявляет — URivermaxMediaOutput* RivermaxOutput = CastChecked<URivermaxMediaOutput>(MediaOutput);
433 Выбор ветви — switch (RivermaxOutput->VideoStream.PixelFormat)
435   Ветка ERivermaxPixelFormat::YUV422_8bit
436   Ветка ERivermaxPixelFormat::YUV422_10bit
437   Ветка ERivermaxPixelFormat::RGB_8bit
438   Ветка ERivermaxPixelFormat::RGB_10bit
439   Ветка ERivermaxPixelFormat::RGB_12bit
440   Ветка ERivermaxPixelFormat::RGB_16bit_Float
442     Возвращает EMediaCaptureResourceType::Buffer
444   Ветка default
445     Возвращает EMediaCaptureResourceType::Texture
```

<a id="sym-900513"></a>

## URivermaxMediaCapture::GetCustomBufferDescription

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 449 · function

```
FRDGBufferDesc URivermaxMediaCapture::GetCustomBufferDescription(const FIntPoint & InDesiredSize) const
```

AST · строки 449–461

```
451 Объявляет — URivermaxMediaOutput* RivermaxOutput = CastChecked<URivermaxMediaOutput>(MediaOutput);
453 Объявляет — uint32 BytesPerElement = 0;
454 Объявляет — uint32 ElementsPerFrame = 0;
455 Вызывает UE::RivermaxMediaCaptureUtil::GetOutputEncodingInfo(RivermaxOutput->VideoStream.PixelFormat, InDesiredSize, BytesPerElement, ElementsPerFrame)
456 Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, ElementsPerFrame);
459 Обновляет Desc.Usage операцией |= с EBufferUsageFlags::Shared
460 Возвращает Desc
```

<a id="sym-900514"></a>

## URivermaxMediaCapture::OnCustomCapture_RenderingThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 463 · function

```
void URivermaxMediaCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGBufferRef OutputBuffer,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

AST · строки 463–595

```
465 Объявляет — using namespace UE::RivermaxCore;
466 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Rmax_Capture, "Rmax_Capture")
468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(URivermaxMediaCapture::OnCustomCapture_RenderingThread)
469 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FRivermaxTracingUtils::RmaxOutMediaCapturePipeTraceEvents[GFrameCounterRenderThread % 10])
471 Объявляет — using namespace UE::RivermaxShaders;
472 Объявляет — URivermaxMediaOutput* RivermaxOutput = CastChecked<URivermaxMediaOutput>(MediaOutput);
474 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
475 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> StreamOptions = Options.GetStreamOptions<FRivermaxVideoOutputOptions>(ERivermaxStreamType::ST2110_20);
477 Если (!ensure(StreamOptions.IsValid()))
479   Завершает вызов без значения
483 Объявляет — const FIntRect ViewRect(CopyInfo.GetSourceRect());
484 Объявляет — constexpr bool bDoLinearToSRGB = false;
485 Объявляет — const FIntPoint AlignedBufferSize = StreamOptions->AlignedResolution;
486 Объявляет — const FIntVector GroupCount = UE::RivermaxMediaUtils::Private::GetComputeShaderGroupCount(DesiredOutputSize.X);
488 Выбор ветви — switch (RivermaxOutput->VideoStream.PixelFormat)
490   Ветка ERivermaxPixelFormat::YUV422_8bit
492     Объявляет — TShaderMapRef<FRGBToYUV8Bit422CS> ComputeShader(GlobalShaderMap);
493     Объявляет — FRGBToYUV8Bit422CS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InSourceTexture, AlignedBufferSize, ViewRect, DesiredOutputSize, MediaShaders::RgbToYuvRec709Scaled, MediaShaders::YUVOffset8bits, bDoLinearToSRGB, OutputBuffer);
495     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGBAToYUV8Bit422") , ComputeShader , Parameters , GroupCount)
502     Выходит из ближайшего цикла или switch — break;
504   Ветка ERivermaxPixelFormat::YUV422_10bit
506     Объявляет — TShaderMapRef<FRGBToYUV10Bit422LittleEndianCS> ComputeShader(GlobalShaderMap);
507     Объявляет — FRGBToYUV10Bit422LittleEndianCS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InSourceTexture, AlignedBufferSize, ViewRect, DesiredOutputSize, MediaShaders::RgbToYuvRec709Scaled, MediaShaders::YUVOffset10bits, bDoLinearToSRGB, OutputBuffer);
509     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGBAToYUV10Bit422LE") , ComputeShader , Parameters , GroupCount)
516     Выходит из ближайшего цикла или switch — break;
518   Ветка ERivermaxPixelFormat::RGB_8bit
520     Объявляет — TShaderMapRef<FRGBToRGB8BitCS> ComputeShader(GlobalShaderMap);
521     Объявляет — FRGBToRGB8BitCS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InSourceTexture, AlignedBufferSize, ViewRect, DesiredOutputSize, OutputBuffer);
523     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGBAToRGB8Bit") , ComputeShader , Parameters , GroupCount)
530     Выходит из ближайшего цикла или switch — break;
532   Ветка ERivermaxPixelFormat::RGB_10bit
534     Объявляет — TShaderMapRef<FRGBToRGB10BitCS> ComputeShader(GlobalShaderMap);
535     Объявляет — FRGBToRGB10BitCS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InSourceTexture, AlignedBufferSize, ViewRect, DesiredOutputSize, OutputBuffer);
537     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGBAToRGB10Bit") , ComputeShader , Parameters , GroupCount)
544     Выходит из ближайшего цикла или switch — break;
546   Ветка ERivermaxPixelFormat::RGB_12bit
548     Объявляет — TShaderMapRef<FRGBToRGB12BitCS> ComputeShader(GlobalShaderMap);
549     Объявляет — FRGBToRGB12BitCS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InSourceTexture, AlignedBufferSize, ViewRect, DesiredOutputSize, OutputBuffer);
551     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGBAToRGB12Bit") , ComputeShader , Parameters , GroupCount)
558     Выходит из ближайшего цикла или switch — break;
560   Ветка ERivermaxPixelFormat::RGB_16bit_Float
562     Объявляет — TShaderMapRef<FRGBToRGB16fCS> ComputeShader(GlobalShaderMap);
563     Объявляет — FRGBToRGB16fCS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InSourceTexture, AlignedBufferSize, ViewRect, DesiredOutputSize, OutputBuffer);
565     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGBAToRGB16f") , ComputeShader , Parameters , GroupCount)
572     Выходит из ближайшего цикла или switch — break;
577 Если (ShouldCaptureRHIResource())
579   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("RivermaxWriteGPUFence"), ERDGPassFlags::NeverCull, [CompleteFence = ShaderCompletedRenderingFence, InGPUWaitCompleteEvent = GPUWaitCompleteEvent](FRHICommandList& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxWriteGPUFence); // Render thread could get to this point before Fence is reset. This could cause a deadlock, therefore it // is necessary to wait for Sync thread to complete the copy InGPUWaitCompleteEvent->Wait(); InGPUWaitCompleteEvent->Reset(); RHICmdList.WriteGPUFence(CompleteFence); } )
594 Вызывает AddFrameReservationPass(GraphBuilder)
```

<a id="sym-900515"></a>

## URivermaxMediaCapture::OnCustomCapture_RenderingThread::__anonabf8f0670302

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 583 · function

```
URivermaxMediaCapture::OnCustomCapture_RenderingThread::__anonabf8f0670302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 583–590

```
582 Захват лямбды — [CompleteFence = ShaderCompletedRenderingFence, InGPUWaitCompleteEvent = GPUWaitCompleteEvent]
584 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxWriteGPUFence)
587 Вызывает InGPUWaitCompleteEvent->Wait()
588 Вызывает InGPUWaitCompleteEvent->Reset()
589 Вызывает RHICmdList.WriteGPUFence(CompleteFence)
```

<a id="sym-900516"></a>

## URivermaxMediaCapture::GetAnalyticsEventPrefix

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 598 · function

```
FString URivermaxMediaCapture::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.Rivermax". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает TEXT("MediaFramework.Rivermax")
```

<a id="sym-900517"></a>

## URivermaxMediaCapture::GetAnalyticsEventAttributes

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 603 · function

```
void URivermaxMediaCapture::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 603–611

```
605 Вызывает Super::GetAnalyticsEventAttributes(EventName, InOutAttributes)
607 Если (URivermaxMediaOutput* RivermaxOutput = Cast<URivermaxMediaOutput>(MediaOutput))
609   Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("FrameRate"), RivermaxOutput->VideoStream.FrameRate.ToPrettyText().ToString()))
```

<a id="sym-900518"></a>

## URivermaxMediaCapture::IsReadyForFinishDestroy

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 614 · function

```
bool URivermaxMediaCapture::IsReadyForFinishDestroy()
```

Возвращает результат Super::IsReadyForFinishDestroy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает Super::IsReadyForFinishDestroy()
```

<a id="sym-900519"></a>

## URivermaxMediaCapture::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 619 · function

```
void URivermaxMediaCapture::OnInitializationCompleted(bool bHasSucceed)
```

AST · строки 619–625

```
621 Если (GetState() != EMediaCaptureState::Stopped)
623   Вызывает SetState(bHasSucceed ? EMediaCaptureState::Capturing : EMediaCaptureState::Error)
```

<a id="sym-900520"></a>

## URivermaxMediaCapture::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 627 · function

```
void URivermaxMediaCapture::OnStreamError()
```

AST · строки 627–634

```
629 Вызывает UE_LOGF(LogRivermaxMedia, Error, "Outputstream has caught an error. Stopping capture.")
630 Если (GetState() != EMediaCaptureState::Stopped)
632   Вызывает SetState(EMediaCaptureState::Error)
```

<a id="sym-900521"></a>

## URivermaxMediaCapture::OnPreFrameEnqueue

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaCapture.cpp, строка 636 · function

```
void URivermaxMediaCapture::OnPreFrameEnqueue()
```

AST · строки 636–643

```
641 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxOutputSynchronization)
642 Вызывает OnOutputSynchronization.ExecuteIfBound()
```

<a id="sym-900522"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRivermaxMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-900523"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRivermaxMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-900524"></a>

## FRivermaxMediaModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.cpp, строка 10 · function

```
void FRivermaxMediaModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-900525"></a>

## FRivermaxMediaModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.cpp, строка 14 · function

```
void FRivermaxMediaModule::ShutdownModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-900526"></a>

## FRivermaxMediaModule::CreatePlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.cpp, строка 19 · function

```
TSharedPtr<IMediaPlayer> FRivermaxMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 19–22

```
21 Возвращает MakeShared<UE::RivermaxMedia::FRivermaxMediaPlayer>(EventSink)
```

<a id="sym-900527"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FRivermaxMediaModule,RivermaxMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900528"></a>

## FRivermaxMediaModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.h, строка 14 · prototype

```
void FRivermaxMediaModule::StartupModule()
```

[Разбор связанной реализации](symbols-0901.md#sym-900524)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-900529"></a>

## FRivermaxMediaModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.h, строка 15 · prototype

```
void FRivermaxMediaModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0901.md#sym-900525)

<a id="sym-900530"></a>

## FRivermaxMediaModule::CreatePlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaModule.h, строка 18 · prototype

```
TSharedPtr<IMediaPlayer> FRivermaxMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

[Разбор связанной реализации](symbols-0901.md#sym-900526)

<a id="sym-900531"></a>

## URivermaxMediaOutput::Validate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 38 · function

```
bool URivermaxMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 38–46

```
40 Если (!Super::Validate(OutFailureReason))
42   Возвращает false
45 Возвращает true
```

<a id="sym-900532"></a>

## URivermaxMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 48 · function

```
FIntPoint URivermaxMediaOutput::GetRequestedSize() const
```

AST · строки 48–56

```
50 Если (VideoStream.bOverrideResolution)
52   Возвращает VideoStream.Resolution
55 Возвращает UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-900533"></a>

## URivermaxMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 58 · function

```
EPixelFormat URivermaxMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 58–63

```
61 Объявляет — EPixelFormat Result = EPixelFormat::PF_A2B10G10R10;
62 Возвращает Result
```

<a id="sym-900534"></a>

## URivermaxMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 65 · function

```
EMediaCaptureConversionOperation URivermaxMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 65–81

```
67 Объявляет — EMediaCaptureConversionOperation Result = EMediaCaptureConversionOperation::CUSTOM;
68 Выбор ветви — switch (VideoStream.PixelFormat)
70   Ветка ERivermaxPixelFormat::YUV422_8bit
71   Ветка ERivermaxPixelFormat::YUV422_10bit
72   Ветка ERivermaxPixelFormat::RGB_8bit
73   Ветка ERivermaxPixelFormat::RGB_10bit
74   Ветка ERivermaxPixelFormat::RGB_12bit
75   Ветка ERivermaxPixelFormat::RGB_16bit_Float
76   Ветка default
77     Записывает в Result значение EMediaCaptureConversionOperation::CUSTOM
78     Выходит из ближайшего цикла или switch — break;
80 Возвращает Result
```

<a id="sym-900535"></a>

## URivermaxMediaOutput::GetDescriptionString

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 84 · function

```
FString URivermaxMediaOutput::GetDescriptionString() const
```

AST · строки 84–92

```
86 Объявляет — const FIntPoint Size = GetRequestedSize();
87 Возвращает FString::Format(TEXT("{0}x{1} {2} fps {3}"), { Size.X, Size.Y, FString::SanitizeFloat(VideoStream.FrameRate.AsDecimal()), StaticEnum<ERivermaxPixelFormat>()->GetDisplayNameTextByValue(static_cast<int64>(VideoStream.PixelFormat)).ToString() })
```

<a id="sym-900536"></a>

## URivermaxMediaOutput::GetDetailsPanelInfoElements

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 94 · function

```
void URivermaxMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 94–120

```
96 Операция — #define LOCTEXT_NAMESPACE "RivermaxMediaOutput"
97 Объявляет — const FNumberFormattingOptions NumberFormat = FNumberFormattingOptions() .DefaultNoGrouping();
100 Объявляет — const FText ConfigHeader = LOCTEXT("MediaConfigurationHeader", "Media Configuration");
102 Объявляет — const FIntPoint Size = GetRequestedSize();
103 Объявляет — const FText ResolutionText = FText::Format(LOCTEXT("ResolutionFormat", "{0}x{1}"), FText::AsNumber(Size.X, &NumberFormat), FText::AsNumber(Size.Y, &NumberFormat));
104 Объявляет — const FText FramerateText = FText::Format(LOCTEXT("FramerateFormat", "{0} fps"), FText::AsNumber(VideoStream.FrameRate.AsDecimal()));
105 Объявляет — const FText PixelFormatText = StaticEnum<ERivermaxPixelFormat>()->GetDisplayNameTextByValue(static_cast<int64>(VideoStream.PixelFormat));
107 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("ResolutionLabel", "Resolution"), ResolutionText))
108 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("FramerateLabel", "Framerate"), FramerateText))
109 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("PixelFormatLabel", "Pixel Format"), PixelFormatText))
110 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("StreamAddressLabel", "Stream Address"), FText::FromString(VideoStream.StreamAddress)))
111 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("PortLabel", "Port"), FText::AsNumber(VideoStream.Port, &NumberFormat)))
113 Объявляет — const FText VideoSettingsHeader = LOCTEXT("VideoSettingsHeader", "Video Settings");
114 Объявляет — const FText EnabledText = LOCTEXT("Enabled", "Enabled");
115 Объявляет — const FText DisabledText = LOCTEXT("Disabled", "Disabled");
117 Вызывает OutInfoElements.Add(FInfoElement(VideoSettingsHeader, LOCTEXT("GPUDirectLabel", "GPUDirect"), VideoStream.bUseGPUDirect ? EnabledText : DisabledText))
119 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-900537"></a>

## URivermaxMediaOutput::ExportSDP

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 123 · function

```
void URivermaxMediaOutput::ExportSDP(const FString & InPath)
```

AST · строки 123–147

```
125 Объявляет — TArray<char> SDP;
126 Объявляет — UE::RivermaxCore::FRivermaxOutputOptions OutputOptions = GenerateStreamOptions();
128 Объявляет — bool bSaved = false;
129 Если (UE::RivermaxMediaUtils::Private::StreamOptionsToSDPDescription(OutputOptions, SDP))
131   Объявляет — FString SdpString(ANSI_TO_TCHAR(SDP.GetData()));
133   Если (FFileHelper::SaveStringToFile(SdpString, *InPath))
135     Записывает в bSaved значение true
139 Если (bSaved)
141   Вызывает UE_LOGF(LogTemp, Log, "Saved SDP successfully to: %ls", *InPath)
143 Иначе
145   Вызывает UE_LOGF(LogTemp, Error, "Failed to save SDP file: %ls", *InPath)
```

<a id="sym-900538"></a>

## URivermaxMediaOutput::GenerateStreamOptions

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 149 · function

```
UE::RivermaxCore::FRivermaxOutputOptions URivermaxMediaOutput::GenerateStreamOptions() const
```

AST · строки 149–220

```
151 Объявляет — using namespace UE::RivermaxCore;
152 Объявляет — using namespace UE::RivermaxMediaUtils::Private;
154 Объявляет — UE::RivermaxCore::FRivermaxOutputOptions OutOutputOptions;
158 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = StaticCastSharedPtr<FRivermaxVideoOutputOptions>(OutOutputOptions.StreamOptions[ERivermaxStreamType::ST2110_20]);
162 Вызывает check(!VideoOptions.IsValid())
163 Записывает в VideoOptions значение MakeShared<FRivermaxVideoOutputOptions>()
164 Записывает в OutOutputOptions.StreamOptions[ERivermaxStreamType::ST2110_20] значение VideoOptions
166 Записывает в VideoOptions->InterfaceAddress значение VideoStream.InterfaceAddress
167 Записывает в VideoOptions->StreamAddress значение VideoStream.StreamAddress
168 Записывает в VideoOptions->Port значение VideoStream.Port
169 Записывает в VideoOptions->Resolution значение GetRequestedSize()
171 Записывает в VideoOptions->FrameRate значение VideoStream.FrameRate
172 Записывает в OutOutputOptions.NumberOfBuffers значение NumberOfTextureBuffers
173 Записывает в VideoOptions->bUseGPUDirect значение VideoStream.bUseGPUDirect
174 Записывает в OutOutputOptions.AlignmentMode значение MediaOutputAlignmentToRivermaxAlignment(AlignmentMode)
175 Записывает в OutOutputOptions.FrameLockingMode значение UE::RivermaxMediaUtils::Private::MediaOutputFrameLockingToRivermax(FrameLockingMode)
178 Записывает в OutOutputOptions.bDoContinuousOutput значение OutOutputOptions.AlignmentMode == ERivermaxAlignmentMode::AlignmentPoint ? bDoContinuousOutput : false
179 Записывает в OutOutputOptions.bDoFrameCounterTimestamping значение OutOutputOptions.AlignmentMode == ERivermaxAlignmentMode::FrameCreation ? bDoFrameCounterTimestamping : false
181 Записывает в VideoOptions->PixelFormat значение UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType(VideoStream.PixelFormat)
182 Объявляет — const FVideoFormatInfo Info = FStandardVideoFormat::GetVideoFormatInfo(VideoOptions->PixelFormat);
183 Записывает в VideoOptions->AlignedResolution значение GetAlignedResolution(Info, VideoOptions->Resolution)
188 Объявляет — const TMap<ERivermaxAncStreamType, TPair<uint8, uint8>> MapDIDSDID = { { ERivermaxAncStreamType::ST2110_40_TC, {AncTimecodeDID, AncTimecodeSDID}} };
193 Перебор — for (const FRivermaxAncStream & AncStream : AncStreams)
195   Если (AncStream.StreamType == ERivermaxAncStreamType::None || !MapDIDSDID.Contains(AncStream.StreamType))
197     Переходит к следующей итерации — continue;
200   Объявляет — UE::RivermaxCore::ERivermaxStreamType StreamType = static_cast<UE::RivermaxCore::ERivermaxStreamType>(AncStream.StreamType);
201   Объявляет — TSharedPtr<FRivermaxAncOutputOptions> AncOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(OutOutputOptions.StreamOptions[StreamType]);
205   Вызывает check(!AncOptions.IsValid())
207   Объявляет — TPair<uint8, uint8> DIDSDID = MapDIDSDID[AncStream.StreamType];
208   Объявляет — uint8 DID = DIDSDID.Key;
209   Объявляет — uint8 SDID = DIDSDID.Value;
210   Записывает в AncOptions значение MakeShared<FRivermaxAncOutputOptions>(DID, SDID)
211   Записывает в OutOutputOptions.StreamOptions[StreamType] значение AncOptions
213   Записывает в AncOptions->InterfaceAddress значение AncStream.InterfaceAddress
214   Записывает в AncOptions->StreamAddress значение AncStream.StreamAddress
215   Записывает в AncOptions->Port значение AncStream.Port
216   Записывает в AncOptions->FrameRate значение VideoStream.FrameRate
219 Возвращает MoveTemp(OutOutputOptions)
```

<a id="sym-900539"></a>

## URivermaxMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 222 · function

```
UMediaCapture * URivermaxMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 222–230

```
224 Объявляет — UMediaCapture* Result = NewObject<URivermaxMediaCapture>();
225 Если (Result)
227   Вызывает Result->SetMediaOutput(this)
229 Возвращает Result
```

<a id="sym-900540"></a>

## URivermaxMediaOutput::Serialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 232 · function

```
void URivermaxMediaOutput::Serialize(FArchive & Ar)
```

AST · строки 232–236

```
234 Вызывает Super::Serialize(Ar)
235 Вызывает Ar.UsingCustomVersion(FRivermaxMediaOutputCustomVersion::GUID)
```

<a id="sym-900541"></a>

## URivermaxMediaOutput::PostLoad

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 238 · function

```
void URivermaxMediaOutput::PostLoad()
```

AST с фрагментами · строки 238–264

```
240 Вызывает Super::PostLoad()
242 Объявляет — const int32 Version = GetLinkerCustomVersion(FRivermaxMediaOutputCustomVersion::GUID);
243 Если (Version < (int32)ERivermaxMediaOutputVersion::AncTimecode)
245   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VideoStream.bOverrideResolution = bOverrideResolution_DEPRECATED;
247   Записывает в VideoStream.Resolution значение Resolution_DEPRECATED
248   Записывает в VideoStream.FrameRate значение FrameRate_DEPRECATED
249   Записывает в VideoStream.PixelFormat значение PixelFormat_DEPRECATED
250   Записывает в VideoStream.InterfaceAddress значение InterfaceAddress_DEPRECATED
251   Записывает в VideoStream.StreamAddress значение StreamAddress_DEPRECATED
252   Записывает в VideoStream.Port значение Port_DEPRECATED
253   Записывает в VideoStream.bUseGPUDirect значение bUseGPUDirect_DEPRECATED
254   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
257 Если (Version < (int32)ERivermaxMediaOutputVersion::FrameManagementChange)
259   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NumberOfTextureBuffers = PresentationQueueSize_DEPRECATED;
261   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-900542"></a>

## URivermaxMediaOutput::CanEditChange

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 268 · function

```
bool URivermaxMediaOutput::CanEditChange(const FProperty * InProperty) const
```

Возвращает результат Super::CanEditChange с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-900543"></a>

## URivermaxMediaOutput::PostEditChangeChainProperty

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaOutput.cpp, строка 273 · function

```
void URivermaxMediaOutput::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeChainProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-900544"></a>

## DECLARE_GPU_STAT

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 49 · prototype

```
DECLARE_GPU_STAT(RivermaxSource_SampleConversion)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-900545"></a>

## UE::RivermaxMedia::FRivermaxAncSample::SetAncData

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 60 · function

```
void UE::RivermaxMedia::FRivermaxAncSample::SetAncData(uint16 InDID,uint16 InSDID,const TArray<uint16> & InUDWs)
```

AST · строки 60–65

```
62 Записывает в DID значение InDID
63 Записывает в SDID значение InSDID
64 Записывает в UDWs значение InUDWs
```

<a id="sym-900546"></a>

## UE::RivermaxMedia::FRivermaxAncSample::GetDID

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 66 · function

```
uint16 UE::RivermaxMedia::FRivermaxAncSample::GetDID() const
```

AST · строки 66–69

```
68 Возвращает DID
```

<a id="sym-900547"></a>

## UE::RivermaxMedia::FRivermaxAncSample::GetSDID

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 70 · function

```
uint16 UE::RivermaxMedia::FRivermaxAncSample::GetSDID() const
```

AST · строки 70–73

```
72 Возвращает SDID
```

<a id="sym-900548"></a>

## UE::RivermaxMedia::FRivermaxAncSample::GetUserDataWords

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 74 · function

```
const TArray<uint16> & UE::RivermaxMedia::FRivermaxAncSample::GetUserDataWords() const
```

Границы Ctags · строки 74–77

```
76 Возвращает UDWs
```

<a id="sym-900549"></a>

## UE::RivermaxMedia::GetFrameNumberWithAcountedLatency

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 97 · function

```
uint64 UE::RivermaxMedia::GetFrameNumberWithAcountedLatency(int64 InFrameDelay,uint64 FrameNumber)
```

AST · строки 97–101

```
99 Объявляет — const int64 ForcedLatency = CVarRivermaxForcedFramelockLatency.GetValueOnAnyThread();
100 Возвращает (FrameNumber - (uint64)FMath::Clamp(InFrameDelay + ForcedLatency, 0, 1))
```

<a id="sym-900550"></a>

## UE::RivermaxMedia::ConvertFrameNumToSampleIndex

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 103 · function

```
uint8 UE::RivermaxMedia::ConvertFrameNumToSampleIndex(int64 InFrameDelay,uint64 FrameNumber,uint8 InMaxNumVideoFrameBuffer)
```

AST · строки 103–106

```
105 Возвращает (GetFrameNumberWithAcountedLatency(InFrameDelay, FrameNumber)) % InMaxNumVideoFrameBuffer
```

<a id="sym-900551"></a>

## UE::RivermaxMedia::GetCurrentPTPTimeOfDay

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 109 · function

```
FTimespan UE::RivermaxMedia::GetCurrentPTPTimeOfDay()
```

AST · строки 109–138

```
111 Объявляет — FTimespan CurrentTimespan;
113 Объявляет — const int64 NumberOfTicksPerDay = 60 * 60 * 24 * ETimespan::TicksPerSecond;
115 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
116 Если (RivermaxModule && RivermaxModule->GetRivermaxManager())
119   Записывает в CurrentTimespan значение FTimespan(RivermaxModule->GetRivermaxManager()->GetTime() / ETimespan::NanosecondsPerTick)
120   Объявляет — UTimecodeProvider* Provider = GEngine->GetTimecodeProvider();
123   Если (Provider && Provider->GetName().Contains("RivermaxTimecodeProvider"))
125     Объявляет — URivermaxTimecodeProvider* RmaxTimecodeProvider = static_cast<URivermaxTimecodeProvider*>(Provider);
126     Обновляет CurrentTimespan операцией -= с FTimespan(0, 0, RmaxTimecodeProvider->UTCSecondsOffset)
128   Иначе
130     Вызывает UE_CALL_ONCE([&] { UE_LOGF(LogRivermaxMedia, Warning, "Rivermax Timecode provider is required for accurate playback."); })
134   Записывает в CurrentTimespan значение FTimespan(CurrentTimespan.GetTicks() % NumberOfTicksPerDay)
137 Возвращает CurrentTimespan
```

<a id="sym-900552"></a>

## UE::RivermaxMedia::GetCurrentPTPTimeOfDay::__anon23896da00102

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 130 · function

```
UE::RivermaxMedia::GetCurrentPTPTimeOfDay::__anon23896da00102
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [&]
130 Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Rivermax Timecode provider is required for accurate playback.")
```

<a id="sym-900553"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FRivermaxMediaPlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 142 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::FRivermaxMediaPlayer(IMediaEventSink & InEventSink)
```

AST · строки 142–147

```
143 Инициализирует — : Super(InEventSink) , RivermaxThreadNewState(EMediaState::Closed) , VideoTextureSamplePool(MakeUnique<FRivermaxMediaTextureSamplePool>())
146 Пустое тело функции.
```

<a id="sym-900554"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::~FRivermaxMediaPlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 149 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::~FRivermaxMediaPlayer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Close()
```

<a id="sym-900555"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::Open

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 163 · function

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

AST · строки 163–251

```
165 Если (!Super::Open(Url, Options))
167   Записывает в RivermaxThreadNewState значение EMediaState::Error
168   Возвращает false
173 Записывает в DesiredPixelFormat значение (ERivermaxPixelFormat)Options->GetMediaOption(RivermaxMediaOption::PixelFormat, (int64)ERivermaxPixelFormat::RGB_8bit)
174 Объявляет — const bool bOverrideResolution = Options->GetMediaOption(RivermaxMediaOption::OverrideResolution, false);
175 Записывает в bFollowsStreamResolution значение !bOverrideResolution
178 Объявляет — IRivermaxCoreModule* Module = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
179 Если (Module && ConfigureStream(Options))
182   Объявляет — TArray<char> SDP;
185   Записывает в InputStream значение Module->CreateInputStream(UE::RivermaxCore::ERivermaxStreamType::ST2110_20, SDP)
189 Если (!bFollowsStreamResolution)
191   Записывает в StreamResolution значение StreamOptions.EnforcedResolution
194 Записывает в VideoTrackFormat.Dim значение FIntPoint::ZeroValue
196 Записывает в CurrentState значение EMediaState::Preparing
197 Записывает в RivermaxThreadNewState значение EMediaState::Preparing
199 Если (InputStream == nullptr || !InputStream->Initialize(StreamOptions, *this))
201   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Failed to initialize Rivermax input stream.")
202   Записывает в RivermaxThreadNewState значение EMediaState::Error
203   Вызывает InputStream.Reset()
204   Возвращает false
208 Если (Module)
210   Если (const URivermaxMediaSource* RivermaxSource = Cast<URivermaxMediaSource>(Options->ToUObject()))
212     Перебор — for (const FRivermaxAncStream& AncStreamConfig : RivermaxSource->AncStreams)
214       Если (AncStreamConfig.StreamType == ERivermaxAncStreamType::None)
216         Переходит к следующей итерации — continue;
219       Объявляет — const UE::RivermaxCore::ERivermaxStreamType AncType = static_cast<UE::RivermaxCore::ERivermaxStreamType>(AncStreamConfig.StreamType);
221       Объявляет — TArray<char> AncSDP;
222       Объявляет — TUniquePtr<IRivermaxInputStream> NewAncInputStream = Module->CreateInputStream(AncType, AncSDP);
223       Если (NewAncInputStream)
225         Объявляет — FRivermaxInputStreamOptions AncOptions;
226         Записывает в AncOptions.InterfaceAddress значение AncStreamConfig.InterfaceAddress
227         Записывает в AncOptions.StreamAddress значение AncStreamConfig.StreamAddress
228         Записывает в AncOptions.Port значение static_cast<uint32>(AncStreamConfig.Port)
229         Записывает в AncOptions.FrameRate значение StreamOptions.FrameRate
230         Записывает в AncOptions.bUseGPUDirect значение false
232         Объявляет — TUniquePtr<FAncStreamListener> NewListener = MakeUnique<FAncStreamListener>(*this);
233         Если (NewAncInputStream->Initialize(AncOptions, *NewListener))
235           Вызывает AncInputStreams.Add(MoveTemp(NewAncInputStream))
236           Вызывает AncStreamListeners.Add(MoveTemp(NewListener))
238         Иначе
240           Вызывает UE_LOG(LogRivermaxMedia, Warning, TEXT("Failed to initialize ANC input stream."))
248 Вызывает SetupSampleChannels()
250 Возвращает true
```

<a id="sym-900556"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::Close

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 253 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::Close()
```

AST · строки 253–279

```
255 Записывает в RivermaxThreadNewState значение EMediaState::Closed
257 Вызывает WaitForPendingTasks()
259 Перебор — for (TUniquePtr<IRivermaxInputStream>& AncStream : AncInputStreams)
261   Если (AncStream)
263     Вызывает AncStream->Uninitialize()
266 Вызывает AncInputStreams.Reset()
267 Вызывает AncStreamListeners.Reset()
269 Если (InputStream)
271   Вызывает InputStream->Uninitialize()
272   Вызывает InputStream.Reset()
275 Вызывает Samples->FlushSamples()
276 Вызывает VideoTextureSamplePool.Reset()
278 Вызывает Super::Close()
```

<a id="sym-900557"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetPlayerPluginGUID

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 281 · function

```
FGuid UE::RivermaxMedia::FRivermaxMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 281–285

```
283 Объявляет — static FGuid PlayerPluginGUID(0xF537595A, 0x8E8D452B, 0xB8C05707, 0x6B334234);
284 Возвращает PlayerPluginGUID
```

<a id="sym-900558"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetDisplayIcon

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 289 · function

```
const FSlateBrush * UE::RivermaxMedia::FRivermaxMediaPlayer::GetDisplayIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 289–293

```
292 Возвращает nullptr
```

<a id="sym-900559"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 296 · function

```
TSharedPtr<IRivermaxVideoSample> UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameRequested(const FRivermaxInputVideoFrameDescriptor & FrameInfo)
```

AST · строки 296–375

```
298 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::FrameRequested %u"), (FrameInfo.FrameNumber)))
301 Если (!IsReadyToPlay())
303   Возвращает nullptr
306 Если (FrameInfo.VideoBufferSize > 0)
308   Объявляет — TSharedPtr<FRivermaxMediaTextureSample> Sample;
309   Если (IS_FRAMELOCKED())
312     Если (FrameInfo.FrameNumber > LastFrameToAttemptReception + 1)
315       Цикл — for (uint64 PreviousFrameNumber = LastFrameToAttemptReception; PreviousFrameNumber < FrameInfo.FrameNumber; PreviousFrameNumber++)
317         Объявляет — TSharedPtr<FRivermaxMediaTextureSample> PreviousSample = FrameLockedSamples[FRAME_NUM_TO_INDEX(PreviousFrameNumber)];
318         Если (PreviousSample->IsBeingRendered())
321           Вызывает PreviousSample->SetFrameNumber(PreviousFrameNumber)
324           Вызывает PreviousSample->SetReceptionState(IRivermaxSample::ESampleState::ReceptionError)
327           Вызывает PreviousSample->GetSampleReceivedEvent()->Trigger()
332     Записывает в Sample значение FrameLockedSamples[FRAME_NUM_TO_INDEX(FrameInfo.FrameNumber)]
334   Иначе
336     Записывает в Sample значение VideoTextureSamplePool->AcquireShared(false /*NoAllocation*/)
340   Если (!Sample.IsValid())
342     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Failed to provide a frame for incoming frame %u with timestamp %u", FrameInfo.FrameNumber, FrameInfo.Timestamp)
343     Возвращает nullptr
348   Если (Sample->GetReceptionState() != IRivermaxVideoSample::ESampleState::Idle)
350     Объявляет — const TCHAR*& SampleStateString = FRivermaxMediaTextureSample::SampleStateToStringRef(Sample->GetReceptionState());
351     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "The sample hasn't completed it's cycle. The frame number of the incomplete Sample: %llu Frame Number of the sample about to be received: %u, State: %ls", Sample->GetFrameNumber(), FrameInfo.FrameNumber, SampleStateString)
356   Если (LastFrameToAttemptReception == FrameInfo.FrameNumber)
358     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "The same frame number has been received twice in a row. Frame Number: %u, Timestamp: %u", FrameInfo.FrameNumber, FrameInfo.Timestamp)
361   Вызывает UE_LOGF(LogRivermaxMedia, Verbose, "Starting to receive frame '%u' with timestamp %u", FrameInfo.FrameNumber, FrameInfo.Timestamp)
364   Записывает в Sample->FrameReceptionStart значение GetCurrentPTPTimeOfDay()
366   Вызывает Sample->SetReceptionState(IRivermaxSample::ESampleState::ReadyForReception)
367   Вызывает Sample->SetFrameNumber(FrameInfo.FrameNumber)
368   Записывает в Sample->RTPTimestamp значение FrameInfo.Timestamp
369   Записывает в LastFrameToAttemptReception значение FrameInfo.FrameNumber
371   Возвращает Sample
374 Возвращает nullptr
```

<a id="sym-900560"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 378 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceived(TSharedPtr<IRivermaxVideoSample> InReceivedVideoFrame)
```

AST · строки 378–414

```
380 Если (!IsReadyToPlay())
382   Завершает вызов без значения
385 Объявляет — TSharedPtr<FRivermaxMediaTextureSample> Sample = StaticCastSharedPtr<FRivermaxMediaTextureSample>(InReceivedVideoFrame);
386 Вызывает check(Sample.IsValid())
388 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::OnVideoFrameReceived %llu"), (Sample->GetFrameNumber())))
392 Объявляет — FScopeLock Lock(&PendingAncDataLock);
393 Если (const FVideoFrameAncData* AncData = PendingAncData.Find(Sample->RTPTimestamp))
395   Вызывает Sample->SetTimecode(AncData->Timecode)
396   Вызывает PendingAncData.Remove(Sample->RTPTimestamp)
400 Если (!IS_FRAMELOCKED())
402   Вызывает Samples->AddVideo(Sample.ToSharedRef())
404 Иначе
406   Вызывает Sample->GetSampleReceivedEvent()->Trigger()
409 Вызывает Sample->SetReceptionState(IRivermaxSample::ESampleState::Received)
412 Записывает в Sample->FrameReceptionEnd значение GetCurrentPTPTimeOfDay()
```

<a id="sym-900561"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::TickInput

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 416 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 416–464

```
419 Объявляет — EMediaState NewState = RivermaxThreadNewState;
421 Если (NewState != CurrentState)
423   Записывает в CurrentState значение NewState
424   Если (CurrentState == EMediaState::Playing)
426     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
427     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
428     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
430   Иначе
430     Если (NewState == EMediaState::Error)
432       Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
433       Вызывает Close()
437 Если (CurrentState != EMediaState::Playing)
439   Завершает вызов без значения
443 Объявляет — FIntPoint CachedStreamResolution;
445 Объявляет — FScopeLock Lock(&StreamResolutionCriticalSection);
446 Записывает в CachedStreamResolution значение StreamResolution
449 Если (VideoTrackFormat.Dim != CachedStreamResolution)
451   Вызывает UE_LOGF(LogRivermaxMedia, Log, "Player needs to apply newly detected stream resolution : %dx%d", CachedStreamResolution.X, CachedStreamResolution.Y)
454   Вызывает WaitForPendingTasks()
456   Вызывает AllocateBuffers(CachedStreamResolution)
458   Записывает в VideoTrackFormat.Dim значение CachedStreamResolution
463 Вызывает TickTimeManagement()
```

<a id="sym-900562"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::IsHardwareReady

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 468 · function

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::IsHardwareReady() const
```

AST · строки 468–471

```
470 Возвращает (RivermaxThreadNewState == EMediaState::Playing) || (RivermaxThreadNewState == EMediaState::Paused)
```

<a id="sym-900563"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SetupSampleChannels

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 473 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::SetupSampleChannels()
```

AST · строки 473–480

```
475 Объявляет — FMediaIOSamplingSettings VideoSettings = BaseSettings;
476 Записывает в VideoSettings.BufferSize значение kMaxNumVideoFrameBuffer
479 Вызывает Samples->InitializeVideoBuffer(VideoSettings)
```

<a id="sym-900564"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::CreateTextureSampleConverter

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 482 · function

```
TSharedPtr<FMediaIOCoreTextureSampleConverter> UE::RivermaxMedia::FRivermaxMediaPlayer::CreateTextureSampleConverter() const
```

AST · строки 482–485

```
484 Возвращает MakeShared<FRivermaxMediaTextureSampleConverter>()
```

<a id="sym-900565"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::AcquireTextureSample_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 487 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> UE::RivermaxMedia::FRivermaxMediaPlayer::AcquireTextureSample_AnyThread() const
```

AST · строки 487–502

```
490 Если ((Samples->NumVideoSamples() > 0 || IsJustInTimeRenderingEnabled()) && ProxySampleDummy.IsValid())
492   Объявляет — FScopeLock Lock(&ProxySampleAccessCriticalSection);
494   Объявляет — TSharedPtr<FRivermaxMediaTextureSample> SampleToReturn = MakeShared<FRivermaxMediaTextureSample>();
495   Вызывает SampleToReturn->CopyConfiguration(ProxySampleDummy)
496   Возвращает SampleToReturn
498 Иначе
500   Возвращает nullptr
```

<a id="sym-900566"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventPrefix

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 505 · function

```
FString UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.Rivermax". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает TEXT("MediaFramework.Rivermax")
```

<a id="sym-900567"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventAttributes

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 510 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 510–515

```
512 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionWidth"), FString::Printf(TEXT("%d"), StreamResolution.X)))
513 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionHeight"), FString::Printf(TEXT("%d"), StreamResolution.Y)))
514 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("FrameRate"), *VideoFrameRate.ToPrettyText().ToString()))
```

<a id="sym-900568"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 518 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnInitializationCompleted(const FRivermaxInputInitializationResult & Result)
```

AST · строки 518–522

```
520 Записывает в RivermaxThreadNewState значение Result.bHasSucceed ? EMediaState::Playing : EMediaState::Error
521 Записывает в bStreamSupportsGPUDirect значение Result.bIsGPUDirectSupported
```

<a id="sym-900569"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::ConfigureStream

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 524 · function

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::ConfigureStream(const IMediaOptions * Options)
```

AST · строки 524–555

```
526 Объявляет — using namespace UE::RivermaxCore;
529 Объявляет — IRivermaxCoreModule* Module = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
530 Если (Module == nullptr)
532   Возвращает false
535 Объявляет — const FString DesiredInterface = Options->GetMediaOption(RivermaxMediaOption::InterfaceAddress, FString());
536 Объявляет — const bool bFoundDevice = Module->GetRivermaxManager()->GetMatchingDevice(DesiredInterface, StreamOptions.InterfaceAddress);
537 Если (bFoundDevice == false)
539   Вызывает UE_LOGF(LogRivermaxMedia, Error, "Could not find a matching interface for IP '%ls'", *DesiredInterface)
540   Возвращает false
543 Записывает в StreamOptions.StreamAddress значение Options->GetMediaOption(RivermaxMediaOption::StreamAddress, FString())
544 Записывает в StreamOptions.Port значение Options->GetMediaOption(RivermaxMediaOption::Port, (int64)0)
545 Записывает в StreamOptions.bUseGPUDirect значение Options->GetMediaOption(RivermaxMediaOption::UseGPUDirect, false)
546 Записывает в StreamOptions.FrameRate значение VideoFrameRate
547 Записывает в StreamOptions.PixelFormat значение UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType(DesiredPixelFormat)
548 Объявляет — const FVideoFormatInfo FormatInfo = FStandardVideoFormat::GetVideoFormatInfo(StreamOptions.PixelFormat);
549 Объявляет — const uint32 PixelAlignment = FormatInfo.PixelGroupCoverage;
550 Объявляет — const uint32 AlignedHorizontalResolution = (VideoTrackFormat.Dim.X % PixelAlignment) ? VideoTrackFormat.Dim.X + (PixelAlignment - (VideoTrackFormat.Dim.X % PixelAlignment)) : VideoTrackFormat.Dim.X;
551 Записывает в StreamOptions.EnforcedResolution значение FIntPoint(AlignedHorizontalResolution, VideoTrackFormat.Dim.Y)
552 Записывает в StreamOptions.bEnforceVideoFormat значение !bFollowsStreamResolution
554 Возвращает true
```

<a id="sym-900570"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::AllocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 557 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::AllocateBuffers(const FIntPoint & InResolution)
```

AST · строки 557–619

```
559 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRivermaxMediaPlayer::AllocateBuffers)
560 Объявляет — using namespace UE::RivermaxCore;
561 Объявляет — using namespace UE::RivermaxMediaUtils::Private;
563 Вызывает Samples->FlushSamples()
566 Вызывает Samples->SetSampleBufferSize(FrameDelay + 1)
568 Если (VideoTextureSamplePool.IsValid())
570   Вызывает VideoTextureSamplePool->Reset()
573 Записывает в VideoTextureSamplePool значение MakeUnique<FRivermaxMediaTextureSamplePool>()
575 Объявляет — TSharedPtr<FRivermaxMediaTextureSample> NewSample;
578 Объявляет — TArray<TSharedPtr<FRivermaxMediaTextureSample>> TempStorage;
580 Цикл — for (int32 Index = 0; Index < kMaxNumVideoFrameBuffer; Index++)
582   Записывает в NewSample значение VideoTextureSamplePool->AcquireShared(true /*Allocate New*/)
583   Вызывает NewSample->InitializeGPUBuffer(InResolution, DesiredPixelFormat, bStreamSupportsGPUDirect)
584   Записывает в NewSample->SampleConversionFence значение RHICreateGPUFence(*FString::Printf(TEXT("RmaxConversionDoneFence_%02d"), Index))
586   Вызывает NewSample->SetReceptionState(IRivermaxSample::ESampleState::Idle)
587   Вызывает NewSample->SetInputFormat(DesiredPixelFormat)
588   Если (IS_FRAMELOCKED())
590     Записывает в FrameLockedSamples[Index] значение NewSample
592   Иначе
594     Вызывает TempStorage.Add(NewSample)
599 Вызывает TempStorage.Empty()
602 Вызывает ENQUEUE_RENDER_COMMAND(FRivermaxMediaTextureSample)( [NewSample, Resolution = InResolution, this](FRHICommandListImmediate& RHICmdList) { FScopeLock Lock(&ProxySampleAccessCriticalSection); ProxySampleDummy = MakeShared<FRivermaxMediaTextureSample>(); ProxySampleDummy->SetTexture(CreateIntermediateRenderTarget(RHICmdList, Resolution, NewSample->GetPixelFormat(), NewSample->IsOutputSrgb())); ProxySampleDummy->SetProperties(NewSample->GetStride(), VideoTrackFormat.Dim.X, VideoTrackFormat.Dim.Y, NewSample->GetFormat(), FTimespan(0), FFrameRate(), FTimecode(), SourceColorSettings); })
614 Объявляет — FRenderCommandFence RenderFence;
615 Вызывает RenderFence.BeginFence()
616 Вызывает RenderFence.Wait()
617 Вызывает VideoTextureSamplePool->Tick()
```

<a id="sym-900571"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::AllocateBuffers::__anon23896da00202

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 604 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::AllocateBuffers::__anon23896da00202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 604–610

```
603 Захват лямбды — [NewSample, Resolution = InResolution, this]
605 Объявляет — FScopeLock Lock(&ProxySampleAccessCriticalSection);
607 Записывает в ProxySampleDummy значение MakeShared<FRivermaxMediaTextureSample>()
608 Вызывает ProxySampleDummy->SetTexture(CreateIntermediateRenderTarget(RHICmdList, Resolution, NewSample->GetPixelFormat(), NewSample->IsOutputSrgb()))
609 Вызывает ProxySampleDummy->SetProperties(NewSample->GetStride(), VideoTrackFormat.Dim.X, VideoTrackFormat.Dim.Y, NewSample->GetFormat(), FTimespan(0), FFrameRate(), FTimecode(), SourceColorSettings)
```

<a id="sym-900572"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 621 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnStreamError()
```

AST · строки 621–626

```
624 Вызывает UE_LOGF(LogRivermaxMedia, Error, "Stream caught an error. Player will stop.")
625 Записывает в RivermaxThreadNewState значение EMediaState::Error
```

<a id="sym-900573"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::CreateIntermediateRenderTarget

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 628 · function

```
TRefCountPtr<FRHITexture> UE::RivermaxMedia::FRivermaxMediaPlayer::CreateIntermediateRenderTarget(FRHICommandListImmediate & RHICmdList,const FIntPoint & InDim,EPixelFormat InPixelFormat,bool bInSRGB)
```

AST · строки 628–654

```
630 Объявляет — TRefCountPtr<FRHITexture> TextureToReturn;
632 Объявляет — ETextureCreateFlags OutputCreateFlags = (bInSRGB ? TexCreate_SRGB : TexCreate_None) | TexCreate_UAV;
633 Обновляет OutputCreateFlags операцией |= с TexCreate_UAV
634 Обновляет OutputCreateFlags операцией |= с ETextureCreateFlags::RenderTargetable
637 Объявляет — const static FLazyName ClassName(TEXT("FRivermaxMediaTextureSample"));
638 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FRivermaxMediaTextureOutput")) .SetExtent(InDim) .SetFormat(InPixelFormat) //.SetNumMips(1) .SetFlags(OutputCreateFlags | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding(FLinearColor::Red)) .SetClassName(ClassName) .SetOwnerName(*GetMediaName().ToString());
649 Записывает в TextureToReturn значение RHICmdList.CreateTexture(Desc)
651 Вызывает TextureToReturn->SetName(TEXT("RivermaxMediaTexture"))
652 Вызывает TextureToReturn->SetOwnerName(*GetMediaName().ToString())
653 Возвращает MoveTemp(TextureToReturn)
```

<a id="sym-900574"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::JustInTimeSampleRender_RenderThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 656 · function

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::JustInTimeSampleRender_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDestinationTexture,TSharedPtr<FMediaIOCoreTextureSampleBase> & InJITRProxySample)
```

AST · строки 656–847

```
659 Записывает в InDestinationTexture значение ProxySampleDummy->GetTexture()
660 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxPlayerLateUpdate)
661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::StartingRender %llu"), (GFrameCounterRenderThread)))
664 Вызывает check(LastEngineRTFrameThatUpdatedJustInTime != GFrameCounterRenderThread)
665 Записывает в LastEngineRTFrameThatUpdatedJustInTime значение GFrameCounterRenderThread
667 Объявляет — FFrameInfo FrameInformation;
668 Записывает в FrameInformation.RequestedTimecode значение InJITRProxySample->GetTimecode().Get(FTimecode())
669 Записывает в FrameInformation.SampleTimespan значение InJITRProxySample->GetTime().Time
670 Записывает в FrameInformation.EvaluationOffset значение InJITRProxySample->GetEvaluationOffsetInSeconds()
671 Записывает в FrameInformation.FrameNumber значение GFrameCounterRenderThread
673 Объявляет — TSharedPtr<FRivermaxMediaTextureSample> SamplePtr = StaticCastSharedPtr<FRivermaxMediaTextureSample>(PickSampleToRender_RenderThread(FrameInformation));
674 Если (!SamplePtr.IsValid())
676   Вызывает UE_LOGF(LogRivermaxMedia, Verbose, "Couldn't find a sample to render for frame %u.", FrameInformation.FrameNumber)
677   Возвращает false
680 Если (!InDestinationTexture.IsValid())
682   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Couldn't find texture to render into for sample %llu.", SamplePtr->GetFrameNumber())
683   Возвращает false
687 Если (!SamplePtr->TryLockForRendering())
689   Если (IS_FRAMELOCKED())
691     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Framelocked sample %llu was still rendering when we expected to reuse its location.", SamplePtr->GetFrameNumber())
692     Возвращает false
694   Иначе
696     Вызывает UE_LOGF(LogRivermaxMedia, Verbose, "Sample %llu was either already rendered or is already being rendered.", SamplePtr->GetFrameNumber())
697     Возвращает false
701 Объявляет — FSampleConverterOperationSetup ConverterSetup;
702 Вызывает SampleUploadSetupTaskThreadMode(SamplePtr, ConverterSetup)
705 Если (ConverterSetup.GetGPUBufferFunc == nullptr)
707   Вызывает ensureMsgf(false, TEXT("Rivermax player late update succeeded but didn't provide any source data."))
708   Возвращает false
711 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
712 Если (ConverterSetup.PreConvertFunc)
714   Вызывает ConverterSetup.PreConvertFunc(GraphBuilder)
717 Объявляет — using namespace UE::RivermaxShaders;
718 Объявляет — using namespace UE::RivermaxMediaUtils::Private;
720 Объявляет — const FSourceBufferDesc SourceBufferDesc = GetBufferDescription(VideoTrackFormat.Dim, SamplePtr->GetInputFormat());
722 Объявляет — FRDGBufferRef InputBuffer;
724 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, RivermaxSource_SampleConversion, "RivermaxSource_SampleConversion")
725 Вызывает SCOPED_DRAW_EVENT(GraphBuilder.RHICmdList, Rivermax_SampleConverter)
727 Объявляет — FRDGTextureRef OutputResource = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InDestinationTexture, TEXT("RivermaxMediaTextureOutputResource")));
729 Записывает в InputBuffer значение GraphBuilder.RegisterExternalBuffer(ConverterSetup.GetGPUBufferFunc(), TEXT("RMaxGPUBuffer"))
731 Объявляет — const FIntPoint ProcessedOutputDimension = { (int32)SourceBufferDesc.NumberOfElements, 1 };
732 Объявляет — const FIntVector GroupCount = UE::RivermaxMediaUtils::Private::GetComputeShaderGroupCount(SourceBufferDesc.NumberOfElements);
733 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
736 Выбор ветви — switch (SamplePtr->GetInputFormat())
738   Ветка ERivermaxPixelFormat::YUV422_8bit
740     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxSampleConverter::YUV8ShaderSetup)
742     Объявляет — const FMatrix YUVToRGBMatrix = SamplePtr->GetYUVToRGBMatrix();
743     Объявляет — const FVector YUVOffset(MediaShaders::YUVOffset8bits);
744     Объявляет — TShaderMapRef<FYUV8Bit422ToRGBACS> ComputeShader(GlobalShaderMap);
745     Объявляет — FYUV8Bit422ToRGBACS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InputBuffer, OutputResource, YUVToRGBMatrix, YUVOffset, ProcessedOutputDimension.X, ProcessedOutputDimension.Y);
747     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("YUV8Bit422ToRGBA") , ComputeShader , Parameters , GroupCount)
753     Выходит из ближайшего цикла или switch — break;
755   Ветка ERivermaxPixelFormat::YUV422_10bit
757     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxSampleConverter::YUV10ShaderSetup)
759     Объявляет — const FMatrix YUVToRGBMatrix = SamplePtr->GetYUVToRGBMatrix();
760     Объявляет — const FVector YUVOffset(MediaShaders::YUVOffset10bits);
761     Объявляет — TShaderMapRef<FYUV10Bit422ToRGBACS> ComputeShader(GlobalShaderMap);
762     Объявляет — FYUV10Bit422ToRGBACS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InputBuffer, OutputResource, YUVToRGBMatrix, YUVOffset, ProcessedOutputDimension.X, ProcessedOutputDimension.Y);
764     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("YUV10Bit422ToRGBA") , ComputeShader , Parameters , GroupCount)
770     Выходит из ближайшего цикла или switch — break;
772   Ветка ERivermaxPixelFormat::RGB_8bit
774     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxSampleConverter::RGB8ShaderSetup)
776     Объявляет — TShaderMapRef<FRGB8BitToRGBA8CS> ComputeShader(GlobalShaderMap);
777     Объявляет — FRGB8BitToRGBA8CS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InputBuffer, OutputResource, ProcessedOutputDimension.X, ProcessedOutputDimension.Y);
779     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGB8BitToRGBA8") , ComputeShader , Parameters , GroupCount)
785     Выходит из ближайшего цикла или switch — break;
787   Ветка ERivermaxPixelFormat::RGB_10bit
789     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxSampleConverter::RGB10ShaderSetup)
791     Объявляет — TShaderMapRef<FRGB10BitToRGBA10CS> ComputeShader(GlobalShaderMap);
792     Объявляет — FRGB10BitToRGBA10CS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InputBuffer, OutputResource, ProcessedOutputDimension.X, ProcessedOutputDimension.Y);
794     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGB10BitToRGBA") , ComputeShader , Parameters , GroupCount)
800     Выходит из ближайшего цикла или switch — break;
802   Ветка ERivermaxPixelFormat::RGB_12bit
804     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxSampleConverter::RGB12ShaderSetup)
806     Объявляет — TShaderMapRef<FRGB12BitToRGBA12CS> ComputeShader(GlobalShaderMap);
807     Объявляет — FRGB12BitToRGBA12CS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InputBuffer, OutputResource, ProcessedOutputDimension.X, ProcessedOutputDimension.Y);
809     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGB12BitToRGBA") , ComputeShader , Parameters , GroupCount)
815     Выходит из ближайшего цикла или switch — break;
817   Ветка ERivermaxPixelFormat::RGB_16bit_Float
819     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RivermaxSampleConverter::RGB16FloatShaderSetup)
821     Объявляет — TShaderMapRef<FRGB16fBitToRGBA16fCS> ComputeShader(GlobalShaderMap);
822     Объявляет — FRGB16fBitToRGBA16fCS::FParameters* Parameters = ComputeShader->AllocateAndSetParameters(GraphBuilder, InputBuffer, OutputResource, ProcessedOutputDimension.X, ProcessedOutputDimension.Y);
824     Вызывает FComputeShaderUtils::AddPass( GraphBuilder , RDG_EVENT_NAME("RGB16fBitToRGBA") , ComputeShader , Parameters , GroupCount)
830     Выходит из ближайшего цикла или switch — break;
832   Ветка default
834     Вызывает ensureMsgf(false, TEXT("Unhandled pixel format (%d) given to Rivermax MediaSample converter"), EnumToUnderlyingType(SamplePtr->GetInputFormat()))
835     Возвращает false
840 Если (ConverterSetup.PostConvertFunc)
842   Вызывает ConverterSetup.PostConvertFunc(GraphBuilder)
845 Вызывает GraphBuilder.Execute()
846 Возвращает true
```

<a id="sym-900575"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderFramelocked_RenderThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 849 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderFramelocked_RenderThread(const FFrameInfo & InFrameInformation)
```

AST · строки 849–855

```
852 Объявляет — TSharedPtr<FRivermaxMediaTextureSample> Sample = FrameLockedSamples[TO_EXPECTED_SAMPLE_INDEX(InFrameInformation.FrameNumber)];
854 Возвращает Sample
```

<a id="sym-900576"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderForTimeSynchronized_RenderThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 857 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderForTimeSynchronized_RenderThread(const FFrameInfo & InFrameInformation)
```

AST · строки 857–982

```
860 Объявляет — const bool bTimecodeTarget = (EvaluationType == EMediaIOSampleEvaluationType::Timecode && InFrameInformation.RequestedTimecode != FTimecode());
862 Объявляет — FTimespan TargetSampleTimespan;
863 Если (bTimecodeTarget)
865   Записывает в TargetSampleTimespan значение InFrameInformation.RequestedTimecode.ToTimespan(VideoFrameRate)
867 Иначе
869   Записывает в TargetSampleTimespan значение InFrameInformation.SampleTimespan
873 Объявляет — const FTimespan TargetTimespanCorrected = TargetSampleTimespan - FTimespan::FromSeconds(InFrameInformation.EvaluationOffset);
876 Объявляет — const TArray<TSharedPtr<IMediaTextureSample>> TextureSamples = Samples->GetVideoSamples();
877 Если (TextureSamples.Num() == 0)
879   Возвращает nullptr
883 Объявляет — const FTimespan OneFrameDuration = FTimespan::FromSeconds(1.0 / VideoFrameRate.AsDecimal());
885 Объявляет — int32 ClosestIndex = -1;
886 Объявляет — int64 SmallestInterval = TNumericLimits<int64>::Max();
888 Цикл — for (int32 Index = 0; Index < TextureSamples.Num(); ++Index)
890   Объявляет — TSharedPtr<FRivermaxMediaTextureSample> Sample = StaticCastSharedPtr<FRivermaxMediaTextureSample>(TextureSamples[Index]);
900   Объявляет — FTimespan SampleRefTime;
901   Объявляет — FTimespan SampleWindowEnd;
903   Объявляет — const TOptional<FTimecode> SampleTimecode = Sample->GetTimecode();
904   Если (bTimecodeTarget && SampleTimecode.IsSet())
906     Записывает в SampleRefTime значение SampleTimecode.GetValue().ToTimespan(VideoFrameRate)
907     Записывает в SampleWindowEnd значение SampleRefTime + OneFrameDuration
909   Иначе
909     Если (!bTimecodeTarget)
911       Записывает в SampleRefTime значение Sample->FrameReceptionStart
912       Записывает в SampleWindowEnd значение Sample->FrameReceptionEnd
914     Иначе
918       Переходит к следующей итерации — continue;
922   Если (TargetTimespanCorrected >= SampleRefTime && TargetTimespanCorrected < SampleWindowEnd)
924     Записывает в ClosestIndex значение Index
925     Выходит из ближайшего цикла или switch — break;
928   Объявляет — const int64 TestInterval = FMath::Abs((SampleRefTime - TargetTimespanCorrected).GetTicks());
929   Если (TestInterval <= SmallestInterval)
931     Записывает в ClosestIndex значение Index
932     Записывает в SmallestInterval значение TestInterval
934   Иначе
938     Выходит из ближайшего цикла или switch — break;
945 Если (bTimecodeTarget && ClosestIndex < 0)
947   Объявляет — const FTimespan FallbackTargetCorrected = InFrameInformation.SampleTimespan - FTimespan::FromSeconds(InFrameInformation.EvaluationOffset);
948   Записывает в SmallestInterval значение TNumericLimits<int64>::Max()
950   Цикл — for (int32 Index = 0; Index < TextureSamples.Num(); ++Index)
952     Объявляет — TSharedPtr<FRivermaxMediaTextureSample> FallbackSample = StaticCastSharedPtr<FRivermaxMediaTextureSample>(TextureSamples[Index]);
955     Объявляет — const FTimespan SampleRefTime = FallbackSample->FrameReceptionStart;
956     Объявляет — const FTimespan SampleWindowEnd = FallbackSample->FrameReceptionEnd;
958     Если (FallbackTargetCorrected >= SampleRefTime && FallbackTargetCorrected < SampleWindowEnd)
960       Записывает в ClosestIndex значение Index
961       Выходит из ближайшего цикла или switch — break;
964     Объявляет — const int64 TestInterval = FMath::Abs((SampleRefTime - FallbackTargetCorrected).GetTicks());
965     Если (TestInterval <= SmallestInterval)
967       Записывает в ClosestIndex значение Index
968       Записывает в SmallestInterval значение TestInterval
970     Иначе
972       Выходит из ближайшего цикла или switch — break;
977 Если (ClosestIndex < 0)
979   Возвращает nullptr
981 Возвращает StaticCastSharedPtr<FMediaIOCoreTextureSampleBase, IMediaTextureSample, ESPMode::ThreadSafe>(TextureSamples[ClosestIndex])
```

<a id="sym-900577"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 984 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage(FRDGBuilder & GraphBuilder,TSharedPtr<FRivermaxMediaTextureSample> Sample)
```

AST с фрагментами · строки 984–1026

```
986 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("RivermaxPostSampleUsage"), ERDGPassFlags::NeverCull, [SamplePtr = Sample, this](FRHICommandList& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, RivermaxMedia_SampleUsageFence, "RivermaxMedia_SampleUsageFence"); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::ReleasingSample %llu"), (SamplePtr->GetFrameNumber()))); // Write a fence in the post sample usage pass to be able to know when we can reuse it RHICmdList.WriteGPUFence(SamplePtr->SampleConversionFence); ++TasksInFlight; // This async task is waiting for the GPU to be finished with Sample's resources and then release them. UE::Tasks::Launch(UE_SOURCE_LOCATION, [SamplePtr, this]() { ON_SCOPE_EXIT { --TasksInFlight; }; TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitForShader); do { const bool bHasValidFence = SamplePtr->SampleConversionFence.IsValid(); const bool bHasFenceCompleted = bHasValidFence ? SamplePtr->SampleConversionFence->Poll() : false; if (bHasValidFence == false || bHasFenceCompleted) { break; } FPlatformProcess::SleepNoStats(static_cast<float>(SleepTimeSeconds)); } while (true); // We clear the sample states, mark this sample as ready for reuse and that rendering is completed. SamplePtr->ShutdownPoolable(); }); })
```

<a id="sym-900578"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage::__anon23896da00302

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 989 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage::__anon23896da00302(FRHICommandList& RHICmdList)
```

Лямбда AST с фрагментами · строки 989–1025

```
988 Захват лямбды — [SamplePtr = Sample, this]
990 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, RivermaxMedia_SampleUsageFence, "RivermaxMedia_SampleUsageFence")
992 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::ReleasingSample %llu"), (SamplePtr->GetFrameNumber())))
995 Вызывает RHICmdList.WriteGPUFence(SamplePtr->SampleConversionFence)
997 Операция — ++TasksInFlight
1000 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [SamplePtr, this]() { ON_SCOPE_EXIT { --TasksInFlight; }; TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitForShader); do { const bool bHasValidFence = SamplePtr->SampleConversionFence.IsValid(); const bool bHasFenceCompleted = bHasValidFence ? SamplePtr->SampleConversionFence->Poll() : false; if (bHasValidFence == false || bHasFenceCompleted) { break; } FPlatformProcess::SleepNoStats(static_cast<float>(SleepTimeSeconds)); } while (true); // We clear the sample states, mark this sample as ready for reuse and that rendering is completed. SamplePtr->ShutdownPoolable(); })
```

<a id="sym-900579"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage::__anon23896da00302::__anon23896da00402

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1002 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage::__anon23896da00302::__anon23896da00402()
```

Лямбда AST с фрагментами · строки 1002–1024

```
1001 Захват лямбды — [SamplePtr, this]
1003 Операция — ON_SCOPE_EXIT { --TasksInFlight; }
1008 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitForShader)
1009 Тело цикла — do
1011   Объявляет — const bool bHasValidFence = SamplePtr->SampleConversionFence.IsValid();
1012   Объявляет — const bool bHasFenceCompleted = bHasValidFence ? SamplePtr->SampleConversionFence->Poll() : false;
1013   Если (bHasValidFence == false || bHasFenceCompleted)
1015     Выходит из ближайшего цикла или switch — break;
1018   Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(SleepTimeSeconds))
1009 Условие продолжения — (true)
1023 Вызывает SamplePtr->ShutdownPoolable()
```

<a id="sym-900580"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1028 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceptionError(TSharedPtr<IRivermaxVideoSample> InVideoFrameSample)
```

AST · строки 1028–1046

```
1030 Объявляет — TSharedPtr<FRivermaxMediaTextureSample> Sample = StaticCastSharedPtr<FRivermaxMediaTextureSample>(InVideoFrameSample);
1031 Если (!Sample.IsValid())
1033   Завершает вызов без значения
1036 Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Issue receiving frame number %llu.", Sample->GetFrameNumber())
1037 Если (Sample->IsBeingRendered())
1039   Вызывает Sample->SetReceptionState(IRivermaxSample::ESampleState::ReceptionError)
1040   Вызывает Sample->GetSampleReceivedEvent()->Trigger()
1042 Иначе
1044   Вызывает Sample->SetReceptionState(IRivermaxSample::ESampleState::Idle)
```

<a id="sym-900581"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFormatChanged

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1048 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFormatChanged(const FRivermaxInputVideoFormatChangedInfo & NewFormatInfo)
```

AST · строки 1048–1062

```
1050 Объявляет — const ERivermaxPixelFormat NewFormat = UE::RivermaxMediaUtils::Private::RivermaxSamplingTypeToPixelFormat(NewFormatInfo.PixelFormat);
1051 Объявляет — const FIntPoint NewResolution = { (int32)NewFormatInfo.Width, (int32)NewFormatInfo.Height };
1052 Объявляет — bool bNeedReinitializing = (NewFormatInfo.PixelFormat != StreamOptions.PixelFormat);
1053 Обновляет bNeedReinitializing операцией |= с (NewFormatInfo.Width != VideoTrackFormat.Dim.X || NewFormatInfo.Height != VideoTrackFormat.Dim.Y)
1055 Вызывает UE_LOGF(LogRivermaxMedia, Log, "New video format detected: %dx%d with pixel format '%ls'", NewResolution.X, NewResolution.Y, *UEnum::GetValueAsString(NewFormat))
1057 Если (bNeedReinitializing && bFollowsStreamResolution)
1059   Объявляет — FScopeLock Lock(&StreamResolutionCriticalSection);
1060   Записывает в StreamResolution значение NewResolution
```

<a id="sym-900582"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1064 · function

```
TSharedPtr<IRivermaxAncSample> UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameRequested(const FRivermaxInputAncFrameDescriptor & FrameInfo)
```

AST · строки 1064–1069

```
1066 Объявляет — TSharedPtr<FRivermaxAncSample> Sample = MakeShared<FRivermaxAncSample>();
1067 Записывает в Sample->RTPTimestamp значение FrameInfo.Timestamp
1068 Возвращает Sample
```

<a id="sym-900583"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1071 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceived(TSharedPtr<IRivermaxAncSample> InReceivedAncFrame)
```

AST · строки 1071–1117

```
1073 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Rmax::AncFrameReceived)
1074 Если (!InReceivedAncFrame)
1076   Завершает вызов без значения
1079 Объявляет — TSharedPtr<FRivermaxAncSample> AncSample = StaticCastSharedPtr<FRivermaxAncSample>(InReceivedAncFrame);
1081 Объявляет — using namespace UE::RivermaxMediaUtils::Private;
1082 Если ((AncSample->GetDID() & 0xFF) == AncTimecodeDID && (AncSample->GetSDID() & 0xFF) == AncTimecodeSDID)
1084   Объявляет — const FTimecode DecodedTimecode = UE::RivermaxCore::AtcUDW10ToTimecode(AncSample->GetUserDataWords());
1088   Объявляет — FScopeLock Lock(&PendingAncDataLock);
1089   Записывает в PendingAncData.FindOrAdd(AncSample->RTPTimestamp).Timecode значение DecodedTimecode
1091   Объявляет — const int32 MaxPendingEntries = kMaxNumVideoFrameBuffer + 2;
1092   Если (PendingAncData.Num() > MaxPendingEntries)
1101     Объявляет — uint32 OldestKey = TNumericLimits<uint32>::Max();
1102     Перебор — for (const auto& Pair : PendingAncData)
1104       Если (Pair.Key < OldestKey)
1106         Записывает в OldestKey значение Pair.Key
1109     Вызывает PendingAncData.Remove(OldestKey)
1113   Вызывает UE_LOG(LogRivermaxMedia, VeryVerbose, TEXT("ANC Timecode ts=%u: %02d:%02d:%02d:%02d%s"), AncSample->RTPTimestamp, DecodedTimecode.Hours, DecodedTimecode.Minutes, DecodedTimecode.Seconds, DecodedTimecode.Frames, DecodedTimecode.bDropFrameFormat ? TEXT(";") : TEXT(":"))
```

<a id="sym-900584"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1119 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceptionError()
```

AST · строки 1119–1122

```
1121 Вызывает UE_LOG(LogRivermaxMedia, Verbose, TEXT("ANC frame reception error."))
```

<a id="sym-900585"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::IsReadyToPlay

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1124 · function

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::IsReadyToPlay() const
```

AST · строки 1124–1133

```
1126 Если (RivermaxThreadNewState == EMediaState::Playing)
1128   Объявляет — FScopeLock Lock(&StreamResolutionCriticalSection);
1129   Возвращает StreamResolution == VideoTrackFormat.Dim
1132 Возвращает false
```

<a id="sym-900586"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForPendingTasks

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1135 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForPendingTasks()
```

AST · строки 1135–1152

```
1138 Вызывает FlushRenderingCommands()
1141 Объявляет — constexpr double TimeoutSeconds = 2.0;
1142 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
1143 Цикл с условием — while (TasksInFlight > 0)
1145   Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(SleepTimeSeconds))
1146   Если ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
1148     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for pendings tasks to finish.")
1149     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-900587"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForSample

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1154 · function

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForSample(const TSharedPtr<FRivermaxMediaTextureSample> & Sample,const uint64 AwaitingFrameNumber,FWaitConditionFunc WaitConditionFunction,const double TimeoutSeconds)
```

AST · строки 1154–1176

```
1156 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
1158 Цикл с условием — while (true)
1161   Если (WaitConditionFunction(Sample))
1163     Возвращает true
1166   Вызывает FPlatformProcess::SleepNoStats(static_cast<float>(SleepTimeSeconds))
1169   Если (((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds))
1171     Вызывает UE_LOGF(LogRivermaxMedia, Error, "Timed out waiting for frame %llu.", AwaitingFrameNumber)
1172     Возвращает false
```

<a id="sym-900588"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1178 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode(TSharedPtr<FRivermaxMediaTextureSample> Sample,FSampleConverterOperationSetup & OutConverterSetup)
```

AST с фрагментами · строки 1178–1366

```
1182 Записывает в OutConverterSetup.GetGPUBufferFunc значение [SamplePtr = Sample]() { return SamplePtr->GetGPUBuffer(); }
1184 Объявляет — const uint64 NextFrameExpectations = (IS_FRAMELOCKED()) ? TO_EXPECTED_SAMPLE_FRAME_NUM(GFrameCounterRenderThread) : Sample->GetFrameNumber();
1186 Записывает в OutConverterSetup.PreConvertFunc значение [SamplePtr = Sample, NextFrameExpectations, this](const FRDGBuilder& GraphBuilder) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::01_PreConvertFunction %llu"), NextFrameExpectations)); SamplePtr->SetAwaitingForGPUTransfer(true); // When GPUDirect is not involved, we have an extra step to do. We need to wait for the sample to be received // but also initiate the memcopy to gpu memory for it to be rendered if (bStreamSupportsGPUDirect == false) { constexpr uint32 Offset = 0; const uint32 Size = SamplePtr->GetGPUBuffer()->GetSize(); ++TasksInFlight; UE::Tasks::Launch(UE_SOURCE_LOCATION, [Size, SamplePtr, NextFrameExpectations, this]() { ON_SCOPE_EXIT { --TasksInFlight; }; TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitAndCopyPixels); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::WaitAndCopyPixels %llu"), (NextFrameExpectations))); // Indicates if we sample reception started on the input thread. bool bStreamReceptionStarted = true; // In frame locked mode the packets potentially haven't started being received yet. 
							// This waits for frame locked samples to start writing packets and then for the completion of the reception.
							if (IS_FRAMELOCKED())
							{
								TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitForPixels);

								// Waiting for reception.
								const double TimeoutSeconds = CVarRivermaxDefaultThreadBlockTimeoutSec.GetValueOnAnyThread();
								const double StartTimeSeconds = FPlatformTime::Seconds();

								const double OneFrameTime = 1. / GetFrameRate().AsDecimal();

								// This loop will continue until it times out or the frame number matches or exceeds the expected frame number and the sample has been received or errored out.
								while (SamplePtr->GetFrameNumber() < NextFrameExpectations ||
									(SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::Received && SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::ReceptionError))
								{
									if ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
									{
										UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for frame #%llu to start being received.", NextFrameExpectations);
										bStreamReceptionStarted = false;
										break;
									}

									// This could turn into active loop only if frame number doesn't match and the sample is signaled. // However such a case can only happen if the sample was received but wasn't rendered previously.
									SamplePtr->GetSampleReceivedEvent()->Wait(FTimespan::FromSeconds(OneFrameTime));
								}
							}

							if (SamplePtr->GetFrameNumber() != NextFrameExpectations)
							{
								UE_LOGF(LogRivermaxMedia, Warning, "Rendering unexpected frame %llu, when frame %llu was expected.", SamplePtr->GetFrameNumber(), NextFrameExpectations);
							}

							// In case reception failed mid way.
							if (!bStreamReceptionStarted || SamplePtr->GetReceptionState() == IRivermaxSample::ESampleState::ReceptionError)
							{
								UE_LOGF(LogRivermaxMedia, Warning, "Incomplete or failed pixels will be rendered for frame %llu", NextFrameExpectations);
							}

							// Set this for debugging purposes to know exactly when this sample is shifted to rendering state.
							SamplePtr->SetReceptionState(IRivermaxSample::ESampleState::Rendering);

							// Signals the RHI thread that the GPU transfer has completed.
							SamplePtr->SetAwaitingForGPUTransfer(false);
						}
					);
				}

				// Stream supports GPU Direct
				else
				{
					++TasksInFlight;
					UE::Tasks::Launch(UE_SOURCE_LOCATION,
						[SamplePtr, NextFrameExpectations, this]()
						{
							ON_SCOPE_EXIT
							{
								--TasksInFlight;
							};

							TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitSampleReceptionGPUDirect);
							TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::02_WaitSampleReceivedGpuDirect %llu"), (NextFrameExpectations)));

							double StartTime = FPlatformTime::Seconds();
							// In frame locked mode the packets potentially haven't started being received yet. // This waits for frame locked samples to start writing packets and then for the completion of the reception. if (IS_FRAMELOCKED()) { // Waiting for reception. const double TimeoutSeconds = CVarRivermaxDefaultThreadBlockTimeoutSec.GetValueOnAnyThread(); const double StartTimeSeconds = FPlatformTime::Seconds(); const double OneFrameTime = 1. / GetFrameRate().AsDecimal(); // This loop will continue until it times out or the frame number matches or exceeds the expected frame number and the sample has been received or errored out. while (SamplePtr->GetFrameNumber() < NextFrameExpectations || (SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::Received && SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::ReceptionError)) { if ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds) { UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for frame #%llu to start being received.", NextFrameExpectations); break; } // This could turn into active loop if frame number doesn't match, but the sample is signaled.
									// However such a case can only happen if the sample was received but wasn't rendered previously. SamplePtr->GetSampleReceivedEvent()->Wait(FTimespan::FromSeconds(OneFrameTime)); } } if (SamplePtr->GetFrameNumber() != NextFrameExpectations) { double Elapsed = FPlatformTime::Seconds() - StartTime; const TCHAR*& SampleStateString = FRivermaxMediaTextureSample::SampleStateToStringRef(SamplePtr->GetReceptionState()); UE_LOGF(LogRivermaxMedia, Warning, "1. Rendering unexpected frame %llu, when frame %llu was expected. Elapsed wait time %f. State: %ls", SamplePtr->GetFrameNumber(), NextFrameExpectations, Elapsed, SampleStateString); } // In case reception failed mid way. if (SamplePtr->GetReceptionState() == IRivermaxSample::ESampleState::ReceptionError) { UE_LOGF(LogRivermaxMedia, Warning, "Incomplete or failed pixels will be rendered for frame %llu", NextFrameExpectations); } // Set this for debugging purposes to know exactly when this sample is shifted to rendering state. SamplePtr->SetReceptionState(IRivermaxSample::ESampleState::Rendering); // Signals the RHI thread that the GPU transfer has completed. SamplePtr->SetAwaitingForGPUTransfer(false); } ); } RHI_BREADCRUMB_EVENT_STAT(GraphBuilder.RHICmdList, Rmax_WaitForPixels, "Rmax::WaitForPixels"); // Since we are going to enqueue a lambda that can potentially sleep in the RHI thread if the pixels haven't arrived, // we dispatch the existing commands (including the draw event start timing in the SCOPED_DRAW_EVENT above) before any potential sleep. GraphBuilder.RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread); // Setup requirements for sample to be ready to be rendered GraphBuilder.RHICmdList.EnqueueLambda( [SamplePtr, NextFrameExpectations, this](FRHICommandListImmediate&) { FWaitConditionFunc ReadyToRenderConditionFunc = [](const TSharedPtr<FRivermaxMediaTextureSample>& Sample) { return Sample->IsAwaitingForGPUTransfer() == false; }; TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::04_WaitForUploadToFinish %llu"), (NextFrameExpectations))); // Set timeout to 10 seconds which should be enough to make sure that the frame is received or errors out. const double TimeoutSeconds = 10.; WaitForSample(SamplePtr, NextFrameExpectations, MoveTemp(ReadyToRenderConditionFunc), TimeoutSeconds); if (SamplePtr->GetFrameNumber() != NextFrameExpectations) { UE_LOGF(LogRivermaxMedia, Warning, "2. Rendering unexpected frame %llu, when frame %llu was expected.", SamplePtr->GetFrameNumber(), NextFrameExpectations); } } ); }
1362 Записывает в OutConverterSetup.PostConvertFunc значение [SamplePtr = Sample, this](FRDGBuilder& GraphBuilder) { PostSampleUsage(GraphBuilder, SamplePtr); }
```

<a id="sym-900589"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00502

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1182 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00502()
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — [SamplePtr = Sample]
1182 Возвращает SamplePtr->GetGPUBuffer()
```

<a id="sym-900590"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1187 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602(const FRDGBuilder& GraphBuilder)
```

Лямбда AST с фрагментами · строки 1187–1359

```
1186 Захват лямбды — [SamplePtr = Sample, NextFrameExpectations, this]
1188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::01_PreConvertFunction %llu"), NextFrameExpectations))
1190 Вызывает SamplePtr->SetAwaitingForGPUTransfer(true)
1194 Если (bStreamSupportsGPUDirect == false)
1196   Объявляет — constexpr uint32 Offset = 0;
1197   Объявляет — const uint32 Size = SamplePtr->GetGPUBuffer()->GetSize();
1200   Операция — ++TasksInFlight
1201   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [Size, SamplePtr, NextFrameExpectations, this]() { ON_SCOPE_EXIT { --TasksInFlight; }; TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitAndCopyPixels); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::WaitAndCopyPixels %llu"), (NextFrameExpectations))); // Indicates if we sample reception started on the input thread. bool bStreamReceptionStarted = true; // In frame locked mode the packets potentially haven't started being received yet. 
							// This waits for frame locked samples to start writing packets and then for the completion of the reception.
							if (IS_FRAMELOCKED())
							{
								TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitForPixels);

								// Waiting for reception.
								const double TimeoutSeconds = CVarRivermaxDefaultThreadBlockTimeoutSec.GetValueOnAnyThread();
								const double StartTimeSeconds = FPlatformTime::Seconds();

								const double OneFrameTime = 1. / GetFrameRate().AsDecimal();

								// This loop will continue until it times out or the frame number matches or exceeds the expected frame number and the sample has been received or errored out.
								while (SamplePtr->GetFrameNumber() < NextFrameExpectations ||
									(SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::Received && SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::ReceptionError))
								{
									if ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
									{
										UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for frame #%llu to start being received.", NextFrameExpectations);
										bStreamReceptionStarted = false;
										break;
									}

									// This could turn into active loop only if frame number doesn't match and the sample is signaled. // However such a case can only happen if the sample was received but wasn't rendered previously. SamplePtr->GetSampleReceivedEvent()->Wait(FTimespan::FromSeconds(OneFrameTime)); } } if (SamplePtr->GetFrameNumber() != NextFrameExpectations) { UE_LOGF(LogRivermaxMedia, Warning, "Rendering unexpected frame %llu, when frame %llu was expected.", SamplePtr->GetFrameNumber(), NextFrameExpectations); } // In case reception failed mid way. if (!bStreamReceptionStarted || SamplePtr->GetReceptionState() == IRivermaxSample::ESampleState::ReceptionError) { UE_LOGF(LogRivermaxMedia, Warning, "Incomplete or failed pixels will be rendered for frame %llu", NextFrameExpectations); } // Set this for debugging purposes to know exactly when this sample is shifted to rendering state. SamplePtr->SetReceptionState(IRivermaxSample::ESampleState::Rendering); // Signals the RHI thread that the GPU transfer has completed. SamplePtr->SetAwaitingForGPUTransfer(false); } )
1264 Иначе
1266   Операция — ++TasksInFlight
1267   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [SamplePtr, NextFrameExpectations, this]() { ON_SCOPE_EXIT { --TasksInFlight; }; TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitSampleReceptionGPUDirect); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::02_WaitSampleReceivedGpuDirect %llu"), (NextFrameExpectations))); double StartTime = FPlatformTime::Seconds(); // In frame locked mode the packets potentially haven't started being received yet. 
							// This waits for frame locked samples to start writing packets and then for the completion of the reception.
							if (IS_FRAMELOCKED())
							{
								// Waiting for reception.
								const double TimeoutSeconds = CVarRivermaxDefaultThreadBlockTimeoutSec.GetValueOnAnyThread();
								const double StartTimeSeconds = FPlatformTime::Seconds();

								const double OneFrameTime = 1. / GetFrameRate().AsDecimal();

								// This loop will continue until it times out or the frame number matches or exceeds the expected frame number and the sample has been received or errored out.
								while (SamplePtr->GetFrameNumber() < NextFrameExpectations || 
									(SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::Received && SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::ReceptionError))
								{
									if ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
									{
										UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for frame #%llu to start being received.", NextFrameExpectations);
										break;
									}

									// This could turn into active loop if frame number doesn't match, but the sample is signaled. // However such a case can only happen if the sample was received but wasn't rendered previously. SamplePtr->GetSampleReceivedEvent()->Wait(FTimespan::FromSeconds(OneFrameTime)); } } if (SamplePtr->GetFrameNumber() != NextFrameExpectations) { double Elapsed = FPlatformTime::Seconds() - StartTime; const TCHAR*& SampleStateString = FRivermaxMediaTextureSample::SampleStateToStringRef(SamplePtr->GetReceptionState()); UE_LOGF(LogRivermaxMedia, Warning, "1. Rendering unexpected frame %llu, when frame %llu was expected. Elapsed wait time %f. State: %ls", SamplePtr->GetFrameNumber(), NextFrameExpectations, Elapsed, SampleStateString); } // In case reception failed mid way. if (SamplePtr->GetReceptionState() == IRivermaxSample::ESampleState::ReceptionError) { UE_LOGF(LogRivermaxMedia, Warning, "Incomplete or failed pixels will be rendered for frame %llu", NextFrameExpectations); } // Set this for debugging purposes to know exactly when this sample is shifted to rendering state. SamplePtr->SetReceptionState(IRivermaxSample::ESampleState::Rendering); // Signals the RHI thread that the GPU transfer has completed. SamplePtr->SetAwaitingForGPUTransfer(false); } )
1330 Вызывает RHI_BREADCRUMB_EVENT_STAT(GraphBuilder.RHICmdList, Rmax_WaitForPixels, "Rmax::WaitForPixels")
1334 Вызывает GraphBuilder.RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1337 Вызывает GraphBuilder.RHICmdList.EnqueueLambda( [SamplePtr, NextFrameExpectations, this](FRHICommandListImmediate&) { FWaitConditionFunc ReadyToRenderConditionFunc = [](const TSharedPtr<FRivermaxMediaTextureSample>& Sample) { return Sample->IsAwaitingForGPUTransfer() == false; }; TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::04_WaitForUploadToFinish %llu"), (NextFrameExpectations))); // Set timeout to 10 seconds which should be enough to make sure that the frame is received or errors out. const double TimeoutSeconds = 10.; WaitForSample(SamplePtr, NextFrameExpectations, MoveTemp(ReadyToRenderConditionFunc), TimeoutSeconds); if (SamplePtr->GetFrameNumber() != NextFrameExpectations) { UE_LOGF(LogRivermaxMedia, Warning, "2. Rendering unexpected frame %llu, when frame %llu was expected.", SamplePtr->GetFrameNumber(), NextFrameExpectations); } } )
```

<a id="sym-900591"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00702

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1203 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00702()
```

Лямбда AST с фрагментами · строки 1203–1259

```
1202 Захват лямбды — [Size, SamplePtr, NextFrameExpectations, this]
1204 Операция — ON_SCOPE_EXIT { --TasksInFlight; }
1208 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitAndCopyPixels)
1209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::WaitAndCopyPixels %llu"), (NextFrameExpectations)))
1212 Объявляет — bool bStreamReceptionStarted = true;
1216 Если (IS_FRAMELOCKED())
1218   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitForPixels)
1221   Объявляет — const double TimeoutSeconds = CVarRivermaxDefaultThreadBlockTimeoutSec.GetValueOnAnyThread();
1222   Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
1224   Объявляет — const double OneFrameTime = 1. / GetFrameRate().AsDecimal();
1227   Цикл с условием — while (SamplePtr->GetFrameNumber() < NextFrameExpectations || (SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::Received && SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::ReceptionError))
1230     Если ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
1232       Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for frame #%llu to start being received.", NextFrameExpectations)
1233       Записывает в bStreamReceptionStarted значение false
1234       Выходит из ближайшего цикла или switch — break;
1239     Вызывает SamplePtr->GetSampleReceivedEvent()->Wait(FTimespan::FromSeconds(OneFrameTime))
1243 Если (SamplePtr->GetFrameNumber() != NextFrameExpectations)
1245   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Rendering unexpected frame %llu, when frame %llu was expected.", SamplePtr->GetFrameNumber(), NextFrameExpectations)
1249 Если (!bStreamReceptionStarted || SamplePtr->GetReceptionState() == IRivermaxSample::ESampleState::ReceptionError)
1251   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Incomplete or failed pixels will be rendered for frame %llu", NextFrameExpectations)
1255 Вызывает SamplePtr->SetReceptionState(IRivermaxSample::ESampleState::Rendering)
1258 Вызывает SamplePtr->SetAwaitingForGPUTransfer(false)
```

<a id="sym-900592"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00802

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1269 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00802()
```

Лямбда AST с фрагментами · строки 1269–1324

```
1268 Захват лямбды — [SamplePtr, NextFrameExpectations, this]
1270 Операция — ON_SCOPE_EXIT { --TasksInFlight; }
1275 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxWaitSampleReceptionGPUDirect)
1276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::02_WaitSampleReceivedGpuDirect %llu"), (NextFrameExpectations)))
1278 Объявляет — double StartTime = FPlatformTime::Seconds();
1281 Если (IS_FRAMELOCKED())
1284   Объявляет — const double TimeoutSeconds = CVarRivermaxDefaultThreadBlockTimeoutSec.GetValueOnAnyThread();
1285   Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
1287   Объявляет — const double OneFrameTime = 1. / GetFrameRate().AsDecimal();
1290   Цикл с условием — while (SamplePtr->GetFrameNumber() < NextFrameExpectations || (SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::Received && SamplePtr->GetReceptionState() != IRivermaxSample::ESampleState::ReceptionError))
1293     Если ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
1295       Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Timed out waiting for frame #%llu to start being received.", NextFrameExpectations)
1296       Выходит из ближайшего цикла или switch — break;
1301     Вызывает SamplePtr->GetSampleReceivedEvent()->Wait(FTimespan::FromSeconds(OneFrameTime))
1305 Если (SamplePtr->GetFrameNumber() != NextFrameExpectations)
1307   Объявляет — double Elapsed = FPlatformTime::Seconds() - StartTime;
1308   Объявляет — const TCHAR*& SampleStateString = FRivermaxMediaTextureSample::SampleStateToStringRef(SamplePtr->GetReceptionState());
1310   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "1. Rendering unexpected frame %llu, when frame %llu was expected. Elapsed wait time %f. State: %ls", SamplePtr->GetFrameNumber(), NextFrameExpectations, Elapsed, SampleStateString)
1314 Если (SamplePtr->GetReceptionState() == IRivermaxSample::ESampleState::ReceptionError)
1316   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Incomplete or failed pixels will be rendered for frame %llu", NextFrameExpectations)
1320 Вызывает SamplePtr->SetReceptionState(IRivermaxSample::ESampleState::Rendering)
1323 Вызывает SamplePtr->SetAwaitingForGPUTransfer(false)
```

<a id="sym-900593"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00902

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1339 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00902(FRHICommandListImmediate&)
```

Лямбда AST · строки 1339–1356

```
1338 Захват лямбды — [SamplePtr, NextFrameExpectations, this]
1340 Объявляет — FWaitConditionFunc ReadyToRenderConditionFunc = [](const TSharedPtr<FRivermaxMediaTextureSample>& Sample) { return Sample->IsAwaitingForGPUTransfer() == false; };
1345 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Rmax::04_WaitForUploadToFinish %llu"), (NextFrameExpectations)))
1348 Объявляет — const double TimeoutSeconds = 10.;
1349 Вызывает WaitForSample(SamplePtr, NextFrameExpectations, MoveTemp(ReadyToRenderConditionFunc), TimeoutSeconds)
1351 Если (SamplePtr->GetFrameNumber() != NextFrameExpectations)
1353   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "2. Rendering unexpected frame %llu, when frame %llu was expected.", SamplePtr->GetFrameNumber(), NextFrameExpectations)
```

<a id="sym-900594"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00902::__anon23896da00a02

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1341 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00602::__anon23896da00902::__anon23896da00a02(const TSharedPtr<FRivermaxMediaTextureSample>& Sample)
```

Лямбда AST · строки 1341–1343

```
1340 Захват лямбды — []
1342 Возвращает Sample->IsAwaitingForGPUTransfer() == false
```

<a id="sym-900595"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00b02

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.cpp, строка 1363 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode::__anon23896da00b02(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 1363–1365

```
1362 Захват лямбды — [SamplePtr = Sample, this]
1364 Вызывает PostSampleUsage(GraphBuilder, SamplePtr)
```

<a id="sym-900596"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FRivermaxMediaPlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 41 · prototype

```
UE::RivermaxMedia::FRivermaxMediaPlayer::FRivermaxMediaPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0901.md#sym-900553)

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
```

<a id="sym-900597"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::~FRivermaxMediaPlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 44 · prototype

```
UE::RivermaxMedia::FRivermaxMediaPlayer::~FRivermaxMediaPlayer()
```

[Разбор связанной реализации](symbols-0901.md#sym-900554)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-900598"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::JustInTimeSampleRender_RenderThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 50 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::JustInTimeSampleRender_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDestinationTexture,TSharedPtr<FMediaIOCoreTextureSampleBase> & JITRProxySample)
```

[Разбор связанной реализации](symbols-0901.md#sym-900574)

Комментарий исходника

```
Called by the sample converter to setup rendering commands to convert this sample into texture.
```

<a id="sym-900599"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderFramelocked_RenderThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 52 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleBase> UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderFramelocked_RenderThread(const FFrameInfo & InFrameInformation)
```

[Разбор связанной реализации](symbols-0901.md#sym-900575)

<a id="sym-900600"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderForTimeSynchronized_RenderThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 55 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleBase> UE::RivermaxMedia::FRivermaxMediaPlayer::PickSampleToRenderForTimeSynchronized_RenderThread(const FFrameInfo & InFrameInformation)
```

[Разбор связанной реализации](symbols-0901.md#sym-900576)

Комментарий исходника

```
Pick sample based on Vsync timecode and Start and End of sample reception.
```

<a id="sym-900601"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::Close

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 60 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0901.md#sym-900556)

Комментарий исходника

```
~ Begin IMediaPlayer interface
```

<a id="sym-900602"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetPlayerPluginGUID

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 61 · prototype

```
FGuid UE::RivermaxMedia::FRivermaxMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900557)

<a id="sym-900603"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::Open

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 62 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0901.md#sym-900555)

<a id="sym-900604"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::TickInput

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 63 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0901.md#sym-900561)

<a id="sym-900605"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetDisplayIcon

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 68 · prototype

```
const FSlateBrush * UE::RivermaxMedia::FRivermaxMediaPlayer::GetDisplayIcon() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900558)

<a id="sym-900606"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetDesiredPixelFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 72 · function

```
ERivermaxPixelFormat UE::RivermaxMedia::FRivermaxMediaPlayer::GetDesiredPixelFormat()
```

AST · строки 72–75

```
74 Возвращает DesiredPixelFormat
```

<a id="sym-900607"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 78 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnInitializationCompleted(const FRivermaxInputInitializationResult & Result)
```

[Разбор связанной реализации](symbols-0901.md#sym-900568)

Комментарий исходника

```
~ Begin IRivermaxInputStreamListener interface
```

<a id="sym-900608"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 79 · prototype

```
TSharedPtr<IRivermaxVideoSample> UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameRequested(const FRivermaxInputVideoFrameDescriptor & FrameInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900559)

<a id="sym-900609"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 80 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceived(TSharedPtr<IRivermaxVideoSample> InReceivedVideoFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900560)

<a id="sym-900610"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 81 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFrameReceptionError(TSharedPtr<IRivermaxVideoSample> InReceivedVideoFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900580)

<a id="sym-900611"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 82 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnStreamError()
```

[Разбор связанной реализации](symbols-0901.md#sym-900572)

<a id="sym-900612"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFormatChanged

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 83 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::OnVideoFormatChanged(const FRivermaxInputVideoFormatChangedInfo & NewFormatInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900581)

<a id="sym-900613"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::IsHardwareReady

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 89 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::IsHardwareReady() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900562)

Комментарий исходника

```
~ Begin FMediaIOCorePlayerBase interface
```

<a id="sym-900614"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SetupSampleChannels

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 90 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::SetupSampleChannels()
```

[Разбор связанной реализации](symbols-0901.md#sym-900563)

<a id="sym-900615"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::CreateTextureSampleConverter

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 91 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleConverter> UE::RivermaxMedia::FRivermaxMediaPlayer::CreateTextureSampleConverter() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900564)

<a id="sym-900616"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::AcquireTextureSample_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 93 · prototype

```
TSharedPtr<FMediaIOCoreTextureSampleBase> UE::RivermaxMedia::FRivermaxMediaPlayer::AcquireTextureSample_AnyThread() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900565)

<a id="sym-900617"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventPrefix

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 96 · prototype

```
FString UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventPrefix() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900566)

<a id="sym-900618"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventAttributes

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 97 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900567)

<a id="sym-900619"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::FAncStreamListener

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 110 · function

```
UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::FAncStreamListener(FRivermaxMediaPlayer & InPlayer)
```

AST · строки 110–110

```
110 Инициализирует — : Player(InPlayer)
110 Пустое тело функции.
```

<a id="sym-900620"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::~FAncStreamListener

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 111 · prototype

```
UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::~FAncStreamListener()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-900621"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 113 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnInitializationCompleted(const FRivermaxInputInitializationResult & Result)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-900622"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnVideoFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 114 · function

```
TSharedPtr<IRivermaxVideoSample> UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnVideoFrameRequested(const FRivermaxInputVideoFrameDescriptor & FrameInfo)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–114

```
114 Возвращает nullptr
```

<a id="sym-900623"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnVideoFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 115 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnVideoFrameReceived(TSharedPtr<IRivermaxVideoSample> InReceivedVideoFrame)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-900624"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 116 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnStreamError()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-900625"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnVideoFormatChanged

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 117 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnVideoFormatChanged(const FRivermaxInputVideoFormatChangedInfo & NewFormatInfo)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-900626"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnAncFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 119 · function

```
TSharedPtr<IRivermaxAncSample> UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnAncFrameRequested(const FRivermaxInputAncFrameDescriptor & FrameInfo)
```

Возвращает результат Player.HandleAncFrameRequested с аргументами FrameInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает Player.HandleAncFrameRequested(FrameInfo)
```

<a id="sym-900627"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnAncFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 123 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnAncFrameReceived(TSharedPtr<IRivermaxAncSample> InReceivedAncFrame)
```

Передаёт управление Player.HandleAncFrameReceived с аргументами InReceivedAncFrame. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Player.HandleAncFrameReceived(InReceivedAncFrame)
```

<a id="sym-900628"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnAncFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 127 · function

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::FAncStreamListener::OnAncFrameReceptionError()
```

Передаёт управление Player.HandleAncFrameReceptionError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Player.HandleAncFrameReceptionError()
```

<a id="sym-900629"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameRequested

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 137 · prototype

```
TSharedPtr<IRivermaxAncSample> UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameRequested(const FRivermaxInputAncFrameDescriptor & FrameInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900582)

Комментарий исходника

```
Called by FAncStreamListener when an ANC packet arrives.
```

<a id="sym-900630"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceived

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 138 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceived(TSharedPtr<IRivermaxAncSample> InReceivedAncFrame)
```

[Разбор связанной реализации](symbols-0901.md#sym-900583)

<a id="sym-900631"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceptionError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 139 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::HandleAncFrameReceptionError()
```

[Разбор связанной реализации](symbols-0901.md#sym-900584)

<a id="sym-900632"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::ConfigureStream

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 142 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::ConfigureStream(const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0901.md#sym-900569)

Комментарий исходника

```
Sets up stream options based on the settings of the media source
```

<a id="sym-900633"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::AllocateBuffers

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 145 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::AllocateBuffers(const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-0901.md#sym-900570)

Комментарий исходника

```
Allocates the sample pool used to receive incoming data
```

<a id="sym-900634"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 148 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::SampleUploadSetupTaskThreadMode(TSharedPtr<FRivermaxMediaTextureSample> Sample,FSampleConverterOperationSetup & OutConverterSetup)
```

[Разбор связанной реализации](symbols-0901.md#sym-900588)

Комментарий исходника

```
Buffer upload setup that will wait on its own task to wait for sample and do the upload
```

<a id="sym-900635"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForSample

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 152 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForSample(const TSharedPtr<FRivermaxMediaTextureSample> & Sample,const uint64 AwaitingFrameNumber,FWaitConditionFunc WaitConditionFunction,const double TimeoutSeconds)
```

[Разбор связанной реализации](symbols-0901.md#sym-900587)

<a id="sym-900636"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 155 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::PostSampleUsage(FRDGBuilder & GraphBuilder,TSharedPtr<FRivermaxMediaTextureSample> Sample)
```

[Разбор связанной реализации](symbols-0901.md#sym-900577)

Комментарий исходника

```
Called after sample was converted / rendered. Used write a fence to detect when sample is reusable
```

<a id="sym-900637"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::IsReadyToPlay

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 158 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaPlayer::IsReadyToPlay() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900585)

Комментарий исходника

```
Whether player is ready to play
```

<a id="sym-900638"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForPendingTasks

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 161 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaPlayer::WaitForPendingTasks()
```

[Разбор связанной реализации](symbols-0901.md#sym-900586)

Комментарий исходника

```
Waits for tasks in flight and flushes render commands before cleaning our ressources
```

<a id="sym-900639"></a>

## UE::RivermaxMedia::FRivermaxMediaPlayer::CreateIntermediateRenderTarget

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaPlayer.h, строка 164 · prototype

```
TRefCountPtr<FRHITexture> UE::RivermaxMedia::FRivermaxMediaPlayer::CreateIntermediateRenderTarget(FRHICommandListImmediate & RHICmdList,const FIntPoint & InDim,EPixelFormat InPixelFormat,bool bInSRGB)
```

[Разбор связанной реализации](symbols-0901.md#sym-900573)

Комментарий исходника

```
Used to create texture for color encoding conversion.
```

<a id="sym-900640"></a>

## URivermaxMediaSource::URivermaxMediaSource

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 14 · function

```
URivermaxMediaSource::URivermaxMediaSource()
```

AST с фрагментами · строки 14–25

```
14 Инициализирует — : UCaptureCardMediaSource()
16 Записывает в Deinterlacer значение nullptr
17 Записывает в bRenderJIT значение true
18 Записывает в EvaluationType значение EMediaIOSampleEvaluationType::Latest
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bOverrideSourceEncoding_DEPRECATED = false;
22   Записывает в bOverrideSourceColorSpace_DEPRECATED значение false
23   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-900641"></a>

## URivermaxMediaSource::GetMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 27 · function

```
bool URivermaxMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 27–39

```
29 Если (Key == RivermaxMediaOption::UseGPUDirect)
31   Возвращает VideoStream.bUseGPUDirect
33 Если (Key == RivermaxMediaOption::OverrideResolution)
35   Возвращает VideoStream.bOverrideResolution
38 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-900642"></a>

## URivermaxMediaSource::GetMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 41 · function

```
int64 URivermaxMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 41–76

```
43 Если (Key == RivermaxMediaOption::Port)
45   Возвращает VideoStream.Port
47 Иначе
47   Если (Key == RivermaxMediaOption::PixelFormat)
49     Возвращает (int64)VideoStream.PixelFormat
51   Иначе
51     Если (Key == RivermaxMediaOption::AncStreamType)
53       Возвращает AncStreams.IsEmpty() ? (int64)ERivermaxAncStreamType::None : (int64)AncStreams[0].StreamType
55     Иначе
55       Если (Key == RivermaxMediaOption::AncPort)
57         Возвращает AncStreams.IsEmpty() ? DefaultValue : AncStreams[0].Port
59       Иначе
59         Если (Key == FMediaIOCoreMediaOption::FrameRateNumerator)
61           Возвращает VideoStream.FrameRate.Numerator
63         Иначе
63           Если (Key == FMediaIOCoreMediaOption::FrameRateDenominator)
65             Возвращает VideoStream.FrameRate.Denominator
67           Иначе
67             Если (Key == FMediaIOCoreMediaOption::ResolutionWidth)
69               Возвращает VideoStream.Resolution.X
71             Иначе
71               Если (Key == FMediaIOCoreMediaOption::ResolutionHeight)
73                 Возвращает VideoStream.Resolution.Y
75 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-900643"></a>

## URivermaxMediaSource::GetMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 78 · function

```
FString URivermaxMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 78–101

```
80 Если (Key == FMediaIOCoreMediaOption::VideoModeName)
82   Возвращает FString::Printf(TEXT("FormatDescriptorTodo"))
84 Иначе
84   Если (Key == RivermaxMediaOption::InterfaceAddress)
86     Возвращает VideoStream.InterfaceAddress
88   Иначе
88     Если (Key == RivermaxMediaOption::StreamAddress)
90       Возвращает VideoStream.StreamAddress
92     Иначе
92       Если (Key == RivermaxMediaOption::AncInterfaceAddress)
94         Возвращает AncStreams.IsEmpty() ? DefaultValue : AncStreams[0].InterfaceAddress
96       Иначе
96         Если (Key == RivermaxMediaOption::AncStreamAddress)
98           Возвращает AncStreams.IsEmpty() ? DefaultValue : AncStreams[0].StreamAddress
100 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-900644"></a>

## URivermaxMediaSource::HasMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 103 · function

```
bool URivermaxMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 103–124

```
105 Если ((Key == RivermaxMediaOption::InterfaceAddress) || (Key == RivermaxMediaOption::StreamAddress) || (Key == RivermaxMediaOption::Port) || (Key == RivermaxMediaOption::PixelFormat) || (Key == RivermaxMediaOption::UseGPUDirect) || (Key == RivermaxMediaOption::AncStreamType) || (Key == RivermaxMediaOption::AncInterfaceAddress) || (Key == RivermaxMediaOption::AncStreamAddress) || (Key == RivermaxMediaOption::AncPort) || (Key == FMediaIOCoreMediaOption::FrameRateNumerator) || (Key == FMediaIOCoreMediaOption::FrameRateDenominator) || (Key == FMediaIOCoreMediaOption::ResolutionWidth) || (Key == FMediaIOCoreMediaOption::ResolutionHeight) || (Key == FMediaIOCoreMediaOption::VideoModeName))
120   Возвращает true
123 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-900645"></a>

## URivermaxMediaSource::Serialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 126 · function

```
void URivermaxMediaSource::Serialize(FArchive & Ar_Asset)
```

AST · строки 126–131

```
128 Вызывает Super::Serialize(Ar_Asset)
130 Вызывает Ar_Asset.UsingCustomVersion(FRivermaxMediaVersion::GUID)
```

<a id="sym-900646"></a>

## URivermaxMediaSource::PostLoad

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 133 · function

```
void URivermaxMediaSource::PostLoad()
```

AST · строки 133–158

```
135 Вызывает Super::PostLoad()
137 Ветка препроцессора — #if WITH_EDITORONLY_DATA
138   Объявляет — const int32 RivermaxMediaVersion = GetLinkerCustomVersion(FRivermaxMediaVersion::GUID);
139   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
142   Если (RivermaxMediaVersion < FRivermaxMediaVersion::VideoStreamStruct)
144     Записывает в VideoStream.bOverrideResolution значение bOverrideResolution
145     Записывает в VideoStream.Resolution значение Resolution
146     Записывает в VideoStream.FrameRate значение FrameRate
147     Записывает в VideoStream.PixelFormat значение PixelFormat
148     Записывает в VideoStream.InterfaceAddress значение InterfaceAddress
149     Записывает в VideoStream.StreamAddress значение StreamAddress
150     Записывает в VideoStream.Port значение Port
151     Записывает в VideoStream.bUseGPUDirect значение bUseGPUDirect
152     Вызывает Modify()
155   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-900647"></a>

## URivermaxMediaSource::GetUrl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 164 · function

```
FString URivermaxMediaSource::GetUrl() const
```

Возвращает результат TEXT с аргументами "rmax://". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает TEXT("rmax://")
```

<a id="sym-900648"></a>

## URivermaxMediaSource::Validate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 169 · function

```
bool URivermaxMediaSource::Validate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–172

```
171 Возвращает true
```

<a id="sym-900649"></a>

## URivermaxMediaSource::GetDescriptionString

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 175 · function

```
FString URivermaxMediaSource::GetDescriptionString() const
```

AST · строки 175–182

```
177 Возвращает FString::Format(TEXT("{0}x{1} {2} fps {3}"), { VideoStream.Resolution.X, VideoStream.Resolution.Y, FString::SanitizeFloat(VideoStream.FrameRate.AsDecimal()), StaticEnum<ERivermaxPixelFormat>()->GetDisplayNameTextByValue(static_cast<int64>(VideoStream.PixelFormat)).ToString() })
```

<a id="sym-900650"></a>

## URivermaxMediaSource::GetDetailsPanelInfoElements

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaSource.cpp, строка 184 · function

```
void URivermaxMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 184–210

```
186 Операция — #define LOCTEXT_NAMESPACE "RivermaxMediaSource"
187 Объявляет — const FNumberFormattingOptions NumberFormat = FNumberFormattingOptions() .DefaultNoGrouping();
190 Объявляет — const FText ConfigHeader = LOCTEXT("MediaConfigurationHeader", "Media Configuration");
192 Объявляет — const FText ResolutionText = FText::Format(LOCTEXT("ResolutionFormat", "{0}x{1}"), FText::AsNumber(VideoStream.Resolution.X, &NumberFormat), FText::AsNumber(VideoStream.Resolution.Y, &NumberFormat));
193 Объявляет — const FText FramerateText = FText::Format(LOCTEXT("FramerateFormat", "{0} fps"), FText::AsNumber(VideoStream.FrameRate.AsDecimal()));
194 Объявляет — const FText PixelFormatText = StaticEnum<ERivermaxPixelFormat>()->GetDisplayNameTextByValue(static_cast<int64>(VideoStream.PixelFormat));
196 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("ResolutionLabel", "Resolution"), ResolutionText))
197 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("FramerateLabel", "Framerate"), FramerateText))
198 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("PixelFormatLabel", "Pixel Format"), PixelFormatText))
199 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("StreamAddressLabel", "Stream Address"), FText::FromString(VideoStream.StreamAddress)))
200 Вызывает OutInfoElements.Add(FInfoElement(ConfigHeader, LOCTEXT("PortLabel", "Port"), FText::AsNumber(VideoStream.Port, &NumberFormat)))
202 Объявляет — const FText VideoSettingsHeader = LOCTEXT("VideoSettingsHeader", "Video Settings");
203 Объявляет — const FText EnabledText = LOCTEXT("Enabled", "Enabled");
204 Объявляет — const FText DisabledText = LOCTEXT("Disabled", "Disabled");
206 Вызывает OutInfoElements.Add(FInfoElement(VideoSettingsHeader, LOCTEXT("GPUDirectLabel", "GPUDirect"), VideoStream.bUseGPUDirect ? EnabledText : DisabledText))
207 Вызывает OutInfoElements.Add(FInfoElement(VideoSettingsHeader, LOCTEXT("ColorConversionLabel", "Color Conversion"), FText::FromString(ColorConversionSettings.ToString())))
209 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-900651"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::FRivermaxMediaTextureSample

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 13 · function

```
UE::RivermaxMedia::FRivermaxMediaTextureSample::FRivermaxMediaTextureSample()
```

AST · строки 13–17

```
14 Инициализирует — : FMediaIOCoreTextureSampleBase() , SampleReceivedEvent(FPlatformProcess::GetSynchEventFromPool(true))
16 Пустое тело функции.
```

<a id="sym-900652"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::~FRivermaxMediaTextureSample

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 19 · function

```
UE::RivermaxMedia::FRivermaxMediaTextureSample::~FRivermaxMediaTextureSample()
```

AST · строки 19–33

```
21 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(SampleReceivedEvent)
23 Если (GPUBuffer.IsValid() && LockedMemory.load(std::memory_order_acquire) != nullptr)
25   Объявляет — TRefCountPtr<FRDGPooledBuffer> BufferRef = GPUBuffer;
26   Вызывает ENQUEUE_RENDER_COMMAND(FRivermaxUnlockBuffer)( [BufferRef](FRHICommandListImmediate& RHICmdList) { RHICmdList.UnlockBuffer(BufferRef->GetRHI()); })
31   Вызывает FlushRenderingCommands()
```

<a id="sym-900653"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::~FRivermaxMediaTextureSample::__anon4e17bea60102

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 28 · function

```
UE::RivermaxMedia::FRivermaxMediaTextureSample::~FRivermaxMediaTextureSample::__anon4e17bea60102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [BufferRef]
29 Вызывает RHICmdList.UnlockBuffer(BufferRef->GetRHI())
```

<a id="sym-900654"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetYUVToRGBMatrix

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 34 · function

```
const FMatrix & UE::RivermaxMedia::FRivermaxMediaTextureSample::GetYUVToRGBMatrix() const
```

Границы Ctags · строки 34–37

```
36 Возвращает MediaShaders::YuvToRgbRec709Scaled
```

<a id="sym-900655"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetMediaTextureSampleConverter

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 39 · function

```
IMediaTextureSampleConverter * UE::RivermaxMedia::FRivermaxMediaTextureSample::GetMediaTextureSampleConverter()
```

Возвращает результат Converter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Converter.Get()
```

<a id="sym-900656"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeJITR

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 44 · function

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeJITR(const FMediaIOCoreSampleJITRConfigurationArgs & Args)
```

AST · строки 44–55

```
46 Если (!FMediaIOCoreTextureSampleBase::InitializeJITR(Args))
48   Возвращает false
51 Объявляет — ERivermaxPixelFormat DesiredPixelFormat = StaticCastSharedPtr<FRivermaxMediaPlayer>(Args.Player)->GetDesiredPixelFormat();
52 Вызывает SetInputFormat(DesiredPixelFormat)
54 Возвращает true
```

<a id="sym-900657"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::CopyConfiguration

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 57 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::CopyConfiguration(const TSharedPtr<FMediaIOCoreTextureSampleBase> & SourceSample)
```

AST · строки 57–62

```
59 Вызывает FMediaIOCoreTextureSampleBase::CopyConfiguration(SourceSample)
60 Объявляет — TSharedPtr<FRivermaxMediaTextureSample> RivermaxSample = StaticCastSharedPtr<FRivermaxMediaTextureSample>(SourceSample);
61 Вызывает SetInputFormat(RivermaxSample->InputFormat)
```

<a id="sym-900658"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeGPUBuffer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 64 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeGPUBuffer(const FIntPoint & InResolution,ERivermaxPixelFormat InSampleFormat,bool bSupportsGPUDirect)
```

AST · строки 64–99

```
66 Вызывает check(LockedMemory == nullptr)
67 Объявляет — using namespace UE::RivermaxMediaUtils::Private;
68 Объявляет — const FSourceBufferDesc BufferDescription = GetBufferDescription(InResolution, InSampleFormat);
70 Объявляет — FRDGBufferDesc RDGBufferDesc = FRDGBufferDesc::CreateStructuredDesc(BufferDescription.BytesPerElement, BufferDescription.NumberOfElements);
72 Если (bSupportsGPUDirect)
75   Обновляет RDGBufferDesc.Usage операцией |= с EBufferUsageFlags::Shared
77 Иначе
82   Обновляет RDGBufferDesc.Usage операцией |= с EBufferUsageFlags::Dynamic
85 Записывает в InputFormat значение InSampleFormat
86 Вызывает ENQUEUE_RENDER_COMMAND(FRivermaxMediaTextureSample)( [SharedThis = StaticCastSharedRef<FRivermaxMediaTextureSample>(AsShared()), RDGBufferDesc, bSupportsGPUDirect](FRHICommandListImmediate& CommandList) { SharedThis->GPUBuffer = AllocatePooledBuffer(RDGBufferDesc, TEXT("RmaxInput Buffer")); if (!bSupportsGPUDirect) { // Permanently lock the Dynamic (host-visible) buffer once at allocation time. // The buffer is intentionally never unlocked. ProcessSRD will write directly to LockedMemory on the Rivermax receive thread, eliminating the intermediate CPU copy. const uint32 BufferSize = SharedThis->GPUBuffer->GetSize(); SharedThis->LockedMemory = CommandList.LockBuffer(SharedThis->GPUBuffer->GetRHI(), 0, BufferSize, EResourceLockMode::RLM_WriteOnly_NoOverwrite); } })
```

<a id="sym-900659"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeGPUBuffer::__anon4e17bea60202

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 88 · function

```
UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeGPUBuffer::__anon4e17bea60202(FRHICommandListImmediate& CommandList)
```

Лямбда AST · строки 88–98

```
87 Захват лямбды — [SharedThis = StaticCastSharedRef<FRivermaxMediaTextureSample>(AsShared()), RDGBufferDesc, bSupportsGPUDirect]
89 Записывает в SharedThis->GPUBuffer значение AllocatePooledBuffer(RDGBufferDesc, TEXT("RmaxInput Buffer"))
91 Если (!bSupportsGPUDirect)
95   Объявляет — const uint32 BufferSize = SharedThis->GPUBuffer->GetSize();
96   Записывает в SharedThis->LockedMemory значение CommandList.LockBuffer(SharedThis->GPUBuffer->GetRHI(), 0, BufferSize, EResourceLockMode::RLM_WriteOnly_NoOverwrite)
```

<a id="sym-900660"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::IsCacheable

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 101 · function

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-900661"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetVideoBufferRawPtr

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 106 · function

```
uint8 * UE::RivermaxMedia::FRivermaxMediaTextureSample::GetVideoBufferRawPtr(uint32 VideoBufferSize)
```

AST · строки 106–115

```
109 Объявляет — void* Ptr = LockedMemory.load(std::memory_order_acquire);
110 Если (Ptr)
112   Возвращает reinterpret_cast<uint8*>(Ptr)
114 Возвращает nullptr
```

<a id="sym-900662"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::SetReceptionState

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 117 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::SetReceptionState(ESampleState NewState)
```

AST · строки 117–127

```
119 Если (UE_LOG_ACTIVE(LogRivermaxMedia, VeryVerbose))
121   Объявляет — const TCHAR*& PreviousStateString = SampleStateToStringRef(GetReceptionState());
122   Объявляет — const TCHAR*& NewStateString = SampleStateToStringRef(NewState);
123   Вызывает UE_LOGF(LogRivermaxMedia, VeryVerbose, "Changing state for frame number: %llu , Preivous State: %ls, New state: %ls", GetFrameNumber(), PreviousStateString, NewStateString)
126 Вызывает UE::RivermaxCore::IRivermaxVideoSample::SetReceptionState(NewState)
```

<a id="sym-900663"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetInputFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 129 · function

```
ERivermaxPixelFormat UE::RivermaxMedia::FRivermaxMediaTextureSample::GetInputFormat() const
```

AST · строки 129–132

```
131 Возвращает InputFormat
```

<a id="sym-900664"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::SetInputFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 134 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::SetInputFormat(ERivermaxPixelFormat InFormat)
```

AST · строки 134–164

```
136 Записывает в InputFormat значение InFormat
138 Выбор ветви — switch (InputFormat)
140   Ветка ERivermaxPixelFormat::RGB_12bit
142   Ветка ERivermaxPixelFormat::RGB_16bit_Float
144     Записывает в SampleFormat значение EMediaTextureSampleFormat::FloatRGBA
145     Выходит из ближайшего цикла или switch — break;
147   Ветка ERivermaxPixelFormat::RGB_10bit
149   Ветка ERivermaxPixelFormat::YUV422_10bit
151     Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBGR10A2
152     Выходит из ближайшего цикла или switch — break;
154   Ветка ERivermaxPixelFormat::YUV422_8bit
156   Ветка ERivermaxPixelFormat::RGB_8bit
158   Ветка default
160     Записывает в SampleFormat значение EMediaTextureSampleFormat::CharBGRA
161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-900665"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetGPUBuffer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.cpp, строка 166 · function

```
TRefCountPtr<FRDGPooledBuffer> UE::RivermaxMedia::FRivermaxMediaTextureSample::GetGPUBuffer() const
```

AST · строки 166–169

```
168 Возвращает GPUBuffer
```

<a id="sym-900666"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::FRivermaxMediaTextureSample

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 25 · prototype

```
UE::RivermaxMedia::FRivermaxMediaTextureSample::FRivermaxMediaTextureSample()
```

[Разбор связанной реализации](symbols-0901.md#sym-900651)

<a id="sym-900667"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::SampleStateToStringRef

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 29 · function

```
const TCHAR * & UE::RivermaxMedia::FRivermaxMediaTextureSample::SampleStateToStringRef(ESampleState InState)
```

Границы Ctags · строки 29–36

```
31 Объявляет — static const TCHAR* States[] = { TEXT("Idle"), TEXT("ReadyForReception"), TEXT("Received"), TEXT("ReceptionError"), TEXT("Rendering") };
35 Возвращает States[(uint8)InState]
```

<a id="sym-900668"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::IsCacheable

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 39 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::IsCacheable() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900660)

Комментарий исходника

```
~ Begin IMediaTextureSample interface
```

<a id="sym-900669"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetYUVToRGBMatrix

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 40 · prototype

```
const FMatrix & UE::RivermaxMedia::FRivermaxMediaTextureSample::GetYUVToRGBMatrix() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900654)

<a id="sym-900670"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetMediaTextureSampleConverter

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 43 · prototype

```
IMediaTextureSampleConverter * UE::RivermaxMedia::FRivermaxMediaTextureSample::GetMediaTextureSampleConverter()
```

[Разбор связанной реализации](symbols-0901.md#sym-900655)

<a id="sym-900671"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeJITR

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 48 · prototype

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeJITR(const FMediaIOCoreSampleJITRConfigurationArgs & Args)
```

[Разбор связанной реализации](symbols-0901.md#sym-900656)

Комментарий исходника

```
~ Begin FMediaIOCoreTextureSampleBase interface
```

<a id="sym-900672"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::CopyConfiguration

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 49 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::CopyConfiguration(const TSharedPtr<FMediaIOCoreTextureSampleBase> & SourceSample)
```

[Разбор связанной реализации](symbols-0901.md#sym-900657)

<a id="sym-900673"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeGPUBuffer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 53 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializeGPUBuffer(const FIntPoint & InResolution,ERivermaxPixelFormat InSampleFormat,bool bSupportsGPUDirect)
```

[Разбор связанной реализации](symbols-0901.md#sym-900658)

Комментарий исходника

```
Initialized a RDG buffer based on the description required. Only useful for gpudirect functionality
```

<a id="sym-900674"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetInputFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 56 · prototype

```
ERivermaxPixelFormat UE::RivermaxMedia::FRivermaxMediaTextureSample::GetInputFormat() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900663)

Комментарий исходника

```
Returns the incoming sample format
```

<a id="sym-900675"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::SetInputFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 57 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::SetInputFormat(ERivermaxPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0901.md#sym-900664)

<a id="sym-900676"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetGPUBuffer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 60 · prototype

```
TRefCountPtr<FRDGPooledBuffer> UE::RivermaxMedia::FRivermaxMediaTextureSample::GetGPUBuffer() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900665)

Комментарий исходника

```
Inherited via IRivermaxVideoSample
```

<a id="sym-900677"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetVideoBufferRawPtr

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 61 · prototype

```
uint8 * UE::RivermaxMedia::FRivermaxMediaTextureSample::GetVideoBufferRawPtr(uint32 VideoBufferSize)
```

[Разбор связанной реализации](symbols-0901.md#sym-900661)

<a id="sym-900678"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::SetReceptionState

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 62 · prototype

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::SetReceptionState(ESampleState State)
```

[Разбор связанной реализации](symbols-0901.md#sym-900662)

<a id="sym-900679"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializePoolable

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 64 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::InitializePoolable()
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-900680"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::ShutdownPoolable

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 66 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::ShutdownPoolable()
```

AST · строки 66–85

```
70 Вызывает checkf(IsAwaitingForGPUTransfer() == false, TEXT("This Sample is still transferring data to GPU. If this hits, something went wrong."))
72 Объявляет — FScopeLock Lock(&StateChangeCriticalSecion);
75 Вызывает GetSampleReceivedEvent()->Reset()
78 Вызывает SetReceptionState(IRivermaxSample::ESampleState::Idle)
79 Если (SampleConversionFence.IsValid())
81   Вызывает SampleConversionFence->Clear()
84 Вызывает MarkRenderingComplete()
```

<a id="sym-900681"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::IsReadyForReuse

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 87 · function

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::IsReadyForReuse()
```

AST · строки 87–90

```
89 Возвращает !IsBeingRendered()
```

<a id="sym-900682"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::TryLockForRendering

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 97 · function

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::TryLockForRendering()
```

AST · строки 97–110

```
99 Объявляет — FScopeLock Lock(&StateChangeCriticalSecion);
100 Если (bIsPendingRendering)
103   Возвращает false
105 Иначе
107   Записывает в bIsPendingRendering значение true
108   Возвращает true
```

<a id="sym-900683"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::MarkRenderingComplete

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 115 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::MarkRenderingComplete()
```

AST · строки 115–119

```
117 Объявляет — FScopeLock Lock(&StateChangeCriticalSecion);
118 Записывает в bIsPendingRendering значение false
```

<a id="sym-900684"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::IsBeingRendered

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 121 · function

```
bool UE::RivermaxMedia::FRivermaxMediaTextureSample::IsBeingRendered()
```

AST · строки 121–125

```
123 Объявляет — FScopeLock Lock(&StateChangeCriticalSecion);
124 Возвращает bIsPendingRendering
```

<a id="sym-900685"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::GetSampleReceivedEvent

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 127 · function

```
FEvent * UE::RivermaxMedia::FRivermaxMediaTextureSample::GetSampleReceivedEvent()
```

AST · строки 127–130

```
129 Возвращает SampleReceivedEvent
```

<a id="sym-900686"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSample::SetTimecode

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSample.h, строка 132 · function

```
void UE::RivermaxMedia::FRivermaxMediaTextureSample::SetTimecode(const TOptional<FTimecode> & InTimecode)
```

Выполняет присваивание Timecode из InTimecode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в Timecode значение InTimecode
```

<a id="sym-900687"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSampleConverter::GetConverterInfoFlags

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSampleConverter.cpp, строка 7 · function

```
uint32 UE::RivermaxMedia::FRivermaxMediaTextureSampleConverter::GetConverterInfoFlags() const
```

AST · строки 7–17

```
9 Если (TSharedPtr<FMediaIOCoreTextureSampleBase> ProxySampleSharedPtr = JITRProxySample.Pin())
11   Если (ProxySampleSharedPtr->HasEncodingOverride() || ProxySampleSharedPtr->HasColorSpaceOverride())
13     Возвращает ConverterInfoFlags_WillCreateOutputTexture | ConverterInfoFlags_PreprocessOnly
16 Возвращает ConverterInfoFlags_WillCreateOutputTexture
```

<a id="sym-900688"></a>

## UE::RivermaxMedia::FRivermaxMediaTextureSampleConverter::GetConverterInfoFlags

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaTextureSampleConverter.h, строка 38 · prototype

```
uint32 UE::RivermaxMedia::FRivermaxMediaTextureSampleConverter::GetConverterInfoFlags() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900687)

<a id="sym-900689"></a>

## UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 18 · function

```
UE::RivermaxCore::ESamplingType UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType(ERivermaxPixelFormat InPixelFormat)
```

AST · строки 18–34

```
20 Объявляет — using namespace UE::RivermaxCore;
22 Выбор ветви — switch (InPixelFormat)
24   Ветка ERivermaxPixelFormat::YUV422_8bit
24     Возвращает ESamplingType::YUV422_8bit
25   Ветка ERivermaxPixelFormat::YUV422_10bit
25     Возвращает ESamplingType::YUV422_10bit
26   Ветка ERivermaxPixelFormat::RGB_8bit
26     Возвращает ESamplingType::RGB_8bit
27   Ветка ERivermaxPixelFormat::RGB_10bit
27     Возвращает ESamplingType::RGB_10bit
28   Ветка ERivermaxPixelFormat::RGB_12bit
28     Возвращает ESamplingType::RGB_12bit
29   Ветка ERivermaxPixelFormat::RGB_16bit_Float
29     Возвращает ESamplingType::RGB_16bitFloat
30   Ветка default
31     Вызывает checkNoEntry()
32     Возвращает ESamplingType::RGB_10bit
```

<a id="sym-900690"></a>

## UE::RivermaxMediaUtils::Private::GetBufferDescription

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 36 · function

```
FSourceBufferDesc UE::RivermaxMediaUtils::Private::GetBufferDescription(const FIntPoint & InResolution,ERivermaxPixelFormat InPixelFormat)
```

AST · строки 36–97

```
38 Объявляет — using namespace UE::RivermaxCore;
39 Объявляет — using namespace UE::RivermaxShaders;
41 Объявляет — FSourceBufferDesc Description;
43 Объявляет — const ESamplingType SamplingType = PixelFormatToRivermaxSamplingType(InPixelFormat);
44 Объявляет — const FVideoFormatInfo Info = FStandardVideoFormat::GetVideoFormatInfo(SamplingType);
47 Объявляет — const uint32 PixelAlignment = Info.PixelGroupCoverage;
48 Объявляет — const uint32 PixelCount = InResolution.X * InResolution.Y;
49 Вызывает ensureMsgf(PixelCount % PixelAlignment == 0, TEXT("Unaligned resolution (%dx%d) provided for pixel format %s"), InResolution.X, InResolution.Y, *UEnum::GetValueAsString(InPixelFormat))
50 Объявляет — const uint32 PixelGroupCount = PixelCount / PixelAlignment;
51 Объявляет — const uint32 FrameByteCount = PixelGroupCount * Info.PixelGroupSize;
53 Выбор ветви — switch (SamplingType)
55   Ветка ESamplingType::YUV422_8bit
57     Записывает в Description.BytesPerElement значение sizeof(FRGBToYUV8Bit422CS::FYUV8Bit422Buffer)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка ESamplingType::YUV422_10bit
62     Записывает в Description.BytesPerElement значение sizeof(FRGBToYUV10Bit422LittleEndianCS::FYUV10Bit422LEBuffer)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка ESamplingType::RGB_8bit
67     Записывает в Description.BytesPerElement значение sizeof(FRGBToRGB8BitCS::FRGB8BitBuffer)
68     Выходит из ближайшего цикла или switch — break;
70   Ветка ESamplingType::RGB_10bit
72     Записывает в Description.BytesPerElement значение sizeof(FRGB10BitToRGBA10CS::FRGB10BitBuffer)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка ESamplingType::RGB_12bit
77     Записывает в Description.BytesPerElement значение sizeof(FRGBToRGB12BitCS::FRGB12BitBuffer)
78     Выходит из ближайшего цикла или switch — break;
80   Ветка ESamplingType::RGB_16bitFloat
82     Записывает в Description.BytesPerElement значение sizeof(FRGBToRGB16fCS::FRGB16fBuffer)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка default
87     Вызывает checkNoEntry()
88     Возвращает Description
93 Записывает в Description.NumberOfElements значение FrameByteCount / Description.BytesPerElement
94 Обновляет Description.NumberOfElements операцией += с FrameByteCount % Description.BytesPerElement != 0 ? 1 : 0
96 Возвращает Description
```

<a id="sym-900691"></a>

## UE::RivermaxMediaUtils::Private::GetAlignedResolution

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 99 · function

```
FIntPoint UE::RivermaxMediaUtils::Private::GetAlignedResolution(const UE::RivermaxCore::FVideoFormatInfo & InFormatInfo,const FIntPoint & ResolutionToAlign)
```

AST · строки 99–130

```
103 Объявляет — const uint32 PixelAlignment = InFormatInfo.PixelGroupCoverage;
104 Объявляет — uint32 PixelsToBeFitIntoGroup = ResolutionToAlign.X % PixelAlignment;
105 Объявляет — const uint32 AlignedHorizontalResolution = PixelsToBeFitIntoGroup > 0 ? ResolutionToAlign.X + (PixelAlignment - PixelsToBeFitIntoGroup) : ResolutionToAlign.X;
109 Объявляет — uint32 AlignedHorizontalResolutionPacketSRD = AlignedHorizontalResolution;
111 Объявляет — IConsoleVariable* CvarEnableMultiSrd = IConsoleManager::Get().FindConsoleVariable(TEXT("Rivermax.Output.EnableMultiSRD"));
113 Если (CvarEnableMultiSrd && CvarEnableMultiSrd->GetInt() == 0)
116   Объявляет — const uint32 BytesPerRow = (AlignedHorizontalResolution * InFormatInfo.PixelGroupSize) / InFormatInfo.PixelGroupCoverage;
118   Объявляет — FPayloadSizeInformation PayloadSizeInfo;
119   Вызывает FindPayloadSize(BytesPerRow, InFormatInfo.PixelGroupSize, PayloadSizeInfo)
122   Если (!PayloadSizeInfo.bIsExactFit)
124     Объявляет — const uint32 BytesPerRowAligned = ((BytesPerRow + PayloadSizeInfo.PayloadSize - 1) / PayloadSizeInfo.PayloadSize) * PayloadSizeInfo.PayloadSize;
125     Записывает в AlignedHorizontalResolutionPacketSRD значение (BytesPerRowAligned * InFormatInfo.PixelGroupCoverage) / InFormatInfo.PixelGroupSize
129 Возвращает FIntPoint(AlignedHorizontalResolutionPacketSRD, ResolutionToAlign.Y)
```

<a id="sym-900692"></a>

## UE::RivermaxMediaUtils::Private::MediaOutputAlignmentToRivermaxAlignment

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 132 · function

```
UE::RivermaxCore::ERivermaxAlignmentMode UE::RivermaxMediaUtils::Private::MediaOutputAlignmentToRivermaxAlignment(ERivermaxMediaAlignmentMode InAlignmentMode)
```

AST · строки 132–152

```
134 Объявляет — using namespace UE::RivermaxCore;
136 Выбор ветви — switch (InAlignmentMode)
138   Ветка ERivermaxMediaAlignmentMode::AlignmentPoint
140     Возвращает ERivermaxAlignmentMode::AlignmentPoint
142   Ветка ERivermaxMediaAlignmentMode::FrameCreation
144     Возвращает ERivermaxAlignmentMode::FrameCreation
146   Ветка default
148     Вызывает checkNoEntry()
149     Возвращает ERivermaxAlignmentMode::AlignmentPoint
```

<a id="sym-900693"></a>

## UE::RivermaxMediaUtils::Private::RivermaxSamplingTypeToPixelFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 154 · function

```
ERivermaxPixelFormat UE::RivermaxMediaUtils::Private::RivermaxSamplingTypeToPixelFormat(UE::RivermaxCore::ESamplingType InSamplingType)
```

AST · строки 154–170

```
156 Объявляет — using namespace UE::RivermaxCore;
158 Выбор ветви — switch (InSamplingType)
160   Ветка ESamplingType::YUV422_8bit
160     Возвращает ERivermaxPixelFormat::YUV422_8bit
161   Ветка ESamplingType::YUV422_10bit
161     Возвращает ERivermaxPixelFormat::YUV422_10bit
162   Ветка ESamplingType::RGB_8bit
162     Возвращает ERivermaxPixelFormat::RGB_8bit
163   Ветка ESamplingType::RGB_10bit
163     Возвращает ERivermaxPixelFormat::RGB_10bit
164   Ветка ESamplingType::RGB_12bit
164     Возвращает ERivermaxPixelFormat::RGB_12bit
165   Ветка ESamplingType::RGB_16bitFloat
165     Возвращает ERivermaxPixelFormat::RGB_16bit_Float
166   Ветка default
167     Вызывает checkNoEntry()
168     Возвращает ERivermaxPixelFormat::RGB_10bit
```

<a id="sym-900694"></a>

## UE::RivermaxMediaUtils::Private::PixelFormatToSamplingDesc

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 172 · function

```
FString UE::RivermaxMediaUtils::Private::PixelFormatToSamplingDesc(UE::RivermaxCore::ESamplingType SamplingType)
```

AST · строки 172–207

```
174 Объявляет — using namespace UE::RivermaxCore;
175 Выбор ветви — switch (SamplingType)
177   Ветка ESamplingType::RGB_8bit
178   Ветка ESamplingType::RGB_10bit
179   Ветка ESamplingType::RGB_12bit
180   Ветка ESamplingType::RGB_16bit
181   Ветка ESamplingType::RGB_16bitFloat
183     Возвращает FString(TEXT("RGB"))
185   Ветка ESamplingType::YUV422_8bit
186   Ветка ESamplingType::YUV422_10bit
187   Ветка ESamplingType::YUV422_12bit
188   Ветка ESamplingType::YUV422_16bit
189   Ветка ESamplingType::YUV422_16bitFloat
191     Возвращает FString(TEXT("YCbCr-4:2:2"))
193   Ветка ESamplingType::YUV444_8bit
194   Ветка ESamplingType::YUV444_10bit
195   Ветка ESamplingType::YUV444_12bit
196   Ветка ESamplingType::YUV444_16bit
197   Ветка ESamplingType::YUV444_16bitFloat
199     Возвращает FString(TEXT("YCbCr-4:4:4"))
201   Ветка default
203     Вызывает checkNoEntry()
204     Возвращает FString()
```

<a id="sym-900695"></a>

## UE::RivermaxMediaUtils::Private::PixelFormatToBitDepth

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 209 · function

```
FString UE::RivermaxMediaUtils::Private::PixelFormatToBitDepth(UE::RivermaxCore::ESamplingType SamplingType)
```

AST · строки 209–250

```
211 Объявляет — using namespace UE::RivermaxCore;
212 Выбор ветви — switch (SamplingType)
214   Ветка ESamplingType::RGB_8bit
215   Ветка ESamplingType::YUV422_8bit
216   Ветка ESamplingType::YUV444_8bit
218     Возвращает FString(TEXT("8"))
220   Ветка ESamplingType::RGB_10bit
221   Ветка ESamplingType::YUV422_10bit
222   Ветка ESamplingType::YUV444_10bit
224     Возвращает FString(TEXT("10"))
226   Ветка ESamplingType::RGB_12bit
227   Ветка ESamplingType::YUV422_12bit
228   Ветка ESamplingType::YUV444_12bit
230     Возвращает FString(TEXT("12"))
232   Ветка ESamplingType::RGB_16bit
233   Ветка ESamplingType::YUV422_16bit
234   Ветка ESamplingType::YUV444_16bit
236     Возвращает FString(TEXT("16"))
238   Ветка ESamplingType::RGB_16bitFloat
239   Ветка ESamplingType::YUV422_16bitFloat
240   Ветка ESamplingType::YUV444_16bitFloat
242     Возвращает FString(TEXT("16f"))
244   Ветка default
246     Вызывает checkNoEntry()
247     Возвращает FString()
```

<a id="sym-900696"></a>

## UE::RivermaxMediaUtils::Private::GetComputeShaderGroupCount

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 252 · function

```
FIntVector UE::RivermaxMediaUtils::Private::GetComputeShaderGroupCount(uint32 NumberOfElements)
```

AST · строки 252–269

```
254 Объявляет — constexpr uint32 GX = 512u;
255 Объявляет — constexpr uint32 GY = 1u;
256 Объявляет — constexpr uint32 ThreadsPerGroup = GX * GY;
258 Объявляет — const uint32 MaxGroupsPerDim = GRHIMaxDispatchThreadGroupsPerDimension.X;
260 Объявляет — const uint64 GroupsNeeded = FMath::DivideAndRoundUp((uint64)NumberOfElements, (uint64)ThreadsPerGroup);
262 Объявляет — const uint32 GroupsX = (uint32)FMath::Min<uint64>(GroupsNeeded, MaxGroupsPerDim);
268 Возвращает FIntVector(GroupsX, 1, 1)
```

<a id="sym-900697"></a>

## UE::RivermaxMediaUtils::Private::StreamOptionsToSDPDescription

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 271 · function

```
bool UE::RivermaxMediaUtils::Private::StreamOptionsToSDPDescription(const UE::RivermaxCore::FRivermaxOutputOptions & Options,TArray<char> & OutSDPDescription)
```

AST · строки 271–409

```
273 Объявляет — uint8 NumberOfStreams = 0;
276 Перебор — for (const TSharedPtr<UE::RivermaxCore::FRivermaxOutputStreamOptions>& Stream : Options.StreamOptions)
278   Если (Stream.IsValid())
280     Операция — NumberOfStreams++
284 Если (NumberOfStreams == 0)
286   Возвращает false
293 Объявляет — constexpr int32 MulticastTTL = 32;
294 Объявляет — TAnsiStringBuilder<2048> SDPDescriptionBuilder;
297 Вызывает SDPDescriptionBuilder.Appendf("v=0\n")
300 Вызывает SDPDescriptionBuilder.Appendf("s=Unreal Engine Rivermax 2110 \n")
303 Вызывает SDPDescriptionBuilder.Appendf("t=0 0\n")
306 Если (NumberOfStreams > 1)
314 Объявляет — uint64 StreamIndex = 0;
316 Объявляет — using namespace UE::RivermaxCore;
319 Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = StaticCastSharedPtr<FRivermaxVideoOutputOptions>(Options.StreamOptions[ERivermaxStreamType::ST2110_20]);
322 Если (VideoOptions.IsValid())
326   Объявляет — FFrameRate DesiredRate = VideoOptions->FrameRate;
327   Объявляет — const double DecimalDesiredRate = VideoOptions->FrameRate.AsDecimal();
328   Объявляет — const bool bIsNonStandardFractionalFrameRate = (DesiredRate.Denominator != 1001 && !FMath::IsNearlyZero(FMath::Frac(DecimalDesiredRate)));
329   Если (bIsNonStandardFractionalFrameRate)
331     Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Fractional frame rates must be described using a denominator of 1001. Converting it for stream creation.")
334   Объявляет — FString FrameRateDescription;
335   Если (bIsNonStandardFractionalFrameRate)
337     Объявляет — const double NewRateDecimal = DecimalDesiredRate * 1001;
338     Записывает в DesiredRate.Numerator значение FMath::RoundToInt32(NewRateDecimal)
339     Записывает в DesiredRate.Denominator значение 1001
342   Если (DesiredRate.Denominator == 1001)
344     Записывает в FrameRateDescription значение FString::Printf(TEXT("%u/%u"), DesiredRate.Numerator, DesiredRate.Denominator)
346   Иначе
348     Записывает в FrameRateDescription значение FString::Printf(TEXT("%u"), FMath::RoundToInt32(DesiredRate.AsDecimal()))
352   Вызывает SDPDescriptionBuilder.Appendf("m=video %d RTP/AVP 96\n", VideoOptions->Port)
355   Вызывает SDPDescriptionBuilder.Appendf("c=IN IP4 %S/%d\n", *VideoOptions->StreamAddress, MulticastTTL)
358   Вызывает SDPDescriptionBuilder.Appendf("a=source-filter: incl IN IP4 %S %S\n", *VideoOptions->StreamAddress, *VideoOptions->InterfaceAddress)
361   Вызывает SDPDescriptionBuilder.Appendf("a=rtpmap:96 raw/90000\n")
364   Вызывает SDPDescriptionBuilder.Appendf("a=fmtp: 96 sampling=%S; width=%d; height=%d; exactframerate=%S; depth=%S; TCS=SDR; colorimetry=BT709; PM=2110GPM; SSN=ST2110-20:2017; TP=2110TPN;\n" , *PixelFormatToSamplingDesc(VideoOptions->PixelFormat) , VideoOptions->AlignedResolution.X , VideoOptions->AlignedResolution.Y , *FrameRateDescription , *PixelFormatToBitDepth(VideoOptions->PixelFormat))
372   Вызывает SDPDescriptionBuilder.Appendf("a=mid:V1\n")
374   Записывает в VideoOptions->StreamIndex значение StreamIndex++
378 Объявляет — TSharedPtr<FRivermaxAncOutputOptions> AncOptions = StaticCastSharedPtr<FRivermaxAncOutputOptions>(Options.StreamOptions[ERivermaxStreamType::ST2110_40_TC]);
382 Если (AncOptions.IsValid())
385   Вызывает SDPDescriptionBuilder.Appendf("m=video %d RTP/AVP 97\n", AncOptions->Port)
388   Вызывает SDPDescriptionBuilder.Appendf("c=IN IP4 %S/%d\n", *AncOptions->StreamAddress, MulticastTTL)
391   Вызывает SDPDescriptionBuilder.Appendf("a=source-filter: incl IN IP4 %S %S\n", *AncOptions->StreamAddress, *AncOptions->InterfaceAddress)
394   Вызывает SDPDescriptionBuilder.Appendf("a=rtpmap:97 smpte291/90000\n")
397   Вызывает SDPDescriptionBuilder.Appendf("a=fmtp:97 DID_SDID={0x%X,0x%X}\n", AncOptions->GetDIDRaw(), AncOptions->GetSDIDRaw())
400   Вызывает SDPDescriptionBuilder.Appendf("a=mid:M1\n")
402   Записывает в AncOptions->StreamIndex значение StreamIndex++
405 Вызывает OutSDPDescription.SetNum(SDPDescriptionBuilder.Len())
406 Вызывает memcpy(&OutSDPDescription[0], SDPDescriptionBuilder.GetData(), SDPDescriptionBuilder.Len())
407 Вызывает OutSDPDescription.Add('\0')
408 Возвращает true
```

<a id="sym-900698"></a>

## UE::RivermaxMediaUtils::Private::FindPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 411 · function

```
void UE::RivermaxMediaUtils::Private::FindPayloadSize(uint32 InBytesPerLine,const uint32 PixelGroupSize,FPayloadSizeInformation & OutPayloadSizeInformation)
```

AST · строки 411–476

```
413 Записывает в OutPayloadSizeInformation.bIsExactFit значение false
418 Объявляет — int32 NumberOfPacketsPerLine = InBytesPerLine / MaxPayloadSize;
419 Если (NumberOfPacketsPerLine == 0)
421   Если (InBytesPerLine > MinPayloadSize && InBytesPerLine % PixelGroupSize == 0)
423     Записывает в OutPayloadSizeInformation.PayloadSize значение InBytesPerLine
424     Записывает в OutPayloadSizeInformation.bIsExactFit значение true
425     Завершает вызов без значения
429   Записывает в OutPayloadSizeInformation.PayloadSize значение FMath::Max(MinPayloadSize, InBytesPerLine)
430   Если (InBytesPerLine % OutPayloadSizeInformation.PayloadSize != 0)
434     Записывает в OutPayloadSizeInformation.PayloadSize значение OutPayloadSizeInformation.PayloadSize + PixelGroupSize - (OutPayloadSizeInformation.PayloadSize % PixelGroupSize)
436   Записывает в OutPayloadSizeInformation.bIsExactFit значение InBytesPerLine % OutPayloadSizeInformation.PayloadSize == 0
437   Завершает вызов без значения
441 Объявляет — uint32 ClosestPayloadSizeToPadTo = FMath::Max(MaxPayloadSize - (MaxPayloadSize % PixelGroupSize), MinPayloadSize);
443 Цикл с условием — while (true)
445   Объявляет — const uint32 TestPacketSize = InBytesPerLine / NumberOfPacketsPerLine;
446   Если (TestPacketSize < MinPayloadSize)
448     Выходит из ближайшего цикла или switch — break;
451   Если (TestPacketSize <= MaxPayloadSize)
453     Если ((TestPacketSize % PixelGroupSize) == 0)
456       Если (InBytesPerLine % TestPacketSize < (InBytesPerLine % ClosestPayloadSizeToPadTo))
458         Записывает в ClosestPayloadSizeToPadTo значение FMath::Max(TestPacketSize, MinPayloadSize)
461       Если ((InBytesPerLine % NumberOfPacketsPerLine) == 0)
463         Записывает в OutPayloadSizeInformation.PayloadSize значение TestPacketSize
464         Записывает в OutPayloadSizeInformation.bIsExactFit значение true
465         Завершает вызов без значения
470   Операция — ++NumberOfPacketsPerLine
473 Записывает в OutPayloadSizeInformation.PayloadSize значение ClosestPayloadSizeToPadTo
474 Записывает в OutPayloadSizeInformation.bIsExactFit значение false
475 Завершает вызов без значения
```

<a id="sym-900699"></a>

## UE::RivermaxMediaUtils::Private::MediaOutputFrameLockingToRivermax

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.cpp, строка 478 · function

```
UE::RivermaxCore::EFrameLockingMode UE::RivermaxMediaUtils::Private::MediaOutputFrameLockingToRivermax(ERivermaxFrameLockingMode InFrameLockingMode)
```

AST · строки 478–498

```
480 Объявляет — using namespace UE::RivermaxCore;
482 Выбор ветви — switch (InFrameLockingMode)
484   Ветка ERivermaxFrameLockingMode::FreeRun
486     Возвращает EFrameLockingMode::FreeRun
488   Ветка ERivermaxFrameLockingMode::BlockOnReservation
490     Возвращает EFrameLockingMode::BlockOnReservation
492   Ветка default
494     Вызывает checkNoEntry()
495     Возвращает EFrameLockingMode::FreeRun
```

<a id="sym-900700"></a>

## UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 47 · prototype

```
UE::RivermaxCore::ESamplingType UE::RivermaxMediaUtils::Private::PixelFormatToRivermaxSamplingType(ERivermaxPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0901.md#sym-900689)

<a id="sym-900701"></a>

## UE::RivermaxMediaUtils::Private::RivermaxSamplingTypeToPixelFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 48 · prototype

```
ERivermaxPixelFormat UE::RivermaxMediaUtils::Private::RivermaxSamplingTypeToPixelFormat(UE::RivermaxCore::ESamplingType InSamplingType)
```

[Разбор связанной реализации](symbols-0901.md#sym-900693)

<a id="sym-900702"></a>

## UE::RivermaxMediaUtils::Private::MediaOutputAlignmentToRivermaxAlignment

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 49 · prototype

```
UE::RivermaxCore::ERivermaxAlignmentMode UE::RivermaxMediaUtils::Private::MediaOutputAlignmentToRivermaxAlignment(ERivermaxMediaAlignmentMode InAlignmentMode)
```

[Разбор связанной реализации](symbols-0901.md#sym-900692)

<a id="sym-900703"></a>

## UE::RivermaxMediaUtils::Private::MediaOutputFrameLockingToRivermax

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 50 · prototype

```
UE::RivermaxCore::EFrameLockingMode UE::RivermaxMediaUtils::Private::MediaOutputFrameLockingToRivermax(ERivermaxFrameLockingMode InFrameLockingMode)
```

[Разбор связанной реализации](symbols-0901.md#sym-900699)

<a id="sym-900704"></a>

## UE::RivermaxMediaUtils::Private::GetBufferDescription

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 51 · prototype

```
FSourceBufferDesc UE::RivermaxMediaUtils::Private::GetBufferDescription(const FIntPoint & Resolution,ERivermaxPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0901.md#sym-900690)

<a id="sym-900705"></a>

## UE::RivermaxMediaUtils::Private::GetComputeShaderGroupCount

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 64 · prototype

```
FIntVector UE::RivermaxMediaUtils::Private::GetComputeShaderGroupCount(uint32 NumberOfElements)
```

[Разбор связанной реализации](symbols-0901.md#sym-900696)

Комментарий исходника

```
Computes the dispatch group count for a 2110 buffer conversion compute shader.

Each group in the shader is declared as [numthreads(512,1,1)], which means
512 threads are launched per group. In the future we should consider using multi dimensional 
dispatch group count with a smaller group size.
NumberOfElements - The total number of elements (e.g. pixels or items) that need to be processed.

Returns FIntVector giving the number of groups to dispatch in each dimension. 
It needs to reflect DISPATCH_GROUP_COUNT in RivermaxShaders.usf.
```

<a id="sym-900706"></a>

## UE::RivermaxMediaUtils::Private::GetAlignedResolution

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 67 · prototype

```
FIntPoint UE::RivermaxMediaUtils::Private::GetAlignedResolution(const UE::RivermaxCore::FVideoFormatInfo & InFormatInfo,const FIntPoint & ResolutionToAlign)
```

[Разбор связанной реализации](symbols-0901.md#sym-900691)

Комментарий исходника

```
Gets a resolution aligned to a pixel group specified for the provided video format as per 2110-20 requirements.
```

<a id="sym-900707"></a>

## UE::RivermaxMediaUtils::Private::StreamOptionsToSDPDescription

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 73 · prototype

```
bool UE::RivermaxMediaUtils::Private::StreamOptionsToSDPDescription(const UE::RivermaxCore::FRivermaxOutputOptions & Options,TArray<char> & OutSDPDescription)
```

[Разбор связанной реализации](symbols-0901.md#sym-900697)

Комментарий исходника

```
Convert a set of streaming option to its SDP description.
Returns true if SDP could successfully be created from rivermax options.
```

<a id="sym-900708"></a>

## UE::RivermaxMediaUtils::Private::FindPayloadSize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 80 · prototype

```
void UE::RivermaxMediaUtils::Private::FindPayloadSize(uint32 InBytesPerLine,const uint32 PixelGroupSize,FPayloadSizeInformation & OutPayloadSizeInformation)
```

[Разбор связанной реализации](symbols-0901.md#sym-900698)

Комментарий исходника

```
Find the right size for the data portion of the UDP packet. It is generally desired to maximize the size of the packet and make it as close
possible to the maximum UDP packet size which is typically 1500 with the header.
OutPayloadSizeInformation contains information about the packet that requires smallest padding if an exact packet that fits equal number of bytes isn't found.
```

<a id="sym-900709"></a>

## FRivermaxMediaVersion::FRivermaxMediaVersion

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxMediaUtils.h, строка 107 · function

```
FRivermaxMediaVersion::FRivermaxMediaVersion()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-900710"></a>

## URivermaxTimecodeProvider::FetchTimecode

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxTimecodeProvider.cpp, строка 13 · function

```
bool URivermaxTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

AST · строки 13–39

```
15 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
16 Если (RivermaxModule && RivermaxModule->GetRivermaxManager() && RivermaxModule->GetRivermaxManager()->IsLibraryInitialized())
19   Объявляет — const uint64 CurrentTime = RivermaxModule->GetRivermaxManager()->GetTime();
20   Объявляет — FTimespan CurrentTimespan = FTimespan(CurrentTime / ETimespan::NanosecondsPerTick);
23   Обновляет CurrentTimespan операцией -= с FTimespan(DaylightSavingTimeHourOffset, 0, 0)
26   Обновляет CurrentTimespan операцией -= с FTimespan(0, 0, UTCSecondsOffset)
28   Объявляет — constexpr bool bRollOver = true;
29   Объявляет — FTimecode Timecode = FTimecode::FromTimespan(CurrentTimespan, FrameRate, bRollOver);
30   Записывает в OutFrameTime значение FQualifiedFrameTime(Timecode, FrameRate)
33   Обновляет OutFrameTime.Time.FrameNumber операцией -= с FFrameNumber(PTPToLTCTimecodeFrameOffset)
35   Возвращает true
38 Возвращает false
```

<a id="sym-900711"></a>

## URivermaxTimecodeProvider::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxTimecodeProvider.cpp, строка 41 · function

```
bool URivermaxTimecodeProvider::Initialize(class UEngine * InEngine)
```

AST · строки 41–84

```
43 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
45 Объявляет — IRivermaxCoreModule* RivermaxModule = FModuleManager::GetModulePtr<IRivermaxCoreModule>("RivermaxCore");
46 Если (RivermaxModule == nullptr || RivermaxModule->IsAvailable() == false)
48   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Can't initialize Rivermax TimecodeProvider, Rivermax Core Module isn't available.")
49   Записывает в State значение ETimecodeProviderSynchronizationState::Error
50   Возвращает false
53 Объявляет — TSharedPtr<UE::RivermaxCore::IRivermaxManager> Manager = RivermaxModule->GetRivermaxManager();
54 Если (!Manager->ValidateLibraryIsLoaded())
56   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Can't initialize Rivermax TimecodeProvider, library isn't initialized.")
57   Записывает в State значение ETimecodeProviderSynchronizationState::Error
58   Возвращает false
61 Если (RivermaxModule->GetRivermaxManager()->GetDevices().Num() <= 0)
63   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Can't initialize Rivermax TimecodeProvider, no compatible devices were found.")
64   Записывает в State значение ETimecodeProviderSynchronizationState::Error
65   Возвращает false
68 Объявляет — const ERivermaxTimeSource TimeSource = RivermaxModule->GetRivermaxManager()->GetTimeSource();
69 Если ((TimeSource != ERivermaxTimeSource::PTP) && (TimeSource != ERivermaxTimeSource::System))
71   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Can't initialize Rivermax TimecodeProvider, Rivermax clock type isn't supported.")
72   Записывает в State значение ETimecodeProviderSynchronizationState::Error
73   Возвращает false
76 Если (TimeSource == ERivermaxTimeSource::System)
78   Вызывает UE_LOGF(LogRivermaxMedia, Warning, "Rivermax clock is using system time. Make sure it's synchronized to PTP to get expected results.")
81 Записывает в State значение ETimecodeProviderSynchronizationState::Synchronized
83 Возвращает true
```

<a id="sym-900712"></a>

## URivermaxTimecodeProvider::Shutdown

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Private/RivermaxTimecodeProvider.cpp, строка 86 · function

```
void URivermaxTimecodeProvider::Shutdown(class UEngine * InEngine)
```

Выполняет присваивание State из ETimecodeProviderSynchronizationState::Closed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-900713"></a>

## IRivermaxMediaModule::Get

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/IRivermaxMediaModule.h, строка 20 · function

```
IRivermaxMediaModule & IRivermaxMediaModule::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает FModuleManager::LoadModuleChecked<IRivermaxMediaModule>("RivermaxMedia")
```

<a id="sym-900714"></a>

## IRivermaxMediaModule::IsAvailable

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/IRivermaxMediaModule.h, строка 25 · function

```
bool IRivermaxMediaModule::IsAvailable()
```

AST · строки 25–28

```
27 Возвращает FModuleManager::Get().IsModuleLoaded("RivermaxMedia")
```

<a id="sym-900715"></a>

## IRivermaxMediaModule::CreatePlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/IRivermaxMediaModule.h, строка 35 · prototype

```
TSharedPtr<IMediaPlayer> IRivermaxMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-900716"></a>

## URivermaxCustomTimeStep::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 22 · prototype

```
bool URivermaxCustomTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0901.md#sym-900473)

Комментарий исходника

```
~ Begin UFixedFrameRateCustomTimeStep interface
```

<a id="sym-900717"></a>

## URivermaxCustomTimeStep::Shutdown

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 23 · prototype

```
void URivermaxCustomTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0901.md#sym-900474)

<a id="sym-900718"></a>

## URivermaxCustomTimeStep::UpdateTimeStep

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 24 · prototype

```
bool URivermaxCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0901.md#sym-900475)

<a id="sym-900719"></a>

## URivermaxCustomTimeStep::GetSynchronizationState

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 25 · prototype

```
ECustomTimeStepSynchronizationState URivermaxCustomTimeStep::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900476)

<a id="sym-900720"></a>

## URivermaxCustomTimeStep::GetFixedFrameRate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 26 · prototype

```
FFrameRate URivermaxCustomTimeStep::GetFixedFrameRate() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900477)

<a id="sym-900721"></a>

## URivermaxCustomTimeStep::GetLastSyncCountDelta

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 30 · prototype

```
uint32 URivermaxCustomTimeStep::GetLastSyncCountDelta() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900478)

Комментарий исходника

```
~ UGenlockedCustomTimeStep interface
```

<a id="sym-900722"></a>

## URivermaxCustomTimeStep::IsLastSyncDataValid

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 31 · prototype

```
bool URivermaxCustomTimeStep::IsLastSyncDataValid() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900479)

<a id="sym-900723"></a>

## URivermaxCustomTimeStep::GetSyncRate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 32 · prototype

```
FFrameRate URivermaxCustomTimeStep::GetSyncRate() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900480)

<a id="sym-900724"></a>

## URivermaxCustomTimeStep::WaitForSync

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 33 · prototype

```
bool URivermaxCustomTimeStep::WaitForSync()
```

[Разбор связанной реализации](symbols-0901.md#sym-900481)

<a id="sym-900725"></a>

## URivermaxCustomTimeStep::PostEditChangeChainProperty

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 37 · prototype

```
void URivermaxCustomTimeStep::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900482)

<a id="sym-900726"></a>

## URivermaxCustomTimeStep::WaitForNextFrame

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 44 · prototype

```
bool URivermaxCustomTimeStep::WaitForNextFrame()
```

[Разбор связанной реализации](symbols-0901.md#sym-900483)

Комментарий исходника

```
Waits for the next frame based on frame rate settings
```

<a id="sym-900727"></a>

## URivermaxCustomTimeStep::OnRivermaxManagerInitialized

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 47 · prototype

```
void URivermaxCustomTimeStep::OnRivermaxManagerInitialized()
```

[Разбор связанной реализации](symbols-0901.md#sym-900484)

Комментарий исходника

```
We wait for Rivermax Manager to be initialized to do final verification before going to Synchronized state`
```

<a id="sym-900728"></a>

## URivermaxCustomTimeStep::EnableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 50 · prototype

```
void URivermaxCustomTimeStep::EnableMonitoring()
```

[Разбор связанной реализации](symbols-0901.md#sym-900485)

Комментарий исходника

```
Adds current frame rate to boundary monitor
```

<a id="sym-900729"></a>

## URivermaxCustomTimeStep::DisableMonitoring

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxCustomTimeStep.h, строка 53 · prototype

```
void URivermaxCustomTimeStep::DisableMonitoring()
```

[Разбор связанной реализации](symbols-0901.md#sym-900486)

Комментарий исходника

```
Removes current frame rate to boundary monitor
```

<a id="sym-900730"></a>

## URivermaxMediaCapture::GetOutputOptions

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 27 · prototype

```
UE::RivermaxCore::FRivermaxOutputOptions URivermaxMediaCapture::GetOutputOptions() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900490)

Комментарий исходника

```
Rivermax capture specific API to provide stream options access
```

<a id="sym-900731"></a>

## URivermaxMediaCapture::GetLastPresentedFrameInformation

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 30 · prototype

```
void URivermaxMediaCapture::GetLastPresentedFrameInformation(UE::RivermaxCore::FPresentedFrameInfo & OutFrameInfo) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900491)

Комментарий исходника

```
Returns information about last presented frame on the output stream
```

<a id="sym-900732"></a>

## URivermaxMediaCapture::WaitForGPU

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 33 · prototype

```
void URivermaxMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0901.md#sym-900492)

Комментарий исходника

```
In cases of GPUDirect we should manually wait for work to be done.
```

<a id="sym-900733"></a>

## URivermaxMediaCapture::HasFinishedProcessing

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 38 · prototype

```
bool URivermaxMediaCapture::HasFinishedProcessing() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900499)

Комментарий исходника

```
~ Begin UMediaCapture interface
```

<a id="sym-900734"></a>

## URivermaxMediaCapture::ValidateMediaOutput

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 40 · prototype

```
bool URivermaxMediaCapture::ValidateMediaOutput() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900493)

<a id="sym-900735"></a>

## URivermaxMediaCapture::InitializeCapture

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 41 · prototype

```
bool URivermaxMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0901.md#sym-900494)

<a id="sym-900736"></a>

## URivermaxMediaCapture::UpdateSceneViewportImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 42 · prototype

```
bool URivermaxMediaCapture::UpdateSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0901.md#sym-900495)

<a id="sym-900737"></a>

## URivermaxMediaCapture::UpdateRenderTargetImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 43 · prototype

```
bool URivermaxMediaCapture::UpdateRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0901.md#sym-900496)

<a id="sym-900738"></a>

## URivermaxMediaCapture::StopCaptureImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 44 · prototype

```
void URivermaxMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0901.md#sym-900497)

<a id="sym-900739"></a>

## URivermaxMediaCapture::ShouldCaptureRHIResource

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 45 · prototype

```
bool URivermaxMediaCapture::ShouldCaptureRHIResource() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900498)

<a id="sym-900740"></a>

## URivermaxMediaCapture::OnFrameCaptured_RenderingThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 46 · prototype

```
void URivermaxMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0901.md#sym-900507)

<a id="sym-900741"></a>

## URivermaxMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 47 · prototype

```
void URivermaxMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900508)

<a id="sym-900742"></a>

## URivermaxMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 48 · prototype

```
void URivermaxMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900509)

<a id="sym-900743"></a>

## URivermaxMediaCapture::OnFrameCaptured_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 49 · prototype

```
void URivermaxMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

[Разбор связанной реализации](symbols-0901.md#sym-900510)

<a id="sym-900744"></a>

## URivermaxMediaCapture::SupportsAnyThreadCapture

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 50 · function

```
bool URivermaxMediaCapture::SupportsAnyThreadCapture() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-900745"></a>

## URivermaxMediaCapture::SupportsAutoRestart

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 54 · function

```
bool URivermaxMediaCapture::SupportsAutoRestart() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-900746"></a>

## URivermaxMediaCapture::GetCustomOutputSize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 60 · prototype

```
FIntPoint URivermaxMediaCapture::GetCustomOutputSize(const FIntPoint & InSize) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900511)

Комментарий исходника

```
For custom conversion, methods that need to be overriden
```

<a id="sym-900747"></a>

## URivermaxMediaCapture::GetCustomOutputResourceType

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 61 · prototype

```
EMediaCaptureResourceType URivermaxMediaCapture::GetCustomOutputResourceType() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900512)

<a id="sym-900748"></a>

## URivermaxMediaCapture::GetCustomBufferDescription

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 62 · prototype

```
FRDGBufferDesc URivermaxMediaCapture::GetCustomBufferDescription(const FIntPoint & InDesiredSize) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900513)

<a id="sym-900749"></a>

## URivermaxMediaCapture::OnCustomCapture_RenderingThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 63 · prototype

```
void URivermaxMediaCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGBufferRef OutputBuffer,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

[Разбор связанной реализации](symbols-0901.md#sym-900514)

<a id="sym-900750"></a>

## URivermaxMediaCapture::IsOutputSynchronizationSupported

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 64 · function

```
bool URivermaxMediaCapture::IsOutputSynchronizationSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-900751"></a>

## URivermaxMediaCapture::GetAnalyticsEventPrefix

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 67 · prototype

```
FString URivermaxMediaCapture::GetAnalyticsEventPrefix() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900516)

<a id="sym-900752"></a>

## URivermaxMediaCapture::GetAnalyticsEventAttributes

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 68 · prototype

```
void URivermaxMediaCapture::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900517)

<a id="sym-900753"></a>

## URivermaxMediaCapture::IsReadyForFinishDestroy

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 73 · prototype

```
bool URivermaxMediaCapture::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0901.md#sym-900518)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-900754"></a>

## URivermaxMediaCapture::OnInitializationCompleted

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 77 · prototype

```
void URivermaxMediaCapture::OnInitializationCompleted(bool bHasSucceed)
```

[Разбор связанной реализации](symbols-0901.md#sym-900519)

Комментарий исходника

```
~ Begin IRivermaxOutputStreamListener interface
```

<a id="sym-900755"></a>

## URivermaxMediaCapture::OnStreamError

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 78 · prototype

```
void URivermaxMediaCapture::OnStreamError()
```

[Разбор связанной реализации](symbols-0901.md#sym-900520)

<a id="sym-900756"></a>

## URivermaxMediaCapture::OnPreFrameEnqueue

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 79 · prototype

```
void URivermaxMediaCapture::OnPreFrameEnqueue()
```

[Разбор связанной реализации](symbols-0901.md#sym-900521)

<a id="sym-900757"></a>

## URivermaxMediaCapture::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 86 · prototype

```
bool URivermaxMediaCapture::Initialize(const UE::RivermaxCore::FRivermaxOutputOptions & InMediaOutput)
```

[Разбор связанной реализации](symbols-0901.md#sym-900500)

Комментарий исходника

```
Initializes capture and launches stream creation.
```

<a id="sym-900758"></a>

## URivermaxMediaCapture::ConfigureCapture

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 93 · prototype

```
bool URivermaxMediaCapture::ConfigureCapture() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900502)

Комментарий исходника

```
Checks whether the provided options are valid to start the capture.
Resolves the interface address and ensures the resolution is aligned to the nearest pixel group.
Returns false if the stream cannot be configured based on the provided settings.
```

<a id="sym-900759"></a>

## URivermaxMediaCapture::AddFrameReservationPass

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 96 · prototype

```
void URivermaxMediaCapture::AddFrameReservationPass(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0901.md#sym-900503)

Комментарий исходника

```
Enqueues a RHI lambda to reserve a spot for the next frame to capture
```

<a id="sym-900760"></a>

## URivermaxMediaCapture::OnFrameCapturedInternal_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 99 · prototype

```
void URivermaxMediaCapture::OnFrameCapturedInternal_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0901.md#sym-900505)

Комментарий исходника

```
Common method called for non gpudirect route when a frame is captured, either from render thread or any thread
```

<a id="sym-900761"></a>

## URivermaxMediaCapture::OnRHIResourceCapturedInternal_AnyThread

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaCapture.h, строка 102 · prototype

```
void URivermaxMediaCapture::OnRHIResourceCapturedInternal_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

[Разбор связанной реализации](symbols-0901.md#sym-900506)

Комментарий исходника

```
Common method called for gpudirect route when a frame is captured, either from render thread or any thread
```

<a id="sym-900762"></a>

## URivermaxMediaOutput::Validate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 55 · prototype

```
bool URivermaxMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900531)

Комментарий исходника

```
~ Begin UMediaOutput interface
```

<a id="sym-900763"></a>

## URivermaxMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 56 · prototype

```
FIntPoint URivermaxMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900532)

<a id="sym-900764"></a>

## URivermaxMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 57 · prototype

```
EPixelFormat URivermaxMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900533)

<a id="sym-900765"></a>

## URivermaxMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 58 · prototype

```
EMediaCaptureConversionOperation URivermaxMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900534)

<a id="sym-900766"></a>

## URivermaxMediaOutput::GetDescriptionString

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 61 · prototype

```
FString URivermaxMediaOutput::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900535)

<a id="sym-900767"></a>

## URivermaxMediaOutput::GetDetailsPanelInfoElements

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 62 · prototype

```
void URivermaxMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900536)

<a id="sym-900768"></a>

## URivermaxMediaOutput::ExportSDP

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 68 · prototype

```
void URivermaxMediaOutput::ExportSDP(const FString & InPath)
```

[Разбор связанной реализации](symbols-0901.md#sym-900537)

Комментарий исходника

```
Saves SDP into the file fath.
```

<a id="sym-900769"></a>

## URivermaxMediaOutput::GenerateStreamOptions

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 71 · prototype

```
UE::RivermaxCore::FRivermaxOutputOptions URivermaxMediaOutput::GenerateStreamOptions() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900538)

Комментарий исходника

```
Aggregates URivermaxMediaOutput settings into FRivermaxOutputOptions that have information about individual stream types.
```

<a id="sym-900770"></a>

## URivermaxMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 74 · prototype

```
UMediaCapture * URivermaxMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0901.md#sym-900539)

<a id="sym-900771"></a>

## URivermaxMediaOutput::Serialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 80 · prototype

```
void URivermaxMediaOutput::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0901.md#sym-900540)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-900772"></a>

## URivermaxMediaOutput::PostLoad

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 81 · prototype

```
void URivermaxMediaOutput::PostLoad()
```

[Разбор связанной реализации](symbols-0901.md#sym-900541)

<a id="sym-900773"></a>

## URivermaxMediaOutput::CanEditChange

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 83 · prototype

```
bool URivermaxMediaOutput::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900542)

<a id="sym-900774"></a>

## URivermaxMediaOutput::PostEditChangeChainProperty

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaOutput.h, строка 84 · prototype

```
void URivermaxMediaOutput::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900543)

<a id="sym-900775"></a>

## URivermaxMediaSource::URivermaxMediaSource

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 23 · prototype

```
URivermaxMediaSource::URivermaxMediaSource()
```

[Разбор связанной реализации](symbols-0901.md#sym-900640)

<a id="sym-900776"></a>

## URivermaxMediaSource::GetMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 77 · prototype

```
bool URivermaxMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900641)

Комментарий исходника

```
~ Begin IMediaOptions interface
```

<a id="sym-900777"></a>

## URivermaxMediaSource::GetMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 78 · prototype

```
int64 URivermaxMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900642)

<a id="sym-900778"></a>

## URivermaxMediaSource::GetMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 79 · prototype

```
FString URivermaxMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900643)

<a id="sym-900779"></a>

## URivermaxMediaSource::HasMediaOption

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 80 · prototype

```
bool URivermaxMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900644)

<a id="sym-900780"></a>

## URivermaxMediaSource::PostLoad

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 83 · prototype

```
void URivermaxMediaSource::PostLoad()
```

[Разбор связанной реализации](symbols-0901.md#sym-900646)

<a id="sym-900781"></a>

## URivermaxMediaSource::Serialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 84 · prototype

```
void URivermaxMediaSource::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0901.md#sym-900645)

<a id="sym-900782"></a>

## URivermaxMediaSource::GetUrl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 88 · prototype

```
FString URivermaxMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900647)

Комментарий исходника

```
~ Begin UMediaSource interface
```

<a id="sym-900783"></a>

## URivermaxMediaSource::Validate

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 89 · prototype

```
bool URivermaxMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900648)

<a id="sym-900784"></a>

## URivermaxMediaSource::GetDescriptionString

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 92 · prototype

```
FString URivermaxMediaSource::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900649)

<a id="sym-900785"></a>

## URivermaxMediaSource::GetDetailsPanelInfoElements

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxMediaSource.h, строка 93 · prototype

```
void URivermaxMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900650)

<a id="sym-900786"></a>

## URivermaxTimecodeProvider::FetchTimecode

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxTimecodeProvider.h, строка 33 · prototype

```
bool URivermaxTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

[Разбор связанной реализации](symbols-0901.md#sym-900710)

Комментарий исходника

```
~ UTimecodeProvider interface
```

<a id="sym-900787"></a>

## URivermaxTimecodeProvider::GetSynchronizationState

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxTimecodeProvider.h, строка 34 · function

```
ETimecodeProviderSynchronizationState URivermaxTimecodeProvider::GetSynchronizationState() const
```

AST · строки 34–34

```
34 Возвращает State
```

<a id="sym-900788"></a>

## URivermaxTimecodeProvider::Initialize

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxTimecodeProvider.h, строка 35 · prototype

```
bool URivermaxTimecodeProvider::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0901.md#sym-900711)

<a id="sym-900789"></a>

## URivermaxTimecodeProvider::Shutdown

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxTimecodeProvider.h, строка 36 · prototype

```
void URivermaxTimecodeProvider::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0901.md#sym-900712)

<a id="sym-900790"></a>

## URivermaxTimecodeProvider::SupportsAutoDetected

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/Public/RivermaxTimecodeProvider.h, строка 37 · function

```
bool URivermaxTimecodeProvider::SupportsAutoDetected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-900791"></a>

## UAssetDefinition_RivermaxMediaOutput::GetAssetDisplayName

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/AssetDefinition/AssetDefinition_RivermaxMediaOutput.h, строка 14 · function

```
FText UAssetDefinition_RivermaxMediaOutput::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_RivermaxMediaOutput", "Rivermax Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_RivermaxMediaOutput", "Rivermax Media Output")
```

<a id="sym-900792"></a>

## UAssetDefinition_RivermaxMediaOutput::GetAssetClass

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/AssetDefinition/AssetDefinition_RivermaxMediaOutput.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_RivermaxMediaOutput::GetAssetClass() const
```

Возвращает результат URivermaxMediaOutput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает URivermaxMediaOutput::StaticClass()
```

<a id="sym-900793"></a>

## UAssetDefinition_RivermaxMediaOutput::GetAssetCategories

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/AssetDefinition/AssetDefinition_RivermaxMediaOutput.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_RivermaxMediaOutput::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_RivermaxMediaOutputSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-900794"></a>

## UAssetDefinition_RivermaxMediaSource::GetAssetDisplayName

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/AssetDefinition/AssetDefinition_RivermaxMediaSource.h, строка 14 · function

```
FText UAssetDefinition_RivermaxMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_RivermaxMediaSource", "Rivermax Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_RivermaxMediaSource", "Rivermax Media Source")
```

<a id="sym-900795"></a>

## UAssetDefinition_RivermaxMediaSource::GetAssetClass

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/AssetDefinition/AssetDefinition_RivermaxMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_RivermaxMediaSource::GetAssetClass() const
```

Возвращает результат URivermaxMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает URivermaxMediaSource::StaticClass()
```

<a id="sym-900796"></a>

## UAssetDefinition_RivermaxMediaSource::GetAssetCategories

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/AssetDefinition/AssetDefinition_RivermaxMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_RivermaxMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_RivermaxMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-900797"></a>

## FRivermaxMediaDetailsCustomization::MakeInstance

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaDetailsCustomization.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FRivermaxMediaDetailsCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FRivermaxMediaDetailsCustomization>()
```

<a id="sym-900798"></a>

## FRivermaxMediaDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaDetailsCustomization.cpp, строка 19 · function

```
void FRivermaxMediaDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–41

```
21 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
22 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
24 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < CustomizedObjects.Num(); ++ObjectIndex)
27   Объявляет — const TWeakObjectPtr<UObject> Obj = CustomizedObjects[ObjectIndex];
29   Если (URivermaxMediaOutput* Output = Cast<URivermaxMediaOutput>(Obj.Get()))
31     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Advanced", FText::FromString("Advanced"), ECategoryPriority::Important);
32     Операция — Category.AddCustomRow(FText::FromString("Export SDP")) .ValueContent() [ SNew(SButton) .Text(FText::FromString("Export SDP")) .OnClicked(FOnClicked::CreateRaw(this, &FRivermaxMediaDetailsCustomization::OnExportSDP, Output)) ]
```

<a id="sym-900799"></a>

## FRivermaxMediaDetailsCustomization::OnExportSDP

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaDetailsCustomization.cpp, строка 43 · function

```
FReply FRivermaxMediaDetailsCustomization::OnExportSDP(URivermaxMediaOutput * Output)
```

AST · строки 43–67

```
45 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
46 Если (DesktopPlatform)
48   Объявляет — TArray<FString> OutFilenames;
49   Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
51   Объявляет — bool bSuccess = DesktopPlatform->SaveFileDialog( ParentWindowHandle, TEXT("Export SDP File"), FPaths::ProjectDir(), TEXT("Rivermax Media Output.sdp"), TEXT("SDP Files (*.sdp)|*.sdp"), EFileDialogFlags::None, OutFilenames );
61   Если (bSuccess && OutFilenames.Num() > 0)
63     Вызывает Output->ExportSDP(OutFilenames[0])
66 Возвращает FReply::Handled()
```

<a id="sym-900800"></a>

## FRivermaxMediaDetailsCustomization::MakeInstance

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaDetailsCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FRivermaxMediaDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0901.md#sym-900797)

<a id="sym-900801"></a>

## FRivermaxMediaDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaDetailsCustomization.h, строка 18 · prototype

```
void FRivermaxMediaDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0901.md#sym-900798)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-900802"></a>

## FRivermaxMediaDetailsCustomization::OnExportSDP

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaDetailsCustomization.h, строка 24 · prototype

```
FReply FRivermaxMediaDetailsCustomization::OnExportSDP(URivermaxMediaOutput * Output)
```

[Разбор связанной реализации](symbols-0901.md#sym-900799)

Комментарий исходника

```
Shows up a path selection dialog and exports SDP there. Currently only works in Media Output and not in ndisplay.
```

<a id="sym-900803"></a>

## FRivermaxStreamCustomization::CustomizeHeader

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaPropertyCustomization.cpp, строка 15 · function

```
void FRivermaxStreamCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 15–44

```
17 Объявляет — TSharedPtr<IPropertyHandle> StreamTypeHandle = StructHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FRivermaxAncStream, StreamType));
19 Объявляет — FText HeaderText;
20 Если (StreamTypeHandle.IsValid())
22   Объявляет — FString EnumValue;
23   Если (StreamTypeHandle->GetValueAsFormattedString(EnumValue) == FPropertyAccess::Success)
25     Записывает в HeaderText значение FText::FromString(EnumValue)
27   Иначе
29     Записывает в HeaderText значение StreamTypeHandle->GetPropertyDisplayName()
32 Иначе
35   Записывает в HeaderText значение FText::FromString(TEXT("Video Stream"))
38 Операция — HeaderRow.NameContent() [ SNew(STextBlock) .Text(HeaderText) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]
```

<a id="sym-900804"></a>

## FRivermaxStreamCustomization::CustomizeChildren

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaPropertyCustomization.cpp, строка 46 · function

```
void FRivermaxStreamCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 46–81

```
51 Объявляет — uint32 NumChildren = 0;
52 Вызывает StructHandle->GetNumChildren(NumChildren)
53 Объявляет — FName InterfaceAddressName = GET_MEMBER_NAME_CHECKED(FRivermaxStream, InterfaceAddress);
54 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
56   Объявляет — TSharedPtr<IPropertyHandle> Child = StructHandle->GetChildHandle(ChildIndex);
57   Если (!Child.IsValid() || !Child->GetProperty())
59     Переходит к следующей итерации — continue;
62   Если (Child->GetProperty()->GetFName() == InterfaceAddressName)
64     Объявляет — FString InitialValue;
65     Если (Child->GetValue(InitialValue) != FPropertyAccess::Success)
67       Вызывает Child->GetValueAsFormattedString(InitialValue)
70     Вызывает UE::RivermaxCore::Utils::AddInterfaceAddressRow( ChildBuilder, Child.ToSharedRef(), InitialValue, CustomizationUtils)
76   Иначе
78     Вызывает ChildBuilder.AddProperty(Child.ToSharedRef())
```

<a id="sym-900805"></a>

## FRivermaxStreamCustomization::MakeInstance

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaPropertyCustomization.h, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FRivermaxStreamCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShareable(new FRivermaxStreamCustomization())
```

<a id="sym-900806"></a>

## FRivermaxStreamCustomization::CustomizeHeader

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaPropertyCustomization.h, строка 16 · prototype

```
void FRivermaxStreamCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0901.md#sym-900803)

Комментарий исходника

```
IPropertyTypeCustomization
```

<a id="sym-900807"></a>

## FRivermaxStreamCustomization::CustomizeChildren

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/Customization/RivermaxMediaPropertyCustomization.h, строка 18 · prototype

```
void FRivermaxStreamCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0901.md#sym-900804)

<a id="sym-900808"></a>

## FRivermaxMediaInitializerFeature::IsMediaObjectSupported

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 12 · function

```
bool FRivermaxMediaInitializerFeature::IsMediaObjectSupported(const UObject * MediaObject)
```

AST · строки 12–20

```
14 Если (MediaObject)
16   Возвращает MediaObject->IsA<URivermaxMediaSource>() || MediaObject->IsA<URivermaxMediaOutput>()
19 Возвращает false
```

<a id="sym-900809"></a>

## FRivermaxMediaInitializerFeature::AreMediaObjectsCompatible

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 22 · function

```
bool FRivermaxMediaInitializerFeature::AreMediaObjectsCompatible(const UObject * MediaSource,const UObject * MediaOutput)
```

AST · строки 22–30

```
24 Если (MediaSource && MediaOutput)
26   Возвращает MediaSource->IsA<URivermaxMediaSource>() && MediaOutput->IsA<URivermaxMediaOutput>()
29 Возвращает false
```

<a id="sym-900810"></a>

## FRivermaxMediaInitializerFeature::GetSupportedMediaPropagationTypes

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 32 · function

```
bool FRivermaxMediaInitializerFeature::GetSupportedMediaPropagationTypes(const UObject * MediaSource,const UObject * MediaOutput,EMediaStreamPropagationType & OutPropagationTypes)
```

AST · строки 32–48

```
34 Если (!IsMediaObjectSupported(MediaSource) || !IsMediaObjectSupported(MediaOutput) || !AreMediaObjectsCompatible(MediaSource, MediaOutput))
38   Возвращает false
41 Записывает в OutPropagationTypes значение EMediaStreamPropagationType::LocalUnicast | EMediaStreamPropagationType::LocalMulticast | EMediaStreamPropagationType::Unicast | EMediaStreamPropagationType::Multicast
47 Возвращает true
```

<a id="sym-900811"></a>

## FRivermaxMediaInitializerFeature::InitializeMediaObjectForTile

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 50 · function

```
void FRivermaxMediaInitializerFeature::InitializeMediaObjectForTile(UObject * MediaObject,const FMediaObjectOwnerInfo & OnwerInfo,const FIntPoint & TilePos)
```

AST · строки 50–82

```
52 Если (URivermaxMediaSource* RivermaxMediaSource = Cast<URivermaxMediaSource>(MediaObject))
54   Записывает в RivermaxMediaSource->EvaluationType значение EMediaIOSampleEvaluationType::Timecode
55   Записывает в RivermaxMediaSource->bFramelock значение true
56   Записывает в RivermaxMediaSource->bUseTimeSynchronization значение true
57   Записывает в RivermaxMediaSource->FrameDelay значение 0
58   Записывает в RivermaxMediaSource->VideoStream.bOverrideResolution значение false
59   Записывает в RivermaxMediaSource->VideoStream.FrameRate значение { 60, 1 }
60   Записывает в RivermaxMediaSource->VideoStream.PixelFormat значение ERivermaxPixelFormat::RGB_10bit
61   Записывает в RivermaxMediaSource->VideoStream.InterfaceAddress значение GetRivermaxInterfaceAddress()
62   Записывает в RivermaxMediaSource->VideoStream.StreamAddress значение GenerateStreamAddress(OnwerInfo.OwnerUniqueIdx, TilePos)
63   Записывает в RivermaxMediaSource->VideoStream.Port значение 50000
64   Записывает в RivermaxMediaSource->VideoStream.bUseGPUDirect значение true
66 Иначе
66   Если (URivermaxMediaOutput* RivermaxMediaOutput = Cast<URivermaxMediaOutput>(MediaObject))
68     Записывает в RivermaxMediaOutput->AlignmentMode значение ERivermaxMediaAlignmentMode::FrameCreation
69     Записывает в RivermaxMediaOutput->bDoContinuousOutput значение false
70     Записывает в RivermaxMediaOutput->FrameLockingMode значение ERivermaxFrameLockingMode::BlockOnReservation
71     Записывает в RivermaxMediaOutput->NumberOfTextureBuffers значение 2
72     Записывает в RivermaxMediaOutput->bDoFrameCounterTimestamping значение true
74     Записывает в RivermaxMediaOutput->VideoStream.bOverrideResolution значение false
75     Записывает в RivermaxMediaOutput->VideoStream.FrameRate значение { 60,1 }
76     Записывает в RivermaxMediaOutput->VideoStream.PixelFormat значение ERivermaxPixelFormat::RGB_10bit
77     Записывает в RivermaxMediaOutput->VideoStream.InterfaceAddress значение GetRivermaxInterfaceAddress()
78     Записывает в RivermaxMediaOutput->VideoStream.StreamAddress значение GenerateStreamAddress(OnwerInfo.OwnerUniqueIdx, TilePos)
79     Записывает в RivermaxMediaOutput->VideoStream.Port значение 50000
80     Записывает в RivermaxMediaOutput->VideoStream.bUseGPUDirect значение true
```

<a id="sym-900812"></a>

## FRivermaxMediaInitializerFeature::InitializeMediaObjectForFullFrame

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 84 · function

```
void FRivermaxMediaInitializerFeature::InitializeMediaObjectForFullFrame(UObject * MediaObject,const FMediaObjectOwnerInfo & OnwerInfo)
```

AST · строки 84–133

```
86 Если (URivermaxMediaSource* RivermaxMediaSource = Cast<URivermaxMediaSource>(MediaObject))
88   Записывает в RivermaxMediaSource->EvaluationType значение EMediaIOSampleEvaluationType::Timecode
89   Записывает в RivermaxMediaSource->bFramelock значение true
90   Записывает в RivermaxMediaSource->bUseTimeSynchronization значение true
91   Записывает в RivermaxMediaSource->FrameDelay значение 0
92   Записывает в RivermaxMediaSource->VideoStream.bOverrideResolution значение false
93   Записывает в RivermaxMediaSource->VideoStream.FrameRate значение { 60, 1 }
94   Записывает в RivermaxMediaSource->VideoStream.PixelFormat значение ERivermaxPixelFormat::RGB_10bit
95   Записывает в RivermaxMediaSource->VideoStream.InterfaceAddress значение GetRivermaxInterfaceAddress()
96   Записывает в RivermaxMediaSource->VideoStream.StreamAddress значение GenerateStreamAddress(OnwerInfo.ClusterNodeUniqueIdx.Get(0), OnwerInfo.OwnerUniqueIdx, OnwerInfo.OwnerType)
97   Записывает в RivermaxMediaSource->VideoStream.Port значение 50000
98   Записывает в RivermaxMediaSource->VideoStream.bUseGPUDirect значение true
100 Иначе
100   Если (URivermaxMediaOutput* RivermaxMediaOutput = Cast<URivermaxMediaOutput>(MediaObject))
102     Записывает в RivermaxMediaOutput->FrameLockingMode значение ERivermaxFrameLockingMode::BlockOnReservation
103     Записывает в RivermaxMediaOutput->NumberOfTextureBuffers значение 2
104     Записывает в RivermaxMediaOutput->VideoStream.bOverrideResolution значение false
105     Записывает в RivermaxMediaOutput->VideoStream.PixelFormat значение ERivermaxPixelFormat::RGB_10bit
106     Записывает в RivermaxMediaOutput->VideoStream.InterfaceAddress значение GetRivermaxInterfaceAddress()
107     Записывает в RivermaxMediaOutput->VideoStream.StreamAddress значение GenerateStreamAddress(OnwerInfo.ClusterNodeUniqueIdx.Get(0), OnwerInfo.OwnerUniqueIdx, OnwerInfo.OwnerType)
108     Записывает в RivermaxMediaOutput->VideoStream.Port значение 50000
110     Выбор ветви — switch (OnwerInfo.OwnerType)
112       Ветка FMediaObjectOwnerInfo::EMediaObjectOwnerType::ICVFXCamera
113       Ветка FMediaObjectOwnerInfo::EMediaObjectOwnerType::Viewport
114         Записывает в RivermaxMediaOutput->AlignmentMode значение ERivermaxMediaAlignmentMode::FrameCreation
115         Записывает в RivermaxMediaOutput->bDoContinuousOutput значение false
116         Записывает в RivermaxMediaOutput->bDoFrameCounterTimestamping значение true
117         Записывает в RivermaxMediaOutput->VideoStream.FrameRate значение { 60,1 }
118         Записывает в RivermaxMediaOutput->VideoStream.bUseGPUDirect значение true
119         Выходит из ближайшего цикла или switch — break;
121       Ветка FMediaObjectOwnerInfo::EMediaObjectOwnerType::Backbuffer
122         Записывает в RivermaxMediaOutput->AlignmentMode значение ERivermaxMediaAlignmentMode::AlignmentPoint
123         Записывает в RivermaxMediaOutput->bDoContinuousOutput значение true
124         Записывает в RivermaxMediaOutput->bDoFrameCounterTimestamping значение false
125         Записывает в RivermaxMediaOutput->VideoStream.FrameRate значение { 24,1 }
126         Записывает в RivermaxMediaOutput->VideoStream.bUseGPUDirect значение false
127         Выходит из ближайшего цикла или switch — break;
129       Ветка default
130         Вызывает checkNoEntry()
```

<a id="sym-900813"></a>

## FRivermaxMediaInitializerFeature::GetRivermaxInterfaceAddress

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 135 · function

```
FString FRivermaxMediaInitializerFeature::GetRivermaxInterfaceAddress() const
```

AST · строки 135–156

```
137 Объявляет — FString ResultAddress{ TEXT("*.*.*.*") };
140 Объявляет — IRivermaxCoreModule& RivermaxModule = FModuleManager::LoadModuleChecked<IRivermaxCoreModule>(TEXT("RivermaxCore"));
141 Объявляет — const TConstArrayView<UE::RivermaxCore::FRivermaxDeviceInfo> Devices = RivermaxModule.GetRivermaxManager()->GetDevices();
142 Если (Devices.Num() > 0)
145   Объявляет — TArray<FString> Octets;
146   Вызывает Devices[0].InterfaceAddress.ParseIntoArray(Octets, TEXT("."))
149   Если (Octets.Num() == 4)
151     Записывает в ResultAddress значение FString::Printf(TEXT("%s.%s.%s.*"), *Octets[0], *Octets[1], *Octets[2])
155 Возвращает ResultAddress
```

<a id="sym-900814"></a>

## FRivermaxMediaInitializerFeature::GenerateStreamAddress

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 158 · function

```
FString FRivermaxMediaInitializerFeature::GenerateStreamAddress(uint8 OwnerUniqueIdx,const FIntPoint & TilePos) const
```

AST · строки 158–168

```
160 Объявляет — static const constexpr uint8 MaxVal = TNumericLimits<uint8>::Max();
161 Вызывает checkSlow(TilePos.X < MaxVal && TilePos.Y < MaxVal)
163 Объявляет — static constexpr uint8 AddressOffsetForTiles = 200;
164 Вызывает checkSlow((AddressOffsetForTiles + OwnerUniqueIdx) < MaxVal)
167 Возвращает FString::Printf(TEXT("228.%u.%u.%u"), AddressOffsetForTiles + OwnerUniqueIdx, TilePos.X, TilePos.Y)
```

<a id="sym-900815"></a>

## FRivermaxMediaInitializerFeature::GenerateStreamAddress

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.cpp, строка 170 · function

```
FString FRivermaxMediaInitializerFeature::GenerateStreamAddress(uint8 ClusterNodeUniqueIdx,uint8 OwnerUniqueIdx,const FMediaObjectOwnerInfo::EMediaObjectOwnerType OwnerType) const
```

AST · строки 170–174

```
173 Возвращает FString::Printf(TEXT("228.%u.%u.%u"), ClusterNodeUniqueIdx, static_cast<uint8>(OwnerType), OwnerUniqueIdx)
```

<a id="sym-900816"></a>

## FRivermaxMediaInitializerFeature::IsMediaObjectSupported

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 18 · prototype

```
bool FRivermaxMediaInitializerFeature::IsMediaObjectSupported(const UObject * MediaObject)
```

[Разбор связанной реализации](symbols-0901.md#sym-900808)

Комментарий исходника

```
~ Begin IDisplayClusterModularFeatureMediaInitializer
```

<a id="sym-900817"></a>

## FRivermaxMediaInitializerFeature::AreMediaObjectsCompatible

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 19 · prototype

```
bool FRivermaxMediaInitializerFeature::AreMediaObjectsCompatible(const UObject * MediaSource,const UObject * MediaOutput)
```

[Разбор связанной реализации](symbols-0901.md#sym-900809)

<a id="sym-900818"></a>

## FRivermaxMediaInitializerFeature::GetSupportedMediaPropagationTypes

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 20 · prototype

```
bool FRivermaxMediaInitializerFeature::GetSupportedMediaPropagationTypes(const UObject * MediaSource,const UObject * MediaOutput,EMediaStreamPropagationType & OutPropagationTypes)
```

[Разбор связанной реализации](symbols-0901.md#sym-900810)

<a id="sym-900819"></a>

## FRivermaxMediaInitializerFeature::InitializeMediaObjectForTile

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 21 · prototype

```
void FRivermaxMediaInitializerFeature::InitializeMediaObjectForTile(UObject * MediaObject,const FMediaObjectOwnerInfo & OnwerInfo,const FIntPoint & TilePos)
```

[Разбор связанной реализации](symbols-0901.md#sym-900811)

<a id="sym-900820"></a>

## FRivermaxMediaInitializerFeature::InitializeMediaObjectForFullFrame

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 22 · prototype

```
void FRivermaxMediaInitializerFeature::InitializeMediaObjectForFullFrame(UObject * MediaObject,const FMediaObjectOwnerInfo & OnwerInfo)
```

[Разбор связанной реализации](symbols-0901.md#sym-900812)

<a id="sym-900821"></a>

## FRivermaxMediaInitializerFeature::GetRivermaxInterfaceAddress

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 28 · prototype

```
FString FRivermaxMediaInitializerFeature::GetRivermaxInterfaceAddress() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900813)

Комментарий исходника

```
Returns first interface address if available
```

<a id="sym-900822"></a>

## FRivermaxMediaInitializerFeature::GenerateStreamAddress

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 31 · prototype

```
FString FRivermaxMediaInitializerFeature::GenerateStreamAddress(uint8 OwnerUniqueIdx,const FIntPoint & TilePos) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900814)

Комментарий исходника

```
Generates stream address based on the function parameters
```

<a id="sym-900823"></a>

## FRivermaxMediaInitializerFeature::GenerateStreamAddress

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/ModularFeatures/RivermaxMediaInitializerFeature.h, строка 34 · prototype

```
FString FRivermaxMediaInitializerFeature::GenerateStreamAddress(uint8 ClusterNodeUniqueIdx,uint8 OwnerUniqueIdx,const FMediaObjectOwnerInfo::EMediaObjectOwnerType OwnerType) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900815)

Комментарий исходника

```
Generates stream address based on the function parameters
```

<a id="sym-900824"></a>

## FRivermaxMediaEditorModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 18 · function

```
void FRivermaxMediaEditorModule::StartupModule()
```

AST · строки 18–22

```
20 Вызывает RegisterCustomizations()
21 Вызывает RegisterModularFeatures()
```

<a id="sym-900825"></a>

## FRivermaxMediaEditorModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 24 · function

```
void FRivermaxMediaEditorModule::ShutdownModule()
```

AST · строки 24–28

```
26 Вызывает UnregisterCustomizations()
27 Вызывает UnregisterModularFeatures()
```

<a id="sym-900826"></a>

## FRivermaxMediaEditorModule::RegisterCustomizations

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 33 · function

```
void FRivermaxMediaEditorModule::RegisterCustomizations()
```

AST · строки 33–49

```
35 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
37 Объявляет — const auto AddCustomization = [&PropertyModule, this](const FName ClassName, FOnGetDetailCustomizationInstance Customizor) { PropertyModule.RegisterCustomClassLayout(ClassName, Customizor); CustomizedClasses.Add(ClassName); };
43 Вызывает AddCustomization(URivermaxMediaSource::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FRivermaxMediaDetailsCustomization::MakeInstance))
45 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("RivermaxStream"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRivermaxStreamCustomization::MakeInstance))
46 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("RivermaxVideoStream"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRivermaxStreamCustomization::MakeInstance))
47 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("RivermaxAncStream"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRivermaxStreamCustomization::MakeInstance))
48 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-900827"></a>

## FRivermaxMediaEditorModule::RegisterCustomizations::__anon41f056070102

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 38 · function

```
FRivermaxMediaEditorModule::RegisterCustomizations::__anon41f056070102(const FName ClassName, FOnGetDetailCustomizationInstance Customizor)
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [&PropertyModule, this]
39 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, Customizor)
40 Вызывает CustomizedClasses.Add(ClassName)
```

<a id="sym-900828"></a>

## FRivermaxMediaEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 52 · function

```
void FRivermaxMediaEditorModule::UnregisterCustomizations()
```

AST · строки 52–67

```
54 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
55 Если (PropertyModule)
57   Перебор — for (FName ClassName : CustomizedClasses)
59     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
62   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(TEXT("RivermaxStream"))
63   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(TEXT("RivermaxVideoStream"))
64   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(TEXT("RivermaxAncStream"))
65   Вызывает PropertyModule->NotifyCustomizationModuleChanged()
```

<a id="sym-900829"></a>

## FRivermaxMediaEditorModule::RegisterModularFeatures

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 70 · function

```
void FRivermaxMediaEditorModule::RegisterModularFeatures()
```

AST · строки 70–78

```
73 Записывает в MediaInitializer значение MakeUnique<FRivermaxMediaInitializerFeature>()
76 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
77 Вызывает ModularFeatures.RegisterModularFeature(FRivermaxMediaInitializerFeature::ModularFeatureName, MediaInitializer.Get())
```

<a id="sym-900830"></a>

## FRivermaxMediaEditorModule::UnregisterModularFeatures

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 81 · function

```
void FRivermaxMediaEditorModule::UnregisterModularFeatures()
```

AST · строки 81–86

```
84 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
85 Вызывает ModularFeatures.UnregisterModularFeature(FRivermaxMediaInitializerFeature::ModularFeatureName, MediaInitializer.Get())
```

<a id="sym-900831"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaEditorModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FRivermaxMediaEditorModule,RivermaxMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900832"></a>

## URivermaxMediaOutputFactoryNew::URivermaxMediaOutputFactoryNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.cpp, строка 13 · function

```
URivermaxMediaOutputFactoryNew::URivermaxMediaOutputFactoryNew()
```

AST · строки 13–18

```
15 Записывает в SupportedClass значение URivermaxMediaOutput::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-900833"></a>

## URivermaxMediaOutputFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.cpp, строка 30 · function

```
UObject * URivermaxMediaOutputFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–38

```
32 Если (FEngineAnalytics::IsAvailable())
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.RivermaxMediaOutputCreated"))
37 Возвращает NewObject<URivermaxMediaOutput>(InParent, InClass, InName, Flags)
```

<a id="sym-900834"></a>

## URivermaxMediaOutputFactoryNew::GetMenuCategories

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.cpp, строка 41 · function

```
uint32 URivermaxMediaOutputFactoryNew::GetMenuCategories() const
```

AST · строки 41–44

```
43 Возвращает EAssetTypeCategories::Media
```

<a id="sym-900835"></a>

## URivermaxMediaOutputFactoryNew::ShouldShowInNewMenu

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.cpp, строка 47 · function

```
bool URivermaxMediaOutputFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-900836"></a>

## URivermaxMediaOutputFactoryNew::URivermaxMediaOutputFactoryNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.h, строка 21 · prototype

```
URivermaxMediaOutputFactoryNew::URivermaxMediaOutputFactoryNew()
```

[Разбор связанной реализации](symbols-0901.md#sym-900832)

<a id="sym-900837"></a>

## URivermaxMediaOutputFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.h, строка 24 · prototype

```
UObject * URivermaxMediaOutputFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0901.md#sym-900833)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-900838"></a>

## URivermaxMediaOutputFactoryNew::GetMenuCategories

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.h, строка 25 · prototype

```
uint32 URivermaxMediaOutputFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900834)

<a id="sym-900839"></a>

## URivermaxMediaOutputFactoryNew::ShouldShowInNewMenu

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaOutputFactoryNew.h, строка 26 · prototype

```
bool URivermaxMediaOutputFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900835)

<a id="sym-900840"></a>

## URivermaxMediaSourceFactoryNew::URivermaxMediaSourceFactoryNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.cpp, строка 13 · function

```
URivermaxMediaSourceFactoryNew::URivermaxMediaSourceFactoryNew()
```

AST · строки 13–18

```
15 Записывает в SupportedClass значение URivermaxMediaSource::StaticClass()
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
```

<a id="sym-900841"></a>

## URivermaxMediaSourceFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.cpp, строка 30 · function

```
UObject * URivermaxMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–38

```
32 Если (FEngineAnalytics::IsAvailable())
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.RivermaxMediaSourceCreated"))
37 Возвращает NewObject<URivermaxMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-900842"></a>

## URivermaxMediaSourceFactoryNew::GetMenuCategories

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.cpp, строка 41 · function

```
uint32 URivermaxMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 41–44

```
43 Возвращает EAssetTypeCategories::Media
```

<a id="sym-900843"></a>

## URivermaxMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.cpp, строка 47 · function

```
bool URivermaxMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-900844"></a>

## URivermaxMediaSourceFactoryNew::URivermaxMediaSourceFactoryNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.h, строка 20 · prototype

```
URivermaxMediaSourceFactoryNew::URivermaxMediaSourceFactoryNew()
```

[Разбор связанной реализации](symbols-0901.md#sym-900840)

<a id="sym-900845"></a>

## URivermaxMediaSourceFactoryNew::FactoryCreateNew

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.h, строка 24 · prototype

```
UObject * URivermaxMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0901.md#sym-900841)

<a id="sym-900846"></a>

## URivermaxMediaSourceFactoryNew::GetMenuCategories

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.h, строка 25 · prototype

```
uint32 URivermaxMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900842)

<a id="sym-900847"></a>

## URivermaxMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/Private/RivermaxMediaSourceFactoryNew.h, строка 26 · prototype

```
bool URivermaxMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900843)

<a id="sym-900848"></a>

## FRivermaxMediaFactoryModule::CanPlayUrl

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 32 · function

```
bool FRivermaxMediaFactoryModule::CanPlayUrl(const FString & Url,const IMediaOptions * Options,TArray<FText> * OutWarnings,TArray<FText> * OutErrors) const
```

AST · строки 32–35

```
34 Возвращает GetPlayabilityConfidenceScore(Url, Options, OutWarnings, OutErrors) > 0 ? true : false
```

<a id="sym-900849"></a>

## FRivermaxMediaFactoryModule::GetPlayabilityConfidenceScore

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 37 · function

```
int32 FRivermaxMediaFactoryModule::GetPlayabilityConfidenceScore(const FString & Url,const IMediaOptions *,TArray<FText> *,TArray<FText> * OutErrors) const
```

AST · строки 37–64

```
39 Объявляет — FString Scheme;
40 Объявляет — FString Location;
43 Если (!Url.Split(TEXT("://"), &Scheme, &Location, ESearchCase::CaseSensitive))
45   Если (OutErrors != nullptr)
47     Вызывает OutErrors->Add(LOCTEXT("NoSchemeFound", "No URI scheme found"))
50   Возвращает 0
53 Если (!SupportedUriSchemes.Contains(Scheme))
55   Если (OutErrors != nullptr)
57     Вызывает OutErrors->Add(FText::Format(LOCTEXT("SchemeNotSupported", "The URI scheme '{0}' is not supported"), FText::FromString(Scheme)))
60   Возвращает 0
63 Возвращает 100
```

<a id="sym-900850"></a>

## FRivermaxMediaFactoryModule::CreatePlayer

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 66 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FRivermaxMediaFactoryModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 66–70

```
68 Объявляет — IRivermaxMediaModule* RivermaxMediaModule = FModuleManager::LoadModulePtr<IRivermaxMediaModule>("RivermaxMedia");
69 Возвращает (RivermaxMediaModule != nullptr) ? RivermaxMediaModule->CreatePlayer(EventSink) : nullptr
```

<a id="sym-900851"></a>

## FRivermaxMediaFactoryModule::GetDisplayName

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 72 · function

```
FText FRivermaxMediaFactoryModule::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaPlayerDisplayName", "Rivermax Device Interface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("MediaPlayerDisplayName", "Rivermax Device Interface")
```

<a id="sym-900852"></a>

## FRivermaxMediaFactoryModule::GetPlayerName

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 77 · function

```
FName FRivermaxMediaFactoryModule::GetPlayerName() const
```

AST · строки 77–81

```
79 Объявляет — static FName PlayerName(TEXT("RivermaxMedia"));
80 Возвращает PlayerName
```

<a id="sym-900853"></a>

## FRivermaxMediaFactoryModule::GetPlayerPluginGUID

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 83 · function

```
FGuid FRivermaxMediaFactoryModule::GetPlayerPluginGUID() const
```

AST · строки 83–87

```
85 Объявляет — static FGuid PlayerPluginGUID(0xF537595A, 0x8E8D452B, 0xB8C05707, 0x6B334234);
86 Возвращает PlayerPluginGUID
```

<a id="sym-900854"></a>

## FRivermaxMediaFactoryModule::GetSupportedPlatforms

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 89 · function

```
const TArray<FString> & FRivermaxMediaFactoryModule::GetSupportedPlatforms() const
```

Границы Ctags · строки 89–92

```
91 Возвращает SupportedPlatforms
```

<a id="sym-900855"></a>

## FRivermaxMediaFactoryModule::SupportsFeature

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 94 · function

```
bool FRivermaxMediaFactoryModule::SupportsFeature(EMediaFeature Feature) const
```

AST · строки 94–100

```
96 Возвращает Feature == EMediaFeature::AudioSamples || Feature == EMediaFeature::MetadataTracks || Feature == EMediaFeature::VideoSamples
```

<a id="sym-900856"></a>

## FRivermaxMediaFactoryModule::StartupModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 106 · function

```
void FRivermaxMediaFactoryModule::StartupModule()
```

AST · строки 106–122

```
109 Вызывает SupportedPlatforms.Add(TEXT("Windows"))
110 Вызывает SupportedPlatforms.Add(TEXT("Linux"))
113 Вызывает SupportedUriSchemes.Add(TEXT("rmax"))
116 Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
118 Если (MediaModule != nullptr)
120   Вызывает MediaModule->RegisterPlayerFactory(*this)
```

<a id="sym-900857"></a>

## FRivermaxMediaFactoryModule::ShutdownModule

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 124 · function

```
void FRivermaxMediaFactoryModule::ShutdownModule()
```

AST · строки 124–133

```
127 Объявляет — IMediaModule* MediaModule = FModuleManager::GetModulePtr<IMediaModule>("Media");
129 Если (MediaModule != nullptr)
131   Вызывает MediaModule->UnregisterPlayerFactory(*this)
```

<a id="sym-900858"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/Private/RivermaxMediaFactoryModule.cpp, строка 146 · prototype

```
IMPLEMENT_MODULE(FRivermaxMediaFactoryModule,RivermaxMediaFactory)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900859"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaOutputSynchronizationPolicyRivermaxHandler

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 45 · function

```
FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaOutputSynchronizationPolicyRivermaxHandler(UMediaOutputSynchronizationPolicyRivermax * InPolicyObject)
```

AST · строки 45–51

```
46 Инициализирует — : Super(InPolicyObject) , MarginMs(InPolicyObject->MarginMs)
50 Вызывает BarrierData.SetNumZeroed(sizeof(FMediaSyncBarrierData))
```

<a id="sym-900860"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::GetPolicyClass

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 53 · function

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> FMediaOutputSynchronizationPolicyRivermaxHandler::GetPolicyClass() const
```

Возвращает результат UMediaOutputSynchronizationPolicyRivermax::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает UMediaOutputSynchronizationPolicyRivermax::StaticClass()
```

<a id="sym-900861"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::IsCaptureTypeSupported

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 58 · function

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::IsCaptureTypeSupported(UMediaCapture * MediaCapture) const
```

AST · строки 58–85

```
64 Если (URivermaxMediaCapture* RmaxCapture = Cast<URivermaxMediaCapture>(MediaCapture))
66   Объявляет — using namespace UE::RivermaxCore;
68   Если (TSharedPtr<IRivermaxManager> RivermaxMgr = IRivermaxCoreModule::Get().GetRivermaxManager())
70     Объявляет — const ERivermaxTimeSource TimeSource = RivermaxMgr->GetTimeSource();
72     Если (TimeSource == ERivermaxTimeSource::PTP || TimeSource == ERivermaxTimeSource::System)
74       Объявляет — const FRivermaxOutputOptions Options = RmaxCapture->GetOutputOptions();
76       Если (Options.AlignmentMode == ERivermaxAlignmentMode::AlignmentPoint)
78         Возвращает true
84 Возвращает false
```

<a id="sym-900862"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::Synchronize

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 87 · function

```
void FMediaOutputSynchronizationPolicyRivermaxHandler::Synchronize()
```

AST · строки 87–186

```
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxSync::Synchronize)
93 Если (!IsRunning())
95   Вызывает UE_LOGF(LogRivermaxSync, Warning, "'%ls': Synchronization is off", *GetMediaDeviceId())
96   Завершает вызов без значения
99 Объявляет — TSharedPtr<IDisplayClusterGenericBarriersClient> BarrierClient = GetBarrierClient();
100 Если (!BarrierClient)
102   Вызывает UE_LOGF(LogRivermaxSync, Warning, "'%ls': Barrier client is nullptr", *GetMediaDeviceId())
103   Завершает вызов без значения
106 Вызывает UE_LOGF(LogRivermaxSync, Verbose, "'%ls': Synchronizing caller '%ls' at the barrier '%ls'", *GetMediaDeviceId(), *GetThreadMarker(), *GetBarrierId())
108 Объявляет — URivermaxMediaCapture* RmaxCapture = Cast<URivermaxMediaCapture>(CapturingDevice);
109 Если (RmaxCapture == nullptr || RmaxCapture->GetState() != EMediaCaptureState::Capturing)
111   Вызывает UE_LOGF(LogRivermaxSync, Warning, "'%ls': Rivermax Capture isn't valid or not capturing", *GetMediaDeviceId())
112   Завершает вызов без значения
118 Объявляет — const double TimeLeftSeconds = GetTimeBeforeNextSyncPoint();
120 Объявляет — const double MarginSeconds = double(MarginMs) / 1000;
123 Если (TimeLeftSeconds < MarginSeconds)
125   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxSync::MarginProtection)
127   Объявляет — const float OffsetTimeSeconds = UE::RivermaxSync::CVarRivermaxSyncWakeupOffset.GetValueOnAnyThread() * 1E-3;
129   Объявляет — const float SleepTime = TimeLeftSeconds + OffsetTimeSeconds;
131   Вызывает UE_LOGF(LogRivermaxSync, VeryVerbose, "'%ls': TimeLeft(%lf) < Margin(%lf) --> Sleeping for %lf...", *GetMediaDeviceId(), TimeLeftSeconds, MarginSeconds, SleepTime)
134   Вызывает FPlatformProcess::SleepNoStats(SleepTime)
140 Объявляет — UE::RivermaxCore::FPresentedFrameInfo FrameInfo;
141 Вызывает RmaxCapture->GetLastPresentedFrameInformation(FrameInfo)
144 Вызывает BarrierDataStruct.InsertFrameInfo(FrameInfo)
145 Вызывает UE_LOGF(LogRivermaxSync, VeryVerbose, "'%ls' Entering with %u", *GetMediaDeviceId(), BarrierDataStruct.LastRenderedFrameNumber[0])
146 Вызывает FMemory::Memcpy(BarrierData.GetData(), &BarrierDataStruct, sizeof(FMediaSyncBarrierData))
149 Объявляет — TArray<uint8> ResponseData;
152 Вызывает BarrierClient->Synchronize(GetBarrierId(), GetThreadMarker(), BarrierData, ResponseData)
156 Если (UE::RivermaxSync::GbTriggerRandomDesync)
158   Объявляет — using namespace UE::RivermaxCore;
160   Объявляет — FRandomStream RandomStream(FPlatformTime::Cycles64());
161   Объявляет — const bool bTriggerDesync = (RandomStream.FRandRange(0.0, 1.0) > 0.7) ? true : false;
163   Объявляет — URivermaxMediaCapture* RmaxCapture = Cast<URivermaxMediaCapture>(CapturingDevice);
164   Объявляет — FRivermaxOutputOptions OutputOptions = RmaxCapture->GetOutputOptions();
167   Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = OutputOptions.GetStreamOptions<FRivermaxVideoOutputOptions>(ERivermaxStreamType::ST2110_20);
169   Если (!ensure(VideoOptions.IsValid()))
171     Завершает вызов без значения
174   Если (bTriggerDesync)
176     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxSync::ForceBadSync)
177     Объявляет — double TimeLeftSeconds = GetTimeBeforeNextSyncPoint();
178     Обновляет TimeLeftSeconds операцией += с VideoOptions->FrameRate.AsInterval()
179     Объявляет — const float OffsetTimeSeconds = UE::RivermaxSync::CVarRivermaxSyncWakeupOffset.GetValueOnAnyThread() * 1E-3;
180     Объявляет — const float SleepTime = TimeLeftSeconds + OffsetTimeSeconds;
181     Вызывает FPlatformProcess::SleepNoStats(SleepTime)
184   Записывает в UE::RivermaxSync::GbTriggerRandomDesync значение false
```

<a id="sym-900863"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::GetTimeBeforeNextSyncPoint

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 188 · function

```
double FMediaOutputSynchronizationPolicyRivermaxHandler::GetTimeBeforeNextSyncPoint() const
```

AST · строки 188–226

```
190 Если (URivermaxMediaCapture* RmaxCapture = Cast<URivermaxMediaCapture>(CapturingDevice))
192   Если (RmaxCapture->GetState() == EMediaCaptureState::Capturing)
194     Объявляет — using namespace UE::RivermaxCore;
196     Если (TSharedPtr<IRivermaxManager> RivermaxMgr = IRivermaxCoreModule::Get().GetRivermaxManager())
199       Объявляет — const uint64 CurrentTimeNanosec = RivermaxMgr->GetTime();
202       Объявляет — FRivermaxOutputOptions Options = RmaxCapture->GetOutputOptions();
204       Объявляет — TSharedPtr<FRivermaxVideoOutputOptions> VideoOptions = Options.GetStreamOptions<FRivermaxVideoOutputOptions>(ERivermaxStreamType::ST2110_20);
206       Если (!ensure(VideoOptions.IsValid()))
208         Возвращает 1.f
211       Объявляет — const uint64 NextAlignmentTimeNanosec = GetNextAlignmentPoint(CurrentTimeNanosec, VideoOptions->FrameRate);
214       Вызывает checkSlow(NextAlignmentTimeNanosec > CurrentTimeNanosec)
215       Объявляет — const uint64 TimeLeftNanosec = NextAlignmentTimeNanosec - CurrentTimeNanosec;
218       Возвращает double(TimeLeftNanosec * 1E-9)
225 Возвращает 1.f
```

<a id="sym-900864"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::InitializeBarrier

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 228 · function

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::InitializeBarrier(const FString & SyncInstanceId)
```

AST · строки 228–257

```
231 Если (!Super::InitializeBarrier(SyncInstanceId))
233   Вызывает UE_LOGF(LogRivermaxSync, Warning, "Couldn't initialize barrier for '%ls'", *GetMediaDeviceId())
234   Возвращает false
238 Объявляет — TSharedPtr<IDisplayClusterGenericBarriersClient> BarrierClient = GetBarrierClient();
239 Если (!BarrierClient)
241   Вызывает UE_LOGF(LogRivermaxSync, Warning, "Couldn't access a barrier client for '%ls'", *GetMediaDeviceId())
242   Возвращает false
246 Объявляет — IDisplayClusterGenericBarriersClient::FOnGenericBarrierSynchronizationDelegate* Delegate = BarrierClient->GetBarrierSyncDelegate(GetBarrierId());
247 Если (!Delegate)
249   Вызывает UE_LOGF(LogRivermaxSync, Warning, "'%ls': Couldn't access a barrier delegate for barrier '%ls'", *GetMediaDeviceId(), *GetBarrierId())
250   Возвращает false
254 Вызывает Delegate->BindRaw(this, &FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync)
256 Возвращает true
```

<a id="sym-900865"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::HasConfirmedDesync

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 260 · function

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::HasConfirmedDesync(const FMediaSyncBarrierData & OtherBarrierData,int64 & OutVsyncDelta) const
```

Границы Ctags · строки 260–305

```
262 Записывает в OutVsyncDelta значение 0
264 Цикл — for (int32 FirstNodeIdx = 0; FirstNodeIdx < FMediaSyncBarrierData::FRAMEHISTORYLEN; ++FirstNodeIdx)
266   Объявляет — const uint32 FirstNodeFrameNumber = LastRenderedFrameNumber[FirstNodeIdx];
267   Объявляет — const uint64 FirstNodeVsyncBoundary = PresentedFrameBoundaryNumber[FirstNodeIdx];
269   Цикл — for (int32 OtherNodeIdx = 0; OtherNodeIdx < FMediaSyncBarrierData::FRAMEHISTORYLEN; ++OtherNodeIdx)
271     Объявляет — const uint32 OtherNodeFrameNumber = OtherBarrierData.LastRenderedFrameNumber[OtherNodeIdx];
272     Объявляет — const uint64 OtherNodeVsyncBoundary = OtherBarrierData.PresentedFrameBoundaryNumber[OtherNodeIdx];
274     Объявляет — const bool bSameFrame = (FirstNodeFrameNumber == OtherNodeFrameNumber);
275     Объявляет — const bool bSameVsync = (FirstNodeVsyncBoundary == OtherNodeVsyncBoundary);
278     Если (bSameFrame && !bSameVsync)
281       Объявляет — const int64 VsyncDelta = static_cast<int64>(OtherNodeVsyncBoundary) - static_cast<int64>(FirstNodeVsyncBoundary);
283       Если (FMath::Abs(VsyncDelta) > FMath::Abs(OutVsyncDelta))
285         Записывает в OutVsyncDelta значение VsyncDelta
290     Если (bSameFrame && bSameVsync)
292       Возвращает false
296     Если (bSameVsync && !bSameFrame)
298       Возвращает true
304 Возвращает false
```

<a id="sym-900866"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::LastRenderedFrameNumbersAsString

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 308 · function

```
FString FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::LastRenderedFrameNumbersAsString() const
```

Границы Ctags · строки 308–323

```
310 Объявляет — FString FrameNumbers;
312 Цикл — for (int32 Idx = 0; Idx < FRAMEHISTORYLEN; ++Idx)
314   Обновляет FrameNumbers операцией += с FString::Printf(TEXT("%u"), LastRenderedFrameNumber[Idx])
316   Если (Idx < FRAMEHISTORYLEN - 1)
318     Обновляет FrameNumbers операцией += с TEXT(", ")
322 Возвращает FrameNumbers
```

<a id="sym-900867"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::PresentedFrameBoundaryNumbersAsString

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 325 · function

```
FString FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::PresentedFrameBoundaryNumbersAsString() const
```

Границы Ctags · строки 325–340

```
327 Объявляет — FString BoundaryNumbers;
329 Цикл — for (int32 Idx = 0; Idx < FRAMEHISTORYLEN; ++Idx)
331   Обновляет BoundaryNumbers операцией += с FString::Printf(TEXT("%llu"), PresentedFrameBoundaryNumber[Idx])
333   Если (Idx < FRAMEHISTORYLEN - 1)
335     Обновляет BoundaryNumbers операцией += с TEXT(", ")
339 Возвращает BoundaryNumbers
```

<a id="sym-900868"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::PickPtpBaseNodeAndData

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 342 · function

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::PickPtpBaseNodeAndData(const FGenericBarrierSynchronizationDelegateData & BarrierSyncData,const FMediaSyncBarrierData * & OutPtpBaseNodeData,FString & OutBaseNodeId) const
```

AST · строки 342–402

```
350 Записывает в OutPtpBaseNodeData значение nullptr
353 Если (BarrierSyncData.RequestData.Num() <= 0)
355   Возвращает false
358 Объявляет — IDisplayClusterConfigManager* ConfigMgr = IDisplayCluster::Get().GetConfigMgr();
360 Если (!ConfigMgr)
362   Возвращает false
365 Записывает в OutBaseNodeId значение ConfigMgr->GetPrimaryNodeId()
366 Объявляет — const TArray<uint8>* PrimaryDataRaw = BarrierSyncData.RequestData.Find(OutBaseNodeId);
368 Если (PrimaryDataRaw)
370   Вызывает check(PrimaryDataRaw->Num() == sizeof(FMediaSyncBarrierData))
371   Записывает в OutPtpBaseNodeData значение reinterpret_cast<const FMediaSyncBarrierData*>(PrimaryDataRaw->GetData())
373   Возвращает true
379 Объявляет — const FString* FirstKeyIfSorted = nullptr;
380 Объявляет — const TArray<uint8>* FirstValueIfSorted = nullptr;
382 Перебор — for (const auto& Elem : BarrierSyncData.RequestData)
384   Объявляет — const FString& Key = Elem.Key;
385   Объявляет — const TArray<uint8>& Value = Elem.Value;
387   Если (!FirstKeyIfSorted || Key < *FirstKeyIfSorted)
389     Записывает в FirstKeyIfSorted значение &Key
390     Записывает в FirstValueIfSorted значение &Value
394 Вызывает check(FirstKeyIfSorted && FirstValueIfSorted)
396 Записывает в OutBaseNodeId значение *FirstKeyIfSorted
398 Вызывает check(FirstValueIfSorted->Num() == sizeof(FMediaSyncBarrierData))
399 Записывает в OutPtpBaseNodeData значение reinterpret_cast<const FMediaSyncBarrierData*>(FirstValueIfSorted->GetData())
401 Возвращает true
```

<a id="sym-900869"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 404 · function

```
void FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync(FGenericBarrierSynchronizationDelegateData & BarrierSyncData)
```

AST с фрагментами · строки 404–544

```
406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxSync::BarrierSync)
409 Если (BarrierSyncData.RequestData.Num() <= 0)
411   Вызывает UE_LOGF(LogRivermaxSync, Verbose, "'%ls': No data was provided by nodes for sync barrier.", *GetMediaDeviceId())
417 Объявляет — const FMediaSyncBarrierData* PtpBaseNodeData = nullptr;
418 Объявляет — FString PtpBaseNodeId;
420 Если (!PickPtpBaseNodeAndData(BarrierSyncData, PtpBaseNodeData, PtpBaseNodeId))
422   Вызывает UE_LOGF(LogRivermaxSync, Warning, "Could not find a base node for ptp mismatch comparisons")
423   Завершает вызов без значения
426 Вызывает check(PtpBaseNodeData)
428 Объявляет — bool bSelfRepairRequired = false;
430 Объявляет — TMap<FString, int64> PtpMismatchedNodes;
433 Объявляет — const int32 PtpUnsyncFramesPerReport = UE::RivermaxSync::CVarRivermaxPtpUnsyncFramesPerReport.GetValueOnAnyThread();
434 Объявляет — const bool bShouldReportPtpMismatches = (PtpUnsyncFramesPerReport > 0) && !(PtpBaseNodeData->LastRenderedFrameNumber[0] % PtpUnsyncFramesPerReport);
437 Перебор — for (const TPair<FString, TArray<uint8>>& FramePresentedInfo : BarrierSyncData.RequestData)
439   Объявляет — const FString& ThreadPresentedFrame = FramePresentedInfo.Key;
442   Объявляет — const FString* NodePresentedFrame = BarrierSyncData.ThreadToNodeMap.Find(ThreadPresentedFrame);
443   Вызывает check(NodePresentedFrame)
446   Если (!NodePresentedFrame)
448     Записывает в NodePresentedFrame значение &ThreadPresentedFrame
452   Вызывает check(FramePresentedInfo.Value.Num() == sizeof(FMediaSyncBarrierData))
455   Объявляет — const FMediaSyncBarrierData* const NodeData = reinterpret_cast<const FMediaSyncBarrierData* const>(FramePresentedInfo.Value.GetData());
458   Если (NodeData == PtpBaseNodeData)
460     Переходит к следующей итерации — continue;
467   Объявляет — int64 VsyncDelta = 0;
469   Если (PtpBaseNodeData->HasConfirmedDesync(*NodeData, VsyncDelta))
471     Записывает в bSelfRepairRequired значение true
473     Вызывает UE_LOGF(LogRivermaxSync, Warning, "Desync detected: Node '%ls' presented frames (%ls) at boundaries (%ls), but node '%ls' presented frames (%ls) at boundaries (%ls)", *PtpBaseNodeId, *PtpBaseNodeData->LastRenderedFrameNumbersAsString(), *PtpBaseNodeData->PresentedFrameBoundaryNumbersAsString(), **NodePresentedFrame, *NodeData->LastRenderedFrameNumbersAsString(), *NodeData->PresentedFrameBoundaryNumbersAsString())
484   Иначе
484     Если (VsyncDelta != 0)
486       Вызывает UE_LOGF(LogRivermaxSync, Warning, "Frames not presented at the same PTP frame boundary: Node '%ls' presented frames (%ls) at boundaries (%ls), but node '%ls' presented frames (%ls) at boundaries (%ls)", *PtpBaseNodeId, *PtpBaseNodeData->LastRenderedFrameNumbersAsString(), *PtpBaseNodeData->PresentedFrameBoundaryNumbersAsString(), **NodePresentedFrame, *NodeData->LastRenderedFrameNumbersAsString(), *NodeData->PresentedFrameBoundaryNumbersAsString())
497   Если (bShouldReportPtpMismatches && VsyncDelta)
499     Вызывает PtpMismatchedNodes.Add(*NodePresentedFrame, VsyncDelta)
504 Если (bShouldReportPtpMismatches)
506   Вызывает AsyncTask(ENamedThreads::GameThread, [PtpMismatchedNodes, PtpBaseNodeId]() { IStageDataProvider::SendMessage<FRivermaxClusterPtpUnsyncEvent>( EStageMessageFlags::None, // Doesn't need to be reliable. PtpMismatchedNodes, PtpBaseNodeId ); })
517 Объявляет — const bool bCanUseSelfRepair = UE::RivermaxSync::CVarRivermaxSyncEnableSelfRepair.GetValueOnAnyThread();
520 Если (bSelfRepairRequired)
523   Если (bCanUseSelfRepair)
525     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RmaxSync::SelfRepair)
527     Объявляет — const double TimeLeftSeconds = GetTimeBeforeNextSyncPoint();
528     Объявляет — const float OffsetTimeSeconds = UE::RivermaxSync::CVarRivermaxSyncWakeupOffset.GetValueOnAnyThread() * 1E-3;
529     Объявляет — const float SleepTime = TimeLeftSeconds + OffsetTimeSeconds;
530     Вызывает FPlatformProcess::SleepNoStats(SleepTime)
533 Иначе
537   Вызывает UE_LOGF(LogRivermaxSync, VeryVerbose, "'%ls': Cluster likely synchronized (no confirmed desync). ptp base node '%ls' presented frame %u at frame boundary %llu", *GetMediaDeviceId(), *PtpBaseNodeId, PtpBaseNodeData->LastRenderedFrameNumber[0], PtpBaseNodeData->PresentedFrameBoundaryNumber[0] )
```

<a id="sym-900870"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync::__anon995e65400102

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 507 · function

```
FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync::__anon995e65400102()
```

Лямбда AST · строки 507–513

```
506 Захват лямбды — [PtpMismatchedNodes, PtpBaseNodeId]
508 Вызывает IStageDataProvider::SendMessage<FRivermaxClusterPtpUnsyncEvent>( EStageMessageFlags::None, // Doesn't need to be reliable. PtpMismatchedNodes, PtpBaseNodeId )
```

<a id="sym-900871"></a>

## UMediaOutputSynchronizationPolicyRivermax::GetHandler

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 546 · function

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UMediaOutputSynchronizationPolicyRivermax::GetHandler()
```

AST · строки 546–554

```
548 Если (!Handler)
550   Записывает в Handler значение MakeShared<FMediaOutputSynchronizationPolicyRivermaxHandler>(this)
553 Возвращает Handler
```

<a id="sym-900872"></a>

## FRivermaxClusterPtpUnsyncEvent::ToString

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/MediaOutputSynchronizationPolicyRivermax.cpp, строка 557 · function

```
FString FRivermaxClusterPtpUnsyncEvent::ToString() const
```

AST · строки 557–587

```
559 Если (NodePtpFrameDeltas.Num() > 0)
561   Объявляет — FString Result = FString::Printf(TEXT("PTP video frame mismatches compared to PTP base node '%s' on nodes: "), *PtpBaseNodeId);
565   Объявляет — TArray<FString> SortedKeys;
566   Вызывает NodePtpFrameDeltas.GetKeys(SortedKeys)
567   Вызывает SortedKeys.Sort()
570   Цикл — for (int32 NodeIdx = 0; NodeIdx < SortedKeys.Num(); ++NodeIdx)
572     Объявляет — const FString& Key = SortedKeys[NodeIdx];
573     Объявляет — int64 PtpFrameDelta = NodePtpFrameDeltas[Key];
575     Обновляет Result операцией += с FString::Printf(TEXT("%s(%lld)"), *Key, PtpFrameDelta)
577     Если (NodeIdx < SortedKeys.Num() - 1)
579       Обновляет Result операцией += с TEXT(", ")
583   Возвращает Result
586 Возвращает FString(TEXT("All nodes are in PTP sync."))
```

<a id="sym-900873"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/RivermaxSyncLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRivermaxSync)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-900874"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/RivermaxSyncLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRivermaxSync,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-900875"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Private/RivermaxSyncModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RivermaxSync)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900876"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaOutputSynchronizationPolicyRivermaxHandler

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 24 · prototype

```
FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaOutputSynchronizationPolicyRivermaxHandler(UMediaOutputSynchronizationPolicyRivermax * InPolicyObject)
```

[Разбор связанной реализации](symbols-0901.md#sym-900859)

<a id="sym-900877"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::GetPolicyClass

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 27 · prototype

```
TSubclassOf<UDisplayClusterMediaOutputSynchronizationPolicy> FMediaOutputSynchronizationPolicyRivermaxHandler::GetPolicyClass() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900860)

Комментарий исходника

```
~ Begin IDisplayClusterMediaOutputSynchronizationPolicyHandler interface
```

<a id="sym-900878"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::Synchronize

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 32 · prototype

```
void FMediaOutputSynchronizationPolicyRivermaxHandler::Synchronize()
```

[Разбор связанной реализации](symbols-0901.md#sym-900862)

Комментарий исходника

```
We do our own synchronization by looking at distance to alignment point.
```

<a id="sym-900879"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::IsCaptureTypeSupported

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 35 · prototype

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::IsCaptureTypeSupported(UMediaCapture * MediaCapture) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900861)

Комментарий исходника

```
Returns true if specified media capture type can be synchonized by the policy implementation
```

<a id="sym-900880"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::FMediaSyncBarrierData

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 42 · function

```
FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::FMediaSyncBarrierData()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Reset()
```

<a id="sym-900881"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::Reset

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 48 · function

```
void FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::Reset()
```

AST · строки 48–55

```
50 Цикл — for (int32 Idx = 0; Idx < FRAMEHISTORYLEN; ++Idx)
52   Записывает в PresentedFrameBoundaryNumber[Idx] значение 0
53   Записывает в LastRenderedFrameNumber[Idx] значение 0
```

<a id="sym-900882"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::InsertFrameInfo

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 58 · function

```
void FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::InsertFrameInfo(const UE::RivermaxCore::FPresentedFrameInfo & FrameInfo)
```

AST · строки 58–70

```
61 Цикл — for (int32 Idx = FRAMEHISTORYLEN - 1; Idx > 0; --Idx)
63   Записывает в PresentedFrameBoundaryNumber[Idx] значение PresentedFrameBoundaryNumber[Idx - 1]
64   Записывает в LastRenderedFrameNumber[Idx] значение LastRenderedFrameNumber[Idx - 1]
68 Записывает в PresentedFrameBoundaryNumber[0] значение FrameInfo.PresentedFrameBoundaryNumber
69 Записывает в LastRenderedFrameNumber[0] значение FrameInfo.RenderedFrameNumber
```

<a id="sym-900883"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::LastRenderedFrameNumbersAsString

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 73 · prototype

```
FString FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::LastRenderedFrameNumbersAsString() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900866)

Комментарий исходника

```
Rendered frames as comma separated string
```

<a id="sym-900884"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::PresentedFrameBoundaryNumbersAsString

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 76 · prototype

```
FString FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::PresentedFrameBoundaryNumbersAsString() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900867)

Комментарий исходника

```
Presented frame boundaries as comma separated string
```

<a id="sym-900885"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::HasConfirmedDesync

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 91 · prototype

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::FMediaSyncBarrierData::HasConfirmedDesync(const FMediaSyncBarrierData & OtherBarrierData,int64 & OutVsyncDelta) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900865)

Комментарий исходника

```
Returns true if the frame presentation history indicates a desynced state.

@param OtherBarrierData
    Barrier data of the node we're comparing with.

@param OutVsyncDelta
    When the same frame is presented at different Vsync frame boundaries, this parameter
    contains the delta between them. Useful in detecting large PTP differences between nodes.

@return
    True if different frames were presented at the same Vsync frame boundaries.
```

<a id="sym-900886"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::InitializeBarrier

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 106 · prototype

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::InitializeBarrier(const FString & SyncInstanceId)
```

[Разбор связанной реализации](symbols-0901.md#sym-900864)

Комментарий исходника

```
Initializes dynamic barrier on the primary node.
```

<a id="sym-900887"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 109 · prototype

```
void FMediaOutputSynchronizationPolicyRivermaxHandler::HandleBarrierSync(FGenericBarrierSynchronizationDelegateData & BarrierSyncData)
```

[Разбор связанной реализации](symbols-0901.md#sym-900869)

Комментарий исходника

```
Barrier callback containing data from each node to detect if cluster is out of sync.
```

<a id="sym-900888"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::GetTimeBeforeNextSyncPoint

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 112 · prototype

```
double FMediaOutputSynchronizationPolicyRivermaxHandler::GetTimeBeforeNextSyncPoint() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900863)

Комментарий исходника

```
Returns amount of time before next synchronization point.
```

<a id="sym-900889"></a>

## FMediaOutputSynchronizationPolicyRivermaxHandler::PickPtpBaseNodeAndData

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 121 · prototype

```
bool FMediaOutputSynchronizationPolicyRivermaxHandler::PickPtpBaseNodeAndData(const FGenericBarrierSynchronizationDelegateData & BarrierSyncData,const FMediaSyncBarrierData * & OutPtpBaseNodeData,FString & OutPtpBaseNodeId) const
```

[Разбор связанной реализации](symbols-0901.md#sym-900868)

Комментарий исходника

```
Deterministically picks a node to base ptp offsets on other nodes from.

@param BarrierSyncData the barrier data from all the clients.
@param OutPtpBaseNodeData Will be populated with a pointer to the barrier sync data of the selected ptp base node.
@param OutPtpBaseNodeId For convenience, this returns the name of the ptp base node.
```

<a id="sym-900890"></a>

## UMediaOutputSynchronizationPolicyRivermax::GetHandler

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 151 · prototype

```
TSharedPtr<IDisplayClusterMediaOutputSynchronizationPolicyHandler> UMediaOutputSynchronizationPolicyRivermax::GetHandler()
```

[Разбор связанной реализации](symbols-0901.md#sym-900871)

<a id="sym-900891"></a>

## FRivermaxClusterPtpUnsyncEvent::FRivermaxClusterPtpUnsyncEvent

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 171 · prototype

```
FRivermaxClusterPtpUnsyncEvent::FRivermaxClusterPtpUnsyncEvent()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-900892"></a>

## FRivermaxClusterPtpUnsyncEvent::FRivermaxClusterPtpUnsyncEvent

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 173 · function

```
FRivermaxClusterPtpUnsyncEvent::FRivermaxClusterPtpUnsyncEvent(const TMap<FString,int64> & InNodePtpFrameDeltas,const FString & InPtpBaseNodeId)
```

AST · строки 173–176

```
174 Инициализирует — : NodePtpFrameDeltas(InNodePtpFrameDeltas) , PtpBaseNodeId(InPtpBaseNodeId)
176 Пустое тело функции.
```

<a id="sym-900893"></a>

## FRivermaxClusterPtpUnsyncEvent::ToString

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/Public/MediaOutputSynchronizationPolicyRivermax.h, строка 191 · prototype

```
FString FRivermaxClusterPtpUnsyncEvent::ToString() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900872)

Комментарий исходника

```
~ Begin FStageDataBaseMessage
```

<a id="sym-900894"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::UMediaOutputSynchronizationPolicyRivermaxFactory

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.cpp, строка 13 · function

```
UMediaOutputSynchronizationPolicyRivermaxFactory::UMediaOutputSynchronizationPolicyRivermaxFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в SupportedClass значение UMediaOutputSynchronizationPolicyRivermax::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditAfterNew значение true
```

<a id="sym-900895"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::FactoryCreateNew

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.cpp, строка 21 · function

```
UObject * UMediaOutputSynchronizationPolicyRivermaxFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–24

```
23 Возвращает NewObject<UMediaOutputSynchronizationPolicyRivermax>(InParent, InClass, InName, Flags)
```

<a id="sym-900896"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::GetMenuCategories

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.cpp, строка 26 · function

```
uint32 UMediaOutputSynchronizationPolicyRivermaxFactory::GetMenuCategories() const
```

AST · строки 26–29

```
28 Возвращает EAssetTypeCategories::None
```

<a id="sym-900897"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.cpp, строка 31 · function

```
bool UMediaOutputSynchronizationPolicyRivermaxFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-900898"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::FactoryCreateNew

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.h, строка 23 · prototype

```
UObject * UMediaOutputSynchronizationPolicyRivermaxFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0901.md#sym-900895)

Комментарий исходника

```
~ UFactory Interface
```

<a id="sym-900899"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::GetMenuCategories

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.h, строка 24 · prototype

```
uint32 UMediaOutputSynchronizationPolicyRivermaxFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900896)

<a id="sym-900900"></a>

## UMediaOutputSynchronizationPolicyRivermaxFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/MediaOutputSynchronizationPolicyRivermaxFactory.h, строка 25 · prototype

```
bool UMediaOutputSynchronizationPolicyRivermaxFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0901.md#sym-900897)

<a id="sym-900901"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/Private/RivermaxSyncEditorModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RivermaxSyncEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-900902"></a>

## UJoinedSVGDynamicMeshComponent::UJoinedSVGDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 15 · function

```
UJoinedSVGDynamicMeshComponent::UJoinedSVGDynamicMeshComponent()
```

AST · строки 15–23

```
17 Записывает в bSVGIsUnlit значение true
18 Записывает в Coloring значение EJoinedSVGMeshColoring::SeparateColors
20 Записывает в SVGStoredMesh значение CreateDefaultSubobject<UDynamicMesh>("SVGStoredMesh")
22 Вызывает LoadResources()
```

<a id="sym-900903"></a>

## UJoinedSVGDynamicMeshComponent::Initialize

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 25 · function

```
void UJoinedSVGDynamicMeshComponent::Initialize(const FJoinedSVGMeshParameters & InJoinedMeshParameters)
```

AST · строки 25–38

```
27 Объявляет — TArray<FLinearColor> Colors;
29 Записывает в ShapeParametersList значение InJoinedMeshParameters.ShapesParameters
30 Перебор — for (const FSVGShapeParameters& ShapeParameters : ShapeParametersList)
32   Вызывает Colors.Add(ShapeParameters.Color)
35 Записывает в MainColor значение FSVGImporterUtils::GetAverageColor(Colors)
37 Вызывает SetSVGIsUnlit(InJoinedMeshParameters.bIsUnlit)
```

<a id="sym-900904"></a>

## UJoinedSVGDynamicMeshComponent::LoadResources

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 40 · function

```
void UJoinedSVGDynamicMeshComponent::LoadResources()
```

AST · строки 40–65

```
42 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("SVGImporter"));
43 Если (ensure(Plugin.IsValid()))
45   Объявляет — const FString ContentRoot = Plugin->GetMountedAssetPath();
46   Объявляет — const FString SVGMaterialsPath = FPaths::Combine(TEXT("Material'"), ContentRoot, TEXT("Materials"));
48   Объявляет — const FString SVGMainMaterialPath = FPaths::Combine(SVGMaterialsPath, TEXT("SVGMainMaterial.SVGMainMaterial'"));
49   Объявляет — const FString SVGMainMaterialPath_Unlit = FPaths::Combine(SVGMaterialsPath, TEXT("SVGMainMaterial_Unlit.SVGMainMaterial_Unlit'"));
51   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> BasicTextMaterialFinder(*SVGMainMaterialPath);
53   Если (BasicTextMaterialFinder.Succeeded())
55     Записывает в MeshMaterial_Lit значение BasicTextMaterialFinder.Object
58   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> BasicTextMaterialUnlitFinder(*SVGMainMaterialPath_Unlit);
60   Если (BasicTextMaterialUnlitFinder.Succeeded())
62     Записывает в MeshMaterial_Unlit значение BasicTextMaterialUnlitFinder.Object
```

<a id="sym-900905"></a>

## UJoinedSVGDynamicMeshComponent::StoreMaterialSetParameters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 67 · function

```
void UJoinedSVGDynamicMeshComponent::StoreMaterialSetParameters()
```

AST · строки 67–90

```
69 Если (ShapesMaterials.IsEmpty())
71   Завершает вызов без значения
74 Перебор — for (FSVGShapeParameters& ShapeParameters : ShapeParametersList)
76   Объявляет — const int32 MaterialID = ShapeParameters.MaterialID;
78   Если (!ShapesMaterials.IsValidIndex(MaterialID))
80     Переходит к следующей итерации — continue;
83   Если (const TObjectPtr<UMaterialInstanceDynamic>& Material = ShapesMaterials[MaterialID])
85     Объявляет — FLinearColor Color;
86     Вызывает Material->GetVectorParameterValue(FMaterialParameterInfo(TEXT("Color")), Color)
87     Записывает в ShapeParameters.Color значение Color
```

<a id="sym-900906"></a>

## UJoinedSVGDynamicMeshComponent::StoreCurrentMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 92 · function

```
void UJoinedSVGDynamicMeshComponent::StoreCurrentMesh()
```

AST · строки 92–103

```
94 Вызывает ProcessMesh([this](const FDynamicMesh3& SourceMesh) { SVGStoredMesh->EditMesh([&SourceMesh](FDynamicMesh3& EditMesh) { EditMesh = SourceMesh; }); })
102 Вызывает StoreMaterialSetParameters()
```

<a id="sym-900907"></a>

## UJoinedSVGDynamicMeshComponent::StoreCurrentMesh::__anon1c879b830102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 95 · function

```
UJoinedSVGDynamicMeshComponent::StoreCurrentMesh::__anon1c879b830102(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 95–100

```
94 Захват лямбды — [this]
96 Вызывает SVGStoredMesh->EditMesh([&SourceMesh](FDynamicMesh3& EditMesh) { EditMesh = SourceMesh; })
```

<a id="sym-900908"></a>

## UJoinedSVGDynamicMeshComponent::StoreCurrentMesh::__anon1c879b830102::__anon1c879b830202

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 97 · function

```
UJoinedSVGDynamicMeshComponent::StoreCurrentMesh::__anon1c879b830102::__anon1c879b830202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&SourceMesh]
98 Записывает в EditMesh значение SourceMesh
```

<a id="sym-900909"></a>

## UJoinedSVGDynamicMeshComponent::LoadStoredMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 105 · function

```
void UJoinedSVGDynamicMeshComponent::LoadStoredMesh()
```

AST · строки 105–125

```
107 Если (!SVGStoredMesh->IsEmpty())
109   Вызывает EditMesh([this](FDynamicMesh3& EditMesh) { SVGStoredMesh->ProcessMesh([&EditMesh](const FDynamicMesh3& SourceMesh) { EditMesh = SourceMesh; }); })
117   Вызывает UpdateMaterials()
119 Иначе
121   Вызывает StoreCurrentMesh()
124 Вызывает MarkSVGMeshUpdated()
```

<a id="sym-900910"></a>

## UJoinedSVGDynamicMeshComponent::LoadStoredMesh::__anon1c879b830302

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 110 · function

```
UJoinedSVGDynamicMeshComponent::LoadStoredMesh::__anon1c879b830302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [this]
111 Вызывает SVGStoredMesh->ProcessMesh([&EditMesh](const FDynamicMesh3& SourceMesh) { EditMesh = SourceMesh; })
```

<a id="sym-900911"></a>

## UJoinedSVGDynamicMeshComponent::LoadStoredMesh::__anon1c879b830302::__anon1c879b830402

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 112 · function

```
UJoinedSVGDynamicMeshComponent::LoadStoredMesh::__anon1c879b830302::__anon1c879b830402(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&EditMesh]
113 Записывает в EditMesh значение SourceMesh
```

<a id="sym-900912"></a>

## UJoinedSVGDynamicMeshComponent::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 127 · function

```
void UJoinedSVGDynamicMeshComponent::PostLoad()
```

AST · строки 127–131

```
129 Вызывает Super::PostLoad()
130 Вызывает LoadStoredMesh()
```

<a id="sym-900913"></a>

## UJoinedSVGDynamicMeshComponent::PostEditImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 134 · function

```
void UJoinedSVGDynamicMeshComponent::PostEditImport()
```

AST · строки 134–138

```
136 Вызывает Super::PostEditImport()
137 Вызывает LoadStoredMesh()
```

<a id="sym-900914"></a>

## UJoinedSVGDynamicMeshComponent::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 140 · function

```
void UJoinedSVGDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 140–163

```
142 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
144 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
146 Объявляет — static const FName IsSVGUnlitName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, bSVGIsUnlit);
147 Объявляет — static const FName MeshParametersName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, ShapeParametersList);
148 Объявляет — static const FName MainColorName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, MainColor);
149 Объявляет — static const FName ColoringName = GET_MEMBER_NAME_CHECKED(UJoinedSVGDynamicMeshComponent, Coloring);
151 Если (MemberName == IsSVGUnlitName)
153   Вызывает RefreshSVGIsUnlit()
155 Иначе
155   Если (MemberName == MeshParametersName || MemberName == MainColorName)
157     Вызывает UpdateMaterials()
159   Иначе
159     Если (MemberName == ColoringName)
161       Вызывает UpdateMaterials(true)
```

<a id="sym-900915"></a>

## UJoinedSVGDynamicMeshComponent::RefreshSVGIsUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 166 · function

```
void UJoinedSVGDynamicMeshComponent::RefreshSVGIsUnlit()
```

AST · строки 166–170

```
168 Объявляет — constexpr bool bRefreshMaterials = true;
169 Вызывает UpdateMaterials(bRefreshMaterials)
```

<a id="sym-900916"></a>

## UJoinedSVGDynamicMeshComponent::SetSVGIsUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 172 · function

```
void UJoinedSVGDynamicMeshComponent::SetSVGIsUnlit(bool bInSVGIsUnlit)
```

AST · строки 172–179

```
174 Если (bSVGIsUnlit != bInSVGIsUnlit)
176   Записывает в bSVGIsUnlit значение bInSVGIsUnlit
177   Вызывает RefreshSVGIsUnlit()
```

<a id="sym-900917"></a>

## UJoinedSVGDynamicMeshComponent::SetMainColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 181 · function

```
void UJoinedSVGDynamicMeshComponent::SetMainColor(const FLinearColor & InColor)
```

AST · строки 181–188

```
183 Если (MainColor != InColor)
185   Записывает в MainColor значение InColor
186   Вызывает UpdateMaterials()
```

<a id="sym-900918"></a>

## UJoinedSVGDynamicMeshComponent::LoadMaterialSetParameters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 190 · function

```
void UJoinedSVGDynamicMeshComponent::LoadMaterialSetParameters()
```

AST · строки 190–219

```
192 Перебор — for (const FSVGShapeParameters& ShapeParameters : ShapeParametersList)
194   Объявляет — const int32 MaterialID = ShapeParameters.MaterialID;
196   Если (!ShapesMaterials.IsValidIndex(MaterialID))
198     Переходит к следующей итерации — continue;
201   Если (const TObjectPtr<UMaterialInstanceDynamic>& Material = ShapesMaterials[MaterialID])
203     Объявляет — FLinearColor ColorToApply = FLinearColor::Black;
205     Выбор ветви — switch (Coloring)
207       Ветка EJoinedSVGMeshColoring::SeparateColors
208         Записывает в ColorToApply значение ShapeParameters.Color
209         Выходит из ближайшего цикла или switch — break;
211       Ветка EJoinedSVGMeshColoring::SingleColor
212         Записывает в ColorToApply значение MainColor
213         Выходит из ближайшего цикла или switch — break;
216     Вызывает Material->SetVectorParameterValue("Color", ColorToApply)
```

<a id="sym-900919"></a>

## UJoinedSVGDynamicMeshComponent::UpdateMaterials

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/JoinedSVGDynamicMeshComponent.cpp, строка 221 · function

```
void UJoinedSVGDynamicMeshComponent::UpdateMaterials(bool bInRefreshInstances)
```

AST · строки 221–277

```
223 Объявляет — const bool bMaterialsNeedsToRefresh = bInRefreshInstances || ShapesMaterials.IsEmpty();
225 Если (bMaterialsNeedsToRefresh)
227   Объявляет — UMaterial* CurrentMaterial = nullptr;
228   Если (bSVGIsUnlit)
230     Если (MeshMaterial_Unlit)
232       Записывает в CurrentMaterial значение MeshMaterial_Unlit
235   Иначе
237     Если (MeshMaterial_Lit)
239       Записывает в CurrentMaterial значение MeshMaterial_Lit
243   Объявляет — int32 MaterialID = 0;
244   Вызывает ShapesMaterials.Reset()
246   Перебор — for (const FSVGShapeParameters& ShapeParameters : ShapeParametersList)
248     Объявляет — UMaterialInstanceDynamic* NewMaterial = CreateAndSetMaterialInstanceDynamicFromMaterial(MaterialID, CurrentMaterial);
250     Объявляет — FLinearColor ColorToApply = FLinearColor::Black;
252     Выбор ветви — switch (Coloring)
254       Ветка EJoinedSVGMeshColoring::SeparateColors
255         Записывает в ColorToApply значение ShapeParameters.Color
256         Выходит из ближайшего цикла или switch — break;
258       Ветка EJoinedSVGMeshColoring::SingleColor
259         Записывает в ColorToApply значение MainColor
260         Выходит из ближайшего цикла или switch — break;
263     Вызывает NewMaterial->SetVectorParameterValue("Color", ColorToApply)
264     Вызывает ShapesMaterials.Add(NewMaterial)
265     Операция — MaterialID++
268 Иначе
270   Вызывает LoadMaterialSetParameters()
273 Объявляет — TArray<UMaterialInterface*> MaterialSet;
274 Вызывает MaterialSet.Append(ShapesMaterials)
276 Вызывает ConfigureMaterialSet(MaterialSet)
```

<a id="sym-900920"></a>

## USVGBaseDynamicMeshComponent::USVGBaseDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGBaseDynamicMeshComponent.cpp, строка 6 · function

```
USVGBaseDynamicMeshComponent::USVGBaseDynamicMeshComponent()
```

Выполняет присваивание bMeshHasBeenUpdated из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6–9

```
8 Записывает в bMeshHasBeenUpdated значение false
```

<a id="sym-900921"></a>

## USVGBaseDynamicMeshComponent::OnRegister

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGBaseDynamicMeshComponent.cpp, строка 11 · function

```
void USVGBaseDynamicMeshComponent::OnRegister()
```

AST · строки 11–24

```
13 Вызывает Super::OnRegister()
15 Если (bMeshHasBeenUpdated)
17   Если (AActor* Owner = GetOwner())
19     Вызывает USVGEngineSubsystem::OnSVGShapesUpdated().ExecuteIfBound(Owner)
22   Записывает в bMeshHasBeenUpdated значение false
```

<a id="sym-900922"></a>

## USVGBaseDynamicMeshComponent::MarkSVGMeshUpdated

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGBaseDynamicMeshComponent.cpp, строка 26 · function

```
void USVGBaseDynamicMeshComponent::MarkSVGMeshUpdated()
```

Выполняет присваивание bMeshHasBeenUpdated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в bMeshHasBeenUpdated значение true
```

<a id="sym-900923"></a>

## USVGDynamicMeshComponent::USVGDynamicMeshComponent

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 24 · function

```
USVGDynamicMeshComponent::USVGDynamicMeshComponent()
```

AST · строки 24–48

```
26 Вызывает LoadResources()
28 Вызывает SetCastShadow(false)
30 Записывает в Extrude значение 0.0f
31 Записывает в DefaultExtrude значение Extrude
33 Записывает в MinExtrudeValue значение 0.0f
34 Записывает в LastValueSetMinExtrude значение MinExtrudeValue
35 Записывает в LastValueSetExtrude значение Extrude
37 Записывает в ExtrudeDirection значение FVector::ForwardVector
38 Записывает в CurrentEditMode значение ESVGEditMode::ValueSet
40 Записывает в Bevel значение 0.0f
41 Записывает в Scale значение 1.0f
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Записывает в bIsBevelBeingEdited значение false
47 Записывает в SVGStoredMesh значение CreateDefaultSubobject<UDynamicMesh>("SVGStoredMesh")
```

<a id="sym-900924"></a>

## USVGDynamicMeshComponent::FlattenShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 50 · function

```
void USVGDynamicMeshComponent::FlattenShape()
```

AST · строки 50–91

```
52 Вызывает EditMesh([this](FDynamicMesh3& EditMesh) { if (EditMesh.VertexCount() == 0) { return; } // SVG shapes are always slightly extruded, either towards -X, or symmetrically towards -X and +X // In order to flatten SVG shapes: // 1- Translate them by the right amount along X, so that one of the main faces rests on the YZ plane. // This leads to vertices with X values close or equal to 0.0f // 2- Remove all the vertices not on that plane (that is, with X other than ~0.0f) // 3- Force all other vertices which already are close to the YZ plane to be exactly on it (set X to 0.0f) if (ExtrudeType == ESVGExtrudeType::FrontBackMirror) { MeshTransforms::Translate(EditMesh, FVector3d(-GetExtrudeDepth() * 0.5f, 0.0f, 0.0f)); } // Select only those points which are close enough to YZ for (const int32 VId : EditMesh.VertexIndicesItr()) { FVector3d Vertex = EditMesh.GetVertex(VId); if (FMath::IsNearlyZero(Vertex.X, UE_KINDA_SMALL_NUMBER)) { Vertex.X = 0.0f; EditMesh.SetVertex(VId, Vertex); } else { EditMesh.RemoveVertex(VId); } } })
88 Вызывает StoreCurrentMesh()
90 Записывает в ExtrudeType значение ESVGExtrudeType::None
```

<a id="sym-900925"></a>

## USVGDynamicMeshComponent::FlattenShape::__anond9996c8a0102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 53 · function

```
USVGDynamicMeshComponent::FlattenShape::__anond9996c8a0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 53–86

```
52 Захват лямбды — [this]
54 Если (EditMesh.VertexCount() == 0)
56   Завершает вызов без значения
66 Если (ExtrudeType == ESVGExtrudeType::FrontBackMirror)
68   Вызывает MeshTransforms::Translate(EditMesh, FVector3d(-GetExtrudeDepth() * 0.5f, 0.0f, 0.0f))
72 Перебор — for (const int32 VId : EditMesh.VertexIndicesItr())
74   Объявляет — FVector3d Vertex = EditMesh.GetVertex(VId);
76   Если (FMath::IsNearlyZero(Vertex.X, UE_KINDA_SMALL_NUMBER))
78     Записывает в Vertex.X значение 0.0f
79     Вызывает EditMesh.SetVertex(VId, Vertex)
81   Иначе
83     Вызывает EditMesh.RemoveVertex(VId)
```

<a id="sym-900926"></a>

## USVGDynamicMeshComponent::ApplyScale

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 93 · function

```
void USVGDynamicMeshComponent::ApplyScale()
```

AST · строки 93–117

```
95 Вызывает EditMesh([this](FDynamicMesh3& EditMesh) { if (EditMesh.VertexCount() == 0) { return; } const FVector3d ScaleVector(Scale); const FVector3d Origin = -InternalCenter; MeshTransforms::Scale(EditMesh, ScaleVector, Origin); FVector3d Center = EditMesh.GetBounds().Center(); Center.X = 0.0f; MeshTransforms::Translate(EditMesh, -Center); })
113 Если (Cast<ASVGActor>(GetOwner()))
115   Вызывает SetRelativeLocation(FVector(0.0f, InternalCenter.Y, InternalCenter.Z) * Scale)
```

<a id="sym-900927"></a>

## USVGDynamicMeshComponent::ApplyScale::__anond9996c8a0202

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 96 · function

```
USVGDynamicMeshComponent::ApplyScale::__anond9996c8a0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 96–111

```
95 Захват лямбды — [this]
97 Если (EditMesh.VertexCount() == 0)
99   Завершает вызов без значения
102 Объявляет — const FVector3d ScaleVector(Scale);
103 Объявляет — const FVector3d Origin = -InternalCenter;
105 Вызывает MeshTransforms::Scale(EditMesh, ScaleVector, Origin)
107 Объявляет — FVector3d Center = EditMesh.GetBounds().Center();
108 Записывает в Center.X значение 0.0f
110 Вызывает MeshTransforms::Translate(EditMesh, -Center)
```

<a id="sym-900928"></a>

## USVGDynamicMeshComponent::ScaleShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 119 · function

```
void USVGDynamicMeshComponent::ScaleShape(float InScale)
```

AST · строки 119–128

```
121 Если (!FMath::IsNearlyEqual(Scale,InScale))
123   Записывает в Scale значение InScale
125   Вызывает LoadStoredMesh()
126   Вызывает ApplyScale()
```

<a id="sym-900929"></a>

## USVGDynamicMeshComponent::Simplify

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 130 · function

```
void USVGDynamicMeshComponent::Simplify()
```

AST · строки 130–134

```
132 Объявляет — constexpr FGeometryScriptPlanarSimplifyOptions SimplifyOptions;
133 Вызывает UGeometryScriptLibrary_MeshSimplifyFunctions::ApplySimplifyToPlanar(GetDynamicMesh(), SimplifyOptions)
```

<a id="sym-900930"></a>

## USVGDynamicMeshComponent::CenterMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 136 · function

```
void USVGDynamicMeshComponent::CenterMesh()
```

AST · строки 136–171

```
138 Объявляет — UDynamicMesh* DynamicMesh = GetDynamicMesh();
139 Если (!DynamicMesh)
141   Завершает вызов без значения
145 Объявляет — const FVector LocationDelta = GetRelativeLocation() - InternalCenter;
147 Объявляет — const UE::Geometry::FDynamicMesh3* DynamicMeshPtr = DynamicMesh->GetMeshPtr();
148 Если (!DynamicMeshPtr)
150   Завершает вызов без значения
153 Объявляет — UE::Math::TVector<double> Center = DynamicMeshPtr->GetBounds().Center();
155 Если (ExtrudeType == ESVGExtrudeType::FrontFaceOnly)
157   Обновляет Center операцией -= с FVector(0.0f, 0.0f, Center.Z)
161 Объявляет — const FTransform TranslationTr(-Center);
162 Объявляет — const FTransform RotMeshTransform(FRotator(90.0f, 0.0f, 0.0f));
163 Объявляет — const FTransform CenterMeshTransform = TranslationTr * RotMeshTransform;
164 Вызывает UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh(DynamicMesh, CenterMeshTransform)
167 Записывает в InternalCenter значение FVector(0.0f, Center.Y, Center.X)
170 Вызывает SetRelativeLocation(InternalCenter + LocationDelta)
```

<a id="sym-900931"></a>

## USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 173 · function

```
void USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh(const USVGDynamicMeshComponent * InOtherSVGDynamicMeshComponent)
```

AST · строки 173–201

```
175 Записывает в Color значение InOtherSVGDynamicMeshComponent->Color
176 Записывает в ExtrudeType значение InOtherSVGDynamicMeshComponent->ExtrudeType
177 Записывает в Bevel значение InOtherSVGDynamicMeshComponent->Bevel
178 Записывает в SVGColor значение InOtherSVGDynamicMeshComponent->SVGColor
179 Записывает в DefaultExtrude значение InOtherSVGDynamicMeshComponent->DefaultExtrude
180 Записывает в ExtrudeDirection значение InOtherSVGDynamicMeshComponent->ExtrudeDirection
181 Записывает в bSVGIsUnlit значение InOtherSVGDynamicMeshComponent->bSVGIsUnlit
182 Записывает в MaterialType значение InOtherSVGDynamicMeshComponent->MaterialType
185 Объявляет — const float SourceScale = InOtherSVGDynamicMeshComponent->Scale;
186 Записывает в Extrude значение InOtherSVGDynamicMeshComponent->Extrude * SourceScale
187 Записывает в MinExtrudeValue значение InOtherSVGDynamicMeshComponent->MinExtrudeValue * SourceScale
188 Записывает в Scale значение 1.0f
190 Вызывает CreateSVGMaterialInstance()
192 Вызывает InOtherSVGDynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& SourceEditMesh) { EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = SourceEditMesh; }); })
200 Вызывает StoreCurrentMesh()
```

<a id="sym-900932"></a>

## USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh::__anond9996c8a0302

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 193 · function

```
USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh::__anond9996c8a0302(const FDynamicMesh3& SourceEditMesh)
```

Лямбда AST · строки 193–198

```
192 Захват лямбды — [&]
194 Вызывает EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = SourceEditMesh; })
```

<a id="sym-900933"></a>

## USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh::__anond9996c8a0302::__anond9996c8a0402

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 195 · function

```
USVGDynamicMeshComponent::InitializeFromSVGDynamicMesh::__anond9996c8a0302::__anond9996c8a0402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 195–197

```
194 Захват лямбды — [&]
196 Записывает в EditMesh значение SourceEditMesh
```

<a id="sym-900934"></a>

## USVGDynamicMeshComponent::LoadResources

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 203 · function

```
void USVGDynamicMeshComponent::LoadResources()
```

AST · строки 203–229

```
205 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("SVGImporter"));
206 Вызывает check(Plugin.IsValid())
207 Если (Plugin.IsValid())
209   Объявляет — const FString ContentRoot = Plugin->GetMountedAssetPath();
210   Объявляет — const FString SVGMaterialsPath = FPaths::Combine(TEXT("Material'"), ContentRoot, TEXT("Materials"));
212   Объявляет — const FString SVGMainMaterialPath = FPaths::Combine(SVGMaterialsPath, TEXT("SVGMainMaterial.SVGMainMaterial'"));
213   Объявляет — const FString SVGMainMaterialPath_Unlit = FPaths::Combine(SVGMaterialsPath, TEXT("SVGMainMaterial_Unlit.SVGMainMaterial_Unlit'"));
215   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> BasicTextMaterialFinder(*SVGMainMaterialPath);
217   Если (BasicTextMaterialFinder.Succeeded())
219     Записывает в MeshMaterial значение BasicTextMaterialFinder.Object
222   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> BasicTextMaterialUnlitFinder(*SVGMainMaterialPath_Unlit);
224   Если (BasicTextMaterialUnlitFinder.Succeeded())
226     Записывает в MeshMaterial_Unlit значение BasicTextMaterialUnlitFinder.Object
```

<a id="sym-900935"></a>

## USVGDynamicMeshComponent::ApplyExtrudePreview

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 231 · function

```
void USVGDynamicMeshComponent::ApplyExtrudePreview()
```

AST · строки 231–245

```
233 Объявляет — float FinalExtrude = GetExtrudeDepth();
235 Если (FMath::IsNearlyZero(FinalExtrude))
237   Записывает в FinalExtrude значение 0.1f
240 Записывает в FinalExtrude значение FinalExtrude / (LastValueSetMinExtrude + LastValueSetExtrude)
243 Объявляет — const FVector ScaleVec = FVector::OneVector - ExtrudeDirection + (ExtrudeDirection * FinalExtrude);
244 Вызывает SetRelativeScale3D(ScaleVec)
```

<a id="sym-900936"></a>

## USVGDynamicMeshComponent::SetExtrudeInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 247 · function

```
void USVGDynamicMeshComponent::SetExtrudeInternal(float InExtrude)
```

AST · строки 247–273

```
249 Записывает в Extrude значение InExtrude
251 Если (CurrentEditMode == ESVGEditMode::Interactive)
253   Вызывает ApplyExtrudePreview()
255 Иначе
255   Если (CurrentEditMode == ESVGEditMode::ValueSet)
258     Вызывает SetRelativeScale3D(FVector::OneVector)
260     Записывает в LastValueSetExtrude значение InExtrude
261     Записывает в LastValueSetMinExtrude значение MinExtrudeValue
264     Объявляет — const bool bSuccess = OnApplyMeshExtrudeDelegate.ExecuteIfBound();
266     Вызывает SetMeshEditMode(ESVGEditMode::Interactive)
268     Если (!bSuccess)
270       Вызывает ApplyExtrudePreview()
```

<a id="sym-900937"></a>

## USVGDynamicMeshComponent::SetColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 275 · function

```
void USVGDynamicMeshComponent::SetColor(FColor InColor)
```

AST · строки 275–291

```
277 Если (!MeshMaterialInstance)
279   Вызывает CreateSVGMaterialInstance()
282 Если (MeshMaterialInstance)
284   Вызывает MeshMaterialInstance->SetVectorParameterValue("Color", InColor)
285   Записывает в AssignedMaterial значение nullptr
287   Вызывает SetMaterial(0, MeshMaterialInstance)
290 Записывает в Color значение InColor
```

<a id="sym-900938"></a>

## USVGDynamicMeshComponent::CreateSVGMaterialInstance

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 293 · function

```
void USVGDynamicMeshComponent::CreateSVGMaterialInstance()
```

AST · строки 293–311

```
295 Если (bSVGIsUnlit)
297   Если (MeshMaterial_Unlit && !MeshMaterialInstance && MaterialType == ESVGMaterialType::Default)
299     Записывает в MeshMaterialInstance значение CreateAndSetMaterialInstanceDynamicFromMaterial(0, MeshMaterial_Unlit)
300     Вызывает MeshMaterialInstance->SetVectorParameterValue("Color", SVGColor)
303 Иначе
305   Если (MeshMaterial && !MeshMaterialInstance && MaterialType == ESVGMaterialType::Default)
307     Записывает в MeshMaterialInstance значение CreateAndSetMaterialInstanceDynamicFromMaterial(0, MeshMaterial)
308     Вызывает MeshMaterialInstance->SetVectorParameterValue("Color", SVGColor)
```

<a id="sym-900939"></a>

## USVGDynamicMeshComponent::SetMinExtrudeValue

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 313 · function

```
void USVGDynamicMeshComponent::SetMinExtrudeValue(float InMinExtrude)
```

AST · строки 313–317

```
315 Записывает в MinExtrudeValue значение InMinExtrude
316 Вызывает RefreshExtrude()
```

<a id="sym-900940"></a>

## USVGDynamicMeshComponent::SetBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 319 · function

```
void USVGDynamicMeshComponent::SetBevel(float InBevel)
```

AST · строки 319–323

```
321 Записывает в Bevel значение InBevel
322 Вызывает RefreshBevel()
```

<a id="sym-900941"></a>

## USVGDynamicMeshComponent::StoreCurrentMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 325 · function

```
void USVGDynamicMeshComponent::StoreCurrentMesh() const
```

AST · строки 325–334

```
327 Вызывает ProcessMesh([this](const FDynamicMesh3& SourceMesh) { SVGStoredMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = SourceMesh; }); })
```

<a id="sym-900942"></a>

## USVGDynamicMeshComponent::StoreCurrentMesh::__anond9996c8a0502

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 328 · function

```
USVGDynamicMeshComponent::StoreCurrentMesh::__anond9996c8a0502(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 328–333

```
327 Захват лямбды — [this]
329 Вызывает SVGStoredMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh = SourceMesh; })
```

<a id="sym-900943"></a>

## USVGDynamicMeshComponent::StoreCurrentMesh::__anond9996c8a0502::__anond9996c8a0602

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 330 · function

```
USVGDynamicMeshComponent::StoreCurrentMesh::__anond9996c8a0502::__anond9996c8a0602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [&]
331 Записывает в EditMesh значение SourceMesh
```

<a id="sym-900944"></a>

## USVGDynamicMeshComponent::RefreshBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 336 · function

```
void USVGDynamicMeshComponent::RefreshBevel()
```

AST · строки 336–354

```
338 Если (CurrentEditMode == ESVGEditMode::Interactive)
340   Ветка препроцессора — #if WITH_EDITORONLY_DATA
341     Записывает в bIsBevelBeingEdited значение true
344 Иначе
344   Если (CurrentEditMode == ESVGEditMode::ValueSet)
346     Ветка препроцессора — #if WITH_EDITORONLY_DATA
348       Записывает в bIsBevelBeingEdited значение false
352     Вызывает OnApplyMeshBevelDelegate.ExecuteIfBound()
```

<a id="sym-900945"></a>

## USVGDynamicMeshComponent::LoadStoredMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 356 · function

```
void USVGDynamicMeshComponent::LoadStoredMesh()
```

AST · строки 356–372

```
358 Если (!SVGStoredMesh->IsEmpty())
360   Вызывает EditMesh([this](FDynamicMesh3& EditMesh) { EditMesh = SVGStoredMesh->GetMeshRef(); })
365 Иначе
367   Вызывает RegenerateMesh()
368   Вызывает StoreCurrentMesh()
371 Вызывает MarkSVGMeshUpdated()
```

<a id="sym-900946"></a>

## USVGDynamicMeshComponent::LoadStoredMesh::__anond9996c8a0702

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 361 · function

```
USVGDynamicMeshComponent::LoadStoredMesh::__anond9996c8a0702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Записывает в EditMesh значение SVGStoredMesh->GetMeshRef()
```

<a id="sym-900947"></a>

## USVGDynamicMeshComponent::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 374 · function

```
void USVGDynamicMeshComponent::PostLoad()
```

AST · строки 374–383

```
376 Вызывает Super::PostLoad()
378 Вызывает SetMeshEditMode(ESVGEditMode::ValueSet)
379 Вызывает LoadStoredMesh()
380 Вызывает ApplyScale()
381 Вызывает RefreshMaterial()
382 Вызывает RegisterDelegates()
```

<a id="sym-900948"></a>

## USVGDynamicMeshComponent::PostInitProperties

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 385 · function

```
void USVGDynamicMeshComponent::PostInitProperties()
```

AST · строки 385–389

```
387 Вызывает Super::PostInitProperties()
388 Вызывает RegisterDelegates()
```

<a id="sym-900949"></a>

## USVGDynamicMeshComponent::PostDuplicate

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 391 · function

```
void USVGDynamicMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 391–400

```
393 Вызывает Super::PostDuplicate(bDuplicateForPIE)
395 Вызывает SetMeshEditMode(ESVGEditMode::ValueSet)
396 Вызывает LoadStoredMesh()
397 Вызывает ApplyScale()
399 Вызывает RegisterDelegates()
```

<a id="sym-900950"></a>

## USVGDynamicMeshComponent::ResetToSVGValues

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 403 · function

```
void USVGDynamicMeshComponent::ResetToSVGValues()
```

AST · строки 403–412

```
405 Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeSVGMeshColor", "Change SVG Mesh Color"));
406 Вызывает this->Modify()
408 Вызывает SetColor(SVGColor)
411 Вызывает SetExtrudeInternal(DefaultExtrude)
```

<a id="sym-900951"></a>

## USVGDynamicMeshComponent::PostEditChangeProperty

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 414 · function

```
void USVGDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 414–446

```
416 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
418 Объявляет — const FName ColorName = GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, Color);
419 Объявляет — const FName ExtrudeName = GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, Extrude);
420 Объявляет — const FName OverrideMaterialsName = GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, OverrideMaterials);
421 Объявляет — const FName BaseMaterialsName = GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, BaseMaterials);
422 Объявляет — const FName UnlitName = GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, bSVGIsUnlit);
424 Объявляет — const FName ChangedPropertyName = PropertyChangedEvent.GetMemberPropertyName();
426 Объявляет — const ESVGEditMode EditMode = PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet ? ESVGEditMode::ValueSet : ESVGEditMode::Interactive;
427 Вызывает SetMeshEditMode(EditMode)
429 Если (ChangedPropertyName == ColorName)
431   Вызывает RefreshColor()
433 Иначе
433   Если (ChangedPropertyName == ExtrudeName)
435     Вызывает RefreshExtrude()
437   Иначе
437     Если (ChangedPropertyName == OverrideMaterialsName || ChangedPropertyName == BaseMaterialsName)
439       Вызывает RefreshCustomMaterial()
441     Иначе
441       Если (ChangedPropertyName == UnlitName)
443         Записывает в MeshMaterialInstance значение nullptr
444         Вызывает RefreshMaterial()
```

<a id="sym-900952"></a>

## USVGDynamicMeshComponent::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 448 · function

```
void USVGDynamicMeshComponent::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 448–465

```
450 Вызывает Super::PostTransacted(InTransactionEvent)
452 Если (InTransactionEvent.HasPropertyChanges())
454   Объявляет — const TArray<FName>& ChangedProperties = InTransactionEvent.GetChangedProperties();
456   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, MeshMaterialInstance)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, AssignedMaterial)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, Color)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, SVGColor)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGDynamicMeshComponent, bSVGIsUnlit)))
462     Вызывает RefreshMaterial()
```

<a id="sym-900953"></a>

## USVGDynamicMeshComponent::PostEditImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 467 · function

```
void USVGDynamicMeshComponent::PostEditImport()
```

AST · строки 467–476

```
469 Вызывает Super::PostEditImport()
471 Вызывает SetMeshEditMode(ESVGEditMode::ValueSet)
472 Вызывает LoadStoredMesh()
473 Вызывает ApplyScale()
475 Вызывает RegisterDelegates()
```

<a id="sym-900954"></a>

## USVGDynamicMeshComponent::BakeStaticMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 478 · function

```
UStaticMesh * USVGDynamicMeshComponent::BakeStaticMesh()
```

AST · строки 478–483

```
480 Объявляет — TMap<FString, UMaterialInstance*> GeneratedMaterialInstances;
481 Объявляет — const FString SavePath = TEXT("/Game/SVG/Baked/");
482 Возвращает FSVGImporterUtils::BakeSVGDynamicMeshToStaticMesh(this, SavePath, GeneratedMaterialInstances)
```

<a id="sym-900955"></a>

## USVGDynamicMeshComponent::RefreshCustomMaterial

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 486 · function

```
void USVGDynamicMeshComponent::RefreshCustomMaterial()
```

AST · строки 486–495

```
488 Если (!BaseMaterials.IsEmpty())
490   Записывает в MaterialType значение ESVGMaterialType::Custom
491   Записывает в AssignedMaterial значение BaseMaterials[0]
492   Записывает в MeshMaterialInstance значение nullptr
493   Вызывает SetCustomMaterial()
```

<a id="sym-900956"></a>

## USVGDynamicMeshComponent::RefreshColor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 497 · function

```
void USVGDynamicMeshComponent::RefreshColor()
```

AST · строки 497–501

```
499 Записывает в MaterialType значение ESVGMaterialType::Default
500 Вызывает SetColor(Color)
```

<a id="sym-900957"></a>

## USVGDynamicMeshComponent::RefreshExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 503 · function

```
void USVGDynamicMeshComponent::RefreshExtrude()
```

AST · строки 503–511

```
505 Если (FMath::IsNearlyZero(Extrude))
507   Записывает в Extrude значение 0.01f
510 Вызывает SetExtrudeInternal(Extrude)
```

<a id="sym-900958"></a>

## USVGDynamicMeshComponent::SetCustomMaterial

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 513 · function

```
void USVGDynamicMeshComponent::SetCustomMaterial()
```

AST · строки 513–519

```
515 Если (AssignedMaterial)
517   Вызывает SetMaterial(0, AssignedMaterial)
```

<a id="sym-900959"></a>

## USVGDynamicMeshComponent::RefreshMaterial

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 521 · function

```
void USVGDynamicMeshComponent::RefreshMaterial()
```

AST · строки 521–535

```
523 Выбор ветви — switch (MaterialType)
525   Ветка ESVGMaterialType::Default
526     Вызывает SetColor(Color)
527     Выходит из ближайшего цикла или switch — break;
529   Ветка ESVGMaterialType::Custom
530     Вызывает SetCustomMaterial()
531     Выходит из ближайшего цикла или switch — break;
534 Вызывает MarkRenderStateDirty()
```

<a id="sym-900960"></a>

## USVGDynamicMeshComponent::SetIsUnlit

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 537 · function

```
void USVGDynamicMeshComponent::SetIsUnlit(bool bInIsUnlit)
```

AST · строки 537–542

```
539 Записывает в bSVGIsUnlit значение bInIsUnlit
540 Записывает в MeshMaterialInstance значение nullptr
541 Вызывает RefreshMaterial()
```

<a id="sym-900961"></a>

## USVGDynamicMeshComponent::ApplySimpleUVPlanarProjection

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 544 · function

```
void USVGDynamicMeshComponent::ApplySimpleUVPlanarProjection()
```

AST · строки 544–549

```
546 Объявляет — static const FTransform UVProjPlaneTransform(FRotator(0.0f, 90.0f, 0.0f));
547 Объявляет — const FGeometryScriptMeshSelection Selection;
548 Вызывает UGeometryScriptLibrary_MeshUVFunctions::SetMeshUVsFromPlanarProjection(GetDynamicMesh(), 0, UVProjPlaneTransform, Selection)
```

<a id="sym-900962"></a>

## USVGDynamicMeshComponent::SetExtrudeType

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 551 · function

```
void USVGDynamicMeshComponent::SetExtrudeType(const ESVGExtrudeType InExtrudeType)
```

Выполняет присваивание ExtrudeType из InExtrudeType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в ExtrudeType значение InExtrudeType
```

<a id="sym-900963"></a>

## USVGDynamicMeshComponent::SetMeshEditMode

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGDynamicMeshComponent.cpp, строка 556 · function

```
void USVGDynamicMeshComponent::SetMeshEditMode(const ESVGEditMode InEditMode)
```

Выполняет присваивание CurrentEditMode из InEditMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 556–559

```
558 Записывает в CurrentEditMode значение InEditMode
```

<a id="sym-900964"></a>

## FSVGFillMeshData::Init

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 16 · function

```
void FSVGFillMeshData::Init(const TArray<FSVGPathPolygon> & InShapes)
```

AST · строки 16–24

```
18 Вызывает ShapesToDraw.Reset(InShapes.Num())
19 Перебор — for (const FSVGPathPolygon& Shape : InShapes)
21   Объявляет — FSVGFillShape FillShape(Shape.Get2DVertices(), Shape.GetShouldBeDrawn());
22   Вызывает ShapesToDraw.Emplace(FillShape)
```

<a id="sym-900965"></a>

## USVGFillComponent::GenerateFillMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 26 · function

```
void USVGFillComponent::GenerateFillMesh(const FSVGFillParameters & InFillParameters)
```

AST · строки 26–45

```
28 Вызывает FillMeshData.Init(InFillParameters.Shapes)
30 Записывает в SVGColor значение InFillParameters.Color
31 Записывает в Color значение SVGColor
32 Записывает в ExtrudeDirection значение FVector::ForwardVector
33 Записывает в DefaultExtrude значение InFillParameters.Extrude
34 Записывает в Extrude значение DefaultExtrude
35 Записывает в Bevel значение InFillParameters.BevelDistance
36 Записывает в bSimplify значение InFillParameters.bSimplify
37 Записывает в bBypassClipper значение !InFillParameters.bSmoothShapes
38 Записывает в SmoothingOffset значение InFillParameters.SmoothingOffset
39 Записывает в bSVGIsUnlit значение InFillParameters.bUnlit
41 Вызывает SetCastShadow(InFillParameters.bCastShadow)
43 Вызывает GenerateFillMeshInternal()
44 Вызывает RegisterDelegates()
```

<a id="sym-900966"></a>

## USVGFillComponent::GenerateFillMeshInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 47 · function

```
void USVGFillComponent::GenerateFillMeshInternal()
```

AST · строки 47–58

```
49 Вызывает InitBasePolygons()
51 Вызывает LoadCachedMeshToDynamicMesh(CachedBasePolygon)
52 Вызывает ApplyExtrude(GetExtrudeDepth())
53 Вызывает ApplySimplifyAndBevel()
54 Вызывает ApplyFinalMeshChanges()
55 Вызывает StoreCurrentMesh()
56 Вызывает ApplyScale()
57 Вызывает CreateSVGMaterialInstance()
```

<a id="sym-900967"></a>

## USVGFillComponent::InitBasePolygons

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 60 · function

```
void USVGFillComponent::InitBasePolygons()
```

AST · строки 60–125

```
65 Объявляет — UDynamicMesh* DynamicMesh = NewObject<UDynamicMesh>();
68 Перебор — for (const FSVGFillShape& ShapeToDraw : FillMeshData.ShapesToDraw)
70   Если (ShapeToDraw.ShapeVertices.Num() >= 3)
72     Объявляет — constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
75     Если (ShapeToDraw.bShouldBeDrawn)
77       Если (bBypassClipper)
79         Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon(DynamicMesh, PrimitiveOptions, FTransform::Identity, ShapeToDraw.ShapeVertices)
81       Иначе
83         Объявляет — UE::Geometry::FGeneralPolygon2d ShapePath{ShapeToDraw.ShapeVertices};
84         Объявляет — TArray<UE::Geometry::FGeneralPolygon2d> OffsetResult;
86         Вызывает UE::Geometry::PolygonsOffset(SmoothingOffset, {ShapePath}, OffsetResult, true, 1.0, UE::Geometry::EPolygonOffsetJoinType::Round, UE::Geometry::EPolygonOffsetEndType::Polygon)
88         Если (!OffsetResult.IsEmpty())
90           Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon(DynamicMesh, PrimitiveOptions, FTransform::Identity, OffsetResult[0].GetOuter().GetVertices())
95     Иначе
97       Объявляет — UDynamicMesh* SubtractMesh = NewObject<UDynamicMesh>();
98       Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendTriangulatedPolygon(SubtractMesh, PrimitiveOptions, FTransform::Identity, ShapeToDraw.ShapeVertices)
100       Объявляет — FTransform SubtractMeshTransform = FTransform::Identity;
101       Вызывает SubtractMeshTransform.SetTranslation(FVector::DownVector * 0.5f)
102       Вызывает UGeometryScriptLibrary_MeshTransformFunctions::TransformMesh(SubtractMesh, SubtractMeshTransform)
104       Объявляет — FGeometryScriptMeshLinearExtrudeOptions ExtrudeOptions;
105       Записывает в ExtrudeOptions.Distance значение 1.0f
106       Записывает в ExtrudeOptions.Direction значение FVector::UpVector
108       Вызывает UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshLinearExtrudeFaces(SubtractMesh , ExtrudeOptions , FGeometryScriptMeshSelection() , nullptr)
113       Объявляет — FGeometryScriptMeshBooleanOptions SubtractOptions;
114       Записывает в SubtractOptions.bFillHoles значение false
115       Записывает в SubtractOptions.bSimplifyOutput значение true
116       Вызывает UGeometryScriptLibrary_MeshBooleanFunctions::ApplyMeshBoolean(DynamicMesh, FTransform::Identity, SubtractMesh, FTransform::Identity, EGeometryScriptBooleanOperation::Subtract, SubtractOptions)
121 Вызывает DynamicMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { CachedBasePolygon = Mesh; })
```

<a id="sym-900968"></a>

## USVGFillComponent::InitBasePolygons::__anon942e16ff0102

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 122 · function

```
USVGFillComponent::InitBasePolygons::__anon942e16ff0102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Записывает в CachedBasePolygon значение Mesh
```

<a id="sym-900969"></a>

## USVGFillComponent::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 128 · function

```
void USVGFillComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 128–142

```
130 Вызывает Super::PostTransacted(TransactionEvent)
132 Если (TransactionEvent.HasPropertyChanges() && TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
134   Объявляет — const TArray<FName>& ChangedProperties = TransactionEvent.GetChangedProperties();
136   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGFillComponent, bBypassClipper)) || ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(USVGFillComponent, SmoothingOffset)))
139     Вызывает GenerateFillMeshInternal()
```

<a id="sym-900970"></a>

## USVGFillComponent::PostEditImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 144 · function

```
void USVGFillComponent::PostEditImport()
```

AST · строки 144–148

```
146 Вызывает Super::PostEditImport()
147 Вызывает InitBasePolygons()
```

<a id="sym-900971"></a>

## USVGFillComponent::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 151 · function

```
void USVGFillComponent::PostLoad()
```

AST · строки 151–155

```
153 Вызывает Super::PostLoad()
154 Вызывает InitBasePolygons()
```

<a id="sym-900972"></a>

## USVGFillComponent::RegisterDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 157 · function

```
void USVGFillComponent::RegisterDelegates()
```

AST · строки 157–164

```
159 Вызывает OnApplyMeshExtrudeDelegate.Unbind()
160 Вызывает OnApplyMeshExtrudeDelegate.BindUObject(this, &USVGFillComponent::ApplyFillExtrude)
162 Вызывает OnApplyMeshBevelDelegate.Unbind()
163 Вызывает OnApplyMeshBevelDelegate.BindUObject(this, &USVGFillComponent::ApplyFillBevel)
```

<a id="sym-900973"></a>

## USVGFillComponent::RegenerateMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 166 · function

```
void USVGFillComponent::RegenerateMesh()
```

AST · строки 166–170

```
168 Вызывает Super::RegenerateMesh()
169 Вызывает GenerateFillMeshInternal()
```

<a id="sym-900974"></a>

## USVGFillComponent::RefreshNormals

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 172 · function

```
void USVGFillComponent::RefreshNormals()
```

AST · строки 172–182

```
174 Объявляет — UDynamicMesh* FillMesh = GetDynamicMesh();
175 Если (!FillMesh)
177   Завершает вызов без значения
180 Объявляет — constexpr FGeometryScriptCalculateNormalsOptions NormalsOptions;
181 Вызывает UGeometryScriptLibrary_MeshNormalsFunctions::RecomputeNormals(FillMesh, NormalsOptions)
```

<a id="sym-900975"></a>

## USVGFillComponent::LoadCachedMeshToDynamicMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 184 · function

```
void USVGFillComponent::LoadCachedMeshToDynamicMesh(const TOptional<UE::Geometry::FDynamicMesh3> & InSourceMesh)
```

AST · строки 184–202

```
186 Если (!InSourceMesh.IsSet())
188   Завершает вызов без значения
191 Объявляет — UDynamicMesh* FillMesh = GetDynamicMesh();
192 Если (!FillMesh)
194   Завершает вызов без значения
197 Вызывает FillMesh->Reset()
198 Вызывает EditMesh([&InSourceMesh](FDynamicMesh3& EditMesh) { EditMesh = InSourceMesh.GetValue(); })
```

<a id="sym-900976"></a>

## USVGFillComponent::LoadCachedMeshToDynamicMesh::__anon942e16ff0202

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 199 · function

```
USVGFillComponent::LoadCachedMeshToDynamicMesh::__anon942e16ff0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [&InSourceMesh]
200 Записывает в EditMesh значение InSourceMesh.GetValue()
```

<a id="sym-900977"></a>

## USVGFillComponent::ApplyExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 204 · function

```
void USVGFillComponent::ApplyExtrude(float InExtrudeValue)
```

AST · строки 204–229

```
206 Объявляет — const UDynamicMesh* FillMesh = GetDynamicMesh();
207 Если (!FillMesh)
209   Завершает вызов без значения
212 Если (!FMath::IsNearlyZero(InExtrudeValue))
214   Объявляет — FGeometryScriptMeshLinearExtrudeOptions ExtrudeOptions;
215   Записывает в ExtrudeOptions.Distance значение InExtrudeValue
216   Записывает в ExtrudeOptions.Direction значение FVector::UpVector
218   Вызывает UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshLinearExtrudeFaces(GetDynamicMesh() , ExtrudeOptions , FGeometryScriptMeshSelection() , nullptr)
225 Вызывает FillMesh->ProcessMesh([&](const FDynamicMesh3& SourceEditMesh) { CachedExtrudedMesh = SourceEditMesh; })
```

<a id="sym-900978"></a>

## USVGFillComponent::ApplyExtrude::__anon942e16ff0302

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 226 · function

```
USVGFillComponent::ApplyExtrude::__anon942e16ff0302(const FDynamicMesh3& SourceEditMesh)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&]
227 Записывает в CachedExtrudedMesh значение SourceEditMesh
```

<a id="sym-900979"></a>

## USVGFillComponent::ApplySimplifyAndBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 231 · function

```
void USVGFillComponent::ApplySimplifyAndBevel()
```

AST · строки 231–250

```
233 Объявляет — UDynamicMesh* FillMesh = GetDynamicMesh();
234 Если (!FillMesh)
236   Завершает вызов без значения
239 Если (bSimplify)
241   Вызывает Simplify()
244 Если (Bevel > 0.0f)
246   Объявляет — FGeometryScriptMeshBevelOptions BevelOptions;
247   Записывает в BevelOptions.BevelDistance значение Bevel
248   Вызывает UGeometryScriptLibrary_MeshModelingFunctions::ApplyMeshPolygroupBevel(FillMesh, BevelOptions)
```

<a id="sym-900980"></a>

## USVGFillComponent::ApplyFillExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 252 · function

```
void USVGFillComponent::ApplyFillExtrude()
```

AST · строки 252–265

```
254 Если (!CachedBasePolygon.IsSet())
256   Вызывает InitBasePolygons()
259 Вызывает LoadCachedMeshToDynamicMesh(CachedBasePolygon)
260 Вызывает ApplyExtrude(MinExtrudeValue + Extrude)
261 Вызывает ApplySimplifyAndBevel()
262 Вызывает ApplyFinalMeshChanges()
263 Вызывает StoreCurrentMesh()
264 Вызывает ApplyScale()
```

<a id="sym-900981"></a>

## USVGFillComponent::ApplyFinalMeshChanges

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 267 · function

```
void USVGFillComponent::ApplyFinalMeshChanges()
```

AST · строки 267–272

```
269 Вызывает RefreshNormals()
270 Вызывает ApplySimpleUVPlanarProjection()
271 Вызывает CenterMesh()
```

<a id="sym-900982"></a>

## USVGFillComponent::ApplyFillBevel

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 274 · function

```
void USVGFillComponent::ApplyFillBevel()
```

AST · строки 274–286

```
276 Если (!CachedExtrudedMesh.IsSet())
278   Вызывает ApplyFillExtrude()
281 Вызывает LoadCachedMeshToDynamicMesh(CachedExtrudedMesh)
282 Вызывает ApplySimplifyAndBevel()
283 Вызывает ApplyFinalMeshChanges()
284 Вызывает StoreCurrentMesh()
285 Вызывает ApplyScale()
```

<a id="sym-900983"></a>

## USVGFillComponent::SetSmoothFillShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.cpp, строка 288 · function

```
void USVGFillComponent::SetSmoothFillShapes(bool bInSmoothFillShapes,float InSmoothingOffset)
```

AST · строки 288–299

```
290 Объявляет — const bool bNewBypassClipper = !bInSmoothFillShapes;
292 Если ((bNewBypassClipper != bBypassClipper) || (InSmoothingOffset != SmoothingOffset))
294   Записывает в SmoothingOffset значение InSmoothingOffset
295   Записывает в bBypassClipper значение bNewBypassClipper
297   Вызывает GenerateFillMeshInternal()
```

<a id="sym-900984"></a>

## FSVGFillShape::FSVGFillShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 20 · function

```
FSVGFillShape::FSVGFillShape()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-900985"></a>

## FSVGFillShape::FSVGFillShape

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 21 · function

```
FSVGFillShape::FSVGFillShape(const TArray<FVector2D> & InVertices,bool bInShouldBeDrawn)
```

AST · строки 21–24

```
22 Инициализирует — : ShapeVertices(InVertices) , bShouldBeDrawn(bInShouldBeDrawn)
24 Пустое тело функции.
```

<a id="sym-900986"></a>

## FSVGFillMeshData::Init

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 35 · prototype

```
void FSVGFillMeshData::Init(const TArray<FSVGPathPolygon> & InShapes)
```

[Разбор связанной реализации](symbols-0901.md#sym-900964)

<a id="sym-900987"></a>

## FSVGFillParameters::FSVGFillParameters

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 58 · function

```
FSVGFillParameters::FSVGFillParameters(const TArray<FSVGPathPolygon> & InShapes)
```

AST · строки 58–61

```
59 Инициализирует — :Shapes(InShapes)
60 Пустое тело функции.
```

<a id="sym-900988"></a>

## USVGFillComponent::GenerateFillMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 70 · prototype

```
void USVGFillComponent::GenerateFillMesh(const FSVGFillParameters & InFillParameters)
```

[Разбор связанной реализации](symbols-0901.md#sym-900965)

<a id="sym-900989"></a>

## USVGFillComponent::SetSmoothFillShapes

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 71 · prototype

```
void USVGFillComponent::SetSmoothFillShapes(bool bInSmoothFillShapes,float InSmoothingOffset)
```

[Разбор связанной реализации](symbols-0901.md#sym-900983)

<a id="sym-900990"></a>

## USVGFillComponent::PostTransacted

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 76 · prototype

```
void USVGFillComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0901.md#sym-900969)

<a id="sym-900991"></a>

## USVGFillComponent::PostEditImport

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 77 · prototype

```
void USVGFillComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0901.md#sym-900970)

<a id="sym-900992"></a>

## USVGFillComponent::PostLoad

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 79 · prototype

```
void USVGFillComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0901.md#sym-900971)

<a id="sym-900993"></a>

## USVGFillComponent::RegisterDelegates

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 83 · prototype

```
void USVGFillComponent::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0901.md#sym-900972)

Комментарий исходника

```
~ Begin USVGDynamicMesh
```

<a id="sym-900994"></a>

## USVGFillComponent::RegenerateMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 84 · prototype

```
void USVGFillComponent::RegenerateMesh()
```

[Разбор связанной реализации](symbols-0901.md#sym-900973)

<a id="sym-900995"></a>

## USVGFillComponent::GetShapeType

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 85 · function

```
FName USVGFillComponent::GetShapeType() const
```

Возвращает результат TEXT с аргументами "Fill". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает TEXT("Fill")
```

<a id="sym-900996"></a>

## USVGFillComponent::RefreshNormals

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 88 · prototype

```
void USVGFillComponent::RefreshNormals()
```

[Разбор связанной реализации](symbols-0901.md#sym-900974)

<a id="sym-900997"></a>

## USVGFillComponent::InitBasePolygons

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 89 · prototype

```
void USVGFillComponent::InitBasePolygons()
```

[Разбор связанной реализации](symbols-0901.md#sym-900967)

<a id="sym-900998"></a>

## USVGFillComponent::GenerateFillMeshInternal

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 90 · prototype

```
void USVGFillComponent::GenerateFillMeshInternal()
```

[Разбор связанной реализации](symbols-0901.md#sym-900966)

<a id="sym-900999"></a>

## USVGFillComponent::LoadCachedMeshToDynamicMesh

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 92 · prototype

```
void USVGFillComponent::LoadCachedMeshToDynamicMesh(const TOptional<UE::Geometry::FDynamicMesh3> & InSourceMesh)
```

[Разбор связанной реализации](symbols-0901.md#sym-900975)

<a id="sym-901000"></a>

## USVGFillComponent::ApplyExtrude

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/Private/ProceduralMeshes/SVGFillComponent.h, строка 93 · prototype

```
void USVGFillComponent::ApplyExtrude(float InExtrudeValue)
```

[Разбор связанной реализации](symbols-0901.md#sym-900977)

