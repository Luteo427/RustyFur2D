# Записи 1194001–1195000

[По модулям](README.md) · [Предыдущий том](symbols-1194.md) · [Следующий том](symbols-1196.md)

<a id="sym-1194001"></a>

## FXxHash128::HashBuffer

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 105 · function

```
FXxHash128 FXxHash128::HashBuffer(FMemoryView View)
```

AST · строки 105–109

```
107 Объявляет — const XXH128_hash_t Value = XXH3_128bits(View.GetData(), View.GetSize());
108 Возвращает {Value.low64, Value.high64}
```

<a id="sym-1194002"></a>

## FXxHash128::HashBuffer

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 111 · function

```
FXxHash128 FXxHash128::HashBuffer(const void * Data,uint64 Size)
```

AST · строки 111–115

```
113 Объявляет — const XXH128_hash_t Value = XXH3_128bits(Data, Size);
114 Возвращает {Value.low64, Value.high64}
```

<a id="sym-1194003"></a>

## FXxHash128::HashBufferChunked

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 117 · function

```
FXxHash128 FXxHash128::HashBufferChunked(const FMemoryView View,const uint64 ChunkSize)
```

AST · строки 117–120

```
119 Возвращает PrivateHashBufferChunked<FXxHash128>(View, ChunkSize)
```

<a id="sym-1194004"></a>

## FXxHash128::HashBufferChunked

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 122 · function

```
FXxHash128 FXxHash128::HashBufferChunked(const void * Data,uint64 Size,uint64 ChunkSize)
```

AST · строки 122–125

```
124 Возвращает PrivateHashBufferChunked<FXxHash128>(FMemoryView(Data, Size), ChunkSize)
```

<a id="sym-1194005"></a>

## FXxHash64::LoadFromCompactBinary

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 127 · function

```
bool FXxHash64::LoadFromCompactBinary(const FCbFieldView & Field)
```

AST · строки 127–138

```
129 Объявляет — FMemoryView BytesView = const_cast<FCbFieldView&>(Field).AsBinaryView();
130 Если (BytesView.GetSize() != sizeof(Hash))
132   Записывает в *this значение FXxHash64()
133   Возвращает false
135 Объявляет — const uint8 (*Bytes)[sizeof(Hash)] = reinterpret_cast<const uint8(*)[sizeof(Hash)]>(BytesView.GetData());
136 Записывает в *this значение FromByteArray(*Bytes)
137 Возвращает true
```

<a id="sym-1194006"></a>

## FXxHash64::WriteCompactBinary

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 140 · function

```
FCbWriter & FXxHash64::WriteCompactBinary(FCbWriter & Writer) const
```

Границы Ctags · строки 140–147

```
142 Объявляет — uint8 Bytes[sizeof(Hash)];
143 Вызывает ToByteArray(Bytes)
145 Вызывает Writer.AddBinary(FMemoryView(Bytes, sizeof(Bytes)))
146 Возвращает Writer
```

<a id="sym-1194007"></a>

## FXxHash128::HashBuffer

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 149 · function

```
FXxHash128 FXxHash128::HashBuffer(const FCompositeBuffer & Buffer)
```

AST · строки 149–154

```
151 Объявляет — FXxHash128Builder Builder;
152 Вызывает Builder.Update(Buffer)
153 Возвращает Builder.Finalize()
```

<a id="sym-1194008"></a>

## FXxHash64Builder::Reset

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 156 · function

```
void FXxHash64Builder::Reset()
```

AST · строки 156–161

```
158 Операция — static_assert(sizeof(StateBytes) == sizeof(XXH3_state_t), "Adjust the allocation in FXxHash64Builder to match XXH3_state_t");
159 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
160 Вызывает XXH3_64bits_reset(&State)
```

<a id="sym-1194009"></a>

## FXxHash64Builder::Update

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 163 · function

```
void FXxHash64Builder::Update(FMemoryView View)
```

AST · строки 163–167

```
165 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
166 Вызывает XXH3_64bits_update(&State, View.GetData(), View.GetSize())
```

<a id="sym-1194010"></a>

## FXxHash64Builder::Update

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 169 · function

```
void FXxHash64Builder::Update(const void * Data,uint64 Size)
```

AST · строки 169–173

```
171 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
172 Вызывает XXH3_64bits_update(&State, Data, Size)
```

<a id="sym-1194011"></a>

## FXxHash64Builder::Update

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 175 · function

```
void FXxHash64Builder::Update(const FCompositeBuffer & Buffer)
```

AST · строки 175–182

```
177 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
178 Перебор — for (const FSharedBuffer& Segment : Buffer.GetSegments())
180   Вызывает XXH3_64bits_update(&State, Segment.GetData(), Segment.GetSize())
```

<a id="sym-1194012"></a>

## FXxHash64Builder::Finalize

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 184 · function

```
FXxHash64 FXxHash64Builder::Finalize() const
```

AST · строки 184–189

```
186 Объявляет — const XXH3_state_t& State = reinterpret_cast<const XXH3_state_t&>(StateBytes);
187 Объявляет — const XXH64_hash_t Hash = XXH3_64bits_digest(&State);
188 Возвращает {Hash}
```

<a id="sym-1194013"></a>

## FXxHash128Builder::Reset

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 191 · function

```
void FXxHash128Builder::Reset()
```

AST · строки 191–196

```
193 Операция — static_assert(sizeof(StateBytes) == sizeof(XXH3_state_t), "Adjust the allocation in FXxHash128Builder to match XXH3_state_t");
194 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
195 Вызывает XXH3_128bits_reset(&State)
```

<a id="sym-1194014"></a>

## FXxHash128Builder::Update

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 198 · function

```
void FXxHash128Builder::Update(FMemoryView View)
```

AST · строки 198–202

```
200 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
201 Вызывает XXH3_128bits_update(&State, View.GetData(), View.GetSize())
```

<a id="sym-1194015"></a>

## FXxHash128Builder::Update

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 204 · function

```
void FXxHash128Builder::Update(const void * Data,uint64 Size)
```

AST · строки 204–208

```
206 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
207 Вызывает XXH3_128bits_update(&State, Data, Size)
```

<a id="sym-1194016"></a>

## FXxHash128Builder::Update

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 210 · function

```
void FXxHash128Builder::Update(const FCompositeBuffer & Buffer)
```

AST · строки 210–217

```
212 Объявляет — XXH3_state_t& State = reinterpret_cast<XXH3_state_t&>(StateBytes);
213 Перебор — for (const FSharedBuffer& Segment : Buffer.GetSegments())
215   Вызывает XXH3_128bits_update(&State, Segment.GetData(), Segment.GetSize())
```

<a id="sym-1194017"></a>

## FXxHash128Builder::Finalize

Source/Runtime/Core/Private/Hash/xxhash.cpp, строка 219 · function

```
FXxHash128 FXxHash128Builder::Finalize() const
```

AST · строки 219–224

```
221 Объявляет — const XXH3_state_t& State = reinterpret_cast<const XXH3_state_t&>(StateBytes);
222 Объявляет — const XXH128_hash_t Hash = XXH3_128bits_digest(&State);
223 Возвращает {Hash.low64, Hash.high64}
```

<a id="sym-1194018"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 12 · function

```
FIoBuffer::BufCore::BufCore()
```

Границы Ctags · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1194019"></a>

## FIoBuffer::BufCore::~BufCore

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 16 · function

```
FIoBuffer::BufCore::~BufCore()
```

Границы Ctags · строки 16–22

```
18 Если (IsMemoryOwned())
20   Вызывает FMemory::Free(Data())
```

<a id="sym-1194020"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 24 · function

```
FIoBuffer::BufCore::BufCore(const uint8 * InData,uint64 InSize,bool InOwnsMemory)
```

Границы Ctags · строки 24–29

```
26 Вызывает SetDataAndSize(InData, InSize)
28 Вызывает SetIsOwned(InOwnsMemory)
```

<a id="sym-1194021"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 31 · function

```
FIoBuffer::BufCore::BufCore(const uint8 * InData,uint64 InSize,const BufCore * InOuter)
```

Передаёт управление SetDataAndSize с аргументами InData, InSize. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 31–35

```
34 Вызывает SetDataAndSize(InData, InSize)
```

<a id="sym-1194022"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 37 · function

```
FIoBuffer::BufCore::BufCore(uint64 InSize)
```

Границы Ctags · строки 37–44

```
39 Объявляет — uint8* NewBuffer = reinterpret_cast<uint8*>(FMemory::Malloc(InSize));
41 Вызывает SetDataAndSize(NewBuffer, InSize)
43 Вызывает SetIsOwned(true)
```

<a id="sym-1194023"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 46 · function

```
FIoBuffer::BufCore::BufCore(ECloneTag,uint8 * InData,uint64 InSize)
```

Границы Ctags · строки 46–50

```
49 Вызывает FMemory::Memcpy(Data(), InData, InSize)
```

<a id="sym-1194024"></a>

## FIoBuffer::BufCore::SetDataAndSize

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 53 · function

```
void FIoBuffer::BufCore::SetDataAndSize(const uint8 * InData,uint64 InSize)
```

Границы Ctags · строки 53–61

```
58 Записывает в DataPtr значение const_cast<uint8*>(InData)
59 Записывает в DataSizeLow значение uint32(InSize & 0xffffffffu)
60 Записывает в DataSizeHigh значение (InSize >> 32) & 0xffu
```

<a id="sym-1194025"></a>

## FIoBuffer::BufCore::SetSize

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 64 · function

```
void FIoBuffer::BufCore::SetSize(uint64 InSize)
```

Границы Ctags · строки 64–67

```
66 Вызывает SetDataAndSize(Data(), InSize)
```

<a id="sym-1194026"></a>

## FIoBuffer::BufCore::MakeOwned

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 70 · function

```
void FIoBuffer::BufCore::MakeOwned()
```

Границы Ctags · строки 70–83

```
72 Если (IsMemoryOwned())
73   Завершает вызов без значения
75 Объявляет — const uint64 BufferSize = DataSize();
76 Объявляет — uint8* NewBuffer = reinterpret_cast<uint8*>(FMemory::Malloc(BufferSize));
78 Вызывает FMemory::Memcpy(NewBuffer, Data(), BufferSize)
80 Вызывает SetDataAndSize(NewBuffer, BufferSize)
82 Вызывает SetIsOwned(true)
```

<a id="sym-1194027"></a>

## FIoBuffer::BufCore::ReleaseMemory

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 85 · function

```
TIoStatusOr<uint8 * > FIoBuffer::BufCore::ReleaseMemory()
```

Границы Ctags · строки 85–99

```
87 Если (IsMemoryOwned())
89   Объявляет — uint8* BufferPtr = Data();
90   Вызывает SetDataAndSize(nullptr, 0)
91   Вызывает ClearFlags()
93   Возвращает BufferPtr
95 Иначе
97   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Cannot call release on a FIoBuffer unless it owns it's memory"))
```

<a id="sym-1194028"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 103 · function

```
FIoBuffer::FIoBuffer()
```

AST · строки 103–106

```
104 Инициализирует — : CorePtr(new BufCore)
105 Пустое тело функции.
```

<a id="sym-1194029"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 108 · function

```
FIoBuffer::FIoBuffer(uint64 InSize)
```

AST · строки 108–111

```
109 Инициализирует — : CorePtr(new BufCore(InSize))
110 Пустое тело функции.
```

<a id="sym-1194030"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 113 · function

```
FIoBuffer::FIoBuffer(const void * Data,uint64 InSize,const FIoBuffer & OuterBuffer)
```

AST · строки 113–116

```
114 Инициализирует — : CorePtr(new BufCore((uint8*) Data, InSize, OuterBuffer.CorePtr))
115 Пустое тело функции.
```

<a id="sym-1194031"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 118 · function

```
FIoBuffer::FIoBuffer(FMemoryView Memory,const FIoBuffer & OuterBuffer)
```

AST · строки 118–121

```
119 Инициализирует — : FIoBuffer(Memory.GetData(), Memory.GetSize(), OuterBuffer)
120 Пустое тело функции.
```

<a id="sym-1194032"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 123 · function

```
FIoBuffer::FIoBuffer(FIoBuffer::EWrapTag,const void * Data,uint64 InSize)
```

AST · строки 123–126

```
124 Инициализирует — : CorePtr(new BufCore((uint8*)Data, InSize, /* ownership */ false))
125 Пустое тело функции.
```

<a id="sym-1194033"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 128 · function

```
FIoBuffer::FIoBuffer(FIoBuffer::EWrapTag,FMemoryView Memory)
```

AST · строки 128–131

```
129 Инициализирует — : FIoBuffer(FIoBuffer::Wrap, Memory.GetData(), Memory.GetSize())
130 Пустое тело функции.
```

<a id="sym-1194034"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 133 · function

```
FIoBuffer::FIoBuffer(FIoBuffer::EAssumeOwnershipTag,const void * Data,uint64 InSize)
```

AST · строки 133–136

```
134 Инициализирует — : CorePtr(new BufCore((uint8*)Data, InSize, /* ownership */ true))
135 Пустое тело функции.
```

<a id="sym-1194035"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 138 · function

```
FIoBuffer::FIoBuffer(FIoBuffer::EAssumeOwnershipTag,FMemoryView Memory)
```

AST · строки 138–141

```
139 Инициализирует — : FIoBuffer(FIoBuffer::AssumeOwnership, Memory.GetData(), Memory.GetSize())
140 Пустое тело функции.
```

<a id="sym-1194036"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 143 · function

```
FIoBuffer::FIoBuffer(FIoBuffer::ECloneTag,const void * Data,uint64 InSize)
```

AST · строки 143–146

```
144 Инициализирует — : CorePtr(new BufCore(Clone, (uint8*)Data, InSize))
145 Пустое тело функции.
```

<a id="sym-1194037"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 148 · function

```
FIoBuffer::FIoBuffer(FIoBuffer::ECloneTag,FMemoryView Memory)
```

AST · строки 148–151

```
149 Инициализирует — : FIoBuffer(FIoBuffer::Clone, Memory.GetData(), Memory.GetSize())
150 Пустое тело функции.
```

<a id="sym-1194038"></a>

## FIoBuffer::MakeOwned

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 154 · function

```
void FIoBuffer::MakeOwned() const
```

Передаёт управление CorePtr->MakeOwned без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает CorePtr->MakeOwned()
```

<a id="sym-1194039"></a>

## FIoBuffer::Release

Source/Runtime/Core/Private/IO/IoBuffer.cpp, строка 160 · function

```
TIoStatusOr<uint8 * > FIoBuffer::Release()
```

Возвращает результат CorePtr->ReleaseMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает CorePtr->ReleaseMemory()
```

<a id="sym-1194040"></a>

## FIoChunkEncoding::FHeader::IsValid

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 14 · function

```
bool FIoChunkEncoding::FHeader::IsValid() const
```

Границы Ctags · строки 14–19

```
16 Возвращает Magic == FIoChunkEncoding::ExpectedMagic && RawSize < FIoChunkEncoding::MaxSize && EncodedSize < FIoChunkEncoding::MaxSize
```

<a id="sym-1194041"></a>

## FIoChunkEncoding::FHeader::GetBlockSize

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 21 · function

```
uint32 FIoChunkEncoding::FHeader::GetBlockSize() const
```

Границы Ctags · строки 21–24

```
23 Возвращает uint32(1) << uint32(BlockSizeExponent)
```

<a id="sym-1194042"></a>

## FIoChunkEncoding::FHeader::GetBlockCount

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 26 · function

```
uint32 FIoChunkEncoding::FHeader::GetBlockCount() const
```

Границы Ctags · строки 26–30

```
28 Вызывает check(IsValid())
29 Возвращает static_cast<uint32>(FMath::DivideAndRoundUp(RawSize, uint64(GetBlockSize())))
```

<a id="sym-1194043"></a>

## FIoChunkEncoding::FHeader::GetBlocks

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 32 · function

```
TConstArrayView<uint32> FIoChunkEncoding::FHeader::GetBlocks() const
```

Границы Ctags · строки 32–37

```
34 Вызывает check(IsValid())
35 Объявляет — const uint8* Self = reinterpret_cast<const uint8*>(this);
36 Возвращает TConstArrayView<uint32>(reinterpret_cast<const uint32*>(Self + sizeof(FHeader)), GetBlockCount())
```

<a id="sym-1194044"></a>

## FIoChunkEncoding::FHeader::GetTotalHeaderSize

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 39 · function

```
uint64 FIoChunkEncoding::FHeader::GetTotalHeaderSize() const
```

Границы Ctags · строки 39–43

```
41 Вызывает check(IsValid())
42 Возвращает sizeof(FHeader) + (GetBlockCount() * sizeof(uint32))
```

<a id="sym-1194045"></a>

## FIoChunkEncoding::FHeader::Decode

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 45 · function

```
const FIoChunkEncoding::FHeader * FIoChunkEncoding::FHeader::Decode(FMemoryView HeaderData)
```

Границы Ctags · строки 45–54

```
47 Если (HeaderData.GetSize() < sizeof(FHeader))
49   Возвращает nullptr
52 Объявляет — const FHeader* Header = reinterpret_cast<const FHeader*>(HeaderData.GetData());
53 Возвращает !Header->IsValid() || HeaderData.GetSize() < Header->GetTotalHeaderSize() ? nullptr : Header
```

<a id="sym-1194046"></a>

## FIoChunkEncoding::Encode

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 57 · function

```
bool FIoChunkEncoding::Encode(const FIoChunkEncodingParams & Params,FMemoryView RawData,FIoBuffer & OutEncodedData)
```

AST · строки 57–69

```
59 Объявляет — FIoBuffer Encoding, Blocks;
60 Если (Encode(Params, RawData,Encoding, Blocks))
62   Записывает в OutEncodedData значение FIoBuffer(Encoding.GetSize() + Blocks.GetSize())
63   Вызывает OutEncodedData.GetMutableView().CopyFrom(Encoding.GetView())
64   Вызывает OutEncodedData.GetMutableView().RightChop(Encoding.GetSize()).CopyFrom(Blocks.GetView())
65   Возвращает true
68 Возвращает false
```

<a id="sym-1194047"></a>

## FIoChunkEncoding::Encode

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 71 · function

```
bool FIoChunkEncoding::Encode(const FIoChunkEncodingParams & Params,FMemoryView RawData,FIoBuffer & OutHeader,FIoBuffer & OutEncodedBlocks)
```

AST с фрагментами · строки 71–201

```
73 Объявляет — const uint32 BlockSize = Params.BlockSize;
75 Вызывает check(IsAligned(BlockSize, FAES::AESBlockSize))
76 Вызывает checkf(FMath::IsPowerOfTwo(BlockSize) && BlockSize <= MAX_uint32, TEXT("BlockSize must be a 32-bit power of two but was %u."), BlockSize)
78 Вызывает checkf(Params.EncryptionKey.IsEmpty() || Params.EncryptionKey.GetSize() == FAES::FAESKey::KeySize, TEXT("Encryption key must be zero or %d bytes (AES)"), FAES::FAESKey::KeySize)
80 Если (RawData.GetSize() == 0)
82   Возвращает false
85 Объявляет — FAES::FAESKey AESKey;
86 Если (!Params.EncryptionKey.IsEmpty())
88   Вызывает FMutableMemoryView(AESKey.Key, FAES::FAESKey::KeySize).CopyFrom(Params.EncryptionKey)
91 Объявляет — const int64 BlockCount = FMath::DivideAndRoundUp(RawData.GetSize(), uint64(BlockSize));
92 Вызывает check(BlockCount > 0)
93 Вызывает checkf(BlockCount <= FIoChunkEncoding::MaxBlockCount, TEXT("Raw data of size %" UINT64_FMT " with block size %u requires " "%" UINT64_FMT " blocks, but the limit is %d."), RawData.GetSize(), BlockSize, BlockCount, FIoChunkEncoding::MaxBlockCount)
96 Операция — struct FBlock { FIoBuffer Buffer; uint32 Size = 0; }
102 Объявляет — std::atomic_uint64_t TotalEncodedSize{0};
103 Объявляет — TArray<FBlock> Blocks;
104 Вызывает Blocks.SetNum(int32(BlockCount))
106 Вызывает ParallelFor(int32(BlockCount), [BlockSize, &RawData, &Params, &AESKey, &Blocks, &TotalEncodedSize] (int32 BlockIndex) { const uint64 RawOffset = BlockIndex * BlockSize; const uint64 RawBlockSize = FMath::Min(RawData.GetSize() - RawOffset, static_cast<uint64>(BlockSize)); FMemoryView RawBlock = RawData.Mid(RawOffset, BlockSize); const uint64 RequiredBlockSize = Align(FCompression::CompressMemoryBound(Params.CompressionFormat, static_cast<int32>(BlockSize)), FAES::AESBlockSize); FBlock& Block = Blocks[BlockIndex]; Block.Buffer = FIoBuffer(RequiredBlockSize); int32 CompressedSize = int32(Block.Buffer.GetSize()); const bool bCompressed = FCompression::CompressMemory( Params.CompressionFormat, Block.Buffer.GetData(), CompressedSize, RawBlock.GetData(), static_cast<int32>(RawBlock.GetSize()), COMPRESS_ForPackaging); if (bCompressed == false) { Block.Size = 0; return; } Block.Size = CompressedSize; if (CompressedSize >= RawBlockSize) { Block.Buffer.GetMutableView().CopyFrom(RawBlock); Block.Size = static_cast<uint32>(RawBlockSize); } const uint32 AESAlignedSize = Align(Block.Size, FAES::AESBlockSize); { uint8* Data = Block.Buffer.Data(); for (uint64 FillIndex = Block.Size; FillIndex < AESAlignedSize; ++FillIndex) { check(FillIndex < Block.Buffer.GetSize()); Data[FillIndex] = Data[(FillIndex - Block.Size) % Block.Size]; } } if (AESKey.IsValid()) { FAES::EncryptData(Block.Buffer.GetData(), AESAlignedSize, AESKey); } TotalEncodedSize.fetch_add(AESAlignedSize); })
160 Объявляет — const uint64 RequiredHeaderSize = sizeof(FHeader) + (BlockCount * sizeof(uint32));
161 Если (OutHeader.GetSize() != RequiredHeaderSize)
163   Записывает в OutHeader значение FIoBuffer(RequiredHeaderSize)
166 Объявляет — const EIoEncryptionMethod Encryption = AESKey.IsValid() ? EIoEncryptionMethod::AES : EIoEncryptionMethod::None;
168 Объявляет — FHeader* Header = reinterpret_cast<FHeader*>(OutHeader.GetData());
169 Записывает в Header->Magic значение ExpectedMagic
170 Записывает в Header->RawSize значение RawData.GetSize()
171 Записывает в Header->EncodedSize значение TotalEncodedSize
172 Записывает в Header->BlockSizeExponent значение uint8(FMath::FloorLog2(BlockSize))
173 Записывает в Header->Flags значение static_cast<uint8>(Encryption)
174 Записывает в Header->Pad значение 0
176 Объявляет — TArrayView<uint32> BlockSizes = MakeArrayView( reinterpret_cast<uint32*>(OutHeader.GetMutableView().RightChop(sizeof(FHeader)).GetData()), int32(BlockCount));
180 Записывает в OutEncodedBlocks значение FIoBuffer(TotalEncodedSize)
181 Объявляет — FMutableMemoryView EncodedBlocks = OutEncodedBlocks.GetMutableView();
183 Цикл — for (int32 BlockIndex = 0; BlockIndex < BlockCount; BlockIndex++)
185   Объявляет — FBlock& Block = Blocks[BlockIndex];
186   Если (Block.Size == 0)
188     Возвращает false
191   Объявляет — const uint32 AlignedBlockSize = Align(Block.Size, FAES::AESBlockSize);
192   Записывает в BlockSizes[BlockIndex] значение AlignedBlockSize
193   Вызывает EncodedBlocks.CopyFrom(Block.Buffer.GetView().Left(AlignedBlockSize))
194   Обновляет EncodedBlocks операцией += с AlignedBlockSize
197 Вызывает check(EncodedBlocks.GetSize() == 0)
198 Вызывает check(FHeader::Decode(OutHeader.GetView()) != nullptr)
200 Возвращает true
```

<a id="sym-1194048"></a>

## FIoChunkEncoding::Encode::__anon91b0e8aa0102

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 109 · function

```
FIoChunkEncoding::Encode::__anon91b0e8aa0102(int32 BlockIndex)
```

Лямбда AST · строки 109–158

```
107 Захват лямбды — [BlockSize, &RawData, &Params, &AESKey, &Blocks, &TotalEncodedSize]
110 Объявляет — const uint64 RawOffset = BlockIndex * BlockSize;
111 Объявляет — const uint64 RawBlockSize = FMath::Min(RawData.GetSize() - RawOffset, static_cast<uint64>(BlockSize));
112 Объявляет — FMemoryView RawBlock = RawData.Mid(RawOffset, BlockSize);
114 Объявляет — const uint64 RequiredBlockSize = Align(FCompression::CompressMemoryBound(Params.CompressionFormat, static_cast<int32>(BlockSize)), FAES::AESBlockSize);
117 Объявляет — FBlock& Block = Blocks[BlockIndex];
118 Записывает в Block.Buffer значение FIoBuffer(RequiredBlockSize)
120 Объявляет — int32 CompressedSize = int32(Block.Buffer.GetSize());
121 Объявляет — const bool bCompressed = FCompression::CompressMemory( Params.CompressionFormat, Block.Buffer.GetData(), CompressedSize, RawBlock.GetData(), static_cast<int32>(RawBlock.GetSize()), COMPRESS_ForPackaging);
129 Если (bCompressed == false)
131   Записывает в Block.Size значение 0
132   Завершает вызов без значения
135 Записывает в Block.Size значение CompressedSize
136 Если (CompressedSize >= RawBlockSize)
138   Вызывает Block.Buffer.GetMutableView().CopyFrom(RawBlock)
139   Записывает в Block.Size значение static_cast<uint32>(RawBlockSize)
142 Объявляет — const uint32 AESAlignedSize = Align(Block.Size, FAES::AESBlockSize);
144 Объявляет — uint8* Data = Block.Buffer.Data();
145 Цикл — for (uint64 FillIndex = Block.Size; FillIndex < AESAlignedSize; ++FillIndex)
147   Вызывает check(FillIndex < Block.Buffer.GetSize())
148   Записывает в Data[FillIndex] значение Data[(FillIndex - Block.Size) % Block.Size]
152 Если (AESKey.IsValid())
154   Вызывает FAES::EncryptData(Block.Buffer.GetData(), AESAlignedSize, AESKey)
157 Вызывает TotalEncodedSize.fetch_add(AESAlignedSize)
```

<a id="sym-1194049"></a>

## FIoChunkEncoding::Decode

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 204 · function

```
bool FIoChunkEncoding::Decode(FMemoryView EncodedData,FName CompressionFormat,FMemoryView EncryptionKey,FMutableMemoryView OutRawData,uint64 RawOffset)
```

AST · строки 204–231

```
211 Объявляет — const FHeader* Header = FHeader::Decode(EncodedData);
212 Если (Header == nullptr)
214   Возвращает false
217 Объявляет — const uint32 BlockCount = Header->GetBlockCount();
219 Объявляет — FIoChunkDecodingParams Params;
220 Записывает в Params.CompressionFormat значение CompressionFormat
221 Записывает в Params.EncryptionKey значение EncryptionKey
222 Записывает в Params.RawOffset значение RawOffset
223 Записывает в Params.BlockSize значение Header->GetBlockSize()
224 Записывает в Params.TotalRawSize значение Header->RawSize
225 Записывает в Params.EncodedBlockSize значение Header->GetBlocks()
227 Объявляет — const uint64 TotalHeaderSize = sizeof(FHeader) + (BlockCount * sizeof(uint32));
228 Объявляет — FMemoryView EncodedBlocks = EncodedData.RightChop(TotalHeaderSize);
230 Возвращает Decode(Params, EncodedBlocks, OutRawData)
```

<a id="sym-1194050"></a>

## FIoChunkEncoding::Decode

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 233 · function

```
bool FIoChunkEncoding::Decode(const FIoChunkDecodingParams & Params,FMemoryView EncodedBlocks,FMutableMemoryView OutRawData,EIoDecodeFlags Flags)
```

AST с фрагментами · строки 233–353

```
235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoChunkEncoding::Decode)
237 Если (Params.TotalRawSize < Params.RawOffset + OutRawData.GetSize())
239   Возвращает false
242 Вызывает checkf(Params.EncryptionKey.IsEmpty() || Params.EncryptionKey.GetSize() == FAES::FAESKey::KeySize, TEXT("Encryption key must be %d bytes (AES)"), FAES::FAESKey::KeySize)
243 Объявляет — FAES::FAESKey AESKey;
244 Если (!Params.EncryptionKey.IsEmpty())
246   Вызывает FMutableMemoryView(AESKey.Key, FAES::FAESKey::KeySize).CopyFrom(Params.EncryptionKey)
249 Объявляет — const TConstArrayView<uint32>& EncodedBlockSize = Params.EncodedBlockSize;
250 Объявляет — const TConstArrayView<uint32>& BlockHash = Params.BlockHash;
251 Объявляет — const uint32 BlockSize = Params.BlockSize;
252 Объявляет — const uint64 RawOffset = Params.RawOffset;
253 Объявляет — const uint32 BlockCount = EncodedBlockSize.Num();
254 Объявляет — const uint64 LastRawBlockSize = BlockSize - (BlockSize * BlockCount - Params.TotalRawSize);
255 Объявляет — const uint32 FirstBlockIndex = uint32(RawOffset / BlockSize);
256 Объявляет — const uint32 LastBlockIndex = uint32((RawOffset + OutRawData.GetSize() - 1) / BlockSize);
258 Объявляет — uint64 RawBlockOffset = RawOffset % BlockSize;
260 Объявляет — uint64 EncodedOffset = 0;
261 Цикл — for (uint32 BlockIndex = 0; BlockIndex < FirstBlockIndex; ++BlockIndex)
263   Обновляет EncodedOffset операцией += с Align(EncodedBlockSize[BlockIndex], FAES::AESBlockSize)
266 Обновляет EncodedBlocks операцией += с (EncodedOffset - Params.EncodedOffset)
269 Объявляет — TUniquePtr<uint8[]> DecryptedBlockBuffer;
270 Объявляет — uint64 DecryptedScratchBufferSize = 0;
272 Если (AESKey.IsValid())
274   Цикл — for (uint32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; BlockIndex++)
276     Объявляет — const uint64 AlignedBlockSize = Align(EncodedBlockSize[BlockIndex], FAES::AESBlockSize);
277     Записывает в DecryptedScratchBufferSize значение FMath::Max(AlignedBlockSize, DecryptedScratchBufferSize)
280   Записывает в DecryptedBlockBuffer значение MakeUnique<uint8[]>(DecryptedScratchBufferSize)
283 Объявляет — const bool bForceTempBuffer = EnumHasAnyFlags(Flags, EIoDecodeFlags::WriteOnly);
284 Объявляет — const bool bVerifyBlocks = BlockHash.IsEmpty() == false;
286 Цикл — for (uint32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; BlockIndex++)
288   Объявляет — const uint64 RawBlockSize = BlockIndex == BlockCount - 1 ? LastRawBlockSize : BlockSize;
289   Объявляет — const uint64 RawBlockReadSize = FMath::Min(OutRawData.GetSize(), RawBlockSize - RawBlockOffset);
290   Объявляет — const uint32 CompressedBlockSize = EncodedBlockSize[BlockIndex];
291   Объявляет — const uint32 AlignedBlockSize = Align(CompressedBlockSize, FAES::AESBlockSize);
293   Объявляет — FMemoryView BlockView = EncodedBlocks.Left(AlignedBlockSize);
295   Если (bVerifyBlocks)
297     Вызывает check(BlockHash.IsEmpty() == false)
298     Объявляет — FIoBlockHash Hash = HashBlock(BlockView);
299     Если (Hash != BlockHash[BlockIndex])
301       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Block hash mismatch, index '%d', hash '0x%X', expected hash '0x%X'", BlockIndex, Hash, BlockHash[BlockIndex])
303       Возвращает false
307   Если (AESKey.IsValid())
309     Вызывает check(BlockView.GetSize() <= DecryptedScratchBufferSize)
310     Вызывает FMemory::Memcpy(DecryptedBlockBuffer.Get(), BlockView.GetData(), BlockView.GetSize())
312     Вызывает FAES::DecryptData(DecryptedBlockBuffer.Get(), BlockView.GetSize(), AESKey)
314     Записывает в BlockView значение MakeMemoryView(DecryptedBlockBuffer.Get(), BlockView.GetSize())
317   Если (CompressedBlockSize < RawBlockSize)
319     Если (RawBlockReadSize == RawBlockSize && !bForceTempBuffer)
321       Если (!FCompression::UncompressMemory(Params.CompressionFormat, OutRawData.GetData(), int32(RawBlockReadSize), BlockView.GetData(), CompressedBlockSize))
323         Вызывает UE_LOG(LogIoDispatcher, Warning, TEXT("Failed to uncompress block '%d', format '%s', raw size '%" UINT64_FMT "' compressed size '%u'"), BlockIndex, *Params.CompressionFormat.ToString(), RawBlockSize, AlignedBlockSize)
325         Возвращает false
328     Иначе
330       Объявляет — FIoBuffer RawBlockTmp = FIoBuffer(RawBlockSize);
331       Если (!FCompression::UncompressMemory(Params.CompressionFormat, RawBlockTmp.GetData(), int32(RawBlockSize), BlockView.GetData(), CompressedBlockSize))
333         Вызывает UE_LOG(LogIoDispatcher, Warning, TEXT("Failed to uncompress block '%d', format '%s', raw size '%" UINT64_FMT "' compressed size '%u'"), BlockIndex, *Params.CompressionFormat.ToString(), RawBlockSize, AlignedBlockSize)
335         Возвращает false
337       Вызывает OutRawData.CopyFrom(RawBlockTmp.GetView().Mid(RawBlockOffset, RawBlockReadSize))
340   Иначе
342     Вызывает OutRawData.CopyFrom(BlockView.Mid(RawBlockOffset, RawBlockReadSize))
345   Записывает в RawBlockOffset значение 0
346   Обновляет OutRawData операцией += с RawBlockReadSize
347   Обновляет EncodedBlocks операцией += с AlignedBlockSize
350 Вызывает check(OutRawData.GetSize() == 0)
352 Возвращает true
```

<a id="sym-1194051"></a>

## FIoChunkEncoding::DecodeBlock

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 355 · function

```
FIoChunkBlockDecodeResult FIoChunkEncoding::DecodeBlock(const FIoChunkBlockDecodingParams Params,FMutableMemoryView EncodedBlock,FMutableMemoryView DecodedBlock)
```

AST · строки 355–410

```
358 Объявляет — const uint32 AlignedEncodedSize = Align(uint32(EncodedBlock.GetSize()), FAES::AESBlockSize);
360 Если (Params.BlockHash.IsEmpty() == false)
362   Вызывает check(Params.HashFunction == EIoSignatureHashFunction::Sha1)
363   Объявляет — FSHAHash ShaHash;
364   Вызывает FSHA1::HashBuffer(EncodedBlock.GetData(), AlignedEncodedSize, ShaHash.Hash)
365   Объявляет — FMemoryView BlockHash(ShaHash.Hash, sizeof(ShaHash.Hash));
367   Если (0 != Params.BlockHash.CompareBytes(BlockHash))
369     Возвращает FIoChunkBlockDecodeResult { .ErrorCode = EIoErrorCode::SignatureError }
376 Если (Params.EncryptionKey.IsEmpty() == false)
378   Объявляет — FAES::FAESKey AESKey;
379   Вызывает FMutableMemoryView(AESKey.Key, FAES::FAESKey::KeySize).CopyFrom(Params.EncryptionKey)
380   Вызывает FAES::DecryptData((uint8*)EncodedBlock.GetData(), AlignedEncodedSize, AESKey)
383 Если (Params.CompressionFormat.IsNone())
385   Возвращает FIoChunkBlockDecodeResult { .DecodedBlock = FMutableMemoryView(EncodedBlock.GetData(), DecodedBlock.GetSize()), .ErrorCode = EIoErrorCode::Ok }
392 Если (LIKELY(FCompression::UncompressMemory( Params.CompressionFormat, DecodedBlock.GetData(), IntCastChecked<int32>(DecodedBlock.GetSize()), EncodedBlock.GetData(), IntCastChecked<int32>(EncodedBlock.GetSize()))))
399   Возвращает FIoChunkBlockDecodeResult { .DecodedBlock = FMutableMemoryView(DecodedBlock.GetData(), DecodedBlock.GetSize()), .ErrorCode = EIoErrorCode::Ok }
406 Возвращает FIoChunkBlockDecodeResult { .ErrorCode = EIoErrorCode::CompressionError }
```

<a id="sym-1194052"></a>

## FIoChunkEncoding::GetChunkRange

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 413 · function

```
TIoStatusOr<FIoOffsetAndLength> FIoChunkEncoding::GetChunkRange(uint64 TotalRawSize,uint32 RawBlockSize,TConstArrayView<uint32> EncodedBlockSize,uint64 RawOffset,uint64 RawSize)
```

AST · строки 413–446

```
415 Вызывает check(RawBlockSize > 0)
416 Вызывает check(EncodedBlockSize.Num() > 0)
418 Если (TotalRawSize < RawOffset + RawSize)
420   Возвращает FIoStatus(EIoErrorCode::InvalidParameter)
423 Объявляет — const uint64 TotalBlockCount = FMath::DivideAndRoundUp(TotalRawSize, uint64(RawBlockSize));
424 Объявляет — const uint32 FirstBlockIndex = uint32(RawOffset / RawBlockSize);
425 Объявляет — const uint32 LastBlockIndex = uint32((RawOffset + RawSize - 1) / RawBlockSize);
427 Если (TotalBlockCount < FirstBlockIndex || TotalBlockCount < LastBlockIndex)
429   Возвращает FIoStatus(EIoErrorCode::InvalidParameter)
432 Объявляет — uint64 Offset = 0;
433 Объявляет — uint32 BlockIndex = 0;
434 Цикл с условием — while (BlockIndex < FirstBlockIndex)
436   Обновляет Offset операцией += с Align(EncodedBlockSize[BlockIndex++], FAES::AESBlockSize)
439 Объявляет — uint64 Length = 0;
440 Цикл с условием — while (BlockIndex <= LastBlockIndex)
442   Обновляет Length операцией += с Align(EncodedBlockSize[BlockIndex++], FAES::AESBlockSize)
445 Возвращает FIoOffsetAndLength(Offset, Length)
```

<a id="sym-1194053"></a>

## FIoChunkEncoding::GetChunkRange

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 448 · function

```
TIoStatusOr<FIoOffsetAndLength> FIoChunkEncoding::GetChunkRange(const FIoChunkDecodingParams & Params,uint64 RawSize)
```

Возвращает результат GetChunkRange с аргументами Params.TotalRawSize, Params.BlockSize, Params.EncodedBlockSize, Params.RawOffset, RawSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает GetChunkRange(Params.TotalRawSize, Params.BlockSize, Params.EncodedBlockSize, Params.RawOffset, RawSize)
```

<a id="sym-1194054"></a>

## FIoChunkEncoding::GetTotalEncodedSize

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 453 · function

```
uint64 FIoChunkEncoding::GetTotalEncodedSize(TConstArrayView<uint32> EncodedBlockSize)
```

AST · строки 453–462

```
455 Объявляет — uint64 TotalEncodedSize = 0;
456 Перебор — for (uint64 BlockSize : EncodedBlockSize)
458   Обновляет TotalEncodedSize операцией += с Align(BlockSize, FAES::AESBlockSize)
461 Возвращает TotalEncodedSize
```

<a id="sym-1194055"></a>

## FIoChunkEncoding::HashBlock

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 464 · function

```
FIoBlockHash FIoChunkEncoding::HashBlock(FMemoryView Block)
```

AST · строки 464–470

```
466 Объявляет — const FIoHash Hash = FIoHash::HashBuffer(Block);
467 Объявляет — FIoBlockHash BlockHash;
468 Вызывает FMemory::Memcpy(&BlockHash, &Hash, sizeof(FIoBlockHash))
469 Возвращает BlockHash
```

<a id="sym-1194056"></a>

## FIoChunkBlockDecoder::Set

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 473 · function

```
void FIoChunkBlockDecoder::Set(IIoChunkBlockDecoder & InInstance)
```

AST · строки 473–477

```
475 Вызывает check(Instance == nullptr)
476 Записывает в Instance значение &InInstance
```

<a id="sym-1194057"></a>

## FIoChunkBlockDecoder::Get

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 479 · function

```
IIoChunkBlockDecoder & FIoChunkBlockDecoder::Get()
```

Границы Ctags · строки 479–483

```
481 Вызывает check(Instance)
482 Возвращает *Instance
```

<a id="sym-1194058"></a>

## FIoChunkBlockDecoder::Release

Source/Runtime/Core/Private/IO/IoChunkEncoding.cpp, строка 485 · function

```
void FIoChunkBlockDecoder::Release()
```

Выполняет присваивание Instance из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–488

```
487 Записывает в Instance значение nullptr
```

<a id="sym-1194059"></a>

## LexToString

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 12 · function

```
FString LexToString(const EIoChunkType Type)
```

AST · строки 12–41

```
14 Объявляет — const TCHAR* Strings[] = { TEXT("Invalid"), TEXT("ExportBundleData"), TEXT("BulkData"), TEXT("OptionalBulkData"), TEXT("MemoryMappedBulkData"), TEXT("ScriptObjects"), TEXT("ContainerHeader"), TEXT("ExternalFile"), TEXT("ShaderCodeLibrary"), TEXT("ShaderCode"), TEXT("PackageStoreEntry"), TEXT("DerivedData"), TEXT("EditorDerivedData"), TEXT("PackageResource"), };
30 Операция — static_assert(UE_ARRAY_COUNT(Strings) == (SIZE_T)EIoChunkType::MAX);
32 Объявляет — const uint8 Index = (uint8)Type;
33 Если (Index < UE_ARRAY_COUNT(Strings))
35   Возвращает Strings[Index]
37 Иначе
39   Возвращает Strings[0]
```

<a id="sym-1194060"></a>

## LexToString

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 43 · function

```
FString LexToString(const FIoChunkId & Id)
```

AST · строки 43–48

```
45 Объявляет — FString Output;
46 Вызывает Id.ToString(Output)
47 Возвращает Output
```

<a id="sym-1194061"></a>

## FIoChunkId::ToString

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 50 · function

```
void FIoChunkId::ToString(FString & Output) const
```

AST · строки 50–57

```
52 Вызывает Output.Reset()
53 Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Output.GetCharArray();
54 Вызывает CharArray.AddUninitialized(sizeof(FIoChunkId) * 2 + 1)
55 Вызывает UE::String::BytesToHexLower(Id, CharArray.GetData())
56 Записывает в CharArray.Last() значение TCHAR('\0')
```

<a id="sym-1194062"></a>

## FIoChunkId::FromHex

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 59 · function

```
FIoChunkId FIoChunkId::FromHex(FStringView Hex)
```

AST · строки 59–69

```
61 Если (Hex.Len() == sizeof(FIoChunkId) * 2)
63   Объявляет — FIoChunkId ChunkId;
64   Вызывает UE::String::HexToBytes(Hex, ChunkId.Id)
65   Возвращает ChunkId
68 Возвращает InvalidChunkId
```

<a id="sym-1194063"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 71 · function

```
FArchive & operator <<(FArchive & Ar,FIoChunkId & ChunkId)
```

Границы Ctags · строки 71–75

```
73 Вызывает Ar.Serialize(&ChunkId.Id, sizeof FIoChunkId::Id)
74 Возвращает Ar
```

<a id="sym-1194064"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 77 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FIoChunkId & ChunkId)
```

Границы Ctags · строки 77–81

```
79 Вызывает Writer.AddObjectId(FCbObjectId(MakeMemoryView(&ChunkId.Id, sizeof FIoChunkId::Id)))
80 Возвращает Writer
```

<a id="sym-1194065"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 83 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FIoChunkId & OutChunkId)
```

AST · строки 83–88

```
85 Объявляет — FCbObjectId ObjectId = Field.AsObjectId();
86 Вызывает OutChunkId.Set(ObjectId.GetView())
87 Возвращает !Field.HasError()
```

<a id="sym-1194066"></a>

## CreatePackageDataChunkId

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 90 · function

```
FIoChunkId CreatePackageDataChunkId(const FPackageId & PackageId)
```

AST · строки 90–93

```
92 Возвращает CreateIoChunkId(PackageId.Value(), 0, EIoChunkType::ExportBundleData)
```

<a id="sym-1194067"></a>

## CreateExternalFileChunkId

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 95 · function

```
FIoChunkId CreateExternalFileChunkId(const FStringView Filename)
```

AST · строки 95–123

```
97 Вызывает check(Filename.Len() > 0)
99 Объявляет — TArray<TCHAR, TInlineAllocator<FName::StringBufferSize>> Buffer;
100 Вызывает Buffer.SetNum(Filename.Len())
102 Цикл — for (int32 Idx = 0, Len = Filename.Len(); Idx < Len; Idx++)
104   Объявляет — TCHAR Char = TChar<TCHAR>::ToLower(Filename[Idx]);
105   Если (Char == TEXT('\\'))
107     Записывает в Char значение TEXT('/')
110   Записывает в Buffer[Idx] значение Char
113 Объявляет — const FBlake3Hash Hash = FBlake3::HashBuffer(FMemoryView(Buffer.GetData(), Buffer.Num() * Buffer.GetTypeSize()));
115 Объявляет — uint8 Id[12] = {0};
116 Вызывает FMemory::Memcpy(Id, Hash.GetBytes(), 11)
117 Записывает в Id[11] значение uint8(EIoChunkType::ExternalFile)
119 Объявляет — FIoChunkId ChunkId;
120 Вызывает ChunkId.Set(Id, sizeof(Id))
122 Возвращает ChunkId
```

<a id="sym-1194068"></a>

## CreateContainerHeaderChunkId

Source/Runtime/Core/Private/IO/IoChunkId.cpp, строка 125 · function

```
FIoChunkId CreateContainerHeaderChunkId(const FIoContainerId & ContainerId)
```

AST · строки 125–128

```
127 Возвращает CreateIoChunkId(ContainerId.Value(), 0, EIoChunkType::ContainerHeader)
```

<a id="sym-1194069"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerHeader.cpp, строка 6 · function

```
FArchive & operator <<(FArchive & Ar,FIoContainerHeaderPackageRedirect & Redirect)
```

Границы Ctags · строки 6–13

```
8 Операция — Ar << Redirect.SourcePackageId
9 Операция — Ar << Redirect.TargetPackageId
10 Операция — Ar << Redirect.SourcePackageName
12 Возвращает Ar
```

<a id="sym-1194070"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerHeader.cpp, строка 15 · function

```
FArchive & operator <<(FArchive & Ar,FIoContainerHeaderLocalizedPackage & LocalizedPackage)
```

Границы Ctags · строки 15–21

```
17 Операция — Ar << LocalizedPackage.SourcePackageId
18 Операция — Ar << LocalizedPackage.SourcePackageName
20 Возвращает Ar
```

<a id="sym-1194071"></a>

## FIoContainerHeaderSoftPackageReferences::Empty

Source/Runtime/Core/Private/IO/IoContainerHeader.cpp, строка 23 · function

```
void FIoContainerHeaderSoftPackageReferences::Empty()
```

AST · строки 23–28

```
25 Вызывает PackageIds.Empty()
26 Вызывает PackageIndices.Empty()
27 Записывает в bContainsSoftPackageReferences значение false
```

<a id="sym-1194072"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerHeader.cpp, строка 30 · function

```
FArchive & operator <<(FArchive & Ar,FIoContainerHeaderSoftPackageReferences & SoftPackageReferences)
```

Границы Ctags · строки 30–40

```
32 Операция — Ar << SoftPackageReferences.bContainsSoftPackageReferences
33 Если (SoftPackageReferences.bContainsSoftPackageReferences)
35   Операция — Ar << SoftPackageReferences.PackageIds
36   Операция — Ar << SoftPackageReferences.PackageIndices
37   Записывает в SoftPackageReferences.bLoadedSoftPackageReferences значение true
39 Возвращает Ar
```

<a id="sym-1194073"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerHeader.cpp, строка 42 · function

```
FArchive & operator <<(FArchive & Ar,FIoContainerHeaderSerialInfo & SerialInfo)
```

Границы Ctags · строки 42–47

```
44 Операция — Ar << SerialInfo.Offset
45 Операция — Ar << SerialInfo.Size
46 Возвращает Ar
```

<a id="sym-1194074"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerHeader.cpp, строка 49 · function

```
FArchive & operator <<(FArchive & Ar,FIoContainerHeader & ContainerHeader)
```

Границы Ctags · строки 49–118

```
51 Объявляет — uint32 Signature = FIoContainerHeader::Signature;
52 Операция — Ar << Signature
53 Если (Ar.IsLoading() && Signature != FIoContainerHeader::Signature)
55   Вызывает Ar.SetError()
56   Возвращает Ar
58 Объявляет — EIoContainerHeaderVersion Version = EIoContainerHeaderVersion::Latest;
59 Операция — Ar << Version
60 Если (Ar.IsLoading() && Version < EIoContainerHeaderVersion::NoExportInfo)
63   Вызывает Ar.SetError()
64   Возвращает Ar
66 Операция — Ar << ContainerHeader.ContainerId
67 Операция — Ar << ContainerHeader.PackageIds
68 Операция — Ar << ContainerHeader.StoreEntries
69 Операция — Ar << ContainerHeader.OptionalSegmentPackageIds
70 Операция — Ar << ContainerHeader.OptionalSegmentStoreEntries
71 Если (Ar.IsLoading())
73   Записывает в ContainerHeader.RedirectsNameMap значение LoadNameBatch(Ar)
75 Иначе
77   Ветка препроцессора — #if ALLOW_NAME_BATCH_SAVING
78     Вызывает SaveNameBatch(ContainerHeader.RedirectsNameMap, Ar)
79     Ветка препроцессора — #else
80       Вызывает check(false)
83 Операция — Ar << ContainerHeader.LocalizedPackages
84 Операция — Ar << ContainerHeader.PackageRedirects
86 Если (Version == EIoContainerHeaderVersion::SoftPackageReferences)
88   Операция — Ar << ContainerHeader.SoftPackageReferences
90 Иначе
90   Если (Version >= EIoContainerHeaderVersion::SoftPackageReferencesOffset)
92     Объявляет — const int64 SerialInfoOffset = Ar.Tell();
93     Операция — Ar << ContainerHeader.SoftPackageReferencesSerialInfo
94     Если (Ar.IsLoading())
96       Если (ContainerHeader.SoftPackageReferencesSerialInfo.Size > 0)
98         Объявляет — const int64 EndPos = Ar.Tell() + ContainerHeader.SoftPackageReferencesSerialInfo.Size;
99         Если (EndPos > Ar.TotalSize())
101           Вызывает Ar.SetError()
102           Возвращает Ar
104         Вызывает Ar.Seek(EndPos)
107     Иначе
109       Записывает в ContainerHeader.SoftPackageReferencesSerialInfo.Offset значение Ar.Tell()
110       Операция — Ar << ContainerHeader.SoftPackageReferences
111       Записывает в ContainerHeader.SoftPackageReferencesSerialInfo.Size значение Ar.Tell() - ContainerHeader.SoftPackageReferencesSerialInfo.Offset
112       Объявляет — FArchive::FScopeSeekTo _(Ar, SerialInfoOffset);
113       Операция — Ar << ContainerHeader.SoftPackageReferencesSerialInfo
117 Возвращает Ar
```

<a id="sym-1194075"></a>

## FIoContainerId::FromName

Source/Runtime/Core/Private/IO/IoContainerId.cpp, строка 13 · function

```
FIoContainerId FIoContainerId::FromName(const FName & Name)
```

AST · строки 13–24

```
15 Объявляет — TCHAR NameStr[FName::StringBufferSize];
16 Объявляет — uint32 NameLen = Name.ToString(NameStr);
17 Цикл — for (uint32 I = 0; I < NameLen; ++I)
19   Записывает в NameStr[I] значение TChar<TCHAR>::ToLower(NameStr[I])
21 Объявляет — uint64 Hash = CityHash64(reinterpret_cast<const char*>(NameStr), NameLen * sizeof(TCHAR));
22 Вызывает checkf(Hash != InvalidId, TEXT("Container name hash collision \"%s\" and InvalidId"), NameStr)
23 Возвращает FIoContainerId(Hash)
```

<a id="sym-1194076"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerId.cpp, строка 26 · function

```
FArchive & operator <<(FArchive & Ar,FIoContainerId & ContainerId)
```

Границы Ctags · строки 26–31

```
28 Операция — Ar << ContainerId.Id
30 Возвращает Ar
```

<a id="sym-1194077"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerId.cpp, строка 33 · function

```
void operator <<(FStructuredArchiveSlot Slot,FIoContainerId & ContainerId)
```

AST · строки 33–36

```
35 Операция — Slot << ContainerId.Id
```

<a id="sym-1194078"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerId.cpp, строка 38 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FIoContainerId & ContainerId)
```

Границы Ctags · строки 38–42

```
40 Операция — Writer << ContainerId.Id
41 Возвращает Writer
```

<a id="sym-1194079"></a>

## LexToString

Source/Runtime/Core/Private/IO/IoContainerId.cpp, строка 44 · function

```
FString LexToString(const FIoContainerId & ContainerId)
```

AST · строки 44–47

```
46 Возвращает FString::Printf(TEXT("%llx"), ContainerId.Id)
```

<a id="sym-1194080"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Private/IO/IoContainerId.cpp, строка 49 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FIoContainerId & OutContainerId)
```

AST · строки 49–58

```
51 Если (Field.IsInteger())
53   Записывает в OutContainerId.Id значение Field.AsUInt64()
54   Возвращает true
57 Возвращает false
```

<a id="sym-1194081"></a>

## IoContainerMeta::IsValid

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 17 · function

```
bool IoContainerMeta::IsValid(uint32 Index)
```

AST · строки 17–20

```
19 Возвращает Index != ~uint32(0)
```

<a id="sym-1194082"></a>

## IoContainerMeta::GetNextDirectoryName

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 22 · function

```
FStringView IoContainerMeta::GetNextDirectoryName(const FStringView & Path)
```

AST · строки 22–31

```
24 Объявляет — int32 SeparatorIndex = INDEX_NONE;
25 Если (Path.FindChar(TEXT('/'), SeparatorIndex))
27   Возвращает Path.Left(SeparatorIndex)
30 Возвращает FStringView()
```

<a id="sym-1194083"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 36 · function

```
FArchive & operator <<(FArchive & Ar,FIoMetaDirectoryIndexEntry & Entry)
```

Границы Ctags · строки 36–45

```
38 Операция — Ar << Entry.Name
39 Операция — Ar << Entry.ParentEntry
40 Операция — Ar << Entry.FirstChildEntry
41 Операция — Ar << Entry.NextSiblingEntry
42 Операция — Ar << Entry.FirstFileEntry
44 Возвращает Ar
```

<a id="sym-1194084"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 48 · function

```
FArchive & operator <<(FArchive & Ar,FIoMetaFileIndexEntry & Entry)
```

Границы Ctags · строки 48–56

```
50 Операция — Ar << Entry.Name
51 Операция — Ar << Entry.ContainerName
52 Операция — Ar << Entry.DirectoryEntry
53 Операция — Ar << Entry.NextFileEntry
55 Возвращает Ar
```

<a id="sym-1194085"></a>

## FIoContainerMetaHeader::IsValid

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 59 · function

```
bool FIoContainerMetaHeader::IsValid() const
```

AST · строки 59–67

```
61 Если (FMemory::Memcmp(Magic, MagicSequence, sizeof(MagicSequence)) != 0)
63   Возвращает false
66 Возвращает static_cast<EVersion>(Version) != EVersion::Invalid
```

<a id="sym-1194086"></a>

## FIoContainerMetaReader::~FIoContainerMetaReader

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 72 · function

```
FIoContainerMetaReader::~FIoContainerMetaReader()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1194087"></a>

## FIoContainerMetaReader::GetFilename

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 76 · function

```
FUtf8StringView FIoContainerMetaReader::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

AST · строки 76–89

```
78 Если (int32 Index = Algo::LowerBound(View.ChunkIds, ChunkId); Index < View.ChunkIds.Num())
80   Если (View.ChunkIds[Index] == ChunkId)
82     Объявляет — const uint32 File = View.FileEntryIndices[Index];
83     Возвращает GetFilename(File, OutFilename, OutContainerName)
87 Вызывает OutFilename.Reset()
88 Возвращает OutContainerName = FUtf8StringView()
```

<a id="sym-1194088"></a>

## FIoContainerMetaReader::Iterate

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 91 · function

```
void FIoContainerMetaReader::Iterate(FIoContainerMetaVisistor && Visitor)
```

AST · строки 91–105

```
93 Объявляет — TUtf8StringBuilder<2048> Sb;
94 Перебор — for (int32 Idx = 0; const FIoChunkId& ChunkId : View.ChunkIds)
96   Объявляет — const uint32 File = View.FileEntryIndices[Idx++];
97   Объявляет — FUtf8StringView ContainerName;
98   Объявляет — FUtf8StringView Filename = GetFilename(File, Sb, ContainerName);
100   Если (Visitor(ChunkId, ContainerName, Filename) == false)
102     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1194089"></a>

## FIoContainerMetaReader::Load

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 107 · function

```
TIoStatusOr<FIoContainerMetaReader> FIoContainerMetaReader::Load(const FString & FilePath,bool bEnableMemoryMapping)
```

AST · строки 107–159

```
109 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
111 Объявляет — const int64 FileSize = Ipf.FileSize(*FilePath);
112 Если (FileSize < int64(sizeof(FIoContainerMetaHeader)) || FileSize >= MAX_int32)
114   Возвращает FIoStatus(EIoErrorCode::FileNotOpen)
117 Если (FPlatformProperties::SupportsMemoryMappedFiles() && bEnableMemoryMapping)
119   Объявляет — FOpenMappedResult OpenResult = Ipf.OpenMappedEx(*FilePath);
120   Если (OpenResult.HasError() == false)
122     Объявляет — FMappedFileStorage FileStorage;
123     Записывает в FileStorage.MappedFile значение OpenResult.StealValue()
124     Записывает в FileStorage.MappedRegion значение TUniquePtr<IMappedFileRegion>(FileStorage.MappedFile->MapRegion())
126     Объявляет — FIoContainerMetaResourceView View = FIoContainerMetaResourceView::MakeView( FMemoryView(FileStorage.MappedRegion->GetMappedPtr(), FileStorage.MappedRegion->GetMappedSize()));
129     Если (View.IsValid())
131       Возвращает FIoContainerMetaReader(MoveTemp(FileStorage), View)
136 Объявляет — TUniquePtr<IFileHandle> FileHandle(Ipf.OpenRead(*FilePath));
137 Если (FileHandle.IsValid() == false)
139   Возвращает FIoStatus(EIoErrorCode::FileOpenFailed)
142 Объявляет — FMemoryStorage MemoryStorage;
143 Вызывает MemoryStorage.Buffer.SetNumUninitialized(int32(FileSize))
145 Если (FileHandle->Read(MemoryStorage.Buffer.GetData(), FileSize) == false)
147   Возвращает FIoStatus(EIoErrorCode::ReadError)
150 Объявляет — FIoContainerMetaResourceView View = FIoContainerMetaResourceView::MakeView( FMemoryView(MemoryStorage.Buffer.GetData(), MemoryStorage.Buffer.Num()));
153 Если (View.IsValid() == false)
155   Возвращает FIoStatus(EIoErrorCode::FileCorrupt)
158 Возвращает FIoContainerMetaReader(MoveTemp(MemoryStorage), View)
```

<a id="sym-1194090"></a>

## FIoContainerMetaReader::GetFilename

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 161 · function

```
FUtf8StringView FIoContainerMetaReader::GetFilename(uint32 File,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

AST · строки 161–196

```
163 Вызывает check(File != ~uint32(0))
165 Вызывает OutFilename.Reset()
167 Объявляет — const FIoMetaFileIndexEntry& FileEntry = View.FileEntries[File];
168 Объявляет — uint32 Directory = FileEntry.DirectoryEntry;
169 Объявляет — TArray<uint32, TInlineAllocator<32>> Segments;
171 Вызывает check(FileEntry.Name != ~uint32(0))
172 Вызывает check(Directory != ~uint32(0))
173 Вызывает Segments.Add(FileEntry.Name)
175 Цикл с условием — while (Directory != ~uint32(0) && Directory != 0)
177   Объявляет — const FIoMetaDirectoryIndexEntry& DirectoryEntry = View.DirectoryEntries[Directory];
178   Вызывает check(DirectoryEntry.Name != ~uint32(0))
179   Вызывает Segments.Add(DirectoryEntry.Name)
180   Записывает в Directory значение DirectoryEntry.ParentEntry
183 Цикл — for (int32 Seg = Segments.Num() - 1; Seg >= 0; --Seg)
185   Объявляет — FUtf8StringView String = View.GetString(Segments[Seg]);
187   Операция — OutFilename << FString(String)
188   Если (Seg > 0)
190     Операция — OutFilename << TEXT("/")
194 Записывает в OutContainerName значение View.GetString(FileEntry.ContainerName)
195 Возвращает OutFilename.ToView()
```

<a id="sym-1194091"></a>

## FIoContainerMetaWriter::FIoContainerMetaWriter

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 199 · function

```
FIoContainerMetaWriter::FIoContainerMetaWriter()
```

Передаёт управление DirectoryEntries.AddDefaulted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–203

```
202 Вызывает DirectoryEntries.AddDefaulted()
```

<a id="sym-1194092"></a>

## FIoContainerMetaWriter::AddFile

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 205 · function

```
void FIoContainerMetaWriter::AddFile(FStringView ContainerName,const FIoChunkId & ChunkId,FStringView Filename)
```

AST · строки 205–220

```
207 Объявляет — UE::TUniqueLock Lock(Mutex);
210 Если (ChunkIdToFileEntry.Contains(ChunkId) || ChunkId.GetChunkType() != EIoChunkType::ExportBundleData)
212   Завершает вызов без значения
215 Объявляет — FStringView CleanFilename = FPathViews::GetCleanFilename(Filename);
216 Объявляет — const uint32 Directory = CreateDirectoryTree(Filename);
217 Объявляет — const uint32 FileEntry = AddFile(CleanFilename, ContainerName, Directory);
219 Вызывает ChunkIdToFileEntry.Add(ChunkId, FileEntry)
```

<a id="sym-1194093"></a>

## FIoContainerMetaWriter::Save

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 222 · function

```
void FIoContainerMetaWriter::Save(FArchive & Ar)
```

AST · строки 222–281

```
224 Объявляет — UE::TUniqueLock Lock(Mutex);
226 Вызывает check(ChunkIdToFileEntry.Num() == FileEntries.Num())
228 Объявляет — TArray<FIoChunkId> ChunkIds;
229 Объявляет — TArray<uint32> FileEntryIndices;
231 Вызывает ChunkIdToFileEntry.GetKeys(ChunkIds)
232 Вызывает ChunkIds.Sort()
233 Вызывает FileEntryIndices.Reserve(ChunkIds.Num())
235 Перебор — for (const FIoChunkId& ChunkId : ChunkIds)
237   Вызывает FileEntryIndices.Add(ChunkIdToFileEntry.FindRef(ChunkId))
240 Вызывает check(ChunkIds.Num() == FileEntryIndices.Num())
241 Вызывает check(FileEntryIndices.Num() == FileEntries.Num())
243 Объявляет — FIoContainerMetaHeader Header;
244 Записывает в Header.Version значение static_cast<uint32>(FIoContainerMetaHeader::EVersion::Latest)
245 Записывает в Header.FileCount значение ChunkIds.Num()
246 Записывает в Header.DirectoryCount значение DirectoryEntries.Num()
247 Записывает в Header.StringCount значение Strings.Num()
248 Вызывает FMemory::Memcpy(Header.Magic, FIoContainerMetaHeader::MagicSequence, sizeof(FIoContainerMetaHeader::MagicSequence))
250 Вызывает Ar.Serialize(&Header, sizeof(FIoContainerMetaHeader))
251 Вызывает Ar.Serialize(ChunkIds.GetData(), ChunkIds.GetTypeSize() * ChunkIds.Num())
252 Вызывает Ar.Serialize(FileEntryIndices.GetData(), FileEntryIndices.GetTypeSize() * FileEntryIndices.Num())
253 Вызывает Ar.Serialize(FileEntries.GetData(), FileEntries.GetTypeSize() * FileEntries.Num())
254 Вызывает Ar.Serialize(DirectoryEntries.GetData(), DirectoryEntries.GetTypeSize() * DirectoryEntries.Num())
257 Объявляет — FLargeMemoryWriter StringTableEntryAr;
258 Объявляет — FLargeMemoryWriter StringsAr;
260 Перебор — for (const FUtf8String& String : Strings)
262   Объявляет — uint32 Offset = static_cast<uint32>(StringsAr.Tell());
263   Объявляет — uint32 Len = String.Len();
265   Операция — StringTableEntryAr << Offset
266   Операция — StringTableEntryAr << Len
268   Вызывает StringsAr.Serialize((void*)*String, sizeof(UTF8CHAR) * String.Len())
271 Вызывает Ar.Serialize(StringTableEntryAr.GetData(), StringTableEntryAr.TotalSize())
272 Вызывает Ar.Serialize(StringsAr.GetData(), StringsAr.TotalSize())
275 Вызывает StringToIndex.Empty()
276 Вызывает ChunkIdToFileEntry.Empty()
277 Вызывает Strings.Empty()
278 Записывает в DirectoryEntries значение TArray<FIoMetaDirectoryIndexEntry>()
279 Вызывает DirectoryEntries.AddDefaulted()
280 Записывает в FileEntries значение TArray<FIoMetaFileIndexEntry>()
```

<a id="sym-1194094"></a>

## FIoContainerMetaWriter::Save

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 283 · function

```
int64 FIoContainerMetaWriter::Save(const FString & FilePath)
```

AST · строки 283–295

```
285 Если (TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*FilePath)); Ar.IsValid())
287   Вызывает Save(*Ar)
288   Если (int64 FileSize = Ar->TotalSize(); Ar->Close())
290     Возвращает FileSize
294 Возвращает -1
```

<a id="sym-1194095"></a>

## FIoContainerMetaWriter::GetDirectory

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 297 · function

```
uint32 FIoContainerMetaWriter::GetDirectory(uint32 DirectoryName,uint32 Parent)
```

AST · строки 297–312

```
299 Вызывает check(DirectoryEntries.IsValidIndex(int32(Parent)))
300 Объявляет — uint32 Directory = DirectoryEntries[Parent].FirstChildEntry;
301 Цикл с условием — while (IoContainerMeta::IsValid(Directory))
303   Объявляет — const FIoMetaDirectoryIndexEntry& Entry = DirectoryEntries[Directory];
304   Если (Entry.Name == DirectoryName)
306     Возвращает Directory
308   Записывает в Directory значение Entry.NextSiblingEntry
311 Возвращает ~uint32(0)
```

<a id="sym-1194096"></a>

## FIoContainerMetaWriter::CreateDirectory

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 314 · function

```
uint32 FIoContainerMetaWriter::CreateDirectory(FStringView DirectoryName,uint32 Parent)
```

AST · строки 314–334

```
316 Вызывает check(DirectoryEntries.IsValidIndex(int32(Parent)))
318 Объявляет — uint32 Name = GetNameIndex(DirectoryName);
319 Объявляет — uint32 Directory = GetDirectory(Name, Parent);
321 Если (IoContainerMeta::IsValid(Directory))
323   Возвращает Directory
326 Записывает в Directory значение DirectoryEntries.Num()
327 Объявляет — FIoMetaDirectoryIndexEntry& NewEntry = DirectoryEntries.AddDefaulted_GetRef();
328 Записывает в NewEntry.Name значение Name
329 Записывает в NewEntry.ParentEntry значение Parent
330 Записывает в NewEntry.NextSiblingEntry значение DirectoryEntries[Parent].FirstChildEntry
331 Записывает в DirectoryEntries[Parent].FirstChildEntry значение Directory
333 Возвращает Directory
```

<a id="sym-1194097"></a>

## FIoContainerMetaWriter::CreateDirectoryTree

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 336 · function

```
uint32 FIoContainerMetaWriter::CreateDirectoryTree(FStringView Path)
```

AST · строки 336–351

```
338 Объявляет — using namespace IoContainerMeta;
340 Объявляет — uint32 Directory = 0;
341 Объявляет — FStringView DirectoryName = GetNextDirectoryName(Path);
343 Цикл с условием — while (DirectoryName.IsEmpty() == false)
345   Записывает в Directory значение CreateDirectory(DirectoryName, Directory)
346   Вызывает Path.RightChopInline(DirectoryName.Len() + 1)
347   Записывает в DirectoryName значение GetNextDirectoryName(Path)
350 Возвращает Directory
```

<a id="sym-1194098"></a>

## FIoContainerMetaWriter::AddFile

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 353 · function

```
uint32 FIoContainerMetaWriter::AddFile(FStringView FileName,FStringView ContainerName,uint32 Directory)
```

AST · строки 353–368

```
355 Вызывает check(Directory != ~uint32(0))
357 Объявляет — const uint32 File = FileEntries.Num();
358 Объявляет — FIoMetaFileIndexEntry& FileEntry = FileEntries.AddDefaulted_GetRef();
359 Записывает в FileEntry.Name значение GetNameIndex(FileName)
360 Записывает в FileEntry.ContainerName значение GetNameIndex(ContainerName)
361 Записывает в FileEntry.DirectoryEntry значение Directory
363 Объявляет — FIoMetaDirectoryIndexEntry& DirectoryEntry = DirectoryEntries[Directory];
364 Записывает в FileEntry.NextFileEntry значение DirectoryEntry.FirstFileEntry
365 Записывает в DirectoryEntry.FirstFileEntry значение File
367 Возвращает File
```

<a id="sym-1194099"></a>

## FIoContainerMetaWriter::GetNameIndex

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 370 · function

```
uint32 FIoContainerMetaWriter::GetNameIndex(const FStringView & String)
```

AST · строки 370–383

```
372 Объявляет — FUtf8String StringEntry(String);
373 Если (const uint32* Index = StringToIndex.Find(StringEntry))
375   Возвращает *Index
377 Иначе
379   Объявляет — const uint32 NewIndex = Strings.AddElement(MoveTemp(StringEntry));
380   Вызывает StringToIndex.Add(Strings[NewIndex], NewIndex)
381   Возвращает NewIndex
```

<a id="sym-1194100"></a>

## FIoContainerMetaResourceView::MakeView

Source/Runtime/Core/Private/IO/IoContainerMeta.cpp, строка 385 · function

```
FIoContainerMetaResourceView FIoContainerMetaResourceView::MakeView(FMemoryView Memory)
```

AST · строки 385–417

```
387 Если (Memory.GetSize() < sizeof(FIoContainerMetaHeader))
389   Возвращает FIoContainerMetaResourceView()
392 Объявляет — FIoContainerMetaResourceView View;
393 Записывает в View.Header значение reinterpret_cast<const FIoContainerMetaHeader*>(Memory.GetData())
395 Если (View.Header->IsValid() == false)
397   Возвращает View
399 Вызывает Memory.RightChopInline(sizeof(FIoContainerMetaHeader))
401 Записывает в View.ChunkIds значение MakeConstArrayView(reinterpret_cast<const FIoChunkId*>(Memory.GetData()), View.Header->FileCount)
402 Вызывает Memory.RightChopInline(View.ChunkIds.GetTypeSize() * View.ChunkIds.Num())
404 Записывает в View.FileEntryIndices значение MakeConstArrayView(reinterpret_cast<const uint32*>(Memory.GetData()), View.Header->FileCount)
405 Вызывает Memory.RightChopInline(View.FileEntryIndices.GetTypeSize() * View.FileEntryIndices.Num())
407 Записывает в View.FileEntries значение MakeConstArrayView(reinterpret_cast<const FIoMetaFileIndexEntry*>(Memory.GetData()), View.Header->FileCount)
408 Вызывает Memory.RightChopInline(View.FileEntries.GetTypeSize() * View.FileEntries.Num())
410 Записывает в View.DirectoryEntries значение MakeConstArrayView(reinterpret_cast<const FIoMetaDirectoryIndexEntry*>(Memory.GetData()), View.Header->DirectoryCount)
411 Вызывает Memory.RightChopInline(View.DirectoryEntries.GetTypeSize() * View.DirectoryEntries.Num())
413 Записывает в View.StringTableEntries значение MakeConstArrayView(reinterpret_cast<const FIoMetaStringTableEntry*>(Memory.GetData()), View.Header->StringCount)
414 Записывает в View.StringTable значение Memory.RightChop(View.StringTableEntries.GetTypeSize() * View.StringTableEntries.Num())
416 Возвращает View
```

<a id="sym-1194101"></a>

## IoDirectoryIndexUtils::GetLongestPath

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 24 · function

```
FString IoDirectoryIndexUtils::GetLongestPath(const TArray<FStringView> & Filenames)
```

AST · строки 24–46

```
26 Объявляет — FString LongestPath;
27 Объявляет — int32 MaxNumDirectories = 0;
29 Перебор — for (const FStringView& Filename : Filenames)
31   Объявляет — int32 NumDirectories = 0;
32   Цикл — for (int32 Index = 0; Index < Filename.Len(); Index++)
34     Если (Filename[Index] == '/')
36       Операция — NumDirectories++
39   Если (NumDirectories > MaxNumDirectories)
41     Записывает в LongestPath значение Filename
42     Записывает в MaxNumDirectories значение NumDirectories
45 Возвращает FPaths::GetPath(LongestPath) + TEXT("/")
```

<a id="sym-1194102"></a>

## IoDirectoryIndexUtils::GetCommonRootPath

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 49 · function

```
FString IoDirectoryIndexUtils::GetCommonRootPath(const TArray<FStringView> & Filenames)
```

AST · строки 49–79

```
51 Объявляет — FString Root = GetLongestPath(Filenames);
52 Перебор — for (const FStringView& Filename : Filenames)
54   Объявляет — FString Path = FPaths::GetPath(FString(Filename)) + TEXT("/");
55   Объявляет — int32 CommonSeparatorIndex = -1;
56   Объявляет — int32 SeparatorIndex = Path.Find(TEXT("/"), ESearchCase::CaseSensitive);
57   Цикл с условием — while (SeparatorIndex >= 0)
59     Если (FCString::Strnicmp(*Root, *Path, SeparatorIndex + 1) != 0)
61       Выходит из ближайшего цикла или switch — break;
63     Записывает в CommonSeparatorIndex значение SeparatorIndex
64     Если (CommonSeparatorIndex + 1 < Path.Len())
66       Записывает в SeparatorIndex значение Path.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, CommonSeparatorIndex + 1)
68     Иначе
70       Выходит из ближайшего цикла или switch — break;
73   Если ((CommonSeparatorIndex + 1) < Root.Len())
75     Вызывает Root.MidInline(0, CommonSeparatorIndex + 1, EAllowShrinking::No)
78 Возвращает Root
```

<a id="sym-1194103"></a>

## IoDirectoryIndexUtils::SplitPathInline

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 82 · function

```
bool IoDirectoryIndexUtils::SplitPathInline(FStringView & InOutPath,FStringView & OutFilename)
```

AST · строки 82–130

```
86 Если (InOutPath.Len() == 0)
88   Вызывает check(false)
89   Возвращает false
91 Иначе
91   Если (InOutPath.Len() == 1)
93     Если (InOutPath[0] == TEXT('/'))
96       Записывает в OutFilename значение FStringView()
97       Возвращает false
99     Иначе
102       Записывает в OutFilename значение TEXT("/")
103       Вызывает Swap(OutFilename, InOutPath)
104       Возвращает true
107   Иначе
109     Если (InOutPath[InOutPath.Len() - 1] == TEXT('/'))
112       Вызывает InOutPath.LeftChopInline(1)
115     Объявляет — int32 Offset = 0;
116     Если (InOutPath.FindLastChar(TEXT('/'), Offset))
118       Объявляет — int32 FilenameStart = Offset + 1;
119       Записывает в OutFilename значение InOutPath.Mid(FilenameStart)
120       Вызывает InOutPath.LeftInline(FilenameStart)
122     Иначе
125       Записывает в OutFilename значение TEXT("/")
126       Вызывает Swap(OutFilename, InOutPath)
128     Возвращает true
```

<a id="sym-1194104"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 134 · function

```
FArchive & operator <<(FArchive & Ar,FIoDirectoryIndexEntry & Entry)
```

Границы Ctags · строки 134–142

```
136 Операция — Ar << Entry.Name
137 Операция — Ar << Entry.FirstChildEntry
138 Операция — Ar << Entry.NextSiblingEntry
139 Операция — Ar << Entry.FirstFileEntry
141 Возвращает Ar
```

<a id="sym-1194105"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 144 · function

```
FArchive & operator <<(FArchive & Ar,FIoFileIndexEntry & Entry)
```

Границы Ctags · строки 144–151

```
146 Операция — Ar << Entry.Name
147 Операция — Ar << Entry.NextFileEntry
148 Операция — Ar << Entry.UserData
150 Возвращает Ar
```

<a id="sym-1194106"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 153 · function

```
FArchive & operator <<(FArchive & Ar,FIoDirectoryIndexResource & DirectoryIndex)
```

Границы Ctags · строки 153–161

```
155 Операция — Ar << DirectoryIndex.MountPoint
156 Операция — Ar << DirectoryIndex.DirectoryEntries
157 Операция — Ar << DirectoryIndex.FileEntries
158 Операция — Ar << DirectoryIndex.StringTable
160 Возвращает Ar
```

<a id="sym-1194107"></a>

## GetNextDirectoryName

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 163 · function

```
FStringView GetNextDirectoryName(const FStringView & Path)
```

AST · строки 163–172

```
165 Объявляет — int32 SeparatorIndex = INDEX_NONE;
166 Если (Path.FindChar(TEXT('/'), SeparatorIndex))
168   Возвращает Path.Left(SeparatorIndex)
171 Возвращает FStringView()
```

<a id="sym-1194108"></a>

## FIoDirectoryIndexWriter::FIoDirectoryIndexWriter

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 174 · function

```
FIoDirectoryIndexWriter::FIoDirectoryIndexWriter()
```

Передаёт управление DirectoryEntries.AddDefaulted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–178

```
177 Вызывает DirectoryEntries.AddDefaulted()
```

<a id="sym-1194109"></a>

## FIoDirectoryIndexWriter::SetMountPoint

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 180 · function

```
void FIoDirectoryIndexWriter::SetMountPoint(FString InMountPoint)
```

AST · строки 180–183

```
182 Записывает в MountPoint значение MoveTemp(InMountPoint)
```

<a id="sym-1194110"></a>

## FIoDirectoryIndexWriter::AddFile

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 185 · function

```
uint32 FIoDirectoryIndexWriter::AddFile(const FStringView & InFileName)
```

AST · строки 185–206

```
187 Объявляет — uint32 Directory = 0;
189 Объявляет — FStringView RelativePathFromMount = InFileName.Mid(MountPoint.Len());
190 Объявляет — FStringView RelativeDirectoryFromMount = RelativePathFromMount;
191 Объявляет — FStringView CleanFileName;
192 Вызывает IoDirectoryIndexUtils::SplitPathInline(RelativeDirectoryFromMount, CleanFileName)
194 Объявляет — FStringView Path = RelativeDirectoryFromMount;
195 Объявляет — FStringView DirectoryName = GetNextDirectoryName(Path);
196 Цикл с условием — while (!DirectoryName.IsEmpty())
198   Записывает в Directory значение CreateDirectory(DirectoryName, Directory)
199   Вызывает Path.RightChopInline(DirectoryName.Len() + 1)
200   Записывает в DirectoryName значение GetNextDirectoryName(Path)
203 Вызывает check(Directory != ~uint32(0))
205 Возвращает AddFile(CleanFileName, Directory)
```

<a id="sym-1194111"></a>

## FIoDirectoryIndexWriter::SetFileUserData

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 208 · function

```
void FIoDirectoryIndexWriter::SetFileUserData(uint32 InFileEntryIndex,uint32 InUserData)
```

AST · строки 208–213

```
210 Вызывает check(InFileEntryIndex != ~uint32(0))
212 Записывает в FileEntries[InFileEntryIndex].UserData значение InUserData
```

<a id="sym-1194112"></a>

## FIoDirectoryIndexWriter::Flush

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 215 · function

```
void FIoDirectoryIndexWriter::Flush(TArray<uint8> & OutBuffer,FAES::FAESKey EncryptionKey)
```

AST · строки 215–254

```
217 Объявляет — TArray<FString> StringTable;
218 Вызывает StringTable.Reserve(Strings.Num())
219 Перебор — for (FString& String : Strings)
221   Вызывает StringTable.Emplace(MoveTemp(String))
223 Вызывает Strings.Empty()
226 Объявляет — FIoDirectoryIndexResource DirectoryIndex;
227 Записывает в DirectoryIndex.MountPoint значение MoveTemp(MountPoint)
228 Записывает в DirectoryIndex.DirectoryEntries значение MoveTemp(DirectoryEntries)
229 Записывает в DirectoryIndex.FileEntries значение MoveTemp(FileEntries)
230 Записывает в DirectoryIndex.StringTable значение MoveTemp(StringTable)
232 Объявляет — FMemoryWriter Ar(OutBuffer);
233 Операция — Ar << DirectoryIndex
235 Если (EncryptionKey.IsValid())
237   Объявляет — const uint32 DirectoryIndexSize = OutBuffer.Num();
238   Объявляет — const uint32 Alignment = FAES::AESBlockSize;
239   Если (!IsAligned(DirectoryIndexSize, Alignment))
241     Объявляет — const uint32 Padding = (Alignment - (DirectoryIndexSize % Alignment)) % Alignment;
242     Если (Padding > 0)
244       Вызывает OutBuffer.AddUninitialized(Padding)
245       Цикл — for (int32 FillIndex = DirectoryIndexSize; FillIndex < OutBuffer.Num(); ++FillIndex)
247         Записывает в OutBuffer[FillIndex] значение OutBuffer[(FillIndex - DirectoryIndexSize) % DirectoryIndexSize]
252   Вызывает FAES::EncryptData(OutBuffer.GetData(), OutBuffer.Num(), EncryptionKey)
```

<a id="sym-1194113"></a>

## FIoDirectoryIndexWriter::GetDirectory

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 256 · function

```
uint32 FIoDirectoryIndexWriter::GetDirectory(uint32 DirectoryName,uint32 Parent)
```

AST · строки 256–270

```
258 Объявляет — uint32 Directory = DirectoryEntries[Parent].FirstChildEntry;
259 Цикл с условием — while (IsValid(Directory))
261   Объявляет — const FIoDirectoryIndexEntry& Entry = DirectoryEntries[Directory];
262   Если (Entry.Name == DirectoryName)
264     Возвращает Directory
266   Записывает в Directory значение Entry.NextSiblingEntry
269 Возвращает ~uint32(0)
```

<a id="sym-1194114"></a>

## FIoDirectoryIndexWriter::CreateDirectory

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 272 · function

```
uint32 FIoDirectoryIndexWriter::CreateDirectory(const FStringView & DirectoryName,uint32 Parent)
```

AST · строки 272–289

```
274 Объявляет — uint32 Name = GetNameIndex(DirectoryName);
275 Объявляет — uint32 Directory = GetDirectory(Name, Parent);
277 Если (IsValid(Directory))
279   Возвращает Directory
282 Записывает в Directory значение DirectoryEntries.Num()
283 Объявляет — FIoDirectoryIndexEntry& NewEntry = DirectoryEntries.AddDefaulted_GetRef();
284 Записывает в NewEntry.Name значение Name
285 Записывает в NewEntry.NextSiblingEntry значение DirectoryEntries[Parent].FirstChildEntry
286 Записывает в DirectoryEntries[Parent].FirstChildEntry значение Directory
288 Возвращает Directory
```

<a id="sym-1194115"></a>

## FIoDirectoryIndexWriter::GetNameIndex

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 291 · function

```
uint32 FIoDirectoryIndexWriter::GetNameIndex(const FStringView & String)
```

AST · строки 291–304

```
293 Если (const uint32* Index = StringToIndex.Find(String))
295   Возвращает *Index
297 Иначе
299   Объявляет — const uint32 NewIndex = Strings.Add();
300   Объявляет — const FString& NewString = Strings[NewIndex] = FString(String);
301   Вызывает StringToIndex.Add(NewString, NewIndex)
302   Возвращает NewIndex
```

<a id="sym-1194116"></a>

## FIoDirectoryIndexWriter::AddFile

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 306 · function

```
uint32 FIoDirectoryIndexWriter::AddFile(const FStringView & FileName,uint32 Directory)
```

AST · строки 306–317

```
308 Объявляет — uint32 NewFileIdx = FileEntries.Num();
309 Объявляет — FIoFileIndexEntry& FileEntry = FileEntries.AddDefaulted_GetRef();
310 Записывает в FileEntry.Name значение GetNameIndex(FileName)
312 Объявляет — FIoDirectoryIndexEntry& DirectoryEntry = DirectoryEntries[Directory];
313 Записывает в FileEntry.NextFileEntry значение DirectoryEntry.FirstFileEntry
314 Записывает в DirectoryEntry.FirstFileEntry значение NewFileIdx
316 Возвращает NewFileIdx
```

<a id="sym-1194117"></a>

## FIoDirectoryIndexReaderImpl::Initialize

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 322 · function

```
FIoStatus FIoDirectoryIndexReaderImpl::Initialize(TConstArrayView<uint8> InBuffer,FAES::FAESKey InDecryptionKey)
```

AST · строки 322–343

```
324 Если (InBuffer.Num() == 0)
326   Возвращает FIoStatus::Invalid
329 Если (InDecryptionKey.IsValid())
331   Объявляет — TArray<uint8, TInlineAllocator<2048>> Bytes(InBuffer);
332   Вызывает FAES::DecryptData(Bytes.GetData(), Bytes.Num(), InDecryptionKey)
333   Объявляет — FMemoryReaderView Ar(MakeArrayView<const uint8>(Bytes.GetData(), Bytes.Num()));
334   Операция — Ar << DirectoryIndex
336 Иначе
338   Объявляет — FMemoryReaderView Ar(MakeArrayView<const uint8>(InBuffer.GetData(), InBuffer.Num()));
339   Операция — Ar << DirectoryIndex
342 Возвращает FIoStatus::Ok
```

<a id="sym-1194118"></a>

## FIoDirectoryIndexReaderImpl::GetMountPoint

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 345 · function

```
const FString & FIoDirectoryIndexReaderImpl::GetMountPoint() const
```

Границы Ctags · строки 345–348

```
347 Возвращает DirectoryIndex.MountPoint
```

<a id="sym-1194119"></a>

## FIoDirectoryIndexReaderImpl::GetChildDirectory

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 350 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReaderImpl::GetChildDirectory(FIoDirectoryIndexHandle Directory) const
```

AST · строки 350–355

```
352 Возвращает Directory.IsValid() && IsValidIndex() ? FIoDirectoryIndexHandle::FromIndex(GetDirectoryEntry(Directory).FirstChildEntry) : FIoDirectoryIndexHandle::Invalid()
```

<a id="sym-1194120"></a>

## FIoDirectoryIndexReaderImpl::GetNextDirectory

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 357 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReaderImpl::GetNextDirectory(FIoDirectoryIndexHandle Directory) const
```

AST · строки 357–362

```
359 Возвращает Directory.IsValid() && IsValidIndex() ? FIoDirectoryIndexHandle::FromIndex(GetDirectoryEntry(Directory).NextSiblingEntry) : FIoDirectoryIndexHandle::Invalid()
```

<a id="sym-1194121"></a>

## FIoDirectoryIndexReaderImpl::GetFile

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 364 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReaderImpl::GetFile(FIoDirectoryIndexHandle Directory) const
```

AST · строки 364–369

```
366 Возвращает Directory.IsValid() && IsValidIndex() ? FIoDirectoryIndexHandle::FromIndex(GetDirectoryEntry(Directory).FirstFileEntry) : FIoDirectoryIndexHandle::Invalid()
```

<a id="sym-1194122"></a>

## FIoDirectoryIndexReaderImpl::GetNextFile

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 371 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReaderImpl::GetNextFile(FIoDirectoryIndexHandle File) const
```

AST · строки 371–376

```
373 Возвращает File.IsValid() && IsValidIndex() ? FIoDirectoryIndexHandle::FromIndex(GetFileEntry(File).NextFileEntry) : FIoDirectoryIndexHandle::Invalid()
```

<a id="sym-1194123"></a>

## FIoDirectoryIndexReaderImpl::GetDirectoryName

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 378 · function

```
FStringView FIoDirectoryIndexReaderImpl::GetDirectoryName(FIoDirectoryIndexHandle Directory) const
```

AST · строки 378–387

```
380 Если (Directory.IsValid() && IsValidIndex())
382   Объявляет — uint32 NameIndex = GetDirectoryEntry(Directory).Name;
383   Возвращает DirectoryIndex.StringTable[NameIndex]
386 Возвращает FStringView()
```

<a id="sym-1194124"></a>

## FIoDirectoryIndexReaderImpl::GetFileName

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 389 · function

```
FStringView FIoDirectoryIndexReaderImpl::GetFileName(FIoDirectoryIndexHandle File) const
```

AST · строки 389–398

```
391 Если (File.IsValid() && IsValidIndex())
393   Объявляет — uint32 NameIndex = GetFileEntry(File).Name;
394   Возвращает DirectoryIndex.StringTable[NameIndex]
397 Возвращает FStringView()
```

<a id="sym-1194125"></a>

## FIoDirectoryIndexReaderImpl::GetFileData

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 400 · function

```
uint32 FIoDirectoryIndexReaderImpl::GetFileData(FIoDirectoryIndexHandle File) const
```

AST · строки 400–405

```
402 Возвращает File.IsValid() && IsValidIndex() ? DirectoryIndex.FileEntries[File.ToIndex()].UserData : ~uint32(0)
```

<a id="sym-1194126"></a>

## FIoDirectoryIndexReaderImpl::IterateDirectoryIndex

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 407 · function

```
bool FIoDirectoryIndexReaderImpl::IterateDirectoryIndex(FIoDirectoryIndexHandle DirectoryIndexHandle,FStringView Path,FDirectoryIndexVisitorFunction Visit)
```

AST · строки 407–443

```
409 Объявляет — FIoDirectoryIndexHandle File = GetFile(DirectoryIndexHandle);
410 Цикл с условием — while (File.IsValid())
412   Объявляет — const uint32 TocEntryIndex = GetFileData(File);
413   Объявляет — FStringView FileName = GetFileName(File);
414   Объявляет — TStringBuilder<256> FilePathBuilder;
415   Вызывает FPathViews::Append(FilePathBuilder, GetMountPoint(), Path, FileName)
416   Объявляет — const FStringView FilePath = FilePathBuilder.ToView();
418   Если (!Visit(FilePath, TocEntryIndex))
420     Возвращает false
423   Записывает в File значение GetNextFile(File)
426 Объявляет — FIoDirectoryIndexHandle ChildDirectory = GetChildDirectory(DirectoryIndexHandle);
427 Цикл с условием — while (ChildDirectory.IsValid())
429   Объявляет — FStringView DirectoryName = GetDirectoryName(ChildDirectory);
430   Объявляет — TStringBuilder<256> ChildDirectoryPathBuilder;
431   Вызывает FPathViews::Append(ChildDirectoryPathBuilder, Path, DirectoryName)
432   Объявляет — const FStringView ChildDirectoryPath = ChildDirectoryPathBuilder.ToView();
434   Если (!IterateDirectoryIndex(ChildDirectory, ChildDirectoryPath, Visit))
436     Возвращает false
439   Записывает в ChildDirectory значение GetNextDirectory(ChildDirectory)
442 Возвращает true
```

<a id="sym-1194127"></a>

## FIoDirectoryIndexReaderImpl::GetDirectoryEntry

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 446 · function

```
const FIoDirectoryIndexEntry & FIoDirectoryIndexReaderImpl::GetDirectoryEntry(FIoDirectoryIndexHandle Directory) const
```

Границы Ctags · строки 446–449

```
448 Возвращает DirectoryIndex.DirectoryEntries[Directory.ToIndex()]
```

<a id="sym-1194128"></a>

## FIoDirectoryIndexReaderImpl::GetFileEntry

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 451 · function

```
const FIoFileIndexEntry & FIoDirectoryIndexReaderImpl::GetFileEntry(FIoDirectoryIndexHandle File) const
```

Границы Ctags · строки 451–454

```
453 Возвращает DirectoryIndex.FileEntries[File.ToIndex()]
```

<a id="sym-1194129"></a>

## FIoDirectoryIndexReaderImpl::IsValidIndex

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 456 · function

```
bool FIoDirectoryIndexReaderImpl::IsValidIndex() const
```

AST · строки 456–459

```
458 Возвращает DirectoryIndex.DirectoryEntries.Num() > 0
```

<a id="sym-1194130"></a>

## FIoDirectoryIndexReader::FIoDirectoryIndexReader

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 464 · function

```
FIoDirectoryIndexReader::FIoDirectoryIndexReader()
```

AST · строки 464–467

```
465 Инициализирует — : Impl(new FIoDirectoryIndexReaderImpl)
466 Пустое тело функции.
```

<a id="sym-1194131"></a>

## FIoDirectoryIndexReader::~FIoDirectoryIndexReader

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 469 · function

```
FIoDirectoryIndexReader::~FIoDirectoryIndexReader()
```

AST · строки 469–472

```
471 Операция — delete Impl
```

<a id="sym-1194132"></a>

## FIoDirectoryIndexReader::Initialize

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 474 · function

```
FIoStatus FIoDirectoryIndexReader::Initialize(TConstArrayView<uint8> InBuffer,FAES::FAESKey InDecryptionKey)
```

Возвращает результат Impl->Initialize с аргументами InBuffer, InDecryptionKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает Impl->Initialize(InBuffer, InDecryptionKey)
```

<a id="sym-1194133"></a>

## FIoDirectoryIndexReader::GetMountPoint

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 479 · function

```
const FString & FIoDirectoryIndexReader::GetMountPoint() const
```

Возвращает результат Impl->GetMountPoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 479–482

```
481 Возвращает Impl->GetMountPoint()
```

<a id="sym-1194134"></a>

## FIoDirectoryIndexReader::GetChildDirectory

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 484 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetChildDirectory(FIoDirectoryIndexHandle Directory) const
```

Возвращает результат Impl->GetChildDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает Impl->GetChildDirectory(Directory)
```

<a id="sym-1194135"></a>

## FIoDirectoryIndexReader::GetNextDirectory

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 489 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetNextDirectory(FIoDirectoryIndexHandle Directory) const
```

Возвращает результат Impl->GetNextDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает Impl->GetNextDirectory(Directory)
```

<a id="sym-1194136"></a>

## FIoDirectoryIndexReader::GetFile

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 494 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetFile(FIoDirectoryIndexHandle Directory) const
```

Возвращает результат Impl->GetFile с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает Impl->GetFile(Directory)
```

<a id="sym-1194137"></a>

## FIoDirectoryIndexReader::GetNextFile

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 499 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetNextFile(FIoDirectoryIndexHandle File) const
```

Возвращает результат Impl->GetNextFile с аргументами File. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает Impl->GetNextFile(File)
```

<a id="sym-1194138"></a>

## FIoDirectoryIndexReader::GetDirectoryName

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 504 · function

```
FStringView FIoDirectoryIndexReader::GetDirectoryName(FIoDirectoryIndexHandle Directory) const
```

Возвращает результат Impl->GetDirectoryName с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает Impl->GetDirectoryName(Directory)
```

<a id="sym-1194139"></a>

## FIoDirectoryIndexReader::GetFileName

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 509 · function

```
FStringView FIoDirectoryIndexReader::GetFileName(FIoDirectoryIndexHandle File) const
```

Возвращает результат Impl->GetFileName с аргументами File. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает Impl->GetFileName(File)
```

<a id="sym-1194140"></a>

## FIoDirectoryIndexReader::GetFileData

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 514 · function

```
uint32 FIoDirectoryIndexReader::GetFileData(FIoDirectoryIndexHandle File) const
```

Возвращает результат Impl->GetFileData с аргументами File. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает Impl->GetFileData(File)
```

<a id="sym-1194141"></a>

## FIoDirectoryIndexReader::IterateDirectoryIndex

Source/Runtime/Core/Private/IO/IoDirectoryIndex.cpp, строка 519 · function

```
bool FIoDirectoryIndexReader::IterateDirectoryIndex(FIoDirectoryIndexHandle Directory,FStringView Path,FDirectoryIndexVisitorFunction Visit) const
```

Возвращает результат Impl->IterateDirectoryIndex с аргументами Directory, Path, Visit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает Impl->IterateDirectoryIndex(Directory, Path, Visit)
```

<a id="sym-1194142"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogIoDispatcher)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1194143"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 49 · prototype

```
CSV_DEFINE_CATEGORY(IoDispatcher,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1194144"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 50 · prototype

```
CSV_DEFINE_STAT(IoDispatcher,PendingIoRequests)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1194145"></a>

## std::size

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 86 · prototype

```
static_assert (==static_cast<uint32> (EIoErrorCode::Last),"GetIoErrorText_ErrorCodeTextArray is missing entries to match EIoErrorCode. Please update the array.") std::size(GetIoErrorText_ErrorCodeTextArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1194146"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 90 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Sb,EIoContainerFlags Flags)
```

Границы Ctags · строки 90–119

```
92 Объявляет — static const TCHAR* Names[] = { TEXT("None"), TEXT("Compressed"), TEXT("Encrypted"), TEXT("Signed"), TEXT("Indexed"), TEXT("OnDemand") };
101 Объявляет — constexpr uint32 BitCount = 1 + FMath::CountTrailingZeros( static_cast<std::underlying_type_t<EIoContainerFlags>>(EIoContainerFlags::Last));
103 Операция — static_assert(UE_ARRAY_COUNT(Names) == BitCount + 1, "Please update names list");
105 Цикл — for (int32 Idx = 0; Idx < BitCount; ++Idx)
107   Объявляет — const EIoContainerFlags FlagToTest = static_cast<EIoContainerFlags>(1 << Idx);
108   Если (EnumHasAnyFlags(Flags, FlagToTest))
110     Если (Sb.Len())
112       Операция — Sb << TEXT("|")
114     Операция — Sb << Names[Idx + 1]
118 Возвращает Sb
```

<a id="sym-1194147"></a>

## LexToString

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 121 · function

```
FString LexToString(EIoContainerFlags Flags)
```

AST · строки 121–125

```
123 Объявляет — TStringBuilder<128> Sb;
124 Возвращает (Sb << Flags).ToString()
```

<a id="sym-1194148"></a>

## FIoRequestStats::FIoRequestStats

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 131 · function

```
FIoRequestStats::FIoRequestStats()
```

Границы Ctags · строки 131–155

```
136 Вызывает Categories.Reserve(4)
137 Объявляет — int32 PackageDataIndex = Categories.Emplace(TEXT("PackageData"));
138 Объявляет — int32 BulkDataIndex = Categories.Emplace(TEXT("BulkData"));
139 Объявляет — int32 ShadersIndex = Categories.Emplace(TEXT("Shaders"));
140 Объявляет — int32 MiscIndex = Categories.Emplace(TEXT("Misc"));
142 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(ChunkTypeToCategoryMap); ++Index)
144   Записывает в ChunkTypeToCategoryMap[Index] значение &Categories[MiscIndex]
146 Записывает в ChunkTypeToCategoryMap[static_cast<int32>(EIoChunkType::ExportBundleData)] значение &Categories[PackageDataIndex]
147 Записывает в ChunkTypeToCategoryMap[static_cast<int32>(EIoChunkType::BulkData)] значение &Categories[BulkDataIndex]
148 Записывает в ChunkTypeToCategoryMap[static_cast<int32>(EIoChunkType::OptionalBulkData)] значение &Categories[BulkDataIndex]
149 Записывает в ChunkTypeToCategoryMap[static_cast<int32>(EIoChunkType::MemoryMappedBulkData)] значение &Categories[BulkDataIndex]
150 Записывает в ChunkTypeToCategoryMap[static_cast<int32>(EIoChunkType::ShaderCode)] значение &Categories[ShadersIndex]
152 Ветка препроцессора — #if CSV_PROFILER_STATS
153   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FIoRequestStats::TickCsv))
```

<a id="sym-1194149"></a>

## FIoRequestStats::~FIoRequestStats

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 157 · function

```
FIoRequestStats::~FIoRequestStats()
```

AST · строки 157–162

```
159 Ветка препроцессора — #if CSV_PROFILER_STATS
160   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1194150"></a>

## FIoRequestStats::OnBatchIssued

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 164 · function

```
void FIoRequestStats::OnBatchIssued(FIoBatch & Batch)
```

AST · строки 164–173

```
166 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
167 Объявляет — FIoRequestImpl* Request = Batch.HeadRequest;
168 Цикл с условием — while (Request)
170   Записывает в Request->StartTime значение StartTime
171   Записывает в Request значение Request->NextRequest
```

<a id="sym-1194151"></a>

## FIoRequestStats::OnRequestStarted

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 175 · function

```
void FIoRequestStats::OnRequestStarted(FIoRequestImpl & Request)
```

AST · строки 175–181

```
177 Операция — ++PendingIoRequests
178 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
179   Вызывает PendingIoRequestsCounter.Set(PendingIoRequests)
```

<a id="sym-1194152"></a>

## FIoRequestStats::OnRequestCompleted

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 183 · function

```
void FIoRequestStats::OnRequestCompleted(FIoRequestImpl & Request)
```

AST · строки 183–201

```
185 Операция — --PendingIoRequests
186 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
187   Вызывает PendingIoRequestsCounter.Set(PendingIoRequests)
189 Если (!Request.HasBuffer())
191   Завершает вызов без значения
193 Объявляет — FRequestCategory* Category = ChunkTypeToCategoryMap[static_cast<int32>(Request.ChunkId.GetChunkType())];
194 Операция — ++Category->TotaRequestsCount
195 Объявляет — const double Duration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - Request.GetStartTime());
196 Обновляет Category->TotalRequestsTime операцией += с Duration
197 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
198   Вызывает Category->TotalLoadedCounter.Add(Request.GetBuffer().DataSize())
199   Вызывает Category->AverageDurationCounter.Set(Category->TotalRequestsTime / double(Category->TotaRequestsCount))
```

<a id="sym-1194153"></a>

## FIoRequestStats::FRequestCategory::FRequestCategory

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 206 · function

```
FIoRequestStats::FRequestCategory::FRequestCategory(const TCHAR * Name)
```

Границы Ctags · строки 206–213

```
211 Пустое тело функции.
```

<a id="sym-1194154"></a>

## FIoRequestStats::TickCsv

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 224 · function

```
bool FIoRequestStats::TickCsv(float DeltaTime)
```

AST · строки 224–228

```
226 Вызывает CSV_CUSTOM_STAT_DEFINED(PendingIoRequests, static_cast<int32>(PendingIoRequests), ECsvCustomStatOp::Set)
227 Возвращает true
```

<a id="sym-1194155"></a>

## FIoRequestStats::TSAN_ATOMIC

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 231 · prototype

```
FIoRequestStats::TSAN_ATOMIC(int64)
```

[Одноимённые определения макроса](macros.md#macro-1881)

<a id="sym-1194156"></a>

## FIoRequestStats::OnBatchIssued

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 245 · function

```
void FIoRequestStats::OnBatchIssued(FIoBatch & Batch)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1194157"></a>

## FIoRequestStats::OnRequestStarted

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 246 · function

```
void FIoRequestStats::OnRequestStarted(FIoRequestImpl & Request)
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1194158"></a>

## FIoRequestStats::OnRequestCompleted

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 247 · function

```
void FIoRequestStats::OnRequestCompleted(FIoRequestImpl & Request)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1194159"></a>

## TBlockAllocator::~TBlockAllocator

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 255 · function

```
TBlockAllocator::~TBlockAllocator()
```

Передаёт управление FreeBlocks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает FreeBlocks()
```

<a id="sym-1194160"></a>

## TBlockAllocator::Alloc

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 260 · function

```
T * TBlockAllocator::Alloc()
```

AST · строки 260–287

```
262 Объявляет — FScopeLock _(&CriticalSection);
264 Если (!NextFree)
266   Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/IODispatcher"))
268   Объявляет — FBlock* Block = new FBlock;
270   Цикл — for (int32 ElementIndex = 0; ElementIndex < BlockSize; ++ElementIndex)
272     Объявляет — FElement* Element = &Block->Elements[ElementIndex];
273     Записывает в Element->Next значение NextFree
274     Записывает в NextFree значение Element
277   Записывает в Block->Next значение Blocks
278   Записывает в Blocks значение Block
281 Объявляет — FElement* Element = NextFree;
282 Записывает в NextFree значение Element->Next
284 Операция — ++NumElements
286 Возвращает Element->Buffer.GetTypedPtr()
```

<a id="sym-1194161"></a>

## TBlockAllocator::Free

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 289 · function

```
void TBlockAllocator::Free(T * Ptr)
```

AST · строки 289–298

```
291 Объявляет — FScopeLock _(&CriticalSection);
293 Объявляет — FElement* Element = reinterpret_cast<FElement*>(Ptr);
294 Записывает в Element->Next значение NextFree
295 Записывает в NextFree значение Element
297 Операция — --NumElements
```

<a id="sym-1194162"></a>

## TBlockAllocator::Construct

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 301 · function

```
T * TBlockAllocator::Construct(ArgsType &&...Args)
```

AST · строки 301–304

```
303 Возвращает new(Alloc()) T(Forward<ArgsType>(Args)...)
```

<a id="sym-1194163"></a>

## TBlockAllocator::Destroy

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 306 · function

```
void TBlockAllocator::Destroy(T * Ptr)
```

AST · строки 306–310

```
308 Вызывает Ptr->~T()
309 Вызывает Free(Ptr)
```

<a id="sym-1194164"></a>

## TBlockAllocator::Trim

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 312 · function

```
void TBlockAllocator::Trim()
```

AST · строки 312–319

```
314 Объявляет — FScopeLock _(&CriticalSection);
315 Если (!NumElements)
317   Вызывает FreeBlocks()
```

<a id="sym-1194165"></a>

## TBlockAllocator::FreeBlocks

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 322 · function

```
void TBlockAllocator::FreeBlocks()
```

AST · строки 322–335

```
324 Объявляет — FBlock* Block = Blocks;
325 Цикл с условием — while (Block)
327   Объявляет — FBlock* Tmp = Block;
328   Записывает в Block значение Block->Next
329   Операция — delete Tmp
332 Записывает в Blocks значение nullptr
333 Записывает в NextFree значение nullptr
334 Записывает в NumElements значение 0
```

<a id="sym-1194166"></a>

## FIoRequestAllocator::AddRef

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 358 · function

```
void FIoRequestAllocator::AddRef()
```

Передаёт управление RefCount.IncrementExchange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает RefCount.IncrementExchange()
```

<a id="sym-1194167"></a>

## FIoRequestAllocator::ReleaseRef

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 363 · function

```
void FIoRequestAllocator::ReleaseRef()
```

AST · строки 363–369

```
365 Если (RefCount.DecrementExchange() == 1)
367   Операция — delete this
```

<a id="sym-1194168"></a>

## FIoRequestAllocator::AllocRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 371 · function

```
FIoRequestImpl * FIoRequestAllocator::AllocRequest(const FIoChunkId & ChunkId,FIoReadOptions Options)
```

AST · строки 371–380

```
373 Объявляет — FIoRequestImpl* Request = BlockAllocator.Construct(*this);
374 Вызывает AddRef()
376 Записывает в Request->ChunkId значение ChunkId
377 Записывает в Request->Options значение Options
379 Возвращает Request
```

<a id="sym-1194169"></a>

## FIoRequestAllocator::FreeRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 382 · function

```
void FIoRequestAllocator::FreeRequest(FIoRequestImpl * Request)
```

AST · строки 382–386

```
384 Вызывает BlockAllocator.Destroy(Request)
385 Вызывает ReleaseRef()
```

<a id="sym-1194170"></a>

## FIoRequestAllocator::Trim

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 388 · function

```
void FIoRequestAllocator::Trim()
```

Передаёт управление BlockAllocator.Trim без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает BlockAllocator.Trim()
```

<a id="sym-1194171"></a>

## FIoMountedContainerMeta::FContainerMeta::FContainerMeta

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 403 · function

```
FIoMountedContainerMeta::FContainerMeta::FContainerMeta(FIoContainerMetaReader && InReader,FString && InFilePath)
```

AST · строки 403–406

```
404 Инициализирует — : Reader(MoveTemp(InReader)) , FilePath(MoveTemp(InFilePath))
406 Пустое тело функции.
```

<a id="sym-1194172"></a>

## FIoMountedContainerMeta::Mount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 413 · prototype

```
void FIoMountedContainerMeta::Mount(const FString & FilePath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1195.md#sym-1194175) · [вариант 2](symbols-1195.md#sym-1194177)

<a id="sym-1194173"></a>

## FIoMountedContainerMeta::Unmount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 414 · prototype

```
void FIoMountedContainerMeta::Unmount(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194178)

<a id="sym-1194174"></a>

## FIoMountedContainerMeta::GetFilename

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 415 · prototype

```
FUtf8StringView FIoMountedContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1195.md#sym-1194176) · [вариант 2](symbols-1195.md#sym-1194179)

<a id="sym-1194175"></a>

## FIoMountedContainerMeta::Mount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 422 · function

```
void FIoMountedContainerMeta::Mount(const FString & FilePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_CONTAINER_META
```

AST · строки 422–446

```
424 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/Debug"))
426 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
428 Объявляет — FString MetaPath = FPaths::ChangeExtension(FilePath, FIoContainerMetaHeader::FileExtension);
429 Если (Ipf.FileExists(*MetaPath) == false)
431   Завершает вызов без значения
434 Объявляет — TIoStatusOr<FIoContainerMetaReader> MaybeReader = FIoContainerMetaReader::Load(*MetaPath);
435 Если (MaybeReader.IsOk() == false)
437   Вызывает UE_LOGF(LogIoDispatcher, Warning, "Failed to load container metadata '%ls', reason: %ls", *MetaPath, *MaybeReader.Status().ToString())
438   Завершает вызов без значения
441 Вызывает UE_LOGF(LogIoDispatcher, Log, "Mounted container metadata '%ls'", *MetaPath)
443 Объявляет — UE::TUniqueLock Lock(Mutex);
444 Вызывает Meta.Add(MakeUnique<FContainerMeta>(MaybeReader.ConsumeValueOrDie(), MoveTemp(MetaPath)))
```

<a id="sym-1194176"></a>

## FIoMountedContainerMeta::GetFilename

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 448 · function

```
FUtf8StringView FIoMountedContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_CONTAINER_META
```

AST · строки 448–461

```
450 Объявляет — FUtf8StringView Result;
451 Объявляет — UE::TUniqueLock Lock(Mutex);
452 Перебор — for (const TUniquePtr<FContainerMeta>& ContainerMeta : Meta)
454   Если (Result = ContainerMeta->Reader.GetFilename(ChunkId, OutFilename, OutContainerName); !Result.IsEmpty())
456     Возвращает Result
460 Возвращает Result
```

<a id="sym-1194177"></a>

## FIoMountedContainerMeta::Mount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 466 · function

```
void FIoMountedContainerMeta::Mount(const FString & FilePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_CONTAINER_META → #else
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-1194178"></a>

## FIoMountedContainerMeta::Unmount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 467 · function

```
void FIoMountedContainerMeta::Unmount(const FString & FilePath)
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-1194179"></a>

## FIoMountedContainerMeta::GetFilename

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 468 · function

```
FUtf8StringView FIoMountedContainerMeta::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WITH_CONTAINER_META → #else
```

Возвращает результат FUtf8StringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–468

```
468 Возвращает FUtf8StringView()
```

<a id="sym-1194180"></a>

## FIoDispatcherImpl::FIoDispatcherImpl

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 476 · function

```
FIoDispatcherImpl::FIoDispatcherImpl(bool bInIsMultithreaded)
```

AST · строки 476–516

```
477 Инициализирует — : BackendContext(MakeShared<FIoDispatcherBackendContext>())
479 Записывает в RequestAllocator значение new FIoRequestAllocator()
480 Вызывает RequestAllocator->AddRef()
481 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.BindRaw(this, &FIoDispatcherImpl::WakeUpDispatcherThread)
482 Записывает в BackendContext->bIsMultiThreaded значение bInIsMultithreaded
483 Записывает в MemoryTrimDelegateHandle значение FCoreDelegates::GetMemoryTrimDelegate().AddLambda([this]() { RequestAllocator->Trim(); BatchAllocator.Trim(); })
489 Вызывает ChunkBlockDecoder.Initialize(GIoDispatcherDecompressionWorkerCount, GIoDispatcherMaxConsecutiveDecompressionJobs, UE::Tasks::ETaskPriority::BackgroundNormal)
490 Вызывает FIoChunkBlockDecoder::Set(ChunkBlockDecoder)
492 Записывает в OversubscriptionLimitReached значение LowLevelTasks::FScheduler::Get().GetOversubscriptionLimitReachedEvent().AddLambda( [this]() { bTaskSchedulerOversubscribed.store(true, std::memory_order_relaxed); DispatcherEvent->Trigger(); } )
501 Если (IsPlatformIoDispatcherEnabled())
503   Объявляет — UE::FPlatformIoDispatcherCreateParams CreateParams { .bMultithreaded = bInIsMultithreaded, .bForceGeneric = !bInIsMultithreaded };
508   Ветка препроцессора — #if !UE_BUILD_SHIPPING
509     Если (FParse::Param(FCommandLine::Get(), TEXT("forcegenericio")))
511       Записывает в CreateParams.bForceGeneric значение true
514   Вызывает UE::FPlatformIoDispatcher::Create(MoveTemp(CreateParams))
```

<a id="sym-1194181"></a>

## FIoDispatcherImpl::FIoDispatcherImpl::__anonfdb167f10102

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 484 · function

```
FIoDispatcherImpl::FIoDispatcherImpl::__anonfdb167f10102()
```

Лямбда AST · строки 484–487

```
483 Захват лямбды — [this]
485 Вызывает RequestAllocator->Trim()
486 Вызывает BatchAllocator.Trim()
```

<a id="sym-1194182"></a>

## FIoDispatcherImpl::FIoDispatcherImpl::__anonfdb167f10202

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 495 · function

```
FIoDispatcherImpl::FIoDispatcherImpl::__anonfdb167f10202()
```

Лямбда AST · строки 495–498

```
494 Захват лямбды — [this]
496 Вызывает bTaskSchedulerOversubscribed.store(true, std::memory_order_relaxed)
497 Вызывает DispatcherEvent->Trigger()
```

<a id="sym-1194183"></a>

## FIoDispatcherImpl::~FIoDispatcherImpl

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 518 · function

```
FIoDispatcherImpl::~FIoDispatcherImpl()
```

AST · строки 518–530

```
520 Операция — delete Thread
521 Перебор — for (const FBackendAndPriority& Backend : Backends)
523   Вызывает Backend.Value->Shutdown()
525 Вызывает FCoreDelegates::GetMemoryTrimDelegate().Remove(MemoryTrimDelegateHandle)
526 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Unbind()
527 Вызывает RequestAllocator->ReleaseRef()
528 Вызывает FIoChunkBlockDecoder::Release()
529 Вызывает UE::FPlatformIoDispatcher::Shutdown()
```

<a id="sym-1194184"></a>

## FIoDispatcherImpl::Initialize

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 532 · function

```
void FIoDispatcherImpl::Initialize()
```

AST · строки 532–561

```
534 Если (bIsInitialized)
536   Завершает вызов без значения
538 Записывает в bIsInitialized значение true
539 Вызывает UE::FPlatformIoDispatcher::Initialize()
540 Если (!Backends.IsEmpty())
542   Перебор — for (const FBackendAndPriority& Backend : Backends)
544     Вызывает Backend.Value->Initialize(BackendContext)
545     Вызывает TRACE_IOSTORE_BACKEND_NAME(&Backend.Value.Get(), Backend.Value->GetName())
548   Вызывает StartThread()
551 Ветка препроцессора — #if UE_TRACE_IOSTORE_ENABLED
552   Вызывает FTraceAuxiliary::OnConnection.AddLambda([this]() { // send the backend names again now Insights has connected for (const FBackendAndPriority& Backend : Backends) { TRACE_IOSTORE_BACKEND_NAME(&Backend.Value.Get(), Backend.Value->GetName()); } })
```

<a id="sym-1194185"></a>

## FIoDispatcherImpl::Initialize::__anonfdb167f10302

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 553 · function

```
FIoDispatcherImpl::Initialize::__anonfdb167f10302()
```

Лямбда AST · строки 553–559

```
552 Захват лямбды — [this]
555 Перебор — for (const FBackendAndPriority& Backend : Backends)
557   Вызывает TRACE_IOSTORE_BACKEND_NAME(&Backend.Value.Get(), Backend.Value->GetName())
```

<a id="sym-1194186"></a>

## FIoDispatcherImpl::AllocBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 563 · function

```
FIoBatchImpl * FIoDispatcherImpl::AllocBatch()
```

AST · строки 563–569

```
565 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/IODispatcher"))
566 Объявляет — FIoBatchImpl* Batch = BatchAllocator.Construct();
568 Возвращает Batch
```

<a id="sym-1194187"></a>

## FIoDispatcherImpl::WakeUpDispatcherThread

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 571 · function

```
void FIoDispatcherImpl::WakeUpDispatcherThread()
```

AST · строки 571–577

```
573 Если (BackendContext->bIsMultiThreaded)
575   Вызывает DispatcherEvent->Trigger()
```

<a id="sym-1194188"></a>

## FIoDispatcherImpl::Cancel

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 579 · function

```
void FIoDispatcherImpl::Cancel(FIoRequestImpl * Request)
```

AST · строки 579–591

```
581 Если (!BackendContext->bIsMultiThreaded)
583   Завершает вызов без значения
585 Вызывает Request->AddRef()
587 Объявляет — UE::TUniqueLock Lock(UpdateMutex);
588 Вызывает RequestsToCancel.Add(Request)
590 Вызывает DispatcherEvent->Trigger()
```

<a id="sym-1194189"></a>

## FIoDispatcherImpl::Reprioritize

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 593 · function

```
void FIoDispatcherImpl::Reprioritize(FIoRequestImpl * Request)
```

AST · строки 593–605

```
595 Если (!BackendContext->bIsMultiThreaded)
597   Завершает вызов без значения
599 Вызывает Request->AddRef()
601 Объявляет — UE::TUniqueLock Lock(UpdateMutex);
602 Вызывает RequestsToReprioritize.Add(Request)
604 Вызывает DispatcherEvent->Trigger()
```

<a id="sym-1194190"></a>

## FIoDispatcherImpl::OpenMapped

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 607 · function

```
TIoStatusOr<FIoMappedRegion> FIoDispatcherImpl::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

AST · строки 607–640

```
609 Объявляет — TIoStatusOr<FIoMappedRegion> OutResult{FIoStatus(EIoErrorCode::NotFound)};
611 Если (ChunkId.IsValid())
613   Объявляет — FReadScopeLock _(BackendsLock);
615   Перебор — for (const FBackendAndPriority& Backend : Backends)
617     Объявляет — TIoStatusOr<FIoMappedRegion> Result = Backend.Value->OpenMapped(ChunkId, Options);
618     Если (Result.IsOk())
620       Записывает в OutResult значение MoveTemp(Result)
621       Выходит из ближайшего цикла или switch — break;
624     Если (Result.Status().GetErrorCode() != EIoErrorCode::NotFound)
626       Если (OutResult.Status().GetErrorCode() == EIoErrorCode::NotFound || OutResult.Status().GetErrorCode() == EIoErrorCode::UnknownChunkID)
629         Записывает в OutResult значение MoveTemp(Result)
634 Иначе
636   Записывает в OutResult значение FIoStatus(EIoErrorCode::InvalidParameter, TEXT("FIoChunkId is not valid"))
639 Возвращает OutResult
```

<a id="sym-1194191"></a>

## FIoDispatcherImpl::Mount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 642 · function

```
void FIoDispatcherImpl::Mount(TSharedRef<IIoDispatcherBackend> Backend,int32 Priority)
```

AST · строки 642–659

```
644 Вызывает check(IsInGameThread())
646 Если (bIsInitialized)
648   Вызывает Backend->Initialize(BackendContext)
651 Объявляет — FWriteScopeLock _(BackendsLock);
652 Объявляет — int32 Index = Algo::LowerBoundBy(Backends, Priority, &FBackendAndPriority::Key, TGreater<>());
653 Вызывает Backends.Insert(MakeTuple(Priority, Backend), Index)
655 Если (bIsInitialized && !Thread)
657   Вызывает StartThread()
```

<a id="sym-1194192"></a>

## FIoDispatcherImpl::DoesChunkExist

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 661 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FIoDispatcherImpl::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 661–672

```
663 Объявляет — FReadScopeLock _(BackendsLock);
664 Перебор — for (const FBackendAndPriority& Backend : Backends)
666   Если (Backend.Value->DoesChunkExist(ChunkId))
668     Возвращает true
671 Возвращает false
```

<a id="sym-1194193"></a>

## FIoDispatcherImpl::DoesChunkExist

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 674 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FIoDispatcherImpl::DoesChunkExist(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange) const
```

AST · строки 674–685

```
676 Объявляет — FReadScopeLock _(BackendsLock);
677 Перебор — for (const FBackendAndPriority& Backend : Backends)
679   Если (Backend.Value->DoesChunkExist(ChunkId, ChunkRange))
681     Возвращает true
684 Возвращает false
```

<a id="sym-1194194"></a>

## FIoDispatcherImpl::GetSizeForChunk

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 687 · function

```
TIoStatusOr<uint64> FIoDispatcherImpl::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 687–707

```
690 Если (ChunkId.IsValid())
692   Объявляет — FReadScopeLock _(BackendsLock);
693   Перебор — for (const FBackendAndPriority& Backend : Backends)
695     Объявляет — TIoStatusOr<uint64> Result = Backend.Value->GetSizeForChunk(ChunkId);
696     Если (Result.IsOk())
698       Возвращает Result
701   Возвращает FIoStatus(EIoErrorCode::NotFound)
703 Иначе
705   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("FIoChunkId is not valid"))
```

<a id="sym-1194195"></a>

## FIoDispatcherImpl::GetSizeForChunk

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 709 · function

```
TIoStatusOr<uint64> FIoDispatcherImpl::GetSizeForChunk(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange,uint64 & OutAvailable) const
```

AST · строки 709–729

```
712 Если (ChunkId.IsValid())
714   Объявляет — FReadScopeLock _(BackendsLock);
715   Перебор — for (const FBackendAndPriority& Backend : Backends)
717     Объявляет — TIoStatusOr<uint64> Result = Backend.Value->GetSizeForChunk(ChunkId, ChunkRange, OutAvailable);
718     Если (Result.IsOk())
720       Возвращает Result
723   Возвращает FIoStatus(EIoErrorCode::NotFound)
725 Иначе
727   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("FIoChunkId is not valid"))
```

<a id="sym-1194196"></a>

## FIoDispatcherImpl::MountContainerMeta

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 731 · function

```
void FIoDispatcherImpl::MountContainerMeta(const FString & FilePath)
```

Передаёт управление ContainerMeta.Mount с аргументами FilePath. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает ContainerMeta.Mount(FilePath)
```

<a id="sym-1194197"></a>

## FIoDispatcherImpl::GetFilename

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 736 · function

```
FUtf8StringView FIoDispatcherImpl::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName) const
```

Возвращает результат ContainerMeta.GetFilename с аргументами ChunkId, OutFilename, OutContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает ContainerMeta.GetFilename(ChunkId, OutFilename, OutContainerName)
```

<a id="sym-1194198"></a>

## FIoDispatcherImpl::OnSignatureError

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 741 · function

```
FIoSignatureErrorDelegate & FIoDispatcherImpl::OnSignatureError()
```

Границы Ctags · строки 741–744

```
743 Возвращает BackendContext->SignatureErrorDelegate
```

<a id="sym-1194199"></a>

## FIoDispatcherImpl::IssueBatchInternal

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 746 · function

```
void FIoDispatcherImpl::IssueBatchInternal(FIoBatch & Batch,FIoBatchImpl * BatchImpl)
```

AST · строки 746–819

```
748 Если (!Batch.HeadRequest)
750   Если (BatchImpl)
752     Вызывает CompleteBatch(BatchImpl)
754   Завершает вызов без значения
756 Вызывает check(Batch.TailRequest)
758 Если (!HasMountedBackend())
760   Объявляет — FIoRequestImpl* Request = Batch.HeadRequest;
761   Цикл с условием — while (Request)
763     Объявляет — FIoRequestImpl* NextRequest = Request->NextRequest;
764     Вызывает CompleteRequest(Request, EIoErrorCode::NotFound)
765     Вызывает Request->ReleaseRef()
766     Записывает в Request значение NextRequest
768   Записывает в Batch.HeadRequest значение Batch.TailRequest = nullptr
769   Если (BatchImpl)
771     Вызывает CompleteBatch(BatchImpl)
773   Завершает вызов без значения
776 Объявляет — uint32 RequestCount = 0;
777 Объявляет — FIoRequestImpl* Request = Batch.HeadRequest;
778 Цикл с условием — while (Request)
780   Записывает в Request->Batch значение BatchImpl
781   Записывает в Request значение Request->NextRequest
782   Операция — ++RequestCount
784 Если (BatchImpl)
786   Обновляет BatchImpl->UnfinishedRequestsCount операцией += с RequestCount
789 Вызывает RequestStats.OnBatchIssued(Batch)
792 Объявляет — UE::TUniqueLock Lock(WaitingMutex);
793 Вызывает WaitingRequests.AddTail(Batch.HeadRequest, Batch.TailRequest)
795 Записывает в Batch.HeadRequest значение Batch.TailRequest = nullptr
796 Если (BackendContext->bIsMultiThreaded)
798   Вызывает DispatcherEvent->Trigger()
800 Иначе
802   Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/IODispatcher"))
803   Вызывает ProcessIncomingRequests()
804   Если (UE::IPlatformIoDispatcher* PlatformDispatcher = UE::FPlatformIoDispatcher::TryGet())
806     Цикл — for (;;)
808       Если (PlatformDispatcher->Tick() == false)
810         Выходит из ближайшего цикла или switch — break;
814   Цикл с условием — while (PendingIoRequestsCount > 0)
816     Вызывает ProcessCompletedRequests()
```

<a id="sym-1194200"></a>

## FIoDispatcherImpl::IssueBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 821 · function

```
void FIoDispatcherImpl::IssueBatch(FIoBatch & Batch)
```

Передаёт управление IssueBatchInternal с аргументами Batch, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает IssueBatchInternal(Batch, nullptr)
```

<a id="sym-1194201"></a>

## FIoDispatcherImpl::IssueBatchWithCallback

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 826 · function

```
void FIoDispatcherImpl::IssueBatchWithCallback(FIoBatch & Batch,TFunction<void ()> && Callback)
```

AST · строки 826–831

```
828 Объявляет — FIoBatchImpl* Impl = AllocBatch();
829 Записывает в Impl->Callback значение MoveTemp(Callback)
830 Вызывает IssueBatchInternal(Batch, Impl)
```

<a id="sym-1194202"></a>

## FIoDispatcherImpl::IssueBatchAndTriggerEvent

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 833 · function

```
void FIoDispatcherImpl::IssueBatchAndTriggerEvent(FIoBatch & Batch,FEvent * Event)
```

AST · строки 833–838

```
835 Объявляет — FIoBatchImpl* Impl = AllocBatch();
836 Записывает в Impl->Event значение Event
837 Вызывает IssueBatchInternal(Batch, Impl)
```

<a id="sym-1194203"></a>

## FIoDispatcherImpl::IssueBatchAndDispatchSubsequents

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 840 · function

```
void FIoDispatcherImpl::IssueBatchAndDispatchSubsequents(FIoBatch & Batch,FGraphEventRef GraphEvent)
```

AST · строки 840–845

```
842 Объявляет — FIoBatchImpl* Impl = AllocBatch();
843 Записывает в Impl->GraphEvent значение MoveTemp(GraphEvent)
844 Вызывает IssueBatchInternal(Batch, Impl)
```

<a id="sym-1194204"></a>

## FIoDispatcherImpl::GetTotalLoaded

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 847 · function

```
int64 FIoDispatcherImpl::GetTotalLoaded() const
```

Возвращает результат TotalLoaded.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает TotalLoaded.load(std::memory_order_relaxed)
```

<a id="sym-1194205"></a>

## FIoDispatcherImpl::HasMountedBackend

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 852 · function

```
bool FIoDispatcherImpl::HasMountedBackend() const
```

AST · строки 852–856

```
854 Объявляет — FReadScopeLock _(BackendsLock);
855 Возвращает Backends.Num() > 0
```

<a id="sym-1194206"></a>

## FIoDispatcherImpl::StartThread

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 862 · function

```
void FIoDispatcherImpl::StartThread()
```

AST · строки 862–866

```
864 Вызывает check(!Thread)
865 Записывает в Thread значение FRunnableThread::Create(this, TEXT("IoDispatcher"), 0, TPri_AboveNormal, FPlatformAffinity::GetIoDispatcherThreadMask())
```

<a id="sym-1194207"></a>

## FIoDispatcherImpl::ProcessCompletedRequests

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 868 · function

```
void FIoDispatcherImpl::ProcessCompletedRequests()
```

AST · строки 868–894

```
872 Объявляет — FReadScopeLock _(BackendsLock);
873 Перебор — for (const FBackendAndPriority& Backend : Backends)
875   Объявляет — FIoRequestImpl* CompletedRequestsHead = Backend.Value->GetCompletedIoRequests();
876   Цикл с условием — while (CompletedRequestsHead)
878     Объявляет — FIoRequestImpl* NextRequest = CompletedRequestsHead->NextRequest;
879     Если (CompletedRequestsHead->LastBackendError != EIoErrorCode::Ok)
881       Вызывает CompleteRequest(CompletedRequestsHead, CompletedRequestsHead->LastBackendError)
883     Иначе
885       Вызывает UE_CLOGF(!CompletedRequestsHead->HasBuffer(), LogStreaming, Fatal, "Backend provided a completed request without an IoBuiffer. Requests that are not failed or cancelled must have an IoBuffer")
886       Вызывает TotalLoaded.fetch_add(CompletedRequestsHead->GetBuffer().DataSize(), std::memory_order_relaxed)
887       Вызывает CompleteRequest(CompletedRequestsHead, EIoErrorCode::Ok)
889     Вызывает CompletedRequestsHead->ReleaseRef()
890     Записывает в CompletedRequestsHead значение NextRequest
891     Операция — --PendingIoRequestsCount
```

<a id="sym-1194208"></a>

## FIoDispatcherImpl::CompleteBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 896 · function

```
void FIoDispatcherImpl::CompleteBatch(FIoBatchImpl * Batch)
```

AST · строки 896–911

```
898 Если (Batch->Callback)
900   Вызывает Batch->Callback()
902 Если (Batch->Event)
904   Вызывает Batch->Event->Trigger()
906 Если (Batch->GraphEvent)
908   Вызывает Batch->GraphEvent->DispatchSubsequents()
910 Вызывает BatchAllocator.Destroy(Batch)
```

<a id="sym-1194209"></a>

## FIoDispatcherImpl::CompleteRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 913 · function

```
bool FIoDispatcherImpl::CompleteRequest(FIoRequestImpl * Request,EIoErrorCode Status)
```

AST · строки 913–949

```
917 Объявляет — EIoErrorCode ExpectedStatus = EIoErrorCode::Unknown;
918 Если (!Request->ErrorCode.CompareExchange(ExpectedStatus, Status))
920   Возвращает false
923 Вызывает RequestStats.OnRequestCompleted(*Request)
925 Объявляет — FIoBatchImpl* Batch = Request->Batch;
926 Если (Request->Callback)
928   Объявляет — TIoStatusOr<FIoBuffer> Result;
929   Если (Status == EIoErrorCode::Ok)
931     Записывает в Result значение Request->GetBuffer()
933   Иначе
935     Записывает в Result значение Status
937   Вызывает Request->Callback(Result)
938   Записывает в Request->Callback значение {}
940 Если (Batch)
942   Вызывает check(Batch->UnfinishedRequestsCount)
943   Если (--Batch->UnfinishedRequestsCount == 0)
945     Вызывает CompleteBatch(Batch)
948 Возвращает true
```

<a id="sym-1194210"></a>

## FIoDispatcherImpl::ProcessIncomingRequests

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 951 · function

```
void FIoDispatcherImpl::ProcessIncomingRequests()
```

AST · строки 951–1055

```
953 Объявляет — FIoRequestList RequestsToSubmit;
955 Цикл — for (;;)
958   Объявляет — UE::TUniqueLock Lock(WaitingMutex);
959   Вызывает RequestsToSubmit.AddTail(MoveTemp(WaitingRequests))
961   Объявляет — TArray<FIoRequestImpl*> LocalRequestsToCancel;
962   Объявляет — TArray<FIoRequestImpl*> LocalRequestsToReprioritize;
964   Объявляет — UE::TUniqueLock Lock(UpdateMutex);
965   Вызывает Swap(LocalRequestsToCancel, RequestsToCancel)
966   Вызывает Swap(LocalRequestsToReprioritize, RequestsToReprioritize)
968   Перебор — for (FIoRequestImpl* RequestToCancel : LocalRequestsToCancel)
970     Если (!RequestToCancel->IsCancelled())
972       Вызывает RequestToCancel->SetLastBackendError(EIoErrorCode::Cancelled)
973       Если (RequestToCancel->Backend)
975         Вызывает RequestToCancel->Backend->CancelIoRequest(RequestToCancel)
978     Вызывает RequestToCancel->ReleaseRef()
980   Перебор — for (FIoRequestImpl* RequestToRePrioritize : LocalRequestsToReprioritize)
982     Если (RequestToRePrioritize->Backend)
984       Вызывает RequestToRePrioritize->Backend->UpdatePriorityForIoRequest(RequestToRePrioritize)
986     Вызывает RequestToRePrioritize->ReleaseRef()
988   Если (RequestsToSubmit.IsEmpty())
990     Завершает вызов без значения
993   Объявляет — int32 BatchCount = 0;
994   Объявляет — FIoRequestList Batch;
995   Цикл с условием — while (FIoRequestImpl* Request = RequestsToSubmit.PopHead())
997     Вызывает check(Request->NextRequest == nullptr)
998     Вызывает RequestStats.OnRequestStarted(*Request)
1000     Если (Request->IsCancelled())
1002       Вызывает CompleteRequest(Request, EIoErrorCode::Cancelled)
1003       Вызывает Request->ReleaseRef()
1004       Переходит к следующей итерации — continue;
1007     Если (!Request->ChunkId.IsValid())
1009       Вызывает CompleteRequest(Request, EIoErrorCode::NotFound)
1010       Вызывает Request->ReleaseRef()
1011       Переходит к следующей итерации — continue;
1014     Вызывает Batch.AddTail(Request)
1015     Операция — ++BatchCount
1018   Если (BatchCount > 0)
1020     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResolveRequest)
1021     Объявляет — FReadScopeLock _(BackendsLock);
1023     Объявляет — FIoRequestList Unresolved;
1024     Перебор — for (const FBackendAndPriority& Backend : Backends)
1026       Перебор — for (FIoRequestImpl& Request : Batch)
1028         Записывает в Request.Backend значение &Backend.Value.Get()
1030       Вызывает Backend.Value->ResolveIoRequests(MoveTemp(Batch), Unresolved)
1031       Записывает в Batch значение MoveTemp(Unresolved)
1032       Если (Batch.IsEmpty())
1034         Выходит из ближайшего цикла или switch — break;
1038     Записывает в Unresolved значение MoveTemp(Batch)
1040     Объявляет — int32 UnresolvedCount = 0;
1041     Цикл с условием — while (FIoRequestImpl* Request = Unresolved.PopHead())
1043       Вызывает check(Request->NextRequest == nullptr)
1044       Записывает в Request->Backend значение nullptr
1045       Вызывает TRACE_IOSTORE_REQUEST_UNRESOLVED(Request)
1046       Вызывает CompleteRequest(Request, EIoErrorCode::NotFound)
1047       Вызывает Request->ReleaseRef()
1048       Операция — UnresolvedCount++
1051     Вызывает check(UnresolvedCount <= BatchCount)
1052     Обновляет PendingIoRequestsCount операцией += с (BatchCount - UnresolvedCount)
```

<a id="sym-1194211"></a>

## FIoDispatcherImpl::Init

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1057 · function

```
bool FIoDispatcherImpl::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1057–1060

```
1059 Возвращает true
```

<a id="sym-1194212"></a>

## FIoDispatcherImpl::Run

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1062 · function

```
uint32 FIoDispatcherImpl::Run()
```

AST · строки 1062–1092

```
1064 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
1066 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/IODispatcher"))
1067 Цикл с условием — while (!bStopRequested)
1069   Если (PendingIoRequestsCount)
1071     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherWaitForIo)
1072     Вызывает DispatcherEvent->Wait()
1074   Иначе
1076     Вызывает DispatcherEvent->Wait()
1078   Вызывает ProcessIncomingRequests()
1079   Вызывает ProcessCompletedRequests()
1080   Цикл с условием — while(bTaskSchedulerOversubscribed.load(std::memory_order_relaxed))
1082     Записывает в bTaskSchedulerOversubscribed значение ChunkBlockDecoder.TryRetractAndExecuteDecodeTasks()
1086 Вызывает ProcessIncomingRequests()
1087 Цикл с условием — while (PendingIoRequestsCount > 0)
1089   Вызывает ProcessCompletedRequests()
1091 Возвращает 0
```

<a id="sym-1194213"></a>

## FIoDispatcherImpl::Stop

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1094 · function

```
void FIoDispatcherImpl::Stop()
```

AST · строки 1094–1098

```
1096 Записывает в bStopRequested значение true
1097 Вызывает DispatcherEvent->Trigger()
```

<a id="sym-1194214"></a>

## FIoDispatcher::FIoDispatcher

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1127 · function

```
FIoDispatcher::FIoDispatcher()
```

AST · строки 1127–1130

```
1128 Инициализирует — : Impl(new FIoDispatcherImpl(FGenericPlatformProcess::SupportsMultithreading()))
1129 Пустое тело функции.
```

<a id="sym-1194215"></a>

## FIoDispatcher::~FIoDispatcher

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1132 · function

```
FIoDispatcher::~FIoDispatcher()
```

AST · строки 1132–1135

```
1134 Операция — delete Impl
```

<a id="sym-1194216"></a>

## FIoDispatcher::Mount

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1138 · function

```
void FIoDispatcher::Mount(TSharedRef<IIoDispatcherBackend> Backend,int32 Priority)
```

Передаёт управление Impl->Mount с аргументами Backend, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает Impl->Mount(Backend, Priority)
```

<a id="sym-1194217"></a>

## FIoDispatcher::NewBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1144 · function

```
FIoBatch FIoDispatcher::NewBatch()
```

Возвращает результат FIoBatch с аргументами *Impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1147

```
1146 Возвращает FIoBatch(*Impl)
```

<a id="sym-1194218"></a>

## FIoDispatcher::OpenMapped

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1150 · function

```
TIoStatusOr<FIoMappedRegion> FIoDispatcher::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

Возвращает результат Impl->OpenMapped с аргументами ChunkId, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1150–1153

```
1152 Возвращает Impl->OpenMapped(ChunkId, Options)
```

<a id="sym-1194219"></a>

## FIoDispatcher::DoesChunkExist

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1157 · function

```
bool FIoDispatcher::DoesChunkExist(const FIoChunkId & ChunkId) const
```

Возвращает результат Impl->DoesChunkExist с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1160

```
1159 Возвращает Impl->DoesChunkExist(ChunkId)
```

<a id="sym-1194220"></a>

## FIoDispatcher::DoesChunkExist

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1163 · function

```
bool FIoDispatcher::DoesChunkExist(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange) const
```

Возвращает результат Impl->DoesChunkExist с аргументами ChunkId, ChunkRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает Impl->DoesChunkExist(ChunkId, ChunkRange)
```

<a id="sym-1194221"></a>

## FIoDispatcher::GetSizeForChunk

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1169 · function

```
TIoStatusOr<uint64> FIoDispatcher::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

Возвращает результат Impl->GetSizeForChunk с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает Impl->GetSizeForChunk(ChunkId)
```

<a id="sym-1194222"></a>

## FIoDispatcher::GetSizeForChunk

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1175 · function

```
TIoStatusOr<uint64> FIoDispatcher::GetSizeForChunk(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange,uint64 & OutAvailable) const
```

Возвращает результат Impl->GetSizeForChunk с аргументами ChunkId, ChunkRange, OutAvailable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1175–1178

```
1177 Возвращает Impl->GetSizeForChunk(ChunkId, ChunkRange, OutAvailable)
```

<a id="sym-1194223"></a>

## FIoDispatcher::MountContainerMeta

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1180 · function

```
void FIoDispatcher::MountContainerMeta(const FString & FilePath)
```

Передаёт управление Impl->MountContainerMeta с аргументами FilePath. Сам вызов записан как отдельная инструкция.

AST · строки 1180–1183

```
1182 Вызывает Impl->MountContainerMeta(FilePath)
```

<a id="sym-1194224"></a>

## FIoDispatcher::GetFilename

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1185 · function

```
FUtf8StringView FIoDispatcher::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName) const
```

Возвращает результат Impl->GetFilename с аргументами ChunkId, OutFilename, OutContainerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1185–1188

```
1187 Возвращает Impl->GetFilename(ChunkId, OutFilename, OutContainerName)
```

<a id="sym-1194225"></a>

## FIoDispatcher::GetTotalLoaded

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1191 · function

```
int64 FIoDispatcher::GetTotalLoaded() const
```

Возвращает результат Impl->GetTotalLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1191–1194

```
1193 Возвращает Impl->GetTotalLoaded()
```

<a id="sym-1194226"></a>

## FIoDispatcher::OnSignatureError

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1197 · function

```
FIoSignatureErrorDelegate & FIoDispatcher::OnSignatureError()
```

Возвращает результат Impl->OnSignatureError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1200

```
1199 Возвращает Impl->OnSignatureError()
```

<a id="sym-1194227"></a>

## FIoDispatcher::IsInitialized

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1203 · function

```
bool FIoDispatcher::IsInitialized()
```

Возвращает результат GIoDispatcher.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает GIoDispatcher.IsValid()
```

<a id="sym-1194228"></a>

## FIoDispatcher::Initialize

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1209 · function

```
FIoStatus FIoDispatcher::Initialize()
```

AST · строки 1209–1215

```
1211 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/IODispatcher"))
1212 Вызывает check(!GIoDispatcher)
1213 Записывает в GIoDispatcher значение MakeUnique<FIoDispatcher>()
1214 Возвращает FIoStatus::Ok
```

<a id="sym-1194229"></a>

## FIoDispatcher::InitializePostSettings

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1218 · function

```
void FIoDispatcher::InitializePostSettings()
```

AST · строки 1218–1223

```
1220 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/IODispatcher"))
1221 Вызывает check(GIoDispatcher)
1222 Вызывает GIoDispatcher->Impl->Initialize()
```

<a id="sym-1194230"></a>

## FIoDispatcher::Shutdown

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1226 · function

```
void FIoDispatcher::Shutdown()
```

AST · строки 1226–1229

```
1228 Объявляет — TUniquePtr<FIoDispatcher> LocalIoDispatcher(MoveTemp(GIoDispatcher));
```

<a id="sym-1194231"></a>

## FIoDispatcher::Get

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1232 · function

```
FIoDispatcher & FIoDispatcher::Get()
```

AST · строки 1232–1236

```
1234 Вызывает check(GIoDispatcher)
1235 Возвращает *GIoDispatcher
```

<a id="sym-1194232"></a>

## FIoBatch::FIoBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1240 · function

```
FIoBatch::FIoBatch(FIoDispatcherImpl & InDispatcher)
```

AST · строки 1240–1243

```
1241 Инициализирует — : Dispatcher(&InDispatcher)
1242 Пустое тело функции.
```

<a id="sym-1194233"></a>

## FIoBatch::FIoBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1245 · function

```
FIoBatch::FIoBatch()
```

AST · строки 1245–1248

```
1246 Инициализирует — : Dispatcher(GIoDispatcher.IsValid() ? GIoDispatcher->Impl : nullptr)
1247 Пустое тело функции.
```

<a id="sym-1194234"></a>

## FIoBatch::FIoBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1250 · function

```
FIoBatch::FIoBatch(FIoBatch && Other)
```

AST · строки 1250–1257

```
1252 Записывает в Dispatcher значение Other.Dispatcher
1253 Записывает в HeadRequest значение Other.HeadRequest
1254 Записывает в TailRequest значение Other.TailRequest
1255 Записывает в Other.HeadRequest значение nullptr
1256 Записывает в Other.TailRequest значение nullptr
```

<a id="sym-1194235"></a>

## FIoBatch::~FIoBatch

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1259 · function

```
FIoBatch::~FIoBatch()
```

AST · строки 1259–1268

```
1261 Объявляет — FIoRequestImpl* Request = HeadRequest;
1262 Цикл с условием — while (Request)
1264   Объявляет — FIoRequestImpl* NextRequest = Request->NextRequest;
1265   Вызывает Request->ReleaseRef()
1266   Записывает в Request значение NextRequest
```

<a id="sym-1194236"></a>

## FIoBatch::operator =

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1271 · function

```
FIoBatch & FIoBatch::operator =(FIoBatch && Other)
```

AST · строки 1271–1290

```
1273 Если (&Other == this)
1275   Возвращает *this
1277 Объявляет — FIoRequestImpl* Request = HeadRequest;
1278 Цикл с условием — while (Request)
1280   Объявляет — FIoRequestImpl* NextRequest = Request->NextRequest;
1281   Вызывает Request->ReleaseRef()
1282   Записывает в Request значение NextRequest
1284 Записывает в Dispatcher значение Other.Dispatcher
1285 Записывает в HeadRequest значение Other.HeadRequest
1286 Записывает в TailRequest значение Other.TailRequest
1287 Записывает в Other.HeadRequest значение nullptr
1288 Записывает в Other.TailRequest значение nullptr
1289 Возвращает *this
```

<a id="sym-1194237"></a>

## FIoBatch::ReadInternal

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1293 · function

```
FIoRequestImpl * FIoBatch::ReadInternal(const FIoChunkId & ChunkId,const FIoReadOptions & Options,int32 Priority)
```

AST · строки 1293–1311

```
1295 Объявляет — FIoRequestImpl* Request = Dispatcher->RequestAllocator->AllocRequest(ChunkId, Options);
1296 Записывает в Request->Priority значение Priority
1297 Вызывает Request->AddRef()
1298 Если (!HeadRequest)
1300   Вызывает check(!TailRequest)
1301   Записывает в HeadRequest значение TailRequest = Request
1303 Иначе
1305   Вызывает check(TailRequest)
1306   Записывает в TailRequest->NextRequest значение Request
1307   Записывает в TailRequest значение Request
1309 Вызывает TRACE_IOSTORE_REQUEST_CREATE(this, Request)
1310 Возвращает Request
```

<a id="sym-1194238"></a>

## FIoBatch::Read

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1314 · function

```
FIoRequest FIoBatch::Read(const FIoChunkId & ChunkId,FIoReadOptions Options,int32 Priority)
```

AST · строки 1314–1318

```
1316 Объявляет — FIoRequestImpl* Request = ReadInternal(ChunkId, Options, Priority);
1317 Возвращает FIoRequest(Request)
```

<a id="sym-1194239"></a>

## FIoBatch::ReadWithCallback

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1321 · function

```
FIoRequest FIoBatch::ReadWithCallback(const FIoChunkId & ChunkId,const FIoReadOptions & Options,int32 Priority,FIoReadCallback && Callback)
```

AST · строки 1321–1326

```
1323 Объявляет — FIoRequestImpl* Request = ReadInternal(ChunkId, Options, Priority);
1324 Записывает в Request->Callback значение MoveTemp(Callback)
1325 Возвращает FIoRequest(Request)
```

<a id="sym-1194240"></a>

## FIoBatch::Issue

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1329 · function

```
void FIoBatch::Issue()
```

Передаёт управление Dispatcher->IssueBatch с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1329–1332

```
1331 Вызывает Dispatcher->IssueBatch(*this)
```

<a id="sym-1194241"></a>

## FIoBatch::IssueWithCallback

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1335 · function

```
void FIoBatch::IssueWithCallback(TFunction<void ()> && Callback)
```

AST · строки 1335–1338

```
1337 Вызывает Dispatcher->IssueBatchWithCallback(*this, MoveTemp(Callback))
```

<a id="sym-1194242"></a>

## FIoBatch::IssueAndTriggerEvent

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1341 · function

```
void FIoBatch::IssueAndTriggerEvent(FEvent * Event)
```

Передаёт управление Dispatcher->IssueBatchAndTriggerEvent с аргументами *this, Event. Сам вызов записан как отдельная инструкция.

AST · строки 1341–1344

```
1343 Вызывает Dispatcher->IssueBatchAndTriggerEvent(*this, Event)
```

<a id="sym-1194243"></a>

## FIoBatch::IssueAndDispatchSubsequents

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1347 · function

```
void FIoBatch::IssueAndDispatchSubsequents(FGraphEventRef Event)
```

AST · строки 1347–1350

```
1349 Вызывает Dispatcher->IssueBatchAndDispatchSubsequents(*this, MoveTemp(Event))
```

<a id="sym-1194244"></a>

## FIoRequestImpl::CreateBuffer

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1354 · function

```
void FIoRequestImpl::CreateBuffer(uint64 Size)
```

AST · строки 1354–1366

```
1356 Если (void* TargetVa = Options.GetTargetVa())
1358   Вызывает Buffer.Emplace(FIoBuffer::Wrap, TargetVa, Size)
1360 Иначе
1362   Объявляет — UE::FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
1363   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AllocMemoryForRequest)
1364   Вызывает Buffer.Emplace(Size)
```

<a id="sym-1194245"></a>

## FIoRequestImpl::FreeRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1368 · function

```
void FIoRequestImpl::FreeRequest()
```

Передаёт управление Allocator.FreeRequest с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1368–1371

```
1370 Вызывает Allocator.FreeRequest(this)
```

<a id="sym-1194246"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1373 · function

```
FIoRequest::FIoRequest(FIoRequestImpl * InImpl)
```

AST · строки 1373–1380

```
1374 Инициализирует — : Impl(InImpl)
1376 Если (Impl)
1378   Вызывает Impl->AddRef()
```

<a id="sym-1194247"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1382 · function

```
FIoRequest::FIoRequest(const FIoRequest & Other)
```

AST · строки 1382–1389

```
1384 Если (Other.Impl)
1386   Записывает в Impl значение Other.Impl
1387   Вызывает Impl->AddRef()
```

<a id="sym-1194248"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1391 · function

```
FIoRequest::FIoRequest(FIoRequest && Other)
```

AST · строки 1391–1395

```
1393 Записывает в Impl значение Other.Impl
1394 Записывает в Other.Impl значение nullptr
```

<a id="sym-1194249"></a>

## FIoRequest::operator =

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1397 · function

```
FIoRequest & FIoRequest::operator =(const FIoRequest & Other)
```

Границы Ctags · строки 1397–1409

```
1399 Если (Other.Impl)
1401   Вызывает Other.Impl->AddRef()
1403 Если (Impl)
1405   Вызывает Impl->ReleaseRef()
1407 Записывает в Impl значение Other.Impl
1408 Возвращает *this
```

<a id="sym-1194250"></a>

## FIoRequest::operator =

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1411 · function

```
FIoRequest & FIoRequest::operator =(FIoRequest && Other)
```

Границы Ctags · строки 1411–1420

```
1413 Если (Impl)
1415   Вызывает Impl->ReleaseRef()
1417 Записывает в Impl значение Other.Impl
1418 Записывает в Other.Impl значение nullptr
1419 Возвращает *this
```

<a id="sym-1194251"></a>

## FIoRequest::~FIoRequest

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1422 · function

```
FIoRequest::~FIoRequest()
```

AST · строки 1422–1428

```
1424 Если (Impl)
1426   Вызывает Impl->ReleaseRef()
```

<a id="sym-1194252"></a>

## FIoRequest::Status

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1431 · function

```
FIoStatus FIoRequest::Status() const
```

AST · строки 1431–1441

```
1433 Если (Impl)
1435   Возвращает Impl->ErrorCode.Load()
1437 Иначе
1439   Возвращает FIoStatus::Invalid
```

<a id="sym-1194253"></a>

## FIoRequest::GetResult

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1444 · function

```
const FIoBuffer * FIoRequest::GetResult() const
```

AST · строки 1444–1461

```
1446 Если (!Impl)
1448   Возвращает nullptr
1450 Объявляет — FIoStatus Status(Impl->ErrorCode.Load());
1451 Вызывает check(Status.IsCompleted())
1452 Объявляет — TIoStatusOr<FIoBuffer> Result;
1453 Если (Status.IsOk())
1455   Возвращает &Impl->GetBuffer()
1457 Иначе
1459   Возвращает nullptr
```

<a id="sym-1194254"></a>

## FIoRequest::GetResultOrDie

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1464 · function

```
const FIoBuffer & FIoRequest::GetResultOrDie() const
```

AST · строки 1464–1479

```
1466 Объявляет — const FIoBuffer* Result = GetResult();
1467 Если (!Result)
1469   Если (Impl)
1471     Вызывает UE_LOGF(LogIoDispatcher, Fatal, "I/O Error '%ls' (IoChunkId='%ls', Type=%ls)", *Status().ToString(), *LexToString(Impl->ChunkId), *LexToString(Impl->ChunkId.GetChunkType()))
1473   Иначе
1475     Вызывает UE_LOGF(LogIoDispatcher, Fatal, "I/O Error '%ls'", *Status().ToString())
1478 Возвращает *Result
```

<a id="sym-1194255"></a>

## FIoRequest::Cancel

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1482 · function

```
void FIoRequest::Cancel()
```

AST · строки 1482–1490

```
1484 Если (!GIoDispatcher || !Impl)
1486   Завершает вызов без значения
1489 Вызывает GIoDispatcher->Impl->Cancel(Impl)
```

<a id="sym-1194256"></a>

## FIoRequest::UpdatePriority

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1493 · function

```
void FIoRequest::UpdatePriority(int32 NewPriority)
```

AST · строки 1493–1501

```
1495 Если (!GIoDispatcher || !Impl || Impl->Priority == NewPriority)
1497   Завершает вызов без значения
1499 Записывает в Impl->Priority значение NewPriority
1500 Вызывает GIoDispatcher->Impl->Reprioritize(Impl)
```

<a id="sym-1194257"></a>

## FIoRequest::Release

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1504 · function

```
void FIoRequest::Release()
```

AST · строки 1504–1511

```
1506 Если (Impl)
1508   Вызывает Impl->ReleaseRef()
1509   Записывает в Impl значение nullptr
```

<a id="sym-1194258"></a>

## FIoDispatcherInternal::HasPackageData

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1514 · function

```
bool FIoDispatcherInternal::HasPackageData()
```

AST · строки 1514–1521

```
1518 Объявляет — const FIoDispatcher& Dispatcher = FIoDispatcher::Get();
1519 Объявляет — static const bool HasScriptObjectsChunk = Dispatcher.DoesChunkExist(CreateIoChunkId(0, 0, EIoChunkType::ScriptObjects));
1520 Возвращает HasScriptObjectsChunk
```

<a id="sym-1194259"></a>

## FIoDispatcherInternal::MountContainerMeta

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1524 · function

```
void FIoDispatcherInternal::MountContainerMeta(const FString & FilePath)
```

AST · строки 1524–1527

```
1526 Вызывает FIoDispatcher::Get().MountContainerMeta(FilePath)
```

<a id="sym-1194260"></a>

## FIoDispatcherInternal::GetFilename

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1530 · function

```
FUtf8StringView FIoDispatcherInternal::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName)
```

AST · строки 1530–1533

```
1532 Возвращает FIoDispatcher::Get().GetFilename(ChunkId, OutFilename, OutContainerName)
```

<a id="sym-1194261"></a>

## FIoDispatcherInternal::GetDebugInfo

Source/Runtime/Core/Private/IO/IoDispatcher.cpp, строка 1536 · function

```
void FIoDispatcherInternal::GetDebugInfo(const FIoRequest & IoRequest,FIoRequestDebugInfo & OutDebugInfo)
```

AST · строки 1536–1542

```
1538 Если (IoRequest.Impl && IoRequest.Impl->Backend)
1540   Записывает в OutDebugInfo.BackendName значение IoRequest.Impl->Backend->GetName()
```

<a id="sym-1194262"></a>

## UE::FIoDispatcherChunkBlockDecoder::Enqueue

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 12 · function

```
void UE::FIoDispatcherChunkBlockDecoder::Enqueue(FIoChunkBlockDecodeRequest && DecodeRequest)
```

AST · строки 12–37

```
14 Вызывает check(DecodeRequest.IsValid())
16 Объявляет — FDecodeContext* Ctx = nullptr;
18 Объявляет — UE::TUniqueLock Lock(Mutex);
19 Если (NextFreeContext != nullptr)
21   Записывает в Ctx значение NextFreeContext
22   Записывает в NextFreeContext значение Ctx->Next
23   Записывает в Ctx->Next значение nullptr
24   Вызывает TRACE_COUNTER_DECREMENT(AvailableChunkDecoderWorkerCount)
26 Иначе
28   Вызывает QueueEntries.AddTail(QueueEntryAllocator.Construct(MoveTemp(DecodeRequest)))
29   Вызывает TRACE_COUNTER_INCREMENT(ChunkDecoderQueueCount)
33 Если (Ctx != nullptr)
35   Вызывает LaunchDecodeTask(*Ctx, MoveTemp(DecodeRequest))
```

<a id="sym-1194263"></a>

## UE::FIoDispatcherChunkBlockDecoder::Initialize

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 39 · function

```
void UE::FIoDispatcherChunkBlockDecoder::Initialize(uint32 InMaxWorkerCount,uint32 InMaxConsecutiveDecodeJobs,UE::Tasks::ETaskPriority InTaskPriority)
```

AST · строки 39–54

```
41 Записывает в MaxWorkerCount значение FMath::Clamp(InMaxWorkerCount, 1u, 16u)
42 Записывает в MaxConsecutiveDecodeJobs значение FMath::Clamp(InMaxConsecutiveDecodeJobs, 1u, 16u)
43 Записывает в TaskPriority значение InTaskPriority
45 Вызывает DecodeContexts.Reserve(MaxWorkerCount)
46 Вызывает DecodeContexts.SetNum(MaxWorkerCount)
48 Перебор — for (FDecodeContext& Ctx : DecodeContexts)
50   Записывает в Ctx.Next значение NextFreeContext
51   Записывает в NextFreeContext значение &Ctx
52   Вызывает TRACE_COUNTER_INCREMENT(AvailableChunkDecoderWorkerCount)
```

<a id="sym-1194264"></a>

## UE::FIoDispatcherChunkBlockDecoder::TryRetractAndExecuteDecodeTasks

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 56 · function

```
bool UE::FIoDispatcherChunkBlockDecoder::TryRetractAndExecuteDecodeTasks()
```

AST · строки 56–81

```
58 Объявляет — int32 ContextIndex = 0;
59 Объявляет — bool bOversubscribed = LowLevelTasks::FScheduler::Get().IsOversubscriptionLimitReached(TaskPriority);
61 Цикл с условием — while (bOversubscribed)
63   Объявляет — UE::Tasks::FTask Task;
65   Если (ContextIndex >= DecodeContexts.Num())
67     Возвращает false
69   Объявляет — UE::TUniqueLock Lock(Mutex);
70   Записывает в Task значение DecodeContexts[ContextIndex].Task
71   Операция — ContextIndex++
73   Если (Task.IsValid())
75     Вызывает Task.TryRetractAndExecute()
77   Записывает в bOversubscribed значение LowLevelTasks::FScheduler::Get().IsOversubscriptionLimitReached(TaskPriority)
80 Возвращает bOversubscribed
```

<a id="sym-1194265"></a>

## UE::FIoDispatcherChunkBlockDecoder::TryExecuteDecodeRequest

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 83 · function

```
bool UE::FIoDispatcherChunkBlockDecoder::TryExecuteDecodeRequest()
```

AST · строки 83–127

```
85 Объявляет — FQueueEntry* QueueEntry = nullptr;
87 Объявляет — UE::TUniqueLock Lock(Mutex);
88 Если (QueueEntry = QueueEntries.PopHead(); QueueEntry != nullptr)
90   Вызывает TRACE_COUNTER_DECREMENT(ChunkDecoderQueueCount)
94 Если (QueueEntry == nullptr)
96   Возвращает false
99 Объявляет — FIoChunkBlockDecodeRequest NextDecodeRequest;
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherDecodeBlock)
102 Вызывает ProcessDecodeRequest(MoveTemp(QueueEntry->Request), NextDecodeRequest)
105 Объявляет — bool bDequeueAndLaunchDecodeTasks = false;
107 Объявляет — UE::TUniqueLock Lock(Mutex);
108 Если (NextDecodeRequest.IsValid())
110   Записывает в QueueEntry->Request значение MoveTemp(NextDecodeRequest)
111   Вызывает QueueEntries.AddTail(QueueEntry)
112   Вызывает TRACE_COUNTER_INCREMENT(ChunkDecoderQueueCount)
114 Иначе
116   Вызывает QueueEntryAllocator.Destroy(QueueEntry)
118 Записывает в bDequeueAndLaunchDecodeTasks значение QueueEntries.IsEmpty() == false
121 Если (bDequeueAndLaunchDecodeTasks)
123   Вызывает TryDequeueAndLaunchDecodeTasks()
126 Возвращает true
```

<a id="sym-1194266"></a>

## UE::FIoDispatcherChunkBlockDecoder::TryDequeueAndLaunchDecodeTasks

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 129 · function

```
void UE::FIoDispatcherChunkBlockDecoder::TryDequeueAndLaunchDecodeTasks()
```

AST · строки 129–156

```
131 Цикл — for(;;)
133   Объявляет — FIoChunkBlockDecodeRequest DecodeRequest;
134   Объявляет — FDecodeContext* Ctx = nullptr;
136   Объявляет — UE::TUniqueLock Lock(Mutex);
137   Если (NextFreeContext == nullptr || QueueEntries.PeekHead() == nullptr)
139     Выходит из ближайшего цикла или switch — break;
142   Записывает в Ctx значение NextFreeContext
143   Записывает в NextFreeContext значение Ctx->Next
144   Записывает в Ctx->Next значение nullptr
146   Объявляет — FQueueEntry* QueueEntry = QueueEntries.PopHead();
147   Записывает в DecodeRequest значение MoveTemp(QueueEntry->Request)
148   Вызывает QueueEntryAllocator.Destroy(QueueEntry)
149   Вызывает TRACE_COUNTER_DECREMENT(ChunkDecoderQueueCount)
150   Вызывает TRACE_COUNTER_DECREMENT(AvailableChunkDecoderWorkerCount)
153   Вызывает check(DecodeRequest.IsValid())
154   Вызывает LaunchDecodeTask(*Ctx, MoveTemp(DecodeRequest))
```

<a id="sym-1194267"></a>

## UE::FIoDispatcherChunkBlockDecoder::LaunchDecodeTask

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 158 · function

```
void UE::FIoDispatcherChunkBlockDecoder::LaunchDecodeTask(FDecodeContext & Ctx,FIoChunkBlockDecodeRequest && DecodeRequest)
```

AST · строки 158–198

```
160 Объявляет — UE::Tasks::FTask PrevTask = MoveTemp(Ctx.Task);
161 Записывает в Ctx.Task значение UE::Tasks::Launch( TEXT("IoChunkDecodeBlockTask"), [this, &Ctx, DecodeRequest = MoveTemp(DecodeRequest)]() mutable { check(Ctx.Next == nullptr); check(DecodeRequest.IsValid()); uint32 ConsecutiveJobCount = 0; while (DecodeRequest.IsValid() && ConsecutiveJobCount <= MaxConsecutiveDecodeJobs) { TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherDecodeBlock); FIoChunkBlockDecodeRequest NextDecodeRequest; ProcessDecodeRequest(MoveTemp(DecodeRequest), NextDecodeRequest); DecodeRequest = MoveTemp(NextDecodeRequest); ++ConsecutiveJobCount; } bool bDequeueAndLaunchDecodeTasks = false; { UE::TUniqueLock Lock(Mutex); Ctx.Next = NextFreeContext; NextFreeContext = &Ctx; TRACE_COUNTER_INCREMENT(AvailableChunkDecoderWorkerCount); if (DecodeRequest.IsValid()) { QueueEntries.AddTail(QueueEntryAllocator.Construct(MoveTemp(DecodeRequest))); TRACE_COUNTER_INCREMENT(ChunkDecoderQueueCount); } bDequeueAndLaunchDecodeTasks = QueueEntries.IsEmpty() == false; } if (bDequeueAndLaunchDecodeTasks) { TryDequeueAndLaunchDecodeTasks(); } })
```

<a id="sym-1194268"></a>

## UE::FIoDispatcherChunkBlockDecoder::LaunchDecodeTask::__anonbb7130600102

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 164 · function

```
UE::FIoDispatcherChunkBlockDecoder::LaunchDecodeTask::__anonbb7130600102()
```

Лямбда AST · строки 164–197

```
163 Захват лямбды — [this, &Ctx, DecodeRequest = MoveTemp(DecodeRequest)]
165 Вызывает check(Ctx.Next == nullptr)
166 Вызывает check(DecodeRequest.IsValid())
168 Объявляет — uint32 ConsecutiveJobCount = 0;
169 Цикл с условием — while (DecodeRequest.IsValid() && ConsecutiveJobCount <= MaxConsecutiveDecodeJobs)
171   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IoDispatcherDecodeBlock)
172   Объявляет — FIoChunkBlockDecodeRequest NextDecodeRequest;
173   Вызывает ProcessDecodeRequest(MoveTemp(DecodeRequest), NextDecodeRequest)
174   Записывает в DecodeRequest значение MoveTemp(NextDecodeRequest)
175   Операция — ++ConsecutiveJobCount
178 Объявляет — bool bDequeueAndLaunchDecodeTasks = false;
180 Объявляет — UE::TUniqueLock Lock(Mutex);
181 Записывает в Ctx.Next значение NextFreeContext
182 Записывает в NextFreeContext значение &Ctx
183 Вызывает TRACE_COUNTER_INCREMENT(AvailableChunkDecoderWorkerCount)
185 Если (DecodeRequest.IsValid())
187   Вызывает QueueEntries.AddTail(QueueEntryAllocator.Construct(MoveTemp(DecodeRequest)))
188   Вызывает TRACE_COUNTER_INCREMENT(ChunkDecoderQueueCount)
190 Записывает в bDequeueAndLaunchDecodeTasks значение QueueEntries.IsEmpty() == false
193 Если (bDequeueAndLaunchDecodeTasks)
195   Вызывает TryDequeueAndLaunchDecodeTasks()
```

<a id="sym-1194269"></a>

## UE::FIoDispatcherChunkBlockDecoder::ProcessDecodeRequest

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.cpp, строка 200 · function

```
void UE::FIoDispatcherChunkBlockDecoder::ProcessDecodeRequest(FIoChunkBlockDecodeRequest && DecodeRequest,FIoChunkBlockDecodeRequest & OutNext)
```

AST · строки 200–206

```
202 Объявляет — FIoChunkBlockDecodeResult DecodeResult = FIoChunkEncoding::DecodeBlock(DecodeRequest.Params, DecodeRequest.EncodedBlock, DecodeRequest.DecodedBlock);
203 Объявляет — FIoBlockDecoded OnDecoded = MoveTemp(DecodeRequest.OnDecoded);
204 Вызывает check(OnDecoded.IsSet())
205 Вызывает OnDecoded(MoveTemp(DecodeResult), OutNext)
```

<a id="sym-1194270"></a>

## UE::FIoDispatcherChunkBlockDecoder::FQueueEntry::FQueueEntry

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 26 · function

```
UE::FIoDispatcherChunkBlockDecoder::FQueueEntry::FQueueEntry(FIoChunkBlockDecodeRequest && InRequest)
```

AST · строки 26–28

```
27 Инициализирует — : Request(MoveTemp(InRequest))
28 Пустое тело функции.
```

<a id="sym-1194271"></a>

## UE::FIoDispatcherChunkBlockDecoder::FIoDispatcherChunkBlockDecoder

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 38 · prototype

```
UE::FIoDispatcherChunkBlockDecoder::FIoDispatcherChunkBlockDecoder()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194272"></a>

## UE::FIoDispatcherChunkBlockDecoder::~FIoDispatcherChunkBlockDecoder

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 39 · prototype

```
UE::FIoDispatcherChunkBlockDecoder::~FIoDispatcherChunkBlockDecoder()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194273"></a>

## UE::FIoDispatcherChunkBlockDecoder::Enqueue

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 42 · prototype

```
void UE::FIoDispatcherChunkBlockDecoder::Enqueue(FIoChunkBlockDecodeRequest && DecodeRequest)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194262)

Комментарий исходника

```
IIoChunkBlockDecoder
```

<a id="sym-1194274"></a>

## UE::FIoDispatcherChunkBlockDecoder::Initialize

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 44 · prototype

```
void UE::FIoDispatcherChunkBlockDecoder::Initialize(uint32 MaxWorkerCount,uint32 MaxConsecutiveDecodeJobs,UE::Tasks::ETaskPriority TaskPriority)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194263)

<a id="sym-1194275"></a>

## UE::FIoDispatcherChunkBlockDecoder::TryRetractAndExecuteDecodeTasks

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 45 · prototype

```
bool UE::FIoDispatcherChunkBlockDecoder::TryRetractAndExecuteDecodeTasks()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194264)

<a id="sym-1194276"></a>

## UE::FIoDispatcherChunkBlockDecoder::TryExecuteDecodeRequest

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 46 · prototype

```
bool UE::FIoDispatcherChunkBlockDecoder::TryExecuteDecodeRequest()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194265)

<a id="sym-1194277"></a>

## UE::FIoDispatcherChunkBlockDecoder::TryDequeueAndLaunchDecodeTasks

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 47 · prototype

```
void UE::FIoDispatcherChunkBlockDecoder::TryDequeueAndLaunchDecodeTasks()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194266)

<a id="sym-1194278"></a>

## UE::FIoDispatcherChunkBlockDecoder::LaunchDecodeTask

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 50 · prototype

```
void UE::FIoDispatcherChunkBlockDecoder::LaunchDecodeTask(FDecodeContext & Ctx,FIoChunkBlockDecodeRequest && DecodeRequest)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194267)

<a id="sym-1194279"></a>

## UE::FIoDispatcherChunkBlockDecoder::ProcessDecodeRequest

Source/Runtime/Core/Private/IO/IoDispatcherChunkDecoder.h, строка 51 · prototype

```
void UE::FIoDispatcherChunkBlockDecoder::ProcessDecodeRequest(FIoChunkBlockDecodeRequest && DecodeRequest,FIoChunkBlockDecodeRequest & OutNext)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194269)

<a id="sym-1194280"></a>

## FIoHash::HashBuffer

Source/Runtime/Core/Private/IO/IoHash.cpp, строка 10 · function

```
FIoHash FIoHash::HashBuffer(const FCompositeBuffer & Buffer)
```

Возвращает результат FBlake3::HashBuffer с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FBlake3::HashBuffer(Buffer)
```

<a id="sym-1194281"></a>

## operator <<

Source/Runtime/Core/Private/IO/IoHash.cpp, строка 15 · function

```
FArchive & operator <<(FArchive & Ar,FIoHash & InHash)
```

Границы Ctags · строки 15–19

```
17 Вызывает Ar.Serialize(InHash.GetBytes(), sizeof(decltype(InHash.GetBytes())))
18 Возвращает Ar
```

<a id="sym-1194282"></a>

## LexToString

Source/Runtime/Core/Private/IO/IoHash.cpp, строка 21 · function

```
FString LexToString(const FIoHash & Hash)
```

AST · строки 21–29

```
23 Объявляет — FString Output;
24 Объявляет — TArray<TCHAR, FString::AllocatorType>& CharArray = Output.GetCharArray();
25 Вызывает CharArray.AddUninitialized(sizeof(FIoHash::ByteArray) * 2 + 1)
26 Вызывает UE::String::BytesToHexLower(Hash.GetBytes(), CharArray.GetData())
27 Записывает в CharArray.Last() значение TEXT('\0')
28 Возвращает Output
```

<a id="sym-1194283"></a>

## FIoHashBuilder::HashBuffer

Source/Runtime/Core/Private/IO/IoHash.cpp, строка 31 · function

```
FIoHash FIoHashBuilder::HashBuffer(const FCompositeBuffer & Buffer)
```

Возвращает результат FBlake3::HashBuffer с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FBlake3::HashBuffer(Buffer)
```

<a id="sym-1194284"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIoStatus,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1194285"></a>

## GetIoErrorText

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 23 · function

```
const TCHAR * GetIoErrorText(EIoErrorCode ErrorCode)
```

AST · строки 23–30

```
25 Если (ErrorCode >= EIoErrorCode::Last)
27   Возвращает GetIoErrorText_ErrorCodeText[static_cast<uint32>(EIoErrorCode::Unknown)]
29 Возвращает GetIoErrorText_ErrorCodeText[static_cast<uint32>(ErrorCode)]
```

<a id="sym-1194286"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 34 · function

```
FIoStatus::FIoStatus()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1194287"></a>

## FIoStatus::~FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 38 · function

```
FIoStatus::~FIoStatus()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1194288"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 42 · function

```
FIoStatus::FIoStatus(EIoErrorCode InErrorCode)
```

AST · строки 42–45

```
43 Инициализирует — : ErrorCode(InErrorCode)
44 Пустое тело функции.
```

<a id="sym-1194289"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 47 · function

```
FIoStatus::FIoStatus(EIoErrorCode InErrorCode,uint32 InSystemErrorCode)
```

AST · строки 47–51

```
48 Инициализирует — : ErrorCode(InErrorCode) , SystemErrorCode(InSystemErrorCode)
50 Пустое тело функции.
```

<a id="sym-1194290"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 53 · function

```
FIoStatus::FIoStatus(EIoErrorCode InErrorCode,const FStringView & InErrorMessage)
```

AST · строки 53–57

```
54 Инициализирует — : ErrorMessage(InErrorMessage) , ErrorCode(InErrorCode)
56 Пустое тело функции.
```

<a id="sym-1194291"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 59 · function

```
FIoStatus::FIoStatus(EIoErrorCode InErrorCode,uint32 InSystemErrorCode,const FStringView & InErrorMessage)
```

AST · строки 59–64

```
60 Инициализирует — : ErrorMessage(InErrorMessage) , ErrorCode(InErrorCode) , SystemErrorCode(InSystemErrorCode)
63 Пустое тело функции.
```

<a id="sym-1194292"></a>

## FIoStatus::operator =

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 66 · function

```
FIoStatus & FIoStatus::operator =(const FIoStatus & Other)
```

Границы Ctags · строки 66–73

```
68 Записывает в ErrorMessage значение Other.ErrorMessage
69 Записывает в ErrorCode значение Other.ErrorCode
70 Записывает в SystemErrorCode значение Other.SystemErrorCode
72 Возвращает *this
```

<a id="sym-1194293"></a>

## FIoStatus::operator =

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 75 · function

```
FIoStatus & FIoStatus::operator =(const EIoErrorCode InErrorCode)
```

Границы Ctags · строки 75–82

```
77 Вызывает ErrorMessage.Reset()
78 Записывает в ErrorCode значение InErrorCode
79 Записывает в SystemErrorCode значение 0
81 Возвращает *this
```

<a id="sym-1194294"></a>

## FIoStatus::operator ==

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 84 · function

```
bool FIoStatus::operator ==(const FIoStatus & Other) const
```

AST · строки 84–87

```
86 Возвращает ErrorMessage == Other.ErrorMessage && ErrorCode == Other.ErrorCode && SystemErrorCode == Other.SystemErrorCode
```

<a id="sym-1194295"></a>

## FIoStatus::ToString

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 89 · function

```
FString FIoStatus::ToString() const
```

AST · строки 89–105

```
91 Если (ErrorMessage.IsEmpty())
93   Если (LIKELY(SystemErrorCode == 0))
95     Возвращает FString::Format(TEXT("({0})"), { GetIoErrorText(ErrorCode) })
97   Возвращает FString::Format(TEXT("({0}, SystemErrorCode={1})"), { GetIoErrorText(ErrorCode), SystemErrorCode })
100 Если (LIKELY(SystemErrorCode == 0))
102   Возвращает FString::Format(TEXT("{0} ({1})"), { *ErrorMessage, GetIoErrorText(ErrorCode) })
104 Возвращает FString::Format(TEXT("{0} ({1}, SystemErrorCode={2})"), { *ErrorMessage, GetIoErrorText(ErrorCode), SystemErrorCode })
```

<a id="sym-1194296"></a>

## SerializeForLog

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 107 · function

```
void SerializeForLog(FCbWriter & Writer,const FIoStatus & Status)
```

AST · строки 107–120

```
109 Вызывает Writer.BeginObject()
111 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("IoStatus"))
113 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), Status.ToString())
115 Вызывает Writer.AddInteger(ANSITEXTVIEW("ErrorCode"), static_cast<uint32>(Status.ErrorCode))
116 Вызывает Writer.AddInteger(ANSITEXTVIEW("SystemErrorCode"), Status.SystemErrorCode)
117 Вызывает Writer.AddString(ANSITEXTVIEW("ErrorMessage"), *Status.ErrorMessage)
119 Вызывает Writer.EndObject()
```

<a id="sym-1194297"></a>

## StatusOrCrash

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 122 · function

```
void StatusOrCrash(const FIoStatus & Status)
```

AST · строки 122–125

```
124 Вызывает UE_LOGF(LogIoStatus, Fatal, "I/O Error '%ls'", *Status.ToString())
```

<a id="sym-1194298"></a>

## FIoStatusBuilder::FIoStatusBuilder

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 129 · function

```
FIoStatusBuilder::FIoStatusBuilder(EIoErrorCode InStatusCode)
```

AST · строки 129–133

```
130 Инициализирует — : StatusCode(InStatusCode) , SystemErrorCode(0)
132 Пустое тело функции.
```

<a id="sym-1194299"></a>

## FIoStatusBuilder::FIoStatusBuilder

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 135 · function

```
FIoStatusBuilder::FIoStatusBuilder(EIoErrorCode InStatusCode,uint32 InSystemErrorCode)
```

AST · строки 135–139

```
136 Инициализирует — : StatusCode(InStatusCode) , SystemErrorCode(InSystemErrorCode)
138 Пустое тело функции.
```

<a id="sym-1194300"></a>

## FIoStatusBuilder::~FIoStatusBuilder

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 141 · function

```
FIoStatusBuilder::~FIoStatusBuilder()
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1194301"></a>

## FIoStatusBuilder::operator FIoStatus

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 145 · function

```
FIoStatusBuilder::operator FIoStatus()
```

Возвращает результат FIoStatus с аргументами StatusCode, SystemErrorCode, Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–148

```
147 Возвращает FIoStatus(StatusCode, SystemErrorCode, Message)
```

<a id="sym-1194302"></a>

## FIoStatusBuilder::operator <<

Source/Runtime/Core/Private/IO/IoStatus.cpp, строка 150 · function

```
FIoStatusBuilder & FIoStatusBuilder::operator <<(FStringView String)
```

Границы Ctags · строки 150–155

```
152 Вызывает Message.Append(String)
154 Возвращает *this
```

<a id="sym-1194303"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogIoStore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1194304"></a>

## WriteArray

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 28 · function

```
bool WriteArray(IFileHandle * FileHandle,const ArrayType & Array)
```

AST · строки 28–31

```
30 Возвращает FileHandle->Write(reinterpret_cast<const uint8*>(Array.GetData()), Array.GetTypeSize() * Array.Num())
```

<a id="sym-1194305"></a>

## GetEngineCrypto

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 33 · function

```
IEngineCrypto * GetEngineCrypto()
```

AST · строки 33–49

```
35 Объявляет — static bool bFeaturesInitialized = false;
36 Объявляет — static TArray<IEngineCrypto*> Features;
37 Если (!bFeaturesInitialized)
39   Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
41   Если (!bFeaturesInitialized)
43     Записывает в Features значение IModularFeatures::Get().GetModularFeatureImplementations<IEngineCrypto>(IEngineCrypto::GetFeatureName())
44     Записывает в bFeaturesInitialized значение true
47 Вызывает checkf(Features.Num() > 0, TEXT("RSA functionality was used but no modular feature was registered to provide it. Please make sure your project has the PlatformCrypto plugin enabled!"))
48 Возвращает Features[0]
```

<a id="sym-1194306"></a>

## IsSigningEnabled

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 51 · function

```
bool IsSigningEnabled()
```

AST · строки 51–58

```
53 Ветка препроцессора — #if UE_BUILD_SHIPPING
54   Возвращает FCoreDelegates::GetPakSigningKeysDelegate().IsBound()
55   Ветка препроцессора — #else
56     Возвращает false
```

<a id="sym-1194307"></a>

## GetPublicSigningKey

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 60 · function

```
FRSAKeyHandle GetPublicSigningKey()
```

AST · строки 60–78

```
62 Объявляет — static FRSAKeyHandle PublicKey = InvalidRSAKeyHandle;
63 Объявляет — static bool bInitializedPublicKey = false;
64 Если (!bInitializedPublicKey)
66   Объявляет — TDelegate<void(TArray<uint8>&, TArray<uint8>&)>& Delegate = FCoreDelegates::GetPakSigningKeysDelegate();
67   Если (Delegate.IsBound())
69     Объявляет — TArray<uint8> Exponent;
70     Объявляет — TArray<uint8> Modulus;
71     Вызывает Delegate.Execute(Exponent, Modulus)
72     Записывает в PublicKey значение GetEngineCrypto()->CreateRSAKey(Exponent, TArray<uint8>(), Modulus)
74   Записывает в bInitializedPublicKey значение true
77 Возвращает PublicKey
```

<a id="sym-1194308"></a>

## CreateContainerSignature

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 80 · function

```
FIoStatus CreateContainerSignature(const FRSAKeyHandle PrivateKey,const FIoStoreTocHeader & TocHeader,TArrayView<const FSHAHash> BlockSignatureHashes,TArray<uint8> & OutTocSignature,TArray<uint8> & OutBlockSignature)
```

AST · строки 80–107

```
87 Если (PrivateKey == InvalidRSAKeyHandle)
89   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Invalid signing key"))
92 Объявляет — FSHAHash TocHash, BlocksHash;
94 Вызывает FSHA1::HashBuffer(reinterpret_cast<const uint8*>(&TocHeader), sizeof(FIoStoreTocHeader), TocHash.Hash)
95 Вызывает FSHA1::HashBuffer(BlockSignatureHashes.GetData(), BlockSignatureHashes.Num() * sizeof(FSHAHash), BlocksHash.Hash)
97 Объявляет — int32 BytesEncrypted = GetEngineCrypto()->EncryptPrivate(TArrayView<const uint8>(TocHash.Hash, UE_ARRAY_COUNT(FSHAHash::Hash)), OutTocSignature, PrivateKey);
99 Если (BytesEncrypted < 1)
101   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Failed to encrypt TOC signature"))
104 Записывает в BytesEncrypted значение GetEngineCrypto()->EncryptPrivate(TArrayView<const uint8>(BlocksHash.Hash, UE_ARRAY_COUNT(FSHAHash::Hash)), OutBlockSignature, PrivateKey)
106 Возвращает BytesEncrypted > 0 ? FIoStatus::Ok : FIoStatus(EIoErrorCode::SignatureError, TEXT("Failed to encrypt block signature"))
```

<a id="sym-1194309"></a>

## ValidateContainerSignature

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 109 · function

```
FIoStatus ValidateContainerSignature(const FRSAKeyHandle PublicKey,const FIoStoreTocHeader & TocHeader,TArrayView<const FSHAHash> BlockSignatureHashes,TArrayView<const uint8> TocSignature,TArrayView<const uint8> BlockSignature)
```

AST · строки 109–150

```
116 Если (PublicKey == InvalidRSAKeyHandle)
118   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Invalid signing key"))
121 Объявляет — TArray<uint8> DecryptedTocHash, DecryptedBlocksHash;
123 Объявляет — int32 BytesDecrypted = GetEngineCrypto()->DecryptPublic(TocSignature, DecryptedTocHash, PublicKey);
124 Если (BytesDecrypted != UE_ARRAY_COUNT(FSHAHash::Hash))
126   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Failed to decrypt TOC signature"))
129 Записывает в BytesDecrypted значение GetEngineCrypto()->DecryptPublic(BlockSignature, DecryptedBlocksHash, PublicKey)
130 Если (BytesDecrypted != UE_ARRAY_COUNT(FSHAHash::Hash))
132   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Failed to decrypt block signature"))
135 Объявляет — FSHAHash TocHash, BlocksHash;
136 Вызывает FSHA1::HashBuffer(reinterpret_cast<const uint8*>(&TocHeader), sizeof(FIoStoreTocHeader), TocHash.Hash)
137 Вызывает FSHA1::HashBuffer(BlockSignatureHashes.GetData(), BlockSignatureHashes.Num() * sizeof(FSHAHash), BlocksHash.Hash)
139 Если (FMemory::Memcmp(DecryptedTocHash.GetData(), TocHash.Hash, DecryptedTocHash.Num()) != 0)
141   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Invalid TOC signature"))
144 Если (FMemory::Memcmp(DecryptedBlocksHash.GetData(), BlocksHash.Hash, DecryptedBlocksHash.Num()) != 0)
146   Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Invalid block signature"))
149 Возвращает FIoStatus::Ok
```

<a id="sym-1194310"></a>

## FIoStoreTocReader::FIoStoreTocReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 155 · function

```
FIoStoreTocReader::FIoStoreTocReader()
```

AST · строки 155–158

```
157 Вызывает FMemory::Memzero(&Toc.Header, sizeof(FIoStoreTocHeader))
```

<a id="sym-1194311"></a>

## FIoStoreTocReader::~FIoStoreTocReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 159 · prototype

```
FIoStoreTocReader::~FIoStoreTocReader()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194312"></a>

## FIoStoreTocReader::Read

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 161 · function

```
FIoStatus FIoStoreTocReader::Read(const TCHAR * TocFilePath,const TMap<FGuid,FAES::FAESKey> & DecryptionKeys)
```

AST · строки 161–205

```
163 Объявляет — FIoStatus TocStatus = FIoStoreTocResourceView::Read(TocFilePath, EIoStoreTocReadOptions::ReadAll, Toc, TocStorage);
164 Если (!TocStatus.IsOk())
166   Возвращает TocStatus
169 Вызывает ChunkIdToIndex.Empty(Toc.ChunkIds.Num())
171 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Toc.ChunkIds.Num(); ++ChunkIndex)
173   Вызывает ChunkIdToIndex.Add(Toc.ChunkIds[ChunkIndex], ChunkIndex)
176 Если (EnumHasAnyFlags(Toc.Header.ContainerFlags, EIoContainerFlags::Encrypted))
178   Объявляет — const FAES::FAESKey* FindKey = DecryptionKeys.Find(Toc.Header.EncryptionKeyGuid);
179   Если (!FindKey)
181     Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Missing decryption key for IoStore container file '") << TocFilePath << TEXT("'")
183   Записывает в DecryptionKey значение *FindKey
186 Если (EnumHasAnyFlags(Toc.Header.ContainerFlags, EIoContainerFlags::Indexed) && Toc.DirectoryIndexBuffer.Num() > 0)
189   Объявляет — FIoStatus DirectoryIndexStatus = DirectoryIndexReader.Initialize(Toc.DirectoryIndexBuffer, DecryptionKey);
190   Если (!DirectoryIndexStatus.IsOk())
192     Возвращает DirectoryIndexStatus
194   Вызывает DirectoryIndexReader.IterateDirectoryIndex( FIoDirectoryIndexHandle::RootDirectory(), TEXT(""), [this](FStringView Filename, uint32 TocEntryIndex) -> bool { AddFileName(TocEntryIndex, Filename); return true; })
204 Возвращает TocStatus
```

<a id="sym-1194313"></a>

## FIoStoreTocReader::Read::__anon7c9953d70102

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 198 · function

```
bool FIoStoreTocReader::Read::__anon7c9953d70102(FStringView Filename, uint32 TocEntryIndex)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [this]
199 Вызывает AddFileName(TocEntryIndex, Filename)
200 Возвращает true
```

<a id="sym-1194314"></a>

## FIoStoreTocReader::GetTocResource

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 208 · function

```
const FIoStoreTocResourceView & FIoStoreTocReader::GetTocResource() const
```

Границы Ctags · строки 208–211

```
210 Возвращает Toc
```

<a id="sym-1194315"></a>

## FIoStoreTocReader::GetDecryptionKey

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 213 · function

```
const FAES::FAESKey & FIoStoreTocReader::GetDecryptionKey() const
```

Границы Ctags · строки 213–216

```
215 Возвращает DecryptionKey
```

<a id="sym-1194316"></a>

## FIoStoreTocReader::GetDirectoryIndexReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 218 · function

```
const FIoDirectoryIndexReader & FIoStoreTocReader::GetDirectoryIndexReader() const
```

Границы Ctags · строки 218–221

```
220 Возвращает DirectoryIndexReader
```

<a id="sym-1194317"></a>

## FIoStoreTocReader::GetTocEntryIndex

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 223 · function

```
const int32 * FIoStoreTocReader::GetTocEntryIndex(const FIoChunkId & ChunkId) const
```

Возвращает результат ChunkIdToIndex.Find с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает ChunkIdToIndex.Find(ChunkId)
```

<a id="sym-1194318"></a>

## FIoStoreTocReader::GetOffsetAndLength

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 228 · function

```
const FIoOffsetAndLength * FIoStoreTocReader::GetOffsetAndLength(const FIoChunkId & ChunkId) const
```

AST · строки 228–236

```
230 Если (const int32* Index = ChunkIdToIndex.Find(ChunkId))
232   Возвращает &Toc.ChunkOffsetLengths[*Index]
235 Возвращает nullptr
```

<a id="sym-1194319"></a>

## FIoStoreTocReader::GetTocChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 238 · function

```
FIoStoreTocChunkInfo FIoStoreTocReader::GetTocChunkInfo(int32 TocEntryIndex) const
```

AST · строки 238–253

```
240 Объявляет — FIoStoreTocChunkInfo ChunkInfo = Toc.GetTocChunkInfo(TocEntryIndex);
242 Если (const FString* FileName = IndexToFileName.Find(TocEntryIndex); FileName != nullptr)
244   Записывает в ChunkInfo.FileName значение *FileName
245   Записывает в ChunkInfo.bHasValidFileName значение true
247 Иначе
249   Записывает в ChunkInfo.FileName значение FString::Printf(TEXT("<%s>"), *LexToString(ChunkInfo.ChunkType))
250   Записывает в ChunkInfo.bHasValidFileName значение false
252 Возвращает ChunkInfo
```

<a id="sym-1194320"></a>

## FIoStoreTocReader::AddFileName

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 256 · function

```
void FIoStoreTocReader::AddFileName(int32 TocEntryIndex,FStringView Filename)
```

AST · строки 256–259

```
258 Вызывает IndexToFileName.Add(TocEntryIndex, FString(Filename))
```

<a id="sym-1194321"></a>

## IIoStoreTocReader::~IIoStoreTocReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 269 · prototype

```
IIoStoreTocReader::~IIoStoreTocReader()
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194322"></a>

## IIoStoreTocReader::ReadFromDisk

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 271 · function

```
TIoStatusOr<TUniquePtr<IIoStoreTocReader>> IIoStoreTocReader::ReadFromDisk(const TCHAR * TocFilePath,const TMap<FGuid,FAES::FAESKey> & DecryptionKeys)
```

AST · строки 271–280

```
273 Объявляет — TUniquePtr<IIoStoreTocReader> TocReader = MakeUnique<FIoStoreTocReader>();
274 Объявляет — FIoStatus Result = ((FIoStoreTocReader*)TocReader.Get())->Read(TocFilePath, DecryptionKeys);
275 Если (Result != FIoStatus::Ok)
277   Возвращает Result
279 Возвращает TocReader
```

<a id="sym-1194323"></a>

## GetTocChunkInfoInternal

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 283 · function

```
FIoStoreTocChunkInfo GetTocChunkInfoInternal(const T & Toc,int32 TocEntryIndex)
```

AST · строки 283–321

```
285 Объявляет — const FIoStoreTocEntryMeta& Meta = Toc.ChunkMetas[TocEntryIndex];
286 Объявляет — const FIoOffsetAndLength& OffsetLength = Toc.ChunkOffsetLengths[TocEntryIndex];
288 Объявляет — const bool bIsContainerCompressed = EnumHasAnyFlags(Toc.Header.ContainerFlags, EIoContainerFlags::Compressed);
290 Объявляет — FIoStoreTocChunkInfo ChunkInfo;
291 Записывает в ChunkInfo.Id значение Toc.ChunkIds[TocEntryIndex]
292 Записывает в ChunkInfo.ChunkType значение ChunkInfo.Id.GetChunkType()
293 Записывает в ChunkInfo.ChunkHash значение Meta.ChunkHash
294 Записывает в ChunkInfo.bHasValidFileName значение false
295 Записывает в ChunkInfo.bIsCompressed значение EnumHasAnyFlags(Meta.Flags, FIoStoreTocEntryMetaFlags::Compressed)
296 Записывает в ChunkInfo.bIsMemoryMapped значение EnumHasAnyFlags(Meta.Flags, FIoStoreTocEntryMetaFlags::MemoryMapped)
297 Записывает в ChunkInfo.bForceUncompressed значение bIsContainerCompressed && !EnumHasAnyFlags(Meta.Flags, FIoStoreTocEntryMetaFlags::Compressed)
298 Записывает в ChunkInfo.Offset значение OffsetLength.GetOffset()
299 Записывает в ChunkInfo.Size значение OffsetLength.GetLength()
301 Объявляет — const uint64 CompressionBlockSize = Toc.Header.CompressionBlockSize;
302 Объявляет — int32 FirstBlockIndex = int32(ChunkInfo.Offset / CompressionBlockSize);
303 Объявляет — int32 LastBlockIndex = int32((Align(ChunkInfo.Offset + ChunkInfo.Size, CompressionBlockSize) - 1) / CompressionBlockSize);
305 Записывает в ChunkInfo.NumCompressedBlocks значение LastBlockIndex - FirstBlockIndex + 1
306 Записывает в ChunkInfo.OffsetOnDisk значение Toc.CompressionBlocks[FirstBlockIndex].GetOffset()
307 Записывает в ChunkInfo.CompressedSize значение 0
308 Записывает в ChunkInfo.PartitionIndex значение -1
309 Записывает в ChunkInfo.SizeOnDisk значение 0
310 Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
312   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = Toc.CompressionBlocks[BlockIndex];
313   Обновляет ChunkInfo.CompressedSize операцией += с CompressionBlock.GetCompressedSize()
314   Обновляет ChunkInfo.SizeOnDisk операцией += с Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize)
315   Если (ChunkInfo.PartitionIndex < 0)
317     Записывает в ChunkInfo.PartitionIndex значение int32(CompressionBlock.GetOffset() / Toc.Header.PartitionSize)
320 Возвращает ChunkInfo
```

<a id="sym-1194324"></a>

## FIoStoreTocResourceView::GetTocChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 323 · function

```
FIoStoreTocChunkInfo FIoStoreTocResourceView::GetTocChunkInfo(int32 TocEntryIndex) const
```

Возвращает результат GetTocChunkInfoInternal с аргументами *this, TocEntryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает GetTocChunkInfoInternal(*this, TocEntryIndex)
```

<a id="sym-1194325"></a>

## FIoStoreReaderImpl::FIoStoreReaderImpl

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 331 · function

```
FIoStoreReaderImpl::FIoStoreReaderImpl()
```

AST · строки 331–334

```
332 Пустое тело функции.
```

<a id="sym-1194326"></a>

## FIoStoreReaderImpl::FContainerFileAccess::FContainerFileAccess

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 353 · function

```
FIoStoreReaderImpl::FContainerFileAccess::FContainerFileAccess(IPlatformFile & Ipf,const TCHAR * ContainerFileName)
```

AST · строки 353–364

```
355 Записывает в bValid значение true
356 Цикл — for (uint32 i=0; i < NumHandlesPerFile; i++)
358   Записывает в Handle[i] значение Ipf.OpenRead(ContainerFileName)
359   Если (Handle[i] == nullptr)
361     Записывает в bValid значение false
```

<a id="sym-1194327"></a>

## FIoStoreReaderImpl::FContainerFileAccess::~FContainerFileAccess

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 366 · function

```
FIoStoreReaderImpl::FContainerFileAccess::~FContainerFileAccess()
```

AST · строки 366–376

```
368 Цикл — for (int32 Index = 0; Index < NumHandlesPerFile; Index++)
370   Если (Handle[Index] != nullptr)
372     Операция — delete Handle[Index]
373     Записывает в Handle[Index] значение nullptr
```

<a id="sym-1194328"></a>

## FIoStoreReaderImpl::FContainerFileAccess::IsValid

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 378 · function

```
bool FIoStoreReaderImpl::FContainerFileAccess::IsValid() const
```

AST · строки 378–378

```
378 Возвращает bValid
```

<a id="sym-1194329"></a>

## FIoStoreReaderImpl::StartAsyncRead

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 383 · function

```
UE::Tasks::FTask FIoStoreReaderImpl::StartAsyncRead(int32 InPartitionIndex,int64 InPartitionOffset,int64 InReadAmount,uint8 * OutBuffer,std::atomic_bool * OutSuccess) const
```

AST · строки 383–414

```
385 Возвращает UE::Tasks::Launch(TEXT("FIoStoreReader_AsyncRead"), [this, InPartitionIndex, InPartitionOffset, OutBuffer, InReadAmount, OutSuccess]() mutable { FContainerFileAccess* ContainerFileAccess = this->ContainerFileAccessors[InPartitionIndex].Get(); // Round robin between the file handles. Since we are always reading blocks, everything is ~roughly~ the same // size so we don't have to worry about a single huge read backing up one handle.
			uint32 OurIndex = ContainerFileAccess->NextHandleIndex.fetch_add(1);
			OurIndex %= NumHandlesPerFile;

			// Each file handle can only be touched by one task at a time. We use an OS lock so that the OS scheduler
			// knows we're in a wait state and who we're waiting on. // // CAUTION if any overload of IFileHandle launches tasks (... unlikely ...) this could deadlock if NumHandlesPerFile is more // than the number of worker threads, as the OS lock will not do task retraction. { TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader_StartAsyncRead_Lock); ContainerFileAccess->HandleLock[OurIndex].Lock(); } bool bReadSucceeded; { TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader_StartAsyncRead_SeekAndRead); ContainerFileAccess->Handle[OurIndex]->Seek(InPartitionOffset); bReadSucceeded = ContainerFileAccess->Handle[OurIndex]->Read(OutBuffer, InReadAmount); } OutSuccess->store(bReadSucceeded); ContainerFileAccess->HandleLock[OurIndex].Unlock(); })
```

<a id="sym-1194330"></a>

## FIoStoreReaderImpl::StartAsyncRead::__anon7c9953d70202

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 386 · function

```
FIoStoreReaderImpl::StartAsyncRead::__anon7c9953d70202()
```

Лямбда AST · строки 386–413

```
385 Захват лямбды — [this, InPartitionIndex, InPartitionOffset, OutBuffer, InReadAmount, OutSuccess]
387 Объявляет — FContainerFileAccess* ContainerFileAccess = this->ContainerFileAccessors[InPartitionIndex].Get();
391 Объявляет — uint32 OurIndex = ContainerFileAccess->NextHandleIndex.fetch_add(1);
392 Обновляет OurIndex операцией %= с NumHandlesPerFile
400 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader_StartAsyncRead_Lock)
401 Вызывает ContainerFileAccess->HandleLock[OurIndex].Lock()
404 Объявляет — bool bReadSucceeded;
406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader_StartAsyncRead_SeekAndRead)
407 Вызывает ContainerFileAccess->Handle[OurIndex]->Seek(InPartitionOffset)
408 Записывает в bReadSucceeded значение ContainerFileAccess->Handle[OurIndex]->Read(OutBuffer, InReadAmount)
411 Вызывает OutSuccess->store(bReadSucceeded)
412 Вызывает ContainerFileAccess->HandleLock[OurIndex].Unlock()
```

<a id="sym-1194331"></a>

## FIoStoreReaderImpl::Initialize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 416 · function

```
FIoStatus FIoStoreReaderImpl::Initialize(FStringView InContainerPath,const TMap<FGuid,FAES::FAESKey> & InDecryptionKeys)
```

AST · строки 416–459

```
418 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader::Initialize)
419 Записывает в ContainerPath значение InContainerPath
421 Объявляет — TStringBuilder<256> TocFilePath;
422 Вызывает TocFilePath.Append(InContainerPath)
423 Вызывает TocFilePath.Append(TEXT(".utoc"))
426 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader::ReadToc)
427 Объявляет — FIoStatus TocStatus = TocReader.Read(*TocFilePath, InDecryptionKeys);
428 Если (!TocStatus.IsOk())
430   Возвращает TocStatus
435 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreReader::GenerateContainerFileAccessors)
436 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
438 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
439 Вызывает ContainerFileAccessors.Reserve(TocResource.Header.PartitionCount)
440 Цикл — for (uint32 PartitionIndex = 0; PartitionIndex < TocResource.Header.PartitionCount; ++PartitionIndex)
442   Объявляет — TStringBuilder<256> ContainerFilePath;
443   Вызывает ContainerFilePath.Append(InContainerPath)
444   Если (PartitionIndex > 0)
446     Вызывает ContainerFilePath.Append(FString::Printf(TEXT("_s%d"), PartitionIndex))
448   Вызывает ContainerFilePath.Append(TEXT(".ucas"))
450   Вызывает ContainerFileAccessors.Emplace(new FContainerFileAccess(Ipf, *ContainerFilePath))
451   Если (ContainerFileAccessors.Last().IsValid() == false)
453     Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open IoStore container file '") << *TocFilePath << TEXT("'")
458 Возвращает FIoStatus::Ok
```

<a id="sym-1194332"></a>

## FIoStoreReaderImpl::GetContainerId

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 461 · function

```
FIoContainerId FIoStoreReaderImpl::GetContainerId() const
```

AST · строки 461–464

```
463 Возвращает TocReader.GetTocResource().Header.ContainerId
```

<a id="sym-1194333"></a>

## FIoStoreReaderImpl::GetVersion

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 466 · function

```
uint32 FIoStoreReaderImpl::GetVersion() const
```

AST · строки 466–469

```
468 Возвращает TocReader.GetTocResource().Header.Version
```

<a id="sym-1194334"></a>

## FIoStoreReaderImpl::GetContainerFlags

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 471 · function

```
EIoContainerFlags FIoStoreReaderImpl::GetContainerFlags() const
```

AST · строки 471–474

```
473 Возвращает TocReader.GetTocResource().Header.ContainerFlags
```

<a id="sym-1194335"></a>

## FIoStoreReaderImpl::GetEncryptionKeyGuid

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 476 · function

```
FGuid FIoStoreReaderImpl::GetEncryptionKeyGuid() const
```

AST · строки 476–479

```
478 Возвращает TocReader.GetTocResource().Header.EncryptionKeyGuid
```

<a id="sym-1194336"></a>

## FIoStoreReaderImpl::GetContainerName

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 481 · function

```
FString FIoStoreReaderImpl::GetContainerName() const
```

Возвращает результат FPaths::GetBaseFilename с аргументами ContainerPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает FPaths::GetBaseFilename(ContainerPath)
```

<a id="sym-1194337"></a>

## FIoStoreReaderImpl::GetChunkCount

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 486 · function

```
int32 FIoStoreReaderImpl::GetChunkCount() const
```

AST · строки 486–489

```
488 Возвращает TocReader.GetTocResource().ChunkIds.Num()
```

<a id="sym-1194338"></a>

## FIoStoreReaderImpl::EnumerateChunks

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 491 · function

```
void FIoStoreReaderImpl::EnumerateChunks(TFunction<bool (FIoStoreTocChunkInfo &&)> && Callback) const
```

AST · строки 491–503

```
493 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
495 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < TocResource.ChunkIds.Num(); ++ChunkIndex)
497   Объявляет — FIoStoreTocChunkInfo ChunkInfo = TocReader.GetTocChunkInfo(ChunkIndex);
498   Если (!Callback(MoveTemp(ChunkInfo)))
500     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1194339"></a>

## FIoStoreReaderImpl::GetChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 505 · function

```
TIoStatusOr<FIoStoreTocChunkInfo> FIoStoreReaderImpl::GetChunkInfo(const FIoChunkId & ChunkId) const
```

AST · строки 505–516

```
507 Объявляет — const int32* TocEntryIndex = TocReader.GetTocEntryIndex(ChunkId);
508 Если (TocEntryIndex)
510   Возвращает TocReader.GetTocChunkInfo(*TocEntryIndex)
512 Иначе
514   Возвращает FIoStatus(EIoErrorCode::UnknownChunkID, FString::Printf(TEXT("Unknown chunk ID '%s'"), *LexToString(ChunkId)))
```

<a id="sym-1194340"></a>

## FIoStoreReaderImpl::GetChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 518 · function

```
TIoStatusOr<FIoStoreTocChunkInfo> FIoStoreReaderImpl::GetChunkInfo(const uint32 TocEntryIndex) const
```

AST · строки 518–530

```
520 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
522 Если (TocEntryIndex < uint32(TocResource.ChunkIds.Num()))
524   Возвращает TocReader.GetTocChunkInfo(TocEntryIndex)
526 Иначе
528   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Invalid TocEntryIndex"))
```

<a id="sym-1194341"></a>

## FIoStoreReaderImpl::ReadAsync

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 532 · function

```
UE::Tasks::TTask<TIoStatusOr<FIoBuffer>> FIoStoreReaderImpl::ReadAsync(const FIoChunkId & ChunkId,const FIoReadOptions & Options) const
```

AST · строки 532–679

```
534 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadChunkAsync)
536 Операция — struct FState { TArray64<uint8> CompressedBuffer; uint64 CompressedSize = 0; uint64 UncompressedSize = 0; TOptional<FIoBuffer> UncompressedBuffer; std::atomic_bool bReadSucceeded {false}; std::atomic_bool bUncompressFailed { false }; }
546 Объявляет — const FIoOffsetAndLength* OffsetAndLength = TocReader.GetOffsetAndLength(ChunkId);
547 Если (!OffsetAndLength )
551   Возвращает UE::Tasks::Launch(TEXT("FIoStoreRead_Error"), [ChunkId] { return TIoStatusOr<FIoBuffer>(FIoStatus(EIoErrorCode::UnknownChunkID, FString::Printf(TEXT("Unknown chunk ID '%s'"), *LexToString(ChunkId)))); }, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline)
557 Объявляет — const uint64 RequestedOffset = Options.GetOffset();
558 Объявляет — const uint64 ResolvedOffset = OffsetAndLength->GetOffset() + RequestedOffset;
559 Объявляет — const uint64 ResolvedSize = RequestedOffset <= OffsetAndLength->GetLength() ? FMath::Min(Options.GetSize(), OffsetAndLength->GetLength() - RequestedOffset) : 0;
560 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
561 Объявляет — const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize;
562 Объявляет — const int32 FirstBlockIndex = int32(ResolvedOffset / CompressionBlockSize);
563 Объявляет — const int32 LastBlockIndex = int32((Align(ResolvedOffset + ResolvedSize, CompressionBlockSize) - 1) / CompressionBlockSize);
564 Объявляет — const int32 BlockCount = LastBlockIndex - FirstBlockIndex + 1;
565 Если (!BlockCount)
569   Возвращает UE::Tasks::Launch(TEXT("FIoStoreRead_Empty"), [] { return TIoStatusOr<FIoBuffer>(); }, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline)
574 Объявляет — const FIoStoreTocCompressedBlockEntry& FirstBlock = TocResource.CompressionBlocks[FirstBlockIndex];
575 Объявляет — const FIoStoreTocCompressedBlockEntry& LastBlock = TocResource.CompressionBlocks[LastBlockIndex];
576 Объявляет — const int32 PartitionIndex = static_cast<int32>(FirstBlock.GetOffset() / TocResource.Header.PartitionSize);
577 Вызывает check(static_cast<int32>(LastBlock.GetOffset() / TocResource.Header.PartitionSize) == PartitionIndex)
578 Объявляет — const uint64 ReadStartOffset = FirstBlock.GetOffset() % TocResource.Header.PartitionSize;
579 Объявляет — const uint64 ReadEndOffset = (LastBlock.GetOffset() + Align(LastBlock.GetCompressedSize(), FAES::AESBlockSize)) % TocResource.Header.PartitionSize;
580 Объявляет — FState* State = new FState();
581 Записывает в State->CompressedSize значение ReadEndOffset - ReadStartOffset
582 Записывает в State->UncompressedSize значение ResolvedSize
583 Вызывает State->CompressedBuffer.AddUninitialized(State->CompressedSize)
584 Вызывает State->UncompressedBuffer.Emplace(State->UncompressedSize)
586 Объявляет — UE::Tasks::FTask ReadJob = StartAsyncRead(PartitionIndex, ReadStartOffset, (int32)State->CompressedSize, State->CompressedBuffer.GetData(), &State->bReadSucceeded);
588 Объявляет — UE::Tasks::TTask<TIoStatusOr<FIoBuffer>> ReturnTask = UE::Tasks::Launch(TEXT("FIoStoreReader::AsyncRead"), [this, State, PartitionIndex, CompressionBlockSize, ResolvedOffset, FirstBlockIndex, LastBlockIndex, ResolvedSize, ReadStartOffset, &TocResource]() { UE::Tasks::FTaskEvent DecompressionDoneEvent(TEXT("FIoStoreReader::DecompressionDone")); uint64 CompressedSourceOffset = 0; uint64 UncompressedDestinationOffset = 0; uint64 OffsetInBlock = ResolvedOffset % CompressionBlockSize; uint64 RemainingSize = ResolvedSize; for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex) { UE::Tasks::FTask DecompressBlockTask = UE::Tasks::Launch(TEXT("FIoStoreReader::Decompress"), [this, State, BlockIndex, CompressedSourceOffset, UncompressedDestinationOffset, OffsetInBlock, RemainingSize]() { if (State->bReadSucceeded) { uint8* CompressedSource = State->CompressedBuffer.GetData() + CompressedSourceOffset; uint8* UncompressedDestination = State->UncompressedBuffer->Data() + UncompressedDestinationOffset; const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource(); const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex]; const uint32 RawSize = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize); const uint32 UncompressedSize = CompressionBlock.GetUncompressedSize(); FName CompressionMethod = TocResource.CompressionMethods[CompressionBlock.GetCompressionMethodIndex()]; if (EnumHasAnyFlags(TocResource.Header.ContainerFlags, EIoContainerFlags::Encrypted)) { TRACE_CPUPROFILER_EVENT_SCOPE(Decrypt); check(CompressedSource + RawSize <= State->CompressedBuffer.GetData() + State->CompressedSize); FAES::DecryptData(CompressedSource, RawSize, TocReader.GetDecryptionKey()); } if (CompressionMethod.IsNone()) { check(UncompressedDestination + UncompressedSize - OffsetInBlock <= State->UncompressedBuffer->Data() + State->UncompressedBuffer->DataSize()); FMemory::Memcpy(UncompressedDestination, CompressedSource + OffsetInBlock, UncompressedSize - OffsetInBlock); } else { bool bUncompressed; if (OffsetInBlock || RemainingSize < UncompressedSize) { TArray<uint8> TempBuffer; TempBuffer.SetNumUninitialized(UncompressedSize); bUncompressed = FCompression::UncompressMemory(CompressionMethod, TempBuffer.GetData(), UncompressedSize, CompressedSource, CompressionBlock.GetCompressedSize()); uint64 CopySize = FMath::Min<uint64>(UncompressedSize - OffsetInBlock, RemainingSize); FMemory::Memcpy(UncompressedDestination, TempBuffer.GetData() + OffsetInBlock, CopySize); } else { check(UncompressedDestination + UncompressedSize <= State->UncompressedBuffer->Data() + State->UncompressedBuffer->DataSize()); bUncompressed = FCompression::UncompressMemory(CompressionMethod, UncompressedDestination, UncompressedSize, CompressedSource, CompressionBlock.GetCompressedSize()); } if (!bUncompressed) { State->bUncompressFailed = true; } } } // end if read succeeded }); // end decompression lambda DecompressionDoneEvent.AddPrerequisites(DecompressBlockTask); const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex]; const uint32 RawSize = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize); CompressedSourceOffset += RawSize; UncompressedDestinationOffset += CompressionBlock.GetUncompressedSize(); RemainingSize -= CompressionBlock.GetUncompressedSize(); OffsetInBlock = 0; } // end for each block // Unlock the event so we're now only waiting on the prerequisites DecompressionDoneEvent.Trigger(); // Wait for everything and potentially help with the decompression tasks by retraction. DecompressionDoneEvent.Wait(); TIoStatusOr<FIoBuffer> Result; if (State->bReadSucceeded == false) { Result = FIoStatus(EIoErrorCode::ReadError, TEXT("Failed reading chunk from container file")); } else if (State->bUncompressFailed) { Result = FIoStatus(EIoErrorCode::ReadError, TEXT("Failed uncompressing chunk")); } else { Result = State->UncompressedBuffer.GetValue(); } delete State; return Result; }, UE::Tasks::Prerequisites(ReadJob));
678 Возвращает ReturnTask
```

<a id="sym-1194342"></a>

## FIoStoreReaderImpl::ReadAsync::__anon7c9953d70302

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 552 · function

```
FIoStoreReaderImpl::ReadAsync::__anon7c9953d70302
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [ChunkId]
552 Возвращает TIoStatusOr<FIoBuffer>(FIoStatus(EIoErrorCode::UnknownChunkID, FString::Printf(TEXT("Unknown chunk ID '%s'"), *LexToString(ChunkId))))
```

<a id="sym-1194343"></a>

## FIoStoreReaderImpl::ReadAsync::__anon7c9953d70402

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 570 · function

```
FIoStoreReaderImpl::ReadAsync::__anon7c9953d70402
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — []
570 Возвращает TIoStatusOr<FIoBuffer>()
```

<a id="sym-1194344"></a>

## FIoStoreReaderImpl::ReadAsync::__anon7c9953d70502

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 589 · function

```
FIoStoreReaderImpl::ReadAsync::__anon7c9953d70502()
```

Лямбда AST · строки 589–676

```
588 Захват лямбды — [this, State, PartitionIndex, CompressionBlockSize, ResolvedOffset, FirstBlockIndex, LastBlockIndex, ResolvedSize, ReadStartOffset, &TocResource]
590 Объявляет — UE::Tasks::FTaskEvent DecompressionDoneEvent(TEXT("FIoStoreReader::DecompressionDone"));
592 Объявляет — uint64 CompressedSourceOffset = 0;
593 Объявляет — uint64 UncompressedDestinationOffset = 0;
594 Объявляет — uint64 OffsetInBlock = ResolvedOffset % CompressionBlockSize;
595 Объявляет — uint64 RemainingSize = ResolvedSize;
596 Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
598   Объявляет — UE::Tasks::FTask DecompressBlockTask = UE::Tasks::Launch(TEXT("FIoStoreReader::Decompress"), [this, State, BlockIndex, CompressedSourceOffset, UncompressedDestinationOffset, OffsetInBlock, RemainingSize]() { if (State->bReadSucceeded) { uint8* CompressedSource = State->CompressedBuffer.GetData() + CompressedSourceOffset; uint8* UncompressedDestination = State->UncompressedBuffer->Data() + UncompressedDestinationOffset; const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource(); const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex]; const uint32 RawSize = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize); const uint32 UncompressedSize = CompressionBlock.GetUncompressedSize(); FName CompressionMethod = TocResource.CompressionMethods[CompressionBlock.GetCompressionMethodIndex()]; if (EnumHasAnyFlags(TocResource.Header.ContainerFlags, EIoContainerFlags::Encrypted)) { TRACE_CPUPROFILER_EVENT_SCOPE(Decrypt); check(CompressedSource + RawSize <= State->CompressedBuffer.GetData() + State->CompressedSize); FAES::DecryptData(CompressedSource, RawSize, TocReader.GetDecryptionKey()); } if (CompressionMethod.IsNone()) { check(UncompressedDestination + UncompressedSize - OffsetInBlock <= State->UncompressedBuffer->Data() + State->UncompressedBuffer->DataSize()); FMemory::Memcpy(UncompressedDestination, CompressedSource + OffsetInBlock, UncompressedSize - OffsetInBlock); } else { bool bUncompressed; if (OffsetInBlock || RemainingSize < UncompressedSize) { TArray<uint8> TempBuffer; TempBuffer.SetNumUninitialized(UncompressedSize); bUncompressed = FCompression::UncompressMemory(CompressionMethod, TempBuffer.GetData(), UncompressedSize, CompressedSource, CompressionBlock.GetCompressedSize()); uint64 CopySize = FMath::Min<uint64>(UncompressedSize - OffsetInBlock, RemainingSize); FMemory::Memcpy(UncompressedDestination, TempBuffer.GetData() + OffsetInBlock, CopySize); } else { check(UncompressedDestination + UncompressedSize <= State->UncompressedBuffer->Data() + State->UncompressedBuffer->DataSize()); bUncompressed = FCompression::UncompressMemory(CompressionMethod, UncompressedDestination, UncompressedSize, CompressedSource, CompressionBlock.GetCompressedSize()); } if (!bUncompressed) { State->bUncompressFailed = true; } } } // end if read succeeded });
645   Вызывает DecompressionDoneEvent.AddPrerequisites(DecompressBlockTask)
647   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex];
648   Объявляет — const uint32 RawSize = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize);
649   Обновляет CompressedSourceOffset операцией += с RawSize
650   Обновляет UncompressedDestinationOffset операцией += с CompressionBlock.GetUncompressedSize()
651   Обновляет RemainingSize операцией -= с CompressionBlock.GetUncompressedSize()
652   Записывает в OffsetInBlock значение 0
656 Вызывает DecompressionDoneEvent.Trigger()
658 Вызывает DecompressionDoneEvent.Wait()
660 Объявляет — TIoStatusOr<FIoBuffer> Result;
661 Если (State->bReadSucceeded == false)
663   Записывает в Result значение FIoStatus(EIoErrorCode::ReadError, TEXT("Failed reading chunk from container file"))
665 Иначе
665   Если (State->bUncompressFailed)
667     Записывает в Result значение FIoStatus(EIoErrorCode::ReadError, TEXT("Failed uncompressing chunk"))
669   Иначе
671     Записывает в Result значение State->UncompressedBuffer.GetValue()
673 Операция — delete State
675 Возвращает Result
```

<a id="sym-1194345"></a>

## FIoStoreReaderImpl::ReadAsync::__anon7c9953d70502::__anon7c9953d70602

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 599 · function

```
FIoStoreReaderImpl::ReadAsync::__anon7c9953d70502::__anon7c9953d70602()
```

Лямбда AST · строки 599–643

```
598 Захват лямбды — [this, State, BlockIndex, CompressedSourceOffset, UncompressedDestinationOffset, OffsetInBlock, RemainingSize]
600 Если (State->bReadSucceeded)
602   Объявляет — uint8* CompressedSource = State->CompressedBuffer.GetData() + CompressedSourceOffset;
603   Объявляет — uint8* UncompressedDestination = State->UncompressedBuffer->Data() + UncompressedDestinationOffset;
604   Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
605   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex];
606   Объявляет — const uint32 RawSize = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize);
607   Объявляет — const uint32 UncompressedSize = CompressionBlock.GetUncompressedSize();
608   Объявляет — FName CompressionMethod = TocResource.CompressionMethods[CompressionBlock.GetCompressionMethodIndex()];
609   Если (EnumHasAnyFlags(TocResource.Header.ContainerFlags, EIoContainerFlags::Encrypted))
611     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Decrypt)
612     Вызывает check(CompressedSource + RawSize <= State->CompressedBuffer.GetData() + State->CompressedSize)
613     Вызывает FAES::DecryptData(CompressedSource, RawSize, TocReader.GetDecryptionKey())
615   Если (CompressionMethod.IsNone())
617     Вызывает check(UncompressedDestination + UncompressedSize - OffsetInBlock <= State->UncompressedBuffer->Data() + State->UncompressedBuffer->DataSize())
618     Вызывает FMemory::Memcpy(UncompressedDestination, CompressedSource + OffsetInBlock, UncompressedSize - OffsetInBlock)
620   Иначе
622     Объявляет — bool bUncompressed;
623     Если (OffsetInBlock || RemainingSize < UncompressedSize)
625       Объявляет — TArray<uint8> TempBuffer;
626       Вызывает TempBuffer.SetNumUninitialized(UncompressedSize)
627       Записывает в bUncompressed значение FCompression::UncompressMemory(CompressionMethod, TempBuffer.GetData(), UncompressedSize, CompressedSource, CompressionBlock.GetCompressedSize())
628       Объявляет — uint64 CopySize = FMath::Min<uint64>(UncompressedSize - OffsetInBlock, RemainingSize);
629       Вызывает FMemory::Memcpy(UncompressedDestination, TempBuffer.GetData() + OffsetInBlock, CopySize)
631     Иначе
633       Вызывает check(UncompressedDestination + UncompressedSize <= State->UncompressedBuffer->Data() + State->UncompressedBuffer->DataSize())
634       Записывает в bUncompressed значение FCompression::UncompressMemory(CompressionMethod, UncompressedDestination, UncompressedSize, CompressedSource, CompressionBlock.GetCompressedSize())
636     Если (!bUncompressed)
638       Записывает в State->bUncompressFailed значение true
```

<a id="sym-1194346"></a>

## FIoStoreReaderImpl::Read

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 681 · function

```
TIoStatusOr<FIoBuffer> FIoStoreReaderImpl::Read(const FIoChunkId & ChunkId,const FIoReadOptions & Options) const
```

AST · строки 681–822

```
683 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadChunk)
685 Объявляет — const FIoOffsetAndLength* OffsetAndLength = TocReader.GetOffsetAndLength(ChunkId);
686 Если (!OffsetAndLength)
688   Возвращает FIoStatus(EIoErrorCode::UnknownChunkID, FString::Printf(TEXT("Unknown chunk ID '%s'"), *LexToString(ChunkId)))
691 Объявляет — uint64 RequestedOffset = Options.GetOffset();
692 Объявляет — uint64 ResolvedOffset = OffsetAndLength->GetOffset() + RequestedOffset;
693 Объявляет — uint64 ResolvedSize = 0;
694 Если (RequestedOffset <= OffsetAndLength->GetLength())
696   Записывает в ResolvedSize значение FMath::Min(Options.GetSize(), OffsetAndLength->GetLength() - RequestedOffset)
699 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
700 Объявляет — const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize;
701 Объявляет — FIoBuffer UncompressedBuffer(ResolvedSize);
702 Если (ResolvedSize == 0)
704   Возвращает UncompressedBuffer
711 Объявляет — TArray<uint8> CompressedBuffers[2];
712 Объявляет — std::atomic_bool AsyncReadSucceeded[2];
714 Объявляет — int32 FirstBlockIndex = int32(ResolvedOffset / CompressionBlockSize);
715 Объявляет — int32 LastBlockIndex = int32((Align(ResolvedOffset + ResolvedSize, CompressionBlockSize) - 1) / CompressionBlockSize);
718 Объявляет — auto LaunchBlockRead = [&TocResource, this](int32 BlockIndex, TArray<uint8>& DestinationBuffer, std::atomic_bool* OutReadSucceeded) { const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize; const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex]; // CompressionBlockSize is technically the _uncompresseed_ block size, however it's a good // size to use for reuse as block compression can vary wildly and we want to be able to // read blocks that happen to be uncompressed. uint32 SizeForDecrypt = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize); uint32 CompressedBufferSizeNeeded = FMath::Max(uint32(CompressionBlockSize), SizeForDecrypt); if (uint32(DestinationBuffer.Num()) < CompressedBufferSizeNeeded) { DestinationBuffer.SetNumUninitialized(CompressedBufferSizeNeeded); } int32 PartitionIndex = int32(CompressionBlock.GetOffset() / TocResource.Header.PartitionSize); int64 PartitionOffset = int64(CompressionBlock.GetOffset() % TocResource.Header.PartitionSize); return StartAsyncRead(PartitionIndex, PartitionOffset, SizeForDecrypt, DestinationBuffer.GetData(), OutReadSucceeded); };
741 Объявляет — UE::Tasks::FTask NextReadRequest;
742 Объявляет — uint8 NextReadBufferIndex = 0;
743 Записывает в NextReadRequest значение LaunchBlockRead(FirstBlockIndex, CompressedBuffers[NextReadBufferIndex], &AsyncReadSucceeded[NextReadBufferIndex])
745 Объявляет — uint64 UncompressedDestinationOffset = 0;
746 Объявляет — uint64 OffsetInBlock = ResolvedOffset % CompressionBlockSize;
747 Объявляет — uint64 RemainingSize = ResolvedSize;
748 Объявляет — TArray<uint8> TempBuffer;
749 Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
752   Объявляет — UE::Tasks::FTask ReadRequest(MoveTemp(NextReadRequest));
753   Объявляет — uint8 OurBufferIndex = NextReadBufferIndex;
754   Если (BlockIndex + 1 <= LastBlockIndex)
756     Записывает в NextReadBufferIndex значение NextReadBufferIndex ^ 1
757     Записывает в NextReadRequest значение LaunchBlockRead(BlockIndex + 1, CompressedBuffers[NextReadBufferIndex], &AsyncReadSucceeded[NextReadBufferIndex])
762   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForIo)
763   Вызывает ReadRequest.Wait()
766   Если (AsyncReadSucceeded[OurBufferIndex] == false)
768     Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Failed async read in FIoStoreReader::ReadCompressed"))
771   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex];
774   Объявляет — uint32 RawSize = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize);
775   Если (EnumHasAnyFlags(TocResource.Header.ContainerFlags, EIoContainerFlags::Encrypted))
777     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Decrypt)
778     Вызывает FAES::DecryptData(CompressedBuffers[OurBufferIndex].GetData(), RawSize, TocReader.GetDecryptionKey())
781   Объявляет — FName CompressionMethod = TocResource.CompressionMethods[CompressionBlock.GetCompressionMethodIndex()];
782   Объявляет — uint8* UncompressedDestination = UncompressedBuffer.Data() + UncompressedDestinationOffset;
783   Объявляет — const uint32 UncompressedSize = CompressionBlock.GetUncompressedSize();
784   Если (CompressionMethod.IsNone())
786     Объявляет — uint64 CopySize = FMath::Min<uint64>(UncompressedSize - OffsetInBlock, RemainingSize);
787     Вызывает check(UncompressedDestination + CopySize <= UncompressedBuffer.Data() + UncompressedBuffer.DataSize())
788     Вызывает FMemory::Memcpy(UncompressedDestination, CompressedBuffers[OurBufferIndex].GetData() + OffsetInBlock, CopySize)
789     Обновляет UncompressedDestinationOffset операцией += с CopySize
790     Обновляет RemainingSize операцией -= с CopySize
792   Иначе
794     Объявляет — bool bUncompressed;
795     Если (OffsetInBlock || RemainingSize < UncompressedSize)
799       Вызывает TempBuffer.SetNumUninitialized(UncompressedSize)
800       Записывает в bUncompressed значение FCompression::UncompressMemory(CompressionMethod, TempBuffer.GetData(), UncompressedSize, CompressedBuffers[OurBufferIndex].GetData(), CompressionBlock.GetCompressedSize())
801       Объявляет — uint64 CopySize = FMath::Min<uint64>(UncompressedSize - OffsetInBlock, RemainingSize);
802       Вызывает check(UncompressedDestination + CopySize <= UncompressedBuffer.Data() + UncompressedBuffer.DataSize())
803       Вызывает FMemory::Memcpy(UncompressedDestination, TempBuffer.GetData() + OffsetInBlock, CopySize)
804       Обновляет UncompressedDestinationOffset операцией += с CopySize
805       Обновляет RemainingSize операцией -= с CopySize
807     Иначе
809       Вызывает check(UncompressedDestination + UncompressedSize <= UncompressedBuffer.Data() + UncompressedBuffer.DataSize())
810       Записывает в bUncompressed значение FCompression::UncompressMemory(CompressionMethod, UncompressedDestination, UncompressedSize, CompressedBuffers[OurBufferIndex].GetData(), CompressionBlock.GetCompressedSize())
811       Обновляет UncompressedDestinationOffset операцией += с UncompressedSize
812       Обновляет RemainingSize операцией -= с UncompressedSize
814     Если (!bUncompressed)
816       Возвращает FIoStatus(EIoErrorCode::ReadError, TEXT("Failed uncompressing chunk"))
819   Записывает в OffsetInBlock значение 0
821 Возвращает UncompressedBuffer
```

<a id="sym-1194347"></a>

## FIoStoreReaderImpl::Read::__anon7c9953d70702

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 719 · function

```
FIoStoreReaderImpl::Read::__anon7c9953d70702(int32 BlockIndex, TArray<uint8>& DestinationBuffer, std::atomic_bool* OutReadSucceeded)
```

Лямбда AST · строки 719–737

```
718 Захват лямбды — [&TocResource, this]
720 Объявляет — const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize;
721 Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex];
726 Объявляет — uint32 SizeForDecrypt = Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize);
727 Объявляет — uint32 CompressedBufferSizeNeeded = FMath::Max(uint32(CompressionBlockSize), SizeForDecrypt);
729 Если (uint32(DestinationBuffer.Num()) < CompressedBufferSizeNeeded)
731   Вызывает DestinationBuffer.SetNumUninitialized(CompressedBufferSizeNeeded)
734 Объявляет — int32 PartitionIndex = int32(CompressionBlock.GetOffset() / TocResource.Header.PartitionSize);
735 Объявляет — int64 PartitionOffset = int64(CompressionBlock.GetOffset() % TocResource.Header.PartitionSize);
736 Возвращает StartAsyncRead(PartitionIndex, PartitionOffset, SizeForDecrypt, DestinationBuffer.GetData(), OutReadSucceeded)
```

<a id="sym-1194348"></a>

## FIoStoreReaderImpl::ReadCompressed

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 824 · function

```
TIoStatusOr<FIoStoreCompressedReadResult> FIoStoreReaderImpl::ReadCompressed(const FIoChunkId & ChunkId,const FIoReadOptions & Options,bool bDecrypt) const
```

AST с фрагментами · строки 824–917

```
826 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadChunkCompressed)
829 Объявляет — const FIoOffsetAndLength* OffsetAndLength = TocReader.GetOffsetAndLength(ChunkId);
830 Если (!OffsetAndLength)
832   Возвращает FIoStatus(EIoErrorCode::UnknownChunkID, FString::Printf(TEXT("Unknown chunk ID '%s'"), *LexToString(ChunkId)))
836 Объявляет — uint64 RequestedOffset = Options.GetOffset();
837 Объявляет — uint64 ResolvedOffset = OffsetAndLength->GetOffset() + RequestedOffset;
838 Объявляет — uint64 ResolvedSize = 0;
839 Если (RequestedOffset <= OffsetAndLength->GetLength())
841   Записывает в ResolvedSize значение FMath::Min(Options.GetSize(), OffsetAndLength->GetLength() - RequestedOffset)
845 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
846 Объявляет — const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize;
847 Объявляет — int32 FirstBlockIndex = int32(ResolvedOffset / CompressionBlockSize);
848 Объявляет — int32 LastBlockIndex = int32((Align(ResolvedOffset + ResolvedSize, CompressionBlockSize) - 1) / CompressionBlockSize);
851 Объявляет — uint64 TotalCompressedSize = 0;
852 Объявляет — uint64 TotalAlignedSize = 0;
853 Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
855   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex];
856   Обновляет TotalCompressedSize операцией += с CompressionBlock.GetCompressedSize()
857   Обновляет TotalAlignedSize операцией += с Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize)
860 Объявляет — FIoStoreCompressedReadResult Result;
861 Записывает в Result.IoBuffer значение FIoBuffer(TotalAlignedSize)
862 Вызывает Result.Blocks.Reserve(LastBlockIndex + 1 - FirstBlockIndex)
863 Записывает в Result.UncompressedOffset значение ResolvedOffset % CompressionBlockSize
864 Записывает в Result.UncompressedSize значение ResolvedSize
865 Записывает в Result.TotalCompressedSize значение TotalCompressedSize
868 Объявляет — uint64 CurrentOffset = 0;
869 Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
871   Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[BlockIndex];
872   Объявляет — FIoStoreCompressedBlockInfo& BlockInfo = Result.Blocks.AddDefaulted_GetRef();
874   Записывает в BlockInfo.CompressionMethod значение TocResource.CompressionMethods[CompressionBlock.GetCompressionMethodIndex()]
875   Записывает в BlockInfo.CompressedSize значение CompressionBlock.GetCompressedSize()
876   Записывает в BlockInfo.UncompressedSize значение CompressionBlock.GetUncompressedSize()
877   Записывает в BlockInfo.OffsetInBuffer значение CurrentOffset
878   Записывает в BlockInfo.AlignedSize значение Align(CompressionBlock.GetCompressedSize(), FAES::AESBlockSize)
879   Обновляет CurrentOffset операцией += с BlockInfo.AlignedSize
882 Объявляет — uint8* OutputBuffer = Result.IoBuffer.Data();
886 Объявляет — const FIoStoreTocCompressedBlockEntry& CompressionBlock = TocResource.CompressionBlocks[FirstBlockIndex];
887 Объявляет — int32 PartitionIndex = int32(CompressionBlock.GetOffset() / TocResource.Header.PartitionSize);
888 Объявляет — int64 PartitionOffset = int64(CompressionBlock.GetOffset() % TocResource.Header.PartitionSize);
890 Объявляет — std::atomic_bool bReadSucceeded;
891 Объявляет — UE::Tasks::FTask ReadTask = StartAsyncRead(PartitionIndex, PartitionOffset, TotalAlignedSize, OutputBuffer, &bReadSucceeded);
894 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForIo)
895 Вызывает ReadTask.Wait()
898 Если (bReadSucceeded == false)
900   Вызывает UE_LOG(LogIoStore, Error, TEXT("Read from container %s failed (partition %d, offset %" INT64_FMT ", size %" UINT64_FMT ")"), *ContainerPath, PartitionIndex, PartitionOffset, TotalAlignedSize)
901   Возвращает FIoStoreCompressedReadResult()
905 Если (bDecrypt && EnumHasAnyFlags(TocResource.Header.ContainerFlags, EIoContainerFlags::Encrypted) )
907   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Decrypt)
909   Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
911     Объявляет — FIoStoreCompressedBlockInfo& OutputBlock = Result.Blocks[BlockIndex - FirstBlockIndex];
912     Объявляет — uint8* Buffer = OutputBuffer + OutputBlock.OffsetInBuffer;
913     Вызывает FAES::DecryptData(Buffer, OutputBlock.AlignedSize, TocReader.GetDecryptionKey())
916 Возвращает Result
```

<a id="sym-1194349"></a>

## FIoStoreReaderImpl::GetDirectoryIndexReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 919 · function

```
const FIoDirectoryIndexReader & FIoStoreReaderImpl::GetDirectoryIndexReader() const
```

Возвращает результат TocReader.GetDirectoryIndexReader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 919–922

```
921 Возвращает TocReader.GetDirectoryIndexReader()
```

<a id="sym-1194350"></a>

## FIoStoreReaderImpl::TocChunkContainsBlockIndex

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 924 · function

```
bool FIoStoreReaderImpl::TocChunkContainsBlockIndex(const int32 TocEntryIndex,const int32 BlockIndex) const
```

AST · строки 924–934

```
926 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
927 Объявляет — const FIoOffsetAndLength& OffsetLength = TocResource.ChunkOffsetLengths[TocEntryIndex];
929 Объявляет — const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize;
930 Объявляет — int32 FirstBlockIndex = int32(OffsetLength.GetOffset() / CompressionBlockSize);
931 Объявляет — int32 LastBlockIndex = int32((Align(OffsetLength.GetOffset() + OffsetLength.GetLength(), CompressionBlockSize) - 1) / CompressionBlockSize);
933 Возвращает BlockIndex >= FirstBlockIndex && BlockIndex <= LastBlockIndex
```

<a id="sym-1194351"></a>

## FIoStoreReaderImpl::GetPartitionSize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 936 · function

```
uint64 FIoStoreReaderImpl::GetPartitionSize() const
```

AST · строки 936–939

```
938 Возвращает TocReader.GetTocResource().Header.PartitionSize
```

<a id="sym-1194352"></a>

## FIoStoreReaderImpl::GetCompressionBlockSize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 941 · function

```
uint32 FIoStoreReaderImpl::GetCompressionBlockSize() const
```

AST · строки 941–944

```
943 Возвращает TocReader.GetTocResource().Header.CompressionBlockSize
```

<a id="sym-1194353"></a>

## FIoStoreReaderImpl::GetCompressionMethods

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 946 · function

```
const TArray<FName> & FIoStoreReaderImpl::GetCompressionMethods() const
```

Границы Ctags · строки 946–949

```
948 Возвращает TocReader.GetTocResource().CompressionMethods
```

<a id="sym-1194354"></a>

## FIoStoreReaderImpl::EnumerateCompressedBlocksForChunk

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 951 · function

```
bool FIoStoreReaderImpl::EnumerateCompressedBlocksForChunk(const FIoChunkId & ChunkId,TFunction<bool (const FIoStoreTocCompressedBlockInfo &)> && Callback) const
```

AST · строки 951–981

```
953 Объявляет — const FIoOffsetAndLength* OffsetAndLength = TocReader.GetOffsetAndLength(ChunkId);
954 Если (!OffsetAndLength)
956   Возвращает false
960 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
961 Объявляет — const uint64 CompressionBlockSize = TocResource.Header.CompressionBlockSize;
962 Объявляет — int32 FirstBlockIndex = int32(OffsetAndLength->GetOffset() / CompressionBlockSize);
963 Объявляет — int32 LastBlockIndex = int32((Align(OffsetAndLength->GetOffset() + OffsetAndLength->GetLength(), CompressionBlockSize) - 1) / CompressionBlockSize);
965 Цикл — for (int32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
967   Объявляет — const FIoStoreTocCompressedBlockEntry& Entry = TocResource.CompressionBlocks[BlockIndex];
968   Объявляет — FIoStoreTocCompressedBlockInfo Info { Entry.GetOffset(), Entry.GetCompressedSize(), Entry.GetUncompressedSize(), Entry.GetCompressionMethodIndex() };
975   Если (!Callback(Info))
977     Выходит из ближайшего цикла или switch — break;
980 Возвращает true
```

<a id="sym-1194355"></a>

## FIoStoreReaderImpl::EnumerateCompressedBlocks

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 983 · function

```
void FIoStoreReaderImpl::EnumerateCompressedBlocks(TFunction<bool (const FIoStoreTocCompressedBlockInfo &)> && Callback) const
```

AST · строки 983–1002

```
985 Объявляет — const FIoStoreTocResourceView& TocResource = TocReader.GetTocResource();
987 Цикл — for (int32 BlockIndex = 0; BlockIndex < TocResource.CompressionBlocks.Num(); ++BlockIndex)
989   Объявляет — const FIoStoreTocCompressedBlockEntry& Entry = TocResource.CompressionBlocks[BlockIndex];
990   Объявляет — FIoStoreTocCompressedBlockInfo Info { Entry.GetOffset(), Entry.GetCompressedSize(), Entry.GetUncompressedSize(), Entry.GetCompressionMethodIndex() };
997   Если (!Callback(Info))
999     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1194356"></a>

## FIoStoreReaderImpl::GetContainerFilePaths

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1004 · function

```
void FIoStoreReaderImpl::GetContainerFilePaths(TArray<FString> & OutPaths)
```

AST · строки 1004–1019

```
1006 Объявляет — TStringBuilder<256> Sb;
1008 Цикл — for (uint32 PartitionIndex = 0; PartitionIndex < TocReader.GetTocResource().Header.PartitionCount; ++PartitionIndex)
1010   Вызывает Sb.Reset()
1011   Вызывает Sb.Append(ContainerPath)
1012   Если (PartitionIndex > 0)
1014     Вызывает Sb.Append(FString::Printf(TEXT("_s%d"), PartitionIndex))
1016   Вызывает Sb.Append(TEXT(".ucas"))
1017   Вызывает OutPaths.Emplace(Sb)
```

<a id="sym-1194357"></a>

## FIoStoreReader::FIoStoreReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1029 · function

```
FIoStoreReader::FIoStoreReader()
```

AST · строки 1029–1032

```
1030 Инициализирует — : Impl(new FIoStoreReaderImpl())
1031 Пустое тело функции.
```

<a id="sym-1194358"></a>

## FIoStoreReader::~FIoStoreReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1034 · function

```
FIoStoreReader::~FIoStoreReader()
```

AST · строки 1034–1037

```
1036 Операция — delete Impl
```

<a id="sym-1194359"></a>

## FIoStoreReader::Initialize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1039 · function

```
FIoStatus FIoStoreReader::Initialize(FStringView InContainerPath,const TMap<FGuid,FAES::FAESKey> & InDecryptionKeys)
```

Возвращает результат Impl->Initialize с аргументами InContainerPath, InDecryptionKeys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает Impl->Initialize(InContainerPath, InDecryptionKeys)
```

<a id="sym-1194360"></a>

## FIoStoreReader::GetContainerId

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1044 · function

```
FIoContainerId FIoStoreReader::GetContainerId() const
```

Возвращает результат Impl->GetContainerId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1047

```
1046 Возвращает Impl->GetContainerId()
```

<a id="sym-1194361"></a>

## FIoStoreReader::GetVersion

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1049 · function

```
uint32 FIoStoreReader::GetVersion() const
```

Возвращает результат Impl->GetVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1052

```
1051 Возвращает Impl->GetVersion()
```

<a id="sym-1194362"></a>

## FIoStoreReader::GetContainerFlags

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1054 · function

```
EIoContainerFlags FIoStoreReader::GetContainerFlags() const
```

Возвращает результат Impl->GetContainerFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает Impl->GetContainerFlags()
```

<a id="sym-1194363"></a>

## FIoStoreReader::GetEncryptionKeyGuid

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1059 · function

```
FGuid FIoStoreReader::GetEncryptionKeyGuid() const
```

Возвращает результат Impl->GetEncryptionKeyGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1062

```
1061 Возвращает Impl->GetEncryptionKeyGuid()
```

<a id="sym-1194364"></a>

## FIoStoreReader::GetChunkCount

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1064 · function

```
int32 FIoStoreReader::GetChunkCount() const
```

Возвращает результат Impl->GetChunkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1064–1067

```
1066 Возвращает Impl->GetChunkCount()
```

<a id="sym-1194365"></a>

## FIoStoreReader::GetContainerName

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1069 · function

```
FString FIoStoreReader::GetContainerName() const
```

Возвращает результат Impl->GetContainerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1072

```
1071 Возвращает Impl->GetContainerName()
```

<a id="sym-1194366"></a>

## FIoStoreReader::EnumerateChunks

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1074 · function

```
void FIoStoreReader::EnumerateChunks(TFunction<bool (FIoStoreTocChunkInfo &&)> && Callback) const
```

AST · строки 1074–1077

```
1076 Вызывает Impl->EnumerateChunks(MoveTemp(Callback))
```

<a id="sym-1194367"></a>

## FIoStoreReader::GetChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1079 · function

```
TIoStatusOr<FIoStoreTocChunkInfo> FIoStoreReader::GetChunkInfo(const FIoChunkId & Chunk) const
```

Возвращает результат Impl->GetChunkInfo с аргументами Chunk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1082

```
1081 Возвращает Impl->GetChunkInfo(Chunk)
```

<a id="sym-1194368"></a>

## FIoStoreReader::GetChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1084 · function

```
TIoStatusOr<FIoStoreTocChunkInfo> FIoStoreReader::GetChunkInfo(const uint32 TocEntryIndex) const
```

Возвращает результат Impl->GetChunkInfo с аргументами TocEntryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает Impl->GetChunkInfo(TocEntryIndex)
```

<a id="sym-1194369"></a>

## FIoStoreReader::Read

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1089 · function

```
TIoStatusOr<FIoBuffer> FIoStoreReader::Read(const FIoChunkId & Chunk,const FIoReadOptions & Options) const
```

Возвращает результат Impl->Read с аргументами Chunk, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает Impl->Read(Chunk, Options)
```

<a id="sym-1194370"></a>

## FIoStoreReader::ReadCompressed

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1094 · function

```
TIoStatusOr<FIoStoreCompressedReadResult> FIoStoreReader::ReadCompressed(const FIoChunkId & Chunk,const FIoReadOptions & Options,bool bDecrypt) const
```

Возвращает результат Impl->ReadCompressed с аргументами Chunk, Options, bDecrypt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1097

```
1096 Возвращает Impl->ReadCompressed(Chunk, Options, bDecrypt)
```

<a id="sym-1194371"></a>

## FIoStoreReader::ReadAsync

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1099 · function

```
UE::Tasks::TTask<TIoStatusOr<FIoBuffer>> FIoStoreReader::ReadAsync(const FIoChunkId & Chunk,const FIoReadOptions & Options) const
```

Возвращает результат Impl->ReadAsync с аргументами Chunk, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1102

```
1101 Возвращает Impl->ReadAsync(Chunk, Options)
```

<a id="sym-1194372"></a>

## FIoStoreReader::GetDirectoryIndexReader

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1104 · function

```
const FIoDirectoryIndexReader & FIoStoreReader::GetDirectoryIndexReader() const
```

Возвращает результат Impl->GetDirectoryIndexReader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1104–1107

```
1106 Возвращает Impl->GetDirectoryIndexReader()
```

<a id="sym-1194373"></a>

## FIoStoreReader::GetPartitionSize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1109 · function

```
uint64 FIoStoreReader::GetPartitionSize() const
```

Возвращает результат Impl->GetPartitionSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает Impl->GetPartitionSize()
```

<a id="sym-1194374"></a>

## FIoStoreReader::GetCompressionBlockSize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1114 · function

```
uint32 FIoStoreReader::GetCompressionBlockSize() const
```

Возвращает результат Impl->GetCompressionBlockSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1117

```
1116 Возвращает Impl->GetCompressionBlockSize()
```

<a id="sym-1194375"></a>

## FIoStoreReader::GetCompressionMethods

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1119 · function

```
const TArray<FName> & FIoStoreReader::GetCompressionMethods() const
```

Возвращает результат Impl->GetCompressionMethods без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1119–1122

```
1121 Возвращает Impl->GetCompressionMethods()
```

<a id="sym-1194376"></a>

## FIoStoreReader::EnumerateCompressedBlocks

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1124 · function

```
void FIoStoreReader::EnumerateCompressedBlocks(TFunction<bool (const FIoStoreTocCompressedBlockInfo &)> && Callback) const
```

AST · строки 1124–1127

```
1126 Вызывает Impl->EnumerateCompressedBlocks(MoveTemp(Callback))
```

<a id="sym-1194377"></a>

## FIoStoreReader::EnumerateCompressedBlocksForChunk

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1129 · function

```
void FIoStoreReader::EnumerateCompressedBlocksForChunk(const FIoChunkId & Chunk,TFunction<bool (const FIoStoreTocCompressedBlockInfo &)> && Callback) const
```

AST · строки 1129–1132

```
1131 Вызывает Impl->EnumerateCompressedBlocksForChunk(Chunk, MoveTemp(Callback))
```

<a id="sym-1194378"></a>

## FIoStoreReader::GetContainerFilePaths

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1134 · function

```
void FIoStoreReader::GetContainerFilePaths(TArray<FString> & OutPaths)
```

Передаёт управление Impl->GetContainerFilePaths с аргументами OutPaths. Сам вызов записан как отдельная инструкция.

AST · строки 1134–1137

```
1136 Вызывает Impl->GetContainerFilePaths(OutPaths)
```

<a id="sym-1194379"></a>

## FIoStoreTocResourceStorage::FIoStoreTocResourceStorage

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1145 · function

```
FIoStoreTocResourceStorage::FIoStoreTocResourceStorage(const TCHAR * TocFilePath)
```

AST · строки 1145–1171

```
1147 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1150 Если (FPlatformProperties::SupportsMemoryMappedFiles() && CVarIoStoreAllowMemoryMappedUtoc.GetValueOnAnyThread())
1152   Объявляет — FOpenMappedResult Result = Ipf.OpenMappedEx(TocFilePath, IPlatformFile::EOpenReadFlags::None);
1153   Если (Result.HasValue())
1155     Объявляет — FMappedFile Mapped;
1156     Записывает в Mapped.MappedFile значение Result.StealValue()
1157     Вызывает Data.Emplace<FMappedFile>(MoveTemp(Mapped))
1161 Если (Data.IsType<FEmptyVariantState>())
1163   Объявляет — FFileOpenResult Result = Ipf.OpenRead(TocFilePath, IPlatformFile::EOpenReadFlags::None);
1164   Если (Result.HasValue())
1166     Объявляет — FReadBlocks Blocks;
1167     Записывает в Blocks.File значение Result.StealValue()
1168     Вызывает Data.Emplace<FReadBlocks>(MoveTemp(Blocks))
```

<a id="sym-1194380"></a>

## FIoStoreTocResourceStorage::GetAllocatedSize

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1173 · function

```
uint64 FIoStoreTocResourceStorage::GetAllocatedSize() const
```

AST · строки 1173–1192

```
1175 Объявляет — auto Visitor = [](auto&& V) -> int64 { using ValueType = std::decay_t<decltype(V)>; if constexpr (std::is_same_v<ValueType, FReadBlocks>) { return V.Blocks.GetAllocatedSize(); } else if constexpr (std::is_same_v<ValueType, FMappedFile>) { return sizeof(*V.MappedFile) + V.MappedRegions.GetAllocatedSize() + V.OwnedRegions.GetAllocatedSize(); } else { return 0ll; } };
1191 Возвращает sizeof(*this) + Visit(Visitor, Data)
```

<a id="sym-1194381"></a>

## FIoStoreTocResourceStorage::GetAllocatedSize::__anon7c9953d70802

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1176 · function

```
int64 FIoStoreTocResourceStorage::GetAllocatedSize::__anon7c9953d70802(auto&& V)
```

Лямбда AST · строки 1176–1190

```
1175 Захват лямбды — []
1177 Операция — using ValueType = std::decay_t<decltype(V)>;
1178 Если (std::is_same_v<ValueType, FReadBlocks>)
1180   Возвращает V.Blocks.GetAllocatedSize()
1182 Иначе
1182   Если (std::is_same_v<ValueType, FMappedFile>)
1184     Возвращает sizeof(*V.MappedFile) + V.MappedRegions.GetAllocatedSize() + V.OwnedRegions.GetAllocatedSize()
1186   Иначе
1188     Возвращает 0ll
```

<a id="sym-1194382"></a>

## FIoStoreTocResourceStorage::ChopBytes

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1194 · function

```
TConstArrayView<uint8> FIoStoreTocResourceStorage::ChopBytes(FReadBlocks & Blocks,int32 Size)
```

AST · строки 1194–1209

```
1196 Если (Size <= 0)
1198   Возвращает TConstArrayView<uint8>()
1200 Объявляет — auto& Range = Blocks.Blocks.AddDefaulted_GetRef();
1201 Вызывает Range.SetNumUninitialized(Size)
1202 Если (Blocks.File->Read(Range.GetData(), Size))
1204   Возвращает MakeConstArrayView(Range)
1206 Вызывает Blocks.Blocks.Pop()
1207 Вызывает Blocks.File->SeekFromEnd()
1208 Возвращает TConstArrayView<uint8>()
```

<a id="sym-1194383"></a>

## FIoStoreTocResourceStorage::ChopBytes

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1211 · function

```
TConstArrayView<uint8> FIoStoreTocResourceStorage::ChopBytes(FMappedFile & MappedFile,int32 Size)
```

AST · строки 1211–1236

```
1213 Если (Size <= 0)
1215   Возвращает TConstArrayView<uint8>()
1217 Объявляет — TUniquePtr<IMappedFileRegion> Region(MappedFile.MappedFile->MapRegion(MappedFile.Cursor, Size));
1218 Объявляет — const int32 ActualSize = static_cast<int32>(Region->GetMappedSize());
1219 Вызывает ensureAlways(ActualSize == Size)
1221 Если (ActualSize < FPlatformMemory::GetConstants().OsAllocationGranularity)
1223   Объявляет — auto& Range = MappedFile.OwnedRegions.Emplace_GetRef(Region->GetMappedPtr(), ActualSize);
1224   Вызывает Region.Reset()
1225   Обновляет MappedFile.Cursor операцией += с ActualSize
1226   Записывает в MappedFile.bLastReadBlockWasOwned значение true
1227   Возвращает MakeConstArrayView(Range)
1229 Иначе
1231   Объявляет — auto& Range = MappedFile.MappedRegions.Add_GetRef(MoveTemp(Region));
1232   Обновляет MappedFile.Cursor операцией += с ActualSize
1233   Записывает в MappedFile.bLastReadBlockWasOwned значение false
1234   Возвращает TConstArrayView<uint8>(Range->GetMappedPtr(), ActualSize)
```

<a id="sym-1194384"></a>

## FIoStoreTocResourceStorage::ReleaseOwnershipOfLastBlock

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1238 · function

```
void FIoStoreTocResourceStorage::ReleaseOwnershipOfLastBlock()
```

AST · строки 1238–1261

```
1240 Объявляет — auto Visitor = [](auto&& V) { using ValueType = std::decay_t<decltype(V)>; auto NoShrink = EAllowShrinking::No; if constexpr (std::is_same_v<ValueType, FReadBlocks>) { V.Blocks.Pop(NoShrink); } else if constexpr (std::is_same_v<ValueType, FMappedFile>) { if (V.bLastReadBlockWasOwned) { V.OwnedRegions.Pop(NoShrink); } else { V.MappedRegions.Pop(NoShrink); } } };
1260 Вызывает Visit(Visitor, Data)
```

<a id="sym-1194385"></a>

## FIoStoreTocResourceStorage::ReleaseOwnershipOfLastBlock::__anon7c9953d70902

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1241 · function

```
FIoStoreTocResourceStorage::ReleaseOwnershipOfLastBlock::__anon7c9953d70902(auto&& V)
```

Лямбда AST · строки 1241–1259

```
1240 Захват лямбды — []
1242 Операция — using ValueType = std::decay_t<decltype(V)>;
1243 Объявляет — auto NoShrink = EAllowShrinking::No;
1244 Если (std::is_same_v<ValueType, FReadBlocks>)
1246   Вызывает V.Blocks.Pop(NoShrink)
1248 Иначе
1248   Если (std::is_same_v<ValueType, FMappedFile>)
1250     Если (V.bLastReadBlockWasOwned)
1252       Вызывает V.OwnedRegions.Pop(NoShrink)
1254     Иначе
1256       Вызывает V.MappedRegions.Pop(NoShrink)
```

<a id="sym-1194386"></a>

## FIoStoreTocResourceStorage::FinalizeRead

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1263 · function

```
void FIoStoreTocResourceStorage::FinalizeRead()
```

AST · строки 1263–1274

```
1265 Объявляет — auto Visitor = [](auto&& V) { using ValueType = std::decay_t<decltype(V)>; if constexpr (std::is_same_v<ValueType, FReadBlocks>) { V.File.Reset(); } };
1273 Вызывает Visit(Visitor, Data)
```

<a id="sym-1194387"></a>

## FIoStoreTocResourceStorage::FinalizeRead::__anon7c9953d70a02

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1266 · function

```
FIoStoreTocResourceStorage::FinalizeRead::__anon7c9953d70a02(auto&& V)
```

Лямбда AST · строки 1266–1272

```
1265 Захват лямбды — []
1267 Операция — using ValueType = std::decay_t<decltype(V)>;
1268 Если (std::is_same_v<ValueType, FReadBlocks>)
1270   Вызывает V.File.Reset()
```

<a id="sym-1194388"></a>

## FIoStoreTocResourceView::Read

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1276 · function

```
FIoStatus FIoStoreTocResourceView::Read(const TCHAR * TocFilePath,EIoStoreTocReadOptions ReadOptions,FIoStoreTocResourceView & OutTocResource,FIoStoreTocResourceStorage & OutTocStorage)
```

AST · строки 1276–1447

```
1278 Вызывает check(TocFilePath != nullptr)
1280 Объявляет — FIoStoreTocResourceStorage TocStorage(TocFilePath);
1282 Если (!TocStorage.IsLoaded())
1284   Возвращает FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open IoStore TOC file '") << TocFilePath << TEXT("'")
1288 Объявляет — FIoStoreTocHeader& Header = OutTocResource.Header;
1289 Если (TArray<FIoStoreTocHeader> HeaderView = TocStorage.ChopArray<FIoStoreTocHeader>(1); !HeaderView.IsEmpty())
1291   Вызывает FPlatformMemory::Memcpy(&Header, HeaderView.GetData(), HeaderView.NumBytes())
1293 Иначе
1295   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Failed to read IoStore TOC file '") << TocFilePath << TEXT("'")
1298 Если (!Header.CheckMagic())
1300   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("TOC header magic mismatch while reading '") << TocFilePath << TEXT("'")
1303 Если (Header.TocHeaderSize != sizeof(FIoStoreTocHeader))
1305   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("TOC header size mismatch while reading '") << TocFilePath << TEXT("'")
1308 Если (Header.TocCompressedBlockEntrySize != sizeof(FIoStoreTocCompressedBlockEntry))
1310   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("TOC compressed block entry size mismatch while reading '") << TocFilePath << TEXT("'")
1313 Если (Header.Version < static_cast<uint8>(EIoStoreTocVersion::DirectoryIndex))
1315   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Outdated TOC header version while reading '") << TocFilePath << TEXT("'")
1318 Если (Header.Version > static_cast<uint8>(EIoStoreTocVersion::Latest))
1320   Возвращает FIoStatusBuilder(EIoErrorCode::CorruptToc) << TEXT("Too new TOC header version while reading '") << TocFilePath << TEXT("'")
1324 Записывает в OutTocResource.ChunkIds значение TocStorage.ChopView<FIoChunkId>(Header.TocEntryCount)
1327 Записывает в OutTocResource.ChunkOffsetLengths значение TocStorage.ChopView<FIoOffsetAndLength>(Header.TocEntryCount)
1330 Объявляет — uint32 PerfectHashSeedsCount = 0;
1331 Объявляет — uint32 ChunksWithoutPerfectHashCount = 0;
1332 Если (Header.Version >= static_cast<uint8>(EIoStoreTocVersion::PerfectHashWithOverflow))
1334   Записывает в PerfectHashSeedsCount значение Header.TocChunkPerfectHashSeedsCount
1335   Записывает в ChunksWithoutPerfectHashCount значение Header.TocChunksWithoutPerfectHashCount
1337 Иначе
1337   Если (Header.Version >= static_cast<uint8>(EIoStoreTocVersion::PerfectHash))
1339     Записывает в PerfectHashSeedsCount значение Header.TocChunkPerfectHashSeedsCount
1341 Если (PerfectHashSeedsCount)
1343   Записывает в OutTocResource.ChunkPerfectHashSeeds значение TocStorage.ChopView<int32>(PerfectHashSeedsCount)
1345 Если (ChunksWithoutPerfectHashCount)
1347   Записывает в OutTocResource.ChunkIndicesWithoutPerfectHash значение TocStorage.ChopView<int32>(ChunksWithoutPerfectHashCount)
1351 Записывает в OutTocResource.CompressionBlocks значение TocStorage.ChopView<FIoStoreTocCompressedBlockEntry>(Header.TocCompressedBlockEntryCount)
1355 Вызывает OutTocResource.CompressionMethods.Reserve(Header.CompressionMethodNameCount + 1)
1356 Вызывает OutTocResource.CompressionMethods.Add(NAME_None)
1357 Объявляет — TArray<ANSICHAR> AnsiCompressionMethodNamesBlock = TocStorage.ChopArray<ANSICHAR>(Header.CompressionMethodNameCount * Header.CompressionMethodNameLength);
1358 Объявляет — const ANSICHAR* AnsiCompressionMethodNames = reinterpret_cast<const ANSICHAR*>(AnsiCompressionMethodNamesBlock.GetData());
1359 Цикл — for (uint32 CompressonNameIndex = 0; CompressonNameIndex < Header.CompressionMethodNameCount; CompressonNameIndex++)
1361   Объявляет — const ANSICHAR* AnsiCompressionMethodName = AnsiCompressionMethodNames + CompressonNameIndex * Header.CompressionMethodNameLength;
1362   Вызывает OutTocResource.CompressionMethods.Add(FName(AnsiCompressionMethodName))
1367 Объявляет — const bool bIsSigned = EnumHasAnyFlags(Header.ContainerFlags, EIoContainerFlags::Signed);
1368 Если (IsSigningEnabled() || bIsSigned)
1370   Если (!bIsSigned)
1372     Возвращает FIoStatus(EIoErrorCode::SignatureError, TEXT("Missing signature"))
1375   Объявляет — const int32 HashSize = TocStorage.ChopArray<int32>(1)[0];
1377   Объявляет — TArray<uint8> BothSignatures;
1378   Вызывает BothSignatures.Reserve(2 * HashSize)
1379   Вызывает BothSignatures.Append(TocStorage.ChopArray<uint8>(HashSize))
1380   Вызывает BothSignatures.Append(TocStorage.ChopArray<uint8>(HashSize))
1381   Вызывает FSHA1::HashBuffer(BothSignatures.GetData(), BothSignatures.Num(), OutTocResource.SignatureHash.Hash)
1383   Объявляет — TArrayView<uint8> TocSignature = MakeArrayView(BothSignatures.GetData(), HashSize);
1384   Объявляет — TArrayView<uint8> BlockSignature = MakeArrayView(BothSignatures.GetData() + HashSize, HashSize);
1386   Записывает в OutTocResource.ChunkBlockSignatures значение TocStorage.ChopView<FSHAHash>(Header.TocCompressedBlockEntryCount)
1388   Если (IsSigningEnabled())
1390     Объявляет — FIoStatus SignatureStatus = ValidateContainerSignature( GetPublicSigningKey(), Header, OutTocResource.ChunkBlockSignatures, TocSignature, BlockSignature);
1396     Если (!SignatureStatus.IsOk())
1398       Возвращает SignatureStatus
1404 Если (EnumHasAnyFlags(ReadOptions, EIoStoreTocReadOptions::ReadDirectoryIndex) && EnumHasAnyFlags(Header.ContainerFlags, EIoContainerFlags::Indexed) && Header.DirectoryIndexSize > 0)
1408   Записывает в OutTocResource.DirectoryIndexBuffer значение TocStorage.ChopView<uint8>(Header.DirectoryIndexSize)
1412 Если (EnumHasAnyFlags(ReadOptions, EIoStoreTocReadOptions::ReadTocMeta))
1414   Если (Header.Version >= static_cast<uint8>(EIoStoreTocVersion::ReplaceIoChunkHashWithIoHash))
1416     Записывает в OutTocResource.ChunkMetas значение TocStorage.ChopView<FIoStoreTocEntryMeta>(Header.TocEntryCount)
1418   Иначе
1420     Операция — struct FIoStoreTocEntryMetaOld { uint8 ChunkHash[32]; FIoStoreTocEntryMetaFlags Flags; }
1425     Объявляет — TArray<FIoStoreTocEntryMetaOld> OldChunkMetas = TocStorage.ChopArray<FIoStoreTocEntryMetaOld>(Header.TocEntryCount);
1426     Вызывает OutTocResource.LegacyChunkMetas.Reserve(OldChunkMetas.Num())
1427     Перебор — for (const FIoStoreTocEntryMetaOld& OldChunkMeta : OldChunkMetas)
1429       Объявляет — FIoStoreTocEntryMeta& ChunkMeta = OutTocResource.LegacyChunkMetas.Emplace_GetRef();
1430       Вызывает FMemory::Memcpy(ChunkMeta.ChunkHash.GetBytes(), &OldChunkMeta.ChunkHash, sizeof ChunkMeta.ChunkHash)
1431       Записывает в ChunkMeta.Flags значение OldChunkMeta.Flags
1433     Записывает в OutTocResource.ChunkMetas значение MakeConstArrayView(OutTocResource.LegacyChunkMetas)
1437 Если (Header.Version < static_cast<uint8>(EIoStoreTocVersion::PartitionSize))
1439   Записывает в Header.PartitionCount значение 1
1440   Записывает в Header.PartitionSize значение MAX_uint64
1443 Вызывает TocStorage.FinalizeRead()
1444 Записывает в OutTocStorage значение MoveTemp(TocStorage)
1446 Возвращает FIoStatus::Ok
```

<a id="sym-1194389"></a>

## FIoStoreTocResource::GetTocChunkInfo

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1449 · function

```
FIoStoreTocChunkInfo FIoStoreTocResource::GetTocChunkInfo(int32 TocEntryIndex) const
```

Возвращает результат GetTocChunkInfoInternal с аргументами *this, TocEntryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1449–1452

```
1451 Возвращает GetTocChunkInfoInternal(*this, TocEntryIndex)
```

<a id="sym-1194390"></a>

## FIoStoreTocResource::BuildResourceFromMappedView

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1454 · function

```
FIoStoreTocResource FIoStoreTocResource::BuildResourceFromMappedView(const FIoStoreTocResourceView & View)
```

AST · строки 1454–1471

```
1456 Объявляет — FIoStoreTocResource Resource;
1457 Записывает в Resource.Header значение View.Header
1458 Записывает в Resource.ChunkIds значение View.ChunkIds
1459 Записывает в Resource.ChunkOffsetLengths значение View.ChunkOffsetLengths
1460 Записывает в Resource.ChunkPerfectHashSeeds значение View.ChunkPerfectHashSeeds
1461 Записывает в Resource.ChunkIndicesWithoutPerfectHash значение View.ChunkIndicesWithoutPerfectHash
1462 Записывает в Resource.CompressionBlocks значение View.CompressionBlocks
1464 Записывает в Resource.CompressionMethods значение View.CompressionMethods
1465 Записывает в Resource.SignatureHash значение View.SignatureHash
1466 Записывает в Resource.ChunkBlockSignatures значение View.ChunkBlockSignatures
1467 Записывает в Resource.DirectoryIndexBuffer значение View.DirectoryIndexBuffer
1468 Записывает в Resource.ChunkMetas значение View.ChunkMetas
1470 Возвращает Resource
```

<a id="sym-1194391"></a>

## FIoStoreTocResource::Read

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1473 · function

```
FIoStatus FIoStoreTocResource::Read(const TCHAR * TocFilePath,EIoStoreTocReadOptions ReadOptions,FIoStoreTocResource & OutTocResource)
```

AST · строки 1473–1485

```
1475 Объявляет — FIoStoreTocResourceView View;
1476 Объявляет — FIoStoreTocResourceStorage Storage;
1477 Объявляет — FIoStatus Status = FIoStoreTocResourceView::Read(TocFilePath, ReadOptions, View, Storage);
1479 Если (Status.IsOk())
1481   Записывает в OutTocResource значение BuildResourceFromMappedView(View)
1484 Возвращает Status
```

<a id="sym-1194392"></a>

## FormatLastErrorMessage

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1487 · function

```
FString FormatLastErrorMessage(const TCHAR * PrefixMessage)
```

AST · строки 1487–1493

```
1489 Объявляет — TCHAR Buffer[256];
1490 Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
1491 Возвращает FString::Printf(TEXT("%s Error: (%u: %s)."), PrefixMessage, LastError, FPlatformMisc::GetSystemErrorMessage(Buffer, UE_ARRAY_COUNT(Buffer), LastError))
```

<a id="sym-1194393"></a>

## FIoStoreTocResource::Write

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1495 · function

```
TIoStatusOr<uint64> FIoStoreTocResource::Write(const TCHAR * TocFilePath,FIoStoreTocResource & TocResource,uint32 CompressionBlockSize,uint64 MaxPartitionSize,const FIoContainerSettings & ContainerSettings)
```

AST · строки 1495–1676

```
1502 Вызывает check(TocFilePath != nullptr)
1504 Объявляет — IPlatformFile& Ipf = FPlatformFileManager::Get().GetPlatformFile();
1505 Объявляет — TUniquePtr<IFileHandle> TocFileHandle(Ipf.OpenWrite(TocFilePath, /* append */ false, /* allowread */ true));
1507 Если (!TocFileHandle)
1509   Объявляет — FIoStatus Status = FIoStatusBuilder(EIoErrorCode::FileOpenFailed) << TEXT("Failed to open IoStore TOC file '") << TocFilePath << TEXT("'");
1510   Возвращает Status
1513 Если (TocResource.ChunkIds.Num() != TocResource.ChunkOffsetLengths.Num())
1515   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Number of TOC chunk IDs doesn't match the number of offsets"))
1518 Если (TocResource.ChunkIds.Num() != TocResource.ChunkMetas.Num())
1520   Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Number of TOC chunk IDs doesn't match the number of chunk meta data"))
1523 Объявляет — bool bHasExplicitCompressionMethodNone = false;
1524 Цикл — for (int32 CompressionMethodIndex = 0; CompressionMethodIndex < TocResource.CompressionMethods.Num(); ++CompressionMethodIndex)
1526   Если (TocResource.CompressionMethods[CompressionMethodIndex].IsNone())
1528     Если (CompressionMethodIndex != 0)
1530       Возвращает FIoStatus(EIoErrorCode::InvalidParameter, TEXT("Compression method None must be the first compression method"))
1532     Записывает в bHasExplicitCompressionMethodNone значение true
1536 Вызывает FMemory::Memzero(&TocResource.Header, sizeof(FIoStoreTocHeader))
1538 Объявляет — FIoStoreTocHeader& TocHeader = TocResource.Header;
1539 Вызывает TocHeader.MakeMagic()
1540 Записывает в TocHeader.Version значение static_cast<uint8>(EIoStoreTocVersion::Latest)
1541 Записывает в TocHeader.TocHeaderSize значение sizeof(TocHeader)
1542 Записывает в TocHeader.TocEntryCount значение TocResource.ChunkIds.Num()
1543 Записывает в TocHeader.TocChunkPerfectHashSeedsCount значение TocResource.ChunkPerfectHashSeeds.Num()
1544 Записывает в TocHeader.TocChunksWithoutPerfectHashCount значение TocResource.ChunkIndicesWithoutPerfectHash.Num()
1545 Записывает в TocHeader.TocCompressedBlockEntryCount значение TocResource.CompressionBlocks.Num()
1546 Записывает в TocHeader.TocCompressedBlockEntrySize значение sizeof(FIoStoreTocCompressedBlockEntry)
1547 Записывает в TocHeader.CompressionBlockSize значение CompressionBlockSize
1548 Записывает в TocHeader.CompressionMethodNameCount значение TocResource.CompressionMethods.Num() - (bHasExplicitCompressionMethodNone ? 1 : 0)
1549 Записывает в TocHeader.CompressionMethodNameLength значение FIoStoreTocResource::CompressionMethodNameLen
1550 Записывает в TocHeader.DirectoryIndexSize значение TocResource.DirectoryIndexBuffer.Num()
1551 Записывает в TocHeader.ContainerId значение ContainerSettings.ContainerId
1552 Записывает в TocHeader.EncryptionKeyGuid значение ContainerSettings.EncryptionKeyGuid
1553 Записывает в TocHeader.ContainerFlags значение ContainerSettings.ContainerFlags
1554 Если (TocHeader.TocEntryCount == 0)
1556   Записывает в TocHeader.PartitionCount значение 0
1557   Записывает в TocHeader.PartitionSize значение MAX_uint64
1559 Иначе
1559   Если (MaxPartitionSize)
1561     Объявляет — const FIoStoreTocCompressedBlockEntry& LastBlock = TocResource.CompressionBlocks.Last();
1562     Объявляет — uint64 LastBlockEnd = LastBlock.GetOffset() + LastBlock.GetCompressedSize() - 1;
1563     Записывает в TocHeader.PartitionCount значение IntCastChecked<uint32>(LastBlockEnd / MaxPartitionSize + 1)
1564     Вызывает check(TocHeader.PartitionCount > 0)
1565     Записывает в TocHeader.PartitionSize значение MaxPartitionSize
1567   Иначе
1569     Записывает в TocHeader.PartitionCount значение 1
1570     Записывает в TocHeader.PartitionSize значение MAX_uint64
1573 Вызывает TocFileHandle->Seek(0)
1576 Если (!TocFileHandle->Write(reinterpret_cast<const uint8*>(&TocResource.Header), sizeof(FIoStoreTocHeader)))
1578   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write TOC header.")))
1582 Если (!WriteArray(TocFileHandle.Get(), TocResource.ChunkIds))
1584   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk ids.")))
1588 Если (!WriteArray(TocFileHandle.Get(), TocResource.ChunkOffsetLengths))
1590   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk offsets.")))
1594 Если (!WriteArray(TocFileHandle.Get(), TocResource.ChunkPerfectHashSeeds))
1596   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk hash seeds.")))
1598 Если (!WriteArray(TocFileHandle.Get(), TocResource.ChunkIndicesWithoutPerfectHash))
1600   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk indices without perfect hash.")))
1604 Если (!WriteArray(TocFileHandle.Get(), TocResource.CompressionBlocks))
1606   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk block entries.")))
1610 Объявляет — ANSICHAR AnsiMethodName[FIoStoreTocResource::CompressionMethodNameLen];
1612 Перебор — for (FName MethodName : TocResource.CompressionMethods)
1614   Если (MethodName.IsNone())
1616     Переходит к следующей итерации — continue;
1618   Вызывает FMemory::Memzero(AnsiMethodName, FIoStoreTocResource::CompressionMethodNameLen)
1619   Вызывает FCStringAnsi::Strncpy(AnsiMethodName, TCHAR_TO_ANSI(*MethodName.ToString()), FIoStoreTocResource::CompressionMethodNameLen)
1621   Если (!TocFileHandle->Write(reinterpret_cast<const uint8*>(AnsiMethodName), FIoStoreTocResource::CompressionMethodNameLen))
1623     Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write compression method TOC entry.")))
1628 Если (EnumHasAnyFlags(TocHeader.ContainerFlags, EIoContainerFlags::Signed))
1630   Объявляет — TArray<uint8> TocSignature, BlockSignature;
1631   Вызывает check(TocResource.ChunkBlockSignatures.Num() == TocResource.CompressionBlocks.Num())
1633   Объявляет — FIoStatus SignatureStatus = CreateContainerSignature( ContainerSettings.SigningKey, TocHeader, TocResource.ChunkBlockSignatures, TocSignature, BlockSignature);
1640   Если (!SignatureStatus .IsOk())
1642     Возвращает SignatureStatus
1645   Вызывает check(TocSignature.Num() == BlockSignature.Num())
1647   Объявляет — const int32 HashSize = TocSignature.Num();
1648   Вызывает TocFileHandle->Write(reinterpret_cast<const uint8*>(&HashSize), sizeof(int32))
1649   Вызывает TocFileHandle->Write(TocSignature.GetData(), HashSize)
1650   Вызывает TocFileHandle->Write(BlockSignature.GetData(), HashSize)
1652   Если (!WriteArray(TocFileHandle.Get(), TocResource.ChunkBlockSignatures))
1654     Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk block signatures.")))
1659 Если (EnumHasAnyFlags(TocHeader.ContainerFlags, EIoContainerFlags::Indexed))
1661   Если (!TocFileHandle->Write(TocResource.DirectoryIndexBuffer.GetData(), TocResource.DirectoryIndexBuffer.Num()))
1663     Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write directory index buffer.")))
1668 Если (!WriteArray(TocFileHandle.Get(), TocResource.ChunkMetas))
1670   Возвращает FIoStatus(EIoErrorCode::WriteError, FormatLastErrorMessage(TEXT("Failed to write chunk meta data.")))
1673 Вызывает TocFileHandle->Flush(true)
1675 Возвращает TocFileHandle->Tell()
```

<a id="sym-1194394"></a>

## FIoStoreTocResource::AsView

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1678 · function

```
FIoStoreTocResourceView FIoStoreTocResource::AsView() const
```

AST · строки 1678–1694

```
1680 Объявляет — FIoStoreTocResourceView Result = {};
1681 Записывает в Result.Header значение Header
1682 Записывает в Result.ChunkIds значение ChunkIds
1683 Записывает в Result.ChunkOffsetLengths значение ChunkOffsetLengths
1684 Записывает в Result.ChunkPerfectHashSeeds значение ChunkPerfectHashSeeds
1685 Записывает в Result.ChunkIndicesWithoutPerfectHash значение ChunkIndicesWithoutPerfectHash
1686 Записывает в Result.CompressionBlocks значение CompressionBlocks
1687 Записывает в Result.CompressionMethods значение CompressionMethods
1688 Записывает в Result.SignatureHash значение SignatureHash
1689 Записывает в Result.ChunkBlockSignatures значение ChunkBlockSignatures
1690 Записывает в Result.DirectoryIndexBuffer значение DirectoryIndexBuffer
1691 Записывает в Result.ChunkMetas значение ChunkMetas
1692 Записывает в Result.LegacyChunkMetas значение {}
1693 Возвращает Result
```

<a id="sym-1194395"></a>

## FIoStoreTocResource::HashChunkIdWithSeed

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1696 · function

```
uint64 FIoStoreTocResource::HashChunkIdWithSeed(int32 Seed,const FIoChunkId & ChunkId)
```

AST · строки 1696–1706

```
1698 Объявляет — const uint8* Data = ChunkId.GetData();
1699 Объявляет — const uint32 DataSize = ChunkId.GetSize();
1700 Объявляет — uint64 Hash = Seed ? static_cast<uint64>(Seed) : 0xcbf29ce484222325;
1701 Цикл — for (uint32 Index = 0; Index < DataSize; ++Index)
1703   Записывает в Hash значение (Hash * 0x00000100000001B3) ^ Data[Index]
1705 Возвращает Hash
```

<a id="sym-1194396"></a>

## FIoStoreReader::GetFilenames

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1708 · function

```
void FIoStoreReader::GetFilenames(TArray<FString> & OutFileList) const
```

AST · строки 1708–1720

```
1710 Объявляет — const FIoDirectoryIndexReader& DirectoryIndex = GetDirectoryIndexReader();
1712 Вызывает DirectoryIndex.IterateDirectoryIndex( FIoDirectoryIndexHandle::RootDirectory(), TEXT(""), [&OutFileList](FStringView Filename, uint32 TocEntryIndex) -> bool { OutFileList.AddUnique(FString(Filename)); return true; })
```

<a id="sym-1194397"></a>

## FIoStoreReader::GetFilenames::__anon7c9953d70b02

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1716 · function

```
bool FIoStoreReader::GetFilenames::__anon7c9953d70b02(FStringView Filename, uint32 TocEntryIndex)
```

Лямбда AST · строки 1716–1719

```
1715 Захват лямбды — [&OutFileList]
1717 Вызывает OutFileList.AddUnique(FString(Filename))
1718 Возвращает true
```

<a id="sym-1194398"></a>

## FIoStoreReader::GetFilenamesByBlockIndex

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1722 · function

```
void FIoStoreReader::GetFilenamesByBlockIndex(const TArray<int32> & InBlockIndexList,TArray<FString> & OutFileList) const
```

AST · строки 1722–1740

```
1724 Объявляет — const FIoDirectoryIndexReader& DirectoryIndex = GetDirectoryIndexReader();
1726 Вызывает DirectoryIndex.IterateDirectoryIndex(FIoDirectoryIndexHandle::RootDirectory(), TEXT(""), [this, &InBlockIndexList, &OutFileList](FStringView Filename, uint32 TocEntryIndex) -> bool { for (int32 BlockIndex : InBlockIndexList) { if (Impl->TocChunkContainsBlockIndex(TocEntryIndex, BlockIndex)) { OutFileList.AddUnique(FString(Filename)); break; } } return true; })
```

<a id="sym-1194399"></a>

## FIoStoreReader::GetFilenamesByBlockIndex::__anon7c9953d70c02

Source/Runtime/Core/Private/IO/IoStore.cpp, строка 1728 · function

```
bool FIoStoreReader::GetFilenamesByBlockIndex::__anon7c9953d70c02(FStringView Filename, uint32 TocEntryIndex)
```

Лямбда AST · строки 1728–1739

```
1727 Захват лямбды — [this, &InBlockIndexList, &OutFileList]
1729 Перебор — for (int32 BlockIndex : InBlockIndexList)
1731   Если (Impl->TocChunkContainsBlockIndex(TocEntryIndex, BlockIndex))
1733     Вызывает OutFileList.AddUnique(FString(Filename))
1734     Выходит из ближайшего цикла или switch — break;
1738 Возвращает true
```

<a id="sym-1194400"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 16 · prototype

```
LLM_DEFINE_TAG(PackageId_ReverseMapping)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1194401"></a>

## FPackageId::FromName

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 27 · function

```
FPackageId FPackageId::FromName(const FName & Name)
```

AST · строки 27–48

```
29 Объявляет — TCHAR NameStr[FName::StringBufferSize + 2];
30 Объявляет — uint32 NameLen = Name.ToString(NameStr);
32 Цикл — for (uint32 I = 0; I < NameLen; ++I)
34   Записывает в NameStr[I] значение TChar<TCHAR>::ToLower(NameStr[I])
36 Объявляет — uint64 Hash = CityHash64(reinterpret_cast<const char*>(NameStr), NameLen * sizeof(TCHAR));
37 Вызывает checkf(Hash != InvalidId, TEXT("Package name hash collision \"%s\" and InvalidId"), NameStr)
39 Ветка препроцессора — #if WITH_PACKAGEID_NAME_MAP
41   Объявляет — UE::TWriteScopeLock ScopeWriteLock(PackageIdImpl::Lock);
42   Вызывает LLM_SCOPE_BYTAG(PackageId_ReverseMapping)
43   Объявляет — FName EntryName = PackageIdImpl::Entries.FindOrAdd(Hash, Name);
44   Вызывает checkf(EntryName.GetDisplayIndex() == Name.GetDisplayIndex() || EntryName.GetComparisonIndex() == Name.GetComparisonIndex(), TEXT("FPackageId collision: %llu for both %s and %s"), Hash, *Name.ToString(), *EntryName.ToString())
47 Возвращает FPackageId(Hash)
```

<a id="sym-1194402"></a>

## FPackageId::GetName

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 51 · function

```
FName FPackageId::GetName() const
```

AST · строки 51–55

```
53 Объявляет — UE::TReadScopeLock ScopeReadLock(PackageIdImpl::Lock);
54 Возвращает PackageIdImpl::Entries.FindRef(Id)
```

<a id="sym-1194403"></a>

## operator <<

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 58 · function

```
FArchive & operator <<(FArchive & Ar,FPackageId & Value)
```

Границы Ctags · строки 58–62

```
60 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Value
61 Возвращает Ar
```

<a id="sym-1194404"></a>

## operator <<

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 64 · function

```
void operator <<(FStructuredArchiveSlot Slot,FPackageId & Value)
```

AST · строки 64–67

```
66 Операция — Slot << Value.Id
```

<a id="sym-1194405"></a>

## SerializeForLog

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 69 · function

```
void SerializeForLog(FCbWriter & Writer,const FPackageId & Value)
```

AST · строки 69–90

```
71 Вызывает Writer.BeginObject()
72 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("PackageId"))
74 Объявляет — TUtf8StringBuilder<FName::StringBufferSize> TextBuilder;
75 Вызывает TextBuilder.Appendf("0x%llX", Value.Id)
77 Ветка препроцессора — #if WITH_PACKAGEID_NAME_MAP
78   Объявляет — const FName Name = Value.GetName();
79   Операция — TextBuilder << " (" << Name << ")"
82 Вызывает Writer.AddString(ANSITEXTVIEW("$text"), TextBuilder)
83 Вызывает Writer.AddInteger(ANSITEXTVIEW("Id"), Value.Id)
85 Ветка препроцессора — #if WITH_PACKAGEID_NAME_MAP
86   Вызывает Writer.AddString(ANSITEXTVIEW("Name"), WriteToUtf8String<FName::StringBufferSize>(Name))
89 Вызывает Writer.EndObject()
```

<a id="sym-1194406"></a>

## LexToString

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 92 · function

```
FString LexToString(const FPackageId & PackageId)
```

AST · строки 92–95

```
94 Возвращает FString::Printf(TEXT("%llX"), PackageId.Value())
```

<a id="sym-1194407"></a>

## LexFromString

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 97 · function

```
void LexFromString(FPackageId & Out,FStringView String)
```

AST · строки 97–119

```
99 Если (String.IsEmpty())
101   Записывает в Out значение FPackageId()
102   Завершает вызов без значения
105 Если (String.StartsWith(TEXT("0x"), ESearchCase::IgnoreCase))
107   Вызывает String.RightChopInline(2)
110 Если (String.Len() == sizeof(uint64) * 2)
112   Записывает в Out значение FPackageId::FromValue(FParse::HexNumber64(String))
114 Иначе
117   Записывает в Out значение FPackageId::FromName(FName(String))
```

<a id="sym-1194408"></a>

## LexFromString

Source/Runtime/Core/Private/IO/PackageId.cpp, строка 121 · function

```
void LexFromString(FPackageId & Out,const TCHAR * String)
```

AST · строки 121–131

```
123 Если (String != nullptr)
125   Вызывает LexFromString(Out, FStringView(String))
127 Иначе
129   Записывает в Out значение FPackageId()
```

<a id="sym-1194409"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 17 · prototype

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187333) · [вариант 2](symbols-1195.md#sym-1194414) · [вариант 3](symbols-1202.md#sym-1201559) · [вариант 4](symbols-1202.md#sym-1201578) · [вариант 5](symbols-1202.md#sym-1201989)

<a id="sym-1194410"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 18 · prototype

```
FBacktracer::~FBacktracer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187334) · [вариант 2](symbols-1195.md#sym-1194415) · [вариант 3](symbols-1202.md#sym-1201560) · [вариант 4](symbols-1202.md#sym-1201579) · [вариант 5](symbols-1202.md#sym-1201990)

<a id="sym-1194411"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 19 · prototype

```
FBacktracer * FBacktracer::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187335) · [вариант 2](symbols-1195.md#sym-1194416) · [вариант 3](symbols-1202.md#sym-1201561) · [вариант 4](symbols-1202.md#sym-1201580) · [вариант 5](symbols-1202.md#sym-1201991)

<a id="sym-1194412"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 20 · prototype

```
uint32 FBacktracer::GetBacktraceId(uint64 * StackFrames,uint32 NumStackFrames)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187336) · [вариант 2](symbols-1195.md#sym-1194417)

<a id="sym-1194413"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 21 · prototype

```
uint32 FBacktracer::GetBacktraceId(void * ReturnAddress)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187337) · [вариант 2](symbols-1195.md#sym-1194418) · [вариант 3](symbols-1202.md#sym-1201992)

<a id="sym-1194414"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 32 · function

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 32–36

```
33 Инициализирует — : CallstackTracer(InMalloc)
35 Записывает в Instance значение this
```

<a id="sym-1194415"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 39 · function

```
FBacktracer::~FBacktracer()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1194416"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 44 · function

```
FBacktracer * FBacktracer::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 44–47

```
46 Возвращает Instance
```

<a id="sym-1194417"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 50 · function

```
uint32 FBacktracer::GetBacktraceId(uint64 * StackFrames,uint32 NumStackFrames)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 50–78

```
52 Ветка препроцессора — #if !UE_BUILD_SHIPPING
53   Если (NumStackFrames == 0)
55     Возвращает 0
58   Объявляет — FCallstackTracer::FBacktraceEntry BacktraceEntry;
59   Объявляет — uint64 BacktraceId = 0;
60   Цикл — for (int32 Index = 0; Index < NumStackFrames; Index++)
63     Обновляет BacktraceId операцией += с StackFrames[Index]
64     Обновляет BacktraceId операцией *= с 0x30be8efa499c249dull
68   Записывает в BacktraceEntry.Hash значение BacktraceId
69   Записывает в BacktraceEntry.FrameCount значение NumStackFrames
70   Записывает в BacktraceEntry.Frames значение StackFrames
74   Возвращает CallstackTracer.AddCallstack(BacktraceEntry)
75   Ветка препроцессора — #else
76     Возвращает 0
```

<a id="sym-1194418"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 81 · function

```
uint32 FBacktracer::GetBacktraceId(void * ReturnAddress)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 81–106

```
83 Ветка препроцессора — #if !UE_BUILD_SHIPPING
84   Объявляет — uint64 StackFrames[UE_CALLSTACK_TRACE_MAX_FRAMES];
86   Объявляет — uint32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTrace(StackFrames, UE_ARRAY_COUNT(StackFrames));
88   Если (NumStackFrames > 0)
91     Объявляет — uint32 StartFromIndex = 0;
92     Цикл — for (int32 Index = 0; Index < NumStackFrames; Index++)
94       Если (StackFrames[Index] == (uint64)ReturnAddress)
96         Записывает в StartFromIndex значение Index
97         Выходит из ближайшего цикла или switch — break;
101     Возвращает GetBacktraceId(StackFrames + StartFromIndex, NumStackFrames - StartFromIndex)
105 Возвращает 0
```

<a id="sym-1194419"></a>

## Modules_Initialize

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 109 · prototype

```
void Modules_Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1188.md#sym-1187340) · [строка 130](symbols-1195.md#sym-1194421) · [строка 1036](symbols-1202.md#sym-1201588) · [строка 141](symbols-1202.md#sym-1201995)

<a id="sym-1194420"></a>

## CallstackTrace_CreateInternal

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 112 · function

```
void CallstackTrace_CreateInternal(FMalloc * Malloc)
```

AST · строки 112–122

```
114 Если (FBacktracer::Get() != nullptr)
116   Завершает вызов без значения
120 Объявляет — void* Alloc = Malloc->Malloc(sizeof(FBacktracer), alignof(FBacktracer));
121 Операция — new (Alloc) FBacktracer(Malloc)
```

<a id="sym-1194421"></a>

## CallstackTrace_InitializeInternal

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 125 · function

```
void CallstackTrace_InitializeInternal()
```

AST · строки 125–133

```
127 Если (FBacktracer* Instance = FBacktracer::Get())
129   Ветка препроцессора — #if !UE_BUILD_SHIPPING
130     Вызывает Modules_Initialize()
```

<a id="sym-1194422"></a>

## CallstackTrace_GetCurrentId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 136 · function

```
uint32 CallstackTrace_GetCurrentId()
```

AST · строки 136–150

```
138 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CallstackChannel))
140   Возвращает 0
143 Объявляет — void* ReturnAddress = PLATFORM_RETURN_ADDRESS_FOR_CALLSTACKTRACING();
144 Если (FBacktracer* Instance = FBacktracer::Get())
146   Возвращает Instance->GetBacktraceId(ReturnAddress)
149 Возвращает 0
```

<a id="sym-1194423"></a>

## CallstackTrace_GetExternalCallstackId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.cpp, строка 153 · function

```
uint32 CallstackTrace_GetExternalCallstackId(uint64 * Frames,uint32 Count)
```

AST · строки 153–161

```
155 Если (FBacktracer* Instance = FBacktracer::Get())
157   Возвращает Instance->GetBacktraceId(Frames, Count)
160 Возвращает 0
```

<a id="sym-1194424"></a>

## CallstackTrace_GetExternalCallstackId

Source/Runtime/Core/Private/IOS/IOSCallstackTrace.h, строка 11 · prototype

```
uint32 CallstackTrace_GetExternalCallstackId(uint64 * Frames,uint32 Count)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194423)

<a id="sym-1194425"></a>

## FIOSChunkInstall::FIOSChunkInstall

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 8 · function

```
FIOSChunkInstall::FIOSChunkInstall()
```

Передаёт управление GetChunkLocation с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 8–12

```
11 Вызывает GetChunkLocation(1)
```

<a id="sym-1194426"></a>

## FIOSChunkInstall::~FIOSChunkInstall

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 15 · function

```
FIOSChunkInstall::~FIOSChunkInstall()
```

Передаёт управление ShutDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает ShutDown()
```

<a id="sym-1194427"></a>

## FIOSChunkInstall::ShutDown

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 21 · function

```
void FIOSChunkInstall::ShutDown()
```

AST с фрагментами · строки 21–29

```
24 Цикл — for ( TMap<uint32, FIOSChunkStatus>::TIterator It(ChunkStatus); It; ++It )
26   Объявляет — FIOSChunkStatus Status = It.Value();
27   Фрагмент с неоднозначным синтаксисом — [Status.Request endAccessingResources]
27   Операция — ;
```

<a id="sym-1194428"></a>

## FIOSChunkInstall::GetChunkLocation

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 32 · function

```
EChunkLocation::Type FIOSChunkInstall::GetChunkLocation(uint32 ChunkID)
```

Возвращает результат GetChunkLocation с аргументами ChunkID, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetChunkLocation(ChunkID, false)
```

<a id="sym-1194429"></a>

## FIOSChunkInstall::GetChunkLocation

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 38 · function

```
EChunkLocation::Type FIOSChunkInstall::GetChunkLocation(uint32 ChunkID,bool bSkipMount)
```

AST · строки 38–56

```
41 Объявляет — FIOSChunkStatus* CurStatus = ChunkStatus.Find(ChunkID);
44 Если (CurStatus && (CurStatus->Request.progress.fractionCompleted == 1.0f) && MountedChunks.Find(ChunkID))
46   Возвращает EChunkLocation::LocalFast
50 Если (!CurStatus)
52   Вызывает PrioritizeChunk(ChunkID, EChunkPriority::Immediate)
55 Возвращает EChunkLocation::NotAvailable
```

<a id="sym-1194430"></a>

## FIOSChunkInstall::GetProgressReportingTypeSupported

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 59 · function

```
bool FIOSChunkInstall::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

AST · строки 59–72

```
61 Объявляет — bool bSupported = false;
62 Выбор ветви — switch (ReportType)
64   Ветка EChunkProgressReportingType::PercentageComplete
65     Записывает в bSupported значение true
66     Выходит из ближайшего цикла или switch — break;
67   Ветка default
68     Записывает в bSupported значение false
69     Выходит из ближайшего цикла или switch — break;
71 Возвращает bSupported
```

<a id="sym-1194431"></a>

## FIOSChunkInstall::GetChunkProgress

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 75 · function

```
float FIOSChunkInstall::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

AST · строки 75–89

```
77 Объявляет — float Val;
78 Выбор ветви — switch(ReportType)
80   Ветка EChunkProgressReportingType::PercentageComplete
81     Записывает в Val значение GetChunkPercentComplete(ChunkID)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка default
84     Вызывает UE_LOGF(LogChunkInstaller, Error, "Unsupported ProgressReportType: %i", (int)ReportType)
85     Записывает в Val значение 0.0f
86     Выходит из ближайшего цикла или switch — break;
88 Возвращает Val
```

<a id="sym-1194432"></a>

## FIOSChunkInstall::GetChunkPercentComplete

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 92 · function

```
float FIOSChunkInstall::GetChunkPercentComplete(uint32 ChunkID)
```

AST · строки 92–103

```
95 Объявляет — const FIOSChunkStatus* CurStatus = ChunkStatus.Find(ChunkID);
97 Если (CurStatus)
99   Возвращает ((float)CurStatus->Request.progress.fractionCompleted) * 100.0f
102 Возвращает 0.0f
```

<a id="sym-1194433"></a>

## FIOSChunkInstall::GetInstallSpeed

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 106 · function

```
EChunkInstallSpeed::Type FIOSChunkInstall::GetInstallSpeed()
```

AST · строки 106–111

```
110 Возвращает EChunkInstallSpeed::Fast
```

<a id="sym-1194434"></a>

## FIOSChunkInstall::SetInstallSpeed

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 114 · function

```
bool FIOSChunkInstall::SetInstallSpeed(EChunkInstallSpeed::Type InstallSpeed)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–119

```
118 Возвращает true
```

<a id="sym-1194435"></a>

## FIOSChunkInstall::PrioritizeChunk

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 122 · function

```
bool FIOSChunkInstall::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

AST с фрагментами · строки 122–171

```
125 Объявляет — FString RequestIDs = FString::Printf(TEXT("Chunk%d"), ChunkID);
126 Объявляет — NSString* ID = RequestIDs.GetNSString();
127 Объявляет — NSSet<NSString* > * tags = [[NSSet alloc] initWithObjects:&ID count:1]; NSBundleResourceRequest* ChunkRequest = [[NSBundleResourceRequest alloc] initWithTags:tags];
131 Записывает в ChunkRequest.loadingPriority значение 1.0f - (float)Priority/2.0f
134 Объявляет — FIOSChunkStatus Status;
135 Записывает в Status.Request значение ChunkRequest
136 Вызывает ChunkStatus.Add(ChunkID, Status)
139 Фрагмент с неоднозначным синтаксисом — [ChunkRequest beginAccessingResourcesWithCompletionHandler:^(NSError* error)
141 Если (error)
144   Вызывает NSLog(@"Error: %@", error)
146 Иначе
149   Если (!MountedChunks.Find(ChunkID))
151     Объявляет — FIOSChunkStatus* FoundStatus = ChunkStatus.Find(ChunkID);
152     Объявляет — NSBundle* Bundle = FoundStatus->Request.bundle;
153     Объявляет — FString PakFileName = FString::Printf(TEXT("pakchunk%i-ios.pak"), ChunkID);
154     Объявляет — NSString* ResourcePath = [Bundle pathForResource: PakFileName.GetNSString() ofType:nil]; NSLog(@"ResourcePath: %@", ResourcePath);
156     Объявляет — IPakFile* PakFile = FCoreDelegates::MountPak.Execute(FString(ResourcePath), 0);
157     Если (PakFile)
159       Вызывает MountedChunks.Add(ChunkID)
160       Вызывает InstallDelegate.Broadcast(ChunkID, true)
162     Иначе
164       Вызывает UE_LOGF(LogChunkInstaller, Warning, "NSBundle Chunk %i couldn't be mounted.", ChunkID)
165       Вызывает InstallDelegate.Broadcast(ChunkID, false)
169 Фрагмент с неоднозначным синтаксисом — ]
169 Операция — ;
170 Возвращает true
```

<a id="sym-1194436"></a>

## FIOSChunkInstall::DebugStartNextChunk

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.cpp, строка 174 · function

```
bool FIOSChunkInstall::DebugStartNextChunk()
```

AST · строки 174–183

```
176 Ветка препроцессора — #if !UE_BUILD_SHIPPING
177   Объявляет — static uint32 NextChunkID = 0;
182 Возвращает true
```

<a id="sym-1194437"></a>

## FIOSChunkInstall::FIOSChunkInstall

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 21 · prototype

```
FIOSChunkInstall::FIOSChunkInstall()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194425)

<a id="sym-1194438"></a>

## FIOSChunkInstall::~FIOSChunkInstall

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 22 · prototype

```
FIOSChunkInstall::~FIOSChunkInstall()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194426)

<a id="sym-1194439"></a>

## FIOSChunkInstall::GetProgressReportingTypeSupported

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 30 · prototype

```
bool FIOSChunkInstall::GetProgressReportingTypeSupported(EChunkProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194430)

Комментарий исходника

```
Check if a given reporting type is supported.

@param ReportType Enum specifying how progress is reported.
@return true if reporting type is supported on the current platform.
```

<a id="sym-1194440"></a>

## FIOSChunkInstall::GetChunkProgress

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 39 · prototype

```
float FIOSChunkInstall::GetChunkProgress(uint32 ChunkID,EChunkProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194431)

Комментарий исходника

```
Get the current install progress of a chunk.  Let the user specify report type for platforms that support more than one.

@param ChunkID The id of the chunk to check.
@param ReportType The type of progress report you want.
@return A value whose meaning is dependent on the ReportType param.
```

<a id="sym-1194441"></a>

## FIOSChunkInstall::GetInstallSpeed

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 46 · prototype

```
EChunkInstallSpeed::Type FIOSChunkInstall::GetInstallSpeed()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194433)

Комментарий исходника

```
Inquire about the priority of chunk installation vs. game IO.

@return Paused, low or high priority.
```

<a id="sym-1194442"></a>

## FIOSChunkInstall::SetInstallSpeed

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 54 · prototype

```
bool FIOSChunkInstall::SetInstallSpeed(EChunkInstallSpeed::Type InstallSpeed)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194434)

Комментарий исходника

```
Specify the priority of chunk installation vs. game IO.

@param InstallSpeed Pause, low or high priority.
@return false if the operation is not allowed, otherwise true.
```

<a id="sym-1194443"></a>

## FIOSChunkInstall::PrioritizeChunk

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 63 · prototype

```
bool FIOSChunkInstall::PrioritizeChunk(uint32 ChunkID,EChunkPriority::Type Priority)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194435)

Комментарий исходника

```
Hint to the installer that we would like to prioritize a specific chunk

@param ChunkID The id of the chunk to prioritize.
@param Priority The priority for the chunk.
@return false if the operation is not allowed or the chunk doesn't exist, otherwise true.
```

<a id="sym-1194444"></a>

## FIOSChunkInstall::DebugStartNextChunk

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 71 · prototype

```
bool FIOSChunkInstall::DebugStartNextChunk()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194436)

Комментарий исходника

```
Debug function to start transfer of next chunk in the transfer list.  When in PlayGo HostFS emulation, this is the only
way moving out of network-local will happen for a chunk.	 Does nothing in a shipping build.

@return true if the operation succeeds.
```

<a id="sym-1194445"></a>

## FIOSChunkInstall::GetChunkLocation

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 81 · prototype

```
EChunkLocation::Type FIOSChunkInstall::GetChunkLocation(uint32 ChunkID)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194428)

Комментарий исходника

```
Get the current location of a chunk.

@param ChunkID The id of the chunk to check.
@return Enum specifying whether the chunk is available to use, waiting to install, or does not exist.
```

<a id="sym-1194446"></a>

## FIOSChunkInstall::GetChunkLocation

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 89 · prototype

```
EChunkLocation::Type FIOSChunkInstall::GetChunkLocation(uint32 ChunkID,bool bSkipMount)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194429)

Комментарий исходника

```
Get the current location of a chunk.

@param ChunkID The id of the chunk to check.
@return Enum specifying whether the chunk is available to use, waiting to install, or does not exist.
```

<a id="sym-1194447"></a>

## FIOSChunkInstall::GetChunkPercentComplete

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 97 · prototype

```
float FIOSChunkInstall::GetChunkPercentComplete(uint32 ChunkID)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194432)

Комментарий исходника

```
Get the current percent downloaded of a chunk.

@param ChunkID The id of the chunk to check.
@return Percent downloaded in 99.99 format.
```

<a id="sym-1194448"></a>

## FIOSChunkInstall::ShutDown

Source/Runtime/Core/Private/IOS/IOSChunkInstaller.h, строка 100 · prototype

```
void FIOSChunkInstall::ShutDown()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194427)

Комментарий исходника

```
Unload PlayGo and free everything up
```

<a id="sym-1194449"></a>

## FIOSErrorOutputDevice::FIOSErrorOutputDevice

Source/Runtime/Core/Private/IOS/IOSErrorOutputDevice.cpp, строка 16 · function

```
FIOSErrorOutputDevice::FIOSErrorOutputDevice()
```

AST · строки 16–19

```
17 Инициализирует — : ErrorPos(0)
18 Пустое тело функции.
```

<a id="sym-1194450"></a>

## FIOSErrorOutputDevice::Serialize

Source/Runtime/Core/Private/IOS/IOSErrorOutputDevice.cpp, строка 21 · function

```
void FIOSErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 21–33

```
23 Вызывает FPlatformMisc::LowLevelOutputDebugString(*FOutputDeviceHelper::FormatLogLine(Verbosity, Category, Msg, GPrintLogTimes))
23 Если ( GIsGuarded )
25   Вызывает UE_DEBUG_BREAK()
27 Иначе
30   Вызывает HandleError()
31   Вызывает FPlatformMisc::RequestExit( true, TEXT("FIOSErrorOutputDevice::Serialize"))
```

<a id="sym-1194451"></a>

## FIOSErrorOutputDevice::HandleError

Source/Runtime/Core/Private/IOS/IOSErrorOutputDevice.cpp, строка 35 · function

```
void FIOSErrorOutputDevice::HandleError()
```

AST с фрагментами · строки 35–97

```
38 Объявляет — static int32 CallCount = 0;
39 Объявляет — int32 NewCallCount = FPlatformAtomics::InterlockedIncrement(&CallCount);
40 Если (NewCallCount != 1)
42   Вызывает UE_LOGF(LogIOS, Error, "HandleError re-entered." )
43   Завершает вызов без значения
46 Записывает в GIsGuarded значение 0
47 Записывает в GIsRunning значение 0
48 Записывает в GIsCriticalError значение 1
49 Записывает в GLogConsole значение NULL
50 Записывает в GErrorHist[UE_ARRAY_COUNT(GErrorHist) - 1] значение 0
53 Фрагмент с неоднозначным синтаксисом — #if !NO_LOGGING NSArray<NSString *>* CallStackSymbols = [NSThread callStackSymbols]; int32 Status = 0; static_assert(sizeof(GErrorHist[0]) == 2 * sizeof(char)); int Pos = 0; // In unit of TCHAR, aka wide char int NumbersOfLinesToSkip = 5; // First 5 lines of callstacks are just error output stuff for (NSString* Line in CallStackSymbols) { if ([CallStackSymbols indexOfObject:Line] < NumbersOfLinesToSkip) { continue; } if (Pos >= sizeof(GErrorHist)) { break; } // Try to demangle the function name NSMutableArray<NSString *>* SubStrings = [NSMutableArray arrayWithArray:[Line componentsSeparatedByString:@" "]]; // last part of the string should look like "_ZN21FIOSErrorOutputDevice11HandleErrorEv + 248" const int NameIndex = 3; // function name is 3rd from last if (SubStrings.count >= NameIndex && [SubStrings[SubStrings.count - NameIndex + 1] isEqualToString:@"+"]) { char* DemangledName = abi::__cxa_demangle([SubStrings[SubStrings.count - NameIndex] cStringUsingEncoding:NSUTF8StringEncoding], NULL, NULL, &Status); if (Status >= 0) { SubStrings[SubStrings.count - NameIndex] = [NSString stringWithCString:DemangledName encoding:NSUTF8StringEncoding]; } free(DemangledName); } Line = [SubStrings componentsJoinedByString:@" "]; // NSString does not understand wide CString [Line getCString:(char *)(GErrorHist + Pos) maxLength:(sizeof(GErrorHist) - Pos) * 2 encoding:NSUTF16StringEncoding]; Pos += [Line lengthOfBytesUsingEncoding:NSUTF16StringEncoding] / 2; // Append L'\n' instead of L'\0' *(GErrorHist + Pos) = L'\n'; Pos++; } FDebug::LogFormattedMessageWithCallstack(LogIOS.GetCategoryName(), __FILE__, __LINE__, TEXT("=== Critical error: ==="), GErrorHist, ELogVerbosity::Error); #endif GLog->Panic();
```

<a id="sym-1194452"></a>

## FIOSMallocZone::FIOSMallocZone

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 10 · function

```
FIOSMallocZone::FIOSMallocZone(uint64 const InitialSize)
```

AST · строки 10–13

```
11 Инициализирует — : MemoryZone( malloc_create_zone( InitialSize, 0 ) )
12 Пустое тело функции.
```

<a id="sym-1194453"></a>

## FIOSMallocZone::~FIOSMallocZone

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 15 · function

```
FIOSMallocZone::~FIOSMallocZone()
```

AST · строки 15–21

```
17 Если ( MemoryZone )
19   Вызывает malloc_destroy_zone( MemoryZone )
```

<a id="sym-1194454"></a>

## FIOSMallocZone::Malloc

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 23 · function

```
void * FIOSMallocZone::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 23–28

```
25 Вызывает check( MemoryZone )
26 Объявляет — void* Result = malloc_zone_malloc( MemoryZone, Size );
27 Возвращает Result
```

<a id="sym-1194455"></a>

## FIOSMallocZone::Realloc

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 30 · function

```
void * FIOSMallocZone::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 30–35

```
32 Вызывает check( MemoryZone )
33 Объявляет — void* Result = malloc_zone_realloc( MemoryZone, Ptr, NewSize );
34 Возвращает Result
```

<a id="sym-1194456"></a>

## FIOSMallocZone::Free

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 37 · function

```
void FIOSMallocZone::Free(void * Ptr)
```

AST · строки 37–41

```
39 Вызывает check( MemoryZone )
40 Вызывает malloc_zone_free( MemoryZone, Ptr )
```

<a id="sym-1194457"></a>

## FIOSMallocZone::GetAllocationSize

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 43 · function

```
bool FIOSMallocZone::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 43–47

```
45 Записывает в SizeOut значение malloc_size( Original )
46 Возвращает SizeOut > 0
```

<a id="sym-1194458"></a>

## FIOSMallocZone::IsInternallyThreadSafe

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 49 · function

```
bool FIOSMallocZone::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-1194459"></a>

## FIOSMallocZone::ValidateHeap

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 54 · function

```
bool FIOSMallocZone::ValidateHeap()
```

AST · строки 54–58

```
56 Вызывает check( MemoryZone )
57 Возвращает malloc_zone_check( MemoryZone )
```

<a id="sym-1194460"></a>

## FIOSMallocZone::GetDescriptiveName

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 60 · function

```
const TCHAR * FIOSMallocZone::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "MallocZone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("MallocZone")
```

<a id="sym-1194461"></a>

## FIOSMallocCrashHandler::FIOSMallocCrashHandler

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 65 · function

```
FIOSMallocCrashHandler::FIOSMallocCrashHandler(uint64 const InitialSize)
```

AST · строки 65–72

```
66 Инициализирует — : FIOSMallocZone( InitialSize ) , OriginalHeap(UE::Private::GMalloc) , CrashContext( nullptr ) , ThreadId( -1 )
71 Вызывает check(UE::Private::GMalloc)
```

<a id="sym-1194462"></a>

## FIOSMallocCrashHandler::~FIOSMallocCrashHandler

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 74 · function

```
FIOSMallocCrashHandler::~FIOSMallocCrashHandler()
```

AST · строки 74–81

```
77 Если ( ThreadId != -1 )
79   Записывает в MemoryZone значение nullptr
```

<a id="sym-1194463"></a>

## FIOSMallocCrashHandler::Enable

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 83 · function

```
void FIOSMallocCrashHandler::Enable(FIOSCrashContext * Context,uint32 CrashedThreadId)
```

AST · строки 83–94

```
85 Вызывает check(Context)
86 Записывает в CrashContext значение Context
87 Записывает в ThreadId значение CrashedThreadId
88 Записывает в OriginalHeap значение UE::Private::GMalloc
89 Если (PLATFORM_USES_FIXED_GMalloc_CLASS && GFixedMallocLocationPtr)
91   Записывает в *GFixedMallocLocationPtr значение this
93 Записывает в UE::Private::GMalloc значение this
```

<a id="sym-1194464"></a>

## FIOSMallocCrashHandler::SetContext

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 96 · function

```
void FIOSMallocCrashHandler::SetContext(FIOSCrashContext * Context)
```

AST · строки 96–100

```
98 Вызывает check(Context)
99 Записывает в CrashContext значение Context
```

<a id="sym-1194465"></a>

## FIOSMallocCrashHandler::Malloc

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 102 · function

```
void * FIOSMallocCrashHandler::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 102–115

```
104 Объявляет — void* Result = nullptr;
105 Если ( IsOnCrashedThread() )
107   Записывает в Result значение FIOSMallocZone::Malloc( Size, Alignment )
108   Если ( !Result )
110     Вызывает check(CrashContext)
111     Вызывает CrashContext->GenerateCrashInfo()
114 Возвращает Result
```

<a id="sym-1194466"></a>

## FIOSMallocCrashHandler::Realloc

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 117 · function

```
void * FIOSMallocCrashHandler::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 117–158

```
119 Объявляет — void* Result = nullptr;
120 Если ( IsOnCrashedThread() )
122   Если ( Ptr == nullptr || MemoryZone->size( MemoryZone, Ptr ) > 0 )
124     Записывает в Result значение FIOSMallocZone::Realloc( Ptr, NewSize, Alignment )
125     Если ( NewSize && !Result )
127       Вызывает check(CrashContext)
128       Вызывает CrashContext->GenerateCrashInfo()
131   Иначе
131     Если ( NewSize )
133       Если ( FCStringWide::Strcmp( OriginalHeap->GetDescriptiveName(), TEXT("ANSI") ) != 0 )
135         Объявляет — SIZE_T OldSize = 0;
136         Если ( OriginalHeap->GetAllocationSize( Ptr, OldSize ) )
138           Записывает в Result значение Malloc( NewSize, Alignment )
139           Если ( Result )
141             Вызывает FMemory::Memcpy( Result, Ptr, FMath::Min( NewSize, OldSize ) )
143           Иначе
145             Вызывает check(CrashContext)
146             Вызывает CrashContext->GenerateCrashInfo()
150       Иначе
152         Вызывает check(CrashContext)
153         Вызывает CrashContext->GenerateCrashInfo()
157 Возвращает Result
```

<a id="sym-1194467"></a>

## FIOSMallocCrashHandler::Free

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 160 · function

```
void FIOSMallocCrashHandler::Free(void * Ptr)
```

AST · строки 160–166

```
162 Если ( IsOnCrashedThread() && Ptr && MemoryZone->size( MemoryZone, Ptr ) > 0 )
164   Вызывает FIOSMallocZone::Free( Ptr )
```

<a id="sym-1194468"></a>

## FIOSMallocCrashHandler::GetAllocationSize

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 168 · function

```
bool FIOSMallocCrashHandler::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 168–176

```
170 Записывает в SizeOut значение 0
171 Если ( IsOnCrashedThread() && Original )
173   Записывает в SizeOut значение MemoryZone->size( MemoryZone, Original )
175 Возвращает SizeOut > 0
```

<a id="sym-1194469"></a>

## FIOSMallocCrashHandler::GetDescriptiveName

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 178 · function

```
const TCHAR * FIOSMallocCrashHandler::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "MallocCrashHandler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает TEXT("MallocCrashHandler")
```

<a id="sym-1194470"></a>

## FIOSMallocCrashHandler::IsOnCrashedThread

Source/Runtime/Core/Private/IOS/IOSMallocZone.cpp, строка 183 · function

```
bool FIOSMallocCrashHandler::IsOnCrashedThread(void)
```

AST · строки 183–195

```
187 Если ( ThreadId == FPlatformTLS::GetCurrentThreadId() )
189   Возвращает true
191 Иначе
193   Вызывает FPlatformProcess::SleepInfinite()
```

<a id="sym-1194471"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/IOS/IOSMemoryTrace.cpp, строка 22 · prototype

```
FMalloc * MemoryTrace_CreateInternal(FMalloc *,int,const ANSICHAR * const *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1188.md#sym-1187404)

<a id="sym-1194472"></a>

## MemoryTrace_Create

Source/Runtime/Core/Private/IOS/IOSMemoryTrace.cpp, строка 25 · function

```
FMalloc * MemoryTrace_Create(FMalloc * InMalloc)
```

AST с фрагментами · строки 25–59

```
27 Объявляет — FMalloc* Result = InMalloc;
29 Объявляет — NSArray* DocumentsPaths = NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES);
30 Объявляет — NSString* DocumentsDirectory = [DocumentsPaths objectAtIndex:0]; NSString* DocsCmdLinePath = [[DocumentsDirectory stringByAppendingPathComponent:@"uecommandline.txt"] retain];
32 Объявляет — NSString* BundleCmdLinePath = [[[[NSBundle mainBundle] bundlePath] stringByAppendingPathComponent:@"uecommandline.txt"] retain];
33 Объявляет — NSFileManager* FileManager = [NSFileManager defaultManager]; // try Documents folder and if there is no command line there, try the one in the bundle NSString* CmdLinePaths[] = { DocsCmdLinePath, BundleCmdLinePath };
38 Цикл — for (int i=0;i<2;i++)
40   Фрагмент с неоднозначным синтаксисом — if ([FileManager fileExistsAtPath:CmdLinePaths[i]]) { NSError* Error = nil; NSString* CmdLine = [[NSString stringWithContentsOfFile:CmdLinePaths[i] encoding:NSUTF8StringEncoding error:&Error] retain]; if (Error == nil) { int32 ArgC = 2; const char* ArgV[] = { "UE5", (char*)[CmdLine UTF8String] }; Result = MemoryTrace_CreateInternal(InMalloc, ArgC, ArgV); [CmdLine release]; break; } } } [DocsCmdLinePath release]; [BundleCmdLinePath release]; return Result;
```

<a id="sym-1194473"></a>

## Modules_Initialize

Source/Runtime/Core/Private/IOS/IOSModuleDiagnostics.cpp, строка 8 · function

```
void Modules_Initialize()
```

AST · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-1194474"></a>

## Modules_Initialize

Source/Runtime/Core/Private/IOS/IOSModuleDiagnostics.cpp, строка 34 · function

```
void Modules_Initialize()
```

AST с фрагментами · строки 34–130

```
36 Объявляет — using namespace UE::Trace;
38 Объявляет — constexpr uint32 SizeOfSymbolFormatString = 4;
39 Операция — UE_TRACE_LOG(Diagnostics, ModuleInit, ModuleChannel, sizeof(ANSICHAR) * SizeOfSymbolFormatString) << ModuleInit.SymbolFormat("psym", SizeOfSymbolFormatString) << ModuleInit.ModuleBaseShift(uint8(0))
43 Объявляет — struct task_dyld_info dyld_info;
44 Объявляет — mach_msg_type_number_t count = TASK_DYLD_INFO_COUNT;
45 Если (task_info(mach_task_self(), TASK_DYLD_INFO, (task_info_t)&dyld_info, &count) == KERN_SUCCESS)
47   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
48     Объявляет — HeapId ProgramHeapId = MemoryTrace_HeapSpec(EMemoryTraceRootHeap::SystemMemory, TEXT("Program"), EMemoryTraceHeapFlags::NeverFrees);
49     Объявляет — FString ExecutablePath = FPaths::GetPath(FString([[NSBundle mainBundle]executablePath]));
52   Объявляет — const struct dyld_all_image_infos* infos = (const struct dyld_all_image_infos*)dyld_info.all_image_info_addr;
53   Вызывает TRACE_MODULES_DEBUG_LOG(TEXT("Found %d modules"), infos->infoArrayCount)
56   Объявляет — constexpr uint32 BuildIdSize = 16;
57   Объявляет — uint8 BuildId[BuildIdSize] = {0};
59   Цикл — for (int ImageInfoIndex = 0; ImageInfoIndex < infos->infoArrayCount; ImageInfoIndex++)
61     Объявляет — const struct dyld_image_info* Image = &infos->infoArray[ImageInfoIndex];
62     Вызывает TRACE_MODULES_DEBUG_LOG(TEXT("Found module %s"), ANSI_TO_TCHAR(Image->imageFilePath))
64     Объявляет — const uint64 ModuleBase = uint64(Image->imageLoadAddress);
65     Вызывает TRACE_MODULES_DEBUG_LOG(TEXT("    Base: 0x%llX"), ModuleBase)
67     Объявляет — const struct mach_header_64* Header = (const struct mach_header_64*)Image->imageLoadAddress;
70     Объявляет — uint64 ImageSize = sizeof(*Header) + Header->sizeofcmds;
71     Объявляет — constexpr uint64 PageMask = (1 << 12) - 1;
72     Записывает в ImageSize значение (ImageSize + PageMask) & ~PageMask
73     Вызывает TRACE_MODULES_DEBUG_LOG(TEXT("    Header: %llu + %llu (%d cmds) -> %llu"), sizeof(*Header), Header->sizeofcmds, Header->ncmds, ImageSize)
75     Объявляет — char* CmdPtr = (char*)(Header + 1);
76     Цикл — for (int CommandIndex = 0; CommandIndex < Header->ncmds; ++CommandIndex)
78       Объявляет — const struct load_command* LoadCommand = (const struct load_command*)CmdPtr;
79       Если (LoadCommand->cmd == LC_SEGMENT_64)
81         Объявляет — const struct segment_command_64* Segment = (const struct segment_command_64*)LoadCommand;
82         Вызывает TRACE_MODULES_DEBUG_LOG(TEXT("    LC_SEGMENT_64 %s (vmaddr=0x%llX, vmsize=%llu, filesize=%llu)"), ANSI_TO_TCHAR(Segment->segname), uint64(Segment->vmaddr), uint64(Segment->vmsize), uint64(Segment->filesize))
85         Если (uint64(Segment->vmaddr) != 0 && // skips __PAGEZERO segment (4 GiB; reserved virtual memory) FPlatformString::Strcmp(Segment->segname, "__LINKEDIT") != 0)
88           Обновляет ImageSize операцией += с uint64(Segment->vmsize)
91       Иначе
91         Если (LoadCommand->cmd == LC_UUID)
93           Вызывает FMemory::Memcpy(BuildId, ((const struct uuid_command*)LoadCommand)->uuid, BuildIdSize)
95       Записывает в CmdPtr значение CmdPtr + LoadCommand->cmdsize
98     Вызывает TRACE_MODULES_DEBUG_LOG(TEXT("    ImageSize: %llu (end=0x%llX)"), ImageSize, ModuleBase + ImageSize)
100     Объявляет — FString ImageName(Image->imageFilePath);
102     Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
103       Объявляет — bool bInsideExecutablePath = ImageName.StartsWith(ExecutablePath);
107     Записывает в ImageName значение FPaths::GetCleanFilename(ImageName)
109     Объявляет — const uint32 ModuleSize = uint32(ImageSize);
111     Операция — UE_TRACE_LOG(Diagnostics, ModuleLoad, ModuleChannel, sizeof(TCHAR) * ImageName.Len() + BuildIdSize) << ModuleLoad.Name(*ImageName, ImageName.Len()) << ModuleLoad.Base(ModuleBase) << ModuleLoad.Size(ModuleSize) << ModuleLoad.ImageId(BuildId, BuildIdSize)
117     Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
119       Если (bInsideExecutablePath)
121         Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
122         Вызывает LLM(UE_MEMSCOPE(ELLMTag::ProgramSize))
123         Вызывает MemoryTrace_Alloc(ModuleBase, ImageSize, 1)
124         Вызывает MemoryTrace_MarkAllocAsHeap(ModuleBase, ProgramHeapId)
125         Вызывает MemoryTrace_Alloc(ModuleBase, ImageSize, 1)
```

<a id="sym-1194475"></a>

## FIOSCrashContext::FIOSCrashContext

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 39 · function

```
FIOSCrashContext::FIOSCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 39–42

```
40 Инициализирует — : FApplePlatformCrashContext(InType, InErrorMessage)
41 Пустое тело функции.
```

<a id="sym-1194476"></a>

## FIOSCrashContext::CopyMinidump

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 44 · function

```
void FIOSCrashContext::CopyMinidump(char const * OutputPath,char const * InputPath) const
```

AST · строки 44–75

```
46 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
47   Объявляет — int ReportFile = open(OutputPath, O_CREAT|O_WRONLY, 0766);
48   Объявляет — int DumpFile = open(InputPath, O_RDONLY, 0766);
49   Если (ReportFile != -1 && DumpFile != -1)
51     Объявляет — char Data[PATH_MAX];
53     Объявляет — int Bytes = 0;
54     Цикл с условием — while((Bytes = read(DumpFile, Data, PATH_MAX)) > 0)
56       Вызывает write(ReportFile, Data, Bytes)
59     Вызывает close(DumpFile)
60     Вызывает close(ReportFile)
62     Вызывает unlink(InputPath)
66   Если (DumpFile != -1)
68     Вызывает close(DumpFile)
70   Если (ReportFile != -1)
72     Вызывает close(ReportFile)
```

<a id="sym-1194477"></a>

## FIOSCrashContext::SetGenerateScreenshotFunc

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 77 · function

```
void FIOSCrashContext::SetGenerateScreenshotFunc(const TFunction<void (const char * const)> & InGenerateScreenshotFunc)
```

Выполняет присваивание FIOSCrashContext::GenerateScreenshotFunc из InGenerateScreenshotFunc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в FIOSCrashContext::GenerateScreenshotFunc значение InGenerateScreenshotFunc
```

<a id="sym-1194478"></a>

## FIOSCrashContext::GenerateInfoInFolder

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 82 · function

```
void FIOSCrashContext::GenerateInfoInFolder(char const * const InfoFolder,bool bIsEnsure) const
```

AST с фрагментами · строки 82–190

```
85 Объявляет — char CrashInfoFolder[PATH_MAX] = {};
86 Вызывает FCStringAnsi::Strncpy(CrashInfoFolder, InfoFolder, PATH_MAX)
88 Если (!mkdir(CrashInfoFolder, 0766))
90   Объявляет — char FilePath[PATH_MAX] = {};
91   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
92   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/report.wer")
93   Объявляет — int ReportFile = open(FilePath, O_CREAT|O_WRONLY, 0766);
94   Если (ReportFile != -1)
97     Объявляет — static uint16 ByteOrderMarker = 0xFEFF;
98     Вызывает write(ReportFile, &ByteOrderMarker, sizeof(ByteOrderMarker))
100     Вызывает WriteUTF16String(ReportFile, TEXT("\r\nAppPath="))
101     Вызывает WriteUTF16String(ReportFile, *GIOSAppInfo.AppPath)
102     Вызывает WriteLine(ReportFile, TEXT("\r\n"))
104     Вызывает close(ReportFile)
108   Объявляет — FAdditionalCrashContextParams Params = { .CrashedThreadId = GetCrashedThreadId() };
112   Вызывает DumpAdditionalContext(*FString(CrashInfoFolder), Params)
115   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
116   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/minidump.dmp")
117   Вызывает ConvertMinidump(FilePath, GIOSAppInfo.PLCrashReportPath)
120   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
121   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/info.txt")
122   Записывает в ReportFile значение open(FilePath, O_CREAT|O_WRONLY, 0766)
123   Если (ReportFile != -1)
125     Вызывает WriteUTF16String(ReportFile, TEXT("GameName UE5-"))
126     Вызывает WriteLine(ReportFile, *GIOSAppInfo.AppName)
128     Вызывает WriteUTF16String(ReportFile, TEXT("BuildVersion 1.0."))
129     Вызывает WriteUTF16String(ReportFile, ItoTCHAR(FEngineVersion::Current().GetChangelist() >> 16, 10))
130     Вызывает WriteUTF16String(ReportFile, TEXT("."))
131     Вызывает WriteLine(ReportFile, ItoTCHAR(FEngineVersion::Current().GetChangelist() & 0xffff, 10))
133     Вызывает WriteUTF16String(ReportFile, TEXT("CommandLine "))
134     Вызывает WriteLine(ReportFile, *GIOSAppInfo.CommandLine)
136     Вызывает WriteUTF16String(ReportFile, TEXT("BaseDir "))
137     Вызывает WriteLine(ReportFile, *GIOSAppInfo.BranchBaseDir)
139     Вызывает WriteUTF16String(ReportFile, TEXT("MachineGuid "))
140     Вызывает WriteLine(ReportFile, *GIOSAppInfo.MachineUUID)
142     Вызывает close(ReportFile)
146   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
147   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/" )
148   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, FGenericCrashContext::CrashContextRuntimeXMLNameA )
149   Вызывает SerializeAsXML(*FString(FilePath))
152   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
153   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/")
154   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, (!GIOSAppInfo.AppName.IsEmpty() ? GIOSAppInfo.AppNameUTF8 : "Unreal"))
155   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, ".log")
157   Объявляет — int LogSrc = open(GIOSAppInfo.AppLogPath, O_RDONLY);
158   Объявляет — int LogDst = open(FilePath, O_CREAT|O_WRONLY, 0766);
160   Объявляет — char Data[PATH_MAX] = {};
161   Объявляет — int Bytes = 0;
162   Цикл с условием — while((Bytes = read(LogSrc, Data, PATH_MAX)) > 0)
164     Вызывает write(LogDst, Data, Bytes)
168   Вызывает FCStringAnsi::Strncpy(FilePath, CrashInfoFolder, PATH_MAX)
169   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, "/")
170   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, PATH_MAX, FGenericCrashContext::CrashConfigFileNameA)
171   Объявляет — int ConfigSrc = open(TCHAR_TO_ANSI(GetCrashConfigFilePath()), O_RDONLY);
172   Объявляет — int ConfigDst = open(FilePath, O_CREAT | O_WRONLY, 0766);
174   Цикл с условием — while ((Bytes = read(ConfigSrc, Data, PATH_MAX)) > 0)
176     Вызывает write(ConfigDst, Data, Bytes)
179   Вызывает close(ConfigDst)
180   Вызывает close(ConfigSrc)
182   Вызывает close(LogDst)
183   Вызывает close(LogSrc)
186 Иначе
188   Вызывает NSLog(@"******* UE5 - Failed to make folder: %s", CrashInfoFolder)
```

<a id="sym-1194479"></a>

## FIOSCrashContext::GenerateCrashInfo

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 192 · function

```
void FIOSCrashContext::GenerateCrashInfo() const
```

AST · строки 192–235

```
195 Объявляет — char CrashInfoFolder[PATH_MAX] = {};
196 Вызывает FCStringAnsi::Strncpy(CrashInfoFolder, GIOSAppInfo.CrashReportPath, PATH_MAX)
197 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, "/CrashReport-UE-")
198 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, GIOSAppInfo.AppNameUTF8)
199 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, "-pid-")
200 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(getpid(), 10))
201 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, "-")
202 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.A, 16))
203 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.B, 16))
204 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.C, 16))
205 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.D, 16))
207 Объявляет — const bool bIsEnsure = false;
208 Вызывает GenerateInfoInFolder(CrashInfoFolder, bIsEnsure)
209 Если (FIOSCrashContext::GenerateScreenshotFunc)
209   Вызывает FIOSCrashContext::GenerateScreenshotFunc(CrashInfoFolder)
215 Если (GIOSAppInfo.bIsSandboxed)
217   Объявляет — struct sigaction Action;
218   Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
219   Записывает в Action.sa_handler значение SIG_DFL
220   Вызывает sigemptyset(&Action.sa_mask)
221   Вызывает sigaction(SIGQUIT, &Action, NULL)
222   Вызывает sigaction(SIGILL, &Action, NULL)
223   Вызывает sigaction(SIGEMT, &Action, NULL)
224   Вызывает sigaction(SIGFPE, &Action, NULL)
225   Вызывает sigaction(SIGBUS, &Action, NULL)
226   Вызывает sigaction(SIGSEGV, &Action, NULL)
227   Вызывает sigaction(SIGSYS, &Action, NULL)
228   Вызывает sigaction(SIGABRT, &Action, NULL)
229   Вызывает sigaction(SIGTRAP, &Action, NULL)
231   Вызывает raise(Signal)
234 Вызывает _Exit(0)
```

<a id="sym-1194480"></a>

## FIOSCrashContext::GenerateEnsureInfo

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 237 · function

```
void FIOSCrashContext::GenerateEnsureInfo() const
```

AST с фрагментами · строки 237–273

```
240 Объявляет — const bool bCanRunCrashReportClient = FCString::Stristr( *(GIOSAppInfo.ExecutableName), TEXT( "CrashReportClient" ) ) == nullptr;
242 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
243   Если (bCanRunCrashReportClient)
245     Операция — SCOPED_AUTORELEASE_POOL
248     Объявляет — NSData* CrashReport = [FIOSApplicationInfo::CrashReporter generateLiveReport]; [CrashReport writeToFile:[NSString stringWithUTF8String:GIOSAppInfo.PLCrashReportPath] atomically:YES];
252     Объявляет — const FGuid Guid = FGuid::NewGuid();
253     Объявляет — FString GameName = FApp::GetProjectName();
254     Объявляет — FString EnsureLogFolder = FString(GIOSAppInfo.CrashReportPath) / FString::Printf(TEXT("EnsureReport-%s-%s"), *GameName, *Guid.ToString(EGuidFormats::Digits));
256     Объявляет — const bool bIsEnsure = true;
257     Вызывает GenerateInfoInFolder(TCHAR_TO_UTF8(*EnsureLogFolder), bIsEnsure)
259     Объявляет — FString Arguments;
260     Если (IsInteractiveEnsureMode())
262       Записывает в Arguments значение FString::Printf(TEXT("\"%s/\""), *EnsureLogFolder)
264     Иначе
266       Записывает в Arguments значение FString::Printf(TEXT("\"%s/\" -Unattended"), *EnsureLogFolder)
269     Объявляет — FString ReportClient = FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("CrashReportClient"), EBuildConfiguration::Development));
270     Вызывает FPlatformProcess::ExecProcess(*ReportClient, *Arguments, nullptr, nullptr, nullptr)
```

<a id="sym-1194481"></a>

## FIOSCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 275 · function

```
void FIOSCrashContext::AddPlatformSpecificProperties() const
```

AST · строки 275–288

```
280 Объявляет — FString MajorVersion;
281 Объявляет — FString MinorVersion;
283 Вызывает FPlatformMisc::GetOSVersions(MajorVersion, MinorVersion)
284 Объявляет — FString AdditionalSystemSymbolsVersion = FString::Printf(TEXT("[%s %s 64b]" ), *MajorVersion, *MinorVersion);
286 Вызывает AddCrashProperty(TEXT("AdditionalSystemSymbolsVersion"), AdditionalSystemSymbolsVersion)
```

<a id="sym-1194482"></a>

## FIOSApplicationInfo::Init

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 290 · function

```
void FIOSApplicationInfo::Init()
```

AST с фрагментами · строки 290–373

```
292 Операция — SCOPED_AUTORELEASE_POOL
297 Объявляет — std::nothrow_t t;
298 Объявляет — char* d = (char*)(operator new(8, t));
299 Операция — delete d
301 Записывает в d значение (char*)operator new[]( 8, t )
302 Операция — delete [] d
305 Записывает в AppName значение FApp::GetProjectName()
306 Вызывает FCStringAnsi::Strncpy(AppNameUTF8, TCHAR_TO_UTF8(*AppName), PATH_MAX + 1)
308 Записывает в ExecutableName значение FPlatformProcess::ExecutableName()
310 Записывает в AppPath значение FString([[NSBundle mainBundle] executablePath])
312 Записывает в AppBundleID значение FString([[NSBundle mainBundle] bundleIdentifier])
314 Записывает в NumCores значение FPlatformMisc::NumberOfCores()
316 Записывает в LCID значение FString::Printf(TEXT("%d"), FInternationalization::Get().GetCurrentCulture()->GetLCID())
318 Записывает в PrimaryGPU значение FPlatformMisc::GetPrimaryGPUBrand()
320 Записывает в RunUUID значение RunGUID()
322 Объявляет — NSOperatingSystemVersion CurrentOSXVersion = [[NSProcessInfo processInfo] operatingSystemVersion]; OSVersion = FString::Printf(TEXT("%ld.%ld.%ld"), CurrentOSXVersion.majorVersion, CurrentOSXVersion.minorVersion, CurrentOSXVersion.patchVersion);
324 Вызывает FCStringAnsi::Strncpy(OSVersionUTF8, TCHAR_TO_UTF8(*OSVersion), PATH_MAX + 1)
327 Если (!bIsSandboxed)
329   Объявляет — NSDictionary* SystemVersion = [NSDictionary dictionaryWithContentsOfFile: @"/System/Library/CoreServices/SystemVersion.plist"];
330   Записывает в OSBuild значение FString((NSString*)[SystemVersion objectForKey: @"ProductBuildVersion"])
333 Объявляет — char TempSysCtlBuffer[PATH_MAX] = {};
334 Объявляет — size_t TempSysCtlBufferSize = PATH_MAX;
336 Вызывает sysctlbyname("kern.osrelease", TempSysCtlBuffer, &TempSysCtlBufferSize, NULL, 0)
337 Записывает в BiosRelease значение TempSysCtlBuffer
338 Объявляет — uint32 KernelRevision = 0;
339 Записывает в TempSysCtlBufferSize значение 4
340 Вызывает sysctlbyname("kern.osrevision", &KernelRevision, &TempSysCtlBufferSize, NULL, 0)
341 Записывает в BiosRevision значение FString::Printf(TEXT("%d"), KernelRevision)
342 Записывает в TempSysCtlBufferSize значение PATH_MAX
343 Вызывает sysctlbyname("kern.uuid", TempSysCtlBuffer, &TempSysCtlBufferSize, NULL, 0)
344 Записывает в BiosUUID значение TempSysCtlBuffer
345 Записывает в TempSysCtlBufferSize значение PATH_MAX
346 Вызывает sysctlbyname("hw.model", TempSysCtlBuffer, &TempSysCtlBufferSize, NULL, 0)
347 Записывает в MachineModel значение TempSysCtlBuffer
348 Записывает в TempSysCtlBufferSize значение PATH_MAX+1
349 Вызывает sysctlbyname("machdep.cpu.brand_string", MachineCPUString, &TempSysCtlBufferSize, NULL, 0)
351 Вызывает gethostname(MachineName, UE_ARRAY_COUNT(MachineName))
353 Записывает в BranchBaseDir значение FString::Printf( TEXT( "%s!%s!%s!%d" ), *FApp::GetBranchName(), FPlatformProcess::BaseDir(), FPlatformMisc::GetEngineMode(), FEngineVersion::Current().GetChangelist() )
356 Объявляет — FString LogDirectory = FPaths::ProjectLogDir();
357 Объявляет — TCHAR CommandlineLogFile[MAX_SPRINTF]=TEXT("");
360 Записывает в CommandLine значение FCommandLine::Get()
361 Объявляет — FString LogPath = FGenericPlatformOutputDevices::GetAbsoluteLogFilename();
362 Записывает в LogPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*LogPath)
363 Вызывает FCStringAnsi::Strncpy(AppLogPath, TCHAR_TO_UTF8(*LogPath), PATH_MAX + 1)
366 Объявляет — FString ReportPath = FPaths::ConvertRelativePathToFull(FString::Printf(TEXT("%s"), *(FPaths::GameAgnosticSavedDir() / TEXT("Crashes"))));
367 Вызывает IFileManager::Get().MakeDirectory(*ReportPath, true)
368 Записывает в ReportPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ReportPath)
369 Вызывает FCStringAnsi::Strncpy(CrashReportPath, TCHAR_TO_UTF8(*ReportPath), PATH_MAX + 1)
371 Объявляет — NSString* PLCrashReportFile = [TemporaryCrashReportFolder().GetNSString()
371 Операция — stringByAppendingPathComponent:TemporaryCrashReportName().GetNSString()];
372 Фрагмент с неоднозначным синтаксисом — [PLCrashReportFile getCString:PLCrashReportPath maxLength:PATH_MAX encoding:NSUTF8StringEncoding]
372 Операция — ;
```

<a id="sym-1194483"></a>

## FIOSApplicationInfo::~FIOSApplicationInfo

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 375 · function

```
FIOSApplicationInfo::~FIOSApplicationInfo()
```

AST с фрагментами · строки 375–384

```
377 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
378   Если (CrashReporter)
380     Фрагмент с неоднозначным синтаксисом — [CrashReporter release]
380     Операция — ;
381     Записывает в CrashReporter значение nil
```

<a id="sym-1194484"></a>

## FIOSApplicationInfo::RunGUID

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 386 · function

```
FGuid FIOSApplicationInfo::RunGUID()
```

AST · строки 386–394

```
388 Объявляет — static FGuid Guid;
389 Если (!Guid.IsValid())
391   Вызывает FPlatformMisc::CreateGuid(Guid)
393 Возвращает Guid
```

<a id="sym-1194485"></a>

## FIOSApplicationInfo::TemporaryCrashReportFolder

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 396 · function

```
FString FIOSApplicationInfo::TemporaryCrashReportFolder()
```

AST с фрагментами · строки 396–417

```
398 Объявляет — static FString PLCrashReportFolder;
399 Если (PLCrashReportFolder.IsEmpty())
401   Операция — SCOPED_AUTORELEASE_POOL
403   Объявляет — NSArray* Paths = NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES);
404   Объявляет — NSString* CacheDir = [Paths objectAtIndex: 0]; NSString* BundleID = [[NSBundle mainBundle] bundleIdentifier];
407   Если (!BundleID)
409     Операция — BundleID
409     Фрагмент с неоднозначным синтаксисом — = [[NSProcessInfo processInfo] processName]
411   Вызывает check(BundleID)
413   Объявляет — NSString* PLCrashReportFolderPath = [CacheDir stringByAppendingPathComponent: BundleID]; PLCrashReportFolder = FString(PLCrashReportFolderPath);
416 Возвращает PLCrashReportFolder
```

<a id="sym-1194486"></a>

## FIOSApplicationInfo::TemporaryCrashReportName

Source/Runtime/Core/Private/IOS/IOSPlatformCrashContext.cpp, строка 419 · function

```
FString FIOSApplicationInfo::TemporaryCrashReportName()
```

AST · строки 419–423

```
421 Объявляет — static FString PLCrashReportFileName(RunGUID().ToString() + TEXT(".plcrash"));
422 Возвращает PLCrashReportFileName
```

<a id="sym-1194487"></a>

## __anona4e24b350111::IOSStatToUEFileData

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 41 · function

```
FFileStatData __anona4e24b350111::IOSStatToUEFileData(struct stat & FileInfo)
```

AST · строки 41–59

```
43 Объявляет — const bool bIsDirectory = S_ISDIR(FileInfo.st_mode);
45 Объявляет — int64 FileSize = -1;
46 Если (!bIsDirectory)
48   Записывает в FileSize значение FileInfo.st_size
51 Возвращает FFileStatData( IOSEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_ctime)), IOSEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_atime)), IOSEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_mtime)), FileSize, bIsDirectory, !(FileInfo.st_mode & S_IWUSR) )
```

<a id="sym-1194488"></a>

## FIOSFileHandle::FIOSFileHandle

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 90 · function

```
FIOSFileHandle::FIOSFileHandle(int32 InFileHandle,const FString & InFilename,bool bIsForRead)
```

Границы Ctags · строки 90–133

```
100 Вызывает check(FileHandle != 0)
102 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
104   Объявляет — static uint32 NextID = 1;
105   Записывает в FileID значение NextID++
108   Записывает в ManagedFiles значение (FManagedFile*)FPlatformTLS::GetTlsValue(ManagedFilesTlsSlot)
111   Если (ManagedFiles == NULL)
113     Записывает в ManagedFiles значение new FManagedFile[ACTIVE_HANDLE_COUNT_PER_THREAD]
114     Вызывает FMemory::Memzero(ManagedFiles, sizeof(FManagedFile) * ACTIVE_HANDLE_COUNT_PER_THREAD)
115     Вызывает FPlatformTLS::SetTlsValue(ManagedFilesTlsSlot, ManagedFiles)
119   Если ( bIsForRead )
121     Вызывает ReserveSlot()
122     Записывает в ManagedFiles[HandleSlot].Handle значение FileHandle
124     Объявляет — struct stat FileInfo;
125     Записывает в FileInfo.st_size значение -1
127     Вызывает fstat(FileHandle, &FileInfo)
128     Записывает в FileSize значение FileInfo.st_size
132 Вызывает Seek(0)
```

<a id="sym-1194489"></a>

## FIOSFileHandle::~FIOSFileHandle

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 138 · function

```
FIOSFileHandle::~FIOSFileHandle()
```

AST с фрагментами · строки 138–156

```
140 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
141   Если ( IsManaged() )
143     Если ( ManagedFiles[HandleSlot].ID == FileID )
145       Вызывает close(FileHandle)
146       Записывает в ManagedFiles[HandleSlot].ID значение 0
149   Фрагмент с неоднозначным синтаксисом — else
152 Вызывает close(FileHandle)
155 Записывает в FileHandle значение -1
```

<a id="sym-1194490"></a>

## FIOSFileHandle::InternalRead

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 158 · function

```
int64 FIOSFileHandle::InternalRead(uint8 * Destination,int64 BytesToRead)
```

AST с фрагментами · строки 158–183

```
160 Объявляет — int64 TotalBytesRead = 0;
161 Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, FileOffset);
162 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(this, FileHandle, FileOffset, BytesToRead)
163 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_END_READ(this, TotalBytesRead); }
168 Цикл с условием — while (BytesToRead)
170   Вызывает check(BytesToRead >= 0)
171   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToRead);
172   Вызывает check(Destination)
173   Объявляет — int64 BytesRead = read(FileHandle, Destination, ThisSize);
174   Обновляет TotalBytesRead операцией += с BytesRead
175   Если (BytesRead != ThisSize)
177     Возвращает TotalBytesRead
179   Обновляет Destination операцией += с ThisSize
180   Обновляет BytesToRead операцией -= с ThisSize
182 Возвращает TotalBytesRead
```

<a id="sym-1194491"></a>

## FIOSFileHandle::Read

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 189 · function

```
bool FIOSFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST с фрагментами · строки 189–222

```
191 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
192   Если ( IsManaged() )
194     Если (FileOffset == FileSize)
196       Возвращает false
199     Вызывает ActivateSlot()
200     Вызывает lseek(FileHandle, FileOffset, SEEK_SET)
202     Объявляет — int64 BytesRead = InternalRead(Destination, BytesToRead);
203     Обновляет FileOffset операцией += с BytesRead
204     Если (BytesRead != BytesToRead)
206       Возвращает FileOffset == FileSize
208     Возвращает true
210   Фрагмент с неоднозначным синтаксисом — else
213 Объявляет — int64 Pos = Tell();
214 Объявляет — int64 BytesRead = InternalRead(Destination, BytesToRead);
215 Если (BytesRead != BytesToRead)
218   Возвращает BytesRead > 0 && (Pos + BytesRead) == Size()
220 Возвращает true
```

<a id="sym-1194492"></a>

## FIOSFileHandle::ReadAt

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 224 · function

```
bool FIOSFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST с фрагментами · строки 224–273

```
226 Если (BytesToRead < 0 || Offset < 0)
228   Возвращает false
231 Если (BytesToRead == 0)
233   Возвращает true
236 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
237   Если (IsManaged())
239     Вызывает ActivateSlot()
243 Объявляет — int64 TotalBytesRead = 0;
244 Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, Offset);
245 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(this, FileHandle, Offset, BytesToRead)
246 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_END_READ(this, TotalBytesRead); }
251 Тело цикла — do
253   Объявляет — size_t BytesToRead32 = static_cast<size_t>(FMath::Min<int64>(READWRITE_SIZE, BytesToRead));
254   Объявляет — ssize_t BytesRead = pread(FileHandle, Destination, BytesToRead32, Offset);
256   Если (BytesRead == -1 && errno == EINTR)
258     Переходит к следующей итерации — continue;
260   Если (BytesRead <= 0)
262     Возвращает false
265   Обновляет TotalBytesRead операцией += с BytesRead
266   Обновляет Offset операцией += с BytesRead
267   Обновляет BytesToRead операцией -= с BytesRead
268   Обновляет Destination операцией += с BytesRead
251 Условие продолжения — (BytesToRead > 0)
272 Возвращает true
```

<a id="sym-1194493"></a>

## FIOSFileHandle::Seek

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 275 · function

```
bool FIOSFileHandle::Seek(int64 NewPosition)
```

AST с фрагментами · строки 275–290

```
277 Вызывает check(NewPosition >= 0)
279 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
280   Если ( IsManaged() )
282     Записывает в FileOffset значение NewPosition >= FileSize ? FileSize - 1 : NewPosition
283     Возвращает true
285   Фрагмент с неоднозначным синтаксисом — else
288 Возвращает (lseek(FileHandle, NewPosition, SEEK_SET) != -1)
```

<a id="sym-1194494"></a>

## FIOSFileHandle::SeekFromEnd

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 292 · function

```
bool FIOSFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST с фрагментами · строки 292–307

```
294 Вызывает check(NewPositionRelativeToEnd <= 0)
296 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
297   Если ( IsManaged() )
299     Записывает в FileOffset значение (NewPositionRelativeToEnd >= FileSize) ? 0 : ( FileSize + NewPositionRelativeToEnd - 1 )
300     Возвращает true
302   Фрагмент с неоднозначным синтаксисом — else
305 Возвращает lseek(FileHandle, NewPositionRelativeToEnd, SEEK_END) != -1
```

<a id="sym-1194495"></a>

## FIOSFileHandle::Flush

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 309 · function

```
bool FIOSFileHandle::Flush(const bool bFullFlush=false)
```

AST · строки 309–327

```
311 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
312   Если (IsManaged())
314     Возвращает false
317 Если (bFullFlush)
321   Если (fcntl(FileHandle, F_FULLFSYNC) == 0)
323     Возвращает true
326 Возвращает fsync(FileHandle) == 0
```

<a id="sym-1194496"></a>

## FIOSFileHandle::Truncate

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 329 · function

```
bool FIOSFileHandle::Truncate(int64 NewSize)
```

AST · строки 329–340

```
331 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
332   Если (IsManaged())
334     Возвращает false
337 Объявляет — int Result = 0;
338 Тело цикла — do
338   Записывает в Result значение ftruncate(FileHandle, NewSize)
338 Условие продолжения — (Result < 0 && errno == EINTR)
339 Возвращает Result == 0
```

<a id="sym-1194497"></a>

## FIOSFileHandle::Size

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 342 · function

```
int64 FIOSFileHandle::Size()
```

AST с фрагментами · строки 342–354

```
344 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
345   Если ( IsManaged() )
347     Возвращает FileSize
349   Фрагмент с неоднозначным синтаксисом — else
352 Возвращает IFileHandle::Size()
```

<a id="sym-1194498"></a>

## FIOSFileHandle::Tell

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 356 · function

```
int64 FIOSFileHandle::Tell()
```

AST с фрагментами · строки 356–368

```
358 Ветка препроцессора — #if MANAGE_FILE_HANDLES_IOS
359   Если ( IsManaged() )
361     Возвращает FileOffset
363   Фрагмент с неоднозначным синтаксисом — else
366 Возвращает lseek(FileHandle, 0, SEEK_CUR)
```

<a id="sym-1194499"></a>

## FIOSFileHandle::Write

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 370 · function

```
bool FIOSFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 370–392

```
372 Цикл с условием — while (BytesToWrite > 0)
374   Объявляет — const int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToWrite);
375   Объявляет — const int64 Written = write(FileHandle, Source, ThisSize);
376   Если (Written <= 0)
378     Если (errno == EINTR)
380       Переходит к следующей итерации — continue;
382     Иначе
384       Возвращает false
387   Вызывает check(Written <= ThisSize)
388   Обновляет Source операцией += с Written
389   Обновляет BytesToWrite операцией -= с Written
391 Возвращает true
```

<a id="sym-1194500"></a>

## FIOSFileHandle::IsManaged

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 399 · function

```
bool FIOSFileHandle::IsManaged()
```

Результат определяет оператор != для левого операнда HandleSlot и правого операнда -1.

AST · строки 399–402

```
401 Возвращает HandleSlot != -1
```

<a id="sym-1194501"></a>

## FIOSFileHandle::ActivateSlot

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 404 · function

```
void FIOSFileHandle::ActivateSlot()
```

AST · строки 404–427

```
406 Объявляет — static FCriticalSection LockHandles;
407 Объявляет — FScopeLock Lock(&LockHandles);
409 Если ( IsManaged() )
411   Если ( ManagedFiles[HandleSlot].ID != FileID )
413     Вызывает ReserveSlot()
415     Записывает в FileHandle значение open(TCHAR_TO_UTF8(*Filename), O_RDONLY)
417     Если (FileHandle != -1)
419       Записывает в ManagedFiles[HandleSlot].Handle значение FileHandle
422   Иначе
424     Записывает в ManagedFiles[HandleSlot].AccessTime значение FPlatformTime::Seconds()
```

<a id="sym-1194502"></a>

## FIOSFileHandle::ReserveSlot

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 429 · function

```
void FIOSFileHandle::ReserveSlot()
```

AST · строки 429–461

```
431 Записывает в HandleSlot значение -1
434 Цикл — for( int32 i = 0; i < ACTIVE_HANDLE_COUNT_PER_THREAD; ++i )
436   Если ( ManagedFiles[i].ID == 0 )
438     Записывает в HandleSlot значение i
439     Выходит из ближайшего цикла или switch — break;
444 Если ( HandleSlot == -1 )
446   Объявляет — int32 Oldest = 0;
447   Цикл — for( int32 i = 1; i < ACTIVE_HANDLE_COUNT_PER_THREAD; ++i )
449     Если ( ManagedFiles[Oldest].AccessTime > ManagedFiles[i].AccessTime )
451       Записывает в Oldest значение i
455   Вызывает close( ManagedFiles[Oldest].Handle )
456   Записывает в HandleSlot значение Oldest
459 Записывает в ManagedFiles[HandleSlot].ID значение FileID
460 Записывает в ManagedFiles[HandleSlot].AccessTime значение FPlatformTime::Seconds()
```

<a id="sym-1194503"></a>

## Initialize

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 504 · function

```
bool Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 504–507

```
506 Возвращает true
```

<a id="sym-1194504"></a>

## FIOSPlatformFile::NormalizeFilename

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 509 · function

```
FString FIOSPlatformFile::NormalizeFilename(const TCHAR * Filename)
```

AST · строки 509–514

```
511 Объявляет — FString Result(Filename);
512 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
513 Возвращает Result
```

<a id="sym-1194505"></a>

## FIOSPlatformFile::NormalizeDirectory

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 516 · function

```
FString FIOSPlatformFile::NormalizeDirectory(const TCHAR * Directory)
```

AST · строки 516–521

```
518 Объявляет — FString Result(Directory);
519 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
520 Возвращает Result
```

<a id="sym-1194506"></a>

## FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 524 · function

```
FString FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 524–536

```
526 Объявляет — struct stat FileInfo;
527 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
528 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, false, false)), &FileInfo) == -1)
530   Возвращает ConvertToAbsolutePathForExternalAppForWrite(Filename)
532 Иначе
534   Возвращает ConvertToPlatformPath(NormalizedFilename, false, false)
```

<a id="sym-1194507"></a>

## FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 538 · function

```
FString FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 538–550

```
540 Объявляет — struct stat FileInfo;
541 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
542 Если (bCreatePublicFiles)
544   Возвращает ConvertToPlatformPath(NormalizedFilename, true, true)
546 Иначе
548   Возвращает ConvertToPlatformPath(NormalizedFilename, true, false)
```

<a id="sym-1194508"></a>

## FIOSPlatformFile::FileExists

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 552 · function

```
bool FIOSPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 552–571

```
554 Объявляет — struct stat FileInfo;
555 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
557 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, false, false)), &FileInfo) == -1)
560   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, false)), &FileInfo) == -1)
563     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, true)), &FileInfo) == -1)
565       Возвращает false
570 Возвращает S_ISREG(FileInfo.st_mode)
```

<a id="sym-1194509"></a>

## FIOSPlatformFile::FileSize

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 573 · function

```
int64 FIOSPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 573–598

```
575 Объявляет — struct stat FileInfo;
576 Записывает в FileInfo.st_size значение -1
577 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
579 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, false, false)), &FileInfo) == -1)
582   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, false)), &FileInfo) == -1)
585     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, true)), &FileInfo) == -1)
587       Возвращает -1
593 Если (S_ISDIR(FileInfo.st_mode))
595   Записывает в FileInfo.st_size значение -1
597 Возвращает FileInfo.st_size
```

<a id="sym-1194510"></a>

## FIOSPlatformFile::DeleteFile

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 600 · function

```
bool FIOSPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 600–615

```
604 Объявляет — struct stat FileInfo;
605 Записывает в FileInfo.st_size значение -1
606 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
607 Объявляет — FString IOSPrivateWriteFilename = ConvertToPlatformPath(NormalizedFilename, true, false);
608 Объявляет — FString IOSPublicWriteFilename = ConvertToPlatformPath(NormalizedFilename, true, true);
611 Объявляет — bool bDeletedPrivate = unlink(TCHAR_TO_UTF8(*IOSPrivateWriteFilename)) == 0;
612 Объявляет — bool bDeletedPublic = unlink(TCHAR_TO_UTF8(*IOSPublicWriteFilename)) == 0;
614 Возвращает bDeletedPrivate || bDeletedPublic
```

<a id="sym-1194511"></a>

## FIOSPlatformFile::IsReadOnly

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 617 · function

```
bool FIOSPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 617–643

```
619 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
620 Объявляет — FString Filepath = ConvertToPlatformPath(NormalizedFilename, false, false);
622 Если (access(TCHAR_TO_UTF8(*Filepath), F_OK) == -1)
625   Записывает в Filepath значение ConvertToPlatformPath(NormalizedFilename, true, false)
626   Если (access(TCHAR_TO_UTF8(*Filepath), F_OK) == -1)
629     Записывает в Filepath значение ConvertToPlatformPath(NormalizedFilename, true, true)
631     Если (access(TCHAR_TO_UTF8(*Filepath), F_OK) == -1)
633       Возвращает false
638 Если (access(TCHAR_TO_UTF8(*Filepath), W_OK) == -1)
640   Возвращает errno == EPERM || errno == EACCES
642 Возвращает false
```

<a id="sym-1194512"></a>

## FIOSPlatformFile::MoveFile

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 645 · function

```
bool FIOSPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 645–663

```
648 Объявляет — FString ToIOSFilename = ConvertToPlatformPath(NormalizeFilename(To), true, bCreatePublicFiles);
650 Объявляет — FString FromIOSFilename = ConvertToPlatformPath(NormalizeFilename(From), false, false);
651 Если (!FileExists(*FromIOSFilename))
654   Записывает в FromIOSFilename значение ConvertToPlatformPath(NormalizeFilename(From), true, false)
656   Если (!FileExists(*FromIOSFilename))
659     Записывает в FromIOSFilename значение ConvertToPlatformPath(NormalizeFilename(From), true, true)
662 Возвращает rename(TCHAR_TO_UTF8(*FromIOSFilename), TCHAR_TO_UTF8(*ToIOSFilename)) != -1
```

<a id="sym-1194513"></a>

## FIOSPlatformFile::SetReadOnly

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 665 · function

```
bool FIOSPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 665–682

```
667 Объявляет — struct stat FileInfo;
668 Объявляет — FString IOSFilename = ConvertToPlatformPath(NormalizeFilename(Filename), false, false);
669 Если (stat(TCHAR_TO_UTF8(*IOSFilename), &FileInfo) != -1)
671   Если (bNewReadOnlyValue)
673     Обновляет FileInfo.st_mode операцией &= с ~S_IWUSR
675   Иначе
677     Обновляет FileInfo.st_mode операцией |= с S_IWUSR
679   Возвращает chmod(TCHAR_TO_UTF8(*IOSFilename), FileInfo.st_mode) == 0
681 Возвращает false
```

<a id="sym-1194514"></a>

## FIOSPlatformFile::GetTimeStamp

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 685 · function

```
FDateTime FIOSPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 685–707

```
688 Объявляет — struct stat FileInfo;
689 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
691 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, false, false)), &FileInfo) == -1)
694   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, false)), &FileInfo) == -1)
697     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, true)), &FileInfo) == -1)
699       Возвращает FDateTime::MinValue()
705 Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_mtime);
706 Возвращает IOSEpoch + TimeSinceEpoch
```

<a id="sym-1194515"></a>

## FIOSPlatformFile::SetTimeStamp

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 709 · function

```
void FIOSPlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

AST · строки 709–728

```
712 Объявляет — struct stat FileInfo;
713 Объявляет — FString IOSFilename = ConvertToPlatformPath(NormalizeFilename(Filename), true, false);
714 Если (stat(TCHAR_TO_UTF8(*IOSFilename), &FileInfo) == -1)
716   Записывает в IOSFilename значение ConvertToPlatformPath(NormalizeFilename(Filename), true, true)
717   Если (stat(TCHAR_TO_UTF8(*IOSFilename), &FileInfo) == -1)
719     Завершает вызов без значения
724 Объявляет — struct utimbuf Times;
725 Записывает в Times.actime значение FileInfo.st_atime
726 Записывает в Times.modtime значение (time_t)(DateTime - IOSEpoch).GetTotalSeconds()
727 Вызывает utime(TCHAR_TO_UTF8(*IOSFilename), &Times)
```

<a id="sym-1194516"></a>

## FIOSPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 730 · function

```
FDateTime FIOSPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 730–752

```
733 Объявляет — struct stat FileInfo;
734 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
736 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, false, false)), &FileInfo) == -1)
739   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, false)), &FileInfo) == -1)
742     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, true)), &FileInfo) == -1)
744       Возвращает FDateTime::MinValue()
750 Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_atime);
751 Возвращает IOSEpoch + TimeSinceEpoch
```

<a id="sym-1194517"></a>

## FIOSPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 754 · function

```
FString FIOSPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 754–757

```
756 Возвращает Filename
```

<a id="sym-1194518"></a>

## FIOSPlatformFile::GetStatData

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 759 · function

```
FFileStatData FIOSPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 759–779

```
761 Объявляет — struct stat FileInfo;
762 Объявляет — FString NormalizedFilename = NormalizeFilename(FilenameOrDirectory);
765 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, false, false)), &FileInfo) == -1)
768   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, false)), &FileInfo) == -1)
771     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedFilename, true, true)), &FileInfo) == -1)
773       Возвращает FFileStatData()
778 Возвращает IOSStatToUEFileData(FileInfo)
```

<a id="sym-1194519"></a>

## FIOSPlatformFile::OpenRead

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 781 · function

```
IFileHandle * FIOSPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 781–807

```
783 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename);
786 Объявляет — FString FinalPath = ConvertToPlatformPath(NormalizedFilename, false, false);
787 Объявляет — int32 Handle = open(TCHAR_TO_UTF8(*FinalPath), O_RDONLY);
788 Если (Handle == -1)
791   Записывает в FinalPath значение ConvertToPlatformPath(NormalizedFilename, true, false)
792   Записывает в Handle значение open(TCHAR_TO_UTF8(*FinalPath), O_RDONLY)
794   Если (Handle == -1)
797     Записывает в FinalPath значение ConvertToPlatformPath(NormalizedFilename, true, true)
798     Записывает в Handle значение open(TCHAR_TO_UTF8(*FinalPath), O_RDONLY)
802 Если (Handle != -1)
804   Возвращает new FIOSFileHandle(Handle, FinalPath, true)
806 Возвращает NULL
```

<a id="sym-1194520"></a>

## FIOSPlatformFile::OpenWrite

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 809 · function

```
IFileHandle * FIOSPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 809–842

```
811 Объявляет — int Flags = O_CREAT;
812 Если (!bAppend)
814   Обновляет Flags операцией |= с O_TRUNC
816 Если (bAllowRead)
818   Обновляет Flags операцией |= с O_RDWR
820 Иначе
822   Обновляет Flags операцией |= с O_WRONLY
824 Объявляет — FString IOSFilename = ConvertToPlatformPath(NormalizeFilename(Filename), true, bCreatePublicFiles);
825 Объявляет — int32 Handle = open(TCHAR_TO_UTF8(*IOSFilename), Flags, GetModeFlagsForOpenWrite());
827 Если (Handle != -1)
829   Если (!bAppend)
831     Вызывает ftruncate(Handle, 0)
834   Объявляет — FIOSFileHandle* FileHandleIOS = new FIOSFileHandle(Handle, IOSFilename, false);
835   Если (bAppend)
837     Вызывает FileHandleIOS->SeekFromEnd(0)
839   Возвращает FileHandleIOS
841 Возвращает NULL
```

<a id="sym-1194521"></a>

## FIOSPlatformFile::DirectoryExists

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 845 · function

```
bool FIOSPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 845–860

```
847 Объявляет — struct stat FileInfo;
848 Объявляет — FString NormalizedDirectory = NormalizeFilename(Directory);
849 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedDirectory, false, false)), &FileInfo)== -1)
851   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedDirectory, true, false)), &FileInfo)== -1)
853     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedDirectory, true, true)), &FileInfo)== -1)
855       Возвращает false
859 Возвращает S_ISDIR(FileInfo.st_mode)
```

<a id="sym-1194522"></a>

## FIOSPlatformFile::CreateDirectory

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 862 · function

```
bool FIOSPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST с фрагментами · строки 862–869

```
864 Объявляет — FString IOSDirectory = ConvertToPlatformPath(NormalizeFilename(Directory), true, bCreatePublicFiles);
865 Объявляет — CFStringRef CFDirectory = FPlatformString::TCHARToCFString(*IOSDirectory);
866 Объявляет — bool Result = [[NSFileManager defaultManager] createDirectoryAtPath:(NSString*)CFDirectory withIntermediateDirectories:true attributes:nil error:nil];
867 Вызывает CFRelease(CFDirectory)
868 Возвращает Result
```

<a id="sym-1194523"></a>

## FIOSPlatformFile::DeleteDirectory

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 871 · function

```
bool FIOSPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 871–882

```
873 Объявляет — FString IOSPrivateWriteDirectory = ConvertToPlatformPath(NormalizeFilename(Directory), true, false);
874 Объявляет — FString IOSPublicWriteDirectory = ConvertToPlatformPath(NormalizeFilename(Directory), true, true);
878 Объявляет — bool bDeletedPrivate = rmdir(TCHAR_TO_UTF8(*IOSPrivateWriteDirectory)) == 0;
879 Объявляет — bool bDeletedPublic = rmdir(TCHAR_TO_UTF8(*IOSPublicWriteDirectory)) == 0;
881 Возвращает bDeletedPrivate || bDeletedPublic
```

<a id="sym-1194524"></a>

## FIOSPlatformFile::IterateDirectory

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 884 · function

```
bool FIOSPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST с фрагментами · строки 884–897

```
886 Операция — SCOPED_AUTORELEASE_POOL
888 Объявляет — const FString DirectoryStr = Directory;
889 Возвращает IterateDirectoryCommon(Directory, [&](struct dirent* InEntry) -> bool { // Normalize any unicode forms so we match correctly const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding])); const FString FullPath = DirectoryStr / NormalizedFilename; return Visitor.CallShouldVisitAndVisit(*FullPath, InEntry->d_type == DT_DIR); })
```

<a id="sym-1194525"></a>

## FIOSPlatformFile::IterateDirectory::__anona4e24b350202

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 890 · function

```
bool FIOSPlatformFile::IterateDirectory::__anona4e24b350202(struct dirent* InEntry)
```

Лямбда AST с фрагментами · строки 890–896

```
889 Захват лямбды — [&]
892 Объявляет — const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding]));
893 Объявляет — const FString FullPath = DirectoryStr / NormalizedFilename;
895 Возвращает Visitor.CallShouldVisitAndVisit(*FullPath, InEntry->d_type == DT_DIR)
```

<a id="sym-1194526"></a>

## FIOSPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 899 · function

```
bool FIOSPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST с фрагментами · строки 899–931

```
901 Операция — SCOPED_AUTORELEASE_POOL
903 Объявляет — const FString DirectoryStr = Directory;
904 Объявляет — const FString NormalizedDirectoryStr = NormalizeFilename(Directory);
906 Возвращает IterateDirectoryCommon(Directory, [&](struct dirent* InEntry) -> bool { // Normalize any unicode forms so we match correctly const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding])); const FString FullPath = DirectoryStr / NormalizedFilename; const FString FullNormalizedPath = NormalizedDirectoryStr / NormalizedFilename; struct stat FileInfo; // check the read path if(stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(FullNormalizedPath, false, false)), &FileInfo) == -1) { // if not in the read path, check the private write path if(stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(FullNormalizedPath, true, false)), &FileInfo) == -1) { // if not in the private write path, check the public write path if(stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(FullNormalizedPath, true, true)), &FileInfo) == -1) { return true; } } } return Visitor.CallShouldVisitAndVisit(*FullPath, IOSStatToUEFileData(FileInfo)); })
```

<a id="sym-1194527"></a>

## FIOSPlatformFile::IterateDirectoryStat::__anona4e24b350302

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 907 · function

```
bool FIOSPlatformFile::IterateDirectoryStat::__anona4e24b350302(struct dirent* InEntry)
```

Лямбда AST с фрагментами · строки 907–930

```
906 Захват лямбды — [&]
909 Объявляет — const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding]));
910 Объявляет — const FString FullPath = DirectoryStr / NormalizedFilename;
911 Объявляет — const FString FullNormalizedPath = NormalizedDirectoryStr / NormalizedFilename;
913 Объявляет — struct stat FileInfo;
916 Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(FullNormalizedPath, false, false)), &FileInfo) == -1)
919   Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(FullNormalizedPath, true, false)), &FileInfo) == -1)
922     Если (stat(TCHAR_TO_UTF8(*ConvertToPlatformPath(FullNormalizedPath, true, true)), &FileInfo) == -1)
924       Возвращает true
929 Возвращает Visitor.CallShouldVisitAndVisit(*FullPath, IOSStatToUEFileData(FileInfo))
```

<a id="sym-1194528"></a>

## FIOSPlatformFile::DoesCreatePublicFiles

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 933 · function

```
bool FIOSPlatformFile::DoesCreatePublicFiles()
```

AST · строки 933–936

```
935 Возвращает bCreatePublicFiles
```

<a id="sym-1194529"></a>

## FIOSPlatformFile::SetCreatePublicFiles

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 938 · function

```
void FIOSPlatformFile::SetCreatePublicFiles(bool bCreatePublicFilesIn)
```

Выполняет присваивание bCreatePublicFiles из bCreatePublicFilesIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 938–941

```
940 Записывает в bCreatePublicFiles значение bCreatePublicFilesIn
```

<a id="sym-1194530"></a>

## FIOSPlatformFile::FIOSPlatformFile

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 943 · function

```
FIOSPlatformFile::FIOSPlatformFile()
```

AST · строки 943–950

```
945 Ветка препроцессора — #if FILESHARING_ENABLED
946   Записывает в bCreatePublicFiles значение false
947   Ветка препроцессора — #else
948     Записывает в bCreatePublicFiles значение true
```

<a id="sym-1194531"></a>

## FIOSPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 952 · function

```
bool FIOSPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (struct dirent *)> & Visitor)
```

AST с фрагментами · строки 952–996

```
954 Объявляет — bool Result = false;
955 Объявляет — const ANSICHAR* FrameworksPath;
956 Если (Directory[0] == 0)
958   Фрагмент с неоднозначным синтаксисом — if ([[[[NSBundle mainBundle] bundlePath] pathExtension] isEqual: @"app"]) { FrameworksPath = [[[NSBundle mainBundle] privateFrameworksPath] fileSystemRepresentation]; } else { FrameworksPath = [[[NSBundle mainBundle] bundlePath] fileSystemRepresentation]; } } FString NormalizedDirectory = NormalizeFilename(Directory); // If Directory is an empty string, assume that we want to iterate Binaries/Mac (current dir), but because we're an app bundle, iterate bundle's Contents/Frameworks instead DIR* Handle = opendir(Directory[0] ? TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedDirectory, false, false)) : FrameworksPath); if(!Handle) { // look in the private write file path if it's not in the read file path
		Handle = opendir(Directory[0] ? TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedDirectory, true, false)) : FrameworksPath);
		
		if(!Handle)
		{
			// look in the public write file path if it's not in the private write file path Handle = opendir(Directory[0] ? TCHAR_TO_UTF8(*ConvertToPlatformPath(NormalizedDirectory, true, true)) : FrameworksPath); } } if (Handle) { Result = true; struct dirent *Entry; while (Result && (Entry = readdir(Handle)) != NULL) { if (FCStringAnsi::Strcmp(Entry->d_name, ".") && FCStringAnsi::Strcmp(Entry->d_name, "..")) { Result = Visitor(Entry); } } closedir(Handle); } return Result;
```

<a id="sym-1194532"></a>

## FIOSPlatformFile::ConvertToPlatformPath

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 998 · function

```
FString FIOSPlatformFile::ConvertToPlatformPath(const FString & Filename,bool bForWrite,bool bIsPublicWrite)
```

Текст тела в диапазоне Ctags · строки 998–1088

```
1000 Строка реализации — FString Result = Filename;
1001 Условие в исходнике — if (Result.Contains(TEXT("/OnDemandResources/")) ||
1002 Строка реализации — Result.StartsWith(TEXT("/private/var/")) ||
1003 Строка реализации — Result.StartsWith(TEXT("/var/")))
1005 Возвращает — return Result;
1008 Директива препроцессора — #if !UE_BUILD_SHIPPING
1011 Строка реализации — static bool bIsIOSAppOnMac = [[NSProcessInfo processInfo] isiOSAppOnMac];
1012 Условие в исходнике — if (bIsIOSAppOnMac)
1014 Строка реализации — static FString DocumentsBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]);
1015 Строка реализации — static FString LibraryBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]);
1016 Условие в исходнике — if (Result.StartsWith(DocumentsBase) || Result.StartsWith(LibraryBase))
1018 Возвращает — return Result;
1021 Директива препроцессора — #endif
1023 Условие в исходнике — if (Result.StartsWith(TEXT("~/")))
1025 Строка реализации — static FString ReadPathBase = FString([[NSBundle mainBundle]bundlePath] );
1026 Строка реализации — Result.ReplaceInline(TEXT("~"), TEXT(""));
1027 Возвращает — return ReadPathBase + Result;
1030 Строка реализации — FPaths::MakePlatformFilename(Result);
1032 Строка реализации — Result.ReplaceInline(TEXT("../"), TEXT(""));
1033 Строка реализации — Result.ReplaceInline(TEXT(".."), TEXT(""));
1034 Строка реализации — Result.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""));
1036 Цикл — for (FString AdditionalRootDirectory : FPlatformMisc::GetAdditionalRootDirectories())
1038 Строка реализации — AdditionalRootDirectory.ReplaceInline(TEXT("../"), TEXT(""));
1039 Строка реализации — AdditionalRootDirectory.ReplaceInline(TEXT(".."), TEXT(""));
1040 Условие в исходнике — if (Result.StartsWith(AdditionalRootDirectory) &&
1041 Строка реализации — (Result.Len() == AdditionalRootDirectory.Len() || Result.Mid(AdditionalRootDirectory.Len()).StartsWith(FPlatformMisc::GetDefaultPathSeparator())))
1043 Строка реализации — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]);
1046 Строка реализации — Result = FPaths::Combine(ReadPathBase, Result.Mid(0,AdditionalRootDirectory.Len()), Result.Mid(AdditionalRootDirectory.Len()+1).ToLower());
1047 Возвращает — return Result;
1051 Условие в исходнике — if(bForWrite)
1053 Директива препроцессора — #if PLATFORM_TVOS
1055 Строка реализации — static FString PublicWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
1057 Возвращает — return PublicWritePathBase + Result;
1058 Директива препроцессора — #else
1059 Строка реализации — static FString PublicWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
1060 Строка реализации — static FString PrivateWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
1062 Возвращает — return (bIsPublicWrite ? PublicWritePathBase : PrivateWritePathBase) + Result;
1063 Директива препроцессора — #endif
1065 Альтернативная ветвь — else
1068 Строка реализации — FString Value;
1070 Строка реализации — static bool bHasHostIP = FParse::Value(FCommandLine::Get(), TEXT("filehostip"), Value) || FParse::Value(FCommandLine::Get(), TEXT("streaminghostip"), Value);
1071 Строка реализации — static bool bIsIterative = FParse::Value(FCommandLine::Get(), TEXT("iterative"), Value);
1072 Условие в исходнике — if (bHasHostIP)
1074 Строка реализации — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
1075 Возвращает — return ReadPathBase + Result;
1077 Альтернативная ветвь — else if (bIsIterative)
1079 Строка реализации — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
1080 Возвращает — return ReadPathBase + Result.ToLower();
1082 Альтернативная ветвь — else
1084 Строка реализации — static FString ReadPathBase = FString([[NSBundle mainBundle] bundlePath]) + TEXT("/cookeddata/");
1085 Возвращает — return ReadPathBase + Result.ToLower();
```

<a id="sym-1194533"></a>

## FIOSPlatformFile::OpenFileForMemMap

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 1090 · function

```
int32 FIOSPlatformFile::OpenFileForMemMap(const FString & NormalizedFilename,EOpenMappedFlags OpenOptions,FString & OutFinalPath)
```

AST · строки 1090–1133

```
1092 Объявляет — int Flags = O_RDONLY;
1093 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1095   Записывает в Flags значение O_RDWR
1096   Если (!EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
1098     Обновляет Flags операцией |= с O_CREAT
1099     Обновляет Flags операцией |= с O_TRUNC
1103 Объявляет — int32 Handle = -1;
1105 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1107   Объявляет — FString FinalPath = ConvertToPlatformPath(NormalizedFilename, true, bCreatePublicFiles);
1108   Записывает в Handle значение open(TCHAR_TO_UTF8(*FinalPath), Flags, GetModeFlagsForOpenWrite())
1109   Записывает в OutFinalPath значение MoveTemp(FinalPath)
1111 Иначе
1114   Объявляет — FString FinalPath = ConvertToPlatformPath(NormalizedFilename, false, false);
1115   Записывает в Handle значение open(TCHAR_TO_UTF8(*FinalPath), Flags)
1116   Если (Handle == -1)
1119     Записывает в FinalPath значение ConvertToPlatformPath(NormalizedFilename, true, false)
1120     Записывает в Handle значение open(TCHAR_TO_UTF8(*FinalPath), Flags)
1122     Если (Handle == -1)
1125       Записывает в FinalPath значение ConvertToPlatformPath(NormalizedFilename, true, true)
1126       Записывает в Handle значение open(TCHAR_TO_UTF8(*FinalPath), Flags)
1129   Записывает в OutFinalPath значение MoveTemp(FinalPath)
1132 Возвращает Handle
```

<a id="sym-1194534"></a>

## FIOSPlatformFile::GetSharedContainerPath

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 1135 · function

```
FString FIOSPlatformFile::GetSharedContainerPath(const TCHAR * AppGroupID)
```

AST с фрагментами · строки 1135–1150

```
1137 Операция — SCOPED_AUTORELEASE_POOL
1139 Объявляет — NSString* GroupID = FString(AppGroupID).GetNSString();
1140 Объявляет — NSURL *ContainerUrl = [[NSFileManager defaultManager] containerURLForSecurityApplicationGroupIdentifier:GroupID];
1143 Если (ContainerUrl != nil)
1145   Возвращает FString([ContainerUrl path])
1148 Вызывает NSLog(@"[IOSPlatformFile] No SharedContainer with AppGroupID:%@", GroupID)
1149 Возвращает ""
```

<a id="sym-1194535"></a>

## IPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/IOS/IOSPlatformFile.cpp, строка 1155 · function

```
IPlatformFile & IPlatformFile::GetPlatformPhysical()
```

Границы Ctags · строки 1155–1176

```
1157 Объявляет — static FIOSPlatformFile IOSPlatformSingleton;
1175 Возвращает IOSPlatformSingleton
```

<a id="sym-1194536"></a>

## FIOSPlatformMemory::OnOutOfMemory

Source/Runtime/Core/Private/IOS/IOSPlatformMemory.cpp, строка 14 · function

```
void FIOSPlatformMemory::OnOutOfMemory(uint64 Size,uint32 Alignment)
```

AST с фрагментами · строки 14–63

```
16 Объявляет — auto HandleOOM = [&]() { // Update memory stats before we enter the crash handler. OOMAllocationSize = Size; OOMAllocationAlignment = Alignment; bIsOOM = true; const int ErrorMsgSize = 256; TCHAR ErrorMsg[ErrorMsgSize]; FPlatformMisc::GetSystemErrorMessage(ErrorMsg, ErrorMsgSize, 0); FPlatformMemoryStats PlatformMemoryStats = FPlatformMemory::GetStats(); if (BackupOOMMemoryPool) { FPlatformMemory::BinnedFreeToOS(BackupOOMMemoryPool, FPlatformMemory::GetBackMemoryPoolSize()); UE_LOGF(LogMemory, Warning, "Freeing %d bytes from backup pool to handle out of memory.", FPlatformMemory::GetBackMemoryPoolSize()); LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, BackupOOMMemoryPool)); } UE_LOG(LogMemory, Warning, TEXT("MemoryStats:")\ TEXT("\n\tAvailablePhysical %llu")\ TEXT("\n\t AvailableVirtual %llu")\ TEXT("\n\t     UsedPhysical %llu")\ TEXT("\n\t PeakUsedPhysical %llu")\ TEXT("\n\t      UsedVirtual %llu")\ TEXT("\n\t  PeakUsedVirtual %llu"), (uint64)PlatformMemoryStats.AvailablePhysical, (uint64)PlatformMemoryStats.AvailableVirtual, (uint64)PlatformMemoryStats.UsedPhysical, (uint64)PlatformMemoryStats.PeakUsedPhysical, (uint64)PlatformMemoryStats.UsedVirtual, (uint64)PlatformMemoryStats.PeakUsedVirtual); // let any registered handlers go FCoreDelegates::GetMemoryTrimDelegate().Broadcast(); // ErrorMsg might be unrelated to OoM error in some cases as the code that calls OnOutOfMemory could have called other system functions that modified errno UE_LOGF(LogMemory, Warning, "Ran out of memory allocating %llu bytes with alignment %u. Last error msg: %ls.", Size, Alignment, ErrorMsg); // make this a fatal error that ends here not in the log UE_FORCE_CRASH(); };
61 Вызывает UE_CALL_ONCE(HandleOOM)
62 Вызывает FPlatformProcess::SleepInfinite()
```

<a id="sym-1194537"></a>

## FIOSPlatformMemory::OnOutOfMemory::__anon3f0ae12e0102

Source/Runtime/Core/Private/IOS/IOSPlatformMemory.cpp, строка 17 · function

```
FIOSPlatformMemory::OnOutOfMemory::__anon3f0ae12e0102()
```

Лямбда AST с фрагментами · строки 17–59

```
16 Захват лямбды — [&]
19 Записывает в OOMAllocationSize значение Size
20 Записывает в OOMAllocationAlignment значение Alignment
22 Записывает в bIsOOM значение true
24 Объявляет — const int ErrorMsgSize = 256;
25 Объявляет — TCHAR ErrorMsg[ErrorMsgSize];
26 Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, ErrorMsgSize, 0)
28 Объявляет — FPlatformMemoryStats PlatformMemoryStats = FPlatformMemory::GetStats();
29 Если (BackupOOMMemoryPool)
31   Вызывает FPlatformMemory::BinnedFreeToOS(BackupOOMMemoryPool, FPlatformMemory::GetBackMemoryPoolSize())
32   Вызывает UE_LOGF(LogMemory, Warning, "Freeing %d bytes from backup pool to handle out of memory.", FPlatformMemory::GetBackMemoryPoolSize())
34   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, BackupOOMMemoryPool))
37 Вызывает UE_LOG(LogMemory, Warning, TEXT("MemoryStats:")\ TEXT("\n\tAvailablePhysical %llu")\ TEXT("\n\t AvailableVirtual %llu")\ TEXT("\n\t     UsedPhysical %llu")\ TEXT("\n\t PeakUsedPhysical %llu")\ TEXT("\n\t      UsedVirtual %llu")\ TEXT("\n\t  PeakUsedVirtual %llu"), (uint64)PlatformMemoryStats.AvailablePhysical, (uint64)PlatformMemoryStats.AvailableVirtual, (uint64)PlatformMemoryStats.UsedPhysical, (uint64)PlatformMemoryStats.PeakUsedPhysical, (uint64)PlatformMemoryStats.UsedVirtual, (uint64)PlatformMemoryStats.PeakUsedVirtual)
52 Вызывает FCoreDelegates::GetMemoryTrimDelegate().Broadcast()
55 Вызывает UE_LOGF(LogMemory, Warning, "Ran out of memory allocating %llu bytes with alignment %u. Last error msg: %ls.", Size, Alignment, ErrorMsg)
58 Вызывает UE_FORCE_CRASH()
```

<a id="sym-1194538"></a>

## GetFreeMemoryMB

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 98 · function

```
int32 GetFreeMemoryMB()
```

AST · строки 98–102

```
100 Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
101 Возвращает MemoryStats.AvailablePhysical / 1024 / 1024
```

<a id="sym-1194539"></a>

## FIOSPlatformMisc::PlatformInit

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 104 · function

```
void FIOSPlatformMisc::PlatformInit()
```

AST с фрагментами · строки 104–199

```
109 Ветка препроцессора — #if WITH_APPLICATION_CORE
110   Операция — [[IOSAppDelegate GetDelegate] LoadScreenResolutionModifiers]; FAppEntry::PlatformInit();
113   Ветка препроцессора — #else
114     Вызывает check(false)
118 Объявляет — struct rlimit Limit;
119 Записывает в Limit.rlim_cur значение OPEN_MAX
120 Записывает в Limit.rlim_max значение RLIM_INFINITY
121 Объявляет — int32 Result = setrlimit(RLIMIT_NOFILE, &Limit);
122 Вызывает check(Result == 0)
125 Объявляет — TArray<FString> RequiredEntitlements;
126 Вызывает GConfig->GetArray(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("RequiredEntitlements"), RequiredEntitlements, GEngineIni)
127 Перебор — for (const FString& Entitlement : RequiredEntitlements)
129   Если (!FIOSPlatformMisc::IsEntitlementEnabled(TCHAR_TO_ANSI(*Entitlement)))
131     Ветка препроцессора — #if UE_BUILD_SHIPPING
134       Вызывает _Exit(0)
135       Ветка препроцессора — #else
136         Вызывает UE_LOGF(LogInit, Fatal, "App does not have required entitlement %ls.", *Entitlement)
142 Вызывает UE_LOGF(LogInit, Log, "Computer: %ls", FPlatformProcess::ComputerName() )
143 Вызывает UE_LOGF(LogInit, Log, "User: %ls", FPlatformProcess::UserName() )
146 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
147 Вызывает UE_LOGF(LogInit, Log, "CPU Page size=%zu, Cores=%i", MemoryConstants.PageSize, FPlatformMisc::NumberOfCores() )
150 Вызывает UE_LOGF(LogInit, Log, "High frequency timer resolution =%f MHz", 0.000001 / FPlatformTime::GetSecondsPerCycle() )
151 Записывает в GStartupFreeMemoryMB значение GetFreeMemoryMB()
152 Вызывает UE_LOGF(LogInit, Log, "Free Memory at startup: %d MB", GStartupFreeMemoryMB)
155 Объявляет — FString ResultStr = FPaths::ProjectContentDir();
156 Вызывает ResultStr.ReplaceInline(TEXT("../"), TEXT(""))
157 Вызывает ResultStr.ReplaceInline(TEXT(".."), TEXT(""))
158 Вызывает ResultStr.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""))
159 Ветка препроцессора — #if FILESHARING_ENABLED
160   Объявляет — FString DownloadPath = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
161   Ветка препроцессора — #else
162     Объявляет — FString DownloadPath = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
164 Записывает в ResultStr значение DownloadPath + ResultStr
165 Объявляет — NSURL* URL = [NSURL fileURLWithPath : ResultStr.GetNSString()]; if (![[NSFileManager defaultManager] fileExistsAtPath:[URL path]]) { [[NSFileManager defaultManager] createDirectoryAtURL:URL withIntermediateDirectories : YES attributes : nil error : nil]; } // mark it to not be uploaded NSError *error = nil;
173 Объявляет — BOOL success = [URL setResourceValue : [NSNumber numberWithBool : YES] forKey : NSURLIsExcludedFromBackupKey error : &error];
174 Если (!success)
176   Вызывает NSLog(@"Error excluding %@ from backup %@",[URL lastPathComponent], error)
180 Записывает в ResultStr значение FPaths::EngineContentDir()
181 Вызывает ResultStr.ReplaceInline(TEXT("../"), TEXT(""))
182 Вызывает ResultStr.ReplaceInline(TEXT(".."), TEXT(""))
183 Вызывает ResultStr.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""))
184 Записывает в ResultStr значение DownloadPath + ResultStr
185 Операция — URL = [NSURL fileURLWithPath : ResultStr.GetNSString()];
186 Если (![[NSFileManager defaultManager] fileExistsAtPath:[URL path]]) { [[NSFileManager defaultManager] createDirectoryAtURL:URL withIntermediateDirectories : YES attributes : nil error : nil]; } // mark it to not be uploaded
192   Операция — success = [URL setResourceValue : [NSNumber numberWithBool : YES] forKey : NSURLIsExcludedFromBackupKey error : &error];
193 Если (!success)
195   Вызывает NSLog(@"Error excluding %@ from backup %@",[URL lastPathComponent], error)
198 Вызывает FApplePlatformMisc::PlatformInit()
```

<a id="sym-1194540"></a>

## FIOSPlatformMisc::PlatformTearDown

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 201 · function

```
void FIOSPlatformMisc::PlatformTearDown()
```

Передаёт управление FApplePlatformMisc::PlatformTearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает FApplePlatformMisc::PlatformTearDown()
```

<a id="sym-1194541"></a>

## FIOSPlatformMisc::GetPlatformFeaturesModuleName

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 207 · function

```
const TCHAR * FIOSPlatformMisc::GetPlatformFeaturesModuleName()
```

Возвращает результат TEXT с аргументами "IOSPlatformFeatures". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает TEXT("IOSPlatformFeatures")
```

<a id="sym-1194542"></a>

## FIOSPlatformMisc::PlatformHandleSplashScreen

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 212 · function

```
void FIOSPlatformMisc::PlatformHandleSplashScreen(bool ShowSplashScreen)
```

AST · строки 212–222

```
214 Если (GShowSplashScreen != ShowSplashScreen)
217   Объявляет — FGraphEventRef SplashTask = FFunctionGraphTask::CreateAndDispatchWhenReady([ShowSplashScreen]() { GShowSplashScreen = ShowSplashScreen; }, TStatId(), NULL, ENamedThreads::ActualRenderingThread);
```

<a id="sym-1194543"></a>

## FIOSPlatformMisc::PlatformHandleSplashScreen::__anon2adf08c10102

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 218 · function

```
FIOSPlatformMisc::PlatformHandleSplashScreen::__anon2adf08c10102()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [ShowSplashScreen]
219 Записывает в GShowSplashScreen значение ShowSplashScreen
```

<a id="sym-1194544"></a>

## FIOSPlatformMisc::AllowThreadHeartBeat

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 224 · function

```
bool FIOSPlatformMisc::AllowThreadHeartBeat()
```

AST · строки 224–241

```
226 Объявляет — static uint32 AllowThreadHeartBeatOnce = -1;
227 Если (AllowThreadHeartBeatOnce == -1)
229   Объявляет — const FString* AllowThreadHeartBeatConfigVar = GetConfigRulesVariable(TEXT("EnableThreadHeartBeat"));
230   Если (AllowThreadHeartBeatConfigVar)
232     Записывает в AllowThreadHeartBeatOnce значение (uint32)AllowThreadHeartBeatConfigVar->Equals("true", ESearchCase::IgnoreCase)
234   Иначе
236     Записывает в AllowThreadHeartBeatOnce значение 0
240 Возвращает AllowThreadHeartBeatOnce == 1
```

<a id="sym-1194545"></a>

## FIOSPlatformMisc::GamePersistentDownloadDir

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 243 · function

```
const TCHAR * FIOSPlatformMisc::GamePersistentDownloadDir()
```

AST с фрагментами · строки 243–285

```
245 Объявляет — static FString GamePersistentDownloadDir;
247 Если (GamePersistentDownloadDir.Len() == 0)
249   Объявляет — FString BaseProjectDir = ProjectDir();
251   Если (BaseProjectDir.Len() > 0)
253     Записывает в GamePersistentDownloadDir значение BaseProjectDir / TEXT("PersistentDownloadDir")
257   Объявляет — FString Result = GamePersistentDownloadDir;
258   Вызывает Result.ReplaceInline(TEXT("../"), TEXT(""))
259   Вызывает Result.ReplaceInline(TEXT(".."), TEXT(""))
260   Вызывает Result.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""))
261   Ветка препроцессора — #if FILESHARING_ENABLED
262     Объявляет — FString DownloadPath = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
263     Ветка препроцессора — #else
264       Объявляет — FString DownloadPath = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
266   Записывает в Result значение DownloadPath + Result
267   Фрагмент с неоднозначным синтаксисом — NSURL* URL = [NSURL fileURLWithPath : Result.GetNSString()];
268   Ветка препроцессора — #if !PLATFORM_TVOS
270     Если (![[NSFileManager defaultManager] fileExistsAtPath:[URL path]]) { [[NSFileManager defaultManager] createDirectoryAtURL:URL withIntermediateDirectories : YES attributes : nil error : nil]; } // mark it to not be uploaded NSError *error = nil; BOOL success = [URL setResourceValue : [NSNumber numberWithBool : YES] forKey : NSURLIsExcludedFromBackupKey error : &error]; if (!success)
280       Вызывает NSLog(@"Error excluding %@ from backup %@",[URL lastPathComponent], error)
284 Возвращает *GamePersistentDownloadDir
```

<a id="sym-1194546"></a>

## FIOSPlatformMisc::MessageBoxExt

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 287 · function

```
EAppReturnType::Type FIOSPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 287–295

```
289 Ветка препроцессора — #if WITH_APPLICATION_CORE
290   Объявляет — extern EAppReturnType::Type MessageBoxExtImpl( EAppMsgType::Type MsgType, const TCHAR* Text, const TCHAR* Caption );
291   Возвращает MessageBoxExtImpl(MsgType, Text, Caption)
292   Ветка препроцессора — #else
293     Возвращает {}
```

<a id="sym-1194547"></a>

## FIOSPlatformMisc::GetAudioVolume

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 297 · function

```
int FIOSPlatformMisc::GetAudioVolume()
```

AST с фрагментами · строки 297–304

```
299 Ветка препроцессора — #if WITH_APPLICATION_CORE
300   Возвращает [[IOSAppDelegate GetDelegate] GetAudioVolume]
301   Ветка препроцессора — #else
302     Возвращает 0
```

<a id="sym-1194548"></a>

## FIOSPlatformMisc::GetDeviceVolume

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 306 · function

```
int32 FIOSPlatformMisc::GetDeviceVolume()
```

AST с фрагментами · строки 306–313

```
308 Ветка препроцессора — #if WITH_APPLICATION_CORE
309   Возвращает [[IOSAppDelegate GetDelegate] GetAudioVolume]
310   Ветка препроцессора — #else
311     Возвращает 0
```

<a id="sym-1194549"></a>

## FIOSPlatformMisc::AreHeadphonesPluggedIn

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 315 · function

```
bool FIOSPlatformMisc::AreHeadphonesPluggedIn()
```

AST с фрагментами · строки 315–322

```
317 Ветка препроцессора — #if WITH_APPLICATION_CORE
318   Возвращает [[IOSAppDelegate GetDelegate] AreHeadphonesPluggedIn]
319   Ветка препроцессора — #else
320     Возвращает false
```

<a id="sym-1194550"></a>

## FIOSPlatformMisc::GetBatteryLevel

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 324 · function

```
int FIOSPlatformMisc::GetBatteryLevel()
```

AST с фрагментами · строки 324–331

```
326 Ветка препроцессора — #if WITH_APPLICATION_CORE
327   Возвращает [[IOSAppDelegate GetDelegate] GetBatteryLevel]
328   Ветка препроцессора — #else
329     Возвращает 0
```

<a id="sym-1194551"></a>

## FIOSPlatformMisc::GetBrightness

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 333 · function

```
float FIOSPlatformMisc::GetBrightness()
```

AST с фрагментами · строки 333–340

```
335 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS && WITH_APPLICATION_CORE
336   Возвращает (float)[[[IOSAppDelegate GetDelegate] window] screen].brightness
337   Ветка препроцессора — #else
338     Возвращает 1.0f
```

<a id="sym-1194552"></a>

## FIOSPlatformMisc::SetBrightness

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 342 · function

```
void FIOSPlatformMisc::SetBrightness(float Brightness)
```

AST с фрагментами · строки 342–349

```
344 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS && WITH_APPLICATION_CORE
345   Вызывает dispatch_async(dispatch_get_main_queue(), ^{ [[[IOSAppDelegate GetDelegate] window] screen].brightness = Brightness; })
```

<a id="sym-1194553"></a>

## FIOSPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 351 · function

```
bool FIOSPlatformMisc::IsRunningOnBattery()
```

AST с фрагментами · строки 351–358

```
353 Ветка препроцессора — #if WITH_APPLICATION_CORE
354   Возвращает [[IOSAppDelegate GetDelegate] IsRunningOnBattery]
355   Ветка препроцессора — #else
356     Возвращает false
```

<a id="sym-1194554"></a>

## FIOSPlatformMisc::GetDeviceTemperatureLevel

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 360 · function

```
float FIOSPlatformMisc::GetDeviceTemperatureLevel()
```

AST с фрагментами · строки 360–372

```
362 Фрагмент с неоднозначным синтаксисом — #if WITH_APPLICATION_CORE && !PLATFORM_TVOS switch ([[IOSAppDelegate GetDelegate] GetThermalState]) { case NSProcessInfoThermalStateNominal: return (float)FCoreDelegates::ETemperatureSeverity::Good; case NSProcessInfoThermalStateFair: return (float)FCoreDelegates::ETemperatureSeverity::Bad; case NSProcessInfoThermalStateSerious: return (float)FCoreDelegates::ETemperatureSeverity::Serious; case NSProcessInfoThermalStateCritical: return (float)FCoreDelegates::ETemperatureSeverity::Critical; } #endif return -1.0f;
```

<a id="sym-1194555"></a>

## FIOSPlatformMisc::GetDeviceThermalState

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 374 · function

```
EDeviceThermalState FIOSPlatformMisc::GetDeviceThermalState()
```

AST с фрагментами · строки 374–392

```
376 Ветка препроцессора — #if WITH_APPLICATION_CORE && !PLATFORM_TVOS
383   Фрагмент с неоднозначным синтаксисом — switch ([[IOSAppDelegate GetDelegate]GetThermalState] )
385   Ветка NSProcessInfoThermalStateNominal
385     Возвращает EDeviceThermalState::None
386   Ветка NSProcessInfoThermalStateFair
386     Возвращает EDeviceThermalState::Light
387   Ветка NSProcessInfoThermalStateSerious
387     Возвращает EDeviceThermalState::Moderate
388   Ветка NSProcessInfoThermalStateCritical
388     Возвращает EDeviceThermalState::Severe
391 Возвращает EDeviceThermalState::Unsupported
```

<a id="sym-1194556"></a>

## FIOSPlatformMisc::IsInLowPowerMode

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 394 · function

```
bool FIOSPlatformMisc::IsInLowPowerMode()
```

AST с фрагментами · строки 394–402

```
396 Ветка препроцессора — #if !PLATFORM_TVOS
397   Объявляет — bool bInLowPowerMode = [[NSProcessInfo processInfo] isLowPowerModeEnabled];
398   Возвращает bInLowPowerMode
399   Ветка препроцессора — #else
400     Возвращает false
```

<a id="sym-1194557"></a>

## FIOSPlatformMisc::IsDesignedForIpadOnVisionOS

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 404 · function

```
bool FIOSPlatformMisc::IsDesignedForIpadOnVisionOS()
```

AST с фрагментами · строки 404–412

```
406 Объявляет — static BOOL bIsVision;
407 Объявляет — static dispatch_once_t onceToken;
408 Вызывает dispatch_once(&onceToken, ^{ bIsVision = (NSClassFromString(@"UIWindowSceneGeometryPreferencesVision") != nil); })
411 Возвращает bIsVision
```

<a id="sym-1194558"></a>

## FIOSPlatformMisc::IsDesignedForIpadOnMacOS

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 414 · function

```
bool FIOSPlatformMisc::IsDesignedForIpadOnMacOS()
```

AST с фрагментами · строки 414–422

```
416 Объявляет — static BOOL bIsMac;
417 Объявляет — static dispatch_once_t onceToken;
418 Вызывает dispatch_once(&onceToken, ^{ bIsMac = (NSClassFromString(@"UIWindowSceneGeometryPreferencesMac") != nil); })
421 Возвращает bIsMac
```

<a id="sym-1194559"></a>

## GetUIInterfaceOrientationMask

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 426 · function

```
UIInterfaceOrientationMask GetUIInterfaceOrientationMask(EDeviceScreenOrientation ScreenOrientation)
```

AST · строки 426–453

```
428 Выбор ветви — switch (ScreenOrientation)
430   Ветка default
432   Ветка EDeviceScreenOrientation::Unknown
433     Возвращает UIInterfaceOrientationMaskAll
434   Ветка EDeviceScreenOrientation::Portrait
435     Возвращает UIInterfaceOrientationMaskPortrait
436   Ветка EDeviceScreenOrientation::PortraitUpsideDown
437     Возвращает UIInterfaceOrientationMaskPortraitUpsideDown
438   Ветка EDeviceScreenOrientation::LandscapeLeft
439     Возвращает UIInterfaceOrientationMaskLandscapeLeft
440   Ветка EDeviceScreenOrientation::LandscapeRight
441     Возвращает UIInterfaceOrientationMaskLandscapeRight
442   Ветка EDeviceScreenOrientation::FaceUp
443     Возвращает UIInterfaceOrientationMaskAll
444   Ветка EDeviceScreenOrientation::FaceDown
445     Возвращает UIInterfaceOrientationMaskAll
446   Ветка EDeviceScreenOrientation::PortraitSensor
447     Возвращает UIInterfaceOrientationMaskPortrait
448   Ветка EDeviceScreenOrientation::LandscapeSensor
449     Возвращает UIInterfaceOrientationMaskLandscape
450   Ветка EDeviceScreenOrientation::FullSensor
451     Возвращает UIInterfaceOrientationMaskAll
```

<a id="sym-1194560"></a>

## FIOSPlatformMisc::GetDeviceOrientation

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 456 · function

```
EDeviceScreenOrientation FIOSPlatformMisc::GetDeviceOrientation()
```

AST с фрагментами · строки 456–469

```
458 Ветка препроцессора — #if WITH_APPLICATION_CORE && !PLATFORM_TVOS && !PLATFORM_VISIONOS
459   Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
460   Если (AppDelegate.InterfaceOrientation == UIInterfaceOrientationUnknown)
462     Операция — AppDelegate.InterfaceOrientation
465   Возвращает [IOSAppDelegate ConvertFromUIInterfaceOrientation:AppDelegate.InterfaceOrientation]
466   Ветка препроцессора — #else
467     Возвращает EDeviceScreenOrientation::Unknown
```

<a id="sym-1194561"></a>

## FIOSPlatformMisc::SetAllowedDeviceOrientation

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 471 · function

```
void FIOSPlatformMisc::SetAllowedDeviceOrientation(EDeviceScreenOrientation NewAllowedDeviceOrientation)
```

AST с фрагментами · строки 471–489

```
473 Записывает в AllowedDeviceOrientation значение NewAllowedDeviceOrientation
475 Ветка препроцессора — #if WITH_APPLICATION_CORE && !PLATFORM_TVOS && !PLATFORM_VISIONOS
476   Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate]; AppDelegate.IOSView->SupportedInterfaceOrientations = GetUIInterfaceOrientationMask(NewAllowedDeviceOrientation);
479   Ветка препроцессора — #if IOS_ROTATION_DEBUG_LOGGING
480     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[rotation] SetAllowedDeviceOrientation mask %d\n"), (int)GetUIInterfaceOrientationMask(NewAllowedDeviceOrientation))
484   Фрагмент с неоднозначным синтаксисом — [AppDelegate didRotate:nil]; // Attempt to rotate to desired orientation [IOSAppDelegate UpdateSupportedInterfaceOrientations]
487   Операция — ;
```

<a id="sym-1194562"></a>

## FIOSPlatformMisc::HasPlatformFeature

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 491 · function

```
bool FIOSPlatformMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

AST · строки 491–499

```
493 Если (FCString::Stricmp(FeatureName, TEXT("Metal")) == 0)
495   Возвращает true
498 Возвращает FGenericPlatformMisc::HasPlatformFeature(FeatureName)
```

<a id="sym-1194563"></a>

## GetIOSDeviceIDString

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 501 · function

```
FString GetIOSDeviceIDString()
```

AST с фрагментами · строки 501–536

```
503 Объявляет — static FString CachedResult;
504 Объявляет — static bool bCached = false;
505 Если (!bCached)
508   Объявляет — size_t DeviceIDLen;
509   Вызывает sysctlbyname("hw.machine", NULL, &DeviceIDLen, NULL, 0)
512   Объявляет — char* DeviceID = (char*)malloc(DeviceIDLen);
513   Вызывает sysctlbyname("hw.machine", DeviceID, &DeviceIDLen, NULL, 0)
515   Записывает в CachedResult значение ANSI_TO_TCHAR(DeviceID)
516   Записывает в bCached значение true
518   Вызывает free(DeviceID)
522   Если (CachedResult == "arm64")
524     Ветка препроцессора — #if PLATFORM_VISIONOS
525       Записывает в CachedResult значение TEXT("VisionPro0,1")
526       Ветка препроцессора — #elif PLATFORM_TVOS
527         Записывает в CachedResult значение TEXT("AppleTV0,1")
528         Ветка препроцессора — #else
529           Объявляет — NSString* ModelID = [[NSProcessInfo processInfo] environment][@"SIMULATOR_MODEL_IDENTIFIER"]; CachedResult = FString(ModelID);
535 Возвращает CachedResult
```

<a id="sym-1194564"></a>

## MatchIOSDeviceMapping

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 538 · function

```
void MatchIOSDeviceMapping(const FString & DeviceIDString,const TCHAR * DeviceMappingSection,FString & IOSDeviceProfileName)
```

AST с фрагментами · строки 538–563

```
540 Объявляет — TArray<FString> Mappings;
541 Если (ensure(GConfig->GetSection(DeviceMappingSection, Mappings, GDeviceProfilesIni)))
543   Перебор — for (const FString& MappingString : Mappings)
545     Объявляет — FString MappingRegex, ProfileName;
546     Если (MappingString.Split(TEXT("="), &MappingRegex, &ProfileName))
548       Объявляет — const FRegexPattern RegexPattern(MappingRegex);
549       Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *DeviceIDString);
550       Если (RegexMatcher.FindNext())
552         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Matched %s as %s") LINE_TERMINATOR, *MappingRegex, *ProfileName)
553         Записывает в IOSDeviceProfileName значение ProfileName
554         Выходит из ближайшего цикла или switch — break;
557     Иначе
559       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Invalid %s: %s") LINE_TERMINATOR, DeviceMappingSection, *MappingString)
```

<a id="sym-1194565"></a>

## FIOSPlatformMisc::GetDefaultDeviceProfileName

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 565 · function

```
const TCHAR * FIOSPlatformMisc::GetDefaultDeviceProfileName()
```

AST с фрагментами · строки 565–582

```
567 Объявляет — static FString IOSDeviceProfileName;
568 Если (IOSDeviceProfileName.Len() == 0)
570   Объявляет — FString DeviceIDString = GetIOSDeviceIDString();
571   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Device Type: %s") LINE_TERMINATOR, *DeviceIDString)
573   Вызывает MatchIOSDeviceMapping( DeviceIDString, TEXT("IOSDeviceMappings"), IOSDeviceProfileName )
574   Если (IOSDeviceProfileName.Len() == 0)
576     Вызывает MatchIOSDeviceMapping( DeviceIDString, TEXT("IOSFallbackDeviceMappings"), IOSDeviceProfileName )
578   Вызывает check(IOSDeviceProfileName.Len() > 0)
581 Возвращает *IOSDeviceProfileName
```

<a id="sym-1194566"></a>

## FIOSPlatformMisc::GetIOSDeviceType

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 585 · function

```
FIOSPlatformMisc::EIOSDevice FIOSPlatformMisc::GetIOSDeviceType()
```

AST с фрагментами · строки 585–932

```
588 Объявляет — static EIOSDevice DeviceType = IOS_Unknown;
591 Если (DeviceType != IOS_Unknown)
593   Возвращает DeviceType
596 Объявляет — const FString DeviceIDString = GetIOSDeviceIDString();
598 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Device Type: %s") LINE_TERMINATOR, *DeviceIDString)
600 Ветка препроцессора — #if PLATFORM_VISIONOS
601   Записывает в DeviceType значение IOS_RealityPro
602   Ветка препроцессора — #else
605     Если (DeviceIDString.StartsWith(TEXT("iPod")))
608       Объявляет — int Major = FCString::Atoi(&DeviceIDString[4]);
610       Если (Major == 5)
612         Записывает в DeviceType значение IOS_IPodTouch5
614       Иначе
614         Если (Major == 7)
616           Записывает в DeviceType значение IOS_IPodTouch6
618         Иначе
618           Если (Major >= 9)
620             Записывает в DeviceType значение IOS_IPodTouch7
624     Иначе
624       Если (DeviceIDString.StartsWith(TEXT("iPad")))
627         Объявляет — const int Major = FCString::Atoi(&DeviceIDString[4]);
628         Объявляет — const int CommaIndex = DeviceIDString.Find(TEXT(","), ESearchCase::CaseSensitive, ESearchDir::FromStart, 4);
629         Объявляет — const int Minor = FCString::Atoi(&DeviceIDString[CommaIndex + 1]);
632         Если (Major == 2)
635           Если (Minor >= 5)
637             Записывает в DeviceType значение IOS_IPadMini
639           Иначе
641             Записывает в DeviceType значение IOS_IPad2
645         Иначе
645           Если (Major == 3)
647             Если (Minor <= 3)
649               Записывает в DeviceType значение IOS_IPad3
652             Иначе
652               Если (Minor >= 4)
654                 Записывает в DeviceType значение IOS_IPad4
658           Иначе
658             Если (Major == 4)
660               Если (Minor >= 4)
662                 Записывает в DeviceType значение IOS_IPadMini2
664               Иначе
666                 Записывает в DeviceType значение IOS_IPadAir
670             Иначе
670               Если (Major == 5)
672                 Если (Minor == 1 || Minor == 2)
674                   Записывает в DeviceType значение IOS_IPadMini4
676                 Иначе
678                   Записывает в DeviceType значение IOS_IPadAir2
681               Иначе
681                 Если (Major == 6)
683                   Если (Minor == 3 || Minor == 4)
685                     Записывает в DeviceType значение IOS_IPadPro_97
687                   Иначе
687                     Если (Minor == 11 || Minor == 12)
689                       Записывает в DeviceType значение IOS_IPad5
691                     Иначе
693                       Записывает в DeviceType значение IOS_IPadPro_129
696                 Иначе
696                   Если (Major == 7)
698                     Если (Minor == 3 || Minor == 4)
700                       Записывает в DeviceType значение IOS_IPadPro_105
702                     Иначе
702                       Если (Minor == 5 || Minor == 6)
704                         Записывает в DeviceType значение IOS_IPad6
706                       Иначе
706                         Если (Minor == 11 || Minor == 12)
708                           Записывает в DeviceType значение IOS_IPad7
710                         Иначе
712                           Записывает в DeviceType значение IOS_IPadPro2_129
715                   Иначе
715                     Если (Major == 8)
717                       Если (Minor <= 4)
719                         Записывает в DeviceType значение IOS_IPadPro_11
721                       Иначе
721                         Если (Minor <= 8)
723                           Записывает в DeviceType значение IOS_IPadPro3_129
725                         Иначе
725                           Если (Minor <= 10)
727                             Записывает в DeviceType значение IOS_IPadPro2_11
729                           Иначе
731                             Записывает в DeviceType значение IOS_IPadPro4_129
734                     Иначе
734                       Если (Major == 11)
736                         Если (Minor <= 2)
738                           Записывает в DeviceType значение IOS_IPadMini5
740                         Иначе
742                           Записывает в DeviceType значение IOS_IPadAir3
746                       Иначе
746                         Если (Major >= 9)
748                           Записывает в DeviceType значение IOS_IPadPro4_129
752       Иначе
752         Если (DeviceIDString.StartsWith(TEXT("iPhone")))
754           Объявляет — const int Major = FCString::Atoi(&DeviceIDString[6]);
755           Объявляет — const int CommaIndex = DeviceIDString.Find(TEXT(","), ESearchCase::CaseSensitive, ESearchDir::FromStart, 6);
756           Объявляет — const int Minor = FCString::Atoi(&DeviceIDString[CommaIndex + 1]);
758           Если (Major == 3)
760             Записывает в DeviceType значение IOS_IPhone4
762           Иначе
762             Если (Major == 4)
764               Записывает в DeviceType значение IOS_IPhone4S
766             Иначе
766               Если (Major == 5)
768                 Записывает в DeviceType значение IOS_IPhone5
770               Иначе
770                 Если (Major == 6)
772                   Записывает в DeviceType значение IOS_IPhone5S
774                 Иначе
774                   Если (Major == 7)
776                     Если (Minor == 1)
778                       Записывает в DeviceType значение IOS_IPhone6Plus
780                     Иначе
780                       Если (Minor == 2)
782                         Записывает в DeviceType значение IOS_IPhone6
785                   Иначе
785                     Если (Major == 8)
788                       Если (Minor == 1)
790                         Записывает в DeviceType значение IOS_IPhone6S
792                       Иначе
792                         Если (Minor == 2)
794                           Записывает в DeviceType значение IOS_IPhone6SPlus
796                         Иначе
796                           Если (Minor == 4)
798                             Записывает в DeviceType значение IOS_IPhoneSE
801                     Иначе
801                       Если (Major == 9)
803                         Если (Minor == 1 || Minor == 3)
805                           Записывает в DeviceType значение IOS_IPhone7
807                         Иначе
807                           Если (Minor == 2 || Minor == 4)
809                             Записывает в DeviceType значение IOS_IPhone7Plus
812                       Иначе
812                         Если (Major == 10)
814                           Если (Minor == 1 || Minor == 4)
816                             Записывает в DeviceType значение IOS_IPhone8
818                           Иначе
818                             Если (Minor == 2 || Minor == 5)
820                               Записывает в DeviceType значение IOS_IPhone8Plus
822                             Иначе
822                               Если (Minor == 3 || Minor == 6)
824                                 Записывает в DeviceType значение IOS_IPhoneX
827                         Иначе
827                           Если (Major == 11)
829                             Если (Minor == 2)
831                               Записывает в DeviceType значение IOS_IPhoneXS
833                             Иначе
833                               Если (Minor == 4 || Minor == 6)
835                                 Записывает в DeviceType значение IOS_IPhoneXSMax
837                               Иначе
837                                 Если (Minor == 8)
839                                   Записывает в DeviceType значение IOS_IPhoneXR
842                           Иначе
842                             Если (Major == 12)
844                               Если (Minor < 3)
846                                 Записывает в DeviceType значение IOS_IPhone11
848                               Иначе
848                                 Если (Minor < 5)
850                                   Записывает в DeviceType значение IOS_IPhone11Pro
852                                 Иначе
852                                   Если (Minor < 7)
854                                     Записывает в DeviceType значение IOS_IPhone11ProMax
856                                   Иначе
856                                     Если (Minor == 8)
858                                       Записывает в DeviceType значение IOS_IPhoneSE2
861                             Иначе
861                               Если (Major >= 13)
865                                 Если ([UIScreen mainScreen].scale > 2.5f)
867                                   Записывает в DeviceType значение IOS_IPhone11ProMax
869                                 Иначе
871                                   Записывает в DeviceType значение IOS_IPhone11Pro
876         Иначе
876           Если (DeviceIDString.StartsWith(TEXT("AppleTV")))
878             Объявляет — const int Major = FCString::Atoi(&DeviceIDString[7]);
879             Объявляет — const int CommaIndex = DeviceIDString.Find(TEXT(","), ESearchCase::CaseSensitive, ESearchDir::FromStart, 6);
880             Объявляет — const int Minor = FCString::Atoi(&DeviceIDString[CommaIndex + 1]);
882             Если (Major == 5)
884               Записывает в DeviceType значение IOS_AppleTV
886             Иначе
886               Если (Major == 6)
888                 Записывает в DeviceType значение IOS_AppleTV4K
890               Иначе
890                 Если (Major >= 6)
892                   Записывает в DeviceType значение IOS_AppleTV4K
896           Иначе
896             Если (DeviceIDString.StartsWith(TEXT("x86")))
899               Если (UI_USER_INTERFACE_IDIOM() == UIUserInterfaceIdiomPhone)
901                 Объявляет — CGSize result = [[UIScreen mainScreen] bounds].size;
902                 Если (result.height >= 586)
904                   Записывает в DeviceType значение IOS_IPhone5
906                 Иначе
908                   Записывает в DeviceType значение IOS_IPhone4S
911               Иначе
913                 Если ([[UIScreen mainScreen] scale] > 1.0f)
915                   Записывает в DeviceType значение IOS_IPad4
917                 Иначе
919                   Записывает в DeviceType значение IOS_IPad2
926 Если (DeviceType == IOS_Unknown)
928   Вызывает UE_LOGF(LogInit, Fatal, "This IOS device type is not supported by UE4 [%ls]\n", *FString(DeviceIDString))
931 Возвращает DeviceType
```

<a id="sym-1194567"></a>

## FIOSPlatformMisc::GetDefaultStackSize

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 934 · function

```
int FIOSPlatformMisc::GetDefaultStackSize()
```

AST · строки 934–937

```
936 Возвращает 512 * 1024
```

<a id="sym-1194568"></a>

## FIOSPlatformMisc::SetMemoryWarningHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 939 · function

```
void FIOSPlatformMisc::SetMemoryWarningHandler(void (* InHandler)(const FGenericMemoryWarningContext & Context))
```

Выполняет присваивание GMemoryWarningHandler из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 939–942

```
941 Записывает в GMemoryWarningHandler значение InHandler
```

<a id="sym-1194569"></a>

## FIOSPlatformMisc::HasMemoryWarningHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 944 · function

```
bool FIOSPlatformMisc::HasMemoryWarningHandler()
```

Результат определяет оператор != для левого операнда GMemoryWarningHandler и правого операнда nullptr.

AST · строки 944–947

```
946 Возвращает GMemoryWarningHandler != nullptr
```

<a id="sym-1194570"></a>

## FIOSPlatformMisc::HandleLowMemoryWarning

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 949 · function

```
void FIOSPlatformMisc::HandleLowMemoryWarning()
```

AST с фрагментами · строки 949–974

```
951 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
952   Объявляет — static double LastPrintTime = 0;
953   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
954   Объявляет — const double CheckInterval = 0.05;
956   Если (CurrentTime >= LastPrintTime + CheckInterval)
958     Записывает в LastPrintTime значение CurrentTime
959     Операция — #endif
961     Вызывает UE_LOGF(LogInit, Log, "Low Memory Warning Triggered")
962     Вызывает UE_LOGF(LogInit, Log, "Free Memory at Startup: %d MB", GStartupFreeMemoryMB)
963     Вызывает UE_LOGF(LogInit, Log, "Free Memory Now       : %d MB", GetFreeMemoryMB())
965     Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
969 Если (GMemoryWarningHandler != NULL)
971   Объявляет — FGenericMemoryWarningContext Context;
972   Вызывает GMemoryWarningHandler(Context)
```

<a id="sym-1194571"></a>

## FIOSPlatformMisc::IsPackagedForDistribution

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 976 · function

```
bool FIOSPlatformMisc::IsPackagedForDistribution()
```

AST с фрагментами · строки 976–987

```
978 Ветка препроцессора — #if !UE_BUILD_SHIPPING
979   Объявляет — static bool PackagingModeCmdLine = FParse::Param(FCommandLine::Get(), TEXT("PACKAGED_FOR_DISTRIBUTION"));
980   Если (PackagingModeCmdLine)
982     Возвращает true
985 Объявляет — NSString* PackagingMode = [[[NSBundle mainBundle] infoDictionary] objectForKey:@"EpicPackagingMode"];
986 Возвращает PackagingMode != nil && [PackagingMode isEqualToString : @"Distribution"]
```

<a id="sym-1194572"></a>

## FIOSPlatformMisc::GetDeviceId

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 989 · function

```
FString FIOSPlatformMisc::GetDeviceId()
```

AST с фрагментами · строки 989–1008

```
991 Ветка препроцессора — #if GET_DEVICE_ID_UNAVAILABLE
992   Возвращает FString()
993   Ветка препроцессора — #else
996     Если ([[UIDevice currentDevice] respondsToSelector:@selector(identifierForVendor)]) { NSUUID* Id = [[UIDevice currentDevice] identifierForVendor]; if (Id != nil)
1001       Объявляет — NSString* IdfvString = [Id UUIDString];
1002       Объявляет — FString IDFV(IdfvString);
1003       Возвращает IDFV
1005     Фрагмент с неоднозначным синтаксисом — }
1006     Возвращает FString()
```

<a id="sym-1194573"></a>

## FIOSPlatformMisc::GetOSVersion

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1010 · function

```
FString FIOSPlatformMisc::GetOSVersion()
```

Возвращает результат FString с аргументами [[UIDevice currentDevice] systemVersion]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 1010–1013

```
1012 Возвращает FString([[UIDevice currentDevice] systemVersion])
```

<a id="sym-1194574"></a>

## FIOSPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1015 · function

```
bool FIOSPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & OutTotalNumberOfBytes,uint64 & OutNumberOfFreeBytes,bool bInIncludeFreeable)
```

AST с фрагментами · строки 1015–1066

```
1017 Операция — SCOPED_AUTORELEASE_POOL
1020 Ветка препроцессора — #if !PLATFORM_TVOS
1021   Объявляет — bool GetValueSuccess = false;
1027   Объявляет — NSNumber *FreeBytes = nil;
1028   Объявляет — NSURL *URL = [NSURL fileURLWithPath : NSHomeDirectory()]; GetValueSuccess = [URL getResourceValue : &FreeBytes forKey : (bInIncludeFreeable ? NSURLVolumeAvailableCapacityForImportantUsageKey : NSURLVolumeAvailableCapacityKey)
1029   Операция — error : nil];
1030   Если (FreeBytes)
1032     Операция — OutNumberOfFreeBytes
1032     Фрагмент с неоднозначным синтаксисом — = [FreeBytes longLongValue]
1035   Объявляет — NSNumber *TotalBytes = nil;
1036   Записывает в GetValueSuccess значение GetValueSuccess &&[URL getResourceValue : &TotalBytes forKey : NSURLVolumeTotalCapacityKey error : nil]; if (TotalBytes) { OutTotalNumberOfBytes = [TotalBytes longLongValue]; }
1042   Если (GetValueSuccess && (OutNumberOfFreeBytes > 0) && (OutTotalNumberOfBytes > 0))
1046     Возвращает true
1052 Объявляет — NSDictionary<NSFileAttributeKey, id>* FSStat = [[NSFileManager defaultManager] attributesOfFileSystemForPath:NSHomeDirectory()
1052 Операция — error : nil];
1053 Если (FSStat)
1055   Обновляет OutNumberOfFreeBytes операцией = [[FSStat objectForKey : NSFileSystemFreeSize] longLongValue]; с OutTotalNumberOfBytes
1058   Возвращает true
1063 Вызывает UE_LOGF(LogInit, Warning, "Call to GetDiskTotalAndFreeSpace failed.")
1064 Возвращает false
```

<a id="sym-1194575"></a>

## FIOSPlatformMisc::RequestStoreReview

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1069 · function

```
void FIOSPlatformMisc::RequestStoreReview()
```

AST с фрагментами · строки 1069–1080

```
1071 Ветка препроцессора — #if UE_WITH_STORE_KIT && !PLATFORM_TVOS && !PLATFORM_VISIONOS
1072   Если (FMarketplaceKitModule::GetCurrentTypeStatic() == EMarketplaceType::AppStore)
1075     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS [SKStoreReviewController requestReviewInScene:[[[[UIApplication sharedApplication]
1077     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1194576"></a>

## FIOSPlatformMisc::IsUpdateAvailable

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1082 · function

```
bool FIOSPlatformMisc::IsUpdateAvailable()
```

AST с фрагментами · строки 1082–1089

```
1084 Ветка препроцессора — #if WITH_APPLICATION_CORE
1085   Возвращает [[IOSAppDelegate GetDelegate] IsUpdateAvailable]
1086   Ветка препроцессора — #else
1087     Возвращает false
```

<a id="sym-1194577"></a>

## FIOSPlatformMisc::GetUniqueAdvertisingId

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1096 · function

```
FString FIOSPlatformMisc::GetUniqueAdvertisingId()
```

AST с фрагментами · строки 1096–1108

```
1098 Фрагмент с неоднозначным синтаксисом — #if WITH_APPLICATION_CORE && !PLATFORM_TVOS && !PLATFORM_VISIONOS && ENABLE_ADVERTISING_IDENTIFIER // Check to see if this OS has this function if ([[ASIdentifierManager sharedManager] respondsToSelector:@selector(advertisingIdentifier)]) { NSString* IdfaString = [[[ASIdentifierManager sharedManager] advertisingIdentifier] UUIDString]; FString IDFA(IdfaString); return IDFA; } #endif return FString();
```

<a id="sym-1194578"></a>

## FIOSPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1110 · function

```
class:IPlatformChunkInstall * FIOSPlatformMisc::GetPlatformChunkInstall()
```

AST · строки 1110–1147

```
1112 Объявляет — static IPlatformChunkInstall* ChunkInstall = nullptr;
1113 Объявляет — static bool bIniChecked = false;
1114 Если (!ChunkInstall || !bIniChecked)
1116   Объявляет — FString ProviderName;
1117   Объявляет — IPlatformChunkInstallModule* PlatformChunkInstallModule = nullptr;
1118   Если (!GEngineIni.IsEmpty())
1120     Объявляет — FString InstallModule;
1121     Вызывает GConfig->GetString(TEXT("StreamingInstall"), TEXT("DefaultProviderName"), InstallModule, GEngineIni)
1122     Объявляет — FModuleStatus Status;
1123     Если (FModuleManager::Get().QueryModule(*InstallModule, Status))
1125       Записывает в PlatformChunkInstallModule значение FModuleManager::LoadModulePtr<IPlatformChunkInstallModule>(*InstallModule)
1126       Если (PlatformChunkInstallModule != nullptr)
1129         Записывает в ChunkInstall значение PlatformChunkInstallModule->GetPlatformChunkInstall()
1132     Иначе
1132       Если (ProviderName == TEXT("IOSChunkInstaller"))
1134         Объявляет — static FIOSChunkInstall Singleton;
1135         Записывает в ChunkInstall значение &Singleton
1137     Записывает в bIniChecked значение true
1139   Если (!ChunkInstall)
1142     Записывает в ChunkInstall значение FGenericPlatformMisc::GetPlatformChunkInstall()
1146 Возвращает ChunkInstall
```

<a id="sym-1194579"></a>

## FIOSPlatformMisc::SupportsForceTouchInput

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1149 · function

```
bool FIOSPlatformMisc::SupportsForceTouchInput()
```

AST с фрагментами · строки 1149–1156

```
1151 Ветка препроцессора — #if WITH_APPLICATION_CORE && !PLATFORM_TVOS && !PLATFORM_VISIONOS
1152   Возвращает [[[IOSAppDelegate GetDelegate].IOSView traitCollection] forceTouchCapability]
1153   Ветка препроцессора — #else
1154     Возвращает false
```

<a id="sym-1194580"></a>

## FIOSPlatformMisc::PrepareMobileHaptics

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1162 · function

```
void FIOSPlatformMisc::PrepareMobileHaptics(EMobileHapticsType Type)
```

AST с фрагментами · строки 1162–1208

```
1165 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { #if !PLATFORM_TVOS && !PLATFORM_VISIONOS if (GFeedbackGenerator != nullptr) { UE_LOGF(LogIOS, Warning, "Multiple haptics were prepared at once! Implement a stack of haptics types, or a wrapper object that is returned, with state"); [GFeedbackGenerator release]; } GHapticsType = Type; switch (GHapticsType) { case EMobileHapticsType::FeedbackSuccess: case EMobileHapticsType::FeedbackWarning: case EMobileHapticsType::FeedbackError: GFeedbackGenerator = [[UINotificationFeedbackGenerator alloc] init]; break; case EMobileHapticsType::SelectionChanged: GFeedbackGenerator = [[UISelectionFeedbackGenerator alloc] init]; break; default: GHapticsType = EMobileHapticsType::ImpactLight; // fall-through, and treat like Impact case EMobileHapticsType::ImpactLight: GFeedbackGenerator = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleLight]; break; case EMobileHapticsType::ImpactMedium: GFeedbackGenerator = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleMedium]; break; case EMobileHapticsType::ImpactHeavy: GFeedbackGenerator = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleHeavy]; break; } // prepare the generator object so Trigger won't delay [GFeedbackGenerator prepare]; #endif // !PLATFORM_TVOS })
```

<a id="sym-1194581"></a>

## FIOSPlatformMisc::TriggerMobileHaptics

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1210 · function

```
void FIOSPlatformMisc::TriggerMobileHaptics()
```

AST с фрагментами · строки 1210–1246

```
1212 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { #if !PLATFORM_TVOS && !PLATFORM_VISIONOS if (GFeedbackGenerator == nullptr) { return; } switch (GHapticsType) { case EMobileHapticsType::FeedbackSuccess: [(UINotificationFeedbackGenerator*)GFeedbackGenerator notificationOccurred:UINotificationFeedbackTypeSuccess]; break; case EMobileHapticsType::FeedbackWarning: [(UINotificationFeedbackGenerator*)GFeedbackGenerator notificationOccurred:UINotificationFeedbackTypeWarning]; break; case EMobileHapticsType::FeedbackError: [(UINotificationFeedbackGenerator*)GFeedbackGenerator notificationOccurred:UINotificationFeedbackTypeError]; break; case EMobileHapticsType::SelectionChanged: [(UISelectionFeedbackGenerator*)GFeedbackGenerator selectionChanged]; break; case EMobileHapticsType::ImpactLight: case EMobileHapticsType::ImpactMedium: case EMobileHapticsType::ImpactHeavy: [(UIImpactFeedbackGenerator*)GFeedbackGenerator impactOccurred]; break; } #endif // !PLATFORM_TVOS })
```

<a id="sym-1194582"></a>

## FIOSPlatformMisc::ReleaseMobileHaptics

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1248 · function

```
void FIOSPlatformMisc::ReleaseMobileHaptics()
```

AST с фрагментами · строки 1248–1262

```
1250 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { #if !PLATFORM_TVOS && !PLATFORM_VISIONOS if (GFeedbackGenerator == nullptr) { return; } [GFeedbackGenerator release]; GFeedbackGenerator = nullptr; #endif // !PLATFORM_TVOS })
```

<a id="sym-1194583"></a>

## FIOSPlatformMisc::ShareURL

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1264 · function

```
void FIOSPlatformMisc::ShareURL(const FString & URL,const FText & Description,int32 LocationHintX,int32 LocationHintY)
```

AST с фрагментами · строки 1264–1308

```
1266 Ветка препроцессора — #if WITH_APPLICATION_CORE
1267   Объявляет — NSString* SharedString = [NSString stringWithFString:Description.ToString()]; NSURL* SharedURL = [NSURL URLWithString:[NSString stringWithFString:URL]];
1270   Объявляет — float ScaleFactor = (float)[IOSAppDelegate GetDelegate].IOSView.contentScaleFactor;
1271   Объявляет — __block CGRect PopoverLocation = CGRectMake(static_cast<float>(LocationHintX)/ScaleFactor, static_cast<float>(LocationHintY)/ScaleFactor, 10, 10);
1273   Вызывает dispatch_async(dispatch_get_main_queue(),^ { NSArray* ObjectsToShare = @[SharedString, SharedURL]; #if !PLATFORM_TVOS // create the share sheet view UIActivityViewController* ActivityVC = [[UIActivityViewController alloc] initWithActivityItems:ObjectsToShare applicationActivities:nil]; [ActivityVC autorelease]; // skip over some things that don't make sense ActivityVC.excludedActivityTypes = @[UIActivityTypePrint, UIActivityTypeAssignToContact, UIActivityTypeSaveToCameraRoll, UIActivityTypePostToFlickr, UIActivityTypePostToVimeo]; if ([[UIDevice currentDevice] userInterfaceIdiom] == UIUserInterfaceIdiomPhone) { [[IOSAppDelegate GetDelegate].IOSController presentViewController:ActivityVC animated:YES completion:nil]; } else { // Present the view controller using the popover style. ActivityVC.modalPresentationStyle = UIModalPresentationPopover; [[IOSAppDelegate GetDelegate].IOSController presentViewController:ActivityVC animated:YES completion:nil]; // Get the popover presentation controller and configure it. UIPopoverPresentationController* PresentationController = [ActivityVC popoverPresentationController]; PresentationController.sourceView = [IOSAppDelegate GetDelegate].IOSView; PresentationController.sourceRect = PopoverLocation; } #endif // !PLATFORM_TVOS })
```

<a id="sym-1194584"></a>

## FIOSPlatformMisc::LoadTextFileFromPlatformPackage

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1311 · function

```
FString FIOSPlatformMisc::LoadTextFileFromPlatformPackage(const FString & RelativePath)
```

AST с фрагментами · строки 1311–1366

```
1313 Объявляет — FString FilePath = FString([[NSBundle mainBundle] bundlePath]) / RelativePath;
1316 Объявляет — int32 File = open(TCHAR_TO_UTF8(*FilePath), O_RDONLY);
1317 Если (File == -1)
1319   Вызывает LowLevelOutputDebugStringf(TEXT("No file found at %s") LINE_TERMINATOR, *FilePath)
1320   Возвращает FString()
1323 Операция — ON_SCOPE_EXIT { close(File); }
1328 Объявляет — struct stat FileInfo;
1329 Записывает в FileInfo.st_size значение -1
1331 Если (fstat(File, &FileInfo))
1333   Вызывает LowLevelOutputDebugStringf(TEXT("Failed to determine file size of %s") LINE_TERMINATOR, *FilePath)
1334   Возвращает FString()
1337 Если (FileInfo.st_size > MAX_int32 - 1)
1339   Вызывает LowLevelOutputDebugStringf(TEXT("File too big %s") LINE_TERMINATOR, *FilePath)
1340   Возвращает FString()
1343 Вызывает LowLevelOutputDebugStringf(TEXT("Found %s file") LINE_TERMINATOR, *RelativePath)
1345 Объявляет — int32 FileSize = static_cast<int32>(FileInfo.st_size);
1346 Объявляет — TArray<char> FileContents;
1347 Вызывает FileContents.AddUninitialized(FileSize + 1)
1348 Записывает в FileContents[FileSize] значение 0
1350 Объявляет — int32 NumRead = read(File, FileContents.GetData(), FileSize);
1351 Если (NumRead != FileSize)
1353   Вызывает LowLevelOutputDebugStringf(TEXT("Failed to read %s") LINE_TERMINATOR, *FilePath)
1354   Возвращает FString()
1358 Объявляет — int32 Last = FileSize - 1;
1359 Цикл с условием — while (FileContents[0] && isspace(FileContents[Last]))
1361   Записывает в FileContents[Last] значение 0
1362   Операция — --Last
1365 Возвращает FString(UTF8_TO_TCHAR(FileContents.GetData()))
```

<a id="sym-1194585"></a>

## FIOSPlatformMisc::FileExistsInPlatformPackage

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1368 · function

```
bool FIOSPlatformMisc::FileExistsInPlatformPackage(const FString & RelativePath)
```

AST с фрагментами · строки 1368–1379

```
1370 Если (!FPathViews::IsRelativePath(RelativePath))
1372   Вызывает UE_LOGF(LogIOS, Warning, "FileExistsInPlatformPackage: expected a relative path, but received %ls", *RelativePath)
1373   Возвращает false
1376 Объявляет — FString FilePath = FString([[NSBundle mainBundle] bundlePath]) / RelativePath;
1378 Возвращает 0 == access(TCHAR_TO_UTF8(*FilePath), F_OK)
```

<a id="sym-1194586"></a>

## FIOSPlatformMisc::EnableVoiceChat

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1381 · function

```
void FIOSPlatformMisc::EnableVoiceChat(bool bEnable)
```

AST с фрагментами · строки 1381–1386

```
1383 Ветка препроцессора — #if WITH_APPLICATION_CORE
1384   Возвращает [[IOSAppDelegate GetDelegate] EnableVoiceChat:bEnable]
```

<a id="sym-1194587"></a>

## FIOSPlatformMisc::IsVoiceChatEnabled

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1388 · function

```
bool FIOSPlatformMisc::IsVoiceChatEnabled()
```

AST с фрагментами · строки 1388–1395

```
1390 Ветка препроцессора — #if WITH_APPLICATION_CORE
1391   Возвращает [[IOSAppDelegate GetDelegate] IsVoiceChatEnabled]
1392   Ветка препроцессора — #else
1393     Возвращает false
```

<a id="sym-1194588"></a>

## FIOSPlatformMisc::HasRecordPermission

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1397 · function

```
bool FIOSPlatformMisc::HasRecordPermission()
```

AST с фрагментами · строки 1397–1404

```
1399 Ветка препроцессора — #if WITH_APPLICATION_CORE
1400   Возвращает [[IOSAppDelegate GetDelegate] HasRecordPermission]
1401   Ветка препроцессора — #else
1402     Возвращает false
```

<a id="sym-1194589"></a>

## FIOSPlatformMisc::GetMicrophonePermissionStatus

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1406 · function

```
FIOSPlatformMisc::EIOSAuthMicrophonePermissionStatus FIOSPlatformMisc::GetMicrophonePermissionStatus()
```

AST с фрагментами · строки 1406–1413

```
1408 Ветка препроцессора — #if WITH_APPLICATION_CORE
1409   Возвращает [[IOSAppDelegate GetDelegate] GetMicrophonePermissionStatus]
1410   Ветка препроцессора — #else
1411     Возвращает EIOSAuthMicrophonePermissionStatus::Unknown
```

<a id="sym-1194590"></a>

## FIOSPlatformMisc::RegisterForRemoteNotifications

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1415 · function

```
void FIOSPlatformMisc::RegisterForRemoteNotifications()
```

AST с фрагментами · строки 1415–1452

```
1417 Ветка препроцессора — #if WITH_APPLICATION_CORE
1418   Если (FApp::IsUnattended())
1420     Завершает вызов без значения
1423   Ветка препроцессора — #if !PLATFORM_TVOS
1424     Вызывает dispatch_async(dispatch_get_main_queue(), ^{ UNUserNotificationCenter *Center = [UNUserNotificationCenter currentNotificationCenter]; [Center requestAuthorizationWithOptions:(UNAuthorizationOptionBadge | UNAuthorizationOptionSound | UNAuthorizationOptionAlert) completionHandler:^(BOOL bGranted, NSError * _Nullable error) { if (error) { UE_LOGF(LogIOS, Log, "Failed to register for notifications."); } else { int IsAllowed = (int32)bGranted; if (bGranted) { dispatch_sync(dispatch_get_main_queue(), ^{ UIApplication* Application = [UIApplication sharedApplication]; [Application registerForRemoteNotifications]; }); } FFunctionGraphTask::CreateAndDispatchWhenReady([IsAllowed]() { FCoreDelegates::ApplicationRegisteredForUserNotificationsDelegate.Broadcast(IsAllowed); }, TStatId(), NULL, ENamedThreads::GameThread); } }]; })
```

<a id="sym-1194591"></a>

## FIOSPlatformMisc::RegisterForRemoteNotifications::__anon2adf08c10202

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1443 · function

```
FIOSPlatformMisc::RegisterForRemoteNotifications::__anon2adf08c10202()
```

Лямбда AST · строки 1443–1445

```
1442 Захват лямбды — [IsAllowed]
1444 Вызывает FCoreDelegates::ApplicationRegisteredForUserNotificationsDelegate.Broadcast(IsAllowed)
```

<a id="sym-1194592"></a>

## FIOSPlatformMisc::IsRegisteredForRemoteNotifications

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1454 · function

```
bool FIOSPlatformMisc::IsRegisteredForRemoteNotifications()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1454–1457

```
1456 Возвращает false
```

<a id="sym-1194593"></a>

## FIOSPlatformMisc::IsAllowedRemoteNotifications

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1459 · function

```
bool FIOSPlatformMisc::IsAllowedRemoteNotifications()
```

AST · строки 1459–1467

```
1461 Ветка препроцессора — #if !PLATFORM_TVOS && NOTIFICATIONS_ENABLED
1462   Вызывает checkf(false, TEXT("For min iOS version >= 10 use FIOSLocalNotificationService::CheckAllowedNotifications."))
1463   Возвращает true
1464   Ветка препроцессора — #else
1465     Возвращает true
```

<a id="sym-1194594"></a>

## FIOSPlatformMisc::UnregisterForRemoteNotifications

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1469 · function

```
void FIOSPlatformMisc::UnregisterForRemoteNotifications()
```

AST · строки 1469–1472

```
1470 Пустое тело функции.
```

<a id="sym-1194595"></a>

## FIOSPlatformMisc::GetNotificationAuthorizationStatus

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1474 · function

```
FIOSPlatformMisc::EIOSAuthNotificationStatus FIOSPlatformMisc::GetNotificationAuthorizationStatus()
```

AST с фрагментами · строки 1474–1511

```
1476 Объявляет — dispatch_semaphore_t Semaphore = dispatch_semaphore_create(0);
1477 Объявляет — static EIOSAuthNotificationStatus CurrentAuthStatus = Unknown;
1478 Вызывает dispatch_async(dispatch_get_global_queue(QOS_CLASS_BACKGROUND, 0), ^{ [[UNUserNotificationCenter currentNotificationCenter] getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings* Settings) { switch (Settings.authorizationStatus) { case UNAuthorizationStatusNotDetermined: CurrentAuthStatus = NotDetermined; break; case UNAuthorizationStatusDenied: CurrentAuthStatus = Denied; break; case UNAuthorizationStatusAuthorized: CurrentAuthStatus = Authorized; break; case UNAuthorizationStatusProvisional: CurrentAuthStatus = Provisional; break; #if !PLATFORM_TVOS case UNAuthorizationStatusEphemeral: CurrentAuthStatus = Ephemeral; break; #endif default: CurrentAuthStatus = Unknown; } dispatch_semaphore_signal(Semaphore); }]; })
1508 Вызывает dispatch_semaphore_wait(Semaphore, dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC))
1509 Вызывает dispatch_release(Semaphore)
1510 Возвращает CurrentAuthStatus
```

<a id="sym-1194596"></a>

## FIOSPlatformMisc::GetPendingActivationProtocol

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1513 · function

```
FString FIOSPlatformMisc::GetPendingActivationProtocol()
```

AST с фрагментами · строки 1513–1521

```
1515 Ветка препроцессора — #if WITH_APPLICATION_CORE
1516   Объявляет — NSString* ActivationProtocol = [[IOSAppDelegate GetDelegate] GetPendingActivationProtocol];
1517   Возвращает FString(ActivationProtocol)
1518   Ветка препроцессора — #else
1519     Возвращает {}
```

<a id="sym-1194597"></a>

## UE::FIOSPlatformMisc::Entitlements::FEntitlementsData::FEntitlementsData

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1549 · prototype

```
UE::FIOSPlatformMisc::Entitlements::FEntitlementsData::FEntitlementsData()
```

Явное объявление · строки 1549–1549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194598"></a>

## UE::FIOSPlatformMisc::Entitlements::FEntitlementsData::FEntitlementsData

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1551 · function

```
UE::FIOSPlatformMisc::Entitlements::FEntitlementsData::FEntitlementsData(void * InData,uint32 InByteSize)
```

AST · строки 1551–1555

```
1552 Инициализирует — : Data(InData) , ByteSize(InByteSize)
1554 Пустое тело функции.
```

<a id="sym-1194599"></a>

## UE::FIOSPlatformMisc::Entitlements::FEntitlementsData::FDeleteByFree::operator ()

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1559 · function

```
void UE::FIOSPlatformMisc::Entitlements::FEntitlementsData::FDeleteByFree::operator ()(void * Ptr) const
```

Передаёт управление free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 1559–1562

```
1561 Вызывает free(Ptr)
```

<a id="sym-1194600"></a>

## UE::FIOSPlatformMisc::Entitlements::TryFindEntitlementsData

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1569 · function

```
FEntitlementsData UE::FIOSPlatformMisc::Entitlements::TryFindEntitlementsData()
```

AST · строки 1569–1667

```
1572 Объявляет — const struct mach_header_64* ExecutableHeader = nullptr;
1573 Объявляет — char* ImageName = nullptr;
1574 Цикл — for (uint32_t i = 0; i < _dyld_image_count() && ExecutableHeader == nullptr; i++)
1576   Объявляет — const struct mach_header_64 *Header = (struct mach_header_64 *)_dyld_get_image_header(i);
1577   Если (Header->filetype == MH_EXECUTE)
1579     Записывает в ImageName значение (char *)_dyld_get_image_name(i)
1580     Записывает в ExecutableHeader значение Header
1584 Если (ExecutableHeader == nullptr)
1586   Возвращает {}
1590 Если (ExecutableHeader->magic != MH_MAGIC_64)
1592   Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Executable is NOT 64bit. Entitlement retrieval not supported.\n"))
1593   Возвращает {}
1595 Объявляет — uintptr_t Cursor = (uintptr_t)ExecutableHeader + sizeof(struct mach_header_64);
1596 Объявляет — const struct linkedit_data_command *SegmentCommand = NULL;
1598 Цикл — for (uint32_t i = 0; i < ExecutableHeader->ncmds; i++, Cursor += SegmentCommand->cmdsize)
1600   Записывает в SegmentCommand значение (struct linkedit_data_command *)Cursor
1602   Выбор ветви — switch (SegmentCommand->cmd)
1604     Ветка LC_CODE_SIGNATURE
1605       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("LC_CODE_SIGNATURE found\n"))
1606       Выходит из ближайшего цикла или switch — break;
1607     Ветка default
1608       Переходит к следующей итерации — continue;
1611   Объявляет — const struct linkedit_data_command *DataCommand = (const struct linkedit_data_command *)SegmentCommand;
1613   Объявляет — FILE* File = fopen(ImageName, "rb");
1614   Если (File == nullptr)
1616     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Could not open binary file\n"))
1617     Возвращает {}
1619   Объявляет — CS_MultiBlob MultiBlob;
1620   Если (fseek(File, UInt64(DataCommand->dataoff), SEEK_SET) != 0)
1622     Вызывает UE_LOGF(LogIOS, Warning, "fseek to code signature data offset failed")
1623     Вызывает fclose(File)
1624     Возвращает {}
1626   Вызывает fread(&MultiBlob, sizeof(CS_MultiBlob), 1, File)
1627   Объявляет — uint32 MultiBlobCount = ntohl(MultiBlob.count);
1628   Объявляет — CS_BlobIndex MultiBlobIndex[MultiBlobCount];
1629   Вызывает fread(&MultiBlobIndex[0], sizeof(CS_BlobIndex) * MultiBlobCount, 1, File)
1631   Если (__builtin_bswap32(MultiBlob.magic) != 0xfade0cc0)
1633     Вызывает fclose(File)
1634     Возвращает {}
1637   Цикл — for (int j = 0; j < MultiBlobCount; j++)
1639     Объявляет — uint32_t CurrentOffset = DataCommand->dataoff;
1640     Объявляет — uint32_t BlobOffset = ntohl(MultiBlobIndex[j].offset);
1641     Объявляет — CS_GenericBlob Blob;
1642     Если (fseek(File, CurrentOffset + BlobOffset, SEEK_SET) != 0)
1644       Вызывает UE_LOGF(LogIOS, Warning, "fseek to blob offset failed")
1645       Вызывает fclose(File)
1646       Возвращает {}
1648     Вызывает fread(&Blob, sizeof(CS_GenericBlob), 1, File)
1650     Если (__builtin_bswap32(Blob.magic) == 0xfade7171)
1653       Объявляет — uint32 DataLength = ntohl(Blob.length) - sizeof(uint32_t) * 2;
1654       Объявляет — char* Data = (char*)malloc(DataLength);
1655       Вызывает fread(&Data[0], sizeof(char) * DataLength, 1, File)
1656       Вызывает fclose(File)
1657       Возвращает FEntitlementsData(Data, DataLength)
1659     Иначе
1661       Переходит к следующей итерации — continue;
1664   Вызывает fclose(File)
1666 Возвращает {}
```

<a id="sym-1194601"></a>

## UE::FIOSPlatformMisc::Entitlements::IsPresentInEmbeddedProvision

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1669 · function

```
bool UE::FIOSPlatformMisc::Entitlements::IsPresentInEmbeddedProvision(const char * EntitlementsToFind)
```

AST с фрагментами · строки 1669–1752

```
1671 Объявляет — NSString* MobileProvisionPath = [[[NSBundle mainBundle] bundlePath] stringByAppendingPathComponent:@"embedded.mobileprovision"];
1673 Объявляет — FILE* File = fopen([MobileProvisionPath cStringUsingEncoding:1],"rb");
1675 Объявляет — size_t EntitlementsLen = strlen(EntitlementsToFind);
1677 Если (File == NULL)
1679   Вызывает UE_LOGF(LogIOS, Warning, "Mobile Provision not found")
1680   Возвращает false
1683 Объявляет — size_t ReadCount;
1684 Объявляет — char Buffer[1025];
1685 Цикл с условием — while(true)
1687   Записывает в ReadCount значение fread(Buffer, 1, 1024, File)
1688   Если (ReadCount <= 0)
1690     Выходит из ближайшего цикла или switch — break;
1692   Цикл — for(size_t i = 0; i < ReadCount; i++)
1694     Если (Buffer[i] == 0)
1696       Записывает в Buffer[i] значение ' '
1700   Записывает в Buffer[ReadCount] значение 0
1701   Объявляет — char* EntitlementsKeyPtr = strstr(Buffer, EntitlementsToFind);
1703   Если (EntitlementsKeyPtr)
1705     Если (fseek(File, -ReadCount + EntitlementsKeyPtr - Buffer, SEEK_CUR) != 0)
1707       Вызывает UE_LOGF(LogIOS, Warning, "fseek to entitlements key position failed")
1708       Вызывает fclose(File)
1709       Возвращает false
1711     Записывает в ReadCount значение fread(Buffer, 1, 1024, File)
1713     Записывает в Buffer[ReadCount] значение 0
1716     Объявляет — char* TruePtr = strstr(Buffer, "true");
1717     Объявляет — char* FalsePtr = strstr(Buffer, "false");
1719     Если (TruePtr == NULL && FalsePtr == NULL)
1721       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Unexpected Behaviour. The entitlement key is found but its value is not set.\n"))
1722       Возвращает false
1724     Если (TruePtr && FalsePtr == NULL)
1726       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Entitlements found in embedded mobile provision file.\n"))
1727       Возвращает true
1729     Если (TruePtr == NULL && FalsePtr)
1731       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Entitlements found but set to false.\n"))
1732       Возвращает false
1734     Возвращает (TruePtr < FalsePtr)
1737   Если (ReadCount < 1024)
1739     Выходит из ближайшего цикла или switch — break;
1743   Если (fseek(File, -EntitlementsLen, SEEK_CUR) != 0)
1745     Вызывает UE_LOGF(LogIOS, Warning, "fseek for entitlements rewind failed")
1746     Вызывает fclose(File)
1747     Возвращает false
1750 Вызывает fclose(File)
1751 Возвращает false
```

<a id="sym-1194602"></a>

## UE::FIOSPlatformMisc::Entitlements::StripWhitespaceInline

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1754 · function

```
uint32 UE::FIOSPlatformMisc::Entitlements::StripWhitespaceInline(ANSICHAR * Data,uint32 Length)
```

AST · строки 1754–1775

```
1756 Вызывает check(Data)
1758 Объявляет — ANSICHAR* Write = Data;
1759 Объявляет — const ANSICHAR* Read = Data;
1760 Объявляет — const ANSICHAR* ReadEnd = Read + Length;
1762 Цикл с условием — while (Read != ReadEnd)
1764   Если (!TChar<ANSICHAR>::IsWhitespace(*Read))
1766     Записывает в *Write++ значение *Read
1768   Операция — ++Read
1771 Вызывает check(Read >= Write)
1772 Объявляет — uint32 NewLength = Length - (Read - Write);
1774 Возвращает NewLength
```

<a id="sym-1194603"></a>

## UE::FIOSPlatformMisc::Entitlements::IsPresentInCodeSignature

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1777 · function

```
bool UE::FIOSPlatformMisc::Entitlements::IsPresentInCodeSignature(const char * EntitlementToCheck)
```

AST · строки 1777–1807

```
1779 Вызывает check(EntitlementToCheck)
1781 Объявляет — FEntitlementsData RawEntitlements = TryFindEntitlementsData();
1783 Объявляет — bool bFound = false;
1785 Если (RawEntitlements.Data)
1787   Объявляет — ANSICHAR* Data = reinterpret_cast<ANSICHAR*>(RawEntitlements.Data.Get());
1788   Объявляет — uint32 Length = StripWhitespaceInline(Data, RawEntitlements.ByteSize);
1790   Операция — static_assert(sizeof(ANSICHAR) == sizeof(UTF8CHAR));
1791   Объявляет — FUtf8StringView Entitlements = FUtf8StringView(reinterpret_cast<UTF8CHAR*>(Data), Length);
1793   Объявляет — const FUtf8StringView Needle = EntitlementToCheck;
1794   Объявляет — const int32 Index = Entitlements.Find(Needle);
1795   Если (Index != INDEX_NONE)
1797     Вызывает Entitlements.RemovePrefix(Index + Needle.Len())
1798     Записывает в bFound значение Entitlements.StartsWith("</key><true/>")
1801 Иначе
1803   Вызывает UE_LOGF(LogIOS, Log, "No Entitlements found")
1806 Возвращает bFound
```

<a id="sym-1194604"></a>

## FIOSPlatformMisc::IsEntitlementEnabled

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1811 · function

```
bool FIOSPlatformMisc::IsEntitlementEnabled(const char * EntitlementToCheck)
```

AST · строки 1811–1824

```
1813 Вызывает check(EntitlementToCheck)
1815 Объявляет — bool bFound = UE::FIOSPlatformMisc::Entitlements::IsPresentInCodeSignature(EntitlementToCheck);
1817 Если (!bFound)
1819   Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Entitlements not found in binary Mach-O header. Looking at the embedded mobile provision file.\n"))
1820   Возвращает UE::FIOSPlatformMisc::Entitlements::IsPresentInEmbeddedProvision(EntitlementToCheck)
1823 Возвращает true
```

<a id="sym-1194605"></a>

## FIOSPlatformMisc::GetValidTargetPlatforms

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1826 · function

```
void FIOSPlatformMisc::GetValidTargetPlatforms(TArray<FString> & TargetPlatformNames)
```

AST · строки 1826–1836

```
1829 Ветка препроцессора — #if PLATFORM_TVOS
1830   Вызывает TargetPlatformNames.Add(TEXT("TVOS"))
1831   Ветка препроцессора — #elif PLATFORM_VISIONOS
1832     Вызывает TargetPlatformNames.Add(TEXT("VISIONOS"))
1833     Ветка препроцессора — #else
1834       Вызывает TargetPlatformNames.Add(FIOSPlatformProperties::PlatformName())
```

<a id="sym-1194606"></a>

## FIOSPlatformMisc::GetCPUVendor

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1838 · function

```
FString FIOSPlatformMisc::GetCPUVendor()
```

Возвращает результат TEXT с аргументами "Apple". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1838–1841

```
1840 Возвращает TEXT("Apple")
```

<a id="sym-1194607"></a>

## FIOSPlatformMisc::GetCPUBrand

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1843 · function

```
FString FIOSPlatformMisc::GetCPUBrand()
```

Возвращает результат GetIOSDeviceIDString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1843–1846

```
1845 Возвращает GetIOSDeviceIDString()
```

<a id="sym-1194608"></a>

## FIOSPlatformMisc::GetOSVersions

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1848 · function

```
void FIOSPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

AST с фрагментами · строки 1848–1860

```
1850 Ветка препроцессора — #if PLATFORM_TVOS
1851   Записывает в out_OSVersionLabel значение TEXT("TVOS")
1852   Ветка препроцессора — #elif PLATFORM_VISIONOS
1853     Записывает в out_OSVersionLabel значение TEXT("VisionOS")
1854     Ветка препроцессора — #else
1855       Записывает в out_OSVersionLabel значение TEXT("IOS")
1857 Объявляет — NSOperatingSystemVersion IOSVersion;
1858 Обновляет IOSVersion операцией = [[NSProcessInfo processInfo] operatingSystemVersion]; с out_OSSubVersionLabel = FString::Printf(TEXT("%ld.%ld.%ld"), IOSVersion.majorVersion, IOSVersion.minorVersion, IOSVersion.patchVersion)
```

<a id="sym-1194609"></a>

## FIOSPlatformMisc::IOSVersionCompare

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1862 · function

```
int32 FIOSPlatformMisc::IOSVersionCompare(uint8 Major,uint8 Minor,uint8 Revision)
```

AST с фрагментами · строки 1862–1882

```
1864 Объявляет — NSOperatingSystemVersion IOSVersion;
1865 Операция — IOSVersion
1866 Объявляет — uint8 TargetValues[3] = { Major, Minor, Revision };
1867 Объявляет — NSInteger ComponentValues[3] = { IOSVersion.majorVersion, IOSVersion.minorVersion, IOSVersion.patchVersion };
1869 Цикл — for (uint32 i = 0; i < 3; i++)
1871   Если (ComponentValues[i] < TargetValues[i])
1873     Возвращает -1
1875   Иначе
1875     Если (ComponentValues[i] > TargetValues[i])
1877       Возвращает 1
1881 Возвращает 0
```

<a id="sym-1194610"></a>

## FIOSPlatformMisc::GetProjectVersion

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1884 · function

```
FString FIOSPlatformMisc::GetProjectVersion()
```

AST с фрагментами · строки 1884–1889

```
1886 Объявляет — NSDictionary* infoDictionary = [[NSBundle mainBundle] infoDictionary];
1887 Объявляет — FString localVersionString = FString(infoDictionary[@"CFBundleShortVersionString"]);
1888 Возвращает localVersionString
```

<a id="sym-1194611"></a>

## FIOSPlatformMisc::GetBuildNumber

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1891 · function

```
FString FIOSPlatformMisc::GetBuildNumber()
```

AST с фрагментами · строки 1891–1896

```
1893 Объявляет — NSDictionary* infoDictionary = [[NSBundle mainBundle]infoDictionary];
1894 Объявляет — FString BuildString = FString(infoDictionary[@"CFBundleVersion"]);
1895 Возвращает BuildString
```

<a id="sym-1194612"></a>

## FIOSPlatformMisc::IsBackgroundAppRefreshAvailable

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1898 · function

```
bool FIOSPlatformMisc::IsBackgroundAppRefreshAvailable()
```

AST с фрагментами · строки 1898–1901

```
1900 Возвращает (UIBackgroundRefreshStatusAvailable == [[UIApplication sharedApplication] backgroundRefreshStatus])
```

<a id="sym-1194613"></a>

## FIOSPlatformMisc::OpenAppNotificationSettings

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1903 · function

```
void FIOSPlatformMisc::OpenAppNotificationSettings()
```

AST с фрагментами · строки 1903–1910

```
1905 Вызывает dispatch_async(dispatch_get_main_queue(), ^{ NSURL * SettingsUrl = [[NSURL alloc]initWithString:UIApplicationOpenNotificationSettingsURLString]; [[UIApplication sharedApplication]openURL:SettingsUrl options:@{} completionHandler:nil]; [SettingsUrl release]; })
```

<a id="sym-1194614"></a>

## FIOSPlatformMisc::OpenAppCustomSettings

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1912 · function

```
void FIOSPlatformMisc::OpenAppCustomSettings()
```

AST с фрагментами · строки 1912–1919

```
1914 Вызывает dispatch_async(dispatch_get_main_queue(), ^{ NSURL * SettingsUrl = [[NSURL alloc]initWithString:UIApplicationOpenSettingsURLString]; [[UIApplication sharedApplication]openURL:SettingsUrl options:@{} completionHandler:nil]; [SettingsUrl release]; })
```

<a id="sym-1194615"></a>

## FIOSPlatformMisc::RequestDeviceCheckToken

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1921 · function

```
bool FIOSPlatformMisc::RequestDeviceCheckToken(TFunction<void (const TArray<uint8> &)> QuerySucceededFunc,TFunction<void (const FString &,const FString &)> QueryFailedFunc)
```

AST с фрагментами · строки 1921–1954

```
1923 Объявляет — DCDevice* DeviceCheckDevice = [DCDevice currentDevice];
1924 Если ([DeviceCheckDevice isSupported]) { [DeviceCheckDevice generateTokenWithCompletionHandler : ^ (NSData * _Nullable token, NSError * _Nullable error) { bool bSuccess = (error == NULL); if (bSuccess) { TArray<uint8> DeviceToken((uint8*)[token bytes], [token length]); QuerySucceededFunc(DeviceToken); } else { FString ErrorDescription([error localizedDescription]); NSDate* currentDate = [[[NSDate alloc] init] autorelease]; NSTimeZone* timeZone = [NSTimeZone defaultTimeZone]; NSDateFormatter* dateFormatter = [[[NSDateFormatter alloc] init] autorelease]; [dateFormatter setTimeZone:timeZone]; [dateFormatter setDateFormat:@"yyyy-mm-dd'T'HH:mm:ss.SSS'Z'"]; FString localDateString([dateFormatter stringFromDate:currentDate]); QueryFailedFunc(ErrorDescription, localDateString); } }]; return true; }
1953   Возвращает false
```

<a id="sym-1194616"></a>

## DefaultCrashHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1959 · function

```
void DefaultCrashHandler(FIOSCrashContext const & Context)
```

AST · строки 1959–1976

```
1961 Вызывает Context.ReportCrash()
1962 Если (GLog)
1964   Вызывает GLog->Panic()
1966 Если (GWarn)
1968   Вызывает GWarn->Flush()
1970 Если (GError)
1972   Вызывает GError->Flush()
1973   Вызывает GError->HandleError()
1975 Возвращает Context.GenerateCrashInfo()
```

<a id="sym-1194617"></a>

## PlatformCrashHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 1980 · function

```
void PlatformCrashHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 1980–2001

```
1983 Вызывает check(FIOSApplicationInfo::CrashMalloc)
1984 Вызывает FIOSApplicationInfo::CrashMalloc->Enable(&TempCrashContext, FPlatformTLS::GetCurrentThreadId())
1986 Объявляет — FIOSCrashContext CrashContext(ECrashContextType::Crash, TEXT("Caught signal"));
1987 Вызывает CrashContext.InitFromSignal(Signal, Info, Context)
1990 Вызывает FIOSApplicationInfo::CrashMalloc->SetContext(&CrashContext)
1992 Если (GCrashHandlerPointer)
1994   Вызывает GCrashHandlerPointer(CrashContext)
1996 Иначе
1999   Вызывает DefaultCrashHandler(CrashContext)
```

<a id="sym-1194618"></a>

## PLCrashReporterHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2003 · function

```
void PLCrashReporterHandler(siginfo_t * Info,ucontext_t * Uap,void * Context)
```

AST · строки 2003–2006

```
2005 Вызывает PlatformCrashHandler((int32)Info->si_signo, Info, Uap)
```

<a id="sym-1194619"></a>

## GracefulTerminationHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2009 · function

```
void GracefulTerminationHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 2009–2033

```
2012 Если (GLog)
2014   Вызывает GLog->Panic()
2016 Если (GWarn)
2018   Вызывает GWarn->Flush()
2020 Если (GError)
2022   Вызывает GError->Flush()
2025 Если (!IsEngineExitRequested())
2027   Вызывает RequestEngineExit(TEXT("iOS GracefulTerminationHandler"))
2029 Иначе
2031   Вызывает _Exit(0)
```

<a id="sym-1194620"></a>

## GetPredefinedConfigRuleVars

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2035 · function

```
TMap<FString,FString> GetPredefinedConfigRuleVars()
```

AST с фрагментами · строки 2035–2090

```
2037 Объявляет — TMap<FString, FString> PredefinedConfigRuleVars;
2038 Объявляет — const FPlatformMemoryConstants& MemConstants = FPlatformMemory::GetConstants();
2039 Объявляет — uint64 PhysMemBytes = [NSProcessInfo processInfo].physicalMemory;
2040 Объявляет — int32 totalMemoryMB = (int32)(MemConstants.TotalPhysical / 1024 / 1024);
2041 Объявляет — int32 totalMemoryGB = (int32)(MemConstants.TotalPhysicalGB);
2043 Объявляет — FString CpuVendor = FIOSPlatformMisc::GetCPUVendor();
2044 Объявляет — FString CPUBrand = FIOSPlatformMisc::GetCPUBrand();
2045 Объявляет — FString ProjectVersion = FIOSPlatformMisc::GetProjectVersion();
2046 Объявляет — FString BuildNumber = FIOSPlatformMisc::GetBuildNumber();
2047 Объявляет — FString OSVersionLabel,OSSubVersionLabel;
2048 Вызывает FIOSPlatformMisc::GetOSVersions(OSVersionLabel,OSSubVersionLabel)
2050 Вызывает PredefinedConfigRuleVars.Add(FString("SRC_OSVersion"), OSSubVersionLabel)
2051 Вызывает PredefinedConfigRuleVars.Add(FString("SRC_OSLanguage"), *FString([[NSLocale preferredLanguages] objectAtIndex:0]))
2053 Вызывает PredefinedConfigRuleVars.Add(FString("SRC_GPUFamily"), CpuVendor)
2054 Вызывает PredefinedConfigRuleVars.Add(FString("SRC_DeviceMake"), CpuVendor)
2055 Вызывает PredefinedConfigRuleVars.Add(FString("SRC_DeviceModel"), CPUBrand)
2056 Вызывает PredefinedConfigRuleVars.Add(FString("SRC_TotalPhysicalGB"), FString::FromInt(totalMemoryGB))
2057 Вызывает PredefinedConfigRuleVars.Add(FString("memory"), FString::FromInt(totalMemoryMB))
2059 Вызывает PredefinedConfigRuleVars.Add(FString("versionCode"), BuildNumber)
2060 Вызывает PredefinedConfigRuleVars.Add(FString("versionName"), ProjectVersion)
2062 Вызывает PredefinedConfigRuleVars.Add(FString("processorCount"), FString::FromInt(FIOSPlatformMisc::NumberOfCores()))
2063 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
2064   Объявляет — id<MTLDevice> DefaultMetalDevice = MTLCreateSystemDefaultDevice();
2065   Если (DefaultMetalDevice)
2067     Объявляет — FString GpuName([DefaultMetalDevice name]);
2068     Вызывает PredefinedConfigRuleVars.Add(FString("SRC_GPUFamily"), GpuName)
2069     Объявляет — MTLGPUFamily Families[] = { MTLGPUFamilyApple1, MTLGPUFamilyApple2, MTLGPUFamilyApple3, MTLGPUFamilyApple4, MTLGPUFamilyApple5, MTLGPUFamilyApple6, MTLGPUFamilyApple7, MTLGPUFamilyApple8, MTLGPUFamilyApple9 };
2081     Цикл — for(int i = 0; i< UE_ARRAY_COUNT(Families); i++)
2083       Объявляет — FString SupportsGPUFamily = FString::FromInt([DefaultMetalDevice supportsFamily:Families[i]]);
2084       Вызывает PredefinedConfigRuleVars.Add(FString::Format(TEXT("SRC_SupportsGPUFamily{0}"), {i+1}), SupportsGPUFamily)
2087   Фрагмент с неоднозначным синтаксисом — [DefaultMetalDevice release]
2087   Операция — ;
2089 Возвращает PredefinedConfigRuleVars
```

<a id="sym-1194621"></a>

## FIOSPlatformMisc::GetConfigRuleVars

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2092 · function

```
const TMap<FString,FString> & FIOSPlatformMisc::GetConfigRuleVars()
```

Границы Ctags · строки 2092–2100

```
2094 Ветка препроцессора — #if WITH_APPLICATION_CORE
2095   Возвращает FIOSConfigRules::GetConfigRulesMap()
2096   Ветка препроцессора — #else
2097     Объявляет — static TMap<FString, FString> Map;
2098     Возвращает Map
```

<a id="sym-1194622"></a>

## FIOSPlatformMisc::PlatformPreInit

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2102 · function

```
void FIOSPlatformMisc::PlatformPreInit()
```

AST · строки 2102–2114

```
2104 Вызывает FGenericPlatformMisc::PlatformPreInit()
2106 Вызывает GIOSAppInfo.Init()
2109 Вызывает signal(SIGPIPE, SIG_IGN)
2111 Ветка препроцессора — #if WITH_APPLICATION_CORE
2112   Вызывает FIOSConfigRules::Init(GetPredefinedConfigRuleVars())
```

<a id="sym-1194623"></a>

## MakeStoredValueKeyName

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2117 · function

```
NSString * MakeStoredValueKeyName(const FString & SectionName,const FString & KeyName)
```

AST с фрагментами · строки 2117–2120

```
2119 Возвращает [NSString stringWithFString:(SectionName + "/" + KeyName)]
```

<a id="sym-1194624"></a>

## FIOSPlatformMisc::SetStoredValue

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2122 · function

```
bool FIOSPlatformMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

AST с фрагментами · строки 2122–2133

```
2124 Объявляет — NSUserDefaults* UserSettings = [NSUserDefaults standardUserDefaults]; // convert input to an NSString NSString* StoredValue = [NSString stringWithFString:InValue]; // store it [UserSettings setObject:StoredValue forKey:MakeStoredValueKeyName(InSectionName, InKeyName)];
2132 Возвращает true
```

<a id="sym-1194625"></a>

## FIOSPlatformMisc::GetStoredValue

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2135 · function

```
bool FIOSPlatformMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

AST с фрагментами · строки 2135–2150

```
2137 Объявляет — NSUserDefaults* UserSettings = [NSUserDefaults standardUserDefaults]; // get the stored NSString NSString* StoredValue = [UserSettings objectForKey:MakeStoredValueKeyName(InSectionName, InKeyName)];
2143 Если (StoredValue != nil)
2145   Записывает в OutValue значение StoredValue
2146   Возвращает true
2149 Возвращает false
```

<a id="sym-1194626"></a>

## FIOSPlatformMisc::DeleteStoredValue

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2152 · function

```
bool FIOSPlatformMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

AST с фрагментами · строки 2152–2160

```
2154 Объявляет — NSUserDefaults* UserSettings = [NSUserDefaults standardUserDefaults]; // Remove it [UserSettings removeObjectForKey:MakeStoredValueKeyName(InSectionName, InKeyName)];
2159 Возвращает true
```

<a id="sym-1194627"></a>

## FIOSPlatformMisc::DeleteStoredSection

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2162 · function

```
bool FIOSPlatformMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

AST с фрагментами · строки 2162–2179

```
2164 Объявляет — bool bRemoved = false;
2165 Объявляет — NSUserDefaults* UserSettings = [NSUserDefaults standardUserDefaults]; NSDictionary<NSString*,id>* KeyValues = [UserSettings dictionaryRepresentation]; NSString* SectionName = [NSString stringWithFString:InSectionName];
2169 Перебор — for (id Key in KeyValues) { if ([Key hasPrefix:SectionName])
2173   Фрагмент с неоднозначным синтаксисом — [UserSettings removeObjectForKey:Key]
2173   Операция — ;
2174   Записывает в bRemoved значение true
```

<a id="sym-1194628"></a>

## FIOSPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2181 · function

```
void FIOSPlatformMisc::SetGracefulTerminationHandler()
```

AST · строки 2181–2191

```
2183 Объявляет — struct sigaction Action;
2184 Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
2185 Записывает в Action.sa_sigaction значение GracefulTerminationHandler
2186 Вызывает sigemptyset(&Action.sa_mask)
2187 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
2188 Вызывает sigaction(SIGINT, &Action, NULL)
2189 Вызывает sigaction(SIGTERM, &Action, NULL)
2190 Вызывает sigaction(SIGHUP, &Action, NULL)
```

<a id="sym-1194629"></a>

## FIOSPlatformMisc::SetCrashHandler

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2193 · function

```
void FIOSPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

AST с фрагментами · строки 2193–2242

```
2195 Операция — SCOPED_AUTORELEASE_POOL
2197 Записывает в GCrashHandlerPointer значение CrashHandler
2199 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
2200   Если (!FIOSApplicationInfo::CrashReporter && !FIOSApplicationInfo::CrashMalloc)
2203     Записывает в FIOSApplicationInfo::CrashMalloc значение new FIOSMallocCrashHandler(4*1024*1024)
2205     Объявляет — PLCrashReporterConfig* Config = [[[PLCrashReporterConfig alloc] initWithSignalHandlerType: PLCrashReporterSignalHandlerTypeBSD symbolicationStrategy: PLCrashReporterSymbolicationStrategyNone crashReportFolder: FIOSApplicationInfo::TemporaryCrashReportFolder().GetNSString()
2205     Операция — crashReportName: FIOSApplicationInfo::TemporaryCrashReportName().GetNSString()] autorelease];
2206     Операция — FIOSApplicationInfo::CrashReporter
2208     Объявляет — PLCrashReporterCallbacks CrashReportCallback = { .version = 0, .context = nullptr, .handleSignal = PLCrashReporterHandler };
2214     Фрагмент с неоднозначным синтаксисом — [FIOSApplicationInfo::CrashReporter setCrashCallbacks: &CrashReportCallback]
2214     Операция — ;
2216     Объявляет — NSError* Error = nil;
2217     Если ([FIOSApplicationInfo::CrashReporter enableCrashReporterAndReturnError: &Error]) { /* no-op */ }
2221       Операция — else { UE_LOGF(LogIOS, Log, "Failed to enable PLCrashReporter: %ls", *FString([Error localizedDescription]))
2224     Вызывает UE_LOGF(LogIOS, Log, "Falling back to native signal handlers")
2226     Объявляет — struct sigaction Action;
2227     Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
2228     Записывает в Action.sa_sigaction значение PlatformCrashHandler
2229     Вызывает sigemptyset(&Action.sa_mask)
2230     Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
2231     Вызывает sigaction(SIGQUIT, &Action, NULL)
2232     Вызывает sigaction(SIGILL, &Action, NULL)
2233     Вызывает sigaction(SIGEMT, &Action, NULL)
2234     Вызывает sigaction(SIGFPE, &Action, NULL)
2235     Вызывает sigaction(SIGBUS, &Action, NULL)
2236     Вызывает sigaction(SIGSEGV, &Action, NULL)
2237     Вызывает sigaction(SIGSYS, &Action, NULL)
2238     Вызывает sigaction(SIGABRT, &Action, NULL)
2240   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1194630"></a>

## FIOSPlatformMisc::HasSeparateChannelForDebugOutput

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2244 · function

```
bool FIOSPlatformMisc::HasSeparateChannelForDebugOutput()
```

AST · строки 2244–2253

```
2246 Ветка препроцессора — #if UE_BUILD_SHIPPING && !ENABLE_PGO_PROFILE
2247   Возвращает false
2248   Ветка препроцессора — #else
2251     Возвращает true
```

<a id="sym-1194631"></a>

## FIOSPlatformMisc::RequestExit

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2255 · function

```
void FIOSPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite)
```

AST с фрагментами · строки 2255–2277

```
2257 Ветка препроцессора — #if ENABLE_PGO_PROFILE
2258   Если (!GIsCriticalError)
2261     Объявляет — extern void PGO_WriteFile();
2262     Вызывает PGO_WriteFile()
2266 Если (Force)
2268   Вызывает FApplePlatformMisc::RequestExit(Force, CallSite)
2270 Иначе
2273   Ветка препроцессора — #if WITH_APPLICATION_CORE
2274     Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] ForceExit]
2274     Операция — ;
```

<a id="sym-1194632"></a>

## FIOSPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2279 · function

```
void FIOSPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite)
```

AST с фрагментами · строки 2279–2296

```
2281 Если (Force)
2283   Вызывает FApplePlatformMisc::RequestExit(Force, CallSite)
2285 Иначе
2288   Вызывает UE_LOGF(LogIOS, Warning, "FIOSPlatformMisc::RequestExitWithStatus(%i, %d, %ls) - return code will be ignored by the generic implementation.", Force, ReturnCode, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
2292   Ветка препроцессора — #if WITH_APPLICATION_CORE
2293     Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] ForceExit]
2293     Операция — ;
```

<a id="sym-1194633"></a>

## FIOSPlatformMisc::GetMaxRefreshRate

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2298 · function

```
int32 FIOSPlatformMisc::GetMaxRefreshRate()
```

AST с фрагментами · строки 2298–2305

```
2300 Ветка препроцессора — #if PLATFORM_VISIONOS
2301   Возвращает 60
2302   Ветка препроцессора — #else
2303     Возвращает [UIScreen mainScreen].maximumFramesPerSecond
```

<a id="sym-1194634"></a>

## FIOSPlatformMisc::GPUAssert

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2307 · function

```
void FIOSPlatformMisc::GPUAssert()
```

Передаёт управление UE_FORCE_CRASH_AT_OFFSET с аргументами 13. Сам вызов записан как отдельная инструкция.

AST · строки 2307–2312

```
2311 Вызывает UE_FORCE_CRASH_AT_OFFSET(13)
```

<a id="sym-1194635"></a>

## FIOSPlatformMisc::MetalAssert

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2314 · function

```
void FIOSPlatformMisc::MetalAssert()
```

Передаёт управление UE_FORCE_CRASH_AT_OFFSET с аргументами 7. Сам вызов записан как отдельная инструкция.

AST · строки 2314–2319

```
2318 Вызывает UE_FORCE_CRASH_AT_OFFSET(7)
```

<a id="sym-1194636"></a>

## FCPUFeatures::FCPUFeatures

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2329 · function

```
FCPUFeatures::FCPUFeatures()
```

AST · строки 2329–2339

```
2331 Объявляет — int32 Value = 0;
2332 Объявляет — size_t Size = sizeof(Value);
2334 Если (sysctlbyname("hw.optional.armv8_crc32", &Value, &Size, nullptr, 0) == 0)
2336   Записывает в bHasCrc значение Value != 0
```

<a id="sym-1194637"></a>

## DetectCPUFeatures

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2342 · function

```
FCPUFeatures DetectCPUFeatures()
```

AST · строки 2342–2346

```
2344 Объявляет — static FCPUFeatures Features;
2345 Возвращает Features
```

<a id="sym-1194638"></a>

## FIOSPlatformMisc::CPUHasHwCrcSupport

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2348 · function

```
bool FIOSPlatformMisc::CPUHasHwCrcSupport()
```

AST · строки 2348–2351

```
2350 Возвращает DetectCPUFeatures().bHasCrc
```

<a id="sym-1194639"></a>

## FIOSPlatformMisc::CPUHasHwAesSupport

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2353 · function

```
bool FIOSPlatformMisc::CPUHasHwAesSupport()
```

AST · строки 2353–2356

```
2355 Возвращает DetectCPUFeatures().bHasAes
```

<a id="sym-1194640"></a>

## FIOSPlatformMisc::GetDiscardableCacheDir

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2358 · function

```
FString FIOSPlatformMisc::GetDiscardableCacheDir()
```

AST с фрагментами · строки 2358–2362

```
2360 Объявляет — FString CachesDirectory = FString([NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
2361 Возвращает CachesDirectory
```

<a id="sym-1194641"></a>

## FIOSPlatformMisc::IsConsoleOpen

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2365 · function

```
bool FIOSPlatformMisc::IsConsoleOpen()
```

AST · строки 2365–2368

```
2367 Возвращает GDebugConsoleOpen
```

<a id="sym-1194642"></a>

## ReportEnsure

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2374 · function

```
void ReportEnsure(const TCHAR * ErrorMessage,int NumStackFramesToIgnore)
```

AST · строки 2374–2403

```
2377 Вызывает EnsureLock.Lock()
2379 Если ( bReentranceGuard )
2381   Вызывает EnsureLock.Unlock()
2382   Завершает вызов без значения
2385 Записывает в bReentranceGuard значение true
2387 Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
2388   Если (FIOSApplicationInfo::CrashReporter != nil)
2390     Объявляет — siginfo_t Signal;
2391     Записывает в Signal.si_signo значение SIGTRAP
2392     Записывает в Signal.si_code значение TRAP_TRACE
2393     Записывает в Signal.si_addr значение __builtin_return_address(0)
2395     Объявляет — FIOSCrashContext EnsureContext(ECrashContextType::Ensure, ErrorMessage);
2396     Вызывает EnsureContext.InitFromSignal(SIGTRAP, &Signal, nullptr)
2397     Вызывает EnsureContext.GenerateEnsureInfo()
2401 Записывает в bReentranceGuard значение false
2402 Вызывает EnsureLock.Unlock()
```

<a id="sym-1194643"></a>

## FIOSCrashContext::CreateCrashFolder

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2405 · function

```
FString FIOSCrashContext::CreateCrashFolder() const
```

AST · строки 2405–2421

```
2408 Объявляет — char CrashInfoFolder[PATH_MAX] = {};
2409 Вызывает FCStringAnsi::Strncpy(CrashInfoFolder, GIOSAppInfo.CrashReportPath, PATH_MAX)
2410 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, "/CrashReport-UE-")
2411 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, GIOSAppInfo.AppNameUTF8)
2412 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, "-pid-")
2413 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(getpid(), 10))
2414 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, "-")
2415 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.A, 16))
2416 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.B, 16))
2417 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.C, 16))
2418 Вызывает FCStringAnsi::StrncatTruncateDest(CrashInfoFolder, PATH_MAX, ItoANSI(GIOSAppInfo.RunUUID.D, 16))
2420 Возвращает FString(ANSI_TO_TCHAR(CrashInfoFolder))
```

<a id="sym-1194644"></a>

## FIOSExec::FIOSExec

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2427 · function

```
FIOSExec::FIOSExec()
```

AST · строки 2427–2431

```
2428 Инициализирует — : FSelfRegisteringExec()
2429 Пустое тело функции.
```

<a id="sym-1194645"></a>

## FIOSExec::Exec

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2433 · function

```
bool FIOSExec::Exec(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2433–2454

```
2435 Если (FParse::Command(&Cmd, TEXT("IOS")))
2438   Если (FParse::Command(&Cmd, TEXT("OverrideCL")))
2440     Возвращает FPlatformMisc::SetStoredValue(TEXT(""), TEXT("IOSCommandLine"), TEXT("ReplacementCL"), Cmd)
2442   Иначе
2442     Если (FParse::Command(&Cmd, TEXT("AppendCL")))
2444       Возвращает FPlatformMisc::SetStoredValue(TEXT(""), TEXT("IOSCommandLine"), TEXT("AppendCL"), Cmd)
2446     Иначе
2446       Если (FParse::Command(&Cmd, TEXT("ClearAllCL")))
2448         Возвращает FPlatformMisc::DeleteStoredValue(TEXT(""), TEXT("IOSCommandLine"), TEXT("ReplacementCL")) && FPlatformMisc::DeleteStoredValue(TEXT(""), TEXT("IOSCommandLine"), TEXT("AppendCL"))
2453 Возвращает false
```

<a id="sym-1194646"></a>

## FIOSPlatformMisc::GetVirtualKeyboardInputHeight

Source/Runtime/Core/Private/IOS/IOSPlatformMisc.cpp, строка 2457 · function

```
float FIOSPlatformMisc::GetVirtualKeyboardInputHeight()
```

Возвращает результат GIOSVirtualKeyboardInputFieldHeight.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2457–2460

```
2459 Возвращает GIOSVirtualKeyboardInputFieldHeight.load(std::memory_order_relaxed)
```

<a id="sym-1194647"></a>

## FIOSPlatformOutputDevices::GetLog

Source/Runtime/Core/Private/IOS/IOSPlatformOutputDevices.cpp, строка 9 · function

```
class:FOutputDevice * FIOSPlatformOutputDevices::GetLog()
```

AST · строки 9–13

```
11 Объявляет — static FIOSOutputDeviceFile Singleton(nullptr, false);
12 Возвращает &Singleton
```

<a id="sym-1194648"></a>

## FIOSOutputDeviceFile::FIOSOutputDeviceFile

Source/Runtime/Core/Private/IOS/IOSPlatformOutputDevices.cpp, строка 21 · function

```
FIOSOutputDeviceFile::FIOSOutputDeviceFile(const TCHAR * InFilename,bool bDisableBackup,bool bAppendIfExists)
```

AST · строки 21–24

```
22 Инициализирует — : FOutputDeviceFile(InFilename, bDisableBackup, bAppendIfExists)
23 Пустое тело функции.
```

<a id="sym-1194649"></a>

## FIOSOutputDeviceFile::Serialize

Source/Runtime/Core/Private/IOS/IOSPlatformOutputDevices.cpp, строка 27 · function

```
void FIOSOutputDeviceFile::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 27–37

```
30 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
31 Объявляет — bool bPrevCreatePublicFiles = (&PlatformFile)->DoesCreatePublicFiles();
32 Вызывает (&PlatformFile)->SetCreatePublicFiles(true)
34 Вызывает FOutputDeviceFile::Serialize(Data, Verbosity, Category, Time)
36 Вызывает (&PlatformFile)->SetCreatePublicFiles(bPrevCreatePublicFiles)
```

<a id="sym-1194650"></a>

## __llvm_profile_reset_counters

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 12 · prototype

```
void __llvm_profile_reset_counters(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1188.md#sym-1187878) · [строка 40](symbols-1195.md#sym-1194655)

<a id="sym-1194651"></a>

## __llvm_profile_write_file

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 13 · prototype

```
int __llvm_profile_write_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1194652"></a>

## __llvm_profile_set_filename

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 14 · prototype

```
void __llvm_profile_set_filename(char *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1188.md#sym-1187879) · [строка 51](symbols-1195.md#sym-1194656)

<a id="sym-1194653"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPGO,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1194654"></a>

## PGO_GetOutputDirectory

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 19 · function

```
FString PGO_GetOutputDirectory()
```

AST · строки 19–33

```
21 Объявляет — FString PGOOutputDirectory;
22 Если (FParse::Value(FCommandLine::Get(), TEXT("pgoprofileoutput="), PGOOutputDirectory))
24   Возвращает PGOOutputDirectory
27 Объявляет — FString DefaultPGODir = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir());
28 Записывает в DefaultPGODir значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*DefaultPGODir)
29 Вызывает IFileManager::Get().MakeDirectory(*DefaultPGODir, true)
31 Вызывает UE_LOG(LogPGO, Warning, TEXT("No PGO output destination path specifed, defaulting to %s"), *DefaultPGODir)
32 Возвращает DefaultPGODir
```

<a id="sym-1194655"></a>

## PGO_ResetCounters

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 35 · function

```
void PGO_ResetCounters()
```

AST · строки 35–41

```
39 Вызывает UE_LOG(LogPGO, Log, TEXT("Resetting PGO counters."))
40 Вызывает __llvm_profile_reset_counters()
```

<a id="sym-1194656"></a>

## PGO_WriteFile

Source/Runtime/Core/Private/IOS/IOSPlatformPGO.cpp, строка 43 · function

```
void PGO_WriteFile()
```

AST · строки 43–65

```
45 Объявляет — static const FString OutputDirectory = PGO_GetOutputDirectory();
46 Объявляет — FString OutputFileName = FPaths::Combine(OutputDirectory, FString::Printf(TEXT("%d.profraw"), ++PGOFileCounter));
48 Вызывает UE_LOG(LogPGO, Log, TEXT("Writing out PGO results file: \"%s\"."), *OutputFileName)
49 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Writing out PGO results file: \"%s\""), *OutputFileName)
51 Вызывает __llvm_profile_set_filename(TCHAR_TO_ANSI(*OutputFileName))
53 Если (__llvm_profile_write_file() != 0)
55   Вызывает UE_LOG(LogPGO, Error, TEXT("Failed to write PGO output file."))
57 Иначе
59   Вызывает UE_LOG(LogPGO, Log, TEXT("PGO results file written successfully."))
64 Вызывает PGO_ResetCounters()
```

<a id="sym-1194657"></a>

## FIOSPlatformProcess::ComputerName

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 30 · function

```
const TCHAR * FIOSPlatformProcess::ComputerName()
```

AST · строки 30–41

```
32 Объявляет — static TCHAR Result[256]=TEXT("");
34 Если ( !Result[0] )
36   Объявляет — ANSICHAR AnsiResult[UE_ARRAY_COUNT(Result)];
37   Вызывает gethostname(AnsiResult, UE_ARRAY_COUNT(Result))
38   Вызывает FCString::Strcpy(Result, ANSI_TO_TCHAR(AnsiResult))
40 Возвращает Result
```

<a id="sym-1194658"></a>

## FIOSPlatformProcess::BaseDir

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 43 · function

```
const TCHAR * FIOSPlatformProcess::BaseDir()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает TEXT("")
```

<a id="sym-1194659"></a>

## FIOSPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 48 · function

```
FRunnableThread * FIOSPlatformProcess::CreateRunnableThread()
```

AST · строки 48–51

```
50 Возвращает new FRunnableThreadApple()
```

<a id="sym-1194660"></a>

## FIOSPlatformProcess::LaunchURL

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 53 · function

```
void FIOSPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

AST с фрагментами · строки 53–88

```
55 Вызывает UE_LOGF(LogIOS, Log, "LaunchURL %ls %ls", URL, Parms?Parms:TEXT("") )
57 Если (FCoreDelegates::ShouldLaunchUrl.IsBound() && !FCoreDelegates::ShouldLaunchUrl.Execute(URL))
59   Если (Error)
61     Записывает в *Error значение TEXT("LaunchURL cancelled by delegate")
63   Завершает вызов без значения
66 Объявляет — FString SchemeName;
67 Объявляет — bool bHasSchemeName = FParse::SchemeNameFromURI(URL, SchemeName);
69 Объявляет — NSString* CFUrl = (NSString*)FPlatformString::TCHARToCFString( URL );
70 Если (!bHasSchemeName)
72   Обновляет CFUrl операцией = [@ с "http://"
74 Фрагмент с неоднозначным синтаксисом — [[UIApplication sharedApplication] openURL: [NSURL URLWithString: CFUrl] options:@
74 Операция — completionHandler: ^(BOOL Success) { if (!Success) { UE_LOGF(LogIOS, Warning, "LaunchURL of %ls was NOT successful", URL); } }
84 Если (Error != nullptr)
86   Записывает в *Error значение TEXT("")
```

<a id="sym-1194661"></a>

## FIOSPlatformProcess::LaunchSyncURL

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 99 · function

```
void FIOSPlatformProcess::LaunchSyncURL(const TCHAR * URL,const TCHAR * Parms,float Timeout,FString * Error)
```

AST с фрагментами · строки 99–151

```
101 Вызывает UE_LOGF(LogIOS, Log, "LauncSynchURL %ls %ls", URL, Parms?Parms:TEXT("") )
103 Если (FCoreDelegates::ShouldLaunchUrl.IsBound() && !FCoreDelegates::ShouldLaunchUrl.Execute(URL))
105   Если (Error)
107     Записывает в *Error значение TEXT("LauncSynchURL cancelled by delegate")
109   Завершает вызов без значения
112 Если (Timeout <= 0)
114   Если (Error)
116     Записывает в *Error значение TEXT("LauncSynchURL invalid Timeout specified")
118   Завершает вызов без значения
121 Объявляет — dispatch_semaphore_t Semaphore = dispatch_semaphore_create(0);
122 Объявляет — __block BOOL Result;
123 Объявляет — FString SchemeName;
124 Объявляет — bool bHasSchemeName = FParse::SchemeNameFromURI(URL, SchemeName);
126 Объявляет — NSString* CFUrl = (NSString*)FPlatformString::TCHARToCFString( URL );
127 Если (!bHasSchemeName)
129   Обновляет CFUrl операцией = [@ с "http://"
131 Фрагмент с неоднозначным синтаксисом — [[UIApplication sharedApplication] openURL: [NSURL URLWithString: CFUrl] options:@
131 Операция — completionHandler: ^(BOOL Success) { Result = Success
135 Вызывает dispatch_semaphore_signal(Semaphore)
```

<a id="sym-1194662"></a>

## FIOSPlatformProcess::CanLaunchURL

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 153 · function

```
bool FIOSPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

AST с фрагментами · строки 153–158

```
155 Объявляет — NSString* CFUrl = (NSString*)FPlatformString::TCHARToCFString(URL);
156 Объявляет — bool Result = [[UIApplication sharedApplication] canOpenURL:[NSURL URLWithString: CFUrl]];
157 Возвращает Result
```

<a id="sym-1194663"></a>

## FIOSPlatformProcess::GetGameBundleId

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 160 · function

```
FString FIOSPlatformProcess::GetGameBundleId()
```

Возвращает результат FString с аргументами [[NSBundle mainBundle] bundleIdentifier]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 160–163

```
162 Возвращает FString([[NSBundle mainBundle] bundleIdentifier])
```

<a id="sym-1194664"></a>

## FIOSPlatformProcess::SetupThread

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 166 · function

```
void FIOSPlatformProcess::SetupThread(const int Priority)
```

AST · строки 166–179

```
168 Объявляет — struct sched_param Sched;
169 Вызывает FMemory::Memzero(&Sched, sizeof(struct sched_param))
172 Объявляет — int32 CurrentPolicy = SCHED_RR;
173 Вызывает pthread_getschedparam(pthread_self(), &CurrentPolicy, &Sched)
176 Объявляет — int32 Policy = SCHED_FIFO;
177 Записывает в Sched.sched_priority значение Priority
178 Вызывает pthread_setschedparam(pthread_self(), Policy, &Sched)
```

<a id="sym-1194665"></a>

## FIOSPlatformProcess::SetupGameThread

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 181 · function

```
void FIOSPlatformProcess::SetupGameThread()
```

Передаёт управление SetupThread с аргументами GAME_THREAD_PRIORITY. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает SetupThread(GAME_THREAD_PRIORITY)
```

<a id="sym-1194666"></a>

## FIOSPlatformProcess::SetupRenderThread

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 186 · function

```
void FIOSPlatformProcess::SetupRenderThread()
```

Передаёт управление SetupThread с аргументами RENDER_THREAD_PRIORITY. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает SetupThread(RENDER_THREAD_PRIORITY)
```

<a id="sym-1194667"></a>

## FIOSPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 191 · function

```
void FIOSPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

AST · строки 191–203

```
193 Если (FPlatformMisc::NumberOfCores() > 1)
195   Объявляет — thread_affinity_policy AP;
196   Записывает в AP.affinity_tag значение AffinityMask
197   Вызывает thread_policy_set(pthread_mach_thread_np(pthread_self()), THREAD_AFFINITY_POLICY, (integer_t*)&AP, THREAD_AFFINITY_POLICY_COUNT)
199 Иначе
201   Вызывает FGenericPlatformProcess::SetThreadAffinityMask(AffinityMask)
```

<a id="sym-1194668"></a>

## FIOSPlatformProcess::ExecutablePath

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 205 · function

```
const TCHAR * FIOSPlatformProcess::ExecutablePath()
```

AST с фрагментами · строки 205–215

```
207 Объявляет — static TCHAR Result[512]=TEXT("");
208 Если ( !Result[0] )
210   Операция — SCOPED_AUTORELEASE_POOL
211   Объявляет — NSString *NSExeName = [[NSBundle mainBundle] executablePath]; FPlatformString::CFStringToTCHAR( ( CFStringRef )NSExeName, Result );
214 Возвращает Result
```

<a id="sym-1194669"></a>

## FIOSPlatformProcess::ExecutableName

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 217 · function

```
const TCHAR * FIOSPlatformProcess::ExecutableName(bool bRemoveExtension)
```

AST с фрагментами · строки 217–226

```
219 Объявляет — static TCHAR Result[512] = TEXT("");
220 Если (!Result[0])
222   Объявляет — NSString *NSExeName = [[[NSBundle mainBundle] executablePath] lastPathComponent]; FPlatformString::CFStringToTCHAR((CFStringRef)NSExeName, Result);
225 Возвращает Result
```

<a id="sym-1194670"></a>

## FIOSPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 228 · function

```
FString FIOSPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

AST с фрагментами · строки 228–252

```
230 Операция — SCOPED_AUTORELEASE_POOL
232 Объявляет — FString PlatformName = "IOS";
233 Объявляет — FString ExecutableName = AppName;
234 Если (BuildConfiguration != EBuildConfiguration::Development && BuildConfiguration != EBuildConfiguration::DebugGame)
236   Обновляет ExecutableName операцией += с FString::Printf(TEXT("-%s-%s"), *PlatformName, LexToString(BuildConfiguration))
239 Объявляет — NSURL* CurrentBundleURL = [[NSBundle mainBundle] bundleURL]; NSString* CurrentBundleName = [[CurrentBundleURL lastPathComponent] stringByDeletingPathExtension];
241 Если (FString(CurrentBundleName) == ExecutableName)
243   Объявляет — CFStringRef FilePath = CFURLCopyFileSystemPath((CFURLRef)CurrentBundleURL, kCFURLPOSIXPathStyle);
244   Объявляет — FString ExecutablePath = FString::Printf(TEXT("%s/%s"), *FString((NSString*)FilePath), *ExecutableName);
245   Вызывает CFRelease(FilePath)
246   Возвращает ExecutablePath
248 Иначе
250   Возвращает FString()
```

<a id="sym-1194671"></a>

## FIOSPlatformAffinity::GetMainGameMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 254 · function

```
const uint64 FIOSPlatformAffinity::GetMainGameMask()
```

Возвращает результат MAKEAFFINITYMASK1 с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает MAKEAFFINITYMASK1(0)
```

<a id="sym-1194672"></a>

## FIOSPlatformAffinity::GetRenderingThreadMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 259 · function

```
const uint64 FIOSPlatformAffinity::GetRenderingThreadMask()
```

AST · строки 259–277

```
261 Объявляет — static int Mask = 0;
262 Если (Mask == 0)
264   Выбор ветви — switch (FPlatformMisc::NumberOfCores())
266     Ветка 2
267     Ветка 3
268       Записывает в Mask значение MAKEAFFINITYMASK1(1)
269       Выходит из ближайшего цикла или switch — break;
270     Ветка default
271       Записывает в Mask значение FGenericPlatformAffinity::GetRenderingThreadMask()
272       Выходит из ближайшего цикла или switch — break;
276 Возвращает Mask
```

<a id="sym-1194673"></a>

## FIOSPlatformAffinity::GetRTHeartBeatMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 279 · function

```
const uint64 FIOSPlatformAffinity::GetRTHeartBeatMask()
```

AST · строки 279–297

```
281 Объявляет — static int Mask = 0;
282 Если (Mask == 0)
284   Выбор ветви — switch (FPlatformMisc::NumberOfCores())
286     Ветка 2
287     Ветка 3
288       Записывает в Mask значение MAKEAFFINITYMASK1(0)
289       Выходит из ближайшего цикла или switch — break;
290     Ветка default
291       Записывает в Mask значение FGenericPlatformAffinity::GetRTHeartBeatMask()
292       Выходит из ближайшего цикла или switch — break;
296 Возвращает Mask
```

<a id="sym-1194674"></a>

## FIOSPlatformAffinity::GetPoolThreadMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 299 · function

```
const uint64 FIOSPlatformAffinity::GetPoolThreadMask()
```

AST · строки 299–319

```
301 Объявляет — static int Mask = 0;
302 Если (Mask == 0)
304   Выбор ветви — switch (FPlatformMisc::NumberOfCores())
306     Ветка 2
307       Записывает в Mask значение MAKEAFFINITYMASK1(1)
308       Выходит из ближайшего цикла или switch — break;
309     Ветка 3
310       Записывает в Mask значение MAKEAFFINITYMASK1(2)
311       Выходит из ближайшего цикла или switch — break;
312     Ветка default
313       Записывает в Mask значение FGenericPlatformAffinity::GetPoolThreadMask()
314       Выходит из ближайшего цикла или switch — break;
318 Возвращает Mask
```

<a id="sym-1194675"></a>

## FIOSPlatformAffinity::GetTaskGraphThreadMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 321 · function

```
const uint64 FIOSPlatformAffinity::GetTaskGraphThreadMask()
```

AST · строки 321–341

```
323 Объявляет — static int Mask = 0;
324 Если (Mask == 0)
326   Выбор ветви — switch (FPlatformMisc::NumberOfCores())
328     Ветка 2
329       Записывает в Mask значение MAKEAFFINITYMASK1(1)
330       Выходит из ближайшего цикла или switch — break;
331     Ветка 3
332       Записывает в Mask значение MAKEAFFINITYMASK1(2)
333       Выходит из ближайшего цикла или switch — break;
334     Ветка default
335       Записывает в Mask значение FGenericPlatformAffinity::GetTaskGraphThreadMask()
336       Выходит из ближайшего цикла или switch — break;
340 Возвращает Mask
```

<a id="sym-1194676"></a>

## FIOSPlatformAffinity::GetNoAffinityMask

Source/Runtime/Core/Private/IOS/IOSPlatformProcess.cpp, строка 343 · function

```
const uint64 FIOSPlatformAffinity::GetNoAffinityMask()
```

AST · строки 343–361

```
345 Объявляет — static int Mask = 0;
346 Если (Mask == 0)
348   Выбор ветви — switch (FPlatformMisc::NumberOfCores())
350     Ветка 2
351     Ветка 3
352       Записывает в Mask значение (1 << FPlatformMisc::NumberOfCores()) - 1
353       Выходит из ближайшего цикла или switch — break;
354     Ветка default
355       Записывает в Mask значение FGenericPlatformAffinity::GetNoAffinityMask()
356       Выходит из ближайшего цикла или switch — break;
360 Возвращает Mask
```

<a id="sym-1194677"></a>

## FInstrumentationSafeWinAllocator::Alloc

Source/Runtime/Core/Private/Instrumentation/Containers.cpp, строка 9 · function

```
void * FInstrumentationSafeWinAllocator::Alloc(size_t Size)
```

Возвращает результат VirtualAlloc с аргументами NULL, Size, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает VirtualAlloc(NULL, Size, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE)
```

<a id="sym-1194678"></a>

## FInstrumentationSafeWinAllocator::Free

Source/Runtime/Core/Private/Instrumentation/Containers.cpp, строка 14 · function

```
void FInstrumentationSafeWinAllocator::Free(void * Data)
```

Передаёт управление VirtualFree с аргументами Data, 0, MEM_RELEASE. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает VirtualFree(Data, 0, MEM_RELEASE)
```

<a id="sym-1194679"></a>

## GetPageSize

Source/Runtime/Core/Private/Instrumentation/Containers.cpp, строка 19 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES size_t GetPageSize()
```

AST · строки 19–29

```
21 Объявляет — static size_t PageSize = 0;
22 Если (PageSize == 0)
24   Объявляет — SYSTEM_INFO si;
25   Вызывает GetSystemInfo(&si)
26   Записывает в PageSize значение si.dwPageSize
28 Возвращает PageSize
```

<a id="sym-1194680"></a>

## FInstrumentationSafeWinAllocator::AllocWithGuards

Source/Runtime/Core/Private/Instrumentation/Containers.cpp, строка 31 · function

```
void * FInstrumentationSafeWinAllocator::AllocWithGuards(size_t Size)
```

AST · строки 31–40

```
33 Объявляет — size_t PageSize = GetPageSize();
34 Объявляет — size_t RequestedSize = Align(Size, PageSize);
37 Объявляет — size_t TotalSize = PageSize * 2 + Align(Size, PageSize);
38 Объявляет — void* BaseAddress = VirtualAlloc(NULL, TotalSize, MEM_RESERVE, PAGE_NOACCESS);
39 Возвращает VirtualAlloc((void*)((UPTRINT)BaseAddress + PageSize), RequestedSize, MEM_COMMIT, PAGE_READWRITE)
```

<a id="sym-1194681"></a>

## FInstrumentationSafeWinAllocator::FreeWithGuards

Source/Runtime/Core/Private/Instrumentation/Containers.cpp, строка 42 · function

```
void FInstrumentationSafeWinAllocator::FreeWithGuards(void * Data)
```

AST · строки 42–45

```
44 Вызывает VirtualFree((void*)((UPTRINT)Data - GetPageSize()), 0, MEM_RELEASE)
```

<a id="sym-1194682"></a>

## FInstrumentationSafeWinAllocator::Realloc

Source/Runtime/Core/Private/Instrumentation/Containers.cpp, строка 47 · function

```
void * FInstrumentationSafeWinAllocator::Realloc(void * Data,size_t Size,size_t PreviousSize)
```

AST · строки 47–68

```
49 Если (Data == nullptr)
51   Возвращает Alloc(Size)
54 Если (Size == 0)
56   Вызывает Free(Data)
57   Возвращает nullptr
60 Объявляет — uint8* NewMem = (uint8*)Alloc(Size);
61 Если (NewMem)
63   Вызывает memcpy(NewMem, Data, PreviousSize)
64   Вызывает Free(Data)
67 Возвращает NewMem
```

<a id="sym-1194683"></a>

## FCamelCaseBreakIterator::FCamelCaseBreakIterator

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 8 · function

```
FCamelCaseBreakIterator::FCamelCaseBreakIterator()
```

AST · строки 8–12

```
9 Инициализирует — : CurrentPosition(0)
11 Вызывает BreakPoints.Add(0)
```

<a id="sym-1194684"></a>

## FCamelCaseBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 14 · function

```
void FCamelCaseBreakIterator::SetString(FString && InString)
```

AST · строки 14–20

```
16 Записывает в InternalString значение MoveTemp(InString)
17 Записывает в String значение InternalString
18 Вызывает UpdateBreakPointsArray()
19 Вызывает ResetToBeginning()
```

<a id="sym-1194685"></a>

## FCamelCaseBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 22 · function

```
void FCamelCaseBreakIterator::SetStringRef(FStringView InString)
```

AST · строки 22–28

```
24 Вызывает InternalString.Reset()
25 Записывает в String значение InString
26 Вызывает UpdateBreakPointsArray()
27 Вызывает ResetToBeginning()
```

<a id="sym-1194686"></a>

## FCamelCaseBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 30 · function

```
int32 FCamelCaseBreakIterator::GetCurrentPosition() const
```

AST · строки 30–33

```
32 Возвращает CurrentPosition
```

<a id="sym-1194687"></a>

## FCamelCaseBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 35 · function

```
int32 FCamelCaseBreakIterator::ResetToBeginning()
```

AST · строки 35–38

```
37 Возвращает CurrentPosition = 0
```

<a id="sym-1194688"></a>

## FCamelCaseBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 40 · function

```
int32 FCamelCaseBreakIterator::ResetToEnd()
```

AST · строки 40–43

```
42 Возвращает CurrentPosition = String.Len()
```

<a id="sym-1194689"></a>

## FCamelCaseBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 45 · function

```
int32 FCamelCaseBreakIterator::MoveToPrevious()
```

Возвращает результат MoveToCandidateBefore с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает MoveToCandidateBefore(CurrentPosition)
```

<a id="sym-1194690"></a>

## FCamelCaseBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 50 · function

```
int32 FCamelCaseBreakIterator::MoveToNext()
```

Возвращает результат MoveToCandidateAfter с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает MoveToCandidateAfter(CurrentPosition)
```

<a id="sym-1194691"></a>

## FCamelCaseBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 55 · function

```
int32 FCamelCaseBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

AST · строки 55–70

```
57 Записывает в CurrentPosition значение InIndex
59 Цикл — for(int32 BreakPointIndex = BreakPoints.Num() - 1; BreakPointIndex >= 0; --BreakPointIndex)
61   Объявляет — const int32 BreakPoint = BreakPoints[BreakPointIndex];
62   Если (BreakPoint < InIndex)
64     Записывает в CurrentPosition значение BreakPoint
65     Выходит из ближайшего цикла или switch — break;
69 Возвращает (CurrentPosition >= InIndex) ? INDEX_NONE : CurrentPosition
```

<a id="sym-1194692"></a>

## FCamelCaseBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 72 · function

```
int32 FCamelCaseBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

AST · строки 72–87

```
74 Записывает в CurrentPosition значение InIndex
76 Цикл — for(int32 BreakPointIndex = 0; BreakPointIndex < BreakPoints.Num(); ++BreakPointIndex)
78   Объявляет — const int32 BreakPoint = BreakPoints[BreakPointIndex];
79   Если (BreakPoint > InIndex)
81     Записывает в CurrentPosition значение BreakPoint
82     Выходит из ближайшего цикла или switch — break;
86 Возвращает (CurrentPosition <= InIndex) ? INDEX_NONE : CurrentPosition
```

<a id="sym-1194693"></a>

## FCamelCaseBreakIterator::UpdateBreakPointsArray

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 89 · function

```
void FCamelCaseBreakIterator::UpdateBreakPointsArray()
```

AST · строки 89–94

```
91 Объявляет — FTokensArray Tokens;
92 Вызывает TokenizeString(Tokens)
93 Вызывает PopulateBreakPointsArray(Tokens)
```

<a id="sym-1194694"></a>

## FCamelCaseBreakIterator::PopulateBreakPointsArray

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 96 · function

```
void FCamelCaseBreakIterator::PopulateBreakPointsArray(const FTokensArray & InTokens)
```

AST · строки 96–157

```
98 Вызывает BreakPoints.Empty(InTokens.Num())
103 Вызывает BreakPoints.Add(0)
105 Объявляет — auto AddBreakPoint = [this](int32 StrIndex) { if (StrIndex > BreakPoints.Last()) { BreakPoints.Add(StrIndex); } };
113 Объявляет — ETokenType TokenRunType = ETokenType::Other;
114 Цикл — for(int32 TokenIndex = 0; TokenIndex < InTokens.Num(); ++TokenIndex)
116   Объявляет — const FToken& Token = InTokens[TokenIndex];
119   Если (Token.TokenType == ETokenType::Null)
121     Вызывает AddBreakPoint(Token.StrIndex)
122     Выходит из ближайшего цикла или switch — break;
127   Если (TokenRunType == ETokenType::Digit || TokenRunType == ETokenType::Uppercase || TokenRunType == ETokenType::Lowercase)
129     Если ((Token.TokenType == ETokenType::Digit) != (TokenRunType == ETokenType::Digit))
131       Записывает в TokenRunType значение Token.TokenType
136   Если (TokenRunType != Token.TokenType)
139     Объявляет — const int32 BreakTokenIndex = TokenIndex - ((TokenRunType == ETokenType::Uppercase && Token.TokenType == ETokenType::Lowercase) ? 1 : 0);
140     Если (BreakTokenIndex > 0)
142       Вызывает AddBreakPoint(InTokens[BreakTokenIndex].StrIndex)
147   Если (Token.TokenType == ETokenType::Other)
149     Вызывает AddBreakPoint(Token.StrIndex)
152   Записывает в TokenRunType значение Token.TokenType
156 Вызывает check(BreakPoints.Num())
```

<a id="sym-1194695"></a>

## FCamelCaseBreakIterator::PopulateBreakPointsArray::__anonf8ab271d0102

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.cpp, строка 106 · function

```
FCamelCaseBreakIterator::PopulateBreakPointsArray::__anonf8ab271d0102(int32 StrIndex)
```

Лямбда AST · строки 106–111

```
105 Захват лямбды — [this]
107 Если (StrIndex > BreakPoints.Last())
109   Вызывает BreakPoints.Add(StrIndex)
```

<a id="sym-1194696"></a>

## FCamelCaseBreakIterator::FCamelCaseBreakIterator

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 20 · prototype

```
FCamelCaseBreakIterator::FCamelCaseBreakIterator()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194683)

<a id="sym-1194697"></a>

## FCamelCaseBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 22 · prototype

```
void FCamelCaseBreakIterator::SetString(FString && InString)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194684)

<a id="sym-1194698"></a>

## FCamelCaseBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 23 · prototype

```
void FCamelCaseBreakIterator::SetStringRef(FStringView InString)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194685)

<a id="sym-1194699"></a>

## FCamelCaseBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 25 · prototype

```
int32 FCamelCaseBreakIterator::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194686)

<a id="sym-1194700"></a>

## FCamelCaseBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 27 · prototype

```
int32 FCamelCaseBreakIterator::ResetToBeginning()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194687)

<a id="sym-1194701"></a>

## FCamelCaseBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 28 · prototype

```
int32 FCamelCaseBreakIterator::ResetToEnd()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194688)

<a id="sym-1194702"></a>

## FCamelCaseBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 30 · prototype

```
int32 FCamelCaseBreakIterator::MoveToPrevious()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194689)

<a id="sym-1194703"></a>

## FCamelCaseBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 31 · prototype

```
int32 FCamelCaseBreakIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194690)

<a id="sym-1194704"></a>

## FCamelCaseBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 32 · prototype

```
int32 FCamelCaseBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194691)

<a id="sym-1194705"></a>

## FCamelCaseBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 33 · prototype

```
int32 FCamelCaseBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194692)

<a id="sym-1194706"></a>

## FCamelCaseBreakIterator::FToken::FToken

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 47 · function

```
FCamelCaseBreakIterator::FToken::FToken(const ETokenType InTokenType,const int32 InStrIndex)
```

AST · строки 47–51

```
48 Инициализирует — : TokenType(InTokenType) , StrIndex(InStrIndex)
50 Пустое тело функции.
```

<a id="sym-1194707"></a>

## FCamelCaseBreakIterator::TokenizeString

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 58 · prototype

```
void FCamelCaseBreakIterator::TokenizeString(FTokensArray & OutTokens)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194708"></a>

## FCamelCaseBreakIterator::UpdateBreakPointsArray

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 61 · prototype

```
void FCamelCaseBreakIterator::UpdateBreakPointsArray()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194693)

<a id="sym-1194709"></a>

## FCamelCaseBreakIterator::PopulateBreakPointsArray

Source/Runtime/Core/Private/Internationalization/CamelCaseBreakIterator.h, строка 62 · prototype

```
void FCamelCaseBreakIterator::PopulateBreakPointsArray(const FTokensArray & InTokens)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194694)

<a id="sym-1194710"></a>

## ApplyCultureDisplayNameSubstitutes

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 14 · function

```
void ApplyCultureDisplayNameSubstitutes(TArrayView<const FString> InPrioritizedCultureNames,FString & InOutDisplayName)
```

AST · строки 14–87

```
16 Операция — struct FDisplayNameSubstitute { FString Culture; FString OldString; FString NewString; }
23 Объявляет — static TArray<FDisplayNameSubstitute> CultureDisplayNameSubstitutes;
27 Объявляет — static bool bHasInitializedCultureDisplayNameSubstitutes = false;
28 Если (!bHasInitializedCultureDisplayNameSubstitutes && GConfig && GConfig->IsReadyForUse())
30   Записывает в bHasInitializedCultureDisplayNameSubstitutes значение true
32   Объявляет — TArray<FString> CultureDisplayNameSubstitutesStrArray;
34   Объявляет — const bool ShouldLoadEditor = GIsEditor;
35   Объявляет — const bool ShouldLoadGame = FApp::IsGame();
37   Вызывает GConfig->GetArray(TEXT("Internationalization"), TEXT("CultureDisplayNameSubstitutes"), CultureDisplayNameSubstitutesStrArray, GEngineIni)
39   Если (ShouldLoadEditor)
41     Объявляет — TArray<FString> EditorArray;
42     Вызывает GConfig->GetArray(TEXT("Internationalization"), TEXT("CultureDisplayNameSubstitutes"), EditorArray, GEditorIni)
43     Вызывает CultureDisplayNameSubstitutesStrArray.Append(MoveTemp(EditorArray))
46   Если (ShouldLoadGame)
48     Объявляет — TArray<FString> GameArray;
49     Вызывает GConfig->GetArray(TEXT("Internationalization"), TEXT("CultureDisplayNameSubstitutes"), GameArray, GGameIni)
50     Вызывает CultureDisplayNameSubstitutesStrArray.Append(MoveTemp(GameArray))
55   Вызывает CultureDisplayNameSubstitutes.Reserve(CultureDisplayNameSubstitutesStrArray.Num())
56   Перебор — for (const FString& CultureDisplayNameSubstituteStr : CultureDisplayNameSubstitutesStrArray)
58     Объявляет — TArray<FString> DisplayFragments;
59     Вызывает CultureDisplayNameSubstituteStr.ParseIntoArray(DisplayFragments, TEXT(";"))
61     Если (DisplayFragments.Num() == 2)
63       Вызывает CultureDisplayNameSubstitutes.Add(FDisplayNameSubstitute{ FString(), MoveTemp(DisplayFragments[0]), MoveTemp(DisplayFragments[1]) })
65     Иначе
65       Если (DisplayFragments.Num() == 3)
67         Вызывает CultureDisplayNameSubstitutes.Add(FDisplayNameSubstitute{ MoveTemp(DisplayFragments[0]), MoveTemp(DisplayFragments[1]), MoveTemp(DisplayFragments[2]) })
72   Вызывает CultureDisplayNameSubstitutes.StableSort([](const FDisplayNameSubstitute& InOne, const FDisplayNameSubstitute& InTwo) { return InOne.Culture.Len() > InTwo.Culture.Len(); })
79 Перебор — for (const FDisplayNameSubstitute& CultureDisplayNameSubstitute : CultureDisplayNameSubstitutes)
81   Объявляет — const bool bValidForCulture = CultureDisplayNameSubstitute.Culture.IsEmpty() || InPrioritizedCultureNames.Contains(CultureDisplayNameSubstitute.Culture);
82   Если (bValidForCulture)
84     Вызывает InOutDisplayName.ReplaceInline(*CultureDisplayNameSubstitute.OldString, *CultureDisplayNameSubstitute.NewString, ESearchCase::CaseSensitive)
```

<a id="sym-1194711"></a>

## ApplyCultureDisplayNameSubstitutes::__anon23382f940102

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 73 · function

```
ApplyCultureDisplayNameSubstitutes::__anon23382f940102(const FDisplayNameSubstitute& InOne, const FDisplayNameSubstitute& InTwo)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает InOne.Culture.Len() > InTwo.Culture.Len()
```

<a id="sym-1194712"></a>

## FCulture::Create

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 89 · function

```
FCultureRef FCulture::Create(TUniquePtr<FCultureImplementation> && InImplementation)
```

AST · строки 89–93

```
91 Вызывает check(InImplementation.IsValid())
92 Возвращает MakeShareable(new FCulture(MoveTemp(InImplementation)))
```

<a id="sym-1194713"></a>

## FCulture::FCulture

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 95 · function

```
FCulture::FCulture(TUniquePtr<FCultureImplementation> && InImplementation)
```

AST · строки 95–110

```
96 Инициализирует — : Implementation(MoveTemp(InImplementation)) , CachedName(Implementation->GetName()) , CachedVerseIdentifier(FCulture::CultureNameToVerseIdentifier(CachedName)) , CachedUnrealLegacyThreeLetterISOLanguageName(Implementation->GetUnrealLegacyThreeLetterISOLanguageName()) , CachedThreeLetterISOLanguageName(Implementation->GetThreeLetterISOLanguageName()) , CachedTwoLetterISOLanguageName(Implementation->GetTwoLetterISOLanguageName()) , CachedRegion(Implementation->GetRegion()) , CachedScript(Implementation->GetScript()) , CachedVariant(Implementation->GetVariant()) , CachedIsRightToLeft(Implementation->IsRightToLeft())
107 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCulture::FCulture)
109 Вызывает RefreshCultureDisplayNames(TArray<FString>())
```

<a id="sym-1194714"></a>

## FCulture::~FCulture

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 112 · function

```
FCulture::~FCulture()
```

AST · строки 112–115

```
113 Пустое тело функции.
```

<a id="sym-1194715"></a>

## FCulture::GetDisplayName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 117 · function

```
const FString & FCulture::GetDisplayName() const
```

Границы Ctags · строки 117–120

```
119 Возвращает CachedDisplayName
```

<a id="sym-1194716"></a>

## FCulture::GetEnglishName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 122 · function

```
const FString & FCulture::GetEnglishName() const
```

Границы Ctags · строки 122–125

```
124 Возвращает CachedEnglishName
```

<a id="sym-1194717"></a>

## FCulture::GetKeyboardLayoutId

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 127 · function

```
int FCulture::GetKeyboardLayoutId() const
```

Возвращает результат Implementation->GetKeyboardLayoutId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Implementation->GetKeyboardLayoutId()
```

<a id="sym-1194718"></a>

## FCulture::GetLCID

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 132 · function

```
int FCulture::GetLCID() const
```

Возвращает результат Implementation->GetLCID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Implementation->GetLCID()
```

<a id="sym-1194719"></a>

## FCulture::GetPrioritizedParentCultureNames

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 137 · function

```
TArray<FString> FCulture::GetPrioritizedParentCultureNames() const
```

AST · строки 137–140

```
139 Возвращает GetPrioritizedParentCultureNames(GetTwoLetterISOLanguageName(), GetScript(), GetRegion())
```

<a id="sym-1194720"></a>

## FCulture::GetPrioritizedParentCultureNames

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 142 · function

```
TArray<FString> FCulture::GetPrioritizedParentCultureNames(const FString & LanguageCode,const FString & ScriptCode,const FString & RegionCode)
```

AST · строки 142–164

```
144 Объявляет — TArray<FString> LocaleTagCombinations;
146 Если (!ScriptCode.IsEmpty() && !RegionCode.IsEmpty())
148   Вызывает LocaleTagCombinations.Add(CreateCultureName(LanguageCode, ScriptCode, RegionCode))
151 Если (!RegionCode.IsEmpty())
153   Вызывает LocaleTagCombinations.Add(CreateCultureName(LanguageCode, FString(), RegionCode))
156 Если (!ScriptCode.IsEmpty())
158   Вызывает LocaleTagCombinations.Add(CreateCultureName(LanguageCode, ScriptCode, FString()))
161 Вызывает LocaleTagCombinations.Add(LanguageCode)
163 Возвращает LocaleTagCombinations
```

<a id="sym-1194721"></a>

## FCulture::CreateCultureName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 166 · function

```
FString FCulture::CreateCultureName(const FString & LanguageCode,const FString & ScriptCode,const FString & RegionCode)
```

AST · строки 166–201

```
168 Если (!ScriptCode.IsEmpty() && !RegionCode.IsEmpty())
170   Объявляет — FString CultureName;
171   Вызывает CultureName.Reserve(LanguageCode.Len() + ScriptCode.Len() + RegionCode.Len() + 2)
172   Обновляет CultureName операцией += с LanguageCode
173   Обновляет CultureName операцией += с TEXT('-')
174   Обновляет CultureName операцией += с ScriptCode
175   Обновляет CultureName операцией += с TEXT('-')
176   Обновляет CultureName операцией += с RegionCode
177   Возвращает CultureName
180 Если (!RegionCode.IsEmpty())
182   Объявляет — FString CultureName;
183   Вызывает CultureName.Reserve(LanguageCode.Len() + RegionCode.Len() + 1)
184   Обновляет CultureName операцией += с LanguageCode
185   Обновляет CultureName операцией += с TEXT('-')
186   Обновляет CultureName операцией += с RegionCode
187   Возвращает CultureName
190 Если (!ScriptCode.IsEmpty())
192   Объявляет — FString CultureName;
193   Вызывает CultureName.Reserve(LanguageCode.Len() + ScriptCode.Len() + 1)
194   Обновляет CultureName операцией += с LanguageCode
195   Обновляет CultureName операцией += с TEXT('-')
196   Обновляет CultureName операцией += с ScriptCode
197   Возвращает CultureName
200 Возвращает LanguageCode
```

<a id="sym-1194722"></a>

## FCulture::GetCanonicalName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 203 · function

```
FString FCulture::GetCanonicalName(const FString & Name)
```

AST · строки 203–206

```
205 Возвращает FCultureImplementation::GetCanonicalName(Name, FInternationalization::Get())
```

<a id="sym-1194723"></a>

## FCulture::CultureNameToVerseIdentifier

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 208 · function

```
FString FCulture::CultureNameToVerseIdentifier(const FString & Name)
```

AST · строки 208–214

```
211 Объявляет — FString Result = Name;
212 Вызывает Result.ReplaceCharInline(TEXT('-'), TEXT('_'), ESearchCase::CaseSensitive)
213 Возвращает Result
```

<a id="sym-1194724"></a>

## FCulture::CultureNameFromVerseIdentifier

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 216 · function

```
FString FCulture::CultureNameFromVerseIdentifier(const FString & VerseIdentifer)
```

AST · строки 216–222

```
219 Объявляет — FString Result = VerseIdentifer;
220 Вызывает Result.ReplaceCharInline(TEXT('_'), TEXT('-'), ESearchCase::CaseSensitive)
221 Возвращает Result
```

<a id="sym-1194725"></a>

## FCulture::GetPreferredOnDiskIdentifierType

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 224 · function

```
ECultureIdentifierType FCulture::GetPreferredOnDiskIdentifierType()
```

AST · строки 224–242

```
226 Вызывает checkf(GConfig && GConfig->IsReadyForUse(), TEXT("FCulture::GetPreferredOnDiskIdentifierType called before the config system was initialized!"))
228 Объявляет — static const ECultureIdentifierType IdentifierType = []() { if (FString IdentifierTypeStr; GConfig->GetString(TEXT("Internationalization"), TEXT("PreferredOnDiskCultureIdentifierType"), IdentifierTypeStr, GEngineIni)) { if (IdentifierTypeStr == TEXTVIEW("Verse")) { return ECultureIdentifierType::Verse; } } return ECultureIdentifierType::UE; }();
241 Возвращает IdentifierType
```

<a id="sym-1194726"></a>

## FCulture::GetPreferredOnDiskIdentifierType::__anon23382f940202

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 230 · function

```
FCulture::GetPreferredOnDiskIdentifierType::__anon23382f940202()
```

Лямбда AST · строки 230–240

```
229 Захват лямбды — []
231 Если (FString IdentifierTypeStr; GConfig->GetString(TEXT("Internationalization"), TEXT("PreferredOnDiskCultureIdentifierType"), IdentifierTypeStr, GEngineIni))
234   Если (IdentifierTypeStr == TEXTVIEW("Verse"))
236     Возвращает ECultureIdentifierType::Verse
239 Возвращает ECultureIdentifierType::UE
```

<a id="sym-1194727"></a>

## FCulture::GetPreferredOnDiskIdentifier

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 244 · function

```
const FString & FCulture::GetPreferredOnDiskIdentifier() const
```

Границы Ctags · строки 244–249

```
246 Возвращает GetPreferredOnDiskIdentifierType() == ECultureIdentifierType::Verse ? GetVerseIdentifier() : GetName()
```

<a id="sym-1194728"></a>

## FCulture::GetName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 251 · function

```
const FString & FCulture::GetName() const
```

Границы Ctags · строки 251–254

```
253 Возвращает CachedName
```

<a id="sym-1194729"></a>

## FCulture::GetVerseIdentifier

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 256 · function

```
const FString & FCulture::GetVerseIdentifier() const
```

Границы Ctags · строки 256–259

```
258 Возвращает CachedVerseIdentifier
```

<a id="sym-1194730"></a>

## FCulture::GetNativeName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 261 · function

```
const FString & FCulture::GetNativeName() const
```

Границы Ctags · строки 261–264

```
263 Возвращает CachedNativeName
```

<a id="sym-1194731"></a>

## FCulture::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 266 · function

```
const FString & FCulture::GetUnrealLegacyThreeLetterISOLanguageName() const
```

Границы Ctags · строки 266–269

```
268 Возвращает CachedUnrealLegacyThreeLetterISOLanguageName
```

<a id="sym-1194732"></a>

## FCulture::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 271 · function

```
const FString & FCulture::GetThreeLetterISOLanguageName() const
```

Границы Ctags · строки 271–274

```
273 Возвращает CachedThreeLetterISOLanguageName
```

<a id="sym-1194733"></a>

## FCulture::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 276 · function

```
const FString & FCulture::GetTwoLetterISOLanguageName() const
```

Границы Ctags · строки 276–279

```
278 Возвращает CachedTwoLetterISOLanguageName
```

<a id="sym-1194734"></a>

## FCulture::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 281 · function

```
const FString & FCulture::GetNativeLanguage() const
```

Границы Ctags · строки 281–284

```
283 Возвращает CachedNativeLanguage
```

<a id="sym-1194735"></a>

## FCulture::GetRegion

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 286 · function

```
const FString & FCulture::GetRegion() const
```

Границы Ctags · строки 286–289

```
288 Возвращает CachedRegion
```

<a id="sym-1194736"></a>

## FCulture::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 291 · function

```
const FString & FCulture::GetNativeRegion() const
```

Границы Ctags · строки 291–294

```
293 Возвращает CachedNativeRegion
```

<a id="sym-1194737"></a>

## FCulture::GetScript

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 296 · function

```
const FString & FCulture::GetScript() const
```

Границы Ctags · строки 296–299

```
298 Возвращает CachedScript
```

<a id="sym-1194738"></a>

## FCulture::GetVariant

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 301 · function

```
const FString & FCulture::GetVariant() const
```

Границы Ctags · строки 301–304

```
303 Возвращает CachedVariant
```

<a id="sym-1194739"></a>

## FCulture::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 306 · function

```
bool FCulture::IsRightToLeft() const
```

AST · строки 306–309

```
308 Возвращает CachedIsRightToLeft
```

<a id="sym-1194740"></a>

## FCulture::GetDecimalNumberFormattingRules

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 311 · function

```
const FDecimalNumberFormattingRules & FCulture::GetDecimalNumberFormattingRules() const
```

Возвращает результат Implementation->GetDecimalNumberFormattingRules без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 311–314

```
313 Возвращает Implementation->GetDecimalNumberFormattingRules()
```

<a id="sym-1194741"></a>

## FCulture::GetPercentFormattingRules

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 316 · function

```
const FDecimalNumberFormattingRules & FCulture::GetPercentFormattingRules() const
```

Возвращает результат Implementation->GetPercentFormattingRules без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–319

```
318 Возвращает Implementation->GetPercentFormattingRules()
```

<a id="sym-1194742"></a>

## FCulture::GetCurrencyFormattingRules

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 321 · function

```
const FDecimalNumberFormattingRules & FCulture::GetCurrencyFormattingRules(const FString & InCurrencyCode) const
```

Возвращает результат Implementation->GetCurrencyFormattingRules с аргументами InCurrencyCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 321–324

```
323 Возвращает Implementation->GetCurrencyFormattingRules(InCurrencyCode)
```

<a id="sym-1194743"></a>

## DEF_GETPLURALFORM_CAST

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 332 · function

```
DEF_GETPLURALFORM_CAST(float,double)
```

Границы Ctags · строки 332–350

```
344 Если (Val < 0)
347   Обновляет Val операцией *= с -1
349 Возвращает Implementation->GetPluralForm(Val, PluralType)
```

<a id="sym-1194744"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 352 · function

```
ETextPluralForm FCulture::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

AST · строки 352–360

```
354 Если (Val < 0.0)
357   Обновляет Val операцией *= с -1.0
359 Возвращает Implementation->GetPluralForm(Val, PluralType)
```

<a id="sym-1194745"></a>

## FCulture::GetValidPluralForms

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 362 · function

```
const TArray<ETextPluralForm> & FCulture::GetValidPluralForms(const ETextPluralType PluralType) const
```

Возвращает результат Implementation->GetValidPluralForms с аргументами PluralType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 362–365

```
364 Возвращает Implementation->GetValidPluralForms(PluralType)
```

<a id="sym-1194746"></a>

## FCulture::RefreshCultureDisplayNames

Source/Runtime/Core/Private/Internationalization/Culture.cpp, строка 367 · function

```
void FCulture::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames,const bool bFullRefresh)
```

AST · строки 367–393

```
369 Записывает в CachedDisplayName значение Implementation->GetDisplayName()
370 Вызывает ApplyCultureDisplayNameSubstitutes(InPrioritizedDisplayCultureNames, CachedDisplayName)
372 Если (bFullRefresh)
375   Объявляет — static const FString EnglishCultureName = "en";
376   Записывает в CachedEnglishName значение Implementation->GetEnglishName()
377   Вызывает ApplyCultureDisplayNameSubstitutes(MakeArrayView(&EnglishCultureName, 1), CachedEnglishName)
381   Объявляет — const TArray<FString> PrioritizedNativeCultureNames = GetPrioritizedParentCultureNames();
383   Записывает в CachedNativeName значение Implementation->GetNativeName()
384   Вызывает ApplyCultureDisplayNameSubstitutes(PrioritizedNativeCultureNames, CachedNativeName)
386   Записывает в CachedNativeLanguage значение Implementation->GetNativeLanguage()
387   Вызывает ApplyCultureDisplayNameSubstitutes(PrioritizedNativeCultureNames, CachedNativeLanguage)
389   Записывает в CachedNativeRegion значение Implementation->GetNativeRegion()
390   Вызывает ApplyCultureDisplayNameSubstitutes(PrioritizedNativeCultureNames, CachedNativeRegion)
```

<a id="sym-1194747"></a>

## FCultureFilter::FCultureFilter

Source/Runtime/Core/Private/Internationalization/CultureFilter.cpp, строка 8 · function

```
FCultureFilter::FCultureFilter(const TSet<FString> * AvailableCultures)
```

AST · строки 8–18

```
10 Объявляет — const EBuildConfiguration BuildConfig = FApp::GetBuildConfiguration();
12 Объявляет — const ELocalizationLoadFlags TargetFlags = ELocalizationLoadFlags::Engine | (GIsEditor ? ELocalizationLoadFlags::Editor : ELocalizationLoadFlags::None) | (FApp::IsGame() ? ELocalizationLoadFlags::Game : ELocalizationLoadFlags::None);
17 Вызывает Init(BuildConfig, TargetFlags, AvailableCultures)
```

<a id="sym-1194748"></a>

## FCultureFilter::FCultureFilter

Source/Runtime/Core/Private/Internationalization/CultureFilter.cpp, строка 20 · function

```
FCultureFilter::FCultureFilter(const EBuildConfiguration BuildConfig,const ELocalizationLoadFlags TargetFlags,const TSet<FString> * AvailableCultures)
```

Передаёт управление Init с аргументами BuildConfig, TargetFlags, AvailableCultures. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Init(BuildConfig, TargetFlags, AvailableCultures)
```

<a id="sym-1194749"></a>

## FCultureFilter::Init

Source/Runtime/Core/Private/Internationalization/CultureFilter.cpp, строка 25 · function

```
void FCultureFilter::Init(const EBuildConfiguration BuildConfig,const ELocalizationLoadFlags TargetFlags,const TSet<FString> * AvailableCultures)
```

AST · строки 25–125

```
28 Объявляет — FString BuildConfigString;
30 Объявляет — EBuildConfiguration LocalBuildConfig = BuildConfig;
31 Если (LocalBuildConfig == EBuildConfiguration::DebugGame)
34   Записывает в LocalBuildConfig значение EBuildConfiguration::Debug
37 Если (LocalBuildConfig != EBuildConfiguration::Unknown)
39   Записывает в BuildConfigString значение LexToString(LocalBuildConfig)
43 Объявляет — auto LoadInternationalizationConfigArray = [TargetFlags](const TCHAR* InKey) -> TArray<FString> { check(GConfig && GConfig->IsReadyForUse()); TArray<FString> FinalArray; if (EnumHasAnyFlags(TargetFlags, ELocalizationLoadFlags::Engine)) { TArray<FString> EngineArray; GConfig->GetArray(TEXT("Internationalization"), InKey, EngineArray, GEngineIni); FinalArray.Append(MoveTemp(EngineArray)); } if (EnumHasAnyFlags(TargetFlags, ELocalizationLoadFlags::Editor)) { TArray<FString> EditorArray; GConfig->GetArray(TEXT("Internationalization"), InKey, EditorArray, GEditorIni); FinalArray.Append(MoveTemp(EditorArray)); } if (EnumHasAnyFlags(TargetFlags, ELocalizationLoadFlags::Game)) { TArray<FString> GameArray; GConfig->GetArray(TEXT("Internationalization"), InKey, GameArray, GGameIni); FinalArray.Append(MoveTemp(GameArray)); } return FinalArray; };
75 Объявляет — auto ProcessCulturesArray = [&BuildConfigString, AvailableCultures](const TArray<FString>& InCulturesArray, TSet<FString>& OutCulturesSet) { OutCulturesSet.Reserve(InCulturesArray.Num()); for (const FString& CultureStr : InCulturesArray) { FString CultureName; FString CultureBuildConfigsStr; if (CultureStr.Split(TEXT(";"), &CultureName, &CultureBuildConfigsStr, ESearchCase::CaseSensitive)) { // Check to see if any of the build configs matches our current build config TArray<FString> CultureBuildConfigs; if (CultureBuildConfigsStr.ParseIntoArray(CultureBuildConfigs, TEXT(","))) { bool bIsValidBuildConfig = false; for (const FString& CultureBuildConfig : CultureBuildConfigs) { if (BuildConfigString == CultureBuildConfig) { bIsValidBuildConfig = true; break; } } if (!bIsValidBuildConfig) { continue; } } } else { CultureName = CultureStr; } if (!AvailableCultures || AvailableCultures->Contains(CultureName)) { OutCulturesSet.Add(MoveTemp(CultureName)); } else { UE_LOGF(LogLocalization, Warning, "Culture '%ls' is unknown and has been ignored when parsing the enabled/disabled culture list.", *CultureName); } } };
120 Объявляет — const TArray<FString> EnabledCulturesArray = LoadInternationalizationConfigArray(TEXT("EnabledCultures"));
121 Вызывает ProcessCulturesArray(EnabledCulturesArray, EnabledCultures)
123 Объявляет — const TArray<FString> DisabledCulturesArray = LoadInternationalizationConfigArray(TEXT("DisabledCultures"));
124 Вызывает ProcessCulturesArray(DisabledCulturesArray, DisabledCultures)
```

<a id="sym-1194750"></a>

## FCultureFilter::Init::__anonb1974d9a0102

Source/Runtime/Core/Private/Internationalization/CultureFilter.cpp, строка 44 · function

```
TArray<FString> FCultureFilter::Init::__anonb1974d9a0102(const TCHAR* InKey)
```

Лямбда AST · строки 44–71

```
43 Захват лямбды — [TargetFlags]
45 Вызывает check(GConfig && GConfig->IsReadyForUse())
47 Объявляет — TArray<FString> FinalArray;
49 Если (EnumHasAnyFlags(TargetFlags, ELocalizationLoadFlags::Engine))
51   Объявляет — TArray<FString> EngineArray;
52   Вызывает GConfig->GetArray(TEXT("Internationalization"), InKey, EngineArray, GEngineIni)
53   Вызывает FinalArray.Append(MoveTemp(EngineArray))
56 Если (EnumHasAnyFlags(TargetFlags, ELocalizationLoadFlags::Editor))
58   Объявляет — TArray<FString> EditorArray;
59   Вызывает GConfig->GetArray(TEXT("Internationalization"), InKey, EditorArray, GEditorIni)
60   Вызывает FinalArray.Append(MoveTemp(EditorArray))
63 Если (EnumHasAnyFlags(TargetFlags, ELocalizationLoadFlags::Game))
65   Объявляет — TArray<FString> GameArray;
66   Вызывает GConfig->GetArray(TEXT("Internationalization"), InKey, GameArray, GGameIni)
67   Вызывает FinalArray.Append(MoveTemp(GameArray))
70 Возвращает FinalArray
```

<a id="sym-1194751"></a>

## FCultureFilter::Init::__anonb1974d9a0202

Source/Runtime/Core/Private/Internationalization/CultureFilter.cpp, строка 76 · function

```
FCultureFilter::Init::__anonb1974d9a0202(const TArray<FString>& InCulturesArray, TSet<FString>& OutCulturesSet)
```

Лямбда AST · строки 76–118

```
75 Захват лямбды — [&BuildConfigString, AvailableCultures]
77 Вызывает OutCulturesSet.Reserve(InCulturesArray.Num())
78 Перебор — for (const FString& CultureStr : InCulturesArray)
80   Объявляет — FString CultureName;
81   Объявляет — FString CultureBuildConfigsStr;
82   Если (CultureStr.Split(TEXT(";"), &CultureName, &CultureBuildConfigsStr, ESearchCase::CaseSensitive))
85     Объявляет — TArray<FString> CultureBuildConfigs;
86     Если (CultureBuildConfigsStr.ParseIntoArray(CultureBuildConfigs, TEXT(",")))
88       Объявляет — bool bIsValidBuildConfig = false;
89       Перебор — for (const FString& CultureBuildConfig : CultureBuildConfigs)
91         Если (BuildConfigString == CultureBuildConfig)
93           Записывает в bIsValidBuildConfig значение true
94           Выходит из ближайшего цикла или switch — break;
98       Если (!bIsValidBuildConfig)
100         Переходит к следующей итерации — continue;
104   Иначе
106     Записывает в CultureName значение CultureStr
109   Если (!AvailableCultures || AvailableCultures->Contains(CultureName))
111     Вызывает OutCulturesSet.Add(MoveTemp(CultureName))
113   Иначе
115     Вызывает UE_LOGF(LogLocalization, Warning, "Culture '%ls' is unknown and has been ignored when parsing the enabled/disabled culture list.", *CultureName)
```

<a id="sym-1194752"></a>

## FCultureFilter::IsCultureAllowed

Source/Runtime/Core/Private/Internationalization/CultureFilter.cpp, строка 127 · function

```
bool FCultureFilter::IsCultureAllowed(const FString & Culture) const
```

AST · строки 127–130

```
129 Возвращает (EnabledCultures.Num() == 0 || EnabledCultures.Contains(Culture)) && !DisabledCultures.Contains(Culture)
```

<a id="sym-1194753"></a>

## ICultureImplementation::~ICultureImplementation

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 20 · prototype

```
ICultureImplementation::~ICultureImplementation()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194754"></a>

## ICultureImplementation::GetDisplayName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 22 · prototype

```
FString ICultureImplementation::GetDisplayName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194755"></a>

## ICultureImplementation::GetEnglishName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 23 · prototype

```
FString ICultureImplementation::GetEnglishName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194756"></a>

## ICultureImplementation::GetKeyboardLayoutId

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 24 · prototype

```
int ICultureImplementation::GetKeyboardLayoutId() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194757"></a>

## ICultureImplementation::GetLCID

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 25 · prototype

```
int ICultureImplementation::GetLCID() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194758"></a>

## ICultureImplementation::GetName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 26 · prototype

```
FString ICultureImplementation::GetName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194759"></a>

## ICultureImplementation::GetNativeName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 27 · prototype

```
FString ICultureImplementation::GetNativeName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194760"></a>

## ICultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 28 · prototype

```
FString ICultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194761"></a>

## ICultureImplementation::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 29 · prototype

```
FString ICultureImplementation::GetThreeLetterISOLanguageName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194762"></a>

## ICultureImplementation::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 30 · prototype

```
FString ICultureImplementation::GetTwoLetterISOLanguageName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194763"></a>

## ICultureImplementation::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 31 · prototype

```
FString ICultureImplementation::GetNativeLanguage() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194764"></a>

## ICultureImplementation::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 32 · prototype

```
FString ICultureImplementation::GetNativeRegion() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194765"></a>

## ICultureImplementation::GetRegion

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 33 · prototype

```
FString ICultureImplementation::GetRegion() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194766"></a>

## ICultureImplementation::GetScript

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 34 · prototype

```
FString ICultureImplementation::GetScript() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194767"></a>

## ICultureImplementation::GetVariant

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 35 · prototype

```
FString ICultureImplementation::GetVariant() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194768"></a>

## ICultureImplementation::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 36 · prototype

```
bool ICultureImplementation::IsRightToLeft() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194769"></a>

## ICultureImplementation::GetDecimalNumberFormattingRules

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 37 · prototype

```
const FDecimalNumberFormattingRules & ICultureImplementation::GetDecimalNumberFormattingRules()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194770"></a>

## ICultureImplementation::GetPercentFormattingRules

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 38 · prototype

```
const FDecimalNumberFormattingRules & ICultureImplementation::GetPercentFormattingRules()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194771"></a>

## ICultureImplementation::GetCurrencyFormattingRules

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 39 · prototype

```
const FDecimalNumberFormattingRules & ICultureImplementation::GetCurrencyFormattingRules(const FString & InCurrencyCode)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194772"></a>

## ICultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 40 · prototype

```
ETextPluralForm ICultureImplementation::GetPluralForm(int32 Val,const ETextPluralType PluralType) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194773"></a>

## ICultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 41 · prototype

```
ETextPluralForm ICultureImplementation::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194774"></a>

## ICultureImplementation::GetValidPluralForms

Source/Runtime/Core/Private/Internationalization/CultureImplementation.h, строка 42 · prototype

```
const TArray<ETextPluralForm> & ICultureImplementation::GetValidPluralForms(const ETextPluralType PluralType) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1194775"></a>

## FInvariantCulture::Create

Source/Runtime/Core/Private/Internationalization/Cultures/InvariantCulture.h, строка 16 · function

```
FCultureRef FInvariantCulture::Create()
```

AST · строки 16–68

```
18 Объявляет — FDecimalNumberFormattingRules DecimalNumberFormattingRules;
19 Записывает в DecimalNumberFormattingRules.NaNString значение TEXT("NaN")
20 Записывает в DecimalNumberFormattingRules.NegativePrefixString значение TEXT("-")
21 Записывает в DecimalNumberFormattingRules.PlusString значение TEXT("+")
22 Записывает в DecimalNumberFormattingRules.MinusString значение TEXT("-")
23 Записывает в DecimalNumberFormattingRules.GroupingSeparatorCharacter значение TEXT(',')
24 Записывает в DecimalNumberFormattingRules.DecimalSeparatorCharacter значение TEXT('.')
25 Записывает в DecimalNumberFormattingRules.PrimaryGroupingSize значение 3
26 Записывает в DecimalNumberFormattingRules.SecondaryGroupingSize значение 3
28 Объявляет — FDecimalNumberFormattingRules PercentFormattingRules;
29 Записывает в PercentFormattingRules.NaNString значение TEXT("NaN")
30 Записывает в PercentFormattingRules.NegativePrefixString значение TEXT("-")
31 Записывает в PercentFormattingRules.NegativeSuffixString значение TEXT("%")
32 Записывает в PercentFormattingRules.PositiveSuffixString значение TEXT("%")
33 Записывает в PercentFormattingRules.PlusString значение TEXT("+")
34 Записывает в PercentFormattingRules.MinusString значение TEXT("-")
35 Записывает в PercentFormattingRules.GroupingSeparatorCharacter значение TEXT(',')
36 Записывает в PercentFormattingRules.DecimalSeparatorCharacter значение TEXT('.')
37 Записывает в PercentFormattingRules.PrimaryGroupingSize значение 3
38 Записывает в PercentFormattingRules.SecondaryGroupingSize значение 3
40 Объявляет — FDecimalNumberFormattingRules BaseCurrencyFormattingRules;
41 Записывает в BaseCurrencyFormattingRules.NaNString значение TEXT("NaN")
42 Записывает в BaseCurrencyFormattingRules.NegativePrefixString значение TEXT("-$")
43 Записывает в BaseCurrencyFormattingRules.PositivePrefixString значение TEXT("$")
44 Записывает в BaseCurrencyFormattingRules.PlusString значение TEXT("+")
45 Записывает в BaseCurrencyFormattingRules.MinusString значение TEXT("-")
46 Записывает в BaseCurrencyFormattingRules.GroupingSeparatorCharacter значение TEXT(',')
47 Записывает в BaseCurrencyFormattingRules.DecimalSeparatorCharacter значение TEXT('.')
48 Записывает в BaseCurrencyFormattingRules.PrimaryGroupingSize значение 3
49 Записывает в BaseCurrencyFormattingRules.SecondaryGroupingSize значение 3
51 Объявляет — FCultureRef Culture = FCulture::Create(MakeUnique<FLegacyCultureImplementation>( LOCTEXT("InvariantCultureDisplayName", "Invariant Language (Invariant Country)"), //const FText DisplayName FString("Invariant Language (Invariant Country)"), //const FString EnglishName 1033, //const int KeyboardLayoutId 1033, //const int LCID FString{}, //const FString Name FString("Invariant Language (Invariant Country)"), //const FString NativeName FString("INT"), //const FString UnrealLegacyThreeLetterISOLanguageName FString("ivl"), //const FString ThreeLetterISOLanguageName FString("iv"), //const FString TwoLetterISOLanguageName DecimalNumberFormattingRules, //const FDecimalNumberFormattingRules InDecimalNumberFormattingRules PercentFormattingRules, //const FDecimalNumberFormattingRules InPercentFormattingRules BaseCurrencyFormattingRules, //const FDecimalNumberFormattingRules InBaseCurrencyFormattingRules false //const bool IsRightToLeft ));
67 Возвращает Culture
```

<a id="sym-1194776"></a>

## FKeysCulture::FKeysCulture

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.cpp, строка 7 · function

```
FKeysCulture::FKeysCulture(const FCultureRef & InInvariantCulture)
```

AST · строки 7–10

```
8 Инициализирует — : InvariantCulture(InInvariantCulture)
9 Пустое тело функции.
```

<a id="sym-1194777"></a>

## FKeysCulture::StaticGetName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.cpp, строка 12 · function

```
const FString & FKeysCulture::StaticGetName()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static const FString KeysCultureName = "keys";
15 Возвращает KeysCultureName
```

<a id="sym-1194778"></a>

## FKeysCulture::FKeysCulture

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 21 · prototype

```
FKeysCulture::FKeysCulture(const FCultureRef & InInvariantCulture)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194776)

<a id="sym-1194779"></a>

## FKeysCulture::StaticGetName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 23 · prototype

```
const FString & FKeysCulture::StaticGetName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194777)

<a id="sym-1194780"></a>

## FKeysCulture::GetBaseCulture

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 26 · function

```
FCultureRef FKeysCulture::GetBaseCulture() const
```

AST · строки 26–26

```
26 Возвращает InvariantCulture
```

<a id="sym-1194781"></a>

## FKeysCulture::GetDisplayName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 27 · function

```
FString FKeysCulture::GetDisplayName() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194782"></a>

## FKeysCulture::GetEnglishName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 28 · function

```
FString FKeysCulture::GetEnglishName() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194783"></a>

## FKeysCulture::GetName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 29 · function

```
FString FKeysCulture::GetName() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194784"></a>

## FKeysCulture::GetNativeName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 30 · function

```
FString FKeysCulture::GetNativeName() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194785"></a>

## FKeysCulture::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 31 · function

```
FString FKeysCulture::GetUnrealLegacyThreeLetterISOLanguageName() const
```

Возвращает результат TEXT с аргументами "INT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("INT")
```

<a id="sym-1194786"></a>

## FKeysCulture::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 32 · function

```
FString FKeysCulture::GetThreeLetterISOLanguageName() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194787"></a>

## FKeysCulture::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 33 · function

```
FString FKeysCulture::GetTwoLetterISOLanguageName() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194788"></a>

## FKeysCulture::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 34 · function

```
FString FKeysCulture::GetNativeLanguage() const
```

Возвращает результат FKeysCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FKeysCulture::StaticGetName()
```

<a id="sym-1194789"></a>

## FKeysCulture::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 35 · function

```
FString FKeysCulture::GetNativeRegion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FString()
```

<a id="sym-1194790"></a>

## FKeysCulture::GetRegion

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 36 · function

```
FString FKeysCulture::GetRegion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FString()
```

<a id="sym-1194791"></a>

## FKeysCulture::GetScript

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 37 · function

```
FString FKeysCulture::GetScript() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает FString()
```

<a id="sym-1194792"></a>

## FKeysCulture::GetVariant

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 38 · function

```
FString FKeysCulture::GetVariant() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FString()
```

<a id="sym-1194793"></a>

## FKeysCulture::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/Cultures/KeysCulture.h, строка 39 · function

```
bool FKeysCulture::IsRightToLeft() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1194794"></a>

## FLeetCulture::FLeetCulture

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.cpp, строка 7 · function

```
FLeetCulture::FLeetCulture(const FCultureRef & InInvariantCulture)
```

AST · строки 7–10

```
8 Инициализирует — : InvariantCulture(InInvariantCulture)
9 Пустое тело функции.
```

<a id="sym-1194795"></a>

## FLeetCulture::StaticGetName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.cpp, строка 12 · function

```
const FString & FLeetCulture::StaticGetName()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static const FString LeetCultureName = "LEET";
15 Возвращает LeetCultureName
```

<a id="sym-1194796"></a>

## FLeetCulture::FLeetCulture

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 13 · prototype

```
FLeetCulture::FLeetCulture(const FCultureRef & InInvariantCulture)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194794)

<a id="sym-1194797"></a>

## FLeetCulture::StaticGetName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 15 · prototype

```
const FString & FLeetCulture::StaticGetName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194795)

<a id="sym-1194798"></a>

## FLeetCulture::GetBaseCulture

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 18 · function

```
FCultureRef FLeetCulture::GetBaseCulture() const
```

AST · строки 18–18

```
18 Возвращает InvariantCulture
```

<a id="sym-1194799"></a>

## FLeetCulture::GetDisplayName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 19 · function

```
FString FLeetCulture::GetDisplayName() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194800"></a>

## FLeetCulture::GetEnglishName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 20 · function

```
FString FLeetCulture::GetEnglishName() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194801"></a>

## FLeetCulture::GetName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 21 · function

```
FString FLeetCulture::GetName() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194802"></a>

## FLeetCulture::GetNativeName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 22 · function

```
FString FLeetCulture::GetNativeName() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194803"></a>

## FLeetCulture::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 23 · function

```
FString FLeetCulture::GetUnrealLegacyThreeLetterISOLanguageName() const
```

Возвращает результат TEXT с аргументами "INT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("INT")
```

<a id="sym-1194804"></a>

## FLeetCulture::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 24 · function

```
FString FLeetCulture::GetThreeLetterISOLanguageName() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194805"></a>

## FLeetCulture::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 25 · function

```
FString FLeetCulture::GetTwoLetterISOLanguageName() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194806"></a>

## FLeetCulture::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 26 · function

```
FString FLeetCulture::GetNativeLanguage() const
```

Возвращает результат FLeetCulture::StaticGetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FLeetCulture::StaticGetName()
```

<a id="sym-1194807"></a>

## FLeetCulture::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 27 · function

```
FString FLeetCulture::GetNativeRegion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FString()
```

<a id="sym-1194808"></a>

## FLeetCulture::GetRegion

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 28 · function

```
FString FLeetCulture::GetRegion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FString()
```

<a id="sym-1194809"></a>

## FLeetCulture::GetScript

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 29 · function

```
FString FLeetCulture::GetScript() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FString()
```

<a id="sym-1194810"></a>

## FLeetCulture::GetVariant

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 30 · function

```
FString FLeetCulture::GetVariant() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FString()
```

<a id="sym-1194811"></a>

## FLeetCulture::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/Cultures/LeetCulture.h, строка 31 · function

```
bool FLeetCulture::IsRightToLeft() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1194812"></a>

## FCustomCultureImplementation::FCustomCultureImplementation

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 18 · function

```
FCustomCultureImplementation::FCustomCultureImplementation(const TSharedRef<ICustomCulture> & InCustomCulture)
```

Границы Ctags · строки 18–40

```
39 Пустое тело функции.
```

<a id="sym-1194813"></a>

## FCustomCultureImplementation::~FCustomCultureImplementation

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 42 · prototype

```
FCustomCultureImplementation::~FCustomCultureImplementation()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194814"></a>

## FCustomCultureImplementation::GetDisplayName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 45 · function

```
FString FCustomCultureImplementation::GetDisplayName() const
```

Возвращает результат CustomCulture->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает CustomCulture->GetDisplayName()
```

<a id="sym-1194815"></a>

## FCustomCultureImplementation::GetEnglishName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 46 · function

```
FString FCustomCultureImplementation::GetEnglishName() const
```

Возвращает результат CustomCulture->GetEnglishName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает CustomCulture->GetEnglishName()
```

<a id="sym-1194816"></a>

## FCustomCultureImplementation::GetName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 47 · function

```
FString FCustomCultureImplementation::GetName() const
```

Возвращает результат CustomCulture->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает CustomCulture->GetName()
```

<a id="sym-1194817"></a>

## FCustomCultureImplementation::GetNativeName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 48 · function

```
FString FCustomCultureImplementation::GetNativeName() const
```

Возвращает результат CustomCulture->GetNativeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает CustomCulture->GetNativeName()
```

<a id="sym-1194818"></a>

## FCustomCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 49 · function

```
FString FCustomCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName() const
```

Возвращает результат CustomCulture->GetUnrealLegacyThreeLetterISOLanguageName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает CustomCulture->GetUnrealLegacyThreeLetterISOLanguageName()
```

<a id="sym-1194819"></a>

## FCustomCultureImplementation::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 50 · function

```
FString FCustomCultureImplementation::GetThreeLetterISOLanguageName() const
```

Возвращает результат CustomCulture->GetThreeLetterISOLanguageName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает CustomCulture->GetThreeLetterISOLanguageName()
```

<a id="sym-1194820"></a>

## FCustomCultureImplementation::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 51 · function

```
FString FCustomCultureImplementation::GetTwoLetterISOLanguageName() const
```

Возвращает результат CustomCulture->GetTwoLetterISOLanguageName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает CustomCulture->GetTwoLetterISOLanguageName()
```

<a id="sym-1194821"></a>

## FCustomCultureImplementation::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 52 · function

```
FString FCustomCultureImplementation::GetNativeLanguage() const
```

Возвращает результат CustomCulture->GetNativeLanguage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает CustomCulture->GetNativeLanguage()
```

<a id="sym-1194822"></a>

## FCustomCultureImplementation::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 53 · function

```
FString FCustomCultureImplementation::GetNativeRegion() const
```

Возвращает результат CustomCulture->GetNativeRegion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает CustomCulture->GetNativeRegion()
```

<a id="sym-1194823"></a>

## FCustomCultureImplementation::GetRegion

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 54 · function

```
FString FCustomCultureImplementation::GetRegion() const
```

Возвращает результат CustomCulture->GetRegion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает CustomCulture->GetRegion()
```

<a id="sym-1194824"></a>

## FCustomCultureImplementation::GetScript

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 55 · function

```
FString FCustomCultureImplementation::GetScript() const
```

Возвращает результат CustomCulture->GetScript без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает CustomCulture->GetScript()
```

<a id="sym-1194825"></a>

## FCustomCultureImplementation::GetVariant

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 56 · function

```
FString FCustomCultureImplementation::GetVariant() const
```

Возвращает результат CustomCulture->GetVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает CustomCulture->GetVariant()
```

<a id="sym-1194826"></a>

## FCustomCultureImplementation::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/CustomCultureImplementation.h, строка 57 · function

```
bool FCustomCultureImplementation::IsRightToLeft() const
```

Возвращает результат CustomCulture->IsRightToLeft без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает CustomCulture->IsRightToLeft()
```

<a id="sym-1194827"></a>

## FastDecimalFormat::Internal::UE_ARRAY_COUNT

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 58 · prototype

```
static_assert (-1>=MaxFractionalPrintPrecision,"Pow10Table must at big enough to index any value up-to MaxFractionalPrintPrecision") FastDecimalFormat::Internal::UE_ARRAY_COUNT(Pow10Table)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1194828"></a>

## FastDecimalFormat::Internal::ENUM_CLASS_FLAGS

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 66 · prototype

```
FastDecimalFormat::Internal::ENUM_CLASS_FLAGS(EDecimalNumberSigningStringsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1194829"></a>

## FastDecimalFormat::Internal::FDecimalNumberSigningStrings::FDecimalNumberSigningStrings

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 71 · function

```
FastDecimalFormat::Internal::FDecimalNumberSigningStrings::FDecimalNumberSigningStrings(const FDecimalNumberFormattingRules & InFormattingRules,const EDecimalNumberSigningStringsFlags InFlags)
```

AST · строки 71–127

```
74 Записывает в NegativePrefixStringPtr значение &InFormattingRules.NegativePrefixString
75 Записывает в NegativeSuffixStringPtr значение &InFormattingRules.NegativeSuffixString
76 Записывает в PositivePrefixStringPtr значение &InFormattingRules.PositivePrefixString
77 Записывает в PositiveSuffixStringPtr значение &InFormattingRules.PositiveSuffixString
80 Если (EnumHasAnyFlags(InFlags, EDecimalNumberSigningStringsFlags::AlwaysSign))
82   Объявляет — auto SynthesizePositiveString = [&InFormattingRules](const FString& InNegativeString, FString& OutPositiveString) -> bool { if (InNegativeString.Contains(InFormattingRules.MinusString, ESearchCase::CaseSensitive)) { OutPositiveString = InNegativeString.Replace(*InFormattingRules.MinusString, *InFormattingRules.PlusString, ESearchCase::CaseSensitive); return true; } return false; };
92   Если (SynthesizePositiveString(InFormattingRules.NegativePrefixString, GeneratedPositivePrefixString))
94     Записывает в PositivePrefixStringPtr значение &GeneratedPositivePrefixString
96   Если (SynthesizePositiveString(InFormattingRules.NegativeSuffixString, GeneratedPositiveSuffixString))
98     Записывает в PositiveSuffixStringPtr значение &GeneratedPositiveSuffixString
103 Если (EnumHasAnyFlags(InFlags, EDecimalNumberSigningStringsFlags::UseASCIISigns))
105   Записывает в GeneratedNegativePrefixString значение GetNegativePrefixString().Replace(*InFormattingRules.MinusString, TEXT("-"), ESearchCase::CaseSensitive)
106   Записывает в GeneratedNegativeSuffixString значение GetNegativeSuffixString().Replace(*InFormattingRules.MinusString, TEXT("-"), ESearchCase::CaseSensitive)
107   Записывает в GeneratedPositivePrefixString значение GetPositivePrefixString().Replace(*InFormattingRules.PlusString, TEXT("+"), ESearchCase::CaseSensitive)
108   Записывает в GeneratedPositiveSuffixString значение GetPositiveSuffixString().Replace(*InFormattingRules.PlusString, TEXT("+"), ESearchCase::CaseSensitive)
110   Если (!InFormattingRules.NegativePrefixString.IsEmpty())
112     Записывает в NegativePrefixStringPtr значение &GeneratedNegativePrefixString
114   Если (!InFormattingRules.NegativeSuffixString.IsEmpty())
116     Записывает в NegativeSuffixStringPtr значение &GeneratedNegativeSuffixString
118   Если (!InFormattingRules.PositivePrefixString.IsEmpty())
120     Записывает в PositivePrefixStringPtr значение &GeneratedPositivePrefixString
122   Если (!InFormattingRules.PositiveSuffixString.IsEmpty())
124     Записывает в PositiveSuffixStringPtr значение &GeneratedPositiveSuffixString
```

<a id="sym-1194830"></a>

## FastDecimalFormat::Internal::FDecimalNumberSigningStrings::FDecimalNumberSigningStrings::__anonce47e9560102

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 83 · function

```
bool FastDecimalFormat::Internal::FDecimalNumberSigningStrings::FDecimalNumberSigningStrings::__anonce47e9560102(const FString& InNegativeString, FString& OutPositiveString)
```

Лямбда AST · строки 83–90

```
82 Захват лямбды — [&InFormattingRules]
84 Если (InNegativeString.Contains(InFormattingRules.MinusString, ESearchCase::CaseSensitive))
86   Записывает в OutPositiveString значение InNegativeString.Replace(*InFormattingRules.MinusString, *InFormattingRules.PlusString, ESearchCase::CaseSensitive)
87   Возвращает true
89 Возвращает false
```

<a id="sym-1194831"></a>

## FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetNegativePrefixString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 129 · function

```
const FString & FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetNegativePrefixString() const
```

Границы Ctags · строки 129–132

```
131 Возвращает *NegativePrefixStringPtr
```

<a id="sym-1194832"></a>

## FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetNegativeSuffixString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 134 · function

```
const FString & FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetNegativeSuffixString() const
```

Границы Ctags · строки 134–137

```
136 Возвращает *NegativeSuffixStringPtr
```

<a id="sym-1194833"></a>

## FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetPositivePrefixString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 139 · function

```
const FString & FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetPositivePrefixString() const
```

Границы Ctags · строки 139–142

```
141 Возвращает *PositivePrefixStringPtr
```

<a id="sym-1194834"></a>

## FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetPositiveSuffixString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 144 · function

```
const FString & FastDecimalFormat::Internal::FDecimalNumberSigningStrings::GetPositiveSuffixString() const
```

Границы Ctags · строки 144–147

```
146 Возвращает *PositiveSuffixStringPtr
```

<a id="sym-1194835"></a>

## FastDecimalFormat::Internal::SanitizeNumberFormattingOptions

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 161 · function

```
void FastDecimalFormat::Internal::SanitizeNumberFormattingOptions(FNumberFormattingOptions & InOutFormattingOptions)
```

AST · строки 161–170

```
164 Записывает в InOutFormattingOptions.MinimumIntegralDigits значение FMath::Max(0, InOutFormattingOptions.MinimumIntegralDigits)
165 Записывает в InOutFormattingOptions.MinimumFractionalDigits значение FMath::Max(0, InOutFormattingOptions.MinimumFractionalDigits)
168 Записывает в InOutFormattingOptions.MaximumIntegralDigits значение FMath::Max(InOutFormattingOptions.MinimumIntegralDigits, InOutFormattingOptions.MaximumIntegralDigits)
169 Записывает в InOutFormattingOptions.MaximumFractionalDigits значение FMath::Max(InOutFormattingOptions.MinimumFractionalDigits, InOutFormattingOptions.MaximumFractionalDigits)
```

<a id="sym-1194836"></a>

## FastDecimalFormat::Internal::IntegralToString_UInt64ToString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 172 · function

```
int32 FastDecimalFormat::Internal::IntegralToString_UInt64ToString(const uint64 InVal,const bool InUseGrouping,const uint8 InPrimaryGroupingSize,const uint8 InSecondaryGroupingSize,const uint8 InMinimumGroupingDigits,const TCHAR InGroupingSeparatorCharacter,const TCHAR * InDigitCharacters,const int32 InMinDigitsToPrint,const int32 InMaxDigitsToPrint,TCHAR * InBufferToFill,const int32 InBufferToFillSize)
```

AST · строки 172–238

```
179 Вызывает check(InBufferToFillSize >= MinRequiredIntegralBufferSize)
181 Объявляет — TCHAR TmpBuffer[MinRequiredIntegralBufferSize];
182 Объявляет — int32 StringLen = 0;
184 Объявляет — int32 DigitsPrinted = 0;
185 Объявляет — uint8 NumUntilNextGroup = InPrimaryGroupingSize;
187 Если (InVal > 0)
190   Объявляет — uint64 TmpNum = InVal;
191   Цикл с условием — while (DigitsPrinted < InMaxDigitsToPrint && TmpNum != 0)
193     Если (InUseGrouping && NumUntilNextGroup-- == 0)
195       Записывает в TmpBuffer[StringLen++] значение InGroupingSeparatorCharacter
196       Записывает в NumUntilNextGroup значение InSecondaryGroupingSize - 1
199     Записывает в TmpBuffer[StringLen++] значение InDigitCharacters[TmpNum % 10]
200     Обновляет TmpNum операцией /= с 10
202     Операция — ++DigitsPrinted
208 Объявляет — const int32 PaddingToApply = FMath::Min(InMinDigitsToPrint - DigitsPrinted, MaxIntegralPrintLength - DigitsPrinted);
209 Цикл — for (int32 PaddingIndex = 0; PaddingIndex < PaddingToApply; ++PaddingIndex)
211   Если (InUseGrouping && NumUntilNextGroup-- == 0)
213     Записывает в TmpBuffer[StringLen++] значение InGroupingSeparatorCharacter
214     Записывает в NumUntilNextGroup значение InSecondaryGroupingSize
217   Записывает в TmpBuffer[StringLen++] значение InDigitCharacters[0]
219   Операция — ++DigitsPrinted
224 Если (InUseGrouping && DigitsPrinted > static_cast<int32>(InPrimaryGroupingSize) && DigitsPrinted < static_cast<int32>(InPrimaryGroupingSize + InMinimumGroupingDigits))
226   Вызывает FMemory::Memmove(TmpBuffer + InPrimaryGroupingSize, TmpBuffer + InPrimaryGroupingSize + 1, StringLen - InPrimaryGroupingSize - 1)
227   Операция — --StringLen
231 Цикл — for (int32 FinalBufferIndex = 0; FinalBufferIndex < StringLen; ++FinalBufferIndex)
233   Записывает в InBufferToFill[FinalBufferIndex] значение TmpBuffer[StringLen - FinalBufferIndex - 1]
235 Записывает в InBufferToFill[StringLen] значение TEXT('\0')
237 Возвращает StringLen
```

<a id="sym-1194837"></a>

## FastDecimalFormat::Internal::IntegralToString_Common

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 240 · function

```
int32 FastDecimalFormat::Internal::IntegralToString_Common(const uint64 InVal,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberFormattingOptions & InFormattingOptions,TCHAR * InBufferToFill,const int32 InBufferToFillSize)
```

Возвращает результат IntegralToString_UInt64ToString с аргументами  InVal, InFormattingOptions.UseGrouping && InFormattingRules.PrimaryGroupingSize > 0, InFormattingRules.PrimaryGroupingSize, InFormattingRules.SecondaryGroupingSize, InFormattingRules.MinimumGroupingDigits, InFormattingRules.GroupingSeparatorCharacter, InFormattingRules.DigitCharacters, InFormattingOptions.MinimumIntegralDigits, InFormattingOptions.MaximumIntegralDigits, InBufferToFill, InBufferToFillSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–256

```
243 Возвращает IntegralToString_UInt64ToString( InVal, InFormattingOptions.UseGrouping && InFormattingRules.PrimaryGroupingSize > 0, InFormattingRules.PrimaryGroupingSize, InFormattingRules.SecondaryGroupingSize, InFormattingRules.MinimumGroupingDigits, InFormattingRules.GroupingSeparatorCharacter, InFormattingRules.DigitCharacters, InFormattingOptions.MinimumIntegralDigits, InFormattingOptions.MaximumIntegralDigits, InBufferToFill, InBufferToFillSize )
```

<a id="sym-1194838"></a>

## FastDecimalFormat::Internal::FractionalToString_SplitAndRoundNumber

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 258 · function

```
void FastDecimalFormat::Internal::FractionalToString_SplitAndRoundNumber(const bool bIsNegative,const double InValue,const int32 InNumDecimalPlaces,ERoundingMode InRoundingMode,double & OutIntegralPart,double & OutFractionalPart)
```

AST · строки 258–343

```
260 Объявляет — const int32 DecimalPlacesToRoundTo = FMath::Min(InNumDecimalPlaces, MaxFractionalPrintPrecision);
262 Объявляет — const bool bIsRoundingEntireNumber = DecimalPlacesToRoundTo == 0;
266 Объявляет — double IntegralPart = InValue;
267 Объявляет — double FractionalPart = (bIsRoundingEntireNumber) ? 0.0 : FMath::Modf(InValue, &IntegralPart);
271 Объявляет — double& ValueToRound = ((bIsRoundingEntireNumber) ? IntegralPart : FractionalPart);
272 Записывает в ValueToRound значение FMath::TruncateToHalfIfClose(ValueToRound * (double)Pow10Table[DecimalPlacesToRoundTo])
275 Выбор ветви — switch (InRoundingMode)
277   Ветка ERoundingMode::HalfToEven
279     Записывает в ValueToRound значение FMath::RoundHalfToEven(ValueToRound)
280     Выходит из ближайшего цикла или switch — break;
282   Ветка ERoundingMode::HalfFromZero
284     Записывает в ValueToRound значение FMath::RoundHalfFromZero(ValueToRound)
285     Выходит из ближайшего цикла или switch — break;
287   Ветка ERoundingMode::HalfToZero
289     Записывает в ValueToRound значение FMath::RoundHalfToZero(ValueToRound)
290     Выходит из ближайшего цикла или switch — break;
292   Ветка ERoundingMode::FromZero
294     Записывает в ValueToRound значение FMath::RoundFromZero(ValueToRound)
295     Выходит из ближайшего цикла или switch — break;
297   Ветка ERoundingMode::ToZero
299     Записывает в ValueToRound значение FMath::RoundToZero(ValueToRound)
300     Выходит из ближайшего цикла или switch — break;
302   Ветка ERoundingMode::ToNegativeInfinity
304     Записывает в ValueToRound значение FMath::RoundToNegativeInfinity(ValueToRound)
305     Выходит из ближайшего цикла или switch — break;
307   Ветка ERoundingMode::ToPositiveInfinity
309     Записывает в ValueToRound значение FMath::RoundToPositiveInfinity(ValueToRound)
310     Выходит из ближайшего цикла или switch — break;
312   Ветка default
313     Выходит из ближайшего цикла или switch — break;
317 Если (bIsRoundingEntireNumber)
319   Записывает в OutIntegralPart значение ValueToRound
320   Записывает в OutFractionalPart значение 0.0
322 Иначе
325   Объявляет — const double ValueToOverflowTest = (bIsNegative) ? -ValueToRound : ValueToRound;
326   Если (ValueToOverflowTest >= (double)Pow10Table[DecimalPlacesToRoundTo])
328     Если (bIsNegative)
330       Обновляет IntegralPart операцией -= с 1
331       Обновляет ValueToRound операцией += с (double)Pow10Table[DecimalPlacesToRoundTo]
333     Иначе
335       Обновляет IntegralPart операцией += с 1
336       Обновляет ValueToRound операцией -= с (double)Pow10Table[DecimalPlacesToRoundTo]
340   Записывает в OutIntegralPart значение IntegralPart
341   Записывает в OutFractionalPart значение ValueToRound
```

<a id="sym-1194839"></a>

## FastDecimalFormat::Internal::BuildFinalString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 345 · function

```
void FastDecimalFormat::Internal::BuildFinalString(const bool bIsNegative,const bool bAlwaysSign,const FDecimalNumberFormattingRules & InFormattingRules,const TCHAR * InIntegralBuffer,const int32 InIntegralLen,const TCHAR * InFractionalBuffer,const int32 InFractionalLen,FString & OutString)
```

AST · строки 345–362

```
347 Объявляет — const FDecimalNumberSigningStrings SigningStrings(InFormattingRules, bAlwaysSign ? EDecimalNumberSigningStringsFlags::AlwaysSign : EDecimalNumberSigningStringsFlags::None);
349 Объявляет — const FString& FinalPrefixStr = (bIsNegative) ? SigningStrings.GetNegativePrefixString() : SigningStrings.GetPositivePrefixString();
350 Объявляет — const FString& FinalSuffixStr = (bIsNegative) ? SigningStrings.GetNegativeSuffixString() : SigningStrings.GetPositiveSuffixString();
352 Вызывает OutString.Reserve(OutString.Len() + FinalPrefixStr.Len() + InIntegralLen + 1 + InFractionalLen + FinalSuffixStr.Len())
354 Вызывает OutString.Append(FinalPrefixStr)
355 Вызывает OutString.AppendChars(InIntegralBuffer, InIntegralLen)
356 Если (InFractionalLen > 0)
358   Вызывает OutString.AppendChar(InFormattingRules.DecimalSeparatorCharacter)
359   Вызывает OutString.AppendChars(InFractionalBuffer, InFractionalLen)
361 Вызывает OutString.Append(FinalSuffixStr)
```

<a id="sym-1194840"></a>

## FastDecimalFormat::Internal::IntegralToString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 364 · function

```
void FastDecimalFormat::Internal::IntegralToString(const bool bIsNegative,const uint64 InVal,const FDecimalNumberFormattingRules & InFormattingRules,FNumberFormattingOptions InFormattingOptions,FString & OutString)
```

AST · строки 364–386

```
366 Вызывает SanitizeNumberFormattingOptions(InFormattingOptions)
369 Объявляет — TCHAR IntegralPartBuffer[MinRequiredIntegralBufferSize];
370 Объявляет — const int32 IntegralPartLen = IntegralToString_Common(InVal, InFormattingRules, InFormattingOptions, IntegralPartBuffer, UE_ARRAY_COUNT(IntegralPartBuffer));
373 Объявляет — TCHAR FractionalPartBuffer[MinRequiredIntegralBufferSize];
374 Объявляет — int32 FractionalPartLen = 0;
375 Если (InFormattingOptions.MinimumFractionalDigits > 0)
377   Объявляет — const int32 PaddingToApply = FMath::Min(InFormattingOptions.MinimumFractionalDigits, MaxFractionalPrintPrecision);
378   Цикл — for (int32 PaddingIndex = 0; PaddingIndex < PaddingToApply; ++PaddingIndex)
380     Записывает в FractionalPartBuffer[FractionalPartLen++] значение InFormattingRules.DigitCharacters[0]
383 Записывает в FractionalPartBuffer[FractionalPartLen] значение TEXT('\0')
385 Вызывает BuildFinalString(bIsNegative, InFormattingOptions.AlwaysSign, InFormattingRules, IntegralPartBuffer, IntegralPartLen, FractionalPartBuffer, FractionalPartLen, OutString)
```

<a id="sym-1194841"></a>

## FastDecimalFormat::Internal::CultureInvariantDecimalToString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 388 · function

```
FString FastDecimalFormat::Internal::CultureInvariantDecimalToString(const double InVal,const TCHAR * & InBuffer,const int32 InBufferLen,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberFormattingOptions & InFormattingOptions)
```

AST · строки 388–499

```
390 Если (!ensure(InBuffer && InBufferLen > 0))
392   Возвращает FString()
396 Объявляет — TStringBuilder<128> OutStr;
398 Объявляет — bool bUseGrouping = InFormattingOptions.UseGrouping && InFormattingRules.PrimaryGroupingSize > 0;
399 Объявляет — uint8 NumIntegralDigits = static_cast<uint8>(FMath::Abs((FMath::LogX(10.0, InVal)))) + 1;
400 Объявляет — uint8 NumUntilNextGroup = bUseGrouping ? NumIntegralDigits % InFormattingRules.PrimaryGroupingSize : 0;
401 Объявляет — const TCHAR* InBufferEnd = InBuffer + InBufferLen;
404 Объявляет — const int32 PaddingToApply = FMath::Max(InFormattingOptions.MinimumIntegralDigits - InBufferLen, 0);
405 Цикл — for (int32 PaddingIndex = 0; PaddingIndex < PaddingToApply; ++PaddingIndex)
407   Если (bUseGrouping && NumUntilNextGroup-- == 0)
409     Обновляет OutStr операцией += с InFormattingRules.GroupingSeparatorCharacter
410     Записывает в NumUntilNextGroup значение InFormattingRules.SecondaryGroupingSize
413   Обновляет OutStr операцией += с InFormattingRules.DigitCharacters[0]
418 Объявляет — bool bIsNegative = false;
419 Объявляет — constexpr TCHAR EuropeanNegativePrefix = TEXT('-');
420 Объявляет — constexpr TCHAR EuropeanPositivePrefix = TEXT('+');
421 Если (*InBuffer == EuropeanNegativePrefix)
423   Записывает в bIsNegative значение true
424   Операция — ++InBuffer
426 Иначе
426   Если (*InBuffer == EuropeanPositivePrefix)
428     Операция — ++InBuffer
432 Объявляет — bool bParsedFractional = false;
433 Объявляет — uint8 FractionalDigitsPrinted = 0;
434 Цикл с условием — while (InBuffer < InBufferEnd)
436   Объявляет — constexpr TCHAR EuropeanDecimal = TEXT('.');
437   Если (*InBuffer == EuropeanDecimal)
439     Если (InFormattingOptions.MaximumFractionalDigits > 0)
441       Записывает в bParsedFractional значение true
442       Обновляет OutStr операцией += с InFormattingRules.DecimalSeparatorCharacter
443       Операция — ++InBuffer
444       Переходит к следующей итерации — continue;
446     Выходит из ближайшего цикла или switch — break;
449   Если (!bParsedFractional && bUseGrouping && NumUntilNextGroup-- == 0)
451     Обновляет OutStr операцией += с InFormattingRules.GroupingSeparatorCharacter
452     Записывает в NumUntilNextGroup значение InFormattingRules.SecondaryGroupingSize - 1
456   Объявляет — int32 CharacterIndex = (int32)InBuffer[0] - 48;
457   Если (ensureMsgf(CharacterIndex >= 0 && CharacterIndex < UE_ARRAY_COUNT(InFormattingRules.DigitCharacters), TEXT("Found invalid digit character '%c'!"), *InBuffer))
459     Обновляет OutStr операцией += с InFormattingRules.DigitCharacters[CharacterIndex]
460     Обновляет FractionalDigitsPrinted операцией += с bParsedFractional ? 1 : 0
461     Операция — ++InBuffer
463   Иначе
466     Выходит из ближайшего цикла или switch — break;
471 Объявляет — double IntegralVal = 0.0;
472 Объявляет — double FractionalVal = FMath::Modf(InVal, &IntegralVal);
473 Если (InFormattingOptions.MaximumFractionalDigits > FractionalDigitsPrinted)
475   Если (!bParsedFractional)
477     Обновляет OutStr операцией += с InFormattingRules.DecimalSeparatorCharacter
480   Если (FMath::Abs(FractionalVal) > 0.0)
482     Объявляет — const int32 BackPaddingToApply = InFormattingOptions.MaximumFractionalDigits - FractionalDigitsPrinted;
483     Цикл — for (int32 PaddingIndex = 0; PaddingIndex < BackPaddingToApply; ++PaddingIndex)
485       Обновляет OutStr операцией += с InFormattingRules.DigitCharacters[0]
490 Объявляет — const FDecimalNumberSigningStrings SigningStrings(InFormattingRules, InFormattingOptions.AlwaysSign ? EDecimalNumberSigningStringsFlags::AlwaysSign : EDecimalNumberSigningStringsFlags::None);
492 Объявляет — const FString& FinalPrefixStr = (bIsNegative) ? SigningStrings.GetNegativePrefixString() : SigningStrings.GetPositivePrefixString();
493 Объявляет — const FString& FinalSuffixStr = (bIsNegative) ? SigningStrings.GetNegativeSuffixString() : SigningStrings.GetPositiveSuffixString();
495 Вызывает OutStr.InsertAt(0, FinalPrefixStr)
496 Обновляет OutStr операцией += с FinalSuffixStr
498 Возвращает FString(OutStr)
```

<a id="sym-1194842"></a>

## FastDecimalFormat::Internal::FractionalToString

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 501 · function

```
void FastDecimalFormat::Internal::FractionalToString(const double InVal,const FDecimalNumberFormattingRules & InFormattingRules,FNumberFormattingOptions InFormattingOptions,FString & OutString)
```

AST · строки 501–600

```
503 Вызывает SanitizeNumberFormattingOptions(InFormattingOptions)
505 Если (FMath::IsNaN((float)InVal))
507   Вызывает OutString.Append(InFormattingRules.NaNString)
508   Завершает вызов без значения
511 Объявляет — const bool bIsNegative = FMath::IsNegativeOrNegativeZero(InVal);
513 Объявляет — double IntegralPart = 0.0;
514 Объявляет — double FractionalPart = 0.0;
515 Вызывает FractionalToString_SplitAndRoundNumber(bIsNegative, InVal, InFormattingOptions.MaximumFractionalDigits, InFormattingOptions.RoundingMode, IntegralPart, FractionalPart)
518 Объявляет — const bool bNearlyInteger = bFastDecimalFormatCanIndicateIfNearlyInteger && InFormattingOptions.IndicateNearlyInteger && FMath::IsNearlyEqual(IntegralPart, InVal) && IntegralPart != InVal;
523 Если (bIsNegative)
525   Записывает в IntegralPart значение -IntegralPart
526   Записывает в FractionalPart значение -FractionalPart
531 Объявляет — uint64 IntIntegralPart = static_cast<uint64>(IntegralPart);
532 Если (IntegralPart - static_cast<double>(IntIntegralPart) > UE_SMALL_NUMBER && bFastDecimalFormatLargeFloatSupport)
534   Записывает в OutString значение LexToSanitizedString(InVal)
537   Если (OutString.IsNumeric())
539     Объявляет — const TCHAR* CultureInvariantDecimalBuffer = *OutString;
540     Записывает в OutString значение CultureInvariantDecimalToString(InVal, CultureInvariantDecimalBuffer, OutString.Len(), InFormattingRules, InFormattingOptions)
542   Завершает вызов без значения
546 Объявляет — TCHAR IntegralPartBuffer[MinRequiredIntegralBufferSize];
547 Объявляет — const int32 IntegralPartLen = IntegralToString_Common(IntIntegralPart, InFormattingRules, InFormattingOptions, IntegralPartBuffer, UE_ARRAY_COUNT(IntegralPartBuffer));
550 Объявляет — TCHAR FractionalPartBuffer[MinRequiredIntegralBufferSize];
551 Объявляет — int32 FractionalPartLen = 0;
552 Если (FractionalPart != 0.0)
554   Записывает в FractionalPartLen значение IntegralToString_UInt64ToString(static_cast<uint64>(FractionalPart), false, 0, 0, 1, TEXT(' '), InFormattingRules.DigitCharacters, 0, InFormattingOptions.MaximumFractionalDigits, FractionalPartBuffer, UE_ARRAY_COUNT(FractionalPartBuffer))
558   Объявляет — const int32 LeadingZerosToAdd = FMath::Min(InFormattingOptions.MaximumFractionalDigits - FractionalPartLen, MaxFractionalPrintPrecision - FractionalPartLen);
559   Если (LeadingZerosToAdd > 0)
561     Вызывает FMemory::Memmove(FractionalPartBuffer + LeadingZerosToAdd, FractionalPartBuffer, FractionalPartLen * sizeof(TCHAR))
563     Цикл — for (int32 Index = 0; Index < LeadingZerosToAdd; ++Index)
565       Записывает в FractionalPartBuffer[Index] значение InFormattingRules.DigitCharacters[0]
568     Обновляет FractionalPartLen операцией += с LeadingZerosToAdd
573   Цикл с условием — while (FractionalPartLen > InFormattingOptions.MinimumFractionalDigits && FractionalPartBuffer[FractionalPartLen - 1] == InFormattingRules.DigitCharacters[0])
575     Операция — --FractionalPartLen
578 Записывает в FractionalPartBuffer[FractionalPartLen] значение TCHAR('\0')
582 Объявляет — const int32 PaddingToApply = FMath::Min(InFormattingOptions.MinimumFractionalDigits - FractionalPartLen, MaxFractionalPrintPrecision - FractionalPartLen);
583 Цикл — for (int32 PaddingIndex = 0; PaddingIndex < PaddingToApply; ++PaddingIndex)
585   Записывает в FractionalPartBuffer[FractionalPartLen++] значение InFormattingRules.DigitCharacters[0]
587 Записывает в FractionalPartBuffer[FractionalPartLen] значение TCHAR('\0')
591 Если (bNearlyInteger && FractionalPartLen + 3 < UE_ARRAY_COUNT(FractionalPartBuffer))
593   Записывает в FractionalPartBuffer[FractionalPartLen++] значение '.'
594   Записывает в FractionalPartBuffer[FractionalPartLen++] значение '.'
595   Записывает в FractionalPartBuffer[FractionalPartLen++] значение '.'
596   Записывает в FractionalPartBuffer[FractionalPartLen] значение TCHAR('\0')
599 Вызывает BuildFinalString(bIsNegative, InFormattingOptions.AlwaysSign, InFormattingRules, IntegralPartBuffer, IntegralPartLen, FractionalPartBuffer, FractionalPartLen, OutString)
```

<a id="sym-1194843"></a>

## FastDecimalFormat::Internal::ENUM_CLASS_FLAGS

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 612 · prototype

```
FastDecimalFormat::Internal::ENUM_CLASS_FLAGS(EDecimalNumberParseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1194844"></a>

## FastDecimalFormat::Internal::FDecimalNumberSignParser::FDecimalNumberSignParser

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 617 · function

```
FastDecimalFormat::Internal::FDecimalNumberSignParser::FDecimalNumberSignParser(const FDecimalNumberFormattingRules & InFormattingRules)
```

AST · строки 617–623

```
618 Инициализирует — : Localized_DefaultSigned(InFormattingRules, EDecimalNumberSigningStringsFlags::None) , Localized_AlwaysSigned(InFormattingRules, EDecimalNumberSigningStringsFlags::AlwaysSign) , ASCII_DefaultSigned(InFormattingRules, EDecimalNumberSigningStringsFlags::UseASCIISigns) , ASCII_AlwaysSigned(InFormattingRules, EDecimalNumberSigningStringsFlags::AlwaysSign | EDecimalNumberSigningStringsFlags::UseASCIISigns)
622 Пустое тело функции.
```

<a id="sym-1194845"></a>

## FastDecimalFormat::Internal::FDecimalNumberSignParser::ParseLeadingSign

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 625 · function

```
bool FastDecimalFormat::Internal::FDecimalNumberSignParser::ParseLeadingSign(const TCHAR * & InBuffer,bool & OutIsNegative) const
```

AST · строки 625–635

```
627 Возвращает ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_DefaultSigned.GetPositivePrefixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_DefaultSigned.GetNegativePrefixString(), true) || ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_AlwaysSigned.GetPositivePrefixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_AlwaysSigned.GetNegativePrefixString(), true) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_DefaultSigned.GetPositivePrefixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_DefaultSigned.GetNegativePrefixString(), true) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_AlwaysSigned.GetPositivePrefixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_AlwaysSigned.GetNegativePrefixString(), true)
```

<a id="sym-1194846"></a>

## FastDecimalFormat::Internal::FDecimalNumberSignParser::ParseTrailingSign

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 637 · function

```
bool FastDecimalFormat::Internal::FDecimalNumberSignParser::ParseTrailingSign(const TCHAR * & InBuffer,bool & OutIsNegative) const
```

AST · строки 637–647

```
639 Возвращает ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_DefaultSigned.GetPositiveSuffixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_DefaultSigned.GetNegativeSuffixString(), true) || ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_AlwaysSigned.GetPositiveSuffixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, Localized_AlwaysSigned.GetNegativeSuffixString(), true) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_DefaultSigned.GetPositiveSuffixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_DefaultSigned.GetNegativeSuffixString(), true) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_AlwaysSigned.GetPositiveSuffixString(), false) || ParseSigningStringImpl(InBuffer, OutIsNegative, ASCII_AlwaysSigned.GetNegativeSuffixString(), true)
```

<a id="sym-1194847"></a>

## FastDecimalFormat::Internal::FDecimalNumberSignParser::ParseSigningStringImpl

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 650 · function

```
bool FastDecimalFormat::Internal::FDecimalNumberSignParser::ParseSigningStringImpl(const TCHAR * & InBuffer,bool & OutIsNegative,const FString & InSigningString,const bool bSigningStringIsNegative)
```

AST · строки 650–659

```
652 Если (InSigningString.Len() > 0 && FCString::Strncmp(InBuffer, *InSigningString, InSigningString.Len()) == 0)
654   Обновляет OutIsNegative операцией |= с bSigningStringIsNegative
655   Обновляет InBuffer операцией += с InSigningString.Len()
656   Возвращает true
658 Возвращает false
```

<a id="sym-1194848"></a>

## FastDecimalFormat::Internal::StringToIntegral_StringToUInt64

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 667 · function

```
bool FastDecimalFormat::Internal::StringToIntegral_StringToUInt64(const TCHAR * & InBuffer,const TCHAR * InBufferEnd,const FDecimalNumberFormattingRules & InFormattingRules,const FDecimalNumberSignParser & InSignParser,const EDecimalNumberParseFlags & InParseFlags,const int32 InMaxDigitsToParse,bool & OutIsNegative,bool & OutIsOverflow,uint64 & OutVal,uint8 & OutDigitCount)
```

AST · строки 667–770

```
669 Записывает в OutIsNegative значение false
670 Записывает в OutIsOverflow значение false
671 Записывает в OutVal значение 0
672 Записывает в OutDigitCount значение 0
675 Если (*InBuffer == 0)
677   Возвращает true
681 Если (InSignParser.ParseLeadingSign(InBuffer, OutIsNegative) && !EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::AllowLeadingSign))
683   Возвращает false
686 Объявляет — const bool bTestForOverflow = EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::TestLimits | EDecimalNumberParseFlags::ClampValue);
689 Объявляет — static const TCHAR EuropeanNumerals[] = { TEXT('0'), TEXT('1'), TEXT('2'), TEXT('3'), TEXT('4'), TEXT('5'), TEXT('6'), TEXT('7'), TEXT('8'), TEXT('9') };
690 Объявляет — bool bFoundUnexpectedNonNumericCharacter = false;
691 Цикл с условием — while (InBuffer < InBufferEnd && *InBuffer != InFormattingRules.DecimalSeparatorCharacter)
694   Если (*InBuffer == InFormattingRules.GroupingSeparatorCharacter)
696     Если (!EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::AllowGroupSeparators))
698       Возвращает false
700     Операция — ++InBuffer
701     Переходит к следующей итерации — continue;
705   Объявляет — bool bValidChar = false;
706   Цикл — for (int32 CharIndex = 0; CharIndex < UE_ARRAY_COUNT(InFormattingRules.DigitCharacters); ++CharIndex)
708     Если ((*InBuffer == InFormattingRules.DigitCharacters[CharIndex]) || (*InBuffer == EuropeanNumerals[CharIndex]))
710       Операция — ++InBuffer
711       Если (OutDigitCount < InMaxDigitsToParse)
713         Операция — ++OutDigitCount
714         Объявляет — uint64 NewVal = (OutVal * 10) + CharIndex;
715         Если (bTestForOverflow && NewVal <= OutVal && OutVal != 0)
717           Записывает в OutIsOverflow значение true
718           Если (EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::TestLimits))
720             Возвращает false
723         Записывает в OutVal значение NewVal
725       Иначе
725         Если (bTestForOverflow)
728           Записывает в OutIsOverflow значение true
729           Если (EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::TestLimits))
731             Возвращает false
734       Записывает в bValidChar значение true
735       Выходит из ближайшего цикла или switch — break;
740   Если (!bValidChar)
742     Записывает в bFoundUnexpectedNonNumericCharacter значение true
743     Выходит из ближайшего цикла или switch — break;
748 Если (*InBuffer == InFormattingRules.DecimalSeparatorCharacter)
750   Если (!EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::AllowDecimalSeparators))
752     Возвращает false
754   Операция — ++InBuffer
758 Если (InSignParser.ParseTrailingSign(InBuffer, OutIsNegative))
761   Записывает в bFoundUnexpectedNonNumericCharacter значение false
763   Если (!EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::AllowTrailingSign))
765     Возвращает false
769 Возвращает !bFoundUnexpectedNonNumericCharacter
```

<a id="sym-1194849"></a>

## FastDecimalFormat::Internal::StringToIntegral_Common

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 772 · function

```
bool FastDecimalFormat::Internal::StringToIntegral_Common(const TCHAR * & InBuffer,const TCHAR * InBufferEnd,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberParsingOptions & InParsingOptions,const FDecimalNumberSignParser & InSignParser,bool & OutIsNegative,bool & OutIsOverflow,uint64 & OutVal,uint8 & OutDigitCount)
```

AST · строки 772–789

```
774 Возвращает StringToIntegral_StringToUInt64( InBuffer, InBufferEnd, InFormattingRules, InSignParser, EDecimalNumberParseFlags::AllowLeadingSign | EDecimalNumberParseFlags::AllowTrailingSign | EDecimalNumberParseFlags::AllowDecimalSeparators | (InParsingOptions.UseGrouping ? EDecimalNumberParseFlags::AllowGroupSeparators : EDecimalNumberParseFlags::None) | (InParsingOptions.InsideLimits ? EDecimalNumberParseFlags::TestLimits : EDecimalNumberParseFlags::None) | (InParsingOptions.UseClamping ? EDecimalNumberParseFlags::ClampValue : EDecimalNumberParseFlags::None), MaxIntegralPrintLength, OutIsNegative, OutIsOverflow, OutVal, OutDigitCount )
```

<a id="sym-1194850"></a>

## FastDecimalFormat::Internal::StringToIntegral

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 791 · function

```
bool FastDecimalFormat::Internal::StringToIntegral(const TCHAR * InStr,const int32 InStrLen,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberParsingOptions & InParsingOptions,const FDecimalNumberIntegralLimits & InLimits,bool & OutIsNegative,uint64 & OutVal,int32 * OutParsedLen)
```

AST · строки 791–839

```
793 Объявляет — const TCHAR* Buffer = InStr;
794 Объявляет — const TCHAR* BufferEnd = InStr + InStrLen;
795 Объявляет — const FDecimalNumberSignParser SignParser(InFormattingRules);
798 Объявляет — bool bIsOverflow = false;
799 Объявляет — uint8 IntegralPartDigitCount = 0;
800 Объявляет — bool bResult = StringToIntegral_Common(Buffer, BufferEnd, InFormattingRules, InParsingOptions, SignParser, OutIsNegative, bIsOverflow, OutVal, IntegralPartDigitCount);
803 Обновляет bResult операцией &= с IntegralPartDigitCount > 0
805 Если (bResult && InParsingOptions.InsideLimits)
807   Обновляет bResult операцией &= с !bIsOverflow
808   Если (InLimits.bIsNumericSigned)
810     Объявляет — uint64 NegativeMinLimit = OutIsNegative ? InLimits.NumericLimitLowest * -1 : InLimits.NumericLimitMax;
811     Обновляет bResult операцией &= с OutVal <= NegativeMinLimit
813   Иначе
815     Обновляет bResult операцией &= с !OutIsNegative
816     Обновляет bResult операцией &= с OutVal <= InLimits.NumericLimitMax
820 Если (bResult && InParsingOptions.UseClamping)
822   Если (bIsOverflow)
824     Записывает в OutVal значение OutIsNegative ? uint64(InLimits.NumericLimitLowest * -1) : InLimits.NumericLimitMax
826   Иначе
828     Записывает в OutVal значение FMath::Clamp<uint64>(OutVal, 0, OutIsNegative ? (InLimits.NumericLimitLowest * -1) : InLimits.NumericLimitMax)
833 Если (IntegralPartDigitCount > 0 && OutParsedLen)
835   Записывает в *OutParsedLen значение UE_PTRDIFF_TO_INT32(Buffer - InStr)
838 Возвращает bResult
```

<a id="sym-1194851"></a>

## FastDecimalFormat::Internal::StringToCultureInvariantDecimal

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 841 · function

```
bool FastDecimalFormat::Internal::StringToCultureInvariantDecimal(const TCHAR * & InBuffer,const TCHAR * InBufferEnd,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberParsingOptions & InParsingOptions,const FDecimalNumberSignParser & InSignParser,TStringBuilder<128> & OutInvariantDecimal)
```

AST · строки 841–928

```
844 Если (*InBuffer == 0)
846   Возвращает true
849 Объявляет — EDecimalNumberParseFlags InParseFlags = EDecimalNumberParseFlags::AllowLeadingSign | EDecimalNumberParseFlags::AllowTrailingSign | EDecimalNumberParseFlags::AllowDecimalSeparators | (InParsingOptions.UseGrouping ? EDecimalNumberParseFlags::AllowGroupSeparators : EDecimalNumberParseFlags::None) | (InParsingOptions.InsideLimits ? EDecimalNumberParseFlags::TestLimits : EDecimalNumberParseFlags::None) | (InParsingOptions.UseClamping ? EDecimalNumberParseFlags::ClampValue : EDecimalNumberParseFlags::None);
855 Объявляет — bool bIsNegative = false;
856 Вызывает InSignParser.ParseLeadingSign(InBuffer, bIsNegative)
858 Объявляет — static const TCHAR InvariantNegativePrefix = TEXT('-');
859 Если (bIsNegative)
861   Обновляет OutInvariantDecimal операцией += с InvariantNegativePrefix
865 Объявляет — static const TCHAR EuropeanNumerals[] = { TEXT('0'), TEXT('1'), TEXT('2'), TEXT('3'), TEXT('4'), TEXT('5'), TEXT('6'), TEXT('7'), TEXT('8'), TEXT('9') };
866 Объявляет — bool bFoundUnexpectedNonNumericCharacter = false;
867 Цикл с условием — while (InBuffer < InBufferEnd)
870   Если (*InBuffer == InFormattingRules.GroupingSeparatorCharacter)
872     Если (!EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::AllowGroupSeparators))
874       Возвращает false
876     Операция — ++InBuffer
877     Переходит к следующей итерации — continue;
881   Объявляет — static const TCHAR InvariantDecimal = TEXT('.');
882   Если (*InBuffer == InFormattingRules.DecimalSeparatorCharacter)
884     Если (!EnumHasAnyFlags(InParseFlags, EDecimalNumberParseFlags::AllowDecimalSeparators))
886       Возвращает false
888     Операция — ++InBuffer
889     Обновляет OutInvariantDecimal операцией += с InvariantDecimal
890     Переходит к следующей итерации — continue;
894   Объявляет — bool bValidChar = false;
895   Цикл — for (int32 CharIndex = 0; CharIndex < UE_ARRAY_COUNT(InFormattingRules.DigitCharacters); ++CharIndex)
897     Если ((*InBuffer == InFormattingRules.DigitCharacters[CharIndex]) || (*InBuffer == EuropeanNumerals[CharIndex]))
900       Операция — ++InBuffer
901       Обновляет OutInvariantDecimal операцией += с EuropeanNumerals[CharIndex]
902       Записывает в bValidChar значение true
903       Выходит из ближайшего цикла или switch — break;
908   Если (!bValidChar)
910     Записывает в bFoundUnexpectedNonNumericCharacter значение true
911     Выходит из ближайшего цикла или switch — break;
916 Если (InSignParser.ParseTrailingSign(InBuffer, bIsNegative))
919   Записывает в bFoundUnexpectedNonNumericCharacter значение false
922 Если (OutInvariantDecimal.LastChar() != '\0')
924   Обновляет OutInvariantDecimal операцией += с '\0'
927 Возвращает !bFoundUnexpectedNonNumericCharacter
```

<a id="sym-1194852"></a>

## FastDecimalFormat::Internal::StringToFractional

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 930 · function

```
bool FastDecimalFormat::Internal::StringToFractional(const TCHAR * InStr,const int32 InStrLen,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberParsingOptions & InParsingOptions,const FDecimalNumberFractionalLimits & InLimits,double & OutVal,int32 * OutParsedLen)
```

AST · строки 930–997

```
932 Объявляет — const TCHAR* Buffer = InStr;
933 Объявляет — const TCHAR* BufferEnd = InStr + InStrLen;
934 Объявляет — const FDecimalNumberSignParser SignParser(InFormattingRules);
937 Объявляет — bool bIntegralPartIsNegative = false;
938 Объявляет — bool bIntegralPartIsOverflow = false;
939 Объявляет — uint64 IntegralPart = 0;
940 Объявляет — uint8 IntegralPartDigitCount = 0;
941 Объявляет — bool bResult = StringToIntegral_Common(Buffer, BufferEnd, InFormattingRules, InParsingOptions, SignParser, bIntegralPartIsNegative, bIntegralPartIsOverflow, IntegralPart, IntegralPartDigitCount);
942 Обновляет bResult операцией &= с !bIntegralPartIsOverflow
944 Если (bIntegralPartIsOverflow && bFastDecimalFormatLargeFloatSupport)
946   Объявляет — const TCHAR* InvariantBuffer = InStr;
947   Объявляет — TStringBuilder<128> InvariantDecimal;
948   Если (StringToCultureInvariantDecimal(InvariantBuffer, BufferEnd, InFormattingRules, InParsingOptions, SignParser, InvariantDecimal))
950     Вызывает LexFromString(OutVal, InvariantDecimal.GetData())
953     Записывает в *OutParsedLen значение InStrLen
954     Возвращает true
959 Объявляет — bool bFractionPartIsNegative = false;
960 Объявляет — bool bFractionPartIsOverflow = false;
961 Объявляет — uint64 FractionalPart = 0;
962 Объявляет — uint8 FractionalPartDigitCount = 0;
963 Если (bResult && Buffer > InStr && *(Buffer - 1) == InFormattingRules.DecimalSeparatorCharacter)
966   Обновляет bResult операцией &= с StringToIntegral_StringToUInt64(Buffer, BufferEnd, InFormattingRules, SignParser, EDecimalNumberParseFlags::AllowTrailingSign, MaxFractionalPrintPrecision, bFractionPartIsNegative, bFractionPartIsOverflow, FractionalPart, FractionalPartDigitCount)
971 Объявляет — const uint8 TotalDigitCount = IntegralPartDigitCount + FractionalPartDigitCount;
972 Обновляет bResult операцией &= с TotalDigitCount > 0
975 Записывает в OutVal значение static_cast<double>(IntegralPart)
976 Обновляет OutVal операцией += с (static_cast<double>(FractionalPart) / (double)Pow10Table[FractionalPartDigitCount])
977 Обновляет OutVal операцией *= с ((bIntegralPartIsNegative || bFractionPartIsNegative) ? -1.0 : 1.0)
980 Если (bResult && InParsingOptions.InsideLimits)
982   Обновляет bResult операцией &= с OutVal >= InLimits.NumericLimitLowest && OutVal <= InLimits.NumericLimitMax
985 Если (bResult && InParsingOptions.UseClamping)
987   Записывает в OutVal значение FMath::Clamp(OutVal, InLimits.NumericLimitLowest, InLimits.NumericLimitMax)
991 Если (TotalDigitCount > 0 && OutParsedLen)
993   Записывает в *OutParsedLen значение UE_PTRDIFF_TO_INT32(Buffer - InStr)
996 Возвращает bResult
```

<a id="sym-1194853"></a>

## FastDecimalFormat::GetCultureAgnosticFormattingRules

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 1001 · function

```
const FDecimalNumberFormattingRules & FastDecimalFormat::GetCultureAgnosticFormattingRules()
```

Границы Ctags · строки 1001–1019

```
1003 Объявляет — auto BuildAgnosticFormattingRules = []() { FDecimalNumberFormattingRules AgnosticFormattingRules; AgnosticFormattingRules.NaNString = TEXT("NaN"); AgnosticFormattingRules.NegativePrefixString = TEXT("-"); AgnosticFormattingRules.PlusString = TEXT("+"); AgnosticFormattingRules.MinusString = TEXT("-"); AgnosticFormattingRules.GroupingSeparatorCharacter = TEXT(','); AgnosticFormattingRules.DecimalSeparatorCharacter = TEXT('.'); AgnosticFormattingRules.PrimaryGroupingSize = 3; AgnosticFormattingRules.SecondaryGroupingSize = 3; return AgnosticFormattingRules; };
1017 Объявляет — static const FDecimalNumberFormattingRules CultureAgnosticFormattingRules = BuildAgnosticFormattingRules();
1018 Возвращает CultureAgnosticFormattingRules
```

<a id="sym-1194854"></a>

## FastDecimalFormat::GetCultureAgnosticFormattingRules::__anonce47e9560202

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 1004 · function

```
FastDecimalFormat::GetCultureAgnosticFormattingRules::__anonce47e9560202()
```

Лямбда AST · строки 1004–1015

```
1003 Захват лямбды — []
1005 Объявляет — FDecimalNumberFormattingRules AgnosticFormattingRules;
1006 Записывает в AgnosticFormattingRules.NaNString значение TEXT("NaN")
1007 Записывает в AgnosticFormattingRules.NegativePrefixString значение TEXT("-")
1008 Записывает в AgnosticFormattingRules.PlusString значение TEXT("+")
1009 Записывает в AgnosticFormattingRules.MinusString значение TEXT("-")
1010 Записывает в AgnosticFormattingRules.GroupingSeparatorCharacter значение TEXT(',')
1011 Записывает в AgnosticFormattingRules.DecimalSeparatorCharacter значение TEXT('.')
1012 Записывает в AgnosticFormattingRules.PrimaryGroupingSize значение 3
1013 Записывает в AgnosticFormattingRules.SecondaryGroupingSize значение 3
1014 Возвращает AgnosticFormattingRules
```

<a id="sym-1194855"></a>

## FastDecimalFormat::Pow10

Source/Runtime/Core/Private/Internationalization/FastDecimalFormat.cpp, строка 1021 · function

```
uint64 FastDecimalFormat::Pow10(const int32 InExponent)
```

AST · строки 1021–1025

```
1023 Объявляет — const int32 ClampedExponent = FMath::Min(InExponent, Internal::MaxFractionalPrintPrecision);
1024 Возвращает Internal::Pow10Table[ClampedExponent]
```

<a id="sym-1194856"></a>

## FTextSourceSiteContext::StreamArchive

Source/Runtime/Core/Private/Internationalization/GatherableTextData.cpp, строка 14 · function

```
void FTextSourceSiteContext::StreamArchive(FArchive & Archive)
```

AST · строки 14–17

```
16 Операция — FStructuredArchiveFromArchive(Archive).GetSlot() << *this
```

<a id="sym-1194857"></a>

## FTextSourceSiteContext::StreamStructuredArchive

Source/Runtime/Core/Private/Internationalization/GatherableTextData.cpp, строка 19 · function

```
void FTextSourceSiteContext::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

AST · строки 19–36

```
21 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
22 Операция — Record << SA_VALUE(TEXT("KeyName"), KeyName)
23 Операция — Record << SA_VALUE(TEXT("SiteDescription"), SiteDescription)
24 Операция — Record << SA_VALUE(TEXT("IsEditorOnly"), IsEditorOnly)
25 Операция — Record << SA_VALUE(TEXT("IsOptional"), IsOptional)
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
28   Вызывает UnderlyingArchive.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
29   Если (UnderlyingArchive.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AddDevNotesToFText && !UnderlyingArchive.IsFilterEditorOnly())
31     Операция — Record << SA_VALUE(TEXT("DevNotes"), DevNotes)
34 Операция — Record << SA_VALUE(TEXT("InfoMetaData"), InfoMetaData)
35 Операция — Record << SA_VALUE(TEXT("KeyMetaData"), KeyMetaData)
```

<a id="sym-1194858"></a>

## FTextSourceData::StreamArchive

Source/Runtime/Core/Private/Internationalization/GatherableTextData.cpp, строка 38 · function

```
void FTextSourceData::StreamArchive(FArchive & Archive)
```

AST · строки 38–41

```
40 Операция — FStructuredArchiveFromArchive(Archive).GetSlot() << *this
```

<a id="sym-1194859"></a>

## FTextSourceData::StreamStructuredArchive

Source/Runtime/Core/Private/Internationalization/GatherableTextData.cpp, строка 43 · function

```
void FTextSourceData::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

AST · строки 43–48

```
45 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
46 Операция — Record << SA_VALUE(TEXT("SourceString"), SourceString)
47 Операция — Record << SA_VALUE(TEXT("SourceStringMetaData"), SourceStringMetaData)
```

<a id="sym-1194860"></a>

## FGatherableTextData::StreamArchive

Source/Runtime/Core/Private/Internationalization/GatherableTextData.cpp, строка 50 · function

```
void FGatherableTextData::StreamArchive(FArchive & Archive)
```

AST · строки 50–53

```
52 Операция — FStructuredArchiveFromArchive(Archive).GetSlot() << *this
```

<a id="sym-1194861"></a>

## FGatherableTextData::StreamStructuredArchive

Source/Runtime/Core/Private/Internationalization/GatherableTextData.cpp, строка 55 · function

```
void FGatherableTextData::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

AST · строки 55–61

```
57 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
58 Операция — Record << SA_VALUE(TEXT("NamespaceName"), NamespaceName)
59 Операция — Record << SA_VALUE(TEXT("SourceData"), SourceData)
60 Операция — Record << SA_VALUE(TEXT("SourceSiteContexts"), SourceSiteContexts)
```

<a id="sym-1194862"></a>

## FICUBreakIteratorManager::Create

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 13 · function

```
void FICUBreakIteratorManager::Create()
```

AST · строки 13–17

```
15 Вызывает check(!Singleton)
16 Записывает в Singleton значение new FICUBreakIteratorManager()
```

<a id="sym-1194863"></a>

## FICUBreakIteratorManager::Destroy

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 19 · function

```
void FICUBreakIteratorManager::Destroy()
```

AST · строки 19–24

```
21 Вызывает check(Singleton)
22 Операция — delete Singleton
23 Записывает в Singleton значение nullptr
```

<a id="sym-1194864"></a>

## FICUBreakIteratorManager::IsInitialized

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 26 · function

```
bool FICUBreakIteratorManager::IsInitialized()
```

Результат определяет оператор != для левого операнда Singleton и правого операнда nullptr.

AST · строки 26–29

```
28 Возвращает Singleton != nullptr
```

<a id="sym-1194865"></a>

## FICUBreakIteratorManager::Get

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 31 · function

```
FICUBreakIteratorManager & FICUBreakIteratorManager::Get()
```

Границы Ctags · строки 31–35

```
33 Вызывает check(Singleton)
34 Возвращает *Singleton
```

<a id="sym-1194866"></a>

## FICUBreakIteratorManager::CreateCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 37 · function

```
TWeakPtr<icu::BreakIterator> FICUBreakIteratorManager::CreateCharacterBoundaryIterator()
```

AST · строки 37–45

```
39 Объявляет — FScopeLock ScopeLock(&AllocatedIteratorsCS);
40 Объявляет — TSharedRef<icu::BreakIterator> Iterator = MakeShareable( FInternationalization::Get().GetDefaultCulture()->Implementation->GetBreakIterator(EBreakIteratorType::Grapheme)->clone() );
42 Вызывает AllocatedIterators.Add(Iterator)
44 Возвращает Iterator
```

<a id="sym-1194867"></a>

## FICUBreakIteratorManager::CreateWordBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 47 · function

```
TWeakPtr<icu::BreakIterator> FICUBreakIteratorManager::CreateWordBreakIterator()
```

AST · строки 47–55

```
49 Объявляет — FScopeLock ScopeLock(&AllocatedIteratorsCS);
50 Объявляет — TSharedRef<icu::BreakIterator> Iterator = MakeShareable( FInternationalization::Get().GetDefaultCulture()->Implementation->GetBreakIterator(EBreakIteratorType::Word)->clone() );
52 Вызывает AllocatedIterators.Add(Iterator)
54 Возвращает Iterator
```

<a id="sym-1194868"></a>

## FICUBreakIteratorManager::CreateLineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 57 · function

```
TWeakPtr<icu::BreakIterator> FICUBreakIteratorManager::CreateLineBreakIterator()
```

AST · строки 57–65

```
59 Объявляет — FScopeLock ScopeLock(&AllocatedIteratorsCS);
60 Объявляет — TSharedRef<icu::BreakIterator> Iterator = MakeShareable( FInternationalization::Get().GetDefaultCulture()->Implementation->GetBreakIterator(EBreakIteratorType::Line)->clone() );
62 Вызывает AllocatedIterators.Add(Iterator)
64 Возвращает Iterator
```

<a id="sym-1194869"></a>

## FICUBreakIteratorManager::DestroyIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 67 · function

```
void FICUBreakIteratorManager::DestroyIterator(TWeakPtr<icu::BreakIterator> & InIterator)
```

AST · строки 67–76

```
69 Объявляет — FScopeLock ScopeLock(&AllocatedIteratorsCS);
70 Объявляет — TSharedPtr<icu::BreakIterator> Iterator = InIterator.Pin();
71 Если (Iterator.IsValid())
73   Вызывает AllocatedIterators.Remove(Iterator)
75 Вызывает InIterator.Reset()
```

<a id="sym-1194870"></a>

## FICUBreakIterator::FICUBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 78 · function

```
FICUBreakIterator::FICUBreakIterator(TWeakPtr<icu::BreakIterator> && InICUBreakIteratorHandle)
```

AST · строки 78–81

```
79 Инициализирует — : ICUBreakIteratorHandle(InICUBreakIteratorHandle)
80 Пустое тело функции.
```

<a id="sym-1194871"></a>

## FICUBreakIterator::~FICUBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 83 · function

```
FICUBreakIterator::~FICUBreakIterator()
```

AST · строки 83–90

```
85 Если (FICUBreakIteratorManager::IsInitialized())
88   Вызывает FICUBreakIteratorManager::Get().DestroyIterator(ICUBreakIteratorHandle)
```

<a id="sym-1194872"></a>

## FICUBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 92 · function

```
void FICUBreakIterator::SetString(FString && InString)
```

AST · строки 92–96

```
94 Вызывает GetInternalBreakIterator()->adoptText(new FICUTextCharacterIterator(MoveTemp(InString)))
95 Вызывает ResetToBeginning()
```

<a id="sym-1194873"></a>

## FICUBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 98 · function

```
void FICUBreakIterator::SetStringRef(FStringView InString)
```

AST · строки 98–102

```
100 Вызывает GetInternalBreakIterator()->adoptText(new FICUTextCharacterIterator(InString))
101 Вызывает ResetToBeginning()
```

<a id="sym-1194874"></a>

## FICUBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 104 · function

```
int32 FICUBreakIterator::GetCurrentPosition() const
```

AST · строки 104–109

```
106 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
107 Объявляет — const int32 InternalIndex = BrkIt->current();
108 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194875"></a>

## FICUBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 111 · function

```
int32 FICUBreakIterator::ResetToBeginning()
```

AST · строки 111–116

```
113 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
114 Объявляет — const int32 InternalIndex = BrkIt->first();
115 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194876"></a>

## FICUBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 118 · function

```
int32 FICUBreakIterator::ResetToEnd()
```

AST · строки 118–123

```
120 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
121 Объявляет — const int32 InternalIndex = BrkIt->last();
122 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194877"></a>

## FICUBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 125 · function

```
int32 FICUBreakIterator::MoveToPrevious()
```

AST · строки 125–130

```
127 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
128 Объявляет — const int32 InternalIndex = BrkIt->previous();
129 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194878"></a>

## FICUBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 132 · function

```
int32 FICUBreakIterator::MoveToNext()
```

AST · строки 132–137

```
134 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
135 Объявляет — const int32 InternalIndex = BrkIt->next();
136 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194879"></a>

## FICUBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 139 · function

```
int32 FICUBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

AST · строки 139–145

```
141 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
142 Объявляет — const int32 InitialInternalIndex = static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).SourceIndexToInternalIndex(InIndex);
143 Объявляет — const int32 InternalIndex = BrkIt->preceding(InitialInternalIndex);
144 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194880"></a>

## FICUBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 147 · function

```
int32 FICUBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

AST · строки 147–153

```
149 Объявляет — TSharedRef<icu::BreakIterator> BrkIt = GetInternalBreakIterator();
150 Объявляет — const int32 InitialInternalIndex = static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).SourceIndexToInternalIndex(InIndex);
151 Объявляет — const int32 InternalIndex = BrkIt->following(InitialInternalIndex);
152 Возвращает static_cast<FICUTextCharacterIterator&>(BrkIt->getText()).InternalIndexToSourceIndex(InternalIndex)
```

<a id="sym-1194881"></a>

## FICUBreakIterator::GetInternalBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.cpp, строка 155 · function

```
TSharedRef<icu::BreakIterator> FICUBreakIterator::GetInternalBreakIterator() const
```

AST · строки 155–158

```
157 Возвращает ICUBreakIteratorHandle.Pin().ToSharedRef()
```

<a id="sym-1194882"></a>

## FICUBreakIteratorManager::Create

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 22 · prototype

```
void FICUBreakIteratorManager::Create()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194862)

<a id="sym-1194883"></a>

## FICUBreakIteratorManager::Destroy

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 23 · prototype

```
void FICUBreakIteratorManager::Destroy()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194863)

<a id="sym-1194884"></a>

## FICUBreakIteratorManager::IsInitialized

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 24 · prototype

```
bool FICUBreakIteratorManager::IsInitialized()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194864)

<a id="sym-1194885"></a>

## FICUBreakIteratorManager::Get

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 25 · prototype

```
FICUBreakIteratorManager & FICUBreakIteratorManager::Get()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194865)

<a id="sym-1194886"></a>

## FICUBreakIteratorManager::CreateCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 27 · prototype

```
TWeakPtr<icu::BreakIterator> FICUBreakIteratorManager::CreateCharacterBoundaryIterator()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194866)

<a id="sym-1194887"></a>

## FICUBreakIteratorManager::CreateWordBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 28 · prototype

```
TWeakPtr<icu::BreakIterator> FICUBreakIteratorManager::CreateWordBreakIterator()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194867)

<a id="sym-1194888"></a>

## FICUBreakIteratorManager::CreateLineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 29 · prototype

```
TWeakPtr<icu::BreakIterator> FICUBreakIteratorManager::CreateLineBreakIterator()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194868)

<a id="sym-1194889"></a>

## FICUBreakIteratorManager::DestroyIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 30 · prototype

```
void FICUBreakIteratorManager::DestroyIterator(TWeakPtr<icu::BreakIterator> & InIterator)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194869)

<a id="sym-1194890"></a>

## FICUBreakIterator::FICUBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 44 · prototype

```
FICUBreakIterator::FICUBreakIterator(TWeakPtr<icu::BreakIterator> && InICUBreakIteratorHandle)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194870)

<a id="sym-1194891"></a>

## FICUBreakIterator::~FICUBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 45 · prototype

```
FICUBreakIterator::~FICUBreakIterator()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194871)

<a id="sym-1194892"></a>

## FICUBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 47 · prototype

```
void FICUBreakIterator::SetString(FString && InString)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194872)

<a id="sym-1194893"></a>

## FICUBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 48 · prototype

```
void FICUBreakIterator::SetStringRef(FStringView InString)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194873)

<a id="sym-1194894"></a>

## FICUBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 50 · prototype

```
int32 FICUBreakIterator::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194874)

<a id="sym-1194895"></a>

## FICUBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 52 · prototype

```
int32 FICUBreakIterator::ResetToBeginning()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194875)

<a id="sym-1194896"></a>

## FICUBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 53 · prototype

```
int32 FICUBreakIterator::ResetToEnd()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194876)

<a id="sym-1194897"></a>

## FICUBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 55 · prototype

```
int32 FICUBreakIterator::MoveToPrevious()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194877)

<a id="sym-1194898"></a>

## FICUBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 56 · prototype

```
int32 FICUBreakIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194878)

<a id="sym-1194899"></a>

## FICUBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 57 · prototype

```
int32 FICUBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194879)

<a id="sym-1194900"></a>

## FICUBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 58 · prototype

```
int32 FICUBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194880)

<a id="sym-1194901"></a>

## FICUBreakIterator::GetInternalBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUBreakIterator.h, строка 61 · prototype

```
TSharedRef<icu::BreakIterator> FICUBreakIterator::GetInternalBreakIterator() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194881)

<a id="sym-1194902"></a>

## FICUCamelCaseBreakIterator::TokenizeString

Source/Runtime/Core/Private/Internationalization/ICUCamelCaseBreakIterator.cpp, строка 19 · prototype

```
void FICUCamelCaseBreakIterator::TokenizeString(FTokensArray & OutTokens)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194903)

<a id="sym-1194903"></a>

## FICUCamelCaseBreakIterator::TokenizeString

Source/Runtime/Core/Private/Internationalization/ICUCamelCaseBreakIterator.cpp, строка 22 · function

```
void FICUCamelCaseBreakIterator::TokenizeString(FTokensArray & OutTokens)
```

AST · строки 22–56

```
24 Вызывает OutTokens.Empty(String.Len())
26 Если (String.Len() > 0)
28   Объявляет — FICUTextCharacterIterator CharIter(String);
29   Цикл — for (CharIter.setToStart(); CharIter.current32() != FICUTextCharacterIterator::DONE; CharIter.next32PostInc())
31     Объявляет — const UChar32 CurrentChar = CharIter.current32();
33     Объявляет — ETokenType TokenType = ETokenType::Other;
34     Если (u_isULowercase(CurrentChar))
36       Записывает в TokenType значение ETokenType::Lowercase
38     Иначе
38       Если (u_isUUppercase(CurrentChar))
40         Записывает в TokenType значение ETokenType::Uppercase
42       Иначе
42         Если (u_isdigit(CurrentChar))
44           Записывает в TokenType значение ETokenType::Digit
47     Объявляет — const int32 CharIndex = CharIter.InternalIndexToSourceIndex(CharIter.getIndex());
48     Вызывает OutTokens.Emplace(FToken(TokenType, CharIndex))
52 Вызывает OutTokens.Emplace(FToken(ETokenType::Null, String.Len()))
55 Вызывает check(OutTokens.Num())
```

<a id="sym-1194904"></a>

## FBreakIterator::CreateCamelCaseBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUCamelCaseBreakIterator.cpp, строка 58 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateCamelCaseBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 58–61

```
60 Возвращает MakeShareable(new FICUCamelCaseBreakIterator())
```

<a id="sym-1194905"></a>

## FBreakIterator::CreateCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/ICUCharacterBoundaryIterator.cpp, строка 11 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateCharacterBoundaryIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FICUBreakIterator(FICUBreakIteratorManager::Get().CreateCharacterBoundaryIterator()))
```

<a id="sym-1194906"></a>

## FBreakIterator::GetCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/ICUCharacterBoundaryIterator.cpp, строка 16 · function

```
TSharedRef<IBreakIterator> FBreakIterator::GetCharacterBoundaryIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 16–26

```
18 Объявляет — static thread_local TSharedPtr<IBreakIterator> CachedCharacterBoundaryIterator;
19 Если (!CachedCharacterBoundaryIterator.IsValid())
21   Записывает в CachedCharacterBoundaryIterator значение MakeShareable(new FICUBreakIterator(FICUBreakIteratorManager::Get().CreateCharacterBoundaryIterator()))
24 Вызывает check(CachedCharacterBoundaryIterator.IsValid())
25 Возвращает CachedCharacterBoundaryIterator.ToSharedRef()
```

<a id="sym-1194907"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogICUCulture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1194908"></a>

## __anona10fe4150111::GetInvariantLocale

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 39 · function

```
const icu::Locale & __anona10fe4150111::GetInvariantLocale()
```

Границы Ctags · строки 39–53

```
41 Объявляет — auto MakeInvariantLocale = []() { icu::Locale TmpLocale("en-US-POSIX"); if (TmpLocale.isBogus()) { TmpLocale = icu::Locale(); } return TmpLocale; };
51 Объявляет — static const icu::Locale InvariantLocale = MakeInvariantLocale();
52 Возвращает InvariantLocale
```

<a id="sym-1194909"></a>

## __anona10fe4150111::GetInvariantLocale::__anona10fe4150202

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 42 · function

```
__anona10fe4150111::GetInvariantLocale::__anona10fe4150202()
```

Лямбда AST · строки 42–49

```
41 Захват лямбды — []
43 Объявляет — icu::Locale TmpLocale("en-US-POSIX");
44 Если (TmpLocale.isBogus())
46   Записывает в TmpLocale значение icu::Locale()
48 Возвращает TmpLocale
```

<a id="sym-1194910"></a>

## __anona10fe4150111::CreateBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 55 · function

```
TSharedRef<const icu::BreakIterator> __anona10fe4150111::CreateBreakIterator(const icu::Locale & ICULocale,const EBreakIteratorType Type)
```

AST · строки 55–88

```
57 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
58 Объявляет — icu::BreakIterator* (*FactoryFunction)(const icu::Locale&, UErrorCode&) = nullptr;
59 Выбор ветви — switch (Type)
61   Ветка default
62     Вызывает ensureAlwaysMsgf(false, TEXT("Unhandled break iterator type"))
64   Ветка EBreakIteratorType::Grapheme
65     Записывает в FactoryFunction значение icu::BreakIterator::createCharacterInstance
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EBreakIteratorType::Word
68     Записывает в FactoryFunction значение icu::BreakIterator::createWordInstance
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EBreakIteratorType::Line
71     Записывает в FactoryFunction значение icu::BreakIterator::createLineInstance
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EBreakIteratorType::Sentence
74     Записывает в FactoryFunction значение icu::BreakIterator::createSentenceInstance
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EBreakIteratorType::Title
77     Записывает в FactoryFunction значение icu::BreakIterator::createTitleInstance
78     Выходит из ближайшего цикла или switch — break;
80 Объявляет — TSharedPtr<const icu::BreakIterator> Ptr = MakeShareable(FactoryFunction(ICULocale, ICUStatus));
81 Если (!ensureAlwaysMsgf(Ptr, TEXT("Creating a break iterator object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
83   Записывает в ICUStatus значение U_ZERO_ERROR
84   Записывает в Ptr значение MakeShareable(FactoryFunction(GetInvariantLocale(), ICUStatus))
85   Вызывает check(Ptr)
87 Возвращает Ptr.ToSharedRef()
```

<a id="sym-1194911"></a>

## __anona10fe4150111::CreateCollator

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 90 · function

```
TSharedRef<const icu::Collator,ESPMode::ThreadSafe> __anona10fe4150111::CreateCollator(const icu::Locale & ICULocale)
```

AST · строки 90–104

```
92 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
93 Объявляет — TSharedPtr<const icu::Collator, ESPMode::ThreadSafe> Ptr = MakeShareable(icu::Collator::createInstance(ICULocale, ICUStatus));
94 Если (!ensureAlwaysMsgf(Ptr, TEXT("Creating a collator object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
96   Вызывает UE_LOGF(LogICUCulture, Warning, "ICU collator instance creation failed locale '%ls', %ls (%d)", StringCast<TCHAR>(ICULocale.getName()).Get(), StringCast<TCHAR>(u_errorName(ICUStatus)).Get(), ICUStatus)
98   Записывает в ICUStatus значение U_ZERO_ERROR
99   Записывает в Ptr значение MakeShareable(icu::Collator::createInstance(GetInvariantLocale(), ICUStatus))
100   Вызывает UE_CLOGF(!Ptr, LogICUCulture, Fatal, "ICU collator instance creation failed to create invariant locale %ls (%d)", StringCast<TCHAR>(u_errorName(ICUStatus)).Get(), ICUStatus)
101   Вызывает check(Ptr)
103 Возвращает Ptr.ToSharedRef()
```

<a id="sym-1194912"></a>

## __anona10fe4150111::CreateDateFormat

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 106 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> __anona10fe4150111::CreateDateFormat(const icu::Locale & ICULocale,const icu::DecimalFormat & ICUDecimalFormat)
```

AST · строки 106–117

```
108 Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Ptr = MakeShareable(icu::DateFormat::createDateInstance(icu::DateFormat::kDefault, ICULocale));
109 Если (!ensureAlwaysMsgf(Ptr, TEXT("Creating a date format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
111   Записывает в Ptr значение MakeShareable(icu::DateFormat::createDateInstance(icu::DateFormat::kDefault, GetInvariantLocale()))
112   Вызывает check(Ptr)
114 Вызывает Ptr->adoptTimeZone(icu::TimeZone::createDefault())
115 Вызывает Ptr->setNumberFormat(ICUDecimalFormat)
116 Возвращает Ptr.ToSharedRef()
```

<a id="sym-1194913"></a>

## __anona10fe4150111::CreateTimeFormat

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 119 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> __anona10fe4150111::CreateTimeFormat(const icu::Locale & ICULocale,const icu::DecimalFormat & ICUDecimalFormat)
```

AST · строки 119–130

```
121 Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Ptr = MakeShareable(icu::DateFormat::createTimeInstance(icu::DateFormat::kDefault, ICULocale));
122 Если (!ensureAlwaysMsgf(Ptr, TEXT("Creating a time format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
124   Записывает в Ptr значение MakeShareable(icu::DateFormat::createTimeInstance(icu::DateFormat::kDefault, GetInvariantLocale()))
125   Вызывает check(Ptr)
127 Вызывает Ptr->adoptTimeZone(icu::TimeZone::createDefault())
128 Вызывает Ptr->setNumberFormat(ICUDecimalFormat)
129 Возвращает Ptr.ToSharedRef()
```

<a id="sym-1194914"></a>

## __anona10fe4150111::CreateDateTimeFormat

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 132 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> __anona10fe4150111::CreateDateTimeFormat(const icu::Locale & ICULocale,const icu::DecimalFormat & ICUDecimalFormat)
```

AST · строки 132–143

```
134 Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Ptr = MakeShareable(icu::DateFormat::createDateTimeInstance(icu::DateFormat::kDefault, icu::DateFormat::kDefault, ICULocale));
135 Если (!ensureAlwaysMsgf(Ptr, TEXT("Creating a date-time format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
137   Записывает в Ptr значение MakeShareable(icu::DateFormat::createDateTimeInstance(icu::DateFormat::kDefault, icu::DateFormat::kDefault, GetInvariantLocale()))
138   Вызывает check(Ptr)
140 Вызывает Ptr->adoptTimeZone(icu::TimeZone::createDefault())
141 Вызывает Ptr->setNumberFormat(ICUDecimalFormat)
142 Возвращает Ptr.ToSharedRef()
```

<a id="sym-1194915"></a>

## ICUPluralFormToUE

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 146 · function

```
ETextPluralForm ICUPluralFormToUE(const icu::UnicodeString & InICUTag)
```

AST · строки 146–182

```
148 Объявляет — static const icu::UnicodeString ZeroStr("zero");
149 Объявляет — static const icu::UnicodeString OneStr("one");
150 Объявляет — static const icu::UnicodeString TwoStr("two");
151 Объявляет — static const icu::UnicodeString FewStr("few");
152 Объявляет — static const icu::UnicodeString ManyStr("many");
153 Объявляет — static const icu::UnicodeString OtherStr("other");
155 Если (InICUTag == ZeroStr)
157   Возвращает ETextPluralForm::Zero
159 Если (InICUTag == OneStr)
161   Возвращает ETextPluralForm::One
163 Если (InICUTag == TwoStr)
165   Возвращает ETextPluralForm::Two
167 Если (InICUTag == FewStr)
169   Возвращает ETextPluralForm::Few
171 Если (InICUTag == ManyStr)
173   Возвращает ETextPluralForm::Many
175 Если (InICUTag == OtherStr)
177   Возвращает ETextPluralForm::Other
180 Вызывает ensureAlwaysMsgf(false, TEXT("Unknown ICU plural form tag! Returning 'other'."))
181 Возвращает ETextPluralForm::Other
```

<a id="sym-1194916"></a>

## ICUPluralRulesToUEValidPluralForms

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 184 · function

```
TArray<ETextPluralForm> ICUPluralRulesToUEValidPluralForms(const icu::PluralRules * InICUPluralRules)
```

AST · строки 184–204

```
186 Вызывает check(InICUPluralRules)
188 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
189 Объявляет — icu::StringEnumeration* ICUAvailablePluralForms = InICUPluralRules->getKeywords(ICUStatus);
191 Объявляет — TArray<ETextPluralForm> UEPluralForms;
193 Если (ICUAvailablePluralForms)
195   Цикл с условием — while (const icu::UnicodeString* ICUTag = ICUAvailablePluralForms->snext(ICUStatus))
197     Вызывает UEPluralForms.Add(ICUPluralFormToUE(*ICUTag))
199   Операция — delete ICUAvailablePluralForms
202 Вызывает UEPluralForms.Sort()
203 Возвращает UEPluralForms
```

<a id="sym-1194917"></a>

## FICUCultureImplementation::FICUCultureImplementation

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 206 · function

```
FICUCultureImplementation::FICUCultureImplementation(const FString & LocaleName)
```

AST · строки 206–240

```
207 Инициализирует — : ICULocale( TCHAR_TO_ANSI( *LocaleName ) )
212 Вызывает AutoRTFM::UnreachableIfClosed("Cannot construct `FICUCultureImplementation` in the closed!")
214 Если (ICULocale.isBogus())
216   Записывает в ICULocale значение GetInvariantLocale()
219 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
220 Записывает в ICUCardinalPluralRules значение icu::PluralRules::forLocale(ICULocale, UPLURAL_TYPE_CARDINAL, ICUStatus)
221 Если (!ensureAlwaysMsgf(U_SUCCESS(ICUStatus) && ICUCardinalPluralRules, TEXT("Creating a cardinal plural rules object failed using locale %s. Perhaps this locale has no data."), *LocaleName))
223   Записывает в ICUStatus значение U_ZERO_ERROR
224   Записывает в ICUCardinalPluralRules значение icu::PluralRules::forLocale(GetInvariantLocale(), UPLURAL_TYPE_CARDINAL, ICUStatus)
225   Вызывает check(ICUCardinalPluralRules)
227 Записывает в UEAvailableCardinalPluralForms значение ICUPluralRulesToUEValidPluralForms(ICUCardinalPluralRules)
230 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
231 Записывает в ICUOrdinalPluralRules значение icu::PluralRules::forLocale(ICULocale, UPLURAL_TYPE_ORDINAL, ICUStatus)
232 Если (!ensureAlwaysMsgf(U_SUCCESS(ICUStatus) && ICUOrdinalPluralRules, TEXT("Creating an ordinal plural rules object failed using locale %s. Perhaps this locale has no data."), *LocaleName))
234   Записывает в ICUStatus значение U_ZERO_ERROR
235   Записывает в ICUOrdinalPluralRules значение icu::PluralRules::forLocale(GetInvariantLocale(), UPLURAL_TYPE_ORDINAL, ICUStatus)
236   Вызывает check(ICUOrdinalPluralRules)
238 Записывает в UEAvailableOrdinalPluralForms значение ICUPluralRulesToUEValidPluralForms(ICUOrdinalPluralRules)
```

<a id="sym-1194918"></a>

## FICUCultureImplementation::GetDisplayName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 242 · function

```
FString FICUCultureImplementation::GetDisplayName() const
```

AST · строки 242–247

```
244 Объявляет — icu::UnicodeString ICUResult;
245 Вызывает ICULocale.getDisplayName(ICUResult)
246 Возвращает ICUUtilities::ConvertString(ICUResult)
```

<a id="sym-1194919"></a>

## FICUCultureImplementation::GetEnglishName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 249 · function

```
FString FICUCultureImplementation::GetEnglishName() const
```

AST · строки 249–254

```
251 Объявляет — icu::UnicodeString ICUResult;
252 Вызывает ICULocale.getDisplayName(icu::Locale("en"), ICUResult)
253 Возвращает ICUUtilities::ConvertString(ICUResult)
```

<a id="sym-1194920"></a>

## FICUCultureImplementation::GetKeyboardLayoutId

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 256 · function

```
int FICUCultureImplementation::GetKeyboardLayoutId() const
```

AST · строки 256–259

```
258 Возвращает 0
```

<a id="sym-1194921"></a>

## FICUCultureImplementation::GetLCID

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 261 · function

```
int FICUCultureImplementation::GetLCID() const
```

Возвращает результат ICULocale.getLCID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает ICULocale.getLCID()
```

<a id="sym-1194922"></a>

## FICUCultureImplementation::GetCanonicalName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 266 · function

```
FString FICUCultureImplementation::GetCanonicalName(const FString & Name,FInternationalization & I18N)
```

AST · строки 266–269

```
268 Возвращает ICUUtilities::GetCanonicalCultureName(Name, TEXT("en-US-POSIX"), I18N)
```

<a id="sym-1194923"></a>

## FICUCultureImplementation::GetName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 271 · function

```
FString FICUCultureImplementation::GetName() const
```

AST · строки 271–277

```
274 Объявляет — FString Result = ICULocale.getName();
275 Вызывает Result.ReplaceCharInline(TEXT('_'), TEXT('-'), ESearchCase::CaseSensitive)
276 Возвращает Result
```

<a id="sym-1194924"></a>

## FICUCultureImplementation::GetNativeName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 279 · function

```
FString FICUCultureImplementation::GetNativeName() const
```

AST · строки 279–284

```
281 Объявляет — icu::UnicodeString ICUResult;
282 Вызывает ICULocale.getDisplayName(ICULocale, ICUResult)
283 Возвращает ICUUtilities::ConvertString(ICUResult)
```

<a id="sym-1194925"></a>

## FICUCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 286 · function

```
FString FICUCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName() const
```

AST · строки 286–302

```
288 Объявляет — FString Result( ICULocale.getISO3Language() );
292 Если (Result == TEXT("eng"))
294   Записывает в Result значение TEXT("INT")
296 Иначе
298   Записывает в Result значение Result.ToUpper()
301 Возвращает Result
```

<a id="sym-1194926"></a>

## FICUCultureImplementation::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 304 · function

```
FString FICUCultureImplementation::GetThreeLetterISOLanguageName() const
```

Возвращает результат ICULocale.getISO3Language без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает ICULocale.getISO3Language()
```

<a id="sym-1194927"></a>

## FICUCultureImplementation::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 309 · function

```
FString FICUCultureImplementation::GetTwoLetterISOLanguageName() const
```

Возвращает результат ICULocale.getLanguage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает ICULocale.getLanguage()
```

<a id="sym-1194928"></a>

## FICUCultureImplementation::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 314 · function

```
FString FICUCultureImplementation::GetNativeLanguage() const
```

AST · строки 314–331

```
316 Объявляет — icu::UnicodeString ICUNativeLanguage;
317 Вызывает ICULocale.getDisplayLanguage(ICULocale, ICUNativeLanguage)
318 Объявляет — FString NativeLanguage;
319 Вызывает ICUUtilities::ConvertString(ICUNativeLanguage, NativeLanguage)
321 Объявляет — icu::UnicodeString ICUNativeScript;
322 Вызывает ICULocale.getDisplayScript(ICULocale, ICUNativeScript)
323 Объявляет — FString NativeScript;
324 Вызывает ICUUtilities::ConvertString(ICUNativeScript, NativeScript)
326 Если ( !NativeScript.IsEmpty() )
328   Возвращает NativeLanguage + TEXT(" (") + NativeScript + TEXT(")")
330 Возвращает NativeLanguage
```

<a id="sym-1194929"></a>

## FICUCultureImplementation::GetRegion

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 333 · function

```
FString FICUCultureImplementation::GetRegion() const
```

Возвращает результат ICULocale.getCountry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает ICULocale.getCountry()
```

<a id="sym-1194930"></a>

## FICUCultureImplementation::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 338 · function

```
FString FICUCultureImplementation::GetNativeRegion() const
```

AST · строки 338–355

```
340 Объявляет — icu::UnicodeString ICUNativeCountry;
341 Вызывает ICULocale.getDisplayCountry(ICULocale, ICUNativeCountry)
342 Объявляет — FString NativeCountry;
343 Вызывает ICUUtilities::ConvertString(ICUNativeCountry, NativeCountry)
345 Объявляет — icu::UnicodeString ICUNativeVariant;
346 Вызывает ICULocale.getDisplayVariant(ICULocale, ICUNativeVariant)
347 Объявляет — FString NativeVariant;
348 Вызывает ICUUtilities::ConvertString(ICUNativeVariant, NativeVariant)
350 Если ( !NativeVariant.IsEmpty() )
352   Возвращает NativeCountry + TEXT(", ") + NativeVariant
354 Возвращает NativeCountry
```

<a id="sym-1194931"></a>

## FICUCultureImplementation::GetScript

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 357 · function

```
FString FICUCultureImplementation::GetScript() const
```

Возвращает результат ICULocale.getScript без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает ICULocale.getScript()
```

<a id="sym-1194932"></a>

## FICUCultureImplementation::GetVariant

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 362 · function

```
FString FICUCultureImplementation::GetVariant() const
```

Возвращает результат ICULocale.getVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает ICULocale.getVariant()
```

<a id="sym-1194933"></a>

## FICUCultureImplementation::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 367 · function

```
bool FICUCultureImplementation::IsRightToLeft() const
```

AST · строки 367–374

```
369 Ветка препроцессора — #if WITH_ICU_V64 || WITH_ICU_V78
370   Возвращает ICULocale.isRightToLeft() != 0
371   Ветка препроцессора — #else
372     Возвращает false
```

<a id="sym-1194934"></a>

## FICUCultureImplementation::GetBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 376 · function

```
TSharedRef<const icu::BreakIterator> FICUCultureImplementation::GetBreakIterator(const EBreakIteratorType Type)
```

AST · строки 376–410

```
378 Объявляет — TSharedPtr<const icu::BreakIterator> Result;
380 Выбор ветви — switch (Type)
382   Ветка EBreakIteratorType::Grapheme
384     Записывает в Result значение ICUGraphemeBreakIterator.IsValid() ? ICUGraphemeBreakIterator : ( ICUGraphemeBreakIterator = CreateBreakIterator(ICULocale, Type) )
386     Выходит из ближайшего цикла или switch — break;
387   Ветка EBreakIteratorType::Word
389     Записывает в Result значение ICUWordBreakIterator.IsValid() ? ICUWordBreakIterator : ( ICUWordBreakIterator = CreateBreakIterator(ICULocale, Type) )
391     Выходит из ближайшего цикла или switch — break;
392   Ветка EBreakIteratorType::Line
394     Записывает в Result значение ICULineBreakIterator.IsValid() ? ICULineBreakIterator : ( ICULineBreakIterator = CreateBreakIterator(ICULocale, Type) )
396     Выходит из ближайшего цикла или switch — break;
397   Ветка EBreakIteratorType::Sentence
399     Записывает в Result значение ICUSentenceBreakIterator.IsValid() ? ICUSentenceBreakIterator : ( ICUSentenceBreakIterator = CreateBreakIterator(ICULocale, Type) )
401     Выходит из ближайшего цикла или switch — break;
402   Ветка EBreakIteratorType::Title
404     Записывает в Result значение ICUTitleBreakIterator.IsValid() ? ICUTitleBreakIterator : ( ICUTitleBreakIterator = CreateBreakIterator(ICULocale, Type) )
406     Выходит из ближайшего цикла или switch — break;
409 Возвращает Result.ToSharedRef()
```

<a id="sym-1194935"></a>

## FICUCultureImplementation::GetCollator

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 412 · function

```
TSharedRef<const icu::Collator,ESPMode::ThreadSafe> FICUCultureImplementation::GetCollator(const ETextComparisonLevel::Type ComparisonLevel)
```

AST · строки 412–434

```
414 Если (!ICUCollator.IsValid())
416   Записывает в ICUCollator значение CreateCollator( ICULocale )
419 Объявляет — const bool bIsDefault = (ComparisonLevel == ETextComparisonLevel::Default);
420 Объявляет — const TSharedRef<const icu::Collator, ESPMode::ThreadSafe> DefaultCollator( ICUCollator.ToSharedRef() );
421 Если (bIsDefault)
423   Возвращает DefaultCollator
425 Иначе
427   Объявляет — const TSharedRef<icu::Collator, ESPMode::ThreadSafe> Collator( DefaultCollator->clone() );
429   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
430   Вызывает Collator->setAttribute(UColAttribute::UCOL_STRENGTH, UEToICU(ComparisonLevel), ICUStatus)
432   Возвращает Collator
```

<a id="sym-1194936"></a>

## FICUCultureImplementation::GetDateTimeDecimalFormat

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 436 · function

```
TSharedRef<const icu::DecimalFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateTimeDecimalFormat()
```

AST · строки 436–482

```
438 Если (!ICUDateTimeDecimalFormat)
441   Объявляет — TSharedPtr<icu::DecimalFormat> DecimalFormatterForCulture;
443   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
444   Записывает в DecimalFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createInstance(ICULocale, ICUStatus)))
445   Если (!ensureAlwaysMsgf(DecimalFormatterForCulture, TEXT("Creating a decimal format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
447     Записывает в ICUStatus значение U_ZERO_ERROR
448     Записывает в DecimalFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createInstance(GetInvariantLocale(), ICUStatus)))
449     Вызывает check(DecimalFormatterForCulture)
455   Объявляет — const FDecimalNumberFormattingRules& NewUEDecimalNumberFormattingRules = GetDecimalNumberFormattingRules();
457   Объявляет — icu::DecimalFormatSymbols ICUDecimalSymbols = *DecimalFormatterForCulture->getDecimalFormatSymbols();
459   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kZeroDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[0], 1)), false)
460   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kOneDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[1], 1)), false)
461   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kTwoDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[2], 1)), false)
462   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kThreeDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[3], 1)), false)
463   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kFourDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[4], 1)), false)
464   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kFiveDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[5], 1)), false)
465   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kSixDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[6], 1)), false)
466   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kSevenDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[7], 1)), false)
467   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kEightDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[8], 1)), false)
468   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kNineDigitSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DigitCharacters[9], 1)), false)
470   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kGroupingSeparatorSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.GroupingSeparatorCharacter, 1)), false)
471   Вызывает ICUDecimalSymbols.setSymbol(icu::DecimalFormatSymbols::kDecimalSeparatorSymbol, ICUUtilities::ConvertString(FStringView(&NewUEDecimalNumberFormattingRules.DecimalSeparatorCharacter, 1)), false)
473   Вызывает DecimalFormatterForCulture->setDecimalFormatSymbols(ICUDecimalSymbols)
475   Вызывает DecimalFormatterForCulture->setGroupingUsed(false)
478   Записывает в ICUDateTimeDecimalFormat значение DecimalFormatterForCulture
481 Возвращает ICUDateTimeDecimalFormat.ToSharedRef()
```

<a id="sym-1194937"></a>

## FICUCultureImplementation::GetDateFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 484 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateFormatter(const EDateTimeStyle::Type DateStyle,const FString & TimeZone)
```

AST · строки 484–538

```
486 Если (!ICUDateFormat.IsValid())
488   Записывает в ICUDateFormat значение CreateDateFormat( ICULocale, *GetDateTimeDecimalFormat() )
491 Объявляет — const FString SanitizedTimezoneCode = ICUUtilities::SanitizeTimezoneCode(TimeZone);
493 Объявляет — icu::UnicodeString InputTimeZoneID;
494 Вызывает ICUUtilities::ConvertString(SanitizedTimezoneCode, InputTimeZoneID, false)
496 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> DefaultFormatter( ICUDateFormat.ToSharedRef() );
498 Объявляет — bool bIsDefaultTimeZone = SanitizedTimezoneCode.IsEmpty();
499 Если ( !bIsDefaultTimeZone )
501   Объявляет — icu::UnicodeString CanonicalInputTimeZoneID;
503   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
504   Вызывает icu::TimeZone::getCanonicalID(InputTimeZoneID, CanonicalInputTimeZoneID, ICUStatus)
507   Объявляет — icu::UnicodeString DefaultTimeZoneID;
508   Вызывает DefaultFormatter->getTimeZone().getID(DefaultTimeZoneID)
510   Объявляет — icu::UnicodeString CanonicalDefaultTimeZoneID;
512   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
513   Вызывает icu::TimeZone::getCanonicalID(DefaultTimeZoneID, CanonicalDefaultTimeZoneID, ICUStatus)
516   Записывает в bIsDefaultTimeZone значение (CanonicalInputTimeZoneID == CanonicalDefaultTimeZoneID ? true : false)
519 Объявляет — const bool bIsDefault = DateStyle == EDateTimeStyle::Default && bIsDefaultTimeZone;
523 Если (bIsDefault)
525   Возвращает DefaultFormatter
527 Иначе
529   Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Formatter = MakeShareable(icu::DateFormat::createDateInstance(UEToICU(DateStyle), ICULocale));
530   Если (!ensureAlwaysMsgf(Formatter, TEXT("Creating a date format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
532     Записывает в Formatter значение MakeShareable(icu::DateFormat::createDateInstance(UEToICU(DateStyle), GetInvariantLocale()))
533     Вызывает check(Formatter)
535   Вызывает Formatter->adoptTimeZone(bIsDefaultTimeZone ? icu::TimeZone::createDefault() : icu::TimeZone::createTimeZone(InputTimeZoneID))
536   Возвращает Formatter.ToSharedRef()
```

<a id="sym-1194938"></a>

## FICUCultureImplementation::GetTimeFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 540 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetTimeFormatter(const EDateTimeStyle::Type TimeStyle,const FString & TimeZone)
```

AST · строки 540–595

```
542 Если (!ICUTimeFormat.IsValid())
544   Записывает в ICUTimeFormat значение CreateTimeFormat( ICULocale, *GetDateTimeDecimalFormat() )
547 Объявляет — const FString SanitizedTimezoneCode = ICUUtilities::SanitizeTimezoneCode(TimeZone);
549 Объявляет — icu::UnicodeString InputTimeZoneID;
550 Вызывает ICUUtilities::ConvertString(SanitizedTimezoneCode, InputTimeZoneID, false)
552 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> DefaultFormatter( ICUTimeFormat.ToSharedRef() );
554 Объявляет — bool bIsDefaultTimeZone = SanitizedTimezoneCode.IsEmpty();
555 Если ( !bIsDefaultTimeZone )
557   Объявляет — icu::UnicodeString CanonicalInputTimeZoneID;
559   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
560   Вызывает icu::TimeZone::getCanonicalID(InputTimeZoneID, CanonicalInputTimeZoneID, ICUStatus)
563   Объявляет — icu::UnicodeString DefaultTimeZoneID;
564   Вызывает DefaultFormatter->getTimeZone().getID(DefaultTimeZoneID)
566   Объявляет — icu::UnicodeString CanonicalDefaultTimeZoneID;
568   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
569   Вызывает icu::TimeZone::getCanonicalID(DefaultTimeZoneID, CanonicalDefaultTimeZoneID, ICUStatus)
572   Записывает в bIsDefaultTimeZone значение (CanonicalInputTimeZoneID == CanonicalDefaultTimeZoneID ? true : false)
575 Объявляет — const bool bIsDefault = TimeStyle == EDateTimeStyle::Default && bIsDefaultTimeZone;
579 Если (bIsDefault)
581   Возвращает DefaultFormatter
583 Иначе
585   Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Formatter = MakeShareable(icu::DateFormat::createTimeInstance(UEToICU(TimeStyle), ICULocale));
586   Если (!ensureAlwaysMsgf(Formatter, TEXT("Creating a time format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
588     Записывает в Formatter значение MakeShareable(icu::DateFormat::createTimeInstance(UEToICU(TimeStyle), GetInvariantLocale()))
589     Вызывает check(Formatter)
591   Вызывает Formatter->adoptTimeZone(bIsDefaultTimeZone ? icu::TimeZone::createDefault() : icu::TimeZone::createTimeZone(InputTimeZoneID))
592   Вызывает Formatter->setNumberFormat(*GetDateTimeDecimalFormat())
593   Возвращает Formatter.ToSharedRef()
```

<a id="sym-1194939"></a>

## FICUCultureImplementation::GetDateTimeFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 597 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateTimeFormatter(const EDateTimeStyle::Type DateStyle,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone)
```

AST · строки 597–653

```
599 Если (!ICUDateTimeFormat.IsValid())
601   Записывает в ICUDateTimeFormat значение CreateDateTimeFormat( ICULocale, *GetDateTimeDecimalFormat() )
604 Объявляет — const FString SanitizedTimezoneCode = ICUUtilities::SanitizeTimezoneCode(TimeZone);
606 Объявляет — icu::UnicodeString InputTimeZoneID;
607 Вызывает ICUUtilities::ConvertString(SanitizedTimezoneCode, InputTimeZoneID, false)
609 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> DefaultFormatter( ICUDateTimeFormat.ToSharedRef() );
611 Объявляет — bool bIsDefaultTimeZone = SanitizedTimezoneCode.IsEmpty();
612 Если ( !bIsDefaultTimeZone )
614   Объявляет — icu::UnicodeString CanonicalInputTimeZoneID;
616   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
617   Вызывает icu::TimeZone::getCanonicalID(InputTimeZoneID, CanonicalInputTimeZoneID, ICUStatus)
620   Объявляет — icu::UnicodeString DefaultTimeZoneID;
621   Вызывает DefaultFormatter->getTimeZone().getID(DefaultTimeZoneID)
623   Объявляет — icu::UnicodeString CanonicalDefaultTimeZoneID;
625   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
626   Вызывает icu::TimeZone::getCanonicalID(DefaultTimeZoneID, CanonicalDefaultTimeZoneID, ICUStatus)
629   Записывает в bIsDefaultTimeZone значение (CanonicalInputTimeZoneID == CanonicalDefaultTimeZoneID ? true : false)
632 Объявляет — const bool bIsDefault = DateStyle == EDateTimeStyle::Default && TimeStyle == EDateTimeStyle::Default && bIsDefaultTimeZone;
637 Если (bIsDefault)
639   Возвращает DefaultFormatter
641 Иначе
643   Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Formatter = MakeShareable(icu::DateFormat::createDateTimeInstance(UEToICU(DateStyle), UEToICU(TimeStyle), ICULocale));
644   Если (!ensureAlwaysMsgf(Formatter, TEXT("Creating a date-time format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
646     Записывает в Formatter значение MakeShareable(icu::DateFormat::createDateTimeInstance(UEToICU(DateStyle), UEToICU(TimeStyle), GetInvariantLocale()))
647     Вызывает check(Formatter)
649   Вызывает Formatter->adoptTimeZone(bIsDefaultTimeZone ? icu::TimeZone::createDefault() : icu::TimeZone::createTimeZone(InputTimeZoneID))
650   Вызывает Formatter->setNumberFormat(*GetDateTimeDecimalFormat())
651   Возвращает Formatter.ToSharedRef()
```

<a id="sym-1194940"></a>

## FICUCultureImplementation::GetDateTimeFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 655 · function

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateTimeFormatter(const FString & CustomPattern,const FString & TimeZone)
```

AST · строки 655–729

```
657 Ветка препроцессора — #if WITH_ICU_V64 || WITH_ICU_V78
660   Объявляет — auto DateTimePatternToICUSkeleton = [](const TCHAR* Format) -> FString { TStringBuilder<32> Result; while (*Format != TCHAR('\0')) { if ((*Format == TCHAR('%')) && (*(++Format) != TCHAR('\0'))) { switch (*Format) { case TCHAR('a'): Result.Append(TEXT("EEE")); break; case TCHAR('A'): Result.Append(TEXT("EEEE")); break; case TCHAR('w'): Result.Append(TEXT("e")); break; case TCHAR('y'): Result.Append(TEXT("yy")); break; case TCHAR('Y'): Result.Append(TEXT("yyyy")); break; case TCHAR('b'): Result.Append(TEXT("MMM")); break; case TCHAR('B'): Result.Append(TEXT("MMMM")); break; case TCHAR('m'): Result.Append(TEXT("MM")); break; case TCHAR('d'): Result.Append(TEXT("dd")); break; case TCHAR('e'): Result.Append(TEXT("d")); break; case TCHAR('l'): Result.Append(TEXT("h")); break; case TCHAR('I'): Result.Append(TEXT("hh")); break; case TCHAR('H'): Result.Append(TEXT("HH")); break; case TCHAR('M'): Result.Append(TEXT("mm")); break; case TCHAR('S'): Result.Append(TEXT("ss")); break; case TCHAR('p'): Result.Append(TEXT("a")); break; case TCHAR('P'): Result.Append(TEXT("a")); break; case TCHAR('j'): Result.Append(TEXT("D")); break; default: Result.AppendChar(*Format); } } else { Result.AppendChar(*Format); } // move to the next one Format++; } return Result.ToString(); };
703   Объявляет — const FString DateTimeSkeleton = DateTimePatternToICUSkeleton(*CustomPattern);
705   Объявляет — TSharedPtr<icu::DateFormat, ESPMode::ThreadSafe> Formatter;
707   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
708   Записывает в Formatter значение MakeShareable(icu::DateFormat::createInstanceForSkeleton(ICUUtilities::ConvertString(DateTimeSkeleton), ICULocale, ICUStatus))
709   Если (!Formatter)
711     Записывает в ICUStatus значение U_ZERO_ERROR
712     Записывает в Formatter значение MakeShareable(icu::DateFormat::createInstanceForSkeleton(ICUUtilities::ConvertString(DateTimeSkeleton), GetInvariantLocale(), ICUStatus))
716   Если (Formatter)
718     Объявляет — const FString SanitizedTimezoneCode = ICUUtilities::SanitizeTimezoneCode(TimeZone);
719     Вызывает Formatter->adoptTimeZone(SanitizedTimezoneCode.IsEmpty() ? icu::TimeZone::createDefault() : icu::TimeZone::createTimeZone(ICUUtilities::ConvertString(SanitizedTimezoneCode, false)))
721     Вызывает Formatter->setNumberFormat(*GetDateTimeDecimalFormat())
723     Возвращает Formatter.ToSharedRef()
728 Возвращает GetDateTimeFormatter(EDateTimeStyle::Default, EDateTimeStyle::Default, TimeZone)
```

<a id="sym-1194941"></a>

## FICUCultureImplementation::GetDateTimeFormatter::__anona10fe4150302

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 661 · function

```
FString FICUCultureImplementation::GetDateTimeFormatter::__anona10fe4150302(const TCHAR* Format)
```

Лямбда AST · строки 661–701

```
660 Захват лямбды — []
662 Объявляет — TStringBuilder<32> Result;
664 Цикл с условием — while (*Format != TCHAR('\0'))
666   Если ((*Format == TCHAR('%')) && (*(++Format) != TCHAR('\0')))
668     Выбор ветви — switch (*Format)
670       Ветка TCHAR('a')
670         Вызывает Result.Append(TEXT("EEE"))
670         Выходит из ближайшего цикла или switch — break;
671       Ветка TCHAR('A')
671         Вызывает Result.Append(TEXT("EEEE"))
671         Выходит из ближайшего цикла или switch — break;
672       Ветка TCHAR('w')
672         Вызывает Result.Append(TEXT("e"))
672         Выходит из ближайшего цикла или switch — break;
673       Ветка TCHAR('y')
673         Вызывает Result.Append(TEXT("yy"))
673         Выходит из ближайшего цикла или switch — break;
674       Ветка TCHAR('Y')
674         Вызывает Result.Append(TEXT("yyyy"))
674         Выходит из ближайшего цикла или switch — break;
675       Ветка TCHAR('b')
675         Вызывает Result.Append(TEXT("MMM"))
675         Выходит из ближайшего цикла или switch — break;
676       Ветка TCHAR('B')
676         Вызывает Result.Append(TEXT("MMMM"))
676         Выходит из ближайшего цикла или switch — break;
677       Ветка TCHAR('m')
677         Вызывает Result.Append(TEXT("MM"))
677         Выходит из ближайшего цикла или switch — break;
678       Ветка TCHAR('d')
678         Вызывает Result.Append(TEXT("dd"))
678         Выходит из ближайшего цикла или switch — break;
679       Ветка TCHAR('e')
679         Вызывает Result.Append(TEXT("d"))
679         Выходит из ближайшего цикла или switch — break;
680       Ветка TCHAR('l')
680         Вызывает Result.Append(TEXT("h"))
680         Выходит из ближайшего цикла или switch — break;
681       Ветка TCHAR('I')
681         Вызывает Result.Append(TEXT("hh"))
681         Выходит из ближайшего цикла или switch — break;
682       Ветка TCHAR('H')
682         Вызывает Result.Append(TEXT("HH"))
682         Выходит из ближайшего цикла или switch — break;
683       Ветка TCHAR('M')
683         Вызывает Result.Append(TEXT("mm"))
683         Выходит из ближайшего цикла или switch — break;
684       Ветка TCHAR('S')
684         Вызывает Result.Append(TEXT("ss"))
684         Выходит из ближайшего цикла или switch — break;
685       Ветка TCHAR('p')
685         Вызывает Result.Append(TEXT("a"))
685         Выходит из ближайшего цикла или switch — break;
686       Ветка TCHAR('P')
686         Вызывает Result.Append(TEXT("a"))
686         Выходит из ближайшего цикла или switch — break;
687       Ветка TCHAR('j')
687         Вызывает Result.Append(TEXT("D"))
687         Выходит из ближайшего цикла или switch — break;
688       Ветка default
688         Вызывает Result.AppendChar(*Format)
691   Иначе
693     Вызывает Result.AppendChar(*Format)
697   Операция — Format++
700 Возвращает Result.ToString()
```

<a id="sym-1194942"></a>

## __anona10fe4150411::ExtractNumberFormattingRulesFromICUDecimalFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 734 · function

```
FDecimalNumberFormattingRules __anona10fe4150411::ExtractNumberFormattingRulesFromICUDecimalFormatter(icu::Locale & InICULocale,icu::DecimalFormat & InICUDecimalFormat)
```

AST · строки 734–834

```
736 Объявляет — FDecimalNumberFormattingRules NewUEDecimalNumberFormattingRules;
739 Вызывает NewUEDecimalNumberFormattingRules.CultureDefaultFormattingOptions .SetUseGrouping(InICUDecimalFormat.isGroupingUsed() != 0) .SetRoundingMode(ICUToUE(InICUDecimalFormat.getRoundingMode())) .SetMinimumIntegralDigits(InICUDecimalFormat.getMinimumIntegerDigits()) .SetMaximumIntegralDigits(InICUDecimalFormat.getMaximumIntegerDigits()) .SetMinimumFractionalDigits(InICUDecimalFormat.getMinimumFractionDigits()) .SetMaximumFractionalDigits(InICUDecimalFormat.getMaximumFractionDigits())
749 Вызывает InICUDecimalFormat.setGroupingUsed(true)
751 Объявляет — auto ExtractFormattingSymbolAsCharacter = [&](icu::DecimalFormatSymbols::ENumberFormatSymbol InSymbolToExtract, const TCHAR InFallbackChar) -> TCHAR { const icu::UnicodeString& ICUSymbolString = InICUDecimalFormat.getDecimalFormatSymbols()->getConstSymbol(InSymbolToExtract); check(ICUSymbolString.length() <= 2); // Some cultures use characters outside of the BMP which present as a surrogate pair on platforms using UTF-16 TCHAR // We need to update this code to use FString or UTF32CHAR for these symbols (see UE-83143), but for now we just use the fallback if we find a surrogate pair return ICUSymbolString.length() == 1 ? static_cast<TCHAR>(ICUSymbolString.charAt(0)) : InFallbackChar; };
763 Объявляет — icu::UnicodeString ScratchICUString;
766 Записывает в NewUEDecimalNumberFormattingRules.NaNString значение ICUUtilities::ConvertString(InICUDecimalFormat.getDecimalFormatSymbols()->getConstSymbol(icu::DecimalFormatSymbols::kNaNSymbol))
767 Записывает в NewUEDecimalNumberFormattingRules.NegativePrefixString значение ICUUtilities::ConvertString(InICUDecimalFormat.getNegativePrefix(ScratchICUString))
768 Записывает в NewUEDecimalNumberFormattingRules.NegativeSuffixString значение ICUUtilities::ConvertString(InICUDecimalFormat.getNegativeSuffix(ScratchICUString))
769 Записывает в NewUEDecimalNumberFormattingRules.PositivePrefixString значение ICUUtilities::ConvertString(InICUDecimalFormat.getPositivePrefix(ScratchICUString))
770 Записывает в NewUEDecimalNumberFormattingRules.PositiveSuffixString значение ICUUtilities::ConvertString(InICUDecimalFormat.getPositiveSuffix(ScratchICUString))
771 Записывает в NewUEDecimalNumberFormattingRules.PlusString значение ICUUtilities::ConvertString(InICUDecimalFormat.getDecimalFormatSymbols()->getConstSymbol(icu::DecimalFormatSymbols::kPlusSignSymbol))
772 Записывает в NewUEDecimalNumberFormattingRules.MinusString значение ICUUtilities::ConvertString(InICUDecimalFormat.getDecimalFormatSymbols()->getConstSymbol(icu::DecimalFormatSymbols::kMinusSignSymbol))
773 Записывает в NewUEDecimalNumberFormattingRules.GroupingSeparatorCharacter значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kGroupingSeparatorSymbol, TEXT(','))
774 Записывает в NewUEDecimalNumberFormattingRules.DecimalSeparatorCharacter значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kDecimalSeparatorSymbol, TEXT('.'))
775 Записывает в NewUEDecimalNumberFormattingRules.PrimaryGroupingSize значение static_cast<uint8>(InICUDecimalFormat.getGroupingSize())
776 Записывает в NewUEDecimalNumberFormattingRules.SecondaryGroupingSize значение (InICUDecimalFormat.getSecondaryGroupingSize() < 1) ? NewUEDecimalNumberFormattingRules.PrimaryGroupingSize : static_cast<uint8>(InICUDecimalFormat.getSecondaryGroupingSize())
779 Ветка препроцессора — #if WITH_ICU_V64 || WITH_ICU_V78
780   Записывает в NewUEDecimalNumberFormattingRules.MinimumGroupingDigits значение static_cast<uint8>(FMath::Max(InICUDecimalFormat.getMinimumGroupingDigits(), 1))
783 Если (CVarUseLocaleSpecificDigitCharacters.AsVariable()->GetBool())
785   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[0] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kZeroDigitSymbol, TEXT('0'))
786   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[1] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kOneDigitSymbol, TEXT('1'))
787   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[2] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kTwoDigitSymbol, TEXT('2'))
788   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[3] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kThreeDigitSymbol, TEXT('3'))
789   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[4] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kFourDigitSymbol, TEXT('4'))
790   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[5] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kFiveDigitSymbol, TEXT('5'))
791   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[6] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kSixDigitSymbol, TEXT('6'))
792   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[7] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kSevenDigitSymbol, TEXT('7'))
793   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[8] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kEightDigitSymbol, TEXT('8'))
794   Записывает в NewUEDecimalNumberFormattingRules.DigitCharacters[9] значение ExtractFormattingSymbolAsCharacter(icu::DecimalFormatSymbols::kNineDigitSymbol, TEXT('9'))
796 Иначе
798   Объявляет — auto ReplaceLocaleSeparatorWithSuitableEquivalent = [](TCHAR& InOutSeparatorCharacter) { switch (InOutSeparatorCharacter) { case TEXT('\u066B'): // Arabic decimal separator InOutSeparatorCharacter = TEXT('.'); break; case TEXT('\u066C'): // Arabic group separator InOutSeparatorCharacter = TEXT(','); break; default: break; } };
813   Вызывает ReplaceLocaleSeparatorWithSuitableEquivalent(NewUEDecimalNumberFormattingRules.GroupingSeparatorCharacter)
814   Вызывает ReplaceLocaleSeparatorWithSuitableEquivalent(NewUEDecimalNumberFormattingRules.DecimalSeparatorCharacter)
817 Если (FCStringAnsi::Strcmp(InICULocale.getLanguage(), "es") == 0)
820   Если (CVarSpanishUsesRAENumberFormat.AsVariable()->GetBool())
822     Записывает в NewUEDecimalNumberFormattingRules.GroupingSeparatorCharacter значение TEXT('\u00A0')
823     Записывает в NewUEDecimalNumberFormattingRules.DecimalSeparatorCharacter значение TEXT(',')
827   Если (CVarSpanishUsesMinTwoGrouping.AsVariable()->GetBool())
829     Записывает в NewUEDecimalNumberFormattingRules.MinimumGroupingDigits значение 2
833 Возвращает NewUEDecimalNumberFormattingRules
```

<a id="sym-1194943"></a>

## __anona10fe4150411::ExtractNumberFormattingRulesFromICUDecimalFormatter::__anona10fe4150502

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 752 · function

```
TCHAR __anona10fe4150411::ExtractNumberFormattingRulesFromICUDecimalFormatter::__anona10fe4150502(icu::DecimalFormatSymbols::ENumberFormatSymbol InSymbolToExtract, const TCHAR InFallbackChar)
```

Лямбда AST · строки 752–761

```
751 Захват лямбды — [&]
753 Объявляет — const icu::UnicodeString& ICUSymbolString = InICUDecimalFormat.getDecimalFormatSymbols()->getConstSymbol(InSymbolToExtract);
754 Вызывает check(ICUSymbolString.length() <= 2)
758 Возвращает ICUSymbolString.length() == 1 ? static_cast<TCHAR>(ICUSymbolString.charAt(0)) : InFallbackChar
```

<a id="sym-1194944"></a>

## __anona10fe4150411::ExtractNumberFormattingRulesFromICUDecimalFormatter::__anona10fe4150602

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 799 · function

```
__anona10fe4150411::ExtractNumberFormattingRulesFromICUDecimalFormatter::__anona10fe4150602(TCHAR& InOutSeparatorCharacter)
```

Лямбда AST · строки 799–811

```
798 Захват лямбды — []
800 Выбор ветви — switch (InOutSeparatorCharacter)
802   Ветка TEXT('\u066B')
803     Записывает в InOutSeparatorCharacter значение TEXT('.')
804     Выходит из ближайшего цикла или switch — break;
805   Ветка TEXT('\u066C')
806     Записывает в InOutSeparatorCharacter значение TEXT(',')
807     Выходит из ближайшего цикла или switch — break;
808   Ветка default
809     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1194945"></a>

## FICUCultureImplementation::GetDecimalNumberFormattingRules

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 838 · function

```
const FDecimalNumberFormattingRules & FICUCultureImplementation::GetDecimalNumberFormattingRules()
```

Границы Ctags · строки 838–871

```
840 Если (UEDecimalNumberFormattingRules.IsValid())
842   Возвращает *UEDecimalNumberFormattingRules
846 Объявляет — TSharedPtr<icu::DecimalFormat> DecimalFormatterForCulture;
848 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
849 Записывает в DecimalFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createInstance(ICULocale, ICUStatus)))
850 Если (!ensureAlwaysMsgf(DecimalFormatterForCulture, TEXT("Creating a decimal format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
852   Записывает в ICUStatus значение U_ZERO_ERROR
853   Записывает в DecimalFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createInstance(GetInvariantLocale(), ICUStatus)))
854   Вызывает check(DecimalFormatterForCulture)
858 Объявляет — const FDecimalNumberFormattingRules NewUEDecimalNumberFormattingRules = ExtractNumberFormattingRulesFromICUDecimalFormatter(ICULocale, *DecimalFormatterForCulture);
862 Объявляет — FScopeLock PtrLock(&UEDecimalNumberFormattingRulesCS);
864 Если (!UEDecimalNumberFormattingRules.IsValid())
866   Записывает в UEDecimalNumberFormattingRules значение MakeShared<FDecimalNumberFormattingRules, ESPMode::ThreadSafe>(NewUEDecimalNumberFormattingRules)
870 Возвращает *UEDecimalNumberFormattingRules
```

<a id="sym-1194946"></a>

## FICUCultureImplementation::GetPercentFormattingRules

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 873 · function

```
const FDecimalNumberFormattingRules & FICUCultureImplementation::GetPercentFormattingRules()
```

Границы Ctags · строки 873–906

```
875 Если (UEPercentFormattingRules.IsValid())
877   Возвращает *UEPercentFormattingRules
881 Объявляет — TSharedPtr<icu::DecimalFormat> PercentFormatterForCulture;
883 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
884 Записывает в PercentFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createPercentInstance(ICULocale, ICUStatus)))
885 Если (!ensureAlwaysMsgf(PercentFormatterForCulture, TEXT("Creating a percent format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
887   Записывает в ICUStatus значение U_ZERO_ERROR
888   Записывает в PercentFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createPercentInstance(GetInvariantLocale(), ICUStatus)))
889   Вызывает check(PercentFormatterForCulture)
893 Объявляет — const FDecimalNumberFormattingRules NewUEPercentFormattingRules = ExtractNumberFormattingRulesFromICUDecimalFormatter(ICULocale, *PercentFormatterForCulture);
897 Объявляет — FScopeLock PtrLock(&UEPercentFormattingRulesCS);
899 Если (!UEPercentFormattingRules.IsValid())
901   Записывает в UEPercentFormattingRules значение MakeShared<FDecimalNumberFormattingRules, ESPMode::ThreadSafe>(NewUEPercentFormattingRules)
905 Возвращает *UEPercentFormattingRules
```

<a id="sym-1194947"></a>

## FICUCultureImplementation::GetCurrencyFormattingRules

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 908 · function

```
const FDecimalNumberFormattingRules & FICUCultureImplementation::GetCurrencyFormattingRules(const FString & InCurrencyCode)
```

Границы Ctags · строки 908–1008

```
910 Объявляет — const FString SanitizedCurrencyCode = ICUUtilities::SanitizeCurrencyCode(InCurrencyCode);
911 Объявляет — const bool bUseDefaultFormattingRules = SanitizedCurrencyCode.IsEmpty();
913 Если (bUseDefaultFormattingRules)
915   Если (UECurrencyFormattingRules.IsValid())
917     Возвращает *UECurrencyFormattingRules
920 Иначе
922   Объявляет — FScopeLock MapLock(&UEAlternateCurrencyFormattingRulesCS);
924   Объявляет — TSharedPtr<const FDecimalNumberFormattingRules> FoundUEAlternateCurrencyFormattingRules = UEAlternateCurrencyFormattingRules.FindRef(SanitizedCurrencyCode);
925   Если (FoundUEAlternateCurrencyFormattingRules.IsValid())
927     Возвращает *FoundUEAlternateCurrencyFormattingRules
932 Объявляет — TSharedPtr<icu::DecimalFormat> CurrencyFormatterForCulture;
934 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
935 Записывает в CurrencyFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createCurrencyInstance(ICULocale, ICUStatus)))
936 Если (!ensureAlwaysMsgf(CurrencyFormatterForCulture, TEXT("Creating a currency format object failed using locale %s. Perhaps this locale has no data."), StringCast<TCHAR>(ICULocale.getName()).Get()))
938   Записывает в ICUStatus значение U_ZERO_ERROR
939   Записывает в CurrencyFormatterForCulture значение MakeShareable(static_cast<icu::DecimalFormat*>(icu::NumberFormat::createCurrencyInstance(GetInvariantLocale(), ICUStatus)))
940   Вызывает check(CurrencyFormatterForCulture)
944 Если (!bUseDefaultFormattingRules)
947   Объявляет — icu::UnicodeString ICUCurrencyCode = ICUUtilities::ConvertString(SanitizedCurrencyCode);
948   Вызывает CurrencyFormatterForCulture->setCurrency(ICUCurrencyCode.getBuffer())
951 Объявляет — auto FixPrefixFormat = [](FString& InOutCurrencyPrefix) { const int32 PrefixLen = InOutCurrencyPrefix.Len(); if (PrefixLen >= 3 && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencyPrefix[PrefixLen - 1]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencyPrefix[PrefixLen - 2]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencyPrefix[PrefixLen - 3])) { InOutCurrencyPrefix.AppendChar(TEXT('\u00A0')); // No-break space } };
960 Объявляет — auto FixSuffixFormat = [](FString& InOutCurrencySuffix) { const int32 SuffixLen = InOutCurrencySuffix.Len(); if (SuffixLen >= 3 && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencySuffix[0]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencySuffix[1]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencySuffix[2])) { InOutCurrencySuffix.InsertAt(0, TEXT('\u00A0')); // No-break space } };
969 Объявляет — FDecimalNumberFormattingRules NewUECurrencyFormattingRules = ExtractNumberFormattingRulesFromICUDecimalFormatter(ICULocale, *CurrencyFormatterForCulture);
974 Вызывает FixPrefixFormat(NewUECurrencyFormattingRules.PositivePrefixString)
975 Вызывает FixPrefixFormat(NewUECurrencyFormattingRules.NegativePrefixString)
976 Вызывает FixSuffixFormat(NewUECurrencyFormattingRules.PositiveSuffixString)
977 Вызывает FixSuffixFormat(NewUECurrencyFormattingRules.NegativeSuffixString)
979 Если (bUseDefaultFormattingRules)
983   Объявляет — FScopeLock PtrLock(&UECurrencyFormattingRulesCS);
985   Если (!UECurrencyFormattingRules.IsValid())
987     Записывает в UECurrencyFormattingRules значение MakeShared<FDecimalNumberFormattingRules, ESPMode::ThreadSafe>(MoveTemp(NewUECurrencyFormattingRules))
991   Возвращает *UECurrencyFormattingRules
993 Иначе
995   Объявляет — FScopeLock MapLock(&UEAlternateCurrencyFormattingRulesCS);
998   Объявляет — TSharedPtr<const FDecimalNumberFormattingRules> FoundUEAlternateCurrencyFormattingRules = UEAlternateCurrencyFormattingRules.FindRef(SanitizedCurrencyCode);
999   Если (FoundUEAlternateCurrencyFormattingRules.IsValid())
1001     Возвращает *FoundUEAlternateCurrencyFormattingRules
1004   Записывает в FoundUEAlternateCurrencyFormattingRules значение MakeShared<FDecimalNumberFormattingRules>(MoveTemp(NewUECurrencyFormattingRules))
1005   Вызывает UEAlternateCurrencyFormattingRules.Add(SanitizedCurrencyCode, FoundUEAlternateCurrencyFormattingRules)
1006   Возвращает *FoundUEAlternateCurrencyFormattingRules
```

<a id="sym-1194948"></a>

## FICUCultureImplementation::GetCurrencyFormattingRules::__anona10fe4150702

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 952 · function

```
FICUCultureImplementation::GetCurrencyFormattingRules::__anona10fe4150702(FString& InOutCurrencyPrefix)
```

Лямбда AST · строки 952–958

```
951 Захват лямбды — []
953 Объявляет — const int32 PrefixLen = InOutCurrencyPrefix.Len();
954 Если (PrefixLen >= 3 && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencyPrefix[PrefixLen - 1]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencyPrefix[PrefixLen - 2]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencyPrefix[PrefixLen - 3]))
956   Вызывает InOutCurrencyPrefix.AppendChar(TEXT('\u00A0'))
```

<a id="sym-1194949"></a>

## FICUCultureImplementation::GetCurrencyFormattingRules::__anona10fe4150802

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 961 · function

```
FICUCultureImplementation::GetCurrencyFormattingRules::__anona10fe4150802(FString& InOutCurrencySuffix)
```

Лямбда AST · строки 961–967

```
960 Захват лямбды — []
962 Объявляет — const int32 SuffixLen = InOutCurrencySuffix.Len();
963 Если (SuffixLen >= 3 && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencySuffix[0]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencySuffix[1]) && ICUUtilities::IsValidCurencyCodeCharacter(InOutCurrencySuffix[2]))
965   Вызывает InOutCurrencySuffix.InsertAt(0, TEXT('\u00A0'))
```

<a id="sym-1194950"></a>

## FICUCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 1010 · function

```
ETextPluralForm FICUCultureImplementation::GetPluralForm(int32 Val,const ETextPluralType PluralType) const
```

AST · строки 1010–1018

```
1012 Вызывает checkf(Val >= 0, TEXT("GetPluralFormImpl requires a positive value"))
1014 Объявляет — const icu::PluralRules* ICUPluralRules = (PluralType == ETextPluralType::Cardinal) ? ICUCardinalPluralRules : ICUOrdinalPluralRules;
1015 Объявляет — const icu::UnicodeString ICUPluralFormTag = ICUPluralRules->select(Val);
1017 Возвращает ICUPluralFormToUE(ICUPluralFormTag)
```

<a id="sym-1194951"></a>

## FICUCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 1020 · function

```
ETextPluralForm FICUCultureImplementation::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

AST · строки 1020–1028

```
1022 Вызывает checkf(!FMath::IsNegativeOrNegativeZero(Val), TEXT("GetPluralFormImpl requires a positive value"))
1024 Объявляет — const icu::PluralRules* ICUPluralRules = (PluralType == ETextPluralType::Cardinal) ? ICUCardinalPluralRules : ICUOrdinalPluralRules;
1025 Объявляет — const icu::UnicodeString ICUPluralFormTag = ICUPluralRules->select(Val);
1027 Возвращает ICUPluralFormToUE(ICUPluralFormTag)
```

<a id="sym-1194952"></a>

## FICUCultureImplementation::GetValidPluralForms

Source/Runtime/Core/Private/Internationalization/ICUCulture.cpp, строка 1030 · function

```
const TArray<ETextPluralForm> & FICUCultureImplementation::GetValidPluralForms(const ETextPluralType PluralType) const
```

Границы Ctags · строки 1030–1033

```
1032 Возвращает (PluralType == ETextPluralType::Cardinal) ? UEAvailableCardinalPluralForms : UEAvailableOrdinalPluralForms
```

<a id="sym-1194953"></a>

## UEToICU

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 33 · function

```
UColAttributeValue UEToICU(const ETextComparisonLevel::Type ComparisonLevel)
```

AST · строки 33–61

```
35 Объявляет — UColAttributeValue Value;
36 Выбор ветви — switch(ComparisonLevel)
38   Ветка ETextComparisonLevel::Default
39     Записывает в Value значение UColAttributeValue::UCOL_DEFAULT
40     Выходит из ближайшего цикла или switch — break;
41   Ветка ETextComparisonLevel::Primary
42     Записывает в Value значение UColAttributeValue::UCOL_PRIMARY
43     Выходит из ближайшего цикла или switch — break;
44   Ветка ETextComparisonLevel::Secondary
45     Записывает в Value значение UColAttributeValue::UCOL_SECONDARY
46     Выходит из ближайшего цикла или switch — break;
47   Ветка ETextComparisonLevel::Tertiary
48     Записывает в Value значение UColAttributeValue::UCOL_TERTIARY
49     Выходит из ближайшего цикла или switch — break;
50   Ветка ETextComparisonLevel::Quaternary
51     Записывает в Value значение UColAttributeValue::UCOL_QUATERNARY
52     Выходит из ближайшего цикла или switch — break;
53   Ветка ETextComparisonLevel::Quinary
54     Записывает в Value значение UColAttributeValue::UCOL_IDENTICAL
55     Выходит из ближайшего цикла или switch — break;
56   Ветка default
57     Записывает в Value значение UColAttributeValue::UCOL_DEFAULT
58     Выходит из ближайшего цикла или switch — break;
60 Возвращает Value
```

<a id="sym-1194954"></a>

## UEToICU

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 63 · function

```
icu::DateFormat::EStyle UEToICU(const EDateTimeStyle::Type DateTimeStyle)
```

AST · строки 63–88

```
65 Объявляет — icu::DateFormat::EStyle Value;
66 Выбор ветви — switch(DateTimeStyle)
68   Ветка EDateTimeStyle::Short
69     Записывает в Value значение icu::DateFormat::kShort
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EDateTimeStyle::Medium
72     Записывает в Value значение icu::DateFormat::kMedium
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EDateTimeStyle::Long
75     Записывает в Value значение icu::DateFormat::kLong
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EDateTimeStyle::Full
78     Записывает в Value значение icu::DateFormat::kFull
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EDateTimeStyle::Default
81     Записывает в Value значение icu::DateFormat::kDefault
82     Выходит из ближайшего цикла или switch — break;
83   Ветка default
84     Записывает в Value значение icu::DateFormat::kDefault
85     Выходит из ближайшего цикла или switch — break;
87 Возвращает Value
```

<a id="sym-1194955"></a>

## UEToICU

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 90 · function

```
icu::DecimalFormat::ERoundingMode UEToICU(const ERoundingMode RoundingMode)
```

AST · строки 90–121

```
92 Объявляет — icu::DecimalFormat::ERoundingMode Value;
93 Выбор ветви — switch(RoundingMode)
95   Ветка ERoundingMode::HalfToEven
96     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundHalfEven
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ERoundingMode::HalfFromZero
99     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundHalfUp
100     Выходит из ближайшего цикла или switch — break;
101   Ветка ERoundingMode::HalfToZero
102     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundHalfDown
103     Выходит из ближайшего цикла или switch — break;
104   Ветка ERoundingMode::FromZero
105     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundUp
106     Выходит из ближайшего цикла или switch — break;
107   Ветка ERoundingMode::ToZero
108     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundDown
109     Выходит из ближайшего цикла или switch — break;
110   Ветка ERoundingMode::ToNegativeInfinity
111     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundFloor
112     Выходит из ближайшего цикла или switch — break;
113   Ветка ERoundingMode::ToPositiveInfinity
114     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundCeiling
115     Выходит из ближайшего цикла или switch — break;
116   Ветка default
117     Записывает в Value значение icu::DecimalFormat::ERoundingMode::kRoundHalfEven
118     Выходит из ближайшего цикла или switch — break;
120 Возвращает Value
```

<a id="sym-1194956"></a>

## ICUToUE

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 123 · function

```
ERoundingMode ICUToUE(const icu::DecimalFormat::ERoundingMode RoundingMode)
```

AST · строки 123–154

```
125 Объявляет — ERoundingMode Value;
126 Выбор ветви — switch(RoundingMode)
128   Ветка icu::DecimalFormat::ERoundingMode::kRoundHalfEven
129     Записывает в Value значение ERoundingMode::HalfToEven
130     Выходит из ближайшего цикла или switch — break;
131   Ветка icu::DecimalFormat::ERoundingMode::kRoundHalfUp
132     Записывает в Value значение ERoundingMode::HalfFromZero
133     Выходит из ближайшего цикла или switch — break;
134   Ветка icu::DecimalFormat::ERoundingMode::kRoundHalfDown
135     Записывает в Value значение ERoundingMode::HalfToZero
136     Выходит из ближайшего цикла или switch — break;
137   Ветка icu::DecimalFormat::ERoundingMode::kRoundUp
138     Записывает в Value значение ERoundingMode::FromZero
139     Выходит из ближайшего цикла или switch — break;
140   Ветка icu::DecimalFormat::ERoundingMode::kRoundDown
141     Записывает в Value значение ERoundingMode::ToZero
142     Выходит из ближайшего цикла или switch — break;
143   Ветка icu::DecimalFormat::ERoundingMode::kRoundFloor
144     Записывает в Value значение ERoundingMode::ToNegativeInfinity
145     Выходит из ближайшего цикла или switch — break;
146   Ветка icu::DecimalFormat::ERoundingMode::kRoundCeiling
147     Записывает в Value значение ERoundingMode::ToPositiveInfinity
148     Выходит из ближайшего цикла или switch — break;
149   Ветка default
150     Записывает в Value значение ERoundingMode::HalfToEven
151     Выходит из ближайшего цикла или switch — break;
153 Возвращает Value
```

<a id="sym-1194957"></a>

## FICUCultureImplementation::FICUCultureImplementation

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 173 · prototype

```
FICUCultureImplementation::FICUCultureImplementation(const FString & LocaleName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194917)

<a id="sym-1194958"></a>

## FICUCultureImplementation::~FICUCultureImplementation

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 174 · prototype

```
FICUCultureImplementation::~FICUCultureImplementation()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1194959"></a>

## FICUCultureImplementation::GetDisplayName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 177 · prototype

```
FString FICUCultureImplementation::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194918)

Комментарий исходника

```
~ ICultureImplementation interface
```

<a id="sym-1194960"></a>

## FICUCultureImplementation::GetEnglishName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 178 · prototype

```
FString FICUCultureImplementation::GetEnglishName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194919)

<a id="sym-1194961"></a>

## FICUCultureImplementation::GetKeyboardLayoutId

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 179 · prototype

```
int FICUCultureImplementation::GetKeyboardLayoutId() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194920)

<a id="sym-1194962"></a>

## FICUCultureImplementation::GetLCID

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 180 · prototype

```
int FICUCultureImplementation::GetLCID() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194921)

<a id="sym-1194963"></a>

## FICUCultureImplementation::GetName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 181 · prototype

```
FString FICUCultureImplementation::GetName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194923)

<a id="sym-1194964"></a>

## FICUCultureImplementation::GetNativeName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 182 · prototype

```
FString FICUCultureImplementation::GetNativeName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194924)

<a id="sym-1194965"></a>

## FICUCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 183 · prototype

```
FString FICUCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194925)

<a id="sym-1194966"></a>

## FICUCultureImplementation::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 184 · prototype

```
FString FICUCultureImplementation::GetThreeLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194926)

<a id="sym-1194967"></a>

## FICUCultureImplementation::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 185 · prototype

```
FString FICUCultureImplementation::GetTwoLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194927)

<a id="sym-1194968"></a>

## FICUCultureImplementation::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 186 · prototype

```
FString FICUCultureImplementation::GetNativeLanguage() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194928)

<a id="sym-1194969"></a>

## FICUCultureImplementation::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 187 · prototype

```
FString FICUCultureImplementation::GetNativeRegion() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194930)

<a id="sym-1194970"></a>

## FICUCultureImplementation::GetRegion

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 188 · prototype

```
FString FICUCultureImplementation::GetRegion() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194929)

<a id="sym-1194971"></a>

## FICUCultureImplementation::GetScript

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 189 · prototype

```
FString FICUCultureImplementation::GetScript() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194931)

<a id="sym-1194972"></a>

## FICUCultureImplementation::GetVariant

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 190 · prototype

```
FString FICUCultureImplementation::GetVariant() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194932)

<a id="sym-1194973"></a>

## FICUCultureImplementation::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 191 · prototype

```
bool FICUCultureImplementation::IsRightToLeft() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194933)

<a id="sym-1194974"></a>

## FICUCultureImplementation::GetDecimalNumberFormattingRules

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 194 · prototype

```
AUTORTFM_OPEN const FDecimalNumberFormattingRules & FICUCultureImplementation::GetDecimalNumberFormattingRules()
```

Комментарий исходника

```
We run this in the open which is safe so long as we cannot create `FICUCultureImplementation` in the closed.
```

<a id="sym-1194975"></a>

## FICUCultureImplementation::GetPercentFormattingRules

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 197 · prototype

```
AUTORTFM_OPEN const FDecimalNumberFormattingRules & FICUCultureImplementation::GetPercentFormattingRules()
```

Комментарий исходника

```
We run this in the open which is safe so long as we cannot create `FICUCultureImplementation` in the closed.
```

<a id="sym-1194976"></a>

## FICUCultureImplementation::GetCurrencyFormattingRules

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 200 · prototype

```
AUTORTFM_OPEN const FDecimalNumberFormattingRules & FICUCultureImplementation::GetCurrencyFormattingRules(const FString & InCurrencyCode)
```

Комментарий исходника

```
We run this in the open which is safe so long as we cannot create `FICUCultureImplementation` in the closed.
```

<a id="sym-1194977"></a>

## FICUCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 201 · prototype

```
ETextPluralForm FICUCultureImplementation::GetPluralForm(int32 Val,const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194950)

<a id="sym-1194978"></a>

## FICUCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 202 · prototype

```
ETextPluralForm FICUCultureImplementation::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194951)

<a id="sym-1194979"></a>

## FICUCultureImplementation::GetValidPluralForms

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 203 · prototype

```
const TArray<ETextPluralForm> & FICUCultureImplementation::GetValidPluralForms(const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194952)

<a id="sym-1194980"></a>

## FICUCultureImplementation::GetCanonicalName

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 205 · prototype

```
FString FICUCultureImplementation::GetCanonicalName(const FString & Name,FInternationalization & I18N)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194922)

<a id="sym-1194981"></a>

## FICUCultureImplementation::GetBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 207 · prototype

```
TSharedRef<const icu::BreakIterator> FICUCultureImplementation::GetBreakIterator(const EBreakIteratorType Type)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194934)

<a id="sym-1194982"></a>

## FICUCultureImplementation::GetCollator

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 208 · prototype

```
TSharedRef<const icu::Collator,ESPMode::ThreadSafe> FICUCultureImplementation::GetCollator(const ETextComparisonLevel::Type ComparisonLevel)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194935)

<a id="sym-1194983"></a>

## FICUCultureImplementation::GetDateTimeDecimalFormat

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 209 · prototype

```
TSharedRef<const icu::DecimalFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateTimeDecimalFormat()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194936)

<a id="sym-1194984"></a>

## FICUCultureImplementation::GetDateFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 210 · prototype

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateFormatter(const EDateTimeStyle::Type DateStyle,const FString & TimeZone)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194937)

<a id="sym-1194985"></a>

## FICUCultureImplementation::GetTimeFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 211 · prototype

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetTimeFormatter(const EDateTimeStyle::Type TimeStyle,const FString & TimeZone)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194938)

<a id="sym-1194986"></a>

## FICUCultureImplementation::GetDateTimeFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 212 · prototype

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateTimeFormatter(const EDateTimeStyle::Type DateStyle,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194939)

<a id="sym-1194987"></a>

## FICUCultureImplementation::GetDateTimeFormatter

Source/Runtime/Core/Private/Internationalization/ICUCulture.h, строка 213 · prototype

```
TSharedRef<const icu::DateFormat,ESPMode::ThreadSafe> FICUCultureImplementation::GetDateTimeFormatter(const FString & CustomPattern,const FString & TimeZone)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194940)

<a id="sym-1194988"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 33 · prototype

```
THIRD_PARTY_INCLUDES_START PRAGMA_PUSH_PLATFORM_DEFAULT_PACKING PRAGMA_POP_PLATFORM_DEFAULT_PACKING THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogICUInternationalization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1194989"></a>

## __anon85a51ee70111::FICUOverrides::Malloc

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 54 · function

```
void * U_CALLCONV __anon85a51ee70111::FICUOverrides::Malloc(const void * context,size_t size)
```

AST · строки 54–73

```
56 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/ICU"))
57 Объявляет — void* Result = FMemory::Malloc(size);
58 Ветка препроцессора — #if STATS
59   Обновляет BytesInUseCount операцией += с FMemory::GetAllocSize(Result)
60   Если (FThreadStats::IsThreadingReady() && CachedBytesInUseCount != BytesInUseCount)
69     Записывает в CachedBytesInUseCount значение BytesInUseCount
72 Возвращает Result
```

<a id="sym-1194990"></a>

## __anon85a51ee70111::FICUOverrides::Realloc

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 75 · function

```
void * U_CALLCONV __anon85a51ee70111::FICUOverrides::Realloc(const void * context,void * mem,size_t size)
```

AST · строки 75–79

```
77 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/ICU"))
78 Возвращает FMemory::Realloc(mem, size)
```

<a id="sym-1194991"></a>

## __anon85a51ee70111::FICUOverrides::Free

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 81 · function

```
void U_CALLCONV __anon85a51ee70111::FICUOverrides::Free(const void * context,void * mem)
```

AST · строки 81–92

```
83 Ветка препроцессора — #if STATS
84   Обновляет BytesInUseCount операцией -= с FMemory::GetAllocSize(mem)
85   Если (FThreadStats::IsThreadingReady() && CachedBytesInUseCount != BytesInUseCount)
88     Записывает в CachedBytesInUseCount значение BytesInUseCount
91 Вызывает FMemory::Free(mem)
```

<a id="sym-1194992"></a>

## FICUInternationalization::FICUInternationalization

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 101 · function

```
FICUInternationalization::FICUInternationalization(FInternationalization * const InI18N)
```

AST · строки 101–105

```
102 Инициализирует — : I18N(InI18N)
103 Пустое тело функции.
```

<a id="sym-1194993"></a>

## FICUInternationalization::Initialize

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 107 · function

```
bool FICUInternationalization::Initialize()
```

AST · строки 107–210

```
109 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
111 Ветка препроцессора — #if NEEDS_ICU_DLLS
112   Вызывает LoadDLLs()
115 Вызывает u_setMemoryFunctions(nullptr, &FICUOverrides::Malloc, &FICUOverrides::Realloc, &FICUOverrides::Free, &ICUStatus)
117 Объявляет — const FString DataDirectoryRelativeToContent = "Internationalization";
118 Объявляет — const FString PotentialDataDirectories[] = { FPaths::ProjectContentDir() / DataDirectoryRelativeToContent, // Try game content directory. FPaths::EngineContentDir() / DataDirectoryRelativeToContent, // Try engine content directory. };
124 Вызывает ICUDataDirectory.Reset()
125 Перебор — for (const FString& PotentialDataDirectory : PotentialDataDirectories)
127   Если (FPaths::DirectoryExists(PotentialDataDirectory))
129     Вызывает u_setDataDirectory(StringCast<char>(*PotentialDataDirectory).Get())
130     Ветка препроцессора — #if WITH_ICU_V78
131       Записывает в ICUDataDirectory значение PotentialDataDirectory / TEXT("icudt78l") / TEXT("")
132       Ветка препроцессора — #elif WITH_ICU_V64
133         Записывает в ICUDataDirectory значение PotentialDataDirectory / TEXT("icudt64l") / TEXT("")
134         Ветка препроцессора — #else
135           Записывает в ICUDataDirectory значение PotentialDataDirectory / TEXT("icudt53l") / TEXT("")
140     Вызывает FPaths::NormalizeFilename(ICUDataDirectory)
141     Выходит из ближайшего цикла или switch — break;
145 Если (ICUDataDirectory.IsEmpty())
147   Объявляет — auto GetPrioritizedDataDirectoriesString = [&]() -> FString { FString Result; for (const auto& DataDirectoryString : PotentialDataDirectories) { if (!Result.IsEmpty()) { Result += TEXT("\n"); } Result += DataDirectoryString; } return Result; };
161   Вызывает UE_LOGF(LogICUInternationalization, Fatal, "ICU data directory was not discovered:\n%ls", *GetPrioritizedDataDirectoriesString())
164 Вызывает udata_setFileAccess(UDATA_FILES_FIRST, &ICUStatus)
165 Вызывает u_setDataFileFunctions(this, &FICUInternationalization::OpenDataFile, &FICUInternationalization::CloseDataFile, &ICUStatus)
166 Вызывает u_init(&ICUStatus)
167 Вызывает checkf(U_SUCCESS(ICUStatus), TEXT("Failed to open ICUInternationalization data file, missing or corrupt?"))
169 Вызывает FICURegexManager::Create()
170 Вызывает FICUBreakIteratorManager::Create()
172 Вызывает InitializeAvailableCultures()
174 Записывает в bHasInitializedCultureMappings значение false
175 Вызывает ConditionalInitializeCultureMappings()
177 Записывает в bHasInitializedAllowedCultures значение false
178 Вызывает ConditionalInitializeAllowedCultures()
180 Записывает в I18N->InvariantCulture значение FindOrMakeCanonizedCulture(TEXT("en-US-POSIX"), EAllowDefaultCultureFallback::No)
181 Если (!I18N->InvariantCulture.IsValid())
183   Записывает в I18N->InvariantCulture значение FindOrMakeCanonizedCulture(FString(), EAllowDefaultCultureFallback::Yes)
185 Записывает в I18N->DefaultLanguage значение FindOrMakeCulture(FPlatformMisc::GetDefaultLanguage(), EAllowDefaultCultureFallback::Yes)
186 Если (const FString& DefaultLocaleName = FCultureImplementation::GetCanonicalName(FPlatformMisc::GetDefaultLocale(), *I18N); AllAvailableCulturesMap.Contains(DefaultLocaleName))
189   Записывает в I18N->DefaultLocale значение FindOrMakeCanonizedCulture(DefaultLocaleName, EAllowDefaultCultureFallback::Yes)
191 Иначе
193   Вызывает UE_LOGF(LogICUInternationalization, Log, "OS requested locale '%ls' is not supported. Using the OS requested language of '%ls' as the locale.", *DefaultLocaleName, *I18N->DefaultLanguage->GetName())
194   Записывает в I18N->DefaultLocale значение I18N->DefaultLanguage
196 Записывает в I18N->CurrentLanguage значение I18N->DefaultLanguage
197 Записывает в I18N->CurrentLocale значение I18N->DefaultLocale
199 Вызывает HandleLanguageChanged(I18N->CurrentLanguage.ToSharedRef())
201 Ветка препроцессора — #if ENABLE_LOC_TESTING
202   Вызывает I18N->AddCustomCulture(MakeShared<FLeetCulture>(I18N->InvariantCulture.ToSharedRef()))
203   Вызывает I18N->AddCustomCulture(MakeShared<FKeysCulture>(I18N->InvariantCulture.ToSharedRef()))
206 Вызывает InitializeTimeZone()
207 Вызывает InitializeInvariantGregorianCalendar()
209 Возвращает U_SUCCESS(ICUStatus) ? true : false
```

<a id="sym-1194994"></a>

## FICUInternationalization::Initialize::__anon85a51ee70202

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 148 · function

```
FString FICUInternationalization::Initialize::__anon85a51ee70202()
```

Лямбда AST · строки 148–159

```
147 Захват лямбды — [&]
149 Объявляет — FString Result;
150 Перебор — for (const auto& DataDirectoryString : PotentialDataDirectories)
152   Если (!Result.IsEmpty())
154     Обновляет Result операцией += с TEXT("\n")
156   Обновляет Result операцией += с DataDirectoryString
158 Возвращает Result
```

<a id="sym-1194995"></a>

## FICUInternationalization::Terminate

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 212 · function

```
void FICUInternationalization::Terminate()
```

AST · строки 212–232

```
214 Вызывает InvariantGregorianCalendar.Reset()
216 Вызывает FICURegexManager::Destroy()
217 Вызывает FICUBreakIteratorManager::Destroy()
218 Вызывает CachedCultures.Empty()
220 Вызывает u_cleanup()
222 Объявляет — FScopeLock Lock(&PathToCachedFileDataMapCS);
223 Перебор — for (auto& PathToCachedFileDataPair : PathToCachedFileDataMap)
225   Вызывает UE_LOGF(LogICUInternationalization, Warning, "ICU data file '%ls' (ref count %d) was still referenced after ICU shutdown. This will likely lead to a crash.", *PathToCachedFileDataPair.Key, PathToCachedFileDataPair.Value.ReferenceCount)
227 Вызывает PathToCachedFileDataMap.Empty()
229 Ветка препроцессора — #if NEEDS_ICU_DLLS
230   Вызывает UnloadDLLs()
```

<a id="sym-1194996"></a>

## FICUInternationalization::LoadDLLs

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 235 · function

```
void FICUInternationalization::LoadDLLs()
```

AST · строки 235–301

```
238 Объявляет — FString ICUBinariesRoot = FPaths::EngineDir() / TEXT("Binaries") / TEXT("ThirdParty") / TEXT("ICU") / TEXT("icu4c-53_1");
240 Ветка препроцессора — #if PLATFORM_WINDOWS
241   Объявляет — const FString PlatformFolderName = "Win64";
243   Ветка препроцессора — #if _MSC_VER >= 1900
244     Объявляет — const FString VSVersionFolderName = "VS2015";
245     Ветка препроцессора — #else
246       Операция — #error "FICUInternationalization::LoadDLLs - Unknown _MSC_VER! Please update this code for this version of MSVC."
250   Объявляет — const FString TargetSpecificPath = ICUBinariesRoot / PlatformFolderName / VSVersionFolderName;
253   Объявляет — FString LibraryNameStems[] = { TEXT("dt"), // Data TEXT("uc"), // Unicode Common TEXT("in"), // Internationalization TEXT("le"), // Layout Engine TEXT("lx"), // Layout Extensions TEXT("io") // Input/Output };
262   Ветка препроцессора — #else
264     Объявляет — FString LibraryNameStems[] = { TEXT("data"), // Data TEXT("uc"), // Unicode Common TEXT("i18n"), // Internationalization TEXT("le"), // Layout Engine TEXT("lx"), // Layout Extensions TEXT("io") // Input/Output };
273     Ветка препроцессора — #if PLATFORM_LINUX
274       Объявляет — const FString TargetSpecificPath = ICUBinariesRoot / TEXT("Linux") / TEXT("x86_64-unknown-linux-gnu");
275       Ветка препроцессора — #elif PLATFORM_MAC
276         Объявляет — const FString TargetSpecificPath = ICUBinariesRoot / TEXT("Mac");
280 Ветка препроцессора — #if UE_BUILD_DEBUG && !defined(NDEBUG)
281   Объявляет — const FString LibraryNamePostfix = "d";
282   Ветка препроцессора — #else
283     Объявляет — const FString LibraryNamePostfix;
286 Перебор — for(FString Stem : LibraryNameStems)
288   Ветка препроцессора — #if PLATFORM_WINDOWS
289     Объявляет — FString LibraryName = "icu" + Stem + LibraryNamePostfix + "53" "." "dll";
290     Ветка препроцессора — #elif PLATFORM_LINUX
291       Объявляет — FString LibraryName = "lib" "icu" + Stem + LibraryNamePostfix + ".53.1" "." "so";
292       Ветка препроцессора — #elif PLATFORM_MAC
293         Объявляет — FString LibraryName = "lib" "icu" + Stem + ".53.1" + LibraryNamePostfix + "." "dylib";
296   Объявляет — const FString DllPath = TargetSpecificPath / LibraryName;
297   Объявляет — void* DLLHandle = FPlatformProcess::GetDllHandle(*DllPath);
298   Вызывает checkf(DLLHandle != nullptr, TEXT("GetDllHandle failed to load: '%s'"), *DllPath)
299   Вызывает DLLHandles.Add(DLLHandle)
```

<a id="sym-1194997"></a>

## FICUInternationalization::UnloadDLLs

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 303 · function

```
void FICUInternationalization::UnloadDLLs()
```

AST · строки 303–310

```
305 Перебор — for( const auto DLLHandle : DLLHandles )
307   Вызывает FPlatformProcess::FreeDllHandle(DLLHandle)
309 Вызывает DLLHandles.Reset()
```

<a id="sym-1194998"></a>

## FICUInternationalization::LoadAllCultureData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 321 · function

```
void FICUInternationalization::LoadAllCultureData()
```

AST · строки 321–327

```
323 Перебор — for (const FICUCultureData& CultureData : AllAvailableCultures)
325   Вызывает FindOrMakeCanonizedCulture(CultureData.Name, EAllowDefaultCultureFallback::No)
```

<a id="sym-1194999"></a>

## FICUInternationalization::InitializeAvailableCultures

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 329 · function

```
void FICUInternationalization::InitializeAvailableCultures()
```

AST · строки 329–405

```
332 Объявляет — int32_t LocaleCount = 0;
333 Объявляет — const icu::Locale* const AvailableLocales = icu::Locale::getAvailableLocales(LocaleCount);
335 Вызывает AllAvailableCultures.Reserve(LocaleCount)
336 Вызывает AllAvailableCulturesMap.Reserve(LocaleCount)
337 Вызывает AllAvailableLanguagesToSubCulturesMap.Reserve(LocaleCount / 2)
339 Объявляет — auto AppendCultureData = [&](const FString& InCultureName, const FString& InLanguageCode, const FString& InScriptCode, const FString& InCountryCode) { if (AllAvailableCulturesMap.Contains(InCultureName)) { return; } const int32 CultureDataIndex = AllAvailableCultures.Num(); AllAvailableCulturesMap.Add(InCultureName, CultureDataIndex); TArray<int32>& CulturesForLanguage = AllAvailableLanguagesToSubCulturesMap.FindOrAdd(InLanguageCode); CulturesForLanguage.Add(CultureDataIndex); FICUCultureData& CultureData = AllAvailableCultures.AddDefaulted_GetRef(); CultureData.Name = InCultureName; CultureData.LanguageCode = InLanguageCode; CultureData.ScriptCode = InScriptCode; CultureData.CountryCode = InCountryCode; };
359 Цикл — for (int32 i = 0; i < LocaleCount; ++i)
361   Объявляет — const icu::Locale& Locale = AvailableLocales[i];
363   Объявляет — const FString LanguageCode = Locale.getLanguage();
364   Объявляет — const FString ScriptCode = Locale.getScript();
365   Объявляет — const FString CountryCode = Locale.getCountry();
369   Вызывает AppendCultureData(LanguageCode, LanguageCode, FString(), FString())
370   Если (!CountryCode.IsEmpty())
372     Вызывает AppendCultureData(FCulture::CreateCultureName(LanguageCode, FString(), CountryCode), LanguageCode, FString(), CountryCode)
374   Если (!ScriptCode.IsEmpty())
376     Вызывает AppendCultureData(FCulture::CreateCultureName(LanguageCode, ScriptCode, FString()), LanguageCode, ScriptCode, FString())
378   Если (!ScriptCode.IsEmpty() && !CountryCode.IsEmpty())
380     Вызывает AppendCultureData(FCulture::CreateCultureName(LanguageCode, ScriptCode, CountryCode), LanguageCode, ScriptCode, CountryCode)
386 Цикл — for (const char* const* AvailableLanguages = icu::Locale::getISOLanguages(); *AvailableLanguages; ++AvailableLanguages)
389   Объявляет — const char* AvailableLanguage = *AvailableLanguages;
390   Если (AvailableLanguage[2] == 0)
392     Объявляет — FString LanguageCode = AvailableLanguage;
393     Вызывает LanguageCode.ToLowerInline()
395     Вызывает AppendCultureData(LanguageCode, LanguageCode, FString(), FString())
400 Вызывает AppendCultureData(TEXT("en-US-POSIX"), TEXT("en"), FString(), TEXT("US-POSIX"))
402 Вызывает AllAvailableCultures.Shrink()
403 Вызывает AllAvailableCulturesMap.Shrink()
404 Вызывает AllAvailableLanguagesToSubCulturesMap.Shrink()
```

<a id="sym-1195000"></a>

## FICUInternationalization::InitializeAvailableCultures::__anon85a51ee70402

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 340 · function

```
FICUInternationalization::InitializeAvailableCultures::__anon85a51ee70402(const FString& InCultureName, const FString& InLanguageCode, const FString& InScriptCode, const FString& InCountryCode)
```

Лямбда AST · строки 340–357

```
339 Захват лямбды — [&]
341 Если (AllAvailableCulturesMap.Contains(InCultureName))
343   Завершает вызов без значения
346 Объявляет — const int32 CultureDataIndex = AllAvailableCultures.Num();
347 Вызывает AllAvailableCulturesMap.Add(InCultureName, CultureDataIndex)
349 Объявляет — TArray<int32>& CulturesForLanguage = AllAvailableLanguagesToSubCulturesMap.FindOrAdd(InLanguageCode);
350 Вызывает CulturesForLanguage.Add(CultureDataIndex)
352 Объявляет — FICUCultureData& CultureData = AllAvailableCultures.AddDefaulted_GetRef();
353 Записывает в CultureData.Name значение InCultureName
354 Записывает в CultureData.LanguageCode значение InLanguageCode
355 Записывает в CultureData.ScriptCode значение InScriptCode
356 Записывает в CultureData.CountryCode значение InCountryCode
```

