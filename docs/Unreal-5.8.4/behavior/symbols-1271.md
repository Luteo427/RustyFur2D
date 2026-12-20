# Записи 1270001–1271000

[По модулям](README.md) · [Предыдущий том](symbols-1270.md) · [Следующий том](symbols-1272.md)

<a id="sym-1270001"></a>

## FDiskCacheInterface::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 11 · function

```
void FDiskCacheInterface::Init(FString & filename,bool bEnable)
```

AST · строки 11–63

```
13 Записывает в mFileStart значение nullptr
14 Записывает в mFile значение 0
15 Записывает в mMemoryMap значение 0
16 Записывает в mMapAddress значение 0
17 Записывает в mCurrentFileMapSize значение 0
18 Записывает в mCurrentOffset значение 0
19 Записывает в mInErrorState значение false
20 Записывает в mEnableDiskCache значение bEnable
22 Записывает в mFileName значение filename
23 Записывает в mCacheExists значение true
24 Если (!mEnableDiskCache)
26   Записывает в mInErrorState значение true
27   Записывает в mCacheExists значение false
29 Иначе
31   Объявляет — WIN32_FIND_DATA fileData;
32   Объявляет — HANDLE Handle = FindFirstFile(mFileName.GetCharArray().GetData(), &fileData);
33   Если (Handle == INVALID_HANDLE_VALUE)
35     Если (GetLastError() == ERROR_FILE_NOT_FOUND)
37       Записывает в mCacheExists значение false
40   Иначе
42     Вызывает FindClose(Handle)
45 Объявляет — bool fileFound = mCacheExists;
46 Вызывает GrowMapping(64 * 1024, true)
48 Если (fileFound && mFileStart)
50   Записывает в mHeader значение *(FDiskCacheHeader*)mFileStart
51   Если (mHeader.mHeaderVersion != mCurrentHeaderVersion)
53     Вызывает UE_LOGF(LogD3D12RHI, Warning, "Disk cache is stale. Disk Cache version: %d App version: %d", mHeader.mHeaderVersion, mCurrentHeaderVersion)
54     Вызывает ClearAndReinitialize()
57 Иначе
59   Записывает в mHeader.mHeaderVersion значение mCurrentHeaderVersion
60   Записывает в mHeader.mNumPsos значение 0
61   Записывает в mHeader.mSizeInBytes значение 0
```

<a id="sym-1270002"></a>

## FDiskCacheInterface::GrowMapping

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 65 · function

```
void FDiskCacheInterface::GrowMapping(SIZE_T size,bool firstrun)
```

AST · строки 65–141

```
67 Если (IsInErrorState())
69   Завершает вызов без значения
72 Если (mCurrentOffset + size > mCurrentFileMapSize)
74   Записывает в mCurrentFileMapSize значение Align(mCurrentOffset + size, mFileGrowSize)
76 Иначе
78   Завершает вызов без значения
81 Если (mMapAddress)
83   Вызывает FlushViewOfFile(mMapAddress, mCurrentOffset)
84   Вызывает UnmapViewOfFile(mMapAddress)
86 Если (mMemoryMap)
88   Вызывает CloseHandle(mMemoryMap)
90 Если (mFile)
92   Вызывает CloseHandle(mFile)
95 Объявляет — uint32 flag = (mCacheExists) ? OPEN_EXISTING : CREATE_NEW;
97 Записывает в mFile значение CreateFile(mFileName.GetCharArray().GetData(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ, NULL, flag, FILE_ATTRIBUTE_NORMAL, NULL)
99 Если (mFile == INVALID_HANDLE_VALUE)
102   Записывает в mInErrorState значение true
103   Завершает вызов без значения
106 Записывает в mCacheExists значение true
108 Объявляет — uint32 fileSize = GetFileSize(mFile, NULL);
110 Если (fileSize == 0)
112   Объявляет — uint8 data[64];
113   Вызывает FMemory::Memzero(data)
115   Вызывает WriteFile(mFile, data, sizeof(data), NULL, NULL)
117 Иначе
117   Если (firstrun)
119     Записывает в mCurrentFileMapSize значение fileSize
122 Записывает в mMemoryMap значение CreateFileMapping(mFile, NULL, PAGE_READWRITE, (uint32)(mCurrentFileMapSize >> 32), (uint32)(mCurrentFileMapSize & 0xFFFFFFFF), NULL)
123 Если (mMemoryMap == (HANDLE)nullptr)
126   Записывает в mInErrorState значение true
127   Вызывает ClearDiskCache()
128   Завершает вызов без значения
131 Записывает в mMapAddress значение MapViewOfFile(mMemoryMap, FILE_MAP_ALL_ACCESS, 0, 0, mCurrentFileMapSize)
132 Если (mMapAddress == (HANDLE)nullptr)
135   Записывает в mInErrorState значение true
136   Вызывает ClearDiskCache()
137   Завершает вызов без значения
140 Записывает в mFileStart значение (uint8*)mMapAddress
```

<a id="sym-1270003"></a>

## FDiskCacheInterface::AppendData

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 143 · function

```
bool FDiskCacheInterface::AppendData(const void * pData,size_t size)
```

AST · строки 143–155

```
145 Вызывает GrowMapping(size, false)
146 Если (IsInErrorState())
148   Возвращает false
151 Вызывает memcpy((mFileStart + mCurrentOffset), pData, size)
152 Обновляет mCurrentOffset операцией += с size
154 Возвращает true
```

<a id="sym-1270004"></a>

## FDiskCacheInterface::SetPointerAndAdvanceFilePosition

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 157 · function

```
bool FDiskCacheInterface::SetPointerAndAdvanceFilePosition(void ** pDest,size_t size,bool backWithSystemMemory)
```

AST · строки 157–200

```
159 Вызывает GrowMapping(size, false)
160 Если (IsInErrorState())
162   Возвращает false
167 Если (backWithSystemMemory)
171   Объявляет — static const char attribute[] = "ATTRIBUTE";
172   Если (size == sizeof(attribute) && FMemory::Memcmp((mFileStart + mCurrentOffset), attribute, sizeof(attribute)) == 0)
174     Записывает в *pDest значение (void*)attribute
176   Иначе
178     Объявляет — void* newMemory = FMemory::Malloc(size);
179     Если (newMemory)
181       Вызывает FMemory::Memcpy(newMemory, (mFileStart + mCurrentOffset), size)
182       Вызывает mBackedMemory.Add(newMemory)
183       Записывает в *pDest значение newMemory
185     Иначе
187       Вызывает check(false)
188       Возвращает false
192 Иначе
194   Записывает в *pDest значение mFileStart + mCurrentOffset
197 Обновляет mCurrentOffset операцией += с size
199 Возвращает true
```

<a id="sym-1270005"></a>

## FDiskCacheInterface::Reset

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 202 · function

```
void FDiskCacheInterface::Reset(RESET_TYPE type)
```

AST · строки 202–210

```
204 Записывает в mCurrentOffset значение sizeof(FDiskCacheHeader)
206 Если (type == RESET_TO_AFTER_LAST_OBJECT)
208   Обновляет mCurrentOffset операцией += с mHeader.mSizeInBytes
```

<a id="sym-1270006"></a>

## FDiskCacheInterface::Close

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 212 · function

```
void FDiskCacheInterface::Close(uint32 numberOfPSOs)
```

AST · строки 212–236

```
214 Записывает в mHeader.mNumPsos значение numberOfPSOs
216 Вызывает check(mCurrentOffset >= sizeof(FDiskCacheHeader))
217 Записывает в mHeader.mSizeInBytes значение mCurrentOffset - sizeof(FDiskCacheHeader)
219 Если (!IsInErrorState())
221   Если (mMapAddress)
223     Записывает в *(FDiskCacheHeader*)mFileStart значение mHeader
224     Вызывает FlushViewOfFile(mMapAddress, mCurrentOffset)
225     Вызывает UnmapViewOfFile(mMapAddress)
227   Если (mMemoryMap)
229     Вызывает CloseHandle(mMemoryMap)
231   Если (mFile)
233     Вызывает CloseHandle(mFile)
```

<a id="sym-1270007"></a>

## FDiskCacheInterface::ClearDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 238 · function

```
void FDiskCacheInterface::ClearDiskCache()
```

AST · строки 238–268

```
241 Записывает в mInErrorState значение true
242 Записывает в mHeader.mHeaderVersion значение mCurrentHeaderVersion
243 Записывает в mHeader.mNumPsos значение 0
245 Если (!mEnableDiskCache)
247   Завершает вызов без значения
250 Если (mMapAddress)
252   Вызывает UnmapViewOfFile(mMapAddress)
254 Если (mMemoryMap)
256   Вызывает CloseHandle(mMemoryMap)
258 Если (mFile)
260   Вызывает CloseHandle(mFile)
262 Ветка препроцессора — #ifdef UNICODE
263   Объявляет — BOOL result = DeleteFileW(mFileName.GetCharArray().GetData());
264   Ветка препроцессора — #else
265     Объявляет — bool result = DeleteFileA(mFileName.GetCharArray().GetData());
267 Вызывает UE_LOGF(LogD3D12RHI, Warning, "Deleted PSO Cache with result %d", result)
```

<a id="sym-1270008"></a>

## FDiskCacheInterface::Flush

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 270 · function

```
void FDiskCacheInterface::Flush(uint32 numberOfPSOs)
```

AST · строки 270–282

```
272 Записывает в mHeader.mNumPsos значение numberOfPSOs
274 Вызывает check(mCurrentOffset >= sizeof(FDiskCacheHeader))
275 Записывает в mHeader.mSizeInBytes значение mCurrentOffset - sizeof(FDiskCacheHeader)
277 Если (mMapAddress && !IsInErrorState())
279   Записывает в *(FDiskCacheHeader*)mFileStart значение mHeader
280   Вызывает FlushViewOfFile(mMapAddress, mCurrentOffset)
```

<a id="sym-1270009"></a>

## FDiskCacheInterface::GetDataAt

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 284 · function

```
void * FDiskCacheInterface::GetDataAt(SIZE_T Offset) const
```

AST · строки 284–290

```
286 Объявляет — void* data = mFileStart + Offset;
288 Вызывает check(data <= (mFileStart + mCurrentFileMapSize))
289 Возвращает data
```

<a id="sym-1270010"></a>

## FDiskCacheInterface::GetDataAtStart

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.cpp, строка 292 · function

```
void * FDiskCacheInterface::GetDataAtStart() const
```

AST · строки 292–295

```
294 Возвращает GetDataAt(sizeof(FDiskCacheHeader))
```

<a id="sym-1270011"></a>

## FDiskCacheInterface::GrowMapping

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 46 · prototype

```
void FDiskCacheInterface::GrowMapping(SIZE_T size,bool firstrun)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270002)

<a id="sym-1270012"></a>

## FDiskCacheInterface::AppendData

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 55 · prototype

```
bool FDiskCacheInterface::AppendData(const void * pData,size_t size)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270003)

<a id="sym-1270013"></a>

## FDiskCacheInterface::SetPointerAndAdvanceFilePosition

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 56 · prototype

```
bool FDiskCacheInterface::SetPointerAndAdvanceFilePosition(void ** pDest,size_t size,bool backWithSystemMemory=false)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270004)

<a id="sym-1270014"></a>

## FDiskCacheInterface::Reset

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 57 · prototype

```
void FDiskCacheInterface::Reset(RESET_TYPE type)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270005)

<a id="sym-1270015"></a>

## FDiskCacheInterface::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 58 · prototype

```
void FDiskCacheInterface::Init(FString & filename,bool bEnable=true)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270001)

<a id="sym-1270016"></a>

## FDiskCacheInterface::Close

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 59 · prototype

```
void FDiskCacheInterface::Close(uint32 numberOfPSOs)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270006)

<a id="sym-1270017"></a>

## FDiskCacheInterface::Flush

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 60 · prototype

```
void FDiskCacheInterface::Flush(uint32 numberOfPSOs)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270008)

<a id="sym-1270018"></a>

## FDiskCacheInterface::ClearDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 61 · prototype

```
void FDiskCacheInterface::ClearDiskCache()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270007)

<a id="sym-1270019"></a>

## FDiskCacheInterface::ClearAndReinitialize

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 63 · function

```
void FDiskCacheInterface::ClearAndReinitialize()
```

AST · строки 63–71

```
66 Если (ensure(!mFileName.IsEmpty()))
68   Вызывает ClearDiskCache()
69   Вызывает Init(mFileName, mEnableDiskCache)
```

<a id="sym-1270020"></a>

## FDiskCacheInterface::GetNumPSOs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 73 · function

```
uint32 FDiskCacheInterface::GetNumPSOs() const
```

AST · строки 73–76

```
75 Возвращает mHeader.mNumPsos
```

<a id="sym-1270021"></a>

## FDiskCacheInterface::GetSizeInBytes

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 78 · function

```
uint32 FDiskCacheInterface::GetSizeInBytes() const
```

AST · строки 78–81

```
80 Возвращает mHeader.mSizeInBytes
```

<a id="sym-1270022"></a>

## FDiskCacheInterface::IsInErrorState

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 83 · function

```
bool FDiskCacheInterface::IsInErrorState() const
```

AST · строки 83–86

```
85 Возвращает mInErrorState
```

<a id="sym-1270023"></a>

## FDiskCacheInterface::GetCurrentOffset

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 88 · function

```
SIZE_T FDiskCacheInterface::GetCurrentOffset() const
```

AST · строки 88–88

```
88 Возвращает mCurrentOffset
```

<a id="sym-1270024"></a>

## FDiskCacheInterface::GetDataAt

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 90 · prototype

```
void * FDiskCacheInterface::GetDataAt(SIZE_T Offset) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270009)

<a id="sym-1270025"></a>

## FDiskCacheInterface::GetDataAtStart

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 91 · prototype

```
void * FDiskCacheInterface::GetDataAtStart() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270010)

<a id="sym-1270026"></a>

## FDiskCacheInterface::~FDiskCacheInterface

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12DiskCache.h, строка 93 · function

```
FDiskCacheInterface::~FDiskCacheInterface()
```

AST · строки 93–102

```
95 Перебор — for (void* memory : mBackedMemory)
97   Если (memory)
99     Вызывает FMemory::Free(memory)
```

<a id="sym-1270027"></a>

## GetSkipFastClearEliminateLayoutFlags

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12EnhancedBarriers.cpp, строка 9 · function

```
D3D12_BARRIER_LAYOUT GetSkipFastClearEliminateLayoutFlags()
```

AST · строки 9–12

```
11 Возвращает {}
```

<a id="sym-1270028"></a>

## GetSkipFastClearEliminateStateFlags

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12LegacyBarriers.cpp, строка 9 · function

```
D3D12_RESOURCE_STATES GetSkipFastClearEliminateStateFlags()
```

AST · строки 9–12

```
11 Возвращает {}
```

<a id="sym-1270029"></a>

## FD3D12_GRAPHICS_PIPELINE_STATE_DESC::PipelineStateStream

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 50 · function

```
FD3D12_GRAPHICS_PIPELINE_STATE_STREAM FD3D12_GRAPHICS_PIPELINE_STATE_DESC::PipelineStateStream() const
```

AST · строки 50–71

```
52 Объявляет — FD3D12_GRAPHICS_PIPELINE_STATE_STREAM Stream = {};
53 Вызывает check(this->Flags == D3D12_PIPELINE_STATE_FLAG_NONE)
54 Записывает в Stream.NodeMask значение this->NodeMask
55 Записывает в Stream.pRootSignature значение this->pRootSignature
56 Записывает в Stream.InputLayout значение this->InputLayout
57 Записывает в Stream.IBStripCutValue значение this->IBStripCutValue
58 Записывает в Stream.PrimitiveTopologyType значение this->PrimitiveTopologyType
59 Записывает в Stream.VS значение this->VS
60 Записывает в Stream.GS значение this->GS
61 Записывает в Stream.PS значение this->PS
62 Записывает в Stream.BlendState значение CD3DX12_BLEND_DESC(this->BlendState)
63 Записывает в Stream.DepthStencilState значение CD3DX12_DEPTH_STENCIL_DESC1(this->DepthStencilState)
64 Записывает в Stream.DSVFormat значение this->DSVFormat
65 Записывает в Stream.RasterizerState значение CD3DX12_RASTERIZER_DESC(this->RasterizerState)
66 Записывает в Stream.RTVFormats значение this->RTFormatArray
67 Записывает в Stream.SampleDesc значение this->SampleDesc
68 Записывает в Stream.SampleMask значение this->SampleMask
69 Записывает в Stream.CachedPSO значение this->CachedPSO
70 Возвращает Stream
```

<a id="sym-1270030"></a>

## FD3D12_GRAPHICS_PIPELINE_STATE_DESC::MeshPipelineStateStream

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 74 · function

```
FD3D12_MESH_PIPELINE_STATE_STREAM FD3D12_GRAPHICS_PIPELINE_STATE_DESC::MeshPipelineStateStream() const
```

AST · строки 74–93

```
76 Объявляет — FD3D12_MESH_PIPELINE_STATE_STREAM Stream{};
77 Вызывает check(this->Flags == D3D12_PIPELINE_STATE_FLAG_NONE)
78 Записывает в Stream.NodeMask значение this->NodeMask
79 Записывает в Stream.pRootSignature значение this->pRootSignature
80 Записывает в Stream.PrimitiveTopologyType значение this->PrimitiveTopologyType
81 Записывает в Stream.MS значение this->MS
82 Записывает в Stream.AS значение this->AS
83 Записывает в Stream.PS значение this->PS
84 Записывает в Stream.BlendState значение CD3DX12_BLEND_DESC(this->BlendState)
85 Записывает в Stream.DepthStencilState значение CD3DX12_DEPTH_STENCIL_DESC1(this->DepthStencilState)
86 Записывает в Stream.DSVFormat значение this->DSVFormat
87 Записывает в Stream.RasterizerState значение CD3DX12_RASTERIZER_DESC(this->RasterizerState)
88 Записывает в Stream.RTVFormats значение this->RTFormatArray
89 Записывает в Stream.SampleDesc значение this->SampleDesc
90 Записывает в Stream.SampleMask значение this->SampleMask
91 Записывает в Stream.CachedPSO значение this->CachedPSO
92 Возвращает Stream
```

<a id="sym-1270031"></a>

## FD3D12_COMPUTE_PIPELINE_STATE_DESC::PipelineStateStream

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 96 · function

```
FD3D12_COMPUTE_PIPELINE_STATE_STREAM FD3D12_COMPUTE_PIPELINE_STATE_DESC::PipelineStateStream() const
```

AST · строки 96–105

```
98 Объявляет — FD3D12_COMPUTE_PIPELINE_STATE_STREAM Stream = {};
99 Вызывает check(this->Flags == D3D12_PIPELINE_STATE_FLAG_NONE)
100 Записывает в Stream.NodeMask значение this->NodeMask
101 Записывает в Stream.pRootSignature значение this->pRootSignature
102 Записывает в Stream.CS значение this->CS
103 Записывает в Stream.CachedPSO значение this->CachedPSO
104 Возвращает Stream
```

<a id="sym-1270032"></a>

## SaveByteCode

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 107 · function

```
void SaveByteCode(D3D12_SHADER_BYTECODE & ByteCode)
```

AST · строки 107–115

```
109 Если (ByteCode.pShaderBytecode)
111   Объявляет — void* NewBytes = FMemory::Malloc(ByteCode.BytecodeLength);
112   Вызывает FMemory::Memcpy(NewBytes, ByteCode.pShaderBytecode, ByteCode.BytecodeLength)
113   Записывает в ByteCode.pShaderBytecode значение NewBytes
```

<a id="sym-1270033"></a>

## ComputePipelineCreationArgs_POD::Destroy

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 117 · function

```
void ComputePipelineCreationArgs_POD::Destroy()
```

AST · строки 117–120

```
119 Вызывает FMemory::Free((void*)Desc.Desc.CS.pShaderBytecode)
```

<a id="sym-1270034"></a>

## GraphicsPipelineCreationArgs_POD::Destroy

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 122 · function

```
void GraphicsPipelineCreationArgs_POD::Destroy()
```

AST · строки 122–129

```
124 Вызывает FMemory::Free((void*)Desc.Desc.VS.pShaderBytecode)
125 Вызывает FMemory::Free((void*)Desc.Desc.MS.pShaderBytecode)
126 Вызывает FMemory::Free((void*)Desc.Desc.AS.pShaderBytecode)
127 Вызывает FMemory::Free((void*)Desc.Desc.PS.pShaderBytecode)
128 Вызывает FMemory::Free((void*)Desc.Desc.GS.pShaderBytecode)
```

<a id="sym-1270035"></a>

## FD3D12PipelineStateCache::OnPSOCreated

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 131 · function

```
void FD3D12PipelineStateCache::OnPSOCreated(FD3D12PipelineState * PipelineState,const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

AST · строки 131–152

```
133 Объявляет — const bool bAsync = /*!Desc.bFromPSOFileCache*/ false;
136 Объявляет — GraphicsPipelineCreationArgs Args(&Desc, PipelineLibrary.GetReference());
137 Если (bAsync)
139   Вызывает PipelineState->CreateAsync(Args)
141 Иначе
143   Вызывает PipelineState->Create(Args)
147 Если (!DiskCaches[PSO_CACHE_GRAPHICS].IsInErrorState())
149   Объявляет — FRWScopeLock Lock(DiskCachesCS, SLT_Write);
150   Вызывает AddToDiskCache(Desc, PipelineState)
```

<a id="sym-1270036"></a>

## FD3D12PipelineStateCache::OnPSOCreated

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 154 · function

```
void FD3D12PipelineStateCache::OnPSOCreated(FD3D12PipelineState * PipelineState,const FD3D12ComputePipelineStateDesc & Desc)
```

AST · строки 154–175

```
156 Объявляет — const bool bAsync = false;
159 Объявляет — ComputePipelineCreationArgs Args(&Desc, PipelineLibrary.GetReference());
160 Если (bAsync)
162   Вызывает PipelineState->CreateAsync(Args)
164 Иначе
166   Вызывает PipelineState->Create(Args)
170 Если (!DiskCaches[PSO_CACHE_COMPUTE].IsInErrorState())
172   Объявляет — FRWScopeLock Lock(DiskCachesCS, SLT_Write);
173   Вызывает AddToDiskCache(Desc, PipelineState)
```

<a id="sym-1270037"></a>

## FD3D12PipelineStateCache::RebuildFromDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 177 · function

```
void FD3D12PipelineStateCache::RebuildFromDiskCache()
```

AST · строки 177–337

```
179 Объявляет — FRWScopeLock Lock(DiskCachesCS, SLT_Write);
181 Если (IsInErrorState())
184   Завершает вызов без значения
189 Ветка препроцессора — #if UE_BUILD_DEBUG
190   Объявляет — static const bool bBackShadersWithSystemMemory = true;
191   Ветка препроцессора — #else
192     Объявляет — static const bool bBackShadersWithSystemMemory = false;
195 Вызывает DiskCaches[PSO_CACHE_GRAPHICS].Reset(FDiskCacheInterface::RESET_TO_FIRST_OBJECT)
196 Вызывает DiskCaches[PSO_CACHE_COMPUTE].Reset(FDiskCacheInterface::RESET_TO_FIRST_OBJECT)
197 Вызывает DiskBinaryCache.Reset(FDiskCacheInterface::RESET_TO_AFTER_LAST_OBJECT)
199 Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
201 Объявляет — const uint32 NumGraphicsPSOs = DiskCaches[PSO_CACHE_GRAPHICS].GetNumPSOs();
202 Вызывает UE_LOGF(LogD3D12RHI, Log, "Reading %u Graphics PSO(s) from the disk cache.", NumGraphicsPSOs)
203 Цикл — for (uint32 i = 0; i < NumGraphicsPSOs; i++)
205   Объявляет — FD3D12LowLevelGraphicsPipelineStateDesc* Desc = nullptr;
206   Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&Desc, sizeof(*Desc))
207   Объявляет — FD3D12_GRAPHICS_PIPELINE_STATE_DESC* PSODesc = &Desc->Desc;
209   Записывает в Desc->pRootSignature значение nullptr
210   Объявляет — SIZE_T* RSBlobLength = nullptr;
211   Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&RSBlobLength, sizeof(*RSBlobLength))
212   Если (RSBlobLength && *RSBlobLength > 0)
214     Объявляет — FD3D12QuantizedBoundShaderState* QBSS = nullptr;
215     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&QBSS, sizeof(*QBSS))
217     Объявляет — FD3D12RootSignatureManager* const RootSignatureManager = GetParentAdapter()->GetRootSignatureManager();
218     Объявляет — FD3D12RootSignature* const RootSignature = RootSignatureManager->GetRootSignature(*QBSS);
219     Записывает в PSODesc->pRootSignature значение RootSignature->GetRootSignature()
220     Вызывает check(PSODesc->pRootSignature)
222   Если (PSODesc->InputLayout.NumElements)
224     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->InputLayout.pInputElementDescs, PSODesc->InputLayout.NumElements * sizeof(D3D12_INPUT_ELEMENT_DESC), true)
225     Цикл — for (uint32 j = 0; j < PSODesc->InputLayout.NumElements; j++)
228       Объявляет — uint32* stringLength = nullptr;
229       Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&stringLength, sizeof(uint32))
230       Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->InputLayout.pInputElementDescs[j].SemanticName, *stringLength, true)
233   Если (PSODesc->VS.BytecodeLength)
235     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->VS.pShaderBytecode, PSODesc->VS.BytecodeLength, bBackShadersWithSystemMemory)
237   Если (PSODesc->MS.BytecodeLength)
239     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->MS.pShaderBytecode, PSODesc->MS.BytecodeLength, bBackShadersWithSystemMemory)
241   Если (PSODesc->AS.BytecodeLength)
243     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->AS.pShaderBytecode, PSODesc->AS.BytecodeLength, bBackShadersWithSystemMemory)
245   Если (PSODesc->PS.BytecodeLength)
247     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->PS.pShaderBytecode, PSODesc->PS.BytecodeLength, bBackShadersWithSystemMemory)
249   Если (PSODesc->GS.BytecodeLength)
251     Вызывает DiskCaches[PSO_CACHE_GRAPHICS].SetPointerAndAdvanceFilePosition((void**)&PSODesc->GS.pShaderBytecode, PSODesc->GS.BytecodeLength, bBackShadersWithSystemMemory)
254   Вызывает ReadBackShaderBlob(*PSODesc, PSO_CACHE_GRAPHICS)
256   Если (!DiskCaches[PSO_CACHE_GRAPHICS].IsInErrorState())
259     Если (FRHIGPUMask::All().GetNative() == Desc->Desc.NodeMask)
262       Объявляет — FD3D12PipelineState* PipelineState = nullptr;
263       Вызывает AddToLowLevelCache(*Desc, &PipelineState, [this](FD3D12PipelineState** PipelineState, const FD3D12LowLevelGraphicsPipelineStateDesc& Desc) { // Actually create the PSO. const GraphicsPipelineCreationArgs Args(&Desc, PipelineLibrary.GetReference()); #if D3D12RHI_USE_ASYNC_PRELOAD (*PipelineState)->CreateAsync(Args); #else (*PipelineState)->Create(Args); #endif })
275   Иначе
277     Вызывает UE_LOGF(LogD3D12RHI, Warning, "PSO Cache read error!")
278     Выходит из ближайшего цикла или switch — break;
282 Объявляет — const uint32 NumComputePSOs = DiskCaches[PSO_CACHE_COMPUTE].GetNumPSOs();
283 Вызывает UE_LOGF(LogD3D12RHI, Log, "Reading %u Compute PSO(s) from the disk cache.", NumComputePSOs)
284 Цикл — for (uint32 i = 0; i < NumComputePSOs; i++)
286   Объявляет — FD3D12ComputePipelineStateDesc* Desc = nullptr;
287   Вызывает DiskCaches[PSO_CACHE_COMPUTE].SetPointerAndAdvanceFilePosition((void**)&Desc, sizeof(*Desc))
288   Объявляет — FD3D12_COMPUTE_PIPELINE_STATE_DESC* PSODesc = &Desc->Desc;
290   Записывает в Desc->pRootSignature значение nullptr
291   Объявляет — SIZE_T* RSBlobLength = nullptr;
292   Вызывает DiskCaches[PSO_CACHE_COMPUTE].SetPointerAndAdvanceFilePosition((void**)&RSBlobLength, sizeof(*RSBlobLength))
293   Если (RSBlobLength && *RSBlobLength > 0)
295     Объявляет — FD3D12QuantizedBoundShaderState* QBSS = nullptr;
296     Вызывает DiskCaches[PSO_CACHE_COMPUTE].SetPointerAndAdvanceFilePosition((void**)&QBSS, sizeof(*QBSS))
298     Объявляет — FD3D12RootSignatureManager* const RootSignatureManager = GetParentAdapter()->GetRootSignatureManager();
299     Объявляет — FD3D12RootSignature* const RootSignature = RootSignatureManager->GetRootSignature(*QBSS);
300     Записывает в PSODesc->pRootSignature значение RootSignature->GetRootSignature()
301     Вызывает check(PSODesc->pRootSignature)
303   Если (PSODesc->CS.BytecodeLength)
305     Вызывает DiskCaches[PSO_CACHE_COMPUTE].SetPointerAndAdvanceFilePosition((void**)&PSODesc->CS.pShaderBytecode, PSODesc->CS.BytecodeLength, bBackShadersWithSystemMemory)
308   Вызывает ReadBackShaderBlob(*PSODesc, PSO_CACHE_COMPUTE)
310   Если (!DiskCaches[PSO_CACHE_COMPUTE].IsInErrorState())
313     Если (FRHIGPUMask::All().GetNative() == Desc->Desc.NodeMask)
315       Записывает в Desc->CombinedHash значение FD3D12PipelineStateCache::HashPSODesc(*Desc)
318       Объявляет — FD3D12PipelineState* PipelineState = nullptr;
319       Вызывает AddToLowLevelCache(*Desc, &PipelineState, [&](FD3D12PipelineState* PipelineState, const FD3D12ComputePipelineStateDesc& Desc) { // Actually create the PSO. const ComputePipelineCreationArgs Args(&Desc, PipelineLibrary.GetReference()); #if D3D12RHI_USE_ASYNC_PRELOAD PipelineState->CreateAsync(Args); #else PipelineState->Create(Args); #endif })
331   Иначе
333     Вызывает UE_LOGF(LogD3D12RHI, Warning, "PSO Cache read error!")
334     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1270038"></a>

## FD3D12PipelineStateCache::RebuildFromDiskCache::__anoncd30a0fd0102

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 264 · function

```
FD3D12PipelineStateCache::RebuildFromDiskCache::__anoncd30a0fd0102(FD3D12PipelineState** PipelineState, const FD3D12LowLevelGraphicsPipelineStateDesc& Desc)
```

Лямбда AST · строки 264–272

```
263 Захват лямбды — [this]
266 Объявляет — const GraphicsPipelineCreationArgs Args(&Desc, PipelineLibrary.GetReference());
267 Ветка препроцессора — #if D3D12RHI_USE_ASYNC_PRELOAD
268   Вызывает (*PipelineState)->CreateAsync(Args)
269   Ветка препроцессора — #else
270     Вызывает (*PipelineState)->Create(Args)
```

<a id="sym-1270039"></a>

## FD3D12PipelineStateCache::RebuildFromDiskCache::__anoncd30a0fd0202

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 320 · function

```
FD3D12PipelineStateCache::RebuildFromDiskCache::__anoncd30a0fd0202(FD3D12PipelineState* PipelineState, const FD3D12ComputePipelineStateDesc& Desc)
```

Лямбда AST · строки 320–328

```
319 Захват лямбды — [&]
322 Объявляет — const ComputePipelineCreationArgs Args(&Desc, PipelineLibrary.GetReference());
323 Ветка препроцессора — #if D3D12RHI_USE_ASYNC_PRELOAD
324   Вызывает PipelineState->CreateAsync(Args)
325   Ветка препроцессора — #else
326     Вызывает PipelineState->Create(Args)
```

<a id="sym-1270040"></a>

## FD3D12PipelineStateCache::AddToDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 339 · function

```
void FD3D12PipelineStateCache::AddToDiskCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc,FD3D12PipelineState * PipelineState)
```

AST · строки 339–398

```
341 Объявляет — FDiskCacheInterface& DiskCache = DiskCaches[PSO_CACHE_GRAPHICS];
342 Объявляет — const FD3D12_GRAPHICS_PIPELINE_STATE_DESC &PsoDesc = Desc.Desc;
345 Если (!DiskCache.IsInErrorState())
347   Вызывает DiskCache.AppendData(&Desc, sizeof(Desc))
349   Объявляет — ID3DBlob* const pRSBlob = Desc.pRootSignature ? Desc.pRootSignature->GetRootSignatureBlob() : nullptr;
350   Объявляет — const SIZE_T RSBlobLength = pRSBlob ? pRSBlob->GetBufferSize() : 0;
351   Вызывает DiskCache.AppendData((void*)(&RSBlobLength), sizeof(RSBlobLength))
352   Если (RSBlobLength > 0)
355     Вызывает check(Desc.pRootSignature->GetRootSignature() == PsoDesc.pRootSignature)
356     Объявляет — FD3D12RootSignatureManager* const RootSignatureManager = GetParentAdapter()->GetRootSignatureManager();
357     Объявляет — const FD3D12QuantizedBoundShaderState QBSS = RootSignatureManager->GetQuantizedBoundShaderState(Desc.pRootSignature);
358     Вызывает DiskCache.AppendData(&QBSS, sizeof(QBSS))
360   Если (PsoDesc.InputLayout.NumElements)
363     Вызывает DiskCache.AppendData((void*)PsoDesc.InputLayout.pInputElementDescs, PsoDesc.InputLayout.NumElements * sizeof(D3D12_INPUT_ELEMENT_DESC))
364     Цикл — for (uint32 i = 0; i < PsoDesc.InputLayout.NumElements; i++)
367       Объявляет — uint32 stringLength = (uint32)FPlatformString::Strnlen(PsoDesc.InputLayout.pInputElementDescs[i].SemanticName, IL_MAX_SEMANTIC_NAME);
368       Операция — stringLength++
369       Вызывает DiskCache.AppendData((void*)&stringLength, sizeof(stringLength))
370       Вызывает DiskCache.AppendData((void*)PsoDesc.InputLayout.pInputElementDescs[i].SemanticName, stringLength)
373   Если (PsoDesc.VS.BytecodeLength)
375     Вызывает DiskCache.AppendData((void*)PsoDesc.VS.pShaderBytecode, PsoDesc.VS.BytecodeLength)
377   Если (PsoDesc.MS.BytecodeLength)
379     Вызывает DiskCache.AppendData((void*)PsoDesc.MS.pShaderBytecode, PsoDesc.MS.BytecodeLength)
381   Если (PsoDesc.AS.BytecodeLength)
383     Вызывает DiskCache.AppendData((void*)PsoDesc.AS.pShaderBytecode, PsoDesc.AS.BytecodeLength)
385   Если (PsoDesc.PS.BytecodeLength)
387     Вызывает DiskCache.AppendData((void*)PsoDesc.PS.pShaderBytecode, PsoDesc.PS.BytecodeLength)
389   Если (PsoDesc.GS.BytecodeLength)
391     Вызывает DiskCache.AppendData((void*)PsoDesc.GS.pShaderBytecode, PsoDesc.GS.BytecodeLength)
394   Вызывает WriteOutShaderBlob(PSO_CACHE_GRAPHICS, PipelineState->GetPipelineState())
396   Вызывает DiskCache.Flush(DiskCache.GetNumPSOs() + 1)
```

<a id="sym-1270041"></a>

## FD3D12PipelineStateCache::AddToDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 400 · function

```
void FD3D12PipelineStateCache::AddToDiskCache(const FD3D12ComputePipelineStateDesc & Desc,FD3D12PipelineState * PipelineState)
```

AST · строки 400–430

```
402 Объявляет — FDiskCacheInterface& DiskCache = DiskCaches[PSO_CACHE_COMPUTE];
403 Объявляет — const FD3D12_COMPUTE_PIPELINE_STATE_DESC &PsoDesc = Desc.Desc;
405 Если (!DiskCache.IsInErrorState())
407   Вызывает DiskCache.AppendData(&Desc, sizeof(Desc))
409   Объявляет — ID3DBlob* const pRSBlob = Desc.pRootSignature ? Desc.pRootSignature->GetRootSignatureBlob() : nullptr;
410   Объявляет — const SIZE_T RSBlobLength = pRSBlob ? pRSBlob->GetBufferSize() : 0;
411   Вызывает DiskCache.AppendData((void*)(&RSBlobLength), sizeof(RSBlobLength))
412   Если (RSBlobLength > 0)
415     Вызывает CA_SUPPRESS(6011)
416     Вызывает check(Desc.pRootSignature->GetRootSignature() == PsoDesc.pRootSignature)
417     Объявляет — FD3D12RootSignatureManager* const RootSignatureManager = GetParentAdapter()->GetRootSignatureManager();
418     Объявляет — const FD3D12QuantizedBoundShaderState QBSS = RootSignatureManager->GetQuantizedBoundShaderState(Desc.pRootSignature);
419     Вызывает DiskCache.AppendData(&QBSS, sizeof(QBSS))
421   Если (PsoDesc.CS.BytecodeLength)
423     Вызывает DiskCache.AppendData((void*)PsoDesc.CS.pShaderBytecode, PsoDesc.CS.BytecodeLength)
426   Вызывает WriteOutShaderBlob(PSO_CACHE_COMPUTE, PipelineState->GetPipelineState())
428   Вызывает DiskCache.Flush(DiskCache.GetNumPSOs() + 1)
```

<a id="sym-1270042"></a>

## FD3D12PipelineStateCache::WriteOutShaderBlob

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 432 · function

```
void FD3D12PipelineStateCache::WriteOutShaderBlob(PSO_CACHE_TYPE Cache,ID3D12PipelineState * APIPso)
```

AST · строки 432–468

```
434 Если (!DiskCaches[Cache].IsInErrorState() && !DiskBinaryCache.IsInErrorState())
436   Если (UseCachedBlobs())
438     Объявляет — TRefCountPtr<ID3DBlob> cachedBlob;
439     Объявляет — HRESULT result = APIPso->GetCachedBlob(cachedBlob.GetInitReference());
440     Вызывает VERIFYD3D12RESULT(result)
441     Если (SUCCEEDED(result))
443       Объявляет — SIZE_T bufferSize = cachedBlob->GetBufferSize();
445       Объявляет — SIZE_T currentOffset = DiskBinaryCache.GetCurrentOffset();
446       Вызывает DiskBinaryCache.AppendData(cachedBlob->GetBufferPointer(), bufferSize)
448       Вызывает DiskCaches[Cache].AppendData(&currentOffset, sizeof(currentOffset))
449       Вызывает DiskCaches[Cache].AppendData(&bufferSize, sizeof(bufferSize))
451       Вызывает DiskBinaryCache.Flush(DiskBinaryCache.GetNumPSOs() + 1)
453     Иначе
455       Вызывает check(false)
456       Объявляет — SIZE_T bufferSize = 0;
457       Вызывает DiskCaches[Cache].AppendData(&bufferSize, sizeof(bufferSize))
458       Вызывает DiskCaches[Cache].AppendData(&bufferSize, sizeof(bufferSize))
461   Иначе
463     Объявляет — SIZE_T bufferSize = 0;
464     Вызывает DiskCaches[Cache].AppendData(&bufferSize, sizeof(bufferSize))
465     Вызывает DiskCaches[Cache].AppendData(&bufferSize, sizeof(bufferSize))
```

<a id="sym-1270043"></a>

## FD3D12PipelineStateCache::Close

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 470 · function

```
void FD3D12PipelineStateCache::Close()
```

AST · строки 470–501

```
472 Объявляет — FRWScopeLock Lock(DiskCachesCS, SLT_Write);
475 Объявляет — TArray<BYTE> LibraryData;
476 Объявляет — const bool bOverwriteExistingPipelineLibrary = true;
477 Если (UsePipelineLibrary() && bOverwriteExistingPipelineLibrary)
480   Объявляет — const SIZE_T LibrarySize = PipelineLibrary->GetSerializedSize();
481   Если (LibrarySize)
483     Вызывает LibraryData.AddUninitialized(LibrarySize)
484     Вызывает check(LibraryData.Num() == LibrarySize)
486     Вызывает UE_LOGF(LogD3D12RHI, Log, "Serializing Pipeline Library to disk (%llu KiB).", LibrarySize / 1024ll)
487     Вызывает VERIFYD3D12RESULT(PipelineLibrary->Serialize(LibraryData.GetData(), LibrarySize))
490     Вызывает DiskBinaryCache.Reset(FDiskCacheInterface::RESET_TO_FIRST_OBJECT)
491     Объявляет — const bool bSuccess = DiskBinaryCache.AppendData(LibraryData.GetData(), LibrarySize);
492     Вызывает UE_CLOGF(!bSuccess, LogD3D12RHI, Warning, "Failed to write Pipeline Library to disk.")
496 Вызывает DiskBinaryCache.Close(0)
498 Вызывает CleanupPipelineStateCaches()
500 Вызывает PipelineLibrary.SafeRelease()
```

<a id="sym-1270044"></a>

## FD3D12PipelineStateCache::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 503 · function

```
void FD3D12PipelineStateCache::Init(FString & GraphicsCacheFileName,FString & ComputeCacheFileName,FString & DriverBlobFileName)
```

AST · строки 503–562

```
505 Объявляет — FRWScopeLock Lock(DiskCachesCS, SLT_Write);
507 Объявляет — const bool bEnableGeneralPipelineStateDiskCaches = CVarPipelineStateDiskCache.GetValueOnAnyThread() != 0;
508 Вызывает UE_CLOGF(!bEnableGeneralPipelineStateDiskCaches, LogD3D12RHI, Display, "Not using pipeline state disk cache per r.D3D12.PSO.DiskCache=0")
510 Объявляет — const bool bEnableDriverOptimizedPipelineStateDiskCaches = CVarDriverOptimizedPipelineStateDiskCache.GetValueOnAnyThread() != 0;
511 Вызывает UE_CLOGF(!bEnableDriverOptimizedPipelineStateDiskCaches, LogD3D12RHI, Display, "Not using driver-optimized pipeline state disk cache per r.D3D12.PSO.DriverOptimizedDiskCache=0")
512 Записывает в bUseAPILibaries значение bEnableDriverOptimizedPipelineStateDiskCaches
514 Вызывает DiskCaches[PSO_CACHE_GRAPHICS].Init(GraphicsCacheFileName, bEnableGeneralPipelineStateDiskCaches)
515 Вызывает DiskCaches[PSO_CACHE_COMPUTE].Init(ComputeCacheFileName, bEnableGeneralPipelineStateDiskCaches)
516 Вызывает DiskBinaryCache.Init(DriverBlobFileName, bEnableDriverOptimizedPipelineStateDiskCaches)
518 Вызывает DiskCaches[PSO_CACHE_GRAPHICS].Reset(FDiskCacheInterface::RESET_TO_FIRST_OBJECT)
519 Вызывает DiskCaches[PSO_CACHE_COMPUTE].Reset(FDiskCacheInterface::RESET_TO_FIRST_OBJECT)
520 Вызывает DiskBinaryCache.Reset(FDiskCacheInterface::RESET_TO_AFTER_LAST_OBJECT)
522 Если (bUseAPILibaries)
525   Объявляет — ID3D12Device1* pDevice1 = GetParentAdapter()->GetD3DDevice1();
526   Если (pDevice1)
528     Объявляет — const SIZE_T LibrarySize = DiskBinaryCache.GetSizeInBytes();
529     Объявляет — void* pLibraryBlob = LibrarySize ? DiskBinaryCache.GetDataAtStart() : nullptr;
531     Если (pLibraryBlob)
533       Вызывает UE_LOGF(LogD3D12RHI, Log, "Creating Pipeline Library from existing disk cache (%llu KiB).", LibrarySize / 1024ll)
535     Иначе
537       Вызывает UE_LOGF(LogD3D12RHI, Log, "Creating new Pipeline Library.")
540     Объявляет — const HRESULT HResult = pDevice1->CreatePipelineLibrary(pLibraryBlob, LibrarySize, IID_PPV_ARGS(PipelineLibrary.GetInitReference()));
544     Если (DXGI_ERROR_UNSUPPORTED == HResult)
546       Вызывает UE_LOGF(LogD3D12RHI, Log, "The driver doesn't support Pipeline Libraries.")
548     Иначе
548       Если (FAILED(HResult))
550         Вызывает UE_LOGF(LogD3D12RHI, Log, "Create Pipeline Library failed. Perhaps the Library has stale PSOs for the current HW or driver. Clearing the disk cache and trying again...")
553         Вызывает DiskBinaryCache.ClearAndReinitialize()
554         Вызывает check(DiskBinaryCache.GetSizeInBytes() == 0)
556         Вызывает VERIFYD3D12RESULT(pDevice1->CreatePipelineLibrary(nullptr, 0, IID_PPV_ARGS(PipelineLibrary.GetInitReference())))
559     Вызывает SetD3D12ObjectName(PipelineLibrary, L"Pipeline Library")
```

<a id="sym-1270045"></a>

## FD3D12PipelineStateCache::IsInErrorState

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 564 · function

```
bool FD3D12PipelineStateCache::IsInErrorState() const
```

AST · строки 564–569

```
566 Возвращает (DiskCaches[PSO_CACHE_GRAPHICS].IsInErrorState() || DiskCaches[PSO_CACHE_COMPUTE].IsInErrorState() || (bUseAPILibaries && DiskBinaryCache.IsInErrorState()))
```

<a id="sym-1270046"></a>

## FD3D12PipelineStateCache::FD3D12PipelineStateCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 571 · function

```
FD3D12PipelineStateCache::FD3D12PipelineStateCache(FD3D12Adapter * InParent)
```

AST · строки 571–575

```
572 Инициализирует — : FD3D12PipelineStateCacheBase(InParent) , bUseAPILibaries(true)
574 Пустое тело функции.
```

<a id="sym-1270047"></a>

## FD3D12PipelineStateCache::~FD3D12PipelineStateCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 577 · function

```
FD3D12PipelineStateCache::~FD3D12PipelineStateCache()
```

AST · строки 577–579

```
578 Пустое тело функции.
```

<a id="sym-1270048"></a>

## DumpShaderAsm

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 588 · function

```
void DumpShaderAsm(FString & String,const D3D12_SHADER_BYTECODE & Shader)
```

AST · строки 588–627

```
590 Ветка препроцессора — #if D3D12RHI_USE_D3DDISASSEMBLE
591   Если (Shader.pShaderBytecode)
596     Объявляет — static pD3DDisassemble D3DDisasmFunc = nullptr;
597     Если (D3DDisasmFunc == nullptr)
599       Объявляет — static HMODULE CompilerDLL = NULL;
600       Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
601         Объявляет — static const TCHAR* CompilerPath = TEXT("Binaries/ThirdParty/Windows/DirectX/arm64/d3dcompiler_47.dll");
602         Ветка препроцессора — #else
603           Объявляет — static const TCHAR* CompilerPath = TEXT("Binaries/ThirdParty/Windows/DirectX/x64/d3dcompiler_47.dll");
605       Если (CompilerDLL == NULL)
607         Записывает в CompilerDLL значение LoadLibrary(*(FPaths::EngineDir() / CompilerPath))
610       Если (CompilerDLL != NULL)
612         Записывает в D3DDisasmFunc значение (pD3DDisassemble)(void*)(GetProcAddress(CompilerDLL, "D3DDisassemble"))
616     Если (D3DDisasmFunc)
618       Объявляет — ID3DBlob* blob = nullptr;
619       Если (SUCCEEDED(D3DDisasmFunc(Shader.pShaderBytecode, Shader.BytecodeLength, 0, "", &blob)))
621         Вызывает String.Appendf(TEXT("%.*hs\n"), uint32(blob->GetBufferSize()), static_cast<const char*>(blob->GetBufferPointer()))
622         Вызывает blob->Release()
```

<a id="sym-1270049"></a>

## DumpGraphicsPSO

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 629 · function

```
void DumpGraphicsPSO(const FD3D12_GRAPHICS_PIPELINE_STATE_DESC & Desc,const TCHAR * Name)
```

AST · строки 629–714

```
631 Объявляет — FString String;
634 Объявляет — static int32 Counter = 0;
635 Операция — ++Counter
636 Если (Counter < 10)
638   Вызывает String.Appendf(TEXT("AlphaToCoverageEnable = %u\n"), Desc.BlendState.AlphaToCoverageEnable)
639   Вызывает String.Appendf(TEXT("IndependentBlendEnable = %u\n"), Desc.BlendState.IndependentBlendEnable)
641   Объявляет — uint32 NumBlendRT = Desc.BlendState.IndependentBlendEnable? Desc.RTFormatArray.NumRenderTargets : 1;
642   Цикл — for (uint32 Index = 0; Index < NumBlendRT; ++Index)
644     Объявляет — const D3D12_RENDER_TARGET_BLEND_DESC& BlendDesc = Desc.BlendState.RenderTarget[Index];
646     Вызывает String.Appendf(TEXT("RenderTarget[%u] = { %u, %u, 0x%X, 0x%X, 0x%X, 0x%X, 0x%X, 0x%X, 0x%X, 0x%X }\n"), Index, BlendDesc.BlendEnable, BlendDesc.LogicOpEnable, BlendDesc.SrcBlend, BlendDesc.DestBlend, BlendDesc.BlendOp, BlendDesc.SrcBlendAlpha, BlendDesc.DestBlendAlpha, BlendDesc.BlendOpAlpha, BlendDesc.LogicOp, BlendDesc.RenderTargetWriteMask)
660   Вызывает String.Appendf(TEXT("SampleMask = 0x%X\n"), Desc.SampleMask)
662   Объявляет — const D3D12_RASTERIZER_DESC& RSState = Desc.RasterizerState;
663   Вызывает String.Appendf(TEXT("FillMode = %u\n"), RSState.FillMode)
664   Вызывает String.Appendf(TEXT("CullMode = %u\n"), RSState.CullMode)
665   Вызывает String.Appendf(TEXT("FrontCounterClockwise = %u\n"), RSState.FrontCounterClockwise)
666   Вызывает String.Appendf(TEXT("DepthBias = %d\n"), RSState.DepthBias)
667   Вызывает String.Appendf(TEXT("DepthBiasClamp = %f\n"), RSState.DepthBiasClamp)
668   Вызывает String.Appendf(TEXT("SlopeScaledDepthBias = %f\n"), RSState.SlopeScaledDepthBias)
669   Вызывает String.Appendf(TEXT("DepthClipEnable = %u\n"), RSState.DepthClipEnable)
670   Вызывает String.Appendf(TEXT("MultisampleEnable = %u\n"), RSState.MultisampleEnable)
671   Вызывает String.Appendf(TEXT("AntialiasedLineEnable = %u\n"), RSState.AntialiasedLineEnable)
672   Вызывает String.Appendf(TEXT("ForcedSampleCount = %u\n"), RSState.ForcedSampleCount)
673   Вызывает String.Appendf(TEXT("ConservativeRaster = %u\n"), RSState.ConservativeRaster)
675   Объявляет — const D3D12_DEPTH_STENCIL_DESC1& DSState = Desc.DepthStencilState;
676   Вызывает String.Appendf(TEXT("DepthEnable = %u\n"), DSState.DepthEnable)
677   Вызывает String.Appendf(TEXT("DepthWriteMask = %u\n"), DSState.DepthWriteMask)
678   Вызывает String.Appendf(TEXT("DepthFunc = %u\n"), DSState.DepthFunc)
679   Вызывает String.Appendf(TEXT("StencilEnable = %u\n"), DSState.StencilEnable)
680   Вызывает String.Appendf(TEXT("StencilReadMask = 0x%X\n"), DSState.StencilReadMask)
681   Вызывает String.Appendf(TEXT("StencilWriteMask = 0x%X\n"), DSState.StencilWriteMask)
682   Вызывает String.Appendf(TEXT("FrontFace = { %u, %u, %u, %u }\n"), DSState.FrontFace.StencilFailOp, DSState.FrontFace.StencilDepthFailOp, DSState.FrontFace.StencilFailOp, DSState.FrontFace.StencilFunc)
683   Вызывает String.Appendf(TEXT("BackFace  = { %u, %u, %u, %u }\n"), DSState.BackFace.StencilFailOp, DSState.BackFace.StencilDepthFailOp, DSState.BackFace.StencilFailOp, DSState.BackFace.StencilFunc)
685   Вызывает String.Appendf(TEXT("InputLayout.NumElements = %u\n"), Desc.InputLayout.NumElements)
686   Цикл — for (uint32 Index = 0; Index < Desc.InputLayout.NumElements; ++Index)
688     Объявляет — const D3D12_INPUT_ELEMENT_DESC& ILDesc = Desc.InputLayout.pInputElementDescs[Index];
690     Вызывает String.Appendf(TEXT("InputLayout[%u] = { \"%S\", %u, 0x%X, %u, %u, 0x%X, %u }\n"), Index, ILDesc.SemanticName, ILDesc.SemanticIndex, ILDesc.Format, ILDesc.InputSlot, ILDesc.AlignedByteOffset, ILDesc.InputSlotClass, ILDesc.InstanceDataStepRate)
694   Вызывает String.Appendf(TEXT("IBStripCutValue = 0x%X\n"), Desc.IBStripCutValue)
695   Вызывает String.Appendf(TEXT("PrimitiveTopologyType = 0x%X\n"), Desc.PrimitiveTopologyType)
696   Вызывает String.Appendf(TEXT("NumRenderTargets = %u\n"), Desc.RTFormatArray.NumRenderTargets)
697   Цикл — for (uint32 Index = 0; Index < Desc.RTFormatArray.NumRenderTargets; ++Index)
699     Вызывает String.Appendf(TEXT("RTVFormats[%u] = 0x%X\n"), Index, Desc.RTFormatArray.RTFormats[Index])
701   Вызывает String.Appendf(TEXT("DSVFormat = 0x%X\n"), Desc.DSVFormat)
702   Вызывает String.Appendf(TEXT("SampleDesc = { %u, %u }\n"), Desc.SampleDesc.Count, Desc.SampleDesc.Quality)
703   Вызывает String.Appendf(TEXT("NodeMask = 0x%X\n"), Desc.NodeMask)
704   Вызывает String.Appendf(TEXT("Flags = 0x%X\n"), Desc.Flags)
706   Вызывает DumpShaderAsm(String, Desc.VS)
707   Вызывает DumpShaderAsm(String, Desc.MS)
708   Вызывает DumpShaderAsm(String, Desc.AS)
709   Вызывает DumpShaderAsm(String, Desc.GS)
710   Вызывает DumpShaderAsm(String, Desc.PS)
713 Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to create graphics PSO with combined hash 0x%ls:\n%ls", Name, *String)
```

<a id="sym-1270050"></a>

## DumpComputePSO

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 716 · function

```
void DumpComputePSO(const FD3D12_COMPUTE_PIPELINE_STATE_DESC & Desc,const TCHAR * Name)
```

AST · строки 716–730

```
718 Объявляет — static int32 Counter = 0;
720 Объявляет — FString String;
723 Операция — ++Counter
724 Если (Counter < 10)
726   Вызывает DumpShaderAsm(String, Desc.CS)
729 Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to create compute PSO with combined hash 0x%ls:\n%ls", Name, *String)
```

<a id="sym-1270051"></a>

## CreatePipelineStateFromStream

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 733 · function

```
HRESULT CreatePipelineStateFromStream(ID3D12PipelineState * & PSO,ID3D12Device2 * Device,const D3D12_PIPELINE_STATE_STREAM_DESC * Desc,ID3D12PipelineLibrary1 * Library,const TCHAR * Name)
```

AST · строки 733–767

```
735 Объявляет — HRESULT hr;
736 Если (Library)
739   Записывает в hr значение Library->LoadPipeline(Name, Desc, IID_PPV_ARGS(&PSO))
740   Если (hr == E_INVALIDARG)
744     Вызывает SCOPE_CYCLE_COUNTER(STAT_PSOCreateTime)
745     Записывает в hr значение Device->CreatePipelineState(Desc, IID_PPV_ARGS(&PSO))
748     Если (SUCCEEDED(hr))
751       Записывает в hr значение Library->StorePipeline(Name, PSO)
752       Вызывает check(hr != E_INVALIDARG)
756 Иначе
758   Вызывает SCOPE_CYCLE_COUNTER(STAT_PSOCreateTime)
759   Записывает в hr значение Device->CreatePipelineState(Desc, IID_PPV_ARGS(&PSO))
760   Если (FAILED(hr))
762     Вызывает UE_LOGF(LogD3D12RHI, Error, "Failed to create pipeline state with combined hash %ls, error %x.", Name, hr)
766 Возвращает hr
```

<a id="sym-1270052"></a>

## FastHashName

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 769 · function

```
void FastHashName(wchar_t Name[17],uint64 Hash)
```

AST · строки 769–778

```
771 Цикл — for (int32 i = 0; i < 16; i++)
773   Записывает в Hash значение (Hash << 4) | (Hash >> 60)
774   Объявляет — auto Ch = (Hash & 0xF);
775   Записывает в Name[i] значение Ch + ((Ch < 10)? '0' : 'A' - 10)
777 Записывает в Name[16] значение 0
```

<a id="sym-1270053"></a>

## CreatePipelineStateWrapper

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 780 · function

```
void CreatePipelineStateWrapper(ID3D12PipelineState ** PSO,FD3D12Adapter * Adapter,const GraphicsPipelineCreationArgs_POD * CreationArgs)
```

AST с фрагментами · строки 780–831

```
783 Объявляет — wchar_t Name[17];
784 Вызывает FastHashName(Name, CreationArgs->Desc.CombinedHash)
786 Ветка препроцессора — #if LOG_PSO_CREATES
787   Объявляет — const FString CreatePipelineStateMessage = FString::Printf(TEXT("CreateGraphicsPipelineState (Hash = %s)"), Name);
788   Вызывает SCOPE_LOG_TIME(*CreatePipelineStateMessage, &GD3D12CreatePSOTime)
792 Объявляет — ID3D12Device2* const pDevice2 = Adapter->GetD3DDevice2();
793 Вызывает check(pDevice2)
795 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
796   Если (CreationArgs->Desc.UsesMeshShaders())
798     Объявляет — FD3D12_MESH_PIPELINE_STATE_STREAM Stream = CreationArgs->Desc.Desc.MeshPipelineStateStream();
799     Объявляет — const D3D12_PIPELINE_STATE_STREAM_DESC StreamDesc = { sizeof(Stream), &Stream };
800     Объявляет — HRESULT hr = CreatePipelineStateFromStream(*PSO, pDevice2, &StreamDesc, static_cast<ID3D12PipelineLibrary1*>(CreationArgs->Library), Name);
801     Если (FAILED(hr))
804       Вызывает DumpGraphicsPSO(CreationArgs->Desc.Desc, Name)
807       Если (hr == DXGI_ERROR_DEVICE_REMOVED || hr == DXGI_ERROR_DEVICE_HUNG)
809         Вызывает VERIFYD3D12RESULT_EX(hr, pDevice2)
813   Фрагмент с неоднозначным синтаксисом — else
816 Объявляет — FD3D12_GRAPHICS_PIPELINE_STATE_STREAM Stream = CreationArgs->Desc.Desc.PipelineStateStream();
817 Объявляет — const D3D12_PIPELINE_STATE_STREAM_DESC StreamDesc = { sizeof(Stream), &Stream };
818 Объявляет — HRESULT hr = CreatePipelineStateFromStream(*PSO, pDevice2, &StreamDesc, static_cast<ID3D12PipelineLibrary1*>(CreationArgs->Library), Name);
819 Если (FAILED(hr))
822   Вызывает DumpGraphicsPSO(CreationArgs->Desc.Desc, Name)
825   Если (hr == DXGI_ERROR_DEVICE_REMOVED || hr == DXGI_ERROR_DEVICE_HUNG)
827     Вызывает VERIFYD3D12RESULT_EX(hr, pDevice2)
```

<a id="sym-1270054"></a>

## CreatePipelineStateWrapper

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 833 · function

```
void CreatePipelineStateWrapper(ID3D12PipelineState ** PSO,FD3D12Adapter * Adapter,const ComputePipelineCreationArgs_POD * CreationArgs)
```

AST · строки 833–863

```
836 Объявляет — wchar_t Name[17];
837 Вызывает FastHashName(Name, CreationArgs->Desc.CombinedHash)
839 Ветка препроцессора — #if LOG_PSO_CREATES
840   Объявляет — const FString CreatePipelineStateMessage = FString::Printf(TEXT("CreateComputePipelineState (Hash = %s)"), Name);
841   Вызывает SCOPE_LOG_TIME(*CreatePipelineStateMessage, &GD3D12CreatePSOTime)
844 Объявляет — ID3D12Device2* const pDevice2 = Adapter->GetD3DDevice2();
845 Вызывает check(pDevice2)
847 Объявляет — FD3D12_COMPUTE_PIPELINE_STATE_STREAM Stream = CreationArgs->Desc.Desc.PipelineStateStream();
848 Объявляет — const D3D12_PIPELINE_STATE_STREAM_DESC StreamDesc = { sizeof(Stream), &Stream };
850 Объявляет — HRESULT hr = CreatePipelineStateFromStream(*PSO, pDevice2, &StreamDesc, static_cast<ID3D12PipelineLibrary1*>(CreationArgs->Library), Name);
851 Если (FAILED(hr))
854   Если (hr == DXGI_ERROR_DEVICE_REMOVED || hr == DXGI_ERROR_DEVICE_HUNG)
856     Вызывает VERIFYD3D12RESULT_EX(hr, pDevice2)
858   Иначе
860     Вызывает DumpComputePSO(CreationArgs->Desc.Desc, Name)
```

<a id="sym-1270055"></a>

## GetNVShaderExtensionDesc

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 868 · function

```
NVAPI_D3D12_PSO_SET_SHADER_EXTENSION_SLOT_DESC GetNVShaderExtensionDesc(uint32 UavSlot)
```

AST · строки 868–883

```
871 Объявляет — NVAPI_D3D12_PSO_SET_SHADER_EXTENSION_SLOT_DESC ShdExtensionDesc;
872 Записывает в ShdExtensionDesc.psoExtension значение NV_PSO_SET_SHADER_EXTNENSION_SLOT_AND_SPACE
873 Записывает в ShdExtensionDesc.baseVersion значение NV_PSO_EXTENSION_DESC_VER
874 Записывает в ShdExtensionDesc.version значение NV_SET_SHADER_EXTENSION_SLOT_DESC_VER
875 Записывает в ShdExtensionDesc.uavSlot значение UavSlot
876 Ветка препроцессора — #if 0 // TEMP_RENDERDOC_WORKAROUND
878   Записывает в ShdExtensionDesc.registerSpace значение 0xFFFFFFFF
879   Ветка препроцессора — #else
880     Записывает в ShdExtensionDesc.registerSpace значение UE_HLSL_SPACE_NV_SHADER_EXTN
882 Возвращает ShdExtensionDesc
```

<a id="sym-1270056"></a>

## CreatePipelineStateWithExtensions

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 887 · function

```
void CreatePipelineStateWithExtensions(ID3D12PipelineState ** PSO,FD3D12Adapter * Adapter,const TCreationArgs * CreationArgs,TArrayView<const FShaderCodeVendorExtension> VendorExtensions)
```

AST · строки 887–943

```
889 Перебор — for (const FShaderCodeVendorExtension& Extension : VendorExtensions)
892   Если (Extension.bIsOptional && Extension.VendorId != GetRHIDeviceVendorId())
894     Переходит к следующей итерации — continue;
897   Ветка препроцессора — #if WITH_NVAPI
898     Если (Extension.VendorId == EGpuVendorId::Nvidia)
900       Если (Extension.Parameter.Type == EShaderParameterType::UAV)
902         Объявляет — const NVAPI_D3D12_PSO_SET_SHADER_EXTENSION_SLOT_DESC ShdExtensionDesc = GetNVShaderExtensionDesc(Extension.Parameter.BaseIndex);
904         Объявляет — NvAPI_Status NvStatus = NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread( Adapter->GetD3DDevice(), ShdExtensionDesc.uavSlot, ShdExtensionDesc.registerSpace );
909         Вызывает check(NvStatus == NVAPI_OK)
911         Вызывает CreatePipelineStateWrapper(PSO, Adapter, CreationArgs)
914         Записывает в NvStatus значение NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread( Adapter->GetD3DDevice(), 0xFFFFFFFF, 0 )
919         Вызывает check(NvStatus == NVAPI_OK)
921         Завершает вызов без значения
925   Если (Extension.VendorId == EGpuVendorId::Amd)
929     Вызывает CreatePipelineStateWrapper(PSO, Adapter, CreationArgs)
930     Завершает вызов без значения
932   Иначе
932     Если (Extension.VendorId == EGpuVendorId::Intel)
936       Вызывает CreatePipelineStateWrapper(PSO, Adapter, CreationArgs)
937       Завершает вызов без значения
942 Вызывает CreatePipelineStateWrapper(PSO, Adapter, CreationArgs)
```

<a id="sym-1270057"></a>

## CreateGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 946 · function

```
void CreateGraphicsPipelineState(ID3D12PipelineState ** PSO,FD3D12Adapter * Adapter,const GraphicsPipelineCreationArgs_POD * CreationArgs)
```

AST с фрагментами · строки 946–977

```
948 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
949   Если (CreationArgs->Desc.HasVendorExtensions())
952     Объявляет — TArray<FShaderCodeVendorExtension, TInlineAllocator<2 /* VS + PS */>> MergedExtensions;
954     Операция — #define MERGE_EXT(Initial) \ if (CreationArgs->Desc.Initial##SExtensions != nullptr) \ { \ for (const FShaderCodeVendorExtension& Extension : *CreationArgs->Desc.Initial##SExtensions) \ { \ MergedExtensions.AddUnique(Extension); \ } \ }
963     Вызывает MERGE_EXT(V)
964     Вызывает MERGE_EXT(M)
965     Вызывает MERGE_EXT(A)
966     Вызывает MERGE_EXT(P)
967     Вызывает MERGE_EXT(G)
968     Операция — #undef MERGE_EXT
970     Вызывает CreatePipelineStateWithExtensions(PSO, Adapter, CreationArgs, MergedExtensions)
972   Фрагмент с неоднозначным синтаксисом — else
975 Вызывает CreatePipelineStateWrapper(PSO, Adapter, CreationArgs)
```

<a id="sym-1270058"></a>

## CreateComputePipelineState

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 979 · function

```
void CreateComputePipelineState(ID3D12PipelineState ** PSO,FD3D12Adapter * Adapter,const ComputePipelineCreationArgs_POD * CreationArgs)
```

AST с фрагментами · строки 979–991

```
981 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
982   Если (CreationArgs->Desc.HasVendorExtensions())
984     Вызывает CreatePipelineStateWithExtensions(PSO, Adapter, CreationArgs, TArrayView<const FShaderCodeVendorExtension>(*CreationArgs->Desc.Extensions))
986   Фрагмент с неоднозначным синтаксисом — else
989 Вызывает CreatePipelineStateWrapper(PSO, Adapter, CreationArgs)
```

<a id="sym-1270059"></a>

## FD3D12PipelineState::Create

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 993 · function

```
void FD3D12PipelineState::Create(const ComputePipelineCreationArgs & InCreationArgs)
```

AST · строки 993–998

```
995 Вызывает check(PipelineState.GetReference() == nullptr)
996 Вызывает CreateComputePipelineState(PipelineState.GetInitReference(), GetParentAdapter(), &InCreationArgs.Args)
997 Записывает в InitState значение (PipelineState.GetReference() != nullptr)? PSOInitState::Initialized : PSOInitState::CreationFailed
```

<a id="sym-1270060"></a>

## FD3D12PipelineState::CreateAsync

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 1000 · function

```
void FD3D12PipelineState::CreateAsync(const ComputePipelineCreationArgs & InCreationArgs)
```

AST · строки 1000–1008

```
1002 Вызывает check(PipelineState.GetReference() == nullptr && Worker == nullptr)
1003 Записывает в Worker значение new FAsyncTask<FD3D12PipelineStateWorker>(GetParentAdapter(), InCreationArgs)
1004 Если (Worker)
1006   Вызывает Worker->StartBackgroundTask()
```

<a id="sym-1270061"></a>

## FD3D12PipelineState::Create

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 1010 · function

```
void FD3D12PipelineState::Create(const GraphicsPipelineCreationArgs & InCreationArgs)
```

AST · строки 1010–1015

```
1012 Вызывает check(PipelineState.GetReference() == nullptr)
1013 Вызывает CreateGraphicsPipelineState(PipelineState.GetInitReference(), GetParentAdapter(), &InCreationArgs.Args)
1014 Записывает в InitState значение (PipelineState.GetReference() != nullptr) ? PSOInitState::Initialized : PSOInitState::CreationFailed
```

<a id="sym-1270062"></a>

## FD3D12PipelineState::CreateAsync

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 1017 · function

```
void FD3D12PipelineState::CreateAsync(const GraphicsPipelineCreationArgs & InCreationArgs)
```

AST · строки 1017–1025

```
1019 Вызывает check(PipelineState.GetReference() == nullptr && Worker == nullptr)
1020 Записывает в Worker значение new FAsyncTask<FD3D12PipelineStateWorker>(GetParentAdapter(), InCreationArgs)
1021 Если (Worker)
1023   Вызывает Worker->StartBackgroundTask()
```

<a id="sym-1270063"></a>

## FD3D12PipelineStateWorker::DoWork

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.cpp, строка 1027 · function

```
void FD3D12PipelineStateWorker::DoWork()
```

AST · строки 1027–1041

```
1029 Если (bIsGraphics)
1031   Вызывает CreateGraphicsPipelineState(PSO.GetInitReference(), GetParentAdapter(), CreationArgs.GraphicsArgs)
1032   Вызывает CreationArgs.GraphicsArgs->Destroy()
1033   Операция — delete CreationArgs.GraphicsArgs
1035 Иначе
1037   Вызывает CreateComputePipelineState(PSO.GetInitReference(), GetParentAdapter(), CreationArgs.ComputeArgs)
1038   Вызывает CreationArgs.ComputeArgs->Destroy()
1039   Операция — delete CreationArgs.ComputeArgs
```

<a id="sym-1270064"></a>

## SaveByteCode

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 84 · prototype

```
void SaveByteCode(D3D12_SHADER_BYTECODE & ByteCode)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270032)

<a id="sym-1270065"></a>

## ComputePipelineCreationArgs_POD::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 91 · function

```
void ComputePipelineCreationArgs_POD::Init(const ComputePipelineCreationArgs_POD & InArgs)
```

AST · строки 91–97

```
93 Записывает в Desc значение InArgs.Desc
94 Записывает в Library значение InArgs.Library
96 Вызывает SaveByteCode(Desc.Desc.CS)
```

<a id="sym-1270066"></a>

## ComputePipelineCreationArgs_POD::Destroy

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 99 · prototype

```
void ComputePipelineCreationArgs_POD::Destroy()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270033)

<a id="sym-1270067"></a>

## GraphicsPipelineCreationArgs_POD::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 107 · function

```
void GraphicsPipelineCreationArgs_POD::Init(const GraphicsPipelineCreationArgs_POD & InArgs)
```

AST · строки 107–117

```
109 Записывает в Desc значение InArgs.Desc
110 Записывает в Library значение InArgs.Library
112 Вызывает SaveByteCode(Desc.Desc.VS)
113 Вызывает SaveByteCode(Desc.Desc.MS)
114 Вызывает SaveByteCode(Desc.Desc.AS)
115 Вызывает SaveByteCode(Desc.Desc.PS)
116 Вызывает SaveByteCode(Desc.Desc.GS)
```

<a id="sym-1270068"></a>

## GraphicsPipelineCreationArgs_POD::Destroy

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 119 · prototype

```
void GraphicsPipelineCreationArgs_POD::Destroy()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270034)

<a id="sym-1270069"></a>

## ComputePipelineCreationArgs::ComputePipelineCreationArgs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 124 · function

```
ComputePipelineCreationArgs::ComputePipelineCreationArgs(const FD3D12ComputePipelineStateDesc * InDesc,ID3D12PipelineLibrary * InLibrary)
```

AST · строки 124–128

```
126 Записывает в Args.Desc значение *InDesc
127 Записывает в Args.Library значение InLibrary
```

<a id="sym-1270070"></a>

## ComputePipelineCreationArgs::ComputePipelineCreationArgs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 130 · function

```
ComputePipelineCreationArgs::ComputePipelineCreationArgs(const ComputePipelineCreationArgs & InArgs)
```

AST · строки 130–132

```
131 Инициализирует — : ComputePipelineCreationArgs(&InArgs.Args.Desc, InArgs.Args.Library)
132 Пустое тело функции.
```

<a id="sym-1270071"></a>

## GraphicsPipelineCreationArgs::GraphicsPipelineCreationArgs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 139 · function

```
GraphicsPipelineCreationArgs::GraphicsPipelineCreationArgs(const FD3D12LowLevelGraphicsPipelineStateDesc * InDesc,ID3D12PipelineLibrary * InLibrary)
```

AST · строки 139–143

```
141 Записывает в Args.Desc значение *InDesc
142 Записывает в Args.Library значение InLibrary
```

<a id="sym-1270072"></a>

## GraphicsPipelineCreationArgs::GraphicsPipelineCreationArgs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 145 · function

```
GraphicsPipelineCreationArgs::GraphicsPipelineCreationArgs(const GraphicsPipelineCreationArgs & InArgs)
```

AST · строки 145–147

```
146 Инициализирует — : GraphicsPipelineCreationArgs(&InArgs.Args.Desc, InArgs.Args.Library)
147 Пустое тело функции.
```

<a id="sym-1270073"></a>

## FD3D12PipelineStateCache::WriteOutShaderBlob

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 159 · prototype

```
void FD3D12PipelineStateCache::WriteOutShaderBlob(PSO_CACHE_TYPE Cache,ID3D12PipelineState * APIPso)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270042)

<a id="sym-1270074"></a>

## FD3D12PipelineStateCache::ReadBackShaderBlob

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 162 · function

```
void FD3D12PipelineStateCache::ReadBackShaderBlob(PipelineStateDescType & Desc,PSO_CACHE_TYPE Cache)
```

AST · строки 162–184

```
164 Объявляет — SIZE_T* cachedBlobOffset = nullptr;
165 Вызывает DiskCaches[Cache].SetPointerAndAdvanceFilePosition((void**)&cachedBlobOffset, sizeof(SIZE_T))
167 Объявляет — SIZE_T* cachedBlobSize = nullptr;
168 Вызывает DiskCaches[Cache].SetPointerAndAdvanceFilePosition((void**)&cachedBlobSize, sizeof(SIZE_T))
170 Вызывает check(cachedBlobOffset)
171 Вызывает check(cachedBlobSize)
173 Если (UseCachedBlobs())
175   Вызывает check(*cachedBlobSize)
176   Записывает в Desc.CachedPSO.CachedBlobSizeInBytes значение *cachedBlobSize
177   Записывает в Desc.CachedPSO.pCachedBlob значение DiskBinaryCache.GetDataAt(*cachedBlobOffset)
179 Иначе
181   Записывает в Desc.CachedPSO.CachedBlobSizeInBytes значение 0
182   Записывает в Desc.CachedPSO.pCachedBlob значение nullptr
```

<a id="sym-1270075"></a>

## FD3D12PipelineStateCache::UsePipelineLibrary

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 186 · function

```
bool FD3D12PipelineStateCache::UsePipelineLibrary() const
```

AST · строки 186–189

```
188 Возвращает bUseAPILibaries && PipelineLibrary != nullptr
```

<a id="sym-1270076"></a>

## FD3D12PipelineStateCache::UseCachedBlobs

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 191 · function

```
bool FD3D12PipelineStateCache::UseCachedBlobs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–196

```
195 Возвращает false
```

<a id="sym-1270077"></a>

## FD3D12PipelineStateCache::OnPSOCreated

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 200 · prototype

```
void FD3D12PipelineStateCache::OnPSOCreated(FD3D12PipelineState * PipelineState,const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270035)

<a id="sym-1270078"></a>

## FD3D12PipelineStateCache::OnPSOCreated

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 201 · prototype

```
void FD3D12PipelineStateCache::OnPSOCreated(FD3D12PipelineState * PipelineState,const FD3D12ComputePipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270036)

<a id="sym-1270079"></a>

## FD3D12PipelineStateCache::AddToDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 203 · prototype

```
void FD3D12PipelineStateCache::AddToDiskCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc,FD3D12PipelineState * PipelineState)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270040)

<a id="sym-1270080"></a>

## FD3D12PipelineStateCache::AddToDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 204 · prototype

```
void FD3D12PipelineStateCache::AddToDiskCache(const FD3D12ComputePipelineStateDesc & Desc,FD3D12PipelineState * PipelineState)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270041)

<a id="sym-1270081"></a>

## FD3D12PipelineStateCache::RebuildFromDiskCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 211 · prototype

```
void FD3D12PipelineStateCache::RebuildFromDiskCache()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270037)

<a id="sym-1270082"></a>

## FD3D12PipelineStateCache::Close

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 213 · prototype

```
void FD3D12PipelineStateCache::Close()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270043)

<a id="sym-1270083"></a>

## FD3D12PipelineStateCache::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 215 · prototype

```
void FD3D12PipelineStateCache::Init(FString & GraphicsCacheFilename,FString & ComputeCacheFilename,FString & DriverBlobFilename)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270044)

<a id="sym-1270084"></a>

## FD3D12PipelineStateCache::IsInErrorState

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 216 · prototype

```
bool FD3D12PipelineStateCache::IsInErrorState() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270045)

<a id="sym-1270085"></a>

## FD3D12PipelineStateCache::FD3D12PipelineStateCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 218 · prototype

```
FD3D12PipelineStateCache::FD3D12PipelineStateCache(FD3D12Adapter * InParent)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270046)

<a id="sym-1270086"></a>

## FD3D12PipelineStateCache::~FD3D12PipelineStateCache

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12PipelineState.h, строка 219 · prototype

```
FD3D12PipelineStateCache::~FD3D12PipelineStateCache()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270047)

<a id="sym-1270087"></a>

## FD3D12Payload::FD3D12Payload

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Submission.h, строка 16 · function

```
FD3D12Payload::FD3D12Payload(FD3D12Queue & Queue)
```

AST · строки 16–20

```
17 Инициализирует — : FD3D12PayloadBase(Queue)
19 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::PayloadCreated(this, Queue))
```

<a id="sym-1270088"></a>

## GetSwapChainSurface

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 17 · prototype

```
FD3D12Texture * GetSwapChainSurface(FD3D12Device * Parent,EPixelFormat PixelFormat,uint32 SizeX,uint32 SizeY,IDXGISwapChain * SwapChain,uint32 BackBufferIndex,TRefCountPtr<ID3D12Resource> BackBufferResourceOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1270089"></a>

## FD3D12Viewport::FD3D12Viewport

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 27 · function

```
FD3D12Viewport::FD3D12Viewport(class FD3D12Adapter * InParent,HWND InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat InPreferredPixelFormat,uint32 InNumBackBuffers)
```

AST · строки 27–41

```
28 Инициализирует — : FD3D12AdapterChild(InParent) , WindowHandle(InWindowHandle) , SizeX(InSizeX) , SizeY(InSizeY) , PixelFormat(InPreferredPixelFormat) , bIsFullscreen(bInIsFullscreen) , bNeedSwapChain(!FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen"))) , NumBackBuffers(InNumBackBuffers)
37 Вызывает check(NumBackBuffers > 0)
38 Вызывает BackBuffers.SetNum(NumBackBuffers)
39 Вызывает check(IsInGameThread())
40 Вызывает GetParentAdapter()->GetViewports().Add(this)
```

<a id="sym-1270090"></a>

## FD3D12Viewport::Init

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 44 · function

```
void FD3D12Viewport::Init()
```

AST · строки 44–197

```
46 Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
49 Вызывает FlushRenderingCommands()
50 Вызывает Adapter->BlockUntilIdle()
52 Объявляет — IDXGIFactory2* Factory2 = Adapter->GetDXGIFactory2();
54 Объявляет — TArray<IDXGISwapchainProvider*> DXGISwapchainProviderModules = IModularFeatures::Get().GetModularFeatureImplementations<IDXGISwapchainProvider>(IDXGISwapchainProvider::GetModularFeatureName());
55 Объявляет — IDXGISwapchainProvider* DXGISwapchainProvider = nullptr;
56 Перебор — for (IDXGISwapchainProvider* ProviderModule : DXGISwapchainProviderModules)
58   Если (ProviderModule->SupportsRHI(ERHIInterfaceType::D3D12))
60     Записывает в DXGISwapchainProvider значение ProviderModule
61     Выходит из ближайшего цикла или switch — break;
65 Если (DXGISwapchainProvider)
67   Объявляет — static bool bCustomSwapchainLogged = false;
68   Если (!bCustomSwapchainLogged)
70     Вызывает UE_LOGF(LogD3D12RHI, Log, "Found a custom swapchain provider: '%ls'.", DXGISwapchainProvider->GetProviderName())
71     Записывает в bCustomSwapchainLogged значение true
75 Записывает в bAllowTearing значение false
76 Если (GD3D12UseAllowTearing)
78   Если (IDXGIFactory5* Factory5 = Adapter->GetDXGIFactory5())
80     Объявляет — BOOL AllowTearing = FALSE;
81     Вызывает Factory5->CheckFeatureSupport(DXGI_FEATURE_PRESENT_ALLOW_TEARING, &AllowTearing, sizeof(AllowTearing))
82     Записывает в bAllowTearing значение (AllowTearing != FALSE)
86 Объявляет — bool bStereoMode = false;
87 Если (FD3D12DynamicRHI::GetD3DRHI()->IsQuadBufferStereoEnabled())
89   Если (Factory2->IsWindowedStereoEnabled())
91     Записывает в bStereoMode значение true
93   Иначе
95     Вызывает UE_LOGF(LogD3D12RHI, Log, "FD3D12Viewport::FD3D12Viewport was not able to create stereo SwapChain; Please enable stereo in driver settings.")
96     Вызывает FD3D12DynamicRHI::GetD3DRHI()->DisableQuadBufferStereo()
100 Вызывает InitializeBackBufferArrays()
103 Если (bNeedSwapChain)
106   Объявляет — ID3D12CommandQueue* CommandQueue = Adapter->GetDevice(0)->GetQueue(ED3D12QueueType::Direct).D3DCommandQueue;
108   Объявляет — UINT SwapChainFlags = DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH;
109   Если (bAllowTearing)
111     Обновляет SwapChainFlags операцией |= с DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING
114   Объявляет — DXGI_SWAP_CHAIN_DESC1 SwapChainDesc1{};
116   Записывает в SwapChainDesc1.Width значение SizeX
117   Записывает в SwapChainDesc1.Height значение SizeY
118   Записывает в SwapChainDesc1.Format значение UE::DXGIUtilities::GetSwapChainFormat(PixelFormat)
119   Записывает в SwapChainDesc1.Stereo значение bStereoMode ? TRUE : FALSE
120   Записывает в SwapChainDesc1.SampleDesc.Count значение 1
121   Записывает в SwapChainDesc1.SampleDesc.Quality значение 0
122   Записывает в SwapChainDesc1.BufferUsage значение DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_SHADER_INPUT
123   Записывает в SwapChainDesc1.BufferCount значение NumBackBuffers
124   Записывает в SwapChainDesc1.Scaling значение DXGI_SCALING_NONE
125   Записывает в SwapChainDesc1.SwapEffect значение DXGI_SWAP_EFFECT_FLIP_DISCARD
126   Записывает в SwapChainDesc1.AlphaMode значение DXGI_ALPHA_MODE_UNSPECIFIED
127   Записывает в SwapChainDesc1.Flags значение SwapChainFlags
129   Объявляет — DXGI_SWAP_CHAIN_FULLSCREEN_DESC FullscreenDesc{};
130   Записывает в FullscreenDesc.RefreshRate.Numerator значение 0
131   Записывает в FullscreenDesc.RefreshRate.Denominator значение 0
132   Записывает в FullscreenDesc.ScanlineOrdering значение DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED
133   Записывает в FullscreenDesc.Scaling значение DXGI_MODE_SCALING_UNSPECIFIED
134   Записывает в FullscreenDesc.Windowed значение !bIsFullscreen
136   Объявляет — HRESULT hr = DXGISwapchainProvider ? DXGISwapchainProvider->CreateSwapChainForHwnd(Factory2, CommandQueue, WindowHandle, &SwapChainDesc1, &FullscreenDesc, nullptr, SwapChain1.GetInitReference()) : Factory2->CreateSwapChainForHwnd(CommandQueue, WindowHandle, &SwapChainDesc1, &FullscreenDesc, nullptr, SwapChain1.GetInitReference());
140   Если (FAILED(hr))
142     Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to create swapchain with the following parameters:")
143     Вызывает UE_LOGF(LogD3D12RHI, Warning, "\tWidth: %d Height: %d DXGI format: %d", SwapChainDesc1.Width, SwapChainDesc1.Height, SwapChainDesc1.Format)
144     Вызывает UE_LOGF(LogD3D12RHI, Warning, "\tBack buffer count: %d", SwapChainDesc1.BufferCount)
145     Вызывает UE_LOGF(LogD3D12RHI, Warning, "\tWindows handle: 0x%llx (IsWindow: %ls)", WindowHandle, IsWindow(WindowHandle) ? TEXT("true") : TEXT("false"))
146     Вызывает UE_LOGF(LogD3D12RHI, Warning, "\tFullscreen: %ls", bIsFullscreen ? TEXT("true") : TEXT("false"))
147     Вызывает UE_LOGF(LogD3D12RHI, Warning, "\tSwapchain flags: 0x%08x", SwapChainDesc1.Flags)
148     Вызывает UE_LOGF(LogD3D12RHI, Warning, "\tCustom swapchain provider: %ls", DXGISwapchainProvider ? DXGISwapchainProvider->GetProviderName() : TEXT("none"))
153     Объявляет — const bool bIsLayeredWindow = IsWindow(WindowHandle) && (GetWindowLongPtr(WindowHandle, GWL_EXSTYLE) & WS_EX_LAYERED) != 0;
155     Если (hr == E_ACCESSDENIED && bIsLayeredWindow)
157       Вызывает UE_LOGF(LogD3D12RHI, Warning, "Window 0x%llx has WS_EX_LAYERED. DXGI does not support swapchains on layered windows; continuing without a swapchain for this viewport.", WindowHandle)
158       Записывает в bNeedSwapChain значение false
160     Иначе
162       Вызывает VERIFYD3D12RESULT(hr)
166   Если (SwapChain1)
168     Вызывает SwapChain1->QueryInterface(IID_PPV_ARGS(SwapChain2.GetInitReference()))
169     Ветка препроцессора — #if DXGI_MAX_SWAPCHAIN_INTERFACE >= 3
170       Вызывает SwapChain1->QueryInterface(IID_PPV_ARGS(SwapChain3.GetInitReference()))
172     Ветка препроцессора — #if DXGI_MAX_SWAPCHAIN_INTERFACE >= 4
173       Вызывает SwapChain1->QueryInterface(IID_PPV_ARGS(SwapChain4.GetInitReference()))
176     Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
177       Вызывает FRHIFrameFlipStatTrackingRunnable::Create(SwapChain1)
185 Объявляет — FScopeLock Lock(&DXGIBackBufferLock);
188 Вызывает Factory2->MakeWindowAssociation(WindowHandle, DXGI_MWA_NO_WINDOW_CHANGES)
192 Вызывает Resize(SizeX, SizeY, bIsFullscreen, PixelFormat)
196 Вызывает ::PostMessageW(WindowHandle, WM_PAINT, 0, 0)
```

<a id="sym-1270091"></a>

## FD3D12Viewport::FinalDestroyInternal

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 199 · function

```
void FD3D12Viewport::FinalDestroyInternal()
```

AST · строки 199–207

```
201 Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
202   Если (SwapChain1.IsValid())
204     Вызывает FRHIFrameFlipStatTrackingRunnable::Release()
```

<a id="sym-1270092"></a>

## FD3D12Viewport::ClearPresentQueue

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 209 · function

```
void FD3D12Viewport::ClearPresentQueue()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-1270093"></a>

## FD3D12Viewport::ConditionalResetSwapChain

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 213 · function

```
void FD3D12Viewport::ConditionalResetSwapChain(bool bIgnoreFocus)
```

AST с фрагментами · строки 213–266

```
215 Если (!bIsValid)
217   Если (bFullscreenLost)
219     Вызывает FlushRenderingCommands()
220     Записывает в bFullscreenLost значение false
221     Вызывает Resize(SizeX, SizeY, false, PixelFormat)
223   Иначе
226     Объявляет — HWND FocusWindow = ::GetFocus();
227     Объявляет — const bool bIsFocused = FocusWindow == WindowHandle;
228     Объявляет — const bool bIsIconic = !!::IsIconic(WindowHandle);
229     Если (bIgnoreFocus || (bIsFocused && !bIsIconic))
231       Вызывает FlushRenderingCommands()
233       Объявляет — HRESULT Result = SwapChain1->SetFullscreenState(bIsFullscreen, nullptr);
234       Если (SUCCEEDED(Result))
236         Записывает в bIsValid значение true
238       Иначе
238         Если (Result != DXGI_ERROR_NOT_CURRENTLY_AVAILABLE && Result != DXGI_STATUS_MODE_CHANGE_IN_PROGRESS)
240           Объявляет — const TCHAR* Name = nullptr;
241           Выбор ветви — switch (Result)
243             Операция — #define CASE_ERROR_NAME(x) case x: Name = TEXT(#x); break
244             Фрагмент с неоднозначным синтаксисом — EMBED_DXGI_ERROR_LIST(CASE_ERROR_NAME, ;)
245             Операция — #undef CASE_ERROR_NAME
246             Ветка default
247               Записывает в Name значение TEXT("unknown error status")
248               Выходит из ближайшего цикла или switch — break;
250           Вызывает UE_LOGF(LogD3D12RHI, Error, "IDXGISwapChain::SetFullscreenState returned 0x%08x, %ls.", Result, Name)
252           Если (bIsFullscreen)
255             Записывает в Result значение SwapChain1->SetFullscreenState(FALSE, nullptr)
256             Если (SUCCEEDED(Result))
258               Записывает в bIsValid значение true
259               Записывает в bIsFullscreen значение false
```

<a id="sym-1270094"></a>

## FD3D12Viewport::CreateDummyBackBufferTextures

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 272 · function

```
FD3D12Texture * FD3D12Viewport::CreateDummyBackBufferTextures(FD3D12Adapter * InAdapter,EPixelFormat InPixelFormat,uint32 InSizeX,uint32 InSizeY)
```

AST · строки 272–290

```
275 Объявляет — bool const bQuadBufferStereo = FD3D12DynamicRHI::GetD3DRHI()->IsQuadBufferStereoEnabled();
276 Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create(TEXT("BackBufferReference"), bQuadBufferStereo ? ETextureDimension::Texture2DArray : ETextureDimension::Texture2D) .SetArraySize(bQuadBufferStereo ? 2 : 1) .SetExtent(FIntPoint(InSizeX, InSizeY)) .SetFormat(InPixelFormat) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::Presentable | ETextureCreateFlags::ResolveTargetable) .SetInitialState(ERHIAccess::Present);
285 Объявляет — FD3D12Texture* Result = InAdapter->CreateLinkedObject<FD3D12Texture>(FRHIGPUMask::All(), [this, &CreateDesc](FD3D12Device* Device, FD3D12Texture* FirstLinkedObject) { return new FD3D12BackBufferReferenceTexture2D(CreateDesc, this, Device); });
289 Возвращает Result
```

<a id="sym-1270095"></a>

## FD3D12Viewport::CreateDummyBackBufferTextures::__anondb1d6be60102

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 286 · function

```
FD3D12Viewport::CreateDummyBackBufferTextures::__anondb1d6be60102(FD3D12Device* Device, FD3D12Texture* FirstLinkedObject)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this, &CreateDesc]
287 Возвращает new FD3D12BackBufferReferenceTexture2D(CreateDesc, this, Device)
```

<a id="sym-1270096"></a>

## FD3D12Viewport::ResizeInternal

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 293 · function

```
void FD3D12Viewport::ResizeInternal()
```

AST с фрагментами · строки 293–375

```
295 Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
297 Вызывает InitializeBackBufferArrays()
299 Объявляет — UINT SwapChainFlags = DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH;
300 Если (bAllowTearing)
302   Обновляет SwapChainFlags операцией |= с DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING
305 Ветка препроцессора — #if WITH_MGPU
306   Если (GNumExplicitGPUsForRendering > 1)
308     Объявляет — TArray<ID3D12CommandQueue*> CommandQueues;
309     Объявляет — TArray<uint32> NodeMasks;
311     Цикл — for (uint32 Index = 0; Index < NumBackBuffers; Index++)
314       Записывает в BackBuffers[Index].GPUIndex значение BackbufferMultiGPUBinding == INDEX_NONE ? (Index % GNumExplicitGPUsForRendering) : BackbufferMultiGPUBinding
318     Цикл — for (uint32 Index = 0; Index < NumBackBuffers; Index++)
320       Объявляет — FD3D12Device* Device = Adapter->GetDevice(BackBuffers[Index].GPUIndex);
322       Вызывает CommandQueues.Add(Device->GetQueue(ED3D12QueueType::Direct).D3DCommandQueue)
323       Вызывает NodeMasks.Add(Device->GetGPUMask().GetNative())
326     Если (SwapChain3)
328       Вызывает VERIFYD3D12RESULT_EX(SwapChain3->ResizeBuffers1(NumBackBuffers, SizeX, SizeY, UE::DXGIUtilities::GetSwapChainFormat(PixelFormat), SwapChainFlags, NodeMasks.GetData(), (IUnknown**)CommandQueues.GetData()), Adapter->GetD3DDevice())
331     Цикл — for (uint32 Index = 0; Index < NumBackBuffers; Index++)
333       Объявляет — FD3D12Device* Device = Adapter->GetDevice(BackBuffers[Index].GPUIndex);
335       Вызывает check(BackBuffers[Index].Texture.GetReference() == nullptr)
336       Записывает в BackBuffers[Index].Texture значение GetSwapChainSurface(Device, PixelFormat, SizeX, SizeY, SwapChain1, Index, nullptr)
339   Фрагмент с неоднозначным синтаксисом — else
342 Если (SwapChain1)
344   Вызывает VERIFYD3D12RESULT_LAMBDA(SwapChain1->ResizeBuffers(NumBackBuffers, SizeX, SizeY, UE::DXGIUtilities::GetSwapChainFormat(PixelFormat), SwapChainFlags), Adapter->GetD3DDevice(), [this] { return GetStateString(); })
350 Объявляет — FD3D12Device* Device = Adapter->GetDevice(0);
351 Цикл — for (uint32 i = 0; i < NumBackBuffers; ++i)
353   Вызывает check(BackBuffers[i].Texture.GetReference() == nullptr)
354   Записывает в BackBuffers[i].Texture значение GetSwapChainSurface(Device, PixelFormat, SizeX, SizeY, SwapChain1, i, nullptr)
358 Объявляет — uint32 CurrentBackBufferIndex = 0;
360 Ветка препроцессора — #if DXGI_MAX_SWAPCHAIN_INTERFACE >= 3
361   Если (SwapChain3)
363     Записывает в CurrentBackBufferIndex значение SwapChain3->GetCurrentBackBufferIndex()
367 Вызывает SetBackBufferIndex_RHIThread(CurrentBackBufferIndex)
369 Ветка препроцессора — #if D3D12RHI_USE_DUMMY_BACKBUFFER
371   Записывает в DummyBackBuffer_RenderThread значение CreateDummyBackBufferTextures(Adapter, PixelFormat, SizeX, SizeY)
372   Ветка препроцессора — #else
373     Вызывает SetBackBufferIndex_RenderThread(CurrentBackBufferIndex)
```

<a id="sym-1270097"></a>

## FD3D12Viewport::ResizeInternal::__anondb1d6be60202

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 345 · function

```
FD3D12Viewport::ResizeInternal::__anondb1d6be60202
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [this]
346 Возвращает GetStateString()
```

<a id="sym-1270098"></a>

## FD3D12Viewport::PresentInternal

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 377 · function

```
HRESULT FD3D12Viewport::PresentInternal(int32 SyncInterval)
```

AST · строки 377–414

```
379 Объявляет — UINT Flags = 0;
381 Если (!SyncInterval && !bIsFullscreen && bAllowTearing)
383   Обновляет Flags операцией |= с DXGI_PRESENT_ALLOW_TEARING
386 Вызывает FThreadHeartBeat::Get().PresentFrame()
388 Если (SwapChain1)
391   Объявляет — FRenderThreadIdleScope Scope(ERenderThreadIdleTypes::WaitingForGPUPresent);
393   Объявляет — HRESULT PresentHR;
395   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12_Present)
396   Записывает в PresentHR значение SwapChain1->Present(SyncInterval, Flags)
399   Объявляет — UINT PresentID;
400   Если (SUCCEEDED(SwapChain1->GetLastPresentCount(&PresentID)))
403     Записывает в GRHIPresentCounter значение PresentID + 1
405   Иначе
407     Операция — GRHIPresentCounter++
410   Возвращает PresentHR
413 Возвращает S_OK
```

<a id="sym-1270099"></a>

## FD3D12Viewport::EnableHDR

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 416 · function

```
void FD3D12Viewport::EnableHDR()
```

AST · строки 416–423

```
418 Если ( GRHISupportsHDROutput && IsHDREnabled() )
421   Вызывает EnsureColorSpace(DisplayColorGamut, DisplayOutputFormat)
```

<a id="sym-1270100"></a>

## FD3D12Viewport::ShutdownHDR

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 425 · function

```
void FD3D12Viewport::ShutdownHDR()
```

AST · строки 425–440

```
429 Если (PixelFormat == PF_FloatRGBA)
433   Вызывает EnsureColorSpace(DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709)
435 Иначе
438   Вызывает EnsureColorSpace(EDisplayColorGamut::sRGB_D65, EDisplayOutputFormat::SDR_sRGB)
```

<a id="sym-1270101"></a>

## FD3D12Viewport::CurrentOutputSupportsHDR

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 442 · function

```
bool FD3D12Viewport::CurrentOutputSupportsHDR() const
```

AST · строки 442–479

```
445 Объявляет — bool bOutputSupportsHDR = false;
447 Если (SwapChain4.GetReference())
451   Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
452   Объявляет — IDXGIFactory2* DxgiFactory2 = Adapter->GetDXGIFactory2();
453   Если (DxgiFactory2)
455     Если (!DxgiFactory2->IsCurrent())
457       Вызывает Adapter->CreateDXGIFactory(false)
460     Вызывает check(Adapter->GetDXGIFactory2()->IsCurrent())
463     Объявляет — TRefCountPtr<IDXGIOutput> Output;
464     Вызывает VERIFYD3D12RESULT(SwapChain4->GetContainingOutput(Output.GetInitReference()))
466     Объявляет — TRefCountPtr<IDXGIOutput6> Output6;
467     Если (SUCCEEDED(Output->QueryInterface(IID_PPV_ARGS(Output6.GetInitReference()))))
469       Объявляет — DXGI_OUTPUT_DESC1 OutputDesc;
470       Вызывает VERIFYD3D12RESULT(Output6->GetDesc1(&OutputDesc))
473       Записывает в bOutputSupportsHDR значение (OutputDesc.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020)
478 Возвращает bOutputSupportsHDR
```

<a id="sym-1270102"></a>

## GetDXGIColorSpaceString

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 481 · function

```
const FString GetDXGIColorSpaceString(DXGI_COLOR_SPACE_TYPE ColorSpace)
```

AST · строки 481–498

```
483 Выбор ветви — switch (ColorSpace)
485   Ветка DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
486     Возвращает TEXT("RGB_FULL_G22_NONE_P709")
487   Ветка DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709
488     Возвращает TEXT("RGB_FULL_G10_NONE_P709")
489   Ветка DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
490     Возвращает TEXT("RGB_FULL_G2084_NONE_P2020")
491   Ветка DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020
492     Возвращает TEXT("RGB_FULL_G22_NONE_P2020")
493   Ветка default
494     Выходит из ближайшего цикла или switch — break;
497 Возвращает FString::FromInt(ColorSpace)
```

<a id="sym-1270103"></a>

## FD3D12Viewport::EnsureColorSpace

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 500 · function

```
void FD3D12Viewport::EnsureColorSpace(DXGI_COLOR_SPACE_TYPE NewColorSpace)
```

AST · строки 500–523

```
502 Если (!SwapChain4.GetReference())
504   Завершает вызов без значения
507 Если (ColorSpace != NewColorSpace)
509   Объявляет — uint32 ColorSpaceSupport = 0;
510   Объявляет — HRESULT hr = SwapChain4->CheckColorSpaceSupport(NewColorSpace, &ColorSpaceSupport);
511   Объявляет — FString NewColorSpaceName = GetDXGIColorSpaceString(NewColorSpace);
512   Если (SUCCEEDED(hr) && ((ColorSpaceSupport & DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT) != 0))
514     Вызывает VERIFYD3D12RESULT(SwapChain4->SetColorSpace1(NewColorSpace))
515     Вызывает UE_LOGF(LogD3D12RHI, Verbose, "Setting color space on swap chain (%p): %ls", SwapChain4.GetReference(), *NewColorSpaceName)
516     Записывает в ColorSpace значение NewColorSpace
518   Иначе
520     Вызывает UE_LOGF(LogD3D12RHI, Error, "Warning: unable to set color space %ls to the swapchain: verify EDisplayOutputFormat / swapchain format", *NewColorSpaceName)
```

<a id="sym-1270104"></a>

## FD3D12Viewport::EnsureColorSpace

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 525 · function

```
void FD3D12Viewport::EnsureColorSpace(EDisplayColorGamut DisplayGamut,EDisplayOutputFormat OutputDevice)
```

AST · строки 525–555

```
527 Объявляет — DXGI_COLOR_SPACE_TYPE NewColorSpace = DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
528 Объявляет — const bool bPrimaries2020 = (DisplayGamut == EDisplayColorGamut::Rec2020_D65);
531 Выбор ветви — switch (OutputDevice)
534   Ветка EDisplayOutputFormat::SDR_sRGB
535   Ветка EDisplayOutputFormat::SDR_Rec709
536     Записывает в NewColorSpace значение bPrimaries2020 ? DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020 : DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
537     Выходит из ближайшего цикла или switch — break;
540   Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ST2084
541   Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ST2084
542     Записывает в NewColorSpace значение DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
543     Выходит из ближайшего цикла или switch — break;
546   Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ScRGB
547   Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ScRGB
550     Записывает в NewColorSpace значение DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709
551     Выходит из ближайшего цикла или switch — break;
554 Вызывает EnsureColorSpace(NewColorSpace)
```

<a id="sym-1270105"></a>

## FD3D12Viewport::OnResumeRendering

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 557 · function

```
void FD3D12Viewport::OnResumeRendering()
```

AST · строки 557–558

```
558 Пустое тело функции.
```

<a id="sym-1270106"></a>

## FD3D12Viewport::OnSuspendRendering

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 561 · function

```
void FD3D12Viewport::OnSuspendRendering()
```

AST · строки 561–562

```
562 Пустое тело функции.
```

<a id="sym-1270107"></a>

## FD3D12Viewport::IsPresentAllowed

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 564 · function

```
bool FD3D12Viewport::IsPresentAllowed()
```

AST · строки 564–567

```
566 Возвращает !FD3D12DynamicRHI::GetD3DRHI()->RHIIsRenderingSuspended()
```

<a id="sym-1270108"></a>

## FD3D12DynamicRHI::RHIGetDisplaysInformation

Source/Runtime/D3D12RHI/Private/Windows/WindowsD3D12Viewport.cpp, строка 569 · function

```
void FD3D12DynamicRHI::RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

Передаёт управление OutDisplayInformation.Append с аргументами DisplayList. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает OutDisplayInformation.Append(DisplayList)
```

<a id="sym-1270109"></a>

## D3D12ShaderUtils::GetD3D12DescriptorRangeType

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 51 · function

```
D3D12_DESCRIPTOR_RANGE_TYPE D3D12ShaderUtils::GetD3D12DescriptorRangeType(ERootSignatureRangeType Type)
```

AST · строки 51–64

```
53 Выбор ветви — switch (Type)
55   Ветка ERootSignatureRangeType::SRV
56     Возвращает D3D12_DESCRIPTOR_RANGE_TYPE_SRV
57   Ветка ERootSignatureRangeType::UAV
58     Возвращает D3D12_DESCRIPTOR_RANGE_TYPE_UAV
59   Ветка ERootSignatureRangeType::Sampler
60     Возвращает D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER
61   Ветка default
62     Возвращает D3D12_DESCRIPTOR_RANGE_TYPE_CBV
```

<a id="sym-1270110"></a>

## D3D12ShaderUtils::GetD3D12DescriptorRangeFlags

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 66 · function

```
D3D12_DESCRIPTOR_RANGE_FLAGS D3D12ShaderUtils::GetD3D12DescriptorRangeFlags(ERootSignatureRangeType Type)
```

AST · строки 66–81

```
68 Выбор ветви — switch (Type)
70   Ветка ERootSignatureRangeType::SRV
71     Возвращает D3D12ShaderUtils::StaticRootSignatureConstants::SRVDescriptorRangeFlags
72   Ветка ERootSignatureRangeType::CBV
73     Возвращает D3D12ShaderUtils::StaticRootSignatureConstants::CBVDescriptorRangeFlags
74   Ветка ERootSignatureRangeType::UAV
75     Возвращает D3D12ShaderUtils::StaticRootSignatureConstants::UAVDescriptorRangeFlags
76   Ветка ERootSignatureRangeType::Sampler
77     Возвращает D3D12ShaderUtils::StaticRootSignatureConstants::SamplerDescriptorRangeFlags
78   Ветка default
79     Возвращает D3D12_DESCRIPTOR_RANGE_FLAG_NONE
```

<a id="sym-1270111"></a>

## D3D12ShaderUtils::GetD3D12ShaderVisibility

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 83 · function

```
D3D12_SHADER_VISIBILITY D3D12ShaderUtils::GetD3D12ShaderVisibility(ERootSignatureVisibility Visibility)
```

AST · строки 83–102

```
85 Выбор ветви — switch (Visibility)
87   Ветка ERootSignatureVisibility::Vertex
88     Возвращает D3D12_SHADER_VISIBILITY_VERTEX
89   Ветка ERootSignatureVisibility::Pixel
90     Возвращает D3D12_SHADER_VISIBILITY_PIXEL
91   Ветка ERootSignatureVisibility::Geometry
92     Возвращает D3D12_SHADER_VISIBILITY_GEOMETRY
93   Ветка препроцессора — #if !defined(D3D12RHI_TOOLS_MESH_SHADERS_UNSUPPORTED)
94     Ветка ERootSignatureVisibility::Mesh
95       Возвращает D3D12_SHADER_VISIBILITY_MESH
96     Ветка ERootSignatureVisibility::Amplification
97       Возвращает D3D12_SHADER_VISIBILITY_AMPLIFICATION
99   Ветка default
100     Возвращает D3D12_SHADER_VISIBILITY_ALL
```

<a id="sym-1270112"></a>

## D3D12ShaderUtils::GetVisibilityFlag

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 104 · function

```
const TCHAR * D3D12ShaderUtils::GetVisibilityFlag(ERootSignatureVisibility Visibility)
```

AST · строки 104–123

```
106 Выбор ветви — switch (Visibility)
108   Ветка ERootSignatureVisibility::Vertex
109     Возвращает TEXT("SHADER_VISIBILITY_VERTEX")
110   Ветка ERootSignatureVisibility::Geometry
111     Возвращает TEXT("SHADER_VISIBILITY_GEOMETRY")
112   Ветка ERootSignatureVisibility::Pixel
113     Возвращает TEXT("SHADER_VISIBILITY_PIXEL")
114   Ветка препроцессора — #if !defined(D3D12RHI_TOOLS_MESH_SHADERS_UNSUPPORTED)
115     Ветка ERootSignatureVisibility::Mesh
116       Возвращает TEXT("SHADER_VISIBILITY_MESH")
117     Ветка ERootSignatureVisibility::Amplification
118       Возвращает TEXT("SHADER_VISIBILITY_AMPLIFICATION")
120   Ветка default
121     Возвращает TEXT("SHADER_VISIBILITY_ALL")
```

<a id="sym-1270113"></a>

## D3D12ShaderUtils::GetTypePrefix

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 125 · function

```
const TCHAR * D3D12ShaderUtils::GetTypePrefix(ERootSignatureRangeType Type)
```

AST · строки 125–138

```
127 Выбор ветви — switch (Type)
129   Ветка ERootSignatureRangeType::SRV
130     Возвращает TEXT("SRV(t")
131   Ветка ERootSignatureRangeType::UAV
132     Возвращает TEXT("UAV(u")
133   Ветка ERootSignatureRangeType::Sampler
134     Возвращает TEXT("Sampler(s")
135   Ветка default
136     Возвращает TEXT("CBV(b")
```

<a id="sym-1270114"></a>

## D3D12ShaderUtils::GetFlagName

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 140 · function

```
const TCHAR * D3D12ShaderUtils::GetFlagName(D3D12_ROOT_SIGNATURE_FLAGS Flag)
```

AST · строки 140–172

```
142 Выбор ветви — switch (Flag)
144   Ветка D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT
145     Возвращает TEXT("ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT")
146   Ветка D3D12_ROOT_SIGNATURE_FLAG_DENY_VERTEX_SHADER_ROOT_ACCESS
147     Возвращает TEXT("DENY_VERTEX_SHADER_ROOT_ACCESS")
148   Ветка D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS
149     Возвращает TEXT("DENY_GEOMETRY_SHADER_ROOT_ACCESS")
150   Ветка D3D12_ROOT_SIGNATURE_FLAG_DENY_PIXEL_SHADER_ROOT_ACCESS
151     Возвращает TEXT("DENY_PIXEL_SHADER_ROOT_ACCESS")
152   Ветка D3D12_ROOT_SIGNATURE_FLAG_ALLOW_STREAM_OUTPUT
153     Возвращает TEXT("ALLOW_STREAM_OUTPUT")
155   Ветка препроцессора — #if !defined(D3D12RHI_TOOLS_MESH_SHADERS_UNSUPPORTED)
156     Ветка D3D12_ROOT_SIGNATURE_FLAG_DENY_AMPLIFICATION_SHADER_ROOT_ACCESS
157       Возвращает TEXT("DENY_AMPLIFICATION_SHADER_ROOT_ACCESS")
158     Ветка D3D12_ROOT_SIGNATURE_FLAG_DENY_MESH_SHADER_ROOT_ACCESS
159       Возвращает TEXT("DENY_MESH_SHADER_ROOT_ACCESS")
162   Ветка D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED
163     Возвращает TEXT("CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED")
164   Ветка D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED
165     Возвращает TEXT("SAMPLER_HEAP_DIRECTLY_INDEXED")
167   Ветка default
168     Выходит из ближайшего цикла или switch — break;
171 Возвращает TEXT("")
```

<a id="sym-1270115"></a>

## D3D12ShaderUtils::FRootSignatureCreator::~FRootSignatureCreator

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 180 · prototype

```
D3D12ShaderUtils::FRootSignatureCreator::~FRootSignatureCreator()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1270116"></a>

## D3D12ShaderUtils::FRootSignatureCreator::AddRootFlag

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 182 · prototype

```
void D3D12ShaderUtils::FRootSignatureCreator::AddRootFlag(D3D12_ROOT_SIGNATURE_FLAGS Flag)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270117"></a>

## D3D12ShaderUtils::FRootSignatureCreator::AddConstantBufferViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 183 · prototype

```
void D3D12ShaderUtils::FRootSignatureCreator::AddConstantBufferViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270118"></a>

## D3D12ShaderUtils::FRootSignatureCreator::AddShaderResourceViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 184 · prototype

```
void D3D12ShaderUtils::FRootSignatureCreator::AddShaderResourceViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270119"></a>

## D3D12ShaderUtils::FRootSignatureCreator::AddUnorderedAccessViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 185 · prototype

```
void D3D12ShaderUtils::FRootSignatureCreator::AddUnorderedAccessViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270120"></a>

## D3D12ShaderUtils::FRootSignatureCreator::AddTable

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 186 · prototype

```
void D3D12ShaderUtils::FRootSignatureCreator::AddTable(ERootSignatureVisibility Visibility,ERootSignatureRangeType Type,int32 NumDescriptors,D3D12_DESCRIPTOR_RANGE_FLAGS FlagsOverride=D3D12_DESCRIPTOR_RANGE_FLAG_NONE)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270121"></a>

## D3D12ShaderUtils::FRootSignatureCreator::AddConstantsParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 187 · prototype

```
void D3D12ShaderUtils::FRootSignatureCreator::AddConstantsParameter(uint32 Num32BitValues,uint32 Register,uint32 Space)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270122"></a>

## D3D12ShaderUtils::FRootSignatureCreator::SetFlags

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 189 · function

```
void D3D12ShaderUtils::FRootSignatureCreator::SetFlags(EShaderBindingLayoutFlags InFlags)
```

AST · строки 189–207

```
191 Записывает в Flags значение InFlags
193 Если (EnumHasAnyFlags(InFlags, EShaderBindingLayoutFlags::InputAssembler))
195   Вызывает AddRootFlag(D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT)
198 Если (EnumHasAnyFlags(InFlags, EShaderBindingLayoutFlags::BindlessResources))
200   Вызывает AddRootFlag(D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED)
203 Если (EnumHasAnyFlags(InFlags, EShaderBindingLayoutFlags::BindlessSamplers))
205   Вызывает AddRootFlag(D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED)
```

<a id="sym-1270123"></a>

## D3D12ShaderUtils::FRootSignatureCreator::HasFlags

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 209 · function

```
bool D3D12ShaderUtils::FRootSignatureCreator::HasFlags(EShaderBindingLayoutFlags InFlags) const
```

Возвращает результат EnumHasAllFlags с аргументами Flags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает EnumHasAllFlags(Flags, InFlags)
```

<a id="sym-1270124"></a>

## D3D12ShaderUtils::FRootSignatureCreator::SetRegisterSpace

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 214 · function

```
void D3D12ShaderUtils::FRootSignatureCreator::SetRegisterSpace(uint32 InSpace)
```

Выполняет присваивание RegisterSpace из InSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–217

```
216 Записывает в RegisterSpace значение InSpace
```

<a id="sym-1270125"></a>

## D3D12ShaderUtils::FRootSignatureCreator::GetRegisterSpace

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 219 · function

```
uint32 D3D12ShaderUtils::FRootSignatureCreator::GetRegisterSpace() const
```

AST · строки 219–222

```
221 Возвращает RegisterSpace
```

<a id="sym-1270126"></a>

## D3D12ShaderUtils::FRootSignatureCreator::ShouldSkipType

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 224 · function

```
bool D3D12ShaderUtils::FRootSignatureCreator::ShouldSkipType(ERootSignatureRangeType Type) const
```

AST · строки 224–237

```
226 Если (Type == ERootSignatureRangeType::SRV || Type == ERootSignatureRangeType::UAV)
228   Возвращает EnumHasAnyFlags(Flags, EShaderBindingLayoutFlags::BindlessResources)
231 Если (Type == ERootSignatureRangeType::Sampler)
233   Возвращает EnumHasAnyFlags(Flags, EShaderBindingLayoutFlags::BindlessSamplers)
236 Возвращает false
```

<a id="sym-1270127"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::AddRootFlag

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 256 · function

```
void D3D12ShaderUtils::FBinaryRootSignatureCreator::AddRootFlag(D3D12_ROOT_SIGNATURE_FLAGS RootFlag)
```

AST · строки 256–259

```
258 Обновляет RootFlags операцией |= с RootFlag
```

<a id="sym-1270128"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::AddConstantBufferViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 261 · function

```
void D3D12ShaderUtils::FBinaryRootSignatureCreator::AddConstantBufferViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

AST · строки 261–265

```
263 Объявляет — CD3DX12_ROOT_PARAMETER1& Parameter = Parameters.AddZeroed_GetRef();
264 Вызывает Parameter.InitAsConstantBufferView(Register, Space, StaticRootSignatureConstants::CBVRootDescriptorFlags, GetD3D12ShaderVisibility(Visibility))
```

<a id="sym-1270129"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::AddShaderResourceViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 267 · function

```
void D3D12ShaderUtils::FBinaryRootSignatureCreator::AddShaderResourceViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

AST · строки 267–271

```
269 Объявляет — CD3DX12_ROOT_PARAMETER1& Parameter = Parameters.AddZeroed_GetRef();
270 Вызывает Parameter.InitAsShaderResourceView(Register, Space, D3D12_ROOT_DESCRIPTOR_FLAG_NONE, GetD3D12ShaderVisibility(Visibility))
```

<a id="sym-1270130"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::AddUnorderedAccessViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 273 · function

```
void D3D12ShaderUtils::FBinaryRootSignatureCreator::AddUnorderedAccessViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

AST · строки 273–277

```
275 Объявляет — CD3DX12_ROOT_PARAMETER1& Parameter = Parameters.AddZeroed_GetRef();
276 Вызывает Parameter.InitAsUnorderedAccessView(Register, Space, D3D12_ROOT_DESCRIPTOR_FLAG_NONE, GetD3D12ShaderVisibility(Visibility))
```

<a id="sym-1270131"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::AddConstantsParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 279 · function

```
void D3D12ShaderUtils::FBinaryRootSignatureCreator::AddConstantsParameter(uint32 Num32BitValues,uint32 Register,uint32 Space)
```

AST · строки 279–283

```
281 Объявляет — CD3DX12_ROOT_PARAMETER1& Parameter = Parameters.AddZeroed_GetRef();
282 Вызывает Parameter.InitAsConstants(Num32BitValues, Register, Space)
```

<a id="sym-1270132"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::AddTable

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 285 · function

```
void D3D12ShaderUtils::FBinaryRootSignatureCreator::AddTable(ERootSignatureVisibility Visibility,ERootSignatureRangeType Type,int32 NumDescriptors,D3D12_DESCRIPTOR_RANGE_FLAGS FlagsOverride=D3D12_DESCRIPTOR_RANGE_FLAG_NONE)
```

AST · строки 285–292

```
287 Если (!ShouldSkipType(Type))
289   Объявляет — const FPendingTable NewTable{ Visibility, Type, NumDescriptors, FlagsOverride };
290   Вызывает PendingTables.Emplace(NewTable)
```

<a id="sym-1270133"></a>

## D3D12ShaderUtils::FBinaryRootSignatureCreator::Finalize

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 294 · function

```
const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & D3D12ShaderUtils::FBinaryRootSignatureCreator::Finalize()
```

Границы Ctags · строки 294–321

```
296 Ветка препроцессора — #if !defined(D3D12RHI_TOOLS_RAYTRACING_SHADERS_UNSUPPORTED)
297   Если (RootFlags & D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE)
300     Записывает в RootFlags значение D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE
304 Вызывает DescriptorRanges.SetNum(PendingTables.Num())
306 Цикл — for (int32 Index = 0; Index < PendingTables.Num(); Index++)
308   Объявляет — const FPendingTable& PendingTable = PendingTables[Index];
310   Объявляет — const D3D12_DESCRIPTOR_RANGE_FLAGS RangeFlags = PendingTable.FlagsOverride ? PendingTable.FlagsOverride : GetD3D12DescriptorRangeFlags(PendingTable.Type);
312   Вызывает DescriptorRanges[Index].Init(GetD3D12DescriptorRangeType(PendingTable.Type), PendingTable.NumDescriptors, 0, RegisterSpace, RangeFlags)
314   Объявляет — CD3DX12_ROOT_PARAMETER1& Parameter = Parameters.AddZeroed_GetRef();
315   Вызывает Parameter.InitAsDescriptorTable(1, &DescriptorRanges[Index], GetD3D12ShaderVisibility(PendingTable.Visibility))
318 Вызывает RootDesc.Init_1_1(Parameters.Num(), Parameters.GetData(), 0, nullptr, RootFlags)
320 Возвращает RootDesc
```

<a id="sym-1270134"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::AddRootFlag

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 327 · function

```
void D3D12ShaderUtils::FTextRootSignatureCreator::AddRootFlag(D3D12_ROOT_SIGNATURE_FLAGS InFlag)
```

AST · строки 327–334

```
329 Если (RootFlags.Len() > 0)
331   Обновляет RootFlags операцией += с "|"
333 Обновляет RootFlags операцией += с GetFlagName(InFlag)
```

<a id="sym-1270135"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::AddConstantBufferViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 336 · function

```
void D3D12ShaderUtils::FTextRootSignatureCreator::AddConstantBufferViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

AST · строки 336–344

```
338 Объявляет — FString Line = FString::Printf(TEXT("CBV(t%d, space=%d, visibility=%s))"), Register, Space, GetVisibilityFlag(Visibility));
339 Если (Table.Len() > 0)
341   Обновляет Table операцией += с ","
343 Обновляет Table операцией += с Line
```

<a id="sym-1270136"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::AddShaderResourceViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 346 · function

```
void D3D12ShaderUtils::FTextRootSignatureCreator::AddShaderResourceViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

AST · строки 346–354

```
348 Объявляет — FString Line = FString::Printf(TEXT("SRV(t%d, space=%d, visibility=%s))"), Register, Space, GetVisibilityFlag(Visibility));
349 Если (Table.Len() > 0)
351   Обновляет Table операцией += с ","
353 Обновляет Table операцией += с Line
```

<a id="sym-1270137"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::AddUnorderedAccessViewParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 356 · function

```
void D3D12ShaderUtils::FTextRootSignatureCreator::AddUnorderedAccessViewParameter(uint32 Register,uint32 Space,ERootSignatureVisibility Visibility=ERootSignatureVisibility::All)
```

AST · строки 356–364

```
358 Объявляет — FString Line = FString::Printf(TEXT("UAV(u%d, space=%d, visibility=%s)"), Register, Space, GetVisibilityFlag(Visibility));
359 Если (Table.Len() > 0)
361   Обновляет Table операцией += с ","
363 Обновляет Table операцией += с Line
```

<a id="sym-1270138"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::AddConstantsParameter

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 366 · function

```
void D3D12ShaderUtils::FTextRootSignatureCreator::AddConstantsParameter(uint32 Num32BitValues,uint32 Register,uint32 Space)
```

AST · строки 366–374

```
368 Объявляет — FString Line = FString::Printf(TEXT("RootConstants(num32BitConstants=%d, b%d, space=%d)"), Num32BitValues, Register, Space);
369 Если (Table.Len() > 0)
371   Обновляет Table операцией += с ","
373 Обновляет Table операцией += с Line
```

<a id="sym-1270139"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::AddTable

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 376 · function

```
void D3D12ShaderUtils::FTextRootSignatureCreator::AddTable(ERootSignatureVisibility Visibility,ERootSignatureRangeType Type,int32 NumDescriptors,D3D12_DESCRIPTOR_RANGE_FLAGS FlagsOverride=D3D12_DESCRIPTOR_RANGE_FLAG_NONE)
```

AST · строки 376–389

```
378 Если (!ShouldSkipType(Type))
380   Объявляет — FString Line = FString::Printf(TEXT("DescriptorTable(visibility=%s, %s0, space=%d, numDescriptors=%d))"), GetVisibilityFlag(Visibility), GetTypePrefix(Type), RegisterSpace, NumDescriptors );
383   Если (Table.Len() > 0)
385     Обновляет Table операцией += с ","
387   Обновляет Table операцией += с Line
```

<a id="sym-1270140"></a>

## D3D12ShaderUtils::FTextRootSignatureCreator::GenerateString

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 391 · function

```
FString D3D12ShaderUtils::FTextRootSignatureCreator::GenerateString() const
```

AST · строки 391–397

```
393 Объявляет — FString String = FString::Printf(TEXT("\"RootFlags(%s),%s\""), RootFlags.Len() == 0 ? TEXT("0") : *RootFlags, *Table);
396 Возвращает String
```

<a id="sym-1270141"></a>

## D3D12ShaderUtils::AddAllStandardTablesForVisibility

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 403 · function

```
void D3D12ShaderUtils::AddAllStandardTablesForVisibility(FRootSignatureCreator & Creator,ERootSignatureVisibility Visibility)
```

AST · строки 403–408

```
405 Вызывает Creator.AddTable(Visibility, ERootSignatureRangeType::SRV, MAX_SRVS)
406 Вызывает Creator.AddTable(Visibility, ERootSignatureRangeType::CBV, MAX_CBS)
407 Вызывает Creator.AddTable(Visibility, ERootSignatureRangeType::Sampler, MAX_SAMPLERS)
```

<a id="sym-1270142"></a>

## D3D12ShaderUtils::CreateGfxRootSignature

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 411 · function

```
void D3D12ShaderUtils::CreateGfxRootSignature(FRootSignatureCreator & Creator,EShaderBindingLayoutFlags InFlags)
```

AST · строки 411–440

```
414 Вызывает Creator.SetFlags(InFlags | EShaderBindingLayoutFlags::InputAssembler)
416 Вызывает Creator.AddUnorderedAccessViewParameter(0, UE_HLSL_SPACE_DIAGNOSTIC)
418 Если (EnumHasAnyFlags(InFlags, EShaderBindingLayoutFlags::RootConstants))
420   Объявляет — const uint32 NumConstants = 4u;
421   Вызывает Creator.AddConstantsParameter(NumConstants, 0u, UE_HLSL_SPACE_SHADER_ROOT_CONSTANTS)
426 Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::Pixel)
427 Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::Vertex)
428 Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::Geometry)
430 Ветка препроцессора — #if !defined(D3D12RHI_TOOLS_MESH_SHADERS_UNSUPPORTED)
431   Если (EnumHasAnyFlags(InFlags, EShaderBindingLayoutFlags::AllowMeshShaders))
433     Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::Mesh)
434     Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::Amplification)
438 Вызывает Creator.AddTable(ERootSignatureVisibility::Pixel, ERootSignatureRangeType::UAV, MAX_UAVS)
439 Вызывает Creator.AddTable(ERootSignatureVisibility::Vertex, ERootSignatureRangeType::UAV, MAX_UAVS)
```

<a id="sym-1270143"></a>

## D3D12ShaderUtils::CreateComputeRootSignature

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 443 · function

```
void D3D12ShaderUtils::CreateComputeRootSignature(FRootSignatureCreator & Creator,EShaderBindingLayoutFlags InFlags)
```

AST · строки 443–460

```
446 Вызывает Creator.SetFlags(InFlags)
448 Вызывает Creator.AddUnorderedAccessViewParameter(0, UE_HLSL_SPACE_DIAGNOSTIC)
450 Если (EnumHasAnyFlags(InFlags, EShaderBindingLayoutFlags::RootConstants))
452   Объявляет — const uint32 NumConstants = 4u;
453   Вызывает Creator.AddConstantsParameter(NumConstants, 0u, UE_HLSL_SPACE_SHADER_ROOT_CONSTANTS)
458 Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::All)
459 Вызывает Creator.AddTable(ERootSignatureVisibility::All, ERootSignatureRangeType::UAV, MAX_UAVS)
```

<a id="sym-1270144"></a>

## D3D12ShaderUtils::CreateRayTracingSignature

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 463 · function

```
void D3D12ShaderUtils::CreateRayTracingSignature(FRootSignatureCreator & Creator,bool bLocalRootSignature,D3D12_ROOT_SIGNATURE_FLAGS BaseRootFlags,EShaderBindingLayoutFlags InFlags)
```

AST · строки 463–508

```
465 Вызывает Creator.SetFlags(InFlags)
466 Вызывает Creator.AddRootFlag(BaseRootFlags)
467 Вызывает Creator.SetRegisterSpace(bLocalRootSignature ? UE_HLSL_SPACE_RAY_TRACING_LOCAL : UE_HLSL_SPACE_RAY_TRACING_GLOBAL)
469 Если (bLocalRootSignature)
471   Если (Creator.HasFlags(EShaderBindingLayoutFlags::BindlessResources))
475     Объявляет — uint32 NumConstants = sizeof(FD3D12HitGroupSystemParameters) / sizeof(uint32);
476     Вызывает Creator.AddConstantsParameter(NumConstants, RAY_TRACING_SYSTEM_ROOTCONSTANT_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
478   Иначе
480     Объявляет — uint32 NumConstants = sizeof(FHitGroupSystemRootConstants) / sizeof(uint32);
481     Вызывает Creator.AddConstantsParameter(NumConstants, RAY_TRACING_SYSTEM_ROOTCONSTANT_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
483     Вызывает Creator.AddShaderResourceViewParameter(RAY_TRACING_SYSTEM_INDEXBUFFER_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
484     Вызывает Creator.AddShaderResourceViewParameter(RAY_TRACING_SYSTEM_VERTEXBUFFER_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
487 Иначе
487   Если (Creator.HasFlags(EShaderBindingLayoutFlags::ShaderBindingLayoutUsed))
489     Цикл — for (uint32 Index = 0; Index < FRHIShaderBindingLayout::MaxUniformBufferEntries; ++Index)
491       Вызывает Creator.AddConstantBufferViewParameter(Index, UE_HLSL_SPACE_STATIC_SHADER_BINDINGS)
495 Если (Creator.HasFlags(EShaderBindingLayoutFlags::BindlessResources))
497   Цикл — for (uint32 Index = 0; Index < MAX_CBS; Index++)
499     Вызывает Creator.AddConstantBufferViewParameter(Index, Creator.GetRegisterSpace())
502 Иначе
504   Вызывает AddAllStandardTablesForVisibility(Creator, ERootSignatureVisibility::All)
507 Вызывает Creator.AddTable(ERootSignatureVisibility::All, ERootSignatureRangeType::UAV, MAX_UAVS, D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE | D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE)
```

<a id="sym-1270145"></a>

## D3D12ShaderUtils::GenerateRayTracingSignatureString

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 510 · function

```
FString D3D12ShaderUtils::GenerateRayTracingSignatureString(bool bLocalRootSignature,D3D12_ROOT_SIGNATURE_FLAGS BaseRootFlags,EShaderBindingLayoutFlags InFlags)
```

AST · строки 510–515

```
512 Объявляет — FTextRootSignatureCreator Creator;
513 Вызывает CreateRayTracingSignature(Creator, bLocalRootSignature, BaseRootFlags, InFlags)
514 Возвращает Creator.GenerateString()
```

<a id="sym-1270146"></a>

## D3D12ShaderUtils::GenerateRootSignatureString

Source/Runtime/D3D12RHI/Public/D3D12RootSignatureDefinitions.h, строка 518 · function

```
FString D3D12ShaderUtils::GenerateRootSignatureString(EShaderFrequency InFrequency,EShaderBindingLayoutFlags InFlags)
```

AST · строки 518–536

```
520 Объявляет — FTextRootSignatureCreator Creator;
522 Если (InFrequency < SF_NumGraphicsFrequencies)
524   Вызывает D3D12ShaderUtils::CreateGfxRootSignature(Creator, InFlags)
526 Иначе
526   Если (InFrequency == SF_Compute)
528     Вызывает D3D12ShaderUtils::CreateComputeRootSignature(Creator, InFlags)
530   Иначе
532     Возвращает TEXT("")
535 Возвращает Creator.GenerateString()
```

<a id="sym-1270147"></a>

## ID3D12DynamicRHI::GetInterfaceType

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 23 · function

```
ERHIInterfaceType ID3D12DynamicRHI::GetInterfaceType() const
```

AST · строки 23–23

```
23 Возвращает ERHIInterfaceType::D3D12
```

<a id="sym-1270148"></a>

## ID3D12DynamicRHI::RHIGetAdapterDescs

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 25 · prototype

```
TArray<FD3D12MinimalAdapterDesc> ID3D12DynamicRHI::RHIGetAdapterDescs() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270149"></a>

## ID3D12DynamicRHI::RHIIsPixEnabled

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 26 · prototype

```
bool ID3D12DynamicRHI::RHIIsPixEnabled() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270150"></a>

## ID3D12DynamicRHI::RHIGetDevice_NoMGPU

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 29 · prototype

```
ID3D12Device * ID3D12DynamicRHI::RHIGetDevice_NoMGPU() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270151"></a>

## ID3D12DynamicRHI::RHIGetCommandQueue

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 31 · prototype

```
ID3D12CommandQueue * ID3D12DynamicRHI::RHIGetCommandQueue() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270152"></a>

## ID3D12DynamicRHI::RHIGetDevice

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 32 · prototype

```
ID3D12Device * ID3D12DynamicRHI::RHIGetDevice(uint32 InIndex) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270153"></a>

## ID3D12DynamicRHI::RHIGetDeviceNodeMask

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 33 · prototype

```
uint32 ID3D12DynamicRHI::RHIGetDeviceNodeMask(uint32 InIndex) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270154"></a>

## ID3D12DynamicRHI::RHIGetGraphicsCommandList

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 34 · prototype

```
ID3D12GraphicsCommandList * ID3D12DynamicRHI::RHIGetGraphicsCommandList(FRHICommandListBase & ExecutingCmdList,uint32 InDeviceIndex) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270155"></a>

## ID3D12DynamicRHI::RHIGetSwapChainFormat

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 35 · prototype

```
DXGI_FORMAT ID3D12DynamicRHI::RHIGetSwapChainFormat(EPixelFormat InFormat) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270156"></a>

## ID3D12DynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 37 · prototype

```
FTextureRHIRef ID3D12DynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270157"></a>

## ID3D12DynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 38 · prototype

```
FTextureRHIRef ID3D12DynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270158"></a>

## ID3D12DynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 39 · prototype

```
FTextureRHIRef ID3D12DynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270159"></a>

## ID3D12DynamicRHI::RHIGetResource

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 41 · prototype

```
ID3D12Resource * ID3D12DynamicRHI::RHIGetResource(FRHIBuffer * InBuffer) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270160"></a>

## ID3D12DynamicRHI::RHIGetResourceDeviceIndex

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 42 · prototype

```
uint32 ID3D12DynamicRHI::RHIGetResourceDeviceIndex(FRHIBuffer * InBuffer) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270161"></a>

## ID3D12DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 43 · prototype

```
int64 ID3D12DynamicRHI::RHIGetResourceMemorySize(FRHIBuffer * InBuffer) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270162"></a>

## ID3D12DynamicRHI::RHIIsResourcePlaced

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 44 · prototype

```
bool ID3D12DynamicRHI::RHIIsResourcePlaced(FRHIBuffer * InBuffer) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270163"></a>

## ID3D12DynamicRHI::RHIGetResource

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 45 · prototype

```
ID3D12Resource * ID3D12DynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270164"></a>

## ID3D12DynamicRHI::RHIGetResourceDeviceIndex

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 46 · prototype

```
uint32 ID3D12DynamicRHI::RHIGetResourceDeviceIndex(FRHITexture * InTexture) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270165"></a>

## ID3D12DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 47 · prototype

```
int64 ID3D12DynamicRHI::RHIGetResourceMemorySize(FRHITexture * InTexture) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270166"></a>

## ID3D12DynamicRHI::RHIIsResourcePlaced

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 48 · prototype

```
bool ID3D12DynamicRHI::RHIIsResourcePlaced(FRHITexture * InTexture) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270167"></a>

## ID3D12DynamicRHI::RHIGetRenderTargetView

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 50 · prototype

```
D3D12_CPU_DESCRIPTOR_HANDLE ID3D12DynamicRHI::RHIGetRenderTargetView(FRHITexture * InTexture,int32 InMipIndex=0,int32 InArraySliceIndex=0) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270168"></a>

## ID3D12DynamicRHI::RHIFinishExternalComputeWork

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 52 · prototype

```
void ID3D12DynamicRHI::RHIFinishExternalComputeWork(FRHICommandListBase & ExecutingCmdList,uint32 InDeviceIndex,ID3D12GraphicsCommandList * InCommandList)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270169"></a>

## ID3D12DynamicRHI::RHITransitionResource

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 55 · prototype

```
void ID3D12DynamicRHI::RHITransitionResource(FRHICommandList & RHICmdList,FRHITexture * InTexture,D3D12_RESOURCE_STATES InState,uint32 InSubResource)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270170"></a>

## ID3D12DynamicRHI::RHISignalManualFence

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 57 · prototype

```
void ID3D12DynamicRHI::RHISignalManualFence(FRHICommandList & RHICmdList,ID3D12Fence * Fence,uint64 Value)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270171"></a>

## ID3D12DynamicRHI::RHIWaitManualFence

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 58 · prototype

```
void ID3D12DynamicRHI::RHIWaitManualFence(FRHICommandList & RHICmdList,ID3D12Fence * Fence,uint64 Value,const TSharedPtr<std::atomic<bool>> & bHasSignalled)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270172"></a>

## ID3D12DynamicRHI::RHIVerifyResult

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 60 · prototype

```
void ID3D12DynamicRHI::RHIVerifyResult(ID3D12Device * Device,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,FString Message=FString ()) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270173"></a>

## ID3D12DynamicRHI::RHIRunOnQueue

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 62 · prototype

```
void ID3D12DynamicRHI::RHIRunOnQueue(ED3D12RHIRunOnQueueType QueueType,TFunction<void (ID3D12CommandQueue *)> && CodeToRun,bool bWaitForSubmission)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270174"></a>

## ID3D12DynamicRHI::RHIFlushResourceBarriers

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 64 · prototype

```
void ID3D12DynamicRHI::RHIFlushResourceBarriers(FRHICommandListBase & RHICmdList,uint32 InGPUIndex)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270175"></a>

## ID3D12DynamicRHI::RHIUpdateResourceResidency

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 65 · prototype

```
void ID3D12DynamicRHI::RHIUpdateResourceResidency(FRHICommandListBase & RHICmdList,uint32 InGPUIndex,FRHIResource * InResource)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270176"></a>

## ID3D12DynamicRHI::RHIGetSingletonViewport

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 68 · prototype

```
FRHIViewport * ID3D12DynamicRHI::RHIGetSingletonViewport() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1270177"></a>

## IsRHID3D12

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 71 · function

```
bool IsRHID3D12()
```

AST · строки 71–74

```
73 Возвращает GDynamicRHI != nullptr && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D12
```

<a id="sym-1270178"></a>

## GetID3D12DynamicRHI

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 76 · function

```
ID3D12DynamicRHI * GetID3D12DynamicRHI()
```

AST · строки 76–80

```
78 Вызывает check(GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D12)
79 Возвращает GetDynamicRHI<ID3D12DynamicRHI>()
```

<a id="sym-1270179"></a>

## GetID3D12PlatformDynamicRHI

Source/Runtime/D3D12RHI/Public/ID3D12DynamicRHI.h, строка 87 · function

```
ID3D12PlatformDynamicRHI * GetID3D12PlatformDynamicRHI()
```

AST · строки 87–91

```
89 Вызывает check(GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D12)
90 Возвращает GetDynamicRHI<ID3D12PlatformDynamicRHI>()
```

<a id="sym-1270180"></a>

## UE::Dataflow::RegisterAnyTypes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyType.cpp, строка 11 · function

```
void UE::Dataflow::RegisterAnyTypes()
```

AST · строки 11–46

```
13 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowAnyType)
14 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowAllTypes)
15 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowArrayTypes)
16 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowUStructTypes)
17 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowNumericTypes)
18 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowVectorTypes)
19 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowStringTypes)
20 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowBoolTypes)
21 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowTransformTypes)
22 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowStringConvertibleTypes)
23 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowUObjectConvertibleTypes)
24 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowSelectionTypes)
25 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowRotationTypes)
26 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowMeshSelectionTypes)
29 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowVectorArrayTypes)
30 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowNumericArrayTypes)
31 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowStringArrayTypes)
32 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowBoolArrayTypes)
33 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowTransformArrayTypes)
35 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowNumericTypes, FDataflowNumericTypes, FConvertNumericTypesDataflowNode)
36 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowVectorTypes, FDataflowVectorTypes, FConvertVectorTypesDataflowNode)
37 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowStringTypes, FDataflowStringTypes, FConvertStringTypesDataflowNode)
38 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowBoolTypes, FDataflowBoolTypes, FConvertBoolTypesDataflowNode)
39 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowTransformTypes, FDataflowTransformTypes, FConvertTransformTypesDataflowNode)
40 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowRotationTypes, FDataflowRotationTypes, FConvertRotationDataflowNode)
41 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowVectorArrayTypes, FDataflowVectorArrayTypes, FConvertVectorArrayTypesDataflowNode)
42 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowNumericArrayTypes, FDataflowNumericArrayTypes, FConvertNumericArrayTypesDataflowNode)
43 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowStringArrayTypes, FDataflowStringArrayTypes, FConvertStringArrayTypesDataflowNode)
44 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowBoolArrayTypes, FDataflowBoolArrayTypes, FConvertBoolArrayTypesDataflowNode)
45 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowTransformArrayTypes, FDataflowTransformArrayTypes, FConvertTransformArrayTypesDataflowNode)
```

<a id="sym-1270181"></a>

## UE::Dataflow::AreTypesCompatible

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyType.cpp, строка 48 · function

```
bool UE::Dataflow::AreTypesCompatible(FName TypeA,FName TypeB)
```

Возвращает результат FAnyTypesRegistry::AreTypesCompatibleStatic с аргументами TypeA, TypeB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FAnyTypesRegistry::AreTypesCompatibleStatic(TypeA, TypeB)
```

<a id="sym-1270182"></a>

## UE::Dataflow::FAnyTypesRegistry::AreTypesCompatibleStatic

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 7 · function

```
bool UE::Dataflow::FAnyTypesRegistry::AreTypesCompatibleStatic(FName TypeA,FName TypeB)
```

AST · строки 7–10

```
9 Возвращает GetInstance().AreTypesCompatible(TypeA, TypeB)
```

<a id="sym-1270183"></a>

## UE::Dataflow::FAnyTypesRegistry::GetStorageTypeStatic

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 12 · function

```
FName UE::Dataflow::FAnyTypesRegistry::GetStorageTypeStatic(FName Type)
```

AST · строки 12–15

```
14 Возвращает GetInstance().GetStorageType(Type)
```

<a id="sym-1270184"></a>

## UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeTypeStatic

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 17 · function

```
void UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeTypeStatic(FName FromType,FName ToType,FName AutoConvertNode,FTypeFilterFunction TypeFilterFunction)
```

AST · строки 17–20

```
19 Вызывает GetInstance().RegisterAutoConvertNodeType(FromType, ToType, AutoConvertNode, TypeFilterFunction)
```

<a id="sym-1270185"></a>

## UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeTypeStatic

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 22 · function

```
FName UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeTypeStatic(FName FromType,FName ToType)
```

AST · строки 22–25

```
24 Возвращает GetInstance().GetAutoConvertNodeType(FromType, ToType)
```

<a id="sym-1270186"></a>

## UE::Dataflow::FAnyTypesRegistry::IsAnyTypeStatic

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 27 · function

```
bool UE::Dataflow::FAnyTypesRegistry::IsAnyTypeStatic(FName Type)
```

AST · строки 27–30

```
29 Возвращает GetInstance().IsAnyType(Type)
```

<a id="sym-1270187"></a>

## UE::Dataflow::FAnyTypesRegistry::GetInstance

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 32 · function

```
FAnyTypesRegistry & UE::Dataflow::FAnyTypesRegistry::GetInstance()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static FAnyTypesRegistry Instance;
35 Возвращает Instance
```

<a id="sym-1270188"></a>

## UE::Dataflow::FAnyTypesRegistry::AreTypesCompatible

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 38 · function

```
bool UE::Dataflow::FAnyTypesRegistry::AreTypesCompatible(FName TypeA,FName TypeB) const
```

AST · строки 38–59

```
40 Если (TypeA == TypeB)
42   Возвращает true
44 Если (const FTypeInfo* TypeInfoA = TypeInfosByName.Find(TypeA))
46   Если (TypeInfoA->SupportTypeFunction && (*TypeInfoA->SupportTypeFunction)(TypeB))
48     Возвращает true
51 Если (const FTypeInfo* TypeInfoB = TypeInfosByName.Find(TypeB))
53   Если (TypeInfoB->SupportTypeFunction && (*TypeInfoB->SupportTypeFunction)(TypeA))
55     Возвращает true
58 Возвращает false
```

<a id="sym-1270189"></a>

## UE::Dataflow::FAnyTypesRegistry::GetStorageType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 61 · function

```
FName UE::Dataflow::FAnyTypesRegistry::GetStorageType(FName Type) const
```

AST · строки 61–68

```
63 Если (const FTypeInfo* TypeInfo = TypeInfosByName.Find(Type))
65   Возвращает TypeInfo->StorageType
67 Возвращает NAME_None
```

<a id="sym-1270190"></a>

## UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 70 · function

```
void UE::Dataflow::FAnyTypesRegistry::RegisterAutoConvertNodeType(FName FromType,FName ToType,FName AutoConvertNode,FTypeFilterFunction TypeFilterFunction)
```

Передаёт управление AutoConvertNodes.Add с аргументами  FAutoConvertNodeInfo { .FromType = FromType, .ToType = ToType, .AutoConvertNode = AutoConvertNode, .TypeFilterFunction = TypeFilterFunction, }. Сам вызов записан как отдельная инструкция.

AST · строки 70–80

```
72 Вызывает AutoConvertNodes.Add( FAutoConvertNodeInfo { .FromType = FromType, .ToType = ToType, .AutoConvertNode = AutoConvertNode, .TypeFilterFunction = TypeFilterFunction, })
```

<a id="sym-1270191"></a>

## UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 82 · function

```
FName UE::Dataflow::FAnyTypesRegistry::GetAutoConvertNodeType(FName FromType,FName ToType) const
```

AST · строки 82–96

```
85 Перебор — for (const FAutoConvertNodeInfo& Info : AutoConvertNodes)
87   Если (!Info.TypeFilterFunction.IsSet() || Info.TypeFilterFunction(FromType, ToType))
89     Если (AreTypesCompatible(FromType, Info.FromType) && AreTypesCompatible(ToType, Info.ToType))
91       Возвращает Info.AutoConvertNode
95 Возвращает NAME_None
```

<a id="sym-1270192"></a>

## UE::Dataflow::FAnyTypesRegistry::IsAnyType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowAnyTypeRegistry.cpp, строка 98 · function

```
bool UE::Dataflow::FAnyTypesRegistry::IsAnyType(FName Type) const
```

Возвращает результат TypeInfosByName.Contains с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TypeInfosByName.Contains(Type)
```

<a id="sym-1270193"></a>

## UE::Dataflow::FCategoryRegistry::Get

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCategoryRegistry.cpp, строка 8 · function

```
FCategoryRegistry & UE::Dataflow::FCategoryRegistry::Get()
```

Границы Ctags · строки 8–11

```
10 Возвращает TLazySingleton<FCategoryRegistry>::Get()
```

<a id="sym-1270194"></a>

## UE::Dataflow::FCategoryRegistry::TearDown

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCategoryRegistry.cpp, строка 13 · function

```
void UE::Dataflow::FCategoryRegistry::TearDown()
```

AST · строки 13–16

```
15 Возвращает TLazySingleton<FCategoryRegistry>::TearDown()
```

<a id="sym-1270195"></a>

## UE::Dataflow::FCategoryRegistry::RegisterCategoryForAssetType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCategoryRegistry.cpp, строка 18 · function

```
void UE::Dataflow::FCategoryRegistry::RegisterCategoryForAssetType(const FCategoryName Category,const FAssetType AssetType)
```

AST · строки 18–21

```
20 Вызывает AssetTypesByCategory.FindOrAdd(Category).AddUnique(AssetType)
```

<a id="sym-1270196"></a>

## UE::Dataflow::FCategoryRegistry::IsCategoryForAssetType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCategoryRegistry.cpp, строка 23 · function

```
bool UE::Dataflow::FCategoryRegistry::IsCategoryForAssetType(const FCategoryName Category,const FAssetType AssetType) const
```

AST · строки 23–31

```
25 Если (const TArray<FAssetType>* AssetTypes = AssetTypesByCategory.Find(Category))
27   Возвращает AssetTypes->Contains(AssetType)
30 Возвращает true
```

<a id="sym-1270197"></a>

## UE::Dataflow::FCompiledGraph::FCompiledGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 7 · function

```
UE::Dataflow::FCompiledGraph::FCompiledGraph(TSharedRef<const FGraph> InSourceGraph)
```

AST · строки 7–9

```
8 Инициализирует — : SourceGraph(InSourceGraph)
9 Пустое тело функции.
```

<a id="sym-1270198"></a>

## UE::Dataflow::FCompiledGraph::GetSourceGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 11 · function

```
TSharedRef<const FGraph> UE::Dataflow::FCompiledGraph::GetSourceGraph() const
```

AST · строки 11–14

```
13 Возвращает SourceGraph
```

<a id="sym-1270199"></a>

## UE::Dataflow::FCompiledGraph::StartTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 16 · function

```
int32 UE::Dataflow::FCompiledGraph::StartTask()
```

AST · строки 16–19

```
18 Возвращает Tasks.Emplace(FTask{ .CommandIndex = Commands.Num() })
```

<a id="sym-1270200"></a>

## UE::Dataflow::FCompiledGraph::AddNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 21 · function

```
void UE::Dataflow::FCompiledGraph::AddNode(FGuid NodeId,TConstArrayView<FGuid> UpstreamNodeIds,bool bIsTerminal)
```

AST · строки 21–59

```
23 Если (ensure(Tasks.Num() > 0))
25   Вызывает ensure(!NodeIdToIndex.Contains(NodeId))
26   Объявляет — const int32 CurrentTaskIndex = Tasks.Num() - 1;
27   Операция — Tasks[CurrentTaskIndex].NumCommands++
31   Объявляет — const int32 UpstreamEdgeStart = UpstreamEdgesFlat.Num();
32   Объявляет — int32 UpstreamEdgeCount = 0;
33   Перебор — for (const FGuid& UpstreamNodeId : UpstreamNodeIds)
35     Если (const int32* UpstreamIndex = NodeIdToIndex.Find(UpstreamNodeId))
37       Вызывает UpstreamEdgesFlat.Add(*UpstreamIndex)
38       Операция — ++UpstreamEdgeCount
40     Иначе
42       Вызывает ensureMsgf(false, TEXT("FCompiledGraph::AddNode: upstream node not yet in graph (topological order violated?)"))
46   Объявляет — const int32 NodeIndex = Nodes.Emplace(FNode{ .NodeId = NodeId, .TaskIndex = CurrentTaskIndex, .UpstreamEdgeStart = UpstreamEdgeStart, .UpstreamEdgeCount = UpstreamEdgeCount, });
52   Вызывает NodeIdToIndex.Add(NodeId, NodeIndex)
53   Если (bIsTerminal)
55     Вызывает TerminalNodeIndices.Add(NodeIndex)
57   Вызывает Commands.Emplace(FCommand{ .Type = ECommandType::AddNode, .Parameter = NodeIndex })
```

<a id="sym-1270201"></a>

## UE::Dataflow::FCompiledGraph::AddDependency

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 60 · function

```
void UE::Dataflow::FCompiledGraph::AddDependency(int32 TaskId)
```

AST · строки 60–68

```
62 Если (ensure(Tasks.Num() > 0) && ensure(Tasks.IsValidIndex(TaskId)))
64   Объявляет — const int32 CurrentTaskIndex = Tasks.Num() - 1;
65   Операция — Tasks[CurrentTaskIndex].NumCommands++
66   Вызывает Commands.Emplace(FCommand{ .Type = ECommandType::AddDependency, .Parameter = TaskId })
```

<a id="sym-1270202"></a>

## UE::Dataflow::FCompiledGraph::EndTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 70 · function

```
void UE::Dataflow::FCompiledGraph::EndTask()
```

AST · строки 70–78

```
72 Объявляет — const int32 CurrentTaskIndex = Tasks.Num() - 1;
73 Если (ensure(Tasks.IsValidIndex(CurrentTaskIndex)))
75   Операция — Tasks[CurrentTaskIndex].NumCommands++
76   Вызывает Commands.Emplace(FCommand{ .Type = ECommandType::AddDependency, .Parameter = CurrentTaskIndex })
```

<a id="sym-1270203"></a>

## UE::Dataflow::FCompiledGraph::GetNumNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 80 · function

```
int32 UE::Dataflow::FCompiledGraph::GetNumNodes() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Nodes.Num()
```

<a id="sym-1270204"></a>

## UE::Dataflow::FCompiledGraph::GetNextNodeId

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 85 · function

```
FGuid UE::Dataflow::FCompiledGraph::GetNextNodeId(int32 NodeIndex) const
```

AST · строки 85–96

```
87 Если (NodeIndex >= INDEX_NONE)
89   Объявляет — const int32 NextNodeIndex = NodeIndex + 1;
90   Если (Nodes.IsValidIndex(NextNodeIndex))
92     Возвращает Nodes[NextNodeIndex].NodeId
95 Возвращает FGuid()
```

<a id="sym-1270205"></a>

## UE::Dataflow::FCompiledGraph::FindNodeIndex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 98 · function

```
int32 UE::Dataflow::FCompiledGraph::FindNodeIndex(const FGuid & NodeId) const
```

AST · строки 98–102

```
100 Объявляет — const int32* FoundIndex = NodeIdToIndex.Find(NodeId);
101 Возвращает FoundIndex ? *FoundIndex : INDEX_NONE
```

<a id="sym-1270206"></a>

## UE::Dataflow::FCompiledGraph::GetNodeId

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 104 · function

```
FGuid UE::Dataflow::FCompiledGraph::GetNodeId(int32 NodeIndex) const
```

AST · строки 104–107

```
106 Возвращает Nodes.IsValidIndex(NodeIndex) ? Nodes[NodeIndex].NodeId : FGuid()
```

<a id="sym-1270207"></a>

## UE::Dataflow::FCompiledGraph::GetUpstreamNodeIndices

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 109 · function

```
TConstArrayView<int32> UE::Dataflow::FCompiledGraph::GetUpstreamNodeIndices(int32 NodeIndex) const
```

AST · строки 109–117

```
111 Если (!Nodes.IsValidIndex(NodeIndex))
113   Возвращает {}
115 Объявляет — const FNode& Node = Nodes[NodeIndex];
116 Возвращает MakeArrayView(UpstreamEdgesFlat.GetData() + Node.UpstreamEdgeStart, Node.UpstreamEdgeCount)
```

<a id="sym-1270208"></a>

## UE::Dataflow::FCompiledGraph::GetTerminalNodeIndices

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 119 · function

```
TConstArrayView<int32> UE::Dataflow::FCompiledGraph::GetTerminalNodeIndices() const
```

AST · строки 119–122

```
121 Возвращает TerminalNodeIndices
```

<a id="sym-1270209"></a>

## UE::Dataflow::FCompiledGraph::GetNumTasks

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 124 · function

```
int32 UE::Dataflow::FCompiledGraph::GetNumTasks() const
```

Возвращает результат Tasks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Tasks.Num()
```

<a id="sym-1270210"></a>

## UE::Dataflow::FCompiledGraph::GetTasksNodesAndDependencies

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCompiledGraph.cpp, строка 129 · function

```
void UE::Dataflow::FCompiledGraph::GetTasksNodesAndDependencies(int32 TaskId,TArray<FGuid> & OutNodeIds,TArray<int32> & OutParentTaskIds) const
```

AST · строки 129–155

```
131 Вызывает OutNodeIds.Reset()
132 Вызывает OutParentTaskIds.Reset()
133 Если (Tasks.IsValidIndex(TaskId))
135   Цикл — for (int32 Offset = 0; Offset < Tasks[TaskId].NumCommands; ++Offset)
137     Объявляет — const int32 CommandIndex = Tasks[TaskId].CommandIndex + Offset;
138     Если (Commands.IsValidIndex(CommandIndex))
140       Если (Commands[CommandIndex].Type == ECommandType::AddNode)
142         Объявляет — const int32 NodeIndex = Commands[CommandIndex].Parameter;
143         Если (Nodes.IsValidIndex(NodeIndex))
145           Вызывает OutNodeIds.Add(Nodes[NodeIndex].NodeId)
148       Если (Commands[CommandIndex].Type == ECommandType::AddDependency)
150         Вызывает OutParentTaskIds.Add(Commands[CommandIndex].Parameter)
```

<a id="sym-1270211"></a>

## FDataflowConnection::FDataflowConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 14 · function

```
FDataflowConnection::FDataflowConnection(UE::Dataflow::FPin::EDirection InDirection,const UE::Dataflow::FConnectionParameters & Params)
```

AST · строки 14–28

```
15 Инициализирует — : OwningNode(Params.Owner) , Property(Params.Property) , Guid(Params.Guid) , Offset(Params.Offset) , Direction(InDirection) , OriginalType(Params.Type) , Name(Params.Name)
23 Вызывает ensure(!OriginalType.ToString().Contains(TEXT(" ")))
24 Вызывает ensure(!Type.ToString().Contains(TEXT(" ")))
25 Вызывает SetTypeInternal(Params.Type)
26 Вызывает InitFromType()
```

<a id="sym-1270212"></a>

## FDataflowConnection::InitFromType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 30 · function

```
void FDataflowConnection::InitFromType()
```

AST · строки 30–48

```
32 Записывает в bIsAnyType значение FDataflowConnection::IsAnyType(Type)
33 Записывает в bHasConcreteType значение !bIsAnyType
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (Property && Property->GetClass()->IsChildOf(FStructProperty::StaticClass()))
37     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
39       Объявляет — const bool bInheritsFromAnyType = StructProperty->Struct->IsChildOf<FDataflowAnyType>();
40       Вызывает ensure(bIsAnyType == bInheritsFromAnyType)
43   Иначе
45     Вызывает ensure(bIsAnyType == false)
```

<a id="sym-1270213"></a>

## FDataflowConnection::GetTypeNameFromProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 50 · function

```
FName FDataflowConnection::GetTypeNameFromProperty(const FProperty * Property)
```

AST · строки 50–60

```
52 Если (Property)
54   Объявляет — FString ExtendedType;
55   Объявляет — const FString CPPType = Property->GetCPPType(&ExtendedType);
56   Вызывает ExtendedType.RemoveSpacesInline()
57   Возвращает FName(CPPType + ExtendedType)
59 Возвращает NAME_None
```

<a id="sym-1270214"></a>

## FDataflowConnection::IsOwningNodeEnabled

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 63 · function

```
bool FDataflowConnection::IsOwningNodeEnabled() const
```

AST · строки 63–66

```
65 Возвращает (OwningNode && OwningNode->IsActive())
```

<a id="sym-1270215"></a>

## FDataflowConnection::GetOwningNodeGuid

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 68 · function

```
FGuid FDataflowConnection::GetOwningNodeGuid() const
```

AST · строки 68–71

```
70 Возвращает OwningNode ? OwningNode->GetGuid() : FGuid()
```

<a id="sym-1270216"></a>

## FDataflowConnection::GetOwningNodeTimestamp

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 73 · function

```
UE::Dataflow::FTimestamp FDataflowConnection::GetOwningNodeTimestamp() const
```

AST · строки 73–76

```
75 Возвращает OwningNode ? OwningNode->GetTimestamp() : UE::Dataflow::FTimestamp::Invalid
```

<a id="sym-1270217"></a>

## FDataflowConnection::GetOwningNodeValueHash

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 78 · function

```
uint32 FDataflowConnection::GetOwningNodeValueHash() const
```

AST · строки 78–81

```
80 Возвращает OwningNode ? OwningNode->GetValueHash() : 0
```

<a id="sym-1270218"></a>

## FDataflowConnection::IsAnyType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 83 · function

```
bool FDataflowConnection::IsAnyType(const FName & InType)
```

Возвращает результат UE::Dataflow::FAnyTypesRegistry::IsAnyTypeStatic с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает UE::Dataflow::FAnyTypesRegistry::IsAnyTypeStatic(InType)
```

<a id="sym-1270219"></a>

## FDataflowConnection::SetTypeInternal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 88 · function

```
void FDataflowConnection::SetTypeInternal(FName NewType)
```

AST · строки 88–104

```
90 Если (Type != NewType)
92   Объявляет — FString TypeAsString{ NewType.ToString() };
93   Если (TypeAsString.Contains(TEXT(" ")))
95     Вызывает TypeAsString.RemoveSpacesInline()
96     Записывает в Type значение FName(TypeAsString)
98   Иначе
100     Записывает в Type значение NewType
103 Вызывает ensure(!Type.ToString().Contains(TEXT(" ")))
```

<a id="sym-1270220"></a>

## FDataflowConnection::SetAsAnyType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 106 · function

```
void FDataflowConnection::SetAsAnyType(bool bAnyType,const FName & ConcreteType)
```

AST · строки 106–114

```
108 Записывает в bIsAnyType значение bAnyType
109 Если (bIsAnyType)
111   Вызывает SetTypeInternal(ConcreteType)
112   Записывает в bHasConcreteType значение !IsAnyType(ConcreteType)
```

<a id="sym-1270221"></a>

## FDataflowConnection::SupportsType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 116 · function

```
bool FDataflowConnection::SupportsType(FName InType) const
```

AST · строки 116–130

```
119 Если (IsAnyType(InType))
121   Возвращает false
124 Если (bIsAnyType)
126   Возвращает TypePolicy ? TypePolicy->SupportsType(InType) : true
129 Возвращает (InType == GetType())
```

<a id="sym-1270222"></a>

## FDataflowConnection::GetSupportedTypes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 132 · function

```
void FDataflowConnection::GetSupportedTypes(TArray<FName> & OutSupportedTypes) const
```

AST · строки 132–138

```
134 Если (bIsAnyType && TypePolicy)
136   Вызывает TypePolicy->GetSupportedTypes(OutSupportedTypes)
```

<a id="sym-1270223"></a>

## FDataflowConnection::ForceTypeDependencyGroup

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 140 · function

```
void FDataflowConnection::ForceTypeDependencyGroup(FName InTypeDependencyGroup)
```

AST · строки 140–146

```
142 Если (IsAnyType())
144   Записывает в TypeDependencyGroup значение InTypeDependencyGroup
```

<a id="sym-1270224"></a>

## FDataflowConnection::SetTypeDependencyGroup

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 148 · function

```
FDataflowConnection & FDataflowConnection::SetTypeDependencyGroup(FName DependencyGroupName)
```

Границы Ctags · строки 148–155

```
150 Если (IsAnyType() && !HasConcreteType())
152   Записывает в TypeDependencyGroup значение DependencyGroupName
154 Возвращает *this
```

<a id="sym-1270225"></a>

## FDataflowConnection::IsExtendedType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 157 · function

```
bool FDataflowConnection::IsExtendedType(FName InType) const
```

AST · строки 157–160

```
159 Возвращает (InType.ToString().StartsWith(Type.ToString() + "<"))
```

<a id="sym-1270226"></a>

## FDataflowConnection::IsSafeToTryChangingType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 162 · function

```
bool FDataflowConnection::IsSafeToTryChangingType() const
```

AST · строки 162–181

```
164 Если (!IsAnyType())
166   Возвращает false
168 Если (bLockType)
170   Возвращает false
172 Если (IsConnected())
174   Возвращает false
176 Если (IsAnytypeDependencyConnected())
178   Возвращает false
180 Возвращает true
```

<a id="sym-1270227"></a>

## FDataflowConnection::ResetToOriginalType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 183 · function

```
bool FDataflowConnection::ResetToOriginalType()
```

AST · строки 183–199

```
185 Если (!IsAnyType())
188   Возвращает true
191 Если (IsSafeToTryChangingType())
193   Вызывает SetTypeInternal(OriginalType)
194   Записывает в bHasConcreteType значение false
195   Возвращает true
198 Возвращает false
```

<a id="sym-1270228"></a>

## FDataflowConnection::Rename

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 201 · function

```
void FDataflowConnection::Rename(FName NewName)
```

Выполняет присваивание Name из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в Name значение NewName
```

<a id="sym-1270229"></a>

## FDataflowConnection::IsAnytypeDependencyConnected

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 206 · function

```
bool FDataflowConnection::IsAnytypeDependencyConnected() const
```

AST · строки 206–213

```
208 Если (OwningNode && !TypeDependencyGroup.IsNone())
210   Возвращает OwningNode->IsAnytypeDependencyConnected(TypeDependencyGroup)
212 Возвращает false
```

<a id="sym-1270230"></a>

## FDataflowConnection::SetConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 215 · function

```
bool FDataflowConnection::SetConcreteType(FName InType)
```

AST · строки 215–240

```
218 Если (Type != InType)
221   Объявляет — const bool bExtendedType = IsExtendedType(InType);
222   Если (bExtendedType)
224     Вызывает SetTypeInternal(InType)
225     Записывает в bHasConcreteType значение true
226     Возвращает true
229   Если (ensure(IsSafeToTryChangingType()))
231     Если (ensure(SupportsType(InType)))
233       Вызывает SetTypeInternal(InType)
234       Записывает в bHasConcreteType значение true
235       Возвращает true
239 Возвращает false
```

<a id="sym-1270231"></a>

## FDataflowConnection::SetTypePolicy

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 242 · function

```
void FDataflowConnection::SetTypePolicy(IDataflowTypePolicy * InTypePolicy)
```

AST · строки 242–249

```
245 Если (ensure(TypePolicy == nullptr))
247   Записывает в TypePolicy значение InTypePolicy
```

<a id="sym-1270232"></a>

## FDataflowConnection::ForceSimpleType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 251 · function

```
void FDataflowConnection::ForceSimpleType(FName InType)
```

AST · строки 251–256

```
253 Вызывает check(Type.ToString().StartsWith(InType.ToString()))
254 Вызывает SetTypeInternal(InType)
255 Записывает в bHasConcreteType значение true
```

<a id="sym-1270233"></a>

## FDataflowConnection::FixAndPropagateType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 258 · function

```
void FDataflowConnection::FixAndPropagateType()
```

AST · строки 258–263

```
260 Вызывает check(Property)
261 Объявляет — const FName FixedType = GetTypeNameFromProperty(Property);
262 Вызывает FixAndPropagateType(FixedType)
```

<a id="sym-1270234"></a>

## FDataflowConnection::GetPropertyTooltip

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 265 · function

```
FString FDataflowConnection::GetPropertyTooltip() const
```

AST · строки 265–273

```
267 Ветка препроцессора — #if WITH_EDITORONLY_DATA
268   Вызывает check(Property)
269   Возвращает Property->GetToolTipText().ToString()
270   Ветка препроцессора — #else
271     Возвращает {}
```

<a id="sym-1270235"></a>

## FDataflowConnection::GetPropertyTypeNameTooltip

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConnection.cpp, строка 275 · function

```
FString FDataflowConnection::GetPropertyTypeNameTooltip() const
```

AST · строки 275–301

```
277 Ветка препроцессора — #if WITH_EDITORONLY_DATA
278   Объявляет — FString TypeNameStr = Type.ToString();
279   Если (bIsAnyType && ensure(Property))
281     Если (!HasConcreteType())
283       Записывает в TypeNameStr значение TEXT("Wildcard")
285     Если (Property->GetClass()->IsChildOf(FStructProperty::StaticClass()))
287       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
289         Если (StructProperty->Struct && StructProperty->Struct->IsChildOf<FDataflowAnyType>())
291           Обновляет TypeNameStr операцией += с TEXT("\n")
292           Обновляет TypeNameStr операцией += с StructProperty->Struct->GetToolTipText().ToString()
297   Возвращает TypeNameStr
298   Ветка препроцессора — #else
299     Возвращает {}
```

<a id="sym-1270236"></a>

## UE::Dataflow::FContextAssetStore::AddAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 12 · function

```
UObject * UE::Dataflow::FContextAssetStore::AddAsset(const FString & PersistentAssetPath,const UClass * AssetClass)
```

AST · строки 12–32

```
14 Если (AssetClass)
16   Объявляет — FStaticConstructObjectParameters Params(AssetClass);
17   Записывает в Params.Outer значение GetTransientPackage()
18   Записывает в Params.SetFlags значение RF_Public
19   Если (TObjectPtr<UObject> NewObject = StaticConstructObject_Internal(Params))
21     Вызывает AssetData.Emplace( FAssetData { .PersistentPath = PersistentAssetPath, .TransientPath = NewObject->GetPathName(), .TransientAsset = NewObject })
28     Возвращает NewObject
31 Возвращает nullptr
```

<a id="sym-1270237"></a>

## UE::Dataflow::FContextAssetStore::CommitAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 34 · function

```
UObject * UE::Dataflow::FContextAssetStore::CommitAsset(const FString & TransientAssetPath)
```

AST · строки 34–41

```
36 Если (const FAssetData* FoundAssetData = FindByTransientPath(TransientAssetPath))
38   Возвращает CommitAsset(*FoundAssetData)
40 Возвращает nullptr
```

<a id="sym-1270238"></a>

## UE::Dataflow::FContextAssetStore::CommitAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 43 · function

```
UObject * UE::Dataflow::FContextAssetStore::CommitAsset(const UObject * TransientAsset)
```

AST · строки 43–50

```
45 Если (const FAssetData* FoundAssetData = FindByTransientAsset(TransientAsset))
47   Возвращает CommitAsset(*FoundAssetData)
49 Возвращает nullptr
```

<a id="sym-1270239"></a>

## UE::Dataflow::FContextAssetStore::CommitAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 52 · function

```
UObject * UE::Dataflow::FContextAssetStore::CommitAsset(const FAssetData & InAssetData)
```

AST · строки 52–77

```
54 Если (InAssetData.TransientAsset)
56   Объявляет — FString UniqueAssetPath{ InAssetData.PersistentPath };
59   Если (FindPackage(nullptr, *UniqueAssetPath))
61     Записывает в UniqueAssetPath значение MakeUniqueObjectName(nullptr, UPackage::StaticClass(), FName(UniqueAssetPath)).ToString()
64   Если (UPackage* const NewAssetPackage = CreatePackage(*UniqueAssetPath))
66     Объявляет — const FString AssetName = FPaths::GetBaseFilename(UniqueAssetPath);
67     Если (UObject* const ObjectToCommit = DuplicateObject_Internal(InAssetData.TransientAsset->GetClass(), InAssetData.TransientAsset, NewAssetPackage, FName(AssetName)))
69       Вызывает ObjectToCommit->SetFlags(RF_Standalone)
70       Вызывает ObjectToCommit->MarkPackageDirty()
71       Вызывает FAssetRegistryModule::AssetCreated(ObjectToCommit)
72       Возвращает ObjectToCommit
76 Возвращает nullptr
```

<a id="sym-1270240"></a>

## UE::Dataflow::FContextAssetStore::ClearAssets

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 79 · function

```
void UE::Dataflow::FContextAssetStore::ClearAssets()
```

Передаёт управление AssetData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает AssetData.Empty()
```

<a id="sym-1270241"></a>

## UE::Dataflow::FContextAssetStore::FindByTransientPath

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 84 · function

```
const FContextAssetStore::FAssetData * UE::Dataflow::FContextAssetStore::FindByTransientPath(const FString & TransientAssetPath) const
```

AST · строки 84–90

```
86 Возвращает AssetData.FindByPredicate([&TransientAssetPath](const FAssetData& Data) { return (Data.TransientPath == TransientAssetPath); })
```

<a id="sym-1270242"></a>

## UE::Dataflow::FContextAssetStore::FindByTransientPath::__anon123c53510102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 87 · function

```
UE::Dataflow::FContextAssetStore::FindByTransientPath::__anon123c53510102(const FAssetData& Data)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [&TransientAssetPath]
88 Возвращает (Data.TransientPath == TransientAssetPath)
```

<a id="sym-1270243"></a>

## UE::Dataflow::FContextAssetStore::FindByTransientAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 92 · function

```
const FContextAssetStore::FAssetData * UE::Dataflow::FContextAssetStore::FindByTransientAsset(const UObject * TransientAsset) const
```

AST · строки 92–98

```
94 Возвращает AssetData.FindByPredicate([&TransientAsset](const FAssetData& Data) { return (Data.TransientAsset == TransientAsset); })
```

<a id="sym-1270244"></a>

## UE::Dataflow::FContextAssetStore::FindByTransientAsset::__anon123c53510202

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 95 · function

```
UE::Dataflow::FContextAssetStore::FindByTransientAsset::__anon123c53510202(const FAssetData& Data)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [&TransientAsset]
96 Возвращает (Data.TransientAsset == TransientAsset)
```

<a id="sym-1270245"></a>

## UE::Dataflow::FContextAssetStore::AddReferencedObjects

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextAssetStore.cpp, строка 100 · function

```
void UE::Dataflow::FContextAssetStore::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 100–106

```
102 Перебор — for (FAssetData& Data : AssetData)
104   Вызывает Collector.AddReferencedObject(Data.TransientAsset)
```

<a id="sym-1270246"></a>

## UE::Dataflow::FContextCacheElementReference::GetUntypedData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 10 · function

```
const void * UE::Dataflow::FContextCacheElementReference::GetUntypedData(const IContextCacheStore & Context,const FProperty * InProperty) const
```

AST · строки 10–17

```
12 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
14   Возвращает (*Cache)->GetUntypedData(Context, InProperty)
16 Возвращает nullptr
```

<a id="sym-1270247"></a>

## UE::Dataflow::FContextCacheElementReference::IsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 19 · function

```
bool UE::Dataflow::FContextCacheElementReference::IsArray(const IContextCacheStore & Context) const
```

AST · строки 19–26

```
21 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
23   Возвращает (*Cache)->IsArray(Context)
25 Возвращает false
```

<a id="sym-1270248"></a>

## UE::Dataflow::FContextCacheElementReference::GetNumArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 28 · function

```
int32 UE::Dataflow::FContextCacheElementReference::GetNumArrayElements(const IContextCacheStore & Context) const
```

AST · строки 28–35

```
30 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
32   Возвращает (*Cache)->GetNumArrayElements(Context)
34 Возвращает 0
```

<a id="sym-1270249"></a>

## UE::Dataflow::FContextCacheElementReference::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 37 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 37–44

```
39 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
41   Возвращает (*Cache)->CreateFromArrayElement(Context, Index, InProperty, InNodeGuid, InNodeHash, InTimestamp)
43 Возвращает {}
```

<a id="sym-1270250"></a>

## UE::Dataflow::FContextCacheElementReference::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 46 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 46–53

```
48 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
50   Возвращает (*Cache)->CreateArrayFromElement(Context, InProperty, InNodeGuid, InNodeHash, InTimestamp)
52 Возвращает {}
```

<a id="sym-1270251"></a>

## UE::Dataflow::FContextCacheElementReference::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 55 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 55–62

```
57 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
59   Возвращает (*Cache)->CreateArrayFromElementAndAppend(DereferencedElements, Context, InProperty, InNodeGuid, InNodeHash, InTimestamp)
61 Возвращает {}
```

<a id="sym-1270252"></a>

## UE::Dataflow::FContextCacheElementReference::AppendArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 64 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 64–71

```
66 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
68   Возвращает (*Cache)->AppendArrayElements(DereferencedElements, Context, InProperty, InNodeGuid, InNodeHash, InTimestamp)
70 Возвращает {}
```

<a id="sym-1270253"></a>

## UE::Dataflow::FContextCacheElementReference::GetConstStructView

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 73 · function

```
FConstStructView UE::Dataflow::FContextCacheElementReference::GetConstStructView(const IContextCacheStore & Context) const
```

AST · строки 73–80

```
75 Если (const TUniquePtr<FContextCacheElementBase>* Cache = Context.FindCacheElement(DataKey))
77   Возвращает (*Cache)->GetConstStructView(Context)
79 Возвращает {}
```

<a id="sym-1270254"></a>

## UE::Dataflow::FContextCacheElementReference::Clone

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 82 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementReference::Clone(const IContextCacheStore & Context) const
```

AST · строки 82–92

```
84 Если (const TUniquePtr<FContextCacheElementBase>* ReferencedCacheEntry = Context.FindCacheElement(DataKey))
86   Если (ReferencedCacheEntry && ReferencedCacheEntry->IsValid())
88     Возвращает (*ReferencedCacheEntry)->Clone(Context)
91 Возвращает MakeUnique<FContextCacheElementNull>(GetNodeGuid(), GetProperty(), GetNodeHash(), GetTimestamp())
```

<a id="sym-1270255"></a>

## UE::Dataflow::FContextCacheElementReference::GetReferencedElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 94 · function

```
const FContextCacheElementBase * UE::Dataflow::FContextCacheElementReference::GetReferencedElement(const IContextCacheStore & Context) const
```

AST · строки 94–109

```
96 Если (const TUniquePtr<FContextCacheElementBase>* ReferencedCacheEntry = Context.FindCacheElement(DataKey))
98   Если (ReferencedCacheEntry->IsValid())
100     Если ((*ReferencedCacheEntry)->GetType() == EType::CacheElementReference)
103       Возвращает static_cast<const FContextCacheElementReference*>(ReferencedCacheEntry->Get())->GetReferencedElement(Context)
105     Возвращает ReferencedCacheEntry->Get()
108 Возвращает nullptr
```

<a id="sym-1270256"></a>

## UE::Dataflow::FContextCacheElementNull::GetUntypedData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 113 · function

```
const void * UE::Dataflow::FContextCacheElementNull::GetUntypedData(const IContextCacheStore & Context,const FProperty * PropertyIn) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–116

```
115 Возвращает nullptr
```

<a id="sym-1270257"></a>

## UE::Dataflow::FContextCacheElementNull::IsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 118 · function

```
bool UE::Dataflow::FContextCacheElementNull::IsArray(const IContextCacheStore & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–121

```
120 Возвращает false
```

<a id="sym-1270258"></a>

## UE::Dataflow::FContextCacheElementNull::GetNumArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 123 · function

```
int32 UE::Dataflow::FContextCacheElementNull::GetNumArrayElements(const IContextCacheStore & Context) const
```

AST · строки 123–126

```
125 Возвращает 0
```

<a id="sym-1270259"></a>

## UE::Dataflow::FContextCacheElementNull::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 128 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 128–131

```
130 Возвращает {}
```

<a id="sym-1270260"></a>

## UE::Dataflow::FContextCacheElementNull::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 133 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 133–136

```
135 Возвращает {}
```

<a id="sym-1270261"></a>

## UE::Dataflow::FContextCacheElementNull::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 138 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 138–141

```
140 Возвращает {}
```

<a id="sym-1270262"></a>

## UE::Dataflow::FContextCacheElementNull::AppendArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 143 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 143–146

```
145 Возвращает {}
```

<a id="sym-1270263"></a>

## UE::Dataflow::FContextCacheElementNull::Clone

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 148 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementNull::Clone(const IContextCacheStore & Context) const
```

AST · строки 148–151

```
150 Возвращает MakeUnique<FContextCacheElementNull>(GetNodeGuid(), GetProperty(), GetNodeHash(), GetTimestamp())
```

<a id="sym-1270264"></a>

## UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 155 · function

```
UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct(FGuid InNodeGuid,const FProperty * InProperty,const FConstStructView & StructView,uint32 InNodeHash,FTimestamp Timestamp)
```

AST · строки 155–158

```
156 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStruct, InNodeGuid, InProperty, InNodeHash, Timestamp) , InstancedStruct(StructView)
158 Пустое тело функции.
```

<a id="sym-1270265"></a>

## UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 160 · function

```
UE::Dataflow::FContextCacheElementUStruct::FContextCacheElementUStruct(const FContextCacheElementUStruct & Other)
```

AST · строки 160–163

```
161 Инициализирует — : FContextCacheElementBase(EType::CacheElementUStruct, Other.GetNodeGuid(), Other.GetProperty(), Other.GetNodeHash(), Other.GetTimestamp()) , InstancedStruct(Other.InstancedStruct)
163 Пустое тело функции.
```

<a id="sym-1270266"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetUntypedData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 165 · function

```
const void * UE::Dataflow::FContextCacheElementUStruct::GetUntypedData(const IContextCacheStore &,const FProperty *) const
```

Возвращает результат InstancedStruct.GetMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает InstancedStruct.GetMemory()
```

<a id="sym-1270267"></a>

## UE::Dataflow::FContextCacheElementUStruct::IsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 170 · function

```
bool UE::Dataflow::FContextCacheElementUStruct::IsArray(const IContextCacheStore & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–173

```
172 Возвращает false
```

<a id="sym-1270268"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetNumArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 175 · function

```
int32 UE::Dataflow::FContextCacheElementUStruct::GetNumArrayElements(const IContextCacheStore & Context) const
```

AST · строки 175–178

```
177 Возвращает 0
```

<a id="sym-1270269"></a>

## UE::Dataflow::FContextCacheElementUStruct::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 180 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 180–183

```
182 Возвращает {}
```

<a id="sym-1270270"></a>

## UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 185 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 185–188

```
187 Возвращает MakeUnique<FContextCacheElementUStructArray>(InNodeGuid, InProperty, FConstStructView(InstancedStruct), InNodeHash, InTimestamp)
```

<a id="sym-1270271"></a>

## UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 190 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 190–204

```
192 Объявляет — TArray<FConstStructView> ElementViews{ FConstStructView(InstancedStruct) };
193 Вызывает ElementViews.Reserve(DereferencedElements.Num() + 1)
194 Цикл — for (int32 Index = 0; Index < DereferencedElements.Num(); ++Index)
196   Вызывает check(DereferencedElements[Index])
197   Объявляет — FConstStructView ElemView = DereferencedElements[Index]->GetConstStructView(Context);
198   Если (ElemView.IsValid() && ElemView.GetScriptStruct() == InstancedStruct.GetScriptStruct())
200     Вызывает ElementViews.Add(ElemView)
203 Возвращает MakeUnique<FContextCacheElementUStructArray>(InNodeGuid, InProperty, ElementViews, InNodeHash, InTimestamp)
```

<a id="sym-1270272"></a>

## UE::Dataflow::FContextCacheElementUStruct::AppendArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 206 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 206–209

```
208 Возвращает {}
```

<a id="sym-1270273"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetConstStructView

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 211 · function

```
FConstStructView UE::Dataflow::FContextCacheElementUStruct::GetConstStructView(const IContextCacheStore & Context) const
```

Возвращает результат FConstStructView с аргументами InstancedStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает FConstStructView(InstancedStruct)
```

<a id="sym-1270274"></a>

## UE::Dataflow::FContextCacheElementUStruct::Clone

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 216 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStruct::Clone(const IContextCacheStore & Context) const
```

AST · строки 216–219

```
218 Возвращает MakeUnique<FContextCacheElementUStruct>(*this)
```

<a id="sym-1270275"></a>

## UE::Dataflow::FContextCacheElementUStruct::AddReferencedObjects

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 221 · function

```
void UE::Dataflow::FContextCacheElementUStruct::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление InstancedStruct.AddStructReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает InstancedStruct.AddStructReferencedObjects(Collector)
```

<a id="sym-1270276"></a>

## UE::Dataflow::FContextCacheElementUStruct::GetReferencerName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 226 · function

```
FString UE::Dataflow::FContextCacheElementUStruct::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FContextCacheElementUStruct". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает TEXT("FContextCacheElementUStruct")
```

<a id="sym-1270277"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetUntypedData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 233 · function

```
const void * UE::Dataflow::FContextCacheElementUStructArray::GetUntypedData(const IContextCacheStore &,const FProperty *) const
```

Возвращает результат InstancedStructArray.GetMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает InstancedStructArray.GetMemory()
```

<a id="sym-1270278"></a>

## UE::Dataflow::FContextCacheElementUStructArray::IsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 238 · function

```
bool UE::Dataflow::FContextCacheElementUStructArray::IsArray(const IContextCacheStore & Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–241

```
240 Возвращает true
```

<a id="sym-1270279"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetNumArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 243 · function

```
int32 UE::Dataflow::FContextCacheElementUStructArray::GetNumArrayElements(const IContextCacheStore & Context) const
```

Возвращает результат InstancedStructArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает InstancedStructArray.Num()
```

<a id="sym-1270280"></a>

## UE::Dataflow::FContextCacheElementUStructArray::CreateFromArrayElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 248 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::CreateFromArrayElement(const IContextCacheStore & Context,int32 Index,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 248–256

```
250 Если (InstancedStructArray.IsValidIndex(Index))
252   Объявляет — const FConstStructView ElementStructView = InstancedStructArray.GetScriptViewAt(Index);
253   Возвращает MakeUnique<FContextCacheElementUStruct>(GetNodeGuid(), GetProperty(), ElementStructView, GetNodeHash(), GetTimestamp())
255 Возвращает {}
```

<a id="sym-1270281"></a>

## UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 258 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElement(const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 258–261

```
260 Возвращает {}
```

<a id="sym-1270282"></a>

## UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElementAndAppend

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 263 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::CreateArrayFromElementAndAppend(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 263–266

```
265 Возвращает {}
```

<a id="sym-1270283"></a>

## UE::Dataflow::FContextCacheElementUStructArray::AppendArrayElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 268 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::AppendArrayElements(const TArray<const FContextCacheElementBase * > & DereferencedElements,const IContextCacheStore & Context,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 268–304

```
270 Объявляет — TUniquePtr<FContextCacheElementBase> Result;
271 Если (InstancedStructArray.GetScriptStruct())
273   Записывает в Result значение Clone(Context)
274   Вызывает check(Result.IsValid())
276 Объявляет — FContextCacheElementUStructArray* TypedResult = static_cast<FContextCacheElementUStructArray*>(Result.Get());
278 Объявляет — TArray<const FInstancedStructArray*> OtherArrays;
279 Вызывает OtherArrays.Reserve(DereferencedElements.Num())
280 Перебор — for (const FContextCacheElementBase* Element : DereferencedElements)
282   Вызывает check(Element)
283   Вызывает check(Element->GetType() == EType::CacheElementUStructArray)
284   Объявляет — const FContextCacheElementUStructArray* TypedElement = static_cast<const FContextCacheElementUStructArray*>(Element);
285   Если (TypedElement->InstancedStructArray.GetScriptStruct())
287     Если (!TypedResult)
289       Записывает в Result значение TypedElement->Clone(Context)
290       Записывает в TypedResult значение static_cast<FContextCacheElementUStructArray*>(Result.Get())
291       Переходит к следующей итерации — continue;
294     Вызывает check(TypedElement->InstancedStructArray.GetScriptStruct() == TypedResult->InstancedStructArray.GetScriptStruct())
295     Вызывает OtherArrays.Add(&TypedElement->InstancedStructArray)
299 Если (TypedResult)
301   Вызывает TypedResult->InstancedStructArray.AppendElements(OtherArrays)
303 Возвращает Result
```

<a id="sym-1270284"></a>

## UE::Dataflow::FContextCacheElementUStructArray::Clone

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 306 · function

```
TUniquePtr<FContextCacheElementBase> UE::Dataflow::FContextCacheElementUStructArray::Clone(const IContextCacheStore & Context) const
```

AST · строки 306–309

```
308 Возвращает MakeUnique<FContextCacheElementUStructArray>(*this)
```

<a id="sym-1270285"></a>

## UE::Dataflow::FContextCacheElementUStructArray::AddReferencedObjects

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 311 · function

```
void UE::Dataflow::FContextCacheElementUStructArray::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление InstancedStructArray.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает InstancedStructArray.AddReferencedObjects(Collector)
```

<a id="sym-1270286"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetReferencerName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 316 · function

```
FString UE::Dataflow::FContextCacheElementUStructArray::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FContextCacheElementUStructArray". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает TEXT("FContextCacheElementUStructArray")
```

<a id="sym-1270287"></a>

## UE::Dataflow::FContextCacheElementUStructArray::GetStructArrayView

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 321 · function

```
FConstStructArrayView UE::Dataflow::FContextCacheElementUStructArray::GetStructArrayView() const
```

AST · строки 321–326

```
323 Возвращает InstancedStructArray.GetScriptStruct() ? FConstStructArrayView(*InstancedStructArray.GetScriptStruct(), InstancedStructArray.GetData(), InstancedStructArray.Num()) : FConstStructArrayView()
```

<a id="sym-1270288"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 328 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const UScriptStruct * const InScriptStruct)
```

Границы Ctags · строки 328–330

```
330 Пустое тело функции.
```

<a id="sym-1270289"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 332 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const FConstStructView & StructView)
```

Границы Ctags · строки 332–336

```
335 Вызывает InitFromRawData(StructView.GetMemory(), 1)
```

<a id="sym-1270290"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 338 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const TArray<FConstStructView> & StructViews)
```

Границы Ctags · строки 338–354

```
341 Если (ScriptStruct && StructViews.Num())
343   Записывает в ArrayNum значение StructViews.Num()
344   Вызывает SetNumUnsafeInternal(ArrayNum)
345   Записывает в ArrayMax значение ArrayNum
346   Вызывает GetAllocatorInstance().ResizeAllocation(0, ArrayNum, GetStructureSize(), ScriptStruct->GetMinAlignment())
347   Вызывает ScriptStruct->InitializeStruct(GetData(), StructViews.Num())
348   Цикл — for (int32 Index = 0; Index < StructViews.Num(); ++Index)
350     Вызывает check(StructViews[Index].GetScriptStruct() == ScriptStruct)
351     Вызывает ScriptStruct->CopyScriptStruct(GetData() + (GetStructureSize() * Index), StructViews[Index].GetMemory())
```

<a id="sym-1270291"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 356 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::FInstancedStructArray(const FConstStructArrayView & StructArrayView)
```

Границы Ctags · строки 356–360

```
359 Вызывает InitFromRawData(StructArrayView.GetData(), StructArrayView.Num())
```

<a id="sym-1270292"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::~FInstancedStructArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 362 · function

```
UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::~FInstancedStructArray()
```

Границы Ctags · строки 362–369

```
364 Если (ScriptStruct)
366   Вызывает ScriptStruct->DestroyStruct(GetData(), Num())
367   Вызывает GetAllocatorInstance().ResizeAllocation(ArrayMax, 0, GetStructureSize(), ScriptStruct->GetMinAlignment())
```

<a id="sym-1270293"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetStructureSize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 371 · function

```
const int32 UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetStructureSize() const
```

Границы Ctags · строки 371–374

```
373 Возвращает FMath::Max(1, ScriptStruct? ScriptStruct->GetStructureSize(): 0)
```

<a id="sym-1270294"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptStruct

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 376 · function

```
const UScriptStruct * UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptStruct() const
```

Границы Ctags · строки 376–379

```
378 Возвращает ScriptStruct
```

<a id="sym-1270295"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptViewAt

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 381 · function

```
FConstStructView UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetScriptViewAt(int32 Index) const
```

Границы Ctags · строки 381–388

```
383 Если (IsValidIndex(Index))
385   Возвращает FConstStructView(ScriptStruct, GetData() + (GetStructureSize() * Index))
387 Возвращает FConstStructView()
```

<a id="sym-1270296"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetMemory

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 390 · function

```
const void * UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::GetMemory() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 390–393

```
392 Возвращает GetData()
```

<a id="sym-1270297"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::InitFromRawData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 395 · function

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::InitFromRawData(const void * Data,const int32 Num)
```

Границы Ctags · строки 395–407

```
397 Если (ScriptStruct)
399   Записывает в ArrayNum значение Num
401   Вызывает SetNumUnsafeInternal(Num)
402   Записывает в ArrayMax значение Num
403   Вызывает GetAllocatorInstance().ResizeAllocation(0, Num, GetStructureSize(), ScriptStruct->GetMinAlignment())
404   Вызывает ScriptStruct->InitializeStruct(GetData(), Num)
405   Вызывает ScriptStruct->CopyScriptStruct(GetData(), Data, Num)
```

<a id="sym-1270298"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddReferencedObjects

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 409 · function

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 409–416

```
411 Цикл — for(int32 Index = 0; IsValidIndex(Index); ++Index)
413   Объявляет — FStructOnScope ScopeStruct(ScriptStruct, GetData() + (GetStructureSize() * Index));
414   Вызывает ScopeStruct.AddReferencedObjects(Collector)
```

<a id="sym-1270299"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 418 · function

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AddElements(const TArray<FConstStructView> & StructViews)
```

Границы Ctags · строки 418–434

```
420 Если (ScriptStruct && StructViews.Num())
422   Объявляет — const int32 OldArrayNum = ArrayNum;
423   Обновляет ArrayNum операцией += с StructViews.Num()
424   Вызывает SetNumUnsafeInternal(ArrayNum)
425   Записывает в ArrayMax значение ArrayNum
426   Вызывает GetAllocatorInstance().ResizeAllocation(OldArrayNum, ArrayNum, GetStructureSize(), ScriptStruct->GetMinAlignment())
427   Вызывает ScriptStruct->InitializeStruct(GetData() + (GetStructureSize() * OldArrayNum), StructViews.Num())
428   Цикл — for (int32 Index = 0; Index < StructViews.Num(); ++Index)
430     Вызывает check(StructViews[Index].GetScriptStruct() == ScriptStruct)
431     Вызывает ScriptStruct->CopyScriptStruct(GetData() + (GetStructureSize() * (OldArrayNum + Index)), StructViews[Index].GetMemory())
```

<a id="sym-1270300"></a>

## UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AppendElements

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 436 · function

```
void UE::Dataflow::FContextCacheElementUStructArray::FInstancedStructArray::AppendElements(const TArray<const FInstancedStructArray * > & OtherArrays)
```

Границы Ctags · строки 436–464

```
438 Объявляет — int32 NumNewElements = 0;
439 Перебор — for (const FInstancedStructArray* OtherArray : OtherArrays)
441   Вызывает check(OtherArray)
442   Обновляет NumNewElements операцией += с OtherArray->Num()
445 Если (ScriptStruct && NumNewElements > 0)
447   Объявляет — const int32 OldArrayNum = ArrayNum;
448   Обновляет ArrayNum операцией += с NumNewElements
449   Вызывает SetNumUnsafeInternal(ArrayNum)
450   Записывает в ArrayMax значение ArrayNum
451   Вызывает GetAllocatorInstance().ResizeAllocation(OldArrayNum, ArrayNum, GetStructureSize(), ScriptStruct->GetMinAlignment())
452   Вызывает ScriptStruct->InitializeStruct(GetData() + (GetStructureSize() * OldArrayNum), NumNewElements)
453   Объявляет — int32 ElementOffset = OldArrayNum;
454   Цикл — for(int32 Index = 0; Index < OtherArrays.Num(); ++ Index)
456     Объявляет — const FInstancedStructArray* OtherArray = OtherArrays[Index];
457     Вызывает check(OtherArray)
458     Вызывает check(OtherArray->GetScriptStruct() == ScriptStruct)
459     Вызывает check(ElementOffset + OtherArray->Num() <= ArrayNum)
460     Вызывает ScriptStruct->CopyScriptStruct(GetData() + (GetStructureSize() * ElementOffset), OtherArray->GetMemory(), OtherArray->Num())
461     Обновляет ElementOffset операцией += с OtherArray->Num()
```

<a id="sym-1270301"></a>

## UE::Dataflow::FContextValue::FContextValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 468 · function

```
UE::Dataflow::FContextValue::FContextValue(IContextCacheStore & InContext,FContextCacheKey InCacheKey)
```

AST · строки 468–471

```
469 Инициализирует — : Context(InContext) , CacheKey(InCacheKey)
471 Пустое тело функции.
```

<a id="sym-1270302"></a>

## UE::Dataflow::FContextValue::FContextValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 473 · function

```
UE::Dataflow::FContextValue::FContextValue(IContextCacheStore & InContext,TUniquePtr<FContextCacheElementBase> && InCacheElement)
```

AST · строки 473–477

```
474 Инициализирует — : Context(InContext) , CacheKey(0) , CacheElement(InCacheElement.Release())
477 Пустое тело функции.
```

<a id="sym-1270303"></a>

## UE::Dataflow::FContextValue::Num

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 479 · function

```
int32 UE::Dataflow::FContextValue::Num() const
```

AST · строки 479–486

```
481 Если (const FContextCacheElementBase* CacheEntry = GetCacheEntryPrivate())
483   Возвращает CacheEntry->GetNumArrayElements(Context)
485 Возвращает 0
```

<a id="sym-1270304"></a>

## UE::Dataflow::FContextValue::IsArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 488 · function

```
bool UE::Dataflow::FContextValue::IsArray() const
```

AST · строки 488–495

```
490 Если (const FContextCacheElementBase* CacheEntry = GetCacheEntryPrivate())
492   Возвращает CacheEntry->IsArray(Context)
494 Возвращает false
```

<a id="sym-1270305"></a>

## UE::Dataflow::FContextValue::GetAt

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 497 · function

```
FContextValue UE::Dataflow::FContextValue::GetAt(int32 Index) const
```

AST · строки 497–505

```
499 Если (const FContextCacheElementBase* CacheEntry = GetCacheEntryPrivate())
501   Объявляет — TUniquePtr<FContextCacheElementBase> NewCacheElement = CacheEntry->CreateFromArrayElement(Context, Index, CacheEntry->GetProperty(), CacheEntry->GetNodeGuid(), CacheEntry->GetNodeHash(), CacheEntry->GetTimestamp());
502   Возвращает FContextValue(Context, MoveTemp(NewCacheElement))
504 Возвращает FContextValue(Context, 0)
```

<a id="sym-1270306"></a>

## UE::Dataflow::FContextValue::ToArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 507 · function

```
FContextValue UE::Dataflow::FContextValue::ToArray() const
```

AST · строки 507–527

```
509 Если (const FContextCacheElementBase* CacheEntry = GetCacheEntryPrivate())
512   Если (CacheEntry->IsArray(Context))
514     Если (CacheElement)
516       Возвращает FContextValue(Context, CacheEntry->Clone(Context))
519     Возвращает FContextValue(Context, CacheKey)
523   Объявляет — TUniquePtr<FContextCacheElementBase> NewCacheElement = CacheEntry->CreateArrayFromElement(Context, CacheEntry->GetProperty(), CacheEntry->GetNodeGuid(), CacheEntry->GetNodeHash(), CacheEntry->GetTimestamp());
524   Возвращает FContextValue(Context, MoveTemp(NewCacheElement))
526 Возвращает FContextValue(Context, 0)
```

<a id="sym-1270307"></a>

## UE::Dataflow::FContextValue::MakeArray

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 530 · function

```
FContextValue UE::Dataflow::FContextValue::MakeArray(IContextCacheStore & InContext,const TArray<const FContextValue> & Elements)
```

AST · строки 530–579

```
532 Если (Elements.IsEmpty())
534   Возвращает FContextValue(InContext, 0)
538 Объявляет — const FContextCacheElementBase* FirstCacheEntry = nullptr;
539 Объявляет — TArray<const FContextCacheElementBase*> ElementEntries;
540 Вызывает ElementEntries.Reserve(Elements.Num())
541 Цикл — for (int32 Index = 0; Index < Elements.Num(); ++Index)
543   Если (const FContextCacheElementBase* CacheEntry = Elements[Index].GetCacheEntryPrivate())
545     Если (const FContextCacheElementBase* DeferencedCacheEntry = (CacheEntry->GetType() == FContextCacheElementBase::CacheElementReference) ? static_cast<const FContextCacheElementReference*>(CacheEntry)->GetReferencedElement(InContext) : CacheEntry)
549       Если (!DeferencedCacheEntry->IsArray(InContext))
551         Если (FirstCacheEntry == nullptr)
553           Записывает в FirstCacheEntry значение DeferencedCacheEntry
554           Переходит к следующей итерации — continue;
556         Вызывает ElementEntries.Emplace(DeferencedCacheEntry)
562 Если (!FirstCacheEntry)
565   Возвращает FContextValue(InContext, 0)
568 Объявляет — TUniquePtr<FContextCacheElementBase> NewCacheElement;
569 Если (ElementEntries.IsEmpty())
572   Записывает в NewCacheElement значение FirstCacheEntry->CreateArrayFromElement(InContext, FirstCacheEntry->GetProperty(), FirstCacheEntry->GetNodeGuid(), FirstCacheEntry->GetNodeHash(), FirstCacheEntry->GetTimestamp())
574 Иначе
576   Записывает в NewCacheElement значение FirstCacheEntry->CreateArrayFromElementAndAppend(ElementEntries, InContext, FirstCacheEntry->GetProperty(), FirstCacheEntry->GetNodeGuid(), FirstCacheEntry->GetNodeHash(), FirstCacheEntry->GetTimestamp())
578 Возвращает FContextValue(InContext, MoveTemp(NewCacheElement))
```

<a id="sym-1270308"></a>

## UE::Dataflow::FContextValue::AppendArrays

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 581 · function

```
FContextValue UE::Dataflow::FContextValue::AppendArrays(IContextCacheStore & InContext,const TArray<const FContextValue> & ArrayElements)
```

AST · строки 581–632

```
583 Если (ArrayElements.IsEmpty())
585   Возвращает FContextValue(InContext, 0)
589 Объявляет — const FContextCacheElementBase* FirstCacheEntry = nullptr;
590 Объявляет — int32 FirstCacheEntryIndex = INDEX_NONE;
591 Объявляет — TArray<const FContextCacheElementBase*> ElementEntries;
592 Вызывает ElementEntries.Reserve(ArrayElements.Num())
593 Цикл — for (int32 Index = 0; Index < ArrayElements.Num(); ++Index)
595   Если (const FContextCacheElementBase* CacheEntry = ArrayElements[Index].GetCacheEntryPrivate())
597     Если (const FContextCacheElementBase* DeferencedCacheEntry = (CacheEntry->GetType() == FContextCacheElementBase::CacheElementReference) ? static_cast<const FContextCacheElementReference*>(CacheEntry)->GetReferencedElement(InContext) : CacheEntry)
601       Если (DeferencedCacheEntry->IsArray(InContext))
603         Если (FirstCacheEntry == nullptr)
605           Записывает в FirstCacheEntry значение DeferencedCacheEntry
606           Записывает в FirstCacheEntryIndex значение Index
607           Переходит к следующей итерации — continue;
609         Вызывает ElementEntries.Emplace(DeferencedCacheEntry)
615 Если (!FirstCacheEntry)
618   Возвращает FContextValue(InContext, 0)
621 Объявляет — TUniquePtr<FContextCacheElementBase> NewCacheElement;
622 Если (ElementEntries.IsEmpty())
625   Возвращает ArrayElements[FirstCacheEntryIndex].ToArray()
627 Иначе
629   Записывает в NewCacheElement значение FirstCacheEntry->AppendArrayElements(ElementEntries, InContext, FirstCacheEntry->GetProperty(), FirstCacheEntry->GetNodeGuid(), FirstCacheEntry->GetNodeHash(), FirstCacheEntry->GetTimestamp())
631 Возвращает FContextValue(InContext, MoveTemp(NewCacheElement))
```

<a id="sym-1270309"></a>

## UE::Dataflow::FContextValue::GetConstStructView

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 634 · function

```
FConstStructView UE::Dataflow::FContextValue::GetConstStructView() const
```

AST · строки 634–641

```
636 Если (const FContextCacheElementBase* CacheEntry = GetCacheEntryPrivate())
638   Возвращает CacheEntry->GetConstStructView(Context)
640 Возвращает {}
```

<a id="sym-1270310"></a>

## UE::Dataflow::FContextValue::GetInstancedStruct

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 643 · function

```
FInstancedStruct UE::Dataflow::FContextValue::GetInstancedStruct() const
```

AST · строки 643–652

```
645 Объявляет — FInstancedStruct OutInstancedStruct;
646 Объявляет — FConstStructView StructView = GetConstStructView();
647 Если (StructView.IsValid())
649   Вызывает OutInstancedStruct.InitializeAs(StructView.GetScriptStruct(), StructView.GetMemory())
651 Возвращает OutInstancedStruct
```

<a id="sym-1270311"></a>

## UE::Dataflow::FContextValue::GetCacheEntry

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 655 · function

```
const FContextCacheElementBase * UE::Dataflow::FContextValue::GetCacheEntry() const
```

Возвращает результат GetCacheEntryPrivate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает GetCacheEntryPrivate()
```

<a id="sym-1270312"></a>

## UE::Dataflow::FContextValue::GetCacheEntryPrivate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 660 · function

```
const FContextCacheElementBase * UE::Dataflow::FContextValue::GetCacheEntryPrivate() const
```

AST · строки 660–671

```
662 Если (CacheElement)
664   Возвращает CacheElement.Get()
666 Если (const TUniquePtr<FContextCacheElementBase>* CacheEntry = Context.FindCacheElement(CacheKey))
668   Возвращает CacheEntry->Get()
670 Возвращает nullptr
```

<a id="sym-1270313"></a>

## operator <<

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 674 · function

```
FArchive & operator <<(FArchive & Ar,UE::Dataflow::FTimestamp & ValueIn)
```

Границы Ctags · строки 674–679

```
676 Операция — Ar << ValueIn.Value
677 Операция — Ar << ValueIn.Invalid
678 Возвращает Ar
```

<a id="sym-1270314"></a>

## operator <<

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCache.cpp, строка 681 · function

```
FArchive & operator <<(FArchive & Ar,UE::Dataflow::FContextCache & ValueIn)
```

Границы Ctags · строки 681–685

```
683 Вызывает ValueIn.Serialize(Ar)
684 Возвращает Ar
```

<a id="sym-1270315"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCachingFactory.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowContextCachingFactory,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1270316"></a>

## UE::Dataflow::FContextCachingFactory::RegisterSerializeFunction

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCachingFactory.cpp, строка 16 · function

```
void UE::Dataflow::FContextCachingFactory::RegisterSerializeFunction(const FName & Type,FSerializeFunction InSerializeFunc)
```

AST · строки 16–28

```
18 Если (CachingMap.Contains(Type))
20   Вызывает UE_LOGF(LogDataflowContextCachingFactory, Warning, "Warning : Dataflow output caching registration conflicts with " "existing type(%ls)", *Type.ToString())
24 Иначе
26   Вызывает CachingMap.Add(Type, InSerializeFunc)
```

<a id="sym-1270317"></a>

## UE::Dataflow::FContextCachingFactory::Serialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextCachingFactory.cpp, строка 31 · function

```
FContextCacheElementBase * UE::Dataflow::FContextCachingFactory::Serialize(FArchive & Ar,FContextCacheData && Element)
```

AST · строки 31–52

```
33 Объявляет — FContextCacheElementBase* RetVal = nullptr;
34 Если (CachingMap.Contains(Element.Type))
36   Записывает в RetVal значение CachingMap[Element.Type](Ar, Element.Data)
37   Если (Ar.IsSaving())
39     Вызывает check(RetVal == nullptr)
41   Иначе
41     Если ( Ar.IsLoading())
43       Вызывает check(RetVal != nullptr)
46 Иначе
48   Вызывает UE_LOGF(LogDataflowContextCachingFactory, Warning, "Warning : Dataflow missing context chaching callback type(%ls)", *Element.Type.ToString())
51 Возвращает RetVal
```

<a id="sym-1270318"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowEvaluator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1270319"></a>

## UE::Dataflow::FContextEvaluator::ScheduleNodeEvaluation

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 39 · function

```
void UE::Dataflow::FContextEvaluator::ScheduleNodeEvaluation(const FDataflowNode & Node,FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 39–49

```
41 Объявляет — FEvaluationEntry Entry { .Id = FNodeId{ Node.GetGuid() }, .WeakNode = Node.AsWeak(), .OnPostEvaluation = OnPostEvaluation, };
47 Вызывает ScheduleEvaluation(Entry)
48 Вызывает Process()
```

<a id="sym-1270320"></a>

## UE::Dataflow::FContextEvaluator::ScheduleOutputEvaluation

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 51 · function

```
void UE::Dataflow::FContextEvaluator::ScheduleOutputEvaluation(const FDataflowOutput & Output,FOnPostEvaluationFunction OnPostEvaluation)
```

AST · строки 51–57

```
53 Если (const FDataflowNode* Node = Output.GetOwningNode())
55   Вызывает ScheduleNodeEvaluation(*Node, OnPostEvaluation)
```

<a id="sym-1270321"></a>

## UE::Dataflow::FContextEvaluator::ScheduleEvaluation

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 59 · function

```
void UE::Dataflow::FContextEvaluator::ScheduleEvaluation(const FEvaluationEntry & Entry)
```

AST · строки 59–89

```
61 Если (IsScheduledOrRunning(Entry.Id))
63   Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::ScheduleEvaluation : skipped [%ls]", *Entry.ToString())
64   Завершает вызов без значения
66 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::ScheduleEvaluation : [%ls]", *Entry.ToString())
67 Вызывает PendingEvaluationEntries.Add(Entry.Id, Entry)
70 Если (TSharedPtr<const FDataflowNode> Node = Entry.WeakNode.Pin())
72   Объявляет — TArray<const FDataflowNode*> InvalidUpstreamNodes;
73   Вызывает FindInvalidUpstreamNodes(*Node, InvalidUpstreamNodes)
74   Перебор — for (const FDataflowNode* UpstreamNode: InvalidUpstreamNodes)
76     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::ScheduleEvaluation :  [%ls] -- Invalid Upstream Node [%ls]", *Entry.ToString(), *UpstreamNode->GetName().ToString())
78   Перебор — for (const FDataflowNode* UpstreamNode : InvalidUpstreamNodes)
80     Объявляет — FEvaluationEntry UpstreamEntry { .Id = FNodeId{ UpstreamNode->GetGuid() }, .WeakNode = UpstreamNode->AsWeak(), .OnPostEvaluation = {}, };
86     Вызывает ScheduleEvaluation(UpstreamEntry)
```

<a id="sym-1270322"></a>

## UE::Dataflow::FContextEvaluator::IsScheduledOrRunning

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 91 · function

```
bool UE::Dataflow::FContextEvaluator::IsScheduledOrRunning(const FNodeId & Id) const
```

AST · строки 91–94

```
93 Возвращает (RunningTasks.Contains(Id) || PendingEvaluationEntries.Contains(Id))
```

<a id="sym-1270323"></a>

## UE::Dataflow::FContextEvaluator::Cancel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 96 · function

```
void UE::Dataflow::FContextEvaluator::Cancel()
```

AST · строки 96–100

```
98 Вызывает PendingEvaluationEntries.Reset()
99 Вызывает CompletedTasks.Reset()
```

<a id="sym-1270324"></a>

## UE::Dataflow::FContextEvaluator::FindInvalidUpstreamNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 102 · function

```
void UE::Dataflow::FContextEvaluator::FindInvalidUpstreamNodes(const FDataflowNode & Node,TArray<const FDataflowNode * > & OutInvalidUpstreamNodes)
```

AST · строки 102–126

```
104 Перебор — for (const FDataflowInput* Input : Node.GetInputs())
106   Если (Input)
108     Если (const FDataflowOutput* UpstreamOutput = Input->GetConnection())
110       Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::FindInvalidUpstreamOutputs :  [%ls] input[%ls] -> output [%ls]", *Node.GetName().ToString(), *Input->GetName().ToString(), *UpstreamOutput->GetName().ToString() )
116       Если (!UpstreamOutput->HasValidData(OwningContext))
118         Если (const FDataflowNode* UpstreamNode = UpstreamOutput->GetOwningNode())
120           Вызывает OutInvalidUpstreamNodes.AddUnique(UpstreamNode)
```

<a id="sym-1270325"></a>

## UE::Dataflow::FContextEvaluator::ShouldRunOnGameThread

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 128 · function

```
bool UE::Dataflow::FContextEvaluator::ShouldRunOnGameThread(const FDataflowNode & Node)
```

AST · строки 128–144

```
130 Перебор — for (const FDataflowInput* Input : Node.GetInputs())
132   Если (Input)
134     Объявляет — const FString InputTypeName = Input->GetType().ToString();
137     Если (InputTypeName.Contains("UStaticMesh") || InputTypeName.Contains("USkeletalMesh"))
139       Возвращает true
143 Возвращает Node.EvaluateOnGameThreadOnly()
```

<a id="sym-1270326"></a>

## UE::Dataflow::FContextEvaluator::TryScheduleTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 146 · function

```
bool UE::Dataflow::FContextEvaluator::TryScheduleTask(const FEvaluationEntry & Entry)
```

AST · строки 146–160

```
148 Если (TSharedPtr<const FDataflowNode> Node = Entry.WeakNode.Pin())
151   Объявляет — TArray<const FDataflowNode*> InvalidUpstreamNodes;
152   Вызывает FindInvalidUpstreamNodes(*Node, InvalidUpstreamNodes)
153   Если (InvalidUpstreamNodes.IsEmpty())
155     Вызывает ScheduleTask(Entry)
156     Возвращает true
159 Возвращает false
```

<a id="sym-1270327"></a>

## UE::Dataflow::FContextEvaluator::GetStats

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 162 · function

```
void UE::Dataflow::FContextEvaluator::GetStats(int32 & OutNumPendingTasks,int32 & OutNumRunningTasks,int32 & OutNumCompletedTasks) const
```

AST · строки 162–170

```
165 Вызывает const_cast<FContextEvaluator*>(this)->ClearCompletedTasks()
167 Записывает в OutNumPendingTasks значение PendingEvaluationEntries.Num()
168 Записывает в OutNumRunningTasks значение RunningTasks.Num()
169 Записывает в OutNumCompletedTasks значение CompletedTasks.Num()
```

<a id="sym-1270328"></a>

## UE::Dataflow::FContextEvaluator::Process

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 172 · function

```
void UE::Dataflow::FContextEvaluator::Process()
```

AST · строки 172–194

```
174 Объявляет — int32 NumScheduleTasks = 0;
175 Цикл — for (auto Iter = PendingEvaluationEntries.CreateIterator(); Iter; ++Iter)
177   Если (TryScheduleTask(Iter->Value))
179     Операция — NumScheduleTasks++
180     Вызывает Iter.RemoveCurrent()
184 Если (NumScheduleTasks == 0)
186   Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Process : No Task Scheduled NumPendingTasks=[%d]", PendingEvaluationEntries.Num())
187   Перебор — for (const TPair<FNodeId, FEvaluationEntry>& Entry : PendingEvaluationEntries)
189     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Process : \t -[%ls]", *Entry.Value.ToString())
193 Вызывает ClearCompletedTasks()
```

<a id="sym-1270329"></a>

## UE::Dataflow::FContextEvaluator::ClearCompletedTasks

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 196 · function

```
void UE::Dataflow::FContextEvaluator::ClearCompletedTasks()
```

AST · строки 196–208

```
198 Цикл — for (auto Iter = RunningTasks.CreateIterator(); Iter; ++Iter)
200   Объявляет — const FGraphEventRef& Task = (*Iter).Value;
201   Объявляет — const FNodeId TaskId = (*Iter).Key;
202   Если (Task->IsCompleted())
204     Вызывает CompletedTasks.Add(TaskId)
205     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1270330"></a>

## UE::Dataflow::FContextEvaluator::ScheduleTask

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 210 · function

```
void UE::Dataflow::FContextEvaluator::ScheduleTask(const FEvaluationEntry & Entry)
```

AST · строки 210–268

```
212 Если (TSharedPtr<const FDataflowNode> Node = Entry.WeakNode.Pin())
214   Объявляет — FGraphEventArray ExistingTasks;
215   Если (FGraphEventRef* ExistingTask = RunningTasks.Find(Entry.Id))
217     Вызывает ExistingTasks.Add(*ExistingTask)
220   Объявляет — const bool bUseGameThread = ShouldRunOnGameThread(*Node);
222   Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::ScheduleTask : [%ls] GameThread=[%d] previousTasks=[%d]", *Entry.ToString(), (int32)bUseGameThread, (int32)ExistingTasks.Num() )
228   Объявляет — FContext* ContextPtr = &OwningContext;
229   Объявляет — FGraphEventRef NewTask = FFunctionGraphTask::CreateAndDispatchWhenReady( [ContextPtr, Entry] { if (ContextPtr) { if (TSharedPtr<const FDataflowNode> Node = Entry.WeakNode.Pin()) { Node->SetAsyncEvaluating(true); Node->EvaluateNode(*ContextPtr); Node->SetAsyncEvaluating(false); UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::EndTask : [%ls]", *Entry.ToString()); } } }, TStatId(), &ExistingTasks, /* prerequisites - make sure we wait on the previous one if any */ bUseGameThread ? ENamedThreads::GameThread : ENamedThreads::AnyThread );
248   Объявляет — auto OnFinishEvaluating = [Evaluator = this, ContextPtr, OnPostEvaluation = Entry.OnPostEvaluation]() { Evaluator->Process(); if (OnPostEvaluation.IsSet() && ContextPtr) { OnPostEvaluation(*ContextPtr); } };
259   Записывает в NewTask значение FFunctionGraphTask::CreateAndDispatchWhenReady( OnFinishEvaluating, TStatId(), NewTask, /* prerequisites */ ENamedThreads::GameThread )
266   Вызывает RunningTasks.Add(Entry.Id, NewTask)
```

<a id="sym-1270331"></a>

## UE::Dataflow::FContextEvaluator::ScheduleTask::__anon2ab141d70102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 231 · function

```
UE::Dataflow::FContextEvaluator::ScheduleTask::__anon2ab141d70102
```

Лямбда AST · строки 231–242

```
230 Захват лямбды — [ContextPtr, Entry]
232 Если (ContextPtr)
234   Если (TSharedPtr<const FDataflowNode> Node = Entry.WeakNode.Pin())
236     Вызывает Node->SetAsyncEvaluating(true)
237     Вызывает Node->EvaluateNode(*ContextPtr)
238     Вызывает Node->SetAsyncEvaluating(false)
239     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::EndTask : [%ls]", *Entry.ToString())
```

<a id="sym-1270332"></a>

## UE::Dataflow::FContextEvaluator::ScheduleTask::__anon2ab141d70202

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 250 · function

```
UE::Dataflow::FContextEvaluator::ScheduleTask::__anon2ab141d70202()
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [Evaluator = this, ContextPtr, OnPostEvaluation = Entry.OnPostEvaluation]
251 Вызывает Evaluator->Process()
252 Если (OnPostEvaluation.IsSet() && ContextPtr)
254   Вызывает OnPostEvaluation(*ContextPtr)
```

<a id="sym-1270333"></a>

## UE::Dataflow::FContextEvaluator::FEvaluationEntry::ToString

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 270 · function

```
FString UE::Dataflow::FContextEvaluator::FEvaluationEntry::ToString() const
```

Границы Ctags · строки 270–279

```
272 Объявляет — static FName UnknownName("-Unknown-");
273 Объявляет — FName NodeName = UnknownName;
274 Если (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin())
276   Записывает в NodeName значение Node->GetName()
278 Возвращает NodeName.ToString()
```

<a id="sym-1270334"></a>

## UE::Dataflow::FThreadSafeProgressTracker::GetProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 283 · function

```
float UE::Dataflow::FThreadSafeProgressTracker::GetProgress() const
```

AST · строки 283–287

```
285 Объявляет — FScopeLock Lock(&ProgressLock);
286 Возвращает Progress
```

<a id="sym-1270335"></a>

## UE::Dataflow::FThreadSafeProgressTracker::GetProgressMessage

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 289 · function

```
FText UE::Dataflow::FThreadSafeProgressTracker::GetProgressMessage() const
```

AST · строки 289–293

```
291 Объявляет — FScopeLock Lock(&ProgressLock);
292 Возвращает FText::Format(LOCTEXT("DirectEvaluator_ProgressMsg_Format", "Evaluating {0}"), FText::FromName(NodeName))
```

<a id="sym-1270336"></a>

## UE::Dataflow::FThreadSafeProgressTracker::SetProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 295 · function

```
void UE::Dataflow::FThreadSafeProgressTracker::SetProgress(float InCurrent,float InTotal,FName InNodeName)
```

AST · строки 295–302

```
297 Объявляет — FScopeLock Lock(&ProgressLock);
298 Записывает в Progress значение (InTotal > 0) ? FMath::Clamp(InCurrent / InTotal, 0.0f, 1.0f) : 0.0f
301 Записывает в NodeName значение InNodeName
```

<a id="sym-1270337"></a>

## UE::Dataflow::FThreadSafeProgressTracker::SetProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 304 · function

```
void UE::Dataflow::FThreadSafeProgressTracker::SetProgress(float InProgress,FName InNodeName)
```

AST · строки 304–309

```
306 Объявляет — FScopeLock Lock(&ProgressLock);
307 Записывает в Progress значение FMath::Clamp(InProgress, 0.0f, 1.0f)
308 Записывает в NodeName значение InNodeName
```

<a id="sym-1270338"></a>

## UE::Dataflow::FThreadSafeProgressTracker::AddProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 311 · function

```
void UE::Dataflow::FThreadSafeProgressTracker::AddProgress(float InProgressDelta,FName InNodeName)
```

AST · строки 311–316

```
313 Объявляет — FScopeLock Lock(&ProgressLock);
314 Записывает в Progress значение FMath::Clamp(Progress + InProgressDelta, 0.0f, 1.0f)
315 Записывает в NodeName значение InNodeName
```

<a id="sym-1270339"></a>

## UE::Dataflow::FDataflowDirectEvaluator::FDataflowDirectEvaluator

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 320 · function

```
UE::Dataflow::FDataflowDirectEvaluator::FDataflowDirectEvaluator(FContext & InOwningContext)
```

AST · строки 320–323

```
321 Инициализирует — : OwningContext(InOwningContext)
322 Пустое тело функции.
```

<a id="sym-1270340"></a>

## UE::Dataflow::FDataflowDirectEvaluator::Start

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 325 · function

```
void UE::Dataflow::FDataflowDirectEvaluator::Start(const FDataflowEvaluatorParameters & InParams)
```

AST · строки 325–392

```
327 Записывает в bIsCanceled значение false
328 Записывает в bIsRunning значение true
330 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowDirectEvaluator::Start -- START")
332 Объявляет — TSharedRef<const FGraph> DataflowGraph = InParams.CompiledGraph->GetSourceGraph();
339 Объявляет — TArray<int32> NodeIndicesToEvaluate;
340 Если (CVarUseDemandPullDirect.GetValueOnGameThread() != 0)
342   Объявляет — FDemandPullSlice Slice;
343   Объявляет — const TConstArrayView<FGuid> TargetView = InParams.NodeId.IsValid() ? MakeArrayView(&InParams.NodeId, 1) : TConstArrayView<FGuid>();
346   Вызывает ComputeDemandPullSlice(*InParams.CompiledGraph, OwningContext, TargetView, Slice)
347   Записывает в NodeIndicesToEvaluate значение MoveTemp(Slice.OrderedNodeIndices)
349 Иначе
351   Объявляет — const int32 NumNodes = InParams.CompiledGraph->GetNumNodes();
352   Вызывает NodeIndicesToEvaluate.Reserve(NumNodes)
353   Цикл — for (int32 NodeIndex = 0; NodeIndex < NumNodes; ++NodeIndex)
355     Вызывает NodeIndicesToEvaluate.Add(NodeIndex)
359 Объявляет — const int32 Total = NodeIndicesToEvaluate.Num();
360 Цикл — for (int32 i = 0; i < Total && !bIsCanceled; ++i)
362   Объявляет — const FGuid NodeId = InParams.CompiledGraph->GetNodeId(NodeIndicesToEvaluate[i]);
363   Если (TSharedPtr<const FDataflowNode> Node = DataflowGraph->FindBaseNode(NodeId))
365     Вызывает ProgressTracker.SetProgress((float)(i + 1), (float)Total, Node->GetName())
367     Объявляет — const double StartEvalTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
369     Если (Node->EvaluateNode(OwningContext))
371       Если (Node->IsTerminal() && InParams.OnTerminalNodeEvaluated.IsSet())
373         Вызывает InParams.OnTerminalNodeEvaluated(OwningContext, *Node)
377     Объявляет — const double EndEvalTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
379     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowDirectEvaluator::Start --     Node [%ls] : [%.3f ms]", *Node->GetName().ToString(), (float)(EndEvalTimeMs - StartEvalTimeMs))
383 Записывает в bIsRunning значение false
386 Если (!bIsCanceled && InParams.OnPostEvaluation.IsSet())
388   Вызывает InParams.OnPostEvaluation(OwningContext)
391 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowDirectEvaluator::Start -- END")
```

<a id="sym-1270341"></a>

## UE::Dataflow::FDataflowDirectEvaluator::Cancel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 394 · function

```
void UE::Dataflow::FDataflowDirectEvaluator::Cancel()
```

Выполняет присваивание bIsCanceled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–397

```
396 Записывает в bIsCanceled значение true
```

<a id="sym-1270342"></a>

## UE::Dataflow::FDataflowDirectEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 399 · function

```
bool UE::Dataflow::FDataflowDirectEvaluator::IsRunning() const
```

AST · строки 399–402

```
401 Возвращает bIsRunning
```

<a id="sym-1270343"></a>

## UE::Dataflow::FDataflowDirectEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 404 · function

```
float UE::Dataflow::FDataflowDirectEvaluator::GetProgress() const
```

Возвращает результат ProgressTracker.GetProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает ProgressTracker.GetProgress()
```

<a id="sym-1270344"></a>

## UE::Dataflow::FDataflowDirectEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 409 · function

```
FText UE::Dataflow::FDataflowDirectEvaluator::GetProgressMessage() const
```

Возвращает результат ProgressTracker.GetProgressMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает ProgressTracker.GetProgressMessage()
```

<a id="sym-1270345"></a>

## UE::Dataflow::FDataflowTickEvaluator::FDataflowTickEvaluator

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 416 · function

```
UE::Dataflow::FDataflowTickEvaluator::FDataflowTickEvaluator(FContext & InOwningContext)
```

AST · строки 416–419

```
417 Инициализирует — : OwningContext(InOwningContext)
418 Пустое тело функции.
```

<a id="sym-1270346"></a>

## UE::Dataflow::FDataflowTickEvaluator::~FDataflowTickEvaluator

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 421 · function

```
UE::Dataflow::FDataflowTickEvaluator::~FDataflowTickEvaluator()
```

AST · строки 421–425

```
423 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickDelegateHandle)
424 Вызывает TickDelegateHandle.Reset()
```

<a id="sym-1270347"></a>

## UE::Dataflow::FDataflowTickEvaluator::Reset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 427 · function

```
void UE::Dataflow::FDataflowTickEvaluator::Reset()
```

AST · строки 427–442

```
429 Вызывает check(IsInGameThread())
431 Вызывает CompiledGraph.Reset()
432 Вызывает DataflowGraph.Reset()
433 Вызывает NodeIndicesToEvaluate.Reset()
434 Записывает в NextNodeCursor значение 0
435 Записывает в NodeId значение FGuid()
436 Вызывает PostEvaluationFunction.Reset()
437 Вызывает TerminalNodeEvaluatedFunction.Reset()
438 Записывает в bIsRunning значение false
440 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickDelegateHandle)
441 Вызывает TickDelegateHandle.Reset()
```

<a id="sym-1270348"></a>

## UE::Dataflow::FDataflowTickEvaluator::Start

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 444 · function

```
void UE::Dataflow::FDataflowTickEvaluator::Start(const FDataflowEvaluatorParameters & InParams)
```

AST · строки 444–480

```
446 Вызывает Reset()
448 Записывает в DataflowGraph значение InParams.CompiledGraph->GetSourceGraph()
449 Записывает в CompiledGraph значение InParams.CompiledGraph
450 Записывает в NodeId значение InParams.NodeId
451 Записывает в PostEvaluationFunction значение InParams.OnPostEvaluation
452 Записывает в TerminalNodeEvaluatedFunction значение InParams.OnTerminalNodeEvaluated
453 Записывает в NextNodeCursor значение 0
457 Если (CVarUseDemandPullTick.GetValueOnGameThread() != 0)
459   Объявляет — FDemandPullSlice Slice;
460   Объявляет — const TConstArrayView<FGuid> TargetView = NodeId.IsValid() ? MakeArrayView(&NodeId, 1) : TConstArrayView<FGuid>();
463   Вызывает ComputeDemandPullSlice(*CompiledGraph, OwningContext, TargetView, Slice)
464   Записывает в NodeIndicesToEvaluate значение MoveTemp(Slice.OrderedNodeIndices)
466 Иначе
468   Объявляет — const int32 NumNodes = CompiledGraph->GetNumNodes();
469   Вызывает NodeIndicesToEvaluate.Reset(NumNodes)
470   Цикл — for (int32 Index = 0; Index < NumNodes; ++Index)
472     Вызывает NodeIndicesToEvaluate.Add(Index)
476 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FDataflowTickEvaluator::Tick))
478 Записывает в bIsCanceled значение false
479 Записывает в bIsRunning значение true
```

<a id="sym-1270349"></a>

## UE::Dataflow::FDataflowTickEvaluator::Cancel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 482 · function

```
void UE::Dataflow::FDataflowTickEvaluator::Cancel()
```

Выполняет присваивание bIsCanceled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 482–485

```
484 Записывает в bIsCanceled значение true
```

<a id="sym-1270350"></a>

## UE::Dataflow::FDataflowTickEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 487 · function

```
bool UE::Dataflow::FDataflowTickEvaluator::IsRunning() const
```

AST · строки 487–490

```
489 Возвращает bIsRunning
```

<a id="sym-1270351"></a>

## UE::Dataflow::FDataflowTickEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 492 · function

```
float UE::Dataflow::FDataflowTickEvaluator::GetProgress() const
```

Возвращает результат ProgressTracker.GetProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает ProgressTracker.GetProgress()
```

<a id="sym-1270352"></a>

## UE::Dataflow::FDataflowTickEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 497 · function

```
FText UE::Dataflow::FDataflowTickEvaluator::GetProgressMessage() const
```

Возвращает результат ProgressTracker.GetProgressMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает ProgressTracker.GetProgressMessage()
```

<a id="sym-1270353"></a>

## UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCompleted

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 502 · function

```
void UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCompleted()
```

AST · строки 502–512

```
506 Объявляет — FOnPostEvaluationFunction FunctionToCall = PostEvaluationFunction;
507 Вызывает Reset()
508 Если (FunctionToCall.IsSet())
510   Вызывает FunctionToCall(OwningContext)
```

<a id="sym-1270354"></a>

## UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCanceled

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 514 · function

```
void UE::Dataflow::FDataflowTickEvaluator::OnEvaluationCanceled()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает Reset()
```

<a id="sym-1270355"></a>

## UE::Dataflow::FDataflowTickEvaluator::Tick

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 519 · function

```
bool UE::Dataflow::FDataflowTickEvaluator::Tick(float DeltaTime)
```

AST · строки 519–575

```
521 Объявляет — constexpr double TickTimeBudget = 5.0;
523 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowTickEvaluator::Tick -- START")
525 Объявляет — const double StartTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
526 Объявляет — double CurrentTimeMs = StartTimeMs;
528 Объявляет — const int32 Total = NodeIndicesToEvaluate.Num();
529 Цикл с условием — while (!bIsCanceled && CompiledGraph && DataflowGraph)
531   Если (NextNodeCursor >= Total)
533     Вызывает OnEvaluationCompleted()
534     Выходит из ближайшего цикла или switch — break;
537   Объявляет — const FGuid NextNodeId = CompiledGraph->GetNodeId(NodeIndicesToEvaluate[NextNodeCursor]);
538   Если (TSharedPtr<const FDataflowNode> Node = DataflowGraph->FindBaseNode(NextNodeId))
540     Вызывает ProgressTracker.SetProgress((float)(NextNodeCursor + 1), (float)Total, Node->GetName())
542     Объявляет — const double StartEvalTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
544     Если (Node->EvaluateNode(OwningContext))
546       Если (Node->IsTerminal() && TerminalNodeEvaluatedFunction.IsSet())
548         Вызывает TerminalNodeEvaluatedFunction(OwningContext, *Node)
552     Объявляет — const double EndEvalTimeMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
554     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowTickEvaluator::Tick --     Node [%ls] : [%.3f ms]", *Node->GetName().ToString(), (float)(EndEvalTimeMs - StartEvalTimeMs))
556   Операция — NextNodeCursor++
559   Записывает в CurrentTimeMs значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64())
560   Если ((CurrentTimeMs - StartTimeMs) > TickTimeBudget)
562     Выходит из ближайшего цикла или switch — break;
566 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowTickEvaluator::Tick -- END : [%.3f ms]", (float)(CurrentTimeMs - StartTimeMs))
568 Если (bIsCanceled)
570   Вызывает OnEvaluationCanceled()
571   Возвращает false
574 Возвращает true
```

<a id="sym-1270356"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::FDataflowTaskGraphEvaluator

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 579 · function

```
UE::Dataflow::FDataflowTaskGraphEvaluator::FDataflowTaskGraphEvaluator(FContext & InOwningContext)
```

AST · строки 579–584

```
580 Инициализирует — : OwningContext(InOwningContext) , CancellationToken(MakeShared<UE::Tasks::FCancellationToken>()) , ProgressTracker(MakeShared<FThreadSafeProgressTracker>())
583 Пустое тело функции.
```

<a id="sym-1270357"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::Start

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 586 · function

```
void UE::Dataflow::FDataflowTaskGraphEvaluator::Start(const FDataflowEvaluatorParameters & InParams)
```

AST · строки 586–743

```
589 Объявляет — const int32 NumTasks = InParams.CompiledGraph->GetNumTasks();
591 Записывает в CancellationToken значение MakeShared<UE::Tasks::FCancellationToken>()
592 Объявляет — TArray<FTask> AllTasks;
593 Вызывает AllTasks.SetNum(NumTasks)
595 Объявляет — TSharedRef<const FGraph> DataflowGraph = InParams.CompiledGraph->GetSourceGraph();
600 Объявляет — const bool bUseDemandPull = (CVarUseDemandPullTaskGraph.GetValueOnGameThread() != 0);
601 Объявляет — FDemandPullSlice Slice;
602 Если (bUseDemandPull)
604   Объявляет — const TConstArrayView<FGuid> TargetView = InParams.NodeId.IsValid() ? MakeArrayView(&InParams.NodeId, 1) : TConstArrayView<FGuid>();
607   Вызывает ComputeDemandPullSlice(*InParams.CompiledGraph, OwningContext, TargetView, Slice)
614 Операция — struct FTaskBuild { int32 TaskIndex = INDEX_NONE; TArray<TWeakPtr<const FDataflowNode>> NodeWeakPtrs; TArray<int32> ParentTaskIds; }
620 Объявляет — TArray<FTaskBuild> TasksToLaunch;
621 Вызывает TasksToLaunch.Reserve(NumTasks)
623 Объявляет — TArray<FGuid> NodeIds;
624 Объявляет — TArray<int32> ParentTaskIds;
625 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
627   Вызывает InParams.CompiledGraph->GetTasksNodesAndDependencies(TaskIndex, NodeIds, ParentTaskIds)
629   Объявляет — TArray<TWeakPtr<const FDataflowNode>> NodeWeakPtrs;
630   Вызывает NodeWeakPtrs.Reserve(NodeIds.Num())
631   Перебор — for (const FGuid& NodeId : NodeIds)
633     Если (bUseDemandPull)
635       Объявляет — const int32 NodeIdx = InParams.CompiledGraph->FindNodeIndex(NodeId);
636       Если (NodeIdx == INDEX_NONE || !Slice.SliceMask[NodeIdx])
638         Переходит к следующей итерации — continue;
641     Если (TSharedPtr<const FDataflowNode> Node = DataflowGraph->FindBaseNode(NodeId))
643       Вызывает NodeWeakPtrs.Add(Node)
647   Если (NodeWeakPtrs.IsEmpty())
649     Переходит к следующей итерации — continue;
652   Вызывает TasksToLaunch.Add(FTaskBuild{ .TaskIndex = TaskIndex, .NodeWeakPtrs = MoveTemp(NodeWeakPtrs), .ParentTaskIds = ParentTaskIds, })
661 Объявляет — const int32 NumTasksToLaunch = TasksToLaunch.Num();
662 Объявляет — const float PerTaskProgress = (NumTasksToLaunch > 0) ? (1.f / (float)NumTasksToLaunch) : 0.f;
664 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FDataflowTaskGraphEvaluator::Start -- launching [%d / %d] tasks (DemandPull=%d)", NumTasksToLaunch, NumTasks, bUseDemandPull ? 1 : 0)
669 Объявляет — TArray<FTask> PreRequisites;
670 Перебор — for (FTaskBuild& Work : TasksToLaunch)
672   Вызывает PreRequisites.Reset()
673   Перебор — for (int32 ParentTaskId : Work.ParentTaskIds)
675     Если (AllTasks.IsValidIndex(ParentTaskId) && AllTasks[ParentTaskId].IsValid())
677       Вызывает PreRequisites.Add(AllTasks[ParentTaskId])
681   Объявляет — auto TaskBody = [NodeWeakPtrs = MoveTemp(Work.NodeWeakPtrs), CancellationToken = CancellationToken, PerTaskProgress, ProgressTracker = ProgressTracker, &OwningContext = OwningContext, OnTerminalNodeEvaluated = InParams.OnTerminalNodeEvaluated]() { UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- START"); const int32 NumNodes = NodeWeakPtrs.Num(); const float PerNodeProgress = (NumNodes > 0) ? (PerTaskProgress / (float)NumNodes) : 0; for (TWeakPtr<const FDataflowNode> NodeWeakPtr : NodeWeakPtrs) { if (TSharedPtr<const FDataflowNode> NodePtr = NodeWeakPtr.Pin()) { UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- EVALNODE [%ls]", *NodePtr->GetName().ToString()); ProgressTracker->AddProgress(PerNodeProgress, NodePtr->GetName()); if (NodePtr->EvaluateNode(OwningContext)) { // todo : may need to ensure this is running on the game thread once we can execute on aritrary threads if (NodePtr->IsTerminal() && OnTerminalNodeEvaluated.IsSet()) { OnTerminalNodeEvaluated(OwningContext, *NodePtr); } } } if (CancellationToken->IsCanceled()) { UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- CANCELLED"); break; } } UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- END"); };
714   Записывает в AllTasks[Work.TaskIndex] значение Dataflow::FSystem::Get().TaskGraph.LaunchGameThreadTask( TEXT("DataflowEvaluationTask"), MoveTemp(TaskBody), PreRequisites, CancellationToken)
721 Объявляет — TArray<FTask> CompletionPrereqs;
722 Вызывает CompletionPrereqs.Reserve(NumTasksToLaunch)
723 Перебор — for (const FTask& Task : AllTasks)
725   Если (Task.IsValid())
727     Вызывает CompletionPrereqs.Add(Task)
731 Объявляет — auto CompletionTaskBody = [OnPostEvaluation = InParams.OnPostEvaluation, &OwningContext = OwningContext]() { UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::PostEvalTask -- START"); if (OnPostEvaluation.IsSet()) { UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::PostEvalTask -- CALL"); OnPostEvaluation(OwningContext); } UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::PostEvalTask -- END"); };
741 Записывает в CompletionTask значение MakeShared<FTask>(Dataflow::FSystem::Get().TaskGraph.LaunchGameThreadTask( TEXT("DataflowCompletionTask"), MoveTemp(CompletionTaskBody), CompletionPrereqs))
```

<a id="sym-1270358"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::Start::__anon2ab141d70302

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 684 · function

```
UE::Dataflow::FDataflowTaskGraphEvaluator::Start::__anon2ab141d70302()
```

Лямбда AST · строки 684–712

```
682 Захват лямбды — [NodeWeakPtrs = MoveTemp(Work.NodeWeakPtrs), CancellationToken = CancellationToken, PerTaskProgress, ProgressTracker = ProgressTracker, &OwningContext = OwningContext, OnTerminalNodeEvaluated = InParams.OnTerminalNodeEvaluated]
685 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- START")
687 Объявляет — const int32 NumNodes = NodeWeakPtrs.Num();
688 Объявляет — const float PerNodeProgress = (NumNodes > 0) ? (PerTaskProgress / (float)NumNodes) : 0;
689 Перебор — for (TWeakPtr<const FDataflowNode> NodeWeakPtr : NodeWeakPtrs)
691   Если (TSharedPtr<const FDataflowNode> NodePtr = NodeWeakPtr.Pin())
693     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- EVALNODE [%ls]", *NodePtr->GetName().ToString())
694     Вызывает ProgressTracker->AddProgress(PerNodeProgress, NodePtr->GetName())
696     Если (NodePtr->EvaluateNode(OwningContext))
699       Если (NodePtr->IsTerminal() && OnTerminalNodeEvaluated.IsSet())
701         Вызывает OnTerminalNodeEvaluated(OwningContext, *NodePtr)
705   Если (CancellationToken->IsCanceled())
707     Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- CANCELLED")
708     Выходит из ближайшего цикла или switch — break;
711 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::Task -- END")
```

<a id="sym-1270359"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::Start::__anon2ab141d70402

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 732 · function

```
UE::Dataflow::FDataflowTaskGraphEvaluator::Start::__anon2ab141d70402()
```

Лямбда AST · строки 732–740

```
731 Захват лямбды — [OnPostEvaluation = InParams.OnPostEvaluation, &OwningContext = OwningContext]
733 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::PostEvalTask -- START")
734 Если (OnPostEvaluation.IsSet())
736   Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::PostEvalTask -- CALL")
737   Вызывает OnPostEvaluation(OwningContext)
739 Вызывает UE_LOGF(LogDataflowEvaluator, Verbose, "FContextEvaluator::PostEvalTask -- END")
```

<a id="sym-1270360"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::Cancel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 745 · function

```
void UE::Dataflow::FDataflowTaskGraphEvaluator::Cancel()
```

Передаёт управление CancellationToken->Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 745–748

```
747 Вызывает CancellationToken->Cancel()
```

<a id="sym-1270361"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::IsRunning

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 750 · function

```
bool UE::Dataflow::FDataflowTaskGraphEvaluator::IsRunning() const
```

AST · строки 750–753

```
752 Возвращает CompletionTask && !CompletionTask->IsCompleted()
```

<a id="sym-1270362"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 755 · function

```
float UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgress() const
```

Возвращает результат ProgressTracker->GetProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает ProgressTracker->GetProgress()
```

<a id="sym-1270363"></a>

## UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgressMessage

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowContextEvaluator.cpp, строка 760 · function

```
FText UE::Dataflow::FDataflowTaskGraphEvaluator::GetProgressMessage() const
```

Возвращает результат ProgressTracker->GetProgressMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает ProgressTracker->GetProgressMessage()
```

<a id="sym-1270364"></a>

## UE::Dataflow::RegisterDataflowConvertNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 15 · function

```
void UE::Dataflow::RegisterDataflowConvertNodes()
```

AST · строки 15–38

```
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertNumericTypesDataflowNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertVectorTypesDataflowNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertStringTypesDataflowNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertBoolTypesDataflowNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertTransformTypesDataflowNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertStringConvertibleTypesDataflowNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertSelectionTypesDataflowNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertSelectionTypesToIndexArrayDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertIndexToSelectionTypesDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertIndexArrayToSelectionTypesDataflowNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertVectorArrayTypesDataflowNode)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertNumericArrayTypesDataflowNode)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertStringArrayTypesDataflowNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertBoolArrayTypesDataflowNode)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertTransformArrayTypesDataflowNode)
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvertRotationDataflowNode)
```

<a id="sym-1270365"></a>

## FConvertNumericTypesDataflowNode::FConvertNumericTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 43 · function

```
FConvertNumericTypesDataflowNode::FConvertNumericTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 43–48

```
44 Инициализирует — : FDataflowNode(InParam, InGuid)
46 Вызывает RegisterInputConnection(&In)
47 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270366"></a>

## FConvertNumericTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 50 · function

```
void FConvertNumericTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 50–57

```
52 Если (Output->IsA(&Out))
54   Объявляет — const double InValue = GetValue(Context, &In);
55   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270367"></a>

## FConvertVectorTypesDataflowNode::FConvertVectorTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 61 · function

```
FConvertVectorTypesDataflowNode::FConvertVectorTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 61–66

```
62 Инициализирует — : FDataflowNode(InParam, InGuid)
64 Вызывает RegisterInputConnection(&In)
65 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270368"></a>

## FConvertVectorTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 68 · function

```
void FConvertVectorTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 68–75

```
70 Если (Output->IsA(&Out))
72   Объявляет — const FVector4 InValue = GetValue(Context, &In);
73   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270369"></a>

## FConvertStringTypesDataflowNode::FConvertStringTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 79 · function

```
FConvertStringTypesDataflowNode::FConvertStringTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 79–84

```
80 Инициализирует — : FDataflowNode(InParam, InGuid)
82 Вызывает RegisterInputConnection(&In)
83 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270370"></a>

## FConvertStringTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 86 · function

```
void FConvertStringTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 86–93

```
88 Если (Output->IsA(&Out))
90   Объявляет — const FString InValue = GetValue(Context, &In);
91   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270371"></a>

## FConvertBoolTypesDataflowNode::FConvertBoolTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 97 · function

```
FConvertBoolTypesDataflowNode::FConvertBoolTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 97–102

```
98 Инициализирует — : FDataflowNode(InParam, InGuid)
100 Вызывает RegisterInputConnection(&In)
101 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270372"></a>

## FConvertBoolTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 104 · function

```
void FConvertBoolTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 104–111

```
106 Если (Output->IsA(&Out))
108   Объявляет — const bool InValue = GetValue(Context, &In);
109   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270373"></a>

## FConvertTransformTypesDataflowNode::FConvertTransformTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 115 · function

```
FConvertTransformTypesDataflowNode::FConvertTransformTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 115–120

```
116 Инициализирует — : FDataflowNode(InParam, InGuid)
118 Вызывает RegisterInputConnection(&In)
119 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270374"></a>

## FConvertTransformTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 122 · function

```
void FConvertTransformTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 122–129

```
124 Если (Output->IsA(&Out))
126   Объявляет — const FTransform InValue = GetValue(Context, &In);
127   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270375"></a>

## FConvertStringConvertibleTypesDataflowNode::FConvertStringConvertibleTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 133 · function

```
FConvertStringConvertibleTypesDataflowNode::FConvertStringConvertibleTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 133–138

```
134 Инициализирует — : FDataflowNode(InParam, InGuid)
136 Вызывает RegisterInputConnection(&In)
137 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270376"></a>

## FConvertStringConvertibleTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 140 · function

```
void FConvertStringConvertibleTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 140–147

```
142 Если (Output->IsA(&Out))
144   Объявляет — const FString InValue = GetValue(Context, &In);
145   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270377"></a>

## FConvertUObjectConvertibleTypesDataflowNode::FConvertUObjectConvertibleTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 151 · function

```
FConvertUObjectConvertibleTypesDataflowNode::FConvertUObjectConvertibleTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 151–156

```
152 Инициализирует — : FDataflowNode(InParam, InGuid)
154 Вызывает RegisterInputConnection(&In)
155 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270378"></a>

## FConvertUObjectConvertibleTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 158 · function

```
void FConvertUObjectConvertibleTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 158–165

```
160 Если (Output->IsA(&Out))
162   Объявляет — const TObjectPtr<UObject> InValue = GetValue(Context, &In);
163   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270379"></a>

## FConvertSelectionTypesDataflowNode::FConvertSelectionTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 169 · function

```
FConvertSelectionTypesDataflowNode::FConvertSelectionTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 169–176

```
170 Инициализирует — : FDataflowNode(InParam, InGuid)
172 Вызывает RegisterInputConnection(&Collection)
173 Вызывает RegisterInputConnection(&In)
174 Вызывает RegisterOutputConnection(&Collection, &Collection)
175 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270380"></a>

## FConvertSelectionTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 178 · function

```
void FConvertSelectionTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 178–392

```
180 Если (Output->IsA(&Out))
182   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
183   Объявляет — const FDataflowSelection InValue = GetValue(Context, &In);
185   Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
187   Объявляет — const FDataflowInput* SelectionInput = FindInput(&In);
188   Если (SelectionInput)
190     Если (SelectionInput->IsType<FDataflowTransformSelection>())
192       Если (Output && Output->IsType<FDataflowFaceSelection>())
194         Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertTransformSelectionToFaceSelection(InValue.AsArray());
196         Объявляет — FDataflowFaceSelection NewSelection;
197         Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
199         Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
201       Иначе
201         Если (Output && Output->IsType<FDataflowVertexSelection>())
203           Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertTransformSelectionToVertexSelection(InValue.AsArray());
205           Объявляет — FDataflowVertexSelection NewSelection;
206           Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
208           Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
210         Иначе
210           Если (Output && Output->IsType<FDataflowGeometrySelection>())
212             Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertTransformSelectionToGeometrySelection(InValue.AsArray());
214             Объявляет — FDataflowGeometrySelection NewSelection;
215             Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
217             Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
219           Иначе
219             Если (Output && Output->IsType<FDataflowCurveSelection>())
221               Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertTransformSelectionToCurveSelection(InValue.AsArray());
223               Объявляет — FDataflowCurveSelection NewSelection;
224               Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
226               Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
229     Иначе
229       Если (SelectionInput->IsType<FDataflowFaceSelection>())
231         Если (Output && Output->IsType<FDataflowTransformSelection>())
233           Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertFaceSelectionToTransformSelection(InValue.AsArray(), bAllElementsMustBeSelected);
235           Объявляет — FDataflowTransformSelection NewSelection;
236           Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
238           Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
240         Иначе
240           Если (Output && Output->IsType<FDataflowVertexSelection>())
242             Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertFaceSelectionToVertexSelection(InValue.AsArray());
244             Объявляет — FDataflowVertexSelection NewSelection;
245             Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
247             Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
249           Иначе
249             Если (Output && Output->IsType<FDataflowGeometrySelection>())
251               Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertFaceSelectionToGeometrySelection(InValue.AsArray(), bAllElementsMustBeSelected);
253               Объявляет — FDataflowGeometrySelection NewSelection;
254               Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
256               Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
258             Иначе
258               Если (Output && Output->IsType<FDataflowCurveSelection>())
260                 Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertFaceSelectionToCurveSelection(InValue.AsArray(), bAllElementsMustBeSelected);
262                 Объявляет — FDataflowCurveSelection NewSelection;
263                 Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
265                 Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
268       Иначе
268         Если (SelectionInput->IsType<FDataflowVertexSelection>())
270           Если (Output && Output->IsType<FDataflowTransformSelection>())
272             Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertVertexSelectionToTransformSelection(InValue.AsArray(), bAllElementsMustBeSelected);
274             Объявляет — FDataflowTransformSelection NewSelection;
275             Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
277             Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
279           Иначе
279             Если (Output && Output->IsType<FDataflowFaceSelection>())
281               Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertVertexSelectionToFaceSelection(InValue.AsArray(), bAllElementsMustBeSelected);
283               Объявляет — FDataflowFaceSelection NewSelection;
284               Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
286               Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
288             Иначе
288               Если (Output && Output->IsType<FDataflowGeometrySelection>())
290                 Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertVertexSelectionToGeometrySelection(InValue.AsArray(), bAllElementsMustBeSelected);
292                 Объявляет — FDataflowGeometrySelection NewSelection;
293                 Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
295                 Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
297               Иначе
297                 Если (Output && Output->IsType<FDataflowCurveSelection>())
299                   Объявляет — TBitArray<> SelectedCurves;
300                   Вызывает TransformSelectionFacade.ConvertVertexSelectionToCurveSelection(InValue.GetBitArray(), bAllElementsMustBeSelected, SelectedCurves)
302                   Объявляет — FDataflowCurveSelection NewSelection;
303                   Вызывает NewSelection.SetFromBitArray(MoveTemp(SelectedCurves))
305                   Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
308         Иначе
308           Если (SelectionInput->IsType<FDataflowGeometrySelection>())
310             Если (Output && Output->IsType<FDataflowTransformSelection>())
312               Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertGeometrySelectionToTransformSelection(InValue.AsArray());
314               Объявляет — FDataflowTransformSelection NewSelection;
315               Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
317               Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
319             Иначе
319               Если (Output && Output->IsType<FDataflowFaceSelection>())
321                 Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertGeometrySelectionToFaceSelection(InValue.AsArray());
323                 Объявляет — FDataflowFaceSelection NewSelection;
324                 Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
326                 Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
328               Иначе
328                 Если (Output && Output->IsType<FDataflowVertexSelection>())
330                   Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertGeometrySelectionToVertexSelection(InValue.AsArray());
332                   Объявляет — FDataflowVertexSelection NewSelection;
333                   Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
335                   Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
337                 Иначе
337                   Если (Output && Output->IsType<FDataflowCurveSelection>())
339                     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertGeometrySelectionToCurveSelection(InValue.AsArray());
341                     Объявляет — FDataflowCurveSelection NewSelection;
342                     Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
344                     Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
347           Иначе
347             Если (SelectionInput->IsType<FDataflowCurveSelection>())
349               Если (Output && Output->IsType<FDataflowTransformSelection>())
351                 Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertCurveSelectionToTransformSelection(InValue.AsArray(), bAllElementsMustBeSelected);
353                 Объявляет — FDataflowTransformSelection NewSelection;
354                 Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
356                 Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
358               Иначе
358                 Если (Output && Output->IsType<FDataflowFaceSelection>())
360                   Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertCurveSelectionToFaceSelection(InValue.AsArray());
362                   Объявляет — FDataflowFaceSelection NewSelection;
363                   Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
365                   Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
367                 Иначе
367                   Если (Output && Output->IsType<FDataflowVertexSelection>())
369                     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertCurveSelectionToVertexSelection(InValue.AsArray());
371                     Объявляет — FDataflowVertexSelection NewSelection;
372                     Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
374                     Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
376                   Иначе
376                     Если (Output && Output->IsType<FDataflowGeometrySelection>())
378                       Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.ConvertCurveSelectionToGeometrySelection(InValue.AsArray(), bAllElementsMustBeSelected);
380                       Объявляет — FDataflowGeometrySelection NewSelection;
381                       Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
383                       Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
388 Иначе
388   Если (Output->IsA(&Collection))
390     Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-1270381"></a>

## UE::Private::DataflowConvertNodesLocal::SetMatchingSelectionHelper

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 399 · function

```
bool UE::Private::DataflowConvertNodesLocal::SetMatchingSelectionHelper(const TArray<int32> & SelectionArr,const FManagedArrayCollection & InCollection,UE::Dataflow::FContext & Context,const FDataflowOutput * Output,const FDataflowSelectionTypes * OutMemberPtr,const FDataflowNode * ThisNode)
```

AST · строки 399–411

```
403 Если (Output && Output->IsType<DataflowSelectionType>())
405   Объявляет — DataflowSelectionType NewSelection;
406   Вызывает NewSelection.InitFromArray(InCollection, SelectionArr)
407   Вызывает ThisNode->SetValue(Context, MoveTemp(NewSelection), OutMemberPtr)
408   Возвращает true
410 Возвращает false
```

<a id="sym-1270382"></a>

## UE::Private::DataflowConvertNodesLocal::SetMatchingSelection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 413 · function

```
bool UE::Private::DataflowConvertNodesLocal::SetMatchingSelection(const TArray<int32> & SelectionArr,const FManagedArrayCollection & InCollection,UE::Dataflow::FContext & Context,const FDataflowOutput * Output,const FDataflowSelectionTypes * OutMemberPtr,const FDataflowNode * ThisNode)
```

AST · строки 413–422

```
417 Возвращает SetMatchingSelectionHelper<FDataflowTransformSelection>(SelectionArr, InCollection, Context, Output, OutMemberPtr, ThisNode) || SetMatchingSelectionHelper<FDataflowGeometrySelection>(SelectionArr, InCollection, Context, Output, OutMemberPtr, ThisNode) || SetMatchingSelectionHelper<FDataflowFaceSelection>(SelectionArr, InCollection, Context, Output, OutMemberPtr, ThisNode) || SetMatchingSelectionHelper<FDataflowVertexSelection>(SelectionArr, InCollection, Context, Output, OutMemberPtr, ThisNode) || SetMatchingSelectionHelper<FDataflowCurveSelection>(SelectionArr, InCollection, Context, Output, OutMemberPtr, ThisNode)
```

<a id="sym-1270383"></a>

## FConvertIndexArrayToSelectionTypesDataflowNode::FConvertIndexArrayToSelectionTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 425 · function

```
FConvertIndexArrayToSelectionTypesDataflowNode::FConvertIndexArrayToSelectionTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 425–432

```
426 Инициализирует — : FDataflowNode(InParam, InGuid)
428 Вызывает RegisterInputConnection(&Collection)
429 Вызывает RegisterInputConnection(&In)
430 Вызывает RegisterOutputConnection(&Collection, &Collection)
431 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270384"></a>

## FConvertIndexArrayToSelectionTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 435 · function

```
void FConvertIndexArrayToSelectionTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 435–452

```
437 Если (Output->IsA(&Out))
439   Объявляет — const bool bHasValidCollection = IsConnected(&Collection);
440   Если (!bHasValidCollection)
442     Вызывает Context.Warning(TEXT("Indices cannot be converted to a valid selection without a connected Collection"), this)
444   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
445   Вызывает UE::Private::DataflowConvertNodesLocal::SetMatchingSelection( bHasValidCollection ? GetValue(Context, &In) : TArray<int32>(), InCollection, Context, Output, &Out, this)
448 Иначе
448   Если (Output->IsA(&Collection))
450     Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-1270385"></a>

## FConvertIndexToSelectionTypesDataflowNode::FConvertIndexToSelectionTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 454 · function

```
FConvertIndexToSelectionTypesDataflowNode::FConvertIndexToSelectionTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 454–461

```
455 Инициализирует — : FDataflowNode(InParam, InGuid)
457 Вызывает RegisterInputConnection(&Collection)
458 Вызывает RegisterInputConnection(&In)
459 Вызывает RegisterOutputConnection(&Collection, &Collection)
460 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270386"></a>

## FConvertIndexToSelectionTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 464 · function

```
void FConvertIndexToSelectionTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 464–486

```
466 Если (Output->IsA(&Out))
468   Объявляет — TArray<int32> InValueArr;
469   Объявляет — const bool bHasValidCollection = IsConnected(&Collection);
470   Если (bHasValidCollection)
472     Объявляет — int32 InValue = GetValue(Context, &In);
473     Вызывает InValueArr.Add(InValue)
475   Иначе
477     Вызывает Context.Warning(TEXT("Index cannot be converted to a valid selection without a connected Collection"), this)
479   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
480   Вызывает UE::Private::DataflowConvertNodesLocal::SetMatchingSelection(InValueArr, InCollection, Context, Output, &Out, this)
482 Иначе
482   Если (Output->IsA(&Collection))
484     Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-1270387"></a>

## FConvertSelectionTypesToIndexArrayDataflowNode::FConvertSelectionTypesToIndexArrayDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 491 · function

```
FConvertSelectionTypesToIndexArrayDataflowNode::FConvertSelectionTypesToIndexArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 491–496

```
492 Инициализирует — : FDataflowNode(InParam, InGuid)
494 Вызывает RegisterInputConnection(&In)
495 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270388"></a>

## FConvertSelectionTypesToIndexArrayDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 498 · function

```
void FConvertSelectionTypesToIndexArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 498–507

```
500 Если (Output->IsA(&Out))
502   Объявляет — const FDataflowSelection InValue = GetValue(Context, &In);
503   Объявляет — TArray<int32> NewSelection;
504   Вызывает InValue.AsArray(NewSelection)
505   Вызывает SetValue(Context, MoveTemp(NewSelection), &Out)
```

<a id="sym-1270389"></a>

## FConvertVectorArrayTypesDataflowNode::FConvertVectorArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 511 · function

```
FConvertVectorArrayTypesDataflowNode::FConvertVectorArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 511–516

```
512 Инициализирует — : FDataflowNode(InParam, InGuid)
514 Вызывает RegisterInputConnection(&In)
515 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270390"></a>

## FConvertVectorArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 518 · function

```
void FConvertVectorArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 518–525

```
520 Если (Output->IsA(&Out))
522   Объявляет — const TArray<FVector4> InValue = GetValue(Context, &In);
523   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270391"></a>

## FConvertNumericArrayTypesDataflowNode::FConvertNumericArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 529 · function

```
FConvertNumericArrayTypesDataflowNode::FConvertNumericArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 529–534

```
530 Инициализирует — : FDataflowNode(InParam, InGuid)
532 Вызывает RegisterInputConnection(&In)
533 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270392"></a>

## FConvertNumericArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 536 · function

```
void FConvertNumericArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 536–543

```
538 Если (Output->IsA(&Out))
540   Объявляет — const TArray<double> InValue = GetValue(Context, &In);
541   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270393"></a>

## FConvertStringArrayTypesDataflowNode::FConvertStringArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 547 · function

```
FConvertStringArrayTypesDataflowNode::FConvertStringArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 547–552

```
548 Инициализирует — : FDataflowNode(InParam, InGuid)
550 Вызывает RegisterInputConnection(&In)
551 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270394"></a>

## FConvertStringArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 554 · function

```
void FConvertStringArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 554–561

```
556 Если (Output->IsA(&Out))
558   Объявляет — const TArray<FString> InValue = GetValue(Context, &In);
559   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270395"></a>

## FConvertBoolArrayTypesDataflowNode::FConvertBoolArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 565 · function

```
FConvertBoolArrayTypesDataflowNode::FConvertBoolArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 565–570

```
566 Инициализирует — : FDataflowNode(InParam, InGuid)
568 Вызывает RegisterInputConnection(&In)
569 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270396"></a>

## FConvertBoolArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 572 · function

```
void FConvertBoolArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 572–579

```
574 Если (Output->IsA(&Out))
576   Объявляет — const TArray<bool> InValue = GetValue(Context, &In);
577   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270397"></a>

## FConvertTransformArrayTypesDataflowNode::FConvertTransformArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 583 · function

```
FConvertTransformArrayTypesDataflowNode::FConvertTransformArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 583–588

```
584 Инициализирует — : FDataflowNode(InParam, InGuid)
586 Вызывает RegisterInputConnection(&In)
587 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270398"></a>

## FConvertTransformArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 590 · function

```
void FConvertTransformArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 590–597

```
592 Если (Output->IsA(&Out))
594   Объявляет — const TArray<FTransform> InValue = GetValue(Context, &In);
595   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270399"></a>

## FConvertRotationDataflowNode::FConvertRotationDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 601 · function

```
FConvertRotationDataflowNode::FConvertRotationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 601–606

```
602 Инициализирует — : FDataflowNode(InParam, InGuid)
604 Вызывает RegisterInputConnection(&In)
605 Вызывает RegisterOutputConnection(&Out)
```

<a id="sym-1270400"></a>

## FConvertRotationDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.cpp, строка 608 · function

```
void FConvertRotationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Output) const
```

AST · строки 608–615

```
610 Если (Output->IsA(&Out))
612   Объявляет — const FRotator InValue = GetValue(Context, &In);
613   Вызывает SetValue(Context, InValue, &Out)
```

<a id="sym-1270401"></a>

## FConvertNumericTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 43 · prototype

```
void FConvertNumericTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270366)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270402"></a>

## FConvertNumericTypesDataflowNode::FConvertNumericTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 47 · prototype

```
FConvertNumericTypesDataflowNode::FConvertNumericTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270365)

<a id="sym-1270403"></a>

## FConvertVectorTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 70 · prototype

```
void FConvertVectorTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270368)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270404"></a>

## FConvertVectorTypesDataflowNode::FConvertVectorTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 74 · prototype

```
FConvertVectorTypesDataflowNode::FConvertVectorTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270367)

<a id="sym-1270405"></a>

## FConvertStringTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 97 · prototype

```
void FConvertStringTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270370)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270406"></a>

## FConvertStringTypesDataflowNode::FConvertStringTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 101 · prototype

```
FConvertStringTypesDataflowNode::FConvertStringTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270369)

<a id="sym-1270407"></a>

## FConvertBoolTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 123 · prototype

```
void FConvertBoolTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270372)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270408"></a>

## FConvertBoolTypesDataflowNode::FConvertBoolTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 127 · prototype

```
FConvertBoolTypesDataflowNode::FConvertBoolTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270371)

<a id="sym-1270409"></a>

## FConvertTransformTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 149 · prototype

```
void FConvertTransformTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270374)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270410"></a>

## FConvertTransformTypesDataflowNode::FConvertTransformTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 153 · prototype

```
FConvertTransformTypesDataflowNode::FConvertTransformTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270373)

<a id="sym-1270411"></a>

## FConvertStringConvertibleTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 176 · prototype

```
void FConvertStringConvertibleTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270376)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270412"></a>

## FConvertStringConvertibleTypesDataflowNode::FConvertStringConvertibleTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 180 · prototype

```
FConvertStringConvertibleTypesDataflowNode::FConvertStringConvertibleTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270375)

<a id="sym-1270413"></a>

## FConvertUObjectConvertibleTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 202 · prototype

```
void FConvertUObjectConvertibleTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270378)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270414"></a>

## FConvertUObjectConvertibleTypesDataflowNode::FConvertUObjectConvertibleTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 206 · prototype

```
FConvertUObjectConvertibleTypesDataflowNode::FConvertUObjectConvertibleTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270377)

<a id="sym-1270415"></a>

## FConvertSelectionTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 238 · prototype

```
void FConvertSelectionTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270380)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270416"></a>

## FConvertSelectionTypesDataflowNode::FConvertSelectionTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 242 · prototype

```
FConvertSelectionTypesDataflowNode::FConvertSelectionTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270379)

<a id="sym-1270417"></a>

## FConvertSelectionTypesToIndexArrayDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 265 · prototype

```
void FConvertSelectionTypesToIndexArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270388)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270418"></a>

## FConvertSelectionTypesToIndexArrayDataflowNode::FConvertSelectionTypesToIndexArrayDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 269 · prototype

```
FConvertSelectionTypesToIndexArrayDataflowNode::FConvertSelectionTypesToIndexArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270387)

<a id="sym-1270419"></a>

## FConvertIndexToSelectionTypesDataflowNode::FConvertIndexToSelectionTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 282 · prototype

```
FConvertIndexToSelectionTypesDataflowNode::FConvertIndexToSelectionTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270385)

<a id="sym-1270420"></a>

## FConvertIndexToSelectionTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 299 · prototype

```
void FConvertIndexToSelectionTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270386)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270421"></a>

## FConvertIndexArrayToSelectionTypesDataflowNode::FConvertIndexArrayToSelectionTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 313 · prototype

```
FConvertIndexArrayToSelectionTypesDataflowNode::FConvertIndexArrayToSelectionTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270383)

<a id="sym-1270422"></a>

## FConvertIndexArrayToSelectionTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 330 · prototype

```
void FConvertIndexArrayToSelectionTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270384)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270423"></a>

## FConvertVectorArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 354 · prototype

```
void FConvertVectorArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270390)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270424"></a>

## FConvertVectorArrayTypesDataflowNode::FConvertVectorArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 358 · prototype

```
FConvertVectorArrayTypesDataflowNode::FConvertVectorArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270389)

<a id="sym-1270425"></a>

## FConvertNumericArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 380 · prototype

```
void FConvertNumericArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270392)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270426"></a>

## FConvertNumericArrayTypesDataflowNode::FConvertNumericArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 384 · prototype

```
FConvertNumericArrayTypesDataflowNode::FConvertNumericArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270391)

<a id="sym-1270427"></a>

## FConvertStringArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 406 · prototype

```
void FConvertStringArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270394)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270428"></a>

## FConvertStringArrayTypesDataflowNode::FConvertStringArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 410 · prototype

```
FConvertStringArrayTypesDataflowNode::FConvertStringArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270393)

<a id="sym-1270429"></a>

## FConvertBoolArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 432 · prototype

```
void FConvertBoolArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270396)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270430"></a>

## FConvertBoolArrayTypesDataflowNode::FConvertBoolArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 436 · prototype

```
FConvertBoolArrayTypesDataflowNode::FConvertBoolArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270395)

<a id="sym-1270431"></a>

## FConvertTransformArrayTypesDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 458 · prototype

```
void FConvertTransformArrayTypesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270398)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270432"></a>

## FConvertTransformArrayTypesDataflowNode::FConvertTransformArrayTypesDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 462 · prototype

```
FConvertTransformArrayTypesDataflowNode::FConvertTransformArrayTypesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270397)

<a id="sym-1270433"></a>

## FConvertRotationDataflowNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 485 · prototype

```
void FConvertRotationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270400)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270434"></a>

## FConvertRotationDataflowNode::FConvertRotationDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 489 · prototype

```
FConvertRotationDataflowNode::FConvertRotationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270399)

<a id="sym-1270435"></a>

## UE::Dataflow::RegisterDataflowConvertNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowConvertNodes.h, строка 494 · prototype

```
void UE::Dataflow::RegisterDataflowConvertNodes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270364)

<a id="sym-1270436"></a>

## IDataflowCoreModule::StartupModule

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreModule.cpp, строка 12 · function

```
void IDataflowCoreModule::StartupModule()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-1270437"></a>

## IDataflowCoreModule::ShutdownModule

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreModule.cpp, строка 15 · function

```
void IDataflowCoreModule::ShutdownModule()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1270438"></a>

## IDataflowCoreModule::StartupModule

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreModule.h, строка 21 · prototype

```
void IDataflowCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270436)

<a id="sym-1270439"></a>

## IDataflowCoreModule::ShutdownModule

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreModule.h, строка 23 · prototype

```
void IDataflowCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270437)

<a id="sym-1270440"></a>

## IDataflowCoreModule::SupportsDynamicReloading

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreModule.h, строка 25 · function

```
bool IDataflowCoreModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-1270441"></a>

## UE::Dataflow::RegisterDataflowCoreColors

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodeAndPinTypeColors.cpp, строка 10 · function

```
void UE::Dataflow::RegisterDataflowCoreColors()
```

AST · строки 10–80

```
12 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
13 Объявляет — static const float CDefaultWireThickness = 1.5f;
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Math", FLinearColor(0.453125f, 0.453125f, 0.453125f), CDefaultNodeBodyTintColor)
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Image", FLinearColor(0.f, 0.4f, 0.8f), CDefaultNodeBodyTintColor)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("bool", FLinearColor(0.300000f, 0.0f, 0.0f, 1.0f), CDefaultWireThickness)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("uint8", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("uint16", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("uint32", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("uint64", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("int8", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("int16", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("int32", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("int64", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("float", FLinearColor(0.357667f, 1.0f, 0.060000f, 1.0f), CDefaultWireThickness)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("double", FLinearColor(0.039216f, 0.666667f, 0.0f, 1.0f), CDefaultWireThickness)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FName", FLinearColor(0.607717f, 0.224984f, 1.0f, 1.0f), CDefaultWireThickness)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FString", FLinearColor(1.0f, 0.0f, 0.660537f, 1.0f), CDefaultWireThickness)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FText", FLinearColor(0.8f, 0.2f, 0.4f, 1.0f), CDefaultWireThickness)
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FVector2D", FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f), CDefaultWireThickness)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FVector", FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f), CDefaultWireThickness)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FVector4", FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f), CDefaultWireThickness)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FVector2f", FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f), CDefaultWireThickness)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FVector3f", FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f), CDefaultWireThickness)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FVector4f", FLinearColor(1.0f, 0.591255f, 0.016512f, 1.0f), CDefaultWireThickness)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FQuat", FLinearColor(1.f, 0.591255f, 0.016512f), CDefaultWireThickness)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FQuat4f", FLinearColor(1.f, 0.591255f, 0.016512f), CDefaultWireThickness)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FLinearColor", FLinearColor(1.f, 0.591255f, 0.016512f), CDefaultWireThickness)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FIntPoint", FLinearColor(1.f, 0.591255f, 0.016512f), CDefaultWireThickness)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FIntVector3", FLinearColor(1.f, 0.591255f, 0.016512f), CDefaultWireThickness)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FIntVector4", FLinearColor(1.f, 0.591255f, 0.016512f), CDefaultWireThickness)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FRotator", FLinearColor(0.353393f, 0.454175f, 1.0f, 1.0f), CDefaultWireThickness)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FTransform", FLinearColor(1.0f, 0.172585f, 0.0f, 1.0f), CDefaultWireThickness)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowTransformSelection", FLinearColor(0.83077f, 0.361307f, 0.003035f, 1.0f), CDefaultWireThickness)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowVertexSelection", FLinearColor(0.83077f, 0.361307f, 0.003035f, 1.0f), CDefaultWireThickness)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowFaceSelection", FLinearColor(0.83077f, 0.361307f, 0.003035f, 1.0f), CDefaultWireThickness)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowGeometrySelection", FLinearColor(0.83077f, 0.361307f, 0.003035f, 1.0f), CDefaultWireThickness)
59 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowCurvesSelection", FLinearColor(0.83077f, 0.361307f, 0.003035f, 1.0f), CDefaultWireThickness)
60 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowMaterialSelection", FLinearColor(0.3f, 0.3f, 0.3f, 1.0f), CDefaultWireThickness)
62 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowAnyType", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowAllTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowNumericTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowVectorTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowStringTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowBoolTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowTransformTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowStringConvertibleTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
70 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowUObjectConvertibleTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
71 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowSelectionTypes", FLinearColor(0.83077f, 0.361307f, 0.003035f, 1.0f), CDefaultWireThickness)
73 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowVectorArrayTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
74 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowNumericArrayTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
75 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowStringArrayTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
76 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowBoolArrayTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
77 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowTransformArrayTypes", FLinearColor(0.220000f, 0.195800f, 0.195800f, 1.0f), CDefaultWireThickness)
79 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowImage", FLinearColor(0.382609f, 0.047687f, 0.047687f, 1.0f), CDefaultWireThickness)
```

<a id="sym-1270442"></a>

## UE::Dataflow::RegisterDataflowCoreColors

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodeAndPinTypeColors.h, строка 7 · prototype

```
void UE::Dataflow::RegisterDataflowCoreColors()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270441)

<a id="sym-1270443"></a>

## UE::Dataflow::RegisterCoreNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 11 · function

```
void UE::Dataflow::RegisterCoreNodes()
```

AST · строки 11–18

```
13 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowReRouteNode)
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowBranchNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSelectNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPrintNode)
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowForceDependencyNode)
```

<a id="sym-1270444"></a>

## FDataflowReRouteNode::FDataflowReRouteNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 21 · function

```
FDataflowReRouteNode::FDataflowReRouteNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 21–31

```
22 Инициализирует — : Super(Param, InGuid)
24 Объявляет — static const FName MainTypeGroup("Main");
26 Вызывает RegisterInputConnection(&Value) .SetTypeDependencyGroup(MainTypeGroup)
28 Вызывает RegisterOutputConnection(&Value) .SetPassthroughInput(&Value) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-1270445"></a>

## FDataflowReRouteNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 33 · function

```
void FDataflowReRouteNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

Передаёт управление ForwardInput с аргументами Context, &Value, &Value. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает ForwardInput(Context, &Value, &Value)
```

<a id="sym-1270446"></a>

## FDataflowBranchNode::FDataflowBranchNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 38 · function

```
FDataflowBranchNode::FDataflowBranchNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 38–50

```
39 Инициализирует — : Super(Param, InGuid)
41 Объявляет — static const FName MainTypeGroup("Main");
43 Вызывает RegisterInputConnection(&TrueValue) .SetTypeDependencyGroup(MainTypeGroup)
45 Вызывает RegisterInputConnection(&FalseValue) .SetTypeDependencyGroup(MainTypeGroup)
47 Вызывает RegisterInputConnection(&bCondition)
48 Вызывает RegisterOutputConnection(&Result) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-1270447"></a>

## FDataflowBranchNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 52 · function

```
void FDataflowBranchNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 52–68

```
54 Если (Out->IsA(&Result))
56   Объявляет — const bool InCondition = GetValue<bool>(Context, &bCondition);
57   Объявляет — const void* SelectedInputReference = InCondition ? &TrueValue : &FalseValue;
58   Если (IsConnected(SelectedInputReference))
60     Вызывает ForwardInput(Context, SelectedInputReference, &Result)
62   Иначе
65     Вызывает Out->SetNullValue(Context)
```

<a id="sym-1270448"></a>

## FDataflowSelectNode::FDataflowSelectNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 72 · function

```
FDataflowSelectNode::FDataflowSelectNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 72–85

```
73 Инициализирует — : Super(Param, InGuid)
76 Вызывает RegisterInputConnection(&SelectedIndex)
77 Цикл — for (int32 Index = 0; Index < NumInitialInputs; ++Index)
79   Вызывает AddPins()
81 Вызывает RegisterOutputConnection(&Result) .SetPassthroughInput(GetConnectionReference(0)) .SetTypeDependencyGroup(MainTypeGroup)
84 Вызывает check(NumRequiredDataflowInputs + NumInitialInputs == GetNumInputs())
```

<a id="sym-1270449"></a>

## FDataflowSelectNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 87 · function

```
void FDataflowSelectNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 87–106

```
89 Если (Out->IsA(&Result))
91   Объявляет — const int32 InSelectedIndex = GetValue<int32>(Context, &SelectedIndex);
92   Если (Inputs.IsValidIndex(InSelectedIndex))
94     Объявляет — const UE::Dataflow::TConnectionReference<FDataflowAnyType> SelectedInputReference = GetConnectionReference(InSelectedIndex);
95     Если (IsConnected(SelectedInputReference))
97       Вызывает ForwardInput(Context, SelectedInputReference, &Result)
99     Иначе
102       Вызывает Out->SetNullValue(Context)
```

<a id="sym-1270450"></a>

## FDataflowSelectNode::AddPins

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 108 · function

```
TArray<UE::Dataflow::FPin> FDataflowSelectNode::AddPins()
```

AST · строки 108–124

```
110 Объявляет — const int32 Index = Inputs.AddDefaulted();
111 Объявляет — FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
112 Если (Index > 0)
115   Объявляет — FDataflowInput* const Input0 = FindInput(GetConnectionReference(0));
116   Вызывает check(Input0)
117   Вызывает SetConnectionConcreteType(&Input, Input0->GetType(), MainTypeGroup)
119 Иначе
121   Вызывает Input.SetTypeDependencyGroup(MainTypeGroup)
123 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-1270451"></a>

## FDataflowSelectNode::GetPinsToRemove

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 126 · function

```
TArray<UE::Dataflow::FPin> FDataflowSelectNode::GetPinsToRemove() const
```

AST · строки 126–135

```
128 Объявляет — const int32 Index = Inputs.Num() - 1;
129 Вызывает check(Inputs.IsValidIndex(Index))
130 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
132   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
134 Возвращает Super::GetPinsToRemove()
```

<a id="sym-1270452"></a>

## FDataflowSelectNode::OnPinRemoved

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 137 · function

```
void FDataflowSelectNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 137–150

```
139 Объявляет — const int32 Index = Inputs.Num() - 1;
140 Вызывает check(Inputs.IsValidIndex(Index))
141 Ветка препроцессора — #if DO_CHECK
142   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
143   Вызывает check(Input)
144   Вызывает check(Input->GetName() == Pin.Name)
145   Вызывает check(Input->GetType() == Pin.Type)
147 Вызывает Inputs.SetNum(Index)
149 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-1270453"></a>

## FDataflowSelectNode::PostSerialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 152 · function

```
void FDataflowSelectNode::PostSerialize(const FArchive & Ar)
```

AST · строки 152–191

```
154 Если (Ar.IsLoading())
156   Вызывает check(Inputs.Num() >= NumInitialInputs)
157   Цикл — for (int32 Index = 0; Index < NumInitialInputs; ++Index)
159     Вызывает check(FindInput(GetConnectionReference(Index)))
162   Цикл — for (int32 Index = NumInitialInputs; Index < Inputs.Num(); ++Index)
164     Объявляет — FDataflowInput& Input = FindOrRegisterInputArrayConnection(GetConnectionReference(Index));
166     Вызывает SetConnectionConcreteType(&Input, Input.GetType(), MainTypeGroup)
169   Если (Ar.IsTransacting())
171     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs() - NumRequiredDataflowInputs;
172     Объявляет — const int32 OrigNumInputs = Inputs.Num();
173     Если (OrigNumRegisteredInputs > OrigNumInputs)
177       Вызывает Inputs.SetNum(OrigNumRegisteredInputs)
178       Цикл — for (int32 Index = OrigNumInputs; Index < Inputs.Num(); ++Index)
180         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
182       Вызывает Inputs.SetNum(OrigNumInputs)
185   Иначе
188     Вызывает ensureAlways(Inputs.Num() + NumRequiredDataflowInputs == GetNumInputs())
```

<a id="sym-1270454"></a>

## FDataflowSelectNode::GetConnectionReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 193 · function

```
UE::Dataflow::TConnectionReference<FDataflowAnyType> FDataflowSelectNode::GetConnectionReference(int32 Index) const
```

AST · строки 193–196

```
195 Возвращает { &Inputs[Index], Index, &Inputs }
```

<a id="sym-1270455"></a>

## FDataflowPrintNode::FDataflowPrintNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 198 · function

```
FDataflowPrintNode::FDataflowPrintNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 198–208

```
199 Инициализирует — : FDataflowNode(InParam, InGuid)
201 Объявляет — static const FName TypeDependencyGroup("Main");
203 Вызывает RegisterInputConnection(&Value) .SetTypeDependencyGroup(TypeDependencyGroup)
206 Вызывает RegisterOutputConnection(&Value, &Value) .SetTypeDependencyGroup(TypeDependencyGroup)
```

<a id="sym-1270456"></a>

## FDataflowPrintNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 210 · function

```
void FDataflowPrintNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 210–219

```
212 Если (Out->IsA(&Value))
214   Вызывает SafeForwardInput(Context, &Value, &Value)
217 Объявляет — const FString InValue = "Result=" + GetValue(Context, &Value);
218 Вызывает Context.Info(InValue, this, nullptr)
```

<a id="sym-1270457"></a>

## FDataflowForceDependencyNode::FDataflowForceDependencyNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 221 · function

```
FDataflowForceDependencyNode::FDataflowForceDependencyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 221–227

```
222 Инициализирует — : FDataflowNode(InParam, InGuid)
224 Вызывает RegisterInputConnection(&DependentValue)
225 Вызывает RegisterInputConnection(&Value)
226 Вызывает RegisterOutputConnection(&Value, &Value)
```

<a id="sym-1270458"></a>

## FDataflowForceDependencyNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowCoreNodes.cpp, строка 229 · function

```
void FDataflowForceDependencyNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 229–236

```
231 Если (Out->IsA(&Value))
233   Вызывает FindInput(&DependentValue)->PullValue(Context)
234   Вызывает ForwardInput(Context, &Value, &Value)
```

<a id="sym-1270459"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDemandPullSlice.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowDemandPull,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1270460"></a>

## UE::Dataflow::ComputeDemandPullSlice

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDemandPullSlice.cpp, строка 14 · function

```
void UE::Dataflow::ComputeDemandPullSlice(const FCompiledGraph & CompiledGraph,FContext & Context,TConstArrayView<FGuid> TargetNodeIds,FDemandPullSlice & OutSlice)
```

AST · строки 14–134

```
23 Вызывает check(IsInGameThread())
25 Объявляет — const int32 NumNodes = CompiledGraph.GetNumNodes();
26 Вызывает OutSlice.SliceMask.Init(false, NumNodes)
27 Вызывает OutSlice.OrderedNodeIndices.Reset()
29 Если (NumNodes == 0)
31   Завершает вызов без значения
34 Объявляет — TSharedRef<const FGraph> SourceGraph = CompiledGraph.GetSourceGraph();
36 Объявляет — TArray<int32> Queue;
38 Объявляет — auto TrySeed = [&OutSlice, &Queue](int32 NodeIndex) { if (OutSlice.SliceMask.IsValidIndex(NodeIndex) && !OutSlice.SliceMask[NodeIndex]) { OutSlice.SliceMask[NodeIndex] = true; Queue.Add(NodeIndex); } };
47 Если (TargetNodeIds.IsEmpty())
49   Перебор — for (int32 TerminalIndex : CompiledGraph.GetTerminalNodeIndices())
51     Вызывает TrySeed(TerminalIndex)
54 Иначе
56   Перебор — for (const FGuid& TargetId : TargetNodeIds)
58     Объявляет — const int32 Index = CompiledGraph.FindNodeIndex(TargetId);
59     Если (Index != INDEX_NONE)
61       Вызывает TrySeed(Index)
63     Иначе
65       Вызывает UE_LOGF(LogDataflowDemandPull, Verbose, "ComputeDemandPullSlice: target node id [%ls] is not in the compiled graph", *TargetId.ToString())
78 Цикл с условием — while (!Queue.IsEmpty())
80   Объявляет — const int32 NodeIndex = Queue.Pop(EAllowShrinking::No);
81   Объявляет — const FGuid NodeId = CompiledGraph.GetNodeId(NodeIndex);
82   Объявляет — TSharedPtr<const FDataflowNode> Node = SourceGraph->FindBaseNode(NodeId);
83   Если (!Node)
85     Переходит к следующей итерации — continue;
88   Перебор — for (const FDataflowInput* Input : Node->GetInputs())
90     Если (!Input || !Input->IsConnected())
92       Переходит к следующей итерации — continue;
94     Объявляет — const FDataflowOutput* UpstreamOutput = Input->GetConnection();
95     Если (!UpstreamOutput)
97       Переходит к следующей итерации — continue;
103     Если (UpstreamOutput->HasValidData(Context))
105       Переходит к следующей итерации — continue;
107     Объявляет — const FDataflowNode* UpstreamNode = UpstreamOutput->GetOwningNode();
108     Если (!UpstreamNode)
110       Переходит к следующей итерации — continue;
112     Объявляет — const int32 UpstreamIndex = CompiledGraph.FindNodeIndex(UpstreamNode->GetGuid());
113     Если (UpstreamIndex != INDEX_NONE && !OutSlice.SliceMask[UpstreamIndex])
115       Записывает в OutSlice.SliceMask[UpstreamIndex] значение true
116       Вызывает Queue.Add(UpstreamIndex)
122 Вызывает OutSlice.OrderedNodeIndices.Reserve(NumNodes)
123 Цикл — for (int32 i = 0; i < NumNodes; ++i)
125   Если (OutSlice.SliceMask[i])
127     Вызывает OutSlice.OrderedNodeIndices.Add(i)
131 Вызывает UE_LOGF(LogDataflowDemandPull, Verbose, "ComputeDemandPullSlice: slice=[%d / %d] nodes", OutSlice.OrderedNodeIndices.Num(), NumNodes)
```

<a id="sym-1270461"></a>

## UE::Dataflow::ComputeDemandPullSlice::__anon92ed91950102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDemandPullSlice.cpp, строка 39 · function

```
UE::Dataflow::ComputeDemandPullSlice::__anon92ed91950102(int32 NodeIndex)
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — [&OutSlice, &Queue]
40 Если (OutSlice.SliceMask.IsValidIndex(NodeIndex) && !OutSlice.SliceMask[NodeIndex])
42   Записывает в OutSlice.SliceMask[NodeIndex] значение true
43   Вызывает Queue.Add(NodeIndex)
```

<a id="sym-1270462"></a>

## UE::Dataflow::ComputeDemandPullSlice

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDemandPullSlice.h, строка 41 · prototype

```
void UE::Dataflow::ComputeDemandPullSlice(const FCompiledGraph & CompiledGraph,FContext & Context,TConstArrayView<FGuid> TargetNodeIds,FDemandPullSlice & OutSlice)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270460)

Комментарий исходника

```
Compute the minimal upstream slice required to bring a set of target nodes up to date.

Walks the source FGraph's input/output topology starting from each target, pruning at any
upstream output whose cache is already valid (FDataflowOutput::HasValidData) or frozen.
The resulting slice is then sweep-ordered against FCompiledGraph::Nodes (which is itself
topologically ordered, sources-first).

TargetNodeIds == empty => seed from every terminal in the compiled graph (full evaluation
with cache-aware pruning, equivalent to today's left-to-right behaviour but skipping cached nodes).

Game-thread only. Must not overlap with a FDataflowTaskGraphEvaluator run on the same FContext.
```

<a id="sym-1270463"></a>

## FDynamicMeshDebugDrawMesh::FDynamicMeshDebugDrawMesh

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 6 · function

```
FDynamicMeshDebugDrawMesh::FDynamicMeshDebugDrawMesh(const class UE::Geometry::FDynamicMesh3 * DynamicMesh)
```

AST · строки 6–9

```
6 Инициализирует — : DynamicMesh(DynamicMesh)
8 Пустое тело функции.
```

<a id="sym-1270464"></a>

## FDynamicMeshDebugDrawMesh::GetMaxVertexIndex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 11 · function

```
int32 FDynamicMeshDebugDrawMesh::GetMaxVertexIndex() const
```

AST · строки 11–18

```
13 Если (DynamicMesh)
15   Возвращает DynamicMesh->MaxVertexID()
17 Возвращает 0
```

<a id="sym-1270465"></a>

## FDynamicMeshDebugDrawMesh::IsValidVertex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 20 · function

```
bool FDynamicMeshDebugDrawMesh::IsValidVertex(int32 VertexIndex) const
```

AST · строки 20–23

```
22 Возвращает (DynamicMesh && DynamicMesh->IsVertex(VertexIndex))
```

<a id="sym-1270466"></a>

## FDynamicMeshDebugDrawMesh::GetVertexPosition

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 25 · function

```
FVector FDynamicMeshDebugDrawMesh::GetVertexPosition(int32 VertexIndex) const
```

AST · строки 25–33

```
27 Если (IsValidVertex(VertexIndex))
29   Возвращает DynamicMesh->GetVertex(VertexIndex)
32 Возвращает FVector(0.0)
```

<a id="sym-1270467"></a>

## FDynamicMeshDebugDrawMesh::GetVertexNormal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 35 · function

```
FVector FDynamicMeshDebugDrawMesh::GetVertexNormal(int32 VertexIndex) const
```

AST · строки 35–43

```
37 Если (IsValidVertex(VertexIndex))
39   Возвращает FVector(DynamicMesh->GetVertexNormal(VertexIndex))
42 Возвращает FVector(0.0)
```

<a id="sym-1270468"></a>

## FDynamicMeshDebugDrawMesh::GetMaxTriangleIndex

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 45 · function

```
int32 FDynamicMeshDebugDrawMesh::GetMaxTriangleIndex() const
```

AST · строки 45–52

```
47 Если (DynamicMesh)
49   Возвращает DynamicMesh->MaxTriangleID()
51 Возвращает 0
```

<a id="sym-1270469"></a>

## FDynamicMeshDebugDrawMesh::IsValidTriangle

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 54 · function

```
bool FDynamicMeshDebugDrawMesh::IsValidTriangle(int32 TriangleIndex) const
```

AST · строки 54–57

```
56 Возвращает (DynamicMesh && DynamicMesh->IsTriangle(TriangleIndex))
```

<a id="sym-1270470"></a>

## FDynamicMeshDebugDrawMesh::GetTriangle

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowDynamicMeshDebugDrawMesh.cpp, строка 59 · function

```
FIntVector3 FDynamicMeshDebugDrawMesh::GetTriangle(int32 TriangleIndex) const
```

AST · строки 59–66

```
61 Если (IsValidTriangle(TriangleIndex))
63   Возвращает DynamicMesh->GetTriangle(TriangleIndex)
65 Возвращает FIntVector3(UE::Geometry::FDynamicMesh3::InvalidID)
```

<a id="sym-1270471"></a>

## UE::Dataflow::RegisterGeneratorNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 11 · function

```
void UE::Dataflow::RegisterGeneratorNodes()
```

AST · строки 11–17

```
13 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRandomGeneratorNode)
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowLinearSequenceGeneratorNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPerlinNoiseGeneratorNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSimpleRegexGeneratorNode)
```

<a id="sym-1270472"></a>

## FDataflowValueGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 22 · function

```
void FDataflowValueGenerator::GenerateValues(TArray<double> & InOutValues) const
```

AST · строки 22–28

```
24 Если (Generator)
26   Вызывает Generator->GenerateValues(InOutValues)
```

<a id="sym-1270473"></a>

## FDataflowRandomGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 39 · prototype

```
void FDataflowRandomGenerator::GenerateValues(TArray<double> & InOutValues) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270474)

<a id="sym-1270474"></a>

## FDataflowRandomGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 42 · function

```
void FDataflowRandomGenerator::GenerateValues(TArray<double> & InOutValues) const
```

AST · строки 42–54

```
44 Объявляет — FRandomStream Stream(Seed);
45 Перебор — for (double& Value : InOutValues)
47   Записывает в Value значение Stream.FRandRange(RandomMin, RandomMax)
50 Если (bReverseOrder)
52   Вызывает Algo::Reverse(InOutValues)
```

<a id="sym-1270475"></a>

## FDataflowRandomGeneratorNode::FDataflowRandomGeneratorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 58 · function

```
FDataflowRandomGeneratorNode::FDataflowRandomGeneratorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 58–68

```
59 Инициализирует — : FDataflowNode(InParam, InGuid)
61 Вызывает RegisterInputConnection(&Seed)
62 Вызывает RegisterInputConnection(&RandomMin)
63 Вызывает RegisterInputConnection(&RandomMax)
64 Вызывает RegisterOutputConnection(&Generator)
66 Записывает в RandomMin.Value значение 0.0
67 Записывает в RandomMax.Value значение 1.0
```

<a id="sym-1270476"></a>

## FDataflowRandomGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 70 · function

```
void FDataflowRandomGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 70–83

```
72 Если (Out->IsA(&Generator))
74   Объявляет — TSharedPtr<FDataflowRandomGenerator> GeneratorPtr = MakeShared<FDataflowRandomGenerator>();
76   Записывает в GeneratorPtr->Seed значение GetValue(Context, &Seed)
77   Записывает в GeneratorPtr->RandomMin значение GetValue(Context, &RandomMin)
78   Записывает в GeneratorPtr->RandomMax значение GetValue(Context, &RandomMax)
79   Записывает в GeneratorPtr->bReverseOrder значение bReverseOrder
81   Вызывает SetValue(Context, FDataflowValueGenerator(GeneratorPtr), &Generator)
```

<a id="sym-1270477"></a>

## FDataflowLinearSequenceGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 93 · prototype

```
void FDataflowLinearSequenceGenerator::GenerateValues(TArray<double> & InOutValues) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270478)

<a id="sym-1270478"></a>

## FDataflowLinearSequenceGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 96 · function

```
void FDataflowLinearSequenceGenerator::GenerateValues(TArray<double> & InOutValues) const
```

AST · строки 96–110

```
98 Объявляет — double Val = Start;
100 Перебор — for (double& Value : InOutValues)
102   Записывает в Value значение Val
103   Обновляет Val операцией += с Increment
106 Если (bReverseOrder)
108   Вызывает Algo::Reverse(InOutValues)
```

<a id="sym-1270479"></a>

## FDataflowLinearSequenceGeneratorNode::FDataflowLinearSequenceGeneratorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 112 · function

```
FDataflowLinearSequenceGeneratorNode::FDataflowLinearSequenceGeneratorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 112–121

```
113 Инициализирует — : FDataflowNode(InParam, InGuid)
115 Вызывает RegisterInputConnection(&Start)
116 Вызывает RegisterInputConnection(&Increment)
117 Вызывает RegisterOutputConnection(&Generator)
119 Записывает в Start.Value значение 0.0
120 Записывает в Increment.Value значение 1.0
```

<a id="sym-1270480"></a>

## FDataflowLinearSequenceGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 123 · function

```
void FDataflowLinearSequenceGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 123–135

```
125 Если (Out->IsA(&Generator))
127   Объявляет — TSharedPtr<FDataflowLinearSequenceGenerator> GeneratorPtr = MakeShared<FDataflowLinearSequenceGenerator>();
129   Записывает в GeneratorPtr->Start значение GetValue(Context, &Start)
130   Записывает в GeneratorPtr->Increment значение GetValue(Context, &Increment)
131   Записывает в GeneratorPtr->bReverseOrder значение bReverseOrder
133   Вызывает SetValue(Context, FDataflowValueGenerator(GeneratorPtr), &Generator)
```

<a id="sym-1270481"></a>

## FDataflowPerlinNoiseGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 148 · prototype

```
void FDataflowPerlinNoiseGenerator::GenerateValues(TArray<double> & InOutValues) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270483)

<a id="sym-1270482"></a>

## Fit

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 151 · function

```
float Fit(float InMin,float InMax,float InNewMin,float InNewMax,float InValue)
```

AST · строки 151–159

```
153 Если (InMax - InMin > SMALL_NUMBER)
155   Возвращает (InValue - InMin) / (InMax - InMin) * (InNewMax - InNewMin) + InNewMin
158 Возвращает InValue
```

<a id="sym-1270483"></a>

## FDataflowPerlinNoiseGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 161 · function

```
void FDataflowPerlinNoiseGenerator::GenerateValues(TArray<double> & InOutValues) const
```

AST · строки 161–183

```
163 Объявляет — int32 Idx = 0;
164 Перебор — for (double& Value : InOutValues)
166   Объявляет — float PerlinNoiseVal = FMath::PerlinNoise1D(0.1234 * ((float)Idx * Frequency + Offset));
169   Записывает в Value значение Fit(-1.f, 1.f, NoiseMin, NoiseMax, PerlinNoiseVal)
171   Если (bClamp)
173     Записывает в Value значение FMath::Clamp(Value, NoiseMin, NoiseMax)
176   Операция — Idx++
179 Если (bReverseOrder)
181   Вызывает Algo::Reverse(InOutValues)
```

<a id="sym-1270484"></a>

## FDataflowPerlinNoiseGeneratorNode::FDataflowPerlinNoiseGeneratorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 185 · function

```
FDataflowPerlinNoiseGeneratorNode::FDataflowPerlinNoiseGeneratorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 185–193

```
186 Инициализирует — : FDataflowNode(InParam, InGuid)
188 Вызывает RegisterInputConnection(&Frequency)
189 Вызывает RegisterInputConnection(&Offset)
190 Вызывает RegisterInputConnection(&NoiseMin)
191 Вызывает RegisterInputConnection(&NoiseMax)
192 Вызывает RegisterOutputConnection(&Generator)
```

<a id="sym-1270485"></a>

## FDataflowPerlinNoiseGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 195 · function

```
void FDataflowPerlinNoiseGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 195–214

```
197 Если (Out->IsA(&Generator))
199   Объявляет — TSharedPtr<FDataflowPerlinNoiseGenerator> GeneratorPtr = MakeShared<FDataflowPerlinNoiseGenerator>();
201   Записывает в GeneratorPtr->Frequency значение GetValue(Context, &Frequency)
202   Записывает в GeneratorPtr->Offset значение GetValue(Context, &Offset)
204   Объявляет — float InNoiseMin = FMath::Min(GetValue(Context, &NoiseMin), GetValue(Context, &NoiseMax));
205   Объявляет — float InNoiseMax = FMath::Max(GetValue(Context, &NoiseMin), GetValue(Context, &NoiseMax));
207   Записывает в GeneratorPtr->NoiseMin значение InNoiseMin
208   Записывает в GeneratorPtr->NoiseMax значение InNoiseMax
209   Записывает в GeneratorPtr->bClamp значение bClamp
210   Записывает в GeneratorPtr->bReverseOrder значение bReverseOrder
212   Вызывает SetValue(Context, FDataflowValueGenerator(GeneratorPtr), &Generator)
```

<a id="sym-1270486"></a>

## FDataflowSimpleRegexGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 223 · prototype

```
void FDataflowSimpleRegexGenerator::GenerateValues(TArray<double> & InOutValues) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270488)

<a id="sym-1270487"></a>

## FDataflowSimpleRegexGenerator::~FDataflowSimpleRegexGenerator

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 225 · prototype

```
FDataflowSimpleRegexGenerator::~FDataflowSimpleRegexGenerator()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1270488"></a>

## FDataflowSimpleRegexGenerator::GenerateValues

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 228 · function

```
void FDataflowSimpleRegexGenerator::GenerateValues(TArray<double> & InOutValues) const
```

AST · строки 228–255

```
230 Объявляет — TArray<int32> OutIntArray;
232 Объявляет — using namespace UE::Dataflow::Utils;
234 Объявляет — EErrorCode ErrorCode = ParseIndicesStr(List, OutIntArray);
236 Если (ErrorCode == EErrorCode::None)
238   Если (InOutValues.Num() == OutIntArray.Num())
240     Объявляет — int32 Idx = 0;
241     Перебор — for (double& Value : InOutValues)
243       Если (Idx < OutIntArray.Num())
245         Записывает в Value значение (double)OutIntArray[Idx++]
251 Если (bReverseOrder)
253   Вызывает Algo::Reverse(InOutValues)
```

<a id="sym-1270489"></a>

## FDataflowSimpleRegexGeneratorNode::FDataflowSimpleRegexGeneratorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 257 · function

```
FDataflowSimpleRegexGeneratorNode::FDataflowSimpleRegexGeneratorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 257–261

```
258 Инициализирует — : FDataflowNode(InParam, InGuid)
260 Вызывает RegisterOutputConnection(&Generator)
```

<a id="sym-1270490"></a>

## FDataflowSimpleRegexGeneratorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGeneratorNodes.cpp, строка 263 · function

```
void FDataflowSimpleRegexGeneratorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 263–274

```
265 Если (Out->IsA(&Generator))
267   Объявляет — TSharedPtr<FDataflowSimpleRegexGenerator> GeneratorPtr = MakeShared<FDataflowSimpleRegexGenerator>();
269   Записывает в GeneratorPtr->List значение List
270   Записывает в GeneratorPtr->bReverseOrder значение bReverseOrder
272   Вызывает SetValue(Context, FDataflowValueGenerator(GeneratorPtr), &Generator)
```

<a id="sym-1270491"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(DATAFLOW_LOG,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1270492"></a>

## UE::Dataflow::Private::GetConnectionFullName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 22 · function

```
FString UE::Dataflow::Private::GetConnectionFullName(const FDataflowConnection & Connection)
```

AST · строки 22–32

```
24 Объявляет — static const FName InvalidName("[Invalid]");
26 Объявляет — const FName NodeName = Connection.GetOwningNode() ? Connection.GetOwningNode()->GetName() : InvalidName;
29 Объявляет — const FName ConnectionName = Connection.GetName();
31 Возвращает FString::Format(TEXT("{0}:{1}"), { NodeName.ToString(), ConnectionName.ToString() })
```

<a id="sym-1270493"></a>

## UE::Dataflow::Private::MakeConnectionLink

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 34 · function

```
FLink UE::Dataflow::Private::MakeConnectionLink(FDataflowOutput & Output,FDataflowInput & Input)
```

AST · строки 34–42

```
36 Возвращает FLink( Output.GetOwningNode()->GetGuid(), Output.GetGuid(), Input.GetOwningNode()->GetGuid(), Input.GetGuid() )
```

<a id="sym-1270494"></a>

## UE::Dataflow::FGraph::FGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 47 · function

```
UE::Dataflow::FGraph::FGraph(FGuid InGuid)
```

AST · строки 47–50

```
48 Инициализирует — : Guid(InGuid)
49 Пустое тело функции.
```

<a id="sym-1270495"></a>

## UE::Dataflow::FGraph::Reset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 52 · function

```
void UE::Dataflow::FGraph::Reset()
```

AST · строки 52–61

```
54 Вызывает Nodes.Reset()
55 Вызывает FilteredNodes.Reset()
56 Вызывает Connections.Reset()
57 Вызывает DisabledNodes.Reset()
60 Записывает в GraphTopologyGuid значение FGuid()
```

<a id="sym-1270496"></a>

## UE::Dataflow::FGraph::OnChangeGraphTopology

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 63 · function

```
void UE::Dataflow::FGraph::OnChangeGraphTopology()
```

AST · строки 63–67

```
66 Записывает в GraphTopologyGuid значение FGuid::NewGuid()
```

<a id="sym-1270497"></a>

## UE::Dataflow::FGraph::GetFilteredNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 69 · function

```
const TArray<FGraph::FNodeSharedPtr> & UE::Dataflow::FGraph::GetFilteredNodes(const FName & NodeFilter) const
```

Границы Ctags · строки 69–77

```
71 Объявляет — static TArray<FNodeSharedPtr> EmptyNodes;
72 Если (const TArray<FNodeSharedPtr>* FoundNodes = FilteredNodes.Find(NodeFilter))
74   Возвращает *FoundNodes
76 Возвращает EmptyNodes
```

<a id="sym-1270498"></a>

## UE::Dataflow::FGraph::AddNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 79 · function

```
FGraph::FNodeSharedPtr UE::Dataflow::FGraph::AddNode(FNodeSharedPtr NewNode)
```

AST · строки 79–94

```
81 Если (NewNode)
83   Вызывает Nodes.AddUnique(NewNode)
84   Перебор — for (const FName& RegisteredType : RegisteredFilters)
86     Если (NewNode->IsA(RegisteredType))
88       Вызывает FilteredNodes.FindOrAdd(RegisteredType).Add(NewNode)
91   Вызывает OnChangeGraphTopology()
93 Возвращает NewNode
```

<a id="sym-1270499"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 96 · function

```
FGraph::FNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FGuid InGuid)
```

AST · строки 96–106

```
98 Перебор — for (const FNodeSharedPtr& Node : Nodes)
100   Если (Node && Node->GetGuid() == InGuid)
102     Возвращает Node
105 Возвращает {}
```

<a id="sym-1270500"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 108 · function

```
FGraph::FConstNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FGuid InGuid) const
```

AST · строки 108–118

```
110 Перебор — for (const FNodeSharedPtr& Node : Nodes)
112   Если (Node && Node->GetGuid() == InGuid)
114     Возвращает Node
117 Возвращает {}
```

<a id="sym-1270501"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 120 · function

```
FGraph::FNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FName InName)
```

AST · строки 120–130

```
122 Перебор — for (const FNodeSharedPtr& Node : Nodes)
124   Если (Node && Node->GetName().IsEqual(InName))
126     Возвращает Node
129 Возвращает {}
```

<a id="sym-1270502"></a>

## UE::Dataflow::FGraph::FindBaseNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 132 · function

```
FGraph::FConstNodeSharedPtr UE::Dataflow::FGraph::FindBaseNode(FName InName) const
```

AST · строки 132–142

```
134 Перебор — for (const FNodeSharedPtr& Node : Nodes)
136   Если (Node && Node->GetName().IsEqual(InName))
138     Возвращает Node
141 Возвращает {}
```

<a id="sym-1270503"></a>

## UE::Dataflow::FGraph::FindFilteredNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 144 · function

```
FGraph::FNodeSharedPtr UE::Dataflow::FGraph::FindFilteredNode(const FName & NodeFilter,FName InName) const
```

AST · строки 144–154

```
146 Перебор — for (const FNodeSharedPtr& Node : GetFilteredNodes(NodeFilter))
148   Если (Node && Node->GetName().IsEqual(InName))
150     Возвращает Node
153 Возвращает {}
```

<a id="sym-1270504"></a>

## UE::Dataflow::FGraph::RemoveNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 156 · function

```
void UE::Dataflow::FGraph::RemoveNode(TSharedPtr<FDataflowNode> Node)
```

AST · строки 156–183

```
158 Если (Node)
160   Перебор — for (FDataflowOutput* Output : Node->GetOutputs())
162     Вызывает ClearConnections(Output)
164   Перебор — for (FDataflowInput* Input : Node->GetInputs())
166     Вызывает ClearConnections(Input)
169   Вызывает Nodes.Remove(Node)
170   Вызывает OnChangeGraphTopology()
172   Перебор — for (const FName& RegisteredType : RegisteredFilters)
174     Если (Node->IsA(RegisteredType))
176       Если (TArray<FNodeSharedPtr>* FoundNodes = FilteredNodes.Find(RegisteredType))
178         Вызывает FoundNodes->Remove(Node)
```

<a id="sym-1270505"></a>

## UE::Dataflow::FGraph::ClearConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 185 · function

```
void UE::Dataflow::FGraph::ClearConnections(FDataflowConnection * InConnection)
```

AST · строки 185–210

```
187 Если (InConnection)
191   Если (InConnection->GetDirection() == FPin::EDirection::INPUT)
193     Объявляет — FDataflowInput* Input = static_cast<FDataflowInput*>(InConnection);
194     Объявляет — TArray<FDataflowOutput*> Outputs = Input->GetConnectedOutputs();
195     Перебор — for (FDataflowOutput* Output : Outputs)
197       Вызывает Disconnect(Output, Input)
200   Иначе
200     Если (InConnection->GetDirection() == FPin::EDirection::OUTPUT)
202       Объявляет — FDataflowOutput* Output = static_cast<FDataflowOutput*>(InConnection);
203       Объявляет — TArray<FDataflowInput*> Inputs = Output->GetConnectedInputs();
204       Перебор — for (FDataflowInput* Input : Inputs)
206         Вызывает Disconnect(Output, Input)
```

<a id="sym-1270506"></a>

## UE::Dataflow::FGraph::ClearConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 212 · function

```
void UE::Dataflow::FGraph::ClearConnections(FDataflowInput * InConnection)
```

AST · строки 212–221

```
214 Если (InConnection)
216   Перебор — for (FDataflowOutput* Output : InConnection->GetConnectedOutputs())
218     Вызывает Disconnect(Output, InConnection)
```

<a id="sym-1270507"></a>

## UE::Dataflow::FGraph::ClearConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 223 · function

```
void UE::Dataflow::FGraph::ClearConnections(FDataflowOutput * OutConnection)
```

AST · строки 223–232

```
225 Если (OutConnection)
227   Перебор — for (FDataflowInput* Input : OutConnection->GetConnectedInputs())
229     Вызывает Disconnect(OutConnection, Input)
```

<a id="sym-1270508"></a>

## UE::Dataflow::FGraph::CanConnect

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 234 · function

```
bool UE::Dataflow::FGraph::CanConnect(const FDataflowOutput & Output,const FDataflowInput & Input) const
```

AST · строки 234–237

```
236 Возвращает (GetConnectType(Output, Input) != EConnectType::REJECTED)
```

<a id="sym-1270509"></a>

## UE::Dataflow::FGraph::GetConnectType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 239 · function

```
FGraph::EConnectType UE::Dataflow::FGraph::GetConnectType(const FDataflowOutput & Output,const FDataflowInput & Input) const
```

AST · строки 239–303

```
242 Объявляет — const bool bAreStrictlyTheSameType = (Output.GetType() == Input.GetType());
243 Объявляет — const bool bBothHaveConcreteType = (Output.HasConcreteType() && Input.HasConcreteType());
244 Если (bAreStrictlyTheSameType && bBothHaveConcreteType)
246   Возвращает EConnectType::DIRECT
250 Объявляет — const bool bIsInputUnassignedAnyType = Input.IsAnyType() && !Input.HasConcreteType();
251 Объявляет — const bool bIsOutputUnassignedAnyType = Output.IsAnyType() && !Output.HasConcreteType();
252 Если (bIsInputUnassignedAnyType && bIsOutputUnassignedAnyType)
256   Возвращает EConnectType::REJECTED
261 Объявляет — const bool bFavorInputPromotion = (bIsInputUnassignedAnyType && Output.IsAnyType() && Output.HasConcreteType()) || (Input.IsAnyType() && !Output.IsAnyType() && Output.HasConcreteType()) ;
266 Объявляет — const bool bCanChangeInput = Input.IsAnyType() && Output.HasConcreteType();
267 Если (bCanChangeInput)
272   Если (!Input.IsSafeToTryChangingType())
274     Возвращает EConnectType::REJECTED
277   Объявляет — const bool bWouldBeCompatible = UE::Dataflow::FAnyTypesRegistry::AreTypesCompatibleStatic(Output.GetType(), Input.GetOriginalType());
278   Если (bWouldBeCompatible)
280     Возвращает EConnectType::INPUT_PROMOTION
284 Объявляет — const bool bCanChangeOutput = Output.IsAnyType() && Input.HasConcreteType();
285 Если (Output.IsAnyType())
289   Если (!Output.IsSafeToTryChangingType())
291     Возвращает EConnectType::REJECTED
294   Объявляет — const bool bWouldBeCompatible = UE::Dataflow::FAnyTypesRegistry::AreTypesCompatibleStatic(Input.GetType(), Output.GetOriginalType());
295   Если (bWouldBeCompatible)
297     Возвращает EConnectType::OUTPUT_PROMOTION
301 Возвращает EConnectType::REJECTED
```

<a id="sym-1270510"></a>

## UE::Dataflow::FGraph::Connect

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 305 · function

```
bool UE::Dataflow::FGraph::Connect(FDataflowConnection * ConnectionA,FDataflowConnection * ConnectionB)
```

AST · строки 305–328

```
307 Объявляет — using namespace UE::Dataflow;
308 Если (ConnectionA && ConnectionB)
310   Если (ConnectionA->GetDirection() == FPin::EDirection::OUTPUT && ConnectionB->GetDirection() == FPin::EDirection::INPUT)
313     Объявляет — FDataflowOutput* Output = static_cast<FDataflowOutput*>(ConnectionA);
314     Объявляет — FDataflowInput* Input = static_cast<FDataflowInput*>(ConnectionB);
315     Вызывает Connect(Output, Input)
316     Возвращает true
318   Если (ConnectionA->GetDirection() == FPin::EDirection::INPUT && ConnectionB->GetDirection() == FPin::EDirection::OUTPUT)
321     Объявляет — FDataflowOutput* Output = static_cast<FDataflowOutput*>(ConnectionB);
322     Объявляет — FDataflowInput* Input = static_cast<FDataflowInput*>(ConnectionA);
323     Вызывает Connect(Output, Input)
324     Возвращает true
327 Возвращает false
```

<a id="sym-1270511"></a>

## UE::Dataflow::FGraph::Connect

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 330 · function

```
void UE::Dataflow::FGraph::Connect(FDataflowOutput * OutputConnection,FDataflowInput * InputConnection)
```

AST · строки 330–336

```
332 Если (ensure(OutputConnection && InputConnection))
334   Вызывает Connect(*OutputConnection, *InputConnection)
```

<a id="sym-1270512"></a>

## UE::Dataflow::FGraph::Connect

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 338 · function

```
bool UE::Dataflow::FGraph::Connect(FDataflowOutput & Output,FDataflowInput & Input)
```

AST · строки 338–403

```
340 Объявляет — const EConnectType ConnectType = GetConnectType(Output, Input);
341 Если (ConnectType == EConnectType::REJECTED)
343   Вызывает UE_LOGF(LogChaosDataflow, Error, "FGraph::Connect(): failed to connect output [%ls] from input [%ls] - incompatible types", *Private::GetConnectionFullName(Output), *Private::GetConnectionFullName(Input) )
347   Возвращает false
350 Если (ConnectType == EConnectType::INPUT_PROMOTION)
352   Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FGraph::Connect(): updating input [%ls] type to match output [%ls] type (%ls)", *Private::GetConnectionFullName(Output), *Private::GetConnectionFullName(Input), *Output.GetType().ToString() )
357   Вызывает Input.ResetToOriginalType()
359   Вызывает Input.SetConcreteType(Output.GetType())
360   Вызывает Input.OwningNode->NotifyConnectionTypeChanged(&Input)
362 Иначе
362   Если (ConnectType == EConnectType::OUTPUT_PROMOTION)
364     Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FGraph::Connect(): updating output [%ls] type to match input [%ls] type (%ls)", *Private::GetConnectionFullName(Output), *Private::GetConnectionFullName(Input), *Input.GetType().ToString() )
369     Вызывает Output.ResetToOriginalType()
371     Вызывает Output.SetConcreteType(Input.GetType())
372     Вызывает Output.OwningNode->NotifyConnectionTypeChanged(&Output)
375 Объявляет — FDataflowOutput* const OldOutput = Input.GetConnection();
376 Если (OldOutput != &Output)
378   Если (OldOutput)
380     Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FGraph::Connect(): Disconnecting output [%ls] from input [%ls]", *Private::GetConnectionFullName(*OldOutput), *Private::GetConnectionFullName(Input) )
387     Вызывает OldOutput->RemoveConnection(&Input)
388     Вызывает Connections.RemoveSwap(Private::MakeConnectionLink(*OldOutput, Input))
391   Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FGraph::Connect(): Connecting output [%ls] to input [%ls]", *Private::GetConnectionFullName(Output), *Private::GetConnectionFullName(Input) )
396   Вызывает Output.AddConnection(&Input)
397   Вызывает Input.AddConnection(&Output)
398   Вызывает Connections.Add(Private::MakeConnectionLink(Output, Input))
400   Вызывает OnChangeGraphTopology()
402 Возвращает true
```

<a id="sym-1270513"></a>

## UE::Dataflow::FGraph::Disconnect

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 405 · function

```
void UE::Dataflow::FGraph::Disconnect(FDataflowOutput * OutputConnection,FDataflowInput * InputConnection)
```

AST · строки 405–420

```
407 Если (OutputConnection && InputConnection)
409   Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FGraph::Disconnect(): Disconnecting output [%ls] from input [%ls]", *Private::GetConnectionFullName(*OutputConnection), *Private::GetConnectionFullName(*InputConnection) )
414   Вызывает OutputConnection->RemoveConnection(InputConnection)
415   Вызывает InputConnection->RemoveConnection(OutputConnection)
416   Вызывает Connections.RemoveSwap(Private::MakeConnectionLink(*OutputConnection, *InputConnection))
418   Вызывает OnChangeGraphTopology()
```

<a id="sym-1270514"></a>

## UE::Dataflow::FGraph::AddReferencedObjects

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 422 · function

```
void UE::Dataflow::FGraph::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 422–428

```
424 Перебор — for (TSharedPtr<FDataflowNode>& Node : Nodes)
426   Вызывает Collector.AddPropertyReferencesWithStructARO(Node->TypedScriptStruct(), Node.Get())
```

<a id="sym-1270515"></a>

## UE::Dataflow::FGraph::Serialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 430 · function

```
void UE::Dataflow::FGraph::Serialize(FArchive & Ar,UObject * OwningObject)
```

AST · строки 430–444

```
432 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
433 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
435 Операция — Ar << Guid
436 Если (Ar.IsSaving())
438   Вызывает FGraph::SerializeForSaving(Ar, this, Nodes, Connections)
440 Иначе
440   Если ( Ar.IsLoading())
442     Вызывает FGraph::SerializeForLoading(Ar, this, OwningObject)
```

<a id="sym-1270516"></a>

## UE::Dataflow::FGraph::SerializeForSaving

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 446 · function

```
void UE::Dataflow::FGraph::SerializeForSaving(FArchive & Ar,FGraph * InGraph,TArray<TSharedPtr<FDataflowNode>> & InNodes,TArray<FLink> & InConnections)
```

AST · строки 446–505

```
448 Вызывает check(InGraph)
450 Объявляет — FGuid ArGuid;
451 Объявляет — FName ArType, ArName;
452 Объявляет — int32 ArNum = InNodes.Num();
454 Операция — Ar << InGraph->GraphTopologyGuid
456 Операция — Ar << ArNum
457 Перебор — for (TSharedPtr<FDataflowNode> Node : InNodes)
459   Записывает в ArGuid значение Node->GetGuid()
460   Записывает в ArType значение Node->GetType()
461   Записывает в ArName значение Node->GetName()
462   Операция — Ar << ArGuid << ArType << ArName
464   Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_WRITE_BEGIN()
501   Вызывает DATAFLOW_OPTIONAL_BLOCK_WRITE_END()
504 Операция — Ar << InConnections
```

<a id="sym-1270517"></a>

## UE::Dataflow::FGraph::SerializeForLoading

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 507 · function

```
void UE::Dataflow::FGraph::SerializeForLoading(FArchive & Ar,FGraph * InGraph,UObject * OwningObject)
```

AST с фрагментами · строки 507–793

```
509 Вызывает check(InGraph)
511 Вызывает InGraph->Reset()
513 Объявляет — const bool bDataflowSeparateInputOutputSerialization = (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::DataflowSeparateInputOutputSerialization);
514 Объявляет — const bool bDataflowAnyTypeSupport = (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::DataflowAnyTypeSupport);
515 Объявляет — const bool bDataflowTemplateTypeFix = (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::DataflowTemplatedTypeFix);
516 Объявляет — const bool bDataflowAddGraphTopologyGuid = (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::DataflowAddGraphTopologyGuid);
518 Объявляет — FGuid ArGuid;
519 Объявляет — FName ArType, ArName;
520 Объявляет — int32 ArNum = 0;
522 Объявляет — TMap<FGuid, TSharedPtr<FDataflowNode> > NodeGuidMap;
523 Объявляет — TMap<FGuid, FDataflowConnection* > ConnectionGuidMap;
524 Объявляет — TArray<FDataflowConnection*> ConnectionsToFix;
527 Объявляет — auto AddTemplateTypedConnectionToBeFixed = [&ConnectionsToFix, bDataflowTemplateTypeFix](FDataflowConnection* Connection, FName SerializedType) -> bool { if (Connection && !bDataflowTemplateTypeFix) { const bool bSametype = (Connection->GetType() == SerializedType); const bool bIsOldTemplatedType = !bSametype && Connection->GetType().ToString().StartsWith(SerializedType.ToString()); if (bIsOldTemplatedType) { Connection->ForceSimpleType(SerializedType); ConnectionsToFix.Add(Connection); return true; } } return false; };
543 Если (bDataflowAddGraphTopologyGuid)
545   Операция — Ar << InGraph->GraphTopologyGuid
547 Иначе
549   Записывает в InGraph->GraphTopologyGuid значение FGuid::NewGuid()
557 Объявляет — TGuardValue<FGuid> GraphTopologyGuidGuard(InGraph->GraphTopologyGuid, InGraph->GraphTopologyGuid);
559 Операция — Ar << ArNum
560 Цикл — for (int32 Ndx = ArNum; Ndx > 0; Ndx--)
562   Объявляет — FName ArNodeName;
563   Операция — Ar << ArGuid << ArType << ArNodeName
565   Объявляет — TSharedPtr<FDataflowNode> Node = FNodeFactory::GetInstance()->NewNodeFromRegisteredType(*InGraph, { ArGuid, ArType, ArNodeName, OwningObject });
566   Вызывает DATAFLOW_OPTIONAL_BLOCK_READ_BEGIN(Node != nullptr)
568   Вызывает ensure(!NodeGuidMap.Contains(ArGuid))
569   Вызывает NodeGuidMap.Add(ArGuid, Node)
571   Объявляет — const bool bDataflowHideablePinSupport = (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::DataflowHideablePins);
573   Если (!bDataflowSeparateInputOutputSerialization)
578     Объявляет — int ArNumInputsOutputs;
579     Операция — Ar << ArNumInputsOutputs
580     Объявляет — TArray< FDataflowConnection* > InputsOutputs;
581     Вызывает InputsOutputs.Append(Node->GetOutputs())
582     Вызывает InputsOutputs.Append(Node->GetInputs())
585     Объявляет — int SkipOffset = 0;
586     Цикл — for (int ConnectionIndex = 0; ConnectionIndex < ArNumInputsOutputs; ConnectionIndex++)
588       Операция — Ar << ArGuid << ArType << ArName
590       Объявляет — int AdjustedConnectionIndex = ConnectionIndex + SkipOffset;
591       Если (InputsOutputs.IsValidIndex(AdjustedConnectionIndex))
593         Объявляет — FDataflowConnection* Connection = InputsOutputs[AdjustedConnectionIndex];
600         Цикл с условием — while (Connection && Connection->GetName() != ArName)
602           Операция — SkipOffset++
603           Записывает в AdjustedConnectionIndex значение ConnectionIndex + SkipOffset
604           Если (InputsOutputs.IsValidIndex(AdjustedConnectionIndex))
606             Записывает в Connection значение InputsOutputs[AdjustedConnectionIndex]
608           Иначе
610             Записывает в Connection значение nullptr
613         Если (Connection)
615           Если (!AddTemplateTypedConnectionToBeFixed(Connection, ArType))
617             Вызывает check(Connection->GetType() == ArType)
619           Вызывает Connection->SetGuid(ArGuid)
620           Вызывает ensure(!ConnectionGuidMap.Contains(ArGuid))
621           Вызывает ConnectionGuidMap.Add(ArGuid, Connection)
626     Вызывает Node->SerializeInternal(Ar)
628   Иначе
632     Вызывает Node->SerializeInternal(Ar)
634     Объявляет — bool bIsAnyType = false;
635     Объявляет — bool bIsHidden = true;
638     Объявляет — int32 ArNumOutputs;
639     Операция — Ar << ArNumOutputs
641     Цикл — for (int32 OutputIndex = 0; OutputIndex < ArNumOutputs; OutputIndex++)
643       Операция — Ar << ArGuid << ArType << ArName
644       Если (bDataflowAnyTypeSupport)
646         Операция — Ar << bIsAnyType
648       Если (bDataflowHideablePinSupport)
650         Операция — Ar << bIsHidden
653       Объявляет — FDataflowOutput* Output = Node->FindOutput(ArName);
654       Если (!Output)
657         Записывает в Output значение Node->RedirectSerializedOutput(ArName)
658         Вызывает UE_CLOGF(Output, LogChaos, Display, "Output (%ls) has been redirected to output (%ls) in Dataflow node (%ls)." , *ArName.ToString(), *Output->GetName().ToString(), *ArNodeName.ToString())
661       Если (Output)
663         Если (bIsAnyType)
665           Вызывает Output->SetAsAnyType(bIsAnyType, ArType)
667         Если (!AddTemplateTypedConnectionToBeFixed(Output, ArType))
669           Если (Output->GetType() != ArType)
671             Объявляет — FString NoSpaceArType = ArType.ToString();
672             Вызывает NoSpaceArType.RemoveSpacesInline()
673             Вызывает check(Output->GetType() == *NoSpaceArType || bIsAnyType)
676         Вызывает Output->SetPinIsHidden(bIsHidden)
677         Вызывает Output->SetGuid(ArGuid)
678         Вызывает ensure(!ConnectionGuidMap.Contains(ArGuid))
679         Вызывает ConnectionGuidMap.Add(ArGuid, Output)
681       Иначе
685         Вызывает UE_LOGF(LogChaos, Display, "Cannot find registered output (%ls) in Dataflow node (%ls) - this may result in missing connection(s)." , *ArName.ToString(), *ArNodeName.ToString())
693     Объявляет — int32 ArNumInputs;
694     Операция — Ar << ArNumInputs
696     Цикл — for (int32 InputIndex = 0; InputIndex < ArNumInputs; InputIndex++)
698       Операция — Ar << ArGuid << ArType << ArName
699       Если (bDataflowAnyTypeSupport)
701         Операция — Ar << bIsAnyType
703       Если (bDataflowHideablePinSupport)
705         Операция — Ar << bIsHidden
708       Объявляет — FDataflowInput* Input = Node->FindInput(ArName);
709       Если (!Input)
712         Записывает в Input значение Node->RedirectSerializedInput(ArName)
713         Вызывает UE_CLOGF(Input, LogChaos, Display, "Input (%ls) has been redirected to input (%ls) in Dataflow node (%ls)." , *ArName.ToString(), *Input->GetName().ToString(), *ArNodeName.ToString())
716       Если (Input)
718         Если (bIsAnyType)
720           Вызывает Input->SetAsAnyType(bIsAnyType, ArType)
722         Если (!AddTemplateTypedConnectionToBeFixed(Input, ArType))
724           Если (Input->GetType() != ArType)
726             Объявляет — FString NoSpaceArType = ArType.ToString();
727             Вызывает NoSpaceArType.RemoveSpacesInline()
728             Вызывает check(Input->GetType() == *NoSpaceArType || bIsAnyType)
731         Вызывает Input->SetPinIsHidden(bIsHidden)
732         Вызывает Input->SetGuid(ArGuid)
733         Вызывает ensure(!ConnectionGuidMap.Contains(ArGuid))
734         Вызывает ConnectionGuidMap.Add(ArGuid, Input)
736       Иначе
740         Вызывает UE_LOGF(LogChaos, Display, "Cannot find registered input (%ls) in Dataflow node (%ls) - this may result in missing connection(s)." , *ArName.ToString(), *ArNodeName.ToString())
747   Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_READ_ELSE()
763   Вызывает DATAFLOW_OPTIONAL_BLOCK_READ_END()
766 Объявляет — TArray< FLink > LocalConnections;
767 Операция — Ar << LocalConnections
768 Перебор — for (const FLink& Con : LocalConnections)
770   Если (NodeGuidMap.Contains(Con.InputNode) && NodeGuidMap.Contains(Con.OutputNode))
772     Если (ConnectionGuidMap.Contains(Con.Input) && ConnectionGuidMap.Contains(Con.Output))
774       Если (ConnectionGuidMap[Con.Output] && ConnectionGuidMap[Con.Output]->Direction == FPin::EDirection::OUTPUT && ConnectionGuidMap[Con.Input] && ConnectionGuidMap[Con.Input]->Direction == FPin::EDirection::INPUT)
777         Объявляет — FDataflowOutput* Output = static_cast<FDataflowOutput*>(ConnectionGuidMap[Con.Output]);
778         Объявляет — FDataflowInput* Input = static_cast<FDataflowInput*>(ConnectionGuidMap[Con.Input]);
779         Если (Input->GetType() == Output->GetType())
781           Вызывает InGraph->Connect(Output, Input)
789 Перебор — for (FDataflowConnection* ConnectionToFix : ConnectionsToFix)
791   Вызывает ConnectionToFix->FixAndPropagateType()
```

<a id="sym-1270518"></a>

## UE::Dataflow::FGraph::SerializeForLoading::__anonb5cd45310102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 528 · function

```
bool UE::Dataflow::FGraph::SerializeForLoading::__anonb5cd45310102(FDataflowConnection* Connection, FName SerializedType)
```

Лямбда AST · строки 528–541

```
527 Захват лямбды — [&ConnectionsToFix, bDataflowTemplateTypeFix]
529 Если (Connection && !bDataflowTemplateTypeFix)
531   Объявляет — const bool bSametype = (Connection->GetType() == SerializedType);
532   Объявляет — const bool bIsOldTemplatedType = !bSametype && Connection->GetType().ToString().StartsWith(SerializedType.ToString());
533   Если (bIsOldTemplatedType)
535     Вызывает Connection->ForceSimpleType(SerializedType)
536     Вызывает ConnectionsToFix.Add(Connection)
537     Возвращает true
540 Возвращает false
```

<a id="sym-1270519"></a>

## UE::Dataflow::RegisterNodeFilter

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowGraph.cpp, строка 795 · function

```
void UE::Dataflow::RegisterNodeFilter(const FName & NodeFilter)
```

Передаёт управление FGraph::RegisteredFilters.Add с аргументами NodeFilter. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает FGraph::RegisteredFilters.Add(NodeFilter)
```

<a id="sym-1270520"></a>

## FDataflowImage::GetWidth

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 7 · function

```
int32 FDataflowImage::GetWidth() const
```

Возвращает результат Image.GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Image.GetWidth()
```

<a id="sym-1270521"></a>

## FDataflowImage::GetHeight

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 12 · function

```
int32 FDataflowImage::GetHeight() const
```

Возвращает результат Image.GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Image.GetHeight()
```

<a id="sym-1270522"></a>

## FDataflowImage::GetImage

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 17 · function

```
const FImage & FDataflowImage::GetImage() const
```

Границы Ctags · строки 17–20

```
19 Возвращает Image
```

<a id="sym-1270523"></a>

## FDataflowImage::CreateR32F

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 22 · function

```
void FDataflowImage::CreateR32F(EDataflowImageResolution Resolution,TArrayView64<float> InPixels)
```

AST · строки 22–25

```
24 Вызывает CreateR32F((int32)Resolution, (int32)Resolution, InPixels)
```

<a id="sym-1270524"></a>

## FDataflowImage::CreateR32F

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 27 · function

```
void FDataflowImage::CreateR32F(int32 Width,int32 Height,TArrayView64<float> InPixels)
```

AST · строки 27–35

```
29 Вызывает Image.Init(Width, Height, ERawImageFormat::R32F, EGammaSpace::Linear)
31 Если (Width * Height == InPixels.Num())
33   Вызывает CopyPixels(InPixels)
```

<a id="sym-1270525"></a>

## FDataflowImage::CreateRGBA32F

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 37 · function

```
void FDataflowImage::CreateRGBA32F(EDataflowImageResolution Resolution,TArrayView64<FVector4f> InPixels)
```

AST · строки 37–40

```
39 Вызывает CreateRGBA32F((int32)Resolution, (int32)Resolution, InPixels)
```

<a id="sym-1270526"></a>

## FDataflowImage::CreateRGBA32F

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 42 · function

```
void FDataflowImage::CreateRGBA32F(int32 Width,int32 Height,TArrayView64<FVector4f> InPixels)
```

AST · строки 42–50

```
44 Вызывает Image.Init(Width, Height, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
46 Если (Width * Height == InPixels.Num())
48   Вызывает CopyPixels(InPixels)
```

<a id="sym-1270527"></a>

## FDataflowImage::CreateFromColor

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 52 · function

```
void FDataflowImage::CreateFromColor(EDataflowImageResolution Resolution,FLinearColor Color)
```

AST · строки 52–55

```
54 Вызывает CreateFromColor((int32)Resolution, (int32)Resolution, Color)
```

<a id="sym-1270528"></a>

## FDataflowImage::CreateFromColor

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 57 · function

```
void FDataflowImage::CreateFromColor(int32 Width,int32 Height,FLinearColor Color)
```

AST · строки 57–65

```
59 Вызывает CreateRGBA32F(Width, Height)
61 Объявляет — TArray<FLinearColor> FillData;
62 Вызывает FillData.Init(Color, Width * Height)
63 Объявляет — const FImageView SourceImage(FillData.GetData(), Width, Height);
64 Вызывает FImageCore::CopyImage(SourceImage, Image)
```

<a id="sym-1270529"></a>

## FDataflowImage::CopyPixels

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 67 · function

```
bool FDataflowImage::CopyPixels(TArrayView64<float> Pixels)
```

AST · строки 67–80

```
69 Если (Image.Format != ERawImageFormat::Type::R32F)
71   Возвращает false
73 Если ((GetWidth() * GetHeight()) != Pixels.Num())
75   Возвращает false
77 Объявляет — const FImageView SrcImage(Pixels.GetData(), GetWidth(), GetHeight(), /*NumSlices*/1, ERawImageFormat::Type::R32F, EGammaSpace::Linear);
78 Вызывает FImageCore::CopyImage(SrcImage, Image)
79 Возвращает true
```

<a id="sym-1270530"></a>

## FDataflowImage::CopyPixels

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 82 · function

```
bool FDataflowImage::CopyPixels(TArrayView64<FVector4f> InPixels)
```

Возвращает результат CopyRGBAPixels с аргументами InPixels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает CopyRGBAPixels(InPixels)
```

<a id="sym-1270531"></a>

## FDataflowImage::CopyRGBAPixels

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 87 · function

```
bool FDataflowImage::CopyRGBAPixels(TArrayView64<FVector4f> Pixels)
```

AST · строки 87–100

```
89 Если (Image.Format != ERawImageFormat::Type::RGBA32F)
91   Возвращает false
93 Если ((GetWidth() * GetHeight()) != Pixels.Num())
95   Возвращает false
97 Объявляет — const FImageView SrcImage(Pixels.GetData(), GetWidth(), GetHeight(), /*NumSlices*/1, ERawImageFormat::Type::RGBA32F, EGammaSpace::Linear);
98 Вызывает FImageCore::CopyImage(SrcImage, Image)
99 Возвращает true
```

<a id="sym-1270532"></a>

## FDataflowImage::ConvertToRGBA32F

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 102 · function

```
void FDataflowImage::ConvertToRGBA32F()
```

Передаёт управление Image.ChangeFormat с аргументами ERawImageFormat::RGBA32F, EGammaSpace::Linear. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Image.ChangeFormat(ERawImageFormat::RGBA32F, EGammaSpace::Linear)
```

<a id="sym-1270533"></a>

## FDataflowImage::ReadChannel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 107 · function

```
void FDataflowImage::ReadChannel(EDataflowImageChannel Channel,FDataflowImage & OutImage) const
```

AST · строки 107–132

```
109 Если (Image.Format == ERawImageFormat::R32F)
111   Вызывает OutImage.CreateR32F(GetWidth(), GetHeight())
113   Вызывает FImageCore::CopyImage(this->Image, OutImage.Image)
115 Иначе
115   Если (Image.Format == ERawImageFormat::RGBA32F)
117     Вызывает OutImage.CreateR32F(GetWidth(), GetHeight())
118     Объявляет — TArrayView64<float> DstPixels = OutImage.Image.AsR32F();
120     Объявляет — const TArrayView64<const FLinearColor> SrcPixels = Image.AsRGBA32F();
121     Цикл — for (int32 Pixel = 0; Pixel < SrcPixels.Num(); ++Pixel)
123       Объявляет — const FLinearColor& SrcColor = SrcPixels[Pixel];
124       Записывает в DstPixels[Pixel] значение SrcColor.Component((int32)Channel)
127   Иначе
130     Вызывает OutImage.CreateFromColor(GetWidth(), GetHeight(), FLinearColor::Black)
```

<a id="sym-1270534"></a>

## FDataflowImage::WriteChannel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 134 · function

```
void FDataflowImage::WriteChannel(EDataflowImageChannel Channel,const FDataflowImage & SrcImage)
```

AST · строки 134–204

```
136 Объявляет — FDataflowImage DefaultMinImage;
138 Объявляет — FImageView SrcImageView = SrcImage.Image;
139 Если (SrcImageView.GetWidth() == 0 || SrcImageView.GetHeight() == 0)
141   Вызывает DefaultMinImage.CreateFromColor(4, 4, FLinearColor::Black)
142   Записывает в SrcImageView значение DefaultMinImage.Image
145 Объявляет — FImage ResizedSrcImage;
146 Если (SrcImageView.GetWidth() != GetWidth() && SrcImageView.GetHeight() != GetHeight())
149   Вызывает ResizedSrcImage.Init(GetWidth(), GetHeight(), SrcImageView.Format, EGammaSpace::Linear)
150   Вызывает FImageCore::ResizeImage(SrcImageView, ResizedSrcImage)
151   Записывает в SrcImageView значение ResizedSrcImage
154 Объявляет — FImage SingleChannelSrcImage;
155 Если (SrcImageView.Format != ERawImageFormat::R32F)
157   Вызывает SingleChannelSrcImage.Init(GetWidth(), GetHeight(), ERawImageFormat::R32F, EGammaSpace::Linear)
158   Если (SrcImageView.Format == ERawImageFormat::RGBA32F)
161     Объявляет — TArrayView64<float> DstPixels = SingleChannelSrcImage.AsR32F();
163     Объявляет — const TArrayView64<const FLinearColor> SrcPixels = SrcImageView.AsRGBA32F();
164     Цикл — for (int32 Pixel = 0; Pixel < SrcPixels.Num(); ++Pixel)
166       Объявляет — const FLinearColor& SrcColor = SrcPixels[Pixel];
167       Объявляет — const float Value = SrcColor.LinearRGBToHSV().B;
168       Записывает в DstPixels[Pixel] значение Value
171   Иначе
174     Вызывает SingleChannelSrcImage.RawData.Init(0, SingleChannelSrcImage.RawData.Num())
176   Записывает в SrcImageView значение SingleChannelSrcImage
179 Вызывает ensure(SrcImageView.GetWidth() == GetWidth())
180 Вызывает ensure(SrcImageView.GetHeight() == GetHeight())
181 Вызывает ensure(SrcImageView.Format == ERawImageFormat::R32F)
184 Если (Image.Format == ERawImageFormat::R32F)
186   Вызывает FImageCore::CopyImage(SrcImageView, Image)
188 Иначе
188   Если (Image.Format == ERawImageFormat::RGBA32F)
190     Объявляет — const TArrayView64<const float> SrcPixels = SrcImageView.AsR32F();
192     Объявляет — TArrayView64<FLinearColor> DstPixels = Image.AsRGBA32F();
193     Цикл — for (int32 Pixel = 0; Pixel < DstPixels.Num(); ++Pixel)
195       Объявляет — const float& SrcValue = SrcPixels[Pixel];
196       Записывает в DstPixels[Pixel].Component((int32)Channel) значение SrcValue
199   Иначе
202     Вызывает ensure(false)
```

<a id="sym-1270535"></a>

## FDataflowImage::Serialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImage.cpp, строка 206 · function

```
bool FDataflowImage::Serialize(FArchive & Ar)
```

AST · строки 206–228

```
208 Объявляет — FImageInfo Info(Image);
209 Объявляет — uint8 FormatAsInt = static_cast<uint8>(Info.Format);
210 Объявляет — uint8 GammaSpaceAsInt = static_cast<uint8>(Info.GammaSpace);
212 Операция — Ar << Info.SizeX
213 Операция — Ar << Info.SizeY
214 Операция — Ar << Info.NumSlices
215 Операция — Ar << FormatAsInt
216 Операция — Ar << GammaSpaceAsInt
218 Если (Ar.IsLoading())
220   Записывает в Info.Format значение static_cast<ERawImageFormat::Type>(FormatAsInt)
221   Записывает в Info.GammaSpace значение static_cast<EGammaSpace>(GammaSpaceAsInt)
222   Вызывает Image.Init(Info)
225 Операция — Ar << Image.RawData
227 Возвращает true
```

<a id="sym-1270536"></a>

## UE::Dataflow::RegisterDataflowImageNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 11 · function

```
void UE::Dataflow::RegisterDataflowImageNodes()
```

AST · строки 11–17

```
13 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowConvertToResolutionNode)
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowImageFromColorNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowImageSplitChannelsNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowImageCombineChannelsNode)
```

<a id="sym-1270537"></a>

## FDataflowConvertToResolutionNode::FDataflowConvertToResolutionNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 22 · function

```
FDataflowConvertToResolutionNode::FDataflowConvertToResolutionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 22–27

```
23 Инициализирует — :FDataflowNode(InParam, InGuid)
25 Вызывает RegisterInputConnection(&Value)
26 Вызывает RegisterOutputConnection(&Resolution)
```

<a id="sym-1270538"></a>

## FDataflowConvertToResolutionNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 29 · function

```
void FDataflowConvertToResolutionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 29–102

```
31 Операция — using FResolutionPair = TPair<EDataflowImageResolution, EDataflowImageResolution>;
32 Объявляет — constexpr EDataflowImageResolution ResolutionsArray[] = { EDataflowImageResolution::Resolution16, EDataflowImageResolution::Resolution32, EDataflowImageResolution::Resolution64, EDataflowImageResolution::Resolution128, EDataflowImageResolution::Resolution256, EDataflowImageResolution::Resolution512, EDataflowImageResolution::Resolution1024, EDataflowImageResolution::Resolution2048, EDataflowImageResolution::Resolution4096, EDataflowImageResolution::Resolution8192, };
45 Объявляет — constexpr int32 NumResolutions = int32(sizeof(ResolutionsArray) / sizeof(EDataflowImageResolution));
47 Объявляет — auto GetPrevious = [&ResolutionsArray](int32 Value) -> EDataflowImageResolution { for (int32 Index = 1; Index < NumResolutions; ++Index) { if (Value < (int32)ResolutionsArray[Index]) { return ResolutionsArray[Index - 1]; } } return EDataflowImageResolution::Resolution8192; };
59 Объявляет — auto GetNext = [&ResolutionsArray](int32 Value) -> EDataflowImageResolution { for (int32 Index = (NumResolutions-2); Index >= 0 ; --Index) { if (Value > (int32)ResolutionsArray[Index]) { return ResolutionsArray[Index + 1]; } } return EDataflowImageResolution::Resolution16; };
71 Если (Out->IsA(&Resolution))
74   Объявляет — const int32 InValue = FMath::Clamp(GetValue(Context, &Value), 0.0, (double)TNumericLimits<int32>::Max());
76   Объявляет — const EDataflowImageResolution PrevResolution = GetPrevious(InValue);
77   Объявляет — const EDataflowImageResolution NextResolution = GetNext(InValue);
79   Объявляет — EDataflowImageResolution OutResolution = EDataflowImageResolution::Resolution16;
80   Если (Method == EDataflowConvertToResolutionMethod::UseClosest)
82     Если ((InValue - (int32)PrevResolution) < ((int32)NextResolution - InValue))
84       Записывает в OutResolution значение PrevResolution
86     Иначе
88       Записывает в OutResolution значение NextResolution
91   Иначе
91     Если (Method == EDataflowConvertToResolutionMethod::UsePrevious)
93       Записывает в OutResolution значение PrevResolution
95     Иначе
95       Если (Method == EDataflowConvertToResolutionMethod::UseNext)
97         Записывает в OutResolution значение NextResolution
100   Вызывает SetValue(Context, MoveTemp(OutResolution), &Resolution)
```

<a id="sym-1270539"></a>

## FDataflowConvertToResolutionNode::Evaluate::__anone6eccefb0102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 48 · function

```
EDataflowImageResolution FDataflowConvertToResolutionNode::Evaluate::__anone6eccefb0102(int32 Value)
```

Лямбда AST · строки 48–57

```
47 Захват лямбды — [&ResolutionsArray]
49 Цикл — for (int32 Index = 1; Index < NumResolutions; ++Index)
51   Если (Value < (int32)ResolutionsArray[Index])
53     Возвращает ResolutionsArray[Index - 1]
56 Возвращает EDataflowImageResolution::Resolution8192
```

<a id="sym-1270540"></a>

## FDataflowConvertToResolutionNode::Evaluate::__anone6eccefb0202

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 60 · function

```
EDataflowImageResolution FDataflowConvertToResolutionNode::Evaluate::__anone6eccefb0202(int32 Value)
```

Лямбда AST · строки 60–69

```
59 Захват лямбды — [&ResolutionsArray]
61 Цикл — for (int32 Index = (NumResolutions-2); Index >= 0 ; --Index)
63   Если (Value > (int32)ResolutionsArray[Index])
65     Возвращает ResolutionsArray[Index + 1]
68 Возвращает EDataflowImageResolution::Resolution16
```

<a id="sym-1270541"></a>

## FDataflowImageFromColorNode::FDataflowImageFromColorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 106 · function

```
FDataflowImageFromColorNode::FDataflowImageFromColorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 106–116

```
107 Инициализирует — :FDataflowNode(InParam, InGuid)
109 Вызывает RegisterInputConnection(&FillColor) .SetCanHidePin(true) .SetPinIsHidden(true)
112 Вызывает RegisterInputConnection(&Resolution) .SetCanHidePin(true) .SetPinIsHidden(true)
115 Вызывает RegisterOutputConnection(&Image)
```

<a id="sym-1270542"></a>

## FDataflowImageFromColorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 118 · function

```
void FDataflowImageFromColorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 118–129

```
120 Если (Out->IsA(&Image))
122   Объявляет — const FLinearColor& InColor = GetValue(Context, &FillColor);
123   Объявляет — const EDataflowImageResolution& InResolution = GetValue(Context, &Resolution);
125   Объявляет — FDataflowImage OutImage;
126   Вызывает OutImage.CreateFromColor(InResolution, InColor)
127   Вызывает SetValue(Context, MoveTemp(OutImage), &Image)
```

<a id="sym-1270543"></a>

## FDataflowImageSplitChannelsNode::FDataflowImageSplitChannelsNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 133 · function

```
FDataflowImageSplitChannelsNode::FDataflowImageSplitChannelsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 133–141

```
134 Инициализирует — :FDataflowNode(InParam, InGuid)
136 Вызывает RegisterInputConnection(&Image)
137 Вызывает RegisterOutputConnection(&Red)
138 Вызывает RegisterOutputConnection(&Green)
139 Вызывает RegisterOutputConnection(&Blue)
140 Вызывает RegisterOutputConnection(&Alpha)
```

<a id="sym-1270544"></a>

## FDataflowImageSplitChannelsNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 143 · function

```
void FDataflowImageSplitChannelsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 143–169

```
145 Объявляет — auto EvaluateForChannel = [this](UE::Dataflow::FContext& Context, EDataflowImageChannel Channel, const FDataflowImage* OutputRef) { FDataflowImage OutImage; const FDataflowImage& InImage = GetValue(Context, &Image); InImage.ReadChannel(Channel, OutImage); SetValue(Context, MoveTemp(OutImage), OutputRef); };
153 Если (Out->IsA(&Red))
155   Вызывает EvaluateForChannel(Context, EDataflowImageChannel::Red, &Red)
157 Иначе
157   Если (Out->IsA(&Green))
159     Вызывает EvaluateForChannel(Context, EDataflowImageChannel::Green, &Green)
161   Иначе
161     Если (Out->IsA(&Blue))
163       Вызывает EvaluateForChannel(Context, EDataflowImageChannel::Blue, &Blue)
165     Иначе
165       Если (Out->IsA(&Alpha))
167         Вызывает EvaluateForChannel(Context, EDataflowImageChannel::Alpha, &Alpha)
```

<a id="sym-1270545"></a>

## FDataflowImageSplitChannelsNode::Evaluate::__anone6eccefb0302

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 146 · function

```
FDataflowImageSplitChannelsNode::Evaluate::__anone6eccefb0302(UE::Dataflow::FContext& Context, EDataflowImageChannel Channel, const FDataflowImage* OutputRef)
```

Лямбда AST · строки 146–151

```
145 Захват лямбды — [this]
147 Объявляет — FDataflowImage OutImage;
148 Объявляет — const FDataflowImage& InImage = GetValue(Context, &Image);
149 Вызывает InImage.ReadChannel(Channel, OutImage)
150 Вызывает SetValue(Context, MoveTemp(OutImage), OutputRef)
```

<a id="sym-1270546"></a>

## FDataflowImageCombineChannelsNode::FDataflowImageCombineChannelsNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 173 · function

```
FDataflowImageCombineChannelsNode::FDataflowImageCombineChannelsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 173–181

```
174 Инициализирует — :FDataflowNode(InParam, InGuid)
176 Вызывает RegisterInputConnection(&Red)
177 Вызывает RegisterInputConnection(&Green)
178 Вызывает RegisterInputConnection(&Blue)
179 Вызывает RegisterInputConnection(&Alpha)
180 Вызывает RegisterOutputConnection(&Image)
```

<a id="sym-1270547"></a>

## FDataflowImageCombineChannelsNode::GetUserDefinedResolution

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 183 · function

```
void FDataflowImageCombineChannelsNode::GetUserDefinedResolution(const TArray<const FDataflowImage * > & Images,int32 & OutWidth,int32 & OutHeight) const
```

AST · строки 183–227

```
186 Записывает в OutWidth значение (int32)Resolution
187 Записывает в OutHeight значение (int32)Resolution
189 Если (ResolutionOptions == EDataflowImageCombineResolutionOption::UserDefined || Images.Num() == 0)
192   Завершает вызов без значения
195 Если (Images[0])
197   Объявляет — int32 PotentialW = Images[0]->GetWidth();
198   Объявляет — int32 PotentialH = Images[0]->GetHeight();
199   Перебор — for (const FDataflowImage* ImageEntry : Images)
201     Если (ImageEntry)
203       Объявляет — const int32 ImageW = ImageEntry->GetWidth();
204       Объявляет — const int32 ImageH = ImageEntry->GetHeight();
205       Если (ImageW > 0 && ImageH > 0)
207         Если (ResolutionOptions == EDataflowImageCombineResolutionOption::Highest)
209           Записывает в PotentialW значение FMath::Max(PotentialW, ImageW)
210           Записывает в PotentialH значение FMath::Max(PotentialH, ImageH)
212         Иначе
212           Если (ResolutionOptions == EDataflowImageCombineResolutionOption::Lowest)
214             Записывает в PotentialW значение FMath::Min(PotentialW, ImageW)
215             Записывает в PotentialH значение FMath::Min(PotentialH, ImageH)
221   Если (PotentialW > 0 && PotentialH > 0)
223     Записывает в OutWidth значение PotentialW
224     Записывает в OutHeight значение PotentialH
```

<a id="sym-1270548"></a>

## FDataflowImageCombineChannelsNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.cpp, строка 229 · function

```
void FDataflowImageCombineChannelsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 229–253

```
231 Если (Out->IsA(&Image))
233   Объявляет — const FDataflowImage& InRed = GetValue(Context, &Red);
234   Объявляет — const FDataflowImage& InGreen = GetValue(Context, &Green);
235   Объявляет — const FDataflowImage& InBlue = GetValue(Context, &Blue);
236   Объявляет — const FDataflowImage& InAlpha = GetValue(Context, &Alpha);
237   Объявляет — const TArray<const FDataflowImage*> InImages = { &InRed, &InGreen, &InBlue, &InAlpha };
239   Объявляет — FDataflowImage OutImage;
241   Объявляет — int32 OutWidth = 0;
242   Объявляет — int32 OutHeight= 0;
243   Вызывает GetUserDefinedResolution(InImages, OutWidth, OutHeight)
244   Вызывает OutImage.CreateRGBA32F(OutWidth, OutHeight)
246   Вызывает OutImage.WriteChannel(EDataflowImageChannel::Red, InRed)
247   Вызывает OutImage.WriteChannel(EDataflowImageChannel::Green, InGreen)
248   Вызывает OutImage.WriteChannel(EDataflowImageChannel::Blue, InBlue)
249   Вызывает OutImage.WriteChannel(EDataflowImageChannel::Alpha, InAlpha)
251   Вызывает SetValue(Context, MoveTemp(OutImage), &Image)
```

<a id="sym-1270549"></a>

## FDataflowConvertToResolutionNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 45 · prototype

```
void FDataflowConvertToResolutionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270538)

<a id="sym-1270550"></a>

## FDataflowImageFromColorNode::FDataflowImageFromColorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 59 · prototype

```
FDataflowImageFromColorNode::FDataflowImageFromColorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270541)

<a id="sym-1270551"></a>

## FDataflowImageFromColorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 74 · prototype

```
void FDataflowImageFromColorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270542)

<a id="sym-1270552"></a>

## FDataflowImageSplitChannelsNode::FDataflowImageSplitChannelsNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 88 · prototype

```
FDataflowImageSplitChannelsNode::FDataflowImageSplitChannelsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270543)

<a id="sym-1270553"></a>

## FDataflowImageSplitChannelsNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 111 · prototype

```
void FDataflowImageSplitChannelsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270544)

<a id="sym-1270554"></a>

## FDataflowImageCombineChannelsNode::FDataflowImageCombineChannelsNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 133 · prototype

```
FDataflowImageCombineChannelsNode::FDataflowImageCombineChannelsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270546)

<a id="sym-1270555"></a>

## FDataflowImageCombineChannelsNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 164 · prototype

```
void FDataflowImageCombineChannelsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270548)

<a id="sym-1270556"></a>

## FDataflowImageCombineChannelsNode::GetUserDefinedResolution

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 166 · prototype

```
void FDataflowImageCombineChannelsNode::GetUserDefinedResolution(const TArray<const FDataflowImage * > & Images,int32 & OutWidth,int32 & OutHeight) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270547)

<a id="sym-1270557"></a>

## UE::Dataflow::RegisterDataflowImageNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowImageNodes.h, строка 171 · prototype

```
void UE::Dataflow::RegisterDataflowImageNodes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270536)

<a id="sym-1270558"></a>

## FDataflowInput::FDataflowInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 23 · function

```
FDataflowInput::FDataflowInput(const UE::Dataflow::FInputParameters & Param)
```

AST · строки 23–27

```
24 Инициализирует — : FDataflowConnection(UE::Dataflow::FPin::EDirection::INPUT, Param) , Connection(nullptr)
26 Пустое тело функции.
```

<a id="sym-1270559"></a>

## FDataflowInput::IsConnected

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 29 · function

```
bool FDataflowInput::IsConnected() const
```

AST · строки 29–32

```
31 Возвращает (Connection != nullptr)
```

<a id="sym-1270560"></a>

## FDataflowInput::CheckRequired

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 34 · function

```
void FDataflowInput::CheckRequired(UE::Dataflow::FContext & Context) const
```

AST · строки 34–41

```
36 Если (IsRequired() && !IsConnected())
38   Объявляет — const FText WarningMessage = FText::Format(LOCTEXT("InputRequiredMessage", "Input {0} is required but not connected"), FText::FromName(GetName()));
39   Вызывает Context.Warning(WarningMessage, this->OwningNode)
```

<a id="sym-1270561"></a>

## FDataflowInput::AddConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 43 · function

```
bool FDataflowInput::AddConnection(FDataflowConnection * InOutput)
```

AST · строки 43–52

```
45 Если (GetType() == InOutput->GetType())
47   Записывает в Connection значение (FDataflowOutput*)InOutput
48   Вызывает GetOwningNode()->Invalidate()
49   Возвращает true
51 Возвращает false
```

<a id="sym-1270562"></a>

## FDataflowInput::RemoveConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 54 · function

```
bool FDataflowInput::RemoveConnection(FDataflowConnection * InOutput)
```

AST · строки 54–63

```
56 Если (ensure(Connection == (FDataflowOutput*)InOutput))
58   Записывает в Connection значение nullptr
59   Вызывает GetOwningNode()->Invalidate()
60   Возвращает true
62 Возвращает false
```

<a id="sym-1270563"></a>

## FDataflowInput::GetConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 65 · function

```
void FDataflowInput::GetConnections(TArray<FDataflowConnection * > & OutConnections) const
```

Передаёт управление OutConnections.Add с аргументами Connection. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает OutConnections.Add(Connection)
```

<a id="sym-1270564"></a>

## FDataflowInput::GetConnectedOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 70 · function

```
TArray<FDataflowOutput * > FDataflowInput::GetConnectedOutputs()
```

AST · строки 70–78

```
72 Объявляет — TArray<FDataflowOutput* > RetList;
73 Если (FDataflowOutput* Conn = GetConnection())
75   Вызывает RetList.Add(Conn)
77 Возвращает RetList
```

<a id="sym-1270565"></a>

## FDataflowInput::GetConnectedOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 80 · function

```
const TArray<const FDataflowOutput * > FDataflowInput::GetConnectedOutputs() const
```

AST · строки 80–88

```
82 Объявляет — TArray<const FDataflowOutput* > RetList;
83 Если (const FDataflowOutput* Conn = GetConnection())
85   Вызывает RetList.Add(Conn)
87 Возвращает RetList
```

<a id="sym-1270566"></a>

## FDataflowInput::Invalidate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 90 · function

```
void FDataflowInput::Invalidate(const UE::Dataflow::FTimestamp & ModifiedTimestamp)
```

Передаёт управление OwningNode->Invalidate с аргументами ModifiedTimestamp. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает OwningNode->Invalidate(ModifiedTimestamp)
```

<a id="sym-1270567"></a>

## FDataflowInput::PullValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 95 · function

```
void FDataflowInput::PullValue(UE::Dataflow::FContext & Context) const
```

AST · строки 95–105

```
97 Если (GetConnectedOutputs().Num())
99   Вызывает ensure(GetConnectedOutputs().Num() == 1)
100   Если (const FDataflowOutput* ConnectionOut = GetConnection())
102     Вызывает ConnectionOut->Evaluate(Context)
```

<a id="sym-1270568"></a>

## FDataflowInput::FixAndPropagateType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 107 · function

```
void FDataflowInput::FixAndPropagateType(FName InType)
```

AST · строки 107–138

```
109 Вызывает check(InType.ToString().StartsWith(GetType().ToString()))
110 Вызывает check(!FDataflowConnection::IsAnyType(InType))
112 Если (GetType() != InType)
114   Вызывает SetTypeInternal(InType)
115   Записывает в bHasConcreteType значение true
119   Если (const FDataflowReRouteNode* const ReRouteNode = OwningNode->AsType<FDataflowReRouteNode>())
121     Перебор — for (FDataflowOutput* const ReRouteOutput : ReRouteNode->GetOutputs())
123       Если (ReRouteOutput)
125         Вызывает ReRouteOutput->FixAndPropagateType(InType)
130   Вызывает OwningNode->NotifyConnectionTypeChanged(this)
133   Если (FDataflowOutput* const Output = GetConnection())
135     Вызывает Output->FixAndPropagateType(InType)
```

<a id="sym-1270569"></a>

## FDataflowArrayInput::FDataflowArrayInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 140 · function

```
FDataflowArrayInput::FDataflowArrayInput(int32 InIndex,const UE::Dataflow::FArrayInputParameters & Param)
```

AST · строки 140–145

```
141 Инициализирует — : FDataflowInput(Param) , Index(InIndex) , ElementOffset(Param.InnerOffset) , ArrayProperty(Param.ArrayProperty)
145 Пустое тело функции.
```

<a id="sym-1270570"></a>

## FDataflowArrayInput::RealAddress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 147 · function

```
void * FDataflowArrayInput::RealAddress() const
```

AST · строки 147–160

```
149 Если (void* ContainerRealAddress = Super::RealAddress())
151   Если (ArrayProperty)
153     Если (void* const AddressAtIndex = ArrayProperty->GetValueAddressAtIndex_Direct(ArrayProperty->Inner, ContainerRealAddress, Index))
155       Возвращает (void*)((size_t)AddressAtIndex + (size_t)ElementOffset)
159 Возвращает nullptr
```

<a id="sym-1270571"></a>

## FDataflowOutput::FDataflowOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 169 · function

```
FDataflowOutput::FDataflowOutput(const UE::Dataflow::FOutputParameters & Param)
```

AST · строки 169–173

```
170 Инициализирует — : FDataflowConnection(UE::Dataflow::FPin::EDirection::OUTPUT, Param)
172 Записывает в OutputLock значение MakeShared<FCriticalSection>()
```

<a id="sym-1270572"></a>

## FDataflowOutput::GetConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 175 · function

```
const TArray<FDataflowInput * > & FDataflowOutput::GetConnections() const
```

Границы Ctags · строки 175–175

```
175 Возвращает Connections
```

<a id="sym-1270573"></a>

## FDataflowOutput::GetConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 176 · function

```
TArray<FDataflowInput * > & FDataflowOutput::GetConnections()
```

Границы Ctags · строки 176–176

```
176 Возвращает Connections
```

<a id="sym-1270574"></a>

## FDataflowOutput::GetConnectedInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 178 · function

```
const TArray<const FDataflowInput * > FDataflowOutput::GetConnectedInputs() const
```

AST · строки 178–187

```
180 Объявляет — TArray<const FDataflowInput*> RetList;
181 Вызывает RetList.Reserve(Connections.Num())
182 Перебор — for (FDataflowInput* Ptr : Connections)
184   Вызывает RetList.Add(Ptr)
186 Возвращает RetList
```

<a id="sym-1270575"></a>

## FDataflowOutput::GetConnectedInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 189 · function

```
TArray<FDataflowInput * > FDataflowOutput::GetConnectedInputs()
```

AST · строки 189–198

```
191 Объявляет — TArray<FDataflowInput*> RetList;
192 Вызывает RetList.Reserve(Connections.Num())
193 Перебор — for (FDataflowInput* Ptr : Connections)
195   Вызывает RetList.Add(Ptr)
197 Возвращает RetList
```

<a id="sym-1270576"></a>

## FDataflowOutput::AddConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 200 · function

```
bool FDataflowOutput::AddConnection(FDataflowConnection * InOutput)
```

AST · строки 200–208

```
202 Если (GetType() == InOutput->GetType())
204   Вызывает Connections.Add((FDataflowInput*)InOutput)
205   Возвращает true
207 Возвращает false
```

<a id="sym-1270577"></a>

## FDataflowOutput::RemoveConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 210 · function

```
bool FDataflowOutput::RemoveConnection(FDataflowConnection * InInput)
```

AST · строки 210–213

```
212 Вызывает Connections.RemoveSwap((FDataflowInput*)InInput)
212 Возвращает true
```

<a id="sym-1270578"></a>

## FDataflowOutput::GetConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 215 · function

```
void FDataflowOutput::GetConnections(TArray<FDataflowConnection * > & OutConnections) const
```

Передаёт управление OutConnections.Append с аргументами Connections. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает OutConnections.Append(Connections)
```

<a id="sym-1270579"></a>

## FDataflowOutput::SetPassthroughInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 220 · function

```
FDataflowOutput & FDataflowOutput::SetPassthroughInput(const UE::Dataflow::FConnectionReference & Reference)
```

Границы Ctags · строки 220–227

```
222 Вызывает check(OwningNode)
223 Объявляет — const FDataflowInput* const PassthroughInput = OwningNode->FindInput(Reference);
224 Вызывает check(PassthroughInput)
225 Записывает в PassthroughKey значение PassthroughInput->GetConnectionKey()
226 Возвращает *this
```

<a id="sym-1270580"></a>

## FDataflowOutput::SetPassthroughInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 229 · function

```
FDataflowOutput & FDataflowOutput::SetPassthroughInput(const UE::Dataflow::FConnectionKey & Key)
```

Границы Ctags · строки 229–234

```
231 Вызывает check(Key == UE::Dataflow::FConnectionKey::Invalid || !OwningNode || OwningNode->FindInput(Key))
232 Записывает в PassthroughKey значение Key
233 Возвращает *this
```

<a id="sym-1270581"></a>

## FDataflowOutput::GetPassthroughInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 236 · function

```
const FDataflowInput * FDataflowOutput::GetPassthroughInput() const
```

AST · строки 236–239

```
238 Возвращает OwningNode ? OwningNode->FindInput(PassthroughKey) : nullptr
```

<a id="sym-1270582"></a>

## FDataflowOutput::Invalidate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 241 · function

```
void FDataflowOutput::Invalidate(const UE::Dataflow::FTimestamp & ModifiedTimestamp)
```

AST · строки 241–250

```
243 Перебор — for (FDataflowConnection* Connection : GetConnections())
245   Если (Connection)
247     Вызывает Connection->Invalidate(ModifiedTimestamp)
```

<a id="sym-1270583"></a>

## FDataflowOutput::HasValidData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 252 · function

```
bool FDataflowOutput::HasValidData(UE::Dataflow::FContext & Context) const
```

AST · строки 252–263

```
254 Если (HasFrozenValue())
256   Возвращает true
258 Если (OwningNode && Context.HasData(CacheKey(), OwningNode->GetTimestamp()))
260   Возвращает true
262 Возвращает false
```

<a id="sym-1270584"></a>

## FDataflowOutput::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 265 · function

```
bool FDataflowOutput::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 265–279

```
267 Вызывает check(OwningNode)
269 Если (IsOwningNodeEnabled())
271   Возвращает Context.Evaluate(*this)
273 Иначе
273   Если (const FDataflowInput* const PassthroughInput = GetPassthroughInput())
275     Вызывает ForwardInput(PassthroughInput, Context)
276     Возвращает true
278 Возвращает false
```

<a id="sym-1270585"></a>

## FDataflowOutput::EvaluateImpl

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 281 · function

```
bool FDataflowOutput::EvaluateImpl(UE::Dataflow::FContext & Context) const
```

AST · строки 281–319

```
283 Если (HasFrozenValue())
285   Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowOutput::EvaluateImpl(): Node [%ls], Output [%ls] [FROZEN]", *GetOwningNode()->GetName().ToString(), *GetName().ToString())
286   Возвращает true
288 Иначе
290   Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowOutput::EvaluateImpl(): Node [%ls], Output [%ls]", *GetOwningNode()->GetName().ToString(), *GetName().ToString())
292   Если (Context.IsInCallstack(this))
294     Вызывает ensureMsgf(false, TEXT("Connection %s is already in the callstack, this is certainly because of a loop in the graph"), *GetName().ToString())
295     Возвращает false
299   Если (Context.HasData(CacheKey(), OwningNode->GetTimestamp()))
301     Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowOutput::EvaluateImpl(): Context has data, NodeTimestamp [%llu], CacheTimestamp [%llu]", OwningNode->GetTimestamp().Value, Context.GetTimestamp(CacheKey()).Value)
302     Возвращает true
306   Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FDataflowNode::Evaluate(): Node [%ls], Output [%ls], NodeTimestamp [%llu]", *GetOwningNode()->GetName().ToString(), *GetName().ToString(), OwningNode->GetTimestamp().Value)
308   Объявляет — UE::Dataflow::FContextScopedCallstack Callstack(Context, this);
309   Вызывает OwningNode->Evaluate(Context, this)
312   Если (!Context.HasData(CacheKey(), OwningNode->GetTimestamp()))
314     Вызывает this->SetNullValue(Context)
315     Возвращает false
318 Возвращает true
```

<a id="sym-1270586"></a>

## FDataflowOutput::EvaluateParallel

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 322 · function

```
TFuture<bool> FDataflowOutput::EvaluateParallel(UE::Dataflow::FContext & Context) const
```

AST · строки 322–325

```
324 Возвращает Async(EAsyncExecution::TaskGraph, [&]() -> bool { return this->Evaluate(Context); })
```

<a id="sym-1270587"></a>

## FDataflowOutput::EvaluateParallel::__anonff690fc00102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 324 · function

```
bool FDataflowOutput::EvaluateParallel::__anonff690fc00102()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — [&]
324 Возвращает this->Evaluate(Context)
```

<a id="sym-1270588"></a>

## FDataflowOutput::Freeze

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 327 · function

```
void FDataflowOutput::Freeze(UE::Dataflow::FContext & Context,FInstancedPropertyBag & FrozenProperties)
```

AST · строки 327–344

```
329 Если (GetOwningNode() && Property)
331   Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FDataflowOutput::Freeze(): Node [%ls], Output [%ls]", *GetOwningNode()->GetName().ToString(), *GetName().ToString())
333   Если (Evaluate(Context))
336     Объявляет — const uint8* const Data = (const uint8*)Context.GetUntypedData(CacheKey(), Property);
337     Объявляет — const uint8* const ContainerPtr = Data - Property->GetOffset_ForInternal();
339     Вызывает FrozenProperties.AddProperty(GetName(), Property)
340     Вызывает FrozenProperties.SetValue(GetName(), Property, ContainerPtr)
```

<a id="sym-1270589"></a>

## FDataflowOutput::HasFrozenValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 346 · function

```
bool FDataflowOutput::HasFrozenValue() const
```

AST · строки 346–349

```
348 Возвращает GetOwningNode() && GetOwningNode()->IsFrozen() && !UE::Dataflow::Private::bDisableFreezingState
```

<a id="sym-1270590"></a>

## FDataflowOutput::GetFrozenPropertyValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 351 · function

```
const uint8 * FDataflowOutput::GetFrozenPropertyValue(const uint8 * Default) const
```

AST · строки 351–367

```
353 Если (GetOwningNode())
355   Объявляет — const FInstancedPropertyBag& FrozenFroperties = GetOwningNode()->GetFrozenFroperties();
357   Если (const FPropertyBagPropertyDesc* PropertyDesc = FrozenFroperties.FindPropertyDescByName(GetName()))
359     Объявляет — const FConstStructView Value = FrozenFroperties.GetValue();
360     Если (Value.IsValid())
362       Возвращает Value.GetMemory() + PropertyDesc->CachedProperty->GetOffset_ForInternal()
366 Возвращает Default
```

<a id="sym-1270591"></a>

## FDataflowOutput::ForwardInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 369 · function

```
void FDataflowOutput::ForwardInput(const UE::Dataflow::FConnectionReference & InputReference,UE::Dataflow::FContext & Context) const
```

AST · строки 369–376

```
371 Если (Property && OwningNode)
373   Объявляет — const FDataflowInput* InputToForward = OwningNode->FindInput(InputReference);
374   Вызывает ForwardInput(InputToForward, Context)
```

<a id="sym-1270592"></a>

## FDataflowOutput::ForwardInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 378 · function

```
void FDataflowOutput::ForwardInput(const FDataflowInput * Input,UE::Dataflow::FContext & Context) const
```

AST · строки 378–400

```
380 Если (Property && OwningNode)
382   Если (Input && Input->GetConnectedOutputs().Num())
384     Вызывает ensure(Input->GetType() == GetType())
385     Вызывает ensure(Input->GetConnectedOutputs().Num() == 1)
386     Если (const FDataflowOutput* ConnectionOut = Input->GetConnection())
388       Вызывает Input->PullValue(Context)
389       Если (Context.HasData(ConnectionOut->CacheKey()))
391         Вызывает Context.SetDataReference(CacheKey(), Property, ConnectionOut->CacheKey(), GetOwningNodeTimestamp())
392         Завершает вызов без значения
398 Вызывает SetNullValue(Context)
```

<a id="sym-1270593"></a>

## FDataflowOutput::SetNullValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 402 · function

```
void FDataflowOutput::SetNullValue(UE::Dataflow::FContext & Context) const
```

AST · строки 402–409

```
404 Если (Property && OwningNode)
407   Вызывает Context.SetNullData(CacheKey(), Property, GetOwningNodeGuid(), GetOwningNodeValueHash(), GetOwningNodeTimestamp())
```

<a id="sym-1270594"></a>

## FDataflowOutput::FixAndPropagateType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 411 · function

```
void FDataflowOutput::FixAndPropagateType(FName InType)
```

AST · строки 411–445

```
413 Вызывает check(InType.ToString().StartsWith(GetType().ToString()))
414 Вызывает check(!FDataflowConnection::IsAnyType(InType))
416 Если (GetType() != InType)
418   Вызывает SetTypeInternal(InType)
419   Записывает в bHasConcreteType значение true
423   Если (const FDataflowReRouteNode* const ReRouteNode = OwningNode->AsType<FDataflowReRouteNode>())
425     Перебор — for (FDataflowInput* const RerouteInput : ReRouteNode->GetInputs())
427       Если (RerouteInput)
429         Вызывает RerouteInput->FixAndPropagateType(InType)
434   Вызывает OwningNode->NotifyConnectionTypeChanged(this)
437   Перебор — for (FDataflowInput* const Input : Connections)
439     Если (Input)
441       Вызывает Input->FixAndPropagateType(InType)
```

<a id="sym-1270595"></a>

## FDataflowArrayOutput::FDataflowArrayOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 449 · function

```
FDataflowArrayOutput::FDataflowArrayOutput(int32 InIndex,const UE::Dataflow::FArrayOutputParameters & Param)
```

AST · строки 449–454

```
450 Инициализирует — : FDataflowOutput(Param) , Index(InIndex) , ElementOffset(Param.InnerOffset) , ArrayProperty(Param.ArrayProperty)
454 Пустое тело функции.
```

<a id="sym-1270596"></a>

## FDataflowArrayOutput::RealAddress

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 456 · function

```
void * FDataflowArrayOutput::RealAddress() const
```

AST · строки 456–469

```
458 Если (void* ContainerRealAddress = Super::RealAddress())
460   Если (ArrayProperty)
462     Если (void* const AddressAtIndex = ArrayProperty->GetValueAddressAtIndex_Direct(ArrayProperty->Inner, ContainerRealAddress, Index))
464       Возвращает (void*)((size_t)AddressAtIndex + (size_t)ElementOffset)
468 Возвращает nullptr
```

<a id="sym-1270597"></a>

## FDataflowOutput::HasNodeFailedOrErrored

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowInputOutput.cpp, строка 471 · function

```
bool FDataflowOutput::HasNodeFailedOrErrored(UE::Dataflow::FContext & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 471–474

```
473 Возвращает false
```

<a id="sym-1270598"></a>

## UE::Dataflow::RegisterDataflowMathNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 14 · function

```
void UE::Dataflow::RegisterDataflowMathNodes()
```

AST с фрагментами · строки 14–58

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathAbsNode)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathAddNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathCeilNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathClampNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathConstantNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathCubeNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathDivideNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathExpNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathFloorNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathFracNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathInverseSquareRootNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathLogNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathLogXNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathMinimumNode_v2)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathMaximumNode_v2)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathMultiplyNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathNegateNode)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathOneMinusNode)
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathPowNode)
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathReciprocalNode)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathRoundNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathSignNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathSquareNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathSquareRootNode)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathSubtractNode)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathTruncNode)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathCosNode)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathSinNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathTanNode)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathArcCosNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathArcSinNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathArcTanNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathArcTan2Node)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathDegToRadNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathRadToDegNode)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathMinimumNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMathMaximumNode)
```

<a id="sym-1270599"></a>

## FDataflowMathOneInputOperatorNode::FDataflowMathOneInputOperatorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 63 · function

```
FDataflowMathOneInputOperatorNode::FDataflowMathOneInputOperatorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 63–66

```
64 Инициализирует — :FDataflowNode(InParam, InGuid)
65 Пустое тело функции.
```

<a id="sym-1270600"></a>

## FDataflowMathOneInputOperatorNode::RegisterInputsAndOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 68 · function

```
void FDataflowMathOneInputOperatorNode::RegisterInputsAndOutputs()
```

AST · строки 68–76

```
70 Вызывает RegisterInputConnection(&A)
71 Вызывает RegisterOutputConnection(&Result)
75 Вызывает SetOutputConcreteType(&Result, TDataflowSingleTypePolicy<float>::TypeName)
```

<a id="sym-1270601"></a>

## FDataflowMathOneInputOperatorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 78 · function

```
void FDataflowMathOneInputOperatorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 78–86

```
80 Если (Out->IsA(&Result))
82   Объявляет — const double InA = GetValue(Context, &A);
83   Объявляет — const double OutResult = ComputeResult(Context, InA);
84   Вызывает SetValue(Context, OutResult, &Result)
```

<a id="sym-1270602"></a>

## FDataflowMathTwoInputsOperatorNode::FDataflowMathTwoInputsOperatorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 90 · function

```
FDataflowMathTwoInputsOperatorNode::FDataflowMathTwoInputsOperatorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 90–93

```
91 Инициализирует — :FDataflowNode(InParam, InGuid)
92 Пустое тело функции.
```

<a id="sym-1270603"></a>

## FDataflowMathTwoInputsOperatorNode::RegisterInputsAndOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 95 · function

```
void FDataflowMathTwoInputsOperatorNode::RegisterInputsAndOutputs()
```

AST · строки 95–104

```
97 Вызывает RegisterInputConnection(&A)
98 Вызывает RegisterInputConnection(&B)
99 Вызывает RegisterOutputConnection(&Result)
103 Вызывает SetOutputConcreteType(&Result, TDataflowSingleTypePolicy<float>::TypeName)
```

<a id="sym-1270604"></a>

## FDataflowMathTwoInputsOperatorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 106 · function

```
void FDataflowMathTwoInputsOperatorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 106–115

```
108 Если (Out->IsA(&Result))
110   Объявляет — const double InA = GetValue(Context, &A);
111   Объявляет — const double InB = GetValue(Context, &B);
112   Объявляет — const double OutResult = ComputeResult(Context, InA, InB);
113   Вызывает SetValue(Context, OutResult, &Result)
```

<a id="sym-1270605"></a>

## FDataflowMathAddNode::FDataflowMathAddNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 119 · function

```
FDataflowMathAddNode::FDataflowMathAddNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 119–123

```
120 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
122 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270606"></a>

## FDataflowMathAddNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 125 · function

```
double FDataflowMathAddNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

AST · строки 125–128

```
127 Возвращает (InA + InB)
```

<a id="sym-1270607"></a>

## FDataflowMathSubtractNode::FDataflowMathSubtractNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 132 · function

```
FDataflowMathSubtractNode::FDataflowMathSubtractNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 132–136

```
133 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
135 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270608"></a>

## FDataflowMathSubtractNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 138 · function

```
double FDataflowMathSubtractNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

AST · строки 138–141

```
140 Возвращает (InA - InB)
```

<a id="sym-1270609"></a>

## FDataflowMathMultiplyNode::FDataflowMathMultiplyNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 145 · function

```
FDataflowMathMultiplyNode::FDataflowMathMultiplyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 145–149

```
146 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
148 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270610"></a>

## FDataflowMathMultiplyNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 151 · function

```
double FDataflowMathMultiplyNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

AST · строки 151–154

```
153 Возвращает (InA * InB)
```

<a id="sym-1270611"></a>

## FDataflowMathDivideNode::FDataflowMathDivideNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 158 · function

```
FDataflowMathDivideNode::FDataflowMathDivideNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 158–163

```
159 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
161 Вызывает RegisterInputsAndOutputs()
162 Вызывает RegisterInputConnection(&Fallback)
```

<a id="sym-1270612"></a>

## FDataflowMathDivideNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 165 · function

```
double FDataflowMathDivideNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

AST · строки 165–172

```
167 Если (InB == 0)
169   Возвращает GetValue(Context, &Fallback)
171 Возвращает (InA / InB)
```

<a id="sym-1270613"></a>

## FDataflowMathMinimumNode::FDataflowMathMinimumNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 176 · function

```
FDataflowMathMinimumNode::FDataflowMathMinimumNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 176–180

```
177 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
179 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270614"></a>

## FDataflowMathMinimumNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 182 · function

```
double FDataflowMathMinimumNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

Возвращает результат FMath::Min с аргументами InA, InB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FMath::Min(InA, InB)
```

<a id="sym-1270615"></a>

## FDataflowMathMinimumNode_v2::FDataflowMathMinimumNode_v2

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 189 · function

```
FDataflowMathMinimumNode_v2::FDataflowMathMinimumNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 189–199

```
190 Инициализирует — : FDataflowNode(InParam, InGuid)
192 Вызывает RegisterOutputConnection(&Result)
195 Цикл — for (int32 Index = 0; Index < NumInitialVariableInputs; ++Index)
197   Вызывает AddPins()
```

<a id="sym-1270616"></a>

## FDataflowMathMinimumNode_v2::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 201 · function

```
void FDataflowMathMinimumNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 201–214

```
203 Если (Out->IsA(&Result))
205   Объявляет — double MinValue = std::numeric_limits<double>::max();
206   Цикл — for (int32 Idx = 0; Idx < Inputs.Num(); ++Idx)
208     Объявляет — const double InputValue = GetValue(Context, GetConnectionReference(Idx));
209     Записывает в MinValue значение FMath::Min(InputValue, MinValue)
212   Вызывает SetValue(Context, MinValue, &Result)
```

<a id="sym-1270617"></a>

## FDataflowMathMinimumNode_v2::CanAddPin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 216 · function

```
bool FDataflowMathMinimumNode_v2::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–219

```
218 Возвращает true
```

<a id="sym-1270618"></a>

## FDataflowMathMinimumNode_v2::CanRemovePin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 221 · function

```
bool FDataflowMathMinimumNode_v2::CanRemovePin() const
```

AST · строки 221–224

```
223 Возвращает Inputs.Num() > 0
```

<a id="sym-1270619"></a>

## FDataflowMathMinimumNode_v2::GetConnectionReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 226 · function

```
UE::Dataflow::TConnectionReference<FDataflowNumericTypes> FDataflowMathMinimumNode_v2::GetConnectionReference(int32 Index) const
```

AST · строки 226–229

```
228 Возвращает { &Inputs[Index], Index, &Inputs }
```

<a id="sym-1270620"></a>

## FDataflowMathMinimumNode_v2::AddPins

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 231 · function

```
TArray<UE::Dataflow::FPin> FDataflowMathMinimumNode_v2::AddPins()
```

AST · строки 231–236

```
233 Объявляет — const int32 Index = Inputs.AddDefaulted();
234 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
235 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-1270621"></a>

## FDataflowMathMinimumNode_v2::GetPinsToRemove

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 238 · function

```
TArray<UE::Dataflow::FPin> FDataflowMathMinimumNode_v2::GetPinsToRemove() const
```

AST · строки 238–247

```
240 Объявляет — const int32 Index = (Inputs.Num() - 1);
241 Вызывает check(Inputs.IsValidIndex(Index))
242 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
244   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
246 Возвращает Super::GetPinsToRemove()
```

<a id="sym-1270622"></a>

## FDataflowMathMinimumNode_v2::OnPinRemoved

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 249 · function

```
void FDataflowMathMinimumNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 249–262

```
251 Объявляет — const int32 Index = Inputs.Num() - 1;
252 Вызывает check(Inputs.IsValidIndex(Index))
253 Ветка препроцессора — #if DO_CHECK
254   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
255   Вызывает check(Input)
256   Вызывает check(Input->GetName() == Pin.Name)
257   Вызывает check(Input->GetType() == Pin.Type)
259 Вызывает Inputs.SetNum(Index)
261 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-1270623"></a>

## FDataflowMathMinimumNode_v2::PostSerialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 264 · function

```
void FDataflowMathMinimumNode_v2::PostSerialize(const FArchive & Ar)
```

AST · строки 264–296

```
266 Если (Ar.IsLoading())
268   Вызывает check(Inputs.Num() >= 0)
270   Цикл — for (int32 Index = 0; Index < Inputs.Num(); ++Index)
272     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
274   Если (Ar.IsTransacting())
277     Объявляет — const int32 NumVariableInputs = (GetNumInputs() - NumOtherInputs);
278     Объявляет — const int32 NumInputs = Inputs.Num();
279     Если (NumVariableInputs > NumInputs)
283       Вызывает Inputs.SetNum(NumVariableInputs)
284       Цикл — for (int32 Index = NumInputs; Index < Inputs.Num(); ++Index)
286         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
288       Вызывает Inputs.SetNum(NumInputs)
291   Иначе
293     Вызывает ensureAlways(Inputs.Num() + NumOtherInputs == GetNumInputs())
```

<a id="sym-1270624"></a>

## FDataflowMathMaximumNode::FDataflowMathMaximumNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 300 · function

```
FDataflowMathMaximumNode::FDataflowMathMaximumNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 300–304

```
301 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
303 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270625"></a>

## FDataflowMathMaximumNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 306 · function

```
double FDataflowMathMaximumNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

Возвращает результат FMath::Max с аргументами InA, InB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает FMath::Max(InA, InB)
```

<a id="sym-1270626"></a>

## FDataflowMathMaximumNode_v2::FDataflowMathMaximumNode_v2

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 313 · function

```
FDataflowMathMaximumNode_v2::FDataflowMathMaximumNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 313–323

```
314 Инициализирует — : FDataflowNode(InParam, InGuid)
316 Вызывает RegisterOutputConnection(&Result)
319 Цикл — for (int32 Index = 0; Index < NumInitialVariableInputs; ++Index)
321   Вызывает AddPins()
```

<a id="sym-1270627"></a>

## FDataflowMathMaximumNode_v2::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 325 · function

```
void FDataflowMathMaximumNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 325–338

```
327 Если (Out->IsA(&Result))
329   Объявляет — double MaxValue = std::numeric_limits<double>::min();
330   Цикл — for (int32 Idx = 0; Idx < Inputs.Num(); ++Idx)
332     Объявляет — const double InputValue = GetValue(Context, GetConnectionReference(Idx));
333     Записывает в MaxValue значение FMath::Max(InputValue, MaxValue)
336   Вызывает SetValue(Context, MaxValue, &Result)
```

<a id="sym-1270628"></a>

## FDataflowMathMaximumNode_v2::CanAddPin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 340 · function

```
bool FDataflowMathMaximumNode_v2::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 340–343

```
342 Возвращает true
```

<a id="sym-1270629"></a>

## FDataflowMathMaximumNode_v2::CanRemovePin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 345 · function

```
bool FDataflowMathMaximumNode_v2::CanRemovePin() const
```

AST · строки 345–348

```
347 Возвращает Inputs.Num() > 0
```

<a id="sym-1270630"></a>

## FDataflowMathMaximumNode_v2::GetConnectionReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 350 · function

```
UE::Dataflow::TConnectionReference<FDataflowNumericTypes> FDataflowMathMaximumNode_v2::GetConnectionReference(int32 Index) const
```

AST · строки 350–353

```
352 Возвращает { &Inputs[Index], Index, &Inputs }
```

<a id="sym-1270631"></a>

## FDataflowMathMaximumNode_v2::AddPins

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 355 · function

```
TArray<UE::Dataflow::FPin> FDataflowMathMaximumNode_v2::AddPins()
```

AST · строки 355–360

```
357 Объявляет — const int32 Index = Inputs.AddDefaulted();
358 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
359 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-1270632"></a>

## FDataflowMathMaximumNode_v2::GetPinsToRemove

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 362 · function

```
TArray<UE::Dataflow::FPin> FDataflowMathMaximumNode_v2::GetPinsToRemove() const
```

AST · строки 362–371

```
364 Объявляет — const int32 Index = (Inputs.Num() - 1);
365 Вызывает check(Inputs.IsValidIndex(Index))
366 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
368   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
370 Возвращает Super::GetPinsToRemove()
```

<a id="sym-1270633"></a>

## FDataflowMathMaximumNode_v2::OnPinRemoved

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 373 · function

```
void FDataflowMathMaximumNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 373–386

```
375 Объявляет — const int32 Index = Inputs.Num() - 1;
376 Вызывает check(Inputs.IsValidIndex(Index))
377 Ветка препроцессора — #if DO_CHECK
378   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
379   Вызывает check(Input)
380   Вызывает check(Input->GetName() == Pin.Name)
381   Вызывает check(Input->GetType() == Pin.Type)
383 Вызывает Inputs.SetNum(Index)
385 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-1270634"></a>

## FDataflowMathMaximumNode_v2::PostSerialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 388 · function

```
void FDataflowMathMaximumNode_v2::PostSerialize(const FArchive & Ar)
```

AST · строки 388–420

```
390 Если (Ar.IsLoading())
392   Вызывает check(Inputs.Num() >= 0)
394   Цикл — for (int32 Index = 0; Index < Inputs.Num(); ++Index)
396     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
398   Если (Ar.IsTransacting())
401     Объявляет — const int32 NumVariableInputs = (GetNumInputs() - NumOtherInputs);
402     Объявляет — const int32 NumInputs = Inputs.Num();
403     Если (NumVariableInputs > NumInputs)
407       Вызывает Inputs.SetNum(NumVariableInputs)
408       Цикл — for (int32 Index = NumInputs; Index < Inputs.Num(); ++Index)
410         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
412       Вызывает Inputs.SetNum(NumInputs)
415   Иначе
417     Вызывает ensureAlways(Inputs.Num() + NumOtherInputs == GetNumInputs())
```

<a id="sym-1270635"></a>

## FDataflowMathReciprocalNode::FDataflowMathReciprocalNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 424 · function

```
FDataflowMathReciprocalNode::FDataflowMathReciprocalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 424–429

```
425 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
427 Вызывает RegisterInputsAndOutputs()
428 Вызывает RegisterInputConnection(&Fallback)
```

<a id="sym-1270636"></a>

## FDataflowMathReciprocalNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 431 · function

```
double FDataflowMathReciprocalNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 431–438

```
433 Если (InA == 0)
435   Возвращает GetValue(Context, &Fallback)
437 Возвращает (1.0 / InA)
```

<a id="sym-1270637"></a>

## FDataflowMathSquareNode::FDataflowMathSquareNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 442 · function

```
FDataflowMathSquareNode::FDataflowMathSquareNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 442–446

```
443 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
445 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270638"></a>

## FDataflowMathSquareNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 448 · function

```
double FDataflowMathSquareNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 448–451

```
450 Возвращает (InA * InA)
```

<a id="sym-1270639"></a>

## FDataflowMathCubeNode::FDataflowMathCubeNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 455 · function

```
FDataflowMathCubeNode::FDataflowMathCubeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 455–459

```
456 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
458 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270640"></a>

## FDataflowMathCubeNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 461 · function

```
double FDataflowMathCubeNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 461–464

```
463 Возвращает (InA * InA * InA)
```

<a id="sym-1270641"></a>

## FDataflowMathSquareRootNode::FDataflowMathSquareRootNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 468 · function

```
FDataflowMathSquareRootNode::FDataflowMathSquareRootNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 468–472

```
469 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
471 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270642"></a>

## FDataflowMathSquareRootNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 474 · function

```
double FDataflowMathSquareRootNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 474–482

```
476 Если (InA < 0)
479   Возвращает 0.0
481 Возвращает FMath::Sqrt(InA * InA)
```

<a id="sym-1270643"></a>

## FDataflowMathInverseSquareRootNode::FDataflowMathInverseSquareRootNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 486 · function

```
FDataflowMathInverseSquareRootNode::FDataflowMathInverseSquareRootNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 486–491

```
487 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
489 Вызывает RegisterInputsAndOutputs()
490 Вызывает RegisterInputConnection(&Fallback)
```

<a id="sym-1270644"></a>

## FDataflowMathInverseSquareRootNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 493 · function

```
double FDataflowMathInverseSquareRootNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 493–500

```
495 Если (InA == 0)
497   Возвращает GetValue(Context, &Fallback)
499 Возвращает FMath::InvSqrt(InA)
```

<a id="sym-1270645"></a>

## FDataflowMathNegateNode::FDataflowMathNegateNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 504 · function

```
FDataflowMathNegateNode::FDataflowMathNegateNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 504–508

```
505 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
507 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270646"></a>

## FDataflowMathNegateNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 510 · function

```
double FDataflowMathNegateNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 510–513

```
512 Возвращает -InA
```

<a id="sym-1270647"></a>

## FDataflowMathAbsNode::FDataflowMathAbsNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 517 · function

```
FDataflowMathAbsNode::FDataflowMathAbsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 517–521

```
518 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
520 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270648"></a>

## FDataflowMathAbsNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 523 · function

```
double FDataflowMathAbsNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Abs с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает FMath::Abs(InA)
```

<a id="sym-1270649"></a>

## FDataflowMathFloorNode::FDataflowMathFloorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 530 · function

```
FDataflowMathFloorNode::FDataflowMathFloorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 530–534

```
531 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
533 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270650"></a>

## FDataflowMathFloorNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 536 · function

```
double FDataflowMathFloorNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::FloorToDouble с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает FMath::FloorToDouble(InA)
```

<a id="sym-1270651"></a>

## FDataflowMathCeilNode::FDataflowMathCeilNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 543 · function

```
FDataflowMathCeilNode::FDataflowMathCeilNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 543–547

```
544 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
546 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270652"></a>

## FDataflowMathCeilNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 549 · function

```
double FDataflowMathCeilNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::CeilToDouble с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает FMath::CeilToDouble(InA)
```

<a id="sym-1270653"></a>

## FDataflowMathRoundNode::FDataflowMathRoundNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 556 · function

```
FDataflowMathRoundNode::FDataflowMathRoundNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 556–560

```
557 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
559 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270654"></a>

## FDataflowMathRoundNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 562 · function

```
double FDataflowMathRoundNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::RoundToDouble с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает FMath::RoundToDouble(InA)
```

<a id="sym-1270655"></a>

## FDataflowMathTruncNode::FDataflowMathTruncNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 569 · function

```
FDataflowMathTruncNode::FDataflowMathTruncNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 569–573

```
570 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
572 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270656"></a>

## FDataflowMathTruncNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 575 · function

```
double FDataflowMathTruncNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::TruncToDouble с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает FMath::TruncToDouble(InA)
```

<a id="sym-1270657"></a>

## FDataflowMathFracNode::FDataflowMathFracNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 582 · function

```
FDataflowMathFracNode::FDataflowMathFracNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 582–586

```
583 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
585 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270658"></a>

## FDataflowMathFracNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 588 · function

```
double FDataflowMathFracNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Frac с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает FMath::Frac(InA)
```

<a id="sym-1270659"></a>

## FDataflowMathPowNode::FDataflowMathPowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 595 · function

```
FDataflowMathPowNode::FDataflowMathPowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 595–599

```
596 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
598 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270660"></a>

## FDataflowMathPowNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 601 · function

```
double FDataflowMathPowNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

Возвращает результат FMath::Pow с аргументами InA, InB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает FMath::Pow(InA, InB)
```

<a id="sym-1270661"></a>

## FDataflowMathLogXNode::FDataflowMathLogXNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 608 · function

```
FDataflowMathLogXNode::FDataflowMathLogXNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 608–614

```
609 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
611 Записывает в Base.Value значение 10.0
612 Вызывает RegisterInputsAndOutputs()
613 Вызывает RegisterInputConnection(&Base)
```

<a id="sym-1270662"></a>

## FDataflowMathLogXNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 616 · function

```
double FDataflowMathLogXNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 616–624

```
618 Объявляет — const double InBase = GetValue(Context, &Base);
619 Если (InBase <= 0.f)
621   Возвращает 0.0
623 Возвращает FMath::LogX(InBase, InA)
```

<a id="sym-1270663"></a>

## FDataflowMathLogNode::FDataflowMathLogNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 628 · function

```
FDataflowMathLogNode::FDataflowMathLogNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 628–632

```
629 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
631 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270664"></a>

## FDataflowMathLogNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 634 · function

```
double FDataflowMathLogNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Loge с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает FMath::Loge(InA)
```

<a id="sym-1270665"></a>

## FDataflowMathExpNode::FDataflowMathExpNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 641 · function

```
FDataflowMathExpNode::FDataflowMathExpNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 641–645

```
642 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
644 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270666"></a>

## FDataflowMathExpNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 647 · function

```
double FDataflowMathExpNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Exp с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает FMath::Exp(InA)
```

<a id="sym-1270667"></a>

## FDataflowMathSignNode::FDataflowMathSignNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 654 · function

```
FDataflowMathSignNode::FDataflowMathSignNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 654–658

```
655 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
657 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270668"></a>

## FDataflowMathSignNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 660 · function

```
double FDataflowMathSignNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Sign с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает FMath::Sign(InA)
```

<a id="sym-1270669"></a>

## FDataflowMathOneMinusNode::FDataflowMathOneMinusNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 667 · function

```
FDataflowMathOneMinusNode::FDataflowMathOneMinusNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 667–671

```
668 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
670 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270670"></a>

## FDataflowMathOneMinusNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 673 · function

```
double FDataflowMathOneMinusNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 673–676

```
675 Возвращает (1.0 - InA)
```

<a id="sym-1270671"></a>

## FDataflowMathConstantNode::FDataflowMathConstantNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 680 · function

```
FDataflowMathConstantNode::FDataflowMathConstantNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 680–688

```
681 Инициализирует — : FDataflowNode(InParam, InGuid)
683 Вызывает RegisterOutputConnection(&Result)
687 Вызывает SetOutputConcreteType(&Result, TDataflowSingleTypePolicy<float>::TypeName)
```

<a id="sym-1270672"></a>

## FDataflowMathConstantNode::GetConstant

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 690 · function

```
double FDataflowMathConstantNode::GetConstant() const
```

AST · строки 690–712

```
692 Выбор ветви — switch (Constant)
694   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_Pi
694     Возвращает FMathd::Pi
695   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_HalfPi
695     Возвращает FMathd::HalfPi
696   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_TwoPi
696     Возвращает FMathd::TwoPi
697   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_FourPi
697     Возвращает FMathd::FourPi
698   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_InvPi
698     Возвращает FMathd::InvPi
699   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_InvTwoPi
699     Возвращает FMathd::InvTwoPi
700   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_Sqrt2
700     Возвращает FMathd::Sqrt2
701   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_InvSqrt2
701     Возвращает FMathd::InvSqrt2
702   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_Sqrt3
702     Возвращает FMathd::Sqrt3
703   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_InvSqrt3
703     Возвращает FMathd::InvSqrt3
704   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_E
704     Возвращает 2.71828182845904523536
705   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_Gamma
705     Возвращает 0.577215664901532860606512090082
706   Ветка EDataflowMathConstantsEnum::Dataflow_Math_Constants_GoldenRatio
706     Возвращает 1.618033988749894
707   Ветка default
708     Выходит из ближайшего цикла или switch — break;
710 Вызывает ensureMsgf(false, TEXT("Unexpected constant enum, returning a zero value. Is it missing from the list above ?"))
711 Возвращает 0.0
```

<a id="sym-1270673"></a>

## FDataflowMathConstantNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 714 · function

```
void FDataflowMathConstantNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 714–720

```
716 Если (Out->IsA(&Result))
718   Вызывает SetValue(Context, GetConstant(), &Result)
```

<a id="sym-1270674"></a>

## FDataflowMathClampNode::FDataflowMathClampNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 724 · function

```
FDataflowMathClampNode::FDataflowMathClampNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 724–732

```
725 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
727 Вызывает RegisterInputsAndOutputs()
728 Вызывает RegisterInputConnection(&Min)
729 Вызывает RegisterInputConnection(&Max)
730 Записывает в Min.Value значение 0.0
731 Записывает в Max.Value значение 1.0
```

<a id="sym-1270675"></a>

## FDataflowMathClampNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 734 · function

```
double FDataflowMathClampNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 734–739

```
736 Объявляет — const double InMin = GetValue(Context, &Min);
737 Объявляет — const double InMax = GetValue(Context, &Max);
738 Возвращает FMath::Clamp(InA, InMin, InMax)
```

<a id="sym-1270676"></a>

## FDataflowMathSinNode::FDataflowMathSinNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 747 · function

```
FDataflowMathSinNode::FDataflowMathSinNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 747–751

```
748 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
750 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270677"></a>

## FDataflowMathSinNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 753 · function

```
double FDataflowMathSinNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Sin с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает FMath::Sin(InA)
```

<a id="sym-1270678"></a>

## FDataflowMathCosNode::FDataflowMathCosNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 760 · function

```
FDataflowMathCosNode::FDataflowMathCosNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 760–764

```
761 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
763 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270679"></a>

## FDataflowMathCosNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 766 · function

```
double FDataflowMathCosNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Cos с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает FMath::Cos(InA)
```

<a id="sym-1270680"></a>

## FDataflowMathTanNode::FDataflowMathTanNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 773 · function

```
FDataflowMathTanNode::FDataflowMathTanNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 773–777

```
774 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
776 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270681"></a>

## FDataflowMathTanNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 779 · function

```
double FDataflowMathTanNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Tan с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает FMath::Tan(InA)
```

<a id="sym-1270682"></a>

## FDataflowMathArcSinNode::FDataflowMathArcSinNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 786 · function

```
FDataflowMathArcSinNode::FDataflowMathArcSinNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 786–790

```
787 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
789 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270683"></a>

## FDataflowMathArcSinNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 792 · function

```
double FDataflowMathArcSinNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Asin с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает FMath::Asin(InA)
```

<a id="sym-1270684"></a>

## FDataflowMathArcCosNode::FDataflowMathArcCosNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 799 · function

```
FDataflowMathArcCosNode::FDataflowMathArcCosNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 799–803

```
800 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
802 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270685"></a>

## FDataflowMathArcCosNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 805 · function

```
double FDataflowMathArcCosNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Acos с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает FMath::Acos(InA)
```

<a id="sym-1270686"></a>

## FDataflowMathArcTanNode::FDataflowMathArcTanNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 812 · function

```
FDataflowMathArcTanNode::FDataflowMathArcTanNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 812–816

```
813 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
815 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270687"></a>

## FDataflowMathArcTanNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 818 · function

```
double FDataflowMathArcTanNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::Atan с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает FMath::Atan(InA)
```

<a id="sym-1270688"></a>

## FDataflowMathArcTan2Node::FDataflowMathArcTan2Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 825 · function

```
FDataflowMathArcTan2Node::FDataflowMathArcTan2Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 825–829

```
826 Инициализирует — : FDataflowMathTwoInputsOperatorNode(InParam, InGuid)
828 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270689"></a>

## FDataflowMathArcTan2Node::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 831 · function

```
double FDataflowMathArcTan2Node::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

Возвращает результат FMath::Atan2 с аргументами InA, InB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает FMath::Atan2(InA, InB)
```

<a id="sym-1270690"></a>

## FDataflowMathDegToRadNode::FDataflowMathDegToRadNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 838 · function

```
FDataflowMathDegToRadNode::FDataflowMathDegToRadNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 838–842

```
839 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
841 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270691"></a>

## FDataflowMathDegToRadNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 844 · function

```
double FDataflowMathDegToRadNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::DegreesToRadians с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает FMath::DegreesToRadians(InA)
```

<a id="sym-1270692"></a>

## FDataflowMathRadToDegNode::FDataflowMathRadToDegNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 851 · function

```
FDataflowMathRadToDegNode::FDataflowMathRadToDegNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 851–855

```
852 Инициализирует — : FDataflowMathOneInputOperatorNode(InParam, InGuid)
854 Вызывает RegisterInputsAndOutputs()
```

<a id="sym-1270693"></a>

## FDataflowMathRadToDegNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.cpp, строка 857 · function

```
double FDataflowMathRadToDegNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

Возвращает результат FMath::RadiansToDegrees с аргументами InA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает FMath::RadiansToDegrees(InA)
```

<a id="sym-1270694"></a>

## FDataflowMathOneInputOperatorNode::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 25 · prototype

```
FDataflowMathOneInputOperatorNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1270695"></a>

## FDataflowMathOneInputOperatorNode::FDataflowMathOneInputOperatorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 34 · function

```
FDataflowMathOneInputOperatorNode::FDataflowMathOneInputOperatorNode()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1270696"></a>

## FDataflowMathOneInputOperatorNode::FDataflowMathOneInputOperatorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 35 · prototype

```
FDataflowMathOneInputOperatorNode::FDataflowMathOneInputOperatorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270599)

<a id="sym-1270697"></a>

## FDataflowMathOneInputOperatorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 36 · prototype

```
void FDataflowMathOneInputOperatorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270601)

<a id="sym-1270698"></a>

## FDataflowMathOneInputOperatorNode::RegisterInputsAndOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 39 · prototype

```
void FDataflowMathOneInputOperatorNode::RegisterInputsAndOutputs()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270600)

<a id="sym-1270699"></a>

## FDataflowMathOneInputOperatorNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 40 · function

```
double FDataflowMathOneInputOperatorNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

AST · строки 40–40

```
40 Вызывает ensure(false)
40 Возвращает 0.0
```

<a id="sym-1270700"></a>

## FDataflowMathTwoInputsOperatorNode::GENERATED_USTRUCT_BODY

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 47 · prototype

```
FDataflowMathTwoInputsOperatorNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1270701"></a>

## FDataflowMathTwoInputsOperatorNode::FDataflowMathTwoInputsOperatorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 59 · function

```
FDataflowMathTwoInputsOperatorNode::FDataflowMathTwoInputsOperatorNode()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1270702"></a>

## FDataflowMathTwoInputsOperatorNode::FDataflowMathTwoInputsOperatorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 60 · prototype

```
FDataflowMathTwoInputsOperatorNode::FDataflowMathTwoInputsOperatorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270602)

<a id="sym-1270703"></a>

## FDataflowMathTwoInputsOperatorNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 61 · prototype

```
void FDataflowMathTwoInputsOperatorNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270604)

<a id="sym-1270704"></a>

## FDataflowMathTwoInputsOperatorNode::RegisterInputsAndOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 64 · prototype

```
void FDataflowMathTwoInputsOperatorNode::RegisterInputsAndOutputs()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270603)

<a id="sym-1270705"></a>

## FDataflowMathTwoInputsOperatorNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 65 · function

```
double FDataflowMathTwoInputsOperatorNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

AST · строки 65–65

```
65 Вызывает ensure(false)
65 Возвращает 0.0
```

<a id="sym-1270706"></a>

## FDataflowMathAddNode::FDataflowMathAddNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 76 · prototype

```
FDataflowMathAddNode::FDataflowMathAddNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270605)

<a id="sym-1270707"></a>

## FDataflowMathAddNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 77 · prototype

```
double FDataflowMathAddNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270606)

<a id="sym-1270708"></a>

## FDataflowMathSubtractNode::FDataflowMathSubtractNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 88 · prototype

```
FDataflowMathSubtractNode::FDataflowMathSubtractNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270607)

<a id="sym-1270709"></a>

## FDataflowMathSubtractNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 89 · prototype

```
double FDataflowMathSubtractNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270608)

<a id="sym-1270710"></a>

## FDataflowMathMultiplyNode::FDataflowMathMultiplyNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 100 · prototype

```
FDataflowMathMultiplyNode::FDataflowMathMultiplyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270609)

<a id="sym-1270711"></a>

## FDataflowMathMultiplyNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 101 · prototype

```
double FDataflowMathMultiplyNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270610)

<a id="sym-1270712"></a>

## FDataflowMathDivideNode::FDataflowMathDivideNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 118 · prototype

```
FDataflowMathDivideNode::FDataflowMathDivideNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270611)

<a id="sym-1270713"></a>

## FDataflowMathDivideNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 119 · prototype

```
double FDataflowMathDivideNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270612)

<a id="sym-1270714"></a>

## FDataflowMathMinimumNode::FDataflowMathMinimumNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 134 · prototype

```
FDataflowMathMinimumNode::FDataflowMathMinimumNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270613)

<a id="sym-1270715"></a>

## FDataflowMathMinimumNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 135 · prototype

```
double FDataflowMathMinimumNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270614)

<a id="sym-1270716"></a>

## FDataflowMathMinimumNode_v2::AddPins

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 155 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowMathMinimumNode_v2::AddPins()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270620)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270717"></a>

## FDataflowMathMinimumNode_v2::CanAddPin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 156 · prototype

```
bool FDataflowMathMinimumNode_v2::CanAddPin() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270617)

<a id="sym-1270718"></a>

## FDataflowMathMinimumNode_v2::CanRemovePin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 157 · prototype

```
bool FDataflowMathMinimumNode_v2::CanRemovePin() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270618)

<a id="sym-1270719"></a>

## FDataflowMathMinimumNode_v2::GetPinsToRemove

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 158 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowMathMinimumNode_v2::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270621)

<a id="sym-1270720"></a>

## FDataflowMathMinimumNode_v2::OnPinRemoved

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 159 · prototype

```
void FDataflowMathMinimumNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270622)

<a id="sym-1270721"></a>

## FDataflowMathMinimumNode_v2::PostSerialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 160 · prototype

```
void FDataflowMathMinimumNode_v2::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270623)

<a id="sym-1270722"></a>

## FDataflowMathMinimumNode_v2::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 161 · prototype

```
void FDataflowMathMinimumNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270616)

<a id="sym-1270723"></a>

## FDataflowMathMinimumNode_v2::GetConnectionReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 164 · prototype

```
UE::Dataflow::TConnectionReference<FDataflowNumericTypes> FDataflowMathMinimumNode_v2::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270619)

<a id="sym-1270724"></a>

## FDataflowMathMinimumNode_v2::FDataflowMathMinimumNode_v2

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 170 · prototype

```
FDataflowMathMinimumNode_v2::FDataflowMathMinimumNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270615)

<a id="sym-1270725"></a>

## FDataflowMathMaximumNode::FDataflowMathMaximumNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 185 · prototype

```
FDataflowMathMaximumNode::FDataflowMathMaximumNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270624)

<a id="sym-1270726"></a>

## FDataflowMathMaximumNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 186 · prototype

```
double FDataflowMathMaximumNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270625)

<a id="sym-1270727"></a>

## FDataflowMathMaximumNode_v2::AddPins

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 204 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowMathMaximumNode_v2::AddPins()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270631)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-1270728"></a>

## FDataflowMathMaximumNode_v2::CanAddPin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 205 · prototype

```
bool FDataflowMathMaximumNode_v2::CanAddPin() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270628)

<a id="sym-1270729"></a>

## FDataflowMathMaximumNode_v2::CanRemovePin

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 206 · prototype

```
bool FDataflowMathMaximumNode_v2::CanRemovePin() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270629)

<a id="sym-1270730"></a>

## FDataflowMathMaximumNode_v2::GetPinsToRemove

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 207 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowMathMaximumNode_v2::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270632)

<a id="sym-1270731"></a>

## FDataflowMathMaximumNode_v2::OnPinRemoved

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 208 · prototype

```
void FDataflowMathMaximumNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270633)

<a id="sym-1270732"></a>

## FDataflowMathMaximumNode_v2::PostSerialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 209 · prototype

```
void FDataflowMathMaximumNode_v2::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270634)

<a id="sym-1270733"></a>

## FDataflowMathMaximumNode_v2::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 210 · prototype

```
void FDataflowMathMaximumNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270627)

<a id="sym-1270734"></a>

## FDataflowMathMaximumNode_v2::GetConnectionReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 213 · prototype

```
UE::Dataflow::TConnectionReference<FDataflowNumericTypes> FDataflowMathMaximumNode_v2::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270630)

<a id="sym-1270735"></a>

## FDataflowMathMaximumNode_v2::FDataflowMathMaximumNode_v2

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 219 · prototype

```
FDataflowMathMaximumNode_v2::FDataflowMathMaximumNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270626)

<a id="sym-1270736"></a>

## FDataflowMathReciprocalNode::FDataflowMathReciprocalNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 236 · prototype

```
FDataflowMathReciprocalNode::FDataflowMathReciprocalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270635)

<a id="sym-1270737"></a>

## FDataflowMathReciprocalNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 237 · prototype

```
double FDataflowMathReciprocalNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270636)

<a id="sym-1270738"></a>

## FDataflowMathSquareNode::FDataflowMathSquareNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 248 · prototype

```
FDataflowMathSquareNode::FDataflowMathSquareNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270637)

<a id="sym-1270739"></a>

## FDataflowMathSquareNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 249 · prototype

```
double FDataflowMathSquareNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270638)

<a id="sym-1270740"></a>

## FDataflowMathCubeNode::FDataflowMathCubeNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 260 · prototype

```
FDataflowMathCubeNode::FDataflowMathCubeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270639)

<a id="sym-1270741"></a>

## FDataflowMathCubeNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 261 · prototype

```
double FDataflowMathCubeNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270640)

<a id="sym-1270742"></a>

## FDataflowMathSquareRootNode::FDataflowMathSquareRootNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 272 · prototype

```
FDataflowMathSquareRootNode::FDataflowMathSquareRootNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270641)

<a id="sym-1270743"></a>

## FDataflowMathSquareRootNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 273 · prototype

```
double FDataflowMathSquareRootNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270642)

<a id="sym-1270744"></a>

## FDataflowMathInverseSquareRootNode::FDataflowMathInverseSquareRootNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 290 · prototype

```
FDataflowMathInverseSquareRootNode::FDataflowMathInverseSquareRootNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270643)

<a id="sym-1270745"></a>

## FDataflowMathInverseSquareRootNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 291 · prototype

```
double FDataflowMathInverseSquareRootNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270644)

<a id="sym-1270746"></a>

## FDataflowMathNegateNode::FDataflowMathNegateNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 302 · prototype

```
FDataflowMathNegateNode::FDataflowMathNegateNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270645)

<a id="sym-1270747"></a>

## FDataflowMathNegateNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 303 · prototype

```
double FDataflowMathNegateNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270646)

<a id="sym-1270748"></a>

## FDataflowMathAbsNode::FDataflowMathAbsNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 314 · prototype

```
FDataflowMathAbsNode::FDataflowMathAbsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270647)

<a id="sym-1270749"></a>

## FDataflowMathAbsNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 315 · prototype

```
double FDataflowMathAbsNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270648)

<a id="sym-1270750"></a>

## FDataflowMathFloorNode::FDataflowMathFloorNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 326 · prototype

```
FDataflowMathFloorNode::FDataflowMathFloorNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270649)

<a id="sym-1270751"></a>

## FDataflowMathFloorNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 327 · prototype

```
double FDataflowMathFloorNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270650)

<a id="sym-1270752"></a>

## FDataflowMathCeilNode::FDataflowMathCeilNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 338 · prototype

```
FDataflowMathCeilNode::FDataflowMathCeilNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270651)

<a id="sym-1270753"></a>

## FDataflowMathCeilNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 339 · prototype

```
double FDataflowMathCeilNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270652)

<a id="sym-1270754"></a>

## FDataflowMathRoundNode::FDataflowMathRoundNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 350 · prototype

```
FDataflowMathRoundNode::FDataflowMathRoundNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270653)

<a id="sym-1270755"></a>

## FDataflowMathRoundNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 351 · prototype

```
double FDataflowMathRoundNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270654)

<a id="sym-1270756"></a>

## FDataflowMathTruncNode::FDataflowMathTruncNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 362 · prototype

```
FDataflowMathTruncNode::FDataflowMathTruncNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270655)

<a id="sym-1270757"></a>

## FDataflowMathTruncNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 363 · prototype

```
double FDataflowMathTruncNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270656)

<a id="sym-1270758"></a>

## FDataflowMathFracNode::FDataflowMathFracNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 374 · prototype

```
FDataflowMathFracNode::FDataflowMathFracNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270657)

<a id="sym-1270759"></a>

## FDataflowMathFracNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 375 · prototype

```
double FDataflowMathFracNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270658)

<a id="sym-1270760"></a>

## FDataflowMathPowNode::FDataflowMathPowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 386 · prototype

```
FDataflowMathPowNode::FDataflowMathPowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270659)

<a id="sym-1270761"></a>

## FDataflowMathPowNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 387 · prototype

```
double FDataflowMathPowNode::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270660)

<a id="sym-1270762"></a>

## FDataflowMathLogXNode::FDataflowMathLogXNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 404 · prototype

```
FDataflowMathLogXNode::FDataflowMathLogXNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270661)

<a id="sym-1270763"></a>

## FDataflowMathLogXNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 405 · prototype

```
double FDataflowMathLogXNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270662)

<a id="sym-1270764"></a>

## FDataflowMathLogNode::FDataflowMathLogNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 416 · prototype

```
FDataflowMathLogNode::FDataflowMathLogNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270663)

<a id="sym-1270765"></a>

## FDataflowMathLogNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 417 · prototype

```
double FDataflowMathLogNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270664)

<a id="sym-1270766"></a>

## FDataflowMathExpNode::FDataflowMathExpNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 428 · prototype

```
FDataflowMathExpNode::FDataflowMathExpNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270665)

<a id="sym-1270767"></a>

## FDataflowMathExpNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 429 · prototype

```
double FDataflowMathExpNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270666)

<a id="sym-1270768"></a>

## FDataflowMathSignNode::FDataflowMathSignNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 440 · prototype

```
FDataflowMathSignNode::FDataflowMathSignNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270667)

<a id="sym-1270769"></a>

## FDataflowMathSignNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 441 · prototype

```
double FDataflowMathSignNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270668)

<a id="sym-1270770"></a>

## FDataflowMathOneMinusNode::FDataflowMathOneMinusNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 452 · prototype

```
FDataflowMathOneMinusNode::FDataflowMathOneMinusNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270669)

<a id="sym-1270771"></a>

## FDataflowMathOneMinusNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 453 · prototype

```
double FDataflowMathOneMinusNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270670)

<a id="sym-1270772"></a>

## FDataflowMathConstantNode::FDataflowMathConstantNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 492 · prototype

```
FDataflowMathConstantNode::FDataflowMathConstantNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270671)

<a id="sym-1270773"></a>

## FDataflowMathConstantNode::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 493 · prototype

```
void FDataflowMathConstantNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270673)

<a id="sym-1270774"></a>

## FDataflowMathConstantNode::GetConstant

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 496 · prototype

```
double FDataflowMathConstantNode::GetConstant() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270672)

<a id="sym-1270775"></a>

## FDataflowMathClampNode::FDataflowMathClampNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 513 · prototype

```
FDataflowMathClampNode::FDataflowMathClampNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270674)

<a id="sym-1270776"></a>

## FDataflowMathClampNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 514 · prototype

```
double FDataflowMathClampNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270675)

<a id="sym-1270777"></a>

## FDataflowMathSinNode::FDataflowMathSinNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 533 · prototype

```
FDataflowMathSinNode::FDataflowMathSinNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270676)

<a id="sym-1270778"></a>

## FDataflowMathSinNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 534 · prototype

```
double FDataflowMathSinNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270677)

<a id="sym-1270779"></a>

## FDataflowMathCosNode::FDataflowMathCosNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 545 · prototype

```
FDataflowMathCosNode::FDataflowMathCosNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270678)

<a id="sym-1270780"></a>

## FDataflowMathCosNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 546 · prototype

```
double FDataflowMathCosNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270679)

<a id="sym-1270781"></a>

## FDataflowMathTanNode::FDataflowMathTanNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 557 · prototype

```
FDataflowMathTanNode::FDataflowMathTanNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270680)

<a id="sym-1270782"></a>

## FDataflowMathTanNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 558 · prototype

```
double FDataflowMathTanNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270681)

<a id="sym-1270783"></a>

## FDataflowMathArcSinNode::FDataflowMathArcSinNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 569 · prototype

```
FDataflowMathArcSinNode::FDataflowMathArcSinNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270682)

<a id="sym-1270784"></a>

## FDataflowMathArcSinNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 570 · prototype

```
double FDataflowMathArcSinNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270683)

<a id="sym-1270785"></a>

## FDataflowMathArcCosNode::FDataflowMathArcCosNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 581 · prototype

```
FDataflowMathArcCosNode::FDataflowMathArcCosNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270684)

<a id="sym-1270786"></a>

## FDataflowMathArcCosNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 582 · prototype

```
double FDataflowMathArcCosNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270685)

<a id="sym-1270787"></a>

## FDataflowMathArcTanNode::FDataflowMathArcTanNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 593 · prototype

```
FDataflowMathArcTanNode::FDataflowMathArcTanNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270686)

<a id="sym-1270788"></a>

## FDataflowMathArcTanNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 594 · prototype

```
double FDataflowMathArcTanNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270687)

<a id="sym-1270789"></a>

## FDataflowMathArcTan2Node::FDataflowMathArcTan2Node

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 605 · prototype

```
FDataflowMathArcTan2Node::FDataflowMathArcTan2Node(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270688)

<a id="sym-1270790"></a>

## FDataflowMathArcTan2Node::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 606 · prototype

```
double FDataflowMathArcTan2Node::ComputeResult(UE::Dataflow::FContext & Context,double InA,double InB) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270689)

<a id="sym-1270791"></a>

## FDataflowMathDegToRadNode::FDataflowMathDegToRadNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 618 · prototype

```
FDataflowMathDegToRadNode::FDataflowMathDegToRadNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270690)

<a id="sym-1270792"></a>

## FDataflowMathDegToRadNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 619 · prototype

```
double FDataflowMathDegToRadNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270691)

<a id="sym-1270793"></a>

## FDataflowMathRadToDegNode::FDataflowMathRadToDegNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 630 · prototype

```
FDataflowMathRadToDegNode::FDataflowMathRadToDegNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-1271.md#sym-1270692)

<a id="sym-1270794"></a>

## FDataflowMathRadToDegNode::ComputeResult

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 631 · prototype

```
double FDataflowMathRadToDegNode::ComputeResult(UE::Dataflow::FContext & Context,double InA) const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270693)

<a id="sym-1270795"></a>

## UE::Dataflow::RegisterDataflowMathNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowMathNodes.h, строка 657 · prototype

```
void UE::Dataflow::RegisterDataflowMathNodes()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270598)

<a id="sym-1270796"></a>

## UE::Dataflow::Private::GetArrayElementOffsetFromReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 37 · function

```
uint32 UE::Dataflow::Private::GetArrayElementOffsetFromReference(const FArrayProperty * const ArrayProperty,const UE::Dataflow::FConnectionReference & Reference)
```

AST · строки 37–47

```
39 Вызывает check(ArrayProperty)
40 Если (const void* const AddressAtIndex = ArrayProperty->GetValueAddressAtIndex_Direct(ArrayProperty->Inner, const_cast<void*>(Reference.ContainerReference), Reference.Index))
42   Вызывает check((size_t)Reference.Reference >= (size_t)AddressAtIndex)
43   Вызывает check((int32)((size_t)Reference.Reference - (size_t)AddressAtIndex) < ArrayProperty->Inner->GetElementSize())
44   Возвращает (uint32)((size_t)Reference.Reference - (size_t)AddressAtIndex)
46 Возвращает INDEX_NONE
```

<a id="sym-1270797"></a>

## UE::Dataflow::Private::FindProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 49 · function

```
const FProperty * UE::Dataflow::Private::FindProperty(const UStruct * Struct,const void * StructValue,const void * InProperty,const FName & PropertyName,TArray<const FProperty * > * OutPropertyChain)
```

AST · строки 49–65

```
51 Объявляет — const FProperty* Property = nullptr;
52 Цикл — for (FPropertyValueIterator PropertyIt(FProperty::StaticClass(), Struct, StructValue); PropertyIt; ++PropertyIt)
54   Если (InProperty == PropertyIt.Value() && (PropertyName == NAME_None || PropertyName == PropertyIt.Key()->GetName()))
56     Записывает в Property значение PropertyIt.Key()
57     Если (OutPropertyChain)
59       Вызывает PropertyIt.GetPropertyChain(*OutPropertyChain)
61     Выходит из ближайшего цикла или switch — break;
64 Возвращает Property
```

<a id="sym-1270798"></a>

## UE::Dataflow::Private::FindPropertyChecked

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 67 · function

```
const FProperty & UE::Dataflow::Private::FindPropertyChecked(const UStruct * Struct,const void * StructValue,const void * InProperty,const FName & PropertyName,TArray<const FProperty * > * OutPropertyChain)
```

Границы Ctags · строки 67–72

```
69 Объявляет — const FProperty* Property = FindProperty(Struct, StructValue, InProperty, PropertyName, OutPropertyChain);
70 Вызывает check(Property)
71 Возвращает *Property
```

<a id="sym-1270799"></a>

## UE::Dataflow::Private::GetPinToolTipFromProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 74 · function

```
FString UE::Dataflow::Private::GetPinToolTipFromProperty(const FProperty * Property)
```

AST · строки 74–98

```
76 Ветка препроцессора — #if WITH_EDITORONLY_DATA
77   Вызывает check(Property)
78   Если (Property->HasMetaData(TEXT("Tooltip")))
80     Объявляет — const FString ToolTipStr = Property->GetToolTipText(true).ToString();
81     Если (ToolTipStr.Len() > 0)
83       Объявляет — TArray<FString> OutArr;
84       Объявляет — const int32 NumElems = ToolTipStr.ParseIntoArray(OutArr, TEXT(":\r\n"));
86       Если (NumElems == 2)
88         Возвращает OutArr[1]
90       Иначе
90         Если (NumElems == 1)
92           Возвращает OutArr[0]
97 Возвращает ""
```

<a id="sym-1270800"></a>

## UE::Dataflow::Private::GetPinMetaDataFromProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 100 · function

```
TArray<FString> UE::Dataflow::Private::GetPinMetaDataFromProperty(const FProperty * Property)
```

AST · строки 100–115

```
102 Объявляет — TArray<FString> MetaDataStrArr;
103 Ветка препроцессора — #if WITH_EDITORONLY_DATA
104   Вызывает check(Property)
105   Если (Property->HasMetaData(FDataflowNode::DataflowPassthrough))
107     Вызывает MetaDataStrArr.Add("Passthrough")
109   Если (Property->HasMetaData(FDataflowNode::DataflowIntrinsic))
111     Вызывает MetaDataStrArr.Add("Intrinsic")
114 Возвращает MetaDataStrArr
```

<a id="sym-1270801"></a>

## FDataflowNode::FDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 118 · function

```
FDataflowNode::FDataflowNode()
```

AST · строки 118–123

```
119 Инициализирует — : Guid(FGuid()) , Name("Invalid") , LastModifiedTimestamp(UE::Dataflow::FTimestamp::Invalid)
122 Пустое тело функции.
```

<a id="sym-1270802"></a>

## FDataflowNode::FDataflowNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 125 · function

```
FDataflowNode::FDataflowNode(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 125–134

```
126 Инициализирует — : Guid(InGuid) , Name(Param.Name) , LastModifiedTimestamp(UE::Dataflow::FTimestamp::Invalid)
130 Если (IDataflowGraphInterface* Interface = Cast<IDataflowGraphInterface>(Param.OwningObject))
132   Записывает в WeakDataflowGraph значение Interface->GetDataflowGraph().ToWeakPtr()
```

<a id="sym-1270803"></a>

## FDataflowNode::FindConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 136 · function

```
FDataflowConnection * FDataflowNode::FindConnection(const UE::Dataflow::FConnectionKey & Key)
```

AST · строки 136–144

```
138 Объявляет — FDataflowConnection* Connection = FindInput(Key);
139 Если (!Connection)
141   Записывает в Connection значение FindOutput(Key)
143 Возвращает Connection
```

<a id="sym-1270804"></a>

## FDataflowNode::FindConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 146 · function

```
const FDataflowConnection * FDataflowNode::FindConnection(const UE::Dataflow::FConnectionKey & Key) const
```

AST · строки 146–154

```
148 Объявляет — const FDataflowConnection* Connection = FindInput(Key);
149 Если (!Connection)
151   Записывает в Connection значение FindOutput(Key)
153 Возвращает Connection
```

<a id="sym-1270805"></a>

## FDataflowNode::FindConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 156 · function

```
FDataflowConnection * FDataflowNode::FindConnection(const UE::Dataflow::FConnectionReference & Reference)
```

AST · строки 156–164

```
158 Объявляет — FDataflowConnection* Connection = FindInput(Reference);
159 Если (!Connection)
161   Записывает в Connection значение FindOutput(Reference)
163 Возвращает Connection
```

<a id="sym-1270806"></a>

## FDataflowNode::OutputSupportsType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 170 · function

```
bool FDataflowNode::OutputSupportsType(FName InName,FName InType) const
```

AST · строки 170–177

```
172 Если (const FDataflowOutput* Output = FindOutput(InName))
174   Возвращает Output->SupportsType(InType)
176 Возвращает false
```

<a id="sym-1270807"></a>

## FDataflowNode::InputSupportsType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 179 · function

```
bool FDataflowNode::InputSupportsType(FName InName,FName InType) const
```

AST · строки 179–186

```
181 Если (const FDataflowInput* Input = FindInput(InName))
183   Возвращает Input->SupportsType(InType)
185 Возвращает false
```

<a id="sym-1270808"></a>

## FDataflowNode::AddInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 188 · function

```
void FDataflowNode::AddInput(FDataflowInput * InPtr)
```

AST · строки 188–206

```
190 Если (InPtr)
192   Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
194     Объявляет — const FDataflowInput* const In = Elem.Value;
195     Вызывает ensureMsgf(!In->GetName().IsEqual(InPtr->GetName()), TEXT("Add Input Failed: Existing Node input already defined with name (%s)"), *InPtr->GetName().ToString())
198   Вызывает check(InPtr->GetOwningNode() == this)
200   Объявляет — const UE::Dataflow::FConnectionKey Key(InPtr->GetOffset(), InPtr->GetContainerIndex(), InPtr->GetContainerElementOffset());
201   Если (ensure(!ExpandedInputs.Contains(Key)))
203     Вызывает ExpandedInputs.Add(Key, InPtr)
```

<a id="sym-1270809"></a>

## FDataflowNode::GetNumInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 208 · function

```
int32 FDataflowNode::GetNumInputs() const
```

Возвращает результат ExpandedInputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает ExpandedInputs.Num()
```

<a id="sym-1270810"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 213 · function

```
FDataflowInput * FDataflowNode::FindInput(FName InName)
```

AST · строки 213–224

```
215 Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
217   Объявляет — FDataflowInput* const Con = Elem.Value;
218   Если (Con->GetName().IsEqual(InName))
220     Возвращает Con
223 Возвращает nullptr
```

<a id="sym-1270811"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 226 · function

```
const FDataflowInput * FDataflowNode::FindInput(FName InName) const
```

AST · строки 226–237

```
228 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
230   Объявляет — const FDataflowInput* const Con = Elem.Value;
231   Если (Con->GetName().IsEqual(InName))
233     Возвращает Con
236 Возвращает nullptr
```

<a id="sym-1270812"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 239 · function

```
const FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionKey & Key) const
```

AST · строки 239–247

```
241 Если (const FDataflowInput* const* Con = ExpandedInputs.Find(Key))
243   Вызывает check(*Con)
244   Возвращает *Con
246 Возвращает nullptr
```

<a id="sym-1270813"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 249 · function

```
const FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionReference & Reference) const
```

AST · строки 249–270

```
251 Объявляет — const UE::Dataflow::FConnectionKey Key = GetKeyFromReference(Reference);
252 Если (const FDataflowInput* const Con = FindInput(Key))
254   Вызывает check(Con->RealAddress() == Reference.Reference)
255   Возвращает Con
257 Если (Reference.ContainerReference == nullptr && !InputArrayProperties.IsEmpty())
260   Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
262     Объявляет — const FDataflowInput* const Con = Elem.Value;
263     Если (Con->RealAddress() == Reference.Reference)
265       Возвращает Con
269 Возвращает nullptr
```

<a id="sym-1270814"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 272 · function

```
FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionKey & Key)
```

AST · строки 272–280

```
274 Если (FDataflowInput* const* Con = ExpandedInputs.Find(Key))
276   Вызывает check(*Con)
277   Возвращает *Con
279 Возвращает nullptr
```

<a id="sym-1270815"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 282 · function

```
FDataflowInput * FDataflowNode::FindInput(const UE::Dataflow::FConnectionReference & Reference)
```

AST · строки 282–303

```
284 Объявляет — const UE::Dataflow::FConnectionKey Key = GetKeyFromReference(Reference);
285 Если (FDataflowInput* const Con = FindInput(Key))
287   Вызывает check(Con->RealAddress() == Reference.Reference)
288   Возвращает Con
290 Если (Reference.ContainerReference == nullptr && !InputArrayProperties.IsEmpty())
293   Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
295     Объявляет — FDataflowInput* const Con = Elem.Value;
296     Если (Con->RealAddress() == Reference.Reference)
298       Возвращает Con
302 Возвращает nullptr
```

<a id="sym-1270816"></a>

## FDataflowNode::FindInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 305 · function

```
const FDataflowInput * FDataflowNode::FindInput(const FGuid & InGuid) const
```

AST · строки 305–316

```
307 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
309   Объявляет — const FDataflowInput* const Con = Elem.Value;
310   Если (Con->GetGuid() == InGuid)
312     Возвращает Con
315 Возвращает nullptr
```

<a id="sym-1270817"></a>

## FDataflowNode::GetInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 318 · function

```
TArray<FDataflowInput * > FDataflowNode::GetInputs() const
```

AST · строки 318–323

```
320 Объявляет — TArray< FDataflowInput* > Result;
321 Вызывает ExpandedInputs.GenerateValueArray(Result)
322 Возвращает Result
```

<a id="sym-1270818"></a>

## FDataflowNode::ClearInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 325 · function

```
void FDataflowNode::ClearInputs()
```

AST · строки 325–334

```
327 Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
329   Объявляет — FDataflowInput* const Con = Elem.Value;
330   Операция — delete Con
332 Вызывает ExpandedInputs.Reset()
333 Вызывает InputArrayProperties.Reset()
```

<a id="sym-1270819"></a>

## FDataflowNode::HasHideableInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 336 · function

```
bool FDataflowNode::HasHideableInputs() const
```

AST · строки 336–347

```
338 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
340   Объявляет — const FDataflowInput* const Con = Elem.Value;
341   Если (Con->GetCanHidePin())
343     Возвращает true
346 Возвращает false
```

<a id="sym-1270820"></a>

## FDataflowNode::HasHiddenInputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 349 · function

```
bool FDataflowNode::HasHiddenInputs() const
```

AST · строки 349–360

```
351 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
353   Объявляет — const FDataflowInput* const Con = Elem.Value;
354   Если (Con->GetPinIsHidden())
356     Возвращает true
359 Возвращает false
```

<a id="sym-1270821"></a>

## FDataflowNode::AddOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 367 · function

```
void FDataflowNode::AddOutput(FDataflowOutput * InPtr)
```

AST · строки 367–388

```
369 Если (InPtr)
371   Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
373     Объявляет — const FDataflowOutput* const Out = Elem.Value;
374     Вызывает ensureMsgf(!Out->GetName().IsEqual(InPtr->GetName()), TEXT("Add Output Failed: Existing Node output already defined with name (%s)"), *InPtr->GetName().ToString())
377   Вызывает check(InPtr->GetOwningNode() == this)
380   Вызывает check(InPtr->GetOwningNode() == this)
382   Объявляет — const UE::Dataflow::FConnectionKey Key(InPtr->GetOffset(), InPtr->GetContainerIndex(), InPtr->GetContainerElementOffset());
383   Если (ensure(!ExpandedOutputs.Contains(Key)))
385     Вызывает ExpandedOutputs.Add(Key, InPtr)
```

<a id="sym-1270822"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 390 · function

```
FDataflowOutput * FDataflowNode::FindOutput(uint32 InGuidHash)
```

AST · строки 390–401

```
392 Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
394   Объявляет — FDataflowOutput* const Con = Elem.Value;
395   Если (GetTypeHash(Con->GetGuid()) == InGuidHash)
397     Возвращает Con
400 Возвращает nullptr
```

<a id="sym-1270823"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 404 · function

```
FDataflowOutput * FDataflowNode::FindOutput(FName InName)
```

AST · строки 404–415

```
406 Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
408   Объявляет — FDataflowOutput* const Con = Elem.Value;
409   Если (Con->GetName().IsEqual(InName))
411     Возвращает Con
414 Возвращает nullptr
```

<a id="sym-1270824"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 417 · function

```
const FDataflowOutput * FDataflowNode::FindOutput(FName InName) const
```

AST · строки 417–428

```
419 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
421   Объявляет — const FDataflowOutput* const Con = Elem.Value;
422   Если (Con->GetName().IsEqual(InName))
424     Возвращает Con
427 Возвращает nullptr
```

<a id="sym-1270825"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 430 · function

```
const FDataflowOutput * FDataflowNode::FindOutput(uint32 InGuidHash) const
```

AST · строки 430–441

```
432 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
434   Объявляет — const FDataflowOutput* const Con = Elem.Value;
435   Если (GetTypeHash(Con->GetGuid()) == InGuidHash)
437     Возвращает Con
440 Возвращает nullptr
```

<a id="sym-1270826"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 443 · function

```
const FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionKey & Key) const
```

AST · строки 443–451

```
445 Если (const FDataflowOutput* const* Con = ExpandedOutputs.Find(Key))
447   Вызывает check(*Con)
448   Возвращает *Con
450 Возвращает nullptr
```

<a id="sym-1270827"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 453 · function

```
const FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionReference & Reference) const
```

AST · строки 453–474

```
455 Объявляет — const UE::Dataflow::FConnectionKey Key = GetKeyFromReference(Reference);
456 Если (const FDataflowOutput* const Con = FindOutput(Key))
458   Вызывает check(Con->RealAddress() == Reference.Reference)
459   Возвращает Con
461 Если (Reference.ContainerReference == nullptr && !OutputArrayProperties.IsEmpty())
464   Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
466     Объявляет — FDataflowOutput* const Con = Elem.Value;
467     Если (Con->RealAddress() == Reference.Reference)
469       Возвращает Con
473 Возвращает nullptr
```

<a id="sym-1270828"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 476 · function

```
FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionKey & Key)
```

AST · строки 476–484

```
478 Если (FDataflowOutput* const* Con = ExpandedOutputs.Find(Key))
480   Вызывает check(*Con)
481   Возвращает *Con
483 Возвращает nullptr
```

<a id="sym-1270829"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 486 · function

```
FDataflowOutput * FDataflowNode::FindOutput(const UE::Dataflow::FConnectionReference & Reference)
```

AST · строки 486–507

```
488 Объявляет — const UE::Dataflow::FConnectionKey Key = GetKeyFromReference(Reference);
489 Если (FDataflowOutput* const Con = FindOutput(Key))
491   Вызывает check(Con->RealAddress() == Reference.Reference)
492   Возвращает Con
494 Если (Reference.ContainerReference == nullptr && !OutputArrayProperties.IsEmpty())
497   Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
499     Объявляет — FDataflowOutput* Con = Elem.Value;
500     Если (Con->RealAddress() == Reference.Reference)
502       Возвращает Con
506 Возвращает nullptr
```

<a id="sym-1270830"></a>

## FDataflowNode::FindOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 509 · function

```
const FDataflowOutput * FDataflowNode::FindOutput(const FGuid & InGuid) const
```

AST · строки 509–520

```
511 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
513   Объявляет — const FDataflowOutput* const Con = Elem.Value;
514   Если (Con->GetGuid() == InGuid)
516     Возвращает Con
519 Возвращает nullptr
```

<a id="sym-1270831"></a>

## FDataflowNode::NumOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 522 · function

```
int32 FDataflowNode::NumOutputs() const
```

Возвращает результат ExpandedOutputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает ExpandedOutputs.Num()
```

<a id="sym-1270832"></a>

## FDataflowNode::GetOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 528 · function

```
TArray<FDataflowOutput * > FDataflowNode::GetOutputs() const
```

AST · строки 528–533

```
530 Объявляет — TArray< FDataflowOutput* > Result;
531 Вызывает ExpandedOutputs.GenerateValueArray(Result)
532 Возвращает Result
```

<a id="sym-1270833"></a>

## FDataflowNode::ClearOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 536 · function

```
void FDataflowNode::ClearOutputs()
```

AST · строки 536–545

```
538 Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
540   Объявляет — FDataflowOutput* const Con = Elem.Value;
541   Операция — delete Con
543 Вызывает ExpandedOutputs.Reset()
544 Вызывает OutputArrayProperties.Reset()
```

<a id="sym-1270834"></a>

## FDataflowNode::HasHideableOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 547 · function

```
bool FDataflowNode::HasHideableOutputs() const
```

AST · строки 547–558

```
549 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
551   Объявляет — const FDataflowOutput* const Con = Elem.Value;
552   Если (Con->GetCanHidePin())
554     Возвращает true
557 Возвращает false
```

<a id="sym-1270835"></a>

## FDataflowNode::HasHiddenOutputs

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 560 · function

```
bool FDataflowNode::HasHiddenOutputs() const
```

AST · строки 560–571

```
562 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
564   Объявляет — const FDataflowOutput* const Con = Elem.Value;
565   Если (Con->GetPinIsHidden())
567     Возвращает true
570 Возвращает false
```

<a id="sym-1270836"></a>

## FDataflowNode::TryRenameInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 573 · function

```
bool FDataflowNode::TryRenameInput(const UE::Dataflow::FConnectionReference & Reference,FName NewName)
```

AST · строки 573–580

```
575 Если (FDataflowInput* InputToRename = FindInput(Reference))
577   Возвращает TryRenameInput(*InputToRename, NewName)
579 Возвращает false
```

<a id="sym-1270837"></a>

## FDataflowNode::TryRenameInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 582 · function

```
bool FDataflowNode::TryRenameInput(FDataflowInput & InputToRename,FName NewName)
```

AST · строки 582–591

```
584 Объявляет — const FDataflowInput* ExistingInputFromName = FindInput(NewName);
585 Если (ExistingInputFromName == nullptr || ExistingInputFromName == &InputToRename)
587   Вызывает InputToRename.Rename(NewName)
588   Возвращает true
590 Возвращает false
```

<a id="sym-1270838"></a>

## FDataflowNode::TryRenameOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 593 · function

```
bool FDataflowNode::TryRenameOutput(const UE::Dataflow::FConnectionReference & Reference,FName NewName)
```

AST · строки 593–600

```
595 Если (FDataflowOutput* OutputToRename = FindOutput(Reference))
597   Возвращает TryRenameOutput(*OutputToRename, NewName)
599 Возвращает false
```

<a id="sym-1270839"></a>

## FDataflowNode::TryRenameOutput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 602 · function

```
bool FDataflowNode::TryRenameOutput(FDataflowOutput & OutputToRename,FName NewName)
```

AST · строки 602–611

```
604 Объявляет — const FDataflowOutput* ExistingOutputFromName = FindOutput(NewName);
605 Если (ExistingOutputFromName == nullptr || ExistingOutputFromName == &OutputToRename)
607   Вызывает OutputToRename.Rename(NewName)
608   Возвращает true
610 Возвращает false
```

<a id="sym-1270840"></a>

## FDataflowNode::GetPins

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 613 · function

```
TArray<UE::Dataflow::FPin> FDataflowNode::GetPins() const
```

AST · строки 613–627

```
615 Объявляет — TArray<UE::Dataflow::FPin> RetVal;
616 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& Elem : ExpandedInputs)
618   Объявляет — const FDataflowInput* const Con = Elem.Value;
619   Вызывает RetVal.Add({ UE::Dataflow::FPin::EDirection::INPUT,Con->GetType(), Con->GetName(), Con->GetPinIsHidden()})
621 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
623   Объявляет — const FDataflowOutput* const Con = Elem.Value;
624   Вызывает RetVal.Add({ UE::Dataflow::FPin::EDirection::OUTPUT,Con->GetType(), Con->GetName(), Con->GetPinIsHidden() })
626 Возвращает RetVal
```

<a id="sym-1270841"></a>

## FDataflowNode::UnregisterPinConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 629 · function

```
void FDataflowNode::UnregisterPinConnection(const UE::Dataflow::FPin & Pin)
```

AST · строки 629–663

```
631 Если (Pin.Direction == UE::Dataflow::FPin::EDirection::INPUT)
633   Цикл — for (TMap<UE::Dataflow::FConnectionKey, FDataflowInput*>::TIterator Iter = ExpandedInputs.CreateIterator(); Iter; ++Iter)
635     Объявляет — FDataflowInput* Con = Iter.Value();
636     Если (Con->GetName().IsEqual(Pin.Name) && Con->GetType().IsEqual(Pin.Type))
638       Вызывает Iter.RemoveCurrent()
639       Операция — delete Con
642       Вызывает Invalidate()
643       Выходит из ближайшего цикла или switch — break;
647 Иначе
647   Если (Pin.Direction == UE::Dataflow::FPin::EDirection::OUTPUT)
649     Цикл — for (TMap<UE::Dataflow::FConnectionKey, FDataflowOutput*>::TIterator Iter = ExpandedOutputs.CreateIterator(); Iter; ++Iter)
651       Объявляет — FDataflowOutput* Con = Iter.Value();
652       Если (Con->GetName().IsEqual(Pin.Name) && Con->GetType().IsEqual(Pin.Type))
654         Вызывает Iter.RemoveCurrent()
655         Операция — delete Con
658         Вызывает Invalidate()
659         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1270842"></a>

## FDataflowNode::Freeze

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 665 · function

```
void FDataflowNode::Freeze(UE::Dataflow::FContext & Context)
```

AST · строки 665–675

```
667 Записывает в bIsFrozen значение true
668 Перебор — for (FDataflowOutput* const Output : GetOutputs())
670   Если (Output && Output->HasConcreteType())
672     Вызывает Output->Freeze(Context, FrozenProperties)
```

<a id="sym-1270843"></a>

## FDataflowNode::Unfreeze

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 677 · function

```
void FDataflowNode::Unfreeze(UE::Dataflow::FContext & Context)
```

AST · строки 677–683

```
679 Вызывает FrozenProperties.Reset()
680 Записывает в bIsFrozen значение false
682 Вызывает Invalidate()
```

<a id="sym-1270844"></a>

## FDataflowNode::IsActive

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 685 · function

```
bool FDataflowNode::IsActive(bool bCheckFlagOnly) const
```

AST · строки 685–688

```
687 Возвращает bActive && (bCheckFlagOnly || bDataflowEnableGraphEval)
```

<a id="sym-1270845"></a>

## FDataflowNode::Invalidate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 690 · function

```
void FDataflowNode::Invalidate(const UE::Dataflow::FTimestamp & InModifiedTimestamp)
```

AST · строки 690–726

```
692 Если (bPauseInvalidations)
694   Если (PausedModifiedTimestamp < InModifiedTimestamp)
696     Записывает в PausedModifiedTimestamp значение InModifiedTimestamp
698   Завершает вызов без значения
700 Если (LastModifiedTimestamp < InModifiedTimestamp)
702   Записывает в LastModifiedTimestamp значение InModifiedTimestamp
704   Если (OnNodeInvalidatedDelegate.IsBound())
706     Вызывает OnNodeInvalidatedDelegate.Broadcast(this)
708   Ветка препроцессора — #if WITH_EDITOR
709     Если (IsInGameThread() || IsInSlateThread())
711       Если (FDataflowNodeDelegates::OnNodeInvalidated.IsBound())
713         Вызывает FDataflowNodeDelegates::OnNodeInvalidated.Broadcast(*this)
718   Перебор — for (TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Elem : ExpandedOutputs)
720     Объявляет — FDataflowOutput* const Con = Elem.Value;
721     Вызывает Con->Invalidate(InModifiedTimestamp)
724   Вызывает OnInvalidate()
```

<a id="sym-1270846"></a>

## FDataflowNode::EvaluateNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 728 · function

```
bool FDataflowNode::EvaluateNode(UE::Dataflow::FContext & Context) const
```

AST · строки 728–770

```
731 Объявляет — bool bWasEvaluatedOrForwarded = false;
732 Если (IsActive())
734   Если (ExpandedOutputs.IsEmpty())
736     Вызывает Evaluate(Context, nullptr)
737     Записывает в bWasEvaluatedOrForwarded значение true
739   Иначе
739     Если (!IsFrozen())
741       Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& OutputByKey : ExpandedOutputs)
743         Если (const FDataflowOutput* const Output = OutputByKey.Value)
746           Если (!Context.HasData(Output->CacheKey(), GetTimestamp()))
748             Вызывает Evaluate(Context, Output)
749             Записывает в bWasEvaluatedOrForwarded значение true
755 Иначе
757   Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& OutputByKey : ExpandedOutputs)
759     Если (const FDataflowOutput* const Output = OutputByKey.Value)
761       Если (const FDataflowInput* const PassthroughInput = Output->GetPassthroughInput())
763         Вызывает Output->ForwardInput(PassthroughInput, Context)
764         Записывает в bWasEvaluatedOrForwarded значение true
769 Возвращает bWasEvaluatedOrForwarded
```

<a id="sym-1270847"></a>

## FDataflowNode::FindProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 772 · function

```
const FProperty * FDataflowNode::FindProperty(const UStruct * Struct,const void * InProperty,const FName & PropertyName,TArray<const FProperty * > * OutPropertyChain) const
```

Возвращает результат UE::Dataflow::Private::FindProperty с аргументами Struct, this, InProperty, PropertyName, OutPropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает UE::Dataflow::Private::FindProperty(Struct, this, InProperty, PropertyName, OutPropertyChain)
```

<a id="sym-1270848"></a>

## FDataflowNode::FindPropertyChecked

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 777 · function

```
const FProperty & FDataflowNode::FindPropertyChecked(const UStruct * Struct,const void * InProperty,const FName & PropertyName,TArray<const FProperty * > * OutPropertyChain) const
```

Возвращает результат UE::Dataflow::Private::FindPropertyChecked с аргументами Struct, this, InProperty, PropertyName, OutPropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 777–780

```
779 Возвращает UE::Dataflow::Private::FindPropertyChecked(Struct, this, InProperty, PropertyName, OutPropertyChain)
```

<a id="sym-1270849"></a>

## FDataflowNode::FindProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 782 · function

```
const FProperty * FDataflowNode::FindProperty(const UStruct * Struct,const FName & PropertyFullName,TArray<const FProperty * > * OutPropertyChain) const
```

AST · строки 782–810

```
785 Объявляет — const FString PropertyFullNameStringIndexNone = StripContainerIndexFromPropertyFullName(PropertyFullName.ToString());
787 Объявляет — const FProperty* Property = nullptr;
788 Цикл — for (FPropertyValueIterator PropertyIt(FProperty::StaticClass(), Struct, this); PropertyIt; ++PropertyIt)
790   Объявляет — TArray<const FProperty*> PropertyChain;
791   Вызывает PropertyIt.GetPropertyChain(PropertyChain)
792   Объявляет — const FString FullName = GetPropertyFullNameString(PropertyChain, INDEX_NONE);
794   Если (PropertyFullNameStringIndexNone.Left(FullName.Len()) != FullName)
796     Вызывает PropertyIt.SkipRecursiveProperty()
797     Переходит к следующей итерации — continue;
799   Если (PropertyFullNameStringIndexNone.Len() == FullName.Len())
801     Записывает в Property значение PropertyIt.Key()
802     Если (OutPropertyChain)
804       Записывает в *OutPropertyChain значение MoveTemp(PropertyChain)
806     Выходит из ближайшего цикла или switch — break;
809 Возвращает Property
```

<a id="sym-1270850"></a>

## FDataflowNode::GetPropertyOffset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 812 · function

```
uint32 FDataflowNode::GetPropertyOffset(const TArray<const FProperty * > & PropertyChain)
```

AST · строки 812–820

```
814 Объявляет — uint32 Offset = 0;
815 Перебор — for (const FProperty* const Property : PropertyChain)
817   Обновляет Offset операцией += с (uint32)Property->GetOffset_ForInternal()
819 Возвращает Offset
```

<a id="sym-1270851"></a>

## FDataflowNode::GetPropertyOffset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 822 · function

```
uint32 FDataflowNode::GetPropertyOffset(const FName & PropertyFullName) const
```

AST · строки 822–836

```
824 Объявляет — uint32 Offset = 0;
825 Если (const TUniquePtr<const FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(const_cast<FDataflowNode*>(this)->NewStructOnScope()))
828   Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
830     Объявляет — TArray<const FProperty*> PropertyChain;
831     Вызывает FindProperty(Struct, PropertyFullName, &PropertyChain)
832     Записывает в Offset значение GetPropertyOffset(PropertyChain)
835 Возвращает Offset
```

<a id="sym-1270852"></a>

## FDataflowNode::GetConnectionOffsetFromReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 838 · function

```
uint32 FDataflowNode::GetConnectionOffsetFromReference(const void * Reference) const
```

AST · строки 838–841

```
840 Возвращает (uint32)((size_t)Reference - (size_t)this)
```

<a id="sym-1270853"></a>

## FDataflowNode::GetKeyFromReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 843 · function

```
UE::Dataflow::FConnectionKey FDataflowNode::GetKeyFromReference(const UE::Dataflow::FConnectionReference & Reference) const
```

AST · строки 843–858

```
845 Объявляет — UE::Dataflow::FConnectionKey Key;
846 Записывает в Key.Offset значение Reference.ContainerReference ? GetConnectionOffsetFromReference(Reference.ContainerReference) : GetConnectionOffsetFromReference(Reference.Reference)
847 Записывает в Key.ContainerIndex значение Reference.Index
848 Записывает в Key.ContainerElementOffset значение INDEX_NONE
849 Если (const FArrayProperty* const* ArrayProperty = InputArrayProperties.Find(Key.Offset))
851   Записывает в Key.ContainerElementOffset значение UE::Dataflow::Private::GetArrayElementOffsetFromReference(*ArrayProperty, Reference)
853 Если (const FArrayProperty* const* ArrayProperty = OutputArrayProperties.Find(Key.Offset))
855   Записывает в Key.ContainerElementOffset значение UE::Dataflow::Private::GetArrayElementOffsetFromReference(*ArrayProperty, Reference)
857 Возвращает Key
```

<a id="sym-1270854"></a>

## FDataflowNode::GetPropertyFullNameString

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 860 · function

```
FString FDataflowNode::GetPropertyFullNameString(const TConstArrayView<const FProperty * > & PropertyChain,int32 ContainerIndex)
```

AST · строки 860–886

```
862 Объявляет — FString PropertyFullName;
863 Объявляет — bool bFoundArrayProperty = false;
864 Цикл — for (int32 Index = PropertyChain.Num()-1; Index >= 0 ; --Index)
866   Объявляет — const FProperty* const Property = PropertyChain[Index];
867   Объявляет — FString PropertyName = Property->GetName();
868   Если (const FArrayProperty* const ArrayProperty = CastField<FArrayProperty>(Property))
870     Если (ContainerIndex != INDEX_NONE)
872       Вызывает check(!bFoundArrayProperty)
873       Записывает в bFoundArrayProperty значение true
874       Записывает в PropertyName значение FString::Format(TEXT("{0}[{1}]"), { PropertyName, ContainerIndex })
878     Операция — --Index
881   Записывает в PropertyFullName значение PropertyFullName.IsEmpty() ? PropertyName : FString::Format(TEXT("{0}.{1}"), { PropertyFullName, PropertyName })
885 Возвращает PropertyFullName
```

<a id="sym-1270855"></a>

## FDataflowNode::GetPropertyFullName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 888 · function

```
FName FDataflowNode::GetPropertyFullName(const TArray<const FProperty * > & PropertyChain,int32 ContainerIndex)
```

AST · строки 888–892

```
890 Объявляет — const FString PropertyFullName = GetPropertyFullNameString(TConstArrayView<const FProperty*>(PropertyChain), ContainerIndex);
891 Возвращает FName(*PropertyFullName)
```

<a id="sym-1270856"></a>

## FDataflowNode::StripContainerIndexFromPropertyFullName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 894 · function

```
FString FDataflowNode::StripContainerIndexFromPropertyFullName(const FString & InPropertyFullName)
```

AST · строки 894–917

```
896 Объявляет — FString PropertyFullName = InPropertyFullName;
897 Объявляет — FString PropertyFullNameStripped;
899 Объявляет — int32 OpenSquareBracketIndex, CloseSquareBracketIndex;
900 Цикл с условием — while((PropertyFullName.FindChar('[', OpenSquareBracketIndex) && PropertyFullName.FindChar(']', CloseSquareBracketIndex) && OpenSquareBracketIndex < CloseSquareBracketIndex))
903   Если (CloseSquareBracketIndex > OpenSquareBracketIndex + 1 && PropertyFullName.Mid(OpenSquareBracketIndex + 1, CloseSquareBracketIndex - OpenSquareBracketIndex - 1).IsNumeric())
906     Обновляет PropertyFullNameStripped операцией += с PropertyFullName.Left(OpenSquareBracketIndex)
908   Иначе
911     Обновляет PropertyFullNameStripped операцией += с PropertyFullName.Left(CloseSquareBracketIndex + 1)
913   Вызывает PropertyFullName.RightChopInline(CloseSquareBracketIndex + 1)
915 Обновляет PropertyFullNameStripped операцией += с PropertyFullName
916 Возвращает PropertyFullNameStripped
```

<a id="sym-1270857"></a>

## FDataflowNode::GetPropertyDisplayNameText

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 919 · function

```
FText FDataflowNode::GetPropertyDisplayNameText(const TArray<const FProperty * > & PropertyChain,int32 ContainerIndex)
```

AST · строки 919–954

```
921 Ветка препроцессора — #if WITH_EDITORONLY_DATA // GetDisplayNameText() is only available if WITH_EDITORONLY_DATA
922   Объявляет — static const FTextFormat TextFormat(NSLOCTEXT("DataflowNode", "PropertyDisplayNameTextConcatenator", "{0}.{1}"));
923   Объявляет — FText PropertyText;
924   Объявляет — bool bIsPropertyTextEmpty = true;
925   Объявляет — bool bFoundArrayProperty = false;
926   Цикл — for (int32 Index = PropertyChain.Num() - 1; Index >= 0; --Index)
928     Объявляет — const FProperty* const Property = PropertyChain[Index];
929     Если (!Property->HasMetaData(FName("SkipInDisplayNameChain")))
931       Объявляет — FText PropertyDisplayName = Property->GetDisplayNameText();
932       Записывает в PropertyText значение bIsPropertyTextEmpty ? MoveTemp(PropertyDisplayName) : FText::Format(TextFormat, PropertyText, MoveTemp(PropertyDisplayName))
935       Записывает в bIsPropertyTextEmpty значение false
937     Если (const FArrayProperty* const ArrayProperty = CastField<FArrayProperty>(Property))
939       Вызывает check(!bFoundArrayProperty)
940       Записывает в bFoundArrayProperty значение (ContainerIndex != INDEX_NONE)
941       Операция — --Index
944   Если (bFoundArrayProperty)
946     Объявляет — static const FTextFormat TextFormatContainer(NSLOCTEXT("DataflowNode", "PropertyDisplayNameTextContainer", "{0}[{1}]"));
947     Записывает в PropertyText значение FText::Format(TextFormatContainer, PropertyText, ContainerIndex)
950   Возвращает PropertyText
951   Ветка препроцессора — #else
952     Возвращает FText::FromName(GetPropertyFullName(PropertyChain, ContainerIndex))
```

<a id="sym-1270858"></a>

## FDataflowNode::InitConnectionParametersFromPropertyReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 956 · function

```
void FDataflowNode::InitConnectionParametersFromPropertyReference(const FStructOnScope & StructOnScope,const void * PropertyRef,const FName & PropertyName,UE::Dataflow::FConnectionParameters & OutParams)
```

AST · строки 956–970

```
958 Объявляет — const UStruct* Struct = StructOnScope.GetStruct();
959 Вызывает check(Struct)
960 Объявляет — TArray<const FProperty*> PropertyChain;
961 Объявляет — const FProperty& Property = FindPropertyChecked(Struct, PropertyRef, PropertyName, &PropertyChain);
962 Вызывает check(PropertyChain.Num())
964 Записывает в OutParams.Type значение FDataflowConnection::GetTypeNameFromProperty(&Property)
965 Записывает в OutParams.Name значение GetPropertyFullName(PropertyChain)
966 Записывает в OutParams.Property значение &Property
967 Записывает в OutParams.Owner значение this
968 Записывает в OutParams.Offset значение GetConnectionOffsetFromReference(PropertyRef)
969 Вызывает check(OutParams.Offset == GetPropertyOffset(PropertyChain))
```

<a id="sym-1270859"></a>

## FDataflowNode::RegisterInputConnectionInternal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 972 · function

```
FDataflowInput & FDataflowNode::RegisterInputConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & PropertyName)
```

Границы Ctags · строки 972–991

```
974 Объявляет — TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope());
975 Вызывает check(ScriptOnStruct)
976 Объявляет — UE::Dataflow::FInputParameters InputParams;
977 Вызывает InitConnectionParametersFromPropertyReference(*ScriptOnStruct, Reference.Reference, PropertyName, InputParams)
978 Объявляет — FDataflowInput* const Input = new FDataflowInput(InputParams);
979 Вызывает check(Input->RealAddress() == Reference.Reference)
980 Вызывает AddInput(Input)
981 Вызывает check(FindInput(Reference) == Input)
983 Ветка препроцессора — #if WITH_EDITORONLY_DATA
984   Если (Input->GetProperty()->HasMetaData("DataflowIntrinsic"))
986     Вызывает Input->SetIsRequired(true)
990 Возвращает *Input
```

<a id="sym-1270860"></a>

## FDataflowNode::RegisterInputArrayConnectionInternal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 993 · function

```
FDataflowInput & FDataflowNode::RegisterInputArrayConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & ElementPropertyName,const FName & ArrayPropertyName)
```

Границы Ctags · строки 993–1045

```
996 Объявляет — TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope());
997 Вызывает check(ScriptOnStruct)
998 Объявляет — const UStruct* Struct = ScriptOnStruct->GetStruct();
999 Вызывает check(Struct)
1000 Объявляет — UE::Dataflow::FArrayInputParameters InputParams;
1001 Записывает в InputParams.Owner значение this
1004 Объявляет — TArray<const FProperty*> ArrayPropertyChain;
1005 Цикл — for (FPropertyValueIterator PropertyIt(FArrayProperty::StaticClass(), Struct, this); PropertyIt; ++PropertyIt)
1007   Если (Reference.ContainerReference == PropertyIt.Value() && (ArrayPropertyName == NAME_None || ArrayPropertyName == PropertyIt.Key()->GetName()))
1009     Записывает в InputParams.ArrayProperty значение CastFieldChecked<FArrayProperty>(PropertyIt.Key())
1010     Записывает в InputParams.Offset значение GetConnectionOffsetFromReference(Reference.ContainerReference)
1011     Вызывает PropertyIt.GetPropertyChain(ArrayPropertyChain)
1012     Выходит из ближайшего цикла или switch — break;
1016 Вызывает check(InputParams.ArrayProperty)
1019 Объявляет — TArray<const FProperty*> PropertyChain;
1020 Объявляет — const void* const AddressAtIndex = InputParams.ArrayProperty->GetValueAddressAtIndex_Direct(InputParams.ArrayProperty->Inner, const_cast<void*>(Reference.ContainerReference), Reference.Index);
1021 Если (AddressAtIndex == Reference.Reference && (ElementPropertyName == NAME_None || ElementPropertyName == InputParams.ArrayProperty->Inner->GetName()))
1023   Записывает в InputParams.Property значение InputParams.ArrayProperty->Inner
1024   Записывает в PropertyChain значение { InputParams.ArrayProperty->Inner }
1026 Иначе
1026   Если (const FStructProperty* const InnerStruct = CastField<FStructProperty>(InputParams.ArrayProperty->Inner))
1028     Записывает в InputParams.Property значение &UE::Dataflow::Private::FindPropertyChecked(InnerStruct->Struct, AddressAtIndex, Reference.Reference, ElementPropertyName, &PropertyChain)
1029     Вызывает PropertyChain.Add(InnerStruct)
1032 Вызывает check(InputParams.Property)
1034 Вызывает PropertyChain.Append(ArrayPropertyChain)
1035 Записывает в InputParams.Type значение FDataflowConnection::GetTypeNameFromProperty(InputParams.Property)
1036 Записывает в InputParams.Name значение GetPropertyFullName(PropertyChain, Reference.Index)
1037 Записывает в InputParams.InnerOffset значение UE::Dataflow::Private::GetArrayElementOffsetFromReference(InputParams.ArrayProperty, Reference)
1039 Вызывает InputArrayProperties.Emplace(InputParams.Offset, InputParams.ArrayProperty)
1041 Объявляет — FDataflowInput* const Input = new FDataflowArrayInput(Reference.Index, InputParams);
1042 Вызывает AddInput(Input)
1043 Вызывает check(FindInput(Reference) == Input)
1044 Возвращает *Input
```

<a id="sym-1270861"></a>

## FDataflowNode::RegisterOutputArrayConnectionInternal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1047 · function

```
FDataflowOutput & FDataflowNode::RegisterOutputArrayConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & ElementPropertyName,const FName & ArrayPropertyName)
```

Границы Ctags · строки 1047–1098

```
1049 Объявляет — TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope());
1050 Вызывает check(ScriptOnStruct)
1051 Объявляет — const UStruct* Struct = ScriptOnStruct->GetStruct();
1052 Вызывает check(Struct)
1053 Объявляет — UE::Dataflow::FArrayOutputParameters OutputParams;
1054 Записывает в OutputParams.Owner значение this
1057 Объявляет — TArray<const FProperty*> ArrayPropertyChain;
1058 Цикл — for (FPropertyValueIterator PropertyIt(FArrayProperty::StaticClass(), Struct, this); PropertyIt; ++PropertyIt)
1060   Если (Reference.ContainerReference == PropertyIt.Value() && (ArrayPropertyName == NAME_None || ArrayPropertyName == PropertyIt.Key()->GetName()))
1062     Записывает в OutputParams.ArrayProperty значение CastFieldChecked<FArrayProperty>(PropertyIt.Key())
1063     Записывает в OutputParams.Offset значение GetConnectionOffsetFromReference(Reference.ContainerReference)
1064     Вызывает PropertyIt.GetPropertyChain(ArrayPropertyChain)
1065     Выходит из ближайшего цикла или switch — break;
1069 Вызывает check(OutputParams.ArrayProperty)
1072 Объявляет — TArray<const FProperty*> PropertyChain;
1073 Объявляет — const void* const AddressAtIndex = OutputParams.ArrayProperty->GetValueAddressAtIndex_Direct(OutputParams.ArrayProperty->Inner, const_cast<void*>(Reference.ContainerReference), Reference.Index);
1074 Если (AddressAtIndex == Reference.Reference && (ElementPropertyName == NAME_None || ElementPropertyName == OutputParams.ArrayProperty->Inner->GetName()))
1076   Записывает в OutputParams.Property значение OutputParams.ArrayProperty->Inner
1077   Записывает в PropertyChain значение { OutputParams.ArrayProperty->Inner }
1079 Иначе
1079   Если (const FStructProperty* const InnerStruct = CastField<FStructProperty>(OutputParams.ArrayProperty->Inner))
1081     Записывает в OutputParams.Property значение &UE::Dataflow::Private::FindPropertyChecked(InnerStruct->Struct, AddressAtIndex, Reference.Reference, ElementPropertyName, &PropertyChain)
1082     Вызывает PropertyChain.Add(InnerStruct)
1085 Вызывает check(OutputParams.Property)
1087 Вызывает PropertyChain.Append(ArrayPropertyChain)
1088 Записывает в OutputParams.Type значение FDataflowConnection::GetTypeNameFromProperty(OutputParams.Property)
1089 Записывает в OutputParams.Name значение GetPropertyFullName(PropertyChain, Reference.Index)
1090 Записывает в OutputParams.InnerOffset значение UE::Dataflow::Private::GetArrayElementOffsetFromReference(OutputParams.ArrayProperty, Reference)
1092 Вызывает OutputArrayProperties.Emplace(OutputParams.Offset, OutputParams.ArrayProperty)
1094 Объявляет — FDataflowOutput* const Output = new FDataflowArrayOutput(Reference.Index, OutputParams);
1095 Вызывает AddOutput(Output)
1096 Вызывает check(FindOutput(Reference) == Output)
1097 Возвращает *Output
```

<a id="sym-1270862"></a>

## FDataflowNode::UnregisterInputConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1100 · function

```
void FDataflowNode::UnregisterInputConnection(const UE::Dataflow::FConnectionKey & Key)
```

AST · строки 1100–1107

```
1102 Если (ExpandedInputs.RemoveStable(Key))
1105   Вызывает Invalidate()
```

<a id="sym-1270863"></a>

## FDataflowNode::UnregisterOutputConnection

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1109 · function

```
void FDataflowNode::UnregisterOutputConnection(const UE::Dataflow::FConnectionKey & Key)
```

AST · строки 1109–1116

```
1111 Если (ExpandedOutputs.RemoveStable(Key))
1114   Вызывает Invalidate()
```

<a id="sym-1270864"></a>

## FDataflowNode::RegisterOutputConnectionInternal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1118 · function

```
FDataflowOutput & FDataflowNode::RegisterOutputConnectionInternal(const UE::Dataflow::FConnectionReference & Reference,const FName & PropertyName)
```

Границы Ctags · строки 1118–1131

```
1120 Объявляет — TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope());
1121 Вызывает check(ScriptOnStruct)
1122 Объявляет — UE::Dataflow::FOutputParameters OutputParams;
1123 Вызывает InitConnectionParametersFromPropertyReference(*ScriptOnStruct, Reference.Reference, PropertyName, OutputParams)
1124 Объявляет — FDataflowOutput* OutputConnection = new FDataflowOutput(OutputParams);
1125 Вызывает check(OutputConnection->RealAddress() == Reference.Reference)
1127 Вызывает AddOutput(OutputConnection)
1128 Вызывает check(FindOutput(Reference) == OutputConnection)
1129 Вызывает check(FindOutput(OutputConnection->GetConnectionKey()) == OutputConnection)
1130 Возвращает *OutputConnection
```

<a id="sym-1270865"></a>

## FDataflowNode::GetValueHash

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1133 · function

```
uint32 FDataflowNode::GetValueHash()
```

AST · строки 1133–1180

```
1137 Объявляет — uint32 Hash = 0;
1138 Если (const TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope()))
1140   Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
1142     Цикл — for (FPropertyValueIterator PropertyIt(FProperty::StaticClass(), Struct, this); PropertyIt; ++PropertyIt)
1144       Если (const FProperty* const Property = PropertyIt.Key())
1146         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1157           Если (!StructProperty->Struct)
1157             Возвращает 0
1158           Если (!StructProperty->Struct->GetCppStructOps())
1158             Возвращает 0
1161         Если (Property->PropertyFlags & CPF_HasGetValueTypeHash)
1166           Если (Property->PropertyFlags & CPF_TObjectPtr)
1170           Иначе
1172             Записывает в Hash значение HashCombine(Hash, Property->GetValueTypeHash(PropertyIt.Value()))
1179 Возвращает Hash
```

<a id="sym-1270866"></a>

## FDataflowNode::ValidateProperties

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1182 · function

```
void FDataflowNode::ValidateProperties()
```

AST с фрагментами · строки 1182–1208

```
1184 Если (const TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope()))
1186   Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
1188     Цикл — for (FPropertyValueIterator PropertyIt(FProperty::StaticClass(), Struct, this); PropertyIt; ++PropertyIt)
1190       Если (const FProperty* const Property = PropertyIt.Key())
1192         Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1194           Если (!StructProperty->Struct || !StructProperty->Struct->GetCppStructOps())
1197             Объявляет — FString StructPropertyName;
1198             Вызывает StructProperty->GetName(StructPropertyName)
1199             Вызывает UE_LOGF(LogChaos, Warning, "Dataflow: Context caching disable for graphs with node '%ls' due to non-hashed UPROPERTY '%ls'.", *GetName().ToString(), *StructPropertyName)
```

<a id="sym-1270867"></a>

## FDataflowNode::ValidateConnections

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1210 · function

```
bool FDataflowNode::ValidateConnections()
```

AST с фрагментами · строки 1210–1350

```
1212 Записывает в bHasValidConnections значение true
1213 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1214   Если (const TUniquePtr<FStructOnScope> ScriptOnStruct = TUniquePtr<FStructOnScope>(NewStructOnScope()))
1216     Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
1218       Цикл — for (FPropertyValueIterator PropertyIt(FProperty::StaticClass(), Struct, ScriptOnStruct->GetStructMemory()); PropertyIt; ++PropertyIt)
1220         Объявляет — const FProperty* const Property = PropertyIt.Key();
1221         Вызывает check(Property)
1222         Объявляет — TArray<const FProperty*> PropertyChain;
1223         Вызывает PropertyIt.GetPropertyChain(PropertyChain)
1224         Объявляет — const FName PropName(GetPropertyFullName(PropertyChain));
1225         Объявляет — bool bSkipConnectionCheck = false;
1226         Перебор — for (const FProperty* const PropertyChainProperty : PropertyChain)
1228           Если (PropertyChainProperty && PropertyChainProperty->HasMetaData(FDataflowNode::DataflowSkipConnection))
1230             Записывает в bSkipConnectionCheck значение true
1231             Переходит к следующей итерации — continue;
1235         Если (bSkipConnectionCheck)
1237           Переходит к следующей итерации — continue;
1240         Если (Property->HasMetaData(FDataflowNode::DataflowInput))
1242           Если (!FindInput(PropertyIt.Value()))
1244             Вызывает UE_LOGF(LogChaos, Warning, "Missing dataflow RegisterInputConnection in constructor for (%ls:%ls)", *GetName().ToString(), *PropName.ToString())
1245             Записывает в bHasValidConnections значение false
1246             Вызывает ensure(false)
1249         Если (Property->HasMetaData(FDataflowNode::DataflowOutput))
1251           Объявляет — const FDataflowOutput* const OutputConnection = FindOutput(PropertyIt.Value());
1252           Если (!OutputConnection)
1254             Вызывает UE_LOGF(LogChaos, Warning, "Missing dataflow RegisterOutputConnection in constructor for (%ls:%ls)", *GetName().ToString(),*PropName.ToString())
1255             Записывает в bHasValidConnections значение false
1256             Вызывает ensure(false)
1260           Иначе
1260             Если (const FString* PassthroughName = Property->FindMetaData(FDataflowNode::DataflowPassthrough))
1263               Объявляет — FString FullPassthroughName;
1264               Если (PropertyChain.Num() <= 1)
1266                 Записывает в FullPassthroughName значение *PassthroughName
1268               Иначе
1270                 Записывает в FullPassthroughName значение FString::Format(TEXT("{0}.{1}"), { GetPropertyFullNameString(TConstArrayView<const FProperty*>(&PropertyChain[1], PropertyChain.Num() - 1)), *PassthroughName })
1273               Объявляет — const FDataflowInput* const PassthroughConnectionInput = OutputConnection->GetPassthroughInput();
1274               Если (PassthroughConnectionInput == nullptr)
1276                 Вызывает UE_LOGF(LogChaos, Warning, "Missing DataflowPassthrough registration for (%ls:%ls)", *GetName().ToString(), *PropName.ToString())
1277                 Записывает в bHasValidConnections значение false
1278                 Вызывает ensure(false)
1280                 Возвращает false
1283               Объявляет — const FDataflowInput* const PassthroughConnectionInputFromMetadata = FindInput(FName(FullPassthroughName));
1285               Если (PassthroughConnectionInput != PassthroughConnectionInputFromMetadata)
1287                 Вызывает UE_LOGF(LogChaos, Warning, "Mismatch in declared and registered DataflowPassthrough connection; (%ls:%ls vs %ls)", *GetName().ToString(), *FullPassthroughName, *PassthroughConnectionInput->GetName().ToString())
1288                 Записывает в bHasValidConnections значение false
1289                 Вызывает ensure(false)
1292               Если (!PassthroughConnectionInputFromMetadata)
1294                 Вызывает UE_LOGF(LogChaos, Warning, "Incorrect DataflowPassthrough Connection set for (%ls:%ls)", *GetName().ToString(), *PropName.ToString())
1295                 Записывает в bHasValidConnections значение false
1296                 Вызывает ensure(false)
1299               Иначе
1299                 Если (OutputConnection->GetType() != PassthroughConnectionInput->GetType())
1301                   Вызывает UE_LOGF(LogChaos, Warning, "DataflowPassthrough connection types mismatch for (%ls:%ls)", *GetName().ToString(), *PropName.ToString())
1302                   Записывает в bHasValidConnections значение false
1303                   Вызывает ensure(false)
1306             Иначе
1306               Если (OutputConnection->GetPassthroughInput())
1308                 Вызывает UE_LOGF(LogChaos, Warning, "Missing DataflowPassthrough declaration for (%ls:%ls)", *GetName().ToString(), *PropName.ToString())
1309                 Записывает в bHasValidConnections значение false
1310                 Вызывает ensure(false)
1315       Ветка препроцессора — #if 0
1318         Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& ExpandedInput : ExpandedInputs)
1320           Объявляет — const FDataflowInput* Input = ExpandedInput.Value;
1322           Если (const FProperty* Property = Input->GetProperty())
1324             Если (!Property->HasMetaData(FDataflowNode::DataflowInput))
1326               Вызывает ensure(false)
1327               Вызывает UE_LOGF(LogChaos, Warning, "Missing dataflow DataflowInput declaration for (%ls:%ls)", *GetName().ToString(), *Property->GetFName().ToString())
1332         Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& Output : ExpandedOutputs)
1334           Объявляет — FDataflowOutput* OutputVal = Output.Value;
1336           Если (const FProperty* Property = OutputVal->GetProperty())
1338             Если (!Property->HasMetaData(FDataflowNode::DataflowOutput))
1340               Вызывает ensure(false)
1341               Вызывает UE_LOGF(LogChaos, Warning, "Missing dataflow DataflowOutput declaration for (%ls:%ls)", *GetName().ToString(), *Property->GetFName().ToString())
1349 Возвращает bHasValidConnections
```

<a id="sym-1270868"></a>

## FDataflowNode::ShouldInvalidateOnPropertyChanged

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1352 · function

```
bool FDataflowNode::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST с фрагментами · строки 1352–1358

```
1354 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Will be made private in 5.9, use IsColorOverriden() instead.") return InPropertyChangedEvent.GetPropertyName() != GET_MEMBER_NAME_CHECKED(FDataflowNode, bOverrideColor) &&
1356 Операция — InPropertyChangedEvent.GetPropertyName() != GET_MEMBER_NAME_CHECKED(FDataflowNode, OverrideColor)
1357 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1270869"></a>

## FDataflowNode::NewStructOnScopeConst

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1360 · function

```
TUniquePtr<const FStructOnScope> FDataflowNode::NewStructOnScopeConst() const
```

AST · строки 1360–1366

```
1365 Возвращает TUniquePtr<const FStructOnScope>(const_cast<FDataflowNode*>(this)->NewStructOnScope())
```

<a id="sym-1270870"></a>

## FDataflowNode::GetToolTip

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1368 · function

```
FString FDataflowNode::GetToolTip() const
```

AST · строки 1368–1372

```
1370 Объявляет — const UE::Dataflow::FFactoryParameters& FactoryParameters = UE::Dataflow::FNodeFactory::GetInstance()->GetParameters(GetType());
1371 Возвращает FactoryParameters.ToolTip
```

<a id="sym-1270871"></a>

## FDataflowNode::GetPinDisplayName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1374 · function

```
FText FDataflowNode::GetPinDisplayName(const FName & PropertyFullName,const UE::Dataflow::FPin::EDirection Direction) const
```

AST · строки 1374–1406

```
1376 Объявляет — int32 ContainerIndex = INDEX_NONE;
1378 Если (Direction == UE::Dataflow::FPin::EDirection::INPUT)
1380   Если (const FDataflowInput* const Input = FindInput(PropertyFullName))
1382     Записывает в ContainerIndex значение Input->GetContainerIndex()
1385 Иначе
1385   Если (Direction == UE::Dataflow::FPin::EDirection::OUTPUT)
1387     Если (const FDataflowOutput* const Output = FindOutput(PropertyFullName))
1389       Записывает в ContainerIndex значение Output->GetContainerIndex()
1393 Если (const TUniquePtr<const FStructOnScope> ScriptOnStruct = NewStructOnScopeConst())
1395   Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
1397     Объявляет — TArray<const FProperty*> PropertyChain;
1398     Если (FindProperty(Struct, PropertyFullName, &PropertyChain))
1400       Возвращает GetPropertyDisplayNameText(PropertyChain, ContainerIndex)
1405 Возвращает FText()
```

<a id="sym-1270872"></a>

## FDataflowNode::GetPinToolTip

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1408 · function

```
FString FDataflowNode::GetPinToolTip(const FName & PropertyFullName,const UE::Dataflow::FPin::EDirection Direction) const
```

AST · строки 1408–1444

```
1410 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1411   Если (Direction == UE::Dataflow::FPin::EDirection::INPUT)
1413     Если (const FDataflowInput* const Input = FindInput(PropertyFullName))
1415       Если (const FProperty* const Property = Input->GetProperty())
1417         Возвращает UE::Dataflow::Private::GetPinToolTipFromProperty(Property)
1421   Иначе
1421     Если (Direction == UE::Dataflow::FPin::EDirection::OUTPUT)
1423       Если (const FDataflowOutput* const Output = FindOutput(PropertyFullName))
1425         Если (const FProperty* const Property = Output->GetProperty())
1427           Возвращает UE::Dataflow::Private::GetPinToolTipFromProperty(Property)
1431     Иначе
1431       Если (const TUniquePtr<const FStructOnScope> ScriptOnStruct = NewStructOnScopeConst())
1433         Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
1435           Если (const FProperty* const Property = FindProperty(Struct, PropertyFullName))
1437             Возвращает UE::Dataflow::Private::GetPinToolTipFromProperty(Property)
1443 Возвращает {}
```

<a id="sym-1270873"></a>

## FDataflowNode::GetPinMetaData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1446 · function

```
TArray<FString> FDataflowNode::GetPinMetaData(const FName & PropertyFullName,const UE::Dataflow::FPin::EDirection Direction) const
```

AST · строки 1446–1482

```
1448 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1449   Если (Direction == UE::Dataflow::FPin::EDirection::INPUT)
1451     Если (const FDataflowInput* const Input = FindInput(PropertyFullName))
1453       Если (const FProperty* const Property = Input->GetProperty())
1455         Возвращает UE::Dataflow::Private::GetPinMetaDataFromProperty(Property)
1459   Иначе
1459     Если (Direction == UE::Dataflow::FPin::EDirection::OUTPUT)
1461       Если (const FDataflowOutput* const Output = FindOutput(PropertyFullName))
1463         Если (const FProperty* const Property = Output->GetProperty())
1465           Возвращает UE::Dataflow::Private::GetPinMetaDataFromProperty(Property)
1469     Иначе
1469       Если (const TUniquePtr<const FStructOnScope> ScriptOnStruct = NewStructOnScopeConst())
1471         Если (const UStruct* const Struct = ScriptOnStruct->GetStruct())
1473           Если (const FProperty* const Property = FindProperty(Struct, PropertyFullName))
1475             Возвращает UE::Dataflow::Private::GetPinMetaDataFromProperty(Property)
1481 Возвращает TArray<FString>()
```

<a id="sym-1270874"></a>

## FDataflowNode::GetDataflowGraph

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1484 · function

```
TSharedPtr<UE::Dataflow::FGraph> FDataflowNode::GetDataflowGraph() const
```

Возвращает результат WeakDataflowGraph.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1487

```
1486 Возвращает WeakDataflowGraph.Pin()
```

<a id="sym-1270875"></a>

## FDataflowNode::ForwardInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1489 · function

```
void FDataflowNode::ForwardInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,const UE::Dataflow::FConnectionReference & Reference) const
```

AST · строки 1489–1507

```
1491 Если (const FDataflowOutput* Output = FindOutput(Reference))
1493   Если (const FDataflowInput* Input = FindInput(InputReference))
1496     Вызывает Output->ForwardInput(Input, Context)
1498   Иначе
1500     Вызывает checkfSlow(false, TEXT("This input could not be found within this node, check this has been properly registered in the node constructor"))
1503 Иначе
1505   Вызывает checkfSlow(false, TEXT("This output could not be found within this node, check this has been properly registered in the node constructor"))
```

<a id="sym-1270876"></a>

## FDataflowNode::SetArraySizeFromInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1510 · function

```
void FDataflowNode::SetArraySizeFromInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,const int32 * OutputReference) const
```

AST с фрагментами · строки 1510–1526

```
1512 Объявляет — int32 OutSize = 0;
1513 Если (const FDataflowInput* ArrayInput = FindInput(InputReference))
1515   Если (ArrayInput->IsConnected())
1518     Вызывает ArrayInput->PullValue(Context)
1520     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutSize = Context.GetArraySizeFromData(ArrayInput->GetConnection()->CacheKey());
1522     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1525 Вызывает SetValue(Context, OutSize, OutputReference)
```

<a id="sym-1270877"></a>

## FDataflowNode::SetArrayElementFromInput

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1529 · function

```
void FDataflowNode::SetArrayElementFromInput(UE::Dataflow::FContext & Context,const UE::Dataflow::FConnectionReference & InputReference,int32 Index,const void * OutputReference) const
```

AST с фрагментами · строки 1529–1552

```
1531 Если (const FDataflowOutput* Output = FindOutput(OutputReference))
1533   Если (const FDataflowInput* ArrayInput = FindInput(InputReference))
1535     Если (ArrayInput->IsConnected())
1538       Вызывает ArrayInput->PullValue(Context)
1540       Объявляет — const UE::Dataflow::FContextCacheKey ArrayKey = ArrayInput->GetConnection()->CacheKey();
1541       Объявляет — const UE::Dataflow::FContextCacheKey ElementKey = Output->CacheKey();
1543       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Context.SetArrayElementFromData(ArrayKey, Index, ElementKey, Output->GetProperty(), Output->GetOwningNodeGuid(), Output->GetOwningNodeValueHash(), Output->GetOwningNodeTimestamp());
1545       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return;
1550   Вызывает Output->SetNullValue(Context)
```

<a id="sym-1270878"></a>

## FDataflowNode::TrySetConnectionType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1554 · function

```
bool FDataflowNode::TrySetConnectionType(FDataflowConnection * Connection,FName NewType)
```

AST · строки 1554–1568

```
1556 Если (Connection)
1558   Если (Connection->IsAnyType() && Connection->GetType() != NewType && !FDataflowConnection::IsAnyType(NewType))
1560     Если (SetConnectionConcreteType(Connection, NewType))
1562       Вызывает NotifyConnectionTypeChanged(Connection)
1563       Возвращает true
1567 Возвращает false
```

<a id="sym-1270879"></a>

## FDataflowNode::NotifyConnectionTypeChanged

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1570 · function

```
void FDataflowNode::NotifyConnectionTypeChanged(FDataflowConnection * Connection)
```

AST · строки 1570–1576

```
1572 Если (Connection && Connection->IsAnyType())
1574   Вызывает OnConnectionTypeChanged(*Connection)
```

<a id="sym-1270880"></a>

## FDataflowNode::GetDependentConnectionType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1578 · function

```
FName FDataflowNode::GetDependentConnectionType(const FDataflowConnection & SourceConnection,const FDataflowConnection & DependentConnection) const
```

Возвращает результат SourceConnection.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1582

```
1581 Возвращает SourceConnection.GetType()
```

<a id="sym-1270881"></a>

## FDataflowNode::OnConnectionTypeChanged

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1584 · function

```
bool FDataflowNode::OnConnectionTypeChanged(const FDataflowConnection & Connection)
```

AST · строки 1584–1615

```
1588 Объявляет — const FName DependencyGroup = Connection.GetTypeDependencyGroup();
1589 Если (DependencyGroup.IsNone())
1591   Возвращает false
1595 Если (IsAnytypeDependencyConnected(DependencyGroup, &Connection))
1597   Возвращает false
1601 Объявляет — bool bTypeChanged = false;
1602 Вызывает ForEachConnection( [this, &Connection, &bTypeChanged, &DependencyGroup](FDataflowConnection* OtherConnection) { if (OtherConnection && (OtherConnection->GetTypeDependencyGroup() == DependencyGroup)) { const FName NewType = GetDependentConnectionType(Connection, *OtherConnection); SetConnectionConcreteType(OtherConnection, NewType); bTypeChanged = true; } return true; })
1614 Возвращает bTypeChanged
```

<a id="sym-1270882"></a>

## FDataflowNode::OnConnectionTypeChanged::__anon2ddece050102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1604 · function

```
FDataflowNode::OnConnectionTypeChanged::__anon2ddece050102(FDataflowConnection* OtherConnection)
```

Лямбда AST · строки 1604–1612

```
1603 Захват лямбды — [this, &Connection, &bTypeChanged, &DependencyGroup]
1605 Если (OtherConnection && (OtherConnection->GetTypeDependencyGroup() == DependencyGroup))
1607   Объявляет — const FName NewType = GetDependentConnectionType(Connection, *OtherConnection);
1608   Вызывает SetConnectionConcreteType(OtherConnection, NewType)
1609   Записывает в bTypeChanged значение true
1611 Возвращает true
```

<a id="sym-1270883"></a>

## FDataflowNode::SetConnectionConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1617 · function

```
bool FDataflowNode::SetConnectionConcreteType(const UE::Dataflow::FConnectionKey & ConnectionKey,FName NewType)
```

AST · строки 1617–1620

```
1619 Возвращает SetConnectionConcreteType(FindConnection(ConnectionKey), NewType)
```

<a id="sym-1270884"></a>

## FDataflowNode::SetInputConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1622 · function

```
bool FDataflowNode::SetInputConcreteType(const UE::Dataflow::FConnectionReference & InputReference,FName NewType)
```

AST · строки 1622–1625

```
1624 Возвращает SetConnectionConcreteType(FindInput(InputReference), NewType)
```

<a id="sym-1270885"></a>

## FDataflowNode::SetOutputConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1627 · function

```
bool FDataflowNode::SetOutputConcreteType(const UE::Dataflow::FConnectionReference & OutputReference,FName NewType)
```

AST · строки 1627–1630

```
1629 Возвращает SetConnectionConcreteType(FindOutput(OutputReference), NewType)
```

<a id="sym-1270886"></a>

## FDataflowNode::SetOutputConnectionConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1632 · function

```
bool FDataflowNode::SetOutputConnectionConcreteType(FDataflowConnection * Output,FName NewType)
```

AST · строки 1632–1639

```
1634 Если (Output && Output->GetOwningNode() == this && Output->GetDirection() == UE::Dataflow::FPin::EDirection::OUTPUT)
1636   Возвращает SetConnectionConcreteType(Output, NewType)
1638 Возвращает false
```

<a id="sym-1270887"></a>

## FDataflowNode::SetAllConnectionConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1641 · function

```
bool FDataflowNode::SetAllConnectionConcreteType(FName NewType)
```

AST · строки 1641–1654

```
1643 Объявляет — bool bChanged = false;
1644 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowInput*>& InputEntry : ExpandedInputs)
1646   Обновляет bChanged операцией |= с SetConnectionConcreteType(InputEntry.Value, NewType)
1649 Перебор — for (const TPair<UE::Dataflow::FConnectionKey, FDataflowOutput*>& OutputEntry : ExpandedOutputs)
1651   Обновляет bChanged операцией |= с SetConnectionConcreteType(OutputEntry.Value, NewType)
1653 Возвращает bChanged
```

<a id="sym-1270888"></a>

## FDataflowNode::SetConnectionConcreteType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1656 · function

```
bool FDataflowNode::SetConnectionConcreteType(FDataflowConnection * Connection,FName NewType,FName InTypeDependencyGroup)
```

AST · строки 1656–1696

```
1658 Объявляет — bool bSuccess = false;
1659 Если (Connection)
1661   Если (Connection->GetType() != NewType)
1663     Если (TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = GetDataflowGraph())
1666       Объявляет — TArray<FDataflowConnection*> RemoteConnections;
1667       Вызывает Connection->GetConnections(RemoteConnections)
1668       Вызывает DataflowGraph->ClearConnections(Connection)
1671       Объявляет — const bool bWasTypeLocked = Connection->IsTypeLocked();
1672       Вызывает Connection->UnlockType()
1674       Записывает в bSuccess значение Connection->SetConcreteType(NewType)
1678       Если (bWasTypeLocked)
1680         Вызывает Connection->LockType()
1684       Перебор — for (FDataflowConnection* RemoteConnection : RemoteConnections)
1686         Вызывает DataflowGraph->Connect(Connection, RemoteConnection)
1690   Если (InTypeDependencyGroup != NAME_None && Connection->GetTypeDependencyGroup() == NAME_None)
1692     Вызывает Connection->ForceTypeDependencyGroup(InTypeDependencyGroup)
1695 Возвращает bSuccess
```

<a id="sym-1270889"></a>

## FDataflowNode::IsAnytypeDependencyConnected

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1698 · function

```
bool FDataflowNode::IsAnytypeDependencyConnected(FName DependencyGroup,const FDataflowConnection * IgnoreConnection) const
```

AST · строки 1698–1723

```
1700 Если (DependencyGroup.IsNone())
1702   Возвращает false
1706 Объявляет — bool bIsAnyDependencyConnected = false;
1707 Вызывает ForEachConnection( [&bIsAnyDependencyConnected, &IgnoreConnection, &DependencyGroup](const FDataflowConnection* Connection) { // ignore the connection that is actively being notified if (Connection && (Connection->GetTypeDependencyGroup() == DependencyGroup) && (IgnoreConnection == nullptr || Connection != IgnoreConnection) && Connection->IsConnected() ) { bIsAnyDependencyConnected = true; return false; // stop the iteration } return true; })
1722 Возвращает bIsAnyDependencyConnected
```

<a id="sym-1270890"></a>

## FDataflowNode::IsAnytypeDependencyConnected::__anon2ddece050202

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNode.cpp, строка 1709 · function

```
FDataflowNode::IsAnytypeDependencyConnected::__anon2ddece050202(const FDataflowConnection* Connection)
```

Лямбда AST · строки 1709–1721

```
1708 Захват лямбды — [&bIsAnyDependencyConnected, &IgnoreConnection, &DependencyGroup]
1711 Если (Connection && (Connection->GetTypeDependencyGroup() == DependencyGroup) && (IgnoreConnection == nullptr || Connection != IgnoreConnection) && Connection->IsConnected() )
1717   Записывает в bIsAnyDependencyConnected значение true
1718   Возвращает false
1720 Возвращает true
```

<a id="sym-1270891"></a>

## UE::Dataflow::FNodeColorsRegistry::FNodeColorsRegistry

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 11 · function

```
UE::Dataflow::FNodeColorsRegistry::FNodeColorsRegistry()
```

AST · строки 11–22

```
13 Объявляет — UDataflowSettings* DataflowSettings = GetMutableDefault<UDataflowSettings>();
14 Записывает в DataflowSettingsChangedDelegateHandle значение DataflowSettings->GetOnDataflowSettingsChangedDelegate().AddRaw(this, &FNodeColorsRegistry::NodeColorsChangedInSettings)
16 Объявляет — const FNodeColorsMap NodeColorsMap = DataflowSettings->GetNodeColorsMap();
18 Перебор — for (auto& Elem : NodeColorsMap)
20   Записывает в ColorsMap.FindOrAdd(Elem.Key) значение Elem.Value
```

<a id="sym-1270892"></a>

## UE::Dataflow::FNodeColorsRegistry::~FNodeColorsRegistry

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 24 · function

```
UE::Dataflow::FNodeColorsRegistry::~FNodeColorsRegistry()
```

AST · строки 24–34

```
26 Если (UObjectInitialized())
28   Если (IsClassLoaded<UDataflowSettings>())
30     Объявляет — UDataflowSettings* DataflowSettings = GetMutableDefault<UDataflowSettings>();
31     Вызывает DataflowSettings->GetOnDataflowSettingsChangedDelegate().Remove(DataflowSettingsChangedDelegateHandle)
```

<a id="sym-1270893"></a>

## UE::Dataflow::FNodeColorsRegistry::Get

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 36 · function

```
FNodeColorsRegistry & UE::Dataflow::FNodeColorsRegistry::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает TLazySingleton<FNodeColorsRegistry>::Get()
```

<a id="sym-1270894"></a>

## UE::Dataflow::FNodeColorsRegistry::TearDown

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 41 · function

```
void UE::Dataflow::FNodeColorsRegistry::TearDown()
```

AST · строки 41–44

```
43 Возвращает TLazySingleton<FNodeColorsRegistry>::TearDown()
```

<a id="sym-1270895"></a>

## UE::Dataflow::FNodeColorsRegistry::RegisterNodeColors

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 46 · function

```
void UE::Dataflow::FNodeColorsRegistry::RegisterNodeColors(const FName & Category,const FNodeColors & NodeColors)
```

AST · строки 46–55

```
48 Если (!ColorsMap.Contains(Category))
50   Вызывает ColorsMap.Add(Category, NodeColors)
54 Вызывает GetMutableDefault<UDataflowSettings>()->RegisterColors(Category, NodeColors)
```

<a id="sym-1270896"></a>

## UE::Dataflow::FNodeColorsRegistry::GetNodeTitleColor

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 57 · function

```
FLinearColor UE::Dataflow::FNodeColorsRegistry::GetNodeTitleColor(const FName & Category) const
```

AST · строки 57–84

```
59 Если (ColorsMap.Contains(Category))
61   Возвращает ColorsMap[Category].NodeTitleColor
63 Иначе
66   Объявляет — FString CategoryString = Category.ToString();
67   Если (CategoryString.Contains(TEXT("|")))
69     Тело цикла — do
70       Объявляет — FString LfString, RtString;
71       Если (CategoryString.Split(TEXT("|"), &LfString, &RtString, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
73         Если (ColorsMap.Contains(FName(*LfString)))
75           Возвращает ColorsMap[FName(*LfString)].NodeTitleColor
78         Записывает в CategoryString значение LfString
69     Условие продолжения — (CategoryString.Contains(TEXT("|")))
83 Возвращает FNodeColors().NodeTitleColor
```

<a id="sym-1270897"></a>

## UE::Dataflow::FNodeColorsRegistry::GetNodeBodyTintColor

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 86 · function

```
FLinearColor UE::Dataflow::FNodeColorsRegistry::GetNodeBodyTintColor(const FName & Category) const
```

AST · строки 86–113

```
88 Если (ColorsMap.Contains(Category))
90   Возвращает ColorsMap[Category].NodeBodyTintColor
92 Иначе
95   Объявляет — FString CategoryString = Category.ToString();
96   Если (CategoryString.Contains(TEXT("|")))
98     Тело цикла — do
99       Объявляет — FString LfString, RtString;
100       Если (CategoryString.Split(TEXT("|"), &LfString, &RtString, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
102         Если (ColorsMap.Contains(FName(*LfString)))
104           Возвращает ColorsMap[FName(*LfString)].NodeBodyTintColor
107         Записывает в CategoryString значение LfString
98     Условие продолжения — (CategoryString.Contains(TEXT("|")))
112 Возвращает FNodeColors().NodeBodyTintColor
```

<a id="sym-1270898"></a>

## UE::Dataflow::FNodeColorsRegistry::NodeColorsChangedInSettings

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 115 · function

```
void UE::Dataflow::FNodeColorsRegistry::NodeColorsChangedInSettings(const FNodeColorsMap & NodeColorsMap)
```

AST · строки 115–121

```
117 Перебор — for (auto& Elem : NodeColorsMap)
119   Записывает в ColorsMap.FindOrAdd(Elem.Key) значение Elem.Value
```

<a id="sym-1270899"></a>

## UE::Dataflow::FPinSettingsRegistry::FPinSettingsRegistry

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 125 · function

```
UE::Dataflow::FPinSettingsRegistry::FPinSettingsRegistry()
```

AST · строки 125–136

```
127 Объявляет — UDataflowSettings* DataflowSettings = GetMutableDefault<UDataflowSettings>();
128 Записывает в DataflowSettingsChangedDelegateHandle значение DataflowSettings->GetOnDataflowSettingsChangedPinSettingsDelegate().AddRaw(this, &FPinSettingsRegistry::PinSettingsChangedInSettings)
130 Объявляет — const FPinSettingsMap PinColorMap = DataflowSettings->GetPinSettingsMap();
132 Перебор — for (auto& Elem : PinColorMap)
134   Записывает в SettingsMap.FindOrAdd(Elem.Key) значение Elem.Value
```

<a id="sym-1270900"></a>

## UE::Dataflow::FPinSettingsRegistry::~FPinSettingsRegistry

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 138 · function

```
UE::Dataflow::FPinSettingsRegistry::~FPinSettingsRegistry()
```

AST · строки 138–148

```
140 Если (UObjectInitialized())
142   Если (IsClassLoaded<UDataflowSettings>())
144     Объявляет — UDataflowSettings* DataflowSettings = GetMutableDefault<UDataflowSettings>();
145     Вызывает DataflowSettings->GetOnDataflowSettingsChangedDelegate().Remove(DataflowSettingsChangedDelegateHandle)
```

<a id="sym-1270901"></a>

## UE::Dataflow::FPinSettingsRegistry::Get

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 150 · function

```
FPinSettingsRegistry & UE::Dataflow::FPinSettingsRegistry::Get()
```

Границы Ctags · строки 150–153

```
152 Возвращает TLazySingleton<FPinSettingsRegistry>::Get()
```

<a id="sym-1270902"></a>

## UE::Dataflow::FPinSettingsRegistry::TearDown

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 155 · function

```
void UE::Dataflow::FPinSettingsRegistry::TearDown()
```

AST · строки 155–158

```
157 Возвращает TLazySingleton<FPinSettingsRegistry>::TearDown()
```

<a id="sym-1270903"></a>

## UE::Dataflow::FPinSettingsRegistry::RegisterPinSettings

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 160 · function

```
void UE::Dataflow::FPinSettingsRegistry::RegisterPinSettings(const FName & PinType,const FPinSettings & InSettings)
```

AST · строки 160–169

```
162 Если (!SettingsMap.Contains(PinType))
164   Вызывает SettingsMap.Add(PinType, InSettings)
168 Вызывает GetMutableDefault<UDataflowSettings>()->RegisterPinSettings(PinType, InSettings)
```

<a id="sym-1270904"></a>

## UE::Dataflow::FPinSettingsRegistry::GetPinColor

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 171 · function

```
FLinearColor UE::Dataflow::FPinSettingsRegistry::GetPinColor(const FName & PinType) const
```

AST · строки 171–179

```
173 Если (SettingsMap.Contains(PinType))
175   Возвращает SettingsMap[PinType].PinColor
178 Возвращает FLinearColor(0.f, 0.f, 0.f)
```

<a id="sym-1270905"></a>

## UE::Dataflow::FPinSettingsRegistry::GetPinWireThickness

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 181 · function

```
float UE::Dataflow::FPinSettingsRegistry::GetPinWireThickness(const FName & PinType) const
```

AST · строки 181–189

```
183 Если (SettingsMap.Contains(PinType))
185   Возвращает SettingsMap[PinType].WireThickness
188 Возвращает 1.f
```

<a id="sym-1270906"></a>

## UE::Dataflow::FPinSettingsRegistry::PinSettingsChangedInSettings

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 191 · function

```
void UE::Dataflow::FPinSettingsRegistry::PinSettingsChangedInSettings(const FPinSettingsMap & PinSettingsrMap)
```

AST · строки 191–197

```
193 Перебор — for (auto& Elem : PinSettingsrMap)
195   Записывает в SettingsMap.FindOrAdd(Elem.Key) значение Elem.Value
```

<a id="sym-1270907"></a>

## UE::Dataflow::FPinSettingsRegistry::IsPinTypeRegistered

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 199 · function

```
bool UE::Dataflow::FPinSettingsRegistry::IsPinTypeRegistered(const FName & PinType) const
```

AST · строки 199–207

```
201 Если (SettingsMap.Contains(PinType))
203   Возвращает true
206 Возвращает false
```

<a id="sym-1270908"></a>

## UE::Dataflow::FIconCategoryRegistry::Get

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 211 · function

```
FIconCategoryRegistry & UE::Dataflow::FIconCategoryRegistry::Get()
```

Границы Ctags · строки 211–215

```
213 Объявляет — static FIconCategoryRegistry Instance;
214 Возвращает Instance
```

<a id="sym-1270909"></a>

## UE::Dataflow::FIconCategoryRegistry::RegisterCategoryIcon

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 217 · function

```
void UE::Dataflow::FIconCategoryRegistry::RegisterCategoryIcon(const TCHAR * Category,const TCHAR * IconName,const TCHAR * StyleName)
```

AST · строки 217–230

```
219 Если (Category && IconName)
221   Объявляет — FName CategoryName(Category);
222   Если (!IconsByCategory.Contains(CategoryName))
224     Объявляет — FIconInfo IconInfo;
225     Записывает в IconInfo.IconName значение FName(IconName)
226     Записывает в IconInfo.StyleName значение StyleName ? FName(StyleName) : FAppStyle::GetAppStyleSetName()
227     Вызывает IconsByCategory.Add(Category, IconInfo)
```

<a id="sym-1270910"></a>

## UE::Dataflow::FIconCategoryRegistry::GetCategoryIcon

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeColorsRegistry.cpp, строка 233 · function

```
FSlateIcon UE::Dataflow::FIconCategoryRegistry::GetCategoryIcon(const FName Category) const
```

AST · строки 233–240

```
235 Если (const FIconInfo* IconInfo = IconsByCategory.Find(Category))
237   Возвращает FSlateIcon(IconInfo->StyleName, IconInfo->IconName)
239 Возвращает FSlateIcon()
```

<a id="sym-1270911"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowFactory,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1270912"></a>

## UE::Dataflow::FNodeFactory::FNodeFactory

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 22 · function

```
UE::Dataflow::FNodeFactory::FNodeFactory()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1270913"></a>

## UE::Dataflow::FNodeFactory::~FNodeFactory

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 26 · function

```
UE::Dataflow::FNodeFactory::~FNodeFactory()
```

AST · строки 26–29

```
28 Операция — delete Instance
```

<a id="sym-1270914"></a>

## UE::Dataflow::FNodeFactory::GetInstance

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 31 · function

```
FNodeFactory * UE::Dataflow::FNodeFactory::GetInstance()
```

AST · строки 31–39

```
33 Если (!Instance)
35   Записывает в Instance значение new FNodeFactory()
36   Вызывает Instance->RegisterDefaultNodes()
38 Возвращает Instance
```

<a id="sym-1270915"></a>

## UE::Dataflow::FNodeFactory::RegisterNodeStaticInternal

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 42 · function

```
void UE::Dataflow::FNodeFactory::RegisterNodeStaticInternal(UScriptStruct * StaticStruct,FName StaticType,const char * StaticDisplay,const char * StaticCategory,const FString & StaticTags,FRawNewNodeFunction CreationFunction)
```

AST · строки 42–72

```
47 Объявляет — FNewNodeParameters CreateParams { .Guid = FGuid::NewGuid(), .Type = FName{}, .Name = StaticType, .OwningObject = GetTransientPackage() };
56 Объявляет — FDataflowNode* DefaultNode = CreationFunction(CreateParams).Release();
58 Объявляет — FFactoryParameters FactoryParameters { .TypeName = StaticType, .DisplayName = StaticDisplay, .Category = StaticCategory, .Tags = StaticTags, .ToolTip = GetToolTipFromStruct(StaticStruct, StaticType, StaticDisplay), .bIsDeprecated = IsNodeDeprecated(StaticStruct), .bIsExperimental= IsNodeExperimental(StaticStruct), .NodeVersion = GetVersionFromTypeName(StaticType), .DefaultNodeObject = TSharedPtr<FDataflowNode>(DefaultNode), // ...then transfer ownership to the SharedPtr };
71 Вызывает GetInstance()->RegisterNode(FactoryParameters, CreationFunction)
```

<a id="sym-1270916"></a>

## UE::Dataflow::FNodeFactory::RegisterDefaultNodes

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 74 · function

```
void UE::Dataflow::FNodeFactory::RegisterDefaultNodes()
```

AST · строки 74–87

```
77 Вызывает RegisterAnyTypes()
78 Вызывает RegisterPrimitiveTypes()
80 Вызывает RegisterDataflowCoreColors()
82 Вызывает RegisterCoreNodes()
83 Вызывает RegisterDataflowMathNodes()
84 Вызывает RegisterDataflowVectorNodes()
85 Вызывает RegisterDataflowImageNodes()
86 Вызывает RegisterDataflowConvertNodes()
```

<a id="sym-1270917"></a>

## UE::Dataflow::FNodeFactory::NewNodeFromRegisteredType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 89 · function

```
TSharedPtr<FDataflowNode> UE::Dataflow::FNodeFactory::NewNodeFromRegisteredType(FGraph & Graph,const FNewNodeParameters & Param)
```

AST · строки 89–105

```
91 Если (ClassMap.Contains(Param.Type))
93   Объявляет — TUniquePtr<FDataflowNode> NewNode = ClassMap[Param.Type](Param);
94   Если (NewNode->HasValidConnections())
96     Возвращает Graph.AddNode(TSharedPtr<FDataflowNode>(NewNode.Release()))
99   Объявляет — const FText ErrorTitle = FText::FromString("Node Factory");
100   Объявляет — const FString ErrorMessageString = FString::Printf(TEXT("Cannot create Node %s. Node Type %s is not well defined."), *NewNode->GetName().ToString(), *NewNode->GetDisplayName().ToString());
101   Объявляет — const FText ErrorMessage = FText::FromString(ErrorMessageString);
102   Вызывает FMessageDialog::Debugf(ErrorMessage, ErrorTitle)
104 Возвращает TSharedPtr<FDataflowNode>(nullptr)
```

<a id="sym-1270918"></a>

## UE::Dataflow::FNodeFactory::RegisterNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 107 · function

```
void UE::Dataflow::FNodeFactory::RegisterNode(const FFactoryParameters & Parameters,FNewNodeFunction NewFunction)
```

AST с фрагментами · строки 107–157

```
109 Объявляет — bool bRegisterNode = true;
117 Объявляет — FFactoryParameters NewParameters{ Parameters };
118 Записывает в NewParameters.DisplayName значение FName(Parameters.DisplayName.ToString() + "_" + Parameters.NodeVersion.ToString())
120 Если (ClassMap.Contains(NewParameters.TypeName))
122   Если (ParametersMap[NewParameters.TypeName].DisplayName.IsEqual(NewParameters.DisplayName))
124     Фрагмент с неоднозначным синтаксисом — UE_LOG(LogDataflowFactory, Warning, TEXT("Warning : Dataflow node registration mismatch with type(%s).The \
						nodes have inconsistent display names(%s) vs(%s).There are two nodes \
						with the same type being registered."), *NewParameters.TypeName.ToString(),
128     Операция — *ParametersMap[NewParameters.TypeName].DisplayName.ToString(), *NewParameters.DisplayName.ToString()
131   Если (ParametersMap[NewParameters.TypeName].Category.IsEqual(NewParameters.Category))
133     Вызывает UE_LOG(LogDataflowFactory, Warning, TEXT("Warning : Dataflow node registration mismatch with type (%s). The nodes \
						have inconsistent categories names (%s) vs (%s). There are two different nodes \
						with the same type being registered. "), *NewParameters.TypeName.ToString(), *ParametersMap[NewParameters.TypeName].DisplayName.ToString(), *NewParameters.DisplayName.ToString())
140   Если (!ClassMap.Contains(NewParameters.TypeName))
142     Вызывает UE_LOG(LogDataflowFactory, Warning, TEXT("Warning: Attempted to register node type(%s) with display name (%s) \
						that conflicts with an existing nodes display name (%s)."), *NewParameters.TypeName.ToString(), *NewParameters.DisplayName.ToString(), *ParametersMap[NewParameters.TypeName].DisplayName.ToString())
149 Иначе
151   Вызывает ClassMap.Add(NewParameters.TypeName, NewFunction)
152   Вызывает ParametersMap.Add(NewParameters.TypeName, NewParameters)
154   Объявляет — const FName TypeNameNoVersion = GetTypeNameNoVersion(NewParameters.TypeName);
155   Вызывает VersionMap.FindOrAdd(TypeNameNoVersion).AddUnique(NewParameters.TypeName)
```

<a id="sym-1270919"></a>

## UE::Dataflow::FNodeFactory::RegisterGetterNodeForAssetType

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 159 · function

```
void UE::Dataflow::FNodeFactory::RegisterGetterNodeForAssetType(FName AssetTypeName,FName NodeTypeName)
```

AST · строки 159–166

```
161 Если (ensure(!GetterNodesByAssetType.Contains(AssetTypeName)))
163   Вызывает GetterNodesByAssetType.Emplace(AssetTypeName, NodeTypeName)
```

<a id="sym-1270920"></a>

## UE::Dataflow::FNodeFactory::GetGetterNodeFromAssetClass

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 168 · function

```
FName UE::Dataflow::FNodeFactory::GetGetterNodeFromAssetClass(const UClass & AssetClass) const
```

AST · строки 168–180

```
170 Если (const FName* GetterNodeTypeName = GetterNodesByAssetType.Find(AssetClass.GetFName()))
172   Возвращает *GetterNodeTypeName
175 Если (const UClass* AssetParentClass = AssetClass.GetSuperClass())
177   Возвращает GetGetterNodeFromAssetClass(*AssetParentClass)
179 Возвращает {}
```

<a id="sym-1270921"></a>

## UE::Dataflow::FNodeFactory::GetVersionFromTypeName

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 182 · function

```
FName UE::Dataflow::FNodeFactory::GetVersionFromTypeName(const FName & TypeName)
```

AST · строки 182–195

```
184 Объявляет — const FString String = TypeName.ToString();
185 Объявляет — const int32 Index = String.Find("_v", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
186 Если (Index == INDEX_NONE)
188   Возвращает FName("v1")
190 Иначе
192   Объявляет — FString VersionString = String.Mid(Index + 1);
193   Возвращает FName(*VersionString)
```

<a id="sym-1270922"></a>

## UE::Dataflow::FNodeFactory::GetNumVersionFromVersion

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 197 · function

```
int32 UE::Dataflow::FNodeFactory::GetNumVersionFromVersion(const FName & Version)
```

AST · строки 197–202

```
199 Объявляет — const FString String = Version.ToString();
200 Объявляет — const FString NumVersionString = String.Mid(1);
201 Возвращает FCString::Atoi(*NumVersionString)
```

<a id="sym-1270923"></a>

## UE::Dataflow::FNodeFactory::IsNodeDeprecated

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 204 · function

```
bool UE::Dataflow::FNodeFactory::IsNodeDeprecated(const FName NodeType)
```

AST · строки 204–217

```
207 Если (FNodeFactory* Factory = GetInstance())
209   Объявляет — const FFactoryParameters& Param = Factory->GetParameters(NodeType);
210   Если (Param.IsValid() && Param.IsDeprecated())
212     Возвращает true
216 Возвращает false
```

<a id="sym-1270924"></a>

## UE::Dataflow::FNodeFactory::IsNodeExperimental

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 219 · function

```
bool UE::Dataflow::FNodeFactory::IsNodeExperimental(const FName NodeType)
```

AST · строки 219–232

```
222 Если (FNodeFactory* Factory = GetInstance())
224   Объявляет — const FFactoryParameters& Param = Factory->GetParameters(NodeType);
225   Если (Param.IsValid() && Param.IsExperimental())
227     Возвращает true
231 Возвращает false
```

<a id="sym-1270925"></a>

## UE::Dataflow::FNodeFactory::IsNodeDeprecated

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 234 · function

```
bool UE::Dataflow::FNodeFactory::IsNodeDeprecated(const UStruct * Struct)
```

AST · строки 234–241

```
236 Ветка препроцессора — #if WITH_EDITOR
237   Возвращает Struct->HasMetaData("Deprecated")
238   Ветка препроцессора — #else
239     Возвращает false
```

<a id="sym-1270926"></a>

## UE::Dataflow::FNodeFactory::IsNodeExperimental

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 243 · function

```
bool UE::Dataflow::FNodeFactory::IsNodeExperimental(const UStruct * Struct)
```

AST · строки 243–250

```
245 Ветка препроцессора — #if WITH_EDITOR
246   Возвращает Struct->HasMetaData("Experimental")
247   Ветка препроцессора — #else
248     Возвращает false
```

<a id="sym-1270927"></a>

## UE::Dataflow::FNodeFactory::GetParameters

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 252 · function

```
const FFactoryParameters & UE::Dataflow::FNodeFactory::GetParameters(FName InTypeName) const
```

Границы Ctags · строки 252–262

```
254 Объявляет — static FFactoryParameters EmptyFactoryParameters;
256 Если (ParametersMap.Contains(InTypeName))
258   Возвращает ParametersMap[InTypeName]
261 Возвращает EmptyFactoryParameters
```

<a id="sym-1270928"></a>

## UE::Dataflow::FNodeFactory::GetTypeNameNoVersion

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 264 · function

```
FName UE::Dataflow::FNodeFactory::GetTypeNameNoVersion(const FName & TypeName)
```

AST · строки 264–279

```
266 Объявляет — FName TypeNameNoVersion = TypeName;
268 Объявляет — FString String = TypeName.ToString();
269 Объявляет — int32 Index = String.Find("_v", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
270 Если (Index != INDEX_NONE)
272   Объявляет — FString NoVersionString = String.Mid(0, Index);
273   Записывает в TypeNameNoVersion значение FName(*NoVersionString)
275   Возвращает TypeNameNoVersion
278 Возвращает TypeNameNoVersion
```

<a id="sym-1270929"></a>

## UE::Dataflow::FNodeFactory::GetDisplayNameNoVersion

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 281 · function

```
FName UE::Dataflow::FNodeFactory::GetDisplayNameNoVersion(const FName & DisplayName)
```

AST · строки 281–296

```
283 Объявляет — FName DisplayNameNoVersion = DisplayName;
285 Объявляет — FString String = DisplayName.ToString();
286 Объявляет — int32 Index = String.Find("_v", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
287 Если (Index != INDEX_NONE)
289   Объявляет — FString NoVersionString = String.Mid(0, Index);
290   Записывает в DisplayNameNoVersion значение FName(*NoVersionString)
292   Возвращает DisplayNameNoVersion
295 Возвращает DisplayNameNoVersion
```

<a id="sym-1270930"></a>

## UE::Dataflow::FNodeFactory::GetToolTipFromStruct

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 298 · function

```
FString UE::Dataflow::FNodeFactory::GetToolTipFromStruct(UScriptStruct * InStruct,const FName & InTypeName,const FName & InDisplayName)
```

AST · строки 298–388

```
300 Объявляет — FString OutStr, InputsStr, OutputsStr;
301 Ветка препроцессора — #if WITH_EDITOR
302   Объявляет — FName NodeVersion = GetVersionFromTypeName(InTypeName);
303   Объявляет — bool bIsDeprecated = IsNodeDeprecated(InStruct);
304   Объявляет — bool bIsExperimental = IsNodeExperimental(InStruct);
306   Объявляет — FName NewDisplayName = GetDisplayNameNoVersion(InDisplayName);
308   Вызывает OutStr.Appendf(TEXT("%s (%s)\n"), *NewDisplayName.ToString(), *NodeVersion.ToString())
309   Если (bIsDeprecated)
311     Вызывает OutStr.Appendf(TEXT("Deprecated\n"))
313   Если (bIsExperimental)
315     Вызывает OutStr.Appendf(TEXT("Experimental\n"))
318   Объявляет — FText StructText = InStruct->GetToolTipText();
320   Вызывает OutStr.Appendf(TEXT("\n%s\n"), *StructText.ToString())
323   Цикл — for (const FField* ChildProperty = InStruct->ChildProperties; ChildProperty; ChildProperty = ChildProperty->Next)
325     Объявляет — FName PropertyName = ChildProperty->GetFName();
327     Если (ChildProperty->HasMetaData(TEXT("Tooltip")))
329       Объявляет — FString ToolTipStr = ChildProperty->GetToolTipText(true).ToString();
331       Если (ToolTipStr.Len() > 0)
333         Объявляет — TArray<FString> OutArr;
334         Вызывает ToolTipStr.ParseIntoArray(OutArr, TEXT(":\r\n"))
336         Если (OutArr.Num() == 0)
338           Выходит из ближайшего цикла или switch — break;
341         Объявляет — const FString& MainTooltipText = (OutArr.Num() > 1) ? OutArr[1] : OutArr[0];
343         Если (ChildProperty->HasMetaData(FDataflowNode::DataflowInput) && ChildProperty->HasMetaData(FDataflowNode::DataflowOutput) && ChildProperty->HasMetaData(FDataflowNode::DataflowPassthrough))
347           Если (ChildProperty->HasMetaData(FDataflowNode::DataflowIntrinsic))
349             Вызывает InputsStr.Appendf(TEXT("    %s [Intrinsic] - %s\n"), *PropertyName.ToString(), *MainTooltipText)
351           Иначе
353             Вызывает InputsStr.Appendf(TEXT("    %s - %s\n"), *PropertyName.ToString(), *MainTooltipText)
356           Вызывает OutputsStr.Appendf(TEXT("    %s [Passthrough] - %s\n"), *PropertyName.ToString(), *MainTooltipText)
358         Иначе
358           Если (ChildProperty->HasMetaData(FDataflowNode::DataflowInput))
360             Если (ChildProperty->HasMetaData(FDataflowNode::DataflowIntrinsic))
362               Вызывает InputsStr.Appendf(TEXT("    %s [Intrinsic] - %s\n"), *PropertyName.ToString(), *MainTooltipText)
364             Иначе
366               Вызывает InputsStr.Appendf(TEXT("    %s - %s\n"), *PropertyName.ToString(), *MainTooltipText)
369           Иначе
369             Если (ChildProperty->HasMetaData(FDataflowNode::DataflowOutput))
371               Вызывает OutputsStr.Appendf(TEXT("    %s - %s\n"), *PropertyName.ToString(), *MainTooltipText)
377   Если (InputsStr.Len() > 0)
379     Вызывает OutStr.Appendf(TEXT("\n Input(s) :\n % s"), *InputsStr)
382   Если (OutputsStr.Len() > 0)
384     Вызывает OutStr.Appendf(TEXT("\n Output(s):\n%s"), *OutputsStr)
387 Возвращает OutStr
```

<a id="sym-1270931"></a>

## UE::Dataflow::FNodeFactory::RegisteredParameters

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeFactory.cpp, строка 396 · function

```
TArray<FFactoryParameters> UE::Dataflow::FNodeFactory::RegisteredParameters() const
```

AST · строки 396–440

```
398 Объявляет — TArray<FFactoryParameters> RetVal;
400 Перебор — for (auto Elem : VersionMap)
403   Объявляет — TArray<FFactoryParameters> ParametersArray;
404   Перебор — for (const FName& VersionedTypeName : Elem.Value)
406     Объявляет — const FFactoryParameters& FactoryParameters = GetParameters(VersionedTypeName);
407     Если (!FactoryParameters.IsDeprecated())
409       Вызывает ParametersArray.Add(FactoryParameters)
413   Если (ParametersArray.Num() == 1)
419     Записывает в ParametersArray[0].DisplayName значение GetDisplayNameNoVersion(ParametersArray[0].DisplayName)
420     Вызывает RetVal.Add(ParametersArray[0])
422   Иначе
422     Если (ParametersArray.Num() > 1)
430       Перебор — for (FFactoryParameters& FactoryParameters : ParametersArray)
432         Объявляет — const FString NewDisplayName = GetDisplayNameNoVersion(FactoryParameters.DisplayName).ToString() + " (v" + FString::FromInt(GetNumVersionFromVersion(FactoryParameters.NodeVersion)) + ")";
433         Записывает в FactoryParameters.DisplayName значение FName(*NewDisplayName)
434         Вызывает RetVal.Add(FactoryParameters)
439 Возвращает RetVal
```

<a id="sym-1270932"></a>

## UE::Dataflow::FContextPerfData::Reset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 19 · function

```
void UE::Dataflow::FContextPerfData::Reset()
```

Передаёт управление DataPerOutput.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает DataPerOutput.Reset()
```

<a id="sym-1270933"></a>

## UE::Dataflow::FContextPerfData::Accumulate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 24 · function

```
void UE::Dataflow::FContextPerfData::Accumulate(const FDataflowConnection * Connection,uint64 TotalTime,uint64 ExternalTime)
```

AST · строки 24–34

```
26 Если (Connection)
28   Объявляет — FData& Data = DataPerOutput.FindOrAdd(Connection->GetGuid());
29   Записывает в Data.ExclusiveTimeMs значение FMath::Max(Data.ExclusiveTimeMs, (float)FPlatformTime::ToMilliseconds64(TotalTime - ExternalTime))
30   Записывает в Data.InclusiveTimeMs значение FMath::Max(Data.InclusiveTimeMs, (float)FPlatformTime::ToMilliseconds64(TotalTime))
31   Операция — Data.NumCalls++
32   Записывает в Data.LastTimestamp значение Connection->GetOwningNodeTimestamp()
```

<a id="sym-1270934"></a>

## UE::Dataflow::FContextPerfData::Append

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 36 · function

```
void UE::Dataflow::FContextPerfData::Append(const FContextPerfData & InPerfData)
```

AST · строки 36–47

```
38 Перебор — for (const TPair<FGuid, FData>& InEntry: InPerfData.DataPerOutput)
40   Объявляет — const FData& InData = InEntry.Value;
41   Объявляет — FData& Data = DataPerOutput.FindOrAdd(InEntry.Key);
42   Записывает в Data.ExclusiveTimeMs значение FMath::Max(Data.ExclusiveTimeMs, InData.ExclusiveTimeMs)
43   Записывает в Data.InclusiveTimeMs значение FMath::Max(Data.InclusiveTimeMs, InData.InclusiveTimeMs)
44   Записывает в Data.NumCalls значение FMath::Max(Data.NumCalls, InData.NumCalls)
45   Записывает в Data.LastTimestamp значение FMath::Max(Data.LastTimestamp, InData.LastTimestamp)
```

<a id="sym-1270935"></a>

## UE::Dataflow::FContextCallstack::Push

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 51 · function

```
void UE::Dataflow::FContextCallstack::Push(const FDataflowConnection * Connection)
```

AST · строки 51–60

```
53 Объявляет — FEntry Entry { .Connection = Connection, .StartTime = FPlatformTime::Cycles64(), .ExternalTime = 0, };
59 Вызывает Callstack.Push(Entry)
```

<a id="sym-1270936"></a>

## UE::Dataflow::FContextCallstack::Pop

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 62 · function

```
void UE::Dataflow::FContextCallstack::Pop(const FDataflowConnection * Connection,uint64 & OutTotalTime,uint64 & OutExternalTime)
```

AST · строки 62–79

```
64 Записывает в OutTotalTime значение 0
65 Если (ensure(!Callstack.IsEmpty()))
67   Объявляет — FEntry& Entry = Callstack.Top();
68   Записывает в OutTotalTime значение FPlatformTime::Cycles64() - Entry.StartTime
69   Записывает в OutExternalTime значение Entry.ExternalTime
71   Вызывает Callstack.Pop()
73   Если (Callstack.Num() > 0)
75     Объявляет — FEntry& PreviousEntry = Callstack.Top();
76     Обновляет PreviousEntry.ExternalTime операцией += с OutTotalTime
```

<a id="sym-1270937"></a>

## UE::Dataflow::FContextCallstack::Top

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 81 · function

```
const FDataflowConnection * UE::Dataflow::FContextCallstack::Top() const
```

AST · строки 81–88

```
83 Если (Callstack.IsEmpty())
85   Возвращает nullptr
87 Возвращает Callstack.Top().Connection
```

<a id="sym-1270938"></a>

## UE::Dataflow::FContextCallstack::Num

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 90 · function

```
int32 UE::Dataflow::FContextCallstack::Num() const
```

Возвращает результат Callstack.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Callstack.Num()
```

<a id="sym-1270939"></a>

## UE::Dataflow::FContextCallstack::operator []

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 95 · function

```
const FDataflowConnection * UE::Dataflow::FContextCallstack::operator [](int32 Index)
```

AST · строки 95–98

```
97 Возвращает Callstack[Index].Connection
```

<a id="sym-1270940"></a>

## UE::Dataflow::FContextCallstack::Contains

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 100 · function

```
bool UE::Dataflow::FContextCallstack::Contains(const FDataflowConnection * Connection) const
```

AST · строки 100–103

```
102 Возвращает (Callstack.FindByKey(Connection) != nullptr)
```

<a id="sym-1270941"></a>

## UE::Dataflow::FTimestamp::Current

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 106 · function

```
uint64 UE::Dataflow::FTimestamp::Current()
```

Возвращает результат FPlatformTime::Cycles64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FPlatformTime::Cycles64()
```

<a id="sym-1270942"></a>

## UE::Dataflow::FContext::SetDataFromStructView

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 110 · function

```
void UE::Dataflow::FContext::SetDataFromStructView(FContextCacheKey InKey,const FProperty * InProperty,const FConstStructView & StructView,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

AST · строки 110–114

```
112 Объявляет — TUniquePtr<FContextCacheElementBase> DataStoreEntry = MakeUnique<FContextCacheElementUStruct>(InNodeGuid, InProperty, StructView, InNodeHash, InTimestamp);
113 Вызывает SetDataImpl(InKey, MoveTemp(DataStoreEntry))
```

<a id="sym-1270943"></a>

## UE::Dataflow::FContext::SetDataFromStructArrayView

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 116 · function

```
void UE::Dataflow::FContext::SetDataFromStructArrayView(FContextCacheKey InKey,const FProperty * InProperty,const FConstStructArrayView & StructArrayView,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

AST · строки 116–120

```
118 Объявляет — TUniquePtr<FContextCacheElementBase> DataStoreEntry = MakeUnique<FContextCacheElementUStructArray>(InNodeGuid, InProperty, StructArrayView, InNodeHash, InTimestamp);
119 Вызывает SetDataImpl(InKey, MoveTemp(DataStoreEntry))
```

<a id="sym-1270944"></a>

## UE::Dataflow::FContext::SetDataReference

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 122 · function

```
void UE::Dataflow::FContext::SetDataReference(FContextCacheKey Key,const FProperty * Property,FContextCacheKey ReferenceKey,const FTimestamp & InTimestamp)
```

AST · строки 122–136

```
125 Если (const TUniquePtr<FContextCacheElementBase>* CacheElement = GetDataImpl(ReferenceKey))
127   Объявляет — TUniquePtr<FContextCacheElementBase> CacheReferenceElement = (*CacheElement)->CreateReference(ReferenceKey);
128   Вызывает CacheReferenceElement->SetTimestamp(InTimestamp)
130   Вызывает SetDataImpl(Key, MoveTemp(CacheReferenceElement))
132 Иначе
134   Вызывает ensure(false)
```

<a id="sym-1270945"></a>

## UE::Dataflow::FContext::SetNullData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 141 · function

```
void UE::Dataflow::FContext::SetNullData(FContextCacheKey InKey,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

AST · строки 141–145

```
143 Объявляет — TUniquePtr<FContextCacheElementNull> CacheNullElement = MakeUnique<FContextCacheElementNull>(InNodeGuid, InProperty, InNodeHash, InTimestamp);
144 Вызывает SetDataImpl(InKey, MoveTemp(CacheNullElement))
```

<a id="sym-1270946"></a>

## UE::Dataflow::FContext::GetUntypedData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 147 · function

```
const void * UE::Dataflow::FContext::GetUntypedData(FContextCacheKey Key,const FProperty * InProperty) const
```

AST · строки 147–154

```
149 Если (const TUniquePtr<FContextCacheElementBase>* Cache = GetDataImpl(Key))
151   Возвращает (*Cache)->GetUntypedData(*this, InProperty)
153 Возвращает nullptr
```

<a id="sym-1270947"></a>

## UE::Dataflow::FContext::HasData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 156 · function

```
bool UE::Dataflow::FContext::HasData(FContextCacheKey Key,FTimestamp InTimestamp) const
```

AST · строки 156–160

```
158 Объявляет — FContextCacheKey IntKey = (FContextCacheKey)Key;
159 Возвращает HasDataImpl(Key, InTimestamp)
```

<a id="sym-1270948"></a>

## UE::Dataflow::FContext::IsEmpty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 162 · function

```
bool UE::Dataflow::FContext::IsEmpty() const
```

Возвращает результат IsEmptyImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает IsEmptyImpl()
```

<a id="sym-1270949"></a>

## UE::Dataflow::FContext::Serialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 167 · function

```
void UE::Dataflow::FContext::Serialize(FArchive & Ar)
```

AST · строки 167–172

```
169 Объявляет — FTimestamp Timestamp = FTimestamp::Invalid;
170 Операция — Ar << Timestamp
171 Операция — Ar << DataStore
```

<a id="sym-1270950"></a>

## UE::Dataflow::FContext::FindCacheElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 174 · function

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::FContext::FindCacheElement(FContextCacheKey InKey) const
```

Возвращает результат GetDataImpl с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает GetDataImpl(InKey)
```

<a id="sym-1270951"></a>

## UE::Dataflow::FContext::HasCacheElement

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 179 · function

```
bool UE::Dataflow::FContext::HasCacheElement(FContextCacheKey InKey,FTimestamp InTimestamp) const
```

Возвращает результат HasDataImpl с аргументами InKey, InTimestamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает HasDataImpl(InKey, InTimestamp)
```

<a id="sym-1270952"></a>

## UE::Dataflow::FContext::SetThreaded

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 184 · function

```
void UE::Dataflow::FContext::SetThreaded(bool bValue)
```

AST · строки 184–197

```
186 Если (bValue != IsThreaded())
188   Если (bValue)
190     Записывает в DataLock значение MakeUnique<FCriticalSection>()
192   Иначе
194     Вызывает DataLock.Reset()
```

<a id="sym-1270953"></a>

## UE::Dataflow::FContext::IsAsyncEvaluating

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 199 · function

```
bool UE::Dataflow::FContext::IsAsyncEvaluating() const
```

AST · строки 199–202

```
201 Возвращает IsThreaded() && (AsyncEvaluator.GetNumRunningTasks() > 0)
```

<a id="sym-1270954"></a>

## UE::Dataflow::FContext::CancelAsyncEvaluation

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 204 · function

```
void UE::Dataflow::FContext::CancelAsyncEvaluation()
```

Передаёт управление AsyncEvaluator.Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает AsyncEvaluator.Cancel()
```

<a id="sym-1270955"></a>

## UE::Dataflow::FContext::GetAsyncEvaluationStats

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 209 · function

```
void UE::Dataflow::FContext::GetAsyncEvaluationStats(int32 & OutNumPendingTasks,int32 & OutNumRunningTasks,int32 & OutNumCompletedTasks) const
```

Передаёт управление AsyncEvaluator.GetStats с аргументами OutNumPendingTasks, OutNumRunningTasks, OutNumCompletedTasks. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает AsyncEvaluator.GetStats(OutNumPendingTasks, OutNumRunningTasks, OutNumCompletedTasks)
```

<a id="sym-1270956"></a>

## UE::Dataflow::FContext::GetKeys

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 214 · function

```
int32 UE::Dataflow::FContext::GetKeys(TSet<FContextCacheKey> & InKeys) const
```

AST · строки 214–218

```
216 Объявляет — FScopedOptionalLock Lock(DataLock.Get());
217 Возвращает DataStore.GetKeys(InKeys)
```

<a id="sym-1270957"></a>

## UE::Dataflow::FContext::SetDataImpl

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 220 · function

```
void UE::Dataflow::FContext::SetDataImpl(FContextCacheKey Key,TUniquePtr<FContextCacheElementBase> && DataStoreEntry)
```

AST · строки 220–224

```
222 Объявляет — FScopedOptionalLock Lock(DataLock.Get());
223 Вызывает DataStore.Emplace(Key, MoveTemp(DataStoreEntry))
```

<a id="sym-1270958"></a>

## UE::Dataflow::FContext::GetDataImpl

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 226 · function

```
const TUniquePtr<FContextCacheElementBase> * UE::Dataflow::FContext::GetDataImpl(FContextCacheKey Key) const
```

AST · строки 226–230

```
228 Объявляет — FScopedOptionalLock Lock(DataLock.Get());
229 Возвращает DataStore.Find(Key)
```

<a id="sym-1270959"></a>

## UE::Dataflow::FContext::HasDataImpl

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 232 · function

```
bool UE::Dataflow::FContext::HasDataImpl(FContextCacheKey Key,FTimestamp InTimestamp) const
```

AST · строки 232–236

```
234 Объявляет — FScopedOptionalLock Lock(DataLock.Get());
235 Возвращает DataStore.Contains(Key) && DataStore[Key]->GetTimestamp() >= InTimestamp
```

<a id="sym-1270960"></a>

## UE::Dataflow::FContext::IsEmptyImpl

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 238 · function

```
bool UE::Dataflow::FContext::IsEmptyImpl() const
```

AST · строки 238–242

```
240 Объявляет — FScopedOptionalLock Lock(DataLock.Get());
241 Возвращает DataStore.IsEmpty()
```

<a id="sym-1270961"></a>

## UE::Dataflow::FContext::ClearAllData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 244 · function

```
void UE::Dataflow::FContext::ClearAllData()
```

AST · строки 244–248

```
246 Объявляет — FScopedOptionalLock Lock(DataLock.Get());
247 Вызывает DataStore.Reset()
```

<a id="sym-1270962"></a>

## UE::Dataflow::FContext::GetTimestamp

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 250 · function

```
FTimestamp UE::Dataflow::FContext::GetTimestamp(FContextCacheKey Key) const
```

AST · строки 250–257

```
252 Если (const TUniquePtr<FContextCacheElementBase>* const Cache = const_cast<FContext*>(this)->GetDataImpl(Key))
254   Возвращает (*Cache)->GetTimestamp()
256 Возвращает FTimestamp::Invalid
```

<a id="sym-1270963"></a>

## UE::Dataflow::FContext::GetPerfData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 259 · function

```
const FContextPerfData & UE::Dataflow::FContext::GetPerfData() const
```

Границы Ctags · строки 259–267

```
261 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
262   Возвращает PerfData
263   Ветка препроцессора — #else
264     Объявляет — static const FContextPerfData Default;
265     Возвращает Default
```

<a id="sym-1270964"></a>

## UE::Dataflow::FContext::GetPerfDataForNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 269 · function

```
FContextPerfData::FData UE::Dataflow::FContext::GetPerfDataForNode(const FDataflowNode & Node) const
```

AST · строки 269–288

```
271 Объявляет — FContextPerfData::FData NodeData;
272 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
273   Перебор — for (FDataflowOutput* Output : Node.GetOutputs())
275     Если (Output)
277       Если (const FContextPerfData::FData* OutputData = PerfData.DataPerOutput.Find(Output->GetGuid()))
279         Обновляет NodeData.ExclusiveTimeMs операцией += с OutputData->ExclusiveTimeMs
280         Обновляет NodeData.InclusiveTimeMs операцией += с OutputData->InclusiveTimeMs
281         Записывает в NodeData.NumCalls значение FMath::Max(NodeData.NumCalls, OutputData->NumCalls)
286 Записывает в NodeData.LastTimestamp значение Node.GetTimestamp()
287 Возвращает NodeData
```

<a id="sym-1270965"></a>

## UE::Dataflow::FContext::ResetPerfDataForNode

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 290 · function

```
void UE::Dataflow::FContext::ResetPerfDataForNode(const FDataflowNode & Node)
```

AST · строки 290–307

```
292 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
293   Перебор — for (FDataflowOutput* Output : Node.GetOutputs())
295     Если (Output)
297       Если (const FContextPerfData::FData* OutputData = PerfData.DataPerOutput.Find(Output->GetGuid()))
299         Если (Node.GetTimestamp().Value > OutputData->LastTimestamp.Value)
301           Вызывает PerfData.DataPerOutput.Remove(Output->GetGuid())
```

<a id="sym-1270966"></a>

## UE::Dataflow::FContext::AddExternalPerfData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 309 · function

```
void UE::Dataflow::FContext::AddExternalPerfData(const FContextPerfData & InPerfData)
```

AST · строки 309–314

```
311 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
312   Вызывает PerfData.Append(InPerfData)
```

<a id="sym-1270967"></a>

## UE::Dataflow::FContext::ClearAllPerfData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 316 · function

```
void UE::Dataflow::FContext::ClearAllPerfData()
```

AST · строки 316–321

```
318 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
319   Вызывает PerfData.Reset()
```

<a id="sym-1270968"></a>

## UE::Dataflow::FContext::EnablePerfData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 323 · function

```
void UE::Dataflow::FContext::EnablePerfData(bool bEnable)
```

AST · строки 323–328

```
325 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
326   Записывает в PerfData.bEnabled значение bEnable
```

<a id="sym-1270969"></a>

## UE::Dataflow::FContext::IsPerfDataEnabled

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 330 · function

```
bool UE::Dataflow::FContext::IsPerfDataEnabled() const
```

AST · строки 330–337

```
332 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
333   Возвращает PerfData.bEnabled
334   Ветка препроцессора — #else
335     Возвращает false
```

<a id="sym-1270970"></a>

## UE::Dataflow::FContext::PushToCallstack

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 340 · function

```
void UE::Dataflow::FContext::PushToCallstack(const FDataflowConnection * Connection)
```

AST · строки 340–345

```
342 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
343   Вызывает Callstack.Push(Connection)
```

<a id="sym-1270971"></a>

## UE::Dataflow::FContext::PopFromCallstack

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 347 · function

```
void UE::Dataflow::FContext::PopFromCallstack(const FDataflowConnection * Connection)
```

AST · строки 347–356

```
349 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
350   Вызывает ensure(Connection == Callstack.Top())
351   Объявляет — uint64 TotalTime = 0;
352   Объявляет — uint64 ExternalTime = 0;
353   Вызывает Callstack.Pop(Connection, TotalTime, ExternalTime)
354   Вызывает PerfData.Accumulate(Connection, TotalTime, ExternalTime)
```

<a id="sym-1270972"></a>

## UE::Dataflow::FContext::IsInCallstack

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 358 · function

```
bool UE::Dataflow::FContext::IsInCallstack(const FDataflowConnection * Connection) const
```

AST · строки 358–365

```
360 Ветка препроцессора — #if DATAFLOW_EDITOR_EVALUATION
361   Возвращает Callstack.Contains(Connection)
362   Ветка препроцессора — #else
363     Возвращает false
```

<a id="sym-1270973"></a>

## UE::Dataflow::FContext::IsCacheEntryAfterTimestamp

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 367 · function

```
bool UE::Dataflow::FContext::IsCacheEntryAfterTimestamp(FContextCacheKey InKey,const FTimestamp InTimestamp) const
```

AST · строки 367–384

```
369 Если (HasData(InKey))
371   Если (const TUniquePtr<FContextCacheElementBase>* const CacheEntry = GetDataImpl(InKey))
373     Если (*CacheEntry)
375       Если ((*CacheEntry)->GetTimestamp() >= InTimestamp)
377         Возвращает true
383 Возвращает false
```

<a id="sym-1270974"></a>

## UE::Dataflow::FContext::Info

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 386 · function

```
void UE::Dataflow::FContext::Info(const FText & InInfo,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

Передаёт управление BroadCastLog с аргументами EMessageSeverity::Info, InInfo, InNode, InOutput. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает BroadCastLog(EMessageSeverity::Info, InInfo, InNode, InOutput)
```

<a id="sym-1270975"></a>

## UE::Dataflow::FContext::Info

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 391 · function

```
void UE::Dataflow::FContext::Info(const FString & InInfo,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

AST · строки 391–395

```
393 Объявляет — FText Message = FText::FromString(InInfo);
394 Вызывает Info(Message, InNode, InOutput)
```

<a id="sym-1270976"></a>

## UE::Dataflow::FContext::Warning

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 397 · function

```
void UE::Dataflow::FContext::Warning(const FText & InWarning,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

Передаёт управление BroadCastLog с аргументами EMessageSeverity::Warning, InWarning, InNode, InOutput. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает BroadCastLog(EMessageSeverity::Warning, InWarning, InNode, InOutput)
```

<a id="sym-1270977"></a>

## UE::Dataflow::FContext::Warning

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 402 · function

```
void UE::Dataflow::FContext::Warning(const FString & InWarning,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

AST · строки 402–406

```
404 Объявляет — FText Message = FText::FromString(InWarning);
405 Вызывает Warning(Message, InNode, InOutput)
```

<a id="sym-1270978"></a>

## UE::Dataflow::FContext::Error

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 408 · function

```
void UE::Dataflow::FContext::Error(const FText & InError,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

Передаёт управление BroadCastLog с аргументами EMessageSeverity::Error, InError, InNode, InOutput. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает BroadCastLog(EMessageSeverity::Error, InError, InNode, InOutput)
```

<a id="sym-1270979"></a>

## UE::Dataflow::FContext::Error

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 413 · function

```
void UE::Dataflow::FContext::Error(const FString & InError,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

AST · строки 413–417

```
415 Объявляет — FText Message = FText::FromString(InError);
416 Вызывает Error(Message, InNode, InOutput)
```

<a id="sym-1270980"></a>

## UE::Dataflow::FContext::BroadCastLog

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 419 · function

```
void UE::Dataflow::FContext::BroadCastLog(EMessageSeverity::Type Severity,const FText & InMessage,const FDataflowNode * InNode,const FDataflowOutput * InOutput)
```

AST · строки 419–450

```
421 Объявляет — FLogMessage LogMessage { .Severity = Severity, .Node = InNode ? InNode->AsWeak() : TWeakPtr<const FDataflowNode>{}, .OutputGuid = (InOutput) ? InOutput->GetGuid() : FGuid(), .Text = InMessage, };
429 Объявляет — auto BroadCastLogOnGameThread = [WeakDelegates = Delegates.ToWeakPtr(), Message = MoveTemp(LogMessage)]() { check(IsInGameThread()); if (TSharedPtr<FDelegates> Delegates = WeakDelegates.Pin()) { if (Delegates->OnContextLog.IsBound()) { Delegates->OnContextLog.Broadcast(Message); } } };
442 Если (IsInGameThread())
444   Вызывает BroadCastLogOnGameThread()
446 Иначе
448   Вызывает Async(EAsyncExecution::TaskGraphMainThread, MoveTemp(BroadCastLogOnGameThread))
```

<a id="sym-1270981"></a>

## UE::Dataflow::FContext::BroadCastLog::__anoncd985e390102

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 431 · function

```
UE::Dataflow::FContext::BroadCastLog::__anoncd985e390102()
```

Лямбда AST · строки 431–440

```
430 Захват лямбды — [WeakDelegates = Delegates.ToWeakPtr(), Message = MoveTemp(LogMessage)]
432 Вызывает check(IsInGameThread())
433 Если (TSharedPtr<FDelegates> Delegates = WeakDelegates.Pin())
435   Если (Delegates->OnContextLog.IsBound())
437     Вызывает Delegates->OnContextLog.Broadcast(Message)
```

<a id="sym-1270982"></a>

## UE::Dataflow::FContextScopedCallstack::FContextScopedCallstack

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 452 · function

```
UE::Dataflow::FContextScopedCallstack::FContextScopedCallstack(FContext & InContext,const FDataflowConnection * InConnection)
```

AST · строки 452–459

```
453 Инициализирует — : Context(InContext) , Connection(InConnection)
456 Записывает в bLoopDetected значение Context.IsInCallstack(Connection)
457 Вызывает Context.ResetPerfDataForNode(*Connection->GetOwningNode())
458 Вызывает Context.PushToCallstack(Connection)
```

<a id="sym-1270983"></a>

## UE::Dataflow::FContextScopedCallstack::~FContextScopedCallstack

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 461 · function

```
UE::Dataflow::FContextScopedCallstack::~FContextScopedCallstack()
```

Передаёт управление Context.PopFromCallstack с аргументами Connection. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает Context.PopFromCallstack(Connection)
```

<a id="sym-1270984"></a>

## UE::Dataflow::FContext::FContext

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 466 · function

```
UE::Dataflow::FContext::FContext()
```

AST · строки 466–469

```
467 Инициализирует — : AsyncEvaluator(*this) , Delegates(MakeShared<FDelegates>())
469 Пустое тело функции.
```

<a id="sym-1270985"></a>

## UE::Dataflow::FContext::GetArraySizeFromData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 472 · function

```
int32 UE::Dataflow::FContext::GetArraySizeFromData(const FContextCacheKey InKey) const
```

AST · строки 472–481

```
475 Объявляет — const TUniquePtr<UE::Dataflow::FContextCacheElementBase>* CacheEntryPr = GetDataImpl(InKey);
476 Если (CacheEntryPr && CacheEntryPr->IsValid())
478   Возвращает (*CacheEntryPr)->GetNumArrayElements(*this)
480 Возвращает 0
```

<a id="sym-1270986"></a>

## UE::Dataflow::FContext::SetArrayElementFromData

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 484 · function

```
void UE::Dataflow::FContext::SetArrayElementFromData(const FContextCacheKey InArrayKey,int32 Index,const FContextCacheKey InElementKey,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp)
```

AST · строки 484–499

```
487 Объявляет — const TUniquePtr<UE::Dataflow::FContextCacheElementBase>* CacheEntryPr = GetDataImpl(InArrayKey);
488 Если (CacheEntryPr && CacheEntryPr->IsValid())
490   Объявляет — TUniquePtr<UE::Dataflow::FContextCacheElementBase> ArrayElementCacheEntry = (*CacheEntryPr)->CreateFromArrayElement(*this, Index, InProperty, InNodeGuid, InNodeHash, InTimestamp);
491   Если (ArrayElementCacheEntry.IsValid())
493     Вызывает SetDataImpl(InElementKey, MoveTemp(ArrayElementCacheEntry))
494     Завершает вызов без значения
498 Вызывает SetNullData(InElementKey, InProperty, InNodeGuid, InNodeHash, InTimestamp)
```

<a id="sym-1270987"></a>

## UE::Dataflow::FContext::CopyDataToAnotherContext

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 501 · function

```
bool UE::Dataflow::FContext::CopyDataToAnotherContext(const FContextCacheKey InSourceKey,FContext & TargetContext,const FContextCacheKey InTargetKey,const FProperty * InProperty,const FGuid & InNodeGuid,uint32 InNodeHash,const FTimestamp & InTimestamp) const
```

AST · строки 501–515

```
503 Объявляет — const TUniquePtr<UE::Dataflow::FContextCacheElementBase>* CacheEntryToClone = GetDataImpl(InSourceKey);
504 Если (CacheEntryToClone && CacheEntryToClone->IsValid())
506   Объявляет — TUniquePtr<UE::Dataflow::FContextCacheElementBase> ClonedCacheEntry = (*CacheEntryToClone)->Clone(*this);
507   Если (ClonedCacheEntry)
509     Вызывает ClonedCacheEntry->UpdatePropertyAndNodeData(InProperty, InNodeGuid, InNodeHash, InTimestamp)
510     Вызывает TargetContext.SetDataImpl(InTargetKey, MoveTemp(ClonedCacheEntry))
512   Возвращает true
514 Возвращает false
```

<a id="sym-1270988"></a>

## UE::Dataflow::FContext::BeginContextEvaluation

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 517 · function

```
void UE::Dataflow::FContext::BeginContextEvaluation(const FDataflowNode * Node,const FDataflowOutput * Output)
```

AST · строки 517–559

```
519 Если (Output)
521   Вызывает Evaluate(*Output)
523 Иначе
523   Если (Node)
525     Если (Node->NumOutputs())
527       Перебор — for (const FDataflowOutput* const NodeOutput : Node->GetOutputs())
529         Вызывает Evaluate(*NodeOutput)
535     Иначе
535       Если (Node->IsActive() && !Node->IsFrozen())
541         Если (!IsThreaded() && OnNodeBeginEvaluateMulticast.IsBound())
543           Вызывает OnNodeBeginEvaluateMulticast.Broadcast(Node, Output)
546         Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FDataflowNode::Evaluate(): Node [%ls], Output [nullptr], NodeTimestamp [%llu]", *Node->GetName().ToString(), Node->GetTimestamp().Value)
547         Вызывает Node->Evaluate(*this, nullptr)
549         Если (!IsThreaded() && OnNodeFinishEvaluateMulticast.IsBound())
551           Вызывает OnNodeFinishEvaluateMulticast.Broadcast(Node, Output)
555   Иначе
557     Вызывает ensureMsgf(false, TEXT("Invalid arguments, either Node or Output needs to be non null."))
```

<a id="sym-1270989"></a>

## UE::Dataflow::FContext::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 561 · function

```
void UE::Dataflow::FContext::Evaluate(const FDataflowNode * Node,const FDataflowOutput * Output,FOnPostEvaluationFunction PostEvaluationFunction)
```

AST · строки 561–582

```
563 Если (IsThreaded())
565   Если (Output)
567     Вызывает AsyncEvaluator.ScheduleOutputEvaluation(*Output, PostEvaluationFunction)
569   Иначе
569     Если (Node)
571       Вызывает AsyncEvaluator.ScheduleNodeEvaluation(*Node, PostEvaluationFunction)
574 Иначе
576   Вызывает Evaluate(Node, Output)
577   Если (PostEvaluationFunction.IsSet())
579     Вызывает PostEvaluationFunction(*this)
```

<a id="sym-1270990"></a>

## UE::Dataflow::FContext::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 584 · function

```
void UE::Dataflow::FContext::Evaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

AST · строки 584–599

```
586 Вызывает ensureMsgf(!IsThreaded(), TEXT( "WARNING: Trying to use no - asynchronous evaluation method in a threaded context " "The node outputs will not be up to date when returning from this method" "Please use the EValuation method that takes a PostEvaluation function" ))
591 Если (IsThreaded())
593   Вызывает Evaluate(Node, Output, {})
595 Иначе
597   Вызывает BeginContextEvaluation(Node, Output)
```

<a id="sym-1270991"></a>

## UE::Dataflow::FContext::Evaluate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 601 · function

```
bool UE::Dataflow::FContext::Evaluate(const FDataflowOutput & Connection)
```

AST · строки 601–634

```
603 Если (IsThreaded())
605   Если (!Connection.HasCachedValue(*this))
607     Вызывает Connection.SetNullValue(*this)
609   Возвращает true
611 Иначе
613   Если (OnNodeBeginEvaluateMulticast.IsBound())
615     Вызывает OnNodeBeginEvaluateMulticast.Broadcast(Connection.GetOwningNode(), &Connection)
618   Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FContext::Evaluate(): Node [%ls], Output [%ls]", *Connection.GetOwningNode()->GetName().ToString(), *Connection.GetName().ToString())
619   Объявляет — bool RetValue = false;
621   Объявляет — FScopedOptionalLock Lock(IsThreaded() ? Connection.OutputLock.Get() : nullptr);
622   Записывает в RetValue значение Connection.EvaluateImpl(*this)
624   Если (OnNodeFinishEvaluateMulticast.IsBound())
626     Вызывает OnNodeFinishEvaluateMulticast.Broadcast(Connection.GetOwningNode(), &Connection)
632   Возвращает RetValue
```

<a id="sym-1270992"></a>

## UE::Dataflow::FContext::AddAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 636 · function

```
UObject * UE::Dataflow::FContext::AddAsset(const FString & AssetPath,const UClass * AssetClass)
```

Возвращает результат AssetStore.AddAsset с аргументами AssetPath, AssetClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает AssetStore.AddAsset(AssetPath, AssetClass)
```

<a id="sym-1270993"></a>

## UE::Dataflow::FContext::CommitAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 641 · function

```
UObject * UE::Dataflow::FContext::CommitAsset(const FString & AssetPath)
```

Возвращает результат AssetStore.CommitAsset с аргументами AssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает AssetStore.CommitAsset(AssetPath)
```

<a id="sym-1270994"></a>

## UE::Dataflow::FContext::ClearAssets

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 646 · function

```
void UE::Dataflow::FContext::ClearAssets()
```

Передаёт управление AssetStore.ClearAssets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 646–649

```
648 Вызывает AssetStore.ClearAssets()
```

<a id="sym-1270995"></a>

## UE::Dataflow::FContextCache::Serialize

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowNodeParameters.cpp, строка 651 · function

```
void UE::Dataflow::FContextCache::Serialize(FArchive & Ar)
```

AST · строки 651–725

```
653 Если (Ar.IsSaving())
656   Объявляет — const int64 NumElementsSavedPosition = Ar.Tell();
657   Объявляет — int64 NumElementsWritten = 0;
658   Операция — Ar << NumElementsWritten
660   Перебор — for (TPair<FContextCacheKey, TUniquePtr<FContextCacheElementBase>>& Elem : Pairs)
665     Если (Elem.Value && Elem.Value->Property && Elem.Value->Type == FContextCacheElementBase::EType::CacheElementTyped)
667       Объявляет — FProperty* Property = (FProperty*)Elem.Value->Property;
668       Объявляет — FName TypeName = FDataflowConnection::GetTypeNameFromProperty(Property);
669       Объявляет — FGuid NodeGuid = Elem.Value->NodeGuid;
670       Объявляет — uint32 NodeHash = Elem.Value->NodeHash;
672       Если (FContextCachingFactory::GetInstance()->Contains(TypeName))
674         Операция — Ar << TypeName << Elem.Key << NodeGuid << NodeHash << Elem.Value->Timestamp
676         Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_WRITE_BEGIN()
680         Вызывает DATAFLOW_OPTIONAL_BLOCK_WRITE_END()
682         Операция — NumElementsWritten++
688   Если (NumElementsWritten)
690     Объявляет — const int64 FinalPosition = Ar.Tell();
691     Вызывает Ar.Seek(NumElementsSavedPosition)
692     Операция — Ar << NumElementsWritten
693     Вызывает Ar.Seek(FinalPosition)
696 Иначе
696   Если (Ar.IsLoading())
698     Объявляет — int64 NumElementsWritten = 0;
699     Операция — Ar << NumElementsWritten
700     Цикл — for (int i = NumElementsWritten; i > 0; i--)
702       Объявляет — FName TypeName;
703       Объявляет — FGuid NodeGuid;
704       Объявляет — uint32 NodeHash;
705       Объявляет — FContextCacheKey InKey;
706       Объявляет — FTimestamp Timestamp = FTimestamp::Invalid;
708       Операция — Ar << TypeName << InKey << NodeGuid << NodeHash << Timestamp
710       Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_READ_BEGIN(FContextCachingFactory::GetInstance()->Contains(TypeName))
719       Вложенное определение — DATAFLOW_OPTIONAL_BLOCK_READ_ELSE()
722       Вызывает DATAFLOW_OPTIONAL_BLOCK_READ_END()
```

<a id="sym-1270996"></a>

## FindOverrideMapProperty

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowOverrideNode.cpp, строка 12 · function

```
const T FindOverrideMapProperty(const UObject * Owner,FName PropertyName,FName ArrayKey,const T & Default=T ())
```

AST · строки 12–29

```
14 Если (Owner && Owner->GetClass())
16   Если (FMapProperty* MapProperty = FindFProperty<FMapProperty>(Owner->GetClass(), PropertyName))
18     Если (const TMap<FString, FString>* ContainerData = MapProperty->ContainerPtrToValuePtr<TMap<FString, FString>>(Owner))
20       Объявляет — const FString Key = ArrayKey.ToString();
21       Если (ContainerData->Contains(Key))
23         Возвращает (FString)(*(ContainerData->Find(Key)))
28 Возвращает Default
```

<a id="sym-1270997"></a>

## FDataflowOverrideNode::ShouldInvalidate

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowOverrideNode.cpp, строка 31 · function

```
bool FDataflowOverrideNode::ShouldInvalidate(FName InKey) const
```

AST · строки 31–39

```
33 Если (IsConnected<FName>(&Key))
35   Возвращает true
38 Возвращает InKey == Key
```

<a id="sym-1270998"></a>

## FDataflowOverrideNode::GetDefaultValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowOverrideNode.cpp, строка 42 · function

```
int32 FDataflowOverrideNode::GetDefaultValue(UE::Dataflow::FContext & Context) const
```

AST · строки 42–53

```
44 Объявляет — const FString DefaultValue = GetValue<FString>(Context, &Default, Default);
45 Объявляет — int32 DefaultIntValue = 0;
47 Если (!DefaultValue.IsEmpty() && DefaultValue.IsNumeric())
49   Записывает в DefaultIntValue значение FCString::Atoi(*DefaultValue)
52 Возвращает DefaultIntValue
```

<a id="sym-1270999"></a>

## FDataflowOverrideNode::GetDefaultValue

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowOverrideNode.cpp, строка 56 · function

```
float FDataflowOverrideNode::GetDefaultValue(UE::Dataflow::FContext & Context) const
```

AST · строки 56–67

```
58 Объявляет — const FString DefaultValue = GetValue<FString>(Context, &Default, Default);
59 Объявляет — float DefaultFloatValue = 0.f;
61 Если (!DefaultValue.IsEmpty() && DefaultValue.IsNumeric())
63   Записывает в DefaultFloatValue значение FCString::Atof(*DefaultValue)
66 Возвращает DefaultFloatValue
```

<a id="sym-1271000"></a>

## FDataflowOverrideNode::GetValueFromAsset

Source/Runtime/Dataflow/Core/Private/Dataflow/DataflowOverrideNode.cpp, строка 69 · function

```
FString FDataflowOverrideNode::GetValueFromAsset(UE::Dataflow::FContext & Context,const UObject * InOwner) const
```

AST · строки 69–83

```
71 Объявляет — FName InKey = GetValue<FName>(Context, &Key, Key);
72 Объявляет — FString EmptyString;
74 Если (InOwner)
76   Если (!InKey.IsNone() && InKey.IsValid() && InKey.ToString().Len() > 0)
78     Возвращает FindOverrideMapProperty<FString>(InOwner, FName("Overrides"), InKey, EmptyString)
82 Возвращает EmptyString
```

