# Записи 562001–563000

[По модулям](README.md) · [Предыдущий том](symbols-0562.md) · [Следующий том](symbols-0564.md)

<a id="sym-562001"></a>

## WriteOutput

Plugins/PCG/Shaders/Private/PCGRayTrace.usf, строка 56 · function

```
void WriteOutput(int InRayIndex,float3 InHitPosition,float2 InTexCoords,float3 InNormals,int InStatus)
```

AST · строки 56–68

```
58 Объявляет — const uint PackedPositionAddress = InRayIndex * (PCG_RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS << 2);
59 Объявляет — const uint PackedTexCoordsAddress = PackedPositionAddress + (4 << 2);
60 Объявляет — const uint PackedNormalsAddress = PackedPositionAddress + (8 << 2);
61 Объявляет — const uint4 PositionAndValid = uint4(asuint(InHitPosition - InPreViewTranslation), (uint)InStatus);
62 Объявляет — const uint4 TexCoords = uint4(asuint(InTexCoords).xy, 0u, 0u);
63 Объявляет — const uint4 Normals = uint4(asuint(InNormals).xyz, 0u);
65 Вызывает InOutPackedData.Store4(PackedPositionAddress, PositionAndValid)
66 Вызывает InOutPackedData.Store4(PackedTexCoordsAddress, TexCoords)
67 Вызывает InOutPackedData.Store4(PackedNormalsAddress, Normals)
```

<a id="sym-562002"></a>

## PCGRayTraceCommon

Plugins/PCG/Shaders/Private/PCGRayTrace.usf, строка 70 · function

```
void PCGRayTraceCommon(int InRayIndex,float3 InOrigin,float3 InDirection,float InLength)
```

AST · строки 70–143

```
72 Объявляет — FRayDesc Ray;
73 Записывает в Ray.Origin значение InOrigin
74 Записывает в Ray.Direction значение InDirection
75 Записывает в Ray.TMin значение 0.001f
76 Записывает в Ray.TMax значение InLength
78 Объявляет — FTraceRayInlineContext TraceRayInlineContext = CreateTraceRayInlineContext();
79 Записывает в TraceRayInlineContext.MaxIterations значение 32
81 Объявляет — const FTraceRayInlineResult TraceResult = TraceRayInline(InTLAS, /*RayFlags=*/0x0, /*InstanceInclusionMask=*/~0x0, Ray.GetNativeDesc(), TraceRayInlineContext);
83 Если (TraceResult.IsHit())
85   Объявляет — float2 TexCoords = 0.0f;
86   Объявляет — float3 Normal;
88   Ветка препроцессора — #if PLATFORM_SUPPORTS_INLINE_RAY_TRACING_TRIANGLE_ATTRIBUTES
89     Объявляет — const FTriangleBaseAttributes Attributes = LoadInlineRayTracingTriangleAttributes( InRayTracingSceneMetadata, TraceResult.InstanceContributionToHitGroupIndex, RAY_TRACING_NUM_SHADER_SLOTS, TraceResult.GeometryIndex, TraceResult.PrimitiveIndex);
96     Объявляет — const FInstanceSceneData InstanceData = GetInstanceSceneData(TraceResult.InstanceID);
97     Объявляет — const FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
100     Объявляет — const uint TexCoordsBufferOffset = InPrimitiveUVOffsets[PrimitiveData.PersistentPrimitiveIndex * 2 + 0];
103     Если (TexCoordsBufferOffset != ~0u)
106       Объявляет — const uint NumUVChannels = InPrimitiveUVOffsets[PrimitiveData.PersistentPrimitiveIndex * 2 + 1];
108       Если (InTexCoordsChannelIndex >= 0 && InTexCoordsChannelIndex < NumUVChannels)
110         Объявляет — const Buffer_float2 TexCoordsBuffer = BufferFromCollection_Buffer_float2(InPrimitiveUVCollection, TexCoordsBufferOffset);
113         Объявляет — const float2 VertexUVs[] = { TexCoordsBuffer.Load(NumUVChannels * Attributes.Indices[0] + InTexCoordsChannelIndex), TexCoordsBuffer.Load(NumUVChannels * Attributes.Indices[1] + InTexCoordsChannelIndex), TexCoordsBuffer.Load(NumUVChannels * Attributes.Indices[2] + InTexCoordsChannelIndex) };
120         Объявляет — const float3 Barycentrics = float3(1.0f - TraceResult.Barycentrics.x - TraceResult.Barycentrics.y, TraceResult.Barycentrics.x, TraceResult.Barycentrics.y);
121         Записывает в TexCoords значение VertexUVs[0] * Barycentrics.x + VertexUVs[1] * Barycentrics.y + VertexUVs[2] * Barycentrics.z
126   Ветка препроцессора — #if PLATFORM_SUPPORTS_INLINE_RAY_TRACING_TRIANGLE_NORMALS
127     Записывает в Normal значение TraceResult.WorldGeometryNormal
128     Ветка препроцессора — #elif PLATFORM_SUPPORTS_INLINE_RAY_TRACING_TRIANGLE_ATTRIBUTES
130       Записывает в Normal значение cross(Attributes.LocalPositions[2] - Attributes.LocalPositions[0], Attributes.LocalPositions[1] - Attributes.LocalPositions[0])
131       Записывает в Normal значение normalize(mul(Normal, (float3x3)TraceResult.WorldToObject3x4))
132       Ветка препроцессора — #else
133         Записывает в Normal значение PCG_DEFAULT_NORMAL
136   Вызывает WriteOutput(InRayIndex, Ray.Origin + Ray.Direction * TraceResult.HitT, TexCoords, Normal, /*Status=*/0u)
138 Иначе
141   Вызывает WriteOutput(InRayIndex, Ray.Origin + Ray.Direction * Ray.TMax, /*TexCoords=*/0.0f, PCG_DEFAULT_NORMAL, PCG_RAY_CULLED)
```

<a id="sym-562003"></a>

## ReadInput

Plugins/PCG/Shaders/Private/PCGRayTrace.usf, строка 161 · prototype

```
ReadInput(RayIndex,Origin,Direction,Length,Status)
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается ReadInput(RayIndex, Origin, Direction, Length, Status). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-562004"></a>

## PCGRayTraceCommon

Plugins/PCG/Shaders/Private/PCGRayTrace.usf, строка 170 · prototype

```
PCGRayTraceCommon(RayIndex,Origin,Direction,Length)
```

Вхождение вызова · строки 170–170

```
170 В теле другой функции вызывается PCGRayTraceCommon(RayIndex, Origin, Direction, Length). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-562005"></a>

## ComputeSeed

Plugins/PCG/Shaders/Private/PCGSceneWriter.usf, строка 23 · function

```
uint ComputeSeed(uint A,uint B)
```

AST · строки 23–26

```
25 Возвращает ((A * 196314165U) + 907633515U) ^ ((B * 73148459U) + 453816763U)
```

<a id="sym-562006"></a>

## FRand

Plugins/PCG/Shaders/Private/PCGSceneWriter.usf, строка 29 · function

```
float FRand(inout uint InOutSeed)
```

AST · строки 29–36

```
31 Записывает в InOutSeed значение (InOutSeed * 196314165U) + 907633515U
33 Объявляет — const float Result = asfloat(0x3F800000U | (InOutSeed >> 9));
35 Возвращает Result - 1.0f
```

<a id="sym-562007"></a>

## CullInstance

Plugins/PCG/Shaders/Private/PCGSceneWriter.usf, строка 38 · function

```
void CullInstance(uint InstanceId)
```

Передаёт управление WriteInstancePrimitiveIdAndFlags с аргументами InstanceId, InPrimitiveId, INSTANCE_SCENE_DATA_FLAG_HIDDEN. Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
41 Вызывает WriteInstancePrimitiveIdAndFlags(InstanceId, InPrimitiveId, INSTANCE_SCENE_DATA_FLAG_HIDDEN)
```

<a id="sym-562008"></a>

## CullInstance

Plugins/PCG/Shaders/Private/PCGSceneWriter.usf, строка 69 · prototype

```
CullInstance(InstanceId)
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается CullInstance(InstanceId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-562009"></a>

## InitializeInstanceSceneDataWS

Plugins/PCG/Shaders/Private/PCGSceneWriter.usf, строка 84 · prototype

```
InitializeInstanceSceneDataWS(InstanceId,InPrimitiveId,LocalInstanceId,InPayloadDataFlags,InCustomDataCount,FRand (Seed),DFFromTileOffset (LWCPromote (LocalToWorld)))
```

Комментарий исходника

```
todo_pcg: We should write local space transforms to the instance data buffer from the SM Spawner and use InitializeInstanceSceneData (non-WS) here instead.
```

<a id="sym-562010"></a>

## WriteInstanceCustomData

Plugins/PCG/Shaders/Private/PCGSceneWriter.usf, строка 106 · prototype

```
WriteInstanceCustomData(PayloadOffsets,Float4Index,asfloat (CustomData))
```

Вхождение вызова · строки 106–106

```
106 В теле другой функции вызывается WriteInstanceCustomData(PayloadOffsets, Float4Index, asfloat(CustomData)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-562011"></a>

## PCG_STORE_RESULT

Plugins/PCG/Shaders/Private/PCGTexureDownsample.usf, строка 89 · prototype

```
PCG_STORE_RESULT()
```

[Одноимённые определения макроса](macros.md#macro-1638)

<a id="sym-562012"></a>

## IPCGCodeEditorTextProvider::GetDeclarationsText

Plugins/PCG/Source/PCG/Internal/Compute/IPCGCodeEditorTextProvider.h, строка 24 · prototype

```
FString IPCGCodeEditorTextProvider::GetDeclarationsText() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-562013"></a>

## IPCGCodeEditorTextProvider::GetFunctionsText

Plugins/PCG/Source/PCG/Internal/Compute/IPCGCodeEditorTextProvider.h, строка 27 · prototype

```
FString IPCGCodeEditorTextProvider::GetFunctionsText() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-562014"></a>

## IPCGCodeEditorTextProvider::GetSourceText

Plugins/PCG/Source/PCG/Internal/Compute/IPCGCodeEditorTextProvider.h, строка 30 · prototype

```
FString IPCGCodeEditorTextProvider::GetSourceText() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-562015"></a>

## IPCGCodeEditorTextProvider::SetFunctionsText

Plugins/PCG/Source/PCG/Internal/Compute/IPCGCodeEditorTextProvider.h, строка 33 · prototype

```
void IPCGCodeEditorTextProvider::SetFunctionsText(const FString & InText)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-562016"></a>

## IPCGCodeEditorTextProvider::SetSourceText

Plugins/PCG/Source/PCG/Internal/Compute/IPCGCodeEditorTextProvider.h, строка 36 · prototype

```
void IPCGCodeEditorTextProvider::SetSourceText(const FString & InText)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-562017"></a>

## IPCGCodeEditorTextProvider::IsReadOnly

Plugins/PCG/Source/PCG/Internal/Compute/IPCGCodeEditorTextProvider.h, строка 39 · prototype

```
bool IPCGCodeEditorTextProvider::IsReadOnly() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-562018"></a>

## FPCGCompilerDiagnostic::FPCGCompilerDiagnostic

Plugins/PCG/Source/PCG/Internal/Compute/PCGCompilerDiagnostic.h, строка 23 · prototype

```
FPCGCompilerDiagnostic::FPCGCompilerDiagnostic()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562019"></a>

## FPCGCompilerDiagnostic::FPCGCompilerDiagnostic

Plugins/PCG/Source/PCG/Internal/Compute/PCGCompilerDiagnostic.h, строка 24 · prototype

```
FPCGCompilerDiagnostic::FPCGCompilerDiagnostic(const FPCGCompilerDiagnostic &)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562020"></a>

## FPCGCompilerDiagnostic::operator =

Plugins/PCG/Source/PCG/Internal/Compute/PCGCompilerDiagnostic.h, строка 25 · prototype

```
FPCGCompilerDiagnostic & FPCGCompilerDiagnostic::operator =(const FPCGCompilerDiagnostic &)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-562021"></a>

## FPCGHLSLSyntaxTokenizer::FPCGHLSLSyntaxTokenizer

Plugins/PCG/Source/PCG/Internal/Compute/PCGHLSLSyntaxTokenizer.h, строка 17 · prototype

```
FPCGHLSLSyntaxTokenizer::FPCGHLSLSyntaxTokenizer(const FPCGSyntaxTokenizerParams & InParams={})
```

[Разбор связанной реализации](symbols-0565.md#sym-564041)

<a id="sym-562022"></a>

## FPCGInteractiveToolWorkingData_Actors::FPCGInteractiveToolWorkingData_Actors

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolActorsData.h, строка 17 · prototype

```
FPCGInteractiveToolWorkingData_Actors::FPCGInteractiveToolWorkingData_Actors()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562023"></a>

## FPCGInteractiveToolWorkingData_Actors::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolActorsData.h, строка 19 · prototype

```
void FPCGInteractiveToolWorkingData_Actors::InitializeRuntimeElementData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565060)

<a id="sym-562024"></a>

## FPCGInteractiveToolWorkingData_Actors::IsValid

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolActorsData.h, строка 21 · prototype

```
bool FPCGInteractiveToolWorkingData_Actors::IsValid() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565061)

<a id="sym-562025"></a>

## FPCGInteractiveToolWorkingData_Actors::GetParamData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolActorsData.h, строка 23 · prototype

```
UPCGParamData * FPCGInteractiveToolWorkingData_Actors::GetParamData() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565062)

<a id="sym-562026"></a>

## FPCGInteractiveToolWorkingData_Actors::InitializeInternal

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolActorsData.h, строка 26 · prototype

```
void FPCGInteractiveToolWorkingData_Actors::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565063)

<a id="sym-562027"></a>

## FPCGInteractiveToolWorkingDataGeneratedResources::FPCGInteractiveToolWorkingDataGeneratedResources

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 21 · prototype

```
FPCGInteractiveToolWorkingDataGeneratedResources::FPCGInteractiveToolWorkingDataGeneratedResources()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562028"></a>

## FPCGInteractiveToolWorkingDataGeneratedResources::~FPCGInteractiveToolWorkingDataGeneratedResources

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 22 · prototype

```
FPCGInteractiveToolWorkingDataGeneratedResources::~FPCGInteractiveToolWorkingDataGeneratedResources()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562029"></a>

## FPCGInteractiveToolWorkingDataGeneratedResources::Finalize

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 26 · prototype

```
void FPCGInteractiveToolWorkingDataGeneratedResources::Finalize()
```

[Разбор связанной реализации](symbols-0566.md#sym-565072)

Комментарий исходника

```
Finalizes generated resources (e.g. remove Transient flag).
```

<a id="sym-562030"></a>

## FPCGInteractiveToolWorkingDataGeneratedResources::Cleanup

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 29 · prototype

```
void FPCGInteractiveToolWorkingDataGeneratedResources::Cleanup()
```

[Разбор связанной реализации](symbols-0566.md#sym-565073)

Комментарий исходника

```
Remove and destroy generated resources.
```

<a id="sym-562031"></a>

## FPCGInteractiveToolWorkingDataContext::FPCGInteractiveToolWorkingDataContext

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 44 · prototype

```
FPCGInteractiveToolWorkingDataContext::FPCGInteractiveToolWorkingDataContext()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562032"></a>

## FPCGInteractiveToolWorkingDataContext::~FPCGInteractiveToolWorkingDataContext

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 45 · prototype

```
FPCGInteractiveToolWorkingDataContext::~FPCGInteractiveToolWorkingDataContext()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562033"></a>

## FPCGInteractiveToolWorkingData::IsInitialized

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 84 · prototype

```
bool FPCGInteractiveToolWorkingData::IsInitialized() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565064)

<a id="sym-562034"></a>

## FPCGInteractiveToolWorkingData::IsValid

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 86 · prototype

```
bool FPCGInteractiveToolWorkingData::IsValid() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565065)

<a id="sym-562035"></a>

## FPCGInteractiveToolWorkingData::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 91 · prototype

```
void FPCGInteractiveToolWorkingData::InitializeRuntimeElementData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565066)

Комментарий исходника

```
Construct and add pcg data to the runtime context.
This will translate data from this struct into UPCGData to be processed by the graph.
Add dynamic tracking keys in here if you want to refresh when a change to your source data happens.
```

<a id="sym-562036"></a>

## FPCGInteractiveToolWorkingData::Initialize

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 96 · prototype

```
void FPCGInteractiveToolWorkingData::Initialize(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565067)

Комментарий исходника

```
Initializes data used by the tool working data. Initialize is called once when the working data is created.
```

<a id="sym-562037"></a>

## FPCGInteractiveToolWorkingData::OnToolStart

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 100 · prototype

```
void FPCGInteractiveToolWorkingData::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565069)

Комментарий исходника

```
OnToolStart is called every time the tool is started up, or when the data is created.
Can be used to save the initial state of persistent data to restore to on Cancel, or to Modify existing data.
```

<a id="sym-562038"></a>

## FPCGInteractiveToolWorkingData::OnToolApply

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 103 · prototype

```
void FPCGInteractiveToolWorkingData::OnToolApply(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565070)

Комментарий исходника

```
Called when the tool is applied. Finalize changes here.
```

<a id="sym-562039"></a>

## FPCGInteractiveToolWorkingData::OnToolCancel

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 106 · prototype

```
void FPCGInteractiveToolWorkingData::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565071)

Комментарий исходника

```
Called when the tool is canceled. Revert changes you have made here.
```

<a id="sym-562040"></a>

## FPCGInteractiveToolWorkingData::OnResetToolDataRequested

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 109 · function

```
void FPCGInteractiveToolWorkingData::OnResetToolDataRequested(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-562041"></a>

## FPCGInteractiveToolWorkingData::InitializeInternal

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 113 · prototype

```
void FPCGInteractiveToolWorkingData::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565068)

Комментарий исходника

```
Implement your initialization logic here. Called by Initialize.
```

<a id="sym-562042"></a>

## FPCGInteractiveToolWorkingData::OnToolShutdown

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolBaseData.h, строка 117 · function

```
void FPCGInteractiveToolWorkingData::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-562043"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::FPCGInteractiveToolWorkingData_PointArrayData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 20 · prototype

```
FPCGInteractiveToolWorkingData_PointArrayData::FPCGInteractiveToolWorkingData_PointArrayData()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562044"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::IsValid

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 22 · prototype

```
bool FPCGInteractiveToolWorkingData_PointArrayData::IsValid() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565081)

<a id="sym-562045"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 23 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::InitializeRuntimeElementData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565080)

<a id="sym-562046"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::GetPointArrayData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 25 · prototype

```
UPCGPointArrayData * FPCGInteractiveToolWorkingData_PointArrayData::GetPointArrayData() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565082)

<a id="sym-562047"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::InitializeInternal

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 28 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565074)

<a id="sym-562048"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolStart

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 29 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565075)

<a id="sym-562049"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolApply

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 30 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolApply(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565076)

<a id="sym-562050"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolCancel

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 31 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565077)

<a id="sym-562051"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnResetToolDataRequested

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 32 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnResetToolDataRequested(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565079)

<a id="sym-562052"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolShutdown

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolPointData.h, строка 34 · prototype

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565078)

<a id="sym-562053"></a>

## FPCGInteractiveToolWorkingData_Spline::FPCGInteractiveToolWorkingData_Spline

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 18 · prototype

```
FPCGInteractiveToolWorkingData_Spline::FPCGInteractiveToolWorkingData_Spline()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562054"></a>

## FPCGInteractiveToolWorkingData_Spline::~FPCGInteractiveToolWorkingData_Spline

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 19 · prototype

```
FPCGInteractiveToolWorkingData_Spline::~FPCGInteractiveToolWorkingData_Spline()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562055"></a>

## FPCGInteractiveToolWorkingData_Spline::IsValid

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 21 · prototype

```
bool FPCGInteractiveToolWorkingData_Spline::IsValid() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565094)

<a id="sym-562056"></a>

## FPCGInteractiveToolWorkingData_Spline::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 22 · prototype

```
void FPCGInteractiveToolWorkingData_Spline::InitializeRuntimeElementData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565093)

<a id="sym-562057"></a>

## FPCGInteractiveToolWorkingData_Spline::GetSplineComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 24 · prototype

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::GetSplineComponent() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565083)

<a id="sym-562058"></a>

## FPCGInteractiveToolWorkingData_Spline::OnToolStart

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 28 · prototype

```
void FPCGInteractiveToolWorkingData_Spline::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565085)

<a id="sym-562059"></a>

## FPCGInteractiveToolWorkingData_Spline::OnToolCancel

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 29 · prototype

```
void FPCGInteractiveToolWorkingData_Spline::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565086)

<a id="sym-562060"></a>

## FPCGInteractiveToolWorkingData_Spline::OnResetToolDataRequested

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 30 · prototype

```
void FPCGInteractiveToolWorkingData_Spline::OnResetToolDataRequested(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565088)

<a id="sym-562061"></a>

## FPCGInteractiveToolWorkingData_Spline::OnToolShutdown

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 32 · prototype

```
void FPCGInteractiveToolWorkingData_Spline::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565087)

<a id="sym-562062"></a>

## FPCGInteractiveToolWorkingData_Spline::InitializeInternal

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 35 · prototype

```
void FPCGInteractiveToolWorkingData_Spline::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565084)

<a id="sym-562063"></a>

## FPCGInteractiveToolWorkingData_Spline::FindOrGenerateSplineComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 38 · prototype

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::FindOrGenerateSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565089)

<a id="sym-562064"></a>

## FPCGInteractiveToolWorkingData_Spline::FindMatchingSplineComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 40 · prototype

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::FindMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565090)

<a id="sym-562065"></a>

## FPCGInteractiveToolWorkingData_Spline::GenerateMatchingSplineComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 41 · prototype

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::GenerateMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565092)

<a id="sym-562066"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::FPCGInteractiveToolWorkingData_SplineSurface

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 65 · prototype

```
FPCGInteractiveToolWorkingData_SplineSurface::FPCGInteractiveToolWorkingData_SplineSurface()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562067"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::~FPCGInteractiveToolWorkingData_SplineSurface

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 66 · prototype

```
FPCGInteractiveToolWorkingData_SplineSurface::~FPCGInteractiveToolWorkingData_SplineSurface()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562068"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 71 · prototype

```
USplineComponent * FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565095)

Комментарий исходника

```
We look for and generate a closed spline component.
```

<a id="sym-562069"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::GenerateMatchingSplineComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolSplineData.h, строка 72 · prototype

```
USplineComponent * FPCGInteractiveToolWorkingData_SplineSurface::GenerateMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565098)

<a id="sym-562070"></a>

## FPCGInteractiveToolWorkingData_Volume::IsValid

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 36 · prototype

```
bool FPCGInteractiveToolWorkingData_Volume::IsValid() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565099)

<a id="sym-562071"></a>

## FPCGInteractiveToolWorkingData_Volume::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 37 · prototype

```
void FPCGInteractiveToolWorkingData_Volume::InitializeRuntimeElementData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565100)

<a id="sym-562072"></a>

## FPCGInteractiveToolWorkingData_Volume::OnToolStart

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 41 · prototype

```
void FPCGInteractiveToolWorkingData_Volume::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565102)

<a id="sym-562073"></a>

## FPCGInteractiveToolWorkingData_Volume::OnToolCancel

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 42 · prototype

```
void FPCGInteractiveToolWorkingData_Volume::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565103)

<a id="sym-562074"></a>

## FPCGInteractiveToolWorkingData_Volume::OnToolShutdown

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 44 · prototype

```
void FPCGInteractiveToolWorkingData_Volume::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565104)

<a id="sym-562075"></a>

## FPCGInteractiveToolWorkingData_Volume::InitializeInternal

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 47 · prototype

```
void FPCGInteractiveToolWorkingData_Volume::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565101)

<a id="sym-562076"></a>

## FPCGInteractiveToolWorkingData_Volume::FindOrCreateBrushComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 52 · prototype

```
UBrushComponent * FPCGInteractiveToolWorkingData_Volume::FindOrCreateBrushComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565105)

<a id="sym-562077"></a>

## FPCGInteractiveToolWorkingData_Volume::FindMatchingBrushComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 53 · prototype

```
UBrushComponent * FPCGInteractiveToolWorkingData_Volume::FindMatchingBrushComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565106)

<a id="sym-562078"></a>

## FPCGInteractiveToolWorkingData_Volume::GenerateMatchingBrushComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 54 · prototype

```
UBrushComponent * FPCGInteractiveToolWorkingData_Volume::GenerateMatchingBrushComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565108)

<a id="sym-562079"></a>

## FPCGInteractiveToolWorkingData_Volume::FindBoxComponent

Plugins/PCG/Source/PCG/Internal/Data/Tool/PCGToolVolumeData.h, строка 55 · prototype

```
UBoxComponent * FPCGInteractiveToolWorkingData_Volume::FindBoxComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

[Разбор связанной реализации](symbols-0566.md#sym-565109)

<a id="sym-562080"></a>

## UPCGApplySplineToComponentSettings::UPCGApplySplineToComponentSettings

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 29 · prototype

```
UPCGApplySplineToComponentSettings::UPCGApplySplineToComponentSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565306)

<a id="sym-562081"></a>

## UPCGApplySplineToComponentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 33 · function

```
FName UPCGApplySplineToComponentSettings::GetDefaultNodeName() const
```

AST · строки 33–33

```
33 Возвращает FName(TEXT("ApplySplineToComponent"))
```

<a id="sym-562082"></a>

## UPCGApplySplineToComponentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 34 · function

```
FText UPCGApplySplineToComponentSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplySplineToComponent", "NodeTitle", "Apply Spline To Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает NSLOCTEXT("PCGApplySplineToComponent", "NodeTitle", "Apply Spline To Component")
```

<a id="sym-562083"></a>

## UPCGApplySplineToComponentSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 35 · function

```
FText UPCGApplySplineToComponentSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGApplySplineToComponent", "NodeTooltip", "Applies PCG spline data to an existing spline component.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает NSLOCTEXT("PCGApplySplineToComponent", "NodeTooltip", "Applies PCG spline data to an existing spline component.")
```

<a id="sym-562084"></a>

## UPCGApplySplineToComponentSettings::GetType

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 36 · function

```
EPCGSettingsType UPCGApplySplineToComponentSettings::GetType() const
```

AST · строки 36–36

```
36 Возвращает EPCGSettingsType::Generic
```

<a id="sym-562085"></a>

## UPCGApplySplineToComponentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 40 · prototype

```
TArray<FPCGPinProperties> UPCGApplySplineToComponentSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565307)

<a id="sym-562086"></a>

## UPCGApplySplineToComponentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UPCGApplySplineToComponentSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565308)

<a id="sym-562087"></a>

## UPCGApplySplineToComponentSettings::CreateElement

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 42 · prototype

```
FPCGElementPtr UPCGApplySplineToComponentSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565309)

<a id="sym-562088"></a>

## FPCGApplySplineToComponentElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 59 · function

```
bool FPCGApplySplineToComponentElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-562089"></a>

## FPCGApplySplineToComponentElement::IsCacheable

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 60 · function

```
bool FPCGApplySplineToComponentElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-562090"></a>

## FPCGApplySplineToComponentElement::ExecuteInternal

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGApplySplineToComponent.h, строка 63 · prototype

```
bool FPCGApplySplineToComponentElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565310)

<a id="sym-562091"></a>

## UPCGGetEditorCamerasSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 30 · function

```
FName UPCGGetEditorCamerasSettings::GetDefaultNodeName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("GetEditorCameras"))
```

<a id="sym-562092"></a>

## UPCGGetEditorCamerasSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 31 · prototype

```
FText UPCGGetEditorCamerasSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565312)

<a id="sym-562093"></a>

## UPCGGetEditorCamerasSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 32 · prototype

```
FText UPCGGetEditorCamerasSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565313)

<a id="sym-562094"></a>

## UPCGGetEditorCamerasSettings::GetType

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 33 · function

```
EPCGSettingsType UPCGGetEditorCamerasSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::Generic
```

<a id="sym-562095"></a>

## UPCGGetEditorCamerasSettings::InputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 37 · function

```
TArray<FPCGPinProperties> UPCGGetEditorCamerasSettings::InputPinProperties() const
```

AST · строки 37–37

```
37 Возвращает {}
```

<a id="sym-562096"></a>

## UPCGGetEditorCamerasSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPCGGetEditorCamerasSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565314)

<a id="sym-562097"></a>

## UPCGGetEditorCamerasSettings::CreateElement

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 39 · prototype

```
FPCGElementPtr UPCGGetEditorCamerasSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565315)

<a id="sym-562098"></a>

## FPCGGetEditorCamerasElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 47 · function

```
bool FPCGGetEditorCamerasElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-562099"></a>

## FPCGGetEditorCamerasElement::IsCacheable

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 49 · function

```
bool FPCGGetEditorCamerasElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-562100"></a>

## FPCGGetEditorCamerasElement::ExecuteInternal

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorCameras.h, строка 52 · prototype

```
bool FPCGGetEditorCamerasElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565316)

<a id="sym-562101"></a>

## UPCGGetEditorSelectionSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 24 · function

```
FName UPCGGetEditorSelectionSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("GetEditorSelection"))
```

<a id="sym-562102"></a>

## UPCGGetEditorSelectionSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 25 · function

```
FText UPCGGetEditorSelectionSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetEditorSelectionElement", "NodeTitle", "Get Editor Selection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("PCGGetEditorSelectionElement", "NodeTitle", "Get Editor Selection")
```

<a id="sym-562103"></a>

## UPCGGetEditorSelectionSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 26 · function

```
FText UPCGGetEditorSelectionSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetEditorSelectionElement", "NodeTooltip", "Produces a single point per editor-selected actor, carrying the actor transform and bounds.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NSLOCTEXT("PCGGetEditorSelectionElement", "NodeTooltip", "Produces a single point per editor-selected actor, carrying the actor transform and bounds.")
```

<a id="sym-562104"></a>

## UPCGGetEditorSelectionSettings::GetType

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 27 · function

```
EPCGSettingsType UPCGGetEditorSelectionSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-562105"></a>

## UPCGGetEditorSelectionSettings::InputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 31 · function

```
TArray<FPCGPinProperties> UPCGGetEditorSelectionSettings::InputPinProperties() const
```

AST · строки 31–31

```
31 Возвращает {}
```

<a id="sym-562106"></a>

## UPCGGetEditorSelectionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 32 · function

```
TArray<FPCGPinProperties> UPCGGetEditorSelectionSettings::OutputPinProperties() const
```

Возвращает результат UPCGSettings::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает UPCGSettings::DefaultPointOutputPinProperties()
```

<a id="sym-562107"></a>

## UPCGGetEditorSelectionSettings::CreateElement

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 33 · prototype

```
FPCGElementPtr UPCGGetEditorSelectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565318)

<a id="sym-562108"></a>

## FPCGGetEditorSelectionElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 46 · function

```
bool FPCGGetEditorSelectionElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-562109"></a>

## FPCGGetEditorSelectionElement::IsCacheable

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 48 · function

```
bool FPCGGetEditorSelectionElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-562110"></a>

## FPCGGetEditorSelectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGGetEditorSelection.h, строка 51 · prototype

```
bool FPCGGetEditorSelectionElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565319)

<a id="sym-562111"></a>

## UPCGRemoveActorsFromWorldSettings::UPCGRemoveActorsFromWorldSettings

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 21 · prototype

```
UPCGRemoveActorsFromWorldSettings::UPCGRemoveActorsFromWorldSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565320)

<a id="sym-562112"></a>

## UPCGRemoveActorsFromWorldSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 25 · function

```
FName UPCGRemoveActorsFromWorldSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("RemoveActorsFromWorld"))
```

<a id="sym-562113"></a>

## UPCGRemoveActorsFromWorldSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 26 · prototype

```
FText UPCGRemoveActorsFromWorldSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565321)

<a id="sym-562114"></a>

## UPCGRemoveActorsFromWorldSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 27 · prototype

```
FText UPCGRemoveActorsFromWorldSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565322)

<a id="sym-562115"></a>

## UPCGRemoveActorsFromWorldSettings::InputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGRemoveActorsFromWorldSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565323)

<a id="sym-562116"></a>

## UPCGRemoveActorsFromWorldSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGRemoveActorsFromWorldSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565324)

<a id="sym-562117"></a>

## UPCGRemoveActorsFromWorldSettings::CreateElement

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 34 · prototype

```
FPCGElementPtr UPCGRemoveActorsFromWorldSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565325)

<a id="sym-562118"></a>

## FPCGRemoveActorsFromWorldElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 52 · function

```
bool FPCGRemoveActorsFromWorldElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-562119"></a>

## FPCGRemoveActorsFromWorldElement::IsCacheable

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 54 · function

```
bool FPCGRemoveActorsFromWorldElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-562120"></a>

## FPCGRemoveActorsFromWorldElement::ExecuteInternal

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 56 · prototype

```
bool FPCGRemoveActorsFromWorldElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565326)

<a id="sym-562121"></a>

## FPCGRemoveActorsFromWorldElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGRemoveActorsFromWorld.h, строка 57 · function

```
bool FPCGRemoveActorsFromWorldElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-562122"></a>

## UPCGTeleportSettings::UPCGTeleportSettings

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 22 · prototype

```
UPCGTeleportSettings::UPCGTeleportSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565328)

<a id="sym-562123"></a>

## UPCGTeleportSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 26 · function

```
FName UPCGTeleportSettings::GetDefaultNodeName() const
```

AST · строки 26–26

```
26 Возвращает FName(TEXT("TeleportActorsAndComponents"))
```

<a id="sym-562124"></a>

## UPCGTeleportSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 27 · function

```
FText UPCGTeleportSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGTeleportElement", "NodeTitle", "Teleport Actors And Components". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("PCGTeleportElement", "NodeTitle", "Teleport Actors And Components")
```

<a id="sym-562125"></a>

## UPCGTeleportSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 28 · function

```
FText UPCGTeleportSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGTeleportElement", "NodeTooltip", "Teleports actors and scene components to the transform specified per input point.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает NSLOCTEXT("PCGTeleportElement", "NodeTooltip", "Teleports actors and scene components to the transform specified per input point.")
```

<a id="sym-562126"></a>

## UPCGTeleportSettings::GetType

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 29 · function

```
EPCGSettingsType UPCGTeleportSettings::GetType() const
```

AST · строки 29–29

```
29 Возвращает EPCGSettingsType::Generic
```

<a id="sym-562127"></a>

## UPCGTeleportSettings::InputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 33 · prototype

```
TArray<FPCGPinProperties> UPCGTeleportSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565329)

<a id="sym-562128"></a>

## UPCGTeleportSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGTeleportSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565330)

<a id="sym-562129"></a>

## UPCGTeleportSettings::CreateElement

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 35 · prototype

```
FPCGElementPtr UPCGTeleportSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565331)

<a id="sym-562130"></a>

## FPCGTeleportElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 56 · function

```
bool FPCGTeleportElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-562131"></a>

## FPCGTeleportElement::IsCacheable

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 58 · function

```
bool FPCGTeleportElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-562132"></a>

## FPCGTeleportElement::ExecuteInternal

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 61 · prototype

```
bool FPCGTeleportElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565332)

<a id="sym-562133"></a>

## FPCGTeleportElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Internal/Elements/Editor/PCGTeleportElement.h, строка 62 · function

```
bool FPCGTeleportElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-562134"></a>

## UPCGDownsampleTextureSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 32 · function

```
FName UPCGDownsampleTextureSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "DownsampleTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("DownsampleTexture")
```

<a id="sym-562135"></a>

## UPCGDownsampleTextureSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 33 · prototype

```
FText UPCGDownsampleTextureSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566841)

<a id="sym-562136"></a>

## UPCGDownsampleTextureSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 34 · prototype

```
FText UPCGDownsampleTextureSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566842)

<a id="sym-562137"></a>

## UPCGDownsampleTextureSettings::GetType

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 35 · function

```
EPCGSettingsType UPCGDownsampleTextureSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::Generic
```

<a id="sym-562138"></a>

## UPCGDownsampleTextureSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 37 · function

```
bool UPCGDownsampleTextureSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-562139"></a>

## UPCGDownsampleTextureSettings::PadResolutionToSquare

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 39 · function

```
bool UPCGDownsampleTextureSettings::PadResolutionToSquare() const
```

AST · строки 39–39

```
39 Возвращает bPadResolutionToSquare
```

<a id="sym-562140"></a>

## UPCGDownsampleTextureSettings::PadResolutionToNextPowerOfTwo

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 40 · function

```
bool UPCGDownsampleTextureSettings::PadResolutionToNextPowerOfTwo() const
```

AST · строки 40–40

```
40 Возвращает bPadResolutionToNextPowerOfTwo
```

<a id="sym-562141"></a>

## UPCGDownsampleTextureSettings::InputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGDownsampleTextureSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566843)

<a id="sym-562142"></a>

## UPCGDownsampleTextureSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGDownsampleTextureSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566844)

<a id="sym-562143"></a>

## UPCGDownsampleTextureSettings::CreateElement

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 45 · prototype

```
FPCGElementPtr UPCGDownsampleTextureSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0567.md#sym-566845)

<a id="sym-562144"></a>

## UPCGDownsampleTextureSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 47 · function

```
bool UPCGDownsampleTextureSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-562145"></a>

## UPCGDownsampleTextureSettings::GetMode

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 52 · function

```
EPCGTextureDownsampleMode UPCGDownsampleTextureSettings::GetMode() const
```

AST · строки 52–52

```
52 Возвращает Mode
```

<a id="sym-562146"></a>

## FPCGDownsampleTextureElement::ExecuteInternal

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 90 · prototype

```
bool FPCGDownsampleTextureElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0567.md#sym-566846)

<a id="sym-562147"></a>

## FPCGDownsampleTextureElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 91 · function

```
bool FPCGDownsampleTextureElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-562148"></a>

## FPCGDownsampleTextureElement::CreateContext

Plugins/PCG/Source/PCG/Internal/Elements/PCGDownsampleTexture.h, строка 92 · function

```
FPCGContext * FPCGDownsampleTextureElement::CreateContext()
```

AST · строки 92–92

```
92 Возвращает new FPCGDownsampleTextureContext()
```

<a id="sym-562149"></a>

## FPCGExecutionSourceRef::FPCGExecutionSourceRef

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 31 · prototype

```
FPCGExecutionSourceRef::FPCGExecutionSourceRef(IPCGGraphExecutionSource * InExecutionSource,const FPCGExecutionSourceOctreeIDSharedRef & InIdShared)
```

[Разбор связанной реализации](symbols-0569.md#sym-568585)

<a id="sym-562150"></a>

## FPCGExecutionSourceRef::SetExecutionSource

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 33 · prototype

```
void FPCGExecutionSourceRef::SetExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568586)

<a id="sym-562151"></a>

## FPCGExecutionSourceRef::GetExecutionSource

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 34 · function

```
IPCGGraphExecutionSource * FPCGExecutionSourceRef::GetExecutionSource() const
```

AST · строки 34–34

```
34 Возвращает ExecutionSource
```

<a id="sym-562152"></a>

## FPCGExecutionSourceRef::IsExecutionSourceValid

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 35 · prototype

```
bool FPCGExecutionSourceRef::IsExecutionSourceValid() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568587)

<a id="sym-562153"></a>

## FPCGExecutionSourceRef::UpdateBounds

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 36 · prototype

```
void FPCGExecutionSourceRef::UpdateBounds()
```

[Разбор связанной реализации](symbols-0569.md#sym-568588)

<a id="sym-562154"></a>

## FPCGExecutionSourceRefSemantics::GetBoundingBox

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 54 · function

```
const FBoxSphereBounds & FPCGExecutionSourceRefSemantics::GetBoundingBox(const FPCGExecutionSourceRef & InVolume)
```

Границы Ctags · строки 54–57

```
56 Возвращает InVolume.Bounds
```

<a id="sym-562155"></a>

## FPCGExecutionSourceRefSemantics::ApplyOffset

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 59 · function

```
void FPCGExecutionSourceRefSemantics::ApplyOffset(FPCGExecutionSourceRef & InVolume,const FVector & Offset)
```

AST · строки 59–62

```
61 Обновляет InVolume.Bounds.Origin операцией += с Offset
```

<a id="sym-562156"></a>

## FPCGExecutionSourceRefSemantics::SetElementId

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 64 · function

```
void FPCGExecutionSourceRefSemantics::SetElementId(const FPCGExecutionSourceRef & Element,FOctreeElementId2 OctreeElementID)
```

Выполняет присваивание Element.IdShared->Id из OctreeElementID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Element.IdShared->Id значение OctreeElementID
```

<a id="sym-562157"></a>

## FPCGExecutionSourceOctreeAndMap::FPCGExecutionSourceOctreeAndMap

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 76 · prototype

```
FPCGExecutionSourceOctreeAndMap::FPCGExecutionSourceOctreeAndMap()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562158"></a>

## FPCGExecutionSourceOctreeAndMap::FPCGExecutionSourceOctreeAndMap

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 77 · prototype

```
FPCGExecutionSourceOctreeAndMap::FPCGExecutionSourceOctreeAndMap(const FVector & InOrigin,FVector::FReal InExtent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568589)

<a id="sym-562159"></a>

## FPCGExecutionSourceOctreeAndMap::Reset

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 79 · prototype

```
void FPCGExecutionSourceOctreeAndMap::Reset(const FVector & InOrigin,FVector::FReal InExtent)
```

[Разбор связанной реализации](symbols-0569.md#sym-568590)

<a id="sym-562160"></a>

## FPCGExecutionSourceOctreeAndMap::GetAllExecutionSources

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 81 · prototype

```
TSet<IPCGGraphExecutionSource * > FPCGExecutionSourceOctreeAndMap::GetAllExecutionSources() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568596)

<a id="sym-562161"></a>

## FPCGExecutionSourceOctreeAndMap::FindElementsWithBoundsTest

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 84 · function

```
void FPCGExecutionSourceOctreeAndMap::FindElementsWithBoundsTest(const FBoxCenterAndExtent & BoxBounds,const IterateBoundsFunc & Func) const
```

AST · строки 84–94

```
86 Объявляет — UE::TReadScopeLock ReadLock(Lock);
87 Возвращает Octree.FindElementsWithBoundsTest(BoxBounds, [&Func](const FPCGExecutionSourceRef& ExecutionSourceRef) { if (ExecutionSourceRef.IsExecutionSourceValid()) { Func(ExecutionSourceRef); } })
```

<a id="sym-562162"></a>

## FPCGExecutionSourceOctreeAndMap::FindElementsWithBoundsTest::__anon324ac2c00402

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 88 · function

```
FPCGExecutionSourceOctreeAndMap::FindElementsWithBoundsTest::__anon324ac2c00402(const FPCGExecutionSourceRef& ExecutionSourceRef)
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — [&Func]
89 Если (ExecutionSourceRef.IsExecutionSourceValid())
91   Вызывает Func(ExecutionSourceRef)
```

<a id="sym-562163"></a>

## FPCGExecutionSourceOctreeAndMap::Contains

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 96 · prototype

```
bool FPCGExecutionSourceOctreeAndMap::Contains(const IPCGGraphExecutionSource * InExecutionSource) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568591)

<a id="sym-562164"></a>

## FPCGExecutionSourceOctreeAndMap::GetBounds

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 97 · prototype

```
FBox FPCGExecutionSourceOctreeAndMap::GetBounds(const IPCGGraphExecutionSource * InExecutionSource) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568592)

<a id="sym-562165"></a>

## FPCGExecutionSourceOctreeAndMap::AddOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 99 · prototype

```
void FPCGExecutionSourceOctreeAndMap::AddOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,FBox & OutBounds,bool & bOutExecutionSourceHasChanged,bool & bOutExecutionSourcetWasAdded)
```

[Разбор связанной реализации](symbols-0569.md#sym-568593)

<a id="sym-562166"></a>

## FPCGExecutionSourceOctreeAndMap::RemapExecutionSource

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 100 · prototype

```
bool FPCGExecutionSourceOctreeAndMap::RemapExecutionSource(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource,bool & bOutBoundsHasChanged)
```

[Разбор связанной реализации](symbols-0569.md#sym-568594)

<a id="sym-562167"></a>

## FPCGExecutionSourceOctreeAndMap::RemoveExecutionSource

Plugins/PCG/Source/PCG/Internal/Grid/PCGExecutionSourceOctree.h, строка 101 · prototype

```
bool FPCGExecutionSourceOctreeAndMap::RemoveExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568595)

<a id="sym-562168"></a>

## PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGAttributeAccessorHelpersInternal.h, строка 22 · function

```
decltype(auto) PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(const FProperty * InProperty,Func && Functor)
```

AST · строки 22–134

```
26 Операция — using ReturnType = decltype(Functor(Signature<FPCGPropertyPathAccessor<FSoftObjectPath>>{}, InProperty));
28 Если (!InProperty)
30   Возвращает ReturnType{}
33 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(InProperty))
35   Если (NumericProperty->IsFloatingPoint())
38     Возвращает Functor(Signature<FPCGNumericPropertyAccessor<double>>{}, NumericProperty)
40   Иначе
40     Если (NumericProperty->IsInteger())
43       Если (NumericProperty->IsA<FInt64Property>() || NumericProperty->IsA<FUInt64Property>())
45         Возвращает Functor(Signature<FPCGNumericPropertyAccessor<int64>>{}, NumericProperty)
47       Иначе
49         Возвращает Functor(Signature<FPCGNumericPropertyAccessor<int32>>{}, NumericProperty)
53 Иначе
53   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
55     Возвращает Functor(Signature<FPCGPropertyAccessor<bool, FBoolProperty>>{}, BoolProperty)
57   Иначе
57     Если (const FStrProperty* StringProperty = CastField<FStrProperty>(InProperty))
59       Возвращает Functor(Signature<FPCGPropertyAccessor<FString, FStrProperty>>{}, StringProperty)
61     Иначе
61       Если (const FNameProperty* NameProperty = CastField<FNameProperty>(InProperty))
63         Возвращает Functor(Signature<FPCGPropertyAccessor<FName, FNameProperty>>{}, NameProperty)
65       Иначе
65         Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
67           Возвращает Functor(Signature<FPCGEnumPropertyAccessor>{}, EnumProperty)
69         Иначе
69           Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InProperty))
71             Возвращает Functor(Signature<FPCGPropertySoftClassPathAccessor>{}, SoftClassProperty)
73           Иначе
73             Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InProperty))
75               Возвращает Functor(Signature<FPCGPropertySoftObjectPathAccessor>{}, SoftObjectProperty)
77             Иначе
77               Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InProperty))
79                 Возвращает Functor(Signature<FPCGPropertyObjectPtrAccessor<FClassProperty>>{}, ClassProperty)
81               Иначе
81                 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
83                   Возвращает Functor(Signature<FPCGPropertyObjectPtrAccessor<FObjectProperty>>{}, ObjectProperty)
85                 Иначе
85                   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
87                     Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
89                       Возвращает Functor(Signature<FPCGPropertyStructAccessor<FVector>>{}, StructProperty)
91                     Иначе
91                       Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
93                         Возвращает Functor(Signature<FPCGPropertyStructAccessor<FVector4>>{}, StructProperty)
95                       Иначе
95                         Если (StructProperty->Struct == TBaseStructure<FQuat>::Get())
97                           Возвращает Functor(Signature<FPCGPropertyStructAccessor<FQuat>>{}, StructProperty)
99                         Иначе
99                           Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
101                             Возвращает Functor(Signature<FPCGPropertyStructAccessor<FTransform>>{}, StructProperty)
103                           Иначе
103                             Если (StructProperty->Struct == TBaseStructure<FRotator>::Get())
105                               Возвращает Functor(Signature<FPCGPropertyStructAccessor<FRotator>>{}, StructProperty)
107                             Иначе
107                               Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get())
109                                 Возвращает Functor(Signature<FPCGPropertyStructAccessor<FVector2D>>{}, StructProperty)
111                               Иначе
111                                 Если (StructProperty->Struct == TBaseStructure<FSoftObjectPath>::Get())
113                                   Возвращает Functor(Signature<FPCGPropertyStructAccessor<FSoftObjectPath>>{}, StructProperty)
115                                 Иначе
115                                   Если (StructProperty->Struct == TBaseStructure<FSoftClassPath>::Get())
117                                     Возвращает Functor(Signature<FPCGPropertyStructAccessor<FSoftClassPath>>{}, StructProperty)
119                                   Иначе
119                                     Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
121                                       Возвращает Functor(Signature<FPCGLinearColorAccessor>{}, StructProperty)
123                                     Иначе
123                                       Если (StructProperty->Struct == TBaseStructure<FColor>::Get())
125                                         Возвращает Functor(Signature<FPCGColorAccessor>{}, StructProperty)
127                                       Иначе
127                                         Если (StructProperty->Struct && StructProperty->Struct->IsChildOf(FPCGAttributePropertySelector::StaticStruct()))
129                                           Возвращает Functor(Signature<FPCGAttributePropertySelectorAccessor>{}, StructProperty)
133 Возвращает ReturnType{}
```

<a id="sym-562169"></a>

## PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGAttributeAccessorHelpersInternal.h, строка 137 · function

```
decltype(auto) PCGAttributeAccessorHelpers::Internal::DispatchPropertyTypes(const FName InPropertyName,const UStruct * InStruct,Func && Functor)
```

AST · строки 137–149

```
139 Если (InStruct)
141   Если (const FProperty* Property = PCGPropertyHelpers::FindPropertyByName(InStruct, InPropertyName))
143     Возвращает DispatchPropertyTypes(Property, std::forward<Func>(Functor))
147 Операция — using ReturnType = decltype(Functor(static_cast<FPCGPropertyPathAccessor<FSoftObjectPath>*>(nullptr), static_cast<const FProperty*>(nullptr)));
148 Возвращает ReturnType{}
```

<a id="sym-562170"></a>

## IPCGArrayWrapperAccessor::IPCGArrayWrapperAccessor

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.cpp, строка 9 · function

```
IPCGArrayWrapperAccessor::IPCGArrayWrapperAccessor(const FArrayProperty * InProperty,TArray<const FProperty * > && ExtraPropertiesToArray,const FProperty * UnderlyingProperty,TArray<const FProperty * > && ExtraPropertiesToUnderlying,bool bUseGenericAccessor)
```

AST · строки 9–48

```
10 Инициализирует — : IPCGAttributeAccessor(/*bInReadOnly=*/ false, static_cast<int16>(EPCGMetadataTypes::Unknown)) , IPCGPropertyChain(InProperty, std::move(ExtraPropertiesToArray)) , Property(InProperty)
14 Вызывает check(Property && UnderlyingProperty)
16 Если (ExtraPropertiesToUnderlying.IsEmpty())
18   Записывает в UnderlyingAccessor значение PCGAttributeAccessorHelpers::CreatePropertyAccessor(UnderlyingProperty, bUseGenericAccessor)
20 Иначе
22   Если (ExtraPropertiesToUnderlying.Last() != UnderlyingProperty)
24     Вызывает ExtraPropertiesToUnderlying.Add(UnderlyingProperty)
27   Записывает в UnderlyingAccessor значение PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(MoveTemp(ExtraPropertiesToUnderlying), bUseGenericAccessor)
30 Если (!UnderlyingAccessor)
32   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidUnderlyingAccessor", "[IPCGArrayWrapperAccessor] Failed to create a property accessor for property {0}."), FText::FromString(UnderlyingProperty->GetName())))
33   Завершает вызов без значения
36 Если (!UnderlyingAccessor->GetUnderlyingDesc().IsSingleValue())
38   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NotSingleValue", "[IPCGArrayWrapperAccessor] Tried to create an accessor with 2 containers in the path. Unsupported."))
39   Вызывает UnderlyingAccessor.Reset()
40   Завершает вызов без значения
44 Записывает в UnderlyingDesc значение UnderlyingAccessor->GetUnderlyingDesc()
45 Записывает в UnderlyingType значение UnderlyingAccessor->GetUnderlyingType()
47 Записывает в UnderlyingDesc.ContainerTypes значение {EPCGMetadataAttributeContainerTypes::Array}
```

<a id="sym-562171"></a>

## IPCGArrayWrapperAccessor::SetRangeVirtual

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.cpp, строка 50 · function

```
bool IPCGArrayWrapperAccessor::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

AST · строки 50–96

```
52 Объявляет — using namespace PCG::Private;
54 Если (!InValues.IsType<FInValuesAsArray>() || !UnderlyingAccessor)
56   Возвращает false
59 Объявляет — const FInValuesAsArray& InValuesAsArray = InValues.Get<FInValuesAsArray>();
62 Объявляет — TArray<void*, TInlineAllocator<256>> ContainerKeys;
63 Вызывает PCGPropertyAccessor::GetContainerKeys(0, Count, Keys, ContainerKeys)
64 Если (ContainerKeys.IsEmpty())
66   Возвращает false
70 Вызывает PCGPropertyAccessor::AddressOffset<void*>(GetPropertyChain(), ContainerKeys)
72 Объявляет — TArray<void*> Addresses;
74 Цикл — for (int32 i = 0; i < Count; ++i)
76   Объявляет — auto [DataPtr, ArrayNum] = InValuesAsArray.InValues[i];
78   Объявляет — FScriptArrayHelper ArrayHelper(Property, ContainerKeys[i]);
79   Вызывает ArrayHelper.Resize(ArrayNum)
82   Вызывает Addresses.SetNumUninitialized(ArrayNum, EAllowShrinking::No)
83   Цикл — for (int32 j = 0; j < ArrayNum; ++j)
85     Записывает в Addresses[j] значение ArrayHelper.GetRawPtr(j)
88   Объявляет — FPCGAttributeAccessorKeysGenericPtrs ArrayKeys{Addresses};
89   Если (!UnderlyingAccessor->SetRangeVirtual(FInValues{TInPlaceType<FInValuesByValue>{}, DataPtr, ArrayNum}, /*Count=*/ArrayNum, /*Index=*/0, ArrayKeys, Flags))
91     Возвращает false
95 Возвращает true
```

<a id="sym-562172"></a>

## PCGContainerAccessorHelpers::MakeContainerAccessor

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.cpp, строка 98 · function

```
TUniquePtr<IPCGAttributeAccessor> PCGContainerAccessorHelpers::MakeContainerAccessor(TConstArrayView<const FProperty * > PropertyChain,bool bUseGenericAccessor)
```

AST · строки 98–146

```
101 Объявляет — int32 ContainerPropertyIndex = INDEX_NONE;
102 Объявляет — int32 Index = 0;
103 Объявляет — const FArrayProperty* ArrayProperty = nullptr;
104 Перебор — for (const FProperty* Property : PropertyChain)
106   Вызывает check(Property)
107   Если (Property->IsA<FArrayProperty>())
109     Если (ContainerPropertyIndex != INDEX_NONE)
111       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidChain", "[PCGContainerAccessorHelpers::MakeContainerAccessor] Tried to create an accessor on a property chain with multiple containers. Unsupported."))
112       Возвращает nullptr
115     Записывает в ContainerPropertyIndex значение Index
116     Записывает в ArrayProperty значение CastField<FArrayProperty>(Property)
119   Операция — ++Index
122 Если (ContainerPropertyIndex == INDEX_NONE || ContainerPropertyIndex >= PropertyChain.Num() - 1)
124   Возвращает nullptr
127 Вызывает check(ArrayProperty)
129 Объявляет — TArray<const FProperty*> ParentProperties(PropertyChain.GetData(), ContainerPropertyIndex + 1);
130 Объявляет — TArray<const FProperty*> ChildProperties(PropertyChain.GetData() + ContainerPropertyIndex + 1, PropertyChain.Num() - ContainerPropertyIndex - 1);
132 Если (!PCGAttributeAccessorHelpers::IsPropertyAccessorSupported(ChildProperties.Last(), bUseGenericAccessor))
134   Возвращает nullptr
138 Если (ChildProperties.Num() <= 1 && bUseGenericAccessor)
140   Возвращает MakeUnique<FPCGPropertyGenericAccessor>(ArrayProperty, MoveTemp(ParentProperties))
142 Иначе
144   Возвращает MakeUnique<IPCGArrayWrapperAccessor>(ArrayProperty, MoveTemp(ParentProperties), ChildProperties.Last(), MoveTemp(ChildProperties), bUseGenericAccessor)
```

<a id="sym-562173"></a>

## IPCGArrayWrapperAccessor::IPCGArrayWrapperAccessor

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.h, строка 22 · prototype

```
IPCGArrayWrapperAccessor::IPCGArrayWrapperAccessor(const FArrayProperty * InProperty,TArray<const FProperty * > && ExtraPropertiesToArray,const FProperty * UnderlyingProperty,TArray<const FProperty * > && ExtraPropertiesToUnderlying,bool bUseGenericAccessor)
```

[Разбор связанной реализации](symbols-0563.md#sym-562170)

Комментарий исходника

```
ExtraProperties are properties to arrive to the ArrayProperty. UnderlyingAccessor is for writing into an element of the array.
```

<a id="sym-562174"></a>

## IPCGArrayWrapperAccessor::GetRangeVirtual

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.h, строка 25 · function

```
bool IPCGArrayWrapperAccessor::GetRangeVirtual(PCG::Private::FOutValues OutValues,int32 Count,int32 Index,const IPCGAttributeAccessorKeys & Keys) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–29

```
28 Возвращает false
```

<a id="sym-562175"></a>

## IPCGArrayWrapperAccessor::SetRangeVirtual

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.h, строка 31 · prototype

```
bool IPCGArrayWrapperAccessor::SetRangeVirtual(PCG::Private::FInValues InValues,int32 Count,int32 Index,IPCGAttributeAccessorKeys & Keys,EPCGAttributeAccessorFlags Flags)
```

[Разбор связанной реализации](symbols-0563.md#sym-562171)

<a id="sym-562176"></a>

## PCGContainerAccessorHelpers::MakeContainerAccessor

Plugins/PCG/Source/PCG/Internal/Metadata/Accessors/PCGContainerAccessor.h, строка 40 · prototype

```
TUniquePtr<IPCGAttributeAccessor> PCGContainerAccessorHelpers::MakeContainerAccessor(TConstArrayView<const FProperty * > PropertyChain,bool bUseGenericAccessor=false)
```

[Разбор связанной реализации](symbols-0563.md#sym-562172)

<a id="sym-562177"></a>

## FPCGTrackingManager::~FPCGTrackingManager

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 59 · prototype

```
FPCGTrackingManager::~FPCGTrackingManager()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562178"></a>

## FPCGTrackingManager::Initialize

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 62 · prototype

```
void FPCGTrackingManager::Initialize()
```

[Разбор связанной реализации](symbols-0572.md#sym-571520)

Комментарий исходника

```
Initializes callbacks, etc, tied to the PCG subsystem
```

<a id="sym-562179"></a>

## FPCGTrackingManager::Deinitialize

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 65 · prototype

```
void FPCGTrackingManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0572.md#sym-571521)

Комментарий исходника

```
Deinitializes callbacks, etc, tied to the PCG subsystem
```

<a id="sym-562180"></a>

## FPCGTrackingManager::Tick

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 68 · prototype

```
void FPCGTrackingManager::Tick()
```

[Разбор связанной реализации](symbols-0572.md#sym-571522)

Комментарий исходника

```
Should be called by the subsystem to handle delayed operations.
```

<a id="sym-562181"></a>

## FPCGTrackingManager::GetWorld

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 71 · prototype

```
UWorld * FPCGTrackingManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571525)

Комментарий исходника

```
Returns the PCGSubystem's World
```

<a id="sym-562182"></a>

## FPCGTrackingManager::IsTracking

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 74 · prototype

```
bool FPCGTrackingManager::IsTracking() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571577)

<a id="sym-562183"></a>

## FPCGTrackingManager::IsKeyTracked

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 75 · prototype

```
bool FPCGTrackingManager::IsKeyTracked(const FPCGSelectionKey & InKey) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571573)

<a id="sym-562184"></a>

## FPCGTrackingManager::ForEachTrackedKey

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 76 · prototype

```
void FPCGTrackingManager::ForEachTrackedKey(TFunctionRef<bool (const FPCGSelectionKey &,const TSet<IPCGGraphExecutionSource * > &)> InCallback) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571574)

<a id="sym-562185"></a>

## FPCGTrackingManager::ClearCacheForKeys

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 78 · prototype

```
bool FPCGTrackingManager::ClearCacheForKeys(TArrayView<FPCGSelectionKey> InKeys,const IPCGGraphExecutionSource * InExecutionSource,const bool bIntersect,const UObject * InOriginatingChange) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571604)

Комментарий исходника

```
Gather all settings from a given execution source that track the key, and clear the cache for them. Returns true if we should dirty afterwards (aka at least one settings was cleared and/or landscape changed).
```

<a id="sym-562186"></a>

## FPCGTrackingManager::OnSelectionKeyChanged

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 80 · prototype

```
void FPCGTrackingManager::OnSelectionKeyChanged(const FPCGSelectionKey & InSelectionKey)
```

[Разбор связанной реализации](symbols-0572.md#sym-571592)

<a id="sym-562187"></a>

## FPCGTrackingManager::OnSelectionKeyChanged

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 81 · prototype

```
void FPCGTrackingManager::OnSelectionKeyChanged(const FPCGSelectionKey & InSelectionKey,const UObject * InOriginatingChangeObject,TArrayView<const FBox> InBounds)
```

[Разбор связанной реализации](symbols-0572.md#sym-571593)

<a id="sym-562188"></a>

## FPCGTrackingManager::OnSelectionKeyChanged

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 82 · prototype

```
void FPCGTrackingManager::OnSelectionKeyChanged(const FPCGSelectionKey & InSelectionKey,const UObject * InOriginatingChangeObject,const TSet<FName> & InRemovedTags,bool bInNoRefreshOwner,TArrayView<const FBox> InBounds)
```

[Разбор связанной реализации](symbols-0572.md#sym-571594)

<a id="sym-562189"></a>

## FPCGTrackingManager::NotifyObjectChanged

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 84 · prototype

```
void FPCGTrackingManager::NotifyObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571591)

<a id="sym-562190"></a>

## FPCGTrackingManager::BuildPartitionActorRecords

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 86 · prototype

```
void FPCGTrackingManager::BuildPartitionActorRecords(APCGWorldActor * PCGWorldActor,UWorldPartition * WorldPartition,TMap<FPCGGridCellDescriptor,FGuid> & OutPartitionActorRecords,TSet<FGuid> & OutInvalidPartitionActors)
```

[Разбор связанной реализации](symbols-0572.md#sym-571585)

<a id="sym-562191"></a>

## FPCGTrackingManager::RemoveExecutionSourceDependency

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 89 · prototype

```
bool FPCGTrackingManager::RemoveExecutionSourceDependency(const IPCGGraphExecutionSource * InOriginatingExecutionSource,const IPCGGraphExecutionSource * InDependentExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571576)

Комментарий исходника

```
Returns true if originating execution source is null or if dependent execution source has no more dependencies
```

<a id="sym-562192"></a>

## FPCGTrackingManager::ForAllIntersectingPartitionActors

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 93 · prototype

```
void FPCGTrackingManager::ForAllIntersectingPartitionActors(const FBox & InBounds,TFunctionRef<void (APCGPartitionActor *)> InFunc) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571548)

Комментарий исходника

```
Iterate other all the int coordinates given a box and call a callback. Thread safe
```

<a id="sym-562193"></a>

## FPCGTrackingManager::RegisterOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 96 · prototype

```
bool FPCGTrackingManager::RegisterOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoPartitionMapping=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571530)

Комментарий исходника

```
Register a new execution source or update it. Returns true if it was added/updated. Thread safe
```

<a id="sym-562194"></a>

## FPCGTrackingManager::RemapExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 99 · prototype

```
bool FPCGTrackingManager::RemapExecutionSource(const IPCGGraphExecutionSource * OldExecutionSource,IPCGGraphExecutionSource * NewExecutionSource,bool bDoPartitionMapping)
```

[Разбор связанной реализации](symbols-0572.md#sym-571534)

Комментарий исходника

```
In case of blueprints, we need to remap the old execution source destroyed by the construction script to the new one. Returns true if a re-mapping was done. Thread safe
```

<a id="sym-562195"></a>

## FPCGTrackingManager::UnregisterExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 102 · prototype

```
void FPCGTrackingManager::UnregisterExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bForce=false)
```

[Разбор связанной реализации](symbols-0572.md#sym-571536)

Комментарий исходника

```
Unregister a execution source. Can force it, if we have a delayed unregister. Thread safe
```

<a id="sym-562196"></a>

## FPCGTrackingManager::RegisterPartitionActor

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 105 · prototype

```
void FPCGTrackingManager::RegisterPartitionActor(APCGPartitionActor * InActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571544)

Комментарий исходника

```
Register a new Partition actor, will be added to a map and will query all intersecting volume to bind to them if asked. Thread safe
```

<a id="sym-562197"></a>

## FPCGTrackingManager::UnregisterPartitionActor

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 108 · prototype

```
void FPCGTrackingManager::UnregisterPartitionActor(APCGPartitionActor * InActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571546)

Комментарий исходника

```
Unregister a Partition actor, will be removed from the map and remove itself to all intersecting volumes. Thread safe
```

<a id="sym-562198"></a>

## FPCGTrackingManager::GetAllRegisteredPartitionedExecutionSources

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 111 · prototype

```
TSet<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllRegisteredPartitionedExecutionSources() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571559)

Комментарий исходника

```
Return a copy of all the registered partitioned execution sources. Thread safe
```

<a id="sym-562199"></a>

## FPCGTrackingManager::GetAllRegisteredNonPartitionedExecutionSources

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 114 · prototype

```
TSet<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllRegisteredNonPartitionedExecutionSources() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571560)

Комментарий исходника

```
Return a copy of all the registered non-partitioned execution sources. Thread safe
```

<a id="sym-562200"></a>

## FPCGTrackingManager::GetAllRegisteredExecutionSources

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 117 · prototype

```
TSet<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllRegisteredExecutionSources() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571561)

Комментарий исходника

```
Return a copy of all the registered execution sources. Thread safe
```

<a id="sym-562201"></a>

## FPCGTrackingManager::GetLocalComponent

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 120 · prototype

```
UPCGComponent * FPCGTrackingManager::GetLocalComponent(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords,const UPCGComponent * InOriginalComponent) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571562)

Комментарий исходника

```
Retrieves a local component using grid descriptor and grid coordinates, returns nullptr if no such component is found.
```

<a id="sym-562202"></a>

## FPCGTrackingManager::GetPartitionActor

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 122 · prototype

```
APCGPartitionActor * FPCGTrackingManager::GetPartitionActor(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571563)

<a id="sym-562203"></a>

## FPCGTrackingManager::DoesPartitionActorRecordExist

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 126 · prototype

```
bool FPCGTrackingManager::DoesPartitionActorRecordExist(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571564)

Комментарий исходника

```
Returns true if there is record of a partition actor living in a certain grid cell, regardless of whether or not it is loaded.
```

<a id="sym-562204"></a>

## FPCGTrackingManager::RegisterDelegates

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 131 · prototype

```
void FPCGTrackingManager::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0572.md#sym-571578)

<a id="sym-562205"></a>

## FPCGTrackingManager::UnregisterDelegates

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 132 · prototype

```
void FPCGTrackingManager::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0572.md#sym-571579)

<a id="sym-562206"></a>

## FPCGTrackingManager::ResetPartitionActorsMap

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 135 · prototype

```
void FPCGTrackingManager::ResetPartitionActorsMap()
```

[Разбор связанной реализации](symbols-0572.md#sym-571575)

Комментарий исходника

```
If the partition grid size change, call this to empty the Partition actors map
```

<a id="sym-562207"></a>

## FPCGTrackingManager::RegisterTracking

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 137 · prototype

```
void FPCGTrackingManager::RegisterTracking(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571565)

<a id="sym-562208"></a>

## FPCGTrackingManager::UpdateTracking

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 138 · prototype

```
void FPCGTrackingManager::UpdateTracking(IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGSelectionKey> * OptionalChangedKeys=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571566)

<a id="sym-562209"></a>

## FPCGTrackingManager::RegisterOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 140 · prototype

```
bool FPCGTrackingManager::RegisterOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoPartitionMapping,bool bForce)
```

[Разбор связанной реализации](symbols-0572.md#sym-571531)

<a id="sym-562210"></a>

## FPCGTrackingManager::FPCGTrackingManager

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 145 · prototype

```
FPCGTrackingManager::FPCGTrackingManager()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-562211"></a>

## FPCGTrackingManager::FPCGTrackingManager

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 146 · prototype

```
FPCGTrackingManager::FPCGTrackingManager(UPCGSubsystem * PCGSubsystem)
```

[Разбор связанной реализации](symbols-0572.md#sym-571519)

<a id="sym-562212"></a>

## FPCGTrackingManager::RegisterOrUpdatePartitionedExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 148 · prototype

```
bool FPCGTrackingManager::RegisterOrUpdatePartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoPartitionMapping=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571532)

<a id="sym-562213"></a>

## FPCGTrackingManager::RegisterOrUpdateNonPartitionedExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 149 · prototype

```
bool FPCGTrackingManager::RegisterOrUpdateNonPartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571533)

<a id="sym-562214"></a>

## FPCGTrackingManager::UnregisterPartitionedExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 151 · prototype

```
void FPCGTrackingManager::UnregisterPartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571537)

<a id="sym-562215"></a>

## FPCGTrackingManager::UnregisterNonPartitionedExecutionSource

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 152 · prototype

```
void FPCGTrackingManager::UnregisterNonPartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571538)

<a id="sym-562216"></a>

## FPCGTrackingManager::DispatchToRegisteredLocalComponents

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 155 · prototype

```
TArray<FPCGTaskId> FPCGTrackingManager::DispatchToRegisteredLocalComponents(UPCGComponent * OriginalComponent,const TFunctionRef<FPCGTaskId (UPCGComponent *,const TArray<FPCGTaskId> &)> & InFunc) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571526)

Комментарий исходника

```
Call the InFunc function to all local component registered to the original component. Return the list of all the tasks scheduled. Thread safe
```

<a id="sym-562217"></a>

## FPCGTrackingManager::DispatchToLocalComponents

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 158 · prototype

```
TArray<FPCGTaskId> FPCGTrackingManager::DispatchToLocalComponents(UPCGComponent * OriginalComponent,const TSet<TObjectPtr<APCGPartitionActor>> & PartitionActors,const TFunctionRef<FPCGTaskId (UPCGComponent *,const TArray<FPCGTaskId> &)> & InFunc) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571527)

Комментарий исходника

```
Call the InFunc function to all local component from the set of partition actors. Return the list of all the tasks scheduled.
```

<a id="sym-562218"></a>

## FPCGTrackingManager::ForAllIntersectingPartitionedExecutionSources

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 161 · prototype

```
void FPCGTrackingManager::ForAllIntersectingPartitionedExecutionSources(const FBoxCenterAndExtent & InBounds,TFunctionRef<void (IPCGGraphExecutionSource *)> InFunc) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571539)

Комментарий исходника

```
Call the InFunc function to all partitioned execution sources which bounds intersect 'InBounds'.
```

<a id="sym-562219"></a>

## FPCGTrackingManager::ForAllOriginalExecutionSources

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 164 · prototype

```
void FPCGTrackingManager::ForAllOriginalExecutionSources(TFunctionRef<void (IPCGGraphExecutionSource *)> InFunc)
```

[Разбор связанной реализации](symbols-0572.md#sym-571541)

Комментарий исходника

```
Call the InFunc function for all original execution sources (regardless of partitioned or not).
```

<a id="sym-562220"></a>

## FPCGTrackingManager::GetAllIntersectingExecutionSources

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 167 · prototype

```
TArray<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllIntersectingExecutionSources(const FBoxCenterAndExtent & InBounds) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571542)

Комментарий исходника

```
Gather all the execution sources within some bounds.
```

<a id="sym-562221"></a>

## FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 170 · prototype

```
void FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor(UPCGComponent * InComponent,bool bInChangeGraphInstances=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571550)

Комментарий исходника

```
Update the current mapping between a PCG component and its PCG Partition actors
```

<a id="sym-562222"></a>

## FPCGTrackingManager::GetPCGComponentPartitionActorMappings

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 173 · prototype

```
TSet<TObjectPtr<APCGPartitionActor>> FPCGTrackingManager::GetPCGComponentPartitionActorMappings(UPCGComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571554)

Комментарий исходника

```
Returns the current mapping between a PCG component and its PCG Partition actors
```

<a id="sym-562223"></a>

## FPCGTrackingManager::DeleteMappingPCGComponentPartitionActor

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 176 · prototype

```
void FPCGTrackingManager::DeleteMappingPCGComponentPartitionActor(UPCGComponent * InComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571555)

Комментарий исходника

```
Delete the current mapping between a PCG component and its PCG Partition actors
```

<a id="sym-562224"></a>

## FPCGTrackingManager::IsExecutionSourceRegistered

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 179 · prototype

```
bool FPCGTrackingManager::IsExecutionSourceRegistered(const IPCGGraphExecutionSource * InExecutionSource) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571557)

Комментарий исходника

```
Returns true if an executon source is registered
```

<a id="sym-562225"></a>

## FPCGTrackingManager::AnyRuntimeGenExecutionSourcesExist

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 182 · prototype

```
bool FPCGTrackingManager::AnyRuntimeGenExecutionSourcesExist() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571558)

Комментарий исходника

```
Return true if there are any Original or Non-Partitioned execution sources set to GenerateAtRuntime.
```

<a id="sym-562226"></a>

## FPCGTrackingManager::OnPackageReloaded

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 185 · prototype

```
void FPCGTrackingManager::OnPackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571580)

<a id="sym-562227"></a>

## FPCGTrackingManager::OnActorDescInstanceAdded

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 186 · prototype

```
void FPCGTrackingManager::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571583)

<a id="sym-562228"></a>

## FPCGTrackingManager::OnActorDescInstanceRemoved

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 187 · prototype

```
void FPCGTrackingManager::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-0572.md#sym-571584)

<a id="sym-562229"></a>

## FPCGTrackingManager::OnObjectPropertyChanged

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 188 · prototype

```
void FPCGTrackingManager::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571588)

<a id="sym-562230"></a>

## FPCGTrackingManager::OnPCGGraphStartsGenerating

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 189 · prototype

```
void FPCGTrackingManager::OnPCGGraphStartsGenerating(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571600)

<a id="sym-562231"></a>

## FPCGTrackingManager::OnPCGGraphGeneratedOrCleaned

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 190 · prototype

```
void FPCGTrackingManager::OnPCGGraphGeneratedOrCleaned(IPCGGraphExecutionSource * InExecutionSource,TOptional<FBox> OptionalExecutionBounds={})
```

[Разбор связанной реализации](symbols-0572.md#sym-571603)

<a id="sym-562232"></a>

## FPCGTrackingManager::OnPCGGraphCancelled

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 191 · prototype

```
void FPCGTrackingManager::OnPCGGraphCancelled(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571602)

<a id="sym-562233"></a>

## FPCGTrackingManager::RemapTracking

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 194 · prototype

```
void FPCGTrackingManager::RemapTracking(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571568)

Комментарий исходника

```
Remap the tracking in case of blueprints.
```

<a id="sym-562234"></a>

## FPCGTrackingManager::UnregisterTracking

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 197 · prototype

```
bool FPCGTrackingManager::UnregisterTracking(const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571572)

Комментарий исходника

```
Unregister tracking when a execution source is removed
```

<a id="sym-562235"></a>

## FPCGTrackingManager::UnregisterTracking

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 200 · prototype

```
bool FPCGTrackingManager::UnregisterTracking(const IPCGGraphExecutionSource * InExecutionSource,const TSet<FPCGSelectionKey> * OptionalKeysToUntrack)
```

[Разбор связанной реализации](symbols-0572.md#sym-571569)

Комментарий исходника

```
Unregister tracking when a execution source is removed or keys are unregistered
```

<a id="sym-562236"></a>

## FPCGTrackingManager::OnObjectChanged

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 202 · prototype

```
void FPCGTrackingManager::OnObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571589)

<a id="sym-562237"></a>

## FPCGTrackingManager::BuildPartitionActorRecords

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 205 · prototype

```
void FPCGTrackingManager::BuildPartitionActorRecords()
```

[Разбор связанной реализации](symbols-0572.md#sym-571587)

Комментарий исходника

```
Build initial records for existing partition actors
```

<a id="sym-562238"></a>

## FPCGTrackingManager::SetChainedDispatchToLocalComponents

Plugins/PCG/Source/PCG/Internal/PCGTrackingManager.h, строка 208 · function

```
void FPCGTrackingManager::SetChainedDispatchToLocalComponents(bool bInChainedDispatch)
```

Выполняет присваивание bChainedDispatchToLocalComponents из bInChainedDispatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в bChainedDispatchToLocalComponents значение bInChainedDispatch
```

<a id="sym-562239"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::FDetectionInputs

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 19 · function

```
PCGRuntimeGenChangeDetection::FDetectionInputs::FDetectionInputs(const IPCGGraphExecutionSource * InOriginalExecutionSource,const IPCGGenSourceBase * InGenSource,const FPCGRuntimeGenerationRadii & InGenerationRadii,float InRadiusMultiplier,bool bInUseGenSourceDirection,uint32 InMinGridSize)
```

AST · строки 19–21

```
20 Инициализирует — : FDetectionInputsBase(Cast<UObject>(InOriginalExecutionSource), InGenSource, InGenerationRadii, InRadiusMultiplier, bInUseGenSourceDirection, InMinGridSize)
21 Пустое тело функции.
```

<a id="sym-562240"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::GetOriginalExecutionSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 23 · function

```
const IPCGGraphExecutionSource * PCGRuntimeGenChangeDetection::FDetectionInputs::GetOriginalExecutionSource() const
```

AST · строки 23–23

```
23 Возвращает Cast<IPCGGraphExecutionSource>(Get<0>().ResolveObjectPtr())
```

<a id="sym-562241"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::GetGenSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 24 · function

```
const IPCGGenSourceBase * PCGRuntimeGenChangeDetection::FDetectionInputs::GetGenSource() const
```

AST · строки 24–24

```
24 Возвращает Get<1>()
```

<a id="sym-562242"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::GetGenerationRadii

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 25 · function

```
const FPCGRuntimeGenerationRadii & PCGRuntimeGenChangeDetection::FDetectionInputs::GetGenerationRadii() const
```

Границы Ctags · строки 25–25

```
25 Возвращает Get<2>()
```

<a id="sym-562243"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::GetGenerationRadiusMultiplier

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 26 · function

```
float PCGRuntimeGenChangeDetection::FDetectionInputs::GetGenerationRadiusMultiplier() const
```

AST · строки 26–26

```
26 Возвращает Get<3>()
```

<a id="sym-562244"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::UseGenSourceDirection

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 27 · function

```
bool PCGRuntimeGenChangeDetection::FDetectionInputs::UseGenSourceDirection() const
```

AST · строки 27–27

```
27 Возвращает Get<4>()
```

<a id="sym-562245"></a>

## PCGRuntimeGenChangeDetection::FDetectionInputs::GetMinGridSize

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 28 · function

```
uint32 PCGRuntimeGenChangeDetection::FDetectionInputs::GetMinGridSize() const
```

AST · строки 28–28

```
28 Возвращает Get<5>()
```

<a id="sym-562246"></a>

## PCGRuntimeGenChangeDetection::FDetector::FCachedState::UpdateFromInputs

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 37 · prototype

```
void PCGRuntimeGenChangeDetection::FDetector::FCachedState::UpdateFromInputs(const FDetectionInputs & InInputs)
```

[Разбор связанной реализации](symbols-0572.md#sym-571678)

<a id="sym-562247"></a>

## PCGRuntimeGenChangeDetection::FDetector::FCachedState::ShouldScanCells

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 39 · prototype

```
bool PCGRuntimeGenChangeDetection::FDetector::FCachedState::ShouldScanCells(const FDetectionInputs & InInputs) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571679)

<a id="sym-562248"></a>

## PCGRuntimeGenChangeDetection::FDetector::PreTick

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 46 · prototype

```
void PCGRuntimeGenChangeDetection::FDetector::PreTick()
```

[Разбор связанной реализации](symbols-0572.md#sym-571680)

<a id="sym-562249"></a>

## PCGRuntimeGenChangeDetection::FDetector::PostTick

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 47 · prototype

```
void PCGRuntimeGenChangeDetection::FDetector::PostTick()
```

[Разбор связанной реализации](symbols-0572.md#sym-571681)

<a id="sym-562250"></a>

## PCGRuntimeGenChangeDetection::FDetector::IsCellScanRequired

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 50 · prototype

```
bool PCGRuntimeGenChangeDetection::FDetector::IsCellScanRequired(const FDetectionInputs & InInputs)
```

[Разбор связанной реализации](symbols-0572.md#sym-571682)

Комментарий исходника

```
Compare current state against cached state to determine if a rescan of cells is required.
```

<a id="sym-562251"></a>

## PCGRuntimeGenChangeDetection::FDetector::OnCellsScanned

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 53 · prototype

```
void PCGRuntimeGenChangeDetection::FDetector::OnCellsScanned(const FDetectionInputs & InInputs)
```

[Разбор связанной реализации](symbols-0572.md#sym-571683)

Комментарий исходника

```
Called after all cells have been scanned to update the cached state.
```

<a id="sym-562252"></a>

## PCGRuntimeGenChangeDetection::FDetector::FlushCachedState

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenChangeDetection.h, строка 56 · prototype

```
void PCGRuntimeGenChangeDetection::FDetector::FlushCachedState(const IPCGGraphExecutionSource * InOptionalOriginalExecutionSource=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571684)

Комментарий исходника

```
Flush any recorded state, resulting in a rescan of the component on next tick. If nullptr provided all components will rescan.
```

<a id="sym-562253"></a>

## UPCGRuntimeGenExecutionSource::AddReferencedObjects

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 24 · prototype

```
void UPCGRuntimeGenExecutionSource::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571685)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-562254"></a>

## UPCGRuntimeGenExecutionSource::GetExecutionState

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 28 · function

```
IPCGGraphExecutionState & UPCGRuntimeGenExecutionSource::GetExecutionState()
```

Границы Ctags · строки 28–28

```
28 Возвращает ExecutionState
```

<a id="sym-562255"></a>

## UPCGRuntimeGenExecutionSource::GetExecutionState

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 29 · function

```
const IPCGGraphExecutionState & UPCGRuntimeGenExecutionSource::GetExecutionState() const
```

Границы Ctags · строки 29–29

```
29 Возвращает ExecutionState
```

<a id="sym-562256"></a>

## UPCGRuntimeGenExecutionSource::UPCGRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 32 · prototype

```
UPCGRuntimeGenExecutionSource::UPCGRuntimeGenExecutionSource(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571686)

<a id="sym-562257"></a>

## UPCGRuntimeGenExecutionSource::Register

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 34 · prototype

```
void UPCGRuntimeGenExecutionSource::Register(IPCGGraphExecutionSource * InOwningSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571687)

<a id="sym-562258"></a>

## UPCGRuntimeGenExecutionSource::Unregister

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 35 · prototype

```
void UPCGRuntimeGenExecutionSource::Unregister()
```

[Разбор связанной реализации](symbols-0572.md#sym-571688)

<a id="sym-562259"></a>

## UPCGRuntimeGenExecutionSource::SetOwningSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 36 · prototype

```
void UPCGRuntimeGenExecutionSource::SetOwningSource(IPCGGraphExecutionSource * InOwningSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571689)

<a id="sym-562260"></a>

## UPCGRuntimeGenExecutionSource::GetSelfData

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 39 · prototype

```
UPCGData * UPCGRuntimeGenExecutionSource::GetSelfData() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571690)

Комментарий исходника

```
Begin mirror of FPCGRuntimeGenExecutionState
```

<a id="sym-562261"></a>

## UPCGRuntimeGenExecutionSource::GetSeed

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 40 · prototype

```
int32 UPCGRuntimeGenExecutionSource::GetSeed() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571691)

<a id="sym-562262"></a>

## UPCGRuntimeGenExecutionSource::GetDebugName

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 41 · prototype

```
FString UPCGRuntimeGenExecutionSource::GetDebugName() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571692)

<a id="sym-562263"></a>

## UPCGRuntimeGenExecutionSource::GetWorld

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 42 · prototype

```
UWorld * UPCGRuntimeGenExecutionSource::GetWorld() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571693)

<a id="sym-562264"></a>

## UPCGRuntimeGenExecutionSource::GetTarget

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 43 · prototype

```
UObject * UPCGRuntimeGenExecutionSource::GetTarget() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571694)

<a id="sym-562265"></a>

## UPCGRuntimeGenExecutionSource::IsActive

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 44 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsActive() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571695)

<a id="sym-562266"></a>

## UPCGRuntimeGenExecutionSource::HasAuthority

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 45 · prototype

```
bool UPCGRuntimeGenExecutionSource::HasAuthority() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571696)

<a id="sym-562267"></a>

## UPCGRuntimeGenExecutionSource::GetTransform

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 46 · prototype

```
FTransform UPCGRuntimeGenExecutionSource::GetTransform() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571697)

<a id="sym-562268"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalTransform

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 47 · prototype

```
FTransform UPCGRuntimeGenExecutionSource::GetOriginalTransform() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571698)

<a id="sym-562269"></a>

## UPCGRuntimeGenExecutionSource::GetBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 48 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571700)

<a id="sym-562270"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 49 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571703)

<a id="sym-562271"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 50 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571706)

<a id="sym-562272"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 51 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571709)

<a id="sym-562273"></a>

## UPCGRuntimeGenExecutionSource::GetGraph

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 52 · prototype

```
UPCGGraph * UPCGRuntimeGenExecutionSource::GetGraph() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571711)

<a id="sym-562274"></a>

## UPCGRuntimeGenExecutionSource::GetGraphInstance

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 53 · prototype

```
UPCGGraphInstance * UPCGRuntimeGenExecutionSource::GetGraphInstance() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571712)

<a id="sym-562275"></a>

## UPCGRuntimeGenExecutionSource::Cancel

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 54 · prototype

```
void UPCGRuntimeGenExecutionSource::Cancel()
```

[Разбор связанной реализации](symbols-0572.md#sym-571713)

<a id="sym-562276"></a>

## UPCGRuntimeGenExecutionSource::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 55 · prototype

```
void UPCGRuntimeGenExecutionSource::OnGraphExecutionAborted(bool bQuiet=false,bool bCleanupUnusedResources=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571714)

<a id="sym-562277"></a>

## UPCGRuntimeGenExecutionSource::IsGenerating

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 56 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsGenerating() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571715)

<a id="sym-562278"></a>

## UPCGRuntimeGenExecutionSource::IsGenerated

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 57 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsGenerated() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571716)

<a id="sym-562279"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationTaskId

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 58 · prototype

```
FPCGTaskId UPCGRuntimeGenExecutionSource::GetGenerationTaskId() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571717)

<a id="sym-562280"></a>

## UPCGRuntimeGenExecutionSource::Generate

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 59 · prototype

```
FPCGTaskId UPCGRuntimeGenExecutionSource::Generate(const IPCGGraphExecutionState::FGenerateParams & InGenerateParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571718)

<a id="sym-562281"></a>

## UPCGRuntimeGenExecutionSource::Cleanup

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 60 · prototype

```
FPCGTaskId UPCGRuntimeGenExecutionSource::Cleanup(const IPCGGraphExecutionState::FCleanupParams & InCleanupParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571720)

<a id="sym-562282"></a>

## UPCGRuntimeGenExecutionSource::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 61 · prototype

```
void UPCGRuntimeGenExecutionSource::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData)
```

[Разбор связанной реализации](symbols-0572.md#sym-571721)

<a id="sym-562283"></a>

## UPCGRuntimeGenExecutionSource::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 62 · prototype

```
const FPCGDataCollection * UPCGRuntimeGenExecutionSource::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571723)

<a id="sym-562284"></a>

## UPCGRuntimeGenExecutionSource::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 63 · prototype

```
FPCGManagedResourceContainer * UPCGRuntimeGenExecutionSource::GetManagedResourceContainer()
```

[Разбор связанной реализации](symbols-0572.md#sym-571724)

<a id="sym-562285"></a>

## UPCGRuntimeGenExecutionSource::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 64 · prototype

```
FTransactionallySafeCriticalSection * UPCGRuntimeGenExecutionSource::GetManagedResourceContainerLock()
```

[Разбор связанной реализации](symbols-0572.md#sym-571725)

<a id="sym-562286"></a>

## UPCGRuntimeGenExecutionSource::ExecutePreGraph

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 65 · prototype

```
void UPCGRuntimeGenExecutionSource::ExecutePreGraph(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571726)

<a id="sym-562287"></a>

## UPCGRuntimeGenExecutionSource::GetExtraCapture

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 68 · prototype

```
const PCGUtils::FExtraCapture & UPCGRuntimeGenExecutionSource::GetExtraCapture() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571727)

<a id="sym-562288"></a>

## UPCGRuntimeGenExecutionSource::GetExtraCapture

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 69 · prototype

```
PCGUtils::FExtraCapture & UPCGRuntimeGenExecutionSource::GetExtraCapture()
```

[Разбор связанной реализации](symbols-0572.md#sym-571728)

<a id="sym-562289"></a>

## UPCGRuntimeGenExecutionSource::GetInspection

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 70 · prototype

```
const FPCGGraphExecutionInspection & UPCGRuntimeGenExecutionSource::GetInspection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571729)

<a id="sym-562290"></a>

## UPCGRuntimeGenExecutionSource::GetInspection

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 71 · prototype

```
FPCGGraphExecutionInspection & UPCGRuntimeGenExecutionSource::GetInspection()
```

[Разбор связанной реализации](symbols-0572.md#sym-571730)

<a id="sym-562291"></a>

## UPCGRuntimeGenExecutionSource::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 75 · prototype

```
FPCGDynamicTrackingPriority UPCGRuntimeGenExecutionSource::GetDynamicTrackingPriority() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571731)

<a id="sym-562292"></a>

## UPCGRuntimeGenExecutionSource::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 76 · prototype

```
void UPCGRuntimeGenExecutionSource::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

[Разбор связанной реализации](symbols-0572.md#sym-571732)

<a id="sym-562293"></a>

## UPCGRuntimeGenExecutionSource::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 77 · prototype

```
void UPCGRuntimeGenExecutionSource::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

[Разбор связанной реализации](symbols-0572.md#sym-571733)

<a id="sym-562294"></a>

## UPCGRuntimeGenExecutionSource::GatherTrackingKeys

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 78 · prototype

```
TArray<FPCGSelectionKey> UPCGRuntimeGenExecutionSource::GatherTrackingKeys() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571734)

<a id="sym-562295"></a>

## UPCGRuntimeGenExecutionSource::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 79 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571735)

<a id="sym-562296"></a>

## UPCGRuntimeGenExecutionSource::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 80 · prototype

```
void UPCGRuntimeGenExecutionSource::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571736)

<a id="sym-562297"></a>

## UPCGRuntimeGenExecutionSource::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 81 · prototype

```
void UPCGRuntimeGenExecutionSource::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

[Разбор связанной реализации](symbols-0572.md#sym-571737)

<a id="sym-562298"></a>

## UPCGRuntimeGenExecutionSource::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 82 · prototype

```
void UPCGRuntimeGenExecutionSource::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

[Разбор связанной реализации](symbols-0572.md#sym-571738)

<a id="sym-562299"></a>

## UPCGRuntimeGenExecutionSource::IsRefreshInProgress

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 83 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsRefreshInProgress() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571739)

<a id="sym-562300"></a>

## UPCGRuntimeGenExecutionSource::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 84 · prototype

```
bool UPCGRuntimeGenExecutionSource::WasGeneratedThisSession() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571740)

<a id="sym-562301"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 87 · prototype

```
IPCGGraphExecutionSource * UPCGRuntimeGenExecutionSource::GetOriginalSource() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571741)

<a id="sym-562302"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 88 · prototype

```
IPCGGraphExecutionSource * UPCGRuntimeGenExecutionSource::GetLocalSource(const FPCGGridDescriptor & InGridDescriptor,const FIntVector & InGridCoords) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571742)

<a id="sym-562303"></a>

## UPCGRuntimeGenExecutionSource::IsPartitioned

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 89 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsPartitioned() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571743)

<a id="sym-562304"></a>

## UPCGRuntimeGenExecutionSource::IsLocalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 90 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsLocalSource() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571744)

<a id="sym-562305"></a>

## UPCGRuntimeGenExecutionSource::Use2DGrid

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 91 · prototype

```
bool UPCGRuntimeGenExecutionSource::Use2DGrid() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571745)

<a id="sym-562306"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationGridSize

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 92 · prototype

```
uint32 UPCGRuntimeGenExecutionSource::GetGenerationGridSize() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571746)

<a id="sym-562307"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 93 · prototype

```
FIntVector UPCGRuntimeGenExecutionSource::GetGenerationGridCoords() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571747)

<a id="sym-562308"></a>

## UPCGRuntimeGenExecutionSource::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 94 · prototype

```
bool UPCGRuntimeGenExecutionSource::IsManagedByRuntimeGenSystem() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571748)

<a id="sym-562309"></a>

## UPCGRuntimeGenExecutionSource::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 95 · prototype

```
const UPCGSchedulingPolicyBase * UPCGRuntimeGenExecutionSource::GetRuntimeGenSchedulingPolicy() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571749)

<a id="sym-562310"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationRadii

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 96 · prototype

```
const FPCGRuntimeGenerationRadii & UPCGRuntimeGenExecutionSource::GetGenerationRadii() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571750)

<a id="sym-562311"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 97 · prototype

```
double UPCGRuntimeGenExecutionSource::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571751)

<a id="sym-562312"></a>

## UPCGRuntimeGenExecutionSource::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 98 · prototype

```
double UPCGRuntimeGenExecutionSource::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571752)

<a id="sym-562313"></a>

## UPCGRuntimeGenExecutionSource::CreateLocalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 102 · prototype

```
UPCGRuntimeGenExecutionSource * UPCGRuntimeGenExecutionSource::CreateLocalSource(uint32 InGridSize,const FIntVector & InGridCoords)
```

[Разбор связанной реализации](symbols-0572.md#sym-571753)

Комментарий исходника

```
Creates a local execution source that is automatically setup and registered with this original execution source. Nullptr if this is not a partitioned original source.
```

<a id="sym-562314"></a>

## UPCGRuntimeGenExecutionSource::DestroyLocalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 105 · prototype

```
void UPCGRuntimeGenExecutionSource::DestroyLocalSource(UPCGRuntimeGenExecutionSource * InLocalSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571754)

Комментарий исходника

```
Removes a local source from the tracking set allowing it to be garbage collected.
```

<a id="sym-562315"></a>

## UPCGRuntimeGenExecutionSource::GetOwningSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 108 · prototype

```
IPCGGraphExecutionSource * UPCGRuntimeGenExecutionSource::GetOwningSource()
```

[Разбор связанной реализации](symbols-0572.md#sym-571755)

Комментарий исходника

```
The owning execution source drives the properties for the RuntimeGen execution source.
```

<a id="sym-562316"></a>

## UPCGRuntimeGenExecutionSource::ClearPerPinGeneratedOutput

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 112 · prototype

```
void UPCGRuntimeGenExecutionSource::ClearPerPinGeneratedOutput()
```

[Разбор связанной реализации](symbols-0572.md#sym-571756)

Комментарий исходника

```
Clear any data stored for any pins.
```

<a id="sym-562317"></a>

## UPCGRuntimeGenExecutionSource::CreateSelfData

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 114 · prototype

```
void UPCGRuntimeGenExecutionSource::CreateSelfData()
```

[Разбор связанной реализации](symbols-0572.md#sym-571757)

<a id="sym-562318"></a>

## UPCGRuntimeGenExecutionSource::GetBoundsInternal

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 115 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetBoundsInternal() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571699)

<a id="sym-562319"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalBoundsInternal

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 116 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalBoundsInternal() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571702)

<a id="sym-562320"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSpaceBoundsInternal

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 117 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetLocalSpaceBoundsInternal() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571705)

<a id="sym-562321"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBoundsInternal

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 118 · prototype

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBoundsInternal() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571708)

<a id="sym-562322"></a>

## UPCGRuntimeGenExecutionSource::UpdateTrackingCache

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionSource.h, строка 121 · prototype

```
bool UPCGRuntimeGenExecutionSource::UpdateTrackingCache(TArray<FPCGSelectionKey> * InOptionalChangedKeys=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571758)

<a id="sym-562323"></a>

## FPCGRuntimeGenExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 13 · prototype

```
UPCGData * FPCGRuntimeGenExecutionState::GetSelfData() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571759)

<a id="sym-562324"></a>

## FPCGRuntimeGenExecutionState::GetSeed

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 14 · prototype

```
int32 FPCGRuntimeGenExecutionState::GetSeed() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571760)

<a id="sym-562325"></a>

## FPCGRuntimeGenExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 15 · prototype

```
FString FPCGRuntimeGenExecutionState::GetDebugName() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571761)

<a id="sym-562326"></a>

## FPCGRuntimeGenExecutionState::GetWorld

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 16 · prototype

```
UWorld * FPCGRuntimeGenExecutionState::GetWorld() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571762)

<a id="sym-562327"></a>

## FPCGRuntimeGenExecutionState::GetTarget

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 17 · prototype

```
UObject * FPCGRuntimeGenExecutionState::GetTarget() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571763)

<a id="sym-562328"></a>

## FPCGRuntimeGenExecutionState::IsActive

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 18 · prototype

```
bool FPCGRuntimeGenExecutionState::IsActive() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571764)

<a id="sym-562329"></a>

## FPCGRuntimeGenExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 19 · prototype

```
bool FPCGRuntimeGenExecutionState::HasAuthority() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571765)

<a id="sym-562330"></a>

## FPCGRuntimeGenExecutionState::GetTransform

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 20 · prototype

```
FTransform FPCGRuntimeGenExecutionState::GetTransform() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571766)

<a id="sym-562331"></a>

## FPCGRuntimeGenExecutionState::GetOriginalTransform

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 21 · prototype

```
FTransform FPCGRuntimeGenExecutionState::GetOriginalTransform() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571767)

<a id="sym-562332"></a>

## FPCGRuntimeGenExecutionState::GetBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 22 · prototype

```
FBox FPCGRuntimeGenExecutionState::GetBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571768)

<a id="sym-562333"></a>

## FPCGRuntimeGenExecutionState::GetOriginalBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 23 · prototype

```
FBox FPCGRuntimeGenExecutionState::GetOriginalBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571769)

<a id="sym-562334"></a>

## FPCGRuntimeGenExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 24 · prototype

```
FBox FPCGRuntimeGenExecutionState::GetLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571770)

<a id="sym-562335"></a>

## FPCGRuntimeGenExecutionState::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 25 · prototype

```
FBox FPCGRuntimeGenExecutionState::GetOriginalLocalSpaceBounds() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571771)

<a id="sym-562336"></a>

## FPCGRuntimeGenExecutionState::GetGraph

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 26 · prototype

```
UPCGGraph * FPCGRuntimeGenExecutionState::GetGraph() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571772)

<a id="sym-562337"></a>

## FPCGRuntimeGenExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 27 · prototype

```
UPCGGraphInstance * FPCGRuntimeGenExecutionState::GetGraphInstance() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571773)

<a id="sym-562338"></a>

## FPCGRuntimeGenExecutionState::Cancel

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 28 · prototype

```
void FPCGRuntimeGenExecutionState::Cancel()
```

[Разбор связанной реализации](symbols-0572.md#sym-571774)

<a id="sym-562339"></a>

## FPCGRuntimeGenExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 29 · prototype

```
void FPCGRuntimeGenExecutionState::OnGraphExecutionAborted(bool bQuiet=false,bool bCleanupUnusedResources=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571775)

<a id="sym-562340"></a>

## FPCGRuntimeGenExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 30 · prototype

```
bool FPCGRuntimeGenExecutionState::IsGenerating() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571776)

<a id="sym-562341"></a>

## FPCGRuntimeGenExecutionState::IsGenerated

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 31 · prototype

```
bool FPCGRuntimeGenExecutionState::IsGenerated() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571777)

<a id="sym-562342"></a>

## FPCGRuntimeGenExecutionState::GetGenerationTaskId

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 32 · prototype

```
FPCGTaskId FPCGRuntimeGenExecutionState::GetGenerationTaskId() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571778)

<a id="sym-562343"></a>

## FPCGRuntimeGenExecutionState::Generate

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 33 · prototype

```
FPCGTaskId FPCGRuntimeGenExecutionState::Generate(const FGenerateParams & InGenerateParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571779)

<a id="sym-562344"></a>

## FPCGRuntimeGenExecutionState::Cleanup

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 34 · prototype

```
FPCGTaskId FPCGRuntimeGenExecutionState::Cleanup(const FCleanupParams & InCleanupParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571780)

<a id="sym-562345"></a>

## FPCGRuntimeGenExecutionState::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 35 · prototype

```
void FPCGRuntimeGenExecutionState::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571781)

<a id="sym-562346"></a>

## FPCGRuntimeGenExecutionState::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 36 · prototype

```
const FPCGDataCollection * FPCGRuntimeGenExecutionState::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571782)

<a id="sym-562347"></a>

## FPCGRuntimeGenExecutionState::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 37 · prototype

```
FPCGManagedResourceContainer * FPCGRuntimeGenExecutionState::GetManagedResourceContainer()
```

[Разбор связанной реализации](symbols-0572.md#sym-571783)

<a id="sym-562348"></a>

## FPCGRuntimeGenExecutionState::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 38 · prototype

```
FTransactionallySafeCriticalSection * FPCGRuntimeGenExecutionState::GetManagedResourceContainerLock()
```

[Разбор связанной реализации](symbols-0572.md#sym-571784)

<a id="sym-562349"></a>

## FPCGRuntimeGenExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 39 · prototype

```
void FPCGRuntimeGenExecutionState::ExecutePreGraph(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571785)

<a id="sym-562350"></a>

## FPCGRuntimeGenExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 42 · prototype

```
const PCGUtils::FExtraCapture & FPCGRuntimeGenExecutionState::GetExtraCapture() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571786)

<a id="sym-562351"></a>

## FPCGRuntimeGenExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 43 · prototype

```
PCGUtils::FExtraCapture & FPCGRuntimeGenExecutionState::GetExtraCapture()
```

[Разбор связанной реализации](symbols-0572.md#sym-571787)

<a id="sym-562352"></a>

## FPCGRuntimeGenExecutionState::GetInspection

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 44 · prototype

```
const FPCGGraphExecutionInspection & FPCGRuntimeGenExecutionState::GetInspection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571788)

<a id="sym-562353"></a>

## FPCGRuntimeGenExecutionState::GetInspection

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 45 · prototype

```
FPCGGraphExecutionInspection & FPCGRuntimeGenExecutionState::GetInspection()
```

[Разбор связанной реализации](symbols-0572.md#sym-571789)

<a id="sym-562354"></a>

## FPCGRuntimeGenExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 49 · prototype

```
FPCGDynamicTrackingPriority FPCGRuntimeGenExecutionState::GetDynamicTrackingPriority() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571791)

<a id="sym-562355"></a>

## FPCGRuntimeGenExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 50 · prototype

```
void FPCGRuntimeGenExecutionState::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

[Разбор связанной реализации](symbols-0572.md#sym-571790)

<a id="sym-562356"></a>

## FPCGRuntimeGenExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 51 · prototype

```
void FPCGRuntimeGenExecutionState::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

[Разбор связанной реализации](symbols-0572.md#sym-571792)

<a id="sym-562357"></a>

## FPCGRuntimeGenExecutionState::GatherTrackingKeys

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 52 · prototype

```
TArray<FPCGSelectionKey> FPCGRuntimeGenExecutionState::GatherTrackingKeys() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571793)

<a id="sym-562358"></a>

## FPCGRuntimeGenExecutionState::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 53 · prototype

```
bool FPCGRuntimeGenExecutionState::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571794)

<a id="sym-562359"></a>

## FPCGRuntimeGenExecutionState::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 54 · prototype

```
void FPCGRuntimeGenExecutionState::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571795)

<a id="sym-562360"></a>

## FPCGRuntimeGenExecutionState::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 55 · prototype

```
void FPCGRuntimeGenExecutionState::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

[Разбор связанной реализации](symbols-0572.md#sym-571796)

<a id="sym-562361"></a>

## FPCGRuntimeGenExecutionState::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 56 · prototype

```
void FPCGRuntimeGenExecutionState::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

[Разбор связанной реализации](symbols-0572.md#sym-571797)

<a id="sym-562362"></a>

## FPCGRuntimeGenExecutionState::IsRefreshInProgress

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 57 · prototype

```
bool FPCGRuntimeGenExecutionState::IsRefreshInProgress() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571798)

<a id="sym-562363"></a>

## FPCGRuntimeGenExecutionState::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 58 · prototype

```
bool FPCGRuntimeGenExecutionState::WasGeneratedThisSession() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571799)

<a id="sym-562364"></a>

## FPCGRuntimeGenExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 61 · prototype

```
IPCGGraphExecutionSource * FPCGRuntimeGenExecutionState::GetOriginalSource() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571800)

<a id="sym-562365"></a>

## FPCGRuntimeGenExecutionState::GetLocalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 62 · prototype

```
IPCGGraphExecutionSource * FPCGRuntimeGenExecutionState::GetLocalSource(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571801)

<a id="sym-562366"></a>

## FPCGRuntimeGenExecutionState::IsPartitioned

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 63 · prototype

```
bool FPCGRuntimeGenExecutionState::IsPartitioned() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571802)

<a id="sym-562367"></a>

## FPCGRuntimeGenExecutionState::IsLocalSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 64 · prototype

```
bool FPCGRuntimeGenExecutionState::IsLocalSource() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571803)

<a id="sym-562368"></a>

## FPCGRuntimeGenExecutionState::Use2DGrid

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 65 · prototype

```
bool FPCGRuntimeGenExecutionState::Use2DGrid() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571804)

<a id="sym-562369"></a>

## FPCGRuntimeGenExecutionState::GetGenerationGridSize

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 66 · prototype

```
uint32 FPCGRuntimeGenExecutionState::GetGenerationGridSize() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571805)

<a id="sym-562370"></a>

## FPCGRuntimeGenExecutionState::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 67 · prototype

```
FIntVector FPCGRuntimeGenExecutionState::GetGenerationGridCoords() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571806)

<a id="sym-562371"></a>

## FPCGRuntimeGenExecutionState::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 68 · prototype

```
bool FPCGRuntimeGenExecutionState::IsManagedByRuntimeGenSystem() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571807)

<a id="sym-562372"></a>

## FPCGRuntimeGenExecutionState::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 69 · prototype

```
const UPCGSchedulingPolicyBase * FPCGRuntimeGenExecutionState::GetRuntimeGenSchedulingPolicy() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571808)

<a id="sym-562373"></a>

## FPCGRuntimeGenExecutionState::GetGenerationRadii

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 70 · prototype

```
const FPCGRuntimeGenerationRadii & FPCGRuntimeGenExecutionState::GetGenerationRadii() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571809)

<a id="sym-562374"></a>

## FPCGRuntimeGenExecutionState::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 71 · prototype

```
double FPCGRuntimeGenExecutionState::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571810)

<a id="sym-562375"></a>

## FPCGRuntimeGenExecutionState::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 72 · prototype

```
double FPCGRuntimeGenExecutionState::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571811)

<a id="sym-562376"></a>

## FPCGRuntimeGenExecutionState::SetSource

Plugins/PCG/Source/PCG/Internal/RuntimeGen/PCGRuntimeGenExecutionState.h, строка 75 · prototype

```
void FPCGRuntimeGenExecutionState::SetSource(UPCGRuntimeGenExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571812)

<a id="sym-562377"></a>

## PCGGraphExecutionLogging::LogEnabled

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 23 · prototype

```
bool PCGGraphExecutionLogging::LogEnabled()
```

[Разбор связанной реализации](symbols-0574.md#sym-573094)

<a id="sym-562378"></a>

## PCGGraphExecutionLogging::CullingLogEnabled

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 24 · prototype

```
bool PCGGraphExecutionLogging::CullingLogEnabled()
```

[Разбор связанной реализации](symbols-0574.md#sym-573095)

<a id="sym-562379"></a>

## PCGGraphExecutionLogging::LogGraphTask

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 26 · prototype

```
void PCGGraphExecutionLogging::LogGraphTask(FPCGTaskId TaskId,const FPCGGraphTask & Task,const TSet<FPCGTaskId> * SuccessorIds=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573096)

<a id="sym-562380"></a>

## PCGGraphExecutionLogging::LogGraphTasks

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 27 · prototype

```
void PCGGraphExecutionLogging::LogGraphTasks(const TMap<FPCGTaskId,FPCGGraphTask> & Tasks,const TMap<FPCGTaskId,TSet<FPCGTaskId>> * TaskSuccessors=nullptr)
```

[Разбор связанной реализации](symbols-0574.md#sym-573098)

<a id="sym-562381"></a>

## PCGGraphExecutionLogging::LogGraphTasks

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 28 · prototype

```
void PCGGraphExecutionLogging::LogGraphTasks(const TArray<FPCGGraphTask> & Tasks)
```

[Разбор связанной реализации](symbols-0574.md#sym-573099)

<a id="sym-562382"></a>

## PCGGraphExecutionLogging::LogGraphSchedule

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 30 · prototype

```
void PCGGraphExecutionLogging::LogGraphSchedule(const IPCGGraphExecutionSource * InExecutionSource,const UPCGGraph * InScheduledGraph)
```

[Разбор связанной реализации](symbols-0574.md#sym-573100)

<a id="sym-562383"></a>

## PCGGraphExecutionLogging::LogGraphScheduleDependency

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 31 · prototype

```
void PCGGraphExecutionLogging::LogGraphScheduleDependency(const IPCGGraphExecutionSource * InExecutionSource,const FPCGStack * InFromStack)
```

[Разбор связанной реализации](symbols-0574.md#sym-573101)

<a id="sym-562384"></a>

## PCGGraphExecutionLogging::LogGraphScheduleDependencyFailed

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 32 · prototype

```
void PCGGraphExecutionLogging::LogGraphScheduleDependencyFailed(const IPCGGraphExecutionSource * InExecutionSource,const FPCGStack * InFromStack)
```

[Разбор связанной реализации](symbols-0574.md#sym-573102)

<a id="sym-562385"></a>

## PCGGraphExecutionLogging::LogGraphPostSchedule

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 34 · prototype

```
void PCGGraphExecutionLogging::LogGraphPostSchedule(const TMap<FPCGTaskId,FPCGGraphTask> & Tasks,const TMap<FPCGTaskId,TSet<FPCGTaskId>> & TaskSuccessors)
```

[Разбор связанной реализации](symbols-0574.md#sym-573103)

<a id="sym-562386"></a>

## PCGGraphExecutionLogging::LogPostProcessGraph

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 35 · prototype

```
void PCGGraphExecutionLogging::LogPostProcessGraph(const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573104)

<a id="sym-562387"></a>

## PCGGraphExecutionLogging::LogExecutionSourceCancellation

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 37 · prototype

```
void PCGGraphExecutionLogging::LogExecutionSourceCancellation(const TSet<IPCGGraphExecutionSource * > & CancelledComponents)
```

[Разбор связанной реализации](symbols-0574.md#sym-573105)

<a id="sym-562388"></a>

## PCGGraphExecutionLogging::LogChangeOriginIgnoredForComponent

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 39 · prototype

```
void PCGGraphExecutionLogging::LogChangeOriginIgnoredForComponent(const UObject * InObject,const IPCGGraphExecutionSource * InExecutionSource,EPCGIgnoreChangeOriginReason InReason)
```

[Разбор связанной реализации](symbols-0574.md#sym-573106)

<a id="sym-562389"></a>

## PCGGraphExecutionLogging::LogGraphExecuteFrameFinished

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 41 · prototype

```
void PCGGraphExecutionLogging::LogGraphExecuteFrameFinished()
```

[Разбор связанной реализации](symbols-0574.md#sym-573107)

<a id="sym-562390"></a>

## PCGGraphExecutionLogging::LogTaskExecute

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 43 · prototype

```
void PCGGraphExecutionLogging::LogTaskExecute(const FPCGGraphTask & Task)
```

[Разбор связанной реализации](symbols-0574.md#sym-573109)

<a id="sym-562391"></a>

## PCGGraphExecutionLogging::LogTaskExecuteCachingDisabled

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 44 · prototype

```
void PCGGraphExecutionLogging::LogTaskExecuteCachingDisabled(const FPCGGraphTask & Task)
```

[Разбор связанной реализации](symbols-0574.md#sym-573110)

<a id="sym-562392"></a>

## PCGGraphExecutionLogging::LogTaskCullingBegin

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 46 · prototype

```
void PCGGraphExecutionLogging::LogTaskCullingBegin(FPCGTaskId CompletedTaskId,uint64 InactiveOutputPinBitmask,const TArray<FPCGPinId> & PinIdsToDeactivate)
```

[Разбор связанной реализации](symbols-0574.md#sym-573111)

<a id="sym-562393"></a>

## PCGGraphExecutionLogging::LogTaskCullingBeginLoop

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 47 · prototype

```
void PCGGraphExecutionLogging::LogTaskCullingBeginLoop(FPCGTaskId PinTaskId,uint64 PinIndex,const TArray<FPCGPinId> & PinIdsToDeactivate)
```

[Разбор связанной реализации](symbols-0574.md#sym-573112)

<a id="sym-562394"></a>

## PCGGraphExecutionLogging::LogTaskCullingUpdatedPinDeps

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 48 · prototype

```
void PCGGraphExecutionLogging::LogTaskCullingUpdatedPinDeps(FPCGTaskId TaskId,const FPCGPinDependencyExpression & PinDependency,bool bDependencyExpressionBecameFalse)
```

[Разбор связанной реализации](symbols-0574.md#sym-573113)

<a id="sym-562395"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteStore

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 50 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteStore(const FPCGContext * InContext,uint32 InGenerationGrid,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourcePath,int32 InDataItemCount)
```

[Разбор связанной реализации](symbols-0574.md#sym-573114)

<a id="sym-562396"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieve

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 51 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieve(const FPCGContext * InContext,uint32 InGenerationGrid,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourcePath)
```

[Разбор связанной реализации](symbols-0574.md#sym-573115)

<a id="sym-562397"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveSuccess

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 52 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveSuccess(const FPCGContext * InContext,const IPCGGraphExecutionSource * InExecutionSource,const FString & InResourcePath,int32 InDataItemCount)
```

[Разбор связанной реализации](symbols-0574.md#sym-573116)

<a id="sym-562398"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveScheduleGraph

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 53 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveScheduleGraph(const FPCGContext * InContext,const IPCGGraphExecutionSource * InScheduledSource,const FString & InResourcePath)
```

[Разбор связанной реализации](symbols-0574.md#sym-573117)

<a id="sym-562399"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWaitOnScheduledGraph

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 54 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWaitOnScheduledGraph(const FPCGContext * InContext,const IPCGGraphExecutionSource * InWaitOnSource,const FString & InResourcePath)
```

[Разбор связанной реализации](symbols-0574.md#sym-573118)

<a id="sym-562400"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWakeUp

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 55 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWakeUp(const FPCGContext * InContext,const IPCGGraphExecutionSource * InWokenBySource)
```

[Разбор связанной реализации](symbols-0574.md#sym-573119)

<a id="sym-562401"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoLocalSource

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 56 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoLocalSource(const FPCGContext * InContext,const FString & InResourcePath)
```

[Разбор связанной реализации](symbols-0574.md#sym-573120)

<a id="sym-562402"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoData

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 57 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoData(const FPCGContext * InContext,const IPCGGraphExecutionSource * InExecutionSource,const FString & InResourcePath)
```

[Разбор связанной реализации](symbols-0574.md#sym-573121)

<a id="sym-562403"></a>

## PCGGraphExecutionLogging::LogGridLinkageTaskStoreNullDataOnCulled

Plugins/PCG/Source/PCG/Internal/Utils/PCGGraphExecutionLogging.h, строка 58 · prototype

```
void PCGGraphExecutionLogging::LogGridLinkageTaskStoreNullDataOnCulled(const IPCGGraphExecutionSource * InExecutionSource,uint32 InGenerationGrid,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourcePath)
```

[Разбор связанной реализации](symbols-0574.md#sym-573122)

<a id="sym-562404"></a>

## IPCGAsyncLoadingContext::~IPCGAsyncLoadingContext

Plugins/PCG/Source/PCG/Private/Async/PCGAsyncLoadingContext.cpp, строка 9 · function

```
IPCGAsyncLoadingContext::~IPCGAsyncLoadingContext()
```

Передаёт управление CancelLoading без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–13

```
12 Вызывает CancelLoading()
```

<a id="sym-562405"></a>

## IPCGAsyncLoadingContext::CancelLoading

Plugins/PCG/Source/PCG/Private/Async/PCGAsyncLoadingContext.cpp, строка 15 · function

```
void IPCGAsyncLoadingContext::CancelLoading()
```

AST · строки 15–23

```
17 Если (LoadHandle.IsValid() && LoadHandle->IsActive())
19   Вызывает LoadHandle->CancelHandle()
22 Вызывает LoadHandle.Reset()
```

<a id="sym-562406"></a>

## IPCGAsyncLoadingContext::ResetLoadRequestIfDone

Plugins/PCG/Source/PCG/Private/Async/PCGAsyncLoadingContext.cpp, строка 25 · function

```
bool IPCGAsyncLoadingContext::ResetLoadRequestIfDone()
```

AST · строки 25–37

```
27 Если (bLoadRequested && LoadHandle.IsValid() && LoadHandle->HasLoadCompleted())
29   Вызывает LoadHandle.Reset()
30   Записывает в bLoadRequested значение false
31   Возвращает true
33 Иначе
35   Возвращает false
```

<a id="sym-562407"></a>

## IPCGAsyncLoadingContext::ResolveAlreadyLoadedObjects

Plugins/PCG/Source/PCG/Private/Async/PCGAsyncLoadingContext.cpp, строка 39 · function

```
void IPCGAsyncLoadingContext::ResolveAlreadyLoadedObjects(TArray<FSoftObjectPath> & ObjectsToLoad)
```

AST · строки 39–53

```
41 Цикл — for (int32 i = ObjectsToLoad.Num() - 1; i >= 0; --i)
43   Объявляет — UObject* ResolvedObject = ObjectsToLoad[i].ResolveObject();
44   Если (ResolvedObject || ObjectsToLoad[i].IsNull())
46     Вызывает ObjectsToLoad.RemoveAtSwap(i)
47     Если (ResolvedObject)
49       Вызывает AlreadyLoadedObjects.Emplace(ResolvedObject)
```

<a id="sym-562408"></a>

## IPCGAsyncLoadingContext::RequestResourceLoad

Plugins/PCG/Source/PCG/Private/Async/PCGAsyncLoadingContext.cpp, строка 55 · function

```
bool IPCGAsyncLoadingContext::RequestResourceLoad(FPCGContext * ThisContext,TArray<FSoftObjectPath> && ObjectsToLoad,bool bAsynchronous)
```

AST · строки 55–105

```
57 Если (!ObjectsToLoad.IsEmpty() && !bLoadRequested)
59   Вызывает ResolveAlreadyLoadedObjects(ObjectsToLoad)
62   Если (ObjectsToLoad.IsEmpty())
64     Записывает в bLoadRequested значение true
65     Возвращает true
68   Если (!bAsynchronous)
70     Записывает в LoadHandle значение UAssetManager::GetStreamableManager().RequestSyncLoad(std::move(ObjectsToLoad))
71     Записывает в bLoadRequested значение true
73     Возвращает true
75   Иначе
77     Записывает в ThisContext->bIsPaused значение true
79     Записывает в LoadHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad(std::move(ObjectsToLoad), [ContextHandle = ThisContext->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle); if (FPCGContext* Context = SharedContext.Get()) { Context->bIsPaused = false; } })
89     Записывает в bLoadRequested значение true
92     Если (!LoadHandle->IsActive())
94       Записывает в ThisContext->bIsPaused значение false
95       Возвращает true
97     Иначе
99       Возвращает false
104 Возвращает true
```

<a id="sym-562409"></a>

## IPCGAsyncLoadingContext::RequestResourceLoad::__anon3dc0c56b0102

Plugins/PCG/Source/PCG/Private/Async/PCGAsyncLoadingContext.cpp, строка 81 · function

```
IPCGAsyncLoadingContext::RequestResourceLoad::__anon3dc0c56b0102()
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [ContextHandle = ThisContext->GetOrCreateHandle()]
82 Объявляет — FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle);
83 Если (FPCGContext* Context = SharedContext.Get())
85   Записывает в Context->bIsPaused значение false
```

<a id="sym-562410"></a>

## UPCGBlueprintElement::ExecuteWithContext_Implementation

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 16 · function

```
void UPCGBlueprintElement::ExecuteWithContext_Implementation(FPCGContext & InContext,const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

Передаёт управление Execute с аргументами Input, Output. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Execute(Input, Output)
```

<a id="sym-562411"></a>

## UPCGBlueprintElement::PointLoop

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 21 · function

```
void UPCGBlueprintElement::PointLoop(FPCGContext & InContext,const UPCGPointData * InData,UPCGPointData * & OutData,UPCGPointData * OptionalOutData,bool bGameThread) const
```

AST · строки 21–60

```
23 Если (!InData)
25   Вызывает PCGE_LOG_C(Error, GraphAndLog, &InContext, LOCTEXT("InvalidInputDataPointLoop", "Invalid input data in PointLoop"))
26   Завершает вызов без значения
29 Если (bGameThread && !IsInGameThread())
31   Вызывает ThrowRequiresGameThreadException(&InContext, TEXT("PointLoop"))
32   Завершает вызов без значения
35 Если (OptionalOutData)
37   Записывает в OutData значение OptionalOutData
39 Иначе
41   Записывает в OutData значение FPCGContext::NewObject_AnyThread<UPCGPointData>(&InContext)
42   Вызывает OutData->InitializeFromData(InData)
45 Объявляет — const TArray<FPCGPoint>& InPoints = InData->GetPoints();
46 Объявляет — TArray<FPCGPoint>& OutPoints = OutData->GetMutablePoints();
48 Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
49 Объявляет — TGuardValue<int32> NumTaskOverride(CurrentContext->AsyncState.NumAvailableTasks, bGameThread ? 1 : CurrentContext->AsyncState.NumAvailableTasks);
51 Вызывает FPCGAsync::AsyncPointProcessing(&InContext, InPoints.Num(), OutPoints, [this, &InContext, InData, OutData, &InPoints](int32 Index, FPCGPoint& OutPoint) { if (Index % PCGBlueprintConstants::RunawayResetFrequency == 0) { GInitRunaway(); // Reset periodically the iteration count, because we know we're in a fixed size loop. } return PointLoopBody(InContext, InData, InPoints[Index], OutPoint, OutData->Metadata, Index); })
```

<a id="sym-562412"></a>

## UPCGBlueprintElement::PointLoop::__anon39a5d2510102

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 52 · function

```
UPCGBlueprintElement::PointLoop::__anon39a5d2510102(int32 Index, FPCGPoint& OutPoint)
```

Лямбда AST · строки 52–59

```
51 Захват лямбды — [this, &InContext, InData, OutData, &InPoints]
53 Если (Index % PCGBlueprintConstants::RunawayResetFrequency == 0)
55   Вызывает GInitRunaway()
58 Возвращает PointLoopBody(InContext, InData, InPoints[Index], OutPoint, OutData->Metadata, Index)
```

<a id="sym-562413"></a>

## UPCGBlueprintElement::VariableLoop

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 62 · function

```
void UPCGBlueprintElement::VariableLoop(FPCGContext & InContext,const UPCGPointData * InData,UPCGPointData * & OutData,UPCGPointData * OptionalOutData,bool bGameThread) const
```

AST · строки 62–101

```
64 Если (!InData)
66   Вызывает PCGE_LOG_C(Error, GraphAndLog, &InContext, LOCTEXT("InvalidInputDataVariableLoop", "Invalid input data in VariableLoop"))
67   Завершает вызов без значения
70 Если (bGameThread && !IsInGameThread())
72   Вызывает ThrowRequiresGameThreadException(&InContext, TEXT("VariableLoop"))
73   Завершает вызов без значения
76 Если (OptionalOutData)
78   Записывает в OutData значение OptionalOutData
80 Иначе
82   Записывает в OutData значение FPCGContext::NewObject_AnyThread<UPCGPointData>(&InContext)
83   Вызывает OutData->InitializeFromData(InData)
86 Объявляет — const TArray<FPCGPoint>& InPoints = InData->GetPoints();
87 Объявляет — TArray<FPCGPoint>& OutPoints = OutData->GetMutablePoints();
89 Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
90 Объявляет — TGuardValue<int32> NumTaskOverride(CurrentContext->AsyncState.NumAvailableTasks, bGameThread ? 1 : CurrentContext->AsyncState.NumAvailableTasks);
92 Вызывает FPCGAsync::AsyncMultiPointProcessing(&InContext, InPoints.Num(), OutPoints, [this, &InContext, InData, OutData, &InPoints](int32 Index) { if (Index % PCGBlueprintConstants::RunawayResetFrequency == 0) { GInitRunaway(); // Reset periodically the iteration count, because we know we're in a fixed size loop. } return VariableLoopBody(InContext, InData, InPoints[Index], OutData->Metadata, Index); })
```

<a id="sym-562414"></a>

## UPCGBlueprintElement::VariableLoop::__anon39a5d2510202

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 93 · function

```
UPCGBlueprintElement::VariableLoop::__anon39a5d2510202(int32 Index)
```

Лямбда AST · строки 93–100

```
92 Захват лямбды — [this, &InContext, InData, OutData, &InPoints]
94 Если (Index % PCGBlueprintConstants::RunawayResetFrequency == 0)
96   Вызывает GInitRunaway()
99 Возвращает VariableLoopBody(InContext, InData, InPoints[Index], OutData->Metadata, Index)
```

<a id="sym-562415"></a>

## UPCGBlueprintElement::NestedLoop

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 103 · function

```
void UPCGBlueprintElement::NestedLoop(FPCGContext & InContext,const UPCGPointData * InOuterData,const UPCGPointData * InInnerData,UPCGPointData * & OutData,UPCGPointData * OptionalOutData,bool bGameThread) const
```

AST · строки 103–146

```
105 Если (!InOuterData || !InInnerData)
107   Вызывает PCGE_LOG_C(Error, GraphAndLog, &InContext, LOCTEXT("InvalidInputDataNestedLoop", "Invalid input data in NestedLoop"))
108   Завершает вызов без значения
111 Если (bGameThread && !IsInGameThread())
113   Вызывает ThrowRequiresGameThreadException(&InContext, TEXT("NestedLoop"))
114   Завершает вызов без значения
117 Если (OptionalOutData)
119   Записывает в OutData значение OptionalOutData
121 Иначе
123   Записывает в OutData значение FPCGContext::NewObject_AnyThread<UPCGPointData>(&InContext)
124   Вызывает OutData->InitializeFromData(InOuterData)
125   Вызывает OutData->Metadata->AddAttributes(InInnerData->Metadata)
128 Объявляет — const TArray<FPCGPoint>& InOuterPoints = InOuterData->GetPoints();
129 Объявляет — const TArray<FPCGPoint>& InInnerPoints = InInnerData->GetPoints();
130 Объявляет — TArray<FPCGPoint>& OutPoints = OutData->GetMutablePoints();
132 Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
133 Объявляет — TGuardValue<int32> NumTaskOverride(CurrentContext->AsyncState.NumAvailableTasks, bGameThread ? 1 : CurrentContext->AsyncState.NumAvailableTasks);
135 Вызывает FPCGAsync::AsyncPointProcessing(&InContext, InOuterPoints.Num() * InInnerPoints.Num(), OutPoints, [this, &InContext, InOuterData, InInnerData, OutData, &InOuterPoints, &InInnerPoints](int32 Index, FPCGPoint& OutPoint) { if (Index % PCGBlueprintConstants::RunawayResetFrequency == 0) { GInitRunaway(); // Reset periodically the iteration count, because we know we're in a fixed size loop. } const int32 OuterIndex = Index / InInnerPoints.Num(); const int32 InnerIndex = Index % InInnerPoints.Num(); return NestedLoopBody(InContext, InOuterData, InInnerData, InOuterPoints[OuterIndex], InInnerPoints[InnerIndex], OutPoint, OutData->Metadata, OuterIndex, InnerIndex); })
```

<a id="sym-562416"></a>

## UPCGBlueprintElement::NestedLoop::__anon39a5d2510302

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 136 · function

```
UPCGBlueprintElement::NestedLoop::__anon39a5d2510302(int32 Index, FPCGPoint& OutPoint)
```

Лямбда AST · строки 136–145

```
135 Захват лямбды — [this, &InContext, InOuterData, InInnerData, OutData, &InOuterPoints, &InInnerPoints]
137 Если (Index % PCGBlueprintConstants::RunawayResetFrequency == 0)
139   Вызывает GInitRunaway()
142 Объявляет — const int32 OuterIndex = Index / InInnerPoints.Num();
143 Объявляет — const int32 InnerIndex = Index % InInnerPoints.Num();
144 Возвращает NestedLoopBody(InContext, InOuterData, InInnerData, InOuterPoints[OuterIndex], InInnerPoints[InnerIndex], OutPoint, OutData->Metadata, OuterIndex, InnerIndex)
```

<a id="sym-562417"></a>

## UPCGBlueprintElement::IterationLoop

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 148 · function

```
void UPCGBlueprintElement::IterationLoop(FPCGContext & InContext,int64 NumIterations,UPCGPointData * & OutData,const UPCGSpatialData * InA,const UPCGSpatialData * InB,UPCGPointData * OptionalOutData,bool bGameThread) const
```

AST · строки 148–191

```
150 Если (NumIterations < 0)
152   Вызывает PCGE_LOG_C(Error, GraphAndLog, &InContext, FText::Format(LOCTEXT("InvalidIterationCount", "Invalid number of iterations ({0})"), NumIterations))
153   Завершает вызов без значения
156 Если (bGameThread && !IsInGameThread())
158   Вызывает ThrowRequiresGameThreadException(&InContext, TEXT("IterationLoop"))
159   Завершает вызов без значения
162 Если (OptionalOutData)
164   Записывает в OutData значение OptionalOutData
166 Иначе
168   Объявляет — const UPCGSpatialData* Owner = (InA ? InA : InB);
169   Записывает в OutData значение FPCGContext::NewObject_AnyThread<UPCGPointData>(&InContext)
171   Если (Owner)
173     Вызывает OutData->InitializeFromData(Owner)
177 Объявляет — TArray<FPCGPoint>& OutPoints = OutData->GetMutablePoints();
179 Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
180 Объявляет — TGuardValue<int32> NumTaskOverride(CurrentContext->AsyncState.NumAvailableTasks, bGameThread ? 1 : CurrentContext->AsyncState.NumAvailableTasks);
182 Вызывает FPCGAsync::AsyncPointProcessing(&InContext, NumIterations, OutPoints, [this, &InContext, InA, InB, OutData](int32 Index, FPCGPoint& OutPoint) { if (Index % PCGBlueprintConstants::RunawayResetFrequency == 0) { GInitRunaway(); // Reset periodically the iteration count, because we know we're in a fixed size loop. } return IterationLoopBody(InContext, Index, InA, InB, OutPoint, OutData->Metadata); })
```

<a id="sym-562418"></a>

## UPCGBlueprintElement::IterationLoop::__anon39a5d2510402

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 183 · function

```
UPCGBlueprintElement::IterationLoop::__anon39a5d2510402(int32 Index, FPCGPoint& OutPoint)
```

Лямбда AST · строки 183–190

```
182 Захват лямбды — [this, &InContext, InA, InB, OutData]
184 Если (Index % PCGBlueprintConstants::RunawayResetFrequency == 0)
186   Вызывает GInitRunaway()
189 Возвращает IterationLoopBody(InContext, Index, InA, InB, OutPoint, OutData->Metadata)
```

<a id="sym-562419"></a>

## UPCGBlueprintElement::GetContext

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 193 · function

```
FPCGContext & UPCGBlueprintElement::GetContext() const
```

Границы Ctags · строки 193–197

```
195 Вызывает checkf(CurrentContext, TEXT("Execution context is not ready - do not call the GetContext method inside of non-execution methods"))
196 Возвращает *CurrentContext
```

<a id="sym-562420"></a>

## UPCGBlueprintElement::GetSeed

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 199 · function

```
int UPCGBlueprintElement::GetSeed(FPCGContext & InContext) const
```

Возвращает результат InContext.GetSeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает InContext.GetSeed()
```

<a id="sym-562421"></a>

## UPCGBlueprintElement::GetRandomStream

Plugins/PCG/Source/PCG/Private/Blueprint/PCGBlueprintDeprecatedElement.cpp, строка 204 · function

```
FRandomStream UPCGBlueprintElement::GetRandomStream(FPCGContext & InContext) const
```

AST · строки 204–207

```
206 Возвращает FRandomStream(GetSeed(InContext))
```

<a id="sym-562422"></a>

## APCGBuilderVolume::APCGBuilderVolume

Plugins/PCG/Source/PCG/Private/Builder/PCGBuilderVolume.cpp, строка 9 · function

```
APCGBuilderVolume::APCGBuilderVolume()
```

AST · строки 9–17

```
10 Инициализирует — : Super(FObjectInitializer::Get().DoNotCreateDefaultSubobject(TEXT("Sprite")))
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в bIsSpatiallyLoaded значение false
16 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-562423"></a>

## PCGChangeTracker::ShouldDiscardKey

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 22 · function

```
bool PCGChangeTracker::ShouldDiscardKey(const FPCGSelectionKey & InKey)
```

AST · строки 22–38

```
24 Если (InKey.Selection != EPCGActorSelection::ByPath)
26   Возвращает false
29 Если (InKey.ObjectPath.IsNull())
31   Возвращает true
34 Объявляет — const FNameBuilder PackageName(InKey.ObjectPath.GetLongPackageFName());
35 Возвращает FPackageName::IsInEngineTransientPackages(PackageName) || FPackageName::IsTempPackage(PackageName) || FPackageName::IsMemoryPackage(PackageName)
```

<a id="sym-562424"></a>

## FPCGChangeTracker::ResetCurrentExecution

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 41 · function

```
void FPCGChangeTracker::ResetCurrentExecution()
```

AST · строки 41–46

```
43 Объявляет — PCG::TScopeLock Lock(CurrentExecutionDynamicTrackingLock);
44 Вызывает CurrentExecutionDynamicTracking.Empty()
45 Вызывает CurrentExecutionDynamicTrackingSettings.Empty()
```

<a id="sym-562425"></a>

## FPCGChangeTracker::GatherTrackingKeys

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 48 · function

```
TArray<FPCGSelectionKey> FPCGChangeTracker::GatherTrackingKeys() const
```

AST · строки 48–63

```
50 Объявляет — TArray<FPCGSelectionKey> Keys;
51 Вызывает Keys.Reserve(StaticallyTrackedKeysToSettings.Num() + DynamicallyTrackedKeysToSettings.Num())
52 Перебор — for (const auto& It : StaticallyTrackedKeysToSettings)
54   Вызывает Keys.Add(It.Key)
57 Перебор — for (const auto& It : DynamicallyTrackedKeysToSettings)
59   Вызывает Keys.Add(It.Key)
62 Возвращает Keys
```

<a id="sym-562426"></a>

## FPCGChangeTracker::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 65 · function

```
bool FPCGChangeTracker::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

AST · строки 65–89

```
67 Объявляет — bool bIsTracked = false;
69 Объявляет — bool bStaticallyCulled = true;
70 Объявляет — bool bDynamicallyCulled = true;
72 Если (auto* It = StaticallyTrackedKeysToSettings.Find(Key))
74   Записывает в bIsTracked значение true
75   Записывает в bStaticallyCulled значение PCGSettings::IsKeyCulled(*It)
78 Если (auto* It = DynamicallyTrackedKeysToSettings.Find(Key))
80   Записывает в bIsTracked значение true
81   Записывает в bDynamicallyCulled значение PCGSettings::IsKeyCulled(*It)
86 Записывает в bOutIsCulled значение bIsTracked && bStaticallyCulled && bDynamicallyCulled
88 Возвращает bIsTracked
```

<a id="sym-562427"></a>

## FPCGChangeTracker::UpdateTrackingCache

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 91 · function

```
bool FPCGChangeTracker::UpdateTrackingCache(const UPCGGraph * InGraph,TArray<FPCGSelectionKey> * OptionalChangedKeys)
```

AST · строки 91–120

```
93 Объявляет — FPCGSelectionKeyToSettingsMap NewTrackedKeysToSettings;
95 Объявляет — const int32 PreviousKeyCount = StaticallyTrackedKeysToSettings.Num();
97 Объявляет — bool bHasChanged = false;
99 Если (InGraph)
101   Записывает в bHasChanged значение InGraph->UpdateTrackedSelectionKeys(StaticallyTrackedKeysToSettings, NewTrackedKeysToSettings, OptionalChangedKeys)
103 Иначе
106   Записывает в bHasChanged значение StaticallyTrackedKeysToSettings.Num() > 0
107   Если (OptionalChangedKeys)
109     Вызывает OptionalChangedKeys->Reserve(StaticallyTrackedKeysToSettings.Num())
110     Перебор — for (const TPair<FPCGSelectionKey, TArray<FPCGSettingsAndCulling>>& It : StaticallyTrackedKeysToSettings)
112       Вызывает OptionalChangedKeys->Add(It.Key)
117 Записывает в StaticallyTrackedKeysToSettings значение MoveTemp(NewTrackedKeysToSettings)
119 Возвращает bHasChanged
```

<a id="sym-562428"></a>

## FPCGChangeTracker::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 122 · function

```
void FPCGChangeTracker::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

AST · строки 122–139

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGChangeTracker::ForEachSettingTrackingKey)
126 Объявляет — auto FindAndApplyInMap = [&InKey, &InCallback](const FPCGSelectionKeyToSettingsMap& InMap) { if (const TArray<FPCGSettingsAndCulling>* StaticallyTrackedSettings = InMap.Find(InKey)) { for (const FPCGSettingsAndCulling& SettingsAndCulling : *StaticallyTrackedSettings) { InCallback(InKey, SettingsAndCulling); } } };
137 Вызывает FindAndApplyInMap(StaticallyTrackedKeysToSettings)
138 Вызывает FindAndApplyInMap(DynamicallyTrackedKeysToSettings)
```

<a id="sym-562429"></a>

## FPCGChangeTracker::ForEachSettingTrackingKey::__anone7462f770102

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 127 · function

```
FPCGChangeTracker::ForEachSettingTrackingKey::__anone7462f770102(const FPCGSelectionKeyToSettingsMap& InMap)
```

Лямбда AST · строки 127–135

```
126 Захват лямбды — [&InKey, &InCallback]
128 Если (const TArray<FPCGSettingsAndCulling>* StaticallyTrackedSettings = InMap.Find(InKey))
130   Перебор — for (const FPCGSettingsAndCulling& SettingsAndCulling : *StaticallyTrackedSettings)
132     Вызывает InCallback(InKey, SettingsAndCulling)
```

<a id="sym-562430"></a>

## FPCGChangeTracker::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 141 · function

```
void FPCGChangeTracker::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

AST · строки 141–160

```
143 Если (!InSettings)
145   Завершает вызов без значения
148 Объявляет — UE::TScopeLock Lock(CurrentExecutionDynamicTrackingLock);
149 Вызывает CurrentExecutionDynamicTrackingSettings.Add(InSettings)
151 Перебор — for (const TPair<FPCGSelectionKey, bool>& It : InDynamicKeysAndCulling)
153   Если (PCGChangeTracker::ShouldDiscardKey(It.Key))
155     Переходит к следующей итерации — continue;
158   Вызывает CurrentExecutionDynamicTracking.FindOrAdd(It.Key).Emplace(InSettings, It.Value)
```

<a id="sym-562431"></a>

## FPCGChangeTracker::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 162 · function

```
void FPCGChangeTracker::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

AST · строки 162–181

```
164 Если (InKeysToSettings.IsEmpty())
166   Завершает вызов без значения
169 Объявляет — UE::TScopeLock Lock(CurrentExecutionDynamicTrackingLock);
171 Перебор — for (const auto& It : InKeysToSettings)
174   Вызывает Algo::Transform(It.Value, CurrentExecutionDynamicTrackingSettings, [](const FPCGSettingsAndCulling& SettingsAndCulling) { return SettingsAndCulling.Key.Get(); })
176   Если (!PCGChangeTracker::ShouldDiscardKey(It.Key))
178     Вызывает CurrentExecutionDynamicTracking.Add(It.Key, It.Value)
```

<a id="sym-562432"></a>

## FPCGChangeTracker::RegisterDynamicTracking::__anone7462f770202

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 174 · function

```
FPCGChangeTracker::RegisterDynamicTracking::__anone7462f770202(const FPCGSettingsAndCulling& SettingsAndCulling)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает SettingsAndCulling.Key.Get()
```

<a id="sym-562433"></a>

## FPCGChangeTracker::UpdateDynamicTracking

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 183 · function

```
void FPCGChangeTracker::UpdateDynamicTracking(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 183–296

```
185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGChangeTracker::UpdateDynamicTracking)
186 Вызывает check(InExecutionSource)
188 Объявляет — UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(InExecutionSource->GetExecutionState().GetSubsystem());
189 Если (!Subsystem)
191   Завершает вызов без значения
194 Объявляет — IPCGGraphExecutionSource* OriginalSource = InExecutionSource->GetExecutionState().GetOriginalSource();
195 Если (!OriginalSource)
197   Завершает вызов без значения
200 Объявляет — const bool bIsLocal = InExecutionSource->GetExecutionState().IsLocalSource();
201 Объявляет — const bool bIsRuntime = InExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem();
203 Если (bIsRuntime && PCGChangeTracker::CVarDisableDynamicTrackingForRuntimeGen.GetValueOnAnyThread())
205   Завершает вызов без значения
211 Если (bIsLocal && !bIsRuntime)
213   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGChangeTracker::UpdateDynamicTracking::LocalComponent)
215   Вызывает OriginalSource->GetExecutionState().AddLocalSourceCurrentTrackingKeys(CurrentExecutionDynamicTracking, CurrentExecutionDynamicTrackingSettings)
217   Вызывает CurrentExecutionDynamicTracking.Empty()
218   Вызывает CurrentExecutionDynamicTrackingSettings.Empty()
220   Завершает вызов без значения
223 Объявляет — TArray<FPCGSelectionKey> ChangedKeys;
227 Объявляет — UE::TScopeLock Lock(CurrentExecutionDynamicTrackingLock);
232 Перебор — for (auto& It : CurrentExecutionDynamicTracking)
234   Если (TArray<FPCGSettingsAndCulling>* AllSettingsAndCulling = DynamicallyTrackedKeysToSettings.Find(It.Key))
236     Перебор — for (FPCGSettingsAndCulling& SettingsAndCulling : *AllSettingsAndCulling)
238       Если (SettingsAndCulling.Key.Get() && !CurrentExecutionDynamicTrackingSettings.Contains(SettingsAndCulling.Key.Get()))
240         Вызывает It.Value.AddUnique(std::move(SettingsAndCulling))
244   Иначе
246     Вызывает ChangedKeys.Add(It.Key)
254 Перебор — for (auto& It : DynamicallyTrackedKeysToSettings)
256   Если (!CurrentExecutionDynamicTracking.Contains(It.Key))
258     Объявляет — TArray<FPCGSettingsAndCulling>* AllSettingsAndCulling = nullptr;
260     Перебор — for (FPCGSettingsAndCulling& SettingsAndCulling : It.Value)
262       Если (SettingsAndCulling.Key.Get() && !CurrentExecutionDynamicTrackingSettings.Contains(SettingsAndCulling.Key.Get()))
264         Если (!AllSettingsAndCulling)
266           Записывает в AllSettingsAndCulling значение &CurrentExecutionDynamicTracking.Add(It.Key)
269         Вызывает check(AllSettingsAndCulling)
271         Вызывает AllSettingsAndCulling->Add(std::move(SettingsAndCulling))
275     Если (!AllSettingsAndCulling)
277       Вызывает ChangedKeys.Add(It.Key)
282 Записывает в DynamicallyTrackedKeysToSettings значение std::move(CurrentExecutionDynamicTracking)
283 Вызывает CurrentExecutionDynamicTracking.Empty()
284 Вызывает CurrentExecutionDynamicTrackingSettings.Empty()
287 Если (!ChangedKeys.IsEmpty())
289   Если (bIsLocal)
291     Вызывает OriginalSource->GetExecutionState().AddLocalSourceDynamicTrackingKeys(DynamicallyTrackedKeysToSettings)
294   Вызывает Subsystem->UpdateTracking(OriginalSource, &ChangedKeys)
```

<a id="sym-562434"></a>

## FPCGChangeTracker::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 298 · function

```
void FPCGChangeTracker::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & InLocalSourceDynamicTrackingKeys)
```

AST · строки 298–309

```
300 Объявляет — PCG::TScopeLock Lock(CurrentExecutionDynamicTrackingLock);
301 Перебор — for (const auto& It : InLocalSourceDynamicTrackingKeys)
303   Объявляет — TArray<FPCGSettingsAndCulling>& OriginalSettingsAndCulling = DynamicallyTrackedKeysToSettings.FindOrAdd(It.Key);
304   Перебор — for (FPCGSettingsAndCulling SettingsAndCulling : It.Value)
306     Вызывает OriginalSettingsAndCulling.AddUnique(std::move(SettingsAndCulling))
```

<a id="sym-562435"></a>

## FPCGChangeTracker::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 311 · function

```
void FPCGChangeTracker::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & InLocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & InLocalSourceCurrentExecutionTrackingSettings)
```

AST · строки 311–323

```
313 Объявляет — PCG::TScopeLock Lock(CurrentExecutionDynamicTrackingLock);
314 Перебор — for (const auto& It : InLocalSourceCurrentExecutionTrackingKeys)
316   Объявляет — TArray<FPCGSettingsAndCulling>& OriginalSettingsAndCulling = CurrentExecutionDynamicTracking.FindOrAdd(It.Key);
317   Перебор — for (FPCGSettingsAndCulling SettingsAndCulling : It.Value)
319     Вызывает OriginalSettingsAndCulling.AddUnique(std::move(SettingsAndCulling))
322 Вызывает CurrentExecutionDynamicTrackingSettings.Append(InLocalSourceCurrentExecutionTrackingSettings)
```

<a id="sym-562436"></a>

## FPCGChangeTracker::Serialize

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTracker.cpp, строка 325 · function

```
void FPCGChangeTracker::Serialize(FArchive & Ar)
```

AST · строки 325–331

```
327 Если (!Ar.IsCooking() && !Ar.IsLoadingFromCookedPackage())
329   Операция — Ar << DynamicallyTrackedKeysToSettings
```

<a id="sym-562437"></a>

## FPCGChangeTrackingRegistry::RegisterTrackerFactory

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 7 · function

```
void FPCGChangeTrackingRegistry::RegisterTrackerFactory(FName InName,FPCGCreateTrackerInstance InTrackerFactory)
```

AST · строки 7–11

```
9 Вызывает check(!TrackerFactories.Contains(InName))
10 Вызывает TrackerFactories.Add(InName, MoveTemp(InTrackerFactory))
```

<a id="sym-562438"></a>

## FPCGChangeTrackingRegistry::UnregisterTrackerFactory

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 13 · function

```
void FPCGChangeTrackingRegistry::UnregisterTrackerFactory(FName InName)
```

Передаёт управление TrackerFactories.Remove с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает TrackerFactories.Remove(InName)
```

<a id="sym-562439"></a>

## FPCGChangeTrackingRegistry::CreateChangeTrackers

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 18 · function

```
TArray<TUniquePtr<IPCGChangeTracker>> FPCGChangeTrackingRegistry::CreateChangeTrackers(FPCGTrackingManager * InManager) const
```

AST · строки 18–28

```
20 Объявляет — TArray<TUniquePtr<IPCGChangeTracker>> ChangeTrackers;
22 Перебор — for (const auto& KeyValuePair : TrackerFactories)
24   Вызывает ChangeTrackers.Add(KeyValuePair.Value.Execute(InManager))
27 Возвращает ChangeTrackers
```

<a id="sym-562440"></a>

## FPCGChangeTrackingRegistry::RegisterHandlerFactory

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 30 · function

```
void FPCGChangeTrackingRegistry::RegisterHandlerFactory(FName InName,FPCGCreateHandlerInstance InHandlerFactory)
```

AST · строки 30–34

```
32 Вызывает check(!HandlerFactories.Contains(InName))
33 Вызывает HandlerFactories.Add(InName, MoveTemp(InHandlerFactory))
```

<a id="sym-562441"></a>

## FPCGChangeTrackingRegistry::UnregisterHandlerFactory

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 36 · function

```
void FPCGChangeTrackingRegistry::UnregisterHandlerFactory(FName InName)
```

Передаёт управление HandlerFactories.Remove с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает HandlerFactories.Remove(InName)
```

<a id="sym-562442"></a>

## FPCGChangeTrackingRegistry::CreateChangeHandlers

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 41 · function

```
TArray<TUniquePtr<IPCGChangeHandler>> FPCGChangeTrackingRegistry::CreateChangeHandlers(FPCGTrackingManager * InManager) const
```

AST · строки 41–51

```
43 Объявляет — TArray<TUniquePtr<IPCGChangeHandler>> ChangeHandlers;
45 Перебор — for (const auto& KeyValuePair : HandlerFactories)
47   Вызывает ChangeHandlers.Add(KeyValuePair.Value.Execute(InManager))
50 Возвращает ChangeHandlers
```

<a id="sym-562443"></a>

## FPCGChangeTrackingRegistry::GetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 55 · function

```
TArray<IPCGGraphExecutionSource * > FPCGChangeTrackingRegistry::GetExecutionSourcesFromSelectionKey(const FPCGGetExecutionSourcesFromSelectionKeyParams & InParams) const
```

AST · строки 55–76

```
57 Объявляет — const UObject* SelectedObject = InParams.SelectionKey.GetObjectFromPath();
58 Если (SelectedObject)
60   Объявляет — UClass* ObjectClass = SelectedObject->GetClass();
61   Цикл с условием — while (ObjectClass)
63     Если (const FPCGGetExecutionSourcesFromSelectionKey* Found = GetExecutionSourcesFromSelectionKeyEntries.Find(ObjectClass))
65       Если (ensure(Found->IsBound()))
67         Возвращает Found->Execute(InParams)
71     Записывает в ObjectClass значение ObjectClass->GetSuperClass()
75 Возвращает {}
```

<a id="sym-562444"></a>

## FPCGChangeTrackingRegistry::RegisterGetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 78 · function

```
void FPCGChangeTrackingRegistry::RegisterGetExecutionSourcesFromSelectionKey(UClass * InSelectedObjectClass,FPCGGetExecutionSourcesFromSelectionKey InGetExecutionSourcesFromKey)
```

AST · строки 78–82

```
80 Вызывает check(!GetExecutionSourcesFromSelectionKeyEntries.Contains(InSelectedObjectClass))
81 Вызывает GetExecutionSourcesFromSelectionKeyEntries.Add(InSelectedObjectClass, MoveTemp(InGetExecutionSourcesFromKey))
```

<a id="sym-562445"></a>

## FPCGChangeTrackingRegistry::UnregisterGetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Private/ChangeTracking/PCGChangeTrackingRegistry.cpp, строка 84 · function

```
void FPCGChangeTrackingRegistry::UnregisterGetExecutionSourcesFromSelectionKey(UClass * InSelectedObjectClass)
```

Передаёт управление GetExecutionSourcesFromSelectionKeyEntries.Remove с аргументами InSelectedObjectClass. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает GetExecutionSourcesFromSelectionKeyEntries.Remove(InSelectedObjectClass)
```

<a id="sym-562446"></a>

## PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 25 · function

```
UPCGManagedProceduralISMComponent * PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 InSettingsUID,FPCGProceduralISMCBuilderParameters && InParams,FPCGContext * OptionalContext)
```

AST · строки 25–121

```
27 Вызывает check(InTargetActor && InSourceComponent)
29 Объявляет — const UStaticMesh* StaticMesh = InParams.Descriptor.StaticMesh.Get();
30 Если (!ensure(StaticMesh))
32   Возвращает nullptr
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedISMC)
37 Объявляет — FPCGProceduralISMComponentDescriptor& Descriptor = InParams.Descriptor;
40 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedISMC::FindMatchingMISMC)
41 Объявляет — UPCGManagedProceduralISMComponent* MatchingResource = nullptr;
42 Вызывает InSourceComponent->ForEachManagedResource([&MatchingResource, &InParams, &InTargetActor, &Descriptor, InSettingsUID](UPCGManagedResource* InResource) { // Early out if already found a match if (MatchingResource) { return; } if (UPCGManagedProceduralISMComponent* Resource = Cast<UPCGManagedProceduralISMComponent>(InResource)) { // Note: Contrary to other managed resources, PISMCs can't be extended after being used so only allow each PISMC to be used once. if (!Resource->CanBeUsed() || !Resource->IsMarkedUnused() || Resource->GetSettingsUID() != InSettingsUID) { return; } if (UPCGProceduralISMComponent* ISMC = Resource->GetComponent()) { if (IsValid(ISMC) && ISMC->GetOwner() == InTargetActor && Resource->GetDescriptor() == Descriptor && Algo::Compare(ISMC->GetDefaultCustomPrimitiveData().Data, InParams.CustomPrimitiveData, [](const float LHS, const float RHS) { return FMath::IsNearlyEqual(LHS, RHS); })) { MatchingResource = Resource; } } } })
71 Если (MatchingResource)
73   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedISMC::MarkAsUsed)
74   Вызывает MatchingResource->MarkAsUsed()
76   Если (UPCGProceduralISMComponent* ISMC = MatchingResource->GetComponent())
78     Записывает в ISMC->ComponentTags значение Descriptor.ComponentTags
79     Вызывает ISMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag)
80     Вызывает ISMC->ComponentTags.AddUnique(InSourceComponent->GetFName())
83   Возвращает MatchingResource
88 Объявляет — FString ComponentName = TEXT("PISM_") + StaticMesh->GetName();
90 Объявляет — const EObjectFlags ObjectFlags = RF_Transient;
91 Объявляет — UPCGProceduralISMComponent* ISMC = NewObject<UPCGProceduralISMComponent>(InTargetActor, UPCGProceduralISMComponent::StaticClass(), MakeUniqueObjectName(InTargetActor, UPCGProceduralISMComponent::StaticClass(), FName(ComponentName)), ObjectFlags);
92 Вызывает ISMC->InitFromDescriptor(Descriptor)
93 Вызывает ISMC->PrecachePSOs()
95 Вызывает ISMC->RegisterComponent()
96 Вызывает InTargetActor->AddInstanceComponent(ISMC)
98 Если (!ISMC->AttachToComponent(InTargetActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false)))
100   Вызывает PCGLog::Component::LogComponentAttachmentFailedWarning(OptionalContext)
103 Вызывает ISMC->SetCustomPrimitiveDataFloatArray(0, InParams.CustomPrimitiveData)
106 Объявляет — UPCGManagedProceduralISMComponent* Resource = NewObject<UPCGManagedProceduralISMComponent>(InSourceComponent);
107 Вызывает Resource->SetComponent(ISMC)
108 Вызывает Resource->SetDescriptor(MoveTemp(Descriptor))
109 Если (InTargetActor->GetRootComponent())
111   Вызывает Resource->SetRootLocation(InTargetActor->GetRootComponent()->GetComponentLocation())
114 Вызывает Resource->SetSettingsUID(InSettingsUID)
115 Вызывает InSourceComponent->AddToManagedResources(Resource)
117 Вызывает ISMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag)
118 Вызывает ISMC->ComponentTags.AddUnique(InSourceComponent->GetFName())
120 Возвращает Resource
```

<a id="sym-562447"></a>

## PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC::__anon2dceab5f0102

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 43 · function

```
PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC::__anon2dceab5f0102(UPCGManagedResource* InResource)
```

Лямбда AST · строки 43–69

```
42 Захват лямбды — [&MatchingResource, &InParams, &InTargetActor, &Descriptor, InSettingsUID]
45 Если (MatchingResource)
47   Завершает вызов без значения
50 Если (UPCGManagedProceduralISMComponent* Resource = Cast<UPCGManagedProceduralISMComponent>(InResource))
53   Если (!Resource->CanBeUsed() || !Resource->IsMarkedUnused() || Resource->GetSettingsUID() != InSettingsUID)
55     Завершает вызов без значения
58   Если (UPCGProceduralISMComponent* ISMC = Resource->GetComponent())
60     Если (IsValid(ISMC) && ISMC->GetOwner() == InTargetActor && Resource->GetDescriptor() == Descriptor && Algo::Compare(ISMC->GetDefaultCustomPrimitiveData().Data, InParams.CustomPrimitiveData, [](const float LHS, const float RHS) { return FMath::IsNearlyEqual(LHS, RHS); }))
65       Записывает в MatchingResource значение Resource
```

<a id="sym-562448"></a>

## PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC::__anon2dceab5f0102::__anon2dceab5f0202

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 63 · function

```
PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC::__anon2dceab5f0102::__anon2dceab5f0202(const float LHS, const float RHS)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает FMath::IsNearlyEqual(LHS, RHS)
```

<a id="sym-562449"></a>

## UPCGProceduralISMComponent::UPCGProceduralISMComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 123 · function

```
UPCGProceduralISMComponent::UPCGProceduralISMComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 123–152

```
124 Инициализирует — : Super(ObjectInitializer)
127 Записывает в bAffectDynamicIndirectLighting значение false
128 Записывает в bAffectDistanceFieldLighting значение false
130 Записывает в BodyInstance.bSimulatePhysics значение false
131 Вызывает SetGenerateOverlapEvents(false)
133 Записывает в bEnableVertexColorMeshPainting значение false
135 Записывает в bNavigationRelevant значение false
136 Записывает в bCanEverAffectNavigation значение false
138 Записывает в bEnableAutoLODGeneration значение false
140 Записывает в bIsEditorOnly значение true
142 Ветка препроцессора — #if STATS
144   Объявляет — UObject const* StatObject = this->AdditionalStatObject();
145   Если (!StatObject)
147     Записывает в StatObject значение this
149   Записывает в StatId значение StatObject->GetStatID(true)
```

<a id="sym-562450"></a>

## UPCGProceduralISMComponent::PostLoad

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 154 · function

```
void UPCGProceduralISMComponent::PostLoad()
```

AST с фрагментами · строки 154–164

```
156 Вызывает Super::PostLoad()
158 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (LocalBounds.IsValid)
161 Записывает в WorldBounds значение LocalBounds.TransformBy(GetComponentTransform())
163 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-562451"></a>

## UPCGProceduralISMComponent::OnRegister

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 167 · function

```
void UPCGProceduralISMComponent::OnRegister()
```

AST · строки 167–173

```
169 Вызывает Super::OnRegister()
171 Вызывает USceneComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
172 Вызывает USceneComponent::MarkRenderStateDirtyEvent.AddUObject(this, &UPCGProceduralISMComponent::OnRenderStateDirty)
```

<a id="sym-562452"></a>

## UPCGProceduralISMComponent::OnUnregister

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 175 · function

```
void UPCGProceduralISMComponent::OnUnregister()
```

AST · строки 175–180

```
177 Вызывает USceneComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
179 Вызывает Super::OnUnregister()
```

<a id="sym-562453"></a>

## UPCGProceduralISMComponent::InitFromDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 183 · function

```
void UPCGProceduralISMComponent::InitFromDescriptor(const FPCGProceduralISMComponentDescriptor & InDescriptor)
```

AST · строки 183–221

```
185 Вызывает SetStaticMesh(InDescriptor.StaticMesh.Get())
186 Записывает в OverrideMaterials значение InDescriptor.OverrideMaterials
187 Записывает в OverlayMaterial значение InDescriptor.OverlayMaterial
188 Записывает в RuntimeVirtualTextures значение InDescriptor.RuntimeVirtualTextures
189 Вызывает SetNumInstances(InDescriptor.NumInstances)
190 Вызывает SetNumCustomDataFloats(InDescriptor.NumCustomFloats)
191 Вызывает SetBounds(InDescriptor.WorldBounds)
192 Вызывает SetMinDrawDistance(InDescriptor.InstanceMinDrawDistance)
193 Вызывает SetCullDistances(InDescriptor.InstanceStartCullDistance, InDescriptor.InstanceEndCullDistance)
194 Записывает в ComponentTags значение InDescriptor.ComponentTags
195 Записывает в Mobility значение InDescriptor.Mobility
196 Записывает в VirtualTextureRenderPassType значение InDescriptor.VirtualTextureRenderPassType
197 Записывает в LightingChannels значение InDescriptor.LightingChannels
198 Записывает в CustomDepthStencilWriteMask значение InDescriptor.CustomDepthStencilWriteMask
199 Записывает в VirtualTextureCullMips значение InDescriptor.VirtualTextureCullMips
200 Записывает в TranslucencySortPriority значение InDescriptor.TranslucencySortPriority
201 Записывает в CustomDepthStencilValue значение InDescriptor.CustomDepthStencilValue
202 Записывает в CastShadow значение InDescriptor.bCastShadow
203 Записывает в bEmissiveLightSource значение InDescriptor.bEmissiveLightSource
204 Записывает в bCastDynamicShadow значение InDescriptor.bCastDynamicShadow
205 Записывает в bCastStaticShadow значение InDescriptor.bCastStaticShadow
206 Записывает в bCastContactShadow значение InDescriptor.bCastContactShadow
207 Записывает в bCastShadowAsTwoSided значение InDescriptor.bCastShadowAsTwoSided
208 Записывает в bCastHiddenShadow значение InDescriptor.bCastHiddenShadow
209 Записывает в bReceivesDecals значение InDescriptor.bReceivesDecals
210 Записывает в bUseAsOccluder значение InDescriptor.bUseAsOccluder
211 Записывает в bRenderCustomDepth значение InDescriptor.bRenderCustomDepth
212 Записывает в bEvaluateWorldPositionOffset значение InDescriptor.bEvaluateWorldPositionOffset
213 Записывает в bReverseCulling значение InDescriptor.bReverseCulling
214 Записывает в WorldPositionOffsetDisableDistance значение InDescriptor.WorldPositionOffsetDisableDistance
215 Записывает в ShadowCacheInvalidationBehavior значение InDescriptor.ShadowCacheInvalidationBehavior
216 Записывает в DetailMode значение InDescriptor.DetailMode
217 Записывает в bVisibleInRayTracing значение InDescriptor.bVisibleInRayTracing
218 Записывает в bVisibleInReflections значение InDescriptor.bVisibleInReflections
219 Записывает в RayTracingGroupId значение InDescriptor.RayTracingGroupId
220 Записывает в RayTracingGroupCullingPriority значение InDescriptor.RayTracingGroupCullingPriority
```

<a id="sym-562454"></a>

## UPCGProceduralISMComponent::CreateStaticMeshSceneProxy

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 223 · function

```
FPrimitiveSceneProxy * UPCGProceduralISMComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 223–255

```
225 Вызывает LLM_SCOPE(ELLMTag::InstancedMesh)
227 Если (!ensure(GetWorld()) || !ensure(GetWorld()->Scene))
229   Возвращает nullptr
232 Если (!UseGPUScene(GetWorld()->Scene->GetShaderPlatform()))
234   Вызывает UE_LOGF(LogPCG, Warning, "PCGProceduralISMComponent depends on GPUScene functionality which is not available on this platform, component will not render.")
235   Возвращает nullptr
238 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
240   Вызывает UE_LOGF(LogPCG, Verbose, "Skipping CreateSceneProxy for PCGProceduralISMComponent %ls (PCGProceduralISMComponent PSOs are still compiling)", *GetFullName())
241   Возвращает nullptr
244 Объявляет — FInstancedStaticMeshSceneProxyDesc Desc;
245 Вызывает GetSceneProxyDesc(Desc)
247 Если (bCreateNanite)
249   Возвращает ::new Nanite::FSceneProxy(NaniteMaterials, Desc)
251 Иначе
253   Возвращает ::new FInstancedStaticMeshSceneProxy(Desc, GetWorld()->GetFeatureLevel())
```

<a id="sym-562455"></a>

## UPCGProceduralISMComponent::CreateSceneProxy

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 257 · function

```
FPrimitiveSceneProxy * UPCGProceduralISMComponent::CreateSceneProxy()
```

AST · строки 257–267

```
259 Если (NumInstances <= 0)
261   Возвращает nullptr
264 Вызывает ValidateComponentSetup()
266 Возвращает Super::CreateSceneProxy()
```

<a id="sym-562456"></a>

## UPCGProceduralISMComponent::GetRenderMatrix

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 269 · function

```
FMatrix UPCGProceduralISMComponent::GetRenderMatrix() const
```

AST · строки 269–273

```
272 Возвращает GetComponentTransform().ToMatrixWithScale()
```

<a id="sym-562457"></a>

## UPCGProceduralISMComponent::CalcBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 275 · function

```
FBoxSphereBounds UPCGProceduralISMComponent::CalcBounds(const FTransform & BoundTransform) const
```

AST · строки 275–278

```
277 Возвращает WorldBounds.InverseTransformBy(GetComponentTransform().Inverse() * BoundTransform)
```

<a id="sym-562458"></a>

## UPCGProceduralISMComponent::GetStreamingBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 281 · function

```
FBox UPCGProceduralISMComponent::GetStreamingBounds() const
```

Возвращает результат FBox::BuildAABB с аргументами Bounds.Origin, Bounds.BoxExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает FBox::BuildAABB(Bounds.Origin, Bounds.BoxExtent)
```

<a id="sym-562459"></a>

## UPCGProceduralISMComponent::GetMaterialStreamingData

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 287 · function

```
bool UPCGProceduralISMComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

AST · строки 287–297

```
290 Если (GetStaticMesh())
292   Записывает в MaterialData.Material значение GetMaterial(MaterialIndex)
293   Записывает в MaterialData.UVChannelData значение GetStaticMesh()->GetUVChannelData(MaterialIndex)
294   Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
296 Возвращает MaterialData.IsValid()
```

<a id="sym-562460"></a>

## UPCGProceduralISMComponent::BuildTextureStreamingDataImpl

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 299 · function

```
bool UPCGProceduralISMComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

AST · строки 299–308

```
301 Ветка препроцессора — #if WITH_EDITORONLY_DATA // Only rebuild the data in editor
302   Если (GetNumInstances() > 0)
304     Возвращает Super::BuildTextureStreamingDataImpl(BuildType, QualityLevel, FeatureLevel, DependentResources, bOutSupportsBuildTextureStreamingData)
307 Возвращает true
```

<a id="sym-562461"></a>

## UPCGProceduralISMComponent::GetStreamingRenderAssetInfo

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 310 · function

```
void UPCGProceduralISMComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 310–317

```
313 Если (GetNumInstances() > 0 || Bounds.SphereRadius > 0)
315   Возвращает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-562462"></a>

## UPCGProceduralISMComponent::SetCullDistances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 319 · function

```
void UPCGProceduralISMComponent::SetCullDistances(int32 InStartCullDistance,int32 InEndCullDistance)
```

AST · строки 319–331

```
321 Если (InstanceStartCullDistance != InStartCullDistance || InstanceEndCullDistance != InEndCullDistance)
323   Записывает в InstanceStartCullDistance значение InStartCullDistance
324   Записывает в InstanceEndCullDistance значение InEndCullDistance
326   Если (GetScene() && SceneProxy)
328     Вызывает GetScene()->UpdateInstanceCullDistance(this, InStartCullDistance, InEndCullDistance)
```

<a id="sym-562463"></a>

## UPCGProceduralISMComponent::SetMinDrawDistance

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 333 · function

```
void UPCGProceduralISMComponent::SetMinDrawDistance(int32 InMinDrawDistance)
```

AST · строки 333–344

```
335 Если (InstanceMinDrawDistance != InMinDrawDistance)
337   Записывает в InstanceMinDrawDistance значение InMinDrawDistance
339   Если (GetScene() && SceneProxy)
341     Вызывает GetScene()->UpdatePrimitiveDrawDistance(this, InMinDrawDistance, /*MaxDrawDistance=*/0, /*VirtualTextureMaxDrawDistance=*/0)
```

<a id="sym-562464"></a>

## UPCGProceduralISMComponent::SetSpatialHashes

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 346 · function

```
void UPCGProceduralISMComponent::SetSpatialHashes(TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> && InSpatialHashes)
```

AST · строки 346–357

```
349 Если (SpatialHashes != InSpatialHashes)
351   Записывает в SpatialHashes значение MoveTemp(InSpatialHashes)
352   Ветка препроцессора — #if WITH_EDITOR
353     Объявляет — TGuardValue<bool> SelfDirtyScope(bIsSelfDirtying, true);
355   Вызывает MarkRenderStateDirty()
```

<a id="sym-562465"></a>

## UPCGProceduralISMComponent::GetSceneProxyDesc

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 359 · function

```
void UPCGProceduralISMComponent::GetSceneProxyDesc(FInstancedStaticMeshSceneProxyDesc & OutSceneProxyDesc) const
```

AST · строки 359–394

```
361 Объявляет — const UWorld* World = GetWorld();
362 Объявляет — const bool bHasPerInstanceRandom = ensure(World && World->Scene) && FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(*this, World->Scene->GetShaderPlatform()).bAnyMaterialHasPerInstanceRandom;
364 Объявляет — FInstanceSceneDataBuffers InstanceSceneDataBuffers(/*InbInstanceDataIsGPUOnly=*/true);
366 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
367 Объявляет — FInstanceSceneDataBuffers::FWriteView ProxyData = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
369 Вызывает InstanceSceneDataBuffers.SetPrimitiveLocalToWorld(GetRenderMatrix(), AccessTag)
371 Записывает в ProxyData.NumInstancesGPUOnly значение GetNumInstances()
372 Записывает в ProxyData.NumCustomDataFloats значение GetNumCustomDataFloats()
373 Вызывает ProxyData.InstanceLocalBounds.SetNum(1)
374 Записывает в ProxyData.InstanceLocalBounds[0] значение GetStaticMesh()->GetBounds()
376 Записывает в ProxyData.Flags.bHasPerInstanceCustomData значение ProxyData.NumCustomDataFloats > 0
377 Записывает в ProxyData.Flags.bHasPerInstanceRandom значение bHasPerInstanceRandom
379 Если (!SpatialHashes.IsEmpty())
381   Вызывает InstanceSceneDataBuffers.SetImmutable(FInstanceSceneDataImmutable(SpatialHashes), AccessTag)
384 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
385 Вызывает InstanceSceneDataBuffers.ValidateData()
388 Вызывает OutSceneProxyDesc.InitializeFromStaticMeshComponent(this)
389 Записывает в OutSceneProxyDesc.InstanceDataSceneProxy значение MakeShared<FInstanceDataSceneProxy, ESPMode::ThreadSafe>(MoveTemp(InstanceSceneDataBuffers))
390 Записывает в OutSceneProxyDesc.InstanceMinDrawDistance значение InstanceMinDrawDistance
391 Записывает в OutSceneProxyDesc.InstanceStartCullDistance значение InstanceStartCullDistance
392 Записывает в OutSceneProxyDesc.InstanceEndCullDistance значение InstanceEndCullDistance
393 Записывает в OutSceneProxyDesc.bUseGpuLodSelection значение true
```

<a id="sym-562466"></a>

## UPCGProceduralISMComponent::ValidateComponentSetup

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 396 · function

```
void UPCGProceduralISMComponent::ValidateComponentSetup()
```

AST · строки 396–409

```
398 Если (bAffectDynamicIndirectLighting)
400   Вызывает UE_LOGF(LogPCG, Warning, "Affecting indirect lighting is not currently supported by PCGProceduralISMComponent, disabling.")
401   Записывает в bAffectDynamicIndirectLighting значение false
404 Если (bAffectDistanceFieldLighting)
406   Вызывает UE_LOGF(LogPCG, Warning, "Affecting distance field lighting is not currently supported by PCGProceduralISMComponent, disabling.")
407   Записывает в bAffectDistanceFieldLighting значение false
```

<a id="sym-562467"></a>

## UPCGProceduralISMComponent::OnRenderStateDirty

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 412 · function

```
void UPCGProceduralISMComponent::OnRenderStateDirty(UActorComponent & InComponent)
```

AST · строки 412–485

```
416 Если (&InComponent != this)
418   Завершает вызов без значения
422 Если (bIsSelfDirtying)
424   Завершает вызов без значения
427 Объявляет — UPCGSubsystem* Subsystem = GetOwner() ? UPCGSubsystem::GetInstance(GetOwner()->GetWorld()) : nullptr;
429 Если (!Subsystem)
431   Завершает вызов без значения
435 Объявляет — auto PCGComponentManagesThisPISMC = [this](UPCGComponent* InComponent) -> bool { bool bManagesThis = false; if (InComponent->AreProceduralInstancesInUse() && InComponent->AreManagedResourcesAccessible()) { InComponent->ForEachManagedResource([this, InComponent, &bManagesThis](UPCGManagedResource* InResource) { if (!bManagesThis) { const UPCGManagedProceduralISMComponent* PISMC = Cast<UPCGManagedProceduralISMComponent>(InResource); if (PISMC && PISMC->GetComponent() == this) { bManagesThis = true; } } }); } return bManagesThis; };
457 Вызывает Subsystem->RefreshAllComponentsFiltered( [this, Subsystem, &PCGComponentManagesThisPISMC](UPCGComponent* InComponent) -> bool { // If the original component manages this PISMC, request a refresh of it and we're done. If it has local components they will also be refreshed. if (PCGComponentManagesThisPISMC(InComponent)) { return true; } // A local component of the original component might manage this, so check those. bool bManagesThis = false; if (InComponent->bIsComponentPartitioned) { Subsystem->ForAllRegisteredLocalComponents( InComponent, [this, &bManagesThis, &PCGComponentManagesThisPISMC](UPCGComponent* InComponent) { if (!bManagesThis) { bManagesThis = PCGComponentManagesThisPISMC(InComponent); } }); } return bManagesThis; }, EPCGChangeType::Structural)
```

<a id="sym-562468"></a>

## UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0302

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 436 · function

```
bool UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0302(UPCGComponent* InComponent)
```

Лямбда AST · строки 436–455

```
435 Захват лямбды — [this]
437 Объявляет — bool bManagesThis = false;
439 Если (InComponent->AreProceduralInstancesInUse() && InComponent->AreManagedResourcesAccessible())
441   Вызывает InComponent->ForEachManagedResource([this, InComponent, &bManagesThis](UPCGManagedResource* InResource) { if (!bManagesThis) { const UPCGManagedProceduralISMComponent* PISMC = Cast<UPCGManagedProceduralISMComponent>(InResource); if (PISMC && PISMC->GetComponent() == this) { bManagesThis = true; } } })
454 Возвращает bManagesThis
```

<a id="sym-562469"></a>

## UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0302::__anon2dceab5f0402

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 442 · function

```
UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0302::__anon2dceab5f0402(UPCGManagedResource* InResource)
```

Лямбда AST · строки 442–451

```
441 Захват лямбды — [this, InComponent, &bManagesThis]
443 Если (!bManagesThis)
445   Объявляет — const UPCGManagedProceduralISMComponent* PISMC = Cast<UPCGManagedProceduralISMComponent>(InResource);
446   Если (PISMC && PISMC->GetComponent() == this)
448     Записывает в bManagesThis значение true
```

<a id="sym-562470"></a>

## UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0502

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 459 · function

```
bool UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0502(UPCGComponent* InComponent)
```

Лямбда AST · строки 459–483

```
458 Захват лямбды — [this, Subsystem, &PCGComponentManagesThisPISMC]
461 Если (PCGComponentManagesThisPISMC(InComponent))
463   Возвращает true
467 Объявляет — bool bManagesThis = false;
469 Если (InComponent->bIsComponentPartitioned)
471   Вызывает Subsystem->ForAllRegisteredLocalComponents( InComponent, [this, &bManagesThis, &PCGComponentManagesThisPISMC](UPCGComponent* InComponent) { if (!bManagesThis) { bManagesThis = PCGComponentManagesThisPISMC(InComponent); } })
482 Возвращает bManagesThis
```

<a id="sym-562471"></a>

## UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0502::__anon2dceab5f0602

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 474 · function

```
UPCGProceduralISMComponent::OnRenderStateDirty::__anon2dceab5f0502::__anon2dceab5f0602(UPCGComponent* InComponent)
```

Лямбда AST · строки 474–479

```
473 Захват лямбды — [this, &bManagesThis, &PCGComponentManagesThisPISMC]
475 Если (!bManagesThis)
477   Записывает в bManagesThis значение PCGComponentManagesThisPISMC(InComponent)
```

<a id="sym-562472"></a>

## UPCGProceduralISMComponent::SetNumInstances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 488 · function

```
void UPCGProceduralISMComponent::SetNumInstances(int32 InNumInstances)
```

AST · строки 488–498

```
490 Если (NumInstances != InNumInstances)
492   Записывает в NumInstances значение InNumInstances
493   Ветка препроцессора — #if WITH_EDITOR
494     Объявляет — TGuardValue<bool> SelfDirtyScope(bIsSelfDirtying, true);
496   Вызывает MarkRenderStateDirty()
```

<a id="sym-562473"></a>

## UPCGProceduralISMComponent::SetNumCustomDataFloats

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 500 · function

```
void UPCGProceduralISMComponent::SetNumCustomDataFloats(int32 InNumCustomDataFloats)
```

AST · строки 500–510

```
502 Если (FMath::Max(InNumCustomDataFloats, 0) != NumCustomDataFloats)
504   Записывает в NumCustomDataFloats значение FMath::Max(InNumCustomDataFloats, 0)
505   Ветка препроцессора — #if WITH_EDITOR
506     Объявляет — TGuardValue<bool> SelfDirtyScope(bIsSelfDirtying, true);
508   Вызывает MarkRenderStateDirty()
```

<a id="sym-562474"></a>

## UPCGProceduralISMComponent::GetLocalBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 512 · function

```
FBox UPCGProceduralISMComponent::GetLocalBounds()
```

AST · строки 512–515

```
514 Возвращает WorldBounds.InverseTransformBy(GetComponentTransform())
```

<a id="sym-562475"></a>

## UPCGProceduralISMComponent::GetBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 517 · function

```
void UPCGProceduralISMComponent::GetBounds(FBox & OutWorldBounds)
```

Выполняет присваивание OutWorldBounds из WorldBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 517–520

```
519 Записывает в OutWorldBounds значение WorldBounds
```

<a id="sym-562476"></a>

## UPCGProceduralISMComponent::SetBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 522 · function

```
void UPCGProceduralISMComponent::SetBounds(const FBox & InWorldBounds)
```

AST · строки 522–532

```
524 Если (InWorldBounds != WorldBounds)
526   Записывает в WorldBounds значение InWorldBounds
527   Ветка препроцессора — #if WITH_EDITOR
528     Объявляет — TGuardValue<bool> SelfDirtyScope(bIsSelfDirtying, true);
530   Вызывает MarkRenderStateDirty()
```

<a id="sym-562477"></a>

## UPCGProceduralISMComponent::PostEditUndo

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 535 · function

```
void UPCGProceduralISMComponent::PostEditUndo()
```

AST · строки 535–540

```
537 Вызывает Super::PostEditUndo()
539 Вызывает MarkRenderStateDirty()
```

<a id="sym-562478"></a>

## UPCGManagedProceduralISMComponent::PostLoad

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 543 · function

```
void UPCGManagedProceduralISMComponent::PostLoad()
```

AST · строки 543–549

```
545 Вызывает Super::PostLoad()
548 Вызывает GetComponent()
```

<a id="sym-562479"></a>

## UPCGManagedProceduralISMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 551 · function

```
void UPCGManagedProceduralISMComponent::SetDescriptor(const FPCGProceduralISMComponentDescriptor & InDescriptor)
```

Выполняет присваивание Descriptor из InDescriptor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в Descriptor значение InDescriptor
```

<a id="sym-562480"></a>

## UPCGManagedProceduralISMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 556 · function

```
void UPCGManagedProceduralISMComponent::SetDescriptor(FPCGProceduralISMComponentDescriptor && InDescriptor)
```

AST · строки 556–559

```
558 Записывает в Descriptor значение MoveTemp(InDescriptor)
```

<a id="sym-562481"></a>

## UPCGManagedProceduralISMComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 561 · function

```
bool UPCGManagedProceduralISMComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 561–577

```
563 Если (Super::ReleaseIfUnused(OutActorsToDelete) || !GetComponent())
565   Возвращает true
567 Иначе
567   Если (GetComponent()->GetNumInstances() == 0)
569     Вызывает GeneratedComponent->DestroyComponent()
570     Вызывает ForgetComponent()
571     Возвращает true
573   Иначе
575     Возвращает false
```

<a id="sym-562482"></a>

## UPCGManagedProceduralISMComponent::ResetComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 579 · function

```
void UPCGManagedProceduralISMComponent::ResetComponent()
```

AST · строки 579–585

```
581 Если (UPCGProceduralISMComponent* ISMC = GetComponent())
583   Вызывает ISMC->UpdateBounds()
```

<a id="sym-562483"></a>

## UPCGManagedProceduralISMComponent::MarkAsUsed

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 587 · function

```
void UPCGManagedProceduralISMComponent::MarkAsUsed()
```

AST · строки 587–617

```
589 Объявляет — const bool bWasMarkedUnused = bIsMarkedUnused;
590 Вызывает Super::MarkAsUsed()
592 Если (!bWasMarkedUnused)
594   Завершает вызов без значения
597 Если (UPCGProceduralISMComponent* ISMC = GetComponent())
600   Если (USceneComponent* RootComponent = ISMC->GetAttachmentRoot())
602     Записывает в bHasRootLocation значение true
603     Записывает в RootLocation значение RootComponent->GetComponentLocation()
605   Иначе
607     Записывает в bHasRootLocation значение false
608     Записывает в RootLocation значение FVector::ZeroVector
613   Вызывает ISMC->UnregisterComponent()
614   Вызывает ISMC->SetWorldTransform(FTransform(FQuat::Identity, RootLocation, FVector::OneVector))
615   Вызывает ISMC->RegisterComponent()
```

<a id="sym-562484"></a>

## UPCGManagedProceduralISMComponent::MarkAsReused

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 619 · function

```
void UPCGManagedProceduralISMComponent::MarkAsReused()
```

AST · строки 619–641

```
621 Вызывает Super::MarkAsReused()
623 Если (UPCGProceduralISMComponent* ISMC = GetComponent())
626   Объявляет — FVector TentativeRootLocation = RootLocation;
628   Если (!bHasRootLocation)
630     Если (USceneComponent* RootComponent = ISMC->GetAttachmentRoot())
632       Записывает в TentativeRootLocation значение RootComponent->GetComponentLocation()
637   Вызывает ISMC->UnregisterComponent()
638   Вызывает ISMC->SetWorldTransform(FTransform(FQuat::Identity, TentativeRootLocation, FVector::OneVector))
639   Вызывает ISMC->RegisterComponent()
```

<a id="sym-562485"></a>

## UPCGManagedProceduralISMComponent::SetRootLocation

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 643 · function

```
void UPCGManagedProceduralISMComponent::SetRootLocation(const FVector & InRootLocation)
```

AST · строки 643–647

```
645 Записывает в bHasRootLocation значение true
646 Записывает в RootLocation значение InRootLocation
```

<a id="sym-562486"></a>

## UPCGManagedProceduralISMComponent::GetComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 649 · function

```
UPCGProceduralISMComponent * UPCGManagedProceduralISMComponent::GetComponent() const
```

AST · строки 649–653

```
651 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedProceduralISMComponent::GetComponent)
652 Возвращает Cast<UPCGProceduralISMComponent>(GeneratedComponent.Get())
```

<a id="sym-562487"></a>

## UPCGManagedProceduralISMComponent::SetComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.cpp, строка 655 · function

```
void UPCGManagedProceduralISMComponent::SetComponent(UPCGProceduralISMComponent * InComponent)
```

Выполняет присваивание GeneratedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 655–658

```
657 Записывает в GeneratedComponent значение InComponent
```

<a id="sym-562488"></a>

## UPCGProceduralISMComponent::PostLoad

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 40 · prototype

```
UE_API void UPCGProceduralISMComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0563.md#sym-562450)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-562489"></a>

## UPCGProceduralISMComponent::OnRegister

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 45 · prototype

```
void UPCGProceduralISMComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0563.md#sym-562451)

Комментарий исходника

```
~Begin UActorComponent Interface
```

<a id="sym-562490"></a>

## UPCGProceduralISMComponent::OnUnregister

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 46 · prototype

```
void UPCGProceduralISMComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0563.md#sym-562452)

<a id="sym-562491"></a>

## UPCGProceduralISMComponent::InitFromDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 50 · prototype

```
void UPCGProceduralISMComponent::InitFromDescriptor(const FPCGProceduralISMComponentDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0563.md#sym-562453)

<a id="sym-562492"></a>

## UPCGProceduralISMComponent::GetNumInstances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 53 · function

```
int32 UPCGProceduralISMComponent::GetNumInstances() const
```

AST · строки 53–53

```
53 Возвращает NumInstances
```

<a id="sym-562493"></a>

## UPCGProceduralISMComponent::SetNumInstances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 56 · prototype

```
void UPCGProceduralISMComponent::SetNumInstances(int32 InNumInstances)
```

[Разбор связанной реализации](symbols-0563.md#sym-562472)

<a id="sym-562494"></a>

## UPCGProceduralISMComponent::GetNumCustomDataFloats

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 59 · function

```
int32 UPCGProceduralISMComponent::GetNumCustomDataFloats() const
```

AST · строки 59–59

```
59 Возвращает NumCustomDataFloats
```

<a id="sym-562495"></a>

## UPCGProceduralISMComponent::SetNumCustomDataFloats

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 63 · prototype

```
void UPCGProceduralISMComponent::SetNumCustomDataFloats(int32 InNumCustomDataFloats)
```

[Разбор связанной реализации](symbols-0563.md#sym-562473)

Комментарий исходника

```
Update number of custom data entries per instance.
```

<a id="sym-562496"></a>

## UPCGProceduralISMComponent::GetLocalBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 66 · prototype

```
FBox UPCGProceduralISMComponent::GetLocalBounds()
```

[Разбор связанной реализации](symbols-0563.md#sym-562474)

Комментарий исходника

```
Get local bounds that were previously set for all instances of this component.
```

<a id="sym-562497"></a>

## UPCGProceduralISMComponent::GetBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 70 · prototype

```
void UPCGProceduralISMComponent::GetBounds(FBox & OutWorldBounds)
```

[Разбор связанной реализации](symbols-0563.md#sym-562475)

Комментарий исходника

```
Get world bounds for all instances of this component.
```

<a id="sym-562498"></a>

## UPCGProceduralISMComponent::SetBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 74 · prototype

```
void UPCGProceduralISMComponent::SetBounds(const FBox & InWorldBounds)
```

[Разбор связанной реализации](symbols-0563.md#sym-562476)

Комментарий исходника

```
Set world bounds for all instances of this component (bounds are not computed automatically from instances and must be set using this function).
```

<a id="sym-562499"></a>

## UPCGProceduralISMComponent::ClearInstances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 78 · function

```
void UPCGProceduralISMComponent::ClearInstances()
```

Передаёт управление SetNumInstances с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает SetNumInstances(0)
```

<a id="sym-562500"></a>

## UPCGProceduralISMComponent::SetCullDistances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 82 · prototype

```
void UPCGProceduralISMComponent::SetCullDistances(int32 InStartCullDistance,int32 InEndCullDistance)
```

[Разбор связанной реализации](symbols-0563.md#sym-562462)

Комментарий исходника

```
Sets the fading start and culling end distances for this component.
```

<a id="sym-562501"></a>

## UPCGProceduralISMComponent::GetCullDistances

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 86 · function

```
void UPCGProceduralISMComponent::GetCullDistances(int32 & OutStartCullDistance,int32 & OutEndCullDistance) const
```

AST · строки 86–86

```
86 Записывает в OutStartCullDistance значение InstanceStartCullDistance
86 Записывает в OutEndCullDistance значение InstanceEndCullDistance
```

<a id="sym-562502"></a>

## UPCGProceduralISMComponent::SetMinDrawDistance

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 90 · prototype

```
void UPCGProceduralISMComponent::SetMinDrawDistance(int32 InMinDrawDistance)
```

[Разбор связанной реализации](symbols-0563.md#sym-562463)

Комментарий исходника

```
Sets the minimum distance at which instances will render for this component.
```

<a id="sym-562503"></a>

## UPCGProceduralISMComponent::GetMinDrawDistance

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 94 · function

```
void UPCGProceduralISMComponent::GetMinDrawDistance(int32 & OutMinDrawDistance) const
```

Выполняет присваивание OutMinDrawDistance из InstanceMinDrawDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в OutMinDrawDistance значение InstanceMinDrawDistance
```

<a id="sym-562504"></a>

## UPCGProceduralISMComponent::SetSpatialHashes

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 97 · prototype

```
void UPCGProceduralISMComponent::SetSpatialHashes(TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> && InSpatialHashes)
```

[Разбор связанной реализации](symbols-0563.md#sym-562464)

Комментарий исходника

```
Set spatial hashes used by the renderer for early culling of subranges of instances.
```

<a id="sym-562505"></a>

## UPCGProceduralISMComponent::ShouldCreatePhysicsState

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 100 · function

```
bool UPCGProceduralISMComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-562506"></a>

## UPCGProceduralISMComponent::IsHLODRelevant

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 101 · function

```
bool UPCGProceduralISMComponent::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-562507"></a>

## UPCGProceduralISMComponent::CreateSceneProxy

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 105 · prototype

```
FPrimitiveSceneProxy * UPCGProceduralISMComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562455)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-562508"></a>

## UPCGProceduralISMComponent::GetRenderMatrix

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 106 · prototype

```
FMatrix UPCGProceduralISMComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562456)

<a id="sym-562509"></a>

## UPCGProceduralISMComponent::CalcBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 107 · prototype

```
FBoxSphereBounds UPCGProceduralISMComponent::CalcBounds(const FTransform & BoundTransform) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562457)

<a id="sym-562510"></a>

## UPCGProceduralISMComponent::SupportsStaticLighting

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 108 · function

```
bool UPCGProceduralISMComponent::SupportsStaticLighting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-562511"></a>

## UPCGProceduralISMComponent::GetStreamingBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 110 · prototype

```
FBox UPCGProceduralISMComponent::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562458)

<a id="sym-562512"></a>

## UPCGProceduralISMComponent::BuildTextureStreamingDataImpl

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 112 · prototype

```
bool UPCGProceduralISMComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562460)

<a id="sym-562513"></a>

## UPCGProceduralISMComponent::GetStreamingRenderAssetInfo

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 113 · prototype

```
void UPCGProceduralISMComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562461)

<a id="sym-562514"></a>

## UPCGProceduralISMComponent::IsNavigationRelevant

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 117 · function

```
bool UPCGProceduralISMComponent::IsNavigationRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-562515"></a>

## UPCGProceduralISMComponent::GetMaterialStreamingData

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 122 · prototype

```
bool UPCGProceduralISMComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562459)

<a id="sym-562516"></a>

## UPCGProceduralISMComponent::CreateStaticMeshSceneProxy

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 125 · prototype

```
FPrimitiveSceneProxy * UPCGProceduralISMComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-0563.md#sym-562454)

<a id="sym-562517"></a>

## UPCGProceduralISMComponent::PostEditUndo

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 131 · prototype

```
void UPCGProceduralISMComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0563.md#sym-562477)

<a id="sym-562518"></a>

## UPCGProceduralISMComponent::GetSceneProxyDesc

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 136 · prototype

```
void UPCGProceduralISMComponent::GetSceneProxyDesc(FInstancedStaticMeshSceneProxyDesc & OutSceneProxyDesc) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562465)

<a id="sym-562519"></a>

## UPCGProceduralISMComponent::ValidateComponentSetup

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 140 · prototype

```
void UPCGProceduralISMComponent::ValidateComponentSetup()
```

[Разбор связанной реализации](symbols-0563.md#sym-562466)

Комментарий исходника

```
Validate component setup, disable features that are not supported (typically those that require instance transforms on CPU).
```

<a id="sym-562520"></a>

## UPCGProceduralISMComponent::OnRenderStateDirty

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 145 · prototype

```
void UPCGProceduralISMComponent::OnRenderStateDirty(UActorComponent & InComponent)
```

[Разбор связанной реализации](symbols-0563.md#sym-562467)

Комментарий исходника

```
Executed when the render state of any actor component is dirtied.
```

<a id="sym-562521"></a>

## UPCGProceduralISMComponent::SetLocalBounds

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 186 · function

```
void UPCGProceduralISMComponent::SetLocalBounds(const FBox & InWorldBounds)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-562522"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 194 · function

```
uint32 GetTypeHash(const FPCGProceduralISMCBuilderParameters & Key)
```

AST · строки 194–200

```
196 Объявляет — uint32 Hash = GetTypeHash(Key.Descriptor);
197 Записывает в Hash значение HashCombine(Hash, Key.bAllowDescriptorChanges ? 2 : 1)
198 Записывает в Hash значение GetArrayHash(Key.CustomPrimitiveData.GetData(), Key.CustomPrimitiveData.Num(), Hash)
199 Возвращает Hash
```

<a id="sym-562523"></a>

## FPCGProceduralISMCBuilderParameters::operator ==

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 202 · function

```
bool FPCGProceduralISMCBuilderParameters::operator ==(const FPCGProceduralISMCBuilderParameters & Other) const
```

AST · строки 202–207

```
204 Возвращает Descriptor == Other.Descriptor && bAllowDescriptorChanges == Other.bAllowDescriptorChanges && Algo::Compare(CustomPrimitiveData, Other.CustomPrimitiveData)
```

<a id="sym-562524"></a>

## UPCGManagedProceduralISMComponent::PostLoad

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 222 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0563.md#sym-562478)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-562525"></a>

## UPCGManagedProceduralISMComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 226 · prototype

```
UE_API bool UPCGManagedProceduralISMComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0563.md#sym-562481)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-562526"></a>

## UPCGManagedProceduralISMComponent::ResetComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 230 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::ResetComponent()
```

[Разбор связанной реализации](symbols-0563.md#sym-562482)

Комментарий исходника

```
~Begin UPCGManagedComponents interface
```

<a id="sym-562527"></a>

## UPCGManagedProceduralISMComponent::SupportsComponentReset

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 231 · function

```
bool UPCGManagedProceduralISMComponent::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–231

```
231 Возвращает true
```

<a id="sym-562528"></a>

## UPCGManagedProceduralISMComponent::MarkAsUsed

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 232 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0563.md#sym-562483)

<a id="sym-562529"></a>

## UPCGManagedProceduralISMComponent::MarkAsReused

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 233 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::MarkAsReused()
```

[Разбор связанной реализации](symbols-0563.md#sym-562484)

<a id="sym-562530"></a>

## UPCGManagedProceduralISMComponent::GetComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 236 · prototype

```
UE_API UPCGProceduralISMComponent * UPCGManagedProceduralISMComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562486)

<a id="sym-562531"></a>

## UPCGManagedProceduralISMComponent::SetComponent

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 237 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::SetComponent(UPCGProceduralISMComponent * InComponent)
```

[Разбор связанной реализации](symbols-0563.md#sym-562487)

<a id="sym-562532"></a>

## UPCGManagedProceduralISMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 239 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::SetDescriptor(const FPCGProceduralISMComponentDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0563.md#sym-562479)

<a id="sym-562533"></a>

## UPCGManagedProceduralISMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 240 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::SetDescriptor(FPCGProceduralISMComponentDescriptor && InDescriptor)
```

[Разбор связанной реализации](symbols-0563.md#sym-562480)

<a id="sym-562534"></a>

## UPCGManagedProceduralISMComponent::GetDescriptor

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 242 · function

```
const FPCGProceduralISMComponentDescriptor & UPCGManagedProceduralISMComponent::GetDescriptor() const
```

Границы Ctags · строки 242–242

```
242 Возвращает Descriptor
```

<a id="sym-562535"></a>

## UPCGManagedProceduralISMComponent::SetRootLocation

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 244 · prototype

```
UE_API void UPCGManagedProceduralISMComponent::SetRootLocation(const FVector & InRootLocation)
```

[Разбор связанной реализации](symbols-0563.md#sym-562485)

<a id="sym-562536"></a>

## UPCGManagedProceduralISMComponent::GetSettingsUID

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 246 · function

```
uint64 UPCGManagedProceduralISMComponent::GetSettingsUID() const
```

AST · строки 246–246

```
246 Возвращает SettingsUID
```

<a id="sym-562537"></a>

## UPCGManagedProceduralISMComponent::SetSettingsUID

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 247 · function

```
void UPCGManagedProceduralISMComponent::SetSettingsUID(uint64 InSettingsUID)
```

Выполняет присваивание SettingsUID из InSettingsUID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–247

```
247 Записывает в SettingsUID значение InSettingsUID
```

<a id="sym-562538"></a>

## PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponent.h, строка 265 · prototype

```
UPCGManagedProceduralISMComponent * PCGManagedProceduralISMComponent::GetOrCreateManagedProceduralISMC(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 InSettingsUID,FPCGProceduralISMCBuilderParameters && InParams,FPCGContext * OptionalContext=nullptr)
```

[Разбор связанной реализации](symbols-0563.md#sym-562446)

<a id="sym-562539"></a>

## FPCGProceduralISMComponentDescriptor::operator =

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponentDescriptor.cpp, строка 9 · function

```
FPCGProceduralISMComponentDescriptor & FPCGProceduralISMComponentDescriptor::operator =(const FPCGSoftISMComponentDescriptor & Other)
```

Границы Ctags · строки 9–16

```
11 Вызывает FProceduralISMComponentDescriptor::operator=(static_cast<const FSoftISMComponentDescriptor&>(Other))
13 Записывает в ComponentTags значение Other.ComponentTags
15 Возвращает *this
```

<a id="sym-562540"></a>

## FPCGProceduralISMComponentDescriptor::operator ==

Plugins/PCG/Source/PCG/Private/Components/PCGProceduralISMComponentDescriptor.cpp, строка 18 · function

```
bool FPCGProceduralISMComponentDescriptor::operator ==(const FPCGProceduralISMComponentDescriptor & Other) const
```

AST · строки 18–22

```
20 Возвращает FProceduralISMComponentDescriptor::operator==(Other) && ComponentTags == Other.ComponentTags
```

<a id="sym-562541"></a>

## UPCGAttributeAnalysisKernelBase::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 21 · function

```
bool UPCGAttributeAnalysisKernelBase::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

AST · строки 21–105

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGAttributeAnalysisKernelBase::IsKernelDataValid)
25 Если (!Super::IsKernelDataValid(InDataBinding, InContext))
27   Возвращает false
30 Если (InDataBinding)
32   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InDataBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultInputLabel, /*bIsInputPin=*/true);
34   Если (!ensure(InputDataDesc))
36     Возвращает false
39   Если (!InputDataDesc->GetDataDescriptions().IsEmpty())
41     Объявляет — FPCGKernelAttributeDesc AttributeDesc;
42     Объявляет — bool bConflictingTypesFound = false;
43     Объявляет — bool bPresentOnAllData = false;
44     Вызывает InputDataDesc->GetAttributeDesc(AttributeName, AttributeDesc, bConflictingTypesFound, bPresentOnAllData)
46     Если (!bPresentOnAllData)
48       Если (!InputDataDesc->GetDataDescriptions().IsEmpty())
50         Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("AttributeMissing", "Count attribute '{0}' not found, this attribute must be present on all input data, and be of type String Key."), FText::FromName(AttributeName)))
55       Возвращает false
58     Если (bConflictingTypesFound)
60       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("AttributeHasMultipleTypes", "Count attribute '{0}' found with multiple types in input data, all attributes must be of type String Key."), FText::FromName(AttributeName)))
64       Возвращает false
67     Объявляет — const bool bRequireStringKeyAttribute = MaxNumUniqueValuesSource == EPCGMaxNumUniqueValuesSource::StringKeyValues;
68     Объявляет — const bool bTypeSupported = (!bRequireStringKeyAttribute && AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Int) || AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey;
71     Если (!bTypeSupported)
74       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("AttributeTypeInvalid", "Cannot count values for attribute '{0}'. Attribute type must either be Int, or can be String Key when counting via String Key."), FText::FromName(AttributeName)))
78       Возвращает false
81     Если (MaxNumUniqueValuesSource == EPCGMaxNumUniqueValuesSource::UniqueValueTable)
83       Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputTableDesc = InDataBinding->GetCachedKernelPinDataDesc(this, PCGAttributeAnalysisKernelConstants::UniqueValueTablePinLabel, /*bIsInputPin=*/true);
84       Если (!InputTableDesc || InputTableDesc->ComputeTotalElementCount() == 0)
86         Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("NoInputDataToDriveUniqueValueCount", "No input data provided on kernel pin '{0}' to drive unique value count calculation."), FText::FromName(PCGAttributeAnalysisKernelConstants::UniqueValueTablePinLabel)))
90         Возвращает false
93     Иначе
93       Если (MaxNumUniqueValuesSource == EPCGMaxNumUniqueValuesSource::ExplicitMaxValue && MaxIntValue <= 0)
95         Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("InvalidExplicitAttributeValueCount", "Explicit maximum value count {0} is invalid, must be greater than 0."), FText::AsNumber(MaxIntValue)))
99         Возвращает false
104 Возвращает true
```

<a id="sym-562542"></a>

## UPCGAttributeAnalysisKernelBase::ComputeNumCountersRequired

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 107 · function

```
int32 UPCGAttributeAnalysisKernelBase::ComputeNumCountersRequired(UPCGDataBinding * InBinding,TSharedPtr<const FPCGDataCollectionDesc> InInputDesc) const
```

Возвращает результат GetNumValues с аргументами InBinding, InInputDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetNumValues(InBinding, InInputDesc)
```

<a id="sym-562543"></a>

## UPCGAttributeAnalysisKernelBase::GetNumValues

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 112 · function

```
int32 UPCGAttributeAnalysisKernelBase::GetNumValues(UPCGDataBinding * InBinding,TSharedPtr<const FPCGDataCollectionDesc> InInputDesc) const
```

AST · строки 112–162

```
114 Объявляет — int32 MaxNumUniqueValues = INDEX_NONE;
116 Если (MaxNumUniqueValuesSource == EPCGMaxNumUniqueValuesSource::StringKeyValues)
119   Объявляет — const int32 StringKeyAttributeId = InBinding->GetAttributeId(AttributeName, EPCGKernelAttributeType::StringKey);
121   Если (StringKeyAttributeId == INDEX_NONE)
123     Возвращает 0
126   Объявляет — TArray<int32> UniqueStringKeyValues;
127   Вызывает check(InInputDesc)
128   Вызывает InInputDesc->GetUniqueStringKeyValues(StringKeyAttributeId, UniqueStringKeyValues)
131   Объявляет — const int32* MaxStringKeyValue = Algo::MaxElement(UniqueStringKeyValues);
132   Записывает в MaxNumUniqueValues значение (MaxStringKeyValue ? *MaxStringKeyValue : 0) + 1
134 Иначе
134   Если (MaxNumUniqueValuesSource == EPCGMaxNumUniqueValuesSource::ExplicitMaxValue)
136     Если (MaxIntValue < 0)
138       Вызывает UE_LOGF(LogPCG, Warning, "PCGAttributeAnalysisKernelBase: number of unique values (%d) not set.", MaxIntValue)
139       Возвращает 0
142     Записывает в MaxNumUniqueValues значение MaxIntValue + 1
144   Иначе
144     Если (MaxNumUniqueValuesSource == EPCGMaxNumUniqueValuesSource::UniqueValueTable)
146       Объявляет — const FPCGKernelPin TableKernelPin(GetKernelIndex(), PCGAttributeAnalysisKernelConstants::UniqueValueTablePinLabel, /*bIsInput=*/true);
147       Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> TableDesc = InBinding->ComputeKernelPinDataDesc(TableKernelPin);
148       Если (!ensure(TableDesc))
150         Возвращает 0
153       Записывает в MaxNumUniqueValues значение TableDesc->ComputeTotalElementCount()
155     Иначе
157       Вызывает UE_LOGF(LogPCG, Error, "PCGAttributeAnalysisKernelBase: MaxNumUniqueValuesSource (%d) is not valid.", EnumToUnderlyingType(MaxNumUniqueValuesSource))
158       Возвращает 0
161 Возвращает MaxNumUniqueValues
```

<a id="sym-562544"></a>

## UPCGAttributeAnalysisKernelBase::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 164 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGAttributeAnalysisKernelBase::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 164–251

```
166 Вызывает check(InBinding)
168 Объявляет — const FPCGKernelPin InputKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
169 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InBinding->ComputeKernelPinDataDesc(InputKernelPin);
171 Если (!ensure(InputDesc))
173   Возвращает nullptr
176 Если (InOutputPinLabel == PCGPinConstants::DefaultOutputLabel)
178   Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeShared();
179   Объявляет — TArray<FPCGDataDesc>& OutDataDescs = OutDataDesc->GetDataDescriptionsMutable();
181   Объявляет — int32 NumCounters = 0;
182   Если (InBinding->GetAttributeId(AttributeName, EPCGKernelAttributeType::StringKey) != INDEX_NONE || InBinding->GetAttributeId(AttributeName, EPCGKernelAttributeType::Int) != INDEX_NONE)
184     Записывает в NumCounters значение ComputeNumCountersRequired(InBinding, InputDesc)
187   Если (NumCounters > 0)
190     Объявляет — FPCGDataDesc CountDataDesc;
192     Если (bOutputRawBuffer)
194       Записывает в CountDataDesc значение FPCGDataDesc(FPCGDataTypeInfoRawBuffer::AsId(), NumCounters * 2)
196     Иначе
198       Записывает в CountDataDesc значение FPCGDataDesc(EPCGDataType::Param, NumCounters)
199       Вызывает CountDataDesc.AddAttribute(FPCGKernelAttributeKey(PCGAttributeAnalysisKernelConstants::ValueAttributeName, EPCGKernelAttributeType::Int), InBinding)
200       Вызывает CountDataDesc.AddAttribute(FPCGKernelAttributeKey(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName, EPCGKernelAttributeType::Int), InBinding)
204     Вызывает ensure(!bEmitPerDataCounts || !bOutputRawBuffer)
206     Если (bEmitPerDataCounts)
208       Объявляет — const TConstArrayView<FPCGDataDesc> InputDataDescs = InputDesc->GetDataDescriptions();
211       Цикл — for (int InputIndex = 0; InputIndex < InputDataDescs.Num(); ++InputIndex)
214         Если (InputIndex < InputDataDescs.Num() - 1)
216           Вызывает OutDataDescs.Add(CountDataDesc)
218         Иначе
220           Вызывает OutDataDescs.Add(MoveTemp(CountDataDesc))
224     Иначе
226       Вызывает OutDataDescs.Add(MoveTemp(CountDataDesc))
229   Иначе
232     Если (bOutputRawBuffer)
235       Вызывает OutDataDescs.Emplace(FPCGDataTypeInfoRawBuffer::AsId(), 2)
237     Иначе
240       Объявляет — FPCGDataDesc& CountDataDesc = OutDataDescs.Emplace_GetRef(EPCGDataType::Param, 1);
241       Вызывает CountDataDesc.AddAttribute(FPCGKernelAttributeKey(PCGAttributeAnalysisKernelConstants::ValueAttributeName, EPCGKernelAttributeType::Int), InBinding)
242       Вызывает CountDataDesc.AddAttribute(FPCGKernelAttributeKey(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName, EPCGKernelAttributeType::Int), InBinding)
246   Возвращает OutDataDesc
249 Вызывает ensure(false)
250 Возвращает nullptr
```

<a id="sym-562545"></a>

## UPCGAttributeAnalysisKernelBase::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 253 · function

```
int UPCGAttributeAnalysisKernelBase::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 253–267

```
255 Если (const TSharedPtr<const FPCGDataCollectionDesc> InputPinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true); ensure(InputPinDesc))
257   Объявляет — const int InputElementCount = InputPinDesc->ComputeTotalElementCount();
258   Объявляет — const int OutputElementCount = ComputeNumCountersRequired(const_cast<UPCGDataBinding*>(InBinding), InputPinDesc);
261   Возвращает FMath::Max(InputElementCount, OutputElementCount)
263 Иначе
265   Возвращает 0
```

<a id="sym-562546"></a>

## UPCGAttributeAnalysisKernelBase::DoesOutputPinRequireZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 269 · function

```
bool UPCGAttributeAnalysisKernelBase::DoesOutputPinRequireZeroInitialization(FName InOutputPinLabel) const
```

Результат определяет оператор == для левого операнда InOutputPinLabel и правого операнда PCGPinConstants::DefaultOutputLabel.

AST · строки 269–273

```
272 Возвращает InOutputPinLabel == PCGPinConstants::DefaultOutputLabel
```

<a id="sym-562547"></a>

## UPCGAttributeAnalysisKernelBase::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 276 · function

```
FString UPCGAttributeAnalysisKernelBase::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

AST · строки 276–289

```
278 Объявляет — FString SourceFile;
279 Вызывает ensure(LoadShaderSourceFile(GetSourceFilePath(), EShaderPlatform::SP_PCD3D_SM5, &SourceFile, nullptr))
281 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("RawDataOutputEnabled"), bOutputRawBuffer ? 1 : 0 }, };
286 Записывает в SourceFile значение FString::Format(*SourceFile, TemplateArgs)
288 Возвращает SourceFile
```

<a id="sym-562548"></a>

## UPCGAttributeAnalysisKernelBase::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 292 · function

```
void UPCGAttributeAnalysisKernelBase::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

AST · строки 292–300

```
295 Если (!bOutputRawBuffer)
297   Вызывает OutKeys.AddUnique(FPCGKernelAttributeKey(PCGAttributeAnalysisKernelConstants::ValueAttributeName, EPCGKernelAttributeType::Int))
298   Вызывает OutKeys.AddUnique(FPCGKernelAttributeKey(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName, EPCGKernelAttributeType::Int))
```

<a id="sym-562549"></a>

## UPCGAttributeAnalysisKernelBase::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 302 · function

```
void UPCGAttributeAnalysisKernelBase::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 302–306

```
304 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
305 Вызывает OutPins.Emplace(PCGAttributeAnalysisKernelConstants::UniqueValueTablePinLabel, EPCGDataType::Param)
```

<a id="sym-562550"></a>

## UPCGAttributeAnalysisKernelBase::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.cpp, строка 308 · function

```
void UPCGAttributeAnalysisKernelBase::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

AST · строки 308–312

```
311 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, bOutputRawBuffer ? FPCGDataTypeInfoRawBuffer::AsId() : FPCGDataTypeInfoParam::AsId())
```

<a id="sym-562551"></a>

## UPCGAttributeAnalysisKernelBase::SetAttributeName

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 42 · function

```
void UPCGAttributeAnalysisKernelBase::SetAttributeName(FName InAttributeName)
```

Выполняет присваивание AttributeName из InAttributeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в AttributeName значение InAttributeName
```

<a id="sym-562552"></a>

## UPCGAttributeAnalysisKernelBase::SetEmitPerDataCounts

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 45 · function

```
void UPCGAttributeAnalysisKernelBase::SetEmitPerDataCounts(bool bInEmitPerDataCounts)
```

Выполняет присваивание bEmitPerDataCounts из bInEmitPerDataCounts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в bEmitPerDataCounts значение bInEmitPerDataCounts
```

<a id="sym-562553"></a>

## UPCGAttributeAnalysisKernelBase::SetMaxIntValue

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 48 · function

```
void UPCGAttributeAnalysisKernelBase::SetMaxIntValue(int32 InMaxIntValue)
```

Выполняет присваивание MaxIntValue из InMaxIntValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в MaxIntValue значение InMaxIntValue
```

<a id="sym-562554"></a>

## UPCGAttributeAnalysisKernelBase::SetOutputRawBuffer

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 51 · function

```
void UPCGAttributeAnalysisKernelBase::SetOutputRawBuffer(bool bInOutputRawBuffer)
```

Выполняет присваивание bOutputRawBuffer из bInOutputRawBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в bOutputRawBuffer значение bInOutputRawBuffer
```

<a id="sym-562555"></a>

## UPCGAttributeAnalysisKernelBase::GetMaxNumUniqueValuesSource

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 53 · function

```
EPCGMaxNumUniqueValuesSource UPCGAttributeAnalysisKernelBase::GetMaxNumUniqueValuesSource() const
```

AST · строки 53–53

```
53 Возвращает MaxNumUniqueValuesSource
```

<a id="sym-562556"></a>

## UPCGAttributeAnalysisKernelBase::SetMaxNumUniqueValuesSource

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 54 · function

```
void UPCGAttributeAnalysisKernelBase::SetMaxNumUniqueValuesSource(EPCGMaxNumUniqueValuesSource InSource)
```

Выполняет присваивание MaxNumUniqueValuesSource из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в MaxNumUniqueValuesSource значение InSource
```

<a id="sym-562557"></a>

## UPCGAttributeAnalysisKernelBase::ComputeNumCountersRequired

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 56 · prototype

```
int32 UPCGAttributeAnalysisKernelBase::ComputeNumCountersRequired(UPCGDataBinding * InBinding,TSharedPtr<const FPCGDataCollectionDesc> InInputDesc) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562542)

<a id="sym-562558"></a>

## UPCGAttributeAnalysisKernelBase::GetNumValues

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 57 · prototype

```
int32 UPCGAttributeAnalysisKernelBase::GetNumValues(UPCGDataBinding * InBinding,TSharedPtr<const FPCGDataCollectionDesc> InInputDesc) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562543)

<a id="sym-562559"></a>

## UPCGAttributeAnalysisKernelBase::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 60 · prototype

```
bool UPCGAttributeAnalysisKernelBase::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562541)

Комментарий исходника

```
~ Begin UPCGComputeKernel Interface
```

<a id="sym-562560"></a>

## UPCGAttributeAnalysisKernelBase::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 61 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGAttributeAnalysisKernelBase::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562544)

<a id="sym-562561"></a>

## UPCGAttributeAnalysisKernelBase::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 62 · prototype

```
int UPCGAttributeAnalysisKernelBase::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562545)

<a id="sym-562562"></a>

## UPCGAttributeAnalysisKernelBase::DoesOutputPinRequireZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 63 · prototype

```
bool UPCGAttributeAnalysisKernelBase::DoesOutputPinRequireZeroInitialization(FName InOutputPinLabel) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562546)

<a id="sym-562563"></a>

## UPCGAttributeAnalysisKernelBase::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 64 · prototype

```
void UPCGAttributeAnalysisKernelBase::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562548)

<a id="sym-562564"></a>

## UPCGAttributeAnalysisKernelBase::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 65 · prototype

```
void UPCGAttributeAnalysisKernelBase::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562549)

<a id="sym-562565"></a>

## UPCGAttributeAnalysisKernelBase::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 66 · prototype

```
void UPCGAttributeAnalysisKernelBase::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562550)

<a id="sym-562566"></a>

## UPCGAttributeAnalysisKernelBase::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 68 · prototype

```
FString UPCGAttributeAnalysisKernelBase::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562547)

<a id="sym-562567"></a>

## UPCGAttributeAnalysisKernelBase::SplitGraphAtOutput

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGAttributeAnalysisKernelBase.h, строка 70 · function

```
bool UPCGAttributeAnalysisKernelBase::SplitGraphAtOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-562568"></a>

## UPCGCountUniqueAttributeValuesKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGCountUniqueAttributeValuesKernel.cpp, строка 11 · function

```
void UPCGCountUniqueAttributeValuesKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 11–22

```
13 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
15 Объявляет — TObjectPtr<UPCGCountUniqueAttributeValuesDataInterface> KernelDI = InOutContext.NewObject_AnyThread<UPCGCountUniqueAttributeValuesDataInterface>(InObjectOuter);
16 Вызывает KernelDI->SetProducerKernel(this)
17 Вызывает KernelDI->SetAttributeToCountName(AttributeName)
18 Вызывает KernelDI->SetEmitPerDataCounts(bEmitPerDataCounts)
19 Вызывает KernelDI->SetOutputRawBuffer(bOutputRawBuffer)
21 Вызывает OutDataInterfaces.Add(KernelDI)
```

<a id="sym-562569"></a>

## UPCGCountUniqueAttributeValuesKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGCountUniqueAttributeValuesKernel.h, строка 20 · function

```
const TCHAR * UPCGCountUniqueAttributeValuesKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/BuiltInKernels/PCGCountUniqueAttributeValues.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("/Plugin/PCG/Private/BuiltInKernels/PCGCountUniqueAttributeValues.usf")
```

<a id="sym-562570"></a>

## UPCGCountUniqueAttributeValuesKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGCountUniqueAttributeValuesKernel.h, строка 21 · function

```
FString UPCGCountUniqueAttributeValuesKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGCountUniqueAttributeValuesCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("PCGCountUniqueAttributeValuesCS")
```

<a id="sym-562571"></a>

## UPCGCountUniqueAttributeValuesKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGCountUniqueAttributeValuesKernel.h, строка 22 · prototype

```
void UPCGCountUniqueAttributeValuesKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562568)

<a id="sym-562572"></a>

## UPCGDataNumKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 16 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataNumKernel::ComputeOutputBindingDataDesc(const FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 16–32

```
18 Вызывает check(InBinding)
21 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
23   Возвращает nullptr
26 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeShared();
28 Объявляет — FPCGDataDesc& OutputDataDesc = OutDataDesc->GetDataDescriptionsMutable().Emplace_GetRef(EPCGDataType::Param, 1);
29 Вызывает OutputDataDesc.AddAttribute(OutCountAttributeKey, InBinding)
31 Возвращает OutDataDesc
```

<a id="sym-562573"></a>

## UPCGDataNumKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 34 · function

```
int UPCGDataNumKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 34–38

```
37 Возвращает 1
```

<a id="sym-562574"></a>

## UPCGDataNumKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 41 · function

```
void UPCGDataNumKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 41–49

```
43 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
45 Объявляет — TObjectPtr<UPCGDataNumDataInterface> NodeDI = InOutContext.NewObject_AnyThread<UPCGDataNumDataInterface>(InObjectOuter);
46 Вызывает NodeDI->SetProducerKernel(this)
48 Вызывает OutDataInterfaces.Add(NodeDI)
```

<a id="sym-562575"></a>

## UPCGDataNumKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 52 · function

```
void UPCGDataNumKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

Передаёт управление OutKeys.AddUnique с аргументами OutCountAttributeKey. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает OutKeys.AddUnique(OutCountAttributeKey)
```

<a id="sym-562576"></a>

## UPCGDataNumKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 57 · function

```
void UPCGDataNumKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultInputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
```

<a id="sym-562577"></a>

## UPCGDataNumKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 62 · function

```
void UPCGDataNumKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param)
```

<a id="sym-562578"></a>

## UPCGDataNumKernel::InitializeInternal

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.cpp, строка 68 · function

```
void UPCGDataNumKernel::InitializeInternal()
```

AST · строки 68–74

```
70 Вызывает Super::InitializeInternal()
72 Объявляет — const UPCGDataNumSettings* Settings = CastChecked<UPCGDataNumSettings>(GetSettings());
73 Записывает в OutCountAttributeKey значение FPCGKernelAttributeKey(FPCGAttributeIdentifier(Settings->OutputAttributeName), EPCGKernelAttributeType::Int)
```

<a id="sym-562579"></a>

## UPCGDataNumKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 17 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGDataNumKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562572)

<a id="sym-562580"></a>

## UPCGDataNumKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 18 · prototype

```
int UPCGDataNumKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562573)

<a id="sym-562581"></a>

## UPCGDataNumKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 21 · function

```
const TCHAR * UPCGDataNumKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/BuiltInKernels/PCGDataNum.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("/Plugin/PCG/Private/BuiltInKernels/PCGDataNum.usf")
```

<a id="sym-562582"></a>

## UPCGDataNumKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 22 · function

```
FString UPCGDataNumKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGDataNumCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PCGDataNumCS")
```

<a id="sym-562583"></a>

## UPCGDataNumKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 23 · prototype

```
void UPCGDataNumKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562574)

<a id="sym-562584"></a>

## UPCGDataNumKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 25 · prototype

```
void UPCGDataNumKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562575)

<a id="sym-562585"></a>

## UPCGDataNumKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 26 · prototype

```
void UPCGDataNumKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562576)

<a id="sym-562586"></a>

## UPCGDataNumKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 27 · prototype

```
void UPCGDataNumKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562577)

<a id="sym-562587"></a>

## UPCGDataNumKernel::InitializeInternal

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGDataNumKernel.h, строка 31 · prototype

```
void UPCGDataNumKernel::InitializeInternal()
```

[Разбор связанной реализации](symbols-0563.md#sym-562578)

<a id="sym-562588"></a>

## UPCGPostRayTraceKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.cpp, строка 19 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGPostRayTraceKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 19–57

```
21 Вызывает check(InBinding)
24 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
26   Возвращает nullptr
29 Объявляет — const FPCGKernelPin InputKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
30 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->ComputeKernelPinDataDesc(InputKernelPin);
32 Если (!ensure(InputDataDesc))
34   Возвращает nullptr
37 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeSharedFrom(InputDataDesc);
39 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetSettings());
41 Если (Settings->bGetTextureCoordinates)
43   Вызывает OutDataDesc->AddAttributeToAllData(FPCGKernelAttributeKey(PCGWorldQueryConstants::UVCoordAttribute, EPCGKernelAttributeType::Float2), InBinding)
46 Если (Settings->bGetNormals)
48   Вызывает OutDataDesc->AddAttributeToAllData(FPCGKernelAttributeKey(PCGWorldQueryConstants::ImpactNormalAttribute, EPCGKernelAttributeType::Float3), InBinding)
51 Перебор — for (FPCGDataDesc& DataDesc : OutDataDesc->GetDataDescriptionsMutable())
53   Вызывает DataDesc.AllocateProperties(EPCGPointNativeProperties::Transform)
56 Возвращает OutDataDesc
```

<a id="sym-562589"></a>

## UPCGPostRayTraceKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.cpp, строка 59 · function

```
int UPCGPostRayTraceKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 59–63

```
61 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> OutputPinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultOutputLabel, /*bIsInput=*/false);
62 Возвращает ensure(OutputPinDesc) ? OutputPinDesc->ComputeTotalElementCount() : 0
```

<a id="sym-562590"></a>

## UPCGPostRayTraceKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.cpp, строка 66 · function

```
void UPCGPostRayTraceKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 66–78

```
68 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
70 Объявляет — TObjectPtr<UPCGPostRayTraceDataInterface> PostRayTraceDI = InOutContext.NewObject_AnyThread<UPCGPostRayTraceDataInterface>(InObjectOuter);
71 Вызывает PostRayTraceDI->SetProducerKernel(this)
72 Вызывает OutDataInterfaces.Add(PostRayTraceDI)
74 Объявляет — TObjectPtr<UPCGWorldRaycastDataInterface> WorldRaycastDI = InOutContext.NewObject_AnyThread<UPCGWorldRaycastDataInterface>(InObjectOuter);
75 Вызывает WorldRaycastDI->SetProducerKernel(this)
77 Вызывает OutDataInterfaces.Add(WorldRaycastDI)
```

<a id="sym-562591"></a>

## UPCGPostRayTraceKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.cpp, строка 81 · function

```
void UPCGPostRayTraceKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

AST · строки 81–85

```
83 Вызывает OutKeys.Add(FPCGKernelAttributeKey(PCGWorldQueryConstants::UVCoordAttribute, EPCGKernelAttributeType::Float2))
84 Вызывает OutKeys.Add(FPCGKernelAttributeKey(PCGWorldQueryConstants::ImpactNormalAttribute, EPCGKernelAttributeType::Float3))
```

<a id="sym-562592"></a>

## UPCGPostRayTraceKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.cpp, строка 87 · function

```
void UPCGPostRayTraceKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 87–91

```
89 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
90 Вызывает OutPins.Emplace(PCGPostRayTraceKernel::RayTraceResultsLabel, FPCGDataTypeInfoRawBuffer::AsId())
```

<a id="sym-562593"></a>

## UPCGPostRayTraceKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.cpp, строка 93 · function

```
void UPCGPostRayTraceKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

Передаёт управление OutPins.Emplace с аргументами PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
```

<a id="sym-562594"></a>

## UPCGPostRayTraceKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 24 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGPostRayTraceKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562588)

Комментарий исходника

```
~Begin UPCGComputeKernel interface
```

<a id="sym-562595"></a>

## UPCGPostRayTraceKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 25 · prototype

```
int UPCGPostRayTraceKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562589)

<a id="sym-562596"></a>

## UPCGPostRayTraceKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 27 · function

```
const TCHAR * UPCGPostRayTraceKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/BuiltInKernels/PCGPostRayTrace.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("/Plugin/PCG/Private/BuiltInKernels/PCGPostRayTrace.usf")
```

<a id="sym-562597"></a>

## UPCGPostRayTraceKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 28 · function

```
FString UPCGPostRayTraceKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGPostRayTraceCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("PCGPostRayTraceCS")
```

<a id="sym-562598"></a>

## UPCGPostRayTraceKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 29 · prototype

```
void UPCGPostRayTraceKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562590)

<a id="sym-562599"></a>

## UPCGPostRayTraceKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 31 · prototype

```
void UPCGPostRayTraceKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562591)

<a id="sym-562600"></a>

## UPCGPostRayTraceKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 32 · prototype

```
void UPCGPostRayTraceKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562592)

<a id="sym-562601"></a>

## UPCGPostRayTraceKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 33 · prototype

```
void UPCGPostRayTraceKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562593)

<a id="sym-562602"></a>

## UPCGPostRayTraceKernel::RequiresPostTLASBuildExecutionGroup

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPostRayTraceKernel.h, строка 34 · function

```
bool UPCGPostRayTraceKernel::RequiresPostTLASBuildExecutionGroup() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-562603"></a>

## UPCGPreRayTraceKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 20 · function

```
bool UPCGPreRayTraceKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

AST · строки 20–132

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPreRayTraceKernel::IsKernelDataValid)
24 Если (!Super::IsKernelDataValid(InDataBinding, InContext))
26   Возвращает false
29 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetSettings());
31 Если (!IsRayTracingEnabled())
33   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, LOCTEXT("RayTracingDisabled", "Ray tracing is not enabled."))
34   Возвращает false
37 Если (!GRHISupportsInlineRayTracing)
39   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, LOCTEXT("InlineRayTracingUnsupported", "Inline ray tracing is not supported."))
40   Возвращает false
43 Если (InDataBinding)
45   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InDataBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultInputLabel, /*bIsInputPin=*/true);
47   Если (!ensure(InputDataDesc))
49     Возвращает false
53   Объявляет — auto ValidateAttribute = [InContext, Settings](const TSharedPtr<const FPCGDataCollectionDesc> InDataDesc, FName InAttributeName, EPCGKernelAttributeType InAttributeType) { FPCGKernelAttributeDesc AttributeDesc; bool bConflictingTypesFound = false; bool bPresentOnAllData = false; InDataDesc->GetAttributeDesc(InAttributeName, AttributeDesc, bConflictingTypesFound, bPresentOnAllData); if (!bPresentOnAllData) { PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("AttributeMissing", "Attribute '{0}' not found, this attribute must be present on all input data."), FText::FromName(InAttributeName))); return false; } if (bConflictingTypesFound) { PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("AttributeHasMultipleTypes", "Attribute '{0}' found with multiple types in input data."), FText::FromName(InAttributeName))); return false; } if (AttributeDesc.GetAttributeKey().GetType() != InAttributeType) { PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format( LOCTEXT("AttributeTypeInvalid", "Attribute '{0}', must be of type '{1}'."), FText::FromName(InAttributeName), StaticEnum<EPCGKernelAttributeType>()->GetDisplayNameTextByValue(static_cast<int64>(InAttributeType)))); return false; } return true; };
85   Если (!InputDataDesc->GetDataDescriptions().IsEmpty())
87     Если (Settings->OriginInputAttribute.GetSelection() == EPCGAttributePropertySelection::Attribute && !ValidateAttribute(InputDataDesc, Settings->OriginInputAttribute.GetAttributeName(), EPCGKernelAttributeType::Float3))
89       Возвращает false
92     Если (Settings->bOverrideRayDirections && !ValidateAttribute(InputDataDesc, Settings->RayDirectionAttribute.GetAttributeName(), EPCGKernelAttributeType::Float3))
94       Возвращает false
97     Если (Settings->bOverrideRayLengths && !ValidateAttribute(InputDataDesc, Settings->RayLengthAttribute.GetAttributeName(), EPCGKernelAttributeType::Float))
99       Возвращает false
103   Если (Settings->RaycastMode == EPCGWorldRaycastMode::Segments)
105     Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> EndPointsDataDesc = InDataBinding->GetCachedKernelPinDataDesc(this, PCGWorldRaycastElement::Constants::Labels::EndPointsInput, /*bIsInputPin=*/true);
107     Если (!ensure(EndPointsDataDesc))
109       Возвращает false
112     Объявляет — const uint32 NumStartPoints = InputDataDesc->ComputeTotalElementCount();
113     Объявляет — const uint32 NumEndPoints = EndPointsDataDesc->ComputeTotalElementCount();
115     Если (NumStartPoints != NumEndPoints)
117       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("InputMismatch", "Mismatch between number of input points ({0}) and number of end points ({1}). Must be N:N for GPU execution."), NumStartPoints, NumEndPoints))
118       Возвращает false
121     Если (!EndPointsDataDesc->GetDataDescriptions().IsEmpty())
123       Если (Settings->EndPointAttribute.GetSelection() == EPCGAttributePropertySelection::Attribute && !ValidateAttribute(EndPointsDataDesc, Settings->EndPointAttribute.GetAttributeName(), EPCGKernelAttributeType::Float3))
125         Возвращает false
131 Возвращает true
```

<a id="sym-562604"></a>

## UPCGPreRayTraceKernel::IsKernelDataValid::__anon38278ca60102

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 54 · function

```
UPCGPreRayTraceKernel::IsKernelDataValid::__anon38278ca60102(const TSharedPtr<const FPCGDataCollectionDesc> InDataDesc, FName InAttributeName, EPCGKernelAttributeType InAttributeType)
```

Лямбда AST · строки 54–83

```
53 Захват лямбды — [InContext, Settings]
55 Объявляет — FPCGKernelAttributeDesc AttributeDesc;
56 Объявляет — bool bConflictingTypesFound = false;
57 Объявляет — bool bPresentOnAllData = false;
58 Вызывает InDataDesc->GetAttributeDesc(InAttributeName, AttributeDesc, bConflictingTypesFound, bPresentOnAllData)
60 Если (!bPresentOnAllData)
62   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("AttributeMissing", "Attribute '{0}' not found, this attribute must be present on all input data."), FText::FromName(InAttributeName)))
63   Возвращает false
66 Если (bConflictingTypesFound)
68   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("AttributeHasMultipleTypes", "Attribute '{0}' found with multiple types in input data."), FText::FromName(InAttributeName)))
69   Возвращает false
72 Если (AttributeDesc.GetAttributeKey().GetType() != InAttributeType)
74   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format( LOCTEXT("AttributeTypeInvalid", "Attribute '{0}', must be of type '{1}'."), FText::FromName(InAttributeName), StaticEnum<EPCGKernelAttributeType>()->GetDisplayNameTextByValue(static_cast<int64>(InAttributeType))))
79   Возвращает false
82 Возвращает true
```

<a id="sym-562605"></a>

## UPCGPreRayTraceKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 134 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGPreRayTraceKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 134–158

```
136 Вызывает check(InBinding)
139 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
141   Возвращает nullptr
144 Объявляет — const FPCGKernelPin InputKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
145 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->ComputeKernelPinDataDesc(InputKernelPin);
147 Если (!ensure(InputDataDesc))
149   Возвращает nullptr
152 Объявляет — const uint32 PointElementCount = InputDataDesc->ComputeTotalElementCount();
154 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeShared();
155 Вызывает OutDataDesc->GetDataDescriptionsMutable().Add(FPCGDataDesc(FPCGDataTypeInfoRawBuffer::AsId(), PointElementCount * PCGRaytraceConstants::RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS))
157 Возвращает OutDataDesc
```

<a id="sym-562606"></a>

## UPCGPreRayTraceKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 160 · function

```
int UPCGPreRayTraceKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 160–164

```
162 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> PinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
163 Возвращает (ensure(PinDesc)) ? PinDesc->ComputeTotalElementCount() : 0
```

<a id="sym-562607"></a>

## UPCGPreRayTraceKernel::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 167 · function

```
FString UPCGPreRayTraceKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

AST · строки 167–180

```
169 Объявляет — FString SourceFile;
170 Вызывает ensure(LoadShaderSourceFile(GetSourceFilePath(), EShaderPlatform::SP_PCD3D_SM5, &SourceFile, nullptr))
172 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("EndPointsEnabled"), bIncludeEndPointsInputPin ? 1 : 0 }, };
177 Записывает в SourceFile значение FString::Format(*SourceFile, TemplateArgs)
179 Возвращает SourceFile
```

<a id="sym-562608"></a>

## UPCGPreRayTraceKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 182 · function

```
void UPCGPreRayTraceKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 182–190

```
184 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
186 Объявляет — TObjectPtr<UPCGWorldRaycastDataInterface> WorldRaycastDI = InOutContext.NewObject_AnyThread<UPCGWorldRaycastDataInterface>(InObjectOuter);
187 Вызывает WorldRaycastDI->SetProducerKernel(this)
189 Вызывает OutDataInterfaces.Add(WorldRaycastDI)
```

<a id="sym-562609"></a>

## UPCGPreRayTraceKernel::CreateOutputPinDataInterface

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 192 · function

```
UPCGComputeDataInterface * UPCGPreRayTraceKernel::CreateOutputPinDataInterface(const PCGComputeHelpers::FCreateDataInterfaceParams & InParams) const
```

AST · строки 192–211

```
194 Вызывает check(InParams.Context)
195 Вызывает check(InParams.PinProperties)
196 Вызывает check(InParams.ObjectOuter)
198 Если (InParams.PinProperties->Label == PCGPinConstants::DefaultOutputLabel && ensure(InParams.PinProperties->AllowedTypes == FPCGDataTypeInfoRawBuffer::AsId()))
201   Объявляет — UPCGExportToRayTracingDataInterface* ExportToRTDI = InParams.Context->NewObject_AnyThread<UPCGExportToRayTracingDataInterface>(InParams.ObjectOuter);
202   Вызывает ExportToRTDI->SetInputPointsPinLabel(PCGPinConstants::DefaultInputLabel)
204   Возвращает ExportToRTDI
206 Иначе
209   Возвращает Super::CreateOutputPinDataInterface(InParams)
```

<a id="sym-562610"></a>

## UPCGPreRayTraceKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 214 · function

```
void UPCGPreRayTraceKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 214–218

```
216 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
217 Вызывает OutPins.Emplace(PCGWorldRaycastElement::Constants::Labels::EndPointsInput, EPCGDataType::Point)
```

<a id="sym-562611"></a>

## UPCGPreRayTraceKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 220 · function

```
void UPCGPreRayTraceKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

AST · строки 220–223

```
222 Вызывает OutPins.Emplace(PCGPinConstants::DefaultOutputLabel, FPCGDataTypeInfoRawBuffer::AsId())
```

<a id="sym-562612"></a>

## UPCGPreRayTraceKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 226 · function

```
bool UPCGPreRayTraceKernel::PerformStaticValidation()
```

AST · строки 226–307

```
228 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGPreRayTraceKernel::PerformStaticValidation)
230 Если (!Super::PerformStaticValidation())
232   Возвращает false
235 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetSettings());
237 Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
238   Объявляет — auto LogUnsupportedAttribute = [this](const FPCGAttributePropertyInputSelector& InputSelector) { AddStaticLogEntry(FText::Format(LOCTEXT("InvalidAttribute", "Invalid attribute '{0}', unsupported for GPU execution. Must be a basic attribute (not a property and no extra names)."), InputSelector.GetDisplayText()), EPCGKernelLogVerbosity::Error); };
243   Объявляет — auto LogUnsupportedProperty = [this](const FPCGAttributePropertyInputSelector& InputSelector) { AddStaticLogEntry(FText::Format(LOCTEXT("InvalidProperty", "Invalid property '{0}', unsupported for GPU execution. Must be '$Position'."), InputSelector.GetDisplayText()), EPCGKernelLogVerbosity::Error); };
249 Если (Settings->OriginInputAttribute.GetSelection() == EPCGAttributePropertySelection::Property && Settings->OriginInputAttribute.GetPointProperty() != EPCGPointProperties::Position)
251   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
252     Вызывает LogUnsupportedProperty(Settings->OriginInputAttribute)
254   Возвращает false
257 Если (Settings->bOverrideRayDirections && !Settings->RayDirectionAttribute.IsBasicAttribute())
259   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
260     Вызывает LogUnsupportedAttribute(Settings->RayDirectionAttribute)
262   Возвращает false
265 Если (Settings->bOverrideRayLengths && !Settings->RayLengthAttribute.IsBasicAttribute())
267   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
268     Вызывает LogUnsupportedAttribute(Settings->RayLengthAttribute)
270   Возвращает false
273 Если (Settings->RaycastMode == EPCGWorldRaycastMode::Segments)
275   Объявляет — const UPCGNode* Node = GetNode();
276   Вызывает check(Node)
278   Если (!Node->IsInputPinConnected(PCGWorldRaycastElement::Constants::Labels::EndPointsInput))
280     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
281       Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("MissingOutputPoints", "Missing connection on input pin '{0}'"), FText::FromName(PCGWorldRaycastElement::Constants::Labels::EndPointsInput)), EPCGKernelLogVerbosity::Error)
283     Возвращает false
286   Если (Settings->EndPointAttribute.GetSelection() == EPCGAttributePropertySelection::Property && Settings->EndPointAttribute.GetPointProperty() != EPCGPointProperties::Position)
288     Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
289       Вызывает LogUnsupportedProperty(Settings->EndPointAttribute)
291     Возвращает false
295 Если (Settings->CollisionShape.ShapeType != EPCGCollisionShapeType::Line)
297   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
298     Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("InvalidCollisionShape", "Invalid collision shape '{0}', unsupported for GPU execution. Must be '{1}'."), StaticEnum<EPCGCollisionShapeType>()->GetDisplayNameTextByValue((int64)Settings->CollisionShape.ShapeType), StaticEnum<EPCGCollisionShapeType>()->GetDisplayNameTextByValue((int64)EPCGCollisionShapeType::Line)), EPCGKernelLogVerbosity::Error)
303   Возвращает false
306 Возвращает true
```

<a id="sym-562613"></a>

## UPCGPreRayTraceKernel::PerformStaticValidation::__anon38278ca60202

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 239 · function

```
UPCGPreRayTraceKernel::PerformStaticValidation::__anon38278ca60202(const FPCGAttributePropertyInputSelector& InputSelector)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [this]
240 Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("InvalidAttribute", "Invalid attribute '{0}', unsupported for GPU execution. Must be a basic attribute (not a property and no extra names)."), InputSelector.GetDisplayText()), EPCGKernelLogVerbosity::Error)
```

<a id="sym-562614"></a>

## UPCGPreRayTraceKernel::PerformStaticValidation::__anon38278ca60302

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 244 · function

```
UPCGPreRayTraceKernel::PerformStaticValidation::__anon38278ca60302(const FPCGAttributePropertyInputSelector& InputSelector)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this]
245 Вызывает AddStaticLogEntry(FText::Format(LOCTEXT("InvalidProperty", "Invalid property '{0}', unsupported for GPU execution. Must be '$Position'."), InputSelector.GetDisplayText()), EPCGKernelLogVerbosity::Error)
```

<a id="sym-562615"></a>

## UPCGPreRayTraceKernel::SetIncludeEndPointsInputPin

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.cpp, строка 309 · function

```
void UPCGPreRayTraceKernel::SetIncludeEndPointsInputPin(bool bEnabled)
```

Выполняет присваивание bIncludeEndPointsInputPin из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в bIncludeEndPointsInputPin значение bEnabled
```

<a id="sym-562616"></a>

## UPCGPreRayTraceKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 19 · prototype

```
bool UPCGPreRayTraceKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562603)

Комментарий исходника

```
~Begin UPCGComputeKernel interface
```

<a id="sym-562617"></a>

## UPCGPreRayTraceKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 20 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGPreRayTraceKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562605)

<a id="sym-562618"></a>

## UPCGPreRayTraceKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 21 · prototype

```
int UPCGPreRayTraceKernel::ComputeThreadCount(const UPCGDataBinding * Binding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562606)

<a id="sym-562619"></a>

## UPCGPreRayTraceKernel::GetCookedSource

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 23 · prototype

```
FString UPCGPreRayTraceKernel::GetCookedSource(FPCGGPUCompilationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562607)

<a id="sym-562620"></a>

## UPCGPreRayTraceKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 24 · function

```
const TCHAR * UPCGPreRayTraceKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/BuiltInKernels/PCGPreRayTrace.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("/Plugin/PCG/Private/BuiltInKernels/PCGPreRayTrace.usf")
```

<a id="sym-562621"></a>

## UPCGPreRayTraceKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 25 · function

```
FString UPCGPreRayTraceKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGPreRayTraceCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("PCGPreRayTraceCS")
```

<a id="sym-562622"></a>

## UPCGPreRayTraceKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 26 · prototype

```
void UPCGPreRayTraceKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562608)

<a id="sym-562623"></a>

## UPCGPreRayTraceKernel::CreateOutputPinDataInterface

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 27 · prototype

```
UPCGComputeDataInterface * UPCGPreRayTraceKernel::CreateOutputPinDataInterface(const PCGComputeHelpers::FCreateDataInterfaceParams & InParams) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562609)

<a id="sym-562624"></a>

## UPCGPreRayTraceKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 29 · prototype

```
void UPCGPreRayTraceKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562610)

<a id="sym-562625"></a>

## UPCGPreRayTraceKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 30 · prototype

```
void UPCGPreRayTraceKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562611)

<a id="sym-562626"></a>

## UPCGPreRayTraceKernel::RequiresPostTLASBuildExecutionGroup

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 31 · function

```
bool UPCGPreRayTraceKernel::RequiresPostTLASBuildExecutionGroup() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-562627"></a>

## UPCGPreRayTraceKernel::PerformStaticValidation

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 35 · prototype

```
bool UPCGPreRayTraceKernel::PerformStaticValidation()
```

[Разбор связанной реализации](symbols-0563.md#sym-562612)

<a id="sym-562628"></a>

## UPCGPreRayTraceKernel::SetIncludeEndPointsInputPin

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGPreRayTraceKernel.h, строка 41 · prototype

```
void UPCGPreRayTraceKernel::SetIncludeEndPointsInputPin(bool bEnabled)
```

[Разбор связанной реализации](symbols-0563.md#sym-562615)

<a id="sym-562629"></a>

## UPCGSMSpawnerAnalysisKernel::ComputeNumCountersRequired

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.cpp, строка 13 · function

```
int32 UPCGSMSpawnerAnalysisKernel::ComputeNumCountersRequired(UPCGDataBinding * InBinding,TSharedPtr<const FPCGDataCollectionDesc> InInputDesc) const
```

AST · строки 13–18

```
15 Объявляет — const int32 NumValues = Super::ComputeNumCountersRequired(InBinding, InInputDesc);
16 Объявляет — const FIntVector SubCounters = InBinding->GetMaxNumCullingCells(GetCullingCellExtent());
17 Возвращает NumValues * SubCounters.X * SubCounters.Y * SubCounters.Z
```

<a id="sym-562630"></a>

## UPCGSMSpawnerAnalysisKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.cpp, строка 20 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGSMSpawnerAnalysisKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 20–51

```
22 Если (InOutputPinLabel != PCGSMSpawnerAnalysisConstants::CullingCellMinMaxPositionsPinLabel)
24   Возвращает Super::ComputeOutputBindingDataDesc(InOutputPinLabel, InBinding)
27 Вызывает check(InBinding)
29 Объявляет — const FPCGKernelPin InputKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
30 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InBinding->ComputeKernelPinDataDesc(InputKernelPin);
31 Если (!ensure(InputDesc))
33   Возвращает nullptr
36 Объявляет — int32 NumValues = 0;
37 Если (InBinding->GetAttributeId(AttributeName, EPCGKernelAttributeType::StringKey) != INDEX_NONE || InBinding->GetAttributeId(AttributeName, EPCGKernelAttributeType::Int) != INDEX_NONE)
39   Записывает в NumValues значение GetNumValues(InBinding, InputDesc)
42 Объявляет — const int32 NumCullingCellsTotal = ComputeNumCountersRequired(InBinding, InputDesc) / FMath::Max(1, NumValues);
44 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeShared();
45 Объявляет — FPCGDataDesc& CullingCellMinMaxPositionsDataDesc = OutDataDesc->GetDataDescriptionsMutable().Emplace_GetRef();
48 Записывает в CullingCellMinMaxPositionsDataDesc значение FPCGDataDesc(FPCGDataTypeInfoRawBuffer::AsId(), PCGSMSpawnerAnalysisConstants::PositionStride * FMath::Max(1, NumValues) * FMath::Max(1, NumCullingCellsTotal))
50 Возвращает OutDataDesc
```

<a id="sym-562631"></a>

## UPCGSMSpawnerAnalysisKernel::DoesOutputPinRequireZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.cpp, строка 53 · function

```
bool UPCGSMSpawnerAnalysisKernel::DoesOutputPinRequireZeroInitialization(FName InOutputPinLabel) const
```

AST · строки 53–57

```
55 Возвращает Super::DoesOutputPinRequireZeroInitialization(InOutputPinLabel) || InOutputPinLabel == PCGSMSpawnerAnalysisConstants::CullingCellMinMaxPositionsPinLabel
```

<a id="sym-562632"></a>

## UPCGSMSpawnerAnalysisKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.cpp, строка 59 · function

```
void UPCGSMSpawnerAnalysisKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

AST · строки 59–65

```
61 Вызывает Super::GetOutputPins(OutPins)
64 Вызывает OutPins.Emplace(PCGSMSpawnerAnalysisConstants::CullingCellMinMaxPositionsPinLabel, FPCGDataTypeInfoRawBuffer::AsId())
```

<a id="sym-562633"></a>

## UPCGSMSpawnerAnalysisKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.cpp, строка 68 · function

```
void UPCGSMSpawnerAnalysisKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 68–81

```
70 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
72 Объявляет — TObjectPtr<UPCGSMSpawnerAnalysisDataInterface> KernelDI = InOutContext.NewObject_AnyThread<UPCGSMSpawnerAnalysisDataInterface>(InObjectOuter);
73 Вызывает KernelDI->SetProducerKernel(this)
74 Вызывает KernelDI->SetAttributeToCountName(AttributeName)
75 Вызывает KernelDI->SetEmitPerDataCounts(bEmitPerDataCounts)
76 Вызывает KernelDI->SetOutputRawBuffer(bOutputRawBuffer)
77 Вызывает KernelDI->SetBucketingCellExtent(GetCullingCellExtent())
78 Вызывает KernelDI->SetMeshAttributeName(MeshAttributeName)
80 Вызывает OutDataInterfaces.Add(KernelDI)
```

<a id="sym-562634"></a>

## UPCGSMSpawnerAnalysisKernel::GetMeshAttributeName

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 27 · function

```
FName UPCGSMSpawnerAnalysisKernel::GetMeshAttributeName() const
```

AST · строки 27–27

```
27 Возвращает MeshAttributeName
```

<a id="sym-562635"></a>

## UPCGSMSpawnerAnalysisKernel::SetMeshAttributeName

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 29 · function

```
void UPCGSMSpawnerAnalysisKernel::SetMeshAttributeName(FName InMeshAttributeName)
```

Выполняет присваивание MeshAttributeName из InMeshAttributeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в MeshAttributeName значение InMeshAttributeName
```

<a id="sym-562636"></a>

## UPCGSMSpawnerAnalysisKernel::GetCullingCellExtent

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 31 · function

```
int32 UPCGSMSpawnerAnalysisKernel::GetCullingCellExtent() const
```

AST · строки 31–31

```
31 Возвращает CullingCellExtent
```

<a id="sym-562637"></a>

## UPCGSMSpawnerAnalysisKernel::SetCullingCellExtent

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 32 · function

```
void UPCGSMSpawnerAnalysisKernel::SetCullingCellExtent(int32 InCullingCellExtent)
```

Выполняет присваивание CullingCellExtent из InCullingCellExtent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в CullingCellExtent значение InCullingCellExtent
```

<a id="sym-562638"></a>

## UPCGSMSpawnerAnalysisKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 35 · prototype

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGSMSpawnerAnalysisKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562630)

Комментарий исходника

```
~ Begin UPCGComputeKernel Interface
```

<a id="sym-562639"></a>

## UPCGSMSpawnerAnalysisKernel::DoesOutputPinRequireZeroInitialization

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 36 · prototype

```
bool UPCGSMSpawnerAnalysisKernel::DoesOutputPinRequireZeroInitialization(FName InOutputPinLabel) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562631)

<a id="sym-562640"></a>

## UPCGSMSpawnerAnalysisKernel::GetOutputPins

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 37 · prototype

```
void UPCGSMSpawnerAnalysisKernel::GetOutputPins(TArray<FPCGPinPropertiesGPU> & OutPins) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562632)

<a id="sym-562641"></a>

## UPCGSMSpawnerAnalysisKernel::GetSourceFilePath

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 39 · function

```
const TCHAR * UPCGSMSpawnerAnalysisKernel::GetSourceFilePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/PCG/Private/BuiltInKernels/PCGSMSpawnerAnalysis.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TEXT("/Plugin/PCG/Private/BuiltInKernels/PCGSMSpawnerAnalysis.usf")
```

<a id="sym-562642"></a>

## UPCGSMSpawnerAnalysisKernel::GetEntryPoint

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 40 · function

```
FString UPCGSMSpawnerAnalysisKernel::GetEntryPoint() const
```

Возвращает результат TEXT с аргументами "PCGSMSpawnerAnalysisCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("PCGSMSpawnerAnalysisCS")
```

<a id="sym-562643"></a>

## UPCGSMSpawnerAnalysisKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 41 · prototype

```
void UPCGSMSpawnerAnalysisKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562633)

<a id="sym-562644"></a>

## UPCGSMSpawnerAnalysisKernel::ComputeNumCountersRequired

Plugins/PCG/Source/PCG/Private/Compute/BuiltInKernels/PCGSMSpawnerAnalysisKernel.h, строка 46 · prototype

```
int32 UPCGSMSpawnerAnalysisKernel::ComputeNumCountersRequired(UPCGDataBinding * InBinding,TSharedPtr<const FPCGDataCollectionDesc> InInputDesc) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562629)

Комментарий исходника

```
~ Begin UPCGAttributeAnalysisKernelBase Interface
```

<a id="sym-562645"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 16 · prototype

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoProxyForGPU,UPCGProxyForGPUData)
```

[Одноимённые определения макроса](macros.md#macro-1637)

<a id="sym-562646"></a>

## UPCGProxyForGPUData::Initialize

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 25 · function

```
void UPCGProxyForGPUData::Initialize(TSharedPtr<FPCGProxyForGPUDataCollection> InDataCollection,int InDataIndexInCollection)
```

AST · строки 25–29

```
27 Записывает в DataCollectionOnGPU значение InDataCollection
28 Записывает в DataIndexInCollection значение InDataIndexInCollection
```

<a id="sym-562647"></a>

## UPCGProxyForGPUData::AddToCrc

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 31 · function

```
void UPCGProxyForGPUData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 31–37

```
33 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
36 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-562648"></a>

## UPCGProxyForGPUData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 39 · function

```
void UPCGProxyForGPUData::ReleaseTransientResources(const TCHAR * InReason)
```

AST · строки 39–46

```
41 Ветка препроцессора — #ifdef PCG_DATA_USAGE_LOGGING
42   Вызывает UE_LOGF(LogPCG, Warning, "Releasing GPU data for '%ls' due to %ls", *GetName(), InReason ? InReason : TEXT("NOREASON"))
45 Вызывает DataCollectionOnGPU.Reset()
```

<a id="sym-562649"></a>

## UPCGProxyForGPUData::GetUnderlyingDataType

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 48 · function

```
EPCGDataType UPCGProxyForGPUData::GetUnderlyingDataType() const
```

AST · строки 48–51

```
50 Возвращает GetUnderlyingDataTypeId().AsLegacyType()
```

<a id="sym-562650"></a>

## UPCGProxyForGPUData::GetUnderlyingDataTypeId

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 53 · function

```
FPCGDataTypeBaseId UPCGProxyForGPUData::GetUnderlyingDataTypeId() const
```

AST · строки 53–64

```
55 Если (TSharedPtr<const FPCGProxyForGPUDataCollection> DataCollectionGPU = GetGPUInfo())
57   Если (const TSharedPtr<const FPCGDataCollectionDesc> DataCollectionDesc = DataCollectionGPU->GetDescription())
59     Возвращает DataCollectionDesc->GetDataDescriptions()[DataIndexInCollection].GetType().GetId()
63 Возвращает FPCGDataTypeBaseId{}
```

<a id="sym-562651"></a>

## UPCGProxyForGPUData::GetNumElements

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 66 · function

```
FIntVector4 UPCGProxyForGPUData::GetNumElements() const
```

AST · строки 66–80

```
68 Если (TSharedPtr<const FPCGProxyForGPUDataCollection> DataCollectionGPU = GetGPUInfo())
70   Если (TSharedPtr<const FPCGDataCollectionDesc> Desc = DataCollectionGPU->GetDescription())
72     Если (Desc->GetDataDescriptions().IsValidIndex(DataIndexInCollection))
74       Возвращает Desc->GetDataDescriptions()[DataIndexInCollection].GetElementCount()
79 Возвращает FIntVector4::ZeroValue
```

<a id="sym-562652"></a>

## UPCGProxyForGPUData::GetInputDataCollectionInfo

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 82 · function

```
TSharedPtr<const FPCGProxyForGPUDataCollection> UPCGProxyForGPUData::GetInputDataCollectionInfo() const
```

AST · строки 82–85

```
84 Возвращает DataCollectionOnGPU
```

<a id="sym-562653"></a>

## UPCGProxyForGPUData::GetDataIndexInCollection

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 87 · function

```
int UPCGProxyForGPUData::GetDataIndexInCollection() const
```

AST · строки 87–90

```
89 Возвращает DataIndexInCollection
```

<a id="sym-562654"></a>

## UPCGProxyForGPUData::GetElementCount

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 92 · function

```
FIntVector4 UPCGProxyForGPUData::GetElementCount() const
```

AST · строки 92–103

```
94 Если (TSharedPtr<const FPCGProxyForGPUDataCollection> DataCollectionGPU = GetGPUInfo())
96   Если (const TSharedPtr<const FPCGDataCollectionDesc> DataCollectionDesc = DataCollectionGPU->GetDescription())
98     Возвращает DataCollectionDesc->GetDataDescriptions()[DataIndexInCollection].GetElementCount()
102 Возвращает FIntVector4::ZeroValue
```

<a id="sym-562655"></a>

## UPCGProxyForGPUData::GetDescription

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 105 · function

```
bool UPCGProxyForGPUData::GetDescription(FPCGDataDesc & OutDescription) const
```

AST · строки 105–117

```
107 Если (TSharedPtr<const FPCGProxyForGPUDataCollection> DataCollectionGPU = GetGPUInfo())
109   Если (const TSharedPtr<const FPCGDataCollectionDesc> DataCollectionDesc = DataCollectionGPU->GetDescription())
111     Записывает в OutDescription значение DataCollectionDesc->GetDataDescriptions()[DataIndexInCollection]
112     Возвращает true
116 Возвращает false
```

<a id="sym-562656"></a>

## UPCGProxyForGPUData::GetCPUData

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 119 · function

```
UPCGProxyForGPUData::FReadbackResult UPCGProxyForGPUData::GetCPUData(FPCGContext * InContext) const
```

AST · строки 119–136

```
121 Объявляет — TSharedPtr<FPCGProxyForGPUDataCollection> DataOnGPU = GetGPUInfoMutable();
122 Если (!DataOnGPU)
124   Вызывает UE_LOGF(LogPCG, Error, "Data collection lost! Enabling the define PCG_DATA_USAGE_LOGGING may help to identify when resource was released.")
126   Возвращает FReadbackResult{ .bComplete = true }
129 Объявляет — FPCGTaggedData ResultData;
130 Если (!DataOnGPU->GetCPUData(InContext, DataIndexInCollection, ResultData))
132   Возвращает FReadbackResult{ .bComplete = false }
135 Возвращает FReadbackResult{ .bComplete = true, .TaggedData = MoveTemp(ResultData) }
```

<a id="sym-562657"></a>

## UPCGProxyForGPUData::GetGPUInfo

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 138 · function

```
TSharedPtr<const FPCGProxyForGPUDataCollection> UPCGProxyForGPUData::GetGPUInfo() const
```

Возвращает результат GetGPUInfoMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает GetGPUInfoMutable()
```

<a id="sym-562658"></a>

## UPCGProxyForGPUData::GetGPUInfoMutable

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 143 · function

```
TSharedPtr<FPCGProxyForGPUDataCollection> UPCGProxyForGPUData::GetGPUInfoMutable() const
```

AST · строки 143–157

```
145 Если (!DataCollectionOnGPU || !DataCollectionOnGPU->GetDescription())
147   Вызывает ensureMsgf(false, TEXT("Data %s: GPU data collection lost. Enabling the define 'PCG_DATA_USAGE_LOGGING' may help to identify when resource was released."), *GetName())
148   Возвращает nullptr
150 Иначе
150   Если (!DataCollectionOnGPU->GetDescription()->GetDataDescriptions().IsValidIndex(DataIndexInCollection))
152     Вызывает ensureMsgf(false, TEXT("Data %s: DataIndexInCollection (%d) was out of range [0, %d)."), *GetName(), DataIndexInCollection, DataCollectionOnGPU->GetDescription()->GetDataDescriptions().Num())
153     Возвращает nullptr
156 Возвращает DataCollectionOnGPU
```

<a id="sym-562659"></a>

## FPCGProxyForGPUDataCollection::FPCGProxyForGPUDataCollection

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 159 · function

```
FPCGProxyForGPUDataCollection::FPCGProxyForGPUDataCollection(TRefCountPtr<FRDGPooledBuffer> InBuffer,uint32 InBufferSizeBytes,const TSharedPtr<const FPCGDataCollectionDesc> InDescription,const TArray<FString> & InStringTable)
```

AST · строки 159–165

```
160 Инициализирует — : Buffer(InBuffer) , BufferSizeBytes(InBufferSizeBytes) , Description(InDescription) , StringTable(InStringTable)
164 Пустое тело функции.
```

<a id="sym-562660"></a>

## FPCGProxyForGPUDataCollection::GetCPUData

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 167 · function

```
bool FPCGProxyForGPUDataCollection::GetCPUData(FPCGContext * InContext,int32 InDataIndex,FPCGTaggedData & OutData)
```

AST · строки 167–289

```
169 Объявляет — PCG::TScopeLock Lock(ReadbackLock);
171 Если (bReadbackDataProcessed)
173   Записывает в OutData значение ReadbackData.IsValidIndex(InDataIndex) ? ReadbackData[InDataIndex] : FPCGTaggedData()
174   Возвращает true
177 Если (!ReadbackRequest && !bReadbackDataArrived)
179   Ветка препроцессора — #if WITH_EDITOR
180     Если (CVarWarnOnGPUReadbacks.GetValueOnAnyThread())
182       Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("PerformingReadback", "Performing readback"), InContext)
186   Записывает в ReadbackRequest значение MakeShared<FRHIGPUBufferReadback>(TEXT("FPCGProxyForGPUDataCollectionReadback"))
188   Вызывает ENQUEUE_RENDER_COMMAND(ReadbackDataCollection)([WeakThis=AsWeak(), ReadbackRequest=ReadbackRequest, Buffer=Buffer, BufferSizeBytes=BufferSizeBytes](FRHICommandListImmediate& RHICmdList) { LLM_SCOPE_BYTAG(PCG); FRDGPooledBuffer* RDGBuffer = Buffer.GetReference(); FRHIBuffer* SourceBufferRHI = Buffer->GetRHI(); RHICmdList.Transition(FRHITransitionInfo(SourceBufferRHI, ERHIAccess::Unknown, ERHIAccess::CopySrc)); ReadbackRequest->EnqueueCopy(RHICmdList, SourceBufferRHI); auto ExecuteAsync = [](auto&& RunnerFunc) -> void { if (IsInActualRenderingThread()) { AsyncTask(ENamedThreads::ActualRenderingThread, [RunnerFunc]() { RunnerFunc(RunnerFunc); }); } else { // In specific cases (Server, -onethread, etc) the RenderingThread is actually the same as the GameThread. // When this happens we want to avoid calling AsyncTask which could put us in a infinite task execution loop. // The reason is that if we are running this callback through the task graph we might stay in an executing loop until it has no tasks to execute, // since we are pushing a new task as long as our data isn't ready and we are not advancing the GameThread as we are already on the GameThread this causes a infinite task execution. // Instead delay to GameThread with ExecuteOnGameThread ExecuteOnGameThread(UE_SOURCE_LOCATION, [RunnerFunc]() { RunnerFunc(RunnerFunc); }); } }; auto RunnerFunc = [WeakThis, ReadbackRequest, BufferSizeBytes, ExecuteAsync](auto&& RunnerFunc) -> void { LLM_SCOPE_BYTAG(PCG); if (TSharedPtr<FPCGProxyForGPUDataCollection> This = WeakThis.Pin()) { if (ReadbackRequest->IsReady()) { if (void* RawData = ReadbackRequest->Lock(BufferSizeBytes)) { uint32* DataAsUint = static_cast<uint32*>(RawData); This->RawReadbackData.SetNumUninitialized(BufferSizeBytes); FMemory::Memcpy(This->RawReadbackData.GetData(), RawData, BufferSizeBytes); } ReadbackRequest->Unlock(); This->bReadbackDataArrived = true; } else { ExecuteAsync(RunnerFunc); } } }; ExecuteAsync(RunnerFunc); })
254 Если (!bReadbackDataArrived)
256   Записывает в OutData значение FPCGTaggedData()
257   Возвращает false
260 Вызывает ReadbackRequest.Reset()
262 Записывает в bReadbackDataProcessed значение true
264 Если (!RawReadbackData.IsEmpty())
266   Объявляет — FPCGDataCollection DataFromGPU;
267   Объявляет — const EPCGUnpackDataCollectionResult Result = PCGDataCollectionPackingHelpers::UnpackDataCollection(InContext, Description, RawReadbackData, /*OutputPinLabelAlias*/NAME_None, StringTable, DataFromGPU);
269   Вызывает RawReadbackData.Empty()
271   Если (Result != EPCGUnpackDataCollectionResult::Success)
273     Записывает в OutData значение FPCGTaggedData()
274     Возвращает true
277   Вызывает ReadbackData.Reset()
278   Вызывает ReadbackDataRefs.Reset()
280   Перебор — for (const FPCGTaggedData& TaggedData : DataFromGPU.TaggedData)
282     Вызывает ReadbackData.Add(TaggedData)
283     Вызывает ReadbackDataRefs.Add(TStrongObjectPtr<const UPCGData>(TaggedData.Data))
287 Записывает в OutData значение ReadbackData.IsValidIndex(InDataIndex) ? ReadbackData[InDataIndex] : FPCGTaggedData()
288 Возвращает true
```

<a id="sym-562661"></a>

## FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 189 · function

```
FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 189–251

```
188 Захват лямбды — [WeakThis=AsWeak(), ReadbackRequest=ReadbackRequest, Buffer=Buffer, BufferSizeBytes=BufferSizeBytes]
190 Вызывает LLM_SCOPE_BYTAG(PCG)
192 Объявляет — FRDGPooledBuffer* RDGBuffer = Buffer.GetReference();
194 Объявляет — FRHIBuffer* SourceBufferRHI = Buffer->GetRHI();
195 Вызывает RHICmdList.Transition(FRHITransitionInfo(SourceBufferRHI, ERHIAccess::Unknown, ERHIAccess::CopySrc))
197 Вызывает ReadbackRequest->EnqueueCopy(RHICmdList, SourceBufferRHI)
199 Объявляет — auto ExecuteAsync = [](auto&& RunnerFunc) -> void { if (IsInActualRenderingThread()) { AsyncTask(ENamedThreads::ActualRenderingThread, [RunnerFunc]() { RunnerFunc(RunnerFunc); }); } else { // In specific cases (Server, -onethread, etc) the RenderingThread is actually the same as the GameThread. // When this happens we want to avoid calling AsyncTask which could put us in a infinite task execution loop. // The reason is that if we are running this callback through the task graph we might stay in an executing loop until it has no tasks to execute, // since we are pushing a new task as long as our data isn't ready and we are not advancing the GameThread as we are already on the GameThread this causes a infinite task execution. // Instead delay to GameThread with ExecuteOnGameThread ExecuteOnGameThread(UE_SOURCE_LOCATION, [RunnerFunc]() { RunnerFunc(RunnerFunc); }); } };
222 Объявляет — auto RunnerFunc = [WeakThis, ReadbackRequest, BufferSizeBytes, ExecuteAsync](auto&& RunnerFunc) -> void { LLM_SCOPE_BYTAG(PCG); if (TSharedPtr<FPCGProxyForGPUDataCollection> This = WeakThis.Pin()) { if (ReadbackRequest->IsReady()) { if (void* RawData = ReadbackRequest->Lock(BufferSizeBytes)) { uint32* DataAsUint = static_cast<uint32*>(RawData); This->RawReadbackData.SetNumUninitialized(BufferSizeBytes); FMemory::Memcpy(This->RawReadbackData.GetData(), RawData, BufferSizeBytes); } ReadbackRequest->Unlock(); This->bReadbackDataArrived = true; } else { ExecuteAsync(RunnerFunc); } } };
249 Вызывает ExecuteAsync(RunnerFunc)
```

<a id="sym-562662"></a>

## FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10202

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 200 · function

```
void FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10202(auto&& RunnerFunc)
```

Лямбда AST · строки 200–220

```
199 Захват лямбды — []
201 Если (IsInActualRenderingThread())
203   Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [RunnerFunc]() { RunnerFunc(RunnerFunc); })
208 Иначе
215   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [RunnerFunc]() { RunnerFunc(RunnerFunc); })
```

<a id="sym-562663"></a>

## FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10202::__anon99ebf3c10302

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 204 · function

```
FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10202::__anon99ebf3c10302()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [RunnerFunc]
205 Вызывает RunnerFunc(RunnerFunc)
```

<a id="sym-562664"></a>

## FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10202::__anon99ebf3c10402

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 216 · function

```
FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10202::__anon99ebf3c10402()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [RunnerFunc]
217 Вызывает RunnerFunc(RunnerFunc)
```

<a id="sym-562665"></a>

## FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10502

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGProxyForGPUData.cpp, строка 223 · function

```
void FPCGProxyForGPUDataCollection::GetCPUData::__anon99ebf3c10102::__anon99ebf3c10502(auto&& RunnerFunc)
```

Лямбда AST · строки 223–247

```
222 Захват лямбды — [WeakThis, ReadbackRequest, BufferSizeBytes, ExecuteAsync]
224 Вызывает LLM_SCOPE_BYTAG(PCG)
226 Если (TSharedPtr<FPCGProxyForGPUDataCollection> This = WeakThis.Pin())
228   Если (ReadbackRequest->IsReady())
230     Если (void* RawData = ReadbackRequest->Lock(BufferSizeBytes))
232       Объявляет — uint32* DataAsUint = static_cast<uint32*>(RawData);
234       Вызывает This->RawReadbackData.SetNumUninitialized(BufferSizeBytes)
235       Вызывает FMemory::Memcpy(This->RawReadbackData.GetData(), RawData, BufferSizeBytes)
238     Вызывает ReadbackRequest->Unlock()
240     Записывает в This->bReadbackDataArrived значение true
242   Иначе
244     Вызывает ExecuteAsync(RunnerFunc)
```

<a id="sym-562666"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGRawBufferData.cpp, строка 9 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoRawBuffer,UPCGRawBufferData)
```

Границы Ctags · строки 9–17

```
13 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
16 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-562667"></a>

## UPCGRawBufferData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGRawBufferData.cpp, строка 19 · function

```
void UPCGRawBufferData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 19–23

```
21 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
22 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.GetAllocatedSize())
```

<a id="sym-562668"></a>

## UPCGRawBufferData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGRawBufferData.cpp, строка 25 · function

```
void UPCGRawBufferData::ReleaseTransientResources(const TCHAR * InReason)
```

AST · строки 25–30

```
27 Вызывает Super::ReleaseTransientResources(InReason)
29 Вызывает Data.Empty()
```

<a id="sym-562669"></a>

## PCGVirtualTextureCommon::FVirtualTextureLayer::Initialize

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.cpp, строка 10 · function

```
void PCGVirtualTextureCommon::FVirtualTextureLayer::Initialize(const URuntimeVirtualTexture * VirtualTexture,uint32 LayerIndex,bool bSRGB)
```

AST · строки 10–25

```
12 Вызывает Reset()
14 Если (::IsValid(VirtualTexture))
16   Если (IAllocatedVirtualTexture* AllocatedTexture = VirtualTexture->GetAllocatedVirtualTexture())
18     Если (FRHIShaderResourceView* PhysicalTextureSRV = AllocatedTexture->GetPhysicalTextureSRV(LayerIndex, bSRGB))
20       Записывает в TextureSRV значение PhysicalTextureSRV
21       Вызывает AllocatedTexture->GetPackedUniform(&TextureUniforms, LayerIndex)
```

<a id="sym-562670"></a>

## PCGVirtualTextureCommon::FVirtualTextureLayer::Reset

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.cpp, строка 27 · function

```
void PCGVirtualTextureCommon::FVirtualTextureLayer::Reset()
```

AST · строки 27–31

```
29 Записывает в TextureSRV значение nullptr
30 Записывает в TextureUniforms значение FUintVector4::ZeroValue
```

<a id="sym-562671"></a>

## PCGVirtualTextureCommon::FVirtualTextureLayer::IsValid

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.cpp, строка 33 · function

```
bool PCGVirtualTextureCommon::FVirtualTextureLayer::IsValid() const
```

Возвращает результат TextureSRV.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TextureSRV.IsValid()
```

<a id="sym-562672"></a>

## PCGVirtualTextureCommon::FVirtualTexturePageTable::Initialize

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.cpp, строка 38 · function

```
void PCGVirtualTextureCommon::FVirtualTexturePageTable::Initialize(const URuntimeVirtualTexture * VirtualTexture)
```

AST · строки 38–65

```
40 Вызывает Reset()
42 Если (::IsValid(VirtualTexture))
44   Если (IAllocatedVirtualTexture* AllocatedTexture = VirtualTexture->GetAllocatedVirtualTexture())
47     Вызывает check(AllocatedTexture->GetNumPageTableTextures() == 1)
48     Записывает в PageTableRef значение AllocatedTexture->GetPageTableTexture(0)
49     Записывает в PageTableIndirectionRef значение AllocatedTexture->GetPageTableIndirectionTexture()
51     Записывает в bIsAdaptive значение VirtualTexture->GetAdaptivePageTable()
52     Записывает в bSinglePhysicalSpace значение VirtualTexture->GetSinglePhysicalSpace()
54     Если (PageTableRef.IsValid())
56       Вызывает AllocatedTexture->GetPackedPageTableUniform(PageTableUniforms)
58       Записывает в WorldToUVParameters[0] значение VirtualTexture->GetUniformParameter(ERuntimeVirtualTextureShaderUniform_WorldToUVTransform0)
59       Записывает в WorldToUVParameters[1] значение VirtualTexture->GetUniformParameter(ERuntimeVirtualTextureShaderUniform_WorldToUVTransform1)
60       Записывает в WorldToUVParameters[2] значение VirtualTexture->GetUniformParameter(ERuntimeVirtualTextureShaderUniform_WorldToUVTransform2)
61       Записывает в WorldToUVParameters[3] значение VirtualTexture->GetUniformParameter(ERuntimeVirtualTextureShaderUniform_WorldHeightUnpack)
```

<a id="sym-562673"></a>

## PCGVirtualTextureCommon::FVirtualTexturePageTable::Reset

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.cpp, строка 67 · function

```
void PCGVirtualTextureCommon::FVirtualTexturePageTable::Reset()
```

AST · строки 67–79

```
69 Записывает в PageTableRef значение nullptr
70 Записывает в PageTableIndirectionRef значение nullptr
71 Записывает в bIsAdaptive значение false
72 Записывает в bSinglePhysicalSpace значение false
73 Записывает в PageTableUniforms[0] значение FUintVector4::ZeroValue
74 Записывает в PageTableUniforms[1] значение FUintVector4::ZeroValue
75 Записывает в WorldToUVParameters[0] значение FVector4::Zero()
76 Записывает в WorldToUVParameters[1] значение FVector4::Zero()
77 Записывает в WorldToUVParameters[2] значение FVector4::Zero()
78 Записывает в WorldToUVParameters[3] значение FVector4::Zero()
```

<a id="sym-562674"></a>

## PCGVirtualTextureCommon::FVirtualTexturePageTable::IsValid

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.cpp, строка 81 · function

```
bool PCGVirtualTextureCommon::FVirtualTexturePageTable::IsValid() const
```

AST · строки 81–90

```
84 Если (bIsAdaptive && !PageTableIndirectionRef.IsValid())
86   Возвращает false
89 Возвращает PageTableRef.IsValid()
```

<a id="sym-562675"></a>

## PCGVirtualTextureCommon::FVirtualTextureLayer::Initialize

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.h, строка 33 · prototype

```
void PCGVirtualTextureCommon::FVirtualTextureLayer::Initialize(const URuntimeVirtualTexture * VirtualTexture,uint32 LayerIndex,bool bSRGB)
```

[Разбор связанной реализации](symbols-0563.md#sym-562669)

<a id="sym-562676"></a>

## PCGVirtualTextureCommon::FVirtualTextureLayer::Reset

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.h, строка 34 · prototype

```
void PCGVirtualTextureCommon::FVirtualTextureLayer::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562670)

<a id="sym-562677"></a>

## PCGVirtualTextureCommon::FVirtualTextureLayer::IsValid

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.h, строка 35 · prototype

```
bool PCGVirtualTextureCommon::FVirtualTextureLayer::IsValid() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562671)

<a id="sym-562678"></a>

## PCGVirtualTextureCommon::FVirtualTexturePageTable::Initialize

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.h, строка 43 · prototype

```
void PCGVirtualTextureCommon::FVirtualTexturePageTable::Initialize(const URuntimeVirtualTexture * VirtualTexture)
```

[Разбор связанной реализации](symbols-0563.md#sym-562672)

<a id="sym-562679"></a>

## PCGVirtualTextureCommon::FVirtualTexturePageTable::Reset

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.h, строка 44 · prototype

```
void PCGVirtualTextureCommon::FVirtualTexturePageTable::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562673)

<a id="sym-562680"></a>

## PCGVirtualTextureCommon::FVirtualTexturePageTable::IsValid

Plugins/PCG/Source/PCG/Private/Compute/Data/PCGVirtualTextureCommon.h, строка 45 · prototype

```
bool PCGVirtualTextureCommon::FVirtualTexturePageTable::IsValid() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562674)

<a id="sym-562681"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 18 · function

```
void UPCGCountUniqueAttributeValuesDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 18–37

```
20 Объявляет — const FString Prefix(GetShaderFunctionPrefix());
22 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetAttributeToCountId")) .AddReturnType(EShaderFundamentalType::Int)
26 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetOutputCountAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
30 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetOutputValueAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
34 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetEmitPerDataCounts")) .AddReturnType(EShaderFundamentalType::Bool)
```

<a id="sym-562682"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 39 · function

```
void UPCGCountUniqueAttributeValuesDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

AST · строки 39–42

```
41 Вызывает InOutBuilder.AddNestedStruct<FPCGAttributeAnalysisCommonShaderParameters>(UID)
```

<a id="sym-562683"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 44 · function

```
void UPCGCountUniqueAttributeValuesDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 44–78

```
46 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("Prefix"), FString(GetShaderFunctionPrefix()) }, };
52 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_AttributeToCountId;\n" "int {DataInterfaceName}_OutputValueAttributeId;\n" "int {DataInterfaceName}_OutputCountAttributeId;\n" "uint {DataInterfaceName}_EmitPerDataCounts;\n" "\n" "int {Prefix}_GetAttributeToCountId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_AttributeToCountId;\n" "}\n" "\n" "int {Prefix}_GetOutputValueAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_OutputValueAttributeId;\n" "}\n" "\n" "int {Prefix}_GetOutputCountAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_OutputCountAttributeId;\n" "}\n" "\n" "bool {Prefix}_GetEmitPerDataCounts_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_EmitPerDataCounts > 0;\n" "}\n" ), TemplateArgs)
```

<a id="sym-562684"></a>

## UPCGCountUniqueAttributeValuesDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 80 · function

```
UComputeDataProvider * UPCGCountUniqueAttributeValuesDataInterface::CreateDataProvider() const
```

AST · строки 80–83

```
82 Возвращает NewObject<UPCGCountUniqueAttributeValuesDataProvider>()
```

<a id="sym-562685"></a>

## UPCGCountUniqueAttributeValuesDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 85 · function

```
void UPCGCountUniqueAttributeValuesDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 85–96

```
87 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCountUniqueAttributeValuesDataProvider::Initialize)
89 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
91 Объявляет — const UPCGCountUniqueAttributeValuesDataInterface* DataInterface = CastChecked<UPCGCountUniqueAttributeValuesDataInterface>(InDataInterface);
93 Записывает в AttributeToCountName значение DataInterface->GetAttributeToCountName()
94 Записывает в bEmitPerDataCounts значение DataInterface->GetEmitPerDataCounts()
95 Записывает в bOutputRawBuffer значение DataInterface->GetOutputRawBuffer()
```

<a id="sym-562686"></a>

## UPCGCountUniqueAttributeValuesDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 98 · function

```
bool UPCGCountUniqueAttributeValuesDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 98–123

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCountUniqueAttributeValuesDataProvider::PrepareForExecute_GameThread)
101 Вызывает check(InBinding)
103 Если (!Super::PrepareForExecute_GameThread(InBinding))
105   Возвращает false
108 Если (!bOutputRawBuffer)
110   Записывает в OutputValueAttributeId значение InBinding->GetAttributeId(PCGAttributeAnalysisKernelConstants::ValueAttributeName, EPCGKernelAttributeType::Int)
111   Вызывает check(OutputValueAttributeId != -1)
112   Записывает в OutputCountAttributeId значение InBinding->GetAttributeId(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName, EPCGKernelAttributeType::Int)
113   Вызывает check(OutputCountAttributeId != -1)
116 Записывает в AttributeToCountId значение InBinding->GetAttributeId(AttributeToCountName, EPCGKernelAttributeType::StringKey)
117 Если (AttributeToCountId == INDEX_NONE)
119   Записывает в AttributeToCountId значение InBinding->GetAttributeId(AttributeToCountName, EPCGKernelAttributeType::Int)
122 Возвращает true
```

<a id="sym-562687"></a>

## UPCGCountUniqueAttributeValuesDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 125 · function

```
FComputeDataProviderRenderProxy * UPCGCountUniqueAttributeValuesDataProvider::GetRenderProxy()
```

AST · строки 125–136

```
127 Объявляет — FPCGAttributeAnalysisCommonDispatchData Data = { .AttributeToCountId = AttributeToCountId, .OutputValueAttributeId = OutputValueAttributeId, .OutputCountAttributeId = OutputCountAttributeId, .bEmitPerDataCounts = bEmitPerDataCounts, };
135 Возвращает new FPCGCountUniqueAttributeValuesProviderProxy(Data)
```

<a id="sym-562688"></a>

## UPCGCountUniqueAttributeValuesDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 138 · function

```
void UPCGCountUniqueAttributeValuesDataProvider::Reset()
```

AST · строки 138–148

```
140 Записывает в AttributeToCountName значение NAME_None
141 Записывает в AttributeToCountId значение INDEX_NONE
142 Записывает в OutputValueAttributeId значение INDEX_NONE
143 Записывает в OutputCountAttributeId значение INDEX_NONE
144 Записывает в bEmitPerDataCounts значение true
145 Записывает в bOutputRawBuffer значение false
147 Вызывает Super::Reset()
```

<a id="sym-562689"></a>

## FPCGCountUniqueAttributeValuesProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 150 · function

```
bool FPCGCountUniqueAttributeValuesProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 150–153

```
152 Возвращает (InValidationData.ParameterStructSize == sizeof(FParameters))
```

<a id="sym-562690"></a>

## FPCGCountUniqueAttributeValuesProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.cpp, строка 155 · function

```
void FPCGCountUniqueAttributeValuesProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 155–162

```
157 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
158 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
160   Вызывает PCGAttributeAnalysis::WriteCommonDispatchParameters(ParameterArray[InvocationIndex], Data)
```

<a id="sym-562691"></a>

## PCGAttributeAnalysis::WriteCommonDispatchParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 37 · function

```
void PCGAttributeAnalysis::WriteCommonDispatchParameters(TParameters & Params,const FPCGAttributeAnalysisCommonDispatchData & Data)
```

AST · строки 37–43

```
39 Записывает в Params.AttributeToCountId значение Data.AttributeToCountId
40 Записывает в Params.OutputValueAttributeId значение Data.OutputValueAttributeId
41 Записывает в Params.OutputCountAttributeId значение Data.OutputCountAttributeId
42 Записывает в Params.EmitPerDataCounts значение Data.bEmitPerDataCounts ? 1u : 0u
```

<a id="sym-562692"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 59 · function

```
TCHAR const * UPCGCountUniqueAttributeValuesDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGCountUniqueAttributeValues". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает TEXT("PCGCountUniqueAttributeValues")
```

<a id="sym-562693"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 60 · prototype

```
void UPCGCountUniqueAttributeValuesDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562681)

<a id="sym-562694"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 61 · prototype

```
void UPCGCountUniqueAttributeValuesDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562682)

<a id="sym-562695"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 62 · prototype

```
void UPCGCountUniqueAttributeValuesDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562683)

<a id="sym-562696"></a>

## UPCGCountUniqueAttributeValuesDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 63 · prototype

```
UComputeDataProvider * UPCGCountUniqueAttributeValuesDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562684)

<a id="sym-562697"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetAttributeToCountName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 66 · function

```
FName UPCGCountUniqueAttributeValuesDataInterface::GetAttributeToCountName() const
```

AST · строки 66–66

```
66 Возвращает AttributeToCountName
```

<a id="sym-562698"></a>

## UPCGCountUniqueAttributeValuesDataInterface::SetAttributeToCountName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 67 · function

```
void UPCGCountUniqueAttributeValuesDataInterface::SetAttributeToCountName(FName InAttributeToCountName)
```

Выполняет присваивание AttributeToCountName из InAttributeToCountName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в AttributeToCountName значение InAttributeToCountName
```

<a id="sym-562699"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetEmitPerDataCounts

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 69 · function

```
bool UPCGCountUniqueAttributeValuesDataInterface::GetEmitPerDataCounts() const
```

AST · строки 69–69

```
69 Возвращает bEmitPerDataCounts
```

<a id="sym-562700"></a>

## UPCGCountUniqueAttributeValuesDataInterface::SetEmitPerDataCounts

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 70 · function

```
void UPCGCountUniqueAttributeValuesDataInterface::SetEmitPerDataCounts(bool bInEmitPerDataCounts)
```

Выполняет присваивание bEmitPerDataCounts из bInEmitPerDataCounts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в bEmitPerDataCounts значение bInEmitPerDataCounts
```

<a id="sym-562701"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetOutputRawBuffer

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 72 · function

```
bool UPCGCountUniqueAttributeValuesDataInterface::GetOutputRawBuffer() const
```

AST · строки 72–72

```
72 Возвращает bOutputRawBuffer
```

<a id="sym-562702"></a>

## UPCGCountUniqueAttributeValuesDataInterface::SetOutputRawBuffer

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 73 · function

```
void UPCGCountUniqueAttributeValuesDataInterface::SetOutputRawBuffer(bool bInOutputRawBuffer)
```

Выполняет присваивание bOutputRawBuffer из bInOutputRawBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в bOutputRawBuffer значение bInOutputRawBuffer
```

<a id="sym-562703"></a>

## UPCGCountUniqueAttributeValuesDataInterface::GetShaderFunctionPrefix

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 77 · function

```
const TCHAR * UPCGCountUniqueAttributeValuesDataInterface::GetShaderFunctionPrefix() const
```

Возвращает результат TEXT с аргументами "CountUniqueValues". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TEXT("CountUniqueValues")
```

<a id="sym-562704"></a>

## UPCGCountUniqueAttributeValuesDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 97 · prototype

```
bool UPCGCountUniqueAttributeValuesDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562686)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562705"></a>

## UPCGCountUniqueAttributeValuesDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 101 · prototype

```
void UPCGCountUniqueAttributeValuesDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0563.md#sym-562685)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562706"></a>

## UPCGCountUniqueAttributeValuesDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 102 · prototype

```
FComputeDataProviderRenderProxy * UPCGCountUniqueAttributeValuesDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562687)

<a id="sym-562707"></a>

## UPCGCountUniqueAttributeValuesDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 103 · prototype

```
void UPCGCountUniqueAttributeValuesDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562688)

<a id="sym-562708"></a>

## FPCGCountUniqueAttributeValuesProviderProxy::FPCGCountUniqueAttributeValuesProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 124 · function

```
FPCGCountUniqueAttributeValuesProviderProxy::FPCGCountUniqueAttributeValuesProviderProxy(FPCGAttributeAnalysisCommonDispatchData InData)
```

AST · строки 124–126

```
125 Инициализирует — : Data(InData)
126 Пустое тело функции.
```

<a id="sym-562709"></a>

## FPCGCountUniqueAttributeValuesProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 129 · prototype

```
bool FPCGCountUniqueAttributeValuesProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562689)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562710"></a>

## FPCGCountUniqueAttributeValuesProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGCountUniqueAttributeValuesDataInterface.h, строка 130 · prototype

```
void FPCGCountUniqueAttributeValuesProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562690)

<a id="sym-562711"></a>

## UPCGDataNumDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 18 · function

```
void UPCGDataNumDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 18–23

```
20 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("DataNum_GetOutputAttributeId")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Int))
```

<a id="sym-562712"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 26 · function

```
FPCGDataNumDataInterfaceParameters, SHADER_PARAMETER(int32,OutputAttributeId)
```

Границы Ctags · строки 26–32

```
31 Вызывает InOutBuilder.AddNestedStruct<FPCGDataNumDataInterfaceParameters>(UID)
```

<a id="sym-562713"></a>

## UPCGDataNumDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 34 · function

```
void UPCGDataNumDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 34–46

```
36 Объявляет — const TMap<FString, FStringFormatArg> DataNumArgs = {{TEXT("DataInterfaceName"), InDataInterfaceName}};
38 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_OutputAttributeId;\n" "\n" "int DataNum_GetOutputAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_OutputAttributeId;\n" "}\n" ), DataNumArgs)
```

<a id="sym-562714"></a>

## UPCGDataNumDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 48 · function

```
UComputeDataProvider * UPCGDataNumDataInterface::CreateDataProvider() const
```

AST · строки 48–51

```
50 Возвращает NewObject<UPCGDataNumDataProvider>()
```

<a id="sym-562715"></a>

## UPCGDataNumDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 53 · function

```
void UPCGDataNumDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,const uint64 InInputMask,const uint64 InOutputMask)
```

AST · строки 53–61

```
55 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataNumDataProvider::Initialize)
57 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
59 Объявляет — const UPCGDataNumSettings* Settings = CastChecked<UPCGDataNumSettings>(GetProducerKernel()->GetSettings());
60 Записывает в OutputAttributeName значение Settings->OutputAttributeName
```

<a id="sym-562716"></a>

## UPCGDataNumDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 63 · function

```
FComputeDataProviderRenderProxy * UPCGDataNumDataProvider::GetRenderProxy()
```

AST · строки 63–68

```
65 Объявляет — FPCGDataNumDataProviderProxy::FDataNumData_RenderThread ProxyData;
66 Записывает в ProxyData.OutputAttributeId значение OutputAttributeId
67 Возвращает new FPCGDataNumDataProviderProxy(std::move(ProxyData))
```

<a id="sym-562717"></a>

## UPCGDataNumDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 70 · function

```
bool UPCGDataNumDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 70–84

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGDataNumDataProvider::PrepareForExecute_GameThread)
73 Вызывает check(InBinding)
75 Если (!Super::PrepareForExecute_GameThread(InBinding))
77   Возвращает false
80 Записывает в OutputAttributeId значение InBinding->GetAttributeId(OutputAttributeName, EPCGKernelAttributeType::Int)
81 Вызывает check(OutputAttributeId != INDEX_NONE)
83 Возвращает true
```

<a id="sym-562718"></a>

## UPCGDataNumDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 86 · function

```
void UPCGDataNumDataProvider::Reset()
```

AST · строки 86–92

```
88 Вызывает Super::Reset()
90 Записывает в OutputAttributeName значение NAME_None
91 Записывает в OutputAttributeId значение INDEX_NONE
```

<a id="sym-562719"></a>

## FPCGDataNumDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 94 · function

```
bool FPCGDataNumDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 94–97

```
96 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562720"></a>

## FPCGDataNumDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.cpp, строка 99 · function

```
void FPCGDataNumDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 99–108

```
101 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
103 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
105   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
106   Записывает в Parameters.OutputAttributeId значение Data.OutputAttributeId
```

<a id="sym-562721"></a>

## UPCGDataNumDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 20 · function

```
TCHAR const * UPCGDataNumDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGDataNum". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("PCGDataNum")
```

<a id="sym-562722"></a>

## UPCGDataNumDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 21 · prototype

```
void UPCGDataNumDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562711)

<a id="sym-562723"></a>

## UPCGDataNumDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 22 · prototype

```
void UPCGDataNumDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562724"></a>

## UPCGDataNumDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 23 · prototype

```
void UPCGDataNumDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562713)

<a id="sym-562725"></a>

## UPCGDataNumDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 24 · prototype

```
UComputeDataProvider * UPCGDataNumDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562714)

<a id="sym-562726"></a>

## UPCGDataNumDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 35 · prototype

```
void UPCGDataNumDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0563.md#sym-562715)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562727"></a>

## UPCGDataNumDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 36 · prototype

```
FComputeDataProviderRenderProxy * UPCGDataNumDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562716)

<a id="sym-562728"></a>

## UPCGDataNumDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 37 · prototype

```
bool UPCGDataNumDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562717)

<a id="sym-562729"></a>

## UPCGDataNumDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 38 · prototype

```
void UPCGDataNumDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562718)

<a id="sym-562730"></a>

## FPCGDataNumDataProviderProxy::FPCGDataNumDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 53 · function

```
FPCGDataNumDataProviderProxy::FPCGDataNumDataProviderProxy(FDataNumData_RenderThread InData)
```

AST · строки 53–54

```
54 Инициализирует — : Data(MoveTemp(InData))
54 Пустое тело функции.
```

<a id="sym-562731"></a>

## FPCGDataNumDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 57 · prototype

```
bool FPCGDataNumDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562719)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562732"></a>

## FPCGDataNumDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGDataNumDataInterface.h, строка 58 · prototype

```
void FPCGDataNumDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562720)

<a id="sym-562733"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 28 · function

```
void UPCGSMSpawnerAnalysisDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 28–63

```
30 Вызывает Super::GetSupportedInputs(OutFunctions)
32 Объявляет — const FString Prefix(GetShaderFunctionPrefix());
34 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3)
38 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetBoundsExtent")) .AddReturnType(EShaderFundamentalType::Float, 3)
42 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetCullingCellExtent")) .AddReturnType(EShaderFundamentalType::Float)
46 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetNumCullingCells")) .AddReturnType(EShaderFundamentalType::Int, 3)
50 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetNumCullingCellsTotal")) .AddReturnType(EShaderFundamentalType::Int)
54 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetMeshBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3) // Local bounds min .AddParam(EShaderFundamentalType::Uint)
59 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(Prefix + TEXT("_GetMeshBoundsMax")) .AddReturnType(EShaderFundamentalType::Float, 3) // Local bounds max .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-562734"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 66 · function

```
FPCGSMSpawnerAnalysisDataInterfaceParameters, SHADER_PARAMETER(int32,AttributeToCountId)
```

Границы Ctags · строки 66–81

```
80 Вызывает InOutBuilder.AddNestedStruct<FPCGSMSpawnerAnalysisDataInterfaceParameters>(UID)
```

<a id="sym-562735"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 83 · function

```
void UPCGSMSpawnerAnalysisDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 83–136

```
85 Вызывает Super::GetHLSL(OutHLSL, InDataInterfaceName)
87 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("Prefix"), FString(GetShaderFunctionPrefix()) }, };
93 Обновляет OutHLSL операцией += с FString::Format(TEXT( "float3 {DataInterfaceName}_BoundsMin;\n" "float3 {DataInterfaceName}_BoundsExtent;\n" "float {DataInterfaceName}_CullingCellExtent;\n" "int3 {DataInterfaceName}_NumCullingCells;\n" "StructuredBuffer<float4> {DataInterfaceName}_MeshBoundsMin;\n" "StructuredBuffer<float4> {DataInterfaceName}_MeshBoundsMax;\n" "\n" "float3 {Prefix}_GetBoundsMin_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_BoundsMin;\n" "}\n" "\n" "float3 {Prefix}_GetBoundsExtent_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_BoundsExtent;\n" "}\n" "\n" "float {Prefix}_GetCullingCellExtent_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_CullingCellExtent;\n" "}\n" "\n" "int3 {Prefix}_GetNumCullingCells_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumCullingCells;\n" "}\n" "\n" "int {Prefix}_GetNumCullingCellsTotal_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumCullingCells.x * {DataInterfaceName}_NumCullingCells.y * {DataInterfaceName}_NumCullingCells.z;\n" "}\n" "\n" "float3 {Prefix}_GetMeshBoundsMin_{DataInterfaceName}(uint InAttributeValue)\n" "{\n" "	return {DataInterfaceName}_MeshBoundsMin[InAttributeValue].xyz;\n" "}\n" "\n" "float3 {Prefix}_GetMeshBoundsMax_{DataInterfaceName}(uint InAttributeValue)\n" "{\n" "	return {DataInterfaceName}_MeshBoundsMax[InAttributeValue].xyz;\n" "}\n" ), TemplateArgs)
```

<a id="sym-562736"></a>

## UPCGSMSpawnerAnalysisDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 138 · function

```
UComputeDataProvider * UPCGSMSpawnerAnalysisDataInterface::CreateDataProvider() const
```

AST · строки 138–141

```
140 Возвращает NewObject<UPCGSMSpawnerAnalysisDataProvider>()
```

<a id="sym-562737"></a>

## UPCGSMSpawnerAnalysisDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 143 · function

```
void UPCGSMSpawnerAnalysisDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 143–159

```
145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSMSpawnerAnalysisDataProvider::Initialize)
147 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
149 Объявляет — const UPCGSMSpawnerAnalysisDataInterface* DataInterface = CastChecked<UPCGSMSpawnerAnalysisDataInterface>(InDataInterface);
151 Записывает в MeshAttributeName значение DataInterface->GetMeshAttributeName()
153 Объявляет — UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
154 Записывает в BoundsMin значение FVector3f(Binding->GetExecutionSource()->GetExecutionState().GetBounds().Min)
155 Записывает в BoundsExtent значение FVector3f(Binding->GetExecutionSource()->GetExecutionState().GetBounds().GetSize())
157 Записывает в NumCullingCells значение Binding->GetMaxNumCullingCells(DataInterface->GetBucketingCellExtent())
158 Записывает в CullingCellExtent значение static_cast<double>(DataInterface->GetBucketingCellExtent())
```

<a id="sym-562738"></a>

## UPCGSMSpawnerAnalysisDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 161 · function

```
bool UPCGSMSpawnerAnalysisDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 161–184

```
163 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSMSpawnerAnalysisDataProvider::PerformPreExecuteReadbacks_GameThread)
164 Вызывает check(InBinding)
166 Если (!Super::PerformPreExecuteReadbacks_GameThread(InBinding))
168   Возвращает false
171 Если (MeshAttributeName.IsNone())
174   Возвращает true
177 Если (UniqueValueTableDataIndex == INDEX_NONE)
179   Записывает в UniqueValueTableDataIndex значение GetProducerKernel() ? InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGAttributeAnalysisKernelConstants::UniqueValueTablePinLabel) : INDEX_NONE
183 Возвращает UniqueValueTableDataIndex == INDEX_NONE || InBinding->ReadbackInputDataToCPU(UniqueValueTableDataIndex)
```

<a id="sym-562739"></a>

## UPCGSMSpawnerAnalysisDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 186 · function

```
bool UPCGSMSpawnerAnalysisDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 186–327

```
188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSMSpawnerAnalysisDataProvider::PrepareForExecute_GameThread)
189 Вызывает check(InBinding)
191 Если (!Super::PrepareForExecute_GameThread(InBinding))
193   Возвращает false
199 Если (!MeshAttributeName.IsNone() && UniqueValueTableDataIndex != INDEX_NONE)
202   Если (!bMeshPathsCreated)
204     Объявляет — const bool bIndexValid = InBinding->GetInputDataCollection().TaggedData.IsValidIndex(UniqueValueTableDataIndex);
205     Объявляет — const UPCGParamData* PrimitiveData = bIndexValid ? Cast<UPCGParamData>(InBinding->GetInputDataCollection().TaggedData[UniqueValueTableDataIndex].Data) : nullptr;
206     Объявляет — const UPCGMetadata* PrimitiveMetadata = PrimitiveData ? PrimitiveData->ConstMetadata() : nullptr;
208     Если (const FPCGMetadataAttributeBase* MeshAttributeBase = PrimitiveMetadata ? PrimitiveMetadata->GetConstAttribute(MeshAttributeName) : nullptr)
210       Объявляет — const bool bIsSoftObjectPath = MeshAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftObjectPath>::Id;
211       Объявляет — const bool bIsString = MeshAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id;
213       Если (bIsSoftObjectPath || bIsString)
215         Объявляет — const FPCGMetadataAttribute<FSoftObjectPath>* SOPAttr = bIsSoftObjectPath ? static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(MeshAttributeBase) : nullptr;
216         Объявляет — const FPCGMetadataAttribute<FString>* StringAttr = bIsString ? static_cast<const FPCGMetadataAttribute<FString>*>(MeshAttributeBase) : nullptr;
218         Объявляет — const int32 NumElements = PrimitiveMetadata->GetItemCountForChild();
219         Вызывает MeshPaths.SetNum(NumElements)
221         Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
223           Объявляет — const PCGMetadataValueKey ValueKey = MeshAttributeBase->GetValueKey(ElementIndex);
224           Записывает в MeshPaths[ElementIndex] значение SOPAttr ? SOPAttr->GetValue(ValueKey) : FSoftObjectPath(StringAttr->GetValue(ValueKey))
229     Записывает в bMeshPathsCreated значение true
232 Иначе
232   Если (MeshAttributeName.IsNone() && AttributeToCountId != INDEX_NONE)
235     Если (!bMeshPathsCreated)
237       Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
239       Если (InputDesc)
241         Объявляет — TArray<int32> UniqueKeys;
242         Вызывает InputDesc->GetUniqueStringKeyValues(AttributeToCountId, UniqueKeys)
244         Если (!UniqueKeys.IsEmpty())
246           Объявляет — const int32* MaxKeyValue = Algo::MaxElement(UniqueKeys);
247           Вызывает MeshPaths.SetNum(*MaxKeyValue + 1)
249           Объявляет — const TArray<FString>& StringTable = InBinding->GetStringTable();
250           Перебор — for (int32 Key : UniqueKeys)
252             Если (StringTable.IsValidIndex(Key))
254               Записывает в MeshPaths[Key] значение FSoftObjectPath(StringTable[Key])
260       Записывает в bMeshPathsCreated значение true
265 Если (bMeshPathsCreated && !bMeshBoundsLoaded && !LoadHandle)
267   Объявляет — TSet<FSoftObjectPath> UniquePaths;
268   Вызывает UniquePaths.Reserve(MeshPaths.Num())
269   Перебор — for (const FSoftObjectPath& Path : MeshPaths)
271     Если (!Path.IsNull())
273       Вызывает UniquePaths.Add(Path)
276   Объявляет — TArray<FSoftObjectPath> PathsToLoad = UniquePaths.Array();
278   Если (!PathsToLoad.IsEmpty())
280     Записывает в LoadHandle значение UAssetManager::Get().GetStreamableManager().RequestAsyncLoad(MoveTemp(PathsToLoad))
285 Если (bMeshPathsCreated && !bMeshBoundsLoaded)
287   Если (LoadHandle && !LoadHandle->HasLoadCompleted())
289     Возвращает false
292   Объявляет — const int32 NumMeshes = MeshPaths.Num();
295   Объявляет — TMap<FSoftObjectPath, FBox> BoundsCache;
296   Вызывает BoundsCache.Reserve(NumMeshes)
297   Перебор — for (const FSoftObjectPath& Path : MeshPaths)
299     Если (!Path.IsNull() && !BoundsCache.Contains(Path))
301       Объявляет — const UStaticMesh* Mesh = Cast<UStaticMesh>(Path.ResolveObject());
302       Вызывает BoundsCache.Add(Path, Mesh ? Mesh->GetBounds().GetBox() : FBox(EForceInit::ForceInit))
306   Вызывает MeshBoundsMin.SetNumUninitialized(NumMeshes)
307   Вызывает MeshBoundsMax.SetNumUninitialized(NumMeshes)
308   Цикл — for (int32 Index = 0; Index < NumMeshes; ++Index)
310     Если (const FBox* FoundBounds = BoundsCache.Find(MeshPaths[Index]); FoundBounds && FoundBounds->IsValid)
312       Записывает в MeshBoundsMin[Index] значение FVector4f((float)FoundBounds->Min.X, (float)FoundBounds->Min.Y, (float)FoundBounds->Min.Z, /*Unused*/0.0f)
313       Записывает в MeshBoundsMax[Index] значение FVector4f((float)FoundBounds->Max.X, (float)FoundBounds->Max.Y, (float)FoundBounds->Max.Z, /*Unused*/0.0f)
315     Иначе
317       Записывает в MeshBoundsMin[Index] значение FVector4f::Zero()
318       Записывает в MeshBoundsMax[Index] значение FVector4f::Zero()
322   Записывает в bMeshBoundsLoaded значение true
323   Вызывает LoadHandle.Reset()
326 Возвращает true
```

<a id="sym-562740"></a>

## UPCGSMSpawnerAnalysisDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 329 · function

```
FComputeDataProviderRenderProxy * UPCGSMSpawnerAnalysisDataProvider::GetRenderProxy()
```

AST · строки 329–349

```
331 Объявляет — FPCGSMSpawnerAnalysisProviderProxy::FSMSpawnerAnalysisData_RenderThread Data = { .Common = { .AttributeToCountId = AttributeToCountId, .OutputValueAttributeId = OutputValueAttributeId, .OutputCountAttributeId = OutputCountAttributeId, .bEmitPerDataCounts = bEmitPerDataCounts, }, .BoundsMin = BoundsMin, .BoundsExtent = BoundsExtent, .CullingCellExtent = static_cast<float>(CullingCellExtent), .NumCullingCells = NumCullingCells, .MeshBoundsMin = MeshBoundsMin, .MeshBoundsMax = MeshBoundsMax, };
348 Возвращает new FPCGSMSpawnerAnalysisProviderProxy(MoveTemp(Data))
```

<a id="sym-562741"></a>

## UPCGSMSpawnerAnalysisDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 351 · function

```
void UPCGSMSpawnerAnalysisDataProvider::Reset()
```

AST · строки 351–367

```
353 Записывает в BoundsMin значение FVector3f::ZeroVector
354 Записывает в BoundsExtent значение FVector3f::ZeroVector
355 Записывает в NumCullingCells значение FIntVector()
356 Записывает в CullingCellExtent значение 0.0
357 Записывает в MeshAttributeName значение NAME_None
358 Записывает в UniqueValueTableDataIndex значение INDEX_NONE
359 Вызывает MeshPaths.Reset()
360 Вызывает MeshBoundsMin.Reset()
361 Вызывает MeshBoundsMax.Reset()
362 Вызывает LoadHandle.Reset()
363 Записывает в bMeshPathsCreated значение false
364 Записывает в bMeshBoundsLoaded значение false
366 Вызывает Super::Reset()
```

<a id="sym-562742"></a>

## FPCGSMSpawnerAnalysisProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 369 · function

```
bool FPCGSMSpawnerAnalysisProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 369–372

```
371 Возвращает (InValidationData.ParameterStructSize == sizeof(FParameters))
```

<a id="sym-562743"></a>

## FPCGSMSpawnerAnalysisProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 374 · function

```
void FPCGSMSpawnerAnalysisProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 374–402

```
376 Записывает в MeshBoundsMin значение MoveTemp(Data.MeshBoundsMin)
377 Записывает в MeshBoundsMax значение MoveTemp(Data.MeshBoundsMax)
379 Если (!MeshBoundsMin.IsEmpty())
381   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(MeshBoundsMin.GetTypeSize(), MeshBoundsMin.Num());
382   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGSMSpawnerAnalysis_MeshBoundsMin"));
383   Записывает в MeshBoundsMinBufferSRV значение GraphBuilder.CreateSRV(Buffer)
384   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(MeshBoundsMin))
386 Иначе
388   Записывает в MeshBoundsMinBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, MeshBoundsMin.GetTypeSize())))
391 Если (!MeshBoundsMax.IsEmpty())
393   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(MeshBoundsMax.GetTypeSize(), MeshBoundsMax.Num());
394   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGSMSpawnerAnalysis_MeshBoundsMax"));
395   Записывает в MeshBoundsMaxBufferSRV значение GraphBuilder.CreateSRV(Buffer)
396   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(MeshBoundsMax))
398 Иначе
400   Записывает в MeshBoundsMaxBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, MeshBoundsMax.GetTypeSize())))
```

<a id="sym-562744"></a>

## FPCGSMSpawnerAnalysisProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.cpp, строка 404 · function

```
void FPCGSMSpawnerAnalysisProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 404–420

```
406 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
407 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
409   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
411   Вызывает PCGAttributeAnalysis::WriteCommonDispatchParameters(Parameters, Data.Common)
413   Записывает в Parameters.BoundsMin значение Data.BoundsMin
414   Записывает в Parameters.BoundsExtent значение Data.BoundsExtent
415   Записывает в Parameters.CullingCellExtent значение Data.CullingCellExtent
416   Записывает в Parameters.NumCullingCells значение Data.NumCullingCells
417   Записывает в Parameters.MeshBoundsMin значение MeshBoundsMinBufferSRV
418   Записывает в Parameters.MeshBoundsMax значение MeshBoundsMaxBufferSRV
```

<a id="sym-562745"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 20 · function

```
TCHAR const * UPCGSMSpawnerAnalysisDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGSMSpawnerAnalysis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("PCGSMSpawnerAnalysis")
```

<a id="sym-562746"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 21 · prototype

```
void UPCGSMSpawnerAnalysisDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562733)

<a id="sym-562747"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 22 · prototype

```
void UPCGSMSpawnerAnalysisDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562748"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 23 · prototype

```
void UPCGSMSpawnerAnalysisDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562735)

<a id="sym-562749"></a>

## UPCGSMSpawnerAnalysisDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 24 · prototype

```
UComputeDataProvider * UPCGSMSpawnerAnalysisDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562736)

<a id="sym-562750"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetBucketingCellExtent

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 27 · function

```
int32 UPCGSMSpawnerAnalysisDataInterface::GetBucketingCellExtent() const
```

AST · строки 27–27

```
27 Возвращает BucketingCellExtent
```

<a id="sym-562751"></a>

## UPCGSMSpawnerAnalysisDataInterface::SetBucketingCellExtent

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 28 · function

```
void UPCGSMSpawnerAnalysisDataInterface::SetBucketingCellExtent(int32 InGrid)
```

Выполняет присваивание BucketingCellExtent из InGrid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в BucketingCellExtent значение InGrid
```

<a id="sym-562752"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetMeshAttributeName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 30 · function

```
FName UPCGSMSpawnerAnalysisDataInterface::GetMeshAttributeName() const
```

AST · строки 30–30

```
30 Возвращает MeshAttributeName
```

<a id="sym-562753"></a>

## UPCGSMSpawnerAnalysisDataInterface::SetMeshAttributeName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 32 · function

```
void UPCGSMSpawnerAnalysisDataInterface::SetMeshAttributeName(FName InMeshAttributeName)
```

Выполняет присваивание MeshAttributeName из InMeshAttributeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в MeshAttributeName значение InMeshAttributeName
```

<a id="sym-562754"></a>

## UPCGSMSpawnerAnalysisDataInterface::GetShaderFunctionPrefix

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 35 · function

```
const TCHAR * UPCGSMSpawnerAnalysisDataInterface::GetShaderFunctionPrefix() const
```

Возвращает результат TEXT с аргументами "SMSpawnerAnalysis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("SMSpawnerAnalysis")
```

<a id="sym-562755"></a>

## UPCGSMSpawnerAnalysisDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 53 · prototype

```
bool UPCGSMSpawnerAnalysisDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562738)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562756"></a>

## UPCGSMSpawnerAnalysisDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 54 · prototype

```
bool UPCGSMSpawnerAnalysisDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562739)

<a id="sym-562757"></a>

## UPCGSMSpawnerAnalysisDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 58 · prototype

```
void UPCGSMSpawnerAnalysisDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0563.md#sym-562737)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562758"></a>

## UPCGSMSpawnerAnalysisDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 59 · prototype

```
FComputeDataProviderRenderProxy * UPCGSMSpawnerAnalysisDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562740)

<a id="sym-562759"></a>

## UPCGSMSpawnerAnalysisDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 60 · prototype

```
void UPCGSMSpawnerAnalysisDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562741)

<a id="sym-562760"></a>

## FPCGSMSpawnerAnalysisProviderProxy::FPCGSMSpawnerAnalysisProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 105 · function

```
FPCGSMSpawnerAnalysisProviderProxy::FPCGSMSpawnerAnalysisProviderProxy(FSMSpawnerAnalysisData_RenderThread InData)
```

AST · строки 105–107

```
106 Инициализирует — : Data(MoveTemp(InData))
107 Пустое тело функции.
```

<a id="sym-562761"></a>

## FPCGSMSpawnerAnalysisProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 110 · prototype

```
bool FPCGSMSpawnerAnalysisProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562742)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562762"></a>

## FPCGSMSpawnerAnalysisProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 111 · prototype

```
void FPCGSMSpawnerAnalysisProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562743)

<a id="sym-562763"></a>

## FPCGSMSpawnerAnalysisProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/BuiltInKernels/PCGSMSpawnerAnalysisDataInterface.h, строка 112 · prototype

```
void FPCGSMSpawnerAnalysisProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562744)

<a id="sym-562764"></a>

## UPCGCopyPointsAnalysisDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 22 · function

```
void UPCGCopyPointsAnalysisDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 22–33

```
24 Вызывает Super::GetSupportedInputs(OutFunctions)
26 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("CopyPoints_GetMatchAttributeId")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Int))
30 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("CopyPoints_GetSelectedFlagAttributeId")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Int))
```

<a id="sym-562765"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 36 · function

```
FPCGCopyPointsAnalysisDataInterfaceParameters, SHADER_PARAMETER(int32,MatchAttributeId)
```

Границы Ctags · строки 36–44

```
43 Вызывает InOutBuilder.AddNestedStruct<FPCGCopyPointsAnalysisDataInterfaceParameters>(UID)
```

<a id="sym-562766"></a>

## UPCGCopyPointsAnalysisDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 46 · function

```
void UPCGCopyPointsAnalysisDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 46–62

```
48 Вызывает Super::GetHLSL(OutHLSL, InDataInterfaceName)
50 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
55 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_MatchAttributeId;\n" "int {DataInterfaceName}_SelectedFlagAttributeId;\n" "\n" "int CopyPoints_GetMatchAttributeId_{DataInterfaceName}() { return {DataInterfaceName}_MatchAttributeId; }\n" "int CopyPoints_GetSelectedFlagAttributeId_{DataInterfaceName}() { return {DataInterfaceName}_SelectedFlagAttributeId; }\n" ), TemplateArgs)
```

<a id="sym-562767"></a>

## UPCGCopyPointsAnalysisDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 64 · function

```
UComputeDataProvider * UPCGCopyPointsAnalysisDataInterface::CreateDataProvider() const
```

AST · строки 64–67

```
66 Возвращает NewObject<UPCGCopyPointsAnalysisDataProvider>()
```

<a id="sym-562768"></a>

## UPCGCopyPointsAnalysisDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 69 · function

```
bool UPCGCopyPointsAnalysisDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 69–94

```
71 Если (!Super::PrepareForExecute_GameThread(InBinding))
73   Возвращает false
76 Объявляет — const FPCGKernelParams* KernelParams = InBinding->GetCachedKernelParams(GetProducerKernel());
78 Если (!ensure(KernelParams))
80   Возвращает true
83 Записывает в Params.bCopyEachSourceOnEveryTarget значение KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bCopyEachSourceOnEveryTarget))
86 Объявляет — const FName MatchAttributeName = KernelParams->GetValueName(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, MatchAttribute));
87 Записывает в Params.MatchAttributeId значение InBinding->GetAttributeId(MatchAttributeName, EPCGKernelAttributeType::Int)
88 Вызывает ensure(Params.MatchAttributeId != INDEX_NONE)
90 Записывает в Params.SelectedFlagAttributeId значение InBinding->GetAttributeId(PCGCopyPointsConstants::SelectedFlagAttributeName, EPCGKernelAttributeType::Bool)
91 Вызывает ensure(Params.SelectedFlagAttributeId != INDEX_NONE)
93 Возвращает true
```

<a id="sym-562769"></a>

## UPCGCopyPointsAnalysisDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 96 · function

```
FComputeDataProviderRenderProxy * UPCGCopyPointsAnalysisDataProvider::GetRenderProxy()
```

AST · строки 96–99

```
98 Возвращает new FPCGCopyPointsAnalysisDataProviderProxy(Params)
```

<a id="sym-562770"></a>

## UPCGCopyPointsAnalysisDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 101 · function

```
void UPCGCopyPointsAnalysisDataProvider::Reset()
```

AST · строки 101–105

```
103 Записывает в Params значение {}
104 Вызывает Super::Reset()
```

<a id="sym-562771"></a>

## FPCGCopyPointsAnalysisDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 107 · function

```
bool FPCGCopyPointsAnalysisDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 107–112

```
109 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters) && Params.MatchAttributeId != INDEX_NONE && Params.SelectedFlagAttributeId != INDEX_NONE
```

<a id="sym-562772"></a>

## FPCGCopyPointsAnalysisDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.cpp, строка 114 · function

```
void FPCGCopyPointsAnalysisDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 114–124

```
116 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
117 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
119   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
120   Записывает в Parameters.MatchAttributeId значение Params.MatchAttributeId
121   Записывает в Parameters.SelectedFlagAttributeId значение Params.SelectedFlagAttributeId
122   Записывает в Parameters.bCopyEachSourceOnEveryTarget значение Params.bCopyEachSourceOnEveryTarget ? 1 : 0
```

<a id="sym-562773"></a>

## UPCGCopyPointsAnalysisDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 28 · function

```
TCHAR const * UPCGCopyPointsAnalysisDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGCopyPointsAnalysis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("PCGCopyPointsAnalysis")
```

<a id="sym-562774"></a>

## UPCGCopyPointsAnalysisDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 29 · prototype

```
void UPCGCopyPointsAnalysisDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562764)

<a id="sym-562775"></a>

## UPCGCopyPointsAnalysisDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 30 · prototype

```
void UPCGCopyPointsAnalysisDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562776"></a>

## UPCGCopyPointsAnalysisDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 31 · prototype

```
void UPCGCopyPointsAnalysisDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562766)

<a id="sym-562777"></a>

## UPCGCopyPointsAnalysisDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 32 · prototype

```
UComputeDataProvider * UPCGCopyPointsAnalysisDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562767)

<a id="sym-562778"></a>

## UPCGCopyPointsAnalysisDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 43 · prototype

```
bool UPCGCopyPointsAnalysisDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562768)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562779"></a>

## UPCGCopyPointsAnalysisDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 44 · prototype

```
FComputeDataProviderRenderProxy * UPCGCopyPointsAnalysisDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562769)

<a id="sym-562780"></a>

## UPCGCopyPointsAnalysisDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 45 · prototype

```
void UPCGCopyPointsAnalysisDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562770)

<a id="sym-562781"></a>

## FPCGCopyPointsAnalysisDataProviderProxy::FPCGCopyPointsAnalysisDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 55 · function

```
FPCGCopyPointsAnalysisDataProviderProxy::FPCGCopyPointsAnalysisDataProviderProxy(const FPCGCopyPointsAnalysisParams & InParams)
```

AST · строки 55–57

```
56 Инициализирует — : Params(InParams)
57 Пустое тело функции.
```

<a id="sym-562782"></a>

## FPCGCopyPointsAnalysisDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 60 · prototype

```
bool FPCGCopyPointsAnalysisDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562771)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562783"></a>

## FPCGCopyPointsAnalysisDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsAnalysisDataInterface.h, строка 61 · prototype

```
void FPCGCopyPointsAnalysisDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562772)

<a id="sym-562784"></a>

## UPCGCopyPointsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 27 · function

```
void UPCGCopyPointsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 27–38

```
29 Вызывает Super::GetSupportedInputs(OutFunctions)
31 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("CopyPoints_GetSourceAndTargetDataIndices")) .AddParam(EShaderFundamentalType::Uint) // InOutputDataIndex .AddParam(EShaderFundamentalType::Uint) // InSourceDataCount .AddParam(EShaderFundamentalType::Uint) // InTargetDataCount .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out) // OutSourceIndex .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out)
```

<a id="sym-562785"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 41 · function

```
FPCGCopyPointsDataInterfaceParameters, SHADER_PARAMETER(uint32,RotationInheritance)
```

Границы Ctags · строки 41–55

```
54 Вызывает InOutBuilder.AddNestedStruct<FPCGCopyPointsDataInterfaceParameters>(UID)
```

<a id="sym-562786"></a>

## UPCGCopyPointsDataInterface::GetPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 57 · function

```
void UPCGCopyPointsDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 57–60

```
59 Вызывает OutPermutationVector.AddPermutation(TEXT("USE_INPUT_DATA_INDICES_BUFFER"), 2)
```

<a id="sym-562787"></a>

## UPCGCopyPointsDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 62 · function

```
void UPCGCopyPointsDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

AST · строки 62–74

```
64 Вызывает Super::GetDefines(OutDefinitionSet)
66 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_INHERITANCE_MODE_Relative"), FString::FromInt(static_cast<int32>(EPCGCopyPointsInheritanceMode::Relative))))
67 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_INHERITANCE_MODE_Source"), FString::FromInt(static_cast<int32>(EPCGCopyPointsInheritanceMode::Source))))
68 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_INHERITANCE_MODE_Target"), FString::FromInt(static_cast<int32>(EPCGCopyPointsInheritanceMode::Target))))
69 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_METADATA_INHERITANCE_MODE_SourceFirst"), FString::FromInt(static_cast<int32>(EPCGCopyPointsMetadataInheritanceMode::SourceFirst))))
70 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_METADATA_INHERITANCE_MODE_TargetFirst"), FString::FromInt(static_cast<int32>(EPCGCopyPointsMetadataInheritanceMode::TargetFirst))))
71 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_METADATA_INHERITANCE_MODE_SourceOnly"), FString::FromInt(static_cast<int32>(EPCGCopyPointsMetadataInheritanceMode::SourceOnly))))
72 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_METADATA_INHERITANCE_MODE_TargetOnly"), FString::FromInt(static_cast<int32>(EPCGCopyPointsMetadataInheritanceMode::TargetOnly))))
73 Вызывает OutDefinitionSet.Defines.Add(FComputeKernelDefinition(TEXT("PCG_COPY_POINTS_METADATA_INHERITANCE_MODE_None"), FString::FromInt(static_cast<int32>(EPCGCopyPointsMetadataInheritanceMode::None))))
```

<a id="sym-562788"></a>

## UPCGCopyPointsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 76 · function

```
void UPCGCopyPointsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 76–109

```
78 Вызывает Super::GetHLSL(OutHLSL, InDataInterfaceName)
80 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
85 Обновляет OutHLSL операцией += с FString::Format(TEXT( "StructuredBuffer<uint2> {DataInterfaceName}_SourceAndTargetDataIndices;\n" "\n" "void CopyPoints_GetSourceAndTargetDataIndices_{DataInterfaceName}(uint InOutputDataIndex, int InSourceDataCount, int InTargetDataCount, out uint OutSourceIndex, out uint OutTargetIndex)\n" "{\n" "#if USE_INPUT_DATA_INDICES_BUFFER\n" "	const uint2 Indices = {DataInterfaceName}_SourceAndTargetDataIndices[InOutputDataIndex];\n" "	OutSourceIndex = Indices[0];\n" "	OutTargetIndex = Indices[1];\n" "#else\n" // Note: Because bCopyEachSourceOnEveryTarget requires a graph split to be overidden, it is safe to directly access instead of calling GetOverridableValue(), which can only be called from kernel source. "	if ({DataInterfaceName}_bCopyEachSourceOnEveryTarget)\n" "	{\n" "		OutSourceIndex = InOutputDataIndex / InTargetDataCount;\n" "		OutTargetIndex = InOutputDataIndex % InTargetDataCount;\n" "	}\n" "	else\n" "	{\n" "		OutSourceIndex = clamp(InOutputDataIndex, 0u, (uint)(InSourceDataCount - 1));\n" "		OutTargetIndex = clamp(InOutputDataIndex, 0u, (uint)(InTargetDataCount - 1));\n" "	}\n" "#endif\n" "}\n" ), TemplateArgs)
```

<a id="sym-562789"></a>

## UPCGCopyPointsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 111 · function

```
UComputeDataProvider * UPCGCopyPointsDataInterface::CreateDataProvider() const
```

AST · строки 111–114

```
113 Возвращает NewObject<UPCGCopyPointsDataProvider>()
```

<a id="sym-562790"></a>

## UPCGCopyPointsDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 116 · function

```
bool UPCGCopyPointsDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 116–150

```
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCopyPointsDataProvider::PerformPreExecuteReadbacks_GameThread)
119 Вызывает check(InBinding)
121 Если (!Super::PerformPreExecuteReadbacks_GameThread(InBinding))
123   Возвращает false
126 Записывает в KernelParams значение InBinding->GetCachedKernelParams(GetProducerKernel())
128 Если (!ensure(KernelParams))
130   Возвращает true
133 Объявляет — const bool bMatchBasedOnAttribute = KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bMatchBasedOnAttribute));
135 Если (!bMatchBasedOnAttribute)
138   Возвращает true
141 Объявляет — const int32 AnalysisDataIndex = GetProducerKernel() ? InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGCopyPointsConstants::SelectedFlagsPinLabel) : INDEX_NONE;
142 Если (AnalysisDataIndex == INDEX_NONE)
145   Возвращает true
149 Возвращает InBinding->ReadbackInputDataToCPU(AnalysisDataIndex)
```

<a id="sym-562791"></a>

## UPCGCopyPointsDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 152 · function

```
bool UPCGCopyPointsDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 152–231

```
154 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCopyPointsDataProvider::PrepareForExecute_GameThread)
155 Вызывает check(InBinding)
157 Если (!ensure(KernelParams))
159   Возвращает true
162 Если (!Super::PrepareForExecute_GameThread(InBinding))
164   Возвращает false
167 Объявляет — const bool bMatchBasedOnAttribute = KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bMatchBasedOnAttribute));
169 Если (bMatchBasedOnAttribute)
171   Объявляет — const int32 AnalysisDataIndex = InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGCopyPointsConstants::SelectedFlagsPinLabel);
172   Если (AnalysisDataIndex == INDEX_NONE)
174     Возвращает true
177   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> SourcePinDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGCopyPointsConstants::SourcePointsLabel, /*bIsInput=*/true);
178   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> TargetPinDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGCopyPointsConstants::TargetPointsLabel, /*bIsInput=*/true);
180   Если (!ensure(SourcePinDesc) || !ensure(TargetPinDesc))
182     Возвращает true
185   Объявляет — const TConstArrayView<FPCGDataDesc> SourceDataDescs = SourcePinDesc->GetDataDescriptions();
186   Объявляет — const TConstArrayView<FPCGDataDesc> TargetDataDescs = TargetPinDesc->GetDataDescriptions();
188   Объявляет — const bool bCopyEachSourceOnEveryTarget = KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bCopyEachSourceOnEveryTarget));
190   Объявляет — const int32 NumOutputs = bCopyEachSourceOnEveryTarget ? SourceDataDescs.Num() * TargetDataDescs.Num() : FMath::Max(SourceDataDescs.Num(), TargetDataDescs.Num());
191   Вызывает SourceAndTargetDataIndices.Reserve(NumOutputs)
193   Объявляет — const UPCGParamData* AnalysisResultsData = Cast<UPCGParamData>(InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data);
194   Объявляет — const UPCGMetadata* AnalysisMetadata = AnalysisResultsData ? AnalysisResultsData->ConstMetadata() : nullptr;
195   Объявляет — const FPCGMetadataAttributeBase* AnalysisAttributeBase = AnalysisMetadata ? AnalysisMetadata->GetConstAttribute(PCGCopyPointsConstants::SelectedFlagAttributeName) : nullptr;
196   Объявляет — const int32 NumElements = AnalysisAttributeBase ? AnalysisMetadata->GetItemCountForChild() : INDEX_NONE;
197   Объявляет — const FPCGMetadataAttribute<bool>* SelectedFlagsAttribute = ((NumElements == NumOutputs) && AnalysisAttributeBase && (AnalysisAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<bool>::Id)) ? static_cast<const FPCGMetadataAttribute<bool>*>(AnalysisAttributeBase) : nullptr;
199   Если (SelectedFlagsAttribute)
201     Если (bCopyEachSourceOnEveryTarget)
203       Цикл — for (int32 S = 0; S < SourceDataDescs.Num(); ++S)
205         Цикл — for (int32 T = 0; T < TargetDataDescs.Num(); ++T)
207           Если (SelectedFlagsAttribute->GetValue(S * TargetDataDescs.Num() + T))
209             Вызывает SourceAndTargetDataIndices.Emplace(S, T)
214     Иначе
216       Цикл — for (int32 OutputIndex = 0; OutputIndex < NumOutputs; ++OutputIndex)
218         Объявляет — const int32 S = FMath::Clamp(OutputIndex, 0, SourceDataDescs.Num() - 1);
219         Объявляет — const int32 T = FMath::Clamp(OutputIndex, 0, TargetDataDescs.Num() - 1);
221         Если (SelectedFlagsAttribute->GetValue(OutputIndex))
223           Вызывает SourceAndTargetDataIndices.Emplace(S, T)
230 Возвращает true
```

<a id="sym-562792"></a>

## UPCGCopyPointsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 233 · function

```
FComputeDataProviderRenderProxy * UPCGCopyPointsDataProvider::GetRenderProxy()
```

AST · строки 233–260

```
235 Объявляет — FPCGCopyPointsDataProviderProxy::FCopyPointsData_RenderThread ProxyData;
237 Если (ensure(KernelParams))
239   Объявляет — const EPCGCopyPointsInheritanceMode RotationInheritance = KernelParams->GetValueEnum<EPCGCopyPointsInheritanceMode>(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, RotationInheritance));
240   Объявляет — const bool bApplyTargetRotationToPositions = KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bApplyTargetRotationToPositions));
241   Объявляет — const EPCGCopyPointsInheritanceMode ScaleInheritance = KernelParams->GetValueEnum<EPCGCopyPointsInheritanceMode>(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, ScaleInheritance));
242   Объявляет — const bool bApplyTargetScaleToPositions = KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bApplyTargetScaleToPositions));
243   Объявляет — const EPCGCopyPointsInheritanceMode ColorInheritance = KernelParams->GetValueEnum<EPCGCopyPointsInheritanceMode>(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, ColorInheritance));
244   Объявляет — const EPCGCopyPointsInheritanceMode SeedInheritance = KernelParams->GetValueEnum<EPCGCopyPointsInheritanceMode>(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, SeedInheritance));
245   Объявляет — const EPCGCopyPointsMetadataInheritanceMode AttributeInheritance = KernelParams->GetValueEnum<EPCGCopyPointsMetadataInheritanceMode>(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, AttributeInheritance));
246   Объявляет — const bool bCopyEachSourceOnEveryTarget = KernelParams->GetValueBool(GET_MEMBER_NAME_CHECKED(UPCGCopyPointsSettings, bCopyEachSourceOnEveryTarget));
248   Записывает в ProxyData.RotationInheritance значение static_cast<uint32>(RotationInheritance)
249   Записывает в ProxyData.ApplyTargetRotationToPositions значение bApplyTargetRotationToPositions ? 1u : 0u
250   Записывает в ProxyData.ScaleInheritance значение static_cast<uint32>(ScaleInheritance)
251   Записывает в ProxyData.ApplyTargetScaleToPositions значение bApplyTargetScaleToPositions ? 1u : 0u
252   Записывает в ProxyData.ColorInheritance значение static_cast<uint32>(ColorInheritance)
253   Записывает в ProxyData.SeedInheritance значение static_cast<uint32>(SeedInheritance)
254   Записывает в ProxyData.AttributeInheritance значение static_cast<uint32>(AttributeInheritance)
255   Записывает в ProxyData.bCopyEachSourceOnEveryTarget значение static_cast<uint32>(bCopyEachSourceOnEveryTarget)
256   Записывает в ProxyData.SourceAndTargetDataIndices значение SourceAndTargetDataIndices
259 Возвращает new FPCGCopyPointsDataProviderProxy(MoveTemp(ProxyData))
```

<a id="sym-562793"></a>

## UPCGCopyPointsDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 262 · function

```
void UPCGCopyPointsDataProvider::Reset()
```

AST · строки 262–268

```
264 Вызывает Super::Reset()
266 Записывает в KernelParams значение nullptr
267 Вызывает SourceAndTargetDataIndices.Empty()
```

<a id="sym-562794"></a>

## FPCGCopyPointsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 270 · function

```
bool FPCGCopyPointsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 270–273

```
272 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562795"></a>

## FCopyPointsDataInterfacePermutationIds::FCopyPointsDataInterfacePermutationIds

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 277 · function

```
FCopyPointsDataInterfacePermutationIds::FCopyPointsDataInterfacePermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 277–284

```
280 Объявляет — static FString Name(TEXT("USE_INPUT_DATA_INDICES_BUFFER"));
281 Объявляет — static uint32 Hash = GetTypeHash(Name);
282 Записывает в UseInputDataIndicesBuffer значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-562796"></a>

## FPCGCopyPointsDataProviderProxy::GatherPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 289 · function

```
void FPCGCopyPointsDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 289–298

```
291 Объявляет — FCopyPointsDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
293 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
296   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с (Data.SourceAndTargetDataIndices.IsEmpty() ? 0 : PermutationIds.UseInputDataIndicesBuffer)
```

<a id="sym-562797"></a>

## FPCGCopyPointsDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 300 · function

```
void FPCGCopyPointsDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 300–319

```
302 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGCopyPointsDataProviderProxy::AllocateResources)
303 Вызывает LLM_SCOPE_BYTAG(PCG)
305 Если (!Data.SourceAndTargetDataIndices.IsEmpty())
307   Объявляет — const FRDGBufferDesc IndexPairsDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(FUintVector2), Data.SourceAndTargetDataIndices.Num());
309   Записывает в SourceAndTargetDataIndicesBuffer значение GraphBuilder.CreateBuffer(IndexPairsDesc, TEXT("PCGCopyPoints_SourceAndTargetDataIndices"))
310   Записывает в SourceAndTargetDataIndicesBufferSRV значение GraphBuilder.CreateSRV(SourceAndTargetDataIndicesBuffer)
312   Вызывает GraphBuilder.QueueBufferUpload(SourceAndTargetDataIndicesBuffer, MakeArrayView(Data.SourceAndTargetDataIndices))
314 Иначе
317   Записывает в SourceAndTargetDataIndicesBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FUintVector2))))
```

<a id="sym-562798"></a>

## FPCGCopyPointsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.cpp, строка 321 · function

```
void FPCGCopyPointsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 321–337

```
323 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
324 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
326   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
327   Записывает в Parameters.RotationInheritance значение Data.RotationInheritance
328   Записывает в Parameters.bApplyTargetRotationToPositions значение Data.ApplyTargetRotationToPositions
329   Записывает в Parameters.ScaleInheritance значение Data.ScaleInheritance
330   Записывает в Parameters.bApplyTargetScaleToPositions значение Data.ApplyTargetScaleToPositions
331   Записывает в Parameters.ColorInheritance значение Data.ColorInheritance
332   Записывает в Parameters.SeedInheritance значение Data.SeedInheritance
333   Записывает в Parameters.AttributeInheritance значение Data.AttributeInheritance
334   Записывает в Parameters.bCopyEachSourceOnEveryTarget значение Data.bCopyEachSourceOnEveryTarget
335   Записывает в Parameters.SourceAndTargetDataIndices значение SourceAndTargetDataIndicesBufferSRV
```

<a id="sym-562799"></a>

## UPCGCopyPointsDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 25 · function

```
TCHAR const * UPCGCopyPointsDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGCopyPoints". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("PCGCopyPoints")
```

<a id="sym-562800"></a>

## UPCGCopyPointsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 26 · prototype

```
void UPCGCopyPointsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562784)

<a id="sym-562801"></a>

## UPCGCopyPointsDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 27 · prototype

```
void UPCGCopyPointsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562802"></a>

## UPCGCopyPointsDataInterface::GetPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 28 · prototype

```
void UPCGCopyPointsDataInterface::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562786)

<a id="sym-562803"></a>

## UPCGCopyPointsDataInterface::GetDefines

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 29 · prototype

```
void UPCGCopyPointsDataInterface::GetDefines(FComputeKernelDefinitionSet & OutDefinitionSet) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562787)

<a id="sym-562804"></a>

## UPCGCopyPointsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 30 · prototype

```
void UPCGCopyPointsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562788)

<a id="sym-562805"></a>

## UPCGCopyPointsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 31 · prototype

```
UComputeDataProvider * UPCGCopyPointsDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562789)

<a id="sym-562806"></a>

## UPCGCopyPointsDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 42 · prototype

```
bool UPCGCopyPointsDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562790)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562807"></a>

## UPCGCopyPointsDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 43 · prototype

```
bool UPCGCopyPointsDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562791)

<a id="sym-562808"></a>

## UPCGCopyPointsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 47 · prototype

```
FComputeDataProviderRenderProxy * UPCGCopyPointsDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562792)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562809"></a>

## UPCGCopyPointsDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 48 · prototype

```
void UPCGCopyPointsDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562793)

<a id="sym-562810"></a>

## FPCGCopyPointsDataProviderProxy::FPCGCopyPointsDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 74 · function

```
FPCGCopyPointsDataProviderProxy::FPCGCopyPointsDataProviderProxy(FCopyPointsData_RenderThread InData)
```

AST · строки 74–76

```
75 Инициализирует — : Data(MoveTemp(InData))
76 Пустое тело функции.
```

<a id="sym-562811"></a>

## FPCGCopyPointsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 79 · prototype

```
bool FPCGCopyPointsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562794)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562812"></a>

## FPCGCopyPointsDataProviderProxy::GatherPermutations

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 80 · prototype

```
void FPCGCopyPointsDataProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562796)

<a id="sym-562813"></a>

## FPCGCopyPointsDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 81 · prototype

```
void FPCGCopyPointsDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562797)

<a id="sym-562814"></a>

## FPCGCopyPointsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCopyPointsDataInterface.h, строка 82 · prototype

```
void FPCGCopyPointsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562798)

<a id="sym-562815"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 22 · function

```
void UPCGCullPointsOutsideActorBoundsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 22–27

```
24 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("CullPointsOutsideActorBounds_GetBoundsExpansion")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Float))
```

<a id="sym-562816"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 30 · function

```
FPCGCullPointsOutsideActorBoundsDataInterfaceParameters, SHADER_PARAMETER(float,BoundsExpansion)
```

Границы Ctags · строки 30–36

```
35 Вызывает InOutBuilder.AddNestedStruct<FPCGCullPointsOutsideActorBoundsDataInterfaceParameters>(UID)
```

<a id="sym-562817"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 38 · function

```
void UPCGCullPointsOutsideActorBoundsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 38–50

```
40 Объявляет — TMap<FString, FStringFormatArg> CullPointsOutsideActorBoundsArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
45 Обновляет OutHLSL операцией += с FString::Format(TEXT( "float {DataInterfaceName}_BoundsExpansion;\n" "\n" "float CullPointsOutsideActorBounds_GetBoundsExpansion_{DataInterfaceName}() { return {DataInterfaceName}_BoundsExpansion; }\n" ), CullPointsOutsideActorBoundsArgs)
```

<a id="sym-562818"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 52 · function

```
UComputeDataProvider * UPCGCullPointsOutsideActorBoundsDataInterface::CreateDataProvider() const
```

AST · строки 52–55

```
54 Возвращает NewObject<UPCGCullPointsOutsideActorBoundsDataProvider>()
```

<a id="sym-562819"></a>

## UPCGCullPointsOutsideActorBoundsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 57 · function

```
FComputeDataProviderRenderProxy * UPCGCullPointsOutsideActorBoundsDataProvider::GetRenderProxy()
```

AST · строки 57–65

```
59 Объявляет — const UPCGCullPointsOutsideActorBoundsSettings* Settings = CastChecked<UPCGCullPointsOutsideActorBoundsSettings>(GetProducerKernel()->GetSettings());
61 Объявляет — FPCGCullPointsOutsideActorBoundsDataProviderProxy::FCullPointsOutsideActorBoundsData_RenderThread ProxyData;
62 Записывает в ProxyData.BoundsExpansion значение Settings->BoundsExpansion
64 Возвращает new FPCGCullPointsOutsideActorBoundsDataProviderProxy(MoveTemp(ProxyData))
```

<a id="sym-562820"></a>

## FPCGCullPointsOutsideActorBoundsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 67 · function

```
bool FPCGCullPointsOutsideActorBoundsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 67–70

```
69 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562821"></a>

## FPCGCullPointsOutsideActorBoundsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.cpp, строка 72 · function

```
void FPCGCullPointsOutsideActorBoundsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 72–81

```
74 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
76 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
78   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
79   Записывает в Parameters.BoundsExpansion значение Data.BoundsExpansion
```

<a id="sym-562822"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 19 · function

```
TCHAR const * UPCGCullPointsOutsideActorBoundsDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGCullPointsOutsideActorBounds". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("PCGCullPointsOutsideActorBounds")
```

<a id="sym-562823"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 20 · prototype

```
void UPCGCullPointsOutsideActorBoundsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562815)

<a id="sym-562824"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 21 · prototype

```
void UPCGCullPointsOutsideActorBoundsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562825"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 22 · prototype

```
void UPCGCullPointsOutsideActorBoundsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562817)

<a id="sym-562826"></a>

## UPCGCullPointsOutsideActorBoundsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 23 · prototype

```
UComputeDataProvider * UPCGCullPointsOutsideActorBoundsDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562818)

<a id="sym-562827"></a>

## UPCGCullPointsOutsideActorBoundsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 34 · prototype

```
FComputeDataProviderRenderProxy * UPCGCullPointsOutsideActorBoundsDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562819)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562828"></a>

## FPCGCullPointsOutsideActorBoundsDataProviderProxy::FPCGCullPointsOutsideActorBoundsDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 46 · function

```
FPCGCullPointsOutsideActorBoundsDataProviderProxy::FPCGCullPointsOutsideActorBoundsDataProviderProxy(FCullPointsOutsideActorBoundsData_RenderThread InData)
```

AST · строки 46–48

```
47 Инициализирует — : Data(MoveTemp(InData))
48 Пустое тело функции.
```

<a id="sym-562829"></a>

## FPCGCullPointsOutsideActorBoundsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 51 · prototype

```
bool FPCGCullPointsOutsideActorBoundsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562820)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562830"></a>

## FPCGCullPointsOutsideActorBoundsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCullPointsOutsideActorBoundsDataInterface.h, строка 52 · prototype

```
void FPCGCullPointsOutsideActorBoundsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562821)

<a id="sym-562831"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 19 · function

```
FPCGCustomHLSLDataInterfaceParameters, SHADER_PARAMETER(int32,NumElements)
```

Границы Ctags · строки 19–30

```
29 Вызывает InOutBuilder.AddNestedStruct<FPCGCustomHLSLDataInterfaceParameters>(UID)
```

<a id="sym-562832"></a>

## UPCGCustomHLSLDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 32 · function

```
void UPCGCustomHLSLDataInterface::GetShaderHash(FString & InOutKey) const
```

AST · строки 32–36

```
35 Обновляет InOutKey операцией += с TEXT("PCGCustomHLSL_DI_v2_AddNumElementsZToShaderParamStruct")
```

<a id="sym-562833"></a>

## UPCGCustomHLSLDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 38 · function

```
UComputeDataProvider * UPCGCustomHLSLDataInterface::CreateDataProvider() const
```

AST · строки 38–41

```
40 Возвращает NewObject<UPCGCustomHLSLDataProvider>()
```

<a id="sym-562834"></a>

## UPCGCustomHLSLDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 43 · function

```
FComputeDataProviderRenderProxy * UPCGCustomHLSLDataProvider::GetRenderProxy()
```

AST · строки 43–58

```
45 Объявляет — FPCGCustomHLSLDataProviderProxy::FCustomHLSLData ProxyData;
47 Если (ensure(KernelParams))
49   Записывает в ProxyData.NumElements значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElements))
50   Записывает в ProxyData.NumElementsX значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsX))
51   Записывает в ProxyData.NumElementsY значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsY))
52   Записывает в ProxyData.NumElementsZ значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, NumElementsZ))
53   Записывает в ProxyData.ThreadCountMultiplier значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, ThreadCountMultiplier))
54   Записывает в ProxyData.FixedThreadCount значение KernelParams->GetValueInt(GET_MEMBER_NAME_CHECKED(UPCGCustomHLSLSettings, FixedThreadCount))
57 Возвращает new FPCGCustomHLSLDataProviderProxy(MoveTemp(ProxyData))
```

<a id="sym-562835"></a>

## UPCGCustomHLSLDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 60 · function

```
void UPCGCustomHLSLDataProvider::Reset()
```

AST · строки 60–65

```
62 Вызывает Super::Reset()
64 Записывает в KernelParams значение nullptr
```

<a id="sym-562836"></a>

## UPCGCustomHLSLDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 67 · function

```
bool UPCGCustomHLSLDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 67–80

```
69 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGCustomHLSLDataProvider::PrepareForExecute_GameThread)
70 Вызывает check(InBinding)
72 Если (!Super::PrepareForExecute_GameThread(InBinding))
74   Возвращает false
77 Записывает в KernelParams значение InBinding->GetCachedKernelParams(GetProducerKernel())
79 Возвращает true
```

<a id="sym-562837"></a>

## FPCGCustomHLSLDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 82 · function

```
bool FPCGCustomHLSLDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 82–85

```
84 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562838"></a>

## FPCGCustomHLSLDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.cpp, строка 87 · function

```
void FPCGCustomHLSLDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 87–101

```
89 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
91 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
93   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
94   Записывает в Parameters.NumElements значение Data.NumElements
95   Записывает в Parameters.NumElementsX значение Data.NumElementsX
96   Записывает в Parameters.NumElementsY значение Data.NumElementsY
97   Записывает в Parameters.NumElementsZ значение Data.NumElementsZ
98   Записывает в Parameters.ThreadCountMultiplier значение Data.ThreadCountMultiplier
99   Записывает в Parameters.FixedThreadCount значение Data.FixedThreadCount
```

<a id="sym-562839"></a>

## UPCGCustomHLSLDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 25 · function

```
TCHAR const * UPCGCustomHLSLDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGCustomHLSL". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("PCGCustomHLSL")
```

<a id="sym-562840"></a>

## UPCGCustomHLSLDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 26 · prototype

```
void UPCGCustomHLSLDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562841"></a>

## UPCGCustomHLSLDataInterface::GetShaderHash

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 27 · prototype

```
void UPCGCustomHLSLDataInterface::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562832)

<a id="sym-562842"></a>

## UPCGCustomHLSLDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 28 · prototype

```
UComputeDataProvider * UPCGCustomHLSLDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562833)

<a id="sym-562843"></a>

## UPCGCustomHLSLDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 39 · prototype

```
FComputeDataProviderRenderProxy * UPCGCustomHLSLDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562834)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562844"></a>

## UPCGCustomHLSLDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 40 · prototype

```
void UPCGCustomHLSLDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562835)

<a id="sym-562845"></a>

## UPCGCustomHLSLDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 44 · prototype

```
bool UPCGCustomHLSLDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562836)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562846"></a>

## FPCGCustomHLSLDataProviderProxy::FPCGCustomHLSLDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 64 · function

```
FPCGCustomHLSLDataProviderProxy::FPCGCustomHLSLDataProviderProxy(FCustomHLSLData InData)
```

AST · строки 64–65

```
65 Инициализирует — : Data(MoveTemp(InData))
65 Пустое тело функции.
```

<a id="sym-562847"></a>

## FPCGCustomHLSLDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 68 · prototype

```
bool FPCGCustomHLSLDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562837)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562848"></a>

## FPCGCustomHLSLDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGCustomHLSLDataInterface.h, строка 69 · prototype

```
void FPCGCustomHLSLDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562838)

<a id="sym-562849"></a>

## UPCGMetadataPartitionDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 24 · function

```
void UPCGMetadataPartitionDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 24–36

```
26 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("MetadataPartition_GetPartitionAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
30 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("MetadataPartition_GetOutputIndices")) .AddParam(EShaderFundamentalType::Uint) // InInputDataIndex .AddParam(EShaderFundamentalType::Int) // InAttributeValue .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out) // OutDataIndex .AddParam(EShaderFundamentalType::Uint, 0, 0, EShaderParamModifier::Out)
```

<a id="sym-562850"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 39 · function

```
FPCGMetadataPartitionDataInterfaceParameters, SHADER_PARAMETER(int32,PartitionAttributeId)
```

Границы Ctags · строки 39–48

```
47 Вызывает InOutBuilder.AddNestedStruct<FPCGMetadataPartitionDataInterfaceParameters>(UID)
```

<a id="sym-562851"></a>

## UPCGMetadataPartitionDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 50 · function

```
void UPCGMetadataPartitionDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 50–82

```
52 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
57 Обновляет OutHLSL операцией += с FString::Format(TEXT( "StructuredBuffer<int> {DataInterfaceName}_AttributeValueToOutputDataIndex;\n" "int {DataInterfaceName}_PartitionAttributeId;\n" "int {DataInterfaceName}_NumPartitions;\n" "RWStructuredBuffer<uint> {DataInterfaceName}_WriteCounters;\n" "\n" "int MetadataPartition_GetPartitionAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_PartitionAttributeId;\n" "}\n" "\n" "int MetadataPartition_GetOutputDataIndex_{DataInterfaceName}(uint InInputDataIndex, int InAttributeValue)\n" "{\n" "	const int TableIndex = {DataInterfaceName}_NumPartitions * (int)InInputDataIndex + InAttributeValue;" "	return {DataInterfaceName}_AttributeValueToOutputDataIndex[TableIndex];\n" "}\n" "\n" "void MetadataPartition_GetOutputIndices_{DataInterfaceName}(uint InInputDataIndex, int InAttributeValue, out uint OutDataIndex, out uint OutElementIndex)\n" "{\n" "	const int CounterIndex = (int)InInputDataIndex * {DataInterfaceName}_NumPartitions + InAttributeValue;\n" "	\n" "	OutDataIndex = MetadataPartition_GetOutputDataIndex_{DataInterfaceName}(InInputDataIndex, InAttributeValue);" "	InterlockedAdd({DataInterfaceName}_WriteCounters[CounterIndex], 1u, OutElementIndex);\n" "}\n" ), TemplateArgs)
```

<a id="sym-562852"></a>

## UPCGMetadataPartitionDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 84 · function

```
UComputeDataProvider * UPCGMetadataPartitionDataInterface::CreateDataProvider() const
```

AST · строки 84–87

```
86 Возвращает NewObject<UPCGMetaDataPartitionDataProvider>()
```

<a id="sym-562853"></a>

## UPCGMetaDataPartitionDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 89 · function

```
bool UPCGMetaDataPartitionDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 89–123

```
91 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetaDataPartitionDataProvider::PerformPreExecuteReadbacks_GameThread)
92 Вызывает check(InBinding)
94 Если (!Super::PerformPreExecuteReadbacks_GameThread(InBinding))
96   Возвращает false
99 Если (AnalysisDataIndices.IsEmpty())
101   Записывает в AnalysisDataIndices значение InBinding->GetPinInputDataIndices(GetProducerKernel(), PCGMetadataPartitionConstants::ElementCountsPinLabel)
103   Если (AnalysisDataIndices.IsEmpty())
105     Вызывает UE_LOGF(LogPCG, Verbose, "UPCGMetaDataPartitionDataProvider: No analysis data found from count kernel.")
106     Возвращает true
111 Объявляет — bool bAllReadBack = true;
113 Перебор — for (int32 AnalysisDataIndex : AnalysisDataIndices)
116   Если (!InBinding->ReadbackInputDataToCPU(AnalysisDataIndex))
118     Записывает в bAllReadBack значение false
122 Возвращает bAllReadBack
```

<a id="sym-562854"></a>

## UPCGMetaDataPartitionDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 125 · function

```
bool UPCGMetaDataPartitionDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 125–226

```
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadataPartitionDataInterface::PrepareForExecute_GameThread)
128 Вызывает check(InBinding)
130 Если (!Super::PrepareForExecute_GameThread(InBinding))
132   Возвращает false
135 Если (AnalysisDataIndices.IsEmpty())
137   Вызывает UE_LOGF(LogPCG, Verbose, "UPCGMetaDataPartitionDataProvider: No analysis data found from count kernel.")
138   Возвращает true
141 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
142 Если (!InputDesc)
144   Вызывает UE_LOGF(LogPCG, Error, "UPCGMetaDataPartitionDataProvider: Could not retrieve input data description.")
145   Возвращает true
148 Если (AnalysisDataIndices.Num() != InputDesc->GetDataDescriptions().Num())
150   Вызывает UE_LOGF(LogPCG, Error, "UPCGMetaDataPartitionDataProvider: Number of received analysis data items (%d) does not match input data count (%d).", AnalysisDataIndices.Num(), InputDesc->GetDataDescriptions().Num())
152   Возвращает true
155 Вызывает UniqueStringKeyValuesPerInputData.SetNum(AnalysisDataIndices.Num())
156 Вызывает MaxAttributeValuePerInputData.SetNumZeroed(AnalysisDataIndices.Num())
158 Цикл — for (int InputDataIndex = 0; InputDataIndex < AnalysisDataIndices.Num(); ++InputDataIndex)
160   Объявляет — const uint32 AnalysisDataIndex = AnalysisDataIndices[InputDataIndex];
162   Если (!ensure(InBinding->GetInputDataCollection().TaggedData.IsValidIndex(AnalysisDataIndex)))
164     Переходит к следующей итерации — continue;
167   Объявляет — const UPCGParamData* AnalysisResultsData = Cast<UPCGParamData>(InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data);
168   Объявляет — const UPCGMetadata* AnalysisMetadata = AnalysisResultsData ? AnalysisResultsData->ConstMetadata() : nullptr;
170   Объявляет — const FPCGMetadataAttributeBase* AnalysisCountAttributeBase = AnalysisMetadata ? AnalysisMetadata->GetConstAttribute(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName) : nullptr;
172   Если (AnalysisCountAttributeBase && AnalysisCountAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<int32>::Id)
174     Объявляет — const FPCGMetadataAttribute<int32>* CountAttribute = static_cast<const FPCGMetadataAttribute<int32>*>(AnalysisCountAttributeBase);
176     Объявляет — const int32 NumPartitionsInAnalysisData = AnalysisMetadata->GetItemCountForChild();
179     Цикл — for (int64 MetadataKey = 0; MetadataKey < NumPartitionsInAnalysisData; ++MetadataKey)
181       Если (CountAttribute->GetValue(MetadataKey) > 0)
185         Объявляет — const int32 AttributeValue = static_cast<int32>(MetadataKey);
187         Вызывает UniqueStringKeyValuesPerInputData[InputDataIndex].AddUnique(AttributeValue)
189         Записывает в MaxAttributeValuePerInputData[InputDataIndex] значение FMath::Max(MaxAttributeValuePerInputData[InputDataIndex], AttributeValue)
193   Иначе
195     Если (InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data->IsA<UPCGProxyForGPUData>())
197       Вызывает UE_LOGF(LogPCG, Error, "Data was not read back.")
199     Иначе
201       Вызывает UE_LOGF(LogPCG, Error, "Analysis results attributes missing from read back data.")
204     Возвращает true
208 Объявляет — const UPCGMetadataPartitionSettings* Settings = Cast<UPCGMetadataPartitionSettings>(GetProducerKernel()->GetSettings());
209 Вызывает check(Settings)
211 Если (ensure(Settings->PartitionAttributeSelectors.Num() == 1 && Settings->PartitionAttributeSelectors[0].IsBasicAttribute()))
213   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput*/true);
215   Если (!ensure(InputDataDesc))
217     Возвращает true
220   Записывает в PartitionAttributeId значение InBinding->GetAttributeId(Settings->PartitionAttributeSelectors[0].GetAttributeName(), EPCGKernelAttributeType::StringKey)
222   Записывает в NumInputData значение InputDataDesc->GetDataDescriptions().Num()
225 Возвращает true
```

<a id="sym-562855"></a>

## UPCGMetaDataPartitionDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 228 · function

```
FComputeDataProviderRenderProxy * UPCGMetaDataPartitionDataProvider::GetRenderProxy()
```

AST · строки 228–231

```
230 Возвращает new FPCGMetaDataPartitionProviderProxy(PartitionAttributeId, NumInputData/*, MaxAttributeValuePerInputData*/, UniqueStringKeyValuesPerInputData)
```

<a id="sym-562856"></a>

## UPCGMetaDataPartitionDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 233 · function

```
void UPCGMetaDataPartitionDataProvider::Reset()
```

AST · строки 233–242

```
235 Записывает в PartitionAttributeId значение INDEX_NONE
236 Записывает в NumInputData значение INDEX_NONE
237 Вызывает MaxAttributeValuePerInputData.Empty(MaxAttributeValuePerInputData.Num())
238 Вызывает UniqueStringKeyValuesPerInputData.Empty(UniqueStringKeyValuesPerInputData.Num())
239 Вызывает AnalysisDataIndices.Empty(AnalysisDataIndices.Num())
241 Вызывает Super::Reset()
```

<a id="sym-562857"></a>

## FPCGMetaDataPartitionProviderProxy::FPCGMetaDataPartitionProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 244 · function

```
FPCGMetaDataPartitionProviderProxy::FPCGMetaDataPartitionProviderProxy(int32 InPartitionAttributeId,int32 InNumInputData,TArray<TArray<int32>> InUniqueStringKeyValuesPerInputData)
```

AST · строки 244–261

```
245 Инициализирует — : PartitionAttributeId(InPartitionAttributeId) , NumInputData(InNumInputData) , UniqueStringKeyValuesPerInputData(MoveTemp(InUniqueStringKeyValuesPerInputData))
249 Объявляет — int32 MaxAttributeValueAcrossAllData = INDEX_NONE;
251 Перебор — for (const TArray<int32>& UniqueStringKeyValues : UniqueStringKeyValuesPerInputData)
253   Перебор — for (int32 StringKeyValue : UniqueStringKeyValues)
255     Записывает в MaxAttributeValueAcrossAllData значение FMath::Max(MaxAttributeValueAcrossAllData, StringKeyValue)
260 Записывает в NumPartitions значение MaxAttributeValueAcrossAllData + 1
```

<a id="sym-562858"></a>

## FPCGMetaDataPartitionProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 263 · function

```
bool FPCGMetaDataPartitionProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 263–287

```
265 Перебор — for (const TArray<int32>& UniqueStringKeyValues : UniqueStringKeyValuesPerInputData)
267   Если (UniqueStringKeyValues.IsEmpty())
269     Вызывает UE_LOGF(LogPCG, Warning, "Metadata Partition will not execute, proxy invalid due to missing UniqueStringKeyValues.")
270     Возвращает false
274 Если (NumPartitions <= 0)
276   Вызывает UE_LOGF(LogPCG, Warning, "Metadata Partition will not execute, no partitions to generate.")
277   Возвращает false
280 Если (PartitionAttributeId < 0)
282   Вызывает UE_LOGF(LogPCG, Warning, "Metadata Partition will not execute, partition attribute ID not set.")
283   Возвращает false
286 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562859"></a>

## FPCGMetaDataPartitionProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 289 · function

```
void FPCGMetaDataPartitionProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 289–337

```
291 Вызывает LLM_SCOPE_BYTAG(PCG)
295 Объявляет — const int32 NumIndicesToAllocate = FMath::Max(1, NumInputData * NumPartitions);
297 Объявляет — TArray<int32, TInlineAllocator<32>> Indices;
298 Вызывает Indices.SetNumZeroed(NumIndicesToAllocate)
300 Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(sizeof(int32), NumIndicesToAllocate);
301 Обновляет Desc.Usage операцией |= с BUF_SourceCopy
303 Объявляет — FRDGBufferRef AttributeValueToOutputDataIndex = GraphBuilder.CreateBuffer(Desc, TEXT("PCGAttributeValueToOutputDataIndex"));
304 Записывает в AttributeValueToOutputDataIndexSRV значение GraphBuilder.CreateSRV(AttributeValueToOutputDataIndex)
306 Объявляет — int OutputDataIndex = 0;
308 Цикл — for (int InputDataIndex = 0; InputDataIndex < NumInputData; ++InputDataIndex)
310   Цикл — for (int ValueIndex = 0; ValueIndex < NumPartitions; ++ValueIndex)
312     Объявляет — const int PartitionIndex = UniqueStringKeyValuesPerInputData[InputDataIndex].IndexOfByKey(ValueIndex);
314     Объявляет — const int OutputIndex = (PartitionIndex == -1) ? -1 : (OutputDataIndex++);
315     Записывает в Indices[InputDataIndex * NumPartitions + ValueIndex] значение OutputIndex
319 Вызывает GraphBuilder.QueueBufferUpload(AttributeValueToOutputDataIndex, MakeConstArrayView(Indices))
324 Объявляет — const int32 NumWriteCountersToAllocate = FMath::Max(1, NumInputData * NumPartitions);
326 Объявляет — FRDGBufferDesc CountersDesc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), NumWriteCountersToAllocate);
327 Обновляет CountersDesc.Usage операцией |= с BUF_SourceCopy
329 Объявляет — TArray<uint32, TInlineAllocator<32>> Zeroes;
330 Вызывает Zeroes.SetNumZeroed(NumWriteCountersToAllocate)
332 Объявляет — FRDGBufferRef WriteCounters = GraphBuilder.CreateBuffer(CountersDesc, TEXT("PCGDataCollection_Counters"));
333 Вызывает GraphBuilder.QueueBufferUpload(WriteCounters, MakeConstArrayView(Zeroes))
335 Записывает в WriteCountersUAV значение GraphBuilder.CreateUAV(WriteCounters)
```

<a id="sym-562860"></a>

## FPCGMetaDataPartitionProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.cpp, строка 339 · function

```
void FPCGMetaDataPartitionProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 339–351

```
341 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
342 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
344   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
346   Записывает в Parameters.PartitionAttributeId значение PartitionAttributeId
347   Записывает в Parameters.NumPartitions значение NumPartitions
348   Записывает в Parameters.AttributeValueToOutputDataIndex значение AttributeValueToOutputDataIndexSRV
349   Записывает в Parameters.WriteCounters значение WriteCountersUAV
```

<a id="sym-562861"></a>

## UPCGMetadataPartitionDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 20 · function

```
TCHAR const * UPCGMetadataPartitionDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGMetadataPartition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("PCGMetadataPartition")
```

<a id="sym-562862"></a>

## UPCGMetadataPartitionDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 21 · prototype

```
void UPCGMetadataPartitionDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562849)

<a id="sym-562863"></a>

## UPCGMetadataPartitionDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 22 · prototype

```
void UPCGMetadataPartitionDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562864"></a>

## UPCGMetadataPartitionDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 23 · prototype

```
void UPCGMetadataPartitionDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562851)

<a id="sym-562865"></a>

## UPCGMetadataPartitionDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 24 · prototype

```
UComputeDataProvider * UPCGMetadataPartitionDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562852)

<a id="sym-562866"></a>

## UPCGMetaDataPartitionDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 35 · prototype

```
bool UPCGMetaDataPartitionDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562853)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562867"></a>

## UPCGMetaDataPartitionDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 36 · prototype

```
bool UPCGMetaDataPartitionDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562854)

<a id="sym-562868"></a>

## UPCGMetaDataPartitionDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 40 · prototype

```
FComputeDataProviderRenderProxy * UPCGMetaDataPartitionDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562855)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562869"></a>

## UPCGMetaDataPartitionDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 41 · prototype

```
void UPCGMetaDataPartitionDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562856)

<a id="sym-562870"></a>

## FPCGMetaDataPartitionProviderProxy::FPCGMetaDataPartitionProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 59 · prototype

```
FPCGMetaDataPartitionProviderProxy::FPCGMetaDataPartitionProviderProxy(int32 InPartitionAttributeId,int32 InNumInputData,TArray<TArray<int32>> InUniqueStringKeyValuesPerInputData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562857)

<a id="sym-562871"></a>

## FPCGMetaDataPartitionProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 62 · prototype

```
bool FPCGMetaDataPartitionProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562858)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562872"></a>

## FPCGMetaDataPartitionProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 63 · prototype

```
void FPCGMetaDataPartitionProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562859)

<a id="sym-562873"></a>

## FPCGMetaDataPartitionProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGMetadataPartitionDataInterface.h, строка 64 · prototype

```
void FPCGMetaDataPartitionProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562860)

<a id="sym-562874"></a>

## UPCGNormalToDensityDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 19 · function

```
void UPCGNormalToDensityDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 19–36

```
21 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("NormalToDensity_GetNormal")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Float, 3))
25 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("NormalToDensity_GetOffset")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Float))
29 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("NormalToDensity_GetStrength")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Float))
33 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("NormalToDensity_GetDensityMode")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint))
```

<a id="sym-562875"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 39 · function

```
FPCGNormalToDensityDataInterfaceParameters, SHADER_PARAMETER(FVector3f,Normal)
```

Границы Ctags · строки 39–48

```
47 Вызывает InOutBuilder.AddNestedStruct<FPCGNormalToDensityDataInterfaceParameters>(UID)
```

<a id="sym-562876"></a>

## UPCGNormalToDensityDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 50 · function

```
void UPCGNormalToDensityDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 50–68

```
52 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
57 Обновляет OutHLSL операцией += с FString::Format(TEXT( "float3 {DataInterfaceName}_Normal;\n" "float {DataInterfaceName}_Offset;\n" "float {DataInterfaceName}_Strength;\n" "uint {DataInterfaceName}_DensityMode;\n" "\n" "float3 NormalToDensity_GetNormal_{DataInterfaceName}() { return {DataInterfaceName}_Normal; }\n" "float NormalToDensity_GetOffset_{DataInterfaceName}() { return {DataInterfaceName}_Offset; }\n" "float NormalToDensity_GetStrength_{DataInterfaceName}() { return {DataInterfaceName}_Strength; }\n" "uint NormalToDensity_GetDensityMode_{DataInterfaceName}() { return {DataInterfaceName}_DensityMode; }\n" ), TemplateArgs)
```

<a id="sym-562877"></a>

## UPCGNormalToDensityDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 70 · function

```
UComputeDataProvider * UPCGNormalToDensityDataInterface::CreateDataProvider() const
```

AST · строки 70–73

```
72 Возвращает NewObject<UPCGNormalToDensityProvider>()
```

<a id="sym-562878"></a>

## UPCGNormalToDensityProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 75 · function

```
FComputeDataProviderRenderProxy * UPCGNormalToDensityProvider::GetRenderProxy()
```

AST · строки 75–86

```
77 Объявляет — const UPCGNormalToDensitySettings* Settings = CastChecked<UPCGNormalToDensitySettings>(GetProducerKernel()->GetSettings());
79 Объявляет — FPCGNormalToDensityDataProviderProxy::FNormalToDensityData_RenderThread ProxyData;
80 Записывает в ProxyData.Normal значение Settings->Normal
81 Записывает в ProxyData.Offset значение Settings->Offset
82 Записывает в ProxyData.Strength значение Settings->Strength
83 Записывает в ProxyData.DensityMode значение Settings->DensityMode
85 Возвращает new FPCGNormalToDensityDataProviderProxy(MoveTemp(ProxyData))
```

<a id="sym-562879"></a>

## FPCGNormalToDensityDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 88 · function

```
bool FPCGNormalToDensityDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 88–91

```
90 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562880"></a>

## FPCGNormalToDensityDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.cpp, строка 93 · function

```
void FPCGNormalToDensityDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 93–105

```
95 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
97 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
99   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
100   Записывает в Parameters.Normal значение static_cast<FVector3f>(Data.Normal)
101   Записывает в Parameters.Offset значение static_cast<float>(Data.Offset)
102   Записывает в Parameters.Strength значение static_cast<float>(Data.Strength)
103   Записывает в Parameters.DensityMode значение static_cast<uint32>(Data.DensityMode)
```

<a id="sym-562881"></a>

## UPCGNormalToDensityDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 21 · function

```
TCHAR const * UPCGNormalToDensityDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGNormalToDensity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("PCGNormalToDensity")
```

<a id="sym-562882"></a>

## UPCGNormalToDensityDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 22 · prototype

```
void UPCGNormalToDensityDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562874)

<a id="sym-562883"></a>

## UPCGNormalToDensityDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 23 · prototype

```
void UPCGNormalToDensityDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562884"></a>

## UPCGNormalToDensityDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 24 · prototype

```
void UPCGNormalToDensityDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562876)

<a id="sym-562885"></a>

## UPCGNormalToDensityDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 25 · prototype

```
UComputeDataProvider * UPCGNormalToDensityDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562877)

<a id="sym-562886"></a>

## UPCGNormalToDensityProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 36 · prototype

```
FComputeDataProviderRenderProxy * UPCGNormalToDensityProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562878)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562887"></a>

## FPCGNormalToDensityDataProviderProxy::FPCGNormalToDensityDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 58 · function

```
FPCGNormalToDensityDataProviderProxy::FPCGNormalToDensityDataProviderProxy(FNormalToDensityData_RenderThread InData)
```

AST · строки 58–60

```
59 Инициализирует — : Data(MoveTemp(InData))
60 Пустое тело функции.
```

<a id="sym-562888"></a>

## FPCGNormalToDensityDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 63 · prototype

```
bool FPCGNormalToDensityDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562879)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562889"></a>

## FPCGNormalToDensityDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGNormalToDensityDataInterface.h, строка 64 · prototype

```
void FPCGNormalToDensityDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562880)

<a id="sym-562890"></a>

## UPCGSkinnedMeshSpawnerDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 45 · function

```
void UPCGSkinnedMeshSpawnerDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 45–112

```
47 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetSelectorAttributeId")) .AddReturnType(EShaderFundamentalType::Uint)
51 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumAttributes")) .AddReturnType(EShaderFundamentalType::Uint)
55 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumPrimitives")) .AddReturnType(EShaderFundamentalType::Uint)
59 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_ShouldApplyBounds")) .AddReturnType(EShaderFundamentalType::Bool)
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveMeshBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3) // Local bounds min .AddParam(EShaderFundamentalType::Uint)
68 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveMeshBoundsMax")) .AddReturnType(EShaderFundamentalType::Float, 3) // Local bounds max .AddParam(EShaderFundamentalType::Uint)
73 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetAttributeIdOffsetStride")) .AddReturnType(EShaderFundamentalType::Uint, 4) .AddParam(EShaderFundamentalType::Uint)
78 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveStringKey")) .AddReturnType(EShaderFundamentalType::Int) // String key .AddParam(EShaderFundamentalType::Uint)
83 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveIndexFromPrimitiveId")) .AddReturnType(EShaderFundamentalType::Uint) // Primitive index .AddParam(EShaderFundamentalType::Int)
88 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveSelectionCDF")) .AddReturnType(EShaderFundamentalType::Float) // CDF value .AddParam(EShaderFundamentalType::Uint)
93 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetSelectedMeshAttributeId")) .AddReturnType(EShaderFundamentalType::Uint)
97 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumCullingCells")) .AddReturnType(EShaderFundamentalType::Int, 3)
101 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumCullingCellsTotal")) .AddReturnType(EShaderFundamentalType::Int)
105 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3)
109 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetBucketExtent")) .AddReturnType(EShaderFundamentalType::Float)
```

<a id="sym-562891"></a>

## SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 116 · function

```
SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<int32>,PrimitiveStringKeys)
```

Границы Ctags · строки 116–129

```
128 Вызывает InOutBuilder.AddNestedStruct<FPCGSkinnedMeshSpawnerDataInterfaceParameters>(UID)
```

<a id="sym-562892"></a>

## UPCGSkinnedMeshSpawnerDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 131 · function

```
void UPCGSkinnedMeshSpawnerDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 131–236

```
133 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("MaxAttributes"), MAX_ATTRIBUTES }, { TEXT("MaxPrimitives"), PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER }, };
140 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_SelectorAttributeId;\n" "uint {DataInterfaceName}_NumAttributes;\n" "uint {DataInterfaceName}_NumPrimitives;\n" "uint {DataInterfaceName}_ApplyBounds;\n" "uint4 {DataInterfaceName}_AttributeIdOffsetStrides[{MaxAttributes}];\n" "StructuredBuffer<float4> {DataInterfaceName}_PrimitiveMeshBoundsMin;\n" "StructuredBuffer<float4> {DataInterfaceName}_PrimitiveMeshBoundsMax;\n" "StructuredBuffer<int> {DataInterfaceName}_PrimitiveStringKeys;\n" "DECLARE_SCALAR_ARRAY(float, {DataInterfaceName}_SelectionCDF, {MaxPrimitives});\n" "\n" "int SMSpawner_GetSelectorAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_SelectorAttributeId;\n" "}\n" "\n" "uint SMSpawner_GetNumAttributes_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumAttributes;\n" "}\n" "\n" "uint4 SMSpawner_GetAttributeIdOffsetStride_{DataInterfaceName}(uint InAttributeIndex)\n" "{\n" "	return {DataInterfaceName}_AttributeIdOffsetStrides[InAttributeIndex];\n" "}\n" "\n" "uint SMSpawner_GetNumPrimitives_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumPrimitives;\n" "}\n" "\n" "bool SMSpawner_ShouldApplyBounds_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_ApplyBounds > 0;\n" "}\n" "\n" "float3 SMSpawner_GetPrimitiveMeshBoundsMin_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return {DataInterfaceName}_PrimitiveMeshBoundsMin[InPrimitiveIndex].xyz;\n" "}\n" "\n" "float3 SMSpawner_GetPrimitiveMeshBoundsMax_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return {DataInterfaceName}_PrimitiveMeshBoundsMax[InPrimitiveIndex].xyz;\n" "}\n" "\n" "int SMSpawner_GetPrimitiveStringKey_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return {DataInterfaceName}_PrimitiveStringKeys[InPrimitiveIndex];\n" "}\n" "\n" "uint SMSpawner_GetPrimitiveIndexFromPrimitiveId_{DataInterfaceName}(int InMeshPathStringKey)\n" "{\n" "	for (uint Index = 0; Index < {DataInterfaceName}_NumPrimitives; ++Index)\n" "	{\n" "		if ({DataInterfaceName}_PrimitiveStringKeys[Index] == InMeshPathStringKey)\n" "		{\n" "			return Index;\n" "		}\n" "	}\n" "	\n" "	return (uint)-1;\n" "}\n" "\n" "float SMSpawner_GetPrimitiveSelectionCDF_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return GET_SCALAR_ARRAY_ELEMENT({DataInterfaceName}_SelectionCDF, InPrimitiveIndex);\n" "}\n" "\n" "int SMSpawner_GetSelectedMeshAttributeId_{DataInterfaceName}()\n" "{\n" "	return -1; \n" // Not currently supported by skinned mesh spawner node. Stubbed here so that single spawner usf can be used. "}\n" "\n" // todo_pcg: Culling cell functions are not implemented for the skinned mesh spawner. Stubs return the // 'no culling' defaults so that the if (NumCullingCellsTotal > 1) block in the USF is skipped. "int3 SMSpawner_GetNumCullingCells_{DataInterfaceName}()\n" "{\n" "	return int3(1, 1, 1);\n" "}\n" "\n" "int SMSpawner_GetNumCullingCellsTotal_{DataInterfaceName}()\n" "{\n" "	return 1;\n" "}\n" "\n" "float3 SMSpawner_GetBoundsMin_{DataInterfaceName}()\n" "{\n" "	return float3(0, 0, 0);\n" "}\n" "\n" "float SMSpawner_GetBucketExtent_{DataInterfaceName}()\n" "{\n" "	return 0.0;\n" "}\n\n" ), TemplateArgs)
```

<a id="sym-562893"></a>

## UPCGSkinnedMeshSpawnerDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 238 · function

```
UComputeDataProvider * UPCGSkinnedMeshSpawnerDataInterface::CreateDataProvider() const
```

AST · строки 238–241

```
240 Возвращает NewObject<UPCGSkinnedMeshSpawnerDataProvider>()
```

<a id="sym-562894"></a>

## UPCGSkinnedMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 243 · function

```
bool UPCGSkinnedMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 243–314

```
245 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread)
246 Вызывает check(InBinding)
248 Если (!Super::PerformPreExecuteReadbacks_GameThread(InBinding))
250   Возвращает false
253 Объявляет — const UPCGSkinnedMeshSpawnerSettings* Settings = CastChecked<UPCGSkinnedMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
256 Если (AnalysisDataIndex == INDEX_NONE)
258   Если (!ensure(Settings->MeshSelectorParameters))
261     Возвращает true
264   Записывает в AnalysisDataIndex значение GetProducerKernel() ? InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGSkinnedMeshSpawnerConstants::InstanceCountsPinLabel) : INDEX_NONE
266   Если (AnalysisDataIndex == INDEX_NONE)
269     Возвращает true
274 Если (!InBinding->ReadbackInputDataToCPU(AnalysisDataIndex))
276   Возвращает false
279 Объявляет — const UPCGParamData* AnalysisResultsData = Cast<UPCGParamData>(InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data);
280 Объявляет — const UPCGMetadata* AnalysisMetadata = AnalysisResultsData ? AnalysisResultsData->ConstMetadata() : nullptr;
282 Объявляет — const FPCGMetadataAttributeBase* AnalysisValueAttributeBase = AnalysisMetadata ? AnalysisMetadata->GetConstAttribute(PCGAttributeAnalysisKernelConstants::ValueAttributeName) : nullptr;
283 Объявляет — const FPCGMetadataAttributeBase* AnalysisCountAttributeBase = AnalysisMetadata ? AnalysisMetadata->GetConstAttribute(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName) : nullptr;
285 Если (AnalysisValueAttributeBase && AnalysisValueAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<int32>::Id && AnalysisCountAttributeBase && AnalysisCountAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<int32>::Id)
288   Объявляет — const FPCGMetadataAttribute<int32>* ValueAttribute = static_cast<const FPCGMetadataAttribute<int32>*>(AnalysisValueAttributeBase);
289   Объявляет — const FPCGMetadataAttribute<int32>* CountAttribute = static_cast<const FPCGMetadataAttribute<int32>*>(AnalysisCountAttributeBase);
291   Объявляет — const int32 NumElements = AnalysisMetadata->GetItemCountForChild();
293   Вызывает StringKeyToInstanceCount.Reserve(NumElements)
296   Цикл — for (int64 MetadataKey = 0; MetadataKey < NumElements; ++MetadataKey)
298     Вызывает StringKeyToInstanceCount.Add(ValueAttribute->GetValue(MetadataKey), CountAttribute->GetValue(MetadataKey))
301 Иначе
303   Вызывает UE_LOGF(LogPCG, Warning, "No analysis data received by static mesh spawner kernel, worst case instance allocations will be made.")
305   Если (InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data->IsA<UPCGProxyForGPUData>())
307     Вызывает UE_LOGF(LogPCG, Error, "Data was not read back.")
310   Возвращает true
313 Возвращает true
```

<a id="sym-562895"></a>

## UPCGSkinnedMeshSpawnerDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 316 · function

```
bool UPCGSkinnedMeshSpawnerDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 316–465

```
318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSkinnedMeshSpawnerDataProvider::PrepareForExecute_GameThread)
319 Вызывает check(InBinding)
320 Объявляет — const UPCGSkinnedMeshSpawnerSettings* Settings = CastChecked<UPCGSkinnedMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
322 Если (!Super::PrepareForExecute_GameThread(InBinding))
324   Возвращает false
327 Если (!bRegisteredPrimitives)
329   Вызывает InBinding->AddMeshSpawnerPrimitives(GetProducerKernel(), {})
330   Записывает в bRegisteredPrimitives значение true
333 Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
334 Объявляет — FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr;
335 Если (!ensure(Context))
337   Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
338   Возвращает true
341 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
342 Если (!ensure(SourceComponent))
344   Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
345   Возвращает true
348 Если (SelectorAttributeId == INDEX_NONE && ensure(Settings->MeshSelectorParameters))
350   Объявляет — const FName SelectorName = Settings->MeshSelectorParameters->MeshAttribute.GetName();
351   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
353   Если (!ensure(InputDataDesc))
355     Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
356     Возвращает true
359   Объявляет — bool bAnyPointsPresent = false;
361   Перебор — for (const FPCGDataDesc& Desc : InputDataDesc->GetDataDescriptions())
363     Если (Desc.GetElementCount().X <= 0)
365       Переходит к следующей итерации — continue;
368     Записывает в bAnyPointsPresent значение true
370     Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : Desc.GetAttributeDescriptions())
372       Если (AttributeDesc.GetAttributeKey().GetIdentifier().Name == SelectorName && AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey)
374         Записывает в SelectorAttributeId значение AttributeDesc.GetAttributeId()
375         Выходит из ближайшего цикла или switch — break;
379     Если (SelectorAttributeId != INDEX_NONE)
381       Выходит из ближайшего цикла или switch — break;
385   Если (SelectorAttributeId == INDEX_NONE)
388     Если (bAnyPointsPresent)
390       Вызывает PCG_KERNEL_VALIDATION_ERR(Context, Settings, FText::Format( LOCTEXT("MeshSelectorAttributeNotFound", "Mesh selector attribute '{0}' not found."), FText::FromName(SelectorName)))
395     Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
396     Возвращает true
399   Если (Context->AsyncState.ShouldStop())
401     Возвращает false
405 Если (!bPrimitiveDescriptorsCreated)
407   Вызывает CreatePrimitiveDescriptors(Context, InBinding)
409   Перебор — for (const FPCGSoftSkinnedMeshComponentDescriptor& PrimitiveDescriptor : PrimitiveDescriptors)
411     Вызывает UE_LOGF(LogPCG, Verbose, "Request '%ls' to load.", *PrimitiveDescriptor.SkinnedAsset.ToString())
413     Вызывает PrimitiveDescriptor.SkinnedAsset.LoadAsync({})
416   Записывает в bPrimitiveDescriptorsCreated значение true
418   Если (Context->AsyncState.ShouldStop())
420     Возвращает false
424 Если (!bStaticMeshesLoaded)
426   Перебор — for (const FPCGSoftSkinnedMeshComponentDescriptor& PrimitiveDescriptor : PrimitiveDescriptors)
428     Если (PrimitiveDescriptor.SkinnedAsset.IsPending())
430       Вызывает UE_LOGF(LogPCG, Verbose, "Waiting for '%ls' to load.", *PrimitiveDescriptor.SkinnedAsset.ToString())
432       Возвращает false
436   Записывает в bStaticMeshesLoaded значение true
439 Если (!bPrimitivesSetUp)
441   Если (!SetupPrimitives(Context, InBinding))
443     Возвращает false
446   Записывает в bPrimitivesSetUp значение true
448   Если (NumPrimitivesSetup > 0)
450     Вызывает SourceComponent->NotifyProceduralInstancesInUse()
453     Возвращает false
455   Иначе
458     Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
459     Возвращает true
463 Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
464 Возвращает true
```

<a id="sym-562896"></a>

## UPCGSkinnedMeshSpawnerDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 467 · function

```
FComputeDataProviderRenderProxy * UPCGSkinnedMeshSpawnerDataProvider::GetRenderProxy()
```

AST · строки 467–470

```
469 Возвращает new FPCGSkinnedMeshSpawnerDataProviderProxy(AttributeIdOffsetStrides, SelectorAttributeId, PrimitiveStringKeys, PrimitiveSelectionCDF, PrimitiveMeshBounds)
```

<a id="sym-562897"></a>

## UPCGSkinnedMeshSpawnerDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 472 · function

```
void UPCGSkinnedMeshSpawnerDataProvider::Reset()
```

AST · строки 472–491

```
474 Вызывает Super::Reset()
476 Вызывает AttributeIdOffsetStrides.Empty()
477 Вызывает PrimitiveStringKeys.Empty()
478 Вызывает PrimitiveMeshBounds.Empty()
479 Вызывает PrimitiveSelectionCDF.Empty()
480 Записывает в SelectorAttributeId значение INDEX_NONE
481 Записывает в NumInputPoints значение 0
482 Вызывает StringKeyToInstanceCount.Empty()
483 Записывает в AnalysisDataIndex значение INDEX_NONE
484 Записывает в bPrimitiveDescriptorsCreated значение false
485 Вызывает PrimitiveDescriptors.Empty()
486 Записывает в CustomFloatCount значение 0
487 Записывает в bPrimitivesSetUp значение false
488 Записывает в NumPrimitivesSetup значение 0
489 Записывает в bRegisteredPrimitives значение false
490 Записывает в bStaticMeshesLoaded значение false
```

<a id="sym-562898"></a>

## UPCGSkinnedMeshSpawnerDataProvider::CreatePrimitiveDescriptors

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 493 · function

```
void UPCGSkinnedMeshSpawnerDataProvider::CreatePrimitiveDescriptors(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

AST · строки 493–669

```
495 Вызывает PrimitiveDescriptors.Empty()
497 Объявляет — const UPCGSkinnedMeshSpawnerSettings* Settings = CastChecked<UPCGSkinnedMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
499 Объявляет — AActor* TargetActor = Settings->TargetActor.Get() ? Settings->TargetActor.Get() : InContext->GetTypedExecutionTarget<AActor>();
500 Если (!ensure(Settings->MeshSelectorParameters) || !ensure(TargetActor))
502   Завершает вызов без значения
505 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
507 Если (!ensure(InputDataDesc))
509   Завершает вызов без значения
512 Объявляет — const int32 TotalInputPointCount = InputDataDesc->ComputeTotalElementCount();
513 Если (TotalInputPointCount == 0)
515   Завершает вызов без значения
518 Если (TotalInputPointCount >= MAX_INSTANCE_ID)
520   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("TooManyInstances", "Tried to spawn too many instances ({0}), procedural ISM component creation skipped and instances will not be rendered."), TotalInputPointCount))
521   Завершает вызов без значения
524 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
525 Если (!SourceComponent)
527   Завершает вызов без значения
530 Объявляет — const TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> AttributeSelectors = Settings->InstanceDataPackerParameters ? Settings->InstanceDataPackerParameters->GetAttributeSelectors() : TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>>();
532 Если (AttributeSelectors.IsSet())
534   Перебор — for (const FPCGAttributePropertyInputSelector& AttributeSelector : AttributeSelectors.GetValue())
536     Объявляет — const FName AttributeName = AttributeSelector.GetAttributeName();
538     Если (!AttributeSelector.IsBasicAttribute() || AttributeName == PCGMetadataAttributeConstants::LastAttributeName)
540       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("OnlyBasicAttributesSupported", "Attribute '{0}' is invalid. GPU instance packer implementation currently only supports basic attributes."), AttributeSelector.GetDisplayText()))
542       Переходит к следующей итерации — continue;
545     Если (AttributeName == NAME_None)
547       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("InstanceDataAttributeInvalid", "Invalid instance data attribute specified '{0}'."), FText::FromName(AttributeName)))
550       Переходит к следующей итерации — continue;
553     Если (!InputDataDesc->ContainsAttributeOnAnyData(AttributeName))
555       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("InstanceDataAttributeNotFound", "Instance data attribute '{0}' not found."), FText::FromName(AttributeName)))
558       Переходит к следующей итерации — continue;
562   Вызывает PCGMeshSpawnerPackingHelpers::ComputeCustomFloatPacking(InContext, Settings, AttributeSelectors.GetValue(), InputDataDesc, CustomFloatCount, AttributeIdOffsetStrides)
565 Если (Settings->MeshSelectorParameters)
567   Объявляет — const FName SelectorName = Settings->MeshSelectorParameters->MeshAttribute.GetName();
570   Если (StringKeyToInstanceCount.IsEmpty())
572     Перебор — for (const FPCGDataDesc& Desc : InputDataDesc->GetDataDescriptions())
574       Если (Desc.GetElementCount().X <= 0)
576         Переходит к следующей итерации — continue;
579       Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : Desc.GetAttributeDescriptions())
581         Если (AttributeDesc.GetAttributeKey().GetIdentifier().Name == SelectorName)
583           Если (AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey)
585             Перебор — for (int32 AttributeStringKeyValue : AttributeDesc.GetUniqueStringKeys())
587               Если (AttributeStringKeyValue > 0)
589                 Обновляет StringKeyToInstanceCount.FindOrAdd(AttributeStringKeyValue, 0) операцией += с Desc.GetElementCount().X
595           Иначе
599             Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format( LOCTEXT("MeshSelectorAttributeNotUsable", "Attribute '{0}' not usable for mesh selection, only attributes of type String Key are supported."), FText::FromName(SelectorName)))
608   Вызывает PrimitiveDescriptors.Reserve(StringKeyToInstanceCount.Num())
610   Перебор — for (const TPair<int32, uint32>& StringKeyAndInstanceCount : StringKeyToInstanceCount)
612     Если (StringKeyAndInstanceCount.Value == 0)
614       Переходит к следующей итерации — continue;
617     Если (!ensure(InBinding->GetStringTable().IsValidIndex(StringKeyAndInstanceCount.Key)))
619       Переходит к следующей итерации — continue;
622     Объявляет — const FString& MeshPathString = InBinding->GetStringTable()[StringKeyAndInstanceCount.Key];
623     Если (MeshPathString.IsEmpty())
625       Переходит к следующей итерации — continue;
628     Если (PrimitiveDescriptors.Num() >= PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER)
630       Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format(PCGSkinnedMeshSpawnerDataInterface::TooManyPrimitivesFormat, FText::FromString(FString::FromInt(PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER))))
633       Выходит из ближайшего цикла или switch — break;
636     Объявляет — FPCGSoftSkinnedMeshComponentDescriptor Descriptor{};
638     Записывает в Descriptor значение Settings->MeshSelectorParameters->TemplateDescriptor
639     Записывает в Descriptor.bIsInstanceDataGPUOnly значение true
640     Записывает в Descriptor.PrimitiveBoundsOverride значение SourceComponent->GetGridBounds()
641     Записывает в Descriptor.NumInstancesGPUOnly значение StringKeyAndInstanceCount.Value
642     Записывает в Descriptor.NumCustomDataFloatsGPUOnly значение CustomFloatCount
643     Записывает в Descriptor.SkinnedAsset значение FSoftObjectPath(MeshPathString)
644     Записывает в Descriptor.bAffectDynamicIndirectLighting значение false
645     Записывает в Descriptor.bAffectDistanceFieldLighting значение false
648     Если (!ensure(Descriptor.NumInstancesGPUOnly <= TotalInputPointCount))
650       Записывает в Descriptor.NumInstancesGPUOnly значение TotalInputPointCount
653     Вызывает PrimitiveStringKeys.Add(StringKeyAndInstanceCount.Key)
654     Вызывает PrimitiveDescriptors.Add(MoveTemp(Descriptor))
657   Вызывает PrimitiveSelectionCDF.SetNumZeroed(PrimitiveDescriptors.Num())
660 Объявляет — FPCGSpawnerPrimitives& Primitives = InBinding->FindOrAddMeshSpawnerPrimitives(GetProducerKernel());
661 Записывает в Primitives.NumCustomFloats значение CustomFloatCount
662 Записывает в Primitives.AttributeIdOffsetStrides значение AttributeIdOffsetStrides
663 Записывает в Primitives.SelectorAttributeId значение SelectorAttributeId
664 Записывает в Primitives.SelectionCDF значение PrimitiveSelectionCDF
665 Записывает в Primitives.PrimitiveMeshBounds значение PrimitiveMeshBounds
```

<a id="sym-562899"></a>

## UPCGSkinnedMeshSpawnerDataProvider::SetupPrimitives

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 671 · function

```
bool UPCGSkinnedMeshSpawnerDataProvider::SetupPrimitives(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

AST · строки 671–728

```
673 Если (PrimitiveDescriptors.IsEmpty())
675   Возвращает true
678 Объявляет — const UPCGSkinnedMeshSpawnerSettings* Settings = CastChecked<UPCGSkinnedMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
680 Объявляет — AActor* TargetActor = Settings->TargetActor.Get() ? Settings->TargetActor.Get() : InContext->GetTypedExecutionTarget<AActor>();
681 Если (!ensure(TargetActor))
683   Возвращает true
686 Объявляет — FPCGSpawnerPrimitives* Primitives = InBinding->FindMeshSpawnerPrimitives(GetProducerKernel());
687 Если (!Primitives)
689   Возвращает true
692 Объявляет — TSharedPtr<FPCGPrimitiveFactoryISKMC> Factory;
694 Если (!Primitives->PrimitiveFactory)
696   Записывает в Factory значение MakeShared<FPCGPrimitiveFactoryISKMC>()
698   Записывает в Primitives->PrimitiveFactory значение Factory
700   Объявляет — FPCGPrimitiveFactoryISKMC::FParameters Params;
701   Записывает в Params.Descriptors значение PrimitiveDescriptors
702   Записывает в Params.TargetActor значение TargetActor
704   Вызывает Factory->Initialize(MoveTemp(Params))
706 Иначе
708   Записывает в Factory значение StaticCastSharedPtr<FPCGPrimitiveFactoryISKMC>(Primitives->PrimitiveFactory)
711 Если (!Factory->Create(InContext))
714   Возвращает false
717 Если (Settings->bApplyMeshBoundsToPoints)
719   Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < Factory->GetNumPrimitives(); ++PrimitiveIndex)
721     Вызывает PrimitiveMeshBounds.Add(Factory->GetMeshBounds(PrimitiveIndex))
725 Записывает в NumPrimitivesSetup значение Factory->GetNumPrimitives()
727 Возвращает true
```

<a id="sym-562900"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::FPCGSkinnedMeshSpawnerDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 730 · function

```
FPCGSkinnedMeshSpawnerDataProviderProxy::FPCGSkinnedMeshSpawnerDataProviderProxy(const TArray<FUintVector4> & InAttributeIdOffsetStrides,int32 InSelectorAttributeId,const TArray<int32> & InPrimitiveStringKeys,TArray<float> InSelectionCDF,const TArray<FBox> & InPrimitiveMeshBounds)
```

AST · строки 730–749

```
736 Инициализирует — : AttributeIdOffsetStrides(InAttributeIdOffsetStrides) , SelectionCDF(InSelectionCDF) , SelectorAttributeId(InSelectorAttributeId) , PrimitiveStringKeys(InPrimitiveStringKeys)
741 Вызывает PrimitiveMeshBoundsMin.Reserve(InPrimitiveMeshBounds.Num())
742 Вызывает PrimitiveMeshBoundsMax.Reserve(InPrimitiveMeshBounds.Num())
744 Цикл — for (int Index = 0; Index < InPrimitiveMeshBounds.Num(); ++Index)
746   Вызывает PrimitiveMeshBoundsMin.Add(FVector4f(InPrimitiveMeshBounds[Index].Min.X, InPrimitiveMeshBounds[Index].Min.Y, InPrimitiveMeshBounds[Index].Min.Z, /*Unused*/0.0f))
747   Вызывает PrimitiveMeshBoundsMax.Add(FVector4f(InPrimitiveMeshBounds[Index].Max.X, InPrimitiveMeshBounds[Index].Max.Y, InPrimitiveMeshBounds[Index].Max.Z, /*Unused*/0.0f))
```

<a id="sym-562901"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 751 · function

```
bool FPCGSkinnedMeshSpawnerDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 751–754

```
753 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562902"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 756 · function

```
void FPCGSkinnedMeshSpawnerDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 756–801

```
758 Вызывает LLM_SCOPE_BYTAG(PCG)
760 Если (!PrimitiveStringKeys.IsEmpty())
762   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveStringKeys.GetTypeSize(), PrimitiveStringKeys.Num());
764   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGSkinnedMeshSpawner_PrimitiveStringKeys"));
765   Записывает в PrimitiveStringKeysBufferSRV значение GraphBuilder.CreateSRV(Buffer)
767   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveStringKeys))
769 Иначе
771   Записывает в PrimitiveStringKeysBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveStringKeys.GetTypeSize())))
774 Если (!PrimitiveMeshBoundsMin.IsEmpty())
776   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveMeshBoundsMin.GetTypeSize(), PrimitiveMeshBoundsMin.Num());
778   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGSkinnedMeshSpawner_PrimitiveMeshBoundsMin"));
779   Записывает в PrimitiveMeshBoundsMinBufferSRV значение GraphBuilder.CreateSRV(Buffer)
781   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveMeshBoundsMin))
783 Иначе
785   Записывает в PrimitiveMeshBoundsMinBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveMeshBoundsMin.GetTypeSize())))
788 Если (!PrimitiveMeshBoundsMax.IsEmpty())
790   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveMeshBoundsMax.GetTypeSize(), PrimitiveMeshBoundsMax.Num());
792   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGSkinnedMeshSpawner_PrimitiveMeshBoundsMax"));
793   Записывает в PrimitiveMeshBoundsMaxBufferSRV значение GraphBuilder.CreateSRV(Buffer)
795   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveMeshBoundsMax))
797 Иначе
799   Записывает в PrimitiveMeshBoundsMaxBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveMeshBoundsMax.GetTypeSize())))
```

<a id="sym-562903"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.cpp, строка 803 · function

```
void FPCGSkinnedMeshSpawnerDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 803–831

```
805 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
806 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
808   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
810   Записывает в Parameters.NumAttributes значение AttributeIdOffsetStrides.Num()
811   Записывает в Parameters.NumPrimitives значение SelectionCDF.Num()
812   Записывает в Parameters.SelectorAttributeId значение SelectorAttributeId
814   Цикл — for (int32 Index = 0; Index < AttributeIdOffsetStrides.Num(); ++Index)
816     Записывает в Parameters.AttributeIdOffsetStrides[Index] значение AttributeIdOffsetStrides[Index]
819   Записывает в Parameters.PrimitiveStringKeys значение PrimitiveStringKeysBufferSRV
821   Цикл — for (int32 Index = 0; Index < SelectionCDF.Num(); ++Index)
823     Записывает в GET_SCALAR_ARRAY_ELEMENT(Parameters.SelectionCDF, Index) значение SelectionCDF[Index]
826   Записывает в Parameters.ApplyBounds значение PrimitiveMeshBoundsMin.IsEmpty() ? 0 : 1
828   Записывает в Parameters.PrimitiveMeshBoundsMin значение PrimitiveMeshBoundsMinBufferSRV
829   Записывает в Parameters.PrimitiveMeshBoundsMax значение PrimitiveMeshBoundsMaxBufferSRV
```

<a id="sym-562904"></a>

## UPCGSkinnedMeshSpawnerDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 25 · function

```
TCHAR const * UPCGSkinnedMeshSpawnerDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGSkinnedMeshSpawner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("PCGSkinnedMeshSpawner")
```

<a id="sym-562905"></a>

## UPCGSkinnedMeshSpawnerDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 26 · prototype

```
void UPCGSkinnedMeshSpawnerDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562890)

<a id="sym-562906"></a>

## UPCGSkinnedMeshSpawnerDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 27 · prototype

```
void UPCGSkinnedMeshSpawnerDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562907"></a>

## UPCGSkinnedMeshSpawnerDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 28 · prototype

```
void UPCGSkinnedMeshSpawnerDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562892)

<a id="sym-562908"></a>

## UPCGSkinnedMeshSpawnerDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 29 · prototype

```
UComputeDataProvider * UPCGSkinnedMeshSpawnerDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562893)

<a id="sym-562909"></a>

## UPCGSkinnedMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 42 · prototype

```
bool UPCGSkinnedMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562894)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562910"></a>

## UPCGSkinnedMeshSpawnerDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 43 · prototype

```
bool UPCGSkinnedMeshSpawnerDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562895)

<a id="sym-562911"></a>

## UPCGSkinnedMeshSpawnerDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 44 · prototype

```
FComputeDataProviderRenderProxy * UPCGSkinnedMeshSpawnerDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562896)

<a id="sym-562912"></a>

## UPCGSkinnedMeshSpawnerDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 45 · prototype

```
void UPCGSkinnedMeshSpawnerDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562897)

<a id="sym-562913"></a>

## UPCGSkinnedMeshSpawnerDataProvider::CreatePrimitiveDescriptors

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 48 · prototype

```
void UPCGSkinnedMeshSpawnerDataProvider::CreatePrimitiveDescriptors(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562898)

<a id="sym-562914"></a>

## UPCGSkinnedMeshSpawnerDataProvider::SetupPrimitives

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 51 · prototype

```
bool UPCGSkinnedMeshSpawnerDataProvider::SetupPrimitives(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562899)

Комментарий исходника

```
Setup Procedural ISMCs. Returns true if at least one component was set up.
```

<a id="sym-562915"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::FPCGSkinnedMeshSpawnerDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 98 · prototype

```
FPCGSkinnedMeshSpawnerDataProviderProxy::FPCGSkinnedMeshSpawnerDataProviderProxy(const TArray<FUintVector4> & InAttributeIdOffsetStrides,int32 InSelectorAttributeId,const TArray<int32> & InPrimitiveStringKeys,TArray<float> InSelectionCDF,const TArray<FBox> & InPrimitiveMeshBounds)
```

[Разбор связанной реализации](symbols-0563.md#sym-562900)

<a id="sym-562916"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 106 · prototype

```
bool FPCGSkinnedMeshSpawnerDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562901)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562917"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 107 · prototype

```
void FPCGSkinnedMeshSpawnerDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562902)

<a id="sym-562918"></a>

## FPCGSkinnedMeshSpawnerDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGSkinnedMeshSpawnerDataInterface.h, строка 108 · prototype

```
void FPCGSkinnedMeshSpawnerDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562903)

<a id="sym-562919"></a>

## UPCGStaticMeshSpawnerDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 66 · function

```
void UPCGStaticMeshSpawnerDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 66–133

```
68 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetSelectorAttributeId")) .AddReturnType(EShaderFundamentalType::Uint)
72 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumAttributes")) .AddReturnType(EShaderFundamentalType::Uint)
76 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumPrimitives")) .AddReturnType(EShaderFundamentalType::Uint)
80 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_ShouldApplyBounds")) .AddReturnType(EShaderFundamentalType::Bool)
84 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveMeshBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3) // Local bounds min .AddParam(EShaderFundamentalType::Uint)
89 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveMeshBoundsMax")) .AddReturnType(EShaderFundamentalType::Float, 3) // Local bounds max .AddParam(EShaderFundamentalType::Uint)
94 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetAttributeIdOffsetStride")) .AddReturnType(EShaderFundamentalType::Uint, 4) .AddParam(EShaderFundamentalType::Uint)
99 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveStringKey")) .AddReturnType(EShaderFundamentalType::Int) // String key .AddParam(EShaderFundamentalType::Uint)
104 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveIndexFromPrimitiveId")) .AddReturnType(EShaderFundamentalType::Uint) // Primitive index .AddParam(EShaderFundamentalType::Int)
109 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetPrimitiveSelectionCDF")) .AddReturnType(EShaderFundamentalType::Float) // CDF value .AddParam(EShaderFundamentalType::Uint)
114 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetSelectedMeshAttributeId")) .AddReturnType(EShaderFundamentalType::Uint)
118 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumCullingCells")) .AddReturnType(EShaderFundamentalType::Int, 3)
122 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetNumCullingCellsTotal")) .AddReturnType(EShaderFundamentalType::Int)
126 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetBoundsMin")) .AddReturnType(EShaderFundamentalType::Float, 3)
130 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("SMSpawner_GetBucketExtent")) .AddReturnType(EShaderFundamentalType::Float)
```

<a id="sym-562920"></a>

## SHADER_PARAMETER_RDG_BUFFER_SRV

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 137 · function

```
SHADER_PARAMETER_RDG_BUFFER_SRV(StructuredBuffer<int32>,PrimitiveIds)
```

Границы Ctags · строки 137–156

```
155 Вызывает InOutBuilder.AddNestedStruct<FPCGStaticMeshSpawnerDataInterfaceParameters>(UID)
```

<a id="sym-562921"></a>

## UPCGStaticMeshSpawnerDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 158 · function

```
void UPCGStaticMeshSpawnerDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 158–268

```
160 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, { TEXT("MaxAttributes"), MAX_ATTRIBUTES }, { TEXT("MaxPrimitives"), PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER }, };
167 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_SelectorAttributeId;\n" "uint {DataInterfaceName}_NumAttributes;\n" "uint {DataInterfaceName}_NumPrimitives;\n" "uint {DataInterfaceName}_ApplyBounds;\n" "int {DataInterfaceName}_SelectedMeshAttributeId;\n" "uint4 {DataInterfaceName}_AttributeIdOffsetStrides[{MaxAttributes}];\n" "int3 {DataInterfaceName}_NumCullingCells;\n" "int {DataInterfaceName}_NumCullingCellsTotal;\n" "float3 {DataInterfaceName}_BoundsMin;\n" "float {DataInterfaceName}_BucketExtent;\n" "\n" "StructuredBuffer<float4> {DataInterfaceName}_PrimitiveMeshBoundsMin;\n" "StructuredBuffer<float4> {DataInterfaceName}_PrimitiveMeshBoundsMax;\n" "StructuredBuffer<int> {DataInterfaceName}_PrimitiveIds;\n" "StructuredBuffer<int> {DataInterfaceName}_PrimitiveStringKeys;\n" "DECLARE_SCALAR_ARRAY(float, {DataInterfaceName}_SelectionCDF, {MaxPrimitives});\n" "\n" "int SMSpawner_GetSelectorAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_SelectorAttributeId;\n" "}\n" "\n" "uint SMSpawner_GetNumAttributes_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumAttributes;\n" "}\n" "\n" "uint4 SMSpawner_GetAttributeIdOffsetStride_{DataInterfaceName}(uint InAttributeIndex)\n" "{\n" "	return {DataInterfaceName}_AttributeIdOffsetStrides[InAttributeIndex];\n" "}\n" "\n" "uint SMSpawner_GetNumPrimitives_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumPrimitives;\n" "}\n" "\n" "bool SMSpawner_ShouldApplyBounds_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_ApplyBounds > 0;\n" "}\n" "\n" "float3 SMSpawner_GetPrimitiveMeshBoundsMin_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return {DataInterfaceName}_PrimitiveMeshBoundsMin[InPrimitiveIndex].xyz;\n" "}\n" "\n" "float3 SMSpawner_GetPrimitiveMeshBoundsMax_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return {DataInterfaceName}_PrimitiveMeshBoundsMax[InPrimitiveIndex].xyz;\n" "}\n" "\n" "int SMSpawner_GetPrimitiveStringKey_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return {DataInterfaceName}_PrimitiveStringKeys[InPrimitiveIndex];\n" "}\n" "\n" "uint SMSpawner_GetPrimitiveIndexFromPrimitiveId_{DataInterfaceName}(int InPrimitiveId)\n" "{\n" "	for (uint Index = 0; Index < {DataInterfaceName}_NumPrimitives; ++Index)\n" "	{\n" "		if ({DataInterfaceName}_PrimitiveIds[Index] == InPrimitiveId)\n" "		{\n" "			return Index;\n" "		}\n" "	}\n" "	\n" "	return (uint)-1;\n" "}\n" "\n" "float SMSpawner_GetPrimitiveSelectionCDF_{DataInterfaceName}(uint InPrimitiveIndex)\n" "{\n" "	return GET_SCALAR_ARRAY_ELEMENT({DataInterfaceName}_SelectionCDF, InPrimitiveIndex);\n" "}\n" "\n" "int SMSpawner_GetSelectedMeshAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_SelectedMeshAttributeId;\n" "}\n" "\n" "int3 SMSpawner_GetNumCullingCells_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumCullingCells;\n" "}\n" "\n" "int SMSpawner_GetNumCullingCellsTotal_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_NumCullingCellsTotal;\n" "}\n" "\n" "float3 SMSpawner_GetBoundsMin_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_BoundsMin;\n" "}\n" "\n" "float SMSpawner_GetBucketExtent_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_BucketExtent;\n" "}\n" ), TemplateArgs)
```

<a id="sym-562922"></a>

## UPCGStaticMeshSpawnerDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 270 · function

```
UComputeDataProvider * UPCGStaticMeshSpawnerDataInterface::CreateDataProvider() const
```

AST · строки 270–273

```
272 Возвращает NewObject<UPCGStaticMeshSpawnerDataProvider>()
```

<a id="sym-562923"></a>

## UPCGStaticMeshSpawnerDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 275 · function

```
void UPCGStaticMeshSpawnerDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

AST · строки 275–291

```
277 Вызывает Super::Initialize(InDataInterface, InBinding, InInputMask, InOutputMask)
279 Объявляет — const UPCGStaticMeshSpawnerSettings* Settings = CastChecked<UPCGStaticMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
280 Записывает в bSpawningByAttribute значение !!Cast<UPCGMeshSelectorByAttribute>(Settings->MeshSelectorParameters)
281 Записывает в bSpawningByPrimitiveData значение !!Cast<UPCGMeshSelectorPrimitiveData>(Settings->MeshSelectorParameters)
283 Объявляет — UPCGDataBinding* Binding = CastChecked<UPCGDataBinding>(InBinding);
285 Записывает в NumCullingCells значение Binding->GetMaxNumCullingCells(Settings->GetCullingCellSize())
286 Записывает в CullingCellExtent значение static_cast<float>(Settings->GetCullingCellSize())
288 Записывает в NumCullingCellsTotal значение NumCullingCells.X * NumCullingCells.Y * NumCullingCells.Z
290 Записывает в BoundsMin значение FVector3f(Binding->GetExecutionSource()->GetExecutionState().GetBounds().Min)
```

<a id="sym-562924"></a>

## UPCGStaticMeshSpawnerDataProvider::ReadbackMeshSelectionData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 293 · function

```
bool UPCGStaticMeshSpawnerDataProvider::ReadbackMeshSelectionData(UPCGDataBinding * InBinding)
```

AST · строки 293–307

```
295 Если (!bSpawningByAttribute && !bSpawningByPrimitiveData)
298   Возвращает true
301 Если (AnalysisDataIndex == INDEX_NONE)
303   Записывает в AnalysisDataIndex значение GetProducerKernel() ? InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGStaticMeshSpawnerKernelConstants::InstanceCountsPinLabel) : INDEX_NONE
306 Возвращает AnalysisDataIndex == INDEX_NONE || InBinding->ReadbackInputDataToCPU(AnalysisDataIndex)
```

<a id="sym-562925"></a>

## UPCGStaticMeshSpawnerDataProvider::ReadbackPrimitiveData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 309 · function

```
bool UPCGStaticMeshSpawnerDataProvider::ReadbackPrimitiveData(UPCGDataBinding * InBinding)
```

AST · строки 309–322

```
311 Если (!bSpawningByPrimitiveData)
313   Возвращает true
316 Если (PrimitiveDataIndex == INDEX_NONE)
318   Записывает в PrimitiveDataIndex значение GetProducerKernel() ? InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGStaticMeshSpawnerKernelConstants::PrimitiveTablePinLabel) : INDEX_NONE
321 Возвращает PrimitiveDataIndex == INDEX_NONE || InBinding->ReadbackInputDataToCPU(PrimitiveDataIndex)
```

<a id="sym-562926"></a>

## UPCGStaticMeshSpawnerDataProvider::ReadbackCullingCellMinMaxPositionData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 324 · function

```
bool UPCGStaticMeshSpawnerDataProvider::ReadbackCullingCellMinMaxPositionData(UPCGDataBinding * InBinding)
```

AST · строки 324–337

```
326 Если (!bSpawningByAttribute && !bSpawningByPrimitiveData)
328   Возвращает true
331 Если (CullingCellMinMaxPositionDataIndex == INDEX_NONE)
333   Записывает в CullingCellMinMaxPositionDataIndex значение GetProducerKernel() ? InBinding->GetFirstInputDataIndex(GetProducerKernel(), PCGStaticMeshSpawnerKernelConstants::CullingCellMinMaxPositionsPinLabel) : INDEX_NONE
336 Возвращает CullingCellMinMaxPositionDataIndex == INDEX_NONE || InBinding->ReadbackInputDataToCPU(CullingCellMinMaxPositionDataIndex)
```

<a id="sym-562927"></a>

## UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 339 · function

```
bool UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 339–557

```
341 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread)
342 Вызывает check(InBinding)
344 Если (!Super::PerformPreExecuteReadbacks_GameThread(InBinding))
346   Возвращает false
349 Объявляет — const bool bAnalysisDataReadBack = ReadbackMeshSelectionData(InBinding);
350 Объявляет — const bool bPrimitiveDataReadBack = ReadbackPrimitiveData(InBinding);
351 Объявляет — const bool bCullingCellMinMaxPositionDataReadBack = ReadbackCullingCellMinMaxPositionData(InBinding);
353 Если (!bAnalysisDataReadBack || !bPrimitiveDataReadBack || !bCullingCellMinMaxPositionDataReadBack)
355   Возвращает false
358 Объявляет — const UPCGData* AnalysisData = InBinding->GetInputDataCollection().TaggedData.IsValidIndex(AnalysisDataIndex) ? InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data : nullptr;
360 Если (const UPCGParamData* AnalysisResultsData = Cast<UPCGParamData>(AnalysisData))
362   Объявляет — const UPCGMetadata* AnalysisMetadata = AnalysisResultsData->ConstMetadata();
363   Вызывает check(AnalysisMetadata)
365   Объявляет — const FPCGMetadataAttributeBase* AnalysisValueAttributeBase = AnalysisMetadata->GetConstAttribute(PCGAttributeAnalysisKernelConstants::ValueAttributeName);
366   Объявляет — const FPCGMetadataAttributeBase* AnalysisCountAttributeBase = AnalysisMetadata->GetConstAttribute(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName);
368   Если (AnalysisValueAttributeBase && AnalysisValueAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<int32>::Id && AnalysisCountAttributeBase && AnalysisCountAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<int32>::Id)
371     Объявляет — const FPCGMetadataAttribute<int32>* ValueAttribute = static_cast<const FPCGMetadataAttribute<int32>*>(AnalysisValueAttributeBase);
372     Объявляет — const FPCGMetadataAttribute<int32>* CountAttribute = static_cast<const FPCGMetadataAttribute<int32>*>(AnalysisCountAttributeBase);
374     Объявляет — const int32 NumElements = AnalysisMetadata->GetItemCountForChild();
376     Объявляет — int32 LastPrimitiveId = INDEX_NONE;
377     Объявляет — uint32 CellId = 0;
378     Объявляет — TArray<FPCGInstanceRange>* CurrentInstanceRanges = nullptr;
381     Цикл — for (int64 MetadataKey = 0; MetadataKey < NumElements; ++MetadataKey)
383       Объявляет — const int32 PrimitiveId = ValueAttribute->GetValue(MetadataKey);
384       Объявляет — const int32 InstanceCount = CountAttribute->GetValue(MetadataKey);
386       Если (LastPrimitiveId != PrimitiveId)
389         Записывает в CellId значение 0
392         Записывает в CurrentInstanceRanges значение &PrimitiveIdToInstanceRanges.FindOrAdd(PrimitiveId)
395       Записывает в LastPrimitiveId значение PrimitiveId
397       Если (InstanceCount > 0)
399         Вызывает CurrentInstanceRanges->Add(FPCGInstanceRange(InstanceCount, CellId))
402       Операция — ++CellId
405   Иначе
407     Вызывает UE_LOGF(LogPCG, Warning, "No analysis data received by static mesh spawner kernel, worst case instance allocations will be made.")
409     Если (InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data->IsA<UPCGProxyForGPUData>())
411       Вызывает UE_LOGF(LogPCG, Error, "Data was not read back.")
414     Возвращает true
417 Иначе
417   Если (const UPCGRawBufferData* RawAnalysisData = Cast<UPCGRawBufferData>(AnalysisData))
422     Объявляет — const int32 NumUints = RawAnalysisData->GetNumUint32s();
423     Вызывает ensure((NumUints % 2) == 0)
425     Объявляет — int32 LastPrimitiveId = INDEX_NONE;
426     Объявляет — uint32 CellId = 0;
427     Объявляет — TArray<FPCGInstanceRange>* CurrentInstanceRanges = nullptr;
429     Объявляет — const uint32* RawData = RawAnalysisData->GetConstData().GetData();
430     Цикл — for (const uint32* It = RawData; It < RawData + NumUints; It += 2)
432       Объявляет — const int32 PrimitiveId = static_cast<int32>(It[0]);
433       Объявляет — const uint32 InstanceCount = It[1];
435       Если (LastPrimitiveId != PrimitiveId)
438         Записывает в CellId значение 0
441         Записывает в CurrentInstanceRanges значение &PrimitiveIdToInstanceRanges.FindOrAdd(PrimitiveId)
444       Записывает в LastPrimitiveId значение PrimitiveId
446       Если (InstanceCount > 0)
448         Вызывает CurrentInstanceRanges->Add(FPCGInstanceRange(InstanceCount, CellId))
451       Операция — ++CellId
455 Объявляет — const UPCGData* CullingCellMinMaxPosData = InBinding->GetInputDataCollection().TaggedData.IsValidIndex(CullingCellMinMaxPositionDataIndex) ? InBinding->GetInputDataCollection().TaggedData[CullingCellMinMaxPositionDataIndex].Data : nullptr;
457 Если (const UPCGRawBufferData* CullingCellMinMaxPositionData = Cast<UPCGRawBufferData>(CullingCellMinMaxPosData))
459   Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
460   Объявляет — FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr;
465   Объявляет — const TArray<uint32>& CullingCellData = CullingCellMinMaxPositionData->GetConstData();
466   Объявляет — const int32 Stride = PCGSMSpawnerAnalysisConstants::PositionStride;
468   Если (ensure(CullingCellData.Num() % Stride == 0) && NumCullingCellsTotal > 0 && Context && Context->ExecutionSource.IsValid())
470     Объявляет — const FBox& ExecutionSourceBounds = Context->ExecutionSource->GetExecutionState().GetBounds();
471     Объявляет — const double DomainExpandProportion = 0.5;
472     Объявляет — const FBox ExpandedBounds = ExecutionSourceBounds.ExpandBy(DomainExpandProportion * ExecutionSourceBounds.GetSize());
473     Объявляет — const FVector& ExpandedMin = ExpandedBounds.Min;
474     Объявляет — const FVector& ExpandedMax = ExpandedBounds.Max;
476     Объявляет — const int32 NumPrimitivesInBuffer = CullingCellData.Num() / Stride / NumCullingCellsTotal;
478     Если (NumPrimitivesInBuffer > 0)
480       Объявляет — auto AsFloat = [&CullingCellData](int32 Index) { return FGenericPlatformMath::AsFloat(CullingCellData[Index]); };
482       Перебор — for (const TPair<int32, TArray<FPCGInstanceRange>>& PrimIdAndRanges : PrimitiveIdToInstanceRanges)
484         Объявляет — const int32 BufferPrimitiveIndex = PrimIdAndRanges.Key;
485         Объявляет — const TArray<FPCGInstanceRange>& InstanceRanges = PrimIdAndRanges.Value;
487         Если (InstanceRanges.IsEmpty() || !ensure(BufferPrimitiveIndex >= 0 && BufferPrimitiveIndex < NumPrimitivesInBuffer))
489           Переходит к следующей итерации — continue;
493         Объявляет — TArray<FBox> CullingCellBounds;
494         Вызывает CullingCellBounds.SetNumUninitialized(InstanceRanges.Num())
495         Объявляет — FBox PrimitiveBounds(EForceInit::ForceInit);
497         Цикл — for (int32 RangeIndex = 0; RangeIndex < InstanceRanges.Num(); ++RangeIndex)
499           Объявляет — const FPCGInstanceRange& Range = InstanceRanges[RangeIndex];
500           Объявляет — const uint32 CullingCellIndex = Range.GetCellID();
501           Если (!ensure(CullingCellIndex < static_cast<uint32>(NumCullingCellsTotal)))
503             Записывает в CullingCellBounds[RangeIndex] значение FBox(EForceInit::ForceInit)
504             Переходит к следующей итерации — continue;
507           Объявляет — const int32 BaseIndex = Stride * (BufferPrimitiveIndex * NumCullingCellsTotal + static_cast<int32>(CullingCellIndex));
509           Объявляет — FVector CullingCellMin, CullingCellMax;
511           Записывает в CullingCellMin[0] значение FMath::Lerp(ExpandedMin[0], ExpandedMax[0], 1.0 - AsFloat(BaseIndex + 0))
512           Записывает в CullingCellMin[1] значение FMath::Lerp(ExpandedMin[1], ExpandedMax[1], 1.0 - AsFloat(BaseIndex + 1))
513           Записывает в CullingCellMin[2] значение FMath::Lerp(ExpandedMin[2], ExpandedMax[2], 1.0 - AsFloat(BaseIndex + 2))
514           Записывает в CullingCellMax[0] значение FMath::Lerp(ExpandedMin[0], ExpandedMax[0], AsFloat(BaseIndex + 3))
515           Записывает в CullingCellMax[1] значение FMath::Lerp(ExpandedMin[1], ExpandedMax[1], AsFloat(BaseIndex + 4))
516           Записывает в CullingCellMax[2] значение FMath::Lerp(ExpandedMin[2], ExpandedMax[2], AsFloat(BaseIndex + 5))
518           Если (CullingCellMin.X <= CullingCellMax.X && CullingCellMin.Y <= CullingCellMax.Y && CullingCellMin.Z <= CullingCellMax.Z)
520             Объявляет — FBox& CellBox = CullingCellBounds[RangeIndex];
521             Записывает в CellBox значение FBox(CullingCellMin, CullingCellMax)
522             Обновляет PrimitiveBounds операцией += с CellBox
524           Иначе
526             Записывает в CullingCellBounds[RangeIndex] значение FBox(EForceInit::ForceInit)
530         Если (PrimitiveBounds.IsValid)
533           Вызывает PrimitiveIdToWorldBounds.Add(BufferPrimitiveIndex, PrimitiveBounds)
535           Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
536             Если (PCGStaticMeshSpawnerDataInterface::CVarCullingCellBoundsDebugDraw.GetValueOnGameThread())
538               Объявляет — UWorld* World = Context->ExecutionSource->GetExecutionState().GetWorld();
539               Перебор — for (const FBox& CullingCellBox : CullingCellBounds)
541                 Если (CullingCellBox.IsValid)
543                   Вызывает DrawDebugBox(World, CullingCellBox.GetCenter(), CullingCellBox.GetExtent(), FColor::Red, /*bPersistentLines=*/false, /*LifeTime=*/3.0f)
549           Вызывает PrimitiveIdToCullingCellWorldBounds.Add(BufferPrimitiveIndex, MoveTemp(CullingCellBounds))
556 Возвращает true
```

<a id="sym-562928"></a>

## UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread::__anonb81d38a20102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 480 · function

```
UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread::__anonb81d38a20102(int32 Index)
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [&CullingCellData]
480 Возвращает FGenericPlatformMath::AsFloat(CullingCellData[Index])
```

<a id="sym-562929"></a>

## UPCGStaticMeshSpawnerDataProvider::ExpandPrimitiveBoundsByMeshBounds

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 559 · function

```
void UPCGStaticMeshSpawnerDataProvider::ExpandPrimitiveBoundsByMeshBounds()
```

AST · строки 559–585

```
561 Перебор — for (FPCGPrimitiveInfo& PrimitiveInfo : PrimitiveInfos)
563   Объявляет — const UStaticMesh* Mesh = Cast<UStaticMesh>(PrimitiveInfo.Descriptor.StaticMesh.Get());
564   Если (!Mesh)
566     Переходит к следующей итерации — continue;
569   Объявляет — const FBox MeshLocalBounds = Mesh->GetBounds().GetBox();
570   Если (!MeshLocalBounds.IsValid)
572     Переходит к следующей итерации — continue;
577   Объявляет — const FVector FarthestFromPivot( FMath::Max(FMath::Abs(MeshLocalBounds.Min.X), FMath::Abs(MeshLocalBounds.Max.X)), FMath::Max(FMath::Abs(MeshLocalBounds.Min.Y), FMath::Abs(MeshLocalBounds.Max.Y)), FMath::Max(FMath::Abs(MeshLocalBounds.Min.Z), FMath::Abs(MeshLocalBounds.Max.Z)));
583   Записывает в PrimitiveInfo.Descriptor.WorldBounds значение PrimitiveInfo.Descriptor.WorldBounds.ExpandBy(FarthestFromPivot.Size())
```

<a id="sym-562930"></a>

## UPCGStaticMeshSpawnerDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 587 · function

```
bool UPCGStaticMeshSpawnerDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 587–786

```
589 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGStaticMeshSpawnerDataProvider::PrepareForExecute_GameThread)
590 Вызывает check(InBinding)
591 Объявляет — const UPCGStaticMeshSpawnerSettings* Settings = CastChecked<UPCGStaticMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
593 Если (!Super::PrepareForExecute_GameThread(InBinding))
595   Возвращает false
598 Если (!bRegisteredPrimitives)
600   Вызывает InBinding->AddMeshSpawnerPrimitives(GetProducerKernel(), {})
601   Записывает в bRegisteredPrimitives значение true
604 Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
605 Объявляет — FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr;
606 Если (!ensure(Context))
608   Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
609   Возвращает true
612 Если (!ensure(Context->ExecutionSource.IsValid()))
614   Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
615   Возвращает true
618 Объявляет — const UPCGMeshSelectorByAttribute* SelectorByAttribute = Cast<UPCGMeshSelectorByAttribute>(Settings->MeshSelectorParameters);
619 Объявляет — const UPCGMeshSelectorPrimitiveData* SelectorPrimitiveData = Cast<UPCGMeshSelectorPrimitiveData>(Settings->MeshSelectorParameters);
621 Если (SelectorAttributeId == INDEX_NONE && (SelectorByAttribute || SelectorPrimitiveData))
623   Объявляет — const FName SelectorName = SelectorByAttribute ? SelectorByAttribute->AttributeName : SelectorPrimitiveData->PrimitiveIndexAttribute;
625   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
627   Если (!ensure(InputDataDesc))
629     Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
630     Возвращает true
633   Объявляет — bool bAnyPointsPresent = false;
635   Перебор — for (const FPCGDataDesc& Desc : InputDataDesc->GetDataDescriptions())
637     Если (Desc.GetElementCount().X <= 0)
639       Переходит к следующей итерации — continue;
642     Записывает в bAnyPointsPresent значение true
644     Перебор — for (const FPCGKernelAttributeDesc& AttributeDesc : Desc.GetAttributeDescriptions())
646       Если (AttributeDesc.GetAttributeKey().GetIdentifier().Name == SelectorName && (AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::StringKey || AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Int))
649         Записывает в SelectorAttributeId значение AttributeDesc.GetAttributeId()
650         Выходит из ближайшего цикла или switch — break;
654     Если (SelectorAttributeId != INDEX_NONE)
656       Выходит из ближайшего цикла или switch — break;
660   Если (SelectorAttributeId == INDEX_NONE)
663     Если (!InputDataDesc->GetDataDescriptions().IsEmpty() && bAnyPointsPresent)
665       Вызывает PCG_KERNEL_VALIDATION_ERR(Context, Settings, FText::Format( LOCTEXT("MeshSelectorAttributeNotFound", "Mesh selector attribute '{0}' not found."), FText::FromName(SelectorName)))
670     Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
671     Возвращает true
674   Если (Context->AsyncState.ShouldStop())
676     Возвращает false
680 Если (!bPrimitiveDescriptorsCreated)
682   Вызывает CreatePrimitiveDescriptors(Context, InBinding)
684   Объявляет — TArray<FSoftObjectPath> PathsToLoad;
685   Вызывает PathsToLoad.Reserve(PrimitiveInfos.Num())
687   Перебор — for (const FPCGPrimitiveInfo& PrimitiveInfo : PrimitiveInfos)
689     Если (!PrimitiveInfo.Descriptor.StaticMesh.IsNull())
691       Вызывает UE_LOGF(LogPCG, Verbose, "Request '%ls' to load.", *PrimitiveInfo.Descriptor.StaticMesh.ToString())
692       Вызывает PathsToLoad.Add(PrimitiveInfo.Descriptor.StaticMesh.ToSoftObjectPath())
696   Если (!PathsToLoad.IsEmpty())
698     Вызывает ensure(!LoadHandle)
699     Записывает в LoadHandle значение UAssetManager::Get().GetStreamableManager().RequestAsyncLoad(MoveTemp(PathsToLoad))
702   Записывает в bPrimitiveDescriptorsCreated значение true
704   Если (Context->AsyncState.ShouldStop())
706     Возвращает false
710 Если (!bStaticMeshesLoaded)
712   Перебор — for (const FPCGPrimitiveInfo& PrimitiveInfo : PrimitiveInfos)
714     Если (PrimitiveInfo.Descriptor.StaticMesh.IsPending())
716       Вызывает UE_LOGF(LogPCG, Verbose, "Waiting for '%ls' to load.", *PrimitiveInfo.Descriptor.StaticMesh.ToString())
718       Возвращает false
722   Объявляет — bool bAnyInvalid = false;
725   Перебор — for (const FPCGPrimitiveInfo& PrimitiveInfo : PrimitiveInfos)
727     Если (!Cast<UStaticMesh>(PrimitiveInfo.Descriptor.StaticMesh.Get()))
729       Вызывает UE_LOGF(LogPCG, Error, "Tried to use asset '%ls' as a static mesh.", *PrimitiveInfo.Descriptor.StaticMesh.ToString())
730       Записывает в bAnyInvalid значение true
734   Если (bAnyInvalid)
736     Вызывает PrimitiveInfos.Reset()
739   Записывает в bStaticMeshesLoaded значение true
742 Если (!bPrimitivesSetUp)
747   Если (!bSpawningByAttribute && !bSpawningByPrimitiveData)
749     Вызывает ExpandPrimitiveBoundsByMeshBounds()
752   Если (!SetupPrimitives(Context, InBinding))
754     Возвращает false
757   Записывает в bPrimitivesSetUp значение true
759   Если (NumPrimitivesSetup > 0)
761     Если (UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get()))
763       Вызывает SourceComponent->NotifyProceduralInstancesInUse()
766   Иначе
769     Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
770     Возвращает true
773   Если (Context->AsyncState.ShouldStop())
775     Возвращает false
781 Записывает в SelectedMeshAttributeId значение InBinding->GetAttributeId(Settings->OutAttributeName, EPCGKernelAttributeType::StringKey)
782 Вызывает ensure(SelectedMeshAttributeId != INDEX_NONE)
784 Вызывает InBinding->AddCompletedMeshSpawnerKernel(GetProducerKernel())
785 Возвращает true
```

<a id="sym-562931"></a>

## UPCGStaticMeshSpawnerDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 788 · function

```
FComputeDataProviderRenderProxy * UPCGStaticMeshSpawnerDataProvider::GetRenderProxy()
```

AST · строки 788–792

```
790 Возвращает new FPCGStaticMeshSpawnerDataProviderProxy( AttributeIdOffsetStrides, SelectorAttributeId, PrimitiveIds, PrimitiveStringKeys, PrimitiveSelectionCDF, SelectedMeshAttributeId, PrimitiveMeshBounds, NumCullingCells, NumCullingCellsTotal, BoundsMin, CullingCellExtent)
```

<a id="sym-562932"></a>

## UPCGStaticMeshSpawnerDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 794 · function

```
void UPCGStaticMeshSpawnerDataProvider::Reset()
```

AST · строки 794–826

```
796 Вызывает Super::Reset()
798 Записывает в bSpawningByAttribute значение false
799 Записывает в bSpawningByPrimitiveData значение false
800 Вызывает AttributeIdOffsetStrides.Empty()
801 Вызывает PrimitiveIds.Empty()
802 Вызывает PrimitiveStringKeys.Empty()
803 Вызывает PrimitiveMeshBounds.Empty()
804 Вызывает PrimitiveSelectionCDF.Empty()
805 Записывает в SelectorAttributeId значение INDEX_NONE
806 Записывает в SelectedMeshAttributeId значение INDEX_NONE
807 Вызывает PrimitiveIdToInstanceRanges.Empty()
808 Вызывает PrimitiveIdToWorldBounds.Empty()
809 Вызывает PrimitiveIdToCullingCellWorldBounds.Empty()
810 Записывает в AnalysisDataIndex значение INDEX_NONE
811 Записывает в PrimitiveDataIndex значение INDEX_NONE
812 Записывает в CullingCellMinMaxPositionDataIndex значение INDEX_NONE
813 Записывает в bPrimitiveDescriptorsCreated значение false
814 Вызывает PrimitiveInfos.Empty()
815 Записывает в CustomFloatCount значение 0
816 Записывает в bPrimitivesSetUp значение false
817 Записывает в NumPrimitivesSetup значение 0
818 Записывает в bRegisteredPrimitives значение false
819 Записывает в bStaticMeshesLoaded значение false
820 Записывает в NumCullingCells значение FIntVector(1, 1, 1)
821 Записывает в NumCullingCellsTotal значение 1
822 Записывает в BoundsMin значение FVector3f::ZeroVector
823 Записывает в CullingCellExtent значение 0.0
824 Вызывает LoadHandle.Reset()
825 Вызывает CustomPrimitiveData.Reset()
```

<a id="sym-562933"></a>

## UPCGStaticMeshSpawnerDataProvider::CreatePrimitiveDescriptors

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 828 · function

```
void UPCGStaticMeshSpawnerDataProvider::CreatePrimitiveDescriptors(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

AST · строки 828–1192

```
830 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGStaticMeshSpawnerDataProvider::CreatePrimitiveDescriptors)
831 Вызывает check(InContext)
833 Вызывает PrimitiveInfos.Empty()
835 Объявляет — const UPCGStaticMeshSpawnerSettings* Settings = CastChecked<UPCGStaticMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
837 Если (!ensure(Settings->MeshSelectorParameters))
839   Завершает вызов без значения
842 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
844 Если (!ensure(InputDataDesc))
846   Завершает вызов без значения
849 Объявляет — const int32 TotalInputPointCount = InputDataDesc->ComputeTotalElementCount();
850 Если (TotalInputPointCount == 0)
852   Завершает вызов без значения
855 Если (TotalInputPointCount >= MAX_INSTANCE_ID)
857   Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("TooManyInstances", "Tried to spawn too many instances ({0}), procedural ISM component creation skipped and instances will not be rendered."), TotalInputPointCount))
858   Завершает вызов без значения
861 Если (!InContext->ExecutionSource.IsValid())
863   Завершает вызов без значения
866 Объявляет — const TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>> AttributeSelectors = Settings->InstanceDataPackerParameters ? Settings->InstanceDataPackerParameters->GetAttributeSelectors() : TOptional<TConstArrayView<FPCGAttributePropertyInputSelector>>();
868 Если (AttributeSelectors.IsSet())
870   Перебор — for (const FPCGAttributePropertyInputSelector& AttributeSelector : AttributeSelectors.GetValue())
872     Объявляет — const FName AttributeName = AttributeSelector.GetAttributeName();
874     Если (!AttributeSelector.IsBasicAttribute() || AttributeName == PCGMetadataAttributeConstants::LastAttributeName)
876       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("OnlyBasicAttributesSupported", "Attribute '{0}' is invalid. GPU instance packer implementation currently only supports basic attributes."), AttributeSelector.GetDisplayText()))
878       Переходит к следующей итерации — continue;
881     Если (AttributeName == NAME_None)
883       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("InstanceDataAttributeInvalid", "Invalid instance data attribute specified '{0}'."), FText::FromName(AttributeName)))
886       Переходит к следующей итерации — continue;
889     Если (!InputDataDesc->ContainsAttributeOnAnyData(AttributeName))
891       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(LOCTEXT("InstanceDataAttributeNotFound", "Instance data attribute '{0}' not found."), FText::FromName(AttributeName)))
894       Переходит к следующей итерации — continue;
898   Вызывает PCGMeshSpawnerPackingHelpers::ComputeCustomFloatPacking(InContext, Settings, AttributeSelectors.GetValue(), InputDataDesc, CustomFloatCount, AttributeIdOffsetStrides)
901 Если (const UPCGMeshSelectorByAttribute* SelectorByAttribute = Cast<UPCGMeshSelectorByAttribute>(Settings->MeshSelectorParameters))
903   Объявляет — const FName SelectorName = SelectorByAttribute->AttributeName;
905   Вызывает PrimitiveInfos.Reserve(PrimitiveIdToInstanceRanges.Num())
907   Перебор — for (TPair<int32, TArray<FPCGInstanceRange>>& PrimitiveIdAndInstanceInfo : PrimitiveIdToInstanceRanges)
909     Объявляет — uint32 TotalInstanceCount = 0;
910     Перебор — for (const FPCGInstanceRange& InstanceRange : PrimitiveIdAndInstanceInfo.Value)
912       Обновляет TotalInstanceCount операцией += с InstanceRange.GetNumInstances()
915     Если (TotalInstanceCount == 0)
917       Переходит к следующей итерации — continue;
920     Если (!ensure(InBinding->GetStringTable().IsValidIndex(PrimitiveIdAndInstanceInfo.Key)))
922       Переходит к следующей итерации — continue;
925     Объявляет — const FString& MeshPathString = InBinding->GetStringTable()[PrimitiveIdAndInstanceInfo.Key];
926     Если (MeshPathString.IsEmpty())
928       Переходит к следующей итерации — continue;
931     Если (PrimitiveInfos.Num() >= PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER)
933       Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format(PCGStaticMeshSpawnerDataInterface::TooManyPrimitivesFormat, FText::FromString(FString::FromInt(PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER))))
936       Выходит из ближайшего цикла или switch — break;
939     Объявляет — FPCGProceduralISMComponentDescriptor Descriptor;
940     Записывает в Descriptor значение SelectorByAttribute->TemplateDescriptor
941     Записывает в Descriptor.NumInstances значение TotalInstanceCount
942     Записывает в Descriptor.NumCustomFloats значение CustomFloatCount
943     Записывает в Descriptor.StaticMesh значение FSoftObjectPath(MeshPathString)
945     Объявляет — const FBox* FoundWorldBounds = PrimitiveIdToWorldBounds.Find(PrimitiveIdAndInstanceInfo.Key);
946     Записывает в Descriptor.WorldBounds значение FoundWorldBounds ? *FoundWorldBounds : InContext->ExecutionSource->GetExecutionState().GetBounds()
948     Если (!ensure(Descriptor.NumInstances <= TotalInputPointCount))
950       Записывает в Descriptor.NumInstances значение TotalInputPointCount
953     Вызывает PrimitiveIds.Add(PrimitiveIdAndInstanceInfo.Key)
955     Объявляет — FPCGPrimitiveInfo& PrimitiveInfo = PrimitiveInfos.Emplace_GetRef();
956     Записывает в PrimitiveInfo.Descriptor значение MoveTemp(Descriptor)
957     Записывает в PrimitiveInfo.InstanceRanges значение MoveTemp(PrimitiveIdAndInstanceInfo.Value)
959     Если (const TArray<FBox>* FoundCullingCellBounds = PrimitiveIdToCullingCellWorldBounds.Find(PrimitiveIdAndInstanceInfo.Key))
961       Записывает в PrimitiveInfo.CullingCellWorldBounds значение *FoundCullingCellBounds
965     Вызывает PrimitiveStringKeys.Add(PrimitiveIdAndInstanceInfo.Key)
968   Вызывает PrimitiveSelectionCDF.SetNumZeroed(PrimitiveInfos.Num())
970 Иначе
970   Если (const UPCGMeshSelectorPrimitiveData* SelectorPrimitiveData = Cast<UPCGMeshSelectorPrimitiveData>(Settings->MeshSelectorParameters))
972     Если (PrimitiveIdToInstanceRanges.IsEmpty())
974       Завершает вызов без значения
977     Объявляет — const bool bIndexValid = InBinding->GetInputDataCollection().TaggedData.IsValidIndex(PrimitiveDataIndex);
978     Объявляет — const UPCGParamData* PrimitiveData = bIndexValid ? Cast<UPCGParamData>(InBinding->GetInputDataCollection().TaggedData[PrimitiveDataIndex].Data) : nullptr;
979     Объявляет — const UPCGMetadata* PrimitiveMetadata = PrimitiveData ? PrimitiveData->ConstMetadata() : nullptr;
981     Если (!PrimitiveMetadata)
983       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, LOCTEXT("NoPrimitiveData", "No primitive data found, no primitives will spawn."))
984       Завершает вызов без значения
987     Объявляет — const FPCGMetadataAttributeBase* MeshAttributeBase = PrimitiveMetadata->GetConstAttribute(SelectorPrimitiveData->MeshAttribute);
988     Объявляет — const bool bIsString = MeshAttributeBase && MeshAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FString>::Id;
989     Объявляет — const bool bIsSoftObjectPath = MeshAttributeBase && MeshAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<FSoftObjectPath>::Id;
990     Если (!MeshAttributeBase || (!bIsString && !bIsSoftObjectPath))
992       Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format(LOCTEXT("MeshAttributeInvalid", "Mesh attribute {0} not found in primitive data, or is not of required type Soft Object Path or String."), FText::FromName(SelectorPrimitiveData->MeshAttribute)))
994       Завершает вызов без значения
997     Объявляет — const FPCGMetadataAttribute<FString>* MeshAttributeString = bIsString ? static_cast<const FPCGMetadataAttribute<FString>*>(MeshAttributeBase) : nullptr;
998     Объявляет — const FPCGMetadataAttribute<FSoftObjectPath>* MeshAttributeSoftObjectPath = bIsSoftObjectPath ? static_cast<const FPCGMetadataAttribute<FSoftObjectPath>*>(MeshAttributeBase) : nullptr;
1000     Объявляет — FPCGProceduralISMComponentDescriptor Descriptor;
1001     Записывает в Descriptor значение SelectorPrimitiveData->TemplateDescriptor
1002     Записывает в Descriptor.NumCustomFloats значение CustomFloatCount
1004     Объявляет — FPCGObjectOverrides PropertyOverrides(&Descriptor);
1005     Вызывает PropertyOverrides.Initialize(SelectorPrimitiveData->PrimitiveOverrideAttributes, &Descriptor, PrimitiveData, InContext)
1007     Объявляет — FPCGMeshMaterialOverrideHelper MaterialOverrideHelper;
1008     Вызывает MaterialOverrideHelper.Initialize(*InContext, /*bInByAttributeOverride=*/true, SelectorPrimitiveData->MaterialOverrideAttributes, PrimitiveMetadata)
1010     Вызывает SelectorPrimitiveData->PackCustomPrimitiveData(PrimitiveData, PrimitiveIdToInstanceRanges.Num(), CustomPrimitiveData, InContext)
1012     Объявляет — const int32 NumPrimitiveDataElements = PrimitiveMetadata->GetItemCountForChild();
1014     Вызывает PrimitiveInfos.Reserve(PrimitiveIdToInstanceRanges.Num())
1015     Вызывает PrimitiveIds.Reserve(PrimitiveIdToInstanceRanges.Num())
1016     Вызывает PrimitiveStringKeys.Reserve(PrimitiveIdToInstanceRanges.Num())
1018     Перебор — for (TPair<int32, TArray<FPCGInstanceRange>>& PrimitiveIdAndInstanceInfo : PrimitiveIdToInstanceRanges)
1020       Объявляет — uint32 TotalInstanceCount = 0;
1021       Перебор — for (const FPCGInstanceRange& InstanceRange : PrimitiveIdAndInstanceInfo.Value)
1023         Обновляет TotalInstanceCount операцией += с InstanceRange.GetNumInstances()
1026       Если (TotalInstanceCount == 0)
1028         Переходит к следующей итерации — continue;
1031       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGStaticMeshSpawnerDataProvider::CreatePrimitiveDescriptor)
1033       Объявляет — const int32 PrimitiveId = PrimitiveIdAndInstanceInfo.Key;
1034       Если (PrimitiveId >= NumPrimitiveDataElements)
1036         Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format(LOCTEXT("OutOfBoundsPrimitiveIndex", "Primitive index {0} exceeds size of primitive table ({1})."), PrimitiveId, NumPrimitiveDataElements))
1038         Переходит к следующей итерации — continue;
1041       Объявляет — const PCGMetadataValueKey ValueKey = MeshAttributeSoftObjectPath ? MeshAttributeSoftObjectPath->GetValueKey(PrimitiveId) : MeshAttributeString->GetValueKey(PrimitiveId);
1042       Объявляет — const FSoftObjectPath MeshPath = MeshAttributeSoftObjectPath ? MeshAttributeSoftObjectPath->GetValue(ValueKey) : FSoftObjectPath(MeshAttributeString->GetValue(ValueKey));
1044       Если (PrimitiveInfos.Num() >= PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER)
1046         Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format(PCGStaticMeshSpawnerDataInterface::TooManyPrimitivesFormat, FText::FromString(FString::FromInt(PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER))))
1049         Выходит из ближайшего цикла или switch — break;
1052       Записывает в Descriptor.NumInstances значение TotalInstanceCount
1053       Записывает в Descriptor.StaticMesh значение MeshPath
1055       Объявляет — const FBox* FoundWorldBounds = PrimitiveIdToWorldBounds.Find(PrimitiveIdAndInstanceInfo.Key);
1056       Записывает в Descriptor.WorldBounds значение FoundWorldBounds ? *FoundWorldBounds : InContext->ExecutionSource->GetExecutionState().GetBounds()
1057       Вызывает PropertyOverrides.Apply(PrimitiveId)
1059       Если (MaterialOverrideHelper.OverridesMaterials())
1061         Перебор — for (const TSoftObjectPtr<UMaterialInterface>& Material : MaterialOverrideHelper.GetMaterialOverrides(PrimitiveId))
1064           Вызывает Descriptor.OverrideMaterials.Add(Material.LoadSynchronous())
1069       Если (!ensure(Descriptor.NumInstances <= TotalInputPointCount))
1071         Записывает в Descriptor.NumInstances значение TotalInputPointCount
1074       Вызывает PrimitiveIds.Add(PrimitiveId)
1076       Объявляет — FPCGPrimitiveInfo& PrimitiveInfo = PrimitiveInfos.Emplace_GetRef();
1077       Записывает в PrimitiveInfo.Descriptor значение MoveTemp(Descriptor)
1078       Записывает в PrimitiveInfo.InstanceRanges значение PrimitiveIdAndInstanceInfo.Value
1079       Записывает в PrimitiveInfo.CullingCellExtent значение CullingCellExtent
1080       Записывает в PrimitiveInfo.NumCullingCells значение NumCullingCells
1082       Если (const TArray<FBox>* FoundCullingCellBounds = PrimitiveIdToCullingCellWorldBounds.Find(PrimitiveIdAndInstanceInfo.Key))
1084         Записывает в PrimitiveInfo.CullingCellWorldBounds значение *FoundCullingCellBounds
1088       Вызывает PrimitiveStringKeys.Add(InBinding->GetStringTable().IndexOfByKey(MeshPath))
1091     Вызывает PrimitiveSelectionCDF.SetNumZeroed(PrimitiveInfos.Num())
1093   Иначе
1093     Если (const UPCGMeshSelectorWeighted* SelectorWeighted = Cast<UPCGMeshSelectorWeighted>(Settings->MeshSelectorParameters))
1095       Если (SelectorWeighted->MeshEntries.IsEmpty())
1097         Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, PCGStaticMeshSpawnerDataInterface::NoMeshEntriesFormat)
1098         Завершает вызов без значения
1101       Объявляет — float CumulativeWeight = 0.0f;
1103       Объявляет — float TotalWeight = 0.0f;
1104       Перебор — for (const FPCGMeshSelectorWeightedEntry& Entry : SelectorWeighted->MeshEntries)
1106         Обновляет TotalWeight операцией += с Entry.Weight
1109       Если (TotalWeight < UE_SMALL_NUMBER)
1111         Завершает вызов без значения
1114       Вызывает PrimitiveSelectionCDF.Reserve(SelectorWeighted->MeshEntries.Num())
1116       Вызывает PrimitiveInfos.Reserve(SelectorWeighted->MeshEntries.Num())
1118       Перебор — for (const FPCGMeshSelectorWeightedEntry& Entry : SelectorWeighted->MeshEntries)
1120         Если (Entry.Descriptor.StaticMesh.IsNull())
1122           Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, Settings, FText::Format(PCGStaticMeshSpawnerDataInterface::CouldNotLoadStaticMeshFormat, FText::FromString(Entry.Descriptor.StaticMesh.ToString())))
1123           Переходит к следующей итерации — continue;
1126         Объявляет — const float Weight = float(Entry.Weight) / TotalWeight;
1128         Если (Weight < UE_SMALL_NUMBER)
1130           Переходит к следующей итерации — continue;
1133         Если (PrimitiveInfos.Num() >= PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER)
1135           Вызывает PCG_KERNEL_VALIDATION_WARN(InContext, Settings, FText::Format(PCGStaticMeshSpawnerDataInterface::TooManyPrimitivesFormat, FText::FromString(FString::FromInt(PCGComputeConstants::MAX_PRIMITIVE_COMPONENTS_PER_SPAWNER))))
1138           Выходит из ближайшего цикла или switch — break;
1141         Обновляет CumulativeWeight операцией += с Weight
1142         Вызывает PrimitiveSelectionCDF.Add(CumulativeWeight)
1145         Объявляет — const int32 StringKeyValue = InBinding->GetStringTable().IndexOfByKey(Entry.Descriptor.StaticMesh.ToString());
1146         Вызывает PrimitiveIds.Add(StringKeyValue)
1147         Вызывает PrimitiveStringKeys.Add(StringKeyValue)
1149         Объявляет — FPCGProceduralISMComponentDescriptor Descriptor;
1150         Записывает в Descriptor значение Entry.Descriptor
1151         Записывает в Descriptor.NumCustomFloats значение CustomFloatCount
1152         Записывает в Descriptor.StaticMesh значение Entry.Descriptor.StaticMesh
1154         Объявляет — const FBox* FoundWorldBounds = PrimitiveIdToWorldBounds.Find(StringKeyValue);
1155         Записывает в Descriptor.WorldBounds значение FoundWorldBounds ? *FoundWorldBounds : InContext->ExecutionSource->GetExecutionState().GetBounds()
1156         Объявляет — int32 InstanceCount = FMath::CeilToInt(TotalInputPointCount * Weight);
1158         Если (SelectorWeighted->MeshEntries.Num() > 1)
1163           Объявляет — const double Variance = double(TotalInputPointCount) * Weight * (1.0f - Weight);
1164           Объявляет — const double Sigma = FMath::Sqrt(Variance);
1165           Объявляет — const uint32 AdditionalAllocation = FMath::CeilToInt(3.0f * Sigma);
1170           Обновляет InstanceCount операцией += с AdditionalAllocation
1173         Записывает в Descriptor.NumInstances значение FMath::Min(InstanceCount, TotalInputPointCount)
1175         Объявляет — FPCGPrimitiveInfo& PrimitiveInfo = PrimitiveInfos.Emplace_GetRef();
1176         Записывает в PrimitiveInfo.Descriptor значение MoveTemp(Descriptor)
1177         Вызывает PrimitiveInfo.InstanceRanges.Emplace(Descriptor.NumInstances)
1178         Записывает в PrimitiveInfo.CullingCellExtent значение CullingCellExtent
1179         Записывает в PrimitiveInfo.NumCullingCells значение NumCullingCells
1183 Объявляет — FPCGSpawnerPrimitives& Primitives = InBinding->FindOrAddMeshSpawnerPrimitives(GetProducerKernel());
1184 Записывает в Primitives.NumCustomFloats значение CustomFloatCount
1185 Записывает в Primitives.AttributeIdOffsetStrides значение AttributeIdOffsetStrides
1186 Записывает в Primitives.SelectorAttributeId значение SelectorAttributeId
1187 Записывает в Primitives.SelectionCDF значение PrimitiveSelectionCDF
1188 Записывает в Primitives.PrimitiveMeshBounds значение PrimitiveMeshBounds
```

<a id="sym-562934"></a>

## UPCGStaticMeshSpawnerDataProvider::SetupPrimitives

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 1194 · function

```
bool UPCGStaticMeshSpawnerDataProvider::SetupPrimitives(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

AST · строки 1194–1277

```
1196 Объявляет — FPCGSpawnerPrimitives* Primitives = InBinding->FindMeshSpawnerPrimitives(GetProducerKernel());
1197 Если (!Primitives)
1199   Возвращает true
1202 Объявляет — const UPCGStaticMeshSpawnerSettings* Settings = CastChecked<UPCGStaticMeshSpawnerSettings>(GetProducerKernel()->GetSettings());
1204 Объявляет — TSharedPtr<IPCGPrimitiveFactoryISMBase> Factory;
1206 Если (!Primitives->PrimitiveFactory)
1210   Если (PrimitiveInfos.IsEmpty())
1212     Возвращает true
1216   Перебор — for (const FPCGPrimitiveInfo& PrimitiveInfo : PrimitiveInfos)
1218     Если (ensure(PrimitiveInfo.Descriptor.StaticMesh.IsValid()) && PrimitiveInfo.Descriptor.StaticMesh->IsCompiling())
1220       Возвращает false
1224   Объявляет — bool bCreateComponentless = false;
1226   Если (PCGStaticMeshSpawnerDataInterface::CVarCreatePrimitivesComponentless.GetValueOnGameThread() && PCGPrimitiveFactoryHelpers::GetFastGeoPrimitiveFactory())
1228     Если (UWorld* World = InContext->ExecutionSource.IsValid() ? InContext->ExecutionSource->GetExecutionState().GetWorld() : nullptr)
1230       Записывает в bCreateComponentless значение true
1234   Если (bCreateComponentless)
1236     Записывает в Factory значение PCGPrimitiveFactoryHelpers::GetFastGeoPrimitiveFactory()
1238   Иначе
1240     Записывает в Factory значение MakeShared<FPCGPrimitiveFactoryPISMC>()
1243   Записывает в Primitives->PrimitiveFactory значение Factory
1245   Объявляет — IPCGPrimitiveFactoryISMBase::FParameters Params;
1246   Записывает в Params.PrimitiveInfos значение MoveTemp(PrimitiveInfos)
1247   Записывает в Params.CustomPrimitiveData значение MoveTemp(CustomPrimitiveData)
1248   Записывает в Params.TargetActor значение Settings->TargetActor.Get() ? Settings->TargetActor.Get() : InContext->GetTypedExecutionTarget<AActor>()
1250   Вызывает Factory->Initialize(MoveTemp(Params))
1252 Иначе
1254   Записывает в Factory значение StaticCastSharedPtr<IPCGPrimitiveFactoryISMBase>(Primitives->PrimitiveFactory)
1257 Если (!Factory->Create(InContext))
1260   Возвращает false
1263 Объявляет — const int32 NumPrimitives = Factory->GetNumPrimitives();
1265 Если (Settings->bApplyMeshBoundsToPoints)
1267   Вызывает PrimitiveMeshBounds.Reserve(PrimitiveMeshBounds.Num() + NumPrimitives)
1268   Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < NumPrimitives; ++PrimitiveIndex)
1270     Вызывает PrimitiveMeshBounds.Add(Factory->GetMeshBounds(PrimitiveIndex))
1274 Записывает в NumPrimitivesSetup значение NumPrimitives
1276 Возвращает true
```

<a id="sym-562935"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::FPCGStaticMeshSpawnerDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 1279 · function

```
FPCGStaticMeshSpawnerDataProviderProxy::FPCGStaticMeshSpawnerDataProviderProxy(const TArray<FUintVector4> & InAttributeIdOffsetStrides,int32 InSelectorAttributeId,const TArray<int32> & InPrimitiveIds,const TArray<int32> & InPrimitiveStringKeys,TArray<float> InSelectionCDF,int32 InSelectedMeshAttributeId,const TArray<FBox> & InPrimitiveMeshBounds,FIntVector InNumSubdivisions,int32 InNumSubdivisionsTotal,FVector3f InBoundsMin,float InBucketExtent)
```

AST · строки 1279–1310

```
1291 Инициализирует — : AttributeIdOffsetStrides(InAttributeIdOffsetStrides) , SelectionCDF(InSelectionCDF) , SelectorAttributeId(InSelectorAttributeId) , PrimitiveIds(InPrimitiveIds) , PrimitiveStringKeys(InPrimitiveStringKeys) , SelectedMeshAttributeId(InSelectedMeshAttributeId) , NumCullingCells(InNumSubdivisions) , NumCullingCellsTotal(InNumSubdivisionsTotal) , CullingCellExtent(InBucketExtent) , BoundsMin(InBoundsMin)
1302 Вызывает PrimitiveMeshBoundsMin.Reserve(InPrimitiveMeshBounds.Num())
1303 Вызывает PrimitiveMeshBoundsMax.Reserve(InPrimitiveMeshBounds.Num())
1305 Цикл — for (int Index = 0; Index < InPrimitiveMeshBounds.Num(); ++Index)
1307   Вызывает PrimitiveMeshBoundsMin.Add(FVector4f(InPrimitiveMeshBounds[Index].Min.X, InPrimitiveMeshBounds[Index].Min.Y, InPrimitiveMeshBounds[Index].Min.Z, /*Unused*/0.0f))
1308   Вызывает PrimitiveMeshBoundsMax.Add(FVector4f(InPrimitiveMeshBounds[Index].Max.X, InPrimitiveMeshBounds[Index].Max.Y, InPrimitiveMeshBounds[Index].Max.Z, /*Unused*/0.0f))
```

<a id="sym-562936"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 1312 · function

```
bool FPCGStaticMeshSpawnerDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 1312–1315

```
1314 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters) && NumCullingCellsTotal > 0
```

<a id="sym-562937"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 1317 · function

```
void FPCGStaticMeshSpawnerDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 1317–1374

```
1319 Если (!PrimitiveIds.IsEmpty())
1321   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveIds.GetTypeSize(), PrimitiveIds.Num());
1323   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGStaticMeshSpawner_PrimitiveIds"));
1324   Записывает в PrimitiveIdsBufferSRV значение GraphBuilder.CreateSRV(Buffer)
1326   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveIds))
1328 Иначе
1330   Записывает в PrimitiveIdsBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveIds.GetTypeSize())))
1333 Если (!PrimitiveStringKeys.IsEmpty())
1335   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveStringKeys.GetTypeSize(), PrimitiveStringKeys.Num());
1337   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGStaticMeshSpawner_PrimitiveStringKeys"));
1338   Записывает в PrimitiveStringKeysBufferSRV значение GraphBuilder.CreateSRV(Buffer)
1340   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveStringKeys))
1342 Иначе
1344   Записывает в PrimitiveStringKeysBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveStringKeys.GetTypeSize())))
1347 Если (!PrimitiveMeshBoundsMin.IsEmpty())
1349   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveMeshBoundsMin.GetTypeSize(), PrimitiveMeshBoundsMin.Num());
1351   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGStaticMeshSpawner_PrimitiveMeshBoundsMin"));
1352   Записывает в PrimitiveMeshBoundsMinBufferSRV значение GraphBuilder.CreateSRV(Buffer)
1354   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveMeshBoundsMin))
1356 Иначе
1358   Записывает в PrimitiveMeshBoundsMinBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveMeshBoundsMin.GetTypeSize())))
1361 Если (!PrimitiveMeshBoundsMax.IsEmpty())
1363   Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(PrimitiveMeshBoundsMax.GetTypeSize(), PrimitiveMeshBoundsMax.Num());
1365   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("PCGStaticMeshSpawner_PrimitiveMeshBoundsMax"));
1366   Записывает в PrimitiveMeshBoundsMaxBufferSRV значение GraphBuilder.CreateSRV(Buffer)
1368   Вызывает GraphBuilder.QueueBufferUpload(Buffer, MakeArrayView(PrimitiveMeshBoundsMax))
1370 Иначе
1372   Записывает в PrimitiveMeshBoundsMaxBufferSRV значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, PrimitiveMeshBoundsMax.GetTypeSize())))
```

<a id="sym-562938"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.cpp, строка 1376 · function

```
void FPCGStaticMeshSpawnerDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 1376–1410

```
1378 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
1379 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
1381   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
1383   Записывает в Parameters.NumAttributes значение AttributeIdOffsetStrides.Num()
1384   Записывает в Parameters.NumPrimitives значение SelectionCDF.Num()
1385   Записывает в Parameters.SelectorAttributeId значение SelectorAttributeId
1386   Записывает в Parameters.SelectedMeshAttributeId значение SelectedMeshAttributeId
1387   Записывает в Parameters.NumCullingCells значение NumCullingCells
1388   Записывает в Parameters.NumCullingCellsTotal значение NumCullingCellsTotal
1389   Записывает в Parameters.BoundsMin значение BoundsMin
1390   Записывает в Parameters.BucketExtent значение CullingCellExtent
1392   Цикл — for (int32 Index = 0; Index < AttributeIdOffsetStrides.Num(); ++Index)
1394     Записывает в Parameters.AttributeIdOffsetStrides[Index] значение AttributeIdOffsetStrides[Index]
1397   Записывает в Parameters.PrimitiveIds значение PrimitiveIdsBufferSRV
1398   Записывает в Parameters.PrimitiveStringKeys значение PrimitiveStringKeysBufferSRV
1400   Цикл — for (int32 Index = 0; Index < SelectionCDF.Num(); ++Index)
1402     Записывает в GET_SCALAR_ARRAY_ELEMENT(Parameters.SelectionCDF, Index) значение SelectionCDF[Index]
1405   Записывает в Parameters.ApplyBounds значение PrimitiveMeshBoundsMin.IsEmpty() ? 0 : 1
1407   Записывает в Parameters.PrimitiveMeshBoundsMin значение PrimitiveMeshBoundsMinBufferSRV
1408   Записывает в Parameters.PrimitiveMeshBoundsMax значение PrimitiveMeshBoundsMaxBufferSRV
```

<a id="sym-562939"></a>

## UPCGStaticMeshSpawnerDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 26 · function

```
TCHAR const * UPCGStaticMeshSpawnerDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGStaticMeshSpawner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("PCGStaticMeshSpawner")
```

<a id="sym-562940"></a>

## UPCGStaticMeshSpawnerDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 27 · prototype

```
void UPCGStaticMeshSpawnerDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562919)

<a id="sym-562941"></a>

## UPCGStaticMeshSpawnerDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 28 · prototype

```
void UPCGStaticMeshSpawnerDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562942"></a>

## UPCGStaticMeshSpawnerDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 29 · prototype

```
void UPCGStaticMeshSpawnerDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562921)

<a id="sym-562943"></a>

## UPCGStaticMeshSpawnerDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 30 · prototype

```
UComputeDataProvider * UPCGStaticMeshSpawnerDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562922)

<a id="sym-562944"></a>

## UPCGStaticMeshSpawnerDataProvider::Initialize

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 43 · prototype

```
void UPCGStaticMeshSpawnerDataProvider::Initialize(const UComputeDataInterface * InDataInterface,UObject * InBinding,uint64 InInputMask,uint64 InOutputMask)
```

[Разбор связанной реализации](symbols-0563.md#sym-562923)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562945"></a>

## UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 44 · prototype

```
bool UPCGStaticMeshSpawnerDataProvider::PerformPreExecuteReadbacks_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562927)

<a id="sym-562946"></a>

## UPCGStaticMeshSpawnerDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 45 · prototype

```
bool UPCGStaticMeshSpawnerDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562930)

<a id="sym-562947"></a>

## UPCGStaticMeshSpawnerDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 46 · prototype

```
FComputeDataProviderRenderProxy * UPCGStaticMeshSpawnerDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562931)

<a id="sym-562948"></a>

## UPCGStaticMeshSpawnerDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 47 · prototype

```
void UPCGStaticMeshSpawnerDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562932)

<a id="sym-562949"></a>

## UPCGStaticMeshSpawnerDataProvider::CreatePrimitiveDescriptors

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 50 · prototype

```
void UPCGStaticMeshSpawnerDataProvider::CreatePrimitiveDescriptors(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562933)

<a id="sym-562950"></a>

## UPCGStaticMeshSpawnerDataProvider::SetupPrimitives

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 53 · prototype

```
bool UPCGStaticMeshSpawnerDataProvider::SetupPrimitives(FPCGContext * InContext,UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562934)

Комментарий исходника

```
Setup primitives. Returns true if at least one component was set up.
```

<a id="sym-562951"></a>

## UPCGStaticMeshSpawnerDataProvider::ReadbackMeshSelectionData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 56 · prototype

```
bool UPCGStaticMeshSpawnerDataProvider::ReadbackMeshSelectionData(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562924)

<a id="sym-562952"></a>

## UPCGStaticMeshSpawnerDataProvider::ReadbackPrimitiveData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 57 · prototype

```
bool UPCGStaticMeshSpawnerDataProvider::ReadbackPrimitiveData(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562925)

<a id="sym-562953"></a>

## UPCGStaticMeshSpawnerDataProvider::ReadbackCullingCellMinMaxPositionData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 58 · prototype

```
bool UPCGStaticMeshSpawnerDataProvider::ReadbackCullingCellMinMaxPositionData(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562926)

<a id="sym-562954"></a>

## UPCGStaticMeshSpawnerDataProvider::ExpandPrimitiveBoundsByMeshBounds

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 62 · prototype

```
void UPCGStaticMeshSpawnerDataProvider::ExpandPrimitiveBoundsByMeshBounds()
```

[Разбор связанной реализации](symbols-0563.md#sym-562929)

Комментарий исходника

```
Expands WorldBounds of each primitive by its mesh's local extents from the pivot.
 Called before SetupPrimitives in weighted mode, which does not run analysis and has not expanded the primitive bounds.
```

<a id="sym-562955"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::FPCGStaticMeshSpawnerDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 132 · prototype

```
FPCGStaticMeshSpawnerDataProviderProxy::FPCGStaticMeshSpawnerDataProviderProxy(const TArray<FUintVector4> & InAttributeIdOffsetStrides,int32 InSelectorAttributeId,const TArray<int32> & InPrimitiveIds,const TArray<int32> & InPrimitiveStringKeys,TArray<float> InSelectionCDF,int32 InSelectedMeshAttributeId,const TArray<FBox> & InPrimitiveMeshBounds,FIntVector InNumSubdivisions,int32 InNumSubdivisionsTotal,FVector3f InBoundsMin,float InBucketExtent)
```

[Разбор связанной реализации](symbols-0563.md#sym-562935)

<a id="sym-562956"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 146 · prototype

```
bool FPCGStaticMeshSpawnerDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562936)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562957"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::AllocateResources

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 147 · prototype

```
void FPCGStaticMeshSpawnerDataProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562937)

<a id="sym-562958"></a>

## FPCGStaticMeshSpawnerDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGStaticMeshSpawnerDataInterface.h, строка 148 · prototype

```
void FPCGStaticMeshSpawnerDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562938)

<a id="sym-562959"></a>

## UPCGTransformPointsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 18 · function

```
void UPCGTransformPointsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 18–27

```
20 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("TransformPoints_GetApplyToAttribute")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Uint, 1))
24 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("TransformPoints_GetAttributeId")) .AddReturnType(FShaderValueType::Get(EShaderFundamentalType::Int, 1))
```

<a id="sym-562960"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 30 · function

```
FPCGTransformPointsDataInterfaceParameters, SHADER_PARAMETER(uint32,bApplyToAttribute)
```

Границы Ctags · строки 30–37

```
36 Вызывает InOutBuilder.AddNestedStruct<FPCGTransformPointsDataInterfaceParameters>(UID)
```

<a id="sym-562961"></a>

## UPCGTransformPointsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 39 · function

```
void UPCGTransformPointsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 39–53

```
41 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
46 Обновляет OutHLSL операцией += с FString::Format(TEXT( "uint {DataInterfaceName}_bApplyToAttribute;\n" "int {DataInterfaceName}_AttributeId;\n" "\n" "uint TransformPoints_GetApplyToAttribute_{DataInterfaceName}() { return {DataInterfaceName}_bApplyToAttribute; }\n" "int TransformPoints_GetAttributeId_{DataInterfaceName}() { return {DataInterfaceName}_AttributeId; }\n" ), TemplateArgs)
```

<a id="sym-562962"></a>

## UPCGTransformPointsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 55 · function

```
UComputeDataProvider * UPCGTransformPointsDataInterface::CreateDataProvider() const
```

AST · строки 55–58

```
57 Возвращает NewObject<UPCGTransformPointsDataProvider>()
```

<a id="sym-562963"></a>

## UPCGTransformPointsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 60 · function

```
FComputeDataProviderRenderProxy * UPCGTransformPointsDataProvider::GetRenderProxy()
```

AST · строки 60–69

```
62 Объявляет — const UPCGTransformPointsSettings* Settings = CastChecked<UPCGTransformPointsSettings>(GetProducerKernel()->GetSettings());
64 Объявляет — FPCGTransformPointsDataProviderProxy::FData ProxyData;
65 Записывает в ProxyData.bApplyToAttribute значение Settings->bApplyToAttribute
66 Записывает в ProxyData.AttributeId значение AttributeId
68 Возвращает new FPCGTransformPointsDataProviderProxy(MoveTemp(ProxyData))
```

<a id="sym-562964"></a>

## UPCGTransformPointsDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 71 · function

```
void UPCGTransformPointsDataProvider::Reset()
```

AST · строки 71–75

```
73 Вызывает Super::Reset()
74 Записывает в AttributeId значение INDEX_NONE
```

<a id="sym-562965"></a>

## UPCGTransformPointsDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 77 · function

```
bool UPCGTransformPointsDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 77–135

```
79 Если (!Super::PrepareForExecute_GameThread(InBinding))
81   Возвращает false
84 Объявляет — TSharedPtr<FPCGContextHandle> ContextHandle = InBinding->GetContextHandle().Pin();
85 Объявляет — FPCGContext* Context = ContextHandle ? ContextHandle->GetContext() : nullptr;
86 Если (!ensure(Context))
88   Возвращает true
91 Объявляет — const UPCGTransformPointsSettings* Settings = CastChecked<UPCGTransformPointsSettings>(GetProducerKernel()->GetSettings());
93 Если (Settings->bApplyToAttribute && AttributeId == INDEX_NONE)
95   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDataDesc = InBinding->GetCachedKernelPinDataDesc(GetProducerKernel(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
97   Если (!ensure(InputDataDesc))
99     Возвращает true
102   Объявляет — bool bAnyPointsPresent = false;
104   Перебор — for (const FPCGDataDesc& Desc : InputDataDesc->GetDataDescriptions())
106     Если (Desc.GetElementCount().X <= 0)
108       Переходит к следующей итерации — continue;
111     Записывает в bAnyPointsPresent значение true
113     Объявляет — const FPCGKernelAttributeDesc* It = Algo::FindByPredicate(Desc.GetAttributeDescriptions(), [Settings](const FPCGKernelAttributeDesc& AttributeDesc) { return AttributeDesc.GetAttributeKey().GetIdentifier().Name == Settings->AttributeName && AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Transform; });
118     Если (It)
120       Записывает в AttributeId значение It->GetAttributeId()
121       Выходит из ближайшего цикла или switch — break;
126   Если (AttributeId == INDEX_NONE && !InputDataDesc->GetDataDescriptions().IsEmpty() && bAnyPointsPresent)
128     Вызывает PCG_KERNEL_VALIDATION_ERR(Context, Settings, FText::Format( LOCTEXT("TransformPointsAttributeNotFound", "Transform points attribute '{0}' not found."), FText::FromName(Settings->AttributeName)))
134 Возвращает true
```

<a id="sym-562966"></a>

## UPCGTransformPointsDataProvider::PrepareForExecute_GameThread::__anon1b7d5a660102

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 114 · function

```
UPCGTransformPointsDataProvider::PrepareForExecute_GameThread::__anon1b7d5a660102(const FPCGKernelAttributeDesc& AttributeDesc)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [Settings]
115 Возвращает AttributeDesc.GetAttributeKey().GetIdentifier().Name == Settings->AttributeName && AttributeDesc.GetAttributeKey().GetType() == EPCGKernelAttributeType::Transform
```

<a id="sym-562967"></a>

## FPCGTransformPointsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 137 · function

```
bool FPCGTransformPointsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 137–140

```
139 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562968"></a>

## FPCGTransformPointsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.cpp, строка 142 · function

```
void FPCGTransformPointsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 142–152

```
144 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
146 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
148   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
149   Записывает в Parameters.bApplyToAttribute значение Data.bApplyToAttribute
150   Записывает в Parameters.AttributeId значение Data.AttributeId
```

<a id="sym-562969"></a>

## UPCGTransformPointsDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 22 · function

```
TCHAR const * UPCGTransformPointsDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGTransformPointsDataInterface". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("PCGTransformPointsDataInterface")
```

<a id="sym-562970"></a>

## UPCGTransformPointsDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 23 · prototype

```
void UPCGTransformPointsDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562959)

<a id="sym-562971"></a>

## UPCGTransformPointsDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 24 · prototype

```
void UPCGTransformPointsDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562972"></a>

## UPCGTransformPointsDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 25 · prototype

```
void UPCGTransformPointsDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562961)

<a id="sym-562973"></a>

## UPCGTransformPointsDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 26 · prototype

```
UComputeDataProvider * UPCGTransformPointsDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562962)

<a id="sym-562974"></a>

## UPCGTransformPointsDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 37 · prototype

```
FComputeDataProviderRenderProxy * UPCGTransformPointsDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562963)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562975"></a>

## UPCGTransformPointsDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 38 · prototype

```
void UPCGTransformPointsDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562964)

<a id="sym-562976"></a>

## UPCGTransformPointsDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 39 · prototype

```
bool UPCGTransformPointsDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562965)

<a id="sym-562977"></a>

## FPCGTransformPointsDataProviderProxy::FPCGTransformPointsDataProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 56 · function

```
FPCGTransformPointsDataProviderProxy::FPCGTransformPointsDataProviderProxy(FData InData)
```

AST · строки 56–58

```
57 Инициализирует — : Data(MoveTemp(InData))
58 Пустое тело функции.
```

<a id="sym-562978"></a>

## FPCGTransformPointsDataProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 61 · prototype

```
bool FPCGTransformPointsDataProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562967)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562979"></a>

## FPCGTransformPointsDataProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGTransformPointsDataInterface.h, строка 62 · prototype

```
void FPCGTransformPointsDataProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562968)

<a id="sym-562980"></a>

## UPCGWorldRaycastDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 20 · function

```
void UPCGWorldRaycastDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 20–57

```
22 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRaycastMode")) .AddReturnType(EShaderFundamentalType::Int)
26 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRayDirection")) .AddReturnType(EShaderFundamentalType::Float, 3)
30 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRayLength")) .AddReturnType(EShaderFundamentalType::Float)
34 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetUnbounded")) .AddReturnType(EShaderFundamentalType::Int)
38 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetKeepOriginalPointOnMiss")) .AddReturnType(EShaderFundamentalType::Int)
42 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRayOriginAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
46 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRayEndAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
50 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRayDirectionAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
54 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("WorldRaycast_GetRayLengthAttributeId")) .AddReturnType(EShaderFundamentalType::Int)
```

<a id="sym-562981"></a>

## SHADER_PARAMETER

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 60 · function

```
FPCGWorldRaycastDataInterfaceParameters, SHADER_PARAMETER(int32,RaycastMode)
```

Границы Ctags · строки 60–74

```
73 Вызывает InOutBuilder.AddNestedStruct<FPCGWorldRaycastDataInterfaceParameters>(UID)
```

<a id="sym-562982"></a>

## UPCGWorldRaycastDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 76 · function

```
void UPCGWorldRaycastDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 76–139

```
78 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
83 Обновляет OutHLSL операцией += с FString::Format(TEXT( "int {DataInterfaceName}_RaycastMode;\n" "float3 {DataInterfaceName}_RayDirection;\n" "float {DataInterfaceName}_RayLength;\n" "int {DataInterfaceName}_Unbounded;\n" "int {DataInterfaceName}_KeepOriginalPointOnMiss;\n" "int {DataInterfaceName}_RayOriginAttributeId;\n" "int {DataInterfaceName}_RayEndAttributeId;\n" "int {DataInterfaceName}_RayDirectionAttributeId;\n" "int {DataInterfaceName}_RayLengthAttributeId;\n" "\n" "int WorldRaycast_GetRaycastMode_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RaycastMode;\n" "}\n" "\n" "float3 WorldRaycast_GetRayDirection_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RayDirection;\n" "}\n" "\n" "float WorldRaycast_GetRayLength_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RayLength;\n" "}\n" "\n" "int WorldRaycast_GetUnbounded_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_Unbounded;\n" "}\n" "\n" "int WorldRaycast_GetKeepOriginalPointOnMiss_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_KeepOriginalPointOnMiss;\n" "}\n" "\n" "int WorldRaycast_GetRayOriginAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RayOriginAttributeId;\n" "}\n" "\n" "int WorldRaycast_GetRayEndAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RayEndAttributeId;\n" "}\n" "\n" "int WorldRaycast_GetRayDirectionAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RayDirectionAttributeId;\n" "}\n" "\n" "int WorldRaycast_GetRayLengthAttributeId_{DataInterfaceName}()\n" "{\n" "	return {DataInterfaceName}_RayLengthAttributeId;\n" "}\n" ), TemplateArgs)
```

<a id="sym-562983"></a>

## UPCGWorldRaycastDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 141 · function

```
UComputeDataProvider * UPCGWorldRaycastDataInterface::CreateDataProvider() const
```

AST · строки 141–144

```
143 Возвращает NewObject<UPCGWorldRaycastDataProvider>()
```

<a id="sym-562984"></a>

## UPCGWorldRaycastDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 146 · function

```
FComputeDataProviderRenderProxy * UPCGWorldRaycastDataProvider::GetRenderProxy()
```

AST · строки 146–164

```
148 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetProducerKernel()->GetSettings());
150 Объявляет — FPCGWorldRaycastProviderProxy::FData ProxyData = { .RaycastMode = static_cast<int32>(Settings->RaycastMode), .RayDirection = Settings->RayDirection, .RayLength = static_cast<float>(Settings->RayLength), .Unbounded = Settings->bUnbounded, .KeepOriginalPointOnMiss = Settings->bKeepOriginalPointOnMiss, .RayOriginAttributeId = RayOriginAttributeId, .RayEndAttributeId = RayEndAttributeId, .RayDirectionAttributeId = RayDirectionAttributeId, .RayLengthAttributeId = RayLengthAttributeId };
163 Возвращает new FPCGWorldRaycastProviderProxy(ProxyData)
```

<a id="sym-562985"></a>

## UPCGWorldRaycastDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 166 · function

```
void UPCGWorldRaycastDataProvider::Reset()
```

AST · строки 166–174

```
168 Записывает в RayOriginAttributeId значение INDEX_NONE
169 Записывает в RayEndAttributeId значение INDEX_NONE
170 Записывает в RayDirectionAttributeId значение INDEX_NONE
171 Записывает в RayLengthAttributeId значение INDEX_NONE
173 Вызывает Super::Reset()
```

<a id="sym-562986"></a>

## UPCGWorldRaycastDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 176 · function

```
bool UPCGWorldRaycastDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

AST · строки 176–193

```
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGWorldRaycastDataProvider::PrepareForExecute_GameThread)
179 Вызывает check(InBinding)
181 Если (!Super::PrepareForExecute_GameThread(InBinding))
183   Возвращает false
186 Объявляет — const UPCGWorldRaycastElementSettings* Settings = CastChecked<UPCGWorldRaycastElementSettings>(GetProducerKernel()->GetSettings());
187 Записывает в RayOriginAttributeId значение Settings->OriginInputAttribute.GetSelection() == EPCGAttributePropertySelection::Attribute ? InBinding->GetAttributeId(Settings->OriginInputAttribute.GetAttributeName(), EPCGKernelAttributeType::Float3) : INDEX_NONE
188 Записывает в RayEndAttributeId значение Settings->EndPointAttribute.GetSelection() == EPCGAttributePropertySelection::Attribute ? InBinding->GetAttributeId(Settings->EndPointAttribute.GetAttributeName(), EPCGKernelAttributeType::Float3) : INDEX_NONE
189 Записывает в RayDirectionAttributeId значение Settings->bOverrideRayDirections ? InBinding->GetAttributeId(Settings->RayDirectionAttribute.GetAttributeName(), EPCGKernelAttributeType::Float3) : INDEX_NONE
190 Записывает в RayLengthAttributeId значение Settings->bOverrideRayLengths ? InBinding->GetAttributeId(Settings->RayLengthAttribute.GetAttributeName(), EPCGKernelAttributeType::Float) : INDEX_NONE
192 Возвращает true
```

<a id="sym-562987"></a>

## FPCGWorldRaycastProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 195 · function

```
bool FPCGWorldRaycastProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 195–198

```
197 Возвращает InValidationData.ParameterStructSize == sizeof(FParameters)
```

<a id="sym-562988"></a>

## FPCGWorldRaycastProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.cpp, строка 200 · function

```
void FPCGWorldRaycastProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 200–216

```
202 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
203 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
205   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
206   Записывает в Parameters.RaycastMode значение Data.RaycastMode
207   Записывает в Parameters.RayDirection значение static_cast<FVector3f>(Data.RayDirection)
208   Записывает в Parameters.RayLength значение Data.RayLength
209   Записывает в Parameters.Unbounded значение Data.Unbounded
210   Записывает в Parameters.KeepOriginalPointOnMiss значение Data.KeepOriginalPointOnMiss
211   Записывает в Parameters.RayOriginAttributeId значение Data.RayOriginAttributeId
212   Записывает в Parameters.RayEndAttributeId значение Data.RayEndAttributeId
213   Записывает в Parameters.RayDirectionAttributeId значение Data.RayDirectionAttributeId
214   Записывает в Parameters.RayLengthAttributeId значение Data.RayLengthAttributeId
```

<a id="sym-562989"></a>

## UPCGWorldRaycastDataInterface::GetClassName

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 19 · function

```
TCHAR const * UPCGWorldRaycastDataInterface::GetClassName() const
```

Возвращает результат TEXT с аргументами "PCGWorldRaycast". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("PCGWorldRaycast")
```

<a id="sym-562990"></a>

## UPCGWorldRaycastDataInterface::GetSupportedInputs

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 20 · prototype

```
void UPCGWorldRaycastDataInterface::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562980)

<a id="sym-562991"></a>

## UPCGWorldRaycastDataInterface::GetShaderParameters

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 21 · prototype

```
void UPCGWorldRaycastDataInterface::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-562992"></a>

## UPCGWorldRaycastDataInterface::GetHLSL

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 22 · prototype

```
void UPCGWorldRaycastDataInterface::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562982)

<a id="sym-562993"></a>

## UPCGWorldRaycastDataInterface::CreateDataProvider

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 23 · prototype

```
UComputeDataProvider * UPCGWorldRaycastDataInterface::CreateDataProvider() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562983)

<a id="sym-562994"></a>

## UPCGWorldRaycastDataProvider::GetRenderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 34 · prototype

```
FComputeDataProviderRenderProxy * UPCGWorldRaycastDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0563.md#sym-562984)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-562995"></a>

## UPCGWorldRaycastDataProvider::Reset

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 38 · prototype

```
void UPCGWorldRaycastDataProvider::Reset()
```

[Разбор связанной реализации](symbols-0563.md#sym-562985)

Комментарий исходника

```
~ Begin UPCGComputeDataProvider Interface
```

<a id="sym-562996"></a>

## UPCGWorldRaycastDataProvider::PrepareForExecute_GameThread

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 39 · prototype

```
bool UPCGWorldRaycastDataProvider::PrepareForExecute_GameThread(UPCGDataBinding * InBinding)
```

[Разбор связанной реализации](symbols-0563.md#sym-562986)

<a id="sym-562997"></a>

## FPCGWorldRaycastProviderProxy::FPCGWorldRaycastProviderProxy

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 65 · function

```
FPCGWorldRaycastProviderProxy::FPCGWorldRaycastProviderProxy(const FData & InData)
```

AST · строки 65–67

```
66 Инициализирует — : Data(InData)
67 Пустое тело функции.
```

<a id="sym-562998"></a>

## FPCGWorldRaycastProviderProxy::IsValid

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 70 · prototype

```
bool FPCGWorldRaycastProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562987)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-562999"></a>

## FPCGWorldRaycastProviderProxy::GatherDispatchData

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/Elements/PCGWorldRaycastDataInterface.h, строка 71 · prototype

```
void FPCGWorldRaycastProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0563.md#sym-562988)

<a id="sym-563000"></a>

## UPCGComputeDataInterface::AddDownstreamInputPin

Plugins/PCG/Source/PCG/Private/Compute/DataInterfaces/PCGComputeDataInterface.cpp, строка 32 · function

```
void UPCGComputeDataInterface::AddDownstreamInputPin(FName InInputPinLabel,const FName * InOptionalInputPinLabelAlias)
```

Передаёт управление DownstreamInputPinLabelAliases.AddUnique с аргументами InOptionalInputPinLabelAlias ? *InOptionalInputPinLabelAlias : InInputPinLabel. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает DownstreamInputPinLabelAliases.AddUnique(InOptionalInputPinLabelAlias ? *InOptionalInputPinLabelAlias : InInputPinLabel)
```

