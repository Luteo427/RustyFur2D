# Записи 1526001–1527000

[По модулям](README.md) · [Предыдущий том](symbols-1526.md) · [Следующий том](symbols-1528.md)

<a id="sym-1526001"></a>

## DispatchComputeShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2746 · prototype

```
void DispatchComputeShader(FRHIComputeCommandList & RHICmdList,FShader * Shader,uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521517)

Комментарий исходника

```
Helper function to dispatch a compute shader while checking that parameters have been set correctly.
```

<a id="sym-1526002"></a>

## DispatchIndirectComputeShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2754 · prototype

```
void DispatchIndirectComputeShader(FRHIComputeCommandList & RHICmdList,FShader * Shader,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521518)

Комментарий исходника

```
Helper function to dispatch a compute shader indirectly while checking that parameters have been set correctly.
```

<a id="sym-1526003"></a>

## DispatchComputeShader

Source/Runtime/RenderCore/Public/Shader.h, строка 2760 · function

```
void DispatchComputeShader(FRHIComputeCommandList & RHICmdList,const TShaderRef<FShader> & Shader,uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 2760–2768

```
2767 Вызывает DispatchComputeShader(RHICmdList, Shader.GetShader(), ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
```

<a id="sym-1526004"></a>

## IsUsingEmulatedUniformBuffers

Source/Runtime/RenderCore/Public/Shader.h, строка 2771 · prototype

```
bool IsUsingEmulatedUniformBuffers(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521520)

Комментарий исходника

```
Returns whether the platform is using emulated uniform buffers
```

<a id="sym-1526005"></a>

## IsDxcEnabledForPlatform

Source/Runtime/RenderCore/Public/Shader.h, строка 2774 · prototype

```
bool IsDxcEnabledForPlatform(EShaderPlatform Platform,bool bHlslVersion2021=false)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521519)

Комментарий исходника

```
Returns whether DirectXShaderCompiler (DXC) is enabled for the specified shader platform. See console variables "r.OpenGL.ForceDXC", "r.D3D.ForceDXC".
```

<a id="sym-1526006"></a>

## ShaderMapAppendKeyString

Source/Runtime/RenderCore/Public/Shader.h, строка 2777 · prototype

```
void ShaderMapAppendKeyString(EShaderPlatform Platform,FString & KeyString)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521521)

Комментарий исходника

```
Appends to KeyString for all shaders.
```

<a id="sym-1526007"></a>

## ShaderMapAppendKey

Source/Runtime/RenderCore/Public/Shader.h, строка 2778 · prototype

```
void ShaderMapAppendKey(EShaderPlatform Platform,FShaderKeyGenerator & KeyGen)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521522)

<a id="sym-1526008"></a>

## FDispatchShaderBundleCS::FDispatchShaderBundleCS

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 19 · prototype

```
FDispatchShaderBundleCS::FDispatchShaderBundleCS()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526009"></a>

## FDispatchShaderBundleCS::FDispatchShaderBundleCS

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 20 · function

```
FDispatchShaderBundleCS::FDispatchShaderBundleCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 20–26

```
21 Инициализирует — : FGlobalShader(Initializer)
23 Вызывает RecordArgBufferParam.Bind(Initializer.ParameterMap, TEXT("RecordArgBuffer"), SPF_Optional)
24 Вызывает RecordDataBufferParam.Bind(Initializer.ParameterMap, TEXT("RecordDataBuffer"), SPF_Optional)
25 Вызывает RWExecutionBufferParam.Bind(Initializer.ParameterMap, TEXT("RWExecutionBuffer"), SPF_Optional)
```

<a id="sym-1526010"></a>

## FDispatchShaderBundleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 30 · prototype

```
FDispatchShaderBundleCS::LAYOUT_FIELD(FShaderResourceParameter,RecordArgBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526011"></a>

## FDispatchShaderBundleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 31 · prototype

```
FDispatchShaderBundleCS::LAYOUT_FIELD(FShaderResourceParameter,RecordDataBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526012"></a>

## FDispatchShaderBundleCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 32 · prototype

```
FDispatchShaderBundleCS::LAYOUT_FIELD(FShaderResourceParameter,RWExecutionBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526013"></a>

## FDispatchShaderBundleCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 34 · prototype

```
bool FDispatchShaderBundleCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521527)

<a id="sym-1526014"></a>

## FDispatchShaderBundleCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 35 · prototype

```
void FDispatchShaderBundleCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521528)

<a id="sym-1526015"></a>

## FDispatchShaderBundleWorkGraph::FDispatchShaderBundleWorkGraph

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 44 · prototype

```
FDispatchShaderBundleWorkGraph::FDispatchShaderBundleWorkGraph()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526016"></a>

## FDispatchShaderBundleWorkGraph::FDispatchShaderBundleWorkGraph

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 45 · function

```
FDispatchShaderBundleWorkGraph::FDispatchShaderBundleWorkGraph(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 45–49

```
46 Инициализирует — : FGlobalShader(Initializer)
48 Вызывает RecordArgBufferParam.Bind(Initializer.ParameterMap, TEXT("RecordArgBuffer"), SPF_Optional)
```

<a id="sym-1526017"></a>

## FDispatchShaderBundleWorkGraph::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 53 · prototype

```
FDispatchShaderBundleWorkGraph::LAYOUT_FIELD(FShaderResourceParameter,RecordArgBufferParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526018"></a>

## FDispatchShaderBundleWorkGraph::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 55 · prototype

```
bool FDispatchShaderBundleWorkGraph::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521529)

<a id="sym-1526019"></a>

## FDispatchShaderBundleWorkGraph::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 56 · prototype

```
void FDispatchShaderBundleWorkGraph::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521530)

<a id="sym-1526020"></a>

## FDispatchShaderBundleWorkGraph::GetMaxShaderBundleSize

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 58 · prototype

```
int32 FDispatchShaderBundleWorkGraph::GetMaxShaderBundleSize()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521531)

<a id="sym-1526021"></a>

## FDispatchShaderBundleWorkGraph::MakeInputRecord

Source/Runtime/RenderCore/Public/ShaderBundles.h, строка 67 · prototype

```
FEntryNodeRecord FDispatchShaderBundleWorkGraph::MakeInputRecord(uint32 RecordCount,uint32 ArgOffset,uint32 ArgStride,uint32 ArgsBindlessHandle)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521532)

<a id="sym-1526022"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 55 · function

```
FArchive & operator <<(FArchive & Ar,FShaderMapEntry & Ref)
```

Границы Ctags · строки 55–58

```
57 Возвращает Ar << Ref.ShaderIndicesOffset << Ref.NumShaders << Ref.FirstPreloadIndex << Ref.NumPreloadEntries
```

<a id="sym-1526023"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 61 · function

```
FArchive & operator <<(FArchive & Ar,FFileCachePreloadEntry & Ref)
```

Границы Ctags · строки 61–64

```
63 Возвращает Ar << Ref.Offset << Ref.Size
```

<a id="sym-1526024"></a>

## FShaderCodeEntry::GetFrequency

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 93 · function

```
EShaderFrequency FShaderCodeEntry::GetFrequency() const
```

AST · строки 93–96

```
95 Возвращает (EShaderFrequency)(TagAndFrequency & FrequencyPayloadMask)
```

<a id="sym-1526025"></a>

## FShaderCodeEntry::SetFrequency

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 98 · function

```
void FShaderCodeEntry::SetFrequency(EShaderFrequency Frequency)
```

AST · строки 98–102

```
100 Вызывает check(Frequency <= FrequencyPayloadMask)
101 Записывает в TagAndFrequency значение (TagAndFrequency & HasLibraryIndexTag) | Frequency
```

<a id="sym-1526026"></a>

## FShaderCodeEntry::GetUncompressedSize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 104 · function

```
uint32 FShaderCodeEntry::GetUncompressedSize() const
```

AST · строки 104–107

```
106 Возвращает IsPartOfLibrary() ? Size : Payload.UncompressedSize
```

<a id="sym-1526027"></a>

## FShaderCodeEntry::SetUncompressedSize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 109 · function

```
void FShaderCodeEntry::SetUncompressedSize(uint32 InUncompressedSize)
```

AST · строки 109–113

```
111 Вызывает check(!IsPartOfLibrary())
112 Записывает в Payload.UncompressedSize значение InUncompressedSize
```

<a id="sym-1526028"></a>

## FShaderCodeEntry::GetLibraryIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 115 · function

```
int32 FShaderCodeEntry::GetLibraryIndex() const
```

AST · строки 115–118

```
117 Возвращает IsPartOfLibrary() ? Payload.LibraryIndex : INDEX_NONE
```

<a id="sym-1526029"></a>

## FShaderCodeEntry::SetLibraryIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 120 · function

```
void FShaderCodeEntry::SetLibraryIndex(int32 Index)
```

AST · строки 120–125

```
122 Вызывает check(Index >= 0)
123 Записывает в Payload.LibraryIndex значение Index
124 Обновляет TagAndFrequency операцией |= с HasLibraryIndexTag
```

<a id="sym-1526030"></a>

## FShaderCodeEntry::IsCompressed

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 127 · function

```
bool FShaderCodeEntry::IsCompressed() const
```

AST · строки 127–130

```
129 Возвращает !IsPartOfLibrary() && Size != GetUncompressedSize()
```

<a id="sym-1526031"></a>

## FShaderCodeEntry::IsPartOfLibrary

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 132 · function

```
bool FShaderCodeEntry::IsPartOfLibrary() const
```

AST · строки 132–135

```
134 Возвращает (TagAndFrequency & HasLibraryIndexTag) != 0
```

<a id="sym-1526032"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 137 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeEntry & Ref)
```

Границы Ctags · строки 137–140

```
139 Возвращает Ar << Ref.Offset << Ref.Size << (Ref.IsPartOfLibrary() ? Ref.Payload.LibraryIndex : Ref.Payload.UncompressedSize) << Ref.TagAndFrequency
```

<a id="sym-1526033"></a>

## FShaderLibraryNameInfo::ParseFromFilename

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 166 · prototype

```
bool FShaderLibraryNameInfo::ParseFromFilename(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521984)

Комментарий исходника

```
Initializes all name sections from the specified filename (usually a *.ushaderbytecode file).
```

<a id="sym-1526034"></a>

## FShaderLibraryNameInfo::GetAssetInfoFilename

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 169 · prototype

```
FString FShaderLibraryNameInfo::GetAssetInfoFilename() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521985)

Комментарий исходника

```
Returns the shader asset info filename (*.assetinfo.json) that belongs to the respective *.ushaderbytecode file.
```

<a id="sym-1526035"></a>

## FShaderLibraryNameInfo::GetTypeInfoFilename

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 172 · prototype

```
FString FShaderLibraryNameInfo::GetTypeInfoFilename() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521986)

Комментарий исходника

```
Returns the shader type info filename (*.stinfo) that belongs to the respective *.ushaderbytecode file.
```

<a id="sym-1526036"></a>

## FShaderLibraryNameInfo::GetLibraryName

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 175 · function

```
FString FShaderLibraryNameInfo::GetLibraryName() const
```

AST · строки 175–178

```
177 Возвращает FString::Printf(TEXT("%s-%s"), *ChunkName, *ShaderFormatName.ToString())
```

<a id="sym-1526037"></a>

## FShaderLibraryNameInfo::GetFormatAndPlatformName

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 181 · function

```
FString FShaderLibraryNameInfo::GetFormatAndPlatformName() const
```

AST · строки 181–186

```
183 Возвращает ShaderFormatName.IsNone() ? ShaderPlatformName.ToString() : FString::Printf(TEXT("%s-%s"), *ShaderFormatName.ToString(), *ShaderPlatformName.ToString())
```

<a id="sym-1526038"></a>

## FShaderLibraryNameInfo::GetFullName

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 189 · function

```
FString FShaderLibraryNameInfo::GetFullName() const
```

AST · строки 189–192

```
191 Возвращает FString::Printf(TEXT("%s-%s"), *ChunkName, *GetFormatAndPlatformName())
```

<a id="sym-1526039"></a>

## FShaderLibraryNameInfo::ParsePakChunkId

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 195 · prototype

```
bool FShaderLibraryNameInfo::ParsePakChunkId(const FStringView & PakChunkName,int32 & OutChunkId,FString & OutChunkIdSuffix)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521987)

Комментарий исходника

```
Helper function to parse the ID and optional suffix from a pakchunk name, e.g. "pakchunk100iad-Windows" -> 100 and "iad"
```

<a id="sym-1526040"></a>

## FSerializedShaderArchive::GetShaderIndices

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 241 · function

```
const TArrayView<const uint32> FSerializedShaderArchive::GetShaderIndices() const
```

AST · строки 241–241

```
241 Возвращает ShaderIndices
```

<a id="sym-1526041"></a>

## FSerializedShaderArchive::GetPreloadEntries

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 242 · function

```
const TArrayView<const FFileCachePreloadEntry> FSerializedShaderArchive::GetPreloadEntries() const
```

AST · строки 242–242

```
242 Возвращает PreloadEntries
```

<a id="sym-1526042"></a>

## FSerializedShaderArchive::GetShaderEntries

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 243 · function

```
const TArrayView<const FShaderCodeEntry> FSerializedShaderArchive::GetShaderEntries() const
```

AST · строки 243–243

```
243 Возвращает ShaderEntries
```

<a id="sym-1526043"></a>

## FSerializedShaderArchive::GetShaderMapEntries

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 244 · function

```
const TArrayView<const FShaderMapEntry> FSerializedShaderArchive::GetShaderMapEntries() const
```

AST · строки 244–244

```
244 Возвращает ShaderMapEntries
```

<a id="sym-1526044"></a>

## FSerializedShaderArchive::GetShaderHashes

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 245 · function

```
const TArrayView<const FShaderHash> FSerializedShaderArchive::GetShaderHashes() const
```

AST · строки 245–245

```
245 Возвращает ShaderHashes
```

<a id="sym-1526045"></a>

## FSerializedShaderArchive::GetShaderMapHashes

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 246 · function

```
const TArrayView<const FShaderHash> FSerializedShaderArchive::GetShaderMapHashes() const
```

AST · строки 246–246

```
246 Возвращает ShaderMapHashes
```

<a id="sym-1526046"></a>

## FSerializedShaderArchive::GetShaderMapAssetAssociations

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 257 · function

```
FShaderMapAssetAssociations & FSerializedShaderArchive::GetShaderMapAssetAssociations()
```

Границы Ctags · строки 257–260

```
259 Возвращает ShaderMapAssetAssociations
```

<a id="sym-1526047"></a>

## FSerializedShaderArchive::GetShaderMapAssetAssociations

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 261 · function

```
const FShaderMapAssetAssociations & FSerializedShaderArchive::GetShaderMapAssetAssociations() const
```

Границы Ctags · строки 261–264

```
263 Возвращает ShaderMapAssetAssociations
```

<a id="sym-1526048"></a>

## FSerializedShaderArchive::operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 274 · function

```
FArchive & FSerializedShaderArchive::operator <<(FArchive & Ar,FShaderTypeHashes & Ref)
```

Границы Ctags · строки 274–278

```
276 Операция — Ar << Ref.Data
277 Возвращает Ar
```

<a id="sym-1526049"></a>

## FSerializedShaderArchive::FSerializedShaderArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 327 · function

```
FSerializedShaderArchive::FSerializedShaderArchive()
```

AST · строки 327–329

```
328 Пустое тело функции.
```

<a id="sym-1526050"></a>

## FSerializedShaderArchive::FSerializedShaderArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 330 · prototype

```
FSerializedShaderArchive::FSerializedShaderArchive(FSerializedShaderArchive &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526051"></a>

## FSerializedShaderArchive::FSerializedShaderArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 331 · prototype

```
FSerializedShaderArchive::FSerializedShaderArchive(const FSerializedShaderArchive &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526052"></a>

## FSerializedShaderArchive::operator =

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 332 · prototype

```
FSerializedShaderArchive & FSerializedShaderArchive::operator =(FSerializedShaderArchive &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526053"></a>

## FSerializedShaderArchive::operator =

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 333 · prototype

```
FSerializedShaderArchive & FSerializedShaderArchive::operator =(const FSerializedShaderArchive &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526054"></a>

## FSerializedShaderArchive::GetAllocatedSize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 335 · function

```
int64 FSerializedShaderArchive::GetAllocatedSize() const
```

AST с фрагментами · строки 335–357

```
337 Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
338   Возвращает ShaderHashes.Num() * ShaderHashes.GetTypeSize() + ShaderEntries.Num() * ShaderEntries.GetTypeSize() + ShaderMapHashes.Num() * ShaderMapHashes.GetTypeSize() + ShaderMapEntries.Num() * ShaderMapEntries.GetTypeSize() + PreloadEntries.Num() * PreloadEntries.GetTypeSize() + ShaderIndices.Num() * ShaderIndices.GetTypeSize()
344   Ветка препроцессора — #else
345     Возвращает ShaderHashes.GetAllocatedSize() + ShaderEntries.GetAllocatedSize() + ShaderMapHashes.GetAllocatedSize() + ShaderMapEntries.GetAllocatedSize() + PreloadEntries.GetAllocatedSize() + ShaderIndices.GetAllocatedSize()
352 Ветка препроцессора — #if WITH_EDITORONLY_DATA
353   Операция — + ShaderMapAssetAssociations.GetAllocatedSize() + ShaderTypes.GetAllocatedSize()
356 Операция — ;
```

<a id="sym-1526055"></a>

## FSerializedShaderArchive::Empty

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 359 · function

```
void FSerializedShaderArchive::Empty()
```

AST · строки 359–370

```
361 Вызывает EmptyShaderMaps()
362 Ветка препроцессора — #if !USE_MMAPPED_SHADERARCHIVE
363   Вызывает ShaderHashes.Empty()
364   Вызывает ShaderEntries.Empty()
366 Вызывает ShaderHashTable.Clear()
367 Ветка препроцессора — #if WITH_EDITORONLY_DATA
368   Вызывает ShaderTypes.Empty()
```

<a id="sym-1526056"></a>

## FSerializedShaderArchive::EmptyShaderMaps

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 372 · function

```
void FSerializedShaderArchive::EmptyShaderMaps()
```

AST · строки 372–384

```
374 Ветка препроцессора — #if !USE_MMAPPED_SHADERARCHIVE
375   Вызывает ShaderMapHashes.Empty()
376   Вызывает ShaderMapEntries.Empty()
377   Вызывает PreloadEntries.Empty()
378   Вызывает ShaderIndices.Empty()
380 Вызывает ShaderMapHashTable.Clear()
381 Ветка препроцессора — #if WITH_EDITORONLY_DATA
382   Вызывает ShaderMapAssetAssociations.Empty()
```

<a id="sym-1526057"></a>

## FSerializedShaderArchive::GetNumShaderMaps

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 386 · function

```
int32 FSerializedShaderArchive::GetNumShaderMaps() const
```

Возвращает результат ShaderMapEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает ShaderMapEntries.Num()
```

<a id="sym-1526058"></a>

## FSerializedShaderArchive::GetNumShaders

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 391 · function

```
int32 FSerializedShaderArchive::GetNumShaders() const
```

Возвращает результат ShaderEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает ShaderEntries.Num()
```

<a id="sym-1526059"></a>

## FSerializedShaderArchive::IsEmpty

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 396 · function

```
bool FSerializedShaderArchive::IsEmpty() const
```

AST с фрагментами · строки 396–404

```
398 Возвращает ShaderMapEntries.IsEmpty() && ShaderEntries.IsEmpty() && PreloadEntries.IsEmpty() #if WITH_EDITORONLY_DATA && ShaderMapAssetAssociations.IsEmpty() && ShaderTypes.IsEmpty() #endif
```

<a id="sym-1526060"></a>

## FSerializedShaderArchive::FindShaderMapWithKey

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 406 · prototype

```
int32 FSerializedShaderArchive::FindShaderMapWithKey(const FShaderHash & Hash,uint32 Key) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521931)

<a id="sym-1526061"></a>

## FSerializedShaderArchive::FindShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 407 · prototype

```
int32 FSerializedShaderArchive::FindShaderMap(const FShaderHash & Hash) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521932)

<a id="sym-1526062"></a>

## FSerializedShaderArchive::FindShaderWithKey

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 408 · prototype

```
int32 FSerializedShaderArchive::FindShaderWithKey(const FShaderHash & Hash,uint32 Key) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521937)

<a id="sym-1526063"></a>

## FSerializedShaderArchive::FindShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 409 · prototype

```
int32 FSerializedShaderArchive::FindShader(const FShaderHash & Hash) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521938)

<a id="sym-1526064"></a>

## FSerializedShaderArchive::FindOrAddShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 412 · prototype

```
bool FSerializedShaderArchive::FindOrAddShader(const FShaderHash & Hash,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521939)

<a id="sym-1526065"></a>

## FSerializedShaderArchive::FindOrAddShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 414 · prototype

```
bool FSerializedShaderArchive::FindOrAddShaderMap(const FShaderHash & Hash,int32 & OutIndex,const FShaderMapAssetPaths * AssociatedAssets)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521934)

<a id="sym-1526066"></a>

## FSerializedShaderArchive::FindOrAddShaderMapEditor

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 416 · prototype

```
bool FSerializedShaderArchive::FindOrAddShaderMapEditor(const FShaderHash & Hash,int32 & OutIndex,const FShaderMapAssetPaths * AssociatedAssets,ECookShaderLibrarySource CookSource)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521935)

<a id="sym-1526067"></a>

## FSerializedShaderArchive::FindOrAddShaderMapNonEditor

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 419 · prototype

```
bool FSerializedShaderArchive::FindOrAddShaderMapNonEditor(const FShaderHash & Hash,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521936)

<a id="sym-1526068"></a>

## FSerializedShaderArchive::RemoveLastAddedShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 421 · prototype

```
void FSerializedShaderArchive::RemoveLastAddedShader()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521940)

<a id="sym-1526069"></a>

## FSerializedShaderArchive::Finalize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 422 · prototype

```
void FSerializedShaderArchive::Finalize()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521954)

<a id="sym-1526070"></a>

## FSerializedShaderArchive::SortByHashes

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 427 · prototype

```
void FSerializedShaderArchive::SortByHashes(TArray<FSharedBuffer> & InOutShaderCodeForShaderIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521951)

Комментарий исходника

```
Sorts Shaders and ShaderMaps by their Hash values. Used to make cooked data deterministic.
```

<a id="sym-1526071"></a>

## FSerializedShaderArchive::DecompressShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 430 · prototype

```
void FSerializedShaderArchive::DecompressShader(int32 Index,const TArray<FSharedBuffer> & ShaderCode,TArray<uint8> & OutDecompressedShader) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521949)

<a id="sym-1526072"></a>

## FSerializedShaderArchive::DecompressShaderEntryAndAppend

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 431 · prototype

```
void FSerializedShaderArchive::DecompressShaderEntryAndAppend(const FShaderCodeEntry & Entry,const uint8 * CompressedShaderCode,TArray<uint8> & OutDecompressedShader)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521950)

<a id="sym-1526073"></a>

## FSerializedShaderArchive::MakeDebugDirectory

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 433 · prototype

```
FString FSerializedShaderArchive::MakeDebugDirectory(const FString LibraryName=TEXT (""),const FName & FormatAndPlatformName=NAME_None,const TCHAR * BasePath=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521957)

<a id="sym-1526074"></a>

## FSerializedShaderArchive::SerializeHeaderVersion

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 435 · prototype

```
bool FSerializedShaderArchive::SerializeHeaderVersion(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521958)

<a id="sym-1526075"></a>

## FSerializedShaderArchive::Serialize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 436 · prototype

```
void FSerializedShaderArchive::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521959)

<a id="sym-1526076"></a>

## FSerializedShaderArchive::SaveAssetInfo

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 438 · prototype

```
void FSerializedShaderArchive::SaveAssetInfo(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521961)

<a id="sym-1526077"></a>

## FSerializedShaderArchive::LoadAssetInfo

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 439 · prototype

```
bool FSerializedShaderArchive::LoadAssetInfo(const FString & Filename,ECookShaderLibrarySource CookSource=ECookShaderLibrarySource::CurrentCook)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521962)

<a id="sym-1526078"></a>

## FSerializedShaderArchive::LoadAssetInfo

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 440 · prototype

```
bool FSerializedShaderArchive::LoadAssetInfo(FArchive * Ar,ECookShaderLibrarySource CookSource=ECookShaderLibrarySource::CurrentCook)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521963)

<a id="sym-1526079"></a>

## FSerializedShaderArchive::CreateAsChunkFrom

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 442 · prototype

```
void FSerializedShaderArchive::CreateAsChunkFrom(const FSerializedShaderArchive & Parent,const TSet<FName> & PackagesInChunk,TArray<int32> & OutShaderCodeEntriesNeeded)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521964)

<a id="sym-1526080"></a>

## FSerializedShaderArchive::CreateFromFilteredAssets

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 444 · prototype

```
void FSerializedShaderArchive::CreateFromFilteredAssets(const FSerializedShaderArchive & Parent,TArray<int32> & OutShaderCodeEntriesNeeded,FShaderMapAssetAssociations::FAssetFilterFunctionRef ShouldKeepAsset,FShaderMapAssetAssociations::FShaderMapFilterFunction ShouldExcludeShaderMap=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521966)

<a id="sym-1526081"></a>

## FSerializedShaderArchive::CollectStatsAndDebugInfo

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 447 · prototype

```
void FSerializedShaderArchive::CollectStatsAndDebugInfo(FDebugStats & OutDebugStats,FExtendedDebugStats * OutExtendedDebugStats)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521967)

<a id="sym-1526082"></a>

## FSerializedShaderArchive::DumpContentsInPlaintext

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 448 · prototype

```
void FSerializedShaderArchive::DumpContentsInPlaintext(FString & OutText) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521968)

<a id="sym-1526083"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 453 · function

```
FArchive & operator <<(FArchive & Ar,FSerializedShaderArchive & Ref)
```

Границы Ctags · строки 453–457

```
455 Вызывает Ref.Serialize(Ar)
456 Возвращает Ar
```

<a id="sym-1526084"></a>

## FSerializedShaderArchive::FindOrAddShaderMapNonEditorInternal

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 461 · prototype

```
bool FSerializedShaderArchive::FindOrAddShaderMapNonEditorInternal(const FShaderHash & Hash,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521933)

<a id="sym-1526085"></a>

## FShaderUsageVisualizer::Initialize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 487 · prototype

```
void FShaderUsageVisualizer::Initialize(const int32 InNumShaders)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521943)

<a id="sym-1526086"></a>

## FShaderUsageVisualizer::MarkExplicitlyPreloadedForVisualization

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 489 · function

```
void FShaderUsageVisualizer::MarkExplicitlyPreloadedForVisualization(int32 ShaderIndex)
```

AST · строки 489–497

```
491 Объявляет — extern int32 GShaderCodeLibraryVisualizeShaderUsage;
492 Если (LIKELY(GShaderCodeLibraryVisualizeShaderUsage))
494   Объявляет — FScopeLock Lock(&VisualizeLock);
495   Вызывает ExplicitlyPreloadedShaders.Add(ShaderIndex)
```

<a id="sym-1526087"></a>

## FShaderUsageVisualizer::MarkPreloadedForVisualization

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 499 · function

```
void FShaderUsageVisualizer::MarkPreloadedForVisualization(int32 ShaderIndex)
```

AST · строки 499–507

```
501 Объявляет — extern int32 GShaderCodeLibraryVisualizeShaderUsage;
502 Если (LIKELY(GShaderCodeLibraryVisualizeShaderUsage))
504   Объявляет — FScopeLock Lock(&VisualizeLock);
505   Вызывает PreloadedShaders.Add(ShaderIndex)
```

<a id="sym-1526088"></a>

## FShaderUsageVisualizer::MarkDecompressedForVisualization

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 509 · function

```
void FShaderUsageVisualizer::MarkDecompressedForVisualization(int32 ShaderIndex)
```

AST · строки 509–517

```
511 Объявляет — extern int32 GShaderCodeLibraryVisualizeShaderUsage;
512 Если (LIKELY(GShaderCodeLibraryVisualizeShaderUsage))
514   Объявляет — FScopeLock Lock(&VisualizeLock);
515   Вызывает DecompressedShaders.Add(ShaderIndex)
```

<a id="sym-1526089"></a>

## FShaderUsageVisualizer::MarkCreatedForVisualization

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 519 · function

```
void FShaderUsageVisualizer::MarkCreatedForVisualization(int32 ShaderIndex)
```

AST · строки 519–527

```
521 Объявляет — extern int32 GShaderCodeLibraryVisualizeShaderUsage;
522 Если (LIKELY(GShaderCodeLibraryVisualizeShaderUsage))
524   Объявляет — FScopeLock Lock(&VisualizeLock);
525   Вызывает CreatedShaders.Add(ShaderIndex)
```

<a id="sym-1526090"></a>

## FShaderUsageVisualizer::SaveShaderUsageBitmap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 529 · prototype

```
void FShaderUsageVisualizer::SaveShaderUsageBitmap(const FString & Name,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521944)

<a id="sym-1526091"></a>

## FShaderCodeArchive::Create

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 547 · prototype

```
FShaderCodeArchive * FShaderCodeArchive::Create(EShaderPlatform InPlatform,FArchive & Ar,const FString & InDestFilePath,const FString & InLibraryDir,const FString & InLibraryName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521969)

<a id="sym-1526092"></a>

## FShaderCodeArchive::~FShaderCodeArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 549 · prototype

```
FShaderCodeArchive::~FShaderCodeArchive()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521971)

<a id="sym-1526093"></a>

## FShaderCodeArchive::IsNativeLibrary

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 551 · function

```
bool FShaderCodeArchive::IsNativeLibrary() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 551–551

```
551 Возвращает false
```

<a id="sym-1526094"></a>

## FShaderCodeArchive::GetSizeBytes

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 553 · function

```
uint32 FShaderCodeArchive::GetSizeBytes() const
```

AST · строки 553–558

```
555 Возвращает sizeof(*this) + SerializedShaders.GetAllocatedSize() + ShaderPreloads.GetAllocatedSize()
```

<a id="sym-1526095"></a>

## FShaderCodeArchive::GetNumShaders

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 560 · function

```
int32 FShaderCodeArchive::GetNumShaders() const
```

AST · строки 560–560

```
560 Возвращает SerializedShaders.GetShaderEntries().Num()
```

<a id="sym-1526096"></a>

## FShaderCodeArchive::GetNumShaderMaps

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 561 · function

```
int32 FShaderCodeArchive::GetNumShaderMaps() const
```

AST · строки 561–561

```
561 Возвращает SerializedShaders.GetShaderMapEntries().Num()
```

<a id="sym-1526097"></a>

## FShaderCodeArchive::GetNumShadersForShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 562 · function

```
int32 FShaderCodeArchive::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

AST · строки 562–562

```
562 Возвращает SerializedShaders.GetShaderMapEntries()[ShaderMapIndex].NumShaders
```

<a id="sym-1526098"></a>

## FShaderCodeArchive::GetShaderIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 564 · function

```
int32 FShaderCodeArchive::GetShaderIndex(int32 ShaderMapIndex,int32 i) const
```

AST · строки 564–568

```
566 Объявляет — const FShaderMapEntry& ShaderMapEntry = SerializedShaders.GetShaderMapEntries()[ShaderMapIndex];
567 Возвращает SerializedShaders.GetShaderIndices()[ShaderMapEntry.ShaderIndicesOffset + i]
```

<a id="sym-1526099"></a>

## FShaderCodeArchive::GetAllShaderIndices

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 570 · function

```
void FShaderCodeArchive::GetAllShaderIndices(int32 ShaderMapIndex,TArray<int32> & OutShaderIndices) const
```

AST · строки 570–577

```
572 Объявляет — const FShaderMapEntry& ShaderMapEntry = SerializedShaders.GetShaderMapEntries()[ShaderMapIndex];
573 Цикл — for (uint32 i = 0u; i < ShaderMapEntry.NumShaders; ++i)
575   Вызывает OutShaderIndices.AddUnique(SerializedShaders.GetShaderIndices()[ShaderMapEntry.ShaderIndicesOffset + i])
```

<a id="sym-1526100"></a>

## FShaderCodeArchive::FindShaderMapIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 579 · function

```
int32 FShaderCodeArchive::FindShaderMapIndex(const FShaderHash & Hash)
```

Возвращает результат SerializedShaders.FindShaderMap с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает SerializedShaders.FindShaderMap(Hash)
```

<a id="sym-1526101"></a>

## FShaderCodeArchive::FindShaderIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 584 · function

```
int32 FShaderCodeArchive::FindShaderIndex(const FShaderHash & Hash)
```

Возвращает результат SerializedShaders.FindShader с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает SerializedShaders.FindShader(Hash)
```

<a id="sym-1526102"></a>

## FShaderCodeArchive::GetShaderHash

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 589 · function

```
FShaderHash FShaderCodeArchive::GetShaderHash(int32 ShaderMapIndex,int32 ShaderIndex)
```

AST · строки 589–592

```
591 Возвращает SerializedShaders.GetShaderHashes()[GetShaderIndex(ShaderMapIndex, ShaderIndex)]
```

<a id="sym-1526103"></a>

## FShaderCodeArchive::GetShaderMapHash

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 594 · function

```
FShaderHash FShaderCodeArchive::GetShaderMapHash(int32 ShaderMapIndex) const
```

AST · строки 594–597

```
596 Возвращает SerializedShaders.GetShaderMapHashes()[ShaderMapIndex]
```

<a id="sym-1526104"></a>

## FShaderCodeArchive::PreloadShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 599 · prototype

```
bool FShaderCodeArchive::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521979)

<a id="sym-1526105"></a>

## FShaderCodeArchive::PreloadShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 600 · prototype

```
bool FShaderCodeArchive::PreloadShaderMap(int32 ShaderMapIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521980)

<a id="sym-1526106"></a>

## FShaderCodeArchive::ReleasePreloadedShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 601 · prototype

```
void FShaderCodeArchive::ReleasePreloadedShader(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521982)

<a id="sym-1526107"></a>

## FShaderCodeArchive::CreateShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 603 · prototype

```
TRefCountPtr<FRHIShader> FShaderCodeArchive::CreateShader(int32 Index,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521983)

<a id="sym-1526108"></a>

## FShaderCodeArchive::Teardown

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 604 · prototype

```
void FShaderCodeArchive::Teardown()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521972)

<a id="sym-1526109"></a>

## FShaderCodeArchive::OnShaderPreloadFinished

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 606 · prototype

```
void FShaderCodeArchive::OnShaderPreloadFinished(int32 ShaderIndex,const IMemoryReadStreamRef & PreloadData)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521973)

<a id="sym-1526110"></a>

## FShaderCodeArchive::FShaderCodeArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 609 · prototype

```
FShaderCodeArchive::FShaderCodeArchive(EShaderPlatform InPlatform,const FString & InLibraryDir,const FString & InLibraryName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521970)

<a id="sym-1526111"></a>

## FShaderCodeArchive::CheckShaderCreation

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 611 · function

```
FORCENOINLINE void FShaderCodeArchive::CheckShaderCreation(void * ShaderPtr,int32 Index)
```

AST · строки 611–613

```
612 Пустое тело функции.
```

<a id="sym-1526112"></a>

## FShaderCodeArchive::FShaderPreloadEntry::FShaderPreloadEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 623 · function

```
FShaderCodeArchive::FShaderPreloadEntry::FShaderPreloadEntry()
```

AST · строки 623–627

```
624 Инициализирует — : NumRefs(0) , bNeverToBePreloaded(0)
626 Пустое тело функции.
```

<a id="sym-1526113"></a>

## FShaderCodeArchive::WaitForPreload

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 630 · prototype

```
bool FShaderCodeArchive::WaitForPreload(FShaderPreloadEntry & ShaderPreloadEntry)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521981)

<a id="sym-1526114"></a>

## ShaderCodeArchive::DecompressShaderWithOodle

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 658 · prototype

```
void ShaderCodeArchive::DecompressShaderWithOodle(uint8 * OutDecompressedShader,int64 UncompressedSize,const uint8 * CompressedShaderCode,int64 CompressedSize)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521946)

Комментарий исходника

```
Decompresses the shader into caller-provided memory. Caller is assumed to allocate at least ShaderEntry uncompressed size value.
The engine will crash (LogFatal) if this function fails.
```

<a id="sym-1526115"></a>

## ShaderCodeArchive::CompressShaderWithOodle

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 662 · prototype

```
bool ShaderCodeArchive::CompressShaderWithOodle(uint8 * OutCompressedShader,int64 & OutCompressedSize,const uint8 * InUncompressedShaderCode,int64 InUncompressedSize,FOodleDataCompression::ECompressor InOodleCompressor,FOodleDataCompression::ECompressionLevel InOodleLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521948)

Комментарий исходника

```
We decompression, group, and recompress shaders when they are added to iostore containers in UnrealPak, where we don't have access to cvars - so there's no way
to configure - so we force Oodle and allow specification of the parameters here.
```

<a id="sym-1526116"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 673 · function

```
FArchive & operator <<(FArchive & Ar,FIoStoreShaderMapEntry & Ref)
```

Границы Ctags · строки 673–676

```
675 Возвращает Ar << Ref.ShaderIndicesOffset << Ref.NumShaders
```

<a id="sym-1526117"></a>

## FIoStoreShaderCodeEntry::FIoStoreShaderCodeEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 698 · function

```
FIoStoreShaderCodeEntry::FIoStoreShaderCodeEntry()
```

AST · строки 698–701

```
699 Инициализирует — : Packed(0)
700 Пустое тело функции.
```

<a id="sym-1526118"></a>

## FIoStoreShaderCodeEntry::GetFrequency

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 703 · function

```
EShaderFrequency FIoStoreShaderCodeEntry::GetFrequency() const
```

AST · строки 703–706

```
705 Возвращает (EShaderFrequency)Frequency
```

<a id="sym-1526119"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 708 · function

```
FArchive & operator <<(FArchive & Ar,FIoStoreShaderCodeEntry & Ref)
```

Границы Ctags · строки 708–711

```
710 Возвращает Ar << Ref.Packed
```

<a id="sym-1526120"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 729 · function

```
FArchive & operator <<(FArchive & Ar,FIoStoreShaderGroupEntry & Ref)
```

Границы Ctags · строки 729–732

```
731 Возвращает Ar << Ref.ShaderIndicesOffset << Ref.NumShaders << Ref.UncompressedSize << Ref.CompressedSize
```

<a id="sym-1526121"></a>

## FIoStoreShaderGroupEntry::IsGroupCompressed

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 735 · function

```
bool FIoStoreShaderGroupEntry::IsGroupCompressed() const
```

Результат определяет оператор != для левого операнда CompressedSize и правого операнда UncompressedSize.

AST · строки 735–738

```
737 Возвращает CompressedSize != UncompressedSize
```

<a id="sym-1526122"></a>

## FIoStoreShaderCodeArchiveHeader::ForEachShaderInternal

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 745 · function

```
void FIoStoreShaderCodeArchiveHeader::ForEachShaderInternal(const TArray<TGroupEntry> & InGroupEntries,int32 InEntryIndex,TFunctionRef<void (int32 ShaderIndex)> InCallback) const
```

AST · строки 745–753

```
747 Объявляет — const TGroupEntry& GroupEntry = InGroupEntries[InEntryIndex];
748 Цикл — for (uint32 IndirectShaderIndex = 0; IndirectShaderIndex < GroupEntry.NumShaders; ++IndirectShaderIndex)
750   Объявляет — const uint32 MappedShaderIndex = this->ShaderIndices[GroupEntry.ShaderIndicesOffset + IndirectShaderIndex];
751   Вызывает InCallback(static_cast<int32>(MappedShaderIndex))
```

<a id="sym-1526123"></a>

## FIoStoreShaderCodeArchiveHeader::GetShaderUncompressedSize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 783 · function

```
uint64 FIoStoreShaderCodeArchiveHeader::GetShaderUncompressedSize(int ShaderIndex) const
```

AST с фрагментами · строки 783–808

```
785 Объявляет — const FIoStoreShaderCodeEntry& ThisShaderEntry = ShaderEntries[ShaderIndex];
786 Объявляет — const FIoStoreShaderGroupEntry& GroupEntry = ShaderGroupEntries[ThisShaderEntry.ShaderGroupIndex];
788 Цикл — for (uint32 ShaderIdxIdx = GroupEntry.ShaderIndicesOffset, StopBeforeIdxIdx = GroupEntry.ShaderIndicesOffset + GroupEntry.NumShaders; ShaderIdxIdx < StopBeforeIdxIdx; ++ShaderIdxIdx)
790   Объявляет — int32 GroupMemberShaderIndex = ShaderIndices[ShaderIdxIdx];
791   Если (ShaderIndex == GroupMemberShaderIndex)
794     Если (LIKELY(ShaderIdxIdx < StopBeforeIdxIdx - 1))
796       Объявляет — const FIoStoreShaderCodeEntry& NextShaderEntry = ShaderEntries[ShaderIndices[ShaderIdxIdx + 1]];
797       Возвращает NextShaderEntry.UncompressedOffsetInGroup - ThisShaderEntry.UncompressedOffsetInGroup
799     Иначе
801       Возвращает GroupEntry.UncompressedSize - ThisShaderEntry.UncompressedOffsetInGroup
806 Вызывает checkf(false, TEXT("Could not find shader index %d in its own group %" UINT64_FMT " - library is corrupted."), ShaderIndex, ThisShaderEntry.ShaderGroupIndex)
807 Возвращает 0
```

<a id="sym-1526124"></a>

## FIoStoreShaderCodeArchiveHeader::ForEachShaderInShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 811 · function

```
void FIoStoreShaderCodeArchiveHeader::ForEachShaderInShaderMap(int32 ShaderMapIndex,TFunctionRef<void (int32 ShaderIndex)> InCallback) const
```

Передаёт управление ForEachShaderInternal с аргументами this->ShaderMapEntries, ShaderMapIndex, InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает ForEachShaderInternal(this->ShaderMapEntries, ShaderMapIndex, InCallback)
```

<a id="sym-1526125"></a>

## FIoStoreShaderCodeArchiveHeader::ForEachShaderInGroup

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 817 · function

```
void FIoStoreShaderCodeArchiveHeader::ForEachShaderInGroup(int32 GroupIoIndex,TFunctionRef<void (int32 ShaderIndex)> InCallback) const
```

Передаёт управление ForEachShaderInternal с аргументами this->ShaderGroupEntries, GroupIoIndex, InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 817–820

```
819 Вызывает ForEachShaderInternal(this->ShaderGroupEntries, GroupIoIndex, InCallback)
```

<a id="sym-1526126"></a>

## FIoStoreShaderCodeArchiveHeader::GetAllocatedSize

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 822 · function

```
uint64 FIoStoreShaderCodeArchiveHeader::GetAllocatedSize() const
```

AST · строки 822–832

```
824 Возвращает sizeof(*this) + ShaderMapHashes.GetAllocatedSize() + ShaderHashes.GetAllocatedSize() + ShaderGroupIoHashes.GetAllocatedSize() + ShaderMapEntries.GetAllocatedSize() + ShaderEntries.GetAllocatedSize() + ShaderGroupEntries.GetAllocatedSize() + ShaderIndices.GetAllocatedSize()
```

<a id="sym-1526127"></a>

## FIoStoreShaderCodeArchive::GetShaderCodeArchiveChunkId

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 844 · prototype

```
FIoChunkId FIoStoreShaderCodeArchive::GetShaderCodeArchiveChunkId(const FString & LibraryName,FName FormatName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521988)

<a id="sym-1526128"></a>

## FIoStoreShaderCodeArchive::GetShaderCodeChunkId

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 846 · prototype

```
FIoChunkId FIoStoreShaderCodeArchive::GetShaderCodeChunkId(const FSHAHash & ShaderHash)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521989)

<a id="sym-1526129"></a>

## FIoStoreShaderCodeArchive::CreateIoStoreShaderCodeArchiveHeader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 848 · prototype

```
void FIoStoreShaderCodeArchive::CreateIoStoreShaderCodeArchiveHeader(const FName & Format,const FSerializedShaderArchive & SerializedShaders,FIoStoreShaderCodeArchiveHeader & OutHeader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522009)

Комментарий исходника

```
This function creates the archive header, including splitting shaders into groups.
```

<a id="sym-1526130"></a>

## FIoStoreShaderCodeArchive::SaveIoStoreShaderCodeArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 849 · prototype

```
void FIoStoreShaderCodeArchive::SaveIoStoreShaderCodeArchive(const FIoStoreShaderCodeArchiveHeader & Header,FArchive & OutLibraryAr)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522011)

<a id="sym-1526131"></a>

## FIoStoreShaderCodeArchive::Create

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 850 · prototype

```
FIoStoreShaderCodeArchive * FIoStoreShaderCodeArchive::Create(EShaderPlatform InPlatform,const FString & InLibraryName,FIoDispatcher & InIoDispatcher)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522016)

<a id="sym-1526132"></a>

## FIoStoreShaderCodeArchive::RegisterIoStoreShaderCodeArchiveFactory

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 853 · prototype

```
void FIoStoreShaderCodeArchive::RegisterIoStoreShaderCodeArchiveFactory(FCreateIoStoreShaderCodeArchiveDelegate InFactory)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522017)

<a id="sym-1526133"></a>

## FIoStoreShaderCodeArchive::~FIoStoreShaderCodeArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 855 · prototype

```
FIoStoreShaderCodeArchive::~FIoStoreShaderCodeArchive()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522019)

<a id="sym-1526134"></a>

## FIoStoreShaderCodeArchive::IsNativeLibrary

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 857 · function

```
bool FIoStoreShaderCodeArchive::IsNativeLibrary() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 857–857

```
857 Возвращает false
```

<a id="sym-1526135"></a>

## FIoStoreShaderCodeArchive::GetSizeBytes

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 859 · function

```
uint32 FIoStoreShaderCodeArchive::GetSizeBytes() const
```

AST · строки 859–864

```
861 Возвращает sizeof(*this) + Header.GetAllocatedSize() + PreloadedShaderGroups.GetAllocatedSize()
```

<a id="sym-1526136"></a>

## FIoStoreShaderCodeArchive::GetShaderSizeBytes

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 866 · prototype

```
uint32 FIoStoreShaderCodeArchive::GetShaderSizeBytes(int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522026)

<a id="sym-1526137"></a>

## FIoStoreShaderCodeArchive::GetNumShaders

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 868 · function

```
int32 FIoStoreShaderCodeArchive::GetNumShaders() const
```

Возвращает результат Header.ShaderEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–868

```
868 Возвращает Header.ShaderEntries.Num()
```

<a id="sym-1526138"></a>

## FIoStoreShaderCodeArchive::GetNumShaderMaps

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 869 · function

```
int32 FIoStoreShaderCodeArchive::GetNumShaderMaps() const
```

Возвращает результат Header.ShaderMapEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–869

```
869 Возвращает Header.ShaderMapEntries.Num()
```

<a id="sym-1526139"></a>

## FIoStoreShaderCodeArchive::GetNumShadersForShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 870 · function

```
int32 FIoStoreShaderCodeArchive::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

AST · строки 870–870

```
870 Возвращает Header.ShaderMapEntries[ShaderMapIndex].NumShaders
```

<a id="sym-1526140"></a>

## FIoStoreShaderCodeArchive::GetShaderIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 872 · function

```
int32 FIoStoreShaderCodeArchive::GetShaderIndex(int32 ShaderMapIndex,int32 i) const
```

AST · строки 872–876

```
874 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = Header.ShaderMapEntries[ShaderMapIndex];
875 Возвращает Header.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i]
```

<a id="sym-1526141"></a>

## FIoStoreShaderCodeArchive::GetAllShaderIndices

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 878 · function

```
void FIoStoreShaderCodeArchive::GetAllShaderIndices(int32 ShaderMapIndex,TArray<int32> & OutShaderIndices) const
```

AST · строки 878–885

```
880 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = Header.ShaderMapEntries[ShaderMapIndex];
881 Цикл — for (uint32 i = 0u; i < ShaderMapEntry.NumShaders; ++i)
883   Вызывает OutShaderIndices.AddUnique(Header.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i])
```

<a id="sym-1526142"></a>

## FIoStoreShaderCodeArchive::FindShaderMapIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 887 · prototype

```
int32 FIoStoreShaderCodeArchive::FindShaderMapIndex(const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522038)

<a id="sym-1526143"></a>

## FIoStoreShaderCodeArchive::FindShaderIndex

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 888 · prototype

```
int32 FIoStoreShaderCodeArchive::FindShaderIndex(const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522039)

<a id="sym-1526144"></a>

## FIoStoreShaderCodeArchive::GetShaderHash

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 889 · function

```
FShaderHash FIoStoreShaderCodeArchive::GetShaderHash(int32 ShaderMapIndex,int32 ShaderIndex)
```

AST · строки 889–892

```
891 Возвращает Header.ShaderHashes[GetShaderIndex(ShaderMapIndex, ShaderIndex)]
```

<a id="sym-1526145"></a>

## FIoStoreShaderCodeArchive::GetShaderMapHash

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 894 · function

```
FShaderHash FIoStoreShaderCodeArchive::GetShaderMapHash(int32 ShaderMapIndex) const
```

Возвращает результат индексирования Header.ShaderMapHashes значением ShaderMapIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Header.ShaderMapHashes.

AST · строки 894–897

```
896 Возвращает Header.ShaderMapHashes[ShaderMapIndex]
```

<a id="sym-1526146"></a>

## FIoStoreShaderCodeArchive::IsPreloading

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 899 · prototype

```
bool FIoStoreShaderCodeArchive::IsPreloading(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522029)

<a id="sym-1526147"></a>

## FIoStoreShaderCodeArchive::PreloadShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 900 · prototype

```
bool FIoStoreShaderCodeArchive::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522030)

<a id="sym-1526148"></a>

## FIoStoreShaderCodeArchive::AddRefPreloadedShaderGroup

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 901 · prototype

```
void FIoStoreShaderCodeArchive::AddRefPreloadedShaderGroup(int32 ShaderGroupIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522027)

<a id="sym-1526149"></a>

## FIoStoreShaderCodeArchive::ReleasePreloadedShaderGroup

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 902 · prototype

```
void FIoStoreShaderCodeArchive::ReleasePreloadedShaderGroup(int32 ShaderGroupIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522028)

<a id="sym-1526150"></a>

## FIoStoreShaderCodeArchive::GetGroupIndexForShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 905 · function

```
int32 FIoStoreShaderCodeArchive::GetGroupIndexForShader(int32 ShaderIndex) const
```

AST · строки 905–908

```
907 Возвращает Header.ShaderEntries[ShaderIndex].ShaderGroupIndex
```

<a id="sym-1526151"></a>

## FIoStoreShaderCodeArchive::ResolveShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 910 · prototype

```
bool FIoStoreShaderCodeArchive::ResolveShaderMap(int32 ShaderMapIndex,FCoreDelegates::FIoChunkIdResolvedFunc IoChunkIdResolvedFunc) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522033)

<a id="sym-1526152"></a>

## FIoStoreShaderCodeArchive::PreloadShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 911 · prototype

```
bool FIoStoreShaderCodeArchive::PreloadShaderMap(int32 ShaderMapIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522032)

<a id="sym-1526153"></a>

## FIoStoreShaderCodeArchive::PreloadShaderMap

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 912 · prototype

```
bool FIoStoreShaderCodeArchive::PreloadShaderMap(int32 ShaderMapIndex,FCoreDelegates::FAttachShaderReadRequestFunc AttachShaderReadRequestFunc)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522034)

<a id="sym-1526154"></a>

## FIoStoreShaderCodeArchive::ReleasePreloadedShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 913 · prototype

```
void FIoStoreShaderCodeArchive::ReleasePreloadedShader(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522036)

<a id="sym-1526155"></a>

## FIoStoreShaderCodeArchive::IsShaderMapResolved

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 917 · prototype

```
bool FIoStoreShaderCodeArchive::IsShaderMapResolved(int32 ShaderMapIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522037)

Комментарий исходника

```
Returns true if all IoChunks associated with the specified shadermap have been resolved and are available for use without any further delay.
Otherwise, at least one IoChunk is either unknown or has not been installed yet (when coming from an on-demand container).
```

<a id="sym-1526156"></a>

## FIoStoreShaderCodeArchive::CreateShader

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 919 · prototype

```
TRefCountPtr<FRHIShader> FIoStoreShaderCodeArchive::CreateShader(int32 Index,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522041)

<a id="sym-1526157"></a>

## FIoStoreShaderCodeArchive::Teardown

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 920 · prototype

```
void FIoStoreShaderCodeArchive::Teardown()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522021)

<a id="sym-1526158"></a>

## FIoStoreShaderCodeArchive::OnCloseShaderCode

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 921 · prototype

```
void FIoStoreShaderCodeArchive::OnCloseShaderCode()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522020)

<a id="sym-1526159"></a>

## FIoStoreShaderCodeArchive::FShaderGroupData::~FShaderGroupData

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 931 · function

```
FIoStoreShaderCodeArchive::FShaderGroupData::~FShaderGroupData()
```

AST · строки 931–942

```
933 Вызывает IoRequest.Cancel()
934 Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
935   Если (MappedRegionStatus.IsOk())
937     Объявляет — FIoMappedRegion MappedRegion = MappedRegionStatus.ConsumeValueOrDie();
938     Операция — delete MappedRegion.MappedFileRegion
939     Операция — delete MappedRegion.MappedFileHandle
```

<a id="sym-1526160"></a>

## FIoStoreShaderCodeArchive::FShaderGroupPreloadEntry::FShaderGroupPreloadEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 958 · function

```
FIoStoreShaderCodeArchive::FShaderGroupPreloadEntry::FShaderGroupPreloadEntry()
```

AST · строки 958–963

```
959 Инициализирует — : ShaderGroupData(MakeShared<FShaderGroupData>()) , NumRefs(0) , bNeverToBePreloaded(0)
962 Пустое тело функции.
```

<a id="sym-1526161"></a>

## FIoStoreShaderCodeArchive::FShaderGroupPreloadEntry::~FShaderGroupPreloadEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 965 · prototype

```
FIoStoreShaderCodeArchive::FShaderGroupPreloadEntry::~FShaderGroupPreloadEntry()
```

Явное объявление · строки 965–965

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526162"></a>

## FIoStoreShaderCodeArchive::FIoStoreShaderCodeArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 967 · prototype

```
FIoStoreShaderCodeArchive::FIoStoreShaderCodeArchive(EShaderPlatform InPlatform,const FString & InLibraryName,FIoDispatcher & InIoDispatcher)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522018)

<a id="sym-1526163"></a>

## FIoStoreShaderCodeArchive::OnShaderGroupDataOwnerCreated

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 970 · function

```
void FIoStoreShaderCodeArchive::OnShaderGroupDataOwnerCreated()
```

AST · строки 970–970

```
970 Пустое тело функции.
```

<a id="sym-1526164"></a>

## FIoStoreShaderCodeArchive::OnShaderGroupDataOwnerReleased

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 973 · function

```
void FIoStoreShaderCodeArchive::OnShaderGroupDataOwnerReleased()
```

AST · строки 973–973

```
973 Пустое тело функции.
```

<a id="sym-1526165"></a>

## FIoStoreShaderCodeArchive::PreloadShaderGroup

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 999 · prototype

```
bool FIoStoreShaderCodeArchive::PreloadShaderGroup(int32 ShaderGroupIndex,FGraphEventArray & OutCompletionEvents,const FString & CallsiteInfo,FCoreDelegates::FAttachShaderReadRequestFunc * AttachShaderReadRequestFuncPtr=nullptr)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522023)

Комментарий исходника

```
Preloads a given shader group.
```

<a id="sym-1526166"></a>

## FIoStoreShaderCodeArchive::SetupPreloadEntryForLoading

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1006 · prototype

```
void FIoStoreShaderCodeArchive::SetupPreloadEntryForLoading(int32 ShaderGroupIndex,FShaderGroupPreloadEntry & PreloadEntry)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522022)

Комментарий исходника

```
Sets up a new preload entry for preload.
```

<a id="sym-1526167"></a>

## FIoStoreShaderCodeArchive::MarkPreloadEntrySkipped

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1009 · prototype

```
void FIoStoreShaderCodeArchive::MarkPreloadEntrySkipped(int32 ShaderGroupIndex,const FString & CallsiteInfo)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522025)

Комментарий исходника

```
Sets up a preload entry for groups that shouldn't be preloaded.
```

<a id="sym-1526168"></a>

## FIoStoreShaderCodeArchive::ReleasePreloadEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1016 · prototype

```
void FIoStoreShaderCodeArchive::ReleasePreloadEntry(int32 ShaderGroupIndex,const FString & CallsiteInfo)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522035)

Комментарий исходника

```
Releases a reference to a preloaded shader group, potentially deleting it.
```

<a id="sym-1526169"></a>

## FIoStoreShaderCodeArchive::FindOrAddPreloadEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1023 · function

```
FShaderGroupPreloadEntry * FIoStoreShaderCodeArchive::FindOrAddPreloadEntry(int32 ShaderGroupIndex)
```

AST · строки 1023–1031

```
1025 Объявляет — FShaderGroupPreloadEntry*& Ptr = PreloadedShaderGroups.FindOrAdd(ShaderGroupIndex);
1026 Если (UNLIKELY(Ptr == nullptr))
1028   Записывает в Ptr значение new FShaderGroupPreloadEntry
1030 Возвращает Ptr
```

<a id="sym-1526170"></a>

## FIoStoreShaderCodeArchive::FindExistingPreloadEntry

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1034 · function

```
FShaderGroupPreloadEntry * FIoStoreShaderCodeArchive::FindExistingPreloadEntry(int32 ShaderGroupIndex)
```

AST · строки 1034–1039

```
1036 Объявляет — FShaderGroupPreloadEntry** PtrPtr = PreloadedShaderGroups.Find(ShaderGroupIndex);
1037 Вызывает checkf(PtrPtr != nullptr, TEXT("The preload entry for a shader group we assumed to exist does not exist!"))
1038 Возвращает *PtrPtr
```

<a id="sym-1526171"></a>

## FIoStoreShaderCodeArchive::GroupOnlyContainsRaytracingShaders

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1042 · prototype

```
bool FIoStoreShaderCodeArchive::GroupOnlyContainsRaytracingShaders(int32 ShaderGroupIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522031)

Комментарий исходника

```
Returns true if the group contains only RTX shaders. We can avoid preloading it when running with RTX off.
```

<a id="sym-1526172"></a>

## FSerializedShaderArchive::FSerializedShaderArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1052 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSerializedShaderArchive::FSerializedShaderArchive(FSerializedShaderArchive &&)
```

Явное объявление · строки 1052–1052

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526173"></a>

## FSerializedShaderArchive::FSerializedShaderArchive

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1053 · prototype

```
FSerializedShaderArchive::FSerializedShaderArchive(const FSerializedShaderArchive &)
```

Явное объявление · строки 1053–1053

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526174"></a>

## FSerializedShaderArchive::operator =

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1054 · prototype

```
FSerializedShaderArchive & FSerializedShaderArchive::operator =(FSerializedShaderArchive &&)
```

Явное объявление · строки 1054–1054

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1526175"></a>

## FSerializedShaderArchive::operator =

Source/Runtime/RenderCore/Public/ShaderCodeArchive.h, строка 1055 · prototype

```
FSerializedShaderArchive & FSerializedShaderArchive::operator =(const FSerializedShaderArchive &)
```

Явное объявление · строки 1055–1055

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1526176"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogShaderLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1526177"></a>

## FShaderCodeLibraryPipeline::Initialize

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 55 · prototype

```
void FShaderCodeLibraryPipeline::Initialize(const FShaderPipeline * Pipeline)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522091)

Комментарий исходника

```
Fills the hashes from the pipeline stage shaders
```

<a id="sym-1526178"></a>

## FShaderCodeLibraryPipeline::FShaderCodeLibraryPipeline

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 57 · function

```
FShaderCodeLibraryPipeline::FShaderCodeLibraryPipeline()
```

AST · строки 57–57

```
57 Инициализирует — : Hash(0)
57 Пустое тело функции.
```

<a id="sym-1526179"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 59 · function

```
bool operator ==(const FShaderCodeLibraryPipeline & A,const FShaderCodeLibraryPipeline & B)
```

AST · строки 59–69

```
61 Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
63   Если (A.Shaders[Frequency] != B.Shaders[Frequency])
65     Возвращает false
68 Возвращает true
```

<a id="sym-1526180"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 71 · function

```
uint32 GetTypeHash(const FShaderCodeLibraryPipeline & Key)
```

AST · строки 71–81

```
73 Если (!Key.Hash)
75   Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
77     Записывает в Key.Hash значение HashCombine(Key.Hash, GetTypeHash(Key.Shaders[Frequency]))
80 Возвращает Key.Hash
```

<a id="sym-1526181"></a>

## FShaderCodeLibraryPipeline::GetPipelineHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 84 · prototype

```
void FShaderCodeLibraryPipeline::GetPipelineHash(FShaderHash & Output)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522092)

Комментарий исходника

```
Computes a longer hash that uniquely identifies the whole pipeline, used in FStableShaderKeyAndValue
```

<a id="sym-1526182"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 86 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeLibraryPipeline & Info)
```

Границы Ctags · строки 86–93

```
88 Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
90   Операция — Ar << Info.Shaders[Frequency]
92 Возвращает Ar << Info.Hash
```

<a id="sym-1526183"></a>

## FCompactFullName::operator ==

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 100 · function

```
bool FCompactFullName::operator ==(const FCompactFullName & Other) const
```

Результат определяет оператор == для левого операнда ObjectClassAndPath и правого операнда Other.ObjectClassAndPath.

AST · строки 100–103

```
102 Возвращает ObjectClassAndPath == Other.ObjectClassAndPath
```

<a id="sym-1526184"></a>

## FCompactFullName::ToString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 105 · prototype

```
FString FCompactFullName::ToString() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522068)

<a id="sym-1526185"></a>

## FCompactFullName::ToStringPathOnly

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 106 · prototype

```
FString FCompactFullName::ToStringPathOnly() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522069)

<a id="sym-1526186"></a>

## FCompactFullName::AppendString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 107 · prototype

```
void FCompactFullName::AppendString(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522070)

<a id="sym-1526187"></a>

## FCompactFullName::AppendString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 108 · prototype

```
void FCompactFullName::AppendString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522071)

<a id="sym-1526188"></a>

## FCompactFullName::ParseFromString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 109 · prototype

```
void FCompactFullName::ParseFromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522072)

<a id="sym-1526189"></a>

## FCompactFullName::SetCompactFullNameFromObject

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 114 · prototype

```
void FCompactFullName::SetCompactFullNameFromObject(UObject * InDepObject)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522074)

Комментарий исходника

```
Used to set up some compact FName paths for the FCompactFullName
```

<a id="sym-1526190"></a>

## FCompactFullName::GetPackageNameOnly

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 115 · prototype

```
FString FCompactFullName::GetPackageNameOnly() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522075)

<a id="sym-1526191"></a>

## FStableShaderKeyAndValue::FStableShaderKeyAndValue

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 138 · function

```
FStableShaderKeyAndValue::FStableShaderKeyAndValue()
```

AST · строки 138–141

```
139 Инициализирует — : KeyHash(0)
140 Пустое тело функции.
```

<a id="sym-1526192"></a>

## FStableShaderKeyAndValue::ComputeKeyHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 143 · prototype

```
void FStableShaderKeyAndValue::ComputeKeyHash()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522078)

<a id="sym-1526193"></a>

## FStableShaderKeyAndValue::ParseFromString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 144 · prototype

```
void FStableShaderKeyAndValue::ParseFromString(const FStringView & Src)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522079)

<a id="sym-1526194"></a>

## FStableShaderKeyAndValue::ParseFromStringCached

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 145 · prototype

```
void FStableShaderKeyAndValue::ParseFromStringCached(const FStringView & Src,class TMap<uint32,FName> & NameCache)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522081)

<a id="sym-1526195"></a>

## FStableShaderKeyAndValue::ToString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 146 · prototype

```
FString FStableShaderKeyAndValue::ToString() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522083)

<a id="sym-1526196"></a>

## FStableShaderKeyAndValue::ToString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 147 · prototype

```
void FStableShaderKeyAndValue::ToString(FString & OutResult) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522084)

<a id="sym-1526197"></a>

## FStableShaderKeyAndValue::AppendString

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 148 · prototype

```
void FStableShaderKeyAndValue::AppendString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522085)

<a id="sym-1526198"></a>

## FStableShaderKeyAndValue::HeaderLine

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 149 · prototype

```
FString FStableShaderKeyAndValue::HeaderLine()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522086)

<a id="sym-1526199"></a>

## FStableShaderKeyAndValue::SetPipelineHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 152 · prototype

```
void FStableShaderKeyAndValue::SetPipelineHash(const FShaderPipeline * Pipeline)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522087)

Комментарий исходника

```
Computes pipeline hash from the passed pipeline. Pass nullptr to clear
```

<a id="sym-1526200"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 154 · function

```
bool operator ==(const FStableShaderKeyAndValue & A,const FStableShaderKeyAndValue & B)
```

AST · строки 154–168

```
156 Возвращает A.ClassNameAndObjectPath == B.ClassNameAndObjectPath && A.ShaderType == B.ShaderType && A.ShaderClass == B.ShaderClass && A.MaterialDomain == B.MaterialDomain && A.FeatureLevel == B.FeatureLevel && A.QualityLevel == B.QualityLevel && A.TargetFrequency == B.TargetFrequency && A.TargetPlatform == B.TargetPlatform && A.VFType == B.VFType && A.PermutationId == B.PermutationId && A.PipelineHash == B.PipelineHash
```

<a id="sym-1526201"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 170 · function

```
uint32 GetTypeHash(const FStableShaderKeyAndValue & Key)
```

AST · строки 170–173

```
172 Возвращает Key.KeyHash
```

<a id="sym-1526202"></a>

## FStableShaderKeyFuncs::GetSetKey

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 178 · function

```
const FStableShaderKeyAndValue & FStableShaderKeyFuncs::GetSetKey(const TUniquePtr<FStableShaderKeyAndValue> & Element)
```

Границы Ctags · строки 178–181

```
180 Возвращает *Element
```

<a id="sym-1526203"></a>

## FStableShaderKeyFuncs::Matches

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 183 · function

```
bool FStableShaderKeyFuncs::Matches(const FStableShaderKeyAndValue & A,const FStableShaderKeyAndValue & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 183–186

```
185 Возвращает A == B
```

<a id="sym-1526204"></a>

## FStableShaderKeyFuncs::GetKeyHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 189 · function

```
uint32 FStableShaderKeyFuncs::GetKeyHash(const FStableShaderKeyAndValue & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает GetTypeHash(Key)
```

<a id="sym-1526205"></a>

## WriteToCompactBinary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 198 · prototype

```
void WriteToCompactBinary(FCbWriter & Writer,const FStableShaderKeyAndValue & Key,const TMap<FShaderHash,int32> & HashToIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522088)

<a id="sym-1526206"></a>

## LoadFromCompactBinary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 200 · prototype

```
bool LoadFromCompactBinary(FCbFieldView Field,FStableShaderKeyAndValue & Key,const TArray<FShaderHash> & IndexToHash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522089)

<a id="sym-1526207"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 205 · prototype

```
DECLARE_DELEGATE_OneParam(FSharedShaderMapResourceExplicitRelease,const FShaderMapResource *)
```

Явное объявление · строки 205–205

```
Объявляет одноадресный делегат. Аргументы объявления — (FSharedShaderMapResourceExplicitRelease,const FShaderMapResource *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1526208"></a>

## FShaderCodeLibrary::PreInit

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 216 · prototype

```
void FShaderCodeLibrary::PreInit()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522151)

Комментарий исходника

```
Adds the hooks for OnPakFileMounted, since pak opening normally happens earlier.
```

<a id="sym-1526209"></a>

## FShaderCodeLibrary::InitForRuntime

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 219 · prototype

```
void FShaderCodeLibrary::InitForRuntime(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522152)

Комментарий исходника

```
This is the real initialization function.
```

<a id="sym-1526210"></a>

## FShaderCodeLibrary::Shutdown

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 220 · prototype

```
void FShaderCodeLibrary::Shutdown()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522154)

<a id="sym-1526211"></a>

## FShaderCodeLibrary::IsEnabled

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 222 · prototype

```
bool FShaderCodeLibrary::IsEnabled()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522155)

<a id="sym-1526212"></a>

## FShaderCodeLibrary::AreShaderMapsPreloadedAtLoadTime

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 224 · prototype

```
bool FShaderCodeLibrary::AreShaderMapsPreloadedAtLoadTime()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522156)

<a id="sym-1526213"></a>

## FShaderCodeLibrary::AddKnownChunkIDs

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 234 · prototype

```
void FShaderCodeLibrary::AddKnownChunkIDs(const int32 * IDs,const int32 NumChunkIDs)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522171)

Комментарий исходника

```
Makes a number of ChunkIDs known to the library.

Normally the library is tracking chunk IDs runtime itself by listening to the pak mounted notifications.
However, sometimes shaderbytecode files are moved between the chunks by the packaging code can can end up being
preloaded.
Takes C array and not TArray because that makes easier to hardcode the chunk IDs (which is the intended use case for this function).
```

<a id="sym-1526214"></a>

## FShaderCodeLibrary::OpenLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 245 · prototype

```
bool FShaderCodeLibrary::OpenLibrary(FString const & Name,FString const & Directory,bool bMonolithicOnly=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522172)

Комментарий исходника

```
Open a named library.

At runtime this will open the shader library with this name.
@param Name is a high level description of the library (usually a project name or "Global")
@param Directory location of the .ushadercode file
@param bMonolithicOnly If true, only attempt to open a monolithic library (no chunks)
@return true if successful
```

<a id="sym-1526215"></a>

## FShaderCodeLibrary::CloseLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 252 · prototype

```
void FShaderCodeLibrary::CloseLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522173)

Комментарий исходника

```
Close a named library.

At runtime this will release the library data and further requests for shaders from this library will fail.
```

<a id="sym-1526216"></a>

## FShaderCodeLibrary::ContainsShaderCode

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 254 · prototype

```
bool FShaderCodeLibrary::ContainsShaderCode(const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522157)

<a id="sym-1526217"></a>

## FShaderCodeLibrary::ContainsShaderCode

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 255 · prototype

```
bool FShaderCodeLibrary::ContainsShaderCode(const FShaderHash & Hash,const FString & LogicalLibraryName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522158)

<a id="sym-1526218"></a>

## FShaderCodeLibrary::LoadResource

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 257 · prototype

```
TRefCountPtr<FShaderMapResource> FShaderCodeLibrary::LoadResource(const FShaderHash & Hash,FArchive * Ar)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522159)

<a id="sym-1526219"></a>

## FShaderCodeLibrary::PreloadShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 259 · prototype

```
bool FShaderCodeLibrary::PreloadShader(const FShaderHash & Hash,FArchive * Ar)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522160)

<a id="sym-1526220"></a>

## FShaderCodeLibrary::ReleasePreloadedShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 260 · prototype

```
bool FShaderCodeLibrary::ReleasePreloadedShader(const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522161)

<a id="sym-1526221"></a>

## FShaderCodeLibrary::CreateVertexShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 262 · prototype

```
FVertexShaderRHIRef FShaderCodeLibrary::CreateVertexShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522162)

<a id="sym-1526222"></a>

## FShaderCodeLibrary::CreatePixelShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 263 · prototype

```
FPixelShaderRHIRef FShaderCodeLibrary::CreatePixelShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522163)

<a id="sym-1526223"></a>

## FShaderCodeLibrary::CreateGeometryShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 264 · prototype

```
FGeometryShaderRHIRef FShaderCodeLibrary::CreateGeometryShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522164)

<a id="sym-1526224"></a>

## FShaderCodeLibrary::CreateComputeShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 265 · prototype

```
FComputeShaderRHIRef FShaderCodeLibrary::CreateComputeShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522165)

<a id="sym-1526225"></a>

## FShaderCodeLibrary::CreateMeshShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 266 · prototype

```
FMeshShaderRHIRef FShaderCodeLibrary::CreateMeshShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522166)

<a id="sym-1526226"></a>

## FShaderCodeLibrary::CreateAmplificationShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 267 · prototype

```
FAmplificationShaderRHIRef FShaderCodeLibrary::CreateAmplificationShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522167)

<a id="sym-1526227"></a>

## FShaderCodeLibrary::CreateRayTracingShader

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 268 · prototype

```
FRayTracingShaderRHIRef FShaderCodeLibrary::CreateRayTracingShader(EShaderPlatform Platform,const FShaderHash & Hash,EShaderFrequency Frequency)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522168)

<a id="sym-1526228"></a>

## FShaderCodeLibrary::GetShaderCount

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 271 · prototype

```
uint32 FShaderCodeLibrary::GetShaderCount(void)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522169)

Комментарий исходника

```
Total number of shader entries in the library
```

<a id="sym-1526229"></a>

## FShaderCodeLibrary::GetRuntimeShaderPlatform

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 274 · prototype

```
EShaderPlatform FShaderCodeLibrary::GetRuntimeShaderPlatform(void)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522170)

Комментарий исходника

```
The shader platform that the library manages - at runtime this will only be one
```

<a id="sym-1526230"></a>

## FShaderCodeLibrary::SafeAssignHash

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 277 · prototype

```
void FShaderCodeLibrary::SafeAssignHash(FRHIShader * InShader,const FShaderHash & Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522196)

Комментарий исходника

```
Safely assign the hash to a shader object
```

<a id="sym-1526231"></a>

## FShaderCodeLibrary::RegisterSharedShaderCodeRequestDelegate_Handle

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 280 · prototype

```
FDelegateHandle FShaderCodeLibrary::RegisterSharedShaderCodeRequestDelegate_Handle(const FSharedShaderCodeRequest::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522197)

Комментарий исходника

```
Delegate called whenever shader code is requested.
```

<a id="sym-1526232"></a>

## FShaderCodeLibrary::UnregisterSharedShaderCodeRequestDelegate_Handle

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 281 · prototype

```
void FShaderCodeLibrary::UnregisterSharedShaderCodeRequestDelegate_Handle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522198)

<a id="sym-1526233"></a>

## FShaderCodeLibrary::DontOpenPluginShaderLibraryOnMount

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 284 · prototype

```
void FShaderCodeLibrary::DontOpenPluginShaderLibraryOnMount(const FString & PluginName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522199)

Комментарий исходника

```
Disables opening the specified plugin's shader library on mount
```

<a id="sym-1526234"></a>

## FShaderCodeLibrary::OpenPluginShaderLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 288 · prototype

```
void FShaderCodeLibrary::OpenPluginShaderLibrary(IPlugin & Plugin,bool bMonolithicOnly=true)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522200)

Комментарий исходника

```
Open the plugin's shader library
@param bMonolithicOnly If true, only attempt to open a monolithic library (no chunks) - which is a default behavior for DLC plugins, see FShaderLibraryChunkDataGenerator.
```

<a id="sym-1526235"></a>

## FShaderLibraryCooker::InitForCooking

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 308 · prototype

```
void FShaderLibraryCooker::InitForCooking(bool bNativeFormat,UE::Cook::ICookArtifactReader * CookArtifactReader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522174)

Комментарий исходника

```
Initialize the library cooker
```

<a id="sym-1526236"></a>

## FShaderLibraryCooker::Shutdown

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 310 · prototype

```
void FShaderLibraryCooker::Shutdown()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522175)

Комментарий исходника

```
Shutdown the library cooker
```

<a id="sym-1526237"></a>

## FShaderLibraryCooker::CleanDirectories

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 313 · prototype

```
void FShaderLibraryCooker::CleanDirectories(TArray<FName> const & ShaderFormats)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522176)

Комментарий исходника

```
Clean the cook directories
```

<a id="sym-1526238"></a>

## FShaderLibraryCooker::BeginCookingLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 329 · prototype

```
bool FShaderLibraryCooker::BeginCookingLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522177)

Комментарий исходника

```
Opens a named library for cooking and sets it as the default.

This will place all added shaders & pipelines into the library file with this name.
@param Name is a high level description of the library (usually a project name or "Global")
@return true if successful
```

<a id="sym-1526239"></a>

## FShaderLibraryCooker::EndCookingLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 335 · prototype

```
void FShaderLibraryCooker::EndCookingLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522178)

Комментарий исходника

```
Close a named library.
 For cooking, after this point any AddShaderCode/AddShaderPipeline calls will be invalid until OpenLibrary is called again.
```

<a id="sym-1526240"></a>

## FShaderLibraryCooker::IsShaderLibraryEnabled

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 340 · prototype

```
bool FShaderLibraryCooker::IsShaderLibraryEnabled()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522179)

Комментарий исходника

```
Whether storing shaders in the shader library is enabled
```

<a id="sym-1526241"></a>

## FShaderLibraryCooker::CookShaderFormats

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 343 · prototype

```
void FShaderLibraryCooker::CookShaderFormats(TArray<FShaderFormatDescriptor> const & ShaderFormats)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522180)

Комментарий исходника

```
Specify the shader formats to cook and which ones needs stable keys. Provide an array of FShaderFormatDescriptors
```

<a id="sym-1526242"></a>

## FShaderLibraryCooker::AddShaderCode

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 346 · prototype

```
bool FShaderLibraryCooker::AddShaderCode(EShaderPlatform ShaderPlatform,const FShaderMapResourceCode * Code,const FShaderMapAssetPaths & AssociatedAssets)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522181)

Комментарий исходника

```
At cook time, add shader code to collection
```

<a id="sym-1526243"></a>

## FShaderLibraryCooker::CopyToCompactBinaryAndClear

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 349 · prototype

```
void FShaderLibraryCooker::CopyToCompactBinaryAndClear(FCbWriter & Writer,bool & bOutHasData,bool & bOutRanOutOfRoom,int64 MaxShaderSize)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522182)

Комментарий исходника

```
Called from a CookWorker to send all contents of the ShaderLibrary to the CookDirector
```

<a id="sym-1526244"></a>

## FShaderLibraryCooker::AppendFromCompactBinary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 352 · prototype

```
bool FShaderLibraryCooker::AppendFromCompactBinary(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522183)

Комментарий исходника

```
Called On the CookDirector to receive ShaderLibrary contents from a CookWorker
```

<a id="sym-1526245"></a>

## FShaderLibraryCooker::NeedsShaderStableKeys

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 357 · prototype

```
bool FShaderLibraryCooker::NeedsShaderStableKeys(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522184)

Комментарий исходника

```
We check this early in the callstack to avoid creating a bunch of FName and keys and things we will never save anyway.
Pass the shader platform to check or EShaderPlatform::SP_NumPlatforms to check if any of the registered types require
stable keys.
```

<a id="sym-1526246"></a>

## FShaderLibraryCooker::AddShaderStableKeyValue

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 360 · prototype

```
void FShaderLibraryCooker::AddShaderStableKeyValue(EShaderPlatform ShaderPlatform,FStableShaderKeyAndValue & StableKeyValue)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522185)

Комментарий исходника

```
At cook time, add the human readable key value information
```

<a id="sym-1526247"></a>

## FShaderLibraryCooker::FinishPopulateShaderLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 363 · prototype

```
void FShaderLibraryCooker::FinishPopulateShaderLibrary(const ITargetPlatform * TargetPlatform,FString const & Name,FString const & SandboxDestinationPath,FString const & SandboxMetadataPath,bool bInitializeReferenceTracking=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522188)

Комментарий исходника

```
Finishes collection of data that should be in the named code library. This includes loading data from a previous iterative cook.
```

<a id="sym-1526248"></a>

## FShaderLibraryCooker::UpdateOplogPackages

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 367 · prototype

```
void FShaderLibraryCooker::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522189)

Комментарий исходника

```
Called by the cooker to report which assets are referenced in the current cook or in incrementalcook oplog.
```

<a id="sym-1526249"></a>

## FShaderLibraryCooker::PruneShaderLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 373 · prototype

```
void FShaderLibraryCooker::PruneShaderLibrary(const ITargetPlatform * TargetPlatform,const FString & Name)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522190)

Комментарий исходника

```
Called by the cooker to ask the library to prune the no-longer referenced shaders from its incremental cook library,
called only after UpdateOplogPackages has been called on every platform.
```

<a id="sym-1526250"></a>

## FShaderLibraryCooker::MergeShaderCodeArchive

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 384 · prototype

```
bool FShaderLibraryCooker::MergeShaderCodeArchive(const TArray<FString> & CookedMetadataDirs,const FString & OutputDir,TArray<FString> & OutWrittenFiles)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522191)

Комментарий исходника

```
Given multiple Cooked Metadata directories will attempt to merge the ShaderByteCode and the ShaderStableInfo into the given OutputDir.
It would be expected that the OutputDir is another MetaData directory but this can be any dir.
Sub directories for ShaderLibrarySource and PipelineCaches will be automatically generated.

@param CookedMetadataDirs - the cooked metadata directories to merge the shader archives from
@param OutputDir - where to place the union of the shader archives
@param OutWrittenFiles - full path to all the files written
```

<a id="sym-1526251"></a>

## FShaderLibraryCooker::SaveShaderLibraryWithoutChunking

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 401 · prototype

```
bool FShaderLibraryCooker::SaveShaderLibraryWithoutChunking(const ITargetPlatform * TargetPlatform,FString const & Name,FString const & SandboxDestinationPath,FString const & SandboxMetadataPath,TArray<FString> & PlatformSCLCSVPaths,UE::Cook::EPackagingSystem PackagingSystem,FString & OutErrorMessage,bool & bOutHasData)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522193)

Комментарий исходника

```
Saves collected shader code to a single file per shader platform
When chunking is enabled, this call will not write the shader code, only the SCL.CSV file with the stable shader info.

@param TargetPlatform target platform
@param Name shader library name
@param SandboxDestinationPath where to put the .ushaderbytecode file(s)
@param SandboxMetadataPath path for the metadata (not a part of the build itself, but produced together with the build)
@param PlatformSCLCSVPaths path for where to put the information about the shader hashes
@param PackagingSystem Which packaging system is being used by the project's data build. This impacts
       some internal format storage decisions for ShaderLibraries due to runtime performance requirements.
@param OutErrorMessage used to return the details of the failure (if failed)
@param bOutHasData Reports whether any files were written to PlatformSCLCSVPaths
@return true if successful
```

<a id="sym-1526252"></a>

## FShaderLibraryCooker::SaveShaderLibraryChunk

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 422 · prototype

```
bool FShaderLibraryCooker::SaveShaderLibraryChunk(int32 ChunkId,const TSet<FName> & InPackagesInChunk,const ITargetPlatform * TargetPlatform,const FString & SandboxDestinationPath,const FString & SandboxMetadataPath,UE::Cook::EPackagingSystem PackagingSystem,TArray<FString> & OutChunkFilenames,bool & bOutHasData)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522194)

Комментарий исходника

```
Saves a single chunk of the collected shader code (per shader platform). Does not save SCL.CSV info.
This code path is only called if we're chunking.
FIXME: this function does not write build metadata

@param ChunkId the chunk id
@param InPackagesInChunk packages that belong to the chunk
@param TargetPlatform target platform
@param SandboxDestinationPath where to put the .ushaderbytecode file(s)
@param SandboxMetadataPath path for the metadata (not a part of the build itself, but produced together with the build)
@param PackagingSystem Which packaging system is being used by the project's data build. This impacts
       some internal format storage decisions for ShaderLibraries due to runtime performance requirements.
@param OutChunkFilenames array where the function will append the full paths of the written files
@param bOutHasData Reports whether any files were written to OutChunkFilenames
@return true if successful
```

<a id="sym-1526253"></a>

## FShaderLibraryCooker::DeleteShaderLibraryChunks

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 431 · prototype

```
void FShaderLibraryCooker::DeleteShaderLibraryChunks(const ITargetPlatform * TargetPlatform,const FString & SandboxDestinationPath,const FString & SandboxMetadataPath)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522195)

Комментарий исходника

```
Delete the chunk-specific shaderlibrary files that are still present on disk from a previous incremental cook.
They will be rewritten by SaveShaderLibraryChunk calls.
```

<a id="sym-1526254"></a>

## FShaderLibraryCooker::DumpShaderTypeStats

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 434 · prototype

```
void FShaderLibraryCooker::DumpShaderTypeStats(const FString & DebugInfoPath,const FString & MetaDataPath,TFunctionRef<void (FName AssetName,bool & bImplemented,bool & bOutReferenced,bool & bOutRecooked)> GetCookStatus)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522186)

<a id="sym-1526255"></a>

## FShaderLibraryCooker::CreatePatchLibrary

Source/Runtime/RenderCore/Public/ShaderCodeLibrary.h, строка 438 · prototype

```
bool FShaderLibraryCooker::CreatePatchLibrary(TArray<FString> const & OldMetaDataDirs,FString const & NewMetaDataDir,FString const & OutDir,bool bNativeFormat,bool bNeedsDeterministicOrder)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522187)

Комментарий исходника

```
Create a smaller 'patch' library that only contains data from 'NewMetaDataDir' not contained in any of 'OldMetaDataDirs'
```

<a id="sym-1526256"></a>

## UE::ShaderCompiler::GetBindlessConfiguration

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 51 · prototype

```
ERHIBindlessConfiguration UE::ShaderCompiler::GetBindlessConfiguration(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521651)

<a id="sym-1526257"></a>

## UE::ShaderCompiler::ShouldCompileWithBindlessEnabled

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 53 · prototype

```
bool UE::ShaderCompiler::ShouldCompileWithBindlessEnabled(EShaderPlatform ShaderPlatform,const FShaderCompilerInput & Input)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521655)

<a id="sym-1526258"></a>

## UE::ShaderCompiler::GetBindlessResourcesConfiguration

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 56 · prototype

```
ERHIBindlessConfiguration UE::ShaderCompiler::GetBindlessResourcesConfiguration(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521652)

<a id="sym-1526259"></a>

## UE::ShaderCompiler::GetBindlessSamplersConfiguration

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 59 · prototype

```
ERHIBindlessConfiguration UE::ShaderCompiler::GetBindlessSamplersConfiguration(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521653)

<a id="sym-1526260"></a>

## GetBuildMachineArtifactBasePath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 63 · prototype

```
const FString & GetBuildMachineArtifactBasePath()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521660)

Комментарий исходника

```
Returns the path where shader compilation related artifacts should be stored when running on a build machine
```

<a id="sym-1526261"></a>

## GetShaderDebugInfoPath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 66 · prototype

```
const FString & GetShaderDebugInfoPath()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521661)

Комментарий исходника

```
Returns the base path where any shader debug information should be written to
```

<a id="sym-1526262"></a>

## ShouldGenerateShaderSymbols

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 69 · prototype

```
bool ShouldGenerateShaderSymbols(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521656)

Комментарий исходника

```
Returns true if shader symbols should be kept for a given platform.
```

<a id="sym-1526263"></a>

## ShouldGenerateShaderSymbolsInfo

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 72 · prototype

```
bool ShouldGenerateShaderSymbolsInfo(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521657)

Комментарий исходника

```
Returns true if shader symbol minimal info files should be generated for a given platform.
```

<a id="sym-1526264"></a>

## ShouldWriteShaderSymbols

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 75 · prototype

```
bool ShouldWriteShaderSymbols(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521658)

Комментарий исходника

```
Returns true if shader symbols should be exported to separate files for a given platform.
```

<a id="sym-1526265"></a>

## GetShaderSymbolPathOverride

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 78 · prototype

```
bool GetShaderSymbolPathOverride(FString & OutPathOverride,FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521662)

Комментарий исходника

```
Returns true if the shader symbol path is overridden and OutPathOverride contains the override path.
```

<a id="sym-1526266"></a>

## GetShaderFileNameOverride

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 83 · prototype

```
bool GetShaderFileNameOverride(FString & OutFileNameOverride,const TCHAR * Cvar,FName ShaderFormat,FName PlatformName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521663)

Комментарий исходника

```
Returns true if the shader file name is overridden by the Cvar and OutFileNameOverride contains the override filename.
ShaderFormat used for format specific cvar, PlatformName used for {Platform} string substitution, if requested.
Returns false otherwise and leaves OutFileNameOverride unchanged
```

<a id="sym-1526267"></a>

## ShouldAllowUniqueShaderSymbols

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 86 · prototype

```
bool ShouldAllowUniqueShaderSymbols(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521659)

Комментарий исходника

```
Returns true if (external) shader symbols should be specific to each shader rather than be de-duplicated.
```

<a id="sym-1526268"></a>

## GetWriteShaderSymbolsOptions

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 96 · prototype

```
EWriteShaderSymbols GetWriteShaderSymbolsOptions(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521664)

Комментарий исходника

```
Returns true if shaders should be combined into a single zip file instead of individual files.
```

<a id="sym-1526269"></a>

## ShouldEnableExtraShaderData

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 99 · prototype

```
bool ShouldEnableExtraShaderData(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521665)

Комментарий исходника

```
Returns true if the user wants more runtime shader data (names, extra info)
```

<a id="sym-1526270"></a>

## ShouldOptimizeShaders

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 101 · prototype

```
bool ShouldOptimizeShaders(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521666)

<a id="sym-1526271"></a>

## AllowShaderCompiling

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 104 · prototype

```
bool AllowShaderCompiling()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521667)

Комментарий исходника

```
Returns true is shader compiling is allowed
```

<a id="sym-1526272"></a>

## AllowGlobalShaderLoad

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 107 · prototype

```
bool AllowGlobalShaderLoad()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521668)

Комментарий исходника

```
Returns true if the global shader cache should be loaded (and potentially compiled if allowed/needed
```

<a id="sym-1526273"></a>

## LexFromString

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 120 · prototype

```
void LexFromString(ECompilerFlags & OutValue,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521846)

<a id="sym-1526274"></a>

## LexToString

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 121 · prototype

```
const TCHAR * LexToString(ECompilerFlags InValue)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521847)

<a id="sym-1526275"></a>

## FShaderCompilerResourceTable::FShaderCompilerResourceTable

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 149 · function

```
FShaderCompilerResourceTable::FShaderCompilerResourceTable()
```

AST · строки 149–153

```
150 Инициализирует — : ResourceTableBits(0) , MaxBoundResourceTable(0)
152 Пустое тело функции.
```

<a id="sym-1526276"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 176 · function

```
FArchive & operator <<(FArchive & Ar,FExtraShaderCompilerSettings & StatsSettings)
```

Границы Ctags · строки 176–181

```
179 Возвращает Ar << StatsSettings.bExtractShaderSource << StatsSettings.OfflineCompilerPath << StatsSettings.OfflineCompiler << StatsSettings.GPUTarget << StatsSettings.bDumpAll << StatsSettings.bSaveCompilerStatsFiles << StatsSettings.bMobileMultiView
```

<a id="sym-1526277"></a>

## FShaderCompilerInput::DumpDebugInfoEnabled

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 287 · function

```
bool FShaderCompilerInput::DumpDebugInfoEnabled() const
```

AST · строки 287–290

```
289 Возвращает DumpDebugInfoPath != TEXT("") && IFileManager::Get().DirectoryExists(*DumpDebugInfoPath)
```

<a id="sym-1526278"></a>

## FShaderCompilerInput::NeedsOriginalShaderSource

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 292 · function

```
bool FShaderCompilerInput::NeedsOriginalShaderSource() const
```

AST · строки 292–295

```
294 Возвращает DumpDebugInfoEnabled() || ExtraSettings.bExtractShaderSource
```

<a id="sym-1526279"></a>

## FShaderCompilerInput::GenerateShaderName

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 298 · function

```
FString FShaderCompilerInput::GenerateShaderName() const
```

AST · строки 298–312

```
300 Объявляет — FString Name;
302 Если (DebugGroupName == TEXT("Global"))
304   Записывает в Name значение VirtualSourceFilePath + TEXT("|") + EntryPointName
306 Иначе
308   Записывает в Name значение DebugGroupName + TEXT(":") + VirtualSourceFilePath + TEXT("|") + EntryPointName
311 Возвращает Name
```

<a id="sym-1526280"></a>

## FShaderCompilerInput::GetSourceFilenameView

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 314 · function

```
FStringView FShaderCompilerInput::GetSourceFilenameView() const
```

Возвращает результат FPathViews::GetCleanFilename с аргументами VirtualSourceFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает FPathViews::GetCleanFilename(VirtualSourceFilePath)
```

<a id="sym-1526281"></a>

## FShaderCompilerInput::GetSourceFilename

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 319 · function

```
FString FShaderCompilerInput::GetSourceFilename() const
```

Возвращает результат FPaths::GetCleanFilename с аргументами VirtualSourceFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает FPaths::GetCleanFilename(VirtualSourceFilePath)
```

<a id="sym-1526282"></a>

## FShaderCompilerInput::GenerateDebugInfo

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 326 · function

```
FString FShaderCompilerInput::GenerateDebugInfo() const
```

AST · строки 326–329

```
328 Возвращает Environment.CompilerFlags.Contains(CFLAG_GenerateSymbolsInfo) ? DebugGroupName : FString()
```

<a id="sym-1526283"></a>

## FShaderCompilerInput::GatherSharedInputs

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 331 · function

```
void FShaderCompilerInput::GatherSharedInputs(TArray<TRefCountPtr<FSharedShaderCompilerEnvironment>> & SharedEnvironments,TArray<const FShaderParametersMetadata * > & ParametersStructures)
```

AST · строки 331–346

```
335 Вызывает check(!SharedEnvironment || SharedEnvironment->IncludeVirtualPathToSharedContentsMap.Num() == 0)
337 Если (SharedEnvironment)
339   Вызывает SharedEnvironments.AddUnique(SharedEnvironment)
342 Если (RootParametersStructure)
344   Вызывает ParametersStructures.AddUnique(RootParametersStructure)
```

<a id="sym-1526284"></a>

## FShaderCompilerInput::SerializeSharedInputs

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 348 · function

```
void FShaderCompilerInput::SerializeSharedInputs(FArchive & Ar,const TArray<TRefCountPtr<FSharedShaderCompilerEnvironment>> & SharedEnvironments,const TArray<const FShaderParametersMetadata * > & ParametersStructures)
```

AST · строки 348–362

```
350 Вызывает check(Ar.IsSaving())
352 Объявляет — int32 SharedEnvironmentIndex = SharedEnvironments.Find(SharedEnvironment);
353 Операция — Ar << SharedEnvironmentIndex
355 Объявляет — int32 ShaderParameterStructureIndex = INDEX_NONE;
356 Если (RootParametersStructure)
358   Записывает в ShaderParameterStructureIndex значение ParametersStructures.Find(RootParametersStructure)
359   Вызывает check(ShaderParameterStructureIndex != INDEX_NONE)
361 Операция — Ar << ShaderParameterStructureIndex
```

<a id="sym-1526285"></a>

## FShaderCompilerInput::DeserializeSharedInputs

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 364 · function

```
void FShaderCompilerInput::DeserializeSharedInputs(FArchive & Ar,const TArray<FShaderCompilerEnvironment> & SharedEnvironments,const TArray<TUniquePtr<FShaderParametersMetadata>> & ShaderParameterStructures)
```

AST · строки 364–385

```
369 Вызывает check(Ar.IsLoading())
371 Объявляет — int32 SharedEnvironmentIndex = 0;
372 Операция — Ar << SharedEnvironmentIndex
374 Если (SharedEnvironments.IsValidIndex(SharedEnvironmentIndex))
376   Вызывает Environment.Merge(SharedEnvironments[SharedEnvironmentIndex])
379 Объявляет — int32 ShaderParameterStructureIndex = INDEX_NONE;
380 Операция — Ar << ShaderParameterStructureIndex
381 Если (ShaderParameterStructureIndex != INDEX_NONE)
383   Записывает в RootParametersStructure значение ShaderParameterStructures[ShaderParameterStructureIndex].Get()
```

<a id="sym-1526286"></a>

## FShaderCompilerInput::IsRayTracingShader

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 389 · function

```
bool FShaderCompilerInput::IsRayTracingShader() const
```

AST · строки 389–392

```
391 Возвращает IsRayTracingShaderFrequency(Target.GetFrequency())
```

<a id="sym-1526287"></a>

## FShaderCompilerInput::IsWorkGraphShader

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 394 · function

```
bool FShaderCompilerInput::IsWorkGraphShader() const
```

AST · строки 394–397

```
396 Возвращает IsWorkGraphShaderFrequency(Target.GetFrequency())
```

<a id="sym-1526288"></a>

## FShaderCompilerInput::ShouldUseStableConstantBuffer

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 399 · function

```
bool FShaderCompilerInput::ShouldUseStableConstantBuffer() const
```

AST · строки 399–409

```
403 Если (IsRayTracingShader())
405   Возвращает false
408 Возвращает RootParametersStructure != nullptr
```

<a id="sym-1526289"></a>

## FShaderCompilerInput::IsBindlessEnabled

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 411 · function

```
bool FShaderCompilerInput::IsBindlessEnabled() const
```

AST · строки 411–414

```
413 Возвращает bBindlessEnabled
```

<a id="sym-1526290"></a>

## FShaderCompilerInput::GetOrCreateShaderDebugInfoPath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 417 · prototype

```
FString FShaderCompilerInput::GetOrCreateShaderDebugInfoPath() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521797)

Комментарий исходника

```
Returns the shader debug info path for this shader compiler input and create the directory if it doesn't exist yet.
```

<a id="sym-1526291"></a>

## FShaderCompilerError::FShaderCompilerError

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 423 · function

```
FShaderCompilerError::FShaderCompilerError(const TCHAR * InStrippedErrorMessage=TEXT (""))
```

AST · строки 423–425

```
424 Инициализирует — : StrippedErrorMessage(InStrippedErrorMessage)
425 Пустое тело функции.
```

<a id="sym-1526292"></a>

## FShaderCompilerError::FShaderCompilerError

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 427 · function

```
FShaderCompilerError::FShaderCompilerError(const TCHAR * InVirtualFilePath,const TCHAR * InLineString,const TCHAR * InStrippedErrorMessage)
```

AST · строки 427–433

```
428 Инициализирует — : ErrorVirtualFilePath(InVirtualFilePath) , ErrorLineString(InLineString) , StrippedErrorMessage(InStrippedErrorMessage) , HighlightedLine(TEXT("")) , HighlightedLineMarker(TEXT(""))
433 Пустое тело функции.
```

<a id="sym-1526293"></a>

## FShaderCompilerError::FShaderCompilerError

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 435 · function

```
FShaderCompilerError::FShaderCompilerError(FString && InStrippedErrorMessage)
```

AST · строки 435–437

```
436 Инициализирует — : StrippedErrorMessage(MoveTemp(InStrippedErrorMessage))
437 Пустое тело функции.
```

<a id="sym-1526294"></a>

## FShaderCompilerError::FShaderCompilerError

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 439 · function

```
FShaderCompilerError::FShaderCompilerError(FString && InStrippedErrorMessage,FString && InHighlightedLine,FString && InHighlightedLineMarker)
```

AST · строки 439–443

```
440 Инициализирует — : StrippedErrorMessage(MoveTemp(InStrippedErrorMessage)) , HighlightedLine(MoveTemp(InHighlightedLine)) , HighlightedLineMarker(MoveTemp(InHighlightedLineMarker))
443 Пустое тело функции.
```

<a id="sym-1526295"></a>

## FShaderCompilerError::GetErrorStringWithSourceLocation

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 452 · prototype

```
FString FShaderCompilerError::GetErrorStringWithSourceLocation() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521798)

Комментарий исходника

```
Returns the error message with source file and source line (if present), as well as a line marker separated with a LINE_TERMINATOR.
```

<a id="sym-1526296"></a>

## FShaderCompilerError::GetErrorStringWithLineMarker

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 455 · prototype

```
FString FShaderCompilerError::GetErrorStringWithLineMarker() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521799)

Комментарий исходника

```
Returns the error message with source file and source line (if present), as well as a line marker separated with a LINE_TERMINATOR.
```

<a id="sym-1526297"></a>

## FShaderCompilerError::GetErrorString

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 458 · prototype

```
FString FShaderCompilerError::GetErrorString(bool bOmitLineMarker=false) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521800)

Комментарий исходника

```
Returns the error message with source file and source line (if present).
```

<a id="sym-1526298"></a>

## FShaderCompilerError::HasLineMarker

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 466 · function

```
bool FShaderCompilerError::HasLineMarker() const
```

AST · строки 466–469

```
468 Возвращает !HighlightedLine.IsEmpty() && !HighlightedLineMarker.IsEmpty()
```

<a id="sym-1526299"></a>

## FShaderCompilerError::ExtractSourceLocation

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 472 · prototype

```
bool FShaderCompilerError::ExtractSourceLocation()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521802)

Комментарий исходника

```
Extracts the file path and source line from StrippedErrorMessage to ErrorVirtualFilePath and ErrorLineString.
```

<a id="sym-1526300"></a>

## FShaderCompilerError::ExtractSourceLocations

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 476 · prototype

```
void FShaderCompilerError::ExtractSourceLocations(TArray<FShaderCompilerError> & InOutErrors)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521804)

Комментарий исходника

```
Extracts the file path and source line for each error from the error message. Propagates highlighted line and marker to
all errors pertaining to the same source location.
```

<a id="sym-1526301"></a>

## FShaderCompilerError::GetShaderSourceFilePath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 479 · prototype

```
FString FShaderCompilerError::GetShaderSourceFilePath(TArray<FShaderCompilerError> * InOutErrors=nullptr) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521805)

Комментарий исходника

```
Returns the path of the underlying source file relative to the process base dir.
```

<a id="sym-1526302"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 481 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompilerError & Error)
```

Границы Ctags · строки 481–484

```
483 Возвращает Ar << Error.ErrorVirtualFilePath << Error.ErrorLineString << Error.StrippedErrorMessage << Error.HighlightedLine << Error.HighlightedLineMarker
```

<a id="sym-1526303"></a>

## FShaderCompilerOutput::FShaderCompilerOutput

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 493 · function

```
FShaderCompilerOutput::FShaderCompilerOutput()
```

AST · строки 493–505

```
494 Инициализирует — : NumInstructions(0) , NumTextureSamplers(0) , CompileTime(0.0) , PreprocessTime(0.0) , bSucceeded(false) , bSupportsQueryingUsedAttributes(false) , bSerializingForCache(false) , bInterpolatorRemovalFailed(false) , bForceDumpDebugInfo(false) , bForceLogDiagnosticMessages(false)
504 Пустое тело функции.
```

<a id="sym-1526304"></a>

## FShaderCompilerOutput::GenerateOutputHash

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 563 · prototype

```
void FShaderCompilerOutput::GenerateOutputHash()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521706)

Комментарий исходника

```
Generates OutputHash from the compiler output.
```

<a id="sym-1526305"></a>

## FShaderCompilerOutput::CompressOutput

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 566 · prototype

```
void FShaderCompilerOutput::CompressOutput(FName ShaderCompressionFormat,FOodleDataCompression::ECompressor OodleCompressor,FOodleDataCompression::ECompressionLevel OodleLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521707)

Комментарий исходника

```
Calls GenerateOutputHash() before the compression, replaces FShaderCode with the compressed data (if compression result was smaller).
```

<a id="sym-1526306"></a>

## FShaderCompilerOutput::SerializeShaderCodeValidation

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 569 · prototype

```
void FShaderCompilerOutput::SerializeShaderCodeValidation()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521708)

Комментарий исходника

```
Add optional data in ShaderCode to perform additional shader input validation at runtime
```

<a id="sym-1526307"></a>

## FShaderCompilerOutput::SerializeShaderDiagnosticData

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 572 · prototype

```
void FShaderCompilerOutput::SerializeShaderDiagnosticData()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521713)

Комментарий исходника

```
Add optional diagnostic data in ShaderCode to perform assert translation at runtime
```

<a id="sym-1526308"></a>

## FShaderCompilerOutput::AddErrorf

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 575 · function

```
void FShaderCompilerOutput::AddErrorf(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 575–578

```
577 Вызывает Errors.Emplace(FString::Printf(Fmt, Args...))
```

<a id="sym-1526309"></a>

## FShaderCompilerOutput::AddStatistic

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 581 · function

```
void FShaderCompilerOutput::AddStatistic(const TCHAR * Name,TValue Value,FGenericShaderStat::EFlags Flags=FGenericShaderStat::EFlags::None,FName TagName=NAME_None)
```

AST · строки 581–606

```
586 Объявляет — FName StatName(Name);
587 Объявляет — FGenericShaderStat* Stat = nullptr;
588 Перебор — for (FGenericShaderStat& ExistingStat : ShaderStatistics)
590   Если (ExistingStat.StatName == StatName)
592     Записывает в Stat значение &ExistingStat
593     Выходит из ближайшего цикла или switch — break;
597 Если (!Stat)
599   Записывает в Stat значение &ShaderStatistics.AddZeroed_GetRef()
600   Записывает в Stat->StatName значение StatName
603 Записывает в Stat->Value значение FShaderStatVariant(TInPlaceType<TValue>(), Value)
604 Записывает в Stat->Flags значение Flags
605 Записывает в Stat->TagName значение TagName
```

<a id="sym-1526310"></a>

## FShaderCompilerOutput::GetFinalizedCodeResource

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 608 · function

```
const FShaderCodeResource & FShaderCompilerOutput::GetFinalizedCodeResource() const
```

Границы Ctags · строки 608–611

```
610 Возвращает ShaderCode.GetFinalizedResource(Target.GetFrequency(), OutputHash)
```

<a id="sym-1526311"></a>

## FShaderCompilerOutput::SetCodeFromResource

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 613 · function

```
void FShaderCompilerOutput::SetCodeFromResource(FShaderCodeResource && Resource)
```

AST · строки 613–616

```
615 Возвращает ShaderCode.SetFromResource(MoveTemp(Resource))
```

<a id="sym-1526312"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 619 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompilerOutput & Output)
```

Границы Ctags · строки 619–650

```
622 Операция — Ar << Output.ParameterMap
623 Операция — Ar << Output.Target
624 Операция — Ar << Output.bSerializingForCache
625 Если (!Output.bSerializingForCache)
628   Операция — Ar << Output.Errors
629   Операция — Ar << Output.ShaderCode
630   Операция — Ar << Output.ValidateInputHash
631   Операция — Ar << Output.CompileTime
633 Операция — Ar << Output.bInterpolatorRemovalFailed
634 Операция — Ar << Output.bForceDumpDebugInfo
635 Операция — Ar << Output.bForceLogDiagnosticMessages
636 Операция — Ar << Output.OutputHash
637 Операция — Ar << Output.NumInstructions
638 Операция — Ar << Output.NumTextureSamplers
639 Операция — Ar << Output.bSucceeded
640 Операция — Ar << Output.ModifiedShaderSource
641 Операция — Ar << Output.ModifiedEntryPointName
642 Операция — Ar << Output.ShaderStatistics
649 Возвращает Ar
```

<a id="sym-1526313"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 671 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompileWorkerDiagnostics & Output)
```

Границы Ctags · строки 671–675

```
673 Операция — Ar << Output.ErrorCode << Output.EntryPointTimestamp << Output.BatchPreparationTime << Output.BatchProcessTime << Output.BatchIndex
674 Возвращает Ar
```

<a id="sym-1526314"></a>

## HandleShaderCompileException

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 679 · prototype

```
int HandleShaderCompileException(Windows::LPEXCEPTION_POINTERS Info,FString & OutExMsg,FString & OutCallStack)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521720)

<a id="sym-1526315"></a>

## FindShaderFormat

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 681 · prototype

```
const IShaderFormat * FindShaderFormat(FName Format,const TArray<const IShaderFormat * > & ShaderFormats)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521718)

<a id="sym-1526316"></a>

## PreprocessShader

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 684 · prototype

```
bool PreprocessShader(FShaderCommonCompileJob * Job)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521729)

Комментарий исходника

```
Executes preprocessing for the given job, if the job is marked to be preprocessed independently prior to compilation.
```

<a id="sym-1526317"></a>

## CompileShader

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 685 · prototype

```
void CompileShader(const TArray<const IShaderFormat * > & ShaderFormats,FShaderCompileJob & Job,int32 * CompileCount=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521731)

<a id="sym-1526318"></a>

## CompileShaderPipeline

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 686 · prototype

```
void CompileShaderPipeline(const TArray<const IShaderFormat * > & ShaderFormats,FShaderPipelineCompileJob * PipelineJob,int32 * CompileCount=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521735)

<a id="sym-1526319"></a>

## CheckVirtualShaderFilePath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 693 · prototype

```
bool CheckVirtualShaderFilePath(FStringView VirtualPath,TArray<FShaderCompilerError> * CompileErrors=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521716)

Комментарий исходника

```
Validates the format of a virtual shader file path.
Meant to be use as such: check(CheckVirtualShaderFilePath(VirtualFilePath));
CompileErrors output array is optional. If this is non-null, all validation errors are returned to this array instead of logging them to LogShaders.
```

<a id="sym-1526320"></a>

## FixupShaderFilePath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 698 · prototype

```
void FixupShaderFilePath(FString & VirtualFilePath,EShaderPlatform ShaderPlatform,const FName * ShaderPlatformName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521747)

Комментарий исходника

```
Fixes up the given virtual file path (substituting virtual platform path/autogen path for the given platform)
```

<a id="sym-1526321"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 705 · prototype

```
ENUM_CLASS_FLAGS(EConvertAndStripFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1526322"></a>

## ShaderConvertAndStripComments

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 709 · prototype

```
void ShaderConvertAndStripComments(const FString & ShaderSource,TArray<ANSICHAR> & OutStripped,EConvertAndStripFlags Flags=EConvertAndStripFlags::None)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521751)

Комментарий исходника

```
Utility function to strip comments and convert source to ANSI, useful for preprocessing
```

<a id="sym-1526323"></a>

## LoadShaderSourceFile

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 717 · prototype

```
bool LoadShaderSourceFile(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FString * OutFileContents,TArray<FShaderCompilerError> * OutCompileErrors,const FName * ShaderPlatformName=nullptr,FShaderSharedAnsiStringPtr * OutStrippedContents=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521755)

Комментарий исходника

```
Loads the shader file with the given name.
@param VirtualFilePath - The virtual path of shader file to load.
@param OutFileContents - If true is returned, will contain the contents of the shader file. Can be null.
@return True if the file was successfully loaded.
```

<a id="sym-1526324"></a>

## LoadCachedShaderSourceFile

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 719 · prototype

```
bool LoadCachedShaderSourceFile(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FShaderSharedStringPtr * OutFileContents,TArray<FShaderCompilerError> * OutCompileErrors,const FName * ShaderPlatformName=nullptr,FShaderSharedAnsiStringPtr * OutStrippedContents=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521752)

<a id="sym-1526325"></a>

## FShaderPreprocessDependency::EqualsPathInSource

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 732 · function

```
bool FShaderPreprocessDependency::EqualsPathInSource(const ANSICHAR * InPathInSource,int32 InPathInSourceLen,FShaderHash InPathInSourceHash,const ANSICHAR * InParentPath) const
```

AST · строки 732–740

```
736 Возвращает PathInSourceHash == InPathInSourceHash && (PathInSource[0] == '/' || !FCStringAnsi::Stricmp(ParentPath.GetData(), InParentPath)) && !FCStringAnsi::Strncmp(PathInSource.GetData(), InPathInSource, InPathInSourceLen)
```

<a id="sym-1526326"></a>

## FShaderPreprocessDependency::EqualsResultPath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 742 · function

```
bool FShaderPreprocessDependency::EqualsResultPath(const FString & InResultPath,uint32 InResultPathHash) const
```

AST · строки 742–745

```
744 Возвращает (ResultPathHash == InResultPathHash) && InResultPath.Equals(ResultPath.GetData(), ESearchCase::IgnoreCase)
```

<a id="sym-1526327"></a>

## FShaderPreprocessDependency::EqualsResultPath

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 747 · function

```
bool FShaderPreprocessDependency::EqualsResultPath(const ANSICHAR * InResultPath,uint32 InResultPathHash) const
```

AST · строки 747–750

```
749 Возвращает (ResultPathHash == InResultPathHash) && !FCStringAnsi::Stricmp(ResultPath.GetData(), InResultPath)
```

<a id="sym-1526328"></a>

## GetShaderPreprocessDependencies

Source/Runtime/RenderCore/Public/ShaderCompilerCore.h, строка 795 · prototype

```
bool GetShaderPreprocessDependencies(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FShaderPreprocessDependenciesShared & OutDependencies)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521766)

Комментарий исходника

```
Utility function that returns a root shader file plus all non-platform include dependencies in a single batch call, useful for preprocessing.
```

<a id="sym-1526329"></a>

## FShaderMapCompileResults::FShaderMapCompileResults

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 25 · function

```
FShaderMapCompileResults::FShaderMapCompileResults()
```

AST · строки 25–30

```
25 Инициализирует — : bAllJobsSucceeded(true), bSkipResultProcessing(false), TimeStarted(FPlatformTime::Seconds()), bIsHung(false)
30 Пустое тело функции.
```

<a id="sym-1526330"></a>

## FShaderMapCompileResults::CheckIfHung

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 32 · prototype

```
void FShaderMapCompileResults::CheckIfHung()
```

Реализация для этой записи пока не установлена.

<a id="sym-1526331"></a>

## FShaderJobCacheRef::Clear

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 69 · function

```
void FShaderJobCacheRef::Clear()
```

AST · строки 69–74

```
71 Записывает в Block значение nullptr
72 Записывает в IndexInBlock значение INDEX_NONE
73 Записывает в DuplicateIndex значение INDEX_NONE
```

<a id="sym-1526332"></a>

## LexToString

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 117 · prototype

```
const TCHAR * LexToString(EShaderCompileJobStatus Status)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521817)

<a id="sym-1526333"></a>

## LexToString

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 118 · prototype

```
const TCHAR * LexToString(EShaderCompileJobCompletionMethod Method)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521818)

<a id="sym-1526334"></a>

## FShaderCompileJobStatus::Reset

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 123 · function

```
void FShaderCompileJobStatus::Reset()
```

AST · строки 123–130

```
126 Вызывает Status.store(EShaderCompileJobStatus::Unset)
127 Вызывает CompletionMethod.store(EShaderCompileJobCompletionMethod::Unset)
129 Записывает в InputHash значение nullptr
```

<a id="sym-1526335"></a>

## FShaderCompileJobStatus::IsCompleted

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 133 · function

```
bool FShaderCompileJobStatus::IsCompleted() const
```

AST · строки 133–139

```
135 Объявляет — EShaderCompileJobStatus LocalStatus = GetStatus();
136 Возвращает (LocalStatus == EShaderCompileJobStatus::Completed) || (LocalStatus == EShaderCompileJobStatus::Released)
```

<a id="sym-1526336"></a>

## FShaderCompileJobStatus::WasCompilationSkipped

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 142 · function

```
bool FShaderCompileJobStatus::WasCompilationSkipped() const
```

AST · строки 142–154

```
144 Объявляет — EShaderCompileJobStatus LocalStatus = GetStatus();
145 Объявляет — EShaderCompileJobCompletionMethod LocalCompletionMethod = GetCompletionMethod();
146 Объявляет — bool bIsCompleted = IsCompleted();
148 Возвращает (LocalStatus == EShaderCompileJobStatus::Skipped) || (bIsCompleted && (LocalCompletionMethod == EShaderCompileJobCompletionMethod::Duplicate || LocalCompletionMethod == EShaderCompileJobCompletionMethod::CacheHit || LocalCompletionMethod == EShaderCompileJobCompletionMethod::DdcHit))
```

<a id="sym-1526337"></a>

## FShaderCompileJobStatus::SetStatus

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 156 · function

```
void FShaderCompileJobStatus::SetStatus(EShaderCompileJobStatus InStatus)
```

Передаёт управление Status.store с аргументами InStatus. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Status.store(InStatus)
```

<a id="sym-1526338"></a>

## FShaderCompileJobStatus::SetStatus

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 161 · function

```
void FShaderCompileJobStatus::SetStatus(EShaderCompileJobStatus InStatus,EShaderCompileJobCompletionMethod InCompletionMethod)
```

AST · строки 161–165

```
163 Вызывает SetCompletionMethod(InCompletionMethod)
164 Вызывает SetStatus(InStatus)
```

<a id="sym-1526339"></a>

## FShaderCompileJobStatus::SetCompletionMethod

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 167 · function

```
void FShaderCompileJobStatus::SetCompletionMethod(EShaderCompileJobCompletionMethod InCompletionMethod)
```

Передаёт управление CompletionMethod.store с аргументами InCompletionMethod. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает CompletionMethod.store(InCompletionMethod)
```

<a id="sym-1526340"></a>

## FShaderCompileJobStatus::GetCompletionMethod

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 172 · function

```
EShaderCompileJobCompletionMethod FShaderCompileJobStatus::GetCompletionMethod() const
```

Возвращает результат CompletionMethod.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает CompletionMethod.load()
```

<a id="sym-1526341"></a>

## FShaderCompileJobStatus::GetStatus

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 177 · function

```
EShaderCompileJobStatus FShaderCompileJobStatus::GetStatus() const
```

Возвращает результат Status.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Status.load()
```

<a id="sym-1526342"></a>

## FShaderCompileJobStatus::SetInputHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 182 · function

```
void FShaderCompileJobStatus::SetInputHash(const FShaderCompilerInputHash * InInputHash)
```

Выполняет присваивание InputHash из InInputHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в InputHash значение InInputHash
```

<a id="sym-1526343"></a>

## FShaderCompileJobStatus::GetInputHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 187 · function

```
const FShaderCompilerInputHash & FShaderCompileJobStatus::GetInputHash() const
```

Границы Ctags · строки 187–190

```
189 Возвращает InputHash ? *InputHash : FShaderCompilerInputHash::Zero
```

<a id="sym-1526344"></a>

## FShaderCommonCompileJob::UpdateInputHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 261 · function

```
void FShaderCommonCompileJob::UpdateInputHash()
```

AST · строки 261–266

```
263 Операция — (void)GetInputHash()
264 Вызывает check(bInputHashSet)
265 Вызывает JobStatusPtr->SetInputHash(&InputHash)
```

<a id="sym-1526345"></a>

## FShaderCommonCompileJob::UpdateStatus

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 268 · function

```
void FShaderCommonCompileJob::UpdateStatus(EShaderCompileJobStatus NewStatus)
```

Передаёт управление JobStatusPtr->SetStatus с аргументами NewStatus. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает JobStatusPtr->SetStatus(NewStatus)
```

<a id="sym-1526346"></a>

## FShaderCommonCompileJob::UpdateStatus

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 273 · function

```
void FShaderCommonCompileJob::UpdateStatus(EShaderCompileJobStatus InStatus,EShaderCompileJobCompletionMethod InCompletionMethod)
```

AST · строки 273–285

```
277 Если (InCompletionMethod != EShaderCompileJobCompletionMethod::Unset)
279   Вызывает JobStatusPtr->SetStatus(InStatus, InCompletionMethod)
281 Иначе
283   Вызывает JobStatusPtr->SetStatus(InStatus)
```

<a id="sym-1526347"></a>

## FShaderCommonCompileJob::GetStatus

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 287 · function

```
EShaderCompileJobStatus FShaderCommonCompileJob::GetStatus() const
```

Возвращает результат JobStatusPtr->GetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает JobStatusPtr->GetStatus()
```

<a id="sym-1526348"></a>

## FShaderCommonCompileJob::AddRef

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 292 · function

```
uint32 FShaderCommonCompileJob::AddRef() const
```

AST · строки 292–295

```
294 Возвращает uint32(NumRefs.Increment())
```

<a id="sym-1526349"></a>

## FShaderCommonCompileJob::Release

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 297 · function

```
uint32 FShaderCommonCompileJob::Release() const
```

AST · строки 297–305

```
299 Объявляет — uint32 Refs = uint32(NumRefs.Decrement());
300 Если (Refs == 0)
302   Вызывает Destroy()
304 Возвращает Refs
```

<a id="sym-1526350"></a>

## FShaderCommonCompileJob::GetRefCount

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 306 · function

```
uint32 FShaderCommonCompileJob::GetRefCount() const
```

AST · строки 306–309

```
308 Возвращает uint32(NumRefs.GetValue())
```

<a id="sym-1526351"></a>

## FShaderCommonCompileJob::GetInputHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 312 · function

```
FShaderCompilerInputHash FShaderCommonCompileJob::GetInputHash()
```

Возвращает результат FShaderCompilerInputHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает FShaderCompilerInputHash()
```

<a id="sym-1526352"></a>

## FShaderCommonCompileJob::SerializeOutput

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 315 · function

```
void FShaderCommonCompileJob::SerializeOutput(FShaderCacheSerializeContext & Ctx)
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-1526353"></a>

## FShaderCommonCompileJob::AppendDiagnostics

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 318 · prototype

```
void FShaderCommonCompileJob::AppendDiagnostics(FString & OutDiagnostics,int32 InJobIndex,int32 InNumJobs,const TCHAR * Indentation=nullptr) const
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1526354"></a>

## FShaderCommonCompileJob::GetSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 320 · prototype

```
FShaderCompileJob * FShaderCommonCompileJob::GetSingleShaderJob()
```

[Разбор связанной реализации](symbols-1527.md#sym-1526400)

<a id="sym-1526355"></a>

## FShaderCommonCompileJob::GetSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 321 · prototype

```
const FShaderCompileJob * FShaderCommonCompileJob::GetSingleShaderJob() const
```

[Разбор связанной реализации](symbols-1527.md#sym-1526401)

<a id="sym-1526356"></a>

## FShaderCommonCompileJob::GetShaderPipelineJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 322 · prototype

```
FShaderPipelineCompileJob * FShaderCommonCompileJob::GetShaderPipelineJob()
```

[Разбор связанной реализации](symbols-1527.md#sym-1526402)

<a id="sym-1526357"></a>

## FShaderCommonCompileJob::GetShaderPipelineJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 323 · prototype

```
const FShaderPipelineCompileJob * FShaderCommonCompileJob::GetShaderPipelineJob() const
```

[Разбор связанной реализации](symbols-1527.md#sym-1526403)

<a id="sym-1526358"></a>

## FShaderCommonCompileJob::OnComplete

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 326 · prototype

```
void FShaderCommonCompileJob::OnComplete()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1526359"></a>

## FShaderCommonCompileJob::OnComplete

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 329 · prototype

```
void FShaderCommonCompileJob::OnComplete(FShaderDebugDataContext & Ctx)
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1526360"></a>

## FShaderCommonCompileJob::AppendDebugName

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 331 · prototype

```
void FShaderCommonCompileJob::AppendDebugName(FStringBuilderBase & OutName) const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1526361"></a>

## FShaderCommonCompileJob::Equals

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 333 · prototype

```
bool FShaderCommonCompileJob::Equals(const FShaderCommonCompileJob & Rhs) const
```

[Разбор связанной реализации](symbols-1527.md#sym-1526404)

<a id="sym-1526362"></a>

## FShaderCommonCompileJob::ForEachSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 336 · prototype

```
void FShaderCommonCompileJob::ForEachSingleShaderJob(const TFunction<void (const FShaderCompileJob & SingleJob)> & Predicate) const
```

Комментарий исходника

```
Calls the specified predicate for each single compile job, i.e. FShaderCompileJob and each stage of FShaderPipelineCompileJob.
```

<a id="sym-1526363"></a>

## FShaderCommonCompileJob::ForEachSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 337 · prototype

```
void FShaderCommonCompileJob::ForEachSingleShaderJob(const TFunction<void (FShaderCompileJob & SingleJob)> & Predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526364"></a>

## FShaderCommonCompileJob::GetNextJobId

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 340 · prototype

```
uint32 FShaderCommonCompileJob::GetNextJobId()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521820)

Комментарий исходника

```
This returns a unique id for a shader compiler job
```

<a id="sym-1526365"></a>

## FShaderCommonCompileJob::FShaderCommonCompileJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 346 · function

```
FShaderCommonCompileJob::FShaderCommonCompileJob(EShaderCompileJobType InType,uint32 InHash,uint32 InId,EShaderCompileJobPriority InPriority)
```

AST · строки 346–366

```
346 Инициализирует — : NumRefs(0), JobIndex(INDEX_NONE), Hash(InHash), Id(InId), Type(InType), Priority(InPriority), PendingPriority(EShaderCompileJobPriority::None), CurrentWorker(EShaderCompilerWorkerType::None), bSucceeded(false), bErrorsAreLikelyToBeCode(false), bIsDefaultMaterial(false), bIsGlobalShader(false), bBypassCache(false), bTransferred(false), bInputHashSet(false)
363 Вызывает check(InPriority != EShaderCompileJobPriority::None)
365 Записывает в JobStatusPtr значение MakeShared<FShaderCompileJobStatus>()
```

<a id="sym-1526366"></a>

## FShaderCommonCompileJob::~FShaderCommonCompileJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 368 · prototype

```
FShaderCommonCompileJob::~FShaderCommonCompileJob()
```

Явное объявление · строки 368–368

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526367"></a>

## FShaderCommonCompileJob::Destroy

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 374 · prototype

```
void FShaderCommonCompileJob::Destroy() const
```

[Разбор связанной реализации](symbols-1527.md#sym-1526405)

<a id="sym-1526368"></a>

## FShaderCompileJobKey::FShaderCompileJobKey

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 380 · function

```
FShaderCompileJobKey::FShaderCompileJobKey(const FShaderType * InType=nullptr,EShaderPlatform InPlatform=EShaderPlatform::SP_PCD3D_SM6,const FVertexFactoryType * InVFType=nullptr,int32 InPermutationId=0)
```

AST · строки 380–382

```
381 Инициализирует — : ShaderType(InType), VFType(InVFType), PermutationId(InPermutationId), Platform(InPlatform)
382 Пустое тело функции.
```

<a id="sym-1526369"></a>

## FShaderCompileJobKey::MakeHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 384 · function

```
uint32 FShaderCompileJobKey::MakeHash(uint32 Id) const
```

AST · строки 384–384

```
384 Возвращает HashCombine(HashCombine(HashCombine(HashCombine(GetTypeHash(Id), GetTypeHash(VFType)), GetTypeHash(ShaderType)), GetTypeHash(PermutationId)), GetTypeHash(Platform))
```

<a id="sym-1526370"></a>

## FShaderCompileJobKey::ToString

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 385 · prototype

```
FString FShaderCompileJobKey::ToString() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521821)

<a id="sym-1526371"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 391 · function

```
bool operator ==(const FShaderCompileJobKey & Lhs,const FShaderCompileJobKey & Rhs)
```

AST · строки 391–394

```
393 Возвращает Lhs.VFType == Rhs.VFType && Lhs.ShaderType == Rhs.ShaderType && Lhs.PermutationId == Rhs.PermutationId && Lhs.Platform == Rhs.Platform
```

<a id="sym-1526372"></a>

## operator !=

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 395 · function

```
bool operator !=(const FShaderCompileJobKey & Lhs,const FShaderCompileJobKey & Rhs)
```

AST · строки 395–398

```
397 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1526373"></a>

## FShaderCompileJob::GetInputHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 425 · prototype

```
FShaderCompilerInputHash FShaderCompileJob::GetInputHash()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521824)

<a id="sym-1526374"></a>

## FShaderCompileJob::SerializeOutput

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 427 · prototype

```
void FShaderCompileJob::SerializeOutput(FShaderCacheSerializeContext & Ctx,int32 CodeIndex)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521826)

<a id="sym-1526375"></a>

## FShaderCompileJob::SerializeOutput

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 428 · function

```
void FShaderCompileJob::SerializeOutput(FShaderCacheSerializeContext & Ctx)
```

Передаёт управление SerializeOutput с аргументами Ctx, 0. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает SerializeOutput(Ctx, 0)
```

<a id="sym-1526376"></a>

## FShaderCompileJob::OnComplete

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 434 · function

```
void FShaderCompileJob::OnComplete()
```

AST · строки 434–434

```
434 Пустое тело функции.
```

<a id="sym-1526377"></a>

## FShaderCompileJob::OnComplete

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 436 · prototype

```
void FShaderCompileJob::OnComplete(FShaderDebugDataContext & Ctx)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521827)

<a id="sym-1526378"></a>

## FShaderCompileJob::AppendDebugName

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 438 · prototype

```
void FShaderCompileJob::AppendDebugName(FStringBuilderBase & OutName) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521829)

<a id="sym-1526379"></a>

## FShaderCompileJob::SerializeWorkerOutput

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 441 · prototype

```
void FShaderCompileJob::SerializeWorkerOutput(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521831)

Комментарий исходника

```
Serializes only the subset of data written by SCW/read back from ShaderCompiler when using worker processes.
```

<a id="sym-1526380"></a>

## FShaderCompileJob::SerializeWorkerInput

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 444 · prototype

```
void FShaderCompileJob::SerializeWorkerInput(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521833)

Комментарий исходника

```
Serializes only the subset of data written by ShaderCompiler and read from SCW when using worker processes.
```

<a id="sym-1526381"></a>

## FShaderCompileJob::SerializeWorkerInputNoSource

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 446 · prototype

```
void FShaderCompileJob::SerializeWorkerInputNoSource(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521834)

<a id="sym-1526382"></a>

## FShaderCompileJob::SerializeArtifact

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 449 · prototype

```
void FShaderCompileJob::SerializeArtifact(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521835)

Комментарий исходника

```
Serializes the compile job for a cook artifact for later analysis in a commandlet.
```

<a id="sym-1526383"></a>

## FShaderCompileJob::GetFinalSourceView

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 451 · prototype

```
FStringView FShaderCompileJob::GetFinalSourceView() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521836)

<a id="sym-1526384"></a>

## FShaderCompileJob::AppendDiagnostics

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 453 · prototype

```
void FShaderCompileJob::AppendDiagnostics(FString & OutDiagnostics,int32 InJobIndex,int32 InNumJobs,const TCHAR * Indentation=nullptr) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521837)

<a id="sym-1526385"></a>

## FShaderCompileJob::FShaderCompileJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 455 · function

```
FShaderCompileJob::FShaderCompileJob()
```

AST · строки 455–456

```
455 Инициализирует — : FShaderCommonCompileJob(Type, 0u, 0u, EShaderCompileJobPriority::Num)
456 Пустое тело функции.
```

<a id="sym-1526386"></a>

## FShaderCompileJob::FShaderCompileJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 458 · function

```
FShaderCompileJob::FShaderCompileJob(uint32 InHash,uint32 InId,EShaderCompileJobPriority InPriroity,const FShaderCompileJobKey & InKey)
```

AST · строки 458–461

```
458 Инициализирует — : FShaderCommonCompileJob(Type, InHash, InId, InPriroity), Key(InKey)
461 Пустое тело функции.
```

<a id="sym-1526387"></a>

## FShaderCompileJob::SerializeWorkerOutputInner

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 464 · prototype

```
void FShaderCompileJob::SerializeWorkerOutputInner(FArchive & Ar,bool bSerializeForArtifact=false)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521832)

<a id="sym-1526388"></a>

## FShaderPipelineCompileJobKey::FShaderPipelineCompileJobKey

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 470 · function

```
FShaderPipelineCompileJobKey::FShaderPipelineCompileJobKey(const FShaderPipelineType * InType=nullptr,EShaderPlatform InPlatform=EShaderPlatform::SP_PCD3D_SM6,const FVertexFactoryType * InVFType=nullptr,int32 InPermutationId=0)
```

AST · строки 470–472

```
471 Инициализирует — : ShaderPipeline(InType), VFType(InVFType), PermutationId(InPermutationId), Platform(InPlatform)
472 Пустое тело функции.
```

<a id="sym-1526389"></a>

## FShaderPipelineCompileJobKey::MakeHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 474 · function

```
uint32 FShaderPipelineCompileJobKey::MakeHash(uint32 Id) const
```

AST · строки 474–474

```
474 Возвращает HashCombine(HashCombine(HashCombine(HashCombine(GetTypeHash(Id), GetTypeHash(ShaderPipeline)), GetTypeHash(VFType)), GetTypeHash(PermutationId)), GetTypeHash(Platform))
```

<a id="sym-1526390"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 481 · function

```
bool operator ==(const FShaderPipelineCompileJobKey & Lhs,const FShaderPipelineCompileJobKey & Rhs)
```

AST · строки 481–484

```
483 Возвращает Lhs.Platform == Rhs.Platform && Lhs.ShaderPipeline == Rhs.ShaderPipeline && Lhs.VFType == Rhs.VFType && Lhs.PermutationId == Rhs.PermutationId
```

<a id="sym-1526391"></a>

## operator !=

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 485 · function

```
bool operator !=(const FShaderPipelineCompileJobKey & Lhs,const FShaderPipelineCompileJobKey & Rhs)
```

AST · строки 485–488

```
487 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1526392"></a>

## FShaderPipelineCompileJob::GetInputHash

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 499 · prototype

```
FShaderCompilerInputHash FShaderPipelineCompileJob::GetInputHash()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521819)

<a id="sym-1526393"></a>

## FShaderPipelineCompileJob::SerializeOutput

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 501 · prototype

```
void FShaderPipelineCompileJob::SerializeOutput(FShaderCacheSerializeContext & Ctx)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521840)

<a id="sym-1526394"></a>

## FShaderPipelineCompileJob::OnComplete

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 504 · function

```
void FShaderPipelineCompileJob::OnComplete()
```

Границы Ctags · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1526395"></a>

## FShaderPipelineCompileJob::OnComplete

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 505 · prototype

```
void FShaderPipelineCompileJob::OnComplete(FShaderDebugDataContext & Ctx)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521841)

<a id="sym-1526396"></a>

## FShaderPipelineCompileJob::AppendDebugName

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 506 · prototype

```
void FShaderPipelineCompileJob::AppendDebugName(FStringBuilderBase & OutName) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521843)

<a id="sym-1526397"></a>

## FShaderPipelineCompileJob::AppendDiagnostics

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 507 · prototype

```
void FShaderPipelineCompileJob::AppendDiagnostics(FString & OutDiagnostics,int32 InJobIndex,int32 InNumJobs,const TCHAR * Indentation=nullptr) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521844)

<a id="sym-1526398"></a>

## FShaderPipelineCompileJob::FShaderPipelineCompileJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 509 · prototype

```
FShaderPipelineCompileJob::FShaderPipelineCompileJob(int32 NumStages)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521838)

<a id="sym-1526399"></a>

## FShaderPipelineCompileJob::FShaderPipelineCompileJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 510 · prototype

```
FShaderPipelineCompileJob::FShaderPipelineCompileJob(uint32 InHash,uint32 InId,EShaderCompileJobPriority InPriroity,const FShaderPipelineCompileJobKey & InKey)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521839)

<a id="sym-1526400"></a>

## FShaderCommonCompileJob::GetSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 513 · function

```
FShaderCompileJob * FShaderCommonCompileJob::GetSingleShaderJob()
```

AST · строки 513–513

```
513 Возвращает Type == EShaderCompileJobType::Single ? static_cast<FShaderCompileJob*>(this) : nullptr
```

<a id="sym-1526401"></a>

## FShaderCommonCompileJob::GetSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 514 · function

```
const FShaderCompileJob * FShaderCommonCompileJob::GetSingleShaderJob() const
```

AST · строки 514–514

```
514 Возвращает Type == EShaderCompileJobType::Single ? static_cast<const FShaderCompileJob*>(this) : nullptr
```

<a id="sym-1526402"></a>

## FShaderCommonCompileJob::GetShaderPipelineJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 515 · function

```
FShaderPipelineCompileJob * FShaderCommonCompileJob::GetShaderPipelineJob()
```

AST · строки 515–515

```
515 Возвращает Type == EShaderCompileJobType::Pipeline ? static_cast<FShaderPipelineCompileJob*>(this) : nullptr
```

<a id="sym-1526403"></a>

## FShaderCommonCompileJob::GetShaderPipelineJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 516 · function

```
const FShaderPipelineCompileJob * FShaderCommonCompileJob::GetShaderPipelineJob() const
```

AST · строки 516–516

```
516 Возвращает Type == EShaderCompileJobType::Pipeline ? static_cast<const FShaderPipelineCompileJob*>(this) : nullptr
```

<a id="sym-1526404"></a>

## FShaderCommonCompileJob::Equals

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 518 · function

```
bool FShaderCommonCompileJob::Equals(const FShaderCommonCompileJob & Rhs) const
```

AST · строки 518–530

```
520 Если (Type == Rhs.Type && Id == Rhs.Id)
522   Выбор ветви — switch (Type)
524     Ветка EShaderCompileJobType::Single
524       Возвращает static_cast<const FShaderCompileJob*>(this)->Key == static_cast<const FShaderCompileJob&>(Rhs).Key
525     Ветка EShaderCompileJobType::Pipeline
525       Возвращает static_cast<const FShaderPipelineCompileJob*>(this)->Key == static_cast<const FShaderPipelineCompileJob&>(Rhs).Key
526     Ветка default
526       Вызывает checkNoEntry()
526       Выходит из ближайшего цикла или switch — break;
529 Возвращает false
```

<a id="sym-1526405"></a>

## FShaderCommonCompileJob::Destroy

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 532 · function

```
void FShaderCommonCompileJob::Destroy() const
```

AST · строки 532–542

```
534 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderCommonCompileJob::Destroy)
536 Выбор ветви — switch (Type)
538   Ветка EShaderCompileJobType::Single
538     Операция — delete static_cast<const FShaderCompileJob*>(this)
538     Выходит из ближайшего цикла или switch — break;
539   Ветка EShaderCompileJobType::Pipeline
539     Операция — delete static_cast<const FShaderPipelineCompileJob*>(this)
539     Выходит из ближайшего цикла или switch — break;
540   Ветка default
540     Вызывает checkNoEntry()
```

<a id="sym-1526406"></a>

## FShaderCommonCompileJob::ForEachSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 544 · function

```
void FShaderCommonCompileJob::ForEachSingleShaderJob(const TFunction<void (const FShaderCompileJob &)> & Function) const
```

AST · строки 544–560

```
546 Если (const FShaderCompileJob* SingleJob = GetSingleShaderJob())
548   Вызывает Function(*SingleJob)
550 Иначе
550   Если (const FShaderPipelineCompileJob* PipelineJob = GetShaderPipelineJob())
552     Перебор — for (const TRefCountPtr<FShaderCompileJob>& StageJob : PipelineJob->StageJobs)
554       Если (const FShaderCompileJob* SingleStageJob = StageJob->GetSingleShaderJob())
556         Вызывает Function(*SingleStageJob)
```

<a id="sym-1526407"></a>

## FShaderCommonCompileJob::ForEachSingleShaderJob

Source/Runtime/RenderCore/Public/ShaderCompilerJobTypes.h, строка 562 · function

```
void FShaderCommonCompileJob::ForEachSingleShaderJob(const TFunction<void (FShaderCompileJob &)> & Function)
```

AST · строки 562–578

```
564 Если (FShaderCompileJob* SingleJob = GetSingleShaderJob())
566   Вызывает Function(*SingleJob)
568 Иначе
568   Если (FShaderPipelineCompileJob* PipelineJob = GetShaderPipelineJob())
570     Перебор — for (TRefCountPtr<FShaderCompileJob>& StageJob : PipelineJob->StageJobs)
572       Если (FShaderCompileJob* SingleStageJob = StageJob->GetSingleShaderJob())
574         Вызывает Function(*SingleStageJob)
```

<a id="sym-1526408"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 59 · prototype

```
bool operator ==(const FShaderStatVariant & LHS,const FShaderStatVariant & RHS)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521579)

<a id="sym-1526409"></a>

## operator <

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 60 · prototype

```
bool operator <(const FShaderStatVariant & LHS,const FShaderStatVariant & RHS)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521580)

<a id="sym-1526410"></a>

## FGenericShaderStat::FGenericShaderStat

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 81 · prototype

```
FGenericShaderStat::FGenericShaderStat()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526411"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 83 · function

```
FArchive & operator <<(FArchive & Ar,FGenericShaderStat & Stat)
```

Границы Ctags · строки 83–83

```
83 Вызывает Stat.StreamArchive(Ar)
83 Возвращает Ar
```

<a id="sym-1526412"></a>

## FGenericShaderStat::operator ==

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 84 · prototype

```
bool FGenericShaderStat::operator ==(const FGenericShaderStat & RHS) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521583)

<a id="sym-1526413"></a>

## FGenericShaderStat::operator <

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 85 · prototype

```
bool FGenericShaderStat::operator <(const FGenericShaderStat & RHS) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521584)

<a id="sym-1526414"></a>

## FGenericShaderStat::StreamArchive

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 88 · prototype

```
void FGenericShaderStat::StreamArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521582)

<a id="sym-1526415"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 97 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogShaders,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1526416"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 99 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogShaders,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1526417"></a>

## GetMemoryStatType

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 142 · function

```
TStatId GetMemoryStatType(EShaderFrequency ShaderFrequency)
```

AST · строки 142–158

```
144 Операция — static_assert(12 == SF_NumFrequencies, "EShaderFrequency has a bad size.");
146 Выбор ветви — switch(ShaderFrequency)
148   Ветка SF_Pixel
148     Возвращает GET_STATID(STAT_PixelShaderMemory)
149   Ветка SF_Compute
149     Возвращает GET_STATID(STAT_PixelShaderMemory)
150   Ветка SF_RayGen
150     Возвращает GET_STATID(STAT_PixelShaderMemory)
151   Ветка SF_RayMiss
151     Возвращает GET_STATID(STAT_PixelShaderMemory)
152   Ветка SF_RayHitGroup
152     Возвращает GET_STATID(STAT_PixelShaderMemory)
153   Ветка SF_RayCallable
153     Возвращает GET_STATID(STAT_PixelShaderMemory)
154   Ветка SF_WorkGraphRoot
154     Возвращает GET_STATID(STAT_PixelShaderMemory)
155   Ветка SF_WorkGraphComputeNode
155     Возвращает GET_STATID(STAT_PixelShaderMemory)
157 Возвращает GET_STATID(STAT_VertexShaderMemory)
```

<a id="sym-1526418"></a>

## InitializeShaderHashCache

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 161 · prototype

```
void InitializeShaderHashCache()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521782)

Комментарий исходника

```
Initializes shader hash cache from IShaderFormatModules. This must be called before reading any shader include.
```

<a id="sym-1526419"></a>

## UpdateIncludeDirectoryForPreviewPlatform

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 164 · prototype

```
void UpdateIncludeDirectoryForPreviewPlatform(EShaderPlatform PreviewPlatform,EShaderPlatform ActualPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521783)

Комментарий исходника

```
Updates the PreviewPlatform's IncludeDirectory to match that of the Parent Platform
```

<a id="sym-1526420"></a>

## CheckShaderHashCacheInclude

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 167 · prototype

```
void CheckShaderHashCacheInclude(const FString & VirtualFilePath,EShaderPlatform ShaderPlatform,const FString & ShaderFormatName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521784)

Комментарий исходника

```
Checks if shader include isn't skipped by a shader hash cache.
```

<a id="sym-1526421"></a>

## InitializeShaderTypes

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 170 · prototype

```
void InitializeShaderTypes()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521785)

Комментарий исходника

```
Initializes cached shader type data.  This must be called before creating any FShaderType.
```

<a id="sym-1526422"></a>

## AllowDebugViewmodes

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 173 · prototype

```
bool AllowDebugViewmodes()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521640)

Комментарий исходника

```
Returns true if debug viewmodes are allowed for the current platform.
```

<a id="sym-1526423"></a>

## AllowDebugViewmodes

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 176 · prototype

```
bool AllowDebugViewmodes(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521641)

Комментарий исходника

```
Returns true if debug viewmodes are allowed for the given platform.
```

<a id="sym-1526424"></a>

## GetShaderCompressionFormat

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 179 · prototype

```
FName GetShaderCompressionFormat()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522656)

Комментарий исходника

```
Returns the shader compression format. Oodle is used exclusively now. r.Shaders.SkipCompression configures Oodle to be uncompressed instead of returning NAME_None.
```

<a id="sym-1526425"></a>

## GetShaderCompressionOodleSettings

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 182 · prototype

```
void GetShaderCompressionOodleSettings(FOodleDataCompression::ECompressor & OutCompressor,FOodleDataCompression::ECompressionLevel & OutLevel,const FName & ShaderFormat=NAME_None)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522657)

Комментарий исходника

```
Returns Oodle-specific shader compression format settings (passing ShaderFormat for future proofing, but as of now the setting is global for all formats).
```

<a id="sym-1526426"></a>

## FShaderTarget::FShaderTarget

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 197 · function

```
FShaderTarget::FShaderTarget()
```

AST · строки 197–199

```
198 Инициализирует — : Packed(0)
199 Пустое тело функции.
```

<a id="sym-1526427"></a>

## FShaderTarget::FShaderTarget

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 201 · function

```
FShaderTarget::FShaderTarget(EShaderFrequency InFrequency,EShaderPlatform InPlatform)
```

AST · строки 201–206

```
202 Инициализирует — : Packed(0)
204 Записывает в Frequency значение InFrequency
205 Записывает в Platform значение InPlatform
```

<a id="sym-1526428"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 208 · function

```
bool operator ==(const FShaderTarget & X,const FShaderTarget & Y)
```

AST · строки 208–211

```
210 Возвращает X.Frequency == Y.Frequency && X.Platform == Y.Platform
```

<a id="sym-1526429"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 213 · function

```
FArchive & operator <<(FArchive & Ar,FShaderTarget & Target)
```

Границы Ctags · строки 213–225

```
215 Объявляет — uint32 TargetFrequency = Target.Frequency;
216 Объявляет — uint32 TargetPlatform = Target.Platform;
217 Операция — Ar << TargetFrequency << TargetPlatform
218 Если (Ar.IsLoading())
220   Записывает в Target.Packed значение 0
221   Записывает в Target.Frequency значение TargetFrequency
222   Записывает в Target.Platform значение TargetPlatform
224 Возвращает Ar
```

<a id="sym-1526430"></a>

## FShaderTarget::GetPlatform

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 227 · function

```
EShaderPlatform FShaderTarget::GetPlatform() const
```

AST · строки 227–230

```
229 Возвращает (EShaderPlatform)Platform
```

<a id="sym-1526431"></a>

## FShaderTarget::GetFrequency

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 232 · function

```
EShaderFrequency FShaderTarget::GetFrequency() const
```

AST · строки 232–235

```
234 Возвращает (EShaderFrequency)Frequency
```

<a id="sym-1526432"></a>

## GetTypeHash

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 237 · function

```
uint32 GetTypeHash(FShaderTarget Target)
```

AST · строки 237–240

```
239 Возвращает ((Target.Frequency << SP_NumBits) | Target.Platform)
```

<a id="sym-1526433"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 242 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FShaderTarget)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1526434"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 275 · prototype

```
ENUM_CLASS_FLAGS(EShaderParameterTypeMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1526435"></a>

## IsParameterBindless

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 277 · function

```
bool IsParameterBindless(EShaderParameterType ParameterType)
```

AST · строки 277–283

```
279 Возвращает ParameterType == EShaderParameterType::BindlessSampler || ParameterType == EShaderParameterType::BindlessSRV || ParameterType == EShaderParameterType::BindlessUAV
```

<a id="sym-1526436"></a>

## FParameterAllocation::FParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 293 · prototype

```
FParameterAllocation::FParameterAllocation()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526437"></a>

## FParameterAllocation::FParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 294 · function

```
FParameterAllocation::FParameterAllocation(uint16 InBufferIndex,uint16 InBaseIndex,uint16 InSize,EShaderParameterType InType)
```

AST · строки 294–300

```
295 Инициализирует — : BufferIndex(InBufferIndex) , BaseIndex(InBaseIndex) , Size(InSize) , Type(InType)
299 Пустое тело функции.
```

<a id="sym-1526438"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 302 · function

```
FArchive & operator <<(FArchive & Ar,FParameterAllocation & Allocation)
```

Границы Ctags · строки 302–307

```
304 Операция — Ar << Allocation.BufferIndex << Allocation.BaseIndex << Allocation.Size << Allocation.bBound
305 Операция — Ar << Allocation.Type
306 Возвращает Ar
```

<a id="sym-1526439"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 309 · function

```
bool operator ==(const FParameterAllocation & A,const FParameterAllocation & B)
```

AST · строки 309–313

```
311 Возвращает A.BufferIndex == B.BufferIndex && A.BaseIndex == B.BaseIndex && A.Size == B.Size && A.Type == B.Type && A.bBound == B.bBound
```

<a id="sym-1526440"></a>

## operator !=

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 315 · function

```
bool operator !=(const FParameterAllocation & A,const FParameterAllocation & B)
```

AST · строки 315–318

```
317 Возвращает !(A == B)
```

<a id="sym-1526441"></a>

## FShaderParameterMap::FShaderParameterMap

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 328 · function

```
FShaderParameterMap::FShaderParameterMap()
```

AST · строки 328–329

```
329 Пустое тело функции.
```

<a id="sym-1526442"></a>

## FShaderParameterMap::FindParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 331 · prototype

```
TOptional<FParameterAllocation> FShaderParameterMap::FindParameterAllocation(FStringView ParameterName) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521669)

<a id="sym-1526443"></a>

## FShaderParameterMap::FindAndRemoveParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 332 · prototype

```
TOptional<FParameterAllocation> FShaderParameterMap::FindAndRemoveParameterAllocation(FStringView ParameterName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521670)

<a id="sym-1526444"></a>

## FShaderParameterMap::FindParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 333 · prototype

```
bool FShaderParameterMap::FindParameterAllocation(FStringView ParameterName,uint16 & OutBufferIndex,uint16 & OutBaseIndex,uint16 & OutSize) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521671)

<a id="sym-1526445"></a>

## FShaderParameterMap::ContainsParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 334 · prototype

```
bool FShaderParameterMap::ContainsParameterAllocation(FStringView ParameterName) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521672)

<a id="sym-1526446"></a>

## FShaderParameterMap::AddParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 335 · prototype

```
void FShaderParameterMap::AddParameterAllocation(FStringView ParameterName,uint16 BufferIndex,uint16 BaseIndex,uint16 Size,EShaderParameterType ParameterType)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521673)

<a id="sym-1526447"></a>

## FShaderParameterMap::RemoveParameterAllocation

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 336 · prototype

```
void FShaderParameterMap::RemoveParameterAllocation(FStringView ParameterName)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521674)

<a id="sym-1526448"></a>

## FShaderParameterMap::GetAllParameterNamesOfType

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 339 · prototype

```
TArray<FStringView> FShaderParameterMap::GetAllParameterNamesOfType(EShaderParameterType InType) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521675)

Комментарий исходника

```
Returns an array of all parameters with the given type.
```

<a id="sym-1526449"></a>

## FShaderParameterMap::CountParametersOfType

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 342 · prototype

```
uint32 FShaderParameterMap::CountParametersOfType(EShaderParameterType InType) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521676)

Комментарий исходника

```
Returns a count of all parameters of the given type.
```

<a id="sym-1526450"></a>

## FShaderParameterMap::VerifyBindingsAreComplete

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 347 · prototype

```
void FShaderParameterMap::VerifyBindingsAreComplete(const TCHAR * ShaderTypeName,FShaderTarget Target,const class FVertexFactoryType * InVertexFactoryType) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521422)

Комментарий исходника

```
Checks that all parameters are bound and asserts if any aren't in a debug build
@param InVertexFactoryType can be 0
```

<a id="sym-1526451"></a>

## FShaderParameterMap::UpdateHash

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 351 · function

```
void FShaderParameterMap::UpdateHash(THashBuilder & HashState) const
```

AST · строки 351–362

```
353 Цикл — for(TMap<FString,FParameterAllocation>::TConstIterator ParameterIt(ParameterMap);ParameterIt;++ParameterIt)
355   Объявляет — const FString& ParamName = ParameterIt.Key();
356   Объявляет — const FParameterAllocation& ParamValue = ParameterIt.Value();
357   Вызывает HashState.Update((const uint8*)*ParamName, ParamName.Len() * sizeof(TCHAR))
358   Вызывает HashState.Update(&ParamValue.BufferIndex, sizeof(ParamValue.BufferIndex))
359   Вызывает HashState.Update(&ParamValue.BaseIndex, sizeof(ParamValue.BaseIndex))
360   Вызывает HashState.Update(&ParamValue.Size, sizeof(ParamValue.Size))
```

<a id="sym-1526452"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 364 · function

```
FArchive & operator <<(FArchive & Ar,FShaderParameterMap & InParameterMap)
```

Границы Ctags · строки 364–369

```
367 Операция — Ar << InParameterMap.ParameterMap
368 Возвращает Ar
```

<a id="sym-1526453"></a>

## FShaderParameterMap::GetAllParameterNames

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 371 · function

```
void FShaderParameterMap::GetAllParameterNames(TArray<FString> & OutNames) const
```

Передаёт управление ParameterMap.GenerateKeyArray с аргументами OutNames. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает ParameterMap.GenerateKeyArray(OutNames)
```

<a id="sym-1526454"></a>

## FShaderParameterMap::GetParameterMap

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 376 · function

```
const TMap<FString,FParameterAllocation> & FShaderParameterMap::GetParameterMap() const
```

Границы Ctags · строки 376–379

```
378 Возвращает ParameterMap
```

<a id="sym-1526455"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 384 · function

```
FArchive & operator <<(FArchive & Ar,FUniformResourceEntry & Entry)
```

Границы Ctags · строки 384–395

```
386 Если (Ar.IsLoading())
389   Записывает в Entry.UniformBufferMemberName значение nullptr
391 Операция — Ar << Entry.UniformBufferNameLength
392 Операция — Ar << Entry.Type
393 Операция — Ar << Entry.ResourceIndex
394 Возвращает Ar
```

<a id="sym-1526456"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 397 · function

```
FArchive & operator <<(FArchive & Ar,FUniformBufferEntry & Entry)
```

Границы Ctags · строки 397–409

```
399 Операция — Ar << Entry.StaticSlotName
400 Если (Ar.IsLoading())
402   Записывает в Entry.MemberNameBuffer значение MakeShareable(new TArray<TCHAR>())
404 Операция — Ar << *Entry.MemberNameBuffer.Get()
405 Операция — Ar << Entry.LayoutHash
406 Операция — Ar << Entry.BindingFlags
407 Операция — Ar << Entry.Flags
408 Возвращает Ar
```

<a id="sym-1526457"></a>

## FShaderCompilerFlags::FShaderCompilerFlags

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 418 · function

```
FShaderCompilerFlags::FShaderCompilerFlags(uint64 InData=0)
```

AST · строки 418–421

```
419 Инициализирует — : Data(InData)
420 Пустое тело функции.
```

<a id="sym-1526458"></a>

## FShaderCompilerFlags::Append

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 423 · function

```
void FShaderCompilerFlags::Append(const FShaderCompilerFlags & In)
```

AST · строки 423–426

```
425 Обновляет Data операцией |= с In.Data
```

<a id="sym-1526459"></a>

## FShaderCompilerFlags::Add

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 428 · function

```
void FShaderCompilerFlags::Add(uint32 InFlag)
```

AST · строки 428–432

```
430 Объявляет — const uint64 FlagBit = (uint64)1 << (uint64)InFlag;
431 Записывает в Data значение Data | FlagBit
```

<a id="sym-1526460"></a>

## FShaderCompilerFlags::Remove

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 434 · function

```
void FShaderCompilerFlags::Remove(uint32 InFlag)
```

AST · строки 434–438

```
436 Объявляет — const uint64 FlagBit = (uint64)1 << (uint64)InFlag;
437 Записывает в Data значение Data & ~FlagBit
```

<a id="sym-1526461"></a>

## FShaderCompilerFlags::Contains

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 440 · function

```
bool FShaderCompilerFlags::Contains(uint32 InFlag) const
```

AST · строки 440–444

```
442 Объявляет — const uint64 FlagBit = (uint64)1 << (uint64)InFlag;
443 Возвращает (Data & FlagBit) == FlagBit
```

<a id="sym-1526462"></a>

## FShaderCompilerFlags::Iterate

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 446 · function

```
void FShaderCompilerFlags::Iterate(TFunction<void (uint32)> Callback) const
```

AST · строки 446–459

```
448 Объявляет — uint64 Remaining = Data;
449 Объявляет — uint32 Index = 0;
450 Цикл с условием — while (Remaining)
452   Если (Remaining & (uint64)1)
454     Вызывает Callback(Index)
456   Операция — ++Index
457   Записывает в Remaining значение Remaining >> (uint64)1
```

<a id="sym-1526463"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 461 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompilerFlags & F)
```

Границы Ctags · строки 461–465

```
463 Операция — Ar << F.Data
464 Возвращает Ar
```

<a id="sym-1526464"></a>

## FShaderCompilerFlags::GetData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 467 · function

```
uint64 FShaderCompilerFlags::GetData() const
```

AST · строки 467–470

```
469 Возвращает Data
```

<a id="sym-1526465"></a>

## FShaderBindingLayout::SetUniformBufferDeclarationAnsiPtr

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 486 · prototype

```
void FShaderBindingLayout::SetUniformBufferDeclarationAnsiPtr(const FShaderParametersMetadata * ShaderParametersMetadata,FThreadSafeSharedAnsiStringPtr UniformBufferDeclarationAnsi)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521677)

<a id="sym-1526466"></a>

## FShaderBindingLayout::GetUniformBufferDeclarations

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 487 · function

```
const TMap<FString,FThreadSafeSharedAnsiStringPtr> & FShaderBindingLayout::GetUniformBufferDeclarations() const
```

Границы Ctags · строки 487–487

```
487 Возвращает UniformBufferMap
```

<a id="sym-1526467"></a>

## FShaderBindingLayout::AddRequiredSymbols

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 489 · prototype

```
void FShaderBindingLayout::AddRequiredSymbols(TArray<FString> & RequiredSymbols) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521678)

<a id="sym-1526468"></a>

## FShaderBindingLayoutContainer::GetLayout

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 510 · function

```
const FShaderBindingLayout & FShaderBindingLayoutContainer::GetLayout(EBindingType BindingType) const
```

Границы Ctags · строки 510–513

```
512 Возвращает Layouts[(uint8)BindingType]
```

<a id="sym-1526469"></a>

## FShaderBindingLayoutContainer::SetLayout

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 514 · function

```
void FShaderBindingLayoutContainer::SetLayout(EBindingType BindingType,const FShaderBindingLayout & InLayout)
```

AST · строки 514–517

```
516 Записывает в Layouts[(uint8)BindingType] значение InLayout
```

<a id="sym-1526470"></a>

## FShaderResourceTableMap::Append

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 528 · prototype

```
void FShaderResourceTableMap::Append(const FShaderResourceTableMap & Other)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521679)

<a id="sym-1526471"></a>

## FShaderResourceTableMap::FixupOnLoad

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 529 · prototype

```
void FShaderResourceTableMap::FixupOnLoad(const TMap<FString,FUniformBufferEntry> & UniformBufferMap)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521680)

<a id="sym-1526472"></a>

## FShaderCompilerDefineNameCache::FShaderCompilerDefineNameCache

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 535 · function

```
FShaderCompilerDefineNameCache::FShaderCompilerDefineNameCache(const TCHAR * InName)
```

AST · строки 535–537

```
536 Инициализирует — : Name(InName), MapIndex(INDEX_NONE)
537 Пустое тело функции.
```

<a id="sym-1526473"></a>

## FShaderCompilerDefineNameCache::ToString

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 539 · function

```
FString FShaderCompilerDefineNameCache::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает Name.ToString()
```

<a id="sym-1526474"></a>

## FShaderCompilerDefineNameCache::operator FName

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 544 · function

```
FShaderCompilerDefineNameCache::operator FName() const
```

Границы Ctags · строки 544–547

```
546 Возвращает Name
```

<a id="sym-1526475"></a>

## FShaderCompilerEnvironment::FShaderCompilerEnvironment

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 585 · prototype

```
FShaderCompilerEnvironment::FShaderCompilerEnvironment()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521681)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1526476"></a>

## FShaderCompilerEnvironment::FShaderCompilerEnvironment

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 588 · prototype

```
FShaderCompilerEnvironment::FShaderCompilerEnvironment(FMemoryHasherBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521682)

Комментарий исходника

```
Constructor used when environment is constructed temporarily purely for the purpose of hashing for inclusion in DDC keys.
```

<a id="sym-1526477"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 601 · prototype

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521685)

Комментарий исходника

```
Works for TCHAR
e.g. SetDefine(TEXT("NAME"), TEXT("Test"));
e.g. SetDefine(TEXT("NUM_SAMPLES"), 1);
e.g. SetDefine(TEXT("DOIT"), true);

Or use optimized macros, which can cache FName and map lookups to improve performance:
e.g. SET_SHADER_DEFINE(NAME, TEXT("Test"));
e.g. SET_SHADER_DEFINE(NUM_SAMPLES, 1);
e.g. SET_SHADER_DEFINE(DOIT, true);
```

<a id="sym-1526478"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 602 · prototype

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,const FString & Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521686)

<a id="sym-1526479"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 603 · prototype

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,uint32 Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521687)

<a id="sym-1526480"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 604 · prototype

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,int32 Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521688)

<a id="sym-1526481"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 605 · prototype

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,bool Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521689)

<a id="sym-1526482"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 606 · prototype

```
void FShaderCompilerEnvironment::SetDefine(const TCHAR * Name,float Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521690)

<a id="sym-1526483"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 608 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FName Name,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521691)

<a id="sym-1526484"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 609 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FName Name,const FString & Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521692)

<a id="sym-1526485"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 610 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FName Name,uint32 Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521693)

<a id="sym-1526486"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 611 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FName Name,int32 Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521694)

<a id="sym-1526487"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 612 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FName Name,bool Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521695)

<a id="sym-1526488"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 613 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FName Name,float Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521696)

<a id="sym-1526489"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 615 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521697)

<a id="sym-1526490"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 616 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521698)

<a id="sym-1526491"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 617 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,uint32 Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521699)

<a id="sym-1526492"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 618 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,int32 Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521700)

<a id="sym-1526493"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 619 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,bool Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521701)

<a id="sym-1526494"></a>

## FShaderCompilerEnvironment::SetDefine

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 620 · prototype

```
void FShaderCompilerEnvironment::SetDefine(FShaderCompilerDefineNameCache & Name,float Value)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521702)

<a id="sym-1526495"></a>

## FShaderCompilerEnvironment::SetDefineIfUnset

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 622 · function

```
void FShaderCompilerEnvironment::SetDefineIfUnset(const TCHAR * Name,ValueType Value)
```

AST · строки 622–629

```
624 Объявляет — FName NameKey(Name);
625 Если (!ContainsDefinition(NameKey))
627   Вызывает SetDefine(NameKey, Value)
```

<a id="sym-1526496"></a>

## FShaderCompilerEnvironment::SetCompileArgument

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 634 · function

```
void FShaderCompilerEnvironment::SetCompileArgument(const TCHAR * Name,ValueType Value)
```

AST · строки 634–637

```
636 Вызывает CompileArgs.Add(Name, TVariant<bool, float, int32, uint32, FString>(TInPlaceType<ValueType>(), Value))
```

<a id="sym-1526497"></a>

## FShaderCompilerEnvironment::SetCompileArgument

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 640 · function

```
void FShaderCompilerEnvironment::SetCompileArgument(const TCHAR * Name,TVariant<bool,float,int32,uint32,FString> Value)
```

AST · строки 640–643

```
642 Вызывает CompileArgs.Add(Name, MoveTempIfPossible(Value))
```

<a id="sym-1526498"></a>

## FShaderCompilerEnvironment::SetDefineAndCompileArgument

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 647 · function

```
void FShaderCompilerEnvironment::SetDefineAndCompileArgument(const TCHAR * Name,ValueType Value)
```

AST · строки 647–651

```
649 Вызывает SetDefine(Name, Value)
650 Вызывает SetCompileArgument(Name, Value)
```

<a id="sym-1526499"></a>

## FShaderCompilerEnvironment::HasCompileArgument

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 654 · function

```
bool FShaderCompilerEnvironment::HasCompileArgument(const TCHAR * Name) const
```

AST · строки 654–661

```
656 Если (CompileArgs.Contains(Name))
658   Возвращает true
660 Возвращает false
```

<a id="sym-1526500"></a>

## FShaderCompilerEnvironment::GetCompileArgument

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 665 · function

```
ValueType FShaderCompilerEnvironment::GetCompileArgument(const TCHAR * Name,const ValueType & DefaultValue) const
```

AST · строки 665–673

```
667 Объявляет — const TVariant<bool, float, int32, uint32, FString>* StoredValue = CompileArgs.Find(Name);
668 Если (StoredValue && StoredValue->IsType<ValueType>())
670   Возвращает StoredValue->Get<ValueType>()
672 Возвращает DefaultValue
```

<a id="sym-1526501"></a>

## FShaderCompilerEnvironment::GetCompileArgument

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 678 · function

```
bool FShaderCompilerEnvironment::GetCompileArgument(const TCHAR * Name,ValueType & OutValue) const
```

AST · строки 678–687

```
680 Объявляет — const TVariant<bool, float, int32, uint32, FString>* StoredValue = CompileArgs.Find(Name);
681 Если (StoredValue && StoredValue->IsType<ValueType>())
683   Записывает в OutValue значение StoredValue->Get<ValueType>()
684   Возвращает true
686 Возвращает false
```

<a id="sym-1526502"></a>

## FShaderCompilerEnvironment::SetRenderTargetOutputFormat

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 689 · function

```
void FShaderCompilerEnvironment::SetRenderTargetOutputFormat(uint32 RenderTargetIndex,EPixelFormat PixelFormat)
```

AST · строки 689–692

```
691 Вызывает RenderTargetOutputFormatsMap.Add(RenderTargetIndex, UE_PIXELFORMAT_TO_UINT8(PixelFormat))
```

<a id="sym-1526503"></a>

## FShaderCompilerEnvironment::SerializeEverythingButFiles

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 695 · prototype

```
void FShaderCompilerEnvironment::SerializeEverythingButFiles(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521704)

Комментарий исходника

```
This "core" serialization is also used for the hashing the compiler job (where files are handled differently). Should stay in sync with the ShaderCompileWorker.
```

<a id="sym-1526504"></a>

## FShaderCompilerEnvironment::SerializeCompilationDependencies

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 698 · prototype

```
void FShaderCompilerEnvironment::SerializeCompilationDependencies(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521705)

Комментарий исходника

```
Serializes the portions of the environment that are used as input to the backend compilation process (i.e. after all preprocessing)
```

<a id="sym-1526505"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 700 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCompilerEnvironment & Environment)
```

Границы Ctags · строки 700–709

```
703 Операция — Ar << Environment.IncludeVirtualPathToContentsMap
707 Вызывает Environment.SerializeEverythingButFiles(Ar)
708 Возвращает Ar
```

<a id="sym-1526506"></a>

## FShaderCompilerEnvironment::Merge

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 711 · prototype

```
void FShaderCompilerEnvironment::Merge(const FShaderCompilerEnvironment & Other)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521683)

<a id="sym-1526507"></a>

## FShaderCompilerEnvironment::GetDefinitionsAsCommentedCode

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 713 · prototype

```
FString FShaderCompilerEnvironment::GetDefinitionsAsCommentedCode() const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521684)

<a id="sym-1526508"></a>

## FShaderCompilerEnvironment::ContainsDefinition

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 716 · prototype

```
bool FShaderCompilerEnvironment::ContainsDefinition(FName Name) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521703)

<a id="sym-1526509"></a>

## FSharedShaderCompilerEnvironment::~FSharedShaderCompilerEnvironment

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 749 · prototype

```
FSharedShaderCompilerEnvironment::~FSharedShaderCompilerEnvironment()
```

Явное объявление · строки 749–749

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526510"></a>

## ShaderCompileJobPriorityToString

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 833 · function

```
const TCHAR * ShaderCompileJobPriorityToString(EShaderCompileJobPriority InPriority)
```

AST · строки 833–845

```
835 Выбор ветви — switch (InPriority)
837   Ветка EShaderCompileJobPriority::None
837     Возвращает TEXT("None")
838   Ветка EShaderCompileJobPriority::Low
838     Возвращает TEXT("Low")
839   Ветка EShaderCompileJobPriority::Normal
839     Возвращает TEXT("Normal")
840   Ветка EShaderCompileJobPriority::High
840     Возвращает TEXT("High")
841   Ветка EShaderCompileJobPriority::ExtraHigh
841     Возвращает TEXT("ExtraHigh")
842   Ветка EShaderCompileJobPriority::ForceLocal
842     Возвращает TEXT("ForceLocal")
843   Ветка default
843     Вызывает checkNoEntry()
843     Возвращает TEXT("")
```

<a id="sym-1526511"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 862 · prototype

```
ENUM_CLASS_FLAGS(EShaderCodeFeatures)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1526512"></a>

## FShaderCodeVendorExtension::FShaderCodeVendorExtension

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 905 · prototype

```
FShaderCodeVendorExtension::FShaderCodeVendorExtension()
```

Явное объявление · строки 905–905

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526513"></a>

## FShaderCodeVendorExtension::FShaderCodeVendorExtension

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 906 · function

```
FShaderCodeVendorExtension::FShaderCodeVendorExtension(EGpuVendorId InVendorId,uint16 InBufferIndex,uint16 InBaseIndex,uint16 InSize,EShaderParameterType InType,bool InIsOptional=false)
```

AST · строки 906–911

```
907 Инициализирует — : VendorId(InVendorId) , Parameter(InBufferIndex, InBaseIndex, InSize, InType) , bIsOptional(InIsOptional)
910 Пустое тело функции.
```

<a id="sym-1526514"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 913 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeVendorExtension & Extension)
```

Границы Ctags · строки 913–916

```
915 Возвращает Ar << Extension.VendorId << Extension.Parameter
```

<a id="sym-1526515"></a>

## operator ==

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 918 · function

```
bool operator ==(const FShaderCodeVendorExtension & A,const FShaderCodeVendorExtension & B)
```

AST · строки 918–921

```
920 Возвращает A.VendorId == B.VendorId && A.Parameter == B.Parameter
```

<a id="sym-1526516"></a>

## operator !=

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 923 · function

```
bool operator !=(const FShaderCodeVendorExtension & A,const FShaderCodeVendorExtension & B)
```

AST · строки 923–926

```
925 Возвращает !(A == B)
```

<a id="sym-1526517"></a>

## FSpecializationConstantData::Sort

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 938 · function

```
void FSpecializationConstantData::Sort()
```

AST · строки 938–950

```
940 Перебор — for (TArray<int32>& Array : Values)
942   Вызывает Array.Sort()
945 Перебор — for (TPair<uint32, TArray<uint32>>& Pair : Exclusions)
947   Вызывает Pair.Value.Sort()
949 Вызывает Exclusions.Sort([](const TPair<uint32, TArray<uint32>>& PairA, const TPair<uint32, TArray<uint32>>& PairB) { return PairA.Key < PairB.Key; })
```

<a id="sym-1526518"></a>

## FSpecializationConstantData::Sort::__anon553e2f540302

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 949 · function

```
FSpecializationConstantData::Sort::__anon553e2f540302(const TPair<uint32, TArray<uint32>>& PairA, const TPair<uint32, TArray<uint32>>& PairB)
```

Лямбда AST · строки 949–949

```
949 Захват лямбды — []
949 Возвращает PairA.Key < PairB.Key
```

<a id="sym-1526519"></a>

## FSpecializationConstantData::GetExclusionMap

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 952 · function

```
TMap<uint32,TArray<uint32>> FSpecializationConstantData::GetExclusionMap() const
```

AST · строки 952–960

```
954 Объявляет — TMap<uint32, TArray<uint32>> ExclusionMap;
955 Перебор — for (const TPair<uint32, TArray<uint32>>& Pair : Exclusions)
957   Вызывает ExclusionMap.Add(Pair)
959 Возвращает ExclusionMap
```

<a id="sym-1526520"></a>

## FSpecializationConstantData::SetExclusionMap

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 962 · function

```
void FSpecializationConstantData::SetExclusionMap(TMap<uint32,TArray<uint32>> && ExclusionMap)
```

AST · строки 962–968

```
964 Перебор — for (TPair<uint32, TArray<uint32>>& Pair : ExclusionMap)
966   Вызывает Exclusions.Emplace(Pair.Key, MoveTemp(Pair.Value))
```

<a id="sym-1526521"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 971 · function

```
FArchive & operator <<(FArchive & Ar,FSpecializationConstantData & SpecializationConstantData)
```

Границы Ctags · строки 971–974

```
973 Возвращает Ar << SpecializationConstantData.Values << SpecializationConstantData.Exclusions
```

<a id="sym-1526522"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 977 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeValidationStride & ShaderCodeValidationStride)
```

Границы Ctags · строки 977–980

```
979 Возвращает Ar << ShaderCodeValidationStride.BindPoint << ShaderCodeValidationStride.Stride
```

<a id="sym-1526523"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 982 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeValidationType & ShaderCodeValidationType)
```

Границы Ctags · строки 982–985

```
984 Возвращает Ar << ShaderCodeValidationType.BindPoint << ShaderCodeValidationType.Type
```

<a id="sym-1526524"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 987 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeValidationUBSize & ShaderCodeValidationSize)
```

Границы Ctags · строки 987–990

```
989 Возвращает Ar << ShaderCodeValidationSize.BindPoint << ShaderCodeValidationSize.Size
```

<a id="sym-1526525"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1004 · function

```
FArchive & operator <<(FArchive & Ar,FShaderCodeValidationExtension & Extension)
```

Границы Ctags · строки 1004–1012

```
1006 Операция — Ar << Extension.Version
1007 Операция — Ar << Extension.ShaderCodeValidationStride
1008 Операция — Ar << Extension.ShaderCodeValidationSRVType
1009 Операция — Ar << Extension.ShaderCodeValidationUAVType
1010 Операция — Ar << Extension.ShaderCodeValidationUBSize
1011 Возвращает Ar
```

<a id="sym-1526526"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1021 · function

```
FArchive & operator <<(FArchive & Ar,FShaderDiagnosticData & ShaderCodeDiagnosticData)
```

Границы Ctags · строки 1021–1024

```
1023 Возвращает Ar << ShaderCodeDiagnosticData.Hash << ShaderCodeDiagnosticData.Message
```

<a id="sym-1526527"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1035 · function

```
FArchive & operator <<(FArchive & Ar,FShaderDiagnosticExtension & Extension)
```

Границы Ctags · строки 1035–1040

```
1037 Операция — Ar << Extension.Version
1038 Операция — Ar << Extension.ShaderDiagnosticDatas
1039 Возвращает Ar
```

<a id="sym-1526528"></a>

## FShaderCodeReader::FShaderCodeReader

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1056 · function

```
FShaderCodeReader::FShaderCodeReader(TConstArrayView<uint8> InShaderCode)
```

AST · строки 1056–1060

```
1057 Инициализирует — : ShaderCode(InShaderCode)
1059 Вызывает check(ShaderCode.Num())
```

<a id="sym-1526529"></a>

## FShaderCodeReader::GetActualShaderCodeSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1062 · function

```
uint32 FShaderCodeReader::GetActualShaderCodeSize() const
```

AST · строки 1062–1065

```
1064 Возвращает ShaderCode.Num() - GetOptionalDataSize()
```

<a id="sym-1526530"></a>

## FShaderCodeReader::GetOffsetShaderCode

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1067 · function

```
TConstArrayView<uint8> FShaderCodeReader::GetOffsetShaderCode(int32 Offset)
```

AST · строки 1067–1070

```
1069 Возвращает MakeConstArrayView(ShaderCode.GetData() + Offset, GetActualShaderCodeSize() - Offset)
```

<a id="sym-1526531"></a>

## FShaderCodeReader::FindOptionalData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1074 · function

```
const T * FShaderCodeReader::FindOptionalData() const
```

AST · строки 1074–1077

```
1076 Возвращает (const T*)FindOptionalData(T::Key, sizeof(T))
```

<a id="sym-1526532"></a>

## FShaderCodeReader::FindOptionalData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1082 · function

```
const uint8 * FShaderCodeReader::FindOptionalData(EShaderOptionalDataKey InKey,uint8 ValueSize) const
```

AST · строки 1082–1110

```
1084 Вызывает check(ValueSize)
1086 Объявляет — const uint8* End = &ShaderCode[0] + ShaderCode.Num();
1088 Объявляет — int32 LocalOptionalDataSize = GetOptionalDataSize();
1090 Объявляет — const uint8* Start = End - LocalOptionalDataSize;
1092 Записывает в End значение End - sizeof(LocalOptionalDataSize)
1093 Объявляет — const uint8* Current = Start;
1095 Цикл с условием — while(Current < End)
1097   Объявляет — EShaderOptionalDataKey Key = EShaderOptionalDataKey(*Current++);
1098   Объявляет — uint32 Size = *((const unaligned_uint32*)Current);
1099   Обновляет Current операцией += с sizeof(Size)
1101   Если (Key == InKey && Size == ValueSize)
1103     Возвращает Current
1106   Обновляет Current операцией += с Size
1109 Возвращает 0
```

<a id="sym-1526533"></a>

## FShaderCodeReader::FindOptionalData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1112 · function

```
const ANSICHAR * FShaderCodeReader::FindOptionalData(EShaderOptionalDataKey InKey) const
```

AST · строки 1112–1140

```
1114 Вызывает check(ShaderCode.Num() >= 4)
1116 Объявляет — const uint8* End = &ShaderCode[0] + ShaderCode.Num();
1118 Объявляет — int32 LocalOptionalDataSize = GetOptionalDataSize();
1120 Объявляет — const uint8* Start = End - LocalOptionalDataSize;
1122 Записывает в End значение End - sizeof(LocalOptionalDataSize)
1123 Объявляет — const uint8* Current = Start;
1125 Цикл с условием — while(Current < End)
1127   Объявляет — EShaderOptionalDataKey Key = EShaderOptionalDataKey(*Current++);
1128   Объявляет — uint32 Size = *((const unaligned_uint32*)Current);
1129   Обновляет Current операцией += с sizeof(Size)
1131   Если (Key == InKey)
1133     Возвращает (ANSICHAR*)Current
1136   Обновляет Current операцией += с Size
1139 Возвращает 0
```

<a id="sym-1526534"></a>

## FShaderCodeReader::FindOptionalDataAndSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1143 · function

```
const uint8 * FShaderCodeReader::FindOptionalDataAndSize(EShaderOptionalDataKey InKey,int32 & OutSize) const
```

AST · строки 1143–1173

```
1145 Вызывает check(ShaderCode.Num() >= 4)
1147 Объявляет — const uint8* End = &ShaderCode[0] + ShaderCode.Num();
1149 Объявляет — int32 LocalOptionalDataSize = GetOptionalDataSize();
1151 Объявляет — const uint8* Start = End - LocalOptionalDataSize;
1153 Записывает в End значение End - sizeof(LocalOptionalDataSize)
1154 Объявляет — const uint8* Current = Start;
1156 Цикл с условием — while (Current < End)
1158   Объявляет — EShaderOptionalDataKey Key = EShaderOptionalDataKey(*Current++);
1159   Объявляет — uint32 Size = *((const unaligned_uint32*)Current);
1160   Обновляет Current операцией += с sizeof(Size)
1162   Если (Key == InKey)
1164     Записывает в OutSize значение Size
1165     Возвращает Current
1168   Обновляет Current операцией += с Size
1171 Записывает в OutSize значение -1
1172 Возвращает nullptr
```

<a id="sym-1526535"></a>

## FShaderCodeReader::GetOptionalDataSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1175 · function

```
int32 FShaderCodeReader::GetOptionalDataSize() const
```

AST · строки 1175–1190

```
1177 Если (ShaderCode.Num() < sizeof(int32))
1179   Возвращает 0
1182 Объявляет — const uint8* End = &ShaderCode[0] + ShaderCode.Num();
1184 Объявляет — int32 LocalOptionalDataSize = ((const unaligned_int32*)End)[-1];
1186 Вызывает check(LocalOptionalDataSize >= 0)
1187 Вызывает check(ShaderCode.Num() >= LocalOptionalDataSize)
1189 Возвращает LocalOptionalDataSize
```

<a id="sym-1526536"></a>

## FShaderCodeReader::GetShaderCodeSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1192 · function

```
int32 FShaderCodeReader::GetShaderCodeSize() const
```

AST · строки 1192–1195

```
1194 Возвращает ShaderCode.Num() - GetOptionalDataSize()
```

<a id="sym-1526537"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1200 · prototype

```
FArchive & operator <<(FArchive & Ar,FSharedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521812)

<a id="sym-1526538"></a>

## FShaderCodeResource::GetCodeView

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1229 · function

```
TConstArrayView<uint8> FShaderCodeResource::GetCodeView() const
```

AST · строки 1229–1232

```
1231 Возвращает MakeConstArrayView(reinterpret_cast<const uint8*>(Code.GetData()), static_cast<int32>(Code.GetSize()))
```

<a id="sym-1526539"></a>

## FShaderCodeResource::GetCodeBuffer

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1235 · function

```
FSharedBuffer FShaderCodeResource::GetCodeBuffer() const
```

AST · строки 1235–1238

```
1237 Возвращает Code
```

<a id="sym-1526540"></a>

## FShaderCodeResource::GetSymbolsBuffer

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1241 · function

```
FCompressedBuffer FShaderCodeResource::GetSymbolsBuffer() const
```

AST · строки 1241–1244

```
1243 Возвращает Symbols
```

<a id="sym-1526541"></a>

## FShaderCodeResource::GetCacheBuffer

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1247 · function

```
FCompositeBuffer FShaderCodeResource::GetCacheBuffer() const
```

Возвращает результат FCompositeBuffer с аргументами Header, Code. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1250

```
1249 Возвращает FCompositeBuffer(Header, Code)
```

<a id="sym-1526542"></a>

## FShaderCodeResource::Unpack

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1255 · function

```
FCompositeBuffer FShaderCodeResource::Unpack(FSharedBuffer MonolithicBuffer)
```

AST · строки 1255–1262

```
1257 Объявляет — FMemoryView FullBufferView = MonolithicBuffer.GetView();
1259 Возвращает FCompositeBuffer( MonolithicBuffer.MakeView(FullBufferView.Left(sizeof(FHeader)), MonolithicBuffer), MonolithicBuffer.MakeView(FullBufferView.RightChop(sizeof(FHeader)), MonolithicBuffer))
```

<a id="sym-1526543"></a>

## FShaderCodeResource::PopulateFromComposite

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1267 · function

```
void FShaderCodeResource::PopulateFromComposite(FCompositeBuffer CacheBuffer,FCompressedBuffer SymbolsBuffer)
```

AST · строки 1267–1274

```
1269 Вызывает check(CacheBuffer.GetSegments().Num() == 2)
1270 Записывает в Header значение CacheBuffer.GetSegments()[0]
1271 Вызывает check(Header.GetSize() == sizeof(FHeader))
1272 Записывает в Code значение CacheBuffer.GetSegments()[1]
1273 Записывает в Symbols значение SymbolsBuffer
```

<a id="sym-1526544"></a>

## FShaderCodeResource::PopulateHeader

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1280 · function

```
void FShaderCodeResource::PopulateHeader(int32 UncompressedSize,int32 ShaderCodeSize,EShaderFrequency Frequency)
```

AST · строки 1280–1285

```
1282 Вызывает check(Code)
1283 Объявляет — FHeader HeaderData{ UncompressedSize, ShaderCodeSize, Frequency };
1284 Записывает в Header значение FSharedBuffer::Clone(&HeaderData, sizeof(HeaderData))
```

<a id="sym-1526545"></a>

## FShaderCodeResource::GetUncompressedSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1288 · function

```
int32 FShaderCodeResource::GetUncompressedSize() const
```

AST · строки 1288–1292

```
1290 Вызывает check(Header)
1291 Возвращает reinterpret_cast<const FHeader*>(Header.GetData())->UncompressedSize
```

<a id="sym-1526546"></a>

## FShaderCodeResource::GetShaderCodeSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1295 · function

```
int32 FShaderCodeResource::GetShaderCodeSize() const
```

AST · строки 1295–1299

```
1297 Вызывает check(Header)
1298 Возвращает reinterpret_cast<const FHeader*>(Header.GetData())->ShaderCodeSize
```

<a id="sym-1526547"></a>

## FShaderCodeResource::GetFrequency

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1302 · function

```
EShaderFrequency FShaderCodeResource::GetFrequency() const
```

AST · строки 1302–1306

```
1304 Вызывает check(Header)
1305 Возвращает reinterpret_cast<const FHeader*>(Header.GetData())->Frequency
```

<a id="sym-1526548"></a>

## FShaderCode::FShaderCode

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1338 · function

```
FShaderCode::FShaderCode()
```

AST · строки 1338–1346

```
1339 Инициализирует — : OptionalDataSize(0) , UncompressedSize(0) , CompressionFormat(NAME_None) , OodleCompressor(FOodleDataCompression::ECompressor::NotSet) , OodleLevel(FOodleDataCompression::ECompressionLevel::None) , ShaderCodeSize(0)
1345 Пустое тело функции.
```

<a id="sym-1526549"></a>

## FShaderCode::FinalizeShaderCode

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1349 · function

```
void FShaderCode::FinalizeShaderCode(FCompressedBuffer OverrideSymbolsBuffer=FCompressedBuffer ()) const
```

AST · строки 1349–1364

```
1351 Если (OptionalDataSize != -1)
1353   Вызывает checkf(UncompressedSize == 0, TEXT("FShaderCode::FinalizeShaderCode() was called after compressing the code"))
1354   Обновляет OptionalDataSize операцией += с sizeof(OptionalDataSize)
1355   Вызывает ShaderCodeWithOptionalData.Append((const uint8*)&OptionalDataSize, sizeof(OptionalDataSize))
1356   Записывает в OptionalDataSize значение -1
1360   Вызывает check(OverrideSymbolsBuffer.IsNull() || SymbolData.IsEmpty())
1361   Записывает в ShaderCodeResource.Code значение MakeSharedBufferFromArray(MoveTemp(ShaderCodeWithOptionalData))
1362   Записывает в ShaderCodeResource.Symbols значение !OverrideSymbolsBuffer.IsNull() ? OverrideSymbolsBuffer : FCompressedBuffer::Compress(MakeSharedBufferFromArray(MoveTemp(SymbolData)))
```

<a id="sym-1526550"></a>

## FShaderCode::Compress

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1366 · prototype

```
void FShaderCode::Compress(FName ShaderCompressionFormat,FOodleDataCompression::ECompressor InOodleCompressor,FOodleDataCompression::ECompressionLevel InOodleLevel)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521810)

<a id="sym-1526551"></a>

## FShaderCode::GetWriteAccess

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1369 · function

```
TArray<uint8> & FShaderCode::GetWriteAccess()
```

Границы Ctags · строки 1369–1374

```
1371 Вызывает checkf(OptionalDataSize != -1, TEXT("Tried to add ShaderCode after being finalized!"))
1372 Вызывает checkf(OptionalDataSize == 0, TEXT("Tried to add ShaderCode after adding Optional data!"))
1373 Возвращает ShaderCodeWithOptionalData
```

<a id="sym-1526552"></a>

## FShaderCode::GetSymbolWriteAccess

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1376 · function

```
TArray<uint8> & FShaderCode::GetSymbolWriteAccess()
```

Границы Ctags · строки 1376–1380

```
1378 Вызывает checkf(OptionalDataSize != -1, TEXT("Tried to add shader symbols after being finalized!"))
1379 Возвращает SymbolData
```

<a id="sym-1526553"></a>

## FShaderCode::GetSymbolReadView

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1382 · function

```
TConstArrayView<uint8> FShaderCode::GetSymbolReadView() const
```

AST · строки 1382–1386

```
1384 Вызывает checkf(OptionalDataSize != -1, TEXT("Tried to read uncompressed symbol data from bytecode after FinalizeShaderCode was called (which compresses the symbol data)"))
1385 Возвращает SymbolData
```

<a id="sym-1526554"></a>

## FShaderCode::GetShaderCodeSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1388 · function

```
int32 FShaderCode::GetShaderCodeSize() const
```

AST · строки 1388–1410

```
1391 Если (ShaderCodeSize != 0)
1393   Возвращает ShaderCodeSize
1395 Иначе
1397   Вызывает FinalizeShaderCode()
1399   Если (UncompressedSize != 0)
1401     Возвращает ShaderCodeResource.GetShaderCodeSize()
1403   Иначе
1406     Объявляет — FShaderCodeReader Wrapper(ShaderCodeResource.GetCodeView());
1407     Возвращает Wrapper.GetShaderCodeSize()
```

<a id="sym-1526555"></a>

## FShaderCode::GetReadView

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1413 · function

```
TConstArrayView<uint8> FShaderCode::GetReadView() const
```

AST · строки 1413–1418

```
1415 Вызывает FinalizeShaderCode()
1417 Возвращает ShaderCodeResource.GetCodeView()
```

<a id="sym-1526556"></a>

## FShaderCode::IsCompressed

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1420 · function

```
bool FShaderCode::IsCompressed() const
```

Результат определяет оператор != для левого операнда UncompressedSize и правого операнда 0.

AST · строки 1420–1423

```
1422 Возвращает UncompressedSize != 0
```

<a id="sym-1526557"></a>

## FShaderCode::GetCompressionFormat

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1425 · function

```
FName FShaderCode::GetCompressionFormat() const
```

AST · строки 1425–1428

```
1427 Возвращает CompressionFormat
```

<a id="sym-1526558"></a>

## FShaderCode::GetOodleCompressor

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1430 · function

```
FOodleDataCompression::ECompressor FShaderCode::GetOodleCompressor() const
```

AST · строки 1430–1433

```
1432 Возвращает OodleCompressor
```

<a id="sym-1526559"></a>

## FShaderCode::GetOodleLevel

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1435 · function

```
FOodleDataCompression::ECompressionLevel FShaderCode::GetOodleLevel() const
```

AST · строки 1435–1438

```
1437 Возвращает OodleLevel
```

<a id="sym-1526560"></a>

## FShaderCode::GetUncompressedSize

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1440 · function

```
int32 FShaderCode::GetUncompressedSize() const
```

AST · строки 1440–1443

```
1442 Возвращает UncompressedSize
```

<a id="sym-1526561"></a>

## FShaderCode::AddOptionalData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1447 · function

```
void FShaderCode::AddOptionalData(const T & In)
```

AST · строки 1447–1450

```
1449 Вызывает AddOptionalData(T::Key, (uint8*)&In, sizeof(T))
```

<a id="sym-1526562"></a>

## FShaderCode::AddOptionalData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1456 · function

```
void FShaderCode::AddOptionalData(EShaderOptionalDataKey Key,const uint8 * ValuePtr,uint32 ValueSize)
```

AST · строки 1456–1467

```
1458 Вызывает check(ValuePtr)
1461 Вызывает check(OptionalDataSize >= 0)
1463 Вызывает ShaderCodeWithOptionalData.Add(uint8(Key))
1464 Вызывает ShaderCodeWithOptionalData.Append((const uint8*)&ValueSize, sizeof(ValueSize))
1465 Вызывает ShaderCodeWithOptionalData.Append(ValuePtr, ValueSize)
1466 Обновляет OptionalDataSize операцией += с sizeof(uint8) + sizeof(ValueSize) + (uint32)ValueSize
```

<a id="sym-1526563"></a>

## FShaderCode::AddOptionalData

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1472 · function

```
void FShaderCode::AddOptionalData(EShaderOptionalDataKey Key,const ANSICHAR * InString)
```

AST · строки 1472–1476

```
1474 Объявляет — uint32 Size = FCStringAnsi::Strlen(InString) + 1;
1475 Вызывает AddOptionalData(Key, (uint8*)InString, Size)
```

<a id="sym-1526564"></a>

## FShaderCode::GetFinalizedResource

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1479 · prototype

```
const FShaderCodeResource & FShaderCode::GetFinalizedResource(EShaderFrequency Frequency,FShaderHash OutputHash) const
```

[Разбор связанной реализации](symbols-1522.md#sym-1521811)

Комментарий исходника

```
Populates FShaderCodeResource's header buffer and returns the fully populated resource struct
```

<a id="sym-1526565"></a>

## FShaderCode::SetFromResource

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1481 · function

```
void FShaderCode::SetFromResource(FShaderCodeResource && Resource)
```

AST · строки 1481–1495

```
1483 Записывает в ShaderCodeResource значение MoveTemp(Resource)
1485 Записывает в OptionalDataSize значение -1
1486 Записывает в ShaderCodeSize значение ShaderCodeResource.GetShaderCodeSize()
1489 Объявляет — int32 ResourceUncompressedSize = ShaderCodeResource.GetUncompressedSize();
1490 Записывает в UncompressedSize значение ResourceUncompressedSize == ShaderCodeResource.Code.GetSize() ? 0 : ResourceUncompressedSize
1493 Записывает в CompressionFormat значение GetShaderCompressionFormat()
1494 Вызывает GetShaderCompressionOodleSettings(OodleCompressor, OodleLevel)
```

<a id="sym-1526566"></a>

## GetShaderSourceFilePath

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1504 · prototype

```
FString GetShaderSourceFilePath(const FString & VirtualFilePath,TArray<struct FShaderCompilerError> * CompileErrors=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521742)

Комментарий исходника

```
Convert the virtual shader path to an actual file system path.
CompileErrors output array is optional.
```

<a id="sym-1526567"></a>

## ParseVirtualShaderFilename

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1512 · prototype

```
FString ParseVirtualShaderFilename(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521743)

Комментарий исходника

```
Converts an absolute or relative shader filename to a filename relative to
the shader directory.
@param InFilename - The shader filename.
@returns a filename relative to the shaders directory.
```

<a id="sym-1526568"></a>

## ReplaceVirtualFilePathForShaderPlatform

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1515 · prototype

```
bool ReplaceVirtualFilePathForShaderPlatform(FString & InOutVirtualFilePath,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521744)

Комментарий исходника

```
Replaces virtual platform path with appropriate path for a given ShaderPlatform. Returns true if path was changed.
```

<a id="sym-1526569"></a>

## ReplaceVirtualFilePathForShaderAutogen

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1518 · prototype

```
bool ReplaceVirtualFilePathForShaderAutogen(FString & InOutVirtualFilePath,EShaderPlatform ShaderPlatform,const FName * InShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521746)

Комментарий исходника

```
Replaces virtual platform path with appropriate autogen path for a given ShaderPlatform. Returns true if path was changed.
```

<a id="sym-1526570"></a>

## LoadShaderSourceFileChecked

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1521 · prototype

```
void LoadShaderSourceFileChecked(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FString & OutFileContents,const FName * ShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521757)

Комментарий исходника

```
Loads the shader file with the given name.  If the shader file couldn't be loaded, throws a fatal error.
```

<a id="sym-1526571"></a>

## GetShaderIncludes

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1526 · prototype

```
void GetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit=100,const FName * ShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521769)

Комментарий исходника

```
Recursively populates IncludeFilenames with the include filenames from Filename
```

<a id="sym-1526572"></a>

## GetShaderIncludes

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1527 · prototype

```
void GetShaderIncludes(const TCHAR * EntryPointVirtualFilePath,const TCHAR * VirtualFilePath,const FString & FileContents,TArray<FString> & IncludeVirtualFilePaths,EShaderPlatform ShaderPlatform,uint32 DepthLimit=100,const FName * ShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521770)

<a id="sym-1526573"></a>

## GetShaderFileHash

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1536 · prototype

```
const class FSHAHash & GetShaderFileHash(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521773)

Комментарий исходника

```
Calculates a Hash for the given filename if it does not already exist in the Hash cache.
@param Filename - shader file to Hash
@param ShaderPlatform - shader platform to Hash
@return Reference to the Hash created and stored for the file, or to an empty FSHAHash if not found.
Logs an error if the file is not loadable.
```

<a id="sym-1526574"></a>

## TryGetShaderFileHash

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1544 · prototype

```
const FSHAHash * TryGetShaderFileHash(const TCHAR * VirtualFilePath,EShaderPlatform ShaderPlatform,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521774)

Комментарий исходника

```
Calculates a Hash for the given filename if it does not already exist in the Hash cache.
@param Filename - shader file to Hash
@param ShaderPlatform - shader platform to Hash
@param OutErrorMessage - If non-null, receives the errormessage if nullptr is returned.
@return Pointer to the Hash created and stored for the file, or nullptr if not found.
```

<a id="sym-1526575"></a>

## GetShaderFilesHash

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1550 · prototype

```
const class FSHAHash & GetShaderFilesHash(const TArray<FString> & VirtualFilePaths,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521775)

Комментарий исходника

```
Calculates a Hash for the list of filenames if it does not already exist in the Hash cache.
```

<a id="sym-1526576"></a>

## PrimeShaderFileHashCache

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1559 · prototype

```
void PrimeShaderFileHashCache(TArrayView<const FString> VirtualFilePaths,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521776)

Комментарий исходника

```
Primes the shader file hash cache for a batch of virtual file paths, acquiring each lock only
once for the entire batch rather than once per file. Prefer this over repeated TryGetShaderFileHash
calls when pre-warming the cache for a known set of files.
@param VirtualFilePaths - List of virtual shader file paths to prime.
@param ShaderPlatform   - Shader platform the hashes are for.
```

<a id="sym-1526577"></a>

## FlushShaderFileCache

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1565 · prototype

```
void FlushShaderFileCache()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521786)

Комментарий исходника

```
Flushes the shader file and CRC cache, and regenerates the binary shader files if necessary.
Allows shader source files to be re-read properly even if they've been modified since startup.
```

<a id="sym-1526578"></a>

## InvalidateShaderFileCacheEntry

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1568 · prototype

```
void InvalidateShaderFileCacheEntry(const TCHAR * InVirtualFilePath,EShaderPlatform InShaderPlatform,const FName * InShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521787)

Комментарий исходника

```
Invalidates a single entry in the shader file and CRC caches.
```

<a id="sym-1526579"></a>

## VerifyShaderSourceFiles

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1570 · prototype

```
void VerifyShaderSourceFiles(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521740)

<a id="sym-1526580"></a>

## UpdateReferencedUniformBufferNames

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1582 · prototype

```
void UpdateReferencedUniformBufferNames(TArrayView<const FShaderType * > OutdatedShaderTypes,TArrayView<const FVertexFactoryType * > OutdatedFactoryTypes,TArrayView<const FShaderPipelineType * > OutdatedShaderPipelineTypes)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521788)

Комментарий исходника

```
Force updates each shader/pipeline type provided to update their list of referenced uniform buffers.
```

<a id="sym-1526581"></a>

## GenerateReferencedUniformBuffers

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1588 · prototype

```
void GenerateReferencedUniformBuffers(const TCHAR * SourceFilename,const TCHAR * ShaderTypeName,const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables,TSet<const FShaderParametersMetadata * > & UniformBuffers)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521789)

Комментарий исходника

```
Parses the given source file and its includes for references of uniform buffers.
```

<a id="sym-1526582"></a>

## FUniformBufferNameSortOrder::operator ()

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1596 · function

```
bool FUniformBufferNameSortOrder::operator ()(const TCHAR * Name1,const TCHAR * Name2) const
```

AST · строки 1596–1599

```
1598 Возвращает FCString::Strcmp(Name1, Name2) < 0
```

<a id="sym-1526583"></a>

## GetShaderTypeLayoutHash

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1605 · prototype

```
FSHAHash GetShaderTypeLayoutHash(const FTypeLayoutDesc & TypeDesc,FPlatformTypeLayoutParameters LayoutParameters)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521791)

Комментарий исходника

```
Return the hash of the given type layout for a partical platform type layout. This function employs caching to avoid re-hashing the same parameters several times.
```

<a id="sym-1526584"></a>

## AppendKeyStringShaderDependencies

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1613 · prototype

```
void AppendKeyStringShaderDependencies(TConstArrayView<FShaderTypeDependency> ShaderTypeDependencies,FPlatformTypeLayoutParameters LayoutParams,FString & OutKeyString,bool bIncludeSourceHashes=true)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521792)

Комментарий исходника

```
Appends information to a KeyString for a given shader to reflect its dependencies
```

<a id="sym-1526585"></a>

## AppendKeyStringShaderDependencies

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1619 · prototype

```
void AppendKeyStringShaderDependencies(TConstArrayView<FShaderTypeDependency> ShaderTypeDependencies,TConstArrayView<FShaderPipelineTypeDependency> ShaderPipelineTypeDependencies,TConstArrayView<FVertexFactoryTypeDependency> VertexFactoryTypeDependencies,FPlatformTypeLayoutParameters LayoutParams,FString & OutKeyString,bool bIncludeSourceHashes=true)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521793)

<a id="sym-1526586"></a>

## AppendShaderDependencies

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1626 · prototype

```
void AppendShaderDependencies(FShaderKeyGenerator & KeyGen,TConstArrayView<FShaderTypeDependency> ShaderTypeDependencies,TConstArrayView<FShaderPipelineTypeDependency> ShaderPipelineTypeDependencies,TConstArrayView<FVertexFactoryTypeDependency> VertexFactoryTypeDependencies,FPlatformTypeLayoutParameters LayoutParams,bool bIncludeSourceHashes=true)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521794)

<a id="sym-1526587"></a>

## MakeInjectedShaderCodeBlock

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1638 · prototype

```
FString MakeInjectedShaderCodeBlock(const TCHAR * BlockName,const FString & CodeToInject)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521796)

Комментарий исходника

```
Create a block of source code to be injected in the preprocessed shader code. The Block will be put into a #line directive
to show up in case shader compilation failures happen in this code block.
```

<a id="sym-1526588"></a>

## AllShaderSourceDirectoryMappings

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1644 · prototype

```
const TMap<FString,FString> & AllShaderSourceDirectoryMappings()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521806)

Комментарий исходника

```
Returns the map virtual shader directory path -> real shader directory path.
```

<a id="sym-1526589"></a>

## ResetAllShaderSourceDirectoryMappings

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1647 · prototype

```
void ResetAllShaderSourceDirectoryMappings()
```

[Разбор связанной реализации](symbols-1522.md#sym-1521807)

Комментарий исходника

```
Hook for shader compile worker to reset the directory mappings.
```

<a id="sym-1526590"></a>

## AddShaderSourceDirectoryMapping

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1654 · prototype

```
void AddShaderSourceDirectoryMapping(const FString & VirtualShaderDirectory,const FString & RealShaderDirectory)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521808)

Комментарий исходника

```
Maps a real shader directory existing on disk to a virtual shader directory.
@param VirtualShaderDirectory Unique absolute path of the virtual shader directory (ex: /Project).
@param RealShaderDirectory FPlatformProcess::BaseDir() relative path of the directory map.
```

<a id="sym-1526591"></a>

## AddShaderSourceSharedVirtualDirectory

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1659 · prototype

```
void AddShaderSourceSharedVirtualDirectory(const FString & VirtualShaderDirectory)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521809)

Комментарий исходника

```
Specifies that the virtual shader directory and all subdirectories should contain only .h files that are shared between C++ / shader
@param VirtualShaderDirectory Unique absolute path of the virtual shader directory (ex: /Project/Shared/).
```

<a id="sym-1526592"></a>

## AddShaderSourceFileEntry

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1661 · prototype

```
void AddShaderSourceFileEntry(TArray<FString> & OutVirtualFilePaths,FString VirtualFilePath,EShaderPlatform ShaderPlatform,const FName * ShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521738)

<a id="sym-1526593"></a>

## GetAllVirtualShaderSourcePaths

Source/Runtime/RenderCore/Public/ShaderCore.h, строка 1662 · prototype

```
void GetAllVirtualShaderSourcePaths(TArray<FString> & OutVirtualFilePaths,EShaderPlatform ShaderPlatform,const FName * ShaderPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1522.md#sym-1521739)

<a id="sym-1526594"></a>

## FShaderMapAssetAssociations::FAssociatedAssetData::MergeSource

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 66 · function

```
void FShaderMapAssetAssociations::FAssociatedAssetData::MergeSource(ECookShaderLibrarySource InCookSource)
```

AST · строки 66–69

```
68 Записывает в LatestSource значение (ECookShaderLibrarySource)FMath::Min((uint8)LatestSource, (uint8)InCookSource)
```

<a id="sym-1526595"></a>

## FShaderMapAssetAssociations::IsEmpty

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 78 · function

```
bool FShaderMapAssetAssociations::IsEmpty() const
```

Возвращает результат ShaderMapToAssets.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает ShaderMapToAssets.IsEmpty()
```

<a id="sym-1526596"></a>

## FShaderMapAssetAssociations::GetAllocatedSize

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 83 · function

```
SIZE_T FShaderMapAssetAssociations::GetAllocatedSize() const
```

AST · строки 83–86

```
85 Возвращает ShaderMapToAssets.GetAllocatedSize() + AssetToShaderMaps.GetAllocatedSize()
```

<a id="sym-1526597"></a>

## FShaderMapAssetAssociations::ViewAssets

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 88 · function

```
TMap<FName,FAssociatedAssetData> & FShaderMapAssetAssociations::ViewAssets()
```

Границы Ctags · строки 88–91

```
90 Возвращает AssetToShaderMaps
```

<a id="sym-1526598"></a>

## FShaderMapAssetAssociations::ViewAssets

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 93 · function

```
const TMap<FName,FAssociatedAssetData> & FShaderMapAssetAssociations::ViewAssets() const
```

Границы Ctags · строки 93–96

```
95 Возвращает AssetToShaderMaps
```

<a id="sym-1526599"></a>

## FShaderMapAssetAssociations::ViewShaderMaps

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 98 · function

```
const TMap<FShaderHash,FShaderMapAssetPaths> & FShaderMapAssetAssociations::ViewShaderMaps() const
```

Границы Ctags · строки 98–101

```
100 Возвращает ShaderMapToAssets
```

<a id="sym-1526600"></a>

## FShaderMapAssetAssociations::FindAsset

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 103 · function

```
FAssociatedAssetData * FShaderMapAssetAssociations::FindAsset(FName AssetName)
```

Возвращает результат AssetToShaderMaps.Find с аргументами AssetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–106

```
105 Возвращает AssetToShaderMaps.Find(AssetName)
```

<a id="sym-1526601"></a>

## FShaderMapAssetAssociations::FindAsset

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 108 · function

```
const FAssociatedAssetData * FShaderMapAssetAssociations::FindAsset(FName AssetName) const
```

Возвращает результат AssetToShaderMaps.Find с аргументами AssetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–112

```
110 Возвращает AssetToShaderMaps.Find(AssetName)
```

<a id="sym-1526602"></a>

## FShaderMapAssetAssociations::FindShaderMap

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 114 · function

```
FShaderMapAssetPaths * FShaderMapAssetAssociations::FindShaderMap(const FShaderHash & ShaderMap)
```

Возвращает результат ShaderMapToAssets.Find с аргументами ShaderMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–117

```
116 Возвращает ShaderMapToAssets.Find(ShaderMap)
```

<a id="sym-1526603"></a>

## FShaderMapAssetAssociations::FindShaderMap

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 119 · function

```
const FShaderMapAssetPaths * FShaderMapAssetAssociations::FindShaderMap(const FShaderHash & ShaderMap) const
```

Возвращает результат ShaderMapToAssets.Find с аргументами ShaderMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает ShaderMapToAssets.Find(ShaderMap)
```

<a id="sym-1526604"></a>

## FShaderMapAssetAssociations::Empty

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 124 · function

```
void FShaderMapAssetAssociations::Empty()
```

AST · строки 124–128

```
126 Вызывает ShaderMapToAssets.Empty()
127 Вызывает AssetToShaderMaps.Empty()
```

<a id="sym-1526605"></a>

## FShaderMapAssetAssociations::ReserveAssets

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 130 · prototype

```
void FShaderMapAssetAssociations::ReserveAssets(int32 NumAssets)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522301)

<a id="sym-1526606"></a>

## FShaderMapAssetAssociations::FindOrAddAsset

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 131 · prototype

```
FAssociatedAssetData & FShaderMapAssetAssociations::FindOrAddAsset(FName Asset,const FShaderHash & ShaderMap)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522302)

<a id="sym-1526607"></a>

## FShaderMapAssetAssociations::RemoveAsset

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 132 · prototype

```
void FShaderMapAssetAssociations::RemoveAsset(FName Asset)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522303)

<a id="sym-1526608"></a>

## FShaderMapAssetAssociations::SortForSaving

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 133 · prototype

```
void FShaderMapAssetAssociations::SortForSaving()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522304)

<a id="sym-1526609"></a>

## FShaderMapAssetAssociations::Append

Source/Runtime/RenderCore/Public/ShaderMapAssetAssociation.h, строка 134 · prototype

```
void FShaderMapAssetAssociations::Append(const FShaderMapAssetAssociations & InOtherAssociation)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522306)

<a id="sym-1526610"></a>

## FShaderGlobalDefines::FShaderGlobalDefines

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 61 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FShaderGlobalDefines::FShaderGlobalDefines()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526611"></a>

## FShaderGlobalDefines::FShaderGlobalDefines

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 62 · prototype

```
FShaderGlobalDefines::FShaderGlobalDefines(FShaderGlobalDefines &&)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526612"></a>

## FShaderGlobalDefines::FShaderGlobalDefines

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 63 · prototype

```
FShaderGlobalDefines::FShaderGlobalDefines(const FShaderGlobalDefines &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526613"></a>

## FShaderGlobalDefines::operator =

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 64 · prototype

```
FShaderGlobalDefines & FShaderGlobalDefines::operator =(FShaderGlobalDefines &&)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1526614"></a>

## FShaderGlobalDefines::operator =

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 65 · prototype

```
FShaderGlobalDefines & FShaderGlobalDefines::operator =(const FShaderGlobalDefines &)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1526615"></a>

## FShaderLightmapPropertyDefines::ModifyEnvironment

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 73 · prototype

```
void FShaderLightmapPropertyDefines::ModifyEnvironment(FShaderCompilerEnvironment & OutEnvironment) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1526616"></a>

## CalculateDerivedMaterialParameters

Source/Runtime/RenderCore/Public/ShaderMaterial.h, строка 325 · prototype

```
FShaderMaterialDerivedDefines CalculateDerivedMaterialParameters(const FShaderMaterialPropertyDefines & Mat,const FShaderLightmapPropertyDefines & Lightmap,const FShaderGlobalDefines & SrcGlobal,const FShaderCompilerDefines & Compiler,ERHIFeatureLevel::Type FEATURE_LEVEL)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522391)

<a id="sym-1526617"></a>

## TUniformBufferMetadataHelper::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 61 · function

```
const FShaderParametersMetadata * TUniformBufferMetadataHelper::GetStructMetadata()
```

AST · строки 61–65

```
64 Возвращает GetForwardDeclaredShaderParametersStructMetadata((UniformBufferStructType*)nullptr)
```

<a id="sym-1526618"></a>

## TUniformBufferMetadataHelper::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 71 · function

```
const FShaderParametersMetadata * TUniformBufferMetadataHelper::GetStructMetadata()
```

Возвращает результат UniformBufferStructType::FTypeInfo::GetStructMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает UniformBufferStructType::FTypeInfo::GetStructMetadata()
```

<a id="sym-1526619"></a>

## TUniformBufferRef::TUniformBufferRef

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 86 · prototype

```
TUniformBufferRef::TUniformBufferRef()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526620"></a>

## TUniformBufferRef::TUniformBufferRef

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 89 · function

```
TUniformBufferRef::TUniformBufferRef(FRHIUniformBuffer * InRHIRef)
```

AST · строки 89–96

```
90 Инициализирует — : FUniformBufferRHIRef(InRHIRef)
92 Вызывает checkf(!InRHIRef || TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata()->GetLayoutPtr() == InRHIRef->GetLayoutPtr(), TEXT("Attempted to create a uniform buffer of type '%s' from uniform buffer pointer of type '%s'"), *TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata()->GetLayout().Name, *InRHIRef->GetLayout().Name)
```

<a id="sym-1526621"></a>

## TUniformBufferRef::CreateUniformBufferImmediate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 99 · function

```
TUniformBufferRef<TBufferStruct> TUniformBufferRef::CreateUniformBufferImmediate(const TBufferStruct & Value,EUniformBufferUsage Usage,EUniformBufferValidation Validation=EUniformBufferValidation::ValidateResources)
```

AST · строки 99–102

```
101 Возвращает TUniformBufferRef<TBufferStruct>(RHICreateUniformBuffer(&Value, TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata()->GetLayoutPtr(), Usage, Validation))
```

<a id="sym-1526622"></a>

## TUniformBufferRef::CreateEmptyUniformBufferImmediate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 104 · function

```
TUniformBufferRef<TBufferStruct> TUniformBufferRef::CreateEmptyUniformBufferImmediate(EUniformBufferUsage Usage)
```

AST · строки 104–107

```
106 Возвращает TUniformBufferRef<TBufferStruct>(RHICreateUniformBuffer(nullptr, TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata()->GetLayoutPtr(), Usage, EUniformBufferValidation::ValidateResources))
```

<a id="sym-1526623"></a>

## TUniformBufferRef::UpdateUniformBufferImmediate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 109 · function

```
void TUniformBufferRef::UpdateUniformBufferImmediate(FRHICommandListBase & RHICmdList,const TBufferStruct & Value)
```

AST · строки 109–112

```
111 Вызывает RHICmdList.UpdateUniformBuffer(GetReference(), &Value)
```

<a id="sym-1526624"></a>

## FUniformBufferBinding::FUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 125 · prototype

```
FUniformBufferBinding::FUniformBufferBinding()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526625"></a>

## FUniformBufferBinding::GetUniformBuffer

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 127 · function

```
FRHIUniformBuffer * FUniformBufferBinding::GetUniformBuffer() const
```

AST · строки 127–130

```
129 Возвращает UniformBuffer
```

<a id="sym-1526626"></a>

## FUniformBufferBinding::GetBindingFlags

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 132 · function

```
EUniformBufferBindingFlags FUniformBufferBinding::GetBindingFlags() const
```

AST · строки 132–135

```
134 Возвращает BindingFlags
```

<a id="sym-1526627"></a>

## FUniformBufferBinding::IsStatic

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 137 · function

```
bool FUniformBufferBinding::IsStatic() const
```

Возвращает результат EnumHasAnyFlags с аргументами BindingFlags, EUniformBufferBindingFlags::Static. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Static)
```

<a id="sym-1526628"></a>

## FUniformBufferBinding::IsShader

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 142 · function

```
bool FUniformBufferBinding::IsShader() const
```

Возвращает результат EnumHasAnyFlags с аргументами BindingFlags, EUniformBufferBindingFlags::Shader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Shader)
```

<a id="sym-1526629"></a>

## FUniformBufferBinding::operator bool

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 147 · function

```
FUniformBufferBinding::operator bool() const
```

Результат определяет оператор != для левого операнда UniformBuffer и правого операнда nullptr.

Границы Ctags · строки 147–150

```
149 Возвращает UniformBuffer != nullptr
```

<a id="sym-1526630"></a>

## FUniformBufferBinding::FUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 153 · function

```
FUniformBufferBinding::FUniformBufferBinding(const FUniformBufferRHIRef & InUniformBuffer,EUniformBufferBindingFlags InBindingFlags)
```

AST · строки 153–156

```
154 Инициализирует — : UniformBuffer(InUniformBuffer) , BindingFlags(InBindingFlags)
156 Пустое тело функции.
```

<a id="sym-1526631"></a>

## TUniformBufferBinding::TUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 168 · prototype

```
TUniformBufferBinding::TUniformBufferBinding()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526632"></a>

## TUniformBufferBinding::TUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 170 · function

```
TUniformBufferBinding::TUniformBufferBinding(const TUniformBufferRef<TBufferStruct> & InUniformBuffer)
```

AST · строки 170–172

```
171 Инициализирует — : FUniformBufferBinding(InUniformBuffer, TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata()->GetPreferredBindingFlag())
172 Пустое тело функции.
```

<a id="sym-1526633"></a>

## TUniformBufferBinding::TUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 174 · function

```
TUniformBufferBinding::TUniformBufferBinding(const TUniformBufferRef<TBufferStruct> & InUniformBuffer,EUniformBufferBindingFlags InBindingFlags)
```

AST · строки 174–184

```
175 Инициализирует — : FUniformBufferBinding(InUniformBuffer, InBindingFlags)
177 Ветка препроцессора — #if DO_CHECK
178   Объявляет — const auto* StructMetadata = TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata();
179   Вызывает checkf( EnumHasAllFlags(StructMetadata->GetBindingFlags(), GetBindingFlags()), TEXT("Uniform buffer binding flags don't match those supported by the uniform buffer layout '%s."), StructMetadata->GetStructTypeName())
```

<a id="sym-1526634"></a>

## TUniformBufferBinding::GetUniformBufferRef

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 186 · function

```
TUniformBufferRef<TBufferStruct> TUniformBufferBinding::GetUniformBufferRef() const
```

AST · строки 186–189

```
188 Возвращает TUniformBufferRef<TBufferStruct>(FUniformBufferBinding::GetUniformBuffer())
```

<a id="sym-1526635"></a>

## TUniformBufferBinding::operator ->

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 191 · function

```
TRDGUniformBuffer<TBufferStruct> * TUniformBufferBinding::operator ->() const
```

Возвращает результат GetUniformBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает GetUniformBuffer()
```

<a id="sym-1526636"></a>

## GetStaticBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 198 · function

```
TUniformBufferBinding<TBufferStruct> GetStaticBinding(const TUniformBufferRef<TBufferStruct> & InUniformBuffer)
```

AST · строки 198–201

```
200 Возвращает TUniformBufferBinding<TBufferStruct>(InUniformBuffer, EUniformBufferBindingFlags::Static)
```

<a id="sym-1526637"></a>

## GetShaderBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 204 · function

```
TUniformBufferBinding<TBufferStruct> GetShaderBinding(const TUniformBufferRef<TBufferStruct> & InUniformBuffer)
```

AST · строки 204–207

```
206 Возвращает TUniformBufferBinding<TBufferStruct>(InUniformBuffer, EUniformBufferBindingFlags::Shader)
```

<a id="sym-1526638"></a>

## FRDGUniformBufferBinding::FRDGUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 212 · prototype

```
FRDGUniformBufferBinding::FRDGUniformBufferBinding()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526639"></a>

## FRDGUniformBufferBinding::GetUniformBuffer

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 214 · function

```
FRDGUniformBuffer * FRDGUniformBufferBinding::GetUniformBuffer() const
```

AST · строки 214–217

```
216 Возвращает UniformBuffer
```

<a id="sym-1526640"></a>

## FRDGUniformBufferBinding::GetBindingFlags

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 219 · function

```
EUniformBufferBindingFlags FRDGUniformBufferBinding::GetBindingFlags() const
```

AST · строки 219–222

```
221 Возвращает BindingFlags
```

<a id="sym-1526641"></a>

## FRDGUniformBufferBinding::IsStatic

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 224 · function

```
bool FRDGUniformBufferBinding::IsStatic() const
```

Возвращает результат EnumHasAnyFlags с аргументами BindingFlags, EUniformBufferBindingFlags::Static. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Static)
```

<a id="sym-1526642"></a>

## FRDGUniformBufferBinding::IsShader

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 229 · function

```
bool FRDGUniformBufferBinding::IsShader() const
```

Возвращает результат EnumHasAnyFlags с аргументами BindingFlags, EUniformBufferBindingFlags::Shader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Shader)
```

<a id="sym-1526643"></a>

## FRDGUniformBufferBinding::operator bool

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 234 · function

```
FRDGUniformBufferBinding::operator bool() const
```

Результат определяет оператор != для левого операнда UniformBuffer и правого операнда nullptr.

Границы Ctags · строки 234–237

```
236 Возвращает UniformBuffer != nullptr
```

<a id="sym-1526644"></a>

## FRDGUniformBufferBinding::operator ->

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 239 · function

```
FRDGUniformBuffer * FRDGUniformBufferBinding::operator ->() const
```

AST · строки 239–242

```
241 Возвращает UniformBuffer
```

<a id="sym-1526645"></a>

## FRDGUniformBufferBinding::FRDGUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 245 · function

```
FRDGUniformBufferBinding::FRDGUniformBufferBinding(FRDGUniformBuffer * InUniformBuffer,EUniformBufferBindingFlags InBindingFlags)
```

AST · строки 245–248

```
246 Инициализирует — : UniformBuffer(InUniformBuffer) , BindingFlags(InBindingFlags)
248 Пустое тело функции.
```

<a id="sym-1526646"></a>

## TRDGUniformBufferBinding::TRDGUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 260 · prototype

```
TRDGUniformBufferBinding::TRDGUniformBufferBinding()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526647"></a>

## TRDGUniformBufferBinding::TRDGUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 262 · function

```
TRDGUniformBufferBinding::TRDGUniformBufferBinding(TRDGUniformBuffer<TBufferStruct> * InUniformBuffer)
```

AST · строки 262–264

```
263 Инициализирует — : FRDGUniformBufferBinding(InUniformBuffer, TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata()->GetPreferredBindingFlag())
264 Пустое тело функции.
```

<a id="sym-1526648"></a>

## TRDGUniformBufferBinding::TRDGUniformBufferBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 266 · function

```
TRDGUniformBufferBinding::TRDGUniformBufferBinding(TRDGUniformBuffer<TBufferStruct> * InUniformBuffer,EUniformBufferBindingFlags InBindingFlags)
```

AST · строки 266–276

```
267 Инициализирует — : FRDGUniformBufferBinding(InUniformBuffer, InBindingFlags)
269 Ветка препроцессора — #if DO_CHECK
270   Объявляет — const auto* StructMetadata = TUniformBufferMetadataHelper<TBufferStruct>::GetStructMetadata();
271   Вызывает checkf( EnumHasAllFlags(StructMetadata->GetBindingFlags(), GetBindingFlags()), TEXT("RDG uniform buffer binding flags don't match those supported by the uniform buffer layout '%s."), StructMetadata->GetStructTypeName())
```

<a id="sym-1526649"></a>

## TRDGUniformBufferBinding::GetUniformBuffer

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 278 · function

```
TRDGUniformBuffer<TBufferStruct> * TRDGUniformBufferBinding::GetUniformBuffer() const
```

AST · строки 278–281

```
280 Возвращает static_cast<TRDGUniformBuffer<TBufferStruct>*>(FRDGUniformBufferBinding::GetUniformBuffer())
```

<a id="sym-1526650"></a>

## TRDGUniformBufferBinding::operator ->

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 283 · function

```
TRDGUniformBuffer<TBufferStruct> * TRDGUniformBufferBinding::operator ->() const
```

Возвращает результат GetUniformBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает GetUniformBuffer()
```

<a id="sym-1526651"></a>

## GetShaderBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 291 · function

```
TRDGUniformBufferBinding<TBufferStruct> GetShaderBinding(TRDGUniformBuffer<TBufferStruct> * InUniformBuffer)
```

AST · строки 291–294

```
293 Возвращает TRDGUniformBufferBinding<TBufferStruct>(InUniformBuffer, EUniformBufferBindingFlags::Shader)
```

<a id="sym-1526652"></a>

## GetStaticBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 298 · function

```
TRDGUniformBufferBinding<TBufferStruct> GetStaticBinding(TRDGUniformBuffer<TBufferStruct> * InUniformBuffer)
```

AST · строки 298–301

```
300 Возвращает TRDGUniformBufferBinding<TBufferStruct>(InUniformBuffer, EUniformBufferBindingFlags::Static)
```

<a id="sym-1526653"></a>

## FRDGBufferAccess::FRDGBufferAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 306 · prototype

```
FRDGBufferAccess::FRDGBufferAccess()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526654"></a>

## FRDGBufferAccess::FRDGBufferAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 307 · function

```
FRDGBufferAccess::FRDGBufferAccess(FRDGBuffer * InBuffer,ERHIAccess InAccess)
```

AST · строки 307–312

```
308 Инициализирует — : Buffer(InBuffer) , Access(InAccess)
311 Вызывает check(IsValidAccess(InAccess))
```

<a id="sym-1526655"></a>

## FRDGBufferAccess::GetBuffer

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 314 · function

```
FRDGBuffer * FRDGBufferAccess::GetBuffer() const
```

AST · строки 314–314

```
314 Возвращает Buffer
```

<a id="sym-1526656"></a>

## FRDGBufferAccess::GetAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 315 · function

```
ERHIAccess FRDGBufferAccess::GetAccess() const
```

AST · строки 315–315

```
315 Возвращает Access
```

<a id="sym-1526657"></a>

## FRDGBufferAccess::operator bool

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 317 · function

```
FRDGBufferAccess::operator bool() const
```

Результат определяет оператор != для левого операнда Buffer и правого операнда nullptr.

Границы Ctags · строки 317–320

```
319 Возвращает Buffer != nullptr
```

<a id="sym-1526658"></a>

## FRDGBufferAccess::operator ->

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 322 · function

```
FRDGBuffer * FRDGBufferAccess::operator ->() const
```

AST · строки 322–326

```
324 Вызывает check(Buffer)
325 Возвращает Buffer
```

<a id="sym-1526659"></a>

## FRDGBufferAccess::operator FRDGBuffer*

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 328 · function

```
FRDGBufferAccess::operator FRDGBuffer*() const
```

Границы Ctags · строки 328–331

```
330 Возвращает Buffer
```

<a id="sym-1526660"></a>

## FRDGBufferAccess::operator ==

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 333 · function

```
bool FRDGBufferAccess::operator ==(const FRDGBufferAccess & RHS) const
```

AST · строки 333–336

```
335 Возвращает Buffer == RHS.Buffer && Access == RHS.Access
```

<a id="sym-1526661"></a>

## FRDGBufferAccess::operator !=

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 338 · function

```
bool FRDGBufferAccess::operator !=(const FRDGBufferAccess & RHS) const
```

AST · строки 338–341

```
340 Возвращает Buffer != RHS.Buffer || Access != RHS.Access
```

<a id="sym-1526662"></a>

## TRDGBufferAccess::IsValidAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 353 · prototype

```
static_assert (,"Buffer access is invalid.") TRDGBufferAccess::IsValidAccess(InAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526663"></a>

## TRDGBufferAccess::TRDGBufferAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 355 · function

```
TRDGBufferAccess::TRDGBufferAccess()
```

AST · строки 355–359

```
356 Инициализирует — : FRDGBufferAccess(nullptr, InAccess)
358 Вызывает check(IsValidAccess(InAccess))
```

<a id="sym-1526664"></a>

## TRDGBufferAccess::TRDGBufferAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 361 · function

```
TRDGBufferAccess::TRDGBufferAccess(FRDGBuffer * InBuffer)
```

AST · строки 361–363

```
362 Инициализирует — : FRDGBufferAccess(InBuffer, InAccess)
363 Пустое тело функции.
```

<a id="sym-1526665"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 369 · prototype

```
FRDGTextureAccess::FRDGTextureAccess()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526666"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 371 · function

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTexture * InTexture,FRDGTextureSubresourceRange InSubresourceRange,ERHIAccess InAccess)
```

AST · строки 371–375

```
372 Инициализирует — : Texture(InTexture) , SubresourceRange(InSubresourceRange) , Access(InAccess)
375 Пустое тело функции.
```

<a id="sym-1526667"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 377 · prototype

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTexture * InTexture,ERHIAccess InAccess)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522476)

<a id="sym-1526668"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 378 · prototype

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTextureSRV * InTextureSRV,ERHIAccess InAccess)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522477)

<a id="sym-1526669"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 379 · prototype

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTextureUAV * InTextureUAV,ERHIAccess InAccess)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522478)

<a id="sym-1526670"></a>

## FRDGTextureAccess::GetTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 381 · function

```
FRDGTexture * FRDGTextureAccess::GetTexture() const
```

AST · строки 381–381

```
381 Возвращает Texture
```

<a id="sym-1526671"></a>

## FRDGTextureAccess::GetSubresourceRange

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 382 · function

```
FRDGTextureSubresourceRange FRDGTextureAccess::GetSubresourceRange() const
```

AST · строки 382–382

```
382 Возвращает SubresourceRange
```

<a id="sym-1526672"></a>

## FRDGTextureAccess::GetAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 383 · function

```
ERHIAccess FRDGTextureAccess::GetAccess() const
```

AST · строки 383–383

```
383 Возвращает Access
```

<a id="sym-1526673"></a>

## FRDGTextureAccess::operator bool

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 385 · function

```
FRDGTextureAccess::operator bool() const
```

Результат определяет оператор != для левого операнда Texture и правого операнда nullptr.

Границы Ctags · строки 385–388

```
387 Возвращает Texture != nullptr
```

<a id="sym-1526674"></a>

## FRDGTextureAccess::operator ->

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 390 · function

```
FRDGTexture * FRDGTextureAccess::operator ->() const
```

AST · строки 390–394

```
392 Вызывает check(Texture)
393 Возвращает Texture
```

<a id="sym-1526675"></a>

## FRDGTextureAccess::operator FRDGTexture*

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 396 · function

```
FRDGTextureAccess::operator FRDGTexture*() const
```

Границы Ctags · строки 396–399

```
398 Возвращает Texture
```

<a id="sym-1526676"></a>

## FRDGTextureAccess::operator ==

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 401 · function

```
bool FRDGTextureAccess::operator ==(const FRDGTextureAccess & RHS) const
```

AST · строки 401–404

```
403 Возвращает Texture == RHS.Texture && Access == RHS.Access
```

<a id="sym-1526677"></a>

## FRDGTextureAccess::operator !=

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 406 · function

```
bool FRDGTextureAccess::operator !=(const FRDGTextureAccess & RHS) const
```

AST · строки 406–409

```
408 Возвращает Texture != RHS.Texture || Access != RHS.Access
```

<a id="sym-1526678"></a>

## TRDGTextureAccess::IsValidAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 422 · prototype

```
static_assert (,"Texture access is invalid.") TRDGTextureAccess::IsValidAccess(InAccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526679"></a>

## TRDGTextureAccess::TRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 424 · prototype

```
TRDGTextureAccess::TRDGTextureAccess()
```

Явное объявление · строки 424–424

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526680"></a>

## TRDGTextureAccess::TRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 426 · function

```
TRDGTextureAccess::TRDGTextureAccess(FRDGTexture * InTexture,FRDGTextureSubresourceRange InSubresourceRange)
```

AST · строки 426–428

```
427 Инициализирует — : FRDGTextureAccess(InTexture, InSubresourceRange, InAccess)
428 Пустое тело функции.
```

<a id="sym-1526681"></a>

## TRDGTextureAccess::TRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 430 · function

```
TRDGTextureAccess::TRDGTextureAccess(FRDGTexture * InTexture)
```

AST · строки 430–432

```
431 Инициализирует — : FRDGTextureAccess(InTexture, InAccess)
432 Пустое тело функции.
```

<a id="sym-1526682"></a>

## TRDGTextureAccess::TRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 434 · function

```
TRDGTextureAccess::TRDGTextureAccess(FRDGTextureSRV * InTextureSRV)
```

AST · строки 434–436

```
435 Инициализирует — : FRDGTextureAccess(InTextureSRV, InAccess)
436 Пустое тело функции.
```

<a id="sym-1526683"></a>

## TRDGTextureAccess::TRDGTextureAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 438 · function

```
TRDGTextureAccess::TRDGTextureAccess(FRDGTextureUAV * InTextureUAV)
```

AST · строки 438–440

```
439 Инициализирует — : FRDGTextureAccess(InTextureUAV, InAccess)
440 Пустое тело функции.
```

<a id="sym-1526684"></a>

## FRenderTargetBinding::FRenderTargetBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 458 · prototype

```
FRenderTargetBinding::FRenderTargetBinding()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526685"></a>

## FRenderTargetBinding::FRenderTargetBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 460 · function

```
FRenderTargetBinding::FRenderTargetBinding(FRDGTexture * InTexture,ERenderTargetLoadAction InLoadAction,uint8 InMipIndex=0,int16 InArraySlice=-1)
```

AST · строки 460–467

```
461 Инициализирует — : Texture(InTexture) , LoadAction(InLoadAction) , MipIndex(InMipIndex) , ArraySlice(InArraySlice)
466 Вызывает check(Validate())
```

<a id="sym-1526686"></a>

## FRenderTargetBinding::FRenderTargetBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 469 · function

```
FRenderTargetBinding::FRenderTargetBinding(FRDGTexture * InTexture,FRDGTexture * InResolveTexture,ERenderTargetLoadAction InLoadAction,uint8 InMipIndex=0,int16 InArraySlice=-1)
```

AST · строки 469–477

```
470 Инициализирует — : Texture(InTexture) , ResolveTexture(InResolveTexture) , LoadAction(InLoadAction) , MipIndex(InMipIndex) , ArraySlice(InArraySlice)
476 Вызывает check(Validate())
```

<a id="sym-1526687"></a>

## FRenderTargetBinding::GetTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 479 · function

```
FRDGTexture * FRenderTargetBinding::GetTexture() const
```

AST · строки 479–482

```
481 Возвращает Texture
```

<a id="sym-1526688"></a>

## FRenderTargetBinding::GetResolveTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 484 · function

```
FRDGTexture * FRenderTargetBinding::GetResolveTexture() const
```

AST · строки 484–487

```
486 Возвращает ResolveTexture
```

<a id="sym-1526689"></a>

## FRenderTargetBinding::GetLoadAction

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 489 · function

```
ERenderTargetLoadAction FRenderTargetBinding::GetLoadAction() const
```

AST · строки 489–492

```
491 Возвращает LoadAction
```

<a id="sym-1526690"></a>

## FRenderTargetBinding::GetMipIndex

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 494 · function

```
uint8 FRenderTargetBinding::GetMipIndex() const
```

AST · строки 494–497

```
496 Возвращает MipIndex
```

<a id="sym-1526691"></a>

## FRenderTargetBinding::GetArraySlice

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 499 · function

```
int16 FRenderTargetBinding::GetArraySlice() const
```

AST · строки 499–502

```
501 Возвращает ArraySlice
```

<a id="sym-1526692"></a>

## FRenderTargetBinding::CanMergeBefore

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 505 · function

```
bool FRenderTargetBinding::CanMergeBefore(const FRenderTargetBinding & Other) const
```

AST · строки 505–513

```
507 Возвращает Texture == Other.Texture && ResolveTexture == Other.ResolveTexture && Other.LoadAction != ERenderTargetLoadAction::EClear && MipIndex == Other.MipIndex && ArraySlice == Other.ArraySlice
```

<a id="sym-1526693"></a>

## FRenderTargetBinding::SetTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 515 · function

```
void FRenderTargetBinding::SetTexture(FRDGTexture * InTexture)
```

AST · строки 515–519

```
517 Записывает в Texture значение InTexture
518 Вызывает check(Validate())
```

<a id="sym-1526694"></a>

## FRenderTargetBinding::SetResolveTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 521 · function

```
void FRenderTargetBinding::SetResolveTexture(FRDGTexture * InTexture)
```

AST · строки 521–525

```
523 Записывает в ResolveTexture значение InTexture
524 Вызывает check(Validate())
```

<a id="sym-1526695"></a>

## FRenderTargetBinding::SetLoadAction

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 527 · function

```
void FRenderTargetBinding::SetLoadAction(ERenderTargetLoadAction InLoadAction)
```

AST · строки 527–531

```
529 Записывает в LoadAction значение InLoadAction
530 Вызывает check(Validate())
```

<a id="sym-1526696"></a>

## FRenderTargetBinding::SetMipIndex

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 533 · function

```
void FRenderTargetBinding::SetMipIndex(uint8 InMipIndex)
```

AST · строки 533–537

```
535 Записывает в MipIndex значение InMipIndex
536 Вызывает check(Validate())
```

<a id="sym-1526697"></a>

## FRenderTargetBinding::SetArraySlice

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 539 · function

```
void FRenderTargetBinding::SetArraySlice(int16 InArraySlice)
```

AST · строки 539–543

```
541 Записывает в ArraySlice значение InArraySlice
542 Вызывает check(Validate())
```

<a id="sym-1526698"></a>

## FRenderTargetBinding::Validate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 553 · prototype

```
bool FRenderTargetBinding::Validate() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522482)

<a id="sym-1526699"></a>

## FDepthStencilBinding::FDepthStencilBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 560 · prototype

```
FDepthStencilBinding::FDepthStencilBinding()
```

Явное объявление · строки 560–560

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526700"></a>

## FDepthStencilBinding::FDepthStencilBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 567 · function

```
FDepthStencilBinding::FDepthStencilBinding(FRDGTexture * InTexture,ERenderTargetLoadAction InDepthLoadAction,ERenderTargetLoadAction InStencilLoadAction,FExclusiveDepthStencil InDepthStencilAccess)
```

AST · строки 567–579

```
572 Инициализирует — : Texture(InTexture) , ResolveTexture(nullptr) , DepthLoadAction(InDepthLoadAction) , StencilLoadAction(InStencilLoadAction) , DepthStencilAccess(InDepthStencilAccess)
578 Вызывает check(Validate())
```

<a id="sym-1526701"></a>

## FDepthStencilBinding::FDepthStencilBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 581 · function

```
FDepthStencilBinding::FDepthStencilBinding(FRDGTexture * InTexture,FRDGTexture * InResolveTexture,ERenderTargetLoadAction InDepthLoadAction,ERenderTargetLoadAction InStencilLoadAction,FExclusiveDepthStencil InDepthStencilAccess)
```

AST · строки 581–594

```
587 Инициализирует — : Texture(InTexture) , ResolveTexture(InResolveTexture) , DepthLoadAction(InDepthLoadAction) , StencilLoadAction(InStencilLoadAction) , DepthStencilAccess(InDepthStencilAccess)
593 Вызывает check(Validate())
```

<a id="sym-1526702"></a>

## FDepthStencilBinding::FDepthStencilBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 596 · function

```
FDepthStencilBinding::FDepthStencilBinding(FRDGTexture * InTexture,ERenderTargetLoadAction InDepthLoadAction,FExclusiveDepthStencil InDepthStencilAccess)
```

AST · строки 596–606

```
600 Инициализирует — : Texture(InTexture) , ResolveTexture(nullptr) , DepthLoadAction(InDepthLoadAction) , DepthStencilAccess(InDepthStencilAccess)
605 Вызывает check(Validate())
```

<a id="sym-1526703"></a>

## FDepthStencilBinding::FDepthStencilBinding

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 608 · function

```
FDepthStencilBinding::FDepthStencilBinding(FRDGTexture * InTexture,FRDGTexture * InResolveTexture,ERenderTargetLoadAction InDepthLoadAction,FExclusiveDepthStencil InDepthStencilAccess)
```

AST · строки 608–619

```
613 Инициализирует — : Texture(InTexture) , ResolveTexture(InResolveTexture) , DepthLoadAction(InDepthLoadAction) , DepthStencilAccess(InDepthStencilAccess)
618 Вызывает check(Validate())
```

<a id="sym-1526704"></a>

## FDepthStencilBinding::GetTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 621 · function

```
FRDGTexture * FDepthStencilBinding::GetTexture() const
```

AST · строки 621–624

```
623 Возвращает Texture
```

<a id="sym-1526705"></a>

## FDepthStencilBinding::GetResolveTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 625 · function

```
FRDGTexture * FDepthStencilBinding::GetResolveTexture() const
```

AST · строки 625–628

```
627 Возвращает ResolveTexture
```

<a id="sym-1526706"></a>

## FDepthStencilBinding::GetDepthLoadAction

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 629 · function

```
ERenderTargetLoadAction FDepthStencilBinding::GetDepthLoadAction() const
```

AST · строки 629–632

```
631 Возвращает DepthLoadAction
```

<a id="sym-1526707"></a>

## FDepthStencilBinding::GetStencilLoadAction

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 633 · function

```
ERenderTargetLoadAction FDepthStencilBinding::GetStencilLoadAction() const
```

AST · строки 633–636

```
635 Возвращает StencilLoadAction
```

<a id="sym-1526708"></a>

## FDepthStencilBinding::GetDepthStencilAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 637 · function

```
FExclusiveDepthStencil FDepthStencilBinding::GetDepthStencilAccess() const
```

AST · строки 637–640

```
639 Возвращает DepthStencilAccess
```

<a id="sym-1526709"></a>

## FDepthStencilBinding::CanMergeBefore

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 643 · function

```
bool FDepthStencilBinding::CanMergeBefore(const FDepthStencilBinding & Other) const
```

AST · строки 643–651

```
645 Возвращает Texture == Other.Texture && ResolveTexture == Other.ResolveTexture && Other.DepthLoadAction != ERenderTargetLoadAction::EClear && Other.StencilLoadAction != ERenderTargetLoadAction::EClear && DepthStencilAccess == Other.DepthStencilAccess
```

<a id="sym-1526710"></a>

## FDepthStencilBinding::SetTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 653 · function

```
void FDepthStencilBinding::SetTexture(FRDGTexture * InTexture)
```

AST · строки 653–657

```
655 Записывает в Texture значение InTexture
656 Вызывает check(Validate())
```

<a id="sym-1526711"></a>

## FDepthStencilBinding::SetResolveTexture

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 659 · function

```
void FDepthStencilBinding::SetResolveTexture(FRDGTexture * InTexture)
```

AST · строки 659–663

```
661 Записывает в ResolveTexture значение InTexture
662 Вызывает check(Validate())
```

<a id="sym-1526712"></a>

## FDepthStencilBinding::SetDepthStencilAccess

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 665 · function

```
void FDepthStencilBinding::SetDepthStencilAccess(FExclusiveDepthStencil InAccess)
```

AST · строки 665–669

```
667 Записывает в DepthStencilAccess значение InAccess
668 Вызывает check(Validate())
```

<a id="sym-1526713"></a>

## FDepthStencilBinding::SetDepthLoadAction

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 671 · function

```
void FDepthStencilBinding::SetDepthLoadAction(ERenderTargetLoadAction InAction)
```

AST · строки 671–675

```
673 Записывает в DepthLoadAction значение InAction
674 Вызывает check(Validate())
```

<a id="sym-1526714"></a>

## FDepthStencilBinding::SetStencilLoadAction

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 677 · function

```
void FDepthStencilBinding::SetStencilLoadAction(ERenderTargetLoadAction InAction)
```

AST · строки 677–681

```
679 Записывает в StencilLoadAction значение InAction
680 Вызывает check(Validate())
```

<a id="sym-1526715"></a>

## FDepthStencilBinding::Validate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 694 · prototype

```
bool FDepthStencilBinding::Validate() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522483)

<a id="sym-1526716"></a>

## FRenderTargetBindingSlots::operator []

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 714 · function

```
FRenderTargetBinding & FRenderTargetBindingSlots::operator [](uint32 Index)
```

Возвращает результат индексирования Output значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Output.

Границы Ctags · строки 714–717

```
716 Возвращает Output[Index]
```

<a id="sym-1526717"></a>

## FRenderTargetBindingSlots::operator []

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 719 · function

```
const FRenderTargetBinding & FRenderTargetBindingSlots::operator [](uint32 Index) const
```

Возвращает результат индексирования Output значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Output.

Границы Ctags · строки 719–722

```
721 Возвращает Output[Index]
```

<a id="sym-1526718"></a>

## FRenderTargetBindingSlots::Enumerate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 725 · function

```
void FRenderTargetBindingSlots::Enumerate(TFunction Function)
```

AST · строки 725–738

```
727 Цикл — for (int32 Index = 0; Index < Output.Num(); Index++)
729   Если (Output[Index].GetTexture())
731     Вызывает Function(Output[Index])
733   Иначе
735     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1526719"></a>

## FRenderTargetBindingSlots::Enumerate

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 741 · function

```
void FRenderTargetBindingSlots::Enumerate(TFunction Function) const
```

AST · строки 741–754

```
743 Цикл — for (int32 Index = 0; Index < Output.Num(); Index++)
745   Если (Output[Index].GetTexture())
747     Вызывает Function(Output[Index])
749   Иначе
751     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1526720"></a>

## FRenderTargetBindingSlots::GetActiveCount

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 756 · function

```
uint32 FRenderTargetBindingSlots::GetActiveCount() const
```

AST · строки 756–761

```
758 Объявляет — uint32 Count = 0;
759 Цикл — for (; Output[Count].GetTexture() != nullptr; ++Count)
759 Операция — ;
760 Возвращает Count
```

<a id="sym-1526721"></a>

## FRenderTargetBindingSlots::CanMergeBefore

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 763 · function

```
bool FRenderTargetBindingSlots::CanMergeBefore(const FRenderTargetBindingSlots & Other) const
```

AST · строки 763–788

```
765 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; ++Index)
767   Если (!Output[Index].CanMergeBefore(Other.Output[Index]))
769     Возвращает false
773 Если (!DepthStencil.CanMergeBefore(Other.DepthStencil))
775   Возвращает false
778 Если (ResolveRect != Other.ResolveRect || (NumOcclusionQueries != Other.NumOcclusionQueries && Other.NumOcclusionQueries != 0) || SubpassHint != Other.SubpassHint || MultiViewCount != Other.MultiViewCount || ShadingRateTexture != Other.ShadingRateTexture)
784   Возвращает false
787 Возвращает true
```

<a id="sym-1526722"></a>

## FRenderTargetBindingSlots::FTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 800 · function

```
const FShaderParametersMetadata * FRenderTargetBindingSlots::FTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 800–800

```
800 Возвращает nullptr
```

<a id="sym-1526723"></a>

## TShaderResourceParameterArray::TShaderResourceParameterArray

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 811 · function

```
TShaderResourceParameterArray::TShaderResourceParameterArray()
```

AST · строки 811–817

```
813 Цикл — for (uint32 i = 0; i < NumElements; i++)
815   Записывает в (*this)[i] значение nullptr
```

<a id="sym-1526724"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 853 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает результат TypeParameter::FTypeInfo::GetStructMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–853

```
853 Возвращает TypeParameter::FTypeInfo::GetStructMetadata()
```

<a id="sym-1526725"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 870 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 870–870

```
870 Возвращает nullptr
```

<a id="sym-1526726"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 886 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 886–886

```
886 Возвращает nullptr
```

<a id="sym-1526727"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 903 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 903–903

```
903 Возвращает nullptr
```

<a id="sym-1526728"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 919 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 919–919

```
919 Возвращает nullptr
```

<a id="sym-1526729"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 935 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 935–935

```
935 Возвращает nullptr
```

<a id="sym-1526730"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 951 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 951–951

```
951 Возвращает nullptr
```

<a id="sym-1526731"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 967 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 967–967

```
967 Возвращает nullptr
```

<a id="sym-1526732"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 983 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 983–983

```
983 Возвращает nullptr
```

<a id="sym-1526733"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 999 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 999–999

```
999 Возвращает nullptr
```

<a id="sym-1526734"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1015 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1015–1015

```
1015 Возвращает nullptr
```

<a id="sym-1526735"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1031 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1031–1031

```
1031 Возвращает nullptr
```

<a id="sym-1526736"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1047 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1047–1047

```
1047 Возвращает nullptr
```

<a id="sym-1526737"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1063 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1063–1063

```
1063 Возвращает nullptr
```

<a id="sym-1526738"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1079 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1079–1079

```
1079 Возвращает nullptr
```

<a id="sym-1526739"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1095 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1095–1095

```
1095 Возвращает nullptr
```

<a id="sym-1526740"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1111 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1111–1111

```
1111 Возвращает nullptr
```

<a id="sym-1526741"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1127 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1127–1127

```
1127 Возвращает nullptr
```

<a id="sym-1526742"></a>

## TRDGResourceAccessTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1141 · function

```
const FShaderParametersMetadata * TRDGResourceAccessTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1141–1141

```
1141 Возвращает nullptr
```

<a id="sym-1526743"></a>

## TRDGTextureAccessTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1157 · function

```
const FShaderParametersMetadata * TRDGTextureAccessTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1157–1157

```
1157 Возвращает nullptr
```

<a id="sym-1526744"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1176 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

AST · строки 1176–1176

```
1176 Возвращает TShaderParameterTypeInfo<T>::GetStructMetadata()
```

<a id="sym-1526745"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1194 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

AST · строки 1194–1194

```
1194 Возвращает TShaderParameterTypeInfo<T>::GetStructMetadata()
```

<a id="sym-1526746"></a>

## TShaderResourceParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1210 · function

```
const FShaderParametersMetadata * TShaderResourceParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1210–1210

```
1210 Возвращает nullptr
```

<a id="sym-1526747"></a>

## TShaderResourceParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1226 · function

```
const FShaderParametersMetadata * TShaderResourceParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1226–1226

```
1226 Возвращает nullptr
```

<a id="sym-1526748"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1241 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

AST · строки 1241–1241

```
1241 Возвращает TUniformBufferMetadataHelper<UniformBufferStructType>::GetStructMetadata()
```

<a id="sym-1526749"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1256 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

AST · строки 1256–1256

```
1256 Возвращает TUniformBufferMetadataHelper<UniformBufferStructType>::GetStructMetadata()
```

<a id="sym-1526750"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1271 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

AST · строки 1271–1271

```
1271 Возвращает TUniformBufferMetadataHelper<UniformBufferStructType>::GetStructMetadata()
```

<a id="sym-1526751"></a>

## TShaderParameterStructTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1285 · function

```
const FShaderParametersMetadata * TShaderParameterStructTypeInfo::GetStructMetadata()
```

Возвращает результат StructType::FTypeInfo::GetStructMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1285

```
1285 Возвращает StructType::FTypeInfo::GetStructMetadata()
```

<a id="sym-1526752"></a>

## TShaderParameterStructTypeInfo::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1299 · function

```
const FShaderParametersMetadata * TShaderParameterStructTypeInfo::GetStructMetadata()
```

Возвращает результат StructType::FTypeInfo::GetStructMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1299

```
1299 Возвращает StructType::FTypeInfo::GetStructMetadata()
```

<a id="sym-1526753"></a>

## FindUniformBufferStructByName

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1394 · prototype

```
FShaderParametersMetadata * FindUniformBufferStructByName(const TCHAR * StructName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522404)

Комментарий исходника

```
Finds the FShaderParametersMetadata corresponding to the given name, or NULL if not found.
```

<a id="sym-1526754"></a>

## FindUniformBufferStructByFName

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1395 · prototype

```
FShaderParametersMetadata * FindUniformBufferStructByFName(FName StructName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522405)

<a id="sym-1526755"></a>

## FindUniformBufferStructByLayoutHash

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1398 · prototype

```
FShaderParametersMetadata * FindUniformBufferStructByLayoutHash(uint32 Hash)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522406)

Комментарий исходника

```
Finds the FShaderParameterMetadata corresponding to the given uniform buffer layout hash, or null if not found.
```

<a id="sym-1526756"></a>

## FindUniformBufferStructByShaderVariableName

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1400 · prototype

```
FShaderParametersMetadata * FindUniformBufferStructByShaderVariableName(const FHashedName & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1526757"></a>

## BuildShaderBindingLayout

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1403 · prototype

```
void BuildShaderBindingLayout(TConstArrayView<FShaderParametersMetadata * > UniformBuffers,EShaderBindingLayoutFlags BaseShaderBindingLayoutFlags,FShaderBindingLayoutContainer & OutShaderBindingLayoutContainer)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522407)

Комментарий исходника

```
Build the shader binding layout desc from array of used Uniform buffers which will be bound as static uniform buffers to the rhi
```

<a id="sym-1526758"></a>

## FShaderParametersMetadataRegistration::FShaderParametersMetadataRegistration

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1456 · function

```
FShaderParametersMetadataRegistration::FShaderParametersMetadataRegistration(TFunctionRef<const FShaderParametersMetadata * ()> LazyShaderParametersMetadataAccessor)
```

AST · строки 1456–1460

```
1457 Инициализирует — : LazyShaderParametersMetadataAccessor(LazyShaderParametersMetadataAccessor)
1459 Вызывает GetInstances().Add(this)
```

<a id="sym-1526759"></a>

## FShaderParametersMetadataRegistration::GetInstances

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1462 · prototype

```
TArray<const FShaderParametersMetadataRegistration * > & FShaderParametersMetadataRegistration::GetInstances()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522408)

<a id="sym-1526760"></a>

## FShaderParametersMetadataRegistration::CommitAll

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1465 · prototype

```
void FShaderParametersMetadataRegistration::CommitAll()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522409)

Комментарий исходника

```
Actually register all the instances and clear the array
```

<a id="sym-1526761"></a>

## FShaderParametersMetadataRegistration::IsReadyForRegistration

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1466 · prototype

```
bool FShaderParametersMetadataRegistration::IsReadyForRegistration()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522410)

<a id="sym-1526762"></a>

## END_SHADER_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1905 · prototype

```
FEmptyShaderParameters, END_SHADER_PARAMETER_STRUCT()
```

[Одноимённые определения макроса](macros.md#macro-505)

<a id="sym-1526763"></a>

## CalcPackedArraySize

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1962 · function

```
uint32 CalcPackedArraySize(uint32 NumElements)
```

AST · строки 1962–1962

```
1962 Возвращает (NumElements + 3) / 4
```

<a id="sym-1526764"></a>

## CalcPackedArrayIndex

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1963 · function

```
uint32 CalcPackedArrayIndex(uint32 ElementIndex)
```

AST · строки 1963–1963

```
1963 Возвращает (ElementIndex >> 2)
```

<a id="sym-1526765"></a>

## CalcPackedComponentIndex

Source/Runtime/RenderCore/Public/ShaderParameterMacros.h, строка 1964 · function

```
uint32 CalcPackedComponentIndex(uint32 ElementIndex)
```

AST · строки 1964–1964

```
1964 Возвращает (ElementIndex & 3)
```

<a id="sym-1526766"></a>

## SupportShaderPrecisionModifier

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 47 · prototype

```
bool SupportShaderPrecisionModifier(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522392)

Комментарий исходника

```
Returns whether EShaderPrecisionModifier is supported.
```

<a id="sym-1526767"></a>

## FUniformResourceEntry::GetUniformBufferName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 61 · function

```
FStringView FUniformResourceEntry::GetUniformBufferName() const
```

Возвращает результат FStringView с аргументами UniformBufferMemberName, UniformBufferNameLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает FStringView(UniformBufferMemberName, UniformBufferNameLength)
```

<a id="sym-1526768"></a>

## ParseShaderResourceBindingType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 84 · prototype

```
EShaderCodeResourceBindingType ParseShaderResourceBindingType(const TCHAR * ShaderType)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522413)

Комментарий исходника

```
Parse the shader resource binding from the binding type used in shader code.
```

<a id="sym-1526769"></a>

## FUniformBufferStaticSlotRegistrar::FUniformBufferStaticSlotRegistrar

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 90 · prototype

```
FUniformBufferStaticSlotRegistrar::FUniformBufferStaticSlotRegistrar(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522393)

<a id="sym-1526770"></a>

## FUniformBufferStaticSlotRegistry::Get

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 97 · prototype

```
FUniformBufferStaticSlotRegistry & FUniformBufferStaticSlotRegistry::Get()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522394)

<a id="sym-1526771"></a>

## FUniformBufferStaticSlotRegistry::RegisterSlot

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 99 · prototype

```
void FUniformBufferStaticSlotRegistry::RegisterSlot(FName SlotName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522395)

<a id="sym-1526772"></a>

## FUniformBufferStaticSlotRegistry::GetSlotCount

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 101 · function

```
int32 FUniformBufferStaticSlotRegistry::GetSlotCount() const
```

Возвращает результат SlotNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает SlotNames.Num()
```

<a id="sym-1526773"></a>

## FUniformBufferStaticSlotRegistry::GetDebugDescription

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 106 · function

```
FString FUniformBufferStaticSlotRegistry::GetDebugDescription(FUniformBufferStaticSlot Slot) const
```

AST · строки 106–109

```
108 Возвращает FString::Printf(TEXT("[Name: %s, Slot: %u]"), *GetSlotName(Slot).ToString(), Slot)
```

<a id="sym-1526774"></a>

## FUniformBufferStaticSlotRegistry::GetSlotName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 111 · function

```
FName FUniformBufferStaticSlotRegistry::GetSlotName(FUniformBufferStaticSlot Slot) const
```

AST · строки 111–115

```
113 Вызывает checkf(Slot < SlotNames.Num(), TEXT("Requesting name for an invalid slot: %u."), Slot)
114 Возвращает SlotNames[Slot]
```

<a id="sym-1526775"></a>

## FUniformBufferStaticSlotRegistry::FindSlotByName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 117 · function

```
FUniformBufferStaticSlot FUniformBufferStaticSlotRegistry::FindSlotByName(FName SlotName) const
```

AST · строки 117–128

```
120 Цикл — for (int32 Index = 0; Index < SlotNames.Num(); ++Index)
122   Если (SlotNames[Index] == SlotName)
124     Возвращает FUniformBufferStaticSlot(Index)
127 Возвращает MAX_UNIFORM_BUFFER_STATIC_SLOTS
```

<a id="sym-1526776"></a>

## FShaderParametersMetadata::FMember::FMember

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 184 · function

```
FShaderParametersMetadata::FMember::FMember(const TCHAR * InName,const TCHAR * InShaderType,int32 InFileLine,uint32 InOffset,EUniformBufferBaseType InBaseType,EShaderPrecisionModifier::Type InPrecision,uint32 InNumRows,uint32 InNumColumns,uint32 InNumElements,const FShaderParametersMetadata * InStruct)
```

AST · строки 184–208

```
196 Инициализирует — : Name(InName) , ShaderType(InShaderType) , FileLine(InFileLine) , Offset(InOffset) , BaseType(InBaseType) , Precision(InPrecision) , NumRows(InNumRows) , NumColumns(InNumColumns) , NumElements(InNumElements) , Struct(InStruct)
207 Вызывает check(InShaderType)
```

<a id="sym-1526777"></a>

## FShaderParametersMetadata::FMember::GetName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 211 · function

```
const TCHAR * FShaderParametersMetadata::FMember::GetName() const
```

AST · строки 211–211

```
211 Возвращает Name
```

<a id="sym-1526778"></a>

## FShaderParametersMetadata::FMember::GetShaderType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 214 · function

```
const TCHAR * FShaderParametersMetadata::FMember::GetShaderType() const
```

AST · строки 214–214

```
214 Возвращает ShaderType
```

<a id="sym-1526779"></a>

## FShaderParametersMetadata::FMember::GetFileLine

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 217 · function

```
int32 FShaderParametersMetadata::FMember::GetFileLine() const
```

Возвращает результат int32 с аргументами FileLine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает int32(FileLine)
```

<a id="sym-1526780"></a>

## FShaderParametersMetadata::FMember::GetOffset

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 220 · function

```
uint32 FShaderParametersMetadata::FMember::GetOffset() const
```

AST · строки 220–220

```
220 Возвращает Offset
```

<a id="sym-1526781"></a>

## FShaderParametersMetadata::FMember::GetBaseType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 223 · function

```
EUniformBufferBaseType FShaderParametersMetadata::FMember::GetBaseType() const
```

AST · строки 223–223

```
223 Возвращает BaseType
```

<a id="sym-1526782"></a>

## FShaderParametersMetadata::FMember::GetPrecision

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 226 · function

```
EShaderPrecisionModifier::Type FShaderParametersMetadata::FMember::GetPrecision() const
```

AST · строки 226–226

```
226 Возвращает Precision
```

<a id="sym-1526783"></a>

## FShaderParametersMetadata::FMember::GetNumRows

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 229 · function

```
uint32 FShaderParametersMetadata::FMember::GetNumRows() const
```

AST · строки 229–229

```
229 Возвращает NumRows
```

<a id="sym-1526784"></a>

## FShaderParametersMetadata::FMember::GetNumColumns

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 232 · function

```
uint32 FShaderParametersMetadata::FMember::GetNumColumns() const
```

AST · строки 232–232

```
232 Возвращает NumColumns
```

<a id="sym-1526785"></a>

## FShaderParametersMetadata::FMember::GetNumElements

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 235 · function

```
uint32 FShaderParametersMetadata::FMember::GetNumElements() const
```

AST · строки 235–235

```
235 Возвращает NumElements
```

<a id="sym-1526786"></a>

## FShaderParametersMetadata::FMember::GetStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 238 · function

```
const FShaderParametersMetadata * FShaderParametersMetadata::FMember::GetStructMetadata() const
```

AST · строки 238–238

```
238 Возвращает Struct
```

<a id="sym-1526787"></a>

## FShaderParametersMetadata::FMember::IsVariableNativeType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 240 · function

```
bool FShaderParametersMetadata::FMember::IsVariableNativeType() const
```

AST · строки 240–246

```
242 Возвращает BaseType == UBMT_INT32 || BaseType == UBMT_UINT32 || BaseType == UBMT_FLOAT32
```

<a id="sym-1526788"></a>

## FShaderParametersMetadata::FMember::GetMemberSize

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 249 · function

```
uint32 FShaderParametersMetadata::FMember::GetMemberSize() const
```

AST · строки 249–260

```
251 Вызывает check(IsVariableNativeType())
252 Объявляет — uint32 ElementSize = sizeof(uint32) * NumRows * NumColumns;
255 Если (NumElements > 0)
257   Возвращает Align(ElementSize, SHADER_PARAMETER_ARRAY_ELEMENT_ALIGNMENT) * NumElements
259 Возвращает ElementSize
```

<a id="sym-1526789"></a>

## FShaderParametersMetadata::FMember::GenerateShaderParameterType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 262 · prototype

```
void FShaderParametersMetadata::FMember::GenerateShaderParameterType(FString & Result,bool bSupportsPrecisionModifier,EUniformBufferBaseType BaseType,EShaderPrecisionModifier::Type PrecisionModifier,uint32 NumRows,uint32 NumColumns)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522401)

<a id="sym-1526790"></a>

## FShaderParametersMetadata::FMember::GenerateShaderParameterType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 270 · prototype

```
void FShaderParametersMetadata::FMember::GenerateShaderParameterType(FString & Result,bool bSupportsPrecisionModifier) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522402)

<a id="sym-1526791"></a>

## FShaderParametersMetadata::FMember::GenerateShaderParameterType

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 271 · prototype

```
void FShaderParametersMetadata::FMember::GenerateShaderParameterType(FString & Result,EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522403)

<a id="sym-1526792"></a>

## FShaderParametersMetadata::FMember::HashLayout

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 277 · function

```
void FShaderParametersMetadata::FMember::HashLayout(TMemoryHasher<FHasherType,FHashType> & Hasher)
```

AST · строки 277–304

```
279 Операция — Hasher << Offset
280 Операция — Hasher << reinterpret_cast<uint8&>(BaseType)
282 Вызывает Hasher.Serialize(const_cast<TCHAR*>(Name), FCString::Strlen(Name))
283 Операция — Hasher << NumElements
285 Объявляет — const bool bIsRHIResource = IsShaderParameterTypeReadOnlyRHIResource(BaseType);
286 Объявляет — const bool bIsRDGResource = IsRDGResourceReferenceShaderParameterType(BaseType);
288 Если (BaseType == UBMT_INT32 || BaseType == UBMT_UINT32 || BaseType == UBMT_FLOAT32)
292   Операция — Hasher << reinterpret_cast<uint8&>(Precision)
293   Операция — Hasher << NumRows
294   Операция — Hasher << NumColumns
296 Иначе
296   Если (BaseType == UBMT_INCLUDED_STRUCT || BaseType == UBMT_NESTED_STRUCT)
298     Вызывает const_cast<FShaderParametersMetadata*>(Struct)->HashLayout(Hasher)
300   Иначе
300     Если (bIsRHIResource || bIsRDGResource)
302       Вызывает Hasher.Serialize(const_cast<TCHAR*>(ShaderType), FCString::Strlen(ShaderType))
```

<a id="sym-1526793"></a>

## FShaderParametersMetadata::FShaderParametersMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 325 · prototype

```
FShaderParametersMetadata::FShaderParametersMetadata(EUseCase UseCase,EUniformBufferBindingFlags InBindingFlags,const TCHAR * InLayoutName,const TCHAR * InStructTypeName,const TCHAR * InShaderVariableName,const TCHAR * InStaticSlotName,const ANSICHAR * InFileName,const int32 InFileLine,uint32 InSize,const TArray<FMember> & InMembers,bool bForceCompleteInitialization=false,FRHIUniformBufferLayoutInitializer * OutLayoutInitializer=nullptr,EUsageFlags InUsageFlags=EUsageFlags::None)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522415)

Комментарий исходника

```
Initialization constructor.

EUseCase::UniformBuffer are listed in the global GetStructList() that will be visited at engine startup to know all the global uniform buffer
that can generate code in /Engine/Generated/GeneratedUniformBuffers.ush. Their initialization will be finished during the this list
traversal. bForceCompleteInitialization force to ignore the list for EUseCase::UniformBuffer and instead handle it like a standalone non
globally listed EUseCase::ShaderParameterStruct. This is required for the ShaderCompileWorker to deserialize them without side global effects.
```

<a id="sym-1526794"></a>

## FShaderParametersMetadata::~FShaderParametersMetadata

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 340 · prototype

```
FShaderParametersMetadata::~FShaderParametersMetadata()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522416)

<a id="sym-1526795"></a>

## FShaderParametersMetadata::GetNestedStructs

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 342 · prototype

```
void FShaderParametersMetadata::GetNestedStructs(TArray<const FShaderParametersMetadata * > & OutNestedStructs) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522424)

<a id="sym-1526796"></a>

## FShaderParametersMetadata::AddResourceTableEntries

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 345 · prototype

```
void FShaderParametersMetadata::AddResourceTableEntries(FShaderResourceTableMap & ResourceTableMap,TMap<FString,FUniformBufferEntry> & UniformBufferMap) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522427)

<a id="sym-1526797"></a>

## FShaderParametersMetadata::GetStructTypeName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 348 · function

```
const TCHAR * FShaderParametersMetadata::GetStructTypeName() const
```

AST · строки 348–348

```
348 Возвращает StructTypeName
```

<a id="sym-1526798"></a>

## FShaderParametersMetadata::GetShaderVariableName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 349 · function

```
const TCHAR * FShaderParametersMetadata::GetShaderVariableName() const
```

AST · строки 349–349

```
349 Возвращает ShaderVariableName
```

<a id="sym-1526799"></a>

## FShaderParametersMetadata::GetShaderVariableHashedName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 350 · function

```
const FHashedName & FShaderParametersMetadata::GetShaderVariableHashedName() const
```

Границы Ctags · строки 350–350

```
350 Возвращает ShaderVariableHashedName
```

<a id="sym-1526800"></a>

## FShaderParametersMetadata::GetStaticSlotName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 351 · function

```
const TCHAR * FShaderParametersMetadata::GetStaticSlotName() const
```

AST · строки 351–351

```
351 Возвращает StaticSlotName
```

<a id="sym-1526801"></a>

## FShaderParametersMetadata::HasStaticSlot

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 353 · function

```
bool FShaderParametersMetadata::HasStaticSlot() const
```

Результат определяет оператор != для левого операнда StaticSlotName и правого операнда nullptr.

AST · строки 353–353

```
353 Возвращает StaticSlotName != nullptr
```

<a id="sym-1526802"></a>

## FShaderParametersMetadata::GetBindingFlags

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 355 · function

```
EUniformBufferBindingFlags FShaderParametersMetadata::GetBindingFlags() const
```

AST · строки 355–355

```
355 Возвращает BindingFlags
```

<a id="sym-1526803"></a>

## FShaderParametersMetadata::GetPreferredBindingFlag

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 357 · function

```
EUniformBufferBindingFlags FShaderParametersMetadata::GetPreferredBindingFlag() const
```

AST · строки 357–363

```
360 Возвращает BindingFlags != EUniformBufferBindingFlags::StaticAndShader ? BindingFlags : EUniformBufferBindingFlags::Static
```

<a id="sym-1526804"></a>

## FShaderParametersMetadata::GetFileName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 366 · function

```
const ANSICHAR * FShaderParametersMetadata::GetFileName() const
```

AST · строки 366–366

```
366 Возвращает FileName
```

<a id="sym-1526805"></a>

## FShaderParametersMetadata::GetFileLine

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 369 · function

```
const int32 FShaderParametersMetadata::GetFileLine() const
```

AST · строки 369–369

```
369 Возвращает FileLine
```

<a id="sym-1526806"></a>

## FShaderParametersMetadata::GetSize

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 371 · function

```
uint32 FShaderParametersMetadata::GetSize() const
```

AST · строки 371–371

```
371 Возвращает Size
```

<a id="sym-1526807"></a>

## FShaderParametersMetadata::GetUseCase

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 372 · function

```
EUseCase FShaderParametersMetadata::GetUseCase() const
```

AST · строки 372–372

```
372 Возвращает UseCase
```

<a id="sym-1526808"></a>

## FShaderParametersMetadata::IsLayoutInitialized

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 373 · function

```
bool FShaderParametersMetadata::IsLayoutInitialized() const
```

Результат определяет оператор != для левого операнда Layout и правого операнда nullptr.

AST · строки 373–373

```
373 Возвращает Layout != nullptr
```

<a id="sym-1526809"></a>

## FShaderParametersMetadata::GetUsageFlags

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 374 · function

```
EUsageFlags FShaderParametersMetadata::GetUsageFlags() const
```

AST · строки 374–374

```
374 Возвращает UsageFlags
```

<a id="sym-1526810"></a>

## FShaderParametersMetadata::GetLayout

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 376 · function

```
const FRHIUniformBufferLayout & FShaderParametersMetadata::GetLayout() const
```

Границы Ctags · строки 376–380

```
378 Вызывает check(IsLayoutInitialized())
379 Возвращает *Layout
```

<a id="sym-1526811"></a>

## FShaderParametersMetadata::GetLayoutPtr

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 381 · function

```
const FRHIUniformBufferLayout * FShaderParametersMetadata::GetLayoutPtr() const
```

AST · строки 381–385

```
383 Вызывает check(IsLayoutInitialized())
384 Возвращает Layout
```

<a id="sym-1526812"></a>

## FShaderParametersMetadata::GetMembers

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 386 · function

```
const TArray<FMember> & FShaderParametersMetadata::GetMembers() const
```

Границы Ctags · строки 386–386

```
386 Возвращает Members
```

<a id="sym-1526813"></a>

## FShaderParametersMetadata::IsUniformBufferDeclarationInitialized

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 389 · function

```
bool FShaderParametersMetadata::IsUniformBufferDeclarationInitialized() const
```

Возвращает результат UniformBufferDeclaration.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает UniformBufferDeclaration.IsValid()
```

<a id="sym-1526814"></a>

## FShaderParametersMetadata::GetUniformBufferDeclarationPtr

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 390 · function

```
FThreadSafeSharedStringPtr FShaderParametersMetadata::GetUniformBufferDeclarationPtr() const
```

AST · строки 390–390

```
390 Возвращает UniformBufferDeclaration
```

<a id="sym-1526815"></a>

## FShaderParametersMetadata::GetUniformBufferDeclarationAnsiPtr

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 391 · function

```
FThreadSafeSharedAnsiStringPtr FShaderParametersMetadata::GetUniformBufferDeclarationAnsiPtr() const
```

AST · строки 391–391

```
391 Возвращает UniformBufferDeclarationAnsi
```

<a id="sym-1526816"></a>

## FShaderParametersMetadata::GetUniformBufferDeclaration

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 392 · function

```
const FString & FShaderParametersMetadata::GetUniformBufferDeclaration() const
```

Границы Ctags · строки 392–392

```
392 Возвращает *UniformBufferDeclaration
```

<a id="sym-1526817"></a>

## FShaderParametersMetadata::GetUniformBufferPath

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 393 · function

```
const FString & FShaderParametersMetadata::GetUniformBufferPath() const
```

Границы Ctags · строки 393–393

```
393 Возвращает UniformBufferPath
```

<a id="sym-1526818"></a>

## FShaderParametersMetadata::GetUniformBufferInclude

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 394 · function

```
const FString & FShaderParametersMetadata::GetUniformBufferInclude() const
```

Границы Ctags · строки 394–394

```
394 Возвращает UniformBufferInclude
```

<a id="sym-1526819"></a>

## FShaderParametersMetadata::GetUniformBufferPathHash

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 395 · function

```
uint32 FShaderParametersMetadata::GetUniformBufferPathHash() const
```

AST · строки 395–395

```
395 Возвращает UniformBufferPathHash
```

<a id="sym-1526820"></a>

## FShaderParametersMetadata::FindMemberFromOffset

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 399 · prototype

```
void FShaderParametersMetadata::FindMemberFromOffset(uint16 MemberOffset,const FShaderParametersMetadata ** OutContainingStruct,const FShaderParametersMetadata::FMember ** OutMember,int32 * ArrayElementId,FString * NamePrefix) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522428)

Комментарий исходника

```
Find a member for a given offset.
```

<a id="sym-1526821"></a>

## FShaderParametersMetadata::GetFullMemberCodeName

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 406 · prototype

```
FString FShaderParametersMetadata::GetFullMemberCodeName(uint16 MemberOffset) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522429)

Комментарий исходника

```
Returns the full C++ member name from it's byte offset in the structure.
```

<a id="sym-1526822"></a>

## FShaderParametersMetadata::GetStructList

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 408 · prototype

```
TLinkedList<FShaderParametersMetadata * > * & FShaderParametersMetadata::GetStructList()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522398)

<a id="sym-1526823"></a>

## FShaderParametersMetadata::GetNameStructMap

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 410 · prototype

```
TMap<FHashedName,FShaderParametersMetadata * > & FShaderParametersMetadata::GetNameStructMap()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522399)

Комментарий исходника

```
Speed up finding the uniform buffer by its name
```

<a id="sym-1526824"></a>

## FShaderParametersMetadata::GetStringStructMap

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 412 · prototype

```
TMap<FString,FShaderParametersMetadata * > & FShaderParametersMetadata::GetStringStructMap()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522400)

<a id="sym-1526825"></a>

## FShaderParametersMetadata::InitializeAllUniformBufferStructs

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 416 · prototype

```
void FShaderParametersMetadata::InitializeAllUniformBufferStructs()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522417)

Комментарий исходника

```
Initialize all the global shader parameter structs.
```

<a id="sym-1526826"></a>

## FShaderParametersMetadata::GetLayoutHash

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 419 · function

```
uint32 FShaderParametersMetadata::GetLayoutHash() const
```

AST · строки 419–424

```
421 Вызывает check(UseCase == EUseCase::ShaderParameterStruct || UseCase == EUseCase::UniformBuffer)
422 Вызывает check(IsLayoutInitialized())
423 Возвращает LayoutHash
```

<a id="sym-1526827"></a>

## FShaderParametersMetadata::AppendKeyString

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 427 · prototype

```
void FShaderParametersMetadata::AppendKeyString(FString & OutKeyString) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522418)

<a id="sym-1526828"></a>

## FShaderParametersMetadata::Append

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 428 · prototype

```
void FShaderParametersMetadata::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522419)

<a id="sym-1526829"></a>

## FShaderParametersMetadata::GetLayoutSignature

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 431 · function

```
const FBlake3Hash & FShaderParametersMetadata::GetLayoutSignature() const
```

Границы Ctags · строки 431–443

```
433 Ветка препроцессора — #if WITH_EDITOR
434   Вызывает check(IsLayoutInitialized())
435   Возвращает LayoutSignature
436   Ветка препроцессора — #else
439     Вызывает checkNoEntry()
440     Объявляет — static FBlake3Hash Dummy;
441     Возвращает Dummy
```

<a id="sym-1526830"></a>

## FShaderParametersMetadata::IterateStructureMetadataDependencies

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 448 · function

```
void FShaderParametersMetadata::IterateStructureMetadataDependencies(TParameterFunction Lambda) const
```

AST · строки 448–461

```
450 Перебор — for (const FShaderParametersMetadata::FMember& Member : Members)
452   Объявляет — const FShaderParametersMetadata* NewParametersMetadata = Member.GetStructMetadata();
454   Если (NewParametersMetadata)
456     Вызывает NewParametersMetadata->IterateStructureMetadataDependencies(Lambda)
460 Вызывает Lambda(this)
```

<a id="sym-1526831"></a>

## FShaderParametersMetadata::HashLayout

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 526 · function

```
void FShaderParametersMetadata::HashLayout(TMemoryHasher<FHasherType,FHashType> & Hasher)
```

AST · строки 526–532

```
528 Перебор — for (FMember& CurrentMember : Members)
530   Вызывает CurrentMember.HashLayout(Hasher)
```

<a id="sym-1526832"></a>

## FShaderParametersMetadata::InitializeLayout

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 540 · prototype

```
void FShaderParametersMetadata::InitializeLayout(FRHIUniformBufferLayoutInitializer * OutLayoutInitializer=nullptr)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522420)

<a id="sym-1526833"></a>

## FShaderParametersMetadata::InitializeUniformBufferDeclaration

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 543 · prototype

```
void FShaderParametersMetadata::InitializeUniformBufferDeclaration()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522426)

<a id="sym-1526834"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RenderCore/Public/ShaderParameterMetadata.h, строка 547 · prototype

```
ENUM_CLASS_FLAGS(FShaderParametersMetadata::EUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1526835"></a>

## FShaderParametersMetadataBuilder::FShaderParametersMetadataBuilder

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 17 · function

```
FShaderParametersMetadataBuilder::FShaderParametersMetadataBuilder()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1526836"></a>

## FShaderParametersMetadataBuilder::FShaderParametersMetadataBuilder

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 19 · function

```
FShaderParametersMetadataBuilder::FShaderParametersMetadataBuilder(const FShaderParametersMetadata * RootParametersMetadata)
```

AST · строки 19–26

```
21 Если (RootParametersMetadata)
23   Записывает в Members значение RootParametersMetadata->GetMembers()
24   Записывает в NextMemberOffset значение RootParametersMetadata->GetSize()
```

<a id="sym-1526837"></a>

## FShaderParametersMetadataBuilder::AddParam

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 29 · function

```
void FShaderParametersMetadataBuilder::AddParam(const TCHAR * Name,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

AST · строки 29–52

```
34 Операция — using TParamTypeInfo = TShaderParameterTypeInfo<T>;
36 Записывает в NextMemberOffset значение Align(NextMemberOffset, TParamTypeInfo::Alignment)
38 Вызывает Members.Emplace( Name, TEXT(""), __LINE__, NextMemberOffset, TParamTypeInfo::BaseType, Precision, TParamTypeInfo::NumRows, TParamTypeInfo::NumColumns, TParamTypeInfo::NumElements, TParamTypeInfo::GetStructMetadata() )
51 Обновляет NextMemberOffset операцией += с sizeof(typename TParamTypeInfo::TAlignedType)
```

<a id="sym-1526838"></a>

## FShaderParametersMetadataBuilder::AddParamArray

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 55 · function

```
void FShaderParametersMetadataBuilder::AddParamArray(const TCHAR * Name,int32 NumElements,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

AST · строки 55–79

```
61 Операция — using TParamTypeInfo = TShaderParameterTypeInfo<T>;
63 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_ARRAY_ELEMENT_ALIGNMENT)
65 Вызывает Members.Emplace( Name, TEXT(""), __LINE__, NextMemberOffset, TParamTypeInfo::BaseType, Precision, TParamTypeInfo::NumRows, TParamTypeInfo::NumColumns, NumElements, TParamTypeInfo::GetStructMetadata() )
78 Обновляет NextMemberOffset операцией += с sizeof(typename TParamTypeInfo::TAlignedType) * NumElements
```

<a id="sym-1526839"></a>

## FShaderParametersMetadataBuilder::AddReferencedStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 82 · function

```
void FShaderParametersMetadataBuilder::AddReferencedStruct(const TCHAR * Name,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

AST · строки 82–88

```
87 Вызывает AddReferencedStruct(Name, TShaderParameterStructTypeInfo<T>::GetStructMetadata(), Precision)
```

<a id="sym-1526840"></a>

## FShaderParametersMetadataBuilder::AddReferencedStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 90 · prototype

```
void FShaderParametersMetadataBuilder::AddReferencedStruct(const TCHAR * Name,const FShaderParametersMetadata * StructMetadata,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522430)

<a id="sym-1526841"></a>

## FShaderParametersMetadataBuilder::AddIncludedStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 97 · function

```
void FShaderParametersMetadataBuilder::AddIncludedStruct(EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

AST · строки 97–102

```
101 Вызывает AddIncludedStruct(TShaderParameterStructTypeInfo<T>::GetStructMetadata(), Precision)
```

<a id="sym-1526842"></a>

## FShaderParametersMetadataBuilder::AddIncludedStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 104 · prototype

```
void FShaderParametersMetadataBuilder::AddIncludedStruct(const FShaderParametersMetadata * StructMetadata,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522431)

<a id="sym-1526843"></a>

## FShaderParametersMetadataBuilder::AddNestedStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 110 · function

```
uint32 FShaderParametersMetadataBuilder::AddNestedStruct(const TCHAR * Name,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

AST · строки 110–135

```
115 Операция — using TParamTypeInfo = TShaderParameterStructTypeInfo<T>;
117 Записывает в NextMemberOffset значение Align(NextMemberOffset, TParamTypeInfo::Alignment)
118 Объявляет — const uint32 ThisMemberOffset = NextMemberOffset;
120 Вызывает Members.Emplace( Name, TEXT(""), __LINE__, NextMemberOffset, UBMT_NESTED_STRUCT, Precision, TParamTypeInfo::NumRows, TParamTypeInfo::NumColumns, TParamTypeInfo::NumElements, TParamTypeInfo::GetStructMetadata() )
133 Обновляет NextMemberOffset операцией += с sizeof(typename TParamTypeInfo::TAlignedType)
134 Возвращает ThisMemberOffset
```

<a id="sym-1526844"></a>

## FShaderParametersMetadataBuilder::AddNestedStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 137 · prototype

```
uint32 FShaderParametersMetadataBuilder::AddNestedStruct(const TCHAR * Name,const FShaderParametersMetadata * StructMetadata,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522432)

<a id="sym-1526845"></a>

## FShaderParametersMetadataBuilder::AddBufferSRV

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 143 · prototype

```
void FShaderParametersMetadataBuilder::AddBufferSRV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522433)

<a id="sym-1526846"></a>

## FShaderParametersMetadataBuilder::AddBufferUAV

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 149 · prototype

```
void FShaderParametersMetadataBuilder::AddBufferUAV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522434)

<a id="sym-1526847"></a>

## FShaderParametersMetadataBuilder::AddRDGBufferSRV

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 155 · prototype

```
void FShaderParametersMetadataBuilder::AddRDGBufferSRV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522435)

<a id="sym-1526848"></a>

## FShaderParametersMetadataBuilder::AddRDGBufferUAV

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 161 · prototype

```
void FShaderParametersMetadataBuilder::AddRDGBufferUAV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522436)

<a id="sym-1526849"></a>

## FShaderParametersMetadataBuilder::AddTexture

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 167 · prototype

```
void FShaderParametersMetadataBuilder::AddTexture(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522437)

<a id="sym-1526850"></a>

## FShaderParametersMetadataBuilder::AddRDGTexture

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 173 · prototype

```
void FShaderParametersMetadataBuilder::AddRDGTexture(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522438)

<a id="sym-1526851"></a>

## FShaderParametersMetadataBuilder::AddSampler

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 179 · prototype

```
void FShaderParametersMetadataBuilder::AddSampler(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522439)

<a id="sym-1526852"></a>

## FShaderParametersMetadataBuilder::AddRenderTargetBindingSlots

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 185 · prototype

```
void FShaderParametersMetadataBuilder::AddRenderTargetBindingSlots(const TCHAR * Name=TEXT ("RenderTargets"),const TCHAR * ShaderType=TEXT (""),EShaderPrecisionModifier::Type Precision=EShaderPrecisionModifier::Float)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522440)

<a id="sym-1526853"></a>

## FShaderParametersMetadataBuilder::AlignNextMemberToStruct

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 191 · function

```
void FShaderParametersMetadataBuilder::AlignNextMemberToStruct()
```

AST · строки 191–194

```
193 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT)
```

<a id="sym-1526854"></a>

## FShaderParametersMetadataBuilder::GetNextMemberOffset

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 196 · function

```
uint32 FShaderParametersMetadataBuilder::GetNextMemberOffset() const
```

AST · строки 196–196

```
196 Возвращает NextMemberOffset
```

<a id="sym-1526855"></a>

## FShaderParametersMetadataBuilder::Build

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 198 · prototype

```
FShaderParametersMetadata * FShaderParametersMetadataBuilder::Build(FShaderParametersMetadata::EUseCase UseCase,const TCHAR * ShaderParameterName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522441)

<a id="sym-1526856"></a>

## FShaderParametersMetadataBuilder::Build

Source/Runtime/RenderCore/Public/ShaderParameterMetadataBuilder.h, строка 203 · prototype

```
FShaderParametersMetadata * FShaderParametersMetadataBuilder::Build(FShaderParametersMetadata::EUseCase InUseCase,EUniformBufferBindingFlags InBindingFlags,const TCHAR * InLayoutName,const TCHAR * InStructTypeName,const TCHAR * InShaderVariableName,const TCHAR * InStaticSlotName,const ANSICHAR * InFileName,const int32 InFileLine,bool bForceCompleteInitialization=false,FRHIUniformBufferLayoutInitializer * OutLayoutInitializer=nullptr,FShaderParametersMetadata::EUsageFlags InUsageFlags=FShaderParametersMetadata::EUsageFlags::None)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522442)

<a id="sym-1526857"></a>

## FShaderParameterParser::FPlatformConfiguration::FPlatformConfiguration

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 54 · prototype

```
FShaderParameterParser::FPlatformConfiguration::FPlatformConfiguration()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526858"></a>

## FShaderParameterParser::FPlatformConfiguration::FPlatformConfiguration

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 55 · function

```
FShaderParameterParser::FPlatformConfiguration::FPlatformConfiguration(FStringView InStableConstantBufferType,EShaderParameterParserConfigurationFlags InFlags=EShaderParameterParserConfigurationFlags::None)
```

AST · строки 55–63

```
56 Инициализирует — : StableConstantBufferType(InStableConstantBufferType) , Flags(InFlags)
59 Если (InStableConstantBufferType.Len())
61   Вызывает EnumAddFlags(Flags, EShaderParameterParserConfigurationFlags::UseStableConstantBuffer)
```

<a id="sym-1526859"></a>

## FShaderParameterParser::FPlatformConfiguration::~FPlatformConfiguration

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 65 · prototype

```
FShaderParameterParser::FPlatformConfiguration::~FPlatformConfiguration()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526860"></a>

## FShaderParameterParser::FPlatformConfiguration::GenerateBindlessAccess

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 68 · function

```
FString FShaderParameterParser::FPlatformConfiguration::GenerateBindlessAccess(EBindlessConversionType BindlessType,FStringView FullTypeString,FStringView ArrayNameOverride,FStringView IndexString) const
```

AST · строки 68–72

```
70 Вызывает checkf(false, TEXT("Platforms that support bindless must override GenerateBindlessAccess"))
71 Возвращает FString()
```

<a id="sym-1526861"></a>

## FShaderParameterParser::FPlatformConfiguration::ReplaceGlobal

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 75 · function

```
FString FShaderParameterParser::FPlatformConfiguration::ReplaceGlobal(FStringView FullDeclString,FStringView ParamName) const
```

AST · строки 75–79

```
77 Вызывает checkf(false, TEXT("Platforms that support replacing globals must override ReplaceGlobal"))
78 Возвращает FString()
```

<a id="sym-1526862"></a>

## FShaderParameterParser::FPlatformConfiguration::GetStableConstantBufferRegisterString

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 82 · function

```
FString FShaderParameterParser::FPlatformConfiguration::GetStableConstantBufferRegisterString(EShaderFrequency ShaderFrequency) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–86

```
85 Возвращает FString()
```

<a id="sym-1526863"></a>

## FShaderParameterParser::FParsedShaderParameter::IsFound

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 126 · function

```
bool FShaderParameterParser::FParsedShaderParameter::IsFound() const
```

AST · строки 126–129

```
128 Возвращает !ParsedType.IsEmpty()
```

<a id="sym-1526864"></a>

## FShaderParameterParser::FShaderParameterParser

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 132 · prototype

```
FShaderParameterParser::FShaderParameterParser()
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1526865"></a>

## FShaderParameterParser::FShaderParameterParser

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 133 · prototype

```
FShaderParameterParser::FShaderParameterParser(const FPlatformConfiguration & InPlatformConfiguration)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522448)

<a id="sym-1526866"></a>

## FShaderParameterParser::~FShaderParameterParser

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 135 · prototype

```
FShaderParameterParser::~FShaderParameterParser()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522447)

<a id="sym-1526867"></a>

## FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 147 · prototype

```
EShaderParameterType FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(FStringView & InName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522450)

<a id="sym-1526868"></a>

## FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 148 · prototype

```
EShaderParameterType FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(FString & InName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522451)

<a id="sym-1526869"></a>

## FShaderParameterParser::RemoveBindlessParameterPrefix

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 149 · prototype

```
bool FShaderParameterParser::RemoveBindlessParameterPrefix(FString & InName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522452)

<a id="sym-1526870"></a>

## FShaderParameterParser::GetBindlessParameterPrefix

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 150 · prototype

```
FStringView FShaderParameterParser::GetBindlessParameterPrefix(EShaderParameterType InShaderParameterType)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522453)

<a id="sym-1526871"></a>

## FShaderParameterParser::ParseAndModify

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 152 · prototype

```
bool FShaderParameterParser::ParseAndModify(const FShaderCompilerInput & CompilerInput,TArray<FShaderCompilerError> & OutErrors,FString & PreprocessedShaderSource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522470)

<a id="sym-1526872"></a>

## FShaderParameterParser::FindParameterInfos

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 159 · function

```
const FParsedShaderParameter & FShaderParameterParser::FindParameterInfos(FStringView ParameterName) const
```

Границы Ctags · строки 159–164

```
161 Объявляет — const FParsedShaderParameter* ShaderParameter = FindParameterInfosUnsafe(ParameterName);
162 Вызывает checkf(ShaderParameter != nullptr, TEXT("Missing shader parameter '%.*s'"), ParameterName.Len(), ParameterName.GetData())
163 Возвращает *ShaderParameter
```

<a id="sym-1526873"></a>

## FShaderParameterParser::FindParameterInfosUnsafe

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 166 · function

```
const FParsedShaderParameter * FShaderParameterParser::FindParameterInfosUnsafe(FStringView ParameterName) const
```

AST · строки 166–170

```
168 Объявляет — const uint32 KeyHash = decltype(ParsedParameters)::KeyFuncsType::GetKeyHash(ParameterName);
169 Возвращает ParsedParameters.FindByHash(KeyHash, ParameterName)
```

<a id="sym-1526874"></a>

## FShaderParameterParser::ValidateShaderParameterType

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 173 · prototype

```
void FShaderParameterParser::ValidateShaderParameterType(const FShaderCompilerInput & CompilerInput,FStringView ShaderBindingName,int32 ReflectionOffset,int32 ReflectionSize,bool bPlatformSupportsPrecisionModifier,FShaderCompilerOutput & CompilerOutput) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522471)

Комментарий исходника

```
Validates the shader parameter in code is compatible with the shader parameter structure.
```

<a id="sym-1526875"></a>

## FShaderParameterParser::ValidateShaderParameterType

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 181 · function

```
void FShaderParameterParser::ValidateShaderParameterType(const FShaderCompilerInput & CompilerInput,FStringView ShaderBindingName,int32 ReflectionOffset,int32 ReflectionSize,FShaderCompilerOutput & CompilerOutput) const
```

Передаёт управление ValidateShaderParameterType с аргументами CompilerInput, ShaderBindingName, ReflectionOffset, ReflectionSize, false, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 181–189

```
188 Вызывает ValidateShaderParameterType(CompilerInput, ShaderBindingName, ReflectionOffset, ReflectionSize, false, CompilerOutput)
```

<a id="sym-1526876"></a>

## FShaderParameterParser::ValidateShaderParameterTypes

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 192 · prototype

```
void FShaderParameterParser::ValidateShaderParameterTypes(const FShaderCompilerInput & CompilerInput,bool bPlatformSupportsPrecisionModifier,FShaderCompilerOutput & CompilerOutput) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522473)

Комментарий исходника

```
Validates shader parameter map is compatible with the shader parameter structure.
```

<a id="sym-1526877"></a>

## FShaderParameterParser::ValidateShaderParameterTypes

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 197 · function

```
void FShaderParameterParser::ValidateShaderParameterTypes(const FShaderCompilerInput & CompilerInput,FShaderCompilerOutput & CompilerOutput) const
```

Передаёт управление ValidateShaderParameterTypes с аргументами CompilerInput, false, CompilerOutput. Сам вызов записан как отдельная инструкция.

AST · строки 197–202

```
201 Вызывает ValidateShaderParameterTypes(CompilerInput, false, CompilerOutput)
```

<a id="sym-1526878"></a>

## FShaderParameterParser::GetParameterFileAndLine

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 205 · function

```
void FShaderParameterParser::GetParameterFileAndLine(const FParsedShaderParameter & ParsedParameter,FString & OutFile,FString & OutLine) const
```

Возвращает результат ExtractFileAndLine с аргументами ParsedParameter.ParsedPragmaLineOffset, ParsedParameter.ParsedLineOffset, OutFile, OutLine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает ExtractFileAndLine(ParsedParameter.ParsedPragmaLineOffset, ParsedParameter.ParsedLineOffset, OutFile, OutLine)
```

<a id="sym-1526879"></a>

## FShaderParameterParser::DidModifyShader

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 210 · function

```
bool FShaderParameterParser::DidModifyShader() const
```

AST · строки 210–210

```
210 Возвращает bModifiedShader
```

<a id="sym-1526880"></a>

## FShaderParameterParser::ParseParameterType

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 213 · prototype

```
EShaderParameterType FShaderParameterParser::ParseParameterType(FStringView InType)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522449)

<a id="sym-1526881"></a>

## FShaderParameterParser::ParseParameters

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 216 · prototype

```
bool FShaderParameterParser::ParseParameters(const FShaderParametersMetadata * RootParametersStructure,TArray<FShaderCompilerError> & OutErrors)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522455)

Комментарий исходника

```
Parses the preprocessed shader code
```

<a id="sym-1526882"></a>

## FShaderParameterParser::RemoveMovingParametersFromSource

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 221 · prototype

```
void FShaderParameterParser::RemoveMovingParametersFromSource(FString & PreprocessedShaderSource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522461)

<a id="sym-1526883"></a>

## FShaderParameterParser::ApplyBindlessModifications

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 226 · prototype

```
void FShaderParameterParser::ApplyBindlessModifications(FString & PreprocessedShaderSource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522465)

Комментарий исходника

```
Converts parsed parameters into their bindless forms.
```

<a id="sym-1526884"></a>

## FShaderParameterParser::MoveShaderParametersToRootConstantBuffer

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 231 · prototype

```
bool FShaderParameterParser::MoveShaderParametersToRootConstantBuffer(const FShaderParametersMetadata * RootParametersStructure,EShaderFrequency ShaderFrequency,FString & PreprocessedShaderSource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522468)

Комментарий исходника

```
Moves parsed parameters into the root constant buffer.
```

<a id="sym-1526885"></a>

## FShaderParameterParser::ExtractFileAndLine

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 237 · prototype

```
void FShaderParameterParser::ExtractFileAndLine(int32 PragamLineoffset,int32 LineOffset,FString & OutFile,FString & OutLine) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522475)

<a id="sym-1526886"></a>

## FShaderParameterParser::GenerateBindlessParameterDeclaration

Source/Runtime/RenderCore/Public/ShaderParameterParser.h, строка 243 · prototype

```
FString FShaderParameterParser::GenerateBindlessParameterDeclaration(const FParsedShaderParameter & ParsedParameter) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522464)

Комментарий исходника

```
Generates shader source code to declare a bindless resource or sampler (for automatic bindless conversion).
May be overriden to allow custom implementations for different platforms.
```

<a id="sym-1526887"></a>

## BindForLegacyShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 29 · function

```
void BindForLegacyShaderParameters(FShader * Shader,int32 PermutationId,const FShaderParameterMap & ParameterMap,bool bShouldBindEverything=false)
```

AST · строки 29–32

```
31 Вызывает Shader->Bindings.BindForLegacyShaderParameters(Shader, PermutationId, ParameterMap, *FParameterStruct::FTypeInfo::GetStructMetadata(), bShouldBindEverything)
```

<a id="sym-1526888"></a>

## GetShaderParameterResourceRHI

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 89 · function

```
FRHIResource * GetShaderParameterResourceRHI(const void * Contents,uint16 MemberOffset,EUniformBufferBaseType MemberType)
```

AST · строки 89–108

```
91 Вызывает checkSlow(Contents)
92 Если (IsShaderParameterTypeIgnoredByRHI(MemberType))
94   Возвращает nullptr
97 Объявляет — const uint8* MemberPtr = (const uint8*)Contents + MemberOffset;
99 Если (IsRDGResourceReferenceShaderParameterType(MemberType))
101   Объявляет — const FRDGResource* ResourcePtr = *reinterpret_cast<const FRDGResource* const*>(MemberPtr);
102   Возвращает ResourcePtr ? ResourcePtr->GetRHI() : nullptr
104 Иначе
106   Возвращает *reinterpret_cast<FRHIResource* const*>(MemberPtr)
```

<a id="sym-1526889"></a>

## ValidateShaderParameterResourcesRHI

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 112 · prototype

```
void ValidateShaderParameterResourcesRHI(const void * Contents,const FRHIUniformBufferLayout & Layout)
```

[Разбор связанной реализации](symbols-1527.md#sym-1526890)

<a id="sym-1526890"></a>

## ValidateShaderParameterResourcesRHI

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 114 · function

```
void ValidateShaderParameterResourcesRHI(const void * Contents,const FRHIUniformBufferLayout & Layout)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1526891"></a>

## EmitNullShaderParameterFatalError

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 119 · prototype

```
void EmitNullShaderParameterFatalError(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,uint16 MemberOffset)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522484)

Комментарий исходника

```
Raise fatal error when a required shader parameter has not been set.
```

<a id="sym-1526892"></a>

## GetSpecializationResourceExclusions

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 124 · prototype

```
FResourceExclusionArray GetSpecializationResourceExclusions(const TShaderRef<FShader> & Shader)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522493)

<a id="sym-1526893"></a>

## ValidateShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 128 · prototype

```
void ValidateShaderParameters(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ExclusionList)
```

[Разбор связанной реализации](symbols-1527.md#sym-1526894)

<a id="sym-1526894"></a>

## ValidateShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 130 · function

```
void ValidateShaderParameters(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ExclusionList)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1526895"></a>

## ValidateShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 133 · function

```
void ValidateShaderParameters(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

AST · строки 133–136

```
135 Вызывает ValidateShaderParameters(Shader, ParametersMetadata, ParametersData, GetSpecializationResourceExclusions(Shader))
```

<a id="sym-1526896"></a>

## ValidateShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 140 · function

```
void ValidateShaderParameters(const TShaderRef<TShaderClass> & Shader,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 140–143

```
142 Вызывает ValidateShaderParameters(Shader, TShaderClass::FParameters::FTypeInfo::GetStructMetadata(), &Parameters)
```

<a id="sym-1526897"></a>

## CollectUAVsToUnset

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 146 · function

```
void CollectUAVsToUnset(FRHIBatchedShaderUnbinds & BatchedUnbinds,const TMemoryImageArray<TParameterType> & InParameters)
```

AST · строки 146–157

```
148 Перебор — for (const TParameterType& Parameter : InParameters)
150   Если (Parameter.BaseType == UBMT_UAV || Parameter.BaseType == UBMT_RDG_TEXTURE_UAV || Parameter.BaseType == UBMT_RDG_BUFFER_UAV)
154     Вызывает BatchedUnbinds.UnsetUAV(GetParameterIndex(Parameter))
```

<a id="sym-1526898"></a>

## CollectSRVsToUnset

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 160 · function

```
void CollectSRVsToUnset(FRHIBatchedShaderUnbinds & BatchedUnbinds,const TMemoryImageArray<TParameterType> & InParameters)
```

AST · строки 160–172

```
162 Перебор — for (const TParameterType& Parameter : InParameters)
164   Если (Parameter.BaseType == UBMT_SRV || Parameter.BaseType == UBMT_RDG_TEXTURE_SRV || Parameter.BaseType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV || Parameter.BaseType == UBMT_RDG_BUFFER_SRV)
169     Вызывает BatchedUnbinds.UnsetSRV(GetParameterIndex(Parameter))
```

<a id="sym-1526899"></a>

## UnsetShaderUAVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 174 · function

```
void UnsetShaderUAVs(FRHIBatchedShaderUnbinds & BatchedUnbinds,const FShaderParameterBindings & Bindings)
```

Передаёт управление CollectUAVsToUnset с аргументами BatchedUnbinds, Bindings.ResourceParameters. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает CollectUAVsToUnset(BatchedUnbinds, Bindings.ResourceParameters)
```

<a id="sym-1526900"></a>

## UnsetShaderSRVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 179 · function

```
void UnsetShaderSRVs(FRHIBatchedShaderUnbinds & BatchedUnbinds,const FShaderParameterBindings & Bindings)
```

Передаёт управление CollectSRVsToUnset с аргументами BatchedUnbinds, Bindings.ResourceParameters. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает CollectSRVsToUnset(BatchedUnbinds, Bindings.ResourceParameters)
```

<a id="sym-1526901"></a>

## UnsetShaderUAVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 185 · function

```
void UnsetShaderUAVs(FRHIBatchedShaderUnbinds & BatchedUnbinds,const TShaderRef<TShaderClass> & Shader)
```

AST · строки 185–193

```
188 Объявляет — const FShaderParameterBindings& Bindings = Shader->Bindings;
190 Вызывает checkf(Bindings.RootParameterBufferIndex == FShaderParameterBindings::kInvalidBufferIndex, TEXT("Can't use UnsetShaderUAVs() for root parameter buffer index."))
192 Вызывает UnsetShaderUAVs(BatchedUnbinds, Bindings)
```

<a id="sym-1526902"></a>

## UnsetShaderSRVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 196 · function

```
void UnsetShaderSRVs(FRHIBatchedShaderUnbinds & BatchedUnbinds,const TShaderRef<TShaderClass> & Shader)
```

AST · строки 196–204

```
199 Объявляет — const FShaderParameterBindings& Bindings = Shader->Bindings;
201 Вызывает checkf(Bindings.RootParameterBufferIndex == FShaderParameterBindings::kInvalidBufferIndex, TEXT("Can't use UnsetShaderSRVs() for root parameter buffer index."))
203 Вызывает UnsetShaderSRVs(BatchedUnbinds, Bindings)
```

<a id="sym-1526903"></a>

## UnsetShaderUAVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 208 · function

```
void UnsetShaderUAVs(TRHICmdList & RHICmdList,const TShaderRef<TShaderClass> & Shader,FRHIComputeShader * ShaderRHI)
```

AST · строки 208–216

```
210 Если (RHICmdList.NeedsShaderUnbinds())
212   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
213   Вызывает UnsetShaderUAVs(BatchedUnbinds, Shader)
214   Вызывает RHICmdList.SetBatchedShaderUnbinds(ShaderRHI, BatchedUnbinds)
```

<a id="sym-1526904"></a>

## UnsetShaderSRVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 220 · function

```
void UnsetShaderSRVs(TRHICmdList & RHICmdList,const TShaderRef<TShaderClass> & Shader,FRHIComputeShader * ShaderRHI)
```

AST · строки 220–228

```
222 Если (RHICmdList.NeedsShaderUnbinds())
224   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
225   Вызывает UnsetShaderSRVs(BatchedUnbinds, Shader)
226   Вызывает RHICmdList.SetBatchedShaderUnbinds(ShaderRHI, BatchedUnbinds)
```

<a id="sym-1526905"></a>

## UnsetShaderSRVs

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 232 · function

```
void UnsetShaderSRVs(TRHICmdList & RHICmdList,const TShaderRef<TShaderClass> & Shader,FRHIGraphicsShader * ShaderRHI)
```

AST · строки 232–240

```
234 Если (RHICmdList.NeedsShaderUnbinds())
236   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
237   Вызывает UnsetShaderSRVs(BatchedUnbinds, Shader)
238   Вызывает RHICmdList.SetBatchedShaderUnbinds(ShaderRHI, BatchedUnbinds)
```

<a id="sym-1526906"></a>

## SetAllShaderParametersAsBindless

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 243 · prototype

```
void SetAllShaderParametersAsBindless(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522497)

Комментарий исходника

```
Set all resources described by ParametersMetadata using data from ParametersData as BindlessParameters
```

<a id="sym-1526907"></a>

## SetAllShaderParametersAsBindless

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 250 · function

```
void SetAllShaderParametersAsBindless(FRHIBatchedShaderParameters & BatchedParameters,const TParameters & InParameters)
```

AST · строки 250–256

```
255 Вызывает SetAllShaderParametersAsBindless(BatchedParameters, TParameters::FTypeInfo::GetStructMetadata(), &InParameters)
```

<a id="sym-1526908"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 258 · prototype

```
void SetShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522501)

<a id="sym-1526909"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 265 · function

```
void SetShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

AST · строки 265–273

```
271 Объявляет — const FResourceExclusionArrayView NoResourceExclusions;
272 Вызывает SetShaderParameters(BatchedParameters, Bindings, ParametersMetadata, ParametersData, NoResourceExclusions)
```

<a id="sym-1526910"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 276 · function

```
void SetShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const TShaderRef<TShaderClass> & Shader,const FShaderParametersMetadata * ParametersMetadata,const typename TShaderClass::FParameters & Parameters)
```

AST с фрагментами · строки 276–294

```
282 Вызывает ValidateShaderParameters(Shader, ParametersMetadata, &Parameters)
284 Ветка препроцессора — #if RHI_RAYTRACING
285   Если (IsRayTracingShaderFrequency(Shader->GetFrequency()))
287     Вызывает SetRayTracingShaderParameters(BatchedParameters, Shader->Bindings, ParametersMetadata, &Parameters)
289   Фрагмент с неоднозначным синтаксисом — else
292 Вызывает SetShaderParameters(BatchedParameters, Shader->Bindings, ParametersMetadata, &Parameters)
```

<a id="sym-1526911"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 297 · function

```
void SetShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const TShaderRef<TShaderClass> & Shader,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 297–301

```
299 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
300 Вызывает SetShaderParameters(BatchedParameters, Shader, ParametersMetadata, Parameters)
```

<a id="sym-1526912"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 303 · prototype

```
void SetShaderParameters(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522503)

<a id="sym-1526913"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 312 · function

```
void SetShaderParameters(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

AST · строки 312–316

```
314 Вызывает checkf(!ShaderRHI->HasSpecializationConstants(), TEXT("SetShaderParameters called with a shader using specialization constants, a ResourceExclusion array needs to be specified."))
315 Вызывает SetShaderParameters(RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, FResourceExclusionArrayView())
```

<a id="sym-1526914"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 318 · prototype

```
void SetShaderParameters(FRHICommandList & RHICmdList,FRHIGraphicsShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522504)

<a id="sym-1526915"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 327 · function

```
void SetShaderParameters(FRHICommandList & RHICmdList,FRHIGraphicsShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

AST · строки 327–331

```
329 Вызывает checkf(!ShaderRHI->HasSpecializationConstants(), TEXT("SetShaderParameters called with a shader using specialization constants, a ResourceExclusion array needs to be specified."))
330 Вызывает SetShaderParameters(RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, FResourceExclusionArrayView())
```

<a id="sym-1526916"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 333 · prototype

```
void SetShaderParameters(FRHICommandList & RHICmdList,FRHIComputeShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522505)

<a id="sym-1526917"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 342 · function

```
void SetShaderParameters(FRHICommandList & RHICmdList,FRHIComputeShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

AST · строки 342–346

```
344 Вызывает checkf(!ShaderRHI->HasSpecializationConstants(), TEXT("SetShaderParameters called with a shader using specialization constants, a ResourceExclusion array needs to be specified."))
345 Вызывает SetShaderParameters(RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, FResourceExclusionArrayView())
```

<a id="sym-1526918"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 349 · function

```
void SetShaderParameters(TRHICmdList & RHICmdList,const TShaderRef<TShaderClass> & Shader,TShaderRHI * ShaderRHI,const FShaderParametersMetadata * ParametersMetadata,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 349–363

```
356 Объявляет — FResourceExclusionArray ResourceExclusions = GetSpecializationResourceExclusions(Shader);
358 Вызывает ValidateShaderParameters(Shader, ParametersMetadata, &Parameters, ResourceExclusions)
362 Вызывает SetShaderParameters(RHICmdList, ShaderRHI, Shader->Bindings, ParametersMetadata, &Parameters, ResourceExclusions)
```

<a id="sym-1526919"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 366 · function

```
void SetShaderParameters(TRHICmdList & RHICmdList,const TShaderRef<TShaderClass> & Shader,TShaderRHI * ShaderRHI,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 366–370

```
368 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
369 Вызывает SetShaderParameters(RHICmdList, Shader, ShaderRHI, ParametersMetadata, Parameters)
```

<a id="sym-1526920"></a>

## SetRayTracingShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 379 · prototype

```
void SetRayTracingShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522508)

Комментарий исходника

```
Similar to SetShaderParameters(), but also binds static uniform buffers that are skipped otherwise.
This helper function exists in UE 5.5 to aid with compatibility between FRHIBatchedShaderParameters and legacy FRayTracingShaderBindings[Writer].
It will be deprecated in a future release, once legacy FRayTracingShaderBindings[Writer] is removed.
```

<a id="sym-1526921"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 387 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SetShaderParameters(FRayTracingShaderBindingsWriter & RTBindingsWriter,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522506)

<a id="sym-1526922"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Public/ShaderParameterStruct.h, строка 395 · function

```
void SetShaderParameters(FRayTracingShaderBindingsWriter & RTBindingsWriter,const TShaderRef<TShaderClass> & Shader,const typename TShaderClass::FParameters & Parameters)
```

AST · строки 395–404

```
397 Объявляет — const FShaderParametersMetadata* ParametersMetadata = TShaderClass::FParameters::FTypeInfo::GetStructMetadata();
399 Вызывает ValidateShaderParameters(Shader, ParametersMetadata, &Parameters)
401 Вызывает checkf(Shader->Bindings.Parameters.Num() == 0, TEXT("Ray tracing shader should use SHADER_USE_ROOT_PARAMETER_STRUCT() to passdown the cbuffer layout to the shader compiler."))
403 Вызывает SetShaderParameters(RTBindingsWriter, Shader->Bindings, ParametersMetadata, &Parameters)
```

<a id="sym-1526923"></a>

## GetForwardDeclaredShaderParametersStructMetadata

Source/Runtime/RenderCore/Public/ShaderParameterStructDeclaration.h, строка 19 · function

```
const FShaderParametersMetadata * GetForwardDeclaredShaderParametersStructMetadata(const T *)
```

AST · строки 19–25

```
21 Операция — static_assert(!std::is_same<T, T>::value /* true */, "Partial uniform buffer struct declaration. Use `DECLARE_UNIFORM_BUFFER_STRUCT()` instead of `class T;`." );
24 Возвращает nullptr
```

<a id="sym-1526924"></a>

## SetShaderValue

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 24 · function

```
void SetShaderValue(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameter & Parameter,const ParameterType & Value,uint32 ElementIndex=0)
```

AST · строки 24–48

```
32 Вызывает checkSlow(Parameter.IsInitialized())
34 Операция — static_assert(!TIsPointer<ParameterType>::Value, "Passing by value is not valid.");
36 Объявляет — const uint32 AlignedTypeSize = Align<uint32>(sizeof(ParameterType), SHADER_PARAMETER_ARRAY_ELEMENT_ALIGNMENT);
37 Объявляет — const uint32 ElementByteOffset = ElementIndex * AlignedTypeSize;
38 Объявляет — const int32 NumBytesToSet = FMath::Min<int32>(sizeof(ParameterType), static_cast<int32>(Parameter.GetNumBytes()) - ElementByteOffset);
40 Если (NumBytesToSet > 0)
42   Вызывает BatchedParameters.SetShaderParameter( Parameter.GetBufferIndex(), Parameter.GetBaseIndex() + ElementByteOffset, (uint32)NumBytesToSet, &Value)
```

<a id="sym-1526925"></a>

## SetShaderValueArray

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 51 · function

```
void SetShaderValueArray(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameter & Parameter,const ParameterType * Values,uint32 NumElements,uint32 ElementIndex=0)
```

AST · строки 51–75

```
59 Объявляет — const uint32 AlignedTypeSize = Align<uint32>(sizeof(ParameterType), SHADER_PARAMETER_ARRAY_ELEMENT_ALIGNMENT);
60 Объявляет — const uint32 ElementByteOffset = ElementIndex * AlignedTypeSize;
61 Объявляет — const int32 NumBytesToSet = FMath::Min<int32>(NumElements * AlignedTypeSize, Parameter.GetNumBytes() - ElementByteOffset);
64 Вызывает checkSlow(Parameter.IsInitialized())
66 Если (NumBytesToSet > 0)
68   Вызывает BatchedParameters.SetShaderParameter( Parameter.GetBufferIndex(), Parameter.GetBaseIndex() + ElementByteOffset, (uint32)NumBytesToSet, Values )
```

<a id="sym-1526926"></a>

## SetTextureParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 77 · function

```
void SetTextureParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderResourceParameter & Parameter,FRHITexture * TextureRHI)
```

AST с фрагментами · строки 77–92

```
79 Если (Parameter.IsBound())
81   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
82     Если (Parameter.GetType() == EShaderParameterType::BindlessSRV)
84       Вызывает BatchedParameters.SetBindlessTexture(Parameter.GetBaseIndex(), TextureRHI)
86     Фрагмент с неоднозначным синтаксисом — else
89   Вызывает BatchedParameters.SetShaderTexture(Parameter.GetBaseIndex(), TextureRHI)
```

<a id="sym-1526927"></a>

## SetSamplerParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 94 · function

```
void SetSamplerParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderResourceParameter & Parameter,FRHISamplerState * SamplerStateRHI)
```

AST с фрагментами · строки 94–109

```
96 Если (Parameter.IsBound())
98   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
99     Если (Parameter.GetType() == EShaderParameterType::BindlessSampler)
101       Вызывает BatchedParameters.SetBindlessSampler(Parameter.GetBaseIndex(), SamplerStateRHI)
103     Фрагмент с неоднозначным синтаксисом — else
106   Вызывает BatchedParameters.SetShaderSampler(Parameter.GetBaseIndex(), SamplerStateRHI)
```

<a id="sym-1526928"></a>

## SetTextureParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 111 · function

```
void SetTextureParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderResourceParameter & TextureParameter,const FShaderResourceParameter & SamplerParameter,FRHISamplerState * SamplerStateRHI,FRHITexture * TextureRHI)
```

AST · строки 111–121

```
119 Вызывает SetTextureParameter(BatchedParameters, TextureParameter, TextureRHI)
120 Вызывает SetSamplerParameter(BatchedParameters, SamplerParameter, SamplerStateRHI)
```

<a id="sym-1526929"></a>

## SetTextureParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 123 · function

```
void SetTextureParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderResourceParameter & TextureParameter,const FShaderResourceParameter & SamplerParameter,const FTexture * Texture)
```

AST · строки 123–137

```
130 Если (TextureParameter.IsBound())
132   Записывает в Texture->LastRenderTime значение FAppTime::GetApproximateCurrentTime()
135 Вызывает SetTextureParameter(BatchedParameters, TextureParameter, Texture->TextureRHI)
136 Вызывает SetSamplerParameter(BatchedParameters, SamplerParameter, Texture->SamplerStateRHI)
```

<a id="sym-1526930"></a>

## SetSRVParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 139 · function

```
void SetSRVParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderResourceParameter & Parameter,FRHIShaderResourceView * SRV)
```

AST с фрагментами · строки 139–154

```
141 Если (Parameter.IsBound())
143   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
144     Если (Parameter.GetType() == EShaderParameterType::BindlessSRV)
146       Вызывает BatchedParameters.SetBindlessResourceView(Parameter.GetBaseIndex(), SRV)
148     Фрагмент с неоднозначным синтаксисом — else
151   Вызывает BatchedParameters.SetShaderResourceViewParameter(Parameter.GetBaseIndex(), SRV)
```

<a id="sym-1526931"></a>

## SetUAVParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 156 · function

```
void SetUAVParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderResourceParameter & Parameter,FRHIUnorderedAccessView * UAV)
```

AST с фрагментами · строки 156–171

```
158 Если (Parameter.IsBound())
160   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
161     Если (Parameter.GetType() == EShaderParameterType::BindlessUAV)
163       Вызывает BatchedParameters.SetBindlessUAV(Parameter.GetBaseIndex(), UAV)
165     Фрагмент с неоднозначным синтаксисом — else
168   Вызывает BatchedParameters.SetUAVParameter(Parameter.GetBaseIndex(), UAV)
```

<a id="sym-1526932"></a>

## UnsetSRVParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 173 · function

```
void UnsetSRVParameter(FRHIBatchedShaderUnbinds & BatchedUnbinds,const FShaderResourceParameter & Parameter)
```

AST с фрагментами · строки 173–188

```
175 Если (Parameter.IsBound())
177   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
178     Если (Parameter.GetType() == EShaderParameterType::BindlessSRV)
182     Фрагмент с неоднозначным синтаксисом — else
185   Вызывает BatchedUnbinds.UnsetSRV(Parameter.GetBaseIndex())
```

<a id="sym-1526933"></a>

## UnsetUAVParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 190 · function

```
void UnsetUAVParameter(FRHIBatchedShaderUnbinds & BatchedUnbinds,const FShaderResourceParameter & Parameter)
```

AST с фрагментами · строки 190–205

```
192 Если (Parameter.IsBound())
194   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
195     Если (Parameter.GetType() == EShaderParameterType::BindlessSRV)
199     Фрагмент с неоднозначным синтаксисом — else
202   Вызывает BatchedUnbinds.UnsetUAV(Parameter.GetBaseIndex())
```

<a id="sym-1526934"></a>

## SetUniformBufferParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 207 · function

```
void SetUniformBufferParameter(FRHIBatchedShaderParameters & BatchedParameters,const FShaderUniformBufferParameter & Parameter,FRHIUniformBuffer * UniformBufferRHI)
```

AST · строки 207–217

```
210 Вызывает checkSlow(Parameter.IsInitialized())
212 Вызывает checkSlow(!Parameter.IsBound() || UniformBufferRHI)
213 Если (Parameter.IsBound())
215   Вызывает BatchedParameters.SetShaderUniformBuffer(Parameter.GetBaseIndex(), UniformBufferRHI)
```

<a id="sym-1526935"></a>

## SetUniformBufferParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 220 · function

```
void SetUniformBufferParameter(FRHIBatchedShaderParameters & BatchedParameters,const TShaderUniformBufferParameter<TBufferStruct> & Parameter,const TUniformBufferRef<TBufferStruct> & UniformBufferRef)
```

AST · строки 220–230

```
223 Вызывает checkSlow(Parameter.IsInitialized())
225 Вызывает checkSlow(!Parameter.IsBound() || IsValidRef(UniformBufferRef))
226 Если (Parameter.IsBound())
228   Вызывает SetUniformBufferParameter(BatchedParameters, Parameter, UniformBufferRef.GetReference())
```

<a id="sym-1526936"></a>

## SetUniformBufferParameter

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 233 · function

```
void SetUniformBufferParameter(FRHIBatchedShaderParameters & BatchedParameters,const TShaderUniformBufferParameter<TBufferStruct> & Parameter,const TUniformBuffer<TBufferStruct> & UniformBuffer)
```

AST · строки 233–243

```
236 Вызывает checkSlow(Parameter.IsInitialized())
238 Вызывает checkSlow(!Parameter.IsBound() || UniformBuffer.GetUniformBufferRHI())
239 Если (Parameter.IsBound())
241   Вызывает SetUniformBufferParameter(BatchedParameters, Parameter, UniformBuffer.GetUniformBufferRHI())
```

<a id="sym-1526937"></a>

## SetUniformBufferParameterImmediate

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 246 · function

```
void SetUniformBufferParameterImmediate(FRHIBatchedShaderParameters & BatchedParameters,const TShaderUniformBufferParameter<TBufferStruct> & Parameter,const TBufferStruct & UniformBufferValue)
```

AST · строки 246–255

```
249 Вызывает checkSlow(Parameter.IsInitialized())
250 Если (Parameter.IsBound())
252   Объявляет — FUniformBufferRHIRef UniformBufferRef = RHICreateUniformBuffer(&UniformBufferValue, &TBufferStruct::FTypeInfo::GetStructMetadata()->GetLayout(), UniformBuffer_SingleDraw);
253   Вызывает SetUniformBufferParameter(BatchedParameters, Parameter, UniformBufferRef.GetReference())
```

<a id="sym-1526938"></a>

## SetSingleShaderValue

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 259 · function

```
void SetSingleShaderValue(TRHICmdList & RHICmdList,TShaderTypeRHI * InShaderRHI,const FShaderParameter & Parameter,const ParameterType & Value)
```

AST · строки 259–269

```
266 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
267 Вызывает SetShaderValue(BatchedParameters, Parameter, Value)
268 Вызывает RHICmdList.SetBatchedShaderParameters(InShaderRHI, BatchedParameters)
```

<a id="sym-1526939"></a>

## SetBatchedShaderParametersMixed

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 275 · function

```
void SetBatchedShaderParametersMixed(FRHIBatchedShaderParameters & BatchedParameters,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 275–286

```
282 Вызывает SetShaderParameters(BatchedParameters, InShader, Parameters)
285 Вызывает InShader->SetParameters(BatchedParameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526940"></a>

## SetShaderParametersMixed

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 290 · function

```
void SetShaderParametersMixed(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TShaderTypeRHI * InShaderRHI,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 290–300

```
297 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
298 Вызывает SetBatchedShaderParametersMixed(BatchedParameters, InShader, Parameters, Forward<TArguments>(InArguments)...)
299 Вызывает RHICmdList.SetBatchedShaderParameters(InShaderRHI, BatchedParameters)
```

<a id="sym-1526941"></a>

## SetShaderParametersMixedVS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 304 · function

```
void SetShaderParametersMixedVS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 304–307

```
306 Вызывает SetShaderParametersMixed(RHICmdList, InShader, InShader.GetVertexShader(), Parameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526942"></a>

## SetShaderParametersMixedMS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 311 · function

```
void SetShaderParametersMixedMS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 311–314

```
313 Вызывает SetShaderParametersMixed(RHICmdList, InShader, InShader.GetMeshShader(), Parameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526943"></a>

## SetShaderParametersMixedAS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 318 · function

```
void SetShaderParametersMixedAS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 318–321

```
320 Вызывает SetShaderParametersMixed(RHICmdList, InShader, InShader.GetAmplificationShader(), Parameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526944"></a>

## SetShaderParametersMixedPS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 325 · function

```
void SetShaderParametersMixedPS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 325–328

```
327 Вызывает SetShaderParametersMixed(RHICmdList, InShader, InShader.GetPixelShader(), Parameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526945"></a>

## SetShaderParametersMixedGS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 332 · function

```
void SetShaderParametersMixedGS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 332–335

```
334 Вызывает SetShaderParametersMixed(RHICmdList, InShader, InShader.GetGeometryShader(), Parameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526946"></a>

## SetShaderParametersMixedCS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 339 · function

```
void SetShaderParametersMixedCS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,const typename TShaderType::FParameters & Parameters,TArguments &&...InArguments)
```

AST · строки 339–342

```
341 Вызывает SetShaderParametersMixed(RHICmdList, InShader, InShader.GetComputeShader(), Parameters, Forward<TArguments>(InArguments)...)
```

<a id="sym-1526947"></a>

## SetShaderParametersLegacy

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 348 · function

```
void SetShaderParametersLegacy(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TShaderTypeRHI * InShaderRHI,TArguments &&...InArguments)
```

AST · строки 348–353

```
350 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
351 Вызывает InShader->SetParameters(BatchedParameters, Forward<TArguments>(InArguments)...)
352 Вызывает RHICmdList.SetBatchedShaderParameters(InShaderRHI, BatchedParameters)
```

<a id="sym-1526948"></a>

## SetShaderParametersLegacyVS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 357 · function

```
void SetShaderParametersLegacyVS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TArguments &&...InArguments)
```

AST · строки 357–360

```
359 Вызывает SetShaderParametersLegacy(RHICmdList, InShader, InShader.GetVertexShader(), Forward<TArguments>(InArguments)...)
```

<a id="sym-1526949"></a>

## SetShaderParametersLegacyMS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 364 · function

```
void SetShaderParametersLegacyMS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TArguments &&...InArguments)
```

AST · строки 364–367

```
366 Вызывает SetShaderParametersLegacy(RHICmdList, InShader, InShader.GetMeshShader(), Forward<TArguments>(InArguments)...)
```

<a id="sym-1526950"></a>

## SetShaderParametersLegacyAS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 371 · function

```
void SetShaderParametersLegacyAS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TArguments &&...InArguments)
```

AST · строки 371–374

```
373 Вызывает SetShaderParametersLegacy(RHICmdList, InShader, InShader.GetAmplificationShader(), Forward<TArguments>(InArguments)...)
```

<a id="sym-1526951"></a>

## SetShaderParametersLegacyPS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 378 · function

```
void SetShaderParametersLegacyPS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TArguments &&...InArguments)
```

AST · строки 378–381

```
380 Вызывает SetShaderParametersLegacy(RHICmdList, InShader, InShader.GetPixelShader(), Forward<TArguments>(InArguments)...)
```

<a id="sym-1526952"></a>

## SetShaderParametersLegacyGS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 385 · function

```
void SetShaderParametersLegacyGS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TArguments &&...InArguments)
```

AST · строки 385–388

```
387 Вызывает SetShaderParametersLegacy(RHICmdList, InShader, InShader.GetGeometryShader(), Forward<TArguments>(InArguments)...)
```

<a id="sym-1526953"></a>

## SetShaderParametersLegacyCS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 392 · function

```
void SetShaderParametersLegacyCS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader,TArguments &&...InArguments)
```

AST · строки 392–395

```
394 Вызывает SetShaderParametersLegacy(RHICmdList, InShader, InShader.GetComputeShader(), Forward<TArguments>(InArguments)...)
```

<a id="sym-1526954"></a>

## UnsetShaderParametersLegacyPS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 399 · function

```
void UnsetShaderParametersLegacyPS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader)
```

AST · строки 399–407

```
401 Если (RHICmdList.NeedsShaderUnbinds())
403   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
404   Вызывает InShader->UnsetParameters(BatchedUnbinds)
405   Вызывает RHICmdList.SetBatchedShaderUnbinds(InShader.GetPixelShader(), BatchedUnbinds)
```

<a id="sym-1526955"></a>

## UnsetShaderParametersLegacyCS

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 411 · function

```
void UnsetShaderParametersLegacyCS(TRHICmdList & RHICmdList,const TShaderRef<TShaderType> & InShader)
```

AST · строки 411–419

```
413 Если (RHICmdList.NeedsShaderUnbinds())
415   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
416   Вызывает InShader->UnsetParameters(BatchedUnbinds)
417   Вызывает RHICmdList.SetBatchedShaderUnbinds(InShader.GetComputeShader(), BatchedUnbinds)
```

<a id="sym-1526956"></a>

## GUARD_SETSHADERVALUE

Source/Runtime/RenderCore/Public/ShaderParameterUtils.h, строка 435 · function

```
FMatrix44 GUARD_SETSHADERVALUE(FVector2)
```

Границы Ctags · строки 435–453

```
450 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
451 Вызывает SetTextureParameter(BatchedParameters, TextureParameter, SamplerParameter, SamplerStateRHI, TextureRHI)
452 Вызывает RHICmdList.SetBatchedShaderParameters(Shader, BatchedParameters)
```

<a id="sym-1526957"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 32 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(EShaderParameterType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1526958"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 35 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(EShaderCodeResourceBindingType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1526959"></a>

## UE::ShaderParameters::CreateUniformBufferShaderDeclaration

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 41 · prototype

```
FString UE::ShaderParameters::CreateUniformBufferShaderDeclaration(const TCHAR * Name,const FShaderParametersMetadata & UniformBufferStruct,const FRHIUniformBufferShaderBindingLayout * UniformBufferSBLayout)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522533)

Комментарий исходника

```
Creates a shader code declaration of this struct for the given shader platform.
```

<a id="sym-1526960"></a>

## UE::ShaderParameters::AddUniformBufferIncludesToEnvironment

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 42 · prototype

```
void UE::ShaderParameters::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,const TSet<const FShaderParametersMetadata * > & InUniformBuffers)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522534)

<a id="sym-1526961"></a>

## FShaderParameter::FShaderParameter

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 59 · function

```
FShaderParameter::FShaderParameter()
```

AST · строки 59–63

```
60 Инициализирует — : BufferIndex(0) , BaseIndex(0) , NumBytes(0)
63 Пустое тело функции.
```

<a id="sym-1526962"></a>

## FShaderParameter::Bind

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 65 · prototype

```
void FShaderParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName,EShaderParameterFlags Flags=SPF_Optional)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522514)

<a id="sym-1526963"></a>

## FShaderParameter::IsBound

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 67 · function

```
bool FShaderParameter::IsBound() const
```

Результат определяет оператор > для левого операнда NumBytes и правого операнда 0.

AST · строки 67–67

```
67 Возвращает NumBytes > 0
```

<a id="sym-1526964"></a>

## FShaderParameter::IsInitialized

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 69 · function

```
bool FShaderParameter::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-1526965"></a>

## FShaderParameter::GetBufferIndex

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 74 · function

```
uint32 FShaderParameter::GetBufferIndex() const
```

AST · строки 74–74

```
74 Возвращает BufferIndex
```

<a id="sym-1526966"></a>

## FShaderParameter::GetBaseIndex

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 75 · function

```
uint32 FShaderParameter::GetBaseIndex() const
```

AST · строки 75–75

```
75 Возвращает BaseIndex
```

<a id="sym-1526967"></a>

## FShaderParameter::GetNumBytes

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 76 · function

```
uint32 FShaderParameter::GetNumBytes() const
```

AST · строки 76–76

```
76 Возвращает NumBytes
```

<a id="sym-1526968"></a>

## FShaderParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 79 · prototype

```
FShaderParameter::LAYOUT_FIELD(uint16,BufferIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526969"></a>

## FShaderParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 80 · prototype

```
FShaderParameter::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526970"></a>

## FShaderParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 82 · prototype

```
FShaderParameter::LAYOUT_FIELD(uint16,NumBytes)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
0 if the parameter wasn't bound
```

<a id="sym-1526971"></a>

## FShaderResourceParameter::FShaderResourceParameter

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 90 · prototype

```
FShaderResourceParameter::FShaderResourceParameter()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526972"></a>

## FShaderResourceParameter::Bind

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 92 · prototype

```
void FShaderResourceParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName,EShaderParameterFlags Flags=SPF_Optional)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522516)

<a id="sym-1526973"></a>

## FShaderResourceParameter::IsBound

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 95 · function

```
bool FShaderResourceParameter::IsBound() const
```

Результат определяет оператор > для левого операнда NumResources и правого операнда 0.

AST · строки 95–95

```
95 Возвращает NumResources > 0
```

<a id="sym-1526974"></a>

## FShaderResourceParameter::IsInitialized

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 96 · function

```
bool FShaderResourceParameter::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-1526975"></a>

## FShaderResourceParameter::GetBaseIndex

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 98 · function

```
uint32 FShaderResourceParameter::GetBaseIndex() const
```

AST · строки 98–98

```
98 Возвращает BaseIndex
```

<a id="sym-1526976"></a>

## FShaderResourceParameter::GetNumResources

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 99 · function

```
uint32 FShaderResourceParameter::GetNumResources() const
```

AST · строки 99–99

```
99 Возвращает NumResources
```

<a id="sym-1526977"></a>

## FShaderResourceParameter::GetType

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 100 · function

```
EShaderParameterType FShaderResourceParameter::GetType() const
```

AST · строки 100–100

```
100 Возвращает Type
```

<a id="sym-1526978"></a>

## FShaderUniformBufferParameter::FShaderUniformBufferParameter

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 112 · function

```
FShaderUniformBufferParameter::FShaderUniformBufferParameter()
```

AST · строки 112–114

```
113 Инициализирует — : BaseIndex(0xffff)
114 Пустое тело функции.
```

<a id="sym-1526979"></a>

## FShaderUniformBufferParameter::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 117 · prototype

```
void FShaderUniformBufferParameter::ModifyCompilationEnvironment(const TCHAR * ParameterName,const FShaderParametersMetadata & Struct,EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522520)

<a id="sym-1526980"></a>

## FShaderUniformBufferParameter::Bind

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 120 · prototype

```
void FShaderUniformBufferParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName,EShaderParameterFlags Flags=SPF_Optional)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522521)

<a id="sym-1526981"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 122 · function

```
FArchive & operator <<(FArchive & Ar,FShaderUniformBufferParameter & P)
```

Границы Ctags · строки 122–126

```
124 Вызывает P.Serialize(Ar)
125 Возвращает Ar
```

<a id="sym-1526982"></a>

## FShaderUniformBufferParameter::IsBound

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 128 · function

```
bool FShaderUniformBufferParameter::IsBound() const
```

AST · строки 128–128

```
128 Возвращает BaseIndex != 0xffff
```

<a id="sym-1526983"></a>

## FShaderUniformBufferParameter::Serialize

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 130 · function

```
void FShaderUniformBufferParameter::Serialize(FArchive & Ar)
```

AST · строки 130–133

```
132 Операция — Ar << BaseIndex
```

<a id="sym-1526984"></a>

## FShaderUniformBufferParameter::IsInitialized

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 135 · function

```
bool FShaderUniformBufferParameter::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 135–138

```
137 Возвращает true
```

<a id="sym-1526985"></a>

## FShaderUniformBufferParameter::GetBaseIndex

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 139 · function

```
uint32 FShaderUniformBufferParameter::GetBaseIndex() const
```

AST · строки 139–139

```
139 Вызывает ensure(IsBound())
139 Возвращает BaseIndex
```

<a id="sym-1526986"></a>

## FShaderUniformBufferParameter::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 142 · prototype

```
FShaderUniformBufferParameter::LAYOUT_FIELD(uint16,BaseIndex)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1526987"></a>

## TShaderUniformBufferParameter::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 151 · function

```
void TShaderUniformBufferParameter::ModifyCompilationEnvironment(const TCHAR * ParameterName,EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FShaderUniformBufferParameter::ModifyCompilationEnvironment с аргументами ParameterName,TBufferStruct::StaticStruct,Platform,OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает FShaderUniformBufferParameter::ModifyCompilationEnvironment(ParameterName,TBufferStruct::StaticStruct,Platform,OutEnvironment)
```

<a id="sym-1526988"></a>

## operator <<

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 157 · function

```
FArchive & operator <<(FArchive & Ar,TShaderUniformBufferParameter & P)
```

Границы Ctags · строки 157–161

```
159 Вызывает P.Serialize(Ar)
160 Возвращает Ar
```

<a id="sym-1526989"></a>

## FShaderUniformBufferMemberParameter::FShaderUniformBufferMemberParameter

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 169 · prototype

```
FShaderUniformBufferMemberParameter::FShaderUniformBufferMemberParameter()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1526990"></a>

## FShaderUniformBufferMemberParameter::Bind

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 171 · prototype

```
void FShaderUniformBufferMemberParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522518)

<a id="sym-1526991"></a>

## FShaderUniformBufferMemberParameter::IsBound

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 174 · function

```
bool FShaderUniformBufferMemberParameter::IsBound() const
```

Результат определяет оператор != для левого операнда bIsBound и правого операнда 0.

AST · строки 174–174

```
174 Возвращает bIsBound != 0
```

<a id="sym-1526992"></a>

## FShaderUniformBufferMemberParameter::IsInitialized

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 175 · function

```
bool FShaderUniformBufferMemberParameter::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-1526993"></a>

## FRayTracingShaderBindingsWriter::AddBindlessParameter

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 187 · function

```
void FRayTracingShaderBindingsWriter::AddBindlessParameter(const FRHIShaderParameterResource & Parameter)
```

Передаёт управление BindlessParameters.Add с аргументами Parameter. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает BindlessParameters.Add(Parameter)
```

<a id="sym-1526994"></a>

## FRayTracingShaderBindingsWriter::Set

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 192 · function

```
void FRayTracingShaderBindingsWriter::Set(const FShaderResourceParameter & Param,FRHITexture * Value)
```

AST · строки 192–199

```
194 Если (Param.IsBound())
196   Вызывает checkf(Param.GetNumResources() == 1, TEXT("Resource array binding is not implemented"))
197   Записывает в Textures[Param.GetBaseIndex()] значение Value
```

<a id="sym-1526995"></a>

## FRayTracingShaderBindingsWriter::Set

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 201 · function

```
void FRayTracingShaderBindingsWriter::Set(const FShaderResourceParameter & Param,FRHIShaderResourceView * Value)
```

AST · строки 201–208

```
203 Если (Param.IsBound())
205   Вызывает checkf(Param.GetNumResources() == 1, TEXT("Resource array binding is not implemented"))
206   Записывает в SRVs[Param.GetBaseIndex()] значение Value
```

<a id="sym-1526996"></a>

## FRayTracingShaderBindingsWriter::Set

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 210 · function

```
void FRayTracingShaderBindingsWriter::Set(const FShaderUniformBufferParameter & Param,FRHIUniformBuffer * Value)
```

AST · строки 210–216

```
212 Если (Param.IsBound())
214   Записывает в UniformBuffers[Param.GetBaseIndex()] значение Value
```

<a id="sym-1526997"></a>

## FRayTracingShaderBindingsWriter::Set

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 218 · function

```
void FRayTracingShaderBindingsWriter::Set(const FShaderResourceParameter & Param,FRHIUnorderedAccessView * Value)
```

AST · строки 218–225

```
220 Если (Param.IsBound())
222   Вызывает checkf(Param.GetNumResources() == 1, TEXT("Resource array binding is not implemented"))
223   Записывает в UAVs[Param.GetBaseIndex()] значение Value
```

<a id="sym-1526998"></a>

## FRayTracingShaderBindingsWriter::Set

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 227 · function

```
void FRayTracingShaderBindingsWriter::Set(const FShaderResourceParameter & Param,FRHISamplerState * Value)
```

AST · строки 227–234

```
229 Если (Param.IsBound())
231   Вызывает checkf(Param.GetNumResources() == 1, TEXT("Resource array binding is not implemented"))
232   Записывает в Samplers[Param.GetBaseIndex()] значение Value
```

<a id="sym-1526999"></a>

## FRayTracingShaderBindingsWriter::SetTexture

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 236 · function

```
void FRayTracingShaderBindingsWriter::SetTexture(uint16 BaseIndex,FRHITexture * Value)
```

AST · строки 236–240

```
238 Вызывает checkSlow(BaseIndex < UE_ARRAY_COUNT(Textures))
239 Записывает в Textures[BaseIndex] значение Value
```

<a id="sym-1527000"></a>

## FRayTracingShaderBindingsWriter::SetSRV

Source/Runtime/RenderCore/Public/ShaderParameters.h, строка 242 · function

```
void FRayTracingShaderBindingsWriter::SetSRV(uint16 BaseIndex,FRHIShaderResourceView * Value)
```

AST · строки 242–246

```
244 Вызывает checkSlow(BaseIndex < UE_ARRAY_COUNT(SRVs))
245 Записывает в SRVs[BaseIndex] значение Value
```

